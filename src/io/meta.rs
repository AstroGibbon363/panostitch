//! What a saved image carries besides its pixels: the colour profile (ICC)
//! and the camera's EXIF data (camera, lens, exposure, date, GPS) of a source
//! photo.
//!
//! JPEG and PNG get both through the `image` crate's encoders (APP1 / APP2,
//! eXIf / iCCP). TIFF files are written by `image` first; their first IFD is
//! then extended by `patch_tiff` (the TIFF tags, the ICC profile, EXIF and GPS
//! sub-IFDs), appended at the end of the file.

use std::io::{Read, Seek, SeekFrom, Write};

// --------------------------------------------------------------------------
// Colour profiles
// --------------------------------------------------------------------------

/// The colour space of saved pixel values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// sRGB with its tone curve: images to view (stretched, finished).
    Srgb,
    /// sRGB primaries, no curve: linear data for further processing.
    LinearSrgb,
    /// Adobe RGB (1998), gamma 2.2.
    AdobeRgb,
    /// Adobe RGB primaries, no curve.
    LinearAdobeRgb,
}

impl Profile {
    pub fn name(self) -> &'static str {
        match self {
            Profile::Srgb => "sRGB",
            Profile::LinearSrgb => "Linear sRGB",
            Profile::AdobeRgb => "Adobe RGB (1998) compatible",
            Profile::LinearAdobeRgb => "Linear Adobe RGB (1998) compatible",
        }
    }

    /// The ICC profile (version 2.1, a matrix / tone-curve display profile).
    pub fn icc(self) -> Vec<u8> {
        let adobe = matches!(self, Profile::AdobeRgb | Profile::LinearAdobeRgb);
        let green = if adobe { (0.21, 0.71) } else { (0.30, 0.60) };
        let cols = colorants_d50([(0.64, 0.33), green, (0.15, 0.06)]);
        let curve: Vec<u16> = match self {
            Profile::Srgb => (0..1024)
                .map(|i| {
                    // A tone curve maps the stored value to linear light (the sRGB decoding).
                    let v = i as f64 / 1023.0;
                    let l = if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
                    (l * 65535.0 + 0.5) as u16
                })
                .collect(),
            // A single entry is a gamma (u8Fixed8): 563/256 for Adobe RGB, 1.0 for linear.
            Profile::AdobeRgb => vec![0x0233],
            Profile::LinearSrgb | Profile::LinearAdobeRgb => vec![0x0100],
        };
        let mut curv = b"curv\0\0\0\0".to_vec();
        curv.extend((curve.len() as u32).to_be_bytes());
        curve.iter().for_each(|v| curv.extend(v.to_be_bytes()));
        let xyz = |v: [f64; 3]| {
            let mut t = b"XYZ \0\0\0\0".to_vec();
            v.iter().for_each(|&c| t.extend(s15(c)));
            t
        };
        let mut desc = b"desc\0\0\0\0".to_vec();
        let name = self.name().as_bytes();
        desc.extend((name.len() as u32 + 1).to_be_bytes());
        desc.extend(name);
        desc.push(0);
        desc.extend([0u8; 4 + 4 + 2 + 1 + 67]); // no Unicode, no ScriptCode text
        let mut cprt = b"text\0\0\0\0".to_vec();
        cprt.extend(b"No copyright, use freely\0");
        let tags: [(&[u8; 4], Vec<u8>); 6] = [
            (b"desc", desc),
            (b"cprt", cprt),
            (b"wtpt", xyz(D50)),
            (b"rXYZ", xyz(cols[0])),
            (b"gXYZ", xyz(cols[1])),
            (b"bXYZ", xyz(cols[2])),
        ];
        // The three tone curves share one copy.
        let n = tags.len() + 3;
        let mut table = Vec::new();
        let mut data = Vec::new();
        let start = 128 + 4 + 12 * n;
        let put = |sig: &[u8; 4], d: &[u8], table: &mut Vec<u8>, data: &mut Vec<u8>| -> u32 {
            let off = (start + data.len()) as u32;
            table.extend(sig);
            table.extend(off.to_be_bytes());
            table.extend((d.len() as u32).to_be_bytes());
            data.extend(d);
            while !data.len().is_multiple_of(4) {
                data.push(0);
            }
            off
        };
        for (sig, d) in &tags {
            put(sig, d, &mut table, &mut data);
        }
        let off = put(b"rTRC", &curv, &mut table, &mut data);
        for sig in [b"gTRC", b"bTRC"] {
            table.extend(sig);
            table.extend(off.to_be_bytes());
            table.extend((curv.len() as u32).to_be_bytes());
        }
        let size = (start + data.len()) as u32;
        let mut p = Vec::with_capacity(size as usize);
        p.extend(size.to_be_bytes());
        p.extend([0u8; 4]); // preferred CMM
        p.extend([2, 0x10, 0, 0]); // version 2.1
        p.extend(b"mntrRGB XYZ ");
        p.extend([0x07, 0xEA, 0, 12, 0, 11, 0, 0, 0, 0, 0, 0]); // 2026-12-11
        p.extend(b"acsp");
        p.extend([0u8; 4 + 4 + 4 + 4 + 8 + 4]); // platform, flags, maker, model, attributes, intent
        D50.iter().for_each(|&c| p.extend(s15(c)));
        p.extend([0u8; 4 + 16 + 28]); // creator, ID, reserved
        p.extend((n as u32).to_be_bytes());
        p.extend(table);
        p.extend(data);
        debug_assert_eq!(p.len(), size as usize);
        p
    }
}

impl Profile {
    pub fn is_linear(self) -> bool {
        matches!(self, Profile::LinearSrgb | Profile::LinearAdobeRgb)
    }

