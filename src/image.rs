//! Image basics shared by the stitcher and the stacker: RGB and grey float
//! images, separable blur, anti-aliased resize, bilinear sampling, and a few
//! robust statistics (median, quantile, MAD).
//!
//! Pixel positions in the geometry code are 1-based and continuous, as in the
//! original formulas: the centre of the pixel at row `i`, column `j` (0-based
//! indices) is at `(x, y) = (j + 1, i + 1)`.

use rayon::prelude::*;
use std::ops::{Index, IndexMut};

/// A pixel value that can be added and scaled (grey or RGB).
pub trait Px: Copy + Send + Sync + Default + 'static {
    fn zero() -> Self;
    fn add(self, o: Self) -> Self;
    fn scale(self, k: f32) -> Self;
    fn lum(self) -> f32;
}

impl Px for f32 {
    #[inline]
    fn zero() -> Self {
        0.0
    }
    #[inline]
    fn add(self, o: Self) -> Self {
        self + o
    }
    #[inline]
    fn scale(self, k: f32) -> Self {
        self * k
    }
    #[inline]
    fn lum(self) -> f32 {
        self
    }
}

pub type Rgb = [f32; 3];

impl Px for Rgb {
    #[inline]
    fn zero() -> Self {
        [0.0; 3]
    }
    #[inline]
    fn add(self, o: Self) -> Self {
        [self[0] + o[0], self[1] + o[1], self[2] + o[2]]
    }
    #[inline]
    fn scale(self, k: f32) -> Self {
        [self[0] * k, self[1] * k, self[2] * k]
    }
    #[inline]
    fn lum(self) -> f32 {
        luminance(self)
    }
}

#[inline]
pub fn luminance(c: Rgb) -> f32 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

#[inline]
pub fn rgb_sub(a: Rgb, b: Rgb) -> Rgb {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
pub fn rgb_mul(a: Rgb, b: Rgb) -> Rgb {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}

#[inline]
pub fn rgb_div(a: Rgb, b: Rgb) -> Rgb {
    [a[0] / b[0], a[1] / b[1], a[2] / b[2]]
}

#[inline]
pub fn gray(v: f32) -> Rgb {
    [v, v, v]
}

/// A row-major image of pixels `T`.
#[derive(Clone, Debug, PartialEq)]
pub struct Image<T: Px> {
    pub w: usize,
    pub h: usize,
    pub px: Vec<T>,
}

pub type Img = Image<Rgb>;
pub type Gray = Image<f32>;

impl<T: Px> Image<T> {
    pub fn new(h: usize, w: usize) -> Self {
        Self { w, h, px: vec![T::zero(); w * h] }
    }
    pub fn filled(h: usize, w: usize, v: T) -> Self {
        Self { w, h, px: vec![v; w * h] }
    }
    pub fn from_vec(h: usize, w: usize, px: Vec<T>) -> Self {
        assert_eq!(px.len(), w * h, "pixel count does not match the size");
        Self { w, h, px }
    }
    pub fn from_fn(h: usize, w: usize, f: impl Fn(usize, usize) -> T + Sync) -> Self {
        let mut px = vec![T::zero(); w * h];
        px.par_chunks_mut(w.max(1)).enumerate().for_each(|(y, row)| {
            for (x, p) in row.iter_mut().enumerate() {
                *p = f(y, x);
            }
        });
        Self { w, h, px }
    }
    #[inline]
    pub fn size(&self) -> (usize, usize) {
        (self.h, self.w)
    }
    #[inline]
    pub fn len(&self) -> usize {
        self.px.len()
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.px.is_empty()
    }
    #[inline]
    pub fn at(&self, y: usize, x: usize) -> T {
        self.px[y * self.w + x]
    }
    #[inline]
    pub fn set(&mut self, y: usize, x: usize, v: T) {
        self.px[y * self.w + x] = v;
    }
    pub fn row(&self, y: usize) -> &[T] {
        &self.px[y * self.w..(y + 1) * self.w]
    }
    pub fn map<U: Px>(&self, f: impl Fn(T) -> U + Sync) -> Image<U> {
        let px: Vec<U> = self.px.par_iter().map(|&p| f(p)).collect();
        Image { w: self.w, h: self.h, px }
    }
    pub fn map_inplace(&mut self, f: impl Fn(T) -> T + Sync) {
        self.px.par_iter_mut().for_each(|p| *p = f(*p));
    }
    pub fn zip_map<U: Px, V: Px>(&self, o: &Image<U>, f: impl Fn(T, U) -> V + Sync) -> Image<V> {
        assert_eq!((self.h, self.w), (o.h, o.w));
        let px: Vec<V> = self.px.par_iter().zip(o.px.par_iter()).map(|(&a, &b)| f(a, b)).collect();
        Image { w: self.w, h: self.h, px }
    }
    /// Every `step`-th pixel (a cheap subsample for statistics).
    pub fn subsample(&self, step: usize) -> impl Iterator<Item = T> + '_ {
        self.px.iter().step_by(step.max(1)).copied()
    }
    /// Step that leaves about `n` samples.
    pub fn step_for(&self, n: usize) -> usize {
        (self.len() / n.max(1)).max(1)
    }
    pub fn crop(&self, y0: usize, y1: usize, x0: usize, x1: usize) -> Self {
        let (h, w) = (y1 - y0, x1 - x0);
        let mut px = Vec::with_capacity(h * w);
        for y in y0..y1 {
            px.extend_from_slice(&self.px[y * self.w + x0..y * self.w + x1]);
        }
        Self { w, h, px }
    }
    pub fn flip_rows(&self) -> Self {
        let mut px = Vec::with_capacity(self.len());
        for y in (0..self.h).rev() {
            px.extend_from_slice(self.row(y));
        }
        Self { w: self.w, h: self.h, px }
    }
    pub fn transpose(&self) -> Self {
        Self::from_fn(self.w, self.h, |y, x| self.at(x, y))
    }
    pub fn rotate180(&self) -> Self {
        let mut px = self.px.clone();
        px.reverse();
        Self { w: self.w, h: self.h, px }
    }
    pub fn flip_cols(&self) -> Self {
        Self::from_fn(self.h, self.w, |y, x| self.at(y, self.w - 1 - x))
    }
}

