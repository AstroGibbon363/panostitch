//! Matching frames of a night sky by their star patterns.
//!
//! Corner features fail on the sky: every star looks like every other star,
//! and a sky without a horizon has little else. But turning the camera keeps
//! the angles between stars, and so does the turning of the sky between two
//! shots. So the stars of each frame become directions (rays, from the focal
//! length), triangles of neighbouring stars are compared by their side angles,
//! and RANSAC finds the rotation most star pairs agree on.

use super::{Pt, M3};
use crate::image::{Gray, Img};
use nalgebra::Vector3;
use rayon::prelude::*;

type V3 = Vector3<f64>;

/// Stars used per frame (brightest, spread over the frame).
pub const SKY_STARS: usize = 150;
/// Neighbours per star that form its triangles.
const NEIGHBOURS: usize = 6;

/// Star positions (1-based pixels) in the sky part of a photo, brightest first,
/// spread over a 6×6 grid so that every overlap has its share.
pub fn sky_stars(img: &Img) -> Vec<Pt> {
    let (h, w) = (img.h, img.w);
    if h < 64 || w < 64 {
        return vec![];
    }
    // Sky only: lights, grass and leaves make "stars" that move with the ground.
    let (mask, _) = crate::stacker::detect_sky(img, 32, None, 0.0);
    let (mh, mw) = (mask.h, mask.w);
    let mut wt = Gray::filled(h, w, 0.0);
    wt.px.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        let my = (y * mh / h).min(mh - 1);
        for (x, p) in row.iter_mut().enumerate() {
            if mask.v[my * mw + (x * mw / w).min(mw - 1)] {
                *p = 1.0;
            }
        }
    });
    let stars = crate::stacker::detect_stars(img, &wt);
    let (gx, gy) = (6usize, 6usize);
    let quota = SKY_STARS / (gx * gy) + 1;
    let mut used = vec![0usize; gx * gy];
    let (mut pick, mut rest) = (Vec::new(), Vec::new());
    for s in &stars {
        let cx = ((s.x / w as f64 * gx as f64) as usize).min(gx - 1);
        let cy = ((s.y / h as f64 * gy as f64) as usize).min(gy - 1);
        if used[cy * gx + cx] < quota && pick.len() < SKY_STARS {
            used[cy * gx + cx] += 1;
            pick.push([s.x, s.y]);
        } else {
            rest.push([s.x, s.y]);
        }
    }
    let extra = SKY_STARS.saturating_sub(pick.len()).min(rest.len());
    pick.extend_from_slice(&rest[..extra]);
    pick
}

/// The sky part of a photo (reduced), as `sky_stars` finds it.
pub fn sky_part(img: &Img) -> crate::image::Bits {
    crate::stacker::detect_sky(img, 32, None, 0.0).0
}

/// Which of the points `p` (1-based pixels of an h×w photo) lie in its sky part.
pub fn in_sky(sky: &crate::image::Bits, p: &[Pt], h: usize, w: usize) -> Vec<bool> {
    let at = |v: f64, n: usize, m: usize| (((v - 0.5).max(0.0) / n as f64 * m as f64) as usize).min(m - 1);
    p.iter().map(|q| sky.at(at(q[1], h, sky.h), at(q[0], w, sky.w))).collect()
}

/// The stars of one frame as rays, with their triangles, for a given focal length.
pub struct SkyIndex {
    px: Vec<Pt>,
    v: Vec<V3>,
    /// (side angles, shortest first; the vertices opposite them), sorted by the longest side.
    tris: Vec<([f64; 3], [usize; 3])>,
    c: Pt,
    f: f64,
    size: (usize, usize),
}

fn ray(p: Pt, c: Pt, f: f64) -> V3 {
    V3::new(p[0] - c[0], p[1] - c[1], f).normalize()
}

