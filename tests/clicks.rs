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
    size: egui::Vec2,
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

/// The colours are one setting for the whole program: a window opened by another
/// test (they run in parallel) sets them back. Held by the tests that change them.
static STYLE: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn style_lock() -> std::sync::MutexGuard<'static, ()> {
    STYLE.lock().unwrap_or_else(|e| e.into_inner())
}

impl W {
    fn new(paths: Vec<String>) -> Self {
        let _style = style_lock();
        Self::open(paths)
    }
    /// `new` for a test that holds the lock itself.
    fn open(paths: Vec<String>) -> Self {
        test_config();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let app = App::with_context(&ctx, paths);
        let mut w = Self { ctx, app, t: 0.0, size: egui::vec2(1700.0, 1000.0), nodes: vec![] };
        w.frames(3);
        w
    }
    fn frame(&mut self, events: Vec<egui::Event>, dt: f64) {
        self.frame_with(egui::RawInput { events, ..Default::default() }, dt);
    }
    fn frame_with(&mut self, input: egui::RawInput, dt: f64) {
        self.t += dt;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)), time: Some(self.t), ..input };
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
    /// Run frames (in real time) until `done`.
    fn wait(&mut self, what: &str, done: impl Fn(&App) -> bool) {
        let t = Instant::now();
        while !done(&self.app) {
            assert!(t.elapsed() < Duration::from_secs(60), "timed out waiting for {what}: {:?}", self.app.timelapse.t_status());
            std::thread::sleep(Duration::from_millis(10));
            self.frame(vec![], 0.02);
        }
        self.frames(2);
    }
    fn key(&mut self, key: egui::Key) {
        for pressed in [true, false] {
            self.frame(vec![egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() }], 0.05);
        }
        self.frames(2);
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
    fn wheel(&mut self, at: egui::Pos2, dy: f32) {
        self.frame(vec![egui::Event::PointerMoved(at), egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, dy), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Default::default() }], 0.05);
        self.frames(3);
    }
    fn find_button(&self, label: &str) -> Option<egui::Rect> {
        self.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(label)).and_then(|(_, n)| rect_of(n))
    }
    /// Where the scrolling part of the panel at `x` ends: the save box of the right
    /// column covers what is scrolled under it (egui still lists it there).
    fn floor(&self, x: f32) -> f32 {
        let top = ["◐ Preview", "◐ Quick preview", "Save as…"].iter().find_map(|l| self.find_button(l)).filter(|r| x > r.left() - 30.0).map(|r| r.top() - 150.0);
        top.unwrap_or(self.size.y - 4.0)
    }
    /// Click the button labelled `label`, scrolling its panel with the mouse
    /// wheel first if it is below or above the window, as a user would.
    fn button(&mut self, label: &str) {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, self.size).shrink(4.0);
        for _ in 0..40 {
            let r = self.find_button(label).unwrap_or_else(|| panic!("no button {label:?}; buttons: {:?}", self.nodes.iter().filter(|(_, n)| n.role() == Role::Button).filter_map(|(_, n)| n.label()).collect::<Vec<_>>()));
            if screen.contains_rect(r) {
                return self.click(r.center());
            }
            let at = egui::pos2(r.center().x, 500.0);
            let dy = if r.bottom() > screen.bottom() { -120.0 } else { 120.0 };
            self.wheel(at, dy);
        }
        panic!("button {label:?} never scrolled into the window");
    }
    /// Click the first button whose label starts with `start` (e.g. a section with its summary).
    fn button_starting(&mut self, start: &str) {
        let label = self.nodes.iter().filter(|(_, n)| n.role() == Role::Button).filter_map(|(_, n)| n.label()).find(|l| l.starts_with(start)).map(|l| l.to_string());
        let label = label.unwrap_or_else(|| panic!("no button starting {start:?}:\n{}", self.dump()));
        self.button(&label);
    }
    /// Click the check box labelled `label`; returns whether it is ticked after.
    fn checkbox(&mut self, label: &str) -> bool {
        let find = |w: &W| w.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(label)).and_then(|(_, n)| rect_of(n)).unwrap_or_else(|| panic!("no check box {label:?}:\n{}", w.dump()));
        let mut r = find(self);
        for _ in 0..40 {
            if r.top() > 30.0 && r.bottom() < self.floor(r.center().x) {
                break;
            }
            self.wheel(egui::pos2(r.center().x, 0.4 * self.size.y), if r.top() > 30.0 { -120.0 } else { 120.0 });
            r = find(self);
        }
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
    /// Open every closed section of this name (a tab has several "Advanced").
    fn open_all(&mut self, label: &str) {
        for _ in 0..12 {
            let n = self.nodes.iter().find(|(_, n)| n.role() == Role::DisclosureTriangle && n.label() == Some(label) && n.is_expanded() != Some(true)).and_then(|(_, n)| rect_of(n));
            match n {
                Some(r) => self.click(r.center()),
                None => return,
            }
        }
    }
    /// Drop files on the window, as from a file manager.
    fn drop_files(&mut self, paths: &[String]) {
        let dropped_files = paths.iter().map(|p| std::sync::Arc::new(Dropped(p.into())) as egui::DroppedFileHandle).collect();
        self.frame_with(egui::RawInput { dropped_files, ..Default::default() }, 0.1);
    }
    /// Whether some text shown (a label, a control's name or value) contains `t`.
    fn shows(&self, t: &str) -> bool {
        self.nodes.iter().any(|(_, n)| n.label().is_some_and(|l| l.contains(t)) || n.value().is_some_and(|v| v.contains(t)))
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
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("photo.png").to_string_lossy().to_string();
    panostitch::io::save_panorama(&photo, &scene(200, 300, 3)).unwrap();
    let mut w = W::new(vec![]);
    for tab in 0..4 {
        match tab {
            1 => w.app.show_stack(true),
            2 => {
                w.app.show_finish();
                w.app.finish.open(&photo);
                w.idle("open");
            }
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

    // Every slider shown with the panorama (projection, vignetting, exposure …), the advanced ones too.
    w.open_all("Advanced");
    w.section("Fix one photo");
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
    // With darks the hot-pixel switch is not offered: the darks do that.
    assert!(!w.shows("Take out hot pixels"), "{}", w.dump());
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
            // Camera data that tells the photos apart.
            let mut x = panostitch::io::Exif::default();
            x.ifd0.push(panostitch::io::meta::Entry::ascii(0x0110, &format!("Camera {k}")));
            x.gps.push(panostitch::io::meta::Entry::ascii(0x0001, "N"));
            x.gps.push(panostitch::io::meta::Entry { tag: 0x0002, typ: 5, count: 3, data: [49u32, 1, 35, 1, 1234, 100].iter().flat_map(|v| v.to_le_bytes()).collect() });
            let meta = panostitch::io::Meta::new(panostitch::io::Profile::Srgb, Some(x));
            panostitch::io::save_image_with(&p, &sc.crop(0, 500, k * 400, k * 400 + 500), 95, &meta).unwrap();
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

    // The save box: always there, with the size the file will have.
    assert!(w.shows("The file gets the picture you see. ") && w.shows(" MP)"), "{}", w.dump());
    // One menu for what is drawn over the picture and the zoom; it stays open while used.
    w.button("Show ▾");
    assert!(w.checkbox("▦ Grid"));
    assert!(!w.checkbox("▦ Grid"), "the Show menu closed at the first click");
    w.key(egui::Key::Escape);
    assert!(!w.shows("▦ Grid"), "Esc did not close the Show menu");
    // Undo by its arrow (what came before settles first: changes within 0.4 s count as one).
    w.frames(2);
    std::thread::sleep(Duration::from_millis(450));
    w.frames(2);
    let ev = w.app.stitch.cli_params().ev;
    w.app.stitch.cli_params().ev = ev + 1.0;
    w.idle("exposure"); // Undo waits for a preview being made
    w.button(" ↶ ");
    w.idle("undo");
    let back = w.app.stitch.cli_params().ev;
    assert_eq!(back, ev, "↶ did not undo: {}", w.app.stitch.t_status());

    // The file type: "automatic" says what it means (PNG photos: TIFF); JPEG from the menu.
    w.combo("automatic: TIFF", "JPEG");
    w.frames(2);
    assert!(w.nodes.iter().any(|(_, n)| n.role() == Role::ComboBox && n.value() == Some("JPEG, 8-bit (as shown)")), "JPEG not shown as chosen:\n{}", w.dump());
    // Camera data: on by default; off saves the panorama without it (the colour profile stays).
    let has_profile = |p: &str| std::fs::read(p).unwrap().windows(4).any(|b| b == b"sRGB");
    assert!(!w.checkbox("Camera data (EXIF)"), "the camera data box was not ticked at first");
    let bare = dir.path().join("bare.jpg").to_string_lossy().to_string();
    w.app.stitch.t_save(&bare);
    w.idle("save without EXIF");
    assert!(panostitch::io::Exif::read(&bare).is_none(), "camera data saved although switched off");
    assert!(has_profile(&bare));
    assert!(w.checkbox("Camera data (EXIF)"));
    let full = dir.path().join("full.jpg").to_string_lossy().to_string();
    w.app.stitch.t_save(&full);
    w.idle("save with EXIF");
    let x = panostitch::io::Exif::read(&full).expect("no camera data");
    assert_eq!(x.get(0x0110).and_then(|e| e.text()), Some(format!("Camera {}", w.app.stitch.t_ref().unwrap())));
    assert!(has_profile(&full));
    // The GPS position only when its own box is ticked.
    assert!(x.gps.is_empty(), "the GPS position was saved without being chosen");
    assert!(w.checkbox("GPS position"));
    let gps = dir.path().join("gps.jpg").to_string_lossy().to_string();
    w.app.stitch.t_save(&gps);
    w.idle("save with GPS");
    assert!(!panostitch::io::Exif::read(&gps).expect("no camera data").gps.is_empty(), "GPS box ticked, no position saved");
    assert!(!w.checkbox("GPS position"));
}

/// Star stacking by clicks: light frames dropped on the window, the Milky Way
/// preset from its menu, ▶ Start, every slider of the result, and ✎ Use in
/// Post-processing; there a slider dragged by hand changes the picture, a
/// quarter turn by its button turns it, and ↶ turns it back.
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
    // The safety switch for orientation tags: off, ticked by a click, then off again.
    assert!(w.app.stack.t_cfg().upright);
    // The "Advanced" header (a collapsing header, not a plain button).
    let adv = w.nodes.iter().find(|(_, n)| n.label() == Some("Advanced") || n.value() == Some("Advanced")).and_then(|(_, n)| rect_of(n));
    let adv = adv.unwrap_or_else(|| panic!("no Advanced header: {:?}", w.nodes.iter().filter_map(|(_, n)| n.label().map(|l| format!("{:?} {l}", n.role()))).collect::<Vec<_>>()));
    w.click(adv.center());
    w.frames(2);
    w.button_starting("RAW conversion");
    w.frames(2);
    assert!(w.checkbox("Ignore EXIF orientation"));
    assert!(!w.app.stack.t_cfg().upright);
    assert!(!w.checkbox("Ignore EXIF orientation"));
    assert!(w.app.stack.t_cfg().upright);
    let out = dir.path().join("night.tif").to_string_lossy().to_string();
    w.app.stack.t_cfg().output = out.clone(); // typed in the path box
    w.frames(2);
    w.button("▶ Start");
    w.idle("stacking");
    assert!(w.app.stack.t_result().is_some(), "{}", w.app.stack.t_status());
    assert!(std::path::Path::new(&out).exists(), "{out} not saved: {}", w.app.stack.t_status());
    let n = w.double_click_sliders("stacking result", false);
    assert!(n > 0);
    // What the file holds, over the result: a TIFF the stretched picture as shown.
    assert!(w.shows("Shown as it will be saved: the stretched picture."), "{}", w.dump());
    // A FITS name: the linear data, shown brightened; the tone controls do not apply (greyed).
    w.app.stack.t_cfg().output = dir.path().join("night.fits").to_string_lossy().to_string();
    w.frames(3);
    assert!(w.shows("Shown brightened for the screen only.") && w.shows("High dynamic range, Tone and Color space below are not in it"), "{}", w.dump());
    w.app.stack.t_cfg().output = out.clone();
    w.frames(2);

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
    // The save box: the file's name typed, its type from the menu, ⬇ Save.
    let name = w.nodes.iter().filter(|(_, n)| n.role() == Role::TextInput).filter_map(|(_, n)| rect_of(n)).max_by(|a, b| a.left().total_cmp(&b.left())).expect("no name box");
    w.click(name.center());
    w.frame(vec![egui::Event::Key { key: egui::Key::A, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND }], 0.05);
    w.frame(vec![egui::Event::Text("my night".into())], 0.05);
    w.key(egui::Key::Enter);
    let shown = w.combo_showing(&[".jpg", ".tif"]).expect("no type menu");
    w.combo(&shown, "png");
    assert!(w.shows("The file gets the picture you see. "), "{}", w.dump());
    w.button("⬇ Save");
    w.idle("save");
    assert!(dir.path().join("my night.png").exists(), "{}", w.app.finish.t_status());
    let changed = "changed since it was saved";
    assert!(!w.shows(changed));
    // Undo right away (the turn still settling into the undo history).
    w.button(" ↶ ");
    w.idle("undo");
    assert_eq!(w.app.finish.t_shown().map(|(a, b)| a > b), Some(lw > lh), "undo did not turn it back");
    assert!(w.shows(changed), "turned back, but the saved file still counts as the picture shown");

    // The sky brush at half strength: one stroke that goes back over itself
    // makes the mask half sky (it does not add up within a stroke); a second
    // stroke goes half of the rest of the way.
    w.section("Sky and foreground");
    w.frames(2);
    w.button("✎ Paint");
    w.app.finish.t_brush(5.0, 0.0, 50.0);
    w.frames(2);
    let top = |w: &mut W| w.app.finish.t_local().mask.cells().iter().copied().max().unwrap_or(0);
    assert_eq!(top(&mut w), 0, "the mask starts empty");
    let view = w.app.finish.t_view_rect().expect("the image is shown");
    let c = view.center();
    let stroke = |w: &mut W| {
        w.frame(vec![egui::Event::PointerMoved(c)], 0.5);
        w.press(c, egui::PointerButton::Primary, true, 0.05);
        for dx in [10.0, 20.0, 10.0, 0.0, 10.0] {
            w.frame(vec![egui::Event::PointerMoved(c + egui::vec2(dx, 0.0))], 0.05);
        }
        w.press(c, egui::PointerButton::Primary, false, 0.05);
        w.frames(2);
    };
    stroke(&mut w);
    let one = top(&mut w);
    assert!((126..=129).contains(&one), "one stroke at 50 %: {one} of 255");
    stroke(&mut w);
    let two = top(&mut w);
    assert!((189..=193).contains(&two), "two strokes at 50 %: {two} of 255");
    // A soft brush: grey between the painted middle and the untouched rest.
    w.app.finish.t_brush(5.0, 100.0, 100.0);
    w.button("Clear");
    stroke(&mut w);
    let m = &w.app.finish.t_local().mask;
    let greys = m.cells().iter().filter(|&&v| v > 10 && v < 245).count();
    assert!(greys > 20 && m.cells().iter().any(|&v| v > 245), "soft brush: {greys} grey cells");
    // A look in use puts a • after the section's name: the section stays open (it folded up).
    w.app.finish.t_local().sky.exposure = -0.5;
    w.frames(3);
    assert!(w.find_button("✎ Paint").is_some(), "the Sky and foreground section closed when its name changed");
    w.app.finish.t_local().sky.exposure = 0.0;
    w.frames(2);

    // Mask 3, chosen by a click, gets the strokes; the sky / foreground mask stays as it was.
    let before = w.app.finish.t_local().mask.clone();
    // Masks 3 … 5 are hidden until ✚ Mask adds one.
    assert!(w.find_button("Mask 3").is_none(), "mask 3 shown before ✚ Mask");
    w.button("✚ Mask");
    w.frames(2);
    assert!(w.find_button("Mask 4").is_none(), "✚ Mask added more than one");
    w.button("Mask 3");
    w.app.finish.t_brush(5.0, 0.0, 100.0);
    w.frames(2);
    stroke(&mut w);
    assert_eq!(w.app.finish.t_local().mask, before, "the sky mask was painted, not mask 3");
    assert!(w.app.finish.t_local().extra[0].mask.cells().iter().any(|&v| v > 250), "mask 3 not painted");
    assert!(!w.app.finish.t_local().extra[1].mask.any());
    w.button("✎ Paint"); // painting off

    // Fisheye mode: the circle drawn by a drag from its centre outwards.
    assert!(w.app.finish.cli_params().fisheye.is_none());
    w.section("Fisheye");
    w.frames(2);
    w.button("✎ Draw the circle");
    let view = w.app.finish.t_view_rect().expect("the image is shown");
    let c = view.center();
    w.frame(vec![egui::Event::PointerMoved(c)], 0.5);
    w.press(c, egui::PointerButton::Primary, true, 0.05);
    for dx in [10.0, 30.0, 60.0] {
        w.frame(vec![egui::Event::PointerMoved(c + egui::vec2(dx, 0.0))], 0.05);
    }
    w.press(c + egui::vec2(60.0, 0.0), egui::PointerButton::Primary, false, 0.05);
    w.frames(2);
    let fe = w.app.finish.cli_params().fisheye.expect("no circle drawn");
    assert!(fe[2] > 0.01, "radius {}", fe[2]);
    w.idle("preview with the circle");
    assert!(w.app.finish.t_shown_current());
    // Back up the panel (the button scrolled out of sight), as a user would with the wheel.
    let left = egui::pos2(150.0, 500.0);
    for _ in 0..30 {
        if w.find_button("Off").is_some() {
            break;
        }
        w.frame(vec![egui::Event::PointerMoved(left), egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, 120.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Default::default() }], 0.05);
        w.frames(2);
    }
    w.button("Off");
    assert!(w.app.finish.cli_params().fisheye.is_none());
}

