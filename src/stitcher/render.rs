//! Projections, lens distortion, outlines, rendering (`compose`) and
//! multi-band blending.
//!
//! A viewing direction (X, Y, Z) of the reference camera (x right, y down, z
//! forward) maps to unit-free coordinates (a, b); the output pixel grid is
//! (u, v) = f·(a, b), so one unit ≈ one reference pixel near the centre.

use super::{inv, kmat, Pt, M3};
type V3 = nalgebra::Vector3<f64>;
use crate::image::{bilinear, blur, luminance, Bits, Gray, Image, Img, Mip, Px, Rgb, Sample};
use rayon::prelude::*;
use std::collections::HashMap;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Projection {
    Rectilinear,
    Cylindrical,
    Spherical,
    Mercator,
    Stereographic,
    TransverseCylindrical,
    TransverseMercator,
    Fisheye,
    FisheyeEquisolid,
    LittlePlanet,
    Tunnel,
    Orthographic,
    Hammer,
    Mollweide,
}

impl Projection {
    pub const ALL: [Projection; 14] = [
        Projection::Rectilinear,
        Projection::Cylindrical,
        Projection::Spherical,
        Projection::Mercator,
        Projection::Stereographic,
        Projection::TransverseCylindrical,
        Projection::TransverseMercator,
        Projection::Fisheye,
        Projection::FisheyeEquisolid,
        Projection::LittlePlanet,
        Projection::Tunnel,
        Projection::Orthographic,
        Projection::Hammer,
        Projection::Mollweide,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Projection::Rectilinear => "rectilinear",
            Projection::Cylindrical => "cylindrical",
            Projection::Spherical => "spherical",
            Projection::Mercator => "mercator",
            Projection::Stereographic => "stereographic",
            Projection::TransverseCylindrical => "transverse_cylindrical",
            Projection::TransverseMercator => "transverse_mercator",
            Projection::Fisheye => "fisheye",
            Projection::FisheyeEquisolid => "fisheye_equisolid",
            Projection::LittlePlanet => "little_planet",
            Projection::Tunnel => "tunnel",
            Projection::Orthographic => "orthographic",
            Projection::Hammer => "hammer",
            Projection::Mollweide => "mollweide",
        }
    }
    pub fn from_name(s: &str) -> Option<Projection> {
        Projection::ALL.iter().copied().find(|p| p.name() == s)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Blend {
    Smart,
    Feather,
    Seam,
    Average,
}

impl Blend {
    pub const ALL: [Blend; 4] = [Blend::Smart, Blend::Feather, Blend::Seam, Blend::Average];
    pub fn name(self) -> &'static str {
        match self {
            Blend::Smart => "smart",
            Blend::Feather => "feather",
            Blend::Seam => "seam",
            Blend::Average => "average",
        }
    }
    pub fn from_name(s: &str) -> Option<Blend> {
        Blend::ALL.iter().copied().find(|b| b.name() == s)
    }
}

/// Largest |a|, |b| each projection can show (keeps canvases finite).
pub fn proj_limits(p: Projection) -> (f64, f64) {
    use Projection::*;
    match p {
        Rectilinear => (4.0, 4.0),
        Cylindrical => (PI, 4.0),
        Spherical => (PI, PI / 2.0),
        Mercator => (PI, 3.0),
        TransverseCylindrical => (4.0, PI),
        TransverseMercator => (3.0, PI),
        Fisheye => (PI, PI),
        FisheyeEquisolid => (2.0, 2.0),
        Orthographic => (1.0, 1.0),
        Hammer | Mollweide => (2.0 * 2f64.sqrt(), 2f64.sqrt()),
        LittlePlanet | Tunnel => (8.0, 8.0),
        Stereographic => (4.0, 4.0),
    }
}

/// Stereographic projection of a direction around the +Z axis.
#[inline]
fn stereo(x: f64, y: f64, z: f64, zmin: f64) -> (f64, f64) {
    let n = (x * x + y * y + z * z).sqrt();
    if z / n <= zmin {
        return (f64::NAN, f64::NAN);
    }
    let k = 2.0 / (1.0 + z / n);
    (k * x / n, k * y / n)
}

/// Mollweide auxiliary angle θ with 2θ + sin 2θ = π sin φ (Newton's method).
#[inline]
fn mollweide_theta(phi: f64) -> f64 {
    if phi.abs() >= PI / 2.0 - 1e-9 {
        return (PI / 2.0).copysign(phi);
    }
    let mut th = phi;
    for _ in 0..30 {
        let d = (2.0 * th + (2.0 * th).sin() - PI * phi.sin()) / (2.0 + 2.0 * (2.0 * th).cos());
        th -= d;
        if d.abs() < 1e-10 {
            break;
        }
    }
    th
}

/// Direction → (a, b); NaN if the projection cannot show it.
#[inline]
pub fn proj_forward(p: Projection, x: f64, y: f64, z: f64) -> (f64, f64) {
    use Projection::*;
    let (a, b) = match p {
        Rectilinear => {
            if z <= 1e-9 {
                return (f64::NAN, f64::NAN);
            }
            (x / z, y / z)
        }
        Stereographic => stereo(x, y, z, -0.9),
        LittlePlanet => stereo(x, -z, y, -0.97), // nadir in the centre
        Tunnel => stereo(x, z, -y, -0.97),       // zenith in the centre
        Orthographic => {
            let n = (x * x + y * y + z * z).sqrt();
            if z <= 0.0 {
                return (f64::NAN, f64::NAN);
            }
            (x / n, y / n)
        }
        Fisheye | FisheyeEquisolid => {
            let n = (x * x + y * y + z * z).sqrt();
            let th = (z / n).clamp(-1.0, 1.0).acos();
            let r = if p == Fisheye { th } else { 2.0 * (th / 2.0).sin() };
            let q = x.hypot(y);
            if q < 1e-12 {
                (0.0, 0.0)
            } else {
                (r * x / q, r * y / q)
            }
        }
        TransverseCylindrical | TransverseMercator => {
            let b = y.atan2(z);
            let rho = y.hypot(z);
            (if p == TransverseCylindrical { x / rho } else { (x / rho).asinh() }, b)
        }
        Hammer | Mollweide => {
            let lam = x.atan2(z);
            let phi = y.atan2(x.hypot(z));
            if p == Hammer {
                let zz = (1.0 + phi.cos() * (lam / 2.0).cos()).sqrt();
                (2.0 * 2f64.sqrt() * phi.cos() * (lam / 2.0).sin() / zz, 2f64.sqrt() * phi.sin() / zz)
            } else {
                let th = mollweide_theta(phi);
                (2.0 * 2f64.sqrt() / PI * lam * th.cos(), 2f64.sqrt() * th.sin())
            }
        }
        _ => {
            let a = x.atan2(z);
            let rho = x.hypot(z);
            let b = match p {
                Cylindrical => y / rho,
                Spherical => y.atan2(rho),
                _ => (y / rho).asinh(),
            };
            (a, b)
        }
    };
    let (la, lb) = proj_limits(p);
    (a.clamp(-la, la), b.clamp(-lb, lb))
}

/// (a, b) → direction (X, Y, Z); None outside the projection's range.
#[inline]
pub fn proj_inverse(p: Projection, a: f64, b: f64) -> Option<(f64, f64, f64)> {
    use Projection::*;
    let (la, lb) = proj_limits(p);
    // Where the limits are the poles and the seam (cylindrical-type
    // projections), a point just beyond them (the last row of a canvas whose
    // size was rounded up) is the pole or the seam itself, not empty.
    let slack = if polar_axis(p).is_some() { 1.02 } else { 1.0 };
    if a.abs() > la * slack || b.abs() > lb * slack {
        return None;
    }
    let (a, b) = (a.clamp(-la, la), b.clamp(-lb, lb));
    Some(match p {
        Rectilinear => (a, b, 1.0),
        Stereographic | LittlePlanet | Tunnel => {
            let r2 = a * a + b * b;
            let (x, y, z) = (4.0 * a, 4.0 * b, 4.0 - r2);
            match p {
                Stereographic => (x, y, z),
                LittlePlanet => (x, z, -y),
                _ => (x, -z, y),
            }
        }
        Orthographic => {
            let r2 = a * a + b * b;
            if r2 > 1.0 {
                return None;
            }
            (a, b, (1.0 - r2).sqrt())
        }
        Fisheye | FisheyeEquisolid => {
            let r = a.hypot(b);
            if p == FisheyeEquisolid && r > 2.0 {
                return None;
            }
            let th = if p == Fisheye { r } else { 2.0 * (r / 2.0).asin() };
            if th > PI {
                return None;
            }
            if r < 1e-12 {
                return Some((0.0, 0.0, 1.0));
            }
            (th.sin() * a / r, th.sin() * b / r, th.cos())
        }
        TransverseCylindrical => (a, b.sin(), b.cos()),
        TransverseMercator => (a.sinh(), b.sin(), b.cos()),
        Hammer => {
            let z2 = 1.0 - (a / 4.0).powi(2) - (b / 2.0).powi(2);
            if z2 < 0.5 || a * a / 8.0 + b * b / 2.0 > 1.0 {
                return None;
            }
            let z = z2.sqrt();
            let lam = 2.0 * (z * a).atan2(2.0 * (2.0 * z2 - 1.0));
            let phi = (z * b).clamp(-1.0, 1.0).asin();
            (lam.sin() * phi.cos(), phi.sin(), lam.cos() * phi.cos())
        }
        Mollweide => {
            if b.abs() > 2f64.sqrt() {
                return None;
            }
            let th = (b / 2f64.sqrt()).asin();
            if th.cos().abs() < 1e-12 {
                return None;
            }
            let lam = PI * a / (2.0 * 2f64.sqrt() * th.cos());
            if lam.abs() > PI {
                return None;
            }
            let phi = ((2.0 * th + (2.0 * th).sin()) / PI).clamp(-1.0, 1.0).asin();
            (lam.sin() * phi.cos(), phi.sin(), lam.cos() * phi.cos())
        }
        Cylindrical => (a.sin(), b, a.cos()),
        _ => {
            let phi = if p == Spherical { b } else { b.sinh().atan() };
            (a.sin() * phi.cos(), phi.sin(), a.cos() * phi.cos())
        }
    })
}