    /// The same primaries with the tone curve: what a stretch makes of linear data.
    pub fn curved(self) -> Profile {
        match self {
            Profile::LinearSrgb => Profile::Srgb,
            Profile::LinearAdobeRgb => Profile::AdobeRgb,
            p => p,
        }
    }

    /// Which of these an embedded profile is, by its description: PanoStitch's
    /// own, and the usual sRGB and Adobe RGB profiles of cameras and editors.
    pub fn recognise(icc: &[u8]) -> Option<Profile> {
        let d = icc_description(icc)?;
        let linear = d.to_ascii_lowercase().contains("linear");
        if d.contains("Adobe RGB (1998)") {
            Some(if linear { Profile::LinearAdobeRgb } else { Profile::AdobeRgb })
        } else if d.starts_with("sRGB") || d.contains("IEC61966-2") || d == Profile::LinearSrgb.name() {
            Some(if linear { Profile::LinearSrgb } else { Profile::Srgb })
        } else {
            None
        }
    }
}

/// The description of an ICC profile: its `desc` tag (ASCII in version 2,
/// UTF-16 in version 4).
fn icc_description(icc: &[u8]) -> Option<String> {
    let be32 = |o: usize| icc.get(o..o + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()) as usize);
    let n = be32(128)?.min(1000);
    for t in 0..n {
        let e = 132 + 12 * t;
        if icc.get(e..e + 4)? != b"desc" {
            continue;
        }
        let (off, len) = (be32(e + 4)?, be32(e + 8)?);
        let tag = icc.get(off..off.checked_add(len)?)?;
        return match tag.get(..4)? {
            b"desc" => {
                let n = u32::from_be_bytes(tag.get(8..12)?.try_into().unwrap()) as usize;
                let s = tag.get(12..12 + n.min(tag.len().saturating_sub(12)))?;
                Some(String::from_utf8_lossy(s).trim_end_matches('\0').trim().to_string())
            }
            b"mluc" => {
                // The first record: language, country, length, offset (from the tag's start).
                let len = u32::from_be_bytes(tag.get(20..24)?.try_into().unwrap()) as usize;
                let at = u32::from_be_bytes(tag.get(24..28)?.try_into().unwrap()) as usize;
                let u: Vec<u16> = tag.get(at..at.checked_add(len)?)?.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                Some(String::from_utf16_lossy(&u).trim_end_matches('\0').trim().to_string())
            }
            _ => None,
        };
    }
    None
}

/// A colour profile to embed: one of PanoStitch's, or another one taken over
/// from a source file as it is (Display P3 of phones, a wide-gamut space).
#[derive(Clone, Debug, PartialEq)]
pub enum Icc {
    Own(Profile),
    Copied(Vec<u8>),
}

impl Icc {
    /// The colour space of an image file's pixel values as loaded: the profile
    /// it carries; sRGB when it has none, and for camera RAW files (decoded to
    /// sRGB). FITS and XISF data are the caller's business (linear).
    pub fn read(path: &str) -> Icc {
        match read_icc(path) {
            Some(b) => match Profile::recognise(&b) {
                Some(p) => Icc::Own(p),
                None => Icc::Copied(b),
            },
            None => Icc::Own(Profile::Srgb),
        }
    }

    /// The profile of the same pixels after a stretch (linear data made viewable).
    pub fn stretched(self) -> Icc {
        match self {
            Icc::Own(p) => Icc::Own(p.curved()),
            c => c,
        }
    }

    pub fn bytes(&self) -> Vec<u8> {
        match self {
            Icc::Own(p) => p.icc(),
            Icc::Copied(b) => b.clone(),
        }
    }

    /// The name shown to the user.
    pub fn name(&self) -> String {
        match self {
            Icc::Own(p) => p.name().to_string(),
            Icc::Copied(b) => icc_description(b).filter(|d| !d.is_empty()).unwrap_or_else(|| "ICC".into()),
        }
    }
}

/// The ICC profile embedded in a TIFF, PNG or JPEG file (an RGB one only).
pub fn read_icc(path: &str) -> Option<Vec<u8>> {
    if super::is_raw(path) {
        return None;
    }
    let read = || -> Option<Vec<u8>> {
        match super::ext_of(path).as_str() {
            "tif" | "tiff" => tiff_icc(path),
            "png" => {
                use image::ImageDecoder;
                let f = std::io::BufReader::new(std::fs::File::open(path).ok()?);
                image::codecs::png::PngDecoder::new(f).ok()?.icc_profile().ok().flatten()
            }
            "jpg" | "jpeg" => jpeg_icc(path),
            _ => None,
        }
    };
    // A profile for RGB data (not a greyscale or CMYK one), whole.
    std::panic::catch_unwind(read).ok().flatten().filter(|b| b.len() >= 132 && b.get(16..20) == Some(b"RGB ") && b.get(36..40) == Some(b"acsp") && u32::from_be_bytes(b[0..4].try_into().unwrap()) as usize <= b.len())
}

/// Embedded profiles larger than this are ignored (display profiles are a few KB).
const ICC_MAX: usize = 4 << 20;

/// The ICC profile of a TIFF file (its first directory's tag 34675).
fn tiff_icc(path: &str) -> Option<Vec<u8>> {
    let mut f = std::fs::File::open(path).ok()?;
    let mut at = |off: u64, len: usize| -> Option<Vec<u8>> {
        let mut buf = vec![0; len];
        f.seek(SeekFrom::Start(off)).ok()?;
        f.read_exact(&mut buf).ok()?;
        Some(buf)
    };
    let h = at(0, 8)?;
    let be = match &h[..4] {
        b"II*\0" => false,
        b"MM\0*" => true,
        _ => return None,
    };
    let u16_ = |b: &[u8]| if be { u16::from_be_bytes([b[0], b[1]]) } else { u16::from_le_bytes([b[0], b[1]]) };
    let u32_ = |b: &[u8]| if be { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) } else { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) };
    let off = u32_(&h[4..8]) as u64;
    let n = u16_(&at(off, 2)?) as usize;
    let raw = at(off + 2, 12 * n.min(1000))?;
    let e = raw.chunks_exact(12).find(|e| u16_(&e[0..2]) == ICC_TAG && matches!(u16_(&e[2..4]), 1 | 7))?;
    let len = u32_(&e[4..8]) as usize;
    if !(132..=ICC_MAX).contains(&len) {
        return None;
    }
    at(u32_(&e[8..12]) as u64, len)
}

