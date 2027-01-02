//! The command line: `panocli` runs what the window's tabs do, without a window
//! (on a server, in a script, over SSH), with the same code and the same results.
//!
//!   panocli pano      IMAGES|FOLDER… [options]    the Panorama tab
//!   panocli stack     LIGHTS|FOLDER… [options]    Star stacking (also `panostack`)
//!   panocli combine   STACK[=FILTER]… [options]   Combine channels (Post-processing)
//!   panocli finish    IMAGE [options]             Post-processing
//!   panocli timelapse FRAMES|FOLDER… [options]    Timelapse
//!   panocli run       PROJECT [-o OUT]            a saved project, made as the window would
//!
//! Panoramas, Post-processing, Timelapse and projects run the window's own code
//! on a context without a screen (`Session`); stacking calls the engine directly.
//! Nothing is written to the window's settings (`gui::set_headless`).

use crate::gui::App;
use crate::io;
use crate::stacker as sk;
use crate::stacker::channels::{CombineCfg, Filter};
use std::time::{Duration, Instant};

pub const HELP: &str = "PanoStitch on the command line: what the window's tabs do, without a window.

  panocli pano      IMAGES|FOLDER… [options]    panorama (the Panorama tab)
  panocli stack     LIGHTS|FOLDER… [options]    star stacking (the Star stacking tab)
  panocli combine   STACK[=FILTER]… [options]   combine filter stacks into colour
  panocli finish    IMAGE [options]             post-processing (presets, stretch, light, colour)
  panocli timelapse FRAMES|FOLDER… [options]    timelapse video
  panocli run       PROJECT [-o OUT]            a saved project (.ppr, .stackproj, .tlproj)

  panocli COMMAND --help   lists the options of a command.
";

const PANO_HELP: &str = "panocli pano IMAGES|FOLDER… [options]   (or a .ppr project instead of the images)

  -o FILE              output: .tif (16-bit), .jpg, .png, .fits / .xisf (32-bit, linear);
                       default panorama.tif next to the first image
  --preset NAME        day | handheld | astro | deep-sky | macro | scan (the Preset menu)
  --projection P       rectilinear | cylindrical | spherical | mercator | stereographic |
                       transverse_cylindrical | transverse_mercator | fisheye | fisheye_equisolid |
                       little_planet | tunnel | orthographic | hammer | mollweide
  --blend B            smart (default) | feather | seam | average
  --no-solve           no plate solving of the photos of the sky
  --rematch            a project: match again (else its saved matches are used)
  --yaw D, --pitch D, --roll D   turn the view (degrees)
  --auto-horizon       level the horizon automatically
  --no-even-out        keep each photo's brightness and colour as shot (they are evened out
                       where the photos overlap, except for night-sky photos)
  --vignetting         measure and take out vignetting, brightness and gradients per photo
  --no-gradients       … without the gradients per photo
  --corners EV         vignetting by hand: corners this much darker (0 = off)
  --crop               auto crop to the largest rectangle without empty areas
  --fill               fill the empty areas (auto-complete; made-up content)
  --size PCT           output size in % of the photos' resolution (default 100)
  --pre-ev EV          pre-edit every photo before stitching: exposure (EV) …
  --pre-temperature X, --pre-tint X   … and white balance (−100…100, or kelvin: 3200K)
  --pre-hot-pixels     take out the sensor's hot pixels (found from all the photos)
  --remove-trails      find satellite and aircraft trails and paint them over
  --ignore-orientation load the photos as recorded, not turned upright by their EXIF tag
                       (a project keeps its own choice)
                       (a project's groups keep their own pre-edits)
  --save-project FILE  also save the project (.ppr)
  --pairs              print each pair of images: matched points, accepted or why not
  --no-exif            save without the photos' camera data (EXIF)
  --gps                keep the GPS position in the camera data (left out by default)
  --quiet              no progress messages
";

const STACK_HELP: &str = "panocli stack LIGHT_FRAMES_OR_FOLDER… [options]   (the same as panostack)

  -o FILE             output: .tif (16-bit), .jpg, .fits / .xisf (32-bit float, linear);
                      default stacked.tif next to the first light frame
  --preset NAME       milky-way | trails | deep-sky | narrowband (the Preset menu);
                      the other options given change it, in any order
  --base FILE         base frame the others are aligned to (default: the middle one)
  --darks X           dark frames: a folder or comma-separated files
  --bias X, --flats X, --flatdarks X   bias, flat and flat-dark frames, the same way
  --mode M            accumulation | best (default) | freeze | alignonly | trails | trails-motion
  --fade F            star trails: in | out | both (fade the trails)
  --fill-gaps         star trails: fill the gaps between frames along the star motion
  --horizon V         sky region: horizontal line at V (0 = top, 1 = bottom) …
  --gradient G        … with a transition zone of G (fraction of the height)
  --auto-sky          sky region: detected automatically in the base image
  --all-sky           sky region: the whole frame (no foreground, e.g. telescope or deep-sky shots)
  --foreground FILE   the ground from this image (same framing) instead of the stack; needs a sky region
  --fg-ev EV          … brighter / darker by EV (after matching it to the stacked ground)
  --fg-no-match       … without matching its brightness
  --sigma LO,HI       sigma clipping (default 3,3)
  --half              decode RAW files at half size (faster, less memory)
  --ignore-orientation  stack the frames as the sensor recorded them, not turned
                      upright by the base frame's EXIF orientation tag
  --raw-decoder D     built-in (default) | libraw | rawtherapee | darktable | dcraw | auto
  --wb W              white balance of RAW files: camera (default) | auto | daylight
  --debayer P         colour FITS / XISF: auto (default) | mono | rggb | bggr | grbg | gbrg
  --no-reject         keep every frame (no automatic rejection)
  --normalize N       off (default) | additive | multiplicative | scaling (additive with scaling)
  --frame-gradient    take out each frame's gradient before stacking
  --distortion D      lens | complex | auto (distortion correction)
  --lp F[:S]          light pollution: deep[:strength] or uneven[:strength] (strength 0–100, default 50)
  --enhance S         enhance star light with strength S (0–100)
  --timelapse N       stack every N frames into a numbered sequence (folder <output>_timelapse)
  --bgx [DEG]         background extraction (polynomial degree, default 2)
  --bg-model M        poly (default with --bgx) | rbf
  --bg-strength PCT   take out this much of the background found (default 100)
  --bg-fisheye        circular fisheye: background measured inside the image circle only
  --colorcal          basic colour calibration (neutral sky, white stars)
  --color-noise S     reduce colour noise with strength S (5–100)
  --stretch           automatic histogram stretch instead of the sRGB curve
  --hdr, --no-auto-brightness, --linear (no tone curve), --adobe, --merge4, --dynamic-noise,
                      --no-hot-pixels (keep pixels that stick out at the same place in most frames)

 Filters (mono cameras, narrowband): read from the FITS FILTER keyword or the file name.
  --no-filters        stack all lights together, whatever their filter
  --filter TEXT=F     frames whose FILTER keyword is TEXT are filter F (e.g. --filter 1=Ha);
                      F: L R G B Ha OIII SII
  --palette P         RGB | LRGB | HaRGB | HaLRGB | SHO | HSO | HOS | OHS | HOO, or any 3 letters
                      (red, green, blue: S H O L R G B); default: suggested by the filters
  --strength F=X      a filter's strength in the colour image (e.g. --strength SII=2)
  --green X, --magenta X   take out green / magenta (0–1)
  --no-even           keep the filters' levels as they are
  --plain             save the plain stacks only (one per filter), no colour image
  --cal F:KIND=SRC    a filter's calibration: KIND darks | bias | flats | flatdarks,
                      SRC auto | own | shared | none | another filter (e.g. --cal OIII:flats=Ha)

  --preview           quick preview: up to 10 frames at low resolution, nothing saved
  --quiet             no progress messages
";

const COMBINE_HELP: &str = "panocli combine STACK[=FILTER]… [options]

  Mono stacks of several filters (FITS, XISF, TIFF) aligned on their stars, cut
  to the area all of them cover and combined into one colour image. A stack's
  filter comes from its FILTER keyword or file name, or is given (Ha.fits=Ha).

  -o FILE           output (default combined_<palette>.fits next to the first stack);
                    .fits / .xisf keep the linear data, .tif / .jpg / .png are stretched
  --palette P       as for stack (default: suggested by the filters)
  --strength F=X, --green X, --magenta X, --no-even   as for stack
  --no-crop         keep the whole frame (edges covered by only some stacks)
  and every option of panocli finish (look, stretch, presets)
";

const FINISH_HELP: &str = "panocli finish IMAGE [options]

  -o FILE            output (default <image>_final.tif); .fits / .xisf: linear
  --preset NAME      a preset saved in the Post-processing tab (without the turning, cropping, size)
  --look FILE        a preset file (.toml) saved by the Post-processing tab
  --stretch M        off | srgb | auto (MTF, automatic) | asinh | ghs   (linear data: auto)
  --bgx              background extraction (linear data), --bg-strength PCT, --bg-rbf (RBF model)
  --fisheye [CX,CY,R]  fisheye mode: masks, looks, background and auto stretch inside the image
                     circle only; found in the image, or given (fractions of the width)
  --fisheye-black    black outside the fisheye's circle
  --colorcal         colour calibration (linear data)
  --neutral          neutral background
  --exposure EV, --contrast X, --highlights X, --shadows X, --whites X, --blacks X   (−1…1)
  --texture X, --clarity X, --dehaze X   (−1…1)
  --temperature X (−100…100, or kelvin: 3200K), --tint X (−100…100)
  --saturation X (0…2), --vibrance X (−1…1)
  --mix COLOUR=HUE,SATURATION,BRIGHTNESS   (−100…100 each; repeat for more colours)
                     red, orange, yellow, green, aqua, blue, purple or magenta
  --noise X, --color-noise X, --star-reduce X (0…1), --sharpen X (0…5), --sharpen-radius PX
  --rotate DEG, --quarter N (90° turns), --mirror
  --long-edge PX     export size (0 = full), --jpeg-quality Q
  --no-exif          save without the image's camera data (EXIF)
  --gps              keep the GPS position in the camera data (left out by default)
  --quiet            no progress messages
";

const TIMELAPSE_HELP: &str = "panocli timelapse FRAMES|FOLDER… [options]   (frames in file-name order)

  -o FILE            output: .mp4 (H.264), .webm (VP9), .gif, or a folder / .tif / .png / .jpg
                     for numbered images; default timelapse.mp4 next to the first frame
  --fps N            frame rate (default 25)
  --resolution R     frames | 4k | 1440p | 1080p (default) | 720p
  --aspect A         frame | 16:9 (default) | 3:2 | 4:3 | 1:1 | 9:16
  --quality Q        1–100 (default 80)
  --deflicker D      off | light (default) | strong;  --deflicker-window N (default 7)
  --deflicker-brightness   only brightness (not each colour);  --deflicker-whole   the whole frame alike
  --hot-pixels       remove hot pixels (bright dots at the same place in every frame)
  --remove-trails    remove plane and satellite trails (and meteors) from the sky
  --sky-frames N     average the sky over N frames aligned on the stars (3, 5, 7, 9):
                     less star flicker and sky noise
  --foreground-frames N   average the foreground over N frames (3, 5, 7, 9): less noise
  --sky-mask FILE    the sky for these (white = sky, black = foreground, grey = a mix; any size); default: found
  --zoom PERCENT     slow zoom in over the video (0–30, default 0)
  --pan PERCENT[:DIR]  slider move across the frame (0–20); DIR right | left | up | down
  --skip-first N     leave out the first N frames (the camera being set up)
  --skip-last N      leave out the last N frames
  --no-ease          the move at the same speed all the way
  --bounce           play forward, then back
  --hold S           hold the last frame S seconds
  --look FILE        a Post-processing preset file (.toml) for every frame
  --quiet            no progress messages

  Needs ffmpeg for MP4 / WebM (on the PATH, next to the program, or PANOSTITCH_FFMPEG).
";

/// Run `panocli` with these arguments (without the program's name); the exit code.
pub fn main(args: Vec<String>) -> i32 {
    let Some(cmd) = args.first().cloned() else {
        print!("{HELP}");
        return 1;
    };
    let rest = args[1..].to_vec();
    let help = rest.iter().any(|a| a == "-h" || a == "--help");
    let r = match cmd.as_str() {
        "-h" | "--help" | "help" => {
            print!("{HELP}");
            return 0;
        }
        "pano" if help => Ok(print!("{PANO_HELP}")),
        "stack" if help => Ok(print!("{STACK_HELP}")),
        "combine" if help => Ok(print!("{COMBINE_HELP}")),
        "finish" if help => Ok(print!("{FINISH_HELP}")),
        "timelapse" if help => Ok(print!("{TIMELAPSE_HELP}")),
        "pano" => pano(&rest),
        "stack" => stack(&rest),
        "combine" => combine(&rest),
        "finish" => finish(&rest),
        "timelapse" => timelapse(&rest),
        "run" => run(&rest),
        _ => Err(format!("unknown command {cmd} (see panocli --help)")),
    };
    match r {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("panocli {cmd}: {e}");
            1
        }
    }
}

