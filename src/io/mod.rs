//! Loading and saving images: JPEG, PNG, TIFF, BMP (the `image` crate), camera
//! RAW (`raw`), FITS (`fits`) and XISF (`xisf`).

pub mod fits;
pub mod meta;
pub mod raw;
pub mod xisf;

use crate::image::{Img, Rgb};
use std::path::Path;

pub use meta::{Exif, Icc, Meta, Profile};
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
}

impl Default for LoadOptions {
    fn default() -> Self {
        Self { decoder: RawDecoder::Auto, half: false, linear: false, wb: WhiteBalance::Camera, quality: None, orient: true }
    }
}

/// Load RAW, FITS, XISF, JPEG, PNG, TIFF or BMP into an RGB float image (0…1 nominal).
pub fn load_any(path: &str, opt: &LoadOptions) -> Result<Img, String> {
    let e = ext_of(path);
    let e = e.as_str();
    if FITS_EXTS.contains(&e) {
        return fits::read_fits(path, opt.half);
    }
    if XISF_EXTS.contains(&e) {
        return xisf::read_xisf(path, opt.half);
    }
    if RAW_EXTS.contains(&e) {
        return raw::load_raw(path, opt);
    }
    load_plain_oriented(path, opt.orient)
}

/// JPEG, PNG, TIFF, BMP through the `image` crate (8 or 16 bit → 0…1), turned
/// upright by the EXIF orientation tag (phones and cameras store portrait
/// photos sideways with a tag saying so).
pub fn load_plain(path: &str) -> Result<Img, String> {
    load_plain_oriented(path, true)
}

