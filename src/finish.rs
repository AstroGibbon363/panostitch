//! Finishing a stacked or stitched image. Every step is optional and they
//! always run in this order:
//!
//! 1. `prepare`: turn and crop; background extraction and colour calibration (linear data)
//! 2. `balance`: white balance and neutral background, on linear light (finished
//!    images are taken out of their sRGB curve for it and put back)
//! 3. `stretch`: linear data → viewable (MTF, arcsinh, GHS and their inverses)
//! 4. `finish_tone`: light sliders, curves, saturation, then detail (noise, stars, sharpening)
//!
//! and the export size.
//!
//! Radii are given in pixels of the full image. The window works on a small
//! copy, and `process` takes its scale so the copy looks like the full result.
//! Steps that measure the image (automatic stretch, neutral background) return
//! what they measured in `Measured`; saving the full image reuses those values
//! so the saved file matches the preview.

use crate::image::{blur, luminance, quantiles, resize, resize_exact, Bits, Gray, Image, Img, Rgb};
use crate::stacker::{calibrate_color, linear_to_srgb, srgb_to_linear};
use crate::stitcher::mtf;
use serde::{Deserialize, Serialize};

// --------------------------------------------------------------------------
// Settings
// --------------------------------------------------------------------------

/// How linear data becomes a viewable image.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StretchMode {
    /// The image is already finished (JPEG, TIFF from a camera or a stitched panorama).
    Off,
    /// The sRGB gamma curve only, as a camera would.
    Srgb,
    /// Midtones transfer function, black point and midtones measured (as PixInsight's STF / Siril's autostretch).
    MtfAuto,
    /// Midtones transfer function with black, mid and white point by hand.
    MtfManual,
    /// Inverse hyperbolic sine.
    Asinh,
    /// Generalized hyperbolic stretch (GHS).
    Ghs,
}

impl StretchMode {
    pub const ALL: [StretchMode; 6] = [StretchMode::Off, StretchMode::Srgb, StretchMode::MtfAuto, StretchMode::MtfManual, StretchMode::Asinh, StretchMode::Ghs];
    pub fn name(self) -> &'static str {
        match self {
            StretchMode::Off => "Off (already finished)",
            StretchMode::Srgb => "sRGB curve",
            StretchMode::MtfAuto => "MTF, automatic",
            StretchMode::MtfManual => "MTF, manual",
            StretchMode::Asinh => "Arcsinh",
            StretchMode::Ghs => "Generalized hyperbolic (GHS)",
        }
    }
    /// Has an inverse variant.
    pub fn invertible(self) -> bool {
        matches!(self, StretchMode::Asinh | StretchMode::Ghs)
    }
}

/// How the preview is shown (never changes the saved image), as Siril's display modes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Display {
    /// As it will be saved.
    #[default]
    Linear,
    Log,
    Sqrt,
    Squared,
    Asinh,
    AutoStretch,
    HistEq,
}

impl Display {
    pub const ALL: [Display; 7] = [Display::Linear, Display::Log, Display::Sqrt, Display::Squared, Display::Asinh, Display::AutoStretch, Display::HistEq];
    pub fn name(self) -> &'static str {
        match self {
            Display::Linear => "Linear (as saved)",
            Display::Log => "Logarithm",
            Display::Sqrt => "Square root",
            Display::Squared => "Squared",
            Display::Asinh => "Asinh",
            Display::AutoStretch => "AutoStretch",
            Display::HistEq => "Histogram equalisation",
        }
    }
}

/// A curve as points (x, y) in 0…1, sorted by x, from x = 0 to x = 1.
pub type Curve = Vec<[f64; 2]>;

pub fn identity_curve() -> Curve {
    vec![[0.0, 0.0], [1.0, 1.0]]
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FinishParams {
    // Geometry
    /// Quarter turns clockwise (0…3).
    pub quarter: u8,
    pub flip_h: bool,
    /// Fine rotation in degrees (positive = clockwise), e.g. to level a horizon.
    pub angle: f64,
    /// After a fine rotation, cut away the empty corners.
    pub auto_crop: bool,
    /// Crop: fraction of the width / height taken off each side (left, top, right, bottom).
    pub crop: [f64; 4],
    /// Fisheye mode: the image circle of a circular fisheye (centre x, y and radius,
    /// fractions of the source image's width). Outside it no mask or look applies,
    /// background extraction and the automatic stretch measure only inside.
    pub fisheye: Option<[f64; 3]>,
    /// Fisheye mode: make everything outside the circle black.
    pub fisheye_black: bool,

    // Linear data
    pub bg_extraction: bool,
    /// Background extraction with RBF (a flexible surface, for all-sky images) instead of the polynomial.
    pub bg_rbf: bool,
    /// How much of the background model is taken out (0…1).
    pub bg_strength: f64,
    pub color_calibration: bool,
    pub stretch: StretchMode,
    /// Use the inverse curve (Arcsinh, GHS): compresses instead of stretching.
    pub inverse: bool,
    /// Stretch the brightness and keep each pixel's colour (otherwise each colour on its own).
    pub keep_colour: bool,
    /// MTF auto: background brightness after stretching.
    pub target: f64,
    /// MTF auto: each colour measured on its own (removes a colour cast).
    pub unlinked: bool,
    /// Black point (MTF manual, Arcsinh, GHS), mid and white (MTF manual).
    pub black: f64,
    pub mid: f64,
    pub white: f64,
    /// Arcsinh: stretch factor (1 = almost none … 10000 = very strong; deep stacks need thousands).
    pub asinh: f64,
    /// GHS: stretch factor ln(D + 1), local intensity b, symmetry point, shadow and highlight protection.
    pub ghs_d: f64,
    pub ghs_b: f64,
    pub ghs_sp: f64,
    pub ghs_lp: f64,
    pub ghs_hp: f64,

    // White balance (on the viewable image)
    /// Colour multipliers, e.g. from a sampled grey area.
    pub wb: [f64; 3],
    /// Make the darker half (sky background) neutral grey.
    pub neutral_bg: bool,
    pub temperature: f64, // -1 cool … 1 warm
    pub tint: f64,        // -1 green … 1 magenta

    // Tone (on 0…1 viewable values)
    pub exposure: f64,   // EV
    pub contrast: f64,   // -1…1
    pub highlights: f64, // -1…1
    pub midtones: f64,   // -1…1
    pub shadows: f64,    // -1…1
    pub whites: f64,     // -1…1
    pub blacks: f64,     // -1…1
    /// Local contrast of fine structure (−1 smooths … 1 brings out).
    pub texture: f64,
    /// Local contrast of larger structure, in the midtones (−1 … 1).
    pub clarity: f64,
    /// Takes out (positive) or adds (negative) haze and light pollution (−1 … 1).
    pub dehaze: f64,
    /// Curves: all colours, then red, green, blue.
    pub curves: [Curve; 4],

    // Colour
    pub saturation: f64, // 0…2
    pub vibrance: f64,   // -1…1
    /// Colour mixer: hue, saturation and brightness of eight colours (see `mixer`).
    pub mixer: crate::mixer::Mixer,

    // Detail
    pub noise: f64,       // 0…1, brightness noise
    pub color_noise: f64, // 0…1
    pub star_reduce: f64, // 0…1
    pub sharpen: f64,     // 0…2
    pub sharpen_radius: f64,

    // Export
    /// Longest side of the saved image in pixels (0 = as it is).
    pub long_edge: usize,
    pub jpeg_quality: u8,
}

impl Default for FinishParams {
    fn default() -> Self {
        Self {
            quarter: 0,
            flip_h: false,
            angle: 0.0,
            auto_crop: true,
            crop: [0.0; 4],
            fisheye: None,
            fisheye_black: false,
            bg_extraction: false,
            bg_rbf: false,
            bg_strength: 1.0,
            color_calibration: false,
            stretch: StretchMode::Off,
            inverse: false,
            keep_colour: true,
            target: 0.2,
            unlinked: false,
            black: 0.0,
            mid: 0.5,
            white: 1.0,
            asinh: 50.0,
            ghs_d: 3.0,
            ghs_b: 0.0,
            ghs_sp: 0.0,
            ghs_lp: 0.0,
            ghs_hp: 1.0,
            wb: [1.0; 3],
            neutral_bg: false,
            temperature: 0.0,
            tint: 0.0,
            exposure: 0.0,
            contrast: 0.0,
            highlights: 0.0,
            midtones: 0.0,
            shadows: 0.0,
            whites: 0.0,
            blacks: 0.0,
            texture: 0.0,
            clarity: 0.0,
            dehaze: 0.0,
            curves: [identity_curve(), identity_curve(), identity_curve(), identity_curve()],
            saturation: 1.0,
            vibrance: 0.0,
            mixer: Default::default(),
            noise: 0.0,
            color_noise: 0.0,
            star_reduce: 0.0,
            sharpen: 0.0,
            sharpen_radius: 1.5,
            long_edge: 0,
            jpeg_quality: 92,
        }
    }
}

impl FinishParams {
    /// Starting settings for an image: linear astro data gets the automatic stretch.
    pub fn for_input(linear: bool) -> Self {
        // Each colour measured on its own: camera stacks usually have a strong (green) cast.
        // The automatic stretch measures each colour on its own, so a camera stack's colour
        // cast does not hide the picture. The data itself is not changed: background
        // extraction and colour calibration are separate, deliberate steps.
        Self { stretch: if linear { StretchMode::MtfAuto } else { StretchMode::Off }, unlinked: linear, ..Self::default() }
    }
    fn wb_used(&self) -> bool {
        self.neutral_bg || self.wb != [1.0; 3] || self.temperature != 0.0 || self.tint != 0.0
    }
    fn tone_used(&self) -> bool {
        self.exposure != 0.0 || self.contrast != 0.0 || self.highlights != 0.0 || self.midtones != 0.0 || self.shadows != 0.0 || self.whites != 0.0 || self.blacks != 0.0
    }
    fn curves_used(&self) -> bool {
        self.curves.iter().any(|c| *c != identity_curve())
    }
    fn colour_used(&self) -> bool {
        self.saturation != 1.0 || self.vibrance != 0.0 || crate::mixer::used(&self.mixer)
    }
}

/// Values measured on the preview, reused for the full image.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Measured {
    /// Black point and midtones per colour (MTF auto).
    pub stretch: Option<[(f64, f64); 3]>,
    /// Background colour to subtract (neutral background).
    pub bg: Option<Rgb>,
}