// --------------------------------------------------------------------------
// Arguments
// --------------------------------------------------------------------------

/// The arguments of one command, read in turn.
struct Args<'a> {
    a: &'a [String],
    i: usize,
}

impl<'a> Args<'a> {
    fn new(a: &'a [String]) -> Self {
        Self { a, i: 0 }
    }
    fn next(&mut self) -> Option<&'a str> {
        let v = self.a.get(self.i).map(|s| s.as_str());
        self.i += 1;
        v
    }
    /// The value after the option just read.
    fn value(&mut self, opt: &str) -> Result<&'a str, String> {
        self.next().ok_or_else(|| format!("{opt} needs a value"))
    }
    fn num(&mut self, opt: &str) -> Result<f64, String> {
        let v = self.value(opt)?;
        v.parse::<f64>().ok().filter(|x| x.is_finite()).ok_or_else(|| format!("{opt} needs a number, not {v}"))
    }
    /// An optional value right after the option: three numbers with commas (`--fisheye 0.5,0.33,0.3`).
    fn maybe_value(&mut self) -> Option<&'a str> {
        let v = self.a.get(self.i)?;
        if v.split(',').count() != 3 || v.split(',').any(|x| x.trim().parse::<f64>().is_err()) {
            return None;
        }
        self.i += 1;
        Some(v.as_str())
    }
    /// An optional number right after the option (`--bgx 3` or just `--bgx`).
    fn maybe_num(&mut self) -> Option<f64> {
        let v = self.a.get(self.i)?.parse::<f64>().ok()?;
        self.i += 1;
        Some(v)
    }
}

/// Image files of a folder (sorted), or the comma-separated files given.
pub fn files_of(x: &str) -> Vec<String> {
    let p = std::path::Path::new(x);
    if p.is_dir() {
        let mut v: Vec<String> = std::fs::read_dir(p)
            .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path().to_string_lossy().to_string()).filter(|f| io::is_image(f)).collect())
            .unwrap_or_default();
        v.sort();
        return v;
    }
    x.split(',').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect()
}

fn abs(p: &str) -> String {
    std::path::absolute(p).map(|q| q.to_string_lossy().to_string()).unwrap_or_else(|_| p.to_string())
}

/// `dir_of(first)/name`.
fn next_to(first: &str, name: &str) -> String {
    std::path::Path::new(first).parent().map(|d| d.join(name).to_string_lossy().to_string()).unwrap_or_else(|| name.into())
}

fn filter_arg(s: &str) -> Result<Filter, String> {
    Filter::parse(s).ok_or_else(|| format!("unknown filter {s} (L R G B Ha OIII SII)"))
}

