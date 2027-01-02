//! Stitching core, split into steps so the window can run, inspect and adjust
//! each one:
//!
//!   load (RAW/JPEG/TIFF) → corner features → match neighbours → RANSAC motion
//!   model → chain to a reference image → project → blend (`render`).
//!
//! Assumes the images were shot by rotating the camera (standard panorama case).

pub mod render;
pub mod solve;
pub mod horizon;
pub mod sky_grid;
pub mod vignette;
pub mod wcs;
pub mod stars;
pub mod pre;
pub mod trails;

use crate::image::{blur, luminance, median_f64, quantiles, resize, to_full, Gray, Img};
use nalgebra::{DMatrix, DVector, Matrix3, Vector3};
use rand::seq::SliceRandom;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rayon::prelude::*;
use std::collections::HashMap;

pub use render::*;

pub type M3 = Matrix3<f64>;
pub type Pt = [f64; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Model {
    Homography,
    Affine,
    Similarity,
    Translation,
}

impl Model {
    pub const ALL: [Model; 4] = [Model::Homography, Model::Affine, Model::Similarity, Model::Translation];
    pub fn name(self) -> &'static str {
        match self {
            Model::Homography => "homography",
            Model::Affine => "affine",
            Model::Similarity => "similarity",
            Model::Translation => "translation",
        }
    }
    pub fn from_name(s: &str) -> Option<Model> {
        Model::ALL.iter().copied().find(|m| m.name() == s)
    }
    /// Minimum number of correspondences that determine the model.
    pub fn min_samples(self) -> usize {
        match self {
            Model::Translation => 1,
            Model::Similarity => 2,
            Model::Affine => 3,
            Model::Homography => 4,
        }
    }
}

// --------------------------------------------------------------------------
// Histogram stretch (for linear data such as deep-sky images)
// --------------------------------------------------------------------------

/// Midtones transfer function: maps 0 → 0, `m` → 0.5, 1 → 1.
#[inline]
pub fn mtf(m: f32, x: f32) -> f32 {
    if x <= 0.0 {
        0.0
    } else if x >= 1.0 {
        1.0
    } else {
        (m - 1.0) * x / ((2.0 * m - 1.0) * x - m)
    }
}

/// Apply black point, midtones and white point to every colour channel.
pub fn hist_stretch(img: &Img, black: f64, mid: f64, white: f64) -> Img {
    let s = 1.0 / ((white - black) as f32).max(1e-6);
    let (b, m) = (black as f32, mid as f32);
    let f = |v: f32| mtf(m, ((v - b) * s).clamp(0.0, 1.0));
    img.map(move |c| [f(c[0]), f(c[1]), f(c[2])])
}

/// Automatic stretch (as PixInsight's screen transfer function does): black
/// point just below the sky background, midtones so that the background ends
/// up at `target` brightness. Black pixels are ignored. Returns (black, mid, white).
pub fn auto_stretch(img: &Img, target: f64, clip: f64) -> (f64, f64, f64) {
    let step = img.step_for(200_000);
    let mut v: Vec<f32> = img.subsample(step).map(luminance).filter(|l| *l > 0.0).collect();
    if v.is_empty() {
        return (0.0, 0.5, 1.0);
    }
    let (med, mad) = crate::image::median_mad(&v);
    v.clear();
    let (med, mad) = (med as f64, mad as f64);
    let black = (med - clip * mad).clamp(0.0, 0.99);
    let x = (med - black) / (1.0 - black);
    let mid = if x > 0.0 { (mtf(target as f32, x as f32) as f64).clamp(0.0001, 0.9999) } else { 0.5 };
    (black, mid, 1.0)
}

/// Histogram (counts in `n` bins over 0…1) of the luminance of non-black pixels.
pub fn lum_histogram(img: &Img, n: usize) -> Vec<usize> {
    let mut h = vec![0usize; n];
    for c in img.subsample(img.step_for(500_000)) {
        let l = luminance(c);
        if l > 0.0 {
            let k = ((l * n as f32).floor() as isize).clamp(0, n as isize - 1) as usize;
            h[k] += 1;
        }
    }
    h
}

// --------------------------------------------------------------------------
// Features: Harris corners spread over a grid + BRIEF binary descriptors
// --------------------------------------------------------------------------

const PATCH: i64 = 13; // descriptor sampling radius (px)
pub type Desc = [u64; 4]; // 256-bit descriptor

/// Fixed random point pairs inside the patch (BRIEF sampling pattern).
fn pairs() -> &'static Vec<[i64; 4]> {
    use std::sync::OnceLock;
    static PAIRS: OnceLock<Vec<[i64; 4]>> = OnceLock::new();
    PAIRS.get_or_init(|| {
        let mut rng = ChaCha8Rng::seed_from_u64(20240607);
        let mut out = Vec::with_capacity(256);
        let mut randn = move || -> f64 {
            // Box–Muller
            use rand::Rng;
            let u1: f64 = rng.gen_range(1e-12..1.0);
            let u2: f64 = rng.gen();
            (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
        };
        while out.len() < 256 {
            let v: Vec<i64> = (0..4).map(|_| (6.0 * randn()).round() as i64).collect();
            let (x1, y1, x2, y2) = (v[0], v[1], v[2], v[3]);
            if x1 * x1 + y1 * y1 <= PATCH * PATCH && x2 * x2 + y2 * y2 <= PATCH * PATCH && (x1, y1) != (x2, y2) {
                out.push([x1, y1, x2, y2]);
            }
        }
        out
    })
}

#[inline]
pub fn hamming(a: &Desc, b: &Desc) -> u32 {
    (a[0] ^ b[0]).count_ones() + (a[1] ^ b[1]).count_ones() + (a[2] ^ b[2]).count_ones() + (a[3] ^ b[3]).count_ones()
}

/// Stretch to the 1st–99th percentile range (from a subsample, for speed).
fn stretch(g: &Gray) -> Gray {
    let mut s: Vec<f32> = g.px.iter().step_by(7).copied().collect();
    let q = quantiles(&mut s, &[0.01, 0.99]);
    let (lo, hi) = (q[0], q[1]);
    if hi <= lo {
        return g.clone();
    }
    g.map(move |v| ((v - lo) / (hi - lo)).clamp(0.0, 1.0))
}

fn describe(s: &Gray, i: usize, j: usize, oriented: bool) -> Desc {
    let (mut c, mut sn) = (1.0f64, 0.0f64);
    let at = |ii: i64, jj: i64| s.px[(ii as usize) * s.w + jj as usize] as f64;
    if oriented {
        let (mut m10, mut m01) = (0.0, 0.0);
        for dy in -PATCH..=PATCH {
            for dx in -PATCH..=PATCH {
                if dx * dx + dy * dy > PATCH * PATCH {
                    continue;
                }
                let v = at(i as i64 + dy, j as i64 + dx);
                m10 += dx as f64 * v;
                m01 += dy as f64 * v;
            }
        }
        let th = m01.atan2(m10);
        c = th.cos();
        sn = th.sin();
    }
    let mut w = [0u64; 4];
    for (k, p) in pairs().iter().enumerate() {
        let (mut x1, mut y1, mut x2, mut y2) = (p[0], p[1], p[2], p[3]);
        if oriented {
            let r = |x: i64, y: i64| ((c * x as f64 - sn * y as f64).round() as i64, (sn * x as f64 + c * y as f64).round() as i64);
            (x1, y1) = r(x1, y1);
            (x2, y2) = r(x2, y2);
        }
        if at(i as i64 + y1, j as i64 + x1) < at(i as i64 + y2, j as i64 + x2) {
            w[k >> 6] |= 1u64 << (k & 63);
        }
    }
    w
}

/// Corner keypoints (full-resolution x, y) and descriptors.
#[derive(Clone, Debug, Default)]
pub struct Features {
    pub pts: Vec<Pt>,
    pub desc: Vec<Desc>,
}

/// Parameters of `detect`.
#[derive(Clone, Debug, PartialEq)]
pub struct DetectParams {
    /// Detect on a copy resized by this factor (smaller: faster, less noise;
    /// larger: to match frames shot zoomed in).
    pub scale: f64,
    /// At most this many keypoints, spread evenly over a grid of the image.
    pub nkeypoints: usize,
    /// Minimum corner strength as a fraction of the strongest corner.
    pub threshold: f64,
    /// Gaussian blur σ (px) against sensor noise.
    pub denoise: f64,
    /// Rotation-invariant descriptors (only needed for rolled frames).
    pub oriented: bool,
}

