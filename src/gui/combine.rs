//! The controls for combining filters into colour (palette, strengths, green
//! and magenta, Advanced: code, luminance, Hα blends, cut, own mix), shared by
//! the Star stacking and Post-processing tabs.

use super::combo;
use super::i18n::tr;
use crate::stacker::channels::{self as chn, CombineCfg, Filter, Lum};
use egui::Color32;

/// Whether a palette is of the broadband (RGB) kind; narrowband ones turn colour calibration off.
pub fn broadband(code: &str) -> bool {
    code.chars().all(|c| "LRGB".contains(c))
}

/// The combine controls: palette, the strength of each filter (with the
/// automatic factor measured on the stacks, `auto`), green and magenta, and in
/// Advanced the letter code, luminance, Hα blends, the common-area cut and a
/// free mix. `id` keeps the widgets of two tabs apart. Returns whether anything
/// changed, and whether a palette was picked from the menu.
pub fn controls(ui: &mut egui::Ui, cc: &mut CombineCfg, have: &[Filter], auto: &[(Filter, f32)], advanced: bool, id: &str) -> (bool, bool) {
    let before = cc.clone();
    let fits = |p: &chn::Palette| p.needs.iter().all(|f| have.contains(f));
    let current = chn::PALETTES.iter().find(|p| CombineCfg::palette(p.name).is_some_and(|q| q.code == cc.code && q.lum == cc.lum && q.ha_red == cc.ha_red && q.ha_lum == cc.ha_lum) && cc.mix.is_none()).map(|p| p.name);
    let mut pick: Option<&str> = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(tr("Palette"));
        egui::ComboBox::from_id_salt(("palette", id)).selected_text(current.unwrap_or(tr("own"))).show_ui(ui, |ui| {
            for p in chn::PALETTES.iter().filter(|p| fits(p)) {
                if ui.selectable_label(current == Some(p.name), p.name).on_hover_text(palette_tip(p.name)).clicked() {
                    pick = Some(p.name);
                }
            }
        });
        let letters: Vec<String> = cc.code.chars().zip(["R", "G", "B"]).map(|(l, o)| format!("{o} ← {}", Filter::from_letter(l).map(|f| f.name()).unwrap_or("?"))).collect();
        if cc.mix.is_none() {
            ui.weak(letters.join("  "));
        }
    });
    let base = current.and_then(CombineCfg::palette).unwrap_or_else(|| CombineCfg { strength: [1.0; 7], ..CombineCfg::default() });
    if let Some(name) = pick {
        let keep = (cc.strength, cc.crop);
        *cc = CombineCfg::palette(name).unwrap();
        (cc.strength, cc.crop) = keep;
    }
    // Simple (`advanced` off): the palette and the strengths; what the palette sets is shown only when changed.
    if advanced || cc.even != base.even {
    ui.checkbox(&mut cc.even, tr("Even out the filters' levels")).on_hover_text(tr("Scales each filter so its bright signal matches the reference (Hα, else L): SII and OIII are often several times fainter. The strengths below act on top."));
    }
    for &f in have {
        let a = auto.iter().find(|x| x.0 == f).map(|x| x.1);
        let i = f.index();
        ui.horizontal(|ui| {
            super::dflt(ui.add(egui::Slider::new(&mut cc.strength[i], 0.1..=10.0).logarithmic(true).text(f.name())), &mut cc.strength[i], 1.0)
                .on_hover_text(tr("This filter's strength in the mix, on top of the automatic level (1 = as evened out)"));
            match a {
                Some(a) if cc.even => ui.weak(format!("{} ×{:.2}", tr("auto"), a)),
                _ => ui.weak(""),
            };
        });
    }
    if cc.strength.iter().any(|&v| v != 1.0) && ui.small_button(tr("↺ Strengths to 1")).clicked() {
        cc.strength = [1.0; 7];
    }
    if advanced || cc.green != base.green {
        super::dflt(ui.add(egui::Slider::new(&mut cc.green, 0.0..=1.0).step_by(0.05).text(tr("Reduce green"))), &mut cc.green, base.green).on_hover_text(tr("Takes green down where it stands above red and blue (SCNR): SHO's strong Hα in green turns gold and blue"));
    }
    if advanced || cc.magenta != base.magenta {
        super::dflt(ui.add(egui::Slider::new(&mut cc.magenta, 0.0..=1.0).step_by(0.05).text(tr("Reduce magenta"))), &mut cc.magenta, base.magenta).on_hover_text(tr("Takes out magenta (red and blue above green): the magenta stars of SHO"));
    }
    if advanced {
        egui::CollapsingHeader::new(egui::RichText::new(tr("Advanced")).weak()).id_salt(("combine_adv", id)).show(ui, |ui| {
            let mut code = cc.code.clone();
            ui.horizontal(|ui| {
                ui.label(tr("Code"));
                if ui.add(egui::TextEdit::singleline(&mut code).desired_width(50.0).char_limit(3)).on_hover_text(tr("Three letters for red, green and blue: H = Hα, O = OIII, S = SII, L, R, G, B. E.g. HOS, OHS, SOH")).changed() {
                    cc.code = code.to_uppercase();
                    cc.mix = None;
                }
                if let Err(e) = cc.weights() {
                    ui.colored_label(Color32::from_rgb(220, 130, 0), super::engine_text::tr_msg(&e));
                }
            });
            egui::Grid::new(("lum", id)).num_columns(2).show(ui, |ui| {
                let opts: Vec<Lum> = Lum::ALL.into_iter().filter(|l| *l != Lum::L || have.contains(&Filter::L)).collect();
                combo(ui, tr("Luminance"), &mut cc.lum, &opts, |v| v.name());
            });
            if have.contains(&Filter::Ha) {
                super::dflt(ui.add(egui::Slider::new(&mut cc.ha_red, 0.0..=1.0).step_by(0.05).text(tr("Hα into red"))), &mut cc.ha_red, base.ha_red).on_hover_text(tr("HaRGB: Hα added to the red channel where it is brighter, for the red nebulae of galaxies and star fields"));
                super::dflt(ui.add(egui::Slider::new(&mut cc.ha_lum, 0.0..=1.0).step_by(0.05).text(tr("Hα into luminance"))), &mut cc.ha_lum, base.ha_lum).on_hover_text(tr("Hα mixed into the brightness (HaLRGB): sharper nebula detail"));
            }
            ui.checkbox(&mut cc.crop, tr("Cut to the area all filters cover")).on_hover_text(tr("The filters' stacks never overlap exactly (dithering, another night): their edges would show coloured stripes"));
            let mut own = cc.mix.is_some();
            if ui.checkbox(&mut own, tr("Own mix")).on_hover_text(tr("Each of red, green and blue as a mix of the filters, e.g. red = 0.7 SII + 0.3 Hα")).changed() {
                cc.mix = if own { cc.weights().ok().or(Some([[0.0; 7]; 3])) } else { None };
            }
            if let Some(m) = &mut cc.mix {
                egui::Grid::new(("mix", id)).num_columns(have.len() + 1).show(ui, |ui| {
                    ui.label("");
                    for f in have {
                        ui.label(egui::RichText::new(f.name()).strong());
                    }
                    ui.end_row();
                    for (o, name) in [tr("Red"), tr("Green"), tr("Blue")].into_iter().enumerate() {
                        ui.label(name);
                        for f in have {
                            ui.add(egui::DragValue::new(&mut m[o][f.index()]).range(0.0..=2.0).speed(0.01).fixed_decimals(2));
                        }
                        ui.end_row();
                    }
                });
            }
        });
    }
    (*cc != before, pick.is_some())
}

fn palette_tip(name: &str) -> &'static str {
    match name {
        "RGB" => tr("Red, green and blue filters as they are"),
        "LRGB" => tr("RGB colour with the brightness of the L (luminance) stack"),
        "HaRGB" => tr("RGB with Hα added to red: the red nebulae of galaxies"),
        "HaLRGB" => tr("LRGB with Hα added to red and to the brightness"),
        "SHO" => tr("The Hubble palette: SII red, Hα green, OIII blue; gold and blue after reducing green"),
        "HSO" => tr("Hα red, SII green, OIII blue"),
        "HOS" => tr("Hα red, OIII green, SII blue"),
        "OHS" => tr("OIII red, Hα green, SII blue"),
        "HOO" => tr("Hα red, OIII green and blue: close to the true colours, for two filters"),
        _ => "",
    }
}