/// A palette by its menu name or a 3-letter code.
fn palette_arg(s: &str) -> Result<CombineCfg, String> {
    if let Some(c) = CombineCfg::palette(s).or_else(|| sk::channels::PALETTES.iter().find(|p| p.name.eq_ignore_ascii_case(s)).and_then(|p| CombineCfg::palette(p.name))) {
        return Ok(c);
    }
    let c = CombineCfg { code: s.to_uppercase(), ..CombineCfg::default() };
    c.weights().map(|_| c)
}

/// Combine options shared by `stack` and `combine`, gathered first and applied
/// last ([`CombineArgs::apply`]), so their order does not matter and the palette
/// picked for the filters does not undo them.
#[derive(Default)]
struct CombineArgs {
    palette: Option<CombineCfg>,
    strength: Vec<(usize, f32)>,
    green: Option<f32>,
    magenta: Option<f32>,
    no_even: bool,
}

impl CombineArgs {
    /// True if `opt` was one of them.
    fn opt(&mut self, opt: &str, a: &mut Args) -> Result<bool, String> {
        match opt {
            "--palette" => self.palette = Some(palette_arg(a.value(opt)?)?),
            "--strength" => {
                let v = a.value(opt)?;
                let (f, x) = v.split_once('=').ok_or("--strength needs FILTER=X, e.g. SII=2")?;
                self.strength.push((filter_arg(f)?.index(), x.parse::<f32>().map_err(|_| format!("--strength: {x} is not a number"))?));
            }
            "--green" => self.green = Some(a.num(opt)? as f32),
            "--magenta" => self.magenta = Some(a.num(opt)? as f32),
            "--no-even" => self.no_even = true,
            _ => return Ok(false),
        }
        Ok(true)
    }
    /// The palette given (keeping the strengths and the crop), then the rest.
    fn apply(&self, c: &mut CombineCfg) {
        if let Some(p) = &self.palette {
            *c = CombineCfg { strength: c.strength, crop: c.crop, ..p.clone() };
        }
        for &(i, x) in &self.strength {
            c.strength[i] = x;
        }
        if let Some(g) = self.green {
            c.green = g;
        }
        if let Some(m) = self.magenta {
            c.magenta = m;
        }
        if self.no_even {
            c.even = false;
        }
    }
}

/// Progress messages, each once.
struct Say {
    quiet: bool,
    last: std::sync::Mutex<String>,
}

impl Say {
    fn new(quiet: bool) -> Self {
        Self { quiet, last: Default::default() }
    }
    fn line(&self, m: &str) {
        if self.quiet || m.trim().is_empty() {
            return;
        }
        let mut l = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if *l != m {
            *l = m.to_string();
            println!("{m}");
        }
    }
}

// --------------------------------------------------------------------------
// The window's tabs without a window
// --------------------------------------------------------------------------

/// The app on a context without a screen, frame by frame, as the window runs
/// it: the tabs' own code does the work.
pub struct Session {
    ctx: egui::Context,
    pub app: App,
    t0: Instant,
    say: Say,
    said: [String; 4],
}

impl Session {
    /// Open these images or project files (as `panostitch FILES` would).
    pub fn open(paths: Vec<String>, quiet: bool) -> Self {
        crate::gui::set_headless();
        let ctx = egui::Context::default();
        let app = App::with_context(&ctx, paths);
        // Camera data kept, GPS left out (not the window's last choice); the commands' options change it.
        crate::gui::set_camera_data(true, false);
        // The tabs' greetings ("Add images to begin") are not printed.
        let mut s = Self { ctx, app, t0: Instant::now(), say: Say::new(true), said: Default::default() };
        s.frames(3);
        s.say.quiet = quiet;
        s
    }
    pub fn frame(&mut self) {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0))), time: Some(self.t0.elapsed().as_secs_f64()), ..Default::default() };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.frame(ui));
        // No screen: the textures are dropped.
        out.textures_delta.clear();
        let now = [self.app.stitch.t_status(), self.app.stack.t_status(), self.app.finish.t_status(), self.app.timelapse.t_status()].map(|s| s.to_string());
        for (k, st) in now.into_iter().enumerate() {
            if st != self.said[k] {
                self.say.line(&st);
                self.said[k] = st;
            }
        }
    }
    pub fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame();
        }
    }
    /// An error if the step just asked for was turned away because another
    /// was still running (it would be skipped without a word otherwise).
    pub fn started(&mut self) -> Result<(), String> {
        let st = [self.app.stitch.t_status(), self.app.stack.t_status(), self.app.finish.t_status(), self.app.timelapse.t_status()];
        match st.iter().find(|s| s.starts_with("Busy")) {
            Some(s) => Err(s.to_string()),
            None => Ok(()),
        }
    }
    /// Run until no tab is busy (for a few frames in a row: a job may start the next).
    pub fn wait(&mut self) {
        let mut idle = 0;
        while idle < 5 {
            self.frame();
            if self.app.busy() {
                idle = 0;
                std::thread::sleep(Duration::from_millis(30));
            } else {
                idle += 1;
            }
        }
    }
}

/// An error unless the tab says its save succeeded (`saved`: the file it wrote).
/// Not from the file being there (it may be left from an earlier run) nor from
/// the status text (its failures are worded in many ways).
fn written(saved: Option<&str>, path: &str, status: &str) -> Result<(), String> {
    match saved {
        Some(f) if std::path::Path::new(f).exists() => Ok(()),
        _ => Err(format!("{path} not written: {status}")),
    }
}

// --------------------------------------------------------------------------
// panocli pano
// --------------------------------------------------------------------------