// --------------------------------------------------------------------------
// Lens distortion (radial polynomial): observed = c + (ideal - c)·(1 + k1·r² + k2·r⁴),
// r in units of the camera focal length fc. k1 alone is barrel (< 0) or
// pincushion (> 0) distortion; k1 and k2 of opposite signs make the wavy
// "moustache" distortion of many wide-angle lenses.
// --------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    pub k1: f64,
    pub k2: f64,
    /// Focal length (px) that r is measured in.
    pub fc: f64,
}

impl Default for Lens {
    fn default() -> Self {
        Lens { k1: 0.0, k2: 0.0, fc: 1.0 }
    }
}

impl Lens {
    pub fn new(k1: f64, k2: f64, fc: f64) -> Self {
        Lens { k1, k2, fc }
    }
    pub fn is_none(&self) -> bool {
        self.k1 == 0.0 && self.k2 == 0.0
    }
    /// Observed radius ÷ ideal radius at ideal radius² `r2`.
    #[inline]
    pub fn scale(&self, r2: f64) -> f64 {
        1.0 + r2 * (self.k1 + self.k2 * r2)
    }
    /// Does the observed radius keep growing with the ideal one up to ideal radius
    /// `rmax` (in units of fc)? Else the photo would fold over itself.
    pub fn monotonic(&self, rmax: f64) -> bool {
        (0..=32).all(|k| {
            let r2 = (rmax * k as f64 / 32.0).powi(2);
            1.0 + 3.0 * self.k1 * r2 + 5.0 * self.k2 * r2 * r2 > 0.05
        })
    }
}

/// Ideal (distortion-free) pixel → observed pixel.
#[inline]
pub fn distort(x: f64, y: f64, c: Pt, lens: Lens) -> (f64, f64) {
    if lens.is_none() {
        return (x, y);
    }
    let fc = lens.fc;
    let (dx, dy) = ((x - c[0]) / fc, (y - c[1]) / fc);
    let s = lens.scale(dx * dx + dy * dy);
    (c[0] + dx * s * fc, c[1] + dy * s * fc)
}

/// Observed pixel → ideal pixel (inverse of `distort`).
#[inline]
pub fn undistort(x: f64, y: f64, c: Pt, lens: Lens) -> (f64, f64) {
    if lens.is_none() {
        return (x, y);
    }
    let fc = lens.fc;
    let (ox, oy) = ((x - c[0]) / fc, (y - c[1]) / fc);
    let rd = ox.hypot(oy);
    if rd < 1e-12 {
        return (x, y);
    }
    // Newton on r·(1 + k1 r² + k2 r⁴) = rd, from r = rd.
    let mut r = rd;
    for _ in 0..8 {
        let r2 = r * r;
        let fr = r * lens.scale(r2) - rd;
        let d = (1.0 + 3.0 * lens.k1 * r2 + 5.0 * lens.k2 * r2 * r2).max(0.05);
        let step = fr / d;
        r -= step;
        if step.abs() < 1e-12 {
            break;
        }
    }
    let k = r / rd;
    (c[0] + ox * k * fc, c[1] + oy * k * fc)
}

/// Outline of an h×w image placed by G (image → reference plane), in output
/// (u, v) coordinates: `n` points per edge, NaN where the projection cannot show it.
pub fn outline(g: &M3, h: usize, w: usize, p: Projection, f: f64, c: Pt, lens: Lens, n: usize) -> Vec<Pt> {
    let (wf, hf) = (w as f64, h as f64);
    let ci = [(wf + 1.0) / 2.0, (hf + 1.0) / 2.0];
    let lin = |a: f64, b: f64| (0..n).map(move |k| a + (b - a) * k as f64 / (n - 1).max(1) as f64);
    let mut pts: Vec<(f64, f64)> = Vec::with_capacity(4 * n);
    pts.extend(lin(1.0, wf).map(|x| (x, 1.0)));
    pts.extend(lin(1.0, hf).map(|y| (wf, y)));
    pts.extend(lin(wf, 1.0).map(|x| (x, hf)));
    pts.extend(lin(hf, 1.0).map(|y| (1.0, y)));
    let dirs: Vec<V3> = pts
        .into_iter()
        .map(|(x, y)| {
            let (ux, uy) = undistort(x, y, ci, lens);
            let q = g * nalgebra::Vector3::new(ux, uy, 1.0);
            V3::new((q[0] - c[0] * q[2]) / f, (q[1] - c[1] * q[2]) / f, q[2])
        })
        .collect();
    let mut out: Vec<Pt> = dirs.iter().map(|d| { let (a, b) = proj_forward(p, d[0], d[1], d[2]); [f * a, f * b] }).collect();
    // A photo around a pole of the projection (the zenith or nadir of a
    // spherical panorama, e.g. after the horizon was levelled): its edge goes
    // round the pole and crosses the seam behind, so the outline alone would
    // leave out the cap between its edge and the pole (no box reaches it: an
    // empty hole at the zenith). Close the outline over the pole, along the seam.
    if let Some(transverse) = polar_axis(p) {
        let shows = |d: V3| -> bool {
            let ip = inv(g) * (kmat(f, c) * d);
            if ip[2] <= 0.0 {
                return false;
            }
            let (ox, oy) = distort(ip[0] / ip[2], ip[1] / ip[2], ci, lens);
            (1.0..=wf).contains(&ox) && (1.0..=hf).contains(&oy)
        };
        // (azimuth around the polar axis, angle towards the pole) of a direction, and back.
        let polar = |d: &V3| -> (f64, f64) {
            let (x, y, z) = if transverse { (d[1], d[0], d[2]) } else { (d[0], d[1], d[2]) };
            (x.atan2(z), y.atan2(x.hypot(z)))
        };
        let dir = |lam: f64, phi: f64| -> V3 {
            let (a, b, z) = (phi.cos() * lam.sin(), phi.sin(), phi.cos() * lam.cos());
            if transverse { V3::new(b, a, z) } else { V3::new(a, b, z) }
        };
        for sgn in [-1.0f64, 1.0] {
            let pole = if transverse { V3::new(sgn, 0.0, 0.0) } else { V3::new(0.0, sgn, 0.0) };
            if !shows(pole) {
                continue;
            }
            let pol: Vec<(f64, f64)> = dirs.iter().map(&polar).collect();
            let m = pol.len();
            let Some(k) = (0..m).find(|&k| (pol[(k + 1) % m].0 - pol[k].0).abs() > PI) else { continue };
            let (a0, a1) = (pol[k].0.signum() * (PI - 1e-9), pol[(k + 1) % m].0.signum() * (PI - 1e-9));
            let phi_c = (pol[k].1 + pol[(k + 1) % m].1) / 2.0;
            let top = sgn * PI / 2.0;
            let steps = 12;
            let mut cap: Vec<Pt> = Vec::with_capacity(2 * steps + 2);
            for (lam, from, to) in [(a0, phi_c, top), (a1, top, phi_c)] {
                for t in 0..=steps {
                    let phi = from + (to - from) * t as f64 / steps as f64;
                    let d = dir(lam, phi);
                    let (a, b) = proj_forward(p, d[0], d[1], d[2]);
                    cap.push([f * a, f * b]);
                }
            }
            out.splice(k + 1..k + 1, cap);
            return out;
        }
    }
    // A photo across the seam (straight behind): its outline goes on at the other
    // side, and its points nearest to the seam may be degrees away from it. Take
    // it up to the seam on both sides, or the strip between would stay empty.
    if let Some(transverse) = polar_axis(p) {
        let az = |d: &V3| if transverse { d[1].atan2(d[2]) } else { d[0].atan2(d[2]) };
        let m = dirs.len();
        for k in (0..m).rev() {
            let (d, e) = (&dirs[k], &dirs[(k + 1) % m]);
            let (la, lb) = (az(d), az(e));
            if (la - lb).abs() <= PI {
                continue;
            }
            // where the edge crosses it: as far along as its azimuth has come
            let (ga, gb) = (PI - la.abs(), PI - lb.abs());
            let q = d.normalize() + (e.normalize() - d.normalize()) * if ga + gb > 0.0 { ga / (ga + gb) } else { 0.5 };
            let at = |lam: f64| -> Pt {
                let r = if transverse { q[1].hypot(q[2]) } else { q[0].hypot(q[2]) };
                let (s, c) = lam.sin_cos();
                let (a, b) = if transverse { proj_forward(p, q[0], r * s, r * c) } else { proj_forward(p, r * s, q[1], r * c) };
                [f * a, f * b]
            };
            let end = PI - 1e-9;
            out.splice(k + 1..k + 1, [at(la.signum() * end), at(lb.signum() * end)]);
        }
    }
    out
}