/// The ICC profile of a JPEG file (its APP2 "ICC_PROFILE" segments, in order).
fn jpeg_icc(path: &str) -> Option<Vec<u8>> {
    let mut f = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    let mut head = [0u8; 2];
    f.read_exact(&mut head).ok()?;
    if head != [0xFF, 0xD8] {
        return None;
    }
    let mut parts: Vec<(u8, Vec<u8>)> = Vec::new();
    for _ in 0..256 {
        let mut m = [0u8; 4];
        if f.read_exact(&mut m).is_err() || m[0] != 0xFF || matches!(m[1], 0xDA | 0xD9) {
            break; // the image data starts: no more profile segments
        }
        let len = u16::from_be_bytes([m[2], m[3]]) as usize;
        if len < 2 {
            break;
        }
        if m[1] == 0xE2 {
            let mut seg = vec![0; len - 2];
            f.read_exact(&mut seg).ok()?;
            if let Some(rest) = seg.strip_prefix(b"ICC_PROFILE\0") {
                if rest.len() > 2 && parts.iter().map(|p| p.1.len()).sum::<usize>() < ICC_MAX {
                    parts.push((rest[0], rest[2..].to_vec()));
                }
            }
        } else {
            f.seek_relative(len as i64 - 2).ok()?;
        }
    }
    if parts.is_empty() {
        return None;
    }
    parts.sort_by_key(|p| p.0);
    Some(parts.into_iter().flat_map(|p| p.1).collect())
}

/// The ICC profile connection space's white (D50).
const D50: [f64; 3] = [0.9642, 1.0, 0.8249];

fn s15(v: f64) -> [u8; 4] {
    ((v * 65536.0).round() as i32).to_be_bytes()
}

/// XYZ of the red, green and blue primaries (chromaticities given, white
/// D65), adapted to D50 (Bradford), as ICC profiles store them.
fn colorants_d50(xy: [(f64, f64); 3]) -> [[f64; 3]; 3] {
    use nalgebra::{Matrix3, Vector3};
    let to_xyz = |(x, y): (f64, f64)| Vector3::new(x / y, 1.0, (1.0 - x - y) / y);
    let d65 = to_xyz((0.3127, 0.3290));
    let p = Matrix3::from_columns(&xy.map(to_xyz));
    let s = p.try_inverse().expect("primaries") * d65;
    let m = Matrix3::from_columns(&[p.column(0) * s[0], p.column(1) * s[1], p.column(2) * s[2]]);
    let b = Matrix3::new(0.8951, 0.2664, -0.1614, -0.7502, 1.7135, 0.0367, 0.0389, -0.0685, 1.0296);
    let (cs, cd) = (b * d65, b * Vector3::from(D50));
    let a = b.try_inverse().expect("Bradford") * Matrix3::from_diagonal(&Vector3::new(cd[0] / cs[0], cd[1] / cs[1], cd[2] / cs[2])) * b;
    let am = a * m;
    [0, 1, 2].map(|k| [am[(0, k)], am[(1, k)], am[(2, k)]])
}

// --------------------------------------------------------------------------
// EXIF
// --------------------------------------------------------------------------

/// One TIFF / EXIF field, its value little-endian.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub tag: u16,
    pub typ: u16,
    pub count: u32,
    pub data: Vec<u8>,
}

const BYTE: u16 = 1;
const ASCII: u16 = 2;
const SHORT: u16 = 3;
const LONG: u16 = 4;
const RATIONAL: u16 = 5;
const UNDEFINED: u16 = 7;
const SRATIONAL: u16 = 10;

impl Entry {
    fn new(tag: u16, typ: u16, count: u32, data: Vec<u8>) -> Self {
        Self { tag, typ, count, data }
    }
    pub fn ascii(tag: u16, s: &str) -> Self {
        let mut d: Vec<u8> = s.bytes().filter(|&b| b != 0).collect();
        d.push(0);
        Self::new(tag, ASCII, d.len() as u32, d)
    }
    pub fn short(tag: u16, v: u16) -> Self {
        Self::new(tag, SHORT, 1, v.to_le_bytes().to_vec())
    }
    pub fn long(tag: u16, v: u32) -> Self {
        Self::new(tag, LONG, 1, v.to_le_bytes().to_vec())
    }
    fn rationals(tag: u16, signed: bool, v: &[(i64, i64)]) -> Self {
        let mut d = Vec::new();
        for &(n, q) in v {
            d.extend((n as u32).to_le_bytes());
            d.extend((q as u32).to_le_bytes());
        }
        Self::new(tag, if signed { SRATIONAL } else { RATIONAL }, v.len() as u32, d)
    }
    /// The text of an ASCII field (up to its first NUL).
    pub fn text(&self) -> Option<String> {
        (self.typ == ASCII).then(|| String::from_utf8_lossy(self.data.split(|&b| b == 0).next().unwrap_or(&[])).trim().to_string())
    }
    /// A SHORT or LONG field's first value.
    pub fn uint(&self) -> Option<u32> {
        match self.typ {
            SHORT if self.data.len() >= 2 => Some(u16::from_le_bytes([self.data[0], self.data[1]]) as u32),
            LONG if self.data.len() >= 4 => Some(u32::from_le_bytes(self.data[..4].try_into().ok()?)),
            _ => None,
        }
    }
    /// A RATIONAL field's first value.
    pub fn ratio(&self) -> Option<f64> {
        if self.typ != RATIONAL || self.data.len() < 8 {
            return None;
        }
        let n = u32::from_le_bytes(self.data[..4].try_into().ok()?);
        let d = u32::from_le_bytes(self.data[4..8].try_into().ok()?);
        (d != 0).then(|| n as f64 / d as f64)
    }
}

