//! Time-lapse engine (src/timelapse.rs): frame shape, camera move, deflicker,
//! and writing GIF, numbered images and (with ffmpeg) MP4.

use panostitch::image::{Image, Img};
use panostitch::io;
use panostitch::timelapse::{self as tl, Aspect, Deflicker, Format, Pan, Resolution, Settings};

/// `n` frames of 160 × 120: a grey scene whose brightness flickers, a "star"
/// that moves four pixels to the right per frame, and a still vertical line at x = 80.
fn frames(dir: &std::path::Path, n: usize) -> Vec<String> {
    (0..n).map(|i| {
        let flicker = if i % 2 == 0 { 1.0 } else { 1.3 };
        let img: Img = Image::from_fn(120, 160, |y, x| {
            if (y == 30 && x == 20 + i * 4) || x == 80 { [1.0; 3] } else { [0.25 * flicker; 3] }
        });
        let p = dir.join(format!("f{i:03}.png")).to_string_lossy().to_string();
        io::save_image(&p, &img, 95).unwrap();
        p
    }).collect()
}

fn no_progress(_: &str, _: f64, _: f64) -> Result<(), String> {
    Ok(())
}

#[test]
fn frame_shape_and_size() {
    let s = Settings { resolution: Resolution::Hd, ..Settings::default() };
    // A 3:2 frame cut to 16:9 and scaled to 720p.
    assert_eq!(tl::video_size(6000, 4000, &s), (1280, 720));
    // Rounding the cut does not cost a line: exactly 1920 × 1080.
    assert_eq!(tl::video_size(3016, 2008, &Settings { resolution: Resolution::FullHd, ..s.clone() }), (1920, 1080));
    // Never scaled up; always even.
    assert_eq!(tl::video_size(801, 451, &Settings { resolution: Resolution::FullHd, ..s.clone() }), (800, 450));
    // Every shape at 1080p, from a 6000 × 4000 frame.
    for (a, want) in [(Aspect::Frame, (1620, 1080)), (Aspect::Wide, (1920, 1080)), (Aspect::Photo, (1620, 1080)), (Aspect::Classic, (1440, 1080)), (Aspect::Square, (1080, 1080)), (Aspect::Vertical, (1080, 1920))] {
        assert_eq!(tl::video_size(6000, 4000, &Settings { aspect: a, resolution: Resolution::FullHd, ..s.clone() }), want, "{a:?}");
    }
    // A portrait 4:3 from portrait frames.
    assert_eq!(tl::video_size(4000, 6000, &Settings { aspect: Aspect::Classic, resolution: Resolution::FullHd, ..s.clone() }), (1080, 1440));
    // Portrait frames make a portrait video.
    let (w, h) = tl::video_size(4000, 6000, &s);
    assert!(h > w && h == 1280, "{w}×{h}");
    // The zoom cuts more away at the end.
    let s = Settings { zoom: 20.0, ..s };
    let (a, b) = (tl::frame_crop(6000, 4000, &s, 0.0), tl::frame_crop(6000, 4000, &s, 1.0));
    assert!(b.crop[0] > a.crop[0] && b.crop[1] > a.crop[1]);
    // Slider move: a view 10 % smaller travels from the left edge to the right edge.
    let s = Settings { zoom: 0.0, aspect: Aspect::Frame, pan: 10.0, pan_dir: Pan::LeftToRight, ..s };
    let (a, b) = (tl::frame_crop(6000, 4000, &s, 0.0).crop, tl::frame_crop(6000, 4000, &s, 1.0).crop);
    assert!(a[0].abs() < 1e-9 && b[2].abs() < 1e-9, "{a:?} {b:?}");
    assert!((1.0 - a[0] - a[2] - 1.0 / 1.1).abs() < 1e-9, "view width {a:?}");
    assert!((a[1] - b[1]).abs() < 1e-9, "moved up or down");
    // Gentle start: a quarter of the way in, less than a quarter of the move is done.
    let q = tl::frame_crop(6000, 4000, &s, 0.25).crop[0] / b[0];
    assert!(q < 0.2, "{q}");
    let lin = tl::frame_crop(6000, 4000, &Settings { ease: false, ..s.clone() }, 0.25).crop[0] / b[0];
    assert!((lin - 0.25).abs() < 1e-9);
    let up = Settings { pan_dir: Pan::Up, ..s };
    assert!(tl::frame_crop(6000, 4000, &up, 1.0).crop[1] < tl::frame_crop(6000, 4000, &up, 0.0).crop[1]);
}

