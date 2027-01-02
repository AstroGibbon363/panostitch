//! Headless tests of the window: the real tab code runs frame by frame on an
//! egui context without a screen. Images are written to a temporary folder.

use panostitch::gui::App;
use panostitch::image::{blur, Img};
use panostitch::stitcher::Projection;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::time::{Duration, Instant};

struct Win {
    ctx: egui::Context,
    app: App,
    t0: Instant,
}

/// One temporary settings folder for all tests, so they never read or change the user's.
fn test_config() -> &'static std::path::Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("PANOSTITCH_CONFIG", d.path());
        // The window in English, whatever the system's language.
        std::env::set_var("PANOSTITCH_LANG", "en");
        d
    })
    .path()
}

impl Win {
    fn new(paths: Vec<String>) -> Self {
        test_config();
        let ctx = egui::Context::default();
        let app = App::with_context(&ctx, paths);
        Self { ctx, app, t0: Instant::now() }
    }
    fn frame(&mut self) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1700.0, 1000.0))),
            time: Some(self.t0.elapsed().as_secs_f64()),
            ..Default::default()
        };
        let app = &mut self.app;
        // No screen: the texture updates are dropped (egui checks that this is deliberate).
        let mut out = self.ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
    }
    /// Run frames until `done` (or fail after `secs`).
    fn until(&mut self, what: &str, secs: u64, done: impl Fn(&App) -> bool) {
        let t = Instant::now();
        loop {
            self.frame();
            if done(&self.app) {
                return;
            }
            assert!(t.elapsed() < Duration::from_secs(secs), "timed out waiting for {what}; status: {} / {}", self.app.stitch.t_status(), self.app.stack.t_status());
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    fn idle(&mut self, what: &str) {
        // A few frames so background work can start, then wait for it to finish.
        for _ in 0..3 {
            self.frame();
        }
        self.until(what, 120, |a| !a.busy());
        for _ in 0..3 {
            self.frame();
        }
    }
    fn settle(&mut self) {
        // Changes are recorded for undo once they have stayed the same for 0.4 s.
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(600) {
            self.frame();
            std::thread::sleep(Duration::from_millis(30));
        }
    }
}

/// `dir/name` with the system's path separator.
fn pj(dir: &str, name: &str) -> String {
    std::path::Path::new(dir).join(name).to_string_lossy().to_string()
}

fn scene(h: usize, w: usize, seed: u64) -> Img {
    let mut r = ChaCha8Rng::seed_from_u64(seed);
    blur(&Img::from_vec(h, w, (0..h * w).map(|_| [r.gen(), r.gen(), r.gen()]).collect()), 2.0)
}

#[test]
fn stitcher_tab_end_to_end() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let sc = scene(500, 1300, 5);
    let paths: Vec<String> = (0..3)
        .map(|k| {
            let p = pj(&d, &format!("frame{k}.png"));
            // Camera data that tells the photos apart: the panorama takes its reference photo's.
            let mut x = panostitch::io::Exif::default();
            x.ifd0.push(panostitch::io::meta::Entry::ascii(0x0110, &format!("Camera {k}")));
            // Adobe RGB photos (e.g. stacks): the panorama keeps their colour space.
            let meta = panostitch::io::Meta::new(panostitch::io::Profile::AdobeRgb, Some(x));
            panostitch::io::save_image_with(&p, &sc.crop(0, 500, k * 400, k * 400 + 500), 95, &meta).unwrap();
            p
        })
        .collect();
    let mut w = Win::new(paths);
    w.idle("loading");
    assert_eq!(w.app.stitch.t_items(), 3, "{}", w.app.stitch.t_status());

    // Detect features only: keypoints on every image, nothing matched yet.
    w.app.stitch.t_detect();
    w.idle("detect");
    assert!(w.app.stitch.t_keypoints().iter().all(|&k| k > 100), "{:?}", w.app.stitch.t_keypoints());
    assert_eq!(w.app.stitch.t_pairs_ok(), 0);

    // Run all steps: detect, match, place, preview.
    w.app.stitch.t_run_all();
    w.idle("run all");
    assert_eq!(w.app.stitch.t_pairs_ok(), 2, "{}", w.app.stitch.t_status());
    assert!(w.app.stitch.t_status().starts_with("Done. 2 of 3 pairs accepted"), "{}", w.app.stitch.t_status());
    let (pw, ph) = w.app.stitch.t_pano_size().expect("no preview");
    assert!(pw > ph && pw > 600, "preview {pw}×{ph}");
    w.settle();

    // Every projection previews.
    for p in Projection::ALL {
        w.app.stitch.t_set_projection(p);
        w.idle("projection");
        assert!(w.app.stitch.t_pano_size().is_some(), "{p:?}: {}", w.app.stitch.t_status());
    }
    w.app.stitch.t_set_projection(Projection::Rectilinear);
    w.idle("rectilinear");
    w.settle();

    // Auto crop, then undo and redo it.
    w.app.stitch.t_crop();
    w.idle("crop");
    assert!(w.app.stitch.t_cropped(), "{}", w.app.stitch.t_status());
    w.settle();
    let (nu, _) = w.app.stitch.t_undo_len();
    assert!(nu >= 2, "undo steps: {nu}");
    w.app.stitch.t_undo(false);
    w.idle("undo");
    assert!(!w.app.stitch.t_cropped(), "undo did not remove the crop: {}", w.app.stitch.t_status());
    assert!(w.app.stitch.t_status().contains("Undone"));
    w.app.stitch.t_undo(true);
    w.idle("redo");
    assert!(w.app.stitch.t_cropped());

    // Nudge an image that is not the reference.
    let r = w.app.stitch.t_ref().unwrap();
    let other = if r == 0 { 1 } else { 0 };
    w.app.stitch.t_nudge(other, 5.0);
    w.idle("nudge");
    assert!(w.app.stitch.t_offsets()[other][0] != 0.0);

    // Correct one image by hand: turned 3° about its centre, a little barrel distortion.
    let before = w.app.stitch.t_outline(other);
    let corr = panostitch::gui::stitch::Correction { roll: 3.0, k1: -0.02, k2: 0.0, vig: -0.5 };
    w.app.stitch.t_set_corr(other, corr);
    w.idle("correct an image");
    let after = w.app.stitch.t_outline(other);
    assert_eq!(before.len(), after.len());
    let moved = before.iter().zip(&after).map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1])).fold(0.0, f64::max);
    assert!(moved > 2.0, "the turned image's outline moved {moved} px");
    assert!((w.app.stitch.t_lenses()[other].k1 - w.app.stitch.t_lenses()[r].k1 + 0.02).abs() < 1e-9);
    // The refinement fits the polynomial (moustache) distortion, one per image.
    w.app.stitch.t_set_lens_fit(panostitch::stitcher::LensFit::Poly, true);
    w.idle("polynomial distortion per image");
    assert!(w.app.stitch.t_status().contains("k2"), "{}", w.app.stitch.t_status());
    assert_eq!(w.app.stitch.t_pairs_ok(), 2, "{}", w.app.stitch.t_status());

    // Zoomed in, the visible part is re-rendered sharper after a pause.
    w.app.stitch.t_preview_px(500);
    w.idle("small preview");
    assert!(!w.app.stitch.t_detail());
    w.app.stitch.t_zoom(12.0);
    w.until("detail render", 30, |a| a.stitch.t_detail());

    // Save the full-resolution panorama (TIFF and FITS).
    for ext in ["tif", "fits"] {
        let out = pj(&d, &format!("pano.{ext}"));
        w.app.stitch.t_save(&out);
        w.idle("save");
        let img = panostitch::io::load_any(&out, &Default::default()).unwrap();
        assert!(img.w > 500 && img.h > 300, "{ext}: {}×{}", img.w, img.h);
        // The report: saved, how many photos, the size and the file.
        let rep = w.app.stitch.t_report().expect("no report after saving");
        assert!(rep.ok && rep.title == "Panorama saved", "{rep:?}");
        let row = |k: &str| rep.rows.iter().find(|r| r.0 == k).map(|r| r.1.clone()).unwrap_or_default();
        assert_eq!(row("Photos"), "3", "{rep:?}");
        assert!(row("Size").starts_with(&format!("{}×{} px", img.w, img.h)), "{rep:?}");
        assert!(row("File").contains(&format!("pano.{ext}")), "{rep:?}");
        assert!(!row("Stitching").is_empty() && !row("Saving").is_empty(), "{rep:?}");
        if ext == "tif" {
            // The reference photo's camera data and the photos' profile (#6, #7).
            let x = panostitch::io::Exif::read(&out).expect("no EXIF in the panorama");
            assert_eq!(x.get(0x0110).and_then(|e| e.text()), Some(format!("Camera {}", w.app.stitch.t_ref().unwrap())));
            assert_eq!(panostitch::io::Icc::read(&out), panostitch::io::Icc::Own(panostitch::io::Profile::AdobeRgb));
        }
    }

    // Closing asks first while the work is not saved in a project.
    assert!(w.app.close_reasons().iter().any(|r| r.starts_with("Panorama")), "{:?}", w.app.close_reasons());
    // Save the project and open it in a new window: same images, pairs, moves, crop.
    let proj = w.app.stitch.save_project(&pj(&d, &format!("test"))).unwrap();
    assert!(w.app.close_reasons().is_empty(), "{:?}", w.app.close_reasons());
    assert!(proj.ends_with(".ppr"));
    let mut w2 = Win::new(vec![proj]);
    w2.idle("open project");
    assert_eq!(w2.app.stitch.t_items(), 3, "{}", w2.app.stitch.t_status());
    assert_eq!(w2.app.stitch.t_pairs_ok(), 2);
    assert_eq!(w2.app.stitch.t_offsets(), w.app.stitch.t_offsets());
    assert_eq!(w2.app.stitch.t_corr(), w.app.stitch.t_corr());
    assert!(w2.app.stitch.t_cropped());
    assert!(w2.app.stitch.t_pano_size().is_some(), "{}", w2.app.stitch.t_status());
    assert!(w2.app.stitch.t_status().starts_with("Opened"), "{}", w2.app.stitch.t_status());
    assert!(w2.app.close_reasons().is_empty(), "just opened: {:?}", w2.app.close_reasons());

    // Reordering and removing images keeps the matching results of the others.
    w2.app.stitch.t_select(0, &[]);
    w2.app.stitch.t_move(1);
    w2.idle("move");
    assert_eq!(w2.app.stitch.t_names(), vec!["frame1.png", "frame0.png", "frame2.png"]);
    assert_eq!(w2.app.stitch.t_pairs_ok(), 2, "{}", w2.app.stitch.t_status());
    w2.app.stitch.t_select(1, &[]); // frame0, at one end of the row
    w2.app.stitch.t_remove();
    w2.idle("remove");
    assert_eq!(w2.app.stitch.t_names(), vec!["frame1.png", "frame2.png"]);
    assert_eq!(w2.app.stitch.t_pairs_ok(), 1, "{}", w2.app.stitch.t_status());

    // Simple and modern appearance draw without trouble.
    let ctx = w2.ctx.clone();
    w2.app.set_simple(&ctx, true, true);
    w2.idle("simple");
    w2.app.show_stack(true);
    w2.idle("simple stack tab");

    // Day mode: every tab draws without the night tools; a stacking tab needs Night.
    w2.app.set_simple(&ctx, false, true);
    w2.app.set_night(false);
    for (k, what) in ["day panorama", "day post-processing", "day timelapse"].into_iter().enumerate() {
        match k {
            0 => w2.app.show_stack(false),
            1 => w2.app.show_finish(),
            _ => w2.app.show_timelapse(),
        }
        w2.idle(what);
        assert!(!w2.app.night(), "{what}: still Day");
    }
    // Vignetting from the overlaps: switched on (a fall-off found, gains set), and off again.
    w2.app.show_stack(false); // a tab takes in its finished work while it is shown
    w2.app.stitch.t_auto_vignetting();
    w2.idle("vignetting");
    let st = w2.app.stitch.t_status();
    assert!(w2.app.stitch.t_vignette() != [0.0; 3] || st.contains("not measured"), "{st}");
    // Each tab's tour draws all its pages.
    use panostitch::gui::tour::TourTab;
    for t in [TourTab::Stitch, TourTab::Stack, TourTab::Finish, TourTab::Timelapse] {
        w2.app.tour.open(t);
        w2.idle("tour");
        assert!(w2.app.tour.is_open());
    }
    w2.app.tour = Default::default();
    w2.app.show_stack(true);
    w2.idle("day stack");
    assert!(w2.app.night(), "opening the stacking tab switches to Night");
    w2.app.show_stack(false);

    // Horizon by hand: points along a line sloping down to the right are levelled
    // by turning the view (roll).
    w.app.stitch.t_set_projection(Projection::Cylindrical);
    w.idle("cylindrical");
    let (b, _) = w.app.stitch.t_preview_box().unwrap();
    let (u0, u1, vm) = (b.0 + 0.2 * (b.1 - b.0), b.0 + 0.8 * (b.1 - b.0), (b.2 + b.3) / 2.0);
    let slope = 0.05;
    let pts: Vec<[f64; 2]> = (0..4).map(|k| { let u = u0 + (u1 - u0) * k as f64 / 3.0; [u, vm + slope * (u - (u0 + u1) / 2.0)] }).collect();
    let before = w.app.stitch.t_angles();
    w.app.stitch.t_horizon_by_hand(&pts);
    w.idle("level by hand");
    let after = w.app.stitch.t_angles();
    assert!(w.app.stitch.t_status().starts_with("Horizon levelled"), "{}", w.app.stitch.t_status());
    // Sloping down to the right: turned back anticlockwise (roll is clockwise).
    assert!((after.2 - before.2 + slope.atan().to_degrees()).abs() < 0.3, "roll {} → {} for a slope of {:.2}°; {}", before.2, after.2, slope.atan().to_degrees(), w.app.stitch.t_status());
    assert_eq!(after.0, before.0, "yaw stays");
    // Two points (a straight line) give the same roll (issue #4).
    w.app.stitch.t_set_angles(before.0, before.1, before.2);
    w.idle("angles back");
    w.app.stitch.t_horizon_by_hand(&[pts[0], pts[3]]);
    w.idle("level by two points");
    let two = w.app.stitch.t_angles();
    assert!((two.2 - after.2).abs() < 0.3, "roll with 2 points {} vs 4 points {}; {}", two.2, after.2, w.app.stitch.t_status());
    // Centre a point: the point clicked comes to the centre of the view (yaw, pitch; roll stays).
    let roll = two.2;
    let d = w.app.stitch.t_centre_at(u1, b.2 + 0.3 * (b.3 - b.2)).expect("a point of the panorama");
    w.idle("centred");
    let (yaw, pitch, r2) = w.app.stitch.t_angles();
    assert_eq!(r2, roll, "roll stays");
    let (proj, f) = w.app.stitch.t_view().unwrap();
    let q = panostitch::stitcher::horizon::to_output(&d, proj, f, yaw, pitch, roll).unwrap();
    assert!(q[0].abs() < 0.02 * f && q[1].abs() < 0.02 * f, "the point is now at {q:?} (f {f}); {}", w.app.stitch.t_status());
    // Not offered where every level line is bent.
    w.app.stitch.t_set_projection(Projection::LittlePlanet);
    w.idle("little planet");
    assert!(!w.app.stitch.t_auto_horizon());
    assert!(w.app.stitch.t_status().starts_with("Not for this projection"), "{}", w.app.stitch.t_status());
}

