//! Post-processing engine (src/finish.rs): geometry, stretch curves, white
//! balance, curves, and that the preview copy matches the full image.

use panostitch::finish::{self as fin, Display, FinishParams, Measured, StretchMode};
use panostitch::image::{Image, Img};

/// A smooth test scene with a bluish cast and some "stars".
fn scene(h: usize, w: usize) -> Img {
    Image::from_fn(h, w, |y, x| {
        let g = 0.05 + 0.3 * (x as f32 / w as f32) + 0.1 * (y as f32 / h as f32);
        let star = if (x * 7 + y * 13) % 97 == 0 { 0.5 } else { 0.0 };
        [g * 0.8 + star, g * 0.9 + star, g * 1.2 + star]
    })
}

fn rising_0_to_1(f: impl Fn(f64) -> f64) {
    let mut last = -1.0;
    for i in 0..=1000 {
        let v = f(i as f64 / 1000.0);
        assert!(v >= last - 1e-9, "not rising at {i}: {v} < {last}");
        last = v;
    }
    assert!(f(0.0).abs() < 1e-6, "f(0) = {}", f(0.0));
    assert!((f(1.0) - 1.0).abs() < 1e-6, "f(1) = {}", f(1.0));
}

#[test]
fn turning_and_cropping() {
    let img = scene(60, 90);
    let mut p = FinishParams::default();
    p.quarter = 1;
    let t = fin::geometry(&img, &p);
    assert_eq!((t.w, t.h), (60, 90));
    // Turned clockwise: the old bottom-left corner is now top-left.
    assert_eq!(t.at(0, 0), img.at(59, 0));
    p.quarter = 0;
    p.crop = [0.1, 0.0, 0.1, 0.4];
    let c = fin::geometry(&img, &p);
    assert_eq!((c.w, c.h), (72, 36));
    assert_eq!(fin::output_size(90, 60, &p), (72, 36));
    // A fine rotation with the empty corners cut away leaves no black pixels.
    p.crop = [0.0; 4];
    p.angle = 7.0;
    let r = fin::geometry(&img, &p);
    assert!(r.px.iter().all(|c| c[1] > 0.0), "black corner left after auto crop");
    let (ow, oh) = fin::output_size(90, 60, &p);
    assert!((ow as i64 - r.w as i64).abs() <= 1 && (oh as i64 - r.h as i64).abs() <= 1, "{ow}×{oh} vs {}×{}", r.w, r.h);
}

#[test]
fn stretch_curves_rise_and_invert() {
    for b in [-1.0, -0.5, 0.0, 2.0, 10.0] {
        rising_0_to_1(fin::ghs(3.0, b, 0.1, 0.0, 1.0));
        rising_0_to_1(fin::ghs(5.0, b, 0.2, 0.05, 0.8));
    }
    // GHS stretches: the dark end is lifted.
    assert!(fin::ghs(3.0, 0.0, 0.0, 0.0, 1.0)(0.05) > 0.2);
    // A LUT and its inverse undo each other.
    let fwd = fin::Lut::new(fin::ghs(4.0, 1.0, 0.1, 0.0, 1.0));
    let inv = fwd.inverse();
    for i in 1..20 {
        let x = i as f32 / 20.0;
        assert!((inv.at(fwd.at(x)) - x).abs() < 0.01, "inverse at {x}");
    }
    // Asinh with "keep star colours" keeps the colour ratios.
    let mut p = FinishParams::for_input(true);
    p.stretch = StretchMode::Asinh;
    p.asinh = 200.0;
    let img = Image::filled(4, 4, [0.01f32, 0.02, 0.04]);
    let out = fin::process(&img, &p, 1.0, &mut Measured::default());
    let c = out.at(0, 0);
    assert!(c[2] > 0.1, "not stretched: {c:?}");
    assert!((c[1] / c[0] - 2.0).abs() < 0.05 && (c[2] / c[0] - 4.0).abs() < 0.1, "colour changed: {c:?}");
    // Inverse asinh darkens the middle instead.
    p.inverse = true;
    p.keep_colour = false;
    let mid = Image::filled(2, 2, [0.5f32; 3]);
    assert!(fin::process(&mid, &p, 1.0, &mut Measured::default()).at(0, 0)[0] < 0.2);
}

