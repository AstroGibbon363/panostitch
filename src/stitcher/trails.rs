//! Satellite and aircraft trails: found in each photo's sky, painted over
//! from the sky beside them, and avoided where another photo shows the same
//! place (there its real stars are used).
//!
//! Coordinates are continuous pixel positions: pixel (x, y) spans x … x + 1,
//! so a photo read at `s` times the size has the trail at `s` times the
//! coordinates.

use super::Pt;
use crate::image::{blur, Gray, Img};
use rayon::prelude::*;

/// A trail: a straight band from `a` to `b`, `width` px wide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trail {
    pub a: Pt,
    pub b: Pt,
    pub width: f64,
    /// Removed (else only listed).
    pub on: bool,
    /// Drawn by hand (else found).
    pub manual: bool,
}

impl Trail {
    pub fn length(&self) -> f64 {
        ((self.b[0] - self.a[0]).powi(2) + (self.b[1] - self.a[1]).powi(2)).sqrt()
    }
    /// Unit direction a → b and the normal.
    fn frame(&self) -> (Pt, Pt) {
        let l = self.length().max(1e-9);
        let u = [(self.b[0] - self.a[0]) / l, (self.b[1] - self.a[1]) / l];
        (u, [-u[1], u[0]])
    }
}

/// Pixels a trail replaced, to put back: (index y · w + x, colour).
pub type Patch = Vec<(u32, [f32; 3])>;

// ---------------------------------------------------------------------------
// Finding trails.
//
// 0. The sky: on a copy about 1000 px across, where it is open (no ground,
//    no tree crown), its level and noise per cell. A photo with few stars
//    (grass, clouds) has no trails looked for.
// 1. Lines: the picture, each pixel as how far it stands out of its cell's
//    sky (capped, so a star counts no more than a faint trail), filtered by a
//    13-px line at 16 angles less the same across (a star stands out across
//    too), here and on a 2× smaller copy for wide trails. The strongest
//    angle's ridge, thinned across, gives line pixels.
// 2. Line pixels that touch and run the same way join into straight pieces;
//    pieces on one line join into segments across short gaps, and long
//    pieces exactly on one line across long gaps (a faint trail that dips
//    into the noise), each checked alone if together they fail.
// 3. Each segment is checked along its whole length against the sky either
//    side: brighter over most of it, sky like it on both sides, above the
//    sky's level, not by the ground or a tree (an end that runs to them is
//    cut off), no wider than a trail, and evenly (two or three stars in a
//    row are not). One of middle length that fails gets a second chance lit
//    on average, as a faint trail or an aircraft's dashes are.
// ---------------------------------------------------------------------------

/// Working size (px across).
const WORK: f64 = 1000.0;
/// A ridge pixel stands this many noise σ out (of the filter's own noise).
const Z_LOW: f32 = 3.5;
/// A chain needs one pixel this strong.
const Z_SEED: f32 = 5.0;
/// Shortest trail (px at the working size).
const MIN_LEN: f64 = 12.0;
/// Shortest part that shows (px; star pairs fail the evenness check).
const MIN_SPAN: f64 = 7.0;
/// Shorter than this (px that show), a segment must stand out evenly: its
/// dimmest fifth at least `SHORT_DIM` σ, its brightest tenth at most
/// `SHORT_PEAKS` × that (measured on the Konice photos).
const SHORT: f64 = 24.0;
const SHORT_DIM: f32 = 4.0;
/// A thin one (1 px at the working size; star clumps, pairs and gaps in a
/// tree are wider) at least `THIN_DIM` σ.
const THIN_DIM: f32 = 2.5;
const SHORT_PEAKS: f32 = 5.0;
/// A very short one (under `VERY_SHORT` px) must be even: brightest tenth at
/// most `VERY_SHORT_PEAKS` × the dimmest fifth (two stars side by side are not).
const VERY_SHORT: f64 = 12.0;
const VERY_SHORT_PEAKS: f32 = 2.3;
/// A wide one (`WIDE` px or more) must be lit along at least `WIDE_ON` of it:
/// tree edges and nebulae are wide and patchy, trails are lit all along.
const WIDE: f64 = 5.0;
const WIDE_ON: f64 = 0.8;
/// Widest trail (px at the working size): the Milky Way's structure, a
/// galaxy or a glow is wider.
const MAX_WIDTH: f64 = 7.0;
/// Longest gap bridged between pieces on one line (an aircraft's dashes).
const GAP: f64 = 16.0;
/// A segment `LONG` px or longer counts as lit where its contrast over 7 px
/// along averages `LONG_ON` σ.
const LONG: usize = 48;
const LONG_ON: f32 = 1.2;
/// One shorter than `LONG` must stand out at least `MID_DIM` σ along its
/// dimmest fifth (stars on a line here and there are not lit between).
const MID_DIM: f32 = 0.6;
/// Pieces at least `FAR_PIECE` px long within `FAR_DEG`° and `FAR_OFF` px
/// of one line are tried as one trail across gaps up to `FAR_GAP` px.
const FAR_PIECE: f64 = 10.0;
const FAR_DEG: f64 = 1.5;
const FAR_GAP: f64 = 200.0;
const FAR_OFF: f64 = 3.0;
/// A segment `LONG` px or longer (or one on its second chance), cut into
/// pieces of `PIECE` px (half that if shorter): the median piece's contrast on
/// the line at least `EVEN_MIN` σ and `EVEN_SHARE` of the mean piece's.
const PIECE: f64 = 16.0;
const EVEN_MIN: f32 = 0.3;
const EVEN_SHARE: f32 = 0.3;
/// One lit only on average (a second chance, `SHORT` … `LONG` px) at most
/// this wide (px): wider ones that pass so are galaxies and rows of stars.
const SECOND_WIDTH: f64 = 5.0;
/// Nor with its brightest tenth over `SECOND_PEAKS` × its dimmest fifth (at
/// least 1 σ): a few bright stars on a line lift the average too.
const SECOND_PEAKS: f32 = 10.0;
/// Along the trail, this share of it brighter than both sides by 2 σ.
const MIN_ON: f64 = 0.5;

/// A ridge pixel: position, direction along (unit), strength (σ).
#[derive(Clone, Copy, Debug)]
struct Ridge {
    x: f32,
    y: f32,
    u: [f32; 2],
    z: f32,
}

