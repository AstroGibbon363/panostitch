//! The row that says which file is written, the same in the save box of the
//! Star stacking and the Post-processing tab: name, type, folder, and a word
//! when the file is there already.

use super::dialogs;
use super::i18n::tr;
use crate::io;
use eframe::egui::{self, Color32};
use std::path::Path;

/// A path as folder, name and type; what is missing comes from `def` (the same three).
pub fn parts(path: &str, def: (&str, &str, &str)) -> (String, String, String) {
    if path.trim().is_empty() {
        return (def.0.into(), def.1.into(), def.2.into());
    }
    let p = Path::new(path);
    let dir = p.parent().map(|d| d.to_string_lossy().to_string()).filter(|d| !d.is_empty()).unwrap_or_else(|| def.0.into());
    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| def.1.into());
    let ext = match io::ext_of(path).as_str() {
        "" => def.2.to_string(),
        "tiff" => "tif".into(),
        "jpeg" => "jpg".into(),
        e => e.into(),
    };
    (dir, stem, ext)
}

/// The path of a file `stem`.`ext` in `dir`; characters no file name takes become "_".
pub fn joined(dir: &str, stem: &str, ext: &str, def: &str) -> String {
    let clean: String = stem.trim().chars().map(|c| if "/\\:*?\"<>|".contains(c) { '_' } else { c }).collect();
    let stem = if clean.is_empty() { def } else { clean.as_str() };
    Path::new(dir).join(format!("{stem}.{ext}")).to_string_lossy().to_string()
}

/// `stem` without the number a second file of that name got ("night_2" → "night").
fn unnumbered(stem: &str) -> &str {
    match stem.rsplit_once('_') {
        Some((b, n)) if !b.is_empty() && !n.is_empty() && n.len() < 5 && n.bytes().all(|c| c.is_ascii_digit()) => b,
        _ => stem,
    }
}

/// The first of `stem`.`ext`, `stem`_2.`ext`, … in `dir` that is not `taken`.
fn free(dir: &Path, stem: &str, ext: &str, taken: &dyn Fn(&str) -> bool) -> String {
    let name = |k: usize| dir.join(if k == 1 { format!("{stem}.{ext}") } else { format!("{stem}_{k}.{ext}") }).to_string_lossy().to_string();
    (1..10_000).map(name).find(|p| !taken(p)).unwrap_or_else(|| name(1))
}

pub fn exists(p: &str) -> bool {
    Path::new(p).exists()
}

/// The name to suggest for a new file: `stem`.`ext` in `dir`, or `stem`_2, _3 …
/// when that exists: never an older result by default.
pub fn free_name(dir: &Path, stem: &str, ext: &str) -> String {
    free(dir, stem, ext, &exists)
}

/// How the output's name came about. The same rule in every tab: a name the
/// program suggested never replaces a file (the next free one is taken), a name
/// the user chose is kept, with a warning.
#[derive(Default)]
pub struct FileName {
    /// The name while it is typed.
    edit: Option<String>,
    /// Chosen by the user: typed, picked in a dialog, or "replace it".
    own: bool,
}

impl FileName {
    /// The program sets a name of its own (a new image, an opened project).
    pub fn suggested(&mut self) {
        *self = Self::default();
    }

    /// The user's own name.
    pub fn chosen(&mut self) {
        self.own = true;
    }

    /// `new` picked in a dialog that offered `old`: the user's own when renamed, or
    /// when it exists (the dialog asked); another folder alone is not a name.
    pub fn picked(&mut self, old: &str, new: &str) {
        self.edit = None;
        self.own |= exists(new) || Path::new(old).file_stem() != Path::new(new).file_stem();
    }

    /// The file really written for `out`; `names`: what the program suggests.
    pub fn to_write(&self, out: &str, names: &[String], taken: &dyn Fn(&str) -> bool) -> String {
        if self.own || out.trim().is_empty() || !taken(out) {
            return out.to_string();
        }
        let p = Path::new(out);
        let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let base = if names.contains(&stem) { stem.as_str() } else { unnumbered(&stem) };
        if !names.iter().any(|n| n == base) {
            return out.to_string();
        }
        free(p.parent().unwrap_or(Path::new("")), base, &io::ext_of(out), taken)
    }

