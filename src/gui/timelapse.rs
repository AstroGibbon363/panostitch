//! The "Timelapse" tab: a video from a sequence of frames, with a slow zoom
//! or a slider-like move across the frame if wanted. The frames are listed and
//! previewed; the look is set for the whole frame, the sky and the foreground
//! (through a brush mask) and shown on the selected frame; the video is made
//! in the background (src/timelapse.rs).
//!
//! The middle shows either the selected frame (to set the look, paint the mask
//! and try the clean-up) or the video as it will be, playing. Under it runs a
//! strip of all frames with their brightness: click to go there, cut off the
//! start and end, leave single frames out.

use crate::gui::i18n::tr;
use super::dialogs::{self, Picked};
use super::engine_text::tr_msg;
use super::finish::{colour_controls, light_controls, section, temperature_controls};
use super::mask::MaskEditor;
use super::playback::Player;
use super::sections::{self, Sec};
use super::{image_view, texture, JobReport, View};
use crate::finish::{self, FinishParams, Local};
use crate::image::Img;
use crate::io::{self, basename};
use crate::timelapse::temporal::Temporal;
use crate::timelapse::{self as tl, Aspect, Deflicker, Format, Pan, Resolution, Settings};
use egui::{Color32, Stroke};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Where a look applies.
const TARGETS: [&str; 6] = ["Whole frame", "Sky", "Foreground", "Mask 3", "Mask 4", "Mask 5"]; // tr
/// Longest side of the frame preview.
const PREVIEW_EDGE: usize = 1600;

/// What a file dialog was opened for.
#[derive(Clone, Copy, PartialEq)]
enum Dlg {
    AddFrames,
    VideoFile,
    OpenProject,
    SaveProject,
}

/// The selected frame: a preview copy, and the width of the frame as loaded.
struct Frame {
    path: String,
    decoder: io::RawDecoder,
    img: Arc<Img>,
    loaded_w: usize,
}

/// What the look preview was made from.
#[derive(Clone, PartialEq)]
struct LookKey {
    path: String,
    decoder: io::RawDecoder,
    look: FinishParams,
    local: Option<Local>,
    base: Option<FinishParams>,
    /// On the cleaned-up frame.
    clean: Option<CleanKey>,
}

/// What the cleaned-up frame was made from.
#[derive(Clone, PartialEq)]
struct CleanKey {
    path: String,
    decoder: io::RawDecoder,
    temporal: Temporal,
    mask: u64,
    /// The frames in the video (their number and names), as one number.
    frames: u64,
}

/// What the middle shows.
#[derive(Clone, Copy, PartialEq)]
enum Shows {
    Frame,
    Video,
}

impl LookKey {
    /// Nothing to apply: the frame is shown as it is.
    fn plain(&self) -> bool {
        self.look == FinishParams::default() && self.local.is_none() && self.base.is_none() && self.clean.is_none()
    }
}

enum Msg {
    /// The picture, the width of the frame as loaded, and a circular fisheye's image circle in it.
    Frame(String, io::RawDecoder, Result<(Img, usize, bool), String>),
    Clean(Box<CleanKey>, Result<(Img, usize), String>),
    Look(Box<LookKey>, Result<Img, String>),
    Done(Result<tl::Done, String>, f64),
}

#[derive(Clone, Default)]
struct Progress {
    msg: String,
    done: f64,
    total: f64,
    start: Option<Instant>,
}

pub struct TimelapseTab {
    /// Which controls are shown (night / day, simple / full); set by the window.
    pub show: super::Show,
    /// "Show" was clicked on the line of hidden night settings: the window switches to Night.
    pub want_night: bool,
    /// The Post-processing tab's settings while it has an image (set by the window).
    pub finish_look: Option<FinishParams>,
    s: Settings,
    selected: Option<usize>,
    path_edit: String,
    dialog: Option<(Receiver<Picked>, Dlg)>,
    /// The project file open or last saved, and what it held then.
    project: Option<String>,
    saved_fp: Option<u64>,
    /// Whose name the video's is.
    name: super::savebox::FileName,
    status: String,
    use_finish: bool,
    target: usize,
    /// How many of masks 3 … 5 were added with ✚ Mask (used ones are shown anyway).
    extra_masks: usize,
    mask: MaskEditor,
    show_look: bool,
    // The selected frame and its look.
    shown: Option<Frame>,
    tex: Option<egui::TextureHandle>,
    look_tex: Option<(LookKey, egui::TextureHandle)>,
    look_busy: bool,
    loading: Option<String>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    view: View,
    // The clean-up tried on the selected frame.
    show_clean: bool,
    clean: Option<(CleanKey, Arc<Img>)>,
    clean_busy: bool,
    clean_failed: Option<CleanKey>,
    // The video as it will be, playing.
    shows: Shows,
    player: Player,
    video_view: View,
    /// The frames look like a circular fisheye's (a lit circle, dark corners).
    round: bool,
    /// Set the shape to 1:1 when the first frame turns out to be one.
    guess_shape: bool,
    /// The tab is on show (set while drawing; its video pauses when it is not).
    visible: bool,
    /// The list scrolls to the selected frame once.
    scroll_to: bool,
    // Making the video.
    running: Option<Settings>,
    cancel: Arc<AtomicBool>,
    progress: Arc<Mutex<Progress>>,
    report: Option<JobReport>,
    ffmpeg: Option<Option<PathBuf>>,
    /// RAW decoders found on this computer (looked up once).
    decoders: Option<Vec<io::RawDecoder>>,
    /// Frames that are camera RAW, and those of them with a RawTherapee .pp3 file.
    raw_count: (usize, usize),
}

impl Default for TimelapseTab {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            show: Default::default(), want_night: false,
            finish_look: None,
            s: Settings::default(),
            selected: None,
            path_edit: String::new(),
            dialog: None,
            project: None,
            saved_fp: None,
            name: Default::default(),
            status: tr("Add the frames (left), set the look, then make the video (right).").into(),
            use_finish: false,
            target: 0,
            extra_masks: 0,
            mask: MaskEditor::new(true),
            show_look: true,
            shown: None,
            tex: None,
            look_tex: None,
            look_busy: false,
            loading: None,
            tx,
            rx,
            view: View::default(),
            show_clean: false,
            clean: None,
            clean_busy: false,
            clean_failed: None,
            shows: Shows::Frame,
            player: Player::default(),
            video_view: View::default(),
            round: false,
            guess_shape: false,
            visible: false,
            scroll_to: false,
            running: None,
            cancel: Arc::new(AtomicBool::new(false)),
            progress: Arc::new(Mutex::new(Progress::default())),
            report: None,
            ffmpeg: None,
            decoders: None,
            raw_count: (0, 0),
        }
    }
}

/// The name suggested for a video or a set of images.
fn names() -> [String; 1] {
    ["timelapse".to_string()]
}

/// Whether making the video would write over an older one: its file, or the first of its images.
fn taken(format: Format) -> impl Fn(&str) -> bool {
    move |p: &str| match format {
        Format::Sequence => std::path::Path::new(&format!("{}_0001.{}", std::path::Path::new(p).with_extension("").to_string_lossy(), io::ext_of(p))).exists(),
        _ => super::savebox::exists(p),
    }
}

fn hash_of(t: &impl std::hash::Hash) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

pub(super) fn panic_text() -> String {
    crate::trf!("internal error (details in {})", super::crash_log().display())
}

impl TimelapseTab {

    /// The photos look like night-sky photos (for the hint to switch to Night).
    pub fn looks_night(&self) -> bool {
        self.s.frames.iter().any(|p| io::is_astro(p))
    }
    pub fn frames(&self) -> usize {
        self.s.frames.len()
    }
    /// A video is being made.
    pub fn busy(&self) -> bool {
        self.running.is_some()
    }

    fn ffmpeg(&mut self) -> Option<PathBuf> {
        self.ffmpeg.get_or_insert_with(tl::find_ffmpeg).clone()
    }

    /// The settings as the video would be made now.
    fn settings(&self) -> Settings {
        let mut s = self.s.clone();
        s.local = self.mask.local.clone();
        s.base = if self.use_finish { self.finish_look.clone() } else { None };
        s
    }

    fn add(&mut self, mut ps: Vec<String>) {
        let known: std::collections::HashSet<String> = self.s.frames.iter().cloned().collect();
        ps.retain(|p| io::is_image(p) && !known.contains(p));
        let n = ps.len();
        self.guess_shape |= known.is_empty() && self.project.is_none();
        self.s.frames.extend(ps);
        self.s.frames.sort();
        if self.s.out.is_empty() {
            if let Some(d) = self.s.frames.first().and_then(|f| std::path::Path::new(f).parent()) {
                self.name.suggested();
                self.s.out = super::savebox::free_name(d, "timelapse", self.s.format.ext());
            }
        }
        if self.selected.is_none() && !self.s.frames.is_empty() {
            self.selected = Some(0);
            self.view.fit = true;
            self.video_view.fit = true;
        }
        self.status = crate::trf!("Added {} frame(s); {} in total.", n, self.s.frames.len());
        self.count_raw();
    }

