//! Points placed by hand decide how two photos lie on each other, also where
//! the automatic pairs of those photos say otherwise (issue #10). On made-up
//! panoramas whose true directions are known.

use panostitch::gui::stitch::{relayout, PairRes, Params};
use panostitch::stitcher::{apply_h, inv, kmat, stars::rotation_from_points, LensFit, Model, Pt, M3};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::sync::Arc;

const SIZE: (usize, usize) = (700, 1000);
const F: f64 = 1100.0;

/// Photo → world.
fn cam(yaw: f64, pitch: f64) -> M3 {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let ry = M3::new(y.cos(), 0.0, y.sin(), 0.0, 1.0, 0.0, -y.sin(), 0.0, y.cos());
    let rx = M3::new(1.0, 0.0, 0.0, 0.0, p.cos(), p.sin(), 0.0, -p.sin(), p.cos());
    ry * rx
}

fn k() -> M3 {
    kmat(F, [(SIZE.1 as f64 + 1.0) / 2.0, (SIZE.0 as f64 + 1.0) / 2.0])
}

/// Up to `n` points seen in both photos, `noise` px off.
fn points(r: &mut ChaCha8Rng, a: &M3, b: &M3, n: usize, noise: f64) -> (Vec<Pt>, Vec<Pt>) {
    let h = k() * b.transpose() * a * inv(&k());
    let (mut p, mut q) = (vec![], vec![]);
    for _ in 0..20 * n {
        let (x, y) = (r.gen_range(1.0..SIZE.1 as f64), r.gen_range(1.0..SIZE.0 as f64));
        let front = (b.transpose() * a * inv(&k()) * nalgebra::Vector3::new(x, y, 1.0))[2] > 0.1;
        let (u, v) = apply_h(&h, x, y);
        if front && p.len() < n && u > 1.0 && v > 1.0 && u < SIZE.1 as f64 && v < SIZE.0 as f64 {
            let mut e = || r.gen_range(-noise..=noise);
            p.push([x + e(), y + e()]);
            q.push([u + e(), v + e()]);
        }
    }
    (p, q)
}

fn pair(i: usize, j: usize, p: (Vec<Pt>, Vec<Pt>), manual: bool) -> PairRes {
    let h = rotation_from_points(&p.0, &p.1, SIZE, SIZE, F, F).unwrap();
    let n = p.0.len();
    PairRes { i, j, p1: Arc::new(p.0), p2: Arc::new(p.1), h, inl: Arc::new((0..n).collect()), ok: true, listed: true, msg: String::new(), stars: false, manual }
}

/// What is made up: photos in two rows of `COLS`; the automatic pairs between
/// `moved` and the other photos put them `off` degrees to the side (those to
/// `but` are right), and `n` points by hand, `noise` px off and within `spread`
/// of the overlap, tie photo `x` to photo `to`.
struct Case {
    moved: Vec<usize>,
    but: Vec<usize>,
    off: f64,
    hand: Vec<(usize, usize, usize, f64, f64)>,
}

const COLS: usize = 6;

fn make(c: &Case, seed: u64) -> (Vec<M3>, Vec<PairRes>) {
    let mut r = ChaCha8Rng::seed_from_u64(seed);
    let at = |i: usize| ((i % COLS) as f64 * 28.0, if i < COLS { 0.0 } else { -22.0 });
    let cams: Vec<M3> = (0..2 * COLS).map(|i| cam(at(i).0, at(i).1)).collect();
    let mut pairs = vec![];
    for i in 0..cams.len() {
        for j in i + 1..cams.len() {
            let wrong = c.moved.contains(&i) != c.moved.contains(&j) && !c.but.contains(&i) && !c.but.contains(&j);
            let side = |q: usize| if wrong && c.moved.contains(&q) { cam(at(q).0 + c.off, at(q).1) } else { cams[q] };
            let p = points(&mut r, &side(i), &side(j), 150, 0.7);
            if p.0.len() >= 40 {
                pairs.push(pair(i, j, p, false));
            }
        }
    }
    for &(x, to, n, noise, spread) in &c.hand {
        let (i, j) = (x.min(to), x.max(to));
        let mut p = points(&mut r, &cams[i], &cams[j], 400, noise);
        let q0 = p.0[0];
        let near: Vec<usize> = (0..p.0.len()).filter(|&t| (p.0[t][0] - q0[0]).hypot(p.0[t][1] - q0[1]) <= spread).take(n).collect();
        p = (near.iter().map(|&t| p.0[t]).collect(), near.iter().map(|&t| p.1[t]).collect());
        pairs.retain(|q| (q.i, q.j) != (i, j));
        pairs.push(pair(i, j, p, true));
        pairs.sort_by_key(|q| (q.i, q.j));
    }
    (cams, pairs)
}

