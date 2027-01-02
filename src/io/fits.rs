//! FITS (astronomy images).
//!
//! Reads the first image of a FITS file: 8/16/32/64-bit integer or 32/64-bit
//! float, mono (NAXIS = 2) or RGB planes (NAXIS3 = 3). Mono images with a Bayer
//! pattern (BAYERPAT, from colour astro cameras) are debayered. ROWORDER is
//! honoured (FITS default: bottom row first). Values are scaled to about 0…1.
//! Tile-compressed files (.fz) are not supported. Writes 32-bit float RGB.

use super::{basename, debayer};
use crate::image::{quantile, Gray, Img};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
}

impl Value {
    fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Int(i) => Some(*i as f64),
            Value::Float(f) => Some(*f),
            _ => None,
        }
    }
    fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            Value::Float(f) => Some(*f as i64),
            _ => None,
        }
    }
    fn as_str(&self) -> String {
        match self {
            Value::Str(s) => s.clone(),
            Value::Bool(b) => if *b { "T".into() } else { "F".into() },
            Value::Int(i) => i.to_string(),
            Value::Float(f) => f.to_string(),
        }
    }
}

/// Parse the value of a FITS header card (after "= ").
fn fits_value(v: &str) -> Value {
    let v = v.trim();
    if let Some(rest) = v.strip_prefix('\'') {
        let mut out = String::new();
        let chars: Vec<char> = rest.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '\'' {
                if i + 1 < chars.len() && chars[i + 1] == '\'' {
                    out.push('\'');
                    i += 2;
                    continue;
                }
                break;
            }
            out.push(chars[i]);
            i += 1;
        }
        return Value::Str(out.trim_end().to_string());
    }
    let v = v.split('/').next().unwrap_or("").trim();
    if v == "T" {
        return Value::Bool(true);
    }
    if v == "F" {
        return Value::Bool(false);
    }
    if let Ok(x) = v.parse::<i64>() {
        return Value::Int(x);
    }
    if let Ok(x) = v.replace('D', "E").parse::<f64>() {
        return Value::Float(x);
    }
    Value::Str(v.to_string())
}

type Header = HashMap<String, Value>;

/// Header of the HDU starting at byte `pos`: (cards, start of its data).
fn fits_header(bytes: &[u8], mut pos: usize) -> Result<(Header, usize), String> {
    let mut hdr = Header::new();
    loop {
        if pos + 2880 > bytes.len() {
            return Err("the header is cut short".into());
        }
        let block = &bytes[pos..pos + 2880];
        pos += 2880;
        for k in 0..36 {
            // Sliced as bytes: a stray non-ASCII byte must not shift the columns.
            let card = &block[80 * k..80 * k + 80];
            let key = String::from_utf8_lossy(&card[..8]).trim().to_string();
            if key == "END" {
                return Ok((hdr, pos));
            }
            if &card[8..10] == b"= " {
                hdr.insert(key, fits_value(&String::from_utf8_lossy(&card[10..])));
            }
        }
    }
}

fn bytes_per(bitpix: i64) -> Result<usize, String> {
    Ok(match bitpix {
        8 => 1,
        16 | -16 => 2,
        32 | -32 => 4,
        64 | -64 => 8,
        _ => return Err(format!("BITPIX {bitpix}")),
    })
}

/// Read the first image of a FITS file as RGB (see the module comment).
pub fn read_fits(path: &str, half: bool) -> Result<Img, String> {
    read_fits_cfa(path, half, super::Cfa::Auto)
}

/// The header keywords of the first image of a FITS file (only the header is read).
pub fn keywords(path: &str) -> Result<HashMap<String, String>, String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).map_err(|e| format!("{}: {e}", basename(path)))?;
    let mut bytes = Vec::new();
    let mut block = vec![0u8; 2880];
    // The primary header (a few blocks; up to 100 here).
    for _ in 0..100 {
        f.read_exact(&mut block).map_err(|e| format!("{}: {e}", basename(path)))?;
        bytes.extend_from_slice(&block);
        if block.chunks(80).any(|c| c.starts_with(b"END ") || c == b"END") {
            break;
        }
    }
    let (hdr, _) = fits_header(&bytes, 0)?;
    Ok(hdr.into_iter().map(|(k, v)| (k, v.as_str().trim().to_string())).collect())
}