impl Default for DetectParams {
    fn default() -> Self {
        Self { scale: 0.5, nkeypoints: 5000, threshold: 0.001, denoise: 1.5, oriented: false }
    }
}

/// Corner keypoints and descriptors (see `DetectParams`).
pub fn detect(img: &Img, p: &DetectParams) -> Features {
    let mut g = img.luminance();
    if p.scale != 1.0 {
        g = resize(&g, p.scale);
    }
    let g = stretch(&blur(&g, p.denoise));
    let (h, w) = (g.h, g.w);
    let m = (PATCH + 3) as usize;
    if h <= 2 * m || w <= 2 * m {
        return Features::default();
    }
    let mut gx = Gray::new(h, w);
    let mut gy = Gray::new(h, w);
    gx.px.par_chunks_mut(w).zip(gy.px.par_chunks_mut(w)).enumerate().for_each(|(i, (rx, ry))| {
        if i == 0 || i == h - 1 {
            return;
        }
        for j in 1..w - 1 {
            rx[j] = (g.at(i, j + 1) - g.at(i, j - 1)) / 2.0;
            ry[j] = (g.at(i + 1, j) - g.at(i - 1, j)) / 2.0;
        }
    });
    let xx = blur(&gx.zip_map(&gx, |a, b| a * b), 1.5);
    let yy = blur(&gy.zip_map(&gy, |a, b| a * b), 1.5);
    let xy = blur(&gx.zip_map(&gy, |a, b| a * b), 1.5);
    let r_img = Gray::from_vec(
        h,
        w,
        (0..h * w).into_par_iter().map(|k| xx.px[k] * yy.px[k] - xy.px[k] * xy.px[k] - 0.04 * (xx.px[k] + yy.px[k]).powi(2)).collect(),
    );
    let rmax = r_img.px.iter().cloned().fold(f32::MIN, f32::max);
    let thr = p.threshold as f32 * rmax;
    // Local maxima in 5×5 neighbourhoods.
    let mut cands: Vec<(f32, usize, usize)> = (m..h - m)
        .into_par_iter()
        .flat_map_iter(|i| {
            let r_img = &r_img;
            (m..w - m).filter_map(move |j| {
                let r = r_img.at(i, j);
                if r <= thr {
                    return None;
                }
                for dj in -2i64..=2 {
                    for di in -2i64..=2 {
                        if di == 0 && dj == 0 {
                            continue;
                        }
                        let v = r_img.at((i as i64 + di) as usize, (j as i64 + dj) as usize);
                        if v > r || (v == r && (dj, di) < (0, 0)) {
                            return None;
                        }
                    }
                }
                Some((r, i, j))
            })
        })
        .collect();
    cands.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)));
    // Even spread: each grid cell gets a quota first, then the strongest of the rest.
    let gxn = 16usize;
    let gyn = ((16.0 * h as f64 / w as f64).round() as usize).max(1);
    let quota = p.nkeypoints.div_ceil(gxn * gyn);
    let mut used = vec![0usize; gyn * gxn];
    let mut chosen: Vec<(usize, usize)> = Vec::new();
    let mut rest: Vec<(usize, usize)> = Vec::new();
    for &(_, i, j) in &cands {
        let ci = (i * gyn / h).min(gyn - 1);
        let cj = (j * gxn / w).min(gxn - 1);
        if used[ci * gxn + cj] < quota && chosen.len() < p.nkeypoints {
            used[ci * gxn + cj] += 1;
            chosen.push((i, j));
        } else {
            rest.push((i, j));
        }
    }
    let extra = p.nkeypoints.saturating_sub(chosen.len()).min(rest.len());
    chosen.extend_from_slice(&rest[..extra]);
    let s = blur(&g, 1.2); // smoothing for stable descriptor bits
    let sub = |a: f32, b: f32, c: f32| -> f64 {
        let d = (a - 2.0 * b + c) as f64;
        if d < 0.0 {
            (((a - c) as f64) / (2.0 * d)).clamp(-0.5, 0.5)
        } else {
            0.0
        }
    };
    let out: Vec<(Pt, Desc)> = chosen
        .par_iter()
        .map(|&(i, j)| {
            // Sub-pixel position from a parabola through the corner response (1-based coordinates).
            let x = to_full(j as f64 + 1.0 + sub(r_img.at(i, j - 1), r_img.at(i, j), r_img.at(i, j + 1)), p.scale);
            let y = to_full(i as f64 + 1.0 + sub(r_img.at(i - 1, j), r_img.at(i, j), r_img.at(i + 1, j)), p.scale);
            ([x, y], describe(&s, i, j, p.oriented))
        })
        .collect();
    Features { pts: out.iter().map(|o| o.0).collect(), desc: out.iter().map(|o| o.1).collect() }
}

/// Index of the nearest descriptor in `ys` to `x`, with the best and second-best distances.
fn nearest2(x: &Desc, ys: &[Desc]) -> (u32, u32, usize) {
    let (mut d1, mut d2, mut j1) = (u32::MAX, u32::MAX, usize::MAX);
    for (j, y) in ys.iter().enumerate() {
        let d = hamming(x, y);
        if d < d1 {
            d2 = d1;
            d1 = d;
            j1 = j;
        } else if d < d2 {
            d2 = d;
        }
    }
    (d1, d2, j1)
}

/// Match two feature sets from `detect`; returns the matched points (in 1, in 2).
/// A match must be mutual (each is the other's nearest neighbour), clearly better
/// than the runner-up (best < `ratio` × second best, Lowe's test), and closer than
/// `max_distance` (fraction of descriptor bits that differ).
pub fn match_pair(f1: &Features, f2: &Features, ratio: f64, max_distance: f64) -> (Vec<Pt>, Vec<Pt>) {
    if f1.desc.is_empty() || f2.desc.is_empty() {
        return (vec![], vec![]);
    }
    let back: Vec<usize> = f2.desc.par_iter().map(|d| nearest2(d, &f1.desc).2).collect();
    let m: Vec<(usize, usize)> = f1
        .desc
        .par_iter()
        .enumerate()
        .filter_map(|(i, d)| {
            let (d1, d2, j) = nearest2(d, &f2.desc);
            if (d1 as f64) < ratio * d2 as f64 && d1 as f64 <= max_distance * 256.0 && back[j] == i {
                Some((i, j))
            } else {
                None
            }
        })
        .collect();
    (m.iter().map(|&(i, _)| f1.pts[i]).collect(), m.iter().map(|&(_, j)| f2.pts[j]).collect())
}

// --------------------------------------------------------------------------
// Motion models (normalised DLT for homographies, least squares otherwise) + RANSAC
// --------------------------------------------------------------------------

#[inline]
pub fn apply_h(h: &M3, x: f64, y: f64) -> (f64, f64) {
    let w = h[(2, 0)] * x + h[(2, 1)] * y + h[(2, 2)];
    ((h[(0, 0)] * x + h[(0, 1)] * y + h[(0, 2)]) / w, (h[(1, 0)] * x + h[(1, 1)] * y + h[(1, 2)]) / w)
}

pub fn translation(dx: f64, dy: f64) -> M3 {
    M3::new(1.0, 0.0, dx, 0.0, 1.0, dy, 0.0, 0.0, 1.0)
}

pub fn identity() -> M3 {
    M3::identity()
}

/// Inverse of a 3×3 matrix (the identity if singular).
pub fn inv(m: &M3) -> M3 {
    m.try_inverse().unwrap_or_else(M3::identity)
}

fn normalizer(p: &[Pt]) -> M3 {
    let n = p.len() as f64;
    let cx = p.iter().map(|q| q[0]).sum::<f64>() / n;
    let cy = p.iter().map(|q| q[1]).sum::<f64>() / n;
    let d = p.iter().map(|q| ((q[0] - cx).powi(2) + (q[1] - cy).powi(2)).sqrt()).sum::<f64>() / n;
    let s = if d > 0.0 { 2f64.sqrt() / d } else { 1.0 };
    M3::new(s, 0.0, -s * cx, 0.0, s, -s * cy, 0.0, 0.0, 1.0)
}