/// The axis whose poles a projection spreads into a line (the zenith and
/// nadir of cylindrical-type projections; the sides for the transverse ones):
/// Some(transverse), or None.
fn polar_axis(p: Projection) -> Option<bool> {
    use Projection::*;
    match p {
        Cylindrical | Spherical | Mercator | Hammer | Mollweide => Some(false),
        TransverseCylindrical | TransverseMercator => Some(true),
        _ => None,
    }
}

/// Bounding box (umin, umax, vmin, vmax) of outlines.
pub fn bounds(outlines: &[Vec<Pt>]) -> (f64, f64, f64, f64) {
    let mut any = false;
    let (mut u0, mut u1, mut v0, mut v1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for o in outlines {
        for p in o {
            if p[0].is_finite() && p[1].is_finite() {
                any = true;
                u0 = u0.min(p[0]);
                u1 = u1.max(p[0]);
                v0 = v0.min(p[1]);
                v1 = v1.max(p[1]);
            }
        }
    }
    if !any {
        return (-1.0, 1.0, -1.0, 1.0);
    }
    (u0.floor(), u1.ceil(), v0.floor(), v1.ceil())
}

// --------------------------------------------------------------------------
// Rendering
// --------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ComposeParams {
    pub scale: f64,
    pub projection: Projection,
    pub f: f64,
    pub c: Pt,
    pub blend: Blend,
    /// Lens distortion of each image (indexed like the images; missing = none).
    pub lenses: Vec<Lens>,
    /// Feathering weight = (distance to the border)^sharpness.
    pub sharpness: f64,
    /// Relative brightness difference above which `Smart` treats photos as disagreeing.
    pub deghost: f64,
    /// Smart blending: pyramid levels (None = from the output size). Set when
    /// rendering in bands, so every band blends alike.
    pub levels: Option<usize>,
    /// Night sky: the stars of each photo turned back to one moment (see `SkyAlign`).
    pub sky: Option<std::sync::Arc<SkyAlign>>,
    /// Source masks (indexed like the images; see `mask_raster`): where a photo's
    /// mask is 1, only that photo is used; its soft edge fades the others out.
    pub force: Option<std::sync::Arc<Vec<Option<std::sync::Arc<Gray>>>>>,
    /// The photos' vignetting, taken out (see `vignette`; zeros: none).
    pub vignette: [f64; 3],
    /// Each rendered photo's share of it (1 = as `vignette`, 0 = none; missing: 1).
    pub vignette_k: Vec<f64>,
    /// Each rendered photo's own gradient, taken out (see `vignette::ln_tilt`; missing: none).
    pub tilts: Vec<[f64; 2]>,
    /// Where each rendered photo gives way to the others (its removed trails,
    /// see `trails::avoid_raster`, over its full size); missing: nowhere.
    pub avoid: Vec<Option<std::sync::Arc<Gray>>>,
    /// Each rendered photo's colour factors (red, green, blue; see `even_out`);
    /// missing: none.
    pub tints: Vec<[f32; 3]>,
}

/// A dab of a source mask: a disc in the photo's own pixels (1-based), adding
/// to the mask or erasing from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaskDab {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub erase: bool,
}

/// Cells on the long side of a source mask's raster.
const MASK_CELLS: usize = 256;

/// A photo's source mask (h × w px) as a soft raster, 1 where the photo must be
/// used, or None when nothing is painted. Dabs apply in order.
pub fn mask_raster(dabs: &[MaskDab], h: usize, w: usize) -> Option<Gray> {
    if !dabs.iter().any(|d| !d.erase) || h == 0 || w == 0 {
        return None;
    }
    let k = MASK_CELLS as f64 / h.max(w) as f64;
    let (mh, mw) = (((h as f64 * k).round() as usize).max(1), ((w as f64 * k).round() as usize).max(1));
    let mut m = Gray::new(mh, mw);
    for d in dabs {
        // Cell (cx, cy) has its centre at pixel ((cx + 0.5) / k + 0.5, …).
        let (cx, cy, r) = ((d.x - 0.5) * k - 0.5, (d.y - 0.5) * k - 0.5, (d.r * k).max(0.5));
        let (x0, x1) = ((cx - r).floor().max(0.0) as usize, ((cx + r).ceil().max(0.0) as usize).min(mw - 1));
        let (y0, y1) = ((cy - r).floor().max(0.0) as usize, ((cy + r).ceil().max(0.0) as usize).min(mh - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                if (x as f64 - cx).powi(2) + (y as f64 - cy).powi(2) <= r * r {
                    m.px[y * mw + x] = if d.erase { 0.0 } else { 1.0 };
                }
            }
        }
    }
    if m.px.iter().all(|&v| v == 0.0) {
        return None;
    }
    Some(blur(&m, 1.5))
}

/// The pixel (1-based, in the photo as it is, with its lens distortion) of a
/// photo of `size` (h, w) placed by `g` that shows output point (u, v), or None.
pub fn uv_to_pixel(g: &M3, size: (usize, usize), proj: Projection, f: f64, c: Pt, lens: Lens, u: f64, v: f64) -> Option<Pt> {
    let (xx, yy, zz) = proj_inverse(proj, u / f, v / f)?;
    let m = inv(g) * kmat(f, c);
    let sw = m[(2, 0)] * xx + m[(2, 1)] * yy + m[(2, 2)] * zz;
    if sw <= 0.0 {
        return None;
    }
    let (ix, iy) = ((m[(0, 0)] * xx + m[(0, 1)] * yy + m[(0, 2)] * zz) / sw, (m[(1, 0)] * xx + m[(1, 1)] * yy + m[(1, 2)] * zz) / sw);
    let (h, w) = size;
    let ci = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let (ox, oy) = distort(ix, iy, ci, lens);
    (1.0 <= ox && ox <= w as f64 && 1.0 <= oy && oy <= h as f64).then_some([ox, oy])
}

/// Which photo the source masks ask for at every output pixel of `box_` at
/// `p.scale` (0: none, else index + 1) and how strongly (0…1), as (w, h,
/// photo, strength). None without masks.
pub fn source_map(g: &[M3], sizes: &[(usize, usize)], box_: (f64, f64, f64, f64), p: &ComposeParams) -> Option<(usize, usize, Vec<i32>, Vec<f32>)> {
    let force = p.force.as_ref().filter(|f| f.iter().any(|m| m.is_some()))?;
    let (umin, umax, vmin, vmax) = box_;
    let wc = (((umax - umin + 1.0) * p.scale).round() as usize).max(1);
    let hc = (((vmax - vmin + 1.0) * p.scale).round() as usize).max(1);
    let mut fi = vec![0i32; hc * wc];
    let mut fm = vec![0f32; hc * wc];
    let k = kmat(p.f, p.c);
    for (i, m) in force.iter().enumerate() {
        let (Some(m), Some(gi), Some(&(h, w))) = (m, g.get(i), sizes.get(i)) else { continue };
        let ms = inv(gi) * k;
        let o = outline(gi, h, w, p.projection, p.f, p.c, p.lens(i), 24);
        let Some((x0, x1, y0, y1)) = outline_box(&o, umin, vmin, p.scale, wc, hc) else { continue };
        let ci = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
        let lens = p.lens(i);
        let (kh, kw) = (m.h as f64 / h as f64, m.w as f64 / w as f64);
        fi.par_chunks_mut(wc).zip(fm.par_chunks_mut(wc)).enumerate().skip(y0 - 1).take(y1 - y0 + 1).for_each(|(y, (irow, mrow))| {
            for x in x0..=x1 {
                let Some((xx, yy, zz)) = proj_inverse(p.projection, ((x as f64 - 0.5) / p.scale + umin - 0.5) / p.f, ((y as f64 + 0.5) / p.scale + vmin - 0.5) / p.f) else { continue };
                let sw = ms[(2, 0)] * xx + ms[(2, 1)] * yy + ms[(2, 2)] * zz;
                if sw <= 0.0 {
                    continue;
                }
                let (ix, iy) = ((ms[(0, 0)] * xx + ms[(0, 1)] * yy + ms[(0, 2)] * zz) / sw, (ms[(1, 0)] * xx + ms[(1, 1)] * yy + ms[(1, 2)] * zz) / sw);
                let (ox, oy) = distort(ix, iy, ci, lens);
                if !(1.0 <= ox && ox <= w as f64 && 1.0 <= oy && oy <= h as f64) {
                    continue;
                }
                let v = bilinear(m, (oy - 0.5) * kh + 0.5, (ox - 0.5) * kw + 0.5);
                if v > mrow[x - 1] {
                    mrow[x - 1] = v;
                    irow[x - 1] = (i + 1) as i32;
                }
            }
        });
    }
    Some((wc, hc, fi, fm))
}

