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

fn rect_of(n: &Node) -> Option<egui::Rect> {
    let b = n.bounds()?;
    Some(egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32)))
}

impl W {
    fn new(paths: Vec<String>, cfg: &std::path::Path) -> Self {
        std::env::set_var("PANOSTITCH_CONFIG", cfg);
        std::env::set_var("PANOSTITCH_LANG", "en");
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let app = App::with_context(&ctx, paths);
        let mut w = Self { ctx, app, t: 0.0, nodes: vec![] };
        w.frames(3);
        w
    }
    fn frame(&mut self, events: Vec<egui::Event>, dt: f64) {
        self.t += dt;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1700.0, 1000.0))), time: Some(self.t), events, ..Default::default() };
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
            assert!(t.elapsed() < Duration::from_secs(120), "timed out waiting for {what}");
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
    /// Click the button labelled `label`.
    fn button(&mut self, label: &str) {
        let r = self.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(label)).and_then(|(_, n)| rect_of(n));
        let r = r.unwrap_or_else(|| panic!("no button {label:?}; buttons: {:?}", self.nodes.iter().filter(|(_, n)| n.role() == Role::Button).filter_map(|(_, n)| n.label()).collect::<Vec<_>>()));
        self.click(r.center());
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
    let cfg = tempfile::tempdir().unwrap();
    let mut w = W::new(vec![], cfg.path());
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
/// sloping line, ⊙ Centre a point turns the view to the point. And the sliders
/// shown with a panorama loaded reset too.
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
    let cfg = tempfile::tempdir().unwrap();
    let mut w = W::new(paths, cfg.path());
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

    // Every slider shown with the panorama (projection, vignetting, exposure …).
    let n = w.double_click_sliders("stitch tab with a panorama", false);
    assert!(n > 10, "{n} sliders");
}
