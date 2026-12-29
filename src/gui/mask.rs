//! The sky / foreground mask with its two looks, painted with a brush on the
//! shown image or detected automatically. Shared by the Post-processing and
//! Timelapse tabs.
//!
//! The mask is greyscale, as a layer mask in GIMP or Photoshop: 1 = sky,
//! 0 = foreground, values between mix the two looks. The brush has a size, a
//! softness (how much of its radius fades out) and a strength (how far one
//! stroke moves the mask towards sky or foreground; going over the same place
//! again within one stroke does not add up).
//!
//! The mask lies on the source image (before turning and cropping); painting
//! and the overlay go through `finish::source_point`, so the mask stays on the
//! same part of the picture when the image is turned or cropped.

use crate::gui::i18n::tr;
use super::Shown;
use crate::finish::{self, FinishParams, Local, Mask};
use crate::image::Img;
use egui::{Color32, Stroke};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

/// The overlay is drawn at most this wide.
const OVERLAY_W: usize = 800;

/// What the overlay was made for: mask revision, turn and crop, sizes.
type OverlayKey = (u64, [u64; 8], (usize, usize), (usize, usize));

/// The brush size, softness and strength a mask editor starts with (% of the
/// width, % of the radius, %), the sky circle and its soft edge (% of the radius).
const BRUSH: f64 = 4.0;
const SOFTNESS: f64 = 50.0;
const STRENGTH: f64 = 100.0;
const SKY_RADIUS: f64 = 85.0;
const CIRCLE_EDGE: f64 = 6.0;
/// The soft edge given to a detected sky (fraction of the width, as the old default).
const DETECT_SOFT: f64 = 0.02;

/// A brush stroke in progress: the mask before it, how far each cell has been
/// moved so far (0 … 1) and towards which value.
struct PaintStroke {
    layer: usize,
    base: Mask,
    reach: Vec<f32>,
    target: f32,
}

pub struct MaskEditor {
    pub local: Local,
    /// Painting with the mouse (the view does not pan with the left button then).
    pub painting: bool,
    /// Show the mask over the image (it is always shown while painting).
    pub show: bool,
    /// Brush radius, % of the shown image's width.
    pub brush: f64,
    /// Brush softness: the outer part of the radius (%) that fades out.
    pub softness: f64,
    /// Brush strength (%): how far one stroke moves the mask.
    pub strength: f64,
    stroke: Option<PaintStroke>,
    rev: u64,
    overlay: Option<(OverlayKey, egui::TextureHandle)>,
    /// A detection running, for the mask (layer) it goes to.
    detecting: Option<(usize, Receiver<Mask>)>,
    /// The mask painted and changed: 0 = sky / foreground, 1 … 3 = masks 3 … 5.
    layer: usize,
    /// A message for the tab's status line (taken by the tab).
    pub message: Option<String>,
    /// A fisheye's image circle (centre x, y and radius, fractions of the width) and
    /// the sky's share of its radius, in percent.
    circle: Option<(f64, f64, f64)>,
    sky_radius: f64,
    /// The circle's soft edge, % of the sky circle's radius.
    circle_edge: f64,
    /// Where the view was last drawn (screen points), for the tests.
    pub view: Option<egui::Rect>,
}

impl MaskEditor {
    pub fn new(show: bool) -> Self {
        Self { local: Local::default(), painting: false, show, brush: BRUSH, softness: SOFTNESS, strength: STRENGTH, stroke: None, rev: 0, overlay: None, detecting: None, layer: 0, message: None, circle: None, sky_radius: SKY_RADIUS, circle_edge: CIRCLE_EDGE, view: None }
    }

    /// Make the masks fit an image of `w × h` (new, empty ones if the shape changed).
    pub fn fit(&mut self, w: usize, h: usize) {
        if !self.local.fits(w, h) {
            self.local.mask = Local::empty_mask(w, h);
            self.rev += 1;
        }
        if self.local.extra.iter().any(|l| (l.mask.h, l.mask.w) != (self.local.mask.h, self.local.mask.w)) {
            self.local.fit_extra();
            self.rev += 1;
        }
    }

    /// Replace the masks and looks (undo, presets).
    pub fn set_local(&mut self, l: Local) {
        if l.mask != self.local.mask {
            self.circle = None;
        }
        self.local = l;
        self.local.fit_extra();
        self.stroke = None;
        self.rev += 1;
    }

    /// Changes whenever a mask changes.
    pub fn rev(&self) -> u64 {
        self.rev
    }

