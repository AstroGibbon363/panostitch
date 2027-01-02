//! The window (egui): the "Panorama stitcher" and "Star stacking" tabs, a
//! zoomable image view, and native file dialogs.

pub mod combine;
pub mod dialogs;
pub mod engine_text;
pub mod finish;
pub mod help;
pub mod i18n;
mod i18n_es;
mod i18n_fr;
mod i18n_pl;
mod i18n_table;
pub mod logo;
pub mod mask;
mod matchpack;
pub mod mixer;
pub mod notes;
pub mod playback;
pub mod savebox;
pub mod sections;
pub mod stack;
pub mod stitch;
pub mod timelapse;
pub mod tour;
pub mod welcome;

use i18n::tr;
use crate::image::Img;
use egui::{Color32, Pos2, Rect, Sense, Vec2};

/// Upload an image as a texture (8-bit, clamped).
/// A texture of `img`, reduced if it is larger than the graphics card allows
/// (often 4096 or 8192 px on older or built-in graphics). It is drawn into the
/// same rectangle either way, so only the on-screen sharpness changes.
pub fn texture(ctx: &egui::Context, name: &str, img: &Img) -> egui::TextureHandle {
    let max = ctx.input(|i| i.max_texture_side).clamp(1024, 16384);
    let small;
    let img = if img.w.max(img.h) > max {
        small = crate::image::resize(img, (max as f64 - 1.0) / img.w.max(img.h) as f64);
        &small
    } else {
        img
    };
    let bytes = crate::io::to_rgb8(img);
    ctx.load_texture(name, egui::ColorImage::from_rgb([img.w, img.h], &bytes), egui::TextureOptions::LINEAR)
}

/// Zoom and pan of an image view. Image coordinates are 1-based pixels of the
/// "full" image; `size` is that full size (w, h).
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub zoom: f32,       // screen px per image px
    pub center: Vec2,    // image coords at the view centre
    pub fit: bool,
}

impl Default for View {
    fn default() -> Self {
        Self { zoom: 1.0, center: Vec2::ZERO, fit: true }
    }
}

pub struct Shown {
    pub rect: Rect,
    pub resp: egui::Response,
    pub zoom: f32,
    pub center: Vec2,
}

impl Shown {
    /// Image (1-based, continuous) → screen.
    pub fn to_screen(&self, x: f64, y: f64) -> Pos2 {
        let c = self.rect.center();
        Pos2::new(c.x + (x as f32 - self.center.x) * self.zoom, c.y + (y as f32 - self.center.y) * self.zoom)
    }
    pub fn to_image(&self, p: Pos2) -> (f64, f64) {
        let c = self.rect.center();
        (((p.x - c.x) / self.zoom + self.center.x) as f64, ((p.y - c.y) / self.zoom + self.center.y) as f64)
    }
    /// The visible part in image coordinates (x0, x1, y0, y1).
    pub fn visible(&self) -> (f64, f64, f64, f64) {
        let (a, b) = (self.to_image(self.rect.min), self.to_image(self.rect.max));
        (a.0, b.0, a.1, b.1)
    }
}

/// Draw `tex` covering the image box `[x0, x1] × [y0, y1]` (image coordinates)
/// inside a view of an image of `size`. Left-drag pans (unless `pan` is false), wheel zooms.
pub fn image_view(ui: &mut egui::Ui, view: &mut View, size: (f64, f64), layers: &[(&egui::TextureHandle, [f64; 4])], pan: bool) -> Shown {
    let avail = ui.available_size().max(Vec2::splat(50.0));
    let (resp, painter) = ui.allocate_painter(avail, Sense::click_and_drag());
    let rect = resp.rect;
    painter.rect_filled(rect, 0.0, Color32::from_gray(32));
    let (w, h) = (size.0.max(1.0) as f32, size.1.max(1.0) as f32);
    if view.fit {
        view.zoom = (rect.width() / w).min(rect.height() / h);
        view.center = Vec2::new(w / 2.0 + 0.5, h / 2.0 + 0.5);
        view.fit = false;
    }
    if resp.hovered() {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy != 0.0 {
            if let Some(p) = resp.hover_pos() {
                let k = (dy / 200.0).exp();
                let before = Vec2::new((p.x - rect.center().x) / view.zoom, (p.y - rect.center().y) / view.zoom) + view.center;
                view.zoom = (view.zoom * k).clamp(0.005, 64.0);
                let after = Vec2::new((p.x - rect.center().x) / view.zoom, (p.y - rect.center().y) / view.zoom) + view.center;
                view.center += before - after;
            }
        }
    }
    if pan && resp.dragged_by(egui::PointerButton::Primary) && !ui.input(|i| i.modifiers.ctrl) {
        view.center -= resp.drag_delta() / view.zoom;
    }
    if resp.dragged_by(egui::PointerButton::Middle) {
        view.center -= resp.drag_delta() / view.zoom;
    }
    let shown = Shown { rect, resp, zoom: view.zoom, center: view.center };
    let p = painter.with_clip_rect(rect);
    for (tex, b) in layers {
        let r = Rect::from_min_max(shown.to_screen(b[0], b[2]), shown.to_screen(b[1], b[3]));
        p.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    }
    shown
}

pub fn zoom_by(view: &mut View, k: f32) {
    view.zoom = (view.zoom * k).clamp(0.005, 64.0);
}

/// The display mode of a preview with Low / High cut-offs, as Siril's (only the
/// view changes). `processed`: offer "As saved" first, which shows the
/// preview with the tab's own stretch (`*processed == true`). Returns true when
/// something changed.
pub fn view_stretch_ui(ui: &mut egui::Ui, id: &str, v: &mut crate::finish::ViewStretch, mut processed: Option<&mut bool>) -> bool {
    use crate::finish::Display;
    let before = (*v, processed.as_deref().copied());
    let as_processed = processed.as_deref().copied().unwrap_or(false);
    let offers_processed = processed.is_some();
    let name = |m: Display| if offers_processed && m == Display::Linear { tr("Linear") } else { tr(m.name()) };
    // Compound widgets (a slider with its value, the combo box) are laid out in
    // a row of their own, so a wrapping toolbar does not move them to the next
    // line: they would run past the panel's edge, hidden under the side panel.
    // Start a new line when the rest of this one is too short.
    let room = |ui: &mut egui::Ui, w: f32| {
        if ui.available_size_before_wrap().x < w {
            ui.end_row();
        }
    };
    let text_w = |ui: &egui::Ui, t: &str| egui::WidgetText::from(t).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Button).size().x;
    let combo_w = ui.spacing().combo_width.max(text_w(ui, if as_processed { tr("As saved") } else { name(v.mode) }) + 30.0);
    room(ui, text_w(ui, tr("View")) + combo_w + 2.0 * ui.spacing().item_spacing.x);
    ui.label(tr("View"));
    egui::ComboBox::from_id_salt(id).selected_text(if as_processed { tr("As saved") } else { name(v.mode) }).show_ui(ui, |ui| {
        if let Some(p) = processed.as_deref_mut() {
            if ui.selectable_label(*p, tr("As saved")).on_hover_text(tr("What the file will hold: the stretched picture, or the linear data brightened for the screen (the line above the picture says which)")).clicked() {
                *p = true;
            }
        }
        for m in Display::ALL {
            if ui.selectable_label(!as_processed && v.mode == m, name(m)).clicked() {
                v.mode = m;
                if let Some(p) = processed.as_deref_mut() {
                    *p = false;
                }
            }
        }
    }).response.on_hover_text(tr("How the picture is shown on the screen, as Siril's display modes. Only the screen changes, never the file. Low and High set the range of values shown."));
    let as_processed = processed.as_deref().copied().unwrap_or(false);
    // Shown as it is saved there is no range to set (unless one was set before).
    let as_is = !offers_processed && v.plain();
    if !as_processed && !as_is && v.has_range() {
        ui.spacing_mut().slider_width = 90.0;
        let tip = tr("Low: values below it are shown black. High: values above it are shown white. For faint linear data try High around 0.01–0.1.");
        // slider + its value (up to "0.00001") + its name
        let slider_w = |ui: &egui::Ui, t: &str| 90.0 + text_w(ui, "0.000001") + text_w(ui, t) + 4.0 * ui.spacing().item_spacing.x;
        // The name before its slider (as "Display" before its menu), slider and value kept together.
        room(ui, slider_w(ui, tr("Low")));
        ui.label(tr("Low")).on_hover_text(tip);
        dflt(ui.add(egui::Slider::new(&mut v.low, 0.0..=1.0).logarithmic(true).smallest_positive(1e-5).max_decimals(5)), &mut v.low, 0.0).on_hover_text(tip);
        room(ui, slider_w(ui, tr("High")) + 30.0);
        ui.label(tr("High")).on_hover_text(tip);
        dflt(ui.add(egui::Slider::new(&mut v.high, 0.0..=1.0).logarithmic(true).smallest_positive(1e-4).max_decimals(5)), &mut v.high, 1.0).on_hover_text(tip);
        if v.low >= v.high {
            v.low = (v.high * 0.5).max(0.0);
        }
        if (v.low != 0.0 || v.high != 1.0) && ui.small_button("↺").on_hover_text(tr("Low 0, High 1")).clicked() {
            (v.low, v.high) = (0.0, 1.0);
        }
    }
    // A view of its own: the file looks different, and the stretch set in the panel does not show.
    if !as_processed && (offers_processed || !v.plain()) {
        let t = if offers_processed { tr("view only: the file looks different, and stretch changes do not show here") } else { tr("view only: the file looks different") };
        room(ui, text_w(ui, t) + ui.spacing().item_spacing.x);
        ui.colored_label(Color32::from_rgb(230, 150, 30), t);
    }
    (*v, processed.as_deref().copied()) != before
}

