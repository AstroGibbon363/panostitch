//! The logo: the window's icon, and the start picture of an empty canvas (the
//! logo, the program's name and version, and what to do first). The files are
//! made by tools/make_logo.py.

use egui::{Align2, Color32, FontId, Rect, Vec2};

/// The program's name as shown to people (the start picture, the window's title).
pub const APP_NAME: &str = "PanoStitch";

static LOGO: &[u8] = include_bytes!("../../assets/logo/logo-dark.png");
/// The author's own logo (the gibbon), shown in the Help.
static AUTHOR: &[u8] = include_bytes!("../../assets/logo/author.png");
static ICON: &[u8] = include_bytes!("../../assets/logo/icon.png");

/// Name and version, e.g. "PanoStitch 0.5.0".
pub fn name_version() -> String {
    format!("{APP_NAME} {}", env!("CARGO_PKG_VERSION"))
}

/// The window's icon.
pub fn icon() -> Option<egui::IconData> {
    let i = image::load_from_memory(ICON).ok()?.to_rgba8();
    Some(egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() })
}

/// A picture of the logos as a texture, loaded once per window.
fn texture(ctx: &egui::Context, name: &str, file: &[u8]) -> Option<egui::TextureHandle> {
    let id = egui::Id::unique(name);
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let i = image::load_from_memory(file).ok()?.to_rgba8();
    let c = egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw());
    let t = ctx.load_texture(name, c, egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR });
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

/// Who made the program: the author's logo with the program's version and the
/// author's name. True when clicked.
pub fn author(ui: &mut egui::Ui) -> bool {
    ui.horizontal(|ui| {
        let picture = texture(ui.ctx(), "author_logo", AUTHOR).is_some_and(|t| {
            ui.add(egui::Image::new((t.id(), Vec2::splat(56.0))).sense(egui::Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(super::help::SITE).clicked()
        });
        let name = ui.vertical(|ui| {
            ui.add_space(9.0);
            ui.label(egui::RichText::new(name_version()).strong());
            ui.link(crate::trf!("Made by {}", "AstroGibbon")).on_hover_text(super::help::SITE).clicked()
        });
        picture || name.inner
    })
    .inner
}

/// The start picture: fills the rest of `ui` as an empty canvas, with the logo,
/// the name and version, and `hint` (what to do first) under it.
pub fn splash(ui: &mut egui::Ui, hint: &str) {
    let size = ui.available_size().max(Vec2::splat(50.0));
    let (resp, p) = ui.allocate_painter(size, egui::Sense::hover());
    let r = resp.rect;
    p.rect_filled(r, 0.0, Color32::from_gray(18));
    let p = p.with_clip_rect(r);
    let tex = texture(ui.ctx(), "app_logo", LOGO);
    let shape = tex.as_ref().map_or(1.0, |t| t.aspect_ratio());
    let high = (0.36 * r.height()).min(0.6 * r.width() / shape).min(210.0);
    let title = p.layout_no_wrap(name_version(), FontId::proportional(26.0), Color32::from_gray(225));
    let mut job = egui::text::LayoutJob::simple(hint.to_string(), FontId::proportional(14.0), Color32::from_gray(165), (r.width() - 40.0).clamp(40.0, 560.0));
    job.halign = egui::Align::Center;
    let text = ui.fonts_mut(|f| f.layout_job(job));
    let (g1, g2) = (18.0, 12.0);
    let logo = tex.filter(|_| high >= 40.0);
    let top = if logo.is_some() { high + g1 } else { 0.0 };
    let mut y = r.center().y - (top + title.size().y + g2 + text.size().y) / 2.0;
    let x = r.center().x;
    if let Some(t) = logo {
        let b = Rect::from_min_size(egui::pos2(x - high * shape / 2.0, y), Vec2::new(high * shape, high));
        p.image(t.id(), b, Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)), Color32::WHITE);
        y += high + g1;
    }
    let b = Align2::CENTER_TOP.anchor_size(egui::pos2(x, y), title.size());
    p.galley(b.min, title.clone(), Color32::WHITE);
    y += title.size().y + g2;
    // A centred text is laid out around its own x = 0.
    p.galley(egui::pos2(x, y), text, Color32::WHITE);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{} – {hint}", name_version())));
}
