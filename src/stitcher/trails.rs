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

/// Angles tried (over 180°), the half-length of the short line a trail is
/// followed along, and how far beside it the sky is compared (px at the
/// working size, about 1000 px across).
const ANGLES: usize = 24;
const HALF: i64 = 7;
const SIDE: f64 = 3.0;
/// Shortest trail kept (px at the working size).
const MIN_LEN: f64 = 16.0;

/// The trails in a photo's sky: satellites, aircraft (also dashed, from
/// their blinking lights) and meteors; not stars, the Milky Way, the
/// horizon's glow or the edges of trees.
///
/// A trail is a thin line brighter than the sky on *both* sides of it. At
/// every pixel, for each of 24 directions, the median along a short line
/// (15 px) is compared with the medians of the lines beside it, 3 px either
/// side, and the brighter side counts: a star fills too little of the line to
/// move its median, and an edge or a gradient (a tree against the sky, the
/// glow at the horizon, the edge of the Milky Way) is brighter on one side
/// only. Pixels that stand out far above what the sky gives around them, and
/// join into a long thin shape in one direction, are a trail. Silhouettes
/// (trees, branches, the ground) and a margin around them are left out, as is
/// what the stars do not show to be sky. Wide trails (a bright aircraft) are
/// found the same way on a copy 3 × smaller.
pub fn find(img: &Img) -> Vec<Trail> {
    if img.h < 64 || img.w < 64 {
        return Vec::new();
    }
    let k = ((img.h.max(img.w) as f64 / 1000.0).round() as usize).max(1);
    let small = if k > 1 { crate::image::block_average(img, k) } else { img.clone() };
    let Some(v) = open_sky(&small) else {
        return Vec::new();
    };
    let mut segs = detect(&v, SURE_LEN);
    // Wide trails, on a copy 3 × smaller (back to the working size).
    let v3 = shrink_nan(&v, 3);
    // (Confirmed at the working size: it must stand clearly above the sky
    // there too. On the smaller copy, stars average into a mottled sky where
    // a few in a row can look like a line.)
    let noise = sky_noise(&v);
    segs.extend(detect(&v3, SURE_LEN / 3.0).into_iter().map(|(a, b, wd)| ([a[0] * 3.0, a[1] * 3.0], [b[0] * 3.0, b[1] * 3.0], wd * 3.0)).filter(|&(a, b, wd)| contrast(&v, a, b, wd / 2.0 + 3.0) >= MIN_WIDE * noise));
    // Pieces of one trail (an aircraft's dashes, a trail crossing a bright
    // star or found at both sizes) joined; the widest width kept.
    let segs = bridge(&v, join(segs));
    // The width measured again at the working size: the smaller copy blurs a
    // thin trail wider. Only a trail wider than that measures (13 px) keeps
    // its width from the smaller copy.
    let segs: Vec<(Pt, Pt, f64)> = segs
        .into_iter()
        .map(|(a, b, wd)| {
            let w1 = width_at(&v, a, b);
            (a, b, if w1 < 13.0 { w1 } else { wd.max(w1) })
        })
        .collect();
    // A short one must also differ in colour from the stars: a clump of
    // stars (in the Milky Way, an open cluster) has their colour, while a
    // satellite lit by the low sun or an aircraft's lights add a colour of
    // their own. A long one is told by its shape alone (a white trail).
    // Or it is far brighter than a clump of faint stars can be.
    let stars = star_chroma(&small);
    let segs: Vec<(Pt, Pt, f64)> = segs
        .into_iter()
        .filter(|&(a, b, wd)| {
            if seg_len(a, b) >= SURE_LEN || stars.is_none() {
                return true;
            }
            let bright = contrast(&v, a, b, wd / 2.0 + 3.0) / noise;
            let col = chroma_of(&small, a, b, wd).map(|c| chroma_dist(c, stars.unwrap()));
            bright >= MIN_BRIGHT || col.is_some_and(|c| c > MIN_CHROMA)
        })
        .collect();
    segs.into_iter()
        .map(|(a, b, wd)| {
            let s = k as f64;
            // A little past the ends and beside it: painting a little more sky
            // over is harmless, leaving a piece of the trail is not.
            let (u, _) = Trail { a, b, width: 0.0, on: true, manual: false }.frame();
            let pad = 1.5;
            let (a, b) = ([a[0] - pad * u[0], a[1] - pad * u[1]], [b[0] + pad * u[0], b[1] + pad * u[1]]);
            Trail { a: [a[0] * s, a[1] * s], b: [b[0] * s, b[1] * s], width: ((wd + 2.0) * s).clamp(3.0, 60.0), on: true, manual: false }
        })
        .collect()
}

/// Shorter trails (px at the working size) need a colour unlike the stars'
/// (chromaticity, L1 distance at least `MIN_CHROMA`).
const SURE_LEN: f64 = 40.0;
const MIN_CHROMA: f32 = 0.12;
/// ... or a contrast of this many times the sky's pixel noise.
const MIN_BRIGHT: f32 = 12.0;
/// A trail found on the 3 × smaller copy stands at least this many times the
/// sky's pixel noise above the sky at the working size (real ones: 7–17).
const MIN_WIDE: f32 = 3.0;

