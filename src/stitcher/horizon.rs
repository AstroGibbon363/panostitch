//! Auto horizon: find the horizon of a panorama (or take points the user
//! clicked on it), smooth it with a curve of the 4th order and turn the view
//! (pitch and roll; yaw keeps the framing) so that it becomes straight.
//!
//! The angles are found on the sphere, not on the picture: every point of the
//! horizon is a direction, and the view is turned until all of them lie at the
//! same height (cylindrical, spherical, Mercator, Hammer, Mollweide: a line of
//! constant height is a straight line across the picture) or on the middle
//! line (rectilinear: only there is the horizon straight). Projections that
//! bend every line of constant height (little planet, tunnel, fisheye,
//! stereographic, transverse ones) are not offered.

use super::render::{proj_forward, proj_inverse, Projection};
use super::{Pt, M3};
use crate::image::{Bits, Img};
use nalgebra::Vector3;

type V3 = Vector3<f64>;

/// Can the horizon be straightened in this projection?
pub fn supported(p: Projection) -> bool {
    use Projection::*;
    matches!(p, Rectilinear | Cylindrical | Spherical | Mercator | Hammer | Mollweide)
}

/// The view's turn (degrees; yaw right, pitch down, roll clockwise) as a
/// rotation of directions, the same as `rotation_h` does to the reference plane.
pub fn view_rotation(yaw: f64, pitch: f64, roll: f64) -> M3 {
    let (y, p, r) = (yaw.to_radians(), pitch.to_radians(), roll.to_radians());
    let ry = M3::new(y.cos(), 0.0, y.sin(), 0.0, 1.0, 0.0, -y.sin(), 0.0, y.cos());
    let rx = M3::new(1.0, 0.0, 0.0, 0.0, p.cos(), p.sin(), 0.0, -p.sin(), p.cos());
    let rz = M3::new(r.cos(), -r.sin(), 0.0, r.sin(), r.cos(), 0.0, 0.0, 0.0, 1.0);
    rz * ry * rx
}

/// Least-squares polynomial y(x) of `degree` (lower when there are fewer
/// points), coefficients from the constant up. x is scaled to −1…1 over
/// `span` for a well-conditioned fit.
#[derive(Clone, Debug)]
pub struct Poly {
    pub c: Vec<f64>,
    pub x0: f64,
    pub half: f64,
}

impl Poly {
    pub fn at(&self, x: f64) -> f64 {
        let t = (x - self.x0) / self.half;
        self.c.iter().rev().fold(0.0, |acc, &k| acc * t + k)
    }
}

/// Fit y(x) by weighted least squares.
fn poly_fit(pts: &[Pt], wts: &[f64], degree: usize) -> Option<Poly> {
    let n = pts.len();
    if n == 0 {
        return None;
    }
    let deg = degree.min(n - 1);
    let (lo, hi) = pts.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
    let (x0, half) = ((lo + hi) / 2.0, ((hi - lo) / 2.0).max(1e-9));
    let m = deg + 1;
    let mut a = nalgebra::DMatrix::<f64>::zeros(m, m);
    let mut b = nalgebra::DVector::<f64>::zeros(m);
    for (p, &w) in pts.iter().zip(wts) {
        let t = (p[0] - x0) / half;
        let pw: Vec<f64> = (0..m).map(|k| t.powi(k as i32)).collect();
        for i in 0..m {
            b[i] += w * pw[i] * p[1];
            for j in 0..m {
                a[(i, j)] += w * pw[i] * pw[j];
            }
        }
    }
    for i in 0..m {
        a[(i, i)] += 1e-9;
    }
    let c = a.lu().solve(&b)?;
    Some(Poly { c: c.iter().copied().collect(), x0, half })
}

/// The curve through points marked by hand: least squares of the 4th order,
/// lower for fewer points (through 4 points, a curve of the 3rd order passes exactly).
pub fn curve_through(pts: &[Pt], degree: usize) -> Option<Poly> {
    poly_fit(pts, &vec![1.0; pts.len()], degree)
}