#[test]
fn curves_tone_and_white_balance() {
    // A curve through its points, no overshoot between them.
    let pts = vec![[0.0, 0.0], [0.25, 0.4], [0.75, 0.8], [1.0, 1.0]];
    let f = fin::curve_fn(&pts);
    for q in &pts {
        assert!((f(q[0]) - q[1]).abs() < 1e-9);
    }
    rising_0_to_1(&f);
    // Tone sliders at 0 change nothing; shadows lift the dark end.
    let p = FinishParams::default();
    let id = fin::tone_fn(&p);
    assert!((id(0.3) - 0.3).abs() < 1e-12);
    let mut p2 = p.clone();
    p2.shadows = 1.0;
    assert!(fin::tone_fn(&p2)(0.25) > 0.3);
    p2.shadows = -1.0;
    rising_0_to_1(fin::tone_fn(&p2));
    // A grey sample neutralises a colour cast: on a finished (sRGB) image and on linear data
    // (white balance runs before the stretch there).
    let neutral = |c: [f32; 3]| (c[0] - c[1]).abs() < 0.01 && (c[1] - c[2]).abs() < 0.01;
    for linear in [false, true] {
        let mut p = FinishParams::for_input(linear);
        p.unlinked = false;
        let img = Image::filled(8, 8, if linear { [0.02f32, 0.03, 0.05] } else { [0.3f32, 0.4, 0.6] });
        let prepared = fin::prepare(&img, &p);
        p.wb = fin::sample_wb(&prepared, (2.0, 2.0), (6.0, 6.0), !linear).expect("sample");
        let c = fin::process(&img, &p, 1.0, &mut Measured::default()).at(4, 4);
        assert!(neutral(c), "linear {linear}: not neutral: {c:?}");
    }
    // Outside the image: no sample.
    assert!(fin::sample_wb(&Image::filled(4, 4, [0.5f32; 3]), (10.0, 10.0), (12.0, 12.0), true).is_none());
    // Compare's starting point keeps the turn and the stretch, drops the rest.
    let mut p = FinishParams::for_input(true);
    p.quarter = 1;
    p.stretch = StretchMode::Ghs;
    p.ghs_sp = 0.1;
    p.saturation = 1.5;
    p.wb = [1.2, 1.0, 0.8];
    let sp = fin::starting_point(&p);
    assert_eq!((sp.quarter, sp.stretch, sp.ghs_sp, sp.saturation, sp.wb), (1, StretchMode::Ghs, 0.1, 1.0, [1.0; 3]));
}

#[test]
fn preview_matches_full_image() {
    let full = scene(400, 600);
    let scale = 0.25;
    let small = panostitch::image::resize(&full, scale);
    let mut p = FinishParams::for_input(true);
    p.neutral_bg = true;
    p.contrast = 0.3;
    p.saturation = 1.3;
    p.noise = 0.5;
    let mut m = Measured::default();
    let a = fin::process(&small, &p, scale, &mut m);
    assert!(m.stretch.is_some() && m.bg.is_some());
    let b = fin::process(&full, &p, 1.0, &mut m);
    let b_small = panostitch::image::resize(&b, scale);
    let mean = |img: &Img| img.px.iter().map(|c| (c[0] + c[1] + c[2]) as f64 / 3.0).sum::<f64>() / img.len() as f64;
    assert!((mean(&a) - mean(&b_small)).abs() < 0.02, "preview {} vs full {}", mean(&a), mean(&b_small));
    // Export size: longest side as asked.
    p.long_edge = 300;
    let e = fin::export_size(&b, &p);
    assert_eq!(e.w.max(e.h), 300);
}

#[test]
fn display_modes_change_only_the_view() {
    let img = scene(50, 80).map(|c| c.map(|v| v.min(1.0) * 0.2));
    for d in Display::ALL {
        let v = fin::display(&img, d);
        assert_eq!((v.w, v.h), (img.w, img.h));
        assert!(v.px.iter().all(|c| c.iter().all(|x| (0.0..=1.0).contains(x))), "{d:?} out of range");
    }
    assert_eq!(fin::display(&img, Display::Linear), img);
    let mean = |img: &Img| img.px.iter().map(|c| c[1] as f64).sum::<f64>() / img.len() as f64;
    assert!(mean(&fin::display(&img, Display::AutoStretch)) > mean(&img));
}

