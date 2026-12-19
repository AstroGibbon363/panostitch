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

/// Length (px at the working size) a trail must have, and of the window that
/// follows it along its line.
const LINE: f64 = 31.0;
const WINDOW: usize = 91;

/// The trails in a photo's sky. Faint satellites and bright aircraft (also
/// dashed, from their blinking lights), meteors too; stars, the Milky Way and
/// the landscape are not trails.
///
/// Every straight line across the sky is summed (a Radon transform, on a
/// small copy): a trail adds up over its whole length, the noise only as its
/// square root, so trails fainter than the noise of one pixel show. Where
/// along its line a trail runs is then found at the working size.
pub fn find(img: &Img) -> Vec<Trail> {
    if img.h < 64 || img.w < 64 {
        return Vec::new();
    }
    // The sky only (and not right at its edge: the horizon is a long line too).
    let (sky, _) = crate::stacker::detect_sky(img, 96, None, 0.01);
    if !sky.any() {
        return Vec::new();
    }
    // Work at about 1000–2000 px.
    let k = if img.h.max(img.w) > 2400 { 2 } else { 1 };
    let small = if k > 1 { crate::image::block_average(img, k) } else { img.clone() };
    let (h, w) = (small.h, small.w);
    let l = small.luminance();
    let bg = blur(&l, 4.0);
    let r0: Vec<f32> = l.px.iter().zip(&bg.px).map(|(a, b)| a - b).collect();
    let sample: Vec<f32> = r0.iter().step_by(7).copied().collect();
    let sigma = crate::image::median_mad(&sample).1.max(1e-6);
    // Stars clipped: a trail is long, a star is not; together they must not add up.
    let r: Vec<f32> = r0.iter().map(|v| v.clamp(-5.0 * sigma, 5.0 * sigma)).collect();
    // Open sky also by its stars: the horizon search alone takes grass, a
    // field or a road for sky in photos of the ground (a panorama's lower
    // rows), and their texture has lines. Where no stars show, no trails.
    let stars = super::solve::sky_mask(&small);
    if !stars.any() {
        return Vec::new();
    }
    let allowed = |y: usize, x: usize| -> bool {
        let (sy, sx) = (y * sky.h / h, x * sky.w / w);
        let star_sky = stars.at((y * stars.h / h).min(stars.h - 1), (x * stars.w / w).min(stars.w - 1));
        star_sky && (sy.saturating_sub(1)..=(sy + 1).min(sky.h - 1)).all(|yy| (sx.saturating_sub(1)..=(sx + 1).min(sky.w - 1)).all(|xx| sky.at(yy, xx)))
    };
    // Nothing near what is clearly darker than the sky around it either: the
    // sky between treetops, beside a trunk or a wire (their edges are lines).
    let m = Gray::from_vec(h, w, (0..h * w).map(|p| if allowed(p / w, p % w) { 1.0 } else { 0.0 }).collect());
    let lm = Gray::from_vec(h, w, l.px.iter().zip(&m.px).map(|(a, b)| a * b).collect());
    let (bl, bm) = (blur(&lm, 25.0), blur(&m, 25.0));
    let dark = Gray::from_vec(h, w, (0..h * w).map(|p| if bm.px[p] > 0.05 && l.px[p] < bl.px[p] / bm.px[p] - 6.0 * sigma { 1.0 } else { 0.0 }).collect());
    // Also against the sky's level taken from the brighter part of the
    // surroundings (per 32-px cell its upper quartile, then the brightest of
    // the cells around): a tree crown that the sky region takes in, larger
    // than the average above, pulls that average down to its own level.
    let dark = {
        const C: usize = 32;
        let (ch, cw) = (h.div_ceil(C), w.div_ceil(C));
        let q: Vec<f32> = (0..ch * cw)
            .into_par_iter()
            .map(|c| {
                let (cy, cx) = (c / cw, c % cw);
                let mut v: Vec<f32> = (cy * C..((cy + 1) * C).min(h)).flat_map(|y| (cx * C..((cx + 1) * C).min(w)).map(move |x| y * w + x)).filter(|&p| m.px[p] > 0.5).map(|p| l.px[p]).collect();
                if v.len() < C * C / 4 {
                    return f32::NAN;
                }
                let k = v.len() * 3 / 4;
                *v.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1
            })
            .collect();
        let level = |y: usize, x: usize| -> f32 {
            let (cy, cx) = (y / C, x / C);
            let mut best = f32::NAN;
            for yy in cy.saturating_sub(1)..=(cy + 1).min(ch - 1) {
                for xx in cx.saturating_sub(1)..=(cx + 1).min(cw - 1) {
                    let v = q[yy * cw + xx];
                    if v.is_finite() && !(v <= best) {
                        best = v;
                    }
                }
            }
            best
        };
        Gray::from_vec(h, w, (0..h * w).map(|p| { let s = level(p / w, p % w); if dark.px[p] > 0.5 || (m.px[p] > 0.5 && s.is_finite() && l.px[p] < s - 6.0 * sigma) { 1.0 } else { 0.0 } }).collect())
    };
    let near_dark = blur(&dark, 3.0);
    let rs = Gray::from_vec(h, w, (0..h * w).map(|p| if m.px[p] > 0.5 && near_dark.px[p] < 0.003 { r[p] } else { f32::NAN }).collect());
    // Whole lines (long trails), and lines within overlapping tiles (short ones: meteors).
    let mut lines = radon_peaks(&rs, 0, 0, h, w, 640.0);
    let t = (h.max(w) / 3).max(256);
    let step = t / 2;
    let mut y0 = 0;
    while y0 + step < h || y0 == 0 {
        let mut x0 = 0;
        while x0 + step < w || x0 == 0 {
            lines.extend(radon_peaks(&rs, y0, x0, (y0 + t).min(h), (x0 + t).min(w), 256.0));
            x0 += step;
        }
        y0 += step;
    }
    // Each line at the working size: where along it the trail runs.
    let mut found: Vec<(Pt, Pt)> = Vec::new();
    for (th, rho) in lines.drain(..) {
        found.extend(segments(&rs, th, rho));
    }
    // Pieces of one line (an aircraft's dashes, a trail crossing a bright star)
    // joined; pieces inside a longer one's band (a line crossing it at a slant) dropped.
    let join = |found: Vec<(Pt, Pt)>| -> Vec<(Pt, Pt)> {
        let mut merged = join_collinear(found, 3.0, 200.0 / k as f64);
        merged.sort_by(|p, q| seg_len(q).total_cmp(&seg_len(p)));
        let mut kept: Vec<(Pt, Pt)> = Vec::new();
        for sg in merged {
            if !kept.iter().any(|big| inside(big, &sg, 4.0)) {
                kept.push(sg);
            }
        }
        kept
    };
    let trail_like = |&(a, b): &(Pt, Pt)| -> bool {
        if ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt() < LINE {
            return false;
        }
        // Bright on even sky. A dark line (a tree trunk, a wire) or the edge
        // of something dark leaves a bright fringe after the filter too, but
        // with a darker core or side beside it.
        let p = profile(&r0, h, w, a, b);
        let peak = p[10..=14].iter().fold(f32::MIN, |m, &v| m.max(v));
        let low = p.iter().fold(f32::MAX, |m, &v| m.min(v));
        // A narrow peak over the same sky on both sides (not a step in
        // brightness, as along the horizon's glow or a lit edge).
        let (sl, sr) = (&p[0..6], &p[19..25]);
        let side: Vec<f32> = sl.iter().chain(sr).copied().collect();
        let base = side.iter().sum::<f32>() / 12.0;
        let sd = (side.iter().map(|v| (v - base).powi(2)).sum::<f32>() / 11.0).sqrt().max(1e-9);
        let step = (sl.iter().sum::<f32>() - sr.iter().sum::<f32>()).abs() / 6.0;
        let rise = peak - base;
        peak > 0.0 && low > -0.6 * peak && rise > 4.0 * sd && step < 0.35 * rise && !beside_dark(&l.px, h, w, a, b, sigma) && !band_share(&dark, a, b, 8.0, 0.03)
    };
    let mut good: Vec<(Pt, Pt)> = join(found).into_iter().filter(trail_like).collect();
    // Short bright trails (a satellite's flare, a meteor): summed along a whole
    // line across the sky they drown in the noise of the rest of it. Checked
    // on their own: joined to a line found there, which may run on past the
    // trail into empty sky, they would fail with it.
    good.extend(join(streaks(&r0, &rs, sigma)).into_iter().filter(trail_like));
    // One trail found by both searches: the longer kept. (Their directions
    // may differ by a few degrees: a short piece's is less certain.)
    good.sort_by(|p, q| seg_len(q).total_cmp(&seg_len(p)));
    let mut kept: Vec<(Pt, Pt)> = Vec::new();
    for sg in good {
        if !kept.iter().any(|big| near_line(big, &sg, 4.0, 12.0)) {
            kept.push(sg);
        }
    }
    kept.into_iter()
        .map(|(a, b)| {
            let wd = width_of(&r0, h, w, a, b, sigma);
            Trail { a: [a[0] * k as f64, a[1] * k as f64], b: [b[0] * k as f64, b[1] * k as f64], width: (wd * k as f64).clamp(4.0, 60.0), on: true, manual: false }
        })
        .collect()
}