/// A robust fit of the 4th order (lower for few points): points far from the
/// curve (a tree, a mountain, a lamp) weigh less and less, so the curve
/// follows the bulk of the horizon. Returns the curve, the points' spread
/// around it (px) and each point's final weight (0 = left out). The curve
/// shows the horizon and sorts out the points; the levelling itself uses the
/// points kept (a whole turn of a 360° horizon is a sine wave, which a curve of
/// the 4th order only approximates).
pub fn fit_curve(pts: &[Pt], degree: usize) -> Option<(Poly, f64, Vec<f64>)> {
    let mut w = vec![1.0; pts.len()];
    let mut fit = poly_fit(pts, &w, degree)?;
    let mut spread = 0.0;
    for _ in 0..8 {
        let r: Vec<f64> = pts.iter().map(|p| (p[1] - fit.at(p[0])).abs()).collect();
        spread = 1.4826 * crate::image::median_f64(r.iter().copied()) + 1e-6;
        // Tukey's biweight: beyond 4 spreads a point does not count.
        let k = 4.0 * spread.max(0.5);
        for (wi, ri) in w.iter_mut().zip(&r) {
            let u = ri / k;
            *wi = if u < 1.0 { (1.0 - u * u).powi(2) } else { 0.0 };
        }
        fit = poly_fit(pts, &w, degree)?;
    }
    Some((fit, spread, w))
}

/// Points of the horizon in a rendered panorama (pixel x, y, 0-based), one per
/// few columns: where the sky above meets the ground below. `covered`: the
/// pixels any photo shows (the rest is filled from the nearest covered pixel
/// of its column, so an empty edge is not taken for ground or sky). Columns
/// that are all sky or all ground give no point.
pub fn find_horizon(img: &Img, covered: Option<&Bits>) -> Vec<Pt> {
    let (h, w) = (img.h, img.w);
    if h < 16 || w < 16 {
        return vec![];
    }
    let mut work = img.clone();
    let mut usable = vec![true; w];
    if let Some(cov) = covered.filter(|c| c.w == w && c.h == h) {
        for x in 0..w {
            let ys: Vec<usize> = (0..h).filter(|&y| cov.v[y * w + x]).collect();
            let (Some(&top), Some(&bot)) = (ys.first(), ys.last()) else {
                usable[x] = false;
                continue;
            };
            if bot - top < h / 4 {
                usable[x] = false;
            }
            for y in 0..top {
                work.px[y * w + x] = img.px[top * w + x];
            }
            for y in bot + 1..h {
                work.px[y * w + x] = img.px[bot * w + x];
            }
        }
    }
    let cols = (w / 4).clamp(8, 400);
    let (_, frac) = crate::stacker::detect_sky(&work, cols, None, 0.0);
    let mut pts = Vec::new();
    for (u, &f) in frac.iter().enumerate() {
        if !(0.02..0.98).contains(&f) {
            continue; // all sky or all ground here
        }
        let x = (u as f64 + 0.5) * w as f64 / cols as f64 - 0.5;
        if !usable[(x.round() as usize).min(w - 1)] {
            continue;
        }
        pts.push([x, f * h as f64]);
    }
    pts
}

/// The horizon of a wide panorama (most of the circle around the camera).
#[derive(Clone, Debug)]
pub struct Around {
    /// Its points in the picture (pixel x, y, 0-based), at most one per few columns.
    pub pts: Vec<Pt>,
    /// The circle they lie on: directions d with up · d = height.
    pub up: V3,
    pub height: f64,
    /// Share of the columns that have such a point.
    pub share: f64,
}

impl Around {
    /// `n` directions along the circle.
    pub fn circle(&self, n: usize) -> Vec<V3> {
        let a = self.up.cross(&if self.up[0].abs() < 0.9 { V3::x() } else { V3::y() }).normalize();
        let (b, r) = (self.up.cross(&a), (1.0 - self.height * self.height).max(0.0).sqrt());
        (0..n).map(|k| std::f64::consts::TAU * k as f64 / n as f64).map(|t| self.up * self.height + (a * t.cos() + b * t.sin()) * r).collect()
    }
}