/// Star stacking's save box on a small laptop's window (1280 × 720): the name, the
/// type, what the file will hold and ▶ Start stay in view whatever is open; a
/// typed path is taken; the darks' group opens when they arrive; and the box
/// says when the result is no longer what the file holds.
#[test]
fn stacking_save_box_by_clicks() {
    let dir = tempfile::tempdir().unwrap();
    let lights: Vec<String> = star_frames(5)
        .iter()
        .enumerate()
        .map(|(k, im)| {
            let p = dir.path().join(format!("light{k}.tif")).to_string_lossy().to_string();
            panostitch::io::save_panorama(&p, im).unwrap();
            p
        })
        .collect();
    let dark = dir.path().join("dark.tif").to_string_lossy().to_string();
    panostitch::io::save_panorama(&dark, &star_frames(1)[0]).unwrap();
    let mut w = W::new(vec![]);
    w.size = egui::vec2(1280.0, 720.0);
    w.app.show_stack(true);
    w.frames(3);
    w.drop_files(&lights);
    w.idle("loading");
    let win = egui::Rect::from_min_size(egui::Pos2::ZERO, w.size);
    let in_view = |w: &W, t: &str| w.nodes.iter().any(|(_, n)| (n.label() == Some(t) || n.value() == Some(t)) && rect_of(n).is_some_and(|r| win.contains_rect(r)));
    assert!(in_view(&w, "▶ Start") && in_view(&w, "◐ Quick preview"), "{}", w.dump());
    assert!(in_view(&w, "The file gets the picture you see."), "{}", w.dump());

    // The darks' group is folded until some arrive.
    let open = |w: &W| w.nodes.iter().find(|(_, n)| n.role() == Role::DisclosureTriangle && n.label().is_some_and(|l| l.starts_with("Darks, flats"))).expect("no darks section").1.is_expanded() == Some(true);
    assert!(!open(&w));
    w.app.stack.t_add(2, vec![dark]);
    w.frames(12);
    assert!(open(&w), "the darks' group did not open");
    w.section("Darks, flats, foreground (1)");
    w.app.stack.t_clear(2);
    w.idle("darks cleared");

    // A whole path typed as the name, with its type.
    let name = w.nodes.iter().filter(|(_, n)| n.role() == Role::TextInput).filter_map(|(_, n)| rect_of(n)).max_by(|a, b| a.left().total_cmp(&b.left())).expect("no name box");
    let out = dir.path().join("typed").join("night.fits").to_string_lossy().to_string();
    std::fs::create_dir(dir.path().join("typed")).unwrap();
    w.click(name.center());
    w.frame(vec![egui::Event::Key { key: egui::Key::A, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND }], 0.05);
    w.frame(vec![egui::Event::Text(out.clone())], 0.05);
    w.frames(2);
    w.key(egui::Key::Enter);
    assert_eq!(w.app.stack.t_cfg().output, out);
    assert!(w.shows("The file gets the light as measured"), "{}", w.dump());

    w.button("▶ Start");
    w.idle("stacking");
    assert!(std::path::Path::new(&out).exists(), "{}", w.app.stack.t_status());
    let changed = "changed since it was saved";
    assert!(in_view(&w, "⬇ Save result…") && in_view(&w, "▶ Start"), "{}", w.dump());
    assert!(!w.shows(changed), "said to be changed right after saving");
    // Linear data: brightened on the screen only, by a tick; that changes no file.
    assert!(!w.checkbox("Brighten on the screen only"));
    assert!(w.checkbox("Brighten on the screen only"));
    w.idle("shown");
    assert!(!w.shows(changed));
    // Tone is not in a linear file; the background step is.
    w.app.stack.t_cfg().hdr = true;
    w.idle("shown");
    assert!(!w.shows(changed), "a setting that is not in the file counts as a change");
    assert!(w.checkbox("Reduce colour noise"));
    w.idle("shown");
    assert!(w.shows(changed), "{}", w.dump());
    assert!(!w.checkbox("Reduce colour noise"));
    w.idle("shown");
    assert!(!w.shows(changed), "back as saved, but still said to be changed");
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

/// A minimal uncompressed Bayer DNG (little-endian TIFF), `w × h`, with an orientation tag.
fn dng(path: &str, w: u32, h: u32, orientation: u16) {
    // Entries: (tag, type, count, value bytes)
    let mut e: Vec<(u16, u16, u32, Vec<u8>)> = Vec::new();
    let s = |v: u16| v.to_le_bytes().to_vec();
    let l = |v: u32| v.to_le_bytes().to_vec();
    let srat = |v: &[(i32, i32)]| v.iter().flat_map(|&(a, b)| a.to_le_bytes().into_iter().chain(b.to_le_bytes())).collect::<Vec<u8>>();
    let rat = |v: &[(u32, u32)]| v.iter().flat_map(|&(a, b)| a.to_le_bytes().into_iter().chain(b.to_le_bytes())).collect::<Vec<u8>>();
    let data_len = w * h * 2;
    e.push((0x00FE, 4, 1, l(0)));
    e.push((0x0100, 4, 1, l(w)));
    e.push((0x0101, 4, 1, l(h)));
    e.push((0x0102, 3, 1, s(16)));
    e.push((0x0103, 3, 1, s(1)));
    e.push((0x0106, 3, 1, s(32803)));
    e.push((0x010F, 2, 6, b"Canon\0".to_vec()));
    e.push((0x0110, 2, 10, b"Test DNG1\0".to_vec()));
    e.push((0x0111, 4, 1, l(0))); // strip offset, patched
    e.push((0x0112, 3, 1, s(orientation)));
    e.push((0x0115, 3, 1, s(1)));
    e.push((0x0116, 4, 1, l(h)));
    e.push((0x0117, 4, 1, l(data_len)));
    e.push((0x011C, 3, 1, s(1)));
    e.push((0x828D, 3, 2, [s(2), s(2)].concat()));
    e.push((0x828E, 1, 4, vec![0, 1, 1, 2]));
    e.push((0xC612, 1, 4, vec![1, 4, 0, 0]));
    e.push((0xC613, 1, 4, vec![1, 1, 0, 0]));
    e.push((0xC614, 2, 9, b"Test DNG\0".to_vec()));
    e.push((0xC61A, 3, 1, s(0)));
    e.push((0xC61D, 3, 1, s(65535)));
    e.push((0xC621, 10, 9, srat(&[(10000, 10000), (0, 1), (0, 1), (0, 1), (10000, 10000), (0, 1), (0, 1), (0, 1), (10000, 10000)])));
    e.push((0xC628, 5, 3, rat(&[(1, 2), (1, 1), (1, 2)])));
    e.push((0xC65A, 3, 1, s(21)));
    e.sort_by_key(|x| x.0);
    let n = e.len();
    let ifd_at = 8u32;
    let mut extra_at = ifd_at + 2 + 12 * n as u32 + 4;
    let mut ifd = (n as u16).to_le_bytes().to_vec();
    let mut extra = Vec::new();
    let total_extra: u32 = e.iter().map(|x| if x.3.len() > 4 { (x.3.len() as u32 + 1) & !1 } else { 0 }).sum();
    let strip_at = extra_at + total_extra;
    for (tag, typ, count, mut v) in e {
        if tag == 0x0111 {
            v = l(strip_at);
        }
        ifd.extend(tag.to_le_bytes());
        ifd.extend(typ.to_le_bytes());
        ifd.extend(count.to_le_bytes());
        if v.len() <= 4 {
            v.resize(4, 0);
            ifd.extend(v);
        } else {
            ifd.extend(extra_at.to_le_bytes());
            let len = (v.len() + 1) & !1;
            v.resize(len, 0);
            extra_at += len as u32;
            extra.extend(v);
        }
    }
    ifd.extend(0u32.to_le_bytes());
    let mut out = b"II*\0".to_vec();
    out.extend(ifd_at.to_le_bytes());
    out.extend(ifd);
    out.extend(extra);
    assert_eq!(out.len() as u32, strip_at);
    for y in 0..h {
        for x in 0..w {
            let v: u16 = (((x * 40000) / w) + ((y * 20000) / h)) as u16;
            out.extend(v.to_le_bytes());
        }
    }
    std::fs::write(path, out).unwrap();
}

/// Ignore EXIF orientation by a click over a drawn sky region: when the frame
/// turns (a portrait RAW), the region no longer fits and is cleared, with a
/// note; when it does not turn, the region stays.
#[test]
fn orientation_switch_and_sky_region() {
    let dir = tempfile::tempdir().unwrap();
    for (code, turns) in [(6u16, true), (1, false)] {
        let lights: Vec<String> = (0..2)
            .map(|k| {
                let p = dir.path().join(format!("o{code}_{k}.dng")).to_string_lossy().to_string();
                dng(&p, 64, 48, code);
                p
            })
            .collect();
        assert_eq!(panostitch::io::orientation_code(&lights[0]), code);
        let mut w = W::new(vec![]);
        w.app.show_stack(true);
        w.frames(3);
        w.drop_files(&lights);
        w.idle("loading");
        // A horizon drawn on the shown frame.
        w.app.stack.t_cfg().sky.mode = panostitch::stacker::SkyMode::BoundaryLine;
        w.app.stack.t_cfg().sky.line = Some((0.0, 0.6, 1.0, 0.5));
        w.frames(2);
        let adv = w.nodes.iter().find(|(_, n)| n.label() == Some("Advanced") || n.value() == Some("Advanced")).and_then(|(_, n)| rect_of(n)).expect("no Advanced header");
        w.click(adv.center());
        w.frames(2);
        w.button_starting("RAW conversion");
        w.frames(2);
        assert!(w.checkbox("Ignore EXIF orientation"));
        w.idle("preview");
        let line = w.app.stack.t_cfg().sky.line;
        if turns {
            assert_eq!(line, None, "the horizon stayed on a turned frame");
            assert!(w.app.stack.t_status().contains("sky region was cleared"), "{}", w.app.stack.t_status());
        } else {
            assert_eq!(line, Some((0.0, 0.6, 1.0, 0.5)), "the horizon was cleared although nothing turned");
        }
        assert!(!w.checkbox("Ignore EXIF orientation"));
    }
}

/// Pre-edits by clicks: a group made of the selected photo, its exposure raised
/// with the slider, Apply; the photo is brighter, the others are not, and a
/// saved project opens with the photo pre-edited.
#[test]
fn pre_edits_by_clicks() {
    let dir = tempfile::tempdir().unwrap();
    let mut w = W::new(vec![]);
    w.drop_files(&shots(dir.path()));
    w.idle("loading");
    assert_eq!(w.app.stitch.t_items(), 3, "{}", w.app.stitch.t_status());
    w.button("▶ Run all steps");
    w.idle("run all");
    let before: Vec<[f64; 3]> = (0..3).map(|i| w.app.stitch.t_item_mean(i)).collect();
    w.section("Pre-edit photos");
    w.frames(2);
    // The last photo loaded is the one selected.
    w.button("✚ Group from selection");
    assert!(w.combo_showing(&["Group 1 (1)"]).is_some(), "the new group is not the one edited:\n{}", w.dump());
    let ev = w.nodes.iter().find(|(_, n)| n.role() == Role::Slider && n.min_numeric_value() == Some(-3.0) && n.max_numeric_value() == Some(3.0)).and_then(|(_, n)| rect_of(n));
    let ev = ev.unwrap_or_else(|| panic!("no pre-edit exposure slider:\n{}", w.dump()));
    w.drag_slider(ev, 0.5, 0.68);
    let set = w.app.stitch.t_pre().groups[0].edit.ev;
    assert!(set > 0.5, "the slider set {set} EV");
    // The photo shows the pre-edit before it is applied.
    let r = w.nodes.iter().find(|(_, n)| n.label() == Some("Image + keypoints")).and_then(|(_, n)| rect_of(n)).expect("no Image view switch");
    w.click(r.center());
    let t = Instant::now();
    while !w.app.stitch.t_pre_previewed() {
        assert!(t.elapsed() < Duration::from_secs(30), "the pre-edit is not shown on the photo");
        std::thread::sleep(Duration::from_millis(20));
        w.frame(vec![], 0.02);
    }
    w.button("Apply to 1 photo(s)");
    w.idle("pre-edit");
    let applied = w.app.stitch.t_pre_applied();
    assert_eq!(applied[2].ev, set, "{}", w.app.stitch.t_status());
    assert!(applied[0].is_none() && applied[1].is_none());
    let after: Vec<[f64; 3]> = (0..3).map(|i| w.app.stitch.t_item_mean(i)).collect();
    assert!(after[2][1] > 1.2 * before[2][1], "not brighter: {:?} → {:?}", before[2], after[2]);
    assert_eq!(after[0], before[0]);
    assert!(w.find_button("Apply to 0 photo(s)").is_some(), "Apply still offered:\n{}", w.dump());
    assert!(w.app.stitch.t_pano_size().is_some(), "{}", w.app.stitch.t_status());
    // A project keeps the groups; opened, the photo is pre-edited as it loads.
    let proj = w.app.stitch.save_project(&dir.path().join("pre").to_string_lossy()).unwrap();
    let mut w2 = W::new(vec![]);
    w2.app.stitch.open_project(&proj);
    w2.idle("open");
    assert_eq!(w2.app.stitch.t_pre_applied()[2].ev, set);
    assert!((w2.app.stitch.t_item_mean(2)[1] - after[2][1]).abs() < 1e-4);
    assert_eq!(w2.app.stitch.t_pre_pending(), 0);
}

/// The colours of the marks, from Appearance ▾: a swatch clicked changes the
/// colour the horizon is drawn in, and ↺ As they were takes it back.
#[test]
fn mark_colours_by_clicks() {
    use panostitch::gui::{mark, Mark, MARK_COLOURS};
    let _style = style_lock();
    let mut w = W::open(vec![]);
    assert_eq!(mark(Mark::Horizon), MARK_COLOURS[0].1);
    // The top bar sits at the window's very edge: click it where it is.
    for b in ["Appearance ▾", "Colours of the marks"] {
        let r = w.find_button(b).unwrap_or_else(|| panic!("no {b}:\n{}", w.dump()));
        w.click(r.center());
    }
    let r = w.nodes.iter().find(|(_, n)| n.label() == Some("Horizon line: Dark blue")).and_then(|(_, n)| rect_of(n));
    let r = r.unwrap_or_else(|| panic!("no swatch:\n{}", w.dump()));
    w.click(r.center());
    w.frames(2);
    assert_eq!(mark(Mark::Horizon), MARK_COLOURS[6].1, "the horizon colour did not change");
    assert_eq!(mark(Mark::Crop), MARK_COLOURS[1].1, "another mark changed too");
    w.button("↺ As they were");
    w.frames(2);
    assert_eq!(mark(Mark::Horizon), MARK_COLOURS[0].1);
}

/// Red night and the accent colour, from Appearance ▾: the choice is taken,
/// the window turns dark, and ☼ Light ends Red night.
#[test]
fn red_night_and_accent_by_clicks() {
    let _style = style_lock();
    let mut w = W::open(vec![]);
    let open = |w: &mut W| {
        let r = w.find_button("Appearance ▾").unwrap_or_else(|| panic!("no Appearance ▾:\n{}", w.dump()));
        w.click(r.center());
    };
    open(&mut w);
    w.button("● Red night");
    w.frames(2);
    assert!(w.app.t_prefs().red && w.ctx.style_of(w.ctx.theme()).visuals.dark_mode, "Red night not on");
    // The accent swatches are off while Red night is on: Light first.
    if w.find_button("☼ Light").is_none() {
        open(&mut w);
    }
    w.button("☼ Light");
    w.frames(2);
    let p = w.app.t_prefs();
    assert!(!p.red && !p.dark && !w.ctx.style_of(w.ctx.theme()).visuals.dark_mode, "Light did not end Red night");
    if w.nodes.iter().all(|(_, n)| n.label() != Some("Accent colour:: Teal")) {
        open(&mut w);
    }
    let r = w.nodes.iter().find(|(_, n)| n.label() == Some("Accent colour:: Teal")).and_then(|(_, n)| rect_of(n));
    let r = r.unwrap_or_else(|| panic!("no Teal swatch:\n{}", w.dump()));
    w.click(r.center());
    w.frames(2);
    assert_eq!(w.app.t_prefs().accent, 1);
    let sel = w.ctx.style_of(w.ctx.theme()).visuals.selection.bg_fill;
    assert!(sel.g() > sel.r() + 40, "the selection is not teal: {sel:?}");
    let btn = w.ctx.style_of(w.ctx.theme()).visuals.widgets.inactive.weak_bg_fill;
    assert!(btn.g() > btn.r() + 15 && btn.b() > btn.r() + 15, "the buttons are not toned teal: {btn:?}");
}

/// Even out (issue #8): photos of one scene with different exposure and
/// white balance (a phone) are evened out by themselves after matching,
/// brightness and colour; ↺ As shot takes it back, Even out redoes it, and
/// with "after matching" unticked a new run keeps them as shot.
#[test]
fn even_out_by_clicks() {
    let dir = tempfile::tempdir().unwrap();
    let sc = scene(500, 1300, 5);
    let k = [[1.0f32, 1.0, 1.0], [1.2, 1.0, 0.75], [0.7, 0.75, 0.9]];
    let paths: Vec<String> = (0..3)
        .map(|i| {
            let p = dir.path().join(format!("phone{i}.png")).to_string_lossy().to_string();
            let img = sc.crop(0, 500, i * 400, i * 400 + 500).map(|c| [c[0] * k[i][0], c[1] * k[i][1], c[2] * k[i][2]]);
            panostitch::io::save_image(&p, &img, 95).unwrap();
            p
        })
        .collect();
    let mut w = W::new(vec![]);
    w.drop_files(&paths);
    w.idle("loading");
    w.button("▶ Run all steps");
    w.idle("run all");
    assert_eq!(w.app.stitch.t_pairs_ok(), 2, "{}", w.app.stitch.t_status());
    // After the factors, every photo shows the scene alike: gain·colour·k equal.
    let agree = |f: &[(f64, [f64; 3])]| {
        (0..3).all(|c| {
            let v: Vec<f64> = (0..3).map(|i| f[i].0 * f[i].1[c] * k[i][c] as f64).collect();
            v.iter().all(|x| (x / v[0] - 1.0).abs() < 0.04)
        })
    };
    let f = w.app.stitch.t_factors();
    assert!(agree(&f), "not evened out after matching: {f:?}\n{}", w.app.stitch.t_status());
    w.button("↺ As shot");
    w.frames(2);
    assert!(w.app.stitch.t_factors().iter().all(|f| *f == (1.0, [1.0; 3])));
    w.button("Even out");
    w.idle("even out");
    assert!(agree(&w.app.stitch.t_factors()), "{}", w.app.stitch.t_status());
    w.button("↺ As shot");
    w.frames(2);
    assert!(!w.checkbox("after matching"), "the box was not ticked at first");
    w.button("▶ Run all steps");
    w.idle("run all again");
    assert!(w.app.stitch.t_factors().iter().all(|f| *f == (1.0, [1.0; 3])), "evened out although unticked");
}

/// Issue #14: at dusk the sky changes from photo to photo and the lit ground
/// does not. All matched points lie on the ground, but the step shows in the
/// smooth sky: that is what Even out has to even out.
#[test]
fn even_out_sees_a_sky_without_matched_points() {
    let dir = tempfile::tempdir().unwrap();
    let ground = scene(500, 900, 7);
    let k = [[1.0f32, 1.0, 1.0], [0.7, 0.75, 0.95]];
    let paths: Vec<String> = (0..2)
        .map(|i| {
            let p = dir.path().join(format!("dusk{i}.png")).to_string_lossy().to_string();
            let mut img = ground.crop(0, 500, i * 300, i * 300 + 600);
            for y in 0..320 {
                for x in 0..600 {
                    let v = 0.25 + 0.0004 * y as f32 + 0.0001 * (x + i * 300) as f32;
                    img.set(y, x, [0.8 * v * k[i][0], 0.9 * v * k[i][1], 1.1 * v * k[i][2]]);
                }
            }
            panostitch::io::save_image(&p, &img, 95).unwrap();
            p
        })
        .collect();
    let mut w = W::new(vec![]);
    w.drop_files(&paths);
    w.idle("loading");
    w.button("▶ Run all steps");
    w.idle("run all");
    assert_eq!(w.app.stitch.t_pairs_ok(), 1, "{}", w.app.stitch.t_status());
    let (p, _, inl) = w.app.stitch.t_pair_points(0);
    let on_ground = inl.iter().filter(|&&t| p[t][1] > 310.0).count();
    assert!(on_ground * 10 > inl.len() * 9, "only {on_ground} of {} matches on the ground: the test tests nothing", inl.len());
    let f = w.app.stitch.t_factors();
    for c in 0..3 {
        let step = (f[1].0 * f[1].1[c] * k[1][c] as f64 / (f[0].0 * f[0].1[c])).log2();
        assert!(step.abs() < 0.05, "channel {c}: a step of {step:.2} EV left in the sky; {f:?}");
    }
}

/// Issue #9: a photo that could not be linked is named above the picture, with
/// the tick that shows it, also in Simple and with Advanced folded; without
/// such photos nothing is there. ✚ Control points opens on that photo.
#[test]
fn unlinked_photos_are_named_with_their_tick() {
    let dir = tempfile::tempdir().unwrap();
    let mut paths = shots(dir.path());
    let mut w = W::new(vec![]);
    w.drop_files(&paths);
    w.idle("loading");
    w.button("▶ Run all steps");
    w.idle("run all");
    assert!(w.app.stitch.t_unlinked().is_empty(), "{}", w.app.stitch.t_status());
    let tick = "show unlinked images";
    assert!(!w.shows(tick), "the tick is shown although all photos are linked");

    // A photo of something else.
    let other = dir.path().join("other.png").to_string_lossy().to_string();
    panostitch::io::save_image(&other, &scene(500, 500, 99), 95).unwrap();
    paths.push(other);
    let mut w = W::new(vec![]);
    w.drop_files(&paths);
    w.idle("loading");
    w.button("▶ Run all steps");
    w.idle("run all");
    assert_eq!(w.app.stitch.t_unlinked(), vec![3], "{}", w.app.stitch.t_status());
    let small = w.app.stitch.t_pano_size().unwrap();
    for simple in [false, true] {
        let ctx = w.ctx.clone();
        w.app.set_simple(&ctx, simple, true);
        w.frames(3);
        assert!(w.shows("Not linked, left out of the panorama: images 4."), "simple {simple}: the photo is not named:\n{}", w.dump());
        // In view without scrolling or opening a section.
        let at = w.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(tick)).and_then(|(_, n)| rect_of(n)).expect("no tick");
        assert!(at.top() > 0.0 && at.bottom() < 200.0, "simple {simple}: the tick is at {at:?}");
        assert!(w.checkbox(tick));
        w.idle("with the unlinked photo");
        assert!(w.shows("Not linked: images 4. They are in a row below the panorama"), "no word on where it is:\n{}", w.dump());
        let big = w.app.stitch.t_pano_size().unwrap();
        assert!(big.0 * big.1 > small.0 * small.1, "the unlinked photo is not shown: {small:?} → {big:?}");
        assert!(!w.checkbox(tick));
        w.idle("without it");
        assert_eq!(w.app.stitch.t_pano_size(), Some(small));
    }
    let ctx = w.ctx.clone();
    w.app.set_simple(&ctx, false, true);
    w.frames(3);
    // The one above the picture (the other is in the Matching step).
    let b = w.nodes.iter().filter(|(_, n)| n.role() == Role::Button && n.label() == Some("✚ Control points…")).filter_map(|(_, n)| rect_of(n)).find(|r| r.top() > 0.0 && r.bottom() < 200.0).expect("no ✚ Control points above the picture");
    w.click(b.center());
    let (l, r) = w.app.stitch.t_cp_images().expect("the editor did not open");
    assert_eq!((l, r), (2, 3), "not the unlinked photo beside its linked neighbour");
}

