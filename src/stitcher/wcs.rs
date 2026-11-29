//! Sky coordinates of a saved panorama as a FITS World Coordinate System
//! (Calabretta & Greisen 2002, "Representations of celestial coordinates in
//! FITS"), so astronomy programs (Siril, PixInsight, astropy, DS9…) show the
//! right ascension and declination of every pixel.
//!
//! Every projection of the program is one of the standard FITS projections
//! (TAN, STG, SIN, ARC, ZEA, CAR, CYP, MER, AIT, MOL), some with the view
//! turned first (little planet, tunnel) or the axes swapped (the transverse
//! ones), so the coordinates are exact for the projection; how well they fit
//! the sky is the fit of the sky's rotation (see `sky_grid::fit`).
//!
//! Directions in the panorama's view: X right, Y down, Z forward; output point
//! (u, v) = f · (a, b) with (a, b) = `proj_forward(direction)`; the sky's
//! rotation R turns a catalogue direction (equatorial, J2000) into the view.

use super::render::Projection;
use crate::io::fits::Card;
use nalgebra::{Matrix3, Vector3};

type M3 = Matrix3<f64>;
type V3 = Vector3<f64>;

const R0: f64 = 180.0 / std::f64::consts::PI;

/// How a projection is written in FITS: its code, whether it is zenithal
/// (reference point at the native pole) or cylindrical-like (at native
/// longitude and latitude 0), the turn applied to a view direction before it,
/// whether the two image axes are swapped, and its PV2 parameters.
struct Kind {
    code: &'static str,
    zenithal: bool,
    turn: M3,
    swap: bool,
    pv: &'static [(u8, f64)],
}

fn kind(p: Projection) -> Kind {
    use Projection::*;
    let id = M3::identity();
    // LittlePlanet projects (X, −Z, Y) stereographically, Tunnel (X, Z, −Y).
    let planet = M3::new(1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0);
    let tunnel = M3::new(1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, 0.0);
    // The transverse projections are the upright ones of (Y, −X, Z), with (a, b) → (b, −a).
    let transverse = M3::new(0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0);
    // CYP with μ = 0, λ = 1 is the central cylindrical projection (y = tan θ).
    const CYP: &[(u8, f64)] = &[(1, 0.0), (2, 1.0)];
    let k = |code, zenithal, turn, swap, pv| Kind { code, zenithal, turn, swap, pv };
    match p {
        Rectilinear => k("TAN", true, id, false, &[]),
        Stereographic => k("STG", true, id, false, &[]),
        LittlePlanet => k("STG", true, planet, false, &[]),
        Tunnel => k("STG", true, tunnel, false, &[]),
        Orthographic => k("SIN", true, id, false, &[]),
        Fisheye => k("ARC", true, id, false, &[]),
        FisheyeEquisolid => k("ZEA", true, id, false, &[]),
        Spherical => k("CAR", false, id, false, &[]),
        Cylindrical => k("CYP", false, id, false, CYP),
        Mercator => k("MER", false, id, false, &[]),
        Hammer => k("AIT", false, id, false, &[]),
        Mollweide => k("MOL", false, id, false, &[]),
        TransverseCylindrical => k("CYP", false, transverse, true, CYP),
        TransverseMercator => k("MER", false, transverse, true, &[]),
    }
}

/// From a (turned) view direction to the projection's native frame (x towards
/// the native reference point of cylindrical projections, z the native pole).
/// Native longitude grows to the left as seen from inside, as on the sky, so
/// with east to the left (CD1_1 < 0) the picture is not mirrored.
fn native(zenithal: bool) -> M3 {
    if zenithal {
        // (X, Y, Z) → (Y, −X, Z): the view axis is the native pole.
        M3::new(0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0)
    } else {
        // (X, Y, Z) → (Z, −X, −Y): the view axis is native (0, 0), up is the native pole.
        M3::new(0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0, -1.0, 0.0)
    }
}

