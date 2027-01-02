//! The "Post-processing" tab: the last steps on a stacked or stitched image
//! (turn and crop, stretch, white balance, tone, curves, colour, noise, stars,
//! sharpening) and saving it at the size you want. A small copy gives a live
//! preview; the full image is processed when saving.

use crate::gui::i18n::tr;
use super::dialogs::{self, Picked};
use super::engine_text::tr_msg;
use super::mask::MaskEditor;
use super::sections::{self, Sec};
use super::{image_view, texture, View};
use crate::finish::{self, identity_curve, FinishParams, Local, Measured, StretchMode, ViewStretch};
use crate::image::Img;
use crate::io::{self, basename};
use crate::stacker::channels::{self as chn, CombineCfg, Filter};
use crate::sys::gb;
use egui::{Color32, Pos2, Rect, Stroke};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// Longest side of the preview copy.
const PREVIEW_EDGE: usize = 2000;
/// Working memory per pixel when saving (several float copies of the image).
const SAVE_BYTES_PER_PX: f64 = 12.0 * 6.0;

struct Loaded {
    path: String,
    full: Arc<Img>,
    proxy: Arc<Img>,
    scale: f64,
    icc: io::Icc,
}

struct Preview {
    params: FinishParams,
    /// Turned and cropped, before white balance and stretch: white balance samples come from here.
    prepared: Img,
    /// The starting point (turned, cropped, stretched; nothing else) for "Compare".
    before: Img,
    result: Img,
    measured: Measured,
    /// Histograms of what goes into the curves (brightness, red, green, blue).
    curve_hist: [Vec<f32>; 4],
    /// Black point and symmetry point at the sky background (linear data).
    background: (f64, f64),
    /// The sky and foreground looks applied (None: not used).
    local: Option<Local>,
}

enum Msg {
    Loaded(u64, Result<Loaded, String>),
    /// Combine channels: the stacks aligned and cut.
    Aligned(Result<Arc<chn::Aligned>, String>),
    /// Combine channels: their colour image (keeps the adjustments).
    Combined(Result<Loaded, String>),
    Preview(u64, Result<Box<Preview>, String>),
    Saved(Result<(String, Box<Settings>), String>),
}

/// All settings of a result: the adjustments and the sky / foreground looks.
type Settings = (FinishParams, Option<Local>);
/// What undo and redo restore.
type Snap = (FinishParams, Local);

/// A saved look: everything but turning, cropping and the export size.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Preset {
    look: FinishParams,
    sky: FinishParams,
    ground: FinishParams,
    /// The looks of masks 3, 4 and 5.
    masks: Vec<FinishParams>,
}

/// Which part of the crop frame a drag moves.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum CropGrip {
    New,
    Move,
    /// Left, top, right, bottom edges.
    Edges([bool; 4]),
}

pub struct FinishTab {
    /// Which controls are shown (night / day, simple / full); set by the window.
    pub show: super::Show,
    /// "Show" was clicked on the line of hidden night settings: the window switches to Night.
    pub want_night: bool,
    path: String,
    path_edit: String,
    full: Option<Arc<Img>>,
    proxy: Option<Arc<Img>>,
    scale: f64,
    linear: bool,
    /// The colour space of the opened file's pixel values (its embedded profile).
    icc: io::Icc,
    pub p: FinishParams,
    /// Keep the settings when another image is opened (same look for several panels).
    keep: bool,
    display: ViewStretch,
    /// Save the linear data (geometry, background, colour and white balance only) instead of the finished image.
    save_linear: bool,
    shown: Option<Preview>,
    tex: Option<egui::TextureHandle>,
    before_tex: Option<egui::TextureHandle>,
    tex_display: ViewStretch,
    gen: u64,
    loading: bool,
    previewing: bool,
    saving: bool,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    view: View,
    status: String,
    out: String,
    /// The file's name while it is typed.
    name: super::savebox::FileName,
    /// Settings of the last save.
    saved: Option<Settings>,
    /// The file being saved, and the last one saved (for "Show in folder").
    saving_to: Option<String>,
    last_saved: Option<String>,
    /// The sky / foreground mask and looks.
    mask: MaskEditor,
    /// Which of them the sliders show: 0 sky, 1 foreground.
    local_k: usize,
    /// How many of masks 3 … 5 were added with ✚ Mask (used ones are shown anyway).
    extra_masks: usize,
    // Undo / redo: the last recorded state, a change waiting to settle, the steps.
    committed: Option<Snap>,
    pending: Option<(Snap, std::time::Instant)>,
    undo: Vec<(Snap, String)>,
    redo: Vec<(Snap, String)>,
    // Presets.
    presets: Option<Vec<String>>,
    preset_name: String,
    // Cropping on the image: on, and the drag going on (grip, frame at its start, start point).
    cropping: bool,
    crop_drag: Option<(CropGrip, [f64; 4], (f64, f64))>,
    dialog: Option<(Receiver<Picked>, &'static str)>,
    /// White balance sampling: on, and the rectangle being dragged (image coordinates).
    sampling: bool,
    /// Colour mixer: picking colours in the picture, and the drag going on.
    mix_pick: bool,
    mix_drag: Option<super::mixer::Drag>,
    /// Fisheye mode: drawing the image circle (drag from its centre outwards), and where the drag started (source pixels).
    drawing_circle: bool,
    circle_from: Option<(f64, f64)>,
    sample_from: Option<(f64, f64)>,
    curve_ch: usize,
    /// Combine channels: the mono stacks and their filters.
    chan_files: Vec<(String, Filter)>,
    /// Their stacks aligned and cut (after ◐ Combine).
    chans: Option<Arc<chn::Aligned>>,
    pub combine: CombineCfg,
    /// A combination is being made; another was asked for meanwhile.
    combining: bool,
    combine_again: bool,
    /// The image open is a combination of channels (palette changes keep the adjustments).
    combined_open: bool,
}

impl Default for FinishTab {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            show: Default::default(), want_night: false,
            path: String::new(),
            path_edit: String::new(),
            chan_files: Vec::new(),
            chans: None,
            combine: CombineCfg::default(),
            combining: false,
            combine_again: false,
            combined_open: false,
            full: None,
            proxy: None,
            scale: 1.0,
            linear: false,
            icc: io::Icc::Own(io::Profile::Srgb),
            p: FinishParams::default(),
            keep: false,
            display: ViewStretch::default(),
            save_linear: false,
            shown: None,
            tex: None,
            before_tex: None,
            tex_display: ViewStretch::default(),
            gen: 0,
            loading: false,
            previewing: false,
            saving: false,
            tx,
            rx,
            view: View::default(),
            status: tr("Open an image (Ctrl+O), or send a result here from the other tabs.").into(),
            out: String::new(),
            name: Default::default(),
            saved: None,
            saving_to: None,
            last_saved: None,
            dialog: None,
            sampling: false,
            mix_pick: false,
            mix_drag: None,
            drawing_circle: false,
            circle_from: None,
            sample_from: None,
            curve_ch: 0,
            mask: MaskEditor::new(false),
            local_k: 0,
            extra_masks: 0,
            committed: None,
            pending: None,
            undo: Vec::new(),
            redo: Vec::new(),
            presets: None,
            preset_name: String::new(),
            cropping: false,
            crop_drag: None,
        }
    }
}

fn panic_text() -> String {
    crate::trf!("internal error (details in {})", super::crash_log().display())
}

impl FinishTab {