/// The control-point editor open on the first two of three photos that follow
/// each other, and where its left and right picture are clicked.
fn point_editor(dir: &std::path::Path) -> (W, impl Fn(&W, bool, f32) -> egui::Pos2) {
    let mut w = W::new(vec![]);
    w.drop_files(&shots(dir));
    w.idle("loading");
    w.button("▶ Run all steps");
    w.idle("run all");
    w.button("✚ Control points…");
    w.frames(3);
    assert_eq!(w.app.stitch.t_cp_images(), Some((0, 1)));
    // Under the editor's own row, a quarter and three quarters across.
    let at = |w: &W, right: bool, dy: f32| {
        let row = w.find_button("✔ Use the points").expect("the editor is not shown");
        let left = w.nodes.iter().filter(|(_, n)| n.value() == Some("Left") || n.label() == Some("Left")).filter_map(|(_, n)| rect_of(n)).map(|r| r.left()).fold(f32::MAX, f32::min);
        let end = w.find_button("◐ Preview").expect("no save box").left() - 30.0;
        let x = left + (end - left) * if right { 0.75 } else { 0.25 };
        egui::pos2(x, row.bottom() + 380.0 + dy)
    };
    (w, at)
}

/// Issue #11: points clicked one after another in the same photo all stay and
/// pair up in order with those clicked in the other one (only the last was kept).
#[test]
fn control_points_clicked_in_one_photo_first_all_stay() {
    let dir = tempfile::tempdir().unwrap();
    let (mut w, at) = point_editor(dir.path());
    for dy in [-60.0, 0.0, 60.0] {
        w.click(at(&w, false, dy));
    }
    assert_eq!(w.app.stitch.t_cp_points().map(|p| (p.0.len(), p.1)), Some((0, 3)), "points waiting for their partner were lost");
    for dy in [-60.0, 0.0, 60.0] {
        w.click(at(&w, true, dy));
    }
    let (pts, waiting) = w.app.stitch.t_cp_points().unwrap();
    assert_eq!((pts.len(), waiting), (3, 0));
    // In the order they were clicked: the same height in both photos.
    for (a, b) in &pts {
        assert!((a[1] - b[1]).abs() < 20.0, "paired out of order: {pts:?}");
    }
    // A right-click takes a point out, a waiting one too.
    w.click(at(&w, false, 120.0));
    let p = at(&w, false, 120.0);
    w.press(p, egui::PointerButton::Secondary, true, 0.3);
    w.press(p, egui::PointerButton::Secondary, false, 0.05);
    w.frames(2);
    assert_eq!(w.app.stitch.t_cp_points().map(|p| (p.0.len(), p.1)), Some((3, 0)), "the waiting point was not taken out");
}