/// Dark ground at night beside something lit: its corners are far weaker than the
/// strongest one of the photo. Such a photo is left out at first and linked by
/// the second try (MaG's grass, issue #13).
#[test]
fn dark_ground_is_linked_on_the_second_try() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let sc = scene(500, 1400, 11);
    // Dark where photos 2 and 3 overlap (x 800–1000), lit elsewhere.
    let sc = Img::from_fn(500, 1400, |y, x| {
        let p = sc.px[y * 1400 + x];
        if (780..1020).contains(&x) { p.map(|v| 0.08 + 0.15 * (v - 0.5)) } else { p }
    });
    let paths: Vec<String> = (0..3)
        .map(|k| {
            let p = pj(&d, &format!("g{k}.tif"));
            panostitch::io::save_image(&p, &sc.crop(0, 500, k * 400, k * 400 + 600), 95).unwrap();
            p
        })
        .collect();
    let mut w = Win::new(paths);
    w.idle("loading");
    w.app.stitch.t_set_solve(false);
    w.app.stitch.t_run_all();
    w.idle("run all");
    assert!(w.app.stitch.t_status().contains("All images are linked"), "{}\n{:#?}", w.app.stitch.t_status(), w.app.stitch.t_pair_msgs());
    assert_eq!(w.app.stitch.t_pairs_ok(), 2, "{:#?}", w.app.stitch.t_pair_msgs());
}