    /// The mask painted: 0 = sky / foreground, 1 … 3 = masks 3 … 5.
    pub fn layer(&self) -> usize {
        self.layer
    }

    /// Paint and change the mask `layer` from now on.
    pub fn set_layer(&mut self, layer: usize) {
        let layer = layer.min(finish::EXTRA_MASKS);
        if layer != self.layer {
            self.layer = layer;
            self.circle = None;
            self.stroke = None;
            self.rev += 1;
        }
    }

    /// The mask of `layer`.
    pub fn mask_of(&self, layer: usize) -> &Mask {
        if layer == 0 { &self.local.mask } else { &self.local.extra[layer - 1].mask }
    }

    fn mask_of_mut(&mut self, layer: usize) -> &mut Mask {
        if layer == 0 { &mut self.local.mask } else { &mut self.local.extra[layer - 1].mask }
    }

    /// The fisheye circle the sky disc came from, the sky's share of its radius (%) and the circle's soft edge (% of the radius).
    pub fn circle_state(&self) -> (Option<(f64, f64, f64)>, f64, f64) {
        (self.circle, self.sky_radius, self.circle_edge)
    }

    /// Restore [`MaskEditor::circle_state`] (projects), after [`MaskEditor::set_local`].
    pub fn set_circle(&mut self, circle: Option<(f64, f64, f64)>, sky_radius: f64, circle_edge: f64) {
        self.circle = circle;
        self.sky_radius = sky_radius;
        self.circle_edge = circle_edge;
    }

    pub fn has_sky(&self) -> bool {
        self.local.mask.any()
    }

    pub fn detecting(&self) -> bool {
        self.detecting.is_some()
    }

    fn set_mask(&mut self, m: Mask) {
        let l = self.layer;
        *self.mask_of_mut(l) = m;
        self.stroke = None;
        self.rev += 1;
    }

    fn fill(&mut self, sky: bool) {
        self.circle = None;
        let (h, w) = (self.local.mask.h, self.local.mask.w);
        self.set_mask(Mask::from_fn(h, w, |_, _| if sky { 1.0 } else { 0.0 }));
    }