/// As `load_plain`; `orient` false keeps the image as stored (stacking).
pub fn load_plain_oriented(path: &str, orient: bool) -> Result<Img, String> {
    use image::ImageDecoder;
    let err = |e: image::ImageError| format!("{}: {e}", basename(path));
    let mut reader = image::ImageReader::open(path).map_err(|e| format!("{}: {e}", basename(path)))?;
    reader.no_limits();
    let reader = reader.with_guessed_format().map_err(|e| format!("{}: {e}", basename(path)))?;
    let mut dec = reader.into_decoder().map_err(err)?;
    let o = if orient { dec.orientation().unwrap_or(image::metadata::Orientation::NoTransforms) } else { image::metadata::Orientation::NoTransforms };
    let mut dyn_img = image::DynamicImage::from_decoder(dec).map_err(err)?;
    dyn_img.apply_orientation(o);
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

/// As `save_panorama`, with the JPEG quality (1…100). TIFF, PNG and JPEG are
/// tagged as sRGB.
pub fn save_image(path: &str, img: &Img, jpeg_quality: u8) -> Result<(), String> {
    save_image_with(path, img, jpeg_quality, &Meta::srgb())
}

/// As `save_image`, with the colour profile and EXIF data to embed (TIFF,
/// PNG, JPEG; FITS and XISF carry their own keywords).
pub fn save_image_with(path: &str, img: &Img, jpeg_quality: u8, meta: &Meta) -> Result<(), String> {
    if is_fits(path) {
        return fits::write_fits(path, img);
    }
    if is_xisf(path) {
        return xisf::write_xisf(path, img);
    }
    let e = ext_of(path);
    let (w, h) = (img.w, img.h);
    match e.as_str() {
        "tif" | "tiff" | "png" => save_rgb16_with(path, w, h, to_rgb16(img), meta),
        _ => save_rgb8_with(path, w, h, to_rgb8(img), jpeg_quality, meta),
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
    save_rgb16_with(path, w, h, buf, &Meta::srgb())
}

/// As `save_rgb16`, embedding the colour profile and EXIF data.
pub fn save_rgb16_with(path: &str, w: usize, h: usize, buf: Vec<u16>, meta: &Meta) -> Result<(), String> {
    let err = |e: String| format!("Cannot save {}: {e}", basename(path));
    if ext_of(path) == "png" {
        return save_png16(path, w, h, &buf, meta).map_err(err);
    }
    let im: image::ImageBuffer<image::Rgb<u16>, Vec<u16>> = image::ImageBuffer::from_raw(w as u32, h as u32, buf).ok_or("bad buffer")?;
    im.save(path).map_err(|e| err(e.to_string()))?;
    if matches!(ext_of(path).as_str(), "tif" | "tiff") {
        meta::patch_tiff(path, w, h, meta.profile.as_ref(), meta.exif.as_ref()).map_err(err)?;
    }
    Ok(())
}

/// A 16-bit RGB PNG, written row by row in PNG's big-endian order: no second
/// copy of the image in memory (the image crate's encoder makes one).
fn save_png16(path: &str, w: usize, h: usize, buf: &[u16], meta: &Meta) -> Result<(), String> {
    use std::io::Write;
    if w == 0 || buf.len() != w * h * 3 {
        return Err("bad buffer".into());
    }
    let mut info = png::Info::with_size(w as u32, h as u32);
    info.color_type = png::ColorType::Rgb;
    info.bit_depth = png::BitDepth::Sixteen;
    info.icc_profile = meta.profile.as_ref().map(|p| p.bytes().into());
    info.exif_metadata = meta.exif.as_ref().map(|x| x.block(w, h, meta.profile.as_ref()).into());
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::with_info(std::io::BufWriter::new(file), info).map_err(|e| e.to_string())?;
    enc.set_compression(png::Compression::Balanced);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    let mut s = wr.stream_writer().map_err(|e| e.to_string())?;
    let mut row = vec![0u8; w * 6];
    for r in buf.chunks_exact(w * 3) {
        for (o, v) in row.chunks_exact_mut(2).zip(r) {
            o.copy_from_slice(&v.to_be_bytes());
        }
        s.write_all(&row).map_err(|e| e.to_string())?;
    }
    s.finish().map_err(|e| e.to_string())?;
    wr.finish().map_err(|e| e.to_string())
}

/// Give an encoder the colour profile and EXIF block (JPEG, PNG).
fn add_meta(enc: &mut impl image::ImageEncoder, w: usize, h: usize, meta: &Meta) {
    if let Some(p) = &meta.profile {
        let _ = enc.set_icc_profile(p.bytes());
    }
    if let Some(x) = &meta.exif {
        let block = x.block(w, h, meta.profile.as_ref());
        // A JPEG segment holds at most 64 KB: rather no camera data than no file.
        if block.len() <= 60_000 {
            let _ = enc.set_exif_metadata(block);
        }
    }
}

/// Save 8-bit RGB bytes (`w × h`, row by row) as JPEG (with the quality, 1…100), BMP, or another 8-bit type.
pub fn save_rgb8(path: &str, w: usize, h: usize, buf: Vec<u8>, jpeg_quality: u8) -> Result<(), String> {
    save_rgb8_with(path, w, h, buf, jpeg_quality, &Meta::srgb())
}

/// As `save_rgb8`, embedding the colour profile and EXIF data (JPEG, PNG, TIFF).
pub fn save_rgb8_with(path: &str, w: usize, h: usize, buf: Vec<u8>, jpeg_quality: u8, meta: &Meta) -> Result<(), String> {
    use image::ImageEncoder;
    let res = match ext_of(path).as_str() {
        "jpg" | "jpeg" => {
            let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
            let mut wr = std::io::BufWriter::new(file);
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut wr, jpeg_quality.clamp(1, 100));
            add_meta(&mut enc, w, h, meta);
            enc.write_image(&buf, w as u32, h as u32, image::ExtendedColorType::Rgb8)
        }
        "png" => {
            let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
            let mut enc = image::codecs::png::PngEncoder::new(std::io::BufWriter::new(file));
            add_meta(&mut enc, w, h, meta);
            enc.write_image(&buf, w as u32, h as u32, image::ExtendedColorType::Rgb8)
        }
        _ => {
            let im: image::ImageBuffer<image::Rgb<u8>, Vec<u8>> = image::ImageBuffer::from_raw(w as u32, h as u32, buf).ok_or("bad buffer")?;
            im.save(path).and_then(|_| {
                if matches!(ext_of(path).as_str(), "tif" | "tiff") {
                    meta::patch_tiff(path, w, h, meta.profile.as_ref(), meta.exif.as_ref()).map_err(|e| image::ImageError::IoError(std::io::Error::other(e)))?;
                }
                Ok(())
            })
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A JPEG as phones write portrait photos: stored sideways, with an EXIF
    /// orientation tag (6: turn 90° clockwise to view). Loaded upright.
    #[test]
    fn jpeg_turned_upright_by_its_exif_tag() {
        let dir = tempfile::tempdir().unwrap();
        // Stored 60 × 40 (landscape), bright on the left: upright it is 40 × 60, bright at the top.
        let img = Img::from_fn(40, 60, |_, x| if x < 10 { [1.0; 3] } else { [0.1; 3] });
        let plain = dir.path().join("plain.jpg").to_string_lossy().to_string();
        save_image(&plain, &img, 95).unwrap();
        let mut bytes = std::fs::read(&plain).unwrap();
        // APP1 Exif segment, big-endian TIFF with one entry: Orientation (0x0112) = 6.
        let mut tiff: Vec<u8> = b"MM\x00\x2a\x00\x00\x00\x08".to_vec();
        tiff.extend([0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0]);
        let mut seg = b"Exif\x00\x00".to_vec();
        seg.extend(tiff);
        let len = (seg.len() + 2) as u16;
        let mut app1 = vec![0xFF, 0xE1, (len >> 8) as u8, len as u8];
        app1.extend(seg);
        bytes.splice(2..2, app1);
        let tagged = dir.path().join("phone.jpg").to_string_lossy().to_string();
        std::fs::write(&tagged, &bytes).unwrap();
        let up = load_any(&tagged, &LoadOptions::default()).unwrap();
        assert_eq!((up.w, up.h), (40, 60), "turned upright");
        assert!(up.at(3, 20)[0] > 0.8 && up.at(55, 20)[0] < 0.3, "bright side at the top");
        // As stored, for stacking.
        let raw = load_any(&tagged, &LoadOptions { orient: false, ..Default::default() }).unwrap();
        assert_eq!((raw.w, raw.h), (60, 40));
        // Without a tag: as stored.
        assert_eq!(load_plain(&plain).unwrap().w, 60);
    }
}
