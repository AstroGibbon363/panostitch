//! Playing a timelapse in the window: reads small copies of the frames in the
//! background, draws them as the video will show them a little ahead of time,
//! and keeps the clock (see src/timelapse/proxy.rs).

use crate::io::RawDecoder;
use crate::timelapse::proxy::{self, Levels, LevelsKey, Playback, Proxy};
use crate::timelapse::Settings;
use egui::ColorImage;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// Frames drawn ahead of the one on show, and at most at once.
const AHEAD: usize = 30;
const BATCH: usize = 12;
/// Memory for the copies: at most this, and at most a fifth of what is free.
const MEMORY: f64 = 1.5e9;

type LevelMap = HashMap<String, Arc<Levels>>;

enum Msg {
    Copy(String, RawDecoder, Result<Proxy, String>, LevelsKey, Option<Levels>),
    ReadEnd,
    Ready(u64, Arc<Playback>, LevelsKey, LevelMap),
    Drawn(u64, Vec<(usize, ColorImage)>),
    Failed(String),
}

pub struct Player {
    copies: HashMap<String, Arc<Proxy>>,
    failed: HashSet<String>,
    decoder: RawDecoder,
    reading: bool,
    stop: Arc<AtomicBool>,
    levels_key: LevelsKey,
    levels: LevelMap,
    ready: Option<(u64, Arc<Playback>)>,
    preparing: bool,
    drawn: BTreeMap<usize, ColorImage>,
    drawn_key: u64,
    drawing: bool,
    /// The picture on show: its settings, frame and size.
    tex: Option<(u64, usize, egui::TextureHandle)>,
    pub playing: bool,
    /// Place in the video, in frames (counted over the frames used).
    pos: f64,
    clock: Option<f64>,
    /// Something went wrong (taken by the tab for its status line).
    pub message: Option<String>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

impl Default for Player {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            copies: HashMap::new(),
            failed: HashSet::new(),
            decoder: RawDecoder::Builtin,
            reading: false,
            stop: Arc::new(AtomicBool::new(false)),
            levels_key: (true, true, true),
            levels: HashMap::new(),
            ready: None,
            preparing: false,
            drawn: BTreeMap::new(),
            drawn_key: 0,
            drawing: false,
            tex: None,
            playing: false,
            pos: 0.0,
            clock: None,
            message: None,
            tx,
            rx,
        }
    }
}