    /// The night settings in use (not as they start) that Day mode hides.
    fn night_in_use(&self) -> Vec<&'static str> {
        let d = FinishParams::default();
        let mut v = Vec::new();
        if self.p.stretch != StretchMode::Off {
            v.push(tr("stretch"));
        }
        if self.p.neutral_bg != d.neutral_bg {
            v.push(tr("neutral background"));
        }
        if self.p.star_reduce != d.star_reduce {
            v.push(tr("star reduction"));
        }
        if self.display != Default::default() {
            v.push(tr("display mode"));
        }
        if self.save_linear && self.p.stretch != StretchMode::Off {
            v.push(tr("linear saving"));
        }
        if io::is_astro(&self.out) {
            v.push(tr("FITS / XISF"));
        }
        v
    }

    /// The photos look like night-sky photos (for the hint to switch to Night).
    pub fn looks_night(&self) -> bool {
        self.full.is_some() && (self.linear || io::is_astro(&self.path))
    }
    pub fn busy(&self) -> bool {
        self.loading || self.previewing || self.saving || self.combining
    }
    pub fn has_image(&self) -> bool {
        self.full.is_some()
    }
    pub fn saving(&self) -> bool {
        self.saving
    }
    /// Changes not saved to a file yet.
    pub fn unsaved(&self) -> bool {
        let now = (self.p.clone(), self.local());
        self.full.is_some() && self.saved.as_ref() != Some(&now) && now != (FinishParams::for_input(self.linear), None)
    }

    /// The sky and foreground looks, if they change anything.
    fn local(&self) -> Option<Local> {
        self.mask.local.used().then(|| self.mask.local.clone())
    }

    /// Load an image (in the background).
    /// Files dropped on the window: the first image opens.
    pub fn add_dropped(&mut self, ps: Vec<String>) {
        if let Some(p) = ps.into_iter().find(|p| io::is_image(p)) {
            self.open(&p);
        }
    }

    pub fn open(&mut self, path: &str) {
        let path = path.trim().to_string();
        if path.is_empty() {
            return;
        }
        if self.loading || self.saving {
            self.status = tr("Wait until the current image is loaded or saved.").into();
            return;
        }
        self.loading = true;
        self.gen += 1;
        self.combined_open = false;
        self.status = crate::trf!("Loading {} …", basename(&path));
        let (tx, gen) = (self.tx.clone(), self.gen);
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(|| -> Result<Loaded, String> {
                let full = io::load_any(&path, &io::LoadOptions::default())?;
                let long = full.w.max(full.h);
                let scale = if long > PREVIEW_EDGE { PREVIEW_EDGE as f64 / long as f64 } else { 1.0 };
                let proxy = if scale < 1.0 { crate::image::resize(&full, scale) } else { full.clone() };
                // FITS and XISF data is linear sRGB; other files say what they hold (an Adobe RGB stack, a phone's Display P3).
                let icc = if io::is_astro(&path) { io::Icc::Own(io::Profile::LinearSrgb) } else { io::Icc::read(&path) };
                Ok(Loaded { path, full: Arc::new(full), proxy: Arc::new(proxy), scale, icc })
            })
            .unwrap_or_else(|_| Err(panic_text()));
            let _ = tx.send(Msg::Loaded(gen, r));
        });
    }

    /// Combine channels: load the mono stacks, align them on their stars and cut them.
    fn align_channels(&mut self) {
        if self.loading || self.saving || self.combining {
            self.status = tr("Wait until the current image is loaded or saved.").into();
            return;
        }
        let files = self.chan_files.clone();
        let crop = self.combine.crop;
        self.loading = true;
        self.status = crate::trf!("Aligning {} stacks…", files.len());
        let tx = self.tx.clone();
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(|| -> Result<Arc<chn::Aligned>, String> {
                let mut chs = Vec::new();
                for (p, f) in &files {
                    let img = io::load_any(p, &io::LoadOptions::default())?;
                    // A mono stack (or the brightness of a colour one).
                    let g = img.map(|c| if c[0] == c[1] && c[1] == c[2] { c[0] } else { crate::image::luminance(c) });
                    chs.push(chn::Channel { filter: *f, img: g, label: basename(p) });
                }
                Ok(Arc::new(chn::align(&chs, crop, &|_| Ok(()))?))
            })
            .unwrap_or_else(|_| Err(panic_text()));
            let _ = tx.send(Msg::Aligned(r));
        });
    }

    /// Combine channels: the colour image of the aligned stacks by the palette (in the background).
    fn recombine(&mut self) {
        let Some(al) = self.chans.clone() else { return };
        if self.combining {
            self.combine_again = true;
            return;
        }
        self.combining = true;
        let (cfg, tx) = (self.combine.clone(), self.tx.clone());
        let first = self.chan_files.first().map(|c| c.0.clone()).unwrap_or_default();
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(|| -> Result<Loaded, String> {
                let full = al.combine(&cfg)?;
                let long = full.w.max(full.h);
                let scale = if long > PREVIEW_EDGE { PREVIEW_EDGE as f64 / long as f64 } else { 1.0 };
                let proxy = if scale < 1.0 { crate::image::resize(&full, scale) } else { full.clone() };
                // Named after the palette, next to the first stack (FITS: linear data).
                let dir = std::path::Path::new(&first).parent().map(|d| d.to_path_buf()).unwrap_or_default();
                let path = dir.join(format!("combined_{}.fits", if cfg.mix.is_some() { "mix".to_string() } else { cfg.code.clone() })).to_string_lossy().to_string();
                Ok(Loaded { path, full: Arc::new(full), proxy: Arc::new(proxy), scale, icc: io::Icc::Own(io::Profile::LinearSrgb) })
            })
            .unwrap_or_else(|_| Err(panic_text()));
            let _ = tx.send(Msg::Combined(r));
        });
    }

    /// The Combine channels section: the stacks with their filters, ◐ Combine, and the palette.
    fn combine_section(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new(tr("Mono stacks of several filters (FITS, XISF, TIFF; from here or another program): aligned on their stars, cut to the area all of them cover and combined into one colour image, which opens below as linear data.")).weak().size(12.0));
        let mut remove = None;
        let mut changed = false;
        for (k, (p, f)) in self.chan_files.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt(("chanf", k)).selected_text(f.name()).width(60.0).show_ui(ui, |ui| {
                    for o in Filter::ALL {
                        changed |= ui.selectable_value(f, o, o.name()).changed();
                    }
                });
                ui.label(basename(p)).on_hover_text(p.as_str());
                if ui.small_button("✕").on_hover_text(tr("Remove this stack")).clicked() {
                    remove = Some(k);
                }
            });
        }
        if let Some(k) = remove {
            self.chan_files.remove(k);
            changed = true;
        }
        if changed {
            self.chans = None;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Add stacks…")).on_hover_text(tr("One mono stack per filter: Hα, OIII, SII, L, R, G, B")).clicked() && self.dialog.is_none() {
                let (tx, rx) = channel();
                std::thread::spawn(move || {
                    let r = dialogs::open_files(tr("Add stacks"), true, Some((tr("Images"), io::image_exts())));
                    let _ = tx.send(r.map(Picked::Files).unwrap_or(Picked::NoTool));
                });
                self.dialog = Some((rx, "chan"));
            }
            let mut fs: Vec<Filter> = self.chan_files.iter().map(|c| c.1).collect();
            fs.sort();
            fs.dedup();
            let ok = self.chan_files.len() >= 2 && fs.len() == self.chan_files.len();
            if ui.add_enabled(ok && !self.loading, egui::Button::new(tr("◐ Combine"))).on_hover_text(tr("Align the stacks and combine them (two or more, each filter once)")).clicked() {
                if self.chans.is_none() {
                    if let Some(c) = CombineCfg::suggest(&fs) {
                        let keep = self.combine.strength;
                        self.combine = c;
                        self.combine.strength = keep;
                    }
                }
                self.align_channels();
            }
        });
        if let Some(al) = self.chans.clone() {
            let have: Vec<Filter> = al.channels.iter().map(|c| c.filter).collect();
            let auto: Vec<(Filter, f32)> = have.iter().copied().zip(al.auto_factors(self.combine.even)).collect();
            let crop = self.combine.crop;
            let (ch, _) = super::combine::controls(ui, &mut self.combine, &have, &auto, self.show.advanced(), "finish");
            if self.combine.crop != crop {
                // The cut is made when aligning.
                self.align_channels();
            } else if ch {
                self.recombine();
            }
        }
    }

    fn default_out(path: &str, linear: bool) -> String {
        let p = std::path::Path::new(path);
        let dir = p.parent().map(|d| d.to_path_buf()).unwrap_or_default();
        let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "image".into());
        super::savebox::free_name(&dir, &format!("{stem}_final"), if linear { "tif" } else { "jpg" })
    }

    /// The name suggested for this image.
    fn names(&self) -> [String; 1] {
        let stem = std::path::Path::new(&self.path).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "image".into());
        [format!("{stem}_final")]
    }

    /// Take in what the background jobs sent (also while the tab is not on show).
    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Aligned(r) => {
                    self.loading = false;
                    match r {
                        Ok(al) => {
                            self.status = crate::trf!("{} stacks aligned: {}", al.channels.len(), al.notes.iter().map(|n| tr_msg(n)).collect::<Vec<_>>().join("; "));
                            self.chans = Some(al);
                            self.recombine();
                        }
                        Err(e) => self.status = crate::trf!("Cannot combine: {}", tr_msg(&e)),
                    }
                }
                Msg::Combined(r) => {
                    self.combining = false;
                    match r {
                        Ok(l) if self.combined_open && self.full.as_ref().is_some_and(|f| (f.w, f.h) == (l.full.w, l.full.h)) => {
                            // A new palette or strength: the same image otherwise, the adjustments stay.
                            self.full = Some(l.full);
                            self.proxy = Some(l.proxy);
                            self.gen += 1;
                            self.shown = None;
                            self.before_tex = None;
                        }
                        Ok(l) => {
                            self.gen += 1;
                            self.combined_open = true;
                            self.loading = true;
                            let _ = self.tx.send(Msg::Loaded(self.gen, Ok(l)));
                        }
                        Err(e) => self.status = crate::trf!("Cannot combine: {}", tr_msg(&e)),
                    }
                    if self.combine_again {
                        self.combine_again = false;
                        self.recombine();
                    }
                }
                Msg::Loaded(gen, r) if gen == self.gen => {
                    self.loading = false;
                    match r {
                        Ok(l) => {
                            self.linear = io::is_astro(&l.path);
                            if !self.keep || self.full.is_none() {
                                self.p = FinishParams::for_input(self.linear);
                                self.mask.local = Local::default();
                            }
                            // The mask lies on the image; another shape needs a new one.
                            self.mask.fit(l.proxy.w, l.proxy.h);
                            self.status = crate::trf!("Opened {} ({}×{} px){}. Adjust on the left, save on the right.", basename(&l.path), l.full.w, l.full.h, if self.linear { tr(", linear data: stretched automatically") } else { "" });
                            self.name.suggested();
                            self.out = Self::default_out(&l.path, self.linear);
                            self.path_edit = l.path.clone();
                            self.path = l.path;
                            self.full = Some(l.full);
                            self.proxy = Some(l.proxy);
                            self.scale = l.scale;
                            self.icc = l.icc;
                            self.shown = None;
                            self.tex = None;
                            self.before_tex = None;
                            self.saved = None;
                            self.view.fit = true;
                            self.undo.clear();
                            self.redo.clear();
                            self.committed = None;
                            self.pending = None;
                            self.cropping = false;
                        }
                        Err(e) => self.status = crate::trf!("Cannot open: {}", tr_msg(&e)),
                    }
                }
                Msg::Loaded(..) => {}
                Msg::Preview(gen, r) => {
                    self.previewing = false;
                    if gen != self.gen {
                        continue;
                    }
                    match r {
                        Ok(pv) => {
                            let resized = self.shown.as_ref().map(|s| (s.result.w, s.result.h)) != Some((pv.result.w, pv.result.h));
                            if resized {
                                self.view.fit = true;
                            }
                            self.tex = Some(texture(ctx, "finish", &finish::display_view(&pv.result, self.display, &pv.result)));
                            self.tex_display = self.display;
                            self.before_tex = None;
                            self.shown = Some(*pv);
                        }
                        Err(e) => self.status = crate::trf!("Preview failed: {}", tr_msg(&e)),
                    }
                }
                Msg::Saved(r) => {
                    self.saving = false;
                    match r {
                        Ok((s, p)) => {
                            self.status = s;
                            self.saved = Some(*p);
                            self.last_saved = self.saving_to.take();
                        }
                        Err(e) => self.status = crate::trf!("Not saved: {}", tr_msg(&e)),
                    }
                }
            }
        }
        self.mask.poll();
        if let Some(m) = self.mask.message.take() {
            self.status = m;
        }
        if let Some((rx, what)) = &self.dialog {
            if let Ok(r) = rx.try_recv() {
                let what = *what;
                self.dialog = None;
                match r {
                    Picked::NoTool => self.status = tr_msg(dialogs::NO_DIALOG),
                    Picked::Files(f) if what == "open" => {
                        if let Some(f) = f.first() {
                            self.open(&f.clone());
                        }
                    }
                    Picked::Files(f) if what == "chan" => {
                        for p in f {
                            if self.chan_files.iter().any(|c| c.0 == p) {
                                continue;
                            }
                            // The filter from the header or name, else the first not yet used.
                            let used: Vec<Filter> = self.chan_files.iter().map(|c| c.1).collect();
                            let f = io::filter_of(&p).filter(|f| !used.contains(f)).or_else(|| [Filter::Ha, Filter::Oiii, Filter::Sii, Filter::L, Filter::R, Filter::G, Filter::B].into_iter().find(|f| !used.contains(f)));
                            if let Some(f) = f {
                                self.chan_files.push((p, f));
                            }
                        }
                        self.chans = None;
                    }
                    // Folder…: only where to save.
                    Picked::Save(Some(p)) if what == "output" => {
                        let p = dialogs::with_image_ext(p.trim(), if self.linear { "tif" } else { "jpg" });
                        self.name.picked(&self.out, &p);
                        self.out = p;
                    }
                    Picked::Save(Some(p)) => {
                        self.name.picked(&self.out, &p);
                        self.out = p;
                        self.save();
                    }
                    _ => {}
                }
            }
        }
        // The display mode changed: show the same result differently.
        if self.tex_display != self.display {
            if let Some(s) = &self.shown {
                self.tex = Some(texture(ctx, "finish", &finish::display_view(&s.result, self.display, &s.result)));
                self.before_tex = None;
            }
            self.tex_display = self.display;
        }
    }

    /// Start a preview when the settings differ from the shown ones.
    fn kick(&mut self) {
        let Some(px) = self.proxy.clone() else { return };
        let local = self.local();
        let want = self.shown_params();
        if self.previewing || self.shown.as_ref().is_some_and(|s| s.params == want && s.local == local) {
            return;
        }
        self.previewing = true;
        let (p, scale, tx, gen) = (want, self.scale, self.tx.clone(), self.gen);
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(|| {
                let mut m = Measured::default();
                let prepared = finish::prepare(&px, &p);
                finish::measure_inside(px.w, px.h, &prepared, &p, &mut m);
                let balanced = finish::balance(&prepared, &p, &mut m);
                let background = finish::background_points(&balanced);
                let stretched = finish::stretch(&balanced, &p, &mut m);
                let curve_hist = finish::curve_input_histograms(&stretched, &p);
                let mut result = finish::finish_tone(stretched, &p, scale);
                if let Some(l) = &local {
                    result = finish::with_local(result, px.w, px.h, &p, l, scale);
                }
                let sp = finish::starting_point(&p);
                let before = if sp == p {
                    result.clone()
                } else {
                    let mut m0 = Measured::default();
                    finish::measure_inside(px.w, px.h, &prepared, &sp, &mut m0);
                    finish::finish_tone(finish::stretch(&prepared, &sp, &mut m0), &sp, scale)
                };
                Box::new(Preview { params: p, prepared, before, result, measured: m, curve_hist, background, local })
            })
            .map_err(|_| panic_text());
            let _ = tx.send(Msg::Preview(gen, r));
        });
    }

    /// The settings the preview shows: while cropping, the whole image (no crop).
    fn shown_params(&self) -> FinishParams {
        if self.cropping {
            FinishParams { crop: [0.0; 4], ..self.p.clone() }
        } else {
            self.p.clone()
        }
    }

    // ----------------------------------------------------------------------
    // Undo / redo
    // ----------------------------------------------------------------------

    fn snap(&self) -> Snap {
        (self.p.clone(), self.mask.local.clone())
    }

    /// Record the state once a change has stayed the same for a moment (a slider
    /// drag or a brush stroke counts once).
    fn check_undo(&mut self) {
        if self.full.is_none() || self.loading {
            return;
        }
        let now = self.snap();
        let Some(c) = &self.committed else {
            self.committed = Some(now);
            return;
        };
        if *c == now {
            self.pending = None;
            return;
        }
        match &self.pending {
            Some((p, t)) if *p == now => {
                if t.elapsed() > std::time::Duration::from_millis(400) {
                    self.commit(now);
                }
            }
            _ => self.pending = Some((now, std::time::Instant::now())),
        }
    }

    fn commit(&mut self, new: Snap) {
        if let Some(old) = self.committed.take() {
            let label = change_label(&old, &new);
            self.undo.push((old, label));
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
        self.committed = Some(new);
        self.pending = None;
    }

    fn step(&mut self, redo: bool) {
        if self.full.is_none() {
            return;
        }
        // A change still settling counts first.
        let now = self.snap();
        if self.committed.as_ref().is_some_and(|c| *c != now) {
            self.commit(now);
        }
        let from = if redo { &mut self.redo } else { &mut self.undo };
        let Some((state, label)) = from.pop() else { return };
        let cur = self.committed.take().unwrap_or_else(|| self.snap());
        if redo { self.undo.push((cur, label.clone())) } else { self.redo.push((cur, label.clone())) }
        self.p = state.0.clone();
        self.mask.set_local(state.1.clone());
        self.committed = Some(state);
        self.pending = None;
        self.status = crate::trf!("{}: {}. ({} undo / {} redo steps left)", if redo { tr("Redone") } else { tr("Undone") }, label, self.undo.len(), self.redo.len());
    }

    // ----------------------------------------------------------------------
    // Presets
    // ----------------------------------------------------------------------

    fn preset_list(&mut self) -> Vec<String> {
        self.presets.get_or_insert_with(list_presets).clone()
    }

    fn save_preset(&mut self) {
        let name = self.preset_name.trim().to_string();
        let geo = FinishParams::default();
        let pr = Preset {
            look: FinishParams { quarter: geo.quarter, flip_h: geo.flip_h, angle: geo.angle, auto_crop: geo.auto_crop, crop: geo.crop, fisheye: geo.fisheye, fisheye_black: geo.fisheye_black, long_edge: geo.long_edge, jpeg_quality: geo.jpeg_quality, ..self.p.clone() },
            sky: self.mask.local.sky.clone(),
            ground: self.mask.local.ground.clone(),
            masks: self.mask.local.extra.iter().map(|l| l.look.clone()).collect(),
        };
        let r = toml::to_string(&pr).map_err(|e| e.to_string()).and_then(|t| {
            let dir = presets_dir();
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            std::fs::write(dir.join(format!("{}.toml", file_name(&name))), t).map_err(|e| e.to_string())
        });
        self.status = match r {
            Ok(()) => crate::trf!("Preset “{}” saved: the look without turning, cropping and size.", name),
            Err(e) => crate::trf!("Preset not saved: {}", tr_msg(&e.to_string())),
        };
        self.presets = None;
        self.preset_name.clear();
    }

    fn apply_preset(&mut self, name: &str) {
        let r = std::fs::read_to_string(presets_dir().join(format!("{name}.toml"))).map_err(|e| e.to_string()).and_then(|t| toml::from_str::<Preset>(&t).map_err(|e| e.to_string()));
        match r {
            Ok(pr) => {
                let c = &self.p;
                self.p = FinishParams { quarter: c.quarter, flip_h: c.flip_h, angle: c.angle, auto_crop: c.auto_crop, crop: c.crop, fisheye: c.fisheye, fisheye_black: c.fisheye_black, long_edge: c.long_edge, jpeg_quality: c.jpeg_quality, ..pr.look };
                let mut l = self.mask.local.clone();
                (l.sky, l.ground) = (pr.sky, pr.ground);
                for (k, q) in pr.masks.into_iter().take(finish::EXTRA_MASKS).enumerate() {
                    l.extra[k].look = q;
                }
                self.mask.set_local(l);
                self.status = crate::trf!("Preset “{}” applied (Ctrl+Z undoes it).", name);
            }
            Err(e) => self.status = crate::trf!("Cannot read preset “{}”: {}", name, tr_msg(&e.to_string())),
        }
    }

    fn ask_open(&mut self) {
        if self.dialog.is_none() {
            let (tx, rx) = channel();
            std::thread::spawn(move || {
                let r = dialogs::open_files(tr("Open image"), false, Some((tr("Images"), io::image_exts())));
                let _ = tx.send(r.map(Picked::Files).unwrap_or(Picked::NoTool));
            });
            self.dialog = Some((rx, "open"));
        }
    }

    fn ask_save(&mut self) {
        if self.full.is_none() {
            self.status = tr("Open an image first.").into();
        } else if self.dialog.is_none() {
            let ext = io::ext_of(&self.out);
            let ext = if ext.is_empty() { if self.linear { "tif" } else { "jpg" } } else { ext.as_str() };
            self.dialog = Some((dialogs::pick_save_typed(tr("Save result"), &self.name.to_write(&self.out, &self.names(), &super::savebox::exists), dialogs::output_types(ext, self.show.night)), "save"));
        }
    }

    /// Process the full image and save it to `self.out` (in the background).
    fn save(&mut self) {
        let (Some(full), Some(proxy)) = (self.full.clone(), self.proxy.clone()) else {
            self.status = tr("Open an image first.").into();
            return;
        };
        if self.saving {
            return;
        }
        // A name typed without a type: JPEG, or TIFF for linear data (as the suggested name).
        let out = dialogs::with_image_ext(self.out.trim(), if self.linear { "tif" } else { "jpg" });
        // An older result keeps its file, unless the user chose the name.
        let out = self.name.to_write(&out, &self.names(), &super::savebox::exists);
        self.out = out.clone();
        if let Err(e) = crate::sys::check_writable(&out) {
            self.status = crate::trf!("Not saved: {}", tr_msg(&e));
            return;
        }
        self.saving_to = Some(out.clone());
        let local = self.local();
        let need = self.save_memory(&full);
        let dir = std::path::Path::new(&out).parent().map(|d| d.to_path_buf()).unwrap_or_default();
        let (mem, _) = crate::sys::free_cached(&dir);
        let avail = mem - crate::sys::memory_reserve();
        if need > avail {
            self.status = crate::trf!("Not enough free RAM to finish the full image: needs ≈ {}, {} available (free disk space does not help). Close other programs, or crop the image more.", gb(need), gb(avail.max(0.0)));
            return;
        }
        self.saving = true;
        self.status = crate::trf!("Saving {} …", basename(&out));
        let (p, scale, tx) = (self.p.clone(), self.scale, self.tx.clone());
        // Linear only makes sense for linear input (a stretch is chosen).
        let linear = self.save_linear && p.stretch != StretchMode::Off && io::holds_linear(&io::ext_of(&out));
        let (source, camera) = (self.path.clone(), super::CameraData::now());
        // The file keeps the opened one's colour space; a stretch gives linear data the tone
        // curve (FITS / XISF data saved as shown is sRGB, as before).
        let icc = if linear || (p.stretch == StretchMode::Off && !io::is_astro(&self.path)) { self.icc.clone() } else { self.icc.clone().stretched() };
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(|| -> Result<(String, Box<Settings>), String> {
                // Measure on the preview copy, as shown, so the saved file looks the same.
                let mut m = Measured::default();
                let _ = finish::process(&proxy, &p, scale, &mut m);
                let mut img = if linear {
                    // The linear steps only: turn and crop, background, colour, white balance.
                    finish::balance(&finish::prepare(&full, &p), &p, &mut m)
                } else {
                    finish::process(&full, &p, 1.0, &mut m)
                };
                if let (Some(l), false) = (&local, linear) {
                    img = finish::with_local(img, full.w, full.h, &p, l, 1.0);
                }
                let img = finish::export_size(&img, &p);
                // The opened file's camera data (a panorama's: its reference photo's) goes along.
                let meta = io::Meta::with(icc, camera.read(&source));
                io::save_image_with(&out, &img, p.jpeg_quality, &meta)?;
                let extra = if linear { tr(", linear: stretch, light, curves, colour, detail and the sky / foreground looks left out") } else if local.is_some() { tr(", sky and foreground looks") } else { "" };
                Ok((crate::trf!("Saved {} ({}×{} px; {}{}).", out, img.w, img.h, finish::summary(&p, tr), extra), Box::new((p, local))))
            })
            .unwrap_or_else(|_| Err(panic_text()));
            let _ = tx.send(Msg::Saved(r));
        });
    }

    /// Working memory for saving the full image.
    /// Memory the save needs on top of the open image. Turning and cropping come
    /// first, so every later step works on the cropped size.
    fn save_memory(&self, full: &Img) -> f64 {
        let (w, h) = finish::cropped_size(full.w, full.h, &self.p);
        (w * h) as f64 * SAVE_BYTES_PER_PX * if self.mask.local.used() { 1.5 } else { 1.0 }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, KeyboardShortcut as Ks, Modifiers as Mo};
        let (save_as, save, open) = ctx.input_mut(|i| {
            (i.consume_shortcut(&Ks::new(Mo::COMMAND | Mo::SHIFT, Key::S)), i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::S)), i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::O)))
        });
        if save_as {
            self.ask_save();
        } else if save {
            if self.out.trim().is_empty() { self.ask_save() } else { self.save() }
        }
        if open {
            self.ask_open();
        }
        if !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_pressed(Key::F) && i.modifiers.is_none()) {
            self.view.fit = true;
        }
        if !ctx.egui_wants_keyboard_input() {
            let (z, y, sh) = ctx.input(|i| (i.modifiers.command && i.key_pressed(Key::Z), i.modifiers.command && i.key_pressed(Key::Y), i.modifiers.shift));
            if z {
                self.step(sh);
            } else if y {
                self.step(true);
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.poll(ctx);
        self.shortcuts(ctx);
        self.kick();
        self.check_undo();
        egui::Panel::left("finish_left").default_size(400.0).size_range(340.0..=650.0).resizable(true).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("fl").show(ui, |ui| self.left(ui));
        });
        egui::Panel::right("finish_right").default_size(330.0).size_range(300.0..=600.0).resizable(true).show(ui, |ui| {
            // What makes the file never scrolls out of view.
            if self.full.is_some() {
                egui::Panel::bottom("finish_save").resizable(false).show(ui, |ui| self.save_box(ui));
            }
            egui::ScrollArea::vertical().id_salt("fr").show(ui, |ui| self.right(ui));
        });
        egui::CentralPanel::default().show(ui, |ui| self.center(ui, ctx));
    }

    // ----------------------------------------------------------------------
    // Left: the image and the adjustments
    // ----------------------------------------------------------------------

    fn left(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr("Image"));
        ui.horizontal_wrapped(|ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut self.path_edit).desired_width(ui.available_width().min(260.0)).hint_text(tr("file path, Enter to open")));
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let p = self.path_edit.clone();
                self.open(&p);
            }
            if ui.button(tr("Open…")).on_hover_text(tr("Open an image: TIFF, PNG, JPEG, FITS, XISF or camera RAW (Ctrl+O)")).clicked() {
                self.ask_open();
            }
        });
        ui.checkbox(&mut self.keep, tr("Keep settings for the next image")).on_hover_text(tr("Give several images (e.g. panorama panels) the same look: open the next one without resetting the adjustments"));
        if self.show.night {
            let open = !self.chan_files.is_empty();
            let head = egui::CollapsingHeader::new(egui::RichText::new(tr("Combine channels")).strong()).id_salt("fin_combine").default_open(open);
            sections::show(ui, Sec::Combine, head, |ui| self.combine_section(ui));
        }
        if self.full.is_some() {
            let list = self.preset_list();
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Preset"));
                let mut chosen = None;
                egui::ComboBox::from_id_salt("fin_preset").selected_text(if list.is_empty() { tr("none saved yet") } else { tr("apply…") }).show_ui(ui, |ui| {
                    for n in &list {
                        if ui.selectable_label(false, n).clicked() {
                            chosen = Some(n.clone());
                        }
                    }
                }).response.on_hover_text(tr("Apply a saved look: stretch, white balance, light, curves, colour, detail and the sky / foreground looks (not the turn, crop or size)"));
                if let Some(n) = chosen {
                    self.apply_preset(&n);
                }
                let r = ui.add(egui::TextEdit::singleline(&mut self.preset_name).desired_width(110.0).hint_text(tr("name")));
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let ok = !self.preset_name.trim().is_empty();
                if ui.add_enabled(ok, egui::Button::new(tr("Save"))).on_hover_text(tr("Save the current look under this name")).clicked() || (enter && ok) {
                    self.save_preset();
                }
                if list.iter().any(|n| *n == file_name(self.preset_name.trim())) && ui.small_button(tr("Delete")).on_hover_text(tr("Delete the preset with this name")).clicked() {
                    let _ = std::fs::remove_file(presets_dir().join(format!("{}.toml", file_name(self.preset_name.trim()))));
                    self.status = crate::trf!("Preset “{}” deleted.", self.preset_name.trim());
                    self.presets = None;
                    self.preset_name.clear();
                }
            });
        }
        if self.full.is_some() && self.show.night {
            ui.horizontal_wrapped(|ui| {
                let mut lin = self.p.stretch != StretchMode::Off;
                if ui.checkbox(&mut lin, tr("Linear data (needs stretching)")).on_hover_text(tr("On for stacks saved as FITS / XISF (dark, unstretched). Off for images that already look right")).changed() {
                    self.p.stretch = if lin { StretchMode::MtfAuto } else { StretchMode::Off };
                }
            });
        }
        ui.separator();
        if self.full.is_none() {
            ui.label(egui::RichText::new(tr("The adjustments appear once an image is open.")).weak());
            return;
        }
        let d = FinishParams::default();
        let show = self.show;

        section(ui, Sec::Geometry, tr("Turn and crop"), true, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("⟲ 90°").clicked() {
                    self.p.quarter = (self.p.quarter + 3) % 4;
                }
                if ui.button("⟳ 90°").clicked() {
                    self.p.quarter = (self.p.quarter + 1) % 4;
                }
                ui.checkbox(&mut self.p.flip_h, tr("Mirror"));
            });
            egui::Grid::new("fin_geo").num_columns(2).show(ui, |ui| {
                super::stitch::angle(ui, tr("Rotate (°)"), &mut self.p.angle, 45.0, true);
                ui.label("");
                ui.checkbox(&mut self.p.auto_crop, tr("Cut away the empty corners"));
                ui.end_row();
            });
            // The crop in numbers (the frame on the image does the same by dragging).
            super::advanced(ui, show, "fin_crop_adv", |ui| {
                egui::Grid::new("fin_crop").num_columns(2).show(ui, |ui| {
                    for (k, l) in [tr("Crop left (%)"), tr("Crop top (%)"), tr("Crop right (%)"), tr("Crop bottom (%)")].iter().enumerate() {
                        let mut v = self.p.crop[k] * 100.0;
                        ui.label(*l);
                        if super::dflt(ui.add(egui::Slider::new(&mut v, 0.0..=45.0).step_by(0.5)), &mut v, 0.0).changed() {
                            self.p.crop[k] = v / 100.0;
                        }
                        ui.end_row();
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Shape:"));
                for (l, r) in [("3:2", 1.5), ("4:3", 4.0 / 3.0), ("16:9", 16.0 / 9.0), ("4:5", 0.8), ("1:1", 1.0), ("2:1", 2.0)] {
                    if ui.small_button(l).on_hover_text(tr("Crop to this shape, centred (turned to the image's orientation)")).clicked() {
                        self.crop_to(r);
                    }
                }
                if ui.small_button(tr("Free")).on_hover_text(tr("No crop")).clicked() {
                    self.p.crop = [0.0; 4];
                }
            });
            if ui.small_button(tr("Reset turn and crop")).clicked() {
                self.p.quarter = 0;
                self.p.flip_h = false;
                self.p.angle = 0.0;
                self.p.crop = d.crop;
                self.p.auto_crop = true;
            }
        });

        let on = if self.p.fisheye.is_some() { " •" } else { "" };
        section_id(ui, Sec::Fisheye, "fin_fisheye", &crate::trf!("Fisheye{}", on), false, |ui| self.fisheye_ui(ui));

        // Stretching linear data (stacks, FITS): for the night sky.
        if show.night && (self.p.stretch != StretchMode::Off || self.linear) {
            section(ui, Sec::Stretch, tr("Stretch"), true, |ui| self.stretch_ui(ui));
        }

        section(ui, Sec::WhiteBalance, tr("White balance"), true, |ui| {
            ui.horizontal_wrapped(|ui| {
                let t = if self.sampling { tr("◎ Drag over a grey area…") } else { tr("◎ Sample grey") };
                if ui.selectable_label(self.sampling, t).on_hover_text(tr("Then drag a rectangle over something that should be neutral grey or white (sky background, a cloud, a wall). The colour multipliers are set from it")).clicked() {
                    self.sampling = !self.sampling;
                }
                if self.p.wb != [1.0; 3] {
                    ui.label(egui::RichText::new(format!("× {:.2} {:.2} {:.2}", self.p.wb[0], self.p.wb[1], self.p.wb[2])).weak());
                    if ui.small_button(tr("Clear")).clicked() {
                        self.p.wb = [1.0; 3];
                    }
                }
            });
            if show.night {
                ui.checkbox(&mut self.p.neutral_bg, tr("Neutral background")).on_hover_text(tr("Make the darker half of the image (usually the sky background) neutral grey"));
            }
            temperature_controls(ui, &mut self.p, "fin_wb");
        });

        section(ui, Sec::Light, tr("Light"), true, |ui| {
            light_controls(ui, &mut self.p, "fin_tone");
        });

        if show.advanced() {
        section(ui, Sec::Curves, tr("Curves"), false, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (k, l) in [tr("RGB"), tr("Red"), tr("Green"), tr("Blue")].iter().enumerate() {
                    let edited = self.p.curves[k] != identity_curve();
                    if ui.selectable_label(self.curve_ch == k, if edited { format!("{l} •") } else { l.to_string() }).clicked() {
                        self.curve_ch = k;
                    }
                }
            });
            let k = self.curve_ch;
            let hist = self.shown.as_ref().map(|s| s.curve_hist[k].clone());
            curve_editor(ui, &mut self.p.curves[k], hist.as_deref(), CURVE_COLOURS[k]);
            ui.label(egui::RichText::new(tr("Click to add a point, drag to move it, right-click to remove it.")).weak().size(12.0));
            ui.horizontal_wrapped(|ui| {
                if ui.small_button(tr("Reset this curve")).clicked() {
                    self.p.curves[k] = identity_curve();
                }
                if ui.small_button(tr("Reset all curves")).clicked() {
                    self.p.curves = d.curves.clone();
                }
            });
        });

        }

        section(ui, Sec::Colour, tr("Colour"), true, |ui| {
            colour_controls(ui, &mut self.p, "fin_col", Some(&mut self.mix_pick));
        });

        section(ui, Sec::Detail, tr("Detail"), !self.show.simple, |ui| {
            detail_controls(ui, &mut self.p, "fin_det", show);
        });

        let edited = if self.mask.local.used() { " •" } else { "" };
        section_id(ui, Sec::Local, "fin_local", &crate::trf!("Sky and foreground{}", edited), false, |ui| self.local_ui(ui));

        self.hidden_sections(ui);
        if super::hidden_note(ui, show, &self.night_in_use()) {
            self.want_night = true;
        }
        ui.add_space(6.0);
        if ui.button(tr("↺ Reset all adjustments")).clicked() {
            let keep = (self.p.long_edge, self.p.jpeg_quality);
            self.p = FinishParams::for_input(self.linear);
            (self.p.long_edge, self.p.jpeg_quality) = keep;
        }
    }

    /// The line on hidden sections, and what was being done in them on the picture ends.
    fn hidden_sections(&mut self, ui: &mut egui::Ui) {
        let (p, d, show) = (&self.p, FinishParams::default(), self.show);
        let light = |p: &FinishParams| [p.exposure, p.contrast, p.highlights, p.midtones, p.shadows, p.whites, p.blacks, p.texture, p.clarity, p.dehaze];
        let mut v = vec![];
        if show.night {
            v.push((Sec::Combine, self.combined_open));
        }
        v.push((Sec::Geometry, (p.quarter, p.flip_h, p.angle, p.crop) != (d.quarter, d.flip_h, d.angle, d.crop)));
        v.push((Sec::Fisheye, p.fisheye.is_some()));
        if show.night && (p.stretch != StretchMode::Off || self.linear) {
            v.push((Sec::Stretch, p.stretch != StretchMode::Off));
        }
        v.push((Sec::WhiteBalance, (p.wb, p.neutral_bg, p.temperature, p.tint) != (d.wb, d.neutral_bg, d.temperature, d.tint)));
        v.push((Sec::Light, light(p) != light(&d)));
        if show.advanced() {
            v.push((Sec::Curves, p.curves != d.curves));
        }
        v.push((Sec::Colour, (p.saturation, p.vibrance, p.mixer) != (d.saturation, d.vibrance, d.mixer)));
        v.push((Sec::Detail, (p.noise, p.color_noise, p.star_reduce, p.sharpen) != (d.noise, d.color_noise, d.star_reduce, d.sharpen)));
        v.push((Sec::Local, self.mask.local.used()));
        sections::note(ui, &v);
        let off = |s| sections::hidden(ui.ctx(), s);
        if off(Sec::WhiteBalance) {
            self.sampling = false;
        }
        if off(Sec::Colour) {
            self.mix_pick = false;
        }
        if off(Sec::Fisheye) {
            self.drawing_circle = false;
        }
        if off(Sec::Local) {
            self.mask.painting = false;
        }
    }

    /// The mask and the sky / foreground looks.
    fn local_ui(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new(tr("Adjust the sky and the foreground separately, on top of everything above: e.g. less noise and smaller stars in the sky, a brighter, warmer foreground. Paint or detect the mask, then set the looks. ✚ Mask adds a mask of its own (up to three more), e.g. to fix a gradient at the horizon.")).weak().size(12.0));
        if self.mask.painting {
            self.sampling = false;
        }
        // The look chosen also chooses the mask painted: sky / foreground share one.
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("Adjust:"));
            let names = [tr("Sky"), tr("Foreground"), tr("Mask 3"), tr("Mask 4"), tr("Mask 5")];
            // Masks 3 … 5 only once added (or in use: painted, or with a look).
            let used = (0..3).rev().find(|&j| self.mask.mask_of(j + 1).any() || finish::look_used(self.local_look(j + 2))).map_or(0, |j| j + 1);
            let n = self.extra_masks.max(used).max(self.local_k.saturating_sub(1));
            for (k, t) in names.iter().enumerate().take(2 + n) {
                let edited = finish::look_used(self.local_look(k));
                let text = if edited { format!("{t} •") } else { t.to_string() };
                if ui.selectable_label(self.local_k == k, super::mask::target_text(text, k.saturating_sub(1))).clicked() {
                    self.local_k = k;
                }
            }
            if n < 3 && ui.small_button(tr("✚ Mask")).on_hover_text(tr("Add a mask with a look of its own: paint where it applies")).clicked() {
                self.extra_masks = n + 1;
                self.local_k = n + 2;
            }
        });
        let k = self.local_k;
        self.mask.set_layer(k.saturating_sub(1));
        self.mask.controls(ui, self.proxy.clone());
        ui.add_space(4.0);
        if k < 2 && !self.mask.has_sky() {
            ui.colored_label(Color32::from_rgb(230, 150, 30), tr("Nothing is sky yet: paint the mask or detect the sky."));
        }
        if k >= 2 && !self.mask.mask_of(k - 1).any() {
            ui.colored_label(Color32::from_rgb(230, 150, 30), tr("This mask is empty: paint where its look should apply (✎ Paint above)."));
        }
        let id = ["fin_sky", "fin_fg", "fin_m3", "fin_m4", "fin_m5"][k];
        let show = self.show;
        let q = self.local_look_mut(k);
        light_controls(ui, q, &format!("{id}_light"));
        temperature_controls(ui, q, &format!("{id}_temp"));
        colour_controls(ui, q, &format!("{id}_col"), None);
        detail_controls(ui, q, &format!("{id}_det"), show);
        let reset = match k {
            0 => tr("Reset the sky look"),
            1 => tr("Reset the foreground look"),
            _ => tr("Reset this mask's look"),
        };
        if ui.small_button(reset).clicked() {
            *q = FinishParams::default();
        }
    }

    /// The look of the sky (0), the foreground (1) or masks 3 … 5 (2 … 4).
    fn local_look(&self, k: usize) -> &FinishParams {
        match k {
            0 => &self.mask.local.sky,
            1 => &self.mask.local.ground,
            _ => &self.mask.local.extra[k - 2].look,
        }
    }

    fn local_look_mut(&mut self, k: usize) -> &mut FinishParams {
        match k {
            0 => &mut self.mask.local.sky,
            1 => &mut self.mask.local.ground,
            _ => &mut self.mask.local.extra[k - 2].look,
        }
    }

    fn stretch_ui(&mut self, ui: &mut egui::Ui) {
        egui::Grid::new("fin_str").num_columns(2).show(ui, |ui| {
            ui.label(tr("Method"));
            egui::ComboBox::from_id_salt("fin_stretch").selected_text(tr(self.p.stretch.name())).show_ui(ui, |ui| {
                for m in StretchMode::ALL {
                    ui.selectable_value(&mut self.p.stretch, m, tr(m.name()));
                }
            });
            ui.end_row();
            match self.p.stretch {
                StretchMode::MtfAuto => {
                    slider(ui, tr("Background"), &mut self.p.target, FinishParams::default().target, 0.05..=0.5, tr("Brightness of the sky background after stretching"));
                    ui.label("");
                    ui.checkbox(&mut self.p.unlinked, tr("Each colour on its own")).on_hover_text(tr("Measures red, green and blue separately: removes a colour cast, but can shift star colours"));
                    ui.end_row();
                }
                StretchMode::MtfManual => {
                    log_slider(ui, tr("Black point"), &mut self.p.black, FinishParams::default().black, 0.0..=0.5, tr("Everything darker becomes black"));
                    slider(ui, tr("Midtones"), &mut self.p.mid, FinishParams::default().mid, 0.0001..=0.9999, tr("Lower = brighter (the value that becomes 50 % grey)"));
                    slider(ui, tr("White point"), &mut self.p.white, FinishParams::default().white, 0.1..=1.0, tr("Everything brighter becomes white"));
                }
                StretchMode::Asinh => {
                    ui.label(tr("Stretch factor"));
                    super::dflt(ui.add(egui::Slider::new(&mut self.p.asinh, 1.0..=10000.0).logarithmic(true)), &mut self.p.asinh, FinishParams::default().asinh).on_hover_text(tr("1 = almost none, 10000 = very strong. Long deep-sky stacks with a faint background need several thousand"));
                    ui.end_row();
                    log_slider(ui, tr("Black point"), &mut self.p.black, FinishParams::default().black, 0.0..=0.5, tr("Subtracted before stretching"));
                }
                StretchMode::Ghs => {
                    slider(ui, tr("Stretch ln(D+1)"), &mut self.p.ghs_d, FinishParams::default().ghs_d, 0.0..=10.0, tr("How strong the stretch is"));
                    slider(ui, tr("Local intensity b"), &mut self.p.ghs_b, FinishParams::default().ghs_b, -5.0..=15.0, tr("Concentrates the stretch around the symmetry point: higher = narrower, more contrast there"));
                    log_slider(ui, tr("Symmetry point"), &mut self.p.ghs_sp, FinishParams::default().ghs_sp, 0.0..=1.0, tr("Brightness where the stretch is strongest (put it at the sky background: use the histogram)"));
                    if !self.show.simple {
                        log_slider(ui, tr("Protect shadows"), &mut self.p.ghs_lp, FinishParams::default().ghs_lp, 0.0..=1.0, tr("Below this the curve is a straight line: keeps dark areas from being stretched"));
                        slider(ui, tr("Protect highlights"), &mut self.p.ghs_hp, FinishParams::default().ghs_hp, 0.0..=1.0, tr("Above this the curve is a straight line: keeps stars from swelling"));
                    }
                    log_slider(ui, tr("Black point"), &mut self.p.black, FinishParams::default().black, 0.0..=0.5, tr("Subtracted before stretching"));
                }
                _ => {}
            }
        });
        if self.p.stretch.invertible() {
            ui.checkbox(&mut self.p.inverse, tr("Inverse")).on_hover_text(tr("The inverse curve: compresses the bright end instead of lifting the dark end (undoes too strong a stretch)"));
        }
        if matches!(self.p.stretch, StretchMode::Asinh | StretchMode::Ghs) {
            ui.checkbox(&mut self.p.keep_colour, tr("Keep star colours")).on_hover_text(tr("Stretch the brightness and keep each pixel's colour. Off: red, green and blue are stretched separately (more saturated sky, paler stars)"));
        }
        if self.p.stretch == StretchMode::MtfAuto {
            if let Some(bm) = self.shown.as_ref().and_then(|s| s.measured.stretch) {
                if ui.small_button(tr("Auto → manual")).on_hover_text(tr("Continue by hand from the automatic values (the average of the three colours)")).clicked() {
                    self.p.stretch = StretchMode::MtfManual;
                    self.p.black = (bm[0].0 + bm[1].0 + bm[2].0) / 3.0;
                    self.p.mid = (bm[0].1 + bm[1].1 + bm[2].1) / 3.0;
                    self.p.white = 1.0;
                }
            }
        }
        if matches!(self.p.stretch, StretchMode::Asinh | StretchMode::Ghs | StretchMode::MtfManual) {
            if let Some((black, sp)) = self.shown.as_ref().map(|s| s.background) {
                let tip = if self.p.stretch == StretchMode::Ghs { tr("Black point just below the sky background, symmetry point on it") } else { tr("Black point just below the sky background") };
                if ui.small_button(tr("Points from the background")).on_hover_text(tip).clicked() {
                    self.p.black = black;
                    if self.p.stretch == StretchMode::Ghs {
                        self.p.ghs_sp = sp;
                    }
                }
            }
        }
        if self.p.stretch != StretchMode::Off {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.p.bg_extraction, tr("Background extraction")).on_hover_text(tr("Before stretching: removes smooth gradients (light pollution, moon)"));
                ui.checkbox(&mut self.p.color_calibration, tr("Colour calibration")).on_hover_text(tr("Before stretching: neutral sky background, average star white"));
            });
            if self.p.bg_extraction {
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr("Model"));
                    ui.selectable_value(&mut self.p.bg_rbf, false, tr("Polynomial")).on_hover_text(tr("A smooth surface: for landscapes (the ground and the sky's edge would bend a flexible one)"));
                    ui.selectable_value(&mut self.p.bg_rbf, true, "RBF").on_hover_text(tr("A flexible surface through samples across the image: follows uneven light pollution; for images that are all sky (deep sky, or a fisheye in fisheye mode)"));
                });
                ui.label(egui::RichText::new(if self.p.bg_rbf {
                    tr("RBF: follows uneven light pollution (a town on one side, patches). Only for pictures that are all sky: with a landscape it bends into the ground and the horizon. If a nebula or the Milky Way gets darker, lower Strength.")
                } else {
                    tr("Polynomial: one smooth, gentle gradient over the whole picture. The safe choice with a landscape. Use RBF for an all-sky picture with uneven light pollution.")
                }).weak().size(12.0));
                if self.p.fisheye.is_some() {
                    ui.weak(tr("Fisheye mode: measured inside the circle only."));
                }
                let mut pc = self.p.bg_strength * 100.0;
                if super::dflt(ui.add(egui::Slider::new(&mut pc, 0.0..=100.0).step_by(5.0).suffix(" %").text(tr("Strength"))), &mut pc, 100.0).on_hover_text(tr("How much of the gradient found is taken out: lower when a large nebula or galaxy gets darkened around (the model took part of it for background)")).changed() {
                    self.p.bg_strength = pc / 100.0;
                }
            }
        }
    }

    /// Crop to the shape `r` (width / height, turned to the image's orientation), centred.
    fn crop_to(&mut self, r: f64) {
        let Some(full) = &self.full else { return };
        let mut p = self.p.clone();
        p.crop = [0.0; 4];
        let (w, h) = finish::cropped_size(full.w, full.h, &p);
        let (w, h) = (w as f64, h as f64);
        let r = if (h > w) != (r < 1.0) && r != 1.0 { 1.0 / r } else { r };
        self.p.crop = if w / h > r {
            let m = (1.0 - h * r / w) / 2.0;
            [m, 0.0, m, 0.0]
        } else {
            let m = (1.0 - w / r / h) / 2.0;
            [0.0, m, 0.0, m]
        };
    }

    // ----------------------------------------------------------------------
    // Right: histogram and saving
    // ----------------------------------------------------------------------

    fn right(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr("Histogram"));
        match &self.shown {
            Some(s) => super::stitch::histogram(ui, &s.result, None),
            None => {
                ui.label(egui::RichText::new("—").weak());
            }
        }
        ui.separator();
        ui.heading(tr("Size of the file"));
        let Some(full) = self.full.clone() else {
            ui.label(egui::RichText::new(tr("Open an image first.")).weak());
            return;
        };
        egui::Grid::new("fin_out").num_columns(2).show(ui, |ui| {
            ui.label(tr("Size"));
            let (cw, ch) = finish::cropped_size(full.w, full.h, &self.p);
            let long = cw.max(ch);
            let txt = if self.p.long_edge == 0 || self.p.long_edge >= long { tr("Full size").to_string() } else { crate::trf!("{} px long side", self.p.long_edge) };
            egui::ComboBox::from_id_salt("fin_size").selected_text(txt).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.p.long_edge, 0, tr("Full size"));
                for (v, l) in [(3840, tr("3840 px (4K screen)")), (2560, tr("2560 px")), (2048, tr("2048 px (web, forums)")), (1920, tr("1920 px (Full HD)")), (1600, tr("1600 px")), (1080, tr("1080 px (Instagram)"))] {
                    if v < long {
                        ui.selectable_value(&mut self.p.long_edge, v, l);
                    }
                }
            });
            ui.end_row();
            ui.label("");
            // 0 means full size: say so instead of showing "0 px".
            ui.add(egui::DragValue::new(&mut self.p.long_edge).range(0..=60000).speed(10)
                .custom_formatter(|v, _| if v < 0.5 { tr("full size").to_string() } else { format!("{v:.0} px") })
                .custom_parser(|s| s.trim().trim_end_matches("px").trim().parse::<f64>().ok().or(Some(0.0))))
                .on_hover_text(tr("Longest side of the saved image in pixels (drag, or double-click and type); 0 = full size"));
            ui.end_row();
            if matches!(io::ext_of(&self.out).as_str(), "jpg" | "jpeg") {
                ui.label(tr("JPEG quality"));
                super::dflt(ui.add(egui::Slider::new(&mut self.p.jpeg_quality, 50..=100)), &mut self.p.jpeg_quality, FinishParams::default().jpeg_quality);
                ui.end_row();
            }
        });
        super::exif_checkbox(ui);
        ui.separator();
        let extra = if self.mask.local.used() { tr(", sky and foreground looks") } else { "" };
        ui.label(egui::RichText::new(crate::trf!("In use: {}{}", finish::summary(&self.p, tr), extra)).weak().size(12.0));
    }

    /// Always in view under the histogram: the file, what it will hold, and ⬇ Save.
    fn save_box(&mut self, ui: &mut egui::Ui) {
        let Some(full) = self.full.clone() else { return };
        ui.add_space(4.0);
        let ext = if self.linear { "tif" } else { "jpg" };
        let names = self.names();
        let taken: Option<&dyn Fn(&str) -> bool> = if self.saving { None } else { Some(&super::savebox::exists) };
        if super::savebox::file_row(ui, "fin_out", &mut self.out, &mut self.name, (".", "result", ext), &names, self.show.night, taken) && self.dialog.is_none() {
            self.dialog = Some((dialogs::pick_save(tr("Save as"), &self.out), "output"));
        }
        // Linear or stretched: a choice only for data that is stretched here.
        let ext = io::ext_of(&self.out);
        let choice = self.p.stretch != StretchMode::Off && self.show.night && io::holds_linear(&ext);
        if choice {
            ui.horizontal_wrapped(|ui| {
                for (v, t) in [(false, tr("Stretched (for viewing)")), (true, tr("Linear (for processing)"))] {
                    if ui.radio(self.save_linear == v, t).on_hover_text(super::save_kind_tip(v)).clicked() {
                        self.save_linear = v;
                    }
                }
            });
        }
        let what = if choice && self.save_linear {
            tr("Saved linear: only turn and crop, background, colour calibration and white balance are applied.")
        } else if io::is_astro(&self.out) {
            tr("FITS / XISF get the finished (stretched) image here, as 32-bit float.")
        } else {
            tr("The file gets the picture you see.")
        };
        let (ow, oh) = finish::output_size(full.w, full.h, &self.p);
        ui.label(egui::RichText::new(format!("{what} {ow} × {oh} px ({:.1} MP)", (ow * oh) as f64 / 1e6)).size(12.5));
        // The memory it needs: on the button; here only when there is not enough.
        let need = self.save_memory(&full);
        let dir = std::path::Path::new(&self.out).parent().map(|d| d.to_path_buf()).unwrap_or_default();
        let avail = crate::sys::free_cached(&dir).0 - crate::sys::memory_reserve();
        let needs = crate::trf!("Saving needs ≈ {} of RAM ({} available).", gb(need), gb(avail.max(0.0)));
        if need > avail {
            ui.label(egui::RichText::new(crate::trf!("⚠ {} Close other programs or crop first.", needs)).color(Color32::from_rgb(230, 150, 30)).size(12.5));
        }
        ui.add_space(4.0);
        ui.add_enabled_ui(!self.saving, |ui| {
            ui.horizontal(|ui| {
                let big = |t: &str, w: f32| egui::Button::new(egui::RichText::new(t).strong().size(15.0)).min_size(egui::vec2(w, 34.0));
                if ui.add(big(tr("Save as…"), 105.0)).on_hover_text(tr("Choose the file (Ctrl+Shift+S)")).clicked() {
                    self.ask_save();
                }
                let w = ui.available_width();
                if ui.add(big(tr("⬇ Save"), w)).on_hover_text(format!("{}\n{needs}", tr("Process the full image and save it (Ctrl+S)"))).clicked() {
                    self.save();
                }
            });
        });
        if let Some(f) = self.last_saved.clone().filter(|f| std::path::Path::new(f).exists()) {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Show in folder")).on_hover_text(crate::trf!("Last saved: {}", f)).clicked() {
                    dialogs::show_in_folder(&f);
                }
                let now = (self.p.clone(), self.local());
                if !self.saving && self.saved.as_ref().is_some_and(|s| *s != now) {
                    ui.colored_label(Color32::from_rgb(230, 150, 30), tr("changed since it was saved"));
                }
            });
        }
        ui.add_space(4.0);
    }

    // ----------------------------------------------------------------------
    // Centre: the preview
    // ----------------------------------------------------------------------

    fn center(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut compare = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Fit")).on_hover_text(tr("Whole image in view (F)")).clicked() {
                self.view.fit = true;
            }
            if ui.button("1:1").on_hover_text(tr("One preview pixel per screen pixel")).clicked() {
                // The view counts in points: several screen pixels with larger text or on a fine screen.
                self.view.zoom = 1.0 / ctx.pixels_per_point();
            }
            let tip = |v: &Vec<(Snap, String)>, key: &str| format!("{} ({key})", v.last().map(|u| u.1.clone()).unwrap_or_else(|| tr("nothing").into()));
            // A change still settling (the last 0.4 s) can be undone too.
            if ui.add_enabled(!self.undo.is_empty() || self.pending.is_some(), egui::Button::new(" ↶ ")).on_hover_text(format!("{}: {}", tr("Undo"), tip(&self.undo, "Ctrl+Z"))).on_disabled_hover_text(tr("Nothing to undo")).clicked() {
                self.step(false);
            }
            if ui.add_enabled(!self.redo.is_empty(), egui::Button::new(" ↷ ")).on_hover_text(format!("{}: {}", tr("Redo"), tip(&self.redo, "Ctrl+Y"))).on_disabled_hover_text(tr("Nothing to redo")).clicked() {
                self.step(true);
            }
            let crop_txt = if self.cropping { tr("✂ Crop: done") } else { tr("✂ Crop") };
            if ui.selectable_label(self.cropping, crop_txt).on_hover_text(tr("Crop on the image: drag a frame, drag its edges or corners to adjust it, drag inside it to move it. Click again when done")).clicked() {
                self.cropping = !self.cropping;
                self.crop_drag = None;
                if self.cropping {
                    self.mask.painting = false;
                    self.sampling = false;
                }
            }
            let c = ui.button(tr("◐ Compare")).on_hover_text(tr("Hold to see the image before white balance, light, curves, colour and detail (or hold B)"));
            compare = c.is_pointer_button_down_on() || (!ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_down(egui::Key::B)));
            if self.show.night {
                super::view_stretch_ui(ui, "fin_disp", &mut self.display, None);
            }
            if self.mask.painting {
                self.cropping = false;
                ui.colored_label(Color32::from_rgb(120, 170, 255), tr("Painting the mask: left = sky, right = foreground, wheel = brush size"));
            }
            if self.cropping {
                ui.colored_label(Color32::from_rgb(255, 210, 0), tr("Cropping: the whole image is shown"));
            }
            // One thing at a time on the picture.
            if self.sampling || self.mask.painting || self.cropping || self.drawing_circle {
                self.mix_pick = false;
            }
            if self.mix_pick {
                ui.colored_label(Color32::from_rgb(255, 210, 0), tr("Colour mixer: drag up or down on a colour in the picture"));
            }
            if self.busy() {
                ui.spinner();
            }
        });
        ui.label(egui::RichText::new(&self.status).size(12.5));
        // A linear file is not the picture shown: say so over it.
        if self.show.night && self.save_linear && self.p.stretch != StretchMode::Off && io::holds_linear(&io::ext_of(&self.out)) {
            ui.label(egui::RichText::new(tr("The file will hold the linear data: only turn and crop, background, colour calibration and white balance (dark in ordinary viewers). The picture shows the finished look, which is not saved.")).color(Color32::from_rgb(230, 150, 30)).size(12.0));
        }
        if self.scale < 1.0 && self.shown.is_some() {
            ui.label(egui::RichText::new(crate::trf!("Preview at {} % of full size; the full image is processed when saving.", format!("{:.0}", self.scale * 100.0))).weak().size(12.0));
        }
        let Some(s) = &self.shown else {
            super::logo::splash(ui, if self.loading { tr("Loading…") } else { tr("Open an image (Ctrl+O), or use “Use in Post-processing” in the Star stacking tab or “Post-process” after saving a panorama.") });
            return;
        };
        let (w, h) = (s.result.w as f64, s.result.h as f64);
        if compare && self.before_tex.is_none() {
            self.before_tex = Some(texture(ctx, "finish_before", &finish::display_view(&s.before, self.display, &s.before)));
        }
        let tex = if compare { self.before_tex.as_ref() } else { self.tex.as_ref() };
        let Some(tex) = tex.cloned() else { return };
        // The mask on the shown (turned and cropped) image; it lies on the source image.
        let (src, geo, out) = (self.proxy.as_ref().map_or((1, 1), |p| (p.w, p.h)), s.params.clone(), (s.result.w, s.result.h));
        self.mask.wheel(ui);
        let ov = if compare { None } else { self.mask.overlay(ctx, src, &geo, out) };
        let b = [0.5, w + 0.5, 0.5, h + 0.5];
        let mut layers = vec![(&tex, b)];
        if let Some(t) = &ov {
            layers.push((t, b));
        }
        let shown = image_view(ui, &mut self.view, (w, h), &layers, !self.sampling && !self.mask.painting && !self.cropping && !self.drawing_circle && !self.mix_pick);
        self.mask.input(ui, &shown, src, &geo, out);
        if self.cropping && s.params.crop == [0.0; 4] {
            self.crop_input(ui, &shown, w, h);
        }
        if !compare {
            self.fisheye_input(ui, &shown, src, &geo, out);
        }
        let Some(s) = &self.shown else { return };
        if compare {
            ui.painter().text(shown.rect.left_top() + egui::vec2(8.0, 8.0), egui::Align2::LEFT_TOP, "Before", egui::FontId::proportional(16.0), Color32::WHITE);
        }
        if self.mix_pick && !compare {
            let kind = super::mixer::tab(ctx).min(2);
            let parts = |p: egui::Pos2| {
                let (x, y) = shown.to_image(p);
                finish::mixer_input(&s.prepared, &s.params, x, y, &s.measured).map(crate::mixer::parts)
            };
            if shown.resp.drag_started() {
                // Where the button went down: a drag counts only after a few points.
                let at = ctx.input(|i| i.pointer.press_origin());
                self.mix_drag = at.and_then(|p| super::mixer::Drag::new(p.y, parts(p)?, self.p.mixer));
            }
            if let (Some(d), Some(p)) = (&self.mix_drag, shown.resp.interact_pointer_pos()) {
                self.p.mixer = d.at(p.y, kind);
            }
            if shown.resp.drag_stopped() {
                self.mix_drag = None;
            }
            if let Some(p) = shown.resp.hover_pos().filter(|_| self.mix_drag.is_none()) {
                if let Some(w) = parts(p) {
                    shown.resp.clone().on_hover_text_at_pointer(super::mixer::describe(w));
                }
                ctx.set_cursor_icon(egui::CursorIcon::ResizeVertical);
            }
        }
        if self.sampling {
            let pos = shown.resp.interact_pointer_pos();
            if shown.resp.drag_started() {
                self.sample_from = pos.map(|p| shown.to_image(p));
            }
            if let (Some(a), Some(p)) = (self.sample_from, pos.or(shown.resp.hover_pos())) {
                let b = shown.to_image(p);
                let r = Rect::from_two_pos(shown.to_screen(a.0, a.1), shown.to_screen(b.0, b.1));
                ui.painter().rect_stroke(r, 0.0, Stroke::new(1.5, Color32::from_rgb(255, 210, 0)), egui::StrokeKind::Middle);
                if shown.resp.drag_stopped() {
                    let wb = finish::sample_wb(&s.prepared, a, b, self.p.stretch == StretchMode::Off);
                    self.sample_from = None;
                    self.sampling = false;
                    match wb {
                        Some(wb) => {
                            self.p.wb = wb;
                            (self.p.temperature, self.p.tint) = (0.0, 0.0);
                            self.status = tr("White balance set from the sampled area.").into();
                        }
                        None => self.status = tr("The sampled area is black or outside the image: try another one.").into(),
                    }
                }
            }
        }
    }
}

