//! The window driven by real mouse events, as a user would: tests that call the
//! tabs' functions directly passed while the controls did nothing (issue #2: a
//! bare slider passed while no slider in the window reset). Controls are found
//! through egui's accessibility tree, by role and label.

use egui::accesskit::{Node, NodeId, Role};
use panostitch::gui::App;
use panostitch::image::{blur, Img};
use panostitch::stitcher::Projection;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::time::{Duration, Instant};

struct W {
    ctx: egui::Context,
    app: App,
    t: f64,
    nodes: Vec<(NodeId, Node)>,
}

/// A file dropped from a file manager.
#[derive(Debug)]
struct Dropped(std::path::PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// One temporary settings folder for all tests (they run in parallel), so they
/// never read or change the user's; the window in English.
fn test_config() {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("PANOSTITCH_CONFIG", d.path());
        std::env::set_var("PANOSTITCH_LANG", "en");
        d
    });
}

fn rect_of(n: &Node) -> Option<egui::Rect> {
    let b = n.bounds()?;
    Some(egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32)))
}

impl W {
    fn new(paths: Vec<String>) -> Self {
        test_config();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let app = App::with_context(&ctx, paths);
        let mut w = Self { ctx, app, t: 0.0, nodes: vec![] };
        w.frames(3);
        w
    }
    fn frame(&mut self, events: Vec<egui::Event>, dt: f64) {
        self.frame_with(egui::RawInput { events, ..Default::default() }, dt);
    }
    fn frame_with(&mut self, input: egui::RawInput, dt: f64) {
        self.t += dt;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1700.0, 1000.0))), time: Some(self.t), ..input };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
        if let Some(u) = out.platform_output.accesskit_update {
            self.nodes = u.nodes;
        }
    }
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(vec![], 0.1);
        }
    }
    /// Run frames (in real time, for the background work) until nothing is busy.
    fn idle(&mut self, what: &str) {
        self.frames(3);
        let t = Instant::now();
        while self.app.busy() {
            assert!(t.elapsed() < Duration::from_secs(120), "timed out waiting for {what}: busy {:?}; {:?}", [self.app.stitch.busy(), self.app.stack.busy(), self.app.finish.busy(), self.app.timelapse.busy()], [self.app.stitch.t_status(), self.app.stack.t_status(), self.app.finish.t_status(), self.app.timelapse.t_status()]);
            std::thread::sleep(Duration::from_millis(20));
            self.frame(vec![], 0.02);
        }
        self.frames(3);
    }
    fn press(&mut self, at: egui::Pos2, button: egui::PointerButton, down: bool, dt: f64) {
        self.frame(vec![egui::Event::PointerButton { pos: at, button, pressed: down, modifiers: Default::default() }], dt);
    }
    fn click(&mut self, at: egui::Pos2) {
        self.frame(vec![egui::Event::PointerMoved(at)], 1.0);
        self.press(at, egui::PointerButton::Primary, true, 0.05);
        self.press(at, egui::PointerButton::Primary, false, 0.05);
        self.frames(2);
    }
    fn find_button(&self, label: &str) -> Option<egui::Rect> {
        self.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(label)).and_then(|(_, n)| rect_of(n))
    }
    /// Click the button labelled `label`, scrolling its panel with the mouse
    /// wheel first if it is below or above the window, as a user would.
    fn button(&mut self, label: &str) {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1700.0, 1000.0)).shrink(4.0);
        for _ in 0..40 {
            let r = self.find_button(label).unwrap_or_else(|| panic!("no button {label:?}; buttons: {:?}", self.nodes.iter().filter(|(_, n)| n.role() == Role::Button).filter_map(|(_, n)| n.label()).collect::<Vec<_>>()));
            if screen.contains_rect(r) {
                return self.click(r.center());
            }
            let at = egui::pos2(r.center().x, 500.0);
            let dy = if r.bottom() > screen.bottom() { -120.0 } else { 120.0 };
            self.frame(vec![egui::Event::PointerMoved(at), egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, dy), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Default::default() }], 0.05);
            self.frames(3);
        }
        panic!("button {label:?} never scrolled into the window");
    }
    /// Click the check box labelled `label`; returns whether it is ticked after.
    fn checkbox(&mut self, label: &str) -> bool {
        let r = self.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(label)).and_then(|(_, n)| rect_of(n));
        let r = r.unwrap_or_else(|| panic!("no check box {label:?}:\n{}", self.dump()));
        self.click(r.center());
        let n = self.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(label)).expect("check box gone");
        n.1.toggled() == Some(egui::accesskit::Toggled::True)
    }
    /// Open the collapsed section titled `label` (a click on its header).
    fn section(&mut self, label: &str) {
        let n = self.nodes.iter().find(|(_, n)| n.role() == Role::DisclosureTriangle && n.label() == Some(label)).map(|(_, n)| (rect_of(n), n.is_expanded()));
        let (r, open) = n.unwrap_or_else(|| panic!("no section {label:?}"));
        if open != Some(true) {
            self.click(r.expect("section shown").center());
        }
    }
    /// Drop files on the window, as from a file manager.
    fn drop_files(&mut self, paths: &[String]) {
        let dropped_files = paths.iter().map(|p| std::sync::Arc::new(Dropped(p.into())) as egui::DroppedFileHandle).collect();
        self.frame_with(egui::RawInput { dropped_files, ..Default::default() }, 0.1);
    }
    /// Every control shown (role, label, value), for a failing assertion or a probe.
    fn dump(&self) -> String {
        let mut out = String::new();
        for (_, n) in &self.nodes {
            if matches!(n.role(), Role::Button | Role::CheckBox | Role::RadioButton | Role::Slider | Role::SpinButton | Role::ComboBox | Role::TextInput | Role::Tab | Role::Link) {
                out += &format!("{:?} {:?} v={:?} t={:?} {:?} sel={:?} dis={}\n", n.role(), n.label(), n.numeric_value(), n.toggled(), n.value(), n.is_selected(), n.is_disabled());
            }
        }
        out
    }
    /// Open the combo box showing `shown` and click the choice starting with `choice`.
    fn combo(&mut self, shown: &str, choice: &str) {
        let r = self.nodes.iter().find(|(_, n)| n.role() == Role::ComboBox && n.value() == Some(shown)).and_then(|(_, n)| rect_of(n));
        let r = r.unwrap_or_else(|| panic!("no combo box showing {shown:?}; shown:\n{}", self.dump()));
        self.click(r.center());
        let o = self.nodes.iter().find(|(_, n)| n.role() != Role::ComboBox && n.label().is_some_and(|l| l.trim_start().starts_with(choice))).and_then(|(_, n)| rect_of(n));
        let o = o.unwrap_or_else(|| panic!("no choice {choice:?} in {shown:?}; shown:\n{}", self.dump()));
        self.click(o.center());
    }
    fn sliders(&self) -> Vec<(NodeId, egui::Rect, f64)> {
        self.nodes.iter().filter(|(_, n)| n.role() == Role::Slider).filter_map(|(id, n)| Some((*id, rect_of(n)?, n.numeric_value()?))).collect()
    }
    fn value(&self, id: NodeId) -> Option<f64> {
        self.nodes.iter().find(|(i, _)| *i == id).and_then(|(_, n)| n.numeric_value())
    }
    /// Double-click every slider shown at two places of its rail, 0.4 s apart (a
    /// Mac's pace): both land on the same value, the default, not where it was
    /// clicked. `fresh`: the values shown are the defaults. Returns the count.
    fn double_click_sliders(&mut self, what: &str, fresh: bool) -> usize {
        let sl = self.sliders();
        let mut bad = vec![];
        for &(id, r, v0) in &sl {
            let mut got = vec![];
            for f in [0.3, 0.7] {
                let at = egui::pos2(r.left() + f * r.width(), r.center().y);
                self.frame(vec![egui::Event::PointerMoved(at)], 1.0);
                for _ in 0..2 {
                    self.press(at, egui::PointerButton::Primary, true, 0.35);
                    self.press(at, egui::PointerButton::Primary, false, 0.05);
                }
                self.frames(1);
                got.push(self.value(id));
            }
            if got[0] != got[1] || (fresh && got[0] != Some(v0)) {
                bad.push((r, v0, got));
            }
        }
        assert!(bad.is_empty(), "{what}: sliders not reset by a double-click (rect, shown first, after two double-clicks): {bad:?}");
        sl.len()
    }
}