fn lon_lat(v: &V3) -> (f64, f64) {
    let v = v.normalize();
    (v[1].atan2(v[0]).to_degrees(), v[2].clamp(-1.0, 1.0).asin().to_degrees())
}

/// Where a saved panorama sits in the output plane: output point (u, v) of
/// its pixel centre (column, row; 0-based, row 0 at the top) is
/// ((column + 0.5) / scale + umin − 0.5, (row + 0.5) / scale + vmin − 0.5).
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub f: f64,
    pub scale: f64,
    pub umin: f64,
    pub vmin: f64,
    /// Height in pixels (FITS counts rows from the bottom).
    pub h: usize,
}

/// The WCS header cards of a panorama in projection `p` whose view shows a
/// catalogue direction s at R·s. `note`: how the rotation was found (a comment).
pub fn panorama_cards(p: Projection, r: &M3, fr: Frame, note: &str) -> Vec<Card> {
    let k = kind(p);
    let q = native(k.zenithal) * k.turn * r; // sky → native
    let n_ref = if k.zenithal { V3::z() } else { V3::x() };
    let (ra0, dec0) = lon_lat(&(q.transpose() * n_ref));
    let (lonpole, _) = lon_lat(&(q * V3::z()));
    let (_, latpole) = lon_lat(&(q.transpose() * V3::z()));
    // FITS pixel (1-based, rows from the bottom) → (a, b):
    // a = (p1 − c1) / (f·scale), b = −(p2 − c2) / (f·scale).
    let c1 = 0.5 - fr.scale * (fr.umin - 0.5);
    let c2 = fr.h as f64 + 0.5 + fr.scale * (fr.vmin - 0.5);
    let d = R0 / (fr.f * fr.scale);
    // Intermediate coordinates (x, y) = −R0 · (a, b), or −R0 · (b, −a) when swapped.
    let cd = if k.swap { [[0.0, d], [d, 0.0]] } else { [[-d, 0.0], [0.0, d]] };
    let ra0 = ra0.rem_euclid(360.0);
    let mut v = vec![
        Card::comment("Sky coordinates (WCS) fitted by PanoStitch from plate-solved photos."),
        Card::comment(note),
        Card::int("WCSAXES", 2, "two celestial axes"),
        Card::text("CTYPE1", &format!("RA---{}", k.code), "right ascension"),
        Card::text("CTYPE2", &format!("DEC--{}", k.code), "declination"),
        Card::text("CUNIT1", "deg", ""),
        Card::text("CUNIT2", "deg", ""),
        Card::num("CRPIX1", c1, "reference pixel"),
        Card::num("CRPIX2", c2, "reference pixel"),
        Card::num("CRVAL1", ra0, "[deg] RA at the reference pixel"),
        Card::num("CRVAL2", dec0, "[deg] Dec at the reference pixel"),
        Card::num("CD1_1", cd[0][0], ""),
        Card::num("CD1_2", cd[0][1], ""),
        Card::num("CD2_1", cd[1][0], ""),
        Card::num("CD2_2", cd[1][1], ""),
        Card::num("LONPOLE", lonpole, "[deg] native longitude of the celestial pole"),
        Card::num("LATPOLE", latpole, "[deg] celestial latitude of the native pole"),
    ];
    for &(m, val) in k.pv {
        v.push(Card::num(&format!("PV2_{m}"), val, ""));
    }
    v.push(Card::text("RADESYS", "ICRS", ""));
    v.push(Card::num("EQUINOX", 2000.0, ""));
    v
}