/// One line over a result: what the file will hold and how the picture shown
/// relates to it (`as_saved`: the View menu is on As saved).
pub fn saved_caption(ui: &mut egui::Ui, linear: bool, as_saved: bool) {
    let text = match (linear, as_saved) {
        (false, true) => tr("Shown as it will be saved: the stretched picture."),
        (true, true) => tr("The file will hold the linear data (unstretched, dark in ordinary viewers). Shown brightened for the screen only."),
        (false, false) => tr("The file will hold the stretched picture (View: As saved shows it)."),
        (true, false) => tr("The file will hold the linear data (unstretched, dark in ordinary viewers). View: As saved shows it brightened."),
    };
    ui.label(egui::RichText::new(text).weak().size(12.0));
}

/// The linear data as "As saved" shows it: brightened for the screen.
pub fn linear_shown(img: &crate::image::Img) -> crate::image::Img {
    crate::finish::display_view(img, crate::finish::ViewStretch { mode: crate::finish::Display::AutoStretch, ..Default::default() }, img)
}

/// What saving linear or stretched means (the same words in every tab).
pub fn save_kind_tip(linear: bool) -> &'static str {
    if linear {
        tr("Linear: the light as measured, for further processing (Post-processing tab, Siril, PixInsight). It looks dark in ordinary viewers. Use FITS, XISF or TIFF.")
    } else {
        tr("Stretched: the image as shown, brightened and ready to view and share. Further processing works less well on it.")
    }
}

/// The file name and its folder under a path field, which shows only the
/// start of a long path (its whole on hover).
pub fn path_note(ui: &mut egui::Ui, path: &str) {
    let path = path.trim();
    if path.is_empty() {
        return;
    }
    let p = std::path::Path::new(path);
    let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let dir = p.parent().map(|d| d.to_string_lossy().to_string()).filter(|d| !d.is_empty());
    let text = match dir {
        Some(d) => crate::trf!("→ {} in {}", name, d),
        None => format!("→ {name}"),
    };
    ui.add(egui::Label::new(egui::RichText::new(text).weak().size(12.0)).wrap()).on_hover_text(path);
}

/// `x` kept within lo…hi; when the range is empty (lo > hi: points or frame
/// edges closer than the margin), its middle. (`f64::clamp` stops the program then.)
pub fn clamp_safe(x: f64, lo: f64, hi: f64) -> f64 {
    if lo <= hi { x.clamp(lo, hi) } else { (lo + hi) / 2.0 }
}

/// A slider with a label (row of a grid); a double-click sets `default`.
pub fn slider<N: egui::emath::Numeric>(ui: &mut egui::Ui, label: &str, v: &mut N, r: std::ops::RangeInclusive<N>, step: f64, default: N) -> bool {
    ui.label(label);
    let c = dflt(ui.add(egui::Slider::new(v, r).step_by(step)), v, default).changed();
    ui.end_row();
    c
}

/// A double-click on a slider (or a value box) sets `v` back to `default`; the
/// response then reports a change, so the preview and undo follow. Issue #2.
pub fn dflt<T: Copy + PartialEq>(r: egui::Response, v: &mut T, default: T) -> egui::Response {
    let mut r = r;
    if double_clicked(&r) && *v != default {
        *v = default;
        r.mark_changed();
    }
    r
}

/// egui's slider rail senses drags only, so it never reports a click, nor a
/// double-click: there the second click is the end of a "drag" that did not move,
/// which egui's pointer counts as the second click of a double-click. (Value
/// boxes and text fields sense clicks and report it themselves.)
fn double_clicked(r: &egui::Response) -> bool {
    r.double_clicked() || (r.drag_stopped() && r.ctx.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary)))
}

/// Two clicks count as a double-click within this time: macOS's and Windows'
/// default (egui's own 0.3 s missed an ordinary double-click on a Mac).
pub const DOUBLE_CLICK_S: f64 = 0.5;

/// A combo box over named values (row of a grid).
pub fn combo<T: Copy + PartialEq>(ui: &mut egui::Ui, label: &str, v: &mut T, all: &[T], name: impl Fn(T) -> &'static str) -> bool {
    ui.label(label);
    let before = *v;
    // The choices' names are translated here (they come from the engine in English).
    egui::ComboBox::from_id_salt(label).selected_text(tr(name(*v))).show_ui(ui, |ui| {
        for &o in all {
            ui.selectable_value(v, o, tr(name(o)));
        }
    });
    ui.end_row();
    *v != before
}

/// A short summary of a finished job (panorama saved, stack finished, failed …),
/// shown in the tab until it is closed or the next job finishes.
#[derive(Clone, Debug)]
pub struct JobReport {
    pub title: String,
    pub ok: bool,
    pub rows: Vec<(String, String)>,
    /// The file (or folder) made, for "Show in folder".
    pub file: Option<String>,
}

impl JobReport {
    pub fn new(title: impl Into<String>, ok: bool) -> Self {
        Self { title: title.into(), ok, rows: Vec::new(), file: None }
    }
    /// The file the job wrote (adds a "Show in folder" button when it exists).
    pub fn file(mut self, path: &str) -> Self {
        self.file = Some(path.to_string());
        self
    }
    pub fn row(mut self, k: &str, v: impl Into<String>) -> Self {
        self.rows.push((k.to_string(), v.into()));
        self
    }
    /// Draw the report; true when the user closes it.
    pub fn ui(&self, ui: &mut egui::Ui) -> bool {
        let col = if self.ok { Color32::from_rgb(70, 170, 90) } else { Color32::from_rgb(230, 140, 40) };
        let mut close = false;
        egui::Frame::group(ui.style()).stroke(egui::Stroke::new(1.5, col)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.colored_label(col, egui::RichText::new(format!("{} {}", if self.ok { "✔" } else { "✖" }, self.title)).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close = ui.small_button("×").on_hover_text(tr("Close the report")).clicked();
                });
            });
            egui::Grid::new(("report", &self.title)).num_columns(2).spacing([10.0, 2.0]).show(ui, |ui| {
                for (k, v) in &self.rows {
                    ui.label(egui::RichText::new(k).weak());
                    ui.add(egui::Label::new(v).wrap());
                    ui.end_row();
                }
            });
            if let Some(f) = self.file.as_ref().filter(|f| std::path::Path::new(f).exists()) {
                if ui.small_button(tr("Show in folder")).on_hover_text(f.as_str()).clicked() {
                    dialogs::show_in_folder(f);
                }
            }
        });
        close
    }
}

/// A duration for people: "42 s", "3 min 05 s", "1 h 02 min".
pub fn duration(secs: f64) -> String {
    let s = secs.max(0.0);
    if s < 10.0 {
        format!("{s:.1} s")
    } else if s < 60.0 {
        format!("{s:.0} s")
    } else if s < 3600.0 {
        crate::trf!("{} min {} s", (s / 60.0) as u64, format!("{:02}", (s % 60.0) as u64))
    } else {
        crate::trf!("{} h {} min", (s / 3600.0) as u64, format!("{:02}", ((s % 3600.0) / 60.0) as u64))
    }
}

/// A progress bar with the time elapsed and an estimate of the time left.
pub fn progress_bar(ui: &mut egui::Ui, msg: &str, f: f32, start: Option<std::time::Instant>) {
    // Only the percentage in the bar; the message and the times below it, wrapped,
    // so nothing runs off a narrow panel.
    ui.add(egui::ProgressBar::new(f).desired_width(ui.available_width()).text(format!("{:.0} %", 100.0 * f.clamp(0.0, 1.0))));
    if !msg.is_empty() {
        ui.add(egui::Label::new(msg).wrap());
    }
    if let Some(t) = start {
        let el = t.elapsed().as_secs_f64();
        let left = if f > 0.03 && f < 1.0 { crate::trf!(", about {} left", duration((el * (1.0 - f as f64) / f as f64).max(1.0))) } else { String::new() };
        ui.add(egui::Label::new(egui::RichText::new(format!("{} elapsed{left}", duration(el))).weak()).wrap());
    }
}

/// Size of a file on disk, for reports ("38 MB"), or "?" if it cannot be read.
pub fn file_size(path: &str) -> String {
    std::fs::metadata(path).map(|m| crate::sys::gb(m.len() as f64)).unwrap_or_else(|_| "?".into())
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Stitch,
    Stack,
    Finish,
    Timelapse,
}

/// Appearance: light or dark colours, classic or modern look (rounder, roomier),
/// full or simple layout (advanced controls left out, for beginners), night or
/// day photography (Day leaves out what only night-sky photos need).
#[derive(Clone, Copy, PartialEq)]
pub struct Prefs {
    pub dark: bool,
    /// Red night: everything on screen in shades of red on black, to keep the
    /// eyes used to the dark when working outside at night (implies `dark`).
    pub red: bool,
    /// The accent colour (index into `ACCENTS`): the buttons, the selection,
    /// slider rails and links.
    pub accent: u8,
    pub modern: bool,
    pub simple: bool,
    pub night: bool,
    /// Show the welcome window (with the choice of Day / Night) at the start.
    pub welcome: bool,
    /// Show each tab's tour the first time the tab is opened.
    pub tours: bool,
    /// The tabs whose tour was shown (bit per `tour::TourTab`).
    pub tours_seen: u8,
    pub lang: i18n::Lang,
    /// The colour of each kind of mark drawn over the pictures (index into
    /// `MARK_COLOURS`, in the order of `Mark::ALL`).
    pub marks: [u8; Mark::N],
    /// Size of the text and everything else in the window, in percent (`TEXT_SIZES`).
    pub text: u8,
    /// The sections the user has hidden (see `sections`).
    pub hidden: u32,
}