#[test]
fn source_point_undoes_geometry() {
    // Every pixel holds its own position, so the output shows where it came from.
    let (w, h) = (90usize, 60usize);
    let img: Img = Image::from_fn(h, w, |y, x| [x as f32, y as f32, 0.0]);
    for quarter in 0..4u8 {
        for flip_h in [false, true] {
            for angle in [0.0, 6.0] {
                let p = FinishParams { quarter, flip_h, angle, crop: [0.1, 0.05, 0.0, 0.2], ..FinishParams::default() };
                let out = fin::geometry(&img, &p);
                assert_eq!(fin::geometry_size(w, h, &p), (out.w, out.h));
                for (y, x) in [(2usize, 3usize), (out.h / 2, out.w / 2), (out.h - 3, out.w - 4)] {
                    let (sx, sy) = fin::source_point(w, h, &p, x as f64 + 0.5, y as f64 + 0.5);
                    let c = out.at(y, x);
                    assert!((sx - 0.5 - c[0] as f64).abs() < 0.02 && (sy - 0.5 - c[1] as f64).abs() < 0.02, "q{quarter} flip {flip_h} {angle}°: ({x},{y}) → ({sx:.2},{sy:.2}), holds {c:?}");
                }
            }
        }
    }
}

#[test]
fn sky_and_foreground_looks() {
    use panostitch::finish::Local;
    let img = Image::filled(60, 90, [0.4f32; 3]);
    let mut local = Local { mask: Local::empty_mask(90, 60), ..Local::default() };
    assert!(!local.used(), "no look yet");
    // Sky: the top half of the source image, made darker; the foreground brighter.
    let (mh, mw) = (local.mask.h, local.mask.w);
    for y in 0..mh / 2 {
        for x in 0..mw {
            local.mask.set(y, x, 1.0);
        }
    }
    local.sky.exposure = -1.0;
    local.ground.shadows = 1.0;
    assert!(local.used());
    let p = FinishParams::default();
    let out = fin::with_local(img.clone(), 90, 60, &p, &local, 1.0);
    assert!(out.at(5, 45)[0] < 0.3, "sky not darker: {:?}", out.at(5, 45));
    assert!(out.at(55, 45)[0] > 0.45, "foreground not brighter: {:?}", out.at(55, 45));
    // Turned upside down, the mask goes with the image: the sky is now at the bottom.
    let p = FinishParams { quarter: 2, ..FinishParams::default() };
    let turned = fin::with_local(fin::geometry(&img, &p), 90, 60, &p, &local, 1.0);
    assert!(turned.at(55, 45)[0] < 0.3 && turned.at(5, 45)[0] > 0.45, "mask did not turn with the image");
    // A grey mask blends: half-grey rows get half of each look.
    for y in 0..mh {
        for x in 0..mw {
            local.mask.set(y, x, if y < mh / 2 { 1.0 } else { 0.5 });
        }
    }
    let grey = fin::with_local(img, 90, 60, &FinishParams::default(), &local, 1.0);
    let mid = grey.at(55, 45)[0];
    assert!(mid > out.at(5, 45)[0] + 0.02 && mid < out.at(55, 45)[0] - 0.02, "grey not in between: {mid}");
}

#[test]
fn fisheye_circle_found() {
    // A lit disc (radius 50 at (82, 60)) in a dark 160 × 120 frame, with a dark tree line at its rim.
    let img: Img = Image::from_fn(120, 160, |y, x| {
        let d = ((x as f64 - 82.0).powi(2) + (y as f64 - 60.0).powi(2)).sqrt();
        if d > 50.0 { [0.002; 3] } else if d > 46.0 && y > 80 { [0.01; 3] } else { [0.08, 0.09, 0.12] }
    });
    let (cx, cy, r) = fin::fisheye_circle(&img).expect("circle");
    assert!((cx * 160.0 - 82.0).abs() < 3.0 && (cy * 160.0 - 60.0).abs() < 3.0 && (r * 160.0 - 50.0).abs() < 3.0, "{cx} {cy} {r}");
    let m = fin::circle_mask(120, 160, 160, 120, cx, cy, r * 0.5, 0.0);
    assert!(m.at(60, 82) == 1.0 && m.at(60, 30) == 0.0 && m.at(5, 5) == 0.0);
    // A soft edge: grey around the rim, a gradient from inside out.
    let soft = fin::circle_mask(120, 160, 160, 120, cx, cy, r * 0.5, 0.5);
    let rim = soft.at(60, (82.0 + 25.0) as usize);
    assert!(soft.at(60, 82) == 1.0 && rim > 0.2 && rim < 0.8 && soft.at(5, 5) == 0.0, "rim {rim}");
    // An ordinary frame (no dark corners): no circle.
    assert!(fin::fisheye_circle(&Image::filled(120, 160, [0.1f32; 3])).is_none());
}