/// The WCS cards of a single photo solved on the star catalogue (a stacked
/// frame): the gnomonic projection (TAN) with the solution's lens distortion
/// as SIP polynomials (Shupe et al. 2005), pixel → sky (A, B) and back (AP, BP).
pub fn photo_cards(sol: &super::solve::Solution, note: &str) -> Vec<Card> {
    let (h, w) = sol.size;
    let (cx, cy) = ((w as f64 + 1.0) / 2.0, (h as f64 + 1.0) / 2.0);
    // A camera ray (x right, y down, z forward) points at r · ray: the view of a
    // rectilinear "panorama" of one photo, its output point the ideal pixel − centre.
    let fr = Frame { f: sol.f, scale: 1.0, umin: 1.0 - cx, vmin: 1.0 - cy, h };
    let mut v = panorama_cards(Projection::Rectilinear, &sol.r.transpose(), fr, note);
    for c in v.iter_mut() {
        if c.key == "CTYPE1" || c.key == "CTYPE2" {
            *c = Card::text(&c.key, &format!("{}-SIP", c.value.trim_matches('\'')), &c.comment);
        }
    }
    // Radial distortion about the centre (= CRPIX): observed = ideal · (1 + k1 ρ / f²), ρ = r².
    // AP / BP (ideal → observed) are exact; A / B (observed → ideal) a least-squares fit
    // of ideal = observed · (1 + a1 ρ + … + a4 ρ⁴) over the frame.
    let k = sol.k1 / (sol.f * sol.f);
    let lens = super::render::Lens::new(sol.k1, 0.0, sol.f);
    let rmax2 = cx * cx + cy * cy;
    // Fitted in units of the corner radius (well conditioned), then scaled back.
    let (mut m, mut b) = (nalgebra::Matrix4::<f64>::zeros(), nalgebra::Vector4::<f64>::zeros());
    for i in 1..=90 {
        let t = i as f64 / 90.0;
        let rho = rmax2 * t;
        let (ix, _) = super::render::undistort(cx + rho.sqrt(), cy, [cx, cy], lens);
        let g = (ix - cx) / rho.sqrt() - 1.0; // ideal / observed − 1
        let row = nalgebra::Vector4::new(t, t * t, t * t * t, t * t * t * t);
        m += row * row.transpose();
        b += row * g;
    }
    let a = m.try_inverse().map(|mi| mi * b).unwrap_or_default();
    let a: Vec<f64> = (0..4).map(|n| a[n] / rmax2.powi(n as i32 + 1)).collect();
    v.push(Card::int("A_ORDER", 9, "SIP: observed pixel to ideal"));
    v.push(Card::int("B_ORDER", 9, ""));
    // u · Σ a_n (u² + v²)^n, and the same for v: the binomial terms of each power.
    let binom = |n: i32, j: i32| (1..=j).fold(1.0, |acc, k| acc * (n - k + 1) as f64 / k as f64);
    for (n, &an) in a.iter().enumerate() {
        let n = n as i32 + 1;
        for j in 0..=n {
            let c = an * binom(n, j);
            let (p, q) = (2 * j + 1, 2 * (n - j)); // u^(2j+1) v^(2(n−j))
            v.push(Card::num(&format!("A_{p}_{q}"), c, ""));
            v.push(Card::num(&format!("B_{q}_{p}"), c, ""));
        }
    }
    v.push(Card::int("AP_ORDER", 3, "SIP: ideal pixel to observed"));
    v.push(Card::int("BP_ORDER", 3, ""));
    for (p, q) in [(3, 0), (1, 2)] {
        v.push(Card::num(&format!("AP_{p}_{q}"), k, ""));
        v.push(Card::num(&format!("BP_{q}_{p}"), k, ""));
    }
    v
}