impl FinishTab {
    /// Fisheye mode: find or draw the image circle.
    fn fisheye_ui(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new(tr("For a circular fisheye: outside the image circle no mask or look applies, and background extraction and the automatic stretch measure inside it only.")).weak().size(12.0));
        ui.horizontal_wrapped(|ui| {
            let src = self.proxy.clone();
            if ui.add_enabled(src.is_some(), egui::Button::new(tr("◯ Find the circle"))).on_hover_text(tr("Find the lit image circle (dark corners around it)")).clicked() {
                if let Some(img) = &src {
                    match finish::fisheye_circle(img) {
                        Some((cx, cy, r)) => {
                            self.p.fisheye = Some([cx, cy, r]);
                            self.status = tr("Image circle found: check the yellow outline, or draw it yourself.").into();
                        }
                        None => self.status = tr("No dark corners around a lit circle: draw the circle yourself (✎ Draw the circle).").into(),
                    }
                }
            }
            let t = if self.drawing_circle { tr("✎ Drag from the centre…") } else { tr("✎ Draw the circle") };
            if ui.selectable_label(self.drawing_circle, t).on_hover_text(tr("Press at the circle's centre and drag out to its edge")).clicked() {
                self.drawing_circle = !self.drawing_circle;
                self.circle_from = None;
                if self.drawing_circle {
                    (self.mask.painting, self.sampling, self.cropping) = (false, false, false);
                }
            }
            if ui.add_enabled(self.p.fisheye.is_some(), egui::Button::new(tr("Off"))).on_hover_text(tr("Fisheye mode off: everything applies to the whole image")).clicked() {
                self.p.fisheye = None;
                self.drawing_circle = false;
            }
        });
        if let Some([cx, cy, r]) = self.p.fisheye {
            ui.checkbox(&mut self.p.fisheye_black, tr("Black outside the circle")).on_hover_text(tr("Make everything outside the circle black (noise, glow and the lens's rim)"));
            ui.label(egui::RichText::new(crate::trf!("Circle: centre {} %, {} % of the width, radius {} %.", format!("{:.1}", cx * 100.0), format!("{:.1}", cy * 100.0), format!("{:.1}", r * 100.0))).weak().size(12.0));
        }
    }

    /// Fisheye mode on the view `s`: draw the circle (when drawing) and its outline.
    fn fisheye_input(&mut self, ui: &egui::Ui, s: &super::Shown, src: (usize, usize), geo: &FinishParams, out: (usize, usize)) {
        let (gw, gh) = finish::geometry_size(src.0, src.1, geo);
        let (kx, ky) = (gw as f64 / out.0.max(1) as f64, gh as f64 / out.1.max(1) as f64);
        let sw = src.0.max(1) as f64;
        if self.drawing_circle {
            let to_src = |p: Pos2| {
                let (x, y) = s.to_image(p);
                finish::source_point(src.0, src.1, geo, (x - 0.5) * kx, (y - 0.5) * ky)
            };
            if s.resp.drag_started() {
                self.circle_from = s.resp.interact_pointer_pos().map(to_src);
            }
            if let (Some(a), Some(p)) = (self.circle_from, s.resp.interact_pointer_pos()) {
                let b = to_src(p);
                let r = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
                if r > 2.0 {
                    self.p.fisheye = Some([a.0 / sw, a.1 / sw, r / sw]);
                }
            }
            if s.resp.drag_stopped() {
                self.circle_from = None;
                self.drawing_circle = false;
                if self.p.fisheye.is_some() {
                    self.status = tr("Image circle drawn: outside it no mask or look applies.").into();
                }
            }
        }
        if let Some([cx, cy, r]) = self.p.fisheye {
            let pts: Vec<Pos2> = (0..=96)
                .map(|i| {
                    let t = i as f64 / 96.0 * std::f64::consts::TAU;
                    let (gx, gy) = finish::geometry_point(src.0, src.1, geo, (cx + r * t.cos()) * sw, (cy + r * t.sin()) * sw);
                    s.to_screen(gx / kx + 0.5, gy / ky + 0.5)
                })
                .collect();
            let p = ui.painter().with_clip_rect(s.rect);
            p.add(egui::Shape::line(pts, Stroke::new(1.5, super::mark_a(super::Mark::Crop, 200))));
        }
    }

    /// Crop on the shown (uncropped) image of `w × h`: draw, resize or move the frame.
    fn crop_input(&mut self, ui: &egui::Ui, s: &super::Shown, w: f64, h: f64) {
        let c = self.p.crop;
        let mut f = [c[0], c[1], 1.0 - c[2], 1.0 - c[3]]; // x0, y0, x1, y1 as fractions
        let to_frac = |p: Pos2| {
            let (x, y) = s.to_image(p);
            (((x - 0.5) / w).clamp(0.0, 1.0), ((y - 0.5) / h).clamp(0.0, 1.0))
        };
        let screen = |f: &[f64; 4]| Rect::from_min_max(s.to_screen(f[0] * w + 0.5, f[1] * h + 0.5), s.to_screen(f[2] * w + 0.5, f[3] * h + 0.5));
        let r = screen(&f);
        let grip_at = |p: Pos2| -> CropGrip {
            let near = 8.0;
            let inside_y = p.y > r.top() - near && p.y < r.bottom() + near;
            let inside_x = p.x > r.left() - near && p.x < r.right() + near;
            let e = [(p.x - r.left()).abs() < near && inside_y, (p.y - r.top()).abs() < near && inside_x, (p.x - r.right()).abs() < near && inside_y, (p.y - r.bottom()).abs() < near && inside_x];
            if e.iter().any(|v| *v) {
                CropGrip::Edges(e)
            } else if r.contains(p) && c != [0.0; 4] {
                CropGrip::Move
            } else {
                CropGrip::New
            }
        };
        if let Some(p) = s.resp.hover_pos() {
            let icon = match self.crop_drag.map(|d| d.0).unwrap_or_else(|| grip_at(p)) {
                CropGrip::Edges([l, t, rr, b]) if (l && t) || (rr && b) => egui::CursorIcon::ResizeNwSe,
                CropGrip::Edges([l, t, rr, b]) if (rr && t) || (l && b) => egui::CursorIcon::ResizeNeSw,
                CropGrip::Edges([l, _, rr, _]) if l || rr => egui::CursorIcon::ResizeHorizontal,
                CropGrip::Edges(_) => egui::CursorIcon::ResizeVertical,
                CropGrip::Move => egui::CursorIcon::Grab,
                CropGrip::New => egui::CursorIcon::Crosshair,
            };
            ui.ctx().set_cursor_icon(icon);
        }
        if s.resp.drag_started_by(egui::PointerButton::Primary) {
            if let Some(p) = s.resp.interact_pointer_pos() {
                self.crop_drag = Some((grip_at(p), f, to_frac(p)));
            }
        }
        if let (Some((grip, f0, a)), Some(p)) = (self.crop_drag, s.resp.interact_pointer_pos()) {
            let b = to_frac(p);
            let min = 0.02;
            match grip {
                CropGrip::New => f = [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)],
                CropGrip::Move => {
                    let dx = super::clamp_safe(b.0 - a.0, -f0[0], 1.0 - f0[2]);
                    let dy = super::clamp_safe(b.1 - a.1, -f0[1], 1.0 - f0[3]);
                    f = [f0[0] + dx, f0[1] + dy, f0[2] + dx, f0[3] + dy];
                }
                CropGrip::Edges(e) => {
                    f = f0;
                    if e[0] {
                        f[0] = b.0.min(f0[2] - min);
                    }
                    if e[1] {
                        f[1] = b.1.min(f0[3] - min);
                    }
                    if e[2] {
                        f[2] = b.0.max(f0[0] + min);
                    }
                    if e[3] {
                        f[3] = b.1.max(f0[1] + min);
                    }
                }
            }
            if f[2] - f[0] >= min && f[3] - f[1] >= min {
                self.p.crop = [f[0], f[1], 1.0 - f[2], 1.0 - f[3]].map(|v| (v.clamp(0.0, 1.0) * 1e4).round() / 1e4);
            }
        }
        if s.resp.drag_stopped() {
            self.crop_drag = None;
        }
        // The frame: everything outside it dimmed.
        let c = self.p.crop;
        let r = screen(&[c[0], c[1], 1.0 - c[2], 1.0 - c[3]]);
        let all = Rect::from_min_max(s.to_screen(0.5, 0.5), s.to_screen(w + 0.5, h + 0.5));
        let p = ui.painter().with_clip_rect(s.rect);
        let dim = Color32::from_black_alpha(140);
        for part in [
            Rect::from_min_max(all.min, Pos2::new(all.max.x, r.top())),
            Rect::from_min_max(Pos2::new(all.min.x, r.bottom()), all.max),
            Rect::from_min_max(Pos2::new(all.min.x, r.top()), Pos2::new(r.left(), r.bottom())),
            Rect::from_min_max(Pos2::new(r.right(), r.top()), Pos2::new(all.max.x, r.bottom())),
        ] {
            if part.is_positive() {
                p.rect_filled(part, 0.0, dim);
            }
        }
        p.rect_stroke(r, 0.0, Stroke::new(1.5, super::mark(super::Mark::Crop)), egui::StrokeKind::Middle);
        for k in 1..3 {
            let t = k as f32 / 3.0;
            let thin = Stroke::new(0.7, super::mark_a(super::Mark::Crop, 90));
            p.line_segment([Pos2::new(r.left() + r.width() * t, r.top()), Pos2::new(r.left() + r.width() * t, r.bottom())], thin);
            p.line_segment([Pos2::new(r.left(), r.top() + r.height() * t), Pos2::new(r.right(), r.top() + r.height() * t)], thin);
        }
    }
}