#[test]
fn deflicker_evens_out_brightness() {
    let levels: Vec<f64> = (0..20).map(|i| if i % 2 == 0 { 0.0 } else { 0.3 }).collect();
    let g = tl::deflicker_gains(&levels, 5, Deflicker::Light);
    let after: Vec<f64> = levels.iter().zip(&g).map(|(l, g)| l + (*g as f64).ln()).collect();
    let spread = |v: &[f64]| v[2..18].iter().cloned().fold(f64::MIN, f64::max) - v[2..18].iter().cloned().fold(f64::MAX, f64::min);
    assert!(spread(&after) < 0.1 * spread(&levels), "still flickers: {after:?}");
    // A slow change (dusk) stays.
    let ramp: Vec<f64> = (0..20).map(|i| i as f64 * 0.1).collect();
    assert!(tl::deflicker_gains(&ramp, 7, Deflicker::Strong).iter().all(|g| (g - 1.0).abs() < 1e-4));
    assert!(tl::deflicker_gains(&levels, 5, Deflicker::Off).iter().all(|g| *g == 1.0));
}

#[test]
fn gif_and_numbered_images() {
    let dir = tempfile::tempdir().unwrap();
    let fr = frames(dir.path(), 6);
    // Numbered PNGs with a slider move, the last frame held and the way back.
    let out = dir.path().join("move.png").to_string_lossy().to_string();
    let s = Settings { frames: fr.clone(), deflicker: Deflicker::Off, format: Format::Sequence, resolution: Resolution::Frames, aspect: Aspect::Frame, fps: 2, hold_last: 1.0, bounce: true, pan: 20.0, ease: false, out, ..Settings::default() };
    let d = tl::make(&s, &no_progress).unwrap();
    assert_eq!((d.w, d.h, d.frames), (132, 100, 6));
    assert_eq!(d.video_frames, 6 + 2 + 4);
    assert_eq!(d.files, d.video_frames);
    // The way back: frames 5, 4, 3, 2 again, exactly (16-bit images stay 16-bit).
    let bytes = |k: usize| std::fs::read(dir.path().join(format!("move_{k:04}.png"))).unwrap();
    for (back, fwd) in [(9, 5), (10, 4), (11, 3), (12, 2)] {
        assert!(bytes(back) == bytes(fwd), "frame {back} is not frame {fwd}");
    }
    // The still line drifts left as the view moves right: at x ≈ 80 at the start, ≈ 80 − 26.7 at the end.
    let line_x = |k: usize| {
        let img = io::load_any(&dir.path().join(format!("move_{k:04}.png")).to_string_lossy(), &Default::default()).unwrap();
        let row = 80;
        (0..img.w).max_by(|&a, &b| img.at(row, a)[0].total_cmp(&img.at(row, b)[0])).unwrap() as f64
    };
    let (x1, x6) = (line_x(1), line_x(6));
    assert!((x1 - 80.0 * 132.0 / 133.3).abs() <= 1.5 && (x6 - (80.0 - 26.7) * 132.0 / 133.3).abs() <= 1.5, "line at {x1} → {x6}");
    // Deflicker: the frames come out about equally bright.
    let mean = |img: &Img| img.px.iter().map(|c| c[1] as f64).sum::<f64>() / img.len() as f64;
    let s2 = Settings { deflicker: Deflicker::Light, deflicker_window: 3, hold_last: 0.0, bounce: false, pan: 0.0, out: dir.path().join("even.png").to_string_lossy().to_string(), ..s.clone() };
    tl::make(&s2, &no_progress).unwrap();
    let m: Vec<f64> = (2..=5).map(|i| mean(&io::load_any(&dir.path().join(format!("even_{i:04}.png")).to_string_lossy(), &Default::default()).unwrap())).collect();
    assert!((m[0] - m[1]).abs() < 0.03 && (m[1] - m[2]).abs() < 0.03, "flicker left: {m:?}");
    // GIF.
    let gif = dir.path().join("t.gif").to_string_lossy().to_string();
    let d = tl::make(&Settings { format: Format::Gif, out: gif.clone(), ..s2.clone() }, &no_progress).unwrap();
    assert_eq!(d.video_frames, 6);
    assert!(std::fs::metadata(&gif).unwrap().len() > 1000);
    // Cancelling removes what was written.
    let gif2 = dir.path().join("c.gif").to_string_lossy().to_string();
    let r = tl::make(&Settings { format: Format::Gif, out: gif2.clone(), ..s2 }, &|m: &str, _, _| if m.starts_with("Frame 2") { Err("Cancelled".into()) } else { Ok(()) });
    assert_eq!(r.unwrap_err(), "Cancelled");
    assert!(!std::path::Path::new(&gif2).exists());
}