impl SkyIndex {
    /// `px`: star positions of an h×w image; `f`: its focal length in pixels.
    pub fn new(px: &[Pt], h: usize, w: usize, f: f64) -> Self {
        let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
        let v: Vec<V3> = px.iter().map(|&p| ray(p, c, f)).collect();
        let ang = |a: usize, b: usize| v[a].dot(&v[b]).clamp(-1.0, 1.0).acos();
        let n = v.len();
        let mut set = std::collections::HashSet::new();
        for i in 0..n {
            let mut idx: Vec<usize> = (0..n).filter(|&k| k != i).collect();
            idx.sort_by(|&a, &b| ang(i, a).total_cmp(&ang(i, b)));
            let nb = &idx[..NEIGHBOURS.min(idx.len())];
            for a in 0..nb.len() {
                for b in a + 1..nb.len() {
                    let mut t = [i, nb[a], nb[b]];
                    t.sort_unstable();
                    set.insert(t);
                }
            }
        }
        let min_side = 6.0 / f; // too small a triangle has no shape to compare
        let mut tris: Vec<([f64; 3], [usize; 3])> = set
            .into_iter()
            .filter_map(|[i, j, k]| {
                let mut s = [(ang(j, k), i), (ang(i, k), j), (ang(i, j), k)];
                s.sort_by(|a, b| a.0.total_cmp(&b.0));
                (s[0].0 >= min_side).then_some(([s[0].0, s[1].0, s[2].0], [s[0].1, s[1].1, s[2].1]))
            })
            .collect();
        tris.sort_by(|a, b| a.0[2].total_cmp(&b.0[2]));
        Self { px: px.to_vec(), v, tris, c, f, size: (h, w) }
    }

    pub fn len(&self) -> usize {
        self.v.len()
    }

    pub fn is_empty(&self) -> bool {
        self.v.is_empty()
    }

    /// Whether the ray `d` (in this camera's frame) lands inside the image, `margin` px from the border.
    fn sees(&self, d: &V3, margin: f64) -> bool {
        if d[2] <= 0.0 {
            return false;
        }
        let (x, y) = (self.c[0] + self.f * d[0] / d[2], self.c[1] + self.f * d[1] / d[2]);
        let (h, w) = (self.size.0 as f64, self.size.1 as f64);
        x >= margin && x <= w - margin && y >= margin && y <= h - margin
    }
}

/// Rotation R with R·b ≈ a (least squares, Kabsch).
pub(crate) fn kabsch(a: &[V3], b: &[V3]) -> M3 {
    let mut h = M3::zeros();
    for (x, y) in a.iter().zip(b) {
        h += x * y.transpose();
    }
    let svd = h.svd(true, true);
    let (u, vt) = (svd.u.unwrap(), svd.v_t.unwrap());
    let d = (u * vt).determinant().signum();
    u * M3::from_diagonal(&V3::new(1.0, 1.0, d)) * vt
}

/// Control points placed by hand: the rotation homography mapping pixels of the
/// second frame into the first (as `StarMatch::h`) that best fits points `p2`
/// onto `p1` (at least two). `size`: (h, w) of each frame; `f`: focal lengths (px).
pub fn rotation_from_points(p1: &[Pt], p2: &[Pt], size1: (usize, usize), size2: (usize, usize), f1: f64, f2: f64) -> Option<M3> {
    let n = p1.len().min(p2.len());
    if n < 2 {
        return None;
    }
    let c1 = [(size1.1 as f64 + 1.0) / 2.0, (size1.0 as f64 + 1.0) / 2.0];
    let c2 = [(size2.1 as f64 + 1.0) / 2.0, (size2.0 as f64 + 1.0) / 2.0];
    let mut a: Vec<V3> = p1[..n].iter().map(|&p| ray(p, c1, f1)).collect();
    let mut b: Vec<V3> = p2[..n].iter().map(|&p| ray(p, c2, f2)).collect();
    if n == 2 {
        // Two rays fix a rotation together with their cross product.
        let (ca, cb) = (a[0].cross(&a[1]), b[0].cross(&b[1]));
        if ca.norm() < 1e-9 || cb.norm() < 1e-9 {
            return None;
        }
        a.push(ca.normalize());
        b.push(cb.normalize());
    }
    let r = kabsch(&a, &b);
    let h = super::kmat(f1, c1) * r * super::inv(&super::kmat(f2, c2));
    h.iter().all(|v| v.is_finite()).then_some(h)
}