    fn extras(&self) -> tl::ProjectExtras {
        let (fisheye, sky_radius, circle_edge) = self.mask.circle_state();
        tl::ProjectExtras { use_finish: self.use_finish, fisheye, sky_radius, circle_edge }
    }

    /// Everything a project keeps, as one number.
    fn fingerprint(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut s = self.s.clone();
        s.local = self.mask.local.clone();
        let text = tl::project_text(&s, &self.extras(), std::path::Path::new("/")).unwrap_or_default();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut h);
        h.finish()
    }

    /// Whether there are frames whose setup is not saved in a project.
    pub fn unsaved(&self) -> bool {
        !self.s.frames.is_empty() && self.saved_fp != Some(self.fingerprint())
    }

    fn ask_open_project(&mut self) {
        if self.running.is_some() {
            self.status = tr("Wait until the video is made.").into();
        } else if self.dialog.is_none() {
            self.dialog = Some((dialogs::pick_open(tr("Open project"), tr("Timelapse projects"), &[tl::PROJECT_EXT]), Dlg::OpenProject));
        }
    }

    /// Save the project: `quick` saves straight to the open project file, if there is one.
    pub fn ask_save_project(&mut self, quick: bool) {
        if quick {
            if let Some(p) = self.project.clone() {
                self.save_project(&p);
                return;
            }
        }
        if self.dialog.is_none() {
            let default = self.project.clone().unwrap_or_else(|| match self.s.frames.first() {
                Some(f) => std::path::Path::new(f).parent().unwrap_or(std::path::Path::new(".")).join(format!("timelapse{}", tl::PROJECT_EXT)).to_string_lossy().to_string(),
                None => format!("timelapse{}", tl::PROJECT_EXT),
            });
            self.dialog = Some((dialogs::pick_save(tr("Save timelapse project"), &default), Dlg::SaveProject));
        }
    }

    pub fn save_project(&mut self, path: &str) {
        self.status = match tl::save_project(path, &self.settings(), &self.extras()) {
            Ok(p) => {
                super::remember_project(&p);
                self.project = Some(p.clone());
                self.saved_fp = Some(self.fingerprint());
                crate::trf!("Saved project {}.", p)
            }
            Err(e) => crate::trf!("Error: {}", tr_msg(&e)),
        };
    }

    pub fn open_project(&mut self, path: &str) {
        if self.running.is_some() {
            self.status = tr("Wait until the video is made.").into();
            return;
        }
        match tl::open_project(path) {
            Ok(o) => {
                super::remember_project(path);
                let mut s = o.settings;
                let local = std::mem::take(&mut s.local);
                self.s = s;
                self.name.suggested();
                self.mask.set_local(local);
                self.mask.set_circle(o.extras.fisheye, o.extras.sky_radius, o.extras.circle_edge);
                self.use_finish = o.extras.use_finish;
                self.selected = (!self.s.frames.is_empty()).then_some(0);
                self.shown = None;
                self.tex = None;
                self.look_tex = None;
                self.report = None;
                self.clean = None;
                self.shows = Shows::Frame;
                self.guess_shape = false;
                self.count_raw();
                self.project = Some(path.to_string());
                self.saved_fp = Some(self.fingerprint());
                let miss = if o.missing.is_empty() {
                    String::new()
                } else {
                    let few: Vec<&str> = o.missing.iter().take(3).map(|m| m.as_str()).collect();
                    crate::trf!(" {} frame(s) not found: {}{}.", o.missing.len(), few.join(", "), if o.missing.len() > 3 { " …" } else { "" })
                };
                self.status = crate::trf!("Opened {}: {} frames.{}", basename(path), self.s.frames.len(), miss);
            }
            Err(e) => self.status = tr_msg(&e),
        }
    }

    /// Files dropped on the window.
    pub fn add_dropped(&mut self, ps: Vec<String>) {
        if self.running.is_some() {
            self.status = tr("Wait until the video is made, then drop the files again.").into();
        } else {
            self.add(ps);
        }
    }

    /// The settings remembered between sessions: deflicker, camera move, output
    /// and RAW reading; not the frames, the look or the mask.
    pub fn remembered(&self) -> String {
        let s = Settings { frames: Vec::new(), skip: Default::default(), out: String::new(), look: FinishParams::default(), local: Local::default(), base: None, ..self.s.clone() };
        tl::project_text(&s, &tl::ProjectExtras::default(), std::path::Path::new("/")).unwrap_or_default()
    }
    pub fn restore_remembered(&mut self, path: &std::path::Path) {
        if let Ok(o) = tl::open_project(&path.to_string_lossy()) {
            let s = o.settings;
            self.s = Settings { frames: std::mem::take(&mut self.s.frames), skip: std::mem::take(&mut self.s.skip), out: std::mem::take(&mut self.s.out), look: self.s.look.clone(), local: Local::default(), base: None, ..s };
        }
    }

    fn count_raw(&mut self) {
        let raw: Vec<&String> = self.s.frames.iter().filter(|f| io::is_raw(f)).collect();
        let pp3 = raw.iter().filter(|f| std::path::Path::new(&format!("{f}.pp3")).is_file()).count();
        self.raw_count = (raw.len(), pp3);
    }

    /// How RAW frames are decoded: built-in by default (fast), others when installed.
    fn decoder_ui(&mut self, ui: &mut egui::Ui) {
        let (raw, pp3) = self.raw_count;
        if raw == 0 {
            return;
        }
        let decs = self.decoders.get_or_insert_with(|| {
            let mut v = io::available_raw_decoders();
            v.push(io::RawDecoder::Auto);
            v
        });
        let name = |d: io::RawDecoder| match d {
            io::RawDecoder::Builtin => tr("built-in (fast)"),
            io::RawDecoder::Auto => tr("auto (RawTherapee where edited)"),
            d => d.name(),
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("RAW via"));
            egui::ComboBox::from_id_salt("tl_raw_via").selected_text(name(self.s.decoder)).show_ui(ui, |ui| {
                for &d in decs.iter() {
                    ui.selectable_value(&mut self.s.decoder, d, name(d));
                }
            })
            .response
            .on_hover_text(tr("How camera RAW frames are read. The built-in decoder is fast and treats every frame the same. RawTherapee applies the edits saved in its .pp3 files, but takes several seconds per frame."));
        });
        let honoured = matches!(self.s.decoder, io::RawDecoder::RawTherapee | io::RawDecoder::Auto);
        if pp3 > 0 && !honoured {
            let has_rt = decs.contains(&io::RawDecoder::RawTherapee);
            let how = if has_rt { tr("choose rawtherapee to apply them (several seconds per frame)") } else { tr("RawTherapee is not installed, so they are not applied") };
            ui.label(egui::RichText::new(crate::trf!("{} of {} RAW frames have RawTherapee edits (.pp3): {}.", pp3, raw, how)).weak().size(12.0));
        }
    }

    /// Take in what the background jobs sent (also while the tab is not on show).
    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        if let Some((rx, kind)) = &self.dialog {
            if let Ok(r) = rx.try_recv() {
                let kind = *kind;
                self.dialog = None;
                match (r, kind) {
                    (Picked::NoTool, _) => self.status = tr_msg(dialogs::NO_DIALOG),
                    (Picked::Files(f), Dlg::OpenProject) => {
                        if let Some(p) = f.first() {
                            self.open_project(p);
                        }
                    }
                    (Picked::Files(f), _) => self.add(f),
                    (Picked::Save(Some(p)), Dlg::SaveProject) => self.save_project(&p),
                    (Picked::Save(Some(p)), _) => {
                        self.name.picked(&self.s.out, &p);
                        self.s.out = p;
                    }
                    (Picked::Save(None), _) => {}
                }
            }
        }
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Frame(path, decoder, r) => {
                    if self.loading.as_deref() == Some(path.as_str()) {
                        self.loading = None;
                    }
                    match r {
                        Ok((img, loaded_w, round)) => {
                            self.round = round;
                            if std::mem::take(&mut self.guess_shape) && round && !matches!(self.s.aspect, Aspect::Frame | Aspect::Square) {
                                self.s.aspect = Aspect::Square;
                                self.status = tr("A circular fisheye: the video's shape is set to 1:1 square, so the whole sky stays in (Shape, on the right).").into();
                            }
                            // The same shape keeps the mask (tripod: the foreground stays put).
                            self.mask.fit(img.w, img.h);
                            let fit = self.shown.as_ref().is_none_or(|f| (f.img.w, f.img.h) != (img.w, img.h));
                            self.view.fit |= fit;
                            self.tex = Some(texture(ctx, "timelapse_frame", &img));
                            self.shown = Some(Frame { path, decoder, img: Arc::new(img), loaded_w });
                        }
                        Err(e) => self.status = crate::trf!("Cannot show {}: {}", basename(&path), tr_msg(&e)),
                    }
                }
                Msg::Clean(key, r) => {
                    self.clean_busy = false;
                    match r {
                        Ok((img, hot)) => {
                            self.status = if key.temporal.hot_pixels { crate::trf!("Clean-up shown on this frame; {} hot pixels taken out.", hot) } else { tr("Clean-up shown on this frame.").into() };
                            self.clean = Some((*key, Arc::new(img)));
                        }
                        Err(e) => {
                            self.clean_failed = Some(*key);
                            self.status = crate::trf!("Preview failed: {}", tr_msg(&e));
                        }
                    }
                }
                Msg::Look(key, r) => {
                    self.look_busy = false;
                    match r {
                        Ok(img) => self.look_tex = Some((*key, texture(ctx, "timelapse_look", &img))),
                        Err(e) => self.status = crate::trf!("Preview failed: {}", tr_msg(&e)),
                    }
                }
                Msg::Done(r, secs) => {
                    let s = self.running.take().unwrap_or_default();
                    self.report = Some(Self::report(&s, &r, secs));
                    self.status = match &r {
                        Ok(d) if d.files > 1 => crate::trf!("Wrote {} images ({}).", d.files, super::duration(secs)),
                        Ok(d) => crate::trf!("Saved {} ({}).", d.out, super::duration(secs)),
                        Err(e) if e == "Cancelled" => tr("Video cancelled").into(),
                        Err(e) => crate::trf!("No video: {}", tr_msg(e)),
                    };
                }
            }
        }
        self.mask.poll();
        if let Some(m) = self.mask.message.take() {
            self.status = m;
        }
        // Show the selected frame.
        let want = self.selected.and_then(|i| self.s.frames.get(i)).cloned();
        // (not while the video is on show: it has its own small copies)
        if let Some(p) = want.filter(|_| self.shows == Shows::Frame) {
            let decoder = self.s.decoder;
            let have = self.shown.as_ref().is_some_and(|f| f.path == p && (f.decoder == decoder || !io::is_raw(&p)));
            if !have && self.loading.is_none() {
                self.loading = Some(p.clone());
                let tx = self.tx.clone();
                crate::sys::background(move || {
                    let r = std::panic::catch_unwind(|| {
                        let opt = io::LoadOptions { decoder, half: true, ..Default::default() };
                        io::load_any(&p, &opt).map(|img| {
                            let (long, w) = (img.w.max(img.h), img.w);
                            let img = if long > PREVIEW_EDGE { crate::image::resize(&img, PREVIEW_EDGE as f64 / long as f64) } else { img };
                            let round = finish::fisheye_circle(&img).is_some();
                            (img, w, round)
                        })
                    })
                    .unwrap_or_else(|_| Err(panic_text()));
                    let _ = tx.send(Msg::Frame(p, decoder, r));
                });
            }
        }
        self.kick_clean(ctx);
        self.kick_look();
        self.kick_player(ctx);
    }

    fn look_key(&self) -> Option<LookKey> {
        let f = self.shown.as_ref()?;
        let s = self.settings();
        Some(LookKey { path: f.path.clone(), decoder: f.decoder, look: finish::look_part(&s.look), local: s.local.used().then(|| s.local.clone()), base: s.base, clean: self.cleaned().map(|c| c.0.clone()) })
    }

    /// The clean-up as it would be tried on the frame on show.
    fn clean_key(&self) -> Option<CleanKey> {
        let f = self.shown.as_ref().filter(|_| self.show_clean && self.s.temporal.any())?;
        Some(CleanKey { path: f.path.clone(), decoder: f.decoder, temporal: self.s.temporal, mask: self.mask.rev(), frames: hash_of(&(&self.s.frames, &self.s.skip)) })
    }

    /// The cleaned-up frame, if it belongs to the frame on show (one made from
    /// slightly older settings stays until the new one is ready).
    fn cleaned(&self) -> Option<&(CleanKey, Arc<Img>)> {
        let k = self.clean_key()?;
        self.clean.as_ref().filter(|c| c.0.path == k.path && c.0.decoder == k.decoder)
    }

    /// Clean the frame on show up with its neighbours (in the background) when something changed.
    fn kick_clean(&mut self, ctx: &egui::Context) {
        if self.clean_busy || self.running.is_some() || self.shows != Shows::Frame || self.loading.is_some() || ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        let Some(key) = self.clean_key() else { return };
        if self.clean.as_ref().is_some_and(|c| c.0 == key) || self.clean_failed.as_ref() == Some(&key) {
            return;
        }
        let Some(edge) = self.shown.as_ref().map(|f| f.img.w.max(f.img.h)) else { return };
        self.clean_busy = true;
        self.status = tr("Cleaning up this frame with its neighbours…").into();
        let (s, tx) = (self.settings(), self.tx.clone());
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                tl::clean_frame(&s, &key.path).map(|(img, hot)| {
                    let long = img.w.max(img.h);
                    (if long > edge { crate::image::resize(&img, edge as f64 / long as f64) } else { img }, hot)
                })
            }))
            .unwrap_or_else(|_| Err(panic_text()));
            let _ = tx.send(Msg::Clean(Box::new(key), r));
        });
    }

    /// The frames in the video, as places in the list.
    fn used(&self) -> Vec<usize> {
        (0..self.s.frames.len()).filter(|&i| !self.s.skip.contains(&self.s.frames[i])).collect()
    }

    fn kick_player(&mut self, ctx: &egui::Context) {
        let on = std::mem::take(&mut self.visible) && self.shows == Shows::Video && self.running.is_none();
        if !on {
            self.player.playing = false;
        }
        if !on && !self.player.working() {
            return;
        }
        // Everything that changes the picture. Masks are told by their revision (a paint stroke is not hashed each frame).
        let mut s = self.settings().used();
        let mut flat = s.clone();
        (flat.out, flat.quality, flat.hold_last, flat.bounce, flat.fps) = (String::new(), 0, 0.0, false, 0);
        (flat.format, flat.resolution, flat.temporal) = (Format::Mp4, Resolution::Frames, Temporal::default());
        flat.local.mask = Default::default();
        for l in &mut flat.local.extra {
            l.mask = Default::default();
        }
        let key = hash_of(&(format!("{flat:?}"), self.mask.rev()));
        s.resolution = Resolution::Frames;
        let used = self.used();
        if on && !self.player.playing {
            // The frame selected in the list or the strip (the next one used, if it is left out).
            if let Some(i) = self.selected {
                self.player.go(used.partition_point(|&u| u < i).min(used.len().saturating_sub(1)));
            }
        }
        self.player.update(ctx, &s, key, on);
        if on && self.player.playing {
            self.selected = used.get(self.player.at()).copied();
        }
        if let Some(m) = self.player.message.take() {
            self.status = m;
        }
    }

    /// Show frame `i` of the list.
    fn select(&mut self, i: usize) {
        self.player.playing = false;
        self.selected = (!self.s.frames.is_empty()).then(|| i.min(self.s.frames.len() - 1));
        self.scroll_to = true;
    }

    fn play_pause(&mut self) {
        self.mask.painting = false;
        if self.used().is_empty() || self.running.is_some() {
            return;
        }
        self.shows = Shows::Video;
        self.player.playing = !self.player.playing;
        self.scroll_to = !self.player.playing;
    }

    /// Leave a frame out of the video, or take it in again.
    fn toggle_skip(&mut self, i: usize) {
        if let Some(f) = self.s.frames.get(i).cloned() {
            if !self.s.skip.remove(&f) {
                self.s.skip.insert(f);
            }
        }
    }

    /// The video starts at frame `i`: everything before is left out, and the cut
    /// that was there before is taken back (single frames further on stay out).
    fn start_at(&mut self, i: usize) {
        let first = self.used().first().copied().unwrap_or(self.s.frames.len());
        for (k, f) in self.s.frames.iter().enumerate() {
            if k < i {
                self.s.skip.insert(f.clone());
            } else if k == i || k < first {
                self.s.skip.remove(f);
            }
        }
    }

    /// The video ends at frame `i` (see `start_at`).
    fn end_at(&mut self, i: usize) {
        let last = self.used().last().copied();
        for (k, f) in self.s.frames.iter().enumerate() {
            if k > i {
                self.s.skip.insert(f.clone());
            } else if k == i || last.is_none_or(|l| k > l) {
                self.s.skip.remove(f);
            }
        }
    }

    /// Show the look on the selected frame (in the background) when it changed.
    fn kick_look(&mut self) {
        if !self.show_look || self.look_busy {
            return;
        }
        let (Some(key), Some(f)) = (self.look_key(), &self.shown) else { return };
        if key.plain() || self.look_tex.as_ref().is_some_and(|(k, _)| *k == key) {
            return;
        }
        self.look_busy = true;
        let img = self.cleaned().map_or_else(|| f.img.clone(), |c| c.1.clone());
        let (scale, s, tx) = (f.img.w as f64 / f.loaded_w.max(1) as f64, self.settings(), self.tx.clone());
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tl::preview(&img, &s, scale))).map_err(|_| panic_text());
            let _ = tx.send(Msg::Look(Box::new(key), r));
        });
    }

    /// Make the video (in the background).
    fn start(&mut self) {
        if self.running.is_some() {
            return;
        }
        // An older video keeps its file, unless the user chose the name. That alone
        // does not make a saved project a changed one.
        let out = self.name.to_write(&self.s.out, &names(), &taken(self.s.format));
        if out != self.s.out {
            let same = !self.unsaved();
            self.s.out = out;
            if same {
                self.saved_fp = Some(self.fingerprint());
            }
        }
        let s = self.settings();
        if s.frames.is_empty() {
            self.status = tr("Add frames first.").into();
            return;
        }
        if s.used_frames().is_empty() {
            self.status = tr("Every frame is left out: use at least one.").into();
            return;
        }
        if s.out.trim().is_empty() {
            self.status = tr("Choose where to save the video.").into();
            return;
        }
        if s.format.needs_ffmpeg() && self.ffmpeg().is_none() {
            self.status = tr_msg(tl::NO_FFMPEG);
            return;
        }
        if let Err(e) = crate::sys::check_writable(s.out.trim()) {
            self.status = crate::trf!("Cannot save: {}", tr_msg(&e));
            return;
        }
        self.cancel.store(false, Ordering::Relaxed);
        let t0 = Instant::now();
        *self.progress.lock().unwrap_or_else(|e| e.into_inner()) = Progress { msg: tr("Starting…").into(), done: 0.0, total: 1.0, start: Some(t0) };
        self.report = None;
        self.player.playing = false;
        self.player.stop_reading();
        self.running = Some(s.clone());
        let (tx, cancel, prog) = (self.tx.clone(), self.cancel.clone(), self.progress.clone());
        crate::sys::background(move || {
            let progress = |m: &str, done: f64, total: f64| -> Result<(), String> {
                if cancel.load(Ordering::Relaxed) {
                    return Err("Cancelled".into());
                }
                *prog.lock().unwrap_or_else(|e| e.into_inner()) = Progress { msg: tr_msg(m), done, total, start: Some(t0) };
                Ok(())
            };
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tl::make(&s, &progress))).unwrap_or_else(|_| Err(panic_text()));
            let _ = tx.send(Msg::Done(r, t0.elapsed().as_secs_f64()));
        });
    }

    fn report(s: &Settings, r: &Result<tl::Done, String>, secs: f64) -> JobReport {
        let n = s.used_frames().len();
        match r {
            Ok(d) => {
                let len = d.video_frames as f64 / s.fps.max(1) as f64;
                let rep = JobReport::new(if s.format == Format::Sequence { tr("Images written") } else { tr("Video made") }, true)
                    .row(tr("Frames"), n.to_string())
                    .row(tr("Video"), crate::trf!("{} × {} px, {} fps, {} ({} frames)", d.w, d.h, s.fps, super::duration(len), d.video_frames))
                    .row(tr("Time"), super::duration(secs));
                if s.format == Format::Sequence {
                    let first = format!("{}_0001.{}", std::path::Path::new(&d.out).with_extension("").to_string_lossy(), io::ext_of(&d.out));
                    rep.row(tr("Files"), crate::trf!("{} images, from {}", d.files, basename(&first))).file(&first)
                } else {
                    rep.row(tr("File"), format!("{} ({})", basename(&d.out), super::file_size(&d.out))).file(&d.out)
                }
            }
            Err(e) if e == "Cancelled" => JobReport::new(tr("Video cancelled"), false).row(tr("Frames"), n.to_string()).row(tr("Time"), super::duration(secs)).row(tr("File"), tr("nothing kept")),
            Err(e) => JobReport::new(tr("Video failed"), false).row(tr("Frames"), n.to_string()).row(tr("Time"), super::duration(secs)).row(tr("Error"), tr_msg(e)),
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.visible = true;
        self.poll(ctx);
        if !ctx.egui_wants_keyboard_input() {
            self.keys(ctx);
        }
        {
            use egui::{Key, KeyboardShortcut as Ks, Modifiers as Mo};
            let (save, open) = ctx.input_mut(|i| (i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::S)), i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::O))));
            if save {
                self.ask_save_project(true);
            }
            if open {
                self.ask_open_project();
            }
        }
        egui::Panel::left("tl_left").default_size(380.0).size_range(320.0..=650.0).resizable(true).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("tll").show(ui, |ui| self.left(ui));
        });
        egui::Panel::right("tl_right").default_size(360.0).size_range(320.0..=600.0).resizable(true).show(ui, |ui| {
            // ▶ Make video and the last report stay in view; the settings scroll above them.
            egui::Panel::bottom("tl_make").resizable(false).show(ui, |ui| self.make_bar(ui));
            egui::ScrollArea::vertical().id_salt("tlr").show(ui, |ui| self.right(ui));
        });
        egui::CentralPanel::default().show(ui, |ui| self.center(ui, ctx));
        if self.running.is_some() || self.look_busy || self.loading.is_some() || self.clean_busy || self.mask.detecting() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    /// Keys while no text field has the focus.
    fn keys(&mut self, ctx: &egui::Context) {
        use egui::Key;
        let hit = |k: Key| ctx.input(|i| i.key_pressed(k) && i.modifiers.is_none());
        if hit(Key::F) {
            self.view.fit = true;
            self.video_view.fit = true;
        }
        let n = self.s.frames.len();
        if n == 0 {
            return;
        }
        let i = self.selected.unwrap_or(0);
        if hit(Key::Space) && ctx.memory(|m| m.focused().is_none()) {
            self.play_pause();
        }
        // Arrows move a slider that has the focus, not the frame.
        if ctx.memory(|m| m.focused().is_none()) {
            for (k, to) in [(Key::ArrowLeft, i.saturating_sub(1)), (Key::ArrowRight, i + 1), (Key::Home, 0), (Key::End, n - 1)] {
                if hit(k) {
                    self.select(to);
                }
            }
        }
        if self.running.is_none() {
            if hit(Key::I) {
                self.start_at(i);
            }
            if hit(Key::O) {
                self.end_at(i);
            }
            if hit(Key::X) {
                self.toggle_skip(i);
            }
        }
    }

    // ----------------------------------------------------------------------
    // Left: frames, look, mask
    // ----------------------------------------------------------------------

    fn left(&mut self, ui: &mut egui::Ui) {
        let idle = self.running.is_none();
        ui.add_enabled_ui(idle, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("⇪ Open project…")).on_hover_text(tr("Ctrl+O")).clicked() {
                    self.ask_open_project();
                }
                if ui.button(tr("⬇ Save project…")).on_hover_text(tr("Frames, look, mask and video settings. Ctrl+S saves to the open project at once")).clicked() {
                    self.ask_save_project(false);
                }
            });
        });
        if let Some(p) = &self.project {
            ui.label(egui::RichText::new(crate::trf!("Project: {}", basename(p))).weak().size(12.0));
        }
        ui.heading(tr("Frames"));
        ui.add_enabled_ui(idle, |ui| {
            ui.horizontal_wrapped(|ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut self.path_edit).desired_width(ui.available_width().min(240.0)).hint_text(tr("file or folder, Enter to add")));
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let ps = dialogs::expand_paths(&self.path_edit);
                    self.add(ps);
                }
                if ui.button(tr("Add…")).on_hover_text(tr("Add frames: JPEG, TIFF, PNG, camera RAW, FITS")).clicked() && self.dialog.is_none() {
                    self.dialog = Some((dialogs::pick_images(), Dlg::AddFrames));
                }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(self.selected.is_some(), egui::Button::new(tr("Remove"))).on_hover_text(tr("Take the selected frame off the list. To keep it listed but out of the video, use “Leave out” under the picture")).clicked() {
                    if let Some(i) = self.selected {
                        if i < self.s.frames.len() {
                            let f = self.s.frames.remove(i);
                            self.s.skip.remove(&f);
                        }
                        self.selected = if self.s.frames.is_empty() { None } else { Some(i.min(self.s.frames.len() - 1)) };
                    }
                    self.count_raw();
                }
                if ui.add_enabled(!self.s.frames.is_empty(), egui::Button::new(tr("Clear"))).clicked() {
                    self.s.frames.clear();
                    self.s.skip.clear();
                    self.selected = None;
                    self.shown = None;
                    self.tex = None;
                    self.look_tex = None;
                    self.clean = None;
                    self.shows = Shows::Frame;
                    self.player = Player::default();
                    self.round = false;
                    self.count_raw();
                }
                let (n, out) = (self.s.frames.len(), self.s.skip.len());
                ui.label(if out == 0 { crate::trf!("{} frame(s)", n) } else { crate::trf!("{} of {} frames used", n - out, n) });
            });
            self.decoder_ui(ui);
        });
        ui.label(egui::RichText::new(tr("Frames play in file-name order (camera numbering). Click one to show it.")).weak().size(12.0));
        let row = ui.text_style_height(&egui::TextStyle::Body).max(ui.spacing().interact_size.y);
        let mut area = egui::ScrollArea::vertical().id_salt("tl_list").max_height(150.0).auto_shrink([false, true]);
        if std::mem::take(&mut self.scroll_to) {
            // Keep the selected frame in the middle of the list.
            let y = self.selected.unwrap_or(0) as f32 * (row + ui.spacing().item_spacing.y);
            area = area.vertical_scroll_offset((y - 65.0).max(0.0));
        }
        let mut pick = None;
        area.show_rows(ui, row, self.s.frames.len(), |ui, rows| {
            for i in rows {
                let f = &self.s.frames[i];
                let text = egui::RichText::new(format!("{:>4}  {}", i + 1, basename(f)));
                let text = if self.s.skip.contains(f) { text.weak().strikethrough() } else { text };
                if ui.selectable_label(self.selected == Some(i), text).clicked() {
                    pick = Some(i);
                }
            }
        });
        if let Some(i) = pick {
            self.select(i);
            self.scroll_to = false;
        }
        ui.separator();

        section(ui, Sec::Look, tr("Look"), true, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Adjust:"));
                // Masks 3 … 5 only once added (or in use: painted, or with a look).
                let used = (0..3).rev().find(|&j| self.mask.mask_of(j + 1).any() || finish::look_used(self.look(j + 3))).map_or(0, |j| j + 1);
                let n = self.extra_masks.max(used).max(self.target.saturating_sub(2));
                for (k, t) in TARGETS.iter().enumerate().take(3 + n) {
                    let t = tr(t);
                    let edited = finish::look_used(self.look(k));
                    let text = if edited { format!("{t} •") } else { t.to_string() };
                    if ui.selectable_label(self.target == k, super::mask::target_text(text, k.saturating_sub(2))).clicked() {
                        self.target = k;
                    }
                }
                if n < 3 && ui.small_button(tr("✚ Mask")).on_hover_text(tr("Add a mask with a look of its own: paint where it applies")).clicked() {
                    self.extra_masks = n + 1;
                    self.target = n + 3;
                }
            });
            self.mask.set_layer(self.target.saturating_sub(2));
            let note = match self.target {
                0 => tr("Applies to every pixel of every frame."),
                1 => tr("On top of the whole-frame look, only where the mask is sky."),
                2 => tr("On top of the whole-frame look, only where the mask is foreground."),
                _ => tr("On top of the whole-frame, sky and foreground looks, only where this mask is painted (empty at first): e.g. to fix a gradient at the horizon."),
            };
            ui.label(egui::RichText::new(note).weak().size(12.0));
            if (1..3).contains(&self.target) && !self.mask.has_sky() {
                ui.colored_label(Color32::from_rgb(230, 150, 30), tr("Paint the mask or detect the sky first (Mask below): nothing is sky yet."));
            }
            if self.target >= 3 && !self.mask.mask_of(self.target - 2).any() {
                ui.colored_label(Color32::from_rgb(230, 150, 30), tr("This mask is empty: paint where its look should apply (✎ Paint below)."));
            }
            let id = ["tl_whole", "tl_sky", "tl_fg", "tl_m3", "tl_m4", "tl_m5"][self.target];
            let k = self.target;
            let p = self.look_mut(k);
            light_controls(ui, p, &format!("{id}_light"));
            temperature_controls(ui, p, &format!("{id}_temp"));
            colour_controls(ui, p, &format!("{id}_col"), None);
            if ui.small_button(match k {
                0 => tr("Reset whole frame"),
                1 => tr("Reset sky"),
                2 => tr("Reset foreground"),
                _ => tr("Reset this mask's look"),
            }).clicked() {
                *p = FinishParams::default();
            }
        });

        let title = if self.target >= 3 { crate::trf!("Mask {}", self.target) } else { tr("Mask (sky / foreground)").to_string() };
        super::finish::section_id(ui, Sec::Mask, "tl_mask", &title, self.mask.has_sky(), |ui| {
            let src = self.shown.as_ref().map(|f| f.img.clone());
            self.mask.controls(ui, src);
            ui.label(egui::RichText::new(tr("One mask serves every frame: on a tripod the foreground does not move.")).weak().size(12.0));
        });
        if sections::hidden(ui.ctx(), Sec::Mask) {
            self.mask.painting = false;
        }
        let looks = (0..6).any(|k| finish::look_used(self.look(k)));
        sections::note(ui, &[(Sec::Look, looks), (Sec::Mask, self.mask.has_sky())]);
    }

    fn look(&self, k: usize) -> &FinishParams {
        match k {
            0 => &self.s.look,
            1 => &self.mask.local.sky,
            2 => &self.mask.local.ground,
            _ => &self.mask.local.extra[k - 3].look,
        }
    }

    fn look_mut(&mut self, k: usize) -> &mut FinishParams {
        match k {
            0 => &mut self.s.look,
            1 => &mut self.mask.local.sky,
            2 => &mut self.mask.local.ground,
            _ => &mut self.mask.local.extra[k - 3].look,
        }
    }

    // ----------------------------------------------------------------------
    // Right: video and output
    // ----------------------------------------------------------------------

    fn right(&mut self, ui: &mut egui::Ui) {
        let idle = self.running.is_none();
        ui.add_enabled_ui(idle, |ui| self.video_settings(ui));
    }

    /// Under the settings, always in view: the last report, the length and size,
    /// ▶ Make video or its progress.
    fn make_bar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        if let Some(r) = &self.report {
            if r.ui(ui) {
                self.report = None;
            }
            ui.add_space(4.0);
        }
        if self.running.is_some() {
            let p = self.progress.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let f = if p.total > 0.0 { (p.done / p.total) as f32 } else { 0.0 };
            super::progress_bar(ui, &p.msg, f, p.start);
            if ui.button(tr("✖ Cancel")).on_hover_text(tr("Stop; nothing is kept")).clicked() {
                self.cancel.store(true, Ordering::Relaxed);
            }
        } else {
            let used = self.s.frames.len() - self.s.skip.len();
            if used > 0 {
                self.summary(ui, used);
            }
            let ff_missing = self.s.format.needs_ffmpeg() && self.ffmpeg().is_none();
            let can = used > 0 && !ff_missing;
            let b = ui.add_enabled(can, egui::Button::new(egui::RichText::new(tr("▶ Make video")).strong().size(15.0)).min_size(egui::vec2(ui.available_width(), 32.0))).on_hover_text(tr("Make the video from all frames, with the look and the settings above"));
            let b = if used == 0 { b.on_disabled_hover_text(tr("Add frames first")) } else { b.on_disabled_hover_text(tr_msg(tl::NO_FFMPEG)) };
            if b.clicked() {
                self.start();
            }
        }
        ui.add_space(4.0);
    }

    /// The video's size for the frame on show (or None before one is read).
    fn made_size(&self) -> Option<(usize, usize)> {
        // The frame as the video loads it: the preview read RAW at half size, the video does so only up to 1080p.
        self.shown.as_ref().map(|f| {
            let full = io::is_raw(&f.path) && !self.s.resolution.limit().is_some_and(|(lw, _)| lw <= 1920);
            let k = f.loaded_w as f64 / f.img.w as f64 * if full { 2.0 } else { 1.0 };
            tl::video_size((f.img.w as f64 * k).round() as usize, (f.img.h as f64 * k).round() as usize, &self.s)
        })
    }

    fn summary(&self, ui: &mut egui::Ui, n: usize) {
        let total = n as f64 + (self.s.hold_last * self.s.fps as f64).round() + if self.s.bounce && n > 2 { (n - 2) as f64 } else { 0.0 };
        let size_txt = self.made_size().map(|(w, h)| format!(", {w} × {h} px")).unwrap_or_default();
        ui.label(crate::trf!("{} frames at {} fps → {} of video{}", n, self.s.fps, super::duration(total / self.s.fps.max(1) as f64), size_txt));
    }

    /// Clean-up with the neighbouring frames (night: it follows the stars).
    fn clean_up(&mut self, ui: &mut egui::Ui) {
        let d = Temporal::default();
        let title = if self.s.temporal.any() { format!("{} •", tr("Clean-up")) } else { tr("Clean-up").to_string() };
        super::finish::section_id(ui, Sec::CleanUp, "tl_clean", &title, true, |ui| {
            let t = &mut self.s.temporal;
            ui.checkbox(&mut t.hot_pixels, tr("Take out hot pixels")).on_hover_text(tr("Bright dots at the same place in every frame (the stars move, so they stay)"));
            ui.checkbox(&mut t.trails, tr("Remove satellites, planes and meteors")).on_hover_text(tr("What is bright in the sky in one frame only is replaced from the frames before and after, aligned on the stars. Trails that come back at the same place in the next frame can stay"));
            let name = |k: u32| if k <= 1 { tr("Off").to_string() } else { crate::trf!("{} frames", k) };
            egui::Grid::new("tl_avg").num_columns(2).show(ui, |ui| {
                for (label, id, v, tip) in [
                    (tr("Smooth the sky"), "tl_sky_n", &mut t.sky_frames, tr("Averages the sky over this many neighbouring frames, aligned on the stars: less noise and less twinkling")),
                    (tr("Smooth the foreground"), "tl_fg_n", &mut t.ground_frames, tr("Averages the still foreground over this many neighbouring frames: less noise. What moves stays sharp")),
                ] {
                    ui.label(label).on_hover_text(tip);
                    egui::ComboBox::from_id_salt(id).selected_text(name(*v)).show_ui(ui, |ui| {
                        for k in [1, 3, 5, 7, 9] {
                            ui.selectable_value(v, k, name(k));
                        }
                    })
                    .response
                    .on_hover_text(tip);
                    ui.end_row();
                }
            });
            let any = *t != d;
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(any && self.shown.is_some(), egui::Checkbox::new(&mut self.show_clean, tr("Show it on the selected frame"))).on_hover_text(tr("Reads the neighbouring frames and shows this frame as the video will have it; takes a few seconds. Untick to compare")).changed() && self.show_clean {
                    self.shows = Shows::Frame;
                    self.clean_failed = None;
                }
                if self.clean_busy {
                    ui.spinner();
                }
            });
            if any {
                ui.label(egui::RichText::new(tr("Sky and foreground come from the mask; without one they are found by themselves. Makes the video slower to make.")).weak().size(12.0));
            }
        });
    }

    fn video_settings(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr("Video"));
        egui::Grid::new("tl_mode").num_columns(2).show(ui, |ui| {
            ui.label(tr("Deflicker"));
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.s.deflicker, Deflicker::Off, tr("Off"));
                ui.selectable_value(&mut self.s.deflicker, Deflicker::Light, crate::gui::i18n::tr_ctx("deflicker: Light", "Light")).on_hover_text(tr("Evens out brightness and colour jumps between neighbouring frames"));
                ui.selectable_value(&mut self.s.deflicker, Deflicker::Strong, crate::gui::i18n::tr_ctx("deflicker: Strong", "Strong")).on_hover_text(tr("Also evens out slower brightness changes (three times the smoothing)"));
            });
            ui.end_row();
            if self.s.deflicker != Deflicker::Off && !self.show.simple {
                ui.label(tr("Smoothing"));
                super::dflt(ui.add(egui::Slider::new(&mut self.s.deflicker_window, 3..=31).suffix(tr(" frames"))), &mut self.s.deflicker_window, Settings::default().deflicker_window).on_hover_text(tr("Brightness is evened out over this many neighbouring frames"));
                ui.end_row();
            }
        });
        if self.s.deflicker != Deflicker::Off {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.s.deflicker_colour, tr("Colour too")).on_hover_text(tr("Even out each colour on its own, so the colour cast does not jump between frames either (off: brightness only)"));
                ui.checkbox(&mut self.s.deflicker_regions, tr("Region by region")).on_hover_text(tr("Even out large-scale changes across the frame (light pollution, passing lights, dawn on one side) on a coarse grid; off: the whole frame alike"));
            });
        }
        let have_finish = self.finish_look.is_some();
        ui.add_enabled(have_finish, egui::Checkbox::new(&mut self.use_finish, tr("Start from the Post-processing tab's look")))
            .on_hover_text(tr("Every frame first gets the stretch, white balance, light, curves, colour and detail set in Post-processing (not its turn and crop), then the look set here"))
            .on_disabled_hover_text(tr("Open an image in the Post-processing tab and set the look there first"));
        if !have_finish {
            self.use_finish = false;
        }
        if self.show.night {
            self.clean_up(ui);
        } else {
            let hidden = [tr("Clean-up")];
            if super::hidden_note(ui, self.show, if self.s.temporal.any() { &hidden } else { &[] }) {
                self.want_night = true;
            }
        }
        // The camera move: advanced (collapsed; open while a move is set; left out in Simple).
        if self.show.advanced() {
            ui.separator();
            let moving = self.s.pan > 0.0 || self.s.zoom > 0.0;
            let head = egui::CollapsingHeader::new(egui::RichText::new(tr("Camera move")).strong()).id_salt("tl_move").default_open(moving);
            sections::show(ui, Sec::Move, head, |ui| {
                egui::Grid::new("tl_motion").num_columns(2).show(ui, |ui| {
                    ui.label(tr("Slider move"));
                    super::dflt(ui.add(egui::Slider::new(&mut self.s.pan, 0.0..=20.0).step_by(0.5).suffix(" %")), &mut self.s.pan, Settings::default().pan).on_hover_text(tr("As if the camera rode on a slider: the video shows a part this much smaller than the frame and moves it across the frame (0 = no move)"));
                    ui.end_row();
                    if self.s.pan > 0.0 {
                        ui.label(tr("Direction"));
                        egui::ComboBox::from_id_salt("tl_pan").selected_text(tr(self.s.pan_dir.name())).show_ui(ui, |ui| {
                            for d in Pan::ALL {
                                ui.selectable_value(&mut self.s.pan_dir, d, tr(d.name()));
                            }
                        });
                        ui.end_row();
                    }
                    ui.label(tr("Slow zoom in"));
                    super::dflt(ui.add(egui::Slider::new(&mut self.s.zoom, 0.0..=30.0).step_by(0.5).suffix(" %")), &mut self.s.zoom, Settings::default().zoom).on_hover_text(tr("Zoom in slowly over the whole video (0 = still)"));
                    ui.end_row();
            });
            if self.s.pan > 0.0 || self.s.zoom > 0.0 {
                ui.checkbox(&mut self.s.ease, tr("Start and stop gently")).on_hover_text(tr("The move speeds up at the start and slows down at the end, like a motorised slider; off: the same speed all the way"));
                ui.label(egui::RichText::new(tr("The preview outlines where the video starts (bright) and ends (faint).")).weak().size(12.0));
            }
            });
        }
        let clean = [(Sec::CleanUp, self.s.temporal.any())];
        let camera = [(Sec::Move, self.s.pan > 0.0 || self.s.zoom > 0.0)];
        sections::note(ui, &[if self.show.night { &clean[..] } else { &[] }, if self.show.advanced() { &camera[..] } else { &[] }].concat());
        ui.separator();
        ui.heading(tr("Output"));
        egui::Grid::new("tl_out").num_columns(2).show(ui, |ui| {
            ui.label(tr("Format"));
            let before = self.s.format;
            egui::ComboBox::from_id_salt("tl_fmt").selected_text(tr(self.s.format.name())).show_ui(ui, |ui| {
                for f in Format::ALL {
                    ui.selectable_value(&mut self.s.format, f, tr(f.name()));
                }
            });
            if self.s.format != before && !self.s.out.is_empty() {
                self.s.out = io::with_ext(&self.s.out, self.s.format.ext());
            }
            ui.end_row();
            if self.s.format == Format::Sequence {
                ui.label(tr("Image type"));
                let cur = io::ext_of(&self.s.out);
                let name = match cur.as_str() {
                    "png" => tr("PNG (16-bit)"),
                    "jpg" | "jpeg" => "JPEG",
                    _ => tr("TIFF (16-bit)"),
                };
                egui::ComboBox::from_id_salt("tl_seq").selected_text(name).show_ui(ui, |ui| {
                    for (e, l) in [("tif", tr("TIFF (16-bit)")), ("png", tr("PNG (16-bit)")), ("jpg", "JPEG")] {
                        if ui.selectable_label(cur == e, l).clicked() {
                            self.s.out = io::with_ext(&self.s.out, e);
                        }
                    }
                });
                ui.end_row();
            }
            ui.label(tr("Frame rate"));
            egui::ComboBox::from_id_salt("tl_fps").selected_text(format!("{} fps", self.s.fps)).show_ui(ui, |ui| {
                for f in [12, 24, 25, 30, 50, 60] {
                    ui.selectable_value(&mut self.s.fps, f, format!("{f} fps"));
                }
            });
            ui.end_row();
            ui.label(tr("Resolution"));
            egui::ComboBox::from_id_salt("tl_res").selected_text(tr(self.s.resolution.name())).show_ui(ui, |ui| {
                for r in Resolution::ALL {
                    ui.selectable_value(&mut self.s.resolution, r, tr(r.name()));
                }
            });
            ui.end_row();
            ui.label(tr("Shape"));
            egui::ComboBox::from_id_salt("tl_shape").selected_text(tr(self.s.aspect.name())).show_ui(ui, |ui| {
                for a in Aspect::ALL {
                    ui.selectable_value(&mut self.s.aspect, a, tr(a.name()));
                }
            })
            .response
            .on_hover_text(tr("The video's shape: the frame is cut to it (the preview outlines the cut). 16:9, 3:2 and 4:3 follow the frames' orientation"));
            ui.end_row();
            if !matches!(self.s.aspect, Aspect::Frame | Aspect::Square) && (self.round || self.mask.circle_state().0.is_some()) {
                ui.label("");
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(egui::RichText::new(tr("This cuts off part of the fisheye's image circle. Choose 1:1 square to keep the whole sky.")).color(Color32::from_rgb(230, 150, 30))).wrap());
                    if ui.small_button(tr("Use 1:1 square")).clicked() {
                        self.s.aspect = Aspect::Square;
                    }
                });
                ui.end_row();
            }
            let jpeg = self.s.format == Format::Sequence && matches!(io::ext_of(&self.s.out).as_str(), "jpg" | "jpeg");
            if self.s.format.needs_ffmpeg() || jpeg {
                ui.label(tr("Quality"));
                super::dflt(ui.add(egui::Slider::new(&mut self.s.quality, 30..=100)), &mut self.s.quality, Settings::default().quality).on_hover_text(tr("Higher = better picture, bigger file"));
                ui.end_row();
            }
            ui.label("");
            ui.checkbox(&mut self.s.bounce, tr("Play forward, then back")).on_hover_text(tr("The frames again in reverse at the end: loops smoothly"));
            ui.end_row();
            if !self.show.simple {
                ui.label(tr("Hold last frame"));
                super::dflt(ui.add(egui::Slider::new(&mut self.s.hold_last, 0.0..=5.0).suffix(" s").step_by(0.5)), &mut self.s.hold_last, Settings::default().hold_last);
                ui.end_row();
            }
        });
        if self.s.format.needs_ffmpeg() {
            match self.ffmpeg() {
                Some(p) => {
                    ui.label(egui::RichText::new(crate::trf!("Made with ffmpeg ({})", p.display())).weak().size(12.0));
                }
                None => {
                    ui.colored_label(Color32::from_rgb(230, 150, 30), tr_msg(tl::NO_FFMPEG));
                    if ui.small_button(tr("Look for ffmpeg again")).clicked() {
                        self.ffmpeg = None;
                    }
                }
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("Save as"));
            if ui.add(egui::TextEdit::singleline(&mut self.s.out).desired_width(ui.available_width().min(200.0)).hint_text(tr("output file"))).changed() {
                self.name.chosen();
            }
            if ui.button("…").on_hover_text(tr("Choose the file")).clicked() && self.dialog.is_none() {
                self.dialog = Some((dialogs::pick_save(tr("Save video"), &self.s.out), Dlg::VideoFile));
            }
        });
        super::path_note(ui, &self.s.out);
        if self.s.format == Format::Sequence {
            let stem = std::path::Path::new(&self.s.out).with_extension("");
            ui.label(egui::RichText::new(crate::trf!("Writes {}_0001.{}, _0002 … in that folder.", basename(&stem.to_string_lossy()), io::ext_of(&self.s.out))).weak().size(12.0));
        }
        if self.running.is_none() {
            self.name.note(ui, &mut self.s.out, &names(), &taken(self.s.format));
        }
        if self.s.format == Format::Gif {
            if self.made_size().is_some_and(|(w, h)| w.max(h) > 1280) {
                ui.colored_label(Color32::from_rgb(230, 150, 30), tr("GIFs get very large above 720p: choose 720p or smaller."));
            }
            ui.label(egui::RichText::new(tr("GIF suits short clips for forums and chats. Star fields compress badly: about 1 MB per frame at 720p. MP4 is 5–10 times smaller.")).weak().size(12.0));
        }
    }

    // ----------------------------------------------------------------------
    // Centre: the selected frame with the look and the mask
    // ----------------------------------------------------------------------

    fn center(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let n = self.s.frames.len();
        ui.horizontal_wrapped(|ui| {
            for (v, l, tip) in [
                (Shows::Frame, tr("Frame"), tr("The selected frame: set the look, paint the mask, try the clean-up")),
                (Shows::Video, tr("Video preview"), tr("The video as it will be, playing: shape, camera move, deflicker and look (not the clean-up). The frames are read once first, in the background")),
            ] {
                if ui.add_enabled(n > 0 && self.running.is_none(), egui::Button::selectable(self.shows == v, l)).on_hover_text(tip).clicked() {
                    self.shows = v;
                    self.player.playing = false;
                    self.video_view.fit = true;
                    self.mask.painting &= v == Shows::Frame;
                }
            }
            ui.separator();
            if ui.button(tr("Fit")).on_hover_text(tr("Whole frame in view (F)")).clicked() {
                self.view.fit = true;
                self.video_view.fit = true;
            }
            if self.shows == Shows::Frame {
                ui.checkbox(&mut self.show_look, tr("Show the look")).on_hover_text(tr("The selected frame with the look and the mask applied (off: as it is). Deflicker and the camera move show only in the video"));
            }
            if self.loading.is_some() || self.look_busy || self.clean_busy {
                ui.spinner();
            }
            if self.mask.painting {
                ui.colored_label(Color32::from_rgb(120, 170, 255), tr("Painting: left = sky, right = foreground, wheel = brush size"));
            }
        });
        ui.label(egui::RichText::new(&self.status).size(12.5));
        if n == 0 {
            super::logo::splash(ui, tr("Add frames on the left; the selected frame shows here with its look, for painting the mask."));
            return;
        }
        egui::Panel::bottom("tl_strip").resizable(false).show(ui, |ui| self.strip(ui));
        if self.shows == Shows::Video {
            self.show_video(ui);
            return;
        }
        let (Some(f), Some(raw)) = (&self.shown, &self.tex) else {
            super::logo::splash(ui, tr("Loading the frame…"));
            return;
        };
        let (iw, ih) = (f.img.w, f.img.h);
        let (w, h) = (iw as f64, ih as f64);
        let key = if self.show_look { self.look_key() } else { None };
        let tex = match (&key, &self.look_tex) {
            (Some(k), Some((lk, t))) if !k.plain() && lk.path == k.path && lk.clean.is_some() == k.clean.is_some() => t.clone(),
            _ => raw.clone(),
        };
        let geo = FinishParams::default();
        self.mask.wheel(ui);
        // An empty mask is not drawn: it would tint the whole frame for nothing.
        let tint = self.mask.painting || self.mask.mask_of(self.mask.layer()).any();
        let ov = if tint { self.mask.overlay(ctx, (iw, ih), &geo, (iw, ih)) } else { None };
        let b = [0.5, w + 0.5, 0.5, h + 0.5];
        let mut layers = vec![(&tex, b)];
        if let Some(t) = &ov {
            layers.push((t, b));
        }
        let s = image_view(ui, &mut self.view, (w, h), &layers, !self.mask.painting);
        // The part of the frame the video shows: at the start, and at the end of the move or zoom.
        if self.s.aspect != Aspect::Frame || self.s.zoom > 0.0 || self.s.pan > 0.0 {
            let p = ui.painter().with_clip_rect(s.rect);
            let ends: &[f64] = if self.s.zoom > 0.0 || self.s.pan > 0.0 { &[0.0, 1.0] } else { &[0.0] };
            for &t in ends {
                let c = tl::frame_crop(iw, ih, &self.s, t).crop;
                let r = egui::Rect::from_min_max(s.to_screen(c[0] * w + 0.5, c[1] * h + 0.5), s.to_screen((1.0 - c[2]) * w + 0.5, (1.0 - c[3]) * h + 0.5));
                p.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, if t == 0.0 { 160 } else { 90 })), egui::StrokeKind::Middle);
            }
        }
        self.mask.input(ui, &s, (iw, ih), &geo, (iw, ih));
    }
}