// --------------------------------------------------------------------------
// Lookup tables
// --------------------------------------------------------------------------

const LUT_N: usize = 4096;

/// A function on 0…1 sampled at `LUT_N` points, applied with interpolation.
pub struct Lut(Vec<f32>);

impl Lut {
    pub fn new(f: impl Fn(f64) -> f64) -> Self {
        Lut((0..LUT_N).map(|i| f(i as f64 / (LUT_N - 1) as f64) as f32).collect())
    }
    #[inline]
    pub fn at(&self, v: f32) -> f32 {
        let t = v.clamp(0.0, 1.0) * (LUT_N - 1) as f32;
        let i = (t as usize).min(LUT_N - 2);
        let f = t - i as f32;
        self.0[i] + (self.0[i + 1] - self.0[i]) * f
    }
    /// The inverse of a rising curve from 0 to 1.
    pub fn inverse(&self) -> Self {
        let y = &self.0;
        let mut out = Vec::with_capacity(LUT_N);
        let mut j = 0;
        for i in 0..LUT_N {
            let t = i as f32 / (LUT_N - 1) as f32;
            while j + 1 < LUT_N - 1 && y[j + 1] < t {
                j += 1;
            }
            let (a, b) = (y[j], y[j + 1]);
            let f = if b > a { ((t - a) / (b - a)).clamp(0.0, 1.0) } else { 0.0 };
            out.push((j as f32 + f) / (LUT_N - 1) as f32);
        }
        Lut(out)
    }
}

/// Monotone cubic interpolation (Fritsch–Carlson) through the curve points: no overshoot.
pub fn curve_fn(pts: &[[f64; 2]]) -> impl Fn(f64) -> f64 + '_ {
    let n = pts.len();
    let d: Vec<f64> = (0..n.saturating_sub(1)).map(|i| (pts[i + 1][1] - pts[i][1]) / (pts[i + 1][0] - pts[i][0]).max(1e-9)).collect();
    let mut m = vec![0.0; n];
    if n >= 2 {
        m[0] = d[0];
        m[n - 1] = d[n - 2];
        for i in 1..n - 1 {
            m[i] = if d[i - 1] * d[i] <= 0.0 { 0.0 } else { (d[i - 1] + d[i]) / 2.0 };
        }
        for i in 0..n - 1 {
            if d[i] == 0.0 {
                m[i] = 0.0;
                m[i + 1] = 0.0;
            } else {
                let (a, b) = (m[i] / d[i], m[i + 1] / d[i]);
                let s = a * a + b * b;
                if s > 9.0 {
                    let t = 3.0 / s.sqrt();
                    m[i] = t * a * d[i];
                    m[i + 1] = t * b * d[i];
                }
            }
        }
    }
    move |x: f64| {
        if n < 2 {
            return x;
        }
        let x = x.clamp(pts[0][0], pts[n - 1][0]);
        let i = pts.windows(2).position(|w| x <= w[1][0]).unwrap_or(n - 2);
        let (x0, x1, y0, y1) = (pts[i][0], pts[i + 1][0], pts[i][1], pts[i + 1][1]);
        let h = (x1 - x0).max(1e-9);
        let t = (x - x0) / h;
        let (t2, t3) = (t * t, t * t * t);
        let v = (2.0 * t3 - 3.0 * t2 + 1.0) * y0 + (t3 - 2.0 * t2 + t) * h * m[i] + (-2.0 * t3 + 3.0 * t2) * y1 + (t3 - t2) * h * m[i + 1];
        v.clamp(0.0, 1.0)
    }
}

// --------------------------------------------------------------------------
// Geometry
// --------------------------------------------------------------------------

/// Largest centred rectangle with the image's proportions inside the image
/// turned by `deg`, as a fraction of the original size.
pub fn inscribed_scale(w: f64, h: f64, deg: f64) -> f64 {
    let t = deg.to_radians().abs();
    let (s, c) = (t.sin(), t.cos());
    (w / (w * c + h * s)).min(h / (w * s + h * c)).min(1.0)
}

/// Turn the image by `deg` about its centre (same canvas; outside = black).
pub fn rotate(img: &Img, deg: f64) -> Img {
    if deg.abs() < 1e-6 {
        return img.clone();
    }
    let (h, w) = (img.h, img.w);
    let (s, c) = deg.to_radians().sin_cos();
    let (cy, cx) = ((h as f64 - 1.0) / 2.0, (w as f64 - 1.0) / 2.0);
    Image::from_fn(h, w, |y, x| {
        let (dx, dy) = (x as f64 - cx, y as f64 - cy);
        // Inverse rotation: where this output pixel comes from.
        let sx = c * dx + s * dy + cx;
        let sy = -s * dx + c * dy + cy;
        if sx < -0.5 || sy < -0.5 || sx > w as f64 - 0.5 || sy > h as f64 - 0.5 {
            [0.0; 3]
        } else {
            crate::image::bilinear(img, sy.clamp(0.0, h as f64 - 1.0) + 1.0, sx.clamp(0.0, w as f64 - 1.0) + 1.0)
        }
    })
}

/// Quarter turns, mirror, fine rotation and crop.
pub fn geometry(img: &Img, p: &FinishParams) -> Img {
    let mut out = match p.quarter % 4 {
        1 => img.transpose().flip_cols(),
        2 => img.rotate180(),
        3 => img.transpose().flip_rows(),
        _ => img.clone(),
    };
    if p.flip_h {
        out = out.flip_cols();
    }
    if p.angle.abs() > 1e-6 {
        out = rotate(&out, p.angle);
    }
    let (x0, y0, x1, y1) = crop_box(out.w, out.h, p);
    if x0 == 0 && y0 == 0 && x1 == out.w && y1 == out.h {
        out
    } else {
        out.crop(y0, y1, x0, x1)
    }
}

/// The crop fractions (left, top, right, bottom), kept so that at least 2 % of
/// the width and height remain.
fn crop_sides(p: &FinishParams) -> [f64; 4] {
    let mut c = p.crop.map(|v| if v.is_finite() { v.clamp(0.0, 0.98) } else { 0.0 });
    c[2] = c[2].min(0.98 - c[0]);
    c[3] = c[3].min(0.98 - c[1]);
    c
}

/// The part kept by `geometry` (x0, y0, x1, y1 in pixels) of the turned image (w × h).
fn crop_box(w: usize, h: usize, p: &FinishParams) -> (usize, usize, usize, usize) {
    let mut box_ = [0.0, 0.0, 1.0, 1.0]; // x0, y0, x1, y1 as fractions
    if p.angle.abs() > 1e-6 && p.auto_crop {
        let k = inscribed_scale(w as f64, h as f64, p.angle);
        let m = (1.0 - k) / 2.0;
        box_ = [m, m, 1.0 - m, 1.0 - m];
    }
    let (bw, bh) = (box_[2] - box_[0], box_[3] - box_[1]);
    let c = crop_sides(p);
    let (wf, hf) = (w as f64, h as f64);
    // At least one pixel stays, also of a tiny image cropped hard.
    let x0 = (((box_[0] + c[0] * bw) * wf).round() as usize).min(w.saturating_sub(1));
    let y0 = (((box_[1] + c[1] * bh) * hf).round() as usize).min(h.saturating_sub(1));
    let x1 = (((box_[2] - c[2] * bw) * wf).round() as usize).clamp(x0 + 1, w.max(x0 + 1));
    let y1 = (((box_[3] - c[3] * bh) * hf).round() as usize).clamp(y0 + 1, h.max(y0 + 1));
    (x0, y0, x1, y1)
}

/// Size (w, h) of `geometry`'s output for a source of `w × h`, exactly.
pub fn geometry_size(w: usize, h: usize, p: &FinishParams) -> (usize, usize) {
    let (tw, th) = if p.quarter % 2 == 1 { (h, w) } else { (w, h) };
    let (x0, y0, x1, y1) = crop_box(tw, th, p);
    (x1 - x0, y1 - y0)
}

/// Where the point (x, y) of `geometry`'s output comes from in the source
/// image (w × h). Positions are continuous: pixel i covers i … i + 1.
pub fn source_point(w: usize, h: usize, p: &FinishParams, x: f64, y: f64) -> (f64, f64) {
    let (tw, th) = if p.quarter % 2 == 1 { (h, w) } else { (w, h) };
    let (x0, y0, _, _) = crop_box(tw, th, p);
    // Undo the crop, the fine rotation, the mirror, then the quarter turns.
    let (mut u, mut v) = (x + x0 as f64, y + y0 as f64);
    if p.angle.abs() > 1e-6 {
        let (s, c) = p.angle.to_radians().sin_cos();
        let (cx, cy) = (tw as f64 / 2.0, th as f64 / 2.0);
        let (dx, dy) = (u - cx, v - cy);
        (u, v) = (c * dx + s * dy + cx, -s * dx + c * dy + cy);
    }
    if p.flip_h {
        u = tw as f64 - u;
    }
    let (w, h) = (w as f64, h as f64);
    match p.quarter % 4 {
        1 => (v, h - u),
        2 => (w - u, h - v),
        3 => (w - v, u),
        _ => (u, v),
    }
}