/// How much the saved panorama enlarges the photos: where each point of it
/// comes from the photo it is nearest the centre of, output pixels per pixel
/// of the camera (`native`: camera ÷ loaded size of each photo) in the
/// direction stretched most. Returns the largest (but for 1 % of the
/// points), and the share of the panorama enlarged over 1.25×. On a grid of about 96 × 64 points.
pub fn enlargement(g: &[M3], sizes: &[(usize, usize)], native: &[f64], box_: (f64, f64, f64, f64), p: &ComposeParams) -> Option<(f64, f64)> {
    let (umin, umax, vmin, vmax) = box_;
    let wc = ((umax - umin + 1.0) * p.scale).max(1.0);
    let hc = ((vmax - vmin + 1.0) * p.scale).max(1.0);
    let k = kmat(p.f, p.c);
    let ms: Vec<M3> = g.iter().map(|gi| inv(gi) * k).collect();
    let src = |i: usize, x: f64, y: f64| -> Option<(f64, f64)> {
        let (xx, yy, zz) = proj_inverse(p.projection, ((x - 0.5) / p.scale + umin - 0.5) / p.f, ((y - 0.5) / p.scale + vmin - 0.5) / p.f)?;
        let m = &ms[i];
        let sw = m[(2, 0)] * xx + m[(2, 1)] * yy + m[(2, 2)] * zz;
        if sw <= 0.0 {
            return None;
        }
        let (ix, iy) = ((m[(0, 0)] * xx + m[(0, 1)] * yy + m[(0, 2)] * zz) / sw, (m[(1, 0)] * xx + m[(1, 1)] * yy + m[(1, 2)] * zz) / sw);
        let (h, w) = sizes[i];
        Some(distort(ix, iy, [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0], p.lens(i)))
    };
    let (nx, ny) = (96usize, 64usize);
    let pts: Vec<f64> = (0..nx * ny)
        .into_par_iter()
        .filter_map(|q| {
            let (x, y) = (1.0 + (q % nx) as f64 * (wc - 1.0) / (nx - 1) as f64, 1.0 + (q / nx) as f64 * (hc - 1.0) / (ny - 1) as f64);
            // The photo this point is most central in.
            let (i, (a, b)) = (0..ms.len().min(sizes.len()))
                .filter_map(|i| {
                    let (a, b) = src(i, x, y)?;
                    let (h, w) = sizes[i];
                    (1.0 <= a && a <= w as f64 && 1.0 <= b && b <= h as f64).then(|| (i, (a, b), ((a - (w as f64 + 1.0) / 2.0) / w as f64).abs().max(((b - (h as f64 + 1.0) / 2.0) / h as f64).abs())))
                })
                .min_by(|p, q| p.2.total_cmp(&q.2))
                .map(|(i, ab, _)| (i, ab))?;
            let (ax, bx) = src(i, x + 1.0, y)?;
            let (ay, by) = src(i, x, y + 1.0)?;
            let fx = (ax - a).hypot(bx - b);
            let fy = (ay - a).hypot(by - b);
            let n = native.get(i).copied().unwrap_or(1.0).max(1e-9);
            let e = 1.0 / (fx.min(fy).max(1e-9) * n);
            e.is_finite().then_some(e)
        })
        .collect();
    if pts.is_empty() {
        return None;
    }
    let share = pts.iter().filter(|&&e| e > 1.25).count() as f64 / pts.len() as f64;
    // The most but for a few points (a projection's pole stretches without end).
    let mut pts = pts;
    pts.sort_by(f64::total_cmp);
    Some((pts[(pts.len() * 99 / 100).min(pts.len() - 1)], share))
}

/// The sky turns while a panorama is shot, so the stars of frames taken
/// minutes apart do not meet. For each photo (indexed like the images):
/// `g`: its transform with the sky turned back to the common moment (None:
/// leave it), `maps`: where it shows open sky and its smooth background.
/// Where both the turned-back and the photo's own position show open sky,
/// the detail (the stars) comes from the turned-back position and the
/// background (glow, gradients: they stay with the ground) from its own.
#[derive(Debug, Default)]
pub struct SkyAlign {
    pub g: Vec<Option<M3>>,
    pub maps: Vec<Option<std::sync::Arc<SkyMap>>>,
}

/// A photo's open sky (true) and its background, both at reduced resolution.
#[derive(Debug)]
pub struct SkyMap {
    pub open: Bits,
    pub bg: Img,
}

impl ComposeParams {
    /// The lens distortion of image i.
    pub fn lens(&self, i: usize) -> Lens {
        self.lenses.get(i).copied().unwrap_or_default()
    }
}

impl Default for ComposeParams {
    fn default() -> Self {
        Self { scale: 1.0, projection: Projection::Rectilinear, f: 1000.0, c: [0.0, 0.0], blend: Blend::Feather, lenses: Vec::new(), sharpness: 1.0, deghost: 0.12, levels: None, sky: None, force: None, vignette: [0.0; 3], vignette_k: Vec::new(), tilts: Vec::new(), avoid: Vec::new(), tints: Vec::new() }
    }
}

/// Output pixel centre px (1-based) ↔ u = (px-0.5)/scale + umin - 0.5.
struct Sampler<'a, S: Sample> {
    imgs: &'a [&'a S],
    ms: Vec<M3>,
    /// Direction → pixel with the sky turned back, and the sky map (see `SkyAlign`).
    sky: Vec<Option<(M3, std::sync::Arc<SkyMap>)>>,
    sizes: &'a [(usize, usize)],
    scales: &'a [f64],
    gains: &'a [f64],
    rlim2: Vec<f64>,
    p: &'a ComposeParams,
    umin: f64,
    vmin: f64,
    /// Per image (with averaged levels): how far the output shrinks it, as a grid.
    lod: Vec<Option<LodGrid>>,
    /// Output pixels (canvas width `wc`) where some photo shows open sky with
    /// the stars turned to the common moment: there no photo's sample placed as
    /// ground is used, or its stars, where they were at its own moment, would
    /// show twice (empty: no turning sky).
    sky_here: Vec<bool>,
    wc: usize,
}

/// log2 of how many photo pixels one output pixel covers (across), on a coarse
/// grid of output pixels; NaN where the photo is not seen.
struct LodGrid {
    x0: f64,
    y0: f64,
    nx: usize,
    ny: usize,
    v: Vec<f32>,
}

/// Output pixels between the points of a `LodGrid` (the shrinking changes slowly).
const LOD_STEP: f64 = 16.0;

impl LodGrid {
    /// Bilinear between the grid points around (x, y); 0 where nothing is known.
    #[inline]
    fn at(&self, x: f64, y: f64) -> f32 {
        let gx = ((x - self.x0) / LOD_STEP).clamp(0.0, (self.nx - 1) as f64);
        let gy = ((y - self.y0) / LOD_STEP).clamp(0.0, (self.ny - 1) as f64);
        let (ix, iy) = ((gx as usize).min(self.nx.saturating_sub(2)), (gy as usize).min(self.ny.saturating_sub(2)));
        let (ix1, iy1) = ((ix + 1).min(self.nx - 1), (iy + 1).min(self.ny - 1));
        let (tx, ty) = ((gx - ix as f64) as f32, (gy - iy as f64) as f32);
        let c = [(iy, ix, (1.0 - tx) * (1.0 - ty)), (iy, ix1, tx * (1.0 - ty)), (iy1, ix, (1.0 - tx) * ty), (iy1, ix1, tx * ty)];
        let (mut sum, mut wsum, mut max) = (0f32, 0f32, 0f32);
        for (r, q, w) in c {
            let v = self.v[r * self.nx + q];
            if v.is_finite() {
                sum += v * w;
                wsum += w;
                max = max.max(v);
            }
        }
        if wsum > 0.5 {
            sum / wsum
        } else {
            max
        }
    }
}