/// The satellite and aircraft trails in a photo (in its px), as found by the
/// steps above; none in a photo without stars.
pub fn find(img: &Img) -> Vec<Trail> {
    if img.h < 64 || img.w < 64 {
        return Vec::new();
    }
    let k = ((img.h.max(img.w) as f64 / WORK).round() as usize).max(1);
    let small = if k > 1 { crate::image::block_average(img, k) } else { img.clone() };
    let l = small.luminance();
    let sky = Sky::of(&small, &l);
    if sky.noise <= 0.0 || stars(&l, &sky) < 30 {
        return Vec::new();
    }
    let pts = ridges(&l, &sky);
    let pieces = chains(&pts, l.w, l.h);
    let segs = join(pieces, 3.0, 1.5, GAP);
    // A segment, or if it fails, the pieces it was joined from each on its
    // own (one piece of a trail joined to a stray one beside its line: the
    // line through both misses the trail).
    let one = |(s, parts): &((Pt, Pt), Vec<(Pt, Pt)>)| -> Vec<(Pt, Pt, f64)> {
        match check(&l, &sky, s.0, s.1) {
            Ok(t) => vec![t],
            Err(_) if parts.len() > 1 => parts.iter().filter_map(|&(c, d)| check(&l, &sky, c, d).ok()).collect(),
            Err(_) => Vec::new(),
        }
    };
    // A faint trail shows in pieces far apart: the long pieces exactly on one
    // line as one, if it passes as a trail; otherwise each on its own.
    let (long, short): (Vec<_>, Vec<_>) = segs.into_iter().partition(|s| seg_len(s.0 .0, s.0 .1) >= FAR_PIECE);
    let mut found = Vec::new();
    for ((a, b), _) in join(long.iter().map(|s| s.0).collect(), FAR_DEG, FAR_OFF, FAR_GAP) {
        if let Ok(t) = check(&l, &sky, a, b) {
            found.push(t);
            continue;
        }
        let on_it = |p: Pt| {
            let len = seg_len(a, b).max(1e-9);
            let u = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
            let t = (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1];
            ((p[0] - a[0]) * u[1] - (p[1] - a[1]) * u[0]).abs() <= FAR_OFF + 0.5 && t >= -1.0 && t <= len + 1.0
        };
        found.extend(long.iter().filter(|s| on_it(s.0 .0) && on_it(s.0 .1)).flat_map(one));
    }
    found.extend(short.iter().flat_map(one));
    found
        .into_iter()
        .map(|(a, b, wd)| {
            let s = k as f64;
            // A little past the ends: painting a little more sky over is
            // harmless, leaving a piece of the trail is not.
            let (u, _) = Trail { a, b, width: 0.0, on: true, manual: false }.frame();
            let pad = 2.0;
            let (a, b) = ([a[0] - pad * u[0], a[1] - pad * u[1]], [b[0] + pad * u[0], b[1] + pad * u[1]]);
            Trail { a: [a[0] * s, a[1] * s], b: [b[0] * s, b[1] * s], width: ((wd + 2.0) * s).clamp(3.0, 60.0), on: true, manual: false }
        })
        .collect()
}

/// What the photo's sky is like at the working size.
struct Sky {
    /// Above the horizon, per cell of `above`.
    above: crate::image::Bits,
    /// Pixel noise (σ) of the sky.
    noise: f32,
    /// Per 32-px cell: the sky's level (its brighter part: a crown of a tree
    /// may fill most of a cell) and its pixel noise (from the fine detail: the
    /// glow over the horizon is brighter and noisier).
    level: Vec<f32>,
    cnoise: Vec<f32>,
    cw: usize,
    w: usize,
    h: usize,
}

const CELL: usize = 32;

impl Sky {
    fn of(img: &Img, l: &Gray) -> Sky {
        let (h, w) = (l.h, l.w);
        let (above, _) = crate::stacker::detect_sky(img, 96, None, 0.01);
        let mut sk = Sky { above, noise: 0.0, level: Vec::new(), cnoise: Vec::new(), cw: w.div_ceil(CELL), w, h };
        // Noise from neighbours' differences in the sky (median |a − b| of
        // two Gaussians is 0.954 σ).
        let mut d: Vec<f32> = (0..h)
            .step_by(2)
            .flat_map(|y| (0..w - 1).step_by(2).map(move |x| (y, x)))
            .filter(|&(y, x)| sk.is_sky(x as f64, y as f64))
            .map(|(y, x)| (l.at(y, x) - l.at(y, x + 1)).abs())
            .collect();
        if d.len() < 500 {
            return sk;
        }
        sk.noise = crate::image::median(&mut d) / 0.954;
        let ch = h.div_ceil(CELL);
        let cw = sk.cw;
        let hp = crate::image::sub(l, &blur(l, 1.5));
        let noise = sk.noise;
        // Per cell: the median, whether it is open sky (even: its quartiles
        // within 3 σ, no silhouette in it) and the noise of its detail.
        let cells: Vec<(f32, bool, f32)> = (0..ch * cw)
            .into_par_iter()
            .map(|c| {
                let (cy, cx) = (c / cw, c % cw);
                let idx: Vec<(usize, usize)> = (cy * CELL..((cy + 1) * CELL).min(h)).flat_map(|y| (cx * CELL..((cx + 1) * CELL).min(w)).map(move |x| (y, x))).collect();
                let mut v: Vec<f32> = idx.iter().map(|&(y, x)| l.at(y, x)).collect();
                v.sort_by(|a, b| a.total_cmp(b));
                let q = |f: f64| v[((v.len() - 1) as f64 * f) as usize];
                let d: Vec<f32> = idx.iter().map(|&(y, x)| hp.at(y, x)).collect();
                let cn = 1.2 * 1.4826 * crate::image::median_mad(&d).1;
                let open = q(0.75) - q(0.25) <= 3.0 * noise.max(cn) && sk.is_sky(((cx * CELL + CELL / 2).min(w - 1)) as f64, ((cy * CELL + CELL / 2).min(h - 1)) as f64);
                (q(0.5), open, cn)
            })
            .collect();
        // The sky's level per cell: an open cell's own, else that of the
        // nearest open cells (within 4 cells; the brightest of those at the
        // nearest distance), so in a tree's crown it is the sky around it.
        sk.level = (0..ch * cw)
            .map(|c| {
                if cells[c].1 {
                    return cells[c].0;
                }
                let (cy, cx) = ((c / cw) as i64, (c % cw) as i64);
                for r in 1..=4i64 {
                    let mut best = f32::NAN;
                    for yy in cy - r..=cy + r {
                        for xx in cx - r..=cx + r {
                            if (yy - cy).abs().max((xx - cx).abs()) != r || yy < 0 || xx < 0 || yy >= ch as i64 || xx >= cw as i64 {
                                continue;
                            }
                            let k = yy as usize * cw + xx as usize;
                            if cells[k].1 && !(cells[k].0 <= best) {
                                best = cells[k].0;
                            }
                        }
                    }
                    if best.is_finite() {
                        return best;
                    }
                }
                f32::NAN
            })
            .collect();
        sk.cnoise = cells.iter().map(|c| c.2.max(1e-7)).collect();
        sk
    }