/// White balance must survive the automatic stretch that measures each colour
/// on its own (the default for stacks): temperature, tint and a sampled grey
/// change the colour of the result instead of being measured away.
#[test]
fn white_balance_survives_per_colour_auto_stretch() {
    // A dark, linear "stack" with a colour cast.
    let img = scene(80, 120).map(|c| c.map(|v| v * 0.08));
    let mean = |x: &Img| -> [f64; 3] { [0, 1, 2].map(|k| x.px.iter().map(|p| p[k] as f64).sum::<f64>() / x.px.len() as f64) };
    for unlinked in [true, false] {
        let base = FinishParams { stretch: StretchMode::MtfAuto, unlinked, ..FinishParams::default() };
        let r0 = mean(&fin::process(&img, &base, 1.0, &mut Measured::default()));
        let warm = mean(&fin::process(&img, &FinishParams { temperature: 0.8, ..base.clone() }, 1.0, &mut Measured::default()));
        let magenta = mean(&fin::process(&img, &FinishParams { tint: 0.8, ..base.clone() }, 1.0, &mut Measured::default()));
        let sampled = mean(&fin::process(&img, &FinishParams { wb: [1.4, 1.0, 0.7], ..base.clone() }, 1.0, &mut Measured::default()));
        let rb = |m: [f64; 3]| m[0] / m[2];
        let g = |m: [f64; 3]| m[1] / (m[0] + m[2]) * 2.0;
        assert!(rb(warm) > rb(r0) * 1.15, "unlinked={unlinked}: warmer temperature had no effect: R/B {:.3} → {:.3}", rb(r0), rb(warm));
        assert!(g(magenta) < g(r0) * 0.9, "unlinked={unlinked}: magenta tint had no effect: G {:.3} → {:.3}", g(r0), g(magenta));
        assert!(rb(sampled) > rb(r0) * 1.15, "unlinked={unlinked}: sampled white balance had no effect: R/B {:.3} → {:.3}", rb(r0), rb(sampled));
    }
}

