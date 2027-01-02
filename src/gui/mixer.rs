//! The colour mixer's sliders (Post-processing and Timelapse): hue, saturation
//! or brightness of eight colours, each rail painted in what the slider makes
//! of its colour; and "Pick in the picture", which finds the colours to change.

use super::tr;
use crate::mixer::{self as mix, Mixer};
use egui::{Color32, Rect};

/// The colours' names, in the order of `mixer::COLOURS`.
pub const NAMES: [&str; mix::N] = ["Red", "Orange", "Yellow", "Green", "Aqua", "Blue", "Purple", "Magenta"]; // tr
/// What the sliders change, in the order of `mixer::HUE` …; the last: all three under each other.
pub const TABS: [&str; 4] = ["Hue", "Saturation", "Brightness", "All"]; // tr

fn tab_id() -> egui::Id {
    egui::Id::unique("mixer_tab")
}
/// The sliders on show (one choice for every mixer): an index into `TABS`.
pub fn tab(ctx: &egui::Context) -> usize {
    ctx.data(|d| d.get_temp(tab_id())).unwrap_or(mix::SAT)
}

/// The mixer, folded away. `pick`: whether colours are being picked in the
/// picture (None: no picture to pick in).
pub fn controls(ui: &mut egui::Ui, m: &mut Mixer, id: &str, pick: Option<&mut bool>) {
    let title = if mix::used(m) { format!("{} •", tr("Colour mixer")) } else { tr("Colour mixer").to_string() };
    egui::CollapsingHeader::new(title).id_salt(format!("{id}_mix")).default_open(false).show(ui, |ui| {
        let mut t = tab(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            for (k, name) in TABS.iter().enumerate() {
                let edited = k < 3 && m.iter().any(|c| c[k] != 0.0);
                let name = if edited { format!("{} •", tr(name)) } else { tr(name).to_string() };
                if ui.selectable_label(t == k, name).clicked() {
                    t = k;
                    ui.data_mut(|d| d.insert_temp(tab_id(), k));
                }
            }
        });
        if let Some(pick) = pick {
            if t == 3 {
                *pick = false;
            }
            let b = ui.add_enabled_ui(t < 3, |ui| ui.selectable_label(*pick, tr("◎ Pick in the picture"))).inner;
            let b = b.on_hover_text(tr("Then drag up or down on a colour in the picture: the sliders of the colours found there move, up for more. Click here again when done"));
            if b.on_disabled_hover_text(tr("Choose Hue, Saturation or Brightness first")).clicked() {
                *pick = !*pick;
            }
        }
        for k in if t < 3 { t..t + 1 } else { 0..3 } {
            if t == 3 {
                ui.label(egui::RichText::new(tr(TABS[k])).strong());
            }
            egui::Grid::new(format!("{id}_mix{k}")).num_columns(2).show(ui, |ui| {
                for i in 0..mix::N {
                    ui.label(tr(NAMES[i]));
                    rail_slider(ui, &mut m[i][k], i, k);
                    ui.end_row();
                }
            });
        }
        ui.label(egui::RichText::new(tr("Nearly grey areas are left alone: in a dark sky their colour is mostly noise.")).weak().size(12.0));
        if ui.add_enabled(mix::used(m), egui::Button::new(tr("Reset the colour mixer")).small()).clicked() {
            *m = Mixer::default();
        }
    });
}

