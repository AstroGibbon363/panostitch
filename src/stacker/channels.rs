//! Combining mono stacks of several filters into one colour image: narrowband
//! palettes (SHO, HOO, …), RGB, and luminance or Hα blended in (LRGB, HaRGB,
//! HaLRGB).
//!
//! The stacks are aligned on their stars to a reference (Hα, else L, else the
//! first), cut to the area that all of them cover, and each channel's sky
//! background is taken out. "Even out levels" then scales each channel so its
//! bright signal matches the reference's (SII is often ten times fainter than
//! Hα); the user's strength multiplies on top. The palette maps the channels to
//! red, green and blue; luminance replaces the brightness, keeping the colour.

use super::{align_stars, detect_stars, FrameStore, Warp};
use crate::image::{luminance, quantiles, Bits, Gray, Img};
use crate::stitcher::Model;
use rayon::prelude::*;

/// A filter, as written on a stack or in a FITS header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Filter {
    L,
    R,
    G,
    B,
    Ha,
    Oiii,
    Sii,
}

impl Filter {
    pub const ALL: [Filter; 7] = [Filter::L, Filter::R, Filter::G, Filter::B, Filter::Ha, Filter::Oiii, Filter::Sii];

    pub fn name(self) -> &'static str {
        match self {
            Filter::L => "L",
            Filter::R => "R",
            Filter::G => "G",
            Filter::B => "B",
            Filter::Ha => "Ha",
            Filter::Oiii => "OIII",
            Filter::Sii => "SII",
        }
    }

    /// The letter in a palette code ("SHO": SII, Hα, OIII).
    pub fn letter(self) -> char {
        match self {
            Filter::L => 'L',
            Filter::R => 'R',
            Filter::G => 'G',
            Filter::B => 'B',
            Filter::Ha => 'H',
            Filter::Oiii => 'O',
            Filter::Sii => 'S',
        }
    }

    pub fn from_letter(c: char) -> Option<Filter> {
        Filter::ALL.into_iter().find(|f| f.letter() == c.to_ascii_uppercase())
    }

    pub fn index(self) -> usize {
        Filter::ALL.iter().position(|&f| f == self).unwrap()
    }

    /// Reads a filter name as cameras and capture programs write it (FITS
    /// FILTER, file names): "Ha", "H-alpha", "OIII", "O3", "SII", "S2", "Lum",
    /// "Red" … Case and punctuation do not matter.
    pub fn parse(s: &str) -> Option<Filter> {
        let k: String = s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
        Some(match k.as_str() {
            "l" | "lum" | "luminance" | "clear" | "c" => Filter::L,
            "r" | "red" => Filter::R,
            "g" | "green" => Filter::G,
            "b" | "blue" => Filter::B,
            "ha" | "halpha" | "h" | "hydrogenalpha" => Filter::Ha,
            "oiii" | "o3" | "o" | "oxygen" => Filter::Oiii,
            "sii" | "s2" | "s" | "sulfur" | "sulphur" => Filter::Sii,
            _ => return None,
        })
    }

    /// Reads a filter name as a header gives it, with extras around it: "Ha 7nm",
    /// "H-Alpha 3nm", "Antlia SII 3nm", "OIII-6.5nm", "Baader R". Dual- and
    /// multi-band filters (L-eXtreme, L-eNhance …) are not one filter: None.
    pub fn parse_loose(s: &str) -> Option<Filter> {
        if let Some(f) = Filter::parse(s) {
            return Some(f);
        }
        let low = s.to_lowercase();
        if ["extreme", "enhance", "ultimate", "dual", "tri-band", "triband", "quad", "nbz", "alp-t"].iter().any(|w| low.contains(w)) {
            return None;
        }
        let toks: Vec<&str> = low.split(|c: char| !c.is_ascii_alphanumeric()).filter(|t| !t.is_empty()).collect();
        // Two neighbours first ("h" "alpha"), then each part; bandwidths ("7nm", "3") are skipped.
        for w in toks.windows(2) {
            if let Some(f) = Filter::parse(&format!("{}{}", w[0], w[1])) {
                return Some(f);
            }
        }
        toks.iter().filter(|t| !t.chars().next().is_some_and(|c| c.is_ascii_digit())).find_map(|t| Filter::parse(t))
    }

    /// Finds a filter in a file name: a part between separators ("…_OIII_NGC…", "Ha.fits").
    pub fn in_name(name: &str) -> Option<Filter> {
        let stem = name.rsplit(['/', '\\']).next().unwrap_or(name);
        let stem = stem.rsplit_once('.').map(|s| s.0).unwrap_or(stem);
        let parts: Vec<&str> = stem.split(|c: char| !c.is_ascii_alphanumeric()).filter(|p| !p.is_empty()).collect();
        // Long names first ("OIII" before a lone "O" that may mean something else).
        let strict = |p: &str| p.len() >= 2 && Filter::parse(p).is_some();
        parts.iter().find(|p| strict(p)).and_then(|p| Filter::parse(p))
    }
}