/// The sizes of the text offered, in percent.
pub const TEXT_SIZES: std::ops::RangeInclusive<u8> = 80..=200;

/// A kind of mark drawn over the pictures, in a colour the user can change
/// (a green horizon is hard to see on green northern lights or grass).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Horizon,
    Keypoints,
    Matches,
    Selected,
    Crop,
    SkyGrid,
    AltAz,
    Constellations,
    Trails,
}

impl Mark {
    pub const N: usize = 9;
    pub const ALL: [Mark; Mark::N] = [Mark::Horizon, Mark::Keypoints, Mark::Matches, Mark::Selected, Mark::Crop, Mark::SkyGrid, Mark::AltAz, Mark::Constellations, Mark::Trails];
    pub fn name(self) -> &'static str {
        match self {
            Mark::Horizon => "Horizon line",
            Mark::Keypoints => "Keypoints and stars",
            Mark::Matches => "Matched points",
            Mark::Selected => "Selected photo",
            Mark::Crop => "Crop frame",
            Mark::SkyGrid => "Sky grid",
            Mark::AltAz => "Altitude / azimuth grid",
            Mark::Constellations => "Constellations",
            Mark::Trails => "Satellite trails",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Mark::Horizon => "horizon",
            Mark::Keypoints => "keypoints",
            Mark::Matches => "matches",
            Mark::Selected => "selected",
            Mark::Crop => "crop",
            Mark::SkyGrid => "sky_grid",
            Mark::AltAz => "altaz_grid",
            Mark::Constellations => "constellations",
            Mark::Trails => "trails",
        }
    }
    /// The colour it has until changed (index into `MARK_COLOURS`).
    pub fn default_colour(self) -> u8 {
        match self {
            Mark::Horizon | Mark::Matches | Mark::Trails => 0,
            Mark::Keypoints | Mark::Crop => 1,
            Mark::Selected | Mark::AltAz => 2,
            Mark::SkyGrid => 4,
            Mark::Constellations => 3,
        }
    }
    pub fn defaults() -> [u8; Mark::N] {
        Mark::ALL.map(|m| m.default_colour())
    }
}

/// The colours a mark can have: name and colour. The first five are light
/// (for night skies and dark pictures), the last three dark (for bright ones:
/// a day sky, an overexposed picture).
pub const MARK_COLOURS: [(&str, Color32); 8] = [
    ("Green", Color32::from_rgb(60, 200, 60)),
    ("Yellow", Color32::from_rgb(225, 185, 0)),
    ("Orange", Color32::from_rgb(235, 125, 0)),
    ("Magenta", Color32::from_rgb(210, 55, 210)),
    ("Cyan", Color32::from_rgb(20, 185, 210)),
    ("Dark red", Color32::from_rgb(150, 15, 15)),
    ("Dark blue", Color32::from_rgb(20, 45, 165)),
    ("Black", Color32::from_rgb(15, 15, 15)),
];
/// Accent colours (Appearance ▾). The first is the look as it always was
/// (egui's own blue, or the Modern look's).
pub const ACCENTS: [(&str, Color32); 8] = [
    ("Blue", Color32::from_rgb(51, 120, 217)),
    ("Teal", Color32::from_rgb(0, 150, 140)),
    ("Green", Color32::from_rgb(60, 155, 60)),
    ("Amber", Color32::from_rgb(205, 145, 0)),
    ("Orange", Color32::from_rgb(225, 105, 20)),
    ("Red", Color32::from_rgb(210, 50, 50)),
    ("Pink", Color32::from_rgb(215, 70, 150)),
    ("Violet", Color32::from_rgb(135, 95, 215)),
];

/// A colour mixed with another: `t` = 0 keeps `a`, 1 gives `b`.
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

/// Red night: a colour as red of the same brightness (alpha kept; the
/// channels are premultiplied, so the result stays premultiplied).
pub fn night_red(c: Color32) -> Color32 {
    let l = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
    // A little dimmer than the brightest red, and a trace of green so that
    // dark reds stay apart from black.
    let r = (l * 0.9).round().min(255.0) as u8;
    Color32::from_rgba_premultiplied(r, (l * 0.06).round() as u8, 0, c.a())
}

/// Red night: every shape of this frame (the controls, the marks, the
/// pictures) turned red by its brightness, just before it is drawn. Pictures
/// show only their red channel (a texture's colours cannot be mixed here);
/// for a night sky that is close to its brightness. Nothing saved changes.
pub fn redden_frame(ctx: &egui::Context) {
    use egui::epaint::{Mesh, Shape};
    fn mesh(m: &mut Mesh) {
        for v in &mut m.vertices {
            v.color = night_red(v.color);
        }
    }
    fn shape(s: &mut Shape) {
        match s {
            Shape::Noop | Shape::Callback(_) => {}
            Shape::Vec(v) => v.iter_mut().for_each(shape),
            Shape::Circle(c) => {
                c.fill = night_red(c.fill);
                c.stroke.color = night_red(c.stroke.color);
            }
            Shape::Ellipse(e) => {
                e.fill = night_red(e.fill);
                e.stroke.color = night_red(e.stroke.color);
            }
            Shape::LineSegment { stroke, .. } => stroke.color = night_red(stroke.color),
            Shape::Path(p) => {
                p.fill = night_red(p.fill);
                if let egui::epaint::ColorMode::Solid(c) = &mut p.stroke.color {
                    *c = night_red(*c);
                }
            }
            Shape::Band(b) => {
                b.fill = night_red(b.fill);
                b.stroke.color = night_red(b.stroke.color);
            }
            Shape::Rect(r) => {
                r.fill = night_red(r.fill);
                r.stroke.color = night_red(r.stroke.color);
            }
            Shape::Text(t) => {
                t.fallback_color = night_red(t.fallback_color);
                t.underline.color = night_red(t.underline.color);
                if let Some(c) = &mut t.override_text_color {
                    *c = night_red(*c);
                }
                let g = std::sync::Arc::make_mut(&mut t.galley);
                for row in &mut g.rows {
                    mesh(&mut std::sync::Arc::make_mut(&mut row.row).visuals.mesh);
                }
            }
            Shape::Mesh(m) => mesh(std::sync::Arc::make_mut(m)),
            Shape::QuadraticBezier(b) => {
                b.fill = night_red(b.fill);
                if let egui::epaint::ColorMode::Solid(c) = &mut b.stroke.color {
                    *c = night_red(*c);
                }
            }
            Shape::CubicBezier(b) => {
                b.fill = night_red(b.fill);
                if let egui::epaint::ColorMode::Solid(c) = &mut b.stroke.color {
                    *c = night_red(*c);
                }
            }
        }
    }
    let layers: Vec<egui::LayerId> = ctx.memory(|m| m.layer_ids().collect());
    ctx.graphics_mut(|g| {
        for id in layers {
            if let Some(list) = g.get_mut(id) {
                for i in 0..list.next_idx().0 {
                    list.mutate_shape(egui::layers::ShapeIdx(i), |c| shape(&mut c.shape));
                }
            }
        }
    });
}

/// How many of `MARK_COLOURS` are the light ones.
pub const LIGHT_MARKS: usize = 5;

static MARKS: [std::sync::atomic::AtomicU8; Mark::N] = [const { std::sync::atomic::AtomicU8::new(u8::MAX) }; Mark::N];

/// The colour chosen for a kind of mark.
pub fn mark(m: Mark) -> Color32 {
    let i = MARKS[m as usize].load(std::sync::atomic::Ordering::Relaxed);
    MARK_COLOURS[if (i as usize) < MARK_COLOURS.len() { i } else { m.default_colour() } as usize].1
}
/// The colour chosen for a kind of mark, with transparency (alpha 0–255).
pub fn mark_a(m: Mark, alpha: u8) -> Color32 {
    let c = mark(m);
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
}

/// Which controls a tab shows. Hiding a control never changes its setting:
/// what is hidden keeps working as it was set (see `hidden_note`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Show {
    /// Night photography: the controls for the night sky (star stacking,
    /// plate solving, stretching linear data, FITS / XISF …). Off: Day.
    pub night: bool,
    /// Simple: the advanced controls left out.
    pub simple: bool,
}

impl Default for Show {
    fn default() -> Self {
        Show { night: true, simple: false }
    }
}

impl Show {
    /// The controls only night-sky photos need.
    pub fn night(self) -> bool {
        self.night
    }
    /// The advanced controls.
    pub fn advanced(self) -> bool {
        !self.simple
    }
}

/// The advanced controls of a step: a collapsed "Advanced" section (left out in Simple).
pub fn advanced(ui: &mut egui::Ui, show: Show, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    if show.simple {
        return;
    }
    egui::CollapsingHeader::new(egui::RichText::new(tr("Advanced")).weak()).id_salt(id).default_open(false).show(ui, add);
}