/// Homography H with H * src ≈ dst (N ≥ 4).
pub fn dlt(src: &[Pt], dst: &[Pt]) -> Result<M3, String> {
    let n = src.len();
    if n < 4 {
        return Err("DLT needs 4 points".into());
    }
    let (ts, td) = (normalizer(src), normalizer(dst));
    // At least 9 rows: the SVD gives as many right vectors as the matrix has rows,
    // and with 4 points (8 rows) the 9th, the solution itself, would be missing.
    let mut a = DMatrix::<f64>::zeros((2 * n).max(9), 9);
    for i in 0..n {
        let (x, y) = apply_h(&ts, src[i][0], src[i][1]);
        let (u, v) = apply_h(&td, dst[i][0], dst[i][1]);
        let r1 = [-x, -y, -1.0, 0.0, 0.0, 0.0, u * x, u * y, u];
        let r2 = [0.0, 0.0, 0.0, -x, -y, -1.0, v * x, v * y, v];
        for k in 0..9 {
            a[(2 * i, k)] = r1[k];
            a[(2 * i + 1, k)] = r2[k];
        }
    }
    let svd = a.svd(false, true);
    let vt = svd.v_t.ok_or("SVD failed")?;
    let sv = &svd.singular_values;
    let mut kmin = 0;
    for k in 0..sv.len() {
        if sv[k] < sv[kmin] {
            kmin = k;
        }
    }
    let hrow = vt.row(kmin);
    let hm = M3::new(hrow[0], hrow[1], hrow[2], hrow[3], hrow[4], hrow[5], hrow[6], hrow[7], hrow[8]);
    let hh = inv(&td) * hm * ts;
    if hh[(2, 2)] == 0.0 || !hh[(2, 2)].is_finite() {
        return Err("degenerate homography".into());
    }
    Ok(hh / hh[(2, 2)])
}

/// Least-squares fit of `model` with H * src ≈ dst.
pub fn fit_model(model: Model, src: &[Pt], dst: &[Pt]) -> Result<M3, String> {
    if model == Model::Homography {
        return dlt(src, dst);
    }
    let n = src.len() as f64;
    if src.is_empty() {
        return Err("no points".into());
    }
    let cs = [src.iter().map(|p| p[0]).sum::<f64>() / n, src.iter().map(|p| p[1]).sum::<f64>() / n];
    let cd = [dst.iter().map(|p| p[0]).sum::<f64>() / n, dst.iter().map(|p| p[1]).sum::<f64>() / n];
    if model == Model::Translation {
        return Ok(translation(cd[0] - cs[0], cd[1] - cs[1]));
    }
    // Centred for conditioning.
    let s: Vec<Pt> = src.iter().map(|p| [p[0] - cs[0], p[1] - cs[1]]).collect();
    let d: Vec<Pt> = dst.iter().map(|p| [p[0] - cd[0], p[1] - cd[1]]).collect();
    let m: [[f64; 2]; 2] = if model == Model::Similarity {
        // [a -b; b a]: rotation + uniform scale. Normal equations of the 2n×2 system.
        let mut ata = 0.0;
        let (mut atb_a, mut atb_b) = (0.0, 0.0);
        for i in 0..s.len() {
            let (sx, sy) = (s[i][0], s[i][1]);
            let (dx, dy) = (d[i][0], d[i][1]);
            ata += sx * sx + sy * sy;
            atb_a += sx * dx + sy * dy;
            atb_b += -sy * dx + sx * dy;
        }
        if ata <= 0.0 {
            return Err("degenerate points".into());
        }
        let (a, b) = (atb_a / ata, atb_b / ata);
        [[a, -b], [b, a]]
    } else {
        // Affine: M = D Sᵀ (S Sᵀ)⁻¹
        let mut sst = [[0.0; 2]; 2];
        let mut dst_ = [[0.0; 2]; 2];
        for i in 0..s.len() {
            for r in 0..2 {
                for c in 0..2 {
                    sst[r][c] += s[i][r] * s[i][c];
                    dst_[r][c] += d[i][r] * s[i][c];
                }
            }
        }
        let det = sst[0][0] * sst[1][1] - sst[0][1] * sst[1][0];
        if det.abs() < 1e-12 {
            return Err("degenerate points".into());
        }
        let inv_ = [[sst[1][1] / det, -sst[0][1] / det], [-sst[1][0] / det, sst[0][0] / det]];
        let mut m = [[0.0; 2]; 2];
        for r in 0..2 {
            for c in 0..2 {
                m[r][c] = dst_[r][0] * inv_[0][c] + dst_[r][1] * inv_[1][c];
            }
        }
        m
    };
    let tx = cd[0] - (m[0][0] * cs[0] + m[0][1] * cs[1]);
    let ty = cd[1] - (m[1][0] * cs[0] + m[1][1] * cs[1]);
    Ok(M3::new(m[0][0], m[0][1], tx, m[1][0], m[1][1], ty, 0.0, 0.0, 1.0))
}

pub fn reproj_err(h: &M3, src: Pt, dst: Pt) -> f64 {
    let (x, y) = apply_h(h, src[0], src[1]);
    (x - dst[0]).hypot(y - dst[1])
}

pub fn inliers(h: &M3, src: &[Pt], dst: &[Pt], thresh: f64) -> Vec<usize> {
    (0..src.len()).filter(|&i| reproj_err(h, src[i], dst[i]) < thresh).collect()
}

fn finite(h: &M3) -> bool {
    h.iter().all(|v| v.is_finite())
}

/// RANSAC fit of `model` with H * src ≈ dst. `thresh` is the inlier distance in
/// full-resolution pixels. Returns (H, inlier indices).
pub fn ransac(src: &[Pt], dst: &[Pt], model: Model, iters: usize, thresh: f64) -> Result<(M3, Vec<usize>), String> {
    let (n, k) = (src.len(), model.min_samples());
    let need = (k + 2).max(4);
    if n < need {
        return Err(format!("Only {n} matches; need ≥ {need}. Images may not overlap enough."));
    }
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    let mut best: Vec<usize> = Vec::new();
    let mut idx: Vec<usize> = (0..n).collect();
    let pick = |idx: &[usize], src: &[Pt]| -> Vec<Pt> { idx.iter().map(|&i| src[i]).collect() };
    for _ in 0..iters {
        idx.shuffle(&mut rng);
        let sel = &idx[..k];
        let h = match fit_model(model, &pick(sel, src), &pick(sel, dst)) {
            Ok(h) => h,
            Err(_) => continue,
        };
        if !finite(&h) {
            continue;
        }
        let inl = inliers(&h, src, dst, thresh);
        if inl.len() > best.len() {
            best = inl;
        }
    }
    if best.len() < need {
        return Err(format!("RANSAC found only {} inliers; images may not overlap.", best.len()));
    }
    let h = fit_model(model, &pick(&best, src), &pick(&best, dst))?;
    let best = inliers(&h, src, dst, thresh); // refit once on the refined inlier set
    if best.len() < need {
        return Err("RANSAC refit lost its inliers".into());
    }
    Ok((fit_model(model, &pick(&best, src), &pick(&best, dst))?, best))
}

// --------------------------------------------------------------------------
// Placement
// --------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    All,
    Sequential,
    Grid,
}

/// Pairs of images (i < j, 0-based) to try matching.
pub fn candidate_pairs(n: usize, mode: Layout, cols: usize, snake: bool) -> Vec<(usize, usize)> {
    match mode {
        Layout::All => (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).collect(),
        Layout::Sequential => (0..n.saturating_sub(1)).map(|i| (i, i + 1)).collect(),
        Layout::Grid => {
            let cols = cols.clamp(1, n.max(1));
            let pos = |k: usize| -> (i64, i64) {
                let (r, c) = ((k / cols) as i64, (k % cols) as i64);
                (r, if snake && r % 2 == 1 { cols as i64 - 1 - c } else { c })
            };
            let at: HashMap<(i64, i64), usize> = (0..n).map(|k| (pos(k), k)).collect();
            let mut out = Vec::new();
            for k in 0..n {
                let (r, c) = pos(k);
                for (dr, dc) in [(0, 1), (1, 0), (1, 1), (1, -1)] {
                    if let Some(&j) = at.get(&(r + dr, c + dc)) {
                        out.push((k.min(j), k.max(j)));
                    }
                }
            }
            out.sort();
            out.dedup();
            out
        }
    }
}