/// Star frames: a field turning around a pole above the frame, a dark ground below the middle.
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

#[test]
fn stacking_tab_end_to_end() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let paths: Vec<String> = star_frames(6)
        .iter()
        .enumerate()
        .map(|(k, img)| {
            let p = pj(&d, &format!("star{k:02}.fits")); // linear, as stacking needs
            panostitch::io::save_panorama(&p, img).unwrap();
            p
        })
        .collect();
    let mut w = Win::new(vec![]);
    w.app.show_stack(true);
    w.app.stack.t_add(0, paths.clone());
    w.idle("base preview");
    assert!(w.app.stack.t_shown().is_some(), "{}", w.app.stack.t_status());
    {
        let c = w.app.stack.t_cfg();
        c.sky.mode = panostitch::stacker::SkyMode::BoundaryLine;
        c.sky.line = Some((0.0, 0.55, 1.0, 0.55));
        c.align_mode = panostitch::stacker::AlignMode::Freeze;
        c.light_pollution.filter = panostitch::stacker::Pollution::Uneven;
        c.tone = panostitch::stacker::Tone::Stretch;
    }
    // Quick preview, then Start.
    w.app.stack.t_run(true);
    w.idle("quick preview");
    let r = w.app.stack.t_result().unwrap_or_else(|| panic!("no preview: {}", w.app.stack.t_status()));
    assert!(r.preview && r.saved.is_empty());
    w.until("post-processing", 60, |a| a.stack.t_post_ready());
    let out = pj(&d, &format!("stacked.tif"));
    w.app.stack.t_cfg().output = out.clone();
    w.app.stack.t_exclude(&paths[0]);
    w.app.stack.t_run(false);
    w.idle("start");
    let r = w.app.stack.t_result().unwrap();
    assert_eq!(r.saved, vec![out.clone()], "{}", w.app.stack.t_status());
    assert!(r.report.iter().any(|f| f.status == panostitch::stacker::Status::Excluded));
    assert_eq!(r.report.iter().filter(|f| f.used()).count(), 5, "{}", panostitch::stacker::report_text(&r.report));
    assert!(std::path::Path::new(&out).is_file());
    let rep = w.app.stack.t_report().expect("no report after stacking");
    assert!(rep.ok && rep.title == "Stack finished", "{rep:?}");
    let row = |k: &str| rep.rows.iter().find(|r| r.0 == k).map(|r| r.1.clone()).unwrap_or_default();
    assert!(row("Frames").starts_with("5 of 6 stacked") && row("Frames").contains("1 excluded by you"), "{rep:?}");
    assert!(row("Saved").starts_with("stacked.tif ("), "{rep:?}");
    assert!(!row("Time").is_empty() && row("Result").contains(" px"), "{rep:?}");

    // The project keeps files, exclusions, the sky line and the settings.
    assert!(w.app.close_reasons().iter().any(|r| r.starts_with("Star stacking")), "{:?}", w.app.close_reasons());
    let proj = w.app.stack.save_project(&pj(&d, &format!("stack"))).unwrap();
    assert!(w.app.close_reasons().is_empty(), "{:?}", w.app.close_reasons());
    let mut w2 = Win::new(vec![proj.clone()]);
    w2.idle("open stacking project");
    assert!(w2.app.close_reasons().is_empty(), "just opened: {:?}", w2.app.close_reasons());
    assert_eq!(w2.app.stack.t_files()[0].len(), 6, "{}", w2.app.stack.t_status());
    // The preview shows the base frame after opening a project.
    w2.until("base preview", 30, |a| a.stack.t_shown().is_some());
    assert_eq!(w2.app.stack.t_shown().map(|s| s.to_string()), w2.app.stack.t_base());
    let c = w2.app.stack.t_cfg().clone();
    assert_eq!(c.excluded, vec![paths[0].clone()]);
    assert_eq!(c.sky.line, Some((0.0, 0.55, 1.0, 0.55)));
    assert_eq!(c.align_mode, panostitch::stacker::AlignMode::Freeze);
    assert_eq!(c.light_pollution.filter, panostitch::stacker::Pollution::Uneven);
    assert_eq!(c.output, out);

    // A painted mask survives a save / open too.
    let mut m = panostitch::image::Bits::new(30, 40);
    for r in 0..12 {
        for c in 0..40 {
            m.set(r, c, true);
        }
    }
    m.set(20, 7, true);
    w2.app.stack.t_cfg().sky.mode = panostitch::stacker::SkyMode::IrregularMask;
    w2.app.stack.t_cfg().sky.mask = m.clone();
    let proj2 = w2.app.stack.save_project(&proj).unwrap();
    let mut w3 = Win::new(vec![proj2]);
    w3.idle("reopen");
    assert_eq!(w3.app.stack.t_cfg().sky.mask, m);
}