/// Temperature, tint and sharpening go far enough to fix a badly coloured
/// picture: a grey lit by tungsten (3200 K) light comes out grey again at
/// 3200 K, the scales map to their sliders and back, and the ends are strong.
#[test]
fn strong_white_balance_and_sharpening() {
    // The slider scales: 0 = no change, the ends = the ends of the kelvin scale.
    assert_eq!(fin::temperature_from_slider(0.0), 0.0);
    assert!((fin::temperature_kelvin(fin::temperature_from_slider(-100.0)) - fin::KELVIN_RANGE.0).abs() < 1.0);
    assert!((fin::temperature_kelvin(fin::temperature_from_slider(100.0)) - fin::KELVIN_RANGE.1).abs() < 5.0);
    assert!((fin::temperature_kelvin(0.0) - fin::NEUTRAL_KELVIN).abs() < 0.01);
    for s in [-100.0, -37.0, 0.0, 12.5, 100.0] {
        assert!((fin::temperature_to_slider(fin::temperature_from_slider(s)) - s).abs() < 1e-9, "{s}");
        assert!((fin::tint_to_slider(fin::tint_from_slider(s)) - s).abs() < 1e-9, "{s}");
    }
    for k in [2000.0, 3200.0, 5500.0, 6500.0, 10000.0, 25000.0] {
        assert!((fin::temperature_kelvin(fin::temperature_from_kelvin(k)) - k).abs() < 0.5, "{k}");
    }
    // Way beyond the ends: clamped, not wrapped.
    assert!(fin::temperature_kelvin(-100.0) >= fin::KELVIN_RANGE.0 - 0.5 && fin::temperature_kelvin(100.0) <= fin::KELVIN_RANGE.1 + 0.5);

    // A grey under 3200 K tungsten light (linear [0.30, 0.164, 0.059]), finished (sRGB, no stretch).
    let tungsten = Image::filled(20, 30, [0.584f32, 0.443, 0.268]);
    let base = FinishParams { stretch: StretchMode::Off, ..FinishParams::default() };
    let rb = |p: &FinishParams| {
        let o = fin::process(&tungsten, p, 1.0, &mut Measured::default());
        let c = o.at(10, 15);
        c[0] / c[2]
    };
    let cast = rb(&base);
    let fixed = rb(&FinishParams { temperature: fin::temperature_from_kelvin(3200.0), ..base.clone() });
    assert!(cast > 2.0, "{cast}");
    assert!((fixed - 1.0).abs() < 0.1, "3200 K did not take the cast out: R/B {cast:.2} → {fixed:.2}");
    // The old ends (±1) were far weaker than the new ones.
    let old_end = rb(&FinishParams { temperature: -1.0, ..base.clone() });
    let new_end = rb(&FinishParams { temperature: fin::temperature_from_slider(-100.0), ..base.clone() });
    assert!(new_end < old_end * 0.3, "cool end not stronger: {old_end:.2} → {new_end:.2}");
    // Tint: a strong green cast (green twice red and blue in linear light),
    // beyond the old end (+1), taken out well before the new end.
    let green = Image::filled(20, 30, [0.4f32, 0.55, 0.4]);
    let g = |p: &FinishParams| {
        let c = fin::process(&green, p, 1.0, &mut Measured::default()).at(10, 15);
        c[1] / c[0]
    };
    assert!(g(&FinishParams { tint: 1.0, ..base.clone() }) > 1.15, "the old end already fixed it");
    assert!(g(&FinishParams { tint: fin::tint_from_slider(100.0), ..base.clone() }) < 0.9, "the magenta end does not take out a strong green cast");

    // Sharpening at the new top (5) brings out an edge more than the old top (2).
    let edge = Image::from_fn(40, 40, |_, x| if x < 20 { [0.3f32; 3] } else { [0.5; 3] });
    let over = |a: f64| {
        let o = fin::process(&edge, &FinishParams { sharpen: a, sharpen_radius: 2.0, ..base.clone() }, 1.0, &mut Measured::default());
        o.at(20, 21)[0] - o.at(20, 30)[0]
    };
    assert!(over(5.0) > over(2.0) * 2.0, "sharpen 5 not much stronger than 2: {} vs {}", over(5.0), over(2.0));
}

/// A deterministic pattern of fine detail on a smooth scene (0 … 1).
fn detail_scene(h: usize, w: usize) -> Img {
    Image::from_fn(h, w, |y, x| {
        let base = 0.2 + 0.4 * (x as f32 / w as f32);
        let fine = if ((x / 3) + (y / 3)) % 2 == 0 { 0.04 } else { -0.04 };
        let v = base + fine;
        [v, v * 0.95, v * 0.9]
    })
}

/// Spread of `img` around its blurred self: how much fine structure it has.
fn fine_energy(img: &Img) -> f64 {
    let l = img.luminance();
    let b = panostitch::image::blur(&l, 4.0);
    l.px.iter().zip(&b.px).map(|(a, c)| ((a - c) as f64).powi(2)).sum::<f64>() / l.len() as f64
}

