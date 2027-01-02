//! The command line: the real `panocli` and `panostack` programs run on
//! synthetic images in a temporary folder, as a user would run them.

use panostitch::image::{blur, Img};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::path::Path;
use std::process::Command;

fn pj(d: &Path, name: &str) -> String {
    d.join(name).to_string_lossy().to_string()
}

/// Runs a program of the package; (exit ok, stdout + stderr).
fn run(bin: &str, args: &[&str], config: &Path) -> (bool, String) {
    let o = Command::new(bin).args(args).env("PANOSTITCH_CONFIG", config).env("PANOSTITCH_LANG", "en").output().expect("program did not start");
    let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    (o.status.success(), text)
}

fn panocli(args: &[&str], config: &Path) -> (bool, String) {
    run(env!("CARGO_BIN_EXE_panocli"), args, config)
}

fn scene(h: usize, w: usize, seed: u64) -> Img {
    let mut r = ChaCha8Rng::seed_from_u64(seed);
    blur(&Img::from_vec(h, w, (0..h * w).map(|_| [r.gen(), r.gen(), r.gen()]).collect()), 2.0)
}

fn star_frames(n: usize) -> Vec<Img> {
    let (h, w) = (300usize, 420usize);
    let mut r = ChaCha8Rng::seed_from_u64(1);
    let stars: Vec<(f64, f64, f64)> = (0..300).map(|_| (r.gen::<f64>() * 672.0 - 126.0, r.gen::<f64>() * 420.0 - 90.0, 0.05 + r.gen::<f64>().powi(4) * 1.5)).collect();
    (0..n)
        .map(|k| {
            let mut rng = ChaCha8Rng::seed_from_u64(100 + k as u64);
            let mut img = Img::filled(h, w, [0.03, 0.035, 0.05]);
            let th = k as f64 * 0.002;
            let pole = (210.0, -450.0);
            for &(x0, y0, f) in &stars {
                let (dx, dy) = (x0 - pole.0, y0 - pole.1);
                let (x, y) = (pole.0 + th.cos() * dx - th.sin() * dy, pole.1 + th.sin() * dx + th.cos() * dy);
                if !(4.0..=416.0).contains(&x) || !(4.0..=170.0).contains(&y) {
                    continue;
                }
                for yy in (y as i64 - 3)..=(y as i64 + 4) {
                    for xx in (x as i64 - 3)..=(x as i64 + 4) {
                        let v = (f * (-((xx as f64 - x).powi(2) + (yy as f64 - y).powi(2)) / 2.42).exp()) as f32;
                        let p = &mut img[((yy - 1) as usize, (xx - 1) as usize)];
                        p[0] += v;
                        p[1] += v;
                        p[2] += v;
                    }
                }
            }
            for y in 0..h {
                for x in 0..w {
                    let p = &mut img[(y, x)];
                    if y > 180 {
                        *p = [0.01, 0.009, 0.008];
                    }
                    let n: f32 = 0.002 * (rng.gen::<f32>() - 0.5) * 3.4;
                    *p = [p[0] + n, p[1] + n, p[2] + n];
                }
            }
            img
        })
        .collect()
}