/// As `read_fits`, with the colour filter array given (`Cfa::Auto`: from the header).
pub fn read_fits_cfa(path: &str, half: bool, cfa: super::Cfa) -> Result<Img, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", basename(path)))?;
    let damaged = |e: String| format!("{}: the FITS file is damaged or incomplete ({e})", basename(path));
    let mut pos = 0usize;
    loop {
        let (hdr, data) = fits_header(&bytes, pos).map_err(damaged)?;
        let naxis = hdr.get("NAXIS").and_then(|v| v.as_i64()).unwrap_or(0);
        let dims: Vec<usize> = (1..=naxis)
            .map(|k| hdr.get(&format!("NAXIS{k}")).and_then(|v| v.as_i64()).unwrap_or(0).max(0) as usize)
            .collect();
        let bitpix = hdr.get("BITPIX").and_then(|v| v.as_i64()).ok_or_else(|| damaged("no BITPIX".into()))?;
        let bp = bytes_per(bitpix).map_err(damaged)?;
        let n: usize = if naxis == 0 { 0 } else { dims.iter().try_fold(1usize, |a, &d| a.checked_mul(d)).ok_or_else(|| damaged("image size".into()))? };
        let xt = hdr.get("XTENSION").map(|v| v.as_str()).unwrap_or_else(|| "IMAGE".into());
        if naxis >= 2 && n > 0 && xt.trim() == "IMAGE" {
            return fits_image(&bytes, data, &hdr, bitpix, &dims, half, cfa).map_err(damaged);
        }
        if xt.trim() == "BINTABLE" && hdr.get("ZIMAGE") == Some(&Value::Bool(true)) {
            return Err(format!("{} is tile-compressed (.fz); decompress it first (e.g. with funpack).", basename(path)));
        }
        let pcount = hdr.get("PCOUNT").and_then(|v| v.as_i64()).unwrap_or(0).max(0) as usize;
        let next = n.checked_mul(bp).and_then(|b| b.checked_add(pcount)).and_then(|b| b.div_ceil(2880).checked_mul(2880)).and_then(|b| b.checked_add(data));
        pos = match next {
            Some(p) => p,
            None => return Err(damaged("data size".into())),
        };
        if pos >= bytes.len() {
            return Err(format!("{} contains no image.", basename(path)));
        }
    }
}