/// Texture brings fine detail out (positive) or smooths it (negative); clarity
/// raises larger-scale contrast; dehaze takes a haze veil off and adds one.
#[test]
fn texture_clarity_dehaze() {
    let img = detail_scene(240, 360);
    let base = FinishParams::default();
    let run = |p: &FinishParams| fin::process(&img, p, 1.0, &mut Measured::default());
    let e0 = fine_energy(&run(&base));
    let up = fine_energy(&run(&FinishParams { texture: 1.0, ..base.clone() }));
    let down = fine_energy(&run(&FinishParams { texture: -1.0, ..base.clone() }));
    assert!(up > e0 * 1.3 && down < e0 * 0.7, "texture: {down:.6} < {e0:.6} < {up:.6}");
    // Clarity: a soft step gets steeper around it.
    let step = Image::from_fn(120, 360, |_, x| {
        let t = ((x as f32 - 180.0) / 3.0).tanh() * 0.15 + 0.5;
        [t, t, t]
    });
    let s = |p: &FinishParams| {
        let o = fin::process(&step, p, 1.0, &mut Measured::default());
        o.at(60, 186)[0] - o.at(60, 174)[0]
    };
    assert!(s(&FinishParams { clarity: 1.0, ..base.clone() }) > s(&base) * 1.15, "clarity did not raise the contrast across the edge");
    assert!(s(&FinishParams { clarity: -1.0, ..base.clone() }) < s(&base) * 0.95, "negative clarity did not soften");
    // Dehaze: a scene under a grey veil gets its dark parts back; negative adds a veil.
    let scene = detail_scene(240, 360).map(|c| c.map(|v| (v - 0.15).max(0.0)));
    let veiled = scene.map(|c| c.map(|v| v * 0.6 + 0.35));
    let dark = |o: &Img| o.px.iter().map(|c| c[0]).fold(f32::MAX, f32::min);
    let clear = fin::process(&veiled, &FinishParams { dehaze: 1.0, ..base.clone() }, 1.0, &mut Measured::default());
    assert!(dark(&clear) < dark(&veiled) - 0.15, "dehaze left the veil: darkest {} → {}", dark(&veiled), dark(&clear));
    let hazy = fin::process(&scene, &FinishParams { dehaze: -1.0, ..base.clone() }, 1.0, &mut Measured::default());
    assert!(dark(&hazy) > dark(&scene) + 0.05, "negative dehaze added no veil");
    // The preview (a quarter of the size) looks like the full image.
    let p = FinishParams { texture: 0.6, clarity: 0.6, dehaze: 0.5, ..base.clone() };
    let small = panostitch::image::resize(&veiled, 0.25);
    let a = fin::process(&small, &p, 0.25, &mut Measured::default());
    let b = panostitch::image::resize(&fin::process(&veiled, &p, 1.0, &mut Measured::default()), 0.25);
    let mean = |x: &Img| x.px.iter().map(|c| c[0] as f64).sum::<f64>() / x.len() as f64;
    assert!((mean(&a) - mean(&b)).abs() < 0.03, "preview {} vs full {}", mean(&a), mean(&b));
    // Sky / foreground looks carry them too.
    assert!(fin::look_used(&FinishParams { dehaze: 0.3, ..base.clone() }) && fin::look_part(&p).clarity == 0.6);
}

/// Masks 3 … 5: each applies its own look where it is painted, on top of sky and foreground.
#[test]
fn extra_masks() {
    use panostitch::finish::{Local, Mask};
    let img = Image::filled(60, 90, [0.4f32; 3]);
    let mut local = Local { mask: Local::empty_mask(90, 60), ..Local::default() };
    local.fit_extra();
    assert!(!local.used());
    let (mh, mw) = (local.mask.h, local.mask.w);
    // Mask 3: the left third, darker; nothing else.
    local.extra[0].mask = Mask::from_fn(mh, mw, |_, x| if x < mw / 3 { 1.0 } else { 0.0 });
    assert!(!local.used(), "a mask without a look does nothing");
    local.extra[0].look.exposure = -1.0;
    assert!(local.used() && !local.base_used());
    let out = fin::with_local(img.clone(), 90, 60, &FinishParams::default(), &local, 1.0);
    assert!(out.at(30, 5)[0] < 0.3 && (out.at(30, 80)[0] - 0.4).abs() < 0.01, "{:?} {:?}", out.at(30, 5), out.at(30, 80));
    // With a sky look as well: mask 3 comes on top of it.
    local.mask = Mask::from_fn(mh, mw, |y, _| if y < mh / 2 { 1.0 } else { 0.0 });
    local.sky.exposure = 0.5;
    let both = fin::with_local(img, 90, 60, &FinishParams::default(), &local, 1.0);
    let (sky_only, sky_and_3) = (both.at(5, 80)[0], both.at(5, 5)[0]);
    assert!(sky_only > 0.45 && sky_and_3 < sky_only - 0.1, "{sky_only} {sky_and_3}");
}

