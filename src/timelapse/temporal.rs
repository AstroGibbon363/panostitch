//! Frame-to-frame clean-up of a timelapse shot from a tripod, using each
//! frame's neighbours in time:
//!
//! - **hot pixels:** a pixel that sticks out of its surroundings at the same
//!   place in most frames (stars do too, but they move) is replaced from its
//!   surroundings;
//! - **sky (star flicker, sky noise):** the neighbouring frames are aligned on
//!   the stars (a smooth motion field fitted to stars matched between the two
//!   frames, so it suits fisheye lenses too) and averaged. Stars twinkle and,
//!   small as they are, change brightness as they cross the sensor's pixels;
//!   averaging a few aligned frames evens that out, and the sky's noise with it;
//! - **foreground noise:** the foreground does not move, so the same pixel of
//!   the neighbouring frames is averaged;
//! - **trails:** a sky pixel much brighter than in both aligned neighbours is
//!   something passing through (a plane, a satellite, a meteor) and is replaced.
//!   A drifting cloud is brighter too, but broad: only what stands out of the
//!   brightening around it counts, so clouds stay whole.
//!
//! Both averages weigh each neighbour by how well it agrees with the frame
//! itself, so what really changed (clouds, a car's lights, a person) stays sharp.

use crate::image::{luminance, Gray, Img, Rgb};
use crate::stacker::Star;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// What is cleaned up. All off by default.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Temporal {
    /// Remove hot pixels (bright dots at the same place in every frame).
    pub hot_pixels: bool,
    /// Remove plane and satellite trails (and meteors) from the sky.
    pub trails: bool,
    /// The sky averaged over this many frames, aligned on the stars (1 = off).
    pub sky_frames: u32,
    /// The foreground averaged over this many frames (1 = off).
    pub ground_frames: u32,
}

impl Default for Temporal {
    fn default() -> Self {
        Self { hot_pixels: false, trails: false, sky_frames: 1, ground_frames: 1 }
    }
}

/// Largest number of frames averaged (sky or foreground).
pub const MAX_FRAMES: u32 = 9;

impl Temporal {
    pub fn any(&self) -> bool {
        self.hot_pixels || self.uses_neighbours()
    }
    /// Uses the frames before and after each frame.
    pub fn uses_neighbours(&self) -> bool {
        self.radius() > 0
    }
    fn sky_radius(&self) -> usize {
        (self.sky_frames.clamp(1, MAX_FRAMES) as usize - 1) / 2
    }
    fn ground_radius(&self) -> usize {
        (self.ground_frames.clamp(1, MAX_FRAMES) as usize - 1) / 2
    }
    /// Neighbours needed on each side.
    pub fn radius(&self) -> usize {
        self.sky_radius().max(self.ground_radius()).max(self.trails as usize)
    }
    /// The frames' stars are needed (to align the sky).
    pub fn needs_stars(&self) -> bool {
        self.sky_radius() > 0 || self.trails
    }
}

/// A frame ready for the clean-up: the picture, its stars (in the sky; 1-based
/// positions, brightest first) and its noise (luminance, robust).
pub struct Prepared {
    pub img: Img,
    pub stars: Vec<Star>,
    pub sigma: f32,
}

impl Prepared {
    /// For the clean-up `t`; `sky`: the sky weight of each pixel (stars are looked for where it is 1).
    pub fn new(img: Img, t: &Temporal, sky: &Gray) -> Self {
        let stars = if t.needs_stars() && (sky.w, sky.h) == (img.w, img.h) { crate::stacker::detect_stars(&img, sky) } else { Vec::new() };
        let sigma = if t.uses_neighbours() { noise(&img) } else { 0.0 };
        Self { img, stars, sigma }
    }
}

/// Noise of a frame (luminance): the robust spread of the differences between
/// horizontally neighbouring pixels, over √2.
pub fn noise(img: &Img) -> f32 {
    if img.w < 2 {
        return 0.0;
    }
    let step = (img.h / 300).max(1);
    let mut d: Vec<f32> = Vec::new();
    for y in (0..img.h).step_by(step) {
        let r = img.row(y);
        for x in (0..img.w - 1).step_by(2) {
            d.push((luminance(r[x + 1]) - luminance(r[x])).abs());
        }
    }
    if d.is_empty() {
        return 0.0;
    }
    1.4826 * crate::image::median(&mut d) / std::f32::consts::SQRT_2
}

// --------------------------------------------------------------------------
// Hot pixels
// --------------------------------------------------------------------------

/// A pixel that sticks out of one frame, with what tells a hot pixel from a
/// star or a distant light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HotCand {
    /// y · width + x.
    pub p: u32,
    /// How much of the centre's brightness above the background its four
    /// direct neighbours have (mean, 0 = a single pixel). The lens spreads
    /// every point of light; a hot pixel is spread only by demosaicing.
    pub spread: f32,
}