    fn is_sky(&self, x: f64, y: f64) -> bool {
        if x < 0.0 || y < 0.0 || x >= self.w as f64 || y >= self.h as f64 {
            return false;
        }
        let (sy, sx) = (((y as usize) * self.above.h / self.h).min(self.above.h - 1), ((x as usize) * self.above.w / self.w).min(self.above.w - 1));
        self.above.at(sy, sx)
    }

    /// The sky's level and noise at a point.
    fn at(&self, x: f64, y: f64) -> (f32, f32) {
        let (x, y) = (x.clamp(0.0, self.w as f64 - 1.0) as usize, y.clamp(0.0, self.h as f64 - 1.0) as usize);
        let c = (y / CELL) * self.cw + x / CELL;
        (self.level[c], self.cnoise[c])
    }
}

/// Directions tried (over 180°) and the half-length of the line the filter
/// sums along (px).
const ANGLES: usize = 16;
const HALF: i64 = 6;
/// How far either side the sky is taken (px).
const OFF: f32 = 2.0;

/// Line strength per pixel (in noise σ) and direction along: at each of
/// `ANGLES` directions, how much a short line (2·`HALF`+1 px) through the
/// pixel stands above the sky `OFF` px either side, averaged along it, less
/// the slope across it (an edge is a slope, a line is not). A star stands out
/// the same way in every direction, a line in one: the strength is the best
/// direction's less the one across it.
fn line_filter(g: &Gray) -> (Vec<f32>, Vec<u8>, Vec<f32>) {
    let (h, w) = (g.h, g.w);
    let dirs: Vec<([f32; 2], Vec<(i64, i64)>, (i64, i64))> = (0..ANGLES)
        .map(|k| {
            let th = std::f32::consts::PI * k as f32 / ANGLES as f32;
            let u = [th.cos(), th.sin()];
            let along: Vec<(i64, i64)> = (-HALF..=HALF).map(|t| ((t as f32 * u[0]).round() as i64, (t as f32 * u[1]).round() as i64)).collect();
            let n = ((-u[1] * OFF).round() as i64, (u[0] * OFF).round() as i64);
            (u, along, n)
        })
        .collect();
    let m = HALF + OFF as i64 + 1;
    let res: Vec<(f32, u8, f32)> = (0..h * w)
        .into_par_iter()
        .map(|p| {
            let (y, x) = ((p / w) as i64, (p % w) as i64);
            if y < m || x < m || y + m >= h as i64 || x + m >= w as i64 {
                return (0.0, 0, 0.0);
            }
            let at = |yy: i64, xx: i64| g.px[yy as usize * w + xx as usize];
            let mut v = [0f32; ANGLES];
            let mut raw0 = 0.0;
            for (k, (_, along, n)) in dirs.iter().enumerate() {
                let (mut d2, mut sl) = (0f32, 0f32);
                for &(ax, ay) in along {
                    let (cx, cy) = (x + ax, y + ay);
                    let (c, p1, p2) = (at(cy, cx), at(cy + n.1, cx + n.0), at(cy - n.1, cx - n.0));
                    d2 += 2.0 * c - p1 - p2;
                    sl += p1 - p2;
                }
                let k1 = along.len() as f32;
                if k == 0 {
                    raw0 = d2 / k1;
                }
                v[k] = (d2 - sl.abs()) / k1;
            }
            let (kb, best) = v.iter().enumerate().fold((0, f32::MIN), |acc, (k, &q)| if q > acc.1 { (k, q) } else { acc });
            let across = v[(kb + ANGLES / 2) % ANGLES].max(0.0);
            ((best - across).max(0.0), kb as u8, raw0)
        })
        .collect();
    let mut z = Vec::with_capacity(h * w);
    let mut dir = Vec::with_capacity(h * w);
    let mut raw = Vec::with_capacity(h * w);
    for (a, b, c) in res {
        z.push(a);
        dir.push(b);
        raw.push(c);
    }
    (z, dir, raw)
}

/// The luminance less the local sky level, in units of the local noise,
/// capped at ±3: a star then weighs no more than a few px of a faint trail,
/// and the dark ground or a tree no more than a few px of sky (per 16-px
/// cell: the median and the spread of the values, between cells linear).
fn capped(l: &Gray) -> Gray {
    const C: usize = 16;
    let (h, w) = (l.h, l.w);
    let (ch, cw) = (h.div_ceil(C), w.div_ceil(C));
    // The noise from the fine detail (a gradient, the glow over the horizon,
    // is not noise); 1.2 × makes up for what the blur takes of it.
    let hp = crate::image::sub(l, &blur(l, 1.5));
    let cells: Vec<(f32, f32)> = (0..ch * cw)
        .into_par_iter()
        .map(|c| {
            let (cy, cx) = (c / cw, c % cw);
            let idx: Vec<(usize, usize)> = (cy * C..((cy + 1) * C).min(h)).flat_map(|y| (cx * C..((cx + 1) * C).min(w)).map(move |x| (y, x))).collect();
            let v: Vec<f32> = idx.iter().map(|&(y, x)| l.at(y, x)).collect();
            let d: Vec<f32> = idx.iter().map(|&(y, x)| hp.at(y, x)).collect();
            let m = crate::image::median_mad(&v).0;
            (m, (1.2 * 1.4826 * crate::image::median_mad(&d).1).max(1e-6))
        })
        .collect();
    let lerp = |y: usize, x: usize| -> (f32, f32) {
        let fy = ((y as f32 + 0.5) / C as f32 - 0.5).clamp(0.0, (ch - 1) as f32);
        let fx = ((x as f32 + 0.5) / C as f32 - 0.5).clamp(0.0, (cw - 1) as f32);
        let (y0, x0) = (fy.floor() as usize, fx.floor() as usize);
        let (y1, x1) = ((y0 + 1).min(ch - 1), (x0 + 1).min(cw - 1));
        let (ty, tx) = (fy - y0 as f32, fx - x0 as f32);
        let mix = |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let top = mix(cells[y0 * cw + x0], cells[y0 * cw + x1], tx);
        let bot = mix(cells[y1 * cw + x0], cells[y1 * cw + x1], tx);
        mix(top, bot, ty)
    };
    Gray::from_fn(h, w, |y, x| {
        let (m, s) = lerp(y, x);
        ((l.at(y, x) - m) / s).clamp(-3.0, 3.0)
    })
}