/// Size in bytes of one value of a TIFF field type, and the size of the
/// parts whose byte order is swapped.
fn type_size(typ: u16) -> Option<(usize, usize)> {
    Some(match typ {
        1 | 2 | 6 | 7 => (1, 1),
        3 | 8 => (2, 2),
        4 | 9 | 11 | 13 => (4, 4),
        5 | 10 => (8, 4),
        12 => (8, 8),
        _ => return None,
    })
}

/// IFD0 fields kept from a source photo.
const KEEP_IFD0: &[u16] = &[
    0x010E, // ImageDescription
    0x010F, // Make
    0x0110, // Model
    0x013B, // Artist
    0x8298, // Copyright
];

/// EXIF fields kept: how the photo was taken (not how it was stored).
const KEEP_EXIF: &[u16] = &[
    0x829A, // ExposureTime
    0x829D, // FNumber
    0x8822, // ExposureProgram
    0x8827, // ISO
    0x8830, // SensitivityType
    0x8832, // RecommendedExposureIndex
    0x9003, // DateTimeOriginal
    0x9004, // DateTimeDigitized
    0x9010, // OffsetTime
    0x9011, // OffsetTimeOriginal
    0x9012, // OffsetTimeDigitized
    0x9201, // ShutterSpeedValue
    0x9202, // ApertureValue
    0x9204, // ExposureBiasValue
    0x9205, // MaxApertureValue
    0x9206, // SubjectDistance
    0x9207, // MeteringMode
    0x9208, // LightSource
    0x9209, // Flash
    0x920A, // FocalLength
    0x9291, // SubSecTimeOriginal
    0x9292, // SubSecTimeDigitized
    0xA402, // ExposureMode
    0xA403, // WhiteBalance
    0xA405, // FocalLengthIn35mmFilm
    0xA406, // SceneCaptureType
    0xA430, // CameraOwnerName
    0xA431, // BodySerialNumber
    0xA432, // LensSpecification
    0xA433, // LensMake
    0xA434, // LensModel
    0xA435, // LensSerialNumber
];

const EXIF_IFD: u16 = 0x8769;
const GPS_IFD: u16 = 0x8825;
const ORIENTATION: u16 = 0x0112;
const SOFTWARE: u16 = 0x0131;
const ICC_TAG: u16 = 34675;

/// The EXIF data of a source photo that still applies to a picture made from it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Exif {
    pub ifd0: Vec<Entry>,
    pub exif: Vec<Entry>,
    pub gps: Vec<Entry>,
}

impl Exif {
    pub fn is_empty(&self) -> bool {
        self.ifd0.is_empty() && self.exif.is_empty() && self.gps.is_empty()
    }
    /// A field by its tag, in any of the three lists.
    pub fn get(&self, tag: u16) -> Option<&Entry> {
        self.ifd0.iter().chain(&self.exif).chain(&self.gps).find(|e| e.tag == tag)
    }