/// Matches lying where the two images overlap (by `h`, which maps image j into
/// image i): only those can be right, so only those count against the inliers
/// (Brown & Lowe's n_f). Matches elsewhere are wrong by necessity: on repeating
/// patterns (railings, tiles, windows) and things near the camera (a hand-held
/// photo indoors) there can be many, and counting them rejected good pairs.
pub fn matches_in_overlap(h: &M3, pi: &[Pt], pj: &[Pt], size_i: (usize, usize), size_j: (usize, usize)) -> usize {
    let hi = inv(h);
    let inside = |m: &M3, p: Pt, (hh, ww): (usize, usize)| {
        let v = m * Vector3::new(p[0], p[1], 1.0);
        if v[2] <= 0.0 {
            return false;
        }
        let (x, y) = (v[0] / v[2], v[1] / v[2]);
        (0.0..=ww as f64 + 1.0).contains(&x) && (0.0..=hh as f64 + 1.0).contains(&y)
    };
    pi.iter().zip(pj).filter(|(a, b)| inside(h, **b, size_i) && inside(&hi, **a, size_j)).count()
}

/// Inliers that make a pair whatever share of the matches they are.
pub const STRONG_INLIERS: usize = 50;

/// Is a RANSAC result a real overlap? Returns (accepted, reason). `nmatches`:
/// the matches in the overlap (`matches_in_overlap`); `pts`: the inliers in
/// image j (the one `h` maps).
pub fn accept_pair(nmatches: usize, ninliers: usize, h: &M3, hgt: usize, wid: usize, min_inliers: usize, pts: &[Pt]) -> (bool, String) {
    if ninliers < min_inliers {
        return (false, format!("only {ninliers} inliers (need {min_inliers})"));
    }
    // Few inliers among many matches: perhaps chance. Fifty or more agreeing on
    // one transform are not chance, whatever their share (parallax: things near
    // the camera move against the distance, and one transform fits only part).
    if ninliers < STRONG_INLIERS && (ninliers as f64) < 8.0 + 0.2 * nmatches as f64 {
        return (false, format!("{ninliers} inliers of {nmatches} matches in the overlap is too few to be a real overlap"));
    }
    if !plausible(h, hgt, wid) && !plausible_overlap(h, pts, hgt, wid) {
        return (false, "the transform folds or strongly distorts the image".into());
    }
    (true, String::new())
}

/// Could H come from rotating the camera? The mapped h×w image must stay a convex,
/// non-flipped quadrilateral whose area is between ¼ and 4× the original.
pub fn plausible(h: &M3, hgt: usize, wid: usize) -> bool {
    let (w, hh) = (wid as f64, hgt as f64);
    plausible_quad(h, [(1.0, 1.0), (w, 1.0), (w, hh), (1.0, hh)])
}