fn size_of(p: &str) -> (usize, usize) {
    let i = panostitch::io::load_plain(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    (i.w, i.h)
}

#[test]
fn help_and_bad_arguments() {
    let cfg = tempfile::tempdir().unwrap();
    let (ok, t) = panocli(&["--help"], cfg.path());
    assert!(ok && t.contains("panocli pano") && t.contains("panocli run"), "{t}");
    for c in ["pano", "stack", "combine", "finish", "timelapse"] {
        let (ok, t) = panocli(&[c, "--help"], cfg.path());
        assert!(ok && t.contains(&format!("panocli {c}")), "{c}: {t}");
    }
    let (ok, t) = panocli(&["nonsense"], cfg.path());
    assert!(!ok && t.contains("unknown command"), "{t}");
    let (ok, t) = panocli(&["pano", "--frobnicate"], cfg.path());
    assert!(!ok && t.contains("unknown option --frobnicate"), "{t}");
    let (ok, t) = panocli(&["pano"], cfg.path());
    assert!(!ok && t.contains("no images"), "{t}");
    let (ok, t) = panocli(&["stack", "x.tif", "--sigma"], cfg.path());
    assert!(!ok && t.contains("--sigma needs a value"), "{t}");
    let (ok, t) = run(env!("CARGO_BIN_EXE_panostack"), &["--help"], cfg.path());
    assert!(ok && t.contains("panostack LIGHT_FRAMES"), "{t}");
    // Nothing of the window's settings was written.
    assert_eq!(std::fs::read_dir(cfg.path()).unwrap().count(), 0, "settings written by the command line");
}

#[test]
fn pano_from_the_command_line() {
    let cfg = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let sc = scene(500, 1300, 5);
    std::fs::create_dir(d.join("shots")).unwrap();
    for k in 0..3 {
        panostitch::io::save_panorama(&pj(d, &format!("shots/frame{k}.png")), &sc.crop(0, 500, k * 400, k * 400 + 500)).unwrap();
    }
    let out = pj(d, "pano.tif");
    let proj = pj(d, "pano.ppr");
    let (ok, t) = panocli(&["pano", &pj(d, "shots"), "--projection", "cylindrical", "--vignetting", "--crop", "--size", "50", "--save-project", &proj, "-o", &out], cfg.path());
    assert!(ok, "{t}");
    let (w, h) = size_of(&out);
    // 1300 × 500 px at 50 %, cropped: about 650 × 250.
    assert!((560..=700).contains(&w) && (200..=260).contains(&h), "{w}×{h}\n{t}");
    assert!(Path::new(&proj).exists());

    // The project again, made by `run`: the same size (the project keeps the 50 %).
    let out2 = pj(d, "again.jpg");
    let (ok, t) = panocli(&["run", &proj, "-o", &out2, "--quiet"], cfg.path());
    assert!(ok, "{t}");
    let (w2, _) = size_of(&out2);
    assert_eq!(w2, w);
    assert_eq!(std::fs::read_dir(cfg.path()).unwrap().count(), 0, "settings written by the command line");

    // Any size, not only steps of 5 % from 10 % up.
    for (pct, want) in [("33", 429), ("6", 78)] {
        let o = pj(d, &format!("size{pct}.png"));
        let (ok, t) = panocli(&["pano", &pj(d, "shots"), "--projection", "rectilinear", "--size", pct, "--quiet", "-o", &o], cfg.path());
        assert!(ok, "{t}");
        let (w, _) = size_of(&o);
        assert!((w as f64 / want as f64 - 1.0).abs() < 0.03, "--size {pct}: {w} px wide, not about {want}");
    }

    // The other options: a preset, blending, vignetting by hand, angles, fill, horizon.
    let out3 = pj(d, "options.png");
    let (ok, t) = panocli(&["pano", &pj(d, "shots"), "--preset", "day", "--blend", "feather", "--no-gradients", "--corners", "0.5", "--yaw", "5", "--roll", "1", "--auto-horizon", "--fill", "--size", "40", "-o", &out3], cfg.path());
    assert!(ok, "{t}");
    let (w3, _) = size_of(&out3);
    assert!(w3 > 300, "{w3}");
    // The hand-held preset, and each pair's result printed (also with --quiet).
    let (ok, t) = panocli(&["pano", &pj(d, "shots"), "--preset", "handheld", "--pairs", "--quiet", "--size", "30", "-o", &pj(d, "hand.jpg")], cfg.path());
    assert!(ok && t.contains("Pair 1–2") && t.contains("inliers"), "{t}");
    let (ok, t) = panocli(&["pano", &pj(d, "shots"), "--preset", "sunset"], cfg.path());
    assert!(!ok && t.contains("unknown preset"), "{t}");
    let (ok, t) = panocli(&["pano", &pj(d, "shots"), "--projection", "flat"], cfg.path());
    assert!(!ok && t.contains("unknown projection"), "{t}");

    // Pre-edits: +1 EV makes the panorama brighter; kept in the saved project.
    let mean = |p: &str| { let im = panostitch::io::load_any(p, &Default::default()).unwrap(); im.px.iter().map(|q| q[1] as f64).sum::<f64>() / im.px.len() as f64 };
    let (plain, bright) = (pj(d, "plain.png"), pj(d, "bright.png"));
    let (ok, t) = panocli(&["pano", &pj(d, "shots"), "--size", "40", "--quiet", "-o", &plain], cfg.path());
    assert!(ok, "{t}");
    let pre_proj = pj(d, "pre.panoproj");
    let (ok, t) = panocli(&["pano", &pj(d, "shots"), "--pre-ev", "1", "--pre-temperature", "5500K", "--pre-noise", "0.3", "--size", "40", "--quiet", "--save-project", &pre_proj, "-o", &bright], cfg.path());
    assert!(ok, "{t}");
    assert!(mean(&bright) > 1.15 * mean(&plain), "{} vs {}", mean(&bright), mean(&plain));
    assert!(std::fs::read_to_string(&pre_proj).unwrap().contains("[pre_edit.all]"));
    // --pre-noise was removed: old scripts still run, with a note.
    assert!(t.contains("--pre-noise is no longer supported"), "{t}");
    let (ok, t) = panocli(&["pano", &pj(d, "shots"), "--pre-ev", "x"], cfg.path());
    assert!(!ok, "{t}");

    // One image is not a panorama.
    let (ok, t) = panocli(&["pano", &pj(d, "shots/frame0.png"), "-o", &pj(d, "x.tif")], cfg.path());
    assert!(!ok && t.contains("two or more"), "{t}");
}

#[test]
fn stack_combine_finish_from_the_command_line() {
    use panostitch::io::fits::{write_fits_with, Card};
    let cfg = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    std::fs::create_dir(d.join("lights")).unwrap();
    for (k, img) in star_frames(9).into_iter().enumerate() {
        let (f, g) = [("Ha", 1.0f32), ("OIII", 0.4), ("SII", 0.15)][k / 3];
        let grey = img.map(|c| {
            let l = c[1] * g;
            [l, l, l]
        });
        let f = if k == 8 { "3" } else { f }; // a filter wheel's slot number instead of a name
        write_fits_with(&pj(d, &format!("lights/light_{k:02}_300s.fits")), &grey, &[Card::text("IMAGETYP", "LIGHT", ""), Card::text("FILTER", f, ""), Card::num("EXPTIME", 300.0, "")]).unwrap();
    }
    // Narrowband preset, SHO palette: three plain stacks and a colour image.
    let out = pj(d, "nebula.fits");
    let (ok, t) = panocli(&["stack", &pj(d, "lights"), "--preset", "narrowband", "--filter", "3=SII", "--palette", "SHO", "--strength", "SII=2", "-o", &out], cfg.path());
    assert!(ok, "{t}");
    assert!(t.contains("Filters: Ha, OIII, SII") && t.contains("palette SHO"), "{t}");
    let stacks: Vec<String> = ["Ha", "OIII", "SII"].iter().map(|f| pj(d, &format!("nebula_{f}.fits"))).collect();
    for s in &stacks {
        assert!(Path::new(s).exists(), "{s} missing:\n{t}");
    }
    assert!(Path::new(&out).exists() || Path::new(&pj(d, "nebula_SHO.fits")).exists(), "no colour image:\n{t}");

    // panostack is the same command.
    let (ok, t) = run(env!("CARGO_BIN_EXE_panostack"), &[&pj(d, "lights"), "--no-filters", "--all-sky", "--quiet", "-o", &pj(d, "all.tif")], cfg.path());
    assert!(ok && Path::new(&pj(d, "all.tif")).exists(), "{t}");

    // The plain stacks combined again, HOO, into a stretched TIFF.
    let comb = pj(d, "hoo.tif");
    let (ok, t) = panocli(&["combine", &stacks[0], &stacks[1], &format!("{}=SII", stacks[2]), "--palette", "HOO", "--stretch", "auto", "--saturation", "1.3", "-o", &comb], cfg.path());
    assert!(ok, "{t}");
    let (w, h) = size_of(&comb);
    assert!(w > 300 && h > 200, "{w}×{h}");
    let (ok, t) = panocli(&["combine", &stacks[0], "-o", &comb], cfg.path());
    assert!(!ok && t.contains("two or more"), "{t}");

    // Post-processing a finished image: smaller, a look.
    let fin = pj(d, "final.jpg");
    let (ok, t) = panocli(&["finish", &comb, "--exposure", "0.5", "--contrast", "0.2", "--quarter", "1", "--long-edge", "200", "-o", &fin], cfg.path());
    assert!(ok, "{t}");
    let (fw, fh) = size_of(&fin);
    assert_eq!(fw.max(fh), 200, "{fw}×{fh}");
    assert!(fh > fw, "turned a quarter: {fw}×{fh}");
    // A look from a preset file, as the Post-processing tab saves it ([look]).
    let look = pj(d, "look.toml");
    let lk = panostitch::finish::FinishParams { exposure: 1.0, ..Default::default() };
    let mut tbl = toml::Table::new();
    tbl.insert("look".into(), toml::Value::try_from(&lk).unwrap());
    std::fs::write(&look, toml::to_string(&tbl).unwrap()).unwrap();
    let (bright, plain) = (pj(d, "bright.png"), pj(d, "plain.png"));
    let (ok, t) = panocli(&["finish", &fin, "--look", &look, "-o", &bright], cfg.path());
    assert!(ok, "{t}");
    let (ok, t) = panocli(&["finish", &fin, "-o", &plain], cfg.path());
    assert!(ok, "{t}");
    let mean = |p: &str| {
        let i = panostitch::io::load_plain(p).unwrap();
        i.px.iter().map(|c| (c[0] + c[1] + c[2]) as f64).sum::<f64>() / i.px.len() as f64
    };
    assert!(mean(&bright) > 1.3 * mean(&plain), "{} vs {}", mean(&bright), mean(&plain));
    // The newer sliders and options: temperature in kelvin, texture, clarity, dehaze; a fisheye circle given.
    let warm = pj(d, "warm.png");
    let (ok, t) = panocli(&["finish", &fin, "--temperature", "3200K", "--tint", "40", "--texture", "0.5", "--clarity", "0.4", "--dehaze", "0.3", "--sharpen", "4", "--sharpen-radius", "8", "--fisheye", "0.5,0.5,0.3", "--fisheye-black", "-o", &warm], cfg.path());
    assert!(ok, "{t}");
    let i = panostitch::io::load_plain(&warm).unwrap();
    assert_eq!(i.at(1, 1), [0.0; 3], "not black outside the circle");
    // The colour mixer: twice for two colours; wrong values say what is expected.
    let mixed = d.join("mixed.png").to_string_lossy().to_string();
    let (ok, t) = panocli(&["finish", &fin, "--mix", "blue=0,-100,-50", "--mix", "Red=20,-100,0", "-o", &mixed], cfg.path());
    assert!(ok, "{t}");
    assert!(panostitch::io::load_plain(&mixed).unwrap().px != panostitch::io::load_plain(&fin).unwrap().px, "--mix changed nothing");
    for (v, say) in [("teal=0,0,0", "no colour teal"), ("blue=1,2", "expected COLOUR="), ("blue", "expected COLOUR=")] {
        let (ok, t) = panocli(&["finish", &fin, "--mix", v, "-o", &mixed], cfg.path());
        assert!(!ok && t.contains(say), "{v}: {t}");
    }
    let (ok, t) = panocli(&["finish", &fin, "--temperature", "warm"], cfg.path());
    assert!(!ok && t.contains("--temperature"), "{t}");
    // --fisheye without a circle looks for one: an ordinary picture has none.
    let (ok, t) = panocli(&["finish", &fin, "--fisheye", "-o", &warm], cfg.path());
    assert!(!ok && t.contains("no dark corners"), "{t}");
    let (ok, t) = panocli(&["finish", &comb, "--preset", "no such preset"], cfg.path());
    assert!(!ok && t.contains("no preset"), "{t}");
    assert_eq!(std::fs::read_dir(cfg.path()).unwrap().count(), 0, "settings written by the command line");
}

#[test]
fn timelapse_from_the_command_line() {
    let cfg = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    std::fs::create_dir(d.join("frames")).unwrap();
    for (k, img) in star_frames(6).into_iter().enumerate() {
        panostitch::io::save_panorama(&pj(d, &format!("frames/f{k:03}.png")), &img).unwrap();
    }
    // Numbered images (no ffmpeg needed).
    let seq = pj(d, "out.png");
    let (ok, t) = panocli(&["timelapse", &pj(d, "frames"), "--resolution", "720p", "--aspect", "1:1", "--deflicker", "strong", "--zoom", "0.1", "--hold", "0.2", "--fps", "10", "-o", &seq], cfg.path());
    assert!(ok, "{t}");
    let made: Vec<_> = walk(d).into_iter().filter(|p| p.ends_with(".png") && !p.contains("frames")).collect();
    assert!(made.len() >= 6, "{made:?}\n{t}");
    let (w, h) = size_of(&made[0]);
    // 1:1 from 420 × 300 frames; 720p is a limit, small frames are not enlarged.
    assert_eq!((w, h), (300, 300), "{}", made[0]);
    if panostitch::timelapse::find_ffmpeg().is_some() {
        let mp4 = pj(d, "night.mp4");
        let (ok, t) = panocli(&["timelapse", &pj(d, "frames"), "--pan", "0.2:left", "--bounce", "--quiet", "-o", &mp4], cfg.path());
        assert!(ok && std::fs::metadata(&mp4).map(|m| m.len() > 1000).unwrap_or(false), "{t}");
    }
    // The clean-up with the neighbouring frames, with a sky mask and with the sky found.
    let mask = panostitch::image::Img::from_fn(30, 42, |y, _| if y < 20 { [1.0; 3] } else { [0.0; 3] });
    panostitch::io::save_panorama(&pj(d, "sky.png"), &mask).unwrap();
    let clean = pj(d, "clean.tif");
    let (ok, t) = panocli(&["timelapse", &pj(d, "frames"), "--hot-pixels", "--remove-trails", "--sky-frames", "3", "--foreground-frames", "5", "--sky-mask", &pj(d, "sky.png"), "--deflicker", "off", "--quiet", "-o", &clean], cfg.path());
    assert!(ok, "{t}");
    assert_eq!(walk(d).iter().filter(|p| p.contains("clean_")).count(), 6, "{t}");
    let (ok, t) = panocli(&["timelapse", &pj(d, "frames"), "--sky-frames", "5", "--quiet", "-o", &pj(d, "auto.tif")], cfg.path());
    assert!(ok && walk(d).iter().filter(|p| p.contains("auto_")).count() == 6, "{t}");
    let (ok, t) = panocli(&["timelapse", &pj(d, "frames"), "--sky-mask", &pj(d, "none.png")], cfg.path());
    assert!(!ok && t.contains("sky mask"), "{t}");
    let (ok, t) = panocli(&["timelapse", &pj(d, "frames/f000.png")], cfg.path());
    assert!(!ok && t.contains("two or more"), "{t}");
    // The ends left out; a zoom given in percent, as in the window (it was taken for 1/100 of that).
    let cut = pj(d, "cut.tif");
    let (ok, t) = panocli(&["timelapse", &pj(d, "frames"), "--skip-first", "1", "--skip-last", "1", "--zoom", "20", "--quiet", "-o", &cut], cfg.path());
    assert!(ok, "{t}");
    let n = std::fs::read_dir(d).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with("cut_")).count();
    let all = std::fs::read_dir(pj(d, "frames")).unwrap().count();
    assert_eq!(n, all - 2);
    let (ok, t) = panocli(&["timelapse", &pj(d, "frames"), "--skip-first", "99", "--quiet", "-o", &cut], cfg.path());
    assert!(!ok && t.contains("fewer than two"), "{t}");
    let (ok, t) = panocli(&["timelapse", &pj(d, "frames"), "--aspect", "5:4"], cfg.path());
    assert!(!ok && t.contains("unknown aspect"), "{t}");
}