    /// Detect the sky in `img` (the source image, any size) in the background.
    pub fn detect(&mut self, img: Arc<Img>) {
        if self.detecting.is_some() {
            return;
        }
        self.fit(img.w, img.h);
        let (rows, cols) = (self.local.mask.h, self.local.mask.w);
        let (tx, rx) = channel();
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(|| Mask::from_bits(&crate::stacker::detect_sky(&img, cols, Some(rows), 0.01).0, DETECT_SOFT));
            let _ = tx.send(r.unwrap_or_else(|_| Mask::new(rows, cols)));
        });
        self.detecting = Some((self.layer, rx));
    }

    /// Sky = a disc inside a fisheye's image circle (found in `img`, the source image).
    pub fn fisheye(&mut self, img: &Img) {
        self.fit(img.w, img.h);
        match crate::finish::fisheye_circle(img) {
            Some(c) => {
                self.circle = Some(c);
                self.apply_circle(img.w, img.h);
                self.message = Some(crate::trf!("Image circle found. Sky = the inner {} % of its radius; the ring outside (horizon, trees) is foreground. Adjust “Sky circle”, raise “Circle edge” for a gradual change, and correct the rest with the brush.", format!("{:.0}", self.sky_radius)));
            }
            None => self.message = Some(tr("No dark corners around a lit circle: this is not a circular fisheye image. Paint the sky with the brush instead.").into()),
        }
    }

    fn apply_circle(&mut self, w: usize, h: usize) {
        if let Some((cx, cy, r)) = self.circle {
            let (rows, cols) = (self.local.mask.h, self.local.mask.w);
            self.set_mask(crate::finish::circle_mask(rows, cols, w, h, cx, cy, r * self.sky_radius / 100.0, self.circle_edge / 100.0));
        }
    }

    /// Take a finished detection.
    pub fn poll(&mut self) {
        if let Some((layer, rx)) = &self.detecting {
            let layer = *layer;
            if let Ok(m) = rx.try_recv() {
                self.detecting = None;
                if (m.h, m.w) == (self.local.mask.h, self.local.mask.w) {
                    let pct = (100.0 * m.coverage()).round();
                    self.circle = None;
                    *self.mask_of_mut(layer) = m;
                    self.stroke = None;
                    self.rev += 1;
                    self.message = Some(crate::trf!("Sky detected: {} % of the image. It is approximate: correct it with the brush (✎ Paint: left button = sky, right button = foreground).", pct));
                }
            }
        }
    }

    /// The mask controls. `source` is the image the sky is detected in (None: not open yet).
    pub fn controls(&mut self, ui: &mut egui::Ui, source: Option<Arc<Img>>) {
        ui.horizontal_wrapped(|ui| {
            let tip = if self.layer == 0 { tr("Paint on the image: left button = sky, right button = foreground, mouse wheel = brush size") } else { tr("Paint on the image: left button = where this mask's look applies, right button = erase, mouse wheel = brush size") };
            ui.toggle_value(&mut self.painting, tr("✎ Paint")).on_hover_text(tip);
            let tip = if self.layer == 0 { tr("Sky tinted blue, foreground orange (always shown while painting)") } else { tr("Mask 3 tinted magenta, mask 4 green, mask 5 red where painted (always shown while painting)") };
            ui.checkbox(&mut self.show, tr("Show mask")).on_hover_text(tip);
        });
        egui::Grid::new(ui.scope_id().with("mask_grid")).num_columns(2).show(ui, |ui| {
            ui.label(tr("Brush size (% width)"));
            super::dflt(ui.add(egui::Slider::new(&mut self.brush, 0.5..=30.0).logarithmic(true)), &mut self.brush, BRUSH);
            ui.end_row();
            ui.label(tr("Brush softness (%)")).on_hover_text(tr("How much of the brush's radius fades out: 0 = a hard edge, 100 = soft all the way from the middle"));
            super::dflt(ui.add(egui::Slider::new(&mut self.softness, 0.0..=100.0).step_by(1.0)), &mut self.softness, SOFTNESS);
            ui.end_row();
            ui.label(tr("Brush strength (%)")).on_hover_text(tr("How far one stroke moves the mask towards sky or foreground. Below 100 % the mask gets values in between, so the two looks mix there. Going over the same place again in one stroke does not add up; a new stroke does"));
            super::dflt(ui.add(egui::Slider::new(&mut self.strength, 1.0..=100.0).step_by(1.0)), &mut self.strength, STRENGTH);
            ui.end_row();
            if self.circle.is_some() {
                ui.label(tr("Sky circle (% radius)"));
                let a = super::dflt(ui.add(egui::Slider::new(&mut self.sky_radius, 30.0..=100.0).step_by(1.0)), &mut self.sky_radius, SKY_RADIUS).on_hover_text(tr("How much of the fisheye's image circle is sky; the ring outside it is foreground. Changing it redraws the mask (brush corrections are lost)")).changed();
                ui.end_row();
                ui.label(tr("Circle edge (% radius)"));
                let b = super::dflt(ui.add(egui::Slider::new(&mut self.circle_edge, 0.0..=100.0).step_by(1.0)), &mut self.circle_edge, CIRCLE_EDGE).on_hover_text(tr("How gradually the sky circle turns into foreground: 0 = a sharp edge, large values a radial gradient. Changing it redraws the mask (brush corrections are lost)")).changed();
                ui.end_row();
                if a || b {
                    if let Some(img) = &source {
                        self.apply_circle(img.w, img.h);
                    }
                }
            }
        });
        let have = self.local.mask.w > 0;
        ui.horizontal_wrapped(|ui| {
            let base = self.layer == 0;
            if ui.add_enabled(have, egui::Button::new(if base { tr("All sky") } else { tr("Fill") })).clicked() {
                self.fill(true);
            }
            if ui.add_enabled(have, egui::Button::new(tr("Invert"))).clicked() {
                let m = self.mask_of(self.layer).inverted();
                self.circle = None;
                self.set_mask(m);
            }
            if ui.add_enabled(have, egui::Button::new(tr("Clear"))).on_hover_text(if base { tr("Everything foreground") } else { tr("Nothing: the mask's look applies nowhere") }).clicked() {
                self.fill(false);
            }
            if ui.add_enabled(source.is_some(), egui::Button::new(tr("◯ Fisheye circle"))).on_hover_text(tr("For a circular fisheye pointing up (all-sky): sky = a disc inside the image circle, the ring outside it foreground")).clicked() {
                if let Some(img) = &source {
                    self.fisheye(img);
                }
            }
            let t = if self.detecting.is_some() { tr("Detecting…") } else { tr("◎ Detect sky") };
            if ui.add_enabled(source.is_some() && self.detecting.is_none(), egui::Button::new(t)).on_hover_text(tr("Find the sky automatically (sky at the top), then correct it with the brush")).clicked() {
                if let Some(img) = source {
                    self.detect(img);
                }
            }
        });
        if self.local.mask.w > 0 {
            let pct = format!("{:.0}", 100.0 * self.mask_of(self.layer).coverage());
            let t = if self.layer == 0 { crate::trf!("Sky: {} % of the image.", pct) } else { crate::trf!("Mask {}: {} % of the image.", self.layer + 2, pct) };
            ui.label(egui::RichText::new(t).weak().size(12.0));
        }
    }

    /// While painting, the mouse wheel over the view sets the brush size instead of
    /// zooming. Call before drawing the view.
    pub fn wheel(&mut self, ui: &mut egui::Ui) {
        if self.painting && ui.rect_contains_pointer(ui.available_rect_before_wrap()) {
            let dy = ui.input(|i| i.smooth_scroll_delta.y);
            if dy != 0.0 {
                self.brush = (self.brush * 1.15f64.powf((dy / 50.0) as f64)).clamp(0.5, 30.0);
                ui.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
            }
        }
    }

    /// The overlay for a shown image of `out` (w, h) showing `geometry(source, geo)`,
    /// the source being `src` (w, h). None when the mask is not shown.
    pub fn overlay(&mut self, ctx: &egui::Context, src: (usize, usize), geo: &FinishParams, out: (usize, usize)) -> Option<egui::TextureHandle> {
        if !(self.show || self.painting) || self.local.mask.is_empty() {
            return None;
        }
        let g = [geo.quarter as u64, geo.flip_h as u64, geo.angle.to_bits(), geo.auto_crop as u64, geo.crop[0].to_bits(), geo.crop[1].to_bits(), geo.crop[2].to_bits(), geo.crop[3].to_bits()];
        let key = (self.rev, g, src, out);
        if self.overlay.as_ref().is_none_or(|(k, _)| *k != key) {
            let ow = out.0.clamp(1, OVERLAY_W);
            let oh = ((out.1 as f64 * ow as f64 / out.0.max(1) as f64).round() as usize).max(1);
            let (gw, gh) = finish::geometry_size(src.0, src.1, geo);
            let m = self.mask_of(self.layer);
            // Sky blue and foreground orange; masks 3 … 5 in their own colour where painted.
            let (lo, hi) = if self.layer == 0 { ([255.0, 150.0, 40.0, 45.0], [60.0, 120.0, 255.0, 70.0]) } else {
                let c = LAYER_COLOURS[self.layer - 1];
                ([c[0], c[1], c[2], 0.0], [c[0], c[1], c[2], 95.0])
            };
            let mut rgba = vec![0u8; ow * oh * 4];
            for y in 0..oh {
                for x in 0..ow {
                    let (sx, sy) = finish::source_point(src.0, src.1, geo, (x as f64 + 0.5) * gw as f64 / ow as f64, (y as f64 + 0.5) * gh as f64 / oh as f64);
                    let mx = ((sx / src.0 as f64 * m.w as f64) as usize).min(m.w - 1);
                    let my = ((sy / src.1 as f64 * m.h as f64) as usize).min(m.h - 1);
                    let c = mix_rgba(lo, hi, m.at(my, mx));
                    rgba[(y * ow + x) * 4..][..4].copy_from_slice(&c);
                }
            }
            let t = ctx.load_texture("mask_overlay", egui::ColorImage::from_rgba_unmultiplied([ow, oh], &rgba), egui::TextureOptions::NEAREST);
            self.overlay = Some((key, t));
        }
        self.overlay.as_ref().map(|(_, t)| t.clone())
    }

    /// Brush outline and painting on the view `s` (see `overlay` for the sizes).
    pub fn input(&mut self, ui: &egui::Ui, s: &Shown, src: (usize, usize), geo: &FinishParams, out: (usize, usize)) {
        self.view = Some(s.rect);
        let (pd, sd) = ui.input(|i| (i.pointer.primary_down(), i.pointer.secondary_down()));
        if !(pd || sd) {
            self.stroke = None;
        }
        if !self.painting || self.local.mask.is_empty() {
            return;
        }
        let Some(pos) = s.resp.hover_pos() else { return };
        let r = (self.brush / 100.0 * out.0 as f64) as f32 * s.zoom;
        let p = ui.painter().with_clip_rect(s.rect);
        p.circle_stroke(pos, r, Stroke::new(1.5, Color32::LIGHT_BLUE));
        if self.softness > 0.0 {
            p.circle_stroke(pos, r * (1.0 - self.softness as f32 / 100.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(173, 216, 230, 110)));
        }
        if (pd || sd) && s.resp.is_pointer_button_down_on() {
            let (x, y) = s.to_image(pos);
            self.dab(x - 0.5, y - 0.5, src, geo, out, pd);
        }
    }

    /// Paint one round brush stroke at (x, y) of the shown image (continuous pixel
    /// coordinates of an `out`-sized image): towards sky if `sky`, else foreground.
    pub fn paint(&mut self, x: f64, y: f64, src: (usize, usize), geo: &FinishParams, out: (usize, usize), sky: bool) {
        self.stroke = None;
        self.dab(x, y, src, geo, out, sky);
        self.stroke = None;
    }

    /// One dab of the current stroke (a new stroke starts when there is none or
    /// it went the other way).
    fn dab(&mut self, x: f64, y: f64, src: (usize, usize), geo: &FinishParams, out: (usize, usize), sky: bool) {
        let target = if sky { 1.0 } else { 0.0 };
        let layer = self.layer;
        if self.stroke.as_ref().is_none_or(|s| s.target != target || s.layer != layer) {
            let base = self.mask_of(layer).clone();
            self.stroke = Some(PaintStroke { layer, reach: vec![0.0; base.len()], base, target });
        }
        let (gw, gh) = finish::geometry_size(src.0, src.1, geo);
        let (sx, sy) = finish::source_point(src.0, src.1, geo, x * gw as f64 / out.0.max(1) as f64, y * gh as f64 / out.1.max(1) as f64);
        let (mh, mw) = (self.local.mask.h, self.local.mask.w);
        let k = mw as f64 / src.0.max(1) as f64;
        let (cx, cy) = (sx * k, sy * mh as f64 / src.1.max(1) as f64);
        let rr = (self.brush / 100.0 * gw as f64 * k).max(0.5);
        let soft = (self.softness / 100.0).clamp(0.0, 1.0);
        let strength = (self.strength / 100.0).clamp(0.0, 1.0) as f32;
        let st = self.stroke.as_mut().unwrap();
        let cells = if layer == 0 { self.local.mask.cells_mut() } else { self.local.extra[layer - 1].mask.cells_mut() };
        let mut changed = false;
        for r in ((cy - rr).floor().max(0.0) as usize)..((cy + rr).ceil().max(0.0) as usize).min(mh) {
            for c in ((cx - rr).floor().max(0.0) as usize)..((cx + rr).ceil().max(0.0) as usize).min(mw) {
                let d = ((c as f64 + 0.5 - cx).powi(2) + (r as f64 + 0.5 - cy).powi(2)).sqrt() / rr;
                if d > 1.0 {
                    continue;
                }
                let a = brush_falloff(d, soft) as f32 * strength;
                let i = r * mw + c;
                if a <= st.reach[i] {
                    continue;
                }
                st.reach[i] = a;
                let b = st.base.at(r, c);
                let v = ((b + (target - b) * a).clamp(0.0, 1.0) * 255.0).round() as u8;
                if cells[i] != v {
                    cells[i] = v;
                    changed = true;
                }
            }
        }
        if changed {
            self.rev += 1;
        }
    }
}