/// The centre of the star nearest to (x, y) within `r` px (image coordinates,
/// 1-based as everywhere): the brightest pixel, refined by the centroid of its
/// light above the local background. None when nothing there stands out (a
/// point on the ground), so the click is kept as it is.
pub fn snap_to_star(img: &Img, x: f64, y: f64, r: f64) -> Option<Pt> {
    let (w, h) = (img.w as i64, img.h as i64);
    let (cx, cy) = ((x - 1.0).round() as i64, (y - 1.0).round() as i64);
    let r = r.round().max(2.0) as i64;
    let lum = |xx: i64, yy: i64| crate::image::luminance(img.at(yy as usize, xx as usize));
    let mut vals = Vec::new();
    let mut best = (f32::MIN, 0i64, 0i64);
    for yy in (cy - r).max(0)..=(cy + r).min(h - 1) {
        for xx in (cx - r).max(0)..=(cx + r).min(w - 1) {
            let v = lum(xx, yy);
            vals.push(v);
            if v > best.0 {
                best = (v, xx, yy);
            }
        }
    }
    if vals.len() < 9 {
        return None;
    }
    vals.sort_by(|a, b| a.total_cmp(b));
    let bg = vals[vals.len() / 2];
    let mad = {
        let mut d: Vec<f32> = vals.iter().map(|v| (v - bg).abs()).collect();
        d.sort_by(|a, b| a.total_cmp(b));
        d[d.len() / 2].max(1e-6)
    };
    if best.0 - bg < 6.0 * 1.4826 * mad {
        return None;
    }
    let (mut sw, mut sx, mut sy) = (0.0f64, 0.0f64, 0.0f64);
    for yy in (best.2 - 2).max(0)..=(best.2 + 2).min(h - 1) {
        for xx in (best.1 - 2).max(0)..=(best.1 + 2).min(w - 1) {
            let v = (lum(xx, yy) - bg).max(0.0) as f64;
            sw += v;
            sx += v * xx as f64;
            sy += v * yy as f64;
        }
    }
    (sw > 0.0).then(|| [sx / sw + 1.0, sy / sw + 1.0])
}

/// Two frames matched by their stars.
#[derive(Clone, Debug)]
pub struct StarMatch {
    /// Maps pixels of the second frame into the first.
    pub h: M3,
    /// Matched stars: in the first frame, in the second.
    pub p1: Vec<Pt>,
    pub p2: Vec<Pt>,
    /// Mean distance (px) of the matched stars after the rotation.
    pub err: f64,
    /// Stars of either frame that fall into the other one (that could match).
    pub expected: usize,
}

/// At least this many stars must match.
pub const MIN_STARS: usize = 12;

/// Match frame b to frame a by star triangles. `tol` (px): how far apart
/// matched stars may be (lens distortion and the camera's model are not known yet).
pub fn match_stars(a: &SkyIndex, b: &SkyIndex, tol: f64) -> Result<StarMatch, String> {
    if a.len() < MIN_STARS || b.len() < MIN_STARS {
        return Err("too few stars".into());
    }
    let f = a.f.min(b.f);
    // Candidate star pairs: triangles of the same shape and size.
    let mut cand: Vec<(usize, usize)> = Vec::new();
    let mut same: Vec<([usize; 3], [usize; 3])> = Vec::new();
    for (sb, vb) in &b.tris {
        let t = 0.006 * sb[2] + tol / f;
        let lo = a.tris.partition_point(|x| x.0[2] < sb[2] - t);
        for (sa, va) in &a.tris[lo..] {
            if sa[2] > sb[2] + t {
                break;
            }
            if (sa[0] - sb[0]).abs() < t && (sa[1] - sb[1]).abs() < t {
                cand.extend((0..3).map(|q| (va[q], vb[q])));
                same.push((*va, *vb));
            }
        }
    }
    cand.sort_unstable();
    cand.dedup();
    if cand.len() < MIN_STARS {
        return Err("no matching star patterns".into());
    }
    let thr = tol / f;
    let cos_thr = thr.cos();
    // Each of the best turns is refined with every star (nearest neighbours under
    // it); the one that brings the most of them together counts.
    let mut best: Option<(Vec<(usize, usize)>, M3)> = None;
    for turn in best_turns(a, b, &same, &cand, thr) {
        if let Some((pairs, r)) = stars_under(a, b, turn, cos_thr) {
            if best.as_ref().is_none_or(|x| pairs.len() > x.0.len()) {
                best = Some((pairs, r));
            }
        }
    }
    let Some((pairs, r)) = best else {
        return Err("star patterns do not agree".into());
    };
    let n = pairs.len();
    // Stars of each frame that the other one sees.
    let margin = 12.0;
    let ea = a.v.iter().filter(|v| b.sees(&(r.transpose() * *v), margin)).count();
    let eb = b.v.iter().filter(|v| a.sees(&(r * *v), margin)).count();
    let expected = ea.min(eb);
    if n < MIN_STARS {
        return Err(format!("only {n} stars match"));
    }
    // A real overlap matches a good share of the stars in it; a chance alignment
    // of a few (or specks in the grass taken for stars) does not.
    let share = if n < 25 { 0.5 } else { 0.4 };
    if (n as f64) < share * expected as f64 {
        return Err(format!("only {n} of {expected} stars in the overlap match"));
    }
    let ka = super::kmat(a.f, a.c);
    let kb = super::kmat(b.f, b.c);
    let h = ka * r * super::inv(&kb);
    let p1: Vec<Pt> = pairs.iter().map(|p| a.px[p.0]).collect();
    let p2: Vec<Pt> = pairs.iter().map(|p| b.px[p.1]).collect();
    // Specks crowded into one small spot (a gap in the clouds, lit grass) fit
    // some turn by chance, each within the tolerance: nothing else holds it.
    if longest_spread(&p1) < CROWDED * tol {
        return Err(format!("the {n} matching stars lie too close together"));
    }
    let err = p1.iter().zip(&p2).map(|(x, y)| super::reproj_err(&h, *y, *x)).sum::<f64>() / n as f64;
    Ok(StarMatch { h, p1, p2, err, expected })
}