fn walk(d: &Path) -> Vec<String> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(d).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            v.extend(walk(&p));
        } else {
            v.push(p.to_string_lossy().to_string());
        }
    }
    v.sort();
    v
}

/// Camera data and colour space on the command line: kept by default, the GPS
/// position only with --gps, none with --no-exif, whatever the window last
/// chose; an Adobe RGB image stays Adobe RGB through `finish`; the stacking
/// switch for orientation tags is an option.
#[test]
fn camera_data_and_colour_space_from_the_command_line() {
    use panostitch::io::{self, meta::Entry, Exif, Icc, Meta, Profile};
    let cfg = tempfile::tempdir().unwrap();
    // The window's last choice (no camera data, GPS on) is not the command line's.
    std::fs::write(cfg.path().join("ui.toml"), "keep_exif = false\nkeep_gps = true\n").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let sc = scene(500, 1300, 5);
    std::fs::create_dir(d.join("shots")).unwrap();
    for k in 0..3 {
        let mut x = Exif::default();
        x.ifd0.push(Entry::ascii(0x0110, "NIKON Z 8"));
        x.gps.push(Entry::ascii(0x0001, "N"));
        x.gps.push(Entry { tag: 0x0002, typ: 5, count: 3, data: [49u32, 1, 35, 1, 1234, 100].iter().flat_map(|v| v.to_le_bytes()).collect() });
        io::save_image_with(&pj(d, &format!("shots/frame{k}.jpg")), &sc.crop(0, 500, k * 400, k * 400 + 500), 95, &Meta::new(Profile::Srgb, Some(x))).unwrap();
    }
    let camera = |p: &str| Exif::read(p).map(|x| (x.get(0x0110).and_then(|e| e.text()).unwrap_or_default(), !x.gps.is_empty()));
    let shots = pj(d, "shots");
    let pano = |extra: &[&str], out: &str| {
        let mut a = vec!["pano", shots.as_str(), "--size", "30", "--quiet", "-o", out];
        a.extend_from_slice(extra);
        let (ok, t) = panocli(&a, cfg.path());
        assert!(ok, "{t}");
    };
    let out = pj(d, "pano.jpg");
    pano(&[], &out);
    assert_eq!(camera(&out), Some(("NIKON Z 8".to_string(), false)), "camera data kept, GPS left out");
    assert_eq!(Icc::read(&out), Icc::Own(Profile::Srgb));
    let gps = pj(d, "gps.jpg");
    pano(&["--gps"], &gps);
    assert_eq!(camera(&gps), Some(("NIKON Z 8".to_string(), true)));
    let bare = pj(d, "bare.tif");
    pano(&["--no-exif", "--gps"], &bare);
    assert_eq!(camera(&bare), None, "--no-exif saved camera data");
    assert_eq!(Icc::read(&bare), Icc::Own(Profile::Srgb), "the colour profile goes either way");

    // finish: a photo's GPS position only when asked; an Adobe RGB stack stays Adobe RGB.
    let f1 = pj(d, "f1.jpg");
    let (ok, t) = panocli(&["finish", &gps, "--quiet", "-o", &f1], cfg.path());
    assert!(ok, "{t}");
    assert_eq!(camera(&f1), Some(("NIKON Z 8".to_string(), false)));
    let f2 = pj(d, "f2.jpg");
    let (ok, t) = panocli(&["finish", &gps, "--gps", "--quiet", "-o", &f2], cfg.path());
    assert!(ok, "{t}");
    assert_eq!(camera(&f2), Some(("NIKON Z 8".to_string(), true)));
    let stack = pj(d, "stack.tif");
    let sc_small = scene(120, 180, 2);
    panostitch::stacker::StackConfig { color_space: panostitch::stacker::ColorSpace::AdobeRgb, ..Default::default() }.save(&stack, &sc_small, &sc_small).unwrap();
    let f3 = pj(d, "f3.png");
    let (ok, t) = panocli(&["finish", &stack, "--quiet", "-o", &f3], cfg.path());
    assert!(ok, "{t}");
    assert_eq!(Icc::read(&f3), Icc::Own(Profile::AdobeRgb));

    // The stacking switch for orientation tags is known to both programs.
    for bin in [env!("CARGO_BIN_EXE_panocli"), env!("CARGO_BIN_EXE_panostack")] {
        let args: &[&str] = if bin.ends_with("panocli") || bin.ends_with("panocli.exe") { &["stack", "--ignore-orientation"] } else { &["--ignore-orientation"] };
        let (ok, t) = run(bin, args, cfg.path());
        assert!(!ok && !t.contains("nknown option"), "{bin}: {t}");
    }
    // Nothing written to the window's settings.
    assert_eq!(std::fs::read_to_string(cfg.path().join("ui.toml")).unwrap(), "keep_exif = false\nkeep_gps = true\n");
}