/// Find the horizon of a wide panorama. `find_horizon` takes the one place in
/// each column where above and below differ most; with pale grass or snow over
/// dark ground that is not the horizon, and all around such places look level
/// already. But the horizon is a circle on the sphere, however the view is
/// tilted, and other edges are not: so every drop of the brightness is a
/// candidate, and the circle most columns have a candidate on is the horizon.
/// `dir`: the direction of a pixel (x, y) of the picture.
pub fn find_around(img: &Img, covered: Option<&Bits>, dir: impl Fn(Pt) -> Option<V3>) -> Option<Around> {
    let (h, w) = (img.h, img.w);
    let cols = (w / 4).clamp(8, 400);
    let l = img.luminance();
    let m = crate::image::median_f64(l.px.iter().step_by((l.px.len() / 100_000).max(1)).map(|&v| v as f64)).max(1e-5);
    let cov = covered.filter(|c| c.w == w && c.h == h);
    // Rows compared: `reach` above with `reach` below (about 2° of a full circle's picture).
    let reach = (h / 60).max(3);
    // (direction, direction a little above it, pixel, weight) per column: the first drop from the top counts in full, later ones half.
    type Cand = (V3, V3, Pt, f64);
    let cand: Vec<Vec<Cand>> = (0..cols)
        .map(|u| {
            let (x0, x1) = (u * w / cols, ((u + 1) * w / cols).max(u * w / cols + 1).min(w));
            let x = (x0 + x1 - 1) as f64 / 2.0;
            // The column's brightness (log, the median across it: no stars), NaN where no photo is.
            let col: Vec<f64> = (0..h)
                .map(|y| {
                    let v: Vec<f64> = (x0..x1).filter(|&x| cov.is_none_or(|c| c.v[y * w + x])).map(|x| (l.px[y * w + x] as f64 + 0.05 * m).ln()).collect();
                    if v.len() * 2 > x1 - x0 { crate::image::median_f64(v) } else { f64::NAN }
                })
                .collect();
            let drop: Vec<f64> = (0..h)
                .map(|y| {
                    if y < reach || y + reach > h {
                        return 0.0;
                    }
                    let (a, b) = (crate::image::median_f64(col[y - reach..y].iter().copied()), crate::image::median_f64(col[y..y + reach].iter().copied()));
                    if col[y - reach..y + reach].iter().all(|v| v.is_finite()) { a - b } else { 0.0 }
                })
                .collect();
            let mut out: Vec<Cand> = vec![];
            for y in reach..h.saturating_sub(reach) {
                let near = &drop[y - reach..(y + reach).min(h)];
                // A drop by a fifth, the largest around.
                if drop[y] > 0.2 && near.iter().all(|&d| d <= drop[y]) && out.last().is_none_or(|o| y as f64 - o.2[1] > reach as f64) {
                    if let (Some(d), Some(a)) = (dir([x, y as f64]), dir([x, (y - reach) as f64])) {
                        out.push((d.normalize(), a.normalize(), [x, y as f64], if out.is_empty() { 1.0 } else { 0.5 }));
                    }
                }
            }
            out
        })
        .collect();
    let some: Vec<usize> = (0..cols).filter(|&u| !cand[u].is_empty()).collect();
    if some.len() < 24 {
        return None;
    }
    // How well a circle fits: what its columns weigh, less the further off they are (up to 3°: trees, hills).
    let tol = 3f64.to_radians();
    let best_of = |c: &[Cand], up: &V3, e0: f64| -> Option<(f64, Pt)> {
        c.iter().map(|(d, _, p, k)| (k * (1.0 - ((up.dot(d).clamp(-1.0, 1.0).asin() - e0) / tol).powi(2)), *p)).filter(|v| v.0 > 0.0).max_by(|a, b| a.0.total_cmp(&b.0))
    };
    let score = |up: &V3, e0: f64| -> f64 { some.iter().filter_map(|&u| best_of(&cand[u], up, e0)).map(|v| v.0).sum() };
    // Circles through three candidates of columns far apart. `up` is the side
    // of the sky, and the horizon is not far from level height.
    let n = some.len();
    let mut rng = <rand_chacha::ChaCha8Rng as rand::SeedableRng>::seed_from_u64(1);
    let (mut best, mut top) = (None, 0.0);
    for _ in 0..3000 {
        let u0 = rand::Rng::gen_range(&mut rng, 0..n);
        let p: Vec<(V3, V3)> = (0..3)
            .map(|k| {
                let c = &cand[some[(u0 + k * n / 3 + rand::Rng::gen_range(&mut rng, 0..(n / 6).max(1))) % n]];
                let q = &c[rand::Rng::gen_range(&mut rng, 0..c.len())];
                (q.0, q.1)
            })
            .collect();
        let up = (p[1].0 - p[0].0).cross(&(p[2].0 - p[0].0));
        if up.norm() < 0.05 {
            continue;
        }
        let up = if p.iter().map(|(d, above)| up.dot(&(above - d))).sum::<f64>() < 0.0 { -up.normalize() } else { up.normalize() };
        let e0 = up.dot(&p[0].0).clamp(-1.0, 1.0).asin();
        if e0.abs() > 30f64.to_radians() {
            continue;
        }
        let s = score(&up, e0);
        if s > top {
            (best, top) = (Some((up, e0)), s);
        }
    }
    // Settle it: small turns and shifts as long as they fit better.
    let (mut up, mut e0) = best?;
    let mut step = 1f64.to_radians();
    while step > 0.02f64.to_radians() {
        let a = up.cross(&if up[0].abs() < 0.9 { V3::x() } else { V3::y() }).normalize();
        let b = up.cross(&a);
        let tries = [(a * step, 0.0), (a * -step, 0.0), (b * step, 0.0), (b * -step, 0.0), (V3::zeros(), step), (V3::zeros(), -step)];
        let next = tries.iter().map(|(t, e)| ((up + t).normalize(), e0 + e)).map(|(u, e)| (score(&u, e), u, e)).max_by(|x, y| x.0.total_cmp(&y.0));
        match next {
            Some((s, u, e)) if s > top => (top, up, e0) = (s, u, e),
            _ => step /= 2.0,
        }
    }
    let pts: Vec<Pt> = some.iter().filter_map(|&u| best_of(&cand[u], &up, e0)).map(|v| v.1).collect();
    Some(Around { share: pts.len() as f64 / cols as f64, pts, up, height: e0.sin() })
}