/// What changed between two states, for the undo labels.
fn change_label(a: &Snap, b: &Snap) -> String {
    let (p, q) = (&a.0, &b.0);
    let mut v: Vec<&str> = Vec::new();
    if (p.quarter, p.flip_h, p.angle, p.auto_crop) != (q.quarter, q.flip_h, q.angle, q.auto_crop) {
        v.push("turn");
    }
    if p.crop != q.crop {
        v.push("crop");
    }
    if (p.fisheye, p.fisheye_black) != (q.fisheye, q.fisheye_black) {
        v.push(tr("fisheye circle"));
    }
    if (p.stretch, p.inverse, p.keep_colour, p.target, p.unlinked, p.black, p.mid, p.white, p.asinh) != (q.stretch, q.inverse, q.keep_colour, q.target, q.unlinked, q.black, q.mid, q.white, q.asinh)
        || (p.bg_extraction, p.color_calibration, p.bg_strength, p.bg_rbf) != (q.bg_extraction, q.color_calibration, q.bg_strength, q.bg_rbf)
        || (p.ghs_d, p.ghs_b, p.ghs_sp, p.ghs_lp, p.ghs_hp) != (q.ghs_d, q.ghs_b, q.ghs_sp, q.ghs_lp, q.ghs_hp)
    {
        v.push("stretch");
    }
    if (p.wb, p.neutral_bg, p.temperature, p.tint) != (q.wb, q.neutral_bg, q.temperature, q.tint) {
        v.push(tr("white balance"));
    }
    if (p.exposure, p.contrast, p.highlights, p.midtones, p.shadows, p.whites, p.blacks, p.texture, p.clarity, p.dehaze) != (q.exposure, q.contrast, q.highlights, q.midtones, q.shadows, q.whites, q.blacks, q.texture, q.clarity, q.dehaze) {
        v.push("light");
    }
    if p.curves != q.curves {
        v.push("curves");
    }
    if (p.saturation, p.vibrance) != (q.saturation, q.vibrance) {
        v.push("colour");
    }
    if p.mixer != q.mixer {
        v.push(tr("colour mixer"));
    }
    if (p.noise, p.color_noise, p.star_reduce, p.sharpen, p.sharpen_radius) != (q.noise, q.color_noise, q.star_reduce, q.sharpen, q.sharpen_radius) {
        v.push("detail");
    }
    if (p.long_edge, p.jpeg_quality) != (q.long_edge, q.jpeg_quality) {
        v.push("size");
    }
    if a.1.mask != b.1.mask {
        v.push("mask");
    }
    if a.1.sky != b.1.sky {
        v.push(tr("sky look"));
    }
    if a.1.ground != b.1.ground {
        v.push(tr("foreground look"));
    }
    if a.1.extra != b.1.extra {
        v.push(tr("masks 3–5"));
    }
    if v.is_empty() { "a change".into() } else { v.join(", ") }
}