/// The sky's pixel noise in `v` (NaN: not sky): from the differences of
/// neighbouring pixels, robustly.
fn sky_noise(v: &Gray) -> f32 {
    let mut d: Vec<f32> = (0..v.h)
        .step_by(2)
        .flat_map(|y| (0..v.w - 1).map(move |x| (y, x)))
        .filter_map(|(y, x)| {
            let (p, q) = (v.at(y, x), v.at(y, x + 1));
            (p.is_finite() && q.is_finite()).then(|| (p - q).abs())
        })
        .collect();
    if d.is_empty() {
        return 1.0;
    }
    // median |a - b| of two Gaussians = 0.954 σ.
    (crate::image::median(&mut d) / 0.954).max(1e-7)
}

/// Chromaticity (r, g, b summing to 1) of a colour above the sky.
fn chroma(e: [f32; 3]) -> Option<[f32; 3]> {
    let s = e[0].max(0.0) + e[1].max(0.0) + e[2].max(0.0);
    (s > 0.0).then(|| e.map(|c| c.max(0.0) / s))
}

fn chroma_dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()
}

/// The stars' typical colour above the sky: their peaks (local maxima well
/// above the noise) less the sky around, summed.
fn star_chroma(img: &Img) -> Option<[f32; 3]> {
    let bg = blur(img, 4.0);
    let l = img.luminance();
    let lb = bg.luminance();
    let (h, w) = (img.h, img.w);
    let d: Vec<f32> = l.px.iter().zip(&lb.px).map(|(a, b)| a - b).collect();
    let sample: Vec<f32> = d.iter().step_by(7).copied().collect();
    let sigma = crate::image::median_mad(&sample).1.max(1e-7);
    let mut sum = [0f64; 3];
    let mut n = 0;
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let p = y * w + x;
            if d[p] > 10.0 * sigma && d[p] >= d[p - 1] && d[p] >= d[p + 1] && d[p] >= d[p - w] && d[p] >= d[p + w] {
                let (c, b) = (img.px[p], bg.px[p]);
                for k in 0..3 {
                    sum[k] += (c[k] - b[k]) as f64;
                }
                n += 1;
            }
        }
    }
    if n < 20 {
        return None;
    }
    chroma(sum.map(|v| v as f32))
}

/// The colour a trail a → b (px of `img`) adds over the sky beside it, as a
/// chromaticity.
fn chroma_of(img: &Img, a: Pt, b: Pt, wd: f64) -> Option<[f32; 3]> {
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let len = t.length();
    let med = |d: f64, spread: &[f64]| -> [f32; 3] {
        let mut v: [Vec<f32>; 3] = Default::default();
        for k in 0..=len.ceil() as usize {
            for &dd in spread {
                let (x, y) = (a[0] + k as f64 * u[0] + (d + dd) * n[0], a[1] + k as f64 * u[1] + (d + dd) * n[1]);
                if x >= 0.0 && y >= 0.0 && (x as usize) < img.w && (y as usize) < img.h {
                    let c = img.at(y as usize, x as usize);
                    for i in 0..3 {
                        v[i].push(c[i]);
                    }
                }
            }
        }
        [0, 1, 2].map(|i| if v[i].is_empty() { f32::NAN } else { crate::image::median(&mut v[i]) })
    };
    let side = wd / 2.0 + 4.0;
    let (c, l, r) = (med(0.0, &[0.0]), med(side, &[0.0, 1.0]), med(-side, &[0.0, -1.0]));
    let e = [0, 1, 2].map(|i| c[i] - (l[i] + r[i]) / 2.0);
    if e.iter().any(|v| !v.is_finite()) {
        return None;
    }
    chroma(e)
}