/// How the brightness of the result is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub enum Lum {
    /// From the colour channels themselves.
    #[default]
    None,
    /// From the L stack (LRGB).
    L,
    /// From the mean of all stacks (a synthetic luminance, less noise).
    Synthetic,
}

impl Lum {
    pub const ALL: [Lum; 3] = [Lum::None, Lum::L, Lum::Synthetic];
    pub fn name(self) -> &'static str {
        match self {
            Lum::None => "From the colours", // tr
            Lum::L => "L stack (LRGB)", // tr
            Lum::Synthetic => "Synthetic (all filters)", // tr
        }
    }
}

/// The combination settings.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CombineCfg {
    /// Palette code: three letters for red, green and blue ("SHO", "HOO", "RGB").
    pub code: String,
    /// A free mix instead of the code: for red, green and blue the weight of
    /// each filter (indexed like `Filter::ALL`).
    pub mix: Option<[[f32; 7]; 3]>,
    /// Scale each channel so its bright signal matches the reference's.
    pub even: bool,
    /// The user's strength per filter (indexed like `Filter::ALL`), on top of `even`.
    pub strength: [f32; 7],
    pub lum: Lum,
    /// Hα added to red (HaRGB), 0…1.
    pub ha_red: f32,
    /// Hα mixed into the luminance, 0…1.
    pub ha_lum: f32,
    /// Magenta taken out of stars and nebula (SHO makes stars magenta), 0…1.
    pub magenta: f32,
    /// Green reduced where it stands above red and blue (SCNR), 0…1: SHO's
    /// strong Hα in green turns gold and blue (the "Hubble" look).
    pub green: f32,
    /// Cut to the area that all stacks cover.
    pub crop: bool,
}

impl Default for CombineCfg {
    /// The SHO palette as the menu gives it.
    fn default() -> Self {
        Self::palette("SHO").unwrap()
    }
}

impl CombineCfg {
    /// No palette effects: the code alone, levels evened out, cut to the common area.
    fn plain(code: &str) -> Self {
        Self { code: code.into(), mix: None, even: true, strength: [1.0; 7], lum: Lum::None, ha_red: 0.0, ha_lum: 0.0, magenta: 0.0, green: 0.0, crop: true }
    }
}

/// The palettes offered in the menu: name, code, luminance, Hα into red, Hα into L, magenta, even out.
pub struct Palette {
    pub name: &'static str,
    pub code: &'static str,
    pub lum: Lum,
    pub ha_red: f32,
    pub ha_lum: f32,
    pub magenta: f32,
    pub green: f32,
    pub even: bool,
    /// The filters it needs.
    pub needs: &'static [Filter],
}