/// The scrolling steps of a right column, back at the top when a report (shown
/// there) has just arrived.
pub fn to_report(area: egui::ScrollArea, has: bool, seen: &mut bool) -> egui::ScrollArea {
    let new = has && !*seen;
    *seen = has;
    if new { area.vertical_scroll_offset(0.0) } else { area }
}

/// One line under a tab's controls in Day mode: which night settings are in
/// use although hidden. Returns true when "show" is clicked (switch to Night).
pub fn hidden_note(ui: &mut egui::Ui, show: Show, in_use: &[&str]) -> bool {
    if show.night || in_use.is_empty() {
        return false;
    }
    let mut go = false;
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(crate::trf!("★ In use, hidden in Day mode: {}.", in_use.join(", "))).weak().size(12.0));
        go = ui.small_button(tr("★ Show (Night)")).on_hover_text(tr("Switch to Night mode, which shows these settings")).clicked();
    });
    go
}

pub fn apply_style(ctx: &egui::Context, p: Prefs) {
    for (k, &c) in p.marks.iter().enumerate() {
        MARKS[k].store(c, std::sync::atomic::Ordering::Relaxed);
    }
    // Pin egui's theme to the choice: otherwise it follows the system's theme, and
    // the colours set here (only on the active theme) were not the ones shown at start.
    let dark = p.dark || p.red;
    let theme = if dark { egui::Theme::Dark } else { egui::Theme::Light };
    ctx.set_theme(theme);
    ctx.set_visuals_of(theme, if dark { egui::Visuals::dark() } else { egui::Visuals::light() });
    ctx.all_styles_mut(|s| {
        let r = if p.modern { 8 } else { 2 };
        for w in [&mut s.visuals.widgets.noninteractive, &mut s.visuals.widgets.inactive, &mut s.visuals.widgets.hovered, &mut s.visuals.widgets.active, &mut s.visuals.widgets.open] {
            w.corner_radius = egui::CornerRadius::same(r);
        }
        s.visuals.window_corner_radius = egui::CornerRadius::same(if p.modern { 10 } else { 6 });
        if p.modern {
            s.spacing.item_spacing = egui::vec2(8.0, 6.0);
            s.spacing.button_padding = egui::vec2(9.0, 4.0);
            s.visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
            s.visuals.selection.bg_fill = egui::Color32::from_rgb(51, 120, 217);
        } else {
            s.spacing.item_spacing = egui::vec2(8.0, 3.0);
            s.spacing.button_padding = egui::vec2(4.0, 1.0);
        }
        // The accent colour (the first leaves the look as it was).
        if p.accent > 0 && !p.red {
            let a = ACCENTS[(p.accent as usize).min(ACCENTS.len() - 1)].1;
            let v = &mut s.visuals;
            if dark {
                v.selection.bg_fill = mix(a, Color32::BLACK, 0.2);
                v.selection.stroke.color = mix(a, Color32::WHITE, 0.8);
                v.hyperlink_color = mix(a, Color32::WHITE, 0.35);
            } else {
                v.selection.bg_fill = mix(a, Color32::WHITE, 0.55);
                v.selection.stroke.color = mix(a, Color32::BLACK, 0.6);
                v.hyperlink_color = mix(a, Color32::BLACK, 0.2);
            }
            // The buttons toned in it too, the background left dark or light.
            let k = if dark { [0.30, 0.42, 0.55] } else { [0.22, 0.32, 0.45] };
            for (w, t) in [(&mut v.widgets.inactive, k[0]), (&mut v.widgets.hovered, k[1]), (&mut v.widgets.active, k[2]), (&mut v.widgets.open, k[1])] {
                w.weak_bg_fill = mix(w.weak_bg_fill, a, t);
                w.bg_fill = mix(w.bg_fill, a, t);
                if w.bg_stroke.width > 0.0 {
                    w.bg_stroke.color = mix(w.bg_stroke.color, a, t);
                }
            }
        }
    });
}

/// The DejaVu fonts shipped with the program (assets/fonts, license included) as
/// fallbacks: egui's own fonts lack the symbols on the buttons (▶ ◐ ⬇ ← ↶ ☾ …).
pub fn install_fonts(ctx: &egui::Context) {
    use std::sync::Arc;
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert("dejavu".into(), Arc::new(egui::FontData::from_static(include_bytes!("../../assets/fonts/DejaVuSans.ttf"))));
    f.font_data.insert("dejavu-mono".into(), Arc::new(egui::FontData::from_static(include_bytes!("../../assets/fonts/DejaVuSansMono.ttf"))));
    if let Some(v) = f.families.get_mut(&egui::FontFamily::Proportional) {
        v.push("dejavu".into());
    }
    if let Some(v) = f.families.get_mut(&egui::FontFamily::Monospace) {
        v.push("dejavu-mono".into());
        v.push("dejavu".into());
    }
    ctx.set_fonts(f);
}

pub use crate::sys::relpath;

pub struct App {
    tab: Tab,
    prefs: Prefs,
    pub stitch: stitch::StitchTab,
    pub stack: stack::StackTab,
    pub finish: finish::FinishTab,
    pub timelapse: timelapse::TimelapseTab,
    /// Why closing the window was held back (shown in a dialog), if it was.
    confirm_close: Option<Vec<String>>,
    allow_close: bool,
    /// The manual, in a window of its own.
    pub help: help::Help,
    /// The welcome window with the choice of Day / Night and a short tour.
    pub welcome: welcome::Welcome,
    /// The hint that the photos look like night-sky photos was closed.
    night_hint_closed: bool,
    /// A tab's short tour.
    pub tour: tour::Tour,
    /// Open each tab's tour at its first opening (the real window; not the headless tests).
    auto_tours: bool,
    /// Widths of the top bar's two parts in the last frame: the tabs, and the
    /// settings on the right (on a row of their own when both do not fit).
    bar: [f32; 2],
}

impl App {
    pub fn new(cc: &eframe::CreationContext, paths: Vec<String>) -> Self {
        let mut app = Self::with_context(&cc.egui_ctx, paths);
        // The welcome window in the real window only (the headless tests open it themselves).
        if app.prefs.welcome {
            app.welcome.open();
        }
        app.auto_tours = true;
        app
    }

    /// The app on an egui context (also used by the headless tests).
    pub fn with_context(ctx: &egui::Context, paths: Vec<String>) -> Self {
        install_fonts(ctx);
        ctx.options_mut(|o| o.input_options.max_double_click_delay = DOUBLE_CLICK_S);
        let mut prefs = load_prefs();
        if headless() {
            // The command line: every tool shown, messages in English.
            (prefs.night, prefs.simple, prefs.lang) = (true, false, i18n::Lang::En);
            (prefs.text, prefs.hidden) = (100, 0);
        }
        apply_style(ctx, prefs);
        ctx.set_zoom_factor(prefs.text as f32 / 100.0);
        let mut app = Self { tab: Tab::Stitch, prefs, stitch: stitch::StitchTab::default(), stack: stack::StackTab::default(), finish: finish::FinishTab::default(), timelapse: timelapse::TimelapseTab::default(), confirm_close: None, allow_close: false, help: help::Help::default(), welcome: welcome::Welcome::default(), night_hint_closed: false, tour: tour::Tour::default(), auto_tours: false, bar: [0.0; 2] };
        i18n::set_lang(app.prefs.lang);
        if !headless() {
            app.restore_from(&config_dir().join(REMEMBERED));
        }
        // Project files open in their tab; images go to the stitcher.
        let (stackp, rest): (Vec<String>, Vec<String>) = paths.into_iter().partition(|p| p.to_lowercase().ends_with(stack::PROJECT_EXT));
        let (tlp, rest): (Vec<String>, Vec<String>) = rest.into_iter().partition(|p| p.to_lowercase().ends_with(crate::timelapse::PROJECT_EXT));
        let (panop, imgs): (Vec<String>, Vec<String>) = rest.into_iter().partition(|p| stitch::is_project(p));
        if let Some(p) = panop.first() {
            app.stitch.open_project(p);
            app.tab = Tab::Stitch;
        } else if !imgs.is_empty() {
            app.stitch.add_paths(imgs);
            app.tab = Tab::Stitch;
        }
        if let Some(p) = stackp.first() {
            app.stack.open_project(p);
            app.tab = Tab::Stack;
        }
        if let Some(p) = tlp.first() {
            app.timelapse.open_project(p);
            app.tab = Tab::Timelapse;
        }
        // Development aid (screenshots): PANOSTITCH_FINISH=<file> opens it in Post-processing,
        // PANOSTITCH_TAB=timelapse shows that tab.
        if let Ok(p) = std::env::var("PANOSTITCH_FINISH") {
            app.finish.open(&p);
            app.tab = Tab::Finish;
        }
        if std::env::var("PANOSTITCH_TAB").as_deref() == Ok("timelapse") {
            app.tab = Tab::Timelapse;
        }
        // The window's crash notice is left for the window (a command-line run would swallow it).
        let marker = config_dir().join("crashed");
        if !headless() && marker.exists() {
            let _ = std::fs::remove_file(&marker);
            app.stitch.notice(crate::trf!("PanoStitch closed unexpectedly last time. The details are in {} – please attach that file when you report it.", crash_log().display()));
        }
        app
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
        if self.prefs.red {
            redden_frame(ui.ctx());
        }
    }
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.remember_in(&config_dir().join(REMEMBERED));
    }
}