/// The photo's luminance where it is open sky, NaN elsewhere: above the
/// horizon, where stars show (`star_cells`), not within 4 px of the photo's
/// edge, and not on or within 3 px of anything
/// clearly darker than the sky around it (trees, branches, wires, the ground).
fn open_sky(img: &Img) -> Option<Gray> {
    let l = img.luminance();
    let (h, w) = (l.h, l.w);
    // Sky by its stars: 5 or more in a cell and the cells around it.
    const S: usize = 32;
    let pts = star_cells(&l, S);
    let (sh, sw) = (h.div_ceil(S), w.div_ceil(S));
    let starry: Vec<bool> = (0..sh * sw)
        .map(|k| {
            let (cy, cx) = (k / sw, k % sw);
            let mut n = 0;
            for yy in cy.saturating_sub(1)..=(cy + 1).min(sh - 1) {
                for xx in cx.saturating_sub(1)..=(cx + 1).min(sw - 1) {
                    n += pts[yy * sw + xx];
                }
            }
            n >= 5
        })
        .collect();
    if !starry.iter().any(|&b| b) {
        return None;
    }
    // Also above the horizon (searched from the top), a cell away from it:
    // lights on the ground and the glow along the horizon are thin and bright
    // too, and the stars' cells reach a little over the horizon.
    let (above, _) = crate::stacker::detect_sky(img, 96, None, 0.01);
    let horizon_sky = |y: usize, x: usize| {
        let (sy, sx) = ((y * above.h / h).min(above.h - 1), (x * above.w / w).min(above.w - 1));
        (sy.saturating_sub(1)..=(sy + 1).min(above.h - 1)).all(|yy| (sx.saturating_sub(1)..=(sx + 1).min(above.w - 1)).all(|xx| above.at(yy, xx)))
    };
    // Not at the photo's edge either (the lines beside a trail must fit).
    let star_sky = |y: usize, x: usize| starry[(y / S) * sw + x / S] && horizon_sky(y, x) && y >= 4 && x >= 4 && y + 4 < h && x + 4 < w;
    // Per 32-px cell: the sky's level (the upper quartile: a silhouette may
    // fill most of a cell, the sky is the brighter part) and its noise.
    const C: usize = 32;
    let hp = crate::image::sub(&l, &blur(&l, 1.5));
    let (ch, cw) = (h.div_ceil(C), w.div_ceil(C));
    let cells: Vec<(f32, f32)> = (0..ch * cw)
        .into_par_iter()
        .map(|c| {
            let (cy, cx) = (c / cw, c % cw);
            let ps: Vec<usize> = (cy * C..((cy + 1) * C).min(h)).flat_map(|y| (cx * C..((cx + 1) * C).min(w)).map(move |x| y * w + x)).filter(|&p| star_sky(p / w, p % w)).collect();
            if ps.len() < C * C / 4 {
                return (f32::NAN, f32::NAN);
            }
            let mut v: Vec<f32> = ps.iter().map(|&p| l.px[p]).collect();
            let q = v.len() * 3 / 4;
            let lev = *v.select_nth_unstable_by(q, |a, b| a.total_cmp(b)).1;
            let n: Vec<f32> = ps.iter().map(|&p| hp.px[p]).collect();
            (lev, crate::image::median_mad(&n).1)
        })
        .collect();
    // The brightest level of the cells around (a tree crown filling a cell
    // pulls its own level down), and their typical noise.
    let around = |y: usize, x: usize| -> (f32, f32) {
        let (cy, cx) = (y / C, x / C);
        let (mut lev, mut ns) = (f32::NAN, Vec::with_capacity(9));
        for yy in cy.saturating_sub(1)..=(cy + 1).min(ch - 1) {
            for xx in cx.saturating_sub(1)..=(cx + 1).min(cw - 1) {
                let (l, n) = cells[yy * cw + xx];
                if l.is_finite() {
                    if !(l <= lev) {
                        lev = l;
                    }
                    ns.push(n);
                }
            }
        }
        if ns.is_empty() {
            return (f32::NAN, f32::NAN);
        }
        (lev, crate::image::median(&mut ns))
    };
    // Dark: clearly below the sky's level. The noise of a single pixel is
    // larger than the high-pass's; 8 × keeps the noise of the sky itself out.
    let dark: Vec<bool> = (0..h * w)
        .into_par_iter()
        .map(|p| {
            let (y, x) = (p / w, p % w);
            if !star_sky(y, x) {
                return true;
            }
            let (lev, n) = around(y, x);
            !lev.is_finite() || l.px[p] < lev - 8.0 * n
        })
        .collect();
    // 3 px around anything dark left out too (the sides of a line must be sky).
    let r = 3i64;
    let px: Vec<f32> = (0..h * w)
        .into_par_iter()
        .map(|p| {
            let (y, x) = ((p / w) as i64, (p % w) as i64);
            for yy in (y - r).max(0)..=(y + r).min(h as i64 - 1) {
                for xx in (x - r).max(0)..=(x + r).min(w as i64 - 1) {
                    if dark[yy as usize * w + xx as usize] {
                        return f32::NAN;
                    }
                }
            }
            l.px[p]
        })
        .collect();
    let v = Gray::from_vec(h, w, px);
    v.px.iter().any(|q| q.is_finite()).then_some(v)
}

/// Stars per `c`-px cell: sharp points (local maxima of the fine detail)
/// standing 8 × the cell's own noise above it. Grass and leaves have texture
/// as fine, but not points this far above their own noise.
fn star_cells(l: &Gray, c: usize) -> Vec<usize> {
    let (h, w) = (l.h, l.w);
    let hp = crate::image::sub(l, &blur(l, 1.5));
    let (ch, cw) = (h.div_ceil(c), w.div_ceil(c));
    (0..ch * cw)
        .into_par_iter()
        .map(|k| {
            let (cy, cx) = (k / cw, k % cw);
            let (y0, y1, x0, x1) = (cy * c, ((cy + 1) * c).min(h), cx * c, ((cx + 1) * c).min(w));
            let v: Vec<f32> = (y0..y1).flat_map(|y| (x0..x1).map(move |x| y * w + x)).map(|p| hp.px[p]).collect();
            let n = crate::image::median_mad(&v).1.max(1e-7);
            let mut count = 0;
            for y in y0.max(1)..y1.min(h - 1) {
                for x in x0.max(1)..x1.min(w - 1) {
                    let p = y * w + x;
                    let q = hp.px[p];
                    if q > 8.0 * n && q >= hp.px[p - 1] && q >= hp.px[p + 1] && q >= hp.px[p - w] && q >= hp.px[p + w] {
                        count += 1;
                    }
                }
            }
            count
        })
        .collect()
}

