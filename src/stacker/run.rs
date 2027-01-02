//! The whole run (`stack`) and the frame report.

use super::*;
use crate::image::{median_f64, Bits, Gray, Img};
use crate::io::{basename, is_astro};
use std::path::Path;
use std::time::Instant;

/// Everything a run returns.
#[derive(Clone)]
pub struct StackResult {
    pub image: Img,
    pub linear: Img,
    pub report: Vec<FrameInfo>,
    pub gain: f64,
    pub saved: Vec<String>,
    pub base: String,
    pub background: Option<Img>,
    pub stretch: Option<(f64, f64, f64)>,
    pub raw: Img,
    pub weight: Gray,
    pub fwhm: f64,
    pub log: Vec<String>,
    pub mask: Option<Bits>,
    pub preview: bool,
    /// Lights of several filters: their stacks, aligned and cut to the common
    /// area (the image is their combination; changing the palette re-combines
    /// them without stacking again).
    pub channels: Option<super::channels::Aligned>,
}

pub fn mode_of(cfg: &StackConfig) -> Mode {
    if cfg.composition == Composition::StarTrails {
        return Mode::Trails;
    }
    match cfg.align_mode {
        AlignMode::Accumulation => Mode::Accumulation,
        AlignMode::Best => Mode::Best,
        AlignMode::Freeze => Mode::Freeze,
        AlignMode::AlignOnly => Mode::AlignOnly,
    }
}

pub fn medfin(v: impl IntoIterator<Item = f64>) -> f64 {
    let v: Vec<f64> = v.into_iter().filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        f64::NAN
    } else {
        median_f64(v)
    }
}