    /// Fields read from a TIFF structure (an EXIF block, or a TIFF-based file:
    /// TIFF, NEF, CR2, ARW, DNG, ORF, RW2, PEF…). `at(offset, length)` reads bytes.
    fn parse(at: &mut dyn FnMut(u64, usize) -> Option<Vec<u8>>) -> Option<Exif> {
        let h = at(0, 8)?;
        let be = match &h[..2] {
            b"II" => false,
            b"MM" => true,
            _ => return None,
        };
        let u16_ = |b: &[u8]| if be { u16::from_be_bytes([b[0], b[1]]) } else { u16::from_le_bytes([b[0], b[1]]) };
        let u32_ = |b: &[u8]| if be { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) } else { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) };
        // 42: TIFF; 0x4F52, 0x5352: Olympus; 0x55: Panasonic.
        if !matches!(u16_(&h[2..4]), 42 | 0x4F52 | 0x5352 | 0x55) {
            return None;
        }
        let mut read_ifd = |off: u32| -> Vec<Entry> {
            let mut out = Vec::new();
            let Some(n) = at(off as u64, 2).map(|b| u16_(&b) as usize) else { return out };
            let Some(raw) = at(off as u64 + 2, 12 * n.min(1000)) else { return out };
            for e in raw.chunks_exact(12) {
                let (tag, typ, count) = (u16_(&e[0..2]), u16_(&e[2..4]), u32_(&e[4..8]));
                let Some((size, part)) = type_size(typ) else { continue };
                let len = size * count as usize;
                if count == 0 || len > 1 << 16 {
                    continue;
                }
                let data = if len <= 4 { Some(e[8..8 + len].to_vec()) } else { at(u32_(&e[8..12]) as u64, len) };
                let Some(mut data) = data else { continue };
                if be && part > 1 {
                    data.chunks_exact_mut(part).for_each(|c| c.reverse());
                }
                let e = Entry::new(tag, if typ == 13 { LONG } else { typ }, count, data);
                // Text as it reads: cameras pad some fields with NULs or spaces (Nikon's lens model).
                out.push(match e.text() {
                    Some(t) => Entry::ascii(tag, &t),
                    None => e,
                });
            }
            out
        };
        let ifd0 = read_ifd(u32_(&h[4..8]));
        let sub = |es: &[Entry], tag: u16| es.iter().find(|e| e.tag == tag).and_then(|e| e.uint());
        let exif = sub(&ifd0, EXIF_IFD).map(&mut read_ifd).unwrap_or_default();
        let gps = sub(&ifd0, GPS_IFD).map(&mut read_ifd).unwrap_or_default();
        let mut x = Exif::default();
        // EXIF fields first (some DNG files keep them in IFD0 too).
        let blank = |e: &Entry| e.text().is_some_and(|t| t.is_empty());
        let (ifd0, exif): (Vec<Entry>, Vec<Entry>) = (ifd0.into_iter().filter(|e| !blank(e)).collect(), exif.into_iter().filter(|e| !blank(e)).collect());
        for e in exif.iter().chain(&ifd0) {
            if KEEP_EXIF.contains(&e.tag) && x.exif.iter().all(|k| k.tag != e.tag) {
                x.exif.push(e.clone());
            }
        }
        x.ifd0 = ifd0.into_iter().filter(|e| KEEP_IFD0.contains(&e.tag)).collect();
        x.gps = gps.into_iter().filter(|e| e.tag <= 0x1F).collect();
        // Many cameras write the GPS directory's version without a position.
        if x.gps.iter().all(|e| e.tag != 0x0002) {
            x.gps.clear();
        }
        Some(x)
    }

    /// From an EXIF block (a TIFF structure in memory, as in a JPEG's APP1).
    pub fn from_block(b: &[u8]) -> Option<Exif> {
        let b = b.strip_prefix(b"Exif\0\0").unwrap_or(b);
        Self::parse(&mut |off, len| b.get(off as usize..off as usize + len).map(|s| s.to_vec())).filter(|x| !x.is_empty())
    }

    /// From a TIFF-based file, reading only its directories.
    fn from_tiff_file(path: &str) -> Option<Exif> {
        let mut f = std::fs::File::open(path).ok()?;
        Self::parse(&mut |off, len| {
            let mut buf = vec![0; len];
            f.seek(SeekFrom::Start(off)).ok()?;
            f.read_exact(&mut buf).ok()?;
            Some(buf)
        })
        .filter(|x| !x.is_empty())
    }

    /// The EXIF block of a JPEG file (its APP1 segment).
    fn from_jpeg_file(path: &str) -> Option<Exif> {
        let mut f = std::fs::File::open(path).ok()?;
        let mut head = [0u8; 2];
        f.read_exact(&mut head).ok()?;
        if head != [0xFF, 0xD8] {
            return None;
        }
        for _ in 0..64 {
            let mut m = [0u8; 4];
            f.read_exact(&mut m).ok()?;
            if m[0] != 0xFF || matches!(m[1], 0xDA | 0xD9) {
                return None; // the image data starts: no EXIF before it
            }
            let len = u16::from_be_bytes([m[2], m[3]]) as usize;
            if len < 2 {
                return None;
            }
            if m[1] == 0xE1 {
                let mut seg = vec![0; len - 2];
                f.read_exact(&mut seg).ok()?;
                if seg.starts_with(b"Exif\0\0") {
                    return Self::from_block(&seg);
                }
            } else {
                f.seek(SeekFrom::Current(len as i64 - 2)).ok()?;
            }
        }
        None
    }

    /// From a camera RAW file, as rawler reads it (every RAW format it knows).
    fn from_raw(path: &str) -> Option<Exif> {
        let read = || -> Option<Exif> {
            let src = rawler::rawsource::RawSource::new(std::path::Path::new(path)).ok()?;
            let dec = rawler::get_decoder(&src).ok()?;
            let m = dec.raw_metadata(&src, &rawler::decoders::RawDecodeParams { image_index: 0 }).ok()?;
            let e = &m.exif;
            let mut x = Exif::default();
            let ascii = |l: &mut Vec<Entry>, tag, s: Option<&str>| {
                if let Some(s) = s.map(str::trim).filter(|s| !s.is_empty()) {
                    l.push(Entry::ascii(tag, s));
                }
            };
            ascii(&mut x.ifd0, 0x010F, Some(&m.make));
            ascii(&mut x.ifd0, 0x0110, Some(&m.model));
            ascii(&mut x.ifd0, 0x013B, e.artist.as_deref());
            ascii(&mut x.ifd0, 0x8298, e.copyright.as_deref());
            let l = &mut x.exif;
            macro_rules! r {
                ($tag:expr, $v:expr, $signed:expr) => {
                    if let Some(v) = $v {
                        l.push(Entry::rationals($tag, $signed, &[(v.n as i64, v.d as i64)]));
                    }
                };
            }
            macro_rules! s {
                ($tag:expr, $v:expr) => {
                    if let Some(v) = $v {
                        l.push(Entry::short($tag, v));
                    }
                };
            }
            r!(0x829A, e.exposure_time, false);
            r!(0x829D, e.fnumber, false);
            s!(0x8822, e.exposure_program);
            s!(0x8827, e.iso_speed_ratings.or(e.iso_speed.map(|v| v.min(65535) as u16)));
            s!(0x8830, e.sensitivity_type);
            r!(0x9202, e.aperture_value, false);
            r!(0x9201, e.shutter_speed_value, true);
            r!(0x9204, e.exposure_bias, true);
            r!(0x9205, e.max_aperture_value, false);
            s!(0x9207, e.metering_mode);
            s!(0x9208, e.light_source);
            s!(0x9209, e.flash);
            r!(0x920A, e.focal_length, false);
            s!(0xA402, e.exposure_mode);
            s!(0xA403, e.white_balance);
            s!(0xA406, e.scene_capture_type);
            if let Some(s) = e.lens_spec {
                l.push(Entry::rationals(0xA432, false, &s.map(|v| (v.n as i64, v.d as i64))));
            }
            ascii(l, 0x9003, e.date_time_original.as_deref());
            ascii(l, 0x9004, e.create_date.as_deref());
            ascii(l, 0x9010, e.offset_time.as_deref());
            ascii(l, 0x9011, e.offset_time_original.as_deref());
            ascii(l, 0x9012, e.offset_time_digitized.as_deref());
            ascii(l, 0x9291, e.sub_sec_time_original.as_deref());
            ascii(l, 0x9292, e.sub_sec_time_digitized.as_deref());
            ascii(l, 0xA430, e.owner_name.as_deref());
            ascii(l, 0xA431, e.serial_number.as_deref());
            ascii(l, 0xA435, e.lens_serial_number.as_deref());
            let lens_make = e.lens_make.clone().or_else(|| m.lens.as_ref().map(|d| d.lens_make.clone()));
            let lens_model = e.lens_model.clone().or_else(|| m.lens.as_ref().map(|d| d.lens_model.clone()));
            ascii(l, 0xA433, lens_make.as_deref());
            ascii(l, 0xA434, lens_model.as_deref());
            if let Some(g) = &e.gps {
                let l = &mut x.gps;
                let rats = |tag: u16, v: &[(u32, u32)]| Entry::rationals(tag, false, &v.iter().map(|&(n, d)| (n as i64, d as i64)).collect::<Vec<_>>());
                if let Some(v) = g.gps_version_id {
                    l.push(Entry::new(0x0000, BYTE, 4, v.to_vec()));
                }
                ascii(l, 0x0001, g.gps_latitude_ref.as_deref());
                if let Some(v) = g.gps_latitude {
                    l.push(rats(0x0002, &v.map(|r| (r.n, r.d))));
                }
                ascii(l, 0x0003, g.gps_longitude_ref.as_deref());
                if let Some(v) = g.gps_longitude {
                    l.push(rats(0x0004, &v.map(|r| (r.n, r.d))));
                }
                if let Some(v) = g.gps_altitude_ref {
                    l.push(Entry::new(0x0005, BYTE, 1, vec![v]));
                }
                if let Some(v) = g.gps_altitude {
                    l.push(rats(0x0006, &[(v.n, v.d)]));
                }
                if let Some(v) = g.gps_timestamp {
                    l.push(rats(0x0007, &v.map(|r| (r.n, r.d))));
                }
                ascii(l, 0x0012, g.gps_map_datum.as_deref());
            }
            x.gps.sort_by_key(|e| e.tag);
            if x.gps.iter().all(|e| e.tag != 0x0002) {
                x.gps.clear();
            }
            Some(x)
        };
        std::panic::catch_unwind(read).ok().flatten().filter(|x| !x.is_empty())
    }

    /// The EXIF data of an image file: JPEG, PNG, TIFF or camera RAW (none for
    /// FITS, XISF, BMP, or when it has none).
    pub fn read(path: &str) -> Option<Exif> {
        if super::is_raw(path) {
            // TIFF-based RAW files are read directly (all their fields); rawler knows the rest.
            return Self::from_tiff_file(path).filter(|x| x.get(0x010F).is_some()).or_else(|| Self::from_raw(path));
        }
        match super::ext_of(path).as_str() {
            "jpg" | "jpeg" => Self::from_jpeg_file(path),
            "tif" | "tiff" => Self::from_tiff_file(path),
            "png" => {
                use image::ImageDecoder;
                let f = std::io::BufReader::new(std::fs::File::open(path).ok()?);
                let mut d = image::codecs::png::PngDecoder::new(f).ok()?;
                d.exif_metadata().ok().flatten().and_then(|b| Self::from_block(&b))
            }
            _ => None,
        }
    }

    /// The fields to write for a picture of `w × h` pixels made from the photo:
    /// upright (orientation 1), this program as the software.
    fn fields(&self, w: usize, h: usize, profile: Option<&Icc>) -> (Vec<Entry>, Vec<Entry>, Vec<Entry>) {
        let mut ifd0 = self.ifd0.clone();
        ifd0.push(Entry::short(ORIENTATION, 1));
        ifd0.push(Entry::ascii(SOFTWARE, &format!("PanoStitch {}", env!("CARGO_PKG_VERSION"))));
        let mut exif = self.exif.clone();
        exif.push(Entry::new(0x9000, UNDEFINED, 4, b"0232".to_vec())); // ExifVersion
        exif.push(Entry::long(0xA002, w as u32)); // PixelXDimension
        exif.push(Entry::long(0xA003, h as u32)); // PixelYDimension
        // ColorSpace: 1 = sRGB, 0xFFFF = other (the ICC profile says which).
        exif.push(Entry::short(0xA001, if profile.is_none_or(|p| *p == Icc::Own(Profile::Srgb)) { 1 } else { 0xFFFF }));
        (ifd0, exif, self.gps.clone())
    }

    /// The EXIF block for a JPEG (APP1) or PNG (eXIf) file: a little-endian TIFF structure.
    pub fn block(&self, w: usize, h: usize, profile: Option<&Icc>) -> Vec<u8> {
        let (mut ifd0, exif, gps) = self.fields(w, h, profile);
        ifd0.push(Entry::long(EXIF_IFD, 0));
        if !gps.is_empty() {
            ifd0.push(Entry::long(GPS_IFD, 0));
        }
        let mut out = b"II*\0\x08\0\0\0".to_vec();
        write_ifds(&mut out, 0, ifd0, exif, gps);
        out
    }
}