// --------------------------------------------------------------------------
// Stretch
// --------------------------------------------------------------------------

/// Black point and midtones that put the background at `target` (as PixInsight's STF).
fn auto_bm(v: &[f32], target: f64) -> (f64, f64) {
    if v.is_empty() {
        return (0.0, 0.5);
    }
    let (med, mad) = crate::image::median_mad(v);
    let (med, mad) = (med as f64, mad as f64);
    let black = (med - 2.8 * mad).clamp(0.0, 0.99);
    let x = (med - black) / (1.0 - black);
    let mid = if x > 0.0 { (mtf(target as f32, x as f32) as f64).clamp(0.0001, 0.9999) } else { 0.5 };
    (black, mid)
}

/// Black point and midtones for each colour (all alike unless `unlinked`).
pub fn measure_stretch(img: &Img, target: f64, unlinked: bool) -> [(f64, f64); 3] {
    let step = img.step_for(200_000);
    if unlinked {
        [0, 1, 2].map(|c| auto_bm(&img.subsample(step).map(|p| p[c]).filter(|v| *v > 0.0).collect::<Vec<_>>(), target))
    } else {
        let v: Vec<f32> = img.subsample(step).map(luminance).filter(|v| *v > 0.0).collect();
        [auto_bm(&v, target); 3]
    }
}

/// Generalized hyperbolic stretch (Cranfield & Payne), normalised to 0…1.
/// `ln_d` = ln(D + 1), `b` local intensity, `sp` symmetry point, `lp` / `hp`
/// protect shadows / highlights (linear below `lp` and above `hp`).
pub fn ghs(ln_d: f64, b: f64, sp: f64, lp: f64, hp: f64) -> impl Fn(f64) -> f64 {
    let d = ln_d.exp() - 1.0;
    let sp = sp.clamp(0.0, 1.0);
    let lp = lp.clamp(0.0, sp);
    let hp = hp.clamp(sp, 1.0);
    // Base transform T(x) for x ≥ 0 and its slope.
    let t = move |x: f64| -> f64 {
        if d <= 1e-9 {
            return x;
        }
        if (b + 1.0).abs() < 1e-6 {
            (1.0 + d * x).ln()
        } else if b < 0.0 {
            (1.0 - (1.0 - b * d * x).powf((b + 1.0) / b)) / (d * (b + 1.0))
        } else if b < 1e-6 {
            1.0 - (-d * x).exp()
        } else {
            1.0 - (1.0 + b * d * x).powf(-1.0 / b)
        }
    };
    let dt = move |x: f64| -> f64 {
        if d <= 1e-9 {
            return 1.0;
        }
        if (b + 1.0).abs() < 1e-6 {
            d / (1.0 + d * x)
        } else if b < 0.0 {
            (1.0 - b * d * x).powf(1.0 / b)
        } else if b < 1e-6 {
            d * (-d * x).exp()
        } else {
            d * (1.0 + b * d * x).powf(-1.0 / b - 1.0)
        }
    };
    let piece = move |x: f64| -> f64 {
        if x < lp {
            dt(sp - lp) * (x - lp) - t(sp - lp)
        } else if x < sp {
            -t(sp - x)
        } else if x < hp {
            t(x - sp)
        } else {
            dt(hp - sp) * (x - hp) + t(hp - sp)
        }
    };
    let (t0, t1) = (piece(0.0), piece(1.0));
    let span = (t1 - t0).max(1e-12);
    move |x: f64| ((piece(x.clamp(0.0, 1.0)) - t0) / span).clamp(0.0, 1.0)
}

/// The stretch curve (after the black point) for Arcsinh and GHS.
fn stretch_lut(p: &FinishParams) -> Option<Lut> {
    let lut = match p.stretch {
        StretchMode::Asinh => {
            let k = p.asinh.max(1e-3);
            let n = k.asinh();
            Lut::new(move |x| (k * x).asinh() / n)
        }
        StretchMode::Ghs => Lut::new(ghs(p.ghs_d, p.ghs_b, p.ghs_sp, p.ghs_lp, p.ghs_hp)),
        _ => return None,
    };
    Some(if p.inverse { lut.inverse() } else { lut })
}

/// Apply a curve to the brightness (keeping the colour) or to each colour.
fn apply_curve(img: &Img, lut: &Lut, black: f32, keep_colour: bool) -> Img {
    let s = 1.0 / (1.0 - black).max(1e-6);
    img.map(move |c| {
        let c = c.map(|v| ((v - black) * s).max(0.0));
        if !keep_colour {
            return c.map(|v| lut.at(v));
        }
        let l = luminance(c);
        if l <= 1e-9 {
            return [0.0; 3];
        }
        let f = lut.at(l) / l;
        let o = c.map(|v| v * f);
        // A channel would clip: scale the pixel down to keep its colour.
        let mx = o[0].max(o[1]).max(o[2]);
        if mx > 1.0 { o.map(|v| v / mx) } else { o }
    })
}

/// Linear → viewable; measured values (MTF auto) go to / come from `m`.
pub fn stretch(img: &Img, p: &FinishParams, m: &mut Measured) -> Img {
    match p.stretch {
        StretchMode::Off => img.clone(),
        StretchMode::Srgb => img.map(|c| c.map(|v| linear_to_srgb(v.clamp(0.0, 1.0)))),
        StretchMode::MtfAuto => {
            // Measuring each colour on its own evens out the colours, so it would
            // undo the white balance (temperature, tint, a sampled grey) applied
            // just before. It is measured without those multipliers instead, and
            // they are applied afterwards as gains on the normalised values.
            let mul = if p.unlinked && p.wb_used() { wb_multipliers(p) } else { [1.0; 3] };
            let bm = *m.stretch.get_or_insert_with(|| {
                if mul == [1.0; 3] {
                    measure_stretch(img, p.target, p.unlinked)
                } else {
                    measure_stretch(&img.map(move |c| [c[0] / mul[0], c[1] / mul[1], c[2] / mul[2]]), p.target, p.unlinked)
                }
            });
            img.map(move |c| {
                let mut o = [0.0; 3];
                for k in 0..3 {
                    let (b, mid) = (bm[k].0 as f32, bm[k].1 as f32);
                    let v = c[k] / mul[k];
                    o[k] = mtf(mid, ((v - b) / (1.0 - b).max(1e-6) * mul[k]).clamp(0.0, 1.0));
                }
                o
            })
        }
        StretchMode::MtfManual => {
            let (b, mid, w) = (p.black as f32, p.mid as f32, p.white.max(p.black + 1e-4) as f32);
            img.map(move |c| c.map(|v| mtf(mid, ((v - b) / (w - b)).clamp(0.0, 1.0))))
        }
        StretchMode::Asinh | StretchMode::Ghs => {
            let lut = stretch_lut(p).expect("curve");
            apply_curve(img, &lut, p.black as f32, p.keep_colour)
        }
    }
}

// --------------------------------------------------------------------------
// White balance, tone, curves, colour (on 0…1 viewable values)
// --------------------------------------------------------------------------

/// Background colour offset: the median of each colour over the darker half, minus their mean
/// (subtracting it makes the background neutral grey without changing its brightness).
fn measure_bg(img: &Img) -> Rgb {
    // Pure black (outside a fisheye's circle) is not background.
    let px: Vec<Rgb> = img.subsample(img.step_for(200_000)).filter(|c| luminance(*c) > 0.0).collect();
    let mut l: Vec<f32> = px.iter().map(|c| luminance(*c)).collect();
    if l.is_empty() {
        return [0.0; 3];
    }
    let cut = quantiles(&mut l, &[0.5])[0];
    let dark: Vec<Rgb> = px.into_iter().filter(|c| luminance(*c) <= cut).collect();
    if dark.is_empty() {
        return [0.0; 3];
    }
    let med = [0, 1, 2].map(|k| crate::image::median_of(dark.iter().map(|c| c[k])));
    let mean = (med[0] + med[1] + med[2]) / 3.0;
    med.map(|m| m - mean)
}

/// Multipliers that make `grey` (an area's average colour) neutral, keeping its brightness.
pub fn wb_from_sample(grey: Rgb) -> [f64; 3] {
    let l = luminance(grey) as f64;
    if l <= 1e-9 || grey.iter().any(|v| *v <= 1e-9) {
        return [1.0; 3];
    }
    grey.map(|v| (l / v as f64).clamp(0.2, 5.0))
}

// Temperature is a shift along the black-body (Planckian) colours, in units of
// MIRED_PER_UNIT mireds: +1 corrects for light of about 10,000 K (warmer), −1 for
// about 4,900 K (cooler), as the old ±25 % red / blue did. The scale runs from
// 2,000 K (sodium street lights) to 25,000 K. Tint scales green by e^(−0.223·tint):
// ±1 is the old ±20 %, the scale runs to ±5.

/// Mireds per unit of `FinishParams::temperature`.
const MIRED_PER_UNIT: f64 = 55.0;
/// The neutral temperature (no change).
pub const NEUTRAL_KELVIN: f64 = 6500.0;
/// The ends of the temperature scale, in kelvin.
pub const KELVIN_RANGE: (f64, f64) = (2000.0, 25000.0);
/// The ends of the tint scale.
pub const TINT_RANGE: (f64, f64) = (-5.0, 5.0);

/// The light (in kelvin) a temperature setting corrects for: higher = warmer result.
pub fn temperature_kelvin(t: f64) -> f64 {
    1e6 / (1e6 / NEUTRAL_KELVIN - t * MIRED_PER_UNIT).clamp(1e6 / KELVIN_RANGE.1, 1e6 / KELVIN_RANGE.0)
}

