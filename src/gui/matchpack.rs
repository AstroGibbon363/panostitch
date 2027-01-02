//! The matched pairs of a panorama in its project file, packed.
//!
//! As text every pair listed the coordinates of all its points, so a point of a
//! photo was written again for each of the photos it was compared with: 120
//! photos made 92 MB. Here each photo's points stand once, in one array, and the
//! pairs hold only their numbers. Nothing is rounded: a project opens with
//! exactly the points it was saved with.
//!
//! The bytes (little-endian), compressed with zstd and written as base64:
//!
//! ```text
//! u32 photos, then per photo: u32 number of its points
//! f64 x of all points, photo after photo; f64 y of all points     (shuffled)
//! u32 pairs
//! u32 a, then u32 b, then u32 number of matches, of every pair    (shuffled)
//! u8  flags of every pair: 1 accepted, 2 listed, 4 by stars
//! f64 the transform of every pair, row by row                     (shuffled)
//! u32 per pair: its points in photo a, then in photo b            (shuffled)
//! bits per pair: which matches are inliers, in whole bytes
//! u32 length of every pair's message, then the messages (UTF-8)
//! ```
//!
//! Shuffled: first the lowest byte of every number, then the next one, and so
//! on. Similar bytes side by side compress better.

use super::stitch::PairRes;
use crate::stitcher::{Pt, M3};
use std::collections::HashMap;
use std::sync::Arc;

/// More than this unpacked is a damaged file (the largest project known has 20 MB).
const MOST_BYTES: u64 = 1 << 30;

/// zstd's level: higher ones take much longer and save little.
const LEVEL: i32 = 9;

fn shuffle<const N: usize>(out: &mut Vec<u8>, v: &[[u8; N]]) {
    for k in 0..N {
        out.extend(v.iter().map(|b| b[k]));
    }
}

fn u32s(out: &mut Vec<u8>, v: impl IntoIterator<Item = usize>) {
    shuffle(out, &v.into_iter().map(|n| (n as u32).to_le_bytes()).collect::<Vec<_>>());
}

fn f64s(out: &mut Vec<u8>, v: impl IntoIterator<Item = f64>) {
    shuffle(out, &v.into_iter().map(f64::to_le_bytes).collect::<Vec<_>>());
}

/// Whether a pair's points are kept: not those of a failed pair the Pair menu
/// does not list. They are shown nowhere and nothing is worked out from them.
fn keeps_points(q: &PairRes) -> bool {
    q.ok || q.listed
}

/// The pairs of `n` photos, packed.
pub fn pack<'a>(n: usize, pairs: impl Iterator<Item = &'a PairRes>) -> Result<String, String> {
    let pairs: Vec<&PairRes> = pairs.filter(|q| q.i < n && q.j < n).collect();
    // Every photo's points once, numbered as they come.
    let mut points: Vec<Vec<Pt>> = vec![Vec::new(); n];
    let mut number: Vec<HashMap<[u64; 2], usize>> = vec![HashMap::new(); n];
    let (mut counts, mut index, mut bits) = (Vec::new(), Vec::new(), Vec::new());
    for q in &pairs {
        let m = if keeps_points(q) { q.p1.len().min(q.p2.len()) } else { 0 };
        for (photo, pts) in [(q.i, &q.p1), (q.j, &q.p2)] {
            for p in &pts[..m] {
                let all = &mut points[photo];
                index.push(*number[photo].entry(p.map(f64::to_bits)).or_insert_with(|| {
                    all.push(*p);
                    all.len() - 1
                }));
            }
        }
        let mut b = vec![0u8; m.div_ceil(8)];
        q.inl.iter().filter(|&&k| k < m).for_each(|&k| b[k / 8] |= 1 << (k % 8));
        bits.extend(b);
        counts.push(m);
    }
    let mut out = Vec::new();
    u32s(&mut out, [n]);
    u32s(&mut out, points.iter().map(Vec::len));
    f64s(&mut out, points.iter().flatten().map(|p| p[0]));
    f64s(&mut out, points.iter().flatten().map(|p| p[1]));
    u32s(&mut out, [pairs.len()]);
    u32s(&mut out, pairs.iter().map(|q| q.i));
    u32s(&mut out, pairs.iter().map(|q| q.j));
    u32s(&mut out, counts);
    out.extend(pairs.iter().map(|q| q.ok as u8 | (q.listed as u8) << 1 | (q.stars as u8) << 2));
    f64s(&mut out, pairs.iter().flat_map(|q| (0..9).map(|k| q.h[(k / 3, k % 3)])));
    u32s(&mut out, index);
    out.extend(bits);
    u32s(&mut out, pairs.iter().map(|q| q.msg.len()));
    pairs.iter().for_each(|q| out.extend(q.msg.as_bytes()));
    let packed = zstd::bulk::Compressor::new(LEVEL).and_then(|mut c| {
        c.include_checksum(true)?;
        c.compress(&out)
    });
    packed.map(|z| to_base64(&z)).map_err(|e| e.to_string())
}