/// Write IFD0 (with its EXIF and GPS pointers set) followed by the EXIF and
/// GPS IFDs, at the end of `out`, whose byte 0 lies at file offset `base`.
/// `VERBATIM` entries (type, count and value field of an existing file) are copied as they are.
fn write_ifds(out: &mut Vec<u8>, base: u64, mut ifd0: Vec<Entry>, mut exif: Vec<Entry>, mut gps: Vec<Entry>) {
    for l in [&mut ifd0, &mut exif, &mut gps] {
        l.sort_by_key(|e| e.tag);
        l.dedup_by_key(|e| e.tag);
    }
    let size = |es: &[Entry]| 6 + 12 * es.len() + es.iter().map(|e| if e.data.len() > 4 && e.typ != VERBATIM { (e.data.len() + 1) & !1 } else { 0 }).sum::<usize>();
    let at0 = base + out.len() as u64;
    let at_exif = at0 + size(&ifd0) as u64;
    let at_gps = at_exif + size(&exif) as u64;
    for e in &mut ifd0 {
        match e.tag {
            EXIF_IFD => e.data = (at_exif as u32).to_le_bytes().to_vec(),
            GPS_IFD => e.data = (at_gps as u32).to_le_bytes().to_vec(),
            _ => {}
        }
    }
    for (k, es) in [&ifd0, &exif, &gps].into_iter().enumerate() {
        if k > 0 && es.is_empty() {
            continue;
        }
        let start = base + out.len() as u64;
        let mut data_at = start + 6 + 12 * es.len() as u64;
        let mut data = Vec::new();
        out.extend((es.len() as u16).to_le_bytes());
        for e in es {
            out.extend(e.tag.to_le_bytes());
            if e.typ == VERBATIM {
                // A field of the file being extended, as it was (its value stays where it is).
                out.extend(&e.data[..10]);
                continue;
            }
            out.extend(e.typ.to_le_bytes());
            out.extend(e.count.to_le_bytes());
            if e.data.len() <= 4 {
                let mut v = e.data.clone();
                v.resize(4, 0);
                out.extend(v);
            } else {
                out.extend((data_at as u32).to_le_bytes());
                data.extend(&e.data);
                if data.len() % 2 == 1 {
                    data.push(0);
                }
                data_at = start + 6 + 12 * es.len() as u64 + data.len() as u64;
            }
        }
        out.extend(0u32.to_le_bytes()); // no next IFD
        out.extend(data);
    }
}