fn pano(args: &[String]) -> Result<(), String> {
    let mut a = Args::new(args);
    let mut inputs: Vec<String> = Vec::new();
    let (mut out, mut preset, mut proj, mut blend, mut save_project) = (None, None, None, None, None);
    let (mut rematch, mut horizon, mut vignetting, mut crop, mut fill, mut quiet) = (false, false, false, false, false, false);
    // Only when given: a project keeps its own.
    let (mut solve, mut gradients): (Option<bool>, Option<bool>) = (None, None);
    let mut show_pairs = false;
    // Camera data kept, its GPS position left out, unless asked.
    let mut camera = (true, false);
    let (mut angles, mut corners, mut size): ([Option<f64>; 3], Option<f64>, Option<f64>) = ([None; 3], None, None);
    // Pre-edit settings given: (ev, temperature, tint).
    let mut pre: (Option<f64>, Option<f64>, Option<f64>) = (None, None, None);
    let mut ignore_orient = false;
    let mut even = true;
    let (mut hot, mut remove_trails) = (None, false);
    while let Some(o) = a.next() {
        match o {
            "-o" => out = Some(abs(a.value(o)?)),
            "--pre-ev" => pre.0 = Some(a.num(o)?.clamp(-5.0, 5.0)),
            "--ignore-orientation" => ignore_orient = true,
            "--pre-hot-pixels" => hot = Some(true),
            "--remove-trails" => remove_trails = true,
            "--pre-temperature" => {
                let v = a.value(o)?;
                pre.1 = Some(match v.trim().strip_suffix(['K', 'k']) {
                    Some(k) => crate::finish::temperature_from_kelvin(k.trim().parse::<f64>().map_err(|_| format!("{o}: not a temperature: {v}"))?),
                    None => crate::finish::temperature_from_slider(v.trim().parse::<f64>().map_err(|_| format!("{o}: not a number: {v}"))?),
                });
            }
            "--pre-tint" => pre.2 = Some(crate::finish::tint_from_slider(a.num(o)?)),
            // Removed in v0.5 (noise reduction belongs to the whole panorama): old scripts still run.
            "--pre-noise" | "--pre-color-noise" => {
                a.num(o)?;
                eprintln!("Note: {o} is no longer supported and is ignored; reduce the noise of the panorama with panocli finish --noise / --color-noise.");
            }
            "--preset" => preset = Some(a.value(o)?.to_string()),
            "--projection" => proj = Some(crate::stitcher::Projection::from_name(a.value(o)?).ok_or("unknown projection (see --help)")?),
            "--blend" => blend = Some(crate::stitcher::Blend::from_name(a.value(o)?).ok_or("unknown blend (smart, feather, seam, average)")?),
            "--no-solve" => solve = Some(false),
            "--rematch" => rematch = true,
            "--yaw" => angles[0] = Some(a.num(o)?),
            "--pitch" => angles[1] = Some(a.num(o)?),
            "--roll" => angles[2] = Some(a.num(o)?),
            "--auto-horizon" => horizon = true,
            "--vignetting" => vignetting = true,
            "--no-even-out" => even = false,
            "--no-gradients" => gradients = Some(false),
            "--corners" => corners = Some(a.num(o)?),
            "--crop" => crop = true,
            "--fill" => fill = true,
            "--size" => size = Some(a.num(o)?),
            "--save-project" => save_project = Some(abs(a.value(o)?)),
            "--quiet" => quiet = true,
            "--pairs" => show_pairs = true,
            "--no-exif" => camera.0 = false,
            "--gps" => camera.1 = true,
            _ if o.starts_with('-') => return Err(format!("unknown option {o} (see panocli pano --help)")),
            _ => inputs.extend(files_of(o).iter().map(|p| abs(p))),
        }
    }
    if inputs.is_empty() {
        return Err("no images given".into());
    }
    let project = inputs.len() == 1 && crate::gui::stitch::is_project(&inputs[0]);
    let first = inputs[0].clone();
    let mut s = if ignore_orient {
        // The choice must be made before the photos are read.
        let mut s = Session::open(vec![], quiet);
        s.app.stitch.cli_params().ignore_orient = true;
        if project {
            s.app.stitch.open_project(&inputs[0]);
        } else {
            s.app.stitch.add_paths(inputs);
        }
        s
    } else {
        Session::open(inputs, quiet)
    };
    crate::gui::set_camera_data(camera.0, camera.1);
    s.wait();
    let st = &mut s.app.stitch;
    if st.t_items() < 2 {
        return Err(format!("needs two or more images: {}", st.t_status()));
    }
    if let Some(name) = preset {
        let full = match name.as_str() {
            "day" => "day landscape",
            "handheld" | "phone" | "indoors" => "handheld / phone / indoors",
            "astro" | "night" => "astro / night landscape",
            "deep-sky" => "deep-sky mosaic",
            "macro" => "macro / microscope",
            "scan" => "scan / flat document",
            n => n,
        };
        st.cli_preset(full).ok_or_else(|| format!("unknown preset {name} (day, handheld, astro, deep-sky, macro, scan)"))?;
    }
    st.cli_auto_even(even);
    // New photos: plate solving and gradients per photo on unless turned off; a project as saved unless an option says.
    if let Some(v) = solve.or((!project).then_some(true)) {
        st.t_set_solve(v);
    }
    if let Some(b) = blend {
        st.cli_params().blend = b;
    }
    if let Some(v) = gradients.or((!project).then_some(true)) {
        st.cli_params().tilts = v;
    }
    s.wait();
    let pre_changed = s.app.stitch.cli_pre(|e| {
        e.ev = pre.0.unwrap_or(e.ev);
        e.temperature = pre.1.unwrap_or(e.temperature);
        e.tint = pre.2.unwrap_or(e.tint);
    }, hot);
    if pre_changed {
        s.started()?;
        s.wait();
    }
    if remove_trails {
        s.app.stitch.find_trails();
        s.started()?;
        s.wait();
    }
    if !project || rematch || s.app.stitch.t_pano_size().is_none() {
        s.app.stitch.t_run_all();
        s.started()?;
        s.wait();
    }
    if show_pairs {
        // Printed also with --quiet: asked for.
        for m in s.app.stitch.t_pair_msgs() {
            println!("{m}");
        }
    }
    if s.app.stitch.t_pano_size().is_none() || s.app.stitch.t_pairs_ok() == 0 {
        return Err(format!("no panorama (no two images matched): {}", s.app.stitch.t_status()));
    }
    let st = &mut s.app.stitch;
    if let Some(p) = proj {
        st.t_set_projection(p);
        s.wait();
    }
    let st = &mut s.app.stitch;
    if angles.iter().any(|a| a.is_some()) {
        let (y, p, r) = st.t_angles();
        st.t_set_angles(angles[0].unwrap_or(y), angles[1].unwrap_or(p), angles[2].unwrap_or(r));
        s.wait();
    }
    if horizon {
        if !s.app.stitch.t_auto_horizon() {
            s.say.line(&format!("Auto horizon not done: {}", s.app.stitch.t_status()));
        }
        s.wait();
    }
    if vignetting {
        s.app.stitch.t_auto_vignetting();
        s.started()?;
        s.wait();
    }
    if let Some(ev) = corners {
        s.app.stitch.cli_corners_ev(ev.max(0.0));
        s.wait();
    }
    if crop {
        s.app.stitch.t_crop();
        s.started()?;
        s.wait();
    }
    if fill {
        s.app.stitch.t_set_autofill(true);
    }
    if let Some(pct) = size {
        s.app.stitch.t_set_out_pct(pct.clamp(1.0, 400.0));
    }
    if let Some(p) = save_project {
        let m = s.app.stitch.save_project(&p)?;
        s.say.line(&m);
    }
    let out = out.unwrap_or_else(|| next_to(&first, "panorama.tif"));
    s.wait();
    if let Some((max, share)) = s.app.stitch.t_enlargement().filter(|e| e.1 > 0.02) {
        s.say.line(&format!("Note: {:.0} % of the panorama is enlarged (up to {max:.1}× the camera's pixels): softer and noisier there. A smaller --size helps; up to the zenith, --projection stereographic or fisheye enlarges the top of the sky much less than mercator, cylindrical or spherical.", share * 100.0));
    }
    s.app.stitch.t_save(&out);
    s.started()?;
    s.wait();
    written(s.app.stitch.t_last_saved(), &out, s.app.stitch.t_status())
}

// --------------------------------------------------------------------------
// panocli stack (and panostack)
// --------------------------------------------------------------------------

/// `panostack`: the stacking options, exit code.
pub fn stack_main(args: Vec<String>) -> i32 {
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        print!("{}", STACK_HELP.replacen("panocli stack", "panostack", 1));
        return if args.is_empty() { 1 } else { 0 };
    }
    match stack(&args) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("panostack: {e}");
            1
        }
    }
}

/// The `stack` options as given.
struct StackArgs {
    cfg: sk::StackConfig,
    stars: Vec<String>,
    sky: sk::Sky,
    output: Option<String>,
    preview: bool,
    quiet: bool,
    preset: Option<String>,
    filters: bool,
    map: Vec<(String, Filter)>,
    cal: Vec<(Filter, sk::CalKind, sk::CalSource)>,
    bg_model: Option<sk::BgModel>,
    combine: CombineArgs,
}