pub const PALETTES: &[Palette] = &[
    Palette { name: "RGB", code: "RGB", lum: Lum::None, ha_red: 0.0, ha_lum: 0.0, magenta: 0.0, green: 0.0, even: false, needs: &[Filter::R, Filter::G, Filter::B] },
    Palette { name: "LRGB", code: "RGB", lum: Lum::L, ha_red: 0.0, ha_lum: 0.0, magenta: 0.0, green: 0.0, even: false, needs: &[Filter::L, Filter::R, Filter::G, Filter::B] },
    Palette { name: "HaRGB", code: "RGB", lum: Lum::None, ha_red: 0.3, ha_lum: 0.0, magenta: 0.0, green: 0.0, even: false, needs: &[Filter::Ha, Filter::R, Filter::G, Filter::B] },
    Palette { name: "HaLRGB", code: "RGB", lum: Lum::L, ha_red: 0.3, ha_lum: 0.2, magenta: 0.0, green: 0.0, even: false, needs: &[Filter::Ha, Filter::L, Filter::R, Filter::G, Filter::B] },
    Palette { name: "SHO", code: "SHO", lum: Lum::None, ha_red: 0.0, ha_lum: 0.0, magenta: 0.6, green: 0.8, even: true, needs: &[Filter::Sii, Filter::Ha, Filter::Oiii] },
    Palette { name: "HSO", code: "HSO", lum: Lum::None, ha_red: 0.0, ha_lum: 0.0, magenta: 0.6, green: 0.0, even: true, needs: &[Filter::Ha, Filter::Sii, Filter::Oiii] },
    Palette { name: "HOS", code: "HOS", lum: Lum::None, ha_red: 0.0, ha_lum: 0.0, magenta: 0.0, green: 0.0, even: true, needs: &[Filter::Ha, Filter::Oiii, Filter::Sii] },
    Palette { name: "OHS", code: "OHS", lum: Lum::None, ha_red: 0.0, ha_lum: 0.0, magenta: 0.0, green: 0.8, even: true, needs: &[Filter::Oiii, Filter::Ha, Filter::Sii] },
    Palette { name: "HOO", code: "HOO", lum: Lum::None, ha_red: 0.0, ha_lum: 0.0, magenta: 0.0, green: 0.0, even: true, needs: &[Filter::Ha, Filter::Oiii] },
];

impl CombineCfg {
    /// The settings of a palette from the menu.
    pub fn palette(name: &str) -> Option<Self> {
        let p = PALETTES.iter().find(|p| p.name == name)?;
        Some(Self { lum: p.lum, ha_red: p.ha_red, ha_lum: p.ha_lum, magenta: p.magenta, green: p.green, even: p.even, ..Self::plain(p.code) })
    }

    /// The palette the filters at hand suggest: RGB (with L and Hα if there),
    /// SHO for the three narrowband filters, HOO for Hα and OIII.
    pub fn suggest(have: &[Filter]) -> Option<Self> {
        let has = |f: &[Filter]| f.iter().all(|x| have.contains(x));
        let name = if has(&[Filter::R, Filter::G, Filter::B]) {
            match (have.contains(&Filter::L), have.contains(&Filter::Ha)) {
                (true, true) => "HaLRGB",
                (true, false) => "LRGB",
                (false, true) => "HaRGB",
                _ => "RGB",
            }
        } else if has(&[Filter::Sii, Filter::Ha, Filter::Oiii]) {
            "SHO"
        } else if has(&[Filter::Ha, Filter::Oiii]) {
            "HOO"
        } else {
            return None;
        };
        Self::palette(name)
    }

    /// Whether the palette can be made from the filters at hand.
    pub fn fits(&self, have: &[Filter]) -> bool {
        let need_ha = self.ha_red > 0.0 || self.ha_lum > 0.0;
        let need_l = self.lum == Lum::L;
        self.weights().is_ok_and(|w| w.iter().all(|row| Filter::ALL.iter().all(|f| row[f.index()] == 0.0 || have.contains(f))))
            && (!need_ha || have.contains(&Filter::Ha))
            && (!need_l || have.contains(&Filter::L))
    }

    /// These settings if they fit the filters at hand, else the palette they
    /// suggest (the strengths and the cut kept); None if none fits.
    pub fn for_filters(&self, have: &[Filter]) -> Option<CombineCfg> {
        if self.fits(have) {
            return Some(self.clone());
        }
        let mut s = Self::suggest(have)?;
        (s.strength, s.crop) = (self.strength, self.crop);
        Some(s)
    }

    /// The weights for red, green and blue (by filter): the free mix, or the code.
    pub fn weights(&self) -> Result<[[f32; 7]; 3], String> {
        if let Some(m) = self.mix {
            return Ok(m);
        }
        let letters: Vec<char> = self.code.chars().filter(|c| !c.is_whitespace()).collect();
        if letters.len() != 3 {
            return Err(format!("A palette code has three letters (red, green, blue), e.g. SHO; \"{}\" has {}.", self.code, letters.len()));
        }
        let mut w = [[0f32; 7]; 3];
        for (o, &c) in letters.iter().enumerate() {
            let f = Filter::from_letter(c).ok_or_else(|| format!("\"{c}\" is not a filter letter (L, R, G, B, H, O, S)."))?;
            w[o][f.index()] = 1.0;
        }
        Ok(w)
    }
}