/// Elevation of a direction (radians, up positive; y points down).
fn elevation(d: &V3) -> f64 {
    (-d[1] / d.norm()).clamp(-1.0, 1.0).asin()
}

/// How much the height of `dirs` varies in a view (degrees): about their mean, or about 0 for a rectilinear one.
pub fn height_spread(dirs: &[V3], proj: Projection, yaw: f64, pitch: f64, roll: f64) -> f64 {
    let rot = view_rotation(yaw, pitch, roll);
    let e: Vec<f64> = dirs.iter().map(|d| elevation(&(rot * d))).collect();
    let n = e.len().max(1) as f64;
    let m = if proj == Projection::Rectilinear { 0.0 } else { e.iter().sum::<f64>() / n };
    (e.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n).sqrt().to_degrees()
}

/// The view turn that levels the horizon. `dirs`: directions of horizon
/// points in the reference camera's frame. Yaw stays; pitch and roll are
/// fitted (degrees, from the current ones): all points at one height, or, for
/// a rectilinear view, at height 0. Where the points span too little of the
/// circle to tell the pitch (a short panorama), it stays near the current one.
/// Returns (pitch, roll, spread of the heights before, after; degrees).
pub fn level(dirs: &[V3], proj: Projection, yaw: f64, pitch0: f64, roll0: f64) -> Option<(f64, f64, f64, f64)> {
    if dirs.len() < 2 {
        return None;
    }
    let flat = proj == Projection::Rectilinear;
    // The points' angular extent (rad, at most 1): the largest angle from their mean direction.
    let mean = dirs.iter().fold(V3::zeros(), |a, d| a + d.normalize()).normalize();
    let extent = dirs.iter().map(|d| d.normalize().dot(&mean).clamp(-1.0, 1.0).acos()).fold(0.0, f64::max).clamp(1e-5, 1.0);
    let resid = |p: f64, r: f64| -> Vec<f64> {
        let rot = view_rotation(yaw, p, r);
        let e: Vec<f64> = dirs.iter().map(|d| elevation(&(rot * d))).collect();
        let m = if flat { 0.0 } else { e.iter().sum::<f64>() / e.len() as f64 };
        let mut v: Vec<f64> = e.iter().map(|x| x - m).collect();
        // A pull to the current angles: decides what the points cannot (the
        // pitch of a short panorama): 1° costs as much as all points 0.005° off,
        // less for points within a narrow field (a long lens), whose heights
        // differ by little.
        let k = 0.005f64.to_radians() * (dirs.len() as f64).sqrt() * extent;
        v.push(k * (p - pitch0));
        v.push(k * (r - roll0));
        v
    };
    let spread = |p: f64, r: f64| -> f64 {
        let v = resid(p, r);
        let n = dirs.len();
        (v[..n].iter().map(|x| x * x).sum::<f64>() / n as f64).sqrt().to_degrees()
    };
    let cost = |p: f64, r: f64| resid(p, r).iter().map(|x| x * x).sum::<f64>();
    let before = spread(pitch0, roll0);
    // Gauss–Newton with damping over (pitch, roll).
    let (mut p, mut r) = (pitch0, roll0);
    let mut lambda = 1e-3;
    let mut c0 = cost(p, r);
    for _ in 0..60 {
        let r0 = resid(p, r);
        let h = 1e-4;
        let jp: Vec<f64> = resid(p + h, r).iter().zip(&r0).map(|(a, b)| (a - b) / h).collect();
        let jr: Vec<f64> = resid(p, r + h).iter().zip(&r0).map(|(a, b)| (a - b) / h).collect();
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let (a11, a12, a22) = (dot(&jp, &jp), dot(&jp, &jr), dot(&jr, &jr));
        let (g1, g2) = (dot(&jp, &r0), dot(&jr, &r0));
        let mut improved = false;
        for _ in 0..12 {
            let (b11, b22) = (a11 * (1.0 + lambda) + 1e-12, a22 * (1.0 + lambda) + 1e-12);
            let det = b11 * b22 - a12 * a12;
            if det.abs() < 1e-18 {
                lambda *= 10.0;
                continue;
            }
            let dp = -(b22 * g1 - a12 * g2) / det;
            let dr = -(b11 * g2 - a12 * g1) / det;
            let (pn, rn) = ((p + dp).clamp(-90.0, 90.0), (r + dr).clamp(-180.0, 180.0));
            let cn = cost(pn, rn);
            if cn < c0 {
                let small = (c0 - cn) < 1e-14 * c0.max(1e-30) || (dp.abs() + dr.abs()) < 1e-7;
                (p, r, c0) = (pn, rn, cn);
                lambda = (lambda / 3.0).max(1e-9);
                improved = !small;
                break;
            }
            lambda *= 4.0;
        }
        if !improved {
            break;
        }
    }
    Some((p, r, before, spread(p, r)))
}