/// Every symbol on the buttons and labels has a glyph (else egui draws an empty box).
#[test]
fn button_symbols_have_glyphs() {
    let mut w = Win::new(vec![]);
    w.frame();
    w.frame();
    let mut used: Vec<char> = Vec::new();
    for f in ["src/gui/mod.rs", "src/gui/stitch.rs", "src/gui/stack.rs", "src/gui/finish.rs", "src/gui/timelapse.rs", "src/gui/mask.rs"] {
        let s = std::fs::read_to_string(f).unwrap();
        used.extend(s.chars().filter(|c| ('\u{2190}'..='\u{2BFF}').contains(c)));
    }
    // Every letter of the translations and of the manuals shown in the help window.
    for f in ["src/gui/i18n_table.rs", "src/gui/i18n_es.rs", "src/gui/i18n_fr.rs", "src/gui/i18n_pl.rs", "docs/manual_en.md", "docs/manual_cs.md", "docs/manual_de.md", "docs/manual_es.md", "docs/manual_fr.md", "docs/manual_pl.md"] {
        let s = std::fs::read_to_string(f).unwrap();
        used.extend(s.chars().filter(|c| !c.is_ascii() && !c.is_whitespace()));
    }
    used.sort();
    used.dedup();
    assert!(used.len() > 10);
    for fam in [egui::FontId::proportional(14.0), egui::FontId::monospace(14.0)] {
        let missing: String = w.ctx.fonts_mut(|f| used.iter().copied().filter(|c| !f.has_glyph(&fam, *c)).collect());
        assert!(missing.is_empty(), "{fam:?}: no glyph for {missing}");
    }
}

#[test]
fn post_processing_tab() {
    let dir = tempfile::tempdir().unwrap();
    // Presets go to the tests' temporary settings folder, not the user's.
    test_config();
    let d = dir.path().to_string_lossy().to_string();
    let src = pj(&d, "stack.fits");
    // A dark, linear "stack": FITS opens with the automatic stretch.
    let img = scene(300, 450, 9).map(|c| c.map(|v| v * 0.05));
    panostitch::io::save_panorama(&src, &img).unwrap();
    let mut w = Win::new(vec![]);
    w.app.show_finish();
    w.app.finish.open(&src);
    w.idle("open");
    assert_eq!(w.app.finish.t_loaded(), Some((450, 300)), "{}", w.app.finish.t_status());
    w.idle("preview");
    assert!(w.app.finish.t_shown_current(), "{}", w.app.finish.t_status());
    assert!(w.app.close_reasons().is_empty(), "nothing changed yet: {:?}", w.app.close_reasons());

    // Turn and crop, a GHS stretch and some tone: the preview follows.
    w.app.finish.p.quarter = 1;
    w.app.finish.p.crop = [0.0, 0.1, 0.0, 0.1];
    w.app.finish.p.stretch = panostitch::finish::StretchMode::Ghs;
    w.app.finish.p.shadows = 0.4;
    w.idle("adjust");
    w.idle("adjust again");
    assert!(w.app.finish.t_shown_current());
    assert_eq!(w.app.finish.t_shown(), Some((300, 360)));
    assert!(w.app.close_reasons().iter().any(|r| r.contains("Post-processing")), "{:?}", w.app.close_reasons());

    // Save at a smaller size.
    let out = pj(&d, "final.jpg");
    w.app.finish.p.long_edge = 200;
    w.app.finish.t_set_out(&out);
    w.app.finish.t_save();
    w.idle("save");
    assert!(w.app.finish.t_status().starts_with("Saved"), "{}", w.app.finish.t_status());
    let saved = panostitch::io::load_plain(&out).unwrap();
    assert_eq!((saved.w, saved.h), (167, 200));
    assert!(w.app.close_reasons().is_empty(), "{:?}", w.app.close_reasons());

    // Sky and foreground: paint the top of the shown (turned, cropped) image as
    // sky and darken it. The mask lies on the source image, so on the source the
    // painted part is near the left (turned clockwise: the left edge goes to the top).
    let (mh, mw) = (w.app.finish.t_local().mask.h, w.app.finish.t_local().mask.w);
    assert_eq!((mh, mw), (427, 640));
    w.app.finish.t_paint(150.0, 10.0, true);
    let m = &w.app.finish.t_local().mask;
    assert!(m.count() > 500, "painted {}", m.count());
    // Shown (150, 10) → source (55, 150): 45 px cropped off the top of the shown image, i.e. the source's left.
    assert!(m.at(mh / 2, 55 * mw / 450) > 0.9 && m.at(mh / 2, mw - 10) == 0.0, "the mask is not at the source's left");
    w.app.finish.t_local().sky.exposure = -1.0;
    w.idle("preview with sky look");
    w.idle("preview with sky look again");
    assert!(w.app.finish.t_shown_current());
    assert!(!w.app.close_reasons().is_empty(), "the sky look is not saved yet");
    w.app.finish.t_save();
    w.idle("save with sky look");
    assert!(w.app.finish.t_status().contains("sky and foreground"), "{}", w.app.finish.t_status());
    assert!(w.app.close_reasons().is_empty(), "{:?}", w.app.close_reasons());

    // Undo and redo: a change counts once it has held for a moment.
    w.settle();
    let before = w.app.finish.p.contrast;
    w.app.finish.p.contrast = 0.5;
    w.settle();
    let (u, _) = w.app.finish.t_undo_len();
    assert!(u >= 1, "nothing recorded");
    w.app.finish.t_step(false);
    assert_eq!(w.app.finish.p.contrast, before, "{}", w.app.finish.t_status());
    assert!(w.app.finish.t_status().starts_with("Undone: light"), "{}", w.app.finish.t_status());
    w.app.finish.t_step(true);
    assert_eq!(w.app.finish.p.contrast, 0.5);

    // Presets: the look is saved and applied, the turn and crop stay.
    w.app.finish.p.saturation = 1.4;
    w.app.finish.t_save_preset("Milky Way/test");
    assert!(w.app.finish.t_presets().contains(&"Milky Way_test".to_string()), "{:?} {}", w.app.finish.t_presets(), w.app.finish.t_status());
    w.app.finish.p.saturation = 1.0;
    w.app.finish.p.crop = [0.05; 4];
    w.app.finish.t_local().sky.exposure = 0.0;
    w.app.finish.t_apply_preset("Milky Way_test");
    assert_eq!((w.app.finish.p.saturation, w.app.finish.p.crop, w.app.finish.p.quarter), (1.4, [0.05; 4], 1));
    assert_eq!(w.app.finish.t_local().sky.exposure, -1.0, "sky look not in the preset");

    // Cropping on the image shows the whole (turned) image.
    w.app.finish.t_cropping(true);
    w.idle("whole image for cropping");
    w.idle("whole image for cropping again");
    assert!(w.app.finish.t_shown_current());
    assert_eq!(w.app.finish.t_shown(), Some((300, 450)));
    w.app.finish.t_cropping(false);
    w.idle("cropped again");
    w.idle("cropped again 2");
    assert_eq!(w.app.finish.t_shown(), Some((270, 405)));
}

