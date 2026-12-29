//! Time-lapse videos from a sequence of frames. Every frame is cut to the
//! video's shape (16:9, a slow zoom, a slider-like move across the frame),
//! scaled, evened out in brightness (deflicker) and given the look: the
//! Post-processing settings, a look for the whole frame, and looks for the sky
//! and the foreground through a painted mask.
//!
//! Numbered images and animated GIF are written here; MP4 and WebM go through
//! ffmpeg (found on the PATH, next to the program, or in PANOSTITCH_FFMPEG).

pub mod proxy;
pub mod temporal;

use crate::finish::{self, FinishParams, Local, Measured};
use crate::image::{crop_resize, luminance, resize, Gray, Img};
use crate::io::{self, basename};
use crate::stacker::{linear_to_srgb, srgb_to_linear};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Which way a slider move goes: the direction the view travels across the frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Pan {
    LeftToRight,
    RightToLeft,
    Up,
    Down,
}

impl Pan {
    pub const ALL: [Pan; 4] = [Pan::LeftToRight, Pan::RightToLeft, Pan::Up, Pan::Down];
    pub fn name(self) -> &'static str {
        match self {
            Pan::LeftToRight => "Left → right",
            Pan::RightToLeft => "Right → left",
            Pan::Up => "Up",
            Pan::Down => "Down",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Format {
    Mp4,
    WebM,
    Gif,
    Sequence,
}

impl Format {
    pub const ALL: [Format; 4] = [Format::Mp4, Format::WebM, Format::Gif, Format::Sequence];
    pub fn name(self) -> &'static str {
        match self {
            Format::Mp4 => "MP4 video (H.264)",
            Format::WebM => "WebM video (VP9)",
            Format::Gif => "Animated GIF",
            Format::Sequence => "Numbered images (TIFF / PNG / JPEG)",
        }
    }
    pub fn ext(self) -> &'static str {
        match self {
            Format::Mp4 => "mp4",
            Format::WebM => "webm",
            Format::Gif => "gif",
            Format::Sequence => "tif",
        }
    }
    /// Made by ffmpeg.
    pub fn needs_ffmpeg(self) -> bool {
        matches!(self, Format::Mp4 | Format::WebM)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Resolution {
    Frames,
    Uhd,
    Qhd,
    FullHd,
    Hd,
}

impl Resolution {
    pub const ALL: [Resolution; 5] = [Resolution::Frames, Resolution::Uhd, Resolution::Qhd, Resolution::FullHd, Resolution::Hd];
    pub fn name(self) -> &'static str {
        match self {
            Resolution::Frames => "As the frames",
            Resolution::Uhd => "4K UHD (3840 × 2160)",
            Resolution::Qhd => "1440p (2560 × 1440)",
            Resolution::FullHd => "1080p (1920 × 1080)",
            Resolution::Hd => "720p (1280 × 720)",
        }
    }
    /// The largest video (w, h) for a landscape frame; None = the frames' size.
    pub fn limit(self) -> Option<(usize, usize)> {
        match self {
            Resolution::Frames => None,
            Resolution::Uhd => Some((3840, 2160)),
            Resolution::Qhd => Some((2560, 1440)),
            Resolution::FullHd => Some((1920, 1080)),
            Resolution::Hd => Some((1280, 720)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Deflicker {
    Off,
    Light,
    Strong,
}

/// The shape of the video: the frame cut to this aspect ratio.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Aspect {
    /// The frames' own shape, uncut.
    Frame,
    /// 16:9, 3:2 and 4:3 follow the frames' orientation (portrait frames make a portrait video).
    Wide,
    Photo,
    Classic,
    /// 1:1, e.g. the whole circle of an all-sky fisheye.
    Square,
    /// 9:16 upright (phones), whatever the frames' orientation.
    Vertical,
}

impl Aspect {
    pub const ALL: [Aspect; 6] = [Aspect::Frame, Aspect::Wide, Aspect::Photo, Aspect::Classic, Aspect::Square, Aspect::Vertical];
    pub fn name(self) -> &'static str {
        match self {
            Aspect::Frame => "As the frames",
            Aspect::Wide => "16:9 widescreen",
            Aspect::Photo => "3:2 (camera)",
            Aspect::Classic => "4:3",
            Aspect::Square => "1:1 square (all-sky)",
            Aspect::Vertical => "9:16 vertical (phones)",
        }
    }
    /// Width / height of the video for frames of `w × h`, or None to keep the frames' shape.
    pub fn ratio(self, w: f64, h: f64) -> Option<f64> {
        let turn = |r: f64| if w >= h { r } else { 1.0 / r };
        match self {
            Aspect::Frame => None,
            Aspect::Wide => Some(turn(16.0 / 9.0)),
            Aspect::Photo => Some(turn(1.5)),
            Aspect::Classic => Some(turn(4.0 / 3.0)),
            Aspect::Square => Some(1.0),
            Aspect::Vertical => Some(9.0 / 16.0),
        }
    }
}

/// Everything a video is made from.
#[derive(Clone, Debug)]
pub struct Settings {
    pub frames: Vec<String>,
    /// Frames left out of the video (still listed): the start and end cut off, a
    /// person walking through. The rest closes up.
    pub skip: std::collections::BTreeSet<String>,
    /// How camera RAW frames are decoded. Built-in by default: fast, and the
    /// same for every frame. RawTherapee applies its .pp3 edits but takes
    /// about ten times as long per frame.
    pub decoder: io::RawDecoder,
    pub deflicker: Deflicker,
    /// Deflicker: brightness is evened out over this many neighbouring frames (Strong: three times as many).
    pub deflicker_window: u32,
    /// Deflicker each colour on its own (evens out colour changes too).
    pub deflicker_colour: bool,
    /// Deflicker region by region (a coarse grid), evening out large-scale changes
    /// across the frame; otherwise the whole frame alike.
    pub deflicker_regions: bool,
    /// The Post-processing settings, applied first (turning and cropping left out).
    pub base: Option<FinishParams>,
    /// The look for the whole frame.
    pub look: FinishParams,
    /// Sky and foreground looks with their mask (on the whole frame).
    pub local: Local,
    /// Clean-up with the neighbouring frames: hot pixels, trails, sky and foreground noise, star flicker.
    pub temporal: temporal::Temporal,
    /// Slow zoom in over the whole video, in percent.
    pub zoom: f64,
    /// Slider move: the view is this many percent smaller than the frame and
    /// travels across it during the video (0 = no move).
    pub pan: f64,
    pub pan_dir: Pan,
    /// Zoom and move start and stop gently instead of at a constant speed.
    pub ease: bool,
    pub format: Format,
    pub fps: u32,
    pub resolution: Resolution,
    pub aspect: Aspect,
    /// 30…100: video quality, JPEG quality of numbered images.
    pub quality: u32,
    /// Play forward, then back.
    pub bounce: bool,
    /// Seconds the last frame stays on.
    pub hold_last: f64,
    pub out: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            frames: Vec::new(),
            skip: Default::default(),
            decoder: io::RawDecoder::Builtin,
            deflicker: Deflicker::Light,
            deflicker_window: 7,
            deflicker_colour: true,
            deflicker_regions: true,
            base: None,
            look: FinishParams::default(),
            local: Local::default(),
            temporal: temporal::Temporal::default(),
            zoom: 0.0,
            pan: 0.0,
            pan_dir: Pan::LeftToRight,
            ease: true,
            format: Format::Mp4,
            fps: 25,
            resolution: Resolution::FullHd,
            aspect: Aspect::Wide,
            quality: 80,
            bounce: false,
            hold_last: 0.0,
            out: String::new(),
        }
    }
}

impl Settings {
    /// The frames in the video: all but those left out.
    pub fn used_frames(&self) -> Vec<String> {
        self.frames.iter().filter(|f| !self.skip.contains(*f)).cloned().collect()
    }
    /// The same settings with only the frames in the video.
    pub fn used(&self) -> Settings {
        Settings { frames: self.used_frames(), skip: Default::default(), ..self.clone() }
    }
}

/// What was made.
#[derive(Clone, Debug)]
pub struct Done {
    /// Frames read.
    pub frames: usize,
    /// Frames in the video (with the held last frame and the way back).
    pub video_frames: usize,
    pub w: usize,
    pub h: usize,
    pub out: String,
    /// Files written (numbered images; 1 for a video).
    pub files: usize,
}

pub const NO_FFMPEG: &str = "MP4 and WebM are made with ffmpeg, which was not found. Install it (ffmpeg.org; on Windows e.g. “winget install ffmpeg”, on Linux from the package manager), put ffmpeg next to this program, or choose Animated GIF or Numbered images.";

/// Frames loaded at the same time, at most (fewer when memory is short). On a
/// 28-thread PC, 120 fisheye RAW frames to 720p took 56 s with 4, 46 s with 8, 43 s with 12.
const PAR: usize = 8;

// --------------------------------------------------------------------------
// Frame shape
// --------------------------------------------------------------------------

/// The part of a `w × h` frame the video shows at `t` (0 = start … 1 = end):
/// the 16:9 cut, the slow zoom and the slider move, as `finish::geometry`
/// settings (crop fractions; `render` uses them without rounding to pixels).
pub fn frame_crop(w: usize, h: usize, s: &Settings, t: f64) -> FinishParams {
    let (w, h) = (w as f64, h as f64);
    let (mut kx, mut ky) = (1.0, 1.0);
    if let Some(r) = s.aspect.ratio(w, h) {
        if w / h > r {
            kx = h * r / w;
        } else {
            ky = w / r / h;
        }
    }
    let t = t.clamp(0.0, 1.0);
    let t = if s.ease { t * t * (3.0 - 2.0 * t) } else { t };
    // The zoomed part, centred; the view (smaller by the move) travels inside it.
    let z = 1.0 + s.zoom.clamp(0.0, 50.0) / 100.0 * t;
    let (zx, zy) = (kx / z, ky / z);
    let p = 1.0 + s.pan.clamp(0.0, 30.0) / 100.0;
    let (vx, vy) = (zx / p, zy / p);
    let (cx, cy) = ((1.0 - zx) / 2.0, (1.0 - zy) / 2.0);
    let (rx, ry) = (zx - vx, zy - vy);
    let (x0, y0) = match s.pan_dir {
        Pan::LeftToRight => (cx + rx * t, cy + ry / 2.0),
        Pan::RightToLeft => (cx + rx * (1.0 - t), cy + ry / 2.0),
        Pan::Up => (cx + rx / 2.0, cy + ry * (1.0 - t)),
        Pan::Down => (cx + rx / 2.0, cy + ry * t),
    };
    FinishParams { crop: [x0, y0, 1.0 - x0 - vx, 1.0 - y0 - vy], ..FinishParams::default() }
}

/// Size (w, h) of the video for `w × h` frames: the cut frame, scaled down to the
/// chosen resolution (never up), even numbers (as video needs).
pub fn video_size(w: usize, h: usize, s: &Settings) -> (usize, usize) {
    let (cw, ch) = finish::geometry_size(w, h, &frame_crop(w, h, s, 0.0));
    let k = match s.resolution.limit() {
        Some((lw, lh)) => {
            let (lw, lh) = if ch > cw { (lh, lw) } else { (lw, lh) };
            (lw as f64 / cw as f64).min(lh as f64 / ch as f64).min(1.0)
        }
        None => 1.0,
    };
    let even = |v: f64| ((v.round() as usize) & !1).max(2);
    let (w, h) = (even(cw as f64 * k), even(ch as f64 * k));
    // A 16:9 cut scaled down to a standard size gets that size exactly (1920 × 1080, not 1920 × 1078).
    if let Some((lw, lh)) = s.resolution.limit().filter(|_| k < 1.0) {
        let (lw, lh) = if h > w { (lh, lw) } else { (lw, lh) };
        if w.abs_diff(lw) <= 4 && h.abs_diff(lh) <= 4 {
            return (lw, lh);
        }
    }
    (w, h)
}

// --------------------------------------------------------------------------
// The look of a frame
// --------------------------------------------------------------------------

/// The look prepared once for a whole video.
pub struct Look {
    base: Option<FinishParams>,
    look: Option<FinishParams>,
    local: Option<(Local, Gray, Vec<Option<Gray>>)>,
    /// The frames are finished (sRGB) images, not linear data.
    encoded: bool,
}

impl Look {
    pub fn new(s: &Settings) -> Self {
        let base = s.base.as_ref().map(|b| FinishParams { quarter: 0, flip_h: false, angle: 0.0, crop: [0.0; 4], long_edge: 0, ..b.clone() });
        let base = base.filter(|b| *b != FinishParams::default());
        let encoded = base.as_ref().is_none_or(|b| b.stretch == finish::StretchMode::Off);
        let look = finish::look_used(&s.look).then(|| finish::look_part(&s.look));
        let local = s.local.used().then(|| (s.local.clone(), s.local.mask.to_gray(), s.local.extra.iter().map(|l| l.used().then(|| l.mask.to_gray())).collect()));
        Self { base, look, local, encoded }
    }
}

/// The look on a frame already cut and scaled to `img`: the Post-processing
/// settings, the whole-frame look, then sky and foreground. `src` is the size
/// of the frame before cutting, `geo` the cut, `scale` the size of `img`
/// relative to the frame.
pub fn apply_look(img: Img, lk: &Look, src: (usize, usize), geo: &FinishParams, scale: f64, m: &mut Measured) -> Img {
    let mut img = img;
    if let Some(b) = &lk.base {
        img = finish::process(&img, b, scale, m);
    }
    if let Some(l) = &lk.look {
        img = finish::process(&img, l, scale, &mut Measured::default());
    }
    if let Some((local, soft, extra)) = &lk.local {
        let wt = finish::sky_weight(soft, src.0, src.1, geo, img.w, img.h);
        let extra: Vec<Option<Gray>> = extra.iter().map(|m| m.as_ref().map(|m| finish::sky_weight(m, src.0, src.1, geo, img.w, img.h))).collect();
        img = finish::apply_local_in(&img, local, &wt, &extra, None, scale);
    }
    img
}

/// A frame as the video frame of `size` at `t` (0 = start … 1 = end), with the
/// deflicker factors `gains` (from `deflicker`).
fn render(frame: &Img, s: &Settings, lk: &Look, size: (usize, usize), t: f64, gains: Option<&Img>, m: &mut Measured) -> Img {
    render_scaled(frame, s, lk, size, t, gains, m, 1.0)
}

/// As `render`, from a copy of the frame `pre` times its size (playback in the tab).
#[allow(clippy::too_many_arguments)]
fn render_scaled(frame: &Img, s: &Settings, lk: &Look, size: (usize, usize), t: f64, gains: Option<&Img>, m: &mut Measured, pre: f64) -> Img {
    let geo = frame_crop(frame.w, frame.h, s, t);
    let c = geo.crop;
    let (fw, fh) = (frame.w as f64, frame.h as f64);
    // Not rounded to whole pixels, so a slow move glides instead of stepping.
    let mut img = crop_resize(frame, c[0] * fw, c[1] * fh, (1.0 - c[0] - c[2]) * fw, (1.0 - c[1] - c[3]) * fh, size.1, size.0);
    if let Some(g) = gains {
        img = apply_gains(img, g, c, lk.encoded);
    }
    apply_look(img, lk, (frame.w, frame.h), &geo, pre * size.0 as f64 / frame.w as f64, m)
}

// --------------------------------------------------------------------------
// Deflicker
// --------------------------------------------------------------------------

/// Regions across the frame for deflicker "by region".
const REGIONS: usize = 6;

/// The deflicker grid (columns, rows) for a `w × h` frame.
pub fn grid(w: usize, h: usize, regions: bool) -> (usize, usize) {
    if !regions {
        return (1, 1);
    }
    (REGIONS, ((REGIONS as f64 * h as f64 / w.max(1) as f64).round() as usize).max(1))
}

/// Brightness of a frame for deflicker, per colour (or the same for all three
/// without `colour`), on a grid of `gx × gy` regions: the log of the mean linear
/// value, leaving out the darkest and brightest 5 % of each region (stars, lights).
/// With more than one region, the whole frame's levels follow the regions'.
pub fn levels(img: &Img, encoded: bool, gx: usize, gy: usize, colour: bool) -> Vec<[f64; 3]> {
    let long = img.w.max(img.h);
    let small = if long > 480 { resize(img, 480.0 / long as f64) } else { img.clone() };
    let lin = move |v: f32| {
        let v = v.clamp(0.0, 1.0);
        if encoded { srgb_to_linear(v) } else { v }
    };
    let trimmed = |v: &mut Vec<f32>| -> f64 {
        if v.is_empty() {
            return (1e-5f64).ln();
        }
        v.sort_by(|a, b| a.total_cmp(b));
        let (a, b) = (v.len() / 20, v.len() - v.len() / 20);
        let part = &v[a..b.max(a + 1)];
        (part.iter().map(|x| *x as f64).sum::<f64>() / part.len() as f64 + 1e-5).ln()
    };
    let (w, h) = (small.w, small.h);
    let mut out = Vec::with_capacity(gx * gy);
    for ty in 0..gy {
        let (y0, y1) = (ty * h / gy, ((ty + 1) * h / gy).max(ty * h / gy + 1).min(h));
        for tx in 0..gx {
            let (x0, x1) = (tx * w / gx, ((tx + 1) * w / gx).max(tx * w / gx + 1).min(w));
            let mut ch: [Vec<f32>; 3] = Default::default();
            for y in y0..y1 {
                for c in &small.row(y)[x0..x1] {
                    let c = c.map(lin);
                    if colour {
                        for k in 0..3 {
                            ch[k].push(c[k]);
                        }
                    } else {
                        ch[0].push(luminance(c));
                    }
                }
            }
            out.push(if colour {
                [trimmed(&mut ch[0]), trimmed(&mut ch[1]), trimmed(&mut ch[2])]
            } else {
                let l = trimmed(&mut ch[0]);
                [l, l, l]
            });
        }
    }
    if gx * gy > 1 {
        out.extend(levels(&small, encoded, 1, 1, colour));
    }
    out
}

/// Deflicker factors per frame, per region and colour (each a `gy × gx` image),
/// from the levels of every frame (`levels`: the `gx × gy` regions, then the
/// whole frame). Two stages: each colour of the whole frame is evened out
/// (measured on the whole frame, so steadily); then each region only for what
/// it does differently from the whole frame, within narrower limits. (Tested on
/// an all-sky fisheye night: this left less flicker in brightness and colour,
/// overall and in every quadrant, than one stage or smoothing across regions.)
pub fn deflicker(levels: &[Vec<[f64; 3]>], gx: usize, gy: usize, window: u32, mode: Deflicker) -> Vec<Img> {
    let n = levels.len();
    let nt = gx * gy;
    let gi = if nt > 1 { nt } else { 0 }; // the whole frame's levels
    let mut out: Vec<Img> = (0..n).map(|_| Img::filled(gy, gx, [1.0; 3])).collect();
    let mut global = vec![[1.0f32; 3]; n];
    for k in 0..3 {
        let series: Vec<f64> = levels.iter().map(|l| l[gi][k]).collect();
        for (i, g) in deflicker_gains(&series, window, mode).into_iter().enumerate() {
            global[i][k] = g;
        }
    }
    if nt == 1 {
        for (o, g) in out.iter_mut().zip(&global) {
            o.px[0] = *g;
        }
        return out;
    }
    for t in 0..nt {
        for k in 0..3 {
            let rel: Vec<f64> = levels.iter().map(|l| l[t][k] - l[gi][k]).collect();
            for (i, g) in deflicker_gains(&rel, window, mode).into_iter().enumerate() {
                out[i].px[t][k] = global[i][k] * g.clamp(0.67, 1.5);
            }
        }
    }
    out
}

/// The deflicker factors `g` (from `deflicker`, on the whole frame) applied to
/// `img`, the part `crop` of the frame, on linear light.
pub fn apply_gains(img: Img, g: &Img, crop: [f64; 4], encoded: bool) -> Img {
    if g.px.iter().all(|c| c.iter().all(|v| (v - 1.0).abs() < 1e-4)) {
        return img;
    }
    let (w, h) = (img.w as f64, img.h as f64);
    let (cw, ch) = (1.0 - crop[0] - crop[2], 1.0 - crop[1] - crop[3]);
    Img::from_fn(img.h, img.w, |y, x| {
        let gg = if g.px.len() == 1 {
            g.px[0]
        } else {
            let u = crop[0] + (x as f64 + 0.5) / w * cw;
            let v = crop[1] + (y as f64 + 0.5) / h * ch;
            crate::image::bilinear(g, v * g.h as f64 + 0.5, u * g.w as f64 + 0.5)
        };
        let c = img.at(y, x);
        if encoded {
            [0, 1, 2].map(|k| linear_to_srgb((srgb_to_linear(c[k].clamp(0.0, 1.0)) * gg[k]).clamp(0.0, 1.0)))
        } else {
            [0, 1, 2].map(|k| c[k] * gg[k])
        }
    })
}

/// Brightness factors that even out flicker: each frame is brought to the
/// weighted average of its neighbours (`window` frames, centred, so slow changes
/// such as dusk stay; the first and last frames have fewer neighbours).
pub fn deflicker_gains(levels: &[f64], window: u32, mode: Deflicker) -> Vec<f32> {
    let n = levels.len();
    let window = match mode {
        Deflicker::Off => return vec![1.0; n],
        Deflicker::Light => window.max(3) as usize,
        Deflicker::Strong => window.max(3) as usize * 3,
    };
    // Gaussian weights: unlike a plain average they also remove a flicker that alternates frame by frame.
    let half = window / 2;
    let sigma = window as f64 / 4.0;
    (0..n).map(|i| {
        let r = half.min(i).min(n - 1 - i);
        let (mut s, mut ws) = (0.0, 0.0);
        for k in 0..=2 * r {
            let d = k as f64 - r as f64;
            let wt = (-d * d / (2.0 * sigma * sigma)).exp();
            s += wt * levels[i - r + k];
            ws += wt;
        }
        ((s / ws - levels[i]).exp() as f32).clamp(0.25, 4.0)
    }).collect()
}

// --------------------------------------------------------------------------
// Writing
// --------------------------------------------------------------------------

/// ffmpeg: PANOSTITCH_FFMPEG, next to this program, on the PATH, or in the usual places.
pub fn find_ffmpeg() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    if let Some(p) = std::env::var_os("PANOSTITCH_FFMPEG").map(PathBuf::from) {
        if p.is_file() {
            return Some(p);
        }
    }
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf())) {
        dirs.push(d.join("ffmpeg").join("bin"));
        dirs.push(d.join("ffmpeg"));
        dirs.push(d);
    }
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    if cfg!(target_os = "macos") {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    if cfg!(windows) {
        if let Some(l) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(l).join("Microsoft").join("WinGet").join("Links"));
        }
        dirs.push(PathBuf::from(r"C:\ffmpeg\bin"));
    }
    dirs.into_iter().map(|d| d.join(exe)).find(|p| p.is_file())
}