/// How strongly a brush works at `d` (0 = its centre, 1 = its edge) with the
/// outer `soft` part of its radius fading out (smoothly, as a soft brush).
pub fn brush_falloff(d: f64, soft: f64) -> f64 {
    if soft <= 0.0 || d <= 1.0 - soft {
        return if d <= 1.0 { 1.0 } else { 0.0 };
    }
    let t = ((1.0 - d) / soft).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A label for the look chooser: masks 3 … 5 (`layer` 1 … 3) in their colour.
pub fn target_text(text: String, layer: usize) -> egui::RichText {
    let t = egui::RichText::new(text);
    if (1..=LAYER_COLOURS.len()).contains(&layer) {
        let c = LAYER_COLOURS[layer - 1];
        t.color(Color32::from_rgb(c[0] as u8, c[1] as u8, c[2] as u8))
    } else {
        t
    }
}

/// The colours of masks 3, 4 and 5: magenta, green, red.
pub const LAYER_COLOURS: [[f32; 3]; 3] = [[230.0, 40.0, 230.0], [40.0, 220.0, 70.0], [240.0, 40.0, 40.0]];

/// The overlay colour for a mask value `v`: `a` at 0, `b` at 1, mixed between.
fn mix_rgba(a: [f32; 4], b: [f32; 4], v: f32) -> [u8; 4] {
    [0, 1, 2, 3].map(|k| (a[k] + (b[k] - a[k]) * v).round() as u8)
}