#[test]
fn timelapse_tab_mask() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let paths: Vec<String> = (0..3)
        .map(|k| {
            let p = pj(&d, &format!("frame{k:03}.jpg"));
            panostitch::io::save_panorama(&p, &scene(200, 300, 20 + k)).unwrap();
            p
        })
        .collect();
    let mut w = Win::new(vec![]);
    w.app.show_timelapse();
    w.app.timelapse.t_add(paths);
    w.until("frame preview", 30, |a| a.timelapse.t_shown().is_some());
    assert_eq!(w.app.timelapse.t_shown(), Some((300, 200)));
    let (mh, mw, n) = w.app.timelapse.t_mask();
    assert_eq!((mh, mw, n), (427, 640, 0));
    // Paint sky at the top, then take a bit back as foreground.
    w.app.timelapse.t_paint(150.0, 20.0, true);
    let (_, _, sky) = w.app.timelapse.t_mask();
    assert!(sky > 1000, "painted {sky}");
    w.app.timelapse.t_paint(150.0, 20.0, false);
    assert_eq!(w.app.timelapse.t_mask().2, 0);
    // Looks per region are kept apart; the frame shows the look.
    w.app.timelapse.t_paint(150.0, 20.0, true);
    w.app.timelapse.t_look(1).exposure = -0.5;
    assert_eq!(w.app.timelapse.t_look(2).exposure, 0.0);
    w.until("look preview", 30, |a| a.timelapse.t_look_shown());

    // Make an animated GIF from the three frames.
    let out = pj(&d, "t.gif");
    {
        let s = w.app.timelapse.t_settings();
        s.format = panostitch::timelapse::Format::Gif;
        s.resolution = panostitch::timelapse::Resolution::Hd;
        s.out = out.clone();
    }
    w.app.timelapse.t_make();
    assert!(w.app.timelapse.t_running(), "{}", w.app.timelapse.t_status());
    assert!(w.app.close_reasons().iter().any(|r| r.contains("video")), "{:?}", w.app.close_reasons());
    w.until("video", 60, |a| !a.timelapse.t_running());
    let rep = w.app.timelapse.t_report().expect("report").clone();
    assert!(rep.ok && rep.title == "Video made", "{rep:?} / {}", w.app.timelapse.t_status());
    let row = |k: &str| rep.rows.iter().find(|r| r.0 == k).map(|r| r.1.clone()).unwrap_or_default();
    assert_eq!(row("Frames"), "3");
    assert!(row("Video").starts_with("300 × 168 px, 25 fps"), "{}", row("Video"));
    assert!(row("File").starts_with("t.gif ("), "{}", row("File"));
    assert!(std::path::Path::new(&out).exists());
    for _ in 0..3 {
        w.frame();
    }

    // Save the project; a fresh window opened with it has the same frames, mask and look.
    assert!(w.app.close_reasons().iter().any(|r| r.contains("Timelapse")), "{:?}", w.app.close_reasons());
    let proj = pj(&d, "night.tlproj");
    w.app.timelapse.save_project(&pj(&d, "night"));
    assert!(std::path::Path::new(&proj).exists(), "{}", w.app.timelapse.t_status());
    assert!(!w.app.close_reasons().iter().any(|r| r.contains("Timelapse")));
    let sky = w.app.timelapse.t_mask().2;
    let mut w2 = Win::new(vec![proj.clone()]);
    w2.until("frame preview", 30, |a| a.timelapse.t_shown().is_some());
    assert_eq!(w2.app.timelapse.t_mask().2, sky);
    assert_eq!(w2.app.timelapse.t_look(1).exposure, -0.5);
    assert_eq!(w2.app.timelapse.t_settings().frames.len(), 3);
    assert_eq!(w2.app.timelapse.t_settings().format, panostitch::timelapse::Format::Gif);
    assert!(w2.app.close_reasons().is_empty(), "{:?}", w2.app.close_reasons());
    w2.app.timelapse.t_look(0).contrast = 0.2;
    assert!(w2.app.close_reasons().iter().any(|r| r.contains("Timelapse")));
    w2.frame();
}

#[test]
fn drop_remember_and_recent() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let night = pj(&d, "night");
    std::fs::create_dir(&night).unwrap();
    for k in 0..3 {
        panostitch::io::save_panorama(&pj(&night, &format!("f{k}.jpg")), &scene(120, 180, 40 + k)).unwrap();
    }
    std::fs::write(pj(&night, "notes.txt"), "not an image").unwrap();

    // Phone-style JPEG photos: the panorama is saved as JPEG unless chosen otherwise.
    let mut wp = Win::new(vec![]);
    assert_eq!(wp.app.stitch.t_auto_format(), "tif", "no photos yet");
    wp.app.drop_files(vec![night.clone()]);
    wp.idle("loading JPEGs");
    assert_eq!(wp.app.stitch.t_auto_format(), "jpg");

    // A folder dropped on the Timelapse tab adds its images (only the images).
    let mut w = Win::new(vec![]);
    w.app.show_timelapse();
    w.app.drop_files(vec![night.clone()]);
    assert_eq!(w.app.timelapse.t_settings().frames.len(), 3);
    w.until("frame preview", 30, |a| a.timelapse.t_shown().is_some());
    w.app.timelapse.t_settings().fps = 30;
    w.app.timelapse.t_settings().deflicker = panostitch::timelapse::Deflicker::Strong;
    w.app.timelapse.save_project(&pj(&d, "night"));
    let proj = pj(&d, "night.tlproj");
    assert!(panostitch::gui::recent_projects().contains(&proj), "{:?}", panostitch::gui::recent_projects());

    // A project dropped on another tab opens in its own tab.
    let mut w2 = Win::new(vec![]);
    w2.app.show_finish();
    w2.app.drop_files(vec![proj.clone()]);
    assert_eq!(w2.app.timelapse.t_settings().frames.len(), 3);
    assert_eq!(w2.app.timelapse.t_settings().fps, 30);
    w2.frame();

    // Settings are remembered for the next session, the frames are not.
    let mut t = w.app.stack.settings_table();
    t["sliders"].as_table_mut().unwrap().insert("gradient".into(), 25.0.into());
    w.app.stack.apply_settings(&t);
    let keep = dir.path().join("remembered");
    w.app.remember_in(&keep);
    let mut w3 = Win::new(vec![]);
    w3.app.restore_from(&keep);
    let s = w3.app.timelapse.t_settings();
    assert_eq!((s.fps, s.deflicker, s.frames.len()), (30, panostitch::timelapse::Deflicker::Strong, 0));
    assert_eq!(w3.app.stack.settings_table()["sliders"]["gradient"].as_float(), Some(25.0));
    assert_eq!(w3.app.stack.settings_table(), w.app.stack.settings_table());
    w3.frame();
}

