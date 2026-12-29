//! A short tour of a tab: a few pages on what is where and how to start,
//! shown the first time the tab is opened (unless turned off) and on request
//! (Tour ▾ at the top right).

use super::i18n::tr;
use super::Prefs;

/// The tabs that have a tour (bit i of `Prefs::tours_seen`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TourTab {
    Stitch = 0,
    Stack = 1,
    Finish = 2,
    Timelapse = 3,
}

#[derive(Default)]
pub struct Tour {
    open: Option<TourTab>,
    page: usize,
}

/// A page: title and lines.
type Page = (&'static str, Vec<&'static str>);

fn pages(t: TourTab, night: bool) -> Vec<Page> {
    match t {
        TourTab::Stitch => vec![
            (tr("Panorama stitcher"), vec![tr("Left: the photos, and steps 1 and 2 – finding points and matching the pairs."), tr("Middle: the preview (Image + keypoints, Pair matches, Panorama)."), tr("Right: steps 3 and 4 – projection and composing – and saving.")]),
            (tr("The quick way"), vec![tr("Add the photos, then ▶ Run all steps."), tr("Check the preview and ⬇ Save panorama."), tr("A Preset (left) sets values for the kind of photos.")]),
            (
                tr("When something goes wrong"),
                vec![
                    tr("Choose another Reference photo: the one in the middle of the panorama is usually best."),
                    tr("Pair matches shows each pair: one with few inliers can be matched again, or by hand with ✚ Control points."),
                    tr("✐ Source masks choose which photo shows a moving person, a tree in the wind or a ghost."),
                ],
            ),
            (tr("Straighten and frame"), vec![tr("⟷ Auto horizon levels a bent horizon; Yaw, Pitch and Roll turn the view by hand."), tr("✂ Crop draws the part to keep; ◧ Fill empty areas completes the empty corners."), tr("✎ Post-process takes the saved panorama on to the Post-processing tab.")]),
        ],
        TourTab::Stack => vec![
            (tr("Star stacking"), vec![tr("Many exposures from a tripod are aligned on the stars and combined: less noise, or star trails."), tr("The landscape stays sharp: the sky and the foreground are handled apart.")]),
            (tr("The files"), vec![tr("Left: put the files into groups – light frames (the sky); darks, bias and flats if you have them; a foreground image for the landscape."), tr("Drag files onto the window, or Add… in a group.")]),
            (tr("Settings and run"), vec![tr("Composition: what to make (a stack, star trails …). Sky region: where the sky is – ◎ Detect sky, then correct it with the brush."), tr("◐ Quick preview checks it on a few frames; ▶ Start makes the stack."), tr("Advanced holds sigma clipping, frame rejection, RAW conversion and the rest.")]),
            (tr("Then"), vec![tr("Use in Post-processing: stretch, colours, noise."), tr("Stacked panels of a panorama go on to the Panorama tab.")]),
        ],
        TourTab::Finish => {
            let mut first = vec![tr("Open any image: a saved panorama, a stack or a photo."), tr("The sections on the left work from top to bottom: turn and crop, white balance, light, colour, detail.")];
            if night {
                first.push(tr("Linear data from a stack (FITS / XISF): Stretch makes it visible."));
            }
            vec![
                (tr("Post-processing"), first),
                (tr("Compare and crop"), vec![tr("◐ Compare (or hold B) shows the image before the adjustments."), tr("✂ Crop draws the frame on the image."), tr("Sky and foreground adjusts each part on its own, with a mask.")]),
                (tr("Save"), vec![tr("On the right: size and format, then ⬇ Save."), tr("A Preset keeps a look; Keep settings gives the next image the same one.")]),
            ]
        }
        TourTab::Timelapse => vec![
            (tr("Timelapse"), vec![tr("Add the frames (a folder works); they play in file-name order."), tr("▶ Play under the picture plays the video as it will be."), tr("⇤ Start here and End here ⇥ cut off the ends (e.g. you at the camera); Leave out takes out single frames.")]),
            (tr("Look and mask"), vec![tr("Look: the same adjustments for every frame; the mask lets the sky and the foreground differ."), tr("Deflicker evens out jumps in brightness between frames.")]),
            (tr("Video"), vec![tr("Format, size and frame rate, then ▶ Make video."), tr("Camera move: a slow slide or zoom over the whole video.")]),
        ],
    }
}

impl Tour {
    pub fn open(&mut self, t: TourTab) {
        self.open = Some(t);
        self.page = 0;
    }
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Draws the tour; returns the preferences when they were changed in it.
    pub fn ui(&mut self, ctx: &egui::Context, prefs: Prefs) -> Option<Prefs> {
        let t = self.open?;
        let mut p = prefs;
        let pages = pages(t, prefs.night);
        self.page = self.page.min(pages.len() - 1);
        let (title, lines) = &pages[self.page];
        let r = egui::Modal::new(egui::Id::unique("tab_tour")).show(ctx, |ui| {
            ui.set_width(460.0f32.min(ctx.content_rect().width() - 60.0));
            ui.horizontal(|ui| {
                ui.heading(*title);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✖").clicked() {
                        self.open = None;
                    }
                });
            });
            ui.add_space(4.0);
            for l in lines {
                ui.horizontal_wrapped(|ui| {
                    ui.label("•");
                    ui.label(*l);
                });
            }
            ui.add_space(8.0);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut p.tours, tr("Tour of each tab at its first opening")).on_hover_text(tr("Off: tours come only from Tour ▾ at the top right"));
                ui.weak(format!("{} / {}", self.page + 1, pages.len()));
                if self.page > 0 && ui.button(tr("‹ Back")).clicked() {
                    self.page -= 1;
                }
                if self.page + 1 < pages.len() {
                    if ui.button(tr("Next ›")).clicked() {
                        self.page += 1;
                    }
                } else if ui.button(egui::RichText::new(tr("Done")).strong()).clicked() {
                    self.open = None;
                }
            });
        });
        if r.should_close() {
            self.open = None;
        }
        (p != prefs).then_some(p)
    }
}