/// Pixels that stick out of this frame: the brightest of their 3 × 3 block and
/// clearly brighter than every pixel two away. Stars do so too, but they move.
pub fn hot_candidates(img: &Img) -> Vec<HotCand> {
    hot_candidates_above(img, 0.02)
}

/// As `hot_candidates`, sticking out by at least `floor` (and 5 × the noise).
/// Linear astro frames need a floor of 0: their sky lies far below 0.02, and
/// so do the warm pixels that turn into streaks in a stack.
pub fn hot_candidates_above(img: &Img, floor: f32) -> Vec<HotCand> {
    let (w, h) = (img.w, img.h);
    if w < 5 || h < 5 {
        return Vec::new();
    }
    let l: Vec<f32> = img.px.par_iter().map(|&c| luminance(c)).collect();
    let thr = (5.0 * noise(img)).max(floor).max(1e-6);
    (2..h - 2)
        .into_par_iter()
        .flat_map_iter(|y| {
            let l = &l;
            (2..w - 2).filter_map(move |x| {
                let at = |dy: i64, dx: i64| l[(y as i64 + dy) as usize * w + (x as i64 + dx) as usize];
                let v = at(0, 0);
                if v <= at(0, -2) + thr || v <= at(0, 2) + thr {
                    return None;
                }
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if (dy, dx) != (0, 0) && at(dy, dx) > v {
                            return None;
                        }
                    }
                }
                for d in -2..=2 {
                    if at(-2, d) > v - thr || at(2, d) > v - thr || at(d, -2) > v - thr || at(d, 2) > v - thr {
                        return None;
                    }
                }
                Some(HotCand { p: (y * w + x) as u32, spread: spread(img, y, x) })
            })
        })
        .collect()
}

/// Spread of the point at (y, x) (see [`HotCand`]), against the median of the
/// ring two pixels away. Needs 2 pixels of room on every side.
fn spread(img: &Img, y: usize, x: usize) -> f32 {
    let mut ring: [Vec<f32>; 3] = Default::default();
    for dy in -2i64..=2 {
        for dx in -2i64..=2 {
            if dy.abs().max(dx.abs()) == 2 {
                let c = img.at((y as i64 + dy) as usize, (x as i64 + dx) as usize);
                for k in 0..3 {
                    ring[k].push(c[k]);
                }
            }
        }
    }
    let bg = [0, 1, 2].map(|k| crate::image::median(&mut ring[k]));
    let c = img.at(y, x);
    let centre = luminance([c[0] - bg[0], c[1] - bg[1], c[2] - bg[2]]);
    if centre <= 0.0 {
        return 1.0;
    }
    let excess = |yy: usize, xx: usize| {
        let n = img.at(yy, xx);
        luminance([n[0] - bg[0], n[1] - bg[1], n[2] - bg[2]]).max(0.0)
    };
    ((excess(y - 1, x) + excess(y + 1, x) + excess(y, x - 1) + excess(y, x + 1)) / (4.0 * centre)).min(1.0)
}

/// Hot pixels from the candidates of several frames spread over the sequence.
/// A hot pixel stays put: it is found in at least 60 % of the frames (and 3).
/// So does a distant light in the foreground of a tripod timelapse (a street
/// lamp, a lit window), which must stay. The lens draws such a light like a
/// star, as wide as the stars; a hot pixel is far sharper. Fewer than 3 frames: none.
pub fn hot_map(cands: &[Vec<HotCand>]) -> Vec<u32> {
    hot_map_frac(cands, 0.6)
}

/// As `hot_map`, found in at least `frac` of the frames (and 3).
pub fn hot_map_frac(cands: &[Vec<HotCand>], frac: f64) -> Vec<u32> {
    hot_map_with(cands, frac, None)
}

/// The median spread of stars at the given positions (continuous pixel
/// coordinates, x · y), each measured at its brightest pixel; None without
/// enough stars.
pub fn star_spread(img: &Img, stars: &[(f64, f64)]) -> Option<f32> {
    let l = |y: usize, x: usize| luminance(img.at(y, x));
    let mut v: Vec<f32> = stars
        .iter()
        .filter_map(|&(x, y)| {
            let (cx, cy) = (x.floor() as i64, y.floor() as i64);
            let mut best: Option<(f32, usize, usize)> = None;
            for yy in cy - 2..=cy + 2 {
                for xx in cx - 2..=cx + 2 {
                    if yy < 2 || xx < 2 || yy + 2 >= img.h as i64 || xx + 2 >= img.w as i64 {
                        continue;
                    }
                    let q = l(yy as usize, xx as usize);
                    if best.is_none_or(|b| q > b.0) {
                        best = Some((q, yy as usize, xx as usize));
                    }
                }
            }
            best.map(|(_, y, x)| spread(img, y, x))
        })
        .collect();
    (v.len() >= 5).then(|| crate::image::median(&mut v))
}