/// The bytes still to be read; every read fails when there are too few.
struct Rest<'a>(&'a [u8]);

impl Rest<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn numbers<const N: usize>(&mut self, n: usize) -> Option<Vec<[u8; N]>> {
        let b = self.take(n.checked_mul(N)?)?;
        Some((0..n).map(|i| std::array::from_fn(|k| b[k * n + i])).collect())
    }
    fn u32s(&mut self, n: usize) -> Option<Vec<usize>> {
        Some(self.numbers(n)?.into_iter().map(|b| u32::from_le_bytes(b) as usize).collect())
    }
    fn f64s(&mut self, n: usize) -> Option<Vec<f64>> {
        Some(self.numbers(n)?.into_iter().map(f64::from_le_bytes).collect())
    }
}

/// The pairs from `pack`; None when the data are damaged.
pub fn unpack(text: &str) -> Option<Vec<PairRes>> {
    use std::io::Read;
    let z = from_base64(text)?;
    let mut b = Vec::new();
    zstd::stream::read::Decoder::new(&z[..]).ok()?.take(MOST_BYTES).read_to_end(&mut b).ok()?;
    let mut r = Rest(&b);
    let sum = |v: &[usize]| v.iter().try_fold(0usize, |a, &n| a.checked_add(n));
    let n = r.u32s(1)?[0];
    let sizes = r.u32s(n)?;
    let total = sum(&sizes)?;
    let (x, y) = (r.f64s(total)?, r.f64s(total)?);
    // Where each photo's points start.
    let start: Vec<usize> = sizes.iter().scan(0, |at, &s| Some(std::mem::replace(at, *at + s))).collect();
    let m = r.u32s(1)?[0];
    let (a, c, counts) = (r.u32s(m)?, r.u32s(m)?, r.u32s(m)?);
    let flags = r.take(m)?.to_vec();
    let h = r.f64s(m.checked_mul(9)?)?;
    let index = r.u32s(sum(&counts)?.checked_mul(2)?)?;
    let mut at = 0;
    let mut out = Vec::with_capacity(m);
    for k in 0..m {
        let cnt = counts[k];
        let mut points = |photo: usize| -> Option<Vec<Pt>> {
            let (s, len) = (*start.get(photo)?, sizes[photo]);
            let v = index[at..at + cnt].iter().map(|&q| (q < len).then(|| [x[s + q], y[s + q]])).collect();
            at += cnt;
            v
        };
        let (p1, p2) = (points(a[k])?, points(c[k])?);
        let b = r.take(cnt.div_ceil(8))?;
        let inl = (0..cnt).filter(|q| b[q / 8] >> (q % 8) & 1 == 1).collect();
        out.push(PairRes {
            i: a[k],
            j: c[k],
            p1: Arc::new(p1),
            p2: Arc::new(p2),
            h: M3::from_row_slice(&h[9 * k..9 * k + 9]),
            inl: Arc::new(inl),
            ok: flags[k] & 1 != 0,
            listed: flags[k] & 2 != 0,
            stars: flags[k] & 4 != 0,
            manual: false,
            msg: String::new(),
        });
    }
    for (q, len) in out.iter_mut().zip(r.u32s(m)?) {
        q.msg = String::from_utf8(r.take(len)?.to_vec()).ok()?;
    }
    Some(out)
}

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn to_base64(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let v = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            s.push(if k <= c.len() { DIGITS[(v >> (18 - 6 * k) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

fn from_base64(s: &str) -> Option<Vec<u8>> {
    let mut of = [255u8; 256];
    DIGITS.iter().enumerate().for_each(|(k, &c)| of[c as usize] = k as u8);
    let s: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    let end = s.iter().position(|&c| c == b'=').unwrap_or(s.len());
    let mut out = Vec::with_capacity(end / 4 * 3 + 2);
    for c in s[..end].chunks(4) {
        if c.len() == 1 || c.iter().any(|&d| of[d as usize] == 255) {
            return None;
        }
        let v = (0..4).fold(0u32, |v, k| v << 6 | c.get(k).map_or(0, |&d| of[d as usize] as u32));
        out.extend(&v.to_be_bytes()[1..c.len()]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{Rng, SeedableRng};

    fn pairs() -> Vec<PairRes> {
        let mut r = rand_chacha::ChaCha8Rng::seed_from_u64(3);
        let photos: Vec<Vec<Pt>> = (0..5).map(|_| (0..300).map(|_| [r.gen::<f64>() * 6000.0, r.gen::<f64>() * 4000.0]).collect()).collect();
        let mut v = Vec::new();
        for i in 0..5usize {
            for j in i + 1..5 {
                let n = [0, 1, 8, 9, 77, 250][(i + 2 * j) % 6];
                let mut pick = |p: usize| Arc::new((0..n).map(|_| photos[p][r.gen_range(0..300)]).collect::<Vec<Pt>>());
                let (p1, p2) = (pick(i), pick(j));
                v.push(PairRes { i, j, p1, p2, h: M3::from_fn(|a, b| (a * 3 + b + i) as f64 / 7.0), inl: Arc::new((0..n).filter(|k| k % 3 != 1).collect()), ok: j == i + 1, listed: j != i + 3, msg: format!("Pár {}–{} · {n}", i + 1, j + 1), stars: i == 2, manual: false });
            }
        }
        v
    }

    #[test]
    fn pairs_come_back_exactly() {
        let v = pairs();
        let got = unpack(&pack(5, v.iter()).unwrap()).unwrap();
        assert_eq!(got.len(), v.len());
        for (a, b) in v.iter().zip(&got) {
            assert_eq!((a.i, a.j, a.ok, a.listed, a.stars, &a.msg, a.h), (b.i, b.j, b.ok, b.listed, b.stars, &b.msg, b.h));
            if a.ok || a.listed {
                assert_eq!((&a.p1, &a.p2, &a.inl), (&b.p1, &b.p2, &b.inl));
            } else {
                // A failed pair that is not listed: only its result.
                assert!(b.p1.is_empty() && b.p2.is_empty() && b.inl.is_empty());
            }
        }
        assert_eq!(unpack(&pack(0, [].iter()).unwrap()).unwrap().len(), 0);
    }

    #[test]
    fn damaged_data_are_refused_without_a_crash() {
        let t = pack(5, pairs().iter()).unwrap();
        for k in (0..t.len()).step_by(101) {
            assert!(unpack(&t[..k]).is_none(), "cut after {k}");
        }
        // The unpacked bytes changed: any numbers may come, but no crash.
        let plain = zstd::bulk::decompress(&from_base64(&t).unwrap(), 1 << 24).unwrap();
        for k in 0..plain.len().min(400) {
            let mut p = plain.clone();
            p[k] ^= 0xff;
            let _ = unpack(&to_base64(&zstd::bulk::compress(&p, 1).unwrap()));
        }
        assert!(unpack("not base64!").is_none());
    }

    #[test]
    fn base64_as_everywhere() {
        for (b, t) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")] {
            assert_eq!(to_base64(b.as_bytes()), t);
            assert_eq!(from_base64(t).unwrap(), b.as_bytes());
        }
    }
}