#[test]
fn mp4_with_ffmpeg() {
    if tl::find_ffmpeg().is_none() {
        eprintln!("ffmpeg not found: MP4 not tested");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let fr = frames(dir.path(), 8);
    let out = dir.path().join("t.mp4").to_string_lossy().to_string();
    let d = tl::make(&Settings { frames: fr, format: Format::Mp4, resolution: Resolution::Hd, out: out.clone(), ..Settings::default() }, &no_progress).unwrap();
    assert_eq!((d.w, d.h), (160, 90));
    assert!(std::fs::metadata(&out).unwrap().len() > 500);
}

#[test]
fn deflicker_by_colour_and_region() {
    // 12 frames: the left half's colour jumps (warm, then cool) frame by frame; the right half stays.
    let frame = |i: usize| -> Img {
        Image::from_fn(60, 90, |_, x| {
            if x < 45 {
                if i.is_multiple_of(2) { [0.30, 0.20, 0.15] } else { [0.18, 0.20, 0.32] }
            } else {
                [0.2, 0.2, 0.2]
            }
        })
    };
    let (gx, gy) = tl::grid(90, 60, true);
    assert_eq!((gx, gy), (6, 4));
    let lv: Vec<_> = (0..12).map(|i| tl::levels(&frame(i), true, gx, gy, true)).collect();
    let gains = tl::deflicker(&lv, gx, gy, 5, Deflicker::Light);
    let out: Vec<Img> = (0..12).map(|i| tl::apply_gains(frame(i), &gains[i], [0.0; 4], true)).collect();
    // In the middle of the sequence the left half keeps one colour; the right half is untouched.
    let (a, b) = (out[5].at(30, 10), out[6].at(30, 10));
    for k in 0..3 {
        assert!((a[k] - b[k]).abs() < 0.02, "colour still jumps: {a:?} vs {b:?}");
    }
    assert!((out[6].at(30, 85)[0] - 0.2).abs() < 0.01, "right half changed: {:?}", out[6].at(30, 85));
    // Brightness only: the colour jump stays (the two colours have about the same brightness).
    let lv: Vec<_> = (0..12).map(|i| tl::levels(&frame(i), true, 1, 1, false)).collect();
    let g = tl::deflicker(&lv, 1, 1, 5, Deflicker::Light);
    let (a, b) = (tl::apply_gains(frame(5), &g[5], [0.0; 4], true).at(30, 10), tl::apply_gains(frame(6), &g[6], [0.0; 4], true).at(30, 10));
    assert!((a[2] - b[2]).abs() > 0.1, "{a:?} vs {b:?}");
}

#[test]
fn project_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let night = dir.path().join("night");
    std::fs::create_dir(&night).unwrap();
    let fr = frames(&night, 3);
    let mut mask = panostitch::finish::Mask::new(40, 60);
    for c in 0..60 {
        for r in 0..(5 + c / 6) {
            mask.set(r, c, if r % 3 == 0 { 0.4 } else { 1.0 });
        }
    }
    let mut s = Settings { frames: fr.clone(), pan: 6.0, pan_dir: Pan::Up, zoom: 3.0, format: Format::Gif, fps: 30, deflicker: Deflicker::Strong, out: night.join("v.gif").to_string_lossy().to_string(), ..Settings::default() };
    s.look.exposure = 0.3;
    s.local.mask = mask.clone();
    s.local.sky.saturation = 1.4;
    s.temporal = tl::temporal::Temporal { hot_pixels: true, trails: true, sky_frames: 5, ground_frames: 7 };
    // Mask 4: painted on the right, with a look of its own; masks 3 and 5 unused.
    s.local.extra[1].mask = panostitch::finish::Mask::from_fn(40, 60, |_, c| if c > 40 { 0.7 } else { 0.0 });
    s.local.extra[1].look.dehaze = 0.4;
    let x = tl::ProjectExtras { use_finish: true, fisheye: Some((0.5, 0.33, 0.3)), sky_radius: 90.0, circle_edge: 12.0 };
    let p = tl::save_project(&night.join("a").to_string_lossy(), &s, &x).unwrap();
    assert!(p.ends_with("a.tlproj"));
    let o = tl::open_project(&p).unwrap();
    assert!(o.missing.is_empty());
    assert_eq!(o.extras, x);
    let r = &o.settings;
    assert_eq!((r.frames.clone(), r.pan, r.pan_dir, r.zoom, r.format, r.fps, r.deflicker), (fr.clone(), 6.0, Pan::Up, 3.0, Format::Gif, 30, Deflicker::Strong));
    assert_eq!((r.look.exposure, r.local.sky.saturation), (0.3, 1.4));
    assert_eq!(r.local.mask, mask);
    assert_eq!(r.local.extra[1], s.local.extra[1], "mask 4");
    assert!([0, 2].iter().all(|&k| !r.local.extra[k].mask.any() && r.local.extra[k].look == panostitch::finish::FinishParams::default()), "masks 3 and 5 came back used");
    assert_eq!(r.out, s.out);
    assert_eq!(r.temporal, s.temporal);

    // A project from before the greyscale mask: an on / off mask with a soft edge of its own.
    let text = std::fs::read_to_string(&p).unwrap();
    let mut t: toml::Table = text.parse().unwrap();
    assert!(t.contains_key("mask_grey") && !t.contains_key("mask") && !t.contains_key("soft_edge"), "{text}");
    t.remove("mask_grey");
    let bits = panostitch::image::Bits::from_fn(40, 60, |r, _| r < 20);
    let mut old = toml::Table::new();
    old.insert("size".into(), toml::Value::Array(vec![40.into(), 60.into()]));
    old.insert("runs".into(), toml::Value::Array(bits.to_runs().into_iter().map(toml::Value::from).collect()));
    t.insert("mask".into(), toml::Value::Table(old));
    t.insert("soft_edge".into(), 0.1.into());
    let old_p = night.join("old.tlproj");
    std::fs::write(&old_p, toml::to_string(&t).unwrap()).unwrap();
    let m = tl::open_project(&old_p.to_string_lossy()).unwrap().settings.local.mask;
    assert_eq!((m.h, m.w), (40, 60));
    assert!(m.at(2, 30) > 0.95 && m.at(37, 30) < 0.05, "old mask lost: {} {}", m.at(2, 30), m.at(37, 30));
    let edge = m.at(20, 30);
    assert!(edge > 0.2 && edge < 0.8, "the old soft edge became no grey: {edge}");
    std::fs::remove_file(&old_p).unwrap();

    // The folder moved: frames are found next to the project; a deleted one is reported.
    let moved = dir.path().join("moved");
    std::fs::rename(&night, &moved).unwrap();
    std::fs::remove_file(moved.join("f001.png")).unwrap();
    let o = tl::open_project(&moved.join("a.tlproj").to_string_lossy()).unwrap();
    assert_eq!(o.settings.frames.len(), 2);
    assert!(o.settings.frames[0].starts_with(&*moved.to_string_lossy()), "{:?}", o.settings.frames);
    assert_eq!(o.missing, vec!["f001.png".to_string()]);
    assert!(o.settings.out.starts_with(&*moved.to_string_lossy()), "{}", o.settings.out);

    // Not a timelapse project.
    let bad = dir.path().join("x.tlproj");
    std::fs::write(&bad, "format = \"PanoStitch stacking project\"\n").unwrap();
    assert!(tl::open_project(&bad.to_string_lossy()).unwrap_err().contains("not a timelapse project"));
}

