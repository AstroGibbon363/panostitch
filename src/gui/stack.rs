//! The "Star stacking" tab: on the left the photos, below them what to make of
//! them; on the right the steps after stacking (applied live to the result) and,
//! always in view under them, the save box (name, kind of file, what it will
//! hold, Quick preview and Start); in the middle the base image (where the sky
//! region is drawn), the result as the file will hold it, and the frame report.
//!
//! Base image view: in "Boundary line" / "Gradient" mode drag a line along the
//! horizon; in "Irregular mask" mode paint the sky with the left button, erase
//! with the right one ("Detect sky" paints a first mask). Frame report: click
//! a frame (in the table or the chart) to exclude it (or include it again).

use crate::gui::i18n::tr;
use super::dialogs::{self, Picked};
use super::{combo, image_view, slider, texture, View};
use crate::image::{resize, Bits, Gray, Img};
use crate::io::{self, basename};
use crate::stacker::channels::{self as chn, Filter, Lum};
use crate::stacker::*;
use crate::stitcher::Model;
use crate::sys::gb;
use egui::{Color32, Pos2, Stroke};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

pub const PROJECT_EXT: &str = ".stackproj";
const GROUP_KEYS: [&str; 7] = ["stars", "base", "darks", "bias", "flats", "flatdarks", "foreground"];
const DEM: [(u32, &str); 7] = [(3, "AHD"), (11, "DHT"), (12, "AAHD"), (4, "DCB"), (2, "PPG"), (1, "VNG"), (0, "Bilinear")];
const WB: [(io::WhiteBalance, &str); 3] = [(io::WhiteBalance::Camera, "Camera"), (io::WhiteBalance::Auto, "Average of image"), (io::WhiteBalance::Daylight, "Daylight")]; // tr
use crate::stacker::STACK_PRESETS;

/// Sequator's names for the input groups (simple mode; also the keys of the explanations).
const GROUPS: [&str; 7] = ["Star images", "Base image", "Noise images", "Bias images", "Vignetting images", "Flat-dark images", "Foreground image"]; // tr
/// The usual names (normal mode).
const GROUPS_STD: [&str; 7] = ["Light frames", "Base frame", "Dark frames", "Bias frames", "Flat field frames", "Flat-dark frames", "Foreground image"]; // tr

fn group_name(g: usize, simple: bool) -> &'static str {
    tr(if simple { GROUPS[g] } else { GROUPS_STD[g] })
}
const MASK_COLS: usize = 400;
const PREVIEW_MAX: usize = 1600;
const RESULT_MAX: usize = 3000;

/// How far a run is (for the progress bar): work units done of total.
#[derive(Clone, Default)]
struct Progress {
    msg: String,
    done: f64,
    total: f64,
    start: Option<std::time::Instant>,
}

enum Msg {
    /// A file's preview, and its size (h, w) as loaded at half size.
    Preview(String, Arc<Img>, (usize, usize)),
    Sky(Bits, String),
    /// A run's result, its stack at screen size (and its filters' stacks at screen size).
    Result(Box<StackResult>, Img, Gray, Option<Arc<chn::Aligned>>, String),
    Post(u64, PostResult),
    /// The live post-processing could not be done (e.g. the palette needs a filter that is missing).
    PostErr(u64, String),
    /// The result was saved again (what it was saved with, the status).
    Saved(u64, String),
    Error(String),
}

#[derive(PartialEq, Clone, Copy)]
enum ViewKind {
    Base,
    Result,
    Report,
}

pub struct StackTab {
    pub to_stitcher: Vec<String>,
    /// Results handed to the Post-processing tab.
    pub to_finish: Vec<String>,
    files: [Vec<String>; 7],
    group: usize,
    cfg: StackConfig,
    shown: Option<String>,
    /// Shown instead of "Ready." once the preview being loaded arrives.
    preview_note: Option<String>,
    disp: Option<Arc<Img>>,
    /// A light frame and its size (h, w) at half size, for the space estimate.
    frame_dims: Option<(String, (usize, usize))>,
    disp_tex: Option<egui::TextureHandle>,
    overlay_tex: Option<(String, egui::TextureHandle)>,
    aux: bool,
    show_stars: bool,
    brush: f64,
    view: ViewKind,
    vstate: View,
    /// The last result, shared: the views and saving read it without copying its images.
    result: Option<Arc<StackResult>>,
    raw_small: Option<(Img, Gray, f64)>,
    /// The filters' stacks at screen size (a run that combined filters): re-combined live.
    chan_small: Option<Arc<chn::Aligned>>,
    /// The FILTER header of frames whose filter it does not name (a wheel position "1"):
    /// mapped to a filter once for all of them.
    raw_filter: std::collections::HashMap<String, String>,
    /// The frame shown is grey (a mono camera's).
    shown_grey: bool,
    /// The base frame / a chosen light is shown brightened (view only): linear
    /// files, unless the user chose; and what its texture was made with.
    base_bright: bool,
    base_bright_user: bool,
    base_tex_bright: Option<bool>,
    /// Show the options that do not apply to mono / filter data too.
    show_all: bool,
    post: Option<PostResult>,
    post_key: u64,
    /// A result that will be saved linear is shown brightened (else as dark as the file).
    res_bright: bool,
    /// What the result was last saved with (save_fingerprint), and what the run going saves with.
    file_fp: Option<u64>,
    run_fp: u64,
    post_busy: bool,
    show_bg: bool,
    /// Picking an area of the result for the manual colour calibration (true: the white reference), and the drag's start (fractions).
    cal_pick: Option<bool>,
    /// Show the RBF background samples on the result.
    show_samples: bool,
    cal_drag: Option<(f64, f64)>,
    res_tex: Option<(u64, egui::TextureHandle)>,
    running: bool,
    /// When the current run started, and what it was given (for the report).
    run_info: Option<(std::time::Instant, String)>,
    /// Summary of the last run.
    report: Option<super::JobReport>,
    /// A report has been scrolled to (the right column goes to its top when one arrives).
    report_seen: bool,
    loading: bool,
    cancel: Arc<AtomicBool>,
    progress: Arc<Mutex<Progress>>,
    status: String,
    pathbox: String,
    /// The output name while it is being typed (it may be empty meanwhile).
    name: super::savebox::FileName,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    dialog: Option<(Receiver<Picked>, &'static str)>,
    /// Which controls are shown (night / day, simple / full); set by the window.
    pub show: super::Show,
    autorun_done: bool,
    running_preview: bool,
    /// The highlighted settings entry (None: the options of the highlighted file group).
    setting: Option<usize>,
    project: Option<String>,
    /// Files in the folded groups (darks, flats …) when last drawn: they open when some arrive.
    more_n: usize,
    /// Fingerprint of the setup last saved to (or opened from) a project file.
    saved_fp: Option<u64>,
    /// Which note (notes.rs key) explains the last setting touched; translated when drawn.
    post_note: &'static str,
}

impl Default for StackTab {
    fn default() -> Self {
        let (tx, rx) = channel();
        let mut cfg = StackConfig::default();
        cfg.sky.gradient = 0.1;
        Self {
            run_info: None, report: None, report_seen: false, to_stitcher: vec![], to_finish: vec![], files: Default::default(), group: 0, cfg, shown: None, preview_note: None, disp: None, frame_dims: None, disp_tex: None, overlay_tex: None,
            aux: false, show_stars: false, brush: 5.0, view: ViewKind::Base, vstate: View::default(), result: None, raw_small: None, chan_small: None, raw_filter: Default::default(), shown_grey: false, show_all: false, base_bright: false, base_bright_user: false, base_tex_bright: None,
            post: None, post_key: 0, res_bright: true, file_fp: None, run_fp: 0, more_n: 0, post_busy: false, show_bg: false, show_samples: false, cal_pick: None, cal_drag: None, res_tex: None, running: false, loading: false,
            cancel: Arc::new(AtomicBool::new(false)), progress: Arc::new(Mutex::new(Progress::default())),
            status: tr("Add light frames to begin. Choose a group, then Add… (or type a path).").into(), pathbox: String::new(), name: Default::default(), tx, rx, dialog: None,
            show: Default::default(), autorun_done: false, running_preview: false, setting: None, project: None, saved_fp: None, post_note: "Tone",
        }
    }
}

fn hash_str(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

impl StackTab {
    pub fn busy(&self) -> bool {
        self.running || self.loading || self.post_busy || self.dialog.is_some()
    }

    fn base(&self) -> Option<String> {
        if let Some(b) = self.files[1].first() {
            return Some(b.clone());
        }
        let mut s = self.files[0].clone();
        s.sort();
        s.get(s.len().div_ceil(2).saturating_sub(1)).cloned()
    }

    fn settings(&self) -> StackConfig {
        let mut c = self.cfg.clone();
        // The window never writes over older aligned frames.
        c.new_folder = true;
        c.stars = self.files[0].clone();
        c.base = self.files[1].first().cloned();
        c.darks = self.files[2].clone();
        c.bias = self.files[3].clone();
        c.flats = self.files[4].clone();
        c.flatdarks = self.files[5].clone();
        c.foreground.path = self.files[6].first().cloned().unwrap_or_default();
        c
    }

    /// Files dropped on the window: to the chosen group (light frames when the output is chosen).
    pub fn add_dropped(&mut self, ps: Vec<String>) {
        if self.running {
            self.status = tr("Wait until the stacking has finished, then drop the files again.").into();
            return;
        }
        self.add(ps);
    }

    fn add(&mut self, ps: Vec<String>) {
        if ps.is_empty() {
            return;
        }
        let g = self.group;
        let ps: Vec<String> = ps.into_iter().filter(|p| !self.files[g].contains(p)).collect();
        // Files added as light frames go to their own group when their header or
        // name says they are darks, flats, bias or flat-darks (a whole night's folder).
        let mut ps = ps;
        let mut moved = String::new();
        if g == 0 {
            let mut other: [Vec<String>; 7] = Default::default();
            ps.retain(|p| {
                let to = match io::frame_kind(p) {
                    Some(io::FrameKind::Dark) => 2,
                    Some(io::FrameKind::Bias) => 3,
                    Some(io::FrameKind::Flat) => 4,
                    Some(io::FrameKind::FlatDark) => 5,
                    _ => return true,
                };
                other[to].push(p.clone());
                false
            });
            for (k, v) in other.into_iter().enumerate() {
                let v: Vec<String> = v.into_iter().filter(|p| !self.files[k].contains(p)).collect();
                if !v.is_empty() {
                    moved += &crate::trf!(" {} to {}.", v.len(), group_name(k, self.show.simple));
                    self.tag_filters(k, &v);
                    self.files[k].extend(v);
                    self.files[k].sort();
                }
            }
        }
        self.tag_filters(g, &ps);
        let n = ps.len();
        match g {
            1 => {
                self.files[1] = vec![ps[0].clone()];
                if !self.files[0].contains(&ps[0]) {
                    self.files[0].push(ps[0].clone());
                }
            }
            6 => self.files[6] = vec![ps[0].clone()],
            _ => {
                self.files[g].extend(ps);
                self.files[g].sort();
            }
        }
        if self.cfg.output.is_empty() {
            if let Some(f) = self.files[0].first() {
                self.name.suggested();
                self.cfg.output = super::savebox::free_name(std::path::Path::new(f).parent().unwrap_or(std::path::Path::new(".")), "stacked", "tif");
            }
        }
        self.status = crate::trf!("Added {} file(s) to {}.", n, group_name(g, self.show.simple)) + &moved;
        self.cfg.excluded.retain(|p| self.files[0].contains(p));
        self.show_preview(self.base());
    }

    /// The filter of each new light frame, flat or flat-dark, from its header
    /// (FILTER) or name; darks and bias serve every filter unless set by hand.
    fn tag_filters(&mut self, g: usize, ps: &[String]) {
        if ![0, 4, 5].contains(&g) {
            return;
        }
        for p in ps {
            match io::filter_of(p) {
                Some(f) => {
                    self.cfg.filters.insert(p.clone(), f);
                }
                None => {
                    if let Some(t) = io::filter_text(p) {
                        self.raw_filter.insert(p.clone(), t);
                    }
                }
            }
        }
    }

    /// The filters of the light frames in use (sorted), and how many have none.
    fn light_filters(&self) -> (Vec<Filter>, usize) {
        let used: Vec<&String> = self.files[0].iter().filter(|p| !self.cfg.excluded.contains(*p)).collect();
        let mut fs: Vec<Filter> = used.iter().filter_map(|p| self.cfg.filters.get(*p).copied()).collect();
        fs.sort();
        fs.dedup();
        let none = used.iter().filter(|p| !self.cfg.filters.contains_key(**p)).count();
        (fs, none)
    }

    /// Mono or filter data (a telescope's): the colour and landscape options do
    /// not apply and are hidden (unless in use, or "Show all").
    fn mono_data(&self) -> bool {
        !self.show_all && (self.shown_grey || !self.light_filters().0.is_empty())
    }

    /// The light frames are not camera RAW (FITS, XISF, TIFF …): white balance and demosaicing do not apply.
    fn no_raw(&self) -> bool {
        self.files[0].first().is_some_and(|p| !io::is_raw(p))
    }

    /// Lights of two or more filters: they are combined into one colour image.
    fn combines(&self) -> bool {
        self.light_filters().0.len() >= 2
    }

    fn show_preview(&mut self, path: Option<String>) {
        if path == self.shown && self.disp.is_some() {
            return;
        }
        let Some(p) = path else {
            self.shown = None;
            self.disp = None;
            self.disp_tex = None;
            return;
        };
        if self.loading {
            return;
        }
        self.loading = true;
        let tx = self.tx.clone();
        self.status = crate::trf!("Loading preview of {}…", basename(&p));
        let upright = self.cfg.upright;
        crate::sys::background(move || {
            // Turned as the stacking turns the frames (see StackConfig::upright).
            let rot = if upright { io::orientation_code(&p) } else { 1 };
            let r = io::load_any(&p, &io::LoadOptions { half: true, orient: false, ..Default::default() }).map(|a| io::orient(a, rot)).map(|a| {
                let f = PREVIEW_MAX as f64 / a.w.max(a.h) as f64;
                ((a.h, a.w), if f < 1.0 { resize(&a, f) } else { a })
            });
            let _ = tx.send(match r {
                Ok((hw, img)) => Msg::Preview(p, Arc::new(img), hw),
                Err(e) => Msg::Error(crate::trf!("Cannot preview {}: {}", basename(&p), super::engine_text::tr_msg(&e))),
            });
        });
    }

    fn mask_size(&self) -> (usize, usize) {
        let (h, w) = self.disp.as_ref().map(|d| (d.h, d.w)).unwrap_or((1, 1));
        (((MASK_COLS * h) as f64 / w as f64).round().max(1.0) as usize, MASK_COLS)
    }

    fn run(&mut self, preview: bool) {
        if self.running {
            self.cancel.store(true, Ordering::Relaxed);
            self.status = tr("Cancelling…").into();
            return;
        }
        if self.files[0].is_empty() {
            self.status = tr("Add light frames first.").into();
            return;
        }
        if !preview && self.cfg.output.is_empty() {
            self.status = tr("Enter a file name first (“Save as”).").into();
            return;
        }
        if !preview {
            // An older result keeps its file, unless the user chose the name. That alone
            // does not make a saved project a changed one.
            let out = self.next_out();
            if out != self.cfg.output {
                let same = !self.unsaved();
                self.cfg.output = out;
                if same {
                    self.saved_fp = Some(self.fingerprint());
                }
            }
            if let Err(e) = crate::sys::check_writable(&self.cfg.output) {
                self.status = super::engine_text::tr_msg(&e);
                return;
            }
        }
        // The palette must fit the filters at hand (SHO needs SII; with Hα and OIII: HOO).
        let (fs, _) = self.light_filters();
        if fs.len() >= 2 {
            if let Some(c) = self.cfg.combine.for_filters(&fs) {
                if c != self.cfg.combine {
                    self.cfg.color_calibration = super::combine::broadband(&c.code);
                    self.cfg.combine = c;
                }
            }
        }
        let cfg = self.settings();
        self.run_fp = self.save_fingerprint();
        self.running = true;
        self.running_preview = preview;
        let calib: Vec<String> = [(cfg.darks.len(), tr("darks")), (cfg.flats.len(), tr("flats")), (cfg.bias.len(), tr("biases")), (cfg.flatdarks.len(), tr("flat darks"))]
            .iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, k)| format!("{n} {k}"))
            .collect();
        self.run_info = Some((std::time::Instant::now(), if calib.is_empty() { tr("none").into() } else { calib.join(", ") }));
        self.cancel.store(false, Ordering::Relaxed);
        let (tx, cancel, prog) = (self.tx.clone(), self.cancel.clone(), self.progress.clone());
        // Work units for the progress bar: one per frame loaded (calibration
        // frames, light frames), and combining about a third of loading.
        let pick = |n: usize, cap: usize| if preview { n.min(cap) } else { n };
        let lights = pick(self.files[0].iter().filter(|p| !cfg.excluded.contains(p)).count(), PREVIEW_FRAMES);
        let kinds = [("bias", pick(cfg.bias.len(), PREVIEW_CALIB)), ("dark", pick(cfg.darks.len(), PREVIEW_CALIB)), ("flat", pick(cfg.flats.len(), PREVIEW_CALIB)), ("flat dark", pick(cfg.flatdarks.len(), PREVIEW_CALIB))];
        let ncal: usize = kinds.iter().map(|k| k.1).sum();
        let combine_units = 0.35 * lights as f64;
        let total = ncal as f64 + lights as f64 + combine_units;
        *prog.lock().unwrap_or_else(|e| e.into_inner()) = Progress { msg: tr("Starting…").into(), done: 0.0, total, start: Some(std::time::Instant::now()) };
        crate::sys::background(move || {
            let t0 = std::time::Instant::now();
            let progress = |m_full: &str| -> Result<(), String> {
                if cancel.load(Ordering::Relaxed) {
                    return Err("Cancelled.".into());
                }
                let mut p = prog.lock().unwrap_or_else(|e| e.into_inner());
                // A filter's part of a combined run: "Filter Ha (1/3): …" – its share of the bar.
                let part = m_full.strip_prefix("Filter ").and_then(|r| {
                    let (_, r) = r.split_once(" (")?;
                    let (k, r) = r.split_once('/')?;
                    let (n, msg) = r.split_once("): ")?;
                    Some((k.parse::<f64>().ok()?, n.parse::<f64>().ok()?, msg))
                });
                if let Some((k, n, msg)) = part {
                    let inner = if msg.starts_with("Master ") {
                        0.03
                    } else if msg.starts_with("Loading, calibrating, aligning") {
                        msg.split(':').nth(1).and_then(|t| t.trim().split_once('/')).and_then(|(a, b)| Some(0.05 + 0.6 * a.parse::<f64>().ok()? / b.parse::<f64>().ok()?)).unwrap_or(0.05)
                    } else if let Some(r) = msg.strip_prefix("Combining: ") {
                        0.65 + 0.35 * r.trim_end_matches(" %").parse::<f64>().unwrap_or(0.0) / 100.0
                    } else {
                        0.0
                    };
                    let d = ((k - 1.0 + inner) / n.max(1.0)) * 0.95 * p.total;
                    p.done = d.max(p.done).min(p.total);
                    p.msg = super::engine_text::tr_msg(m_full);
                    return Ok(());
                }
                let m = m_full;
                // Where in the run this message is.
                let frac = |s: &str| -> Option<(f64, f64)> {
                    let t = s.split(':').nth(1)?.split_whitespace().next()?;
                    let (a, b) = t.split_once('/')?;
                    Some((a.parse().ok()?, b.parse().ok()?))
                };
                let done = if let Some(kind) = m.strip_prefix("Master ").and_then(|r| r.split(':').next()) {
                    let before: usize = kinds.iter().take_while(|k| k.0 != kind).map(|k| k.1).sum();
                    frac(m).map(|(a, _)| before as f64 + a)
                } else if m.starts_with("Loading, calibrating, aligning") {
                    frac(m).map(|(a, _)| ncal as f64 + a)
                } else if m.starts_with("Loading the base") {
                    Some(ncal as f64)
                } else if let Some(r) = m.strip_prefix("Combining: ") {
                    r.trim_end_matches(" %").parse::<f64>().ok().map(|pc| ncal as f64 + lights as f64 + combine_units * pc / 100.0)
                } else if m.starts_with("Time-lapse frame") {
                    frac(m).map(|(a, b)| ncal as f64 + lights as f64 + combine_units * (a - 1.0) / b.max(1.0))
                } else if m.starts_with("Post-processing") || m.starts_with("Saving") {
                    Some(p.total)
                } else {
                    None
                };
                if let Some(d) = done {
                    p.done = d.max(p.done).min(p.total);
                }
                p.msg = super::engine_text::tr_msg(m);
                Ok(())
            };
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| stack(&cfg, preview, &progress, None))).unwrap_or_else(|_| Err(tr("internal error (panic)").into()));
            let msg = match r {
                Ok(r) => {
                    let f = (RESULT_MAX as f64 / r.image.w.max(r.image.h) as f64).min(1.0);
                    let (raw, w) = if f < 1.0 { (resize(&r.raw, f), resize(&r.weight, f)) } else { (r.raw.clone(), r.weight.clone()) };
                    let nused = r.report.iter().filter(|fi| fi.used()).count();
                    let rej: Vec<&FrameInfo> = r.report.iter().filter(|fi| matches!(fi.status, Status::Rejected | Status::Failed)).collect();
                    let nexcl = r.report.iter().filter(|fi| fi.status == Status::Excluded).count();
                    let s = crate::trf!("{}{} frame(s) stacked{}{}. Brightness ×{}.{} ({} s)", if preview { tr("Quick preview: ") } else { tr("Done: ") }, nused, if rej.is_empty() { String::new() } else { crate::trf!(", {} left out ({}{}) – see Frame report", rej.len(), rej.iter().take(2).map(|fi| format!("{}: {}", basename(&fi.path), super::engine_text::tr_msg(&fi.reason))).collect::<Vec<_>>().join("; "), if rej.len() > 2 { "; …" } else { "" }) }, if nexcl > 0 { crate::trf!(", {} excluded by you", nexcl) } else { String::new() }, format!("{:.2}", r.gain), if r.saved.is_empty() { String::new() } else if r.saved.len() == 1 { crate::trf!(" Saved {}.", r.saved[0]) } else { crate::trf!(" Saved {} files.", r.saved.len()) }, t0.elapsed().as_secs());
                    let fw = r.fwhm * f;
                    let small = r.channels.as_ref().map(|a| Arc::new(a.resized(f)));
                    let mut r = r;
                    r.fwhm = fw.max(r.fwhm * 0.0 + fw);
                    Msg::Result(Box::new(r), raw, w, small, s)
                }
                Err(e) => Msg::Error(if cancel.load(Ordering::Relaxed) { "Cancelled.".into() } else { e }),
            };
            let _ = tx.send(msg);
        });
    }