impl<T: Px> Index<(usize, usize)> for Image<T> {
    type Output = T;
    #[inline]
    fn index(&self, (y, x): (usize, usize)) -> &T {
        &self.px[y * self.w + x]
    }
}
impl<T: Px> IndexMut<(usize, usize)> for Image<T> {
    #[inline]
    fn index_mut(&mut self, (y, x): (usize, usize)) -> &mut T {
        &mut self.px[y * self.w + x]
    }
}

impl Img {
    pub fn luminance(&self) -> Gray {
        self.map(luminance)
    }
    pub fn channel(&self, c: usize) -> Gray {
        self.map(move |p| p[c])
    }
}

/// Elementwise sum of two images.
pub fn add<T: Px>(a: &Image<T>, b: &Image<T>) -> Image<T> {
    a.zip_map(b, |p, q| p.add(q))
}
/// Elementwise difference of two images.
pub fn sub<T: Px>(a: &Image<T>, b: &Image<T>) -> Image<T> {
    a.zip_map(b, |p, q| p.add(q.scale(-1.0)))
}

pub fn gauss_kernel(sigma: f64) -> Vec<f32> {
    let r = (3.0 * sigma).ceil() as i64;
    let mut k: Vec<f32> = (-r..=r).map(|x| (-(x * x) as f64 / (2.0 * sigma * sigma)).exp() as f32).collect();
    let s: f32 = k.iter().sum();
    k.iter_mut().for_each(|v| *v /= s);
    k
}

/// Separable Gaussian blur with clamped borders (multi-threaded).
pub fn blur<T: Px>(a: &Image<T>, sigma: f64) -> Image<T> {
    if sigma <= 0.0 || a.is_empty() {
        return a.clone();
    }
    let k = gauss_kernel(sigma);
    let r = (k.len() / 2) as i64;
    let (h, w) = (a.h as i64, a.w as i64);
    // Vertical pass: whole rows at a time (contiguous, the compiler vectorises it).
    let mut b = Image::<T>::new(a.h, a.w);
    b.px.par_chunks_mut(a.w).enumerate().for_each(|(i, row)| {
        for t in -r..=r {
            let ii = (i as i64 + t).clamp(0, h - 1) as usize;
            let kt = k[(t + r) as usize];
            for (out, p) in row.iter_mut().zip(&a.px[ii * a.w..(ii + 1) * a.w]) {
                *out = out.add(p.scale(kt));
            }
        }
    });
    // Horizontal pass: the inside tap by tap over the whole row (vectorises; the
    // same order of additions per pixel), the borders clamped.
    let mut c = Image::<T>::new(a.h, a.w);
    c.px.par_chunks_mut(a.w).enumerate().for_each(|(i, row)| {
        let src = &b.px[i * a.w..(i + 1) * a.w];
        let ru = r as usize;
        let inner = if a.w > 2 * ru { ru..a.w - ru } else { 0..0 };
        for (t, &kt) in k.iter().enumerate().filter(|_| !inner.is_empty()) {
            let n = inner.len();
            for (out, p) in row[inner.clone()].iter_mut().zip(&src[inner.start + t - ru..inner.start + t - ru + n]) {
                *out = out.add(p.scale(kt));
            }
        }
        for j in (0..a.w).filter(|j| !inner.contains(j)) {
            let mut s = T::zero();
            for t in -r..=r {
                let jj = (j as i64 + t).clamp(0, w - 1) as usize;
                s = s.add(src[jj].scale(k[(t + r) as usize]));
            }
            row[j] = s;
        }
    });
    c
}