/// `plausible` for the part of the image the matches cover: when the cameras
/// point far apart (a row looking up and one looking down), the far corners
/// of a photo lie behind the other camera although the overlap is fine.
pub fn plausible_overlap(h: &M3, pts: &[Pt], hgt: usize, wid: usize) -> bool {
    if pts.len() < 4 {
        return false;
    }
    let (x0, x1) = pts.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p[0]), a.1.max(p[0])));
    let (y0, y1) = pts.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
    // A sliver says nothing about the transform.
    if x1 - x0 < 0.1 * wid as f64 || y1 - y0 < 0.1 * hgt as f64 {
        return false;
    }
    plausible_quad(h, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

fn plausible_quad(h: &M3, quad: [(f64, f64); 4]) -> bool {
    let area_of = |c: &[(f64, f64)]| 0.5 * (0..4).map(|k| c[k].0 * c[(k + 1) % 4].1 - c[(k + 1) % 4].0 * c[k].1).sum::<f64>().abs();
    let q: Vec<Vector3<f64>> = quad.iter().map(|&(x, y)| h * Vector3::new(x, y, 1.0)).collect();
    if !q.iter().all(|v| v[2] > 0.0) {
        return false;
    }
    let c: Vec<(f64, f64)> = q.iter().map(|v| (v[0] / v[2], v[1] / v[2])).collect();
    let cross = |k: usize| {
        let (a, b, d) = (c[k], c[(k + 1) % 4], c[(k + 2) % 4]);
        (b.0 - a.0) * (d.1 - b.1) - (b.1 - a.1) * (d.0 - b.0)
    };
    if !(0..4).all(|k| cross(k) > 0.0) {
        return false;
    }
    let ratio = area_of(&c) / area_of(&quad);
    0.25 < ratio && ratio < 4.0
}

/// Maximum spanning tree over accepted pairs `edges` = (i, j, weight): adjacency lists.
pub fn spanning_tree(n: usize, edges: &[(usize, usize, f64)]) -> Vec<Vec<usize>> {
    let mut uf: Vec<usize> = (0..n).collect();
    fn find(uf: &mut [usize], mut x: usize) -> usize {
        while uf[x] != x {
            uf[x] = uf[uf[x]];
            x = uf[x];
        }
        x
    }
    let mut adj = vec![Vec::new(); n];
    let mut e: Vec<&(usize, usize, f64)> = edges.iter().collect();
    e.sort_by(|a, b| b.2.total_cmp(&a.2));
    for &(i, j, _) in e {
        let (a, b) = (find(&mut uf, i), find(&mut uf, j));
        if a == b {
            continue;
        }
        uf[a] = b;
        adj[i].push(j);
        adj[j].push(i);
    }
    adj
}

/// Breadth-first walk of tree `adj` from `roots` (in order): (parent or None, order, component).
pub fn walk_tree(adj: &[Vec<usize>], roots: &[usize]) -> (Vec<Option<usize>>, Vec<usize>, Vec<usize>) {
    let n = adj.len();
    let mut parent = vec![None; n];
    let mut comp = vec![0usize; n];
    let mut order = Vec::with_capacity(n);
    let mut c = 0;
    for &r in roots {
        if comp[r] != 0 {
            continue;
        }
        c += 1;
        comp[r] = c;
        let mut queue = std::collections::VecDeque::from([r]);
        while let Some(v) = queue.pop_front() {
            order.push(v);
            for &u in &adj[v] {
                if comp[u] != 0 {
                    continue;
                }
                comp[u] = c;
                parent[u] = Some(v);
                queue.push_back(u);
            }
        }
    }
    (parent, order, comp)
}

/// Best reference image: the centre (fewest hops to the farthest image) of the largest group.
pub fn tree_center(adj: &[Vec<usize>]) -> usize {
    let n = adj.len();
    if n == 0 {
        return 0;
    }
    let all: Vec<usize> = (0..n).collect();
    let (_, _, comp) = walk_tree(adj, &all);
    let ncomp = *comp.iter().max().unwrap_or(&1);
    let big = (1..=ncomp).max_by_key(|c| comp.iter().filter(|x| **x == *c).count()).unwrap_or(1);
    let (mut best, mut beste) = (0usize, usize::MAX);
    for v in 0..n {
        if comp[v] != big {
            continue;
        }
        let (p, order, _) = walk_tree(adj, &[v]);
        let mut depth = vec![0usize; n];
        for &u in &order {
            if u != v {
                depth[u] = depth[p[u].unwrap()] + 1;
            }
        }
        let e = order.iter().map(|&u| depth[u]).max().unwrap_or(0);
        if e < beste {
            best = v;
            beste = e;
        }
    }
    best
}

/// Transforms of all images into the frame of `ref_`, following the tree.
/// `h[(i, j)]` maps image j into image i. Images not connected to `ref_` are
/// placed side by side to its right. Each result is scaled to determinant 1.
pub fn place(h: &HashMap<(usize, usize), M3>, parent: &[Option<usize>], order: &[usize], ref_: usize, widths: &[usize]) -> Vec<M3> {
    let n = parent.len();
    let mut g = vec![M3::identity(); n];
    let mut x = 1.05 * widths[ref_] as f64;
    for &v in order {
        match parent[v] {
            None => {
                if v != ref_ {
                    g[v] = translation(x, 0.0);
                    x += 1.05 * widths[v] as f64;
                }
            }
            Some(p) => {
                g[v] = match h.get(&(p, v)) {
                    Some(hpv) => g[p] * hpv,
                    None => g[p] * inv(&h[&(v, p)]),
                };
            }
        }
    }
    g.iter().map(|gi| gi / gi.determinant().cbrt()).collect()
}

/// Focal length (px) implied by homographies of a rotating camera (Szeliski's
/// method, as in OpenCV). `pairs` holds (H, c_i, c_j) with H mapping image j
/// into image i and c the image centres. None if no pair gives an estimate.
pub fn estimate_focal(pairs: &[(M3, Pt, Pt)]) -> Option<f64> {
    let mut est = Vec::new();
    for (hm, c1, c2) in pairs {
        let hh = translation(-c1[0], -c1[1]) * hm * translation(c2[0], c2[1]);
        // row-major
        let mut h = [hh[(0, 0)], hh[(0, 1)], hh[(0, 2)], hh[(1, 0)], hh[(1, 1)], hh[(1, 2)], hh[(2, 0)], hh[(2, 1)], hh[(2, 2)]];
        let h8 = h[8];
        h.iter_mut().for_each(|v| *v /= h8);
        let pick = |d1: f64, d2: f64, v1: f64, v2: f64| -> f64 {
            let (mut v1, mut v2) = (v1, v2);
            if v1 < v2 {
                std::mem::swap(&mut v1, &mut v2);
            }
            if v1 > 0.0 && v2 > 0.0 {
                (if d1.abs() > d2.abs() { v1 } else { v2 }).sqrt()
            } else if v1 > 0.0 {
                v1.sqrt()
            } else {
                f64::NAN
            }
        };
        let f1 = {
            let d1 = h[6] * h[7];
            let d2 = (h[7] - h[6]) * (h[7] + h[6]);
            let v1 = if d1 != 0.0 { -(h[0] * h[1] + h[3] * h[4]) / d1 } else { -1.0 };
            let v2 = if d2 != 0.0 { (h[0] * h[0] + h[3] * h[3] - h[1] * h[1] - h[4] * h[4]) / d2 } else { -1.0 };
            pick(d1, d2, v1, v2)
        };
        let f0 = {
            let d1 = h[0] * h[3] + h[1] * h[4];
            let d2 = h[0] * h[0] + h[1] * h[1] - h[3] * h[3] - h[4] * h[4];
            let v1 = if d1 != 0.0 { -h[2] * h[5] / d1 } else { -1.0 };
            let v2 = if d2 != 0.0 { (h[5] * h[5] - h[2] * h[2]) / d2 } else { -1.0 };
            pick(d1, d2, v1, v2)
        };
        let f = (f0 * f1).sqrt();
        if f.is_finite() && f > 0.0 {
            est.push(f);
        }
    }
    if est.is_empty() {
        None
    } else {
        Some(median_f64(est))
    }
}

// --------------------------------------------------------------------------
// Global refinement (bundle adjustment of a rotating camera)
// --------------------------------------------------------------------------

fn skew(w: &Vector3<f64>) -> M3 {
    M3::new(0.0, -w[2], w[1], w[2], 0.0, -w[0], -w[1], w[0], 0.0)
}

/// Rotation matrix for the axis-angle vector `w`.
pub fn rodrigues(w: &Vector3<f64>) -> M3 {
    let th = w.norm();
    if th < 1e-12 {
        return M3::identity() + skew(w);
    }
    let k = skew(&(w / th));
    M3::identity() + th.sin() * k + (1.0 - th.cos()) * k * k
}

/// Closest rotation matrix to M.
pub fn nearest_rotation(m: &M3) -> M3 {
    let svd = m.svd(true, true);
    let (u, vt) = (svd.u.unwrap(), svd.v_t.unwrap());
    let r = u * vt;
    if r.determinant() < 0.0 {
        u * M3::from_diagonal(&Vector3::new(1.0, 1.0, -1.0)) * vt
    } else {
        r
    }
}

pub fn kmat(f: f64, c: Pt) -> M3 {
    M3::new(f, 0.0, c[0], 0.0, f, c[1], 0.0, 0.0, 1.0)
}

/// Inlier points of an accepted pair: (i, j, points in i, points in j).
pub type MatchSet = (usize, usize, Vec<Pt>, Vec<Pt>);

pub struct BundleResult {
    pub g: Vec<M3>,
    /// Focal length (px) of the reference image.
    pub f: f64,
    /// The lens distortion shared by all images (with `per_image`: their mean).
    pub k1: f64,
    pub k2: f64,
    /// Each image's lens distortion (r in units of its own focal length).
    pub lens: Vec<Lens>,
    pub rms_before: f64,
    pub rms_after: f64,
    /// Median error (px) of each entry of `matches`, NaN for pairs that were not used.
    pub med: Vec<f64>,
    /// Each image's focal length ÷ the reference image's (1 without zoom groups).
    pub focal: Vec<f64>,
    /// Turning of the sky (axis × rad/s, in the reference camera's frame), if star pairs were used.
    pub sky: Option<[f64; 3]>,
}

/// What else the refinement knows about the shots (all optional).
#[derive(Clone, Debug, Default)]
pub struct BundleOpts {
    /// Zoom group of each image (images shot at the same focal length; empty =
    /// all alike). Each group other than the reference's gets its own focal length.
    pub group: Vec<usize>,
    /// Initial focal length of each image ÷ the reference image's (empty = all 1).
    pub focal: Vec<f64>,
    /// Capture time of each image in seconds (empty = unknown).
    pub time: Vec<f64>,
    /// Which entries of `matches` are star pairs: the sky turned between their shots.
    pub sky: Vec<bool>,
    /// Lens distortion as a polynomial (k1·r² + k2·r⁴, for the wavy "moustache"
    /// distortion) instead of k1 alone (with `distortion`).
    pub poly: bool,
    /// Each image gets its own lens distortion (kept near the common one where
    /// its points say little), instead of one for all (with `distortion`).
    pub per_image: bool,
    /// For each entry of `matches` placed by hand: how much it weighs, shared by
    /// its points (an automatic pair weighs 1 per point, up to `maxpts`), and its
    /// large errors count in full. 0 or missing: an automatic pair.
    pub by_hand: Vec<f64>,
}

/// How strongly an image's own distortion is held to the common one: a
/// difference of 0.05 in k1 or k2 costs as much as 100 px² of residuals.
const LENS_PRIOR: f64 = 100.0 / (0.05 * 0.05);

/// Refine all images together, assuming the camera only rotated: every
/// accepted pair at once, the error spread evenly.
/// `g`: initial transforms (image → reference plane); `members`: images to
/// refine; `huber`: residuals above this (px) count less. With `distortion`
/// the lens's radial distortion is estimated too (see `BundleOpts` for k2 and
/// a distortion per image).
#[allow(clippy::too_many_arguments)]
pub fn bundle_adjust(
    g: &[M3],
    centers: &[Pt],
    ref_: usize,
    f: f64,
    members: &[usize],
    matches: &[MatchSet],
    iters: usize,
    huber: f64,
    maxpts: usize,
    distortion: bool,
) -> BundleResult {
    bundle_adjust_with(g, centers, ref_, f, members, matches, iters, huber, maxpts, distortion, &BundleOpts::default())
}

/// `bundle_adjust` with zoom groups (a focal length per group) and the turning
/// sky (one rotation rate for all star pairs, from their capture times).
#[allow(clippy::too_many_arguments)]
pub fn bundle_adjust_with(
    g: &[M3],
    centers: &[Pt],
    ref_: usize,
    f: f64,
    members: &[usize],
    matches: &[MatchSet],
    iters: usize,
    huber: f64,
    maxpts: usize,
    distortion: bool,
    opts: &BundleOpts,
) -> BundleResult {
    let n = g.len();
    let mut inset = vec![false; n];
    for &m in members {
        inset[m] = true;
    }
    let sub = |p: &[Pt]| -> Vec<Pt> {
        let k = p.len().min(maxpts);
        if k == 0 {
            return vec![];
        }
        (0..k).map(|t| p[((t as f64) * (p.len() - 1) as f64 / (k.max(2) - 1) as f64).round() as usize]).collect()
    };
    let used: Vec<usize> =
        (0..matches.len()).filter(|&k| inset[matches[k].0] && inset[matches[k].1] && !matches[k].2.is_empty()).collect();
    let e: Vec<MatchSet> = used.iter().map(|&k| (matches[k].0, matches[k].1, sub(&matches[k].2), sub(&matches[k].3))).collect();
    // Points placed by hand: the weight of each, and no damping of large errors.
    let hand: Vec<Option<f64>> = used.iter().zip(&e).map(|(&k, m)| opts.by_hand.get(k).copied().filter(|w| *w > 0.0).map(|w| w / m.2.len() as f64)).collect();
    let rho0: Vec<f64> = (0..n).map(|i| opts.focal.get(i).copied().filter(|v| v.is_finite() && *v > 0.0).unwrap_or(1.0)).collect();
    if e.is_empty() {
        let lens = (0..n).map(|i| Lens::new(0.0, 0.0, f * rho0[i] / rho0[ref_])).collect();
        return BundleResult { g: g.to_vec(), f, k1: 0.0, k2: 0.0, lens, rms_before: f64::NAN, rms_after: f64::NAN, med: vec![f64::NAN; matches.len()], focal: rho0, sky: None };
    }
    // Zoom groups: the reference's group is 0 (its focal length is f), the others are numbered 1…
    let gid = |i: usize| opts.group.get(i).copied().unwrap_or(0);
    let mut groups: Vec<usize> = vec![gid(ref_)];
    for &m in members {
        if !groups.contains(&gid(m)) {
            groups.push(gid(m));
        }
    }
    let grp: Vec<usize> = (0..n).map(|i| groups.iter().position(|&x| x == gid(i)).unwrap_or(0)).collect();
    let time = |i: usize| opts.time.get(i).copied().filter(|t| t.is_finite()).unwrap_or(0.0);
    let skyed: Vec<bool> = used.iter().map(|&k| opts.sky.get(k).copied().unwrap_or(false) && (time(matches[k].0) - time(matches[k].1)).abs() > 0.0).collect();
    // The sky's turning shows only where star pairs and ground pairs meet (with
    // star pairs alone the camera rotations take it up).
    let use_sky = skyed.iter().any(|&b| b) && used.iter().any(|&k| !opts.sky.get(k).copied().unwrap_or(false));
    // Camera rotations from the initial transforms: G_i = K_ref R_iᵀ K_i⁻¹.
    let r0: Vec<M3> = (0..n)
        .map(|i| if inset[i] { nearest_rotation(&(inv(&kmat(f, centers[ref_])) * g[i] * kmat(f * rho0[i], centers[i]))).transpose() } else { M3::identity() })
        .collect();
    let free: Vec<usize> = members.iter().copied().filter(|&i| i != ref_).collect();
    let col: HashMap<usize, usize> = free.iter().enumerate().map(|(k, &i)| (i, 3 * k)).collect();
    // Parameters: rotations (3 per free image), log focal, log focal ratio per
    // other group, the common k1 and k2, each member's own Δk1 and Δk2, sky turning (3).
    let c_lf = 3 * free.len();
    let c_grp = c_lf + 1; // group q ≥ 1 at c_grp + q - 1
    let c_k1 = c_grp + groups.len() - 1;
    let c_own = c_k1 + 2;
    let own: HashMap<usize, usize> = members.iter().enumerate().map(|(k, &i)| (i, c_own + 2 * k)).collect();
    let (fit_k1, fit_k2, fit_own) = (distortion, distortion && opts.poly, distortion && opts.per_image);
    let c_sky = c_own + 2 * members.len();
    let np = c_sky + if use_sky { 3 } else { 0 };
    let mut x = vec![0.0; np];
    x[c_lf] = f.ln();
    // Within a group the focal lengths keep their given ratios (all alike for
    // an EXIF focal length; measured ones for photos found on the star
    // catalogue); the group as a whole is fitted.
    let mut mean_ln = vec![rho0[ref_].ln(); groups.len()];
    for (q, _) in groups.iter().enumerate().skip(1) {
        // start from the mean ratio of the group
        let v: Vec<f64> = members.iter().filter(|&&m| grp[m] == q).map(|&m| rho0[m].ln()).collect();
        mean_ln[q] = v.iter().sum::<f64>() / v.len().max(1) as f64;
        x[c_grp + q - 1] = mean_ln[q];
    }
    let rel: Vec<f64> = (0..n).map(|i| rho0[i].ln() - mean_ln[grp[i]]).collect();
    let rot = |x: &[f64], i: usize| -> M3 {
        match col.get(&i) {
            Some(&c) => rodrigues(&Vector3::new(x[c], x[c + 1], x[c + 2])) * r0[i],
            None => r0[i],
        }
    };
    let focal = |x: &[f64], i: usize| -> f64 { (x[c_lf] + rel[i] + if grp[i] == 0 { 0.0 } else { x[c_grp + grp[i] - 1] }).exp() };
    let lens = |x: &[f64], i: usize| -> Lens {
        let d = own.get(&i).map(|&c| (x[c], x[c + 1])).unwrap_or((0.0, 0.0));
        Lens::new(x[c_k1] + d.0, x[c_k1 + 1] + d.1, focal(x, i))
    };
    // Each image's corner radius in units of its focal length (the lens must not fold the photo up to there).
    let rmax = |x: &[f64], i: usize| 1.05 * (centers[i][0] - 0.5).hypot(centers[i][1] - 0.5) / focal(x, i);
    let prior = |x: &[f64]| -> f64 { if fit_own { own.values().map(|&c| LENS_PRIOR * (x[c] * x[c] + x[c + 1] * x[c + 1])).sum() } else { 0.0 } };
    let resid = |x: &[f64], q: usize| -> Vec<Pt> {
        let (i, j, pi, pj) = &e[q];
        let (ri, rj) = (rot(x, *i), rot(x, *j));
        let s = if use_sky && skyed[q] { rodrigues(&(Vector3::new(x[c_sky], x[c_sky + 1], x[c_sky + 2]) * (time(*j) - time(*i)))) } else { M3::identity() };
        let h = kmat(focal(x, *j), centers[*j]) * rj * s * ri.transpose() * inv(&kmat(focal(x, *i), centers[*i]));
        let (li, lj) = (lens(x, *i), lens(x, *j));
        (0..pi.len())
            .map(|k| {
                let (ux, uy) = undistort(pi[k][0], pi[k][1], centers[*i], li);
                let (px, py) = apply_h(&h, ux, uy);
                let (u, v) = undistort(pj[k][0], pj[k][1], centers[*j], lj);
                [px - u, py - v]
            })
            .collect()
    };
    // Columns that move the residuals of pair q.
    let cols_of = |q: usize| -> Vec<usize> {
        let (i, j) = (e[q].0, e[q].1);
        let mut c: Vec<usize> = Vec::new();
        for img in [i, j] {
            if let Some(&k) = col.get(&img) {
                c.extend([k, k + 1, k + 2]);
            }
        }
        c.push(c_lf);
        for img in [i, j] {
            if grp[img] > 0 && !c.contains(&(c_grp + grp[img] - 1)) {
                c.push(c_grp + grp[img] - 1);
            }
        }
        if fit_k1 {
            c.push(c_k1);
        }
        if fit_k2 {
            c.push(c_k1 + 1);
        }
        if fit_own {
            for img in [i, j] {
                c.push(own[&img]);
                if fit_k2 {
                    c.push(own[&img] + 1);
                }
            }
        }
        if use_sky && skyed[q] {
            c.extend([c_sky, c_sky + 1, c_sky + 2]);
        }
        c
    };
    let rhof = |d: f64| if d <= huber { d * d } else { 2.0 * huber * d - huber * huber };
    let cost = |x: &[f64]| -> f64 { (0..e.len()).into_par_iter().map(|q| resid(x, q).iter().map(|r| { let d = r[0].hypot(r[1]); hand[q].map_or_else(|| rhof(d), |w| w * d * d) }).sum::<f64>()).collect::<Vec<f64>>().iter().sum::<f64>() + prior(x) };
    let rms = |x: &[f64]| -> f64 {
        let (mut s, mut c) = (0.0, 0usize);
        for q in 0..e.len() {
            for r in resid(x, q) {
                s += r[0] * r[0] + r[1] * r[1];
                c += 1;
            }
        }
        (s / c.max(1) as f64).sqrt()
    };
    // The sky's turning is tiny per second: scale its step so the solver sees it like the others.
    let step = |c: usize| if use_sky && c >= c_sky { 1e-10 } else { 1e-6 };
    let rms0 = rms(&x);
    let mut c0 = cost(&x);
    let mut lambda = 1e-3;
    for _ in 0..iters {
        // Normal equations: each pair's small block in parallel, summed in order (reproducible).
        let blocks: Vec<(Vec<usize>, Vec<f64>, Vec<f64>)> = (0..e.len())
            .into_par_iter()
            .map(|q| {
                let r = resid(&x, q);
                let wt: Vec<f64> = r.iter().map(|p| { let d = p[0].hypot(p[1]); hand[q].unwrap_or(if d <= huber { 1.0 } else { huber / d }) }).collect();
                let cols = cols_of(q);
                let js: Vec<Vec<f64>> = cols
                    .iter()
                    .map(|&c| {
                        let mut x2 = x.clone();
                        x2[c] += step(c);
                        let r2 = resid(&x2, q);
                        (0..r.len()).flat_map(|k| [(r2[k][0] - r[k][0]) / step(c), (r2[k][1] - r[k][1]) / step(c)]).collect()
                    })
                    .collect();
                let m2 = 2 * r.len();
                let rv: Vec<f64> = r.iter().flat_map(|p| [p[0], p[1]]).collect();
                let nc = cols.len();
                let mut a = vec![0.0; nc * nc];
                let mut b = vec![0.0; nc];
                for u in 0..nc {
                    b[u] = (0..m2).map(|k| js[u][k] * wt[k / 2] * rv[k]).sum();
                    for v in 0..nc {
                        a[u * nc + v] = (0..m2).map(|k| js[u][k] * wt[k / 2] * js[v][k]).sum();
                    }
                }
                (cols, a, b)
            })
            .collect();
        let mut jtj = DMatrix::<f64>::zeros(np, np);
        let mut jtr = DVector::<f64>::zeros(np);
        if fit_own {
            for &c in own.values() {
                for k in [c, c + 1] {
                    jtj[(k, k)] += LENS_PRIOR;
                    jtr[k] += LENS_PRIOR * x[k];
                }
            }
        }
        // Lens terms not fitted stay put (and keep the system regular).
        let unused = (!fit_k1).then_some(c_k1).into_iter().chain((!fit_k2).then_some(c_k1 + 1)).chain(own.values().flat_map(|&c| [c, c + 1]).filter(|_| !fit_own));
        for k in unused.collect::<Vec<_>>() {
            jtj[(k, k)] = 1.0;
        }
        for (cols, a, b) in &blocks {
            let nc = cols.len();
            for u in 0..nc {
                jtr[cols[u]] += b[u];
                for v in 0..nc {
                    jtj[(cols[u], cols[v])] += a[u * nc + v];
                }
            }
        }
        let mut improved = false;
        for _ in 0..10 {
            let mut a = jtj.clone();
            for k in 0..np {
                a[(k, k)] += lambda * (jtj[(k, k)] + 1e-9);
            }
            let Some(delta) = a.lu().solve(&(-&jtr)) else { lambda *= 4.0; continue };
            let mut xn: Vec<f64> = (0..np).map(|k| x[k] + delta[k]).collect();
            xn[c_k1] = if fit_k1 { xn[c_k1].clamp(-0.5, 0.5) } else { 0.0 };
            xn[c_k1 + 1] = if fit_k2 { xn[c_k1 + 1].clamp(-0.5, 0.5) } else { 0.0 };
            for &c in own.values() {
                xn[c] = if fit_own { xn[c].clamp(-0.5, 0.5) } else { 0.0 };
                xn[c + 1] = if fit_own && fit_k2 { xn[c + 1].clamp(-0.5, 0.5) } else { 0.0 };
            }
            // A lens that folds a photo over itself is no solution.
            if !members.iter().all(|&i| lens(&xn, i).monotonic(rmax(&xn, i))) {
                lambda *= 4.0;
                continue;
            }
            let cn = cost(&xn);
            if cn < c0 {
                let rel = (c0 - cn) / c0;
                x = xn;
                c0 = cn;
                lambda = (lambda / 3.0).max(1e-9);
                improved = rel >= 1e-7;
                break;
            }
            lambda *= 4.0;
        }
        if !improved {
            break;
        }
    }
    let fn_ = x[c_lf].exp();
    let mut gn = g.to_vec();
    let mut rho = rho0.clone();
    for &i in members {
        rho[i] = focal(&x, i) / fn_;
        let m = kmat(fn_, centers[ref_]) * rot(&x, i).transpose() * inv(&kmat(focal(&x, i), centers[i]));
        gn[i] = m / m.determinant().cbrt();
    }
    let mut med = vec![f64::NAN; matches.len()];
    for (q, k) in used.iter().enumerate() {
        med[*k] = median_f64(resid(&x, q).iter().map(|p| p[0].hypot(p[1])));
    }
    // The sky's axis in the reference camera's frame (the solver works in world = reference camera orientation).
    let sky = use_sky.then(|| {
        let w = r0[ref_] * Vector3::new(x[c_sky], x[c_sky + 1], x[c_sky + 2]);
        [w[0], w[1], w[2]]
    });
    let lenses: Vec<Lens> = (0..n).map(|i| lens(&x, i)).collect();
    let (k1, k2) = if fit_own {
        let m = members.len().max(1) as f64;
        (members.iter().map(|&i| lenses[i].k1).sum::<f64>() / m, members.iter().map(|&i| lenses[i].k2).sum::<f64>() / m)
    } else {
        (x[c_k1], x[c_k1 + 1])
    };
    BundleResult { g: gn, f: fn_, k1, k2, lens: lenses, rms_before: rms0, rms_after: rms(&x), med, focal: rho, sky }
}

/// Camera rotation (yaw right, pitch down, roll clockwise; radians) as a
/// homography of the reference image plane.
pub fn rotation_h(yaw: f64, pitch: f64, f: f64, c: Pt, roll: f64) -> M3 {
    let k = kmat(f, c);
    let ry = M3::new(yaw.cos(), 0.0, yaw.sin(), 0.0, 1.0, 0.0, -yaw.sin(), 0.0, yaw.cos());
    let rx = M3::new(1.0, 0.0, 0.0, 0.0, pitch.cos(), pitch.sin(), 0.0, -pitch.sin(), pitch.cos());
    let rz = M3::new(roll.cos(), -roll.sin(), 0.0, roll.sin(), roll.cos(), 0.0, 0.0, 0.0, 1.0);
    k * rz * ry * rx * inv(&k)
}

/// Per-image colour factors (red, green, blue) that make the photos agree
/// where they overlap: brightness and colour (a phone's white balance or
/// exposure changing from shot to shot). `pairs` holds every accepted pair:
/// (image i, image j, points in i, the same points in j), best spread over the
/// whole overlap (matched points alone miss a smooth sky). The factors
/// are fitted over all pairs at once (least squares on log ratios, each pair's
/// ratio the median over its points, so a moving cloud or person does not
/// count), and image `fixed` keeps its own (1, 1, 1). Points that are burnt out
/// or nearly black in either photo are left out. Images not linked to `fixed`
/// keep (1, 1, 1).
pub fn even_out(imgs: &[&Img], pairs: &[(usize, usize, Vec<Pt>, Vec<Pt>)], fixed: usize) -> Vec<[f64; 3]> {
    let n = imgs.len();
    // Mean colour of the 7×7 patch around a point (tolerates small position errors).
    let patch = |img: &Img, q: &Pt| -> Option<[f64; 3]> {
        let (h, w) = (img.h as i64, img.w as i64);
        let (cx, cy) = (q[0].round() as i64, q[1].round() as i64);
        if cx < 4 || cy < 4 || cx > w - 3 || cy > h - 3 {
            return None;
        }
        let mut s = [0.0f64; 3];
        for dy in -3..=3 {
            for dx in -3..=3 {
                let c = img.at((cy + dy - 1) as usize, (cx + dx - 1) as usize);
                if c.iter().any(|&v| !(v.is_finite()) || v > 0.95) {
                    return None;
                }
                for k in 0..3 {
                    s[k] += c[k] as f64;
                }
            }
        }
        let s = s.map(|v| v / 49.0);
        (s.iter().all(|&v| v > 0.004)).then_some(s)
    };
    // One equation per pair and channel: x_j − x_i = ln(colour_i / colour_j).
    let mut eqs: Vec<(usize, usize, [f64; 3], f64)> = Vec::new();
    for (i, j, pi, pj) in pairs {
        let (i, j) = (*i, *j);
        if i >= n || j >= n || i == j {
            continue;
        }
        let mut r: [Vec<f64>; 3] = Default::default();
        for (a, b) in pi.iter().zip(pj) {
            if let (Some(ca), Some(cb)) = (patch(imgs[i], a), patch(imgs[j], b)) {
                for k in 0..3 {
                    r[k].push((ca[k] / cb[k]).ln());
                }
            }
        }
        if r[0].len() < 5 {
            continue;
        }
        let med = |v: &mut Vec<f64>| {
            v.sort_by(|a, b| a.total_cmp(b));
            v[v.len() / 2]
        };
        let m = [med(&mut r[0]), med(&mut r[1]), med(&mut r[2])];
        eqs.push((i, j, m, (r[0].len() as f64).sqrt()));
    }
    // Images linked to the fixed one (others stay as they are).
    let mut linked = vec![false; n];
    if fixed < n {
        linked[fixed] = true;
        let mut grew = true;
        while grew {
            grew = false;
            for &(i, j, _, _) in &eqs {
                if linked[i] != linked[j] {
                    (linked[i], linked[j]) = (true, true);
                    grew = true;
                }
            }
        }
    }
    let mut out = vec![[1.0; 3]; n];
    for k in 0..3 {
        // Normal equations; the fixed image is held at 0 by a strong prior,
        // a weak one keeps unlinked images at 0.
        let mut a = nalgebra::DMatrix::<f64>::zeros(n, n);
        let mut b = nalgebra::DVector::<f64>::zeros(n);
        for &(i, j, m, w) in &eqs {
            let w2 = w * w;
            a[(i, i)] += w2;
            a[(j, j)] += w2;
            a[(i, j)] -= w2;
            a[(j, i)] -= w2;
            b[j] += w2 * m[k];
            b[i] -= w2 * m[k];
        }
        for i in 0..n {
            a[(i, i)] += if i == fixed { 1e6 } else { 1e-6 };
        }
        if let Some(x) = a.lu().solve(&b) {
            for i in 0..n {
                if linked[i] && x[i].is_finite() {
                    out[i][k] = x[i].exp();
                }
            }
        }
    }
    out
}

// --------------------------------------------------------------------------
// Scripted entry point (the window runs these same steps one at a time)
// --------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct StitchParams {
    pub layout: Layout,
    pub cols: usize,
    pub snake: bool,
    pub refine: bool,
    pub feature_scale: f64,
    pub nkeypoints: usize,
    pub denoise: f64,
    pub ratio: f64,
    pub max_distance: f64,
    pub model: Model,
    pub ransac_thresh: f64,
    pub min_inliers: usize,
    pub projection: Projection,
    pub blend: Blend,
    pub sharpness: f64,
}