    /// A line when `out` is there already: under which name this one is saved, or that it is replaced.
    pub fn note(&mut self, ui: &mut egui::Ui, out: &mut String, names: &[String], taken: &dyn Fn(&str) -> bool) {
        if out.trim().is_empty() || !taken(out) {
            return;
        }
        let next = self.to_write(out, names, taken);
        ui.horizontal_wrapped(|ui| {
            if next != *out {
                ui.label(egui::RichText::new(crate::trf!("{} exists: the new file will be {}.", io::basename(out), io::basename(&next))).size(12.0));
                if ui.small_button(egui::RichText::new(tr("replace it")).size(12.0)).on_hover_text(tr("Write over the file that is there")).clicked() {
                    self.chosen();
                }
            } else {
                ui.label(egui::RichText::new(tr("This file exists and will be replaced.")).color(Color32::from_rgb(200, 120, 0)).size(12.0));
                if ui.small_button(egui::RichText::new(tr("next free name")).size(12.0)).clicked() {
                    let p = Path::new(out.as_str());
                    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                    *out = free(p.parent().unwrap_or(Path::new("")), unnumbered(&stem), &io::ext_of(out), taken);
                }
            }
        });
    }
}

/// The file `out` (`def` = its folder, name and type while it has none): a box for
/// the name, which takes a whole path too, names to choose from, the type (FITS and
/// XISF only if `night`) and the folder. `name`: whose name it is; `taken`: whether a
/// path is in use (None while a file is being written: no word about it then).
/// Returns whether Folder… was clicked.
pub fn file_row(ui: &mut egui::Ui, id: &str, out: &mut String, name: &mut FileName, def: (&str, &str, &str), names: &[String], night: bool, taken: Option<&dyn Fn(&str) -> bool>) -> bool {
    let (dir, stem0, ext) = parts(out, def);
    let mut stem = name.edit.clone().unwrap_or(stem0);
    let is_path = |t: &str| t.contains('/') || t.contains('\\');
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr("Save as")).strong());
        // The menu of types and that of names, if any, take this much.
        let w = (ui.available_width() - if names.is_empty() { 82.0 } else { 125.0 }).max(90.0);
        let r = ui.add(egui::TextEdit::singleline(&mut stem).desired_width(w).hint_text(tr("file name"))).on_hover_text(tr("The file's name, or its whole path"));
        if r.changed() {
            name.chosen();
        }
        if r.has_focus() {
            name.edit = Some(stem.clone());
            if !stem.trim().is_empty() && !is_path(&stem) {
                *out = joined(&dir, &stem, &ext, def.1);
            }
        } else if name.edit.take().is_some() || r.lost_focus() {
            let t = stem.trim();
            if is_path(t) && !t.ends_with(['/', '\\']) {
                // A path: with its own type, or the one chosen.
                let p = dialogs::expand_home(t);
                let e = io::ext_of(&p);
                let known = io::OUTPUT_FORMATS.iter().any(|f| f.0 == e) || matches!(e.as_str(), "tiff" | "jpeg");
                let p = if known { p } else { format!("{p}.{ext}") };
                *out = Path::new(&dir).join(p).to_string_lossy().to_string();
            } else {
                *out = joined(&dir, &stem, &ext, def.1);
            }
        }
        if !names.is_empty() {
            egui::ComboBox::from_id_salt((id, "names")).selected_text("").width(18.0).height(400.0).show_ui(ui, |ui| {
                ui.weak(tr("Suggested names"));
                for n in names {
                    if ui.selectable_label(*n == stem, n).clicked() {
                        name.suggested();
                        *out = joined(&dir, n, &ext, def.1);
                    }
                }
            }).response.on_hover_text(tr("Suggested file names"));
        }
        egui::ComboBox::from_id_salt((id, "type")).selected_text(format!(".{ext}")).width(55.0).show_ui(ui, |ui| {
            for (e, d) in io::OUTPUT_FORMATS.into_iter().filter(|(e, _)| night || !io::is_astro(&format!("x.{e}"))) {
                if ui.selectable_label(ext == e, format!("{e}   {d}")).clicked() {
                    *out = joined(&dir, &stem, e, def.1);
                }
            }
        }).response.on_hover_text(io::OUTPUT_FORMATS.iter().find(|f| f.0 == ext).map(|f| f.1).unwrap_or(tr("file type")));
    });
    let mut folder = false;
    ui.horizontal(|ui| {
        folder = ui.button(tr("Folder…")).on_hover_text(crate::trf!("Saved in {}", dir)).clicked();
        // The end of a long path says more than its start.
        let parts: Vec<_> = Path::new(&dir).components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect();
        let short = if parts.len() > 3 { format!("…/{}", parts[parts.len() - 2..].join("/")) } else { dir.clone() };
        ui.add(egui::Label::new(egui::RichText::new(crate::trf!("in {}", short)).weak()).truncate()).on_hover_text(&dir);
    });
    if let Some(taken) = taken {
        name.note(ui, out, names, taken);
    }
    folder
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_result_is_never_the_suggested_name() {
        let d = tempfile::tempdir().unwrap();
        let name = |ext: &str| Path::new(&free_name(d.path(), "panorama", ext)).file_name().unwrap().to_string_lossy().to_string();
        assert_eq!(name("tif"), "panorama.tif");
        std::fs::write(d.path().join("panorama.tif"), "x").unwrap();
        assert_eq!(name("tif"), "panorama_2.tif");
        assert_eq!(name("jpg"), "panorama.jpg", "another type is another file");
        std::fs::write(d.path().join("panorama_2.tif"), "x").unwrap();
        assert_eq!(name("tif"), "panorama_3.tif");
    }

    /// The rule of every tab: a suggested name steps aside, the user's own does not.
    #[test]
    fn only_a_chosen_name_replaces_a_file() {
        let used = ["/p/stacked.tif", "/p/stacked_2.tif", "/p/m31.tif", "/p/night_2026.tif"];
        let taken = |p: &str| used.iter().any(|u| Path::new(u) == Path::new(p));
        let names = ["stacked".to_string(), "night_2026".to_string()];
        let mut n = FileName::default();
        let is = |a: String, b: &str| assert_eq!(Path::new(&a), Path::new(b));
        is(n.to_write("/p/stacked.tif", &names, &taken), "/p/stacked_3.tif");
        is(n.to_write("/p/stacked_2.tif", &names, &taken), "/p/stacked_3.tif");
        is(n.to_write("/p/stacked.jpg", &names, &taken), "/p/stacked.jpg");
        is(n.to_write("/p/night_2026.tif", &names, &taken), "/p/night_2026_2.tif");
        is(n.to_write("/p/m31.tif", &names, &taken), "/p/m31.tif"); // from a project: the user's
        n.picked("/p/stacked.tif", "/q/stacked.tif");
        is(n.to_write("/p/stacked.tif", &names, &taken), "/p/stacked_3.tif"); // another folder only
        n.picked("/p/stacked.tif", "/p/best.tif");
        assert!(n.own);
        n.suggested();
        n.chosen();
        is(n.to_write("/p/stacked.tif", &names, &taken), "/p/stacked.tif");
        assert_eq!((unnumbered("m31"), unnumbered("m31_12"), unnumbered("_2")), ("m31", "m31", "_2"));
    }

    #[test]
    fn a_path_taken_apart_and_put_together() {
        let def = ("/photos", "stacked", "tif");
        let p = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
        assert_eq!(parts("", def), p("/photos", "stacked", "tif"));
        assert_eq!(parts("night.JPEG", def), p("/photos", "night", "jpg"));
        assert_eq!(parts("/a/b/m31.v2.fits", def), p("/a/b", "m31.v2", "fits"));
        assert_eq!(Path::new(&joined("/a", "x:y?", "tif", "stacked")), Path::new("/a").join("x_y_.tif"));
        assert_eq!(Path::new(&joined("/a", "  ", "tif", "stacked")), Path::new("/a").join("stacked.tif"));
    }
}