/// How far (px) the placement puts photo `a` against photo `b` from the truth.
fn off_by(g: &[M3], cams: &[M3], a: usize, b: usize) -> f64 {
    let mut r = ChaCha8Rng::seed_from_u64(9);
    let (p, q) = points(&mut r, &cams[a], &cams[b], 60, 0.0);
    let h = inv(&g[b]) * g[a];
    p.iter().zip(&q).map(|(p, q)| { let (u, v) = apply_h(&h, p[0], p[1]); (u - q[0]).hypot(v - q[1]) }).sum::<f64>() / p.len() as f64
}

fn place(c: &Case, seed: u64, p: &Params) -> (Vec<M3>, Vec<M3>, Vec<(usize, usize)>, String) {
    let (cams, mut pairs) = make(c, seed);
    let (l, note) = relayout(&vec![SIZE; cams.len()], &[], &mut pairs, Some(5), p);
    (l.unwrap().g, cams, pairs.iter().filter(|q| !q.ok).map(|q| (q.i, q.j)).collect(), note)
}

/// Four careful clicks anywhere in the overlap.
fn clicks(x: usize, to: usize) -> (usize, usize, usize, f64, f64) {
    (x, to, 4, 1.5, 2000.0)
}

/// The photos tied by hand lie on each other, the wrong links (`off` degrees,
/// 19 px each) pull the other neighbours (`near`) less than half as far as they
/// did, and the other photos stay where they were (a weak wrong link that is
/// left bends the common focal length a little).
fn check(what: &str, c: &Case, near: &[(usize, usize)], p: &Params) {
    for seed in 0..8 {
        let (g, cams, rejected, note) = place(c, seed, p);
        let test = |a: usize, b: usize, limit: f64| {
            let d = off_by(&g, &cams, a, b);
            assert!(d < limit, "{what} {}°, run {seed}: photos {a}–{b} are {d:.1} px off (limit {limit}); rejected {rejected:?};{note}", c.off);
        };
        c.hand.iter().for_each(|h| test(h.0, h.1, 10.0));
        near.iter().for_each(|&(a, b)| test(a, b, 9.5 * c.off));
        [(4, 10), (3, 9), (4, 5)].iter().for_each(|&(a, b)| test(a, b, 4.0));
    }
}

#[test]
fn points_by_hand_decide_against_wrong_pairs() {
    let p = Params::default();
    for off in [1.0, 3.0, 8.0] {
        // Some of a photo's links are right, the others wrong in the same way.
        let some = |hand| Case { moved: vec![8], but: vec![9, 3], off, hand };
        check("some links wrong", &some(vec![clicks(8, 2)]), &[(8, 9), (8, 3)], &p);
        // All links of a photo with few links are wrong.
        check("corner photo", &Case { moved: vec![6], but: vec![], off, hand: vec![clicks(6, 1)] }, &[(6, 0)], &p);
        // All links of a photo are wrong: points to two neighbours say that it is this one.
        check("two neighbours", &Case { moved: vec![8], but: vec![], off, hand: vec![clicks(8, 2), clicks(8, 9)] }, &[(8, 3)], &p);
    }
}

#[test]
fn points_by_hand_decide_without_the_refinement() {
    for (model, refine) in [(Model::Homography, false), (Model::Similarity, false)] {
        let p = Params { model, refine, lens_fit: LensFit::Off, ..Default::default() };
        let c = Case { moved: vec![8], but: vec![], off: 3.0, hand: vec![clicks(8, 2)] };
        for seed in 0..8 {
            let (g, cams, _, _) = place(&c, seed, &p);
            let d = off_by(&g, &cams, 8, 2);
            assert!(d < 4.0, "{model:?}, run {seed}: {d:.1} px off");
        }
    }
}