static HEADLESS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Run without a window (the command line, `panocli`): the last session is
/// not restored, and nothing is written to the settings (the look chosen,
/// recent projects, what is remembered between sessions).
pub fn set_headless() {
    HEADLESS.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn headless() -> bool {
    HEADLESS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Folder (in the settings folder) with what is remembered between sessions.
const REMEMBERED: &str = "remembered";
/// How many recent projects are listed.
const RECENT_MAX: usize = 10;

fn recent_file() -> std::path::PathBuf {
    config_dir().join("recent_projects.txt")
}

/// Project files opened or saved lately, newest first (only those that still exist).
pub fn recent_projects() -> Vec<String> {
    std::fs::read_to_string(recent_file()).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && std::path::Path::new(l).is_file()).collect()
}

/// Put a project at the top of the recent list.
pub fn remember_project(path: &str) {
    if headless() {
        return;
    }
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p = std::path::absolute(path).map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|_| path.to_string());
    let mut v = recent_projects();
    v.retain(|q| *q != p);
    v.insert(0, p);
    v.truncate(RECENT_MAX);
    let _ = std::fs::create_dir_all(config_dir());
    let _ = std::fs::write(recent_file(), v.join("\n") + "\n");
}

/// Which tab a project file belongs to (by its extension).
fn project_tab(path: &str) -> Option<Tab> {
    let l = path.to_lowercase();
    if l.ends_with(stack::PROJECT_EXT) {
        Some(Tab::Stack)
    } else if stitch::is_project(&l) {
        Some(Tab::Stitch)
    } else if l.ends_with(crate::timelapse::PROJECT_EXT) {
        Some(Tab::Timelapse)
    } else {
        None
    }
}

impl Tab {
    fn name(self) -> &'static str {
        match self {
            Tab::Stitch => "stitch",
            Tab::Stack => "stack",
            Tab::Finish => "finish",
            Tab::Timelapse => "timelapse",
        }
    }
    fn from_name(s: &str) -> Option<Tab> {
        [Tab::Stitch, Tab::Stack, Tab::Finish, Tab::Timelapse].into_iter().find(|t| t.name() == s)
    }
    fn tour(self) -> tour::TourTab {
        match self {
            Tab::Stitch => tour::TourTab::Stitch,
            Tab::Stack => tour::TourTab::Stack,
            Tab::Finish => tour::TourTab::Finish,
            Tab::Timelapse => tour::TourTab::Timelapse,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Tab::Stitch => tr("Panorama stitcher"),
            Tab::Stack => tr("Star stacking"),
            Tab::Finish => tr("Post-processing"),
            Tab::Timelapse => tr("Timelapse"),
        }
    }
}

impl App {
    /// Open a project file in its tab.
    pub fn open_project(&mut self, path: &str) {
        match project_tab(path) {
            Some(Tab::Stack) => self.stack.open_project(path),
            Some(Tab::Stitch) => self.stitch.open_project(path),
            Some(Tab::Timelapse) => self.timelapse.open_project(path),
            _ => return,
        }
        self.tab = project_tab(path).unwrap_or(self.tab);
    }

    /// Files dropped on the window: projects open in their tab, images (and
    /// folders of images) go to the tab on show.
    /// The appearance settings (tests).
    pub fn t_prefs(&self) -> Prefs {
        self.prefs
    }
    pub fn drop_files(&mut self, paths: Vec<String>) {
        let (projects, rest): (Vec<String>, Vec<String>) = paths.into_iter().partition(|p| project_tab(p).is_some());
        if let Some(p) = projects.first() {
            self.open_project(p);
            return;
        }
        let mut imgs: Vec<String> = rest.iter().flat_map(|p| dialogs::expand_paths(p)).filter(|p| crate::io::is_image(p)).collect();
        imgs.dedup();
        if imgs.is_empty() {
            return;
        }
        match self.tab {
            Tab::Stitch => self.stitch.add_dropped(imgs),
            Tab::Stack => self.stack.add_dropped(imgs),
            Tab::Finish => self.finish.add_dropped(imgs),
            Tab::Timelapse => self.timelapse.add_dropped(imgs),
        }
    }

    /// Keep the settings for the next session (in `dir`): the tab on show, each
    /// tab's settings (not its files), RAW reading in the stitcher.
    pub fn remember_in(&mut self, dir: &std::path::Path) {
        if std::fs::create_dir_all(dir).is_err() {
            return;
        }
        let mut t = toml::Table::new();
        t.insert("tab".into(), self.tab.name().into());
        t.insert("stitcher".into(), toml::Value::Table(self.stitch.remembered()));
        let _ = std::fs::write(dir.join("window.toml"), toml::to_string(&t).unwrap_or_default());
        let _ = std::fs::write(dir.join("stacking.toml"), toml::to_string(&self.stack.settings_table()).unwrap_or_default());
        let _ = std::fs::write(dir.join("timelapse.tlproj"), self.timelapse.remembered());
    }

    /// The settings kept by [`App::remember_in`]; what is missing or unreadable stays as it is.
    pub fn restore_from(&mut self, dir: &std::path::Path) {
        let read = |f: &str| -> toml::Table { std::fs::read_to_string(dir.join(f)).ok().and_then(|s| s.parse().ok()).unwrap_or_default() };
        let w = read("window.toml");
        if let Some(t) = w.get("tab").and_then(|v| v.as_str()).and_then(Tab::from_name) {
            self.tab = t;
        }
        if let Some(t) = w.get("stitcher").and_then(|v| v.as_table()) {
            self.stitch.restore_remembered(t);
        }
        let st = read("stacking.toml");
        if !st.is_empty() {
            self.stack.apply_settings(&st);
        }
        let tl = dir.join("timelapse.tlproj");
        if tl.is_file() {
            self.timelapse.restore_remembered(&tl);
        }
    }

    /// The photos in a tab look like night-sky photos (stars found on the
    /// catalogue, linear data, FITS / XISF).
    fn looks_night(&self) -> bool {
        self.stitch.looks_night() || self.finish.looks_night() || self.timelapse.looks_night()
    }

    /// Night or Day mode (the headless tests).
    pub fn set_night(&mut self, night: bool) {
        self.prefs.night = night;
    }
    pub fn night(&self) -> bool {
        self.prefs.night
    }

    pub fn busy(&self) -> bool {
        self.stitch.busy() || self.stack.busy() || self.finish.busy() || self.timelapse.busy()
    }
    /// Show the Post-processing tab.
    pub fn show_finish(&mut self) {
        self.tab = Tab::Finish;
    }
    /// Show the Timelapse tab.
    pub fn show_timelapse(&mut self) {
        self.tab = Tab::Timelapse;
    }
    pub fn show_stack(&mut self, on: bool) {
        self.tab = if on { Tab::Stack } else { Tab::Stitch };
    }
    pub fn set_simple(&mut self, ctx: &egui::Context, simple: bool, modern: bool) {
        self.prefs.simple = simple;
        self.prefs.modern = modern;
        apply_style(ctx, self.prefs);
    }

    /// The top bar's left part: the tabs and Recent projects.
    fn bar_tabs(&mut self, ui: &mut egui::Ui) {
        ui.selectable_value(&mut self.tab, Tab::Stitch, egui::RichText::new(tr("Panorama stitcher")).strong());
        // Star stacking is for the night sky only: not in Day mode.
        if self.prefs.night {
            ui.selectable_value(&mut self.tab, Tab::Stack, egui::RichText::new(tr("Star stacking (landscape / trails)")).strong());
        }
        ui.selectable_value(&mut self.tab, Tab::Finish, egui::RichText::new(tr("Post-processing")).strong());
        ui.selectable_value(&mut self.tab, Tab::Timelapse, egui::RichText::new(tr("Timelapse")).strong());
        ui.add_space(12.0);
        let mut open = None;
        ui.menu_button(tr("Recent projects"), |ui| {
            let v = recent_projects();
            if v.is_empty() {
                ui.weak(tr("None yet: projects you open or save appear here."));
            }
            for p in v {
                let tab = project_tab(&p).map(|t| t.title()).unwrap_or("");
                if ui.button(format!("{}  ({tab})", crate::io::basename(&p))).on_hover_text(&p).clicked() {
                    open = Some(p);
                    ui.close();
                }
            }
        });
        if let Some(p) = open {
            self.open_project(&p);
        }
    }