/// The stars of b that fall on a star of a under the turn `r`, which is refined
/// on them: (star of a, star of b) and the refined turn.
fn stars_under(a: &SkyIndex, b: &SkyIndex, mut r: M3, cos_thr: f64) -> Option<(Vec<(usize, usize)>, M3)> {
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for _ in 0..3 {
        pairs.clear();
        for (y, vb) in b.v.iter().enumerate() {
            let d = r * vb;
            let (mut bd, mut bx) = (-1.0, 0);
            for (x, va) in a.v.iter().enumerate() {
                let c = va.dot(&d);
                if c > bd {
                    bd = c;
                    bx = x;
                }
            }
            if bd > cos_thr {
                pairs.push((bx, y));
            }
        }
        // one star of a may only take one partner
        pairs.sort_unstable();
        pairs.dedup_by_key(|p| p.0);
        if pairs.len() < 3 {
            return None;
        }
        r = kabsch(&pairs.iter().map(|p| a.v[p.0]).collect::<Vec<_>>(), &pairs.iter().map(|p| b.v[p.1]).collect::<Vec<_>>());
    }
    Some((pairs, r))
}

/// Matching stars must spread over this many times the tolerance (standard
/// deviation along their longest direction). True links of real panoramas had 19
/// and more, false ones 10 to 11.
const CROWDED: f64 = 16.0;

/// Standard deviation of the points along the direction in which they spread most.
fn longest_spread(p: &[Pt]) -> f64 {
    let n = p.len() as f64;
    let (mx, my) = (p.iter().map(|q| q[0]).sum::<f64>() / n, p.iter().map(|q| q[1]).sum::<f64>() / n);
    let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);
    for q in p {
        let (x, y) = (q[0] - mx, q[1] - my);
        xx += x * x / n;
        xy += x * y / n;
        yy += y * y / n;
    }
    ((xx + yy + ((xx - yy).powi(2) + 4.0 * xy * xy).sqrt()) / 2.0).sqrt()
}