/// The temperature setting that corrects for light of `k` kelvin.
pub fn temperature_from_kelvin(k: f64) -> f64 {
    (1e6 / NEUTRAL_KELVIN - 1e6 / k.clamp(KELVIN_RANGE.0, KELVIN_RANGE.1)) / MIRED_PER_UNIT
}

/// The temperature scale's ends.
pub fn temperature_range() -> (f64, f64) {
    (temperature_from_kelvin(KELVIN_RANGE.0), temperature_from_kelvin(KELVIN_RANGE.1))
}

/// The temperature slider (−100 … 100, 0 = no change) → the setting: each half
/// of the slider covers its end of the kelvin scale (−100 = 2,000 K, 100 = 25,000 K).
pub fn temperature_from_slider(s: f64) -> f64 {
    let (lo, hi) = temperature_range();
    let s = s.clamp(-100.0, 100.0) / 100.0;
    if s < 0.0 { -s * lo } else { s * hi }
}

/// The setting → the temperature slider (see [`temperature_from_slider`]).
pub fn temperature_to_slider(t: f64) -> f64 {
    let (lo, hi) = temperature_range();
    (if t < 0.0 { -100.0 * t / lo } else { 100.0 * t / hi }).clamp(-100.0, 100.0)
}

/// The tint slider (−100 … 100) → the setting (±5).
pub fn tint_from_slider(s: f64) -> f64 {
    s.clamp(-100.0, 100.0) / 100.0 * TINT_RANGE.1
}

/// The setting → the tint slider.
pub fn tint_to_slider(t: f64) -> f64 {
    (t / TINT_RANGE.1 * 100.0).clamp(-100.0, 100.0)
}

/// Linear sRGB of the black-body colour at `k` kelvin (Kim et al.'s fit of the
/// Planckian locus, 1667–25000 K), brightness Y = 1.
fn planck_rgb(k: f64) -> [f64; 3] {
    let t = k.clamp(1667.0, 25000.0);
    let x = if t <= 4000.0 {
        -0.2661239e9 / t.powi(3) - 0.2343589e6 / t.powi(2) + 0.8776956e3 / t + 0.179910
    } else {
        -3.0258469e9 / t.powi(3) + 2.1070379e6 / t.powi(2) + 0.2226347e3 / t + 0.240390
    };
    let y = if t <= 2222.0 {
        -1.1063814 * x.powi(3) - 1.34811020 * x * x + 2.18555832 * x - 0.20219683
    } else if t <= 4000.0 {
        -0.9549476 * x.powi(3) - 1.37418593 * x * x + 2.09137015 * x - 0.16748867
    } else {
        3.0817580 * x.powi(3) - 5.87338670 * x * x + 3.75112997 * x - 0.37001483
    };
    let (xx, zz) = (x / y, (1.0 - x - y) / y);
    [
        3.2404542 * xx - 1.5371385 - 0.4985314 * zz,
        -0.9692660 * xx + 1.8760108 + 0.0415560 * zz,
        0.0556434 * xx - 0.2040259 + 1.0572252 * zz,
    ]
}

/// Colour multipliers of a temperature and tint (settings as in
/// `FinishParams`; 0 = unchanged) that keep the brightness of a grey.
pub fn wb_gains(temperature: f64, tint: f64) -> [f32; 3] {
    wb_multipliers(&FinishParams { temperature, tint, wb: [1.0; 3], ..Default::default() })
}

/// The colour multipliers: sampled white balance × temperature × tint. The
/// temperature and tint part keeps the brightness of a grey.
fn wb_multipliers(p: &FinishParams) -> [f32; 3] {
    let mut m = [1.0f64; 3];
    if p.temperature != 0.0 {
        let (n, k) = (planck_rgb(NEUTRAL_KELVIN), planck_rgb(temperature_kelvin(p.temperature)));
        m = [0, 1, 2].map(|i| n[i] / k[i].max(1e-6));
    }
    m[1] *= (-0.223 * p.tint.clamp(TINT_RANGE.0, TINT_RANGE.1)).exp();
    let l = 0.2126 * m[0] + 0.7152 * m[1] + 0.0722 * m[2];
    [0, 1, 2].map(|i| (p.wb[i] * m[i] / l) as f32)
}

/// White balance and neutral background, on linear light. A finished image
/// (`p.stretch == Off`) is taken out of its sRGB curve for this and put back.
pub fn balance(img: &Img, p: &FinishParams, m: &mut Measured) -> Img {
    if !p.wb_used() {
        return img.clone();
    }
    let encoded = p.stretch == StretchMode::Off;
    let mul = wb_multipliers(p);
    let mut lin = img.map(move |c| {
        let c = if encoded { c.map(|v| srgb_to_linear(v.clamp(0.0, 1.0))) } else { c };
        [c[0] * mul[0], c[1] * mul[1], c[2] * mul[2]]
    });
    if p.neutral_bg {
        let bg = *m.bg.get_or_insert_with(|| measure_bg(&lin));
        lin = lin.map(move |c| [c[0] - bg[0], c[1] - bg[1], c[2] - bg[2]].map(|v| v.max(0.0)));
    }
    if encoded {
        lin.map(|c| c.map(|v| linear_to_srgb(v.clamp(0.0, 1.0))))
    } else {
        lin
    }
}

/// White balance from the average colour of the rectangle between the image
/// positions `a` and `b` (1-based, as shown) in `prepared` (the output of
/// `prepare`). None if the area is outside the image or black in some colour.
pub fn sample_wb(prepared: &Img, a: (f64, f64), b: (f64, f64), encoded: bool) -> Option<[f64; 3]> {
    let x0 = (a.0.min(b.0) - 0.5).floor().max(0.0) as usize;
    let y0 = (a.1.min(b.1) - 0.5).floor().max(0.0) as usize;
    if x0 >= prepared.w || y0 >= prepared.h {
        return None;
    }
    let x1 = ((a.0.max(b.0) - 0.5).ceil().max(0.0) as usize).clamp(x0 + 1, prepared.w);
    let y1 = ((a.1.max(b.1) - 0.5).ceil().max(0.0) as usize).clamp(y0 + 1, prepared.h);
    let mut s = [0f64; 3];
    for y in y0..y1 {
        for c in &prepared.row(y)[x0..x1] {
            for k in 0..3 {
                let v = c[k].clamp(0.0, 1.0);
                s[k] += if encoded { srgb_to_linear(v) } else { v } as f64;
            }
        }
    }
    let n = ((x1 - x0) * (y1 - y0)) as f64;
    let mean = s.map(|v| (v / n) as f32);
    mean.iter().all(|v| *v > 1e-7).then(|| wb_from_sample(mean))
}

/// Black point and (for GHS) symmetry point from the sky background of
/// `balanced` linear data. The black point goes just below the background of
/// the darkest colour (measured on the brightness it would cut away most of
/// that colour and leave a cast); the symmetry point on the background brightness.
pub fn background_points(balanced: &Img) -> (f64, f64) {
    let step = balanced.step_for(200_000);
    let stats = |f: &dyn Fn(Rgb) -> f32| {
        let v: Vec<f32> = balanced.subsample(step).map(f).filter(|v| *v > 0.0).collect();
        if v.is_empty() {
            None
        } else {
            let (m, d) = crate::image::median_mad(&v);
            Some((m as f64, d as f64))
        }
    };
    let Some((lmed, _)) = stats(&|c| luminance(c)) else { return (0.0, 0.0) };
    let black = (0..3).filter_map(|k| stats(&|c: Rgb| c[k])).map(|(m, d)| m - 2.8 * d).fold(f64::INFINITY, f64::min);
    let black = if black.is_finite() { black.clamp(0.0, 0.99) } else { 0.0 };
    (black, ((lmed - black) / (1.0 - black)).clamp(0.0, 1.0))
}

fn smoothstep(v: f64) -> f64 {
    v * v * (3.0 - 2.0 * v)
}

/// The tone curve: exposure, whites and blacks (end points), contrast, then
/// highlights, midtones and shadows (bumps peaking at 3/4, 1/2 and 1/4).
pub fn tone_fn(p: &FinishParams) -> impl Fn(f64) -> f64 {
    let ev = 2f64.powf(p.exposure);
    let bp = -p.blacks * 0.1;
    let wp = 1.0 - p.whites * 0.15;
    let (con, hi, mid, sh) = (p.contrast, p.highlights, p.midtones, p.shadows);
    move |v: f64| {
        let mut v = ((v * ev - bp) / (wp - bp)).clamp(0.0, 1.0);
        if con != 0.0 {
            v += con * (smoothstep(v) - v);
        }
        v += sh * 0.95 * v * (1.0 - v).powi(3);
        v += mid * 0.4 * v * (1.0 - v);
        v += hi * 0.95 * v.powi(3) * (1.0 - v);
        v.clamp(0.0, 1.0)
    }
}

fn tone_and_curves(img: &Img, p: &FinishParams) -> Img {
    let tone = p.tone_used().then(|| tone_fn(p));
    let master = curve_fn(&p.curves[0]);
    let lut = Lut::new(|v| {
        let v = tone.as_ref().map_or(v, |f| f(v));
        master(v)
    });
    let ch: Vec<Option<Lut>> = (1..4).map(|k| (p.curves[k] != identity_curve()).then(|| Lut::new(curve_fn(&p.curves[k])))).collect();
    img.map(move |c| {
        let mut o = c.map(|v| lut.at(v));
        for k in 0..3 {
            if let Some(l) = &ch[k] {
                o[k] = l.at(o[k]);
            }
        }
        o
    })
}

