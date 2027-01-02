//! Colour mixer: hue, saturation and brightness of eight colours, each on its own.
//!
//! Works in OKLCH (lightness, chroma, hue as the eye sees them), so a changed
//! hue keeps its brightness and a changed brightness keeps its hue. A pixel
//! belongs to the two colours its hue lies between, with weights that add up to
//! 1 and change smoothly: no edges inside a sky. Nearly grey pixels are left
//! alone: in a dark sky their colour is mostly noise.

use crate::finish::Lut;
use crate::image::{Img, Rgb};
use crate::stacker::{linear_to_srgb, srgb_to_linear};
use std::sync::OnceLock;

/// The number of colours.
pub const N: usize = 8;
/// The kinds of change, as indices into a colour's settings.
pub const HUE: usize = 0;
pub const SAT: usize = 1;
pub const LUM: usize = 2;

/// Hue, saturation and brightness (each −1 … 1, 0 = unchanged) of each colour,
/// in the order of `COLOURS`.
pub type Mixer = [[f64; 3]; N];

/// The colours: name (for the command line) and the pure sRGB colour each stands for.
pub const COLOURS: [(&str, Rgb); N] = [
    ("red", [1.0, 0.0, 0.0]),
    ("orange", [1.0, 0.5, 0.0]),
    ("yellow", [1.0, 1.0, 0.0]),
    ("green", [0.0, 1.0, 0.0]),
    ("aqua", [0.0, 1.0, 1.0]),
    ("blue", [0.0, 0.0, 1.0]),
    ("purple", [0.5, 0.0, 1.0]),
    ("magenta", [1.0, 0.0, 1.0]),
];

/// A hue setting of ±1 goes this far towards the neighbouring colour. More
/// would fold hues over each other where the next colour is not turned.
const HUE_REACH: f32 = 0.6;
/// Chroma below which a pixel counts as grey, and from which it counts in full.
const GREY: (f32, f32) = (0.006, 0.05);

/// The mixer changes something.
pub fn used(m: &Mixer) -> bool {
    *m != Mixer::default()
}