/// Lines (angle of the normal, distance from the origin; px at the size of
/// `r`) along which the sky (`r`; NaN: not sky) is clearly brighter.
fn radon_peaks(r: &Gray, y0: usize, x0: usize, y1: usize, x1: usize, size: f64) -> Vec<(f64, f64)> {
    // On a copy about `size` px across (the sums keep a trail's light).
    let f = ((y1 - y0).max(x1 - x0) as f64 / size).ceil().max(1.0) as usize;
    let (h, w) = ((y1 - y0) / f, (x1 - x0) / f);
    let mut v = vec![f32::NAN; h * w];
    for y in 0..h {
        for x in 0..w {
            let (mut s, mut n) = (0.0f32, 0);
            for yy in y0 + y * f..y0 + (y + 1) * f {
                for xx in x0 + x * f..x0 + (x + 1) * f {
                    let q = r.at(yy, xx);
                    if q.is_finite() {
                        s += q;
                        n += 1;
                    }
                }
            }
            if n * 2 > f * f {
                v[y * w + x] = s / n as f32;
            }
        }
    }
    let pts: Vec<(f32, f32, f32)> = (0..h * w).filter(|&p| v[p].is_finite()).map(|p| ((p % w) as f32 + 0.5, (p / w) as f32 + 0.5, v[p])).collect();
    if pts.len() < 1000 {
        return Vec::new();
    }
    // Angles fine enough that the longest line stays within a pixel.
    let diag = ((h * h + w * w) as f64).sqrt();
    let na = (std::f64::consts::PI * diag / 1.5).ceil() as usize;
    let nr = 2 * diag.ceil() as usize + 3;
    let off = diag.ceil() + 1.0;
    // Per angle: sum and count per distance; scored by sum ÷ √count.
    let acc: Vec<Vec<f32>> = (0..na)
        .into_par_iter()
        .map(|a| {
            let th = std::f64::consts::PI * a as f64 / na as f64;
            let (c, s) = (th.cos() as f32, th.sin() as f32);
            let mut sum = vec![0.0f32; nr];
            let mut cnt = vec![0u32; nr];
            for &(x, y, q) in &pts {
                let b = (x * c + y * s + off as f32).round() as usize;
                sum[b] += q;
                cnt[b] += 1;
            }
            // Short lines (corners) are left out: too few pixels to tell.
            sum.iter().zip(&cnt).map(|(&s, &n)| if n >= 40 { s / (n as f32).sqrt() } else { 0.0 }).collect()
        })
        .collect();
    // The noise of the scores (they are correlated, as the noise is).
    let all: Vec<f32> = acc.iter().flat_map(|row| row.iter().copied().filter(|&z| z != 0.0)).step_by(3).collect();
    if all.len() < 1000 {
        return Vec::new();
    }
    let (med, sd) = crate::image::median_mad(&all);
    let thr = med + 7.0 * sd.max(1e-9);
    // The strongest lines, each with the scores near it taken out.
    let mut cand: Vec<(f32, usize, usize)> = acc.iter().enumerate().flat_map(|(a, row)| row.iter().enumerate().filter(|(_, &z)| z > thr).map(move |(b, &z)| (z, a, b))).collect();
    cand.sort_by(|p, q| q.0.total_cmp(&p.0));
    let mut out: Vec<(usize, usize)> = Vec::new();
    let da = (na as f64 * 2.0 / 180.0).ceil() as i64; // 2°
    for (_, a, b) in cand {
        let near = out.iter().any(|&(a2, b2)| {
            let d = (a as i64 - a2 as i64).rem_euclid(na as i64);
            let d = d.min(na as i64 - d);
            d <= da && (b as i64 - b2 as i64).abs() <= 6
        });
        if !near {
            out.push((a, b));
            if out.len() >= 30 {
                break;
            }
        }
    }
    out.into_iter()
        .map(|(a, b)| {
            let th = std::f64::consts::PI * a as f64 / na as f64;
            // Back to `r`: x·cos + y·sin = ρ, with pixel centres at (x + 0.5)·f, from (x0, y0).
            let rho = (b as f64 - off) * f as f64 + x0 as f64 * th.cos() + y0 as f64 * th.sin();
            (th, rho)
        })
        .collect()
}