fn presets_dir() -> std::path::PathBuf {
    super::config_dir().join("presets")
}

/// Saved presets, by name.
fn list_presets() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(presets_dir())
        .map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().to_string())).collect())
        .unwrap_or_default();
    v.sort_by_key(|s| s.to_lowercase());
    v
}

/// A preset name made safe as a file name.
fn file_name(name: &str) -> String {
    name.chars().map(|c| if c.is_alphanumeric() || " -_.".contains(c) { c } else { '_' }).collect::<String>().trim_matches('.').to_string()
}

/// The light sliders (exposure, contrast, highlights, midtones, shadows, whites,
/// blacks) and their reset; shared by the Post-processing and Timelapse tabs.
pub(crate) fn light_controls(ui: &mut egui::Ui, p: &mut FinishParams, id: &str) {
    egui::Grid::new(id).num_columns(2).show(ui, |ui| {
        ui.label(tr("Exposure (EV)"));
        super::dflt(ui.add(egui::Slider::new(&mut p.exposure, -3.0..=3.0).step_by(0.05)), &mut p.exposure, FinishParams::default().exposure);
        ui.end_row();
        slider(ui, tr("Contrast"), &mut p.contrast, FinishParams::default().contrast, -1.0..=1.0, tr("S-curve around the middle grey"));
        slider(ui, tr("Highlights"), &mut p.highlights, FinishParams::default().highlights, -1.0..=1.0, tr("Bright areas (around 75 %): lower to bring back detail in bright sky or lights"));
        slider(ui, tr("Midtones"), &mut p.midtones, FinishParams::default().midtones, -1.0..=1.0, tr("Middle brightness (around 50 %)"));
        slider(ui, tr("Shadows"), &mut p.shadows, FinishParams::default().shadows, -1.0..=1.0, tr("Dark areas (around 25 %): raise to see into the foreground"));
        slider(ui, tr("Whites"), &mut p.whites, FinishParams::default().whites, -1.0..=1.0, tr("White point: raise to make the brightest parts white, lower to keep them from clipping"));
        slider(ui, tr("Blacks"), &mut p.blacks, FinishParams::default().blacks, -1.0..=1.0, tr("Black point: lower for deeper blacks, raise to lift them"));
    });
    // Texture, Clarity and Dehaze: folded away (they overlap for most pictures).
    let used = (p.texture, p.clarity, p.dehaze) != (0.0, 0.0, 0.0);
    let title = if used { format!("{} •", tr("Texture, clarity, dehaze")) } else { tr("Texture, clarity, dehaze").to_string() };
    egui::CollapsingHeader::new(title).id_salt(format!("{id}_tcd")).default_open(false).show(ui, |ui| {
        egui::Grid::new(format!("{id}_tcd_grid")).num_columns(2).show(ui, |ui| {
            slider(ui, tr("Texture"), &mut p.texture, FinishParams::default().texture, -1.0..=1.0, tr("Fine structure (rock, grass, the Milky Way's grain): raise to bring it out, lower to smooth it. Leaves larger shapes and smooth areas alone"));
            slider(ui, tr("Clarity"), &mut p.clarity, FinishParams::default().clarity, -1.0..=1.0, tr("Contrast of larger structure in the midtones (dust lanes, clouds, the foreground's shapes): raise for punch, lower for a softer look"));
            slider(ui, tr("Dehaze"), &mut p.dehaze, FinishParams::default().dehaze, -1.0..=1.0, tr("Takes out haze and the glow of light pollution (raise) or adds haze (lower). Strong values darken thin haze a lot: check the sky's colour after"));
        });
    });
    if ui.small_button(tr("Reset light")).clicked() {
        (p.exposure, p.contrast, p.highlights, p.midtones, p.shadows, p.whites, p.blacks) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        (p.texture, p.clarity, p.dehaze) = (0.0, 0.0, 0.0);
    }
}