/// The yaw and pitch (degrees) that bring direction `d` (reference camera
/// frame) to the centre of the view; the roll is kept (it turns the view about
/// its centre). Pitch stays within ±90°, yaw within ±180°.
pub fn centre_on(d: &V3) -> (f64, f64) {
    let d = d.normalize();
    // view_rotation = Rz(roll) · Ry(yaw) · Rx(pitch); the centre is the forward
    // axis (0, 0, 1), which Rz keeps: Ry(yaw) · Rx(pitch) · d = (0, 0, 1).
    // Rx: y' = cos p · dy + sin p · dz = 0.
    let p = if d[2].abs() < 1e-12 { -d[1].signum() * std::f64::consts::FRAC_PI_2 } else { (-d[1] / d[2]).atan() };
    let z1 = -p.sin() * d[1] + p.cos() * d[2];
    // Ry: x'' = cos y · dx + sin y · z1 = 0, with z'' > 0 (in front).
    let y = (-d[0]).atan2(z1);
    (y.to_degrees(), p.to_degrees())
}

/// How much of the full circle (°) the directions span around the vertical axis
/// of a view turn (360 minus the largest gap between them).
pub fn azimuth_span(dirs: &[V3], yaw: f64, pitch: f64, roll: f64) -> f64 {
    let rot = view_rotation(yaw, pitch, roll);
    let mut az: Vec<f64> = dirs.iter().map(|d| { let q = rot * d; q[0].atan2(q[2]).to_degrees() }).collect();
    if az.len() < 2 {
        return 0.0;
    }
    az.sort_by(f64::total_cmp);
    let mut gap = az[0] + 360.0 - az[az.len() - 1];
    for w in az.windows(2) {
        gap = gap.max(w[1] - w[0]);
    }
    360.0 - gap
}