/// Issue #11: points not used yet stay when the editor is closed or shows other
/// photos, and the message says so; they stay on their photos when the list changes.
#[test]
fn control_points_not_used_yet_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let (mut w, at) = point_editor(dir.path());
    for dy in [-50.0, 50.0] {
        for right in [false, true] {
            w.click(at(&w, right, dy));
        }
    }
    let pts = w.app.stitch.t_cp_points().unwrap().0;
    assert_eq!(pts.len(), 2);
    // To the next pair and back.
    w.button("Pair ▶");
    assert_eq!(w.app.stitch.t_cp_images(), Some((1, 2)));
    assert_eq!(w.app.stitch.t_cp_points().unwrap().0.len(), 0);
    assert!(w.app.stitch.t_status().contains("not used yet"), "{}", w.app.stitch.t_status());
    w.button("◀ Pair");
    assert_eq!(w.app.stitch.t_cp_images(), Some((0, 1)));
    assert_eq!(w.app.stitch.t_cp_points().unwrap().0, pts);
    // Closed and opened again.
    w.button("Close");
    w.frames(2);
    assert_eq!(w.app.stitch.t_cp_images(), None);
    assert!(w.app.stitch.t_status().contains("not used yet"), "{}", w.app.stitch.t_status());
    w.button("✚ Control points…");
    w.frames(2);
    assert_eq!(w.app.stitch.t_cp_points().unwrap().0, pts);
    // The button pressed once more with the editor open.
    w.button("✚ Control points…");
    w.frames(2);
    assert_eq!(w.app.stitch.t_cp_points().unwrap().0, pts);
    // The first photo moved down: the points stay on the photos they were placed on.
    w.app.stitch.t_select(0, &[]);
    w.app.stitch.t_move(1);
    w.idle("moved");
    assert_eq!(w.app.stitch.t_cp_images(), Some((1, 0)), "the points went to other photos");
    assert_eq!(w.app.stitch.t_cp_points().unwrap().0, pts);
    // One of the two taken off the list: nothing left to place points on.
    w.app.stitch.t_select(0, &[]);
    w.app.stitch.t_remove();
    w.idle("removed");
    assert_eq!(w.app.stitch.t_cp_images(), None);
}

