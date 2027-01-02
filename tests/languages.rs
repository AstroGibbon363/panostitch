//! What the program does must not depend on the language it speaks: the same
//! work in every language, through the window.
//! (A test binary of its own: switching the language is global.)

use panostitch::gui::i18n::{self, Lang};
use panostitch::gui::App;
use panostitch::image::{blur, Img};
use panostitch::io;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::time::{Duration, Instant};

fn frame(ctx: &egui::Context, app: &mut App, t0: Instant) {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1700.0, 1000.0))), time: Some(t0.elapsed().as_secs_f64()), ..Default::default() };
    let mut out = ctx.run_ui(input, |ui| app.frame(ui));
    out.textures_delta.clear();
}

fn idle(ctx: &egui::Context, app: &mut App, t0: Instant) {
    for _ in 0..3 {
        frame(ctx, app, t0);
    }
    let t = Instant::now();
    while app.busy() {
        frame(ctx, app, t0);
        assert!(t.elapsed() < Duration::from_secs(120), "timed out: {}", app.stitch.t_status());
        std::thread::sleep(Duration::from_millis(20));
    }
    for _ in 0..3 {
        frame(ctx, app, t0);
    }
}

/// Saving a panorama gives a report and hands the file to Post-processing in
/// every language (#15: only in English did it, the program looked for "Saved" in
/// its own message).
#[test]
fn saving_works_in_every_language() {
    let dir = tempfile::tempdir().unwrap();
    std::env::set_var("PANOSTITCH_CONFIG", dir.path());
    std::env::set_var("PANOSTITCH_LANG", "en");
    let mut r = ChaCha8Rng::seed_from_u64(5);
    let sc = blur(&Img::from_vec(500, 900, (0..500 * 900).map(|_| [r.gen(), r.gen(), r.gen()]).collect()), 2.0);
    let paths: Vec<String> = (0..2)
        .map(|k| {
            let p = dir.path().join(format!("frame{k}.png")).to_string_lossy().to_string();
            io::save_image(&p, &sc.crop(0, 500, k * 400, k * 400 + 500), 95).unwrap();
            p
        })
        .collect();
    let mut wrong = vec![];
    for l in Lang::ALL {
        let ctx = egui::Context::default();
        let mut app = App::with_context(&ctx, paths.clone());
        i18n::set_lang(l);
        let t0 = Instant::now();
        idle(&ctx, &mut app, t0);
        app.stitch.t_run_all();
        idle(&ctx, &mut app, t0);
        assert_eq!(app.stitch.t_pairs_ok(), 1, "{l:?}: {}", app.stitch.t_status());
        let out = dir.path().join(format!("pano_{l:?}.tif")).to_string_lossy().to_string();
        app.stitch.t_save_post(&out);
        idle(&ctx, &mut app, t0);
        assert!(std::path::Path::new(&out).is_file(), "{l:?}: {}", app.stitch.t_status());
        let report = app.stitch.t_report().map(|r| format!("{r:?}"));
        let (w, h) = io::load_plain(&out).map(|i| (i.w, i.h)).unwrap();
        if !report.as_ref().is_some_and(|r| r.contains(&format!("{w}×{h} px"))) {
            wrong.push(format!("{l:?}: no report with the size: {report:?}"));
        }
        if app.stitch.t_last_saved() != Some(out.as_str()) {
            wrong.push(format!("{l:?}: last saved {:?}", app.stitch.t_last_saved()));
        }
        if app.finish.t_path() != Some(out.as_str()) {
            wrong.push(format!("{l:?}: not opened in Post-processing"));
        }
    }
    i18n::set_lang(Lang::En);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