/// Where the frames go.
enum Sink {
    Ffmpeg { child: std::process::Child, stdin: Option<std::process::ChildStdin>, err: Option<std::thread::JoinHandle<String>>, out: String },
    Gif { enc: Box<image::codecs::gif::GifEncoder<std::io::BufWriter<std::fs::File>>>, delay: image::Delay, out: String },
    Seq { stem: PathBuf, ext: String, quality: u8, written: Vec<String> },
}

impl Sink {
    fn open(s: &Settings, ffmpeg: Option<&Path>, w: usize, h: usize) -> Result<Sink, String> {
        let out = s.out.trim().to_string();
        match s.format {
            Format::Mp4 | Format::WebM => {
                let ff = ffmpeg.ok_or(NO_FFMPEG)?;
                let q = s.quality.clamp(30, 100) as f64;
                let mut cmd = std::process::Command::new(ff);
                cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24"]);
                cmd.args(["-s", &format!("{w}x{h}"), "-framerate", &s.fps.to_string(), "-i", "-"]);
                cmd.args(["-vf", "scale=out_color_matrix=bt709:out_range=tv", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"]);
                if s.format == Format::Mp4 {
                    let crf = (40.0 - 0.25 * q).round().to_string();
                    cmd.args(["-c:v", "libx264", "-preset", "medium", "-crf", &crf, "-pix_fmt", "yuv420p", "-movflags", "+faststart"]);
                } else {
                    let crf = (60.0 - 0.4 * q).round().to_string();
                    cmd.args(["-c:v", "libvpx-vp9", "-crf", &crf, "-b:v", "0", "-row-mt", "1", "-pix_fmt", "yuv420p"]);
                }
                cmd.arg(&out);
                cmd.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped());
                crate::sys::no_console(&mut cmd);
                let mut child = cmd.spawn().map_err(|e| format!("Cannot start ffmpeg ({}): {e}", ff.display()))?;
                let stdin = child.stdin.take();
                let err = child.stderr.take().map(|mut e| {
                    std::thread::spawn(move || {
                        let mut s = String::new();
                        let _ = e.read_to_string(&mut s);
                        s
                    })
                });
                Ok(Sink::Ffmpeg { child, stdin, err, out })
            }
            Format::Gif => {
                let f = std::fs::File::create(&out).map_err(|e| format!("Cannot write {}: {e}", basename(&out)))?;
                let mut enc = image::codecs::gif::GifEncoder::new_with_speed(std::io::BufWriter::new(f), 10);
                enc.set_repeat(image::codecs::gif::Repeat::Infinite).map_err(|e| e.to_string())?;
                Ok(Sink::Gif { enc: Box::new(enc), delay: image::Delay::from_numer_denom_ms(1000, s.fps.max(1)), out })
            }
            Format::Sequence => {
                let p = Path::new(&out);
                let ext = match io::ext_of(&out).as_str() {
                    e @ ("tif" | "tiff" | "png" | "jpg" | "jpeg") => e.to_string(),
                    _ => "tif".into(),
                };
                let stem = p.with_extension("");
                Ok(Sink::Seq { stem, ext, quality: s.quality.clamp(30, 100) as u8, written: Vec::new() })
            }
        }
    }

    fn push(&mut self, img: &Img) -> Result<(), String> {
        match self {
            Sink::Ffmpeg { stdin, .. } => {
                let buf = io::to_rgb8(img);
                stdin.as_mut().ok_or("ffmpeg is not running")?.write_all(&buf).map_err(|_| "ffmpeg stopped".to_string())
            }
            Sink::Gif { enc, delay, .. } => {
                let mut rgba = Vec::with_capacity(img.len() * 4);
                for c in io::to_rgb8(img).chunks_exact(3) {
                    rgba.extend_from_slice(&[c[0], c[1], c[2], 255]);
                }
                let buf = image::RgbaImage::from_raw(img.w as u32, img.h as u32, rgba).ok_or("bad frame")?;
                enc.encode_frame(image::Frame::from_parts(buf, 0, 0, *delay)).map_err(|e| format!("GIF: {e}"))
            }
            Sink::Seq { stem, ext, quality, written } => {
                let name = format!("{}_{:04}.{ext}", stem.to_string_lossy(), written.len() + 1);
                io::save_image(&name, img, *quality)?;
                written.push(name);
                Ok(())
            }
        }
    }

    /// Frame `k` (counted from 0, as pushed) once more: an image sequence copies
    /// its file, so 16-bit frames stay 16-bit. False for the other outputs.
    fn repeat(&mut self, k: usize) -> Result<bool, String> {
        match self {
            Sink::Seq { stem, ext, written, .. } => {
                let from = written.get(k).cloned().ok_or("internal error: no such frame")?;
                let name = format!("{}_{:04}.{ext}", stem.to_string_lossy(), written.len() + 1);
                std::fs::copy(&from, &name).map_err(|e| format!("{}: {e}", basename(&name)))?;
                written.push(name);
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// Close the output; the number of files written.
    fn finish(self) -> Result<usize, String> {
        match self {
            Sink::Ffmpeg { mut child, stdin, err, .. } => {
                drop(stdin);
                let st = child.wait().map_err(|e| e.to_string())?;
                let msg = err.and_then(|h| h.join().ok()).unwrap_or_default();
                if st.success() {
                    Ok(1)
                } else {
                    Err(format!("ffmpeg failed: {}", msg.trim().lines().last().unwrap_or("no message")))
                }
            }
            Sink::Gif { enc, .. } => {
                drop(enc);
                Ok(1)
            }
            Sink::Seq { written, .. } => Ok(written.len()),
        }
    }

    /// Stop and remove what was written.
    fn abort(self) -> String {
        match self {
            Sink::Ffmpeg { mut child, stdin, err, out } => {
                drop(stdin);
                let _ = child.kill();
                let _ = child.wait();
                let msg = err.and_then(|h| h.join().ok()).unwrap_or_default();
                let _ = std::fs::remove_file(&out);
                msg.trim().lines().last().unwrap_or("").to_string()
            }
            Sink::Gif { enc, out, .. } => {
                drop(enc);
                let _ = std::fs::remove_file(&out);
                String::new()
            }
            Sink::Seq { written, .. } => {
                for f in written {
                    let _ = std::fs::remove_file(f);
                }
                String::new()
            }
        }
    }
}

// --------------------------------------------------------------------------
// Making the video
// --------------------------------------------------------------------------

/// Make the video. `progress(message, done, total)` is called as it goes; an
/// error from it stops the work (cancel) and removes what was written.
pub fn make(s: &Settings, progress: &(dyn Fn(&str, f64, f64) -> Result<(), String> + Sync)) -> Result<Done, String> {
    if s.frames.is_empty() {
        return Err("No frames: add them first.".into());
    }
    let s = &s.used();
    let n = s.frames.len();
    if n == 0 {
        return Err("Every frame is left out: use at least one.".into());
    }
    let out = s.out.trim();
    if out.is_empty() {
        return Err("Choose where to save the video.".into());
    }
    crate::sys::check_writable(out)?;
    let ffmpeg = if s.format.needs_ffmpeg() { Some(find_ffmpeg().ok_or(NO_FFMPEG)?) } else { None };
    // RAW at half size (about 3000 px wide) is plenty for 1080p and quicker; larger videos need the full size.
    let opt = io::LoadOptions { decoder: s.decoder, half: s.resolution.limit().is_some_and(|(lw, _)| lw <= 1920), ..Default::default() };
    let load = |i: usize| io::load_any(&s.frames[i], &opt).map_err(|e| format!("Frame {} ({}): {e}", i + 1, basename(&s.frames[i])));
    let lk = Look::new(s);
    let tp = s.temporal;
    let measuring = s.deflicker != Deflicker::Off && n > 2;
    // Hot pixels: looked for in up to 12 frames spread over the sequence.
    let hot_samples: Vec<usize> = if tp.hot_pixels && n >= 3 {
        let k = n.min(12);
        (0..k).map(|j| j * (n - 1) / (k - 1).max(1)).collect()
    } else {
        Vec::new()
    };
    let pass1 = if measuring { n } else { hot_samples.len() };
    let total = (pass1 + n) as f64;
    let mut done = 0.0;
    progress(&format!("Reading frame 1 of {n}"), done, total)?;
    let first = load(0)?;
    let (fw, fh) = (first.w, first.h);
    let px = (fw * fh) as f64;
    // Frames at a time: as many as the free memory allows (a frame as loaded,
    // decoding and look working copies: about 36 bytes per pixel; the clean-up
    // keeps the neighbours of the frames being made, 16 bytes per pixel each), at most PAR.
    let r = tp.radius();
    let par = crate::sys::jobs_for_memory(36.0 * px + 32.0 * r as f64 * px, 0.0).min(PAR);
    let same_size = |i: usize, f: &Img| if (f.w, f.h) == (fw, fh) { Ok(()) } else { Err(format!("Frame {} ({}) has a different size from the first frame.", i + 1, basename(&s.frames[i]))) };

    // Pass 1: the brightness and colour of every frame, region by region
    // (deflicker), and the pixels that stick out (hot pixels).
    let mut lv: Vec<Vec<[f64; 3]>> = vec![Vec::new(); n];
    let mut hot_cands: Vec<Vec<temporal::HotCand>> = Vec::new();
    if pass1 > 0 {
        let (gx, gy) = grid(fw, fh, s.deflicker_regions);
        let idx: Vec<usize> = if measuring { (0..n).collect() } else { hot_samples.clone() };
        for chunk in idx.chunks(par) {
            let what = if measuring { "Measuring brightness and colour" } else { "Looking for hot pixels" };
            progress(&format!("{what}: frame {} of {n}", chunk[0] + 1), done, total)?;
            let r: Vec<Result<(Vec<[f64; 3]>, Option<Vec<temporal::HotCand>>), String>> = chunk
                .par_iter()
                .map(|&i| {
                    let f = if i == 0 { first.clone() } else { load(i)? };
                    same_size(i, &f)?;
                    let l = if measuring { levels(&f, lk.encoded, gx, gy, s.deflicker_colour) } else { Vec::new() };
                    Ok((l, hot_samples.contains(&i).then(|| temporal::hot_candidates(&f))))
                })
                .collect();
            for (&i, v) in chunk.iter().zip(r) {
                let (l, h) = v?;
                lv[i] = l;
                hot_cands.extend(h);
            }
            done += chunk.len() as f64;
        }
    }
    let gains: Option<Vec<Img>> = measuring.then(|| {
        let (gx, gy) = grid(fw, fh, s.deflicker_regions);
        deflicker(&lv, gx, gy, s.deflicker_window, s.deflicker)
    });
    drop(lv);
    let hot = temporal::hot_map(&hot_cands);
    drop(hot_cands);
    // The clean-up compares neighbouring frames, so they are evened out (deflicker) first, as whole frames.
    let early_gains = tp.uses_neighbours();
    let gain = |i: usize| gains.as_ref().filter(|_| !early_gains).map(|g| &g[i]);
    // Sky and foreground for the clean-up: the painted mask, else the sky found in the first frame.
    let sky: Gray = if tp.uses_neighbours() { clean_up_sky(&first, s) } else { Gray::new(0, 0) };
    let prepare = |i: usize, f: Img| -> Result<temporal::Prepared, String> {
        same_size(i, &f)?;
        let mut f = f;
        temporal::fix_hot(&mut f, &hot);
        if let (true, Some(g)) = (early_gains, gains.as_ref()) {
            f = apply_gains(f, &g[i], [0.0; 4], lk.encoded);
        }
        Ok(temporal::Prepared::new(f, &tp, &sky))
    };

    // Pass 2: every frame, in order, with its neighbours at hand.
    let t_of = |i: usize| if n > 1 { i as f64 / (n - 1) as f64 } else { 0.0 };
    let size = video_size(fw, fh, s);
    let mut cache: std::collections::BTreeMap<usize, std::sync::Arc<temporal::Prepared>> = Default::default();
    cache.insert(0, std::sync::Arc::new(prepare(0, first)?));
    // Values measured on the first frame (automatic stretch) serve all, so the video does not flicker.
    let mut m = Measured::default();
    let mut sink: Option<Sink> = None;
    let mut written = 0usize;
    let r = (|| -> Result<(), String> {
        let dir = Path::new(out).parent().filter(|d| !d.as_os_str().is_empty()).map(|d| d.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
        // The way back: image sequences copy their files; videos (8-bit) replay an 8-bit copy.
        let seq = matches!(s.format, Format::Sequence);
        let mut back = if s.bounce && n > 2 && !seq { Some(tempfile::tempfile_in(&dir).map_err(|e| format!("Cannot write a temporary file in {}: {e}", dir.display()))?) } else { None };
        let mut last: Option<Img> = None;
        let mut emit = |img: Img, sink: &mut Sink, written: &mut usize| -> Result<(), String> {
            sink.push(&img)?;
            *written += 1;
            if let Some(f) = back.as_mut() {
                f.write_all(&io::to_rgb8(&img)).map_err(|e| format!("Temporary file: {e}"))?;
            }
            last = Some(img);
            Ok(())
        };
        // The first frame alone (it measures the automatic stretch), then several at a time.
        let mut chunks: Vec<Vec<usize>> = vec![vec![0]];
        chunks.extend((1..n).collect::<Vec<_>>().chunks(par).map(|c| c.to_vec()));
        for chunk in chunks {
            progress(&format!("Frame {} of {n}", chunk[0] + 1), done, total)?;
            let (lo, hi) = (chunk[0].saturating_sub(r), (chunk[chunk.len() - 1] + r).min(n - 1));
            cache.retain(|&k, _| k >= lo);
            let missing: Vec<usize> = (lo..=hi).filter(|k| !cache.contains_key(k)).collect();
            // At most `par` loading at once (the first chunks need up to 2r neighbours).
            for group in missing.chunks(par) {
                let loaded: Vec<Result<temporal::Prepared, String>> = group.par_iter().map(|&i| prepare(i, load(i)?)).collect();
                for (&i, p) in group.iter().zip(loaded) {
                    cache.insert(i, std::sync::Arc::new(p?));
                }
            }
            let get = |j: usize| cache.get(&j).map(|a| &**a);
            let m0 = m;
            let made: Vec<(Img, Measured)> = chunk
                .par_iter()
                .map(|&i| {
                    let f = temporal::clean(i, n, &get, &tp, &sky).expect("frame at hand");
                    let mut mm = m0;
                    let img = render(&f, s, &lk, size, t_of(i), gain(i), &mut mm);
                    (img, mm)
                })
                .collect();
            for (img, mm) in made {
                if sink.is_none() {
                    m = mm;
                    sink = Some(Sink::open(s, ffmpeg.as_deref(), size.0, size.1)?);
                }
                emit(img, sink.as_mut().unwrap(), &mut written)?;
            }
            done += chunk.len() as f64;
        }
        drop(cache);
        let sink = sink.as_mut().expect("the first frame opened the output");
        // The last frame held, then the way back.
        if let Some(last) = &last {
            for _ in 0..(s.hold_last.max(0.0) * s.fps as f64).round() as usize {
                sink.push(last)?;
                written += 1;
            }
        }
        if s.bounce && n > 2 && seq {
            progress("Playing back", done, total)?;
            for i in (1..n - 1).rev() {
                sink.repeat(i)?;
                written += 1;
            }
        }
        if let Some(mut f) = back {
            progress("Playing back", done, total)?;
            let (w, h) = size;
            let bytes = w * h * 3;
            let mut buf = vec![0u8; bytes];
            for i in (1..n - 1).rev() {
                f.seek(SeekFrom::Start((i * bytes) as u64)).map_err(|e| e.to_string())?;
                f.read_exact(&mut buf).map_err(|e| format!("Temporary file: {e}"))?;
                let img = Img::from_vec(h, w, buf.chunks_exact(3).map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]).collect());
                sink.push(&img)?;
                written += 1;
            }
        }
        progress("Finishing the file", done, total)?;
        Ok(())
    })();
    match (r, sink) {
        (Ok(()), Some(sink)) => {
            let files = sink.finish()?;
            Ok(Done { frames: n, video_frames: written, w: size.0, h: size.1, out: out.to_string(), files })
        }
        (Ok(()), None) => Err("No frame was made.".into()),
        (Err(e), sink) => {
            let why = sink.map(|s| s.abort()).unwrap_or_default();
            Err(if why.is_empty() || e != "ffmpeg stopped" { e } else { format!("ffmpeg stopped: {why}") })
        }
    }
}

/// The sky weight of every pixel for the clean-up: the painted mask, else a
/// circular fisheye's image circle, else the sky found in the frame.
fn clean_up_sky(frame: &Img, s: &Settings) -> Gray {
    let (w, h) = (frame.w, frame.h);
    let soft = if s.local.mask.any() {
        s.local.mask.to_gray()
    } else if let Some((cx, cy, r)) = finish::fisheye_circle(frame) {
        let m = Local::empty_mask(w, h);
        finish::circle_mask(m.h, m.w, w, h, cx, cy, r * 0.85, 0.06).to_gray()
    } else {
        let (m, _) = crate::stacker::detect_sky(frame, 96, None, 0.01);
        finish::Mask::from_bits(&m, 0.02).to_gray()
    };
    finish::sky_weight(&soft, w, h, &FinishParams::default(), w, h)
}

/// Frame `path` cleaned up with its neighbours as in the video (the same steps
/// as `make`, without the deflicker between them): what the tab shows to try
/// the settings. The frame as loaded (RAW at half size), and how many hot
/// pixels were taken out.
pub fn clean_frame(s: &Settings, path: &str) -> Result<(Img, usize), String> {
    let s = &Settings { frames: s.frames.iter().filter(|f| *f == path || !s.skip.contains(*f)).cloned().collect(), skip: Default::default(), ..s.clone() };
    let n = s.frames.len();
    let i = s.frames.iter().position(|f| f == path).ok_or("The frame is not in the list.")?;
    let opt = io::LoadOptions { decoder: s.decoder, half: true, ..Default::default() };
    let load = |i: usize| io::load_any(&s.frames[i], &opt).map_err(|e| format!("Frame {} ({}): {e}", i + 1, basename(&s.frames[i])));
    let tp = s.temporal;
    let frame = load(i)?;
    let (w, h) = (frame.w, frame.h);
    let par = crate::sys::jobs_for_memory(36.0 * (w * h) as f64, 0.0).min(PAR);
    let mut cands = Vec::new();
    if tp.hot_pixels && n >= 3 {
        let k = n.min(12);
        let idx: Vec<usize> = (0..k).map(|j| j * (n - 1) / (k - 1)).collect();
        for chunk in idx.chunks(par) {
            let v: Vec<Result<Vec<temporal::HotCand>, String>> = chunk.par_iter().map(|&j| load(j).map(|f| if (f.w, f.h) == (w, h) { temporal::hot_candidates(&f) } else { Vec::new() })).collect();
            for c in v {
                cands.push(c?);
            }
        }
    }
    let hot = temporal::hot_map(&cands);
    let sky = if tp.uses_neighbours() { clean_up_sky(&frame, s) } else { Gray::new(0, 0) };
    let prepare = |mut f: Img| {
        temporal::fix_hot(&mut f, &hot);
        temporal::Prepared::new(f, &tp, &sky)
    };
    let mut near: std::collections::BTreeMap<usize, temporal::Prepared> = Default::default();
    near.insert(i, prepare(frame));
    let r = tp.radius();
    let others: Vec<usize> = (i.saturating_sub(r)..=(i + r).min(n - 1)).filter(|&j| j != i).collect();
    for chunk in others.chunks(par) {
        let v: Vec<Result<temporal::Prepared, String>> = chunk.par_iter().map(|&j| Ok(prepare(load(j)?))).collect();
        for (&j, p) in chunk.iter().zip(v) {
            near.insert(j, p?);
        }
    }
    let get = |j: usize| near.get(&j);
    let out = temporal::clean(i, n, &get, &tp, &sky).ok_or("The frame could not be cleaned up.")?.into_owned();
    Ok((out, hot.len()))
}

/// The look on a frame preview (no cut, no zoom, no deflicker): what the tab shows.
/// `scale` is the preview's size relative to the frame.
pub fn preview(frame: &Img, s: &Settings, scale: f64) -> Img {
    let lk = Look::new(s);
    let geo = FinishParams::default();
    apply_look(frame.clone(), &lk, (frame.w, frame.h), &geo, scale, &mut Measured::default())
}

// --------------------------------------------------------------------------
// Project files
// --------------------------------------------------------------------------

/// Timelapse projects: the frames, the look, the mask and every video setting.
pub const PROJECT_EXT: &str = ".tlproj";
const PROJECT_FORMAT: &str = "PanoStitch timelapse project";

/// What the tab keeps besides [`Settings`].
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectExtras {
    /// Start from the Post-processing tab's look (whatever image is open there).
    pub use_finish: bool,
    /// The fisheye circle the sky disc was made from (centre x, y, radius; fractions of the width).
    pub fisheye: Option<(f64, f64, f64)>,
    /// The sky's share of the circle's radius, in percent.
    pub sky_radius: f64,
    /// The sky circle's soft edge, in percent of its radius.
    pub circle_edge: f64,
}

impl Default for ProjectExtras {
    fn default() -> Self {
        Self { use_finish: false, fisheye: None, sky_radius: 85.0, circle_edge: 6.0 }
    }
}

/// A file in a project: absolute, and relative to the project's folder (for a moved folder).
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct FileRef {
    path: String,
    relative: String,
    /// A frame left out of the video.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    left_out: bool,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct MaskRuns {
    /// Rows, columns.
    size: [usize; 2],
    runs: Vec<i64>,
}

/// The file as written (TOML). Plain values come first, tables last.
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct ProjectFile {
    format: String,
    version: u32,
    raw_via: String,
    deflicker: Deflicker,
    deflicker_window: u32,
    deflicker_colour: bool,
    deflicker_regions: bool,
    hot_pixels: bool,
    remove_trails: bool,
    sky_frames: u32,
    foreground_frames: u32,
    use_post_processing_look: bool,
    zoom: f64,
    slider_move: f64,
    direction: Pan,
    gentle: bool,
    video_format: Format,
    fps: u32,
    resolution: Resolution,
    /// Older projects: true = 16:9, false = the frames' shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    crop_16_9: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shape: Option<Aspect>,
    quality: u32,
    bounce: bool,
    hold_last: f64,
    /// Projects before the greyscale mask: the on / off `mask` got this soft edge (fraction of the width).
    #[serde(skip_serializing_if = "Option::is_none")]
    soft_edge: Option<f64>,
    sky_circle: f64,
    circle_edge: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    fisheye: Option<[f64; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output: Option<FileRef>,
    frames: Vec<FileRef>,
    look: FinishParams,
    sky: FinishParams,
    ground: FinishParams,
    /// The on / off mask of older projects (see `soft_edge`).
    #[serde(skip_serializing_if = "Option::is_none")]
    mask: Option<MaskRuns>,
    /// The greyscale mask: runs of value (0 … 255) and count.
    #[serde(skip_serializing_if = "Option::is_none")]
    mask_grey: Option<MaskRuns>,
    /// Masks 3, 4 and 5 (none when all are unused).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    masks: Vec<ProjectLayer>,
}

/// One of masks 3 … 5 in a project.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct ProjectLayer {
    look: FinishParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    mask_grey: Option<MaskRuns>,
}

impl Default for ProjectFile {
    fn default() -> Self {
        let (s, x) = (Settings::default(), ProjectExtras::default());
        Self {
            format: PROJECT_FORMAT.into(),
            version: 1,
            raw_via: s.decoder.name().into(),
            deflicker: s.deflicker,
            deflicker_window: s.deflicker_window,
            deflicker_colour: s.deflicker_colour,
            deflicker_regions: s.deflicker_regions,
            hot_pixels: s.temporal.hot_pixels,
            remove_trails: s.temporal.trails,
            sky_frames: s.temporal.sky_frames,
            foreground_frames: s.temporal.ground_frames,
            use_post_processing_look: x.use_finish,
            zoom: s.zoom,
            slider_move: s.pan,
            direction: s.pan_dir,
            gentle: s.ease,
            video_format: s.format,
            fps: s.fps,
            resolution: s.resolution,
            crop_16_9: None,
            shape: Some(s.aspect),
            quality: s.quality,
            bounce: s.bounce,
            hold_last: s.hold_last,
            soft_edge: None,
            sky_circle: x.sky_radius,
            circle_edge: x.circle_edge,
            fisheye: None,
            output: None,
            frames: Vec::new(),
            look: FinishParams::default(),
            sky: FinishParams::default(),
            ground: FinishParams::default(),
            mask: None,
            mask_grey: None,
            masks: Vec::new(),
        }
    }
}

/// The project as text, with paths also relative to the folder `dir`.
pub fn project_text(s: &Settings, x: &ProjectExtras, dir: &Path) -> Result<String, String> {
    let fref = |p: &str| {
        let ap = std::path::absolute(p).unwrap_or_else(|_| p.into());
        FileRef { path: ap.to_string_lossy().to_string(), relative: crate::sys::relpath(&ap, dir), left_out: false }
    };
    let m = &s.local.mask;
    let f = ProjectFile {
        raw_via: s.decoder.name().into(),
        deflicker: s.deflicker,
        deflicker_window: s.deflicker_window,
        deflicker_colour: s.deflicker_colour,
        deflicker_regions: s.deflicker_regions,
        hot_pixels: s.temporal.hot_pixels,
        remove_trails: s.temporal.trails,
        sky_frames: s.temporal.sky_frames,
        foreground_frames: s.temporal.ground_frames,
        use_post_processing_look: x.use_finish,
        zoom: s.zoom,
        slider_move: s.pan,
        direction: s.pan_dir,
        gentle: s.ease,
        video_format: s.format,
        fps: s.fps,
        resolution: s.resolution,
        crop_16_9: None,
        shape: Some(s.aspect),
        quality: s.quality,
        bounce: s.bounce,
        hold_last: s.hold_last,
        sky_circle: x.sky_radius,
        circle_edge: x.circle_edge,
        fisheye: x.fisheye.map(|(a, b, c)| [a, b, c]),
        output: (!s.out.trim().is_empty()).then(|| fref(s.out.trim())),
        frames: s.frames.iter().map(|p| FileRef { left_out: s.skip.contains(p), ..fref(p) }).collect(),
        look: s.look.clone(),
        sky: s.local.sky.clone(),
        ground: s.local.ground.clone(),
        mask_grey: m.any().then(|| MaskRuns { size: [m.h, m.w], runs: m.to_runs() }),
        masks: if s.local.extra.iter().any(|l| l.mask.any() || l.look != FinishParams::default()) {
            s.local.extra.iter().map(|l| ProjectLayer { look: l.look.clone(), mask_grey: l.mask.any().then(|| MaskRuns { size: [l.mask.h, l.mask.w], runs: l.mask.to_runs() }) }).collect()
        } else {
            Vec::new()
        },
        ..Default::default()
    };
    toml::to_string(&f).map_err(|e| e.to_string())
}

/// Save a project (the extension is added if missing); returns the path written.
pub fn save_project(path: &str, s: &Settings, x: &ProjectExtras) -> Result<String, String> {
    let mut path = path.trim().to_string();
    if !path.to_lowercase().ends_with(PROJECT_EXT) {
        path += PROJECT_EXT;
    }
    let dir = std::path::absolute(&path).map_err(|e| e.to_string())?.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let text = project_text(s, x, &dir)?;
    std::fs::write(&path, text).map_err(|e| format!("Cannot save {path}: {e}"))?;
    Ok(path)
}

/// An opened project: the settings, the tab's extras, and the frames that were not found.
#[derive(Debug)]
pub struct Opened {
    pub settings: Settings,
    pub extras: ProjectExtras,
    pub missing: Vec<String>,
}

/// Read a project. Frames are looked for at their saved place, then relative
/// to the project (a moved or copied folder); RAW decoders not installed here
/// fall back to the built-in one.
pub fn open_project(path: &str) -> Result<Opened, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("Cannot read {}: {e}", basename(path)))?;
    let f: ProjectFile = toml::from_str(&text).map_err(|e| format!("Cannot read {}: {e}", basename(path)))?;
    if f.format != PROJECT_FORMAT {
        return Err(format!("{} is not a timelapse project.", basename(path)));
    }
    let dir = std::path::absolute(path).map_err(|e| e.to_string())?.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let mut missing = Vec::new();
    let mut frames = Vec::new();
    let mut skip = std::collections::BTreeSet::new();
    for r in &f.frames {
        let rel = dir.join(&r.relative);
        let p = if Path::new(&r.path).is_file() {
            r.path.clone()
        } else if !r.relative.is_empty() && rel.is_file() {
            rel.to_string_lossy().to_string()
        } else {
            missing.push(basename(&r.path));
            continue;
        };
        if r.left_out {
            skip.insert(p.clone());
        }
        frames.push(p);
    }
    // The video need not exist yet: keep its place if that folder exists, else next to the project.
    let out = match &f.output {
        Some(o) if Path::new(&o.path).parent().is_some_and(|p| p.is_dir()) => o.path.clone(),
        Some(o) => dir.join(if o.relative.is_empty() { basename(&o.path) } else { o.relative.clone() }).to_string_lossy().to_string(),
        None => String::new(),
    };
    let decoder = io::RawDecoder::from_name(&f.raw_via)
        .filter(|d| *d == io::RawDecoder::Auto || io::available_raw_decoders().contains(d))
        .unwrap_or(io::RawDecoder::Builtin);
    let mask = match (&f.mask_grey, &f.mask) {
        (Some(m), _) if m.size[0] > 0 && m.size[1] > 0 => finish::Mask::from_runs(&m.runs, m.size[0], m.size[1]).unwrap_or_default(),
        // An older project: an on / off mask with a soft edge of its own.
        (None, Some(m)) if m.size[0] > 0 && m.size[1] > 0 => finish::Mask::from_bits(&crate::image::Bits::from_runs(&m.runs, m.size[0], m.size[1]), f.soft_edge.unwrap_or(0.02).clamp(0.0, 0.25)),
        _ => finish::Mask::default(),
    };
    let settings = Settings {
        frames,
        skip,
        decoder,
        deflicker: f.deflicker,
        deflicker_window: f.deflicker_window.clamp(3, 31),
        deflicker_colour: f.deflicker_colour,
        deflicker_regions: f.deflicker_regions,
        base: None,
        look: f.look,
        local: {
            let mut l = Local { mask, sky: f.sky, ground: f.ground, ..Default::default() };
            for (k, pl) in f.masks.into_iter().take(finish::EXTRA_MASKS).enumerate() {
                l.extra[k].look = pl.look;
                if let Some(m) = pl.mask_grey.filter(|m| m.size[0] > 0 && m.size[1] > 0) {
                    l.extra[k].mask = finish::Mask::from_runs(&m.runs, m.size[0], m.size[1]).unwrap_or_default();
                }
            }
            l.fit_extra();
            l
        },
        temporal: temporal::Temporal {
            hot_pixels: f.hot_pixels,
            trails: f.remove_trails,
            sky_frames: f.sky_frames.clamp(1, temporal::MAX_FRAMES),
            ground_frames: f.foreground_frames.clamp(1, temporal::MAX_FRAMES),
        },
        zoom: f.zoom.clamp(0.0, 30.0),
        pan: f.slider_move.clamp(0.0, 20.0),
        pan_dir: f.direction,
        ease: f.gentle,
        format: f.video_format,
        fps: f.fps.clamp(1, 120),
        resolution: f.resolution,
        aspect: f.shape.unwrap_or(if f.crop_16_9 == Some(false) { Aspect::Frame } else { Aspect::Wide }),
        quality: f.quality.clamp(30, 100),
        bounce: f.bounce,
        hold_last: f.hold_last.clamp(0.0, 5.0),
        out,
    };
    let extras = ProjectExtras { use_finish: f.use_post_processing_look, fisheye: f.fisheye.map(|a| (a[0], a[1], a[2])), sky_radius: f.sky_circle.clamp(30.0, 100.0), circle_edge: f.circle_edge.clamp(0.0, 50.0) };
    Ok(Opened { settings, extras, missing })
}