/// Plate solve a finished image (a stack: its sky, the landscape left out) and
/// its WCS cards, with a line for the log; None when it is not found.
pub fn solve_image(img: &crate::image::Img) -> Option<(Vec<Card>, String)> {
    let long = img.w.max(img.h) as f64;
    // Without the lens's focal length: guesses from fish-eye-wide to short tele
    // (each tried at ×0.64 … ×1.56).
    let sol = [0.7, 0.35, 1.5].into_iter().find_map(|k| super::solve::solve_photo(img, k * long).ok())?;
    let (ra, dec) = sol.centre();
    let (fw, fh) = sol.fov();
    let note = format!("Plate solved: {} catalogue stars, {:.1} px rms; centre RA {ra:.3} Dec {dec:.3} deg; field {fw:.1} x {fh:.1} deg.", sol.stars.len(), sol.rms);
    Some((photo_cards(&sol, &note), note))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stitcher::render::{proj_forward, proj_inverse};

    fn value(cards: &[Card], key: &str) -> f64 {
        cards.iter().find(|c| c.key == key).unwrap().value.trim().parse().unwrap()
    }

    /// The standard's own way from (RA, Dec) to native (φ, θ) (its eq. 5), as
    /// a check of the rotation written in CRVAL / LONPOLE.
    fn to_native(cards: &[Card], zenithal: bool, ra: f64, dec: f64) -> (f64, f64) {
        let (a0, d0, phip) = (value(cards, "CRVAL1").to_radians(), value(cards, "CRVAL2").to_radians(), value(cards, "LONPOLE").to_radians());
        // Celestial coordinates of the native pole (αp, δp).
        let (ap, dp) = if zenithal {
            (a0, d0)
        } else {
            // θ0 = φ0 = 0: δp is LATPOLE; αp so that native (0, 0) comes out at (α0, δ0) by eq. 2.
            let dp = value(cards, "LATPOLE").to_radians();
            (a0 - phip.sin().atan2(-dp.sin() * phip.cos()), dp)
        };
        let (a, d) = (ra.to_radians(), dec.to_radians());
        let phi = phip + (-d.cos() * (a - ap).sin()).atan2(d.sin() * dp.cos() - d.cos() * dp.sin() * (a - ap).cos());
        let th = (d.sin() * dp.sin() + d.cos() * dp.cos() * (a - ap).cos()).clamp(-1.0, 1.0).asin();
        (phi, th)
    }


    #[test]
    fn every_projection_puts_the_sky_where_the_panorama_shows_it() {
        // Some rotation of the sky into the view.
        let r = nalgebra::Rotation3::from_euler_angles(0.3, -0.7, 1.9).into_inner();
        let fr = Frame { f: 800.0, scale: 0.5, umin: -1200.0, vmin: -700.0, h: 700 };
        for p in Projection::ALL {
            let cards = panorama_cards(p, &r, fr, "test");
            let k = kind(p);
            let mut n = 0;
            for (ra, dec) in [(10.0, 20.0), (100.0, -30.0), (200.0, 60.0), (300.0, 5.0), (45.0, -70.0), (150.0, 40.0)] {
                let s = crate::stitcher::solve::direction(ra, dec);
                let dv = r * s;
                let (a, b) = proj_forward(p, dv[0], dv[1], dv[2]);
                if !a.is_finite() || proj_inverse(p, a, b).is_none_or(|q| (V3::new(q.0, q.1, q.2).normalize() - dv).norm() > 1e-6) {
                    continue; // not shown by this projection (or clamped at its edge)
                }
                // The FITS pixel of that point and its intermediate coordinates by the header.
                let (u, v) = (a * fr.f, b * fr.f);
                let (col, row) = ((u - fr.umin + 0.5) * fr.scale - 0.5, (v - fr.vmin + 0.5) * fr.scale - 0.5);
                let (p1, p2) = (col + 1.0, fr.h as f64 - row);
                let (d1, d2) = (p1 - value(&cards, "CRPIX1"), p2 - value(&cards, "CRPIX2"));
                let x = value(&cards, "CD1_1") * d1 + value(&cards, "CD1_2") * d2;
                let y = value(&cards, "CD2_1") * d1 + value(&cards, "CD2_2") * d2;
                // The native angles the projection's FITS formulas give for (x, y)…
                let (phi, th) = fits_deproject(k.code, x, y);
                // …must be those of (RA, Dec) by the header's rotation.
                let (phi2, th2) = to_native(&cards, k.zenithal, ra, dec);
                let dphi = ((phi - phi2 + 3.0 * std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI) - std::f64::consts::PI) * th.cos();
                assert!(dphi.abs() < 1e-3 && (th - th2).abs() < 1e-3, "{p:?} at RA {ra} Dec {dec}: native ({:.4}, {:.4}) by the projection, ({:.4}, {:.4}) by the rotation", phi.to_degrees(), th.to_degrees(), phi2.to_degrees(), th2.to_degrees());
                n += 1;
            }
            assert!(n >= 2, "{p:?}: only {n} test points shown");
        }
    }

    #[test]
    fn a_solved_photo_with_lens_distortion() {
        use crate::stitcher::solve::Solution;
        let r = nalgebra::Rotation3::from_euler_angles(-0.4, 0.9, 2.3).into_inner();
        let (h, w) = (2000, 3000);
        for k1 in [0.0, -0.08, 0.05] {
            let sol = Solution { r, f: 1700.0, k1, size: (h, w), stars: vec![], rms: 0.0 };
            let cards = photo_cards(&sol, "test");
            let get = |k: &str| cards.iter().find(|c| c.key == k).map(|c| c.value.trim().parse::<f64>().unwrap()).unwrap_or(0.0);
            for p in [[1.0, 1.0], [3000.0, 2000.0], [1500.5, 1000.5], [200.0, 1700.0], [2900.0, 100.0]] {
                // FITS pixel (rows from the bottom), its offset from CRPIX, SIP to the ideal offset.
                let (u, v) = (p[0] - get("CRPIX1"), (h as f64 + 1.0 - p[1]) - get("CRPIX2"));
                let ad = |pre: &str, x: f64, y: f64| (0..=9).flat_map(|a| (0..=9).map(move |b| (a, b))).map(|(a, b)| get(&format!("{pre}_{a}_{b}")) * x.powi(a) * y.powi(b)).sum::<f64>();
                let (uu, vv) = (u + ad("A", u, v), v + ad("B", u, v));
                let x = get("CD1_1") * uu + get("CD1_2") * vv;
                let y = get("CD2_1") * uu + get("CD2_2") * vv;
                let (phi, th) = fits_deproject("TAN", x, y);
                let (ra, dec) = crate::stitcher::solve::radec(&sol.sky(p));
                let (phi2, th2) = to_native(&cards, true, ra, dec);
                let dphi = ((phi - phi2 + 3.0 * std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI) - std::f64::consts::PI) * th.cos();
                // Within a twentieth of a pixel.
                let px = (dphi.hypot(th - th2)) * sol.f;
                assert!(px < 0.05, "k1 {k1} at {p:?}: {px:.3} px off");
            }
        }
    }

    /// Native (φ, θ) (radians) of intermediate (x, y) (degrees) by the FITS
    /// projection formulas (Calabretta & Greisen, sect. 5).
    fn fits_deproject(code: &str, x: f64, y: f64) -> (f64, f64) {
        let (x, y) = (x.to_radians(), y.to_radians()); // in units of R0
        let half = std::f64::consts::FRAC_PI_2;
        match code {
            "TAN" | "STG" | "SIN" | "ARC" | "ZEA" => {
                let r = x.hypot(y);
                let phi = x.atan2(-y);
                let th = match code {
                    "TAN" => (1.0 / r).atan(),
                    "STG" => half - 2.0 * (r / 2.0).atan(),
                    "SIN" => r.acos(),
                    "ARC" => half - r,
                    _ => half - 2.0 * (r / 2.0).asin(),
                };
                (phi, th)
            }
            "CAR" => (x, y),
            "CYP" => (x, y.atan()),
            "MER" => (x, 2.0 * y.exp().atan() - half),
            "AIT" => {
                let z = (1.0 - (x / 4.0).powi(2) - (y / 2.0).powi(2)).sqrt();
                (2.0 * (z * x / 2.0).atan2(2.0 * z * z - 1.0), (y * z).asin())
            }
            "MOL" => {
                let g = (y / 2f64.sqrt()).asin();
                let phi = std::f64::consts::PI * x / (2.0 * 2f64.sqrt() * g.cos());
                (phi, ((2.0 * g + (2.0 * g).sin()) / std::f64::consts::PI).asin())
            }
            _ => unreachable!(),
        }
    }
}