/// Issue #2: every slider of every tab goes back to its default on a double-click.
#[test]
fn every_slider_resets_on_double_click() {
    let mut w = W::new(vec![]);
    for tab in 0..4 {
        match tab {
            1 => w.app.show_stack(true),
            2 => w.app.show_finish(),
            3 => w.app.show_timelapse(),
            _ => {}
        }
        w.frames(5);
        let n = w.double_click_sliders(&format!("tab {tab}"), true);
        assert!(tab == 1 || n > 1, "tab {tab}: no sliders found");
    }
}

fn scene(h: usize, w: usize, seed: u64) -> Img {
    let mut r = ChaCha8Rng::seed_from_u64(seed);
    blur(&Img::from_vec(h, w, (0..h * w).map(|_| [r.gen(), r.gen(), r.gen()]).collect()), 2.0)
}

/// Issue #4 by clicks on the preview: ✎ Horizon by hand with 2 points levels a
/// sloping line, ⊙ Centre a point turns the view to the point. Then ◌ Vignetting
/// (#3) and ◧ Fill empty areas by their buttons, and the sliders shown with a
/// panorama loaded reset too.
#[test]
fn horizon_and_centre_by_clicks() {
    let dir = tempfile::tempdir().unwrap();
    let sc = scene(500, 1300, 5);
    let paths: Vec<String> = (0..3)
        .map(|k| {
            let p = dir.path().join(format!("frame{k}.png")).to_string_lossy().to_string();
            panostitch::io::save_panorama(&p, &sc.crop(0, 500, k * 400, k * 400 + 500)).unwrap();
            p
        })
        .collect();
    let mut w = W::new(paths);
    w.idle("loading");
    w.app.stitch.t_run_all();
    w.idle("run all");
    w.app.stitch.t_set_projection(Projection::Cylindrical);
    w.idle("cylindrical");
    assert!(w.app.stitch.t_to_screen(0.0, 0.0).is_some(), "panorama not shown; {}", w.app.stitch.t_status());

    // Two points on a line sloping down to the right: the roll turns it back.
    let (b, _) = w.app.stitch.t_preview_box().unwrap();
    let (u0, u1, vm) = (b.0 + 0.2 * (b.1 - b.0), b.0 + 0.8 * (b.1 - b.0), (b.2 + b.3) / 2.0);
    let slope = 0.05;
    let before = w.app.stitch.t_angles();
    w.button("✎ Horizon by hand");
    for u in [u0, u1] {
        let at = w.app.stitch.t_to_screen(u, vm + slope * (u - (u0 + u1) / 2.0)).unwrap();
        w.click(at);
    }
    w.button("✔ Level horizon");
    w.idle("level by hand");
    let after = w.app.stitch.t_angles();
    assert!(w.app.stitch.t_status().starts_with("Horizon levelled"), "{}", w.app.stitch.t_status());
    assert!((after.2 - before.2 + slope.atan().to_degrees()).abs() < 0.3, "roll {} → {} for a slope of {:.2}°", before.2, after.2, slope.atan().to_degrees());

    // Centre a point to the right of the middle: the view turns right (yaw), roll stays.
    w.button("⊙ Centre a point");
    let at = w.app.stitch.t_to_screen(u1, (b.2 + b.3) / 2.0).unwrap();
    w.click(at);
    w.idle("centred");
    let (yaw, _, roll) = w.app.stitch.t_angles();
    assert!(w.app.stitch.t_status().starts_with("Centred"), "{}", w.app.stitch.t_status());
    assert!(yaw != after.0, "yaw stays {yaw}");
    assert_eq!(roll, after.2, "roll stays");

    // ◌ Vignetting measured in the overlaps (#3), by a click.
    w.button("◌ Vignetting");
    w.idle("vignetting");
    let st = w.app.stitch.t_status().to_string();
    assert!(w.app.stitch.t_vignette() != [0.0; 3] || st.contains("not measured"), "{st}");
    // Gradients per photo: off by a click (the preview without them), on again.
    assert!(!w.checkbox("Gradients per photo"), "on by default: one click turns it off");
    w.idle("gradients off");
    assert!(w.checkbox("Gradients per photo"));
    w.idle("gradients on");
    assert!(!w.app.stitch.t_status().starts_with("Error"), "{}", w.app.stitch.t_status());
    // ◧ Fill empty areas (auto-complete) on, the preview made again with it.
    w.button("◧ Fill empty areas");
    w.idle("fill");
    assert!(w.app.stitch.t_autofill(), "{}", w.app.stitch.t_status());
    assert!(w.app.stitch.t_pano_size().is_some() && !w.app.stitch.t_status().starts_with("Error"), "{}", w.app.stitch.t_status());

    // Every slider shown with the panorama (projection, vignetting, exposure …).
    let n = w.double_click_sliders("stitch tab with a panorama", false);
    assert!(n > 10, "{n} sliders");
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

/// Mono FITS lights of three filters (SII faint), a flat for Ha and a dark, in `d`.
fn narrowband_set(d: &std::path::Path) -> Vec<String> {
    use panostitch::io::fits::{write_fits_with, Card};
    let pj = |n: &str| d.join(n).to_string_lossy().to_string();
    let mut all = Vec::new();
    for (k, img) in star_frames(9).into_iter().enumerate() {
        let (f, g) = [("Ha", 1.0f32), ("OIII", 0.4), ("SII", 0.15)][k / 3];
        let grey = img.map(|c| {
            let l = c[1] * g;
            [l, l, l]
        });
        let p = pj(&format!("light_{k:02}_300s.fits"));
        write_fits_with(&p, &grey, &[Card::text("IMAGETYP", "LIGHT", ""), Card::text("FILTER", f, ""), Card::num("EXPTIME", 300.0, "")]).unwrap();
        all.push(p);
    }
    let flat = pj("masterFlat_FILTER-Ha.fits");
    write_fits_with(&flat, &Img::filled(300, 420, [1.0; 3]), &[Card::text("IMAGETYP", "Master Flat", "")]).unwrap();
    let dark = pj("masterDark_300s.fits");
    write_fits_with(&dark, &Img::filled(300, 420, [0.0; 3]), &[Card::text("IMAGETYP", "Master Dark", ""), Card::num("EXPTIME", 300.0, "")]).unwrap();
    all.push(flat);
    all.push(dark);
    all
}

/// Narrowband in Star stacking by clicks: files dropped on the window, the
/// Narrowband preset, ▶ Start, another palette (re-combined without a new run),
/// every slider's double-click, and the result opened in Post-processing.
#[test]
fn narrowband_stacking_by_clicks() {
    use panostitch::stacker::channels::Filter;
    let dir = tempfile::tempdir().unwrap();
    let files = narrowband_set(dir.path());
    let mut w = W::new(vec![]);
    w.app.show_stack(true);
    w.frames(3);
    w.drop_files(&files);
    w.idle("loading");
    let n: Vec<usize> = w.app.stack.t_files().iter().map(|f| f.len()).collect();
    assert_eq!((n[0], n[2], n[4]), (9, 1, 1), "lights, flats, darks: {n:?}; {}", w.app.stack.t_status());

    w.combo("choose…", "Narrowband / mono (telescope)");
    assert!(w.app.stack.t_status().starts_with("Preset"), "{}", w.app.stack.t_status());
    // Where to save: the path is typed in the real window.
    w.app.stack.t_cfg().output = dir.path().join("nebula.fits").to_string_lossy().to_string();
    w.frames(2);
    w.button("▶ Start");
    w.idle("stacking");
    let r = w.app.stack.t_result().unwrap_or_else(|| panic!("no result: {}", w.app.stack.t_status()));
    let chans: Vec<Filter> = r.channels.as_ref().expect("the filters combined").channels.iter().map(|c| c.filter).collect();
    assert_eq!(chans, vec![Filter::Ha, Filter::Oiii, Filter::Sii]);
    let t = Instant::now();
    while !w.app.stack.t_post_ready() {
        assert!(t.elapsed() < Duration::from_secs(60), "post-processing: {}", w.app.stack.t_status());
        std::thread::sleep(Duration::from_millis(20));
        w.frame(vec![], 0.02);
    }
    w.frames(3);
    assert_eq!(w.app.stack.t_cfg().combine.code, "SHO");

    // Another palette: re-combined at once, no new run.
    w.combo("SHO", "HOO");
    w.idle("re-combine");
    let st = w.app.stack.t_status().to_string();
    assert_eq!(w.app.stack.t_cfg().combine.code, "HOO", "{st}");
    assert!(!w.app.stack.t_status().starts_with("Error"), "{}", w.app.stack.t_status());

    let n = w.double_click_sliders("stacking tab with a narrowband result", false);
    assert!(n >= 3, "{n} sliders:\n{}", w.dump());
    w.idle("after the sliders");

    w.button("✎ Use in Post-processing");
    w.idle("post-processing");
    assert!(w.app.finish.t_loaded().is_some(), "nothing opened: {}", w.app.finish.t_status());

    // Combine channels: the three filter stacks (picked in a file dialog in
    // the window), the section opened by a click, another palette, the sliders.
    let st = |f: &str| dir.path().join(format!("nebula_{f}.fits")).to_string_lossy().to_string();
    w.app.finish.t_combine(vec![(st("Ha"), Filter::Ha), (st("OIII"), Filter::Oiii), (st("SII"), Filter::Sii)]);
    w.idle("combine");
    w.idle("preview");
    w.section("Combine channels");
    assert_eq!(w.app.finish.t_combine_cfg().code, "SHO");
    let before = w.sliders().len();
    w.combo("SHO", "HOO");
    w.idle("re-combine");
    w.idle("preview");
    let st2 = w.app.finish.t_status().to_string();
    assert_eq!(w.app.finish.t_combine_cfg().code, "HOO", "{st2}");
    assert!(w.app.finish.t_image_size().is_some(), "{}", w.app.finish.t_status());
    let n = w.double_click_sliders("post-processing with combine channels", false);
    assert!(n >= before.min(10), "{n} sliders");
    w.idle("after the sliders");
    assert!(!w.app.finish.t_status().starts_with("Error"), "{}", w.app.finish.t_status());
}

// The main steps of each tab by their controls (in v0.4 and v0.5 alike).

impl W {
    /// The value shown by the combo box showing one of `values`.
    fn combo_showing(&self, values: &[&str]) -> Option<String> {
        self.nodes.iter().filter(|(_, n)| n.role() == Role::ComboBox).find_map(|(_, n)| n.value().filter(|v| values.contains(v)).map(|v| v.to_string()))
    }
    /// Drag a slider's knob from `from` to `to` (shares of the rail), as a hand would.
    fn drag_slider(&mut self, r: egui::Rect, from: f32, to: f32) {
        let at = |f: f32| egui::pos2(r.left() + f * r.width(), r.center().y);
        self.frame(vec![egui::Event::PointerMoved(at(from))], 1.0);
        self.press(at(from), egui::PointerButton::Primary, true, 0.05);
        for k in 1..=8 {
            let f = from + (to - from) * k as f32 / 8.0;
            self.frame(vec![egui::Event::PointerMoved(at(f))], 0.03);
        }
        self.press(at(to), egui::PointerButton::Primary, false, 0.05);
        self.frames(2);
    }
}

fn shots(dir: &std::path::Path) -> Vec<String> {
    let sc = scene(500, 1300, 5);
    (0..3)
        .map(|k| {
            let p = dir.join(format!("frame{k}.png")).to_string_lossy().to_string();
            panostitch::io::save_panorama(&p, &sc.crop(0, 500, k * 400, k * 400 + 500)).unwrap();
            p
        })
        .collect()
}

/// The Panorama tab by its buttons: photos dropped on the window, ▶ Run all
/// steps, another projection from its menu, Auto exposure, Even out, Auto crop
/// and Uncrop.
#[test]
fn panorama_steps_by_clicks() {
    let dir = tempfile::tempdir().unwrap();
    let mut w = W::new(vec![]);
    w.drop_files(&shots(dir.path()));
    w.idle("loading");
    assert_eq!(w.app.stitch.t_items(), 3, "{}", w.app.stitch.t_status());
    w.button("▶ Run all steps");
    w.idle("run all");
    assert_eq!(w.app.stitch.t_pairs_ok(), 2, "{}", w.app.stitch.t_status());
    let (pw, ph) = w.app.stitch.t_pano_size().expect("no panorama shown");

    let names: Vec<&str> = Projection::ALL.iter().map(|p| p.name()).collect();
    let shown = w.combo_showing(&names).unwrap_or_else(|| panic!("no projection menu:\n{}", w.dump()));
    let other = if shown == "spherical" { "cylindrical" } else { "spherical" };
    w.combo(&shown, other);
    w.idle("projection");
    assert_eq!(w.combo_showing(&names).as_deref(), Some(other), "the menu shows the projection chosen");
    assert!(w.app.stitch.t_pano_size().is_some(), "{}", w.app.stitch.t_status());

    for b in ["Auto exposure", "Even out"] {
        w.button(b);
        w.idle(b);
        assert!(!w.app.stitch.t_status().starts_with("Error"), "{b}: {}", w.app.stitch.t_status());
    }
    w.button("Auto crop");
    w.idle("auto crop");
    assert!(w.app.stitch.t_cropped(), "{}", w.app.stitch.t_status());
    let (cw, ch) = w.app.stitch.t_pano_size().unwrap();
    assert!(cw <= pw && ch <= ph, "cropped {cw}×{ch} from {pw}×{ph}");
    w.button("Uncrop");
    w.idle("uncrop");
    assert!(!w.app.stitch.t_cropped());
}

/// Star stacking by clicks: light frames dropped on the window, the Milky Way
/// preset from its menu, ▶ Start, every slider of the result, and ✎ Use in
/// Post-processing; there a slider dragged by hand changes the picture, a
/// quarter turn by its button turns it, and ↶ Undo turns it back.
#[test]
fn stacking_and_post_processing_by_clicks() {
    let dir = tempfile::tempdir().unwrap();
    let lights: Vec<String> = star_frames(6)
        .iter()
        .enumerate()
        .map(|(k, im)| {
            let p = dir.path().join(format!("light{k}.tif")).to_string_lossy().to_string();
            panostitch::io::save_panorama(&p, im).unwrap();
            p
        })
        .collect();
    let mut w = W::new(vec![]);
    w.app.show_stack(true);
    w.frames(3);
    w.drop_files(&lights);
    w.idle("loading");
    assert_eq!(w.app.stack.t_files()[0].len(), 6, "{}", w.app.stack.t_status());
    w.combo("choose…", "Milky Way landscape");
    assert!(w.app.stack.t_status().starts_with("Preset"), "{}", w.app.stack.t_status());
    let out = dir.path().join("night.tif").to_string_lossy().to_string();
    w.app.stack.t_cfg().output = out.clone(); // typed in the path box
    w.frames(2);
    w.button("▶ Start");
    w.idle("stacking");
    assert!(w.app.stack.t_result().is_some(), "{}", w.app.stack.t_status());
    assert!(std::path::Path::new(&out).exists(), "{out} not saved: {}", w.app.stack.t_status());
    let n = w.double_click_sliders("stacking result", false);
    assert!(n > 0);

    w.button("✎ Use in Post-processing");
    w.idle("to post-processing");
    let (lw, lh) = w.app.finish.t_loaded().unwrap_or_else(|| panic!("not opened: {}", w.app.finish.t_status()));
    // The first slider shown (from the top) dragged from its left to the right.
    let mut sl = w.sliders();
    sl.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    let (id, r, v0) = sl[0];
    w.drag_slider(r, 0.1, 0.9);
    let v1 = w.value(id).unwrap();
    assert!(v1 > v0, "slider at {r:?} not moved by a drag: {v0} → {v1}");
    w.idle("preview");
    assert!(w.app.finish.t_shown_current(), "the picture did not follow the slider");
    w.button("⟳ 90°");
    w.idle("turn");
    assert_eq!(w.app.finish.t_shown().map(|(a, b)| a > b), Some(lh > lw), "not turned");
    // Undo right away (the turn still settling into the undo history).
    w.button("↶ Undo");
    w.idle("undo");
    assert_eq!(w.app.finish.t_shown().map(|(a, b)| a > b), Some(lw > lh), "undo did not turn it back");
}

/// Timelapse by clicks: frames dropped on the window, Strong deflicker, play
/// forward then back, numbered images from the format menu, ▶ Make video.
#[test]
fn timelapse_by_clicks() {
    use panostitch::timelapse::{Deflicker, Format};
    let dir = tempfile::tempdir().unwrap();
    let frames: Vec<String> = star_frames(5)
        .iter()
        .enumerate()
        .map(|(k, im)| {
            let p = dir.path().join(format!("f{k:03}.png")).to_string_lossy().to_string();
            panostitch::io::save_panorama(&p, im).unwrap();
            p
        })
        .collect();
    let mut w = W::new(vec![]);
    w.app.show_timelapse();
    w.frames(3);
    w.drop_files(&frames);
    w.idle("loading");
    assert_eq!(w.app.timelapse.t_settings().frames.len(), 5, "{}", w.app.timelapse.t_status());
    w.button("Strong");
    assert_eq!(w.app.timelapse.t_settings().deflicker, Deflicker::Strong);
    assert!(w.checkbox("Play forward, then back"));
    assert!(w.app.timelapse.t_settings().bounce);
    w.combo("MP4 video (H.264)", "Numbered images");
    assert_eq!(w.app.timelapse.t_settings().format, Format::Sequence);
    let out = dir.path().join("night.png").to_string_lossy().to_string();
    w.app.timelapse.t_settings().out = out; // typed in the path box
    w.frames(2);
    w.button("▶ Make video");
    w.idle("making the video");
    let r = w.app.timelapse.t_report().unwrap_or_else(|| panic!("no report: {}", w.app.timelapse.t_status()));
    assert!(r.ok, "{}", w.app.timelapse.t_status());
    let made = std::fs::read_dir(dir.path()).unwrap().filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().starts_with("night")).count();
    // Forward, then back without the ends again: 5 + 3.
    assert_eq!(made, 8, "5 frames forward and back");
}