/// A panorama's place around the camera: the middle and the width (°) of the
/// widest gap that no photo covers, and whether a photo covers the direction
/// straight behind (±180°), where a picture of the whole circle is cut.
/// `rows`: directions (view frame) along rows of points of the photos.
/// Directions within 30° of straight up or down are left out: there every photo
/// covers a wide angle. None when nothing is covered, or no gap is left.
pub fn widest_gap(rows: &[Vec<V3>]) -> Option<(f64, f64, bool)> {
    const N: i64 = 720; // half degrees
    let mut full = vec![false; N as usize];
    let bin = |d: &V3| (d[0].atan2(d[2]).to_degrees() * 2.0).round() as i64;
    for row in rows {
        for w in row.windows(2) {
            if w.iter().any(|d| elevation(d).abs() > 60f64.to_radians()) {
                continue;
            }
            let a = bin(&w[0]);
            let by = (bin(&w[1]) - a + N / 2).rem_euclid(N) - N / 2; // the short way
            (by.min(0)..=by.max(0)).for_each(|k| full[(a + k).rem_euclid(N) as usize] = true);
        }
    }
    let start = (0..N as usize).find(|&k| full[k])?;
    let (mut best, mut run) = ((0usize, 0usize), 0usize); // (length, end)
    for k in 1..=N as usize {
        if full[(start + k) % N as usize] {
            run = 0;
        } else {
            run += 1;
            best = best.max((run, start + k));
        }
    }
    let middle = (best.1 as f64 - (best.0 as f64 - 1.0) / 2.0) / 2.0;
    (best.0 > 0).then(|| ((middle + 180.0).rem_euclid(360.0) - 180.0, best.0 as f64 / 2.0, full[N as usize / 2]))
}

/// Directions (reference camera frame) of points (u, v) of the output with the
/// current view turn. `f`: the output's focal length (px).
pub fn directions(pts: &[Pt], proj: Projection, f: f64, yaw: f64, pitch: f64, roll: f64) -> Vec<V3> {
    let back = view_rotation(yaw, pitch, roll).transpose();
    pts.iter()
        .filter_map(|q| proj_inverse(proj, q[0] / f, q[1] / f))
        .map(|(x, y, z)| back * V3::new(x, y, z).normalize())
        .collect()
}

/// Output point (u, v) of a direction (reference camera frame) with a view turn; None where not shown.
pub fn to_output(d: &V3, proj: Projection, f: f64, yaw: f64, pitch: f64, roll: f64) -> Option<Pt> {
    let q = view_rotation(yaw, pitch, roll) * d;
    let (a, b) = proj_forward(proj, q[0], q[1], q[2]);
    (a.is_finite() && b.is_finite()).then_some([a * f, b * f])
}

#[cfg(test)]
mod tests {

    /// A clicked direction comes to the centre of the view, whatever the roll.
    #[test]
    fn a_point_is_brought_to_the_centre() {
        for (k, d) in [V3::new(0.3, -0.2, 0.9), V3::new(-0.8, 0.4, -0.5), V3::new(0.0, -1.0, 0.1), V3::new(0.2, 0.1, -1.0)].iter().enumerate() {
            let (y, p) = centre_on(d);
            assert!(p.abs() <= 90.0 && y.abs() <= 180.0, "{k}: {y} {p}");
            for roll in [0.0, 17.0, -40.0] {
                let q = view_rotation(y, p, roll) * d.normalize();
                assert!((q - V3::new(0.0, 0.0, 1.0)).norm() < 1e-9, "{k}, roll {roll}: {q:?}");
            }
        }
    }

    use super::*;
}