impl TimelapseTab {
    /// The video as it will be.
    fn show_video(&mut self, ui: &mut egui::Ui) {
        let Some((_, t)) = self.player.picture() else {
            super::logo::splash(ui, if self.running.is_some() { tr("The video is being made…") } else { tr("Reading the frames…") });
            return;
        };
        let t = t.clone();
        let [w, h] = t.size();
        let (w, h) = (w as f64, h as f64);
        let s = image_view(ui, &mut self.video_view, (w, h), &[(&t, [0.5, w + 0.5, 0.5, h + 0.5])], true);
        if s.resp.clicked() {
            self.play_pause();
        }
    }

    /// The strip under the picture: play, step, every frame with its brightness,
    /// the start, the end and the frames left out.
    fn strip(&mut self, ui: &mut egui::Ui) {
        let n = self.s.frames.len();
        let i = self.selected.unwrap_or(0).min(n - 1);
        let idle = self.running.is_none();
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            let t = if self.player.playing { tr("■ Pause") } else { tr("▶ Play") };
            if ui.add_enabled(idle && !self.used().is_empty(), egui::Button::new(egui::RichText::new(t).strong())).on_hover_text(tr("Play the video as it will be (Space)")).clicked() {
                self.play_pause();
            }
            if ui.button("◀").on_hover_text(tr("Previous frame")).clicked() {
                self.select(i.saturating_sub(1));
            }
            if ui.button("▶").on_hover_text(tr("Next frame")).clicked() {
                self.select(i + 1);
            }
            ui.separator();
            ui.add_enabled_ui(idle, |ui| {
                if ui.button(tr("⇤ Start here")).on_hover_text(tr("The video starts at this frame; those before it are left out (I)")).clicked() {
                    self.start_at(i);
                }
                if ui.button(tr("End here ⇥")).on_hover_text(tr("The video ends at this frame; those after it are left out (O)")).clicked() {
                    self.end_at(i);
                }
                let out = self.s.skip.contains(&self.s.frames[i]);
                if ui.button(if out { tr("Use this frame") } else { tr("Leave out") }).on_hover_text(tr("This one frame, e.g. with a person or a lamp in it: out of the video, or in again (X)")).clicked() {
                    self.toggle_skip(i);
                }
                if ui.add_enabled(!self.s.skip.is_empty(), egui::Button::new(tr("Use all"))).clicked() {
                    self.s.skip.clear();
                }
            });
        });
        // The strip: one place per frame.
        let used = self.used();
        let place: std::collections::HashMap<usize, usize> = used.iter().enumerate().map(|(k, &u)| (u, k)).collect();
        let (resp, p) = ui.allocate_painter(egui::vec2(ui.available_width(), 46.0), egui::Sense::click_and_drag());
        let r = resp.rect;
        let v = ui.visuals();
        p.rect_filled(r, 3.0, v.extreme_bg_color);
        let step = r.width() / n as f32;
        let x = |k: f32| r.left() + k * step;
        // Runs of frames left out: shaded.
        let mut k = 0;
        while k < n {
            if place.contains_key(&k) {
                k += 1;
                continue;
            }
            let a = k;
            while k < n && !place.contains_key(&k) {
                k += 1;
            }
            let b = egui::Rect::from_min_max(egui::pos2(x(a as f32), r.top()), egui::pos2(x(k as f32).max(x(a as f32) + 1.5), r.bottom()));
            p.rect_filled(b, 0.0, v.warn_fg_color.gamma_multiply(0.28));
        }
        // Brightness: as shot (thin) and evened out (strong).
        let br: Vec<Option<f64>> = self.s.frames.iter().map(|f| self.player.brightness(f)).collect();
        let (lo, hi) = used.iter().filter_map(|&u| br[u]).fold((f64::MAX, f64::MIN), |a, b| (a.0.min(b), a.1.max(b)));
        if hi > f64::MIN {
            // A flat sequence stays a flat line: at least a third of a stop from bottom to top.
            let mid = (lo + hi) / 2.0;
            let half = ((hi - lo) / 2.0).max(0.12);
            let y = |b: f64| r.center().y - ((b - mid) / half) as f32 * 0.38 * r.height();
            let line = |gain: bool| -> Vec<Vec<egui::Pos2>> {
                let mut runs = vec![Vec::new()];
                for (k, &u) in used.iter().enumerate() {
                    match br[u] {
                        Some(b) => runs.last_mut().unwrap().push(egui::pos2(x(u as f32 + 0.5), y(b + if gain { self.player.gain(k) } else { 0.0 }).clamp(r.top() + 1.0, r.bottom() - 1.0))),
                        None => runs.push(Vec::new()),
                    }
                }
                runs
            };
            for l in line(false) {
                p.line(l, Stroke::new(1.0, v.weak_text_color()));
            }
            if self.player.deflickered() {
                for l in line(true) {
                    p.line(l, Stroke::new(1.5, v.hyperlink_color));
                }
            }
        }
        let c = x(i as f32 + 0.5);
        p.line_segment([egui::pos2(c, r.top()), egui::pos2(c, r.bottom())], Stroke::new(2.0, v.strong_text_color()));
        if let Some(pos) = resp.interact_pointer_pos() {
            let to = (((pos.x - r.left()) / step).max(0.0) as usize).min(n - 1);
            if self.selected != Some(to) {
                self.select(to);
            }
            self.player.playing = false;
        }
        resp.on_hover_text(tr("Every frame, first to last; click or drag to go there. Shaded: left out. The thin line is the frames' brightness as shot, the strong one after the deflicker (both appear once Video preview has read the frames)"));
        let mut t = crate::trf!("Frame {} of {}: {}", i + 1, n, basename(&self.s.frames[i]));
        if !place.contains_key(&i) {
            t += &format!(" – {}", tr("left out"));
        }
        let read = self.player.read(used.iter().map(|&u| &self.s.frames[u]));
        if self.shows == Shows::Video && idle && read < used.len() {
            t += &format!("   {}", crate::trf!("Reading the frames: {} of {}", read, used.len()));
        }
        ui.label(egui::RichText::new(t).weak().size(12.0));
        ui.add_space(2.0);
    }
}