#[test]
fn control_points_and_source_masks() {
    use panostitch::stitcher::{MaskDab, Model};
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let sc = scene(500, 1300, 5);
    let paths: Vec<String> = (0..3)
        .map(|k| {
            let p = pj(&d, &format!("cp{k}.png"));
            panostitch::io::save_panorama(&p, &sc.crop(0, 500, k * 400, k * 400 + 500)).unwrap();
            p
        })
        .collect();
    let mut w = Win::new(paths);
    w.idle("loading");
    w.app.stitch.t_set_model(Model::Translation);
    w.app.stitch.t_run_all();
    w.idle("run all");
    assert_eq!(w.app.stitch.t_pairs_ok(), 2, "{}", w.app.stitch.t_status());
    let before = w.app.stitch.t_offsets();
    let _ = before;
    // Frames 1 and 3 do not overlap, so matching never tried them: points placed
    // by hand (here as if frame 3 overlapped frame 1 by 100 px) make a pair of
    // their own, kept by the next run.
    let pts: Vec<([f64; 2], [f64; 2])> = vec![([450.0, 100.0], [50.0, 100.0]), ([480.0, 300.0], [80.0, 300.0]), ([460.0, 450.0], [60.0, 450.0])];
    w.app.stitch.t_control_points(0, 2, &pts);
    w.idle("control points");
    assert_eq!(w.app.stitch.t_manual_pairs(), vec![(0, 2, true, 3)], "{}", w.app.stitch.t_status());
    assert!(w.app.stitch.t_status().starts_with("Control points used for pair 1–3"), "{}", w.app.stitch.t_status());
    assert!(w.app.stitch.t_pair_results().iter().any(|r| r.0 == 0 && r.1 == 2 && r.5.contains("mean error 0.00 px")), "{:?}", w.app.stitch.t_pair_results());
    w.app.stitch.t_run_all();
    w.idle("run all again");
    assert_eq!(w.app.stitch.t_manual_pairs(), vec![(0, 2, true, 3)], "a new run dropped the pair placed by hand");
    // A source mask on frame 2, kept in the project with the pair placed by hand.
    let dab = MaskDab { x: 250.0, y: 250.0, r: 60.0, erase: false };
    w.app.stitch.t_paint_mask(1, &[dab]);
    w.idle("mask");
    assert!(w.app.stitch.t_pano_size().is_some(), "{}", w.app.stitch.t_status());
    let proj = w.app.stitch.save_project(&pj(&d, "cp")).unwrap();
    let mut w2 = Win::new(vec![proj]);
    w2.idle("open project");
    assert_eq!(w2.app.stitch.t_manual_pairs(), vec![(0, 2, true, 3)]);
    assert_eq!(w2.app.stitch.t_masks(), vec![vec![], vec![dab], vec![]]);
    // Undo takes the mask back.
    w.app.stitch.t_undo(false);
    w.idle("undo");
    assert!(w.app.stitch.t_masks()[1].is_empty(), "{}", w.app.stitch.t_status());
}