/// The turns from b to a that most star pairs agree on, the best first. Every
/// pair of triangles of the same shape (`same`) fixes a turn by itself, so each
/// is tried, and nothing depends on chance: among thousands of star pairs
/// (`cand`) often only one in 300 is right, which two random ones hit together
/// once in 90 000 tries. A small triangle gives the turn only roughly, so the
/// candidates are counted with a wide tolerance first and the best turns refined
/// on them.
fn best_turns(a: &SkyIndex, b: &SkyIndex, same: &[([usize; 3], [usize; 3])], cand: &[(usize, usize)], thr: f64) -> Vec<M3> {
    const KEPT: usize = 64;
    // Turns closer than this to a better one find the same stars.
    let apart = 1.0 + 2.0 * (3.0 * thr).cos();
    // a · (R b) is a sum of R's nine numbers times nine products of each candidate: those once, side by side.
    let prod: [Vec<f64>; 9] = std::array::from_fn(|k| cand.iter().map(|&(x, y)| a.v[x][k % 3] * b.v[y][k / 3]).collect());
    let count = |r: &M3, t: f64| {
        let c = t.cos();
        let [p0, p1, p2, p3, p4, p5, p6, p7, p8] = prod.each_ref().map(|p| &p[..cand.len()]);
        let m = r.as_slice();
        (0..cand.len()).map(|k| (m[0] * p0[k] + m[1] * p1[k] + m[2] * p2[k] + m[3] * p3[k] + m[4] * p4[k] + m[5] * p5[k] + m[6] * p6[k] + m[7] * p7[k] + m[8] * p8[k] > c) as u32).sum::<u32>() as usize
    };
    let mut turns: Vec<(usize, M3)> = same
        .iter()
        .filter_map(|(x, y)| {
            let (p, q) = (x.map(|k| a.v[k]), y.map(|k| b.v[k]));
            let r = kabsch(&p, &q);
            // (a mirrored triangle has the same sides, but no turn brings it over)
            let fits = p.iter().zip(&q).all(|(p, q)| p.dot(&(r * q)) > thr.cos());
            fits.then(|| (count(&r, 3.0 * thr), r))
        })
        .collect();
    turns.sort_by(|x, y| y.0.cmp(&x.0));
    let mut kept: Vec<M3> = Vec::new();
    for (_, r) in turns {
        // (the trace of a rotation by φ is 1 + 2 cos φ)
        if kept.iter().all(|k| (k.transpose() * r).trace() < apart) {
            kept.push(r);
            if kept.len() == KEPT {
                break;
            }
        }
    }
    let mut turns: Vec<(usize, M3)> = kept
        .into_iter()
        .map(|mut r| {
            for t in [3.0, 2.0, 1.5, 1.0, 1.0] {
                let c = (t * thr).cos();
                let (p, q): (Vec<V3>, Vec<V3>) = cand.iter().filter(|&&(x, y)| a.v[x].dot(&(r * b.v[y])) > c).map(|&(x, y)| (a.v[x], b.v[y])).unzip();
                if p.len() < 3 {
                    break;
                }
                r = kabsch(&p, &q);
            }
            (count(&r, thr), r)
        })
        .filter(|t| t.0 >= MIN_STARS / 2)
        .collect();
    turns.sort_by(|x, y| y.0.cmp(&x.0));
    turns.into_iter().map(|t| t.1).collect()
}

/// A photo's open sky and background (see `render::SkyAlign`).
pub fn sky_map(img: &Img) -> super::SkyMap {
    let open = sky_mask(img);
    let bg = sky_background(img, &open);
    super::SkyMap { open, bg }
}

/// The sky's background at 1/16 size: light pollution, airglow, gradients. Stars
/// are not in it, nor the glow around the bright ones (Jupiter's spans 300 px of
/// a 24 MP photo): the median over a tenth of the photo's width. Taken over
/// pairs of places opposite each other, both open sky, so that a gradient comes
/// out as it is also near the photo's edges and the trees.
pub fn sky_background(img: &Img, open: &crate::image::Bits) -> Img {
    const STEPS: isize = 4;
    let b = crate::image::resize(img, 1.0 / 16.0);
    let (h, w) = (b.h as isize, b.w as isize);
    let is_open: Vec<bool> = (0..b.h * b.w).map(|k| open.at((k / b.w * open.h / b.h).min(open.h - 1), (k % b.w * open.w / b.w).min(open.w - 1))).collect();
    let at = |y: isize, x: isize| (y >= 0 && x >= 0 && y < h && x < w && is_open[(y * w + x) as usize]).then(|| b.px[(y * w + x) as usize]);
    let r = (w as f64 / 20.0).max(1.0);
    let off = |k: isize| (k as f64 * r / STEPS as f64).round() as isize;
    let m = Img::from_fn(b.h, b.w, |y, x| {
        let (y, x) = (y as isize, x as isize);
        let mut v: [Vec<f32>; 3] = Default::default();
        for (dy, dx) in (-STEPS..=STEPS).flat_map(|a| (-STEPS..=STEPS).map(move |c| (off(a), off(c)))) {
            if let (Some(p), Some(_)) = (at(y + dy, x + dx), at(y - dy, x - dx)) {
                (0..3).for_each(|c| v[c].push(p[c]));
            }
        }
        if v[0].len() < 9 {
            return b.px[(y * w + x) as usize];
        }
        std::array::from_fn(|c| {
            let k = v[c].len() / 2;
            *v[c].select_nth_unstable_by(k, f32::total_cmp).1
        })
    });
    // Smoothed over the open sky only: dark trees must not reach into it.
    let on = |k: usize| is_open[k] as u8 as f32;
    let sum = crate::image::blur(&Img::from_fn(b.h, b.w, |y, x| m.at(y, x).map(|v| v * on(y * b.w + x))), 2.0);
    let n = crate::image::blur(&Gray::from_fn(b.h, b.w, |y, x| on(y * b.w + x)), 2.0);
    Img::from_fn(b.h, b.w, |y, x| if is_open[y * b.w + x] { sum.at(y, x).map(|v| v / n.at(y, x).max(1e-6)) } else { m.at(y, x) })
}

