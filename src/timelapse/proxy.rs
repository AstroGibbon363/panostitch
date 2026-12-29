//! Playback in the window: small copies of every frame, kept in memory, from
//! which the video is drawn as it will be made (cut, camera move, deflicker,
//! look) fast enough to play. Only the clean-up with the neighbouring frames
//! is left out: it needs the full frames.

use super::{deflicker, grid, levels, render_scaled, video_size, Deflicker, Look, Resolution, Settings};
use crate::finish::Measured;
use crate::image::{resize, Img};
use crate::io;
use rayon::prelude::*;
use std::sync::Arc;

/// Brightness of a frame's regions and of the whole frame (see `levels`).
pub type Levels = Vec<[f64; 3]>;

/// A frame's small copy, 16 bits per colour.
pub struct Proxy {
    w: usize,
    h: usize,
    px: Vec<[u16; 3]>,
    /// Width of the frame it was made from (as loaded: RAW at half size).
    full_w: usize,
}

/// Longest side of the copies for `n` frames, so that all together keep to
/// `memory` bytes: 800 px for short sequences, down to 320 px for very long ones.
pub fn edge(n: usize, memory: f64) -> usize {
    // 6 bytes per pixel, frames of about 3:2.
    let px = memory / 6.0 / n.max(1) as f64;
    ((px * 1.5).sqrt() as usize).clamp(320, 800)
}

impl Proxy {
    pub fn new(img: &Img, edge: usize) -> Self {
        let long = img.w.max(img.h);
        let small;
        let s = if long > edge {
            small = resize(img, edge as f64 / long as f64);
            &small
        } else {
            img
        };
        let q = |v: f32| (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16;
        Self { w: s.w, h: s.h, px: s.px.iter().map(|c| c.map(q)).collect(), full_w: img.w }
    }

    pub fn load(path: &str, decoder: io::RawDecoder, edge: usize) -> Result<Self, String> {
        let opt = io::LoadOptions { decoder, half: true, ..Default::default() };
        io::load_any(path, &opt).map(|img| Self::new(&img, edge))
    }

    pub fn image(&self) -> Img {
        Img::from_vec(self.h, self.w, self.px.iter().map(|c| c.map(|v| v as f32 / 65535.0)).collect())
    }
}

/// How the levels are measured (they are measured again only when this changes).
pub type LevelsKey = (bool, bool, bool);

pub fn levels_key(s: &Settings) -> LevelsKey {
    (Look::new(s).encoded, s.deflicker_regions, s.deflicker_colour)
}

/// Brightness of a copy, for the deflicker and the brightness curve.
pub fn measure(p: &Proxy, k: LevelsKey) -> Levels {
    let (gx, gy) = grid(p.w, p.h, k.1);
    levels(&p.image(), k.0, gx, gy, k.2)
}

/// Everything the frames of a playback share.
pub struct Playback {
    s: Settings,
    lk: Look,
    m: Measured,
    gains: Option<Vec<Img>>,
    n: usize,
}

impl Playback {
    /// For the settings `s` (its frames are those in the video) with the first
    /// frame's copy and the levels of all frames; without them (not all read
    /// yet) the deflicker is left out.
    pub fn new(s: &Settings, first: &Proxy, lv: Option<&[Arc<Levels>]>) -> Self {
        let s = Settings { resolution: Resolution::Frames, ..s.clone() };
        let n = s.frames.len();
        let lk = Look::new(&s);
        let gains = lv.filter(|l| l.len() == n && n > 2 && s.deflicker != Deflicker::Off).map(|l| {
            let (gx, gy) = grid(first.w, first.h, s.deflicker_regions);
            let l: Vec<Levels> = l.iter().map(|v| (**v).clone()).collect();
            deflicker(&l, gx, gy, s.deflicker_window, s.deflicker)
        });
        let mut p = Self { s, lk, m: Measured::default(), gains, n };
        // What the automatic stretch measures comes from the first frame, as in the video.
        let mut m = Measured::default();
        p.draw(0, first, &mut m);
        p.m = m;
        p
    }

    fn draw(&self, i: usize, p: &Proxy, m: &mut Measured) -> Img {
        let img = p.image();
        let t = if self.n > 1 { i as f64 / (self.n - 1) as f64 } else { 0.0 };
        let g = self.gains.as_ref().and_then(|g| g.get(i));
        render_scaled(&img, &self.s, &self.lk, video_size(p.w, p.h, &self.s), t, g, m, p.w as f64 / p.full_w.max(1) as f64)
    }

    /// Frame `i` of the video.
    pub fn frame(&self, i: usize, p: &Proxy) -> Img {
        self.draw(i, p, &mut self.m.clone())
    }

    /// The deflicker is in it.
    pub fn deflickered(&self) -> bool {
        self.gains.is_some()
    }

    /// How much brighter the deflicker makes frame `i` as a whole (natural log).
    pub fn gain(&self, i: usize) -> f64 {
        self.gains.as_ref().and_then(|g| g.get(i)).map_or(0.0, |g| {
            let s: f64 = g.px.iter().map(|c| (c.iter().map(|v| *v as f64).sum::<f64>() / 3.0).max(1e-6).ln()).sum();
            s / g.px.len().max(1) as f64
        })
    }
}

/// The levels of several copies at once.
pub fn measure_all(ps: &[Arc<Proxy>], k: LevelsKey) -> Vec<Arc<Levels>> {
    ps.par_iter().map(|p| Arc::new(measure(p, k))).collect()
}