// --------------------------------------------------------------------------
// Clean-up with the neighbouring frames
// --------------------------------------------------------------------------

/// Noise of mean 0 and spread about 1, the same for the same (frame, x, y).
fn noise_at(i: usize, x: usize, y: usize) -> f32 {
    let mut h = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (x as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (y as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    let mut s = 0.0;
    for _ in 0..4 {
        h ^= h >> 31;
        h = h.wrapping_mul(0xD6E8_FEB8_6659_FD93);
        h ^= h >> 32;
        s += (h & 0xFFFF) as f32 / 65535.0;
    }
    (s - 2.0) * 1.732
}

const W: usize = 320;
const H: usize = 200;
const HORIZON: usize = 120;

/// The stars of frame `i`: positions (0-based) turning about a pole above the
/// frame by 0.25° per frame, brightness flickering ±30 % from frame to frame.
fn stars_at(i: usize) -> Vec<(f64, f64, f32)> {
    let (px, py, a) = (160.0, -400.0, (0.25 * i as f64).to_radians());
    (0..90)
        .map(|k| {
            // random places (a regular pattern would match itself shifted)
            let u = |s: usize| (noise_at(5000 + s, k, 3) / 3.5 + 0.5).clamp(0.0, 1.0) as f64;
            let x0 = 12.0 + 296.0 * u(0);
            let y0 = 10.0 + 95.0 * u(1);
            let (x, y) = (px + (x0 - px) * a.cos() - (y0 - py) * a.sin(), py + (x0 - px) * a.sin() + (y0 - py) * a.cos());
            let amp = 0.25 + 0.5 * ((k * 31) % 10) as f32 / 10.0;
            let flicker = 1.0 + 0.3 * noise_at(i + 1000, k, 7).clamp(-1.0, 1.0);
            (x, y, amp * flicker)
        })
        .collect()
}

/// The ground without noise: a still texture.
fn ground(x: usize, y: usize) -> f32 {
    0.3 + 0.1 * ((x / 9 + y / 7) % 3) as f32
}

/// A night sequence: sky with stars above the horizon, a textured foreground
/// below; noise; two hot pixels; a satellite trail across frame 5.
fn night_frames(dir: &std::path::Path, n: usize) -> Vec<String> {
    (0..n)
        .map(|i| {
            let stars = stars_at(i);
            let img: Img = Image::from_fn(H, W, |y, x| {
                let mut v = if y < HORIZON {
                    let mut s = 0.08;
                    for &(sx, sy, a) in &stars {
                        let d2 = (x as f64 - sx).powi(2) + (y as f64 - sy).powi(2);
                        if d2 < 25.0 {
                            s += a * (-d2 / (2.0 * 1.2 * 1.2)).exp() as f32;
                        }
                    }
                    s
                } else {
                    ground(x, y)
                };
                v += 0.012 * noise_at(i, x, y);
                if (x, y) == (150, 60) || (x, y) == (40, 160) {
                    v = 0.9;
                }
                if i == 5 && y < HORIZON {
                    // the line from (20, 20) to (300, 90), 1.5 px wide
                    let d = ((x as f64 - 20.0) * 70.0 - (y as f64 - 20.0) * 280.0).abs() / (280.0f64.hypot(70.0));
                    if d < 1.5 && (20..=300).contains(&x) {
                        v += 0.5;
                    }
                }
                [v.clamp(0.0, 1.0); 3]
            });
            let p = dir.join(format!("n{i:03}.tif")).to_string_lossy().to_string();
            io::save_image(&p, &img, 95).unwrap();
            p
        })
        .collect()
}

/// The sequence made into numbered images with the clean-up `t`; the frames read back.
fn cleaned(frames: &[String], dir: &std::path::Path, name: &str, t: tl::temporal::Temporal) -> Vec<Img> {
    let mut mask = panostitch::finish::Mask::new(H / 4, W / 4);
    for y in 0..HORIZON / 4 {
        for x in 0..W / 4 {
            mask.set(y, x, 1.0);
        }
    }
    let s = Settings {
        frames: frames.to_vec(),
        format: Format::Sequence,
        resolution: Resolution::Frames,
        aspect: Aspect::Frame,
        deflicker: Deflicker::Off,
        temporal: t,
        local: panostitch::finish::Local { mask, ..Default::default() },
        out: dir.join(format!("{name}.tif")).to_string_lossy().to_string(),
        ..Settings::default()
    };
    let d = tl::make(&s, &no_progress).unwrap();
    assert_eq!((d.w, d.h, d.files), (W, H, frames.len()));
    (1..=frames.len()).map(|k| io::load_any(&dir.join(format!("{name}_{k:04}.tif")).to_string_lossy(), &Default::default()).unwrap()).collect()
}

#[test]
fn clean_up_with_neighbouring_frames() {
    use tl::temporal::Temporal;
    let dir = tempfile::tempdir().unwrap();
    let n = 11;
    let frames = night_frames(dir.path(), n);
    let off = cleaned(&frames, dir.path(), "off", Temporal::default());
    let on = cleaned(&frames, dir.path(), "on", Temporal { hot_pixels: true, trails: true, sky_frames: 5, ground_frames: 5 });

    // Hot pixels: gone, in the sky and in the foreground.
    for f in &on {
        assert!(f.at(60, 150)[0] < 0.3, "hot pixel in the sky: {:?}", f.at(60, 150));
        assert!((f.at(160, 40)[0] - ground(40, 160)).abs() < 0.08, "hot pixel in the foreground: {:?}", f.at(160, 40));
    }
    assert!(off[3].at(60, 150)[0] > 0.8, "kept without the clean-up");

    // The trail across frame 5: gone (where no star is).
    let on_trail = |f: &Img| (40..280).step_by(10).map(|x| {
        let y = (20.0 + (x as f64 - 20.0) * 0.25).round() as usize;
        f.at(y, x)[0]
    }).fold(0.0f32, f32::max);
    assert!(on_trail(&off[5]) > 0.5, "the trail is there: {}", on_trail(&off[5]));
    assert!(on_trail(&on[5]) < 0.4, "the trail is left: {}", on_trail(&on[5]));

    // Foreground noise: at least 1.7 times lower (5 frames: up to √5).
    let gnoise = |f: &Img| {
        let d: Vec<f32> = (HORIZON + 5..H - 3).flat_map(|y| (3..W - 3).map(move |x| (y, x))).map(|(y, x)| f.at(y, x)[0] - ground(x, y)).collect();
        (d.iter().map(|v| v * v).sum::<f32>() / d.len() as f32).sqrt()
    };
    let (g0, g1) = (gnoise(&off[5]), gnoise(&on[5]));
    assert!(g0 / g1 > 1.7, "foreground noise {g0:.4} → {g1:.4}");
    // The foreground texture stays sharp (still pixels averaged without moving).
    assert!((on[5].at(150, 18)[0] - ground(18, 150)).abs() < 0.03);

    // Star flicker: a star's light varies less from frame to frame; none is lost.
    let flux = |f: &Img, i: usize, k: usize| {
        let (sx, sy, _) = stars_at(i)[k];
        let (cx, cy) = (sx.round() as i64, sy.round() as i64);
        let mut s = 0.0;
        for y in cy - 3..=cy + 3 {
            for x in cx - 3..=cx + 3 {
                s += f.at(y as usize, x as usize)[0] - 0.08;
            }
        }
        s
    };
    let (mut cv0, mut cv1, mut m0, mut m1, mut count) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for k in 0..90 {
        let (sx, sy, _) = stars_at(0)[k];
        let (ex, ey, _) = stars_at(n - 1)[k];
        if sx.min(ex) < 8.0 || sx.max(ex) > (W - 8) as f64 || sy.min(ey) < 8.0 || sy.max(ey) > (HORIZON - 8) as f64 {
            continue;
        }
        let a: Vec<f32> = (2..n - 2).map(|i| flux(&off[i], i, k)).collect();
        let b: Vec<f32> = (2..n - 2).map(|i| flux(&on[i], i, k)).collect();
        let stat = |v: &[f32]| {
            let m = v.iter().sum::<f32>() / v.len() as f32;
            (m, (v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt() / m)
        };
        let ((ma, ca), (mb, cb)) = (stat(&a), stat(&b));
        cv0 += ca;
        cv1 += cb;
        m0 += ma;
        m1 += mb;
        count += 1.0;
    }
    assert!(count >= 20.0, "{count} stars measured");
    let (cv0, cv1) = (cv0 / count, cv1 / count);
    assert!(cv1 < 0.6 * cv0, "star flicker {cv0:.3} → {cv1:.3}");
    assert!((m1 / m0 - 1.0).abs() < 0.12, "star light {m0:.2} → {m1:.2}");

    // The sky's noise drops too.
    let snoise = |f: &Img| {
        let d: Vec<f32> = (100..115).flat_map(|y| (150..170).map(move |x| (y, x))).map(|(y, x)| f.at(y, x)[0]).collect();
        let m = d.iter().sum::<f32>() / d.len() as f32;
        (d.iter().map(|v| (v - m).powi(2)).sum::<f32>() / d.len() as f32).sqrt()
    };
    assert!(snoise(&off[5]) / snoise(&on[5]) > 1.5, "sky noise {} → {}", snoise(&off[5]), snoise(&on[5]));

    // Without the trail option, the trail (a meteor, perhaps) stays.
    let keep = cleaned(&frames, dir.path(), "keep", Temporal { sky_frames: 5, ..Temporal::default() });
    assert!(on_trail(&keep[5]) > 0.45, "the trail was removed: {}", on_trail(&keep[5]));
}

// --------------------------------------------------------------------------
// Frames left out, the clean-up on one frame, playback
// --------------------------------------------------------------------------

/// Frames left out are not in the video, even when they could not be read or
/// have another size; a project keeps which ones.
#[test]
fn frames_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let mut fr = frames(dir.path(), 6);
    let odd = dir.path().join("f002b.png").to_string_lossy().to_string();
    io::save_image(&odd, &Img::filled(50, 50, [0.5; 3]), 95).unwrap();
    fr.push(odd.clone());
    fr.sort();
    let s = Settings {
        skip: [fr[0].clone(), odd.clone(), fr[6].clone()].into_iter().collect(),
        frames: fr.clone(),
        format: Format::Sequence,
        resolution: Resolution::Frames,
        aspect: Aspect::Frame,
        deflicker: Deflicker::Off,
        out: dir.path().join("v.png").to_string_lossy().to_string(),
        ..Settings::default()
    };
    assert_eq!(s.used_frames().len(), 4);
    let d = tl::make(&s, &no_progress).unwrap();
    assert_eq!((d.frames, d.files), (4, 4));
    // The first picture is frame 1 (its "star" at x = 24), the last frame 4.
    let first = io::load_any(&dir.path().join("v_0001.png").to_string_lossy(), &Default::default()).unwrap();
    assert!(first.at(30, 24)[0] > 0.95 && first.at(30, 20)[0] < 0.5);
    let last = io::load_any(&dir.path().join("v_0004.png").to_string_lossy(), &Default::default()).unwrap();
    assert!(last.at(30, 36)[0] > 0.95);

    let p = tl::save_project(&dir.path().join("cut").to_string_lossy(), &s, &Default::default()).unwrap();
    let o = tl::open_project(&p).unwrap().settings;
    assert_eq!((o.frames, o.skip), (s.frames.clone(), s.skip.clone()));

    let none = Settings { skip: fr.iter().cloned().collect(), ..s };
    assert!(tl::make(&none, &no_progress).unwrap_err().contains("left out"));
}

/// The clean-up tried on one frame is what the video gets.
#[test]
fn clean_up_on_one_frame() {
    let dir = tempfile::tempdir().unwrap();
    let frames = night_frames(dir.path(), 11);
    let t = tl::temporal::Temporal { hot_pixels: true, trails: true, sky_frames: 3, ground_frames: 3 };
    let video = cleaned(&frames, dir.path(), "all", t);
    let mask = panostitch::finish::Mask::from_fn(H / 4, W / 4, |y, _| if y < HORIZON / 4 { 1.0 } else { 0.0 });
    let s = Settings { frames: frames.clone(), temporal: t, local: panostitch::finish::Local { mask, ..Default::default() }, ..Settings::default() };
    let (one, hot) = tl::clean_frame(&s, &frames[5]).unwrap();
    assert_eq!(hot, 2, "hot pixels");
    let worst = one.px.iter().zip(&video[5].px).map(|(a, b)| (a[0] - b[0]).abs()).fold(0.0f32, f32::max);
    assert!(worst < 0.002, "differs from the video by {worst}");
    assert!(tl::clean_frame(&s, "nowhere.tif").is_err());
}

/// Playback in the window shows what the video will: the same cut, camera
/// move, deflicker and look, on frames small enough to be kept whole.
#[test]
fn playback_is_the_video() {
    use tl::proxy::{levels_key, measure_all, Playback, Proxy};
    let dir = tempfile::tempdir().unwrap();
    let fr = frames(dir.path(), 8);
    let mut s = Settings { frames: fr.clone(), zoom: 10.0, pan: 5.0, aspect: Aspect::Wide, resolution: Resolution::Frames, format: Format::Sequence, out: dir.path().join("v.tif").to_string_lossy().to_string(), ..Settings::default() };
    s.look.exposure = 0.4;
    let d = tl::make(&s, &no_progress).unwrap();
    let copies: Vec<std::sync::Arc<Proxy>> = fr.iter().map(|f| std::sync::Arc::new(Proxy::load(f, s.decoder, 800).unwrap())).collect();
    let lv = measure_all(&copies, levels_key(&s));
    let p = Playback::new(&s, &copies[0], Some(&lv));
    assert!(p.deflickered());
    for i in [0, 3, 7] {
        let made = io::load_any(&dir.path().join(format!("v_{:04}.tif", i + 1)).to_string_lossy(), &Default::default()).unwrap();
        let shown = p.frame(i, &copies[i]);
        assert_eq!((shown.w, shown.h), (d.w, d.h));
        let worst = made.px.iter().zip(&shown.px).map(|(a, b)| (a[1] - b[1]).abs()).fold(0.0f32, f32::max);
        assert!(worst < 0.003, "frame {i} differs by {worst}");
    }
    // Without the levels of every frame there is no deflicker yet.
    assert!(!Playback::new(&s, &copies[0], None).deflickered());
    // Long sequences get smaller copies.
    assert_eq!(tl::proxy::edge(100, 1.5e9), 800);
    assert!(tl::proxy::edge(3000, 1.5e9) < 400 && tl::proxy::edge(1_000_000, 1.5e9) == 320);
}