/// Hooks for the headless window tests (tests/gui.rs).
#[doc(hidden)]
impl TimelapseTab {
    /// The player: playing, the place on show, the picture drawn last (its frame and size).
    pub fn t_player(&self) -> (bool, usize, Option<(usize, [usize; 2])>) {
        (self.player.playing, self.player.at(), self.player.picture().map(|(i, t)| (i, t.size())))
    }
    pub fn t_deflickered(&self) -> bool {
        self.player.deflickered()
    }
    pub fn t_cleaned(&self) -> bool {
        self.cleaned().is_some()
    }
    pub fn t_selected(&self) -> Option<usize> {
        self.selected
    }
    pub fn t_add(&mut self, ps: Vec<String>) {
        self.add(ps);
    }
    pub fn t_shown(&self) -> Option<(usize, usize)> {
        self.shown.as_ref().map(|f| (f.img.w, f.img.h))
    }
    pub fn t_mask(&self) -> (usize, usize, usize) {
        let m = &self.mask.local.mask;
        (m.h, m.w, m.count())
    }
    pub fn t_paint(&mut self, x: f64, y: f64, sky: bool) {
        if let Some(f) = &self.shown {
            let d = (f.img.w, f.img.h);
            self.mask.paint(x, y, d, &FinishParams::default(), d, sky);
        }
    }
    pub fn t_look(&mut self, k: usize) -> &mut FinishParams {
        self.look_mut(k)
    }
    /// The look preview is up to date with the settings.
    pub fn t_look_shown(&self) -> bool {
        match (self.look_key(), &self.look_tex) {
            (Some(k), _) if k.plain() => true,
            (Some(k), Some((lk, _))) => *lk == k,
            _ => false,
        }
    }
    pub fn t_settings(&mut self) -> &mut Settings {
        &mut self.s
    }
    pub fn t_make(&mut self) {
        self.start();
    }
    /// The sky / foreground mask and looks.
    pub fn t_set_local(&mut self, l: Local) {
        self.mask.set_local(l);
    }
    pub fn t_running(&self) -> bool {
        self.running.is_some()
    }
    pub fn t_report(&self) -> Option<&JobReport> {
        self.report.as_ref()
    }
    pub fn t_status(&self) -> &str {
        &self.status
    }
}