/// As `hot_map_frac`, with the stars' spread measured on the stars themselves
/// (`star`, see `star_spread`) instead of taken from what was found only once
/// (which is mostly noise in faint linear frames).
pub fn hot_map_with(cands: &[Vec<HotCand>], frac: f64, star: Option<f32>) -> Vec<u32> {
    let n = cands.len();
    if n < 3 {
        return Vec::new();
    }
    let need = ((frac * n as f64).ceil() as usize).max(3);
    // Per pixel: how often, and the summed spread.
    let mut seen: HashMap<u32, (usize, f32)> = HashMap::new();
    for c in cands {
        for h in c {
            let e = seen.entry(h.p).or_default();
            e.0 += 1;
            e.1 += h.spread;
        }
    }
    // The stars (found once: they move) show how much the optics spread a point of light.
    let mut stars: Vec<f32> = seen.values().filter(|e| e.0 == 1).map(|e| e.1).collect();
    // Too few stars to tell (clouds, a test): as sharp stars.
    let star = star.unwrap_or_else(|| if stars.len() >= 15 { crate::image::median(&mut stars) } else { 0.5 });
    let mut v: Vec<u32> = seen
        .into_iter()
        .filter(|&(_, (k, s))| k >= need && s / k as f32 <= HOT_SPREAD * star)
        .map(|(p, _)| p)
        .collect();
    v.sort_unstable();
    v
}

/// A hot pixel spreads at most this share of the stars' median spread. Measured
/// on 12 frames of a Nikon Z6 II (camera turning, so anything that stayed put
/// was the sensor's): hot pixels 0.02–0.07, stars 0.21–0.49 (10–90 %, at half
/// size) and 0.32–0.72 (full size).
const HOT_SPREAD: f32 = 0.4;

/// Replace each hot pixel and its 3 × 3 block (demosaicing spreads it) with the
/// median of the ring of pixels two away, per colour.
pub fn fix_hot(img: &mut Img, hot: &[u32]) {
    let (w, h) = (img.w, img.h);
    for &p in hot {
        let (y, x) = (p as usize / w.max(1), p as usize % w.max(1));
        if y < 2 || x < 2 || y + 2 >= h || x + 2 >= w {
            continue;
        }
        let mut ring: [Vec<f32>; 3] = Default::default();
        for dy in -2i64..=2 {
            for dx in -2i64..=2 {
                if dy.abs().max(dx.abs()) != 2 {
                    continue; // the ring only
                }
                let c = img.at((y as i64 + dy) as usize, (x as i64 + dx) as usize);
                for k in 0..3 {
                    ring[k].push(c[k]);
                }
            }
        }
        let m = [0, 1, 2].map(|k| crate::image::median(&mut ring[k]));
        for yy in y - 1..=y + 1 {
            for xx in x - 1..=x + 1 {
                img.set(yy, xx, m);
            }
        }
    }
}

// --------------------------------------------------------------------------
// The sky's motion between two frames
// --------------------------------------------------------------------------

/// Where a point of one frame's sky is in another frame: x + dx, y + dy with
/// (dx, dy) a quadratic polynomial in x, y (0-based pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flow {
    c: [[f64; 6]; 2],
    s: f64,
}

impl Flow {
    #[inline]
    pub fn at(&self, x: f64, y: f64) -> (f64, f64) {
        let (u, v) = (x / self.s, y / self.s);
        let b = [1.0, u, v, u * u, u * v, v * v];
        let d = |c: &[f64; 6]| c.iter().zip(&b).map(|(a, b)| a * b).sum::<f64>();
        (d(&self.c[0]), d(&self.c[1]))
    }
    /// The same shift everywhere (tests).
    pub fn shift(dx: f64, dy: f64) -> Flow {
        Flow { c: [[dx, 0.0, 0.0, 0.0, 0.0, 0.0], [dy, 0.0, 0.0, 0.0, 0.0, 0.0]], s: 1.0 }
    }
}