/// Histograms (brightness, red, green, blue; 128 bins, log scale, 0…1) of what
/// goes into the curves: the stretched image after the light sliders.
pub fn curve_input_histograms(stretched: &Img, p: &FinishParams) -> [Vec<f32>; 4] {
    let tone = p.tone_used().then(|| tone_fn(p));
    let mut h = [vec![0f32; 128], vec![0f32; 128], vec![0f32; 128], vec![0f32; 128]];
    let bin = |v: f32| ((v.clamp(0.0, 1.0) * 127.0) as usize).min(127);
    for c in stretched.subsample(stretched.step_for(300_000)) {
        let c = c.map(|v| tone.as_ref().map_or(v.clamp(0.0, 1.0), |f| f(v as f64) as f32));
        h[0][bin(luminance(c))] += 1.0;
        for k in 0..3 {
            h[k + 1][bin(c[k])] += 1.0;
        }
    }
    h.map(|v| {
        let mx = v.iter().map(|x| (x + 1.0).ln()).fold(1.0, f32::max);
        v.iter().map(|x| (x + 1.0).ln() / mx).collect()
    })
}

fn colour(img: &Img, p: &FinishParams) -> Img {
    let (sat, vib) = (p.saturation as f32, p.vibrance as f32);
    img.map(move |c| {
        let l = luminance(c);
        let mx = c[0].max(c[1]).max(c[2]);
        let mn = c[0].min(c[1]).min(c[2]);
        let s_now = if mx > 1e-6 { (mx - mn) / mx } else { 0.0 };
        // Vibrance boosts the dull colours more than the strong ones.
        let k = sat * (1.0 + vib * (1.0 - s_now));
        c.map(|v| (l + (v - l) * k).clamp(0.0, 1.0))
    })
}

// --------------------------------------------------------------------------
// Detail
// --------------------------------------------------------------------------

/// Minimum over a (2r+1)² square, each colour on its own (separable).
fn min_filter(img: &Img, r: usize) -> Img {
    let (h, w) = (img.h, img.w);
    let rows = Image::from_fn(h, w, |y, x| {
        let (a, b) = (x.saturating_sub(r), (x + r).min(w - 1));
        let row = img.row(y);
        let mut m = row[a];
        for c in &row[a + 1..=b] {
            m = [m[0].min(c[0]), m[1].min(c[1]), m[2].min(c[2])];
        }
        m
    });
    Image::from_fn(h, w, |y, x| {
        let (a, b) = (y.saturating_sub(r), (y + r).min(h - 1));
        let mut m = rows.at(a, x);
        for yy in a + 1..=b {
            let c = rows.at(yy, x);
            m = [m[0].min(c[0]), m[1].min(c[1]), m[2].min(c[2])];
        }
        m
    })
}

fn detail(img: Img, p: &FinishParams, scale: f64) -> Img {
    let mut img = img;
    // Noise: wavelets, with the noise measured area by area (see `denoise`).
    if p.noise > 0.0 {
        img = crate::denoise::reduce_noise(&img, p.noise);
    }
    if p.color_noise > 0.0 {
        img = crate::denoise::reduce_color_noise(&img, p.color_noise).map(|c| c.map(|v| v.clamp(0.0, 1.0)));
    }
    if p.star_reduce > 0.0 {
        // Stars: small bright spots above their surroundings. Pull them towards the local minimum.
        let l: Gray = img.luminance();
        let small = blur(&l, (0.7 * scale).max(0.3));
        let around = blur(&l, (6.0 * scale).max(1.5));
        let r = ((1.5 * scale).round() as usize).max(1);
        let lo = min_filter(&img, r);
        let a = p.star_reduce as f32;
        let mask = small.zip_map(&around, move |s, b| ((s - b - 0.02) * 12.0).clamp(0.0, 1.0) * a);
        img = Image::from_fn(img.h, img.w, |y, x| {
            let (c, m, n) = (img.at(y, x), mask.at(y, x), lo.at(y, x));
            [0, 1, 2].map(|k| c[k] + (n[k] - c[k]) * m)
        });
    }
    if p.sharpen > 0.0 {
        let b = blur(&img, (p.sharpen_radius * scale).max(0.3));
        let a = p.sharpen as f32;
        img = img.zip_map(&b, move |c, bl| [0, 1, 2].map(|k| (c[k] + a * (c[k] - bl[k])).clamp(0.0, 1.0)));
    }
    img
}

// --------------------------------------------------------------------------
// The whole chain
// --------------------------------------------------------------------------

/// RBF background extraction in Post-processing: the Star stacking tab's defaults.
const BG_RBF: (usize, f64, f64) = (20, 0.5, 1.0);

/// Turned and cropped; for linear data also background extraction and colour
/// calibration (in fisheye mode measured inside the circle only); in fisheye
/// mode with `fisheye_black` black outside the circle.
pub fn prepare(src: &Img, p: &FinishParams) -> Img {
    let mut img = geometry(src, p);
    let linear_steps = p.stretch != StretchMode::Off && (p.bg_extraction || p.color_calibration);
    let inside = if linear_steps || p.fisheye_black { inside_weight(src.w, src.h, p, img.w, img.h) } else { None };
    if linear_steps {
        let wt = inside.clone().unwrap_or_else(|| Image::filled(img.h, img.w, 1.0f32));
        if p.bg_extraction {
            let model = if p.bg_rbf { crate::stacker::rbf_background(&img, &wt, BG_RBF.0, BG_RBF.1, BG_RBF.2) } else { crate::stacker::poly_background(&img, &wt, 2) };
            let done = crate::stacker::subtract_background(&img, model, p.bg_strength);
            // Outside the circle the model means nothing: the pixels stay as they were.
            img = match &inside {
                Some(m) => Image::from_fn(img.h, img.w, |y, x| {
                    let (a, b, t) = (done.at(y, x), img.at(y, x), m.at(y, x));
                    [0, 1, 2].map(|k| b[k] + (a[k] - b[k]) * t)
                }),
                None => done,
            };
        }
        if p.color_calibration {
            img = calibrate_color(&img, &wt);
        }
    }
    if p.fisheye_black {
        if let Some(m) = &inside {
            img = img.zip_map(m, |c, t| c.map(|v| v * t));
        }
    }
    img
}

/// Fisheye mode: the automatic stretch and the neutral background measured
/// inside the circle only (into `m`, which `balance` and `stretch` then use).
/// `prepared` is the output of `prepare` for a source of `src_w × src_h`.
pub fn measure_inside(src_w: usize, src_h: usize, prepared: &Img, p: &FinishParams, m: &mut Measured) {
    if p.fisheye.is_none() || p.fisheye_black {
        return; // black outside: not measured anyway (zero)
    }
    let need = (p.stretch == StretchMode::MtfAuto && m.stretch.is_none()) || (p.neutral_bg && p.wb_used() && m.bg.is_none());
    if !need {
        return;
    }
    let Some(inside) = inside_weight(src_w, src_h, p, prepared.w, prepared.h) else { return };
    let masked = prepared.zip_map(&inside, |c, t| if t >= 0.5 { c } else { [0.0; 3] });
    let b = balance(&masked, p, m);
    let _ = stretch(&b, p, m);
}

/// The settings with only turning, cropping and the stretch kept: the starting
/// point that "Compare" shows.
pub fn starting_point(p: &FinishParams) -> FinishParams {
    let d = FinishParams::default();
    FinishParams {
        wb: d.wb,
        neutral_bg: d.neutral_bg,
        temperature: d.temperature,
        tint: d.tint,
        exposure: d.exposure,
        contrast: d.contrast,
        highlights: d.highlights,
        midtones: d.midtones,
        shadows: d.shadows,
        whites: d.whites,
        blacks: d.blacks,
        texture: d.texture,
        clarity: d.clarity,
        dehaze: d.dehaze,
        curves: d.curves,
        saturation: d.saturation,
        vibrance: d.vibrance,
        mixer: d.mixer,
        noise: d.noise,
        color_noise: d.color_noise,
        star_reduce: d.star_reduce,
        sharpen: d.sharpen,
        ..p.clone()
    }
}

/// The steps after the stretch: dehaze, light and curves, clarity and texture, colour, detail.
pub fn finish_tone(img: Img, p: &FinishParams, scale: f64) -> Img {
    let mut img = img;
    if p.dehaze != 0.0 {
        img = dehaze(&img.map(|c| c.map(|v| v.clamp(0.0, 1.0))), p.dehaze.clamp(-1.0, 1.0) as f32);
    }
    if p.tone_used() || p.curves_used() {
        img = tone_and_curves(&img, p);
    } else {
        img = img.map(|c| c.map(|v| v.clamp(0.0, 1.0)));
    }
    if p.clarity != 0.0 || p.texture != 0.0 {
        img = local_contrast(&img, p.clarity.clamp(-1.0, 1.0) as f32, p.texture.clamp(-1.0, 1.0) as f32);
    }
    if p.colour_used() {
        // The mixer first: with the saturation at 0 it then sets how bright each
        // colour comes out in black and white.
        img = colour(&crate::mixer::apply(&img, &p.mixer), p);
    }
    detail(img, p, scale)
}

// Dehaze, clarity and texture work at sizes relative to the image (not in
// pixels), so the preview looks like the saved image.

/// The long side the haze is measured at (it varies slowly across the image).
const HAZE_LONG: f64 = 512.0;