/// `blur(a, sigma)` at the pixels (2i, 2j) only: the step down a Gaussian
/// pyramid, a quarter of the work of blurring everything (the same sums).
pub fn blur_half<T: Px>(a: &Image<T>, sigma: f64) -> Image<T> {
    let (h2, w2) = (a.h.div_ceil(2), a.w.div_ceil(2));
    if sigma <= 0.0 || a.is_empty() {
        return Image::from_fn(h2, w2, |i, j| a.at(2 * i, 2 * j));
    }
    let k = gauss_kernel(sigma);
    let r = (k.len() / 2) as i64;
    let (h, w) = (a.h as i64, a.w as i64);
    let mut out = Image::<T>::new(h2, w2);
    out.px.par_chunks_mut(w2).enumerate().for_each(|(i, orow)| {
        // vertical pass of row 2i, whole width
        let mut row = vec![T::zero(); a.w];
        for t in -r..=r {
            let ii = (2 * i as i64 + t).clamp(0, h - 1) as usize;
            let kt = k[(t + r) as usize];
            for (o, p) in row.iter_mut().zip(&a.px[ii * a.w..(ii + 1) * a.w]) {
                *o = o.add(p.scale(kt));
            }
        }
        // horizontal pass at the even columns
        for (j, o) in orow.iter_mut().enumerate() {
            let mut s = T::zero();
            for t in -r..=r {
                let jj = (2 * j as i64 + t).clamp(0, w - 1) as usize;
                s = s.add(row[jj].scale(k[(t + r) as usize]));
            }
            *o = s;
        }
    });
    out
}

/// Average k×k blocks (fast integer downscale).
pub fn block_average<T: Px>(a: &Image<T>, k: usize) -> Image<T> {
    let (h, w) = (a.h / k, a.w / k);
    let inv = 1.0 / (k * k) as f32;
    let mut b = Image::<T>::new(h, w);
    b.px.par_chunks_mut(w.max(1)).enumerate().for_each(|(i, row)| {
        for (j, out) in row.iter_mut().enumerate() {
            let mut s = T::zero();
            for di in 0..k {
                for dj in 0..k {
                    s = s.add(a.px[(i * k + di) * a.w + j * k + dj]);
                }
            }
            *out = s.scale(inv);
        }
    });
    b
}

/// Bilinear interpolation at 1-based position (y, x); positions outside the
/// image use its edge pixels (never extrapolates); 1-pixel-wide images are allowed.
#[inline]
pub fn bilinear<T: Px>(img: &Image<T>, y: f64, x: f64) -> T {
    let (h, w) = (img.h as i64, img.w as i64);
    let y0 = (y.floor() as i64).clamp(1, (h - 1).max(1));
    let x0 = (x.floor() as i64).clamp(1, (w - 1).max(1));
    let y1 = (y0 + 1).min(h);
    let x1 = (x0 + 1).min(w);
    let dy = ((y - y0 as f64) as f32).clamp(0.0, 1.0);
    let dx = ((x - x0 as f64) as f32).clamp(0.0, 1.0);
    let p = |yy: i64, xx: i64| img.px[((yy - 1) * w + (xx - 1)) as usize];
    let top = p(y0, x0).scale(1.0 - dx).add(p(y0, x1).scale(dx));
    let bot = p(y1, x0).scale(1.0 - dx).add(p(y1, x1).scale(dx));
    top.scale(1.0 - dy).add(bot.scale(dy))
}

/// Bilinear interpolation on a separable grid: output pixel (i, j) is
/// `bilinear(img, ys[i], xs[j])`, exactly, with the per-axis work (rounding,
/// clamping) done once per row and column instead of per pixel.
pub fn bilinear_grid<T: Px>(img: &Image<T>, ys: &[f64], xs: &[f64]) -> Image<T> {
    let axis = |v: f64, n: usize| {
        let n = n as i64;
        let v0 = (v.floor() as i64).clamp(1, (n - 1).max(1));
        let v1 = (v0 + 1).min(n);
        ((v0 - 1) as usize, (v1 - 1) as usize, ((v - v0 as f64) as f32).clamp(0.0, 1.0))
    };
    let xt: Vec<(usize, usize, f32)> = xs.iter().map(|&x| axis(x, img.w)).collect();
    let mut out = Image::<T>::new(ys.len(), xs.len());
    out.px.par_chunks_mut(xs.len().max(1)).zip(ys.par_iter()).for_each(|(row, &y)| {
        let (y0, y1, dy) = axis(y, img.h);
        let (r0, r1) = (img.row(y0), img.row(y1));
        for (o, &(x0, x1, dx)) in row.iter_mut().zip(&xt) {
            let top = r0[x0].scale(1.0 - dx).add(r0[x1].scale(dx));
            let bot = r1[x0].scale(1.0 - dx).add(r1[x1].scale(dx));
            *o = top.scale(1.0 - dy).add(bot.scale(dy));
        }
    });
    out
}