/// Block averages of `k` × `k` pixels; NaN where any of them is NaN.
fn shrink_nan(v: &Gray, k: usize) -> Gray {
    let (h, w) = (v.h / k, v.w / k);
    Gray::from_vec(
        h,
        w,
        (0..h * w)
            .map(|p| {
                let (y, x) = (p / w, p % w);
                let mut s = 0.0;
                for yy in y * k..(y + 1) * k {
                    for xx in x * k..(x + 1) * k {
                        s += v.at(yy, xx);
                    }
                }
                s / (k * k) as f32
            })
            .collect(),
    )
}

/// Trails in `v` (luminance, NaN: not open sky): segments (px of `v`) and
/// widths. One shorter than `sure` must also be thin and in quiet sky.
fn detect(v: &Gray, sure: f64) -> Vec<(Pt, Pt, f64)> {
    let (h, w) = (v.h, v.w);
    if h < 4 * HALF as usize || w < 4 * HALF as usize {
        return Vec::new();
    }
    let pass = Pass { half: HALF, angles: ANGLES, seed: Z_SEED, grow: Z_GROW };
    let (best, dir) = line_test(v, &pass);
    let z = zscores(&best, h, w);
    trace(v, &z, &dir, &pass, sure)
}

/// A line test: half its length (px) and the directions tried over 180°.
struct Pass {
    half: i64,
    angles: usize,
    /// z-scores a trail's pixels must reach somewhere (`seed`), and that its
    /// other pixels must keep (`grow`).
    seed: f32,
    grow: f32,
}

impl Pass {
    fn dir(&self, a: u8) -> (Pt, Pt) {
        let th = std::f64::consts::PI * a as f64 / self.angles as f64;
        ([th.cos(), th.sin()], [-th.sin(), th.cos()])
    }
    /// Directions within one step of each other.
    fn near(&self, a: u8, b: u8) -> bool {
        let d = (a as i64 - b as i64).rem_euclid(self.angles as i64);
        d.min(self.angles as i64 - d) <= 1
    }
}

/// The line test at every pixel: the median along the
/// line through its centre, less the brighter of the medians beside it
/// (`SIDE` px either side), in the direction where it is largest; and that
/// direction.
fn line_test(v: &Gray, pass: &Pass) -> (Vec<f32>, Vec<u8>) {
    let (h, w) = (v.h, v.w);
    let half = pass.half;
    let at = |x: f64, y: f64| -> f32 {
        let (xi, yi) = (x.floor(), y.floor());
        if xi < 0.0 || yi < 0.0 || xi >= w as f64 || yi >= h as f64 { f32::NAN } else { v.px[yi as usize * w + xi as usize] }
    };
    // The median along the line through (cx, cy), NaN if any of it is not sky.
    let median_at = |cx: f64, cy: f64, u: Pt| -> f32 {
        let mut s = [0f32; (2 * HALF + 1) as usize];
        let n = (2 * half + 1) as usize;
        for (i, t) in (-half..=half).enumerate() {
            let q = at(cx + t as f64 * u[0], cy + t as f64 * u[1]);
            if !q.is_finite() {
                return f32::NAN;
            }
            s[i] = q;
        }
        *s[..n].select_nth_unstable_by(half as usize, |a, b| a.total_cmp(b)).1
    };
    (0..h * w)
        .into_par_iter()
        .map(|p| {
            if !v.px[p].is_finite() {
                return (f32::NAN, 0u8);
            }
            let (cx, cy) = ((p % w) as f64 + 0.5, (p / w) as f64 + 0.5);
            let (mut best, mut bd) = (f32::NAN, 0u8);
            for a in 0..pass.angles as u8 {
                let (u, n) = pass.dir(a);
                let m = median_at(cx, cy, u);
                if !m.is_finite() {
                    continue;
                }
                let l = median_at(cx + SIDE * n[0], cy + SIDE * n[1], u);
                let r = median_at(cx - SIDE * n[0], cy - SIDE * n[1], u);
                let d = m - l.max(r);
                if d > best || (best.is_nan() && d.is_finite()) {
                    best = d;
                    bd = a;
                }
            }
            (best, bd)
        })
        .unzip()
}