/// Options given with a preset win over it; a failed save is an error even when
/// an old file of that name is there; a project keeps its own settings unless
/// an option changes them; a bad value is an error, not a crash.
#[test]
fn options_win_and_failures_are_reported() {
    let cfg = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    std::fs::create_dir(d.join("lights")).unwrap();
    for (k, img) in star_frames(6).into_iter().enumerate() {
        panostitch::io::save_image(&pj(d, &format!("lights/l{k:02}.tif")), &img, 95).unwrap();
    }
    let lights = pj(d, "lights");
    let combined = |t: &str| t.lines().find(|l| l.contains("Combined:")).unwrap_or("(no Combined line)").trim().to_string();
    // The preset would freeze the ground; --mode accumulation was asked for.
    let (ok, t) = panocli(&["stack", &lights, "--preset", "milky-way", "--mode", "accumulation", "--horizon", "0.6", "-o", &pj(d, "a.tif")], cfg.path());
    assert!(ok && combined(&t).contains("Combined: average"), "{}\n{t}", combined(&t));
    // The last --mode wins: no star trails left from the first.
    let (ok, t) = panocli(&["stack", &lights, "--mode", "trails", "--mode", "accumulation", "--all-sky", "-o", &pj(d, "b.tif")], cfg.path());
    assert!(ok && combined(&t).contains("Combined: average"), "{}\n{t}", combined(&t));
    // An empty value: a message, not a crash.
    let (ok, t) = panocli(&["stack", &lights, "--distortion", "", "-o", &pj(d, "c.tif")], cfg.path());
    assert!(!ok && t.contains("unknown distortion") && !t.contains("panicked"), "{t}");

    // A save that fails over an old file of the same name.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let old = pj(d, "old.jpg");
        std::fs::write(&old, b"an old result").unwrap();
        std::fs::set_permissions(&old, std::fs::Permissions::from_mode(0o444)).unwrap();
        let (ok, t) = panocli(&["finish", &pj(d, "lights/l00.tif"), "--exposure", "0.5", "-o", &old], cfg.path());
        assert_eq!(std::fs::read(&old).unwrap(), b"an old result");
        assert!(!ok && t.contains("not written"), "{t}");
    }

    // A project saved with Gradients per photo off keeps it off when made again.
    let sc = scene(500, 1300, 5);
    std::fs::create_dir(d.join("shots")).unwrap();
    for k in 0..3 {
        panostitch::io::save_panorama(&pj(d, &format!("shots/frame{k}.png")), &sc.crop(0, 500, k * 400, k * 400 + 500)).unwrap();
    }
    // The old extension still opens (projects saved before v0.5).
    let (p1, p2) = (pj(d, "one.panoproj"), pj(d, "two.ppr"));
    let (ok, t) = panocli(&["pano", &pj(d, "shots"), "--no-gradients", "--size", "30", "--save-project", &p1, "-o", &pj(d, "one.jpg")], cfg.path());
    assert!(ok, "{t}");
    let (ok, t) = panocli(&["pano", &p1, "--save-project", &p2, "-o", &pj(d, "two.jpg")], cfg.path());
    assert!(ok, "{t}");
    let off = |p: &str| std::fs::read_to_string(p).unwrap().lines().any(|l| l.replace(' ', "") == "gradients_per_photo=false");
    assert!(off(&p1), "the first project has gradients per photo on");
    assert!(off(&p2), "panocli turned the project's gradients per photo back on");
}