/// The detail sliders (noise, colour noise, stars, sharpening).
pub(crate) fn detail_controls(ui: &mut egui::Ui, p: &mut FinishParams, id: &str, show: super::Show) {
    let simple = show.simple;
    egui::Grid::new(id).num_columns(2).show(ui, |ui| {
        slider(ui, tr("Noise reduction"), &mut p.noise, FinishParams::default().noise, 0.0..=1.0, tr("Smooths grain in flat areas (sky), keeps edges and stars"));
        slider(ui, tr("Colour noise"), &mut p.color_noise, FinishParams::default().color_noise, 0.0..=1.0, tr("Removes coloured speckles from high-ISO images, keeps the brightness detail"));
        if show.night {
            slider(ui, tr("Star reduction"), &mut p.star_reduce, FinishParams::default().star_reduce, 0.0..=1.0, tr("Makes stars smaller so the Milky Way or nebula stands out"));
        }
        slider(ui, tr("Sharpen"), &mut p.sharpen, FinishParams::default().sharpen, 0.0..=5.0, tr("Unsharp mask; check at 1:1 zoom"));
        if !simple {
            ui.label(tr("Sharpen radius (px)"));
            super::dflt(ui.add(egui::Slider::new(&mut p.sharpen_radius, 0.5..=10.0).logarithmic(true).step_by(0.1)), &mut p.sharpen_radius, FinishParams::default().sharpen_radius);
            ui.end_row();
        }
    });
}