/// A mono stack of one filter.
#[derive(Clone)]
pub struct Channel {
    pub filter: Filter,
    pub img: Gray,
    /// Where it came from (a file name), for messages.
    pub label: String,
}

/// The stacks aligned to the reference and cut to their common area.
#[derive(Clone)]
pub struct Aligned {
    pub channels: Vec<Channel>,
    /// The reference filter.
    pub reference: Filter,
    /// Cut (x0, y0, x1, y1; 0-based, exclusive end) of the reference frame, if cropped.
    pub crop: Option<(usize, usize, usize, usize)>,
    /// Per channel: sky background and bright signal (99.5 % quantile above it), after the cut.
    pub background: Vec<f32>,
    pub signal: Vec<f32>,
    pub notes: Vec<String>,
}

/// Where a stack has data: everything but the empty border that runs in from
/// its edges (zeros where no frame reached: dithering, a meridian flip). Zeros
/// inside are data (dark-subtracted sky clamped at 0).
fn covered(g: &Gray) -> Bits {
    let (h, w) = (g.h, g.w);
    let empty = |v: f32| v == 0.0 || !v.is_finite();
    let mut m = Bits::from_fn(h, w, |_, _| true);
    for y in 0..h {
        for x in (0..w).take_while(|&x| empty(g.at(y, x))) {
            m.v[y * w + x] = false;
        }
        for x in (0..w).rev().take_while(|&x| empty(g.at(y, x))) {
            m.v[y * w + x] = false;
        }
    }
    for x in 0..w {
        for y in (0..h).take_while(|&y| empty(g.at(y, x))) {
            m.v[y * w + x] = false;
        }
        for y in (0..h).rev().take_while(|&y| empty(g.at(y, x))) {
            m.v[y * w + x] = false;
        }
    }
    m
}

fn to_img(g: &Gray) -> Img {
    g.map(|v| [v, v, v])
}