/// Mark frames that are much worse than the typical one (needs `reject.auto`).
pub fn reject(infos: &mut [FrameInfo], cfg: &StackConfig, aligned: bool) {
    for fi in infos.iter_mut() {
        if fi.status != Status::Pending {
            continue;
        }
        fi.status = if aligned && !fi.err.is_finite() { Status::Failed } else { Status::Used };
    }
    if !cfg.reject.auto {
        return;
    }
    let ok: Vec<usize> = (0..infos.len()).filter(|&i| infos[i].used()).collect();
    if ok.len() < 3 {
        return;
    }
    let ms = median_f64(ok.iter().map(|&i| infos[i].stars as f64));
    let mf = medfin(ok.iter().map(|&i| infos[i].fwhm));
    let me = medfin(ok.iter().map(|&i| infos[i].elong));
    let r = &cfg.reject;
    for &i in &ok {
        let fi = &mut infos[i];
        if fi.status == Status::Base {
            continue;
        }
        let why = if fi.light < r.min_light {
            format!("dim stars ({} % of the base image) – clouds, haze or dew?", (100.0 * fi.light).round() as i64)
        } else if (fi.stars as f64) < r.min_stars * ms {
            format!("few stars ({}, typical {}) – clouds?", fi.stars, ms.round() as i64)
        } else if fi.fwhm > r.max_fwhm * mf {
            format!("blurred stars (FWHM {:.1} px, typical {:.1})", fi.fwhm, mf)
        } else if fi.elong > r.max_elong * me {
            format!("elongated stars ({:.2}, typical {:.2}) – shake / trailing?", fi.elong, me)
        } else {
            String::new()
        };
        if !why.is_empty() {
            fi.status = Status::Rejected;
            fi.reason = why;
        }
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 { one.to_string() } else { many.to_string() }
}

/// One stack: the light frames of `cfg` (one filter, or a colour camera's).
/// `save`: write the output file (not for a filter of a combination).
fn stack_one(cfg: &StackConfig, preview: bool, progress: Progress, loader: Option<Loader>, save: bool) -> Result<StackResult, String> {
    let mut cfg = cfg.clone();
    let mut log: Vec<String> = Vec::new();
    let t_start = Instant::now();
    let mut t_step = Instant::now();
    let mut note = |log: &mut Vec<String>, msg: String| {
        log.push(format!("{:>6.1} s  {msg}", t_step.elapsed().as_secs_f64()));
        t_step = Instant::now();
    };
    let loadcfg = cfg.clone();
    let default_loader = |p: &str| load_linear(p, &loadcfg, preview);
    let load: Loader = match loader {
        Some(l) => l,
        None => &default_loader,
    };
    let mut stars: Vec<String> = cfg.stars.clone();
    stars.sort();
    stars.dedup();
    let mut infos: Vec<FrameInfo> =
        stars.iter().map(|p| FrameInfo::new(p, if cfg.excluded.contains(p) { Status::Excluded } else { Status::Pending })).collect();
    let mut cand: Vec<usize> = (0..infos.len()).filter(|&i| infos[i].status == Status::Pending).collect();
    if cand.is_empty() {
        return Err("No light frames to stack.".into());
    }
    let mut bi = cfg.base.as_ref().and_then(|b| cand.iter().position(|&i| &infos[i].path == b)).unwrap_or(cand.len().div_ceil(2) - 1);
    if preview && cand.len() > PREVIEW_FRAMES {
        let mut keep: Vec<usize> = (0..PREVIEW_FRAMES).map(|t| ((t as f64) * (cand.len() - 1) as f64 / (PREVIEW_FRAMES - 1) as f64).round() as usize).collect();
        keep.push(bi);
        keep.sort();
        keep.dedup();
        for (k, &i) in cand.iter().enumerate() {
            if !keep.contains(&k) {
                infos[i].status = Status::Skipped;
                infos[i].reason = "not in the quick preview".into();
            }
        }
        let newcand: Vec<usize> = keep.iter().map(|&k| cand[k]).collect();
        bi = keep.iter().position(|&k| k == bi).unwrap();
        cand = newcand;
    }
    let base_i = cand[bi];
    let mut mode = mode_of(&cfg);
    // Too few frames to tell an outlier from the rest (a filter with 2 or 3
    // frames in a narrowband set): a plain average ("Combined: average" in the log).
    if mode == Mode::Best && cand.len() < 4 {
        mode = Mode::Accumulation;
    }
    let aligned = mode != Mode::Trails;
    if mode == Mode::Freeze && cand.len() < 4 {
        return Err("Select best pixels and Freeze ground need at least 4 light frames.".into());
    }
    if mode == Mode::Freeze && cfg.sky.mode == SkyMode::None {
        return Err("Freeze ground needs a sky region (boundary line, gradient or irregular mask).".into());
    }
    if mode == Mode::Freeze && cfg.sky.mode == SkyMode::All {
        return Err("Freeze ground keeps the foreground still, but the sky region is All sky (no foreground): use Select best pixels.".into());
    }
    let usefg = !cfg.foreground.path.is_empty();
    if usefg && matches!(cfg.sky.mode, SkyMode::None | SkyMode::All) {
        return Err("A foreground image needs a sky region with a foreground (boundary line, gradient, irregular mask or automatic).".into());
    }
    let gapfill = mode == Mode::Trails && cfg.trails.1;
    let dir: std::path::PathBuf = if cfg.output.is_empty() {
        std::env::temp_dir()
    } else {
        std::path::absolute(&cfg.output).map(|p| p.parent().map(|d| d.to_path_buf()).unwrap_or_default()).unwrap_or_else(|_| std::env::temp_dir())
    };
    let pick = |ps: &[String]| -> Vec<String> { if preview { ps.iter().take(PREVIEW_CALIB).cloned().collect() } else { ps.to_vec() } };
    let calcfg = StackConfig { darks: pick(&cfg.darks), bias: pick(&cfg.bias), flats: pick(&cfg.flats), flatdarks: pick(&cfg.flatdarks), ..cfg.clone() };
    let cal = calibration(&calcfg, load, &dir, progress)?;
    let ncal = [(calcfg.darks.len(), "dark"), (calcfg.bias.len(), "bias"), (calcfg.flats.len(), "flat"), (calcfg.flatdarks.len(), "flat-dark")];
    note(
        &mut log,
        format!(
            "Calibration: {}",
            if ncal.iter().all(|c| c.0 == 0) {
                "none".to_string()
            } else {
                ncal.iter().filter(|c| c.0 > 0).map(|c| format!("master {} of {} frames", c.1, c.0)).collect::<Vec<_>>().join(", ")
                    + &if cfg.darks.is_empty() { String::new() } else { format!("; {} hot pixels found in the dark frames", cal.hot.len()) }
                    + &cal.notes.iter().map(|n| format!("; {n}")).collect::<String>()
            }
        ),
    );

    // Upright like the base frame (after the calibration: darks and flats are
    // in the sensor's orientation, and cameras tag them inconsistently).
    let rot = if cfg.upright { crate::io::orientation_code(&infos[base_i].path) } else { 1 };
    // Load, calibrate and measure every frame (the base first: it fixes the size).
    let prepare = |fi: &FrameInfo| -> Result<Img, String> {
        let mut img = crate::io::orient(calibrate(load(&fi.path)?, &cal)?, rot);
        if cfg.dynamic_noise {
            let hot = dynamic_hot_pixels(&img);
            fix_pixels(&mut img, &hot);
        }
        if cfg.merge4 {
            img = merge4(&img);
        }
        Ok(img)
    };
    progress(&format!("Loading the base image {}…", basename(&infos[base_i].path)))?;
    let img0 = prepare(&infos[base_i])?;
    let (h, w) = (img0.h, img0.w);
    if cfg.sky.mode == SkyMode::Automatic {
        let (mask, _) = detect_sky(&img0, 400, None, 0.01);
        let pct = (100.0 * mask.count() as f64 / mask.len().max(1) as f64).round() as i64;
        cfg.sky.mode = SkyMode::IrregularMask;
        cfg.sky.mask = mask;
        note(&mut log, format!("Sky detected automatically in the base image: {pct} % of the frame"));
    }
    let wt = sky_weight(&cfg.sky, h, w);
    if cfg.sky.mode != SkyMode::None {
        let pct = (100.0 * wt.px.iter().filter(|v| **v >= 0.5).count() as f64 / wt.len() as f64).round() as i64;
        note(&mut log, format!("Sky region ({}): {pct} % of the frame", cfg.sky.mode.name()));
    }
    // Mono frames (a mono camera, or one filter of it) keep one channel: a third of the memory and time.
    let mono = is_mono(&img0);
    let store = FrameStore::with_channels(h, w, cand.len(), if mono { 1 } else { 3 }, &dir)?;
    // What sticks out of each frame at the sensor's place (see `hot_pixels`):
    // an emergency measure for frames without darks, which do it properly.
    let hot_on = cfg.hot_pixels && cfg.darks.is_empty();
    // What sticks out of each frame at the sensor's place.
    let hot_cands: std::sync::Mutex<Vec<(usize, Vec<crate::timelapse::temporal::HotCand>, Option<f32>)>> = std::sync::Mutex::new(Vec::new());
    let measure = |fi: &mut FrameInfo, k: usize, mut img: Img| -> Result<(), String> {
        if (img.h, img.w) != (h, w) {
            return Err(format!("{} is {}×{}, the base image {}×{}.", basename(&fi.path), img.w, img.h, w, h));
        }

        if cfg.frame_gradient {
            remove_frame_gradient(&mut img, &wt);
        }
        fi.detected = detect_stars(&img, &wt);
        let good: Vec<&Star> = fi.detected.iter().filter(|s| s.peak < 0.9).take(30).collect(); // bright, unsaturated
        fi.stars = fi.detected.len();
        if hot_on {
            let c = crate::timelapse::temporal::hot_candidates_above(&img, 0.0);
            let st: Vec<(f64, f64)> = fi.detected.iter().filter(|s| s.peak < 0.9).take(40).map(|s| (s.x, s.y)).collect();
            let sp = crate::timelapse::temporal::star_spread(&img, &st);
            hot_cands.lock().unwrap_or_else(|p| p.into_inner()).push((k, c, sp));
        }
        fi.fwhm = if good.is_empty() { f64::NAN } else { median_f64(good.iter().map(|s| s.fwhm)) };
        fi.elong = if good.is_empty() { f64::NAN } else { median_f64(good.iter().map(|s| s.elong)) };
        let step = img.step_for(100_000);
        let mut idx: Vec<usize> = (0..img.len()).step_by(step).filter(|&i| wt.px[i] >= 0.5).collect();
        if idx.is_empty() {
            idx = (0..img.len()).step_by(step).collect();
        }
        fi.level = [
            crate::image::median_of(idx.iter().map(|&i| img.px[i][0])),
            crate::image::median_of(idx.iter().map(|&i| img.px[i][1])),
            crate::image::median_of(idx.iter().map(|&i| img.px[i][2])),
        ];
        for c in 0..3 {
            let l = fi.level[c];
            fi.spread[c] = 1.4826 * crate::image::median_of(idx.iter().map(|&i| (img.px[i][c] - l).abs()));
        }
        fi.background = crate::image::luminance(fi.level) as f64;
        fi.light = fi.detected.iter().take(20).map(|s| s.flux).sum(); // made relative below
        store.store_shared(k, &img);
        Ok(())
    };
    measure(&mut infos[base_i], bi, img0)?;
    infos[base_i].status = Status::Base;
    let base_stars = infos[base_i].detected.clone();
    let done = std::sync::atomic::AtomicUsize::new(1);
    // Cancel (an error from `progress`) skips the frames not started yet.
    let cancelled: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
    let stop = std::sync::atomic::AtomicBool::new(false);
    let ncand = cand.len();
    // Load several frames at once (RAW decoding is the slow part): as many as the
    // free memory allows (a frame being decoded, calibrated and measured needs
    // several full-size copies), at most 85 % of the cores.
    let per_frame = 48.0 * (h * w) as f64 * if cfg.merge4 { 4.0 } else { 1.0 };
    let nthreads = crate::sys::jobs_for_memory(per_frame, store.ram_bytes());
    note(
        &mut log,
        format!(
            "Loading {nthreads} frames at a time ({} each; {} memory free, {} kept for the system; {} cores in use at most)",
            crate::sys::gb(per_frame),
            crate::sys::gb(crate::sys::available_memory()),
            crate::sys::gb(crate::sys::memory_reserve()),
            crate::sys::work_threads()
        ),
    );
    let results: Vec<(usize, FrameInfo)> = {
        let jobs: Vec<(usize, usize)> = cand.iter().enumerate().filter(|(k, _)| *k != bi).map(|(k, &i)| (k, i)).collect();
        let pool = crate::sys::low_priority_pool(nthreads)?;
        pool.install(|| {
            use rayon::prelude::*;
            jobs.par_iter()
                .map(|&(k, i)| {
                    let mut fi = infos[i].clone();
                    if stop.load(std::sync::atomic::Ordering::Relaxed) {
                        return (i, fi);
                    }
                    let res = prepare(&fi).and_then(|img| measure(&mut fi, k, img));
                    match res {
                        Ok(()) => {
                            if aligned {
                                match align_stars(&base_stars, &fi.detected, w, cfg.model) {
                                    Ok((t, m, e)) => {
                                        fi.t = t;
                                        fi.matched = m;
                                        fi.err = e;
                                        fi.warp = Warp::new(t);
                                    }
                                    Err(e) => fi.reason = format!("alignment failed: {e}"),
                                }
                            }
                        }
                        Err(e) => {
                            fi.status = Status::Failed;
                            fi.reason = e;
                        }
                    }
                    let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                    if let Err(e) = progress(&format!("Loading, calibrating, aligning: {n}/{ncand}")) {
                        stop.store(true, std::sync::atomic::Ordering::Relaxed);
                        cancelled.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert(e);
                    }
                    (i, fi)
                })
                .collect()
        })
    };
    if let Some(e) = cancelled.into_inner().unwrap_or_else(|p| p.into_inner()) {
        return Err(e);
    }
    for (i, fi) in results {
        infos[i] = fi;
    }
    progress(&format!("Loaded {ncand} frames."))?; // may cancel
    // Hot pixels: what stayed put over the frames, taken out of every frame.
    let hot_note = if hot_on {
        let mut c = hot_cands.into_inner().unwrap_or_else(|p| p.into_inner());
        c.sort_by_key(|e| e.0);
        let lists: Vec<Vec<crate::timelapse::temporal::HotCand>> = c.iter().map(|e| e.1.clone()).collect();
        let mut sp: Vec<f32> = c.iter().filter_map(|e| e.2).collect();
        // All sky, and the frames drifted (by 2 px or more from the base, in
        // most of them): a star cannot stay on one sensor pixel in half the
        // frames, so whatever did is the sensor's, however much demosaicing
        // spread it. Otherwise (a foreground, a still camera) only what is far
        // sharper than the stars: a lamp in the landscape stays.
        let drifted = aligned && matches!(cfg.sky.mode, SkyMode::None | SkyMode::All) && {
            let corners = [(1.0, 1.0), (w as f64, 1.0), (1.0, h as f64), (w as f64, h as f64)];
            let moved = cand
                .iter()
                .filter(|&&i| i != base_i && infos[i].status != Status::Failed)
                .filter(|&&i| corners.iter().all(|&(x, y)| {
                    let (fx, fy) = crate::stitcher::apply_h(&infos[i].t, x, y);
                    (fx - x).hypot(fy - y) >= 2.0
                }))
                .count();
            moved as f64 >= 0.6 * cand.len() as f64
        };
        let star = if drifted { Some(f32::INFINITY) } else if sp.is_empty() { None } else { Some(crate::image::median(&mut sp)) };
        // With drift, a quarter of the frames is enough: noise does not come
        // back to one pixel that often, and warm pixels rise clearly above it
        // only in some frames.
        let hot = crate::timelapse::temporal::hot_map_with(&lists, if drifted { 0.25 } else { 0.5 }, star);
        if !hot.is_empty() {
            use rayon::prelude::*;
            let ks: Vec<usize> = c.iter().map(|e| e.0).collect();
            ks.par_iter().for_each(|&k| store.fix_hot(k, &hot));
        }
        if lists.len() < 3 { ", hot pixels: too few frames to find them".to_string() } else { format!(", {} hot pixels taken out", hot.len()) }
    } else {
        String::new()
    };
    {
        let b = &mut infos[base_i];
        b.matched = b.stars;
        b.err = 0.0;
    }
    let bl = infos[base_i].light;
    for &i in &cand {
        infos[i].light = if bl > 0.0 { infos[i].light / bl } else { f64::NAN };
    }
    let (bstars, bfwhm) = (infos[base_i].stars, infos[base_i].fwhm);
    note(
        &mut log,
        format!(
            "Loaded, calibrated and measured {ncand} {}frames{}{}{}; {h}×{w} px; base: {bstars} stars, FWHM {bfwhm:.1} px; frames kept {}",
            if mono { "mono " } else { "" },
            if aligned { format!(", aligned to {}", basename(&infos[base_i].path)) } else { String::new() },
            if cfg.dynamic_noise { ", dynamic hot pixels replaced" } else { "" }.to_string() + &hot_note,
            if cfg.merge4 { ", 2×2 pixels merged" } else { "" },
            store.place()
        ),
    );
    {
        let mut sub: Vec<FrameInfo> = cand.iter().map(|&i| infos[i].clone()).collect();
        reject(&mut sub, &cfg, aligned);
        for (k, &i) in cand.iter().enumerate() {
            infos[i] = sub[k].clone();
        }
    }
    // The frames in use: (index in cand = store slot, index in infos).
    let frames_idx: Vec<(usize, usize)> = cand.iter().enumerate().filter(|(_, &i)| infos[i].used()).map(|(k, &i)| (k, i)).collect();
    let nrej = cand.iter().filter(|&&i| matches!(infos[i].status, Status::Rejected | Status::Failed)).count();
    let nexcl = infos.iter().filter(|fi| fi.status == Status::Excluded).count();
    note(
        &mut log,
        format!(
            "Frames used: {} of {}{}{}{}",
            frames_idx.len(),
            infos.len(),
            if nrej > 0 { format!("; {nrej} left out (reasons in the table)") } else { String::new() },
            if nexcl > 0 { format!("; {nexcl} excluded by you") } else { String::new() },
            if cfg.reject.auto { "" } else { "; automatic rejection off" }
        ),
    );
    let mut gaps: Option<Vec<Option<M3>>> = None;
    let mut steps = 0usize;
    if gapfill && frames_idx.len() > 1 {
        // Star motion from each frame to the next: the gaps are filled along it.
        progress("Measuring the star motion between frames…")?;
        let nf = frames_idx.len();
        let det: Vec<Vec<Star>> = frames_idx.iter().map(|&(_, i)| infos[i].detected.clone()).collect();
        let res: Vec<Result<(M3, usize, f64), String>> = {
            use rayon::prelude::*;
            (0..nf - 1).into_par_iter().map(|k| align_stars(&det[k], &det[k + 1], w, cfg.model)).collect()
        };
        let mut g = vec![None; nf];
        for (k, r) in res.into_iter().enumerate() {
            let bi_ = frames_idx[k + 1].1;
            match r {
                Ok((m, n, e)) => {
                    g[k] = Some(m);
                    infos[bi_].matched = n;
                    infos[bi_].err = e;
                }
                Err(e) => infos[bi_].reason = format!("no gap filling before this frame: {e}"),
            }
        }
        let mut dmax: f64 = 0.0;
        for m in g.iter().flatten() {
            for (x, y) in [(1.0, 1.0), (w as f64, 1.0), (1.0, h as f64), (w as f64, h as f64), (w as f64 / 2.0, h as f64 / 2.0)] {
                let (px, py) = apply_h(m, x, y);
                dmax = dmax.max((px - x).hypot(py - y));
            }
        }
        steps = ((dmax / GAP_SPACING).ceil() as i64 - 1).clamp(0, GAP_MAX_STEPS as i64) as usize;
        let measured = g.iter().filter(|m| m.is_some()).count();
        note(
            &mut log,
            format!("Gap filling: star motion up to {dmax:.1} px per frame, {steps} shifted {} per gap; {measured} of {} gaps measured", plural(steps, "copy", "copies"), nf - 1),
        );
        gaps = Some(g);
    }
    if cfg.normalize != Normalize::Off {
        // To the base frame's sky: its level (additive: shifted, multiplicative:
        // scaled) and, with scaling, also its spread, so that rejection compares like with like.
        let (bl, bs) = (infos[base_i].level, infos[base_i].spread);
        for &(_, i) in &frames_idx {
            let (l, sp) = (infos[i].level, infos[i].spread);
            for c in 0..3 {
                let (g, o) = match cfg.normalize {
                    Normalize::Multiplicative => (if l[c] > 0.0 { bl[c] / l[c] } else { 1.0 }, 0.0),
                    Normalize::Additive => (1.0, bl[c] - l[c]),
                    _ => {
                        let g = if sp[c] > 0.0 { bs[c] / sp[c] } else { 1.0 };
                        (g, bl[c] - l[c] * g)
                    }
                };
                infos[i].gain[c] = g;
                infos[i].offset[c] = o;
            }
        }
    }
    let mut kind = cfg.distortion;
    if aligned && kind != Distortion::Off && frames_idx.len() > 1 {
        if kind == Distortion::Auto {
            // a correction grid needs plenty of stars everywhere
            let med = median_f64(frames_idx.iter().filter(|&&(_, i)| i != base_i).map(|&(_, i)| infos[i].matched as f64));
            kind = if med >= 80.0 { Distortion::Complex } else { Distortion::Lens };
        }
        progress(&format!("Correcting distortion ({})…", kind.name()))?;
        let mut sub: Vec<FrameInfo> = frames_idx.iter().map(|&(_, i)| infos[i].clone()).collect();
        let bpos = frames_idx.iter().position(|&(_, i)| i == base_i).unwrap_or(0);
        let k1 = correct_distortion(&mut sub, bpos, kind == Distortion::Complex, h, w);
        for (t, &(_, i)) in frames_idx.iter().enumerate() {
            infos[i] = sub[t].clone();
        }
        let mederr = medfin(frames_idx.iter().filter(|&&(_, i)| i != base_i).map(|&(_, i)| infos[i].err));
        note(
            &mut log,
            format!(
                "Distortion correction ({}): radial k1 = {k1:.4}{}; median alignment error {mederr:.2} px",
                kind.name().to_lowercase(),
                if kind == Distortion::Complex { ", plus a correction grid per frame" } else { "" }
            ),
        );
    }
    let mut fg: Option<Img> = None;
    if usefg {
        progress("Loading the foreground image…")?;
        fg = Some(load_foreground(&cfg, load, h, w, rot)?);
    }
    let frames: Vec<&FrameInfo> = frames_idx.iter().map(|&(_, i)| &infos[i]).collect();
    let ks: Vec<usize> = frames_idx.iter().map(|&(k, _)| k).collect();
    let mut saved: Vec<String> = Vec::new();
    let stacked: Img;
    let base_fwhm = infos[base_i].fwhm;
    if mode == Mode::AlignOnly {
        if !preview {
            let used = |p: &Path| std::fs::read_dir(p).is_ok_and(|mut d| d.next().is_some());
            let mut outdir = dir.join("aligned");
            if cfg.new_folder && used(&outdir) {
                outdir = (2..10_000).map(|k| dir.join(format!("aligned_{k}"))).find(|p| !used(p)).unwrap_or(outdir);
            }
            std::fs::create_dir_all(&outdir).map_err(|e| e.to_string())?;
            let ext = if is_astro(&cfg.output) { format!(".{}", crate::io::ext_of(&cfg.output)) } else { ".tif".to_string() };
            // 32-bit float for FITS / XISF, 16-bit TIFF otherwise (3 colours).
            let need = (frames.len() * h * w) as f64 * if is_astro(&cfg.output) { 12.0 } else { 6.0 };
            if let Some(free) = super::available_disk(&outdir) {
                if need + 1e9 > free as f64 {
                    return Err(format!(
                        "Not enough disk space for the aligned frames: {} frames of {w}×{h} need about {:.1} GB, but only {:.1} GB is free in {}. Choose an output folder on a bigger disk, switch on Half size, or use fewer frames.",
                        frames.len(),
                        need / 1e9,
                        free as f64 / 1e9,
                        outdir.display()
                    ));
                }
            }
            for (n, (fi, &k)) in frames.iter().zip(ks.iter()).enumerate() {
                progress(&format!("Writing aligned frame {}/{}", n + 1, frames.len()))?;
                let stem = Path::new(&fi.path).file_stem().and_then(|s| s.to_str()).unwrap_or("frame").to_string();
                let p = outdir.join(format!("{stem}{ext}")).to_string_lossy().to_string();
                let (g, o) = (fi.gain, fi.offset);
                let mut img = resample(&store, k, &fi.warp, cfg.interpolation == Interpolation::Lanczos);
                img.map_inplace(move |c| [c[0] * g[0] + o[0], c[1] * g[1] + o[1], c[2] * g[2] + o[2]]);
                crate::io::save_image_with(&p, &img, 95, &crate::io::Meta::new(crate::io::Profile::LinearSrgb, None))?;
                saved.push(p);
            }
        }
        stacked = resample(&store, bi, &infos[base_i].warp, true);
    } else if cfg.timelapse.0 {
        // Every N consecutive frames → one output frame, aligned to its middle frame
        // (so the sky moves through the sequence); the brightness of the first for all.
        let n = cfg.timelapse.1.clamp(1, frames.len());
        let nout = if preview { 1 } else { frames.len() - n + 1 };
        let outp = Path::new(&cfg.output);
        let stem = outp.file_stem().and_then(|s| s.to_str()).unwrap_or("stacked").to_string();
        let ext = outp.extension().and_then(|s| s.to_str()).map(|e| format!(".{e}")).unwrap_or_else(|| ".tif".into());
        let outdir = dir.join(format!("{stem}_timelapse"));
        if !preview {
            std::fs::create_dir_all(&outdir).map_err(|e| e.to_string())?;
        }
        let mut gain0: Option<f64> = None;
        let mut first: Option<Img> = None;
        for t in 0..nout {
            let win: Vec<usize> = (t..t + n).collect();
            progress(&format!("Time-lapse frame {}/{nout}…", t + 1))?;
            let ref_ = if mode == Mode::Trails { None } else { Some(&frames[win[n.div_ceil(2) - 1]].warp) };
            let g: Option<Vec<Option<M3>>> = gaps.as_ref().map(|gp| win.iter().map(|&k| if k < *win.last().unwrap() { gp[k].clone() } else { None }).collect());
            let wks: Vec<usize> = win.iter().map(|&k| ks[k]).collect();
            let wfr: Vec<&FrameInfo> = win.iter().map(|&k| frames[k]).collect();
            let mut raw_ = combine(&store, &wks, &wfr, &wt, &cfg, mode, progress, ref_, g.as_deref(), steps)?;
            if let Some(f) = &fg {
                raw_ = blend_foreground(&raw_, f, &wt, &cfg.foreground).0;
            }
            let pp = postprocess(&raw_, &wt, &cfg, base_fwhm, gain0);
            if gain0.is_none() {
                gain0 = Some(pp.gain);
                first = Some(raw_);
            }
            if !preview {
                let p = outdir.join(format!("{:04}{ext}", t + 1)).to_string_lossy().to_string();
                cfg.save(&p, &pp.linear, &pp.image)?;
                saved.push(p);
            }
        }
        stacked = first.unwrap();
    } else {
        stacked = combine(&store, &ks, &frames, &wt, &cfg, mode, progress, None, gaps.as_deref(), steps)?;
    }
    note(
        &mut log,
        format!(
            "Combined: {}{}{}",
            match mode {
                Mode::Accumulation => "average".to_string(),
                Mode::Best => format!("sigma-clipped average ({} / {} σ, {}×)", cfg.sigma.low, cfg.sigma.high, cfg.sigma.iters),
                Mode::Freeze => "freeze ground (sky aligned, foreground in place, sigma-clipped)".to_string(),
                Mode::Trails => format!(
                    "star trails (brightest value in the sky{})",
                    if fade_kind(&cfg) == Fade::Off { String::new() } else { format!(", {}", fade_kind(&cfg).name().to_lowercase()) }
                ),
                Mode::AlignOnly => "aligned frames written".to_string(),
            },
            if cfg.timelapse.0 && mode != Mode::AlignOnly { format!("; time-lapse of every {} frames", cfg.timelapse.1) } else { String::new() },
            match cfg.normalize { Normalize::Off => String::new(), n => format!("; frames normalised ({})", n.name().to_lowercase()) } + if cfg.frame_gradient { "; each frame's gradient removed" } else { "" }
        ),
    );
    let mut stacked = stacked;
    if let (Some(f), false, false) = (&fg, cfg.timelapse.0, mode == Mode::AlignOnly) {
        let (s, kfg) = blend_foreground(&stacked, f, &wt, &cfg.foreground);
        stacked = s;
        note(
            &mut log,
            format!(
                "Foreground from {}, brightness ×{:.3}{}",
                basename(&cfg.foreground.path),
                kfg,
                if cfg.foreground.match_brightness {
                    format!(" (matched to the stacked ground{})", if cfg.foreground.ev == 0.0 { String::new() } else { format!(", {} EV", cfg.foreground.ev) })
                } else {
                    String::new()
                }
            ),
        );
    }
    progress("Post-processing…")?;
    let pp = postprocess(&stacked, &wt, &cfg, base_fwhm, None);
    note(&mut log, format!("Post-processing: {}; brightness ×{:.3}", postprocess_summary(&cfg), pp.gain));
    if save && !preview && mode != Mode::AlignOnly && !cfg.timelapse.0 {
        if cfg.output.is_empty() {
            return Err("No output file.".into());
        }
        let cards = if is_astro(&cfg.output) {
            progress("Plate solving the result…")?;
            let (cards, line) = super::post::sky_cards(&cfg, &cfg.output, &pp.image);
            if let Some(l) = line {
                note(&mut log, l);
            }
            cards
        } else {
            Vec::new()
        };
        progress(&format!("Saving {}…", basename(&cfg.output)))?;
        cfg.save_with(&cfg.output, &pp.linear, &pp.image, &cards)?;
        saved.push(cfg.output.clone());
    }
    if !saved.is_empty() {
        let msg = if saved.len() == 1 {
            saved[0].clone()
        } else {
            format!("{} files in {}", saved.len(), Path::new(&saved[0]).parent().map(|p| p.display().to_string()).unwrap_or_default())
        };
        note(&mut log, format!("Saved {msg}"));
    }
    log.push(format!("{:>6.1} s  in total", t_start.elapsed().as_secs_f64()));
    let mask = if cfg.sky.mode == SkyMode::IrregularMask { Some(cfg.sky.mask.clone()) } else { None };
    Ok(StackResult {
        image: pp.image,
        linear: pp.linear,
        base: infos[base_i].path.clone(),
        report: infos,
        gain: pp.gain,
        saved,
        background: pp.background,
        stretch: pp.stretch,
        raw: stacked,
        weight: wt,
        fwhm: base_fwhm,
        log,
        mask,
        preview,
        channels: None,
    })
}

/// The settings for a plain stack: nothing after the stacking but the linear data.
pub(crate) fn plain_settings(c: &mut StackConfig) {
    c.bg_extraction.0 = false;
    c.color_calibration = false;
    c.color_noise.0 = false;
    c.light_pollution.filter = Pollution::Off;
    c.enhance_stars.0 = false;
    c.auto_brightness = false;
    c.hdr = false;
    c.tone = Tone::Linear;
    c.save_linear = Some(true);
}

/// The dark frames for lights of one exposure: when the darks have several
/// exposures (their headers or names say so), those within 2 % of the lights'
/// (darks of unknown exposure are kept); all of them when none fits.
pub fn matching_darks(darks: &[String], lights: &[String]) -> Vec<String> {
    let ex: Vec<Option<f64>> = darks.iter().map(|d| crate::io::exposure_of(d)).collect();
    let mut known: Vec<f64> = ex.iter().flatten().copied().collect();
    known.sort_by(|a, b| a.total_cmp(b));
    known.dedup_by(|a, b| (*a - *b).abs() <= 0.02 * b.abs());
    if known.len() < 2 {
        return darks.to_vec();
    }
    let Some(le) = lights.iter().find_map(|l| crate::io::exposure_of(l)) else { return darks.to_vec() };
    let keep: Vec<String> = darks.iter().zip(&ex).filter(|(_, e)| e.is_none_or(|e| (e - le).abs() <= 0.02 * le)).map(|(d, _)| d.clone()).collect();
    if keep.iter().any(|d| crate::io::exposure_of(d).is_some()) { keep } else { darks.to_vec() }
}

/// Stack the star images described by `cfg`. `preview` makes a quick, small
/// version from up to PREVIEW_FRAMES images and saves nothing. `progress` is
/// called along the way and may return an error to cancel; `loader` replaces
/// reading files (tests).
///
/// Lights of two or more filters (`cfg.filters`) are stacked filter by filter,
/// each with its own calibration frames (or those without a filter), then
/// aligned to each other, cut to their common area and combined (`cfg.combine`).
pub fn stack(cfg: &StackConfig, preview: bool, progress: Progress, loader: Option<Loader>) -> Result<StackResult, String> {
    use super::channels::{self as ch, Filter};
    let used: Vec<String> = cfg.stars.iter().filter(|p| !cfg.excluded.contains(p)).cloned().collect();
    let mut fset: Vec<Filter> = used.iter().filter_map(|p| cfg.filters.get(p).copied()).collect();
    fset.sort();
    fset.dedup();
    if fset.len() < 2 {
        let mut c = cfg.clone();
        c.darks = matching_darks(&c.darks, &used);
        if c.plain {
            plain_settings(&mut c);
        }
        return stack_one(&c, preview, progress, loader, true);
    }
    let untagged = used.iter().filter(|p| !cfg.filters.contains_key(*p)).count();
    if untagged > 0 {
        return Err(format!(
            "{untagged} light frame(s) have no filter, among frames of {}: set their filter.",
            fset.iter().map(|f| f.name()).collect::<Vec<_>>().join(", ")
        ));
    }
    if cfg.composition == Composition::StarTrails || cfg.timelapse.0 || cfg.align_mode == AlignMode::AlignOnly {
        return Err("Lights of several filters are combined into one image: star trails, time-lapse and Align only work with one filter.".into());
    }
    // A palette that needs a filter not at hand (SHO with Hα and OIII only): the one they suggest.
    let mut cfg = cfg.clone();
    let mut palette_note = None;
    if !cfg.combine.fits(&fset) {
        let s = cfg.combine.for_filters(&fset).ok_or_else(|| format!("The palette needs a {} stack.", if cfg.combine.code.is_empty() { "?" } else { &cfg.combine.code }))?;
        palette_note = Some(format!("Palette {} needs other filters; using {}", cfg.combine.code, s.code));
        cfg.combine = s;
    }
    let cfg = &cfg;
    let t0 = Instant::now();
    let n = fset.len();
    let mut chs: Vec<ch::Channel> = Vec::new();
    let (mut report, mut log) = (Vec::new(), Vec::new());
    let mut fwhm = f64::NAN;
    let mut base = String::new();
    for (k, &f) in fset.iter().enumerate() {
        let of = |p: &String| cfg.filters.get(p) == Some(&f);
        let pick = |kind: CalKind, v: &[String]| cfg.calibration_for(f, kind, v).0;
        let mut c = cfg.clone();
        c.stars = cfg.stars.iter().filter(|p| of(p)).cloned().collect();
        let lights: Vec<String> = c.stars.iter().filter(|p| !cfg.excluded.contains(p)).cloned().collect();
        c.darks = matching_darks(&pick(CalKind::Dark, &cfg.darks), &lights);
        c.bias = pick(CalKind::Bias, &cfg.bias);
        c.flats = pick(CalKind::Flat, &cfg.flats);
        c.flatdarks = pick(CalKind::FlatDark, &cfg.flatdarks);
        c.base = cfg.base.clone().filter(|b| c.stars.contains(b));
        c.sky.mode = SkyMode::All;
        c.foreground.path.clear();
        plain_settings(&mut c);
        let fp = |m: &str| progress(&format!("Filter {} ({}/{n}): {m}", f.name(), k + 1));
        let r = stack_one(&c, preview, &fp, loader, false).map_err(|e| format!("{}: {e}", f.name()))?;
        log.push(format!("── {} ──", f.name()));
        log.extend(r.log.iter().cloned());
        report.extend(r.report.iter().cloned());
        if chs.is_empty() || f == Filter::Ha || f == Filter::L {
            fwhm = r.fwhm;
            base = r.base.clone();
        }
        chs.push(ch::Channel { filter: f, img: r.raw.map(|p| p[0]), label: basename(&r.base) });
    }
    let mut t_step = Instant::now();
    let mut note = |log: &mut Vec<String>, msg: String| {
        log.push(format!("{:>6.1} s  {msg}", t_step.elapsed().as_secs_f64()));
        t_step = Instant::now();
    };
    log.push("── combined ──".into());
    if let Some(n) = palette_note {
        note(&mut log, n);
    }
    let al = ch::align(&chs, cfg.combine.crop, &|m| progress(m))?;
    for l in &al.notes {
        note(&mut log, l.clone());
    }
    let dir = Path::new(&cfg.output).parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let stem = Path::new(&cfg.output).file_stem().and_then(|s| s.to_str()).unwrap_or("stacked").to_string();
    let ext = if is_astro(&cfg.output) { crate::io::ext_of(&cfg.output) } else { "fits".to_string() };
    let mut saved = Vec::new();
    if !preview {
        if cfg.output.is_empty() {
            return Err("No output file.".into());
        }
        // Each filter's stack, linear and aligned to the others (mono FITS / XISF).
        for c in &al.channels {
            let p = dir.join(format!("{stem}_{}.{ext}", c.filter.name())).to_string_lossy().to_string();
            progress(&format!("Saving {}…", basename(&p)))?;
            crate::io::save_panorama(&p, &c.img.map(|v| [v, v, v]))?;
            saved.push(p);
        }
    }
    let ri = al.channels.iter().position(|c| c.filter == al.reference).unwrap_or(0);
    let (image, linear, raw, gain, background, stretch) = if cfg.plain {
        let img = al.channels[ri].img.map(|v| [v, v, v]);
        (img.clone(), img.clone(), img, 1.0, None, None)
    } else {
        progress("Combining the filters…")?;
        let combined = combine_channels(&al, cfg)?;
        note(
            &mut log,
            format!(
                "Combined: {}{}{}",
                cfg.combine.code,
                if cfg.combine.mix.is_some() { " (own mix)" } else { "" },
                if cfg.bg_extraction.0 { format!("; background extracted from each filter ({})", cfg.bg_model.name().to_lowercase()) } else { String::new() }
            ),
        );
        let mut pc = cfg.clone();
        pc.bg_extraction.0 = false;
        pc.sky.mode = SkyMode::All;
        let ones = Gray::filled(combined.h, combined.w, 1.0);
        progress("Post-processing…")?;
        let pp = postprocess(&combined, &ones, &pc, fwhm, None);
        note(&mut log, format!("Post-processing: {}; brightness ×{:.3}", postprocess_summary(&pc), pp.gain));
        if !preview {
            progress(&format!("Saving {}…", basename(&cfg.output)))?;
            pc.save(&cfg.output, &pp.linear, &pp.image)?;
            saved.push(cfg.output.clone());
        }
        (pp.image, pp.linear, combined, pp.gain, pp.background, pp.stretch)
    };
    if !saved.is_empty() {
        note(&mut log, format!("Saved {} files in {}", saved.len(), dir.display()));
    }
    log.push(format!("{:>6.1} s  in total", t0.elapsed().as_secs_f64()));
    let (h, w) = (raw.h, raw.w);
    Ok(StackResult {
        image,
        linear,
        report,
        gain,
        saved,
        base,
        background,
        stretch,
        raw,
        weight: Gray::filled(h, w, 1.0),
        fwhm,
        log,
        mask: None,
        preview,
        channels: Some(al),
    })
}

/// The frame report as a text table.
pub fn report_text(infos: &[FrameInfo]) -> String {
    report_text_with(infos, ["frame", "stars", "FWHM", "elong", "sky", "light", "align", "status"], &|st| st.name().to_string(), &|r| r.to_string())
}

/// `report_text` with the column names, status names and reasons in another
/// language (the window's).
pub fn report_text_with(infos: &[FrameInfo], head: [&str; 8], status: &dyn Fn(Status) -> String, reason: &dyn Fn(&str) -> String) -> String {
    let f = |v: f64, d: usize| if v.is_finite() { format!("{:.*}", d, v) } else { "–".to_string() };
    let mut s = format!("{:<26}{:>6}{:>7}{:>7}{:>8}{:>7}{:>8}  {}\n", head[0], head[1], head[2], head[3], head[4], head[5], head[6], head[7]);
    for fi in infos {
        let name: String = basename(&fi.path).chars().take(25).collect();
        s += &format!(
            "{:<26}{:>6}{:>7}{:>7}{:>8}{:>7}{:>8}  {}{}\n",
            name,
            fi.stars,
            f(fi.fwhm, 1),
            f(fi.elong, 2),
            f(fi.background, 4),
            f(fi.light, 2),
            f(fi.err, 2),
            status(fi.status),
            if fi.reason.is_empty() { String::new() } else { format!(": {}", reason(&fi.reason)) }
        );
    }
    s
}

/// The filters' stacks as one colour image: each one's background extracted
/// first (when on: on the aligned, cut stacks), then combined by `cfg.combine`.
/// Used by the run and, on a small copy, live by the window.
pub fn combine_channels(al: &super::channels::Aligned, cfg: &StackConfig) -> Result<Img, String> {
    if !cfg.bg_extraction.0 {
        return al.combine(&cfg.combine);
    }
    let mut bc = cfg.clone();
    bc.sky.mode = SkyMode::All;
    let mut al = al.clone();
    {
        use rayon::prelude::*;
        al.channels.par_iter_mut().for_each(|c| {
            let img = c.img.map(|v| [v, v, v]);
            let ones = Gray::filled(img.h, img.w, 1.0);
            c.img = extract_background_cfg(&img, &ones, &bc).map(|p| p[0]);
        });
    }
    al.combine(&cfg.combine)
}