/// Resize by `ratio` (≤ 1 gives an anti-aliased downscale).
pub fn resize<T: Px>(a: &Image<T>, ratio: f64) -> Image<T> {
    if ratio == 1.0 || a.is_empty() {
        return a.clone();
    }
    let mut ratio = ratio;
    let mut src = std::borrow::Cow::Borrowed(a);
    // Blocks no larger than the short side (a thin strip must not average to nothing).
    let k = if ratio < 1.0 { ((1.0 / ratio).floor() as usize).min(a.w.min(a.h)) } else { 1 };
    if k >= 2 {
        src = std::borrow::Cow::Owned(block_average(a, k));
        ratio *= k as f64;
    }
    if ratio < 1.0 {
        src = std::borrow::Cow::Owned(blur(&src, 0.5 * (1.0 / ratio - 1.0)));
    }
    let (h, w) = (src.h, src.w);
    let hh = ((h as f64 * ratio).round() as usize).max(1);
    let ww = ((w as f64 * ratio).round() as usize).max(1);
    let s: &Image<T> = &src;
    Image::from_fn(hh, ww, |i, j| bilinear(s, (i as f64 + 0.5) / ratio + 0.5, (j as f64 + 0.5) / ratio + 0.5))
}

/// Resize to exactly `hh × ww` (anti-aliased when shrinking; the two
/// directions may scale a little differently).
pub fn resize_exact<T: Px>(a: &Image<T>, hh: usize, ww: usize) -> Image<T> {
    if (a.h, a.w) == (hh, ww) || a.is_empty() {
        return a.clone();
    }
    crop_resize(a, 0.0, 0.0, a.w as f64, a.h as f64, hh, ww)
}

/// The window `cw × ch` at (x0, y0) of `a` (pixels, fractions allowed: no
/// rounding, so a window moved by a fraction of a pixel moves smoothly), resized
/// to exactly `hh × ww` (anti-aliased when shrinking).
pub fn crop_resize<T: Px>(a: &Image<T>, x0: f64, y0: f64, cw: f64, ch: f64, hh: usize, ww: usize) -> Image<T> {
    let r = (ww as f64 / cw).min(hh as f64 / ch);
    let mut src = std::borrow::Cow::Borrowed(a);
    let k = if r < 1.0 { ((1.0 / r).floor() as usize).min(a.w.min(a.h)) } else { 1 };
    if k >= 2 {
        src = std::borrow::Cow::Owned(block_average(a, k));
    }
    let rr = r * k as f64;
    if rr < 1.0 {
        src = std::borrow::Cow::Owned(blur(&src, 0.5 * (1.0 / rr - 1.0)));
    }
    let s: &Image<T> = &src;
    let kf = k as f64;
    let (ky, kx) = (ch / hh as f64 / kf, cw / ww as f64 / kf);
    let (ox, oy) = (x0 / kf, y0 / kf);
    Image::from_fn(hh, ww, |i, j| bilinear(s, oy + (i as f64 + 0.5) * ky + 0.5, ox + (j as f64 + 0.5) * kx + 0.5))
}

/// Pixel centre in a ratio-`s` resized image → pixel centre in the original.
#[inline]
pub fn to_full(v: f64, s: f64) -> f64 {
    (v - 0.5) / s + 0.5
}

// --------------------------------------------------------------------------
// Statistics
// --------------------------------------------------------------------------

/// Median of a slice (reordered in place); NaN for an empty slice.
pub fn median(v: &mut [f32]) -> f32 {
    let n = v.len();
    if n == 0 {
        return f32::NAN;
    }
    // Selection, not a full sort (the median of every pixel's frames when stacking).
    let (lo, m, _) = v.select_nth_unstable_by(n / 2, |a, b| a.total_cmp(b));
    let m = *m;
    if n % 2 == 1 {
        m
    } else {
        // The largest of the lower half.
        0.5 * (lo.iter().copied().fold(f32::NEG_INFINITY, |a, b| if b.total_cmp(&a).is_gt() { b } else { a }) + m)
    }
}

/// A 16-bit float (IEEE half, as stored by `half::f16`) as f32, exactly: one
/// load from a table of all 65 536 values (256 KB, built at compile time).
/// `half` checks the processor for F16C on every value; bit arithmetic is
/// cheaper but a load is cheaper still. Stacking spends most of its time here.
#[inline(always)]
pub fn h2f(h: u16) -> f32 {
    HALF_TABLE[h as usize]
}

static HALF_TABLE: [f32; 65536] = {
    let mut t = [0f32; 65536];
    let mut i = 0;
    while i < 65536 {
        t[i] = half_bits(i as u16);
        i += 1;
    }
    t
};