/// The summary shown when a run has finished.
fn stack_report(r: &StackResult, secs: f64, calib: &str, nlights: usize) -> super::JobReport {
    let used = r.report.iter().filter(|fi| fi.used()).count();
    let left = r.report.iter().filter(|fi| matches!(fi.status, Status::Rejected | Status::Failed)).count();
    let excl = r.report.iter().filter(|fi| fi.status == Status::Excluded).count();
    // A quick preview measures only a few frames: count against those.
    let total = if r.preview { r.report.iter().filter(|fi| fi.status != Status::Skipped).count() } else { nlights };
    let mut frames = crate::trf!("{} of {} stacked", used, total);
    if left > 0 {
        frames += &crate::trf!(", {} left out (see Frame report)", left);
    }
    if excl > 0 {
        frames += &crate::trf!(", {} excluded by you", excl);
    }
    if r.preview {
        frames += &crate::trf!(" (quick preview of {} light frames)", nlights);
    }
    let (w, h) = (r.image.w, r.image.h);
    let mut rep = super::JobReport::new(if r.preview { tr("Quick preview done") } else { tr("Stack finished") }, used > 0)
        .row(tr("Frames"), frames)
        .row(tr("Calibration"), calib.to_string())
        .row(tr("Time"), super::duration(secs))
        .row(tr("Result"), format!("{w} × {h} px ({:.1} MP)", (w * h) as f64 / 1e6));
    rep = match r.saved.len() {
        0 => rep.row(tr("Saved"), if r.preview { tr("not saved (quick preview)") } else { tr("not saved") }),
        1 => rep.row(tr("Saved"), format!("{} ({})", basename(&r.saved[0]), super::file_size(&r.saved[0]))),
        n => rep.row(tr("Saved"), crate::trf!("{} files, e.g. {}", n, basename(&r.saved[0]))),
    };
    if let Some(f) = r.saved.first() {
        rep = rep.file(f);
    }
    rep
}

