//! The "Panorama stitcher" tab. Every step runs only when you press its
//! button, and each result can be inspected (keypoints, matches with inliers /
//! outliers, placed outlines and links) and overridden (pairs, reference
//! image, projection, horizon, nudges, brightness).
//!
//! View: left-drag pans, wheel zooms. Panorama view: click an image to select
//! it; Ctrl + drag or the arrow keys (Shift = ×10) move it with the images
//! attached beyond it.

use crate::gui::i18n::tr;
use super::dialogs::{self, Picked};
use super::engine_text::tr_msg;
use super::sections::{self, Sec};
use super::{combo, image_view, slider, texture, View};
use crate::image::{luminance, quantiles, resize, Bits, HalfImg, Img, Source};
use crate::io::{self, basename, LoadOptions, RawDecoder, ShotInfo};
use crate::stitcher::*;
use crate::stitcher::pre::{HotCand, PreEdit, PreEdits, PreGroup, SensorKey};
use crate::stitcher::trails::{self, Trail};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use egui::{Color32, Pos2, Stroke};
use rayon::prelude::*;
use crate::sys::{available_disk, available_memory, gb, memory_reserve};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

const DISP_MAX: usize = 1600;
/// In a panorama narrower than `AUTO_HORIZON_NARROW` (°), Auto horizon turns
/// the roll by at most `AUTO_HORIZON_MAX` (°): there the edge of the sky shows
/// a tilt only by its slope, and a hillside or a forest on a slope slopes too.
/// A wide one shows the tilt as the bow of its horizon, which a slope does not make.
const AUTO_HORIZON_MAX: f64 = 8.0;
const AUTO_HORIZON_NARROW: f64 = 90.0;
/// From this width on (°) Auto horizon looks for a circle around the camera (`horizon::find_around`).
const AUTO_HORIZON_WIDE: f64 = 200.0;
/// Marks images left out because the memory was almost full.
const LOWMEM: &str = "\u{1}lowmem:";

#[derive(Clone)]
pub struct Item {
    pub path: String,
    pub img: Arc<Img>,
    pub disp: Arc<Img>,
    pub f: f64,
    pub feats: Option<Arc<Features>>,
    pub featkey: Option<FeatKey>,
    pub gain: f64,
    /// Colour factors (red, green, blue) from Even out, around 1 (the
    /// brightness is in `gain`).
    pub colour: [f64; 3],
    /// Its own gradient, measured with the vignetting (see `stitcher::vignette::ln_tilt`).
    pub tilt: [f64; 2],
    pub offset: [f64; 2],
    /// Full (sensor) size ÷ loaded size: 2 for a RAW loaded at half size, else 1.
    pub native: f64,
    /// Focal length and capture time from the camera.
    pub shot: ShotInfo,
    /// Stars in the sky part (found when needed for matching by stars).
    pub stars: Option<Arc<Vec<Pt>>>,
    /// Where it shows sky, and its background (found when needed for rendering a turning sky).
    pub sky_map: Option<Arc<SkyMap>>,
    /// Source mask: where this image must be used (painted on the panorama).
    pub mask: Arc<Vec<MaskDab>>,
    /// Plate solving (photos of the sky only); None = not tried yet.
    pub solved: Option<Solved>,
    /// This photo's own corrections, set by hand.
    pub corr: Correction,
    /// The pre-edit `img` and `disp` were made with (see `stitcher::pre`).
    pub pre: PreEdit,
    /// How it was read (at half size; turned upright by its orientation tag):
    /// reading it again must give the same picture.
    pub half: bool,
    pub upright: bool,
    /// Pixels that stuck out of it as loaded (hot pixels among them), and its
    /// sensor position (photos with the same one share hot pixels).
    pub hot_cands: Arc<Vec<HotCand>>,
    pub sensor: SensorKey,
    /// The hot pixels taken out of `img` (with `pre.hot`).
    pub hot: Arc<Vec<u32>>,
    /// Satellite and aircraft trails found or drawn on it; those switched on
    /// are painted over in `img`, and `trail_px` holds what was there.
    pub trails: Arc<Vec<Trail>>,
    pub trail_px: Arc<Vec<trails::Patch>>,
}

impl Item {
    /// How to read its file again, at the size it was loaded (or at `full` size).
    fn load_options(&self, decoder: RawDecoder, full: bool) -> LoadOptions {
        LoadOptions { decoder, half: self.half && !full, orient: self.upright, ..Default::default() }
    }
}

/// Two trails along the same line, overlapping.
fn same_trail(a: &Trail, b: &Trail) -> bool {
    let (la, lb) = (a.length().max(1e-9), b.length().max(1e-9));
    let u = [(a.b[0] - a.a[0]) / la, (a.b[1] - a.a[1]) / la];
    let v = [(b.b[0] - b.a[0]) / lb, (b.b[1] - b.a[1]) / lb];
    if (u[0] * v[0] + u[1] * v[1]).abs() < 3f64.to_radians().cos() {
        return false;
    }
    let across = |p: Pt| (-(p[0] - a.a[0]) * u[1] + (p[1] - a.a[1]) * u[0]).abs();
    let along = |p: Pt| (p[0] - a.a[0]) * u[0] + (p[1] - a.a[1]) * u[1];
    let tol = (a.width + b.width) / 2.0;
    let (t0, t1) = (along(b.a).min(along(b.b)), along(b.a).max(along(b.b)));
    across(b.a) < tol && across(b.b) < tol && t1 > 0.0 && t0 < la
}

/// A photo to read again at full size for saving: its place among those
/// shown, path, full ÷ loaded size, pre-edit, how to read it, hot pixels, trails.
type Reread = (usize, String, f64, PreEdit, LoadOptions, Arc<Vec<u32>>, Arc<Vec<Trail>>);

/// The copy of a photo for the screen, and its scale; a photo not much larger
/// serves as it (a half-size RAW: 120 photos of 10 MP keep 2.4 GB less).
/// A panorama image as the view shows it: As saved (the stretch of step 5, or
/// for a linear file the data brightened for the screen, measured on
/// `reference`), or a view mode of its own.
fn view_of(img: &Img, p: &Params, as_saved: bool, view: crate::finish::ViewStretch, linear: bool, reference: &Img) -> Img {
    use crate::finish::{display_view, Display, ViewStretch};
    match (as_saved, linear) {
        (true, false) => look(img, 1.0, p),
        (true, true) => display_view(img, ViewStretch { mode: Display::AutoStretch, ..Default::default() }, reference),
        (false, _) => display_view(img, view, reference),
    }
}

fn disp_of(img: &Arc<Img>) -> (Arc<Img>, f64) {
    let f = (DISP_MAX as f64 / img.w.max(img.h) as f64).min(1.0);
    if f < 0.6 { (Arc::new(resize(img, f)), f) } else { (img.clone(), 1.0) }
}

/// Corrections of one photo set by hand, on top of what the refinement found.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Correction {
    /// Turn about the photo's own centre (°, clockwise).
    pub roll: f64,
    /// Added to the lens distortion found for it (k1·r² + k2·r⁴).
    pub k1: f64,
    pub k2: f64,
    /// Added to its share of the vignetting correction: 0 = as the others,
    /// −1 = none, +1 = twice as strong.
    pub vig: f64,
}

impl Correction {
    pub fn is_none(&self) -> bool {
        *self == Correction::default()
    }
}

/// What plate solving made of a photo.
#[derive(Clone, Debug)]
pub enum Solved {
    /// Too much landscape in it.
    NotSky,
    Failed(String),
    Found(Arc<solve::Solution>),
}

impl Item {
    /// The camera's record of the shot, with the focal length measured by plate solving.
    pub fn shot_info(&self) -> ShotInfo {
        let mut s = self.shot;
        s.focal_px = self.solved.as_ref().and_then(|s| s.found()).map(|s| s.f);
        s
    }
}

impl Solved {
    fn found(&self) -> Option<&Arc<solve::Solution>> {
        match self {
            Solved::Found(s) => Some(s),
            _ => None,
        }
    }
}

pub type FeatKey = (usize, usize, u64, u64);

#[derive(Clone)]
pub struct PairRes {
    pub i: usize,
    pub j: usize,
    /// Matched points (shared: the undo history keeps many copies of the pairs).
    pub p1: Arc<Vec<Pt>>,
    pub p2: Arc<Vec<Pt>>,
    pub h: M3,
    pub inl: Arc<Vec<usize>>,
    pub ok: bool,
    /// Shown in the Pair menu (accepted, or matched on purpose).
    pub listed: bool,
    pub msg: String,
    /// Matched by star patterns (the sky may have turned between the two shots).
    pub stars: bool,
    /// Control points placed by hand: kept by a new matching run and never
    /// rejected by the global refinement.
    pub manual: bool,
}

#[derive(Clone)]
pub struct Placement {
    pub parent: Vec<Option<usize>>,
    pub order: Vec<usize>,
    pub comp: Vec<usize>,
    pub ref_: usize,
    pub members: Vec<usize>,
    pub g: Vec<M3>,
    pub f: f64,
    /// Each image's lens distortion as the refinement found it.
    pub lenses: Vec<Lens>,
    pub typical: Option<f64>,
    /// Turning of the sky found from the star pairs (°/hour), if any.
    pub sky_rate: Option<f64>,
    /// The sky's turning, to show all stars as at one moment (None: not known).
    pub sky: Option<SkyMotion>,
}

/// How the sky turned while the panorama was shot.
#[derive(Clone, Debug)]
pub struct SkyMotion {
    /// Axis × rad/s, in the reference image's frame.
    pub w: [f64; 3],
    /// Each image's capture time minus the common moment (s); NaN: show it as shot.
    pub dt: Vec<f64>,
}

/// The sky alignment of a render, before the missing sky maps are found.
struct SkyJob {
    g: Vec<Option<M3>>,
    maps: Vec<Option<Arc<SkyMap>>>,
    /// (index among the rendered images, item index, image) whose map is still needed.
    todo: Vec<(usize, usize, Arc<Img>)>,
}

impl SkyJob {
    /// Find the missing maps (sent back to be kept with the images) and finish.
    fn finish(mut self, tx: &Sender<Msg>) -> Arc<SkyAlign> {
        let found: Vec<(usize, usize, Arc<SkyMap>)> = crate::sys::map_in_memory(&self.todo, |t| stars::work_memory(&t.2), |(k, i, img)| (*k, *i, Arc::new(stars::sky_map(img))));
        if !found.is_empty() {
            let _ = tx.send(Msg::SkyMaps(found.iter().map(|(_, i, m)| (*i, m.clone())).collect()));
        }
        for (k, _, m) in found {
            self.maps[k] = Some(m);
        }
        Arc::new(SkyAlign { g: self.g, maps: self.maps })
    }
}

struct Preview {
    img: Img,
    tex: Option<egui::TextureHandle>,
    tex_key: (u64, u64, u64, u64),
    box_: (f64, f64, f64, f64),
    scale: f64,
    outlines: Vec<Vec<Pt>>,
    covered: Option<Bits>,
    /// The view it was rendered with: projection, focal length (px), yaw / pitch / roll (°).
    view: (Projection, f64, [f64; 3]),
}

/// The horizon found or marked, as directions in the reference camera's frame
/// (so it follows the view when pitch and roll change): the curve and its points.
struct HorizonLine {
    curve: Vec<nalgebra::Vector3<f64>>,
    points: Vec<nalgebra::Vector3<f64>>,
    ref_: usize,
}

#[derive(Clone, Debug)]
pub struct Params {
    pub det_px: usize,
    pub nkp: usize,
    pub thr: f64,
    pub denoise: f64,
    pub layout: Layout,
    pub cols: usize,
    pub snake: bool,
    pub ratio: f64,
    pub maxd: f64,
    pub tol: f64,
    pub mininl: usize,
    pub model: Model,
    pub refine: bool,
    /// What of the lens distortion the refinement fits.
    pub lens_fit: LensFit,
    /// Each image gets its own lens distortion in the refinement.
    pub lens_own: bool,
    pub proj: Projection,
    pub blend: Blend,
    pub focal: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    pub prev_px: usize,
    pub ev: f64,
    pub black: f64,
    pub mid: f64,
    pub white: f64,
    pub decoder: RawDecoder,
    pub half: bool,
    /// Load photos as stored, not turned upright by their orientation tag.
    pub ignore_orient: bool,
    pub unlinked: bool,
    /// Find the photos of the sky on the star catalogue (plate solving) and link them by their stars.
    pub solve: bool,
    /// Fill the empty areas of the panorama with made-up content (auto-complete).
    pub autofill: bool,
    /// Size of the saved panorama in % of the photos' full (camera) resolution.
    pub out_pct: f64,
    /// The photos' vignetting taken out (see `stitcher::vignette`; zeros: off).
    pub vignette: [f64; 3],
    /// Each photo's own gradient measured with the vignetting and taken out.
    pub tilts: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            det_px: 2000, nkp: 5000, thr: 0.001, denoise: 1.5, layout: Layout::All, cols: 5, snake: false, ratio: 0.8, maxd: 0.35,
            tol: 5.0, mininl: 20, model: Model::Homography, refine: true, lens_fit: LensFit::Radial, lens_own: false, proj: Projection::Cylindrical, blend: Blend::Smart, focal: 1.0,
            yaw: 0.0, pitch: 0.0, roll: 0.0, prev_px: 1800, ev: 0.0, black: 0.0, mid: 0.5, white: 1.0, decoder: RawDecoder::Auto, half: true, ignore_orient: false,
            unlinked: false, solve: true, autofill: false, out_pct: 100.0, vignette: [0.0; 3], tilts: true,
        }
    }
}

impl Params {
    /// The settings to match photos again whose features lie in the dark: weak
    /// corners, more of them, and looser (never tighter than the settings are).
    fn for_dark_photos(&self) -> Params {
        Params {
            nkp: self.nkp.max(8000),
            thr: self.thr.min(0.00001),
            denoise: self.denoise.min(0.5),
            maxd: self.maxd.max(0.38),
            tol: self.tol.max(8.0),
            mininl: self.mininl.min(12),
            ..self.clone()
        }
    }

    fn preset(&mut self, name: &str) -> &'static str {
        let (det, nkp, thr, den, ratio, maxd, tol, mininl, model, refine, proj, note) = match name {
            "day landscape" => (2000, 5000, 0.001, 0.5, 0.8, 0.35, 4.0, 20, Model::Homography, true, Projection::Cylindrical, tr("Daylight panorama, camera rotated in place.")),
            "handheld / phone / indoors" => (2000, 8000, 0.0007, 0.5, 0.8, 0.38, 8.0, 12, Model::Homography, true, Projection::Cylindrical, tr("Photos taken by hand (a phone, a camera without a tripod), also indoors or of things nearby: looser matching that allows for the hand's small shifts.")),
            "astro / night landscape" => (2000, 6000, 0.0035, 2.0, 0.85, 0.38, 5.0, 16, Model::Homography, true, Projection::Spherical, tr("Night or Milky Way panorama: more denoising, looser matching, spherical projection.")),
            "deep-sky mosaic" => (3000, 4000, 0.002, 0.75, 0.75, 0.3, 3.0, 12, Model::Similarity, false, Projection::Rectilinear, tr("Telescope mosaic: frames only shift and rotate. Use Auto stretch to see faint detail.")),
            "macro / microscope" => (2000, 5000, 0.001, 1.0, 0.8, 0.35, 3.0, 15, Model::Translation, false, Projection::Rectilinear, tr("Stage moved under a fixed camera: frames only shift.")),
            _ => (2500, 5000, 0.001, 0.5, 0.8, 0.35, 3.0, 20, Model::Affine, false, Projection::Rectilinear, tr("Flat object scanned or photographed in parts.")),
        };
        (self.det_px, self.nkp, self.thr, self.denoise, self.ratio, self.maxd, self.tol, self.mininl) = (det, nkp, thr, den, ratio, maxd, tol, mininl);
        // The exposure is left alone: a preset sets how to match and project, not
        // how bright the panorama is (that is the Exposure slider's, or Auto exposure's).
        (self.model, self.refine, self.proj, self.layout, self.blend) = (model, refine, proj, Layout::All, Blend::Smart);
        note
    }
    fn stretched(&self) -> bool {
        !(self.black == 0.0 && self.mid == 0.5 && self.white == 1.0)
    }
    /// Feature settings of an image detected at `scale`.
    fn featkey_at(&self, scale: f64) -> FeatKey {
        ((scale * 1e6).round() as usize, self.nkp, self.thr.to_bits(), self.denoise.to_bits())
    }
    /// Detection scale of each image: the detection size, and frames shot at
    /// another zoom resized so that every frame's pixels cover the same angle
    /// (otherwise their features do not compare).
    fn det_scales(&self, items: &[Item]) -> Vec<f64> {
        let rho = zoom(&items.iter().map(|it| it.shot_info()).collect::<Vec<_>>()).1;
        items.iter().zip(rho).map(|(it, r)| ((self.det_px as f64 / it.img.w.max(it.img.h) as f64).min(1.0) / r).min(2.0)).collect()
    }
}

const PRESETS: [&str; 6] = ["day landscape", "handheld / phone / indoors", "astro / night landscape", "deep-sky mosaic", "macro / microscope", "scan / flat document"]; // tr
/// The presets for the night sky (not offered in Day mode).
const NIGHT_PRESETS: [&str; 2] = ["astro / night landscape", "deep-sky mosaic"];

/// How a linear image is shown (and saved, except as FITS / XISF): exposure gain, then the stretch.
pub fn look(a: &Img, gain: f64, p: &Params) -> Img {
    let g = gain as f32;
    let b = if g == 1.0 { a.clone() } else { a.map(move |c| [c[0] * g, c[1] * g, c[2] * g]) };
    if p.stretched() { hist_stretch(&b, p.black, p.mid, p.white) } else { b }
}

enum Msg {
    Status(String),
    Loaded(Vec<Option<Item>>, Vec<String>),
    /// A sharper render of part of the view: key, image, box, scale, the
    /// preview it belongs to, and whether it is the last of its renders (a
    /// quick one comes first).
    Detail(u64, Img, (f64, f64, f64, f64), f64, u64, bool),
    DetailFailed,
    GridSky(u64, Option<(Bits, (f64, f64, f64, f64), f64)>),
    Detected(Vec<(usize, Arc<Features>, FeatKey)>),
    Matched { feats: Vec<(usize, Arc<Features>, FeatKey)>, stars: Vec<(usize, Arc<Vec<Pt>>)>, solved: Vec<(usize, Solved)>, pairs: Vec<PairRes>, layout: Option<Placement>, msg: String },
    Preview(Img, (f64, f64, f64, f64), f64, Vec<Vec<Pt>>, Option<Bits>),
    SkyMaps(Vec<(usize, Arc<SkyMap>)>),
    /// The vignetting found, for these photos (indices) in order.
    Vignetting(Vec<usize>, crate::stitcher::vignette::Vignetting),
    /// A photo pre-edited again: index, path, image, screen copy, its scale, pre-edit.
    PreApplied(usize, String, Arc<Img>, Arc<Img>, f64, PreEdit, Arc<Vec<u32>>, Arc<Vec<trails::Patch>>),
    /// Pre-editing done: photos pre-edited, those that could not be read.
    PreDone(usize, Vec<String>),
    /// Trails found: per photo (path) the new ones, and the photos searched.
    TrailsFound(Vec<(String, Vec<Trail>)>, usize),
    /// The selected photo as loaded (screen size), and pre-edited for the view.
    PreOrig(String, Arc<Img>),
    PreShown(String, u64, Arc<Img>),
    /// The panorama was written: its size (width, height), what to say about it.
    Saved((usize, usize), String),
    Error(String),
}

#[derive(PartialEq, Clone, Copy)]
enum ViewKind {
    Image,
    Pair,
    Pano,
}

/// Fewest rows of a band when the panorama is rendered in bands to save memory.
const BAND_MIN: f64 = 1024.0;

/// Memory per pixel of the finished panorama kept for saving: 8-bit for JPEG,
/// 16-bit for TIFF / PNG, 32-bit float for FITS / XISF.
fn out_bytes_per_px(ext: &str) -> f64 {
    match ext {
        "jpg" | "jpeg" | "bmp" => 3.0,
        "fits" | "fit" | "fts" | "xisf" => 12.0,
        _ => 6.0,
    }
}

/// The finished panorama as it is saved.
enum OutBuf {
    U8(Vec<u8>),
    U16(Vec<u16>),
    F32(Img),
}

/// Working size (longest side) of filling the empty areas: when saving, in the preview.
const FILL_WORK: usize = 1600;
const FILL_WORK_PREVIEW: usize = 800;

/// The panorama being saved, as the fill of its empty areas sees it.
struct BufCanvas<'a> {
    buf: &'a mut OutBuf,
    w: usize,
    h: usize,
}

impl crate::fill::Canvas for BufCanvas<'_> {
    fn size(&self) -> (usize, usize) {
        (self.h, self.w)
    }
    fn get(&self, y: usize, x: usize) -> [f32; 3] {
        let k = (y * self.w + x) * 3;
        match &*self.buf {
            OutBuf::U8(v) => [v[k] as f32 / 255.0, v[k + 1] as f32 / 255.0, v[k + 2] as f32 / 255.0],
            OutBuf::U16(v) => [v[k] as f32 / 65535.0, v[k + 1] as f32 / 65535.0, v[k + 2] as f32 / 65535.0],
            OutBuf::F32(img) => img.px[y * self.w + x],
        }
    }
    fn set(&mut self, y: usize, x: usize, c: [f32; 3]) {
        let k = (y * self.w + x) * 3;
        match self.buf {
            OutBuf::U8(v) => {
                for i in 0..3 {
                    v[k + i] = (c[i].clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
            OutBuf::U16(v) => {
                for i in 0..3 {
                    v[k + i] = (c[i].clamp(0.0, 1.0) * 65535.0).round() as u16;
                }
            }
            OutBuf::F32(img) => img.px[y * self.w + x] = c,
        }
    }
}

/// What saving the panorama needs (bytes), for the estimate and the check before saving.
struct SaveNeeds {
    w: f64,
    h: f64,
    w0: f64,
    h0: f64,
    nat: f64,
    reread: f64,
    per_px: f64,
    mem: f64,
    file: f64,
}

impl SaveNeeds {
    /// Whether it fits in the free memory and the disk holding `dir`; else what to do instead.
    /// `fresh`: query the system now (otherwise a value at most a few seconds old).
    fn check(&self, dir: &std::path::Path, fresh: bool) -> Result<(), String> {
        let (mem, disk) = if fresh { (available_memory(), available_disk(dir)) } else { crate::sys::free_cached(dir) };
        let free = mem - memory_reserve();
        if self.mem > free {
            // The largest output size that fits: without reading the RAWs again (up to their loaded size), or with.
            let area = self.w0 * self.h0 * self.per_px;
            let fit_loaded = ((free - self.reread).max(0.0) / area).sqrt().min(1.0) / self.nat * 100.0;
            let fit_full = ((free - self.reread).max(0.0) / area).sqrt() / self.nat * 100.0;
            let best = if fit_full > 100.0 / self.nat { fit_full } else { fit_loaded };
            let pct = (best / 5.0).floor() * 5.0;
            return Err(crate::trf!("Not enough memory: saving {}×{} px needs about {}, but only {} is free (keeping {} for the system). {}", self.w, self.h, gb(self.mem), gb(free.max(0.0)), gb(memory_reserve()), if pct >= 5.0 { crate::trf!("Lower “Output size” to {} % or less, or close other programs.", format!("{pct:.0}")) } else { tr("Close other programs, or stitch fewer images.").to_string() }));
        }
        if let Some(d) = disk {
            if self.file > d as f64 {
                return Err(crate::trf!("Not enough disk space: the file needs up to {}, but only {} is free in {}. Choose another folder, a smaller Output size or JPEG.", gb(self.file), gb(d as f64), dir.display()));
            }
        }
        Ok(())
    }
}

/// The crop frame being drawn on the panorama view, in output coordinates
/// (u0, u1, v0, v1), with the crop before and the drag going on (grip, frame at
/// its start, start point).
#[derive(Clone)]
struct CropEdit {
    frame: (f64, f64, f64, f64),
    before: Option<(f64, f64, f64, f64)>,
    drag: Option<(super::finish::CropGrip, (f64, f64, f64, f64), (f64, f64))>,
}

/// Control points placed by hand on two images (left `i`, right `j`), in each
/// image's pixels, as in PTGui: for pairs the matching missed or got wrong.
struct CpEdit {
    i: usize,
    j: usize,
    pts: Vec<(Pt, Pt)>,
    /// Points of one image waiting for their partners in the other, oldest first.
    waiting: Vec<Pt>,
    /// They are in the right image.
    waiting_right: bool,
    /// The points are stars (the sky may have turned between the shots).
    stars: bool,
    /// Clicks snap to the nearest star.
    snap: bool,
    va: View,
    vb: View,
}

/// Control points placed but not used yet, of an editor closed or moved on to
/// other images. By the files: the list may change meanwhile.
struct CpKept {
    files: (String, String),
    pts: Vec<(Pt, Pt)>,
    waiting: Vec<Pt>,
    waiting_right: bool,
    stars: bool,
}

/// Painting source masks: the image to use, the brush (screen px), and the
/// stroke being drawn (output coordinates; right button: erasing).
struct MaskEdit {
    src: usize,
    brush: f32,
    stroke: Vec<(f64, f64)>,
    erase: bool,
}

pub struct StitchTab {
    /// Saved panoramas handed to the Post-processing tab.
    pub to_finish: Vec<String>,
    /// The display mode of the views (Siril-like), or as processed (the stretch panel).
    disp_view: crate::finish::ViewStretch,
    disp_processed: bool,
    /// What the saved panorama holds: linear data or the stretched image (None: by the format).
    save_linear: Option<bool>,
    /// Hand the panorama being saved to the Post-processing tab when it is done.
    post_after: bool,
    /// The crop frame being drawn on the panorama view.
    crop_edit: Option<CropEdit>,
    /// Control points being placed by hand on two images.
    cp: Option<CpEdit>,
    cp_kept: Vec<CpKept>,
    /// Source masks being painted, and their tinted view (key, texture, numbers at their centres).
    mask_edit: Option<MaskEdit>,
    mask_tex: Option<(u64, Option<egui::TextureHandle>, Vec<(usize, f64, f64)>)>,
    /// The panorama being saved, and the last one saved.
    saving_to: Option<String>,
    last_pano: Option<String>,
    /// The running job: when it started and whether it is saving the panorama.
    job_t0: Option<std::time::Instant>,
    job_is_save: bool,
    /// Time spent loading, matching and previewing since the first image was added.
    work_secs: f64,
    /// What the panorama being saved is made of: images used, images loaded, cropped.
    save_meta: (usize, usize, bool),
    /// Summary of the last save.
    report: Option<super::JobReport>,
    /// A report has been scrolled to (the right column goes to its top when one arrives).
    report_seen: bool,
    items: Vec<Item>,
    pairs: Vec<PairRes>,
    layout: Option<Placement>,
    p: Params,
    sel: usize,
    ref_choice: Option<usize>,
    pairsel: usize,
    show_outliers: bool,
    overlays: bool,
    view: ViewKind,
    vstate: View,
    pano: Option<Preview>,
    crop: Option<(f64, f64, f64, f64)>,
    status: String,
    pathbox: String,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    busy: bool,
    preview_pending: bool,
    dialog: Option<(Receiver<Picked>, &'static str)>,
    tex_cache: HashMap<(String, u64), egui::TextureHandle>,
    drag: Option<(usize, (f64, f64), [f64; 2])>,
    /// Which controls are shown (night / day, simple / full); set by the window.
    pub show: super::Show,
    /// "Show" was clicked on the line of hidden night settings: the window switches to Night.
    pub want_night: bool,
    /// File type of “Save full resolution…” (None = automatic).
    save_format: Option<&'static str>,
    /// Multi-selection in the image list (always contains `sel` when there are images).
    selected: std::collections::BTreeSet<usize>,
    /// The message to show when the preview being rendered arrives (instead of “Preview ready”).
    note_after: Option<String>,
    undo: Vec<(Snap, String)>,
    redo: Vec<(Snap, String)>,
    committed: Option<(u64, Snap)>,
    pending: Option<(u64, std::time::Instant)>,
    project: Option<String>,
    /// Fingerprint of the state last saved to (or opened from) a project file.
    saved_fp: Option<u64>,
    pending_project: Option<ProjData>,
    pano_version: u64,
    detail: Option<Detail>,
    detail_req: Option<(u64, std::time::Instant)>,
    detail_busy: bool,
    /// Set when the view moved on during a detail render: its full pass is skipped.
    detail_moved: Arc<std::sync::atomic::AtomicBool>,
    /// The key of the detail being rendered.
    detail_inflight: Option<u64>,
    /// The view of the preview being rendered (see `Preview::view`).
    rendering_view: (Projection, f64, [f64; 3]),
    /// The horizon found by Auto horizon or marked by hand, drawn on the panorama.
    horizon: Option<HorizonLine>,
    /// Points of the horizon being marked by hand (output coordinates).
    horizon_edit: Option<Vec<Pt>>,
    /// "Centre a point": the next click on the panorama sets yaw and pitch so it is in the centre.
    centre_pick: bool,
    /// Where the panorama was last drawn (screen rect, zoom, centre), for the tests' clicks.
    shown_at: Option<(egui::Rect, f32, egui::Vec2)>,
    /// A plain grid of lines over the view, to judge what is straight (issue #4).
    view_grid: bool,
    /// Show the sky's coordinates (RA / Dec grid and names) on the panorama.
    sky_grid: bool,
    /// What the sky grid shows.
    grid: GridOpts,
    /// The open sky of the preview (for the grid), and whether it is being made.
    grid_sky: Option<GridSky>,
    grid_sky_busy: bool,
    /// The sky's fit to the shown preview (`pano_version`, `sky_mapping()`),
    /// made once per preview rather than in every frame.
    grid_fit: Option<(u64, Option<(M3, f64, usize)>)>,
    /// Pre-edits of the photos, and the group being edited (None: all photos).
    pre: PreEdits,
    pre_sel: Option<usize>,
    /// The "Pre-edit photos" section is open: the selected photo shows its pre-edit.
    pre_open: bool,
    pre_view: Option<PreView>,
    /// Photos being read for `pre_view` (one at a time: clicking through the
    /// list must not decode many RAW files at once).
    pre_loads: Arc<AtomicUsize>,
    /// The trails section is open (the Image view shows the trails), a trail
    /// is being drawn there (its width, and where the drag began).
    trails_open: bool,
    /// The Image view shows the photo as fixed, without the trails' marks.
    trails_fixed: bool,
    trail_draw: bool,
    trail_width: f64,
    trail_drag: Option<Pt>,
    /// How much the saved panorama enlarges the photos (see
    /// `render::enlargement`), for the settings it was measured with.
    enl: Option<(u64, Option<(f64, f64)>)>,
    /// Day mode: Auto exposure on the first preview of JPEG / phone photos (a choice).
    auto_ev: bool,
    /// Even out by itself after matching (see `even_out_now`).
    auto_even: bool,
    /// The photos' brightness and colour factors came from Even out (so a new
    /// match may redo them), not by hand.
    even_auto: bool,
    /// The yaw set by `uncut_view` (0: none), not by the user.
    auto_yaw: f64,
    /// The first preview's automatic exposure or stretch was done (for these photos).
    auto_done: bool,
}

/// The selected photo shown with the pre-edit being set (before Apply).
struct PreView {
    path: String,
    /// The photo as loaded, at the size of the screen copy (None: being read).
    orig: Option<Arc<Img>>,
    /// Its reading has started.
    requested: bool,
    /// The pre-edit being worked out for it.
    computing: Option<u64>,
    /// The result: (pre-edit, look) it was made with, and its texture.
    tex: Option<((u64, u64), egui::TextureHandle)>,
    img: Option<(u64, Arc<Img>)>,
}

/// What the sky grid shows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GridOpts {
    eq: bool,
    altaz: bool,
    figures: bool,
    const_names: bool,
    borders: bool,
    labels: bool,
    /// Catalogue names (α Persei, M31) instead of proper names (Mirfak, Andromeda Galaxy).
    catalogue: bool,
    /// Also over the foreground (else only where the photos show the sky).
    ground: bool,
}

impl Default for GridOpts {
    fn default() -> Self {
        GridOpts { eq: true, altaz: false, figures: true, const_names: true, borders: false, labels: true, catalogue: false, ground: false }
    }
}

/// Where a preview shows open sky, at a reduced size of it.
struct GridSky {
    /// The preview it belongs to (`pano_version`).
    key: u64,
    mask: Bits,
    box_: (f64, f64, f64, f64),
    scale: f64,
}

struct Detail {
    /// The preview it was rendered for (`pano_version`).
    ver: u64,
    tex: egui::TextureHandle,
    tex_key: (u64, u64, u64, u64),
    img: Img,
    box_: (f64, f64, f64, f64),
    scale: f64,
}

/// The state that undo / redo restores (images are never modified, so it is small).
#[derive(Clone)]
struct Snap {
    items: Vec<Item>,
    pairs: Vec<PairRes>,
    ref_choice: Option<usize>,
    layout: Option<Placement>,
    crop: Option<(f64, f64, f64, f64)>,
    p: Params,
    pre: PreEdits,
}

/// A project file being opened: applied once its images are loaded.
struct ProjData {
    path: String,
    offsets: Vec<([f64; 2], f64, [f64; 2])>,
    /// Colour factors of each record (see `Item::colour`).
    colours: Vec<[f64; 3]>,
    corrs: Vec<Correction>,
    masks: Vec<Vec<MaskDab>>,
    trails: Vec<Vec<Trail>>,
    missing: Vec<String>,
    pairs: Vec<PairRes>,
    reference: Option<usize>,
    crop: Option<(f64, f64, f64, f64)>,
}

pub const PROJECT_EXT: &str = ".ppr";
/// Projects written now. 2: the matched pairs packed (`matchpack`); 1 (to v0.5) had them as text.
const PROJECT_VERSION: i64 = 2;
/// The extension of projects saved before v0.5; they still open, and re-saving one keeps its name.
pub const OLD_PROJECT_EXT: &str = ".panoproj";

/// Whether a path names a panorama project (new or old extension).
pub fn is_project(path: &str) -> bool {
    let l = path.to_lowercase();
    l.ends_with(PROJECT_EXT) || l.ends_with(OLD_PROJECT_EXT)
}

/// The numeric settings by the names used in project files and undo labels.
fn sliders(p: &mut Params) -> Vec<(&'static str, f64, Box<dyn FnMut(&mut Params, f64)>)> {
    macro_rules! s {
        ($n:expr, $f:ident, $t:ty) => {
            ($n, p.$f as f64, Box::new(|q: &mut Params, v: f64| q.$f = v as $t) as Box<dyn FnMut(&mut Params, f64)>)
        };
    }
    vec![
        s!("Detection size (px)", det_px, usize), s!("Max keypoints", nkp, usize), s!("Corner threshold", thr, f64), // tr
        s!("Denoise (σ px)", denoise, f64), s!("Grid columns", cols, usize), s!("Ratio test", ratio, f64), // tr
        s!("Max distance", maxd, f64), s!("RANSAC tol. (px)", tol, f64), s!("Min. inliers", mininl, usize), // tr
        s!("Focal (× auto)", focal, f64), s!("Yaw (°)", yaw, f64), s!("Pitch (°)", pitch, f64), s!("Roll (°)", roll, f64), // tr
        s!("Preview size", prev_px, usize), s!("Exposure", ev, f64), s!("Black point", black, f64), s!("Midtones", mid, f64), // tr
        s!("White point", white, f64), s!("Output size (%)", out_pct, f64), // tr
    ]
}

fn layout_name(l: Layout) -> &'static str {
    match l {
        Layout::All => "all pairs",
        Layout::Sequential => "sequential",
        Layout::Grid => "grid",
    }
}

fn fmt_num(v: f64) -> String {
    let r = (v * 10000.0).round() / 10000.0;
    if r == r.round() { format!("{}", r as i64) } else { format!("{r}") }
}

fn hash_of(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// What changed from state a to state b (for the undo labels).
fn describe(a: &Snap, b: &Snap) -> String {
    let pa: Vec<&str> = a.items.iter().map(|i| i.path.as_str()).collect();
    let pb: Vec<&str> = b.items.iter().map(|i| i.path.as_str()).collect();
    if pa != pb {
        return if pb.len() > pa.len() { tr("add images") } else if pb.len() < pa.len() { tr("remove images") } else { tr("reorder images") }.into();
    }
    if a.items.iter().zip(&b.items).any(|(x, y)| x.offset != y.offset) {
        return tr("move images").into();
    }
    if a.items.iter().zip(&b.items).any(|(x, y)| x.gain != y.gain || x.colour != y.colour) {
        return tr("brightness").into();
    }
    if a.items.iter().zip(&b.items).any(|(x, y)| x.tilt != y.tilt) || a.p.tilts != b.p.tilts {
        return tr("gradients per photo").into();
    }
    if a.items.iter().zip(&b.items).any(|(x, y)| x.corr.roll != y.corr.roll) {
        return tr("turn an image").into();
    }
    if a.items.iter().zip(&b.items).any(|(x, y)| x.corr.vig != y.corr.vig) {
        return tr("an image's vignetting").into();
    }
    if a.items.iter().zip(&b.items).any(|(x, y)| x.corr != y.corr) {
        return tr("an image's lens distortion").into();
    }
    if a.items.iter().zip(&b.items).any(|(x, y)| x.mask != y.mask) {
        return tr("source mask").into();
    }
    if a.pre != b.pre || a.items.iter().zip(&b.items).any(|(x, y)| x.pre != y.pre) {
        return tr("pre-edits").into();
    }
    let (mut qa, mut qb) = (a.p.clone(), b.p.clone());
    for ((n, x, _), (_, y, _)) in sliders(&mut qa).into_iter().zip(sliders(&mut qb)) {
        if x != y {
            return format!("{} {} → {}", tr(n), fmt_num(x), fmt_num(y));
        }
    }
    let menus = [
        (tr("Pairs"), layout_name(a.p.layout), layout_name(b.p.layout)),
        (tr("Model"), a.p.model.name(), b.p.model.name()),
        (tr("Lens distortion"), a.p.lens_fit.name(), b.p.lens_fit.name()),
        (tr("Projection"), a.p.proj.name(), b.p.proj.name()),
        (tr("Blend"), a.p.blend.name(), b.p.blend.name()),
    ];
    for (n, x, y) in menus {
        if x != y {
            return format!("{n} → {}", tr(y));
        }
    }
    for (n, x, y) in [(tr("snake"), a.p.snake, b.p.snake), (tr("refine"), a.p.refine, b.p.refine), (tr("distortion per image"), a.p.lens_own, b.p.lens_own), (tr("plate solving"), a.p.solve, b.p.solve), (tr("fill empty areas"), a.p.autofill, b.p.autofill), (tr("show unlinked images"), a.p.unlinked, b.p.unlinked)] {
        if x != y {
            return format!("{n} {}", if y { tr("on") } else { tr("off") });
        }
    }
    if a.p.vignette != b.p.vignette {
        return tr("vignetting").into();
    }
    if a.crop != b.crop {
        return if b.crop.is_none() { tr("uncrop") } else { tr("crop") }.into();
    }
    if a.ref_choice != b.ref_choice {
        return tr("reference image").into();
    }
    tr("matching / pairs").into()
}

impl Default for StitchTab {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            items: vec![], pairs: vec![], layout: None, p: Params::default(), sel: 0, ref_choice: None, pairsel: 0, show_outliers: true,
            overlays: true, view: ViewKind::Image, vstate: View::default(), pano: None, crop: None,
            status: tr("Add images to begin (any order).").into(), pathbox: String::new(), tx, rx, busy: false, preview_pending: false,
            dialog: None, tex_cache: HashMap::new(), drag: None, show: Default::default(), want_night: false,  save_format: None, selected: Default::default(), note_after: None, undo: vec![], redo: vec![], committed: None, pending: None, saved_fp: None, to_finish: vec![], disp_view: Default::default(), disp_processed: true, save_linear: None, post_after: false, crop_edit: None, cp: None, cp_kept: vec![], mask_edit: None, mask_tex: None, saving_to: None, last_pano: None, job_t0: None, job_is_save: false, work_secs: 0.0, save_meta: (0, 0, false), report: None, report_seen: false,
            project: None, pending_project: None, pano_version: 0, detail: None, detail_req: None, detail_busy: false, detail_moved: Default::default(), detail_inflight: None,
            rendering_view: (Projection::Cylindrical, 1.0, [0.0; 3]), horizon: None, horizon_edit: None, centre_pick: false, shown_at: None, view_grid: false, sky_grid: false, grid: GridOpts::default(), grid_sky: None, grid_sky_busy: false, grid_fit: None,
            pre: PreEdits::default(), pre_sel: None, pre_open: false, pre_view: None, pre_loads: Arc::new(AtomicUsize::new(0)), trails_open: false, trails_fixed: false, trail_draw: false, trail_width: 8.0, trail_drag: None, enl: None, auto_ev: true, auto_even: true, even_auto: false, auto_yaw: 0.0, auto_done: false,
        }
    }
}

/// Zoom groups (images shot at the same focal length; the most common one is
/// group 0) and each image's focal length ÷ that of group 0. Images without a
/// recorded focal length count as group 0.
pub fn zoom(shots: &[ShotInfo]) -> (Vec<usize>, Vec<f64>) {
    let key = |s: &ShotInfo| s.focal_mm.map(|f| (f * 10.0).round() as i64);
    let mut count: HashMap<i64, usize> = HashMap::new();
    for k in shots.iter().filter_map(key) {
        *count.entry(k).or_insert(0) += 1;
    }
    let Some(mode) = count.iter().max_by_key(|(k, c)| (**c, -**k)).map(|(k, _)| *k) else {
        let (mut grp, mut rho) = (vec![0; shots.len()], vec![1.0; shots.len()]);
        solved_focal(shots, &mut grp, &mut rho);
        return (grp, rho);
    };
    let mut keys: Vec<i64> = count.keys().copied().filter(|&k| k != mode).collect();
    keys.sort_unstable();
    let grp = shots.iter().map(|s| key(s).filter(|&k| k != mode).map(|k| 1 + keys.iter().position(|&x| x == k).unwrap()).unwrap_or(0)).collect();
    let mut rho: Vec<f64> = shots.iter().map(|s| key(s).map(|k| k as f64 / mode as f64).unwrap_or(1.0)).collect();
    let mut grp: Vec<usize> = grp;
    solved_focal(shots, &mut grp, &mut rho);
    (grp, rho)
}

/// Photos found on the star catalogue: their focal lengths are measured (a
/// zoom lens that crept between them, all tagged "16 mm"), so they form one
/// group of their own with those exact ratios.
fn solved_focal(shots: &[ShotInfo], grp: &mut [usize], rho: &mut [f64]) {
    let solved: Vec<usize> = (0..shots.len()).filter(|&i| shots[i].focal_px.is_some()).collect();
    if solved.is_empty() {
        return;
    }
    // Their scale in units of group 0's focal length (as the EXIF ratios have it).
    let base = |set: Vec<usize>| crate::image::median_f64(set.iter().map(|&i| shots[i].focal_px.unwrap() / rho[i]));
    let in0: Vec<usize> = solved.iter().copied().filter(|&i| grp[i] == 0).collect();
    let f0 = if in0.is_empty() { base(solved.clone()) } else { base(in0) };
    let sg = grp.iter().copied().max().unwrap_or(0) + 1;
    for &i in &solved {
        rho[i] = shots[i].focal_px.unwrap() / f0;
        grp[i] = sg;
    }
}

/// Focal length (px) of zoom group 0, from accepted pairs within one zoom group.
/// Pairs of photos of the sky from their plate solutions: every two solved
/// photos that share enough identified stars, linked by them.
fn catalogue_pairs(sols: &[Option<Arc<solve::Solution>>], sizes: &[(usize, usize)], f0: f64, rho: &[f64]) -> Vec<PairRes> {
    let n = sols.len();
    let mut out = Vec::new();
    for i in 0..n {
        let Some(a) = &sols[i] else { continue };
        for j in i + 1..n {
            let Some(b) = &sols[j] else { continue };
            let (p1, p2) = solve::common_stars(a, b);
            if p1.len() < stars::MIN_STARS {
                continue;
            }
            let Some(h) = stars::rotation_from_points(&p1, &p2, sizes[i], sizes[j], f0 * rho[i], f0 * rho[j]) else { continue };
            let nm = p1.len();
            let err = p1.iter().zip(&p2).map(|(x, y)| reproj_err(&h, *y, *x)).sum::<f64>() / nm as f64;
            let msg = crate::trf!("Pair {}–{} (star catalogue): {} stars identified in both, mean error {} px", i + 1, j + 1, nm, format!("{err:.2}"));
            out.push(PairRes { i, j, p1: Arc::new(p1), p2: Arc::new(p2), h, inl: Arc::new((0..nm).collect()), ok: true, listed: true, msg, stars: true, manual: false });
        }
    }
    out
}

fn group_focal(pairs: &[PairRes], sizes: &[(usize, usize)], grp: &[usize], rho: &[f64]) -> Option<f64> {
    let cs = |i: usize| [(sizes[i].1 as f64 + 1.0) / 2.0, (sizes[i].0 as f64 + 1.0) / 2.0];
    let est: Vec<f64> = pairs
        .iter()
        .filter(|q| q.ok && grp[q.i] == grp[q.j])
        .filter_map(|q| estimate_focal(&[(q.h, cs(q.i), cs(q.j))]).map(|f| f / rho[q.i]))
        .collect();
    (!est.is_empty()).then(|| crate::image::median_f64(est))
}

/// Image numbers for a message, counted from 1: "3, 45–51" for [2, 44, …, 50] (sorted).
fn ranges(v: &[usize]) -> String {
    let mut out: Vec<String> = Vec::new();
    for run in v.chunk_by(|a, b| a + 1 == *b) {
        let (a, b) = (run[0] + 1, run[run.len() - 1] + 1);
        if run.len() > 2 {
            out.push(format!("{a}–{b}"));
        } else {
            out.extend(run.iter().map(|i| (i + 1).to_string()));
        }
    }
    out.join(", ")
}

fn center(img: &Img) -> Pt {
    [(img.w as f64 + 1.0) / 2.0, (img.h as f64 + 1.0) / 2.0]
}

/// Whether nearly all the points of a pair lie in the sky part of both photos.
fn mostly_sky(q: &PairRes, a: &Bits, b: &Bits, sizes: &[(usize, usize)]) -> bool {
    let (ia, ib) = (stars::in_sky(a, &q.p1, sizes[q.i].0, sizes[q.i].1), stars::in_sky(b, &q.p2, sizes[q.j].0, sizes[q.j].1));
    q.inl.iter().filter(|&&k| ia[k] && ib[k]).count() as f64 >= 0.9 * q.inl.len() as f64
}

/// Match two photos by their features.
fn feature_pair(i: usize, j: usize, a: &Features, b: &Features, sizes: &[(usize, usize)], p: &Params, listed: bool) -> PairRes {
    let (p1, p2) = match_pair(a, b, p.ratio, p.maxd);
    let name = crate::trf!("Pair {}–{} ({})", i + 1, j + 1, tr(p.model.name()));
    match ransac(&p2, &p1, p.model, 2000, p.tol) {
        Ok((h, inl)) => {
            let nf = matches_in_overlap(&h, &p1, &p2, sizes[i], sizes[j]);
            let (ok, why) = accept_pair(nf, inl.len(), &h, sizes[j].0, sizes[j].1, p.mininl, &inl.iter().map(|&k| p2[k]).collect::<Vec<_>>());
            let err = inl.iter().map(|&k| reproj_err(&h, p2[k], p1[k])).sum::<f64>() / inl.len().max(1) as f64;
            let msg = crate::trf!("{}: {} matches, {} inliers ({}%), mean error {} px{}", name, p1.len(), inl.len(), 100 * inl.len() / p1.len().max(1), format!("{err:.2}"), if ok { String::new() } else { crate::trf!("\nREJECTED: {}.", tr_msg(&why)) });
            PairRes { i, j, p1: Arc::new(p1), p2: Arc::new(p2), h, inl: Arc::new(inl), ok, listed: listed || ok, msg, stars: false, manual: false }
        }
        Err(e) => PairRes { i, j, p1: Arc::new(p1), p2: Arc::new(p2), h: M3::zeros(), inl: Arc::new(vec![]), ok: false, listed, msg: crate::trf!("{} FAILED: {}", name, tr_msg(&e)), stars: false, manual: false },
    }
}

/// What a pair placed by hand weighs in the refinement: as much as three full
/// automatic pairs (60 points each), so it decides where they disagree, and
/// those that agree with it still add their precision.
const HAND_WEIGHT: f64 = 200.0;
/// Points placed by hand further off than this (px) are not where the user put
/// them; a careful click is 1–2 px off.
const HAND_ERROR: f64 = 3.0;

/// How well the points of a pair placed by hand fit each other (mean, px), with
/// the focal lengths and lenses of placement `b`: large when one is misplaced.
fn hand_error(q: &PairRes, b: &BundleResult, cs: &[Pt], ref_: usize) -> f64 {
    let focal = |i: usize| b.f * b.focal[i] / b.focal[ref_];
    let ray = |i: usize, p: Pt| {
        let (x, y) = undistort(p[0], p[1], cs[i], b.lens[i]);
        (inv(&kmat(focal(i), cs[i])) * nalgebra::Vector3::new(x, y, 1.0)).normalize()
    };
    let a: Vec<_> = q.inl.iter().map(|&t| ray(q.i, q.p1[t])).collect();
    let c: Vec<_> = q.inl.iter().map(|&t| ray(q.j, q.p2[t])).collect();
    let r = stars::kabsch(&a, &c);
    a.iter().zip(&c).map(|(a, c)| (r * c).cross(a).norm().atan2((r * c).dot(a)) * focal(q.i)).sum::<f64>() / a.len().max(1) as f64
}

/// Placement from the accepted pairs: spanning tree, reference image, transforms
/// and (optionally) the global refinement. Pairs that do not fit the refined
/// solution are rejected and the placement is redone (up to 3 times).
pub fn relayout(sizes: &[(usize, usize)], shots: &[ShotInfo], pairs: &mut [PairRes], ref_choice: Option<usize>, p: &Params) -> (Option<Placement>, String) {
    let n = sizes.len();
    if n == 0 {
        return (None, String::new());
    }
    let shots: Vec<ShotInfo> = (0..n).map(|i| shots.get(i).copied().unwrap_or_default()).collect();
    let (grp, rho) = zoom(&shots);
    let cs: Vec<Pt> = sizes.iter().map(|&(h, w)| [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0]).collect();
    let mut nrej = 0;
    let mut told = String::new();
    for pass in 0..4 {
        let e: Vec<usize> = (0..pairs.len()).filter(|&k| pairs[k].ok).collect();
        // The links the placement starts from (and, without the refinement, rests
        // on): the strongest ones, those placed by hand before all others.
        let adj = spanning_tree(n, &e.iter().map(|&k| (pairs[k].i, pairs[k].j, pairs[k].inl.len() as f64 + if pairs[k].manual { 1e9 } else { 0.0 })).collect::<Vec<_>>());
        let ref_ = ref_choice.filter(|&r| r < n).unwrap_or(if e.is_empty() { n.div_ceil(2) - 1 } else { tree_center(&adj) });
        let roots: Vec<usize> = std::iter::once(ref_).chain(0..n).collect();
        let (parent, order, comp) = walk_tree(&adj, &roots);
        let members: Vec<usize> = (0..n).filter(|&i| comp[i] == comp[ref_]).collect();
        let hd: HashMap<(usize, usize), M3> = e.iter().map(|&k| ((pairs[k].i, pairs[k].j), pairs[k].h)).collect();
        // Focal length of the reference image (its zoom group's, from pairs within one group).
        let f = group_focal(pairs, sizes, &grp, &rho).map(|f| f * rho[ref_])
            .or_else(|| estimate_focal(&e.iter().map(|&k| (pairs[k].h, cs[pairs[k].i], cs[pairs[k].j])).collect::<Vec<_>>()))
            .unwrap_or(sizes[ref_].0.max(sizes[ref_].1) as f64);
        let mut g = place(&hd, &parent, &order, ref_, &sizes.iter().map(|s| s.1).collect::<Vec<_>>());
        let (mut f, mut typical, mut sky_rate, mut sky) = (f, None, None, None);
        let mut lenses: Vec<Lens> = (0..n).map(|i| Lens::new(0.0, 0.0, f * rho[i] / rho[ref_])).collect();
        if p.refine && p.model == Model::Homography && members.len() > 1 {
            let m: Vec<MatchSet> = e.iter().map(|&k| { let pr = &pairs[k]; (pr.i, pr.j, pr.inl.iter().map(|&q| pr.p1[q]).collect(), pr.inl.iter().map(|&q| pr.p2[q]).collect()) }).collect();
            let opts = BundleOpts {
                group: grp.clone(),
                focal: rho.iter().map(|r| r / rho[ref_]).collect(),
                time: shots.iter().map(|s| s.time.unwrap_or(f64::NAN)).collect(),
                sky: e.iter().map(|&k| pairs[k].stars).collect(),
                poly: p.lens_fit == LensFit::Poly,
                per_image: p.lens_own,
                by_hand: vec![],
            };
            // Of the pairs placed by hand, only those whose points fit each other may decide.
            let fit = |weight: f64, clear: &[usize]| {
                let o = BundleOpts { by_hand: (0..e.len()).map(|q| if clear.contains(&q) { weight } else { 0.0 }).collect(), ..opts.clone() };
                let b = bundle_adjust_with(&g, &cs, ref_, f, &members, &m, 40, p.tol, 60, p.lens_fit != LensFit::Off, &o);
                let fin: Vec<f64> = b.med.iter().copied().filter(|v| v.is_finite()).collect();
                let typ = if fin.is_empty() { 0.0 } else { crate::image::median_f64(fin) };
                (b, typ)
            };
            // Points placed by hand decide (issue #10), if they fit each other: seen
            // with the focal lengths and lenses the automatic pairs alone give.
            let mut clear: Vec<usize> = (0..e.len()).filter(|&q| pairs[e[q]].manual && pairs[e[q]].inl.len() > 1).collect();
            let (mut b, mut typ) = fit(0.0, &[]);
            if !clear.is_empty() {
                clear.retain(|&q| hand_error(&pairs[e[q]], &b, &cs, ref_) <= 2.0 * (2.0 * typ).max(HAND_ERROR));
                if !clear.is_empty() {
                    (b, typ) = fit(HAND_WEIGHT, &clear);
                }
            }
            // Reject pairs far off the common solution, or clearly worse than typical while resting on few inliers.
            let weak = 2 * p.mininl;
            let mut bad: Vec<usize> = (0..e.len())
                .filter(|&q| !pairs[e[q]].manual && b.med[q].is_finite() && (b.med[q] > (4.0 * p.tol).max(8.0) || (b.med[q] > (3.0 * typ).max(2.0 * p.tol) && pairs[e[q]].inl.len() < weak)))
                .collect();
            // Near ground shifts between the shots (parallax), so the links of a photo
            // of it may disagree with each other. Where all of them would go, its
            // strongest stays, if it is no chance match: better placed by one than left out.
            // (Photos tied to each other by hand count as one here.)
            let mut tied: Vec<usize> = (0..n).collect();
            for &k in e.iter().filter(|&&k| pairs[k].manual) {
                let (a, c) = (tied[pairs[k].i], tied[pairs[k].j]);
                tied.iter_mut().filter(|t| **t == c).for_each(|t| *t = a);
            }
            for i in 0..n {
                let of = |q: usize| !pairs[e[q]].manual && (tied[pairs[e[q]].i] == i || tied[pairs[e[q]].j] == i);
                if (0..e.len()).any(|q| of(q) && !bad.contains(&q)) {
                    continue;
                }
                let best = bad.iter().copied().filter(|&q| of(q)).max_by_key(|&q| pairs[e[q]].inl.len());
                if let Some(b) = best.filter(|&q| pairs[e[q]].inl.len() >= STRONG_INLIERS) {
                    bad.retain(|&q| q != b);
                }
            }
            if pass < 3 && !bad.is_empty() {
                for &q in &bad {
                    let pr = &mut pairs[e[q]];
                    pr.ok = false;
                    pr.msg = crate::trf!("Pair {}–{} REJECTED by the global refinement: it is off by {} px from all other pairs, so it is probably a false match (or something moved). Re-match it to try again.", pr.i + 1, pr.j + 1, format!("{:.1}", b.med[q]));
                }
                nrej += bad.len();
                continue;
            }
            typical = Some(typ);
            // How well the points placed by hand fit in the end.
            if let Some(q) = (0..e.len()).filter(|&q| pairs[e[q]].manual && b.med[q].is_finite()).max_by(|&x, &y| b.med[x].total_cmp(&b.med[y])) {
                let (pr, off) = (&pairs[e[q]], format!("{:.1}", b.med[q]));
                told = if b.med[q] <= (2.0 * typ).max(HAND_ERROR) {
                    crate::trf!(" Your control points fit within {} px.", off)
                } else {
                    crate::trf!(" Your control points of pair {}–{} are {} px off in the panorama: check that each one marks the same thing in both photos, and discard a wrong pair of these photos.", pr.i + 1, pr.j + 1, off)
                };
            }
            g = b.g;
            f = b.f;
            lenses = b.lens;
            // The sky turns 15.04°/hour; far from that, the fit did not find it (too few loops of star and ground pairs).
            let rate = |w: &[f64; 3]| nalgebra::Vector3::new(w[0], w[1], w[2]).norm().to_degrees() * 3600.0;
            let found = b.sky.filter(|w| (10.0..20.0).contains(&rate(w)));
            sky_rate = found.as_ref().map(rate);
            if let Some(w) = found {
                // Turn the stars of every image with star pairs back to the middle moment of those images.
                let mut starry = vec![false; n];
                for &k in &e {
                    if pairs[k].stars {
                        starry[pairs[k].i] = true;
                        starry[pairs[k].j] = true;
                    }
                }
                let ts: Vec<f64> = (0..n).filter(|&i| starry[i]).filter_map(|i| shots[i].time).collect();
                if !ts.is_empty() {
                    let t0 = crate::image::median_f64(ts);
                    let dt = (0..n).map(|i| if starry[i] { shots[i].time.map(|t| t - t0).unwrap_or(f64::NAN) } else { f64::NAN }).collect();
                    sky = Some(SkyMotion { w, dt });
                }
            }
        }
        let g = park_unlinked(g, &parent, &order, &comp, ref_, &members, f, &cs, sizes[ref_]);
        let mut note = if nrej == 0 { String::new() } else { crate::trf!(" Rejected {} pair(s) that did not fit the others.", nrej) };
        let mm: Vec<f64> = members.iter().filter_map(|&i| shots[i].focal_mm).collect();
        let (lo, hi) = (mm.iter().copied().fold(f64::MAX, f64::min), mm.iter().copied().fold(f64::MIN, f64::max));
        if hi > lo {
            note += &crate::trf!(" The zoom changed between the shots ({}–{} mm): each focal length was fitted on its own.", format!("{lo}"), format!("{hi}"));
        }
        note += &told;
        if let Some(r) = sky_rate {
            note += &crate::trf!(" Star pairs used; the sky turned {}°/hour between the shots.", format!("{r:.1}"));
        }
        return (Some(Placement { parent, order, comp, ref_, members, g, f, lenses, typical, sky_rate, sky }), note);
    }
    (None, String::new())
}

/// Move each group of images not linked to the reference into a row below the panorama.
#[allow(clippy::too_many_arguments)]
fn park_unlinked(mut g: Vec<M3>, parent: &[Option<usize>], order: &[usize], comp: &[usize], ref_: usize, members: &[usize], f: f64, cs: &[Pt], refsize: (usize, usize)) -> Vec<M3> {
    let roots: Vec<usize> = order.iter().copied().filter(|&v| parent[v].is_none() && comp[v] != comp[ref_]).collect();
    if roots.is_empty() {
        return g;
    }
    let kr = inv(&kmat(f, cs[ref_]));
    let pitch = |g: &[M3], i: usize| { let d = kr * g[i] * nalgebra::Vector3::new(cs[i][0], cs[i][1], 1.0); d[1].atan2(d[0].hypot(d[2])) };
    let (h, w) = (refsize.0 as f64, refsize.1 as f64);
    let (vfov, hfov) = (2.0 * (h / 2.0 / f).atan(), 2.0 * (w / 2.0 / f).atan());
    let p0 = (members.iter().map(|&i| pitch(&g, i)).fold(f64::MIN, f64::max) + 1.1 * vfov).min(80f64.to_radians());
    for (k, &r) in roots.iter().enumerate() {
        let yaw = (k as f64 - (roots.len() as f64 - 1.0) / 2.0) * 1.1 * hfov;
        let m = rotation_h(yaw, p0, f, cs[ref_], 0.0) * inv(&g[r]);
        for &v in order {
            if comp[v] == comp[r] {
                let gv = m * g[v];
                g[v] = gv / gv.determinant().cbrt();
            }
        }
    }
    g
}

/// From this difference on (EV) a step between two photos shows in a smooth sky.
const UNEVEN_EV: f64 = 0.15;

/// The largest change of brightness and of colour (EV) among `even_out_factors`.
fn most_uneven(c: &[(f64, [f64; 3])]) -> (f64, f64) {
    c.iter().fold((0.0, 0.0), |(e, k), (g, colour)| (g.log2().abs().max(e), colour.iter().map(|v| v.log2().abs()).fold(k, f64::max)))
}

impl StitchTab {

    /// The photos' own gradients to take out (indexed like `vis`; none when off).
    /// The colour factors of images `vis` for rendering (empty when all are 1).
    fn tints_of(&self, vis: &[usize]) -> Vec<[f32; 3]> {
        if vis.iter().all(|&i| self.items[i].colour == [1.0; 3]) {
            return Vec::new();
        }
        vis.iter().map(|&i| self.items[i].colour.map(|v| v as f32)).collect()
    }

    /// The points at which the photos are compared to even them out: all over
    /// each overlap, as a smooth sky or wall, where a step shows most, has few
    /// matched points or none (issue #14). The matched points where a pair's
    /// photos are not placed.
    fn even_out_points(&self) -> Vec<(usize, usize, Vec<Pt>, Vec<Pt>)> {
        let Some((_, _, g, vis, lens)) = self.geometry() else { return vec![] };
        let sizes: Vec<(usize, usize)> = self.items.iter().map(|it| (it.img.h, it.img.w)).collect();
        let pairs: Vec<&PairRes> = self.pairs.iter().filter(|q| q.ok && q.i < self.items.len() && q.j < self.items.len()).collect();
        pairs.par_iter().map(|q| {
            let (i, j) = (q.i, q.j);
            let (pi, pj): (Vec<Pt>, Vec<Pt>) = if vis.contains(&i) && vis.contains(&j) {
                let (h, w) = sizes[j];
                let inside = |p: &Pt| p[0] >= 1.0 && p[1] >= 1.0 && p[0] <= w as f64 && p[1] <= h as f64;
                crate::stitcher::vignette::overlap_grid(sizes[i], sizes[j], &(inv(&g[j]) * g[i]), lens[i], lens[j]).into_iter().filter(|(_, p)| inside(p)).unzip()
            } else {
                (vec![], vec![])
            };
            if pi.len() < 50 {
                return (i, j, q.inl.iter().map(|&k| q.p1[k]).collect(), q.inl.iter().map(|&k| q.p2[k]).collect());
            }
            (i, j, pi, pj)
        }).collect()
    }

    /// What evens out each photo: (brightness factor, colour factors); None before matching.
    fn even_out_factors(&self) -> Option<Vec<(f64, [f64; 3])>> {
        let l = self.layout.as_ref()?;
        let pairs = self.even_out_points();
        if pairs.is_empty() {
            return None;
        }
        let imgs: Vec<&Img> = self.items.iter().map(|it| it.img.as_ref()).collect();
        let c = crate::stitcher::even_out(&imgs, &pairs, l.ref_);
        // Brightness as luminance; the rest is colour, kept within reason.
        Some(c.iter().map(|c| {
            let g = (0.2126 * c[0].ln() + 0.7152 * c[1].ln() + 0.0722 * c[2].ln()).exp();
            (g, c.map(|v| (v / g).clamp(0.5, 2.0)))
        }).collect())
    }

    /// Even out the photos' brightness and colour where they overlap (see
    /// `stitcher::even_out`). Returns the status text, or None before matching.
    fn even_out_now(&mut self) -> Option<String> {
        let c = self.even_out_factors()?;
        let (most_ev, most_cast) = most_uneven(&c);
        for (it, (g, colour)) in self.items.iter_mut().zip(c) {
            it.gain = g.clamp(0.3, 3.0);
            it.colour = colour;
        }
        Some(crate::trf!("Photos evened out: brightness changed by up to {} EV, colour by up to {} EV.", format!("{most_ev:.2}"), format!("{most_cast:.2}")))
    }

    fn tilts_of(&self, vis: &[usize]) -> Vec<[f64; 2]> {
        if !self.p.tilts {
            return Vec::new();
        }
        vis.iter().map(|&i| self.items[i].tilt).collect()
    }

    /// Measure the vignetting (and the photos' brightness and gradients) in the overlaps, in the background.
    fn auto_vignetting(&mut self) {
        let Some((_, _, g, vis, lens)) = self.geometry() else {
            self.status = tr("Match the images first.").into();
            return;
        };
        let pos: HashMap<usize, usize> = vis.iter().enumerate().map(|(k, &i)| (i, k)).collect();
        let pairs: Vec<(usize, usize)> = self.pairs.iter().filter(|q| q.ok).filter_map(|q| Some((*pos.get(&q.i)?, *pos.get(&q.j)?))).collect();
        let imgs: Vec<Arc<Img>> = vis.iter().map(|&i| self.items[i].img.clone()).collect();
        let gv: Vec<M3> = vis.iter().map(|&i| g[i]).collect();
        let lv: Vec<Lens> = vis.iter().map(|&i| lens[i]).collect();
        let fixed = self.layout.as_ref().and_then(|l| pos.get(&l.ref_).copied()).unwrap_or(0);
        let tilts = self.p.tilts;
        self.spawn(tr("Measuring the vignetting in the overlaps…"), move |_| {
            let refs: Vec<&Img> = imgs.iter().map(|a| a.as_ref()).collect();
            let v = crate::stitcher::vignette::estimate(&refs, &gv, &lv, &pairs, fixed, tilts).map_err(|e| crate::trf!("Vignetting not measured: {}", super::engine_text::tr_msg(&e)))?;
            Ok(Msg::Vignetting(vis, v))
        });
    }

    /// The night settings in use (not as they start) that Day mode hides.
    fn night_in_use(&self) -> Vec<&'static str> {
        let d = Params::default();
        let mut v = Vec::new();
        if self.p.solve != d.solve {
            v.push(tr("plate solving"));
        }
        if (self.p.black, self.p.mid, self.p.white) != (d.black, d.mid, d.white) {
            v.push(tr("stretch"));
        }
        if self.disp_view != Default::default() || !self.disp_processed {
            v.push(tr("display mode"));
        }
        if self.save_linear == Some(true) {
            v.push(tr("linear saving"));
        }
        if self.save_format.is_some_and(|e| io::is_astro(&format!("x.{e}"))) {
            v.push(tr("FITS / XISF"));
        }
        v
    }

    /// The photos look like night-sky photos (for the hint to switch to Night).
    pub fn looks_night(&self) -> bool {
        self.items.iter().any(|it| io::is_astro(&it.path) || it.solved.as_ref().and_then(|s| s.found()).is_some())
    }
    /// Show a message in the status line.
    pub fn notice(&mut self, s: String) {
        self.status = s;
    }

    pub fn busy(&self) -> bool {
        self.busy || self.dialog.is_some()
    }

    /// Run `f` in the background; false if another step is still running.
    fn spawn(&mut self, msg: &str, f: impl FnOnce(&Sender<Msg>) -> Result<Msg, String> + Send + 'static) -> bool {
        if self.busy {
            self.status = tr("Busy – wait for the current step to finish.").into();
            return false;
        }
        if self.items.is_empty() {
            self.work_secs = 0.0; // a new set of images
        }
        self.job_t0 = Some(std::time::Instant::now());
        self.job_is_save = false;
        self.busy = true;
        self.status = msg.into();
        let tx = self.tx.clone();
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&tx))).unwrap_or_else(|_| Err(tr("internal error (panic)").into()));
            let _ = tx.send(r.unwrap_or_else(Msg::Error));
        });
        true
    }

    /// Files dropped on the window.
    pub fn add_dropped(&mut self, ps: Vec<String>) {
        if self.busy {
            self.status = tr("Busy – wait for the current step to finish, then drop the files again.").into();
        } else {
            self.add_paths(ps);
        }
    }

    /// What is remembered between sessions: how RAW files are read.
    pub fn remembered(&self) -> toml::Table {
        let mut t = toml::Table::new();
        t.insert("raw_decoder".into(), self.p.decoder.name().into());
        t.insert("half_size".into(), self.p.half.into());
        t
    }
    pub fn restore_remembered(&mut self, t: &toml::Table) {
        if let Some(dec) = t.get("raw_decoder").and_then(|v| v.as_str()).and_then(RawDecoder::from_name) {
            if dec == RawDecoder::Auto || io::available_raw_decoders().contains(&dec) {
                self.p.decoder = dec;
            }
        }
        if let Some(h) = t.get("half_size").and_then(|v| v.as_bool()) {
            self.p.half = h;
        }
    }

    pub fn add_paths(&mut self, ps: Vec<String>) {
        let ps: Vec<String> = ps.into_iter().filter(|p| !p.is_empty()).collect();
        // Folders alone are opened (their images); folders among files (a whole
        // folder's contents selected, with its sub-folders) are left out.
        let is_dir = |p: &String| std::path::Path::new(p).is_dir();
        let ps: Vec<String> = if ps.iter().all(is_dir) { ps.iter().flat_map(|p| dialogs::expand_paths(p)).collect() } else { ps.into_iter().filter(|p| !is_dir(p)).collect() };
        if !ps.is_empty() {
            self.add_paths_keep(ps);
        }
    }

    /// Load images in the background; the result keeps one entry per path ("" = skip).
    fn add_paths_keep(&mut self, ps: Vec<String>) {
        let opt = LoadOptions { decoder: self.p.decoder, half: self.p.half, orient: !self.p.ignore_orient, ..Default::default() };
        let n = ps.len();
        let pres = self.pre.clone();
        let known: Vec<(SensorKey, Arc<Vec<HotCand>>)> = self.items.iter().map(|it| (it.sensor, it.hot_cands.clone())).collect();
        self.spawn(&crate::trf!("Loading {} image(s)…", n), move |tx| {
            let done = std::sync::atomic::AtomicUsize::new(0);
            // Stop before the memory runs out: past that point the system swaps
            // and everything (not just this program) stops responding.
            let reserve = memory_reserve();
            let full = std::sync::atomic::AtomicBool::new(false);
            // Memory to decode one photo, from the first photo: about 48 bytes per
            // pixel of the sensor for RAW files (measured: 433 MB for 10 MP, half
            // size or not), 20 for the others (the file's data and the image in floats).
            let need = std::sync::Mutex::new(0.0f64);
            let one = |p: &String| -> Result<Item, String> {
                if p.is_empty() {
                    return Err(String::new());
                }
                if full.load(std::sync::atomic::Ordering::Relaxed) {
                    return Err(format!("{LOWMEM}{}", basename(p)));
                }
                let native = if opt.half && io::is_raw(p) { 2.0 } else { 1.0 };
                let est = *need.lock().unwrap_or_else(|e| e.into_inner());
                if est > 0.0 && available_memory() < reserve {
                    full.store(true, std::sync::atomic::Ordering::Relaxed);
                    return Err(format!("{LOWMEM}{}", basename(p)));
                }
                let r = io::load_any(p, &opt).map(|img| {
                    if est == 0.0 {
                        let per_px = if io::is_raw(p) { 48.0 } else { 20.0 };
                        *need.lock().unwrap_or_else(|e| e.into_inner()) = per_px * (img.w * img.h) as f64 * native * native;
                    }
                    let hot_cands = Arc::new(crate::timelapse::temporal::hot_candidates(&img));
                    let sensor = (img.h, img.w, if opt.orient { io::orientation_code(p) } else { 0 });
                    let pre = pres.of(p);
                    // With hot pixels to take out, the pre-edit waits for all
                    // photos (which pixels are hot is found from all of them).
                    let img = if pre.is_none() || pre.hot { img } else { pre.apply(&img, io::is_astro(p)) };
                    let img = Arc::new(img);
                    let (disp, f) = disp_of(&img);
                    Item { path: p.clone(), img, disp, f, feats: None, featkey: None, gain: 1.0, colour: [1.0; 3], tilt: [0.0; 2], offset: [0.0; 2], native, shot: io::shot_info(p), stars: None, sky_map: None, mask: Arc::new(vec![]), solved: None, corr: Correction::default(), pre, half: opt.half, upright: opt.orient, hot_cands, sensor, hot: Arc::new(vec![]), trails: Arc::new(vec![]), trail_px: Arc::new(vec![]) }
                });
                if available_memory() < reserve {
                    full.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                let k = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                let _ = tx.send(Msg::Status(crate::trf!("Loading {}/{}: {}", k, n, basename(p))));
                r
            };
            // The first photo alone (it tells the memory each needs), then the rest in parallel.
            let first = ps.iter().position(|p| !p.is_empty()).unwrap_or(0);
            let mut res: Vec<Result<Item, String>> = Vec::with_capacity(ps.len());
            res.extend(ps[..first].iter().map(|_| Err(String::new())));
            if first < ps.len() {
                res.push(one(&ps[first]));
                // The first did not load: assume a large photo (0.5 GB to decode).
                let mut nd = need.lock().unwrap_or_else(|e| e.into_inner());
                if *nd == 0.0 {
                    *nd = 5e8;
                }
                let est = *nd;
                drop(nd);
                res.extend(crate::sys::map_in_memory(&ps[first + 1..], |_| est, one));
            }
            if pres.hot {
                let _ = tx.send(Msg::Status(tr("Taking out hot pixels…").into()));
                let mut all: Vec<(SensorKey, Arc<Vec<HotCand>>)> = known;
                all.extend(res.iter().flatten().map(|it| (it.sensor, it.hot_cands.clone())));
                let maps = crate::stitcher::pre::hot_maps(&all);
                res.par_iter_mut().flatten().for_each(|it| {
                    let hot = maps.get(&it.sensor).cloned().unwrap_or_default();
                    let img = crate::stitcher::pre::develop(it.img.as_ref().clone(), &it.pre, &hot, it.img.w, 1.0, io::is_astro(&it.path));
                    it.img = Arc::new(img);
                    (it.disp, it.f) = disp_of(&it.img);
                    it.hot = hot;
                });
            }
            let mut items = Vec::new();
            let mut failed = Vec::new();
            for r in res {
                match r {
                    Ok(i) => items.push(Some(i)),
                    Err(e) => {
                        failed.push(tr_msg(&e));
                        items.push(None);
                    }
                }
            }
            Ok(Msg::Loaded(items, failed))
        });
    }

    /// The image list changed: `old_of[k]` is the former index of image k (None = new).
    /// Matching results of the images that stay are kept; the placement is redone.
    fn list_changed_from(&mut self, old_of: &[Option<usize>]) {
        let mut new_of: HashMap<usize, usize> = HashMap::new();
        for (k, o) in old_of.iter().enumerate() {
            if let Some(o) = o {
                new_of.insert(*o, k);
            }
        }
        self.pairs = std::mem::take(&mut self.pairs)
            .into_iter()
            .filter_map(|mut q| {
                (q.i, q.j) = (*new_of.get(&q.i)?, *new_of.get(&q.j)?);
                Some(q)
            })
            .collect();
        self.ref_choice = self.ref_choice.and_then(|r| new_of.get(&r).copied());
        // The open control-point editor stays on its two images, or closes without them.
        self.cp = self.cp.take().and_then(|mut cp| {
            (cp.i, cp.j) = (*new_of.get(&cp.i)?, *new_of.get(&cp.j)?);
            Some(cp)
        });
        if self.items.is_empty() {
            self.cp_kept.clear();
        }
        self.pano = None;
        self.crop = None;
        self.detail = None;
        self.sel = self.sel.min(self.items.len().saturating_sub(1));
        self.selected.retain(|&i| i < self.items.len());
        if self.items.is_empty() {
            self.selected.clear();
        } else {
            self.selected.insert(self.sel);
        }
        self.pairsel = 0;
        if self.items.is_empty() {
            self.layout = None;
        } else {
            let note = self.relayout_now();
            if !note.is_empty() {
                self.status += &note;
            }
        }
    }

    /// Images added at the end (or the list cleared / replaced).
    fn list_changed(&mut self) {
        let n0 = self.layout.as_ref().map(|l| l.comp.len()).unwrap_or(0).min(self.items.len());
        let old_of: Vec<Option<usize>> = (0..self.items.len()).map(|k| if k < n0 { Some(k) } else { None }).collect();
        self.list_changed_from(&old_of);
    }

    fn targets(&self) -> Vec<usize> {
        if self.selected.is_empty() { vec![self.sel] } else { self.selected.iter().copied().collect() }
    }

    fn remove_selected(&mut self) {
        if self.busy || self.items.is_empty() {
            return;
        }
        let gone = self.targets();
        let old_of: Vec<Option<usize>> = (0..self.items.len()).filter(|i| !gone.contains(i)).map(Some).collect();
        let n = gone.len();
        let mut k = 0;
        self.items.retain(|_| {
            k += 1;
            !gone.contains(&(k - 1))
        });
        self.sel = gone[0].min(self.items.len().saturating_sub(1));
        self.selected.clear();
        self.status = crate::trf!("Removed {} image(s); {} left.", n, self.items.len());
        if self.items.is_empty() {
            // A new set of photos starts without pre-edits.
            (self.pre, self.pre_sel, self.pre_view) = (PreEdits::default(), None, None);
        }
        self.list_changed_from(&old_of);
    }

    /// Move the selected images one place up (-1) or down (+1).
    fn move_selected(&mut self, d: i64) {
        if self.busy || self.items.is_empty() {
            return;
        }
        let sel = self.targets();
        let n = self.items.len();
        if (d < 0 && sel[0] == 0) || (d > 0 && *sel.last().unwrap() == n - 1) {
            return;
        }
        let mut order: Vec<usize> = (0..n).collect();
        let iter: Vec<usize> = if d < 0 { sel.clone() } else { sel.iter().rev().copied().collect() };
        for i in iter {
            let j = (i as i64 + d) as usize;
            order.swap(i, j);
        }
        let mut items: Vec<Option<Item>> = std::mem::take(&mut self.items).into_iter().map(Some).collect();
        self.items = order.iter().map(|&o| items[o].take().unwrap()).collect();
        self.selected = sel.iter().map(|&i| (i as i64 + d) as usize).collect();
        self.sel = (self.sel as i64 + d).clamp(0, n as i64 - 1) as usize;
        let old_of: Vec<Option<usize>> = order.into_iter().map(Some).collect();
        self.list_changed_from(&old_of);
    }

    /// Only detect features (where the settings changed), to inspect them before matching.
    fn detect_only(&mut self) {
        if self.items.is_empty() {
            self.status = tr("Add images first.").into();
            return;
        }
        let p = self.p.clone();
        let dets = p.det_scales(&self.items);
        let todo: Vec<(usize, Arc<Img>, f64)> =
            self.items.iter().enumerate().filter(|(i, it)| it.featkey != Some(p.featkey_at(dets[*i]))).map(|(i, it)| (i, it.img.clone(), dets[i])).collect();
        self.spawn(&crate::trf!("Detecting features in {} image(s)…", todo.len()), move |_| {
            let feats: Vec<(usize, Arc<Features>, FeatKey)> = todo
                .par_iter()
                .map(|(i, img, det)| {
                    let dp = DetectParams { scale: *det, nkeypoints: p.nkp, threshold: p.thr, denoise: p.denoise, oriented: false };
                    (*i, Arc::new(detect(img, &dp)), p.featkey_at(*det))
                })
                .collect();
            Ok(Msg::Detected(feats))
        });
    }

    /// Detect (where needed), match `ij` (all candidate pairs if None) and place, then optionally preview.
    fn match_pairs(&mut self, ij: Option<Vec<(usize, usize)>>, then_preview: bool) {
        if self.items.len() < 2 {
            self.status = tr("Add at least two images.").into();
            return;
        }
        let p = self.p.clone();
        let shots: Vec<ShotInfo> = self.items.iter().map(|it| it.shot_info()).collect();
        let dets = p.det_scales(&self.items);
        let imgs: Vec<(Arc<Img>, Option<Arc<Features>>)> =
            self.items.iter().enumerate().map(|(i, it)| (it.img.clone(), if it.featkey == Some(p.featkey_at(dets[i])) { it.feats.clone() } else { None })).collect();
        let known_stars: Vec<Option<Arc<Vec<Pt>>>> = self.items.iter().map(|it| it.stars.clone()).collect();
        let known_solved: Vec<Option<Solved>> = self.items.iter().map(|it| it.solved.clone()).collect();
        let n = imgs.len();
        let given = ij.is_some();
        let mut ij = ij.unwrap_or_else(|| candidate_pairs(n, p.layout, p.cols, p.snake));
        // A full run keeps the pairs placed by hand (Re-match pair replaces one).
        let manual: Vec<(usize, usize)> = self.pairs.iter().filter(|q| q.manual && q.ok).map(|q| (q.i, q.j)).collect();
        if !given {
            ij.retain(|ij| !manual.contains(ij));
        }
        let mut old: Vec<PairRes> = self.pairs.iter().filter(|q| !ij.contains(&(q.i, q.j))).cloned().collect();
        // Pairs whose images got new features are stale (not those placed by hand).
        let stale: Vec<usize> = (0..n).filter(|&i| imgs[i].1.is_none()).collect();
        old.retain(|q| q.manual || (!stale.contains(&q.i) && !stale.contains(&q.j)));
        let ref_choice = self.ref_choice;
        let sizes: Vec<(usize, usize)> = self.items.iter().map(|it| (it.img.h, it.img.w)).collect();
        self.preview_pending = then_preview;
        let listed = given || p.layout != Layout::All;
        self.spawn(tr("Detecting features…"), move |tx| {
            let mut shots = shots;
            let feats: Vec<Arc<Features>> = imgs
                .par_iter()
                .enumerate()
                .map(|(i, (img, f))| f.clone().unwrap_or_else(|| {
                    let dp = DetectParams { scale: dets[i], nkeypoints: p.nkp, threshold: p.thr, denoise: p.denoise, oriented: false };
                    Arc::new(detect(img, &dp))
                }))
                .collect();
            let _ = tx.send(Msg::Status(crate::trf!("Matching {} pair(s)…", ij.len())));
            let mut res: Vec<PairRes> = ij
                .par_iter()
                .map(|&(i, j)| feature_pair(i, j, &feats[i], &feats[j], &sizes, &p, listed))
                .collect();
            // Night sky: pairs the features could not match may still match by their stars.
            let (grp, rho) = zoom(&shots);
            let failed: Vec<usize> = (0..res.len()).filter(|&k| !res[k].ok).collect();
            let mut found_stars: Vec<(usize, Arc<Vec<Pt>>)> = Vec::new();
            // Between two shots minutes apart the sky turned by more than the
            // tolerance: features on stars then tell how it turned, not where the
            // camera pointed. Pairs that may be such: nearly all in the sky of both.
            let f0 = group_focal(&res, &sizes, &grp, &rho).or_else(|| group_focal(&old, &sizes, &grp, &rho)).unwrap_or(sizes[0].0.max(sizes[0].1) as f64);
            let times: Vec<Option<f64>> = shots.iter().map(|s| s.time).collect();
            let turned = |i: usize, j: usize| match (times[i], times[j]) {
                (Some(a), Some(b)) => (a - b).abs() * (15.041f64 / 3600.0).to_radians() * f0 * rho[i] > p.tol,
                _ => false,
            };
            let apart: Vec<usize> = (0..res.len()).filter(|&k| res[k].ok && turned(res[k].i, res[k].j)).collect();
            let night: Vec<usize> = (0..n).filter(|&i| apart.iter().any(|&k| res[k].i == i || res[k].j == i)).collect();
            let parts = crate::sys::map_in_memory(&night, |&i| stars::work_memory(&imgs[i].0), |&i| stars::sky_part(&imgs[i].0));
            let sky: HashMap<usize, Bits> = night.into_iter().zip(parts).collect();
            let doubt: Vec<usize> = apart.into_iter().filter(|&k| mostly_sky(&res[k], &sky[&res[k].i], &sky[&res[k].j], &sizes)).collect();
            if !failed.is_empty() || !doubt.is_empty() {
                let _ = tx.send(Msg::Status(tr("Matching the sky by its stars…").into()));
                let mut all = res.clone();
                all.extend(old.iter().cloned());
                let f0 = group_focal(&all, &sizes, &grp, &rho).unwrap_or(sizes[0].0.max(sizes[0].1) as f64);
                let mut want = vec![false; n];
                for &k in failed.iter().chain(&doubt) {
                    want[res[k].i] = true;
                    want[res[k].j] = true;
                }
                let mut stars = known_stars.clone();
                let todo: Vec<usize> = (0..n).filter(|&i| stars[i].is_none() && want[i]).collect();
                let new = crate::sys::map_in_memory(&todo, |&i| stars::work_memory(&imgs[i].0), |&i| Arc::new(stars::sky_stars(&imgs[i].0)));
                for (&i, s) in todo.iter().zip(new) {
                    stars[i] = Some(s);
                }
                found_stars = (0..n).filter(|&i| known_stars[i].is_none()).filter_map(|i| stars[i].clone().map(|s| (i, s))).collect();
                let index: Vec<Option<stars::SkyIndex>> = (0..n)
                    .into_par_iter()
                    .map(|i| stars[i].as_ref().filter(|s| s.len() >= stars::MIN_STARS).map(|s| stars::SkyIndex::new(s, sizes[i].0, sizes[i].1, f0 * rho[i])))
                    .collect();
                let found: Vec<(usize, PairRes)> = failed
                    .par_iter()
                    .chain(&doubt)
                    .filter_map(|&k| {
                        let (i, j) = (res[k].i, res[k].j);
                        let (a, b) = (index[i].as_ref()?, index[j].as_ref()?);
                        let m = stars::match_stars(a, b, p.tol).ok()?;
                        // Matched by features: on the ground (the sky part is a guess), unless
                        // the star pattern moved the same way.
                        if res[k].ok && crate::image::median_f64(m.p1.iter().zip(&m.p2).map(|(a, b)| reproj_err(&res[k].h, *b, *a))) > p.tol {
                            return None;
                        }
                        let nm = m.p1.len();
                        let msg = crate::trf!("Pair {}–{} (stars): {} of {} stars in the overlap match, mean error {} px", i + 1, j + 1, nm, m.expected, format!("{:.2}", m.err));
                        Some((k, PairRes { i, j, p1: Arc::new(m.p1), p2: Arc::new(m.p2), h: m.h, inl: Arc::new((0..nm).collect()), ok: true, listed: true, msg, stars: true, manual: false }))
                    })
                    .collect();
                for (k, pr) in found {
                    res[k] = pr;
                }
            }
            // The pairs of this run, for the report: those asked for and the catalogue's own.
            let mut mine: std::collections::HashSet<(usize, usize)> = ij.iter().copied().collect();
            res.extend(old);
            res.sort_by_key(|r| (r.i, r.j));
            // Photos of the sky: found on the star catalogue, two that overlap
            // share identified stars, which link them even where the matching
            // failed or took a wrong match.
            let mut solved_now: Vec<(usize, Solved)> = Vec::new();
            let mut cat_note = String::new();
            if p.solve {
                let todo: Vec<usize> = (0..n).filter(|&i| known_solved[i].is_none()).collect();
                if !todo.is_empty() {
                    let _ = tx.send(Msg::Status(tr("Finding the photos of the sky on the star catalogue…").into()));
                }
                let f0 = group_focal(&res, &sizes, &grp, &rho).unwrap_or(sizes[0].0.max(sizes[0].1) as f64);
                solved_now = crate::sys::map_in_memory(&todo, |&i| stars::work_memory(&imgs[i].0), |&i| {
                    let img = &imgs[i].0;
                    let sol = if solve::sky_share(img) < solve::SKY_SHARE {
                        Solved::NotSky
                    } else {
                        match solve::solve_photo(img, f0 * rho[i]) {
                            Ok(s) => Solved::Found(Arc::new(s)),
                            Err(e) => Solved::Failed(e),
                        }
                    };
                    (i, sol)
                });
                let mut state: Vec<Option<Solved>> = known_solved.clone();
                for (i, s) in &solved_now {
                    state[*i] = Some(s.clone());
                }
                let sols: Vec<Option<Arc<solve::Solution>>> = state.iter().map(|s| s.as_ref().and_then(|s| s.found().cloned())).collect();
                let nsky = state.iter().filter(|s| matches!(s, Some(Solved::Found(_) | Solved::Failed(_)))).count();
                let nsolved = sols.iter().filter(|s| s.is_some()).count();
                let cat_pairs = catalogue_pairs(&sols, &sizes, f0, &rho);
                let (mut linked, mut corrected, mut added) = (0usize, 0usize, 0usize);
                for pr in cat_pairs {
                    match res.iter().position(|q| (q.i, q.j) == (pr.i, pr.j)) {
                        None => {
                            mine.insert((pr.i, pr.j));
                            res.push(pr);
                            added += 1;
                        }
                        Some(k) if res[k].manual => {}
                        Some(k) if !res[k].ok => {
                            res[k] = pr;
                            linked += 1;
                        }
                        Some(k) => {
                            // A match the catalogue's stars disagree with is wrong.
                            let q = &res[k];
                            let e = pr.p1.iter().zip(pr.p2.iter()).map(|(a, b)| reproj_err(&q.h, *b, *a)).sum::<f64>() / pr.p1.len() as f64;
                            if e > (4.0 * p.tol).max(15.0) {
                                res[k] = pr;
                                corrected += 1;
                            }
                        }
                    }
                }
                res.sort_by_key(|r| (r.i, r.j));
                for (i, s) in state.iter().enumerate() {
                    shots[i].focal_px = s.as_ref().and_then(|s| s.found()).map(|s| s.f);
                }
                if nsky > 0 {
                    cat_note = crate::trf!(" Star catalogue: {} of {} photos of the sky found, {} pairs linked, {} corrected, {} added.", nsolved, nsky, linked, corrected, added);
                }
            }
            // Counted before the placement rejects some (its note tells how many).
            let accepted: Vec<bool> = res.iter().filter(|r| r.ok && mine.contains(&(r.i, r.j))).map(|r| r.stars).collect();
            let (mut nacc, nstars) = (accepted.len(), accepted.iter().filter(|s| **s).count());
            let _ = tx.send(Msg::Status(crate::trf!("Placing images{}", if p.refine { tr(" and refining globally…") } else { "…" })));
            let (mut layout, mut note) = relayout(&sizes, &shots, &mut res, ref_choice, &p);
            // A photo left out may have its features in the dark (grass or a path
            // at night): corners there are far weaker than the edge of a lit thing
            // or a star, which the threshold is measured by. Its failed pairs are
            // matched once more with the weak corners, and looser, as the ground
            // near the camera shifts between the shots.
            let left_out: Vec<bool> = layout.as_ref().map_or(vec![false; n], |l| (0..n).map(|i| l.comp[i] != l.comp[l.ref_]).collect());
            let asked: std::collections::HashSet<(usize, usize)> = ij.iter().copied().collect();
            let again: Vec<usize> = (0..res.len()).filter(|&k| !res[k].ok && !res[k].manual && asked.contains(&(res[k].i, res[k].j)) && (left_out[res[k].i] || left_out[res[k].j])).collect();
            if !again.is_empty() {
                let _ = tx.send(Msg::Status(tr("Trying the photos left out again…").into()));
                let weak = p.for_dark_photos();
                let used: Vec<usize> = (0..n).filter(|&i| again.iter().any(|&k| res[k].i == i || res[k].j == i)).collect();
                let mut wf: Vec<Option<Features>> = vec![None; n];
                let found: Vec<Features> = used
                    .par_iter()
                    .map(|&i| detect(&imgs[i].0, &DetectParams { scale: dets[i], nkeypoints: weak.nkp, threshold: weak.thr, denoise: weak.denoise, oriented: false }))
                    .collect();
                used.into_iter().zip(found).for_each(|(i, f)| wf[i] = Some(f));
                let linked: Vec<(usize, PairRes)> = again
                    .par_iter()
                    .filter_map(|&k| {
                        let (i, j) = (res[k].i, res[k].j);
                        let q = feature_pair(i, j, wf[i].as_ref()?, wf[j].as_ref()?, &sizes, &weak, res[k].listed);
                        q.ok.then_some((k, q))
                    })
                    .collect();
                if !linked.is_empty() {
                    nacc += linked.len();
                    linked.into_iter().for_each(|(k, q)| res[k] = q);
                    (layout, note) = relayout(&sizes, &shots, &mut res, ref_choice, &p);
                }
            }
            // First what to act on (photos left out), then the figures.
            let mut linked = String::new();
            if let Some(l) = &layout {
                let unl: Vec<usize> = (0..n).filter(|&i| l.comp[i] != l.comp[l.ref_]).collect();
                linked = if unl.is_empty() { tr(" All images are linked.").to_string() } else { if p.unlinked { crate::trf!(" NOT linked: images {} (shown in a row below the panorama).", ranges(&unl)) } else { crate::trf!(" NOT linked: images {}, left out. Switch on “show unlinked images” above the picture to place them by hand, or try other matching settings.", ranges(&unl)) } };
            }
            let mut msg = if nstars > 0 {
                crate::trf!("{} of {} pairs accepted ({} of them by their stars).{}", nacc, mine.len(), nstars, linked)
            } else {
                crate::trf!("{} of {} pairs accepted.{}", nacc, mine.len(), linked)
            };
            msg += &note;
            msg += &cat_note;
            if let Some(t) = layout.as_ref().and_then(|l| l.typical) {
                msg += &crate::trf!(" Typical pair error after refinement: {} px.", format!("{t:.1}"));
            }
            if let Some(l) = &layout {
                // Suggest the spherical projection for panoramas that reach far up or down.
                if p.proj != Projection::Spherical {
                    let cs: Vec<Pt> = sizes.iter().map(|&(h, w)| [(w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0]).collect();
                    let kr = inv(&kmat(l.f, cs[l.ref_]));
                    let steep = l.members.iter().any(|&i| {
                        let d = kr * l.g[i] * nalgebra::Vector3::new(cs[i][0], cs[i][1], 1.0);
                        d[1].atan2(d[0].hypot(d[2])).abs() > 45f64.to_radians()
                    });
                    if steep {
                        msg += tr(" Tip: the panorama reaches far up/down; the spherical projection suits it better.");
                    }
                }
            }
            Ok(Msg::Matched { feats: feats.into_iter().enumerate().map(|(i, f)| (i, f, p.featkey_at(dets[i]))).collect(), stars: found_stars, solved: solved_now, pairs: res, layout, msg })
        });
    }

    fn relayout_now(&mut self) -> String {
        let sizes: Vec<(usize, usize)> = self.items.iter().map(|it| (it.img.h, it.img.w)).collect();
        let shots: Vec<ShotInfo> = self.items.iter().map(|it| it.shot_info()).collect();
        let (l, note) = relayout(&sizes, &shots, &mut self.pairs, self.ref_choice, &self.p);
        self.layout = l;
        note
    }

    /// Turn a new panorama that does not go all the way around so that its gap,
    /// not a photo, lies straight behind, where the picture is cut (issue #20):
    /// the view is centred on the reference photo, which may be far from the
    /// middle. A view or reference photo the user has set is kept, as is a view
    /// that cuts nothing. Returns what to add to the status line.
    fn uncut_view(&mut self) -> String {
        use Projection::*;
        if self.p.yaw != self.auto_yaw || self.p.pitch != 0.0 || self.p.roll != 0.0 {
            return String::new();
        }
        (self.p.yaw, self.auto_yaw) = (0.0, 0.0);
        if self.ref_choice.is_some() || !matches!(self.p.proj, Cylindrical | Spherical | Mercator | Hammer | Mollweide) {
            return String::new();
        }
        let Some((f, c, g, vis, lens)) = self.geometry() else { return String::new() };
        let k = inv(&kmat(f, c));
        let n = 24;
        let rows: Vec<Vec<nalgebra::Vector3<f64>>> = vis
            .iter()
            .filter(|&&i| self.layout.as_ref().is_some_and(|l| l.comp[i] == l.comp[l.ref_]))
            .flat_map(|&i| {
                let (h, w, ci, m) = (self.items[i].img.h as f64, self.items[i].img.w as f64, center(&self.items[i].img), k * g[i]);
                let own = lens[i];
                let ray = move |x: f64, y: f64| { let (x, y) = undistort(x, y, ci, own); (m * nalgebra::Vector3::new(x, y, 1.0)).normalize() };
                (0..=n).map(|a| (0..=n).map(|b| ray(1.0 + (w - 1.0) * b as f64 / n as f64, 1.0 + (h - 1.0) * a as f64 / n as f64)).collect()).collect::<Vec<_>>()
            })
            .collect();
        match horizon::widest_gap(&rows) {
            Some((middle, width, true)) if width >= 2.0 => {
                let yaw = (180.0 - middle + 180.0).rem_euclid(360.0) - 180.0;
                (self.p.yaw, self.auto_yaw) = (yaw, yaw);
                crate::trf!(" The view was turned (yaw {}°), so that the ends of the panorama are not cut off.", format!("{yaw:.0}"))
            }
            _ => String::new(),
        }
    }

    fn visible(&self) -> Vec<usize> {
        let Some(l) = &self.layout else { return vec![] };
        (0..self.items.len()).filter(|&i| self.p.unlinked || l.comp[i] == l.comp[l.ref_]).collect()
    }

    /// Transform of every image into the (rotated) reference plane, including nudges.
    fn placements(&self, f: f64, c: Pt) -> Vec<M3> {
        let l = self.layout.as_ref().unwrap();
        let nud = |i: usize| rotation_h(self.items[i].offset[0] / f, self.items[i].offset[1] / f, f, c, 0.0);
        let mut nm = vec![M3::identity(); self.items.len()];
        for &v in &l.order {
            if v == l.ref_ {
                continue;
            }
            nm[v] = match l.parent[v] { None => nud(v), Some(p) => nm[p] * nud(v) };
        }
        let vrot = rotation_h(self.p.yaw.to_radians(), self.p.pitch.to_radians(), f, c, self.p.roll.to_radians());
        (0..self.items.len()).map(|i| vrot * nm[i] * l.g[i] * self.spin(i)).collect()
    }

    /// Image i turned about its own centre by its roll correction (in its own pixels).
    fn spin(&self, i: usize) -> M3 {
        let r = self.items[i].corr.roll.to_radians();
        if r == 0.0 {
            return M3::identity();
        }
        let c = center(&self.items[i].img);
        let (s, k) = r.sin_cos();
        translation(c[0], c[1]) * M3::new(k, -s, 0.0, s, k, 0.0, 0.0, 0.0, 1.0) * translation(-c[0], -c[1])
    }

    /// Lens distortion of every image: the refinement's, plus its own correction.
    fn lenses(&self) -> Vec<Lens> {
        let l = self.layout.as_ref();
        (0..self.items.len())
            .map(|i| {
                let base = l.and_then(|l| l.lenses.get(i).copied()).unwrap_or_else(|| Lens::new(0.0, 0.0, l.map(|l| l.f).unwrap_or(1.0)));
                let c = self.items[i].corr;
                Lens::new(base.k1 + c.k1, base.k2 + c.k2, base.fc)
            })
            .collect()
    }

    fn geometry(&self) -> Option<(f64, Pt, Vec<M3>, Vec<usize>, Vec<Lens>)> {
        let l = self.layout.as_ref()?;
        let f = l.f * self.p.focal;
        let c = center(&self.items[l.ref_].img);
        Some((f, c, self.placements(f, c), self.visible(), self.lenses()))
    }

    fn request_preview(&mut self) {
        if self.busy {
            self.preview_pending = true;
            return;
        }
        let Some((f, c, g, vis, lens)) = self.geometry() else {
            self.status = tr("Match the images first.").into();
            return;
        };
        self.rendering_view = (self.p.proj, f, [self.p.yaw, self.p.pitch, self.p.roll]);
        let p = self.p.clone();
        let outlines: Vec<Vec<Pt>> = (0..self.items.len()).map(|i| if vis.contains(&i) { outline(&g[i], self.items[i].img.h, self.items[i].img.w, p.proj, f, c, lens[i], 24) } else { vec![] }).collect();
        let lenses: Vec<Lens> = vis.iter().map(|&i| lens[i]).collect();
        let vig_k: Vec<f64> = vis.iter().map(|&i| (1.0 + self.items[i].corr.vig).max(0.0)).collect();
        let tilts = self.tilts_of(&vis);
        let tints = self.tints_of(&vis);
        let full = bounds(&vis.iter().map(|&i| outlines[i].clone()).collect::<Vec<_>>());
        // While the crop frame is drawn, the whole panorama is shown.
        let crop = if self.crop_edit.is_some() { None } else { self.crop };
        let box_ = crop.unwrap_or(full);
        let side = (box_.1 - box_.0).max(box_.3 - box_.2) + 1.0;
        let scale = (p.prev_px as f64 / side).min(1.0);
        let (imgs, scales, sizes, gains, gv) = self.compose_inputs(&vis, &g, scale);
        let sky = self.sky_job(&vis, &g);
        let force = self.force_job(&vis);
        let avoid = self.avoid_job(&vis);
        let uncropped = crop.is_none();
        self.spawn(tr("Rendering preview…"), move |tx| {
            let sky = sky.map(|j| j.finish(tx));
            let refs: Vec<&Img> = imgs.iter().map(|a| a.as_ref()).collect();
            let cp = ComposeParams { scale, projection: p.proj, f, c, blend: p.blend, lenses, sharpness: 3.0, deghost: 0.12, levels: None, sky, force, vignette: p.vignette, vignette_k: vig_k.clone(), tilts: tilts.clone(), avoid: avoid.clone(), tints: tints.clone() };
            let (mut img, cov) = compose(&refs, &gv, box_, &cp, &gains, &scales, &sizes, uncropped || p.autofill);
            if p.autofill {
                if let Some(c) = &cov {
                    let _ = tx.send(Msg::Status(tr("Filling the empty areas…").into()));
                    crate::fill::complete_img(&mut img, &crate::fill::Cover::from_bits(c), FILL_WORK_PREVIEW);
                }
            }
            Ok(Msg::Preview(img, box_, scale, outlines, if uncropped { cov } else { None }))
        });
    }

    /// Images (display copies if they are sharp enough for `scale`), their scales, sizes, gains and transforms.
    #[allow(clippy::type_complexity)]
    fn compose_inputs(&self, vis: &[usize], g: &[M3], scale: f64) -> (Vec<Arc<Img>>, Vec<f64>, Vec<(usize, usize)>, Vec<f64>, Vec<M3>) {
        let use_disp = vis.iter().all(|&i| scale <= self.items[i].f);
        let imgs = vis.iter().map(|&i| if use_disp { self.items[i].disp.clone() } else { self.items[i].img.clone() }).collect();
        let scales = vis.iter().map(|&i| if use_disp { self.items[i].f } else { 1.0 }).collect();
        let sizes = vis.iter().map(|&i| (self.items[i].img.h, self.items[i].img.w)).collect();
        let gains = vis.iter().map(|&i| self.items[i].gain * 2f64.powf(self.p.ev)).collect();
        let gv = vis.iter().map(|&i| g[i]).collect();
        (imgs, scales, sizes, gains, gv)
    }

    /// The sky alignment for rendering images `vis` placed by `g` (None without a turning sky).
    fn sky_job(&self, vis: &[usize], g: &[M3]) -> Option<SkyJob> {
        let l = self.layout.as_ref()?;
        let sm = l.sky.as_ref()?;
        let k = kmat(l.f, center(&self.items[l.ref_].img));
        let w = nalgebra::Vector3::new(sm.w[0], sm.w[1], sm.w[2]);
        let mut job = SkyJob { g: vec![None; vis.len()], maps: vec![None; vis.len()], todo: vec![] };
        for (kk, &i) in vis.iter().enumerate() {
            let Some(&dt) = sm.dt.get(i).filter(|d| d.is_finite()) else { continue };
            // Back in time by dt: the reference plane turned with the sky, then the image's own placement.
            let turn = k * rodrigues(&(w * -dt)) * inv(&k);
            let spin = self.spin(i);
            job.g[kk] = Some(g[i] * inv(&spin) * inv(&l.g[i]) * turn * l.g[i] * spin);
            match &self.items[i].sky_map {
                Some(m) => job.maps[kk] = Some(m.clone()),
                None => job.todo.push((kk, i, self.items[i].img.clone())),
            }
        }
        job.g.iter().any(|x| x.is_some()).then_some(job)
    }

    /// Where the preview shows open sky, for the sky grid (in the background):
    /// each photo's foreground (ground, trees, buildings) found on its screen
    /// copy, put together as the photos are.
    fn request_grid_sky(&mut self) {
        let (Some((f, c, g, vis, lens)), Some(pv)) = (self.geometry(), &self.pano) else { return };
        let key = self.pano_version;
        let (box_, scale) = (pv.box_, (pv.scale * 0.5).min(600.0 / (pv.box_.1 - pv.box_.0 + 1.0).max(pv.box_.3 - pv.box_.2 + 1.0)));
        let disp: Vec<(Arc<Img>, f64, (usize, usize))> = vis.iter().map(|&i| (self.items[i].disp.clone(), self.items[i].f, (self.items[i].img.h, self.items[i].img.w))).collect();
        let gv: Vec<M3> = vis.iter().map(|&i| g[i]).collect();
        let lenses: Vec<Lens> = vis.iter().map(|&i| lens[i]).collect();
        let proj = self.p.proj;
        let tx = self.tx.clone();
        self.grid_sky_busy = true;
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(|| {
                use rayon::prelude::*;
                // 1 where a photo shows sky, 0 on its foreground, at a quarter of its screen copy.
                let masks: Vec<(Img, f64)> = disp
                    .par_iter()
                    .map(|(d, fd, _)| {
                        let fg = crate::stitcher::stars::ground_mask(d);
                        let m = Img::from_fn(fg.h, fg.w, |y, x| if fg.v[y * fg.w + x] { [0.0; 3] } else { [1.0; 3] });
                        let k = *fd * fg.w as f64 / d.w as f64;
                        (m, k)
                    })
                    .collect();
                let refs: Vec<&Img> = masks.iter().map(|m| &m.0).collect();
                let scales: Vec<f64> = masks.iter().map(|m| m.1).collect();
                let sizes: Vec<(usize, usize)> = disp.iter().map(|d| d.2).collect();
                let n = refs.len();
                let cp = ComposeParams { scale, projection: proj, f, c, blend: Blend::Feather, lenses, sharpness: 3.0, deghost: 0.0, levels: None, sky: None, force: None, vignette: [0.0; 3], vignette_k: vec![1.0; n], tilts: vec![[0.0; 2]; n], avoid: vec![None; n], tints: vec![[1.0; 3]; n] };
                let (img, _) = compose(&refs, &gv, box_, &cp, &vec![1.0; n], &scales, &sizes, false);
                let mask = Bits::from_fn(img.h, img.w, |y, x| img.at(y, x)[0] > 0.5);
                (mask, box_, scale)
            });
            let _ = tx.send(Msg::GridSky(key, r.ok()));
        });
    }

    /// Re-render the visible part of the panorama at screen resolution (in the background).
    fn render_detail(&mut self, key: u64, box_: (f64, f64, f64, f64), scale: f64) {
        let Some((f, c, g, vis, lens)) = self.geometry() else { return };
        let (imgs, scales, sizes, gains, gv) = self.compose_inputs(&vis, &g, scale);
        let sky = self.sky_job(&vis, &g);
        let force = self.force_job(&vis);
        let avoid = self.avoid_job(&vis);
        let lenses: Vec<Lens> = vis.iter().map(|&i| lens[i]).collect();
        let vig_k: Vec<f64> = vis.iter().map(|&i| (1.0 + self.items[i].corr.vig).max(0.0)).collect();
        let tilts = self.tilts_of(&vis);
        let tints = self.tints_of(&vis);
        let (proj, blend, vignette, tx, ver) = (self.p.proj, self.p.blend, self.p.vignette, self.tx.clone(), self.pano_version);
        self.detail_busy = true;
        self.detail_inflight = Some(key);
        let moved = self.detail_moved.clone();
        moved.store(false, std::sync::atomic::Ordering::Relaxed);
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let sky = sky.map(|j| j.finish(&tx));
                let refs: Vec<&Img> = imgs.iter().map(|a| a.as_ref()).collect();
                let cp = ComposeParams { scale, projection: proj, f, c, blend, lenses, sharpness: 3.0, deghost: 0.12, levels: None, sky, force, vignette, vignette_k: vig_k.clone(), tilts: tilts.clone(), avoid: avoid.clone(), tints: tints.clone() };
                // A quick render first, so the view is sharp soon; the full
                // blend after it, unless the view has moved on meanwhile.
                compose_quick_first(&refs, &gv, box_, &cp, &gains, &scales, &sizes, &mut |quick| {
                    let more = !moved.load(std::sync::atomic::Ordering::Relaxed);
                    let _ = tx.send(Msg::Detail(key, quick, box_, scale, ver, !more));
                    more
                })
            }));
            match r {
                Ok(Some(img)) => {
                    let _ = tx.send(Msg::Detail(key, img, box_, scale, ver, true));
                }
                Ok(None) => {}
                Err(_) => {
                    let _ = tx.send(Msg::DetailFailed);
                }
            }
        });
    }

    fn snap(&self) -> Snap {
        Snap { items: self.items.clone(), pairs: self.pairs.clone(), ref_choice: self.ref_choice, layout: self.layout.clone(), crop: self.crop, p: self.p.clone(), pre: self.pre.clone() }
    }

    fn fingerprint(&self) -> u64 {
        let items: Vec<(&str, [f64; 2], f64, [f64; 2], usize, f64, Correction)> = self.items.iter().map(|i| (i.path.as_str(), i.offset, i.gain, i.tilt, i.mask.len(), i.mask.iter().map(|d| d.x + d.y + d.r).sum::<f64>(), i.corr)).collect();
        let pairs: Vec<(usize, usize, bool, usize)> = self.pairs.iter().map(|q| (q.i, q.j, q.ok, q.inl.len())).collect();
        let pre: Vec<u64> = self.items.iter().map(|i| i.pre.key()).collect();
        let trails: Vec<&Vec<Trail>> = self.items.iter().map(|i| i.trails.as_ref()).collect();
        hash_of(&format!("{items:?}{pairs:?}{:?}{:?}{:?}{}{pre:?}{:?}{trails:?}", self.ref_choice, self.crop, self.p, self.layout.is_some(), self.pre))
    }

    /// Record the state when it has changed and then stayed the same for a moment (a slider drag counts once).
    fn check_undo(&mut self) {
        if self.busy || self.pending_project.is_some() {
            return;
        }
        let fp = self.fingerprint();
        let Some((cfp, _)) = &self.committed else {
            self.committed = Some((fp, self.snap()));
            return;
        };
        if *cfp == fp {
            self.pending = None;
            return;
        }
        match self.pending {
            Some((pf, t)) if pf == fp => {
                if t.elapsed() > std::time::Duration::from_millis(400) {
                    self.commit(fp);
                }
            }
            _ => self.pending = Some((fp, std::time::Instant::now())),
        }
    }

    fn commit(&mut self, fp: u64) {
        let new = self.snap();
        if let Some((_, old)) = self.committed.take() {
            let label = describe(&old, &new);
            self.undo.push((old, label));
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
        self.committed = Some((fp, new));
        self.pending = None;
    }

    fn restore(&mut self, s: Snap) {
        self.items = s.items;
        self.pairs = s.pairs;
        self.ref_choice = s.ref_choice;
        self.layout = s.layout;
        self.crop = s.crop;
        self.p = s.p;
        self.pre = s.pre;
        self.pre_sel = self.pre_sel.filter(|&g| g < self.pre.groups.len());
        self.sel = self.sel.min(self.items.len().saturating_sub(1));
        self.selected.retain(|&i| i < self.items.len());
        self.committed = Some((self.fingerprint(), self.snap()));
        self.pending = None;
        if self.layout.is_some() && self.pairs.iter().any(|q| q.ok) && self.pano.is_some() {
            self.request_preview();
        } else {
            self.pano = None;
            if self.view == ViewKind::Pano {
                self.view = ViewKind::Image;
            }
        }
    }

    fn step(&mut self, redo: bool) {
        if self.busy {
            return;
        }
        self.crop_edit = None;
        // Points not used yet are no step of their own: kept for when the editor opens again.
        if let Some(cp) = self.cp.take() {
            self.cp_keep(cp);
        }
        self.mask_tex = None;
        // A change still settling counts first.
        let fp = self.fingerprint();
        if self.committed.as_ref().is_some_and(|c| c.0 != fp) {
            self.commit(fp);
        }
        let from = if redo { &mut self.redo } else { &mut self.undo };
        let Some((state, label)) = from.pop() else { return };
        let cur = self.committed.take().map(|c| c.1).unwrap_or_else(|| self.snap());
        if redo { self.undo.push((cur, label.clone())) } else { self.redo.push((cur, label.clone())) }
        self.restore(state);
        let msg = crate::trf!("{}: {}. ({} undo / {} redo steps left)", if redo { tr("Redone") } else { tr("Undone") }, label, self.undo.len(), self.redo.len());
        if self.busy || self.preview_pending {
            self.note_after = Some(msg);
        } else {
            self.status = msg;
        }
    }

    // ---------------- projects ----------------

    pub fn save_project(&mut self, path: &str) -> Result<String, String> {
        use toml::{Table, Value};
        let mut path = path.to_string();
        if !is_project(&path) {
            path += PROJECT_EXT;
        }
        let abs = std::path::absolute(&path).map_err(|e| e.to_string())?;
        let dir = abs.parent().unwrap_or(std::path::Path::new(".")).to_path_buf();
        let mut d = Table::new();
        d.insert("format".into(), "PanoStitch project".into());
        d.insert("version".into(), PROJECT_VERSION.into());
        let images: Vec<Value> = self
            .items
            .iter()
            .map(|it| {
                let mut t = Table::new();
                let ap = std::path::absolute(&it.path).unwrap_or_else(|_| it.path.clone().into());
                t.insert("path".into(), ap.to_string_lossy().to_string().into());
                t.insert("relative".into(), super::relpath(&ap, &dir).into());
                t.insert("offset".into(), Value::Array(vec![it.offset[0].into(), it.offset[1].into()]));
                t.insert("gain".into(), it.gain.into());
                if it.colour != [1.0; 3] {
                    // Colour factors from Even out (red, green, blue).
                    t.insert("colour".into(), Value::Array(it.colour.iter().map(|&v| v.into()).collect()));
                }
                if it.tilt != [0.0; 2] {
                    // Its own gradient taken out: ln brightness per half diagonal, right and down.
                    t.insert("gradient".into(), Value::Array(vec![it.tilt[0].into(), it.tilt[1].into()]));
                }
                if !it.corr.is_none() {
                    // Corrections by hand: turn (°, clockwise) and lens distortion added (k1, k2).
                    t.insert("turn".into(), it.corr.roll.into());
                    t.insert("lens_k1".into(), it.corr.k1.into());
                    t.insert("lens_k2".into(), it.corr.k2.into());
                    if it.corr.vig != 0.0 {
                        t.insert("vignetting".into(), it.corr.vig.into());
                    }
                }
                if !it.mask.is_empty() {
                    // Source mask: dabs [x, y, radius, erase (0/1)] in the image's pixels.
                    t.insert("mask".into(), Value::Array(it.mask.iter().map(|d| Value::Array([d.x, d.y, d.r, if d.erase { 1.0 } else { 0.0 }].into_iter().map(Value::from).collect())).collect()));
                }
                if !it.trails.is_empty() {
                    // Trails: [x0, y0, x1, y1, width, on (0/1), drawn by hand (0/1)] in the image's pixels as loaded.
                    t.insert("trails".into(), Value::Array(it.trails.iter().map(|tr_| Value::Array([tr_.a[0], tr_.a[1], tr_.b[0], tr_.b[1], tr_.width, if tr_.on { 1.0 } else { 0.0 }, if tr_.manual { 1.0 } else { 0.0 }].into_iter().map(Value::from).collect())).collect()));
                }
                Value::Table(t)
            })
            .collect();
        d.insert("images".into(), Value::Array(images));
        let mut l = Table::new();
        l.insert("raw_decoder".into(), self.p.decoder.name().into());
        l.insert("half_size".into(), self.p.half.into());
        if self.p.ignore_orient {
            l.insert("ignore_orientation".into(), true.into());
        }
        d.insert("loading".into(), Value::Table(l));
        let mut q = self.p.clone();
        d.insert("sliders".into(), Value::Table(sliders(&mut q).into_iter().map(|(n, v, _)| (n.to_string(), Value::from(v))).collect()));
        let mut m = Table::new();
        m.insert("pairs".into(), layout_name(self.p.layout).into());
        m.insert("model".into(), self.p.model.name().into());
        m.insert("lens distortion".into(), self.p.lens_fit.name().into());
        m.insert("projection".into(), self.p.proj.name().into());
        m.insert("blend".into(), self.p.blend.name().into());
        d.insert("menus".into(), Value::Table(m));
        let mut t = Table::new();
        t.insert("snake".into(), self.p.snake.into());
        t.insert("refine".into(), self.p.refine.into());
        t.insert("distortion per image".into(), self.p.lens_own.into());
        t.insert("plate_solve".into(), self.p.solve.into());
        t.insert("fill_empty".into(), self.p.autofill.into());
        t.insert("gradients_per_photo".into(), self.p.tilts.into());
        if self.p.vignette != [0.0; 3] {
            d.insert("vignetting".into(), Value::Array(self.p.vignette.iter().map(|&v| Value::from(v)).collect()));
        }
        t.insert("show unlinked images".into(), self.p.unlinked.into());
        t.insert("overlays".into(), self.overlays.into());
        t.insert("grid".into(), self.view_grid.into());
        d.insert("toggles".into(), Value::Table(t));
        d.insert("reference".into(), (self.ref_choice.map(|r| r + 1).unwrap_or(0) as i64).into());
        let arr = |v: Vec<f64>| Value::Array(v.into_iter().map(Value::from).collect());
        // The matches packed; the pairs placed by hand as text, as ever: PanoStitch to
        // v0.5 opens the project with these and matches the others again.
        let mut packed = Table::new();
        packed.insert("about".into(), "The matched points of all pairs, compressed. Delete this section to match again.".into());
        packed.insert("packed".into(), super::matchpack::pack(self.items.len(), self.pairs.iter().filter(|q| !q.manual))?.into());
        d.insert("matches".into(), Value::Table(packed));
        let pairs: Vec<Value> = self
            .pairs
            .iter()
            .enumerate()
            .filter(|(_, q)| q.manual)
            .map(|(at, pr)| {
                let mut t = Table::new();
                // Its place among all pairs.
                t.insert("at".into(), (at as i64).into());
                t.insert("a".into(), ((pr.i + 1) as i64).into());
                t.insert("b".into(), ((pr.j + 1) as i64).into());
                t.insert("H".into(), Value::Array((0..3).map(|r| arr((0..3).map(|c| pr.h[(r, c)]).collect())).collect()));
                t.insert("inliers".into(), Value::Array(pr.inl.iter().map(|&k| Value::from((k + 1) as i64)).collect()));
                t.insert("x1".into(), arr(pr.p1.iter().map(|q| q[0]).collect()));
                t.insert("y1".into(), arr(pr.p1.iter().map(|q| q[1]).collect()));
                t.insert("x2".into(), arr(pr.p2.iter().map(|q| q[0]).collect()));
                t.insert("y2".into(), arr(pr.p2.iter().map(|q| q[1]).collect()));
                t.insert("accepted".into(), pr.ok.into());
                t.insert("listed".into(), pr.listed.into());
                t.insert("message".into(), pr.msg.clone().into());
                if pr.stars {
                    t.insert("stars".into(), true.into());
                }
                if pr.manual {
                    t.insert("manual".into(), true.into());
                }
                Value::Table(t)
            })
            .collect();
        d.insert("pairs".into(), Value::Array(pairs));
        if let Some(c) = self.crop {
            d.insert("crop".into(), arr(vec![c.0, c.1, c.2, c.3]));
        }
        if !self.pre.is_none() || !self.pre.groups.is_empty() {
            // Pre-edits: of all photos, and of groups (their photos by number, from 1).
            let mut t = Table::new();
            if self.pre.hot {
                t.insert("hot_pixels".into(), true.into());
            }
            if let Ok(Value::Table(a)) = Value::try_from(self.pre.all) {
                t.insert("all".into(), Value::Table(a));
            }
            let groups: Vec<Value> = self
                .pre
                .groups
                .iter()
                .filter_map(|g| {
                    let Ok(Value::Table(mut e)) = Value::try_from(g.edit) else { return None };
                    e.insert("name".into(), g.name.clone().into());
                    e.insert("images".into(), Value::Array((0..self.items.len()).filter(|&i| g.paths.contains(&self.items[i].path)).map(|i| Value::from((i + 1) as i64)).collect()));
                    Some(Value::Table(e))
                })
                .collect();
            t.insert("groups".into(), Value::Array(groups));
            d.insert("pre_edit".into(), Value::Table(t));
        }
        std::fs::write(&path, toml::to_string(&d).map_err(|e| e.to_string())?).map_err(|e| crate::trf!("Cannot save {}: {}", path, e))?;
        self.project = Some(path.clone());
        self.saved_fp = Some(self.fingerprint());
        super::remember_project(&path);
        Ok(path)
    }

    pub fn open_project(&mut self, path: &str) {
        if self.busy {
            self.status = tr("Busy – wait for the current step to finish.").into();
            return;
        }
        match self.parse_project(path) {
            Ok((paths, pd)) => {
                super::remember_project(path);
                self.pending_project = Some(pd);
                self.items.clear();
                self.list_changed();
                self.add_paths_keep(paths);
            }
            Err(e) => self.status = crate::trf!("Error: {}", tr_msg(&e)),
        }
    }

    fn parse_project(&mut self, path: &str) -> Result<(Vec<String>, ProjData), String> {
        use toml::Value;
        let text = std::fs::read_to_string(path).map_err(|e| crate::trf!("Project file not found: {} ({})", path, e))?;
        let d: toml::Table = text.parse().map_err(|e| crate::trf!("Cannot read {}: {}", basename(path), e))?;
        if d.get("format").and_then(|v| v.as_str()) != Some("PanoStitch project") {
            return Err(crate::trf!("{} is not a PanoStitch project.", basename(path)));
        }
        if d.get("version").and_then(|v| v.as_integer()).is_some_and(|v| v > PROJECT_VERSION) {
            return Err(crate::trf!("{} was saved by a newer version of PanoStitch. Update PanoStitch to open it.", basename(path)));
        }
        // Read before anything of the open panorama changes.
        let packed = match d.get("matches").and_then(|m| m.get("packed")).and_then(|v| v.as_str()) {
            Some(t) => super::matchpack::unpack(t).ok_or_else(|| crate::trf!("Cannot read {}: {}", basename(path), tr("the matched points in it are damaged")))?,
            None => Vec::new(),
        };
        let dir = std::path::absolute(path).map_err(|e| e.to_string())?.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let num = |v: &Value| v.as_float().or_else(|| v.as_integer().map(|i| i as f64));
        let tbl = |k: &str| d.get(k).and_then(|v| v.as_table()).cloned().unwrap_or_default();
        let l = tbl("loading");
        if let Some(dec) = l.get("raw_decoder").and_then(|v| v.as_str()).and_then(RawDecoder::from_name) {
            self.p.decoder = if dec == RawDecoder::Auto || io::available_raw_decoders().contains(&dec) { dec } else { RawDecoder::Auto };
        }
        if let Some(h) = l.get("half_size").and_then(|v| v.as_bool()) {
            self.p.half = h;
        }
        self.p.ignore_orient = l.get("ignore_orientation").and_then(|v| v.as_bool()).unwrap_or(false);
        let sl = tbl("sliders");
        let mut q = self.p.clone();
        for (n, _, mut set) in sliders(&mut q) {
            if let Some(v) = sl.get(n).and_then(num) {
                set(&mut self.p, v);
            }
        }
        let m = tbl("menus");
        let ms = |k: &str| m.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        if let Some(l) = [Layout::All, Layout::Sequential, Layout::Grid].into_iter().find(|l| layout_name(*l) == ms("pairs")) {
            self.p.layout = l;
        }
        if let Some(v) = Model::from_name(&ms("model")) {
            self.p.model = v;
        }
        if let Some(v) = LensFit::from_name(&ms("lens distortion")) {
            self.p.lens_fit = v;
        }
        if let Some(v) = Projection::from_name(&ms("projection")) {
            self.p.proj = v;
        }
        if let Some(v) = Blend::from_name(&ms("blend")) {
            self.p.blend = v;
        }
        let t = tbl("toggles");
        let tb = |k: &str| t.get(k).and_then(|v| v.as_bool());
        self.p.snake = tb("snake").unwrap_or(self.p.snake);
        self.p.refine = tb("refine").unwrap_or(self.p.refine);
        self.p.lens_own = tb("distortion per image").unwrap_or(self.p.lens_own);
        self.p.solve = tb("plate_solve").unwrap_or(self.p.solve);
        self.p.autofill = tb("fill_empty").unwrap_or(self.p.autofill);
        self.p.tilts = tb("gradients_per_photo").unwrap_or(self.p.tilts);
        self.p.vignette = match d.get("vignetting").and_then(|v| v.as_array()) {
            Some(a) if a.len() == 3 => [0, 1, 2].map(|k| a[k].as_float().unwrap_or(0.0)),
            _ => [0.0; 3],
        };
        self.p.unlinked = tb("show unlinked images").unwrap_or(self.p.unlinked);
        self.overlays = tb("overlays").unwrap_or(self.overlays);
        self.view_grid = tb("grid").unwrap_or(self.view_grid);
        // Find the images: stored absolute path, else relative to the project file.
        let recs = d.get("images").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let mut paths = Vec::new();
        let mut offsets = Vec::new();
        let mut colours = Vec::new();
        let mut corrs = Vec::new();
        let mut masks = Vec::new();
        let mut trails: Vec<Vec<Trail>> = Vec::new();
        let mut missing = Vec::new();
        for r in &recs {
            let ap = r.get("path").and_then(|v| v.as_str()).unwrap_or("");
            let rel = dir.join(r.get("relative").and_then(|v| v.as_str()).unwrap_or(""));
            let found = if std::path::Path::new(ap).is_file() { Some(ap.to_string()) } else if rel.is_file() { Some(rel.to_string_lossy().to_string()) } else { None };
            let off = r.get("offset").and_then(|v| v.as_array()).map(|a| [a.first().and_then(num).unwrap_or(0.0), a.get(1).and_then(num).unwrap_or(0.0)]).unwrap_or([0.0; 2]);
            let tilt = r.get("gradient").and_then(|v| v.as_array()).filter(|a| a.len() == 2).map(|a| [num(&a[0]).unwrap_or(0.0), num(&a[1]).unwrap_or(0.0)]).unwrap_or([0.0; 2]);
            offsets.push((off, r.get("gain").and_then(num).unwrap_or(1.0), tilt));
            colours.push(r.get("colour").and_then(|v| v.as_array()).filter(|a| a.len() == 3).map(|a| [0, 1, 2].map(|k| num(&a[k]).filter(|v| v.is_finite() && *v > 0.0).unwrap_or(1.0))).unwrap_or([1.0; 3]));
            let rn = |k: &str| r.get(k).and_then(num).filter(|v| v.is_finite()).unwrap_or(0.0);
            corrs.push(Correction { roll: rn("turn"), k1: rn("lens_k1"), k2: rn("lens_k2"), vig: rn("vignetting") });
            trails.push(
                r.get("trails")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|d| d.as_array())
                            .filter(|d| d.len() == 7)
                            .filter_map(|d| {
                                let v: Vec<f64> = d.iter().filter_map(num).filter(|v| v.is_finite()).collect();
                                (v.len() == 7 && v[4] > 0.0).then(|| Trail { a: [v[0], v[1]], b: [v[2], v[3]], width: v[4], on: v[5] > 0.5, manual: v[6] > 0.5 })
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
            );
            masks.push(
                r.get("mask")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|d| d.as_array()).filter(|d| d.len() == 4).filter_map(|d| Some(MaskDab { x: num(&d[0])?, y: num(&d[1])?, r: num(&d[2])?, erase: num(&d[3])? > 0.5 })).collect())
                    .unwrap_or_default(),
            );
            match found {
                Some(p) => paths.push(p),
                None => {
                    missing.push(basename(ap));
                    paths.push(String::new());
                }
            }
        }
        let fv = |v: Option<&Value>| -> Vec<f64> { v.and_then(|a| a.as_array()).map(|a| a.iter().filter_map(num).collect()).unwrap_or_default() };
        let mut pairs = packed;
        for r in d.get("pairs").and_then(|v| v.as_array()).cloned().unwrap_or_default() {
            // Numbers from 1 in the file; anything else is skipped (a damaged or hand-edited project).
            let idx = |k: &str| r.get(k).and_then(|v| v.as_integer()).filter(|&i| i >= 1).map(|i| i as usize - 1);
            let (Some(a), Some(b)) = (idx("a"), idx("b")) else { continue };
            let rows: Vec<Vec<f64>> = r.get("H").and_then(|v| v.as_array()).map(|a| a.iter().map(|row| fv(Some(row))).collect()).unwrap_or_default();
            if rows.len() != 3 || rows.iter().any(|r| r.len() != 3) {
                continue;
            }
            let h = M3::new(rows[0][0], rows[0][1], rows[0][2], rows[1][0], rows[1][1], rows[1][2], rows[2][0], rows[2][1], rows[2][2]);
            let pts = |x: &str, y: &str| fv(r.get(x)).into_iter().zip(fv(r.get(y))).map(|(a, b)| [a, b]).collect::<Vec<Pt>>();
            let (mut p1, mut p2) = (pts("x1", "y1"), pts("x2", "y2"));
            let n = p1.len().min(p2.len());
            p1.truncate(n);
            p2.truncate(n);
            let inl: Vec<usize> = fv(r.get("inliers")).into_iter().filter(|&k| k >= 1.0 && k <= n as f64).map(|k| k as usize - 1).collect();
            let at = r.get("at").and_then(|v| v.as_integer()).map_or(pairs.len(), |k| (k.max(0) as usize).min(pairs.len()));
            pairs.insert(at, PairRes {
                i: a,
                j: b,
                p1: Arc::new(p1),
                p2: Arc::new(p2),
                h,
                inl: Arc::new(inl),
                ok: r.get("accepted").and_then(|v| v.as_bool()).unwrap_or(false),
                listed: r.get("listed").and_then(|v| v.as_bool()).unwrap_or(true),
                msg: r.get("message").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                stars: r.get("stars").and_then(|v| v.as_bool()).unwrap_or(false),
                manual: r.get("manual").and_then(|v| v.as_bool()).unwrap_or(false),
            });
        }
        let pt = tbl("pre_edit");
        let edit = |v: Option<&Value>| v.and_then(|v| v.clone().try_into::<PreEdit>().ok()).unwrap_or_default();
        self.pre = PreEdits {
            hot: pt.get("hot_pixels").and_then(|v| v.as_bool()).unwrap_or(false),
            all: edit(pt.get("all")),
            groups: pt
                .get("groups")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .map(|g| PreGroup {
                            name: g.get("name").and_then(|v| v.as_str()).unwrap_or("Group").to_string(),
                            edit: edit(Some(g)),
                            paths: g.get("images").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|k| k.as_integer()).filter(|&k| k >= 1).filter_map(|k| paths.get(k as usize - 1)).filter(|p| !p.is_empty()).cloned().collect()).unwrap_or_default(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        };
        (self.pre_sel, self.pre_view) = (None, None);
        let reference = d.get("reference").and_then(|v| v.as_integer()).filter(|&r| r > 0).map(|r| r as usize - 1);
        let crop = d.get("crop").map(|v| fv(Some(v))).filter(|c| c.len() == 4).map(|c| (c[0], c[1], c[2], c[3]));
        Ok((paths, ProjData { path: path.to_string(), offsets, colours, corrs, masks, trails, missing, pairs, reference, crop }))
    }

    /// Images of an opened project, placed as saved. `items[k]` belongs to record k.
    fn apply_project(&mut self, items: Vec<Option<Item>>, failed: Vec<String>, pd: ProjData) {
        let mut newidx = vec![None; items.len()];
        let mut painted = Vec::new();
        self.items.clear();
        for (k, it) in items.into_iter().enumerate() {
            if let Some(mut it) = it {
                (it.offset, it.gain, it.tilt) = pd.offsets[k];
                it.colour = pd.colours.get(k).copied().unwrap_or([1.0; 3]);
                self.even_auto = false;
                it.corr = pd.corrs.get(k).copied().unwrap_or_default();
                it.mask = Arc::new(pd.masks.get(k).cloned().unwrap_or_default());
                newidx[k] = Some(self.items.len());
                self.items.push(it);
                if let Some(t) = pd.trails.get(k).filter(|t| !t.is_empty()) {
                    painted.push((self.items.len() - 1, t.clone()));
                }
            }
        }
        self.set_trails_many(painted);
        self.pairs = pd
            .pairs
            .into_iter()
            .filter_map(|mut q| {
                let (i, j) = (newidx.get(q.i).copied().flatten()?, newidx.get(q.j).copied().flatten()?);
                (q.i, q.j) = (i, j);
                Some(q)
            })
            .collect();
        self.ref_choice = pd.reference.and_then(|r| newidx.get(r).copied().flatten());
        self.sel = 0;
        self.selected = if self.items.is_empty() { Default::default() } else { [0].into_iter().collect() };
        self.pano = None;
        let note = self.relayout_now();
        self.crop = pd.crop;
        self.undo.clear();
        self.redo.clear();
        self.committed = None;
        self.project = Some(pd.path.clone());
        self.saved_fp = Some(self.fingerprint());
        let failed: Vec<String> = failed.into_iter().filter(|f| !f.is_empty()).collect();
        self.status = crate::trf!("Opened {}: {} images, {} pairs.{}{}{}", basename(&pd.path), self.items.len(), self.pairs.iter().filter(|q| q.ok).count(), note, if pd.missing.is_empty() { String::new() } else { crate::trf!(" Missing files: {}.", pd.missing.join(", ")) }, if failed.is_empty() { String::new() } else { crate::trf!(" Could not load: {}.", failed.join("; ")) });
        if self.pairs.iter().any(|q| q.ok) {
            self.vstate.fit = true;
            self.pairsel = self.pairs.iter().position(|q| q.listed).unwrap_or(0);
            self.note_after = Some(self.status.clone());
            self.request_preview();
        } else {
            self.view = ViewKind::Image;
        }
    }

    /// Estimated memory and disk space for saving the area `box_` as a file of type `ext`.
    fn save_needs(&self, box_: (f64, f64, f64, f64), ext: &str) -> SaveNeeds {
        let scale = self.out_scale();
        let nat = self.layout.as_ref().and_then(|l| self.items.get(l.ref_)).map(|it| it.native).unwrap_or(1.0);
        let (w0, h0) = (box_.1 - box_.0 + 1.0, box_.3 - box_.2 + 1.0);
        // Photos read again at full size are kept in half precision (6 bytes per
        // pixel). Shrunk photos also get averaged smaller copies (a third more,
        // in half precision).
        let again = scale > 1.0;
        let reread: f64 = self.visible().iter().map(|&i| &self.items[i]).map(|it| if again && it.native > 1.0 { (it.img.w * it.img.h) as f64 * it.native.powi(2) * 6.0 * 1.34 } else { (it.img.w * it.img.h) as f64 * 6.0 * 0.34 }).sum();
        let (w, h) = ((w0 * scale).round().max(1.0), (h0 * scale).round().max(1.0));
        // The panorama is kept in the file's own format and rendered in bands of
        // at least BAND_MIN rows (the smart blend keeps several layers per pixel).
        let work = if self.p.blend == Blend::Smart { 64.0 } else { 32.0 };
        let per_px = out_bytes_per_px(ext) + work * (BAND_MIN / h).min(1.0);
        let bpp = match ext {
            "jpg" | "jpeg" => 1.0,
            "fits" | "fit" | "fts" | "xisf" => 12.0,
            _ => 6.0, // 16-bit TIFF / PNG, uncompressed at most
        };
        SaveNeeds { w, h, w0, h0, nat, reread, per_px, mem: reread + w * h * per_px, file: w * h * bpp + 50e6 }
    }

    /// How much saving at the current size enlarges the photos: the most, and
    /// the share of the panorama enlarged over 1.25× (None: no preview yet).
    fn enlargement(&mut self) -> Option<(f64, f64)> {
        let pv = self.pano.as_ref()?;
        let key = hash_of(&format!("{:?}{}{:?}{}{:?}", pv.box_, self.out_scale(), self.p.proj, self.pano_version, self.p.focal));
        if let Some((k, v)) = self.enl {
            if k == key {
                return v;
            }
        }
        let box_ = pv.box_;
        let v = (|| {
            let (f, c, g, vis, lens) = self.geometry()?;
            let gv: Vec<M3> = vis.iter().map(|&i| g[i]).collect();
            let sizes: Vec<(usize, usize)> = vis.iter().map(|&i| (self.items[i].img.h, self.items[i].img.w)).collect();
            let native: Vec<f64> = vis.iter().map(|&i| self.items[i].native).collect();
            let cp = ComposeParams { scale: self.out_scale(), projection: self.p.proj, f, c, lenses: vis.iter().map(|&i| lens[i]).collect(), ..Default::default() };
            render::enlargement(&gv, &sizes, &native, box_, &cp)
        })();
        self.enl = Some((key, v));
        v
    }

    /// Render scale of the saved panorama (output px per loaded px of the reference photo).
    fn out_scale(&self) -> f64 {
        let nat = self.layout.as_ref().and_then(|l| self.items.get(l.ref_)).map(|it| it.native).unwrap_or(1.0);
        self.p.out_pct / 100.0 * nat
    }

    /// Size (w, h) in px the saved panorama will have, from the last preview's area.
    fn out_size(&self) -> Option<(usize, usize)> {
        let p = self.pano.as_ref()?;
        let s = self.out_scale();
        let (w, h) = (p.img.w as f64 / p.scale, p.img.h as f64 / p.scale);
        Some((((w * s).round() as usize).max(1), ((h * s).round() as usize).max(1)))
    }

    /// The colour space of the saved panorama: the photos' own (an Adobe RGB
    /// stack, a phone's Display P3) when they all share one, else sRGB, as
    /// RAW and most JPEG photos are. FITS / XISF data is linear sRGB; shown
    /// (not saved linear) it is sRGB, as before.
    fn out_profile(&self, vis: &[usize], linear: bool, stretched: bool) -> io::Icc {
        let mut each = vis.iter().map(|&i| {
            let path = &self.items[i].path;
            if io::is_astro(path) {
                io::Icc::Own(if linear { io::Profile::LinearSrgb } else { io::Profile::Srgb })
            } else {
                io::Icc::read(path)
            }
        });
        let first = each.next().unwrap_or(io::Icc::Own(io::Profile::Srgb));
        let icc = if each.all(|p| p == first) { first } else { io::Icc::Own(io::Profile::Srgb) };
        if !linear && stretched {
            icc.stretched()
        } else {
            icc
        }
    }

    fn save_full(&mut self, out: String) {
        let Some((f, c, g, vis, lens)) = self.geometry() else { return };
        let p = self.p.clone();
        let o: Vec<Vec<Pt>> = vis.iter().map(|&i| outline(&g[i], self.items[i].img.h, self.items[i].img.w, p.proj, f, c, lens[i], 24)).collect();
        let lenses: Vec<Lens> = vis.iter().map(|&i| lens[i]).collect();
        let vig_k: Vec<f64> = vis.iter().map(|&i| (1.0 + self.items[i].corr.vig).max(0.0)).collect();
        let tilts = self.tilts_of(&vis);
        let tints = self.tints_of(&vis);
        let box_ = self.crop.unwrap_or_else(|| bounds(&o));
        let scale = self.out_scale();
        let (w, h) = (((box_.1 - box_.0 + 1.0) * scale).round().max(1.0), ((box_.3 - box_.2 + 1.0) * scale).round().max(1.0));
        if w.max(h) > 60_000.0 {
            self.status = crate::trf!("The panorama would be {}×{} px; lower the output size, check the pairs or use another projection.", w, h);
            return;
        }
        let (imgs, mut scales, sizes, gains, gv) = self.compose_inputs(&vis, &g, scale);
        let sky = self.sky_job(&vis, &g);
        let force = self.force_job(&vis);
        let avoid = self.avoid_job(&vis);
        let linear = io::holds_linear(&io::ext_of(&out)) && self.save_linear.unwrap_or_else(|| io::is_astro(&out));
        let profile = self.out_profile(&vis, linear, p.stretched());
        // The camera data of the reference photo (else of the first one shown).
        let camera = super::CameraData::now();
        let exif_from = self.layout.as_ref().map(|l| l.ref_).filter(|r| vis.contains(r)).or(vis.first().copied()).map(|i| self.items[i].path.clone());
        // Above the loaded resolution, read RAWs loaded at half size again at full
        // size. (Not for parts a projection enlarges below 100 %, e.g. the top of
        // a Mercator: at night the stars are wider than two pixels, so the
        // half-size photo loses nothing there and full size only adds noise.)
        let reread: Vec<Reread> = vis.iter().enumerate().filter(|(_, &i)| self.items[i].native > 1.0 && scale > 1.0).map(|(k, &i)| {
            let it = &self.items[i];
            (k, it.path.clone(), it.native, it.pre, it.load_options(p.decoder, true), it.hot.clone(), it.trails.clone())
        }).collect();
        if let Err(e) = crate::sys::check_writable(&out) {
            self.status = e;
            return;
        }
        // Enough memory and disk space? Running out would make the whole system stop responding.
        let dir = std::path::Path::new(&out).parent().filter(|d| !d.as_os_str().is_empty()).map(|d| d.to_path_buf()).unwrap_or_else(|| ".".into());
        let ext = io::ext_of(&out);
        let nd = self.save_needs(box_, &ext);
        if let Err(e) = nd.check(&dir, true) {
            self.status = e;
            return;
        }
        // Sky coordinates (WCS) for FITS / XISF, when photos were found on the star
        // catalogue; not for a panorama with made-up parts (Fill empty areas).
        let wcs: Vec<crate::io::fits::Card> = match self.sky_mapping() {
            Some((r, spread, n)) if io::is_astro(&out) && !p.autofill => {
                let fr = crate::stitcher::wcs::Frame { f, scale, umin: box_.0, vmin: box_.2, h: h as usize };
                crate::stitcher::wcs::panorama_cards(p.proj, &r, fr, &format!("From {n} plate-solved photos; stars off by {spread:.2} deg (rms)."))
            }
            _ => Vec::new(),
        };
        let with_wcs = !wcs.is_empty();
        let cropped = self.crop.is_some();
        let meta = (vis.len(), self.items.len(), cropped);
        let out_name = out.clone();
        let started = self.spawn(tr("Rendering the panorama…"), move |tx| {
            let mut srcs: Vec<Source> = imgs.into_iter().map(Source::Full).collect();
            let nre = reread.len();
            let done = std::sync::atomic::AtomicUsize::new(0);
            // Several at a time, as many as the free memory allows (decoding a RAW
            // takes about 48 bytes per pixel for a moment).
            let need = |(k, _, nat, ..): &Reread| 48.0 * (sizes[*k].0 * sizes[*k].1) as f64 * nat * nat;
            let full = crate::sys::map_in_memory(&reread, need, |(k, path, _, pre, opt, hot, tr_)| {
                let r = io::load_any(path, opt).ok().and_then(|full| {
                    let (h0, w0) = sizes[*k];
                    let (rx, ry) = (full.w as f64 / w0 as f64, full.h as f64 / h0 as f64);
                    // Only if it is the same picture, just larger (same orientation and aspect).
                    (rx > 1.0 && (rx - ry).abs() < 0.02 * rx).then(|| {
                        // With its pre-edit and trails, as the photo loaded for stitching.
                        let mut full = crate::stitcher::pre::develop(full, pre, hot, w0, rx, io::is_astro(path));
                        for t in tr_.iter().filter(|t| t.on) {
                            trails::inpaint(&mut full, t, rx);
                        }
                        (HalfImg::from_img(&full), rx)
                    })
                });
                let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                let _ = tx.send(Msg::Status(crate::trf!("Reading {}/{} at full size: {}", n, nre, basename(path))));
                r
            });
            for ((k, ..), r) in reread.iter().zip(full) {
                if let Some((img, rx)) = r {
                    srcs[*k] = Source::Half(img);
                    scales[*k] = rx;
                }
            }
            let refs: Vec<&Source> = srcs.iter().collect();
            let sky = sky.map(|j| j.finish(tx));
            let cp = ComposeParams { scale, projection: p.proj, f, c, blend: p.blend, lenses, sharpness: 3.0, deghost: 0.12, levels: None, sky, force, vignette: p.vignette, vignette_k: vig_k.clone(), tilts: tilts.clone(), avoid: avoid.clone(), tints: tints.clone() };
            let (wu, hu) = (w as usize, h as usize);
            let astro = io::is_astro(&out);
            // The panorama in the file's own format, filled band by band.
            let mut buf = match out_bytes_per_px(&io::ext_of(&out)) as usize {
                3 => OutBuf::U8(vec![0; wu * hu * 3]),
                6 => OutBuf::U16(vec![0; wu * hu * 3]),
                _ => OutBuf::F32(Img::new(hu, wu)),
            };
            // Bands as large as half the free memory allows (one band = the whole panorama when it fits).
            let work = if p.blend == Blend::Smart { 64.0 } else { 32.0 };
            let free = (crate::sys::available_memory() - crate::sys::memory_reserve()).max(0.0);
            let band_rows = ((0.5 * free / (work * wu as f64)) as usize).max(BAND_MIN as usize);
            let bands = hu.div_ceil(band_rows.min(hu).max(1));
            let mut done_rows = 0usize;
            let mut cover = p.autofill.then(|| crate::fill::Cover::new(hu, wu));
            let (wc, hc) = compose_bands(&refs, &gv, box_, &cp, &gains, &scales, &sizes, band_rows, p.autofill, &mut |y0, img, cov| {
                if let (Some(all), Some(c)) = (cover.as_mut(), cov) {
                    all.set_rows(y0, &c.v);
                }
                let img = if linear { img } else { look(&img, 1.0, &p) };
                if img.w != wu || y0 + img.h > hu {
                    return Err(crate::trf!("internal error: band {}×{} at row {} of {}×{}", img.w, img.h, y0, wu, hu));
                }
                let (a, b) = (y0 * wu * 3, (y0 + img.h) * wu * 3);
                match &mut buf {
                    OutBuf::U8(v) => v[a..b].copy_from_slice(&io::to_rgb8(&img)),
                    OutBuf::U16(v) => v[a..b].copy_from_slice(&io::to_rgb16(&img)),
                    OutBuf::F32(full) => full.px[y0 * wu..(y0 + img.h) * wu].copy_from_slice(&img.px),
                }
                done_rows += img.h;
                if bands > 1 {
                    let _ = tx.send(Msg::Status(crate::trf!("Rendering the panorama ({}×{} px) in {} bands: {} %", w, h, bands, 100 * done_rows / hu)));
                }
                Ok(())
            })?;
            if (wc, hc) != (wu, hu) {
                return Err(crate::trf!("internal error: rendered {}×{} px, expected {}×{}", wc, hc, wu, hu));
            }
            let mut filled = 0usize;
            if let Some(cover) = &cover {
                let status = |_: &str| {
                    let _ = tx.send(Msg::Status(tr("Filling the empty areas…").into()));
                };
                let mut canvas = BufCanvas { buf: &mut buf, w: wu, h: hu };
                filled = crate::fill::complete(&mut canvas, cover, FILL_WORK, &status);
            }
            let _ = tx.send(Msg::Status(crate::trf!("Writing {}…", basename(&out))));
            let meta = io::Meta::with(profile, exif_from.as_deref().and_then(|p| camera.read(p)));
            match buf {
                OutBuf::U8(v) => io::save_rgb8_with(&out, wu, hu, v, 95, &meta)?,
                OutBuf::U16(v) => io::save_rgb16_with(&out, wu, hu, v, &meta)?,
                OutBuf::F32(img) => io::save_panorama_with(&out, &img, &wcs)?,
            }
            let fill_note = if filled > 0 { crate::trf!(", {} % made up to fill the empty areas", format!("{:.1}", 100.0 * filled as f64 / (wu * hu) as f64)) } else { String::new() };
            Ok(Msg::Saved((wu, hu), crate::trf!("Saved {} ({}×{} px, {} images{}{}{}{}).", out, wu, hu, refs.len(), if cropped { tr(", cropped") } else { "" }, if linear { if astro { tr(", linear 32-bit") } else { tr(", linear") } } else if p.stretched() { tr(", stretched as shown") } else { "" }, fill_note, if with_wcs { tr(", with sky coordinates (WCS)") } else { "" })))
        });
        if started {
            self.job_is_save = true;
            self.saving_to = Some(out_name);
            self.save_meta = meta;
        }
    }

    /// The summary shown when saving a panorama has finished or failed.
    fn save_report(&self, ok: Result<(usize, usize), &str>) -> super::JobReport {
        let (used, total, cropped) = self.save_meta;
        let secs = self.job_t0.map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0);
        let mut r = match ok {
            Ok(_) => super::JobReport::new(tr("Panorama saved"), true),
            Err(e) => super::JobReport::new(tr("Panorama not saved"), false).row(tr("Error"), tr_msg(e)),
        };
        r = r.row(tr("Photos"), if used == total { format!("{used}") } else { crate::trf!("{} of {} (the others did not match)", used, total) });
        if self.work_secs > 0.0 {
            r = r.row(tr("Stitching"), crate::trf!("{} (loading, matching, previews)", super::duration(self.work_secs)));
        }
        r = r.row(tr("Saving"), super::duration(secs));
        if let (Ok((w, h)), Some(p)) = (ok, &self.saving_to) {
            r = r.row(tr("Size"), format!("{w}×{h} px ({:.1} MP){}", (w * h) as f64 / 1e6, if cropped { tr(", cropped") } else { "" }));
            r = r.row(tr("File"), format!("{} ({})", basename(p), super::file_size(p))).file(p);
        }
        r
    }

    /// Take in what the background jobs sent (also while the tab is not on show).
    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        if self.items.is_empty() {
            // New photos get their first-preview look again.
            self.auto_done = false;
        }
        self.poll_messages(ctx);
        // A job has ended: count its time (saving is reported on its own).
        if !self.busy {
            if let Some(t0) = self.job_t0.take() {
                if !self.job_is_save {
                    self.work_secs += t0.elapsed().as_secs_f64();
                }
                self.job_is_save = false;
            }
        }
    }

    fn poll_messages(&mut self, ctx: &egui::Context) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Status(s) => self.status = s,
                Msg::Error(e) => {
                    if self.job_is_save {
                        self.report = Some(self.save_report(Err(&e)));
                        self.saving_to = None;
                        self.post_after = false;
                    }
                    self.status = crate::trf!("Error: {}", tr_msg(&e));
                    self.busy = false;
                    self.preview_pending = false;
                    self.note_after = None;
                }
                Msg::Saved(size, s) => {
                    self.report = Some(self.save_report(Ok(size)));
                    if let Some(p) = self.saving_to.take() {
                        if std::mem::take(&mut self.post_after) {
                            self.to_finish.push(p.clone());
                        }
                        self.last_pano = Some(p);
                    }
                    self.status = s;
                    self.busy = false;
                }
                Msg::Detail(key, img, box_, scale, ver, last) => {
                    if last {
                        self.detail_busy = false;
                        self.detail_inflight = None;
                    }
                    if self.pano.is_some() && ver == self.pano_version {
                        let tex = texture(ctx, "detail", &self.shown_img(&img, 1.0, self.pano.as_ref().map(|p| &p.img)));
                        let tk = (self.p.black.to_bits(), self.p.mid.to_bits(), self.p.white.to_bits(), self.disp_key());
                        self.detail = Some(Detail { ver, tex, tex_key: tk, img, box_, scale });
                        if self.detail_req.is_some_and(|r| r.0 == key) {
                            self.detail_req = None;
                        }
                    }
                }
                Msg::DetailFailed => {
                    self.detail_busy = false;
                    self.detail_inflight = None;
                }
                Msg::GridSky(key, m) => {
                    self.grid_sky_busy = false;
                    if let Some((mask, box_, scale)) = m {
                        self.grid_sky = Some(GridSky { key, mask, box_, scale });
                    } else {
                        // Could not be made: show the grid everywhere rather than ask again.
                        self.grid_sky = Some(GridSky { key, mask: Bits::from_fn(1, 1, |_, _| true), box_: (0.0, 0.0, 0.0, 0.0), scale: 0.0 });
                    }
                }
                Msg::Vignetting(vis, v) => {
                    self.p.vignette = v.b;
                    self.even_auto = false;
                    for (k, &i) in vis.iter().enumerate() {
                        if let Some(it) = self.items.get_mut(i) {
                            it.gain = v.gains[k].clamp(0.3, 3.0);
                            it.tilt = v.tilts[k];
                        }
                    }
                    self.busy = false;
                    self.status = crate::trf!("Vignetting taken out: the corners were {} EV darker; the photos' brightness evened out too ({} points compared).", format!("{:.2}", -v.corner_ev()), v.samples);
                    let worst = v.tilts.iter().map(|&t| crate::stitcher::vignette::tilt_ev(t)).fold(0.0, f64::max);
                    if self.p.tilts && worst > 0.0 {
                        self.status += &crate::trf!(" Gradients per photo up to {} EV from the middle to a corner.", format!("{worst:.2}"));
                    }
                    self.note_after = Some(self.status.clone());
                    self.request_preview();
                }
                Msg::PreApplied(i, path, img, disp, f, pre, hot, px) => self.pre_replace(i, &path, img, disp, f, pre, hot, px),
                Msg::PreDone(n, failed) => {
                    self.busy = false;
                    self.status = crate::trf!("Pre-edited {} photo(s).", n);
                    if !failed.is_empty() {
                        self.status += &format!("\n{}", crate::trf!("Could not read: {}", failed.join("; ")));
                    }
                    if self.pano.is_some() {
                        self.note_after = Some(self.status.clone());
                        self.request_preview();
                    }
                }
                Msg::TrailsFound(found, n) => {
                    self.busy = false;
                    let mut added = 0;
                    let mut todo = Vec::new();
                    for (path, new) in found {
                        let Some(i) = self.items.iter().position(|it| it.path == path) else { continue };
                        let mut all = self.items[i].trails.as_ref().clone();
                        for t in new {
                            if !all.iter().any(|o| same_trail(o, &t)) {
                                all.push(t);
                                added += 1;
                            }
                        }
                        todo.push((i, all));
                    }
                    self.set_trails_many(todo);
                    let total: usize = self.items.iter().map(|it| it.trails.len()).sum();
                    self.status = crate::trf!("Searched {} photo(s): {} new trail(s), {} in all. Switch off any that is not a trail.", n, added, total);
                    if self.pano.is_some() {
                        self.note_after = Some(self.status.clone());
                        self.request_preview();
                    }
                }
                Msg::PreOrig(path, img) => {
                    if let Some(v) = self.pre_view.as_mut().filter(|v| v.path == path) {
                        v.orig = Some(img);
                    }
                }
                Msg::PreShown(path, key, img) => {
                    if let Some(v) = self.pre_view.as_mut().filter(|v| v.path == path) {
                        v.computing = None;
                        v.img = Some((key, img));
                        v.tex = None;
                    }
                }
                Msg::SkyMaps(ms) => {
                    for (i, m) in ms {
                        if let Some(it) = self.items.get_mut(i) {
                            it.sky_map = Some(m);
                        }
                    }
                }
                Msg::Loaded(items, failed) if self.pending_project.is_some() => {
                    self.busy = false;
                    let pd = self.pending_project.take().unwrap();
                    self.apply_project(items, failed, pd);
                }
                Msg::Loaded(items, failed) => {
                    self.busy = false;
                    let items: Vec<Item> = items.into_iter().flatten().collect();
                    let (lowmem, failed): (Vec<String>, Vec<String>) = failed.into_iter().filter(|f| !f.is_empty()).partition(|f| f.starts_with(LOWMEM));
                    let lowmem_note = if lowmem.is_empty() {
                        String::new()
                    } else {
                        crate::trf!("\nMemory is almost full: {} image(s) were not loaded ({}). {}Close other programs, or stitch fewer images at a time.", lowmem.len(), lowmem.iter().map(|f| f.trim_start_matches(LOWMEM)).collect::<Vec<_>>().join(", "), if self.p.half { "" } else { tr("Switch on “RAW at half size” (a quarter of the memory) and add them again. ") })
                    };
                    let astro = items.iter().any(|it| io::is_astro(&it.path));
                    let n = items.len();
                    let n0 = self.items.len();
                    self.items.extend(items);
                    self.sel = self.items.len().saturating_sub(1);
                    self.selected = [self.sel].into_iter().collect();
                    let old_of: Vec<Option<usize>> = (0..self.items.len()).map(|k| (k < n0).then_some(k)).collect();
                    self.list_changed_from(&old_of);
                    self.view = ViewKind::Image;
                    self.vstate.fit = true;
                    let mut note = String::new();
                    if astro && !self.p.stretched() {
                        // FITS / XISF data is usually linear: stretch for viewing.
                        let all: Vec<[f32; 3]> = self.items.iter().filter(|it| io::is_astro(&it.path)).flat_map(|it| it.disp.px.iter().step_by(7).copied().collect::<Vec<_>>()).collect();
                        let (b, m, w) = auto_stretch(&Img::from_vec(1, all.len(), all), 0.25, 2.8);
                        (self.p.black, self.p.mid, self.p.white) = (b, m, w);
                        note = tr(" Auto stretch applied for viewing (FITS / XISF data is linear).").into();
                    }
                    self.status = format!("{}{note}{}{lowmem_note}", crate::trf!("Loaded {} image(s). Next: “Run all steps” (or detect, match, preview).", n), if failed.is_empty() { String::new() } else { crate::trf!("\nSkipped {}:\n{}", failed.len(), failed.join("\n")) });
                }
                Msg::Detected(feats) => {
                    self.busy = false;
                    let changed: Vec<usize> = feats.iter().map(|f| f.0).collect();
                    for (i, f, key) in feats {
                        if let Some(it) = self.items.get_mut(i) {
                            it.feats = Some(f);
                            it.featkey = Some(key);
                        }
                    }
                    // Pairs of images with new features are stale.
                    self.pairs.retain(|q| !changed.contains(&q.i) && !changed.contains(&q.j));
                    if !changed.is_empty() {
                        let _ = self.relayout_now();
                    }
                    self.view = ViewKind::Image;
                    self.status = tr("Features detected. Look for keypoints spread over the overlap areas. If there are too few, open “Advanced” in this step and lower “Corner threshold” or raise “Denoise (σ px)”. Then match.").into();
                }
                Msg::Matched { feats, stars, solved, pairs, layout, msg } => {
                    self.busy = false;
                    for (i, f, key) in feats {
                        if let Some(it) = self.items.get_mut(i) {
                            it.feats = Some(f);
                            it.featkey = Some(key);
                        }
                    }
                    for (i, s) in stars {
                        if let Some(it) = self.items.get_mut(i) {
                            it.stars = Some(s);
                        }
                    }
                    for (i, s) in solved {
                        if let Some(it) = self.items.get_mut(i) {
                            it.solved = Some(s);
                        }
                    }
                    self.pairs = pairs;
                    self.layout = layout;
                    self.crop = None;
                    let msg = msg + &self.uncut_view();
                    // (the simple view has no list of pairs)
                    self.status = if self.show.simple { msg.clone() } else { crate::trf!("{} Inspect pairs in the Pair menu, then preview.", msg) };
                    if self.preview_pending {
                        self.note_after = Some(crate::trf!("Done. {}", msg));
                    }
                    // Even out by itself (issue #8: a patchy day sky until Even out was clicked).
                    let as_shot = self.items.iter().all(|it| it.gain == 1.0 && it.colour == [1.0; 3]);
                    if self.auto_even && (as_shot || self.even_auto) && self.p.vignette == [0.0; 3] {
                        let night = self.looks_night() || self.layout.as_ref().is_some_and(|l| l.sky.is_some());
                        let told = if night {
                            // Not done by itself on a night sky: said only when the photos differ visibly (issue #15).
                            self.even_out_factors().filter(|_| as_shot).map(|c| most_uneven(&c)).filter(|d| d.0.max(d.1) > UNEVEN_EV).map(|(ev, cast)| crate::trf!("The photos differ by up to {} EV in brightness and {} EV in colour; night photos are not evened out by themselves. If a step shows in the sky, press “Even out”, then “Vignetting”.", format!("{ev:.2}"), format!("{cast:.2}")))
                        } else {
                            self.even_out_now()
                        };
                        if let Some(t) = told {
                            self.even_auto |= !night;
                            for s in [Some(&mut self.status), self.note_after.as_mut()].into_iter().flatten() {
                                s.push(' ');
                                s.push_str(&t);
                            }
                        }
                    }
                    if !self.preview_pending {
                        self.view = ViewKind::Pair;
                        self.vstate.fit = true;
                    }
                }
                Msg::Preview(img, box_, scale, outlines, covered) => {
                    self.busy = false;
                    let fit = self.view != ViewKind::Pano || self.pano.is_none();
                    self.pano_version += 1;
                    self.detail = None;
                    self.pano = Some(Preview { img, tex: None, tex_key: (0, 0, 0, 0), box_, scale, outlines, covered, view: self.rendering_view });
                    self.view = ViewKind::Pano;
                    if fit {
                        self.vstate.fit = true;
                    }
                    self.status = self.note_after.take().unwrap_or_else(|| tr("Preview ready. Drag to pan, wheel to zoom (detail sharpens). Click an image to select it; Ctrl+drag or arrow keys move it.").into());
                    if self.first_preview_look() {
                        self.request_preview();
                    }
                }
            }
        }
        if !self.busy && self.preview_pending {
            self.preview_pending = false;
            self.request_preview();
        }
        if let Some((rx, what)) = &self.dialog {
            if let Ok(r) = rx.try_recv() {
                let what = *what;
                self.dialog = None;
                match r {
                    Picked::NoTool => self.status = tr_msg(dialogs::NO_DIALOG),
                    Picked::Save(Some(p)) if what == "save" => {
                        // A name typed without a type gets the chosen one; a type chosen in the dialog shows in the panel.
                        let p = dialogs::with_image_ext(&p, self.save_format.unwrap_or(self.auto_format()));
                        let e = match io::ext_of(&p).as_str() {
                            "tiff" => "tif".to_string(),
                            "jpeg" => "jpg".to_string(),
                            "fit" | "fts" => "fits".to_string(),
                            e => e.to_string(),
                        };
                        if let Some(f) = io::OUTPUT_FORMATS.iter().find(|f| f.0 == e) {
                            if f.0 != self.auto_format() || self.save_format.is_some() {
                                self.save_format = Some(f.0);
                            }
                        }
                        self.save_full(p)
                    }
                    Picked::Save(Some(p)) if what == "saveproj" => match self.save_project(&p) {
                        Ok(p) => self.status = crate::trf!("Saved project {}.", p),
                        Err(e) => self.status = crate::trf!("Error: {}", tr_msg(&e)),
                    },
                    Picked::Files(ps) if what == "openproj" => {
                        if let Some(p) = ps.first() {
                            self.open_project(&p.clone());
                        }
                    }
                    Picked::Files(ps) => self.add_paths(ps),
                    Picked::Save(_) => {}
                }
            }
        }
    }

    /// What the Image view's picture of photo `i` depends on (`orig`: as
    /// read, its trails not painted over).
    fn tex_key(&self, i: usize, orig: bool) -> (String, u64) {
        (self.items[i].path.clone(), self.items[i].pre.key() ^ self.p.ev.to_bits() ^ self.p.black.to_bits().rotate_left(7) ^ self.p.mid.to_bits().rotate_left(13) ^ self.p.white.to_bits().rotate_left(19) ^ self.disp_key().rotate_left(29)
            // The trails painted over (changed, also by undo): a new picture.
            ^ self.items[i].trails.iter().filter(|t| t.on && !orig).fold(0u64, |h, t| {
                [t.a[0], t.a[1], t.b[0], t.b[1], t.width].iter().fold(h, |h, v| (h ^ v.to_bits()).wrapping_mul(0x100000001b3))
            }).rotate_left(37))
    }

    pub fn t_view_key(&self, i: usize) -> u64 {
        self.tex_key(i, self.view_orig()).1
    }

    /// The Image view shows the photos as read: the Satellite trails section
    /// open (its marks show what is painted over) and not "View fixed".
    fn view_orig(&self) -> bool {
        (self.trails_open && !self.trails_fixed) || self.trail_draw
    }

    fn tex_for(&mut self, ctx: &egui::Context, i: usize) -> egui::TextureHandle {
        self.tex_of(ctx, i, false)
    }

    fn tex_of(&mut self, ctx: &egui::Context, i: usize, orig: bool) -> egui::TextureHandle {
        let orig = orig && !self.items[i].trail_px.is_empty();
        let key = self.tex_key(i, orig);
        if let Some(t) = self.tex_cache.get(&key) {
            return t.clone();
        }
        if self.tex_cache.len() > 64 {
            self.tex_cache.clear();
        }
        let disp = if orig {
            let it = &self.items[i];
            let mut img = it.img.as_ref().clone();
            for p in it.trail_px.iter().rev() {
                trails::restore(&mut img, p);
            }
            disp_of(&Arc::new(img)).0
        } else {
            self.items[i].disp.clone()
        };
        let t = texture(ctx, &key.0, &self.shown_img(&disp, 2f64.powf(self.p.ev), None));
        self.tex_cache.insert(key, t.clone());
        t
    }

    /// The lens distortion the refinement found, in words.
    fn lens_summary(&self) -> String {
        let Some(l) = &self.layout else { return String::new() };
        if !self.p.refine || self.p.lens_fit == LensFit::Off {
            return tr("Lens distortion not fitted.").into();
        }
        let ks: Vec<(f64, f64)> = l.members.iter().filter_map(|&i| l.lenses.get(i)).map(|x| (x.k1, x.k2)).collect();
        let range = |v: Vec<f64>| {
            let (lo, hi) = (v.iter().copied().fold(f64::MAX, f64::min), v.iter().copied().fold(f64::MIN, f64::max));
            if hi - lo < 5e-4 { format!("{lo:.3}") } else { format!("{lo:.3} … {hi:.3}") }
        };
        let k1 = range(ks.iter().map(|k| k.0).collect());
        if self.p.lens_fit == LensFit::Poly {
            crate::trf!("Lens distortion: k1 = {}, k2 = {}.", k1, range(ks.iter().map(|k| k.1).collect()))
        } else {
            crate::trf!("Lens distortion: k1 = {}.", k1)
        }
    }

    /// Turn and lens distortion of the selected images, by hand. True when changed.
    fn correction_ui(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(it) = self.items.get(self.sel) else {
            ui.label(tr("Add images first."));
            return false;
        };
        let mut c = it.corr;
        let found = self.layout.as_ref().and_then(|l| l.lenses.get(self.sel).copied());
        let mut ch = false;
        egui::Grid::new("corr_grid").num_columns(2).show(ui, |ui| {
            ch |= angle(ui, tr("Turn (°)"), &mut c.roll, 20.0, true);
            ch |= slider(ui, tr("Distortion k1 +"), &mut c.k1, -0.3..=0.3, 0.0005, 0.0);
            ch |= slider(ui, tr("Distortion k2 +"), &mut c.k2, -0.3..=0.3, 0.0005, 0.0);
            ch |= slider(ui, tr("Vignetting ±"), &mut c.vig, -1.0..=1.0, 0.05, 0.0);
        });
        if let Some(fl) = found {
            ui.label(egui::RichText::new(crate::trf!("Found by the refinement: k1 = {}, k2 = {}; with the correction k1 = {}, k2 = {}.", format!("{:.4}", fl.k1), format!("{:.4}", fl.k2), format!("{:.4}", fl.k1 + c.k1), format!("{:.4}", fl.k2 + c.k2))).weak().size(12.0));
        }
        ui.label(egui::RichText::new(tr("Turn: for a photo that sits a little rotated against its neighbours (about its own centre). k1 bends straight lines: − barrel, + pincushion. k2 acts mostly in the corners: with the opposite sign of k1 it corrects the wavy \"moustache\" distortion. Both are added to what the refinement found. Vignetting ±: this photo's share of the vignetting correction (step 4): −1 none, 0 as the others, +1 twice as strong. All of them apply to the selected images.")).weak().size(12.0));
        let targets = self.targets();
        if ch {
            for &i in &targets {
                self.items[i].corr = c;
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Reset")).on_hover_text(tr("No turn, distortion as found (the selected images)")).clicked() {
                for &i in &targets {
                    self.items[i].corr = Correction::default();
                }
                ch = true;
            }
            if ui.button(tr("Distortion to all images")).on_hover_text(tr("The same k1 and k2 correction for every image (one lens)")).clicked() {
                for it in self.items.iter_mut() {
                    (it.corr.k1, it.corr.k2) = (c.k1, c.k2);
                }
                ch = true;
            }
        });
        ch
    }

    fn nudge(&mut self, dx: f64, dy: f64) {
        let Some(l) = &self.layout else { return };
        if self.sel == l.ref_ {
            self.status = tr("The reference image stays fixed; select another image to nudge (or use Pitch / Roll).").into();
            return;
        }
        let s = self.pano.as_ref().map(|p| p.scale).unwrap_or(1.0);
        self.items[self.sel].offset[0] += dx / s;
        self.items[self.sel].offset[1] += dy / s;
        self.request_preview();
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.poll(ctx);
        self.check_undo();
        let mut redo_preview = false;
        egui::Panel::left("stitch_left").default_size(400.0).size_range(380.0..=700.0).resizable(true).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("sl").show(ui, |ui| self.left_panel(ui));
        });
        egui::Panel::right("stitch_right").default_size(350.0).size_range(320.0..=600.0).resizable(true).show(ui, |ui| {
            // What makes the file never scrolls out of view.
            egui::Panel::bottom("stitch_save").resizable(false).show(ui, |ui| self.save_box(ui));
            let steps = egui::ScrollArea::vertical().id_salt("sr").auto_shrink([false, false]);
            super::to_report(steps, self.report.is_some(), &mut self.report_seen).show(ui, |ui| redo_preview = self.right_panel(ui));
        });
        egui::CentralPanel::default().show(ui, |ui| self.center(ui, ctx));
        if redo_preview && self.pano.is_some() {
            self.request_preview();
        }
    }

    fn left_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("⇪ Open project…")).on_hover_text(tr("Ctrl+O")).clicked() {
                self.ask_open_project();
            }
            if ui.button(tr("⬇ Save project…")).on_hover_text(tr("Ctrl+S saves to the open project at once")).clicked() {
                self.ask_save_project(false);
            }
        });
        ui.heading(tr("Images"));
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Add…")).clicked() && self.dialog.is_none() {
                self.dialog = Some((dialogs::pick_images(), "add"));
            }
            if ui.button(tr("Remove")).clicked() {
                self.remove_selected();
            }
            if ui.button(if self.show.simple { tr("Clear") } else { tr("Clear all") }).clicked() && !self.busy {
                self.selected = (0..self.items.len()).collect();
                self.remove_selected();
            }
            if ui.button("▲").clicked() {
                self.move_selected(-1);
            }
            if ui.button("▼").clicked() {
                self.move_selected(1);
            }
        });
        let r = ui.add(egui::TextEdit::singleline(&mut self.pathbox).hint_text(tr("…or type a file/folder path + Enter")).desired_width(ui.available_width().min(420.0)));
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.pathbox.trim().is_empty() {
            let t = self.pathbox.trim().to_string();
            self.pathbox.clear();
            if is_project(&t) {
                self.open_project(&dialogs::expand_paths(&t)[0]);
            } else {
                self.add_paths(dialogs::expand_paths(&t));
            }
        }
        let (ctrl, shift) = ui.input(|i| (i.modifiers.command, i.modifiers.shift));
        let mut clicked: Option<usize> = None;
        let list = egui::ScrollArea::vertical().id_salt("list").max_height(160.0).show(ui, |ui| {
            if self.items.is_empty() {
                ui.weak(tr("(no images)"));
            }
            let refi = self.layout.as_ref().map(|l| l.ref_);
            for (i, it) in self.items.iter().enumerate() {
                let kp = it.feats.as_ref().map(|f| format!(" {}kp", f.pts.len())).unwrap_or_default();
                let unl = self.layout.as_ref().is_some_and(|l| self.pairs.iter().any(|p| p.ok) && l.comp[i] != l.comp[l.ref_]);
                let star = if it.solved.as_ref().and_then(|s| s.found()).is_some() { " ★" } else { "" };
                let txt = format!("{}{:>3} {}{kp}{star}{}", if Some(i) == refi { "R" } else { " " }, i + 1, basename(&it.path), if unl { tr("  UNLINKED") } else { "" });
                let on = self.selected.contains(&i) || i == self.sel;
                let mut rt = egui::RichText::new(txt).monospace();
                if i == self.sel {
                    rt = rt.strong();
                }
                if ui.selectable_label(on, rt).clicked() {
                    clicked = Some(i);
                }
            }
        });
        if let Some(k) = clicked {
            // Click selects, Ctrl-click adds / removes one, Shift-click selects a range.
            if shift && !self.items.is_empty() {
                let (a, b) = (self.sel.min(k), self.sel.max(k));
                self.selected.extend(a..=b);
            } else if ctrl {
                if !self.selected.remove(&k) {
                    self.selected.insert(k);
                }
            } else {
                self.selected = [k].into_iter().collect();
            }
            self.sel = k;
            if self.view != ViewKind::Pano {
                self.view = ViewKind::Image;
                self.vstate.fit = true;
            }
        }
        // Delete removes, Ctrl+A selects all, while the mouse is over the list.
        let over = ui.rect_contains_pointer(list.inner_rect);
        if over && !ui.ctx().egui_wants_keyboard_input() {
            let (del, all) = ui.input(|i| (i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace), i.modifiers.command && i.key_pressed(egui::Key::A)));
            if del {
                self.remove_selected();
            } else if all {
                self.selected = (0..self.items.len()).collect();
            }
        }
        let show = self.show;
        egui::Grid::new("load").num_columns(2).show(ui, |ui| {
            // The reference: often what decides a panorama that came out wrong (day or night).
            ui.label(tr("Reference"));
            let names: Vec<String> = self.items.iter().enumerate().map(|(i, it)| format!("{}: {}", i + 1, basename(&it.path))).collect();
            let cur = self.ref_choice.map(|r| names.get(r).cloned().unwrap_or_default()).unwrap_or_else(|| tr("auto (centre)").into());
            let before = self.ref_choice;
            egui::ComboBox::from_id_salt("ref").selected_text(cur).width(250.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.ref_choice, None, tr("auto (centre)"));
                for (i, n) in names.iter().enumerate() {
                    ui.selectable_value(&mut self.ref_choice, Some(i), n);
                }
            });
            ui.end_row();
            if before != self.ref_choice && !self.pairs.is_empty() {
                let note = self.relayout_now() + &self.uncut_view();
                self.status = crate::trf!("Reference changed.{}", note);
                if self.pano.is_some() {
                    self.request_preview();
                }
            }
            ui.label(egui::RichText::new(tr("Preset")).strong());
            egui::ComboBox::from_id_salt("preset").selected_text(tr("choose…")).show_ui(ui, |ui| {
                for name in PRESETS.into_iter().filter(|n| show.night || !NIGHT_PRESETS.contains(n)) {
                    if ui.selectable_label(false, tr(name)).clicked() {
                        let note = self.p.preset(name);
                        self.status = crate::trf!("Preset “{}”: {} Next: Run all steps.", tr(name), note);
                    }
                }
            });
            ui.end_row();
        });
        super::advanced(ui, show, "load_adv", |ui| {
            egui::Grid::new("load_raw").num_columns(2).show(ui, |ui| {
                let mut decs = vec![RawDecoder::Auto];
                decs.extend(io::available_raw_decoders());
                combo(ui, tr("RAW via"), &mut self.p.decoder, &decs, |d| d.name());
                ui.label("");
                ui.checkbox(&mut self.p.half, tr("RAW at half size"));
                ui.end_row();
                ui.label("");
                ui.checkbox(&mut self.p.ignore_orient, tr("Ignore EXIF orientation")).on_hover_text(tr("Load the photos as the camera's sensor recorded them, not turned upright by their orientation tag: for photos whose tags are wrong or mixed (e.g. shot pointing straight up or down). Applies to images added afterwards."));
                ui.end_row();
            });
        });
        self.pre_section(ui);
        if self.show.night {
            self.trails_section(ui);
        } else {
            (self.trails_open, self.trail_draw) = (false, false);
        }
        let trails = (Sec::Trails, self.items.iter().any(|it| !it.trails.is_empty()));
        sections::note(ui, &[(Sec::PreEdit, !self.pre.is_none()), trails][..if self.show.night { 2 } else { 1 }]);
        ui.separator();
        if self.show.simple {
            if ui.add(egui::Button::new(egui::RichText::new(tr("▶ Run all steps")).strong())).on_hover_text(tr("Ctrl+Enter")).clicked() {
                self.match_pairs(None, true);
            }
            return;
        }
        ui.heading(tr("1 · Features"));
        super::advanced(ui, show, "feat_adv", |ui| {
            egui::Grid::new("feat").num_columns(2).show(ui, |ui| {
                slider(ui, tr("Detection size (px)"), &mut self.p.det_px, 500..=6000, 100.0, Params::default().det_px);
                slider(ui, tr("Max keypoints"), &mut self.p.nkp, 500..=15000, 500.0, Params::default().nkp);
                slider(ui, tr("Corner threshold"), &mut self.p.thr, 0.0..=0.02, 0.0001, Params::default().thr);
                slider(ui, tr("Denoise (σ px)"), &mut self.p.denoise, 0.0..=4.0, 0.05, Params::default().denoise);
            });
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Detect features")).clicked() {
                self.detect_only();
            }
            if ui.add(egui::Button::new(egui::RichText::new(tr("▶ Run all steps")).strong())).on_hover_text(tr("Ctrl+Enter")).clicked() {
                self.match_pairs(None, true);
            }
        });
        ui.separator();
        ui.heading(tr("2 · Matching"));
        if self.show.night {
            ui.checkbox(&mut self.p.solve, tr("plate solve photos of the sky")).on_hover_text(tr("Photos that are (nearly) all sky are found on a star catalogue (Hipparcos and Tycho-2, to magnitude 8). Two that overlap are linked by the stars identified in both: pairs the matching missed are linked, and a wrong match is corrected. Photos with landscape are left to the other matching. Takes under a second per photo."));
        }
        super::advanced(ui, show, "match_adv", |ui| {
        egui::Grid::new("match").num_columns(2).show(ui, |ui| {
            combo(ui, tr("Pairs"), &mut self.p.layout, &[Layout::All, Layout::Sequential, Layout::Grid], |l| match l { Layout::All => "all pairs", Layout::Sequential => "sequential", Layout::Grid => "grid" }); // tr
            if self.p.layout == Layout::Grid {
                slider(ui, tr("Grid columns"), &mut self.p.cols, 1..=60, 1.0, Params::default().cols);
                ui.label("");
                ui.checkbox(&mut self.p.snake, tr("snake (every 2nd row reversed)"));
                ui.end_row();
            }
            slider(ui, tr("Ratio test"), &mut self.p.ratio, 0.5..=0.95, 0.005, Params::default().ratio);
            slider(ui, tr("Max distance"), &mut self.p.maxd, 0.1..=0.5, 0.005, Params::default().maxd);
            slider(ui, tr("RANSAC tol. (px)"), &mut self.p.tol, 0.5..=20.0, 0.1, Params::default().tol);
            slider(ui, tr("Min. inliers"), &mut self.p.mininl, 6..=100, 1.0, Params::default().mininl);
            combo(ui, tr("Model"), &mut self.p.model, &Model::ALL, |m| m.name());
            ui.label("");
            if ui.checkbox(&mut self.p.refine, tr("global refinement")).changed() && !self.pairs.is_empty() {
                let note = self.relayout_now();
                self.status = crate::trf!("Global refinement {}.{}", if self.p.refine { tr("on") } else { tr("off") }, note);
            }
            ui.end_row();
            if self.p.refine && self.p.model == Model::Homography {
                let before = (self.p.lens_fit, self.p.lens_own);
                combo(ui, tr("Lens distortion"), &mut self.p.lens_fit, &LensFit::ALL, |m| m.name());
                if self.p.lens_fit != LensFit::Off {
                    ui.label("");
                    ui.checkbox(&mut self.p.lens_own, tr("each image its own distortion")).on_hover_text(tr("Off: one distortion for all photos (one lens at one focal length). On: each photo gets its own, kept close to the common one where its points say little: for a zoom that changed between the shots, or photos from different lenses. Each photo's rotation is always refined on its own."));
                    ui.end_row();
                }
                if (self.p.lens_fit, self.p.lens_own) != before && !self.pairs.is_empty() {
                    let note = self.relayout_now();
                    self.status = format!("{}{note}", self.lens_summary());
                }
            }
        });
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Match")).clicked() {
                self.match_pairs(None, false);
            }
            let cur = self.pairs.get(self.pairsel).map(|q| (q.i, q.j));
            if ui.button(tr("Re-match pair")).clicked() {
                match cur {
                    Some(ij) => self.match_pairs(Some(vec![ij]), false),
                    None => self.status = tr("Choose a pair first.").into(),
                }
            }
            if ui.button(tr("✚ Control points…")).on_hover_text(tr("Place matching points by hand on two images, as in PTGui: for pairs the program could not match or matched wrongly")).clicked() {
                self.open_cp();
            }
            if ui.button(tr("Discard pair")).clicked() && !self.busy {
                if let Some(q) = self.pairs.get_mut(self.pairsel) {
                    q.ok = false;
                    q.msg = tr("Discarded by you. Use Re-match pair to try it again.").into();
                    let note = self.relayout_now() + &self.uncut_view();
                    self.status = crate::trf!("Pair discarded; placement updated.{}", note);
                    if self.pano.is_some() {
                        self.request_preview();
                    }
                }
            }
        });
        let mut picked = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("Pair"));
            let label = |q: &PairRes| format!("{}–{}  {}", q.i + 1, q.j + 1, if q.ok { crate::trf!("{} inliers", q.inl.len()) } else { tr("rejected").into() });
            let cur = self.pairs.get(self.pairsel).filter(|q| q.listed).map(label).unwrap_or_else(|| tr("(none)").into());
            egui::ComboBox::from_id_salt("pair").selected_text(cur).width(150.0).show_ui(ui, |ui| {
                for (k, q) in self.pairs.iter().enumerate().filter(|(_, q)| q.listed) {
                    if ui.selectable_label(k == self.pairsel, label(q)).clicked() {
                        self.pairsel = k;
                        self.view = ViewKind::Pair;
                        self.vstate.fit = true;
                        picked = Some((q.i, q.j));
                    }
                }
            });
            ui.checkbox(&mut self.show_outliers, tr("outliers"));
        });
        // An open control-point editor goes to the pair chosen.
        if let Some((i, j)) = picked.filter(|_| self.cp.is_some()) {
            self.cp_open(i, j);
        }
        if let Some(q) = self.pairs.get(self.pairsel) {
            ui.label(egui::RichText::new(&q.msg).size(12.5));
        }
    }

    /// Always in view under the steps: the file's type, what it will hold, and
    /// the buttons that make it.
    fn save_box(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(tr("Format"));
            let night = self.show.night;
            // "automatic" says what it means for these photos.
            let auto = self.auto_format();
            let auto_name = match auto { "jpg" => "JPEG", "fits" => "FITS", "xisf" => "XISF", _ => "TIFF" };
            let cur = self.save_format.and_then(|e| io::OUTPUT_FORMATS.iter().find(|f| f.0 == e)).map(|f| f.1.to_string()).unwrap_or_else(|| format!("{}: {auto_name}", tr("automatic")));
            egui::ComboBox::from_id_salt("savefmt").selected_text(cur).width(240.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.save_format, None, tr("automatic")).on_hover_text(tr("Like the photos: JPEG when all are JPEG, FITS or XISF when all are; otherwise 16-bit TIFF"));
                for (e, d) in io::OUTPUT_FORMATS.into_iter().filter(|(e, _)| night || !io::is_astro(&format!("x.{e}"))) {
                    ui.selectable_value(&mut self.save_format, Some(e), d);
                }
            });
        });
        let auto = self.auto_format();
        let ext = self.save_format.unwrap_or(auto);
        let linear = self.saves_linear_now();
        // Linear or stretched: a choice for the night sky; daylight photos are saved as shown.
        if self.show.night && io::holds_linear(ext) {
            ui.horizontal_wrapped(|ui| {
                for (v, t) in [(false, tr("Stretched (for viewing)")), (true, tr("Linear (for processing)"))] {
                    if ui.radio(linear == v, t).on_hover_text(super::save_kind_tip(v)).clicked() {
                        self.save_linear = Some(v);
                    }
                }
            });
        }
        let what = if linear {
            tr("The file gets the light as measured: dark in ordinary viewers, best for further processing.")
        } else if self.show.night && !self.disp_processed {
            tr("The file will hold the stretched picture (View: As saved shows it).")
        } else {
            tr("The file gets the picture you see.")
        };
        let size = self.out_size().map(|(w, h)| format!(" {w} × {h} px ({:.1} MP)", (w * h) as f64 / 1e6)).unwrap_or_default();
        ui.label(egui::RichText::new(format!("{what}{size}")).size(12.5));
        // What saving needs, against what is free: on the button; here only when it is not enough.
        let mut needs = String::new();
        if let (Some(pv), Some(first)) = (&self.pano, self.items.first()) {
            let nd = self.save_needs(pv.box_, ext);
            let dir = std::path::Path::new(&first.path).parent().filter(|d| !d.as_os_str().is_empty()).map(|d| d.to_path_buf()).unwrap_or_else(|| ".".into());
            let (mem, disk) = crate::sys::free_cached(&dir);
            needs = crate::trf!("needs ≈ {} memory ({} free), file ≤ {}{}", gb(nd.mem), gb((mem - memory_reserve()).max(0.0)), gb(nd.file), disk.map(|d| crate::trf!(" ({} free here)", gb(d as f64))).unwrap_or_default());
            if let Err(e) = nd.check(&dir, false) {
                ui.add(egui::Label::new(egui::RichText::new(format!("⚠ {needs}")).color(Color32::from_rgb(220, 120, 0)).size(12.5)).wrap()).on_hover_text(e);
            }
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let big = |t: &str, w: f32| egui::Button::new(egui::RichText::new(t).strong().size(15.0)).min_size(egui::vec2(w, 34.0));
            if ui.add(big(tr("◐ Preview"), 105.0)).on_hover_text(format!("{} (P)", tr("Makes the panorama small and fast, to look at. Saves nothing."))).clicked() {
                self.request_preview();
            }
            let w = ui.available_width();
            if ui.add(big(tr("⬇ Save panorama…"), w)).on_hover_text(format!("{} ({})\n{needs}", tr("Makes the panorama at full size and saves it: choose the name and folder."), tr("Ctrl+Shift+S")).trim_end().to_string()).clicked() {
                self.ask_save_pano();
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("⬇ Save & post-process…")).on_hover_text(tr("Save the panorama, then open it in the Post-processing tab")).clicked() {
                self.ask_save_pano();
                self.post_after = self.dialog.as_ref().is_some_and(|d| d.1 == "save");
            }
            if let Some(p) = self.last_pano.clone() {
                if ui.button(tr("✎ Post-process")).on_hover_text(crate::trf!("Open {} in the Post-processing tab: crop, curves, colour, noise", basename(&p))).clicked() {
                    self.to_finish.push(p);
                }
            }
        });
        ui.add_space(4.0);
    }

    /// Returns whether the preview should be re-rendered.
    fn right_panel(&mut self, ui: &mut egui::Ui) -> bool {
        let mut redo = false;
        if let Some(r) = &self.report {
            if r.ui(ui) {
                self.report = None;
            }
            ui.add_space(4.0);
        }
        ui.heading(tr("3 · Projection"));
        egui::Grid::new("proj").num_columns(2).show(ui, |ui| {
            if combo(ui, tr("Projection"), &mut self.p.proj, &Projection::ALL, |p| p.name()) {
                self.uncut_view();
                self.crop = None;
                self.vstate.fit = true;
                redo = true;
            }
            // Framing in Simple: yaw, pitch, roll and the horizon tools (the focal once changed).
            if !self.show.simple || self.p.focal != Params::default().focal {
                redo |= slider(ui, tr("Focal (× auto)"), &mut self.p.focal, 0.3..=3.0, 0.005, Params::default().focal);
            }
            redo |= angle(ui, tr("Yaw (°)"), &mut self.p.yaw, 180.0, false);
            redo |= angle(ui, tr("Pitch (°)"), &mut self.p.pitch, 90.0, true);
            redo |= angle(ui, tr("Roll (°)"), &mut self.p.roll, 45.0, true);
        });
        ui.horizontal_wrapped(|ui| {
            let ok = horizon::supported(self.p.proj);
            let off = tr("Not for this projection: it bends every level line. For rectilinear, cylindrical, spherical, Mercator, Hammer and Mollweide.");
            if ui.add_enabled(ok, egui::Button::new(tr("⟷ Auto horizon"))).on_hover_text(tr("Find the horizon in the preview, smooth it with a curve of the 4th order (trees and hills count less) and set pitch and roll so that it is straight; yaw stays. A line shows the horizon found.")).on_disabled_hover_text(off).clicked() {
                redo |= self.auto_horizon();
            }
            if ui.add_enabled(ok, egui::Button::selectable(self.horizon_edit.is_some(), tr("✎ Horizon by hand"))).on_hover_text(tr("Click points along the horizon on the panorama: 2 make a straight line (they set the roll), 4 or more a curve for a horizon that bends. Then ✔ Level horizon sets pitch and roll so that it is straight.")).on_disabled_hover_text(off).clicked() {
                self.toggle_horizon_edit();
            }
            if ui.add(egui::Button::selectable(self.centre_pick, tr("⊙ Centre a point"))).on_hover_text(tr("Click a point of the panorama (e.g. on the horizon): yaw and pitch turn the view so that it comes to the centre; roll stays")).clicked() {
                self.toggle_centre_pick();
            }
        });
        if ui.button(tr("Reset focal / yaw / pitch / roll")).clicked() {
            (self.p.focal, self.p.yaw, self.p.pitch, self.p.roll) = (1.0, 0.0, 0.0, 0.0);
            self.auto_yaw = 0.0;
            self.uncut_view();
            redo = true;
        }
        if redo {
            self.crop = None;
        }
        ui.separator();
        ui.heading(tr("4 · Compose"));
        let simple = self.show.simple;
        egui::Grid::new("comp").num_columns(2).show(ui, |ui| {
            redo |= slider(ui, tr("Exposure (EV)"), &mut self.p.ev, -3.0..=8.0, 0.05, Params::default().ev);
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Auto exposure")).on_hover_text(tr("Sets Exposure so that the panorama as a whole is neither too dark nor too bright (middle grey, without burning out the brightest spots). It changes all photos alike; differences between the photos stay.")).clicked() {
                match (&self.pano, self.auto_exposure_step()) {
                    (Some(_), Some(d)) => {
                        self.p.ev = (self.p.ev + d).clamp(-3.0, 8.0);
                        self.status = crate::trf!("Exposure set to {} EV.", format!("{:.1}", self.p.ev));
                        redo = true;
                    }
                    (Some(_), None) => {}
                    (None, _) => self.status = tr("Preview the panorama first.").into(),
                }
            }
            if !self.show.night {
                ui.checkbox(&mut self.auto_ev, tr("on the first preview")).on_hover_text(tr("Auto exposure by itself on the first preview of JPEG and phone photos (not RAW: their exposure is usually right). Untick to keep the photos as shot."));
            }
            if ui.button(tr("Even out")).on_hover_text(tr("Makes the photos equally bright and of the same colour where they overlap: brightness and colour factors per photo, for photos shot at different exposures or white balance (phones change both from shot to shot) or in a changing light. Darker corners within a photo are what ◌ Vignetting takes out.")).clicked() {
                match self.even_out_now() {
                    Some(t) => {
                        self.status = t;
                        self.even_auto = true;
                        redo = true;
                    }
                    None => self.status = tr("Match the images first.").into(),
                }
            }
            ui.checkbox(&mut self.auto_even, tr("after matching")).on_hover_text(tr("Even out by itself after matching (not for night-sky photos: there ◌ Vignetting does it better). Untick to keep the photos as shot."));
            if self.items.iter().any(|it| it.gain != 1.0 || it.colour != [1.0; 3]) && ui.small_button(tr("↺ As shot")).on_hover_text(tr("Every photo as shot: no brightness or colour factors")).clicked() {
                for it in self.items.iter_mut() {
                    (it.gain, it.colour) = (1.0, [1.0; 3]);
                }
                self.even_auto = false;
                redo = true;
            }
            let on = self.p.vignette != [0.0; 3] || self.items.iter().any(|it| it.tilt != [0.0; 2]);
            if ui
                .selectable_label(on, tr("◌ Vignetting"))
                .on_hover_text(tr("Takes out the darker corners within each photo (vignetting), measured where the photos overlap, and evens out their brightness too: no bands in a clear sky where the photos meet. The best of the three for a night sky. Click again to switch it off."))
                .clicked()
            {
                if on {
                    self.p.vignette = [0.0; 3];
                    self.items.iter_mut().for_each(|it| it.tilt = [0.0; 2]);
                    self.status = tr("Vignetting correction off.").into();
                    redo = true;
                } else {
                    self.auto_vignetting();
                }
            }
            // Moving photos by hand is not for Simple (the button stays while some are moved).
            let moved = self.items.iter().any(|it| it.offset != [0.0; 2]);
            if (!simple || moved) && ui.button(tr("Reset moves")).clicked() {
                self.items.iter_mut().for_each(|it| it.offset = [0.0; 2]);
                redo = true;
            }
        });
        // The vignetting by hand (issue #3): how much darker the corners are; the
        // measured fall-off keeps its shape, without one it is a plain r² curve.
        {
            let mut ev = crate::stitcher::vignette::corner_ev(&self.p.vignette);
            let before = ev;
            let vig = &mut self.p.vignette;
            super::advanced(ui, self.show, "vig_adv", |ui| {
                egui::Grid::new("vig_grid").num_columns(2).show(ui, |ui| {
                    // Continuous (no step): showing a measured 0.01 EV must not round it away.
                    if slider(ui, tr("Vignetting: corners darker (EV)"), &mut ev, 0.0..=3.0, 0.0, 0.0) && (ev - before).abs() > 1e-9 {
                        *vig = crate::stitcher::vignette::with_corner_ev(vig, ev);
                    }
                });
            });
            if (ev - before).abs() > 1e-9 {
                redo = true;
            }
            // Each photo's own gradient (measured with the vignetting): seams where
            // the sky brightened towards a town or the dawn while the photos were taken.
            // On by default and a fix for the night sky: shown in Night mode and not
            // in Simple, or wherever it was switched off (to switch it on again).
            if ((self.show.night && !simple) || !self.p.tilts) && ui
                .checkbox(&mut self.p.tilts, tr("Gradients per photo"))
                .on_hover_text(tr("Also take out a gradient of each photo's own, measured with ◌ Vignetting: for seams where the sky got brighter on one side while the panorama was shot (a town, the dawn, the moon), a flare, or a lens darker on one side. Only what makes the photos disagree is taken out; the sky's own gradient stays (Post-processing can remove it)."))
                .changed()
            {
                let measured = self.items.iter().any(|it| it.tilt != [0.0; 2]);
                if self.p.tilts && !measured && self.p.vignette != [0.0; 3] {
                    // Vignetting measured before, without the gradients: measure again with them.
                    self.auto_vignetting();
                } else {
                    redo = true;
                }
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Auto crop")).clicked() {
                self.auto_crop();
            }
            if ui.button(tr("Uncrop")).clicked() && self.crop.is_some() {
                self.crop = None;
                self.vstate.fit = true;
                redo = true;
            }
            if ui.selectable_label(self.p.autofill, tr("◧ Fill empty areas")).on_hover_text(tr("Auto-complete, as in Microsoft ICE: the parts of the frame no photo covers (the empty corners and edges, inside the crop frame if there is one) are filled with made-up sky and ground that continue what is around them, with stars and grain copied from the photos. In the preview and when saving. Made up: check it before you publish, and say so where it matters. A FITS or XISF file then gets no sky coordinates.")).clicked() {
                self.p.autofill = !self.p.autofill;
                self.status = if self.p.autofill { tr("The empty areas are filled (in the preview and when saving).") } else { tr("The empty areas are left empty.") }.into();
                self.request_preview();
            }
        });
        if !simple {
            super::advanced(ui, self.show, "comp_adv", |ui| {
                egui::Grid::new("comp_adv_grid").num_columns(2).show(ui, |ui| {
                    redo |= combo(ui, tr("Blend"), &mut self.p.blend, &Blend::ALL, |b| b.name());
                    slider(ui, tr("Preview size (px)"), &mut self.p.prev_px, 500..=4000, 100.0, Params::default().prev_px);
                });
                if ui.selectable_label(self.p.out_pct == 200.0, tr("2× output size")).on_hover_text(tr("Save at twice the photos' resolution: larger, but no more detail")).clicked() {
                    self.p.out_pct = if self.p.out_pct == 200.0 { 100.0 } else { 200.0 };
                }
                // Hand fixes of one photo: rarely needed.
                egui::CollapsingHeader::new(tr("Fix one photo")).id_salt("fix1").show(ui, |ui| {
                    if self.sel < self.items.len() {
                        egui::Grid::new("fix1_grid").num_columns(2).show(ui, |ui| {
                            // Brightness applies to all selected images.
                            let mut g = self.items[self.sel].gain;
                            if slider(ui, tr("Brightness (sel.)"), &mut g, 0.3..=3.0, 0.005, 1.0) {
                                for i in self.targets() {
                                    self.items[i].gain = g;
                                }
                                self.even_auto = false;
                                redo = true;
                            }
                        });
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tr("Nudge selected:"));
                        for (l, d) in [("←", (-1.0, 0.0)), ("↑", (0.0, -1.0)), ("↓", (0.0, 1.0)), ("→", (1.0, 0.0))] {
                            if ui.button(l).clicked() {
                                self.nudge(d.0, d.1);
                            }
                        }
                    });
                    egui::CollapsingHeader::new(tr("Correct selected image")).id_salt("corr").show(ui, |ui| redo |= self.correction_ui(ui));
                });
            });
        }
        // Stretching linear data: for the night sky (daylight photos: Auto exposure).
        if self.show.night {
        ui.separator();
        ui.heading(tr("5 · Stretch"));
        // A linear file gets no stretch: greyed out then (it would only change the screen).
        let lin_file = self.saves_linear_now();
        if lin_file {
            ui.label(egui::RichText::new(tr("The file will hold the linear data: the stretch is not in it. Choose Stretched (for viewing) above Save panorama to save it stretched.")).color(Color32::from_rgb(230, 150, 30)).size(12.0));
        }
        ui.add_enabled_ui(!lin_file, |ui| {
        // The histogram of what is shown, without copying it (the Auto stretch button copies once).
        let stretch = Some((self.p.black, self.p.mid, self.p.white));
        if self.view == ViewKind::Pano && self.pano.is_some() {
            histogram_of(ui, &self.pano.as_ref().unwrap().img, 1.0, stretch);
        } else if let Some(it) = self.items.get(self.sel) {
            histogram_of(ui, &it.disp, 2f32.powf(self.p.ev as f32), stretch);
        }
        egui::Grid::new("str").num_columns(2).show(ui, |ui| {
            slider(ui, tr("Black point"), &mut self.p.black, 0.0..=0.5, 0.0005, Params::default().black);
            slider(ui, tr("Midtones"), &mut self.p.mid, 0.0005..=0.9995, 0.0005, Params::default().mid);
            slider(ui, tr("White point"), &mut self.p.white, 0.5..=1.0, 0.0005, Params::default().white);
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("Auto stretch")).clicked() {
                if let Some(src) = self.hist_source() {
                    (self.p.black, self.p.mid, self.p.white) = auto_stretch(&src, 0.25, 2.8);
                }
            }
            if ui.button(tr("Reset stretch")).clicked() {
                (self.p.black, self.p.mid, self.p.white) = (0.0, 0.5, 1.0);
            }
        });
        });
        }
        if super::hidden_note(ui, self.show, &self.night_in_use()) {
            self.want_night = true;
        }
        ui.separator();
        ui.heading(tr("Size of the file"));
        egui::Grid::new("outsize").num_columns(2).show(ui, |ui| {
            ui.label(tr("Output size"));
            super::dflt(ui.add(egui::Slider::new(&mut self.p.out_pct, 10.0..=200.0).step_by(5.0).clamping(egui::SliderClamping::Edits).suffix(" %")), &mut self.p.out_pct, Params::default().out_pct)
                .on_hover_text(tr("Size of the saved panorama: 100 % keeps the photos' full camera resolution (RAWs loaded at half size are read again at full size when saving), 50 % halves width and height, above 100 % enlarges."));
            ui.end_row();
            ui.label("");
            match self.out_size() {
                Some((w, h)) => ui.weak(format!("→ {w} × {h} px ({:.1} MP)", (w * h) as f64 / 1e6)),
                None => ui.weak(tr("(preview to see the size in pixels)")),
            };
            ui.end_row();
        });
        if let Some((max, share)) = self.enlargement() {
            if share > 0.02 {
                let all_sky = matches!(self.p.proj, Projection::Mercator | Projection::Cylindrical | Projection::Spherical);
                let text = crate::trf!("⚠ Parts of the panorama ({}) are enlarged up to {}× over the camera's pixels: softer and noisier there, and a larger file for no more detail.", format!("{:.0} %", share * 100.0), format!("{max:.1}"));
                let hint = if all_sky { tr("A smaller output size helps; for a panorama up to the zenith, Stereographic or Fisheye enlarges the top of the sky much less than this projection.") } else { tr("A smaller output size helps.") };
                ui.add(egui::Label::new(egui::RichText::new(format!("{text} {hint}")).color(Color32::from_rgb(220, 120, 0)).size(12.5)).wrap());
            }
        }
        ui.horizontal_wrapped(|ui| {
            for (t, pct) in [("¼", 25.0), ("½", 50.0), (tr("full"), 100.0)] {
                if ui.selectable_label(self.p.out_pct == pct, t).clicked() {
                    self.p.out_pct = pct;
                }
            }
        });
        super::exif_checkbox(ui);
        redo
    }

    fn ask_open_project(&mut self) {
        if self.dialog.is_none() {
            self.dialog = Some((dialogs::pick_open(tr("Open project"), tr("PanoStitch projects"), &[PROJECT_EXT, OLD_PROJECT_EXT]), "openproj"));
        }
    }

    /// Save the project: `quick` saves straight to the open project file, if there is one.
    pub fn ask_save_project(&mut self, quick: bool) {
        if self.items.is_empty() {
            self.status = tr("Nothing to save yet.").into();
            return;
        }
        if quick {
            if let Some(p) = self.project.clone() {
                self.status = match self.save_project(&p) {
                    Ok(p) => crate::trf!("Saved project {}.", p),
                    Err(e) => crate::trf!("Error: {}", tr_msg(&e)),
                };
                return;
            }
        }
        if self.dialog.is_none() {
            let default = self.project.clone().unwrap_or_else(|| {
                std::path::Path::new(&self.items[0].path).parent().unwrap_or(std::path::Path::new(".")).join(format!("project{PROJECT_EXT}")).to_string_lossy().to_string()
            });
            self.dialog = Some((dialogs::pick_save(tr("Save project"), &default), "saveproj"));
        }
    }

    /// Whether there are images whose state is not saved in a project file.
    pub fn unsaved(&self) -> bool {
        !self.items.is_empty() && self.saved_fp != Some(self.fingerprint())
    }

    /// The file type when none is chosen: like the photos (JPEG for JPEG
    /// photos, FITS or XISF for astronomy files), otherwise 16-bit TIFF.
    fn auto_format(&self) -> &'static str {
        let all = |f: fn(&str) -> bool| !self.items.is_empty() && self.items.iter().all(|it| f(&it.path));
        if all(io::is_fits) {
            "fits"
        } else if all(io::is_astro) {
            "xisf"
        } else if all(|p| matches!(io::ext_of(p).as_str(), "jpg" | "jpeg")) {
            "jpg"
        } else {
            "tif"
        }
    }

    fn ask_save_pano(&mut self) {
        self.post_after = false;
        if self.crop_edit.is_some() {
            self.toggle_crop();
        }
        if self.layout.is_none() {
            self.status = tr("Match the images first (Run all steps).").into();
            return;
        }
        if self.dialog.is_none() {
            let auto = self.auto_format();
            let ext = self.save_format.unwrap_or(auto);
            let dir = std::path::Path::new(&self.items[0].path).parent().map(|d| d.to_path_buf()).unwrap_or_default();
            let default = super::savebox::free_name(&dir, "panorama", ext);
            self.dialog = Some((dialogs::pick_save_typed(tr("Save panorama"), &default, dialogs::output_types(ext, self.show.night)), "save"));
        }
    }

    /// Exposure change (EV) that brings the preview's typical brightness to
    /// middle grey, without clipping more than the brightest 0.5 %.
    fn auto_exposure_step(&self) -> Option<f64> {
        let p = self.pano.as_ref()?;
        let mut lum: Vec<f32> = p.img.px.iter().map(|c| luminance(*c)).filter(|l| *l > 0.0).collect();
        if lum.is_empty() {
            return None;
        }
        let q = quantiles(&mut lum, &[0.5, 0.995]);
        Some(((0.18 / q[0] as f64).log2()).min((1.0 / q[1] as f64).log2()).clamp(-6.0, 10.0))
    }

    /// The first preview of these photos, as a beginner expects it: in Night
    /// + Simple stretched (else linear night data looks black), in Day mode
    /// JPEG / phone photos at a good exposure (if chosen). Only while the
    /// setting is untouched. Returns whether the preview must be made again.
    fn first_preview_look(&mut self) -> bool {
        if self.auto_done {
            return false;
        }
        self.auto_done = true;
        let d = Params::default();
        if self.show.night && self.show.simple && (self.p.black, self.p.mid, self.p.white) == (d.black, d.mid, d.white) {
            if let Some(src) = self.hist_source() {
                (self.p.black, self.p.mid, self.p.white) = auto_stretch(&src, 0.25, 2.8);
                // After the report of the matching, not in its place.
                self.status = format!("{} {}", self.status, tr("Stretched automatically (5 · Stretch). Adjust it there or press Reset stretch.")).trim_start().to_string();
            }
            return false;
        }
        let plain = !self.items.is_empty() && self.items.iter().all(|it| !io::is_raw(&it.path) && !io::is_astro(&it.path));
        if !self.show.night && self.auto_ev && plain && self.p.ev == d.ev {
            if let Some(step) = self.auto_exposure_step().filter(|s| s.abs() >= 0.1) {
                self.p.ev = (self.p.ev + step).clamp(-3.0, 8.0);
                self.note_after = Some(crate::trf!("Exposure set to {} EV automatically (untick “on the first preview” to keep it as shot).", format!("{:.1}", self.p.ev)));
                return true;
            }
        }
        false
    }

    fn hist_source(&self) -> Option<Img> {
        if self.view == ViewKind::Pano {
            if let Some(p) = &self.pano {
                return Some(p.img.clone());
            }
        }
        let it = self.items.get(self.sel)?;
        let g = 2f32.powf(self.p.ev as f32);
        Some(it.disp.map(move |c| [c[0] * g, c[1] * g, c[2] * g]))
    }

    fn auto_crop(&mut self) {
        let Some(p) = &self.pano else {
            self.status = tr("Preview the panorama first.").into();
            return;
        };
        let Some(cov) = &p.covered else {
            self.status = tr("Uncrop and preview first.").into();
            return;
        };
        let Some(((r0, r1), (c0, c1))) = largest_rectangle(cov) else {
            self.status = tr("Nothing to crop.").into();
            return;
        };
        // Output coordinates, one preview pixel inside on every side.
        let pu = |c: f64| (c - 0.5) / p.scale + p.box_.0 - 0.5;
        let pv = |r: f64| (r - 0.5) / p.scale + p.box_.2 - 0.5;
        let b = (pu(c0 as f64 + 2.0).ceil(), pu(c1 as f64).floor(), pv(r0 as f64 + 2.0).ceil(), pv(r1 as f64).floor());
        if b.1 <= b.0 || b.3 <= b.2 {
            self.status = tr("The covered area is too small to crop.").into();
            return;
        }
        let full = (p.box_.1 - p.box_.0 + 1.0) * (p.box_.3 - p.box_.2 + 1.0);
        let area = (b.1 - b.0 + 1.0) * (b.3 - b.2 + 1.0);
        self.crop = Some(b);
        self.vstate.fit = true;
        self.note_after = Some(crate::trf!("Cropped to {}×{} px ({} % of the panorama). The crop is used when saving; it is removed when you change the geometry.", b.1 - b.0 + 1.0, b.3 - b.2 + 1.0, (100.0 * area / full).round()));
        self.request_preview();
    }

    /// Images not linked to the reference image.
    fn unlinked(&self) -> Vec<usize> {
        self.layout.as_ref().map(|l| (0..self.items.len()).filter(|&i| l.comp[i] != l.comp[l.ref_]).collect()).unwrap_or_default()
    }

    /// Above the picture while some photos are not linked: which ones, and the
    /// tick that shows them (issue #9: it was in a closed section, and not there
    /// at all in Simple).
    fn unlinked_notice(&mut self, ui: &mut egui::Ui) {
        let unl = self.unlinked();
        if unl.is_empty() {
            return;
        }
        let text = if self.p.unlinked {
            crate::trf!("⚠ Not linked: images {}. They are in a row below the panorama: move them into place with Ctrl+drag.", ranges(&unl))
        } else {
            crate::trf!("⚠ Not linked, left out of the panorama: images {}.", ranges(&unl))
        };
        let (mut changed, mut points) = (false, false);
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(text).color(Color32::from_rgb(220, 120, 0)).size(12.5));
            changed = ui.checkbox(&mut self.p.unlinked, tr("show unlinked images")).on_hover_text(tr("Shows the photos that could not be linked to the others in a row below the panorama, to place them by hand. While shown, they are in the saved file too.")).changed();
            points = !self.show.simple && ui.button(tr("✚ Control points…")).on_hover_text(tr("Link such a photo by hand: click the same points in it and in a photo it overlaps. Opens with the selected photo, if it is one of these.")).clicked();
        });
        if changed {
            self.crop = None;
            self.request_preview();
        }
        if points {
            let j = if unl.contains(&self.sel) { self.sel } else { unl[0] };
            // Beside the linked photo taken just before or after it.
            if let Some(i) = (0..self.items.len()).filter(|i| !unl.contains(i)).min_by_key(|&i| i.abs_diff(j)) {
                self.cp_open(i, j);
            }
        }
    }

    /// Open the control-point editor on the chosen pair (or the selected image and the next one).
    fn open_cp(&mut self) {
        let n = self.items.len();
        if n < 2 {
            self.status = tr("Add at least two images first.").into();
            return;
        }
        let (i, j) = self.pairs.get(self.pairsel).map(|q| (q.i, q.j)).unwrap_or((self.sel.min(n - 2), self.sel.min(n - 2) + 1));
        self.cp_open(i, j);
    }

    /// Show the control-point editor on images `i` (left) and `j` (right).
    fn cp_open(&mut self, i: usize, j: usize) {
        self.view = ViewKind::Pair;
        if self.cp.as_ref().is_some_and(|c| (c.i, c.j) == (i, j) || (c.i, c.j) == (j, i)) {
            return; // On these two already.
        }
        let snap = self.cp.as_ref().is_none_or(|c| c.snap);
        if let Some(cp) = self.cp.take() {
            self.cp_keep(cp);
        }
        let next = self.cp_take_kept(i, j).unwrap_or_else(|| self.cp_for(i, j, snap));
        self.cp = Some(CpEdit { snap, ..next });
    }

    /// Put points that are not in use yet aside when the editor leaves their
    /// images, and say so (issue #11: they were dropped without a word).
    fn cp_keep(&mut self, cp: CpEdit) {
        let (Some(a), Some(b)) = (self.items.get(cp.i), self.items.get(cp.j)) else { return };
        let files = (a.path.clone(), b.path.clone());
        let n = cp.pts.len() + cp.waiting.len();
        if n == 0 || (cp.waiting.is_empty() && cp.pts == self.cp_for(cp.i, cp.j, false).pts) {
            return; // None, or all in use already.
        }
        self.status = crate::trf!("{} control point(s) on images {} and {} are kept, but not used yet: open these two images here again and press ✔ Use the points.", n, cp.i + 1, cp.j + 1);
        self.cp_kept.push(CpKept { files, pts: cp.pts, waiting: cp.waiting, waiting_right: cp.waiting_right, stars: cp.stars });
    }

    /// The points put aside for images `i` (left) and `j` (right), if any.
    fn cp_take_kept(&mut self, i: usize, j: usize) -> Option<CpEdit> {
        let (a, b) = (&self.items[i].path, &self.items[j].path);
        let k = self.cp_kept.iter().position(|k| (&k.files.0, &k.files.1) == (a, b) || (&k.files.0, &k.files.1) == (b, a))?;
        let swap = &self.cp_kept[k].files.0 != a;
        let k = self.cp_kept.remove(k);
        let pts = if swap { k.pts.iter().map(|p| (p.1, p.0)).collect() } else { k.pts };
        Some(CpEdit { i, j, pts, waiting: k.waiting, waiting_right: k.waiting_right != swap, stars: k.stars, snap: true, va: View::default(), vb: View::default() })
    }

    /// The pairs the editor goes through with ◀ Pair ▶: those matched and
    /// listed, and each image with the next one.
    fn cp_walk(&self) -> Vec<(usize, usize)> {
        let mut v: Vec<(usize, usize)> = self.pairs.iter().filter(|q| q.listed).map(|q| (q.i, q.j)).chain((1..self.items.len()).map(|j| (j - 1, j))).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// The editor on images `i` (left) and `j` (right), with the points placed by hand on them before.
    fn cp_for(&self, i: usize, j: usize, snap: bool) -> CpEdit {
        let q = self.pairs.iter().find(|q| q.manual && ((q.i, q.j) == (i, j) || (q.i, q.j) == (j, i)));
        let pts = q.map(|q| q.p1.iter().zip(q.p2.iter()).map(|(a, b)| if q.i == i { (*a, *b) } else { (*b, *a) }).collect()).unwrap_or_default();
        let stars = self.pairs.iter().find(|q| (q.i, q.j) == (i.min(j), i.max(j))).is_some_and(|q| q.stars);
        CpEdit { i, j, pts, waiting: vec![], waiting_right: false, stars, snap, va: View::default(), vb: View::default() }
    }

    /// Focal length (px) of image `i`: from the placement, else from the pairs, else a guess.
    fn focal_guess(&self, i: usize) -> f64 {
        let shots: Vec<ShotInfo> = self.items.iter().map(|it| it.shot_info()).collect();
        let (grp, rho) = zoom(&shots);
        if let Some(l) = &self.layout {
            return l.f * rho[i] / rho[l.ref_];
        }
        let sizes: Vec<(usize, usize)> = self.items.iter().map(|it| (it.img.h, it.img.w)).collect();
        group_focal(&self.pairs, &sizes, &grp, &rho).map(|f| f * rho[i]).unwrap_or(sizes[i].0.max(sizes[i].1) as f64)
    }

    /// Fewest control points the matching model needs.
    fn cp_needed(&self) -> usize {
        match self.p.model {
            Model::Translation => 1,
            Model::Homography | Model::Similarity => 2,
            Model::Affine => 3,
        }
    }

    /// The pair's transform from the control points (pixels of the right image
    /// into the left one) and the mean error (px).
    fn cp_fit(&self, cp: &CpEdit) -> Option<(M3, f64)> {
        if cp.pts.len() < self.cp_needed() {
            return None;
        }
        let p1: Vec<Pt> = cp.pts.iter().map(|p| p.0).collect();
        let p2: Vec<Pt> = cp.pts.iter().map(|p| p.1).collect();
        let (a, b) = (&self.items[cp.i].img, &self.items[cp.j].img);
        let h = if self.p.model == Model::Homography {
            stars::rotation_from_points(&p1, &p2, (a.h, a.w), (b.h, b.w), self.focal_guess(cp.i), self.focal_guess(cp.j))?
        } else {
            fit_model(self.p.model, &p2, &p1).ok()?
        };
        let err = p1.iter().zip(&p2).map(|(x, y)| reproj_err(&h, *y, *x)).sum::<f64>() / p1.len() as f64;
        err.is_finite().then_some((h, err))
    }

    /// Use the control points: the pair placed by hand replaces any other result for these two images.
    fn cp_apply(&mut self) {
        if self.busy {
            // A matching run under way would replace the pair when it ends.
            self.status = tr("Busy – wait for the current step to finish.").into();
            return;
        }
        let Some(cp) = &self.cp else { return };
        let Some((h, err)) = self.cp_fit(cp) else {
            self.status = crate::trf!("Place at least {} points in both images.", self.cp_needed());
            return;
        };
        let (i, j, pts, h) = if cp.i < cp.j { (cp.i, cp.j, cp.pts.clone(), h) } else { (cp.j, cp.i, cp.pts.iter().map(|p| (p.1, p.0)).collect(), inv(&h)) };
        let n = pts.len();
        let msg = crate::trf!("Pair {}–{} (control points): {} points placed by hand, mean error {} px", i + 1, j + 1, n, format!("{err:.2}"));
        let pr = PairRes { i, j, p1: Arc::new(pts.iter().map(|p| p.0).collect()), p2: Arc::new(pts.iter().map(|p| p.1).collect()), h, inl: Arc::new((0..n).collect()), ok: true, listed: true, msg, stars: cp.stars, manual: true };
        match self.pairs.iter().position(|q| (q.i, q.j) == (i, j)) {
            Some(k) => self.pairs[k] = pr,
            None => {
                self.pairs.push(pr);
                self.pairs.sort_by_key(|q| (q.i, q.j));
            }
        }
        self.pairsel = self.pairs.iter().position(|q| (q.i, q.j) == (i, j)).unwrap_or(0);
        let note = self.relayout_now() + &self.uncut_view();
        self.crop = None;
        self.status = crate::trf!("Control points used for pair {}–{}; placement updated.{}", i + 1, j + 1, note);
        self.status += tr(" They stay with the pair: ✚ Control points… shows them again.");
        if self.layout.is_some() {
            // Shown again once the preview is ready (it reports in the status line too).
            self.note_after = Some(self.status.clone());
            self.request_preview();
        }
    }

    /// The control-point editor: the two images side by side, each with its own zoom.
    fn show_cp(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let n = self.items.len();
        let Some(mut cp) = self.cp.take() else { return };
        if cp.i >= n || cp.j >= n || n < 2 {
            return;
        }
        let mut close = false;
        let mut apply = false;
        ui.horizontal_wrapped(|ui| {
            let (mut i, mut j) = (cp.i, cp.j);
            let (walk, now) = (self.cp_walk(), (i.min(j), i.max(j)));
            let (back, on) = (walk.iter().rev().find(|p| **p < now).copied(), walk.iter().find(|p| **p > now).copied());
            for (to, text, tip) in [(back, tr("◀ Pair"), tr("The pair before: go through the pairs one by one. Points not used yet are kept.")), (on, tr("Pair ▶"), tr("The next pair: go through the pairs one by one. Points not used yet are kept."))] {
                if ui.add_enabled(to.is_some(), egui::Button::new(text)).on_hover_text(tip).clicked() {
                    (i, j) = to.unwrap_or((i, j));
                }
            }
            let num = |v: f64, _: std::ops::RangeInclusive<usize>| format!("{}", v as usize + 1);
            let parse = |s: &str| s.trim().parse::<f64>().ok().map(|v| v - 1.0);
            ui.label(tr("Left"));
            ui.add(egui::DragValue::new(&mut i).range(0..=n - 1).custom_formatter(num).custom_parser(parse));
            ui.label(tr("Right"));
            ui.add(egui::DragValue::new(&mut j).range(0..=n - 1).custom_formatter(num).custom_parser(parse));
            if (i, j) != (cp.i, cp.j) && i != j {
                let snap = cp.snap;
                let next = self.cp_take_kept(i, j).unwrap_or_else(|| self.cp_for(i, j, snap));
                self.cp_keep(std::mem::replace(&mut cp, CpEdit { snap, ..next }));
            }
            ui.checkbox(&mut cp.snap, tr("snap to stars")).on_hover_text(tr("A click lands on the centre of the nearest star; elsewhere (the ground) it stays where you clicked"));
            ui.checkbox(&mut cp.stars, tr("the points are stars")).on_hover_text(tr("The sky turns between shots minutes apart: star points let the refinement measure it. Leave off for points on the ground"));
            let need = self.cp_needed();
            let why = if self.busy { tr("Busy – wait for the current step to finish.").to_string() } else { crate::trf!("Place at least {} points in both images.", need) };
            if ui.add_enabled(cp.pts.len() >= need && !self.busy, egui::Button::new(egui::RichText::new(tr("✔ Use the points")).strong())).on_disabled_hover_text(why).clicked() {
                apply = true;
            }
            if ui.add_enabled(!cp.pts.is_empty() || !cp.waiting.is_empty(), egui::Button::new(tr("Clear"))).clicked() {
                cp.pts.clear();
                cp.waiting.clear();
            }
            if ui.button(tr("Close")).clicked() {
                close = true;
            }
        });
        let fit = self.cp_fit(&cp);
        let (here, there) = if cp.waiting_right { (cp.j + 1, cp.i + 1) } else { (cp.i + 1, cp.j + 1) };
        ui.label(match &fit {
            _ if !cp.waiting.is_empty() => crate::trf!("{} point(s) in image {} wait for a partner: click point {} in image {}.", cp.waiting.len(), here, cp.pts.len() + 1, there),
            Some((_, e)) => crate::trf!("{} points · mean error {} px. Right-click a point to remove it.", cp.pts.len(), format!("{e:.2}")),
            None => crate::trf!("Click a point in one image, then the same point in the other (at least {}; spread them over the overlap). Scroll to zoom, drag to pan.", self.cp_needed()),
        });
        let (ta, tb) = (self.tex_for(ctx, cp.i), self.tex_for(ctx, cp.j));
        let sizes = [(self.items[cp.i].img.w as f64, self.items[cp.i].img.h as f64), (self.items[cp.j].img.w as f64, self.items[cp.j].img.h as f64)];
        let palette = [Color32::from_rgb(255, 80, 80), Color32::from_rgb(80, 220, 80), Color32::from_rgb(90, 160, 255), Color32::from_rgb(255, 200, 40), Color32::from_rgb(230, 90, 230), Color32::from_rgb(60, 220, 220)];
        let mut clicked: Option<(bool, Pt, f32)> = None;
        // A point to take out, counted through the pairs and then those waiting.
        let mut removed: Option<usize> = None;
        let avail = ui.available_size();
        let (pts, waiting, waiting_right) = (cp.pts.clone(), cp.waiting.clone(), cp.waiting_right);
        ui.horizontal(|ui| {
            for right in [false, true] {
                let (w, h) = sizes[right as usize];
                let tex = if right { &tb } else { &ta };
                let view = if right { &mut cp.vb } else { &mut cp.va };
                let label = if right { cp.j + 1 } else { cp.i + 1 };
                ui.allocate_ui(egui::vec2((avail.x - 8.0) / 2.0, avail.y), |ui| {
                    let s = image_view(ui, view, (w, h), &[(tex, [0.5, w + 0.5, 0.5, h + 0.5])], true);
                    let p = ui.painter().with_clip_rect(s.rect);
                    p.text(s.rect.left_top() + egui::vec2(6.0, 4.0), egui::Align2::LEFT_TOP, label.to_string(), egui::FontId::proportional(20.0), Color32::WHITE);
                    for (k, pt) in pts.iter().enumerate() {
                        let q = if right { pt.1 } else { pt.0 };
                        let c = palette[k % palette.len()];
                        let at = s.to_screen(q[0], q[1]);
                        p.circle_stroke(at, 7.0, Stroke::new(2.0, c));
                        p.text(at + egui::vec2(9.0, -9.0), egui::Align2::LEFT_BOTTOM, (k + 1).to_string(), egui::FontId::proportional(15.0), c);
                        // Where the fit puts this point: a long line means a wrong point.
                        if let Some((hh, _)) = &fit {
                            let (x, y) = if right { apply_h(&inv(hh), pt.0[0], pt.0[1]) } else { apply_h(hh, pt.1[0], pt.1[1]) };
                            p.line_segment([at, s.to_screen(x, y)], Stroke::new(1.0, c));
                        }
                    }
                    if waiting_right == right {
                        for (k, q) in waiting.iter().enumerate() {
                            let at = s.to_screen(q[0], q[1]);
                            p.circle_stroke(at, 9.0, Stroke::new(2.5, Color32::YELLOW));
                            p.text(at + egui::vec2(11.0, -9.0), egui::Align2::LEFT_BOTTOM, (pts.len() + k + 1).to_string(), egui::FontId::proportional(15.0), Color32::YELLOW);
                        }
                    } else if let Some(q) = waiting.first() {
                        if let Some((hh, _)) = &fit {
                            // The partner's likely place in this image.
                            let (x, y) = if right { apply_h(&inv(hh), q[0], q[1]) } else { apply_h(hh, q[0], q[1]) };
                            let at = s.to_screen(x, y);
                            let st = Stroke::new(1.5, Color32::YELLOW);
                            p.line_segment([at - egui::vec2(12.0, 0.0), at + egui::vec2(12.0, 0.0)], st);
                            p.line_segment([at - egui::vec2(0.0, 12.0), at + egui::vec2(0.0, 12.0)], st);
                        }
                    }
                    if let Some(pos) = s.resp.interact_pointer_pos() {
                        if s.resp.clicked() {
                            let (x, y) = s.to_image(pos);
                            if x >= 0.5 && x <= w + 0.5 && y >= 0.5 && y <= h + 0.5 {
                                clicked = Some((right, [x, y], s.zoom));
                            }
                        } else if s.resp.secondary_clicked() {
                            removed = pts
                                .iter()
                                .map(|pt| if right { pt.1 } else { pt.0 })
                                .enumerate()
                                .chain(waiting.iter().copied().enumerate().filter(|_| waiting_right == right).map(|(k, q)| (pts.len() + k, q)))
                                .map(|(k, q)| (k, s.to_screen(q[0], q[1]).distance(pos)))
                                .filter(|(_, d)| *d < 14.0)
                                .min_by(|a, b| a.1.total_cmp(&b.1))
                                .map(|(k, _)| k);
                        }
                    }
                });
            }
        });
        if let Some(k) = removed {
            if k < cp.pts.len() {
                cp.pts.remove(k);
            } else {
                cp.waiting.remove(k - cp.pts.len());
            }
        }
        if let Some((right, q, zoom)) = clicked {
            let img = &self.items[if right { cp.j } else { cp.i }].img;
            let q = if cp.snap { stars::snap_to_star(img, q[0], q[1], (8.0 / zoom as f64).clamp(3.0, 30.0)).unwrap_or(q) } else { q };
            if cp.waiting.is_empty() || cp.waiting_right == right {
                cp.waiting.push(q);
                cp.waiting_right = right;
            } else {
                let o = cp.waiting.remove(0);
                cp.pts.push(if right { (o, q) } else { (q, o) });
            }
        }
        if close {
            self.cp_keep(cp);
        } else {
            self.cp = Some(cp);
        }
        if apply {
            self.cp_apply();
        }
    }

    /// An image as the views show it: with the stretch panel, or with the
    /// display mode (measured on `reference`, the whole preview, when given).
    fn shown_img(&self, a: &Img, gain: f64, reference: Option<&Img>) -> Img {
        let lin = self.saves_linear_now();
        if self.disp_processed && !lin {
            return look(a, gain, &self.p);
        }
        let g = gain as f32;
        let b = if g == 1.0 { a.clone() } else { a.map(move |c| [c[0] * g, c[1] * g, c[2] * g]) };
        view_of(&b, &self.p, self.disp_processed, self.disp_view, lin, reference.unwrap_or(&b))
    }

    fn disp_key(&self) -> u64 {
        if self.disp_processed { self.saves_linear_now() as u64 * 4 } else { self.disp_view.key().rotate_left(5) | 2 }
    }

    /// Whether the panorama will be saved as linear data (else stretched), for
    /// the chosen file type: what "As saved" shows.
    fn saves_linear_now(&self) -> bool {
        let ext = self.save_format.unwrap_or_else(|| self.auto_format());
        io::holds_linear(ext) && self.save_linear.unwrap_or_else(|| matches!(ext, "fits" | "fit" | "xisf"))
    }

    /// The source masks of the images `vis` as soft rasters for rendering (None when there are none).
    /// Where each of `vis` gives way to the others: its removed trails.
    fn avoid_job(&self, vis: &[usize]) -> Vec<Option<Arc<crate::image::Gray>>> {
        let v: Vec<Option<Arc<crate::image::Gray>>> = vis.iter().map(|&i| trails::avoid_raster(&self.items[i].trails, self.items[i].img.h, self.items[i].img.w).map(Arc::new)).collect();
        if v.iter().any(|a| a.is_some()) { v } else { Vec::new() }
    }

    fn force_job(&self, vis: &[usize]) -> Option<Arc<Vec<Option<Arc<crate::image::Gray>>>>> {
        let v: Vec<Option<Arc<crate::image::Gray>>> = vis.iter().map(|&i| mask_raster(&self.items[i].mask, self.items[i].img.h, self.items[i].img.w).map(Arc::new)).collect();
        v.iter().any(|m| m.is_some()).then(|| Arc::new(v))
    }

    /// Start or stop painting source masks on the panorama.
    /// Why the horizon cannot be levelled now, if it cannot.
    fn horizon_blocked(&self) -> Option<&'static str> {
        if !horizon::supported(self.p.proj) {
            Some(tr("Not for this projection: it bends every level line. For rectilinear, cylindrical, spherical, Mercator, Hammer and Mollweide."))
        } else if self.pano.is_none() || self.layout.is_none() {
            Some(tr("Preview the panorama first."))
        } else {
            None
        }
    }

    /// Find the horizon in the preview and level it. True when pitch / roll changed.
    fn auto_horizon(&mut self) -> bool {
        if let Some(why) = self.horizon_blocked() {
            self.status = why.into();
            return false;
        }
        let pv = self.pano.as_ref().unwrap();
        let to_uv = |q: Pt| [(q[0] + 0.5) / pv.scale + pv.box_.0 - 0.5, (q[1] + 0.5) / pv.scale + pv.box_.2 - 0.5];
        let (proj, f, [y, pi, ro]) = pv.view;
        let dir = |q: Pt| horizon::directions(&[to_uv(q)], proj, f, y, pi, ro).into_iter().next();
        // Most of the way around: the horizon is a circle on the sphere.
        let (w, mid) = (pv.img.w, pv.img.h as f64 / 2.0);
        let across: Vec<_> = (0..w).step_by((w / 100).max(1)).filter_map(|x| dir([x as f64, mid])).collect();
        if horizon::azimuth_span(&across, y, pi, ro) >= AUTO_HORIZON_WIDE {
            if let Some(a) = horizon::find_around(&pv.img, pv.covered.as_ref(), dir).filter(|a| a.share >= 0.5) {
                let uv: Vec<Pt> = a.pts.iter().map(|&q| to_uv(q)).collect();
                let mut line: Vec<Pt> = a.circle(360).iter().filter_map(|d| horizon::to_output(d, proj, f, y, pi, ro)).collect();
                line.sort_by(|p, q| p[0].total_cmp(&q[0]));
                return self.level_horizon(&line, &line, &uv, crate::trf!(" Found across {} % of the width.", format!("{:.0}", a.share * 100.0)), Some(AUTO_HORIZON_MAX));
            }
        }
        let pts = horizon::find_horizon(&pv.img, pv.covered.as_ref());
        let fitted = horizon::fit_curve(&pts, 4);
        let kept: Vec<Pt> = match &fitted {
            Some((_, _, w)) => pts.iter().zip(w).filter(|(_, &w)| w > 0.5).map(|(p, _)| *p).collect(),
            None => vec![],
        };
        let span = kept.iter().map(|p| p[0]).fold(f64::MIN, f64::max) - kept.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
        if kept.len() < 8 || span < 0.15 * pv.img.w as f64 {
            self.status = tr("No horizon found in the preview (it needs sky above ground across a good part of the width). Mark it yourself: ✎ Horizon by hand.").into();
            return false;
        }
        let (curve, _, _) = fitted.unwrap();
        let (x0, x1) = (kept.iter().map(|p| p[0]).fold(f64::MAX, f64::min), kept.iter().map(|p| p[0]).fold(f64::MIN, f64::max));
        let line: Vec<Pt> = (0..=160).map(|k| x0 + (x1 - x0) * k as f64 / 160.0).map(|x| to_uv([x, curve.at(x)])).collect();
        let uv: Vec<Pt> = kept.iter().map(|&q| to_uv(q)).collect();
        let share = span / pv.img.w as f64 * 100.0;
        self.level_horizon(&uv, &line, &uv, crate::trf!(" Found across {} % of the width.", format!("{share:.0}")), Some(AUTO_HORIZON_MAX))
    }

    /// Set pitch and roll so that the horizon through `level_pts` (output
    /// coordinates of the preview) is straight; `line` and `marks` are shown.
    /// `limit`: largest change of pitch or roll accepted (°), None for any.
    fn level_horizon(&mut self, level_pts: &[Pt], line: &[Pt], marks: &[Pt], note: String, limit: Option<f64>) -> bool {
        let Some(pv) = &self.pano else { return false };
        let (proj, f, [y, p, r]) = pv.view;
        let dirs = horizon::directions(level_pts, proj, f, y, p, r);
        let Some((np, nr, before, after)) = horizon::level(&dirs, self.p.proj, self.p.yaw, self.p.pitch, self.p.roll) else {
            self.status = tr("Too few points on the horizon to level it.").into();
            return false;
        };
        let span = horizon::azimuth_span(&dirs, self.p.yaw, np, nr);
        if limit.is_some_and(|lim| span < AUTO_HORIZON_NARROW && (nr - self.p.roll).abs() > lim) {
            // The edge of the sky is the skyline, not the horizon: in a narrow
            // panorama a hillside would be "levelled" into a tilted picture.
            self.status = crate::trf!("The edge of the sky found would need roll {}° in a panorama only {}° wide: it is probably a slope of the landscape, not a tilt, so nothing was changed. Mark the true horizon yourself: ✎ Horizon by hand.", format!("{nr:.1}"), format!("{span:.0}"));
            return false;
        }
        // Not straighter after all (pitch and roll can be large: a reference photo
        // pointing near the zenith needs a pitch of 60–80°).
        if !(after < 0.7 * before || after < 0.5) || np.abs() > 89.5 {
            self.status = crate::trf!("The horizon found would need pitch {}° and roll {}°: that does not look right, so nothing was changed. Mark it yourself: ✎ Horizon by hand.", format!("{np:.1}"), format!("{nr:.1}"));
            return false;
        }
        self.horizon = Some(HorizonLine { curve: horizon::directions(line, proj, f, y, p, r), points: horizon::directions(marks, proj, f, y, p, r), ref_: self.layout.as_ref().map(|l| l.ref_).unwrap_or(0) });
        // (told for the points found, which a wide panorama's circle only follows)
        let seen = horizon::directions(marks, proj, f, y, p, r);
        let [before, after] = [(self.p.pitch, self.p.roll), (np, nr)].map(|(p, r)| horizon::height_spread(&seen, self.p.proj, self.p.yaw, p, r));
        let (p0, r0) = (self.p.pitch, self.p.roll);
        (self.p.pitch, self.p.roll) = ((np * 100.0).round() / 100.0, (nr * 100.0).round() / 100.0);
        self.crop = None;
        self.status = crate::trf!("Horizon levelled: pitch {}° → {}°, roll {}° → {}°; its height varies {}° → {}°.{}", format!("{p0:.2}"), format!("{:.2}", self.p.pitch), format!("{r0:.2}"), format!("{:.2}", self.p.roll), format!("{before:.2}"), format!("{after:.2}"), note);
        // Kept when the new preview arrives.
        self.note_after = Some(self.status.clone());
        true
    }

    fn toggle_centre_pick(&mut self) {
        if self.centre_pick {
            self.centre_pick = false;
            return;
        }
        if self.pano.is_none() || self.layout.is_none() {
            self.status = tr("Preview the panorama first.").into();
            return;
        }
        if self.crop_edit.is_some() {
            self.toggle_crop();
        }
        self.mask_edit = None;
        self.horizon_edit = None;
        self.centre_pick = true;
        self.view = ViewKind::Pano;
        self.status = tr("Click the point that should come to the centre of the view (Esc cancels).").into();
    }

    /// A click on the panorama while "Centre a point" is on.
    fn centre_input(&mut self, ui: &egui::Ui, s: &super::Shown) {
        if !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.centre_pick = false;
            self.status = tr("Centre a point cancelled.").into();
            return;
        }
        if s.resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if !s.resp.clicked() {
            return;
        }
        let Some(pos) = s.resp.interact_pointer_pos() else { return };
        let (u, v) = s.to_image(pos);
        self.centre_at(u, v);
    }

    /// Turn the view (yaw, pitch) so that panorama point (u, v) comes to the centre.
    fn centre_at(&mut self, u: f64, v: f64) -> bool {
        let Some(pv) = &self.pano else { return false };
        let (proj, f, [y, p, r]) = pv.view;
        let Some(d) = horizon::directions(&[[u, v]], proj, f, y, p, r).into_iter().next() else {
            self.status = tr("That point is outside the panorama's projection.").into();
            return false;
        };
        let (ny, np) = horizon::centre_on(&d);
        let (y0, p0) = (self.p.yaw, self.p.pitch);
        (self.p.yaw, self.p.pitch) = ((ny * 100.0).round() / 100.0, (np * 100.0).round() / 100.0);
        self.centre_pick = false;
        self.crop = None;
        self.status = crate::trf!("Centred: yaw {}° → {}°, pitch {}° → {}°.", format!("{y0:.2}"), format!("{:.2}", self.p.yaw), format!("{p0:.2}"), format!("{:.2}", self.p.pitch));
        self.note_after = Some(self.status.clone());
        self.request_preview();
        true
    }

    fn toggle_horizon_edit(&mut self) {
        if self.horizon_edit.take().is_some() {
            return;
        }
        if let Some(why) = self.horizon_blocked() {
            self.status = why.into();
            return;
        }
        if self.crop_edit.is_some() {
            self.toggle_crop();
        }
        self.mask_edit = None;
        self.horizon_edit = Some(vec![]);
        self.view = ViewKind::Pano;
        self.centre_pick = false;
        self.status = tr("Click points along the horizon, spread over its length: 2 for a straight line, 4 or more where it bends (right click removes the nearest). Then ✔ Level horizon (Enter); Esc cancels.").into();
    }

    /// The row under the view's buttons while the horizon is marked by hand.
    fn horizon_tools(&mut self, ui: &mut egui::Ui) {
        let n = self.horizon_edit.as_ref().map(|v| v.len()).unwrap_or(0);
        let mut go = false;
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(Color32::from_rgb(120, 230, 120), crate::trf!("Horizon by hand: {} point(s)", n));
            go = ui.add_enabled(n >= 2, egui::Button::new(tr("✔ Level horizon"))).on_hover_text(tr("Enter")).on_disabled_hover_text(tr("Click at least 2 points (2: a straight line; 4 or more for a curve)")).clicked();
            if ui.add_enabled(n > 0, egui::Button::new(tr("Clear points"))).clicked() {
                self.horizon_edit = Some(vec![]);
            }
            if ui.button(tr("Cancel")).on_hover_text(tr("Esc")).clicked() {
                self.horizon_edit = None;
            }
        });
        if !ui.ctx().egui_wants_keyboard_input() && n >= 2 && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            go = true;
        }
        if go {
            self.level_by_hand();
        }
    }

    /// Level the horizon through the points marked by hand.
    fn level_by_hand(&mut self) {
        let Some(mut pts) = self.horizon_edit.clone() else { return };
        if pts.len() < 2 {
            return;
        }
        pts.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let Some(curve) = horizon::curve_through(&pts, 4) else { return };
        let (u0, u1) = (pts[0][0], pts[pts.len() - 1][0]);
        let line: Vec<Pt> = (0..=160).map(|k| u0 + (u1 - u0) * k as f64 / 160.0).map(|u| [u, curve.at(u)]).collect();
        let n = pts.len();
        if self.level_horizon(&line, &line, &pts, crate::trf!(" Through {} point(s) marked by hand.", n), None) {
            self.horizon_edit = None;
            self.request_preview();
        }
    }

    /// Clicks on the panorama while the horizon is marked by hand.
    fn horizon_input(&mut self, ui: &egui::Ui, s: &super::Shown) {
        if !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.horizon_edit = None;
            self.status = tr("Horizon by hand cancelled.").into();
            return;
        }
        if let Some(pos) = s.resp.hover_pos() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
            let _ = pos;
        }
        let Some(pts) = self.horizon_edit.as_mut() else { return };
        if s.resp.clicked() {
            if let Some(pos) = s.resp.interact_pointer_pos() {
                let (u, v) = s.to_image(pos);
                pts.push([u, v]);
            }
        }
        if s.resp.secondary_clicked() {
            if let Some(pos) = s.resp.interact_pointer_pos() {
                let (u, v) = s.to_image(pos);
                if let Some(k) = (0..pts.len()).min_by(|&a, &b| (pts[a][0] - u).hypot(pts[a][1] - v).total_cmp(&(pts[b][0] - u).hypot(pts[b][1] - v))) {
                    pts.remove(k);
                }
            }
        }
    }

    /// The horizon: the curve through the points being marked, or the one found
    /// (turned with the current view, so a levelled horizon shows straight).
    fn draw_horizon(&self, p: &egui::Painter, s: &super::Shown) {
        let green = super::mark(super::Mark::Horizon);
        let poly = |pts: &[Pt], width: f32| {
            // Break the line where it jumps (across the ±180° seam): a step far
            // longer than the typical one.
            let steps: Vec<f64> = pts.windows(2).map(|w| (w[1][0] - w[0][0]).abs()).collect();
            let typical = if steps.is_empty() { 0.0 } else { crate::image::median_f64(steps.iter().copied()) };
            let mut seg: Vec<Pos2> = Vec::new();
            for w in pts.windows(2) {
                if (w[1][0] - w[0][0]).abs() > 10.0 * typical + 1.0 {
                    if seg.len() > 1 {
                        p.line(std::mem::take(&mut seg), Stroke::new(width, green));
                    }
                    seg.clear();
                    continue;
                }
                if seg.is_empty() {
                    seg.push(s.to_screen(w[0][0], w[0][1]));
                }
                seg.push(s.to_screen(w[1][0], w[1][1]));
            }
            if seg.len() > 1 {
                p.line(seg, Stroke::new(width, green));
            }
        };
        if let Some(pts) = &self.horizon_edit {
            let mut sorted = pts.clone();
            sorted.sort_by(|a, b| a[0].total_cmp(&b[0]));
            if sorted.len() >= 2 {
                if let Some(c) = horizon::curve_through(&sorted, 4) {
                    let (u0, u1) = (sorted[0][0], sorted[sorted.len() - 1][0]);
                    poly(&(0..=160).map(|k| u0 + (u1 - u0) * k as f64 / 160.0).map(|u| [u, c.at(u)]).collect::<Vec<_>>(), 2.5);
                }
            }
            for q in pts {
                p.circle_stroke(s.to_screen(q[0], q[1]), 6.0, Stroke::new(2.0, green));
            }
            return;
        }
        let (Some(h), Some(l)) = (&self.horizon, &self.layout) else { return };
        if h.ref_ != l.ref_ || !horizon::supported(self.p.proj) {
            return;
        }
        let f = l.f * self.p.focal;
        let out = |d: &nalgebra::Vector3<f64>| horizon::to_output(d, self.p.proj, f, self.p.yaw, self.p.pitch, self.p.roll);
        poly(&h.curve.iter().filter_map(out).collect::<Vec<_>>(), 2.0);
        for q in h.points.iter().filter_map(out) {
            p.circle_filled(s.to_screen(q[0], q[1]), 2.0, green);
        }
    }

    /// The sky's rotation into the shown panorama (see `sky_grid::fit`), its
    /// spread (degrees) and the number of photos it comes from.
    fn sky_mapping(&self) -> Option<(M3, f64, usize)> {
        let (f, c, g, vis, lens) = self.geometry()?;
        // Where the panorama shows each photo's stars (turned to one moment, if it does).
        let turned = self.sky_job(&vis, &g);
        let cat = solve::catalog();
        let mut pairs = Vec::new();
        let mut n = 0;
        for (k, &i) in vis.iter().enumerate() {
            let Some(sol) = self.items[i].solved.as_ref().and_then(|s| s.found()) else { continue };
            let gi = turned.as_ref().and_then(|j| j.g[k]).unwrap_or(g[i]);
            let ci = center(&self.items[i].img);
            n += 1;
            for &(idx, px) in &sol.stars {
                let (ux, uy) = undistort(px[0], px[1], ci, lens[i]);
                let q = gi * nalgebra::Vector3::new(ux, uy, 1.0);
                let d = nalgebra::Vector3::new((q[0] - c[0] * q[2]) / f, (q[1] - c[1] * q[2]) / f, q[2]);
                if let Some(sky) = cat.dir.get(idx as usize) {
                    pairs.push((*sky, d));
                }
            }
        }
        let (r, spread) = sky_grid::fit(&pairs)?;
        Some((r, spread, n))
    }

    /// The sky grid over the panorama: RA / Dec and altitude / azimuth lines
    /// with their numbers, the constellations, and the names of bright objects
    /// (see `GridOpts`). Off the foreground unless asked otherwise.
    fn draw_sky_grid(&self, p: &egui::Painter, s: &super::Shown) {
        type V = nalgebra::Vector3<f64>;
        let (Some(&(r, spread, n)), Some(l), Some(pv)) = (self.grid_fit.as_ref().and_then(|f| f.1.as_ref()), &self.layout, &self.pano) else { return };
        let o = self.grid;
        let (proj, f) = (self.p.proj, l.f * self.p.focal);
        // Only over the panorama itself.
        let b = pv.box_;
        let (u1, v1) = (pv.img.w as f64 / pv.scale + b.0 - 0.5, pv.img.h as f64 / pv.scale + b.2 - 0.5);
        let pano_rect = egui::Rect::from_min_max(s.to_screen(b.0 - 0.5, b.2 - 0.5), s.to_screen(u1, v1));
        let p = &p.with_clip_rect(s.rect.intersect(pano_rect));
        let covered = |uv: Pt| -> bool {
            let (x, y) = (((uv[0] - b.0 + 0.5) * pv.scale).floor(), ((uv[1] - b.2 + 0.5) * pv.scale).floor());
            if x < 0.0 || y < 0.0 || x >= pv.img.w as f64 || y >= pv.img.h as f64 {
                return false;
            }
            match &pv.covered {
                Some(c) if c.w == pv.img.w && c.h == pv.img.h => c.v[y as usize * c.w + x as usize],
                _ => true,
            }
        };
        // The open sky of this preview (None: not known yet, or the foreground is welcome).
        let open = if o.ground { None } else { self.grid_sky.as_ref().filter(|m| m.key == self.pano_version) };
        let in_sky = |uv: Pt| -> bool {
            let Some(m) = open else { return true };
            let (x, y) = (((uv[0] - m.box_.0 + 0.5) * m.scale).floor(), ((uv[1] - m.box_.2 + 0.5) * m.scale).floor());
            x >= 0.0 && y >= 0.0 && (x as usize) < m.mask.w && (y as usize) < m.mask.h && m.mask.v[y as usize * m.mask.w + x as usize]
        };
        // Up is the panorama's (levelled) vertical; north where the celestial pole is.
        let up = V::new(0.0, -1.0, 0.0);
        let pole = r * V::new(0.0, 0.0, 1.0);
        let north = (pole - up * pole.dot(&up)).try_normalize(1e-6);
        let alt_of = |q: &V| q.normalize().dot(&up).clamp(-1.0, 1.0).asin().to_degrees();
        // The view as a cone of directions (centre, cosine of its radius plus
        // a margin): what is outside it is not on screen and skipped.
        let (x0, x1, y0, y1) = s.visible();
        let mut seen: Vec<V> = Vec::with_capacity(17 * 17);
        for a in 0..=16 {
            for bb in 0..=16 {
                let (u, v) = (x0 + (x1 - x0) * a as f64 / 16.0, y0 + (y1 - y0) * bb as f64 / 16.0);
                if let Some((x, y, z)) = proj_inverse(proj, u / f, v / f) {
                    seen.push(V::new(x, y, z).normalize());
                }
            }
        }
        if seen.is_empty() {
            return;
        }
        let mid = seen.iter().sum::<V>().try_normalize(1e-9).unwrap_or(seen[0]);
        let radius = seen.iter().map(|d| d.dot(&mid).clamp(-1.0, 1.0).acos()).fold(0.0, f64::max) + 3f64.to_radians();
        let cone = if radius >= std::f64::consts::PI { -2.0 } else { radius.cos() };
        // Pano direction → (view position, whether it is drawn there).
        let low = if o.ground { -90.0 } else { -5.0 };
        let place = |q: &V| -> Option<(Pt, bool)> {
            if q.normalize().dot(&mid) < cone {
                return None;
            }
            let (a, bb) = proj_forward(proj, q[0], q[1], q[2]);
            if !(a.is_finite() && bb.is_finite()) {
                return None;
            }
            let uv = [a * f, bb * f];
            Some((uv, covered(uv) && alt_of(q) >= low && in_sky(uv)))
        };
        let rect = s.rect.intersect(pano_rect);
        let px_per_deg = s.zoom as f64 * f * std::f64::consts::PI / 180.0;
        let font = egui::FontId::proportional(13.0);
        let seam = 0.5 * std::f64::consts::PI * f;
        // A line through panorama directions, drawn where it may be (the edge
        // of the sky found by bisection); returns its point in view nearest
        // the left, top or bottom edge, for its number.
        #[derive(Clone, Copy, PartialEq)]
        enum Pick {
            Left,
            Top,
            Bottom,
        }
        let line = |pts: &[V], stroke: Stroke, pick: Pick| -> Option<Pos2> {
            let mut best: Option<Pos2> = None;
            let mut seg: Vec<Pos2> = Vec::new();
            let flush = |seg: &mut Vec<Pos2>| {
                if seg.len() > 1 {
                    p.line(std::mem::take(seg), stroke);
                }
                seg.clear();
            };
            let mut prev: Option<(V, Pt, bool)> = None;
            for d in pts {
                let cur = place(d).map(|(uv, ok)| (*d, uv, ok));
                if let (Some(a), Some(c)) = (prev, cur) {
                    if (a.1[0] - c.1[0]).abs() > seam || (a.1[1] - c.1[1]).abs() > seam {
                        flush(&mut seg);
                    } else if a.2 != c.2 {
                        // The edge between them: bisect along the arc.
                        let (mut lo, mut hi) = (a.0, c.0);
                        for _ in 0..8 {
                            let mid = (lo.normalize() + hi.normalize()).normalize();
                            match place(&mid) {
                                Some((_, ok)) if ok == a.2 => lo = mid,
                                _ => hi = mid,
                            }
                        }
                        if let Some((uv, _)) = place(&lo) {
                            let sp = s.to_screen(uv[0], uv[1]);
                            if a.2 {
                                seg.push(sp);
                                flush(&mut seg);
                            } else {
                                seg.push(sp);
                            }
                        }
                    }
                }
                match cur {
                    Some((_, uv, true)) => {
                        let sp = s.to_screen(uv[0], uv[1]);
                        let better = |bp: Pos2| match pick {
                            Pick::Left => sp.x < bp.x,
                            Pick::Top => sp.y < bp.y,
                            Pick::Bottom => sp.y > bp.y,
                        };
                        if rect.shrink(4.0).contains(sp) && best.is_none_or(better) {
                            best = Some(sp);
                        }
                        seg.push(sp);
                    }
                    _ => flush(&mut seg),
                }
                prev = cur;
            }
            flush(&mut seg);
            best
        };
        let sky = |d: V| r * d;
        // An arc (sky directions) worth drawing: some of it may be in view.
        let near = |a: &V, b: &V| {
            let (a, b) = (r * a, r * b);
            let half = 0.5 * a.dot(&b).clamp(-1.0, 1.0).acos();
            cone < -1.0 || (a + b).try_normalize(1e-9).is_none_or(|m| m.dot(&mid).clamp(-1.0, 1.0).acos() <= radius + half)
        };
        // Points along curves about 6 px apart (0.1° … 2°).
        let step = (6.0 / px_per_deg).clamp(0.1, 2.0);
        // The part of the sky in view: RA / Dec of the points above.
        let (mut dmin, mut dmax, mut ras) = (90.0f64, -90.0f64, Vec::new());
        for d in &seen {
            let (ra, dec) = solve::radec(&(r.transpose() * d));
            dmin = dmin.min(dec);
            dmax = dmax.max(dec);
            ras.push(ra);
        }
        let text = super::mark(super::Mark::SkyGrid);
        if o.eq {
            ras.sort_by(f64::total_cmp);
            // RA range: the circle minus its largest gap (all of it around a pole).
            let mut gap = (ras[0] + 360.0 - ras[ras.len() - 1], ras[ras.len() - 1]);
            for w in ras.windows(2) {
                if w[1] - w[0] > gap.0 {
                    gap = (w[1] - w[0], w[0]);
                }
            }
            let pole_in = dmax > 80.0 || dmin < -80.0;
            let (ra0, ra_span) = if pole_in || gap.0 < 30.0 { (0.0, 360.0) } else { (gap.1 + gap.0, 360.0 - gap.0) };
            let (dmin, dmax) = ((dmin - 1.0).max(-89.9), (dmax + 1.0).min(89.9));
            let dstep = sky_grid::grid_step(90.0 / px_per_deg);
            let rstep = sky_grid::ra_step(90.0 / px_per_deg / dmin.abs().max(dmax.abs()).to_radians().cos().max(0.1));
            let stroke = Stroke::new(1.0, super::mark_a(super::Mark::SkyGrid, 150));
            // Declination lines (with their numbers at the left) …
            let mut dec = (dmin / dstep).ceil() * dstep;
            while dec <= dmax {
                let pts: Vec<V> = (0..=240).map(|k| sky(solve::direction(ra0 + ra_span * k as f64 / 240.0, dec))).collect();
                if let Some(at) = line(&pts, stroke, Pick::Left) {
                    p.text(at + egui::vec2(3.0, -2.0), egui::Align2::LEFT_BOTTOM, sky_grid::dec_text(dec), font.clone(), text);
                }
                dec += dstep;
            }
            // … and right ascension lines (numbers at the top).
            let first = (ra0 / rstep).ceil() * rstep;
            let mut ra = first;
            while ra <= ra0 + ra_span + 1e-9 && ra < first + 360.0 - 1e-9 {
                let pts: Vec<V> = (0..=180).map(|k| sky(solve::direction(ra, dmin + (dmax - dmin) * k as f64 / 180.0))).collect();
                if let Some(at) = line(&pts, stroke, Pick::Top) {
                    p.text(at + egui::vec2(3.0, 2.0), egui::Align2::LEFT_TOP, sky_grid::ra_text(ra), font.clone(), text);
                }
                ra += rstep;
            }
        }
        // Altitude / azimuth, from 5° below the horizon up.
        if let (true, Some(north)) = (o.altaz, north) {
            let east = north.cross(&up);
            let dir = |alt: f64, az: f64| {
                let (al, a) = (alt.to_radians(), az.to_radians());
                (north * a.cos() + east * a.sin()) * al.cos() + up * al.sin()
            };
            let col = super::mark(super::Mark::AltAz);
            let thin = Stroke::new(1.0, super::mark_a(super::Mark::AltAz, 150));
            let astep = sky_grid::grid_step(90.0 / px_per_deg).max(1.0);
            let zstep = sky_grid::grid_step(90.0 / px_per_deg).max(1.0);
            let mut alt = 0.0;
            while alt < 90.0 - 1e-9 {
                let m = (360.0 / step).ceil() as usize;
                let pts: Vec<V> = (0..=m).map(|k| dir(alt, k as f64 * 360.0 / m as f64)).collect();
                let stroke = if alt == 0.0 { Stroke::new(2.0, col) } else { thin };
                if let Some(at) = line(&pts, stroke, Pick::Left) {
                    p.text(at + egui::vec2(3.0, -2.0), egui::Align2::LEFT_BOTTOM, format!("{alt:.0}°"), font.clone(), col);
                }
                alt += astep;
            }
            let mut az = 0.0;
            while az < 360.0 - 1e-9 {
                let top = 90.0 - astep;
                let m = ((top + 5.0) / step).ceil().max(2.0) as usize;
                let pts: Vec<V> = (0..=m).map(|k| dir(-5.0 + (top + 5.0) * k as f64 / m as f64, az)).collect();
                if let Some(at) = line(&pts, thin, Pick::Bottom) {
                    p.text(at + egui::vec2(3.0, -3.0), egui::Align2::LEFT_BOTTOM, sky_grid::az_compass(az).map(|c| tr(c).to_string()).unwrap_or_else(|| format!("{az:.0}°")), egui::FontId::proportional(if az % 90.0 == 0.0 { 16.0 } else { 13.0 }), col);
                }
                az += zstep;
            }
        }
        // The constellations: figures, borders, names.
        let cons = sky_grid::constellations();
        if o.figures {
            let stroke = Stroke::new(1.6, super::mark_a(super::Mark::Constellations, 200));
            for (a, bb) in cons.lines.iter().filter(|(a, bb)| near(a, bb)) {
                let pts: Vec<V> = sky_grid::arc(a, bb, step).into_iter().map(sky).collect();
                line(&pts, stroke, Pick::Left);
            }
        }
        if o.borders {
            let stroke = Stroke::new(1.0, super::mark_a(super::Mark::Constellations, 90));
            for (_, pts) in &cons.borders {
                for w in pts.windows(2).chain(std::iter::once([pts[pts.len() - 1], pts[0]].as_slice())).filter(|w| near(&w[0], &w[1])) {
                    let seg: Vec<V> = sky_grid::arc(&w[0], &w[1], step).into_iter().map(sky).collect();
                    line(&seg, stroke, Pick::Left);
                }
            }
        }
        if o.const_names {
            let big = egui::FontId::proportional(16.0);
            for (_, name, d) in &cons.names {
                if let Some((uv, true)) = place(&sky(*d)) {
                    let sp = s.to_screen(uv[0], uv[1]);
                    if rect.contains(sp) {
                        p.text(sp, egui::Align2::CENTER_CENTER, name.to_uppercase(), big.clone(), super::mark_a(super::Mark::Constellations, 220));
                    }
                }
            }
        }
        // Names: more of them as the view zooms in.
        if o.labels {
            let star_mag = if px_per_deg < 4.0 { 1.5 } else if px_per_deg < 12.0 { 2.5 } else { 3.5 };
            let dso_mag = if px_per_deg < 4.0 { 4.5 } else if px_per_deg < 12.0 { 6.0 } else { 99.0 };
            for lb in sky_grid::labels() {
                if lb.mag > if lb.star { star_mag } else { dso_mag } {
                    continue;
                }
                let Some((uv, true)) = place(&sky(lb.dir)) else { continue };
                let sp = s.to_screen(uv[0], uv[1]);
                if !rect.contains(sp) {
                    continue;
                }
                let col = if lb.star { Color32::from_rgb(255, 215, 90) } else { Color32::from_rgb(130, 235, 150) };
                let rad = (lb.size / 2.0 * px_per_deg).max(if lb.star { 9.0 } else { 11.0 }) as f32;
                p.circle_stroke(sp, rad, Stroke::new(1.3, col));
                p.text(sp + egui::vec2(rad * 0.75 + 3.0, -rad * 0.75), egui::Align2::LEFT_BOTTOM, if o.catalogue { &lb.cat } else { &lb.name }, font.clone(), col);
            }
        }
        p.with_clip_rect(s.rect).text(s.rect.left_bottom() + egui::vec2(6.0, -6.0), egui::Align2::LEFT_BOTTOM, crate::trf!("Sky grid from {} photo(s) found on the star catalogue, within about {}°", n, format!("{:.1}", spread.max(0.05))), font, text);
    }

    fn toggle_masks(&mut self) {
        if self.mask_edit.take().is_some() {
            self.mask_tex = None;
            return;
        }
        if self.pano.is_none() {
            self.status = tr("Preview the panorama first.").into();
            return;
        }
        if self.crop_edit.is_some() {
            self.toggle_crop();
        }
        let vis = self.visible();
        let src = if vis.contains(&self.sel) { self.sel } else { vis.first().copied().unwrap_or(0) };
        self.mask_edit = Some(MaskEdit { src, brush: 40.0, stroke: vec![], erase: false });
        self.view = ViewKind::Pano;
        self.status = tr("Source masks: choose the image with Shift+click on the panorama (again for the next image there), then paint where it must be used. Right drag erases.").into();
    }

    /// The tools of source-mask painting (a row under the view's buttons).
    fn mask_tools(&mut self, ui: &mut egui::Ui) {
        let n = self.items.len();
        let Some(me) = self.mask_edit.as_mut() else { return };
        let mut clear: Option<usize> = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("Source image"));
            ui.add(egui::DragValue::new(&mut me.src).range(0..=n.saturating_sub(1)).custom_formatter(|v, _| format!("{}", v as usize + 1)).custom_parser(|s| s.trim().parse::<f64>().ok().map(|v| v - 1.0)))
                .on_hover_text(tr("The image to use where you paint. Shift+click on the panorama picks the image under the cursor; Shift+click again picks the next one there"));
            ui.spacing_mut().slider_width = 110.0;
            super::dflt(ui.add(egui::Slider::new(&mut me.brush, 4.0..=250.0).logarithmic(true).text(tr("Brush")).suffix(" px")), &mut me.brush, 40.0);
            ui.weak(tr("left drag paints, right drag erases"));
            if ui.button(tr("Clear this image's mask")).clicked() {
                clear = Some(me.src);
            }
        });
        let masked: Vec<usize> = (0..n).filter(|&i| !self.items[i].mask.is_empty()).collect();
        if !masked.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.label(crate::trf!("Masks ({}):", masked.len()));
                for i in masked {
                    let me = self.mask_edit.as_mut().unwrap();
                    if ui.selectable_label(me.src == i, (i + 1).to_string()).on_hover_text(tr("Paint on this image's mask")).clicked() {
                        me.src = i;
                    }
                    if ui.small_button("✕").on_hover_text(crate::trf!("Remove the mask of image {}", i + 1)).clicked() {
                        clear = Some(i);
                    }
                }
            });
        }
        if let Some(i) = clear {
            if !self.items[i].mask.is_empty() {
                self.items[i].mask = Arc::new(vec![]);
                self.mask_tex = None;
                self.request_preview();
            }
        }
    }

    /// Painting source masks on the shown panorama: Shift+click picks the image,
    /// drags paint (left) or erase (right) its mask, which is shown tinted.
    fn mask_input(&mut self, ui: &egui::Ui, s: &super::Shown) {
        let Some((f, c, g, vis, lens)) = self.geometry() else { return };
        let Some(pv) = self.pano.as_ref() else { return };
        let (box_, scale, pw, ph) = (pv.box_, pv.scale, pv.img.w, pv.img.h);
        let palette = [Color32::from_rgb(255, 60, 60), Color32::from_rgb(60, 220, 60), Color32::from_rgb(70, 140, 255), Color32::from_rgb(255, 200, 30), Color32::from_rgb(230, 70, 230), Color32::from_rgb(40, 220, 220), Color32::from_rgb(255, 130, 40)];
        // The masks, tinted in each image's colour and numbered (recomputed when they or the preview change).
        let mfp = hash_of(&format!("{:?}{}{box_:?}{scale}", self.items.iter().map(|it| (it.mask.len(), it.mask.iter().map(|d| d.x + d.y + d.r).sum::<f64>())).collect::<Vec<_>>(), self.pano_version));
        if self.mask_tex.as_ref().map(|m| m.0) != Some(mfp) {
            let force = self.force_job(&vis);
            let avoid = self.avoid_job(&vis);
            let gv: Vec<M3> = vis.iter().map(|&i| g[i]).collect();
            let sizes: Vec<(usize, usize)> = vis.iter().map(|&i| (self.items[i].img.h, self.items[i].img.w)).collect();
            let cp = ComposeParams { scale, projection: self.p.proj, f, c, lenses: vis.iter().map(|&i| lens[i]).collect(), force, avoid, ..Default::default() };
            let mut labels = Vec::new();
            let tex = source_map(&gv, &sizes, box_, &cp).filter(|m| m.0 == pw && m.1 == ph).map(|(w, h, fi, fm)| {
                let mut rgba = vec![0u8; w * h * 4];
                let mut sums: HashMap<i32, (f64, f64, f64)> = HashMap::new();
                for k in 0..w * h {
                    if fi[k] > 0 && fm[k] > 0.02 {
                        let i = vis[(fi[k] - 1) as usize];
                        let col = palette[i % palette.len()];
                        rgba[4 * k..4 * k + 4].copy_from_slice(&[col.r(), col.g(), col.b(), (fm[k] * 110.0) as u8]);
                        if fm[k] > 0.5 {
                            let e = sums.entry(fi[k]).or_insert((0.0, 0.0, 0.0));
                            *e = (e.0 + (k % w) as f64, e.1 + (k / w) as f64, e.2 + 1.0);
                        }
                    }
                }
                for (k, (sx, sy, sn)) in sums {
                    labels.push((vis[(k - 1) as usize], (sx / sn + 0.5) / scale + box_.0 - 0.5, (sy / sn + 0.5) / scale + box_.2 - 0.5));
                }
                ui.ctx().load_texture("source_masks", egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba), egui::TextureOptions::LINEAR)
            });
            self.mask_tex = Some((mfp, tex, labels));
        }
        let p = ui.painter().with_clip_rect(s.rect);
        let (u0, u1, v0, v1) = (box_.0 - 0.5, pw as f64 / scale + box_.0 - 0.5, box_.2 - 0.5, ph as f64 / scale + box_.2 - 0.5);
        if let Some((_, Some(t), labels)) = &self.mask_tex {
            p.image(t.id(), egui::Rect::from_min_max(s.to_screen(u0, v0), s.to_screen(u1, v1)), egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            for &(i, u, v) in labels {
                p.text(s.to_screen(u, v), egui::Align2::CENTER_CENTER, (i + 1).to_string(), egui::FontId::proportional(20.0), palette[i % palette.len()]);
            }
        }
        let Some(me) = self.mask_edit.as_mut() else { return };
        let src = me.src.min(self.items.len().saturating_sub(1));
        // The chosen image's outline.
        if let Some(o) = self.pano.as_ref().and_then(|pv| pv.outlines.get(src)) {
            let mut pts: Vec<Pos2> = o.iter().filter(|q| q[0].is_finite()).map(|q| s.to_screen(q[0], q[1])).collect();
            if let Some(&f0) = pts.first() {
                pts.push(f0);
            }
            p.line(pts, Stroke::new(3.0, palette[src % palette.len()]));
        }
        let shift = ui.input(|i| i.modifiers.shift);
        let size = |i: usize| (self.items[i].img.h, self.items[i].img.w);
        let to_px = |i: usize, u: f64, v: f64| uv_to_pixel(&g[i], size(i), self.p.proj, f, c, lens[i], u, v);
        if let Some(pos) = s.resp.hover_pos() {
            let col = if me.erase && !me.stroke.is_empty() { Color32::from_rgb(255, 90, 90) } else { Color32::WHITE };
            p.circle_stroke(pos, me.brush, Stroke::new(1.5, col));
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        // Shift+click: the image under the cursor (the next one on each click).
        if shift && s.resp.clicked() {
            if let Some(pos) = s.resp.interact_pointer_pos() {
                let (u, v) = s.to_image(pos);
                let here: Vec<usize> = vis.iter().copied().filter(|&i| to_px(i, u, v).is_some()).collect();
                if let Some(k) = here.iter().position(|&i| i == me.src).map(|k| (k + 1) % here.len()).or((!here.is_empty()).then_some(0)) {
                    me.src = here[k];
                    self.status = crate::trf!("Source image {} (images here: {}).", here[k] + 1, here.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join(", "));
                }
            }
            return;
        }
        let pointer = s.resp.interact_pointer_pos();
        let started = s.resp.drag_started_by(egui::PointerButton::Primary) || s.resp.drag_started_by(egui::PointerButton::Secondary);
        let single = (s.resp.clicked() || s.resp.secondary_clicked()) && !shift;
        if started || single {
            me.stroke.clear();
            me.erase = s.resp.drag_started_by(egui::PointerButton::Secondary) || s.resp.secondary_clicked();
        }
        if let Some(pos) = pointer {
            if s.resp.dragged() || started || single {
                let q = s.to_image(pos);
                if me.stroke.last() != Some(&q) {
                    me.stroke.push(q);
                }
            }
        }
        for &(u, v) in &me.stroke {
            p.circle_filled(s.to_screen(u, v), me.brush, if me.erase { Color32::from_rgba_unmultiplied(255, 60, 60, 40) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 40) });
        }
        if !(s.resp.drag_stopped() || single) || me.stroke.is_empty() {
            return;
        }
        // The stroke into the source image's own pixels, without gaps between the points.
        let r_uv = me.brush as f64 / s.zoom as f64;
        let mut dabs = Vec::new();
        let pts = std::mem::take(&mut me.stroke);
        let erase = me.erase;
        let mut dab = |u: f64, v: f64| {
            if let Some(q) = to_px(src, u, v) {
                let r = to_px(src, u + r_uv, v).or_else(|| to_px(src, u - r_uv, v)).map(|e| (e[0] - q[0]).hypot(e[1] - q[1])).unwrap_or(r_uv);
                dabs.push(MaskDab { x: q[0], y: q[1], r, erase });
            }
        };
        dab(pts[0].0, pts[0].1);
        for w in pts.windows(2) {
            let d = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
            let k = (d / (0.4 * r_uv)).ceil().max(1.0) as usize;
            for t in 1..=k {
                let a = t as f64 / k as f64;
                dab(w[0].0 + a * (w[1].0 - w[0].0), w[0].1 + a * (w[1].1 - w[0].1));
            }
        }
        if dabs.is_empty() {
            self.status = crate::trf!("The stroke is outside image {}: Shift+click there to choose the image under it.", src + 1);
            return;
        }
        if erase && self.items[src].mask.is_empty() {
            return;
        }
        Arc::make_mut(&mut self.items[src].mask).extend(dabs);
        self.request_preview();
    }

    /// Start drawing the crop frame on the panorama, or apply it.
    fn toggle_crop(&mut self) {
        let full = self.pano.as_ref().map(|p| bounds(&p.outlines)).filter(|b| b.1 > b.0 && b.3 > b.2);
        let Some(full) = full else {
            self.crop_edit = None;
            self.status = tr("Preview the panorama first.").into();
            return;
        };
        if let Some(e) = self.crop_edit.take() {
            let f = e.frame;
            let f = (f.0.max(full.0).round(), f.1.min(full.1).round(), f.2.max(full.2).round(), f.3.min(full.3).round());
            if f.1 - f.0 < 2.0 || f.3 - f.2 < 2.0 {
                self.crop = e.before;
                self.status = tr("The frame is too small: the crop is unchanged.").into();
            } else if f.0 <= full.0 + 0.5 && f.1 >= full.1 - 0.5 && f.2 <= full.2 + 0.5 && f.3 >= full.3 - 0.5 {
                self.crop = None;
                self.status = tr("The frame covers the whole panorama: not cropped.").into();
            } else {
                let area = (f.1 - f.0 + 1.0) * (f.3 - f.2 + 1.0) / ((full.1 - full.0 + 1.0) * (full.3 - full.2 + 1.0));
                self.crop = Some(f);
                self.note_after = Some(crate::trf!("Cropped to {}×{} px ({} % of the panorama). The crop is used when saving; it is removed when you change the geometry.", f.1 - f.0 + 1.0, f.3 - f.2 + 1.0, (100.0 * area).round()));
            }
            if self.crop.is_some() || e.before.is_some() {
                self.request_preview();
            }
        } else {
            self.crop_edit = Some(CropEdit { frame: self.crop.unwrap_or(full), before: self.crop, drag: None });
            self.view = ViewKind::Pano;
            self.drag = None;
            if self.crop.is_some() {
                self.request_preview();
            }
        }
        self.vstate.fit = true;
    }

    /// Drawing the crop frame on the shown panorama (`full`: its whole extent):
    /// draw, resize or move the frame; Esc cancels.
    fn crop_input(&mut self, ui: &egui::Ui, s: &super::Shown, full: (f64, f64, f64, f64)) {
        use super::finish::CropGrip;
        if !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            if let Some(e) = self.crop_edit.take() {
                self.crop = e.before;
                if e.before.is_some() {
                    self.request_preview();
                }
                self.vstate.fit = true;
                self.status = tr("Crop cancelled.").into();
            }
            return;
        }
        let Some(e) = self.crop_edit.as_mut() else { return };
        let to_uv = |p: Pos2| {
            let (x, y) = s.to_image(p);
            (super::clamp_safe(x, full.0, full.1), super::clamp_safe(y, full.2, full.3))
        };
        let screen = |f: &(f64, f64, f64, f64)| egui::Rect::from_min_max(s.to_screen(f.0, f.2), s.to_screen(f.1, f.3));
        let r = screen(&e.frame);
        let whole = e.frame == full;
        let grip_at = |p: Pos2| -> CropGrip {
            let near = 8.0;
            let inside_y = p.y > r.top() - near && p.y < r.bottom() + near;
            let inside_x = p.x > r.left() - near && p.x < r.right() + near;
            let g = [(p.x - r.left()).abs() < near && inside_y, (p.y - r.top()).abs() < near && inside_x, (p.x - r.right()).abs() < near && inside_y, (p.y - r.bottom()).abs() < near && inside_x];
            if g.iter().any(|v| *v) {
                CropGrip::Edges(g)
            } else if r.contains(p) && !whole {
                CropGrip::Move
            } else {
                CropGrip::New
            }
        };
        if let Some(p) = s.resp.hover_pos() {
            let icon = match e.drag.map(|d| d.0).unwrap_or_else(|| grip_at(p)) {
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
                e.drag = Some((grip_at(p), e.frame, to_uv(p)));
            }
        }
        if let (Some((grip, f0, a)), Some(p)) = (e.drag, s.resp.interact_pointer_pos()) {
            let b = to_uv(p);
            let min = (0.01 * (full.1 - full.0).max(full.3 - full.2)).max(4.0);
            let f = match grip {
                CropGrip::New => (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1)),
                CropGrip::Move => {
                    let dx = super::clamp_safe(b.0 - a.0, full.0 - f0.0, full.1 - f0.1);
                    let dy = super::clamp_safe(b.1 - a.1, full.2 - f0.2, full.3 - f0.3);
                    (f0.0 + dx, f0.1 + dx, f0.2 + dy, f0.3 + dy)
                }
                CropGrip::Edges(g) => (
                    if g[0] { b.0.min(f0.1 - min) } else { f0.0 },
                    if g[2] { b.0.max(f0.0 + min) } else { f0.1 },
                    if g[1] { b.1.min(f0.3 - min) } else { f0.2 },
                    if g[3] { b.1.max(f0.2 + min) } else { f0.3 },
                ),
            };
            if f.1 - f.0 >= min && f.3 - f.2 >= min {
                e.frame = (f.0.max(full.0), f.1.min(full.1), f.2.max(full.2), f.3.min(full.3));
            }
        }
        if s.resp.drag_stopped() {
            e.drag = None;
        }
        // The frame, its size, and everything outside it dimmed.
        let f = e.frame;
        let r = screen(&f);
        let all = screen(&full);
        let p = ui.painter().with_clip_rect(s.rect);
        let dim = Color32::from_black_alpha(140);
        for part in [
            egui::Rect::from_min_max(all.min, Pos2::new(all.max.x, r.top())),
            egui::Rect::from_min_max(Pos2::new(all.min.x, r.bottom()), all.max),
            egui::Rect::from_min_max(Pos2::new(all.min.x, r.top()), Pos2::new(r.left(), r.bottom())),
            egui::Rect::from_min_max(Pos2::new(r.right(), r.top()), Pos2::new(all.max.x, r.bottom())),
        ] {
            if part.is_positive() {
                p.rect_filled(part, 0.0, dim);
            }
        }
        let col = super::mark(super::Mark::Crop);
        p.rect_stroke(r, 0.0, Stroke::new(2.0, col), egui::StrokeKind::Middle);
        p.text(r.left_top() + egui::vec2(6.0, 6.0), egui::Align2::LEFT_TOP, format!("{:.0} × {:.0} px", f.1 - f.0 + 1.0, f.3 - f.2 + 1.0), egui::FontId::proportional(16.0), col);
    }

    /// What is drawn over the view, and the zoom: one menu instead of a row of buttons.
    fn show_menu(&mut self, ui: &mut egui::Ui) {
        let solved = self.items.iter().any(|it| matches!(it.solved, Some(Solved::Found(_))));
        egui::containers::menu::MenuButton::new(tr("Show ▾"))
            .config(egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside))
            .ui(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.button(" + ").on_hover_text(tr("Zoom in (+ or the mouse wheel)")).clicked() {
                        super::zoom_by(&mut self.vstate, 1.5);
                    }
                    if ui.button(" − ").on_hover_text(tr("Zoom out (− or the mouse wheel)")).clicked() {
                        super::zoom_by(&mut self.vstate, 1.0 / 1.5);
                    }
                    ui.weak(tr("zoom (or the mouse wheel)"));
                });
                ui.checkbox(&mut self.view_grid, tr("▦ Grid")).on_hover_text(tr("A grid of straight lines over the view, to judge whether the horizon and verticals are straight (view only)"));
                if !self.show.night {
                    return;
                }
                let mut on = self.sky_grid && solved;
                if ui
                    .add_enabled(solved, egui::Checkbox::new(&mut on, tr("⊕ Sky grid")))
                    .on_hover_text(tr("The sky's coordinates on the panorama, as Siril's celestial grid: lines of right ascension and declination, and the names of the brightest stars and of the Messier and other bright objects. From the photos found on the star catalogue; approximate where the sky turned between the shots."))
                    .on_disabled_hover_text(tr("Needs photos of the sky found on the star catalogue: switch on “plate solve photos of the sky” (step 2) and match again."))
                    .changed()
                {
                    self.sky_grid = on;
                }
                if on {
                    ui.separator();
                    let g = &mut self.grid;
                    ui.checkbox(&mut g.eq, tr("RA / Dec grid"));
                    ui.checkbox(&mut g.altaz, tr("Altitude / azimuth grid")).on_hover_text(tr("Altitude above the horizon and azimuth (N, E, S, W), down to 5° below the horizon. Up comes from the levelled panorama and north from the celestial pole, so level the horizon first (Auto horizon or ✎ Horizon by hand); a hilly horizon puts 0° a little off."));
                    ui.checkbox(&mut g.figures, tr("Constellation lines"));
                    ui.checkbox(&mut g.const_names, tr("Constellation names"));
                    ui.checkbox(&mut g.borders, tr("Constellation borders"));
                    ui.checkbox(&mut g.labels, tr("Names of stars and objects"));
                    ui.add_enabled_ui(g.labels, |ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(18.0);
                            ui.checkbox(&mut g.catalogue, tr("Catalogue names")).on_hover_text(tr("α Persei instead of Mirfak, M31 instead of Andromeda Galaxy, NGC 869 instead of h Persei Cluster."));
                        });
                    });
                    ui.separator();
                    ui.checkbox(&mut g.ground, tr("Also over the foreground")).on_hover_text(tr("Off: the grid, lines and names stop where the photos show the ground, trees or buildings."));
                }
            })
            .0
            .on_hover_text(tr("What is drawn over the picture (never in the file), and the zoom"));
    }

    fn center(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal_wrapped(|ui| {
            for (k, l) in [(ViewKind::Image, tr("Image + keypoints")), (ViewKind::Pair, tr("Pair matches")), (ViewKind::Pano, tr("Panorama"))] {
                if self.show.simple && k == ViewKind::Pair {
                    continue;
                }
                if ui.selectable_label(self.view == k, l).clicked() {
                    self.view = k;
                    self.vstate.fit = true;
                }
            }
            ui.separator();
            if ui.button(tr("Fit")).on_hover_text(tr("F (or 0, Home); + / − zoom")).clicked() {
                self.vstate.fit = true;
            }
            ui.checkbox(&mut self.overlays, tr("overlays")).on_hover_text(tr("The photos' outlines on the panorama: thick orange = selected, dashed = also selected, cyan zigzag = the reference; yellow lines join the linked photos. Never in the file."));
            self.show_menu(ui);
            if self.show.night {
                super::view_stretch_ui(ui, "pano_disp", &mut self.disp_view, Some(&mut self.disp_processed));
            }
            let editing = self.crop_edit.is_some();
            if ui.selectable_label(editing, if editing { tr("✂ Crop: done") } else { tr("✂ Crop") }).on_hover_text(tr("Draw the part of the panorama to keep: drag a frame, drag its edges or corners to adjust it, drag inside it to move it. Click again when done (Esc cancels). Only that part is rendered and saved, so a big panorama needs less memory.")).clicked() {
                self.toggle_crop();
            }
            let masks_ui = !self.show.simple || self.mask_edit.is_some() || self.items.iter().any(|it| !it.mask.is_empty());
            if masks_ui && ui.selectable_label(self.mask_edit.is_some(), tr("✐ Source masks")).on_hover_text(tr("Paint where a chosen image must be used, e.g. the one frame where a moving tree, person or car is sharp, or where the blend left a ghost. Each image has its own mask; paint as many as needed")).clicked() {
                self.toggle_masks();
            }
            // A change still settling (the last 0.4 s) can be undone too.
            if ui.add_enabled(!self.undo.is_empty() || self.pending.is_some(), egui::Button::new(" ↶ ")).on_hover_text(format!("{}: {} (Ctrl+Z)", tr("Undo"), self.undo.last().map(|u| u.1.clone()).unwrap_or_default())).clicked() {
                self.step(false);
            }
            if ui.add_enabled(!self.redo.is_empty(), egui::Button::new(" ↷ ")).on_hover_text(format!("{}: {}", tr("Redo"), crate::trf!("{} (Ctrl+Y or Ctrl+Shift+Z)", self.redo.last().map(|u| u.1.clone()).unwrap_or_default()))).clicked() {
                self.step(true);
            }
        });
        if self.show.night && self.pano.is_some() && self.view == ViewKind::Pano {
            super::saved_caption(ui, self.saves_linear_now(), self.disp_processed);
        }
        if self.p.autofill {
            // Made-up content: say so plainly, most of all for the night sky.
            let text = if self.show.night {
                tr("⚠ Fill empty areas is on: the filled parts (sky, stars, ground) are made up, not photographed. Do not show them as real sky. The saved file gets no sky coordinates (plate solving).")
            } else {
                tr("⚠ Fill empty areas is on: the filled parts are made up, not photographed. Check them before you publish, and say so where it matters.")
            };
            ui.add(egui::Label::new(egui::RichText::new(text).color(Color32::from_rgb(220, 120, 0)).size(12.5)).wrap());
        }
        self.unlinked_notice(ui);
        if self.horizon_edit.is_some() {
            self.horizon_tools(ui);
        }
        if self.mask_edit.is_some() {
            self.mask_tools(ui);
        }
        let status_h = 60.0;
        let avail = ui.available_size();
        ui.allocate_ui(egui::vec2(avail.x, (avail.y - status_h).max(100.0)), |ui| match self.view {
            ViewKind::Image => self.show_image(ui, ctx),
            ViewKind::Pair => self.show_pair(ui, ctx),
            ViewKind::Pano => self.show_pano(ui, ctx),
        });
        let col = if ui.visuals().dark_mode { Color32::from_rgb(255, 160, 128) } else { Color32::from_rgb(140, 0, 0) };
        let status = match self.job_t0 {
            Some(t0) if self.busy && t0.elapsed().as_secs_f64() >= 1.0 => crate::trf!("{} – {} elapsed", self.status, super::duration(t0.elapsed().as_secs_f64())),
            _ => self.status.clone(),
        };
        egui::ScrollArea::vertical().id_salt("status").show(ui, |ui| ui.colored_label(col, status));
        // Shortcuts that work even while typing in a field.
        use egui::{Key, KeyboardShortcut as Ks, Modifiers as Mo};
        let (save_pano, save_proj, open, run) = ctx.input_mut(|i| {
            (i.consume_shortcut(&Ks::new(Mo::COMMAND | Mo::SHIFT, Key::S)), i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::S)), i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::O)), i.consume_shortcut(&Ks::new(Mo::COMMAND, Key::Enter)))
        });
        if save_pano {
            self.ask_save_pano();
        } else if save_proj {
            self.ask_save_project(true);
        }
        if open {
            self.ask_open_project();
        }
        if run && !self.items.is_empty() {
            self.match_pairs(None, true);
        }
        // Keys: arrows nudge in the panorama view, +/-/0 zoom, F fits, P previews.
        if !ctx.egui_wants_keyboard_input() {
            let (fit, prev) = ui.input(|i| (i.key_pressed(Key::F) && i.modifiers.is_none(), i.key_pressed(Key::P) && i.modifiers.is_none()));
            if fit {
                self.vstate.fit = true;
            }
            if prev && self.layout.is_some() {
                self.request_preview();
            }
            let (z, y, sh) = ui.input(|i| (i.modifiers.command && i.key_pressed(egui::Key::Z), i.modifiers.command && i.key_pressed(egui::Key::Y), i.modifiers.shift));
            if z {
                self.step(sh);
            } else if y {
                self.step(true);
            }
            let (keys, shift) = ui.input(|i| {
                let k: Vec<egui::Key> = [egui::Key::ArrowLeft, egui::Key::ArrowRight, egui::Key::ArrowUp, egui::Key::ArrowDown, egui::Key::Plus, egui::Key::Equals, egui::Key::Minus, egui::Key::Num0, egui::Key::Home]
                    .into_iter()
                    .filter(|k| i.key_pressed(*k))
                    .collect();
                (k, i.modifiers.shift)
            });
            let m = if shift { 10.0 } else { 1.0 };
            for k in keys {
                match k {
                    egui::Key::ArrowLeft if self.view == ViewKind::Pano => self.nudge(-m, 0.0),
                    egui::Key::ArrowRight if self.view == ViewKind::Pano => self.nudge(m, 0.0),
                    egui::Key::ArrowUp if self.view == ViewKind::Pano => self.nudge(0.0, -m),
                    egui::Key::ArrowDown if self.view == ViewKind::Pano => self.nudge(0.0, m),
                    // Image and Pair views: the arrow keys pan by a tenth of the view.
                    egui::Key::ArrowLeft => self.vstate.center.x -= 100.0 / self.vstate.zoom,
                    egui::Key::ArrowRight => self.vstate.center.x += 100.0 / self.vstate.zoom,
                    egui::Key::ArrowUp => self.vstate.center.y -= 100.0 / self.vstate.zoom,
                    egui::Key::ArrowDown => self.vstate.center.y += 100.0 / self.vstate.zoom,
                    egui::Key::Plus | egui::Key::Equals => super::zoom_by(&mut self.vstate, 1.5),
                    egui::Key::Minus => super::zoom_by(&mut self.vstate, 1.0 / 1.5),
                    egui::Key::Num0 | egui::Key::Home => self.vstate.fit = true,
                    _ => {}
                }
            }
        }
    }

    fn show_image(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if self.items.is_empty() {
            super::logo::splash(ui, tr("Add images to begin."));
            return;
        }
        let i = self.sel.min(self.items.len() - 1);
        let tex = match self.pre_tex(ctx, i) {
            Some(t) => t,
            None => {
                let orig = self.view_orig();
                self.tex_of(ctx, i, orig)
            }
        };
        let it = &self.items[i];
        let (w, h) = (it.img.w as f64, it.img.h as f64);
        let kp = it.feats.as_ref().map(|f| crate::trf!("{} keypoints", f.pts.len())).unwrap_or_else(|| tr("no features yet").into());
        ui.label(crate::trf!("Image {}: {}  ({}×{}, {})", i + 1, basename(&it.path), w, h, kp));
        match &it.solved {
            Some(Solved::Found(sol)) => {
                let (ra, de) = sol.centre();
                let (fw, fh) = sol.fov();
                let ra_h = ra / 15.0;
                let pos = format!("{}h {:02}m, {}{:.1}°", ra_h.floor(), ((ra_h - ra_h.floor()) * 60.0).floor(), if de >= 0.0 { "+" } else { "−" }, de.abs());
                ui.weak(crate::trf!("★ Star catalogue: centre at RA {}, {} stars identified (mean error {} px), field {}° × {}°.", pos, sol.stars.len(), format!("{:.1}", sol.rms), format!("{fw:.0}"), format!("{fh:.0}")));
            }
            Some(Solved::Failed(e)) => {
                ui.weak(crate::trf!("Star catalogue: not found ({}).", tr_msg(e)));
            }
            _ => {}
        }
        let drawing = self.trail_draw;
        let s = image_view(ui, &mut self.vstate, (w, h), &[(&tex, [0.5, w + 0.5, 0.5, h + 0.5])], !drawing);
        if self.view_orig() {
            // Trails: continuous pixel positions (the view's are 0.5 more).
            let p = ui.painter().with_clip_rect(s.rect);
            let at = |q: Pt| s.to_screen(q[0] + 0.5, q[1] + 0.5);
            for t in it.trails.iter() {
                let wd = (t.width as f32 * s.zoom).max(1.5);
                if t.on {
                    // See-through: the trail shows under it (what is painted over).
                    p.line_segment([at(t.a), at(t.b)], Stroke::new(wd, super::mark_a(super::Mark::Trails, 90)));
                } else {
                    // Switched off: nothing over the trail itself (so you can
                    // see whether there is one), only a thin line either side.
                    let (a, b) = (at(t.a), at(t.b));
                    let d = b - a;
                    if d.length() > 0.5 {
                        let n = egui::vec2(-d.y, d.x).normalized() * (wd / 2.0 + 4.0);
                        let st = Stroke::new(1.0, Color32::from_rgba_unmultiplied(220, 220, 220, 140));
                        p.line_segment([a + n, b + n], st);
                        p.line_segment([a - n, b - n], st);
                    }
                }
            }
            if drawing {
                let img_at = |pos: Pos2| { let (x, y) = s.to_image(pos); [x - 0.5, y - 0.5] };
                if s.resp.drag_started_by(egui::PointerButton::Primary) {
                    self.trail_drag = s.resp.interact_pointer_pos().map(img_at);
                }
                if let (Some(a), Some(pos)) = (self.trail_drag, s.resp.interact_pointer_pos().or(s.resp.hover_pos())) {
                    let b = img_at(pos);
                    p.line_segment([at(a), at(b)], Stroke::new((self.trail_width as f32 * s.zoom).max(1.5), Color32::from_rgba_unmultiplied(255, 200, 60, 140)));
                    if s.resp.drag_stopped() {
                        self.trail_drag = None;
                        if self.busy {
                            self.status = tr("Wait until the work in progress is done, then draw the trail again.").into();
                        } else if (b[0] - a[0]).hypot(b[1] - a[1]) > 3.0 {
                            let mut all = it.trails.as_ref().clone();
                            all.push(Trail { a, b, width: self.trail_width, on: true, manual: true });
                            self.set_trails(i, all);
                            if self.pano.is_some() {
                                self.request_preview();
                            }
                        }
                    }
                }
                if s.resp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
                }
            }
        }
        let it = &self.items[i];
        if self.overlays {
            if let Some(f) = &it.feats {
                let p = ui.painter().with_clip_rect(s.rect);
                for q in &f.pts {
                    p.circle_stroke(s.to_screen(q[0], q[1]), 4.0, Stroke::new(1.2, super::mark(super::Mark::Keypoints)));
                }
            }
            // Stars identified on the catalogue.
            if let Some(sol) = it.solved.as_ref().and_then(|s| s.found()) {
                let p = ui.painter().with_clip_rect(s.rect);
                for (_, q) in &sol.stars {
                    p.circle_stroke(s.to_screen(q[0], q[1]), 7.0, Stroke::new(1.2, Color32::from_rgb(90, 200, 255)));
                }
            }
        }
    }

    fn show_pair(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if self.cp.is_some() {
            self.show_cp(ui, ctx);
            return;
        }
        let Some(q) = self.pairs.get(self.pairsel).cloned() else {
            super::logo::splash(ui, tr("No pairs matched yet."));
            return;
        };
        let (ta, tb) = (self.tex_for(ctx, q.i), self.tex_for(ctx, q.j));
        let (a, b) = (&self.items[q.i].img, &self.items[q.j].img);
        let (wa, ha, wb, hb) = (a.w as f64, a.h as f64, b.w as f64, b.h as f64);
        let xo = wa * 1.03;
        ui.label(crate::trf!("Pair {}–{}: {} matches, {} inliers (green){}{}", q.i + 1, q.j + 1, q.p1.len(), q.inl.len(), if self.show_outliers { tr(", outliers red") } else { "" }, if q.ok { "" } else { tr(" · NOT USED") }));
        let s = image_view(ui, &mut self.vstate, (xo + wb, ha.max(hb)), &[(&ta, [0.5, wa + 0.5, 0.5, ha + 0.5]), (&tb, [xo + 0.5, xo + wb + 0.5, 0.5, hb + 0.5])], true);
        let p = ui.painter().with_clip_rect(s.rect);
        let mut isin = vec![false; q.p1.len()];
        q.inl.iter().for_each(|&k| isin[k] = true);
        // Outliers red, or grey when the matched points are dark red themselves.
        let outlier = if super::mark(super::Mark::Matches) == super::MARK_COLOURS[5].1 { Color32::from_rgba_unmultiplied(200, 200, 200, 150) } else { Color32::from_rgba_unmultiplied(255, 0, 0, 150) };
        for k in 0..q.p1.len() {
            if !isin[k] && !self.show_outliers {
                continue;
            }
            let col = if isin[k] { super::mark_a(super::Mark::Matches, 220) } else { outlier };
            p.line_segment([s.to_screen(q.p1[k][0], q.p1[k][1]), s.to_screen(q.p2[k][0] + xo, q.p2[k][1])], Stroke::new(1.0, col));
        }
    }

    fn show_pano(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let dk = self.disp_key();
        let lin = self.saves_linear_now();
        let Some(pv) = &mut self.pano else {
            super::logo::splash(ui, if self.items.is_empty() { tr("Add images to begin.") } else { tr("Panorama: press “Preview”.") });
            return;
        };
        let key = (self.p.black.to_bits(), self.p.mid.to_bits(), self.p.white.to_bits(), dk | 1);
        if pv.tex.is_none() || pv.tex_key != key {
            let shown = view_of(&pv.img, &self.p, self.disp_processed, self.disp_view, lin, &pv.img);
            pv.tex = Some(texture(ctx, "pano", &shown));
            pv.tex_key = key;
        }
        let tex = pv.tex.clone().unwrap();
        let b = pv.box_;
        let (u0, u1) = (b.0 - 0.5, pv.img.w as f64 / pv.scale + b.0 - 0.5);
        let (v0, v1) = (b.2 - 0.5, pv.img.h as f64 / pv.scale + b.2 - 0.5);
        if let Some(l) = &self.layout {
            let w = self.items[l.ref_].img.w as f64;
            let fov = 2.0 * (w / 2.0 / (l.f * self.p.focal)).atan().to_degrees();
            ui.label(crate::trf!("{}: {}×{} px · focal {} px (ref. FOV {}°){}{}", tr(self.p.proj.name()), b.1 - b.0 + 1.0, b.3 - b.2 + 1.0, format!("{:.0}", l.f * self.p.focal), format!("{fov:.1}"), l.typical.map(|t| crate::trf!(" · typical error {} px", format!("{t:.1}"))).unwrap_or_default(), ""));
        }
        // Image coordinates of this view = output (u, v) coordinates.
        let mut vs = self.vstate;
        let s = image_view(ui, &mut vs, (u1 - u0, v1 - v0), &[], !ui.input(|i| i.modifiers.ctrl) && self.crop_edit.is_none() && self.mask_edit.is_none());
        // image_view assumes the box starts at 0.5: shift the view so (u, v) are used directly.
        if vs.fit != self.vstate.fit || self.vstate.fit {
            vs.center = egui::vec2(((u0 + u1) / 2.0) as f32, ((v0 + v1) / 2.0) as f32);
        }
        self.vstate = vs;
        let s = super::Shown { center: self.vstate.center, ..s };
        let p = ui.painter().with_clip_rect(s.rect);
        let uv = egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        p.image(tex.id(), egui::Rect::from_min_max(s.to_screen(u0, v0), s.to_screen(u1, v1)), uv, Color32::WHITE);
        // When zoomed in, the visible area is re-rendered at screen resolution after a short pause.
        let pscale = self.pano.as_ref().unwrap().scale;
        let need = (s.zoom as f64 * ctx.pixels_per_point() as f64).min(1.0);
        if need > 1.25 * pscale {
            let (x0, x1, y0, y1) = s.visible();
            let seen = (x0.floor().max(b.0), x1.ceil().min(b.1), y0.floor().max(b.2), y1.ceil().min(b.3));
            // The sharp render shown still serves while it covers the view
            // sharply enough (panning, zooming out a little): no new render.
            let serves = |d: &Detail| d.ver == self.pano_version && d.scale >= 0.8 * need && d.scale <= 2.0 * need && d.box_.0 <= seen.0 && d.box_.1 >= seen.1 && d.box_.2 <= seen.2 && d.box_.3 >= seen.3;
            if seen.1 > seen.0 && seen.3 > seen.2 && !self.detail.as_ref().is_some_and(serves) {
                // A margin around the view, so that small moves need none.
                let (mx, my) = (0.1 * (seen.1 - seen.0), 0.1 * (seen.3 - seen.2));
                let bx = ((seen.0 - mx).floor().max(b.0), (seen.1 + mx).ceil().min(b.1), (seen.2 - my).floor().max(b.2), (seen.3 + my).ceil().min(b.3));
                let key = hash_of(&format!("{bx:?}{need}{}", self.pano_version));
                match self.detail_req {
                    // Being rendered (its quick pass may be shown already).
                    _ if self.detail_inflight == Some(key) => {}
                    Some((k, t)) if k == key => {
                        if t.elapsed() > std::time::Duration::from_millis(150) && !self.detail_busy {
                            self.detail_req = None;
                            self.render_detail(key, bx, need);
                        }
                    }
                    _ => {
                        self.detail_req = Some((key, std::time::Instant::now()));
                        self.detail_moved.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
        } else {
            self.detail = None;
        }
        if let Some(d) = &mut self.detail {
            let tk = (self.p.black.to_bits(), self.p.mid.to_bits(), self.p.white.to_bits(), dk);
            if d.tex_key != tk {
                let shown = view_of(&d.img, &self.p, self.disp_processed, self.disp_view, lin, self.pano.as_ref().map(|p| &p.img).unwrap_or(&d.img));
                d.tex = texture(ctx, "detail", &shown);
                d.tex_key = tk;
            }
            let (du0, du1) = (d.box_.0 - 0.5, d.img.w as f64 / d.scale + d.box_.0 - 0.5);
            let (dv0, dv1) = (d.box_.2 - 0.5, d.img.h as f64 / d.scale + d.box_.2 - 0.5);
            p.image(d.tex.id(), egui::Rect::from_min_max(s.to_screen(du0, dv0), s.to_screen(du1, dv1)), uv, Color32::WHITE);
        }
        let outlines = self.pano.as_ref().unwrap().outlines.clone();
        let mids: Vec<Option<Pt>> = outlines.iter().map(|o| {
            let fin: Vec<&Pt> = o.iter().filter(|q| q[0].is_finite() && q[1].is_finite()).collect();
            (!fin.is_empty()).then(|| [fin.iter().map(|q| q[0]).sum::<f64>() / fin.len() as f64, fin.iter().map(|q| q[1]).sum::<f64>() / fin.len() as f64])
        }).collect();
        let refi = self.layout.as_ref().map(|l| l.ref_).unwrap_or(0);
        if self.overlays {
            if let Some(l) = &self.layout {
                for &v in &l.order {
                    if let (Some(pa), Some(a), Some(bb)) = (l.parent[v], mids[v], l.parent[v].and_then(|q| mids[q])) {
                        let _ = pa;
                        p.line_segment([s.to_screen(a[0], a[1]), s.to_screen(bb[0], bb[1])], Stroke::new(2.0, Color32::from_rgba_unmultiplied(255, 255, 0, 200)));
                    }
                }
            }
            for (i, o) in outlines.iter().enumerate() {
                if o.is_empty() {
                    continue;
                }
                let col = if i == self.sel { super::mark(super::Mark::Selected) } else if self.selected.contains(&i) { Color32::from_rgb(0, 191, 255) } else if i == refi { Color32::from_rgb(0, 255, 255) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 180) };
                let mut pts: Vec<Pos2> = o.iter().filter(|q| q[0].is_finite()).map(|q| s.to_screen(q[0], q[1])).collect();
                if let Some(&f0) = pts.first() {
                    pts.push(f0);
                }
                // Each kind of outline has its own shape as well as its colour,
                // so that they stay apart when hues do not (● Red night).
                if i == self.sel {
                    p.line(pts, Stroke::new(3.0, col));
                } else if self.selected.contains(&i) {
                    p.extend(egui::Shape::dashed_line(&pts, Stroke::new(2.0, col), 9.0, 6.0));
                } else if i == refi {
                    p.line(zigzag(&pts, 5.0, 3.0), Stroke::new(1.5, col));
                } else {
                    p.line(pts, Stroke::new(1.2, col));
                }
                if let Some(m) = mids[i] {
                    p.text(s.to_screen(m[0], m[1]), egui::Align2::CENTER_CENTER, if i == refi { crate::trf!("{} (ref)", i + 1) } else { (i + 1).to_string() }, egui::FontId::proportional(22.0), col);
                }
            }
        }
        if self.overlays || self.horizon_edit.is_some() {
            self.draw_horizon(&p, &s);
        }
        if self.sky_grid && self.show.night {
            if !self.grid.ground && !self.grid_sky_busy && self.grid_sky.as_ref().map(|m| m.key) != Some(self.pano_version) {
                self.request_grid_sky();
            }
            if self.grid_fit.as_ref().map(|f| f.0) != Some(self.pano_version) {
                self.grid_fit = Some((self.pano_version, self.sky_mapping()));
            }
            self.draw_sky_grid(&p, &s);
        }
        if self.view_grid {
            draw_view_grid(&p, s.rect);
        }
        self.shown_at = Some((s.rect, s.zoom, s.center));
        if self.crop_edit.is_some() {
            self.crop_input(ui, &s, bounds(&outlines));
            return;
        }
        if self.mask_edit.is_some() {
            self.mask_input(ui, &s);
            return;
        }
        if self.horizon_edit.is_some() {
            self.horizon_input(ui, &s);
            return;
        }
        if self.centre_pick {
            self.centre_input(ui, &s);
            return;
        }
        // Click selects; Ctrl + drag moves an image (with the images attached beyond it).
        let pick = |x: f64, y: f64| -> Option<usize> {
            let mut best = None;
            let mut bd = f64::MAX;
            for (i, o) in outlines.iter().enumerate() {
                let poly: Vec<(f64, f64)> = o.iter().map(|q| (q[0], q[1])).collect();
                if poly.is_empty() || !crate::image::inside_polygon(&poly, x, y) {
                    continue;
                }
                if let Some(m) = mids[i] {
                    let d = (x - m[0]).hypot(y - m[1]);
                    if d < bd {
                        bd = d;
                        best = Some(i);
                    }
                }
            }
            best
        };
        let ctrl = ui.input(|i| i.modifiers.ctrl);
        if s.resp.clicked() {
            if let Some(pos) = s.resp.interact_pointer_pos() {
                let (x, y) = s.to_image(pos);
                if let Some(k) = pick(x, y) {
                    self.sel = k;
                    self.selected = [k].into_iter().collect();
                }
            }
        }
        if s.resp.drag_started_by(egui::PointerButton::Primary) && ctrl {
            if let Some(pos) = s.resp.interact_pointer_pos() {
                let (x, y) = s.to_image(pos);
                if let Some(k) = pick(x, y) {
                    self.sel = k;
                    if k == refi {
                        self.status = tr("The reference image stays fixed; drag another image (or use Pitch / Roll).").into();
                    } else {
                        self.drag = Some((k, (x, y), self.items[k].offset));
                    }
                }
            }
        }
        if let Some((k, start, off0)) = self.drag {
            if let Some(pos) = ui.input(|i| i.pointer.hover_pos()) {
                let (x, y) = s.to_image(pos);
                let mut pts: Vec<Pos2> = outlines[k].iter().filter(|q| q[0].is_finite()).map(|q| s.to_screen(q[0] + x - start.0, q[1] + y - start.1)).collect();
                if let Some(&f0) = pts.first() {
                    pts.push(f0);
                }
                p.line(pts, Stroke::new(3.0, super::mark(super::Mark::Selected)));
                if s.resp.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
                    self.items[k].offset = [off0[0] + x - start.0, off0[1] + y - start.1];
                    self.drag = None;
                    self.request_preview();
                }
            }
        }
    }
}

/// A line drawn as a zigzag: teeth every `step` pixels, `amp` pixels to
/// either side of it (the reference photo's outline).
pub fn zigzag(pts: &[Pos2], step: f32, amp: f32) -> Vec<Pos2> {
    let mut out = Vec::new();
    let mut side = 1.0;
    let mut left = 0.0; // the way to the next tooth
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = (b - a).length();
        if len < 1e-3 {
            continue;
        }
        let (d, n) = ((b - a) / len, egui::vec2(a.y - b.y, b.x - a.x) / len);
        let mut t = left;
        while t < len {
            out.push(a + d * t + n * (amp * side));
            side = -side;
            t += step;
        }
        left = t - len;
    }
    if let Some(&l) = pts.last() {
        out.push(l);
    }
    out
}

/// An angle (row of a grid): a slider, a box to drag finely (0.02° per pixel)
/// or type into, and ◀ ▶ steps of 0.1° (Shift: 1°). `fine_centre`: the slider
/// is logarithmic, so small corrections near 0° (the usual case for pitch and
/// roll) take most of its length instead of a few pixels.
pub(crate) fn angle(ui: &mut egui::Ui, label: &str, v: &mut f64, max: f64, fine_centre: bool) -> bool {
    ui.label(label);
    let mut ch = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = 130.0;
        let mut s = egui::Slider::new(v, -max..=max).show_value(false);
        if fine_centre {
            s = s.logarithmic(true).smallest_positive(0.05);
        }
        ch |= super::dflt(ui.add(s), v, 0.0).on_hover_text(tr("Drag for big changes; fine near 0°")).changed();
        ch |= super::dflt(ui.add(egui::DragValue::new(v).speed(0.02).range(-max..=max).max_decimals(2).suffix("°")), v, 0.0).on_hover_text(tr("Drag slowly for fine changes, click and type, or double-click for 0°")).changed();
        let step = if ui.input(|i| i.modifiers.shift) { 1.0 } else { 0.1 };
        if ui.small_button("◀").on_hover_text(tr("−0.1° (Shift: −1°)")).clicked() {
            *v = ((*v - step) * 100.0).round() / 100.0;
            ch = true;
        }
        if ui.small_button("▶").on_hover_text(tr("+0.1° (Shift: +1°)")).clicked() {
            *v = ((*v + step) * 100.0).round() / 100.0;
            ch = true;
        }
        *v = v.clamp(-max, max);
    });
    ui.end_row();
    ch
}

/// Histogram (log scale) with black / white point markers and the transfer curve.
pub fn histogram(ui: &mut egui::Ui, img: &Img, stretch: Option<(f64, f64, f64)>) {
    histogram_of(ui, img, 1.0, stretch);
}

/// The histogram of `img` × `gain`, counted once per image and kept (the
/// window redraws often; the image stays the same between changes).
pub fn histogram_of(ui: &mut egui::Ui, img: &Img, gain: f32, stretch: Option<(f64, f64, f64)>) {
    // Identity of the image: where its pixels are, their number, a few of them, and the gain.
    let probe: Vec<u32> = (0..8).filter_map(|k| img.px.get(k * img.px.len() / 8)).map(|c| c[0].to_bits() ^ c[1].to_bits().rotate_left(11) ^ c[2].to_bits().rotate_left(22)).collect();
    let id = egui::Id::NULL.with(("histogram", img.px.as_ptr() as usize, img.px.len(), img.w, gain.to_bits(), probe));
    let hc: Vec<usize> = ui.ctx().memory_mut(|m| {
        m.data
            .get_temp_mut_or_insert_with(id, || {
                if gain == 1.0 {
                    lum_histogram(img, 256)
                } else {
                    let px: Vec<[f32; 3]> = img.subsample(img.step_for(500_000)).map(|c| [c[0] * gain, c[1] * gain, c[2] * gain]).collect();
                    lum_histogram(&Img::from_vec(1, px.len(), px), 256)
                }
            })
            .clone()
    });
    let ys: Vec<f32> = hc.iter().map(|&c| ((c + 1) as f32).log10()).collect();
    let mx = ys.iter().cloned().fold(1.0, f32::max);
    let (resp, p) = ui.allocate_painter(egui::vec2(ui.available_width(), 60.0), egui::Sense::hover());
    let r = resp.rect;
    p.rect_filled(r, 2.0, Color32::from_gray(30));
    let n = ys.len() as f32;
    for (k, y) in ys.iter().enumerate() {
        let x = r.left() + (k as f32 + 0.5) / n * r.width();
        p.line_segment([Pos2::new(x, r.bottom()), Pos2::new(x, r.bottom() - y / mx * r.height())], Stroke::new(r.width() / n + 0.5, Color32::from_gray(170)));
    }
    if let Some((b, m, w)) = stretch {
        let pts: Vec<Pos2> = (0..=100).map(|t| {
            let x = t as f64 / 100.0;
            let v = mtf(m as f32, ((x - b) / (w - b).max(1e-6)).clamp(0.0, 1.0) as f32);
            Pos2::new(r.left() + x as f32 * r.width(), r.bottom() - v * r.height())
        }).collect();
        p.line(pts, Stroke::new(1.5, Color32::from_rgb(255, 165, 0)));
        for (v, c) in [(b, Color32::from_rgb(0, 191, 255)), (w, Color32::WHITE)] {
            let x = r.left() + v as f32 * r.width();
            p.line_segment([Pos2::new(x, r.top()), Pos2::new(x, r.bottom())], Stroke::new(1.5, c));
        }
    }
}

/// Hooks for the headless window tests (tests/gui.rs).
#[doc(hidden)]
impl StitchTab {
    pub fn t_report(&self) -> Option<&super::JobReport> {
        self.report.as_ref()
    }
    /// Show the preview in a display mode of its own (not "As saved").
    pub fn t_set_display(&mut self, v: crate::finish::ViewStretch) {
        (self.disp_view, self.disp_processed) = (v, false);
    }
    pub fn t_status(&self) -> &str {
        &self.status
    }
    pub fn t_items(&self) -> usize {
        self.items.len()
    }
    pub fn t_offsets(&self) -> Vec<[f64; 2]> {
        self.items.iter().map(|i| i.offset).collect()
    }
    pub fn t_pairs_ok(&self) -> usize {
        self.pairs.iter().filter(|q| q.ok).count()
    }
    pub fn t_run_all(&mut self) {
        self.match_pairs(None, true);
    }
    pub fn t_pair_msgs(&self) -> Vec<String> {
        self.pairs.iter().map(|q| q.msg.clone()).collect()
    }
    /// A preset by name (the Preset menu; `panocli pano --preset`): what it set, or None for an unknown name.
    pub fn cli_preset(&mut self, name: &str) -> Option<&'static str> {
        PRESETS.contains(&name).then(|| self.p.preset(name))
    }
    /// The vignetting by hand: corners this much darker (EV; 0 = off).
    pub fn cli_corners_ev(&mut self, ev: f64) {
        self.p.vignette = crate::stitcher::vignette::with_corner_ev(&self.p.vignette, ev);
        self.request_preview();
    }
    /// The panorama's settings, as the left column sets them.
    /// panocli: even out by itself after matching (see `even_out_now`).
    pub fn cli_auto_even(&mut self, on: bool) {
        self.auto_even = on;
    }
    /// The photos' brightness and colour factors (tests).
    pub fn t_factors(&self) -> Vec<(f64, [f64; 3])> {
        self.items.iter().map(|it| (it.gain, it.colour)).collect()
    }
    pub fn cli_params(&mut self) -> &mut Params {
        &mut self.p
    }
    /// panocli: change the pre-edit of all photos (a project's groups keep
    /// theirs) and pre-edit the photos it changes; false: none changed.
    pub fn cli_pre(&mut self, f: impl FnOnce(&mut PreEdit), hot: Option<bool>) -> bool {
        f(&mut self.pre.all);
        if let Some(h) = hot {
            self.pre.hot = h;
        }
        if self.pre_pending().is_empty() {
            return false;
        }
        self.pre_apply();
        true
    }
    /// The trails of each photo.
    pub fn t_trails_fixed(&self) -> bool {
        self.trails_fixed
    }
    pub fn t_trails(&self) -> Vec<Vec<Trail>> {
        self.items.iter().map(|it| it.trails.as_ref().clone()).collect()
    }
    pub fn t_set_trails(&mut self, i: usize, t: Vec<Trail>) {
        self.set_trails(i, t);
    }
    pub fn t_item_img(&self, i: usize) -> Arc<Img> {
        self.items[i].img.clone()
    }
    pub fn t_hot(&self, i: usize) -> usize {
        self.items[i].hot.len()
    }
    /// How much saving enlarges the photos (see `render::enlargement`).
    pub fn t_enlargement(&mut self) -> Option<(f64, f64)> {
        self.enlargement()
    }
    pub fn t_pre(&mut self) -> &mut PreEdits {
        &mut self.pre
    }
    pub fn t_pre_sel(&mut self, g: Option<usize>) {
        self.pre_sel = g;
    }
    pub fn t_pre_applied(&self) -> Vec<PreEdit> {
        self.items.iter().map(|i| i.pre).collect()
    }
    pub fn t_pre_elevations(&self) -> Option<(Vec<f64>, f64)> {
        self.pre_elevations()
    }
    pub fn t_pre_rows(&mut self) {
        self.pre_rows();
    }
    pub fn t_pre_apply(&mut self) {
        self.pre_apply();
    }
    /// The selected photo is shown with the pre-edit being set.
    pub fn t_pre_previewed(&self) -> bool {
        self.pre_view.as_ref().is_some_and(|v| v.tex.is_some())
    }
    /// (height, width) of image i as loaded.
    pub fn t_item_size(&self, i: usize) -> (usize, usize) {
        (self.items[i].img.h, self.items[i].img.w)
    }
    pub fn t_pre_pending(&self) -> usize {
        self.pre_pending().len()
    }
    pub fn t_item_mean(&self, i: usize) -> [f64; 3] {
        let px = &self.items[i].img.px;
        let mut m = [0.0; 3];
        for p in px {
            for c in 0..3 {
                m[c] += p[c] as f64;
            }
        }
        m.map(|v| v / px.len().max(1) as f64)
    }
    pub fn t_set_tilts(&mut self, on: bool) {
        self.p.tilts = on;
    }
    pub fn t_tilts(&self) -> Vec<[f64; 2]> {
        self.items.iter().map(|it| it.tilt).collect()
    }
    pub fn t_autofill(&self) -> bool {
        self.p.autofill
    }
    pub fn t_set_autofill(&mut self, on: bool) {
        self.p.autofill = on;
    }
    pub fn t_set_out_pct(&mut self, pct: f64) {
        self.p.out_pct = pct;
    }
    pub fn t_set_solve(&mut self, on: bool) {
        self.p.solve = on;
    }
    /// Images found on the star catalogue.
    pub fn t_solved(&self) -> Vec<usize> {
        (0..self.items.len()).filter(|&i| self.items[i].solved.as_ref().and_then(|s| s.found()).is_some()).collect()
    }
    pub fn t_pano_size(&self) -> Option<(usize, usize)> {
        self.pano.as_ref().map(|p| (p.img.w, p.img.h))
    }
    pub fn t_set_blend(&mut self, b: Blend) {
        self.p.blend = b;
        self.request_preview();
    }
    pub fn t_set_projection(&mut self, p: Projection) {
        self.p.proj = p;
        self.uncut_view();
        self.crop = None;
        self.request_preview();
    }
    pub fn t_crop(&mut self) {
        self.auto_crop();
    }
    pub fn t_cropped(&self) -> bool {
        self.crop.is_some()
    }
    pub fn t_undo(&mut self, redo: bool) {
        self.step(redo);
    }
    pub fn t_undo_len(&self) -> (usize, usize) {
        (self.undo.len(), self.redo.len())
    }
    pub fn t_set_corr(&mut self, i: usize, c: Correction) {
        self.items[i].corr = c;
        self.request_preview();
    }
    pub fn t_corr(&self) -> Vec<Correction> {
        self.items.iter().map(|i| i.corr).collect()
    }
    /// The outline of image i in the preview (output coordinates).
    pub fn t_outline(&self, i: usize) -> Vec<Pt> {
        self.pano.as_ref().and_then(|p| p.outlines.get(i).cloned()).unwrap_or_default()
    }
    /// Auto horizon, as the button (the preview follows).
    pub fn t_set_overlays(&mut self, on: bool) {
        self.overlays = on;
    }
    pub fn t_set_sky_grid(&mut self, on: bool) {
        self.sky_grid = on;
    }
    pub fn t_sky_mapping(&self) -> Option<(M3, f64, usize)> {
        self.sky_mapping()
    }
    pub fn t_auto_horizon(&mut self) -> bool {
        let ok = self.auto_horizon();
        if ok {
            self.request_preview();
        }
        ok
    }
    /// Level the horizon through points (output coordinates), as marked by hand.
    /// Centre a point (as a click with ⊙ Centre a point): its direction, for checking.
    pub fn t_centre_at(&mut self, u: f64, v: f64) -> Option<nalgebra::Vector3<f64>> {
        let pv = self.pano.as_ref()?;
        let (proj, f, [y, p, r]) = pv.view;
        let d = horizon::directions(&[[u, v]], proj, f, y, p, r).into_iter().next()?;
        self.centre_at(u, v).then_some(d)
    }
    pub fn t_set_view_grid(&mut self, on: bool) {
        self.view_grid = on;
    }
    /// The preview's projection and focal length (px).
    pub fn t_view(&self) -> Option<(Projection, f64)> {
        self.pano.as_ref().map(|pv| (pv.view.0, pv.view.1))
    }
    /// The screen point of panorama point (u, v), as last drawn.
    pub fn t_to_screen(&self, u: f64, v: f64) -> Option<egui::Pos2> {
        let (r, zoom, c) = self.shown_at?;
        Some(r.center() + (egui::vec2(u as f32, v as f32) - c) * zoom)
    }
    pub fn t_horizon_by_hand(&mut self, pts: &[Pt]) {
        self.horizon_edit = Some(pts.to_vec());
        self.level_by_hand();
    }
    pub fn t_angles(&self) -> (f64, f64, f64) {
        (self.p.yaw, self.p.pitch, self.p.roll)
    }
    pub fn t_set_angles(&mut self, yaw: f64, pitch: f64, roll: f64) {
        (self.p.yaw, self.p.pitch, self.p.roll) = (yaw, pitch, roll);
        self.request_preview();
    }
    /// The preview's box and scale (output coordinates of its pixels).
    pub fn t_preview_box(&self) -> Option<((f64, f64, f64, f64), f64)> {
        self.pano.as_ref().map(|p| (p.box_, p.scale))
    }
    pub fn t_set_lens_fit(&mut self, fit: LensFit, own: bool) {
        (self.p.lens_fit, self.p.lens_own) = (fit, own);
        let note = self.relayout_now();
        self.status = format!("{}{note}", self.lens_summary());
    }
    /// Typical pair error after the refinement (px).
    pub fn t_typical(&self) -> Option<f64> {
        self.layout.as_ref().and_then(|l| l.typical)
    }
    pub fn t_lenses(&self) -> Vec<Lens> {
        self.lenses()
    }
    pub fn t_nudge(&mut self, sel: usize, dx: f64) {
        self.sel = sel;
        self.nudge(dx, 0.0);
    }
    pub fn t_auto_vignetting(&mut self) {
        self.auto_vignetting();
    }
    pub fn t_vignette(&self) -> [f64; 3] {
        self.p.vignette
    }
    pub fn t_save(&mut self, path: &str) {
        self.save_full(path.to_string());
    }
    /// “Save & post-process”, the file chosen.
    pub fn t_save_post(&mut self, path: &str) {
        self.post_after = true;
        self.save_full(path.to_string());
    }
    /// The file the last save wrote, if it succeeded.
    pub fn t_last_saved(&self) -> Option<&str> {
        self.last_pano.as_deref()
    }
    pub fn t_zoom(&mut self, k: f32) {
        super::zoom_by(&mut self.vstate, k);
    }
    pub fn t_preview_px(&mut self, px: usize) {
        self.p.prev_px = px;
        self.request_preview();
    }
    pub fn t_detail_pending(&self) -> bool {
        self.detail_req.is_some() || self.detail_busy
    }
    pub fn t_detail(&self) -> bool {
        self.detail.is_some()
    }
    pub fn t_auto_format(&self) -> &'static str {
        self.auto_format()
    }
    pub fn t_ref(&self) -> Option<usize> {
        self.layout.as_ref().map(|l| l.ref_)
    }
}

#[doc(hidden)]
impl StitchTab {
    pub fn t_select(&mut self, sel: usize, also: &[usize]) {
        self.sel = sel;
        self.selected = std::iter::once(sel).chain(also.iter().copied()).collect();
    }
    pub fn t_move(&mut self, d: i64) {
        self.move_selected(d);
    }
    pub fn t_remove(&mut self) {
        self.remove_selected();
    }
    pub fn t_names(&self) -> Vec<String> {
        self.items.iter().map(|i| basename(&i.path)).collect()
    }
}

#[doc(hidden)]
impl StitchTab {
    pub fn t_detect(&mut self) {
        self.detect_only();
    }
    pub fn t_keypoints(&self) -> Vec<usize> {
        self.items.iter().map(|i| i.feats.as_ref().map(|f| f.pts.len()).unwrap_or(0)).collect()
    }
    pub fn t_preview(&self) -> Option<&Img> {
        self.pano.as_ref().map(|p| &p.img)
    }
    /// Images whose outline in the preview contains preview pixel (x, y).
    pub fn t_images_at(&self, x: f64, y: f64) -> Vec<usize> {
        let Some(pv) = &self.pano else { return vec![] };
        let (u, v) = (x / pv.scale + pv.box_.0, y / pv.scale + pv.box_.2);
        pv.outlines.iter().enumerate().filter(|(_, o)| {
            let o: Vec<&Pt> = o.iter().filter(|p| p[0].is_finite() && p[1].is_finite()).collect();
            let mut inside = false;
            for k in 0..o.len() {
                let (a, b) = (o[k], o[(k + 1) % o.len()]);
                if (a[1] > v) != (b[1] > v) && u < a[0] + (v - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                    inside = !inside;
                }
            }
            inside
        }).map(|(i, _)| i).collect()
    }
    /// Accepted pairs: (i, j, by stars).
    /// Control points on images `i` (left) and `j` (right), used as with ✔ Use the points.
    pub fn t_control_points(&mut self, i: usize, j: usize, pts: &[(Pt, Pt)]) {
        let mut cp = self.cp_for(i, j, false);
        cp.pts = pts.to_vec();
        self.cp = Some(cp);
        self.cp_apply();
    }
    pub fn t_set_model(&mut self, m: Model) {
        self.p.model = m;
    }
    /// Pairs placed by hand: (i, j, accepted, points).
    pub fn t_manual_pairs(&self) -> Vec<(usize, usize, bool, usize)> {
        self.pairs.iter().filter(|q| q.manual).map(|q| (q.i, q.j, q.ok, q.p1.len())).collect()
    }
    pub fn t_paint_mask(&mut self, i: usize, dabs: &[MaskDab]) {
        Arc::make_mut(&mut self.items[i].mask).extend_from_slice(dabs);
        self.request_preview();
    }
    pub fn t_masks(&self) -> Vec<Vec<MaskDab>> {
        self.items.iter().map(|it| it.mask.to_vec()).collect()
    }
    pub fn t_links(&self) -> Vec<(usize, usize, bool)> {
        self.pairs.iter().filter(|q| q.ok).map(|q| (q.i, q.j, q.stars)).collect()
    }
    /// Images not linked to the reference image.
    pub fn t_unlinked(&self) -> Vec<usize> {
        self.unlinked()
    }
    /// The images in the control-point editor (left, right), while it is open.
    pub fn t_cp_images(&self) -> Option<(usize, usize)> {
        self.cp.as_ref().map(|c| (c.i, c.j))
    }
    /// The open control-point editor: its points (left, right) and how many wait for a partner.
    pub fn t_cp_points(&self) -> Option<(Vec<(Pt, Pt)>, usize)> {
        self.cp.as_ref().map(|c| (c.pts.clone(), c.waiting.len()))
    }
    /// Every matched pair: (i, j, accepted, matches, inliers, message).
    pub fn t_pair_results(&self) -> Vec<(usize, usize, bool, usize, usize, String)> {
        self.pairs.iter().map(|q| (q.i, q.j, q.ok, q.p1.len(), q.inl.len(), q.msg.clone())).collect()
    }
    /// The matched points of pair `k`: (left, right, which are inliers).
    pub fn t_pair_points(&self, k: usize) -> (Vec<Pt>, Vec<Pt>, Vec<usize>) {
        let q = &self.pairs[k];
        (q.p1.to_vec(), q.p2.to_vec(), q.inl.to_vec())
    }
    /// Where each image points: (yaw, elevation) in degrees, relative to the reference image.
    pub fn t_directions(&self) -> Vec<(f64, f64)> {
        let Some(l) = &self.layout else { return vec![] };
        let kr = inv(&kmat(l.f, center(&self.items[l.ref_].img)));
        self.items.iter().enumerate().map(|(i, it)| {
            let c = center(&it.img);
            let d = kr * l.g[i] * nalgebra::Vector3::new(c[0], c[1], 1.0);
            let d = d / d.norm() * d[2].signum();
            (d[0].atan2(d[2]).to_degrees(), (-d[1]).asin().to_degrees())
        }).collect()
    }
    pub fn t_sky_rate(&self) -> Option<f64> {
        self.layout.as_ref().and_then(|l| l.sky_rate)
    }
}

// ---------------- pre-edits ----------------

impl StitchTab {
    /// The pre-edit being set: of the chosen group, or of all photos.
    fn pre_edit_mut(&mut self) -> &mut PreEdit {
        match self.pre_sel.and_then(|g| self.pre.groups.get_mut(g)) {
            Some(g) => &mut g.edit,
            None => &mut self.pre.all,
        }
    }

    /// Photos whose pre-edit changed since it was applied.
    fn pre_pending(&self) -> Vec<usize> {
        (0..self.items.len()).filter(|&i| self.items[i].pre != self.pre.of(&self.items[i].path)).collect()
    }

    /// Hot pixels of each sensor position, from all photos.
    fn hot_maps(&self) -> HashMap<SensorKey, Arc<Vec<u32>>> {
        let all: Vec<(SensorKey, Arc<Vec<HotCand>>)> = self.items.iter().map(|it| (it.sensor, it.hot_cands.clone())).collect();
        crate::stitcher::pre::hot_maps(&all)
    }

    /// Switch trails of photo `i` on or off, add or delete them: the photo is
    /// painted over again (also in the undo steps, which share it).
    pub fn set_trails(&mut self, i: usize, new: Vec<Trail>) {
        self.set_trails_many(vec![(i, new)]);
    }

    /// `set_trails` for several photos, painted at the same time (opening a
    /// project, Find trails: one after the other held up the window).
    fn set_trails_many(&mut self, todo: Vec<(usize, Vec<Trail>)>) {
        let todo: Vec<(usize, Vec<Trail>)> = todo.into_iter().filter(|(i, new)| self.items.get(*i).is_some_and(|it| *it.trails != *new)).collect();
        let items = &self.items;
        let done: Vec<_> = todo
            .into_par_iter()
            .map(|(i, new)| {
                let it = &items[i];
                let mut img = it.img.as_ref().clone();
                for p in it.trail_px.iter().rev() {
                    trails::restore(&mut img, p);
                }
                let px: Vec<trails::Patch> = new.iter().filter(|t| t.on).map(|t| trails::inpaint(&mut img, t, 1.0)).collect();
                let img = Arc::new(img);
                let (disp, f) = disp_of(&img);
                (it.path.clone(), img, disp, f, Arc::new(new), Arc::new(px))
            })
            .collect();
        for (path, img, disp, f, new, px) in done {
            // What was measured on it stays: a thin line changes the features,
            // stars and sky of a photo too little to match it again.
            let fix = |it: &mut Item| {
                if it.path == path {
                    (it.img, it.disp, it.f, it.trails, it.trail_px) = (img.clone(), disp.clone(), f, new.clone(), px.clone());
                }
            };
            self.items.iter_mut().for_each(fix);
            for s in self.undo.iter_mut().chain(self.redo.iter_mut()).map(|u| &mut u.0).chain(self.committed.as_mut().map(|c| &mut c.1)) {
                s.items.iter_mut().for_each(fix);
            }
            self.committed = None;
        }
    }

    /// The photos of the group being edited (all photos: those in no group).
    fn pre_members(&self) -> Vec<usize> {
        (0..self.items.len()).filter(|&i| self.pre.group_of(&self.items[i].path) == self.pre_sel).collect()
    }

    /// Read the photos whose pre-edit changed again, and pre-edit them.
    fn pre_apply(&mut self) {
        let maps = if self.pre.hot { self.hot_maps() } else { HashMap::new() };
        // The photo in memory with its pre-edit, its trails' patches: changed
        // without reading the file again where that gives the same (see `pre::reedit`).
        type InMem = std::sync::Mutex<Option<(Arc<Img>, PreEdit, Arc<Vec<trails::Patch>>)>>;
        let todo: Vec<(usize, String, PreEdit, f64, LoadOptions, Arc<Vec<u32>>, Arc<Vec<Trail>>, InMem)> = self
            .pre_pending()
            .into_iter()
            .map(|i| {
                let it = &self.items[i];
                let hot = maps.get(&it.sensor).cloned().unwrap_or_default();
                let new = self.pre.of(&it.path);
                let inmem = (it.pre.hot == new.hot && (!new.hot || *it.hot == *hot)).then(|| (it.img.clone(), it.pre, it.trail_px.clone()));
                // Memory to decode it (as when loading); in memory: a copy.
                let per_px = if inmem.is_some() { 24.0 / (it.native * it.native) } else if io::is_raw(&it.path) { 48.0 } else { 20.0 };
                (i, it.path.clone(), new, per_px * (it.img.w * it.img.h) as f64 * it.native * it.native, it.load_options(self.p.decoder, false), hot, it.trails.clone(), std::sync::Mutex::new(inmem))
            })
            .collect();
        if todo.is_empty() {
            self.status = tr("The photos already have these pre-edits.").into();
            return;
        }
        let n = todo.len();
        self.spawn(&crate::trf!("Pre-editing {} photo(s)…", n), move |tx| {
            let done = AtomicUsize::new(0);
            // Each is sent as soon as it is done, and taken out of the list here:
            // its old version is freed at once.
            let res = crate::sys::map_in_memory(&todo, |t| t.3, |(i, p, pre, _, opt, hot, tr_, inmem)| {
                let inmem = inmem.lock().unwrap_or_else(|e| e.into_inner()).take();
                let again = inmem.as_ref().and_then(|(img, old, patches)| {
                    let mut base = img.as_ref().clone();
                    for q in patches.iter().rev() {
                        trails::restore(&mut base, q);
                    }
                    crate::stitcher::pre::reedit(&base, old, pre, io::is_astro(p))
                });
                drop(inmem);
                let r = again.map(Ok).unwrap_or_else(|| io::load_any(p, opt).map(|img| {
                    let w = img.w;
                    crate::stitcher::pre::develop(img, pre, hot, w, 1.0, io::is_astro(p))
                })).map(|img| {
                    let mut img = img;
                    let px: Vec<trails::Patch> = tr_.iter().filter(|t| t.on).map(|t| trails::inpaint(&mut img, t, 1.0)).collect();
                    let img = Arc::new(img);
                    let (disp, f) = disp_of(&img);
                    let _ = tx.send(Msg::PreApplied(*i, p.clone(), img, disp, f, *pre, hot.clone(), Arc::new(px)));
                });
                let k = done.fetch_add(1, Relaxed) + 1;
                let _ = tx.send(Msg::Status(crate::trf!("Pre-editing {}/{}: {}", k, n, basename(p))));
                r.err().map(|e| format!("{}: {e}", basename(p)))
            });
            let failed: Vec<String> = res.into_iter().flatten().collect();
            Ok(Msg::PreDone(n - failed.len(), failed))
        });
    }

    /// A photo pre-edited again: it replaces the old one everywhere (also in
    /// the undo steps, so that the old one is freed). What was measured on it
    /// is found again; its brightness and gradient corrections start afresh
    /// where the pre-edit changes them.
    #[allow(clippy::too_many_arguments)]
    fn pre_replace(&mut self, i: usize, path: &str, img: Arc<Img>, disp: Arc<Img>, f: f64, pre: PreEdit, hot: Arc<Vec<u32>>, px: Arc<Vec<trails::Patch>>) {
        let fix = |it: &mut Item| {
            if it.path != path {
                return;
            }
            let old = it.pre;
            // Exposure and white balance only: the features stay (they are found
            // on the image stretched to its own range, so a brighter or warmer
            // photo gives nearly the same), and so do its stars and sky.
            let same_pixels = old.hot == pre.hot && *it.hot == *hot;
            (it.img, it.disp, it.f, it.pre, it.hot, it.trail_px) = (img.clone(), disp.clone(), f, pre, hot.clone(), px.clone());
            if !same_pixels {
                (it.feats, it.featkey, it.stars, it.sky_map) = (None, None, None, None);
            }
            if (old.ev, old.temperature, old.tint) != (pre.ev, pre.temperature, pre.tint) {
                (it.gain, it.colour) = (1.0, [1.0; 3]);
            }
        };
        if let Some(it) = self.items.get_mut(i) {
            fix(it);
        }
        for s in self.undo.iter_mut().chain(self.redo.iter_mut()).map(|u| &mut u.0).chain(self.committed.as_mut().map(|c| &mut c.1)) {
            s.items.iter_mut().for_each(fix);
        }
        self.committed = None;
        if self.pre_view.as_ref().is_some_and(|v| v.path == path) {
            self.pre_view = None;
        }
    }

    /// Where each photo points above the panorama's horizon (degrees; NaN:
    /// not placed), and the gap that separates two rows.
    fn pre_elevations(&self) -> Option<(Vec<f64>, f64)> {
        let (f, c, g, vis, _) = self.geometry()?;
        let kr = inv(&kmat(f, c));
        let elev = |i: usize, y: f64| {
            let it = &self.items[i];
            let d = kr * g[i] * nalgebra::Vector3::new(it.img.w as f64 / 2.0, y, 1.0);
            (-d[1] / d.norm()).clamp(-1.0, 1.0).asin().to_degrees()
        };
        let mut el = vec![f64::NAN; self.items.len()];
        let mut fov = Vec::new();
        for &i in &vis {
            el[i] = elev(i, self.items[i].img.h as f64 / 2.0);
            fov.push((elev(i, 0.0) - elev(i, self.items[i].img.h as f64)).abs());
        }
        fov.sort_by(f64::total_cmp);
        // Rows overlap a lot in a night panorama (the Konice set: rows 20° apart,
        // photos 61° tall), and a row not quite level spreads over several
        // degrees, but its photos then follow each other closely.
        let gap = fov.get(fov.len() / 2).map(|v| 0.1 * v).unwrap_or(5.0).max(2.0);
        Some((el, gap))
    }

    /// Groups by the rows of the panorama (from where the photos point).
    fn pre_rows(&mut self) {
        let Some((el, gap)) = self.pre_elevations() else {
            self.status = tr("Match the images first: the rows are found from where the photos point.").into();
            return;
        };
        let rows = crate::stitcher::pre::rows_by_elevation(&el, gap);
        if rows.len() < 2 {
            self.status = tr("The photos are in one row: edit them as All photos.").into();
            return;
        }
        // Rows replace the groups; each starts from the pre-edit of all photos.
        self.pre.groups = rows
            .iter()
            .enumerate()
            .map(|(k, r)| {
                let mean = r.iter().map(|&i| el[i]).sum::<f64>() / r.len() as f64;
                PreGroup { name: crate::trf!("Row {} ({}°)", k + 1, format!("{mean:.0}")), edit: self.pre.all, paths: r.iter().map(|&i| self.items[i].path.clone()).collect() }
            })
            .collect();
        self.pre_sel = Some(0);
        self.status = crate::trf!("{} rows, from the top. Choose a row to edit its photos.", rows.len());
    }

    /// The "Pre-edit photos" section.
    fn pre_section(&mut self, ui: &mut egui::Ui) {
        let head = egui::CollapsingHeader::new(egui::RichText::new(tr("Pre-edit photos")).strong()).id_salt("pre_edit").default_open(false);
        let r = sections::show(ui, Sec::PreEdit, head, |ui| {
            ui.label(egui::RichText::new(tr("Corrections of the photos before stitching, as in a raw converter: dim or uneven frames match and blend better. Set them for all photos or for a group (e.g. a row), then Apply.")).weak().size(12.5));
            // Groups: not in Simple (unless the project has some: their edits must stay reachable).
            let groups_ui = !self.show.simple || !self.pre.groups.is_empty();
            if groups_ui {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr("Edit"));
                let name = |s: &Self, g: Option<usize>| -> String {
                    let n = (0..s.items.len()).filter(|&i| s.pre.group_of(&s.items[i].path) == g).count();
                    match g.and_then(|g| s.pre.groups.get(g)) {
                        Some(gr) => format!("{} ({n})", gr.name),
                        None => format!("{} ({n})", if s.pre.groups.is_empty() { tr("All photos") } else { tr("Other photos") }),
                    }
                };
                let names: Vec<String> = std::iter::once(None).chain((0..self.pre.groups.len()).map(Some)).map(|g| name(self, g)).collect();
                let mut cur = self.pre_sel;
                egui::ComboBox::from_id_salt("pre_group").selected_text(names[cur.map(|g| g + 1).unwrap_or(0)].clone()).width(170.0).show_ui(ui, |ui| {
                    for (k, n) in names.iter().enumerate() {
                        ui.selectable_value(&mut cur, k.checked_sub(1), n);
                    }
                });
                if cur != self.pre_sel {
                    self.pre_sel = cur;
                }
                if ui.button(tr("Select its photos")).clicked() {
                    let m = self.pre_members();
                    if let Some(&first) = m.first() {
                        self.selected = m.into_iter().collect();
                        self.sel = first;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("✚ Group from selection")).on_hover_text(tr("A new group of the photos selected in the list (Ctrl- or Shift-click to select several)")).clicked() && !self.items.is_empty() {
                    let paths: Vec<String> = self.targets().into_iter().map(|i| self.items[i].path.clone()).collect();
                    let edit = *self.pre_edit_mut();
                    let k = (1..).find(|k| !self.pre.groups.iter().any(|g| g.name == crate::trf!("Group {}", k))).unwrap_or(1);
                    self.pre.groups.push(PreGroup { name: crate::trf!("Group {}", k), edit, paths: vec![] });
                    let g = self.pre.groups.len() - 1;
                    self.pre.assign(&paths, Some(g));
                    self.pre.groups.retain(|gr| !gr.paths.is_empty());
                    self.pre_sel = Some(self.pre.groups.len() - 1);
                }
                if ui.button(tr("Groups by rows")).on_hover_text(tr("A group for each row of the panorama, found from where the matched photos point")).clicked() {
                    self.pre_rows();
                }
                if let Some(g) = self.pre_sel {
                    if ui.button(tr("Delete group")).on_hover_text(tr("Its photos go back to the others")).clicked() {
                        self.pre.groups.remove(g);
                        self.pre_sel = None;
                    }
                }
            });
            }
            let e = self.pre_edit_mut();
            egui::Grid::new("pre_light").num_columns(2).show(ui, |ui| {
                slider(ui, tr("Exposure (EV)"), &mut e.ev, -3.0..=3.0, 0.05, 0.0);
            });
            let mut fp = crate::finish::FinishParams { temperature: e.temperature, tint: e.tint, ..Default::default() };
            super::finish::temperature_controls(ui, &mut fp, "pre_temp");
            (e.temperature, e.tint) = (fp.temperature, fp.tint);
            if self.show.night || self.pre.hot {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut self.pre.hot, tr("Take out hot pixels")).on_hover_text(tr("Pixels of the sensor that are always bright (long exposures): found where the same pixel sticks out in at least half of the photos, which the stars do not (the camera turns between them). For all photos."));
                    let n = self.items.iter().filter(|it| it.pre.hot).map(|it| it.hot.len()).max().unwrap_or(0);
                    if n > 0 {
                        ui.weak(crate::trf!("{} found", n));
                    }
                });
            }
            let pending = self.pre_pending().len();
            ui.horizontal_wrapped(|ui| {
                let b = ui.add_enabled(pending > 0, egui::Button::new(egui::RichText::new(crate::trf!("Apply to {} photo(s)", pending)).strong()));
                if b.on_hover_text(tr("Pre-edits the photos (read again only where needed, e.g. for hot pixels). Where the exposure or white balance changes, their brightness correction starts afresh: click ◌ Vignetting again if you used it.")).clicked() {
                    self.pre_apply();
                }
                if ui.button(tr("Reset")).clicked() {
                    *self.pre_edit_mut() = PreEdit::default();
                }
            });
            if pending > 0 && self.items.get(self.sel).is_some_and(|it| it.pre != self.pre.of(&it.path)) {
                ui.label(egui::RichText::new(tr("The selected photo shows the pre-edit (screen size).")).weak().size(12.0));
            }
        });
        self.pre_open = r.is_some_and(|r| r.body_returned.is_some());
        if !self.pre_open {
            self.pre_view = None;
        }
    }

    /// Look for trails in all photos, in the background.
    pub fn find_trails(&mut self) {
        let imgs: Vec<(String, Arc<Img>)> = self.items.iter().map(|it| (it.path.clone(), it.img.clone())).collect();
        let n = imgs.len();
        if n == 0 {
            return;
        }
        self.spawn(&crate::trf!("Looking for trails in {} photo(s)…", n), move |tx| {
            let done = AtomicUsize::new(0);
            let found: Vec<(String, Vec<Trail>)> = imgs
                .par_iter()
                .map(|(p, img)| {
                    let t = trails::find(img);
                    let k = done.fetch_add(1, Relaxed) + 1;
                    let _ = tx.send(Msg::Status(crate::trf!("Looking for trails {}/{}: {}", k, n, basename(p))));
                    (p.clone(), t)
                })
                .filter(|(_, t)| !t.is_empty())
                .collect();
            Ok(Msg::TrailsFound(found, n))
        });
    }

    /// The "Satellite and aircraft trails" section (Night mode).
    fn trails_section(&mut self, ui: &mut egui::Ui) {
        let head = egui::CollapsingHeader::new(egui::RichText::new(tr("Satellite and aircraft trails")).strong()).id_salt("trails").default_open(false);
        let r = sections::show(ui, Sec::Trails, head, |ui| {
            ui.label(egui::RichText::new(tr("Trails are painted over with the sky beside them; where another photo shows the same place, the panorama takes it from there. Switch off what is not a trail.")).weak().size(12.5));
            if self.busy {
                // The photos may be replaced meanwhile (pre-edits).
                ui.disable();
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Find trails")).on_hover_text(tr("Looks for straight lines brighter than the sky in every photo (a few tenths of a second each)")).clicked() {
                    self.find_trails();
                }
                let b = ui.selectable_label(self.trail_draw, tr("✎ Draw a trail"));
                if b.on_hover_text(tr("Drag along a trail the search missed, on the selected photo in the Image view")).clicked() {
                    self.trail_draw = !self.trail_draw;
                    if self.trail_draw {
                        self.view = ViewKind::Image;
                    }
                }
            });
            if self.trail_draw {
                egui::Grid::new("trail_w").num_columns(2).show(ui, |ui| {
                    slider(ui, tr("Width (px)"), &mut self.trail_width, 2.0..=60.0, 0.5, 8.0);
                });
            }
            let total: usize = self.items.iter().map(|it| it.trails.len()).sum();
            if total == 0 {
                ui.weak(tr("No trails yet."));
                return;
            }
            ui.horizontal(|ui| {
                for (label, on) in [(tr("All on"), true), (tr("All off"), false)] {
                    if ui.button(label).clicked() {
                        for i in 0..self.items.len() {
                            let mut v = self.items[i].trails.as_ref().clone();
                            v.iter_mut().for_each(|t| t.on = on);
                            self.set_trails(i, v);
                        }
                        if self.pano.is_some() {
                            self.request_preview();
                        }
                    }
                }
                // The photo as it goes into the panorama: no marks over it.
                ui.toggle_value(&mut self.trails_fixed, tr("View fixed"))
                    .on_hover_text(tr("Show the selected photo with the trails that are on painted over, without the marks."));
            });
            let mut change: Option<(usize, Vec<Trail>)> = None;
            egui::ScrollArea::vertical().id_salt("trail_list").max_height(220.0).show(ui, |ui| {
                for (i, it) in self.items.iter().enumerate() {
                    for (k, t) in it.trails.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let mut on = t.on;
                            if ui.checkbox(&mut on, "").changed() {
                                let mut v = it.trails.as_ref().clone();
                                v[k].on = on;
                                change = Some((i, v));
                            }
                            let what = if t.manual { tr("drawn") } else { tr("found") };
                            let text = format!("{} · {} · {} px, {}", i + 1, basename(&it.path), t.length().round(), what);
                            if ui.selectable_label(self.sel == i, text).on_hover_text(tr("Show this photo")).clicked() {
                                self.sel = i;
                                self.selected = [i].into_iter().collect();
                                self.view = ViewKind::Image;
                            }
                            if ui.small_button("✖").on_hover_text(tr("Delete this trail")).clicked() {
                                let mut v = it.trails.as_ref().clone();
                                v.remove(k);
                                change = Some((i, v));
                            }
                        });
                    }
                }
            });
            if let Some((i, v)) = change {
                self.set_trails(i, v);
                if self.pano.is_some() {
                    self.request_preview();
                }
            }
        });
        self.trails_open = r.is_some_and(|r| r.body_returned.is_some());
        if !self.trails_open {
            self.trail_draw = false;
        }
    }

    /// The selected photo with the pre-edit being set, for the view (None:
    /// as loaded). Its original is read, and the pre-edit worked out, in the
    /// background.
    fn pre_tex(&mut self, ctx: &egui::Context, i: usize) -> Option<egui::TextureHandle> {
        if !self.pre_open {
            return None;
        }
        let it = self.items.get(i)?;
        let want = self.pre.of(&it.path);
        if want == it.pre {
            return None;
        }
        let path = it.path.clone();
        let size = (it.disp.h, it.disp.w);
        if self.pre_view.as_ref().is_none_or(|v| v.path != path) {
            self.pre_view = Some(PreView { path: path.clone(), orig: None, requested: false, computing: None, tex: None, img: None });
        }
        let loads = self.pre_loads.clone();
        if self.pre_view.as_ref().is_some_and(|v| !v.requested) && loads.load(Relaxed) == 0 {
            if let Some(v) = self.pre_view.as_mut() {
                v.requested = true;
            }
            let opt = self.items[i].load_options(self.p.decoder, false);
            let tx = self.tx.clone();
            let p = path.clone();
            loads.fetch_add(1, Relaxed);
            crate::sys::background(move || {
                if let Ok(img) = io::load_any(&p, &opt) {
                    let small = if (img.h, img.w) == size { img } else { crate::image::resize_exact(&img, size.0, size.1) };
                    let _ = tx.send(Msg::PreOrig(p, Arc::new(small)));
                }
                loads.fetch_sub(1, Relaxed);
            });
        }
        let key = want.key();
        let look = self.p.ev.to_bits() ^ self.p.black.to_bits().rotate_left(7) ^ self.p.mid.to_bits().rotate_left(13) ^ self.p.white.to_bits().rotate_left(19) ^ self.disp_key().rotate_left(29);
        let v = self.pre_view.as_mut()?;
        if let Some(orig) = v.orig.clone() {
            if v.img.as_ref().is_none_or(|(k, _)| *k != key) && v.computing.is_none() {
                v.computing = Some(key);
                let tx = self.tx.clone();
                let p = path.clone();
                crate::sys::background(move || {
                    let out = want.apply(&orig, io::is_astro(&p));
                    let _ = tx.send(Msg::PreShown(p, key, Arc::new(out)));
                });
            }
        }
        if v.computing.is_some() || (v.orig.is_none() && (!v.requested || self.pre_loads.load(Relaxed) > 0)) {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        let (k, img) = v.img.clone()?;
        if let Some((tk, t)) = &v.tex {
            if *tk == (k, look) {
                return Some(t.clone());
            }
        }
        let t = texture(ctx, "pre_view", &self.shown_img(&img, 2f64.powf(self.p.ev), None));
        if let Some(v) = self.pre_view.as_mut() {
            v.tex = Some(((k, look), t.clone()));
        }
        Some(t)
    }
}

/// A plain grid of thin lines over the view (not bent by the projection),
/// crossing at its centre: something straight to judge the horizon against.
fn draw_view_grid(p: &egui::Painter, rect: egui::Rect) {
    let step = (rect.width().min(rect.height()) / 8.0).max(24.0);
    let col = Color32::from_rgba_unmultiplied(255, 255, 255, 70);
    let shade = Color32::from_rgba_unmultiplied(0, 0, 0, 60);
    let c = rect.center();
    let mut lines = Vec::new();
    let mut k = 0.0;
    while c.x + k <= rect.right() {
        lines.push([Pos2::new(c.x + k, rect.top()), Pos2::new(c.x + k, rect.bottom())]);
        if k > 0.0 {
            lines.push([Pos2::new(c.x - k, rect.top()), Pos2::new(c.x - k, rect.bottom())]);
        }
        k += step;
    }
    k = 0.0;
    while c.y + k <= rect.bottom() {
        lines.push([Pos2::new(rect.left(), c.y + k), Pos2::new(rect.right(), c.y + k)]);
        if k > 0.0 {
            lines.push([Pos2::new(rect.left(), c.y - k), Pos2::new(rect.right(), c.y - k)]);
        }
        k += step;
    }
    for l in &lines {
        // A dark line under a light one: visible on bright and dark skies.
        p.line_segment([l[0] + egui::vec2(1.0, 1.0), l[1] + egui::vec2(1.0, 1.0)], Stroke::new(1.0, shade));
        p.line_segment(*l, Stroke::new(1.0, col));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn image_numbers_in_a_message() {
        let r = super::ranges;
        assert_eq!(r(&[44, 45, 46, 47, 48, 49, 50]), "45–51");
        assert_eq!(r(&[2, 6, 7, 11, 12, 13]), "3, 7, 8, 12–14");
        assert_eq!(r(&[]), "");
    }
}