/// Fisheye mode: no look outside the circle; background extraction and the
/// automatic stretch look inside only; black outside when asked; the circle
/// follows turning and cropping.
#[test]
fn fisheye_mode() {
    use panostitch::finish::{Local, Mask};
    let (w, h) = (120usize, 80usize);
    // A linear all-sky frame: a lit disc (radius 36 at (60, 40)) with a gradient, dark corners.
    let disc = Image::from_fn(h, w, |y, x| {
        let d = ((x as f64 - 60.0).powi(2) + (y as f64 - 40.0).powi(2)).sqrt();
        if d > 36.0 { [0.002f32; 3] } else { let g = 0.03 + 0.04 * (x as f32 / w as f32); [g, g, g] }
    });
    let (cx, cy, r) = fin::fisheye_circle(&disc).expect("circle");
    let fe = Some([cx, cy, r]);
    // Inside weight: 1 in the middle, 0 in the corners; it follows a quarter turn and a crop.
    let p = FinishParams { fisheye: fe, ..FinishParams::default() };
    let wt = fin::inside_weight(w, h, &p, w, h).unwrap();
    assert!(wt.at(40, 60) > 0.99 && wt.at(2, 2) < 0.01);
    let turned = FinishParams { quarter: 1, crop: [0.1, 0.0, 0.0, 0.0], ..p.clone() };
    let (gw, gh) = fin::geometry_size(w, h, &turned);
    let wt2 = fin::inside_weight(w, h, &turned, gw, gh).unwrap();
    let (gx, gy) = fin::geometry_point(w, h, &turned, 60.0, 40.0);
    assert!(wt2.at(gy as usize, gx as usize) > 0.99, "the centre moved: {gx} {gy}");
    for (x, y) in [(3.0, 7.0), (100.0, 20.0), (55.5, 70.25)] {
        let (a, b) = fin::geometry_point(w, h, &turned, x, y);
        let (sx, sy) = fin::source_point(w, h, &turned, a, b);
        assert!((sx - x).abs() < 1e-6 && (sy - y).abs() < 1e-6, "geometry_point does not undo source_point at {x} {y}");
    }
    // Looks only inside: an all-sky mask with a dark sky look leaves the corners alone.
    let shown = Image::filled(h, w, [0.5f32; 3]);
    let mut local = Local { mask: Local::empty_mask(w, h), ..Local::default() };
    local.mask = Mask::from_fn(local.mask.h, local.mask.w, |_, _| 1.0);
    local.sky.exposure = -1.0;
    let out = fin::with_local(shown, w, h, &p, &local, 1.0);
    assert!(out.at(40, 60)[0] < 0.4 && (out.at(2, 2)[0] - 0.5).abs() < 1e-4, "{:?} {:?}", out.at(40, 60), out.at(2, 2));
    // Background extraction inside the circle: the gradient goes, the corners stay as they were.
    let bp = FinishParams { stretch: StretchMode::MtfAuto, bg_extraction: true, fisheye: fe, ..FinishParams::default() };
    let pre = fin::prepare(&disc, &bp);
    let spread = |img: &Img| {
        let v: Vec<f32> = (30..50).flat_map(|y| (35..85).map(move |x| (y, x))).map(|(y, x)| img.at(y, x)[0]).collect();
        v.iter().cloned().fold(f32::MIN, f32::max) - v.iter().cloned().fold(f32::MAX, f32::min)
    };
    assert!(spread(&pre) < spread(&disc) * 0.5, "gradient left inside: {} → {}", spread(&disc), spread(&pre));
    assert!((pre.at(1, 1)[0] - 0.002).abs() < 1e-6, "the corner changed: {}", pre.at(1, 1)[0]);
    // RBF as well.
    let pre_rbf = fin::prepare(&disc, &FinishParams { bg_rbf: true, ..bp.clone() });
    assert!((pre_rbf.at(1, 1)[0] - 0.002).abs() < 1e-6);
    // Black outside.
    let black = fin::prepare(&disc, &FinishParams { fisheye_black: true, ..bp.clone() });
    assert_eq!(black.at(1, 1), [0.0; 3]);
    // The automatic stretch measured inside: the sky gets the target brightness
    // whatever the corners are (here brighter than the sky, as a lit rim would be).
    let bright_corners = Image::from_fn(h, w, |y, x| if wt.at(y, x) < 0.5 { [0.2f32; 3] } else { disc.at(y, x) });
    let sp = FinishParams { stretch: StretchMode::MtfAuto, target: 0.25, ..FinishParams::default() };
    let sky = |p: &FinishParams| fin::process(&bright_corners, p, 1.0, &mut Measured::default()).at(40, 60)[0];
    let (with, without) = (sky(&FinishParams { fisheye: fe, ..sp.clone() }), sky(&sp));
    assert!((with - 0.25).abs() < 0.08 && without < with - 0.05, "sky {with} in fisheye mode, {without} without");
}