/// The options on top of `cfg` (the defaults, or a preset's).
fn stack_args(args: &[String], cfg: sk::StackConfig) -> Result<StackArgs, String> {
    let mut p = StackArgs {
        cfg,
        stars: Vec::new(),
        sky: sk::Sky { mode: sk::SkyMode::None, line: None, gradient: 0.0, mask: crate::image::Bits::new(0, 0), feather: 0.01 },
        output: None,
        preview: false,
        quiet: false,
        preset: None,
        filters: true,
        map: Vec::new(),
        cal: Vec::new(),
        bg_model: None,
        combine: CombineArgs::default(),
    };
    let mut a = Args::new(args);
    let files = |s: &str| files_of(s).iter().map(|p| abs(p)).collect::<Vec<_>>();
    while let Some(o) = a.next() {
        if p.combine.opt(o, &mut a)? {
            continue;
        }
        match o {
            "-o" => p.output = Some(a.value(o)?.to_string()),
            "--preset" => p.preset = Some(a.value(o)?.to_string()),
            "--base" => p.cfg.base = Some(abs(a.value(o)?)),
            "--darks" => p.cfg.darks = files(a.value(o)?),
            "--bias" => p.cfg.bias = files(a.value(o)?),
            "--flats" => p.cfg.flats = files(a.value(o)?),
            "--flatdarks" => p.cfg.flatdarks = files(a.value(o)?),
            "--mode" => {
                let m = a.value(o)?;
                match m {
                    "trails" | "trails-motion" => {
                        p.cfg.composition = sk::Composition::StarTrails;
                        p.cfg.motion_effect = m == "trails-motion";
                    }
                    _ => {
                        p.cfg.align_mode = match m {
                            "accumulation" => sk::AlignMode::Accumulation,
                            "best" => sk::AlignMode::Best,
                            "freeze" => sk::AlignMode::Freeze,
                            "alignonly" => sk::AlignMode::AlignOnly,
                            _ => return Err(format!("unknown mode {m} (trails, trails-motion, accumulation, best, freeze, alignonly)")),
                        };
                        // The last --mode wins: no star trails left from an earlier one.
                        p.cfg.composition = sk::Composition::AlignStars;
                        p.cfg.motion_effect = false;
                    }
                }
            }
            "--fade" => {
                p.cfg.trails.0 = match a.value(o)? {
                    "in" => sk::Fade::In,
                    "out" => sk::Fade::Out,
                    "both" => sk::Fade::Both,
                    f => return Err(format!("unknown fade {f}")),
                }
            }
            "--fill-gaps" => p.cfg.trails.1 = true,
            "--auto-sky" => p.sky.mode = sk::SkyMode::Automatic,
            "--all-sky" => p.sky.mode = sk::SkyMode::All,
            "--foreground" => p.cfg.foreground.path = abs(a.value(o)?),
            "--fg-ev" => p.cfg.foreground.ev = a.num(o)?,
            "--fg-no-match" => p.cfg.foreground.match_brightness = false,
            "--horizon" => {
                let v = a.num(o)?;
                p.sky.mode = if p.sky.gradient > 0.0 { sk::SkyMode::Gradient } else { sk::SkyMode::BoundaryLine };
                p.sky.line = Some((0.0, v, 1.0, v));
            }
            "--gradient" => {
                p.sky.gradient = a.num(o)?;
                // With a horizon line (before or after): a gradient across it; else the region chosen stays.
                if p.sky.line.is_some() {
                    p.sky.mode = sk::SkyMode::Gradient;
                }
            }
            "--sigma" => {
                let v: Vec<f64> = a.value(o)?.split(',').filter_map(|x| x.parse().ok()).collect();
                if v.len() != 2 {
                    return Err("--sigma needs LO,HI".into());
                }
                p.cfg.sigma = sk::Sigma { low: v[0], high: v[1], iters: 3 };
            }
            "--half" => p.cfg.raw.half = true,
            "--ignore-orientation" => p.cfg.upright = false,
            "--raw-decoder" => {
                let d = a.value(o)?;
                p.cfg.raw.decoder = io::RawDecoder::from_name(d).ok_or_else(|| format!("unknown RAW decoder {d}"))?;
            }
            "--wb" => {
                let w = a.value(o)?;
                p.cfg.raw.wb = io::WhiteBalance::from_name(w).ok_or_else(|| format!("unknown white balance {w}"))?;
            }
            "--debayer" => {
                let d = a.value(o)?;
                p.cfg.raw.cfa = io::Cfa::ALL.iter().copied().find(|c| c.name().eq_ignore_ascii_case(d) || format!("{c:?}").eq_ignore_ascii_case(d)).ok_or_else(|| format!("unknown pattern {d}"))?;
            }
            "--no-reject" => p.cfg.reject.auto = false,
            "--normalize" => {
                p.cfg.normalize = match a.value(o)? {
                    "off" => sk::Normalize::Off,
                    "additive" => sk::Normalize::Additive,
                    "multiplicative" => sk::Normalize::Multiplicative,
                    "scaling" => sk::Normalize::AdditiveScaling,
                    n => return Err(format!("unknown normalisation {n}")),
                }
            }
            "--frame-gradient" => p.cfg.frame_gradient = true,
            "--distortion" => {
                let d = a.value(o)?;
                let mut c = d.chars();
                let d = c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default();
                p.cfg.distortion = sk::Distortion::from_name(&d).ok_or_else(|| format!("unknown distortion correction \"{d}\""))?;
            }
            "--lp" => {
                let v = a.value(o)?;
                let f: Vec<&str> = v.split(':').collect();
                p.cfg.light_pollution.filter = match f[0] {
                    "deep" => sk::Pollution::DeepSky,
                    "uneven" => sk::Pollution::Uneven,
                    _ => return Err("--lp needs deep or uneven".into()),
                };
                p.cfg.light_pollution.strength = f.get(1).and_then(|v| v.parse().ok()).unwrap_or(50.0);
            }
            "--enhance" => p.cfg.enhance_stars = (true, a.num(o)?),
            "--timelapse" => p.cfg.timelapse = (true, a.num(o)? as usize),
            "--adobe" => p.cfg.color_space = sk::ColorSpace::AdobeRgb,
            "--bgx" => p.cfg.bg_extraction = (true, a.maybe_num().map(|d| d as usize).unwrap_or(2)),
            "--bg-model" => {
                p.bg_model = Some(match a.value(o)? {
                    "rbf" => sk::BgModel::Rbf,
                    "poly" | "polynomial" => sk::BgModel::Polynomial,
                    m => return Err(format!("unknown background model {m}")),
                })
            }
            "--bg-strength" => p.cfg.bg_strength = (a.num(o)? / 100.0).clamp(0.0, 1.0),
            "--bg-fisheye" => p.cfg.bg_fisheye = true,
            "--colorcal" => p.cfg.color_calibration = true,
            "--color-noise" => p.cfg.color_noise = (true, a.num(o)?),
            "--stretch" => p.cfg.tone = sk::Tone::Stretch,
            "--hdr" => p.cfg.hdr = true,
            "--no-auto-brightness" => p.cfg.auto_brightness = false,
            "--linear" => p.cfg.tone = sk::Tone::Linear,
            "--merge4" => p.cfg.merge4 = true,
            "--dynamic-noise" => p.cfg.dynamic_noise = true,
            "--no-hot-pixels" => p.cfg.hot_pixels = false,
            "--no-filters" => p.filters = false,
            "--filter" => {
                let v = a.value(o)?;
                let (t, f) = v.split_once('=').ok_or("--filter needs TEXT=FILTER, e.g. 1=Ha")?;
                p.map.push((t.trim().to_string(), filter_arg(f)?));
            }
            "--plain" => p.cfg.plain = true,
            "--cal" => {
                let v = a.value(o)?;
                let bad = || format!("--cal needs FILTER:KIND=SOURCE, e.g. OIII:flats=Ha (not {v})");
                let (fk, src) = v.split_once('=').ok_or_else(bad)?;
                let (f, k) = fk.split_once(':').ok_or_else(bad)?;
                let kind = match k {
                    "darks" | "dark" => sk::CalKind::Dark,
                    "bias" => sk::CalKind::Bias,
                    "flats" | "flat" => sk::CalKind::Flat,
                    "flatdarks" | "flatdark" => sk::CalKind::FlatDark,
                    _ => return Err(bad()),
                };
                let src = sk::CalSource::from_key(src).or_else(|| Filter::parse(src).map(sk::CalSource::From)).ok_or_else(bad)?;
                p.cal.push((filter_arg(f)?, kind, src));
            }
            "--preview" => p.preview = true,
            "--quiet" => p.quiet = true,
            _ if o.starts_with('-') => return Err(format!("unknown option {o} (see --help)")),
            _ => p.stars.extend(files(o)),
        }
    }
    Ok(p)
}