/// Short bright trails: pixels well above the sky (`r`, the sky minus its
/// background; only where `allowed` is not NaN) that join into a long, thin
/// shape. A star is round; two stars side by side are not long and thin.
/// A thin trail is brighter in some pixels than in others (it crosses them
/// at a slant), so a shape starts at 4σ and grows through 2σ.
fn streaks(r: &[f32], allowed: &Gray, sigma: f32) -> Vec<(Pt, Pt)> {
    let (h, w) = (allowed.h, allowed.w);
    let (seed, thr) = (4.0 * sigma, 2.0 * sigma);
    let mut seen = vec![false; h * w];
    let mut out = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut comp: Vec<usize> = Vec::new();
    for p0 in 0..h * w {
        if seen[p0] || r[p0] <= seed || !allowed.px[p0].is_finite() {
            continue;
        }
        // The connected bright pixels (8 neighbours).
        comp.clear();
        stack.push(p0);
        seen[p0] = true;
        while let Some(p) = stack.pop() {
            comp.push(p);
            let (y, x) = (p / w, p % w);
            for yy in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for xx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let q = yy * w + xx;
                    if !seen[q] && r[q] > thr && allowed.px[q].is_finite() {
                        seen[q] = true;
                        stack.push(q);
                    }
                }
            }
            if comp.len() > 20_000 {
                break; // a bright area, not a trail
            }
        }
        if comp.len() < 12 || comp.len() > 20_000 {
            stack.clear();
            continue;
        }
        // Its shape: the spread along and across its main direction.
        let n = comp.len() as f64;
        let (mx, my) = comp.iter().fold((0.0, 0.0), |(sx, sy), &p| (sx + (p % w) as f64 + 0.5, sy + (p / w) as f64 + 0.5));
        let (mx, my) = (mx / n, my / n);
        let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
        for &p in &comp {
            let (dx, dy) = ((p % w) as f64 + 0.5 - mx, (p / w) as f64 + 0.5 - my);
            sxx += dx * dx;
            syy += dy * dy;
            sxy += dx * dy;
        }
        let (sxx, syy, sxy) = (sxx / n, syy / n, sxy / n);
        let tr = sxx + syy;
        let det = sxx * syy - sxy * sxy;
        let disc = (tr * tr / 4.0 - det).max(0.0).sqrt();
        let (l1, l2) = (tr / 2.0 + disc, (tr / 2.0 - disc).max(0.0));
        let ang = 0.5 * (2.0 * sxy).atan2(sxx - syy);
        let u = [ang.cos(), ang.sin()];
        let along: Vec<f64> = comp.iter().map(|&p| ((p % w) as f64 + 0.5 - mx) * u[0] + ((p / w) as f64 + 0.5 - my) * u[1]).collect();
        let (t0, t1) = along.iter().fold((f64::MAX, f64::MIN), |(lo, hi), &t| (lo.min(t), hi.max(t)));
        // Long (a third of a trail's minimum length: the pieces of one trail
        // are joined afterwards) and thin (spread along ≥ 5 × across).
        if t1 - t0 >= LINE / 3.0 && l1.sqrt() >= 5.0 * l2.sqrt().max(0.5) {
            out.push(([mx + t0 * u[0], my + t0 * u[1]], [mx + t1 * u[0], my + t1 * u[1]]));
        }
    }
    out
}