/// Ridge pixels: the line filter on the working copy (thin trails) and on a
/// copy 2 × smaller (wide ones), in units of the filter's own noise over the
/// sky, thinned to the line's middle. The noise is that of the strength
/// itself (the best direction less the one across, which is above 0 on plain
/// sky too), from its bulk over the sky: its median and the spread up to its
/// 90th percentile (1.28 σ of a normal spread), so a strength of `z` is as far
/// out of the sky's own on every photo and camera.
fn ridges(l: &Gray, sky: &Sky) -> Vec<Ridge> {
    let (h, w) = (l.h, l.w);
    let mut best = vec![(0f32, [1f32, 0.0]); h * w];
    for f in [1usize, 2] {
        let lf = if f > 1 { crate::image::block_average(l, f) } else { l.clone() };
        let g = blur(&capped(&lf), 0.7);
        let (r, dir, raw) = line_filter(&g);
        let (gh, gw) = (g.h, g.w);
        let mut sample: Vec<f32> = (0..gh).step_by(2).flat_map(|y| (0..gw).step_by(2).map(move |x| (y, x))).filter(|&(y, x)| sky.is_sky((x * f) as f64, (y * f) as f64) && raw[y * gw + x] != 0.0).map(|(y, x)| r[y * gw + x]).collect();
        if sample.len() < 300 {
            continue;
        }
        sample.sort_by(|a, b| a.total_cmp(b));
        let q = |p: f64| sample[((sample.len() - 1) as f64 * p) as usize];
        let (mid, sd) = (q(0.5), (q(0.9) - q(0.5)) / 1.2816);
        if sd <= 0.0 {
            continue;
        }
        for p in 0..h * w {
            let (y, x) = ((p / w) / f, (p % w) / f);
            if y >= gh || x >= gw {
                continue;
            }
            let q = y * gw + x;
            let z = (r[q] - mid) / sd;
            if z > best[p].0 {
                let th = std::f32::consts::PI * dir[q] as f32 / ANGLES as f32;
                best[p] = (z, [th.cos(), th.sin()]);
            }
        }
    }
    // Thinned: a maximum across the line.
    (0..h * w)
        .into_par_iter()
        .filter_map(|p| {
            let (z, u) = best[p];
            if z < Z_LOW {
                return None;
            }
            let (y, x) = (p / w, p % w);
            let n = [-u[1], u[0]];
            for sgn in [-1.0f32, 1.0] {
                let (xx, yy) = ((x as f32 + sgn * n[0]).round(), (y as f32 + sgn * n[1]).round());
                if xx >= 0.0 && yy >= 0.0 && (xx as usize) < w && (yy as usize) < h && best[yy as usize * w + xx as usize].0 > z {
                    return None;
                }
            }
            Some(Ridge { x: x as f32 + 0.5, y: y as f32 + 0.5, u, z })
        })
        .collect()
}

/// Stars in the sky: points (local maxima of the detail) far above the noise.
/// Grass, a road or a wall show next to none.
fn stars(l: &Gray, sky: &Sky) -> usize {
    let d = crate::image::sub(l, &blur(l, 1.5));
    let sample: Vec<f32> = d.px.iter().step_by(5).copied().collect();
    let sd = 1.4826 * crate::image::median_mad(&sample).1;
    let (h, w) = (l.h, l.w);
    let mut n = 0;
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let p = y * w + x;
            let v = d.px[p];
            if v > 8.0 * sd && v >= d.px[p - 1] && v >= d.px[p + 1] && v >= d.px[p - w] && v >= d.px[p + w] && sky.is_sky(x as f64, y as f64) {
                n += 1;
            }
        }
    }
    n
}

/// Ridge pixels joined into straight pieces: neighbours (2 px) running the
/// same way (within 15°), one after the other along it. A piece is its line
/// (ends at its outermost pixels) if it has a strong pixel, is long enough to
/// tell a direction, and is straight.
fn chains(pts: &[Ridge], w: usize, h: usize) -> Vec<(Pt, Pt)> {
    let mut grid = vec![u32::MAX; w * h];
    for (i, r) in pts.iter().enumerate() {
        grid[r.y as usize * w + r.x as usize] = i as u32;
    }
    let mut parent: Vec<u32> = (0..pts.len() as u32).collect();
    fn root(p: &mut [u32], mut i: u32) -> u32 {
        while p[i as usize] != i {
            p[i as usize] = p[p[i as usize] as usize];
            i = p[i as usize];
        }
        i
    }
    let cos_lim = 15f32.to_radians().cos();
    for (i, r) in pts.iter().enumerate() {
        let (x, y) = (r.x as i64, r.y as i64);
        for dy in -2i64..=2 {
            for dx in -2i64..=2 {
                if (dy, dx) <= (0, 0) {
                    continue;
                }
                let (xx, yy) = (x + dx, y + dy);
                if xx < 0 || yy < 0 || xx >= w as i64 || yy >= h as i64 {
                    continue;
                }
                let j = grid[yy as usize * w + xx as usize];
                if j == u32::MAX {
                    continue;
                }
                let q = &pts[j as usize];
                if (r.u[0] * q.u[0] + r.u[1] * q.u[1]).abs() < cos_lim {
                    continue;
                }
                // One after the other along the line, not side by side.
                let (ddx, ddy) = (dx as f32, dy as f32);
                if (ddx * r.u[1] - ddy * r.u[0]).abs() > 1.0 {
                    continue;
                }
                let (a, b) = (root(&mut parent, i as u32), root(&mut parent, j));
                if a != b {
                    parent[a as usize] = b;
                }
            }
        }
    }
    let mut groups: std::collections::HashMap<u32, Vec<usize>> = std::collections::HashMap::new();
    for i in 0..pts.len() {
        let r = root(&mut parent, i as u32);
        groups.entry(r).or_default().push(i);
    }
    groups
        .into_values()
        .filter(|g| g.len() >= 5 && g.iter().any(|&i| pts[i].z >= Z_SEED))
        .filter_map(|g| {
            // A line fitted (principal axis), then again to the pixels within
            // 1.5 px of it (a star's spoke or a branch joined on is left out).
            let fit = |idx: &[usize]| -> (f64, f64, Pt) {
                let n = idx.len() as f64;
                let (mx, my) = (idx.iter().map(|&i| pts[i].x as f64).sum::<f64>() / n, idx.iter().map(|&i| pts[i].y as f64).sum::<f64>() / n);
                let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
                for &i in idx {
                    let (dx, dy) = (pts[i].x as f64 - mx, pts[i].y as f64 - my);
                    sxx += dx * dx;
                    syy += dy * dy;
                    sxy += dx * dy;
                }
                let th = 0.5 * (2.0 * sxy).atan2(sxx - syy);
                (mx, my, [th.cos(), th.sin()])
            };
            let (mut mx, mut my, mut u) = fit(&g);
            let mut keep: Vec<usize> = g.clone();
            for _ in 0..3 {
                let k2: Vec<usize> = g.iter().copied().filter(|&i| ((pts[i].x as f64 - mx) * u[1] - (pts[i].y as f64 - my) * u[0]).abs() <= 1.5).collect();
                if k2.len() < 5 {
                    return None;
                }
                keep = k2;
                (mx, my, u) = fit(&keep);
            }
            if (keep.len() as f64) < 0.5 * g.len() as f64 {
                return None;
            }
            let (mut t0, mut t1) = (f64::MAX, f64::MIN);
            for &i in &keep {
                let t = (pts[i].x as f64 - mx) * u[0] + (pts[i].y as f64 - my) * u[1];
                t0 = t0.min(t);
                t1 = t1.max(t);
            }
            (t1 - t0 >= 4.0).then(|| ([mx + t0 * u[0], my + t0 * u[1]], [mx + t1 * u[0], my + t1 * u[1]]))
        })
        .collect()
}

