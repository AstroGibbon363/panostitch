# Changes

## v0.4.8

Released 2026-12-18. The sky / foreground mask as a real greyscale mask with a soft brush; smaller panoramas averaged down properly (less noise); Temperature, Tint and Sharpen that go far enough; Stretch back in the Panorama tab's Simple mode.

- **The sky / foreground mask works like a layer mask in GIMP or Photoshop:** every spot can be anything from foreground through grey (both looks mixed) to sky, and the brush has a **size**, a **softness** (the outer part of its radius that fades out; the outline shows the hard core) and a **strength** (how far one stroke moves the mask; going over the same place again in one stroke does not add up, a new stroke does). The global **Soft edge** slider is gone: it blurred the whole mask's border, not the brush, which was confusing. Presets and Timelapse projects saved before open as they looked (the old soft edge becomes grey in the mask). The fisheye sky circle has **Circle edge** (% of its radius) for a radial gradient. Post-processing and Timelapse.
- **Temperature and Tint go far enough for badly coloured pictures:** both run −100 … 100. The temperature now follows the colours of real light (black body), from 2,000 K (sodium street lights) to 25,000 K; the old ends (a quarter more red or blue) could not neutralise tungsten or sodium light. Tint goes about five times as far. Tick **K** next to the slider to set the temperature in kelvin, the colour of the light the picture is corrected for (3200 K for tungsten, 6500 K = no change); the choice is kept.
- **Sharpen** goes to 5 (was 2), its radius to 10 px (was 5).
- **Panorama tab: 5 · Stretch is back in Simple mode** (Night mode): it was left out with the advanced settings, but a night panorama needs it.
- **Sky and foreground no longer closes by itself** when its name changes (the • that marks it in use): the section folded up after the first change.
- **A smaller panorama is also less noisy:** below 100 %, each output pixel is now the average of the photo pixels it covers (averaged copies at ½, ¼, … of each photo, chosen per spot, as the projection shrinks some parts more than others). Before, it took one interpolated point, so shrinking to 25–50 % left the noise as it was. At equal sharpness the noise drops by up to half where the photos are shrunk most; stars stay as sharp. (A Mercator or cylindrical view enlarges the sky towards the top, so there the photos are not shrunk and nothing changes.)
- Manual: chapters 4.6, 9, 10 and 13 in all six languages.

## v0.4.7

Released 2026-12-12. Saved images carry their colour profile and the camera's data; the file type in plain sight; fixes from a review of the whole program.