/// Takes out (`a` > 0) or adds (`a` < 0) haze: the dark channel prior (He et
/// al.). The haze is what lifts even the darkest colour of an area; its colour
/// (the "airlight") is that of the haziest areas. Light pollution over a night
/// sky counts as haze too.
fn dehaze(img: &Img, a: f32) -> Img {
    let long = img.w.max(img.h) as f64;
    let small = if long > HAZE_LONG { resize(img, HAZE_LONG / long) } else { img.clone() };
    let r = ((small.w.max(small.h) as f64 * 0.012).round() as usize).max(1);
    let dark: Gray = min_filter(&small, r).map(|c| c[0].min(c[1]).min(c[2]));
    let dark = blur(&dark, r as f64 * 1.5);
    // The airlight: the mean colour of the haziest 0.2 % (by the dark channel).
    let mut v: Vec<f32> = dark.px.clone();
    let cut = quantiles(&mut v, &[0.998])[0];
    let (mut sum, mut n) = ([0f64; 3], 0usize);
    for (c, d) in small.px.iter().zip(&dark.px) {
        if *d >= cut {
            for k in 0..3 {
                sum[k] += c[k] as f64;
            }
            n += 1;
        }
    }
    let air: Rgb = sum.map(|s| ((s / n.max(1) as f64) as f32).clamp(0.05, 1.0));
    let al = luminance(air).max(0.05);
    let (sh, sw) = (small.h, small.w);
    let (ky, kx) = (sh as f64 / img.h as f64, sw as f64 / img.w as f64);
    let haze = Gray::from_fn(img.h, img.w, |y, x| crate::image::bilinear(&dark, (y as f64 + 0.5) * ky - 0.5, (x as f64 + 0.5) * kx - 0.5));
    img.zip_map(&haze, move |c, d| {
        if a > 0.0 {
            // How much of the scene's own light gets through the haze (at least 15 %).
            let t = (1.0 - 0.85 * a * (d / al).min(1.0)).max(0.15);
            [0, 1, 2].map(|k| ((c[k] - air[k]) / t + air[k]).clamp(0.0, 1.0))
        } else {
            // Haze added: most where the scene is darkest, as real haze.
            let k = -a * 0.6;
            [0, 1, 2].map(|i| (c[i] + (air[i] - c[i]) * k).clamp(0.0, 1.0))
        }
    })
}

/// Clarity (contrast of larger structure, in the midtones) and texture (of
/// fine structure; negative smooths), on the brightness, keeping the colours.
fn local_contrast(img: &Img, clarity: f32, texture: f32) -> Img {
    let long = img.w.max(img.h) as f64;
    let l: Gray = img.luminance();
    let large = (clarity != 0.0).then(|| blur(&l, (0.012 * long).max(1.0)));
    let band = (texture != 0.0).then(|| {
        let fine = blur(&l, (0.0004 * long).max(0.4));
        let medium = blur(&l, (0.0025 * long).max(1.0));
        fine.zip_map(&medium, |a, b| a - b)
    });
    Image::from_fn(img.h, img.w, |y, x| {
        let c = img.at(y, x);
        let v = l.at(y, x);
        let mut d = 0.0;
        if let Some(g) = &large {
            // Most in the midtones: the shadows and highlights keep their ends.
            let m = (4.0 * v * (1.0 - v)).clamp(0.0, 1.0);
            d += clarity * (v - g.at(y, x)) * m;
        }
        if let Some(b) = &band {
            // −1 takes out the whole band (smooth), 1 doubles it.
            d += texture * b.at(y, x);
        }
        let n = (v + d).clamp(0.0, 1.0);
        if v > 1e-4 {
            let k = n / v;
            c.map(|u| (u * k).clamp(0.0, 1.0))
        } else {
            c.map(|u| (u + (n - v)).clamp(0.0, 1.0))
        }
    })
}

/// The colour the mixer gets at the image position (x, y) (1-based, as shown) of
/// `prepared` (the output of `prepare`), measured over a few pixels: the noise of
/// one pixel would point at any colour. Without haze removal and local contrast,
/// which hardly turn a hue. None outside the image.
pub fn mixer_input(prepared: &Img, p: &FinishParams, x: f64, y: f64, m: &Measured) -> Option<Rgb> {
    if !(x >= 0.5 && y >= 0.5 && x < prepared.w as f64 + 0.5 && y < prepared.h as f64 + 0.5) {
        return None;
    }
    let (cx, cy) = ((x - 0.5) as usize, (y - 0.5) as usize);
    let r = (prepared.w.max(prepared.h) / 400).max(1);
    let patch = prepared.crop(cy.saturating_sub(r), (cy + r + 1).min(prepared.h), cx.saturating_sub(r), (cx + r + 1).min(prepared.w));
    let mut m = *m;
    let s = stretch(&balance(&patch, p, &mut m), p, &mut m);
    let s = tone_and_curves(&s, p);
    let n = s.px.len() as f32;
    Some([0, 1, 2].map(|k| s.px.iter().map(|c| c[k]).sum::<f32>() / n))
}

/// The finished image. `scale` is the size of `src` relative to the full image
/// (1 for the full image, below 1 for a preview copy). Values measured here are
/// written to `m`; values already in `m` are used as they are.
pub fn process(src: &Img, p: &FinishParams, scale: f64, m: &mut Measured) -> Img {
    let prepared = prepare(src, p);
    measure_inside(src.w, src.h, &prepared, p, m);
    let balanced = balance(&prepared, p, m);
    let s = stretch(&balanced, p, m);
    finish_tone(s, p, scale)
}

/// The image at its export size (exactly the size `output_size` predicts).
pub fn export_size(img: &Img, p: &FinishParams) -> Img {
    let (w, h) = export_dims(img.w, img.h, p);
    if (w, h) == (img.w, img.h) {
        return img.clone();
    }
    resize_exact(img, h, w)
}

/// The export size of a `w × h` image: the long edge limited, the aspect kept.
fn export_dims(w: usize, h: usize, p: &FinishParams) -> (usize, usize) {
    let long = w.max(h);
    if p.long_edge > 0 && p.long_edge < long {
        let k = p.long_edge as f64 / long as f64;
        (((w as f64 * k).round() as usize).max(1), ((h as f64 * k).round() as usize).max(1))
    } else {
        (w, h)
    }
}

/// Size (w, h) of the image after turning and cropping, before the export size.
pub fn cropped_size(w: usize, h: usize, p: &FinishParams) -> (usize, usize) {
    geometry_size(w, h, p)
}

/// Size (w, h) of the saved image for an input of `w × h`.
pub fn output_size(w: usize, h: usize, p: &FinishParams) -> (usize, usize) {
    let (w, h) = cropped_size(w, h, p);
    export_dims(w, h, p)
}

/// A display mode with Low / High cut-offs (0…1) as in Siril: values from Low
/// to High fill the view, before the mode's curve. Only the view changes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ViewStretch {
    pub mode: Display,
    pub low: f64,
    pub high: f64,
}

impl Default for ViewStretch {
    fn default() -> Self {
        ViewStretch { mode: Display::Linear, low: 0.0, high: 1.0 }
    }
}

impl ViewStretch {
    /// Shown as it is (linear, full range).
    pub fn plain(self) -> bool {
        self.mode == Display::Linear && self.low == 0.0 && self.high == 1.0
    }
    /// Whether Low / High apply (AutoStretch finds its own range).
    pub fn has_range(self) -> bool {
        self.mode != Display::AutoStretch
    }
    pub fn key(self) -> u64 {
        (self.mode as u64) ^ self.low.to_bits().rotate_left(17) ^ self.high.to_bits().rotate_left(41)
    }
}

/// How the preview is shown: a view of the (already finished) image `img`.
pub fn display(img: &Img, mode: Display) -> Img {
    display_view(img, ViewStretch { mode, ..ViewStretch::default() }, img)
}

/// `img` shown with display mode and cut-offs `v`. AutoStretch and histogram
/// equalisation are measured on `reference` (the whole preview, so a detail of
/// it is shown the same way).
pub fn display_view(img: &Img, v: ViewStretch, reference: &Img) -> Img {
    let ranged = v.has_range() && !(v.low == 0.0 && v.high == 1.0);
    let (lo, hi) = (v.low.clamp(0.0, 1.0) as f32, v.high.clamp(0.0, 1.0) as f32);
    let (lo, span) = (lo.min(hi - 1e-6), (hi - lo.min(hi - 1e-6)).max(1e-6));
    // The cut-offs are applied exactly, before the curve's table, so a narrow
    // range of faint linear data is not posterised.
    let win = move |x: f32| if ranged { ((x - lo) / span).clamp(0.0, 1.0) } else { x };
    let f: Box<dyn Fn(f64) -> f64> = match v.mode {
        Display::Linear => {
            if !ranged {
                return img.clone();
            }
            return img.map(move |c| c.map(win));
        }
        Display::Log => Box::new(|v| (1.0 + 1000.0 * v).ln() / 1001f64.ln()),
        Display::Sqrt => Box::new(|v: f64| v.sqrt()),
        Display::Squared => Box::new(|v| v * v),
        Display::Asinh => Box::new(|v| (100.0 * v).asinh() / 100f64.asinh()),
        Display::AutoStretch => {
            let bm = measure_stretch(reference, 0.25, false)[0];
            Box::new(move |v| mtf(bm.1 as f32, (((v - bm.0) / (1.0 - bm.0)).clamp(0.0, 1.0)) as f32) as f64)
        }
        Display::HistEq => {
            // Brightness histogram turned into its cumulative distribution.
            let mut hist = vec![0f64; LUT_N];
            for c in reference.subsample(reference.step_for(500_000)) {
                hist[((win(luminance(c)).clamp(0.0, 1.0)) * (LUT_N - 1) as f32) as usize] += 1.0;
            }
            let total: f64 = hist.iter().sum::<f64>().max(1.0);
            let mut acc = 0.0;
            let cdf: Vec<f64> = hist.iter().map(|h| {
                acc += h;
                acc / total
            }).collect();
            Box::new(move |v| cdf[((v.clamp(0.0, 1.0)) * (LUT_N - 1) as f64) as usize])
        }
    };
    let lut = Lut::new(f);
    img.map(move |c| c.map(|x| lut.at(win(x))))
}