/// OKLab of a linear sRGB colour (Ottosson).
fn oklab(c: Rgb) -> [f32; 3] {
    let l = (0.412_221_47 * c[0] + 0.536_332_54 * c[1] + 0.051_445_993 * c[2]).cbrt();
    let m = (0.211_903_5 * c[0] + 0.680_699_55 * c[1] + 0.107_396_96 * c[2]).cbrt();
    let s = (0.088_302_46 * c[0] + 0.281_718_84 * c[1] + 0.629_978_7 * c[2]).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// The linear sRGB colour of an OKLab one (may lie outside 0 … 1).
fn from_oklab(c: [f32; 3]) -> Rgb {
    let l = (c[0] + 0.396_337_78 * c[1] + 0.215_803_76 * c[2]).powi(3);
    let m = (c[0] - 0.105_561_346 * c[1] - 0.063_854_17 * c[2]).powi(3);
    let s = (c[0] - 0.089_484_18 * c[1] - 1.291_485_5 * c[2]).powi(3);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

/// Hue (0 … 2π) of OKLab a, b.
fn hue(a: f32, b: f32) -> f32 {
    b.atan2(a).rem_euclid(std::f32::consts::TAU)
}

/// The hue of each colour, rising from red's (the last ones may pass 2π).
fn centres() -> &'static [f32; N] {
    static C: OnceLock<[f32; N]> = OnceLock::new();
    C.get_or_init(|| {
        let mut c = COLOURS.map(|(_, rgb)| {
            let o = oklab(rgb.map(srgb_to_linear));
            hue(o[1], o[2])
        });
        for i in 1..N {
            while c[i] < c[i - 1] {
                c[i] += std::f32::consts::TAU;
            }
        }
        c
    })
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The two colours a hue lies between: the lower one, and how much of the next
/// one (0 … 1) it has; and the hue distance between them.
fn between(h: f32) -> (usize, f32) {
    let c = centres();
    let h = if h < c[0] { h + std::f32::consts::TAU } else { h };
    let i = (1..N).rev().find(|&i| h >= c[i]).unwrap_or(0);
    (i, smoothstep((h - c[i]) / gap(i)))
}

/// The hue distance from colour `i` to the next one.
fn gap(i: usize) -> f32 {
    let c = centres();
    if i + 1 < N { c[i + 1] - c[i] } else { c[0] + std::f32::consts::TAU - c[i] }
}

/// How much a pixel of this chroma counts as coloured (0 … 1).
fn coloured(chroma: f32) -> f32 {
    smoothstep((chroma - GREY.0) / (GREY.1 - GREY.0))
}

/// How much of each colour the settings find in a viewable (sRGB) pixel: adds
/// up to 1 for a clear colour, to 0 for grey.
pub fn parts(c: Rgb) -> [f32; N] {
    let o = oklab(c.map(|v| srgb_to_linear(v.clamp(0.0, 1.0))));
    let k = coloured(o[1].hypot(o[2]));
    let (i, t) = between(hue(o[1], o[2]));
    let mut w = [0.0; N];
    w[i] += (1.0 - t) * k;
    w[(i + 1) % N] += t * k;
    w
}

/// The linear colour of this lightness, chroma and hue (its cosine and sine),
/// with less colour where a screen cannot show so much: hue and brightness stay,
/// where cutting the values off would change them.
fn from_lch(l: f32, chroma: f32, co: f32, s: f32) -> Rgb {
    let at = |c: f32| from_oklab([l, c * co, c * s]);
    let fits = |c: &Rgb| c.iter().all(|v| (-1e-4..=1.0001).contains(v));
    let mut out = at(chroma);
    if !fits(&out) {
        // Halving: eight steps leave less than 1/250 of the chroma.
        let (mut lo, mut hi) = (0.0, chroma);
        for _ in 0..8 {
            let c = 0.5 * (lo + hi);
            if fits(&at(c)) { lo = c } else { hi = c }
        }
        out = at(lo);
    }
    out.map(|v| v.clamp(0.0, 1.0))
}

/// The settings as the pixels need them: per colour the turn of the hue
/// (radians), the saturation and the brightness.
fn table(m: &Mixer) -> [[f32; 3]; N] {
    std::array::from_fn(|i| {
        let [h, s, l] = m[i].map(|v| if v.is_finite() { v.clamp(-1.0, 1.0) as f32 } else { 0.0 });
        [h * HUE_REACH * if h < 0.0 { gap((i + N - 1) % N) } else { gap(i) }, s, l]
    })
}

/// One linear pixel; None: not changed.
fn mix(c: Rgb, t: &[[f32; 3]; N]) -> Option<Rgb> {
    let [l, a, b] = oklab(c);
    let chroma = a.hypot(b);
    let k = coloured(chroma);
    if k <= 0.0 {
        return None;
    }
    let h = hue(a, b);
    let (i, w) = between(h);
    let j = (i + 1) % N;
    let [dh, ds, dl] = [0, 1, 2].map(|q| k * (t[i][q] * (1.0 - w) + t[j][q] * w));
    if dh == 0.0 && ds == 0.0 && dl == 0.0 {
        return None;
    }
    // Brightness: −1 is about 1½ stops darker; +1 as much brighter in the
    // middle, less towards white, so that bright colours do not run into it.
    let l2 = if dl < 0.0 { l * (0.5 * dl).exp2() } else { 1.0 - (1.0 - l.min(1.0)).powf((0.6 * dl).exp2()) };
    // The colour goes along with the brightness half the way: in full, a darker
    // blue sky looks grey; not at all, dark colours glow.
    let c2 = chroma * (1.0 + ds).max(0.0) * if l > 1e-6 { (l2 / l).sqrt() } else { 1.0 };
    let (s, co) = (h + dh).sin_cos();
    Some(from_lch(l2, c2, co, s))
}

/// The mixer on a viewable (sRGB, 0 … 1) image.
pub fn apply(img: &Img, m: &Mixer) -> Img {
    if !used(m) {
        return img.clone();
    }
    let t = table(m);
    let lin = Lut::new(|v| srgb_to_linear(v as f32) as f64);
    let enc = Lut::new(|v| linear_to_srgb(v as f32) as f64);
    img.map(move |c| mix(c.map(|v| lin.at(v)), &t).map_or(c, |o| o.map(|v| enc.at(v))))
}

/// The colour of a slider's rail at `v` (−1 … 1): what setting `kind` of
/// colour `i` to `v` makes of that colour.
pub fn rail(i: usize, kind: usize, v: f64) -> Rgb {
    // A little paler than the pure colour, so that more saturation shows too.
    let c = COLOURS[i].1.map(|x| 0.22 + 0.6 * x).map(srgb_to_linear);
    let mut t = [[0.0; 3]; N];
    let mut m = Mixer::default();
    m[i][kind] = v;
    // The paler colour's hue may lie a little beside its centre: all colours alike.
    t.fill(table(&m)[i]);
    mix(c, &t).unwrap_or(c).map(linear_to_srgb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image::{luminance, Image};

    fn one(c: Rgb, m: &Mixer) -> Rgb {
        apply(&Image::from_fn(1, 1, |_, _| c), m).at(0, 0)
    }
    fn set(i: usize, kind: usize, v: f64) -> Mixer {
        let mut m = Mixer::default();
        m[i][kind] = v;
        m
    }
    fn hue_deg(c: Rgb) -> f32 {
        let o = oklab(c.map(srgb_to_linear));
        hue(o[1], o[2]).to_degrees()
    }
    fn chroma(c: Rgb) -> f32 {
        let o = oklab(c.map(srgb_to_linear));
        o[1].hypot(o[2])
    }
    fn lightness(c: Rgb) -> f32 {
        oklab(c.map(srgb_to_linear))[0]
    }

    #[test]
    fn there_and_back() {
        for c in [[0.1, 0.5, 0.9], [1.0, 1.0, 1.0], [0.0, 0.2, 0.01], [0.9, 0.1, 0.1]] {
            let d = from_oklab(oklab(c));
            assert!((0..3).all(|k| (c[k] - d[k]).abs() < 2e-5), "{c:?} → {d:?}");
        }
        // White has no colour and lightness 1 (Ottosson's definition).
        let w = oklab([1.0; 3]);
        assert!((w[0] - 1.0).abs() < 1e-4 && w[1].abs() < 1e-4 && w[2].abs() < 1e-4, "{w:?}");
    }

    #[test]
    fn colours_in_order_and_each_its_own() {
        let c = centres();
        assert!(c.windows(2).all(|w| w[1] > w[0]) && c[N - 1] < c[0] + std::f32::consts::TAU, "{c:?}");
        for (i, (name, rgb)) in COLOURS.iter().enumerate() {
            let w = parts(*rgb);
            assert!(w[i] > 0.999, "{name}: {w:?}");
        }
        // The weights add up to 1 round the circle, and change without steps.
        let mut last = None;
        for d in 0..=3600 {
            let (i, t) = between((d as f32 / 10.0).to_radians().rem_euclid(std::f32::consts::TAU));
            let mut w = [0.0f32; N];
            w[i] += 1.0 - t;
            w[(i + 1) % N] += t;
            if let Some(l) = last {
                let l: [f32; N] = l;
                assert!((0..N).all(|k| (w[k] - l[k]).abs() < 0.02), "step at {d}: {l:?} → {w:?}");
            }
            last = Some(w);
        }
    }

    #[test]
    fn nothing_set_changes_nothing() {
        let img: Img = Image::from_fn(20, 20, |y, x| [y as f32 / 19.0, x as f32 / 19.0, 0.3]);
        assert_eq!(apply(&img, &Mixer::default()).px, img.px);
    }

    #[test]
    fn blue_leaves_the_others_alone() {
        let mut m = Mixer::default();
        m[5] = [0.5, -0.8, -0.7];
        for c in [[0.8, 0.2, 0.1], [0.5, 0.6, 0.2], [0.2, 0.7, 0.3], [0.5, 0.5, 0.5], [0.0; 3], [1.0; 3]] {
            assert_eq!(one(c, &m), c, "changed");
        }
        assert_ne!(one([0.2, 0.3, 0.8], &m), [0.2, 0.3, 0.8]);
    }

    #[test]
    fn each_setting_changes_only_its_own() {
        let sky = [0.30, 0.45, 0.80];
        // Brightness: hue stays, darker and brighter.
        for (v, sign) in [(-1.0, -1.0), (-0.3, -1.0), (0.4, 1.0), (1.0, 1.0)] {
            let o = one(sky, &set(5, LUM, v));
            assert!((lightness(o) - lightness(sky)) * sign > 0.02, "{v}: {o:?}");
            assert!((hue_deg(o) - hue_deg(sky)).abs() < 1.5, "{v}: hue {} → {}", hue_deg(sky), hue_deg(o));
        }
        // Saturation: brightness and hue stay.
        for v in [-0.9, -0.4, 0.3] {
            let o = one(sky, &set(5, SAT, v));
            assert!((lightness(o) - lightness(sky)).abs() < 0.01, "{v}");
            assert!((hue_deg(o) - hue_deg(sky)).abs() < 1.5, "{v}");
            assert!((chroma(o) / chroma(sky) - 1.0) * v.signum() as f32 > 0.2, "{v}: {}", chroma(o) / chroma(sky));
        }
        // Hue: brightness and colourfulness stay; + goes to purple, − to aqua.
        for v in [-0.5, 0.5] {
            let o = one(sky, &set(5, HUE, v));
            assert!((lightness(o) - lightness(sky)).abs() < 0.01 && (chroma(o) - chroma(sky)).abs() < 0.01, "{v}: {o:?}");
            assert!((hue_deg(o) - hue_deg(sky)) * v.signum() as f32 > 3.0, "{v}: {} → {}", hue_deg(sky), hue_deg(o));
        }
    }

    #[test]
    fn all_saturation_down_is_grey_of_the_same_brightness() {
        let m = [[0.0, -1.0, 0.0]; N];
        for c in [[0.9, 0.2, 0.1], [0.2, 0.3, 0.9], [0.1, 0.8, 0.3]] {
            let o = one(c, &m);
            assert!((o[0] - o[1]).abs() < 2e-3 && (o[1] - o[2]).abs() < 2e-3, "{o:?}");
            assert!((lightness(o) - lightness(c)).abs() < 2e-3);
        }
    }

    /// Any settings keep every colour inside 0 … 1, without NaN, and hues in order.
    #[test]
    fn extremes_stay_in_range() {
        for (h, s, l) in [(1.0, 1.0, 1.0), (-1.0, 1.0, -1.0), (1.0, -1.0, 1.0), (f64::NAN, 9.0, -9.0)] {
            let m = [[h, s, l]; N];
            let img: Img = Image::from_fn(64, 64, |y, x| [y as f32 / 63.0, x as f32 / 63.0, ((x + y) % 9) as f32 / 8.0]);
            assert!(apply(&img, &m).px.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
        }
        // One colour's hue turned fully does not fold the hues over each other.
        for i in 0..N {
            for v in [-1.0, 1.0] {
                let t = table(&set(i, HUE, v));
                let out: Vec<f32> = (0..720).map(|d| {
                    let h = centres()[0] + (d as f32 / 2.0).to_radians();
                    let (a, w) = between(h.rem_euclid(std::f32::consts::TAU));
                    h + t[a][0] * (1.0 - w) + t[(a + 1) % N][0] * w
                }).collect();
                assert!(out.windows(2).all(|w| w[1] >= w[0] - 1e-4), "{} {v}", COLOURS[i].0);
            }
        }
    }

    /// The colour noise of a grey night sky is hardly touched by strong settings.
    #[test]
    fn noise_of_a_grey_sky_stays() {
        use rand::{Rng, SeedableRng};
        let mut r = rand_chacha::ChaCha8Rng::seed_from_u64(3);
        let img = Img::from_vec(200, 200, (0..40_000).map(|_| [0.18, 0.18, 0.19].map(|v: f32| v + 0.02 * (r.gen::<f32>() + r.gen::<f32>() + r.gen::<f32>() - 1.5))).collect());
        let sd = |i: &Img| {
            let l: Vec<f64> = i.px.iter().map(|c| luminance(*c) as f64).collect();
            let m = l.iter().sum::<f64>() / l.len() as f64;
            (l.iter().map(|v| (v - m).powi(2)).sum::<f64>() / l.len() as f64).sqrt()
        };
        let o = apply(&img, &set(5, LUM, -1.0));
        assert!(sd(&o) < 1.25 * sd(&img), "brightness noise {:.5} → {:.5}", sd(&img), sd(&o));
    }

    /// In the whole chain: with the saturation at 0 the mixer sets how bright
    /// each colour comes out in black and white; it is part of a look, kept in
    /// presets and projects, and files without it still open.
    #[test]
    fn in_the_chain_and_in_files() {
        use crate::finish::{look_part, look_used, process, starting_point, FinishParams};
        let img: Img = Image::from_fn(4, 4, |_, x| if x < 2 { [0.3, 0.45, 0.8] } else { [0.7, 0.5, 0.3] });
        let run = |p: &FinishParams| process(&img, p, 1.0, &mut Default::default());
        let bw = FinishParams { saturation: 0.0, ..Default::default() };
        let dark = FinishParams { mixer: set(5, LUM, -1.0), ..bw.clone() };
        let (a, b) = (run(&bw), run(&dark));
        assert!(b.at(0, 0)[0] < 0.75 * a.at(0, 0)[0], "the blue did not get darker: {:?} → {:?}", a.at(0, 0), b.at(0, 0));
        assert_eq!(a.at(0, 3), b.at(0, 3), "the orange changed");
        assert!(look_used(&dark) && look_part(&dark).mixer == dark.mixer && starting_point(&dark).mixer == Mixer::default());
        let t = toml::to_string(&dark).unwrap();
        assert_eq!(toml::from_str::<FinishParams>(&t).unwrap(), dark);
        let old: String = t.lines().filter(|l| !l.starts_with("mixer")).collect::<Vec<_>>().join("\n");
        assert!(old.len() < t.len());
        assert_eq!(toml::from_str::<FinishParams>(&old).unwrap(), bw);
    }

    /// The rails show what the slider does: unchanged in the middle, and a
    /// clearly different colour at each end.
    #[test]
    fn rails() {
        for i in 0..N {
            for kind in [HUE, SAT, LUM] {
                let [a, b, c] = [-1.0, 0.0, 1.0].map(|v| rail(i, kind, v));
                let d = |p: Rgb, q: Rgb| (0..3).map(|k| (p[k] - q[k]).abs()).fold(0.0, f32::max);
                assert!(d(a, b) > 0.05 && d(c, b) > 0.05, "{} {kind}: {a:?} {b:?} {c:?}", COLOURS[i].0);
            }
        }
    }
}