impl<S: Sample> Sampler<'_, S> {
    /// Where output pixel (x, y) (1-based) samples photo i: 1-based pixel
    /// position in `imgs[i]` (as placed by the ground; the turning sky only shifts it).
    fn src_px(&self, i: usize, x: f64, y: f64) -> Option<(f64, f64)> {
        let p = self.p;
        let (xx, yy, zz) = proj_inverse(p.projection, ((x - 0.5) / p.scale + self.umin - 0.5) / p.f, ((y - 0.5) / p.scale + self.vmin - 0.5) / p.f)?;
        let m = &self.ms[i];
        let sw = m[(2, 0)] * xx + m[(2, 1)] * yy + m[(2, 2)] * zz;
        if sw <= 0.0 {
            return None;
        }
        let (ix, iy) = ((m[(0, 0)] * xx + m[(0, 1)] * yy + m[(0, 2)] * zz) / sw, (m[(1, 0)] * xx + m[(1, 1)] * yy + m[(1, 2)] * zz) / sw);
        let (h, w) = self.sizes[i];
        let ci = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
        let (ox, oy) = distort(ix, iy, ci, p.lens(i));
        let s = self.scales[i];
        Some(((ox - 0.5) * s + 0.5, (oy - 0.5) * s + 0.5))
    }

    /// log2 of the photo pixels one output pixel at (x, y) covers (the larger
    /// of the two directions, so nothing aliases), or None outside the photo.
    fn lod_at(&self, i: usize, x: f64, y: f64) -> Option<f32> {
        let (h, w) = self.imgs[i].dims();
        let (a, b) = self.src_px(i, x, y)?;
        if !(a > -0.5 * w as f64 && a < 1.5 * w as f64 && b > -0.5 * h as f64 && b < 1.5 * h as f64) {
            return None;
        }
        let (ax, bx) = self.src_px(i, x + 1.0, y).or_else(|| self.src_px(i, x - 1.0, y).map(|(u, v)| (2.0 * a - u, 2.0 * b - v)))?;
        let (ay, by) = self.src_px(i, x, y + 1.0).or_else(|| self.src_px(i, x, y - 1.0).map(|(u, v)| (2.0 * a - u, 2.0 * b - v)))?;
        let fx = ((ax - a).powi(2) + (bx - b).powi(2)).sqrt();
        let fy = ((ay - a).powi(2) + (by - b).powi(2)).sqrt();
        let f = fx.max(fy);
        f.is_finite().then(|| f.max(1e-9).log2() as f32)
    }

    /// The `LodGrid` of photo i over the output pixels (x0..=x1, y0..=y1).
    fn lod_grid(&self, i: usize, (x0, x1, y0, y1): (usize, usize, usize, usize), step: f64) -> LodGrid {
        let nx = ((x1 - x0) as f64 / step).ceil() as usize + 1;
        let ny = ((y1 - y0) as f64 / step).ceil() as usize + 1;
        let v: Vec<f32> = (0..nx * ny).into_par_iter().map(|k| self.lod_at(i, x0 as f64 + (k % nx) as f64 * step, y0 as f64 + (k / nx) as f64 * step).unwrap_or(f32::NAN)).collect();
        LodGrid { x0: x0 as f64, y0: y0 as f64, nx, ny, v }
    }

    /// Whether photo i shows output pixel (x, y) as open sky with its stars
    /// turned to the common moment (see `sky_here`).
    fn turned_sky(&self, i: usize, x: f64, y: f64) -> bool {
        self.sky[i].is_some() && self.place(i, x, y).is_some_and(|(_, shift)| shift.is_some())
    }

    /// The photo pixel (distortion-free, full size) that shows output pixel
    /// (x, y), and the background shift when the stars were turned; None
    /// outside the photo.
    #[inline]
    fn place(&self, i: usize, x: f64, y: f64) -> Option<((f64, f64), Option<[f32; 3]>)> {
        let p = self.p;
        let (xx, yy, zz) = proj_inverse(p.projection, ((x - 0.5) / p.scale + self.umin - 0.5) / p.f, ((y - 0.5) / p.scale + self.vmin - 0.5) / p.f)?;
        let (h, w) = self.sizes[i];
        let ci = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
        let lens = p.lens(i);
        let at = |m: &M3| -> Option<(f64, f64)> {
            let sw = m[(2, 0)] * xx + m[(2, 1)] * yy + m[(2, 2)] * zz;
            if sw <= 0.0 {
                return None; // behind this camera
            }
            Some(((m[(0, 0)] * xx + m[(0, 1)] * yy + m[(0, 2)] * zz) / sw, (m[(1, 0)] * xx + m[(1, 1)] * yy + m[(1, 2)] * zz) / sw))
        };
        let ground = at(&self.ms[i]);
        // The stars where they were at the common moment, if this photo shows open
        // sky there and at its own position (else the ground decides).
        let sky = self.sky[i].as_ref().and_then(|(ms, map)| {
            let open = |(x, y): (f64, f64)| {
                let (ox, oy) = distort(x, y, ci, lens);
                let m = &map.open;
                let (my, mx) = ((oy - 0.5) / h as f64 * m.h as f64, (ox - 0.5) / w as f64 * m.w as f64);
                my >= 0.0 && mx >= 0.0 && (my as usize) < m.h && (mx as usize) < m.w && m.at(my as usize, mx as usize)
            };
            let q = at(ms)?;
            let g0 = ground?;
            if !(open(q) && open(g0)) {
                return None;
            }
            // background at its own position minus that at the turned-back one
            let bg = |(x, y): (f64, f64)| {
                let (ox, oy) = distort(x, y, ci, lens);
                bilinear(&map.bg, (oy - 0.5) / h as f64 * map.bg.h as f64 + 0.5, (ox - 0.5) / w as f64 * map.bg.w as f64 + 0.5)
            };
            let (b0, b1) = (bg(g0), bg(q));
            Some((q, [b0[0] - b1[0], b0[1] - b1[1], b0[2] - b1[2]]))
        });
        let ((ix, iy), shift) = match sky {
            Some((q, d)) => (q, Some(d)),
            None => (ground?, None),
        };
        if ((ix - ci[0]).powi(2) + (iy - ci[1]).powi(2)) / lens.fc.powi(2) > self.rlim2[i] {
            return None;
        }
        let (ox, oy) = distort(ix, iy, ci, lens);
        if !(1.0 <= ox && ox <= w as f64 && 1.0 <= oy && oy <= h as f64) {
            return None;
        }
        Some(((ix, iy), shift))
    }

    /// Colour, blending weight and distance from the border (full-resolution px)
    /// of image i at output pixel (x, y) (1-based), or None.
    #[inline]
    fn sample(&self, i: usize, x: f64, y: f64) -> Option<(Rgb, f32, f64)> {
        let p = self.p;
        let ((ix, iy), shift) = self.place(i, x, y)?;
        // Placed as ground where another photo shows the turned sky: left out.
        if shift.is_none() && !self.sky_here.is_empty() {
            let (cx, cy) = (x.round() as usize, y.round() as usize);
            if cx >= 1 && cy >= 1 && self.sky_here.get((cy - 1) * self.wc + cx - 1).copied().unwrap_or(false) {
                return None;
            }
        }
        let (h, w) = self.sizes[i];
        let ci = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
        let lens = p.lens(i);
        let (ox, oy) = distort(ix, iy, ci, lens);
        // Feathering: weight grows with distance from the image border.
        let dist = ox.min(w as f64 - ox + 1.0).min(oy).min(h as f64 - oy + 1.0);
        let mut wt = if p.blend == Blend::Average { 1.0f32 } else { (dist as f32 / 100.0).powf(p.sharpness as f32) };
        // On a removed trail: the other photos first (alone, it is still used: painted over).
        if let Some(Some(av)) = p.avoid.get(i) {
            let a = bilinear(av, (oy - 0.5) * av.h as f64 / h as f64 + 0.5, (ox - 0.5) * av.w as f64 / w as f64 + 0.5);
            wt *= 1.0 - 0.999 * a.clamp(0.0, 1.0);
        }
        let s = self.scales[i];
        let mut col = match &self.lod[i] {
            Some(gr) => self.imgs[i].sample_lod((oy - 0.5) * s + 0.5, (ox - 0.5) * s + 0.5, gr.at(x, y)),
            None => self.imgs[i].sample_at((oy - 0.5) * s + 0.5, (ox - 0.5) * s + 0.5),
        };
        if let Some(d) = shift {
            col = [(col[0] + d[0]).max(0.0), (col[1] + d[1]).max(0.0), (col[2] + d[2]).max(0.0)];
        }
        let k = p.vignette_k.get(i).copied().unwrap_or(1.0);
        let mut v = if p.vignette == [0.0; 3] || k == 0.0 { 1.0 } else { (-k * super::vignette::ln_falloff(&p.vignette, super::vignette::radius2(ox, oy, h, w))).exp() };
        if let Some(&t) = p.tilts.get(i).filter(|t| **t != [0.0; 2]) {
            v *= (-super::vignette::ln_tilt(t, ox, oy, h, w)).exp();
        }
        let mut col = col.scale((self.gains[i] * v) as f32);
        if let Some(t) = p.tints.get(i) {
            col = [col[0] * t[0], col[1] * t[1], col[2] * t[2]];
        }
        Some((col, wt, dist))
    }
}

