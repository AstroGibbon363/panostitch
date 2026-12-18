//! Pre-edits: corrections of each photo before stitching, as editing the
//! photos in a raw converter first (as with Sequator): exposure, white
//! balance, the photo's own sky gradient, and noise reduction. They are set
//! for groups of photos (e.g. the rows of the panorama), are used for
//! matching and rendering, and apply again when photos are read at full size.

use crate::image::Img;
use crate::stacker::{linear_to_srgb, srgb_to_linear};
use serde::{Deserialize, Serialize};

/// The pre-edit of a photo; the default changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreEdit {
    /// Exposure (EV).
    pub ev: f64,
    /// Temperature and tint, as the settings of `finish::FinishParams` (0 = unchanged).
    pub temperature: f64,
    pub tint: f64,
    /// Take out the photo's own gradient in the sky (light pollution, moonlight).
    pub gradient: bool,
    /// Noise reduction of the brightness and of the colour, 0 … 1.
    pub noise: f64,
    pub color_noise: f64,
}

impl Default for PreEdit {
    fn default() -> Self {
        Self { ev: 0.0, temperature: 0.0, tint: 0.0, gradient: false, noise: 0.0, color_noise: 0.0 }
    }
}

impl PreEdit {
    /// Changes nothing.
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    /// Whether it changes what matching sees (features are found again).
    pub fn key(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for v in [self.ev, self.temperature, self.tint, self.noise, self.color_noise] {
            v.to_bits().hash(&mut h);
        }
        self.gradient.hash(&mut h);
        h.finish()
    }

    /// `img` pre-edited. `linear`: the data is linear light (FITS / XISF);
    /// otherwise it is sRGB-encoded (photos as loaded for stitching), and the
    /// light is corrected on linear values, the noise on the encoded ones (as a
    /// raw converter does).
    pub fn apply(&self, img: &Img, linear: bool) -> Img {
        if self.is_none() {
            return img.clone();
        }
        let g = crate::finish::wb_gains(self.temperature, self.tint);
        let k = 2f32.powf(self.ev as f32);
        let mul = [g[0] * k, g[1] * k, g[2] * k];
        let mut lin = if linear { img.clone() } else { img.map(|c| c.map(|v| srgb_to_linear(v.clamp(0.0, 1.0)))) };
        if mul != [1.0; 3] {
            lin.map_inplace(|c| [c[0] * mul[0], c[1] * mul[1], c[2] * mul[2]]);
        }
        if self.gradient {
            remove_sky_gradient(&mut lin);
        }
        let mut out = if linear { lin } else { lin.map(|c| c.map(|v| linear_to_srgb(v.clamp(0.0, 1.0)))) };
        if self.noise > 0.0 {
            out = crate::denoise::reduce_noise(&out, self.noise.clamp(0.0, 1.0));
        }
        if self.color_noise > 0.0 {
            out = crate::denoise::reduce_color_noise(&out, self.color_noise.clamp(0.0, 1.0));
        }
        out.map_inplace(|c| c.map(|v| v.max(0.0)));
        out
    }
}

/// The photo's own gradient taken out of its sky (found as in Star stacking's
/// automatic sky); photos without sky stay as they are.
fn remove_sky_gradient(img: &mut Img) {
    let (mask, _) = crate::stacker::detect_sky(img, 96, None, 0.01);
    if !mask.any() {
        return;
    }
    let sky = crate::stacker::Sky { mode: crate::stacker::SkyMode::IrregularMask, line: None, gradient: 0.0, mask, feather: 0.02 };
    let wt = crate::stacker::sky_weight(&sky, img.h, img.w);
    crate::stacker::remove_frame_gradient(img, &wt);
}

/// Groups of photos with a pre-edit of their own; photos in no group get `all`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreEdits {
    pub all: PreEdit,
    pub groups: Vec<PreGroup>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreGroup {
    pub name: String,
    pub edit: PreEdit,
    /// The photos (paths) in it.
    pub paths: Vec<String>,
}

impl PreEdits {
    /// The pre-edit of the photo at `path`.
    pub fn of(&self, path: &str) -> PreEdit {
        self.group_of(path).map(|g| self.groups[g].edit).unwrap_or(self.all)
    }
    /// The group the photo at `path` is in.
    pub fn group_of(&self, path: &str) -> Option<usize> {
        self.groups.iter().position(|g| g.paths.iter().any(|p| p == path))
    }
    /// Move the photos `paths` into group `g` (out of any other); None = back to all.
    pub fn assign(&mut self, paths: &[String], g: Option<usize>) {
        for gr in self.groups.iter_mut() {
            gr.paths.retain(|p| !paths.contains(p));
        }
        if let Some(gr) = g.and_then(|g| self.groups.get_mut(g)) {
            gr.paths.extend(paths.iter().cloned());
        }
    }
    /// Nothing is changed for any photo.
    pub fn is_none(&self) -> bool {
        self.all.is_none() && self.groups.iter().all(|g| g.edit.is_none() || g.paths.is_empty())
    }
}

/// Rows of a panorama from the photos' elevations (degrees above the horizon;
/// NaN = not placed): photos within `gap`° of the next one go together.
/// Returns the rows from the top, each with the indices of its photos.
pub fn rows_by_elevation(elev: &[f64], gap: f64) -> Vec<Vec<usize>> {
    let mut idx: Vec<usize> = (0..elev.len()).filter(|&i| elev[i].is_finite()).collect();
    idx.sort_by(|&a, &b| elev[b].total_cmp(&elev[a]));
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for i in idx {
        match rows.last_mut() {
            Some(r) if elev[*r.last().unwrap()] - elev[i] <= gap => r.push(i),
            _ => rows.push(vec![i]),
        }
    }
    rows
}