/// How far each pixel's line test stands out against what the sky around it
/// gives (per 48-px cell: the brighter sky near the horizon is noisier).
fn zscores(best: &[f32], h: usize, w: usize) -> Vec<f32> {
    const C: usize = 48;
    let (ch, cw) = (h.div_ceil(C), w.div_ceil(C));
    let stats: Vec<(f32, f32)> = (0..ch * cw)
        .into_par_iter()
        .map(|c| {
            let (cy, cx) = (c / cw, c % cw);
            let s: Vec<f32> = (cy * C..((cy + 1) * C).min(h)).flat_map(|y| (cx * C..((cx + 1) * C).min(w)).map(move |x| y * w + x)).map(|p| best[p]).filter(|q| q.is_finite()).collect();
            if s.len() < C * C / 8 { (f32::NAN, f32::NAN) } else { crate::image::median_mad(&s) }
        })
        .collect();
    // A cell with too little sky of its own borrows from its neighbours.
    let stat = |y: usize, x: usize| -> (f32, f32) {
        let (cy, cx) = (y / C, x / C);
        let own = stats[cy * cw + cx];
        if own.0.is_finite() && own.1 > 0.0 {
            return own;
        }
        let mut v: Vec<(f32, f32)> = Vec::new();
        for yy in cy.saturating_sub(1)..=(cy + 1).min(ch - 1) {
            for xx in cx.saturating_sub(1)..=(cx + 1).min(cw - 1) {
                let s = stats[yy * cw + xx];
                if s.0.is_finite() && s.1 > 0.0 {
                    v.push(s);
                }
            }
        }
        v.sort_by(|a, b| b.1.total_cmp(&a.1)); // the noisiest: no false trails
        v.first().copied().unwrap_or((f32::NAN, f32::NAN))
    };
    (0..h * w)
        .into_par_iter()
        .map(|p| {
            let (m, s) = stat(p / w, p % w);
            if best[p].is_finite() && m.is_finite() { (best[p] - m) / s } else { f32::NAN }
        })
        .collect()
}

/// The trails the z-scores of one pass show: seeds well out of the noise,
/// grown through weaker pixels of nearly the same direction (a faint trail
/// fades in and out along its length), then checked one by one.
fn trace(v: &Gray, z: &[f32], dir: &[u8], pass: &Pass, sure: f64) -> Vec<(Pt, Pt, f64)> {
    let (h, w) = (v.h, v.w);
    let mut seen = vec![false; h * w];
    let mut out = Vec::new();
    let mut stack = Vec::new();
    let mut comp: Vec<usize> = Vec::new();
    for p0 in 0..h * w {
        if seen[p0] || !(z[p0] > pass.seed) {
            continue;
        }
        comp.clear();
        stack.push(p0);
        seen[p0] = true;
        let d0 = dir[p0];
        while let Some(p) = stack.pop() {
            comp.push(p);
            let (y, x) = (p / w, p % w);
            for yy in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for xx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let q = yy * w + xx;
                    if !seen[q] && z[q] > pass.grow && pass.near(dir[q], d0) {
                        seen[q] = true;
                        stack.push(q);
                    }
                }
            }
            if comp.len() > 50_000 {
                break;
            }
        }
        stack.clear();
        let Some(s) = line_of(&comp, w, &pass.dir(d0).0) else {
            continue;
        };
        // A faint trail fades in and out of the noise: followed on along its
        // line past both ends while it still stands out.
        let s = (extend(z, dir, w, h, s.1, s.0, d0, pass), extend(z, dir, w, h, s.0, s.1, d0, pass));
        let wd = width_at(v, s.0, s.1);
        let len = seg_len(s.0, s.1);
        // Long against its width across: a row of bright stars with their
        // halos (the Pleiades) is a thin group of pixels too, but wide.
        if len < 4.0 * wd {
            continue;
        }
        // In open sky: sky showing between tree trunks or crowns is a bright
        // strip between dark sides; the band to at least one side of a trail
        // holds no silhouette (masked out of `v`). A trail along the treeline
        // has the trees on one side only.
        let half = (wd + 5.0).max(6.0);
        if masked_share(v, s.0, s.1, half, 1.0).min(masked_share(v, s.0, s.1, half, -1.0)) >= 0.1 {
            continue;
        }
        // Brighter than the open sky, even along its length, thin; and a
        // short one also in quiet sky.
        if above_sky(v, s.0, s.1) && even_along(v, s.0, s.1, wd) && (len >= sure || (wd <= 3.0 && busy(z, w, h, s.0, s.1, wd) < MAX_BUSY)) {
            out.push((s.0, s.1, wd));
        }
    }
    out
}

/// The end `b` of the trail from `a`, moved on along the line while pixels
/// on it (or 1 px beside) stand out by `Z_ON` in nearly the same direction,
/// over gaps of up to 8 px.
fn extend(z: &[f32], dir: &[u8], w: usize, h: usize, a: Pt, b: Pt, d0: u8, pass: &Pass) -> Pt {
    let l = seg_len(a, b).max(1e-9);
    let (u, n) = ([(b[0] - a[0]) / l, (b[1] - a[1]) / l], [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]);
    let near_dir = |q: u8| pass.near(q, d0);
    let mut last = 0.0;
    let mut t = 1.0;
    while t - last <= 8.0 && t < 2000.0 {
        let on = [-1.0, 0.0, 1.0].iter().any(|&d| {
            let (x, y) = (b[0] + t * u[0] + d * n[0], b[1] + t * u[1] + d * n[1]);
            if x < 0.0 || y < 0.0 || x as usize >= w || y as usize >= h {
                return false;
            }
            let p = y as usize * w + x as usize;
            z[p] > Z_ON && near_dir(dir[p])
        });
        if on {
            last = t;
        }
        t += 1.0;
    }
    [b[0] + last * u[0], b[1] + last * u[1]]
}

const Z_ON: f32 = 2.0;

/// A short trail must stand in quiet sky: among the stars of the Milky Way
/// many lines pass the test by chance (stars side by side), and with them
/// the clumps of stars that do look like a short trail.
const MAX_BUSY: f64 = 0.015;