fn tocanvas(u: f64, v: f64, umin: f64, vmin: f64, scale: f64) -> (f64, f64) {
    ((u - umin + 0.5) * scale + 0.5, (v - vmin + 0.5) * scale + 0.5)
}

/// Pixel box (x0, x1, y0, y1; 1-based inclusive) of an outline on the canvas, or None.
fn outline_box(o: &[Pt], umin: f64, vmin: f64, scale: f64, wc: usize, hc: usize) -> Option<(usize, usize, usize, usize)> {
    let cs: Vec<(f64, f64)> = o.iter().filter(|p| p[0].is_finite() && p[1].is_finite()).map(|p| tocanvas(p[0], p[1], umin, vmin, scale)).collect();
    if cs.is_empty() {
        return None;
    }
    let fmin = |f: &dyn Fn(&(f64, f64)) -> f64| cs.iter().map(f).fold(f64::MAX, f64::min);
    let fmax = |f: &dyn Fn(&(f64, f64)) -> f64| cs.iter().map(f).fold(f64::MIN, f64::max);
    let x0 = (fmin(&|p| p.0).floor() as i64).clamp(1, wc as i64) as usize;
    let x1 = (fmax(&|p| p.0).ceil() as i64).clamp(1, wc as i64) as usize;
    let y0 = (fmin(&|p| p.1).floor() as i64).clamp(1, hc as i64) as usize;
    let y1 = (fmax(&|p| p.1).ceil() as i64).clamp(1, hc as i64) as usize;
    Some((x0, x1, y0, y1))
}

/// Render images into the output box (umin, umax, vmin, vmax) at `p.scale`.
/// - `g[i]`: maps (distortion-free) full-resolution pixels of image i into the reference plane
/// - `imgs[i]`: the pixels to sample, which may be image i resized by `scales[i]`; `sizes[i]` the full size (h, w)
/// - `coverage`: also return the mask of the output pixels any photo covers
///
/// Where the output shrinks a photo, it is averaged down first (see [`Mip`]),
/// not point-sampled: a smaller panorama gets the lower noise it should.
#[allow(clippy::too_many_arguments)]
pub fn compose<S: Sample>(imgs: &[&S], g: &[M3], box_: (f64, f64, f64, f64), p: &ComposeParams, gains: &[f64], scales: &[f64], sizes: &[(usize, usize)], coverage: bool) -> (Img, Option<Bits>) {
    let mips = mipped(imgs, g, box_, p, gains, scales, sizes);
    let refs: Vec<&Mip<S>> = mips.iter().collect();
    compose_raw(&refs, g, box_, p, gains, scales, sizes, coverage)
}

/// `compose` for a view that should show something soon: with Smart
/// blending, a quick feathered render first goes to `first`, then (if it
/// returns true) the full one is made and returned; the averaged levels are
/// made once for both. None when `first` stopped it.
#[allow(clippy::too_many_arguments)]
pub fn compose_quick_first<S: Sample>(imgs: &[&S], g: &[M3], box_: (f64, f64, f64, f64), p: &ComposeParams, gains: &[f64], scales: &[f64], sizes: &[(usize, usize)], first: &mut dyn FnMut(Img) -> bool) -> Option<Img> {
    let mips = mipped(imgs, g, box_, p, gains, scales, sizes);
    let refs: Vec<&Mip<S>> = mips.iter().collect();
    if p.blend == Blend::Smart {
        let quick = ComposeParams { blend: Blend::Feather, ..p.clone() };
        if !first(compose_raw(&refs, g, box_, &quick, gains, scales, sizes, false).0) {
            return None;
        }
    }
    Some(compose_raw(&refs, g, box_, p, gains, scales, sizes, false).0)
}

/// `imgs` with as many averaged levels as the output (`box_` at `p.scale`)
/// shrinks each of them by (none where it is not shrunk).
#[allow(clippy::too_many_arguments)]
fn mipped<'a, S: Sample>(imgs: &[&'a S], g: &[M3], box_: (f64, f64, f64, f64), p: &ComposeParams, gains: &[f64], scales: &[f64], sizes: &[(usize, usize)]) -> Vec<Mip<'a, S>> {
    let (s, wc, hc) = sampler(imgs, g, box_, p, gains, scales, sizes);
    let need: Vec<usize> = (0..imgs.len())
        .map(|i| {
            let o = outline(&g[i], sizes[i].0, sizes[i].1, p.projection, p.f, p.c, p.lens(i), 24);
            let Some(bx) = outline_box(&o, s.umin, s.vmin, p.scale, wc, hc) else { return 0 };
            let gr = s.lod_grid(i, bx, 32.0);
            let max = gr.v.iter().copied().filter(|v| v.is_finite()).fold(0f32, f32::max);
            // A little shrinking (up to ~1.2×) costs nothing worth averaging for.
            if max > 0.25 {
                (max.ceil() as usize).min(12)
            } else {
                0
            }
        })
        .collect();
    imgs.par_iter().zip(need.par_iter()).map(|(im, &n)| Mip::new(*im, n)).collect()
}

/// The sampler of `compose` (without the shrinking grids), and the output size.
#[allow(clippy::too_many_arguments)]
fn sampler<'a, S: Sample>(imgs: &'a [&'a S], g: &[M3], box_: (f64, f64, f64, f64), p: &'a ComposeParams, gains: &'a [f64], scales: &'a [f64], sizes: &'a [(usize, usize)]) -> (Sampler<'a, S>, usize, usize) {
    let (umin, umax, vmin, vmax) = box_;
    let wc = (((umax - umin + 1.0) * p.scale).round() as usize).max(1);
    let hc = (((vmax - vmin + 1.0) * p.scale).round() as usize).max(1);
    let k = kmat(p.f, p.c);
    let ms: Vec<M3> = g.iter().map(|gi| inv(gi) * k).collect(); // direction → ideal full-res pixel
    // Lens distortion is only meaningful within a photo: only directions within
    // each photo's own extent (its undistorted corners, plus a margin) may sample it.
    let rlim2: Vec<f64> = sizes
        .iter()
        .enumerate()
        .map(|(i, &(h, w))| {
            let lens = p.lens(i);
            let ci = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
            let corners = [(1.0, 1.0), (w as f64, 1.0), (1.0, h as f64), (w as f64, h as f64)];
            1.05f64.powi(2)
                * corners
                    .iter()
                    .map(|&(x, y)| {
                        let (ux, uy) = undistort(x, y, ci, lens);
                        ((ux - ci[0]).powi(2) + (uy - ci[1]).powi(2)) / lens.fc.powi(2)
                    })
                    .fold(f64::MIN, f64::max)
        })
        .collect();
    let sky: Vec<Option<(M3, std::sync::Arc<SkyMap>)>> = (0..g.len())
        .map(|i| {
            let a = p.sky.as_ref()?;
            Some((inv(a.g.get(i).copied().flatten().as_ref()?) * k, a.maps.get(i).cloned().flatten()?))
        })
        .collect();
    (Sampler { imgs, ms, sky, sizes, scales, gains, rlim2, p, umin, vmin, lod: Vec::new(), sky_here: Vec::new(), wc }, wc, hc)
}