/// An f32 as the bits of a 16-bit float, rounded to nearest even, exactly as
/// `half::f16::from_f32` gives it (without its per-value processor check).
/// After F. Giesen's float_to_half_fast3_rtne.
#[inline(always)]
pub fn f2h(v: f32) -> u16 {
    let u = v.to_bits();
    let sign = u & 0x8000_0000;
    let a = u ^ sign;
    let o = if a >= (127 + 16) << 23 {
        // Inf or NaN (NaN keeps its top mantissa bits, as `half` does)
        if a > 255 << 23 { 0x7e00 | ((a >> 13) & 0x3ff) } else { 0x7c00 }
    } else if a < 113 << 23 {
        // subnormal or zero: the float addition rounds the mantissa
        const MAGIC: u32 = ((127 - 15) + (23 - 10) + 1) << 23;
        (f32::from_bits(a) + f32::from_bits(MAGIC)).to_bits() - MAGIC
    } else {
        let odd = (a >> 13) & 1;
        (a.wrapping_add(((15u32.wrapping_sub(127)) << 23).wrapping_add(0xfff)) + odd) >> 13
    };
    (o | (sign >> 16)) as u16
}

/// The conversion behind `HALF_TABLE` (after F. Giesen's half_to_float_fast).
const fn half_bits(h: u16) -> f32 {
    const SHIFTED_EXP: u32 = 0x7c00 << 13;
    let h = h as u32;
    let mut o = (h & 0x7fff) << 13;
    let exp = SHIFTED_EXP & o;
    o += (127 - 15) << 23;
    let v = if exp == SHIFTED_EXP {
        o + ((128 - 16) << 23) // Inf / NaN
    } else if exp == 0 {
        (f32::from_bits(o + (1 << 23)) - f32::from_bits(113 << 23)).to_bits() // zero / subnormal
    } else {
        o
    };
    f32::from_bits(v | ((h & 0x8000) << 16))
}

/// Median of an iterator of values.
pub fn median_of(it: impl IntoIterator<Item = f32>) -> f32 {
    let mut v: Vec<f32> = it.into_iter().collect();
    median(&mut v)
}

/// Median of f64 values.
pub fn median_f64(it: impl IntoIterator<Item = f64>) -> f64 {
    let mut v: Vec<f64> = it.into_iter().collect();
    let n = v.len();
    if n == 0 {
        return f64::NAN;
    }
    v.sort_unstable_by(|a, b| a.total_cmp(b));
    if n % 2 == 1 {
        v[n / 2]
    } else {
        0.5 * (v[n / 2 - 1] + v[n / 2])
    }
}

