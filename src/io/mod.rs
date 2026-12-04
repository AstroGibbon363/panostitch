//! Loading and saving images: JPEG, PNG, TIFF, BMP (the `image` crate), camera
//! RAW (`raw`), FITS (`fits`) and XISF (`xisf`).

pub mod fits;
pub mod raw;
pub mod xisf;

use crate::image::{Img, Rgb};
use std::path::Path;

pub use raw::{available_raw_decoders, orient, orientation_code, shot_info, RawDecoder, ShotInfo, WhiteBalance};

pub const RAW_EXTS: &[&str] = &[
    "cr2", "cr3", "nef", "nrw", "arw", "srf", "dng", "raf", "orf", "rw2", "pef", "srw", "raw", "3fr", "iiq",
];
pub const FITS_EXTS: &[&str] = &["fits", "fit", "fts"];
pub const XISF_EXTS: &[&str] = &["xisf"];
pub const PLAIN_EXTS: &[&str] = &["jpg", "jpeg", "png", "tif", "tiff", "bmp"];

/// Lower-case extension of a path, without the dot.
pub fn ext_of(path: &str) -> String {
    Path::new(path).extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).unwrap_or_default()
}

pub fn is_raw(path: &str) -> bool {
    RAW_EXTS.contains(&ext_of(path).as_str())
}
pub fn is_fits(path: &str) -> bool {
    FITS_EXTS.contains(&ext_of(path).as_str())
}
pub fn is_xisf(path: &str) -> bool {
    XISF_EXTS.contains(&ext_of(path).as_str())
}
/// FITS or XISF: astronomy formats, saved as linear 32-bit float.
pub fn is_astro(path: &str) -> bool {
    is_fits(path) || is_xisf(path)
}
pub fn is_image(path: &str) -> bool {
    let e = ext_of(path);
    let e = e.as_str();
    RAW_EXTS.contains(&e) || FITS_EXTS.contains(&e) || XISF_EXTS.contains(&e) || PLAIN_EXTS.contains(&e)
}
/// All image extensions (with the dot), sorted.
pub fn image_exts() -> Vec<String> {
    let mut v: Vec<String> =
        RAW_EXTS.iter().chain(FITS_EXTS).chain(XISF_EXTS).chain(PLAIN_EXTS).map(|e| format!(".{e}")).collect();
    v.sort();
    v
}

/// Output formats offered in the window: (extension, description).
pub const OUTPUT_FORMATS: [(&str, &str); 5] = [
    ("tif", "TIFF, 16-bit (as shown)"),
    ("png", "PNG, 16-bit (as shown)"),
    ("jpg", "JPEG, 8-bit (as shown)"),
    ("fits", "FITS, 32-bit float (linear)"),
    ("xisf", "XISF, 32-bit float (linear)"),
];

/// `path` with its extension replaced by `ext`.
pub fn with_ext(path: &str, ext: &str) -> String {
    Path::new(path).with_extension(ext).to_string_lossy().to_string()
}

/// Options for loading a RAW file (ignored for the other formats).
#[derive(Clone, Debug)]
pub struct LoadOptions {
    pub decoder: RawDecoder,
    /// Decode RAW files and colour-camera (Bayer) FITS / XISF files at half size.
    pub half: bool,
    /// Keep RAW data linear (no tone curve); for stacking.
    pub linear: bool,
    pub wb: WhiteBalance,
    /// Demosaicing for dcraw-style decoders (0 bilinear, 1 VNG, 2 PPG, 3 AHD, …); None = default.
    pub quality: Option<u32>,
    /// Turn camera RAW images upright by their orientation tag. Off for stacking:
    /// calibration needs every frame as the sensor recorded it, and cameras tag
    /// darks and flats inconsistently (e.g. shot pointing up).
    pub orient: bool,
    /// Colour filter array of FITS / XISF files from astro cameras: from the
    /// header (BAYERPAT), none (mono), or a given Bayer pattern.
    pub cfa: Cfa,
}