/// The sky's motion from the frame with stars `a` to the frame with stars `b`
/// (`w × h` frames). Stars are paired by what most pairs in each part of the
/// frame agree on (a vote), then a smooth motion is fitted to the pairs,
/// leaving out those that do not fit. None with too few stars (clouds, day).
pub fn flow(a: &[Star], b: &[Star], w: usize, h: usize) -> Option<Flow> {
    let long = w.max(h) as f64;
    let r = (0.03 * long).max(24.0);
    let top = |s: &[Star]| s.iter().take(300).map(|s| (s.x - 1.0, s.y - 1.0)).collect::<Vec<(f64, f64)>>();
    let (pa, pb) = (top(a), top(b));
    if pa.len() < 3 || pb.len() < 3 {
        return None;
    }
    // b's stars in cells of r, for the pairs within r.
    let (cols, rows) = ((w as f64 / r).ceil() as usize + 1, (h as f64 / r).ceil() as usize + 1);
    let cell = |x: f64, y: f64| (((x / r).max(0.0) as usize).min(cols - 1), ((y / r).max(0.0) as usize).min(rows - 1));
    let mut grid: Vec<Vec<usize>> = vec![Vec::new(); cols * rows];
    for (k, &(x, y)) in pb.iter().enumerate() {
        let (cx, cy) = cell(x, y);
        grid[cy * cols + cx].push(k);
    }
    // Candidate pairs per tile of the frame (4 × 3): (star of a, dx, dy).
    let (tx, ty) = (4usize, 3usize);
    let mut tiles: Vec<Vec<(usize, f64, f64)>> = vec![Vec::new(); tx * ty];
    for (ia, &(x, y)) in pa.iter().enumerate() {
        let (cx, cy) = cell(x, y);
        let t = ((y / h as f64 * ty as f64) as usize).min(ty - 1) * tx + ((x / w as f64 * tx as f64) as usize).min(tx - 1);
        for gy in cy.saturating_sub(1)..=(cy + 1).min(rows - 1) {
            for gx in cx.saturating_sub(1)..=(cx + 1).min(cols - 1) {
                for &kb in &grid[gy * cols + gx] {
                    let (dx, dy) = (pb[kb].0 - x, pb[kb].1 - y);
                    if dx * dx + dy * dy <= r * r {
                        tiles[t].push((ia, dx, dy));
                    }
                }
            }
        }
    }
    // Each tile's most common shift (2-px bins), refined; its pairs.
    let bin = 2.0;
    let nb = (2.0 * r / bin).ceil() as usize + 1;
    let mut good: Vec<(f64, f64, f64, f64)> = Vec::new();
    for pairs in &tiles {
        let stars = {
            let mut s: Vec<usize> = pairs.iter().map(|p| p.0).collect();
            s.dedup();
            s.len()
        };
        if stars < 3 {
            continue;
        }
        let mut hist = vec![0u32; nb * nb];
        let idx = |d: f64| (((d + r) / bin) as usize).min(nb - 1);
        for &(_, dx, dy) in pairs {
            hist[idx(dy) * nb + idx(dx)] += 1;
        }
        // Votes of a bin and its 8 neighbours (a shift near a bin's edge splits its votes).
        let votes = |i: usize, j: usize| {
            let mut s = 0;
            for a in i.saturating_sub(1)..=(i + 1).min(nb - 1) {
                for b in j.saturating_sub(1)..=(j + 1).min(nb - 1) {
                    s += hist[a * nb + b];
                }
            }
            s
        };
        let (mut best, mut bi, mut bj) = (0, 0, 0);
        for i in 0..nb {
            for j in 0..nb {
                if hist[i * nb + j] > 0 {
                    let v = votes(i, j);
                    if v > best {
                        (best, bi, bj) = (v, i, j);
                    }
                }
            }
        }
        if (best as usize) < 3.max(stars / 4) {
            continue;
        }
        let (cx, cy) = ((bj as f64 + 0.5) * bin - r, (bi as f64 + 0.5) * bin - r);
        let near: Vec<&(usize, f64, f64)> = pairs.iter().filter(|p| (p.1 - cx).abs() <= 1.5 * bin && (p.2 - cy).abs() <= 1.5 * bin).collect();
        let (mx, my) = (near.iter().map(|p| p.1).sum::<f64>() / near.len() as f64, near.iter().map(|p| p.2).sum::<f64>() / near.len() as f64);
        // One pair per star: the closest to the tile's shift.
        let mut by_star: HashMap<usize, (f64, f64, f64)> = HashMap::new();
        for &&(ia, dx, dy) in &near {
            let e = (dx - mx).hypot(dy - my);
            if e <= 1.5 && by_star.get(&ia).is_none_or(|b| e < b.2) {
                by_star.insert(ia, (dx, dy, e));
            }
        }
        good.extend(by_star.into_iter().map(|(ia, (dx, dy, _))| (pa[ia].0, pa[ia].1, dx, dy)));
    }
    fit_flow(&good, long)
}