fn fits_image(bytes: &[u8], data: usize, hdr: &Header, bitpix: i64, dims: &[usize], half: bool, cfa: super::Cfa) -> Result<Img, String> {
    let n: usize = dims.iter().try_fold(1usize, |a, &d| a.checked_mul(d)).ok_or("image size")?;
    let bp = bytes_per(bitpix)?;
    if n.checked_mul(bp).and_then(|b| b.checked_add(data)).is_none_or(|end| end > bytes.len()) {
        return Err("the data is cut short".into());
    }
    let raw = &bytes[data..data + n * bp];
    let bscale = hdr.get("BSCALE").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
    let bzero = hdr.get("BZERO").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let mut a: Vec<f32> = Vec::with_capacity(n);
    match bitpix {
        8 => a.extend(raw.iter().map(|&b| b as f32)),
        16 => a.extend(raw.chunks_exact(2).map(|c| i16::from_be_bytes([c[0], c[1]]) as f32)),
        32 => a.extend(raw.chunks_exact(4).map(|c| i32::from_be_bytes([c[0], c[1], c[2], c[3]]) as f32)),
        64 => a.extend(raw.chunks_exact(8).map(|c| i64::from_be_bytes(c.try_into().unwrap()) as f32)),
        -32 => a.extend(raw.chunks_exact(4).map(|c| f32::from_be_bytes([c[0], c[1], c[2], c[3]]))),
        -64 => a.extend(raw.chunks_exact(8).map(|c| f64::from_be_bytes(c.try_into().unwrap()) as f32)),
        _ => return Err(format!("BITPIX {bitpix}")),
    }
    if bitpix < 0 {
        a.iter_mut().for_each(|v| *v = *v * bscale + bzero);
    }
    // Scale to about 0…1.
    let top = if bitpix > 0 {
        let bits = (8 * bp) as i32;
        if bitpix == 8 {
            255.0
        } else if (bzero - 2f32.powi(bits - 1)).abs() < 0.5 {
            2f32.powi(bits) - 1.0
        } else {
            2f32.powi(bits - 1) - 1.0
        }
    } else {
        // Floats are usually 0…1 (bright stars may go above) or 0…65535: judge by
        // the bulk of the pixels, not the brightest one.
        let step = (a.len() / 1_000_000).max(1);
        let mut fin: Vec<f32> = a.iter().step_by(step).copied().filter(|v| v.is_finite()).collect();
        if fin.is_empty() {
            1.0
        } else {
            let hi = quantile(&mut fin, 0.99);
            if hi <= 1.5 {
                1.0
            } else if hi <= 65535.0 * 1.01 {
                65535.0
            } else {
                fin.iter().cloned().fold(f32::MIN, f32::max)
            }
        }
    };
    if bitpix > 0 {
        // integers: offset and scale in one pass (always finite)
        a.iter_mut().for_each(|v| *v = (*v * bscale + bzero) / top);
    } else {
        a.iter_mut().for_each(|v| *v = if v.is_finite() { *v / top } else { 0.0 });
    }
    let (w, h) = (dims[0], dims[1]);
    let planes = if dims.len() >= 3 { dims[2] } else { 1 };
    // FITS stores x (NAXIS1) fastest, rows bottom first by default.
    let plane = |k: usize| Gray::from_vec(h, w, a[k * w * h..(k + 1) * w * h].to_vec());
    let pat = hdr
        .get("BAYERPAT")
        .or_else(|| hdr.get("COLORTYP"))
        .map(|v| v.as_str().trim().to_uppercase())
        .unwrap_or_default();
    let bayer = ["RGGB", "BGGR", "GRBG", "GBRG"];
    let pat = if bayer.contains(&pat.as_str()) {
        let mut p: Vec<u8> = pat.bytes().collect();
        // Bayer offsets shift the pattern by one row / column.
        if hdr.get("XBAYROFF").and_then(|v| v.as_i64()).unwrap_or(0) % 2 != 0 {
            p = vec![p[1], p[0], p[3], p[2]];
        }
        if hdr.get("YBAYROFF").and_then(|v| v.as_i64()).unwrap_or(0) % 2 != 0 {
            p = vec![p[2], p[3], p[0], p[1]];
        }
        String::from_utf8(p).unwrap()
    } else {
        String::new()
    };
    let pat = cfa.pattern(&pat);
    let order = hdr.get("ROWORDER").map(|v| v.as_str().trim().to_uppercase()).unwrap_or_else(|| "BOTTOM-UP".into());
    let flip = order != "TOP-DOWN";
    if planes == 1 && !bayer.contains(&pat.as_str()) {
        // Mono: straight into the image, rows flipped on the way (one copy, not three).
        let mut px = Vec::with_capacity(w * h);
        for i in 0..h {
            let r = if flip { h - 1 - i } else { i };
            px.extend(a[r * w..(r + 1) * w].iter().map(|&v| [v, v, v]));
        }
        return Ok(Img { w, h, px });
    }
    let mut img = if planes == 1 && bayer.contains(&pat.as_str()) {
        debayer(&plane(0), &pat, half)
    } else if planes >= 3 {
        let (r, g, b) = (plane(0), plane(1), plane(2));
        Img::from_fn(h, w, |i, j| [r.at(i, j), g.at(i, j), b.at(i, j)])
    } else {
        plane(0).map(|v| [v, v, v])
    };
    if flip {
        img = img.flip_rows();
    }
    Ok(img)
}

/// A header card added to a written file: keyword, value as FITS writes it
/// (a number, or a string in quotes) and comment. A COMMENT card has no value.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub key: String,
    pub value: String,
    pub comment: String,
}

impl Card {
    pub fn num(key: &str, v: f64, comment: &str) -> Card {
        // Enough digits for a pixel scale of 1e-4 degrees and a reference pixel of 60 000.
        let s = if v == v.trunc() && v.abs() < 1e15 { format!("{v:.1}") } else { format!("{v:.13E}") };
        Card { key: key.into(), value: s, comment: comment.into() }
    }
    pub fn int(key: &str, v: i64, comment: &str) -> Card {
        Card { key: key.into(), value: v.to_string(), comment: comment.into() }
    }
    pub fn text(key: &str, v: &str, comment: &str) -> Card {
        Card { key: key.into(), value: format!("'{}'", v.replace('\'', "''")), comment: comment.into() }
    }
    pub fn comment(text: &str) -> Card {
        Card { key: "COMMENT".into(), value: String::new(), comment: text.into() }
    }
    /// The 80 characters of the card.
    pub fn line(&self) -> String {
        let s = if self.key == "COMMENT" {
            format!("COMMENT {}", self.comment)
        } else {
            let val = if self.value.starts_with('\'') { format!("{:<20}", self.value) } else { format!("{:>20}", self.value) };
            let mut s = format!("{:<8}= {val}", self.key);
            if !self.comment.is_empty() {
                s += &format!(" / {}", self.comment);
            }
            s
        };
        // FITS headers are ASCII.
        let s: String = s.chars().map(|c| if c.is_ascii() && !c.is_ascii_control() { c } else { '?' }).take(80).collect();
        format!("{s:<80}")
    }
}