    /// The top bar's right part (from the right): help, language, tour, modes, appearance.
    fn bar_settings(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let before = self.prefs;
        if ui.button(format!("? {}", tr("Help"))).on_hover_text(tr("The manual (F1: the chapter of this tab)")).clicked() {
            self.help.show_chapter(self.prefs.lang, None);
        }
        egui::ComboBox::from_id_salt("ui_lang").selected_text(tr(self.prefs.lang.name())).width(90.0).show_ui(ui, |ui| {
            for l in i18n::Lang::ALL {
                ui.selectable_value(&mut self.prefs.lang, l, tr(l.name()));
            }
        });
        ui.menu_button(tr("Tour ▾"), |ui| {
            if ui.button(crate::trf!("This tab: {}", self.tab.title())).clicked() {
                self.tour.open(self.tab.tour());
                ui.close();
            }
            if ui.button(tr("Welcome: language, Day or Night, the tabs")).clicked() {
                self.welcome.open();
                ui.close();
            }
        });
        ui.checkbox(&mut self.prefs.simple, tr("Simple")).on_hover_text(tr("Leave out the advanced controls"));
        ui.selectable_value(&mut self.prefs.night, true, tr("★ Night")).on_hover_text(tr("Everything, with the tools for the night sky: star stacking, plate solving, stretching linear data, FITS / XISF"));
        ui.selectable_value(&mut self.prefs.night, false, tr("☀ Day")).on_hover_text(tr("Only what daylight photos need (landscapes, cities, day timelapses): the night-sky tools are hidden. Nothing is switched off or reset"));
        let menu = egui::containers::menu::MenuButton::new(tr("Appearance ▾"));
        // Stays open while things are tried, until a click outside it.
        menu.config(egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)).ui(ui, |ui| {
            theme_ui(ui, &mut self.prefs);
            ui.separator();
            ui.checkbox(&mut self.prefs.modern, tr("◆ Modern"));
            text_size_ui(ui, &mut self.prefs.text);
            ui.add_enabled_ui(!self.prefs.red, |ui| {
                ui.horizontal(|ui| {
                    ui.label(tr("Accent colour:"));
                    accent_ui(ui, &mut self.prefs.accent);
                });
            });
            // Stays open while colours are chosen, until a click outside it.
            egui::containers::menu::SubMenuButton::new(tr("Colours of the marks"))
                .config(egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside))
                .ui(ui, |ui| marks_ui(ui, &mut self.prefs.marks));
            egui::containers::menu::SubMenuButton::new(tr("Sections shown"))
                .config(egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside))
                .ui(ui, |ui| sections::menu(ui));
        });
        if self.prefs != before {
            apply_style(&ctx, self.prefs);
            ctx.set_zoom_factor(self.prefs.text as f32 / 100.0);
            save_prefs(self.prefs);
            i18n::set_lang(self.prefs.lang);
        }
        self.bar[1] = ui.min_rect().width();
    }

    /// Ctrl and +, − or 0 (egui's own shortcuts) change the size of the text as
    /// Appearance ▾ does: kept with the settings, within the sizes offered.
    fn text_size(&mut self, ctx: &egui::Context) {
        let now = (ctx.zoom_factor() * 100.0).round() as i32;
        if now != self.prefs.text as i32 {
            self.prefs.text = now.clamp(*TEXT_SIZES.start() as i32, *TEXT_SIZES.end() as i32) as u8;
            ctx.set_zoom_factor(self.prefs.text as f32 / 100.0);
            save_prefs(self.prefs);
        }
    }

    /// One frame of the window.
    pub fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.text_size(&ctx);
        sections::set(&ctx, self.prefs.hidden);
        egui::Panel::top("tabs").show(ui, |ui| {
            if self.bar[0] + self.bar[1] + 8.0 <= ui.available_width() {
                ui.horizontal(|ui| {
                    self.bar_tabs(ui);
                    self.bar[0] = ui.min_rect().width();
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.bar_settings(ui));
                });
            } else {
                // A small window, or large text: two rows.
                let r = ui.horizontal_wrapped(|ui| self.bar_tabs(ui)).response.rect;
                if r.height() < 1.6 * ui.spacing().interact_size.y {
                    self.bar[0] = r.width();
                }
                ui.horizontal(|ui| ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.bar_settings(ui)));
            }
        });
        // Files dragged onto the window.
        let dropped: Vec<String> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_string_lossy().to_string()).filter(|p| !p.is_empty()).collect());
        if !dropped.is_empty() {
            self.drop_files(dropped);
        }
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let r = ctx.content_rect();
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop_overlay")));
            p.rect_filled(r, 0.0, Color32::from_black_alpha(150));
            let txt = match self.tab {
                Tab::Stitch => tr("Drop to add the images to the panorama"),
                Tab::Stack => tr("Drop to add the files to the stacking"),
                Tab::Finish => tr("Drop to open the image"),
                Tab::Timelapse => tr("Drop to add the frames"),
            };
            p.text(r.center(), egui::Align2::CENTER_CENTER, format!("{txt}\n{}", tr("(project files open in their tab)")), egui::FontId::proportional(24.0), Color32::WHITE);
        }
        // Stacked panels handed to the stitcher.
        let handed = std::mem::take(&mut self.stack.to_stitcher);
        if !handed.is_empty() {
            self.stitch.add_paths(handed);
            self.tab = Tab::Stitch;
        }
        // Results handed to Post-processing (the last one wins).
        let handed: Vec<String> = std::mem::take(&mut self.stack.to_finish).into_iter().chain(std::mem::take(&mut self.stitch.to_finish)).collect();
        if let Some(p) = handed.last() {
            self.finish.open(p);
            self.tab = Tab::Finish;
        }
        if EXIF_CHANGED.swap(false, std::sync::atomic::Ordering::Relaxed) {
            save_prefs(self.prefs);
        }
        // A stacking project opened (or dropped) in Day mode: stacking needs Night.
        if self.tab == Tab::Stack && !self.prefs.night {
            self.prefs.night = true;
            save_prefs(self.prefs);
        }
        let show = Show { night: self.prefs.night, simple: self.prefs.simple };
        self.stitch.show = show;
        self.stack.show = show;
        self.finish.show = show;
        self.timelapse.show = show;
        // Night-sky photos opened in Day mode: offer Night (once, until closed).
        if !self.prefs.night && !self.night_hint_closed && self.looks_night() {
            egui::Panel::top("night_hint").show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr("These look like photos of the night sky (stars found, or FITS / XISF files)."));
                    if ui.button(tr("★ Switch to Night")).clicked() {
                        self.prefs.night = true;
                        save_prefs(self.prefs);
                    }
                    if ui.small_button("✖").on_hover_text(tr("Stay in Day mode")).clicked() {
                        self.night_hint_closed = true;
                    }
                });
            });
        }
        // The welcome window: the choice of Day / Night sets the mode.
        if let Some(w) = self.welcome.ui(&ctx, self.prefs) {
            self.prefs = w;
            save_prefs(self.prefs);
            i18n::set_lang(self.prefs.lang);
            apply_style(&ctx, self.prefs);
        }
        // A tab's tour the first time it is shown (after the welcome window).
        let t = self.tab.tour();
        if self.auto_tours && self.prefs.tours && !self.welcome.is_open() && !self.tour.is_open() && self.prefs.tours_seen & (1 << t as u8) == 0 {
            self.prefs.tours_seen |= 1 << t as u8;
            save_prefs(self.prefs);
            self.tour.open(t);
        }
        if let Some(w) = self.tour.ui(&ctx, self.prefs) {
            self.prefs = w;
            save_prefs(self.prefs);
        }
        self.timelapse.finish_look = self.finish.has_image().then(|| self.finish.p.clone());
        if std::mem::take(&mut self.stitch.want_night) | std::mem::take(&mut self.finish.want_night) | std::mem::take(&mut self.timelapse.want_night) {
            self.prefs.night = true;
            save_prefs(self.prefs);
        }
        // Background jobs of the tabs not on show deliver too: a job that ended
        // meanwhile would otherwise keep its tab busy until it is shown again
        // (the window repainting all the while, and closing warning of work
        // that is done, e.g. after ⬇ Save & post-process).
        if !matches!(self.tab, Tab::Stitch) {
            self.stitch.poll(&ctx);
        }
        if !matches!(self.tab, Tab::Stack) {
            self.stack.poll();
        }
        if !matches!(self.tab, Tab::Finish) {
            self.finish.poll(&ctx);
        }
        if !matches!(self.tab, Tab::Timelapse) {
            self.timelapse.poll(&ctx);
        }
        match self.tab {
            Tab::Stitch => self.stitch.ui(ui, &ctx),
            Tab::Stack => self.stack.ui(ui, &ctx),
            Tab::Finish => self.finish.ui(ui, &ctx),
            Tab::Timelapse => self.timelapse.ui(ui, &ctx),
        }
        // Sections hidden or shown again in this frame.
        let hidden = sections::get(&ctx);
        if hidden != self.prefs.hidden {
            self.prefs.hidden = hidden;
            save_prefs(self.prefs);
            ctx.request_repaint();
        }
        // F1: the manual at the chapter of the tab on show.
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            let ch = match self.tab {
                Tab::Stitch => "2",
                Tab::Stack => "8",
                Tab::Finish => "9",
                Tab::Timelapse => "10",
            };
            self.help.show_chapter(self.prefs.lang, Some(ch));
        }
        self.help.ui(&ctx);
        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        self.guard_close(&ctx);
    }

    /// What would be lost by closing the window now.
    pub fn close_reasons(&mut self) -> Vec<String> {
        let mut r = Vec::new();
        if self.stack.running() {
            r.push(tr("Stacking is running; it will be stopped.").to_string());
        } else if self.stitch.busy() {
            r.push(tr("The stitcher is still working (rendering or saving).").to_string());
        } else if self.finish.saving() {
            r.push(tr("Post-processing is still saving the image.").to_string());
        } else if self.timelapse.busy() {
            r.push(tr("A video is being made; it will be stopped and not kept.").to_string());
        }
        if self.stitch.unsaved() {
            r.push(tr("Panorama stitcher: changes not saved in a project.").to_string());
        }
        if self.stack.unsaved() {
            r.push(tr("Star stacking: setup not saved in a project.").to_string());
        }
        if self.finish.unsaved() {
            r.push(tr("Post-processing: adjusted image not saved.").to_string());
        }
        if self.timelapse.unsaved() {
            r.push(tr("Timelapse: frames and settings not saved in a project.").to_string());
        }
        r
    }

    /// Ask before closing the window when work would be lost.
    fn guard_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && self.confirm_close.is_none() {
            let r = self.close_reasons();
            if !r.is_empty() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.confirm_close = Some(r);
            }
        }
        let Some(reasons) = self.confirm_close.clone() else { return };
        let mut choice = None;
        egui::Modal::new(egui::Id::unique("confirm_close")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.heading(tr("Quit PanoStitch?"));
            for r in &reasons {
                ui.label(format!("• {r}"));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(egui::RichText::new(tr("Quit anyway")).strong()).clicked() {
                    choice = Some(0);
                }
                if self.stitch.unsaved() && ui.button(tr("Save panorama project…")).clicked() {
                    choice = Some(1);
                }
                if self.stack.unsaved() && ui.button(tr("Save stacking project…")).clicked() {
                    choice = Some(2);
                }
                if self.timelapse.unsaved() && ui.button(tr("Save timelapse project…")).clicked() {
                    choice = Some(4);
                }
                if ui.button(tr("Cancel")).clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    choice = Some(3);
                }
            });
        });
        match choice {
            Some(0) => {
                self.confirm_close = None;
                self.allow_close = true;
                self.stack.cancel_run();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Some(1) => {
                self.confirm_close = None;
                self.tab = Tab::Stitch;
                self.stitch.ask_save_project(true);
            }
            Some(2) => {
                self.confirm_close = None;
                self.tab = Tab::Stack;
                self.stack.ask_save_project(true);
            }
            Some(4) => {
                self.confirm_close = None;
                self.tab = Tab::Timelapse;
                self.timelapse.ask_save_project(true);
            }
            Some(_) => self.confirm_close = None,
            None => {}
        }
    }
}