/// `compose` with the images as given (`Mip` levels are used where they exist).
#[allow(clippy::too_many_arguments)]
fn compose_raw<S: Sample>(imgs: &[&S], g: &[M3], box_: (f64, f64, f64, f64), p: &ComposeParams, gains: &[f64], scales: &[f64], sizes: &[(usize, usize)], coverage: bool) -> (Img, Option<Bits>) {
    let (s, wc, hc) = sampler(imgs, g, box_, p, gains, scales, sizes);
    let (umin, vmin) = (s.umin, s.vmin);
    let n = imgs.len();
    let outlines: Vec<Vec<Pt>> = (0..n).map(|i| outline(&g[i], sizes[i].0, sizes[i].1, p.projection, p.f, p.c, p.lens(i), 24)).collect();
    let lod: Vec<Option<LodGrid>> = (0..n)
        .map(|i| {
            if imgs[i].mip_levels() == 0 {
                return None;
            }
            let bx = outline_box(&outlines[i], umin, vmin, p.scale, wc, hc)?;
            Some(s.lod_grid(i, bx, LOD_STEP))
        })
        .collect();
    let s = Sampler { lod, ..s };
    // Where any photo shows the turned sky (see `Sampler::sky_here`).
    let sky_here = if s.sky.iter().any(|m| m.is_some()) {
        let mut v = vec![false; hc * wc];
        for i in 0..n {
            if s.sky[i].is_none() {
                continue;
            }
            let Some((x0, x1, y0, y1)) = outline_box(&outlines[i], umin, vmin, p.scale, wc, hc) else { continue };
            v.par_chunks_mut(wc).enumerate().skip(y0 - 1).take(y1 - y0 + 1).for_each(|(y, row)| {
                for x in x0..=x1 {
                    if !row[x - 1] && s.turned_sky(i, x as f64, (y + 1) as f64) {
                        row[x - 1] = true;
                    }
                }
            });
        }
        v
    } else {
        Vec::new()
    };
    let s = Sampler { sky_here, ..s };
    let smart = p.blend == Blend::Smart;
    let mut acc = Img::new(hc, wc);
    let mut wsum = Gray::new(hc, wc);
    let mut best = if smart { Img::new(hc, wc) } else { Img::new(0, 0) };
    let mut bestw = if smart { Gray::new(hc, wc) } else { Gray::new(0, 0) };
    let mut besti: Vec<i32> = vec![0; if smart { hc * wc } else { 0 }];
    // Source masks: where photo k is asked for with strength m, the other photos
    // weigh (1 - m) times as much, so the masked photo takes over smoothly.
    let fmap = source_map(g, sizes, box_, p).map(|(_, _, fi, fm)| (fi, fm));
    let fmap = fmap.as_ref();
    let adj = |i: usize, k: usize, wt: f32| -> f32 {
        match fmap {
            Some((fi, fm)) if fm[k] > 0.0 && fi[k] != (i + 1) as i32 => wt * (1.0 - fm[k]).max(0.0),
            _ => wt,
        }
    };
    for i in 0..n {
        let Some((x0, x1, y0, y1)) = outline_box(&outlines[i], umin, vmin, p.scale, wc, hc) else { continue };
        let rows = acc.px.par_chunks_mut(wc).zip(wsum.px.par_chunks_mut(wc)).enumerate().skip(y0 - 1).take(y1 - y0 + 1);
        if smart {
            rows.zip(best.px.par_chunks_mut(wc).zip(bestw.px.par_chunks_mut(wc)).zip(besti.par_chunks_mut(wc)).skip(y0 - 1).take(y1 - y0 + 1)).for_each(
                |((y, (arow, wrow)), ((brow, bwrow), birow))| {
                    for x in x0..=x1 {
                        let Some((col, wt, _)) = s.sample(i, x as f64, (y + 1) as f64) else { continue };
                        let wt = adj(i, y * wc + x - 1, wt);
                        arow[x - 1] = arow[x - 1].add(col.scale(wt));
                        wrow[x - 1] += wt;
                        if wt > bwrow[x - 1] {
                            brow[x - 1] = col;
                            bwrow[x - 1] = wt;
                            birow[x - 1] = (i + 1) as i32;
                        }
                    }
                },
            );
        } else {
            let seam = p.blend == Blend::Seam;
            rows.for_each(|(y, (arow, wrow))| {
                for x in x0..=x1 {
                    let Some((col, wt, _)) = s.sample(i, x as f64, (y + 1) as f64) else { continue };
                    let wt = adj(i, y * wc + x - 1, wt);
                    if seam {
                        if wt > wrow[x - 1] {
                            arow[x - 1] = col;
                            wrow[x - 1] = wt;
                        }
                    } else {
                        arow[x - 1] = arow[x - 1].add(col.scale(wt));
                        wrow[x - 1] += wt;
                    }
                }
            });
        }
    }
    let cover = if coverage { Some(Bits { w: wc, h: hc, v: wsum.px.iter().map(|&w| w > 0.0).collect() }) } else { None };
    if p.blend == Blend::Seam {
        return (acc, cover);
    }
    let out = acc.zip_map(&wsum, |a, ws| if ws > 0.0 { a.scale(1.0 / ws) } else { Rgb::zero() });
    if !smart {
        return (out, cover);
    }
    // Deghosting. Where the blend differs clearly from the most central photo,
    // the overlapping photos disagree (something moved, or parallax).
    let dg = p.deghost as f32;
    let mask = out.zip_map(&best, |o, b| {
        let (lo, lb) = (luminance(o), luminance(b));
        let d = (lo - lb).abs() / (lo.max(lb) + 0.02);
        ((d - dg) / dg).clamp(0.0, 1.0)
    });
    let region: Vec<bool> = blur(&mask, (3.0 * p.scale).max(1.0)).px.iter().map(|&v| v > 0.02).collect();
    // Which photo each output pixel takes its detail from: the most central one,
    // except that each connected area of disagreement comes from ONE photo (the
    // one dominating it), so a moved person or light stays whole.
    let mut sel = besti.clone();
    let mut seen = vec![false; hc * wc];
    let mut stack: Vec<(usize, usize)> = Vec::new();
    for x0 in 0..wc {
        for y0 in 0..hc {
            if !region[y0 * wc + x0] || seen[y0 * wc + x0] {
                continue;
            }
            let mut votes: HashMap<i32, f64> = HashMap::new();
            let mut pix: Vec<(usize, usize)> = Vec::new();
            seen[y0 * wc + x0] = true;
            stack.push((y0, x0));
            while let Some((y, x)) = stack.pop() {
                pix.push((y, x));
                let bi = besti[y * wc + x];
                if bi > 0 {
                    *votes.entry(bi).or_insert(0.0) += bestw.px[y * wc + x] as f64;
                }
                for (dy, dx) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                    let (yy, xx) = (y as i64 + dy, x as i64 + dx);
                    if yy < 0 || xx < 0 || yy >= hc as i64 || xx >= wc as i64 {
                        continue;
                    }
                    let k = yy as usize * wc + xx as usize;
                    if region[k] && !seen[k] {
                        seen[k] = true;
                        stack.push((yy as usize, xx as usize));
                    }
                }
            }
            if votes.is_empty() {
                continue;
            }
            let kbest = votes.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(k, _)| *k).unwrap();
            let ki = (kbest - 1) as usize;
            // Not right up to the chosen photo's edge: the switch happens inside
            // the overlap, where the multi-band blend makes it gradual.
            let margin = 0.06 * sizes[ki].0.min(sizes[ki].1) as f64;
            // (sampling is the slow part: in parallel, then set)
            let take: Vec<usize> = pix
                .par_iter()
                .filter_map(|&(y, x)| {
                    // A photo asked for by a source mask stays.
                    if fmap.is_some_and(|(_, fm)| fm[y * wc + x] > 0.5) {
                        return None;
                    }
                    let (_, _, dist) = s.sample(ki, (x + 1) as f64, (y + 1) as f64)?;
                    (dist >= margin).then_some(y * wc + x)
                })
                .collect();
            for k in take {
                sel[k] = kbest;
            }
        }
    }
    (multiband(&s, n, &sel, &wsum, hc, wc, &outlines), cover)
}

/// Pyramid levels of the smart blend for an output of `hc × wc`.
fn pyramid_levels(hc: usize, wc: usize) -> usize {
    ((hc.min(wc) as f64 / 16.0).log2().floor() as i64).clamp(0, 7) as usize
}

/// As `compose`, but rendered in bands of about `band_rows` rows:
/// `band(y0, img, coverage)` receives each band (output rows y0 …; its
/// coverage when `coverage`) in turn, so only one band is in memory at a time. Smart blending also renders
/// a margin above and below each band (its deghosting and the blend across the
/// photos' seams reach that far), so the bands join without a visible step.
/// Returns the output size (w, h).
#[allow(clippy::too_many_arguments)]
pub fn compose_bands<S: Sample>(
    imgs: &[&S],
    g: &[M3],
    box_: (f64, f64, f64, f64),
    p: &ComposeParams,
    gains: &[f64],
    scales: &[f64],
    sizes: &[(usize, usize)],
    band_rows: usize,
    coverage: bool,
    band: &mut dyn FnMut(usize, Img, Option<Bits>) -> Result<(), String>,
) -> Result<(usize, usize), String> {
    let (umin, umax, vmin, vmax) = box_;
    let wc = (((umax - umin + 1.0) * p.scale).round() as usize).max(1);
    let hc = (((vmax - vmin + 1.0) * p.scale).round() as usize).max(1);
    let smart = p.blend == Blend::Smart;
    // Averaged levels once for all bands.
    let mips = mipped(imgs, g, box_, p, gains, scales, sizes);
    let imgs: Vec<&Mip<S>> = mips.iter().collect();
    let imgs = imgs.as_slice();
    let mut p2 = p.clone();
    // Bands and margins in steps of the coarsest pyramid level, so the levels line up across bands.
    let unit = 128;
    let pad = if smart {
        let l = p.levels.unwrap_or_else(|| pyramid_levels(hc, wc));
        p2.levels = Some(l);
        (4usize << l).div_ceil(unit) * unit
    } else {
        0
    };
    let rows = (band_rows.max(unit) / unit) * unit;
    let mut y0 = 0;
    while y0 < hc {
        let n = rows.min(hc - y0);
        let (a, b) = (y0.saturating_sub(pad), (y0 + n + pad).min(hc));
        let top = vmin + a as f64 / p.scale;
        let sub = (umin, umax, top, top + (b - a) as f64 / p.scale - 1.0);
        let (img, cov) = compose_raw(imgs, g, sub, &p2, gains, scales, sizes, coverage);
        if img.h != b - a || img.w != wc {
            return Err(format!("internal error: band of {}×{} px, expected {wc}×{}", img.w, img.h, b - a));
        }
        let core = if (a, b) == (y0, y0 + n) { img } else { img.crop(y0 - a, y0 - a + n, 0, wc) };
        let cov = cov.map(|c| Bits { w: wc, h: n, v: c.v[(y0 - a) * wc..(y0 - a + n) * wc].to_vec() });
        band(y0, core, cov)?;
        y0 += n;
    }
    Ok((wc, hc))
}