/// Points that agree with the other pairs, also clumsy ones close together, do no harm.
#[test]
fn points_by_hand_do_not_spoil_a_good_placement() {
    for spread in [40.0, 2000.0] {
        let c = Case { moved: vec![], but: vec![], off: 0.0, hand: vec![(8, 2, 4, 2.0, spread)] };
        for seed in 0..8 {
            let (g, cams, rejected, note) = place(&c, seed, &Params::default());
            assert!(rejected.is_empty(), "{rejected:?}");
            assert!(note.contains("Your control points fit within"), "{note}");
            for (a, b) in [(8, 2), (8, 9), (8, 3)] {
                let d = off_by(&g, &cams, a, b);
                assert!(d < 1.5, "run {seed}, within {spread} px: {d:.2} px off");
            }
        }
    }
}

/// Points that mark different things in the two photos are reported.
#[test]
fn misplaced_points_are_reported() {
    let c = Case { moved: vec![], but: vec![], off: 0.0, hand: vec![clicks(8, 2)] };
    let (cams, mut pairs) = make(&c, 1);
    let q = pairs.iter_mut().find(|q| q.manual).unwrap();
    let p: Vec<Pt> = q.p2.iter().enumerate().map(|(k, p)| [p[0] + if k % 2 == 0 { 60.0 } else { -60.0 }, p[1]]).collect();
    q.p2 = Arc::new(p);
    let (l, note) = relayout(&vec![SIZE; cams.len()], &[], &mut pairs, Some(5), &Params::default());
    // … and do not decide: everything stays in its place.
    assert!(pairs.iter().all(|q| q.ok), "{note}");
    assert!(off_by(&l.unwrap().g, &cams, 8, 2) < 3.0);
    assert!(note.contains("check that each one marks the same thing"), "{note}");
}

/// `cargo test --release --test by_hand -- --ignored --nocapture`: the errors left in many situations.
#[test]
#[ignore]
fn measure() {
    let p = Params::default();
    let show = |what: &str, c: &Case, look: &[(usize, usize)]| {
        let mut v: Vec<Vec<f64>> = vec![vec![]; look.len()];
        let mut rej = vec![];
        for seed in 0..20 {
            let (g, cams, r, _) = place(c, seed, &p);
            look.iter().zip(&mut v).for_each(|(&(a, b), v)| v.push(off_by(&g, &cams, a, b)));
            rej.push(r.len());
        }
        let t: Vec<String> = look.iter().zip(&v).map(|(l, v)| format!("{}-{}: {:.1} (worst {:.1}) px", l.0, l.1, v.iter().sum::<f64>() / v.len() as f64, v.iter().cloned().fold(0.0, f64::max))).collect();
        println!("{what}: {} rejected {:.1}", t.join(", "), rej.iter().sum::<usize>() as f64 / 20.0);
    };
    for (n, spread) in [(0, 0.0), (2, 2000.0), (4, 2000.0), (8, 2000.0), (4, 100.0), (4, 40.0)] {
        println!("--- {n} points within {spread} px, each up to 1.5 px off");
        let hand = (n > 0).then_some((8, 2, n, 1.5, spread));
        for off in [0.0, 0.1, 0.2, 0.3, 0.5, 1.0, 3.0, 8.0] {
            show(&format!("one photo {off}°"), &Case { moved: vec![8], but: vec![], off, hand: hand.into_iter().collect() }, &[(8, 2), (8, 9), (7, 1), (10, 4)]);
        }
        for off in [0.3, 1.0, 3.0] {
            show(&format!("corner photo {off}°"), &Case { moved: vec![6], but: vec![], off, hand: hand.map(|h| (6, 1, h.2, h.3, h.4)).into_iter().collect() }, &[(6, 1), (6, 0), (6, 7), (7, 1), (10, 4)]);
            show(&format!("only some links {off}°"), &Case { moved: vec![8], but: vec![9, 3], off, hand: hand.into_iter().collect() }, &[(8, 2), (8, 9), (7, 1), (10, 4)]);
            show(&format!("group 6-8 {off}°"), &Case { moved: vec![6, 7, 8], but: vec![], off, hand: hand.into_iter().collect() }, &[(8, 2), (8, 9), (7, 1), (6, 0), (10, 4)]);
        }
    }
}