impl Default for StitchParams {
    fn default() -> Self {
        Self {
            layout: Layout::All,
            cols: 0,
            snake: false,
            refine: true,
            feature_scale: 0.5,
            nkeypoints: 5000,
            denoise: 1.5,
            ratio: 0.8,
            max_distance: 0.35,
            model: Model::Homography,
            ransac_thresh: 5.0,
            min_inliers: 20,
            projection: Projection::Cylindrical,
            blend: Blend::Smart,
            sharpness: 3.0,
        }
    }
}

/// Stitch images (in memory). `layout` chooses which pairs are matched; `refine`
/// runs the global refinement (homography model only).
pub fn stitch(imgs: &[Img], p: &StitchParams, log: &mut dyn FnMut(String)) -> Result<Img, String> {
    let n = imgs.len();
    if n < 2 {
        return Err("Need at least two images.".into());
    }
    let dp = DetectParams { scale: p.feature_scale, nkeypoints: p.nkeypoints, denoise: p.denoise, ..Default::default() };
    let feats: Vec<Features> = imgs.par_iter().map(|im| detect(im, &dp)).collect();
    let mut hs: HashMap<(usize, usize), M3> = HashMap::new();
    let mut matches: Vec<MatchSet> = Vec::new();
    let cols = if p.cols == 0 { n } else { p.cols };
    for (i, j) in candidate_pairs(n, p.layout, cols, p.snake) {
        let (pi, pj) = match_pair(&feats[i], &feats[j], p.ratio, p.max_distance);
        let Ok((hij, inl)) = ransac(&pj, &pi, p.model, 2000, p.ransac_thresh) else { continue };
        let nf = matches_in_overlap(&hij, &pi, &pj, (imgs[i].h, imgs[i].w), (imgs[j].h, imgs[j].w));
        if !accept_pair(nf, inl.len(), &hij, imgs[j].h, imgs[j].w, p.min_inliers, &inl.iter().map(|&k| pj[k]).collect::<Vec<_>>()).0 {
            continue;
        }
        log(format!("Pair {}-{}: {} matches, {} inliers", i + 1, j + 1, pi.len(), inl.len()));
        hs.insert((i, j), hij);
        matches.push((i, j, inl.iter().map(|&k| pi[k]).collect(), inl.iter().map(|&k| pj[k]).collect()));
    }
    let centers: Vec<Pt> = imgs.iter().map(|im| [(im.w as f64 + 1.0) / 2.0, (im.h as f64 + 1.0) / 2.0]).collect();
    let adj = spanning_tree(n, &matches.iter().map(|m| (m.0, m.1, m.2.len() as f64)).collect::<Vec<_>>());
    let ref_ = tree_center(&adj);
    let roots: Vec<usize> = std::iter::once(ref_).chain(0..n).collect();
    let (parent, order, comp) = walk_tree(&adj, &roots);
    let members: Vec<usize> = (0..n).filter(|&i| comp[i] == comp[ref_]).collect();
    if members.len() < n {
        log(format!("Images {:?} are not connected.", (0..n).filter(|&i| comp[i] != comp[ref_]).map(|i| i + 1).collect::<Vec<_>>()));
    }
    let f = estimate_focal(&hs.iter().map(|(&(i, j), h)| (*h, centers[i], centers[j])).collect::<Vec<_>>())
        .unwrap_or(imgs[ref_].w.max(imgs[ref_].h) as f64);
    let g = place(&hs, &parent, &order, ref_, &imgs.iter().map(|im| im.w).collect::<Vec<_>>());
    let (g, f, lens) = if p.refine && p.model == Model::Homography {
        let b = bundle_adjust(&g, &centers, ref_, f, &members, &matches, 40, p.ransac_thresh, 60, true);
        log(format!("Global refinement: rms error {:.2} → {:.2} px, lens distortion k1 = {:.3}", b.rms_before, b.rms_after, b.k1));
        (b.g, b.f, b.lens)
    } else {
        (g, f, vec![Lens::new(0.0, 0.0, f); n])
    };
    let o: Vec<Vec<Pt>> = g.iter().zip(imgs).enumerate().map(|(i, (gi, im))| outline(gi, im.h, im.w, p.projection, f, centers[ref_], lens[i], 24)).collect();
    let refs: Vec<&Img> = imgs.iter().collect();
    let cp = ComposeParams { projection: p.projection, f, c: centers[ref_], blend: p.blend, lenses: lens, sharpness: p.sharpness, ..Default::default() };
    Ok(compose(&refs, &g, bounds(&o), &cp, &vec![1.0; n], &vec![1.0; n], &imgs.iter().map(|im| (im.h, im.w)).collect::<Vec<_>>(), false).0)
}