/// Starting points for typical subjects; every setting can still be changed.
    fn apply_preset(&mut self, name: &str) -> &'static str {
        let fs = self.light_filters().0;
        tr(crate::stacker::apply_preset(&mut self.cfg, name, &fs))
    }

    fn post_fingerprint(&self) -> u64 {
        fingerprint_of(&self.cfg, self.chan_small.is_some(), self.raw_small.as_ref().map(|r| r.0.w))
    }

    /// What the saved file depends on (after the stack itself): to tell whether
    /// the result changed since it was saved. Values measured by the program and
    /// settings that are not in the file do not count.
    fn save_fingerprint(&self) -> u64 {
        let (mut c, d) = (self.cfg.clone(), StackConfig::default());
        let linear = c.plain || c.saves_linear(&self.out_path());
        if c.stretch.auto {
            (c.stretch.black, c.stretch.mid, c.stretch.white, c.stretch.ghs_sp) = (d.stretch.black, d.stretch.mid, d.stretch.white, d.stretch.ghs_sp);
        }
        if linear {
            (c.tone, c.hdr, c.color_space, c.stretch) = (d.tone, d.hdr, d.color_space, d.stretch);
        }
        fingerprint_of(&c, false, None) ^ linear as u64
    }

    /// Take in what the background jobs sent (also while the tab is not on show).
    pub(crate) fn poll(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Preview(p, img, hw) => {
                    self.loading = false;
                    self.shown_grey = io::is_grey(&img);
                    // Linear data (FITS / XISF) looks black as it is: shown auto-stretched,
                    // unless the user chose.
                    if !self.base_bright_user {
                        self.base_bright = io::is_astro(&p);
                    }
                    self.frame_dims = Some((p.clone(), hw));
                    self.shown = Some(p);
                    self.disp = Some(img);
                    self.disp_tex = None;
                    self.overlay_tex = None;
                    self.vstate.fit = true;
                    let note = self.preview_note.take();
                    if !self.running {
                        self.status = note.unwrap_or_else(|| tr("Ready.").into());
                    }
                }
                Msg::Sky(mask, s) => {
                    self.loading = false;
                    self.cfg.sky.mask = mask;
                    self.cfg.sky.mode = SkyMode::IrregularMask;
                    self.status = s;
                }
                Msg::Result(r, raw, w, small, s) => {
                    self.chan_small = small;
                    self.running = false;
                    if let Some((t0, calib)) = self.run_info.take() {
                        self.report = Some(Self::stack_report(&r, t0.elapsed().as_secs_f64(), &calib, self.files[0].len()));
                    }
                    let fw = r.fwhm;
                    self.raw_small = Some((raw, w, fw));
                    if let Some(m) = &r.mask {
                        if self.cfg.sky.mode == SkyMode::Automatic {
                            let _ = m;
                        }
                    }
                    self.file_fp = (!r.saved.is_empty()).then_some(self.run_fp);
                    self.result = Some(Arc::new(*r));
                    self.post = None;
                    self.post_key = 0;
                    self.res_tex = None;
                    self.view = ViewKind::Result;
                    self.vstate.fit = true;
                    self.status = s;
                }
                Msg::Post(key, p) => {
                    self.post_busy = false;
                    if self.cfg.tone == Tone::Stretch && self.cfg.stretch.auto {
                        if let Some((b, m, w)) = p.stretch {
                            (self.cfg.stretch.black, self.cfg.stretch.mid, self.cfg.stretch.white) = (b, m, w);
                        }
                    }
                    // Arcsinh / GHS: the points measured on the background show on their sliders.
                    if matches!(self.cfg.tone, Tone::Asinh | Tone::Ghs) && self.cfg.stretch.auto {
                        if let Some((b, sp)) = p.points {
                            (self.cfg.stretch.black, self.cfg.stretch.ghs_sp) = (b, sp);
                        }
                    }
                    self.post = Some(p);
                    self.post_key = key;
                    self.res_tex = None;
                }
                Msg::PostErr(key, e) => {
                    self.post_busy = false;
                    self.post_key = key;
                    self.status = crate::trf!("Error: {}", super::engine_text::tr_msg(&e));
                }
                Msg::Saved(fp, s) => {
                    self.file_fp = Some(fp);
                    self.status = s;
                }
                Msg::Error(e) => {
                    self.preview_note = None; // the error says more
                    let cancelled = e == "Cancelled.";
                    // The engine's message in the window's language.
                    let e = if cancelled { tr("Cancelled.").to_string() } else { super::engine_text::tr_msg(&e) };
                    if let Some((t0, _)) = self.run_info.take() {
                        let mut rep = super::JobReport::new(if cancelled { tr("Stacking cancelled") } else { tr("Stacking failed") }, false);
                        if !cancelled {
                            rep = rep.row(tr("Error"), e.clone());
                        }
                        self.report = Some(rep.row(tr("Light frames"), self.files[0].len().to_string()).row(tr("Time"), super::duration(t0.elapsed().as_secs_f64())));
                    }
                    self.running = false;
                    self.loading = false;
                    self.post_busy = false;
                    self.status = if cancelled { e } else { crate::trf!("Error: {}", e) };
                }
            }
        }
        if self.running {
            self.status = self.progress.lock().unwrap_or_else(|e| e.into_inner()).msg.clone();
        }
        // Live post-processing of the screen-size stack.
        if let Some((raw, w, fw)) = &self.raw_small {
            let key = self.post_fingerprint();
            if key != self.post_key && !self.post_busy {
                self.post_busy = true;
                let (raw, w, fw, cfg, tx, chans) = (raw.clone(), w.clone(), *fw, self.cfg.clone(), self.tx.clone(), self.chan_small.clone());
                crate::sys::background(move || {
                    let p = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| finish_result(&raw, &w, chans.as_deref(), &cfg, fw)));
                    let _ = tx.send(match p {
                        Ok(Ok(p)) => Msg::Post(key, p),
                        Ok(Err(e)) => Msg::PostErr(key, e),
                        Err(_) => Msg::Error(tr("post-processing failed").into()),
                    });
                });
            }
        }
        if let Some((rx, what)) = &self.dialog {
            if let Ok(r) = rx.try_recv() {
                let what = *what;
                self.dialog = None;
                match r {
                    Picked::NoTool => self.status = super::engine_text::tr_msg(dialogs::NO_DIALOG),
                    Picked::Save(Some(p)) if what == "output" => {
                        self.name.picked(&self.out_path(), &p);
                        self.cfg.output = p;
                    }
                    Picked::Save(Some(p)) if what == "result" => self.save_result(p),
                    Picked::Save(Some(p)) if what == "saveproj" => match self.save_project(&p) {
                        Ok(p) => self.status = crate::trf!("Saved project {}.", p),
                        Err(e) => self.status = crate::trf!("Error: {}", super::engine_text::tr_msg(&e)),
                    },
                    Picked::Files(ps) if what == "openproj" => {
                        if let Some(p) = ps.first() {
                            self.open_project(&p.clone());
                        }
                    }
                    Picked::Files(ps) => self.add(ps),
                    Picked::Save(_) => {}
                }
            }
        }
    }

    /// Toggles, sliders and menus by the names used in project files.
    #[allow(clippy::type_complexity)]
    fn named(&mut self) -> (Vec<(&'static str, &mut bool)>, Vec<(&'static str, f64, Box<dyn FnMut(&mut StackConfig, f64)>)>) {
        let c = &mut self.cfg;
        let sl: Vec<(&'static str, f64, Box<dyn FnMut(&mut StackConfig, f64)>)> = vec![
            ("gradient", c.sky.gradient * 100.0, Box::new(|c, v| c.sky.gradient = v / 100.0)),
            ("sigma low", c.sigma.low, Box::new(|c, v| c.sigma.low = v)),
            ("sigma high", c.sigma.high, Box::new(|c, v| c.sigma.high = v)),
            ("sigma iterations", c.sigma.iters as f64, Box::new(|c, v| c.sigma.iters = v as usize)),
            ("min light", c.reject.min_light * 100.0, Box::new(|c, v| c.reject.min_light = v / 100.0)),
            ("min stars", c.reject.min_stars * 100.0, Box::new(|c, v| c.reject.min_stars = v / 100.0)),
            ("max fwhm", c.reject.max_fwhm, Box::new(|c, v| c.reject.max_fwhm = v)),
            ("max elongation", c.reject.max_elong, Box::new(|c, v| c.reject.max_elong = v)),
            ("light pollution strength", c.light_pollution.strength, Box::new(|c, v| c.light_pollution.strength = v)),
            ("light pollution degree", c.light_pollution.degree as f64, Box::new(|c, v| c.light_pollution.degree = v as usize)),
            ("light pollution tiles", c.light_pollution.tiles as f64, Box::new(|c, v| c.light_pollution.tiles = v as usize)),
            ("background degree", c.bg_extraction.1 as f64, Box::new(|c, v| c.bg_extraction.1 = v as usize)),
            ("background samples", c.bg_samples as f64, Box::new(|c, v| c.bg_samples = (v as usize).clamp(6, 60))),
            ("background smoothing", c.bg_smooth, Box::new(|c, v| c.bg_smooth = v.clamp(0.0, 1.0))),
            ("background tolerance", c.bg_tolerance, Box::new(|c, v| c.bg_tolerance = v.clamp(0.25, 4.0))),
            ("background strength", c.bg_strength, Box::new(|c, v| c.bg_strength = v.clamp(0.0, 1.0))),
            ("asinh factor", c.stretch.asinh, Box::new(|c, v| c.stretch.asinh = v)),
            ("ghs stretch", c.stretch.ghs_d, Box::new(|c, v| c.stretch.ghs_d = v)),
            ("ghs local intensity", c.stretch.ghs_b, Box::new(|c, v| c.stretch.ghs_b = v)),
            ("ghs symmetry point", c.stretch.ghs_sp, Box::new(|c, v| c.stretch.ghs_sp = v)),
            ("calibration temperature", c.manual_cal.temperature, Box::new(|c, v| c.manual_cal.temperature = v)),
            ("calibration tint", c.manual_cal.tint, Box::new(|c, v| c.manual_cal.tint = v)),
            ("colour noise strength", c.color_noise.1, Box::new(|c, v| c.color_noise.1 = v)),
            ("black point", c.stretch.black, Box::new(|c, v| c.stretch.black = v)),
            ("midtones", c.stretch.mid, Box::new(|c, v| c.stretch.mid = v)),
            ("white point", c.stretch.white, Box::new(|c, v| c.stretch.white = v)),
            ("enhance strength", c.enhance_stars.1, Box::new(|c, v| c.enhance_stars.1 = v)),
            ("time-lapse frames", c.timelapse.1 as f64, Box::new(|c, v| c.timelapse.1 = v as usize)),
            ("ha into red", c.combine.ha_red as f64, Box::new(|c, v| c.combine.ha_red = v.clamp(0.0, 1.0) as f32)),
            ("ha into luminance", c.combine.ha_lum as f64, Box::new(|c, v| c.combine.ha_lum = v.clamp(0.0, 1.0) as f32)),
            ("reduce magenta", c.combine.magenta as f64, Box::new(|c, v| c.combine.magenta = v.clamp(0.0, 1.0) as f32)),
            ("reduce green", c.combine.green as f64, Box::new(|c, v| c.combine.green = v.clamp(0.0, 1.0) as f32)),
            ("strength L", c.combine.strength[0] as f64, Box::new(|c, v| c.combine.strength[0] = v.clamp(0.1, 10.0) as f32)),
            ("strength R", c.combine.strength[1] as f64, Box::new(|c, v| c.combine.strength[1] = v.clamp(0.1, 10.0) as f32)),
            ("strength G", c.combine.strength[2] as f64, Box::new(|c, v| c.combine.strength[2] = v.clamp(0.1, 10.0) as f32)),
            ("strength B", c.combine.strength[3] as f64, Box::new(|c, v| c.combine.strength[3] = v.clamp(0.1, 10.0) as f32)),
            ("strength Ha", c.combine.strength[4] as f64, Box::new(|c, v| c.combine.strength[4] = v.clamp(0.1, 10.0) as f32)),
            ("strength OIII", c.combine.strength[5] as f64, Box::new(|c, v| c.combine.strength[5] = v.clamp(0.1, 10.0) as f32)),
            ("strength SII", c.combine.strength[6] as f64, Box::new(|c, v| c.combine.strength[6] = v.clamp(0.1, 10.0) as f32)),
            ("foreground ev", c.foreground.ev, Box::new(|c, v| c.foreground.ev = v)),
        ];
        let tg: Vec<(&'static str, &mut bool)> = vec![
            ("frame gradient", &mut c.frame_gradient), ("homogenize vignetting", &mut c.homogenize_vignetting),
            ("selective", &mut c.selective), ("fill gaps", &mut c.trails.1), ("reject", &mut c.reject.auto),
            ("foreground match", &mut c.foreground.match_brightness), ("half size", &mut c.raw.half),
            ("auto brightness", &mut c.auto_brightness), ("hdr", &mut c.hdr), ("dynamic noises", &mut c.dynamic_noise), ("hot pixels", &mut c.hot_pixels),
            ("iaa", &mut c.light_pollution.iaa), ("background extraction", &mut c.bg_extraction.0),
            ("color calibration", &mut c.color_calibration), ("background fisheye", &mut c.bg_fisheye), ("colour noise", &mut c.color_noise.0),
            ("automatic stretch", &mut c.stretch.auto), ("enhance star light", &mut c.enhance_stars.0),
            ("merge 4 pixels", &mut c.merge4), ("time-lapse", &mut c.timelapse.0), ("upright", &mut c.upright),
            ("plain stacks", &mut c.plain), ("even out levels", &mut c.combine.even), ("cut to common area", &mut c.combine.crop),
            ("auxiliary highlight", &mut self.aux), ("show stars", &mut self.show_stars), ("show background", &mut self.show_bg),
        ];
        (tg, sl)
    }

    fn menus(&self) -> Vec<(&'static str, String)> {
        let c = &self.cfg;
        vec![
            ("composition", c.composition.name().into()),
            ("stacking", c.align_mode.name().into()),
            ("model", c.model.name().into()),
            ("sky region", c.sky.mode.name().into()),
            ("white balance", WB.iter().find(|w| w.0 == c.raw.wb).map(|w| w.1).unwrap_or("Camera").into()),
            ("demosaicing", DEM.iter().find(|d| d.0 == c.raw.quality).map(|d| d.1).unwrap_or("AHD").into()),
            ("distortion", c.distortion.name().into()),
            ("light pollution", c.light_pollution.filter.name().into()),
            ("color space", c.color_space.name().into()),
            ("tone", c.tone.name().into()),
            ("background model", c.bg_model.name().into()),
            ("normalisation", c.normalize.name().into()),
            ("colour calibration mode", c.color_cal.name().into()),
            ("calibration background", c.manual_cal.background.map(|r| r.map(|v| format!("{v:.5}")).join(",")).unwrap_or_default()),
            ("calibration white", c.manual_cal.white.map(|r| r.map(|v| format!("{v:.5}")).join(",")).unwrap_or_default()),
            ("save as", match c.save_linear { None => "by format", Some(true) => "linear", Some(false) => "stretched" }.into()),
            ("interpolation", c.interpolation.name().into()),
            ("trail fade", c.trails.0.name().into()),
            ("raw decoder", c.raw.decoder.name().into()),
            ("colour filter array", c.raw.cfa.name().into()),
            ("palette code", c.combine.code.clone()),
            ("luminance", c.combine.lum.name().into()),
            ("own mix", c.combine.mix.map(|m| m.iter().flatten().map(|v| format!("{v}")).collect::<Vec<_>>().join(",")).unwrap_or_default()),
        ]
    }

    fn set_menu(&mut self, k: &str, v: &str) {
        let c = &mut self.cfg;
        match k {
            "composition" => c.composition = Composition::from_name(v).unwrap_or(c.composition),
            "stacking" => c.align_mode = AlignMode::from_name(v).unwrap_or(c.align_mode),
            "model" => c.model = Model::from_name(v).filter(|m| matches!(m, Model::Homography | Model::Similarity)).unwrap_or(c.model),
            "sky region" => c.sky.mode = SkyMode::from_name(v).unwrap_or(c.sky.mode),
            "white balance" => c.raw.wb = WB.iter().find(|w| w.1 == v).map(|w| w.0).unwrap_or(c.raw.wb),
            "demosaicing" => c.raw.quality = DEM.iter().find(|d| d.1 == v).map(|d| d.0).unwrap_or(c.raw.quality),
            "distortion" => c.distortion = Distortion::from_name(v).unwrap_or(c.distortion),
            "light pollution" => c.light_pollution.filter = Pollution::from_name(v).unwrap_or(c.light_pollution.filter),
            "color space" => c.color_space = ColorSpace::from_name(v).unwrap_or(c.color_space),
            // "Stretch": the MTF stretch's name before v0.4.0.
            "tone" => c.tone = if v == "Stretch" { Tone::Stretch } else { Tone::from_name(v).unwrap_or(c.tone) },
            "background model" => c.bg_model = BgModel::from_name(v).unwrap_or(c.bg_model),
            "colour calibration mode" => c.color_cal = ColorCal::from_name(v).unwrap_or(c.color_cal),
            "calibration background" | "calibration white" => {
                let r: Vec<f64> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                let r = (r.len() == 4).then(|| [r[0], r[1], r[2], r[3]]);
                if k == "calibration background" { c.manual_cal.background = r } else { c.manual_cal.white = r }
            }
            "normalisation" => c.normalize = Normalize::from_name(v).unwrap_or(c.normalize),
            "save as" => c.save_linear = match v { "linear" => Some(true), "stretched" => Some(false), _ => None },
            "interpolation" => c.interpolation = Interpolation::from_name(v).unwrap_or(c.interpolation),
            "trail fade" => c.trails.0 = Fade::from_name(v).unwrap_or(c.trails.0),
            "colour filter array" => c.raw.cfa = io::Cfa::from_name(v).unwrap_or(c.raw.cfa),
            "palette code" => c.combine.code = v.to_uppercase(),
            "luminance" => c.combine.lum = Lum::ALL.into_iter().find(|l| l.name() == v).unwrap_or(c.combine.lum),
            "own mix" => {
                let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                c.combine.mix = (n.len() == 21).then(|| {
                    let mut m = [[0f32; 7]; 3];
                    for (i, x) in n.into_iter().enumerate() {
                        m[i / 7][i % 7] = x;
                    }
                    m
                });
            }
            "raw decoder" => {
                if let Some(d) = io::RawDecoder::from_name(v).filter(|d| *d == io::RawDecoder::Auto || io::available_raw_decoders().contains(d)) {
                    c.raw.decoder = d;
                }
            }
            _ => {}
        }
    }

    /// The menus, toggles and sliders (projects; remembered between sessions).
    pub fn settings_table(&mut self) -> toml::Table {
        use toml::{Table, Value};
        let mut d = Table::new();
        d.insert("menus".into(), Value::Table(self.menus().into_iter().map(|(k, v)| (k.to_string(), Value::from(v))).collect()));
        let brush = self.brush;
        let (tg, sl) = self.named();
        d.insert("toggles".into(), Value::Table(tg.into_iter().map(|(k, v)| (k.to_string(), Value::from(*v))).collect()));
        let mut slt: Table = sl.into_iter().map(|(k, v, _)| (k.to_string(), Value::from(v))).collect();
        slt.insert("brush".into(), brush.into());
        d.insert("sliders".into(), Value::Table(slt));
        // Where each filter's calibration frames come from (only the ones not on Auto).
        let cal: Table = self.cfg.cal_source.iter().map(|((f, k), v)| (format!("{} {}", f.name(), k.key()), Value::from(v.key()))).collect();
        d.insert("calibration sources".into(), Value::Table(cal));
        d
    }

    /// Set the menus, toggles and sliders from [`StackTab::settings_table`]; what is missing stays.
    pub fn apply_settings(&mut self, d: &toml::Table) {
        let tbl = |k: &str| d.get(k).and_then(|v| v.as_table()).cloned().unwrap_or_default();
        if let Some(cal) = d.get("calibration sources").and_then(|v| v.as_table()) {
            self.cfg.cal_source.clear();
            for (k, v) in cal {
                let (Some((f, kind)), Some(v)) = (k.split_once(' '), v.as_str()) else { continue };
                if let (Some(f), Some(kind), Some(v)) = (Filter::parse(f), CalKind::ALL.into_iter().find(|c| c.key() == kind), CalSource::from_key(v)) {
                    self.cfg.cal_source.insert((f, kind), v);
                }
            }
        }
        for (k, v) in tbl("menus") {
            if let Some(v) = v.as_str() {
                self.set_menu(&k, v);
            }
        }
        let toggles = tbl("toggles");
        // Before v0.5: "unify exposure" was multiplicative normalisation.
        if toggles.get("unify exposure").and_then(|v| v.as_bool()) == Some(true) && !tbl("menus").contains_key("normalisation") {
            self.cfg.normalize = Normalize::Multiplicative;
        }
        // Version 1 projects: "motion effect" became the trail fade "Fade in".
        if toggles.get("motion effect").and_then(|v| v.as_bool()) == Some(true) && !tbl("menus").contains_key("trail fade") {
            self.cfg.trails.0 = Fade::In;
        }
        let sliders = tbl("sliders");
        if let Some(b) = sliders.get("brush").and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))) {
            self.brush = b;
        }
        // Saved before frames were turned upright (v0.4.0): a sky region drawn by
        // hand belongs to the sensor's orientation, so it stays that way.
        if !toggles.contains_key("upright") {
            self.cfg.upright = !matches!(self.cfg.sky.mode, SkyMode::BoundaryLine | SkyMode::Gradient | SkyMode::IrregularMask);
        }
        let (tg, sl) = self.named();
        for (k, v) in tg {
            if let Some(b) = toggles.get(k).and_then(|x| x.as_bool()) {
                *v = b;
            }
        }
        let mut setters = Vec::new();
        for (k, _, f) in sl {
            if let Some(v) = sliders.get(k).and_then(|x| x.as_float().or(x.as_integer().map(|i| i as f64))) {
                setters.push((v, f));
            }
        }
        for (v, mut f) in setters {
            f(&mut self.cfg, v);
        }
    }

    /// Projects (.stackproj, TOML text) keep the file lists, the sky region and every setting.
    pub fn save_project(&mut self, path: &str) -> Result<String, String> {
        use toml::{Table, Value};
        let mut path = path.to_string();
        if !path.to_lowercase().ends_with(PROJECT_EXT) {
            path += PROJECT_EXT;
        }
        let dir = std::path::absolute(&path).map_err(|e| e.to_string())?.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let fref = |p: &str| {
            let ap = std::path::absolute(p).unwrap_or_else(|_| p.into());
            let mut t = Table::new();
            t.insert("path".into(), ap.to_string_lossy().to_string().into());
            t.insert("relative".into(), super::relpath(&ap, &dir).into());
            Value::Table(t)
        };
        let mut d = Table::new();
        d.insert("format".into(), "PanoStitch stacking project".into());
        d.insert("version".into(), 2.into());
        let filters = self.cfg.filters.clone();
        let fentry = |p: &String| {
            let mut v = fref(p);
            if let (Some(f), Value::Table(t)) = (filters.get(p), &mut v) {
                t.insert("filter".into(), f.name().into());
            }
            v
        };
        d.insert("files".into(), Value::Table((0..7).map(|g| (GROUP_KEYS[g].to_string(), Value::Array(self.files[g].iter().map(fentry).collect()))).collect()));
        let excl: Vec<Value> = self.files[0].iter().enumerate().filter(|(_, p)| self.cfg.excluded.contains(p)).map(|(k, _)| Value::from((k + 1) as i64)).collect();
        d.insert("excluded".into(), Value::Array(excl));
        d.extend(self.settings_table());
        let out = self.cfg.output.clone();
        let line = self.cfg.sky.line;
        let mask = self.cfg.sky.mask.clone();
        if !out.is_empty() {
            d.insert("output".into(), fref(&out));
        }
        if let Some(l) = line {
            d.insert("sky_line".into(), Value::Array(vec![l.0.into(), l.1.into(), l.2.into(), l.3.into()]));
        }
        if mask.any() {
            let mut t = Table::new();
            t.insert("size".into(), Value::Array(vec![(mask.h as i64).into(), (mask.w as i64).into()]));
            t.insert("runs".into(), Value::Array(mask.to_runs().into_iter().map(Value::from).collect()));
            d.insert("sky_mask".into(), Value::Table(t));
        }
        std::fs::write(&path, toml::to_string(&d).map_err(|e| e.to_string())?).map_err(|e| crate::trf!("Cannot save {}: {}", path, e))?;
        self.project = Some(path.clone());
        self.saved_fp = Some(self.fingerprint());
        super::remember_project(&path);
        Ok(path)
    }

    pub fn open_project(&mut self, path: &str) {
        if self.running {
            self.status = tr("Wait until the stacking has finished.").into();
            return;
        }
        match self.read_project(path) {
            Ok(s) => {
                super::remember_project(path);
                self.status = s;
                self.saved_fp = Some(self.fingerprint());
            }
            Err(e) => self.status = super::engine_text::tr_msg(&e),
        }
    }

    fn read_project(&mut self, path: &str) -> Result<String, String> {
        use toml::Value;
        let text = std::fs::read_to_string(path).map_err(|e| crate::trf!("Cannot read {}: {}", basename(path), e))?;
        let d: toml::Table = text.parse().map_err(|e| crate::trf!("Cannot read {}: {}", basename(path), e))?;
        if d.get("format").and_then(|v| v.as_str()) != Some("PanoStitch stacking project") {
            return Err(crate::trf!("{} is not a stacking project.", basename(path)));
        }
        let dir = std::path::absolute(path).map_err(|e| e.to_string())?.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let resolve = |r: &Value| -> (Option<String>, String) {
            let ap = r.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let rel = dir.join(r.get("relative").and_then(|v| v.as_str()).unwrap_or(""));
            let found = if std::path::Path::new(&ap).is_file() { Some(ap.clone()) } else if rel.is_file() { Some(rel.to_string_lossy().to_string()) } else { None };
            (found, ap)
        };
        let mut missing = Vec::new();
        let files = d.get("files").and_then(|v| v.as_table()).cloned().unwrap_or_default();
        let mut found_stars: Vec<Option<String>> = Vec::new();
        self.cfg.filters.clear();
        for g in 0..7 {
            let recs = files.get(GROUP_KEYS[g]).and_then(|v| v.as_array()).cloned().unwrap_or_default();
            let fs: Vec<Option<String>> = recs
                .iter()
                .map(|r| {
                    let (f, ap) = resolve(r);
                    match &f {
                        None => missing.push(basename(&ap)),
                        Some(p) => {
                            if let Some(fl) = r.get("filter").and_then(|v| v.as_str()).and_then(Filter::parse) {
                                self.cfg.filters.insert(p.clone(), fl);
                            }
                        }
                    }
                    f
                })
                .collect();
            if g == 0 {
                found_stars = fs.clone();
            }
            self.files[g] = fs.into_iter().flatten().collect();
        }
        // Frames whose FILTER header names no known filter (shown grouped, to be mapped once).
        self.raw_filter.clear();
        for g in [0, 4, 5] {
            for p in &self.files[g] {
                if !self.cfg.filters.contains_key(p) {
                    if let Some(t) = io::filter_text(p) {
                        self.raw_filter.insert(p.clone(), t);
                    }
                }
            }
        }
        self.cfg.excluded = d.get("excluded").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|k| k.as_integer()).filter_map(|k| found_stars.get(k as usize - 1).cloned().flatten()).collect()).unwrap_or_default();
        // The output need not exist yet: keep its absolute path if that folder exists.
        self.cfg.output = match d.get("output") {
            Some(o) => {
                let ap = o.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if std::path::Path::new(&ap).parent().is_some_and(|p| p.is_dir()) { ap } else { dir.join(o.get("relative").and_then(|v| v.as_str()).unwrap_or("stacked.tif")).to_string_lossy().to_string() }
            }
            None => String::new(),
        };
        self.name.suggested();
        self.apply_settings(&d);
        let num = |v: &Value| v.as_float().or(v.as_integer().map(|i| i as f64));
        self.cfg.sky.line = d.get("sky_line").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(num).collect::<Vec<f64>>()).filter(|a| a.len() == 4).map(|a| (a[0], a[1], a[2], a[3]));
        self.cfg.sky.mask = match d.get("sky_mask") {
            Some(m) => {
                let size: Vec<i64> = m.get("size").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_integer()).collect()).unwrap_or_default();
                let r: Vec<i64> = m.get("runs").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_integer()).collect()).unwrap_or_default();
                if size.len() == 2 && size.iter().all(|&n| n > 0) { Bits::from_runs(&r, size[0] as usize, size[1] as usize) } else { Bits::new(0, 0) }
            }
            None => Bits::new(0, 0),
        };
        self.shown = None;
        self.disp = None;
        self.result = None;
        self.raw_small = None;
        self.chan_small = None;
        self.post = None;
        self.project = Some(path.to_string());
        self.group = 0;
        self.view = ViewKind::Base;
        self.show_preview(self.base());
        let counts: String = (2..7).filter(|&g| !self.files[g].is_empty()).map(|g| format!(", {} {}", self.files[g].len(), group_name(g, self.show.simple).to_lowercase())).collect();
        Ok(crate::trf!("Opened {}: {} light frames{}.{}", basename(path), self.files[0].len(), counts, if missing.is_empty() { String::new() } else { crate::trf!(" Missing files: {}.", missing.join(", ")) }))
    }

    fn save_result(&mut self, p: String) {
        let Some(r) = self.result.clone() else { return };
        let mut cfg = self.settings();
        cfg.output = p.clone();
        let (tx, fp) = (self.tx.clone(), self.save_fingerprint());
        self.status = crate::trf!("Saving {}…", basename(&p));
        crate::sys::background(move || {
            let linear = cfg.saves_linear(&p);
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| save_result(&r, &cfg))).unwrap_or_else(|_| Err(tr("internal error (panic)").into()));
            let _ = tx.send(match r {
                Ok(_) => Msg::Saved(fp, crate::trf!("Saved {}{}", p, if !linear { "." } else if io::is_astro(&p) { tr(" (linear 32-bit).") } else { tr(" (linear).") })),
                Err(e) => Msg::Error(e),
            });
        });
    }

    fn toggle_exclude(&mut self, path: &str) {
        if Some(path.to_string()) == self.base() || self.result.as_ref().is_some_and(|r| r.base == path) {
            self.status = tr("The base frame cannot be excluded (choose another base first).").into();
            return;
        }
        if let Some(k) = self.cfg.excluded.iter().position(|p| p == path) {
            self.cfg.excluded.remove(k);
            self.status = crate::trf!("{} will be used in the next run.", basename(path));
        } else {
            self.cfg.excluded.push(path.to_string());
            self.status = crate::trf!("{} will be left out of the next run.", basename(path));
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, KeyboardShortcut as Ks, Modifiers as Mo};
        let (save, open, start, prev) = ctx.input_mut(|i| {
            (i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::S)), i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::O)), i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::Enter)), i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::P)))
        });
        if save {
            self.ask_save_project(true);
        }
        if open {
            self.ask_open_project();
        }
        // These start a run, never cancel one (Esc cancels).
        if (start || prev) && !self.running {
            self.run(prev && !start);
        }
        if !ctx.egui_wants_keyboard_input() {
            let (fit, esc) = ctx.input(|i| (i.key_pressed(Key::F) && i.modifiers.is_none(), i.key_pressed(Key::Escape)));
            if fit {
                self.vstate.fit = true;
            }
            if esc && self.running {
                self.run(false);
            }
        }
    }

    fn ask_open_project(&mut self) {
        if self.dialog.is_none() {
            self.dialog = Some((dialogs::pick_open(tr("Open project"), tr("Stacking projects"), &[PROJECT_EXT]), "openproj"));
        }
    }

    /// Save the project: `quick` saves straight to the open project file, if there is one.
    pub fn ask_save_project(&mut self, quick: bool) {
        if quick {
            if let Some(p) = self.project.clone() {
                self.status = match self.save_project(&p) {
                    Ok(p) => crate::trf!("Saved project {}.", p),
                    Err(e) => crate::trf!("Error: {}", super::engine_text::tr_msg(&e)),
                };
                return;
            }
        }
        if self.dialog.is_none() {
            let default = self.project.clone().unwrap_or_else(|| match self.files[0].first() {
                Some(f) => std::path::Path::new(f).parent().unwrap_or(std::path::Path::new(".")).join(format!("stacking{PROJECT_EXT}")).to_string_lossy().to_string(),
                None => format!("stacking{PROJECT_EXT}"),
            });
            self.dialog = Some((dialogs::pick_save(tr("Save stacking project"), &default), "saveproj"));
        }
    }

    /// Everything a project file keeps, as one number.
    fn fingerprint(&mut self) -> u64 {
        use std::hash::{Hash, Hasher};
        let menus = self.menus();
        let (tg, sl) = self.named();
        let t: Vec<(&str, bool)> = tg.iter().map(|(k, v)| (*k, **v)).collect();
        let v: Vec<(&str, f64)> = sl.iter().map(|(k, v, _)| (*k, *v)).collect();
        let text = format!("{:?}{:?}{t:?}{v:?}{:?}{:?}{:?}{:?}{}", self.files, self.cfg.excluded, menus, self.cfg.output, self.cfg.sky.line, self.cfg.sky.mask.to_runs(), self.brush);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut h);
        h.finish()
    }

    /// Whether there are light frames whose setup is not saved in a project file.
    pub fn unsaved(&mut self) -> bool {
        let fp = self.fingerprint();
        !self.files[0].is_empty() && self.saved_fp != Some(fp)
    }

    /// Stop a running stack (when the window closes).
    pub fn cancel_run(&mut self) {
        if self.running {
            self.cancel.store(true, Ordering::Relaxed);
        }
    }

    /// Whether a stacking run is going.
    pub fn running(&self) -> bool {
        self.running
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.poll();
        // Development aid (screenshots without clicking): PANOSTITCH_AUTORUN=preview presses
        // Quick preview once the files are in; PANOSTITCH_VIEW=result|report then shows that view.
        if !self.autorun_done && !self.busy() && !self.files[0].is_empty() {
            self.autorun_done = true;
            if std::env::var("PANOSTITCH_AUTORUN").as_deref() == Ok("preview") {
                self.run(true);
            }
        }
        if self.result.is_some() && !self.running {
            match std::env::var("PANOSTITCH_VIEW").as_deref() {
                Ok("report") if self.view != ViewKind::Report => {
                    self.view = ViewKind::Report;
                    std::env::remove_var("PANOSTITCH_VIEW");
                }
                Ok("result") => std::env::remove_var("PANOSTITCH_VIEW"),
                _ => {}
            }
        }
        self.shortcuts(ctx);
        egui::Panel::left("stack_left").default_size(400.0).size_range(360.0..=750.0).resizable(true).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("kl").show(ui, |ui| self.left(ui));
        });
        egui::Panel::right("stack_right").default_size(340.0).size_range(300.0..=600.0).resizable(true).show(ui, |ui| {
            // Where and what to save, Quick preview and Start stay in view; the steps scroll above them.
            egui::Panel::bottom("stack_save").resizable(false).show(ui, |ui| self.save_box(ui));
            let steps = egui::ScrollArea::vertical().id_salt("kr").auto_shrink([false, false]);
            super::to_report(steps, self.report.is_some(), &mut self.report_seen).show(ui, |ui| self.right(ui));
        });
        egui::CentralPanel::default().show(ui, |ui| self.center(ui, ctx));
    }

    /// One line per filter of the light frames: how many, and where its flats,
    /// darks, bias and flat-darks come from (a choice each: Auto, own, shared,
    /// another filter's, none). Frames whose FILTER header names no known filter
    /// are grouped by it, to be mapped once.
    fn filter_lines(&mut self, ui: &mut egui::Ui) {
        let (fs, _) = self.light_filters();
        // Untagged frames with a FILTER header the program does not know.
        let mut raws: Vec<(String, usize)> = Vec::new();
        for p in &self.files[0] {
            if self.cfg.filters.contains_key(p) || self.cfg.excluded.contains(p) {
                continue;
            }
            if let Some(t) = self.raw_filter.get(p) {
                match raws.iter_mut().find(|r| &r.0 == t) {
                    Some(r) => r.1 += 1,
                    None => raws.push((t.clone(), 1)),
                }
            }
        }
        let mut map: Option<(String, Filter)> = None;
        for (t, n) in &raws {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(Color32::from_rgb(220, 130, 0), crate::trf!("⚠ FILTER “{}”: {} frames, filter:", t, n));
                egui::ComboBox::from_id_salt(("rawf", t.as_str())).selected_text(tr("choose…")).show_ui(ui, |ui| {
                    for f in Filter::ALL {
                        if ui.selectable_label(false, f.name()).clicked() {
                            map = Some((t.clone(), f));
                        }
                    }
                });
            });
        }
        if let Some((t, f)) = map {
            // Every frame (lights and calibration) with this FILTER header.
            let ps: Vec<String> = self.raw_filter.iter().filter(|(_, v)| **v == t).map(|(k, _)| k.clone()).collect();
            for p in ps {
                self.cfg.filters.insert(p, f);
            }
        }
        if fs.is_empty() {
            return;
        }
        let groups = [(CalKind::Flat, 4usize, tr("flat:")), (CalKind::Dark, 2, tr("dark:")), (CalKind::Bias, 3, tr("bias:")), (CalKind::FlatDark, 5, tr("flat-dark:"))];
        let mut set: Option<((Filter, CalKind), CalSource)> = None;
        egui::Grid::new("filters").num_columns(2 + groups.len()).spacing([6.0, 2.0]).show(ui, |ui| {
            for &f in &fs {
                let n = self.files[0].iter().filter(|p| self.cfg.filters.get(*p) == Some(&f) && !self.cfg.excluded.contains(*p)).count();
                ui.label(egui::RichText::new(format!("  {}", f.name())).strong());
                ui.label(egui::RichText::new(crate::trf!("{} frames", n)).weak());
                for (kind, g, label) in groups {
                    if self.files[g].is_empty() {
                        continue;
                    }
                    let list = &self.files[g];
                    let count = |src: Option<Filter>| list.iter().filter(|p| self.cfg.filters.get(*p).copied() == src).count();
                    let (got, src) = self.cfg.calibration_for(f, kind, list);
                    let text = match src {
                        CalSource::Own => crate::trf!("{} own", got.len()),
                        CalSource::Shared => crate::trf!("{} shared", got.len()),
                        CalSource::From(o) => crate::trf!("{} of {}", got.len(), o.name()),
                        _ => tr("none").to_string(),
                    };
                    let missing = got.is_empty() && matches!(kind, CalKind::Flat | CalKind::Dark);
                    let shown = egui::RichText::new(format!("{label} {text}"));
                    let shown = if missing { shown.color(Color32::from_rgb(220, 130, 0)) } else { shown };
                    let cur = self.cfg.cal_source.get(&(f, kind)).copied().unwrap_or_default();
                    egui::ComboBox::from_id_salt(("calsrc", f.index(), g)).selected_text(shown).show_ui(ui, |ui| {
                        let mut opt = |ui: &mut egui::Ui, v: CalSource, t: String| {
                            if ui.selectable_label(cur == v, t).clicked() {
                                set = Some(((f, kind), v));
                            }
                        };
                        opt(ui, CalSource::Auto, tr("Auto (own, else shared)").to_string());
                        if count(Some(f)) > 0 {
                            opt(ui, CalSource::Own, crate::trf!("Own ({})", count(Some(f))));
                        }
                        if count(None) > 0 {
                            opt(ui, CalSource::Shared, crate::trf!("Shared, without a filter ({})", count(None)));
                        }
                        for o in Filter::ALL {
                            if o != f && count(Some(o)) > 0 {
                                opt(ui, CalSource::From(o), crate::trf!("Those of {} ({})", o.name(), count(Some(o))));
                            }
                        }
                        opt(ui, CalSource::None, tr("None").to_string());
                    })
                    .response
                    .on_hover_text(tr("Where this filter's calibration frames come from. Auto: its own (taken through it), else those without a filter (shared). Flats should match the filter (dust, vignetting); darks and bias usually serve every filter."));
                }
                ui.end_row();
            }
        });
        if let Some((k, v)) = set {
            if v == CalSource::Auto {
                self.cfg.cal_source.remove(&k);
            } else {
                self.cfg.cal_source.insert(k, v);
            }
        }
        let none = self.files[0].iter().filter(|p| !self.cfg.filters.contains_key(*p) && !self.cfg.excluded.contains(*p) && !self.raw_filter.contains_key(*p)).count();
        if none > 0 {
            ui.colored_label(Color32::from_rgb(220, 130, 0), crate::trf!("⚠ {} light frame(s) without a filter: choose a light frame, then its Filter below.", none));
        } else if fs.len() >= 2 && !self.show.simple {
            ui.weak(tr("Each filter is stacked with its own calibration frames (or those chosen here) and the darks of its exposure, then they are combined: see Combine on the right."));
        }
    }

    /// The filter of the file shown from group `g` (lights, darks, bias, flats, flat-darks).
    fn filter_choice(&mut self, ui: &mut egui::Ui, g: usize) {
        let Some(sh) = self.shown.clone().filter(|s| self.files[g].contains(s)) else { return };
        let none_label = if g == 0 { tr("– none") } else { tr("– all filters") };
        let mut cur = self.cfg.filters.get(&sh).copied();
        let before = cur;
        ui.horizontal_wrapped(|ui| {
            ui.label(crate::trf!("Filter of {}:", basename(&sh)));
            egui::ComboBox::from_id_salt(("filtpick", g)).selected_text(cur.map(|f| f.name()).unwrap_or(none_label)).show_ui(ui, |ui| {
                ui.selectable_value(&mut cur, None, none_label);
                for f in Filter::ALL {
                    ui.selectable_value(&mut cur, Some(f), f.name());
                }
            });
        })
        .response
        .on_hover_text(tr("Read from the FITS header (FILTER) or the file name when added. Calibration frames without a filter serve every filter that has none of its own."));
        if cur != before {
            match cur {
                Some(f) => self.cfg.filters.insert(sh.clone(), f),
                None => self.cfg.filters.remove(&sh),
            };
        }
        let untagged: Vec<String> = self.files[g].iter().filter(|p| !self.cfg.filters.contains_key(*p)).cloned().collect();
        if let (Some(f), false) = (cur, untagged.is_empty()) {
            if ui.button(crate::trf!("{} for the other {} without a filter", f.name(), untagged.len())).clicked() {
                for p in untagged {
                    self.cfg.filters.insert(p, f);
                }
            }
        }
    }

    /// The output path split into folder, name (without extension) and extension, with defaults.
    fn out_parts(&self) -> (String, String, String) {
        super::savebox::parts(&self.cfg.output, (&self.def_dir(), "stacked", "tif"))
    }

    /// Next to the light frames.
    fn def_dir(&self) -> String {
        self.files[0].first().and_then(|f| std::path::Path::new(f).parent()).map(|d| d.to_string_lossy().to_string()).unwrap_or_else(|| ".".into())
    }

    /// Names to offer for the output file.
    fn name_suggestions(&self) -> Vec<String> {
        let stem = |f: &String| std::path::Path::new(f).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let kind = match self.cfg.composition {
            Composition::StarTrails => "star_trails",
            _ if self.cfg.sky.mode == SkyMode::None => "deep_sky",
            _ => "milky_way",
        };
        let date = chrono::Local::now().format("%Y-%m-%d").to_string();
        let mut v = vec!["stacked".to_string(), kind.to_string(), format!("{kind}_{date}")];
        if let (Some(a), Some(b)) = (self.files[0].first(), self.files[0].last()) {
            v.push(format!("{}_stacked", stem(a)));
            if a != b {
                v.push(format!("{}-{}", stem(a), stem(b)));
            }
            if let Some(d) = std::path::Path::new(a).parent().and_then(|d| d.file_name()) {
                v.push(format!("{}_stacked", d.to_string_lossy()));
            }
        }
        v.push(format!("{kind}_{}lights", self.files[0].len()));
        let mut seen = std::collections::HashSet::new();
        v.retain(|n| seen.insert(n.clone()));
        v
    }

    /// Estimated working space for the frames of a full run (bytes), and the
    /// space the aligned frames take on disk (Align only), from the frame size
    /// (or, before a preview, the average file size) and the number of frames.
    fn work_needs(&self) -> Option<(f64, f64)> {
        let k = self.files[0].iter().filter(|p| !self.cfg.excluded.contains(p)).count();
        if k == 0 {
            return None;
        }
        let half_px = match &self.frame_dims {
            Some((p, (h, w))) if self.files[0].contains(p) => {
                // Previews are loaded at half size; RAWs are stacked at full size unless Half size is on.
                let px = (h * w) as f64;
                if io::is_raw(p) { px * 4.0 } else { px }
            }
            _ => {
                // No preview yet: guess the pixels from the average file size.
                let sizes: Vec<f64> = self.files[0].iter().take(20).filter_map(|p| std::fs::metadata(p).ok()).map(|m| m.len() as f64).collect();
                if sizes.is_empty() {
                    return None;
                }
                let avg = sizes.iter().sum::<f64>() / sizes.len() as f64;
                let p = &self.files[0][0];
                avg / if io::is_raw(p) { 1.3 } else if io::is_astro(p) { 2.0 } else { 6.0 }
            }
        };
        let raw = io::is_raw(&self.files[0][0]);
        let mut px = half_px;
        if raw && self.cfg.raw.half {
            px /= 4.0;
        }
        if self.cfg.merge4 {
            px /= 4.0;
        }
        // Mono frames are kept in one channel (2 bytes a pixel, colour 6); lights of
        // several filters are stacked one filter at a time (the largest counts).
        let mono = self.disp.as_ref().is_some_and(|d| io::is_grey(d));
        let (fs, _) = self.light_filters();
        let k = if fs.len() >= 2 {
            fs.iter().map(|f| self.files[0].iter().filter(|p| self.cfg.filters.get(*p) == Some(f) && !self.cfg.excluded.contains(*p)).count()).max().unwrap_or(k)
        } else {
            k
        };
        let store = if mono { 2.0 } else { 6.0 } * px * k as f64;
        let aligned = if self.cfg.align_mode == AlignMode::AlignOnly { px * k as f64 * if io::is_astro(&self.cfg.output) { 12.0 } else { 6.0 } } else { 0.0 };
        Some((store, aligned))
    }

    /// The output file, also before one is set.
    fn out_path(&self) -> String {
        if self.cfg.output.is_empty() { "stacked.tif".into() } else { self.cfg.output.clone() }
    }

    /// Whether a run to `p` would write over an older one: its file, or the folder of a
    /// time-lapse. Align only always makes a folder of its own.
    fn taken(&self) -> impl Fn(&str) -> bool + 'static {
        let (align, frames) = (self.cfg.align_mode == AlignMode::AlignOnly, self.cfg.timelapse.0);
        move |p: &str| {
            if align {
                false
            } else if frames {
                std::path::Path::new(&format!("{}_timelapse", std::path::Path::new(p).with_extension("").to_string_lossy())).exists()
            } else {
                super::savebox::exists(p)
            }
        }
    }

    /// The file the next run writes.
    fn next_out(&self) -> String {
        self.name.to_write(&self.out_path(), &self.name_suggestions(), &self.taken())
    }

    /// Always in view under the steps: the file's name, type and folder, what it
    /// will hold, and the buttons that make it.
    fn save_box(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        self.output_row(ui);
        let out = self.out_path();
        let linear = self.cfg.saves_linear(&out);
        if !self.cfg.plain && io::holds_linear(&io::ext_of(&out)) {
            ui.horizontal_wrapped(|ui| {
                for (v, t) in [(false, tr("Stretched (for viewing)")), (true, tr("Linear (for processing)"))] {
                    if ui.radio(linear == v, t).on_hover_text(super::save_kind_tip(v)).clicked() {
                        self.cfg.save_linear = Some(v);
                    }
                }
            });
        }
        // One sentence: what the file will hold.
        let what = if self.cfg.align_mode == AlignMode::AlignOnly || self.cfg.timelapse.0 {
            tr("Several files are saved, in a folder of their own there.")
        } else if self.cfg.plain {
            tr("The file gets the plain stack: linear, without the steps above.")
        } else if linear {
            tr("The file gets the light as measured: dark in ordinary viewers, best for further processing.")
        } else {
            tr("The file gets the picture you see.")
        };
        ui.label(egui::RichText::new(what).size(12.5)).on_hover_text(super::notes::note("Output"));
        let (space, space_ok) = self.space_note();
        if !space_ok {
            ui.label(egui::RichText::new(&space).color(Color32::from_rgb(220, 120, 0)).size(12.5));
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
            let big = |t: &str| egui::Button::new(egui::RichText::new(t).strong().size(15.0)).min_size(egui::vec2(w, 34.0));
            // While a run is going, its own button cancels it; the other one waits.
            let (rp, rs) = (self.running && self.running_preview, self.running && !self.running_preview);
            let tip = if rp { tr("Esc").to_string() } else { format!("{} ({})", tr("Stacks up to 10 frames at low resolution, to check the settings. Saves nothing."), tr("Ctrl+P")) };
            if ui.add_enabled(!rs, big(if rp { tr("Cancel") } else { tr("◐ Quick preview") })).on_hover_text(tip).clicked() {
                self.run(true);
            }
            let tip = if rs { tr("Esc").to_string() } else { format!("{} ({})\n{space}", tr("Stacks all frames and saves the file."), tr("Ctrl+Enter")) };
            if ui.add_enabled(!rp, big(if rs { tr("Cancel") } else { tr("▶ Start") })).on_hover_text(tip.trim_end().to_string()).clicked() {
                self.run(false);
            }
        });
        // A full result can be saved again; say so when it no longer is what the file holds.
        if !self.running && self.result.as_ref().is_some_and(|r| !r.preview) {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("⬇ Save result…")).on_hover_text(tr("Saves the result again with the steps above, without stacking again.")).clicked() && self.dialog.is_none() {
                    self.dialog = Some((dialogs::pick_save(tr("Save result"), &self.name.to_write(&out, &self.name_suggestions(), &super::savebox::exists)), "result"));
                }
                if self.file_fp != Some(self.save_fingerprint()) {
                    ui.colored_label(Color32::from_rgb(230, 150, 30), tr("changed since it was saved"));
                }
            });
        }
        ui.add_space(4.0);
    }

    /// The space the frames need while stacking (empty when not known), and whether there is enough.
    fn space_note(&self) -> (String, bool) {
        let Some((store, aligned)) = self.work_needs() else { return (String::new(), true) };
        let (mem, disk) = crate::sys::free_cached(std::path::Path::new(&self.out_parts().0));
        let in_ram = store < 0.5 * mem;
        let disk_need = aligned + if in_ram { 0.0 } else { store + 2e9_f64.max(0.02 * store) };
        let disk_ok = disk.is_none_or(|d| disk_need <= d as f64);
        let disk_free = disk.map(|d| crate::trf!("{} free here", gb(d as f64))).unwrap_or_else(|| tr("free space unknown").into());
        let mut text = crate::trf!("Frames need ≈ {}: {}", gb(store), if in_ram { crate::trf!("kept in memory ({} free)", gb(mem)) } else { crate::trf!("too big for memory ({} free), kept on disk here ({})", gb(mem), disk_free) });
        if aligned > 0.0 {
            text += &crate::trf!("; aligned frames ≈ {} on disk ({})", gb(aligned), disk_free);
        }
        if !disk_ok {
            text = crate::trf!("⚠ {}. Not enough space: switch on Half size (RAW conversion) or Merge 4 pixels, use fewer frames, or choose a folder on a bigger disk.", text);
        }
        (text, disk_ok)
    }

    /// The output's name (with suggestions; a full path can be typed too), type and folder.
    fn output_row(&mut self, ui: &mut egui::Ui) {
        let (def, names) = (self.def_dir(), self.name_suggestions());
        let taken = self.taken();
        let taken: Option<&dyn Fn(&str) -> bool> = if self.running { None } else { Some(&taken) };
        if super::savebox::file_row(ui, "stack_out", &mut self.cfg.output, &mut self.name, (&def, "stacked", "tif"), &names, true, taken) && self.dialog.is_none() {
            let d = if self.cfg.output.is_empty() { super::savebox::joined(&def, "stacked", "tif", "stacked") } else { self.cfg.output.clone() };
            self.dialog = Some((dialogs::pick_save(tr("Save as"), &d), "output"));
        }
    }

    /// The options of the highlighted group of files.
    fn group_options(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new(group_name(self.group, self.show.simple)).strong().size(15.0));
        if [0, 2, 3, 4, 5].contains(&self.group) {
            self.filter_choice(ui, self.group);
        }
        // An emergency measure for frames without darks: with darks they take the hot pixels out.
        if self.group == 0 && self.files[2].is_empty() {
            ui.checkbox(&mut self.cfg.hot_pixels, tr("Take out hot pixels")).on_hover_text(tr("Without dark frames, aligning the frames turns each hot pixel of the sensor into a short coloured streak. On: what sticks out at the same place in most frames (the stars move between them) is taken out of every frame before stacking. Only for frames without darks; once darks are added, they do this."));
        }
        match self.group {
            // Normalisation and the frames' gradients: advanced (shown in Simple only while in use).
            0 if !self.show.simple || self.cfg.normalize != Normalize::Off || self.cfg.frame_gradient => {
                // Folded, with the choice in its title; open while in use.
                let used = self.cfg.normalize != Normalize::Off || self.cfg.frame_gradient;
                let on = if self.cfg.normalize == Normalize::Off && self.cfg.frame_gradient { tr("On") } else { tr(self.cfg.normalize.name()) };
                egui::CollapsingHeader::new(crate::trf!("Even out the frames: {}", on)).id_salt("stack_norm").default_open(used).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(tr("Normalisation"));
                        egui::ComboBox::from_id_salt("normalize").selected_text(tr(self.cfg.normalize.name())).show_ui(ui, |ui| {
                            for &n in Normalize::ALL {
                                ui.selectable_value(&mut self.cfg.normalize, n, tr(n.name())).on_hover_text(normalize_tip(n));
                            }
                        });
                    })
                    .response
                    .on_hover_text(normalize_tip(self.cfg.normalize));
                    ui.label(egui::RichText::new(normalize_tip(self.cfg.normalize)).weak().size(12.0));
                    ui.checkbox(&mut self.cfg.frame_gradient, tr("Remove each frame's gradient")).on_hover_text(tr("Before stacking, a plane (a gradient of the first order, as Siril's subsky 1) is fitted to the sky of every frame and taken out, keeping its mean level. For light pollution that changes from frame to frame (a moving Moon, the town lights going out, a sky turning over a glow), which the stacked image could not lose any more. Stars and objects are left out of the fit. On landscapes only the sky region is corrected."));
                });
            }
            4 => {
                ui.checkbox(&mut self.cfg.homogenize_vignetting, tr("Homogenize vignetting"));
            }
            6 => {
                ui.checkbox(&mut self.cfg.foreground.match_brightness, tr("Match brightness to the stacked ground"));
                super::dflt(ui.add(egui::Slider::new(&mut self.cfg.foreground.ev, -3.0..=3.0).step_by(0.1).text(tr("Exposure (EV)"))), &mut self.cfg.foreground.ev, StackConfig::default().foreground.ev);
            }
            _ => {}
        }
        // The first lines of the explanation; all of it on hover (it pushed
        // "What to make" out of a small window).
        let note = super::notes::note(GROUPS[self.group]);
        let short = note.split("\n\n").next().unwrap_or(note).trim_end();
        let r = ui.label(egui::RichText::new(if short.len() < note.trim_end().len() { format!("{short} …") } else { short.to_string() }).weak().size(12.5));
        if short.len() < note.trim_end().len() {
            r.on_hover_text(note);
        }
    }

    /// One row per group: status dot, name, and a dropdown with its files
    /// (hundreds of light frames do not fit in a list).
    fn group_rows(&mut self, ui: &mut egui::Ui, groups: &[usize]) {
        let base = self.base();
        let mut show: Option<String> = None;
        let mut new_base: Option<Option<String>> = None;
        egui::Grid::new(("inputs", groups[0])).num_columns(3).min_col_width(10.0).spacing([6.0, 4.0]).show(ui, |ui| {
            for &g in groups {
                let n = self.files[g].len();
                let dot = if g == 0 && n == 0 { Color32::RED } else if n > 0 || (g == 1 && base.is_some()) { Color32::from_rgb(0, 170, 0) } else { Color32::GRAY };
                ui.colored_label(dot, "●");
                let name = group_name(g, self.show.simple);
                let t = if [0, 2, 3, 4, 5].contains(&g) && n > 0 { format!("{name} ({n})") } else { name.to_string() };
                if ui.selectable_label(self.group == g && self.setting.is_none(), egui::RichText::new(t).strong()).clicked() {
                    self.group = g;
                    self.setting = None;
                }
                let w = 175.0;
                match g {
                    1 => {
                        // The base frame: automatic (the middle one) or any light frame.
                        let cur = match self.files[1].first() {
                            Some(b) => basename(b),
                            None => base.as_ref().map(|b| crate::trf!("(auto) {}", basename(b))).unwrap_or_else(|| "–".into()),
                        };
                        egui::ComboBox::from_id_salt("pick1").selected_text(cur).width(w).height(400.0).show_ui(ui, |ui| {
                            if ui.selectable_label(self.files[1].is_empty(), tr("(auto: the middle one)")).clicked() {
                                new_base = Some(None);
                            }
                            for f in &self.files[0] {
                                if ui.selectable_label(self.files[1].contains(f), basename(f)).clicked() {
                                    new_base = Some(Some(f.clone()));
                                }
                            }
                        });
                    }
                    _ if n == 0 => {
                        ui.weak("–");
                    }
                    _ => {
                        let cur = self.shown.as_ref().filter(|s| self.files[g].contains(s)).map(|s| basename(s)).unwrap_or_else(|| if n == 1 { basename(&self.files[g][0]) } else { crate::trf!("{} files", n) });
                        egui::ComboBox::from_id_salt(("pick", g)).selected_text(cur).width(w).height(400.0).show_ui(ui, |ui| {
                            for f in &self.files[g] {
                                let mut t = basename(f);
                                if g == 0 && self.files[1].contains(f) {
                                    t += tr("  ← base");
                                }
                                if g == 0 && self.cfg.excluded.contains(f) {
                                    t += tr("  ✗ excluded");
                                }
                                if ui.selectable_label(self.shown.as_deref() == Some(f.as_str()), t).clicked() {
                                    show = Some(f.clone());
                                    self.group = g;
                                    self.setting = None;
                                }
                            }
                        });
                    }
                }
                ui.end_row();
            }
        });
        if let Some(b) = new_base {
            self.files[1] = b.iter().cloned().collect();
            if let Some(b) = &b {
                self.cfg.excluded.retain(|p| p != b);
                self.status = crate::trf!("Base frame: {}.", basename(b));
            } else {
                self.status = tr("Base frame: automatic (the middle light frame).").into();
            }
            self.group = 1;
            self.setting = None;
            show = self.base();
        }
        if let Some(f) = show {
            self.view = ViewKind::Base;
            self.show_preview(Some(f));
        }
    }

    fn left(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("⇪ Open project…")).on_hover_text(tr("Ctrl+O")).clicked() {
                self.ask_open_project();
            }
            if ui.button(tr("⬇ Save project…")).on_hover_text(tr("Ctrl+S saves to the open project at once")).clicked() {
                self.ask_save_project(false);
            }
        });
        ui.heading(tr("Photos"));
        self.group_rows(ui, &[0, 1]);
        // Darks, flats, bias and the foreground: folded until there are some.
        // The foreground image belongs to landscapes (shown while one is set).
        let more: Vec<usize> = (2..7).filter(|&g| g != 6 || !self.mono_data() || !self.files[6].is_empty()).collect();
        let n: usize = more.iter().map(|&g| self.files[g].len()).sum();
        let arrived = n > self.more_n;
        self.more_n = n;
        let title = crate::trf!("Darks, flats, foreground ({})", n);
        egui::CollapsingHeader::new(title).id_salt("stack_more").open(arrived.then_some(true)).show(ui, |ui| self.group_rows(ui, &more));
        self.filter_lines(ui);
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Add…")).clicked() && self.dialog.is_none() {
                self.dialog = Some((dialogs::pick_images(), "add"));
            }
            if ui.button(tr("Remove")).clicked() {
                let g = self.group;
                if let Some(s) = self.shown.clone().filter(|s| self.files[g].contains(s)) {
                    self.files[g].retain(|p| *p != s);
                    if g == 0 {
                        self.files[1].retain(|p| *p != s);
                    }
                    self.show_preview(self.base());
                } else {
                    self.status = tr("Choose a file in the group's dropdown first (Clear removes the whole group).").into();
                }
            }
            if ui.button(tr("Clear")).clicked() {
                let g = self.group;
                self.files[g].clear();
                if g == 0 {
                    self.files[1].clear();
                }
                self.show_preview(self.base());
            }
            if ui.button(tr("Use as base")).clicked() {
                match self.shown.clone().filter(|s| self.files[0].contains(s)) {
                    Some(s) => {
                        self.files[1] = vec![s.clone()];
                        self.cfg.excluded.retain(|p| *p != s);
                        self.status = format!("{}: {}.", group_name(1, self.show.simple), basename(&s));
                    }
                    None => self.status = crate::trf!("Choose one of the {} in its dropdown first.", group_name(0, self.show.simple).to_lowercase()),
                }
            }
        });
        let r = ui.add(egui::TextEdit::singleline(&mut self.pathbox).hint_text(tr("…or type a file/folder path + Enter")).desired_width(ui.available_width().min(420.0)));
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.pathbox.trim().is_empty() {
            let t = self.pathbox.trim().to_string();
            self.pathbox.clear();
            if t.to_lowercase().ends_with(PROJECT_EXT) {
                self.open_project(&dialogs::expand_paths(&t)[0]);
            } else {
                self.add(dialogs::expand_paths(&t));
            }
        }
        if self.setting.is_none() {
            self.group_options(ui);
        }
        // The settings list: click an entry to see its options below.
        ui.separator();
        ui.heading(tr("What to make"));
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(tr("Preset")).strong());
            egui::ComboBox::from_id_salt("stackpreset").selected_text(tr("choose…")).width(220.0).show_ui(ui, |ui| {
                for name in STACK_PRESETS {
                    if ui.selectable_label(false, tr(name)).clicked() {
                        let note = self.apply_preset(name);
                        self.status = crate::trf!("Preset “{}”: {}", tr(name), note);
                    }
                }
            });
        });
        let c = &self.cfg;
        let onoff = |b: bool| if b { tr("On") } else { tr("Off") };
        let rows: Vec<(usize, String, bool)> = vec![
            (1, crate::trf!("Composition: {}", tr(c.composition.name())), true),
            (
                1,
                format!(
                    "     {}",
                    if c.composition == Composition::StarTrails {
                        format!("{}{}", if c.trails.0 == Fade::Off { tr("Lighten") } else { tr(c.trails.0.name()) }, if c.trails.1 { tr(", gaps filled") } else { "" })
                    } else {
                        format!("{}{}", tr(c.align_mode.name()), if c.selective { tr(", selective") } else { "" })
                    }
                ),
                true,
            ),
            (2, crate::trf!("Sky region: {}", tr(c.sky.mode.name())), c.sky.mode != SkyMode::None),
            (3, crate::trf!("Sigma clipping: {} / {} σ, {}×", c.sigma.low, c.sigma.high, c.sigma.iters), true),
            (4, crate::trf!("Frame rejection: {}", if c.reject.auto { tr("Auto") } else { tr("Off") }), c.reject.auto),
            (
                5,
                crate::trf!("RAW conversion: {} WB, {}{}", tr(WB.iter().find(|w| w.0 == c.raw.wb).map(|w| w.1).unwrap_or("Camera")), DEM.iter().find(|d| d.0 == c.raw.quality).map(|d| d.1).unwrap_or("AHD"), if c.raw.half { tr(", half size") } else { "" })
                    + &if c.raw.cfa == io::Cfa::Auto { String::new() } else { format!(", {}", tr(c.raw.cfa.name())) }
                    + if c.upright { "" } else { tr(", EXIF orientation ignored") },
                true,
            ),
            (6, crate::trf!("Reduce dynamic noises: {}", onoff(c.dynamic_noise)), c.dynamic_noise),
            (7, crate::trf!("Reduce distor. effects: {}", tr(c.distortion.name())), c.distortion != Distortion::Off),
            (8, crate::trf!("Merge 4 pixels: {}", onoff(c.merge4)), c.merge4),
            (9, crate::trf!("Time-lapse: {}", if c.timelapse.0 { crate::trf!("every {} frames", c.timelapse.1) } else { tr("Off").into() }), c.timelapse.0),
        ];
        // The essentials (composition, sky region) always; the rest under Advanced
        // (open while one of them is chosen; left out in Simple).
        // Time-lapse is for landscapes: left out for mono / filter data (unless on).
        let mono = self.mono_data();
        let rows: Vec<_> = rows.into_iter().filter(|r| !(mono && r.0 == 9 && !r.2)).collect();
        let (main, more): (Vec<_>, Vec<_>) = rows.into_iter().partition(|r| r.0 <= 2);
        let row_list = |ui: &mut egui::Ui, rows: &[(usize, String, bool)], setting: &mut Option<usize>| {
            let mut first = 0;
            for (k, text, active) in rows {
                ui.horizontal_wrapped(|ui| {
                    let dot = if *k != first {
                        if *active { Color32::from_rgb(65, 105, 225) } else { Color32::GRAY }
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.colored_label(dot, "●");
                    if ui.selectable_label(*setting == Some(*k), text).clicked() {
                        *setting = Some(*k);
                    }
                });
                first = *k;
            }
        };
        row_list(ui, &main, &mut self.setting);
        if self.show.advanced() {
            let open = self.setting.is_some_and(|k| k > 2);
            egui::CollapsingHeader::new(egui::RichText::new(tr("Advanced")).weak()).id_salt("stack_adv").open(open.then_some(true)).show(ui, |ui| row_list(ui, &more, &mut self.setting));
        }
        const TITLES: [&str; 10] = ["", "Composition", "Sky region", "Sigma clipping", "Frame rejection", "RAW conversion", "Reduce dynamic noises", "Reduce distor. effects", "Merge 4 pixels", "Time-lapse"]; // tr
        if let Some(k) = self.setting {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(tr(TITLES[k])).strong().size(15.0));
        }
        let note = |ui: &mut egui::Ui, n: &str| {
            ui.label(egui::RichText::new(super::notes::note(n)).weak().size(12.5));
        };
        let nstars = self.files[0].len();
        match self.setting {
            None => {}
            Some(1) => {
                let c = &mut self.cfg;
                egui::Grid::new("compo").num_columns(2).show(ui, |ui| {
                    combo(ui, tr("Composition"), &mut c.composition, Composition::ALL, |v| v.name());
                    combo(ui, tr("Stacking"), &mut c.align_mode, AlignMode::ALL, |v| v.name());
                    if !self.show.simple {
                        combo(ui, tr("Model"), &mut c.model, &[Model::Homography, Model::Similarity], |v| v.name());
                        combo(ui, tr("Interpolation"), &mut c.interpolation, Interpolation::ALL, |v| v.name());
                        ui.label("");
                        ui.checkbox(&mut c.selective, tr("Selective (sigma clipping in the sky)"));
                        ui.end_row();
                    }
                    combo(ui, tr("Trail fade"), &mut c.trails.0, Fade::ALL, |v| v.name());
                    ui.label("");
                    ui.checkbox(&mut c.trails.1, tr("Fill gaps between frames (star trails)"));
                    ui.end_row();
                });
                note(ui, "Composition");
            }
            Some(2) => {
                egui::Grid::new("sky").num_columns(2).show(ui, |ui| {
                    combo(ui, tr("Sky region"), &mut self.cfg.sky.mode, SkyMode::ALL, |v| v.name());
                    let mut g = self.cfg.sky.gradient * 100.0;
                    if slider(ui, tr("Gradient (% height)"), &mut g, 1.0..=50.0, 1.0, 10.0) {
                        self.cfg.sky.gradient = g / 100.0;
                    }
                    slider(ui, tr("Brush size (% width)"), &mut self.brush, 0.5..=30.0, 0.5, 5.0);
                });
                if ui.checkbox(&mut self.aux, tr("Auxiliary highlight")).changed() {
                    self.disp_tex = None;
                }
                if ui.checkbox(&mut self.show_stars, tr("Show detected stars")).changed() && self.show_stars && self.result.is_none() {
                    self.status = tr("Stars are shown after a run (Quick preview or Start).").into();
                }
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr("◎ Detect sky")).clicked() {
                        match (&self.disp, &self.shown) {
                            (Some(img), Some(sh)) if !self.loading => {
                                self.loading = true;
                                let (img, sh, rows, tx) = (img.clone(), sh.clone(), self.mask_size().0, self.tx.clone());
                                crate::sys::background(move || {
                                    let (mask, _) = detect_sky(&img, MASK_COLS, Some(rows), 0.01);
                                    let pct = 100 * mask.count() / mask.len().max(1);
                                    let _ = tx.send(Msg::Sky(mask, crate::trf!("Sky detected in {}: {} % of the frame (hatched = foreground). Approximate: correct it with the brush – left button paints sky, right erases, wheel = brush size.", basename(&sh), pct)));
                                });
                            }
                            _ => self.status = tr("Add light frames first: the sky is detected in the shown frame.").into(),
                        }
                    }
                    if ui.button(tr("Reset sky region")).clicked() {
                        self.cfg.sky.line = None;
                        self.cfg.sky.mask = Bits::new(0, 0);
                    }
                });
                note(ui, "Sky region");
            }
            Some(3) => {
                let c = &mut self.cfg;
                egui::Grid::new("sig").num_columns(2).show(ui, |ui| {
                    slider(ui, tr("Sigma low"), &mut c.sigma.low, 1.0..=5.0, 0.1, StackConfig::default().sigma.low);
                    slider(ui, tr("Sigma high"), &mut c.sigma.high, 1.0..=5.0, 0.1, StackConfig::default().sigma.high);
                    slider(ui, tr("Iterations"), &mut c.sigma.iters, 1..=10, 1.0, StackConfig::default().sigma.iters);
                });
                note(ui, "Sigma clipping");
            }
            Some(4) => {
                let c = &mut self.cfg;
                ui.checkbox(&mut c.reject.auto, tr("Reject bad frames automatically"));
                egui::Grid::new("rej").num_columns(2).show(ui, |ui| {
                    let (mut l, mut st) = (c.reject.min_light * 100.0, c.reject.min_stars * 100.0);
                    if slider(ui, tr("Min. light (%)"), &mut l, 10.0..=95.0, 5.0, StackConfig::default().reject.min_light * 100.0) {
                        c.reject.min_light = l / 100.0;
                    }
                    if slider(ui, tr("Min. stars (%)"), &mut st, 10.0..=95.0, 5.0, StackConfig::default().reject.min_stars * 100.0) {
                        c.reject.min_stars = st / 100.0;
                    }
                    slider(ui, tr("Max. FWHM (×)"), &mut c.reject.max_fwhm, 1.1..=3.0, 0.05, StackConfig::default().reject.max_fwhm);
                    slider(ui, tr("Max. elongation (×)"), &mut c.reject.max_elong, 1.05..=2.0, 0.05, StackConfig::default().reject.max_elong);
                });
                note(ui, "Frame rejection");
            }
            Some(5) => {
                // White balance, decoder and demosaicing are for camera RAW files only.
                let raw_opts = !self.no_raw() || self.show_all;
                let c = &mut self.cfg;
                egui::Grid::new("raw").num_columns(2).show(ui, |ui| {
                    if raw_opts {
                        combo(ui, tr("White balance"), &mut c.raw.wb, &WB.map(|w| w.0), |w| WB.iter().find(|x| x.0 == w).map(|x| x.1).unwrap_or("?"));
                        let mut decs = vec![io::RawDecoder::Auto];
                        decs.extend(io::available_raw_decoders());
                        combo(ui, tr("Decoder"), &mut c.raw.decoder, &decs, |d| d.name());
                        combo(ui, tr("Demosaicing"), &mut c.raw.quality, &DEM.map(|d| d.0), |q| DEM.iter().find(|d| d.0 == q).map(|d| d.1).unwrap_or("?"));
                    }
                    ui.label("");
                    ui.checkbox(&mut c.raw.half, tr("Half size")).on_hover_text(tr("A quarter of the pixels, much faster. Colour FITS / XISF frames are debayered as super-pixels: one colour pixel per 2×2, no interpolation"));
                    ui.end_row();
                    combo(ui, tr("Colour filter array (FITS / XISF)"), &mut c.raw.cfa, &io::Cfa::ALL, |v| v.name());
                });
                ui.label(egui::RichText::new(tr("Colour filter array: frames of astro cameras (FITS / XISF) are debayered by the pattern in their header (BAYERPAT). Choose the pattern for files without one, or Mono for a mono camera whose files claim a pattern. Camera RAW files are decoded by the decoder above.")).weak().size(12.0));
                // A safety switch for sets whose orientation tags are wrong or mixed; almost always off.
                let mut ignore = !c.upright;
                if ui
                    .checkbox(&mut ignore, tr("Ignore EXIF orientation"))
                    .on_hover_text(tr("Stack the frames as the sensor recorded them, not turned upright by the base frame's orientation tag. Only for a set whose tags are wrong or mixed (e.g. the camera pointed straight up); leave it off otherwise. Choose it before drawing a sky region."))
                    .changed()
                {
                    c.upright = !ignore;
                    // A sky region drawn on the frame no longer fits a turned one ("sky above the
                    // line" cannot turn by 90°): it is cleared, and the user is told.
                    let frame = self.shown.clone().or_else(|| self.files[0].first().cloned());
                    let drawn = c.sky.line.is_some() || c.sky.mask.any();
                    if drawn && frame.is_some_and(|f| io::orientation_code(&f) != 1) {
                        c.sky.line = None;
                        c.sky.mask = Bits::new(0, 0);
                        self.preview_note = Some(tr("The frame turned, so the sky region was cleared: draw it again.").into());
                    }
                    // The preview turns with it.
                    self.disp = None;
                    let shown = self.shown.clone();
                    self.show_preview(shown);
                    if let Some(n) = self.preview_note.clone().filter(|_| !self.loading) {
                        // No preview on its way (no frame shown): say it now.
                        self.status = n;
                        self.preview_note = None;
                    }
                }
                note(ui, "RAW conversion");
            }
            Some(6) => {
                ui.checkbox(&mut self.cfg.dynamic_noise, tr("Reduce dynamic noises"));
                note(ui, "Reduce dynamic noises");
            }
            Some(7) => {
                egui::Grid::new("dist").num_columns(2).show(ui, |ui| {
                    combo(ui, tr("Correction"), &mut self.cfg.distortion, Distortion::ALL, |v| v.name());
                });
                note(ui, "Reduce distor. effects");
            }
            Some(8) => {
                ui.checkbox(&mut self.cfg.merge4, tr("Merge 4 pixels"));
                note(ui, "Merge 4 pixels");
            }
            Some(_) => {
                let c = &mut self.cfg;
                ui.checkbox(&mut c.timelapse.0, tr("Time-lapse"));
                super::dflt(ui.add(egui::Slider::new(&mut c.timelapse.1, 2..=200).text(tr("Frames per stack"))), &mut c.timelapse.1, StackConfig::default().timelapse.1);
                ui.label(crate::trf!("{} light frames → {} frames", nstars, (nstars + 1).saturating_sub(c.timelapse.1)));
                note(ui, "Time-lapse");
            }
        }
    }

    /// Where a saved result can go on to (nothing before there is one).
    fn next_steps(&mut self, ui: &mut egui::Ui) {
        if self.running || self.result.as_ref().is_none_or(|r| r.preview || r.saved.is_empty()) {
            return;
        }
        let plain = self.cfg.plain;
        if ui.button(tr("✎ Use in Post-processing")).on_hover_text(tr("Open the saved result in the Post-processing tab: crop, stretch, curves, colour, noise")).clicked() {
            match &self.result {
                Some(r) if !r.preview && !r.saved.is_empty() => self.to_finish.push(result_file(r, plain).unwrap_or_else(|| r.saved[0].clone())),
                _ => self.status = tr("Press Start first: the saved result goes to Post-processing.").into(),
            }
        }
        if ui.button(tr("⇄ Use in the Stitcher (panorama panel)")).clicked() {
            match &self.result {
                Some(r) if !r.preview && result_file(r, plain).is_some() => {
                    let f = result_file(r, plain).unwrap();
                    self.to_stitcher.push(f.clone());
                    self.status = crate::trf!("{} added to the Stitcher. Stack the next panel here (same settings, a new output name), add it too, then stitch them there.", basename(&f));
                }
                Some(r) if r.saved.len() > 1 => self.status = tr("This run saved several files (time-lapse / align only); the Stitcher takes one stacked panel.").into(),
                _ => self.status = tr("Press Start first: the saved result goes to the Stitcher.").into(),
            }
        }
        ui.add_space(6.0);
    }

    fn right(&mut self, ui: &mut egui::Ui) {
        if let Some(r) = &self.report {
            if r.ui(ui) {
                self.report = None;
            }
            ui.add_space(6.0);
        }
        self.next_steps(ui);
        ui.heading(tr("After stacking"));
        // Plain stacks are for Siril / PixInsight users: not in Simple (unless chosen).
        if !self.show.simple || self.cfg.plain {
            ui.horizontal_wrapped(|ui| {
                ui.radio_value(&mut self.cfg.plain, false, tr("Process the stack"));
                ui.radio_value(&mut self.cfg.plain, true, tr("Save the plain stacks only"));
            });
        }
        let plain = self.cfg.plain;
        if !self.show.simple || plain {
            ui.weak(if plain {
                tr("Only the calibrated, stacked data is saved, linear, for Siril or PixInsight; with filters, each filter's stack on its own (aligned to each other).")
            } else {
                tr("These steps run in this order, on the result at once. Start saves with them; Save result… saves again.")
            });
        }
        // Mono / filter data: what does not apply is hidden (never while in use).
        let telescope = self.shown_grey || !self.light_filters().0.is_empty();
        if telescope {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(if self.show_all { tr("Mono / filter data: all settings shown.") } else { tr("Mono / filter data: colour and landscape settings that do not apply are hidden.") }).weak().size(12.0));
                let t = if self.show_all { tr("Hide what does not apply") } else { tr("Show all") };
                if ui.small_button(t).clicked() {
                    self.show_all = !self.show_all;
                }
            });
        }
        let mono = self.mono_data();
        let simple = self.show.simple;
        let combines = self.combines();
        // One mono filter gives a grey image: colour calibration and colour noise do nothing.
        let grey = mono && !combines;
        let have = self.light_filters().0;
        let auto: Vec<(Filter, f32)> = self.chan_small.as_ref().map(|a| a.channels.iter().map(|c| c.filter).zip(a.auto_factors(self.cfg.combine.even)).collect()).unwrap_or_default();
        let advanced = self.show.advanced();
        let mut changed: Option<&'static str> = None;
        let mut comb_changed = false;
        if !plain {
        let c = &mut self.cfg;
        let mut ch = |r: egui::Response, n: &'static str| {
            if r.changed() {
                changed = Some(n);
            }
        };
        if !simple {
            ch(ui.checkbox(&mut c.bg_extraction.0, tr("Background extraction")), "Background extraction");
            if c.bg_extraction.0 {
                let mut pc = c.bg_strength * 100.0;
                let r = super::dflt(ui.add(egui::Slider::new(&mut pc, 0.0..=100.0).step_by(5.0).suffix(" %").text(tr("Strength"))), &mut pc, 100.0).on_hover_text(tr("How much of the gradient found is taken out: lower when a large nebula or galaxy gets darkened around (the model took part of it for background)"));
                if r.changed() {
                    c.bg_strength = pc / 100.0;
                }
                ch(r, "Background extraction");
            }
            if combines && c.bg_extraction.0 {
                ui.weak(tr("On each filter's stack, before they are combined."));
            }
            if c.bg_extraction.0 {
                // RBF for frames that are all sky; landscapes keep the polynomial.
                // RBF for frames that are all sky (no sky region drawn counts as all sky).
                let rbf_ok = matches!(c.sky.mode, SkyMode::All | SkyMode::None);
                if rbf_ok {
                    egui::Grid::new("bgm").num_columns(2).show(ui, |ui| {
                        combo(ui, tr("Model"), &mut c.bg_model, BgModel::ALL, |v| v.name());
                    });
                }
                ch(ui.checkbox(&mut c.bg_fisheye, tr("Fisheye: inside the image circle only")).on_hover_text(tr("For a circular fisheye: the model is measured inside the lit image circle only (found automatically) and the dark outside is left alone, so the black corners do not bend it")), "Background extraction");
                if rbf_ok && c.bg_model == BgModel::Rbf {
                    ch(super::dflt(ui.add(egui::Slider::new(&mut c.bg_samples, 8..=40).text(tr("Samples per line"))), &mut c.bg_samples, StackConfig::default().bg_samples).on_hover_text(tr("Sample boxes along the long side: more follow smaller changes of the background")), "Background extraction");
                    ch(super::dflt(ui.add(egui::Slider::new(&mut c.bg_tolerance, 0.25..=4.0).logarithmic(true).text(tr("Grid tolerance"))), &mut c.bg_tolerance, StackConfig::default().bg_tolerance).on_hover_text(tr("How far a sample may stand out from its neighbours before it is taken for an object (galaxy, nebula, Milky Way) and left out, with its surroundings. Higher keeps more samples; lower if objects get darkened around")), "Background extraction");
                    if ui.checkbox(&mut self.show_samples, tr("Show the samples")).on_hover_text(tr("On the result: green = used, red = left out")).changed() && self.show_samples {
                        self.view = ViewKind::Result;
                    }
                    if self.show_samples {
                        if self.post.as_ref().is_none_or(|p| p.samples.is_empty()) {
                            ui.weak(tr("No samples to show yet: run Quick preview or Start."));
                        } else if combines {
                            ui.weak(tr("The samples of the reference filter (Hα, else L); each filter gets its own."));
                        }
                    }
                    ch(super::dflt(ui.add(egui::Slider::new(&mut c.bg_smooth, 0.0..=1.0).step_by(0.05).text(tr("Smoothing"))), &mut c.bg_smooth, StackConfig::default().bg_smooth).on_hover_text(tr("0 = the surface goes close to every sample, 1 = very smooth")), "Background extraction");
                } else {
                    ch(super::dflt(ui.add(egui::Slider::new(&mut c.bg_extraction.1, 1..=4).text(tr("Degree"))), &mut c.bg_extraction.1, StackConfig::default().bg_extraction.1), "Background extraction");
                    if !rbf_ok {
                        ui.weak(tr("RBF is offered for All sky (deep sky); landscapes use the polynomial."));
                    }
                }
            }
        }
        if combines {
            ui.label(egui::RichText::new(tr("Combine the filters")).strong());
            let (ch_, picked) = super::combine::controls(ui, &mut c.combine, &have, &auto, advanced, "stack");
            if picked {
                // Colour calibration makes the background grey and stars white: right
                // for RGB, it fights a narrowband palette.
                c.color_calibration = super::combine::broadband(&c.combine.code);
            }
            comb_changed = ch_;
        }
        if !simple && !grey {
            ch(ui.checkbox(&mut c.color_calibration, tr("Color calibration")), "Color calibration");
            if c.color_calibration {
                egui::Grid::new("calm").num_columns(2).show(ui, |ui| {
                    combo(ui, tr("Mode"), &mut c.color_cal, ColorCal::ALL, |v| v.name());
                });
                if c.color_cal == ColorCal::Manual {
                    ui.horizontal_wrapped(|ui| {
                        for (white, label, tip) in [
                            (false, tr("▭ Background area"), tr("Drag a rectangle on the result over empty sky: it becomes neutral grey")),
                            (true, tr("▭ White reference"), tr("Drag a rectangle over what should be white on average: a field of stars, a galaxy, a sun-like star")),
                        ] {
                            let set = if white { c.manual_cal.white.is_some() } else { c.manual_cal.background.is_some() };
                            if ui.selectable_label(self.cal_pick == Some(white), format!("{label}{}", if set { " ✔" } else { "" })).on_hover_text(tip).clicked() {
                                self.cal_pick = if self.cal_pick == Some(white) { None } else { Some(white) };
                                self.cal_drag = None;
                                self.view = ViewKind::Result;
                            }
                            if set && ui.small_button("✕").on_hover_text(tr("Remove this area")).clicked() {
                                if white { c.manual_cal.white = None } else { c.manual_cal.background = None }
                            }
                        }
                    });
                    ch(super::dflt(ui.add(egui::Slider::new(&mut c.manual_cal.temperature, -1.0..=1.0).step_by(0.01).text(tr("Temperature"))), &mut c.manual_cal.temperature, StackConfig::default().manual_cal.temperature), "Color calibration");
                    ch(super::dflt(ui.add(egui::Slider::new(&mut c.manual_cal.tint, -1.0..=1.0).step_by(0.01).text(tr("Tint"))), &mut c.manual_cal.tint, StackConfig::default().manual_cal.tint), "Color calibration");
                }
            }
            ch(ui.checkbox(&mut c.color_noise.0, tr("Reduce colour noise")), "Reduce colour noise");
            if c.color_noise.0 {
                ch(super::dflt(ui.add(egui::Slider::new(&mut c.color_noise.1, 5.0..=100.0).step_by(5.0).text(tr("Strength"))), &mut c.color_noise.1, StackConfig::default().color_noise.1), "Reduce colour noise");
            }
        }
        let before = c.light_pollution.filter;
        // A landscape tool (background extraction does it for deep sky): shown while in use.
        if !mono || c.light_pollution.filter != Pollution::Off {
            let lp_label = tr("Light pollution");
            egui::Grid::new("lp").num_columns(2).show(ui, |ui| {
                combo(ui, &lp_label, &mut c.light_pollution.filter, Pollution::ALL, |v| v.name());
            });
        }
        if before != c.light_pollution.filter {
            changed = Some("Reduce light pollution");
        }
        let mut ch = |r: egui::Response, n: &'static str| {
            if r.changed() {
                changed = Some(n);
            }
        };
        if c.light_pollution.filter != Pollution::Off {
            ch(super::dflt(ui.add(egui::Slider::new(&mut c.light_pollution.strength, 0.0..=100.0).step_by(1.0).text(tr("Strength"))), &mut c.light_pollution.strength, StackConfig::default().light_pollution.strength), "Reduce light pollution");
            if !simple {
                if c.light_pollution.filter == Pollution::DeepSky {
                    ch(super::dflt(ui.add(egui::Slider::new(&mut c.light_pollution.degree, 1..=4).text(tr("Degree (deep sky)"))), &mut c.light_pollution.degree, StackConfig::default().light_pollution.degree), "Reduce light pollution");
                } else {
                    ch(super::dflt(ui.add(egui::Slider::new(&mut c.light_pollution.tiles, 6..=48).text(tr("Tiles (uneven)"))), &mut c.light_pollution.tiles, StackConfig::default().light_pollution.tiles), "Reduce light pollution");
                    ch(ui.checkbox(&mut c.light_pollution.iaa, tr("I.A.A. (also the foreground)")), "Reduce light pollution");
                }
                ch(ui.checkbox(&mut self.show_bg, tr("Show removed background")), "Reduce light pollution");
            }
        }
        if !simple {
            ch(ui.checkbox(&mut c.enhance_stars.0, tr("Enhance star light")), "Enhance star light");
            if c.enhance_stars.0 {
                ch(super::dflt(ui.add(egui::Slider::new(&mut c.enhance_stars.1, 0.0..=100.0).step_by(1.0).text(tr("Strength"))), &mut c.enhance_stars.1, StackConfig::default().enhance_stars.1), "Enhance star light");
            }
        }
        ch(ui.checkbox(&mut c.auto_brightness, tr("Auto brightness")), "Auto brightness");
        // A linear file gets none of what follows (HDR, tone, colour space): greyed out then.
        let lin_file = c.saves_linear(if c.output.is_empty() { "stacked.tif" } else { &c.output });
        if lin_file {
            ui.label(egui::RichText::new(tr("The file will hold the linear data: High dynamic range, Tone and Color space below are not in it (they shape only a stretched file). Choose Stretched (for viewing) under Save to use them.")).color(Color32::from_rgb(230, 150, 30)).size(12.0));
        }
        ui.add_enabled_ui(!lin_file, |ui| {
        if !simple {
            if ui.checkbox(&mut c.hdr, tr("High dynamic range")).changed() {
                changed = Some("High dynamic range");
            }
        }
        let (t0, c0) = (c.tone, c.color_space);
        let tone_label = tr("Tone");
        egui::Grid::new("tone").num_columns(2).show(ui, |ui| {
            combo(ui, &tone_label, &mut c.tone, Tone::ALL, |v| v.name());
            if !grey && (!simple || c.color_space != ColorSpace::Srgb) {
                combo(ui, tr("Color space"), &mut c.color_space, ColorSpace::ALL, |v| v.name());
            }
        });
        if t0 != c.tone {
            changed = Some("Tone");
        }
        if c0 != c.color_space {
            changed = Some("Color space");
        }
        if c.tone == Tone::Stretch && !simple {
            if let Some(p) = &self.post {
                super::stitch::histogram(ui, &p.linear, Some((c.stretch.black, c.stretch.mid, c.stretch.white)));
            }
            ui.checkbox(&mut c.stretch.auto, tr("Automatic stretch"));
            let mut moved = false;
            moved |= super::dflt(ui.add(egui::Slider::new(&mut c.stretch.black, 0.0..=0.5).step_by(0.0005).text(tr("Black point"))), &mut c.stretch.black, StackConfig::default().stretch.black).changed();
            moved |= super::dflt(ui.add(egui::Slider::new(&mut c.stretch.mid, 0.0005..=0.9995).step_by(0.0005).text(tr("Midtones"))), &mut c.stretch.mid, StackConfig::default().stretch.mid).changed();
            moved |= super::dflt(ui.add(egui::Slider::new(&mut c.stretch.white, 0.5..=1.0).step_by(0.0005).text(tr("White point"))), &mut c.stretch.white, StackConfig::default().stretch.white).changed();
            if moved {
                c.stretch.auto = false; // moving a stretch slider: by hand from now on
                changed = Some("Tone");
            }
        }
        if matches!(c.tone, Tone::Asinh | Tone::Ghs) && !simple {
            if let Some(p) = &self.post {
                super::stitch::histogram(ui, &p.linear, None);
            }
            let mut moved = ui.checkbox(&mut c.stretch.auto, tr("Black point from the background")).on_hover_text(tr("Measured on the sky background; untick to set it by hand")).changed();
            if c.tone == Tone::Asinh {
                moved |= super::dflt(ui.add(egui::Slider::new(&mut c.stretch.asinh, 1.0..=10000.0).logarithmic(true).text(tr("Stretch factor"))), &mut c.stretch.asinh, StackConfig::default().stretch.asinh).on_hover_text(tr("1 = almost none, 10000 = very strong. Long deep-sky stacks with a faint background need several thousand")).changed();
            } else {
                moved |= super::dflt(ui.add(egui::Slider::new(&mut c.stretch.ghs_d, 0.0..=10.0).step_by(0.05).text(tr("Stretch ln(D+1)"))), &mut c.stretch.ghs_d, StackConfig::default().stretch.ghs_d).on_hover_text(tr("How strong the stretch is")).changed();
                moved |= super::dflt(ui.add(egui::Slider::new(&mut c.stretch.ghs_b, -5.0..=15.0).step_by(0.1).text(tr("Local intensity b"))), &mut c.stretch.ghs_b, StackConfig::default().stretch.ghs_b).on_hover_text(tr("Concentrates the stretch around the symmetry point: higher = narrower, more contrast there")).changed();
                if !c.stretch.auto {
                    moved |= super::dflt(ui.add(egui::Slider::new(&mut c.stretch.ghs_sp, 0.0..=1.0).logarithmic(true).smallest_positive(1e-4).text(tr("Symmetry point"))), &mut c.stretch.ghs_sp, StackConfig::default().stretch.ghs_sp).changed();
                }
            }
            if !c.stretch.auto {
                moved |= super::dflt(ui.add(egui::Slider::new(&mut c.stretch.black, 0.0..=0.5).logarithmic(true).smallest_positive(1e-5).text(tr("Black point"))), &mut c.stretch.black, StackConfig::default().stretch.black).changed();
            }
            if moved {
                changed = Some("Tone");
            }
        }
        });
        }
        if comb_changed {
            changed = Some("Combine the filters");
        }
        if let Some(n) = changed {
            self.post_note = n;
        }
        ui.label(egui::RichText::new(super::notes::note(self.post_note)).weak().size(12.5));
    }

    fn center(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal_wrapped(|ui| {
            for (k, l) in [(ViewKind::Base, group_name(1, self.show.simple)), (ViewKind::Result, tr("Result")), (ViewKind::Report, tr("Frame report"))] {
                if ui.selectable_label(self.view == k, l).clicked() {
                    self.view = k;
                    self.vstate.fit = true;
                }
            }
            if ui.button(tr("Fit")).on_hover_text("F").clicked() {
                self.vstate.fit = true;
            }
            // Linear data is dark: shown brightened, on the screen only.
            let linear = self.cfg.plain || self.cfg.saves_linear(&self.out_path());
            let bright = match self.view {
                ViewKind::Base if self.disp.is_some() => Some(&mut self.base_bright),
                ViewKind::Result if self.result.is_some() && linear => Some(&mut self.res_bright),
                _ => None,
            };
            if let Some(b) = bright {
                ui.separator();
                if ui.checkbox(b, tr("Brighten on the screen only")).on_hover_text(tr("Linear data looks dark until it is stretched. This brightens it here so you can judge it; the file stays as it is.")).changed() && self.view == ViewKind::Base {
                    self.base_bright_user = true;
                }
            }
        });
        let avail = ui.available_size();
        ui.allocate_ui(egui::vec2(avail.x, (avail.y - 60.0).max(100.0)), |ui| match self.view {
            ViewKind::Base => self.show_base(ui, ctx),
            ViewKind::Result => self.show_result(ui, ctx),
            ViewKind::Report => self.show_report(ui),
        });
        let col = if ui.visuals().dark_mode { Color32::from_rgb(255, 160, 128) } else { Color32::from_rgb(140, 0, 0) };
        if self.running {
            let p = self.progress.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let f = if p.total > 0.0 { (p.done / p.total) as f32 } else { 0.0 };
            super::progress_bar(ui, &p.msg, f, p.start);
        } else {
            egui::ScrollArea::vertical().id_salt("kstatus").show(ui, |ui| ui.colored_label(col, &self.status));
        }
    }

    fn show_base(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(disp) = self.disp.clone() else {
            super::logo::splash(ui, tr("Base frame preview: add light frames."));
            return;
        };
        ui.label(format!("{}: {}", if self.shown == self.base() { tr("Base frame") } else { tr("Preview") }, self.shown.as_deref().map(basename).unwrap_or_default()));
        if self.disp_tex.is_none() || self.base_tex_bright != Some(self.base_bright) {
            let shown = if self.base_bright { super::linear_shown(&disp) } else { (*disp).clone() };
            let img = if self.aux { shown.map(|c| [(3.0 * c[0].max(0.0).powf(0.7)).min(1.0), (3.0 * c[1].max(0.0).powf(0.7)).min(1.0), (3.0 * c[2].max(0.0).powf(0.7)).min(1.0)]) } else { shown };
            self.disp_tex = Some(texture(ctx, "base", &img));
            self.base_tex_bright = Some(self.base_bright);
        }
        // Overlay: hatching over everything that is not sky.
        let (mh, mw) = self.mask_size();
        let sky = &self.cfg.sky;
        let okey = format!("{:?}{:?}{}{}{}{}", sky.mode, sky.line, sky.gradient, sky.feather, hash_str(&format!("{:?}", sky.mask.v)), mh);
        if self.overlay_tex.as_ref().is_none_or(|(k, _)| *k != okey) {
            let wgt = if sky.mode == SkyMode::IrregularMask && (sky.mask.h, sky.mask.w) == (mh, mw) && sky.mask.any() {
                mask_weight(&sky.mask, sky.feather)
            } else if matches!(sky.mode, SkyMode::BoundaryLine | SkyMode::Gradient) {
                sky_weight(sky, mh, mw)
            } else if sky.mode == SkyMode::IrregularMask {
                Gray::new(mh, mw)
            } else {
                Gray::filled(mh, mw, 1.0)
            };
            let mut rgba = Vec::with_capacity(mh * mw * 4);
            for r in 0..mh {
                for cc in 0..mw {
                    let w = wgt.at(r, cc);
                    let hatch = w < 0.999 && (r + cc) % (if w > 0.0 { 18 } else { 9 }) < 2;
                    rgba.extend_from_slice(&if hatch { [204, 217, 255, 140] } else { [0, 0, 0, 0] });
                }
            }
            let t = ctx.load_texture("overlay", egui::ColorImage::from_rgba_unmultiplied([mw, mh], &rgba), egui::TextureOptions::NEAREST);
            self.overlay_tex = Some((okey, t));
        }
        let (w, h) = (disp.w as f64, disp.h as f64);
        let (bt, ot) = (self.disp_tex.clone().unwrap(), self.overlay_tex.as_ref().unwrap().1.clone());
        let b = [0.5, w + 0.5, 0.5, h + 0.5];
        let mode = self.cfg.sky.mode;
        let drawing = matches!(mode, SkyMode::BoundaryLine | SkyMode::Gradient | SkyMode::IrregularMask);
        // Irregular mask: the mouse wheel sets the brush size (instead of zooming).
        if mode == SkyMode::IrregularMask && ui.rect_contains_pointer(ui.available_rect_before_wrap()) {
            let dy = ui.input(|i| i.smooth_scroll_delta.y);
            if dy != 0.0 {
                self.brush = (self.brush * 1.15f64.powf((dy / 50.0) as f64)).clamp(0.5, 30.0);
                ui.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
            }
        }
        let s = image_view(ui, &mut self.vstate, (w, h), &[(&bt, b), (&ot, b)], !drawing);
        let p = ui.painter().with_clip_rect(s.rect);
        let to_uv = |pos: Pos2| { let (x, y) = s.to_image(pos); ((x - 0.5) / w, (y - 0.5) / h) };
        if let Some((u1, v1, u2, v2)) = self.cfg.sky.line {
            if (u2 - u1).abs() >= 0.02 && matches!(mode, SkyMode::BoundaryLine | SkyMode::Gradient) {
                let vat = |u: f64| v1 + (u - u1) * (v2 - v1) / (u2 - u1);
                let offs: &[f64] = if mode == SkyMode::Gradient { &[0.0, self.cfg.sky.gradient] } else { &[0.0] };
                for dv in offs {
                    p.line_segment([s.to_screen(0.5, (vat(0.0) + dv) * h + 0.5), s.to_screen(w + 0.5, (vat(1.0) + dv) * h + 0.5)], Stroke::new(2.0, super::mark(super::Mark::Horizon)));
                }
            }
        }
        if let Some(pos) = s.resp.hover_pos() {
            if mode == SkyMode::IrregularMask {
                p.circle_stroke(pos, (self.brush / 100.0 * w) as f32 * s.zoom, Stroke::new(1.5, Color32::LIGHT_BLUE));
            }
            let (u, v) = to_uv(pos);
            let (pd, sd) = ui.input(|i| (i.pointer.primary_down(), i.pointer.secondary_down()));
            match mode {
                SkyMode::BoundaryLine | SkyMode::Gradient => {
                    if s.resp.drag_started_by(egui::PointerButton::Primary) {
                        self.cfg.sky.line = Some((u, v, u, v));
                    } else if s.resp.dragged_by(egui::PointerButton::Primary) {
                        if let Some(l) = &mut self.cfg.sky.line {
                            (l.2, l.3) = (u, v);
                        }
                    }
                }
                SkyMode::IrregularMask if (pd || sd) && s.resp.is_pointer_button_down_on() => {
                    if (self.cfg.sky.mask.h, self.cfg.sky.mask.w) != (mh, mw) {
                        self.cfg.sky.mask = Bits::new(mh, mw);
                    }
                    let (cx, cy) = (u * mw as f64, v * mh as f64);
                    let rr = self.brush / 100.0 * mw as f64;
                    let m = &mut self.cfg.sky.mask;
                    for r in ((cy - rr).floor().max(0.0) as usize)..((cy + rr).ceil() as usize).min(mh) {
                        for cc in ((cx - rr).floor().max(0.0) as usize)..((cx + rr).ceil() as usize).min(mw) {
                            if (cc as f64 + 0.5 - cx).powi(2) + (r as f64 + 0.5 - cy).powi(2) <= rr * rr {
                                m.set(r, cc, pd);
                            }
                        }
                    }
                }
                SkyMode::None if s.resp.clicked() && self.setting == Some(2) => self.status = tr("Choose a sky region mode (Sky region) to draw on the preview.").into(),
                _ => {}
            }
        }
        if self.show_stars {
            if let (Some(r), Some(sh)) = (&self.result, &self.shown) {
                if let Some(fi) = r.report.iter().find(|f| &f.path == sh) {
                    let (rh, rw) = (r.image.h as f64, r.image.w as f64);
                    for st in &fi.detected {
                        p.circle_stroke(s.to_screen((st.x - 0.5) * w / rw + 0.5, (st.y - 0.5) * h / rh + 0.5), 6.0, Stroke::new(1.2, super::mark_a(super::Mark::Keypoints, 220)));
                    }
                }
            }
        }
        let _ = (self.aux, ());
        if ui.ctx().input(|i| i.pointer.any_released()) {
            // nothing: strokes end on release
        }
    }

    fn show_result(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(r) = &self.result else {
            super::logo::splash(ui, tr("Result: press Quick preview or Start."));
            return;
        };
        let showing_bg = self.show_bg && self.post.as_ref().is_some_and(|p| p.background.is_some());
        ui.label(format!("{}{}: {}", if showing_bg { tr("Removed background") } else { tr("Result") }, if r.preview { tr(" (quick preview)") } else { "" }, r.saved.last().map(|s| basename(s)).unwrap_or_else(|| tr("not saved").into())));
        let plain = self.cfg.plain;
        let lin_file = plain || self.cfg.saves_linear(&self.out_path());
        if !showing_bg {
            let t = match (lin_file, self.res_bright) {
                (false, _) => tr("Shown as it will be saved: the stretched picture."),
                (true, true) => tr("The file will hold the linear data (unstretched, dark in ordinary viewers). Shown brightened for the screen only."),
                (true, false) => tr("The file will hold the linear data. Shown as dark as an ordinary viewer shows it."),
            };
            ui.label(egui::RichText::new(t).weak().size(12.0));
        }
        let key = self.post_key ^ (showing_bg as u64) ^ ((lin_file as u64) << 7) ^ ((self.res_bright as u64) << 8);
        if self.res_tex.as_ref().is_none_or(|(k, _)| *k != key) {
            let linear = |img: &Img| if self.res_bright { super::linear_shown(img) } else { img.clone() };
            let img = match (&self.post, &self.raw_small) {
                (Some(p), _) if showing_bg => p.background.clone().unwrap(),
                // Plain stacks: the stack itself (of filters: their combination, each is saved on its own).
                (_, Some((raw, _, _))) if plain && r.channels.is_none() => linear(raw),
                (Some(p), _) if lin_file => linear(&p.linear),
                (Some(p), _) => p.image.clone(),
                (None, _) => r.image.clone(),
            };
            self.res_tex = Some((key, texture(ctx, "result", &img)));
        }
        let t = self.res_tex.as_ref().unwrap().1.clone();
        let (w, h) = (r.image.w as f64, r.image.h as f64);
        let s = image_view(ui, &mut self.vstate, (w, h), &[(&t, [0.5, w + 0.5, 0.5, h + 0.5])], self.cal_pick.is_none());
        // The RBF background samples: green used, red left out.
        if self.show_samples {
            if let Some(p) = &self.post {
                let painter = ui.painter().with_clip_rect(s.rect);
                for &(x, y, used) in &p.samples {
                    let at = s.to_screen(x as f64 * w + 0.5, y as f64 * h + 0.5);
                    let col = if used { Color32::from_rgb(60, 220, 90) } else { Color32::from_rgb(240, 70, 60) };
                    painter.rect_stroke(egui::Rect::from_center_size(at, egui::vec2(7.0, 7.0)), 0.0, Stroke::new(1.5, col), egui::StrokeKind::Middle);
                }
            }
        }
        // Manual colour calibration: its areas, and drawing a new one.
        let c = &self.cfg;
        if !(c.color_calibration && c.color_cal == ColorCal::Manual) {
            self.cal_pick = None;
            return;
        }
        let p = ui.painter().with_clip_rect(s.rect);
        let to_screen = |r: [f64; 4]| egui::Rect::from_two_pos(s.to_screen(r[0] * w + 0.5, r[1] * h + 0.5), s.to_screen(r[2] * w + 0.5, r[3] * h + 0.5));
        for (r, col, label) in [(c.manual_cal.background, Color32::from_rgb(80, 200, 255), tr("background")), (c.manual_cal.white, Color32::from_rgb(255, 220, 60), tr("white"))] {
            if let Some(r) = r {
                let rr = to_screen(r);
                p.rect_stroke(rr, 0.0, Stroke::new(2.0, col), egui::StrokeKind::Middle);
                p.text(rr.left_top() + egui::vec2(4.0, 2.0), egui::Align2::LEFT_TOP, label, egui::FontId::proportional(14.0), col);
            }
        }
        let Some(white) = self.cal_pick else { return };
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        let frac = |pos: Pos2| {
            let (x, y) = s.to_image(pos);
            (((x - 0.5) / w).clamp(0.0, 1.0), ((y - 0.5) / h).clamp(0.0, 1.0))
        };
        if s.resp.drag_started_by(egui::PointerButton::Primary) {
            self.cal_drag = s.resp.interact_pointer_pos().map(frac);
        }
        if let (Some(a), Some(pos)) = (self.cal_drag, s.resp.interact_pointer_pos()) {
            let b = frac(pos);
            let r = [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)];
            p.rect_stroke(to_screen(r), 0.0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Middle);
            if s.resp.drag_stopped() {
                self.cal_drag = None;
                if (r[2] - r[0]) * w >= 3.0 && (r[3] - r[1]) * h >= 3.0 {
                    if white { self.cfg.manual_cal.white = Some(r) } else { self.cfg.manual_cal.background = Some(r) }
                    self.cal_pick = None;
                    self.status = if white { tr("White reference set: the colours are calibrated so that it averages to white.") } else { tr("Background area set: it becomes neutral grey.") }.into();
                }
            }
        }
    }

    fn show_report(&mut self, ui: &mut egui::Ui) {
        // A shared handle: the report is read without copying the images.
        let Some(r) = self.result.clone() else {
            ui.weak(tr("No report yet: press Quick preview or Start."));
            return;
        };
        ui.label(tr("Frame report – click a frame (chart or table) to exclude / include it in the next run"));
        // Chart: every measure ÷ its median over the frames used; left-out frames shaded.
        // Frames left out of a quick preview were not measured: they are only counted.
        let shown: Vec<FrameInfo> = r.report.iter().filter(|f| f.status != Status::Skipped).cloned().collect();
        let skipped = r.report.len() - shown.len();
        let infos = &shown;
        // Not measured (excluded by you, or not loadable): no points in the chart.
        let measured = |f: &FrameInfo| !(matches!(f.status, Status::Excluded | Status::Skipped) || (f.status == Status::Failed && f.stars == 0));
        let n = infos.len().max(1);
        let (resp, p) = ui.allocate_painter(egui::vec2(ui.available_width(), (ui.available_height() * 0.34).max(120.0)), egui::Sense::click());
        let rect = resp.rect;
        p.rect_filled(rect, 2.0, ui.visuals().extreme_bg_color);
        let xat = |k: usize| rect.left() + (k as f32 + 0.5) / n as f32 * rect.width();
        let yat = |v: f64| rect.bottom() - (v.clamp(0.0, 2.5) / 2.6) as f32 * rect.height();
        for (k, fi) in infos.iter().enumerate() {
            let shade = match fi.status {
                Status::Rejected | Status::Failed => Some(Color32::from_rgba_unmultiplied(220, 50, 50, 50)),
                Status::Excluded | Status::Skipped => Some(Color32::from_rgba_unmultiplied(128, 128, 128, 50)),
                Status::Base => Some(Color32::from_rgba_unmultiplied(70, 110, 230, 50)),
                _ if self.cfg.excluded.contains(&fi.path) => Some(Color32::from_rgba_unmultiplied(128, 128, 128, 50)),
                _ => None,
            };
            if let Some(c) = shade {
                let x0 = rect.left() + k as f32 / n as f32 * rect.width();
                p.rect_filled(egui::Rect::from_min_max(Pos2::new(x0, rect.top()), Pos2::new(x0 + rect.width() / n as f32, rect.bottom())), 0.0, c);
            }
        }
        p.line_segment([Pos2::new(rect.left(), yat(1.0)), Pos2::new(rect.right(), yat(1.0))], Stroke::new(1.0, Color32::GRAY));
        let series: [(&str, fn(&FrameInfo) -> f64, Color32); 6] = [
            (tr("stars"), |f| f.stars as f64, Color32::from_rgb(30, 144, 255)),
            ("FWHM", |f| f.fwhm, Color32::from_rgb(255, 165, 0)),
            (tr("elongation"), |f| f.elong, Color32::from_rgb(147, 112, 219)),
            (tr("light"), |f| f.light, Color32::GOLD),
            (tr("sky level"), |f| f.background, Color32::GRAY),
            (tr("align error"), |f| if f.status == Status::Base { f64::NAN } else { f.err }, Color32::from_rgb(255, 99, 71)),
        ];
        let mut lx = rect.left() + 6.0;
        for (label, get, col) in series {
            let ok: Vec<f64> = infos.iter().filter(|f| f.used()).map(get).filter(|v| v.is_finite() && *v > 0.0).collect();
            if ok.is_empty() {
                continue;
            }
            let m = crate::image::median_f64(ok);
            if m <= 0.0 {
                continue;
            }
            let pts: Vec<Pos2> = infos.iter().enumerate().filter(|(_, f)| measured(f)).filter_map(|(k, f)| { let v = get(f); v.is_finite().then(|| Pos2::new(xat(k), yat(v / m))) }).collect();
            p.line(pts.clone(), Stroke::new(1.5, col));
            for q in pts {
                p.circle_filled(q, 3.0, col);
            }
            let g = p.text(Pos2::new(lx, rect.top() + 4.0), egui::Align2::LEFT_TOP, label, egui::FontId::proportional(11.0), col);
            lx = g.right() + 10.0;
        }
        if resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let k = (((pos.x - rect.left()) / rect.width()) * n as f32).floor() as usize;
                if let Some(fi) = infos.get(k) {
                    let path = fi.path.clone();
                    self.toggle_exclude(&path);
                }
            }
        }
        let text = report_text_with(infos, [tr("frame"), tr("stars"), "FWHM", tr("elong"), tr("sky"), tr("light"), tr("align"), tr("status")], &|st| tr(st.name()).to_string(), &super::engine_text::tr_msg);
        let lines: Vec<&str> = text.lines().collect();
        egui::ScrollArea::vertical().id_salt("rep").show(ui, |ui| {
            ui.monospace(lines[0]);
            for (k, fi) in infos.iter().enumerate() {
                let col = match fi.status {
                    Status::Base => Color32::from_rgb(80, 120, 230),
                    Status::Used if !self.cfg.excluded.contains(&fi.path) => Color32::from_rgb(0, 150, 40),
                    Status::Rejected | Status::Failed => Color32::from_rgb(200, 40, 40),
                    _ => Color32::GRAY,
                };
                let mut t = lines[k + 1].to_string();
                let excl = self.cfg.excluded.contains(&fi.path);
                if excl && fi.status != Status::Excluded {
                    t += tr("  → excluded next run");
                } else if !excl && fi.status == Status::Excluded {
                    t += tr("  → included next run");
                }
                if ui.add(egui::Label::new(egui::RichText::new(t).monospace().color(col)).sense(egui::Sense::click())).clicked() {
                    let path = fi.path.clone();
                    self.toggle_exclude(&path);
                }
            }
            if skipped > 0 {
                ui.weak(crate::trf!("{} more light frames were not in the quick preview (it uses up to {}).", skipped, PREVIEW_FRAMES));
            }
            ui.add_space(8.0);
            ui.label(tr("Process log (time per step; technical, in English):"));
            for l in &r.log {
                ui.monospace(l);
            }
        });
    }
}