/// Least-squares motion through the pairs (x, y, dx, dy), leaving out those
/// that do not fit: quadratic from 30 pairs, affine from 8, else a shift.
fn fit_flow(pairs: &[(f64, f64, f64, f64)], s: f64) -> Option<Flow> {
    if pairs.len() < 3 {
        return None;
    }
    let mut keep: Vec<bool> = vec![true; pairs.len()];
    let mut out = None;
    for _ in 0..3 {
        let used: Vec<&(f64, f64, f64, f64)> = pairs.iter().zip(&keep).filter(|(_, k)| **k).map(|(p, _)| p).collect();
        let nt = if used.len() >= 30 { 6 } else if used.len() >= 8 { 3 } else { 1 };
        let basis = |x: f64, y: f64| {
            let (u, v) = (x / s, y / s);
            [1.0, u, v, u * u, u * v, v * v]
        };
        let mut c = [[0.0; 6]; 2];
        for (k, coef) in c.iter_mut().enumerate() {
            let mut ata = vec![0.0; nt * nt];
            let mut atb = vec![0.0; nt];
            for p in &used {
                let b = basis(p.0, p.1);
                let t = if k == 0 { p.2 } else { p.3 };
                for i in 0..nt {
                    atb[i] += b[i] * t;
                    for j in 0..nt {
                        ata[i * nt + j] += b[i] * b[j];
                    }
                }
            }
            let x = solve(&mut ata, &mut atb, nt)?;
            coef[..nt].copy_from_slice(&x);
        }
        let f = Flow { c, s };
        let res: Vec<f64> = pairs.iter().map(|p| {
            let (dx, dy) = f.at(p.0, p.1);
            (dx - p.2).hypot(dy - p.3)
        }).collect();
        let n_used = used.len() as f64;
        let rms = (res.iter().zip(&keep).filter(|(_, k)| **k).map(|(r, _)| r * r).sum::<f64>() / n_used).sqrt();
        let lim = (3.0 * rms).max(0.7);
        keep = res.iter().map(|&r| r <= lim).collect();
        out = Some(f);
        if keep.iter().filter(|k| **k).count() < 3 {
            break;
        }
    }
    out
}

/// Solve the `n × n` system (Gaussian elimination, partial pivoting); None if singular.
fn solve(a: &mut [f64], b: &mut [f64], n: usize) -> Option<Vec<f64>> {
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| a[i * n + col].abs().total_cmp(&a[j * n + col].abs()))?;
        if a[piv * n + col].abs() < 1e-12 {
            return None;
        }
        for k in 0..n {
            a.swap(col * n + k, piv * n + k);
        }
        b.swap(col, piv);
        for row in col + 1..n {
            let f = a[row * n + col] / a[col * n + col];
            for k in col..n {
                a[row * n + k] -= f * a[col * n + k];
            }
            b[row] -= f * b[col];
        }
    }
    let mut x = vec![0.0; n];
    for row in (0..n).rev() {
        let s: f64 = (row + 1..n).map(|k| a[row * n + k] * x[k]).sum();
        x[row] = (b[row] - s) / a[row * n + row];
    }
    Some(x)
}

// --------------------------------------------------------------------------
// The clean-up of one frame
// --------------------------------------------------------------------------

/// Bilinear sample at 0-based (x, y); None outside the frame.
#[inline]
fn sample(img: &Img, x: f64, y: f64) -> Option<Rgb> {
    if !(x >= 0.0 && y >= 0.0 && x <= (img.w - 1) as f64 && y <= (img.h - 1) as f64) {
        return None;
    }
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(img.w - 1), (y0 + 1).min(img.h - 1));
    let (fx, fy) = ((x - x0 as f64) as f32, (y - y0 as f64) as f32);
    let (r0, r1) = (img.row(y0), img.row(y1));
    Some([0, 1, 2].map(|k| {
        let a = r0[x0][k] + fx * (r0[x1][k] - r0[x0][k]);
        let b = r1[x0][k] + fx * (r1[x1][k] - r1[x0][k]);
        a + fy * (b - a)
    }))
}

/// How much brighter the surroundings of each place are than in the neighbouring
/// frames (never below 0): a cloud that moved in, not a trail, which is narrow
/// and fills only a small part of the window. On a coarse grid, read in between.
struct Broad {
    step: usize,
    gw: usize,
    v: Vec<f32>,
}