/// Light frames whose header or name says dark, flat, bias or flat-dark go to
/// their own group, as in the window (a whole night's folder); the filters
/// from the headers or names are tagged. Returns the lights' filters.
fn sort_frames(p: &mut StackArgs) -> Vec<Filter> {
    let cfg = &mut p.cfg;
    p.stars.retain(|f| {
        let to = match io::frame_kind(f) {
            Some(io::FrameKind::Dark) => &mut cfg.darks,
            Some(io::FrameKind::Bias) => &mut cfg.bias,
            Some(io::FrameKind::Flat) => &mut cfg.flats,
            Some(io::FrameKind::FlatDark) => &mut cfg.flatdarks,
            _ => return true,
        };
        if !to.contains(f) {
            to.push(f.clone());
        }
        false
    });
    // Filters from the headers or names (lights, flats, flat darks), as the window tags them.
    let mut fs: Vec<Filter> = Vec::new();
    if p.filters {
        for f in p.stars.iter().chain(&cfg.flats).chain(&cfg.flatdarks) {
            let filter = io::filter_of(f).or_else(|| io::filter_text(f).and_then(|t| p.map.iter().find(|(k, _)| k.eq_ignore_ascii_case(&t)).map(|m| m.1)));
            if let Some(filter) = filter {
                cfg.filters.insert(f.clone(), filter);
                if p.stars.contains(f) && !fs.contains(&filter) {
                    fs.push(filter);
                }
            }
        }
        fs.sort();
    }
    fs
}

fn stack(args: &[String]) -> Result<(), String> {
    let mut p = stack_args(args, sk::StackConfig::default())?;
    let mut fs = sort_frames(&mut p);
    if p.stars.is_empty() {
        return Err("no light frames given".into());
    }
    // A preset first, then the options given on top of it (they win, as in `panocli finish`).
    let preset = p.preset.clone();
    if let Some(name) = preset {
        let full = match name.as_str() {
            "milky-way" | "milkyway" | "landscape" => "Milky Way landscape",
            "trails" => "Star trails",
            "deep-sky" | "deepsky" => "Deep sky (telescope)",
            "narrowband" | "mono" => "Narrowband / mono (telescope)",
            n => n,
        };
        if !sk::STACK_PRESETS.contains(&full) {
            return Err(format!("unknown preset {name} (milky-way, trails, deep-sky, narrowband)"));
        }
        let mut base = sk::StackConfig::default();
        sk::apply_preset(&mut base, full, &fs);
        let region = base.sky.mode;
        p = stack_args(args, base)?;
        fs = sort_frames(&mut p);
        // The preset's sky region unless one was given.
        if p.sky.mode == sk::SkyMode::None {
            p.sky.mode = region;
        }
    }
    let mut cfg = p.cfg;
    if let Some(m) = p.bg_model {
        cfg.bg_model = m;
        cfg.bg_extraction.0 = true;
    }
    if fs.len() > 1 && p.combine.palette.is_none() {
        if let Some(c) = cfg.combine.for_filters(&fs) {
            let strength = cfg.combine.strength;
            cfg.combine = CombineCfg { strength, ..c };
        }
    }
    p.combine.apply(&mut cfg.combine);
    for (f, k, src) in p.cal {
        cfg.cal_source.insert((f, k), src);
    }
    cfg.output = p.output.map(|o| abs(&o)).unwrap_or_else(|| next_to(&p.stars[0], "stacked.tif"));
    cfg.stars = p.stars;
    cfg.sky = p.sky;
    let (preview, quiet) = (p.preview, p.quiet);
    let say = Say::new(quiet);
    if fs.len() > 1 {
        say.line(&format!("Filters: {} (palette {})", fs.iter().map(|f| f.name()).collect::<Vec<_>>().join(", "), cfg.combine.code));
    }
    let progress = |m: &str| -> Result<(), String> {
        say.line(m);
        Ok(())
    };
    let r = sk::stack(&cfg, preview, &progress, None)?;
    print!("{}", sk::report_text(&r.report));
    println!("\nProcess log:");
    for l in &r.log {
        println!("  {l}");
    }
    if r.saved.is_empty() {
        println!("Nothing saved (quick preview).");
    } else {
        println!("Saved: {}", r.saved.join(", "));
    }
    Ok(())
}

// --------------------------------------------------------------------------
// panocli finish / combine
// --------------------------------------------------------------------------

/// The Post-processing options; true if `opt` was one.
fn finish_opt(opt: &str, a: &mut Args, p: &mut crate::finish::FinishParams, look: &mut Option<String>, preset: &mut Option<String>) -> Result<bool, String> {
    use crate::finish::StretchMode;
    let c = |v: f64| v.clamp(-1.0, 1.0);
    match opt {
        "--preset" => *preset = Some(a.value(opt)?.to_string()),
        "--look" => *look = Some(abs(a.value(opt)?)),
        "--stretch" => {
            p.stretch = match a.value(opt)? {
                "off" => StretchMode::Off,
                "srgb" => StretchMode::Srgb,
                "auto" | "mtf" => StretchMode::MtfAuto,
                "asinh" => StretchMode::Asinh,
                "ghs" => StretchMode::Ghs,
                m => return Err(format!("unknown stretch {m} (off, srgb, auto, asinh, ghs)")),
            }
        }
        "--bgx" => p.bg_extraction = true,
        "--bg-strength" => p.bg_strength = (a.num(opt)? / 100.0).clamp(0.0, 1.0),
        "--bg-rbf" => p.bg_rbf = true,
        "--fisheye" => {
            // Given as CX,CY,R; else found in the image once it is open (marked by −1).
            let v: Vec<f64> = a.maybe_value().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
            p.fisheye = Some(if v.len() == 3 && v[2] > 0.0 { [v[0], v[1], v[2]] } else { [-1.0; 3] });
        }
        "--fisheye-black" => p.fisheye_black = true,
        "--texture" => p.texture = c(a.num(opt)?),
        "--clarity" => p.clarity = c(a.num(opt)?),
        "--dehaze" => p.dehaze = c(a.num(opt)?),
        "--colorcal" => p.color_calibration = true,
        "--neutral" => p.neutral_bg = true,
        "--exposure" => p.exposure = a.num(opt)?.clamp(-5.0, 5.0),
        "--contrast" => p.contrast = c(a.num(opt)?),
        "--highlights" => p.highlights = c(a.num(opt)?),
        "--shadows" => p.shadows = c(a.num(opt)?),
        "--whites" => p.whites = c(a.num(opt)?),
        "--blacks" => p.blacks = c(a.num(opt)?),
        "--temperature" => {
            let v = a.value(opt)?;
            p.temperature = match v.trim().strip_suffix(['K', 'k']) {
                Some(k) => crate::finish::temperature_from_kelvin(k.trim().parse::<f64>().map_err(|_| format!("{opt}: not a temperature: {v}"))?),
                None => crate::finish::temperature_from_slider(v.trim().parse::<f64>().map_err(|_| format!("{opt}: not a number: {v}"))?),
            };
        }
        "--tint" => p.tint = crate::finish::tint_from_slider(a.num(opt)?),
        "--saturation" => p.saturation = a.num(opt)?.clamp(0.0, 2.0),
        "--vibrance" => p.vibrance = c(a.num(opt)?),
        "--mix" => {
            let v = a.value(opt)?;
            let wrong = || format!("{opt}: expected COLOUR=HUE,SATURATION,BRIGHTNESS, e.g. blue=0,-20,-40, not {v}");
            let (name, n) = v.split_once('=').ok_or_else(wrong)?;
            let i = crate::mixer::COLOURS.iter().position(|c| c.0.eq_ignore_ascii_case(name.trim())).ok_or_else(|| format!("{opt}: no colour {name} ({})", crate::mixer::COLOURS.map(|c| c.0).join(", ")))?;
            let n: Vec<f64> = n.split(',').map(|x| x.trim().parse::<f64>()).collect::<Result<_, _>>().map_err(|_| wrong())?;
            let [h, s, b] = n[..] else { return Err(wrong()) };
            p.mixer[i] = [h, s, b].map(|x| c(x / 100.0));
        }
        "--noise" => p.noise = a.num(opt)?.clamp(0.0, 1.0),
        "--color-noise" => p.color_noise = a.num(opt)?.clamp(0.0, 1.0),
        "--star-reduce" => p.star_reduce = a.num(opt)?.clamp(0.0, 1.0),
        "--sharpen" => p.sharpen = a.num(opt)?.clamp(0.0, 5.0),
        "--sharpen-radius" => p.sharpen_radius = a.num(opt)?.clamp(0.5, 10.0),
        "--rotate" => p.angle = a.num(opt)?,
        "--quarter" => p.quarter = (a.num(opt)?.rem_euclid(4.0)) as u8,
        "--mirror" => p.flip_h = true,
        "--long-edge" => p.long_edge = a.num(opt)?.max(0.0) as usize,
        "--jpeg-quality" => p.jpeg_quality = a.num(opt)?.clamp(1.0, 100.0) as u8,
        _ => return Ok(false),
    }
    Ok(true)
}