/// Memory (bytes) finding the stars of a photo, its sky or its place on the star
/// catalogue takes beside the photo: measured 16–20 per pixel. With one photo
/// per core that was 11 GB for 24 MP photos, and the system ended the program.
pub fn work_memory(img: &Img) -> f64 {
    24.0 * (img.w * img.h) as f64
}

/// Where a night photo shows open sky (true), at a quarter of its resolution:
/// the sky region above the horizon (`detect_sky`), without the silhouettes of
/// trees, poles and the like that rise into it (clearly darker than the sky
/// around them), and kept a margin away from all of them.
pub fn sky_mask(img: &Img) -> crate::image::Bits {
    let fg = ground_mask(img);
    let (h, w, fg) = (fg.h, fg.w, fg.v);
    // Open sky: at least `r` pixels from any foreground (silhouette edges are soft
    // and thin twigs are missed; near them the photo is better left as shot).
    let r = (w / 50).max(2);
    let grow = |m: &[bool], horizontal: bool| -> Vec<bool> {
        (0..h * w)
            .map(|k| {
                let (y, x) = (k / w, k % w);
                if horizontal {
                    (x.saturating_sub(r)..(x + r + 1).min(w)).any(|xx| m[y * w + xx])
                } else {
                    (y.saturating_sub(r)..(y + r + 1).min(h)).any(|yy| m[yy * w + x])
                }
            })
            .collect()
    };
    let near = grow(&grow(&fg, true), false);
    crate::image::Bits { w, h, v: near.iter().map(|&n| !n).collect() }
}

/// Where a night photo shows the foreground (true), at a quarter of its
/// resolution: below the horizon (`detect_sky`), and the silhouettes of trees,
/// poles and the like that rise into the sky (clearly darker than the sky
/// around them).
pub fn ground_mask(img: &Img) -> crate::image::Bits {
    let (region, _) = crate::stacker::detect_sky(img, 128, None, 0.0);
    let l = crate::image::blur(&crate::image::resize(&img.luminance(), 0.25), 1.0);
    let (h, w) = (l.h, l.w);
    let inr = |y: usize, x: usize| region.v[(y * region.h / h).min(region.h - 1) * region.w + (x * region.w / w).min(region.w - 1)];
    // Sky brightness per tile: a bright share of its sky pixels (trees in the tile do not pull it down);
    // tiles without enough sky take the tile above.
    let tile = 24usize;
    let (ty, tx) = (h.div_ceil(tile), w.div_ceil(tile));
    let mut bg = vec![f32::NAN; ty * tx];
    for a in 0..ty {
        for b in 0..tx {
            let mut v: Vec<f32> = Vec::new();
            for y in a * tile..((a + 1) * tile).min(h) {
                for x in b * tile..((b + 1) * tile).min(w) {
                    if inr(y, x) {
                        v.push(l.at(y, x));
                    }
                }
            }
            if v.len() >= tile * tile / 8 {
                let k = v.len() * 4 / 5;
                v.select_nth_unstable_by(k, |p, q| p.total_cmp(q));
                bg[a * tx + b] = v[k];
            }
        }
    }
    for a in 1..ty {
        for b in 0..tx {
            if bg[a * tx + b].is_nan() {
                bg[a * tx + b] = bg[(a - 1) * tx + b];
            }
        }
    }
    let fg: Vec<bool> = (0..h * w)
        .map(|k| {
            let (y, x) = (k / w, k % w);
            let b = bg[(y / tile) * tx + x / tile];
            !inr(y, x) || (b.is_finite() && l.at(y, x) < 0.7 * b)
        })
        .collect();
    crate::image::Bits { w, h, v: fg }
}