/// Quantile `p` (0…1) of a sorted slice, with linear interpolation.
pub fn quantile_sorted(v: &[f32], p: f64) -> f32 {
    let n = v.len();
    if n == 0 {
        return f32::NAN;
    }
    let pos = p.clamp(0.0, 1.0) * (n - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = (lo + 1).min(n - 1);
    let f = (pos - lo as f64) as f32;
    v[lo] * (1.0 - f) + v[hi] * f
}

/// Quantiles of an unsorted slice (sorted in place).
pub fn quantiles(v: &mut [f32], ps: &[f64]) -> Vec<f32> {
    v.sort_unstable_by(|a, b| a.total_cmp(b));
    ps.iter().map(|&p| quantile_sorted(v, p)).collect()
}

pub fn quantile(v: &mut [f32], p: f64) -> f32 {
    quantiles(v, &[p])[0]
}

/// (median, 1.4826 × median absolute deviation) of a slice.
pub fn median_mad(v: &[f32]) -> (f32, f32) {
    let mut s = v.to_vec();
    let med = median(&mut s);
    if s.is_empty() {
        return (f32::NAN, f32::NAN);
    }
    let mut d: Vec<f32> = s.iter().map(|x| (x - med).abs()).collect();
    (med, 1.4826 * median(&mut d))
}

pub fn mean(v: &[f32]) -> f32 {
    if v.is_empty() {
        f32::NAN
    } else {
        v.iter().sum::<f32>() / v.len() as f32
    }
}

pub fn mean_f64(v: &[f64]) -> f64 {
    if v.is_empty() {
        f64::NAN
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

/// Is (x, y) inside the polygon `pts`?
pub fn inside_polygon(pts: &[(f64, f64)], x: f64, y: f64) -> bool {
    let p: Vec<(f64, f64)> = pts.iter().copied().filter(|p| p.0.is_finite() && p.1.is_finite()).collect();
    let n = p.len();
    let mut c = false;
    for k in 0..n {
        let (x1, y1) = p[k];
        let (x2, y2) = p[(k + 1) % n];
        if (y1 > y) != (y2 > y) && x < x1 + (y - y1) * (x2 - x1) / (y2 - y1) {
            c = !c;
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_keeps_constant() {
        let a = Gray::filled(10, 12, 3.0);
        let b = blur(&a, 1.5);
        assert!(b.px.iter().all(|v| (v - 3.0).abs() < 1e-5));
    }

    #[test]
    fn resize_halves() {
        let a = Gray::from_fn(40, 60, |i, j| (i + j) as f32);
        let b = resize(&a, 0.5);
        assert_eq!((b.h, b.w), (20, 30));
        assert!((b.at(10, 10) - a.at(20, 20)).abs() < 2.0);
    }

    #[test]
    fn median_quantile() {
        let mut v = vec![3.0, 1.0, 2.0, 4.0];
        assert_eq!(median(&mut v), 2.5);
        assert_eq!(median(&mut [5.0, 1.0, 3.0]), 3.0);
        assert_eq!(median(&mut [7.0, 7.0, 1.0, 9.0, 1.0, 2.0]), 4.5);
        v.sort_by(f32::total_cmp);
        assert_eq!(quantile_sorted(&v, 0.0), 1.0);
        assert_eq!(quantile_sorted(&v, 1.0), 4.0);
    }

    /// The blur gives exactly the plain clamped convolution, also for images
    /// narrower or lower than its kernel.
    #[test]
    fn blur_matches_plain_convolution() {
        for (h, w, sigma) in [(9, 40, 1.0), (5, 3, 1.0), (1, 7, 2.0), (30, 2, 0.7), (17, 17, 2.5)] {
            let a = Gray::from_vec(h, w, (0..h * w).map(|i| ((i * 7919) % 113) as f32 / 113.0).collect());
            let k = gauss_kernel(sigma);
            let r = (k.len() / 2) as i64;
            let at = |img: &Gray, y: i64, x: i64| img.at(y.clamp(0, h as i64 - 1) as usize, x.clamp(0, w as i64 - 1) as usize);
            let v = Gray::from_fn(h, w, |y, x| (-r..=r).fold(0.0, |s, t| s + at(&a, y as i64 + t, x as i64) * k[(t + r) as usize]));
            let e = Gray::from_fn(h, w, |y, x| (-r..=r).fold(0.0, |s, t| s + at(&v, y as i64, x as i64 + t) * k[(t + r) as usize]));
            assert_eq!(blur(&a, sigma).px, e.px, "{h}×{w}, σ {sigma}");
        }
    }

    /// The pyramid step gives exactly every second pixel of the full blur.
    #[test]
    fn blur_half_is_subsampled_blur() {
        for (h, w) in [(9, 40), (5, 3), (1, 7), (30, 2), (17, 17), (1, 1)] {
            let a = Gray::from_vec(h, w, (0..h * w).map(|i| ((i * 7919) % 113) as f32 / 113.0).collect());
            let b = blur(&a, 1.0);
            let e = Gray::from_fn(h.div_ceil(2), w.div_ceil(2), |i, j| b.at(2 * i, 2 * j));
            assert_eq!(blur_half(&a, 1.0).px, e.px, "{h}×{w}");
        }
    }

    /// The grid version gives exactly what `bilinear` gives per pixel, also
    /// outside the image and for 1-pixel-wide images.
    #[test]
    fn bilinear_grid_matches_bilinear() {
        for (h, w) in [(9, 40), (1, 7), (6, 1), (17, 17)] {
            let a = Gray::from_vec(h, w, (0..h * w).map(|i| ((i * 7919) % 113) as f32 / 113.0).collect());
            let ys: Vec<f64> = (0..2 * h + 3).map(|i| i as f64 / 2.0 - 0.3).collect();
            let xs: Vec<f64> = (0..2 * w + 3).map(|j| j as f64 / 2.0 + 0.1).collect();
            let e = Gray::from_fn(ys.len(), xs.len(), |i, j| bilinear(&a, ys[i], xs[j]));
            assert_eq!(bilinear_grid(&a, &ys, &xs).px, e.px, "{h}×{w}");
        }
    }

    /// The fast half → float conversion gives exactly what `half` gives, for all 65 536 values.
    #[test]
    fn half_to_float_exact() {
        for b in 0..=u16::MAX {
            let (a, e) = (h2f(b), half::f16::from_bits(b).to_f32());
            assert!(a.to_bits() == e.to_bits() || (a.is_nan() && e.is_nan()), "{b:#06x}: {a} vs {e}");
        }
    }

    /// The fast float → half conversion rounds exactly as `half` does: every
    /// 61st bit pattern and the neighbours of every half value's halfway points.
    #[test]
    fn float_to_half_exact() {
        let check = |u: u32| {
            let v = f32::from_bits(u);
            let (a, e) = (f2h(v), half::f16::from_f32(v).to_bits());
            let nan = |b: u16| b & 0x7c00 == 0x7c00 && b & 0x3ff != 0;
            assert!(a == e || (nan(a) && nan(e)), "{u:#010x} ({v}): {a:#06x} vs {e:#06x}");
        };
        for u in (0..=u32::MAX).step_by(61) {
            check(u);
        }
        for b in 0..=u16::MAX {
            let m = f32::from_bits(h2f(b).to_bits().wrapping_add(1 << 12)).to_bits(); // halfway to the next half
            for d in [-1i64, 0, 1] {
                check((m as i64 + d) as u32);
            }
        }
    }
}

/// A boolean image (masks).
#[derive(Clone, Debug, PartialEq)]
pub struct Bits {
    pub w: usize,
    pub h: usize,
    pub v: Vec<bool>,
}

impl Bits {
    /// Run lengths (alternately false / true), column by column: how project
    /// files keep masks (the order the Julia version used).
    pub fn to_runs(&self) -> Vec<i64> {
        let (mut out, mut cur, mut n) = (Vec::new(), false, 0i64);
        for c in 0..self.w {
            for r in 0..self.h {
                let b = self.at(r, c);
                if b == cur {
                    n += 1;
                } else {
                    out.push(n);
                    cur = b;
                    n = 1;
                }
            }
        }
        out.push(n);
        out
    }

    /// The mask back from [`Bits::to_runs`]. A size no mask has (from a
    /// damaged project file) gives an empty mask.
    pub fn from_runs(r: &[i64], rows: usize, cols: usize) -> Bits {
        if rows.checked_mul(cols).is_none_or(|n| n > 1 << 26) {
            return Bits::new(0, 0);
        }
        let mut m = Bits::new(rows, cols);
        let mut p = 0usize;
        for (k, &n) in r.iter().enumerate() {
            let end = p.saturating_add(n.max(0) as usize).min(rows * cols);
            if k % 2 == 1 {
                for q in p..end {
                    m.set(q % rows, q / rows, true);
                }
            }
            p = end;
        }
        m
    }

    pub fn new(h: usize, w: usize) -> Self {
        Self { w, h, v: vec![false; w * h] }
    }
    pub fn from_fn(h: usize, w: usize, f: impl Fn(usize, usize) -> bool) -> Self {
        let mut v = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                v.push(f(y, x));
            }
        }
        Self { w, h, v }
    }
    #[inline]
    pub fn at(&self, y: usize, x: usize) -> bool {
        self.v[y * self.w + x]
    }
    #[inline]
    pub fn set(&mut self, y: usize, x: usize, b: bool) {
        self.v[y * self.w + x] = b;
    }
    pub fn count(&self) -> usize {
        self.v.iter().filter(|b| **b).count()
    }
    pub fn any(&self) -> bool {
        self.v.iter().any(|b| *b)
    }
    pub fn is_empty(&self) -> bool {
        self.v.is_empty()
    }
    pub fn len(&self) -> usize {
        self.v.len()
    }
    pub fn to_gray(&self) -> Gray {
        Gray::from_vec(self.h, self.w, self.v.iter().map(|&b| if b { 1.0 } else { 0.0 }).collect())
    }
}

// --------------------------------------------------------------------------
// Half-precision images (for keeping many large photos in memory)
// --------------------------------------------------------------------------

/// An RGB image in half-precision floats: 6 bytes per pixel instead of 12.
/// About three significant digits (relative steps of 1/2048), plenty for photos
/// that are only sampled again (stitching at full size).
pub struct HalfImg {
    pub w: usize,
    pub h: usize,
    px: Vec<[half::f16; 3]>,
}

impl HalfImg {
    pub fn from_img(a: &Img) -> Self {
        Self { w: a.w, h: a.h, px: a.px.par_iter().map(|c| c.map(|v| half::f16::from_bits(f2h(v)))).collect() }
    }
    #[inline]
    fn at(&self, y: usize, x: usize) -> Rgb {
        self.px[y * self.w + x].map(|v| h2f(v.to_bits()))
    }
    /// Half the size, each pixel the mean of (up to) 2 × 2.
    fn half_down(&self) -> HalfImg {
        let (h1, w1) = (self.h.div_ceil(2), self.w.div_ceil(2));
        let px = (0..h1 * w1)
            .into_par_iter()
            .map(|k| {
                let (r, c) = (k / w1, k % w1);
                let mut acc = [0f32; 3];
                let mut cnt = 0f32;
                for y in 2 * r..(2 * r + 2).min(self.h) {
                    for x in 2 * c..(2 * c + 2).min(self.w) {
                        let v = self.at(y, x);
                        acc = [acc[0] + v[0], acc[1] + v[1], acc[2] + v[2]];
                        cnt += 1.0;
                    }
                }
                acc.map(|a| half::f16::from_bits(f2h(a / cnt)))
            })
            .collect();
        HalfImg { w: w1, h: h1, px }
    }
}

/// An image that can be sampled between pixels, in full or half precision.
pub trait Sample: Sync {
    /// Bilinear interpolation at 1-based (y, x), as `bilinear`.
    fn sample_at(&self, y: f64, x: f64) -> Rgb;
    /// (height, width) in pixels.
    fn dims(&self) -> (usize, usize);
    /// As `sample_at`, for an output pixel that covers 2^`lod` × 2^`lod` of
    /// these pixels: images with averaged smaller copies ([`Mip`]) average
    /// that many pixels instead of picking a point; others ignore `lod`.
    #[inline]
    fn sample_lod(&self, y: f64, x: f64, _lod: f32) -> Rgb {
        self.sample_at(y, x)
    }
    /// How many averaged smaller copies `sample_lod` can use (0: none).
    fn mip_levels(&self) -> usize {
        0
    }
}

impl Sample for Img {
    #[inline]
    fn sample_at(&self, y: f64, x: f64) -> Rgb {
        bilinear(self, y, x)
    }
    fn dims(&self) -> (usize, usize) {
        (self.h, self.w)
    }
}

/// An image with copies averaged down to 1/2, 1/4, … of its size (a mipmap),
/// so that it can be shrunk properly: an output pixel covering many pixels
/// gets their average (lower noise, no aliasing) instead of one point.
pub struct Mip<'a, S: Sample> {
    base: &'a S,
    /// levels[k - 1] = level k: each pixel the mean of 2^k × 2^k base pixels
    levels: Vec<HalfImg>,
}

impl<'a, S: Sample> Mip<'a, S> {
    /// `base` with `n` averaged levels (fewer if it gets down to one pixel).
    pub fn new(base: &'a S, n: usize) -> Self {
        let mut levels: Vec<HalfImg> = Vec::new();
        let (h, w) = base.dims();
        if n > 0 && h > 1 && w > 1 {
            // Level 1 straight from the base (pixel centres read exactly).
            let (h1, w1) = (h.div_ceil(2), w.div_ceil(2));
            let px: Vec<[half::f16; 3]> = (0..h1 * w1)
                .into_par_iter()
                .map(|k| {
                    let (r, c) = (k / w1, k % w1);
                    let mut acc = [0f32; 3];
                    let mut cnt = 0f32;
                    for y in 2 * r..(2 * r + 2).min(h) {
                        for x in 2 * c..(2 * c + 2).min(w) {
                            let v = base.sample_at((y + 1) as f64, (x + 1) as f64);
                            acc = [acc[0] + v[0], acc[1] + v[1], acc[2] + v[2]];
                            cnt += 1.0;
                        }
                    }
                    acc.map(|a| half::f16::from_bits(f2h(a / cnt)))
                })
                .collect();
            levels.push(HalfImg { w: w1, h: h1, px });
            while levels.len() < n {
                let last = levels.last().unwrap();
                if last.w < 2 || last.h < 2 {
                    break;
                }
                let next = last.half_down();
                levels.push(next);
            }
        }
        Self { base, levels }
    }
}

impl<S: Sample> Sample for Mip<'_, S> {
    #[inline]
    fn sample_at(&self, y: f64, x: f64) -> Rgb {
        self.base.sample_at(y, x)
    }
    fn dims(&self) -> (usize, usize) {
        self.base.dims()
    }
    fn mip_levels(&self) -> usize {
        self.levels.len()
    }
    /// Trilinear: bilinear in the two levels around `lod`, mixed.
    #[inline]
    fn sample_lod(&self, y: f64, x: f64, lod: f32) -> Rgb {
        if !(lod > 0.0) || self.levels.is_empty() {
            return self.base.sample_at(y, x);
        }
        let top = self.levels.len() as f32;
        let lod = lod.min(top);
        let l = lod.floor() as usize;
        let t = lod - l as f32;
        // 1-based base position → 1-based position in level k (pixel i of level
        // k covers base pixels i·2^k … (i+1)·2^k − 1).
        let at = |k: usize| -> Rgb {
            if k == 0 {
                return self.base.sample_at(y, x);
            }
            let f = (1u64 << k) as f64;
            self.levels[k - 1].sample_at((y - 0.5) / f + 0.5, (x - 0.5) / f + 0.5)
        };
        let a = at(l);
        if t <= 1e-3 || l >= self.levels.len() {
            return a;
        }
        let b = at(l + 1);
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
    }
}

impl Sample for HalfImg {
    #[inline]
    fn sample_at(&self, y: f64, x: f64) -> Rgb {
        let (h, w) = (self.h as i64, self.w as i64);
        let y0 = (y.floor() as i64).clamp(1, (h - 1).max(1));
        let x0 = (x.floor() as i64).clamp(1, (w - 1).max(1));
        let (y1, x1) = ((y0 + 1).min(h), (x0 + 1).min(w));
        let dy = ((y - y0 as f64) as f32).clamp(0.0, 1.0);
        let dx = ((x - x0 as f64) as f32).clamp(0.0, 1.0);
        let p = |yy: i64, xx: i64| self.at((yy - 1) as usize, (xx - 1) as usize);
        let top = p(y0, x0).scale(1.0 - dx).add(p(y0, x1).scale(dx));
        let bot = p(y1, x0).scale(1.0 - dx).add(p(y1, x1).scale(dx));
        top.scale(1.0 - dy).add(bot.scale(dy))
    }
    fn dims(&self) -> (usize, usize) {
        (self.h, self.w)
    }
}

/// A photo to stitch: as loaded (shared with the window), or re-read at full
/// size and kept in half precision.
pub enum Source {
    Full(std::sync::Arc<Img>),
    Half(HalfImg),
}

impl Sample for Source {
    #[inline]
    fn sample_at(&self, y: f64, x: f64) -> Rgb {
        match self {
            Source::Full(a) => bilinear(a, y, x),
            Source::Half(a) => a.sample_at(y, x),
        }
    }
    fn dims(&self) -> (usize, usize) {
        match self {
            Source::Full(a) => (a.h, a.w),
            Source::Half(a) => (a.h, a.w),
        }
    }
}