/// The image open in Post-processing gets the look asked for and is saved to `out`.
fn finish_and_save(s: &mut Session, set: &[String], look: Option<String>, preset: Option<String>, out: &str) -> Result<(), String> {
    if let Some(name) = preset {
        if !s.app.finish.cli_presets().contains(&name) {
            return Err(format!("no preset {name} (saved: {})", s.app.finish.cli_presets().join(", ")));
        }
        s.app.finish.t_apply_preset(&name);
    }
    if let Some(f) = look {
        let t = std::fs::read_to_string(&f).map_err(|e| format!("{f}: {e}"))?;
        let pr: toml::Table = t.parse().map_err(|e| format!("{f}: {e}"))?;
        // A preset file holds the look under [look]; a plain settings file is the look itself.
        let body = pr.get("look").cloned().unwrap_or(toml::Value::Table(pr));
        let lk: crate::finish::FinishParams = body.try_into().map_err(|e| format!("{f}: {e}"))?;
        let p = s.app.finish.cli_params();
        *p = crate::finish::FinishParams { quarter: p.quarter, flip_h: p.flip_h, angle: p.angle, auto_crop: p.auto_crop, crop: p.crop, fisheye: p.fisheye, fisheye_black: p.fisheye_black, long_edge: p.long_edge, jpeg_quality: p.jpeg_quality, ..lk };
    }
    // Options given on the command line win over the preset.
    let mut a = Args::new(set);
    let (mut l2, mut p2) = (None, None);
    while let Some(o) = a.next() {
        finish_opt(o, &mut a, s.app.finish.cli_params(), &mut l2, &mut p2)?;
    }
    if s.app.finish.cli_params().fisheye == Some([-1.0; 3]) {
        s.app.finish.cli_find_fisheye()?;
    }
    s.wait();
    s.app.finish.t_set_out(out);
    s.app.finish.t_save();
    s.started()?;
    s.wait();
    written(s.app.finish.t_last_saved(), out, s.app.finish.t_status())
}

/// Splits the arguments: the Post-processing options (kept to apply after the
/// image is open) and the others.
fn split_finish(args: &[String]) -> Result<(Vec<String>, Vec<String>, Option<String>, Option<String>), String> {
    let (mut fin, mut other) = (Vec::new(), Vec::new());
    let (mut look, mut preset) = (None, None);
    let mut a = Args::new(args);
    let mut dummy = crate::finish::FinishParams::default();
    while let Some(o) = a.next() {
        let start = a.i - 1;
        if finish_opt(o, &mut a, &mut dummy, &mut look, &mut preset)? {
            if o != "--preset" && o != "--look" {
                fin.extend(args[start..a.i].iter().cloned());
            }
        } else {
            other.push(o.to_string());
        }
    }
    Ok((fin, other, look, preset))
}

fn finish(args: &[String]) -> Result<(), String> {
    let (fin, other, look, preset) = split_finish(args)?;
    let (mut input, mut out, mut quiet) = (None, None, false);
    let mut camera = (true, false);
    let mut a = Args::new(&other);
    while let Some(o) = a.next() {
        match o {
            "-o" => out = Some(abs(a.value(o)?)),
            "--quiet" => quiet = true,
            "--no-exif" => camera.0 = false,
            "--gps" => camera.1 = true,
            _ if o.starts_with('-') => return Err(format!("unknown option {o} (see panocli finish --help)")),
            _ if input.is_none() => input = Some(abs(o)),
            _ => return Err("one image at a time".into()),
        }
    }
    let input = input.ok_or("no image given")?;
    let mut s = Session::open(vec![], quiet);
    crate::gui::set_camera_data(camera.0, camera.1);
    s.app.show_finish();
    s.app.finish.open(&input);
    s.wait();
    if s.app.finish.t_loaded().is_none() {
        return Err(format!("{input} not opened: {}", s.app.finish.t_status()));
    }
    let stem = std::path::Path::new(&input).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "image".into());
    let out = out.unwrap_or_else(|| next_to(&input, &format!("{stem}_final.tif")));
    finish_and_save(&mut s, &fin, look, preset, &out)
}

fn combine(args: &[String]) -> Result<(), String> {
    let (fin, other, look, preset) = split_finish(args)?;
    let mut cc = CombineCfg::default();
    let mut given = CombineArgs::default();
    let (mut out, mut quiet) = (None, false);
    let mut stacks: Vec<(String, Filter)> = Vec::new();
    let mut a = Args::new(&other);
    while let Some(o) = a.next() {
        if given.opt(o, &mut a)? {
            continue;
        }
        match o {
            "-o" => out = Some(abs(a.value(o)?)),
            "--no-crop" => cc.crop = false,
            "--quiet" => quiet = true,
            _ if o.starts_with('-') => return Err(format!("unknown option {o} (see panocli combine --help)")),
            _ => {
                let (p, f) = match o.rsplit_once('=') {
                    Some((p, f)) => (abs(p), filter_arg(f)?),
                    None => {
                        let p = abs(o);
                        let f = io::filter_of(&p).ok_or_else(|| format!("{o}: no filter in its header or name; give it as {o}=Ha"))?;
                        (p, f)
                    }
                };
                stacks.push((p, f));
            }
        }
    }
    if stacks.len() < 2 {
        return Err("needs two or more stacks".into());
    }
    let have: Vec<Filter> = stacks.iter().map(|s| s.1).collect();
    if given.palette.is_none() {
        if let Some(c) = cc.for_filters(&have) {
            cc = CombineCfg { strength: cc.strength, crop: cc.crop, ..c };
        }
    }
    given.apply(&mut cc);
    if !cc.fits(&have) {
        return Err(format!("palette {} needs filters that are not there ({})", cc.code, have.iter().map(|f| f.name()).collect::<Vec<_>>().join(", ")));
    }
    let mut s = Session::open(vec![], quiet);
    s.app.show_finish();
    s.app.finish.t_combine(stacks.clone());
    *s.app.finish.t_combine_cfg() = cc.clone();
    s.wait();
    s.app.finish.t_recombine();
    s.started()?;
    s.wait();
    if s.app.finish.t_image_size().is_none() {
        return Err(format!("not combined: {}", s.app.finish.t_status()));
    }
    let name = format!("combined_{}.fits", if cc.mix.is_some() { "mix".to_string() } else { cc.code.clone() });
    let out = out.unwrap_or_else(|| next_to(&stacks[0].0, &name));
    finish_and_save(&mut s, &fin, look, preset, &out)
}

// --------------------------------------------------------------------------
// panocli timelapse
// --------------------------------------------------------------------------

