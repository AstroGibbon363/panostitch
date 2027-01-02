//! Tests of the stacking engine on synthetic night landscapes (no files, no
//! window), the stitcher on crops of a synthetic scene, and the file formats.
//!
//! A scene: sky with stars that turn around a pole above the frame, a hilly dark
//! foreground that stays in place, background noise. Frames are made in memory
//! and handed to `stack` through its `loader`.

use panostitch::image::{blur, luminance, median_of, Bits, Gray, Img};
use panostitch::io;
use panostitch::stacker as sk;
use panostitch::stitcher as st;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::HashMap;

const H: usize = 300;
const W: usize = 420;

fn horizon_of(x: f64) -> f64 {
    0.62 * H as f64 + 18.0 * (x / 37.0).sin() + 10.0 * (x / 11.0 + 1.0).sin() // ground below
}

struct Scene {
    stars: Vec<(f64, f64, f64)>,
    ground: Gray,
}

fn randn(rng: &mut ChaCha8Rng) -> f64 {
    let u1: f64 = rng.gen_range(1e-12..1.0);
    let u2: f64 = rng.gen();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

fn scene(nstars: usize, seed: u64) -> Scene {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let stars = (0..nstars)
        .map(|_| {
            let x: f64 = rng.gen::<f64>() * 1.6 * W as f64 - 0.3 * W as f64;
            let y: f64 = rng.gen::<f64>() * 1.4 * H as f64 - 0.3 * H as f64;
            let f: f64 = 0.05 + rng.gen::<f64>().powi(4) * 1.5;
            (x, y, f)
        })
        .collect();
    let g = Gray::from_vec(H, W, (0..H * W).map(|_| rng.gen::<f32>()).collect());
    Scene { stars, ground: blur(&g, 2.0) }
}

/// Frame k: the stars turned by k·dθ around the pole, each a short arc (exposure fraction `expo`).
#[allow(clippy::too_many_arguments)]
fn frame(sc: &Scene, k: usize, dth: f64, expo: f64, seed: u64, fgain: f32, sigma: f64) -> Img {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let pole = (W as f64 / 2.0, -1.5 * H as f64);
    let mut img = Img::filled(H, W, [0.03, 0.035, 0.05]);
    let nsub = if expo > 0.0 { 6 } else { 1 };
    for &(x0, y0, f) in &sc.stars {
        for j in 0..nsub {
            let th = (k as f64 + expo * j as f64 / (nsub - 1).max(1) as f64) * dth;
            let (dx, dy) = (x0 - pole.0, y0 - pole.1);
            let x = pole.0 + th.cos() * dx - th.sin() * dy;
            let y = pole.1 + th.sin() * dx + th.cos() * dy;
            if !(4.0 <= x && x <= W as f64 - 4.0 && 4.0 <= y && y <= H as f64 - 4.0) {
                continue;
            }
            for yy in (y.floor() as i64 - 3)..=(y.floor() as i64 + 4) {
                for xx in (x.floor() as i64 - 3)..=(x.floor() as i64 + 4) {
                    if !(1 <= yy && yy <= H as i64 && 1 <= xx && xx <= W as i64) {
                        continue;
                    }
                    let v = (f / nsub as f64 * (-((xx as f64 - x).powi(2) + (yy as f64 - y).powi(2)) / (2.0 * sigma * sigma)).exp()) as f32;
                    let p = &mut img[((yy - 1) as usize, (xx - 1) as usize)];
                    p[0] += v;
                    p[1] += v;
                    p[2] += v;
                }
            }
        }
    }
    for y in 1..=H {
        for x in 1..=W {
            let p = &mut img[(y - 1, x - 1)];
            if y as f64 > horizon_of(x as f64) {
                let g = 0.008 + 0.02 * sc.ground.at(y - 1, x - 1);
                *p = [g, 0.9 * g, 0.8 * g];
            }
            let n = 0.002 * randn(&mut rng) as f32;
            *p = [(p[0] + n) * fgain, (p[1] + n) * fgain, (p[2] + n) * fgain];
        }
    }
    img
}

/// A configuration over K in-memory frames: paths "mem/f01" … with a loader.
fn memstack(imgs: Vec<Img>) -> (sk::StackConfig, HashMap<String, Img>, tempfile::TempDir) {
    let paths: Vec<String> = (1..=imgs.len()).map(|k| format!("mem/f{k:02}.tif")).collect();
    let lookup: HashMap<String, Img> = paths.iter().cloned().zip(imgs).collect();
    let dir = tempfile::tempdir().unwrap();
    let cfg = sk::StackConfig { stars: paths, output: dir.path().join("stacked.tif").to_string_lossy().to_string(), ..Default::default() };
    (cfg, lookup, dir)
}

fn line_sky() -> sk::Sky {
    sk::Sky { mode: sk::SkyMode::BoundaryLine, line: Some((0.0, 0.5, 1.0, 0.5)), gradient: 0.0, mask: Bits::new(0, 0), feather: 0.01 }
}

fn true_mask(rows: usize, cols: usize) -> Bits {
    Bits::from_fn(rows, cols, |r, c| ((r as f64 + 0.5) / rows as f64 * H as f64) < horizon_of((c as f64 + 0.5) / cols as f64 * W as f64))
}

fn no_progress(_: &str) -> Result<(), String> {
    Ok(())
}

fn run(cfg: &sk::StackConfig, lookup: &HashMap<String, Img>) -> sk::StackResult {
    let loader = |p: &str| lookup.get(p).cloned().ok_or_else(|| format!("no frame {p}"));
    sk::stack(cfg, false, &no_progress, Some(&loader)).unwrap()
}

#[test]
fn automatic_sky_detection() {
    let sc = scene(300, 1);
    let img = frame(&sc, 0, 0.004, 0.0, 100, 1.0, 1.1);
    let (mask, _) = sk::detect_sky(&img, 200, None, 0.01);
    let truth = true_mask(mask.h, mask.w);
    let acc = mask.v.iter().zip(truth.v.iter()).filter(|(a, b)| a == b).count() as f64 / mask.len() as f64;
    let ground_as_sky = mask.v.iter().zip(truth.v.iter()).filter(|(a, b)| **a && !**b).count() as f64 / truth.v.iter().filter(|b| !**b).count() as f64;
    eprintln!("sky detection: acc {acc:.3}, ground as sky {ground_as_sky:.4}");
    assert!(acc > 0.95);
    assert!(ground_as_sky < 0.02); // stays off the foreground
    // A frame that is all sky: everything is sky.
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    let sky_only = Img::from_vec(H, W, (0..H * W).map(|_| [0.03 + 0.002 * randn(&mut rng) as f32, 0.035, 0.05]).collect());
    let (m2, _) = sk::detect_sky(&sky_only, 100, None, 0.01);
    assert!(m2.count() as f64 / m2.len() as f64 > 0.97);
}

#[test]
fn mask_feather_inside_sky_only() {
    let m = Bits::from_fn(50, 100, |r, _| r < 25);
    let wm = sk::mask_weight(&m, 0.1);
    assert!((25..50).all(|r| (0..100).all(|c| wm.at(r, c) == 0.0))); // foreground untouched
    assert!((wm.at(0, 50) - 1.0).abs() < 1e-5);
    assert!(wm.at(23, 50) > 0.0 && wm.at(23, 50) < 0.5); // soft just inside the edge
    let w0 = sk::mask_weight(&m, 0.0);
    assert!((0..23).all(|r| (0..100).all(|c| w0.at(r, c) > 0.99)));
}

#[test]
fn trail_fades() {
    assert_eq!(sk::trail_fade(sk::Fade::Off, 5), vec![1.0; 5]);
    let (fin, fout, both) = (sk::trail_fade(sk::Fade::In, 9), sk::trail_fade(sk::Fade::Out, 9), sk::trail_fade(sk::Fade::Both, 9));
    assert!(fin.windows(2).all(|w| w[0] <= w[1]) && fin[8] == 1.0);
    assert!(fout.windows(2).all(|w| w[0] >= w[1]) && fout[0] == 1.0);
    assert!(both[0] < both[4] && both[8] < both[4] && both[4] == 1.0);
    let cfg = sk::StackConfig { motion_effect: true, ..Default::default() };
    assert_eq!(sk::fade_kind(&cfg), sk::Fade::In); // older projects
}

#[test]
fn align_stars_and_log() {
    let sc = scene(300, 1);
    let imgs: Vec<Img> = (1..=6).map(|k| frame(&sc, k, 0.002, 0.0, 100 + k as u64, 1.0, 1.1)).collect();
    let (mut cfg, lookup, _dir) = memstack(imgs);
    cfg.sky = line_sky();
    let r = run(&cfg, &lookup);
    eprintln!("{}", sk::report_text(&r.report));
    assert_eq!(r.report.iter().filter(|fi| fi.used()).count(), 6);
    assert!(r.report.iter().all(|fi| fi.status == sk::Status::Base || fi.err < 0.5));
    assert!(r.log.iter().any(|l| l.contains("Combined")) && r.log.last().unwrap().contains("in total"));
    assert!(std::path::Path::new(&cfg.output).is_file());
}

#[test]
fn star_trails_gap_filling() {
    // Point-like stars moving ~8 px per frame: dashes without gap filling.
    let sc = scene(300, 1);
    let dth = 0.015;
    let imgs: Vec<Img> = (0..8).map(|k| frame(&sc, k, dth, 0.0, 100 + k as u64, 1.0, 1.0)).collect();
    let (mut cfg0, lookup, _dir) = memstack(imgs);
    cfg0.composition = sk::Composition::StarTrails;
    cfg0.sky = line_sky();
    cfg0.reject.auto = false;
    cfg0.auto_brightness = false;
    cfg0.tone = sk::Tone::Linear;
    let mut cfg1 = cfg0.clone();
    cfg1.trails = (sk::Fade::Off, true);
    let r0 = run(&cfg0, &lookup);
    let r1 = run(&cfg1, &lookup);
    // Halfway between the positions of a bright star in frames 3 and 4.
    let pole = (W as f64 / 2.0, -1.5 * H as f64);
    let mut gains = Vec::new();
    for &(x0, y0, f) in sc.stars.iter().filter(|s| s.2 > 0.4) {
        let _ = f;
        let th = 3.5 * dth;
        let (dx, dy) = (x0 - pole.0, y0 - pole.1);
        let p = (pole.0 + th.cos() * dx - th.sin() * dy, pole.1 + th.sin() * dx + th.cos() * dy);
        let (x, y) = (p.0.round() as i64, p.1.round() as i64);
        if !(20 <= x && x <= W as i64 - 20 && 20 <= y && y as f64 <= 0.45 * H as f64) {
            continue;
        }
        let (yi, xi) = ((y - 1) as usize, (x - 1) as usize);
        gains.push(luminance(r1.raw.at(yi, xi)) / luminance(r0.raw.at(yi, xi)).max(1e-4));
    }
    let mg = median_of(gains.iter().copied());
    eprintln!("gap filling: n {} median gain {mg:.2}", gains.len());
    assert!(gains.len() >= 3);
    assert!(mg > 3.0); // the gap is filled
    assert!(r1.log.iter().any(|l| l.contains("Gap filling")));
    // The foreground is not touched by the trails.
    assert!((luminance(r1.raw.at(H - 6, 9)) - luminance(r0.raw.at(H - 6, 9))).abs() < 1e-4);
}

#[test]
fn foreground_image() {
    let sc = scene(300, 1);
    let imgs: Vec<Img> = (1..=5).map(|k| frame(&sc, k, 0.002, 0.0, 100 + k as u64, 1.0, 1.1)).collect();
    let fg = Img::filled(H, W, [0.2, 0.1, 0.05]); // a bright, brown "blue hour" ground
    let (mut cfg, mut lookup, _dir) = memstack(imgs);
    cfg.sky = sk::Sky { mode: sk::SkyMode::BoundaryLine, line: Some((0.0, 0.45, 1.0, 0.45)), gradient: 0.0, mask: Bits::new(0, 0), feather: 0.01 };
    cfg.auto_brightness = false;
    cfg.tone = sk::Tone::Linear;
    cfg.align_mode = sk::AlignMode::Accumulation;
    lookup.insert("mem/fg.tif".into(), fg);
    let mut c_match = cfg.clone();
    c_match.foreground = sk::Foreground { path: "mem/fg.tif".into(), match_brightness: true, ev: 0.0 };
    let mut c_raw = cfg.clone();
    c_raw.foreground = sk::Foreground { path: "mem/fg.tif".into(), match_brightness: false, ev: 1.0 };
    let r_match = run(&c_match, &lookup);
    let r_raw = run(&c_raw, &lookup);
    let r_none = run(&cfg, &lookup);
    let g = r_raw.raw.at(H - 4, 4);
    assert!((g[0] - 0.4).abs() < 0.004); // 2^1 × the foreground
    assert!((g[2] - 0.1).abs() < 0.002);
    assert!((g[0] / g[1] - 2.0).abs() < 0.02); // its colour
    // Matched: the brightness of the stacked ground.
    let lum_ground = |r: &sk::StackResult| -> f32 {
        let y0 = (0.47 * H as f64).round() as usize;
        median_of((y0..H).flat_map(|y| (0..W).map(move |x| (y, x))).map(|(y, x)| luminance(r.raw.at(y, x))))
    };
    let (a, b) = (lum_ground(&r_match), lum_ground(&r_none));
    assert!((a - b).abs() < 0.1 * b, "matched {a} vs stacked {b}");
    assert_eq!(r_match.raw.at(9, 9), r_none.raw.at(9, 9)); // the sky is the stack's
    let mut c_err = c_match.clone();
    c_err.sky.mode = sk::SkyMode::None;
    let loader = |p: &str| lookup.get(p).cloned().ok_or_else(|| format!("no frame {p}"));
    assert!(sk::stack(&c_err, false, &no_progress, Some(&loader)).is_err());
}

#[test]
fn automatic_sky_in_a_run() {
    let sc = scene(300, 1);
    let imgs: Vec<Img> = (1..=4).map(|k| frame(&sc, k, 0.002, 0.0, 100 + k as u64, 1.0, 1.1)).collect();
    let (mut cfg, lookup, _dir) = memstack(imgs);
    cfg.sky = sk::Sky { mode: sk::SkyMode::Automatic, line: None, gradient: 0.0, mask: Bits::new(0, 0), feather: 0.01 };
    cfg.align_mode = sk::AlignMode::Freeze;
    let r = run(&cfg, &lookup);
    let m = r.mask.as_ref().unwrap();
    let truth = true_mask(m.h, m.w);
    let acc = m.v.iter().zip(truth.v.iter()).filter(|(a, b)| a == b).count() as f64 / m.len() as f64;
    assert!(acc > 0.95);
    assert!(r.log.iter().any(|l| l.contains("Sky detected")));
}

#[test]
fn quick_preview_and_postprocessing() {
    let sc = scene(300, 1);
    let imgs: Vec<Img> = (1..=5).map(|k| frame(&sc, k, 0.002, 0.0, 100 + k as u64, 1.0, 1.1)).collect();
    let (mut cfg, lookup, _dir) = memstack(imgs);
    cfg.sky = line_sky();
    cfg.distortion = sk::Distortion::Complex;
    cfg.light_pollution.filter = sk::Pollution::Uneven;
    cfg.light_pollution.iaa = true;
    cfg.enhance_stars = (true, 50.0);
    cfg.bg_extraction = (true, 2);
    cfg.color_calibration = true;
    cfg.color_noise = (true, 50.0);
    cfg.tone = sk::Tone::Stretch;
    cfg.timelapse = (true, 3);
    cfg.color_space = sk::ColorSpace::AdobeRgb;
    let loader = |p: &str| lookup.get(p).cloned().ok_or_else(|| format!("no frame {p}"));
    let r = sk::stack(&cfg, true, &no_progress, Some(&loader)).unwrap();
    assert!(r.preview && r.saved.is_empty());
    assert!(r.background.is_some() && r.stretch.is_some());
    assert!(r.image.px.iter().all(|p| p.iter().all(|v| v.is_finite())));
}

// --------------------------------------------------------------------------
// Stitcher
// --------------------------------------------------------------------------

fn smooth_scene(h: usize, w: usize, seed: u64) -> Img {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let img = Img::from_vec(h, w, (0..h * w).map(|_| [rng.gen(), rng.gen(), rng.gen()]).collect());
    blur(&img, 2.0)
}

#[test]
fn even_out_finds_brightness_and_colour() {
    // Three overlapping photos of one scene: the second warmer and brighter,
    // the third darker and bluer (a phone changing exposure and white balance).
    let sc = smooth_scene(300, 900, 11);
    let k = [[1.0f32, 1.0, 1.0], [1.25, 1.0, 0.8], [0.7, 0.7, 0.9]];
    let x0 = [0usize, 250, 500];
    let mut imgs: Vec<Img> = (0..3).map(|i| sc.crop(0, 300, x0[i], x0[i] + 400).map(|c| [c[0] * k[i][0], c[1] * k[i][1], c[2] * k[i][2]])).collect();
    // Burnt-out spots in the second photo, and a passing cloud (brighter) in
    // part of the third: neither may pull the factors.
    for y in 100..140 {
        for x in 20..60 {
            imgs[1].set(y, x, [1.0, 1.0, 1.0]);
        }
    }
    for y in 0..300 {
        for x in 0..60 {
            let c = imgs[2].at(y, x);
            if y < 90 {
                imgs[2].set(y, x, [c[0] * 1.6, c[1] * 1.6, c[2] * 1.6]);
            }
        }
    }
    let mut rng = ChaCha8Rng::seed_from_u64(5);
    let mut pair = |i: usize, j: usize| {
        let (lo, hi) = (x0[j], x0[i] + 400);
        let mut pi = Vec::new();
        let mut pj = Vec::new();
        for _ in 0..300 {
            let x = rng.gen_range(lo + 5..hi - 5) as f64;
            let y = rng.gen_range(5..295) as f64;
            pi.push([x - x0[i] as f64 + 1.0, y + 1.0]);
            pj.push([x - x0[j] as f64 + 1.0, y + 1.0]);
        }
        (i, j, pi, pj)
    };
    let pairs = vec![pair(0, 1), pair(1, 2)];
    let refs: Vec<&Img> = imgs.iter().collect();
    let g = st::even_out(&refs, &pairs, 0);
    for i in 0..3 {
        for c in 0..3 {
            let want = 1.0 / k[i][c] as f64;
            assert!((g[i][c] / want - 1.0).abs() < 0.02, "photo {i} channel {c}: {} instead of {want}", g[i][c]);
        }
    }
    // A photo linked to nothing stays as it is.
    let g = st::even_out(&refs, &pairs[..1], 0);
    assert_eq!(g[2], [1.0; 3]);
}

#[test]
fn features_match_a_shift() {
    let sc = smooth_scene(400, 900, 3);
    let a = sc.crop(0, 400, 0, 500);
    let b = sc.crop(0, 400, 300, 800);
    let dp = st::DetectParams { scale: 1.0, nkeypoints: 1500, ..Default::default() };
    let (fa, fb) = (st::detect(&a, &dp), st::detect(&b, &dp));
    assert!(fa.pts.len() > 100 && fb.pts.len() > 100);
    let (pa, pb) = st::match_pair(&fa, &fb, 0.8, 0.35);
    assert!(pa.len() >= 20, "{} matches", pa.len());
    let (h, inl) = st::ransac(&pb, &pa, st::Model::Translation, 500, 3.0).unwrap();
    assert!(inl.len() >= 15);
    assert!((h[(0, 2)] - 300.0).abs() < 1.0 && h[(1, 2)].abs() < 1.0, "H = {h}");
    let (hh, inl2) = st::ransac(&pb, &pa, st::Model::Homography, 500, 3.0).unwrap();
    assert!(inl2.len() >= 15 && (hh[(0, 2)] - 300.0).abs() < 2.0);
    assert!(st::accept_pair(pa.len(), inl2.len(), &hh, 400, 500, 10, &inl2.iter().map(|&k| pb[k]).collect::<Vec<_>>()).0);
}

#[test]
fn stitch_three_crops() {
    let sc = smooth_scene(500, 1300, 5);
    let crops: Vec<Img> = (0..3).map(|k| sc.crop(0, 500, k * 400, k * 400 + 500)).collect();
    let mut log = Vec::new();
    for (proj, model, refine) in [
        (st::Projection::Rectilinear, st::Model::Translation, false),
        (st::Projection::Cylindrical, st::Model::Homography, true),
    ] {
        let p = st::StitchParams { projection: proj, model, refine, feature_scale: 1.0, nkeypoints: 2000, blend: st::Blend::Smart, ..Default::default() };
        let pano = st::stitch(&crops, &p, &mut |m| log.push(m)).unwrap();
        eprintln!("{proj:?}: {}×{}", pano.w, pano.h);
        assert!((pano.w as i64 - 1300).abs() < 40 && (pano.h as i64 - 500).abs() < 40, "{}×{}", pano.w, pano.h);
        let covered = pano.px.iter().filter(|p| luminance(**p) > 0.0).count() as f64 / pano.len() as f64;
        assert!(covered > 0.9);
    }
    assert!(log.iter().any(|l| l.contains("Pair 1-2")));
    assert!(log.iter().any(|l| l.contains("Pair 2-3")));
    // Every projection renders something finite.
    let (h, w) = (crops[0].h, crops[0].w);
    let g = vec![st::M3::identity()];
    for proj in st::Projection::ALL {
        let cp = st::ComposeParams { projection: proj, f: 600.0, c: [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0], scale: 0.25, ..Default::default() };
        let o = st::outline(&g[0], h, w, proj, 600.0, cp.c, st::Lens::new(0.0, 0.0, 600.0), 24);
        let (img, cov) = st::compose(&[&crops[0]], &g, st::bounds(&[o]), &cp, &[1.0], &[1.0], &[(h, w)], true);
        assert!(img.px.iter().all(|p| p.iter().all(|v| v.is_finite())), "{proj:?}");
        assert!(cov.unwrap().count() > 0, "{proj:?}");
    }
    let r = st::largest_rectangle(&Bits::from_fn(10, 10, |y, x| y >= 2 && x >= 3 && x < 8)).unwrap();
    assert_eq!(r, ((2, 9), (3, 7)));
}

#[test]
fn panorama_in_bands_matches_one_piece() {
    // Three overlapping crops placed by translation; one with a "moved" patch for the deghosting.
    let sc = smooth_scene(700, 1300, 8);
    let mut crops: Vec<Img> = (0..3).map(|k| sc.crop(0, 700, k * 400, k * 400 + 500)).collect();
    for y in 300..360 {
        for x in 420..480 {
            crops[1].px[y * 500 + x] = [0.9, 0.1, 0.1];
        }
    }
    let (h, w) = (700, 500);
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let g: Vec<st::M3> = (0..3).map(|k| st::M3::new(1.0, 0.0, 400.0 * k as f64, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0)).collect();
    let o: Vec<_> = g.iter().map(|gi| st::outline(gi, h, w, st::Projection::Cylindrical, 900.0, c, st::Lens::new(0.0, 0.0, 900.0), 24)).collect();
    let box_ = st::bounds(&o);
    let refs: Vec<&Img> = crops.iter().collect();
    // The same photos kept in half precision.
    let halves: Vec<panostitch::image::HalfImg> = crops.iter().map(panostitch::image::HalfImg::from_img).collect();
    let hrefs: Vec<&panostitch::image::HalfImg> = halves.iter().collect();
    let sizes = vec![(h, w); 3];
    for blend in [st::Blend::Feather, st::Blend::Smart] {
        let cp = st::ComposeParams { projection: st::Projection::Cylindrical, f: 900.0, c, blend, sharpness: 3.0, ..Default::default() };
        let (whole, _) = st::compose(&refs, &g, box_, &cp, &[1.0; 3], &[1.0; 3], &sizes, false);
        let mut banded = Img::new(whole.h, whole.w);
        let mut nb = 0;
        let (bw, bh) = st::compose_bands(&hrefs, &g, box_, &cp, &[1.0; 3], &[1.0; 3], &sizes, 128, false, &mut |y0, band, _| {
            banded.px[y0 * band.w..(y0 + band.h) * band.w].copy_from_slice(&band.px);
            nb += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!((bw, bh), (whole.w, whole.h));
        assert!(nb >= 5, "{nb} bands");
        let diff: Vec<f32> = whole.px.iter().zip(&banded.px).map(|(a, b)| (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f32::max)).collect();
        let max = diff.iter().cloned().fold(0.0, f32::max);
        let mean = diff.iter().sum::<f32>() / diff.len() as f32;
        eprintln!("{blend:?}: max {max:.4}, mean {mean:.6}");
        // Feathering is the same pixel for pixel (up to half precision); the smart blend nearly so.
        let (lim_max, lim_mean) = if blend == st::Blend::Feather { (0.002, 0.0005) } else { (0.05, 0.002) };
        assert!(max < lim_max && mean < lim_mean, "{blend:?}: max {max}, mean {mean}");
    }
}

// --------------------------------------------------------------------------
// File formats
// --------------------------------------------------------------------------

#[test]
fn file_round_trips() {
    let img = smooth_scene(40, 60, 9);
    let dir = tempfile::tempdir().unwrap();
    for ext in ["tif", "png", "jpg", "bmp", "fits", "xisf"] {
        let p = dir.path().join(format!("t.{ext}")).to_string_lossy().to_string();
        io::save_panorama(&p, &img).unwrap();
        let back = io::load_any(&p, &io::LoadOptions::default()).unwrap();
        assert_eq!((back.h, back.w), (40, 60), "{ext}");
        let err: f32 = back.px.iter().zip(img.px.iter()).map(|(a, b)| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()).sum::<f32>() / (3 * img.len()) as f32;
        let tol = if ext == "jpg" { 0.03 } else if ext == "bmp" { 0.005 } else { 1e-3 };
        assert!(err < tol, "{ext}: mean error {err}");
    }
    assert!(io::is_astro("a.FITS") && io::is_raw("x.NEF") && !io::is_image("x.txt"));
    assert!(st::auto_stretch(&img, 0.25, 2.8).2 == 1.0);
    assert_eq!(st::lum_histogram(&img, 16).len(), 16);
}

/// Long background jobs must not hold up the window thread's own (small)
/// parallel work: they run in a separate, low-priority pool.
#[test]
fn background_work_does_not_block_the_window_thread() {
    use rayon::prelude::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    // Occupy every worker of the background pool until told to stop.
    panostitch::sys::background(move || {
        (0..4 * rayon::current_num_threads()).into_par_iter().for_each(|_| {
            while !s.load(Ordering::Relaxed) {
                std::hint::spin_loop();
            }
        })
    });
    std::thread::sleep(Duration::from_millis(200));
    let t = Instant::now();
    let sum: u64 = (0..100_000u64).into_par_iter().map(|x| x % 7).sum();
    let took = t.elapsed();
    stop.store(true, Ordering::Relaxed);
    assert_eq!(sum, (0..100_000u64).map(|x| x % 7).sum::<u64>());
    assert!(took < Duration::from_secs(1), "window-side work waited {took:?}");
}

/// An alignment that flips, folds or hugely scales the frame is refused: stars
/// from a tripod or a mount only shift, turn and scale a little. (A degenerate
/// fit on a few repeated stars once smeared a whole frame across the stack.)
#[test]
fn implausible_alignments_are_refused() {
    let m = |a: [f64; 9]| st::M3::from_row_slice(&a);
    let w = 3000;
    assert!(sk::plausible_warp(&m([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]), w).is_ok());
    // A small turn and shift, and a 180° turn (meridian flip), are fine.
    let (c, s) = (0.02f64.cos(), 0.02f64.sin());
    assert!(sk::plausible_warp(&m([c, -s, 12.0, s, c, -7.0, 0.0, 0.0, 1.0]), w).is_ok());
    assert!(sk::plausible_warp(&m([-1.0, 0.0, 3000.0, 0.0, -1.0, 2000.0, 0.0, 0.0, 1.0]), w).is_ok());
    // A mirror image, a 3× scale and the folded transform seen in a real stack are not.
    assert!(sk::plausible_warp(&m([-1.0, 0.0, 3000.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]), w).is_err());
    assert!(sk::plausible_warp(&m([3.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 1.0]), w).is_err());
    assert!(sk::plausible_warp(&m([-1.0565, -0.7797, -0.00047, 2.9394, 2.1693, 0.0013, 2241.8, 100.0, 1.0]).transpose(), w).is_err());
}

// ---------------------------------------------------------------------------
// Night-sky panoramas: star matching, zoom groups, the turning sky
// ---------------------------------------------------------------------------

type V3 = nalgebra::Vector3<f64>;

fn rot(axis: [f64; 3], deg: f64) -> st::M3 {
    st::rodrigues(&(V3::new(axis[0], axis[1], axis[2]).normalize() * deg.to_radians()))
}

/// Pixel (1-based) of world direction `d` in a camera turned by `r` (world → camera) with focal `f`, if in an h×w frame.
fn project(r: &st::M3, d: &V3, f: f64, h: usize, w: usize) -> Option<st::Pt> {
    let c = r * d;
    if c[2] <= 0.0 {
        return None;
    }
    let (x, y) = ((w as f64 + 1.0) / 2.0 + f * c[0] / c[2], (h as f64 + 1.0) / 2.0 + f * c[1] / c[2]);
    (x >= 1.0 && x <= w as f64 && y >= 1.0 && y <= h as f64).then_some([x, y])
}

fn random_sky(n: usize, seed: u64) -> Vec<V3> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    (0..n).map(|_| V3::new(randn(&mut rng), randn(&mut rng), randn(&mut rng)).normalize()).collect()
}

#[test]
fn stars_match_across_turn_and_zoom() {
    let (h, w) = (1000usize, 1500usize);
    let sky = random_sky(20000, 7);
    // Second frame: camera turned 25° and rolled 10°, zoomed out (focal 900 instead of 1000),
    // and the sky turned 2° between the shots.
    let ra = st::M3::identity();
    let rb = rot([0.0, 0.0, 1.0], 10.0) * rot([0.0, 1.0, 0.0], 25.0);
    let turn = rot([0.3, -0.8, 0.5], 2.0);
    let (fa, fb) = (1000.0, 900.0);
    let pa: Vec<st::Pt> = sky.iter().filter_map(|d| project(&ra, d, fa, h, w)).take(150).collect();
    let pb: Vec<st::Pt> = sky.iter().filter_map(|d| project(&rb, &(turn * d), fb, h, w)).take(150).collect();
    let (a, b) = (st::stars::SkyIndex::new(&pa, h, w, fa), st::stars::SkyIndex::new(&pb, h, w, fb));
    let m = st::stars::match_stars(&a, &b, 2.0).expect("frames should match by their stars");
    assert!(m.p1.len() >= 20, "{} stars matched of {}", m.p1.len(), m.expected);
    assert!(m.err < 0.5, "mean error {} px", m.err);
    // The homography takes stars of b onto the same stars in a.
    for (p, q) in m.p1.iter().zip(&m.p2) {
        assert!(st::reproj_err(&m.h, *q, *p) < 1.0);
    }
    // A different patch of sky does not match.
    let rc = rot([0.0, 1.0, 0.0], 150.0);
    let pc: Vec<st::Pt> = sky.iter().filter_map(|d| project(&rc, d, fa, h, w)).take(150).collect();
    assert!(st::stars::match_stars(&a, &st::stars::SkyIndex::new(&pc, h, w, fa), 2.0).is_err());
}

#[test]
fn stars_match_where_few_star_pairs_are_right() {
    let (h, w, f, tol) = (1000usize, 1500usize, 1000.0, 5.0);
    let (mut found, mut all) = (0, 0);
    for seed in 0..12 {
        let sky = random_sky(20000, 100 + seed);
        let mut rng = ChaCha8Rng::seed_from_u64(500 + seed);
        // The stars of a photo turned by `deg`, each found within about a pixel.
        let mut shot = |deg: f64| -> Vec<st::Pt> {
            let r = rot([0.0, 1.0, 0.0], deg);
            sky.iter().filter_map(|d| project(&r, d, f, h, w)).take(150).map(|p| [p[0] + 0.7 * randn(&mut rng), p[1] + 0.7 * randn(&mut rng)]).collect()
        };
        let pa = shot(0.0);
        let a = st::stars::SkyIndex::new(&pa, h, w, f);
        // Less and less of the photo is shared.
        for deg in [40.0, 44.0, 48.0] {
            let pb = shot(deg);
            all += 1;
            if let Ok(m) = st::stars::match_stars(&a, &st::stars::SkyIndex::new(&pb, h, w, f), tol) {
                let (k, r) = (st::kmat(f, [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0]), rot([0.0, 1.0, 0.0], deg));
                let truth = k * r.transpose() * st::inv(&k);
                let off = m.p2.iter().map(|q| st::reproj_err(&truth, *q, st::apply_h(&m.h, q[0], q[1]).into())).fold(0.0, f64::max);
                assert!(off < tol, "seed {seed}, {deg}°: a wrong turn, {off:.1} px off");
                found += 1;
            }
            // Seen in a mirror it is no real sky: nothing may match.
            let mirrored: Vec<st::Pt> = pb.iter().map(|p| [w as f64 + 1.0 - p[0], p[1]]).collect();
            assert!(st::stars::match_stars(&a, &st::stars::SkyIndex::new(&mirrored, h, w, f), tol).is_err(), "seed {seed}, {deg}°: a mirrored sky matched");
        }
    }
    println!("{found} of {all} found");
    assert!(found * 10 >= all * 9, "only {found} of {all} overlapping pairs were matched");
}

#[test]
fn stars_crowded_in_one_spot_do_not_link_photos() {
    // Two photos with specks only in a small gap of the clouds, nothing alike.
    let (h, w, f) = (1000usize, 1500usize, 1000.0);
    for seed in 0..200 {
        let mut rng = ChaCha8Rng::seed_from_u64(900 + seed);
        let mut specks = |x: f64, y: f64| -> Vec<st::Pt> { (0..40).map(|_| [x + 40.0 * randn(&mut rng), y + 25.0 * randn(&mut rng)]).collect() };
        let (pa, pb) = (specks(1200.0, 300.0), specks(300.0, 350.0));
        let m = st::stars::match_stars(&st::stars::SkyIndex::new(&pa, h, w, f), &st::stars::SkyIndex::new(&pb, h, w, f), 5.0);
        assert!(m.is_err(), "seed {seed}: {} specks of {} taken for the same stars", m.as_ref().unwrap().p1.len(), m.as_ref().unwrap().expected);
    }
}

#[test]
fn refinement_finds_zoom_and_turning_sky() {
    let (h, w) = (800usize, 1200usize);
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    // Four frames: two at focal 1000, two at 900 (the zoom crept); shot over 11 minutes.
    let rs = [st::M3::identity(), rot([0.0, 1.0, 0.0], 30.0), rot([1.0, 0.0, 0.0], -35.0), rot([1.0, 0.0, 0.0], -35.0) * rot([0.0, 1.0, 0.0], 30.0)];
    let fs = [1000.0, 1000.0, 900.0, 900.0];
    let ts = [0.0, 40.0, 600.0, 660.0];
    let omega = V3::new(0.2, -0.7, 0.4).normalize() * (15.041f64 / 3600.0).to_radians();
    let at = |t: f64| st::rodrigues(&(omega * t));
    let pts = random_sky(20000, 11);
    // Ground pairs see fixed points; star pairs see the sky as it was at each shot.
    let pairs: [(usize, usize, bool); 6] = [(0, 1, false), (2, 3, false), (0, 2, false), (1, 3, true), (0, 3, true), (1, 2, true)];
    let mut matches: Vec<st::MatchSet> = Vec::new();
    let mut skyflags = Vec::new();
    for &(i, j, sky) in &pairs {
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for d in &pts {
            let (di, dj) = if sky { (at(ts[i]) * d, at(ts[j]) * d) } else { (*d, *d) };
            if let (Some(p), Some(q)) = (project(&rs[i], &di, fs[i], h, w), project(&rs[j], &dj, fs[j], h, w)) {
                a.push(p);
                b.push(q);
            }
            if a.len() >= 60 {
                break;
            }
        }
        assert!(a.len() >= 20, "pair {i}-{j} overlaps too little");
        matches.push((i, j, a, b));
        skyflags.push(sky);
    }
    // Start a little off: rotations disturbed, focal 5 % long, the zoom ratio from EXIF.
    let k = |f: f64| st::kmat(f, c);
    let g0: Vec<st::M3> = (0..4).map(|i| k(1000.0) * (rot([0.3, 0.5, 0.1], 0.4 * i as f64) * rs[i]).transpose() * st::inv(&k(fs[i]))).collect();
    let opts = st::BundleOpts { group: vec![0, 0, 1, 1], focal: vec![1.0, 1.0, 0.9, 0.9], time: ts.to_vec(), sky: skyflags, ..Default::default() };
    let b = st::bundle_adjust_with(&g0, &[c; 4], 0, 1050.0, &[0, 1, 2, 3], &matches, 60, 5.0, 60, false, &opts);
    assert!(b.rms_after < 0.2, "rms {} → {}", b.rms_before, b.rms_after);
    assert!((b.f - 1000.0).abs() < 2.0, "focal {}", b.f);
    assert!((b.focal[2] - 0.9).abs() < 0.003 && (b.focal[3] - 0.9).abs() < 0.003, "zoom ratios {:?}", b.focal);
    let w = b.sky.expect("the sky's turning");
    let rate = V3::new(w[0], w[1], w[2]).norm().to_degrees() * 3600.0;
    assert!((rate - 15.041).abs() < 0.5, "sky turned {rate}°/h");
    // Without star pairs flagged, the same data cannot be fitted as well.
    let plain = st::BundleOpts { sky: vec![], ..opts };
    let b2 = st::bundle_adjust_with(&g0, &[c; 4], 0, 1050.0, &[0, 1, 2, 3], &matches, 60, 5.0, 60, false, &plain);
    assert!(b2.rms_after > 5.0 * b.rms_after.max(0.05), "rms without the turning sky {}", b2.rms_after);
}

#[test]
fn steep_pairs_are_judged_on_their_overlap() {
    // Cameras pointing 70° apart (a row looking up, one looking down): the far
    // corners of one photo lie behind the other camera, the overlap is fine.
    let (h, w, f) = (1500usize, 1000usize, 700.0);
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let hm = st::kmat(f, c) * rot([1.0, 0.0, 0.0], 70.0) * st::inv(&st::kmat(f, c));
    assert!(!st::plausible(&hm, h, w));
    // Points of the second photo that land in the first.
    let pts: Vec<st::Pt> = (0..40)
        .flat_map(|a| (0..40).map(move |b| [1.0 + a as f64 * (w as f64 - 1.0) / 39.0, 1.0 + b as f64 * (h as f64 - 1.0) / 39.0]))
        .filter(|p| {
            let q = hm * V3::new(p[0], p[1], 1.0);
            q[2] > 0.0 && (1.0..=w as f64).contains(&(q[0] / q[2])) && (1.0..=h as f64).contains(&(q[1] / q[2]))
        })
        .collect();
    assert!(pts.len() > 50, "{} points in the overlap", pts.len());
    assert!(st::plausible_overlap(&hm, &pts, h, w));
    assert!(st::accept_pair(pts.len(), pts.len(), &hm, h, w, 20, &pts).0);
    // A mirrored transform stays refused.
    let mirror = hm * st::M3::new(-1.0, 0.0, w as f64 + 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);
    assert!(!st::plausible_overlap(&mirror, &pts, h, w));
}

#[test]
fn sky_alignment_moves_only_the_stars() {
    // One photo: stars on a smooth gradient. Rendering it with its sky turned
    // (a shift here) must move the stars and keep the gradient in place.
    let (h, w) = (200usize, 300usize);
    let mut img = Img::from_fn(h, w, |_, j| { let v = 0.2 + 0.3 * j as f32 / w as f32; [v, v, v] });
    for k in 0..40 {
        let (y, x) = (10 + (k * 37) % 180, 10 + (k * 53) % 280);
        for (dy, dx) in (0..3).flat_map(|a| (0..3).map(move |b| (a, b))) {
            img.px[(y + dy) * w + x + dx] = [1.0; 3];
        }
    }
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let cp = st::ComposeParams { projection: st::Projection::Rectilinear, f: 500.0, c, blend: st::Blend::Average, ..Default::default() };
    let box_ = st::bounds(&[st::outline(&st::M3::identity(), h, w, cp.projection, cp.f, c, cp.lens(0), 24)]);
    let (plain, _) = st::compose(&[&img], &[st::M3::identity()], box_, &cp, &[1.0], &[1.0], &[(h, w)], false);
    let shift = st::translation(6.0, 0.0);
    let map = st::SkyMap { open: Bits { w: w / 4, h: h / 4, v: vec![true; (w / 4) * (h / 4)] }, bg: blur(&panostitch::image::resize(&img, 1.0 / 16.0), 1.0) };
    let sky = st::SkyAlign { g: vec![Some(shift)], maps: vec![Some(std::sync::Arc::new(map))] };
    let cp2 = st::ComposeParams { sky: Some(std::sync::Arc::new(sky)), ..cp.clone() };
    let (turned, _) = st::compose(&[&img], &[st::M3::identity()], box_, &cp2, &[1.0], &[1.0], &[(h, w)], false);
    // Every star now shows 6 px to the right; the background stays where it was.
    let stars: Vec<(usize, usize)> = (0..plain.h * plain.w).filter(|&k| luminance(plain.px[k]) > 0.9).map(|k| (k / plain.w, k % plain.w)).collect();
    assert!(stars.len() > 40, "{} star pixels", stars.len());
    for &(y, x) in stars.iter().filter(|p| p.1 + 6 < plain.w) {
        assert!(luminance(turned.at(y, x + 6)) > 0.9, "star at {y},{x} not moved: {:?}", turned.at(y, x + 6));
    }
    let (a, b) = (luminance(plain.at(150, 150)), luminance(turned.at(150, 150)));
    assert!((a - b).abs() < 0.01, "background moved: {a} → {b}");
    // No open sky: the photo as shot.
    let closed = st::SkyMap { open: Bits { w: w / 4, h: h / 4, v: vec![false; (w / 4) * (h / 4)] }, bg: Img::new(4, 4) };
    let sky = st::SkyAlign { g: vec![Some(shift)], maps: vec![Some(std::sync::Arc::new(closed))] };
    let (same, _) = st::compose(&[&img], &[st::M3::identity()], box_, &st::ComposeParams { sky: Some(std::sync::Arc::new(sky)), ..cp }, &[1.0], &[1.0], &[(h, w)], false);
    assert_eq!(same.px, plain.px);
}

/// Issue #12: the sky's turning needs the capture times. They were read from RAW
/// files only, so a panorama of JPEGs showed Orion twice, 2.5° apart.
#[test]
fn capture_time_of_jpeg_tiff_and_png() {
    let d = tempfile::tempdir().unwrap();
    let img = Img::filled(64, 96, [0.2; 3]);
    for ext in ["jpg", "tif", "png"] {
        let save = |name: &str, date: Option<&str>, sub: Option<&str>| {
            let p = d.path().join(format!("{name}.{ext}")).to_string_lossy().to_string();
            let mut x = io::Exif::default();
            x.ifd0.push(io::meta::Entry::ascii(0x0110, "Camera"));
            x.exif.extend(date.map(|t| io::meta::Entry::ascii(0x9003, t)));
            x.exif.extend(sub.map(|t| io::meta::Entry::ascii(0x9291, t)));
            io::save_image_with(&p, &img, 95, &io::Meta::new(io::Profile::Srgb, Some(x))).unwrap();
            io::shot_info(&p)
        };
        let a = save("a", Some("2025:12:14 22:12:38"), None).time.unwrap_or_else(|| panic!("{ext}: no capture time"));
        let b = save("b", Some("2025:12:14 22:22:22"), Some("50")).time.unwrap();
        assert!((b - a - 584.5).abs() < 1e-6, "{ext}: {} s apart", b - a);
        assert_eq!(save("none", None, None).time, None, "{ext}");
        assert_eq!(save("unset", Some("0000:00:00 00:00:00"), None).time, None, "{ext}");
    }
}

/// The glow around a bright star moves with the star when the sky is turned: it
/// is not part of the background, which stays with the ground.
#[test]
fn star_glow_is_not_background() {
    let (h, w) = (800usize, 1200usize);
    let sky = |y: usize, x: usize| 0.10 + 0.08 * x as f32 / w as f32 + 0.05 * y as f32 / h as f32;
    let (sy, sx) = (400.0f32, 600.0f32);
    let img = Img::from_fn(h, w, |y, x| {
        let r2 = (y as f32 - sy).powi(2) + (x as f32 - sx).powi(2);
        [sky(y, x) + 0.8 * (-r2 / 50.0).exp() + 0.15 * (-r2 / 400.0).exp(); 3]
    });
    let open = Bits { w: w / 4, h: h / 4, v: vec![true; (w / 4) * (h / 4)] };
    let bg = st::stars::sky_background(&img, &open);
    // Everywhere the sky's own gradient, also under the star and in the corners.
    for (y, x) in [(400usize, 600usize), (400, 630), (380, 590), (200, 300), (8, 8), (792, 1192)] {
        let v = bg.at((y * bg.h / h).min(bg.h - 1), (x * bg.w / w).min(bg.w - 1))[0];
        assert!((v - sky(y, x)).abs() < 0.006, "background at {y},{x}: {v}, the sky there is {}", sky(y, x));
    }
    // Trees are not sky: they do not darken the background beside them.
    let trees = Img::from_fn(h, w, |y, x| if y > 600 { [0.01; 3] } else { [sky(y, x); 3] });
    let open = Bits { w: w / 4, h: h / 4, v: (0..(w / 4) * (h / 4)).map(|k| k / (w / 4) < 146).collect() };
    let bg = st::stars::sky_background(&trees, &open);
    let v = bg.at(560 * bg.h / h, bg.w / 2)[0];
    assert!((v - sky(560, 600)).abs() < 0.006, "background by the trees: {v}, the sky there is {}", sky(560, 600));
}

#[test]
fn turned_sky_shows_each_star_once() {
    // Two photos of the same stars; the second one's sky map calls the left
    // half ground (a safety margin near trees, a misjudged frame). There the
    // first photo shows the stars turned to the common moment; the second
    // one's stars, where they were at its own moment, must not be added: each
    // star once (the doubled Andromeda of the Konice panorama).
    let (h, w) = (200usize, 300usize);
    let mut img = Img::from_fn(h, w, |_, j| { let v = 0.2 + 0.3 * j as f32 / w as f32; [v, v, v] });
    for k in 0..40 {
        let (y, x) = (10 + (k * 37) % 180, 10 + (k * 53) % 280);
        for (dy, dx) in (0..3).flat_map(|a| (0..3).map(move |b| (a, b))) {
            img.px[(y + dy) * w + x + dx] = [1.0; 3];
        }
    }
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let cp = st::ComposeParams { projection: st::Projection::Rectilinear, f: 500.0, c, blend: st::Blend::Average, ..Default::default() };
    let id = st::M3::identity();
    let box_ = st::bounds(&[st::outline(&id, h, w, cp.projection, cp.f, c, cp.lens(0), 24)]);
    let (plain, _) = st::compose(&[&img], &[id], box_, &cp, &[1.0], &[1.0], &[(h, w)], false);
    let shift = st::translation(8.0, 0.0);
    let bg = blur(&panostitch::image::resize(&img, 1.0 / 16.0), 1.0);
    let open = st::SkyMap { open: Bits { w: w / 4, h: h / 4, v: vec![true; (w / 4) * (h / 4)] }, bg: bg.clone() };
    let half = st::SkyMap { open: Bits::from_fn(h / 4, w / 4, |_, x| x >= w / 8), bg };
    let sky = st::SkyAlign { g: vec![Some(shift), Some(shift)], maps: vec![Some(std::sync::Arc::new(open)), Some(std::sync::Arc::new(half))] };
    let cp2 = st::ComposeParams { sky: Some(std::sync::Arc::new(sky)), ..cp };
    let (two, _) = st::compose(&[&img, &img], &[id, id], box_, &cp2, &[1.0, 1.0], &[1.0, 1.0], &[(h, w), (h, w)], false);
    let stars: Vec<(usize, usize)> = (0..plain.h * plain.w).filter(|&k| luminance(plain.px[k]) > 0.9).map(|k| (k / plain.w, k % plain.w)).collect();
    let left: Vec<&(usize, usize)> = stars.iter().filter(|p| p.1 + 12 < plain.w / 2 && p.1 > 12).collect();
    assert!(left.len() > 20, "{} star pixels on the left", left.len());
    let (mut moved, mut ghosts) = (0, 0);
    for &&(y, x) in &left {
        // Turned: the star 8 px to the right at full strength …
        if luminance(two.at(y, x + 8)) > 0.9 {
            moved += 1;
        }
        // … and nothing left where it was (unless another star is there).
        if luminance(two.at(y, x)) > 0.4 && luminance(plain.at(y, x.saturating_sub(8))) < 0.9 {
            ghosts += 1;
        }
    }
    assert!(moved as f64 > 0.95 * left.len() as f64, "{moved} of {} star pixels turned", left.len());
    assert_eq!(ghosts, 0, "stars shown twice");
}

#[test]
fn capture_times_and_zoom_groups() {
    let t = |s: &str| io::raw::exif_seconds(s).unwrap();
    assert_eq!(t("2026:11:14 22:08:30") - t("2026:11:14 21:08:30"), 3600.0);
    assert_eq!(t("2026:03:01 00:00:10") - t("2026:02:28 23:59:50"), 20.0);
    assert_eq!(t("2025:01:01 00:00:00") - t("2024:12:31 23:00:00"), 3600.0);
    assert!(io::raw::exif_seconds("garbage").is_none());
    let shot = |f: Option<f64>| io::ShotInfo { focal_mm: f, time: None, focal_px: None };
    let (g, r) = panostitch::gui::stitch::zoom(&[shot(Some(17.0)), shot(Some(17.0)), shot(Some(15.0)), shot(None), shot(Some(11.5))]);
    assert_eq!(g, vec![0, 0, 2, 0, 1]);
    assert!((r[2] - 15.0 / 17.0).abs() < 1e-9 && r[3] == 1.0 && (r[4] - 11.5 / 17.0).abs() < 1e-9, "{r:?}");
}

#[test]
fn display_range_low_and_high() {
    use panostitch::finish::{display_view, Display, ViewStretch};
    let img = Img::from_fn(1, 5, |_, x| { let v = [0.0, 0.005, 0.01, 0.05, 0.5][x]; [v, v, v] });
    // Linear with Low 0.005, High 0.01: below black, between linear, above white.
    let v = ViewStretch { mode: Display::Linear, low: 0.005, high: 0.01 };
    let out = display_view(&img, v, &img);
    let l: Vec<f32> = out.px.iter().map(|c| c[0]).collect();
    assert!(l[0] == 0.0 && l[1].abs() < 1e-6 && (l[2] - 1.0).abs() < 1e-6 && l[3] == 1.0 && l[4] == 1.0, "{l:?}");
    // The full range shows the image as it is.
    assert_eq!(display_view(&img, ViewStretch::default(), &img).px, img.px);
    // A narrow range of faint values keeps its steps (applied before the curve's table).
    let ramp = Img::from_fn(1, 100, |_, x| { let v = x as f32 * 1e-5; [v, v, v] });
    let a = display_view(&ramp, ViewStretch { mode: Display::Asinh, low: 0.0, high: 0.001 }, &ramp);
    let distinct: std::collections::HashSet<u32> = a.px.iter().map(|c| c[0].to_bits()).collect();
    assert!(distinct.len() > 95, "posterised: {} levels", distinct.len());
}

#[test]
fn control_points_give_the_rotation_and_snap_to_stars() {
    // Two views of one camera turned by 20° (yaw) and 3° (pitch): a handful of
    // points give back the homography between them.
    let (h, w, f) = (400usize, 600usize, 700.0);
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let k = st::kmat(f, c);
    let r = st::rotation_h(20f64.to_radians(), 3f64.to_radians(), f, c, 0.0);
    let truth = r; // pixels of the second view into the first
    let p2: Vec<st::Pt> = vec![[100.0, 80.0], [150.0, 320.0], [60.0, 200.0]];
    let p1: Vec<st::Pt> = p2.iter().map(|q| { let (x, y) = st::apply_h(&truth, q[0], q[1]); [x, y] }).collect();
    let _ = k;
    for n in [2, 3] {
        let hh = st::stars::rotation_from_points(&p1[..n], &p2[..n], (h, w), (h, w), f, f).expect("fit");
        for q in [[300.0, 200.0], [50.0, 50.0]] {
            let (a, b) = (st::apply_h(&hh, q[0], q[1]), st::apply_h(&truth, q[0], q[1]));
            assert!((a.0 - b.0).hypot(a.1 - b.1) < 0.05, "{n} points: {a:?} vs {b:?}");
        }
    }
    assert!(st::stars::rotation_from_points(&p1[..1], &p2[..1], (h, w), (h, w), f, f).is_none());
    // A click 4 px off a star lands on its centre; on a flat area it stays put.
    let mut img = Img::from_fn(60, 60, |_, _| [0.1; 3]);
    let (sy, sx) = (30.3f64, 25.6f64); // centre, 1-based
    for y in 0..60 {
        for x in 0..60 {
            let d2 = (x as f64 + 1.0 - sx).powi(2) + (y as f64 + 1.0 - sy).powi(2);
            img.px[y * 60 + x][0] += (0.8 * (-d2 / 2.0).exp()) as f32;
            img.px[y * 60 + x][1] = img.px[y * 60 + x][0];
            img.px[y * 60 + x][2] = img.px[y * 60 + x][0];
        }
    }
    let q = st::stars::snap_to_star(&img, sx + 3.0, sy - 2.5, 8.0).expect("snapped");
    assert!((q[0] - sx).hypot(q[1] - sy) < 0.3, "{q:?}");
    let flat = Img::from_fn(60, 60, |_, _| [0.3; 3]);
    assert!(st::stars::snap_to_star(&flat, 30.0, 30.0, 8.0).is_none());
}

#[test]
fn source_masks_force_one_photo() {
    // Two photos of the same view, red and green, rendered on top of each other:
    // where the green photo's mask is painted, only green shows; elsewhere the
    // two blend; outside the mask nothing changes.
    let (h, w) = (120usize, 160usize);
    let red = Img::from_fn(h, w, |_, _| [1.0, 0.0, 0.0]);
    let green = Img::from_fn(h, w, |_, _| [0.0, 1.0, 0.0]);
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let id = st::M3::identity();
    let mask = st::mask_raster(&[st::MaskDab { x: 40.0, y: 60.0, r: 20.0, erase: false }, st::MaskDab { x: 40.0, y: 60.0, r: 6.0, erase: true }], h, w).expect("mask");
    assert!(st::mask_raster(&[st::MaskDab { x: 1.0, y: 1.0, r: 5.0, erase: true }], h, w).is_none());
    for blend in [st::Blend::Average, st::Blend::Feather, st::Blend::Smart] {
        let cp = st::ComposeParams { projection: st::Projection::Rectilinear, f: 400.0, c, blend, ..Default::default() };
        let box_ = st::bounds(&[st::outline(&id, h, w, cp.projection, cp.f, c, cp.lens(0), 24)]);
        let force = std::sync::Arc::new(vec![None, Some(std::sync::Arc::new(mask.clone()))]);
        let cpm = st::ComposeParams { force: Some(force), ..cp.clone() };
        let (plain, _) = st::compose(&[&red, &green], &[id, id], box_, &cp, &[1.0, 1.0], &[1.0, 1.0], &[(h, w), (h, w)], false);
        let (masked, _) = st::compose(&[&red, &green], &[id, id], box_, &cpm, &[1.0, 1.0], &[1.0, 1.0], &[(h, w), (h, w)], false);
        let at = |im: &Img, x: usize, y: usize| im.at(y - 1, x - 1);
        // Inside the painted ring: green only.
        let g = at(&masked, 40 + 14, 60);
        assert!(g[1] > 0.97 && g[0] < 0.03, "{blend:?}: {g:?}");
        // In the erased centre (too small for the smart blend's pyramid to keep) and far away: as without masks.
        let spots: &[(usize, usize)] = if blend == st::Blend::Smart { &[(130, 30)] } else { &[(40, 60), (130, 30)] };
        for &(x, y) in spots {
            let (a, b) = (at(&plain, x, y), at(&masked, x, y));
            assert!((a[0] - b[0]).abs() < 0.02 && (a[1] - b[1]).abs() < 0.02, "{blend:?} at {x},{y}: {a:?} vs {b:?}");
        }
    }
    // Output point → photo pixel, and outside the photo nothing.
    let q = st::uv_to_pixel(&id, (h, w), st::Projection::Rectilinear, 400.0, c, st::Lens::default(), 0.0, 0.0).unwrap();
    assert!((q[0] - c[0]).abs() < 1e-9 && (q[1] - c[1]).abs() < 1e-9, "{q:?}");
    assert!(st::uv_to_pixel(&id, (h, w), st::Projection::Rectilinear, 400.0, c, st::Lens::default(), 500.0, 0.0).is_none());
}

#[test]
fn rbf_background_follows_complex_gradients() {
    // Sky with two broad glows (a town at the left edge, another lower right) on a
    // slope, stars, and a band of Milky Way: RBF leaves a much flatter sky than
    // the best polynomial, and keeps the band.
    let (h, w) = (300usize, 450usize);
    let sky = |y: usize, x: usize| {
        let (u, v) = (x as f64 / w as f64, y as f64 / h as f64);
        0.05 + 0.02 * u + 0.12 * (-((u - 0.0).powi(2) + (v - 0.9).powi(2)) / 0.08).exp() + 0.08 * (-((u - 0.8).powi(2) + (v - 0.75).powi(2)) / 0.05).exp()
    };
    let band = |y: usize, x: usize| 0.04 * (-((x as f64 - 0.6 * y as f64 - 150.0) / 18.0).powi(2)).exp();
    let mut img = Img::from_fn(h, w, |y, x| { let v = (sky(y, x) + band(y, x)) as f32; [v, v * 0.95, v * 1.05] });
    for k in 0..300 {
        let (y, x) = ((k * 97) % h, (k * 61) % w);
        img.px[y * w + x] = [0.9; 3];
    }
    let wt = Gray::from_fn(h, w, |_, _| 1.0);
    let mut cfg = sk::StackConfig { bg_extraction: (true, 4), ..Default::default() };
    cfg.sky.mode = sk::SkyMode::All; // RBF is for frames that are all sky
    // Flatness: spread of the corrected sky away from the band and the stars.
    let spread = |out: &Img| {
        let mut v: Vec<f32> = (0..h).step_by(3).flat_map(|y| (0..w).step_by(3).map(move |x| (y, x))).filter(|&(y, x)| band(y, x) < 0.002).map(|(y, x)| out.at(y, x)[1]).filter(|v| *v < 0.5).collect();
        let q = panostitch::image::quantiles(&mut v, &[0.02, 0.98]);
        q[1] - q[0]
    };
    cfg.bg_model = sk::BgModel::Polynomial;
    let poly = sk::post::extract_background_cfg(&img, &wt, &cfg);
    cfg.bg_model = sk::BgModel::Rbf;
    let rbf = sk::post::extract_background_cfg(&img, &wt, &cfg);
    let (sp, sr) = (spread(&poly), spread(&rbf));
    assert!(sr < 0.5 * sp && sr < 0.03, "RBF spread {sr}, polynomial {sp}");
    // The grid: a higher tolerance keeps more samples; the band's are left out at the default.
    let kept = |tol: f64| sk::post::rbf_grid(&img, &wt, 20, tol).unwrap().keep.iter().filter(|k| **k).count();
    let (strict, loose) = (kept(0.5), kept(4.0));
    assert!(strict < kept(1.0) && kept(1.0) <= loose, "kept: {strict}, {}, {loose}", kept(1.0));
    let g = sk::post::rbf_grid(&img, &wt, 20, 1.0).unwrap();
    let on_band = g.p.iter().zip(&g.keep).filter(|(q, _)| { let (x, y) = (q.0 * w as f64, q.1 * w as f64); (x - 0.6 * y - 150.0).abs() < 8.0 }).collect::<Vec<_>>();
    assert!(!on_band.is_empty() && on_band.iter().all(|(_, k)| !**k), "samples on the band used");
    // The Milky Way band stays (it is not taken for background).
    let on = rbf.at(150, (0.6 * 150.0 + 150.0) as usize)[1];
    let off = rbf.at(150, 60)[1];
    assert!(on - off > 0.025, "band lost: {on} vs {off}");

    // A circular fisheye: with the option, the model comes from inside the
    // image circle and the dark outside is left as it was; without it, the
    // black corners bend the model and the outside changes.
    let disc = Img::from_fn(h, w, |y, x| {
        let d = ((x as f64 - w as f64 / 2.0).powi(2) + (y as f64 - h as f64 / 2.0).powi(2)).sqrt();
        if d > 0.45 * h as f64 { [0.001; 3] } else { let v = sky(y, x) as f32; [v, v, v] }
    });
    for model in [sk::BgModel::Polynomial, sk::BgModel::Rbf] {
        let mut c = cfg.clone();
        c.bg_model = model;
        c.bg_fisheye = true;
        let with = sk::post::extract_background_cfg(&disc, &wt, &c);
        assert_eq!(with.at(2, 2), disc.at(2, 2), "{model:?}: the outside changed");
        let inside = |o: &Img| {
            let mut v: Vec<f32> = (0..h).step_by(4).flat_map(|y| (0..w).step_by(4).map(move |x| (y, x))).filter(|&(y, x)| ((x as f64 - w as f64 / 2.0).powi(2) + (y as f64 - h as f64 / 2.0).powi(2)).sqrt() < 0.4 * h as f64).map(|(y, x)| o.at(y, x)[1]).collect();
            let q = panostitch::image::quantiles(&mut v, &[0.02, 0.98]);
            q[1] - q[0]
        };
        c.bg_fisheye = false;
        let without = sk::post::extract_background_cfg(&disc, &wt, &c);
        assert!(inside(&with) < inside(&without), "{model:?}: flatter without the option ({} vs {})", inside(&with), inside(&without));
        assert!(inside(&with) < 0.5 * inside(&disc), "{model:?}: the gradient stayed ({} of {})", inside(&with), inside(&disc));
    }
}

#[test]
fn manual_colour_calibration_and_stretches() {
    // A reddish background and a bluish "white" object: the areas picked by hand make both neutral.
    let (h, w) = (100usize, 100usize);
    let img = Img::from_fn(h, w, |y, x| if (40..60).contains(&y) && (40..60).contains(&x) { [0.30, 0.40, 0.55] } else { [0.12, 0.10, 0.10] });
    let wt = Gray::from_fn(h, w, |_, _| 1.0);
    let m = sk::ManualCal { background: Some([0.0, 0.0, 0.3, 0.3]), white: Some([0.42, 0.42, 0.58, 0.58]), temperature: 0.0, tint: 0.0 };
    let out = sk::post::calibrate_manual(&img, &wt, &m);
    let (b, c) = (out.at(10, 10), out.at(50, 50));
    assert!((b[0] - b[1]).abs() < 1e-4 && (b[2] - b[1]).abs() < 1e-4, "background {b:?}");
    assert!((c[0] - c[1]).abs() < 1e-4 && (c[2] - c[1]).abs() < 1e-4, "white {c:?}");
    // Warmer: more red than blue.
    let warm = sk::post::calibrate_manual(&img, &wt, &sk::ManualCal { temperature: 0.5, ..m.clone() }).at(50, 50);
    assert!(warm[0] > warm[2], "{warm:?}");
    // The new stretches brighten a faint linear image; the linear data stays as it was.
    let faint = Img::from_fn(h, w, |y, x| { let v = 0.01 + 0.002 * ((x + y) % 7) as f32; [v, v, v] });
    for tone in [sk::Tone::Stretch, sk::Tone::Asinh, sk::Tone::Ghs] {
        let cfg = sk::StackConfig { tone, auto_brightness: false, ..Default::default() };
        let f = sk::post::finish(&faint, &wt, &cfg, None);
        let (lin, img_) = (f.linear.at(50, 50)[1], f.image.at(50, 50)[1]);
        assert!(img_ > 5.0 * lin && img_ <= 1.0, "{tone:?}: {lin} → {img_}");
        assert!((lin - faint.at(50, 50)[1]).abs() < 1e-6);
    }
    // What the file holds: by format, or as chosen.
    let mut cfg = sk::StackConfig::default();
    assert!(cfg.saves_linear("a.fits") && !cfg.saves_linear("a.tif"));
    cfg.save_linear = Some(false);
    assert!(!cfg.saves_linear("a.fits"));
    cfg.save_linear = Some(true);
    assert!(cfg.saves_linear("a.tif") && !cfg.saves_linear("a.jpg"), "JPEG is always saved as shown");
}

#[test]
fn wavelet_noise_reduction_keeps_stars_and_brightness() {
    // A gradient with stars and noise that is 3× stronger in the dark half (as
    // after a stretch), plus colour speckles.
    let (h, w) = (200usize, 300usize);
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    let mut n = || -> f32 { (0..6).map(|_| rng.gen::<f32>()).sum::<f32>() - 3.0 };
    let clean = |y: usize, x: usize| -> f32 {
        let mut v = 0.2 + 0.4 * x as f32 / w as f32;
        for k in 0..30 {
            let (sy, sx) = (10.0 + ((k * 53) % 180) as f32, 10.0 + ((k * 89) % 280) as f32);
            v += 0.5 * (-((y as f32 - sy).powi(2) + (x as f32 - sx).powi(2)) / 2.0).exp();
        }
        v
    };
    let mut img = Img::new(h, w);
    for y in 0..h {
        for x in 0..w {
            let s = if x < w / 2 { 0.03 } else { 0.01 };
            let (l, cr, cb) = (clean(y, x) + s * n(), 0.03 * n(), 0.03 * n());
            img.px[y * w + x] = [l + cr, l - 0.5 * (cr + cb), l + cb];
        }
    }
    let flat = |im: &Img, x0: usize| {
        // spread of the luminance minus the clean value, away from stars
        let v: Vec<f32> = (0..h).flat_map(|y| (x0..x0 + 60).map(move |x| (y, x))).filter(|&(y, x)| (clean(y, x) - (0.2 + 0.4 * x as f32 / w as f32)) < 0.01).map(|(y, x)| luminance(im.at(y, x)) - clean(y, x)).collect();
        let m = v.iter().sum::<f32>() / v.len() as f32;
        (v.iter().map(|a| (a - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt()
    };
    let out = panostitch::denoise::reduce_noise(&img, 0.7);
    for x0 in [20, 200] {
        let (a, b) = (flat(&img, x0), flat(&out, x0));
        assert!(b < 0.5 * a, "noise at x {x0}: {a} → {b}");
    }
    // Stars keep most of their peak.
    let (sy, sx) = (10usize, 10usize);
    let peak = |im: &Img| luminance(im.at(sy, sx)) - (0.2 + 0.4 * sx as f32 / w as f32);
    assert!(peak(&out) > 0.75 * (clean(sy, sx) - (0.2 + 0.4 * sx as f32 / w as f32)), "star {} → {}", peak(&img), peak(&out));
    // Colour noise: the colour speckles shrink, the luminance stays exactly.
    let cn = panostitch::denoise::reduce_color_noise(&img, 0.7);
    let chroma = |im: &Img| { let v: Vec<f32> = im.px.iter().map(|c| c[0] - luminance(*c)).collect(); let m = v.iter().sum::<f32>() / v.len() as f32; (v.iter().map(|a| (a - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt() };
    assert!(chroma(&cn) < 0.4 * chroma(&img), "colour noise {} → {}", chroma(&img), chroma(&cn));
    assert!(img.px.iter().zip(&cn.px).all(|(a, b)| (luminance(*a) - luminance(*b)).abs() < 1e-4), "luminance changed");
    // Nothing at strength 0.
    assert_eq!(panostitch::denoise::reduce_noise(&img, 0.0).px, img.px);
}

/// A photo's stars made from the catalogue: camera turned by `r` (camera ray v
/// points at the sky direction r·v), focal length f, distortion k1. Stars are
/// listed by a brightness that the vignetting and the sky disturb, some are
/// missing, some false ones are added.
fn fake_photo_stars(r: &st::M3, f: f64, k1: f64, size: (usize, usize), seed: u64) -> Vec<st::Pt> {
    let cat = st::solve::catalog();
    let (h, w) = (size.0 as f64, size.1 as f64);
    let c = [(w + 1.0) / 2.0, (h + 1.0) / 2.0];
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut out: Vec<(f64, st::Pt)> = Vec::new();
    for (k, s) in cat.dir.iter().enumerate() {
        let v = r.transpose() * s;
        if v[2] < 0.1 {
            continue;
        }
        let (x, y) = st::distort(c[0] + f * v[0] / v[2], c[1] + f * v[1] / v[2], c, st::Lens::new(k1, 0.0, f));
        if x < 10.0 || y < 10.0 || x > w - 10.0 || y > h - 10.0 {
            continue;
        }
        let rr = ((x - c[0]).powi(2) + (y - c[1]).powi(2)).sqrt() / (0.5 * w.hypot(h));
        let m = cat.mag[k] as f64 + 1.5 * rr * rr + rng.gen_range(-0.6..0.6);
        if m > 7.0 || rng.gen::<f64>() < 0.2 {
            continue;
        }
        out.push((m, [x + rng.gen_range(-0.4..0.4), y + rng.gen_range(-0.4..0.4)]));
    }
    for _ in 0..30 {
        out.push((rng.gen_range(2.0..7.0), [rng.gen_range(10.0..w - 10.0), rng.gen_range(10.0..h - 10.0)]));
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.truncate(400);
    out.into_iter().map(|(_, p)| p).collect()
}

#[test]
fn plate_solving_wide_fields() {
    let cat = st::solve::catalog();
    assert!(cat.dir.len() > 40_000 && cat.mag[0] < -1.0, "catalogue");
    // Sirius where it belongs (RA 6h45m, Dec −16.7°).
    let (ra, de) = st::solve::radec(&cat.dir[0]);
    assert!((ra - 101.29).abs() < 0.05 && (de + 16.72).abs() < 0.05, "{ra} {de}");
    let size = (1000usize, 1500usize);
    // A 15 mm lens on full frame at 1500 px (f ≈ 625 px, about 100° across), a
    // 24 mm one, and a 50 mm one; the focal length given is off by up to 10%.
    for (k, (f, k1, ra, dec, roll, guess)) in [(625.0, -0.04, 280.0, 10.0, 30.0, 0.92), (940.0, -0.02, 84.0, -5.0, -100.0, 1.08), (1950.0, 0.0, 200.0, 55.0, 170.0, 1.0)].into_iter().enumerate() {
        let z = st::solve::direction(ra, dec);
        let up = nalgebra::Vector3::new(0.0, 0.0, 1.0);
        let x0 = up.cross(&z).normalize();
        let y0 = z.cross(&x0);
        let (cr, sr) = (f64::to_radians(roll).cos(), f64::to_radians(roll).sin());
        let (x, y) = (x0 * cr + y0 * sr, -x0 * sr + y0 * cr);
        let r = st::M3::from_columns(&[x, y, z]);
        let stars = fake_photo_stars(&r, f, k1, size, k as u64);
        let t0 = std::time::Instant::now();
        let sol = st::solve::solve(&stars, size, f * guess).unwrap_or_else(|e| panic!("field {k}: {e}"));
        let secs = t0.elapsed().as_secs_f64();
        let (cra, cde) = sol.centre();
        let d = st::solve::direction(cra, cde).dot(&z).clamp(-1.0, 1.0).acos().to_degrees();
        let turn = ((sol.r.transpose() * r).trace() - 1.0).clamp(-2.0, 2.0) / 2.0;
        assert!(d < 0.02 && turn.acos().to_degrees() < 0.03, "field {k}: centre off by {d}°, turn {}°", turn.acos().to_degrees());
        assert!((sol.f / f - 1.0).abs() < 0.003, "field {k}: f {} vs {f}", sol.f);
        assert!((sol.k1 - k1).abs() < 0.01, "field {k}: k1 {} vs {k1}", sol.k1);
        assert!(sol.stars.len() > 100 && sol.rms < 0.6, "field {k}: {} stars, rms {}", sol.stars.len(), sol.rms);
        println!("field {k}: {} stars, rms {:.2} px, f {:.1}, k1 {:.3}, {:.2} s", sol.stars.len(), sol.rms, sol.f, sol.k1, secs);
    }
    // Random dots are not the sky.
    let mut rng = ChaCha8Rng::seed_from_u64(9);
    let junk: Vec<st::Pt> = (0..300).map(|_| [rng.gen_range(10.0..1490.0), rng.gen_range(10.0..990.0)]).collect();
    assert!(st::solve::solve(&junk, size, 625.0).is_err());
    // Two overlapping solved photos share their stars.
    let r1 = st::M3::from_columns(&[nalgebra::Vector3::new(1.0, 0.0, 0.0), nalgebra::Vector3::new(0.0, 0.0, -1.0), nalgebra::Vector3::new(0.0, 1.0, 0.0)]);
    let r2 = r1 * st::rodrigues(&nalgebra::Vector3::new(0.0, 0.6, 0.0));
    let a = st::solve::solve(&fake_photo_stars(&r1, 625.0, 0.0, size, 3), size, 625.0).expect("a");
    let b = st::solve::solve(&fake_photo_stars(&r2, 625.0, 0.0, size, 4), size, 625.0).expect("b");
    let (p1, p2) = st::solve::common_stars(&a, &b);
    assert!(p1.len() > 30, "{} common stars", p1.len());
    let hh = st::stars::rotation_from_points(&p1, &p2, size, size, 625.0, 625.0).unwrap();
    let err = p1.iter().zip(&p2).map(|(x, y)| st::reproj_err(&hh, *y, *x)).sum::<f64>() / p1.len() as f64;
    assert!(err < 1.0, "pair error {err}");
}

#[test]
fn frame_gradients_and_normalisation() {
    // One frame with a plane (light pollution) and a galaxy: the plane goes, the
    // galaxy and the mean level stay.
    let (h, w) = (200usize, 300usize);
    let plane = |y: usize, x: usize, a: f64, b: f64| (a * ((x as f64 + 0.5) / w as f64 - 0.5) + b * ((y as f64 + 0.5) / h as f64 - 0.5)) as f32;
    let galaxy = |y: usize, x: usize| (0.05 * (-(((x as f64 - 200.0) / 25.0).powi(2) + ((y as f64 - 80.0) / 15.0).powi(2))).exp()) as f32;
    let mut img = Img::from_fn(h, w, |y, x| { let v = 0.1 + plane(y, x, 0.04, -0.02) + galaxy(y, x); [v, v * 0.9, v * 1.1] });
    let wt = Gray::filled(h, w, 1.0);
    let sl = sk::remove_frame_gradient(&mut img, &wt);
    assert!((sl[0][0] - 0.04).abs() < 0.004 && (sl[0][1] + 0.02).abs() < 0.004, "{sl:?}");
    let off = img.at(20, 20)[0] - 0.1;
    assert!(off.abs() < 0.003 && (img.at(180, 280)[0] - 0.1).abs() < 0.003, "plane left: {off}");
    assert!((img.at(80, 200)[0] - 0.1 - 0.05).abs() < 0.004, "galaxy {}", img.at(80, 200)[0]);
    // Only the sky region is corrected.
    let mut half = Img::from_fn(h, w, |y, x| { let v = 0.1 + plane(y, x, 0.04, 0.0); [v; 3] });
    let wt2 = Gray::from_fn(h, w, |y, _| if y < h / 2 { 1.0 } else { 0.0 });
    sk::remove_frame_gradient(&mut half, &wt2);
    assert!((half.at(50, 10)[0] - 0.1).abs() < 0.003 && (half.at(150, 10)[0] - (0.1 + plane(150, 10, 0.04, 0.0))).abs() < 1e-6);

    // Stacking: every frame with its own gradient (turning through 90°) and its own sky level.
    let sc = scene(300, 1);
    let imgs: Vec<Img> = (0..8)
        .map(|k| {
            let mut f = frame(&sc, 0, 0.0, 0.0, 200 + k as u64, 1.0, 1.1);
            let phi = k as f64 / 7.0 * std::f64::consts::FRAC_PI_2;
            let (a, b) = (0.03 * phi.cos(), 0.03 * phi.sin());
            for y in 0..H {
                for x in 0..W {
                    let d = (a * ((x as f64 + 0.5) / W as f64 - 0.5) + b * ((y as f64 + 0.5) / H as f64 - 0.5)) as f32 + 0.004 * k as f32;
                    let p = &mut f.px[y * W + x];
                    *p = [p[0] + d, p[1] + d, p[2] + d];
                }
            }
            f
        })
        .collect();
    let (mut cfg, lookup, _dir) = memstack(imgs);
    cfg.sky = line_sky();
    cfg.align_mode = sk::AlignMode::Best;
    cfg.auto_brightness = false;
    let spread = |r: &sk::StackResult| {
        let mut v: Vec<f32> = (5..(0.45 * H as f64) as usize).flat_map(|y| (5..W - 5).map(move |x| (y, x))).map(|(y, x)| r.raw.at(y, x)[1]).filter(|v| *v < 0.07).collect();
        let q = panostitch::image::quantiles(&mut v, &[0.05, 0.95]);
        q[1] - q[0]
    };
    let level = |r: &sk::StackResult| { let mut v: Vec<f32> = (5..60).flat_map(|y| (5..W - 5).map(move |x| (y, x))).map(|(y, x)| r.raw.at(y, x)[1]).collect(); median_of(v.drain(..)) };
    let plain = run(&cfg, &lookup);
    cfg.frame_gradient = true;
    let flat = run(&cfg, &lookup);
    assert!(spread(&flat) < 0.4 * spread(&plain), "spread {} → {}", spread(&plain), spread(&flat));
    assert!(flat.log.iter().any(|l| l.contains("each frame's gradient removed")));
    // Normalisation: the frames are brought to the base frame's sky level (the base is frame 4 of 8).
    let base_level = flat.report.iter().find(|f| f.status == sk::Status::Base).unwrap().level[1];
    for n in [sk::Normalize::Additive, sk::Normalize::Multiplicative, sk::Normalize::AdditiveScaling] {
        cfg.normalize = n;
        let r = run(&cfg, &lookup);
        assert!((level(&r) - base_level).abs() < 0.0015, "{n:?}: level {} vs base {base_level}", level(&r));
        let used: Vec<&sk::FrameInfo> = r.report.iter().filter(|f| f.used()).collect();
        assert!(used.iter().all(|f| (f.level[1] * f.gain[1] + f.offset[1] - base_level).abs() < 1e-4), "{n:?}");
        assert!(r.log.iter().any(|l| l.contains("frames normalised")));
    }
    // Without it the level is the frames' mean: the base is the 4th of 8 frames
    // whose levels rise by 0.004 each, so the mean is 0.002 above it.
    cfg.normalize = sk::Normalize::Off;
    let r = run(&cfg, &lookup);
    assert!(level(&r) - base_level > 0.0012, "off: level {} vs base {base_level}", level(&r));
}

#[test]
fn filling_empty_areas() {
    // A night sky (gradient, stars, noise) with a ground below; the corners and a
    // band at the top are empty, as around a panorama.
    let (h, w) = (240usize, 360usize);
    let mut rng = ChaCha8Rng::seed_from_u64(5);
    let mut img = Img::from_fn(h, w, |y, x| {
        let v = 0.08 + 0.05 * y as f32 / h as f32 + 0.02 * x as f32 / w as f32;
        if y > 180 { [0.02, 0.018, 0.012] } else { [v * 0.9, v, v * 1.1] }
    });
    for p in img.px.iter_mut() {
        let n = 0.004 * randn(&mut rng) as f32;
        *p = [p[0] + n, p[1] + n, p[2] + n];
    }
    for _ in 0..250 {
        let (y, x) = (rng.gen_range(2..178), rng.gen_range(2..w - 2));
        img.px[y * w + x] = [0.9; 3];
    }
    let truth = img.clone();
    let mut cover = panostitch::fill::Cover::new(h, w);
    for y in 0..h {
        for x in 0..w {
            let corner = (x < 80 && y < 60 && (x as f64 / 80.0 + y as f64 / 60.0) < 1.0) || (x > 280 && y > 200);
            cover.set(y, x, !(corner || y < 12));
            if !cover.get(y, x) {
                img.px[y * w + x] = [0.0; 3];
            }
        }
    }
    let holes = h * w - cover.count();
    for work in [400usize, 120] {
        let mut out = img.clone();
        let n = panostitch::fill::complete_img(&mut out, &cover, work);
        assert_eq!(n, holes);
        // Known pixels untouched; filled ones near what was there (level and colour), not black.
        assert!((0..h * w).filter(|&k| cover.get(k / w, k % w)).all(|k| out.px[k] == img.px[k]));
        let region = |y0: usize, y1: usize, x0: usize, x1: usize, im: &Img| {
            let v: Vec<f32> = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (y, x))).filter(|&(y, x)| !cover.get(y, x)).map(|(y, x)| im.at(y, x)[1]).collect();
            median_of(v.into_iter())
        };
        let (a, b) = (region(0, 40, 0, 40, &out), region(0, 40, 0, 40, &truth));
        assert!((a - b).abs() < 0.012, "work {work}: top left {a} vs {b}");
        let (a, b) = (region(205, 240, 290, 360, &out), region(205, 240, 290, 360, &truth));
        assert!((a - b).abs() < 0.008, "work {work}: ground {a} vs {b}");
        let (a, b) = (region(0, 12, 100, 300, &out), region(0, 12, 100, 300, &truth));
        assert!((a - b).abs() < 0.012, "work {work}: top band {a} vs {b}");
        // Texture: the fill is not a flat blur (noise like the sky's), and at full size it has stars.
        let tex = |im: &Img| { let v: Vec<f32> = (2..10).flat_map(|y| (100..300).map(move |x| (y, x))).map(|(y, x)| im.at(y, x)[1] - im.at(y, x + 1)[1]).filter(|d| d.abs() < 0.1).collect(); (v.iter().map(|d| d * d).sum::<f32>() / v.len() as f32).sqrt() };
        assert!(tex(&out) > 0.5 * tex(&truth), "work {work}: texture {} vs {}", tex(&out), tex(&truth));
        let stars = (0..h * w).filter(|&k| !cover.get(k / w, k % w) && out.px[k][1] > 0.4).count();
        assert!(stars > 0, "work {work}: no stars in the fill");
    }
    // Nothing to fill, or nothing to fill from.
    let mut full = panostitch::fill::Cover::new(4, 4);
    assert_eq!(panostitch::fill::complete_img(&mut Img::new(4, 4), &full, 100), 0);
    for k in 0..16 { full.set(k / 4, k % 4, true); }
    assert_eq!(panostitch::fill::complete_img(&mut Img::new(4, 4), &full, 100), 0);
}

/// Matches between a row of photos (turned `step`° apart, focal `f`) whose
/// lenses distort as `lens[i]`: the ideal pixel of each sky point, distorted.
fn distorted_row(lens: &[st::Lens], f: f64, step: f64, h: usize, w: usize) -> (Vec<st::M3>, Vec<st::MatchSet>) {
    let n = lens.len();
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let rs: Vec<st::M3> = (0..n).map(|i| rot([0.0, 1.0, 0.0], step * i as f64)).collect();
    let pts = random_sky(40000, 5);
    let seen = |i: usize, d: &V3| -> Option<st::Pt> {
        let p = project(&rs[i], d, f, 4 * h, 4 * w)?; // ideal pixel, anywhere in a big frame
        let q = [p[0] - 1.5 * w as f64, p[1] - 1.5 * h as f64];
        let (x, y) = st::distort(q[0], q[1], c, lens[i]);
        (x >= 1.0 && x <= w as f64 && y >= 1.0 && y <= h as f64).then_some([x, y])
    };
    let mut m = Vec::new();
    for i in 0..n {
        for j in i + 1..(i + 3).min(n) {
            let (mut a, mut b) = (Vec::new(), Vec::new());
            for d in &pts {
                if let (Some(p), Some(q)) = (seen(i, d), seen(j, d)) {
                    a.push(p);
                    b.push(q);
                }
                if a.len() >= 80 {
                    break;
                }
            }
            if a.len() >= 20 {
                m.push((i, j, a, b));
            }
        }
    }
    let k = st::kmat(f, c);
    // Start a little off.
    let g0 = (0..n).map(|i| k * (rot([0.3, 0.5, 0.1], 0.3 * i as f64) * rs[i]).transpose() * st::inv(&k)).collect();
    (g0, m)
}

#[test]
fn refinement_finds_moustache_and_per_image_distortion() {
    let (h, w, f) = (800usize, 1200usize, 1000.0);
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let all: Vec<usize> = (0..5).collect();
    // The inverse round trip of a moustache lens.
    let l = st::Lens::new(-0.12, 0.06, f);
    let (x, y) = st::distort(100.0, 50.0, c, l);
    let (u, v) = st::undistort(x, y, c, l);
    assert!((u - 100.0).abs() < 1e-6 && (v - 50.0).abs() < 1e-6, "round trip {u}, {v}");
    assert!(l.monotonic(0.8) && !st::Lens::new(-0.9, 0.0, f).monotonic(0.8));

    // One moustache lens for all: the polynomial finds k1 and k2; k1 alone cannot fit it.
    let (g0, m) = distorted_row(&[l; 5], f, 25.0, h, w);
    let poly = st::BundleOpts { poly: true, ..Default::default() };
    let b = st::bundle_adjust_with(&g0, &[c; 5], 0, 1030.0, &all, &m, 60, 5.0, 80, true, &poly);
    assert!(b.rms_after < 0.1, "rms {} → {}", b.rms_before, b.rms_after);
    assert!((b.k1 + 0.12).abs() < 0.01 && (b.k2 - 0.06).abs() < 0.015, "k1 {}, k2 {}", b.k1, b.k2);
    assert!((b.f - f).abs() < 3.0, "focal {}", b.f);
    let radial = st::bundle_adjust_with(&g0, &[c; 5], 0, 1030.0, &all, &m, 60, 5.0, 80, true, &st::BundleOpts::default());
    assert!(radial.rms_after > 3.0 * b.rms_after.max(0.02), "k1 alone: rms {}", radial.rms_after);
    assert_eq!(radial.k2, 0.0);
    println!("moustache: rms {:.3} px, k1 {:.4}, k2 {:.4}; k1 alone rms {:.3}", b.rms_after, b.k1, b.k2, radial.rms_after);

    // Two lenses (three photos strongly barrel-distorted, two nearly not): each image its own.
    let (la, lb) = (st::Lens::new(-0.10, 0.0, f), st::Lens::new(-0.02, 0.0, f));
    let (g0, m) = distorted_row(&[la, la, la, lb, lb], f, 25.0, h, w);
    let own = st::BundleOpts { per_image: true, ..Default::default() };
    let b = st::bundle_adjust_with(&g0, &[c; 5], 0, 1030.0, &all, &m, 60, 5.0, 80, true, &own);
    let shared = st::bundle_adjust_with(&g0, &[c; 5], 0, 1030.0, &all, &m, 60, 5.0, 80, true, &st::BundleOpts::default());
    let ks: Vec<f64> = b.lens.iter().map(|l| l.k1).collect();
    println!("per image: rms {:.3} px, k1 {ks:.4?}; shared rms {:.3}", b.rms_after, shared.rms_after);
    assert!(b.rms_after < 0.3 && shared.rms_after > 2.0 * b.rms_after, "rms own {} vs shared {}", b.rms_after, shared.rms_after);
    for (i, want) in [-0.10, -0.10, -0.10, -0.02, -0.02].into_iter().enumerate() {
        assert!((ks[i] - want).abs() < 0.015, "image {i}: k1 {} vs {want}", ks[i]);
    }
    // Rendering uses each image's own lens: a straight-on render of the photo through its lens is the photo again.
    let img = smooth_scene(h / 4, w / 4, 3);
    let lq = st::Lens::new(-0.1, 0.05, f / 4.0);
    let cq = [(img.w as f64 + 1.0) / 2.0, (img.h as f64 + 1.0) / 2.0];
    let cp = st::ComposeParams { projection: st::Projection::Rectilinear, f: f / 4.0, c: cq, blend: st::Blend::Average, lenses: vec![lq], ..Default::default() };
    let box_ = st::bounds(&[st::outline(&st::M3::identity(), img.h, img.w, cp.projection, cp.f, cq, cp.lens(0), 24)]);
    let (out, _) = st::compose(&[&img], &[st::M3::identity()], box_, &cp, &[1.0], &[1.0], &[(img.h, img.w)], false);
    assert!(out.w > img.w, "the undistorted photo is wider ({} vs {})", out.w, img.w);
}

#[test]
fn auto_horizon_levels_a_tilted_panorama() {
    use st::horizon;
    // A horizon 2° above eye level, seen by a tripod that leaned 5° forward and 3° to the side.
    let tilt = rot([1.0, 0.0, 0.0], 5.0) * rot([0.0, 0.0, 1.0], -3.0);
    let world = |az: f64, el: f64| V3::new(el.to_radians().cos() * az.to_radians().sin(), -el.to_radians().sin(), el.to_radians().cos() * az.to_radians().cos());
    for (proj, span) in [(st::Projection::Cylindrical, 120.0), (st::Projection::Spherical, 360.0), (st::Projection::Mercator, 200.0)] {
        let dirs: Vec<V3> = (0..60).map(|k| tilt * world(-span / 2.0 + span * k as f64 / 59.0, 2.0)).collect();
        let (p, r, before, after) = horizon::level(&dirs, proj, 0.0, 0.0, 0.0).unwrap();
        println!("{proj:?} {span}°: pitch {p:.2}, roll {r:.2}; spread {before:.2}° → {after:.4}°");
        assert!(before > 1.0 && after < 0.02, "{proj:?}: spread {before} → {after}");
        // Straight in the picture: every point at the same v.
        let f = 1000.0;
        let vs: Vec<f64> = dirs.iter().filter_map(|d| horizon::to_output(d, proj, f, 0.0, p, r)).map(|q| q[1]).collect();
        let (lo, hi) = vs.iter().fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        assert!(hi - lo < 0.5, "{proj:?}: v from {lo} to {hi}");
    }
    // Rectilinear: straight only at eye level, so the horizon ends on the middle line.
    let dirs: Vec<V3> = (0..30).map(|k| tilt * world(-40.0 + 80.0 * k as f64 / 29.0, 0.0)).collect();
    let (p, r, _, after) = horizon::level(&dirs, st::Projection::Rectilinear, 0.0, 0.0, 0.0).unwrap();
    assert!(after < 0.02, "rectilinear spread {after}");
    for d in &dirs {
        let q = horizon::to_output(d, st::Projection::Rectilinear, 1000.0, 0.0, p, r).unwrap();
        assert!(q[1].abs() < 0.5, "rectilinear horizon at v = {}", q[1]);
    }
    assert!(horizon::supported(st::Projection::Mercator) && !horizon::supported(st::Projection::LittlePlanet) && !horizon::supported(st::Projection::Tunnel));

    // Finding it: bright sky over dark ground with a wavy horizon and a "tree".
    let (h, w) = (300usize, 900usize);
    let truth = |x: f64| 150.0 + 30.0 * (x / w as f64 * std::f64::consts::TAU).sin();
    let mut rng = ChaCha8Rng::seed_from_u64(9);
    let img = Img::from_vec(h, w, (0..h * w).map(|k| {
        let (y, x) = ((k / w) as f64, (k % w) as f64);
        let tree = (x - 400.0).abs() < 15.0 && y > truth(x) - 60.0;
        let v = if y < truth(x) && !tree { 0.30 - 0.0003 * y } else { 0.04 };
        let v = (v + 0.01 * randn(&mut rng)) as f32;
        [v, v, v]
    }).collect());
    let pts = horizon::find_horizon(&img, None);
    assert!(pts.len() > 100, "{} points", pts.len());
    let (curve, spread, wts) = horizon::fit_curve(&pts, 4).unwrap();
    let err: Vec<f64> = (0..w).step_by(10).map(|x| (curve.at(x as f64) - truth(x as f64)).abs()).collect();
    let worst = err.iter().copied().fold(0.0, f64::max);
    // The points kept lie on the true horizon (not on the tree).
    let kept: Vec<&st::Pt> = pts.iter().zip(&wts).filter(|(_, &w)| w > 0.5).map(|(p, _)| p).collect();
    let off = kept.iter().map(|p| (p[1] - truth(p[0])).abs()).fold(0.0, f64::max);
    println!("horizon found: {} points ({} kept), spread {spread:.1} px, curve within {worst:.1} px, kept points within {off:.1} px", pts.len(), kept.len());
    assert!(worst < 12.0, "curve off by {worst} px");
    assert!(off < 5.0 && kept.len() > pts.len() * 3 / 4, "kept {} points, off by {off} px", kept.len());
}

/// A 360° night panorama from a tripod that leaned 28°: dark trees of uneven
/// height under the sky, then grass as pale as the sky, then dark gravel (MaG's
/// meadow). The largest step in most columns is grass to gravel, which is no horizon.
#[test]
fn auto_horizon_is_not_fooled_by_pale_grass() {
    use st::horizon;
    let (h, w) = (450usize, 900usize);
    let f = w as f64 / std::f64::consts::TAU;
    let (pitch, roll) = (-28.0, 7.0);
    let turn = horizon::view_rotation(0.0, pitch, roll);
    let dir = |q: st::Pt| horizon::directions(&[[q[0] - w as f64 / 2.0, q[1] - h as f64 / 2.0]], st::Projection::Spherical, f, 0.0, 0.0, 0.0).into_iter().next();
    let mut rng = ChaCha8Rng::seed_from_u64(3);
    let img = Img::from_vec(h, w, (0..h * w).map(|k| {
        let d = turn * dir([(k % w) as f64, (k / w) as f64]).unwrap();
        let (el, az) = ((-d[1]).asin().to_degrees(), d[0].atan2(d[2]));
        let trees = 3.0 + 1.5 * (9.0 * az).sin() * (4.0 * az).cos();
        // (bare ground near the camera: its edge dips where the grass comes close)
        let gravel = -12.0 - 9.0 * az.cos() - 2.0 * (5.0 * az).cos();
        let v = if el > trees { 0.16 } else if el > 0.0 { 0.05 } else if el > gravel { 0.18 } else { 0.02 };
        let v = (v * (1.0 + 0.08 * randn(&mut rng))) as f32;
        [v, v, v]
    }).collect());
    let level = |dirs: &[V3]| { let (p, r, _, _) = horizon::level(dirs, st::Projection::Spherical, 0.0, 0.0, 0.0).unwrap(); (p, r) };
    let a = horizon::find_around(&img, None, dir).expect("a horizon");
    let (p, r) = level(&a.circle(90));
    println!("pitch {p:.2}, roll {r:.2}, {:.0} % of the columns", a.share * 100.0);
    assert!((p - pitch).abs() < 1.0 && (r - roll).abs() < 1.0, "pitch {p}, roll {r} instead of {pitch}, {roll}");
    assert!(a.share > 0.7 && a.up.dot(&turn.transpose().column(1).into_owned()) < 0.0, "{a:?}");
    // The search for one step per column is fooled here (or this tests nothing).
    let old: Vec<V3> = horizon::find_horizon(&img, None).into_iter().filter_map(dir).collect();
    assert!((level(&old).0 - pitch).abs() > 3.0, "{:?}", level(&old));
    // No ground at all: nothing found.
    let sky = Img::from_vec(h, w, (0..h * w).map(|_| { let v = (0.2 * (1.0 + 0.08 * randn(&mut rng))) as f32; [v, v, v] }).collect());
    assert!(horizon::find_around(&sky, None, dir).is_none_or(|a| a.share < 0.5));
}

/// Issue #20: a wide panorama is turned so that its gap lies behind, not a photo.
#[test]
fn the_gap_of_a_wide_panorama_is_found() {
    use st::horizon;
    let dir = |az: f64, el: f64| V3::new(el.to_radians().cos() * az.to_radians().sin(), -el.to_radians().sin(), el.to_radians().cos() * az.to_radians().cos());
    // Photos 40° wide every 25°, from `from` to `to`.
    let photos = |from: f64, to: f64| -> Vec<Vec<V3>> {
        let mut az = from + 20.0;
        let mut out = vec![];
        while az <= to - 20.0 {
            out.extend([-20.0, 0.0, 20.0].map(|el| (0..=24).map(|k| dir(az - 20.0 + 40.0 * k as f64 / 24.0, el)).collect::<Vec<_>>()));
            az += 25.0;
        }
        out
    };
    // 315° wide and far off the middle: a photo lies straight behind, the gap at −155°…−110°.
    let (mid, width, behind) = horizon::widest_gap(&photos(-110.0, 205.0)).unwrap();
    assert!((mid + 132.5).abs() < 1.0 && (width - 45.0).abs() < 2.0 && behind, "{mid} {width} {behind}");
    // Turned by 180° − the middle, the gap is behind.
    let turn = horizon::view_rotation(180.0 - mid, 0.0, 0.0);
    let turned: Vec<Vec<V3>> = photos(-110.0, 205.0).iter().map(|r| r.iter().map(|d| turn * d).collect()).collect();
    let (mid, _, behind) = horizon::widest_gap(&turned).unwrap();
    assert!(180.0 - mid.abs() < 1.0 && !behind, "{mid} {behind}");
    // Nothing behind: nothing to turn. All the way around: no gap, also with a photo of the zenith.
    assert!(!horizon::widest_gap(&photos(-100.0, 130.0)).unwrap().2);
    let mut round = photos(-180.0, 210.0);
    assert!(horizon::widest_gap(&round).is_none());
    round.truncate(round.len() / 2);
    round.extend((70..90).map(|el| (0..=24).map(|k| dir(15.0 * k as f64, el as f64)).collect::<Vec<_>>()));
    assert!(horizon::widest_gap(&round).is_some_and(|g| g.1 > 90.0), "the zenith closes no gap at the horizon");
}

#[test]
fn medians_survive_values_that_are_not_numbers() {
    // A NaN must not stop the sort (Rust panics on a comparison that is not a total order).
    let mut v: Vec<f32> = (0..40).map(|k| if k % 7 == 0 { f32::NAN } else { k as f32 }).collect();
    let m = panostitch::image::median(&mut v);
    assert!(m.is_finite(), "median {m}");
    let m2 = panostitch::image::median_f64((0..40).map(|k| if k % 5 == 0 { f64::NAN } else { k as f64 }));
    assert!(m2.is_finite(), "median {m2}");
}

#[test]
fn four_points_give_the_homography() {
    // RANSAC fits it to four matches at a time. The fit was hundreds of pixels
    // off for exactly four (the SVD left the solution out), so most of the true
    // matches were missed.
    let t = st::M3::new(0.98, 0.03, 410.0, -0.02, 1.01, 12.0, 2e-5, -1e-5, 1.0);
    let to = |p: [f64; 2]| { let v = t * V3::new(p[0], p[1], 1.0); [v[0] / v[2], v[1] / v[2]] };
    let src = [[10.0, 20.0], [590.0, 40.0], [560.0, 470.0], [30.0, 450.0]];
    let h = st::dlt(&src, &src.map(to)).unwrap();
    assert!(src.iter().all(|&p| st::reproj_err(&h, p, to(p)) < 1e-6));
    // Half of 200 matches are wrong: every true one is found.
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for k in 0..200usize {
        let p = [(k * 37 % 600) as f64, (k * 91 % 480) as f64];
        a.push(p);
        b.push(if k % 2 == 0 { to(p) } else { [(k * 53 % 590) as f64 + 1500.0, (k * 29 % 470) as f64] });
    }
    let (_, inl) = st::ransac(&a, &b, st::Model::Homography, 2000, 5.0).unwrap();
    assert_eq!(inl, (0..200).step_by(2).collect::<Vec<_>>());
}

#[test]
fn a_photo_across_the_seam_reaches_both_ends() {
    // A camera looking (nearly) straight behind: its picture runs over the seam
    // of a 360° panorama. Its outline has a point every few degrees, and the
    // strip between the last one and the seam stayed empty.
    let (h, w, f) = (300usize, 400usize, 200.0);
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let img = smooth_scene(h, w, 4).map(|p| [p[0] + 0.1, p[1] + 0.1, p[2] + 0.1]);
    for proj in [st::Projection::Spherical, st::Projection::Cylindrical, st::Projection::Mercator, st::Projection::TransverseCylindrical] {
        let transverse = proj == st::Projection::TransverseCylindrical;
        for deg in [180.0, 171.3, -163.7] {
            let r = rot(if transverse { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }, deg);
            let g = st::kmat(f, c) * r.transpose() * st::inv(&st::kmat(f, c));
            let cp = st::ComposeParams { projection: proj, f, c, blend: st::Blend::Average, scale: 1.0, ..Default::default() };
            let b = st::bounds(&[st::outline(&g, h, w, proj, f, c, cp.lens(0), 24)]);
            let (u0, u1) = if transverse { (b.2, b.3) } else { (b.0, b.1) };
            let end = std::f64::consts::PI * f;
            assert!((u0 + end).abs() <= 1.0 && (u1 - end).abs() <= 1.0, "{proj:?} {deg}: {u0}…{u1}, the ends are ±{end}");
            let (_, cov) = st::compose(&[&img], &[g], b, &cp, &[1.0], &[1.0], &[(h, w)], true);
            let cov = cov.unwrap();
            // Half way up, both ends are covered to the last pixel.
            let (n, mid) = if transverse { (cov.h, ((0.0 - b.0) as usize).min(cov.w - 1)) } else { (cov.w, ((0.0 - b.2) as usize).min(cov.h - 1)) };
            let at = |k: usize| if transverse { cov.v[k * cov.w + mid] } else { cov.v[mid * cov.w + k] };
            assert!((0..6).all(|k| at(k) && at(n - 1 - k)), "{proj:?} {deg}: empty at the seam");
        }
    }
}

#[test]
fn a_photo_of_the_zenith_fills_the_top_of_a_spherical_panorama() {
    // A camera looking straight up (and one straight down): in a spherical (or
    // cylindrical) panorama its outline goes round the pole, and the cap
    // between its edge and the pole must be rendered too (it was left empty).
    let (h, w, f) = (300usize, 300usize, 250.0);
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let img = smooth_scene(h, w, 4).map(|p| [p[0] + 0.1, p[1] + 0.1, p[2] + 0.1]);
    for (proj, up) in [(st::Projection::Spherical, 90.0), (st::Projection::Spherical, -90.0), (st::Projection::Mollweide, 90.0), (st::Projection::TransverseCylindrical, 0.0)] {
        // Pointing at the pole: up/down for the others, sideways for the transverse projection.
        let r = if proj == st::Projection::TransverseCylindrical { rot([0.0, 1.0, 0.0], 90.0) } else { rot([1.0, 0.0, 0.0], up) };
        let g = st::kmat(f, c) * r.transpose() * st::inv(&st::kmat(f, c));
        let cp = st::ComposeParams { projection: proj, f, c, blend: st::Blend::Average, scale: 0.5, ..Default::default() };
        let o = st::outline(&g, h, w, proj, f, c, cp.lens(0), 24);
        let b = st::bounds(&[o]);
        let (out, cov) = st::compose(&[&img], &[g], b, &cp, &[1.0], &[1.0], &[(h, w)], true);
        let cov = cov.unwrap();
        // The rows (columns, transverse) at the pole side are covered across.
        // The pole's side: the one where the box reaches the projection's limit.
        let (la, lb) = (4.0 * f, if proj == st::Projection::Spherical { std::f64::consts::FRAC_PI_2 * f } else { 2f64.sqrt() * f });
        let (lines, len, at): (usize, usize, Box<dyn Fn(usize, usize) -> bool>) = if proj == st::Projection::TransverseCylindrical {
            assert!(b.0 <= -la + 1.0 || b.1 >= la - 1.0, "{proj:?}: box {b:?} does not reach the pole");
            let left = b.0 <= -la + 1.0;
            (out.w, out.h, Box::new(move |line, k| cov.v[k * cov.w + if left { line } else { cov.w - 1 - line }]))
        } else {
            assert!(b.2 <= -lb + 1.0 || b.3 >= lb - 1.0, "{proj:?}: box {b:?} does not reach the pole");
            let top = b.2 <= -lb + 1.0;
            (out.h, out.w, Box::new(move |line, k| cov.v[(if top { line } else { cov.h - 1 - line }) * cov.w + k]))
        };
        let edge: Vec<f64> = (0..3.min(lines)).map(|l| (0..len).filter(|&k| at(l, k)).count() as f64 / len as f64).collect();
        println!("{proj:?} {up}: box {b:?}, pole side covered {edge:.2?}");
        // Mollweide's pole is a single point: only its middle is covered there.
        let need = if proj == st::Projection::Mollweide { 0.02 } else { 0.95 };
        assert!(edge.iter().all(|&e| e >= need), "{proj:?} {up}: the pole side is covered only {edge:?}");
    }
}

#[test]
fn sky_grid_mapping_and_names() {
    use st::sky_grid;
    // Names: bright stars and the Messier objects, with sizes for the deep-sky ones.
    let l = sky_grid::labels();
    assert!(l.iter().filter(|x| x.star).count() > 150 && l.iter().filter(|x| !x.star).count() > 100);
    let vega = l.iter().find(|x| x.name == "Vega").expect("Vega");
    let (ra, dec) = st::solve::radec(&vega.dir);
    assert!((ra - 279.23).abs() < 0.1 && (dec - 38.78).abs() < 0.1, "Vega at {ra}, {dec}");
    let m31 = l.iter().find(|x| x.name.starts_with("M31 ")).expect("M31");
    assert!(m31.size > 2.0, "M31 {}°", m31.size);
    // Catalogue names next to the proper ones; every label has one.
    assert_eq!((vega.cat.as_str(), m31.cat.as_str()), ("α Lyrae", "M31"));
    assert_eq!(l.iter().find(|x| x.name == "Mirfak").map(|x| x.cat.as_str()), Some("α Persei"));
    assert_eq!(l.iter().find(|x| x.name == "h Persei Cluster").map(|x| x.cat.as_str()), Some("NGC 869"));
    assert!(l.iter().all(|x| !x.cat.is_empty()));
    // The rotation from pairs of sky and panorama directions, with a little noise.
    let r = rot([0.2, 0.9, -0.4], 73.0);
    let mut rng = ChaCha8Rng::seed_from_u64(3);
    let pairs: Vec<(V3, V3)> = random_sky(300, 8).into_iter().map(|d| (d, r * d + V3::new(randn(&mut rng), randn(&mut rng), randn(&mut rng)) * 1e-3)).collect();
    let (fit, spread) = sky_grid::fit(&pairs).unwrap();
    assert!((fit - r).norm() < 2e-3 && spread < 0.15, "spread {spread}°");
    assert_eq!(sky_grid::ra_text(50.0), "3h20m");
    assert_eq!(sky_grid::ra_text(90.0), "6h");
    assert_eq!(sky_grid::dec_text(-12.5), "−12.5°");
    assert_eq!(sky_grid::dec_text(30.0), "+30°");
    assert!(sky_grid::grid_step(3.0) == 5.0 && sky_grid::ra_step(3.0) == 5.0);
}

#[test]
fn a_stack_saved_as_fits_carries_sky_coordinates() {
    // A rendered sky (catalogue stars as small discs) over a dark landscape at the bottom.
    let (h, w) = (800usize, 1200usize);
    let (r, f) = (rot([0.3, -1.0, 0.2], 125.0), 900.0);
    let mut img = Img::new(h, w);
    let mut rng = ChaCha8Rng::seed_from_u64(9);
    for p in img.px.iter_mut() {
        let v = 0.02 + 0.003 * randn(&mut rng) as f32;
        *p = [v, v, v];
    }
    // Every catalogue star (to magnitude 8), brighter by magnitude, with a little barrel distortion.
    let cat = st::solve::catalog();
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    for (k, d) in cat.dir.iter().enumerate() {
        let v = r.transpose() * d;
        if v[2] < 0.1 {
            continue;
        }
        let (px, py) = st::distort(c[0] + f * v[0] / v[2], c[1] + f * v[1] / v[2], c, st::Lens::new(-0.02, 0.0, f));
        let b = (10f64.powf(-0.4 * (cat.mag[k] as f64 - 3.0))).min(3.0) as f32;
        for dy in -2i64..=2 {
            for dx in -2i64..=2 {
                let (x, y) = (px.round() as i64 - 1 + dx, py.round() as i64 - 1 + dy);
                if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                    let g = (-(((x + 1) as f64 - px).powi(2) + ((y + 1) as f64 - py).powi(2)) / 1.2).exp() as f32 * b;
                    let q = &mut img.px[y as usize * w + x as usize];
                    *q = [q[0] + g, q[1] + g, q[2] + g];
                }
            }
        }
    }
    for y in (h * 3 / 4)..h {
        for x in 0..w {
            img.px[y * w + x] = [0.01, 0.012, 0.008];
        }
    }
    let cfg = sk::StackConfig { output: "x.fits".into(), ..Default::default() };
    let (cards, line) = sk::post::sky_cards(&cfg, "x.fits", &img);
    assert!(!cards.is_empty(), "{line:?}");
    // The reference pixel is the centre, its RA / Dec where the camera points.
    let get = |k: &str| cards.iter().find(|c| c.key == k).map(|c| c.value.trim().parse::<f64>().unwrap()).unwrap();
    let (ra, dec) = st::solve::radec(&(r * V3::new(0.0, 0.0, 1.0)));
    let d = st::solve::direction(get("CRVAL1"), get("CRVAL2")).dot(&st::solve::direction(ra, dec)).clamp(-1.0, 1.0).acos().to_degrees();
    assert!(d < 0.05, "centre {d}° off");
    assert!((get("CRPIX1") - 600.5).abs() < 1e-6 && (get("CRPIX2") - 400.5).abs() < 1e-6);
    assert!(cards.iter().any(|c| c.value.contains("RA---TAN-SIP")));
    // Star trails and TIFF get none.
    let trails = sk::StackConfig { composition: sk::Composition::StarTrails, ..cfg.clone() };
    assert!(sk::post::sky_cards(&trails, "x.fits", &img).0.is_empty());
    assert!(sk::post::sky_cards(&cfg, "x.tif", &img).0.is_empty());
}

#[test]
fn vignetting_is_found_in_the_overlaps() {
    use st::vignette;
    // A smooth sky (a gradient with slow waves), cut into four photos side by side
    // (overlapping by a third), each darker towards its corners and with its own gain.
    let (h, w, step) = (600usize, 900usize, 600usize);
    let sky = |x: f64, y: f64| 0.25 + 0.15 * (x / 700.0).sin() + 0.2 * y / h as f64 + 0.05 * (y / 230.0 + x / 410.0).cos();
    let b_true = [-0.55, 0.12, 0.0];
    let gains = [1.0, 1.3, 0.8, 1.1];
    let photos: Vec<Img> = (0..4)
        .map(|k| {
            Img::from_vec(
                h,
                w,
                (0..h * w)
                    .map(|n| {
                        let (y, x) = (n / w, n % w);
                        let v = sky((x + k * step) as f64, y as f64) * gains[k] * vignette::ln_falloff(&b_true, vignette::radius2(x as f64 + 1.0, y as f64 + 1.0, h, w)).exp();
                        [v as f32, (v * 1.1) as f32, (v * 1.3) as f32]
                    })
                    .collect(),
            )
        })
        .collect();
    let g: Vec<st::M3> = (0..4).map(|k| st::M3::new(1.0, 0.0, (k * step) as f64, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0)).collect();
    let refs: Vec<&Img> = photos.iter().collect();
    let v = vignette::estimate(&refs, &g, &[st::Lens::default(); 4], &[(0, 1), (1, 2), (2, 3)], 0, false).unwrap();
    let corner = vignette::ln_falloff(&v.b, 1.0);
    assert!((corner - vignette::ln_falloff(&b_true, 1.0)).abs() < 0.03, "corners {corner:.3} (true {:.3}), {:?}", vignette::ln_falloff(&b_true, 1.0), v);
    for k in 1..4 {
        // The gain found makes photo k as bright as photo 0.
        assert!((v.gains[k] * gains[k] - 1.0).abs() < 0.02, "photo {k}: gain {:.3} for {:.3}", v.gains[k], gains[k]);
    }
    assert!(v.corner_ev() < -0.5);
    // The same photos without vignetting: none found.
    let flat: Vec<Img> = (0..4).map(|k| Img::from_vec(h, w, (0..h * w).map(|n| { let v = sky(((n % w) + k * step) as f64, (n / w) as f64) as f32; [v, v, v] }).collect())).collect();
    let refs: Vec<&Img> = flat.iter().collect();
    let v0 = vignette::estimate(&refs, &g, &[st::Lens::default(); 4], &[(0, 1), (1, 2), (2, 3)], 0, false).unwrap();
    assert!(vignette::ln_falloff(&v0.b, 1.0).abs() < 0.03, "{:?}", v0.b);
}

/// Each photo's own gradient (the sky brightening towards a town while the
/// panorama was shot) is found in the overlaps together with the vignetting:
/// the photos then agree where they overlap, which they cannot without it.
#[test]
fn gradients_per_photo_are_found_in_the_overlaps() {
    use st::vignette;
    let (h, w, step) = (600usize, 900usize, 600usize);
    let sky = |x: f64, y: f64| 0.25 + 0.15 * (x / 700.0).sin() + 0.2 * y / h as f64 + 0.05 * (y / 230.0 + x / 410.0).cos();
    let b_true = [-0.45, 0.1, 0.0];
    let gains = [1.0, 1.2, 0.85, 1.1];
    // Left / right they do not grow along the row on average (the last as the
    // first): that alone the overlaps cannot tell from vignetting.
    let tilts = [[0.0, 0.0], [0.25, -0.1], [-0.15, 0.2], [0.0, 0.1]];
    let make = |with_tilt: bool| -> Vec<Img> {
        (0..4)
            .map(|k| {
                Img::from_vec(
                    h,
                    w,
                    (0..h * w)
                        .map(|n| {
                            let (y, x) = (n / w, n % w);
                            let (fx, fy) = (x as f64 + 1.0, y as f64 + 1.0);
                            let t = if with_tilt { vignette::ln_tilt(tilts[k], fx, fy, h, w) } else { 0.0 };
                            let v = sky((x + k * step) as f64, y as f64) * gains[k] * (vignette::ln_falloff(&b_true, vignette::radius2(fx, fy, h, w)) + t).exp();
                            [v as f32, (v * 1.1) as f32, (v * 1.3) as f32]
                        })
                        .collect(),
                )
            })
            .collect()
    };
    let g: Vec<st::M3> = (0..4).map(|k| st::M3::new(1.0, 0.0, (k * step) as f64, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0)).collect();
    let lenses = [st::Lens::default(); 4];
    let pairs = [(0, 1), (1, 2), (2, 3)];
    let photos = make(true);
    let refs: Vec<&Img> = photos.iter().collect();
    let v = vignette::estimate(&refs, &g, &lenses, &pairs, 0, true).unwrap();
    // What the overlaps of a row can tell: a gradient common to every photo looks
    // like the sky's own (it is left in), and one growing steadily along the row
    // like vignetting. Up / down: the differences between the photos; left /
    // right: how the differences change from photo to photo.
    for k in 1..4 {
        let (found, truth) = (v.tilts[k][1] - v.tilts[0][1], tilts[k][1] - tilts[0][1]);
        assert!((found - truth).abs() < 0.03, "photo {k}, up / down: {found:.3} for {truth:.3}; {:?}", v.tilts);
    }
    for k in 1..3 {
        let second = |t: &dyn Fn(usize) -> f64| t(k + 1) - 2.0 * t(k) + t(k - 1);
        let (found, truth) = (second(&|i| v.tilts[i][0]), second(&|i| tilts[i][0]));
        assert!((found - truth).abs() < 0.04, "photo {k}, left / right: {found:.3} for {truth:.3}; {:?}", v.tilts);
    }
    let corner = vignette::ln_falloff(&v.b, 1.0);
    assert!((corner - vignette::ln_falloff(&b_true, 1.0)).abs() < 0.04, "corners {corner:.3} (true {:.3})", vignette::ln_falloff(&b_true, 1.0));
    assert!(v.spread < 0.006, "the overlaps agree: {:.4}", v.spread);
    // Without the gradients the same photos keep disagreeing where they overlap.
    let v0 = vignette::estimate(&refs, &g, &lenses, &pairs, 0, false).unwrap();
    assert!(v0.tilts.iter().all(|t| *t == [0.0; 2]));
    assert!(v0.spread > 3.0 * v.spread && v0.spread > 0.01, "{:.4} vs {:.4}", v0.spread, v.spread);
    // Photos without gradients of their own: next to none found (under 0.05 EV,
    // about 3 %: what the light pull on the fall-off leaves along the row).
    let plain = make(false);
    let refs: Vec<&Img> = plain.iter().collect();
    let vp = vignette::estimate(&refs, &g, &lenses, &pairs, 0, true).unwrap();
    assert!(vp.tilts.iter().all(|&t| vignette::tilt_ev(t) < 0.05), "{:?}", vp.tilts);
    assert!((vignette::ln_falloff(&vp.b, 1.0) - vignette::ln_falloff(&b_true, 1.0)).abs() < 0.04, "{:?}", vp.b);
}

/// The composer takes a photo's own gradient out: a flat grey photo with a
/// gradient comes out flat.
#[test]
fn compose_takes_a_photos_gradient_out() {
    use st::vignette;
    let (h, w) = (200usize, 300usize);
    let t = [0.4, -0.2];
    let img = Img::from_vec(h, w, (0..h * w).map(|n| { let v = (0.3 * vignette::ln_tilt(t, (n % w) as f64 + 1.0, (n / w) as f64 + 1.0, h, w).exp()) as f32; [v, v, v] }).collect());
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    let cp = st::ComposeParams { projection: st::Projection::Rectilinear, f: 400.0, c, blend: st::Blend::Average, tilts: vec![t], ..Default::default() };
    let (out, _) = st::compose(&[&img], &[st::M3::identity()], (-140.0, 140.0, -90.0, 90.0), &cp, &[1.0], &[1.0], &[(h, w)], false);
    let vals: Vec<f32> = out.px.iter().map(|p| p[0]).filter(|&v| v > 0.0).collect();
    let (lo, hi) = vals.iter().fold((f32::MAX, 0.0f32), |(a, b), &v| (a.min(v), b.max(v)));
    assert!(vals.len() > 1000 && (hi / lo - 1.0) < 0.01, "flat after: {lo:.4}–{hi:.4} of {}", vals.len());
}

/// Mono frames (a mono camera) are kept as one channel and stack to the same
/// result as the same frames kept in colour.
#[test]
fn mono_frames_stack_on_one_channel() {
    let sc = scene(300, 4);
    let grey: Vec<Img> = (1..=6)
        .map(|k| frame(&sc, k, 0.002, 0.0, 300 + k as u64, 1.0, 1.1).map(|c| {
            let l = luminance(c);
            [l, l, l]
        }))
        .collect();
    // The same frames with a trace of colour: kept in three channels.
    let tinted: Vec<Img> = grey.iter().map(|im| im.map(|c| [c[0], c[1], c[2] + 1e-3])).collect();
    let (mut cfg, lookup, _d1) = memstack(grey);
    cfg.sky = sk::Sky { mode: sk::SkyMode::All, ..line_sky() };
    cfg.bg_extraction.0 = false;
    cfg.color_calibration = false;
    let mono = run(&cfg, &lookup);
    assert!(mono.log.iter().any(|l| l.contains("mono frames")), "{:?}", mono.log);
    assert!(mono.raw.px.iter().all(|p| p[0] == p[1] && p[1] == p[2]));
    let (mut cfg2, lookup2, _d2) = memstack(tinted);
    cfg2.sky = cfg.sky.clone();
    cfg2.bg_extraction.0 = false;
    cfg2.color_calibration = false;
    let colour = run(&cfg2, &lookup2);
    assert!(!colour.log.iter().any(|l| l.contains("mono frames")));
    let worst = mono.raw.px.iter().zip(&colour.raw.px).map(|(a, b)| (a[0] - b[0]).abs()).fold(0.0f32, f32::max);
    assert!(worst < 2e-3, "mono and colour stacks differ by {worst}");
}

/// Lights of three filters are stacked filter by filter (each with its own
/// flat, the shared darks of the right exposure), aligned, cut and combined;
/// each filter's stack is saved too.
#[test]
fn filters_are_stacked_apart_and_combined() {
    use sk::channels::Filter;
    let sc = scene(300, 9);
    let grey = |im: Img, g: f32| im.map(|c| {
        let l = luminance(c) * g;
        [l, l, l]
    });
    let mut imgs = Vec::new();
    let mut tags = Vec::new();
    for (fi, (f, g)) in [(Filter::Ha, 1.0f32), (Filter::Oiii, 0.4), (Filter::Sii, 0.1)].into_iter().enumerate() {
        for k in 1..=5 {
            // A different pointing per filter (dither / another night).
            imgs.push(grey(frame(&sc, k + 3 * fi, 0.002, 0.0, 500 + (10 * fi + k) as u64, 1.0, 1.1), g));
            tags.push(f);
        }
    }
    let (mut cfg, mut lookup, dir) = memstack(imgs);
    for (p, f) in cfg.stars.clone().iter().zip(&tags) {
        cfg.filters.insert(p.clone(), *f);
    }
    // Shared darks: 300 s (the lights' exposure, in the names) and 60 s (would spoil it).
    for (name, v) in [("mem/dark_300s.tif", 0.0f32), ("mem/dark_60s.tif", 0.5)] {
        lookup.insert(name.into(), Img::filled(H, W, [v; 3]));
        cfg.darks.push(name.into());
    }
    let lights: Vec<String> = cfg.stars.iter().map(|p| p.replace(".tif", "_300s.tif")).collect();
    for (old, new) in cfg.stars.clone().iter().zip(&lights) {
        let im = lookup.remove(old).unwrap();
        lookup.insert(new.clone(), im);
        let f = cfg.filters.remove(old).unwrap();
        cfg.filters.insert(new.clone(), f);
    }
    cfg.stars = lights;
    assert_eq!(sk::matching_darks(&cfg.darks, &cfg.stars), vec!["mem/dark_300s.tif".to_string()]);
    cfg.sky = sk::Sky { mode: sk::SkyMode::All, ..line_sky() };
    cfg.output = dir.path().join("nebula.tif").to_string_lossy().to_string();
    let r = run(&cfg, &lookup);
    let al = r.channels.as_ref().expect("filters combined");
    assert_eq!(al.channels.len(), 3);
    assert_eq!(al.reference, Filter::Ha);
    let k = al.auto_factors(true);
    assert!((k[1] - 2.5).abs() < 0.6 && (k[2] - 10.0).abs() < 3.0, "auto strengths {k:?}");
    assert_eq!(r.saved.len(), 4, "{:?}", r.saved);
    for f in ["Ha", "OIII", "SII"] {
        assert!(dir.path().join(format!("nebula_{f}.fits")).is_file(), "{f} stack saved");
    }
    assert!(r.log.iter().any(|l| l.contains("aligned to Ha")), "{:?}", r.log);
    // A light without a filter among filtered ones is refused.
    let mut c2 = cfg.clone();
    c2.filters.remove(&c2.stars[0]);
    let loader = |p: &str| lookup.get(p).cloned().ok_or_else(|| format!("no frame {p}"));
    let err = sk::stack(&c2, false, &no_progress, Some(&loader)).err().expect("refused");
    assert!(err.contains("no filter"), "{err}");
}

/// Where each filter's calibration frames come from: its own, else the shared
/// ones (Auto); flats of another filter (one set taken through L for all); none.
/// And a numbered filter wheel's header ("1") is kept for mapping by hand.
#[test]
fn calibration_per_filter() {
    use sk::channels::Filter;
    use sk::{CalKind, CalSource};
    let mut cfg = sk::StackConfig::default();
    let flats = vec!["flat_L.fits".to_string(), "flat_Ha.fits".to_string(), "flat_any.fits".to_string()];
    cfg.filters.insert(flats[0].clone(), Filter::L);
    cfg.filters.insert(flats[1].clone(), Filter::Ha);
    // Auto: Hα has its own; OIII has none, so the shared one.
    assert_eq!(cfg.calibration_for(Filter::Ha, CalKind::Flat, &flats), (vec![flats[1].clone()], CalSource::Own));
    assert_eq!(cfg.calibration_for(Filter::Oiii, CalKind::Flat, &flats), (vec![flats[2].clone()], CalSource::Shared));
    // No shared flats: OIII gets none by itself …
    let two = flats[..2].to_vec();
    assert_eq!(cfg.calibration_for(Filter::Oiii, CalKind::Flat, &two).1, CalSource::None);
    // … unless told to use L's.
    cfg.cal_source.insert((Filter::Oiii, CalKind::Flat), CalSource::From(Filter::L));
    assert_eq!(cfg.calibration_for(Filter::Oiii, CalKind::Flat, &two), (vec![flats[0].clone()], CalSource::From(Filter::L)));
    cfg.cal_source.insert((Filter::Ha, CalKind::Flat), CalSource::None);
    assert!(cfg.calibration_for(Filter::Ha, CalKind::Flat, &flats).0.is_empty());
    for s in [CalSource::Auto, CalSource::Own, CalSource::Shared, CalSource::From(Filter::Sii), CalSource::None] {
        assert_eq!(CalSource::from_key(&s.key()), Some(s));
    }
    // A filter wheel that writes its position: not a filter, but kept as text.
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("light_001.fits").to_string_lossy().to_string();
    io::fits::write_fits_with(&p, &Img::filled(8, 8, [0.1; 3]), &[io::fits::Card::text("FILTER", "1", "")]).unwrap();
    assert_eq!(io::filter_of(&p), None);
    assert_eq!(io::filter_text(&p).as_deref(), Some("1"));
    let q = dir.path().join("light_002.fits").to_string_lossy().to_string();
    io::fits::write_fits_with(&q, &Img::filled(8, 8, [0.1; 3]), &[io::fits::Card::text("FILTER", "H-Alpha 3nm", "")]).unwrap();
    assert_eq!(io::filter_of(&q), Some(Filter::Ha));
}

/// Background extraction strength: 0 leaves the image, 1 takes the whole
/// gradient out, 0.5 half of it (the mean level stays).
#[test]
fn background_extraction_strength() {
    let (h, w) = (60, 80);
    let img = Img::from_fn(h, w, |_, x| {
        let v = 0.1 + 0.1 * x as f32 / w as f32;
        [v, v, v]
    });
    let wt = Gray::filled(h, w, 1.0);
    let model = sk::poly_background(&img, &wt, 1);
    let span = |im: &Img| im.at(30, w - 1)[0] - im.at(30, 0)[0];
    let full = sk::subtract_background(&img, model.clone(), 1.0);
    let half = sk::subtract_background(&img, model.clone(), 0.5);
    let none = sk::subtract_background(&img, model, 0.0);
    assert!(span(&full).abs() < 0.003, "{}", span(&full));
    assert!((span(&half) - span(&img) / 2.0).abs() < 0.003, "{} of {}", span(&half), span(&img));
    assert!((span(&none) - span(&img)).abs() < 1e-6);
    assert!((half.at(30, 40)[0] - img.at(30, 40)[0]).abs() < 0.003, "the level stays");
}

/// RBF background extraction (and its samples) also without a sky region
/// drawn: the whole frame counts as sky, as with All sky.
#[test]
fn rbf_without_a_sky_region() {
    let (h, w) = (120, 160);
    let img = Img::from_fn(h, w, |y, x| {
        let v = 0.05 + 0.1 * x as f32 / w as f32 + 0.05 * y as f32 / h as f32;
        [v, v, v]
    });
    let wt = Gray::filled(h, w, 1.0);
    let mut cfg = sk::StackConfig::default();
    cfg.bg_extraction.0 = true;
    cfg.bg_model = sk::BgModel::Rbf;
    for mode in [sk::SkyMode::None, sk::SkyMode::All] {
        cfg.sky.mode = mode;
        let p = sk::postprocess(&img, &wt, &cfg, 2.0, None);
        assert!(p.samples.len() > 8, "{mode:?}: {} samples", p.samples.len());
    }
}

/// A pair counts its inliers against the matches where the two images overlap,
/// not against wrong matches elsewhere (repeating patterns, things near a
/// hand-held camera); fifty agreeing inliers make a pair whatever their share.
#[test]
fn pair_acceptance_counts_the_overlap() {
    // Image j (400 × 600) lies 450 px right of image i: they share a strip 150 px wide.
    let h = st::M3::new(1.0, 0.0, 450.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);
    let (hh, ww) = (400usize, 600usize);
    let mut pi: Vec<st::Pt> = Vec::new();
    let mut pj: Vec<st::Pt> = Vec::new();
    // 40 right matches in the shared strip.
    for k in 0..40 {
        let (x, y) = (5.0 + (k % 8) as f64 * 17.0, 10.0 + (k / 8) as f64 * 70.0);
        pj.push([x, y]);
        pi.push([x + 450.0, y]);
    }
    // 300 wrong matches outside it (a railing repeated across both photos).
    for k in 0..300 {
        pj.push([200.0 + (k % 20) as f64 * 19.0, 5.0 + (k / 20) as f64 * 25.0]);
        pi.push([10.0 + (k % 20) as f64 * 20.0, 7.0 + (k / 20) as f64 * 25.0]);
    }
    let inl: Vec<st::Pt> = pj[..40].to_vec();
    let nf = st::matches_in_overlap(&h, &pi, &pj, (hh, ww), (hh, ww));
    assert_eq!(nf, 40, "matches in the overlap");
    assert!(st::accept_pair(nf, 40, &h, hh, ww, 20, &inl).0, "accepted");
    // Counted against all 340 matches it was rejected.
    assert!(!st::accept_pair(pi.len(), 40, &h, hh, ww, 20, &inl).0);
    // 30 wrong matches inside the strip as well: 40 of 70 is still a pair; 12 of 70 is not.
    assert!(st::accept_pair(70, 40, &h, hh, ww, 10, &inl).0);
    assert!(!st::accept_pair(70, 12, &h, hh, ww, 10, &inl[..12]).0);
    // Fifty inliers are a pair even among a thousand matches.
    let many: Vec<st::Pt> = (0..50).map(|k| [5.0 + (k % 10) as f64 * 14.0, 10.0 + (k / 10) as f64 * 80.0]).collect();
    assert!(st::accept_pair(1000, st::STRONG_INLIERS, &h, hh, ww, 20, &many).0);
    assert!(!st::accept_pair(1000, st::STRONG_INLIERS - 1, &h, hh, ww, 20, &many).0);
}

/// Saved images carry a colour profile (#6) and the source photo's EXIF data
/// (#7): JPEG, PNG and TIFF; a TIFF still reads back as the same pixels.
#[test]
fn saved_images_carry_profile_and_exif() {
    use image::ImageDecoder;
    // Not tiny: the image crate reads TIFF tags only up to about the image's own size.
    let img = smooth_scene(200, 300, 9);
    let dir = tempfile::tempdir().unwrap();
    let pj = |n: &str| dir.path().join(n).to_string_lossy().to_string();
    // A "camera" JPEG to take the data from.
    let mut cam = io::Exif::default();
    cam.ifd0.push(io::meta::Entry::ascii(0x010F, "NIKON CORPORATION"));
    cam.ifd0.push(io::meta::Entry::ascii(0x0110, "NIKON Z 8"));
    cam.exif.push(io::meta::Entry::short(0x8827, 1000));
    cam.exif.push(io::meta::Entry::ascii(0x9003, "2025:01:23 12:54:37"));
    cam.exif.push(io::meta::Entry::ascii(0xA434, "NIKKOR Z MC 105mm f/2.8 VR S"));
    let src = pj("camera.jpg");
    io::save_image_with(&src, &img, 90, &io::Meta::new(io::Profile::Srgb, Some(cam))).unwrap();
    let x = io::Exif::read(&src).expect("the camera JPEG's EXIF");
    let icc = |p: &str| -> Vec<u8> {
        let r = image::ImageReader::open(p).unwrap().with_guessed_format().unwrap();
        r.into_decoder().unwrap().icc_profile().unwrap().expect(p)
    };
    for (name, profile, desc) in [("p.tif", io::Profile::Srgb, "sRGB"), ("p.png", io::Profile::Srgb, "sRGB"), ("p.jpg", io::Profile::Srgb, "sRGB"), ("lin.tif", io::Profile::LinearSrgb, "Linear sRGB"), ("a.png", io::Profile::AdobeRgb, "Adobe RGB")] {
        let p = pj(name);
        io::save_image_with(&p, &img, 95, &io::Meta::new(profile, Some(x.clone()))).unwrap();
        let back = io::Exif::read(&p).unwrap_or_else(|| panic!("{name}: no EXIF"));
        let text = |t: u16| back.get(t).and_then(|e| e.text()).unwrap_or_default();
        assert_eq!(text(0x0110), "NIKON Z 8", "{name}");
        assert_eq!(text(0xA434), "NIKKOR Z MC 105mm f/2.8 VR S", "{name}");
        assert_eq!(text(0x9003), "2025:01:23 12:54:37", "{name}");
        assert_eq!(back.get(0x8827).and_then(|e| e.uint()), Some(1000), "{name}");
        let prof = icc(&p);
        assert!(prof.windows(desc.len()).any(|w| w == desc.as_bytes()), "{name}: profile is not {desc}");
        let l = io::load_any(&p, &io::LoadOptions::default()).unwrap();
        assert_eq!((l.h, l.w), (200, 300), "{name}");
        if !name.ends_with("jpg") {
            let err = l.px.iter().zip(&img.px).map(|(a, b)| (a[0] - b[0]).abs()).fold(0f32, f32::max);
            assert!(err < 1e-4, "{name}: pixels changed by {err}");
        }
    }
    // Camera data too large for a JPEG segment (a 64 KB description): saved without it, not failed.
    let mut big = x.clone();
    big.ifd0.push(io::meta::Entry::ascii(0x010E, &"x".repeat(65_000)));
    let p = pj("big.jpg");
    io::save_image_with(&p, &img, 90, &io::Meta::new(io::Profile::Srgb, Some(big.clone()))).unwrap();
    assert!(io::Exif::read(&p).is_none());
    io::save_image_with(&pj("big.tif"), &img, 90, &io::Meta::new(io::Profile::Srgb, Some(big))).unwrap();
    assert!(io::Exif::read(&pj("big.tif")).is_some_and(|x| x.get(0x010E).is_some()));
    // Without camera data: still the profile (a darktable user saw a PNG too light without it).
    let p = pj("plain.png");
    io::save_panorama(&p, &img).unwrap();
    assert!(icc(&p).windows(4).any(|w| w == b"sRGB"));
    // A stack: linear data is linear sRGB; the image has the chosen colour space and curve.
    let mut cfg = sk::StackConfig::default();
    assert_eq!(cfg.profile("m.fits"), io::Profile::LinearSrgb);
    assert_eq!(cfg.profile("m.tif"), io::Profile::Srgb);
    cfg.color_space = sk::ColorSpace::AdobeRgb;
    assert_eq!(cfg.profile("m.jpg"), io::Profile::AdobeRgb);
    cfg.tone = sk::Tone::Linear;
    assert_eq!(cfg.profile("m.tif"), io::Profile::LinearAdobeRgb);
    cfg.save_linear = Some(true);
    assert_eq!(cfg.profile("m.tif"), io::Profile::LinearSrgb);
}


/// Embedded colour profiles read back as what they are: PanoStitch's own in
/// TIFF, PNG and JPEG, the usual names of other programs (version 2 and 4
/// profiles), and any other RGB profile as its bytes.
#[test]
fn embedded_profiles_are_recognised() {
    use io::{Icc, Meta, Profile};
    let img = smooth_scene(200, 300, 4);
    let dir = tempfile::tempdir().unwrap();
    let pj = |n: &str| dir.path().join(n).to_string_lossy().to_string();
    for p in [Profile::Srgb, Profile::LinearSrgb, Profile::AdobeRgb, Profile::LinearAdobeRgb] {
        for ext in ["tif", "png", "jpg"] {
            let f = pj(&format!("{}.{ext}", p.name().replace(' ', "_")));
            io::save_image_with(&f, &img, 90, &Meta::new(p, None)).unwrap();
            assert_eq!(Icc::read(&f), Icc::Own(p), "{f}");
        }
    }
    // No profile, a RAW name, FITS: sRGB (the caller treats FITS as linear).
    let f = pj("none.png");
    io::save_image_with(&f, &img, 90, &Meta::default()).unwrap();
    assert_eq!(Icc::read(&f), Icc::Own(Profile::Srgb));
    assert_eq!(Icc::read("/nonexistent/x.nef"), Icc::Own(Profile::Srgb));
    // Another RGB profile is carried as it is; a greyscale one is not taken for RGB.
    let mut other = Profile::AdobeRgb.icc();
    let at = other.windows(16).position(|b| b == b"Adobe RGB (1998)").unwrap();
    other[at..at + 16].copy_from_slice(b"Wide Gamut RGB  ");
    for ext in ["tif", "png", "jpg"] {
        let f = pj(&format!("other.{ext}"));
        io::save_image_with(&f, &img, 90, &Meta::with(Icc::Copied(other.clone()), None)).unwrap();
        assert_eq!(Icc::read(&f), Icc::Copied(other.clone()), "{ext}");
    }
    let mut grey = other.clone();
    grey[16..20].copy_from_slice(b"GRAY");
    let f = pj("grey.jpg");
    io::save_image_with(&f, &img, 90, &Meta::with(Icc::Copied(grey), None)).unwrap();
    assert_eq!(Icc::read(&f), Icc::Own(Profile::Srgb));
    // Names as other programs write them: a version 2 "desc" and a version 4 "mluc" text.
    let v4 = |name: &str| -> Vec<u8> {
        let u: Vec<u8> = name.encode_utf16().flat_map(|c| c.to_be_bytes()).collect();
        let mut tag = b"mluc\0\0\0\0".to_vec();
        tag.extend(1u32.to_be_bytes());
        tag.extend(12u32.to_be_bytes());
        tag.extend(b"enUS");
        tag.extend((u.len() as u32).to_be_bytes());
        tag.extend(28u32.to_be_bytes());
        tag.extend(u);
        let mut p = vec![0u8; 128];
        p[16..20].copy_from_slice(b"RGB ");
        p[36..40].copy_from_slice(b"acsp");
        p.extend(1u32.to_be_bytes());
        p.extend(b"desc");
        p.extend(144u32.to_be_bytes());
        p.extend((tag.len() as u32).to_be_bytes());
        p.extend(tag);
        let n = p.len() as u32;
        p[0..4].copy_from_slice(&n.to_be_bytes());
        p
    };
    assert_eq!(Profile::recognise(&v4("sRGB IEC61966-2.1")), Some(Profile::Srgb));
    assert_eq!(Profile::recognise(&v4("Adobe RGB (1998)")), Some(Profile::AdobeRgb));
    assert_eq!(Profile::recognise(&v4("Display P3")), None);
    let mut v2 = Profile::Srgb.icc();
    let at = v2.windows(4).position(|b| b == b"sRGB").unwrap();
    v2[at..at + 4].copy_from_slice(b"Wide");
    assert_eq!(Profile::recognise(&v2), None);
    // Linear data made viewable takes the curve; curved data keeps it.
    assert_eq!(Icc::Own(Profile::LinearAdobeRgb).stretched(), Icc::Own(Profile::AdobeRgb));
    assert_eq!(Icc::Own(Profile::Srgb).stretched(), Icc::Own(Profile::Srgb));
}

/// Cancel (an error from `progress`) stops loading the frames, not only once
/// every frame has been loaded, and stops combining.
#[test]
fn cancel_stops_loading_and_combining() {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let n = 60;
    let calls = AtomicUsize::new(0);
    let loader = |_: &str| -> Result<Img, String> {
        calls.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(100));
        Ok(smooth_scene(64, 64, 1))
    };
    let cfg = sk::StackConfig { stars: (0..n).map(|i| format!("/nonexistent/f{i:03}.tif")).collect(), ..Default::default() };
    for at in ["Loading, calibrating", "Combining"] {
        calls.store(0, Ordering::SeqCst);
        let cancel = AtomicBool::new(false);
        let progress = |m: &str| -> Result<(), String> {
            if m.starts_with(at) {
                cancel.store(true, Ordering::SeqCst); // Cancel pressed
            }
            if cancel.load(Ordering::SeqCst) {
                Err("Cancelled.".into())
            } else {
                Ok(())
            }
        };
        let r = sk::stack(&cfg, false, &progress, Some(&loader));
        assert_eq!(r.err().as_deref(), Some("Cancelled."), "{at}");
        let loaded = calls.load(Ordering::SeqCst);
        if at.starts_with("Loading") {
            assert!(loaded < n / 2, "Cancel at the first loaded frame, yet {loaded} of {n} frames were loaded");
        }
    }
}

/// Damaged or unusual files give an error (or open), never a panic; a hard
/// crop of a tiny image keeps a pixel; the saved size is the one shown.
#[test]
fn damaged_files_and_tiny_images() {
    let dir = tempfile::tempdir().unwrap();
    let pj = |n: &str| dir.path().join(n).to_string_lossy().to_string();
    let load = |p: &str| std::panic::catch_unwind(|| io::load_any(p, &Default::default())).unwrap_or_else(|_| panic!("reading {p} panicked"));
    // FITS: a non-ASCII byte in a keyword is skipped; an absurd size is an error.
    let card = |s: &[u8]| {
        let mut c = s.to_vec();
        c.resize(80, b' ');
        c
    };
    let fits = |extra: &[u8], n1: &[u8]| {
        let mut h = Vec::new();
        for c in [&b"SIMPLE  =                    T"[..], b"BITPIX  =                    8", b"NAXIS   =                    2", n1, b"NAXIS2  =                    4", extra, b"END"] {
            h.extend(card(c));
        }
        h.resize(2880, b' ');
        h.extend(vec![10u8; 16]);
        h.resize(2 * 2880, 0);
        h
    };
    std::fs::write(pj("odd.fits"), fits(b"OBSERV\xc5R= 'x'", b"NAXIS1  =                    4")).unwrap();
    let img = load(&pj("odd.fits")).expect("the image opens");
    assert_eq!((img.w, img.h), (4, 4));
    std::fs::write(pj("huge.fits"), fits(b"COMMENT", b"NAXIS1  = 9223372036854775807")).unwrap();
    assert!(load(&pj("huge.fits")).is_err());
    // XISF: one-value geometry, broken subblocks, sizes past the file.
    let xisf = |attrs: &str| {
        let xml = format!(r#"<?xml version="1.0"?><xisf version="1.0"><Image {attrs} sampleFormat="UInt8"/></xisf>"#);
        let mut b = b"XISF0100".to_vec();
        b.extend((xml.len() as u32).to_le_bytes());
        b.extend([0u8; 4]);
        b.extend(xml.as_bytes());
        b.resize(4096 + 100, 0);
        b
    };
    for (k, attrs) in [
        r#"geometry="100" location="attachment:4096:100""#,
        r#"geometry="10:10:1" location="attachment:4096:100" compression="zlib:100" subblocks="5""#,
        r#"geometry="10:10:1" location="attachment:4096:100" compression="zlib:100" subblocks="500,100""#,
        r#"geometry="10:10:1" location="attachment:4096:100" compression="lz4:99999999999""#,
        r#"geometry="10:10:1" location="attachment:18446744073709551615:100""#,
        r#"geometry="4294967296:4294967296:3" location="attachment:4096:100""#,
    ]
    .iter()
    .enumerate()
    {
        let p = pj(&format!("odd{k}.xisf"));
        std::fs::write(&p, xisf(attrs)).unwrap();
        assert!(load(&p).is_err(), "{attrs}");
    }
    // Masks from damaged project files: an impossible size, endless runs.
    assert!(Bits::from_runs(&[5, 3], usize::MAX, 2).is_empty());
    let m = Bits::from_runs(&[2, i64::MAX, i64::MAX, -4], 4, 4);
    assert_eq!(m.count(), 14);
    // A thin strip shrunk a lot (its short side below the averaging block).
    let strip = Img::from_fn(300, 2, |y, _| [y as f32 / 300.0; 3]);
    let r = panostitch::image::resize(&strip, 0.03);
    assert_eq!((r.h, r.w), (9, 1));
    assert!((r.px[4][0] - 0.5).abs() < 0.1, "{:?}", r.px);
    let r = panostitch::image::resize_exact(&strip, 9, 1);
    assert_eq!((r.h, r.w), (9, 1));
    // Post-processing: a hard crop of a tiny image; the predicted size is exact.
    let mut rng = ChaCha8Rng::seed_from_u64(6);
    for k in 0..300 {
        let (w, h) = (rng.gen_range(1..120), rng.gen_range(1..120));
        let img = Img::from_fn(h, w, |y, x| [x as f32 / w as f32, 0.5, y as f32 / h as f32]);
        let p = panostitch::finish::FinishParams {
            crop: [rng.gen_range(0.0..0.99), rng.gen_range(0.0..0.99), rng.gen_range(0.0..0.5), rng.gen_range(0.0..0.5)],
            quarter: rng.gen_range(0..4),
            angle: if k % 3 == 0 { rng.gen_range(-10.0..10.0) } else { 0.0 },
            long_edge: if k % 2 == 0 { rng.gen_range(1..150) } else { 0 },
            ..Default::default()
        };
        let g = std::panic::catch_unwind(|| panostitch::finish::geometry(&img, &p)).unwrap_or_else(|_| panic!("{w}×{h} {p:?}"));
        assert!(g.w >= 1 && g.h >= 1);
        assert_eq!(panostitch::finish::cropped_size(w, h, &p), (g.w, g.h), "{w}×{h}");
        let out = panostitch::finish::export_size(&g, &p);
        assert_eq!(panostitch::finish::output_size(w, h, &p), (out.w, out.h), "{w}×{h} {p:?}");
    }
}

/// Tiny images through the v0.5 image code: results or errors, never panics.
#[test]
fn tiny_images_through_the_v05_code() {
    use panostitch::image::{Gray, Img};
    let mut bad = Vec::new();
    for (h, w) in [(1usize, 1usize), (2, 3), (3, 2), (5, 5), (9, 16)] {
        let img = Img::from_fn(h, w, |y, x| [(x + y) as f32 / 10.0, 0.2, 0.1]);
        let mut check = |name: &str, f: &dyn Fn()| {
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err() {
                bad.push(format!("{name} {w}×{h}"));
            }
        };
        check("solve::sky_mask", &|| drop(panostitch::stitcher::solve::sky_mask(&img)));
        check("solve::photo_stars", &|| drop(panostitch::stitcher::solve::photo_stars(&img)));
        check("horizon::find_horizon", &|| drop(panostitch::stitcher::horizon::find_horizon(&img, None)));
        check("stacker::detect_sky", &|| drop(panostitch::stacker::detect_sky(&img, 96, None, 0.01)));
        check("finish::process", &|| drop(panostitch::finish::process(&img, &Default::default(), 1.0, &mut Default::default())));
        check("finish::fisheye_circle", &|| { let _ = panostitch::finish::fisheye_circle(&img); });
        check("timelapse::preview", &|| drop(panostitch::timelapse::preview(&img, &Default::default(), 1.0)));
        check("temporal::clean", &|| {
            use panostitch::timelapse::temporal::{clean, Prepared, Temporal};
            let t = Temporal { hot_pixels: true, trails: true, sky_frames: 3, ground_frames: 3 };
            let sky = Gray::from_fn(h, w, |y, _| if y < h / 2 { 1.0 } else { 0.0 });
            let ps: Vec<Prepared> = (0..3).map(|_| Prepared::new(img.clone(), &t, &sky)).collect();
            let get = |j: usize| ps.get(j);
            drop(clean(1, 3, &get, &t, &sky));
        });
    }
    assert!(bad.is_empty(), "panicked: {bad:?}");
}

#[test]
fn shrinking_averages_the_noise() {
    // A photo of pure noise rendered at a fraction of its size: each output
    // pixel must be the mean of the photo pixels it covers (noise down by the
    // shrinking factor), not one picked point (noise left as it was).
    let (h, w) = (600usize, 900usize);
    let mut seed = 12345u64;
    let mut rnd = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 33) as f32 / (1u64 << 31) as f32) - 0.5
    };
    let noise: Vec<f32> = (0..h * w).map(|_| rnd()).collect();
    let img = Img::from_fn(h, w, |y, x| { let v = 0.5 + 0.2 * noise[y * w + x]; [v, v, v] });
    let sd = |im: &Img| -> f64 {
        let v: Vec<f64> = im.px.iter().map(|p| p[0] as f64).collect();
        let m = v.iter().sum::<f64>() / v.len() as f64;
        (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
    };
    let s0 = sd(&img);
    let c = [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0];
    for scale in [0.5, 0.29] {
        let cp = st::ComposeParams { projection: st::Projection::Rectilinear, f: 5000.0, c, blend: st::Blend::Average, scale, ..Default::default() };
        let box_ = st::bounds(&[st::outline(&st::M3::identity(), h, w, cp.projection, cp.f, c, cp.lens(0), 24)]);
        let (out, _) = st::compose(&[&img], &[st::M3::identity()], box_, &cp, &[1.0], &[1.0], &[(h, w)], false);
        let inner = out.crop(4, out.h - 4, 4, out.w - 4);
        let r = sd(&inner) / s0;
        eprintln!("scale {scale}: noise {r:.3} of the photo's (ideal {scale})");
        assert!(r < 1.25 * scale, "scale {scale}: noise {r:.3} of the photo's, should be about {scale}");
        assert!((inner.px.iter().map(|p| p[0] as f64).sum::<f64>() / inner.px.len() as f64 - 0.5).abs() < 0.01, "brightness kept");
    }
}

#[test]
fn pre_edits_of_photos() {
    use st::pre::{rows_by_elevation, PreEdit, PreEdits};
    // Nothing set: the photo is returned as it was.
    let grey = Img::from_fn(40, 60, |_, _| [0.4f32, 0.4, 0.4]);
    assert_eq!(PreEdit::default().apply(&grey, false).px, grey.px);
    // +1 EV doubles the light (on linear values of sRGB-encoded data).
    let up = PreEdit { ev: 1.0, ..Default::default() }.apply(&grey, false);
    let lin = |v: f32| sk::srgb_to_linear(v);
    assert!((lin(up.at(20, 30)[0]) / lin(0.4) - 2.0).abs() < 0.01);
    // Warmer: red up, blue down, a grey's brightness about kept.
    let warm = PreEdit { temperature: 0.5, ..Default::default() }.apply(&grey, true);
    let p = warm.at(5, 5);
    assert!(p[0] > p[1] && p[1] > p[2], "{p:?}");
    assert!(((0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]) / 0.4 - 1.0).abs() < 0.1, "{p:?}");
    // The noise reduction of projects saved before (removed in v0.5) is ignored; the rest is read.
    let old: PreEdit = toml::from_str("ev = 0.5\ntint = 0.1\nnoise = 0.6\ncolor_noise = 0.3\nname = \"Row 1\"").unwrap();
    assert_eq!(old, PreEdit { ev: 0.5, tint: 0.1, ..Default::default() });
    // Groups: a photo's own group, else "all".
    let mut pe = PreEdits { all: PreEdit { ev: 0.5, ..Default::default() }, groups: vec![], hot: false };
    pe.groups.push(st::pre::PreGroup { name: "Row 1".into(), edit: PreEdit { ev: 1.0, ..Default::default() }, paths: vec![] });
    pe.assign(&["a.nef".into(), "b.nef".into()], Some(0));
    assert_eq!(pe.of("a.nef").ev, 1.0);
    assert_eq!(pe.of("c.nef").ev, 0.5);
    pe.assign(&["a.nef".into()], None);
    assert_eq!(pe.of("a.nef").ev, 0.5);
    // Rows from the elevations: 3 rows, top first; unplaced photos in none.
    let rows = rows_by_elevation(&[0.0, 30.0, 2.0, 61.0, f64::NAN, 29.0, 1.0], 8.0);
    assert_eq!(rows, vec![vec![3], vec![1, 5], vec![2, 6, 0]]);
}

/// Noise that neighbouring pixels share (a demosaiced photo, or one read at
/// half size) is taken out at every scale, not only the finest: before, the
/// fine grain went and blotches of 2–8 px stayed.
#[test]
fn noise_reduction_of_correlated_noise() {
    let mut rng = ChaCha8Rng::seed_from_u64(11);
    let white = Gray::from_vec(300, 400, (0..300 * 400).map(|_| randn(&mut rng) as f32).collect());
    let corr = blur(&white, 1.2);
    let k = 0.02 / (corr.px.iter().map(|v| (v * v) as f64).sum::<f64>() / corr.px.len() as f64).sqrt() as f32;
    let img = Img::from_fn(300, 400, |y, x| { let v = 0.25 + k * corr.at(y, x); [v, v, v] });
    // The blotches: what a blur over 3 px leaves of the noise.
    let blotch = |im: &Img| { let g = blur(&im.luminance(), 3.0); let m = g.px.iter().map(|&v| v as f64).sum::<f64>() / g.px.len() as f64; (g.px.iter().map(|&v| (v as f64 - m).powi(2)).sum::<f64>() / g.px.len() as f64).sqrt() };
    let out = panostitch::denoise::reduce_noise(&img, 0.5);
    eprintln!("blotches {:.5} -> {:.5}", blotch(&img), blotch(&out));
    assert!(blotch(&out) < 0.6 * blotch(&img));
}

/// A satellite trail in a starry sky is found and painted over; a dark
/// tree trunk against the sky and the horizon are not trails; and where
/// another photo shows the same place, the panorama takes that one.
#[test]
fn satellite_trails_found_and_removed() {
    use panostitch::stitcher::trails;
    let (h, w) = (1000usize, 1500usize);
    let mut rng = ChaCha8Rng::seed_from_u64(5);
    let white = Gray::from_vec(h, w, (0..h * w).map(|_| randn(&mut rng) as f32).collect());
    let corr = blur(&white, 0.8);
    let k = 0.01 / (corr.px.iter().map(|v| (v * v) as f64).sum::<f64>() / corr.px.len() as f64).sqrt() as f32;
    let horizon = 750.0;
    let stars: Vec<(f64, f64, f32)> = (0..1200).map(|_| (rng.gen_range(0.0..w as f64), rng.gen_range(0.0..horizon), rng.gen_range(0.03..0.4))).collect();
    // The trail: (200, 150) → (1300, 500), 3 × the noise (fainter ones are missed), about 3 px wide.
    let (a, b) = ([200.0, 150.0], [1300.0, 500.0]);
    let len = ((b[0] - a[0]) as f64).hypot(b[1] - a[1]);
    let (u, n) = ([(b[0] - a[0]) / len, (b[1] - a[1]) / len], [-(b[1] - a[1]) / len, (b[0] - a[0]) / len]);
    let trail_at = |y: f64, x: f64| -> f32 {
        let (dx, dy) = (x - a[0], y - a[1]);
        let (t, d) = (dx * u[0] + dy * u[1], dx * n[0] + dy * n[1]);
        if (0.0..=len).contains(&t) { 0.03 * (-(d * d) / 2.0).exp() as f32 } else { 0.0 }
    };
    let mut img = Img::from_fn(h, w, |y, x| {
        let (yf, xf) = (y as f64 + 0.5, x as f64 + 0.5);
        let mut v = if yf < horizon { 0.1 + k * corr.at(y, x) + trail_at(yf, xf) } else { 0.02 + 0.3 * k * corr.at(y, x) };
        // A dark trunk rising 150 px into the sky.
        if yf < horizon && yf > horizon - 150.0 && (xf - 700.0).abs() < 2.0 {
            v = 0.02;
        }
        [v, v, v]
    });
    for &(sx, sy, amp) in &stars {
        for y in (sy as i64 - 4).max(0)..(sy as i64 + 5).min(h as i64) {
            for x in (sx as i64 - 4).max(0)..(sx as i64 + 5).min(w as i64) {
                let d2 = (x as f64 + 0.5 - sx).powi(2) + (y as f64 + 0.5 - sy).powi(2);
                let c = img.at(y as usize, x as usize);
                let v = c[0] + amp * (-d2 / 2.9).exp() as f32;
                img.set(y as usize, x as usize, [v, v, v]);
            }
        }
    }
    let found = trails::find(&img);
    eprintln!("{found:?}");
    assert_eq!(found.len(), 1, "one trail: {found:?}");
    let t = found[0];
    // On the line, covering most of it (the faintest ends fade into the
    // noise), and not much past it.
    let on_line = |p: [f64; 2]| ((p[0] - a[0]) * n[0] + (p[1] - a[1]) * n[1]).abs() < 2.0;
    assert!(on_line(t.a) && on_line(t.b), "{t:?}");
    let pos = |p: [f64; 2]| (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1];
    let (t0, t1) = (pos(t.a).min(pos(t.b)), pos(t.a).max(pos(t.b)));
    eprintln!("found {t0:.0} … {t1:.0} of 0 … {len:.0}");
    assert!(t1.min(len) - t0.max(0.0) > 0.85 * len && t0 > -80.0 && t1 < len + 80.0, "{t:?}");
    assert!(t.width >= 4.0 && t.width <= 16.0, "width {}", t.width);
    // Painted over: along the trail, the sky is as beside it.
    let mut fixed = img.clone();
    let patch = trails::inpaint(&mut fixed, &t, 1.0);
    let along = |im: &Img, off: f64| -> f64 {
        let v: Vec<f32> = (50..(len as i64 - 50)).map(|s| { let (x, y) = (a[0] + s as f64 * u[0] + off * n[0], a[1] + s as f64 * u[1] + off * n[1]); im.at(y as usize, x as usize)[0] }).collect();
        median_of(v) as f64
    };
    let (before, after, beside) = (along(&img, 0.0), along(&fixed, 0.0), along(&img, 15.0));
    eprintln!("trail {before:.4}, painted over {after:.4}, beside {beside:.4}");
    assert!(before - beside > 0.008);
    assert!((after - beside).abs() < 0.002);
    // The noise stays (not a smooth band).
    let sd = |im: &Img| { let v: Vec<f64> = (100..400).map(|s| { let (x, y) = (a[0] + s as f64 * u[0], a[1] + s as f64 * u[1]); im.at(y as usize, x as usize)[0] as f64 }).collect(); let m = v.iter().sum::<f64>() / v.len() as f64; (v.iter().map(|q| (q - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt() };
    assert!(sd(&fixed) > 0.4 * sd(&img), "noise kept: {} vs {}", sd(&fixed), sd(&img));
    // And put back exactly.
    trails::restore(&mut fixed, &patch);
    assert!(fixed.px == img.px);
    // The avoid raster covers the trail, not the rest.
    let av = trails::avoid_raster(&found, h, w).unwrap();
    let at = |y: f64, x: f64| av.at((y / h as f64 * av.h as f64) as usize, (x / w as f64 * av.w as f64) as usize);
    let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    assert!(at(mid[1], mid[0]) > 0.9);
    assert!(at(mid[1] + 100.0, mid[0]) < 0.05);
}

/// Hot pixels of a panorama: the same sensor pixels stick out of every frame,
/// the stars move between them. Those are taken out, stars kept; also from a
/// frame read at twice the size (saving at full size).
#[test]
fn hot_pixels_of_a_panorama() {
    use panostitch::stitcher::pre;
    use std::sync::Arc;
    let (h, w) = (200usize, 300usize);
    let mut rng = ChaCha8Rng::seed_from_u64(9);
    let hot: Vec<(usize, usize)> = (0..25).map(|_| (rng.gen_range(5..h - 5), rng.gen_range(5..w - 5))).collect();
    let frames: Vec<(Img, Vec<(usize, usize)>)> = (0..6)
        .map(|_| {
            let stars: Vec<(usize, usize)> = (0..40).map(|_| (rng.gen_range(5..h - 5), rng.gen_range(5..w - 5))).collect();
            let noise: Vec<f32> = (0..h * w).map(|_| 0.004 * randn(&mut rng) as f32).collect();
            let img = Img::from_fn(h, w, |y, x| {
                let mut v = 0.05 + noise[y * w + x];
                for &(sy, sx) in &stars {
                    let d2 = (y as f64 - sy as f64).powi(2) + (x as f64 - sx as f64).powi(2);
                    v += 0.3 * (-d2 / 2.0).exp() as f32;
                }
                if hot.contains(&(y, x)) {
                    v += 0.6;
                }
                [v, v, v]
            });
            (img, stars)
        })
        .collect();
    let key = (h, w, 1u16);
    let cands: Vec<(pre::SensorKey, Arc<Vec<pre::HotCand>>)> = frames.iter().map(|(f, _)| (key, Arc::new(panostitch::timelapse::temporal::hot_candidates(f)))).collect();
    let maps = pre::hot_maps(&cands);
    let map = maps.get(&key).unwrap();
    let found = hot.iter().filter(|&&(y, x)| map.contains(&((y * w + x) as u32))).count();
    eprintln!("hot pixels: {} of {} found, {} in the map", found, hot.len(), map.len());
    assert!(found >= hot.len() - 2);
    assert!(map.len() <= hot.len() + 3, "stars are not hot pixels");
    let e = st::pre::PreEdit { hot: true, ..Default::default() };
    let (f0, stars) = &frames[0];
    let out = pre::develop(f0.clone(), &e, map, w, 1.0, true);
    for &(y, x) in &hot {
        assert!(out.at(y, x)[0] < 0.1 || stars.iter().any(|&(sy, sx)| sy.abs_diff(y) < 3 && sx.abs_diff(x) < 3), "hot pixel left at {y},{x}: {}", out.at(y, x)[0]);
    }
    let kept = stars.iter().filter(|&&(sy, sx)| out.at(sy, sx)[0] > 0.25).count();
    assert!(kept >= stars.len() - 2, "stars kept: {kept} of {}", stars.len());
    // Twice the size: each hot pixel is a 2 × 2 block.
    let big = Img::from_fn(2 * h, 2 * w, |y, x| f0.at(y / 2, x / 2));
    let out2 = pre::develop(big, &e, map, w, 2.0, true);
    let left = hot.iter().filter(|&&(y, x)| !stars.iter().any(|&(sy, sx)| sy.abs_diff(y) < 3 && sx.abs_diff(x) < 3)).filter(|&&(y, x)| (0..2).any(|dy| (0..2).any(|dx| out2.at(2 * y + dy, 2 * x + dx)[0] > 0.1))).count();
    assert_eq!(left, 0, "hot pixels left at twice the size");
}

#[test]
fn jpeg_and_png_never_get_linear_data() {
    // The Linear choice applies to FITS, XISF and TIFF only; JPEG and PNG are saved as shown.
    let mut cfg = sk::StackConfig::default();
    cfg.save_linear = Some(true);
    assert!(cfg.saves_linear("a.fits") && cfg.saves_linear("a.tif") && cfg.saves_linear("a.xisf"));
    assert!(!cfg.saves_linear("a.jpg") && !cfg.saves_linear("a.PNG") && !cfg.saves_linear("a.jpeg"));
    // By default: linear for FITS / XISF, stretched for TIFF.
    cfg.save_linear = None;
    assert!(cfg.saves_linear("a.fit") && !cfg.saves_linear("a.tiff"));
}

#[test]
fn pre_edit_changed_in_memory_as_read_again() {
    use st::pre::{reedit, PreEdit};
    let mut rng = ChaCha8Rng::seed_from_u64(9);
    let orig = Img::from_vec(60, 80, (0..60 * 80).map(|_| [rng.gen_range(0.0f32..0.8), rng.gen_range(0.0f32..0.8), rng.gen_range(0.0f32..0.8)]).collect());
    let old = PreEdit { ev: 0.3, temperature: 0.2, ..Default::default() };
    let new = PreEdit { ev: -0.4, tint: 0.1, ..Default::default() };
    for linear in [false, true] {
        let shown = old.apply(&orig, linear);
        let again = new.apply(&orig, linear);
        let fast = reedit(&shown, &old, &new, linear).expect("nothing clipped");
        let worst = fast.px.iter().zip(&again.px).flat_map(|(a, b)| (0..3).map(move |k| (a[k] - b[k]).abs())).fold(0.0f32, f32::max);
        assert!(worst < 1e-4, "linear {linear}: off by {worst}");
    }
    // Brightened until white clipped, then darkened: the clipped light is gone, so read again.
    let bright = PreEdit { ev: 2.0, ..Default::default() };
    assert!(reedit(&bright.apply(&orig, false), &bright, &PreEdit::default(), false).is_none());
    // Hot pixels switched: read again.
    assert!(reedit(&orig, &PreEdit::default(), &PreEdit { hot: true, ..Default::default() }, false).is_none());
}

#[test]
fn hot_pixels_taken_out_without_darks() {
    // Stars turning ~2.4 px per frame over a sensor with fixed, debayered-looking hot pixels:
    // aligned, each hot pixel becomes a short streak unless it is taken out first.
    let sc = scene(300, 3);
    let spots: Vec<(usize, usize)> = (0..40).map(|i| (12 + (i * 37) % 120, 20 + (i * 53) % 380)).collect();
    let imgs: Vec<Img> = (0..8)
        .map(|k| {
            let mut img = frame(&sc, k, 0.004, 0.0, 300 + k as u64, 1.0, 1.1);
            for &(y, x) in &spots {
                for dy in 0..3 {
                    for dx in 0..3 {
                        // A bright centre with a coloured fringe, like a hot pixel after demosaicing.
                        let p = &mut img[(y + dy - 1, x + dx - 1)];
                        if dy == 1 && dx == 1 {
                            p.iter_mut().for_each(|v| *v += 0.5);
                        } else {
                            p[(dy + dx) % 3] += 0.2;
                        }
                    }
                }
            }
            img
        })
        .collect();
    let stacked = |on: bool| {
        let (mut cfg, lookup, _dir) = memstack(imgs.clone());
        cfg.hot_pixels = on;
        let r = run(&cfg, &lookup);
        (r.linear, r.log)
    };
    let (off, _) = stacked(false);
    let (on, log) = stacked(true);
    assert!(log.iter().any(|l| l.contains("hot pixels taken out")), "{log:?}");
    // The streaks' light near the spots (the sky's top part, no ground): the excess over the median.
    let excess = |img: &Img| -> f64 {
        let mut e = 0.0;
        for &(y, x) in &spots {
            for yy in y.saturating_sub(12)..(y + 12).min(140) {
                for xx in x.saturating_sub(12)..(x + 12).min(W) {
                    e += img[(yy, xx)].iter().map(|&v| v as f64).sum::<f64>();
                }
            }
        }
        e
    };
    let (eoff, eon) = (excess(&off), excess(&on));
    let injected = spots.len() as f64 * (1.5 + 8.0 * 0.2);
    eprintln!("hot pixels: off {eoff:.2}, on {eon:.2}, injected per frame {injected:.2}");
    assert!(eoff - eon > 0.5 * injected, "the streaks stayed: off {eoff:.2}, on {eon:.2}");
}

/// A short, bright trail (a satellite's flare, a meteor: 40 px, 15 × the
/// noise) is found too. Summed along a whole line across the sky it drowns in
/// the noise of the rest of the line, so it needs a search of its own.
#[test]
fn short_bright_trail_found() {
    use panostitch::stitcher::trails;
    let (h, w) = (1000usize, 1500usize);
    let mut rng = ChaCha8Rng::seed_from_u64(9);
    let white = Gray::from_vec(h, w, (0..h * w).map(|_| randn(&mut rng) as f32).collect());
    let corr = blur(&white, 0.8);
    let k = 0.01 / (corr.px.iter().map(|v| (v * v) as f64).sum::<f64>() / corr.px.len() as f64).sqrt() as f32;
    let horizon = 750.0;
    // As in DSC_1458 of the Konice set: 40 px at a slant, about 2 px wide.
    let (a, b) = ([600.0, 500.0], [627.0, 529.5]);
    let len = ((b[0] - a[0]) as f64).hypot(b[1] - a[1]);
    let (u, n) = ([(b[0] - a[0]) / len, (b[1] - a[1]) / len], [-(b[1] - a[1]) / len, (b[0] - a[0]) / len]);
    let trail_at = |y: f64, x: f64| -> f32 {
        let (dx, dy) = (x - a[0], y - a[1]);
        let (t, d) = (dx * u[0] + dy * u[1], dx * n[0] + dy * n[1]);
        if (0.0..=len).contains(&t) { 0.15 * (-(d * d) / 1.5).exp() as f32 } else { 0.0 }
    };
    let mut img = Img::from_fn(h, w, |y, x| {
        let (yf, xf) = (y as f64 + 0.5, x as f64 + 0.5);
        let v = if yf < horizon { 0.1 + k * corr.at(y, x) + trail_at(yf, xf) } else { 0.02 + 0.3 * k * corr.at(y, x) };
        [v, v, v]
    });
    let stars: Vec<(f64, f64, f32)> = (0..1500).map(|_| (rng.gen_range(0.0..w as f64), rng.gen_range(0.0..horizon), rng.gen_range(0.03..0.6))).collect();
    for &(sx, sy, amp) in &stars {
        for y in (sy as i64 - 4).max(0)..(sy as i64 + 5).min(h as i64) {
            for x in (sx as i64 - 4).max(0)..(sx as i64 + 5).min(w as i64) {
                let d2 = (x as f64 + 0.5 - sx).powi(2) + (y as f64 + 0.5 - sy).powi(2);
                let c = img.at(y as usize, x as usize);
                let v = c[0] + amp * (-d2 / 2.9).exp() as f32;
                img.set(y as usize, x as usize, [v, v, v]);
            }
        }
    }
    let found = trails::find(&img);
    eprintln!("{found:?}");
    assert_eq!(found.len(), 1, "one trail, no stars: {found:?}");
    let t = found[0];
    let on_line = |p: [f64; 2]| ((p[0] - a[0]) * n[0] + (p[1] - a[1]) * n[1]).abs() < 2.5;
    assert!(on_line(t.a) && on_line(t.b), "{t:?}");
    let pos = |p: [f64; 2]| (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1];
    let (t0, t1) = (pos(t.a).min(pos(t.b)), pos(t.a).max(pos(t.b)));
    assert!(t0 < 5.0 && t1 > len - 5.0 && t0 > -40.0 && t1 < len + 40.0, "covers the trail: {t0:.0} … {t1:.0} of 0 … {len:.0}");
}