impl Broad {
    /// `excess`: this frame less the brighter of its neighbours, per pixel (NaN: not known).
    fn new(excess: &[f32], w: usize, h: usize) -> Self {
        let r = (w.max(h) / 200).max(8);
        let (step, stride) = (r / 2, (r / 6).max(1));
        let (gw, gh) = (w.div_ceil(step) + 1, h.div_ceil(step) + 1);
        let mut v = vec![0.0f32; gw * gh];
        v.par_chunks_mut(gw).enumerate().for_each(|(j, row)| {
            let mut b: Vec<f32> = Vec::new();
            let cy = (j * step).min(h - 1);
            for (i, o) in row.iter_mut().enumerate() {
                let cx = (i * step).min(w - 1);
                b.clear();
                for y in (cy.saturating_sub(r)..=(cy + r).min(h - 1)).step_by(stride) {
                    for x in (cx.saturating_sub(r)..=(cx + r).min(w - 1)).step_by(stride) {
                        let e = excess[y * w + x];
                        if e.is_finite() {
                            b.push(e);
                        }
                    }
                }
                if !b.is_empty() {
                    // Above the median, so that the rounded end of a cloud counts
                    // as cloud; a trail fills less than a third of the window.
                    let k = (b.len() - 1) * 65 / 100;
                    *o = b.select_nth_unstable_by(k, f32::total_cmp).1.max(0.0);
                }
            }
        });
        Self { step, gw, v }
    }

    fn at(&self, x: usize, y: usize) -> f32 {
        let (i, j) = (x / self.step, y / self.step);
        let (fx, fy) = ((x % self.step) as f32 / self.step as f32, (y % self.step) as f32 / self.step as f32);
        let g = |a: usize, b: usize| self.v[b * self.gw + a];
        let (a, b) = (g(i, j) * (1.0 - fx) + g(i + 1, j) * fx, g(i, j + 1) * (1.0 - fx) + g(i + 1, j + 1) * fx);
        a * (1.0 - fy) + b * fy
    }
}