/// A night of a mono camera: lights of two filters, a master flat and a master
/// dark dropped as one folder are sorted into their groups and filters; Start
/// stacks each filter and combines them (HOO: SHO needs SII); a palette change
/// re-combines without stacking again; Post-processing combines the saved
/// filter stacks too.
#[test]
fn filters_in_stacking_and_post_processing() {
    use panostitch::io::fits::{write_fits_with, Card};
    use panostitch::stacker::channels::Filter;
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let mut all = Vec::new();
    for (k, img) in star_frames(8).into_iter().enumerate() {
        let (f, g) = if k < 4 { ("Ha", 1.0f32) } else { ("OIII", 0.4) };
        let grey = img.map(|c| {
            let l = c[1] * g;
            [l, l, l]
        });
        let p = pj(&d, &format!("light_{k:02}_300s.fits"));
        write_fits_with(&p, &grey, &[Card::text("IMAGETYP", "LIGHT", ""), Card::text("FILTER", f, ""), Card::num("EXPTIME", 300.0, "")]).unwrap();
        all.push(p);
    }
    let (h, w_) = (300, 420);
    let flat = pj(&d, "masterFlat_FILTER-Ha.fits");
    write_fits_with(&flat, &Img::filled(h, w_, [1.0; 3]), &[Card::text("IMAGETYP", "Master Flat", "")]).unwrap();
    let dark = pj(&d, "masterDark_300s.fits");
    write_fits_with(&dark, &Img::filled(h, w_, [0.0; 3]), &[Card::text("IMAGETYP", "Master Dark", ""), Card::num("EXPTIME", 300.0, "")]).unwrap();
    all.push(flat.clone());
    all.push(dark.clone());

    let mut w = Win::new(vec![]);
    w.app.show_stack(true);
    w.app.stack.t_add(0, all.clone());
    w.idle("base preview");
    let files = w.app.stack.t_files().clone();
    assert_eq!((files[0].len(), files[2].len(), files[4].len()), (8, 1, 1), "{}", w.app.stack.t_status());
    let c = w.app.stack.t_cfg();
    assert_eq!(c.filters.get(&all[0]), Some(&Filter::Ha));
    assert_eq!(c.filters.get(&all[7]), Some(&Filter::Oiii));
    assert_eq!(c.filters.get(&flat), Some(&Filter::Ha), "the flat's filter from its name");
    assert_eq!(c.filters.get(&dark), None, "darks serve every filter");
    c.sky.mode = panostitch::stacker::SkyMode::All;
    c.tone = panostitch::stacker::Tone::Stretch;
    c.bg_extraction.0 = true;
    c.bg_model = panostitch::stacker::BgModel::Rbf;
    let out = pj(&d, "nebula.fits");
    c.output = out.clone();
    w.app.stack.t_run(false);
    w.idle("start");
    let r = w.app.stack.t_result().unwrap_or_else(|| panic!("no result: {}", w.app.stack.t_status()));
    let al = r.channels.as_ref().expect("the filters combined");
    assert_eq!(al.channels.iter().map(|c| c.filter).collect::<Vec<_>>(), vec![Filter::Ha, Filter::Oiii]);
    assert_eq!(r.saved.len(), 3, "{:?}", r.saved);
    let stack_size = (al.channels[0].img.w, al.channels[0].img.h);
    assert_eq!(w.app.stack.t_cfg().combine.code, "HOO", "SHO needs SII: the palette became HOO");
    assert!(!w.app.stack.t_cfg().color_calibration, "no colour calibration for a narrowband palette");
    // Each filter's stack is saved mono (one plane).
    let ha = pj(&d, "nebula_Ha.fits");
    let kw = panostitch::io::keywords(&ha);
    assert_eq!(kw.get("NAXIS").map(|s| s.as_str()), Some("2"), "{kw:?}");
    w.until("post-processing", 60, |a| a.stack.t_post_ready());
    // The RBF samples (of the reference filter) are there to show.
    let samples = w.app.stack.t_samples();
    assert!(samples.len() > 8 && samples.iter().all(|s| (0.0..=1.0).contains(&s.0) && (0.0..=1.0).contains(&s.1)), "{} samples", samples.len());
    // A stronger OIII: re-combined live, no new run.
    w.app.stack.t_cfg().combine.strength[Filter::Oiii.index()] = 3.0;
    w.until("re-combined", 60, |a| a.stack.t_post_ready());
    assert!(!w.app.stack.t_status().starts_with("Error"), "{}", w.app.stack.t_status());

    // Post-processing: Combine channels from the saved filter stacks.
    w.app.show_finish();
    let oiii = pj(&d, "nebula_OIII.fits");
    w.app.finish.t_combine(vec![(ha.clone(), Filter::Ha), (oiii, Filter::Oiii)]);
    w.idle("combine channels");
    w.idle("preview");
    let size = w.app.finish.t_image_size().unwrap_or_else(|| panic!("nothing opened: {}", w.app.finish.t_status()));
    // Aligned again (a fraction of a pixel): a few pixels more of the edges go.
    assert!(size.0 <= stack_size.0 && size.0 + 12 >= stack_size.0 && size.1 <= stack_size.1 && size.1 + 12 >= stack_size.1, "{size:?} of {stack_size:?}");
    assert_eq!(w.app.finish.t_combine_cfg().code, "HOO");
    // Another palette re-combines and keeps the image open.
    w.app.finish.t_combine_cfg().code = "OHH".into();
    w.app.finish.t_recombine();
    w.idle("re-combine");
    assert!(w.app.finish.t_image_size().is_some(), "{}", w.app.finish.t_status());
}

/// A picture saved in Post-processing keeps the opened file's colour space:
/// an Adobe RGB stack stays Adobe RGB, a phone's Display P3 stays Display P3
/// (they were relabelled sRGB). Camera data goes along, the GPS position only
/// when chosen.
#[test]
fn post_processing_keeps_colour_space_and_leaves_out_gps() {
    use panostitch::io::{self, meta::Entry, Exif, Icc, Meta, Profile};
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let img = scene(120, 180, 3);
    let mut w = Win::new(vec![]);
    w.app.show_finish();
    let mut round = |src: &str, out: &str| -> String {
        w.app.finish.open(src);
        w.idle("open");
        w.idle("preview");
        w.app.finish.t_set_out(out);
        w.app.finish.t_save();
        w.idle("save");
        assert!(w.app.finish.t_status().starts_with("Saved"), "{}", w.app.finish.t_status());
        out.to_string()
    };

    // A stack saved in Adobe RGB, used in Post-processing.
    let src = pj(&d, "stack.tif");
    let cfg = panostitch::stacker::StackConfig { color_space: panostitch::stacker::ColorSpace::AdobeRgb, ..Default::default() };
    cfg.save(&src, &img, &img).unwrap();
    assert_eq!(Icc::read(&src), Icc::Own(Profile::AdobeRgb));
    for ext in ["tif", "jpg", "png"] {
        let out = round(&src, &pj(&d, &format!("final.{ext}")));
        assert_eq!(Icc::read(&out), Icc::Own(Profile::AdobeRgb), "{ext}");
    }

    // A phone photo in another colour space, with its GPS position.
    let mut p3 = Profile::LinearSrgb.icc();
    let at = p3.windows(11).position(|b| b == b"Linear sRGB").unwrap();
    p3[at..at + 11].copy_from_slice(b"Display P3 ");
    let mut x = Exif::default();
    x.ifd0.push(Entry::ascii(0x0110, "iPhone 15 Pro"));
    x.gps.push(Entry::ascii(0x0001, "N"));
    x.gps.push(Entry { tag: 0x0002, typ: 5, count: 3, data: [49u32, 1, 35, 1, 1234, 100].iter().flat_map(|v| v.to_le_bytes()).collect() });
    let phone = pj(&d, "phone.jpg");
    io::save_image_with(&phone, &img, 92, &Meta::with(Icc::Copied(p3.clone()), Some(x))).unwrap();
    assert_eq!(Icc::read(&phone), Icc::Copied(p3.clone()));
    assert!(!Exif::read(&phone).unwrap().gps.is_empty());
    assert!(panostitch::gui::keep_exif() && !panostitch::gui::keep_gps(), "camera data on, GPS off unless chosen");
    let out = round(&phone, &pj(&d, "shared.jpg"));
    assert_eq!(Icc::read(&out), Icc::Copied(p3), "the phone's profile, as it was");
    let back = Exif::read(&out).expect("camera data");
    assert_eq!(back.get(0x0110).and_then(|e| e.text()).as_deref(), Some("iPhone 15 Pro"));
    assert!(back.gps.is_empty(), "the GPS position went along without being chosen");
}