/// The ends of a trail found from `a` to `b` along `line` (the window runs
/// past them): where a short window drops below half the trail's level.
fn ends(line: &[f32], a: usize, b: usize) -> (usize, usize) {
    let mean = |lo: usize, hi: usize| -> f32 {
        let f: Vec<f32> = line[lo..hi.min(line.len())].iter().copied().filter(|v| v.is_finite()).collect();
        if f.is_empty() { 0.0 } else { f.iter().sum::<f32>() / f.len() as f32 }
    };
    let half = WINDOW / 2;
    let level = if b > a + 2 * half + 10 { mean(a + half, b - half) } else { mean(a, b + 1) };
    if level <= 0.0 {
        return (a, b);
    }
    let k = 15;
    let s = (a..(a + WINDOW).min(b)).find(|&i| mean(i.saturating_sub(k), i + k + 1) > 0.5 * level).unwrap_or(a);
    let e = (b.saturating_sub(WINDOW).max(s)..=b).rev().find(|&i| mean(i.saturating_sub(k), i + k + 1) > 0.5 * level).unwrap_or(b);
    (s, e.max(s))
}

/// Where along the line x·cos θ + y·sin θ = ρ (and up to 2 px beside it, to
/// meet the line exactly) the sky `r` is clearly brighter: the pieces of a trail.
fn segments(r: &Gray, th: f64, rho: f64) -> Vec<(Pt, Pt)> {
    let (c, s) = (th.cos(), th.sin());
    // Points on the line, 1 px apart.
    let (u, n) = ([-s, c], [c, s]);
    let p0 = [rho * c, rho * s];
    let diag = ((r.h * r.h + r.w * r.w) as f64).sqrt();
    let at = |t: f64, d: f64| -> f32 {
        let (x, y) = (p0[0] + t * u[0] + d * n[0], p0[1] + t * u[1] + d * n[1]);
        if x < 0.0 || y < 0.0 || x >= r.w as f64 || y >= r.h as f64 { f32::NAN } else { r.at(y as usize, x as usize) }
    };
    let ts: Vec<f64> = (-(diag as i64)..=diag as i64).map(|t| t as f64).collect();
    // The best offset across (the peak's distance is rounded).
    let best = (-4..=4)
        .map(|d| d as f64 * 0.5)
        .max_by(|&a, &b| {
            let m = |d: f64| ts.iter().map(|&t| at(t, d)).filter(|v| v.is_finite()).sum::<f32>();
            m(a).total_cmp(&m(b))
        })
        .unwrap_or(0.0);
    let line: Vec<f32> = ts.iter().map(|&t| { let v = [at(t, best - 0.7), at(t, best), at(t, best + 0.7)]; let f: Vec<f32> = v.into_iter().filter(|v| v.is_finite()).collect(); if f.is_empty() { f32::NAN } else { f.iter().sum::<f32>() / f.len() as f32 } }).collect();
    // The same beside it: what the window gives on plain sky.
    let beside: Vec<f32> = ts.iter().map(|&t| { let v = [at(t, best + 12.0), at(t, best - 12.0), at(t, best + 18.0), at(t, best - 18.0)]; let f: Vec<f32> = v.into_iter().filter(|v| v.is_finite()).collect(); if f.is_empty() { f32::NAN } else { f[0] } }).collect();
    let window = |v: &[f32]| -> Vec<f32> {
        let half = WINDOW / 2;
        (0..v.len())
            .map(|i| {
                let lo = i.saturating_sub(half);
                let hi = (i + half + 1).min(v.len());
                let f: Vec<f32> = v[lo..hi].iter().copied().filter(|v| v.is_finite()).collect();
                if f.len() * 2 < WINDOW || !v[i].is_finite() { f32::NAN } else { f.iter().sum::<f32>() / f.len() as f32 }
            })
            .collect()
    };
    let (wl, wb) = (window(&line), window(&beside));
    let bs: Vec<f32> = wb.iter().copied().filter(|v| v.is_finite()).collect();
    if bs.len() < WINDOW {
        return Vec::new();
    }
    let (bm, bsd) = crate::image::median_mad(&bs);
    // Stretches above 1.5σ that reach 3σ somewhere (a faint trail fades in
    // and out of the noise along its length).
    let (thr, low) = (bm + 3.0 * bsd.max(1e-9), bm + 1.5 * bsd.max(1e-9));
    let mut out = Vec::new();
    let mut start: Option<(usize, bool)> = None;
    for i in 0..=wl.len() {
        let v = if i < wl.len() { wl[i] } else { f32::NAN };
        match start {
            None if v > low => start = Some((i, v > thr)),
            Some((a, strong)) if v > low => start = Some((a, strong || v > thr)),
            Some((a, strong)) => {
                // The window reaches up to half its length past the trail's
                // ends (a bright trail): painting a little more sky over is
                // harmless, leaving an end of a trail is not.
                let (a, b) = ends(&line, a, i - 1);
                let (t0, t1) = (ts[a], ts[b]);
                if strong && t1 - t0 >= LINE {
                    let p = |t: f64| [p0[0] + t * u[0] + best * n[0], p0[1] + t * u[1] + best * n[1]];
                    out.push((p(t0), p(t1)));
                }
                start = None;
            }
            None => {}
        }
    }
    out
}