/// Frame `i` of `n` cleaned up with its neighbours (`get(j)`: frame j, None if
/// it is not at hand). `sky` is the sky weight of every pixel (1 sky, 0 foreground).
pub fn clean<'a>(i: usize, n: usize, get: &(dyn Fn(usize) -> Option<&'a Prepared> + Sync), t: &Temporal, sky: &Gray) -> Option<std::borrow::Cow<'a, Img>> {
    use std::borrow::Cow;
    let c = get(i)?;
    let (w, h) = (c.img.w, c.img.h);
    if !t.uses_neighbours() || (sky.w, sky.h) != (w, h) {
        return Some(Cow::Borrowed(&c.img));
    }
    let (rs, rg) = (t.sky_radius(), t.ground_radius());
    let rt = t.trails as usize;
    // The neighbours: aligned on the sky (k ≤ max(rs, trails)), and as they are (k ≤ rg).
    let mut aligned: Vec<(usize, &Prepared, Flow)> = Vec::new();
    let mut still: Vec<&Prepared> = Vec::new();
    for k in 1..=rs.max(rt).max(rg) {
        for j in [i.checked_sub(k), Some(i + k).filter(|&j| j < n)].into_iter().flatten() {
            let Some(p) = get(j) else { continue };
            if (p.img.w, p.img.h) != (w, h) {
                continue;
            }
            if k <= rs.max(rt) && !c.stars.is_empty() {
                if let Some(f) = flow(&c.stars, &p.stars, w, h) {
                    aligned.push((k, p, f));
                }
            }
            if k <= rg {
                still.push(p);
            }
        }
    }
    let sigma = c.sigma;
    // What got brighter over a broad area (a cloud moving in) is no trail.
    let broad = (rt > 0 && aligned.iter().any(|a| a.0 == 1)).then(|| {
        let mut e = vec![f32::NAN; w * h];
        e.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
            for (x, o) in row.iter_mut().enumerate() {
                if sky.px[y * w + x] <= 0.0 {
                    continue;
                }
                let lmax = aligned.iter().filter(|a| a.0 == 1).filter_map(|(_, q, f)| {
                    let (dx, dy) = f.at(x as f64, y as f64);
                    sample(&q.img, x as f64 + dx, y as f64 + dy).map(luminance)
                }).reduce(f32::max);
                if let Some(l) = lmax {
                    *o = luminance(c.img.px[y * w + x]) - l;
                }
            }
        });
        Broad::new(&e, w, h)
    });
    let mut out = Img::new(h, w);
    out.px.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        let yf = y as f64;
        let mut shifted: Vec<(usize, Rgb)> = Vec::with_capacity(aligned.len());
        for (x, o) in row.iter_mut().enumerate() {
            let p = y * w + x;
            let v0 = c.img.px[p];
            let m = sky.px[p].clamp(0.0, 1.0);
            let mut base = v0;
            shifted.clear();
            if m > 0.0 {
                for (k, q, f) in &aligned {
                    let (dx, dy) = f.at(x as f64, yf);
                    if let Some(s) = sample(&q.img, x as f64 + dx, yf + dy) {
                        shifted.push((*k, s));
                    }
                }
                // Something bright passing through (only in this frame): replaced.
                if let Some(broad) = &broad {
                    let next: Vec<Rgb> = shifted.iter().filter(|(k, _)| *k == 1).map(|(_, s)| *s).collect();
                    if !next.is_empty() {
                        let lmax = next.iter().map(|s| luminance(*s)).fold(f32::MIN, f32::max);
                        let cloud = broad.at(x, y);
                        if luminance(v0) > lmax + cloud + 3.0 * sigma + 0.15 * lmax.max(0.0) + 1e-4 {
                            let mean = [0, 1, 2].map(|k| next.iter().map(|s| s[k]).sum::<f32>() / next.len() as f32);
                            // A trail across a cloud: as bright as the cloud around it.
                            let lm = luminance(mean);
                            let up = if lm > 1e-6 { (lm + cloud) / lm } else { 1.0 };
                            let mean = mean.map(|v| v * up);
                            base = [0, 1, 2].map(|k| v0[k] + m * (mean[k] - v0[k]));
                        }
                    }
                }
            }
            let lb = luminance(base);
            // Neighbours weighed by how well they agree with this frame.
            let avg = |samples: &mut dyn Iterator<Item = Rgb>, rel: f32| -> Rgb {
                let (mut s, mut ws) = (base, 1.0f32);
                for v in samples {
                    let lv = luminance(v);
                    let tol = 3.0 * sigma + rel * lb.max(lv).max(0.0) + 1e-4;
                    let d = (lv - lb) / tol;
                    let wt = (-d * d).exp();
                    for k in 0..3 {
                        s[k] += wt * v[k];
                    }
                    ws += wt;
                }
                s.map(|v| v / ws)
            };
            let skyv = if rs > 0 && m > 0.0 { avg(&mut shifted.iter().filter(|(k, _)| *k <= rs).map(|(_, s)| *s), 0.4) } else { base };
            let gnd = if rg > 0 && m < 1.0 { avg(&mut still.iter().map(|q| q.img.px[p]), 0.08) } else { base };
            *o = [0, 1, 2].map(|k| m * skyv[k] + (1.0 - m) * gnd[k]);
        }
    });
    Some(Cow::Owned(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn star(x: f64, y: f64) -> Star {
        Star { x, y, flux: 1.0, fwhm: 2.0, elong: 1.0, peak: 1.0 }
    }

    /// The motion of a field of stars turned about a point outside the frame is found to a tenth of a pixel.
    #[test]
    fn flow_follows_a_turning_sky() {
        let (w, h) = (1200usize, 800usize);
        let mut rng = 12345u64;
        let mut next = || {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (rng >> 33) as f64 / (1u64 << 31) as f64
        };
        let a: Vec<Star> = (0..250).map(|_| star(1.0 + next() * (w - 1) as f64, 1.0 + next() * (h - 1) as f64)).collect();
        // Turned 0.4° about (600, -900), as the sky about a pole above the frame.
        let (px, py, ang) = (600.0, -900.0, 0.4f64.to_radians());
        let turn = |x: f64, y: f64| (px + (x - px) * ang.cos() - (y - py) * ang.sin(), py + (x - px) * ang.sin() + (y - py) * ang.cos());
        let mut b: Vec<Star> = a.iter().map(|s| {
            let (x, y) = turn(s.x - 1.0, s.y - 1.0);
            star(x + 1.0, y + 1.0)
        }).collect();
        // Some stars lost and some new ones (noise, the frame's edge).
        b.truncate(220);
        b.extend((0..30).map(|_| star(1.0 + next() * 1199.0, 1.0 + next() * 799.0)));
        let f = flow(&a, &b, w, h).expect("a flow");
        for &(x, y) in &[(10.0, 10.0), (600.0, 400.0), (1190.0, 790.0), (100.0, 700.0)] {
            let (tx, ty) = turn(x, y);
            let (dx, dy) = f.at(x, y);
            assert!((x + dx - tx).hypot(y + dy - ty) < 0.1, "at ({x}, {y}): {dx:.2}, {dy:.2} vs {:.2}, {:.2}", tx - x, ty - y);
        }
        // No stars: no flow.
        assert!(flow(&a[..2], &b, w, h).is_none());
    }

    #[test]
    fn hot_pixels_found_and_removed() {
        let (w, h) = (60usize, 40usize);
        let mut frames: Vec<Img> = (0..6).map(|i| {
            Img::from_fn(h, w, |y, x| {
                let n = (((x * 7 + y * 13 + i * 31) % 17) as f32 - 8.0) * 0.001;
                let star = if y == 10 && x == 5 + 6 * i { 0.6 } else { 0.0 };
                [0.1 + n + star; 3]
            })
        }).collect();
        for f in &mut frames {
            f.set(20, 30, [0.9, 0.5, 0.7]); // hot in every frame
        }
        frames[2].set(25, 12, [0.9; 3]); // once only (a star, noise): not hot
        let cands: Vec<Vec<HotCand>> = frames.iter().map(hot_candidates).collect();
        assert!(cands[0].iter().any(|c| c.p == 20 * w as u32 + 30));
        let hot = hot_map(&cands);
        assert_eq!(hot, vec![20 * w as u32 + 30]);
        let mut f = frames[0].clone();
        fix_hot(&mut f, &hot);
        assert!((f.at(20, 30)[0] - 0.1).abs() < 0.02, "{:?}", f.at(20, 30));
        assert_eq!(f.at(10, 5), frames[0].at(10, 5), "the star stays");
        assert!(hot_map(&cands[..2]).is_empty(), "too few frames to tell");
    }

    /// A distant light in the foreground of a tripod timelapse (a street lamp,
    /// a lit window) stays put like a hot pixel but is drawn by the lens like a
    /// star: it must stay, of any size and brightness, while a hot pixel in the
    /// same frames goes.
    #[test]
    fn static_lights_are_not_hot_pixels() {
        let (w, h) = (120usize, 80usize);
        for sigma in [0.6f64, 0.9, 1.5, 2.5] {
            for peak in [0.1f32, 0.7] {
                let frames: Vec<Img> = (0..12)
                    .map(|i| {
                        Img::from_fn(h, w, |y, x| {
                            let n = (((x * 7 + y * 13 + i * 31) % 17) as f32 - 8.0) * 0.0005;
                            let d2 = (x as f64 - 40.0).powi(2) + (y as f64 - 60.0).powi(2);
                            let l = peak * (-d2 / (2.0 * sigma * sigma)).exp() as f32;
                            let hot = if (y, x) == (20, 90) { 0.6 } else { 0.0 };
                            [0.05 + n + l + hot, 0.045 + n + 0.8 * l, 0.04 + n + 0.5 * l]
                        })
                    })
                    .collect();
                let hot = hot_map(&frames.iter().map(hot_candidates).collect::<Vec<_>>());
                assert_eq!(hot, vec![20 * w as u32 + 90], "sigma {sigma}, peak {peak}");
                let mut f = frames[0].clone();
                fix_hot(&mut f, &hot);
                assert_eq!(f.at(60, 40), frames[0].at(60, 40), "the light stays (sigma {sigma}, peak {peak})");
            }
        }
    }

    /// A drifting cloud is brighter than the frames before and after at its front,
    /// as a satellite is, but broad: it stays whole, and a trail goes from the
    /// clear sky and from the cloud alike.
    #[test]
    fn a_trail_goes_and_a_moving_cloud_stays() {
        let (w, h) = (600usize, 400usize);
        let cloud = |i: usize, y: usize, x: usize| {
            let (dx, dy) = ((x as f64 - 220.0 - 45.0 * i as f64) / 70.0, (y as f64 - 200.0) / 28.0);
            0.12 * (-(dx * dx + dy * dy).powi(2)).exp() as f32
        };
        let noise = |i: usize, y: usize, x: usize| (((x * 7 + y * 13 + i * 31) % 17) as f32 - 8.0) * 0.0004;
        let stars: Vec<Star> = (0..120).map(|k| star(1.0 + (k * 97 % 599) as f64, 1.0 + (k * 61 % 397) as f64)).collect();
        let frame = |i: usize, trail: bool| Prepared {
            img: Img::from_fn(h, w, |y, x| {
                let t = if trail && i == 1 && (x as i64 - y as i64 - 65).abs() <= 1 { 0.15 } else { 0.0 };
                [0.1 + cloud(i, y, x) + noise(i, y, x) + t; 3]
            }),
            stars: stars.clone(),
            sigma: 0.002,
        };
        let sky = Gray { w, h, px: vec![1.0; w * h] };
        let t = Temporal { trails: true, ..Default::default() };
        for i in 0..3 {
            let fr: Vec<Prepared> = (0..3).map(|k| frame(k, true)).collect();
            let got = clean(i, 3, &|j| fr.get(j), &t, &sky).unwrap();
            let want = frame(i, false);
            let (mut worst, mut at) = (0.0f32, (0, 0));
            for y in 0..h {
                for x in 0..w {
                    let e = (got.at(y, x)[0] - want.img.at(y, x)[0]).abs();
                    if e > worst {
                        (worst, at) = (e, (y, x));
                    }
                }
            }
            // At the steep edge of the cloud a trace of the trail (0.15 bright) may stay.
            assert!(worst < 0.035, "frame {i}: {worst:.3} off at {at:?}");
        }
    }
}
