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
        let o = st::outline(&g[0], h, w, proj, 600.0, cp.c, (0.0, 600.0), 24);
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
    let o: Vec<_> = g.iter().map(|gi| st::outline(gi, h, w, st::Projection::Cylindrical, 900.0, c, (0.0, 900.0), 24)).collect();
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
        let (bw, bh) = st::compose_bands(&hrefs, &g, box_, &cp, &[1.0; 3], &[1.0; 3], &sizes, 128, &mut |y0, band| {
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
    let opts = st::BundleOpts { group: vec![0, 0, 1, 1], focal: vec![1.0, 1.0, 0.9, 0.9], time: ts.to_vec(), sky: skyflags };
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
    let box_ = st::bounds(&[st::outline(&st::M3::identity(), h, w, cp.projection, cp.f, c, cp.lens, 24)]);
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

#[test]
fn capture_times_and_zoom_groups() {
    let t = |s: &str| io::raw::exif_seconds(s).unwrap();
    assert_eq!(t("2026:11:14 22:08:30") - t("2026:11:14 21:08:30"), 3600.0);
    assert_eq!(t("2026:03:01 00:00:10") - t("2026:02:28 23:59:50"), 20.0);
    assert_eq!(t("2025:01:01 00:00:00") - t("2024:12:31 23:00:00"), 3600.0);
    assert!(io::raw::exif_seconds("garbage").is_none());
    let shot = |f: Option<f64>| io::ShotInfo { focal_mm: f, time: None };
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
    assert!(cfg.saves_linear("a.jpg"));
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
        let o = st::outline(&g, h, w, proj, f, c, cp.lens, 24);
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
        let box_ = st::bounds(&[st::outline(&st::M3::identity(), h, w, cp.projection, cp.f, c, cp.lens, 24)]);
        let (out, _) = st::compose(&[&img], &[st::M3::identity()], box_, &cp, &[1.0], &[1.0], &[(h, w)], false);
        let inner = out.crop(4, out.h - 4, 4, out.w - 4);
        let r = sd(&inner) / s0;
        eprintln!("scale {scale}: noise {r:.3} of the photo's (ideal {scale})");
        assert!(r < 1.25 * scale, "scale {scale}: noise {r:.3} of the photo's, should be about {scale}");
        assert!((inner.px.iter().map(|p| p[0] as f64).sum::<f64>() / inner.px.len() as f64 - 0.5).abs() < 0.01, "brightness kept");
    }
}