/// Portrait JPEG frames, stored sideways with an orientation tag as cameras do,
/// are stacked upright like RAW ones; --ignore-orientation keeps them as stored.
#[test]
fn portrait_jpeg_frames_are_stacked_upright() {
    let cfg = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    std::fs::create_dir(d.join("lights")).unwrap();
    for (k, img) in star_frames(4).into_iter().enumerate() {
        let p = pj(d, &format!("lights/l{k}.jpg"));
        panostitch::io::save_image(&p, &img, 98).unwrap();
        // APP1 Exif segment, big-endian TIFF with one entry: Orientation (0x0112) = 6.
        let mut bytes = std::fs::read(&p).unwrap();
        let mut seg = b"Exif\x00\x00MM\x00\x2a\x00\x00\x00\x08".to_vec();
        seg.extend([0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0]);
        let len = (seg.len() + 2) as u16;
        let mut app1 = vec![0xFF, 0xE1, (len >> 8) as u8, len as u8];
        app1.extend(seg);
        bytes.splice(2..2, app1);
        std::fs::write(&p, &bytes).unwrap();
    }
    let lights = pj(d, "lights");
    for (more, want) in [(None, (300, 420)), (Some("--ignore-orientation"), (420, 300))] {
        let out = pj(d, &format!("out{}.png", more.is_some()));
        let mut a = vec!["stack", lights.as_str(), "--mode", "accumulation", "--all-sky", "-o", out.as_str()];
        a.extend(more);
        let (ok, t) = panocli(&a, cfg.path());
        assert!(ok, "{t}");
        assert_eq!(size_of(&out), want, "{more:?}\n{t}");
    }
}