fn seg_len(s: &(Pt, Pt)) -> f64 {
    (s.1[0] - s.0[0]).hypot(s.1[1] - s.0[1])
}

/// Both ends of `s` within `tol` px of the segment `big` (across and along).
fn inside(big: &(Pt, Pt), s: &(Pt, Pt), tol: f64) -> bool {
    let l = seg_len(big).max(1e-9);
    let u = [(big.1[0] - big.0[0]) / l, (big.1[1] - big.0[1]) / l];
    let near = |p: Pt| {
        let (dx, dy) = (p[0] - big.0[0], p[1] - big.0[1]);
        let t = dx * u[0] + dy * u[1];
        (-dx * u[1] + dy * u[0]).abs() <= tol && t >= -tol && t <= l + tol
    };
    near(s.0) && near(s.1)
}

/// Both ends of `s` within `across` px of the line through `big`, and
/// within `along` px past its ends.
fn near_line(big: &(Pt, Pt), s: &(Pt, Pt), across: f64, along: f64) -> bool {
    let l = seg_len(big).max(1e-9);
    let u = [(big.1[0] - big.0[0]) / l, (big.1[1] - big.0[1]) / l];
    let near = |p: Pt| {
        let (dx, dy) = (p[0] - big.0[0], p[1] - big.0[1]);
        let t = dx * u[0] + dy * u[1];
        (-dx * u[1] + dy * u[0]).abs() <= across && t >= -along && t <= l + along
    };
    near(s.0) && near(s.1)
}