/// Share of the pixels beside a → b (4 … 15 px out, either side) that pass
/// the line test themselves (`Z_GROW`, any direction).
fn busy(z: &[f32], w: usize, h: usize, a: Pt, b: Pt, wd: f64) -> f64 {
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let (mut hit, mut all) = (0usize, 0usize);
    let d0 = (wd / 2.0 + 4.0).round() as i64;
    for k in 0..=t.length().ceil() as usize {
        for d in d0..=d0 + 11 {
            for sg in [-1.0, 1.0] {
                let (x, y) = (a[0] + k as f64 * u[0] + sg * d as f64 * n[0], a[1] + k as f64 * u[1] + sg * d as f64 * n[1]);
                if x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h {
                    let q = z[y as usize * w + x as usize];
                    if q.is_finite() {
                        all += 1;
                        if q > Z_GROW {
                            hit += 1;
                        }
                    }
                }
            }
        }
    }
    hit as f64 / all.max(1) as f64
}

/// z-scores (in the noise of the line test) a trail's pixels must reach
/// somewhere, and that its other pixels must keep.
const Z_SEED: f32 = 8.0;
const Z_GROW: f32 = 3.5;

/// The segment a group of pixels forms, if it is a trail: long (`MIN_LEN`),
/// thin (5 × longer than wide) and along the direction its pixels were found
/// in (within 15°).
fn line_of(comp: &[usize], w: usize, u0: &Pt) -> Option<(Pt, Pt)> {
    if comp.len() < 6 {
        return None;
    }
    let n = comp.len() as f64;
    let xy = |p: usize| ((p % w) as f64 + 0.5, (p / w) as f64 + 0.5);
    let (mx, my) = comp.iter().fold((0.0, 0.0), |(sx, sy), &p| (sx + xy(p).0, sy + xy(p).1));
    let (mx, my) = (mx / n, my / n);
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for &p in comp {
        let (dx, dy) = (xy(p).0 - mx, xy(p).1 - my);
        sxx += dx * dx;
        syy += dy * dy;
        sxy += dx * dy;
    }
    let (sxx, syy, sxy) = (sxx / n, syy / n, sxy / n);
    let tr = sxx + syy;
    let disc = (tr * tr / 4.0 - (sxx * syy - sxy * sxy)).max(0.0).sqrt();
    let (l1, l2) = (tr / 2.0 + disc, (tr / 2.0 - disc).max(0.0));
    let ang = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let u = [ang.cos(), ang.sin()];
    let along: Vec<f64> = comp.iter().map(|&p| (xy(p).0 - mx) * u[0] + (xy(p).1 - my) * u[1]).collect();
    let (t0, t1) = along.iter().fold((f64::MAX, f64::MIN), |(lo, hi), &t| (lo.min(t), hi.max(t)));
    let agree = (u[0] * u0[0] + u[1] * u0[1]).abs() > (15f64).to_radians().cos();
    (t1 - t0 >= MIN_LEN && l1.sqrt() >= 5.0 * l2.sqrt().max(0.4) && agree).then(|| ([mx + t0 * u[0], my + t0 * u[1]], [mx + t1 * u[0], my + t1 * u[1]]))
}

/// Width of a trail (px of `v`): where its profile across, medians along it,
/// stays above a quarter of its peak over the sky beside it.
fn width_at(v: &Gray, a: Pt, b: Pt) -> f64 {
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let len = t.length();
    let m = len.ceil().max(2.0) as usize;
    let prof: Vec<f32> = (-8i64..=8)
        .map(|d| {
            let mut s: Vec<f32> = (0..m)
                .filter_map(|i| {
                    let s = len * (i as f64 + 0.5) / m as f64;
                    let (x, y) = (a[0] + s * u[0] + d as f64 * n[0], a[1] + s * u[1] + d as f64 * n[1]);
                    (x >= 0.0 && y >= 0.0 && (x as usize) < v.w && (y as usize) < v.h).then(|| v.at(y as usize, x as usize)).filter(|q| q.is_finite())
                })
                .collect();
            if s.is_empty() { f32::NAN } else { crate::image::median(&mut s) }
        })
        .collect();
    let side: Vec<f32> = [0usize, 1, 2, 14, 15, 16].iter().map(|&i| prof[i]).filter(|q| q.is_finite()).collect();
    let peak = prof[7..=9].iter().copied().filter(|q| q.is_finite()).fold(f32::MIN, f32::max);
    if side.is_empty() || peak == f32::MIN {
        return 1.0;
    }
    let base = side.iter().sum::<f32>() / side.len() as f32;
    let lim = base + 0.25 * (peak - base);
    let mut half = 0;
    for d in 1..=6usize {
        if prof[8 + d] > lim || prof[8 - d] > lim {
            half = d;
        }
    }
    (2 * half + 1) as f64
}