/// Marks an entry of an existing file, kept as its raw type, count and value field.
const VERBATIM: u16 = 0xFFFF;

/// Add the colour profile and the EXIF data to a little-endian classic TIFF
/// file just written: a new first IFD (the old fields plus the new ones) and
/// the EXIF and GPS IFDs are appended, and the header points to it. Other
/// TIFF files (big-endian, BigTIFF, over 4 GB) are left as they are.
pub fn patch_tiff(path: &str, w: usize, h: usize, profile: Option<&Icc>, exif: Option<&Exif>) -> Result<(), String> {
    let mut f = std::fs::OpenOptions::new().read(true).write(true).open(path).map_err(|e| e.to_string())?;
    let mut hdr = [0u8; 8];
    f.read_exact(&mut hdr).map_err(|e| e.to_string())?;
    if &hdr[..4] != b"II*\0" {
        return Ok(());
    }
    let off = u32::from_le_bytes(hdr[4..8].try_into().unwrap()) as u64;
    f.seek(SeekFrom::Start(off)).map_err(|e| e.to_string())?;
    let mut nb = [0u8; 2];
    f.read_exact(&mut nb).map_err(|e| e.to_string())?;
    let mut raw = vec![0u8; 12 * u16::from_le_bytes(nb) as usize];
    f.read_exact(&mut raw).map_err(|e| e.to_string())?;
    let mut ifd0: Vec<Entry> = raw.chunks_exact(12).map(|e| Entry { tag: u16::from_le_bytes([e[0], e[1]]), typ: VERBATIM, count: 0, data: e[2..12].to_vec() }).collect();
    let has = |es: &[Entry], t: u16| es.iter().any(|e| e.tag == t);
    let (new0, ex, gps) = match exif {
        Some(x) => x.fields(w, h, profile),
        None => (vec![Entry::ascii(SOFTWARE, &format!("PanoStitch {}", env!("CARGO_PKG_VERSION")))], vec![], vec![]),
    };
    for e in new0 {
        if !has(&ifd0, e.tag) {
            ifd0.push(e);
        }
    }
    if let Some(p) = profile {
        let icc = p.bytes();
        ifd0.retain(|e| e.tag != ICC_TAG);
        ifd0.push(Entry::new(ICC_TAG, UNDEFINED, icc.len() as u32, icc));
    }
    if !ex.is_empty() {
        ifd0.retain(|e| e.tag != EXIF_IFD);
        ifd0.push(Entry::long(EXIF_IFD, 0));
    }
    if !gps.is_empty() {
        ifd0.retain(|e| e.tag != GPS_IFD);
        ifd0.push(Entry::long(GPS_IFD, 0));
    }
    let end = f.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
    let base = end + (end & 1);
    let mut out = if end & 1 == 1 { vec![0u8] } else { vec![] };
    let pad = out.len() as u64;
    write_ifds(&mut out, base - pad, ifd0, ex, gps);
    if base + out.len() as u64 > u32::MAX as u64 {
        return Ok(());
    }
    f.write_all(&out).map_err(|e| e.to_string())?;
    f.seek(SeekFrom::Start(4)).map_err(|e| e.to_string())?;
    f.write_all(&(base as u32).to_le_bytes()).map_err(|e| e.to_string())?;
    Ok(())
}

/// What to embed in a saved image besides the pixels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Meta {
    /// The pixels' colour space (None: no profile).
    pub profile: Option<Icc>,
    /// The source photo's EXIF data.
    pub exif: Option<Exif>,
}