fn seg_len(a: Pt, b: Pt) -> f64 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
}

/// Pieces on one line (within `deg`°, or 12° for a piece under 15 px, and
/// `off` px across), at most `gap` apart, as one segment; repeated until
/// nothing joins. Each with the pieces it was joined from.
fn join(v: Vec<(Pt, Pt)>, deg: f64, off: f64, gap: f64) -> Vec<((Pt, Pt), Vec<(Pt, Pt)>)> {
    let mut parts: Vec<Vec<(Pt, Pt)>> = Vec::new();
    let mut v = v;
    v.sort_by(|p, q| seg_len(q.0, q.1).total_cmp(&seg_len(p.0, p.1)));
    parts.extend(v.iter().map(|&s| vec![s]));
    'again: loop {
        for i in 0..v.len() {
            for j in 0..v.len() {
                if i == j {
                    continue;
                }
                let ((a, b), (c, d)) = (v[i], v[j]);
                let l = seg_len(a, b).max(1e-9);
                let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
                let lj = seg_len(c, d).max(1e-9);
                let uj = [(d[0] - c[0]) / lj, (d[1] - c[1]) / lj];
                // The shorter piece's direction is less sure.
                let tol = if lj < 15.0 { 12f64 } else { deg };
                if (u[0] * uj[0] + u[1] * uj[1]).abs() < tol.to_radians().cos() {
                    continue;
                }
                let across = |p: Pt| ((p[0] - a[0]) * u[1] - (p[1] - a[1]) * u[0]).abs();
                if across(c) > off || across(d) > off {
                    continue;
                }
                let along = |p: Pt| (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1];
                let (j0, j1) = (along(c).min(along(d)), along(c).max(along(d)));
                if j0 > l + gap || j1 < -gap {
                    continue;
                }
                // Through the outermost ends (far apart pieces: the line of
                // one alone strays off the other).
                let ends = [a, b, c, d];
                let lo = ends.iter().copied().min_by(|p, q| along(*p).total_cmp(&along(*q))).unwrap();
                let hi = ends.iter().copied().max_by(|p, q| along(*p).total_cmp(&along(*q))).unwrap();
                v[i] = (lo, hi);
                v.remove(j);
                let pj = parts.remove(j);
                parts[if j < i { i - 1 } else { i }].extend(pj);
                continue 'again;
            }
        }
        return v.into_iter().zip(parts).collect();
    }
}

/// Why a segment is not a trail (for the debug output).
#[derive(Debug)]
#[allow(dead_code)]
enum No {
    Short(f64),
    Ground(f64),
    NotBrighter(f64),
    NoSkyBeside(f64),
    Uneven(f32, f32, f64),
    Dark(f64),
    NotAboveSky(f32),
}

/// A segment checked along its length: the line (the brightest of 3 px
/// across, so a slightly misplaced line still counts) against the sky either
/// side (beyond its width), per px along. Most of it above the horizon; on
/// most of it brighter than both sides by 2 σ (an aircraft's dashes and a
/// faint satellite still are, a row of stars is not); the brighter side at
/// the sky's level (a gap of sky between branches is brighter than the
/// branches either side, not than the sky). Returns the trimmed segment
/// (to where it shows) and its width.
fn check(l: &Gray, sky: &Sky, a: Pt, b: Pt) -> Result<(Pt, Pt, f64), No> {
    // One of middle length that fails px by px (a faint trail, an aircraft's
    // dashes) gets a second chance lit on average as a long one, if it is
    // then as thin and even as a trail.
    check_as(l, sky, a, b, false).or_else(|e| if (SHORT..LONG as f64).contains(&seg_len(a, b)) { check_as(l, sky, a, b, true).map_err(|_| e) } else { Err(e) })
}