/// The note on the automatic stretch does not replace the report of the
/// matching (issue #15), which says how many pairs fit and who was left out.
#[test]
fn the_matching_report_stays_with_the_automatic_stretch() {
    let dir = tempfile::tempdir().unwrap();
    let mut w = W::new(vec![]);
    let ctx = w.ctx.clone();
    w.app.set_night(true);
    w.app.set_simple(&ctx, true, true);
    w.drop_files(&shots(dir.path()));
    w.idle("loading");
    w.button("▶ Run all steps");
    w.idle("run all");
    let s = w.app.stitch.t_status();
    assert!(s.contains("pairs accepted") && s.contains("Stretched automatically"), "{s}");
}

/// Ignore EXIF orientation in the Panorama tab, by its check box: a photo
/// tagged "turn 90°" loads as stored; folders among the dropped files are
/// left out without an error.
#[test]
fn panorama_ignores_exif_orientation_by_click() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain.jpg").to_string_lossy().to_string();
    panostitch::io::save_image(&plain, &Img::from_fn(40, 60, |_, x| if x < 10 { [1.0; 3] } else { [0.1; 3] }), 95).unwrap();
    let mut bytes = std::fs::read(&plain).unwrap();
    // APP1 Exif segment, big-endian TIFF with one entry: Orientation (0x0112) = 6.
    let mut seg = b"Exif\x00\x00MM\x00\x2a\x00\x00\x00\x08".to_vec();
    seg.extend([0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0]);
    let len = (seg.len() + 2) as u16;
    let mut app1 = vec![0xFF, 0xE1, (len >> 8) as u8, len as u8];
    app1.extend(seg);
    bytes.splice(2..2, app1);
    let tagged = dir.path().join("phone.jpg").to_string_lossy().to_string();
    std::fs::write(&tagged, &bytes).unwrap();
    std::fs::create_dir(dir.path().join("bad")).unwrap();
    let bad = dir.path().join("bad").to_string_lossy().to_string();

    let mut w = W::new(vec![]);
    w.drop_files(&[tagged.clone(), bad.clone()]);
    w.idle("loading");
    assert_eq!(w.app.stitch.t_item_size(0), (60, 40), "turned upright by its tag");
    assert!(!w.app.stitch.t_status().contains("Skipped"), "{}", w.app.stitch.t_status());
    w.open_all("Advanced");
    assert!(w.checkbox("Ignore EXIF orientation"));
    w.drop_files(&[tagged]);
    w.idle("loading");
    assert_eq!(w.app.stitch.t_items(), 2);
    assert_eq!(w.app.stitch.t_item_size(1), (40, 60), "loaded as stored");
}

