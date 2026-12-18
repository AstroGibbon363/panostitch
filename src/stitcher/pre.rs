//! Pre-edits: corrections of each photo before stitching, as editing the
//! photos in a raw converter first (as with Sequator): exposure, white
//! balance and hot pixels (noise reduction is for the whole panorama, in
//! Post-processing; a `noise` in old projects is ignored). They are set
//! for groups of photos (e.g. the rows of the panorama), are used for
//! matching and rendering, and apply again when photos are read at full size.

use crate::image::Img;
pub use crate::timelapse::temporal::HotCand;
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
    /// Hot pixels taken out (set for all photos at once, see `PreEdits::hot`).
    #[serde(skip)]
    pub hot: bool,
}

impl Default for PreEdit {
    fn default() -> Self {
        Self { ev: 0.0, temperature: 0.0, tint: 0.0, hot: false }
    }
}

impl PreEdit {
    /// Changes nothing.
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    /// A key of the settings (for caches).
    pub fn key(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for v in [self.ev, self.temperature, self.tint] {
            v.to_bits().hash(&mut h);
        }
        self.hot.hash(&mut h);
        h.finish()
    }

    /// `img` pre-edited. `linear`: the data is linear light (FITS / XISF);
    /// otherwise it is sRGB-encoded (photos as loaded for stitching), and the
    /// light is corrected on linear values.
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
        let mut out = if linear { lin } else { lin.map(|c| c.map(|v| linear_to_srgb(v.clamp(0.0, 1.0)))) };
        out.map_inplace(|c| c.map(|v| v.max(0.0)));
        out
    }
}

/// `img` pre-edited with `old` (exposure and white balance; its hot pixels
/// and trails as they are) changed to `new`, without reading the photo again:
/// the light is scaled by the ratio of the two. None when that is not the
/// same as pre-editing the photo again: the hot pixels differ, or `old`
/// clipped bright parts that `new` would bring back.
pub fn reedit(img: &Img, old: &PreEdit, new: &PreEdit, linear: bool) -> Option<Img> {
    if old.hot != new.hot {
        return None;
    }
    let mul = |e: &PreEdit| {
        let g = crate::finish::wb_gains(e.temperature, e.tint);
        let k = 2f32.powf(e.ev as f32);
        [g[0] * k, g[1] * k, g[2] * k]
    };
    let (mo, mn) = (mul(old), mul(new));
    if mo.iter().any(|&m| !(m > 0.0)) {
        return None;
    }
    let ratio = [mn[0] / mo[0], mn[1] / mo[1], mn[2] / mo[2]];
    if linear {
        // No clipping on linear data (only below 0, which scaling keeps).
        return Some(img.map(|c| [0, 1, 2].map(|k| (c[k] * ratio[k]).max(0.0))));
    }
    // Encoded data was clipped at white after `old`: where a channel was made
    // brighter (×mo > 1) and is now darkened, the clipped light is lost.
    let old_none = old.is_none() || (mo == [1.0; 3]);
    let lost = |k: usize| !old_none && mo[k] > 1.0 && ratio[k] < 1.0;
    if (0..3).any(lost) && img.px.iter().any(|c| (0..3).any(|k| lost(k) && c[k] >= 0.9999)) {
        return None;
    }
    use rayon::prelude::*;
    let px: Vec<[f32; 3]> = img.px.par_iter().map(|c| [0, 1, 2].map(|k| {
        let lin = srgb_to_linear(c[k].clamp(0.0, 1.0)) * ratio[k];
        linear_to_srgb(lin.clamp(0.0, 1.0)).max(0.0)
    })).collect();
    Some(Img::from_vec(img.h, img.w, px))
}

/// Groups of photos with a pre-edit of their own; photos in no group get `all`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreEdits {
    pub all: PreEdit,
    pub groups: Vec<PreGroup>,
    /// Hot pixels taken out of every photo (a property of the sensor, not of a group).
    pub hot: bool,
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
        let mut e = self.group_of(path).map(|g| self.groups[g].edit).unwrap_or(self.all);
        e.hot = self.hot;
        e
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
        !self.hot && self.all.is_none() && self.groups.iter().all(|g| g.edit.is_none() || g.paths.is_empty())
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


/// A photo as loaded, made ready for stitching: its hot pixels `hot` (indices
/// y · w + x in the photo as loaded, `loaded_w` px wide; `img` is `scale`
/// times larger) taken out when `e.hot`, then the pre-edit `e`.
pub fn develop(img: Img, e: &PreEdit, hot: &[u32], loaded_w: usize, scale: f64, linear: bool) -> Img {
    let mut img = img;
    if e.hot && !hot.is_empty() {
        fix_hot_scaled(&mut img, hot, loaded_w, scale);
    }
    let rest = PreEdit { hot: false, ..*e };
    if rest.is_none() { img } else { rest.apply(&img, linear) }
}

/// Hot pixels (found in a photo `loaded_w` px wide) taken out of `img`, which
/// is `scale` times larger: each with the block demosaicing spread it over,
/// replaced by the median of the ring around it.
pub fn fix_hot_scaled(img: &mut Img, hot: &[u32], loaded_w: usize, scale: f64) {
    if (scale - 1.0).abs() < 1e-9 && img.w == loaded_w {
        crate::timelapse::temporal::fix_hot(img, hot);
        return;
    }
    let (w, h) = (img.w, img.h);
    for &p in hot {
        let (y, x) = ((p as usize / loaded_w.max(1)) as f64, (p as usize % loaded_w.max(1)) as f64);
        // The 3 × 3 block at the loaded size, here.
        let (y0, y1) = (((y - 1.0) * scale).floor() as i64, ((y + 2.0) * scale).ceil() as i64 - 1);
        let (x0, x1) = (((x - 1.0) * scale).floor() as i64, ((x + 2.0) * scale).ceil() as i64 - 1);
        if y0 < 1 || x0 < 1 || y1 + 1 >= h as i64 || x1 + 1 >= w as i64 {
            continue;
        }
        let mut ring: [Vec<f32>; 3] = Default::default();
        for yy in y0 - 1..=y1 + 1 {
            for xx in x0 - 1..=x1 + 1 {
                if yy == y0 - 1 || yy == y1 + 1 || xx == x0 - 1 || xx == x1 + 1 {
                    let c = img.at(yy as usize, xx as usize);
                    for k in 0..3 {
                        ring[k].push(c[k]);
                    }
                }
            }
        }
        let m = [0, 1, 2].map(|k| crate::image::median(&mut ring[k]));
        for yy in y0..=y1 {
            for xx in x0..=x1 {
                img.set(yy as usize, xx as usize, m);
            }
        }
    }
}

/// Which photos share a sensor position for their pixels: size as loaded and
/// how they were turned upright.
pub type SensorKey = (usize, usize, u16);

/// Hot pixels of each set of photos with the same `SensorKey`, from what
/// stuck out of each photo as loaded (see `temporal::hot_candidates`). The
/// camera turns between the photos of a panorama, so only the sensor's own
/// faults stay put: found in half the photos (and 3).
pub fn hot_maps(photos: &[(SensorKey, std::sync::Arc<Vec<HotCand>>)]) -> std::collections::HashMap<SensorKey, std::sync::Arc<Vec<u32>>> {
    let mut by: std::collections::HashMap<SensorKey, Vec<Vec<HotCand>>> = Default::default();
    for (k, c) in photos {
        by.entry(*k).or_default().push(c.as_ref().clone());
    }
    by.into_iter().map(|(k, c)| (k, std::sync::Arc::new(crate::timelapse::temporal::hot_map_frac(&c, 0.5)))).collect()
}