fn check_as(l: &Gray, sky: &Sky, a: Pt, b: Pt, second: bool) -> Result<(Pt, Pt, f64), No> {
    let len = seg_len(a, b);
    if len < MIN_LEN {
        return Err(No::Short(len));
    }
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let px = |x: f64, y: f64| -> Option<f32> { (x >= 0.0 && y >= 0.0 && (x as usize) < l.w && (y as usize) < l.h).then(|| l.at(y as usize, x as usize)) };
    // Where it runs by the ground or a tree (below the horizon, or 3 of the
    // 13 px across it far below the sky: one may be a dark pixel or the dip
    // of a gradient) at an end, it is cut off there: a trail running down to
    // the treeline is a trail above it (if that is most of it: the sky's mask
    // is coarse, a bit of a tree's edge above it is no trail). One crossing a
    // tree is checked whole (below: little dark near it).
    {
        let m = len.floor() as usize;
        // Per px along: below the horizon (as many as can be) or how many of
        // the 13 px across are far below the sky.
        let dark: Vec<usize> = (0..=m)
            .map(|i| {
                let (x, y) = (a[0] + i as f64 * u[0], a[1] + i as f64 * u[1]);
                if !sky.is_sky(x, y) {
                    return usize::MAX;
                }
                let (lev, sn) = sky.at(x, y);
                let sn = sky.noise.min(sn);
                (-6i64..=6).filter(|&d| px(x + d as f64 * n[0], y + d as f64 * n[1]).is_some_and(|v| v < lev - 5.0 * sn)).count()
            })
            .collect();
        let clear: Vec<bool> = dark.iter().map(|&d| d < 3).collect();
        let (Some(c0), Some(c1)) = (clear.iter().position(|&c| c), clear.iter().rposition(|&c| c)) else {
            return Err(No::Ground(0.0));
        };
        if c0 > 0 || c1 < m {
            // Mostly by them, or still by them where it is cut to (the fine
            // twigs of a crown the sky's mask takes for sky): a tree's edge or
            // a twig, not a trail.
            // A short piece left by a tree is more likely a lit twig or a
            // trunk's edge.
            if ((c1 - c0) as f64) < 0.5 * m as f64 || ((c1 - c0) as f64) < SHORT {
                return Err(No::Ground((c1 - c0) as f64 / m as f64));
            }
            // (At its ends, by where it was cut: a tree it passes over in
            // the middle is for the dark test below.)
            let e = ((c1 - c0) / 4).max(3);
            let ends: Vec<usize> = dark[c0..=c1].iter().take(e).chain(dark[c0..=c1].iter().rev().take(e)).copied().collect();
            let near = ends.iter().filter(|&&d| d > 0).count() as f64 / ends.len() as f64;
            if near > 0.05 {
                return Err(No::Dark(near));
            }
            let (i0, i1) = (c0 as f64, c1 as f64);
            return check_as(l, sky, [a[0] + i0 * u[0], a[1] + i0 * u[1]], [a[0] + i1 * u[0], a[1] + i1 * u[1]], second);
        }
    }
    let wd = width(l, a, u, n, len);
    let side = wd / 2.0 + 3.0;
    let m = len.floor() as usize;
    let (mut on, mut sky_n, mut both) = (vec![false; m + 1], 0usize, 0usize);
    let mut contr = vec![0f32; m + 1];
    // The contrast on the line itself (the mean of the 3 px across, not the
    // brightest: that is above the sides on plain sky too).
    let mut flat = vec![f32::NAN; m + 1];
    let mut sides: Vec<f32> = Vec::with_capacity(m + 1);
    let mut above = vec![f32::NAN; m + 1];
    for i in 0..=m {
        let (x, y) = (a[0] + i as f64 * u[0], a[1] + i as f64 * u[1]);
        if sky.is_sky(x, y) {
            sky_n += 1;
        }
        let across: Vec<f32> = [-1.0, 0.0, 1.0].iter().filter_map(|&d| px(x + d * n[0], y + d * n[1])).collect();
        let c = across.iter().copied().fold(f32::MIN, f32::max);
        // Each side: the median of 3 px (out from `side`), so a star beside
        // it does not count.
        let side_at = |sg: f64| -> Option<f32> {
            let mut v: Vec<f32> = [0.0, 1.0, 2.0].iter().filter_map(|&e| px(x + sg * (side + e) * n[0], y + sg * (side + e) * n[1])).collect();
            (!v.is_empty()).then(|| crate::image::median(&mut v))
        };
        let (sp, sq) = (side_at(1.0), side_at(-1.0));
        let s = match (sp, sq) {
            (Some(p), Some(q)) => p.max(q),
            (Some(p), None) | (None, Some(p)) => p,
            (None, None) => continue,
        };
        let (lev, sn) = sky.at(x, y);
        on[i] = c > s + 2.0 * sn;
        contr[i] = (c - s) / sn;
        flat[i] = (across.iter().sum::<f32>() / across.len().max(1) as f32 - s) / sn;
        sides.push(s);
        above[i] = (c - lev) / sky.noise.min(sn);
        // The other side like the brighter one (not the ground under the glow over
        // the horizon); at the photo's edge the one side there is.
        if s - sp.unwrap_or(s).min(sq.unwrap_or(s)) <= 4.0 * sn {
            both += 1;
        }
    }
    // Lit where it stands out by 2 σ; a long one where it does on average
    // over a few px (a faint trail dips into the noise here and there).
    let smooth = |on: &mut [bool]| {
        for i in 0..=m {
            let w = &contr[i.saturating_sub(3)..=(i + 3).min(m)];
            on[i] = w.iter().sum::<f32>() / w.len() as f32 > LONG_ON;
        }
    };
    if m + 1 >= LONG {
        smooth(&mut on);
    }
    let n_all = (m + 1) as f64;
    let in_sky = sky_n as f64 / n_all;
    if in_sky < 0.6 {
        return Err(No::Ground(in_sky));
    }
    // Between where it first and last shows (the filter reaches a little
    // past a trail's ends), on most of it; a short one evenly (two stars
    // close together dip between).
    let lit = |on: &[bool]| -> Result<(usize, usize, f64, f64), No> {
        let (Some(i0), Some(i1)) = (on.iter().position(|&o| o), on.iter().rposition(|&o| o)) else {
            return Err(No::NotBrighter(0.0));
        };
        let span = (i1 - i0) as f64;
        if span < MIN_SPAN {
            return Err(No::Short(span));
        }
        let share = on[i0..=i1].iter().filter(|&&o| o).count() as f64 / (span + 1.0);
        if share < if span < SHORT { 0.75 } else { MIN_ON } {
            return Err(No::NotBrighter(share));
        }
        Ok((i0, i1, span, share))
    };
    if second {
        smooth(&mut on);
    }
    let (i0, i1, span, share) = lit(&on)?;
    if (both as f64) < 0.6 * n_all {
        return Err(No::NoSkyBeside(both as f64 / n_all));
    }
    // Nothing dark near it: within 6 px across, at most a tenth of the px
    // far below the sky beside it (branches either side of a gap of sky in
    // a tree's crown, a tree it runs along, the ground).
    if sides.is_empty() {
        return Err(No::NoSkyBeside(0.0));
    }
    let (mut dark, mut all) = (0usize, 0usize);
    for i in 0..=m {
        let (x, y) = (a[0] + i as f64 * u[0], a[1] + i as f64 * u[1]);
        // (The sky's noise, not the cell's: in a tree's crown the branches'
        // edges make the cell's detail look noisy.)
        let (lev, sn) = sky.at(x, y);
        let sn = sky.noise.min(sn);
        for d in -6i64..=6 {
            if let Some(v) = px(x + d as f64 * n[0], y + d as f64 * n[1]) {
                all += 1;
                // No open sky near: as dark as can be.
                if !(v >= lev - 5.0 * sn) {
                    dark += 1;
                }
            }
        }
    }
    let ds = dark as f64 / all.max(1) as f64;
    // A short one right by a tree or the ground is more likely a lit twig.
    if ds > if span < SHORT { 0.02 } else { 0.1 } {
        return Err(No::Dark(ds));
    }
    // Brighter than the sky around (its brighter quarter), not only than
    // what is beside it: a gap of sky between branches or trunks is no
    // brighter than the sky.
    let mut ab: Vec<f32> = above[i0..=i1].iter().copied().filter(|v| v.is_finite()).collect();
    let ab = if ab.is_empty() { 0.0 } else { crate::image::median(&mut ab) };
    if ab < 1.5 {
        return Err(No::NotAboveSky(ab));
    }
    // How it stands out along it (σ): the dimmest fifth and the brightest
    // tenth. A short one evenly and clearly (a few stars in a row are bright
    // at the stars and dim between); none wider than a trail.
    // (A short one inside its ends: any trail fades over its end px, a few
    // stars in a row dip between them.)
    let cut = if span < SHORT { 1 } else { 0 };
    let mut cs: Vec<f32> = contr[i0 + cut..=i1 - cut].to_vec();
    cs.sort_by(|a, b| a.total_cmp(b));
    let q = |f: f64| cs[((cs.len() - 1) as f64 * f).round() as usize];
    let (p20, p90) = (q(0.2), q(0.9));
    let peaks = if span < VERY_SHORT { VERY_SHORT_PEAKS } else { SHORT_PEAKS };
    if wd > MAX_WIDTH
        || (second && (wd > SECOND_WIDTH || p90 > SECOND_PEAKS * p20.max(1.0)))
        || (wd >= WIDE && share < WIDE_ON)
        || (span < SHORT && (p20 < if wd <= 1.0 { THIN_DIM } else { SHORT_DIM } || p90 > peaks * p20))
        || (span < LONG as f64 && p20 < MID_DIM)
    {
        return Err(No::Uneven(p20, p90, wd));
    }
    // A long one evenly too: in pieces of `PIECE` px (an aircraft's dashes
    // and gaps fit in one), most pieces stand out on the line itself. Stars
    // in a row (the Milky Way is full of them) light a few pieces, and the
    // brightest of 3 px across lights all of them.
    if span >= LONG as f64 || second {
        let piece = if span < LONG as f64 { PIECE / 2.0 } else { PIECE };
        let k = ((span / piece).floor() as usize).max(3);
        let mut pieces: Vec<f32> = (0..k)
            .map(|j| {
                let (p0, p1) = (i0 + j * (i1 - i0 + 1) / k, i0 + (j + 1) * (i1 - i0 + 1) / k);
                let v: Vec<f32> = flat[p0..p1].iter().copied().filter(|v| v.is_finite()).collect();
                if v.is_empty() { 0.0 } else { v.iter().sum::<f32>() / v.len() as f32 }
            })
            .collect();
        let mean = pieces.iter().sum::<f32>() / k as f32;
        let med = crate::image::median(&mut pieces);
        if med < EVEN_MIN || med < EVEN_SHARE * mean {
            return Err(No::Uneven(med, mean, wd));
        }
    }
    // Trimmed to the first and last px where it shows.
    let (i0, i1) = (i0 as f64, i1 as f64);
    Ok(([a[0] + i0 * u[0], a[1] + i0 * u[1]], [a[0] + i1 * u[0], a[1] + i1 * u[1]], wd))
}