/// Satellite trails by clicks: Find trails lists the trail of the photo that
/// has one and paints it over; its check box brings it back; a trail drawn
/// with the mouse on the Image view is added and painted over too.
#[test]
fn satellite_trails_by_clicks() {
    let dir = tempfile::tempdir().unwrap();
    let (h, w) = (400usize, 600usize);
    let sky = |seed: u64, trail: bool| {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let noise: Vec<f32> = (0..h * w).map(|_| rng.gen_range(-0.02f32..0.02)).collect();
        // Stars: trails are looked for only where there are stars (never on the foreground).
        let mut stars = vec![0f32; h * w];
        for _ in 0..2000 {
            let (sy, sx) = (rng.gen_range(3..h - 3), rng.gen_range(3..w - 3));
            let a = if (sy as i64 - 190).abs() < 6 && (sx as i64 - 300).abs() < 6 { 0.0 } else { rng.gen_range(0.1f32..0.5) };
            for dy in -2i64..=2 {
                for dx in -2i64..=2 {
                    stars[(sy as i64 + dy) as usize * w + (sx as i64 + dx) as usize] += a * (-((dy * dy + dx * dx) as f32) / 1.2).exp();
                }
            }
        }
        Img::from_fn(h, w, |y, x| {
            let (xf, yf) = (x as f64 + 0.5, y as f64 + 0.5);
            // (50, 80) → (550, 300), 3 px wide.
            let (dx, dy) = (500.0, 220.0);
            let l = (dx * dx + dy * dy as f64).sqrt();
            let t = ((xf - 50.0) * dx + (yf - 80.0) * dy) / l;
            let d = (-(xf - 50.0) * dy + (yf - 80.0) * dx) / l;
            let tr = if trail && (0.0..=l).contains(&t) { 0.08 * (-(d * d) / 2.0).exp() as f32 } else { 0.0 };
            let v = 0.1 + noise[y * w + x] + stars[y * w + x] + tr;
            [v, v, v]
        })
    };
    let paths: Vec<String> = (0..2).map(|k| dir.path().join(format!("sky{k}.tif")).to_string_lossy().to_string()).collect();
    panostitch::io::save_image(&paths[0], &sky(1, false), 95).unwrap();
    panostitch::io::save_image(&paths[1], &sky(2, true), 95).unwrap();
    let mut w = W::new(vec![]);
    w.drop_files(&paths);
    w.idle("loading");
    assert_eq!(w.app.stitch.t_items(), 2);
    let on_trail = |w: &W| w.app.stitch.t_item_img(1).at(190, 300)[0];
    assert!(on_trail(&w) > 0.15, "the trail is there: {}", on_trail(&w));
    w.section("Satellite and aircraft trails");
    w.button("Find trails");
    w.idle("finding trails");
    let t = w.app.stitch.t_trails();
    assert!(t[0].is_empty(), "{:?}", t[0]);
    assert_eq!(t[1].len(), 1, "{:?}", t[1]);
    assert!(t[1][0].on);
    assert!(on_trail(&w) < 0.13, "painted over: {}", on_trail(&w));
    // Its check box (no label: the photo's name beside it selects the photo).
    let boxes: Vec<egui::Rect> = w.nodes.iter().filter(|(_, n)| n.role() == Role::CheckBox && n.label().is_none_or(|l| l.is_empty())).filter_map(|(_, n)| rect_of(n)).collect();
    assert_eq!(boxes.len(), 1, "{}", w.dump());
    w.click(boxes[0].center());
    assert!(!w.app.stitch.t_trails()[1][0].on);
    assert!(on_trail(&w) > 0.15, "back: {}", on_trail(&w));
    // Switched on, the Image view still shows the trail (under its mark);
    // View fixed shows it painted over, without the marks, and back.
    let off_key = w.app.stitch.t_view_key(1);
    w.click(boxes[0].center());
    assert!(w.app.stitch.t_trails()[1][0].on);
    assert_eq!(w.app.stitch.t_view_key(1), off_key, "the photo as read, the trail under its mark");
    w.button("View fixed");
    assert!(w.app.stitch.t_trails_fixed());
    assert_ne!(w.app.stitch.t_view_key(1), off_key, "painted over");
    w.button("View fixed");
    assert!(!w.app.stitch.t_trails_fixed());
    assert_eq!(w.app.stitch.t_view_key(1), off_key);
    w.click(boxes[0].center());
    assert!(!w.app.stitch.t_trails()[1][0].on);
    // Draw one more on that photo, shown in the Image view (a click on its row).
    w.button_starting("2 · sky1");
    w.button("✎ Draw a trail");
    let (a, b) = (egui::pos2(1000.0, 520.0), egui::pos2(1300.0, 560.0));
    w.frame(vec![egui::Event::PointerMoved(a)], 1.0);
    w.press(a, egui::PointerButton::Primary, true, 0.05);
    for k in 1..=10 {
        let p = a + (b - a) * (k as f32 / 10.0);
        w.frame(vec![egui::Event::PointerMoved(p)], 0.03);
    }
    w.press(b, egui::PointerButton::Primary, false, 0.05);
    w.frames(3);
    let t = w.app.stitch.t_trails();
    assert!(t[0].is_empty(), "drawn on the selected photo only: {t:?}");
    assert_eq!(t[1].len(), 2, "{t:?}");
    assert!(t[1][1].manual && t[1][1].on && t[1][1].length() > 20.0, "{:?}", t[1][1]);
    // Kept in the project, and painted over again when it is opened.
    let proj = dir.path().join("sky.panoproj").to_string_lossy().to_string();
    w.app.stitch.save_project(&proj).unwrap();
    let mut w2 = W::new(vec![]);
    w2.app.stitch.open_project(&proj);
    w2.idle("opening");
    let t2 = w2.app.stitch.t_trails();
    assert_eq!(t2.len(), 2);
    assert_eq!(t2[1].len(), 2);
    for (a, b) in t[1].iter().zip(&t2[1]) {
        assert!((a.a[0] - b.a[0]).abs() < 1e-6 && a.on == b.on && a.manual == b.manual && (a.width - b.width).abs() < 1e-9, "{a:?} {b:?}");
    }
    assert!(on_trail(&w2) > 0.15, "the switched-off trail stays: {}", on_trail(&w2));
    let p = t2[1][1].a;
    let q = t2[1][1].b;
    let mid = (((p[1] + q[1]) / 2.0) as usize, ((p[0] + q[0]) / 2.0) as usize);
    assert!((w2.app.stitch.t_item_img(1).at(mid.0, mid.1)[0] - w.app.stitch.t_item_img(1).at(mid.0, mid.1)[0]).abs() < 1e-6, "the drawn one painted over again");
}