/// The colour filter array of a FITS / XISF file (camera RAW files are decoded
/// by their decoder).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Cfa {
    /// As the header says (BAYERPAT / ColorFilterArray); no pattern: mono.
    #[default]
    Auto,
    /// Never debayer: a mono camera (a BAYERPAT written by mistake is ignored).
    Mono,
    Rggb,
    Bggr,
    Grbg,
    Gbrg,
}

impl Cfa {
    pub const ALL: [Cfa; 6] = [Cfa::Auto, Cfa::Mono, Cfa::Rggb, Cfa::Bggr, Cfa::Grbg, Cfa::Gbrg];
    pub fn name(self) -> &'static str {
        match self {
            Cfa::Auto => "From the file", // tr
            Cfa::Mono => "Mono (no debayer)", // tr
            Cfa::Rggb => "RGGB",
            Cfa::Bggr => "BGGR",
            Cfa::Grbg => "GRBG",
            Cfa::Gbrg => "GBRG",
        }
    }
    pub fn from_name(s: &str) -> Option<Cfa> {
        Cfa::ALL.into_iter().find(|c| c.name() == s)
    }
    /// The pattern to debayer with, given the header's (already corrected for offsets); "" = mono.
    pub fn pattern(self, header: &str) -> String {
        match self {
            Cfa::Auto => header.to_string(),
            Cfa::Mono => String::new(),
            c => c.name().to_string(),
        }
    }
}

impl Default for LoadOptions {
    fn default() -> Self {
        Self { decoder: RawDecoder::Auto, half: false, linear: false, wb: WhiteBalance::Camera, quality: None, orient: true, cfa: Cfa::Auto }
    }
}

/// Load RAW, FITS, XISF, JPEG, PNG, TIFF or BMP into an RGB float image (0…1 nominal).
pub fn load_any(path: &str, opt: &LoadOptions) -> Result<Img, String> {
    let e = ext_of(path);
    let e = e.as_str();
    if FITS_EXTS.contains(&e) {
        return fits::read_fits_cfa(path, opt.half, opt.cfa);
    }
    if XISF_EXTS.contains(&e) {
        return xisf::read_xisf_cfa(path, opt.half, opt.cfa);
    }
    if RAW_EXTS.contains(&e) {
        return raw::load_raw(path, opt);
    }
    load_plain(path)
}

/// JPEG, PNG, TIFF, BMP through the `image` crate (8 or 16 bit → 0…1).
pub fn load_plain(path: &str) -> Result<Img, String> {
    let mut reader = image::ImageReader::open(path).map_err(|e| format!("{}: {e}", basename(path)))?;
    reader.no_limits();
    let reader = reader.with_guessed_format().map_err(|e| format!("{}: {e}", basename(path)))?;
    let dyn_img = reader.decode().map_err(|e| format!("{}: {e}", basename(path)))?;
    Ok(from_dynamic(dyn_img))
}

pub fn from_dynamic(dyn_img: image::DynamicImage) -> Img {
    let (w, h) = (dyn_img.width() as usize, dyn_img.height() as usize);
    let f = dyn_img.into_rgb32f();
    let v = f.into_raw();
    let px: Vec<Rgb> = v.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    Img::from_vec(h, w, px)
}

pub fn basename(path: &str) -> String {
    Path::new(path).file_name().and_then(|s| s.to_str()).unwrap_or(path).to_string()
}

/// Save with a sensible bit depth: 16-bit for TIFF/PNG, 8-bit for JPEG/BMP, and
/// 32-bit float FITS / XISF (values kept as they are, not clipped).
pub fn save_panorama(path: &str, img: &Img) -> Result<(), String> {
    save_image(path, img, 95)
}

/// As `save_panorama`, with more FITS header cards (sky coordinates); other
/// formats leave them out.
pub fn save_panorama_with(path: &str, img: &Img, cards: &[fits::Card]) -> Result<(), String> {
    if is_fits(path) {
        return fits::write_fits_with(path, img, cards);
    }
    if is_xisf(path) {
        return xisf::write_xisf_with(path, img, cards);
    }
    save_panorama(path, img)
}