/// Write `img` as a 32-bit float FITS file with three colour planes (bottom
/// row first, the FITS default), so astronomy software can process it further.
/// A grey image (three equal channels: a mono camera's) gets one plane.
pub fn write_fits(path: &str, img: &Img) -> Result<(), String> {
    write_fits_with(path, img, &[])
}

/// As `write_fits`, with more header cards (e.g. sky coordinates).
pub fn write_fits_with(path: &str, img: &Img, extra: &[Card]) -> Result<(), String> {
    let (h, w) = (img.h, img.w);
    let planes = if super::is_grey(img) { 1 } else { 3 };
    fn card(k: &str, v: &str, string: bool) -> String {
        let val = if string { format!("{:<20}", format!("'{v}'")) } else { format!("{v:>20}") };
        format!("{:<80}", format!("{:<8}= {val}", k))
    }
    let mut header = String::new();
    header += &card("SIMPLE", "T", false);
    header += &card("BITPIX", "-32", false);
    header += &card("NAXIS", if planes == 1 { "2" } else { "3" }, false);
    header += &card("NAXIS1", &w.to_string(), false);
    header += &card("NAXIS2", &h.to_string(), false);
    if planes == 3 {
        header += &card("NAXIS3", "3", false);
    }
    header += &card("BZERO", "0.0", false);
    header += &card("BSCALE", "1.0", false);
    header += &card("ROWORDER", "BOTTOM-UP", true);
    header += &card("CREATOR", "PanoStitch", true);
    for c in extra {
        header += &c.line();
    }
    header += &format!("{:<80}", "END");
    let pad = 2880 * header.len().div_ceil(2880) - header.len();
    header += &" ".repeat(pad);
    let mut data: Vec<u8> = Vec::with_capacity(4 * planes * h * w);
    for c in 0..planes {
        for y in (0..h).rev() {
            for x in 0..w {
                let v = img.at(y, x)[c];
                data.extend_from_slice(&(if v.is_finite() { v } else { 0.0 }).to_be_bytes());
            }
        }
    }
    let dpad = 2880 * data.len().div_ceil(2880) - data.len();
    data.extend(std::iter::repeat_n(0u8, dpad));
    let mut out = header.into_bytes();
    out.extend(data);
    std::fs::write(path, out).map_err(|e| format!("Cannot save {}: {e}", basename(path)))
}

#[cfg(test)]
mod card_tests {
    use super::*;

    #[test]
    fn extra_cards_are_written_and_the_image_still_reads() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("c.fits").to_string_lossy().to_string();
        let mut img = Img::new(5, 7);
        img.px[8] = [0.5, 0.25, 0.125];
        // Enough cards for a second header block.
        let mut cards: Vec<Card> = (0..40).map(|k| Card::num(&format!("TEST{k}"), k as f64 * 0.001, "a number")).collect();
        cards.push(Card::text("CTYPE1", "RA---CAR", "right ascension"));
        cards.push(Card::comment("Sky coordinates: ěščř are not ASCII"));
        write_fits_with(&p, &img, &cards).unwrap();
        let bytes = std::fs::read(&p).unwrap();
        assert_eq!(bytes.len() % 2880, 0);
        let (hdr, _) = fits_header(&bytes, 0).unwrap();
        assert_eq!(hdr.get("CTYPE1").map(|v| v.as_str().trim().to_string()), Some("RA---CAR".into()));
        assert!((hdr.get("TEST7").and_then(|v| v.as_f64()).unwrap() - 0.007).abs() < 1e-12);
        let back = read_fits(&p, false).unwrap();
        assert_eq!((back.h, back.w), (5, 7));
        assert!(back.px.iter().zip(&img.px).all(|(a, b)| (0..3).all(|c| (a[c] - b[c]).abs() < 1e-6)));
        assert!(bytes[..2880 * 2].is_ascii());
    }
}