/// Temperature and tint sliders: −100 … 100, or the temperature in kelvin
/// (a check box, one choice for every tab).
pub(crate) fn temperature_controls(ui: &mut egui::Ui, p: &mut FinishParams, id: &str) {
    egui::Grid::new(id).num_columns(2).show(ui, |ui| {
        let tip = tr("Cooler (blue) ← → warmer (yellow). In kelvin: the colour of the light the picture is corrected for, e.g. 3200 K makes tungsten light neutral, 6500 K changes nothing");
        ui.label(tr("Temperature")).on_hover_text(tip);
        ui.horizontal(|ui| {
            let mut k = super::kelvin();
            let r = if k {
                let mut v = finish::temperature_kelvin(p.temperature).round();
                let r = ui.add(egui::Slider::new(&mut v, finish::KELVIN_RANGE.0..=finish::KELVIN_RANGE.1).logarithmic(true).step_by(10.0).suffix(" K"));
                if r.changed() {
                    p.temperature = finish::temperature_from_kelvin(v);
                }
                r
            } else {
                let mut v = (finish::temperature_to_slider(p.temperature) * 10.0).round() / 10.0;
                let r = ui.add(egui::Slider::new(&mut v, -100.0..=100.0).step_by(1.0).max_decimals(1));
                if r.changed() {
                    p.temperature = finish::temperature_from_slider(v);
                }
                r
            };
            super::dflt(r, &mut p.temperature, FinishParams::default().temperature).on_hover_text(tip);
            if ui.checkbox(&mut k, "K").on_hover_text(tr("Temperature in kelvin")).changed() {
                super::set_kelvin(k);
            }
        });
        ui.end_row();
        let tip = tr("Greener ← → more magenta");
        ui.label(tr("Tint")).on_hover_text(tip);
        let mut v = (finish::tint_to_slider(p.tint) * 10.0).round() / 10.0;
        let r = ui.add(egui::Slider::new(&mut v, -100.0..=100.0).step_by(1.0).max_decimals(1));
        if r.changed() {
            p.tint = finish::tint_from_slider(v);
        }
        super::dflt(r, &mut p.tint, FinishParams::default().tint).on_hover_text(tip);
        ui.end_row();
    });
}

