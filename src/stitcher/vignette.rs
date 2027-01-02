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
//!
//! Optionally each photo also gets a gradient of its own, ln T_i = t_i · (u, v)
//! across the photo (u, v: from the centre, over half the diagonal): the sky
//! brightening towards a town or the dawn while the panorama was shot, a
//! flare, a lens that is darker on one side. It is pulled lightly towards
//! none, so only what makes the photos disagree is taken out, not the sky's
//! own gradient (that is for background extraction later).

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

/// Position (u, v) of pixel (x, y) (1-based) of an h × w photo: from its
/// centre, over half its diagonal (u² + v² = r²).
pub fn uv(x: f64, y: f64, h: usize, w: usize) -> (f64, f64) {
    let (cx, cy) = ((w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0);
    let hd = ((w * w + h * h) as f64).sqrt() / 2.0;
    ((x - cx) / hd, (y - cy) / hd)
}

/// ln T of a photo's own gradient `t` at pixel (x, y) of an h × w photo.
pub fn ln_tilt(t: [f64; 2], x: f64, y: f64, h: usize, w: usize) -> f64 {
    let (u, v) = uv(x, y, h, w);
    t[0] * u + t[1] * v
}

/// The strongest gradient: how much brighter one side of the photo is than
/// the middle (EV, from the centre to the corner the gradient points to).
pub fn tilt_ev(t: [f64; 2]) -> f64 {
    t[0].hypot(t[1]) / std::f64::consts::LN_2
}

/// The largest a photo's gradient may be: 1 EV from the centre to a corner.
/// More is moving light (clouds, car lights), not a gradient to take out.
const MAX_TILT: f64 = std::f64::consts::LN_2;

/// The result: the fall-off and each photo's brightness (gain, indexed like the photos).
#[derive(Clone, Debug)]
pub struct Vignetting {
    pub b: [f64; 3],
    pub gains: Vec<f64>,
    /// Each photo's own gradient (see `ln_tilt`; zeros when not measured).
    pub tilts: Vec<[f64; 2]>,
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

/// Points all over the overlap of two photos of sizes (h, w): a grid of 48 × 48
/// over photo i, with where photo j (`to_j`: i's plane → j's) shows the same.
/// They may lie outside photo j.
pub fn overlap_grid(size_i: (usize, usize), size_j: (usize, usize), to_j: &M3, lens_i: Lens, lens_j: Lens) -> Vec<([f64; 2], [f64; 2])> {
    let c = |(h, w): (usize, usize)| [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let (ci, cj, steps) = (c(size_i), c(size_j), 48);
    let mut out = Vec::new();
    for a in 0..steps {
        for b in 0..steps {
            let (x, y) = (1.0 + (size_i.1 as f64 - 1.0) * (a as f64 + 0.5) / steps as f64, 1.0 + (size_i.0 as f64 - 1.0) * (b as f64 + 0.5) / steps as f64);
            let (ux, uy) = undistort(x, y, ci, lens_i);
            let q = to_j * Vector3::new(ux, uy, 1.0);
            if q[2] > 1e-9 {
                let (xj, yj) = distort(q[0] / q[2], q[1] / q[2], cj, lens_j);
                out.push(([x, y], [xj, yj]));
            }
        }
    }
    out
}

/// Find the vignetting from the photos `imgs`, placed by `g` (photo pixel →
/// reference plane, as the composer uses them) with lens distortion `lenses`,
/// over the overlapping `pairs`. `fixed`: the photo whose gain stays 1.
/// `tilts`: also each photo's own gradient.
pub fn estimate(imgs: &[&Img], g: &[M3], lenses: &[Lens], pairs: &[(usize, usize)], fixed: usize, tilts: bool) -> Result<Vignetting, String> {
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
    // i, j, (u, v) in photo i, (u, v) in photo j, ln I_i − ln I_j
    let mut rows: Vec<(usize, usize, (f64, f64), (f64, f64), f64)> = Vec::new();
    for &(i, j) in pairs {
        let (hi, wi) = (imgs[i].h, imgs[i].w);
        let (hj, wj) = (imgs[j].h, imgs[j].w);
        for ([x, y], [xj, yj]) in overlap_grid((hi, wi), (hj, wj), &(super::inv(&g[j]) * g[i]), lenses[i], lenses[j]) {
            let (Some(vi), Some(vj)) = (value(i, x, y), value(j, xj, yj)) else { continue };
            rows.push((i, j, uv(x, y, hi, wi), uv(xj, yj, hj, wj), vi.ln() - vj.ln()));
        }
    }
    if rows.len() < 50 {
        return Err(format!("Too little flat overlap to measure ({} points).", rows.len()));
    }
    // Unknowns: G_0 … G_{n−1}, b1, b2, b3, then (with tilts) t_0u, t_0v, t_1u …;
    // G_fixed = 0 (a heavy row), a light pull of b and of the tilts towards 0.
    let nt = if tilts { 2 * n } else { 0 };
    let m = n + 3 + nt;
    let tu = |i: usize| n + 3 + 2 * i;
    let r2 = |p: (f64, f64)| p.0 * p.0 + p.1 * p.1;
    let row_of = |&(i, j, pi, pj, _): &(usize, usize, (f64, f64), (f64, f64), f64)| -> Vec<(usize, f64)> {
        let mut row = vec![(i, 1.0), (j, -1.0)];
        let (ri, rj) = (r2(pi), r2(pj));
        for e in 0..3 {
            row.push((n + e, ri.powi(e as i32 + 1) - rj.powi(e as i32 + 1)));
        }
        if tilts {
            row.extend([(tu(i), pi.0), (tu(i) + 1, pi.1), (tu(j), -pj.0), (tu(j) + 1, -pj.1)]);
        }
        row
    };
    let predict = |x: &DVector<f64>, r: &(usize, usize, (f64, f64), (f64, f64), f64)| row_of(r).iter().map(|&(u, c)| x[u] * c).sum::<f64>();
    // Robust least squares (Huber, 0.03 in ln: about 3 % of brightness).
    // `b_fixed`: the fall-off held (a heavy pull); `t_held`: the tilts held at
    // these values (all of them, in the order of the unknowns), else free.
    let solve = |b_fixed: Option<[f64; 3]>, t_held: Option<&[f64]>| -> Result<DVector<f64>, String> {
        let mut x = DVector::<f64>::zeros(m);
        let mut wts = vec![1.0; rows.len()];
        for _ in 0..8 {
            let mut a = DMatrix::<f64>::zeros(m, m);
            let mut rhs = DVector::<f64>::zeros(m);
            for (k, r) in rows.iter().enumerate() {
                let row = row_of(r);
                let (w, d) = (wts[k], r.4);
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
                match b_fixed {
                    Some(b) => {
                        a[(n + e, n + e)] += 1e9;
                        rhs[n + e] += 1e9 * b[e];
                    }
                    None => a[(n + e, n + e)] += ridge,
                }
            }
            // About a hundredth of what a photo's own overlaps say about its gradient:
            // decides only what the overlaps cannot (a gradient common to all photos).
            for u in n + 3..m {
                match t_held {
                    Some(t) => {
                        a[(u, u)] += 1e9;
                        rhs[u] += 1e9 * t[u - n - 3];
                    }
                    None => a[(u, u)] += 4e-3 * rows.len() as f64 / n as f64,
                }
            }
            x = a.lu().solve(&rhs).ok_or("The fit failed.")?;
            for (k, r) in rows.iter().enumerate() {
                let res = (r.4 - predict(&x, r)).abs();
                wts[k] = if res < 0.03 { 1.0 } else { 0.03 / res };
            }
        }
        Ok(x)
    };
    // First the lens's fall-off and the brightness, as without gradients. Then
    // in turns the gradients (the fall-off held) and the fall-off (the gradients
    // held): in a row of photos a gradient growing from photo to photo looks in
    // the overlaps just like stronger vignetting, so they are never free together;
    // the turns undo what the robust weights did to the first fall-off, when
    // overlaps disagreed for the gradients not yet taken out.
    let zeros = vec![0.0; nt];
    let mut x = solve(None, Some(&zeros))?;
    if tilts {
        for _ in 0..3 {
            x = solve(Some([x[n], x[n + 1], x[n + 2]]), None)?;
            let t: Vec<f64> = (n + 3..m).map(|u| x[u]).collect();
            x = solve(None, Some(&t))?;
        }
        x = solve(Some([x[n], x[n + 1], x[n + 2]]), None)?;
    }
    let b = [x[n], x[n + 1], x[n + 2]];
    let mut res: Vec<f64> = rows.iter().map(|r| (r.4 - predict(&x, r)).abs()).collect();
    res.sort_by(|p, q| p.total_cmp(q));
    let spread = res[res.len() / 2];
    // A plausible fall-off: brightest at the centre, corners not darker than 3 EV.
    let worst = (1..=10).map(|k| ln_falloff(&b, k as f64 / 10.0 * 1.0)).fold(f64::MAX, f64::min);
    let rising = (1..=10).any(|k| ln_falloff(&b, k as f64 / 10.0) > ln_falloff(&b, (k - 1) as f64 / 10.0) + 0.02);
    if worst < -3.0 * std::f64::consts::LN_2 || rising {
        return Err("The overlaps do not show a plausible vignetting (moving clouds or light?).".into());
    }
    let tilts = (0..n)
        .map(|i| {
            if !tilts {
                return [0.0; 2];
            }
            let t = [x[tu(i)], x[tu(i) + 1]];
            let k = (MAX_TILT / t[0].hypot(t[1]).max(1e-12)).min(1.0);
            [t[0] * k, t[1] * k]
        })
        .collect();
    let gains = (0..n).map(|i| (-x[i]).exp()).collect();
    Ok(Vignetting { b, gains, tilts, samples: rows.len(), spread })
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
