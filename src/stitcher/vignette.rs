//! Vignetting: the photos' fall-off in brightness towards their corners,
//! found from the overlaps (as Hugin's photometric optimisation) together with
//! each photo's brightness, so a blue sky or a night sky has no bands where
//! the photos meet.
//!
//! The model: a photo shows the scene's brightness L at a point as
//! gain · V(r) · L, with ln V(r) = b1 r² + b2 r⁴ + b3 r⁶ (r: distance from the
//! photo's centre over half its diagonal; one V for all photos: one lens).
//! Where two photos show the same point, ln I_i − ln I_j = (G_i − G_j) +
//! Σ b_k (r_i^2k − r_j^2k), linear in the unknowns; solved robustly (Huber),
//! as clouds, people or stars that moved disagree.

use super::render::{distort, undistort, Lens};
use super::M3;
use crate::image::{blur, luminance, Gray, Img};
use nalgebra::{DMatrix, DVector, Vector3};

/// ln V at a squared radius r² (over the half diagonal).
pub fn ln_falloff(b: &[f64; 3], r2: f64) -> f64 {
    b[0] * r2 + b[1] * r2 * r2 + b[2] * r2 * r2 * r2
}

/// Squared radius of pixel (x, y) (1-based) of an h × w photo, over its half diagonal.
pub fn radius2(x: f64, y: f64, h: usize, w: usize) -> f64 {
    let (cx, cy) = ((w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0);
    ((x - cx).powi(2) + (y - cy).powi(2)) / ((w * w + h * h) as f64 / 4.0)
}

/// The result: the fall-off and each photo's brightness (gain, indexed like the photos).
#[derive(Clone, Debug)]
pub struct Vignetting {
    pub b: [f64; 3],
    pub gains: Vec<f64>,
    /// Number of point pairs used, and their spread (ln units) after the fit.
    pub samples: usize,
    pub spread: f64,
}

/// The fall-off whose corners are `ev` darker (EV, ≥ 0), in the shape of `b`
/// (a measured one, scaled), or the plain r² shape when `b` has none.
pub fn with_corner_ev(b: &[f64; 3], ev: f64) -> [f64; 3] {
    let now = -ln_falloff(b, 1.0) / std::f64::consts::LN_2;
    if ev <= 0.0 {
        return [0.0; 3];
    }
    if now > 1e-6 {
        let k = ev / now;
        return [b[0] * k, b[1] * k, b[2] * k];
    }
    [-ev * std::f64::consts::LN_2, 0.0, 0.0]
}

/// How much darker the corners of fall-off `b` are (EV, ≥ 0).
pub fn corner_ev(b: &[f64; 3]) -> f64 {
    (-ln_falloff(b, 1.0) / std::f64::consts::LN_2).max(0.0)
}

impl Vignetting {
    /// Brightness of the corners against the centre, in EV (negative: darker).
    pub fn corner_ev(&self) -> f64 {
        ln_falloff(&self.b, 1.0) / std::f64::consts::LN_2
    }
}

/// Find the vignetting from the photos `imgs`, placed by `g` (photo pixel →
/// reference plane, as the composer uses them) with lens distortion `lenses`,
/// over the overlapping `pairs`. `fixed`: the photo whose gain stays 1.
pub fn estimate(imgs: &[&Img], g: &[M3], lenses: &[Lens], pairs: &[(usize, usize)], fixed: usize) -> Result<Vignetting, String> {
    let n = imgs.len();
    if n < 2 || pairs.is_empty() {
        return Err("Needs two or more matched photos.".into());
    }
    // Blurred brightness of each photo (smooth: grain and stars do not count).
    let lum: Vec<Gray> = imgs
        .iter()
        .map(|im| {
            let l = Gray::from_fn(im.h, im.w, |y, x| luminance(im.at(y, x)));
            let b = blur(&Img::from_vec(l.h, l.w, l.px.iter().map(|&v| [v, v, v]).collect()), 2.5);
            Gray::from_fn(b.h, b.w, |y, x| b.at(y, x)[0])
        })
        .collect();
    let value = |k: usize, x: f64, y: f64| -> Option<f64> {
        let l = &lum[k];
        let (xi, yi) = (x.round() as i64 - 1, y.round() as i64 - 1);
        let m = 4;
        if xi < m || yi < m || xi >= l.w as i64 - m || yi >= l.h as i64 - m {
            return None;
        }
        let at = |dx: i64, dy: i64| l.px[(yi + dy) as usize * l.w + (xi + dx) as usize] as f64;
        let v = at(0, 0);
        // Not dark, not near clipping, and flat (no edge, no star): there both photos agree best.
        let spread = [at(-3, 0), at(3, 0), at(0, -3), at(0, 3)].iter().map(|u| (u - v).abs()).fold(0.0, f64::max);
        (v > 0.01 && v < 0.92 && spread < 0.04 * v + 0.002).then_some(v)
    };
    // Point pairs: a grid over photo i, mapped into photo j through the placements.
    let mut rows: Vec<(usize, usize, f64, f64, f64)> = Vec::new(); // i, j, r²_i, r²_j, ln I_i − ln I_j
    for &(i, j) in pairs {
        let (hi, wi) = (imgs[i].h, imgs[i].w);
        let (hj, wj) = (imgs[j].h, imgs[j].w);
        let (ci, cj) = ([(wi as f64 + 1.0) / 2.0, (hi as f64 + 1.0) / 2.0], [(wj as f64 + 1.0) / 2.0, (hj as f64 + 1.0) / 2.0]);
        let to_j = super::inv(&g[j]) * g[i];
        let steps = 48;
        for a in 0..steps {
            for b in 0..steps {
                let (x, y) = (1.0 + (wi as f64 - 1.0) * (a as f64 + 0.5) / steps as f64, 1.0 + (hi as f64 - 1.0) * (b as f64 + 0.5) / steps as f64);
                let (ux, uy) = undistort(x, y, ci, lenses[i]);
                let q = to_j * Vector3::new(ux, uy, 1.0);
                if q[2] <= 1e-9 {
                    continue;
                }
                let (xj, yj) = distort(q[0] / q[2], q[1] / q[2], cj, lenses[j]);
                let (Some(vi), Some(vj)) = (value(i, x, y), value(j, xj, yj)) else { continue };
                rows.push((i, j, radius2(x, y, hi, wi), radius2(xj, yj, hj, wj), vi.ln() - vj.ln()));
            }
        }
    }
    if rows.len() < 50 {
        return Err(format!("Too little flat overlap to measure ({} points).", rows.len()));
    }
    // Unknowns: G_0 … G_{n−1}, b1, b2, b3; G_fixed = 0 (a heavy row), a light pull of b towards 0.
    let m = n + 3;
    let mut x = DVector::<f64>::zeros(m);
    let mut wts = vec![1.0; rows.len()];
    for _ in 0..8 {
        let mut a = DMatrix::<f64>::zeros(m, m);
        let mut rhs = DVector::<f64>::zeros(m);
        for (k, &(i, j, ri, rj, d)) in rows.iter().enumerate() {
            let mut row = vec![(i, 1.0), (j, -1.0)];
            let p = |r: f64, e: i32| r.powi(e);
            for e in 0..3 {
                row.push((n + e, p(ri, e as i32 + 1) - p(rj, e as i32 + 1)));
            }
            let w = wts[k];
            for &(u, cu) in &row {
                rhs[u] += w * cu * d;
                for &(v, cv) in &row {
                    a[(u, v)] += w * cu * cv;
                }
            }
        }
        a[(fixed, fixed)] += 1e6;
        let ridge = 1e-3 * rows.len() as f64;
        for e in 0..3 {
            a[(n + e, n + e)] += ridge;
        }
        x = a.lu().solve(&rhs).ok_or("The fit failed.")?;
        // Huber weights for the next round (0.03 in ln: about 3 % of brightness).
        for (k, &(i, j, ri, rj, d)) in rows.iter().enumerate() {
            let pred = x[i] - x[j] + (0..3).map(|e| x[n + e] * (ri.powi(e as i32 + 1) - rj.powi(e as i32 + 1))).sum::<f64>();
            let res = (d - pred).abs();
            wts[k] = if res < 0.03 { 1.0 } else { 0.03 / res };
        }
    }
    let b = [x[n], x[n + 1], x[n + 2]];
    let mut res: Vec<f64> = rows
        .iter()
        .map(|&(i, j, ri, rj, d)| (d - (x[i] - x[j] + ln_falloff(&b, ri) - ln_falloff(&b, rj))).abs())
        .collect();
    res.sort_by(|p, q| p.total_cmp(q));
    let spread = res[res.len() / 2];
    // A plausible fall-off: brightest at the centre, corners not darker than 3 EV.
    let worst = (1..=10).map(|k| ln_falloff(&b, k as f64 / 10.0 * 1.0)).fold(f64::MAX, f64::min);
    let rising = (1..=10).any(|k| ln_falloff(&b, k as f64 / 10.0) > ln_falloff(&b, (k - 1) as f64 / 10.0) + 0.02);
    if worst < -3.0 * std::f64::consts::LN_2 || rising {
        return Err("The overlaps do not show a plausible vignetting (moving clouds or light?).".into());
    }
    let gains = (0..n).map(|i| (-x[i]).exp()).collect();
    Ok(Vignetting { b, gains, samples: rows.len(), spread })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The corners by hand: a measured fall-off keeps its shape and gets the
    /// corner darkening asked for; without one, a plain r² curve; 0 = off.
    #[test]
    fn corners_by_hand() {
        let measured = [-0.25, -0.05, 0.01];
        let b = with_corner_ev(&measured, 1.0);
        assert!((corner_ev(&b) - 1.0).abs() < 1e-9);
        let ratio = b[1] / b[0];
        assert!((ratio - measured[1] / measured[0]).abs() < 1e-12, "the shape is kept");
        let plain = with_corner_ev(&[0.0; 3], 0.5);
        assert!((corner_ev(&plain) - 0.5).abs() < 1e-9 && plain[1] == 0.0 && plain[2] == 0.0);
        assert_eq!(with_corner_ev(&measured, 0.0), [0.0; 3]);
        assert!((corner_ev(&measured) - (-ln_falloff(&measured, 1.0) / std::f64::consts::LN_2)).abs() < 1e-12);
    }
}