/// Red night turns everything drawn in a frame red by its brightness: a
/// colour written into the code (a mark, a warning) and the text too.
#[test]
fn red_night_reddens_the_whole_frame() {
    use egui::{epaint::Shape, Color32, Pos2, Rect};
    use panostitch::gui::{night_red, redden_frame};
    // Brightness kept, only red (and a trace of green) left.
    let c = night_red(Color32::from_rgb(20, 185, 210));
    assert!(c.r() > 120 && c.g() < 15 && c.b() == 0, "{c:?}");
    assert_eq!(night_red(Color32::BLACK), Color32::from_rgb(0, 0, 0));
    let ctx = egui::Context::default();
    let out = ctx.run_ui(egui::RawInput::default(), |ui| {
        let p = ui.ctx().layer_painter(egui::LayerId::background());
        p.rect_filled(Rect::from_min_size(Pos2::new(10.0, 10.0), egui::vec2(20.0, 20.0)), 0.0, Color32::from_rgb(0, 200, 255));
        p.text(Pos2::new(50.0, 50.0), egui::Align2::LEFT_TOP, "Warning", egui::FontId::proportional(14.0), Color32::from_rgb(255, 140, 0));
        redden_frame(ui.ctx());
    });
    let (mut rects, mut texts) = (0, 0);
    for cs in &out.shapes {
        match &cs.shape {
            Shape::Rect(r) if r.fill.a() > 0 && r.fill != Color32::TRANSPARENT => {
                if r.rect.min == Pos2::new(10.0, 10.0) {
                    assert!(r.fill.g() < 15 && r.fill.b() == 0 && r.fill.r() > 100, "the rectangle is red: {:?}", r.fill);
                    rects += 1;
                }
            }
            Shape::Text(t) => {
                for row in &t.galley.rows {
                    for v in &row.row.visuals.mesh.vertices {
                        assert!(v.color.b() == 0 && v.color.g() <= v.color.r() / 10 + 1, "the text is red: {:?}", v.color);
                    }
                }
                texts += 1;
            }
            _ => {}
        }
    }
    assert_eq!((rects, texts), (1, 1));
}

/// The reference photo's zigzag outline: teeth on alternate sides of the line,
/// a step apart, ending at its last point.
#[test]
fn zigzag_outline_alternates_sides() {
    use egui::pos2;
    let z = panostitch::gui::stitch::zigzag(&[pos2(0.0, 0.0), pos2(20.0, 0.0), pos2(20.0, 20.0)], 5.0, 3.0);
    assert_eq!(z.len(), 9, "{z:?}");
    assert!(z[0].y.abs() == 3.0 && z[1].y == -z[0].y && (z[1].x - z[0].x - 5.0).abs() < 1e-4, "{z:?}");
    assert!(z[4..8].iter().all(|q| (q.x - 20.0).abs() == 3.0), "the second side: {z:?}");
    assert_eq!(*z.last().unwrap(), pos2(20.0, 20.0));
}

/// A project keeps the matched pairs exactly, hand-placed ones among them, in a
/// small file. One of v0.5 or older, with every point as text, opens the same;
/// one of a newer version, or damaged, is refused and the open photos stay.
#[test]
fn projects_keep_the_matches_in_a_small_file() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let sc = scene(500, 1700, 5);
    let paths: Vec<String> = (0..4)
        .map(|k| {
            let p = pj(&d, &format!("pp{k}.png"));
            panostitch::io::save_panorama(&p, &sc.crop(0, 500, k * 400, k * 400 + 500)).unwrap();
            p
        })
        .collect();
    let mut w = Win::new(paths);
    w.idle("loading");
    w.app.stitch.t_run_all();
    w.idle("run all");
    // By hand between two other pairs of the list: its place is kept.
    let pts = vec![([450.25, 100.5], [50.125, 100.0]), ([480.0, 300.0], [80.0, 300.0]), ([460.0, 450.0], [60.0, 450.0])];
    w.app.stitch.t_control_points(1, 2, &pts);
    w.idle("control points");
    let all = |w: &Win| w.app.stitch.t_pair_results().into_iter().enumerate().map(|(k, r)| (r, w.app.stitch.t_pair_points(k))).collect::<Vec<_>>();
    let want = all(&w);
    assert!(want.len() > 3 && want[0].0.3 > 50, "{:?}", w.app.stitch.t_pair_results());
    let new = w.app.stitch.save_project(&pj(&d, "new")).unwrap();
    let text = std::fs::read_to_string(&new).unwrap();

    // The same project as v0.5 wrote it.
    let mut t: toml::Table = text.parse().unwrap();
    t.remove("matches");
    t.insert("version".into(), 1.into());
    let hand = t["pairs"].as_array().unwrap().clone();
    assert_eq!(hand.len(), 1, "only the pair placed by hand is text");
    let nums = |v: Vec<f64>| toml::Value::Array(v.into_iter().map(toml::Value::from).collect());
    let pairs = want.iter().map(|(r, (p1, p2, inl))| {
        let mut q = hand[0].as_table().unwrap().clone();
        q.remove("at");
        q.insert("a".into(), (r.0 as i64 + 1).into());
        q.insert("b".into(), (r.1 as i64 + 1).into());
        q.insert("accepted".into(), r.2.into());
        q.insert("listed".into(), r.2.into());
        q.insert("manual".into(), ((r.0, r.1) == (1, 2)).into());
        q.insert("message".into(), r.5.clone().into());
        q.insert("inliers".into(), toml::Value::Array(inl.iter().map(|&k| (k as i64 + 1).into()).collect()));
        for (k, v) in [("x1", p1.iter().map(|p| p[0]).collect()), ("y1", p1.iter().map(|p| p[1]).collect()), ("x2", p2.iter().map(|p| p[0]).collect()), ("y2", p2.iter().map(|p| p[1]).collect::<Vec<f64>>())] {
            q.insert(k.into(), nums(v));
        }
        toml::Value::Table(q)
    });
    t.insert("pairs".into(), toml::Value::Array(pairs.collect()));
    let old = pj(&d, "old.panoproj");
    std::fs::write(&old, toml::to_string(&t).unwrap()).unwrap();
    assert!(text.len() * 2 < std::fs::metadata(&old).unwrap().len() as usize, "{} bytes, as text {}", text.len(), std::fs::metadata(&old).unwrap().len());

    for p in [&new, &old] {
        let mut w2 = Win::new(vec![p.clone()]);
        w2.idle("open project");
        assert!(w2.app.stitch.t_status().starts_with("Opened"), "{}", w2.app.stitch.t_status());
        for (a, b) in all(&w2).iter().zip(&want) {
            assert_eq!(a.0 .0..=a.0 .1, b.0 .0..=b.0 .1, "{p}: another order");
            // A failed pair that is not listed keeps its message only.
            if b.0 .2 || p == &old {
                assert_eq!(a, b, "{p}");
            } else {
                assert_eq!(a.0 .5, b.0 .5, "{p}");
            }
        }
        assert_eq!(all(&w2).len(), want.len());
        assert_eq!(w2.app.stitch.t_manual_pairs(), vec![(1, 2, true, 3)]);
    }

    // Refused, and what is open stays.
    let newer = text.replace("version = 2", "version = 3");
    let packed = text.find("packed = ").unwrap() + 60;
    let damaged = format!("{}{}{}", &text[..packed], if &text[packed..packed + 1] == "A" { "B" } else { "A" }, &text[packed + 1..]);
    for (t, why) in [(newer, "newer version"), (damaged, "damaged")] {
        let p = pj(&d, "bad.ppr");
        std::fs::write(&p, t).unwrap();
        w.app.stitch.open_project(&p);
        w.idle("refused");
        assert!(w.app.stitch.t_status().contains(why), "{}", w.app.stitch.t_status());
        assert_eq!(all(&w), want);
    }
}
