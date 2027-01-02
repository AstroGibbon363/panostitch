//! Sections the user can hide: a right-click on a section's header, or the list
//! in Appearance ▾. A hidden section keeps its settings, and a line at the end
//! of its column says what is hidden, so nothing gets lost.
//!
//! Which are hidden is kept in the settings (`Prefs::hidden`); during a frame it
//! lies in egui's memory, where the sections find it.

use super::tr;

/// A section that can be hidden. The numbered steps of the panorama, star
/// stacking's steps and the save boxes always stay.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sec {
    PreEdit,
    Trails,
    Combine,
    Geometry,
    Fisheye,
    Stretch,
    WhiteBalance,
    Light,
    Curves,
    Colour,
    Detail,
    Local,
    Look,
    Mask,
    CleanUp,
    Move,
}

impl Sec {
    pub const ALL: [Sec; 16] = [Sec::PreEdit, Sec::Trails, Sec::Combine, Sec::Geometry, Sec::Fisheye, Sec::Stretch, Sec::WhiteBalance, Sec::Light, Sec::Curves, Sec::Colour, Sec::Detail, Sec::Local, Sec::Look, Sec::Mask, Sec::CleanUp, Sec::Move];
    /// Its title in the window.
    pub fn name(self) -> &'static str {
        match self {
            Sec::PreEdit => "Pre-edit photos", // tr
            Sec::Trails => "Satellite and aircraft trails", // tr
            Sec::Combine => "Combine channels", // tr
            Sec::Geometry => "Turn and crop", // tr
            Sec::Fisheye => "Fisheye", // tr
            Sec::Stretch => "Stretch", // tr
            Sec::WhiteBalance => "White balance", // tr
            Sec::Light => "Light", // tr
            Sec::Curves => "Curves", // tr
            Sec::Colour => "Colour", // tr
            Sec::Detail => "Detail", // tr
            Sec::Local => "Sky and foreground", // tr
            Sec::Look => "Look", // tr
            Sec::Mask => "Mask (sky / foreground)", // tr
            Sec::CleanUp => "Clean-up", // tr
            Sec::Move => "Camera move", // tr
        }
    }
    /// Its name in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            Sec::PreEdit => "pre_edit",
            Sec::Trails => "trails",
            Sec::Combine => "combine",
            Sec::Geometry => "turn_crop",
            Sec::Fisheye => "fisheye",
            Sec::Stretch => "stretch",
            Sec::WhiteBalance => "white_balance",
            Sec::Light => "light",
            Sec::Curves => "curves",
            Sec::Colour => "colour",
            Sec::Detail => "detail",
            Sec::Local => "sky_foreground",
            Sec::Look => "look",
            Sec::Mask => "mask",
            Sec::CleanUp => "clean_up",
            Sec::Move => "camera_move",
        }
    }
    fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// The tabs' sections, for the list in Appearance ▾.
const BY_TAB: [(&str, std::ops::Range<usize>); 3] = [("Panorama stitcher", 0..2), ("Post-processing", 2..12), ("Timelapse", 12..16)];

fn id() -> egui::Id {
    egui::Id::unique("hidden_sections")
}
/// The hidden sections (a bit each) in this frame.
pub fn get(ctx: &egui::Context) -> u32 {
    ctx.data(|d| d.get_temp(id())).unwrap_or(0)
}
pub fn set(ctx: &egui::Context, hidden: u32) {
    ctx.data_mut(|d| d.insert_temp(id(), hidden));
}
pub fn hidden(ctx: &egui::Context, s: Sec) -> bool {
    get(ctx) & s.bit() != 0
}

/// The sections for the settings file, by name.
pub fn to_names(hidden: u32) -> Vec<&'static str> {
    Sec::ALL.iter().filter(|s| hidden & s.bit() != 0).map(|s| s.key()).collect()
}
pub fn from_names<'a>(names: impl Iterator<Item = &'a str>) -> u32 {
    names.filter_map(|n| Sec::ALL.iter().find(|s| s.key() == n)).fold(0, |h, s| h | s.bit())
}

/// A section with its `header`, unless it is hidden. A right-click on the
/// header offers to hide it.
pub fn show(ui: &mut egui::Ui, s: Sec, header: egui::CollapsingHeader, add: impl FnOnce(&mut egui::Ui)) -> Option<egui::CollapsingResponse<()>> {
    if hidden(ui.ctx(), s) {
        return None;
    }
    let r = header.show(ui, add);
    r.header_response.clone().on_hover_text(tr("Right-click: hide this section")).context_menu(|ui| {
        if ui.button(tr("Hide this section")).clicked() {
            set(ui.ctx(), get(ui.ctx()) | s.bit());
            ui.close();
        }
        ui.label(egui::RichText::new(tr("Its settings stay as they are. Show it again at the end of this column or in Appearance ▾.")).weak().size(12.0));
    });
    Some(r)
}

/// At the end of a column: which of its `sections` are hidden (• = with settings
/// in use), and a button to show them again.
pub fn note(ui: &mut egui::Ui, sections: &[(Sec, bool)]) {
    let off: Vec<(Sec, bool)> = sections.iter().copied().filter(|s| hidden(ui.ctx(), s.0)).collect();
    if off.is_empty() {
        return;
    }
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        let names: Vec<String> = off.iter().map(|(s, used)| if *used { format!("{} •", tr(s.name())) } else { tr(s.name()).to_string() }).collect();
        ui.label(egui::RichText::new(crate::trf!("Hidden: {}", names.join(", "))).weak().size(12.0)).on_hover_text(tr("Hidden sections keep working as they were set (• = something is set there)"));
        if ui.small_button(tr("Show them")).clicked() {
            set(ui.ctx(), off.iter().fold(get(ui.ctx()), |h, s| h & !s.0.bit()));
        }
    });
}

/// The list in Appearance ▾: a tick per section shown.
pub fn menu(ui: &mut egui::Ui) {
    let mut h = get(ui.ctx());
    for (tab, r) in BY_TAB {
        ui.label(egui::RichText::new(tr(tab)).strong());
        for s in &Sec::ALL[r] {
            let mut on = h & s.bit() == 0;
            if ui.checkbox(&mut on, tr(s.name())).changed() {
                h ^= s.bit();
            }
        }
    }
    if ui.add_enabled(h != 0, egui::Button::new(tr("Show all sections"))).clicked() {
        h = 0;
    }
    set(ui.ctx(), h);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_there_and_back() {
        for (i, s) in Sec::ALL.iter().enumerate() {
            assert_eq!(*s as usize, i, "the list in the order of the enum");
            assert_eq!(from_names(to_names(s.bit()).into_iter()), s.bit());
        }
        let all = Sec::ALL.iter().fold(0, |h, s| h | s.bit());
        assert_eq!(from_names(to_names(all).into_iter()), all);
        assert_eq!(from_names(["curves", "of a later version"].into_iter()), Sec::Curves.bit());
        assert_eq!(BY_TAB.iter().map(|t| t.1.len()).sum::<usize>(), Sec::ALL.len());
    }
}