/// Hooks for the headless window tests (tests/gui.rs).
#[doc(hidden)]
impl StackTab {
    pub fn t_report(&self) -> Option<&super::JobReport> {
        self.report.as_ref()
    }
    /// Show the Result view, linear data brightened or not.
    pub fn t_show_result(&mut self, bright: bool) {
        (self.res_bright, self.view) = (bright, ViewKind::Result);
    }
    pub fn t_status(&self) -> &str {
        &self.status
    }
    pub fn t_add(&mut self, group: usize, ps: Vec<String>) {
        self.group = group;
        self.setting = None;
        self.add(ps);
    }
    pub fn t_clear(&mut self, group: usize) {
        self.files[group].clear();
    }
    pub fn t_cfg(&mut self) -> &mut StackConfig {
        &mut self.cfg
    }
    pub fn t_files(&self) -> &[Vec<String>; 7] {
        &self.files
    }
    pub fn t_run(&mut self, preview: bool) {
        self.run(preview);
    }
    pub fn t_result(&self) -> Option<&StackResult> {
        self.result.as_deref()
    }
    pub fn t_set_show_samples(&mut self, on: bool) {
        self.show_samples = on;
    }
    /// The RBF background samples on show (x, y fractions, used).
    pub fn t_samples(&self) -> Vec<(f32, f32, bool)> {
        self.post.as_ref().map(|p| p.samples.clone()).unwrap_or_default()
    }
    pub fn t_post_ready(&self) -> bool {
        self.post.is_some() && !self.post_busy
    }
    pub fn t_exclude(&mut self, p: &str) {
        self.toggle_exclude(p);
    }
    pub fn t_shown(&self) -> Option<&str> {
        self.shown.as_deref()
    }
    pub fn t_base(&self) -> Option<String> {
        self.base()
    }
    pub fn t_brush(&self) -> f64 {
        self.brush
    }
}