/// The line a → b is brighter than the sky around it (the upper quartile
/// of the open sky within 12 px, the line's own band left out). Sky showing
/// between dark trunks or branches is brighter than its sides, but not than
/// the open sky: a trail adds its light to the sky.
fn above_sky(v: &Gray, a: Pt, b: Pt) -> bool {
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let len = t.length();
    let mut line: Vec<f32> = (0..=len.ceil() as usize)
        .filter_map(|k| {
            let (x, y) = (a[0] + k as f64 * u[0], a[1] + k as f64 * u[1]);
            (x >= 0.0 && y >= 0.0 && (x as usize) < v.w && (y as usize) < v.h).then(|| v.at(y as usize, x as usize)).filter(|q| q.is_finite())
        })
        .collect();
    let mut around: Vec<f32> = Vec::new();
    for k in (0..=len.ceil() as usize).step_by(2) {
        for d in (4..=12).step_by(2) {
            for sg in [-1.0, 1.0] {
                let (x, y) = (a[0] + k as f64 * u[0] + sg * d as f64 * n[0], a[1] + k as f64 * u[1] + sg * d as f64 * n[1]);
                if x >= 0.0 && y >= 0.0 && (x as usize) < v.w && (y as usize) < v.h {
                    let q = v.at(y as usize, x as usize);
                    if q.is_finite() {
                        around.push(q);
                    }
                }
            }
        }
    }
    if line.len() < 4 || around.len() < 8 {
        return false;
    }
    let q75 = crate::image::quantile(&mut around, 0.75);
    crate::image::median(&mut line) > q75
}

/// The line a → b stands out along its whole length, not in one place: of
/// its four quarters, at least three stand above the sky beside them by
/// 0.3 × what the quarters typically do. A clump of stars (an open cluster)
/// is bright in its middle only; a trail crossing a bright star stays even
/// in its other quarters. And thin across: no more light 3 px beside it
/// than 8 px beside it (a trail's light ends at its edge; a clump of stars
/// or a galaxy fades out slowly).
fn even_along(v: &Gray, a: Pt, b: Pt, wd: f64) -> bool {
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let len = t.length();
    let side = wd / 2.0 + 3.0;
    let med = |k0: f64, k1: f64, d: f64| -> f32 {
        let mut s: Vec<f32> = (k0.floor() as i64..=k1.ceil() as i64)
            .filter_map(|k| {
                let (x, y) = (a[0] + k as f64 * u[0] + d * n[0], a[1] + k as f64 * u[1] + d * n[1]);
                (x >= 0.0 && y >= 0.0 && (x as usize) < v.w && (y as usize) < v.h).then(|| v.at(y as usize, x as usize)).filter(|q| q.is_finite())
            })
            .collect();
        if s.is_empty() { f32::NAN } else { crate::image::median(&mut s) }
    };
    let c: Vec<f32> = (0..4)
        .map(|q| {
            let (k0, k1) = (len * q as f64 / 4.0, len * (q + 1) as f64 / 4.0);
            med(k0, k1, 0.0) - med(k0, k1, side).max(med(k0, k1, -side))
        })
        .collect();
    if c.iter().any(|q| !q.is_finite()) {
        return false;
    }
    let mut s = c.clone();
    let typical = crate::image::median(&mut s);
    if !(typical > 0.0 && c.iter().filter(|&&q| q > 0.3 * typical).count() >= 3) {
        return false;
    }
    let (centre, near, far) = (med(0.0, len, 0.0), med(0.0, len, side).max(med(0.0, len, -side)), med(0.0, len, side + 5.0).max(med(0.0, len, -side - 5.0)));
    near - far < 0.35 * (centre - far)
}

/// Share of the band `half` px to one side of a → b (`side` ±1) that is not
/// open sky (NaN in `v`, or past the photo's edge).
fn masked_share(v: &Gray, a: Pt, b: Pt, half: f64, side: f64) -> f64 {
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let n = [n[0] * side, n[1] * side];
    let (mut hit, mut all) = (0usize, 0usize);
    for k in 0..=t.length().ceil() as usize {
        for d in 1..=half as i64 {
            let (x, y) = (a[0] + k as f64 * u[0] + d as f64 * n[0], a[1] + k as f64 * u[1] + d as f64 * n[1]);
            all += 1;
            if !(x >= 0.0 && y >= 0.0 && (x as usize) < v.w && (y as usize) < v.h && v.at(y as usize, x as usize).is_finite()) {
                hit += 1;
            }
        }
    }
    hit as f64 / all.max(1) as f64
}

/// How far the line a → b stands above the brighter side of the sky beside
/// it (`side` px out): medians along it.
fn contrast(v: &Gray, a: Pt, b: Pt, side: f64) -> f32 {
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let len = t.length();
    let med = |d: f64| -> f32 {
        let mut s: Vec<f32> = (0..=len.ceil() as usize)
            .filter_map(|k| {
                let (x, y) = (a[0] + k as f64 * u[0] + d * n[0], a[1] + k as f64 * u[1] + d * n[1]);
                (x >= 0.0 && y >= 0.0 && (x as usize) < v.w && (y as usize) < v.h).then(|| v.at(y as usize, x as usize)).filter(|q| q.is_finite())
            })
            .collect();
        if s.len() < 8 { f32::NAN } else { crate::image::median(&mut s) }
    };
    med(0.0) - med(side).max(med(-side))
}