/// Width of a line (px): where its profile across, medians along it, stays
/// above a quarter of its peak over the sky beside it.
fn width(l: &Gray, a: Pt, u: Pt, n: Pt, len: f64) -> f64 {
    let m = len.ceil().max(2.0) as usize;
    let prof: Vec<f32> = (-10i64..=10)
        .map(|d| {
            let mut s: Vec<f32> = (0..m)
                .filter_map(|i| {
                    let t = len * (i as f64 + 0.5) / m as f64;
                    let (x, y) = (a[0] + t * u[0] + d as f64 * n[0], a[1] + t * u[1] + d as f64 * n[1]);
                    (x >= 0.0 && y >= 0.0 && (x as usize) < l.w && (y as usize) < l.h).then(|| l.at(y as usize, x as usize))
                })
                .collect();
            if s.is_empty() { f32::NAN } else { crate::image::median(&mut s) }
        })
        .collect();
    let side: Vec<f32> = [0usize, 1, 2, 18, 19, 20].iter().map(|&i| prof[i]).filter(|q| q.is_finite()).collect();
    let peak = prof[9..=11].iter().copied().filter(|q| q.is_finite()).fold(f32::MIN, f32::max);
    if side.is_empty() || peak == f32::MIN {
        return 1.0;
    }
    let base = side.iter().sum::<f32>() / side.len() as f32;
    let lim = base + 0.25 * (peak - base);
    let mut half = 0;
    for d in 1..=8usize {
        if prof[10 + d] > lim || prof[10 - d] > lim {
            half = d;
        } else {
            break;
        }
    }
    (2 * half + 1) as f64
}