/// Aligns the stacks on their stars to the reference and cuts them to the area
/// they all cover (when `crop`). Each stack is resampled with Lanczos-3.
pub fn align(chs: &[Channel], crop: bool, progress: &dyn Fn(&str) -> Result<(), String>) -> Result<Aligned, String> {
    if chs.is_empty() {
        return Err("No stacks to combine.".into());
    }
    let mut seen = std::collections::HashSet::new();
    for c in chs {
        if !seen.insert(c.filter) {
            return Err(format!("Two stacks are marked {}: each filter once.", c.filter.name()));
        }
    }
    let ri = [Filter::Ha, Filter::L]
        .iter()
        .find_map(|f| chs.iter().position(|c| c.filter == *f))
        .unwrap_or(0);
    let reference = &chs[ri];
    let (h, w) = (reference.img.h, reference.img.w);
    progress(&format!("Finding the stars of {}…", reference.filter.name()))?;
    let ones = Gray::filled(h, w, 1.0);
    let ref_stars = detect_stars(&to_img(&reference.img), &ones);
    if ref_stars.len() < 10 {
        return Err(format!("Too few stars in the {} stack ({}) to align the others to it.", reference.filter.name(), ref_stars.len()));
    }
    let mut notes = Vec::new();
    let mut out: Vec<Channel> = Vec::with_capacity(chs.len());
    let mut cover = covered(&reference.img);
    for (k, c) in chs.iter().enumerate() {
        if k == ri {
            out.push(Channel { img: reference.img.clone(), ..c.clone() });
            continue;
        }
        progress(&format!("Aligning {} to {}…", c.filter.name(), reference.filter.name()))?;
        let stars = detect_stars(&to_img(&c.img), &Gray::filled(c.img.h, c.img.w, 1.0));
        let (t, matched, err) = align_stars(&ref_stars, &stars, w.max(c.img.w), Model::Homography)
            .map_err(|e| format!("{} could not be aligned to {}: {e}", c.filter.name(), reference.filter.name()))?;
        notes.push(format!("{} aligned to {}: {matched} stars, error {err:.2} px", c.filter.name(), reference.filter.name()));
        let warp = Warp::new(t);
        let store = FrameStore::with_channels(c.img.h, c.img.w, 1, 1, &std::env::temp_dir())?;
        store.store_shared(0, &to_img(&c.img));
        let own = covered(&c.img);
        let (sw, sh) = (c.img.w as f64, c.img.h as f64);
        // Inside the stack's data by a pixel (Lanczos reaches a little further).
        let inside = |px: f64, py: f64| {
            px >= 1.5 && py >= 1.5 && px <= sw - 0.5 && py <= sh - 0.5 && {
                let (xi, yi) = (px.round() as usize - 1, py.round() as usize - 1);
                own.at(yi, xi) && own.at(yi.saturating_sub(1), xi.saturating_sub(1)) && own.at((yi + 1).min(c.img.h - 1), (xi + 1).min(c.img.w - 1))
            }
        };
        let mut img = Gray::new(h, w);
        let mut ok = vec![false; h * w];
        img.px.par_chunks_mut(w).zip(ok.par_chunks_mut(w)).enumerate().for_each(|(y, (row, okr))| {
            for (x, v) in row.iter_mut().enumerate() {
                let (px, py) = warp.mapto(x as f64 + 1.0, y as f64 + 1.0);
                okr[x] = inside(px, py);
                *v = if okr[x] { store.sample_lanczos(0, px, py).map(|s| s[0]).unwrap_or(0.0) } else { 0.0 };
            }
        });
        for (i, k) in ok.iter().enumerate() {
            if !k {
                cover.v[i] = false;
            }
        }
        out.push(Channel { img, ..c.clone() });
    }
    let mut crop_rect = None;
    if crop {
        // The largest rectangle all stacks cover (on a coarse grid, then inside it).
        let s = 4;
        let coarse = Bits::from_fn(h.div_ceil(s), w.div_ceil(s), |y, x| {
            let (y0, x0) = (y * s, x * s);
            (y0..(y0 + s).min(h)).all(|yy| (x0..(x0 + s).min(w)).all(|xx| cover.at(yy, xx)))
        });
        let ((r0, r1), (c0, c1)) = crate::stitcher::render::largest_rectangle(&coarse).ok_or("The stacks do not overlap.")?;
        let (x0, y0, x1, y1) = (c0 * s, r0 * s, ((c1 + 1) * s).min(w), ((r1 + 1) * s).min(h));
        if (x1 - x0) * (y1 - y0) < h * w / 4 {
            return Err(format!(
                "The stacks overlap in only {} % of the frame: are they of the same object?",
                (100 * (x1 - x0) * (y1 - y0) / (h * w)).max(1)
            ));
        }
        if (x0, y0, x1, y1) != (0, 0, w, h) {
            notes.push(format!("Cut to the common area: {}×{} of {}×{} px", x1 - x0, y1 - y0, w, h));
            for c in &mut out {
                c.img = c.img.crop(y0, y1, x0, x1);
            }
            crop_rect = Some((x0, y0, x1, y1));
        }
    }
    let (mut background, mut signal) = (Vec::new(), Vec::new());
    for c in &out {
        let step = (c.img.len() / 400_000).max(1);
        let mut v: Vec<f32> = c.img.px.iter().step_by(step).copied().filter(|v| v.is_finite()).collect();
        let q = quantiles(&mut v, &[0.5, 0.995]);
        background.push(q[0]);
        signal.push((q[1] - q[0]).max(1e-6));
    }
    Ok(Aligned { channels: out, reference: reference.filter, crop: crop_rect, background, signal, notes })
}

impl Aligned {
    /// A copy at scale `f` (< 1: smaller) for quick previews; the levels stay as measured.
    pub fn resized(&self, f: f64) -> Aligned {
        let mut a = self.clone();
        if f < 1.0 {
            for c in &mut a.channels {
                c.img = crate::image::resize(&c.img, f);
            }
        }
        a
    }

    /// The automatic strength of each stack ("even out levels"): its bright
    /// signal made equal to the reference's. 1 for all when `even` is off.
    pub fn auto_factors(&self, even: bool) -> Vec<f32> {
        let r = self.channels.iter().position(|c| c.filter == self.reference).unwrap_or(0);
        self.signal.iter().map(|s| if even { self.signal[r] / s } else { 1.0 }).collect()
    }