/// The colour of each kind of mark: a row of colour swatches per kind.
/// ☼ Light, ☾ Dark or ● Red night (Appearance ▾ and the welcome window).
pub fn theme_ui(ui: &mut egui::Ui, p: &mut Prefs) {
    ui.horizontal(|ui| {
        if ui.selectable_label(!p.dark && !p.red, tr("☼ Light")).clicked() {
            (p.dark, p.red) = (false, false);
        }
        if ui.selectable_label(p.dark && !p.red, tr("☾ Dark")).clicked() {
            (p.dark, p.red) = (true, false);
        }
        if ui
            .selectable_label(p.red, tr("● Red night"))
            .on_hover_text(tr("Everything in shades of red on black, the pictures too, to keep your eyes used to the dark when working outside at night. Only the screen: saved files are not changed."))
            .clicked()
        {
            (p.dark, p.red) = (true, true);
        }
    });
}

/// Smaller, larger, and back to 100 %.
fn text_size_ui(ui: &mut egui::Ui, text: &mut u8) {
    ui.horizontal(|ui| {
        let tip = tr("The text, the buttons and everything else in the window, smaller or larger. Also with Ctrl and + or −; Ctrl+0: back to 100 %");
        ui.label(tr("Text size:")).on_hover_text(tip);
        if ui.add_enabled(*text > *TEXT_SIZES.start(), egui::Button::new(" − ")).on_hover_text(tip).clicked() {
            *text = (*text - 10).max(*TEXT_SIZES.start());
        }
        ui.label(format!("{text} %"));
        if ui.add_enabled(*text < *TEXT_SIZES.end(), egui::Button::new(" + ")).on_hover_text(tip).clicked() {
            *text = (*text + 10).min(*TEXT_SIZES.end());
        }
        if *text != 100 && ui.button("↺").on_hover_text("100 %").clicked() {
            *text = 100;
        }
    });
}

/// The accent colour swatches.
fn accent_ui(ui: &mut egui::Ui, accent: &mut u8) {
    for (i, (name, col)) in ACCENTS.iter().enumerate() {
        let on = *accent as usize == i;
        let (r, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
        let label = format!("{}: {}", tr("Accent colour:"), tr(name));
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, ui.is_enabled(), on, &label));
        let resp = resp.on_hover_text(if i == 0 { format!("{} ({})", tr(name), tr("as before")) } else { tr(name).to_string() });
        ui.painter().rect_filled(r.shrink(2.0), 3.0, *col);
        if on {
            ui.painter().rect_stroke(r, 3.0, egui::Stroke::new(2.0, ui.visuals().strong_text_color()), egui::StrokeKind::Inside);
        }
        if resp.clicked() {
            *accent = i as u8;
        }
    }
}

fn marks_ui(ui: &mut egui::Ui, marks: &mut [u8; Mark::N]) {
    ui.weak(tr("Light colours for night skies and dark pictures, dark ones (on the right) for bright pictures."));
    egui::Grid::new("marks").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        for (k, m) in Mark::ALL.iter().enumerate() {
            ui.label(tr(m.name()));
            ui.horizontal(|ui| {
                for (i, (name, col)) in MARK_COLOURS.iter().enumerate() {
                    if i == LIGHT_MARKS {
                        ui.add_space(8.0); // the dark ones apart
                    }
                    let on = marks[k] as usize == i;
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                    let label = format!("{}: {}", tr(m.name()), tr(name));
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, &label));
                    let resp = resp.on_hover_text(tr(name));
                    ui.painter().rect_filled(r.shrink(2.0), 3.0, *col);
                    if on {
                        ui.painter().rect_stroke(r, 3.0, egui::Stroke::new(2.0, ui.visuals().strong_text_color()), egui::StrokeKind::Inside);
                    }
                    if resp.clicked() {
                        marks[k] = i as u8;
                    }
                }
            });
            ui.end_row();
        }
    });
    if *marks != Mark::defaults() && ui.button(tr("↺ As they were")).clicked() {
        *marks = Mark::defaults();
    }
}

/// Folder for the program's settings.
pub fn config_dir() -> std::path::PathBuf {
    // PANOSTITCH_CONFIG points elsewhere (tests, a portable copy).
    if let Some(d) = std::env::var_os("PANOSTITCH_CONFIG") {
        return d.into();
    }
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("panostitch")
}
fn load_prefs() -> Prefs {
    let t: toml::Table = std::fs::read_to_string(config_dir().join("ui.toml")).ok().and_then(|s| s.parse().ok()).unwrap_or_default();
    let b = |k: &str| t.get(k).and_then(|v| v.as_bool()).unwrap_or(false);
    // PANOSTITCH_LANG=en|cs|de overrides (tests); else the saved choice, else the system's language.
    let lang = std::env::var("PANOSTITCH_LANG").ok().and_then(|v| i18n::Lang::from_code(&v))
        .or_else(|| t.get("lang").and_then(|v| v.as_str()).and_then(i18n::Lang::from_code))
        // First start: English (the welcome window offers the others).
        .unwrap_or(i18n::Lang::En);
    // Night and the welcome window unless chosen otherwise (Night: everything, as before Day mode existed).
    let on = |k: &str| t.get(k).and_then(|v| v.as_bool()).unwrap_or(true);
    KEEP_EXIF.store(on("keep_exif"), std::sync::atomic::Ordering::Relaxed);
    KEEP_GPS.store(b("keep_gps"), std::sync::atomic::Ordering::Relaxed);
    KELVIN.store(b("kelvin"), std::sync::atomic::Ordering::Relaxed);
    let marks = t.get("marks").and_then(|v| v.as_table());
    let marks = Mark::ALL.map(|m| marks.and_then(|t| t.get(m.key())).and_then(|v| v.as_str()).and_then(|n| MARK_COLOURS.iter().position(|c| c.0.eq_ignore_ascii_case(n))).map(|i| i as u8).unwrap_or(m.default_colour()));
    let accent = t.get("accent").and_then(|v| v.as_str()).and_then(|n| ACCENTS.iter().position(|c| c.0.eq_ignore_ascii_case(n))).unwrap_or(0) as u8;
    let text = t.get("text_size").and_then(|v| v.as_integer()).unwrap_or(100).clamp(*TEXT_SIZES.start() as i64, *TEXT_SIZES.end() as i64) as u8;
    let hidden = t.get("hidden").and_then(|v| v.as_array()).map(|v| sections::from_names(v.iter().filter_map(|n| n.as_str()))).unwrap_or(0);
    Prefs { dark: b("dark") || b("red"), red: b("red"), accent, modern: b("modern"), simple: b("simple"), night: on("night"), welcome: on("welcome"), tours: on("tours"), tours_seen: t.get("tours_seen").and_then(|v| v.as_integer()).unwrap_or(0) as u8, lang, marks, text, hidden }
}
/// The marks' colours for ui.toml (by name, so the file is readable).
fn marks_toml(marks: &[u8; Mark::N]) -> String {
    let mut s = String::from("\n[marks]\n");
    for (m, &c) in Mark::ALL.iter().zip(marks) {
        s += &format!("{} = \"{}\"\n", m.key(), MARK_COLOURS[(c as usize).min(MARK_COLOURS.len() - 1)].0.to_lowercase());
    }
    s
}

fn save_prefs(p: Prefs) {
    if headless() {
        return;
    }
    let dir = config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("ui.toml"), format!("dark = {}\nred = {}\naccent = \"{}\"\nmodern = {}\nsimple = {}\nnight = {}\nwelcome = {}\ntours = {}\ntours_seen = {}\nlang = \"{}\"\nkeep_exif = {}\nkeep_gps = {}\nkelvin = {}\ntext_size = {}\nhidden = {:?}\n", p.dark, p.red, ACCENTS[(p.accent as usize).min(ACCENTS.len() - 1)].0.to_lowercase(), p.modern, p.simple, p.night, p.welcome, p.tours, p.tours_seen, p.lang.code(), keep_exif(), keep_gps(), kelvin(), p.text, sections::to_names(p.hidden)) + &marks_toml(&p.marks));
}