/// The Timelapse tab as used after a night out: the ends with the photographer
/// in them cut off, a frame in the middle left out, the video played, made, and
/// the cut kept in the project.
#[test]
fn timelapse_cut_play_make() {
    let dir = tempfile::tempdir().unwrap();
    let paths: Vec<String> = (0..12)
        .map(|k| {
            let p = dir.path().join(format!("t{k:02}.jpg")).to_string_lossy().to_string();
            let g = 0.2 + 0.02 * k as f32;
            panostitch::io::save_image(&p, &Img::from_fn(120, 180, |y, x| if (x / 6 + y / 6 + k) % 7 == 0 { [0.8; 3] } else { [g; 3] }), 95).unwrap();
            p
        })
        .collect();
    let mut w = W::new(vec![]);
    w.app.show_timelapse();
    w.app.drop_files(paths.clone());
    w.wait("the first frame", |a| a.timelapse.t_shown().is_some());
    let used = |w: &mut W| w.app.timelapse.t_settings().used_frames();

    // Two frames on: the video starts there.
    w.button("▶");
    w.button("▶");
    assert_eq!(w.app.timelapse.t_selected(), Some(2));
    w.button("⇤ Start here");
    assert_eq!(used(&mut w), paths[2..]);
    // The start moved back by one takes that one in again.
    w.button("◀");
    w.button("⇤ Start here");
    assert_eq!(used(&mut w), paths[1..]);
    // End, then a click on the strip near its right end, then frame 10 as the end.
    w.key(egui::Key::End);
    assert_eq!(w.app.timelapse.t_selected(), Some(11));
    w.button("◀");
    w.button("End here ⇥");
    assert_eq!(used(&mut w), paths[1..11]);
    // One in the middle by key, and back by the button.
    for _ in 0..5 {
        w.key(egui::Key::ArrowLeft);
    }
    assert_eq!(w.app.timelapse.t_selected(), Some(5));
    w.key(egui::Key::X);
    assert_eq!(used(&mut w).len(), 9);
    w.button("Use this frame");
    assert_eq!(used(&mut w).len(), 10);
    w.button("Leave out");
    assert_eq!(used(&mut w).len(), 9);

    // Play: it runs, only over the frames used, and shows the 16:9 cut.
    w.button("▶ Play");
    assert!(w.app.timelapse.t_player().0);
    let mut seen = std::collections::BTreeSet::new();
    let t = Instant::now();
    while seen.len() < 9 && t.elapsed() < Duration::from_secs(30) {
        w.frame(vec![], 0.02);
        std::thread::sleep(Duration::from_millis(2));
        seen.insert(w.app.timelapse.t_selected().unwrap());
    }
    assert_eq!(seen, [1, 2, 3, 4, 6, 7, 8, 9, 10].into_iter().collect(), "frames played");
    w.wait("the deflicker", |a| a.timelapse.t_deflickered());
    let (vw, vh) = panostitch::timelapse::video_size(180, 120, &Default::default());
    assert_eq!(w.app.timelapse.t_player().2.unwrap().1, [vw, vh], "the 16:9 cut");
    w.key(egui::Key::Space);
    assert!(!w.app.timelapse.t_player().0, "paused by the space bar");

    // The clean-up on a frame.
    w.button("Frame");
    assert!(w.checkbox("Take out hot pixels"));
    assert!(w.checkbox("Show it on the selected frame"));
    w.wait("the clean-up", |a| a.timelapse.t_cleaned());

    // Make it.
    w.app.timelapse.t_settings().format = panostitch::timelapse::Format::Gif;
    let out = dir.path().join("v.gif").to_string_lossy().to_string();
    w.app.timelapse.t_settings().out = out.clone();
    w.frames(2);
    w.button("▶ Make video");
    w.idle("the video");
    let rep = w.app.timelapse.t_report().expect("a report");
    assert!(rep.ok && rep.rows.iter().any(|r| r.0 == "Frames" && r.1 == "9"), "{rep:?}");
    assert!(std::path::Path::new(&out).exists());

    // The project keeps the cut.
    let proj = dir.path().join("cut.tlproj").to_string_lossy().to_string();
    w.app.timelapse.save_project(&proj);
    let mut w2 = W::new(vec![proj]);
    assert_eq!(used(&mut w2), used(&mut w));
    assert_eq!(w2.app.timelapse.t_settings().frames.len(), 12);
    w2.button("Use all");
    assert_eq!(used(&mut w2).len(), 12);
}

/// Every tab without an image shows the logo with the name and version.
#[test]
fn start_picture_in_every_tab() {
    let mut w = W::new(vec![]);
    let name = format!("PanoStitch {}", env!("CARGO_PKG_VERSION"));
    for k in 0..4 {
        match k {
            0 => w.app.show_stack(false),
            1 => w.app.show_stack(true),
            2 => w.app.show_finish(),
            _ => w.app.show_timelapse(),
        }
        w.frames(2);
        assert!(w.nodes.iter().any(|(_, n)| n.role() == Role::Label && [n.label(), n.value()].iter().flatten().any(|t| t.starts_with(&name))), "tab {k}:\n{}", w.dump());
    }
    let i = panostitch::gui::logo::icon().expect("the window's icon");
    assert_eq!((i.width, i.height), (256, 256));
}

/// The same rule in every tab: a name the program suggested never replaces a
/// file, also when made twice in a row; "replace it" and the user's own name do.
#[test]
fn an_older_result_is_kept_in_every_tab() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let at = |n: &str| d.join(n).to_string_lossy().to_string();
    let photo = |n: &str| {
        let stars: Vec<(f64, f64)> = (0..60).map(|k| ((k * 97 % 283) as f64 + 8.0, (k * 61 % 181) as f64 + 8.0)).collect();
        let img = Img::from_fn(200, 300, |y, x| [(0.05 + stars.iter().map(|s| 0.8 * (-((x as f64 - s.0).powi(2) + (y as f64 - s.1).powi(2)) / 3.0).exp()).sum::<f64>()).min(1.0) as f32; 3]);
        panostitch::io::save_image(&at(n), &img, 95).unwrap();
        at(n)
    };
    let old = |n: &str| std::fs::write(d.join(n), "older").unwrap();
    let kept = |n: &str| std::fs::read(d.join(n)).unwrap() == b"older";
    let photos: Vec<String> = ["a.jpg", "b.jpg", "c.jpg"].iter().map(|n| photo(n)).collect();

    // Star stacking.
    old("stacked.tif");
    let mut w = W::new(vec![]);
    w.app.show_stack(true);
    w.app.drop_files(photos.clone());
    w.idle("the photos");
    assert_eq!(w.app.stack.t_cfg().output, at("stacked_2.tif"));
    for n in ["stacked_2.tif", "stacked_3.tif"] {
        w.button("▶ Start");
        w.idle("the stack");
        assert!(d.join(n).exists(), "{n}: {}", w.app.stack.t_status());
        assert_eq!(w.app.stack.t_cfg().output, at(n));
    }
    assert!(kept("stacked.tif"));
    // The box says where the next one goes; replacing is a click.
    old("stacked_3.tif");
    w.frames(2);
    w.button("replace it");
    w.button("▶ Start");
    w.idle("the stack");
    assert!(!kept("stacked_3.tif") && !d.join("stacked_4.tif").exists());

    // Post-processing.
    old("a_final.jpg");
    w.app.show_finish();
    w.app.finish.open(&photos[0]);
    w.idle("the photo");
    for n in ["a_final_2.jpg", "a_final_3.jpg"] {
        w.button("⬇ Save");
        w.idle("saved");
        assert_eq!(w.app.finish.t_last_saved(), Some(at(n).as_str()));
    }
    assert!(kept("a_final.jpg"));

    // Timelapse: a video, and numbered images.
    old("timelapse.gif");
    w.app.show_timelapse();
    w.app.drop_files(photos.clone());
    w.idle("the frames");
    w.app.timelapse.t_settings().format = panostitch::timelapse::Format::Gif;
    w.app.timelapse.t_settings().out = at("timelapse.gif"); // the menu changes the type
    for n in ["timelapse_2.gif", "timelapse_3.gif"] {
        w.button("▶ Make video");
        w.idle("the video");
        assert!(d.join(n).exists(), "{n}: {}", w.app.timelapse.t_status());
    }
    assert!(kept("timelapse.gif"));
    old("timelapse_0001.jpg");
    w.app.timelapse.t_settings().format = panostitch::timelapse::Format::Sequence;
    w.app.timelapse.t_settings().out = at("timelapse.jpg");
    w.frames(2);
    w.button("▶ Make video");
    w.idle("the images");
    assert!(kept("timelapse_0001.jpg") && d.join("timelapse_2_0001.jpg").exists(), "{}", w.app.timelapse.t_status());
}

/// A picture of three upright stripes: blue, grey, orange.
fn stripes(dir: &std::path::Path) -> String {
    let p = dir.join("stripes.png").to_string_lossy().to_string();
    let img = Img::from_vec(300, 600, (0..300 * 600).map(|i| [[0.25, 0.4, 0.8], [0.5, 0.5, 0.5], [0.8, 0.5, 0.2]][(i % 600) / 200]).collect());
    panostitch::io::save_image(&p, &img, 95).unwrap();
    p
}