/// A short description of the settings in use (for the status line), its
/// words passed through `t` (the window's translation).
pub fn summary(p: &FinishParams, t: fn(&'static str) -> &'static str) -> String {
    let d = FinishParams::default();
    let mut v: Vec<String> = Vec::new();
    if !p.quarter.is_multiple_of(4) || p.flip_h || p.angle != 0.0 {
        v.push(t("turned").into());
    }
    if p.crop != d.crop {
        v.push(t("cropped").into());
    }
    if p.stretch != StretchMode::Off {
        let inv = if p.inverse && p.stretch.invertible() { format!("{} ", t("inverse")) } else { String::new() };
        v.push(format!("{inv}{}", t(p.stretch.name()).to_lowercase()));
    }
    for (used, w) in [
        (p.wb_used(), "white balance"),
        (p.tone_used(), "tone"),
        (p.curves_used(), "curves"),
        (p.colour_used(), "colour"),
        (p.noise > 0.0 || p.color_noise > 0.0, "noise reduced"),
        (p.star_reduce > 0.0, "stars reduced"),
        (p.sharpen > 0.0, "sharpened"),
    ] {
        if used {
            v.push(t(w).into());
        }
    }
    if v.is_empty() { t("no changes").into() } else { v.join(", ") }
}

// --------------------------------------------------------------------------
// Sky and foreground: their own looks, through a painted mask
// --------------------------------------------------------------------------

/// Width of a sky mask grid; its height follows the image's shape.
pub const MASK_W: usize = 640;

/// A greyscale mask on the source image: 0 … 1 per cell (kept as 0 … 255),
/// `MASK_W` cells wide. Copies share the cells until one is changed, so undo
/// steps cost little.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Mask {
    pub h: usize,
    pub w: usize,
    v: std::sync::Arc<Vec<u8>>,
}

impl Mask {
    /// All zero.
    pub fn new(h: usize, w: usize) -> Self {
        Self { h, w, v: std::sync::Arc::new(vec![0; h * w]) }
    }
    pub fn from_fn(h: usize, w: usize, f: impl Fn(usize, usize) -> f32) -> Self {
        let v = (0..h * w).map(|i| Self::quant(f(i / w.max(1), i % w.max(1)))).collect();
        Self { h, w, v: std::sync::Arc::new(v) }
    }
    /// From a grey image (values 0 … 1).
    pub fn from_gray(g: &Gray) -> Self {
        Self { h: g.h, w: g.w, v: std::sync::Arc::new(g.px.iter().map(|&v| Self::quant(v)).collect()) }
    }
    /// From an on / off mask, its edge softened by a blur of `soft` × the width
    /// (as the old global soft edge did: `soft` = 0.02 is a gentle edge).
    pub fn from_bits(b: &Bits, soft: f64) -> Self {
        let g = b.to_gray();
        Self::from_gray(&if soft > 0.0 { blur(&g, soft * b.w as f64 / 4.0) } else { g })
    }
    fn quant(v: f32) -> u8 {
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    }
    pub fn is_empty(&self) -> bool {
        self.h == 0 || self.w == 0
    }
    pub fn len(&self) -> usize {
        self.h * self.w
    }
    /// Some cell is above zero.
    pub fn any(&self) -> bool {
        self.v.iter().any(|&a| a > 0)
    }
    pub fn at(&self, y: usize, x: usize) -> f32 {
        self.v[y * self.w + x] as f32 / 255.0
    }
    pub fn set(&mut self, y: usize, x: usize, v: f32) {
        let w = self.w;
        std::sync::Arc::make_mut(&mut self.v)[y * w + x] = Self::quant(v);
    }
    /// The cells, mutable (copied first if shared).
    pub fn cells_mut(&mut self) -> &mut [u8] {
        std::sync::Arc::make_mut(&mut self.v).as_mut_slice()
    }
    pub fn cells(&self) -> &[u8] {
        &self.v
    }
    /// Cells at least half sky.
    pub fn count(&self) -> usize {
        self.v.iter().filter(|&&v| v >= 128).count()
    }
    /// The mean value: how much of the image the mask covers (0 … 1).
    pub fn coverage(&self) -> f64 {
        self.v.iter().map(|&a| a as f64).sum::<f64>() / (255.0 * self.len().max(1) as f64)
    }
    pub fn to_gray(&self) -> Gray {
        Gray::from_vec(self.h, self.w, self.v.iter().map(|&a| a as f32 / 255.0).collect())
    }
    /// Each cell turned to 1 − value.
    pub fn inverted(&self) -> Self {
        Self { h: self.h, w: self.w, v: std::sync::Arc::new(self.v.iter().map(|&a| 255 - a).collect()) }
    }
    /// Run-length code for project files: value, count, value, count …
    pub fn to_runs(&self) -> Vec<i64> {
        let mut r: Vec<i64> = Vec::new();
        for &a in self.v.iter() {
            let n = r.len();
            if n >= 2 && r[n - 2] == a as i64 {
                r[n - 1] += 1;
            } else {
                r.extend([a as i64, 1]);
            }
        }
        r
    }
    /// The inverse of `to_runs`; None when the runs don't fill `rows × cols`.
    pub fn from_runs(r: &[i64], rows: usize, cols: usize) -> Option<Self> {
        let mut v = Vec::with_capacity(rows * cols);
        for p in r.chunks(2) {
            let [a, n] = p else { return None };
            if !(0..=255).contains(a) || *n < 0 || v.len() + *n as usize > rows * cols {
                return None;
            }
            v.extend(std::iter::repeat_n(*a as u8, *n as usize));
        }
        (v.len() == rows * cols).then(|| Self { h: rows, w: cols, v: std::sync::Arc::new(v) })
    }
}

/// Looks of their own for the sky and for the foreground, on top of the main
/// settings. The mask (1 = sky, 0 = foreground, anything between mixes the two
/// looks) lies on the source image, before turning and cropping, so it stays in
/// place when those change.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Local {
    pub mask: Mask,
    pub sky: FinishParams,
    pub ground: FinishParams,
    /// Masks 3, 4 and 5: a mask of its own each (empty until painted), with a
    /// look on top of sky and foreground, e.g. to fix a gradient at the horizon.
    pub extra: [Layer; EXTRA_MASKS],
}

/// How many masks there are besides sky / foreground.
pub const EXTRA_MASKS: usize = 3;

/// One of masks 3 … 5: where (1 = fully) its look applies.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Layer {
    pub mask: Mask,
    pub look: FinishParams,
}

impl Layer {
    /// Painted somewhere and its look changes something.
    pub fn used(&self) -> bool {
        self.mask.any() && look_used(&self.look)
    }
}

impl Local {
    /// Rows of the mask for an image of `w × h`.
    pub fn mask_rows(w: usize, h: usize) -> usize {
        ((MASK_W as f64 * h as f64 / w.max(1) as f64).round() as usize).max(1)
    }
    /// A mask of the right shape for an image of `w × h` (nothing is sky).
    pub fn empty_mask(w: usize, h: usize) -> Mask {
        Mask::new(Self::mask_rows(w, h), MASK_W)
    }
    /// The mask has the shape for an image of `w × h`.
    pub fn fits(&self, w: usize, h: usize) -> bool {
        (self.mask.h, self.mask.w) == (Self::mask_rows(w, h), MASK_W)
    }
    /// A look changes something (and there is a mask to apply it through).
    pub fn used(&self) -> bool {
        self.base_used() || self.extra.iter().any(|l| l.used())
    }
    /// The sky or the foreground look changes something.
    pub fn base_used(&self) -> bool {
        !self.mask.is_empty() && (look_used(&self.sky) || look_used(&self.ground))
    }
    /// The extra masks made to the shape of the sky / foreground mask, when that
    /// has one (masks of another shape are replaced by empty ones).
    pub fn fit_extra(&mut self) {
        let (h, w) = (self.mask.h, self.mask.w);
        if self.mask.is_empty() {
            return;
        }
        for l in &mut self.extra {
            if (l.mask.h, l.mask.w) != (h, w) {
                l.mask = Mask::new(h, w);
            }
        }
    }
}

/// Only the look of `p`: white balance, light, curves, colour and detail (no
/// turning, cropping or stretch), for an image that already looks right.
pub fn look_part(p: &FinishParams) -> FinishParams {
    let d = FinishParams::default();
    FinishParams {
        wb: p.wb,
        temperature: p.temperature,
        tint: p.tint,
        exposure: p.exposure,
        contrast: p.contrast,
        highlights: p.highlights,
        midtones: p.midtones,
        shadows: p.shadows,
        whites: p.whites,
        blacks: p.blacks,
        texture: p.texture,
        clarity: p.clarity,
        dehaze: p.dehaze,
        curves: p.curves.clone(),
        saturation: p.saturation,
        vibrance: p.vibrance,
        mixer: p.mixer,
        noise: p.noise,
        color_noise: p.color_noise,
        star_reduce: p.star_reduce,
        sharpen: p.sharpen,
        sharpen_radius: p.sharpen_radius,
        ..d
    }
}

/// `look_part(p)` changes something.
pub fn look_used(p: &FinishParams) -> bool {
    look_part(p) != FinishParams::default()
}