/// Whether saved images keep the camera data (EXIF) of their source photo
/// (one choice for every tab, kept with the settings).
static KEEP_EXIF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// The GPS position goes along only when chosen: a shared picture would give the place away.
static KEEP_GPS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Set when a choice changed, so the settings are saved.
static EXIF_CHANGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Temperature sliders in kelvin rather than −100 … 100.
static KELVIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn kelvin() -> bool {
    KELVIN.load(std::sync::atomic::Ordering::Relaxed)
}
/// Choose kelvin for the temperature sliders (kept with the settings).
pub fn set_kelvin(on: bool) {
    KELVIN.store(on, std::sync::atomic::Ordering::Relaxed);
    EXIF_CHANGED.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn keep_exif() -> bool {
    KEEP_EXIF.load(std::sync::atomic::Ordering::Relaxed)
}
pub fn keep_gps() -> bool {
    KEEP_GPS.load(std::sync::atomic::Ordering::Relaxed)
}

/// What the camera-data boxes say, taken when saving starts (the save runs in the background).
#[derive(Clone, Copy, Debug)]
pub struct CameraData {
    keep: bool,
    gps: bool,
}

impl CameraData {
    pub fn now() -> Self {
        Self { keep: keep_exif(), gps: keep_gps() }
    }
    /// The camera data of the photo at `path` to save along (None when the box is off).
    pub fn read(self, path: &str) -> Option<crate::io::Exif> {
        let mut x = crate::io::Exif::read(path).filter(|_| self.keep)?;
        if !self.gps {
            x.gps.clear();
        }
        Some(x).filter(|x| !x.is_empty())
    }
}

/// Keep the camera data (EXIF) and its GPS position in saved images, as the
/// check boxes would (the command line sets them; nothing is saved to the settings).
pub fn set_camera_data(keep: bool, gps: bool) {
    use std::sync::atomic::Ordering::Relaxed;
    KEEP_EXIF.store(keep, Relaxed);
    KEEP_GPS.store(keep && gps, Relaxed);
}

/// The checkboxes for keeping the camera data (and its GPS position) in saved images.
pub fn exif_checkbox(ui: &mut egui::Ui) {
    use std::sync::atomic::Ordering::Relaxed;
    let (mut keep, mut gps) = (keep_exif(), keep_gps());
    ui.horizontal_wrapped(|ui| {
        if ui
            .checkbox(&mut keep, tr("Camera data (EXIF)"))
            .on_hover_text(tr("Keep the camera, lens, exposure and date of the photo in the saved TIFF, PNG or JPEG. Off: the file carries none. The colour profile is saved either way."))
            .changed()
        {
            KEEP_EXIF.store(keep, Relaxed);
            EXIF_CHANGED.store(true, Relaxed);
        }
        if ui
            .add_enabled(keep, egui::Checkbox::new(&mut gps, tr("GPS position")))
            .on_hover_text(tr("Also keep where the photo was taken, if the camera or phone recorded it. Off unless chosen, so a shared picture does not give the place away."))
            .changed()
        {
            KEEP_GPS.store(gps, Relaxed);
            EXIF_CHANGED.store(true, Relaxed);
        }
    });
}

/// Where a crash is recorded.
pub fn crash_log() -> std::path::PathBuf {
    config_dir().join("crash.log")
}

/// Record panics (with the place in the code) in the crash log, so a crash
/// leaves something to report even when there is no console (Windows).
fn install_crash_log() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // Panics inside background jobs are caught and shown in the status line; log them all anyway.
        let thread = std::thread::current().name().unwrap_or("?").to_string();
        let text = format!(
            "{} PanoStitch {} ({} {}), thread {thread}:\n{info}\n{}\n\n",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            std::backtrace::Backtrace::force_capture()
        );
        let _ = std::fs::create_dir_all(config_dir());
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(crash_log()) {
            use std::io::Write;
            let _ = f.write_all(text.as_bytes());
        }
        // A panic on the window's thread ends the program: say so at the next start.
        if std::thread::current().name() == Some("main") {
            let _ = std::fs::write(config_dir().join("crashed"), "");
        }
        prev(info);
    }));
}

/// Show a message when there is no window to show it in (e.g. the graphics driver is too old).
pub fn fatal_message(text: &str) {
    eprintln!("{text}");
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let w = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
        unsafe { MessageBoxW(std::ptr::null_mut(), w(text).as_ptr(), w("PanoStitch").as_ptr(), MB_OK | MB_ICONERROR) };
    }
}

/// Open the window with `paths` loaded into the stitcher.
pub fn run(paths: Vec<String>) -> eframe::Result {
    install_crash_log();
    // app_id: the desktop entry (packaging/panostitch.desktop) with the icon, on Wayland.
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([1700.0, 1000.0]).with_title(logo::name_version()).with_app_id("panostitch");
    if let Some(i) = logo::icon() {
        viewport = viewport.with_icon(i);
    }
    let opts = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native("PanoStitch", opts, Box::new(move |cc| Ok(Box::new(App::new(cc, paths)))))
}

#[cfg(test)]
mod slider_tests {
    use super::*;

    /// A slider with its value box, on a bare window; `events` per frame, `dt` apart.
    struct Bench {
        ctx: egui::Context,
        t: f64,
        v: f64,
        rail: egui::Rect,
        boxr: egui::Rect,
        changed: bool,
    }

    impl Bench {
        fn new() -> Self {
            let ctx = egui::Context::default();
            ctx.options_mut(|o| o.input_options.max_double_click_delay = DOUBLE_CLICK_S);
            let mut b = Self { ctx, t: 0.0, v: 0.7, rail: egui::Rect::NOTHING, boxr: egui::Rect::NOTHING, changed: false };
            b.frame(vec![], 0.0);
            b
        }
        fn frame(&mut self, events: Vec<egui::Event>, dt: f64) {
            self.t += dt;
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 200.0))), time: Some(self.t), events, ..Default::default() };
            let (v, rail, boxr, changed) = (&mut self.v, &mut self.rail, &mut self.boxr, &mut self.changed);
            let _ = self.ctx.run_ui(input, |ui| {
                let r = dflt(ui.add(egui::Slider::new(v, 0.0..=1.0)), v, 0.25);
                // The union of the rail (slider_width wide) and the value box after it.
                *rail = egui::Rect::from_min_size(r.rect.min, egui::vec2(ui.spacing().slider_width, r.rect.height()));
                *boxr = egui::Rect::from_min_max(egui::pos2(r.rect.right() - 20.0, r.rect.top()), r.rect.max);
                *changed |= r.changed();
            });
        }
        /// Clicks at `at`, `gap` seconds apart (press to press).
        fn clicks(&mut self, at: egui::Pos2, n: usize, gap: f64) {
            let press = |down| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
            self.frame(vec![egui::Event::PointerMoved(at)], 1.0);
            for k in 0..n {
                self.frame(vec![press(true)], if k == 0 { 0.05 } else { gap - 0.05 });
                self.frame(vec![press(false)], 0.05);
            }
            self.frame(vec![], 0.05);
        }
    }

    /// Issue #2: egui's slider rail senses drags only and never reported a
    /// click, so double-clicking the rail did nothing. At a Mac's pace (0.4 s).
    #[test]
    fn double_click_on_the_rail_resets() {
        let mut b = Bench::new();
        let at = egui::pos2(b.rail.left() + 0.9 * b.rail.width(), b.rail.center().y);
        b.clicks(at, 2, 0.4);
        assert_eq!(b.v, 0.25, "back to the default");
        assert!(b.changed);
    }

    /// Two clicks far apart in time only move the slider.
    #[test]
    fn slow_clicks_do_not_reset() {
        let mut b = Bench::new();
        let at = egui::pos2(b.rail.left() + 0.9 * b.rail.width(), b.rail.center().y);
        b.clicks(at, 2, 1.0);
        assert!((b.v - 0.9).abs() < 0.05, "{}", b.v);
    }

    /// The value box: the first click starts typing, the second (in the text)
    /// resets; the value stays when the box loses focus.
    #[test]
    fn double_click_on_the_value_box_resets() {
        let mut b = Bench::new();
        let at = b.boxr.center();
        b.clicks(at, 2, 0.3);
        b.clicks(egui::pos2(390.0, 190.0), 1, 0.3);
        assert_eq!(b.v, 0.25);
    }
}

#[cfg(test)]
mod style_tests {
    use super::*;

    /// The saved look is the one shown, whatever the system's theme (dark chosen
    /// on a light desktop came up light until the box was ticked again).
    #[test]
    fn the_chosen_look_wins_over_the_system_theme() {
        for (dark, system) in [(true, egui::Theme::Light), (false, egui::Theme::Dark)] {
            let ctx = egui::Context::default();
            let p = Prefs { dark, red: false, accent: 0, modern: true, simple: false, night: true, welcome: false, tours: false, tours_seen: 0, lang: i18n::Lang::En, marks: Mark::defaults(), text: 100, hidden: 0 };
            apply_style(&ctx, p);
            for _ in 0..2 {
                let input = egui::RawInput { system_theme: Some(system), ..Default::default() };
                let _ = ctx.run_ui(input, |_| {});
            }
            let s = ctx.global_style();
            assert_eq!(s.visuals.dark_mode, dark, "dark chosen: {dark}, system: {system:?}");
            assert_eq!(s.spacing.item_spacing.y, 6.0, "modern spacing shown");
        }
    }
}