/// What each normalisation does (the same words in the menu and under it).
fn normalize_tip(n: Normalize) -> &'static str {
    match n {
        Normalize::Off => tr("The frames are stacked as they are."),
        Normalize::Additive => tr("Each frame's sky is shifted to the base frame's level: for a background that changes (light pollution, the Moon, twilight) while the exposure stays the same."),
        Normalize::Multiplicative => tr("Each frame is scaled to the base frame's sky level: for frames of other exposures or nights (a thin cloud, other ISO) that otherwise leave rectangular borders. As the former “Unify exposure”."),
        Normalize::AdditiveScaling => tr("Shifted to the base frame's level and scaled to its spread, as Siril's default for stacking with rejection: the sigma clipping then compares like with like."),
    }
}

/// The settings the live post-processing depends on.
fn fingerprint_of(c: &StackConfig, combined: bool, width: Option<usize>) -> u64 {
    hash_str(&format!("{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{}{:?}{:?}{:?}{:?}", c.bg_model, c.bg_samples, c.bg_smooth, c.bg_tolerance, c.color_cal, c.manual_cal.temperature, c.manual_cal.tint, c.manual_cal.background, c.manual_cal.white, c.bg_extraction, c.color_calibration, c.color_noise, c.light_pollution, c.enhance_stars, c.auto_brightness, c.hdr, c.tone.name(), c.stretch, c.color_space, c.sky.mode, width))
        ^ hash_str(&format!("{:?}{}{}{}{}", c.combine, c.plain, combined, c.bg_strength, c.bg_fisheye))
}

/// The file a run's result is in: the combined image of filters (with plain
/// stacks: the reference filter's), or the one file saved.
fn result_file(r: &StackResult, plain: bool) -> Option<String> {
    if r.channels.is_some() {
        if plain { r.saved.first().cloned() } else { r.saved.last().cloned() }
    } else if r.saved.len() == 1 {
        Some(r.saved[0].clone())
    } else {
        None
    }
}