- **A colour profile in every saved TIFF, PNG and JPEG** ([#6](https://github.com/AstroGibbon363/panostitch/issues/6)): the files had none, so darktable showed a PNG panorama much lighter than PanoStitch did, until sRGB was set by hand. Photos and stretched images are now tagged sRGB, linear data linear sRGB, and stacks saved in Adobe RGB as Adobe RGB (the note in the Stacking tab no longer asks you to assign it in your editor). Post-processing and the Stitcher keep the colour space of what they opened: an Adobe RGB stack stays Adobe RGB, a phone photo in Display P3 stays Display P3 (before, such pictures were shown and saved as if they were sRGB, a little dull in other programs).
- **The camera's data (EXIF) goes into the panorama** ([#7](https://github.com/AstroGibbon363/panostitch/issues/7), thanks to Silvio Grosso for the report): camera, lens, exposure time, aperture, ISO, focal length, date and time of the reference photo, from RAW, JPEG, TIFF and PNG photos; the panorama is marked as upright and as made by PanoStitch. Post-processing keeps the data of the file it opened, so it survives *⬇ Save & post-process*.
- **Camera data (EXIF)**, a check box above Save in the Panorama and Post-processing tabs: untick it to save without the camera data. Next to it, **GPS position**: the place the photo was taken goes along only when ticked, so shared pictures don't give it away. Both remembered; the colour profile is saved either way.
- **The file type is easier to find:** the save dialog lists the types (on Windows *Save as type* was empty, so only typing `.jpg` gave a JPEG), and **Format: automatic** follows the photos and says what it picks: JPEG for JPEG photos (phones), FITS / XISF for astronomy files, else 16-bit TIFF. A name typed without a type gets the chosen one, in Post-processing too (it failed before).
- **Ignore EXIF orientation** (Star stacking, RAW conversion; `panostack --ignore-orientation`): a safety switch for sets whose orientation tags are wrong or mixed. Off by default.
- **Cancel stops stacking at once while frames load or combine:** it waited until every frame had been decoded, calibrated and aligned (minutes with a few hundred RAW frames, the computer fully busy); the frames not started are now skipped. A cancelled time-lapse no longer post-processes and saves a half-combined frame.
- **Damaged files give an error, not a crash report:** FITS headers with a non-ASCII character or an impossible image size, XISF files with a broken geometry, block list or sizes, and damaged project files (pair numbers, point lists, mask sizes; a mask size could take the program down).
- **Small images:** cropping a tiny image hard, or shrinking a thin strip a lot (a 2-pixel-high crop saved at a small size), stopped with an error; the size shown for the saved picture could be one pixel off the file's.
- **Ignore EXIF orientation** clears a sky region already drawn when the frame turns (it no longer fitted), and says so.
- **16-bit PNG files are written row by row:** saving one took a second full copy of the picture in memory (the image library's byte-order copy), which mattered for large panoramas near the memory limit.
- **Time-lapse image sequences played forward and back:** the way back was written from an 8-bit copy, so 16-bit TIFF / PNG frames lost their depth; the frames are now copied as they are.
- **Downloads for macOS again:** `PanoStitch.app` for Macs with Apple Silicon and with Intel, plus `panostack`. The app is not signed by Apple, so the first start needs *Open Anyway* in System Settings → Privacy & Security (README, manual 1.2). The automatic tests run on a Mac too, but no one has tried the window on a real Mac yet: reports are welcome. Mac builds no longer hold up a release (GitHub's Mac machines are sometimes slow to start); the macOS zip is added when it is ready.
- Manual: *Colour profile and camera data* and the file types in chapter 13 (Saving), the orientation switch in chapter 8, all six languages.

## v0.4.6

Released 2026-12-09. Stability fixes: phone photos upright and linked, loading on a PC with little memory, tabs left busy in the background, undo right after a change.

- **Photos from phones upright:** portrait JPEG, TIFF and PNG photos (phones and cameras store them sideways with an orientation tag) came in lying on their side; only RAW files were turned. Star stacking still reads frames as the sensor recorded them.
- **Pairs no longer rejected for wrong matches outside the overlap:** a pair needed its inliers to be a fifth of *all* its matches, so repeating patterns (a railing, tiles, windows) and things near a hand-held camera, which give many wrong matches, got real overlaps rejected and photos left unlinked (the first two of five phone photos in a café, reported on Windows). Only the matches where the two photos overlap count now (as Brown and Lowe meant it), and 50 inliers agreeing on one transform make a pair whatever their share. A row of five portrait photos from a tower: all linked with every preset (before: two photos unlinked with *day landscape*).
- **A preset for photos taken by hand:** **handheld / phone / indoors** (more corners, looser matching for the hand's small shifts).
- **Photos load as many at a time as the free memory allows:** loading a panorama of many RAW files decoded up to 23 of them at once (about 430 MB each), whatever the memory; with 6 GB a 120-photo panorama ran out within 3 seconds and the program was killed. Each photo now starts once the memory for it is free, measured on the first one; under 6 GB the 120 photos load in 17 s.
- **Less memory for a loaded panorama:** a photo not much larger than its copy for the screen serves as it (half-size RAW files), about a quarter less memory.
- **Memory limits of containers and slices** (Linux cgroups: Docker, systemd) are followed; the program planned with the whole machine's memory. **`PANOSTITCH_MAX_MEMORY=6`** keeps the program to 6 GB on any system.
- **A tab finishing in the background no longer stays busy:** a job that ended while another tab was on show (e.g. saving after *⬇ Save & post-process*) was only taken in once its tab was shown again; until then closing warned that the stitcher was still working and the window kept redrawing.
- **↶ Undo right after a change** (Panorama and Post-processing): the button stayed grey for 0.4 s after a change, so a quick click did nothing.
- **Tests by real clicks** for the main steps of every tab: the panorama (photos dropped on the window, *Run all steps*, the projection menu, auto exposure, even out, crop), star stacking (preset, *Start*, *Use in Post-processing*), post-processing (a slider dragged, a quarter turn, undo) and timelapse (deflicker, play forward and back, numbered images, *Make video*). They found the two fixes above.
- Manual: the memory notes in all six languages.

## v0.4.5

Released 2026-12-05. The double-click on a slider's rail.

- **Double-click on a slider's rail now resets it** ([#2](https://github.com/AstroGibbon363/panostitch/issues/2), thanks to frivoal for testing): in v0.4.4 only a double-click on the number box worked, because the slider's rail never reported clicks; the test had clicked the box. A test now double-clicks every slider in the window as a user would. Two clicks also count as a double-click up to 0.5 s apart (as on macOS and Windows), not 0.3 s.

## v0.4.4

Released 2026-12-04. Double-click a slider for its default value; RBF background extraction without a sky region drawn.

- **Double-click a slider** to set it back to its default value, in every tab (also the yaw / pitch / roll boxes: back to 0°). Thanks to frivoal ([#2](https://github.com/AstroGibbon363/panostitch/issues/2)).
- **RBF background extraction without a sky region:** with no sky region drawn (the whole frame is sky), only the polynomial was offered and **Show the samples** showed nothing; RBF and its samples work there now, as with All sky. A note says when there are no samples to show yet.

## v0.4.3

Released 2026-11-30. The manual rewritten by tab, and the saved Dark / Modern look shown right from the start.

### Manual
- **The manual, rewritten by tab:** 1 Getting started (the four tabs, the top bar, the welcome window), 2–7 the Panorama tab, 8 Star stacking, 9 Post-processing, 10 Timelapse, 11–16 for all tabs (RAW, FITS, saving, troubleshooting, command line, files). It was a panorama manual with the other tabs added at the end, still described the window of v0.3 (*RAW via* and *half size* in the left column, *Dark* and *Modern* in the top bar) and called Post-processing and Timelapse *in development*. F1 opens the new chapter of each tab. All six languages; the Czech and German manuals no longer name tabs in English.

### Fixes
- **Dark and Modern at the first start:** with a light desktop theme, the saved *Dark* / *Modern* choice came up light and classic (the boxes ticked, the window not), until a box was ticked again. The window now follows the choice, not the desktop's theme.

## v0.4.2

Released 2026-11-29. A simpler window: Day / Night mode, Advanced sections, a welcome window and a short tour of each tab; file names under the output path fields.

### Simpler window
- **☀ Day / ★ Night** (top right): Day shows only what daylight photos need and hides the tools for the night sky (the Star stacking tab, display modes, stretching linear data, neutral background, star reduction, FITS / XISF, linear saving). Hiding changes no setting; a line lists hidden settings that are in use. Night photos opened in Day mode bring a hint to switch.
- **Advanced ▸** sections in every step for the rarely needed settings (matching parameters, RAW reading, the crop in numbers, a timelapse's camera move, the stacking options beyond composition and sky region). The reference image, the features and the composing step stay in view.
- **Welcome window** at the first start: language (English by default), Day or Night, the tabs, how to start; it can be turned off, **Tour ▾** opens it again. A **short tour of each tab** comes the first time the tab is opened, and from **Tour ▾ → This tab**. *Dark* and *Modern* moved into an **Appearance** menu, so the top bar fits 1280 px in every language.

### Fixes
- **Long file paths:** the output file fields (Post-processing, Timelapse, Star stacking) show only the start of a long path; the file name and its folder are now written under them (the whole path on hover).
- **Star stacking:** the kind of distortion correction in the progress line is translated; the process log says it is technical and in English (its lines stay so).

## v0.4.1

Released 2026-11-26. Fixes only: a crash in the curves, the empty hole at the zenith, an empty PowerShell window on Windows, small screens, portrait photos in Star stacking, and texts left in English.

### Fixes
- **Crash in the curves (Post-processing):** a point added right next to another (closer than 2 % of the width) and then dragged stopped the program. Points are no longer added on top of each other, and dragging can no longer fail; the same for dragging a very small crop frame (Post-processing and Panorama). Found by a new test that drives the window with thousands of random clicks, drags, wheel turns and keys.
- **No empty blue window on Windows:** the file dialogs (drawn with PowerShell) and the external RAW decoders opened a console window of their own next to them. They run without one now.
- **Portrait photos upright in Star stacking:** frames shot with the camera turned were shown and stacked lying on their side, so the sky region had to be drawn on a sideways picture. They are now turned upright by the base frame's orientation, after the calibration (which needs the sensor's own orientation): the preview, the sky region and the saved stack are upright. Projects and settings saved before with a sky region drawn by hand keep the old orientation, so the drawn line still fits.
- **Star stacking in your language:** the progress, the errors and the reasons why a frame was left out (*alignment failed: star patterns do not agree*, *few stars – clouds?* …) and the columns of the frame report came in English; they are translated now (the command line keeps English).
- **No empty hole at the zenith (or nadir):** in a spherical, cylindrical, Mercator, Hammer or Mollweide panorama, a photo that has the zenith in it had the cap between its edge and the pole left out (its outline goes round the pole, and only what the outline spans was rendered), so the top showed an empty patch, and the canvas stopped short of the pole. The outline is now closed over the pole; the last row at the pole is no longer black.
- **No crash on bad values:** sorting for a median or a quantile (stretch, sky detection, star lists, the matching) could stop a background job with *"comparison function does not correctly implement a total order"* when a value was not a number (NaN), e.g. at the edge of an extreme panorama view. Such values now sort last.
- **Presets no longer change the exposure:** *astro / night landscape* added +1 EV on top of the Exposure slider; a preset now sets only how to match and project. Brightness stays with **Exposure (EV)** and **Auto exposure**.
- **Smaller screens (1280 × 720, 1366 × 768):** in the Panorama tab the memory estimate under *Output size* wraps instead of widening the right panel until the preview covered its left edge (cut-off labels, Czech and Spanish especially). A new test renders every tab in every language at these sizes and fails on any text cut off or panel overlap.
- **Untranslated texts translated:** the line above the panorama (projection, typical error, colour legend), the pair menu (inliers, rejected, none), *full* output size, *automatic* format, the model name in pair messages, the Post-processing summary (*In use: …*), its preset menu, the stacking result line and base frame label, the Timelapse *RAW via* tip. The stacking note under the post-processing options now follows a change of language.
- **Clearer controls:** *Save linear / stretched* are radio buttons (a highlighted label next to a plain one did not read as a choice); **Low** and **High** stand before their sliders; the *Simple* switch lost its ✓ (it looked ticked when off); zoom is **+** / **−** in the Panorama toolbar, so it takes fewer lines; the pair message is readable size; Post-processing's output size reads *full size* instead of *0 px*, and the output file field shows the whole path on hover.
- **Display modes:** the *Display* menu with **Low** / **High** above the preview (Panorama, Stacking and Post-processing tabs) no longer runs under the panel on the right when the window is narrow: it moves to the next line.

## v0.4.0

Released 2026-11-25. New since v0.3.2: the Post-processing and Timelapse tabs, night panoramas up to the zenith, star stacking with RBF background extraction and new stretches, wavelet noise reduction, six languages and in-app help.

### Star stacking
- **RBF background extraction** for frames that are all sky (deep sky): a flexible surface through a grid of sky samples that follows several glows or a bright corner where a polynomial cannot. Stars, galaxies, nebulae, the Milky Way and their surroundings are left out of the samples automatically, so a galaxy keeps its faint halo. **Samples per line**, **Grid tolerance** and **Smoothing** as in Siril; **Show the samples** marks the used and left-out ones on the result. Landscapes keep the polynomial.
- **Stretches:** the stretch is now called **MTF stretch** (automatic stretch kept), joined by **Arcsinh** (keeps star colours) and **GHS**, with their black point (and symmetry point) measured on the sky background.
- **Colour calibration** has two modes: **Auto** (as before) and **Manual**: drag a background area and a white reference on the result, then temperature and tint.
- **Save linear or stretched:** *Linear (for processing)* / *Stretched (for viewing)*, whatever the format (until chosen: FITS / XISF linear, others stretched). The old button that switched all processing off is gone.

### Noise reduction
- **Wavelet noise reduction** in place of the old smoothing: the image is split into layers of detail and the small wiggles of noise are shrunk in each, keeping stars and edges. The noise is measured area by area, so it works on linear and stretched images alike. **Colour noise** uses it on the colour layers only (the brightness stays exactly), in the Post-processing tab and in star stacking.

### All tabs
- **Linear or stretched** when saving the panorama and in Post-processing too (Post-processing saves only the linear steps then: turn and crop, background, colour calibration, white balance), each explained where it is chosen.

### Panorama tab
- **Crop in the Panorama tab:** **✂ Crop** above the view draws a frame on the panorama (drag, adjust edges and corners, move). Only that part is rendered and saved, so a big panorama needs less memory and no trip to Post-processing just to crop.
- **⬇ Save & post-process…** above the view saves the panorama and opens it in the Post-processing tab.
- **Post-processing memory check:** the memory needed to save was worked out for the whole image even when it was cropped, so a crop never got past "not enough memory". It now counts the cropped size, and the message says it means RAM (free disk space does not help).
- **Display modes as in Siril** (view only): Linear, Logarithm, Square root, Squared, Asinh, AutoStretch, Histogram equalisation, with **Low** and **High** cut-offs (applied exactly, so a narrow range of faint linear data is not posterised). In the Panorama tab and the Star stacking result (also *As processed*, the tab's own stretch) and in Post-processing.
- Memory: the undo history shares the matched points of the pairs instead of copying them at every step.

### Stability (star stacking)
- The frame report and *Save result…* no longer copy the whole stacking result (about 1.2 GB for 24 MP) at every redraw or save.
- *Save result…* reports correctly whether it saved linear or stretched data, and a crash while saving is reported instead of hanging.
- Histograms are counted once per image instead of at every redraw.

### Post-processing tab (new)
- The last steps on a stacked or stitched image in one place: turn and crop (any angle, empty corners cut away, crop to 3:2 / 16:9 / 1:1 …), stretch, white balance, light, curves, colour, noise, star reduction, sharpening, and saving at a chosen size (e.g. 2048 px for forums) with JPEG quality.
- **Stretches:** MTF (automatic, each colour on its own by default, or manual), Arcsinh and Generalized Hyperbolic (GHS), both also inverse; "Keep star colours"; black and symmetry point from the sky background.
- **White balance** on linear light, before the stretch: sample a grey rectangle on the preview, neutral background, temperature and tint.
- **Light:** exposure, contrast, highlights, midtones, shadows, whites, blacks. **Curves** for RGB and each colour.
- **Display modes** as in Siril (linear, log, square root, squared, asinh, AutoStretch, histogram equalisation): only the view changes.
- Live preview on a small copy; saving processes the full image with the values measured on the preview, so the file looks like the preview. Compare with the starting point (hold B).
- Results come in from the stacking tab ("Use in Post-processing") and the stitcher ("Post-process" after saving).
- **Undo / redo** (Ctrl+Z, Ctrl+Y), **crop on the image** (draw, resize or move a frame on the whole image), and **presets** that save the look (not the turn, crop or size) to apply to other images.
- **Sky and foreground:** looks of their own for the sky and the foreground (light, temperature, colour, detail) through a mask painted with a brush or found by "Detect sky", with a soft edge. The mask lies on the image, so it stays in place when turning or cropping.

### Timelapse tab (new)
- Makes a video from a sequence of landscape frames shot from a tripod.
- **Look** for the whole frame, the sky and the foreground (the Post-processing light and colour sliders, the same brush mask and sky detection, or a disc inside a fisheye's image circle with an optional radial gradient), shown on the selected frame. Optionally every frame starts from the Post-processing tab's look; the automatic stretch is measured once, so the video does not flicker.
- **Camera move:** a slider-like move across the frame (the view a few percent smaller, gliding left, right, up or down, with a gentle start and stop) and a slow zoom; the preview outlines where the video starts and ends.
- **Deflicker** (light or strong) of brightness and of each colour, region by region on a coarse grid, so large-scale changes in one part of the frame are evened out too; slow changes such as dusk stay.
- RAW frames are read with the fast built-in decoder by default; **RAW via** can choose RawTherapee (applies its `.pp3` edits, about ten times slower) or another installed decoder. The tab says how many frames have `.pp3` files.
- Video shapes: as the frames, 16:9, 3:2, 4:3, 1:1 square (all-sky fisheye) and 9:16 vertical (phones); resolution up to 4K (never scaled up), frame rate, play forward then back, hold the last frame.
- **Output:** MP4 (H.264) and WebM (VP9) through ffmpeg when it is installed (or next to the program); animated GIF and numbered TIFF / PNG / JPEG images built in.
- Runs in the background with a progress bar (time elapsed and left) and Cancel, then a report: frames, video size, frame rate and length, time taken, file and its size.
- **Projects** (`.tlproj`): the frames, looks, mask and every video setting; frames are found again after the folder moved.
- Up to eight frames at a time, fewer when memory is short (120 fisheye RAW frames: 56 s → 46 s).

### Night panoramas
- **Sky-only frames match by their stars.** Where corner features fail (frames near the zenith show nothing but stars), pairs are matched by triangles of neighbouring stars, compared by the angles between them, which neither the camera's turning nor the sky's changes. A 120-frame all-sky panorama that left a hole at the zenith (48 frames linked) now links every frame up to the zenith (107 frames; only the nadir shots of grass stay out).
- **A zoom lens that crept** between shots (pointed up, a zoom ring turns by its own weight; 17 → 15 mm in that set): RAW files give each photo's focal length, features are found at the same scale in all of them, and the refinement fits a focal length per zoom setting.
- **The turning sky:** from the capture times, the refinement measures how the sky turned between rows shot minutes apart (it found 14.9°/hour; the true rate is 15.04°), so star pairs and ground pairs agree. When rendering, the stars of every photo are shown as at one moment while the ground and the sky's glow stay in place, so stars meet across rows instead of doubling.
- Pairs of cameras pointing far apart (a row looking up and one looking down) were refused as "folding the image", because the far corners of one photo lie behind the other camera. They are now judged on the part the matches cover.

### Speed and memory
- **Big panoramas in less memory:** the full-size panorama is rendered in bands of rows when it does not fit in one piece and kept in the file's own format (6 bytes per pixel for 16-bit TIFF instead of about 50); photos read again at full size are kept in half precision. Smart blending renders each band with overlap, so the bands join seamlessly.
- Star stacking loads the calibration frames in parallel (they were read one by one) and loads and measures as many light frames at once as the free memory allows (it was at most 4). 60 frames of 24 MP with darks, flats and bias: 118 s → 81 s on a 28-thread PC, the same result bit for bit.
- Long jobs use at most 85 % of the CPU cores, and memory checks leave 15 % of the memory free, so the PC stays responsive.

### Languages and help
- The window in **English, Czech, German, Spanish, French or Polish**, switched in the top bar (the first start follows the system's language). Messages from the engine (progress steps, the process log) are still in English.
- The manual in all six languages (Spanish, French and Polish are new).
- **Help** (F1 or **? Help**): the manual inside the program, in the window's language, with contents, search, links between chapters and Back; F1 opens the chapter of the tab on show.

### Comfort
- **Drag and drop** images or folders onto the window (to the tab on show); dropped project files open in their tab.
- **Recent projects** in the top bar, for all three kinds of project.
- The tab, the stacking settings, the timelapse's video settings and the stitcher's RAW settings are remembered for the next session (not files, masks or looks). File dialogs start in the folder used last.
- **Show in folder** after saving a panorama, a stack, a video or a post-processed image.
- Progress bars no longer run off narrow panels: the message and times are written under the bar.

### Stability
- **RAW white balance in stacking:** *Average of image* and *Daylight* gave wrong colours with the built-in decoder: the grey-world average could miss the blue pixels entirely, and Daylight applied no white balance at all (the camera colour matrix was read from a field the RAW library no longer fills). Both now match LibRaw.
- **Alignment:** a frame whose star match was degenerate (the same few stars matched over and over) could be accepted with a folded, mirrored transform and smeared across the whole stack, tinting it (e.g. red from car lights). Alignments that flip the frame or scale it beyond 0.6–1.6× are now refused, and the frame is reported as failed.
- **Post-processing white balance on stacks:** with the automatic stretch measuring each colour on its own (the default for linear data), temperature, tint and a sampled grey were measured away and had almost no effect. They now act on top of the stretch.
- Sorting star distances and fit errors cannot crash on an invalid number (NaN) any more.

### Reports and times
- After stacking and after saving a panorama, a short report: photos / frames used, time taken, result size, file and its size, or what went wrong.
- The stacking progress bar shows the time elapsed next to the time left; the stitcher's status line shows the time elapsed while it works.

## v0.3.2

Bug fixes for star stacking.

- **RAW white balance in stacking:** *Average of image* and *Daylight* gave wrong colours with the built-in RAW decoder. The grey-world average could miss the blue pixels entirely, and Daylight applied no white balance at all, because the camera colour matrix was read from a field the RAW library no longer fills. Both now match LibRaw. *Camera* falls back to the daylight balance for files without one.
- **Alignment:** a frame whose star match was degenerate (the same few stars matched over and over) could be accepted with a folded, mirrored transform and smeared across the whole stack, tinting it (for example red from car lights). Alignments that flip the frame or scale it beyond 0.6–1.6× are now refused, and the frame is reported as failed.
- Sorting star distances and fit errors cannot crash on an invalid number (NaN) any more.

## v0.3.1

Stability, ease of use, and testing on real data.

### Panorama tab
- **Output size** (10–200 %) with quick buttons ¼, ½, full and 2×. A line under it shows how much memory and disk space the save needs and warns when it won't fit.
- RAW photos loaded at half size for speed are reread at full size when saving, so a 100 % panorama has the camera's full resolution.
- Finer **Yaw / Pitch / Roll** controls: Pitch and Roll sliders are fine near 0°, a drag box moves in 0.02° steps, and ◀ ▶ buttons step 0.1° (1° with Shift).
- The astro preset is 1 EV brighter and keeps more stars near the corners.

### Stacking tab
- **Save as** row: name suggestions, a format dropdown, the output folder, and a warning when the file already exists.
- Estimate of the space the frames need, kept in memory or on disk, with a warning when there isn't enough.
- **Presets**: Milky Way landscape, Star trails, Deep sky.
- Progress bar with time left, one Cancel button, readable explanations, "All sky" region.
- RAW frames are never rotated when stacking; noisy master flats are smoothed.

### Both tabs
- Output formats: TIFF, PNG, JPEG, FITS, XISF.
- Keyboard shortcuts: Ctrl+S save project, Ctrl+O open project, Ctrl+Enter run, F fit view (shown in tooltips; full list in the manual).
- Asks before closing when there is unsaved work or a job running.
- Side panels can be dragged wider; rows wrap instead of being cut off on small screens.
- The version is shown in the window title.

### Stability
- Long jobs run on separate low-priority threads, so the window keeps responding on slow PCs.
- When memory is nearly full, loading stops and the status line says which images were left out, instead of the PC freezing on swap. A save that won't fit is refused with a suggested output size.
- The output folder is checked before a long job starts, not at its end.
- Large images are shown within the graphics card's texture limit (older and built-in graphics).
- After a crash, `crash.log` in the settings folder has the details and the next start says where it is.
- Windows: no extra console window; a message box explains what to do when OpenGL is missing.

### Downloads
- Ready-made downloads for Linux and Windows only. macOS users build from source (see the README); GitHub's Mac build machines were too often unavailable.

## v0.3.0

Rust version: one native program, no Julia runtime. GPL-3.0 license. Builds for Linux, Windows and macOS.