/// Saturation and vibrance sliders and the colour mixer (`pick`: see `mixer::controls`).
pub(crate) fn colour_controls(ui: &mut egui::Ui, p: &mut FinishParams, id: &str, pick: Option<&mut bool>) {
    egui::Grid::new(id).num_columns(2).show(ui, |ui| {
        slider(ui, tr("Saturation"), &mut p.saturation, FinishParams::default().saturation, 0.0..=2.0, tr("All colours: 0 = black and white, 1 = unchanged"));
        slider(ui, tr("Vibrance"), &mut p.vibrance, FinishParams::default().vibrance, -1.0..=1.0, tr("Dull colours more than strong ones (skin, already strong colours stay natural)"));
    });
    super::mixer::controls(ui, &mut p.mixer, id, pick);
}

/// A collapsible group of controls, which the user can hide.
pub(crate) fn section(ui: &mut egui::Ui, sec: Sec, title: &str, open: bool, add: impl FnOnce(&mut egui::Ui)) {
    sections::show(ui, sec, egui::CollapsingHeader::new(egui::RichText::new(title).strong()).default_open(open), add);
}

/// The same with an id of its own (for titles that change).
pub(crate) fn section_id(ui: &mut egui::Ui, sec: Sec, id: &str, title: &str, open: bool, add: impl FnOnce(&mut egui::Ui)) {
    sections::show(ui, sec, egui::CollapsingHeader::new(egui::RichText::new(title).strong()).id_salt(id).default_open(open), add);
}

/// A labelled slider (row of a grid), double-click the value to type it.
fn slider(ui: &mut egui::Ui, label: &str, v: &mut f64, default: f64, r: std::ops::RangeInclusive<f64>, tip: &str) -> bool {
    ui.label(label).on_hover_text(tip);
    let c = super::dflt(ui.add(egui::Slider::new(v, r).step_by(0.01).max_decimals(3)), v, default).on_hover_text(tip).changed();
    ui.end_row();
    c
}

/// As `slider`, fine near the low end (black points and similar small values).
fn log_slider(ui: &mut egui::Ui, label: &str, v: &mut f64, default: f64, r: std::ops::RangeInclusive<f64>, tip: &str) -> bool {
    ui.label(label).on_hover_text(tip);
    let c = super::dflt(ui.add(egui::Slider::new(v, r).logarithmic(true).smallest_positive(1e-4).max_decimals(4)), v, default).on_hover_text(tip).changed();
    ui.end_row();
    c
}

const CURVE_COLOURS: [Color32; 4] = [Color32::from_gray(225), Color32::from_rgb(235, 80, 80), Color32::from_rgb(90, 200, 90), Color32::from_rgb(90, 140, 245)];

/// The curve editor: click adds a point, drag moves it, right-click removes it.
fn curve_editor(ui: &mut egui::Ui, pts: &mut Vec<[f64; 2]>, hist: Option<&[f32]>, colour: Color32) -> bool {
    let side = ui.available_width().clamp(160.0, 300.0);
    let (resp, p) = ui.allocate_painter(egui::vec2(side, side), egui::Sense::click_and_drag());
    let r = resp.rect;
    let to_s = |x: f64, y: f64| Pos2::new(r.left() + x as f32 * r.width(), r.bottom() - y as f32 * r.height());
    let to_c = |q: Pos2| (((q.x - r.left()) / r.width()).clamp(0.0, 1.0) as f64, ((r.bottom() - q.y) / r.height()).clamp(0.0, 1.0) as f64);
    p.rect_filled(r, 2.0, Color32::from_gray(28));
    if let Some(h) = hist {
        let n = h.len() as f32;
        for (i, v) in h.iter().enumerate() {
            let x0 = r.left() + i as f32 / n * r.width();
            p.rect_filled(Rect::from_min_max(Pos2::new(x0, r.bottom() - v * r.height() * 0.9), Pos2::new(x0 + r.width() / n + 0.5, r.bottom())), 0.0, Color32::from_gray(55));
        }
    }
    for i in 1..4 {
        let t = i as f32 / 4.0;
        let g = Stroke::new(1.0, Color32::from_gray(50));
        p.line_segment([Pos2::new(r.left() + t * r.width(), r.top()), Pos2::new(r.left() + t * r.width(), r.bottom())], g);
        p.line_segment([Pos2::new(r.left(), r.top() + t * r.height()), Pos2::new(r.right(), r.top() + t * r.height())], g);
    }
    p.line_segment([to_s(0.0, 0.0), to_s(1.0, 1.0)], Stroke::new(1.0, Color32::from_gray(70)));

    let id = resp.id.with("drag_point");
    let near = |q: Pos2, pts: &[[f64; 2]]| pts.iter().enumerate().map(|(i, c)| (i, to_s(c[0], c[1]).distance(q))).filter(|(_, d)| *d < 10.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i);
    let mut changed = false;
    if resp.drag_started_by(egui::PointerButton::Primary) || resp.clicked() {
        if let Some(q) = resp.interact_pointer_pos() {
            let i = match near(q, pts) {
                Some(i) => i,
                None => {
                    let (x, y) = to_c(q);
                    // Not on top of another point (two points closer than 0.02
                    // could not be moved apart).
                    if x <= 0.005 || x >= 0.995 || pts.iter().any(|c| (c[0] - x).abs() < 0.02) {
                        usize::MAX
                    } else {
                        let i = pts.iter().position(|c| c[0] > x).unwrap_or(pts.len());
                        pts.insert(i, [x, y]);
                        changed = true;
                        i
                    }
                }
            };
            ui.data_mut(|d| d.insert_temp(id, i));
        }
    }
    if resp.dragged_by(egui::PointerButton::Primary) {
        let i: usize = ui.data(|d| d.get_temp(id)).unwrap_or(usize::MAX);
        if let (Some(q), true) = (resp.interact_pointer_pos(), i < pts.len()) {
            let (mut x, y) = to_c(q);
            let n = pts.len();
            if i == 0 {
                x = 0.0;
            } else if i == n - 1 {
                x = 1.0;
            } else {
                x = super::clamp_safe(x, pts[i - 1][0] + 0.01, pts[i + 1][0] - 0.01);
            }
            if pts[i] != [x, y] {
                pts[i] = [x, y];
                changed = true;
            }
        }
    }
    if resp.drag_stopped() {
        ui.data_mut(|d| d.remove::<usize>(id));
    }
    if resp.secondary_clicked() {
        if let Some(i) = resp.interact_pointer_pos().and_then(|q| near(q, pts)) {
            if i > 0 && i + 1 < pts.len() {
                pts.remove(i);
                changed = true;
            }
        }
    }
    let f = finish::curve_fn(pts);
    let line: Vec<Pos2> = (0..=128).map(|t| {
        let x = t as f64 / 128.0;
        to_s(x, f(x))
    }).collect();
    p.line(line, Stroke::new(2.0, colour));
    for c in pts.iter() {
        p.circle(to_s(c[0], c[1]), 4.0, Color32::from_gray(20), Stroke::new(1.5, colour));
    }
    changed
}

/// Hooks for the headless window tests (tests/gui.rs).
#[doc(hidden)]
impl FinishTab {
    /// Combine channels with these stacks (tests): aligned and combined in the background.
    pub fn t_combine(&mut self, files: Vec<(String, Filter)>) {
        self.chan_files = files;
        let fs: Vec<Filter> = self.chan_files.iter().map(|c| c.1).collect();
        if let Some(c) = CombineCfg::suggest(&fs) {
            self.combine = c;
        }
        self.align_channels();
    }
    /// The look (every slider of the left column; `panocli finish`).
    pub fn cli_params(&mut self) -> &mut FinishParams {
        &mut self.p
    }
    /// The saved presets' names.
    pub fn cli_presets(&mut self) -> Vec<String> {
        self.preset_list()
    }
    pub fn t_combine_cfg(&mut self) -> &mut CombineCfg {
        &mut self.combine
    }
    pub fn t_recombine(&mut self) {
        self.recombine();
    }
    pub fn t_image_size(&self) -> Option<(usize, usize)> {
        self.full.as_ref().map(|f| (f.w, f.h))
    }
    pub fn t_set_display(&mut self, v: crate::finish::ViewStretch) {
        self.display = v;
    }
    /// The picture open in the tab.
    pub fn t_path(&self) -> Option<&str> {
        self.full.is_some().then_some(self.path.as_str())
    }
    pub fn t_status(&self) -> &str {
        &self.status
    }
    pub fn t_loaded(&self) -> Option<(usize, usize)> {
        self.full.as_ref().map(|f| (f.w, f.h))
    }
    pub fn t_shown(&self) -> Option<(usize, usize)> {
        self.shown.as_ref().map(|s| (s.result.w, s.result.h))
    }
    pub fn t_shown_current(&self) -> bool {
        self.shown.as_ref().is_some_and(|s| s.params == self.shown_params() && s.local == self.local())
    }
    pub fn t_set_out(&mut self, p: &str) {
        self.out = p.to_string();
    }
    pub fn t_local(&mut self) -> &mut Local {
        &mut self.mask.local
    }
    /// Paint at (x, y) of the shown image (continuous pixel coordinates).
    pub fn t_paint(&mut self, x: f64, y: f64, sky: bool) {
        if let (Some(s), Some(px)) = (&self.shown, &self.proxy) {
            let (src, geo, out) = ((px.w, px.h), s.params.clone(), (s.result.w, s.result.h));
            self.mask.paint(x, y, src, &geo, out, sky);
        }
    }
    /// The command line's `--fisheye` without a circle: find it in the open image.
    pub fn cli_find_fisheye(&mut self) -> Result<(), String> {
        let img = self.proxy.clone().ok_or("no image open")?;
        let (cx, cy, r) = finish::fisheye_circle(&img).ok_or("--fisheye: no dark corners around a lit circle in this image; give the circle as CX,CY,R")?;
        self.p.fisheye = Some([cx, cy, r]);
        Ok(())
    }
    /// Brush size (% width), softness and strength (%).
    pub fn t_brush(&mut self, size: f64, softness: f64, strength: f64) {
        (self.mask.brush, self.mask.softness, self.mask.strength) = (size, softness, strength);
    }
    /// The image on the screen (points).
    pub fn t_view_rect(&self) -> Option<egui::Rect> {
        self.mask.view
    }
    pub fn t_step(&mut self, redo: bool) {
        self.step(redo);
    }
    pub fn t_undo_len(&self) -> (usize, usize) {
        (self.undo.len(), self.redo.len())
    }
    pub fn t_save_preset(&mut self, name: &str) {
        self.preset_name = name.into();
        self.save_preset();
    }
    pub fn t_presets(&mut self) -> Vec<String> {
        self.preset_list()
    }
    pub fn t_apply_preset(&mut self, name: &str) {
        self.apply_preset(name);
    }
    pub fn t_cropping(&mut self, on: bool) {
        self.cropping = on;
    }
    pub fn t_save(&mut self) {
        self.save();
    }
    /// The file the last save wrote, if it succeeded.
    pub fn t_last_saved(&self) -> Option<&str> {
        self.last_saved.as_deref()
    }
}