impl W {
    /// The slider beside the text `label` (the last such row shown).
    fn slider_of(&self, label: &str) -> egui::Rect {
        let l = self.nodes.iter().filter(|(_, n)| n.role() == Role::Label && (n.label() == Some(label) || n.value() == Some(label))).filter_map(|(_, n)| rect_of(n)).last().unwrap_or_else(|| panic!("no text {label:?}"));
        self.nodes.iter().filter(|(_, n)| n.role() == Role::Slider).filter_map(|(_, n)| rect_of(n)).find(|r| (r.center().y - l.center().y).abs() < 8.0 && r.left() > l.left()).unwrap_or_else(|| panic!("no slider beside {label:?}"))
    }
    fn drag(&mut self, from: egui::Pos2, to: egui::Pos2) {
        self.frame(vec![egui::Event::PointerMoved(from)], 1.0);
        self.press(from, egui::PointerButton::Primary, true, 0.05);
        for k in 1..=8 {
            self.frame(vec![egui::Event::PointerMoved(from + (to - from) * k as f32 / 8.0)], 0.03);
        }
        self.press(to, egui::PointerButton::Primary, false, 0.05);
        self.frames(2);
    }
    fn right_click(&mut self, at: egui::Pos2) {
        self.frame(vec![egui::Event::PointerMoved(at)], 1.0);
        self.press(at, egui::PointerButton::Secondary, true, 0.05);
        self.press(at, egui::PointerButton::Secondary, false, 0.05);
        self.frames(2);
    }
    fn header(&self, label: &str) -> Option<egui::Rect> {
        self.nodes.iter().find(|(_, n)| n.role() == Role::DisclosureTriangle && n.label() == Some(label)).and_then(|(_, n)| rect_of(n))
    }
    /// Click something at the window's very edge, where it is.
    fn click_label(&mut self, label: &str) {
        let r = self.nodes.iter().find(|(_, n)| n.label() == Some(label)).and_then(|(_, n)| rect_of(n)).unwrap_or_else(|| panic!("no {label:?}:\n{}", self.dump()));
        self.click(r.center());
    }
    /// Post-processing with the stripes open and the other sections closed.
    fn mixer(path: &str) -> W {
        let mut w = W::new(vec![]);
        w.app.show_finish();
        w.app.finish.open(path);
        w.idle("opening");
        for s in ["Turn and crop", "White balance", "Light", "Detail"] {
            let r = w.header(s).unwrap_or_else(|| panic!("no section {s}"));
            w.click(r.center());
            w.frames(5); // the folding
        }
        w.section("Colour mixer");
        w.frames(5);
        w
    }
}

/// The colour mixer's sliders: a drag changes that colour's setting and the
/// picture, a double-click takes it back, and the tabs switch what is set.
#[test]
fn colour_mixer_sliders_by_clicks() {
    let dir = tempfile::tempdir().unwrap();
    let mut w = W::mixer(&stripes(dir.path()));
    w.button("Brightness");
    let r = w.slider_of("Blue");
    let (mid, left) = (egui::pos2(r.left() + 110.0, r.center().y), egui::pos2(r.left() + 30.0, r.center().y));
    w.drag(mid, left);
    let m = w.app.finish.p.mixer;
    assert!(m[5][2] < -0.5, "blue's brightness did not follow the drag: {m:?}");
    assert!(m.iter().flatten().filter(|v| **v != 0.0).count() == 1, "something else moved: {m:?}");
    w.idle("the preview");
    assert!(w.app.finish.t_shown_current());
    assert!(w.shows("Brightness •"), "the tab is not marked as used");
    // Another tab sets something else of the same colour.
    w.button("Hue");
    let r = w.slider_of("Blue");
    w.drag(egui::pos2(r.left() + 110.0, r.center().y), egui::pos2(r.left() + 150.0, r.center().y));
    let m = w.app.finish.p.mixer;
    assert!(m[5][0] > 0.2 && m[5][2] < -0.5, "{m:?}");
    // A double-click on the slider takes it back, and only it.
    let r = w.slider_of("Blue");
    let at = egui::pos2(r.left() + 60.0, r.center().y);
    w.click(at);
    w.frame(vec![egui::Event::PointerMoved(at)], 2.0);
    for down in [true, false, true, false] {
        w.press(at, egui::PointerButton::Primary, down, 0.06);
    }
    w.frames(3);
    let m = w.app.finish.p.mixer;
    assert!(m[5][0] == 0.0 && m[5][2] < -0.5, "the double-click did not reset the hue alone: {m:?}");
    w.button("Reset the colour mixer");
    assert_eq!(w.app.finish.p.mixer, panostitch::mixer::Mixer::default());
}

/// ◎ Pick in the picture: a drag up on the blue stripe raises blue, on the
/// grey one nothing; the picture is not moved meanwhile.
#[test]
fn colour_mixer_picks_in_the_picture() {
    let dir = tempfile::tempdir().unwrap();
    let mut w = W::mixer(&stripes(dir.path()));
    let m0 = w.app.finish.p.mixer;
    w.button("Saturation");
    w.button("◎ Pick in the picture");
    // The picture fills the middle: 400 … 1370 wide at 1700 px.
    let y = 520.0;
    let at = |k: f32| egui::pos2(405.0 + k * (1370.0 - 405.0), y);
    w.drag(at(0.5), at(0.5) - egui::vec2(0.0, 80.0));
    assert_eq!(w.app.finish.p.mixer, m0, "grey changed a colour");
    w.drag(at(0.15), at(0.15) - egui::vec2(0.0, 80.0));
    let m = w.app.finish.p.mixer;
    assert!((m[5][1] - 0.4).abs() < 0.06, "80 points up should be about +40 for blue: {m:?}");
    assert!(m[0..4].iter().chain(&m[6..]).flatten().all(|v| *v == 0.0), "{m:?}");
    w.idle("the preview");
    // Within 0.4 s both drags would be one step to undo.
    w.frames(2);
    std::thread::sleep(Duration::from_millis(450));
    w.frames(2);
    w.drag(at(0.85), at(0.85) + egui::vec2(0.0, 60.0));
    let m = w.app.finish.p.mixer;
    assert!(m[1][1] < -0.2 && (m[5][1] - 0.4).abs() < 0.06, "down on orange: {m:?}");
    // Undo takes back one drag at a time.
    w.idle("the preview");
    w.app.finish.t_step(false);
    w.frames(2);
    let m = w.app.finish.p.mixer;
    assert!(m[1][1] == 0.0 && m[5][1] > 0.3, "undo: {m:?}");
}

/// A right-click on a section's header hides it; the line at the end of the
/// column and Appearance ▾ bring it back; the choice is kept for the next
/// start, and the section's settings are not touched.
#[test]
fn sections_hidden_by_clicks() {
    let _style = style_lock();
    let dir = tempfile::tempdir().unwrap();
    let p = stripes(dir.path());
    let mut w = W::open(vec![]);
    w.app.show_finish();
    w.app.finish.open(&p);
    w.idle("opening");
    w.app.finish.p.contrast = 0.3;
    w.frames(2);
    let r = w.header("Light").expect("no Light section");
    w.right_click(r.center());
    w.button("Hide this section");
    w.frames(3);
    assert!(w.header("Light").is_none() && w.header("Colour").is_some(), "Light is still there, or Colour went too");
    assert_eq!(w.app.finish.p.contrast, 0.3, "hiding changed a setting");
    assert!(w.shows("Hidden: Light •"), "no line on the hidden section");
    // Kept: another window starts without it.
    let mut w2 = W::open(vec![]);
    w2.app.show_finish();
    w2.app.finish.open(&p);
    w2.idle("opening");
    assert!(w2.header("Light").is_none() && w2.header("Curves").is_some());
    drop(w2);
    w.button("Show them");
    w.frames(3);
    assert!(w.header("Light").is_some() && !w.shows("Hidden:"), "Show them did not");
    // The list in Appearance ▾ stays open while ticking.
    w.click_label("Appearance ▾");
    w.click_label("Sections shown");
    for s in ["Curves", "Fisheye"] {
        let r = w.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(s)).and_then(|(_, n)| rect_of(n)).unwrap_or_else(|| panic!("no tick for {s}"));
        w.click(r.center());
    }
    assert!(w.header("Curves").is_none() && w.shows("Hidden: Fisheye, Curves"), "{}", w.dump());
    w.click_label("Show all sections");
    w.frames(2);
    assert!(w.header("Curves").is_some());
    assert_eq!(w.app.t_prefs().hidden, 0);
}

/// Text size: + in Appearance ▾, and Ctrl and + / − / 0; within its limits,
/// kept for the next start.
#[test]
fn text_size_by_clicks_and_keys() {
    let _style = style_lock();
    let mut w = W::open(vec![]);
    let z = |w: &W| (w.ctx.zoom_factor() * 100.0).round() as i32;
    assert_eq!(z(&w), 100);
    w.click_label("Appearance ▾");
    w.click_label(" + ");
    w.click_label(" + ");
    assert_eq!((z(&w), w.app.t_prefs().text), (120, 120));
    let w2 = W::open(vec![]);
    assert_eq!(z(&w2), 120, "not kept");
    drop(w2);
    let ctrl = egui::Modifiers { ctrl: true, command: true, ..Default::default() };
    let key = |w: &mut W, key: egui::Key| {
        for pressed in [true, false] {
            w.frame_with(egui::RawInput { events: vec![egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: ctrl }], ..Default::default() }, 0.05);
        }
        w.frames(2);
    };
    key(&mut w, egui::Key::Minus);
    assert_eq!((z(&w), w.app.t_prefs().text), (110, 110));
    for _ in 0..15 {
        key(&mut w, egui::Key::Plus);
    }
    assert_eq!((z(&w), w.app.t_prefs().text), (200, 200), "past the largest size");
    key(&mut w, egui::Key::Num0);
    assert_eq!((z(&w), w.app.t_prefs().text), (100, 100));
}