/// Segments on one line (directions within 2°, `off` px apart across, `gap`
/// px apart along) joined into one.
fn join_collinear(mut v: Vec<(Pt, Pt)>, off: f64, gap: f64) -> Vec<(Pt, Pt)> {
    let dir = |s: &(Pt, Pt)| {
        let (dx, dy) = (s.1[0] - s.0[0], s.1[1] - s.0[1]);
        let l = (dx * dx + dy * dy).sqrt().max(1e-9);
        [dx / l, dy / l]
    };
    loop {
        let mut done = true;
        'outer: for i in 0..v.len() {
            for j in i + 1..v.len() {
                let (u, q) = (dir(&v[i]), dir(&v[j]));
                if (u[0] * q[0] + u[1] * q[1]).abs() < (2f64).to_radians().cos() {
                    continue;
                }
                let a = v[i].0;
                let along = |p: Pt| (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1];
                let across = |p: Pt| (-(p[0] - a[0]) * u[1] + (p[1] - a[1]) * u[0]).abs();
                if across(v[j].0) > off || across(v[j].1) > off {
                    continue;
                }
                let (i0, i1) = (0.0, along(v[i].1));
                let (j0, j1) = (along(v[j].0).min(along(v[j].1)), along(v[j].0).max(along(v[j].1)));
                if j0 > i1 + gap || j1 < i0 - gap {
                    continue;
                }
                let (lo, hi) = (i0.min(j0), i1.max(j1));
                let at = |t: f64| [a[0] + t * u[0], a[1] + t * u[1]];
                v[i] = (at(lo), at(hi));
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

/// Something clearly darker than the sky lies along the line, within 15 px:
/// the silhouette of a branch, a trunk or a wire, whose straight edge against
/// a bright sky looks like a line. A trail crosses open sky, where nothing is
/// far darker than the sky beside it (stars are brighter, not darker).
fn beside_dark(l: &[f32], h: usize, w: usize, a: Pt, b: Pt, sigma: f32) -> bool {
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let len = t.length();
    let mut v: Vec<f32> = Vec::new();
    for k in 0..=len.ceil() as usize {
        for d in -15i64..=15 {
            let (x, y) = (a[0] + k as f64 * u[0] + d as f64 * n[0], a[1] + k as f64 * u[1] + d as f64 * n[1]);
            if x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h {
                v.push(l[y as usize * w + x as usize]);
            }
        }
    }
    if v.len() < 100 {
        return true;
    }
    let mut s = v.clone();
    s.sort_by(|p, q| p.total_cmp(q));
    // The sky's level: the brighter part of the band (a silhouette may fill
    // most of it; the trail itself is narrow).
    let sky = s[s.len() * 3 / 4];
    let dark = v.iter().filter(|&&x| x < sky - 8.0 * sigma).count();
    dark as f64 > 0.02 * v.len() as f64
}

/// More than `share` of the band `half` px either side of the line a → b is
/// set in `mask` (here: clearly darker than the open sky around it, which a
/// band mostly filled by a tree's silhouette cannot tell by itself).
fn band_share(mask: &Gray, a: Pt, b: Pt, half: f64, share: f64) -> bool {
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let (mut hit, mut all) = (0usize, 0usize);
    for k in 0..=t.length().ceil() as usize {
        for d in -(half as i64)..=half as i64 {
            let (x, y) = (a[0] + k as f64 * u[0] + d as f64 * n[0], a[1] + k as f64 * u[1] + d as f64 * n[1]);
            if x >= 0.0 && y >= 0.0 && (x as usize) < mask.w && (y as usize) < mask.h {
                all += 1;
                if mask.at(y as usize, x as usize) > 0.5 {
                    hit += 1;
                }
            }
        }
    }
    hit as f64 > share * all as f64
}

/// Width of a trail (px at the working size): where its profile across stays
/// above a fifth of its peak, plus a margin for the glow.
fn width_of(r: &[f32], h: usize, w: usize, a: Pt, b: Pt, sigma: f32) -> f64 {
    let prof = profile(r, h, w, a, b);
    let peak = prof[10..=14].iter().fold(0.0f32, |m, &v| m.max(v));
    let lim = (0.2 * peak).max(0.5 * sigma);
    let mut half = 1i64;
    for d in 1..=12i64 {
        if prof[(12 + d) as usize] > lim || prof[(12 - d) as usize] > lim {
            half = d;
        }
    }
    2.0 * half as f64 + 3.0
}

/// The profile across a line, −12 … 12 px: medians along it.
fn profile(r: &[f32], h: usize, w: usize, a: Pt, b: Pt) -> Vec<f32> {
    let t = Trail { a, b, width: 0.0, on: true, manual: false };
    let (u, n) = t.frame();
    let len = t.length();
    (-12i64..=12)
        .map(|d| {
            // Every pixel along it (the median of a few is too noisy for a faint trail).
            let m = len.ceil().max(2.0) as usize;
            let mut v: Vec<f32> = (0..m)
                .filter_map(|k| {
                    let s = len * (k as f64 + 0.5) / m as f64;
                    let (x, y) = (a[0] + s * u[0] + d as f64 * n[0], a[1] + s * u[1] + d as f64 * n[1]);
                    (x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h).then(|| r[y as usize * w + x as usize])
                })
                .collect();
            if v.is_empty() { 0.0 } else { crate::image::median(&mut v) }
        })
        .collect()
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
