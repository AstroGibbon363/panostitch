# Changes

## v0.6.0 (in development)

### Star stacking: one place to save, less to scroll
- **The save box stays in view** at the bottom right: the name, type and folder, **one sentence on what the file will hold**, and **◐ Quick preview** and **▶ Start**. They were at the end of the left column, out of sight on a laptop's screen.
- **Left: Photos, then What to make.** Darks, flats, bias and the foreground image are folded under one line with their number and open by themselves when some are added. Normalisation and the frames' gradient are folded under **Even out the frames**. The preset, the composition and the sky region are in view at 1280 × 720.
- **The picture is always shown as it will be saved.** The View menu is gone from this tab; linear data has one tick, **Brighten on the screen only**.
- **"Changed since it was saved"** shows next to **⬇ Save result…** when the picture is no longer what the file holds.
- A whole path can be typed as the file's name. **✎ Use in Post-processing** and **⇄ Use in the Stitcher** appear once there is a saved result.

### Panorama: the same save box, a clear row above the picture
- **The save box** at the bottom right, always in view: the format, stretched or linear, what the file will hold with its size in pixels, **◐ Preview**, **⬇ Save panorama…** and **⬇ Save & post-process…**. How much memory and disk it needs shows on the button, and in the box only when there is not enough. The output size and the camera data are under **Size of the file**, above it.
- **Two rows of buttons above the picture instead of four:** the grid, the sky grid with its choices and the zoom buttons are in one menu, **Show ▾**, which stays open while you tick; **◧ Fill empty areas** is next to **Auto crop**; undo and redo are **↶ ↷**.
- The report of a finished job shows at the top of the right column.
- **Photos that could not be linked are named above the picture** (issue #9), with **show unlinked images** and **✚ Control points…** next to them, also in Simple. The tick was in a closed Advanced section, and the Czech message called it by another name. The message after matching is right about them when they are shown, and writes 45–51 instead of every number. ✚ Control points there opens with such a photo beside its linked neighbour.

### Post-processing and Timelapse: a colour mixer
- **Hue, saturation and brightness of eight colours, each on its own** (red, orange, yellow, green, aqua, blue, purple, magenta), under **Colour → Colour mixer**; also for the sky, the foreground and each mask apart. Each slider's rail shows what it makes of its colour. Neighbouring colours blend into each other, so a sky gets no edges, and nearly grey areas are left alone: in a dark sky their colour is mostly noise.
- **◎ Pick in the picture:** drag up or down on a colour in the picture, and the sliders of the colours found there move.
- With the saturation at 0 the mixer sets how light each colour comes out in black and white.
- On the command line: `panocli finish … --mix blue=0,20,-30`.

### The window: larger text, fewer sections
- **Text size** in Appearance ▾, from 80 to 200 %, also with Ctrl and + or −; it is remembered. The top bar takes two rows when it does not fit into one.
- **Hide the sections you don't use:** right-click a section's header, or tick them in **Appearance ▾ → Sections shown**. A line at the end of the column says what is hidden and brings it back. What is set in a hidden section keeps working.
- Appearance ▾ stays open while you try things.
- **1:1** in Post-processing shows one pixel of the preview per pixel of the screen on high-resolution screens too (it showed it enlarged there).

### Panorama: matching finds what it missed
- **Every pair is matched much more surely.** The step that looks for the common shift of two photos (RANSAC) fitted it to four points at a time, and with exactly four the fit was wrong, since v0.3. It lived off lucky hits: in a test, 218 of 1005 true matches were found, now all. Pairs have more points, and some that were "not linked" now are.
- **A photo with good links is no longer left out because they disagree.** Ground near the camera shifts between the shots, so its links differ by some pixels and all were rejected; the strongest now stays.
- **Pairs of pure sky matched by their features count as stars** where the sky turned between the two shots and the star pattern agrees, so the turning is measured right.

- **Photos of the sky are linked by their stars much more surely** (issue #17). The common turn of two photos was looked for with 3000 random tries, where often only one in 90 000 hits it. Now every pair of like triangles of stars is tried. A panorama of 74 photos under broken clouds went from 24 to 263 star links, with one photo left out instead of five, and the turning of its sky is found; two all-sky panoramas got 33 and 63 % more. Checked against the star catalogue, the photos lie as precisely as before. Specks crowded into one small spot no longer link two photos by chance.

### Panorama: night panoramas around the whole horizon
- **The turning sky is measured with JPEG, TIFF and PNG photos too** (issue #12), when they kept their camera data. Only RAW files had their capture time read, so in a panorama from JPEGs shot over 20 minutes Orion was 2.5° off between the rows, or showed twice.
- **Dark ground is linked** (issue #13): grass or a path at night next to one lit thing had no features at all, as their threshold is measured by the strongest corner of the photo. Photos left out are now tried once more with the weak details; photos that link at once are matched as before.
- **The glow of bright stars moves with them** when the sky is turned. It stayed behind as a pale spot beside Jupiter, Capella or Procyon (RAW files too).
- **No gap at the ends of a 360° panorama:** up to a few degrees straight behind could stay black, with light smeared over the ground beside it. The left and right ends now meet.
- **The ends of a wide panorama are not cut off** (issue #20). The view was centred on the reference photo, so when that one was not in the middle, a strip of one end showed at the opposite edge. The view is now turned so that the gap lies behind, and the status line says by how much. A yaw or a reference photo you chose stays, and so does a panorama that goes all the way around.
- **Night panoramas of many photos need less memory:** finding the stars worked on as many photos at once as the processor has threads (about 11 GB with 24), and pre-editing kept the old and the new version of every photo until all were done. With 50 photos of 24 MP and 24 GB of memory the system could close PanoStitch. Both now keep to the free memory.

### Panorama: control points no longer disappear (issue #11)
- **Click the points in any order:** several in one photo first, then the same ones in the other. They wait, yellow and numbered, for their partners. Before, each click replaced the one before it, so only the last was left.
- **Points not used yet are kept** when the editor is closed or shows other photos, and the message says so. They were dropped without a word.
- **◀ Pair and Pair ▶** go through the pairs one by one; the **Pair** menu moves the open editor too.
- **The points stay on their photos** when a photo is moved or removed while the editor is open. They were counted by position and ended up on other photos.
- **✔ Use the points** waits until a matching under way is done, which used to throw the new pair away.

### Panorama: control points decide (issue #10)
- **Photos follow the points you place.** They were weighed like any other points, 4 to 8 against the hundreds of an automatic pair, so a photo in the wrong place moved by a fraction of a pixel; without the refinement, and with the other models, they had no effect at all. A pair placed by hand now counts for more than the automatic pairs around it, and automatic pairs that are then far off are rejected.
- **The status line says how well your points fit,** and when they do not, which pair to look at. Points that mark different things in the two photos are reported and do not decide.

### Panorama: no colour step in the sky (issue #14)
- **Even out looks at the whole overlap** of two photos. It compared them only at their matched points, which at dusk lie on trees and houses and not in the sky, where the step shows; in a 360° night panorama the colour came out no better than as shot. In four test panoramas the difference left between neighbouring photos is now 1.4 to 6 times smaller. Also in day panoramas, where it runs by itself after matching.

### Panorama: Auto horizon on wide panoramas
- **⟷ Auto horizon levels panoramas wider than 200° in one press,** in every projection that can show a straight horizon. It took the strongest edge between light and dark in each column; with pale grass over dark gravel under a night sky that was the edge of the gravel, so it refused ("that does not look right"), or needed several presses. It now looks for the circle around the camera that the most columns agree on. Narrower panoramas are levelled as before.

### Panorama: small project files
- **Project files are much smaller:** two real ones, of 120 and 112 night photos, went from 62.8 and 91.9 MB to 1.9 and 1.4 MB, and open faster. Each point was written as text in every pair it belongs to; now each photo's points are stored once, packed, and the pairs refer to them. Nothing is lost: the pictures come out byte for byte the same. The settings stay readable text.
- **Older projects open as before** and get small when saved again. v0.5 opens a v0.6 project with its settings, but matches the photos again. A damaged project, or one from a newer version, is refused with the reason, and the open panorama stays as it is.

### Messages (issue #15)
- **Saving a panorama works fully in every language.** In all but English, since v0.4, there was no report after saving, **⬇ Save & post-process…** saved the file but did not open it in Post-processing, and **✎ Post-process** did not appear. The program looked for the English word "Saved" in its own message.
- **Errors, and the progress of the video, are told in your language** in all four tabs: files that cannot be read or written, a full disk, a missing ffmpeg or file dialog, photos not found on the star catalogue, vignetting that could not be measured. They were in English.
- **A damaged FITS file is named** in the message; before, it said only "Truncated FITS data".
- **No hints that do not fit:** Simple no longer sends you to the Pair menu, which it does not have; a click on the picture in Star stacking asks for a sky region only while that setting is open; a cancelled stack or video is no longer reported as an error.
- **Why a pair failed is told in your language,** as are the mark of an unlinked photo in the list and the notes on loading, missing files and memory. They were in English everywhere.
- **Photos left out come first** in the report of the matching, before the figures, and the note on the automatic stretch no longer replaces that report.
- **The number of accepted pairs is right** when photos were found on the star catalogue: it said "558 of 6216 pairs accepted (625 of them by their stars)".
- **Night photos that differ in brightness or colour** are named with the difference and the buttons that even them out, as that is not done by itself at night.

### Fixes
- **Portrait JPEG, TIFF and PNG frames are stacked upright,** as RAW ones are. They came out lying on their side. A sky region drawn on such frames in an older project has to be drawn again (or tick **Ignore EXIF orientation**).
- **`panocli pano --size` takes any value.** It was rounded to steps of 5 %, and never below 10 %, so `--size 33` gave 35 %.

### File names: the same rule in every tab
- **A name PanoStitch suggests never replaces a file.** If `stacked.tif` is there, the new one is `stacked_2.tif`; the same for `panorama`, `timelapse` and Post-processing's `…_final`, also when you save twice in a row. The save box says which name it will be, and **replace it** writes over the old file instead.
- **A name you typed or picked yourself is kept,** with a warning if the file exists.
- **Numbered images** (Timelapse) and **Align only** (Star stacking) wrote over older images without a word; they follow the rule too.

### Post-processing: the same save box, one row of buttons
- **The save box** at the bottom right: name, type, folder, what the file will hold with its size, **⬇ Save** and **Save as…**; *changed since it was saved* tells when the picture has moved on.
- **One row of buttons** above the picture instead of three: Low and High of the **View** menu show only for a view that has a range, not for the picture as saved.

## v0.5.0

Released 2026-12-31. The biggest update so far:

- **A simpler window:** ☀ Day / ★ Night shows only the tools for what you shoot, the rare settings are under Advanced, and a welcome window and short tours help at the start.
- **Panoramas up to the zenith:** the sky photos are found on a star catalogue (plate solving), with a sky grid, constellations and sky coordinates in saved FITS files. Satellite trails and hot pixels can be taken out, and a smaller panorama is now also less noisy.
- **Timelapse with a preview:** play the video before you make it, cut off the ends, leave frames out, take out satellites and hot pixels.
- **Star stacking twice as fast,** filters and narrowband from mono cameras combined into colour, hot pixels taken out without darks.
- **New finishing tools:** Texture, Clarity, Dehaze, a softer mask brush, up to five masks, a wider white balance.
- **Also:** Red night for working outside, `panocli` for every tab without a window, and less memory for large panoramas.

Contains every fix of v0.4.1 to v0.4.7. Old projects (`.panoproj`) still open. Please report problems on [GitHub](https://github.com/AstroGibbon363/panostitch/issues).

### Timelapse: play it before you make it
- **Video preview** (next to **Frame**, above the picture): the video as it will be, with its shape, camera move, deflicker and look, played at its real speed with **▶ Play** or Space. The frames are read once first, small, in the background (300 RAW frames of 24 MP: about 45 seconds); after that every change shows at once. Before, the only way to see the deflicker was to make the whole video.
- **Cut off the ends, leave frames out:** a strip under the picture shows every frame, with **⇤ Start here**, **End here ⇥**, **Leave out** and **Use all**, for the frames with you at the camera or a lamp in view. The files are not touched and projects keep the choice. `panocli timelapse --skip-first N --skip-last N`.
- **The strip draws the brightness** of the frames as shot and after the deflicker, so you can see what it evens out.
- **Clean-up in the tab** (it was command line only): take out hot pixels, remove satellites, planes and meteors, smooth the sky and the foreground over 3–9 frames. **Show it on the selected frame** tries it on one frame in a few seconds.
- **Circular fisheye:** the video's shape is set to 1:1 square by itself, so the whole sky stays in. It used to be cut to 16:9.
- **▶ Make video stays in view** at the bottom right, with the number of frames, the length and the size. Keys: Space, ← →, Home, End, I, O, X, F (manual chapter 10).
- **Removing satellites leaves clouds alone:** a drifting cloud got dark speckled holes at its front, because it is brighter there than in the frames before and after, as a satellite is. Only narrow streaks are taken out now; a trail across a cloud is filled with the cloud's brightness.
- **Fixes:** an earlier `timelapse.mp4` in the folder is no longer the suggested output, so it is not replaced by accident; a mask not painted yet no longer tints the whole frame as foreground; long lists of frames scroll smoothly; `panocli timelapse --zoom` and `--pan` moved the camera 100 times less than asked, so not at all to the eye (now in percent, as in the tab; `0.1` still means 10 %).

### The logo
- **PanoStitch has a logo:** two overlapping photos of one landscape, stars over the mountains and a sunset. It shows with the name and the version in every tab while no picture is open, and it is the icon of the window, the Windows programs and the macOS app. The Linux zip has a menu entry with it (how to install it: README). The author's own logo, the gibbon, is in the Help under the contents.

### Simpler window
- **☀ Day / ★ Night** (top right): Day shows only what daylight photos need and hides the tools for the night sky (the Star stacking tab, plate solving, sky grid, display modes, stretching linear data, neutral background, star reduction, FITS / XISF, linear saving). Hiding changes no setting; a line lists hidden settings that are in use. Night photos opened in Day mode bring a hint to switch.
- **Advanced ▸** sections in every step for the rarely needed settings (matching parameters, RAW reading, the crop in numbers, a timelapse's camera move, the stacking options beyond composition and sky region). The reference image, the features and the composing step stay in view: a day panorama goes wrong there too (stucco, people walking).
- **Welcome window** at the first start: language (English by default), dark or light and modern or classic look, Day or Night, the tabs, how to start; it can be turned off, **Tour ▾** opens it again. A **short tour of each tab** comes the first time the tab is opened, and from **Tour ▾ → This tab**. *Dark* and *Modern* moved into an **Appearance** menu, so the top bar fits 1280 px in every language.
- **The manual, rewritten by tab:** 1 Getting started (the four tabs, the top bar, the welcome window), 2–7 the Panorama tab, 8 Star stacking, 9 Post-processing, 10 Timelapse, 11–16 for all tabs (RAW, FITS, saving, troubleshooting, command line, files). It was a panorama manual with the other tabs added at the end, still described the window of v0.3 (*RAW via* and *half size* in the left column, *Dark* and *Modern* in the top bar) and called Post-processing and Timelapse *in development*. F1 opens the new chapter of each tab. All six languages; the Czech and German manuals no longer name tabs in English. A new chapter 17, **Frequently asked questions**: the ten most common questions (a black result, UNLINKED photos, coloured streaks in a stack, slow or out of memory, which format…) and where to report a problem ([issues](https://github.com/AstroGibbon363/panostitch/issues)).

- **Project files are `.ppr`** (PanoStitch project), a short name no other common program uses. Projects saved before (`.panoproj`) still open everywhere (Open project, the path box, the command line, `panocli run`), and saving one keeps its name.
- **Fewer controls in view, nothing lost:** in the Panorama tab the feature sliders, **Blend**, **Preview size**, **show unlinked images**, the corners' vignetting in EV and the **2×** output size moved under **Advanced**; **Brightness (sel.)**, the nudge arrows and **Correct selected image** are together under **Advanced → Fix one photo**. **Auto exposure**, **Even out** and **◌ Vignetting** say what each does and which to use. Post-processing: **Texture**, **Clarity** and **Dehaze** are folded into one group (• when in use), masks 3–5 appear one at a time with **✚ Mask** (Timelapse too), and the background model says when to pick Polynomial or RBF. Star stacking: the **Mask feather** slider is gone (the mask's edge keeps a small fixed softness).
- **Simple mode is simpler, Day mode helps more:** in Simple, the Panorama tab leaves out the pre-edit groups, ✐ Source masks, Reset moves, Gradients per photo and Focal (each comes back while in use), and in Night mode the first preview is stretched by itself (a linear night panorama no longer comes out black). Day mode hides Gradients per photo, and JPEG and phone photos get Auto exposure on their first preview (**on the first preview**, next to Auto exposure, turns it off).
- **Pre-edits apply about 6× faster:** a change of exposure or white balance alone is made on the photos in memory instead of reading each again (0.045 s instead of 0.28 s per 10 MP NEF), when no clipped light is lost; the photos keep their features, stars and sky. Opening a project with trails and Find trails paint the photos at the same time instead of one by one (the window no longer stops for a second or more).
- **What you see is what you save, or a line says it is not:** the **View** menu (was *Display*) in Panorama, Star stacking and Post-processing starts at **As saved**, which shows what the file will hold: the stretched picture, or a linear file's data brightened for the screen only. A line under the picture says what the file will hold. Siril's display modes in the same menu keep an orange "view only" note. When the file will hold linear data, the settings that would not be in it are greyed: 5 · Stretch in Panorama, High dynamic range, Tone and Color space in Star stacking. Post-processing shows an orange line instead. The manual explains it in chapter 13 (*What you see and what you save*).
- **Fill empty areas warns:** an orange line says the filled parts are made up (in Night mode: not to show them as real sky), and a FITS or XISF file gets no sky coordinates while it is on.
- **Linear or stretched only where it applies:** FITS, XISF and TIFF offer the choice (TIFF stays stretched until you choose Linear, with a line on what a linear TIFF is); for JPEG and PNG a note says they are always saved as shown, and they are, also when Linear was chosen for another format before.

### Post-processing: the mask and the sliders
- **The sky / foreground mask works like a layer mask in GIMP or Photoshop:** every spot can be anything from foreground through grey (both looks mixed) to sky, and the brush has a **size**, a **softness** (the outer part of its radius that fades out; the outline shows the hard core) and a **strength** (how far one stroke moves the mask; going over the same place again in one stroke does not add up, a new stroke does). The global **Soft edge** slider is gone: it blurred the whole mask's border, not the brush, which was confusing. Masks, presets and Timelapse projects saved before open as they looked (the old soft edge becomes grey in the mask). The fisheye sky circle has **Circle edge** (% of its radius) for a radial gradient. Post-processing and Timelapse; `panocli timelapse --sky-mask` takes grey values too.
- **Temperature and Tint go far enough for badly coloured pictures:** both run −100 … 100. The temperature now follows the colours of real light (black body), from 2,000 K (sodium street lights) to 25,000 K; the old ends (a quarter more red or blue) could not neutralise tungsten or sodium light. Tint goes about five times as far. Tick **K** next to the slider to set the temperature in kelvin, the colour of the light the picture is corrected for (3200 K for tungsten, 6500 K = no change); the choice is kept. `panocli finish --temperature 3200K`.
- **Sharpen** goes to 5 (was 2), its radius to 10 px (was 5); `panocli finish --sharpen-radius`.
- **Panorama tab: 5 · Stretch is back in Simple mode** (Night mode): it was left out with the advanced settings, but a night panorama needs it.

### Panorama: proper downscaling
- **A smaller panorama is also less noisy:** below 100 %, each output pixel is now the average of the photo pixels it covers (averaged copies at ½, ¼, … of each photo, chosen per spot, as the projection shrinks some parts more than others). Before, it took one interpolated point, so shrinking to 25–50 % left the noise as it was. At equal sharpness the noise drops by up to half where the photos are shrunk most; stars stay as sharp. (A Mercator or cylindrical view enlarges the sky towards the top, so there the photos are not shrunk and nothing changes.)

### Panorama: pre-edit photos
- **Ignore EXIF orientation** in the Panorama tab too (*Advanced* under the image list; `panocli pano --ignore-orientation`): for photos whose orientation tags are wrong or mixed, e.g. shot straight up. Kept in the project.
- **Pre-edit photos** (a new section under the image list): exposure and white balance (temperature and tint) of each photo, set before stitching, as editing the frames in a raw converter first. For all photos, or for groups: **✚ Group from selection**, or **Groups by rows** (one per row of the panorama, found from where the matched photos point). **Apply** reads the changed photos again and pre-edits them; the selected photo shows the pre-edit before that. Photos added later, opened projects and RAW files read again at full size for saving get their pre-edits too; projects keep the groups. Command line: `--pre-ev`, `--pre-temperature`, `--pre-tint`. Manual chapters 4.1 and 15. (Noise reduction is left to Post-processing, on the whole panorama: per photo it could not see that the stars line up.)

### Red night, accent colour, colours of the marks
- **Appearance ▾ → ● Red night** (next to ☼ Light and ☾ Dark, also in the welcome window): everything on screen in shades of red on black, the controls, the marks and the pictures too, to keep your eyes used to the dark when you work outside at night. Only the screen: saved files are not changed. A picture shows its red channel, which for a night sky is close to its brightness.
- **The photo outlines in the Panorama view differ in shape, not only in colour:** a thick line for the current photo, dashed for the other selected ones, a zigzag for the reference, thin for the rest, so they stay apart in Red night too.
- **Appearance ▾ → Accent colour:** 8 colours (blue, teal, green, amber, orange, red, pink, violet) that tone the buttons, the selection and slider rails, on the light or the dark background (blue is the look as before). Remembered with the other settings.
- **Appearance ▾ → Colours of the marks:** choose from 8 colours (5 light ones for night skies, 3 dark ones for bright, overexposed pictures) for the horizon line, keypoints and stars, matched points, the selected photo, the crop frame, the sky grid and satellite trails, in every tab. A green line is hard to see on green northern lights or grass. The choice is kept in the settings; **↺ As they were** goes back.

### Panorama: an even sky without clicking (thanks to Terry Pinfold, [#8](https://github.com/AstroGibbon363/panostitch/issues/8))
- **Even out runs by itself after matching:** a day panorama no longer shows a patchy sky until **Even out** is clicked. Night-sky photos are left alone, because ◌ Vignetting does that better. Untick **after matching** to keep the photos as shot; **↺ As shot** takes the factors away; `panocli pano --no-even-out`.
- **Even out evens the colour too:** brightness and colour factors per photo, against phones changing their white balance from shot to shot. They are fitted over all matched pairs at once, not along a chain, and burnt-out spots and passing clouds do not count. Projects keep the colour factors.

### Star stacking: hot pixels without darks
- **Take out hot pixels** (under the light frames, shown while no darks are loaded, on by default): an emergency measure for frames without darks, bias or flats, where aligning turns every hot pixel into a short red, green or blue streak. What stays at the same place in most frames (the stars move between them) is taken out of every frame before stacking; the log says how many. Not used with darks. `panocli stack --no-hot-pixels`. On 22 colour frames of IC 63 without calibration: about 4,000 hot pixels, the streaks gone.

### Panorama: hot pixels, satellite trails, an enlargement warning
- **Take out hot pixels** (Pre-edit photos, Night mode): the sensor's pixels that stick out at the same place in at least half of the photos are taken out; the stars move between the photos of a panorama, so they are not. Kept in the project; also in the photos read again at full size for saving. `panocli pano --pre-hot-pixels`.
- **Satellite and aircraft trails** (a new section under Pre-edit photos, Night mode): **Find trails** looks in every photo for straight lines brighter than the sky (a line filter at 16 angles that a star does not pass, on the sky capped so a bright star counts no more than a trail, and on a 2× smaller copy for wide aircraft trails; pieces of one trail are joined across gaps, and a faint trail's pieces far apart on one line too; each line is checked against the sky either side of it along its length; a short streak must be evenly bright, unlike two or three stars in a row; wide patchy lines such as tree edges and nebulae are left out; only where there are stars and above the horizon, so never on the foreground; not on or beside trees, branches and the ground, and a trail that runs down to them is cut off there; very faint trails and the dashed trails of planes with blinking lights can be missed in part) and lists them; each can be switched off or deleted, and **✎ Draw a trail** adds one the search missed with a drag on the Image view. Trails are painted over with the sky beside them (its noise kept, the stars left out), and where another photo shows the same place, the panorama takes it from there, with the real stars. Kept in the project; `panocli pano --remove-trails`. On the Konice sets (232 photos, 79 trails checked by eye): 76 found and 3 false finds (two pairs of stars, a gap in a tree's crown); on other night photos about 9 of 10 trails are found, and a very bright, long trail may need a wider band drawn by hand. Switched-off trails are shown by a thin line either side, the trail itself left clear, so you can see whether there is one. While the section is open, the Image view shows the photo as read, a trail that is on under a see-through mark (what will be painted over); **View fixed** (beside All on / All off) shows the result, painted over, without the marks.
- **A warning when the output size enlarges the photos:** an orange line under **Output size** says how much of the panorama is enlarged over the camera's pixels, and how far (softer and noisier there, a larger file for no more detail), with what helps: a smaller size, or for a panorama up to the zenith, Stereographic or Fisheye instead of Mercator. `panocli pano` prints it too.

### Post-processing: new tools
- **Texture, Clarity and Dehaze** in the Light row, as in Photoshop or Lightroom: Texture brings out or smooths fine structure (rock, grass, the Milky Way's grain), Clarity the contrast of larger shapes in the midtones, Dehaze takes out haze and the glow of light pollution (or adds haze). They work in the sky and foreground looks too. `panocli finish --texture --clarity --dehaze`.
- **Masks 3, 4 and 5** next to Sky and Foreground, shown magenta, green and red: empty at first, each with a look of its own where you paint it, e.g. to fix a bad gradient at the horizon. Post-processing (also in presets) and Timelapse (also in projects).
- **Fisheye mode** for circular fisheyes: find the image circle or draw it with a drag; outside it no mask or look applies, background extraction, colour calibration and the automatic stretch measure inside it only, and **Black outside the circle** blacks out the rest. `panocli finish --fisheye [CX,CY,R] --fisheye-black`.
- **RBF background model** in Post-processing too (flexible, for images that are all sky); `panocli finish --bg-rbf`.
- **Star stacking: Fisheye: inside the image circle only** for background extraction: the black corners no longer bend the model. `panocli stack --bg-fisheye`.

### Command line
- **`panocli`: every tab without a window**, for a server, SSH, scripts or a batch of panoramas at night: `panocli pano` (images, a folder or a project; preset, projection, blend, angles, auto horizon, vignetting and gradients, crop, fill, size), `panocli stack` (all the stacking options, now also the presets, filters and palettes, per-filter calibration, normalisation, the frames' gradients, RBF and its strength, the debayer pattern), `panocli combine` (filter stacks into colour), `panocli finish` (a saved Post-processing preset or preset file, stretch, light, colour, size), `panocli timelapse` (MP4, WebM, GIF or numbered images; deflicker, zoom, slider move) and `panocli run PROJECT` (a project saved in the window, made as the window makes it). It runs the tabs' own code, so the results are the same, and never changes the window's settings. `panostack` is the same as `panocli stack`. Manual chapter 15 and the README list the commands and options.
- **Options win, in any order:** options given with `--preset` change the preset (`panocli stack --preset milky-way --mode accumulation` accumulates; the preset was applied after them and quietly undid them), the last `--mode` counts, and `--palette` keeps `--green`, `--magenta` and `--no-even` given before it. A project made with `panocli pano` or `run` keeps its own settings (*Gradients per photo*, plate solving) unless an option changes them. **A failed save is an error** (exit code 1) even when an older file of that name is there, so a night's script does not go on with the old one. `panocli run X.tlproj -o clip.webm` makes a WebM (the project's format was kept).
- **The timelapse clean-up of the tab from the command line too:** `panocli timelapse --hot-pixels`, `--remove-trails`, `--sky-frames N` (averages the sky over 3–9 frames aligned on the stars), `--foreground-frames N`; `--sky-mask` gives the sky for these. Manual chapter 15.

### Speed
- **Star stacking twice as fast:** 39 OIII frames of 16 MP (deep-sky preset, sigma clipping, Lanczos) in 5.4 s instead of 11.2 s; combining 1.9 s instead of 6.2 s, loading and measuring 2.4 s instead of 3.6 s. The frames kept in half precision are read through a table instead of a processor check per value, the Lanczos weights come from a table, the star detection interpolates its background grid row by row and the blur vectorises. The same result (within 0.05 %).
- **Saving a panorama twice as fast:** 20 NEF photos into 17528 × 9412 px in 19 s instead of 42 s. Photos read again at full size are decoded several at a time (as many as the memory allows, not one by one), the multi-band blend blurs only the pixels its pyramid keeps and spreads its other steps over all cores, and the 16-bit file is filled in parallel. The same result.
- These help most on older processors: rounding and half-precision conversions were library calls there.

### Memory (PCs with little of it)
- **Photos load as many at a time as the free memory allows:** loading a 120-photo panorama decoded up to 23 RAW files at once (about 430 MB each), whatever the memory; with 6 GB it ran out within 3 seconds. Each photo now starts once the memory for it is free, measured on the first one. Under 6 GB the Konice panorama (120 NEF) loads in 26 s, and a file too large to save says which output size fits.
- **A third less memory for a loaded panorama:** a photo not much larger than its copy for the screen serves as it (half-size RAW files): the 120-photo Konice project takes 12.1 GB instead of 15.9 GB, as fast as before.
- **Memory limits of containers and slices** (Linux cgroups: Docker, systemd) are followed; they were invisible, so the program planned with the whole machine's memory. **`PANOSTITCH_MAX_MEMORY=6`** keeps the program to 6 GB on any system.

### Saving (as in v0.4.7)
- **A colour profile in every saved TIFF, PNG and JPEG** ([#6](https://github.com/AstroGibbon363/panostitch/issues/6)): the files had none, so darktable showed a PNG panorama much lighter than PanoStitch did, until sRGB was set by hand. Photos and stretched images are now tagged sRGB, linear data linear sRGB, and stacks saved in Adobe RGB as Adobe RGB (the note in the Stacking tab no longer asks you to assign it in your editor). Post-processing and the Stitcher keep the colour space of what they opened: an Adobe RGB stack stays Adobe RGB, a phone photo in Display P3 stays Display P3 (before, such pictures were shown and saved as if they were sRGB, a little dull in other programs).
- **The camera's data (EXIF) goes into the panorama** ([#7](https://github.com/AstroGibbon363/panostitch/issues/7), thanks to Silvio Grosso for the report): camera, lens, exposure time, aperture, ISO, focal length, date and time of the reference photo, from RAW, JPEG, TIFF and PNG photos; the panorama is marked as upright and as made by PanoStitch. Post-processing keeps the data of the file it opened, so it survives *⬇ Save & post-process*.
- **Camera data (EXIF)**, a check box above Save in the Panorama and Post-processing tabs: untick it to save without the camera data. Next to it, **GPS position**: the place the photo was taken goes along only when ticked, so shared pictures don't give it away. Both remembered; the colour profile is saved either way. On the command line: `panocli pano` and `panocli finish` keep the camera data and leave out the GPS position whatever the window last chose; `--no-exif` and `--gps` change that.
- **The file type is easier to find:** the save dialog lists the types (on Windows *Save as type* was empty, so only typing `.jpg` gave a JPEG), and **Format: automatic** follows the photos and says what it picks: JPEG for JPEG photos (phones), FITS / XISF for astronomy files, else 16-bit TIFF. A name typed without a type gets the chosen one, in Post-processing too (it failed before).
- **Ignore EXIF orientation** (Star stacking, RAW conversion; `panostack --ignore-orientation`, `panocli stack --ignore-orientation`): a safety switch for sets whose orientation tags are wrong or mixed. Off by default.
- **Downloads for macOS again:** `PanoStitch.app` for Macs with Apple Silicon and with Intel, plus `panocli` and `panostack`. The app is not signed by Apple, so the first start needs *Open Anyway* in System Settings → Privacy & Security (README, manual 1.2). The automatic tests run on a Mac too, but no one has tried the window on a real Mac yet: reports are welcome. Mac builds no longer hold up a release (GitHub's Mac machines are sometimes slow to start); the macOS zip is added when it is ready.

### Fixes
- **Zooming into a large panorama is smoother:** the sharp render of the view now takes in a margin around it and stays while it covers the view sharply enough, so panning and zooming in past 100 % no longer blur and re-render every time; it starts after 0.15 s instead of 0.35 s, and with the Smart blend a quick sharp version comes first, the full blend a moment later (on the Konice set's 120 photos at the zenith: sharp after 0.8 s instead of 1.5 s). The sky grid is drawn about 3× faster.
- **Star names on the sky grid where they are:** the stars' positions were up to 30″ off for the fastest-moving ones (Arcturus, Rigel Kentaurus); the names were made again from the catalogue, moved by proper motion to 2025.
- **No doubled stars or galaxies where the sky turned:** where one photo showed the sky turned to the common moment and another photo, its sky map unsure (near trees, the horizon or its edge), showed the same stars where they were at its own moment, both were blended in, so e.g. the Andromeda galaxy showed twice, a degree apart. Where any photo shows the turned sky, the others now add only the turned sky there.
- **Noise reduction without blotches** (Post-processing, Timelapse, pre-edits): it assumed noise that changes from one pixel to the next, but in a demosaiced photo, or one read at half size, neighbouring pixels share their noise, so it took out the fine grain and left blotches of 2–8 px. The noise of each scale is now measured in the picture itself; the same setting takes out about twice as much of the blotches.
- **Folders among added files** (a folder's whole contents selected, sub-folders included) are left out instead of reported as "Is a directory"; a folder added alone still loads its images.
- **Sky and foreground (and Fisheye) no longer close by themselves** when their name changes (the • that marks them in use); in v0.4.7 the section folded up after the first change.
- **Photos from phones upright:** portrait JPEG, TIFF and PNG photos (phones and cameras store them sideways with an orientation tag) came in lying on their side; only RAW files were turned. Star stacking still reads frames as the sensor recorded them.
- **Pairs no longer rejected for wrong matches outside the overlap:** a pair needed its inliers to be a fifth of *all* its matches, so repeating patterns (a railing, tiles, windows) and things near a hand-held camera, which give many wrong matches, got real overlaps rejected and photos left unlinked (the first two of five phone photos in a café, reported on Windows). Only the matches where the two photos overlap count now (as Brown and Lowe meant it), and 50 inliers agreeing on one transform make a pair whatever their share. A row of five portrait photos from a tower: all linked with every preset (before: two photos unlinked with *day landscape*); Konice, 59 night photos: the same result (345 pairs instead of 343, error 1.9 px both).
- **A preset for photos taken by hand:** **handheld / phone / indoors** (more corners, looser matching for the hand's small shifts). `panocli pano --preset handheld`; **`--pairs`** prints each pair's matches and whether it was accepted, or why not.
- **A tab finishing in the background no longer stays busy:** a job that ended while another tab was on show (e.g. saving after *⬇ Save & post-process*) was only taken in once its tab was shown again; until then closing warned that the stitcher was still working and the window kept redrawing.
- **↶ Undo right after a change** (Panorama and Post-processing): the button stayed grey for 0.4 s after a change, so a quick click did nothing.
- **Tests by real clicks** for the main steps of every tab (the panorama, star stacking, post-processing, timelapse); they found the two fixes above.
- **Double-click on a slider's rail now resets it** ([#2](https://github.com/AstroGibbon363/panostitch/issues/2), thanks to frivoal for testing): in v0.4.4 only a double-click on the number box worked, because the slider's rail never reported clicks; the test had clicked the box. A test now double-clicks every slider in the window as a user would. Two clicks also count as a double-click up to 0.5 s apart (as on macOS and Windows), not 0.3 s.
- **Dark and Modern at the first start:** with a light desktop theme, the saved *Dark* / *Modern* choice came up light and classic (the boxes ticked, the window not), until a box was ticked again. The window now follows the choice, not the desktop's theme.
- **Cancel stops stacking at once while frames load or combine:** it waited until every frame had been decoded, calibrated and aligned (minutes with a few hundred RAW frames, the computer fully busy); the frames not started are now skipped. A cancelled time-lapse no longer post-processes and saves a half-combined frame.
- **Damaged files give an error, not a crash report:** FITS headers with a non-ASCII character or an impossible image size, XISF files with a broken geometry, block list or sizes, and damaged project files (pair numbers, point lists, mask sizes; a mask size could take the program down).
- **Small images:** cropping a tiny image hard, or shrinking a thin strip a lot (a 2-pixel-high crop saved at a small size), stopped with an error; the size shown for the saved picture could be one pixel off the file's.
- **Ignore EXIF orientation** clears a sky region already drawn when the frame turns (it no longer fitted), and says so.
- **16-bit PNG files are written row by row:** saving one took a second full copy of the picture in memory (the image library's byte-order copy), which mattered for large panoramas near the memory limit.
- **Time-lapse image sequences played forward and back:** the way back was written from an 8-bit copy, so 16-bit TIFF / PNG frames lost their depth; the frames are now copied as they are.

### Panorama tab
- **Gradients per photo** (under ◌ Vignetting, on by default): each photo's own gradient is measured in the overlaps together with the vignetting and taken out, for seams where the sky got brighter on one side while the panorama was shot (a town, the dawn, the moon), a flare, or a lens darker on one side. Only what makes the photos disagree is taken out; the sky's own gradient stays for background extraction. Saved in the project.
- **Vignetting by hand** (thanks to frivoal, [#3](https://github.com/AstroGibbon363/panostitch/issues/3)): **Vignetting: corners darker (EV)** under ◌ Vignetting shows the fall-off measured and sets it by hand, also without measuring (a plain r² fall-off then); **Vignetting ±** in *Correct selected image* gives a photo more, less or none of it (saved in the project).
- **Easier horizon** (thanks to frivoal, [#4](https://github.com/AstroGibbon363/panostitch/issues/4)): **✎ Horizon by hand** takes 2 points as well (a straight line: it sets the roll; 4 or more for a horizon that bends); **⊙ Centre a point** turns the view (yaw, pitch; roll stays) so that the point clicked comes to the centre; **▦ Grid** lays a plain grid of straight lines over the view to judge the horizon and the verticals (view only, remembered).
- **◌ Vignetting** (step 4): the photos' darker corners are measured where they overlap, together with each photo's brightness (as Hugin's photometric optimisation, robust to clouds, people and stars that moved), and taken out, so a clear blue or night sky has no bands where the photos meet. Konice (Tokina 11–20 wide open): corners 0.44 EV darker, the wedge-shaped bands in the sky gone. Saved in the project.
- **Control points by hand**, as in PTGui: **✚ Control points…** opens two images side by side, each with its own zoom; click the same point in both (clicks can snap to the centre of the nearest star). Two points are enough; lines show how well each point fits, and a cross where the partner of a new point should be. The pair replaces any other result for the two images, is kept by a new matching run, is never rejected by the refinement, and is saved in the project. For pairs the matching missed or got wrong (low-contrast sky, the grass under the tripod).
- **Source masks:** **✐ Source masks** paints, on the panorama, where a chosen image must be used (a tree or a person that moved, a car, a ghost). Shift+click picks the image under the cursor (again: the next one there); left drag paints, right drag erases. Any number of images can have a mask; the masks are shown tinted and numbered, have a soft edge, belong to their image (they stay put when the projection or crop changes), are undoable and saved in the project. All blend modes respect them.
- **Plate solving of the photos of the sky:** photos that are (nearly) all sky are found on a star catalogue that comes with the program (Hipparcos and Tycho-2, 42 000 stars to magnitude 8), with no hint of where the camera pointed, in under a second each. Two that overlap are linked by the stars identified in both: pairs the matching missed are linked, a wrong match is corrected. Each photo's focal length is measured exactly, so a zoom that crept between shots tagged with the same focal length is fitted too (the refinement keeps those measured ratios). Solved photos are marked ★ in the image list; the image view shows the centre (RA, Dec), the stars identified (circled in blue) and the field. On the Konice test panorama: all 44 photos of the sky found, 572 more pairs linked, the sky's turning measured at 15.0°/hour (the true 15.04°/hour).
- **◧ Fill empty areas** (auto-complete, as in Microsoft ICE): the empty corners and edges of the panorama (inside the crop frame, if there is one) are filled with made-up sky and ground that continue what is around them, with stars and grain copied from the photos. Patch-based completion at a working size, the photographed detail copied in at full size. In the preview and when saving; the message says what share was made up.
- **⊕ Sky grid** (above the panorama), as Siril's celestial grid: lines of right ascension and declination with their numbers, and circles with the names of the brightest stars and of the Messier and other bright deep-sky objects (names from KStars and OpenNGC). From all the stars the plate solving identified, so it follows the projection, pitch and roll (Konice: 49 photos, within 0.1°). View only.
- **Sky grid ▾** (next to ⊕ Sky grid) chooses what the grid shows: the **RA / Dec grid**, an **Altitude / azimuth grid** (circles from the horizon up, every 10°, with N, NE, E … and the azimuth lines down to 5° below the horizon; it is only as level as the panorama's horizon), the **Constellation lines** between their main stars, the **Constellation names**, the **Constellation borders** and the **Names of stars and objects**, as proper names (Mirfak, Andromeda Galaxy) or, with **Catalogue names**, as α Persei, M31, NGC 869. By default the grid is no longer drawn over the foreground (trees, hills, buildings); **Also over the foreground** brings that back. Constellations from KStars (Western sky culture, GPL-2.0-or-later). Their colours are in Appearance ▾ → Colours of the marks.
- **Sky coordinates in saved FITS (WCS):** a panorama saved as FITS carries the right ascension and declination of every pixel, in the FITS standard (World Coordinate System), so Siril, PixInsight, astropy, DS9 and others show the coordinates and can annotate it. Written in the panorama's own projection (each of the 14 has its FITS counterpart: TAN, STG, CAR, MER, AIT, MOL …), from the same stars as the sky grid. Konice, 48 sky photos, spherical, fisheye and Hammer: the bright stars lie 1.4 px (0.12°) from where the coordinates put them; Siril reads them the same as astropy. XISF too, as FITS keywords.
- **Sky coordinates for stacks:** a Star stacking result saved as FITS or XISF is plate solved on its sky (the landscape left out; not star trails) and carries the WCS too: the gnomonic projection with the lens distortion as SIP polynomials, so Siril can annotate it or calibrate its colours by photometry (SPCC) without solving it again.
- **Auto horizon with the reference photo pointing high:** a pitch of 60–80° (reference photo near the zenith) was refused as "not right"; the check is now whether the horizon came out straighter.
- **⟷ Auto horizon** (step 3, next to Yaw / Pitch / Roll): finds the edge of the sky in the preview, smooths it with a curve of the 4th order (single trees and hills count less) and sets pitch and roll so that the horizon is straight; yaw stays. Solved on the sphere, so a horizon bowed into a U by a reference photo pointing up comes out flat (Konice: pitch −17.8°, roll 3.9°, the height of the horizon varying 13° before and 3° after, the rest being the trees). The horizon found is drawn as a green line. **✎ Horizon by hand**: click 4 or more points along the horizon, a curve is drawn through them, **✔ Level horizon**. For rectilinear, cylindrical, spherical, Mercator, Hammer and Mollweide (not little planet, tunnel, fisheye and the like); in panoramas narrower than 90° the automatic roll stays within 8°, as a slope of the land looks like a tilt there.
- **Plate solving at 95 % sky:** the share of sky is now measured from the stars (starless cells reaching in from the frame's edge are ground), so a photo of pure sky comes out at about 100 % and the grass under the tripod at 0 % (the old horizon search gave it up to 98 %). Konice: 49 of 49 photos of the sky found (before 48 of 54 tried), 694 pairs linked by the catalogue (before 644).
- **Lens distortion of each image:** the refinement's new **Lens distortion** menu fits *Off (rotations only)*, *Barrel / pincushion (k1)* (as before) or *Polynomial, moustache (k1, k2)* for the wavy distortion of many wide-angle lenses (k1·r² + k2·r⁴, as in Hugin and PTGui). **each image its own distortion** gives every photo its own values (kept near the common ones where its points say little), for a zoom that crept or photos from two lenses.
- **Correct selected image** (step 4): turn the selected images about their own centre and add to their lens distortion (k1, k2) by hand, with the values the refinement found shown; **Distortion to all images** for one lens. Undoable and saved in the project.

### Panorama tab fixes
- **No empty hole at the zenith (or nadir):** a photo with the pole of a spherical, cylindrical, Mercator, Hammer or Mollweide panorama in it had the cap between its edge and the pole left out, so the top showed an empty patch and the canvas stopped short of the pole; levelling the horizon puts the zenith exactly there, which made it larger. The outline is now closed over the pole (Konice up to the zenith: the top tenth was 9 % empty, 13 % after levelling; now 0 %). Also in v0.4.1.

### All tabs
- **No crash on bad values:** a value that was not a number (NaN) could stop a background job while sorting for a median (*"comparison function does not correctly implement a total order"*), e.g. after levelling a panorama far; such values now sort last (also in v0.4.1).
- **Presets no longer change the exposure** (*astro / night landscape* added +1 EV); brightness stays with **Exposure (EV)** and **Auto exposure** (also in v0.4.1).
- **Smaller screens (1280 × 720, 1366 × 768):** in the Panorama tab the memory estimate under *Output size* wraps instead of widening the right panel until the preview covered its left edge (cut-off labels, Czech and Spanish especially). A new test renders every tab in every language at these sizes and fails on any text cut off or panel overlap.
- **Untranslated texts translated:** the line above the panorama (projection, typical error, colour legend), the pair menu (inliers, rejected, none), *full* output size, *automatic* format, the model name in pair messages, the Post-processing summary (*In use: …*), its preset menu, the stacking result line and base frame label, the Timelapse *RAW via* tip. The stacking note under the post-processing options now follows a change of language.
- **Clearer controls:** *Save linear / stretched* are radio buttons (a highlighted label next to a plain one did not read as a choice); **Low** and **High** stand before their sliders; the *Simple* switch lost its ✓ (it looked ticked when off); zoom is **+** / **−** in the Panorama toolbar, so it takes fewer lines; the pair message is readable size; Post-processing's output size reads *full size* instead of *0 px*, and the output file field shows the whole path on hover.
- **Display modes:** the *Display* menu with **Low** / **High** above the preview moves to the next line on a narrow window instead of running under the panel on the right (also in v0.4.1, as the fixes below).

### Filters and narrowband (mono cameras)
- **Lights of several filters** (L, R, G, B, Hα, OIII, SII) are stacked filter by filter and combined into one colour image. Each light and flat gets its filter from the FITS header (FILTER) or the file name; a folder of a whole night added as light frames sorts its darks, flats, bias and flat-darks into their groups (IMAGETYP or name). Header names with extras (*Ha 7nm*, *Antlia SII 3nm*) are read; a filter wheel that writes only its position (*FILTER = '1'*) is mapped once for all its frames. Folder names are not used. **Calibration per filter:** each filter's flats, darks, bias and flat-darks are a choice: Auto (its own, else those without a filter), own, shared, another filter's (one set of flats for all) or none; a filter left without flats or darks shows in orange. Darks of several exposures are matched to the lights' exposure (for any run).
- **Combine the filters:** the stacks are aligned to each other on their stars (to Hα, else L) and cut to the area all of them cover. Palettes SHO, HOO, HSO, HOS, OHS, RGB, LRGB, HaRGB, HaLRGB; in Advanced any three-letter code, luminance from L or synthetic, Hα into red and into luminance, an own weight mix. **Even out the filters' levels** scales each filter to the reference (SII and OIII are often several times fainter), with a strength per filter on top; **Reduce green** (SCNR) gives SHO its gold-and-blue look, **Reduce magenta** cleans its stars. Every change re-combines live, without stacking again. Each filter's stack is saved too, aligned and cut. NGC 6979 (120 frames of 300 s, Hα / OIII / SII): 42 s.
- **Mono frames are kept in one channel:** a third of the memory and less time (42 Hα frames of 16 MP: 31 s → 18.5 s). Mono images are saved as one plane in FITS and XISF.
- **Debayer options:** Colour filter array (FITS / XISF) from the header, a given pattern (RGGB, BGGR, GRBG, GBRG) or Mono; Half size debayers colour FITS / XISF as super-pixels.
- **Mono and filter data:** a fourth preset, **Narrowband / mono (telescope)**; as soon as the lights are mono or carry filters, the settings that do not apply are hidden (colour calibration, colour noise and colour space for one mono filter; light pollution, foreground and time-lapse; white balance and demosaicing for non-RAW frames). Nothing is switched off, a setting in use stays shown, **Show all** brings everything back.
- **Simple stays simple:** with Simple on, the stacking tab keeps to the palette and a strength per filter; levels, green / magenta, plain stacks, colour space, normalisation and the frames' gradients are left out (shown while in use). The Deep sky preset normalises the frames (additive with scaling), as the Narrowband one.
- **RBF background samples shown** (Show the samples): they were missing with filters (the background is taken from each filter; the reference filter's samples are shown) and RBF was not offered without a sky region drawn (that counts as all sky now).
- **A filter with 2 or 3 frames** is averaged (sigma clipping needs at least 4 frames to tell an outlier) instead of stopping the whole run with an error.
- **Background extraction strength** (0–100 %, Star stacking and Post-processing): only part of the gradient found is taken out, for a nebula or galaxy that fills the frame and that the model would darken.
- **Single frames stretched before stacking:** the base frame view has its own Display menu; linear frames (FITS, XISF) start auto-stretched, to judge focus, clouds and tracking before stacking (view only).
- **After stacking:** the right panel lists its steps numbered in the order they run; **Save the plain stacks only** keeps just the calibrated, stacked data (linear).
- **Post-processing: Combine channels** combines mono stacks made anywhere (FITS, XISF, TIFF) with the same palettes and controls; the result opens as linear data.
- Manual: new section 8.9 (all six languages); gradients per photo, the strength of background extraction (its paragraph had strayed into the list of files), filters with few frames, the command line and memory brought up to date in all six.

### Star stacking
- **Normalisation** of the frames before they are combined, as in Siril: *Additive*, *Multiplicative* (the former *Unify exposure*) or *Additive with scaling* (Siril's default for stacking with rejection).
- **Remove each frame's gradient:** a plane (a gradient of the first order, as Siril's *subsky 1*) fitted to the sky of every frame and taken out before stacking, for light pollution that changes from frame to frame. Stars and objects are left out of the fit; on landscapes only the sky region is corrected.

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
- **☀ Day / ★ Night**, **Advanced ▸** sections, the **welcome window** and a **short tour of each tab**, as described under v0.5.0 above, without the features new in v0.5 (plate solving, sky grid, vignetting …).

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
