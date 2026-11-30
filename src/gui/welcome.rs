//! The welcome window: the choice of Day or Night photography and a short
//! tour of the tabs, at the first start (and on Tour). It can be told not to
//! come again.

use super::i18n::tr;
use super::Prefs;

#[derive(Default)]
pub struct Welcome {
    open: bool,
    page: usize,
}

const PAGES: usize = 3;

impl Welcome {
    pub fn open(&mut self) {
        self.open = true;
        self.page = 0;
    }
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Draws the window; returns the preferences when they were changed in it.
    pub fn ui(&mut self, ctx: &egui::Context, prefs: Prefs) -> Option<Prefs> {
        if !self.open {
            return None;
        }
        let mut p = prefs;
        // A modal window: the rest of the window is dimmed until it is closed (Esc closes it too).
        let r = egui::Modal::new(egui::Id::unique("welcome")).show(ctx, |ui| {
            ui.set_width(500.0f32.min(ctx.content_rect().width() - 60.0));
            ui.horizontal(|ui| {
                ui.heading(tr("Welcome to PanoStitch"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✖").clicked() {
                        self.open = false;
                    }
                });
            });
            ui.add_space(4.0);
            match self.page {
                0 => self.choose(ui, &mut p),
                1 => tabs(ui, p.night),
                _ => steps(ui),
            }
            ui.add_space(8.0);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                let mut again = p.welcome;
                if ui.checkbox(&mut again, tr("Show at start")).on_hover_text(tr("Off: the window does not come again; Tour at the top right opens it")).changed() {
                    p.welcome = again;
                }
                ui.weak(format!("{} / {PAGES}", self.page + 1));
                if self.page > 0 && ui.button(tr("‹ Back")).clicked() {
                    self.page -= 1;
                }
                if self.page + 1 < PAGES {
                    if ui.button(tr("Next ›")).clicked() {
                        self.page += 1;
                    }
                } else if ui.button(egui::RichText::new(tr("Start")).strong()).clicked() {
                    self.open = false;
                }
            });
        });
        if r.should_close() {
            self.open = false;
        }
        (p != prefs).then_some(p)
    }

    /// Page 1: what do you photograph?
    fn choose(&mut self, ui: &mut egui::Ui, p: &mut Prefs) {
        // The language first (English unless chosen before), each in its own name.
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("Language / Jazyk / Sprache / Langue / Idioma / Język:").weak());
            use super::i18n::Lang;
            for l in [Lang::En, Lang::Cs, Lang::De, Lang::Fr, Lang::Es, Lang::Pl] {
                ui.selectable_value(&mut p.lang, l, super::i18n::tr_in(l, l.name()));
            }
        });
        // The look: dark or light colours, classic or modern (rounder, roomier).
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(tr("Appearance:")).weak());
            ui.selectable_value(&mut p.dark, true, tr("☾ Dark"));
            ui.selectable_value(&mut p.dark, false, tr("☼ Light"));
            ui.separator();
            ui.selectable_value(&mut p.modern, true, tr("◆ Modern"));
            ui.selectable_value(&mut p.modern, false, tr("Classic"));
        });
        ui.add_space(6.0);
        ui.label(egui::RichText::new(tr("What do you photograph?")).strong().size(17.0));
        ui.label(tr("PanoStitch shows the tools for that; the others stay hidden. You can switch at any time at the top right (☀ Day / ★ Night), and nothing is lost by it."));
        ui.add_space(6.0);
        let w = ui.available_width();
        let mut pick = |ui: &mut egui::Ui, night: bool, title: &str, text: &str| {
            let on = p.night == night;
            let b = egui::Button::new(egui::RichText::new(format!("{title}\n{text}")).size(14.0)).selected(on).min_size(egui::vec2(w, 54.0)).wrap();
            if ui.add(b).clicked() {
                p.night = night;
                self.page = 1;
            }
        };
        pick(ui, false, tr("☀ Day photos"), tr("Panoramas of landscapes, cities and interiors, day timelapses, editing photos."));
        pick(ui, true, tr("★ Night sky"), tr("Milky Way panoramas, star stacking with a landscape, star trails, astro timelapses; plate solving, FITS and XISF."));
    }
}

/// Page 2: the tabs.
fn tabs(ui: &mut egui::Ui, night: bool) {
    ui.label(egui::RichText::new(tr("The tabs")).strong().size(17.0));
    let row = |ui: &mut egui::Ui, name: &str, text: &str| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(name).strong());
            ui.label(text);
        });
    };
    row(ui, tr("Panorama stitcher"), tr("joins overlapping photos into one panorama."));
    if night {
        row(ui, tr("Star stacking"), tr("stacks many exposures of the sky (with or without landscape) for less noise, or into star trails."));
    }
    row(ui, tr("Post-processing"), tr("crop, colours, curves, noise: for a finished panorama, a stack or any photo."));
    row(ui, tr("Timelapse"), tr("makes a video from a series of photos, with even brightness and a gentle camera move."));
}

/// Page 3: how to start.
fn steps(ui: &mut egui::Ui) {
    ui.label(egui::RichText::new(tr("How to start")).strong().size(17.0));
    for s in [
        tr("1. Add the photos: drag them onto the window, or Add… on the left."),
        tr("2. ▶ Run all steps: the program finds how the photos fit together."),
        tr("3. Check the preview; the numbered steps on the right adjust it."),
        tr("4. ⬇ Save, then ✎ Post-process if you like."),
    ] {
        ui.label(s);
    }
    ui.add_space(4.0);
    ui.label(egui::RichText::new(tr("Simple (top right) hides the advanced settings. F1 opens the manual at the chapter of the tab you are in.")).weak());
}