/// Stitch image files.
pub fn stitch_files(paths: &[String], p: &StitchParams, raw_half: bool, log: &mut dyn FnMut(String)) -> Result<Img, String> {
    let opt = crate::io::LoadOptions { half: raw_half, ..Default::default() };
    let imgs: Result<Vec<Img>, String> = paths.par_iter().map(|pth| crate::io::load_any(pth, &opt)).collect();
    stitch(&imgs?, p, log)
}

/// What of the lens distortion the global refinement fits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LensFit {
    /// None: only the rotations (and focal lengths).
    Off,
    /// Radial k1: plain barrel or pincushion distortion.
    Radial,
    /// Polynomial k1·r² + k2·r⁴: also the wavy "moustache" distortion.
    Poly,
}

impl LensFit {
    pub const ALL: [LensFit; 3] = [LensFit::Off, LensFit::Radial, LensFit::Poly];
    pub fn name(self) -> &'static str {
        match self {
            LensFit::Off => "Off (rotations only)",
            LensFit::Radial => "Barrel / pincushion (k1)",
            LensFit::Poly => "Polynomial, moustache (k1, k2)",
        }
    }
    pub fn from_name(s: &str) -> Option<LensFit> {
        LensFit::ALL.iter().copied().find(|m| m.name() == s)
    }
}