/// A slider −100 … 100 whose rail shows what it makes of colour `i`.
fn rail_slider(ui: &mut egui::Ui, v: &mut f64, i: usize, kind: usize) {
    let mut pc = (*v * 100.0).round();
    // Longer than the other sliders, as far as the column allows: eight fine settings.
    let width = (ui.available_width() - 70.0).clamp(100.0, 220.0);
    ui.spacing_mut().slider_width = width;
    let r = ui.add(egui::Slider::new(&mut pc, -100.0..=100.0).step_by(1.0).max_decimals(0).handle_shape(egui::style::HandleShape::Circle));
    if r.changed() {
        *v = pc / 100.0;
    }
    // Over egui's own rail (the response also covers the value box beside it).
    let left = Rect::from_min_size(r.rect.min, egui::vec2(width, r.rect.height()));
    // egui's own travel for a round knob, so that the knob stays under the pointer.
    let margin = ui.text_style_height(&egui::TextStyle::Body).max(ui.spacing().interact_size.y) / 2.5;
    let rail = Rect::from_center_size(left.center(), egui::vec2(left.width() - 2.0 * margin, 7.0));
    let col = |t: f32| {
        let c = mix::rail(i, kind, 2.0 * t as f64 - 1.0).map(|v| (v * 255.0).round() as u8);
        let c = Color32::from_rgb(c[0], c[1], c[2]);
        if ui.is_enabled() { c } else { c.gamma_multiply(0.4) }
    };
    const STEPS: usize = 16;
    let mut mesh = egui::Mesh::default();
    for s in 0..=STEPS {
        let t = s as f32 / STEPS as f32;
        let x = egui::lerp(rail.x_range(), t);
        mesh.colored_vertex(egui::pos2(x, rail.top()), col(t));
        mesh.colored_vertex(egui::pos2(x, rail.bottom()), col(t));
        if s > 0 {
            let n = 2 * s as u32;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n, n + 1);
        }
    }
    let p = ui.painter();
    p.rect_filled(left.shrink2(egui::vec2(0.0, 1.0)), 0.0, ui.visuals().panel_fill);
    p.add(mesh);
    let x = |t: f32| egui::lerp(rail.x_range(), t);
    // The middle (unchanged), then the knob.
    p.vline(x(0.5), (rail.bottom() + 1.0)..=(rail.bottom() + 4.0), ui.visuals().widgets.noninteractive.fg_stroke);
    let s = ui.style().interact(&r);
    p.circle(egui::pos2(x((*v as f32 + 1.0) / 2.0), rail.center().y), 6.5, Color32::from_gray(if ui.visuals().dark_mode { 225 } else { 250 }), egui::Stroke::new(s.fg_stroke.width.max(1.5), Color32::from_gray(40)));
    super::dflt(r, v, 0.0);
}

/// Picking in the picture: the drag going on.
#[derive(Clone, Copy)]
pub struct Drag {
    from_y: f32,
    parts: [f32; mix::N],
    start: Mixer,
}

/// A drag of this many points moves the main colour's slider from 0 to an end.
const DRAG: f32 = 200.0;

impl Drag {
    /// Starts at height `y` on a pixel with these parts of the colours; None on grey.
    pub fn new(y: f32, parts: [f32; mix::N], start: Mixer) -> Option<Self> {
        let top = parts.iter().copied().fold(0.0, f32::max);
        (top > 0.15).then(|| Self { from_y: y, parts: parts.map(|p| p / top), start })
    }
    /// The mixer with the pointer at height `y`: the colours found move, each
    /// by its part.
    pub fn at(&self, y: f32, kind: usize) -> Mixer {
        let mut m = self.start;
        for (c, p) in m.iter_mut().zip(self.parts) {
            if p > 0.05 {
                c[kind] = ((c[kind] + ((self.from_y - y) / DRAG * p) as f64).clamp(-1.0, 1.0) * 100.0).round() / 100.0;
            }
        }
        m
    }
}

/// The colours found at a place, for the hint at the pointer: "Blue 80 %, Aqua 20 %".
pub fn describe(parts: [f32; mix::N]) -> String {
    let mut v: Vec<(usize, f32)> = parts.iter().copied().enumerate().filter(|p| p.1 > 0.05).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    if v.first().is_none_or(|p| p.1 <= 0.15) {
        return tr("nearly grey: nothing to change here").into();
    }
    let sum: f32 = v.iter().map(|p| p.1).sum();
    v.iter().map(|&(i, p)| format!("{} {:.0} %", tr(NAMES[i]), 100.0 * p / sum)).collect::<Vec<_>>().join(", ")
}