/// Paint a trail over (photo at `s` times the trail's coordinates) from the
/// sky beside it: its level across the band from both sides, the texture of
/// the noise from beside it (stars left out). Returns the pixels it replaced.
pub fn inpaint(img: &mut Img, t: &Trail, s: f64) -> Patch {
    let (h, w) = (img.h, img.w);
    let ts = Trail { a: [t.a[0] * s, t.a[1] * s], b: [t.b[0] * s, t.b[1] * s], width: t.width * s, ..*t };
    let (u, n) = ts.frame();
    let len = ts.length();
    let hw = (ts.width / 2.0).max(1.0);
    let a = ts.a;
    let px = |x: f64, y: f64| -> Option<[f32; 3]> { (x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h).then(|| img.at(y as usize, x as usize)) };
    // Median of each side per step along the trail.
    let j0 = (-hw).floor() as i64;
    let j1 = (len + hw).ceil() as i64;
    let side = |j: i64, sgn: f64| -> Option<[f32; 3]> {
        let mut v: [Vec<f32>; 3] = Default::default();
        for dj in -3..=3 {
            for d in 2..=6 {
                let (along, off) = ((j + dj) as f64 + 0.5, sgn * (hw + d as f64));
                if let Some(c) = px(a[0] + along * u[0] + off * n[0], a[1] + along * u[1] + off * n[1]) {
                    for k in 0..3 {
                        v[k].push(c[k]);
                    }
                }
            }
        }
        (v[0].len() >= 5).then(|| [0, 1, 2].map(|k| crate::image::median(&mut v[k])))
    };
    let sides: Vec<(Option<[f32; 3]>, Option<[f32; 3]>)> = (j0..=j1).map(|j| (side(j, -1.0), side(j, 1.0))).collect();
    // Noise of the sky beside it, to clip stars out of the copied texture.
    let mut res: Vec<f32> = Vec::new();
    for (k, (l, _)) in sides.iter().enumerate().step_by(3) {
        if let Some(m) = l {
            let along = (j0 + k as i64) as f64 + 0.5;
            if let Some(c) = px(a[0] + along * u[0] - (hw + 3.0) * n[0], a[1] + along * u[1] - (hw + 3.0) * n[1]) {
                res.push(c[1] - m[1]);
            }
        }
    }
    let sig = if res.len() > 8 { crate::image::median_mad(&res).1 } else { 0.0 };
    let corners = [[a[0] - hw * u[0] - hw * n[0], a[1] - hw * u[1] - hw * n[1]], [ts.b[0] + hw * u[0] + hw * n[0], ts.b[1] + hw * u[1] + hw * n[1]], [a[0] - hw * u[0] + hw * n[0], a[1] - hw * u[1] + hw * n[1]], [ts.b[0] + hw * u[0] - hw * n[0], ts.b[1] + hw * u[1] - hw * n[1]]];
    let x0 = corners.iter().map(|c| c[0]).fold(f64::MAX, f64::min).floor().max(0.0) as usize;
    let x1 = (corners.iter().map(|c| c[0]).fold(f64::MIN, f64::max).ceil().max(0.0) as usize).min(w);
    let y0 = corners.iter().map(|c| c[1]).fold(f64::MAX, f64::min).floor().max(0.0) as usize;
    let y1 = (corners.iter().map(|c| c[1]).fold(f64::MIN, f64::max).ceil().max(0.0) as usize).min(h);
    let mut out: Vec<(u32, [f32; 3], [f32; 3])> = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            let (dx, dy) = (x as f64 + 0.5 - a[0], y as f64 + 0.5 - a[1]);
            let along = dx * u[0] + dy * u[1];
            let off = dx * n[0] + dy * n[1];
            if along < -hw || along > len + hw || off.abs() > hw {
                continue;
            }
            let j = ((along.floor() as i64) - j0).clamp(0, sides.len() as i64 - 1) as usize;
            let (l, r) = sides[j];
            let base = match (l, r) {
                (Some(l), Some(r)) => {
                    let f = ((off + hw) / (2.0 * hw)) as f32;
                    [0, 1, 2].map(|k| l[k] + (r[k] - l[k]) * f)
                }
                (Some(c), None) | (None, Some(c)) => c,
                (None, None) => continue,
            };
            // Texture: the pixel just beyond the band on the nearer side, less its side's level.
            let sg = if off < 0.0 { -1.0 } else { 1.0 };
            let q = (x as f64 + 0.5 + sg * (2.0 * hw + 2.0) * n[0], y as f64 + 0.5 + sg * (2.0 * hw + 2.0) * n[1]);
            let lev = if sg < 0.0 { l } else { r };
            let tex = match (px(q.0, q.1), lev) {
                (Some(c), Some(m)) if sig > 0.0 => [0, 1, 2].map(|k| (c[k] - m[k]).clamp(-2.5 * sig, 2.5 * sig)),
                _ => [0.0; 3],
            };
            let old = img.at(y, x);
            out.push(((y * w + x) as u32, old, [0, 1, 2].map(|k| (base[k] + tex[k]).max(0.0))));
        }
    }
    let mut patch = Vec::with_capacity(out.len());
    for (p, old, new) in out {
        img.px[p as usize] = new;
        patch.push((p, old));
    }
    patch
}

/// Put back what `inpaint` replaced.
pub fn restore(img: &mut Img, patch: &Patch) {
    for &(p, c) in patch {
        if let Some(v) = img.px.get_mut(p as usize) {
            *v = c;
        }
    }
}

/// Where a photo (h × w px) should give way to the others: 1 on its trails
/// (a little wider), fading out; None without trails removed.
pub fn avoid_raster(trails: &[Trail], h: usize, w: usize) -> Option<Gray> {
    let on: Vec<&Trail> = trails.iter().filter(|t| t.on).collect();
    if on.is_empty() || h == 0 || w == 0 {
        return None;
    }
    let k = 512.0 / h.max(w) as f64;
    let (mh, mw) = (((h as f64 * k).round() as usize).max(1), ((w as f64 * k).round() as usize).max(1));
    let mut m = Gray::new(mh, mw);
    for t in on {
        let (u, n) = t.frame();
        let len = t.length();
        let hw = t.width / 2.0 + 4.0;
        for y in 0..mh {
            for x in 0..mw {
                let (px, py) = ((x as f64 + 0.5) / k, (y as f64 + 0.5) / k);
                let (dx, dy) = (px - t.a[0], py - t.a[1]);
                let along = dx * u[0] + dy * u[1];
                let off = (dx * n[0] + dy * n[1]).abs();
                if along >= -hw && along <= len + hw && off <= hw.max(1.0 / k) {
                    m.px[y * mw + x] = 1.0;
                }
            }
        }
    }
    let b = blur(&m, 1.0);
    Some(Gray::from_vec(mh, mw, b.px.iter().zip(&m.px).map(|(&b, &v)| (2.0 * b).max(v).min(1.0)).collect()))
}