/// As `save_panorama`, with the JPEG quality (1…100).
pub fn save_image(path: &str, img: &Img, jpeg_quality: u8) -> Result<(), String> {
    if is_fits(path) {
        return fits::write_fits(path, img);
    }
    if is_xisf(path) {
        return xisf::write_xisf(path, img);
    }
    let e = ext_of(path);
    let (w, h) = (img.w, img.h);
    match e.as_str() {
        "tif" | "tiff" | "png" => save_rgb16(path, w, h, to_rgb16(img)),
        _ => save_rgb8(path, w, h, to_rgb8(img), jpeg_quality),
    }
}

/// 16-bit RGB samples (clamped to 0…1).
pub fn to_rgb16(img: &Img) -> Vec<u16> {
    let mut buf: Vec<u16> = Vec::with_capacity(img.len() * 3);
    for p in &img.px {
        for c in p {
            buf.push((if c.is_nan() { 0.0 } else { c.clamp(0.0, 1.0) } * 65535.0).round() as u16);
        }
    }
    buf
}

/// Save 16-bit RGB samples (`w × h`, row by row) as TIFF or PNG.
pub fn save_rgb16(path: &str, w: usize, h: usize, buf: Vec<u16>) -> Result<(), String> {
    let im: image::ImageBuffer<image::Rgb<u16>, Vec<u16>> = image::ImageBuffer::from_raw(w as u32, h as u32, buf).ok_or("bad buffer")?;
    im.save(path).map_err(|e| format!("Cannot save {}: {e}", basename(path)))
}

/// Save 8-bit RGB bytes (`w × h`, row by row) as JPEG (with the quality, 1…100), BMP, or another 8-bit type.
pub fn save_rgb8(path: &str, w: usize, h: usize, buf: Vec<u8>, jpeg_quality: u8) -> Result<(), String> {
    let res = match ext_of(path).as_str() {
        "jpg" | "jpeg" => {
            let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
            let mut wr = std::io::BufWriter::new(file);
            let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut wr, jpeg_quality.clamp(1, 100));
            use image::ImageEncoder;
            enc.write_image(&buf, w as u32, h as u32, image::ExtendedColorType::Rgb8)
        }
        _ => {
            let im: image::ImageBuffer<image::Rgb<u8>, Vec<u8>> = image::ImageBuffer::from_raw(w as u32, h as u32, buf).ok_or("bad buffer")?;
            im.save(path)
        }
    };
    res.map_err(|e| format!("Cannot save {}: {e}", basename(path)))
}

/// 8-bit RGB bytes (clamped to 0…1).
pub fn to_rgb8(img: &Img) -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::with_capacity(img.len() * 3);
    for p in &img.px {
        for c in p {
            let v = if c.is_nan() { 0.0 } else { c.clamp(0.0, 1.0) };
            buf.push((v * 255.0).round() as u8);
        }
    }
    buf
}

/// Colour image from a Bayer mosaic `m` (rows top first) with pattern `pat`
/// (e.g. "RGGB"). `half` makes one colour pixel per 2×2 cell; otherwise each
/// colour is interpolated bilinearly (3×3, centre weighted).
pub fn debayer(m: &crate::image::Gray, pat: &str, half: bool) -> Img {
    let (h, w) = (m.h, m.w);
    let pb = pat.as_bytes();
    let chan = |r: usize, c: usize| -> usize {
        match pb[2 * (r % 2) + (c % 2)] {
            b'R' => 0,
            b'G' => 1,
            _ => 2,
        }
    };
    if half {
        let (hh, ww) = (h / 2, w / 2);
        return Img::from_fn(hh, ww, |i, j| {
            let mut v = [0f32; 3];
            for r in 0..2 {
                for c in 0..2 {
                    v[chan(r, c)] += m.at(2 * i + r, 2 * j + c);
                }
            }
            [v[0], v[1] / 2.0, v[2]]
        });
    }
    let wts = [1f32, 2.0, 1.0];
    Img::from_fn(h, w, |i, j| {
        let mut acc = [0f32; 3];
        let mut cnt = [0f32; 3];
        let own = chan(i, j);
        for di in -1i64..=1 {
            for dj in -1i64..=1 {
                let (ii, jj) = (i as i64 + di, j as i64 + dj);
                if ii < 0 || jj < 0 || ii >= h as i64 || jj >= w as i64 {
                    continue;
                }
                let ch = chan(ii as usize, jj as usize);
                let wgt = wts[(di + 1) as usize] * wts[(dj + 1) as usize];
                acc[ch] += wgt * m.at(ii as usize, jj as usize);
                cnt[ch] += wgt;
            }
        }
        let val = |ch: usize| if ch == own { m.at(i, j) } else { acc[ch] / cnt[ch].max(1e-6) };
        [val(0), val(1), val(2)]
    })
}