impl Meta {
    /// An sRGB image without camera data.
    pub fn srgb() -> Self {
        Self::new(Profile::Srgb, None)
    }
    pub fn new(profile: Profile, exif: Option<Exif>) -> Self {
        Self { profile: Some(Icc::Own(profile)), exif }
    }
    pub fn with(profile: Icc, exif: Option<Exif>) -> Self {
        Self { profile: Some(profile), exif }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_colorants_match_the_standard_profile() {
        // The D50-adapted sRGB colorants of the ICC's sRGB profiles.
        let c = colorants_d50([(0.64, 0.33), (0.30, 0.60), (0.15, 0.06)]);
        let want = [[0.4361, 0.2225, 0.0139], [0.3851, 0.7169, 0.0971], [0.1431, 0.0606, 0.7141]];
        for k in 0..3 {
            for j in 0..3 {
                assert!((c[k][j] - want[k][j]).abs() < 2e-4, "{c:?}");
            }
        }
        // White maps to D50.
        for j in 0..3 {
            assert!((c[0][j] + c[1][j] + c[2][j] - D50[j]).abs() < 1e-4);
        }
    }

    #[test]
    fn icc_profiles_are_well_formed() {
        for p in [Profile::Srgb, Profile::LinearSrgb, Profile::AdobeRgb, Profile::LinearAdobeRgb] {
            let b = p.icc();
            assert_eq!(u32::from_be_bytes(b[0..4].try_into().unwrap()) as usize, b.len());
            assert_eq!(&b[36..40], b"acsp");
            let n = u32::from_be_bytes(b[128..132].try_into().unwrap()) as usize;
            assert_eq!(n, 9);
            for t in b[132..132 + 12 * n].chunks_exact(12) {
                let (o, s) = (u32::from_be_bytes(t[4..8].try_into().unwrap()) as usize, u32::from_be_bytes(t[8..12].try_into().unwrap()) as usize);
                assert!(o % 4 == 0 && o + s <= b.len());
            }
        }
    }

    /// The sRGB profile's curve decodes as sRGB does: mid-grey (0.5) is 0.214 linear.
    #[test]
    fn srgb_curve_decodes() {
        let b = Profile::Srgb.icc();
        let n = u32::from_be_bytes(b[128..132].try_into().unwrap()) as usize;
        let t = b[132..132 + 12 * n].chunks_exact(12).find(|t| &t[..4] == b"rTRC").unwrap();
        let o = u32::from_be_bytes(t[4..8].try_into().unwrap()) as usize;
        assert_eq!(&b[o..o + 4], b"curv");
        let at = |i: usize| u16::from_be_bytes([b[o + 12 + 2 * i], b[o + 13 + 2 * i]]) as f64 / 65535.0;
        assert!((at(512) - 0.2148).abs() < 2e-3, "{}", at(512));
        assert_eq!((at(0), at(1023)), (0.0, 1.0));
    }

    /// Damaged EXIF data (cut short, bytes flipped, random) is read without a panic.
    #[test]
    fn damaged_exif_never_panics() {
        use rand::{Rng, SeedableRng};
        let mut x = Exif::default();
        x.ifd0.push(Entry::ascii(0x010F, "NIKON CORPORATION"));
        x.exif.push(Entry::rationals(0x829A, false, &[(1, 640)]));
        x.exif.push(Entry::ascii(0xA434, "NIKKOR Z 24-70mm f/4 S"));
        x.gps.push(Entry::rationals(0x0002, false, &[(49, 1), (35, 1), (1234, 100)]));
        let good = x.block(100, 50, Some(&Icc::Own(Profile::Srgb)));
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(7);
        for n in 0..good.len() {
            let _ = Exif::from_block(&good[..n]);
        }
        for _ in 0..20_000 {
            let mut b = good.clone();
            for _ in 0..rng.gen_range(1..8) {
                let k = rng.gen_range(0..b.len());
                b[k] = rng.gen();
            }
            let _ = Exif::from_block(&b);
            let r: Vec<u8> = (0..rng.gen_range(0..200)).map(|_| rng.gen()).collect();
            let _ = Exif::from_block(&r);
            // Big-endian header with random rest.
            let mut m = b"MM\0\x2a\0\0\0\x08".to_vec();
            m.extend((0..rng.gen_range(0..120)).map(|_| rng.gen::<u8>()));
            let _ = Exif::from_block(&m);
        }
    }

    #[test]
    fn exif_block_round_trip() {
        let mut x = Exif::default();
        x.ifd0.push(Entry::ascii(0x010F, "NIKON CORPORATION"));
        x.ifd0.push(Entry::ascii(0x0110, "NIKON Z 6_2"));
        x.exif.push(Entry::rationals(0x829A, false, &[(10, 1)]));
        x.exif.push(Entry::short(0x8827, 16000));
        x.exif.push(Entry::ascii(0xA434, "11-20mm"));
        x.gps.push(Entry::ascii(0x0001, "N"));
        x.gps.push(Entry::rationals(0x0002, false, &[(49, 1), (35, 1), (1234, 100)]));
        let b = x.block(4000, 2000, Some(&Icc::Own(Profile::Srgb)));
        let y = Exif::from_block(&b).unwrap();
        assert_eq!(y.get(0x010F).unwrap().text().unwrap(), "NIKON CORPORATION");
        assert_eq!(y.get(0x829A).unwrap().ratio(), Some(10.0));
        assert_eq!(y.get(0x8827).unwrap().uint(), Some(16000));
        assert_eq!(y.get(0xA434).unwrap().text().unwrap(), "11-20mm");
        assert_eq!(y.get(0x0001).unwrap().text().unwrap(), "N");
        assert_eq!(y.get(0x0002).unwrap().count, 3);
        // A GPS directory without a position is left out.
        x.gps.retain(|e| e.tag != 0x0002);
        assert!(Exif::from_block(&x.block(10, 10, None)).unwrap().gps.is_empty());
    }
}