impl Player {
    /// The frame on show or to be shown, counted over the frames used.
    pub fn at(&self) -> usize {
        self.pos as usize
    }
    pub fn go(&mut self, i: usize) {
        if self.at() != i {
            self.pos = i as f64;
        }
    }
    /// How many of these frames are read (or cannot be).
    pub fn read<'a>(&self, frames: impl Iterator<Item = &'a String>) -> usize {
        frames.filter(|f| self.copies.contains_key(*f) || self.failed.contains(*f)).count()
    }
    pub fn working(&self) -> bool {
        self.reading || self.preparing || self.drawing
    }
    /// Stop reading frames (a video is being made, or other frames were opened).
    pub fn stop_reading(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
    /// The picture on show, and which frame it is.
    pub fn picture(&self) -> Option<(usize, &egui::TextureHandle)> {
        self.tex.as_ref().map(|t| (t.1, &t.2))
    }
    /// The deflicker is in the picture (once every frame is read).
    pub fn deflickered(&self) -> bool {
        self.ready.as_ref().is_some_and(|r| r.1.deflickered())
    }
    /// Brightness of a frame as shot (natural log), once it is read.
    pub fn brightness(&self, frame: &str) -> Option<f64> {
        self.levels.get(frame).and_then(|l| l.last()).map(|c| c.iter().sum::<f64>() / 3.0)
    }
    /// How much brighter the deflicker makes frame `i` of those used (natural log).
    pub fn gain(&self, i: usize) -> f64 {
        self.ready.as_ref().map_or(0.0, |r| r.1.gain(i))
    }

    /// Take in what the background jobs sent, start the next ones, and move the
    /// clock on. `s`: the settings with only the frames used; `key` changes with
    /// anything that changes the picture; `on`: the video is on show.
    pub fn update(&mut self, ctx: &egui::Context, s: &Settings, key: u64, on: bool) {
        self.take_in();
        if self.decoder != s.decoder {
            self.decoder = s.decoder;
            self.stop_reading();
            self.copies.clear();
            self.failed.clear();
            self.levels.clear();
            self.ready = None;
            self.drawn.clear();
        }
        let lk = proxy::levels_key(s);
        if lk != self.levels_key {
            self.levels_key = lk;
            self.levels.clear();
        }
        let n = s.frames.len();
        if !on || n == 0 {
            self.playing = false;
            self.clock = None;
            return;
        }
        if self.at() >= n {
            self.pos = 0.0;
        }
        let missing: Vec<String> = {
            // From the place on show onwards, then the start.
            let k = self.at();
            (0..n).map(|i| &s.frames[(k + i) % n]).filter(|f| !self.copies.contains_key(*f) && !self.failed.contains(*f)).cloned().collect()
        };
        let all = missing.is_empty();
        if !self.reading && !all {
            self.start_reading(s, missing, n);
        }
        let key = key.wrapping_mul(2).wrapping_add(all as u64);
        let current = self.ready.as_ref().is_some_and(|r| r.0 == key);
        if !current && !self.preparing {
            self.prepare(s, key, all);
        }
        self.tick(ctx, s, n);
        self.draw(s, n);
        // Upload the picture for the place on show.
        let i = self.at();
        if self.tex.as_ref().is_none_or(|t| (t.0, t.1) != (self.drawn_key, i)) {
            if let Some(img) = self.drawn.get(&i) {
                let opt = egui::TextureOptions::LINEAR;
                match &mut self.tex {
                    Some((k, j, t)) => {
                        t.set(img.clone(), opt);
                        (*k, *j) = (self.drawn_key, i);
                    }
                    None => self.tex = Some((self.drawn_key, i, ctx.load_texture("timelapse_video", img.clone(), opt))),
                }
            }
        }
        if self.playing {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(0.5 / s.fps.max(1) as f64));
        } else if self.working() || self.tex.as_ref().is_none_or(|t| (t.0, t.1) != (self.drawn_key, i)) {
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }
    }

    fn take_in(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Copy(path, dec, r, lk, l) => {
                    if dec != self.decoder {
                        continue;
                    }
                    match r {
                        Ok(p) => {
                            if let Some(l) = l.filter(|_| lk == self.levels_key) {
                                self.levels.insert(path.clone(), Arc::new(l));
                            }
                            self.copies.insert(path, Arc::new(p));
                        }
                        Err(e) => {
                            self.message = Some(crate::trf!("Cannot show {}: {}", crate::io::basename(&path), super::engine_text::tr_msg(&e)));
                            self.failed.insert(path);
                        }
                    }
                }
                Msg::ReadEnd => self.reading = false,
                Msg::Ready(key, p, lk, l) => {
                    self.preparing = false;
                    if lk == self.levels_key {
                        self.levels.extend(l);
                    }
                    self.ready = Some((key, p));
                    self.drawn.clear();
                    self.drawn_key = key;
                }
                Msg::Drawn(key, v) => {
                    self.drawing = false;
                    if key == self.drawn_key {
                        self.drawn.extend(v);
                    }
                }
                Msg::Failed(e) => {
                    (self.preparing, self.drawing, self.playing) = (false, false, false);
                    self.message = Some(crate::trf!("Preview failed: {}", super::engine_text::tr_msg(&e)));
                }
            }
        }
    }

    fn start_reading(&mut self, s: &Settings, list: Vec<String>, n: usize) {
        // Copies of frames no longer listed make room.
        let listed: HashSet<&String> = s.frames.iter().collect();
        self.copies.retain(|f, _| listed.contains(f));
        self.levels.retain(|f, _| listed.contains(f));
        self.reading = true;
        self.stop = Arc::new(AtomicBool::new(false));
        let edge = proxy::edge(n, (crate::sys::available_memory() / 5.0).min(MEMORY));
        // A frame as decoded and its copy being made take up to about 300 MB (24 MP RAW).
        let par = crate::sys::jobs_for_memory(300e6, 0.0).min(12);
        let (stop, tx, dec, lk) = (self.stop.clone(), self.tx.clone(), s.decoder, self.levels_key);
        crate::sys::background(move || {
            use rayon::prelude::*;
            for chunk in list.chunks(par) {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                chunk.par_iter().for_each(|p| {
                    let r = std::panic::catch_unwind(|| {
                        let c = Proxy::load(p, dec, edge)?;
                        let l = proxy::measure(&c, lk);
                        Ok((c, l))
                    })
                    .unwrap_or_else(|_| Err(super::timelapse::panic_text()));
                    let (r, l) = match r {
                        Ok((c, l)) => (Ok(c), Some(l)),
                        Err(e) => (Err(e), None),
                    };
                    let _ = tx.send(Msg::Copy(p.clone(), dec, r, lk, l));
                });
            }
            let _ = tx.send(Msg::ReadEnd);
        });
    }

    fn prepare(&mut self, s: &Settings, key: u64, all: bool) {
        // The first frame gives the size and what the automatic stretch measures.
        let Some(first) = s.frames.first().and_then(|f| self.copies.get(f)).or_else(|| s.frames.iter().find_map(|f| self.copies.get(f))).cloned() else { return };
        self.preparing = true;
        let have: Option<Vec<(String, Arc<Proxy>, Option<Arc<Levels>>)>> =
            all.then(|| s.frames.iter().filter_map(|f| self.copies.get(f).map(|c| (f.clone(), c.clone(), self.levels.get(f).cloned()))).collect());
        let (s, tx, lk) = (s.clone(), self.tx.clone(), self.levels_key);
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                use rayon::prelude::*;
                let lv: Option<Vec<(String, Arc<Levels>)>> = have.map(|h| h.into_par_iter().map(|(f, c, l)| (f, l.unwrap_or_else(|| Arc::new(proxy::measure(&c, lk))))).collect());
                let list: Option<Vec<Arc<Levels>>> = lv.as_ref().map(|v| v.iter().map(|x| x.1.clone()).collect());
                (Playback::new(&s, &first, list.as_deref()), lv.unwrap_or_default().into_iter().collect::<LevelMap>())
            }));
            let _ = tx.send(match r {
                Ok((p, l)) => Msg::Ready(key, Arc::new(p), lk, l),
                Err(_) => Msg::Failed(super::timelapse::panic_text()),
            });
        });
    }

    /// Move the place on by the time gone, but never past a picture not drawn yet
    /// (a slow computer plays slower, it does not skip).
    fn tick(&mut self, ctx: &egui::Context, s: &Settings, n: usize) {
        let now = ctx.input(|i| i.time);
        let dt = self.clock.map_or(0.0, |t| (now - t).clamp(0.0, 0.25));
        self.clock = self.playing.then_some(now);
        if !self.playing {
            return;
        }
        let have = |i: usize| self.drawn.contains_key(&i) || s.frames.get(i).is_some_and(|f| self.failed.contains(f));
        let mut left = dt * s.fps.max(1) as f64;
        while left > 0.0 {
            let i = self.pos as usize;
            let step = left.min(i as f64 + 1.0 - self.pos);
            left -= step;
            if self.pos + step >= i as f64 + 1.0 {
                let next = (i + 1) % n;
                if !have(next) {
                    self.pos = i as f64 + 0.999;
                    break;
                }
                self.pos = next as f64;
            } else {
                self.pos += step;
            }
        }
    }

    fn draw(&mut self, s: &Settings, n: usize) {
        let k = self.at();
        let ahead = if self.playing { AHEAD.min(n) } else { 1 };
        self.drawn.retain(|i, _| (i + n - k) % n <= AHEAD);
        let Some((key, p)) = self.ready.clone().filter(|_| !self.drawing) else { return };
        let todo: Vec<(usize, Arc<Proxy>)> = (0..ahead).map(|d| (k + d) % n).filter(|i| !self.drawn.contains_key(i)).filter_map(|i| self.copies.get(&s.frames[i]).map(|c| (i, c.clone()))).take(BATCH).collect();
        if todo.is_empty() {
            return;
        }
        self.drawing = true;
        let tx = self.tx.clone();
        crate::sys::background(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                use rayon::prelude::*;
                todo.par_iter()
                    .map(|(i, c)| {
                        let img = p.frame(*i, c);
                        (*i, ColorImage::from_rgb([img.w, img.h], &crate::io::to_rgb8(&img)))
                    })
                    .collect::<Vec<_>>()
            }));
            let _ = tx.send(match r {
                Ok(v) => Msg::Drawn(key, v),
                Err(_) => Msg::Failed(super::timelapse::panic_text()),
            });
        });
    }
}