/// The FITS keywords of a FITS or XISF file (header only); empty for other files or on errors.
pub fn keywords(path: &str) -> std::collections::HashMap<String, String> {
    match ext_of(path).as_str() {
        "fits" | "fit" | "fts" => fits::keywords(path).unwrap_or_default(),
        "xisf" => xisf::keywords(path).unwrap_or_default(),
        _ => Default::default(),
    }
}

/// The filter a frame was taken through: the FILTER keyword, else a filter
/// name in the file name ("…_OIII_…").
pub fn filter_of(path: &str) -> Option<crate::stacker::channels::Filter> {
    use crate::stacker::channels::Filter;
    keywords(path).get("FILTER").and_then(|f| Filter::parse_loose(f)).or_else(|| Filter::in_name(&basename(path)))
}

/// The FILTER keyword as the header writes it (also when it names no known
/// filter, e.g. a filter wheel's position "1"); None without one.
pub fn filter_text(path: &str) -> Option<String> {
    keywords(path).get("FILTER").map(|f| f.trim().to_string()).filter(|f| !f.is_empty())
}

/// What kind of frame a file is (light, dark, flat, bias, flat-dark).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameKind {
    Light,
    Dark,
    Flat,
    Bias,
    FlatDark,
}

/// The kind of a frame: the IMAGETYP keyword ("Light Frame", "Master Flat" …),
/// else words in the file name ("masterDark_…", "flat_001"); None when unknown.
pub fn frame_kind(path: &str) -> Option<FrameKind> {
    let read = |s: &str| -> Option<FrameKind> {
        let s: String = s.to_lowercase().chars().filter(|c| c.is_ascii_alphabetic()).collect();
        Some(if (s.contains("flat") && s.contains("dark")) || s.contains("darkflat") {
            FrameKind::FlatDark
        } else if s.contains("dark") {
            FrameKind::Dark
        } else if s.contains("flat") {
            FrameKind::Flat
        } else if s.contains("bias") || s.contains("offset") {
            FrameKind::Bias
        } else {
            return None;
        })
    };
    if let Some(t) = keywords(path).get("IMAGETYP") {
        let l = t.to_lowercase();
        return read(&l).or(if l.contains("light") || l.contains("object") || l.contains("science") { Some(FrameKind::Light) } else { None });
    }
    read(&basename(path))
}

/// True when every pixel has three equal channels (saved as one plane in FITS / XISF).
pub fn is_grey(img: &Img) -> bool {
    use rayon::prelude::*;
    img.px.par_iter().all(|p| p[0] == p[1] && p[1] == p[2])
}

/// Exposure time of a frame in seconds: EXPTIME / EXPOSURE, else a time in the
/// file name ("…_300.00s_…", "EXPOSURE-120.00s").
pub fn exposure_of(path: &str) -> Option<f64> {
    let k = keywords(path);
    if let Some(v) = k.get("EXPTIME").or_else(|| k.get("EXPOSURE")).and_then(|v| v.parse::<f64>().ok()) {
        return Some(v);
    }
    let name = basename(path);
    let b = name.as_bytes();
    // A number right before an "s" that ends a word.
    for (i, _) in name.match_indices('s') {
        if i + 1 < b.len() && b[i + 1].is_ascii_alphanumeric() {
            continue;
        }
        let start = name[..i].rfind(|c: char| !(c.is_ascii_digit() || c == '.')).map(|j| j + 1).unwrap_or(0);
        if start < i {
            if let Ok(v) = name[start..i].parse::<f64>() {
                return Some(v);
            }
        }
    }
    None
}