fn timelapse(args: &[String]) -> Result<(), String> {
    use crate::timelapse::{Aspect, Deflicker, Format, Pan, Resolution};
    let mut frames: Vec<String> = Vec::new();
    let (mut out, mut look, mut quiet) = (None, None, false);
    let mut t = crate::timelapse::Settings::default();
    let mut skip = (0usize, 0usize);
    // Percent; a value of 0.5 or less is a fraction, as these options were first described.
    let percent = |v: f64| if v.abs() <= 0.5 { 100.0 * v } else { v };
    let mut a = Args::new(args);
    while let Some(o) = a.next() {
        match o {
            "-o" => out = Some(abs(a.value(o)?)),
            "--fps" => t.fps = a.num(o)?.clamp(1.0, 120.0) as u32,
            "--resolution" => {
                t.resolution = match a.value(o)? {
                    "frames" => Resolution::Frames,
                    "4k" | "2160p" | "uhd" => Resolution::Uhd,
                    "1440p" | "qhd" => Resolution::Qhd,
                    "1080p" | "fullhd" => Resolution::FullHd,
                    "720p" | "hd" => Resolution::Hd,
                    r => return Err(format!("unknown resolution {r}")),
                }
            }
            "--aspect" => {
                t.aspect = match a.value(o)? {
                    "frame" => Aspect::Frame,
                    "16:9" => Aspect::Wide,
                    "3:2" => Aspect::Photo,
                    "4:3" => Aspect::Classic,
                    "1:1" => Aspect::Square,
                    "9:16" => Aspect::Vertical,
                    r => return Err(format!("unknown aspect {r}")),
                }
            }
            "--quality" => t.quality = a.num(o)?.clamp(1.0, 100.0) as u32,
            "--deflicker" => {
                t.deflicker = match a.value(o)? {
                    "off" => Deflicker::Off,
                    "light" => Deflicker::Light,
                    "strong" => Deflicker::Strong,
                    d => return Err(format!("unknown deflicker {d}")),
                }
            }
            "--deflicker-window" => t.deflicker_window = a.num(o)?.clamp(3.0, 99.0) as u32,
            "--deflicker-brightness" => t.deflicker_colour = false,
            "--deflicker-whole" => t.deflicker_regions = false,
            "--zoom" => t.zoom = percent(a.num(o)?).clamp(0.0, 30.0),
            "--pan" => {
                let v = a.value(o)?;
                let (x, d) = v.split_once(':').unwrap_or((v, "right"));
                t.pan = percent(x.parse::<f64>().map_err(|_| format!("--pan: {x} is not a number"))?).clamp(0.0, 20.0);
                t.pan_dir = match d {
                    "right" => Pan::LeftToRight,
                    "left" => Pan::RightToLeft,
                    "up" => Pan::Up,
                    "down" => Pan::Down,
                    _ => return Err(format!("--pan direction {d}: right, left, up or down")),
                };
            }
            "--no-ease" => t.ease = false,
            "--skip-first" => skip.0 = a.num(o)?.max(0.0) as usize,
            "--skip-last" => skip.1 = a.num(o)?.max(0.0) as usize,
            "--hot-pixels" => t.temporal.hot_pixels = true,
            "--remove-trails" => t.temporal.trails = true,
            "--sky-frames" => t.temporal.sky_frames = (a.num(o)? as u32).clamp(1, crate::timelapse::temporal::MAX_FRAMES),
            "--foreground-frames" => t.temporal.ground_frames = (a.num(o)? as u32).clamp(1, crate::timelapse::temporal::MAX_FRAMES),
            "--sky-mask" => {
                let p = abs(&a.value(o)?);
                let m = crate::io::load_any(&p, &Default::default()).map_err(|e| format!("sky mask: {e}"))?;
                let small = crate::image::resize(&m, (256.0 / m.w.max(m.h) as f64).min(1.0));
                // Greyscale: white = sky, black = foreground, grey = in between.
                t.local.mask = crate::finish::Mask::from_fn(small.h, small.w, |y, x| crate::image::luminance(small.at(y, x)).clamp(0.0, 1.0) as f32);
            }
            "--bounce" => t.bounce = true,
            "--hold" => t.hold_last = a.num(o)?.clamp(0.0, 60.0),
            "--look" => look = Some(abs(a.value(o)?)),
            "--quiet" => quiet = true,
            _ if o.starts_with('-') => return Err(format!("unknown option {o} (see panocli timelapse --help)")),
            _ => frames.extend(files_of(o).iter().map(|p| abs(p))),
        }
    }
    if frames.len() < 2 {
        return Err("needs two or more frames".into());
    }
    let out = out.unwrap_or_else(|| next_to(&frames[0], "timelapse.mp4"));
    t.format = format_of(&out);
    if t.format.needs_ffmpeg() && crate::timelapse::find_ffmpeg().is_none() {
        return Err(crate::timelapse::NO_FFMPEG.into());
    }
    if let Some(f) = look {
        let txt = std::fs::read_to_string(&f).map_err(|e| format!("{f}: {e}"))?;
        let pr: toml::Table = txt.parse().map_err(|e| format!("{f}: {e}"))?;
        let body = pr.get("look").cloned().unwrap_or(toml::Value::Table(pr));
        t.look = body.try_into().map_err(|e| format!("{f}: {e}"))?;
    }
    t.out = out.clone();
    let seq = t.format == Format::Sequence;
    let mut s = Session::open(vec![], quiet);
    s.app.show_timelapse();
    s.app.timelapse.t_add(frames);
    s.wait();
    let added = std::mem::take(&mut s.app.timelapse.t_settings().frames);
    if skip.0 + skip.1 + 2 > added.len() {
        return Err(format!("{} frames less {} at the start and {} at the end leave fewer than two", added.len(), skip.0, skip.1));
    }
    let keep = skip.0..added.len() - skip.1;
    t.skip = added.iter().enumerate().filter(|(i, _)| !keep.contains(i)).map(|(_, f)| f.clone()).collect();
    if t.local.mask.any() {
        s.app.timelapse.t_set_local(std::mem::take(&mut t.local));
    }
    *s.app.timelapse.t_settings() = crate::timelapse::Settings { frames: added, ..t };
    s.wait();
    s.app.timelapse.t_make();
    s.started()?;
    s.wait();
    let ok = s.app.timelapse.t_report().map(|r| r.ok).unwrap_or(false);
    // Numbered images are written next to the name given, as name_0001.png and so on.
    if ok && (seq || std::path::Path::new(&out).exists()) {
        Ok(())
    } else {
        Err(format!("video not made: {}", s.app.timelapse.t_status()))
    }
}

/// The video format a file name asks for: numbered images unless .mp4, .webm or .gif.
fn format_of(out: &str) -> crate::timelapse::Format {
    use crate::timelapse::Format;
    match std::path::Path::new(out).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default().as_str() {
        "mp4" => Format::Mp4,
        "webm" => Format::WebM,
        "gif" => Format::Gif,
        _ => Format::Sequence,
    }
}

// --------------------------------------------------------------------------
// panocli run PROJECT
// --------------------------------------------------------------------------

fn run(args: &[String]) -> Result<(), String> {
    let (mut project, mut out, mut quiet) = (None, None, false);
    let mut a = Args::new(args);
    while let Some(o) = a.next() {
        match o {
            "-o" => out = Some(abs(a.value(o)?)),
            "--quiet" => quiet = true,
            _ if o.starts_with('-') => return Err(format!("unknown option {o}")),
            _ => project = Some(abs(o)),
        }
    }
    let project = project.ok_or("no project given")?;
    let low = project.to_lowercase();
    if crate::gui::stitch::is_project(&low) {
        let mut v = vec![project];
        if let Some(o) = out {
            v.extend(["-o".to_string(), o]);
        }
        if quiet {
            v.push("--quiet".into());
        }
        return pano(&v);
    }
    let mut s = Session::open(vec![project.clone()], quiet);
    s.wait();
    if low.ends_with(crate::gui::stack::PROJECT_EXT) {
        if let Some(o) = out {
            s.app.stack.t_cfg().output = o;
        }
        s.app.stack.t_run(false);
        s.started()?;
        s.wait();
        let r = s.app.stack.t_result().ok_or_else(|| format!("not stacked: {}", s.app.stack.t_status()))?;
        println!("Saved: {}", r.saved.join(", "));
        Ok(())
    } else if low.ends_with(crate::timelapse::PROJECT_EXT) {
        if let Some(o) = out {
            // The new name's type decides the format (a .webm name gets WebM, not the project's MP4).
            let t = s.app.timelapse.t_settings();
            t.format = format_of(&o);
            t.out = o;
        }
        let out = s.app.timelapse.t_settings().out.clone();
        s.wait();
        s.app.timelapse.t_make();
        s.started()?;
        s.wait();
        match s.app.timelapse.t_report() {
            Some(r) if r.ok => {
                println!("Saved: {out}");
                Ok(())
            }
            _ => Err(format!("video not made: {}", s.app.timelapse.t_status())),
        }
    } else {
        Err(format!("{project}: not a project (.ppr, {}, {})", crate::gui::stack::PROJECT_EXT, crate::timelapse::PROJECT_EXT))
    }
}