/// Largest axis-aligned rectangle of `true` cells in `m`, as (row range, column
/// range; 0-based, inclusive), or None. Used for auto-crop.
pub fn largest_rectangle(m: &Bits) -> Option<((usize, usize), (usize, usize))> {
    let (hh, ww) = (m.h, m.w);
    let mut heights = vec![0usize; ww];
    let mut best = None;
    let mut bestarea = 0usize;
    let mut stack: Vec<usize> = Vec::new();
    for r in 0..hh {
        for c in 0..ww {
            heights[c] = if m.at(r, c) { heights[c] + 1 } else { 0 };
        }
        stack.clear();
        for c in 0..=ww {
            let h = if c < ww { heights[c] } else { 0 };
            while let Some(&top) = stack.last() {
                if heights[top] < h {
                    break;
                }
                stack.pop();
                let left = stack.last().map(|&l| l + 1).unwrap_or(0);
                let area = heights[top] * (c - left);
                if area > bestarea {
                    bestarea = area;
                    best = Some(((r + 1 - heights[top], r), (left, c - 1)));
                }
            }
            if c < ww {
                stack.push(c);
            }
        }
    }
    best
}

// One step down / up a Gaussian pyramid: level-l pixel i sits at level-(l+1) position (i+1)/2.
fn pyr_down<T: Px>(a: &Image<T>) -> Image<T> {
    crate::image::blur_half(a, 1.0)
}
fn pyr_up<T: Px>(a: &Image<T>, h: usize, w: usize) -> Image<T> {
    let ys: Vec<f64> = (0..h).map(|i| (i as f64 + 2.0) / 2.0).collect();
    let xs: Vec<f64> = (0..w).map(|j| (j as f64 + 2.0) / 2.0).collect();
    crate::image::bilinear_grid(a, &ys, &xs)
}

/// Multi-band blending (Burt & Adelson): fine detail comes from the photo chosen
/// in `sel` for each output pixel, coarser brightness variations are blended
/// over wider and wider zones.
fn multiband<S: Sample>(s: &Sampler<S>, n: usize, sel: &[i32], covered: &Gray, hc: usize, wc: usize, outlines: &[Vec<Pt>]) -> Img {
    let p = s.p;
    let lmax = p.levels.unwrap_or_else(|| pyramid_levels(hc, wc));
    if lmax == 0 {
        return Img::from_fn(hc, wc, |y, x| {
            let k = sel[y * wc + x];
            if covered.px[y * wc + x] > 0.0 && k > 0 {
                s.sample((k - 1) as usize, (x + 1) as f64, (y + 1) as f64).map(|r| r.0).unwrap_or(Rgb::zero())
            } else {
                Rgb::zero()
            }
        });
    }
    let mut dims = vec![(hc, wc)];
    for _ in 0..lmax {
        let (h, w) = *dims.last().unwrap();
        dims.push((h.div_ceil(2), w.div_ceil(2)));
    }
    let mut num: Vec<Img> = dims.iter().map(|&(h, w)| Img::new(h, w)).collect();
    let mut den: Vec<Gray> = dims.iter().map(|&(h, w)| Gray::new(h, w)).collect();
    let step = 1usize << lmax;
    for i in 0..n {
        let Some((bx0, bx1, by0, by1)) = outline_box(&outlines[i], s.umin, s.vmin, p.scale, wc, hc) else { continue };
        // Image bounding box, aligned to the coarsest level so the levels line up.
        let x0 = 1 + step * ((bx0 - 1) / step);
        let y0 = 1 + step * ((by0 - 1) / step);
        let (x1, y1) = (bx1, by1);
        if x1 < x0 || y1 < y0 {
            continue;
        }
        let (h, w) = (y1 - y0 + 1, x1 - x0 + 1);
        let mut iv = Img::new(h, w);
        let mut vl = Gray::new(h, w);
        let mut wl = Gray::new(h, w);
        iv.px.par_chunks_mut(w).zip(vl.px.par_chunks_mut(w)).zip(wl.px.par_chunks_mut(w)).enumerate().for_each(|(r, ((irow, vrow), wrow))| {
            let y = y0 + r;
            for x in x0..=x1 {
                if let Some((col, _, _)) = s.sample(i, x as f64, y as f64) {
                    irow[x - x0] = col;
                    vrow[x - x0] = 1.0;
                    if sel[(y - 1) * wc + (x - 1)] == (i + 1) as i32 {
                        wrow[x - x0] = 1.0;
                    }
                }
            }
        });
        if wl.px.iter().all(|&v| v == 0.0) {
            continue;
        }
        // Gaussian pyramids; colours normalised by coverage so the area outside
        // the photo does not darken its border.
        let mut gi: Vec<Img> = Vec::new();
        let mut gv: Vec<Gray> = Vec::new();
        let mut gw: Vec<Gray> = Vec::new();
        for l in 0..=lmax {
            gi.push(iv.zip_map(&vl, |c, v| if v > 1e-3 { c.scale(1.0 / v) } else { Rgb::zero() }));
            if l < lmax {
                iv = pyr_down(&iv);
                let (v, w) = (pyr_down(&vl), pyr_down(&wl));
                gv.push(std::mem::replace(&mut vl, v));
                gw.push(std::mem::replace(&mut wl, w));
            } else {
                gv.push(std::mem::replace(&mut vl, Gray::new(0, 0)));
                gw.push(std::mem::replace(&mut wl, Gray::new(0, 0)));
            }
        }
        drop(iv);
        // Pull-push: outside the photo, continue each level smoothly from the coarser one.
        {
            let valid: Vec<bool> = gv[lmax].px.iter().map(|&v| v > 1e-3).collect();
            let top = &gi[lmax];
            let cnt = valid.iter().filter(|b| **b).count();
            let fillc = if cnt > 0 {
                let mut sacc = Rgb::zero();
                for (k, ok) in valid.iter().enumerate() {
                    if *ok {
                        sacc = sacc.add(top.px[k]);
                    }
                }
                sacc.scale(1.0 / cnt as f32)
            } else {
                Rgb::zero()
            };
            let px: Vec<Rgb> = top.px.iter().zip(valid.iter()).map(|(c, ok)| if *ok { *c } else { fillc }).collect();
            gi[lmax] = Img::from_vec(top.h, top.w, px);
        }
        for l in (0..lmax).rev() {
            let up = pyr_up(&gi[l + 1], gi[l].h, gi[l].w);
            gi[l].px.par_iter_mut().zip(gv[l].px.par_iter()).zip(up.px.par_iter()).for_each(|((g, &v), &u)| {
                if v <= 1e-3 {
                    *g = u;
                }
            });
        }
        for l in 0..=lmax {
            let lap = if l == lmax {
                gi[l].clone()
            } else {
                let up = pyr_up(&gi[l + 1], gi[l].h, gi[l].w);
                crate::image::sub(&gi[l], &up)
            };
            let (oy, ox) = ((y0 - 1) >> l, (x0 - 1) >> l);
            let (dh, dw) = dims[l];
            if oy >= dh || ox >= dw {
                continue;
            }
            let hh = lap.h.min(dh - oy);
            let ww = lap.w.min(dw - ox);
            if hh == 0 || ww == 0 {
                continue;
            }
            let gwl = &gw[l];
            let rows = num[l].px[oy * dw..(oy + hh) * dw].par_chunks_mut(dw).zip(den[l].px[oy * dw..(oy + hh) * dw].par_chunks_mut(dw));
            rows.enumerate().for_each(|(r, (nrow, drow))| {
                for c in 0..ww {
                    let wgt = gwl.px[r * lap.w + c];
                    nrow[ox + c] = nrow[ox + c].add(lap.px[r * lap.w + c].scale(wgt));
                    drow[ox + c] += wgt;
                }
            });
        }
    }
    let lev: Vec<Img> = (0..=lmax).map(|l| num[l].zip_map(&den[l], |c, d| if d > 1e-6 { c.scale(1.0 / d) } else { Rgb::zero() })).collect();
    let mut out = lev[lmax].clone();
    for l in (0..lmax).rev() {
        out = crate::image::add(&pyr_up(&out, dims[l].0, dims[l].1), &lev[l]);
    }
    out.zip_map(covered, |c, w| if w > 0.0 { c } else { Rgb::zero() })
}