    /// The colour image (linear, background near the reference's level).
    pub fn combine(&self, cfg: &CombineCfg) -> Result<Img, String> {
        let wts = cfg.weights()?;
        let have: Vec<Filter> = self.channels.iter().map(|c| c.filter).collect();
        for (o, row) in wts.iter().enumerate() {
            if row.iter().all(|&v| v == 0.0) {
                return Err(format!("Nothing goes into {}.", ["red", "green", "blue"][o]));
            }
            for f in Filter::ALL {
                if row[f.index()] != 0.0 && !have.contains(&f) {
                    return Err(format!("The palette needs a {} stack.", f.name()));
                }
            }
        }
        let need = |f: Filter, what: &str| -> Result<usize, String> { have.iter().position(|&x| x == f).ok_or_else(|| format!("{what} needs a {} stack.", f.name())) };
        let ha = if cfg.ha_red > 0.0 || cfg.ha_lum > 0.0 { Some(need(Filter::Ha, "Hα blending")?) } else { None };
        let li = if cfg.lum == Lum::L { Some(need(Filter::L, "Luminance from L")?) } else { None };
        let auto = self.auto_factors(cfg.even);
        let k: Vec<f32> = self.channels.iter().enumerate().map(|(i, c)| auto[i] * cfg.strength[c.filter.index()]).collect();
        let r = self.channels.iter().position(|c| c.filter == self.reference).unwrap_or(0);
        let pedestal = self.background[r];
        let n = self.channels.len();
        // Each output's weights over the channels at hand.
        let cw: Vec<[f32; 3]> = self.channels.iter().map(|c| [wts[0][c.filter.index()], wts[1][c.filter.index()], wts[2][c.filter.index()]]).collect();
        let sums: [f32; 3] = [0, 1, 2].map(|o| cw.iter().map(|w| w[o]).sum::<f32>().max(1e-6));
        let (h, w) = (self.channels[0].img.h, self.channels[0].img.w);
        let bg = self.background.clone();
        let mut out = Img::new(h, w);
        out.px.par_iter_mut().enumerate().for_each(|(i, p)| {
            let v: Vec<f32> = (0..n).map(|c| (self.channels[c].img.px[i] - bg[c]) * k[c]).collect();
            let mut rgb = [0f32; 3];
            for o in 0..3 {
                rgb[o] = (0..n).map(|c| cw[c][o] * v[c]).sum::<f32>() / sums[o];
            }
            if let Some(h) = ha {
                rgb[0] = (1.0 - cfg.ha_red) * rgb[0] + cfg.ha_red * v[h].max(rgb[0]);
            }
            if cfg.green > 0.0 {
                let m = (rgb[0] + rgb[2]) / 2.0;
                if rgb[1] > m {
                    rgb[1] -= cfg.green * (rgb[1] - m);
                }
            }
            if cfg.magenta > 0.0 {
                let m = rgb[0].min(rgb[2]) - rgb[1];
                if m > 0.0 {
                    rgb[0] -= cfg.magenta * m;
                    rgb[2] -= cfg.magenta * m;
                }
            }
            let target = match cfg.lum {
                Lum::None => None,
                Lum::L => li.map(|l| v[l]),
                Lum::Synthetic => Some(v.iter().sum::<f32>() / n as f32),
            };
            let target = match (target, ha) {
                (Some(t), Some(h)) if cfg.ha_lum > 0.0 => Some((1.0 - cfg.ha_lum) * t + cfg.ha_lum * v[h]),
                (None, Some(h)) if cfg.ha_lum > 0.0 => Some((1.0 - cfg.ha_lum) * luminance(rgb) + cfg.ha_lum * v[h]),
                (t, _) => t,
            };
            if let Some(t) = target {
                let y = luminance(rgb);
                // In faint areas (noise around zero) the colour cannot be scaled: add the difference.
                if y > 1e-4 {
                    let s = t / y;
                    rgb = rgb.map(|c| c * s);
                } else {
                    rgb = rgb.map(|c| c + (t - y));
                }
            }
            *p = rgb.map(|c| c + pedestal);
        });
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{Rng, SeedableRng};

    #[test]
    fn filter_names_and_codes() {
        for (s, f) in [("Ha", Filter::Ha), ("H-alpha", Filter::Ha), ("OIII", Filter::Oiii), ("O3", Filter::Oiii), ("S2", Filter::Sii), ("Lum", Filter::L), ("Red", Filter::R)] {
            assert_eq!(Filter::parse(s), Some(f), "{s}");
        }
        assert_eq!(Filter::in_name("2023-04-16_03-48-38_OIII_NGC 6979_300.00s_0000.fits"), Some(Filter::Oiii));
        assert_eq!(Filter::in_name("masterFlat_BIN-1_4656x3520_FILTER-Ha_mono.fit"), Some(Filter::Ha));
        assert_eq!(Filter::in_name("IMG_0001.CR2"), None);
        for (s, f) in [("Ha 7nm", Some(Filter::Ha)), ("H-Alpha 3nm", Some(Filter::Ha)), ("Antlia SII 3nm", Some(Filter::Sii)), ("OIII-6.5nm", Some(Filter::Oiii)), ("Baader R", Some(Filter::R)), ("L-eXtreme", None), ("1", None)] {
            assert_eq!(Filter::parse_loose(s), f, "{s}");
        }
        let w = CombineCfg { code: "HOS".into(), ..Default::default() }.weights().unwrap();
        assert_eq!((w[0][Filter::Ha.index()], w[1][Filter::Oiii.index()], w[2][Filter::Sii.index()]), (1.0, 1.0, 1.0));
        assert!(CombineCfg { code: "HX".into(), ..Default::default() }.weights().is_err());
        assert_eq!(CombineCfg::suggest(&[Filter::Ha, Filter::Oiii]).unwrap().code, "HOO");
        assert_eq!(CombineCfg::suggest(&[Filter::Sii, Filter::Ha, Filter::Oiii]).unwrap().code, "SHO");
        assert_eq!(CombineCfg::suggest(&[Filter::L, Filter::R, Filter::G, Filter::B]).unwrap().lum, Lum::L);
    }

    /// Three stacks of one star field, shifted against each other and of different
    /// strength: aligned back, cut to the common area, and evened out.
    #[test]
    fn stacks_are_aligned_cropped_and_evened_out() {
        let (h, w) = (240, 320);
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(7);
        let stars: Vec<(f64, f64, f64)> = (0..160).map(|_| (rng.gen::<f64>() * 400.0 - 40.0, rng.gen::<f64>() * 300.0 - 30.0, 0.05 + rng.gen::<f64>() * 0.5)).collect();
        let field = |dx: f64, dy: f64, gain: f32, seed: u64| {
            let mut r = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
            let mut g = Gray::filled(h, w, 0.02);
            for &(x, y, f) in &stars {
                let (x, y) = (x + dx, y + dy);
                for yy in (y as i64 - 4).max(0)..(y as i64 + 5).min(h as i64) {
                    for xx in (x as i64 - 4).max(0)..(x as i64 + 5).min(w as i64) {
                        let d2 = (xx as f64 - x).powi(2) + (yy as f64 - y).powi(2);
                        g.px[yy as usize * w + xx as usize] += (f * (-d2 / 2.4).exp()) as f32;
                    }
                }
            }
            for v in &mut g.px {
                *v = 0.02 + (*v - 0.02) * gain + 0.0005 * (r.gen::<f32>() - 0.5);
            }
            g
        };
        let chs = vec![
            Channel { filter: Filter::Ha, img: field(0.0, 0.0, 1.0, 1), label: "ha".into() },
            Channel { filter: Filter::Oiii, img: field(7.3, -4.6, 0.5, 2), label: "oiii".into() },
            Channel { filter: Filter::Sii, img: field(-5.2, 3.1, 0.1, 3), label: "sii".into() },
        ];
        let al = align(&chs, true, &|_| Ok(())).unwrap();
        assert_eq!(al.reference, Filter::Ha);
        let (x0, y0, x1, y1) = al.crop.expect("cut to the common area");
        assert!(x0 >= 4 && y0 >= 2 && x1 <= w - 6 && y1 <= h - 3, "{:?}", al.crop);
        // Aligned: the stacks agree pixel by pixel once evened out.
        let k = al.auto_factors(true);
        assert!((k[1] - 2.0).abs() < 0.3 && (k[2] - 10.0).abs() < 1.5, "{k:?}");
        let a = &al.channels[0].img;
        for c in 1..3 {
            let b = &al.channels[c].img;
            let err: f32 = a.px.iter().zip(&b.px).map(|(p, q)| ((p - al.background[0]) - (q - al.background[c]) * k[c]).abs()).sum::<f32>() / a.len() as f32;
            assert!(err < 0.004, "{}: mean difference {err}", al.channels[c].filter.name());
        }
        // A palette needs its filters; SHO gives a colour image of the cut size.
        let img = al.combine(&CombineCfg::palette("SHO").unwrap()).unwrap();
        assert_eq!((img.w, img.h), (x1 - x0, y1 - y0));
        assert!(al.combine(&CombineCfg::palette("RGB").unwrap()).is_err());
    }
}