/// Weight (from `mask`, 1 = full) for each pixel of an `out_w × out_h` image
/// that shows `geometry(src, p)` (resized to that size), for a source of `src_w × src_h`.
pub fn sky_weight(mask: &Gray, src_w: usize, src_h: usize, p: &FinishParams, out_w: usize, out_h: usize) -> Gray {
    let (gw, gh) = geometry_size(src_w, src_h, p);
    let (kx, ky) = (gw as f64 / out_w.max(1) as f64, gh as f64 / out_h.max(1) as f64);
    let (mx, my) = (mask.w as f64 / src_w.max(1) as f64, mask.h as f64 / src_h.max(1) as f64);
    let p = p.clone();
    Gray::from_fn(out_h, out_w, move |y, x| {
        let (sx, sy) = source_point(src_w, src_h, &p, (x as f64 + 0.5) * kx, (y as f64 + 0.5) * ky);
        crate::image::bilinear(mask, sy * my + 0.5, sx * mx + 0.5)
    })
}

/// The sky and foreground looks of `local` on `img` (a finished image, e.g. the
/// output of `process`), blended by the sky weight `wt` (from `sky_weight`).
/// `inside` (fisheye mode): where any look may apply (1) or none (0).
pub fn apply_local(img: &Img, local: &Local, wt: &Gray, scale: f64) -> Img {
    apply_local_in(img, local, wt, &[], None, scale)
}

/// As [`apply_local`], then the extra masks' looks, each by its weight in
/// `extra` (one per extra mask, from `sky_weight`; missing ones are skipped),
/// all limited to `inside` when given.
pub fn apply_local_in(img: &Img, local: &Local, wt: &Gray, extra: &[Option<Gray>], inside: Option<&Gray>, scale: f64) -> Img {
    let run = |q: &FinishParams| look_used(q).then(|| process(img, &look_part(q), scale, &mut Measured::default()));
    let mut out = if local.base_used() {
        let (sky, ground) = rayon::join(|| run(&local.sky), || run(&local.ground));
        let s = sky.as_ref().unwrap_or(img);
        let g = ground.as_ref().unwrap_or(img);
        Image::from_fn(img.h, img.w, |y, x| {
            let i = y * img.w + x;
            let t = wt.px[i].clamp(0.0, 1.0);
            let (a, b) = (s.px[i], g.px[i]);
            let v = [0, 1, 2].map(|k| a[k] * t + b[k] * (1.0 - t));
            match inside {
                Some(m) => {
                    let o = m.px[i].clamp(0.0, 1.0);
                    let c = img.px[i];
                    [0, 1, 2].map(|k| c[k] + (v[k] - c[k]) * o)
                }
                None => v,
            }
        })
    } else {
        img.clone()
    };
    // Masks 3 … 5, one after the other, each on the result so far.
    for (l, w) in local.extra.iter().zip(extra) {
        let Some(w) = w else { continue };
        if !l.used() {
            continue;
        }
        let done = process(&out, &look_part(&l.look), scale, &mut Measured::default());
        out = Image::from_fn(out.h, out.w, |y, x| {
            let i = y * out.w + x;
            let t = w.px[i].clamp(0.0, 1.0) * inside.map_or(1.0, |m| m.px[i].clamp(0.0, 1.0));
            let (a, b) = (done.px[i], out.px[i]);
            [0, 1, 2].map(|k| b[k] + (a[k] - b[k]) * t)
        });
    }
    out
}

/// `img` (the output of `geometry(src, p)`, `scale` × full size) with the looks
/// of `local` applied (in fisheye mode only inside the circle).
pub fn with_local(img: Img, src_w: usize, src_h: usize, p: &FinishParams, local: &Local, scale: f64) -> Img {
    if !local.used() {
        return img;
    }
    let wt = if local.base_used() { sky_weight(&local.mask.to_gray(), src_w, src_h, p, img.w, img.h) } else { Gray::new(img.h, img.w) };
    let extra: Vec<Option<Gray>> = local.extra.iter().map(|l| l.used().then(|| sky_weight(&l.mask.to_gray(), src_w, src_h, p, img.w, img.h))).collect();
    let inside = inside_weight(src_w, src_h, p, img.w, img.h);
    apply_local_in(&img, local, &wt, &extra, inside.as_ref(), scale)
}

/// Where the source point (sx, sy) lands in `geometry(src, p)` (pixel
/// coordinates): the inverse of [`source_point`] (both are rigid moves).
pub fn geometry_point(w: usize, h: usize, p: &FinishParams, sx: f64, sy: f64) -> (f64, f64) {
    let o = source_point(w, h, p, 0.0, 0.0);
    let a = source_point(w, h, p, 1.0, 0.0);
    let b = source_point(w, h, p, 0.0, 1.0);
    let (ax, ay, bx, by) = (a.0 - o.0, a.1 - o.1, b.0 - o.0, b.1 - o.1);
    let det = ax * by - bx * ay;
    if det.abs() < 1e-12 {
        return (sx, sy);
    }
    let (dx, dy) = (sx - o.0, sy - o.1);
    ((dx * by - bx * dy) / det, (ax * dy - dx * ay) / det)
}

/// Fisheye mode: 1 inside the image circle `p.fisheye`, 0 outside (a soft edge
/// of 1 % of the radius), for each pixel of an `out_w × out_h` image that shows
/// `geometry(src, p)`, for a source of `src_w × src_h`. None without the mode.
pub fn inside_weight(src_w: usize, src_h: usize, p: &FinishParams, out_w: usize, out_h: usize) -> Option<Gray> {
    let [cx, cy, r] = p.fisheye?;
    let (gw, gh) = geometry_size(src_w, src_h, p);
    let (kx, ky) = (gw as f64 / out_w.max(1) as f64, gh as f64 / out_h.max(1) as f64);
    let sw = src_w.max(1) as f64;
    let (cx, cy, r) = (cx * sw, cy * sw, (r * sw).max(1.0));
    let edge = (0.01 * r).max(0.75);
    let p = p.clone();
    Some(Gray::from_fn(out_h, out_w, move |y, x| {
        let (sx, sy) = source_point(src_w, src_h, &p, (x as f64 + 0.5) * kx, (y as f64 + 0.5) * ky);
        let d = ((sx - cx).powi(2) + (sy - cy).powi(2)).sqrt() - r;
        (0.5 - d / (2.0 * edge)).clamp(0.0, 1.0) as f32
    }))
}

/// The image circle of a circular fisheye (lit disc, dark corners): centre
/// (x, y) and radius, all as fractions of the image width. None when the corners
/// are not dark (not a circular fisheye).
pub fn fisheye_circle(img: &Img) -> Option<(f64, f64, f64)> {
    let long = img.w.max(img.h);
    let small = if long > 400 { resize(img, 400.0 / long as f64) } else { img.clone() };
    let l = blur(&small.luminance(), 1.5);
    let (w, h) = (l.w, l.h);
    if w < 8 || h < 8 {
        return None;
    }
    let patch = |x0: usize, y0: usize, pw: usize, ph: usize| -> f32 {
        crate::image::median_of((y0..y0 + ph).flat_map(|y| (x0..x0 + pw).map(move |x| (y, x))).map(|(y, x)| l.at(y, x)))
    };
    let (cw, ch) = ((w / 20).max(2), (h / 20).max(2));
    let corners = [patch(0, 0, cw, ch), patch(w - cw, 0, cw, ch), patch(0, h - ch, cw, ch), patch(w - cw, h - ch, cw, ch)];
    let corner = corners.iter().cloned().fold(f32::MIN, f32::max);
    let centre = patch(w * 2 / 5, h * 2 / 5, w / 5, h / 5);
    if centre <= corner * 2.0 + 1e-4 {
        return None;
    }
    let t = corner + 0.3 * (centre - corner);
    // The lit area's extent: columns and rows with at least a few lit pixels.
    let (mut cols, mut rows) = (vec![0usize; w], vec![0usize; h]);
    for (y, r) in rows.iter_mut().enumerate() {
        for (x, c) in cols.iter_mut().enumerate() {
            if l.at(y, x) > t {
                *c += 1;
                *r += 1;
            }
        }
    }
    let span = |v: &[usize], need: usize| -> Option<(usize, usize)> {
        let a = v.iter().position(|&c| c >= need)?;
        let b = v.len() - 1 - v.iter().rev().position(|&c| c >= need)?;
        Some((a, b + 1))
    };
    let (x0, x1) = span(&cols, (h / 50).max(2))?;
    let (y0, y1) = span(&rows, (w / 50).max(2))?;
    let (bw, bh) = ((x1 - x0) as f64, (y1 - y0) as f64);
    // A circle cut by the top and bottom edges: the width gives the radius, the frame's middle the height.
    let cy = if bh > 0.92 * bw { (y0 + y1) as f64 / 2.0 } else { h as f64 / 2.0 };
    let (cx, r) = ((x0 + x1) as f64 / 2.0, bw.max(bh) / 2.0);
    if r < 0.15 * w as f64 {
        return None;
    }
    Some((cx / w as f64, cy / w as f64, r / w as f64))
}

/// A mask (`rows × cols`, for a `w × h` image) that is 1 inside the circle at
/// (cx, cy) with radius r (fractions of the image width) and 0 outside, with a
/// soft edge `edge` × r wide (centred on the circle; 0 = sharp).
pub fn circle_mask(rows: usize, cols: usize, w: usize, h: usize, cx: f64, cy: f64, r: f64, edge: f64) -> Mask {
    let (w, h) = (w as f64, h as f64);
    let half = (edge * r * w / 2.0).max(1e-9);
    Mask::from_fn(rows, cols, |y, x| {
        let px = (x as f64 + 0.5) / cols as f64 * w;
        let py = (y as f64 + 0.5) / rows as f64 * h;
        let d = ((px - cx * w).powi(2) + (py - cy * w).powi(2)).sqrt() - r * w;
        let t = ((half - d) / (2.0 * half)).clamp(0.0, 1.0);
        (t * t * (3.0 - 2.0 * t)) as f32
    })
}