/// Pieces of one faint trail, on one line (within 2°, 2.5 px across) however
/// far apart, joined where the sky between them still shows it: along the
/// whole gap, the line stands above the sky beside it by a third of what the
/// pieces do. (A faint trail fades in and out of the noise; over a long gap
/// the median along it still tells.) Then each end is followed on the same way.
fn bridge(v: &Gray, mut segs: Vec<(Pt, Pt, f64)>) -> Vec<(Pt, Pt, f64)> {
    segs.sort_by(|p, q| seg_len(q.0, q.1).total_cmp(&seg_len(p.0, p.1)));
    'again: loop {
        for i in 0..segs.len() {
            for j in i + 1..segs.len() {
                let ((a, b, wi), (c, d, wj)) = (segs[i], segs[j]);
                let l = seg_len(a, b).max(1e-9);
                let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
                let lj = seg_len(c, d).max(1e-9);
                let q = [(d[0] - c[0]) / lj, (d[1] - c[1]) / lj];
                if (u[0] * q[0] + u[1] * q[1]).abs() < (2f64).to_radians().cos() {
                    continue;
                }
                let along = |p: Pt| (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1];
                let across = |p: Pt| (-(p[0] - a[0]) * u[1] + (p[1] - a[1]) * u[0]).abs();
                if across(c) > 2.5 || across(d) > 2.5 {
                    continue;
                }
                let (j0, j1) = (along(c).min(along(d)), along(c).max(along(d)));
                let at = |t: f64| [a[0] + t * u[0], a[1] + t * u[1]];
                // The gap between them.
                let (g0, g1) = if j0 > l { (l, j0) } else if j1 < 0.0 { (j1, 0.0) } else { (0.0, 0.0) };
                if g1 - g0 > 8.0 {
                    let side = wi.max(wj) / 2.0 + 3.0;
                    let pieces = contrast(v, a, b, side).min(contrast(v, c, d, side));
                    let gap = contrast(v, at(g0 + 2.0), at(g1 - 2.0), side);
                    if !(pieces > 0.0 && gap > pieces / 3.0) {
                        continue;
                    }
                }
                segs[i] = (at(j0.min(0.0)), at(j1.max(l)), wi.max(wj));
                segs.remove(j);
                continue 'again;
            }
        }
        break;
    }
    // Each end followed on, 10 px at a time, while the next 40 px still
    // stand above the sky beside them by half what the trail does.
    for sg in segs.iter_mut() {
        let (a, b, wd) = *sg;
        let side = wd / 2.0 + 3.0;
        let c = contrast(v, a, b, side);
        if !(c > 0.0) {
            continue;
        }
        let on = |p: Pt, q: Pt| {
            let l = seg_len(p, q).max(1e-9);
            let u = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
            let mut e = q;
            for _ in 0..200 {
                let far = [e[0] + 40.0 * u[0], e[1] + 40.0 * u[1]];
                if !(contrast(v, e, far, side) > c / 2.0) {
                    break;
                }
                e = [e[0] + 10.0 * u[0], e[1] + 10.0 * u[1]];
            }
            e
        };
        let nb = on(a, b);
        let na = on(b, a);
        *sg = (na, nb, wd);
    }
    segs
}

fn seg_len(a: Pt, b: Pt) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// Segments on one line (directions within 4°, 2 px apart across, up to 25 px
/// apart along: an aircraft's dashes) joined, and those inside a longer one's
/// band dropped; the widest width kept.
fn join(mut v: Vec<(Pt, Pt, f64)>) -> Vec<(Pt, Pt, f64)> {
    v.sort_by(|p, q| seg_len(q.0, q.1).total_cmp(&seg_len(p.0, p.1)));
    loop {
        let mut done = true;
        'outer: for i in 0..v.len() {
            for j in 0..v.len() {
                if i == j {
                    continue;
                }
                let (a, b, wi) = v[i];
                let l = seg_len(a, b).max(1e-9);
                let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
                let (c, d, wj) = v[j];
                let lj = seg_len(c, d).max(1e-9);
                let q = [(d[0] - c[0]) / lj, (d[1] - c[1]) / lj];
                // Directions agree (a short piece's is less certain).
                let tol = if lj.min(l) < 2.0 * MIN_LEN { 10f64 } else { 4.0 };
                if (u[0] * q[0] + u[1] * q[1]).abs() < tol.to_radians().cos() {
                    continue;
                }
                let along = |p: Pt| (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1];
                let across = |p: Pt| (-(p[0] - a[0]) * u[1] + (p[1] - a[1]) * u[0]).abs();
                let off = 3.0 + 0.5 * wi.max(wj);
                if across(c) > off || across(d) > off {
                    continue;
                }
                let (j0, j1) = (along(c).min(along(d)), along(c).max(along(d)));
                if j0 > l + 25.0 || j1 < -25.0 {
                    continue;
                }
                let (lo, hi) = (j0.min(0.0), j1.max(l));
                let at = |t: f64| [a[0] + t * u[0], a[1] + t * u[1]];
                v[i] = (at(lo), at(hi), wi.max(wj));
                v.remove(j);
                done = false;
                break 'outer;
            }
        }
        if done {
            return v;
        }
    }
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
