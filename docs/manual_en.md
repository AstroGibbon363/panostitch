# PanoStitch: User Manual

*Other languages: [Česky](manual_cs.md) · [Deutsch](manual_de.md) · [Español](manual_es.md) · [Français](manual_fr.md) · [Polski](manual_pl.md)*

PanoStitch is a desktop program for landscape and night-sky photography, in
four tabs: it joins overlapping photos into a panorama, stacks star images into
a low-noise night sky or star trails, finishes an image (crop, stretch, colours,
noise) and makes timelapse videos. It reads JPEG, TIFF, PNG, camera RAW, FITS
and XISF. Every step runs only when you press its button, and you can check and
correct each result before going on.

**New here?** Read [Getting started](#1-getting-started), then the chapters of
the tab you need. In the program, **F1** opens the chapter of the tab you are in.

---

## Contents

**The program**

1. [Getting started](#1-getting-started)

**Panorama stitcher**

2. [The Panorama tab](#2-the-panorama-tab)
3. [Quick start](#3-quick-start)
4. [Step by step](#4-step-by-step)
5. [Navigating the view](#5-navigating-the-view)
6. [Projections](#6-projections)
7. [Tips for good panoramas](#7-tips-for-good-panoramas)

**The other tabs**

8. [Star stacking](#8-star-stacking)
9. [Post-processing](#9-post-processing)
10. [Timelapse](#10-timelapse)

**For all tabs**

11. [RAW files](#11-raw-files)
12. [FITS files (astronomy)](#12-fits-files-astronomy)
13. [Saving](#13-saving)
14. [Troubleshooting](#14-troubleshooting)
15. [Use without the window](#15-use-without-the-window)
16. [Files](#16-files)
17. [Frequently asked questions](#17-frequently-asked-questions)

---

## 1. Getting started

### 1.1 Requirements

- **Nothing to install.** The program is one file, `panostitch`
  (`panostitch.exe` on Windows, `PanoStitch.app` on macOS), plus `panocli` that does the same from the
  command line, without a window (see
  [Use without the window](#15-use-without-the-window)). On Linux it needs a
  graphics driver with OpenGL and X11 or Wayland, as every desktop has.
- **Camera RAW files** need nothing extra: a RAW decoder is built in.
  LibRaw's `dcraw_emu`, RawTherapee, darktable or dcraw are used too if you
  have them installed (see [RAW files](#11-raw-files)).
- **FITS and XISF files** need nothing extra.
- **File dialogs** need nothing extra on Windows and macOS. On Linux they use
  `zenity`, `kdialog` or `yad`, whichever is installed (most desktops have
  one). Without any of them, you type paths into the path box instead.

To build the program from its source code you need Rust
(<https://rustup.rs>): `cargo build --release` makes
`target/release/panostitch`, `target/release/panocli` and
`target/release/panostack`.

### 1.2 Starting the program

Double-click `panostitch`, or start it from a terminal:

```
panostitch
```

**On macOS** the program is `PanoStitch.app`, for Macs with Apple Silicon and
with Intel (drag it to Applications if you like). It is not signed by Apple,
so macOS refuses the first start: open **System Settings → Privacy &
Security** and click **Open Anyway** (on macOS 14 and older, right-click the
app and choose **Open**). Or, once, in Terminal:
`xattr -dr com.apple.quarantine` followed by the unzipped folder. From a
terminal, start `PanoStitch.app/Contents/MacOS/panostitch`.

You can also list photos or a project file to open straight away:

```
panostitch ~/Pictures/pano/*.NEF
panostitch my_pano.ppr
panostitch night.stackproj          # opens in the Star stacking tab
panostitch night.tlproj             # opens in the Timelapse tab
```

- The window opens within a second or two. If no window appears, start the
  program from a terminal: error messages are shown there.
- Long jobs use at most 85 % of the CPU cores and leave 15 % of the memory
  free, so the computer stays usable. Photos are loaded as many at a time as
  the free memory allows, so a PC with little memory loads fewer at once
  instead of running out.

**The first start** opens the **welcome window**: choose the language (English
unless you pick another), the look (dark or light, modern or classic) and what
you photograph: **☀ Day photos** or the **★ Night sky**. It then shows the tabs
and how to start. Untick **Show at start** and it does not come again;
**Tour ▾** at the top right opens it any time. Each tab also has a **short
tour**, shown the first time you open the tab (it can be turned off in it) and
from **Tour ▾ → This tab**.

### 1.3 The four tabs

| Tab | What it does | Chapters |
|---|---|---|
| **Panorama stitcher** | Joins overlapping photos into one panorama or mosaic: landscapes, cities, interiors, Milky Way panoramas up to the zenith, telescope mosaics. | [2–7](#2-the-panorama-tab) |
| **Star stacking (landscape / trails)** | Stacks many exposures from a tripod or a telescope: a low-noise sky over a sharp landscape, star trails, deep-sky images. Shown in Night mode. | [8](#8-star-stacking) |
| **Post-processing** | The last steps on any image: turn and crop, stretch linear data, white balance, light, curves, colour, noise, the sky and the foreground apart, saving at the size you want. | [9](#9-post-processing) |
| **Timelapse** | Makes a video from a series of frames: one look for all of them, deflicker and a gentle camera move. | [10](#10-timelapse) |

The tabs hand work on: a stack goes to Post-processing (**✎ Use in
Post-processing**) or into a panorama as one panel (**⇄ Use in the Stitcher**);
a saved panorama goes to Post-processing (**✎ Post-process**); and the
Post-processing look can be the start of every timelapse frame.

### 1.4 The top bar

| Control | What it does |
|---|---|
| **☀ Day / ★ Night** | **Day** shows only what daylight photos need (landscapes, cities, interiors, day timelapses) and hides the tools for the night sky: the Star stacking tab, plate solving and the sky grid, the display modes, stretching linear data, neutral background, star reduction, FITS / XISF and linear saving. **Night** shows everything. Hiding changes no setting: what is hidden keeps working as it was set, and a line under the controls lists such settings in use (**★ Show (Night)** switches over). Night-sky photos opened in Day mode bring a hint to switch; opening a stacking project switches to Night. **Gradients per photo** is hidden too, and JPEG and phone photos get **Auto exposure** on their first preview (untick **on the first preview** next to it to keep them as shot). |
| **Simple** | Leaves out the advanced controls. Without it, every step has a collapsed **Advanced ▸** section with the rarely needed settings: RAW reading and the matching parameters (Panorama), the stacking options beyond composition and sky region, the crop in numbers and the curves (Post-processing), the camera move (Timelapse). Hidden values keep working. In the Panorama tab it also leaves out the pre-edit groups, **✐ Source masks**, **Reset moves**, **Gradients per photo** and **Focal (× auto)** (each comes back while in use), and in Night mode it stretches the first preview by itself. |
| **Appearance ▾** | **☼ Light**, **☾ Dark** or **● Red night**: everything in shades of red on black, the pictures too, to keep your eyes used to the dark when you work outside at night (only the screen: saved files are not changed; a picture shows its red channel). The **◆ Modern** look (rounder, roomier controls). **Accent colour**: the colour of the buttons, the selection and slider rails, 8 to choose from (the blue one is the look as before); the background stays light or dark. **Colours of the marks**: the colour of the horizon line, keypoints and stars, matched points, the selected photo, the crop frame, the sky grid and satellite trails, 8 to choose from each: 5 light ones for night skies, 3 dark ones for bright, overexposed pictures (a green line is hard to see on green northern lights or grass); **↺ As they were** goes back. **Text size**: the text, the buttons and everything else in the window from 80 to 200 %, also with **Ctrl** and **+** or **−** (**Ctrl+0**: back to 100 %). When the top bar no longer fits, it takes two rows. **Sections shown**: hide the sections you don't use (see [Working comfortably](#15-working-comfortably)). |
| **Tour ▾** | The short tour of the tab on show, and the welcome window. |
| **Language** | English, Czech, German, Spanish, French or Polish; switches at once. The process log of star stacking stays in English. |
| **? Help** (F1) | This manual, with contents, search, links and Back. F1 opens the chapter of the tab on show. |
| **Recent projects** | The projects you opened or saved last, of every kind; a click opens one in its tab. |

The choices are kept in `ui.toml` in the settings folder: `~/.config/panostitch`
on Linux, `~/Library/Application Support/panostitch` on macOS,
`%APPDATA%\panostitch` on Windows.

### 1.5 Working comfortably

- **Typing values:** every slider has a number box next to it. Click it, type a
  value and press **Enter**. **Double-click** a slider to set it back to its default.
- **Hiding sections:** right-click the header of a section (e.g. *Curves* or
  *Fisheye*) and choose **Hide this section**. A line at the end of the column
  lists what is hidden, with **Show them** next to it; **Appearance ▾ → Sections
  shown** has them all. Hidden sections keep working as they were set (• = something
  is set there). The numbered steps of the panorama, the steps of star stacking and
  the save boxes always stay.
- **Drag and drop:** drop images or a folder onto the window to add them to
  the tab on show (Post-processing opens the first image). A dropped project
  file opens in its own tab.
- **Remembered between sessions:** the tab you were in, the stacking settings,
  the timelapse's video settings and the stitcher's RAW settings. Files, masks
  and looks are not remembered; a project file keeps those.
- File dialogs start in the folder you used last. After saving, **Show in
  folder** opens it in the file manager.
- **Closing the window** asks first when a job is running or work is not saved
  in a project file.

---

## 2. The Panorama tab

```
┌──────────────────────┬──────────────────────────────────────┬─────────────────────┐
│ [Open…] [Save proj.] │ [Image+keypoints] [Pair matches]     │ 3 · Projection      │
│ Images               │ [Panorama] [Fit]         overlays    │  projection, Focal, │
│  Add Remove Clear ▲▼ │ View, Crop, Undo, Redo               │  Yaw, Pitch, Roll   │
│  path box            │                                      │ 4 · Compose         │
│  image list          │                                      │  Blend, Exposure,   │
│  Reference, Preset   │            main view                 │  Auto exposure,     │
│  Advanced ▸ (RAW)    │                                      │  Even out, crop,    │
│ 1 · Features         │                                      │  Nudge              │
│ 2 · Matching         │                                      │ 5 · Stretch (Night) │
│  Advanced ▸, Pair    │                                      │ Format, Output size │
│                      │  status line (red text)              │ [Preview] [Save…]   │
└──────────────────────┴──────────────────────────────────────┴─────────────────────┘
```

- **Left column:** open and save projects, the images, the **Reference** image
  and a **Preset**, then step 1 (features) and step 2 (matching). Reading RAW
  files (**RAW via**, **half size**) and the matching parameters are under
  **Advanced ▸**.
- **Middle:** the view (**Image + keypoints**, **Pair matches**, **Panorama**)
  with **overlays**, **✂ Crop**, **✐ Source masks**, undo (**↶**) and redo
  (**↷**). **Show ▾** holds what is drawn over the picture (**▦ Grid**,
  **⊕ Sky grid** and what it shows) and the zoom buttons.
- **Right column:** step 3 (projection), step 4 (compose), step 5 (stretch;
  Night mode) and the size of the file. Below them the **save box** is always
  in view: the format, one sentence on what the file will hold with its size
  in pixels, **◐ Preview** and **⬇ Save panorama…**.
- **Red status line** (under the view): what the program is doing, results and
  error messages.

**▶ Run all steps** does steps 1 and 2 and the preview in one go; the numbered
steps are there to check and correct each part. In **Day** mode the stretch,
the display modes, plate solving and the sky grid are hidden and FITS / XISF
are not offered; **Simple** also leaves out the **Advanced ▸** sections.

---

## 3. Quick start

**Photo panorama:**

1. Leave **half size** on (left column, **Advanced ▸**). It is faster, and plenty for checking the result.
2. Choose a **Preset** that fits your subject (see [Presets](#40-presets)).
3. Type the folder of your photos into the path box and press **Enter**, or
   click **Add…** and select the photos. **The order does not matter.**
4. Click **Run all steps** and wait until the status line says *Done*.
5. Choose a **projection** on the right: **cylindrical** for a single row,
   **spherical** for several rows or anything reaching far up or down. Click
   **Auto exposure** if it is too dark, and adjust **Pitch** if the horizon is
   bent. Click **Auto crop** to cut away the ragged edges.
6. Click **Save panorama…**. Click **Save project…** if you want to come
   back to it later.

**Deep-sky mosaic from FITS files:**

1. Choose the **deep-sky mosaic** preset.
2. Load the FITS tiles (stacked or single frames). They are stretched
   automatically for viewing.
3. Click **Run all steps**, then **Auto stretch** to fit the stretch to the
   whole mosaic, and adjust it if you like.
4. Save as **`.fits`** to keep the linear data for further processing, or as
   **`.tif`** to get the stretched picture you see.

---

## 4. Step by step

**Typing values:** every slider has a number box next to it. Click the box,
type a value and press **Enter**. The value snaps to the slider's step and
range.

### 4.0 Presets

The **Preset** menu (left column, under *Reference*) sets all matching and
composing settings for a type of subject at once. Every value can still be
changed afterwards.

| Preset | For | Main settings |
|---|---|---|
| **day landscape** | daylight panoramas, camera rotated in place | light denoising, homography, cylindrical |
| **handheld / phone / indoors** | photos taken by hand (a phone, a camera without a tripod), indoors, things nearby | more corners, looser matching that allows for the hand's small shifts, homography, cylindrical |
| **astro / night landscape** | night skies, Milky Way over a landscape | strong denoising, looser matching, spherical, higher corner threshold (fewer false corners in the noise). Brightness: **Auto exposure** or **Exposure (EV)**; presets leave it alone |
| **deep-sky mosaic** | telescope mosaics of star fields, e.g. FITS | little denoising (stars are tiny), similarity model (shift + field rotation), no refinement, rectilinear; use **Auto stretch** |
| **macro / microscope** | a slide or stage moved under a fixed camera | translation model (frames only shift), no refinement, rectilinear |
| **scan / flat document** | maps, paintings, documents photographed in parts | affine model, no refinement, rectilinear |

Portrait photos are turned upright by their orientation tag (JPEG, TIFF and PNG from phones and cameras as well as RAW files), as they show in other programs.

### 4.1 Images

**RAW via** and **half size** are under **Advanced ▸** in the left column.

| Control | What it does |
|---|---|
| **Add…** | Opens a file dialog. You can select several files (Ctrl/Shift-click). |
| **Path box** | Type a file or **folder** path and press Enter. A folder loads all images in it, sorted by name. Files named `panorama…` (earlier results) are skipped. |
| **Image list** | Click an image to select it and show it. **Ctrl-click** adds or removes one image from the selection, **Shift-click** selects a range, and **Ctrl+A** (with the mouse over the list) selects all. Scroll with the mouse wheel. |
| **Remove** | Removes the selected images. The **Delete** key does the same while the mouse is over the list. |
| **Clear all** | Removes all images. |
| **▲ / ▼** | Moves the selected images up or down in the list. Only the *sequential* and *grid* pair modes care about the order. |
| **Reference** | The image the others are placed around; it stays undistorted. **auto (centre)** picks the image in the middle of the group, which usually gives the most even result. |
| **RAW via** | Which RAW converter to use; see [RAW files](#11-raw-files). Applies to images added afterwards. |
| **half size** | Decodes RAW files and colour-camera FITS files at half resolution: about 4× faster and ¼ of the memory. Applies to images added afterwards. RAW files are read again at full size when you save at an **Output size** above 50 %. |
| **Ignore EXIF orientation** | Loads the photos as the camera's sensor recorded them, not turned upright by their orientation tag: for photos whose tags are wrong or mixed (e.g. shot pointing straight up or down). Applies to images added afterwards; a project keeps the choice. |

The list marks each entry:

| Mark | Meaning |
|---|---|
| blue line | selected; the darker one is the current image (for viewing, brightness and moving) |
| `R` | reference image |
| `4345kp` | number of features (keypoints) found |
| `UNLINKED` | the image could not be connected to the panorama (see [4.3](#43-step-2-matching)) |

Matching results are kept when you reorder images or remove other images, so
you do not have to match again.

**Pre-edit photos** (a section under the image list) corrects the photos before
stitching, as a raw converter would: very dim or uneven frames match and blend
better when they are brightened and cleaned first (as with Sequator, where
editing the frames in Lightroom first often helped). The corrections apply to
all photos, or to groups of photos with settings of their own.

| Control | What it does |
|---|---|
| **Edit** | The photos the controls below set: **All photos** (**Other photos** once there are groups: those in no group) or a group. **Select its photos** selects them in the list. |
| **✚ Group from selection** | A new group of the photos selected in the list. A photo is in one group at most. |
| **Groups by rows** | A group for each row of the panorama, from the top, found from where the matched photos point (match first). The rows near the horizon can then get another exposure or white balance than the row at the zenith. |
| **Delete group** | Its photos go back to the others. |
| **Exposure (EV)** | Brighter or darker, in stops (on linear light). |
| **Temperature**, **Tint** | White balance, as in Post-processing (in kelvin with the **K** box). |
| **Take out hot pixels** | (Night mode) Takes out the sensor's hot pixels: pixels that stick out at the same place in at least half of the photos. The stars move between the photos of a panorama, so they are not taken for hot pixels. For all photos; needs three photos or more of the same size and orientation. |
| **Apply to N photos** | Pre-edits the photos whose pre-edit changed. A change of exposure or white balance alone is made on the photos in memory (fast); hot pixels switched on or off read the photos again. The features and matches stay. |

While the section is open, the selected photo shows the pre-edit before you
apply it (at screen size). Photos added later, an opened project and RAW files
read again at full size for saving get their pre-edits too, and a project keeps
the groups. Where a pre-edit changes a photo's exposure or white balance, its
brightness correction starts afresh: click **◌ Vignetting** again if you used it.

**Satellite and aircraft trails** (Night mode, a section under Pre-edit photos)
paints over the trails of satellites, aircraft and meteors with the sky beside
them, keeping the noise and leaving out the stars. Where another photo shows
the same place, the panorama takes it from that photo, with the real stars.

| Control | What it does |
|---|---|
| **Find trails** | Looks in every photo for straight lines brighter than the sky (a few tenths of a second per photo). Each short piece of a line is compared with the sky beside it, so stars, tree crowns and the Milky Way are not taken for trails; a short streak must also be evenly bright along it, unlike two or three stars in a row. The landscape, trees and the horizon are left out. Very faint trails can be missed: draw those. Found trails are switched on. |
| The list | Each trail: its photo and length. The check box switches it on or off; a click on the name shows the photo; **✖** deletes it. **All on**, **All off** for all. **View fixed** shows the selected photo without the marks, with the trails that are on painted over: the photo as it goes into the panorama. |
| **✎ Draw a trail** | For a trail the search missed: drag along it on the selected photo in the Image view. **Width (px)** sets how wide a band it paints over. |

The Image view shows the trails of the photo while the section is open (green:
on; off: a thin line either side, the trail itself left clear), on the photo as read, so a trail that is on shows under its see-through mark: what will be painted over. **View fixed** shows the result. A project keeps the trails; saving at full size paints them
over in the full-size photos too.

### 4.2 Step 1: Features

Features (keypoints) are distinctive spots, such as corners, edges and stars,
that can be recognised in two overlapping images.

The sliders are under **Advanced** (rarely needed: the presets set them).

| Slider | Default | Meaning |
|---|---|---|
| **Detection size (px)** | 2000 | The image is shrunk to this size (longest side) before searching. Larger is more precise but slower. |
| **Max keypoints** | 5000 | Upper limit per image. Keypoints are spread evenly over the whole image. |
| **Corner threshold** | 0.001 | Minimum corner strength. Lower finds weaker corners (useful for sky or fog); higher keeps only strong ones. |
| **Denoise (σ px)** | 1.5 | Blurs away sensor noise before searching. Raise it (2–3) for **night shots** or noisy high-ISO photos; lower it (0.5–1) for star fields and clean daylight photos with fine detail. |

Click **Detect features**. The view shows the current image with the keypoints
as **yellow circles**. They should be spread over the parts of the image that
overlap other images. Only images whose settings changed are processed again.
Dark and linear images (night shots, FITS) are handled: detection adjusts the
contrast internally.

### 4.3 Step 2: Matching

Matching finds the same keypoints in two images. Then **RANSAC** keeps only
the matches that agree with a single geometric model (the *inliers*).

**Which pairs are tried (Pairs menu):**

| Pairs | Use when |
|---|---|
| **all pairs** | Default. Every image is tried against every other one, so **the order does not matter**, and several rows work automatically. Takes longer for many images (74 photos ≈ 35 s). |
| **sequential** | One row, images in shooting order. Each image is matched only with the next one in the list. Fastest. |
| **grid** | Several rows in a known order: **Grid columns** images per row, row after row. Neighbours to the right, below and diagonally are tried. Switch on **snake** if every second row was shot in the opposite direction. |

**Settings:**

| Control | Default | Meaning |
|---|---|---|
| **Grid columns** | 5 | Images per row (grid mode only). |
| **Ratio test** | 0.8 | How much better the best match must be than the second best. Lower is stricter (fewer, more reliable matches); higher gives more matches. |
| **Max distance** | 0.35 | How different two keypoints may look and still match. |
| **RANSAC tol. (px)** | 5.0 | How far (in pixels) a match may be from the model and still count as an inlier. |
| **Min. inliers** | 20 | Fewest inliers for a pair to count as a real overlap. |
| **Model** | homography | How one image maps onto another, see below. |
| **refine** | on | Global refinement, see below. |
| **plate solve photos of the sky** | on | Find the photos of the sky on a star catalogue, see below. |
| **Lens distortion** | Barrel / pincushion (k1) | What of the lens distortion the refinement fits, see below. |
| **each image its own distortion** | off | Each photo gets its own lens distortion, see below. |

**When a pair counts as a real overlap:** it needs at least *Min. inliers*
inliers, a clear majority of its matches must agree, and the transform must be
plausible (it must not fold or extremely stretch the image). This filters out
false matches between images that do not actually overlap. For cameras pointing
far apart (a row looking up and one looking down), the far corners of a photo
lie behind the other camera; there only the part the matches cover is judged.

**Models:**

| Model | Use when |
|---|---|
| **homography** | Normal panoramas: camera rotated in place. The default. |
| **affine** | Scans, or photos of a flat object from far away. |
| **similarity** | Only shifting, rotating and uniform scaling, e.g. telescope mosaics with field rotation. Stable when there are few matches. |
| **translation** | Only shifting, e.g. a scanner or a microscope stage. Most robust, least flexible. |

**Placement and global refinement (refine):** the images are linked through
their strongest pairs, starting from the reference image. With **refine** on
(homography model only), all pairs are then solved together as one rotating
camera. That spreads small errors evenly instead of letting them add up, and
closes the loops between rows; this removes most ghosting. It also estimates
the lens's barrel distortion (strong in wide-angle lenses) and corrects it when
rendering. Pairs that do not fit the common solution are **rejected
automatically**, because they are usually false matches or something that
moved. The status line reports how many were rejected and the **typical pair
error** (1–3 px is good).

**Lens distortion.** **Lens distortion** sets what the refinement fits
besides the rotations: **Off (rotations only)** for lenses without distortion
(or photos already corrected); **Barrel / pincushion (k1)**, the default, for
the plain bowing of straight lines; **Polynomial, moustache (k1, k2)** for the
wavy distortion of many wide-angle lenses, where lines bow one way in the
middle and the other way in the corners (k1·r² + k2·r⁴, as in Hugin and
PTGui). With **each image its own distortion** every photo gets its own
values, kept close to the common ones where its points say little: for a zoom
that crept between the shots, or photos from two lenses. Each photo's rotation
is always refined on its own. The status line shows the values found. When
the typical pair error drops clearly, the richer model is worth it; otherwise
keep the simpler one.

**Night skies: matching by stars.** Corner features rarely match frames that
show only sky: every star looks like every other star. So when the features of
a pair fail, its **stars** are compared instead: triangles of neighbouring
stars, by the angles between them. Those angles stay the same when the camera
turns and when the sky turns, so frames shot minutes apart still match. Such
pairs say *(stars)* in the Pair menu and the status line counts them. Only
pairs with enough stars in their overlap, and a good share of them matching,
are accepted. A few dozen stars are enough, also through gaps in the clouds.

**Night skies: plate solving.** Photos that are (nearly) all sky (95 % or
more, as the program measures it) are found on a star catalogue that comes with
the program (Hipparcos and Tycho-2, about 42 000 stars to magnitude 8): their
stars are identified, with no hint of where the camera pointed. Two such photos
that overlap are then linked by the stars identified in both, even where the
overlap is small or the matching failed, and a pair the matching got wrong is
corrected. The catalogue also measures each photo's focal length exactly, so a
zoom that crept between shots tagged with the same focal length is fitted too.
The image list marks the photos found with ★; the image view gives the centre
(right ascension, declination), the number of stars identified and the field,
and circles those stars in blue. Photos with landscape are left to the other
matching. It takes under a second per photo; **plate solve photos of the sky**
switches it off.

**Sky grid.** With photos found on the star catalogue, **Show ▾ → ⊕ Sky grid**
above the view draws the sky's coordinates on the panorama, as Siril's celestial
grid: lines of right ascension and declination with their numbers, and circles
with the names of the brightest stars and of the Messier and other bright
deep-sky objects (more of them as you zoom in; only where a photo shows the
sky). It comes from all the stars identified on the photos, so it follows the
panorama's projection, pitch and roll; where the sky turned between the shots
it is approximate (the corner of the view says how close it fits). It is drawn
on the view only, not saved in the panorama.

The **▾** next to it chooses what the grid shows: the **RA / Dec grid**, an
**Altitude / azimuth grid** (circles every 10° from the horizon up, the
directions N, NE, E …, and the azimuth lines down to 5° below the horizon;
level the horizon first, as the altitudes are counted from it), the
**Constellation lines** between their main stars, their **names** and
**borders** (Western constellations, from KStars), and the **Names of stars
and objects**; with **Catalogue names** they read α Persei, M31 and NGC 869
instead of Mirfak, Andromeda Galaxy and h Persei Cluster. The grid is
not drawn over the foreground (trees, hills, buildings); **Also over the
foreground** draws it everywhere. The colours of
the grid, the altitude / azimuth grid and the constellations are set in
**Appearance ▾ → Colours of the marks**.

**Sky coordinates in FITS.** A panorama saved as FITS (with photos found on
the star catalogue) also carries the sky coordinates of every pixel, in the
FITS standard (WCS), in the projection it has. Siril, PixInsight, astropy or
DS9 then show the right ascension and declination and can annotate it. Their
accuracy is that of the sky grid (a tenth of a degree or so); the save
message says *with sky coordinates (WCS)*. XISF files get them too (as FITS
keywords). A stack saved as FITS or XISF in Star stacking gets them as well:
the finished image is plate solved on its sky (not star trails), and the
process log says whether it was found.

**A zoom lens that crept.** Pointed up or down, a zoom ring can turn by its own
weight between shots. With RAW files the focal length of every photo is known:
features are found at the same scale in all of them, and the refinement fits
each focal length on its own. The status line then says *The zoom changed
between the shots (15–17 mm)*.

**The turning sky.** The sky turns 15° an hour, so rows shot ten minutes apart
see it 2.5° apart. When the photos
record their time (RAW files do, and JPEG, TIFF or PNG that kept their camera
data), the refinement measures that turning from the star pairs together with the pairs
on the ground, so the cameras are placed correctly. The status line says *the
sky turned 14.9°/hour*: close to 15 means it worked. When rendering, the stars
of every photo are shown as they were at one moment (the middle of the shoot),
while the ground and the glow of the sky stay where they were; near trees and
other silhouettes each photo is left as shot.

**Buttons:**

- **Match**: matches the pairs chosen in the Pairs menu (in parallel), then
  places and refines.
- **Re-match pair**: matches only the pair shown, with the current settings.
- **Discard pair**: stops using the pair shown (for a match you can see is
  wrong); the placement is redone without it.
- **Run all steps**: features, matching, placement and preview in one go.

The **Pair matches** view shows two images side by side:

- **green lines**: inliers (correct matches)
- **red lines**: outliers. Hide them with the **outliers** switch.

The **Pair** menu lists the accepted pairs with their number of inliers.
Pairs marked *rejected* failed one of the checks; the text below the menu says
why.

**What good looks like:** dozens of green lines or more, all describing the
same shift, and a mean error of 1–2 px.

**Unlinked images:** an image with no accepted pair to the rest is marked
`UNLINKED` in the list and **left out of the panorama**, so it cannot spoil it.
Switch on **show unlinked images** (above the picture, there only when there are such images) to show such images in a row
below the panorama and place them by hand with **Ctrl+drag**.

**Control points by hand.** When two images do not match on their own (a
low-contrast sky, the grass under the tripod, a pair matched wrongly), place
matching points yourself, as in PTGui: **✚ Control points…** in the Matching
panel opens the two images of the shown pair side by side, each with its own
zoom. Choose other images with **Left** / **Right**, or go
through the pairs one by one with **◀ Pair** and **Pair ▶**. Click a point in one image,
then the same point in the other; **snap to stars** puts a click on the centre
of the nearest star. Two points are enough for the usual (homography) model;
use 4–8 spread over the overlap. Once enough are placed, a line from each point
shows where the fit puts it (a long line: a wrong point; right-click removes
it), and a yellow cross shows where the partner of a new point should be. Tick
**the points are stars** for points on the sky between shots minutes apart.
**✔ Use the points** makes the pair: it replaces any other result for these two
images, is kept when you match again (**Re-match pair** replaces it), is never
rejected by the refinement and is saved in the project.

You can also click several points in one image first and then the same points in
the other, in the same order: those waiting for a partner are yellow and
numbered. Points you have not used yet are kept when you close the editor or
show another pair (until you close the program): open the same two images again
and they are there.

**Your points decide.** Where the points you placed disagree with the pairs
found automatically, the photos follow your points; automatic pairs that are
then far off are rejected by the refinement (with **refine** on). The status
line says how well your points fit. If a photo lies in the wrong place and it
stays there, or its neighbour moves instead, place points between that photo and
**two** of its neighbours: one pair alone cannot tell which of its two photos is
the wrong one. If your points do not fit although each marks the same thing in
both photos, **Discard pair** on a wrong pair of these photos.

### 4.4 Step 3: Projection

See [Projections](#6-projections) for what each one looks like.

| Control | Meaning |
|---|---|
| **Projection menu** | 14 projections, see [Projections](#6-projections) |
| **Focal (× auto)** | The focal length is estimated from the matches. This slider scales it. If the panorama looks squeezed or stretched sideways, try values between 0.8 and 1.2. |
| **Yaw (°)** | Turns the whole panorama left or right: chooses which direction is in the centre. Useful for 360° panoramas (e.g. to put the Milky Way core in the middle instead of at the edge). The program sets it by itself when a panorama that does not go all the way around would have one of its ends cut off and shown at the other edge; a value you set stays. |
| **Pitch (°)** | Tilts the whole panorama up or down. Use it to **straighten a curved horizon** (for example if the camera was pointed down). |
| **Roll (°)** | Rotates the whole panorama. Use it to level a sloping horizon. |
| *Fine control* | Yaw, pitch and roll each have a slider, a number box and **◀ ▶**. The pitch and roll sliders are fine near 0° (where corrections usually are) and coarse further out. Drag the number box slowly for 0.02° per pixel, or click it and type; a double-click sets 0°. **◀ ▶** step by 0.1° (with Shift by 1°). |
| **⟷ Auto horizon** | Finds the horizon in the preview and sets pitch and roll so that it is straight (yaw stays). See below. |
| **✎ Horizon by hand** | Click points along the horizon yourself, then **✔ Level horizon**. See below. |
| **⊙ Centre a point** | Click a point of the panorama: yaw and pitch turn it to the centre of the view; roll stays. See below. |
| **Reset focal / yaw / pitch / roll** | Returns these four sliders to their defaults. |

The view title shows the panorama size, the focal length in pixels, the field
of view of the reference image, and the typical alignment error.

These controls update the preview immediately (once a preview exists).

**Straightening the horizon automatically.** A panorama rarely comes out with
a straight horizon: when the reference photo pointed a little up or down, the
horizon bows into a wave or a U, and a tripod that was not level tilts it.
**⟷ Auto horizon** finds the edge of the sky in the preview (where sky meets
ground, column by column), smooths it with a curve of the 4th order (single
trees, hills and lamps count less) and turns the view (**pitch** and **roll**;
**yaw** stays) until every point of it is at the same height. On the sphere
that is exact: a level horizon is a straight line across a cylindrical,
spherical, Mercator, Hammer or Mollweide panorama; a rectilinear one puts it on
the middle line, the only place it is straight there. The found horizon is
drawn as a green line (with **overlays** on), so you can see it come out
straight; the status line says how much it was off. Undo (Ctrl+Z) brings the
old angles back. The edge of the sky is the skyline, not always the true
horizon: in a panorama narrower than 90° a slope of the land would look like a
tilt, so a roll of more than 8° is not applied there. In a panorama wider than 200°
the horizon is a circle around the camera: there it takes the circle that the
edges between light and dark in most columns lie on, so pale grass or a path
below the skyline does not mislead it.

**Marking the horizon by hand.** Where the skyline is not the horizon (hills,
a town, fog), **✎ Horizon by hand** lets you mark it: click 2 or more points
along it on the panorama, spread over its length (right click removes the
nearest one). A curve is drawn through them (of the 4th order; through 4 points
the 3rd); **✔ Level horizon** (or Enter) levels it as above, Esc cancels.

**Two points are enough** for a horizon that is straight but tilted: the line through them sets the roll; 4 or more follow a horizon that bends. **⊙ Centre a point**: click a point of the panorama (on the horizon, a mountain top, a building) and yaw and pitch turn the view so that it comes to the centre, at the horizon's height in a cylindrical or spherical view. **▦ Grid** above the view lays a grid of straight lines over it (view only), to judge whether the horizon and the verticals came out straight.

Both are offered only where a level horizon can be straight: rectilinear,
cylindrical, spherical, Mercator, Hammer and Mollweide, not for little planet,
tunnel, fisheye, stereographic or the transverse projections.

### 4.5 Step 4: Compose

| Control | Meaning |
|---|---|
| **Blend** | *Advanced.* **smart** (default): multi-band blending with deghosting. Fine detail comes from one image per spot, so there are no double images of people, lights or close objects. Brightness differences are blended over a wide zone, so there are no hard joins. Wherever overlapping images disagree (something moved), that whole area is taken from one image. **feather**: plain smooth mixing; shows ghosts where things moved. **seam**: each pixel from the most central image; no ghosts, but hard joins. **average**: plain mean; mainly for checking alignment. |
| **Preview size (px)** | *Advanced.* Size of the preview image (longest side). Larger is sharper but slower. Zooming in renders detail anyway (see [Navigating the view](#5-navigating-the-view)). |
| **Exposure (EV)** | Brightens or darkens the whole panorama, from −3 to +8 EV (+1 EV = twice as bright). Dark astro panoramas often need +1.5 to +4. |
| **Brightness (sel.)** | *Advanced → Fix one photo.* Brightness factor of the **selected** images. |
| **show unlinked images** | Above the picture, only when some images are not linked. Shows them in a row below the panorama, for placing by hand; while shown, they are in the saved file too. |
| **Auto exposure** | Sets **Exposure** from the current preview: typical brightness to middle grey, without clipping more than the brightest 0.5 % (stars, lamps). |
| **Even out** | Makes the photos equally bright and of the same colour where they overlap: brightness and colour factors per photo, measured all over the overlaps, the smooth sky too (burnt-out spots and moving clouds do not count). Phones change exposure and white balance from shot to shot, which shows as a patchy sky. **after matching** (ticked at first) does it by itself after every match, except for night-sky photos, where **◌ Vignetting** does it better. **↺ As shot** takes the factors away. |
| **◌ Vignetting** | Measures the photos' darker corners (vignetting) where they overlap, together with each photo's brightness, and takes both out: no bands in a clear blue or night sky where the photos meet. One fall-off for all photos (one lens). Click again to switch it off; it is saved in the project. **Vignetting: corners darker (EV)** (Advanced) below sets the amount by hand, also without measuring (a plain fall-off then); **Vignetting ±** in *Correct selected image* changes one photo's share (−1 none, +1 twice). **Gradients per photo** (on by default) also measures each photo's own gradient, one side brighter than the other, and takes it out: for seams where the sky got brighter on one side while you shot the panorama (a town, the dawn, the moon), a flare, or a lens darker on one side. Only what makes the photos disagree is taken out; the sky's own gradient stays (for background extraction later). The status line says the largest gradient found. |
| **Reset moves** | Undoes all manual moves. |
| **Auto crop** | Cuts the panorama to the largest rectangle that is completely covered by images, so the black, ragged edges disappear. The preview then shows the cropped result, and **Save panorama…** saves it. The status line says how much of the panorama is kept. Straighten the horizon (Pitch, Roll) first; a bent panorama leaves only a thin rectangle. |
| **Uncrop** | Removes the crop. The crop is also removed automatically when you change anything that moves the images (projection, focal, yaw, pitch, roll, moves, matching). |
| **✂ Crop** (above the view) | Draw the part to keep on the panorama: drag a frame, drag its edges or corners to adjust it, drag inside it to move it, and click **✂ Crop: done** (Esc cancels). Only that part is rendered and saved, so a big panorama needs less memory and you don't need the Post-processing tab just to crop. **Uncrop** removes it; like Auto crop, it is removed when the geometry changes. |
| **⬇ Save & post-process…** (save box, bottom right) | Saves the panorama and then opens it in the Post-processing tab. |
| **◧ Fill empty areas** (step 4) | Fills the empty corners and edges with made-up sky and ground (auto-complete), see below. |
| **Nudge ← ↑ ↓ →** | *Advanced → Fix one photo.* Moves the current image by one preview pixel (see below). |
| **Correct selected image** | *Advanced → Fix one photo.* Turn the selected image about its own centre and add to its lens distortion (k1, k2) by hand, see below. |

In the **Panorama** view, every image's outline is drawn and numbered:

- **thick orange line**: the current image
- **dashed light blue**: other selected images
- **cyan zigzag**: the reference image
- **thin white**: the other images
- **yellow lines** from centre to centre: the links used to place the images

The shapes tell them apart also where the colours do not, in ● Red night. Switch these off with **overlays** in the toolbar to see the panorama itself.

**Click inside an outline** to select that image (also works with overlays off).

**Moving images by hand:** hold **Ctrl** and drag an image, or use the arrow
keys or the **Nudge** buttons. The image moves together with the images
attached to it further from the reference (along the yellow links). The
reference image does not move; use Pitch and Roll to move everything.

**Correcting one image.** **Correct selected image** (under the Nudge
buttons) turns the selected image about its own centre (**Turn (°)**), for a
photo that sits slightly rotated against its neighbours, and adds to its lens
distortion: **Distortion k1 +** bends straight lines (− barrel, + pincushion),
**Distortion k2 +** acts mostly in the corners; with the opposite sign of k1 it
corrects moustache distortion. The values the refinement found are shown
below. The corrections apply to all selected images; **Distortion to all
images** gives every image the same k1 and k2 (one lens), **Reset** removes
them. They can be undone, are saved in the project, and a new refinement keeps
them.

**Source masks.** Where the blend picks the wrong photo (a tree or a person
that moved, a car, a ghost), tell it which one to use: **✐ Source masks** above
the view. Shift+click on the panorama picks the image under the cursor (Shift+click
again: the next image there; its outline is drawn in its colour), or type its
number. Then paint with the left mouse button where that image must be used;
the right button erases. Each image has its own mask, so paint as many images
as needed (the row under the buttons lists them; ✕ removes one). The masks are
shown tinted and numbered, the preview updates after each stroke, and the edge
is soft, so the change is seamless. Masks belong to the image (they stay put
when you change the projection or crop), are undoable and are saved in the
project.

**Filling the empty areas (auto-complete).** **◧ Fill empty areas** in
step 4 fills the parts of the rectangle no photo covers (the empty corners
and edges; inside the crop frame, if there is one) with made-up content that
continues what is around them, as Microsoft ICE does: the sky goes on with its
brightness and colour, with stars and grain copied from the photos, the ground
with its grass. Each small part of the empty area takes the most similar patch
of the photos, coarse to fine, and at full size the photographed detail is
copied in. The preview shows it and saving does it at full size (the message
says what share was made up). It suits a sky a little short at the top or a
ragged edge; a large empty area becomes a plausible but invented sky. It is
made up: check it before you publish, and say so where it matters
(competitions, science). While it is on, an orange line above the view says so, and a FITS or XISF file gets no sky coordinates (the made-up stars are not real).

### 4.6 Step 5: Stretch

This step is shown in Night mode (with **Simple** on too).

Astronomical images (and dark RAW renderings) are usually **linear**: the
interesting detail sits in the darkest few percent of the brightness range and
the image looks almost black. The histogram stretch makes it visible.

| Control | Meaning |
|---|---|
| **Histogram** | Brightness distribution of the panorama preview (in the Panorama view) or of the current image (in the other views), on a logarithmic scale. The **blue line** marks the black point, the **white line** the white point, and the **orange curve** shows how input brightness (left to right) maps to output brightness (bottom to top). |
| **Black point** | Everything at or below this brightness becomes black. Set it just below the sky background (the left edge of the histogram's main peak). |
| **Midtones** | Brightens (smaller values) or darkens (larger values) the middle tones without clipping. 0.5 is neutral. Deep-sky images typically need 0.005–0.05. |
| **White point** | Everything at or above this brightness becomes white. |
| **Auto stretch** | Sets all three from the current histogram: black point just below the sky background, midtones so the background ends up at about 25 % grey (the same idea as PixInsight's automatic screen stretch). |
| **Reset stretch** | Back to no stretch (0 / 0.5 / 1). |

- The stretch changes only how images are **shown** and how the panorama is
  saved as TIFF, PNG or JPEG. Matching works on the original data either way.
- **FITS files** get an automatic stretch for viewing when they are loaded,
  based on all loaded FITS images together.
- Changing the stretch is instant: nothing has to be recomputed.
- **Exposure** is applied before the stretch.

**View: what you see and what you save.** **View** above the view chooses how
the panorama is shown on the screen. **As saved** (the default) shows what **Save panorama…**
will write: the stretched picture, or, when the file will hold linear data,
that data brightened for the screen only. The other entries are Siril's display
modes: *Linear*, *Logarithm*, *Square root*, *Squared*, *Asinh*, *AutoStretch*
or *Histogram equalisation*, with **Low** and **High**: values below Low are
black, above High white (for faint linear data try High around 0.01–0.1; ↺
resets them). They change only the screen, never the file, and an orange
**view only** note stays next to them; stretch changes do not show in them, so go
back to **As saved** to judge the stretch. In Night mode a line under the toolbar
says what the file will hold. When it will hold linear data, **5 · Stretch** is greyed,
because the stretch would not be in the file: choose **Stretched (for viewing)** above **Save panorama…** to
save it stretched. See *What you see and what you save* in chapter 13. The Star
stacking result and the Post-processing tab have the same menu.

### 4.7 Undo, redo and projects

**Undo / redo:** **↶** and **↷** above the view, or **Ctrl+Z** and
**Ctrl+Y** (also **Ctrl+Shift+Z**). The status line says what was undone, e.g.
*"Undone: Pitch (°) 0 → 10"*.

- Undoable: every slider, menu and switch of the settings; adding, removing
  and reordering images; matching results (Match, Re-match, Discard); the
  reference image; manual moves; brightness; auto crop.
- A slider drag counts as **one** step, however long you drag. Changes to two
  different controls are always two steps.
- Removed images are kept in memory for undo, so they come back instantly,
  together with their matching results.
- The last 100 steps are kept. Not undoable: view-only things (zoom, which
  view is shown, overlays), *RAW via* and *half size*, and saving files.

**Projects:** **Save project…** (top of the left column) writes a project file
with the extension **`.ppr`**. **Open project…** loads one again. You can
also type the path of a `.ppr` file into the path box and press Enter,
or start the program with it: `panostitch my_pano.ppr`. Projects saved by older versions
(`.panoproj`) still open, and saving one keeps its name.

A project stores:

- the images (full path, and the path relative to the project file)
- all settings: sliders, menus, switches, including the stretch
- the matching results, so nothing has to be matched again
- manual moves, brightness factors, the reference image and the crop
- *RAW via* and *half size*, so the images are loaded the same way again

It does **not** contain the images themselves; they are loaded from their
files. If you move the photos together with the project file (e.g. the whole
folder), they are still found through the relative path. Missing files are
reported and left out.

The settings in the file are readable text (TOML format); the match points are
packed, which takes about 15 kB per image. Projects saved before v0.6 open as
before and get smaller when you save them again. v0.5 can open a project
saved by v0.6, but it matches the photos again.

---

## 5. Navigating the view

| Action | Mouse | Keyboard | Button |
|---|---|---|---|
| Pan | drag with **left** button | arrow keys (Image and Pair views) | |
| Zoom in | scroll up | `+` | **Show ▾ +** |
| Zoom out | scroll down | `-` | **Show ▾ −** |
| Reset zoom | | `F`, `0` or `Home` | **Fit** |
| Select image (Panorama view) | click inside its outline | | |
| Show / hide outlines, numbers, links | | | **overlays** switch |
| Move image (Panorama view) | **Ctrl + drag** | arrow keys (`Shift` = 10 steps) | **← ↑ ↓ →** |
| Undo | | `Ctrl+Z` | **↶** |
| Redo | | `Ctrl+Y` or `Ctrl+Shift+Z` | **Redo** |

The **Image + keypoints**, **Pair matches** and **Panorama** buttons switch
between the three views.

**Other shortcuts** (hover over a button to see its shortcut):

| Keys | Panorama stitcher | Star stacking |
|---|---|---|
| `Ctrl+Enter` | **Run all steps** | **Start** |
| `P` / `Ctrl+P` | `P`: **Preview** | `Ctrl+P`: **Quick preview** |
| `Ctrl+S` | save the project (to the open project file at once; the first time, asks for a name) | same |
| `Ctrl+Shift+S` | **Save panorama…** | |
| `Ctrl+O` | **Open project…** | same |
| `Esc` | | cancel the running stack |
| `F` | fit the image to the view | same |

On macOS use `Cmd` instead of `Ctrl`.

**Closing the window** asks first if a stack is running or if the work in a
tab is not saved in a project file. You can then save the project, quit
anyway or cancel.

**Sharp zoom:** the preview is a reduced image. When you zoom into the
panorama and pause for a moment, the visible area is re-rendered at screen
resolution from the original images, so you can check fine detail and joins.

---

## 6. Projections

A panorama covers more than a flat photo can show, so the program must
*project* the view onto a flat image. Each projection distorts something:

| Projection | Looks like | Best for | Limits |
|---|---|---|---|
| **rectilinear** | an ordinary photo: straight lines stay straight | narrow panoramas (up to ~100° wide), architecture, telescope mosaics | edges get extremely stretched as the view widens |
| **cylindrical** | horizontal straight lines bend, verticals stay vertical | most horizontal panoramas | not for tall views (top and bottom stretch) |
| **spherical** (equirectangular) | like cylindrical, with less vertical stretching | very wide or 360° panoramas, panorama viewers | straight lines curve |
| **mercator** | between cylindrical and spherical | wide panoramas with some height | stretches near top and bottom |
| **stereographic** | fisheye-like, keeps shapes round | very wide fields of view, creative shots | strong curvature |
| **transverse_cylindrical** | cylindrical turned on its side: vertical lines bend, horizontal lines stay straight | **vertical panoramas** (horizon to zenith), the Milky Way arch standing up | not for wide horizontal sweeps (they wrap over the top and bottom edges) |
| **transverse_mercator** | like transverse cylindrical, less stretched sideways | vertical panoramas with some width | as above |
| **fisheye** (equidistant) | round image, distance from the centre proportional to the angle | **all-sky views**: tilt with Pitch so the zenith is in the centre | edges compressed |
| **fisheye_equisolid** | round image that keeps areas in proportion | all-sky views, the way most fisheye lenses look | edges compressed more |
| **little_planet** | the ground in the centre, the sky around it as a ring | 360° panoramas with ground, creative | needs a panorama that reaches far down |
| **tunnel** | the sky in the centre, the horizon around it | 360° night skies, star trails, trees from below | needs a panorama that reaches far up |
| **orthographic** | a globe seen from outside | creative; shows one half of the sphere | the edges are very compressed |
| **hammer** (Hammer–Aitoff) | an oval map of the whole sphere with correct relative areas | full-sphere panoramas shown as one image, all-sky star maps | shapes distorted near the edges |
| **mollweide** | an oval equal-area map, flatter at the poles | as Hammer; the classic all-sky map of astronomy | shapes distorted near the edges |

If the horizon looks like a smile or a frown, adjust **Pitch**. If it is
tilted, adjust **Roll**. **Yaw** turns the view sideways. For the fisheye,
little planet and tunnel views, Pitch decides what is in the centre.

---

## 7. Tips for good panoramas

- **Overlap** neighbouring shots by 30–50 %, also between rows. For telescope
  mosaics, 15–25 % is usually enough.
- **Rotate the camera** around the lens, not around yourself. Use a tripod if
  you can, ideally with a panoramic head.
- **Lock exposure, white balance and focus** (manual mode), so all frames match.
- **Tape the zoom ring** for night panoramas: pointed up, a zoom lens can creep.
  PanoStitch copes with it, but a fixed focal length matches best.
- Avoid moving objects in the overlap areas, or shoot them in one frame only.
- **Keep the camera level.** A tilted camera bends the horizon (fix with
  Pitch and Roll).
- For long series, check the result with **half size** on first.
- Do not save the result into the folder of the source images if you load
  images by folder. Files named `panorama…` are skipped, but other names are
  not.

---

## 8. Star stacking

The **Star stacking (landscape / trails)** tab (shown in Night mode) combines many
exposures of the same scene into one image: a low-noise sky with sharp stars,
or star trails. It is made for landscape astrophotography: the camera stands
on a tripod, the sky moves between the frames, the foreground does not.

It works like Sequator, with what Sequator lacks: bias and flat-dark frames,
32-bit linear output, a separate foreground image, star trails without gaps,
automatic sky detection, and no black box: every frame is measured and scored,
a chart shows the measures, and a log lists each step with what it did and how
long it took.

```
┌──────────────────────┬───────────────────────────────────┬─────────────────────────┐
│ Photos               │ [Base frame] [Result]             │ After stacking          │
│  Light frames        │ [Frame report]                    │  Background, Colour     │
│  Base frame          │                                   │  Colour noise           │
│  ▸ Darks, flats …    │   base frame (draw the sky here), │  Light pollution        │
│  Add Remove Clear    │   the result as it will be saved, │  Brightness, Tone …     │
│  options of the group│   or the frame report             │                         │
│                      │                                   │ ── always in view ───   │
│ What to make         │                                   │ Save as  name  type     │
│  Preset              │                                   │ [Folder…]               │
│  Composition         │                                   │ what the file will hold │
│  Sky region          │                                   │ [Quick preview] [Start] │
│  ▸ Advanced          │ status line                       │ [Save result…]          │
└──────────────────────┴───────────────────────────────────┴─────────────────────────┘
```

**Click an entry** in the input list or the settings list: its options and an
explanation appear below the lists.

**Presets** (above the settings list) set everything for a typical subject in
one click: **Milky Way landscape** (freeze ground, sky detected
automatically, distortion correction, light pollution), **Star trails** (gaps
filled) and **Deep sky (telescope)** (all sky, background extraction, colour
calibration, automatic stretch). Every setting can still be changed. While a
run is going, a progress bar under the view shows the step, the time elapsed
and the estimated time left. When the run ends, a small **report** appears at
the top of the right panel: how many frames were stacked of how many (left out
and excluded ones counted), the calibration frames, the time it took, the
result's size and the saved file with its size, or what went wrong. × closes
it.

### 8.1 Quick start

1. Highlight **Light frames**, click **Add…** and choose the star shots (or
   type a file or folder path into the path box and press Enter).
2. Highlight **Sky region**, choose **Boundary line** and drag a line along the
   horizon in the base image view, or click **Detect sky** and correct the
   mask with the brush. Stars are searched for only in the sky.
3. Click **Quick preview**: a small, fast result from up to 10 frames, to check
   the settings. Nothing is saved.
4. Look at the box at the bottom right, which is always in view: under **Save
   as** type a file name (or a whole path), or pick one of the suggested names
   in the dropdown next to it, choose the file type in the second dropdown, and
   the folder with **Folder…** (default: `stacked.tif` next to the first star
   image). When that file already exists, the new one is called `stacked_2.tif`,
   and the box says so (**replace it** writes over the old one). A name you
   type or pick yourself is kept, with a warning if it exists; **next free
   name** adds a number. It is the same in every tab. One sentence says what the file will hold. An orange line (⚠)
   appears when there is not enough space for the frames; how much they need
   is shown when the mouse rests on **▶ Start**. Then click **▶ Start**.
5. Adjust the post-processing on the right; the result updates at once. Click
   **Save result…** to save it again with the new settings. When the result is no longer what the file holds,
   *changed since it was saved* appears next to that button.

### 8.2 Input files

| Entry | What to shoot |
|---|---|
| **Light frames** (*Star images* in simple mode) | The shots of the sky: same focal length, aperture and exposure. RAW is best; TIFF, FITS or XISF only if the data is still linear (not edited). **Normalisation** and **Remove each frame's gradient**: see below the table. |
| **Base frame** (*Base image* in simple mode) | The frame the others are aligned to. Empty = the middle light frame. Choose another in the dropdown next to **Base frame**, or pick a light frame in its dropdown and click **Use as base**. |
| **Dark frames** (*Noise images* in simple mode) | Dark frames: lens cap on, same ISO and exposure time, taken just before or after the star images. Removes thermal noise and hot pixels. |
| **Bias frames** (*Bias images* in simple mode) | Shortest exposure, lens cap on, same ISO. |
| **Flat field frames** (*Vignetting images* in simple mode) | Flat frames: an evenly lit white surface, same focal length and aperture. Corrects darker corners and dust shadows. |
| **Flat-dark frames** (*Flat-dark images* in simple mode) | Darks for the flats: same ISO and exposure time as the vignetting images. |
| **Foreground image** | Optional: one shot of the ground from the same tripod position – at blue hour, a long exposure or low ISO. It replaces the (noisy, dark) stacked foreground below the sky region. **Match brightness** scales it to the stacked ground; **Exposure (EV)** brightens or darkens it from there. Needs a sky region. |
| **Output** | Set in the **Save as** row: file name, type and folder. `.tif` / `.png` (16-bit), `.jpg` (8-bit), or `.fits` / `.xisf` (32-bit float, linear, for further processing in Siril, PixInsight etc.). |

**Portrait photos** (the camera turned for an upright frame) are stacked
upright: after the darks and flats are applied (they need the sensor's own
orientation), every frame is turned as the base frame's camera tag says. The
preview, the sky region you draw and the saved stack are all upright. A
project or setting saved before version 0.4.1 with a sky region drawn by hand
keeps the old (sideways) orientation, so the drawn line still fits.

All calibration frames are optional. Even a few dark frames help a lot at
high ISO.

**Normalisation** brings every frame to the base frame's sky before the frames
are combined: *Additive* shifts each frame's level (for a background that
changes: light pollution, the Moon, twilight), *Multiplicative* scales it (for
other exposures or nights; the former *Unify exposure*), *Additive with
scaling* shifts it and scales it to the base frame's spread, as Siril does by
default for stacking with rejection. **Remove each frame's gradient** fits a
plane (a gradient of the first order, as Siril's *subsky 1*) to the sky of
every frame before stacking and takes it out, keeping its level: for light
pollution that changes from frame to frame, which the stacked image could not
lose any more. Stars and objects are left out of the fit; on landscapes only
the sky region is corrected.

**The file lists:** each group shows its files in a dropdown next to its
name, so hundreds of light frames need no scrolling. Choose a file there to
see it in the preview; **Remove** and **Use as base** act on that file,
**Clear** empties the whole group.

**Noisy flats** (too few, or too dark in one colour, e.g. a blue light source)
are smoothed automatically; the process log says so, and how noisy they were.
Otherwise their noise would be stamped onto every frame and turn into fine
streaks as the stars drift.

**Temporary files:** none are written for intermediate images. The frames are
kept in memory, or, if they take more than half of the free memory, in one
temporary file in the output folder, which is deleted as soon as the run ends
(it is not even visible while it runs). The process log says which. If there
is not enough room for it, the run stops with a message before it starts:
switch on **Half size** (a quarter of the space) or save the output on a disk
with more free space. Masters (dark, bias, flat) are not saved either.

**Darks, flats, bias and the foreground image** are folded under **Darks, flats,
foreground**, with the number of files in the title; the group opens by itself
when such files are added. **Normalisation** and **Remove each frame's
gradient** are folded under **Even out the frames**, below the light frames.

### 8.3 Settings

**Composition** and **Sky region** are always shown; the other settings are under **Advanced ▸**.

| Setting | What it does |
|---|---|
| **Composition** | **Align stars**: the frames are aligned on the stars and combined. **Accumulation** averages them; **Select best pixels** (default) drops outliers (planes, satellites); **Freeze ground** aligns only the sky, so sky and foreground both stay sharp (needs a sky region); **Align only** just writes the aligned frames. **Star trails**: no alignment, the sky keeps the brightest value of every pixel. **Trail fade**: **Fade in** (the trails start faint, Sequator's motion effect), **Fade out**, or **Both ends** (a comet-like taper). **Fill gaps between frames**: the short breaks of the camera's interval are filled along the measured star motion, so the trails are continuous lines instead of dashes. |
| **Sky region** | Where the sky is. **All sky**: the whole frame is sky (no foreground, e.g. telescope or deep-sky shots). **Boundary line**: drag a line along the horizon. **Gradient**: the line plus a soft transition. **Irregular mask**: paint the sky with the left mouse button, erase with the right one; **Brush size** (slider or mouse wheel). **Detect sky** paints a first mask from the brightness and the stars – approximate, so check it and correct it with the brush. The mask's edge is softened a little, inside the sky only, so the foreground gets none of the sky (no halos along the horizon). **Show detected stars** circles the stars the last run found in the shown frame. |
| **Sigma clipping** | How strictly outliers are removed (low / high × σ). 2–3 is usual; lower removes more but leaves more noise. Needs at least 4 frames, works best with 10+. |
| **Frame rejection** | Leaves out frames clearly worse than the typical one: clouds or dew (dimmer stars), few stars, blurred or elongated stars (focus, wind, a bumped tripod). |
| **RAW conversion** | White balance (camera, image average, daylight), demosaicing (AHD by default; DHT or AAHD often give less colour noise at high ISO) and **half size** (4× fewer pixels, much faster). **Ignore EXIF orientation** stacks the frames as the sensor recorded them instead of turning them upright by the base frame's tag: only for a set whose tags are wrong or mixed (e.g. the camera pointed straight up), and before drawing a sky region. |
| **Reduce dynamic noises** | Finds and removes hot pixels without dark frames. |
| **Take out hot pixels** | Under the list of light frames, shown only while no dark frames are loaded (on by default). An emergency measure for frames without darks, bias or flats: aligning the frames turns each hot pixel into a short coloured streak. What sticks out at the same place in most frames (the stars move between them) is taken out of every frame before stacking; the log says how many. With darks it is not needed, and it is not used. `panocli stack --no-hot-pixels` turns it off. |
| **Reduce distor. effects** | Corrects lens distortion that leaves short trails in the corners of long sequences: **Lens**, **Complex** (ultra wide-angle lenses, refraction near the horizon) or **Auto**. |
| **Merge 4 pixels** | Adds up 2×2 pixels: brighter and less noisy, half the width and height. |
| **Time-lapse** | Stacks every N consecutive frames into one, giving a numbered sequence of low-noise frames in a folder next to the output. |

### 8.4 The views

The picture is always shown **as the file will hold it**, and a line under the
buttons says so. Linear data (a FITS or XISF frame, or a result saved as
**Linear**) would look black, so it is brightened: the tick **Brighten on the
screen only** turns that off and on. It never changes the file.

- **Base image**: the frame the others are aligned to; the sky region is drawn
  here. Choose a file in a group's dropdown to see it.
- **Result**: the stack after post-processing. Drag to pan, mouse wheel to
  zoom, **Fit** to see all of it.
- **Frame report**: a chart of every measure per frame, each divided by its
  median, so a bad frame stands out (red = left out, blue = the base image);
  below it one line per star image: stars found, star size (FWHM),
  elongation, sky level, light (brightness of the stars compared with the
  base image), alignment error, whether the frame was used and why not.
  Under the table, the **process log**: every step of the run, what it did
  (calibration, sky region, frames used, distortion, gap filling, foreground,
  post-processing) and how long it took. **Click a frame** in the chart or
  the table to exclude it (or include it again), then click **Start** again.

### 8.5 Post-processing

The right panel is titled **After stacking**: its steps run in the order
shown. **Process the stack** applies them; **Save the plain stacks
only** saves just the calibrated, stacked data, linear, for Siril or
PixInsight (with filters, each filter's stack on its own).

Applied to the stacked result at once; **Start** saves with these settings,
**Save result…** saves again.

After a full run, **✎ Use in Post-processing** and **⇄ Use in the Stitcher** appear at the top of the right panel.

| Setting | What it does |
|---|---|
| **Background extraction** | Subtracts a smooth model of the sky background (gradients from light pollution, moonlight, vignetting); the sky keeps its average level. For **All sky** (deep sky) the **Model** can be **RBF**: a flexible surface through sample boxes of the sky, which follows several glows or a bright corner that a polynomial cannot; **Samples per line** (boxes along the long side) and **Smoothing** set how closely it follows; **Grid tolerance** sets how far a box may stand out before it counts as an object (higher keeps more), and **Show the samples** marks them on the result (green used, red left out). Stars, galaxies, nebulae and the Milky Way, and the area just around them, are left out of the samples automatically. Landscapes (other sky regions) use the **Polynomial** of the chosen **Degree**. **Strength** (also in Post-processing) sets how much of the gradient found is taken out: on a large nebula or galaxy that fills the frame the model takes part of it for background and darkens it; a lower strength (e.g. 50 %) keeps more of it. **Fisheye: inside the image circle only** (for a circular fisheye) measures the model inside the lit image circle only, found automatically, and leaves the dark outside alone, so the black corners do not bend it. |
| **Color calibration** | **Auto**: makes the sky background neutral grey and the average star white. **Manual**: drag **▭ Background area** over empty sky and **▭ White reference** over something that should be white on average (a star field, a galaxy, a sun-like star) on the result; **Temperature** and **Tint** adjust on top. Without areas only temperature and tint apply. |
| **Reduce colour noise** | Removes coloured speckles and blotches: wavelet noise reduction on the colour layers only, the brightness stays exactly as it was. |
| **Light pollution** | **Deep sky**: removes a smooth glow. **Uneven**: follows the glow tile by tile (domes of city light in wide-angle shots). **Strength** sets how much is removed. Correct the vignetting first (vignetting images), or it gets worse. |
| **Enhance star light** | Lifts the stars above the sky background without boosting its noise. |
| **Auto brightness** | Puts the sky at a pleasant level without clipping the brightest stars. |
| **High dynamic range** | Compresses bright stars and lights instead of clipping them. |
| **Tone** | **sRGB curve** (as a camera does), **MTF stretch** (black point, midtones, white point; automatic or by hand), **Arcsinh stretch** (stretch factor; keeps star colours), **GHS stretch** (generalized hyperbolic: stretch, local intensity, symmetry point) or **Linear** (no curve). For Arcsinh and GHS the black point (and GHS's symmetry point) are measured on the sky background unless you untick **Black point from the background**. |
| **Color space** | sRGB or Adobe RGB for TIFF and JPEG output, with the matching colour profile (ICC) in the file. |
| **Save: Linear / Stretched** | **Linear (for processing)**: the file gets the light as measured (after background extraction, colour calibration and brightness), for the Post-processing tab, Siril or PixInsight; it looks dark in ordinary viewers, so use FITS, XISF or TIFF. **Stretched (for viewing)**: the file gets the image as shown, ready to view and share. Until you choose, FITS / XISF get linear data and TIFF / PNG / JPEG the stretched image. With linear data in the file, **High dynamic range**, **Tone** and **Color space** are greyed: they shape only a stretched file. |
| **Use in the Stitcher** | Adds the saved result to the Panorama stitcher tab, as one panel of a panorama (see 8.7). |

### 8.6 Projects

**Save project…** writes a `.stackproj` file with the file lists, the sky
region and every setting. **Open project…** (or `panostitch
night.stackproj`) brings it back. Files are found by their full path, or
relative to the project file if the folder was moved.

### 8.7 Panoramas of stacked panels

A Milky Way panorama with low noise: shoot several frames at each position of
the panorama (with overlap between the positions), then:

1. Stack the frames of the first position (Start), then click **Use in the
   Stitcher**.
2. Replace the star images with those of the next position, give the output a
   new name, Start, **Use in the Stitcher** again; and so on.
3. In the Panorama stitcher tab, **Run all steps** joins the stacked panels.

Save each panel as `.tif`; the same post-processing for all panels keeps their
brightness and colours alike.

### 8.8 Tips

- Shoot at least 10–20 star images with the same settings, plus 10–20 noise
  images right after, without moving the camera.
- Set the sky region carefully: trees and buildings that are counted as sky
  are blurred by the alignment. **Detect sky** is a quick start, not the
  last word.
- Look at the Frame report after a Quick preview: the chart shows at once
  which frames are worse (clouds, wind, dew).
- Use **Freeze ground** when the foreground matters, **Select best pixels**
  when it does not.
- For processing in other programs, save as `.fits` and switch on **Linear
  (for processing)**.
- From a terminal, `panocli stack` stacks without the window; `panocli stack
  --help` lists its options (see [Use without the window](#15-use-without-the-window)).

### 8.9 Filters and narrowband (mono cameras)

A mono camera takes the colour through filters: L, R, G, B, or narrowband
Hα, OIII and SII. Add the whole night as light frames (a folder works):

- **Sorting:** files whose FITS header (IMAGETYP) or name says *dark*,
  *flat*, *bias* or *flat dark* go to their own groups by themselves.
- **Filters:** each light frame and flat gets its filter from the header
  (FILTER) or the file name (…_OIII_…, …FILTER-Ha…). Under the input list a
  line per filter shows its frames and which flats and darks it gets. To set
  a filter by hand, choose the file in its group's dropdown, then **Filter**
  below (and **… for the other … without a filter**).
- **Filter names the program does not know:** a header like *Ha 7nm* or
  *Antlia SII 3nm* is read; a filter wheel that writes only its position
  (*FILTER = '1'*) shows an orange line per position, *FILTER “1”: 42 frames*,
  where you choose its filter once for all of them.
- **Calibration per filter:** the line of each filter shows where its flats,
  darks, bias and flat darks come from, and each is a choice: **Auto** (its
  own, taken through it, else those without a filter), **Own**, **Shared**
  (those without a filter), **those of another filter** (e.g. one set of
  flats taken through L for every filter), or **None**. So both setups work:
  flats per filter, or one set for all. A filter left without flats or darks
  is shown in orange. Darks of several exposures are matched to the lights'
  exposure.
- **Few frames of a filter:** a filter with only 2 or 3 frames is averaged
  (rejecting outliers needs at least 4 frames), the others are stacked as
  chosen.

With two or more filters, **Start** stacks each filter on its own (mono: a
third of the memory and time), aligns the stacks to each other on their stars
(to Hα, else L), cuts them to the area all of them cover (the edges would
otherwise show coloured stripes) and combines them. The step **Combine the
filters** on the right sets how:

| Control | What it does |
|---|---|
| **Palette** | **SHO** (the Hubble palette: SII red, Hα green, OIII blue), **HOO** (two filters, close to the true colours), **HSO**, **HOS**, **OHS**; **RGB**, **LRGB** (brightness from L), **HaRGB** (Hα added to red), **HaLRGB**. Only palettes the filters allow are offered; a palette that does not fit is replaced by one that does. |
| **Even out the filters' levels** | SII and OIII are often several times fainter than Hα; each filter is scaled so its bright signal matches. The factor found is shown next to the filter (*auto ×2.40*). |
| **Strength** of each filter | On top of that: raise a faint filter, tame a strong one. |
| **Reduce green** | SHO's strong Hα lands in green; reducing it turns the image gold and blue. |
| **Reduce magenta** | Cleans the magenta stars of SHO. |
| **Advanced** | **Code**: any three letters for red, green and blue (H, O, S, L, R, G, B); **Luminance**: from the colours, the L stack, or synthetic (all filters); **Hα into red**, **Hα into luminance**; **Cut to the area all filters cover**; **Own mix**: each of red, green and blue as a weighted mix of the filters. |

The result follows every change at once, without stacking again. Background
extraction runs on each filter before they are combined; colour calibration
is off for narrowband palettes (it would fight the palette) and on for RGB.
Besides the colour image, each filter's stack is saved, mono, aligned and cut
like it (*name_Ha.fits*, *name_OIII.fits* …). Stacks made elsewhere are
combined in the Post-processing tab ([Combine channels](#9-post-processing)).

**Mono and filter data.** The preset **Narrowband / mono (telescope)** sets
the whole frame as sky, frames that only shift and turn (normalised to each
other), RBF background extraction, no colour calibration, the automatic
stretch, and a palette that fits the filters. As soon as the light frames are
mono or carry filters, the settings that do not apply are hidden: colour
calibration, colour noise and colour space for one mono filter (the result is
grey), light pollution, the foreground image and time-lapse (landscape
tools), and white balance and demosaicing when the frames are not camera RAW.
Hiding switches nothing off, and a setting in use stays shown; **Show all**
(top of the right panel) brings everything back.

---

## 9. Post-processing

The **Post-processing** tab does the last
steps on a stacked or stitched image, so you don't need another program for
them: turn and crop, stretch linear data, white balance, light, curves,
colour, noise, stars, sharpening, and saving at the size you want.

**Getting an image in:** **Open…** (Ctrl+O) or type a path and press Enter;
**✎ Use in Post-processing** in the Star stacking tab; or **✎ Post-process**
in the stitcher after saving a panorama. FITS and XISF files are treated as
linear data and start with the automatic stretch; JPEG, TIFF and PNG are
treated as finished images (no stretch). **Linear data (needs stretching)**
switches this by hand.

The preview works on a copy of at most 2000 px, so it follows the sliders
almost at once. **Save** processes the full image in the background with
exactly the same settings; values the program measures (automatic stretch,
neutral background) are taken from the preview, so the saved file looks like
the preview.

The steps always run in this order, top to bottom on the left:

| Section | What it does |
|---|---|
| **Turn and crop** | ⟲ ⟳ quarter turns, **Mirror**, **Rotate** by any angle (fine near 0°, as Yaw/Pitch/Roll in the stitcher), **Cut away the empty corners** after rotating, crop from each side, or crop to a shape (3:2, 4:3, 16:9, 4:5, 1:1, 2:1). |
| **Fisheye** | For a circular fisheye. **◯ Find the circle** finds the lit image circle (dark corners around it); **✎ Draw the circle**: press at its centre and drag out to its edge. A yellow outline shows it. Outside the circle no mask or look applies, and background extraction, colour calibration and the automatic stretch measure inside it only, so the black corners don't spoil them. **Black outside the circle** makes the rest black (noise, glow, the lens's rim). **Off** applies everything to the whole image again. |
| **Stretch** (linear data) | **Background extraction** and **Colour calibration** first (both optional, on the linear data), then the stretch method (below). Background extraction has two models: **Polynomial**, a smooth surface for landscapes, and **RBF**, a flexible surface through samples across the image that follows uneven light pollution, for images that are all sky (deep sky, or a fisheye in fisheye mode). |
| **White balance** | On linear light, before the stretch. **◎ Sample grey**, then drag a rectangle over something that should be neutral (sky background, a cloud): the colour multipliers are set from it. **Neutral background** makes the darker half grey. **Temperature** and **Tint** (−100 … 100) fix casts from slight to severe: the temperature follows the colours of light from 2,000 K (sodium street lights, at −100) to 25,000 K (at 100). Tick **K** to set it in kelvin instead: the colour of the light the picture is corrected for, e.g. 3200 K makes tungsten light neutral and 6500 K changes nothing (the choice is kept for every tab). Finished images are taken out of their sRGB curve for this and put back, so the balance is right at every brightness. |
| **Light** | **Exposure** (EV), **Contrast**, **Highlights** (around 75 %), **Midtones** (50 %), **Shadows** (25 %), **Whites** and **Blacks** (the end points), as in photo editors. **Texture** brings out fine structure (rock, grass, the Milky Way's grain) or smooths it; **Clarity** sets the contrast of larger shapes in the midtones (dust lanes, clouds); **Dehaze** takes out haze and the glow of light pollution, or adds haze when lowered. Strong Dehaze darkens a thin haze a lot, so check the sky's colour after. **Texture**, **Clarity** and **Dehaze** are folded under *Texture, clarity, dehaze* (• when in use). |
| **Curves** | One curve for all colours (**RGB**) and one each for **Red**, **Green**, **Blue**. Click to add a point, drag to move it, right-click to remove it. The histogram behind the curve is of what goes into it. A • marks the curves you changed. |
| **Colour** | **Saturation** (0 = black and white) and **Vibrance** (dull colours more than strong ones). |
| **Colour mixer** (in Colour) | **Hue**, **Saturation** and **Brightness** of eight colours, each on its own: red, orange, yellow, green, aqua, blue, purple, magenta; **All** shows the three under each other. The rail of each slider shows what it makes of its colour. Neighbouring colours blend into each other, so no edges appear in a sky. **◎ Pick in the picture**, then drag up or down on a colour in the picture: the sliders of the colours found there move. Nearly grey areas are left alone, as the colour of a dark sky is mostly noise. With **Saturation** at 0 the brightness sliders set how light each colour comes out in black and white. Blue darker and more saturated deepens a day sky; orange less saturated calms the glow of street lights. |
| **Detail** | **Noise reduction** (smooths flat areas, keeps edges and stars), **Colour noise**, **Star reduction** (smaller stars), **Sharpen** (0–5) and its radius (0.5–10 px). Radii are in pixels of the full image, so the preview matches the saved result. |
| **Sky and foreground** | Looks of their own for the sky and the foreground, on top of everything above, through a mask (see below). **Mask 3**, **4** and **5** add looks of their own where you paint them. **✚ Mask** adds them one at a time (one in use is always shown). |

**Stretch methods:**

| Method | Use |
|---|---|
| **Off** | The image is already finished. |
| **sRGB curve** | As a camera would: for linear data that only needs the normal gamma. |
| **MTF, automatic** | Black point just below the sky background, midtones so the background ends up at **Background** brightness (as Siril's AutoStretch / PixInsight's STF). **Each colour on its own** (default) measures red, green and blue separately, so a camera stack's colour cast doesn't hide the picture; the data itself is not changed. **Auto → manual** continues by hand from the measured values. |
| **MTF, manual** | Black point, midtones and white point (midtones transfer function). |
| **Arcsinh** | Inverse hyperbolic sine: strong stretch that keeps star colours. **Stretch factor** 1–10000; deep stacks with a faint background need several thousand. |
| **Generalized hyperbolic (GHS)** | **Stretch ln(D+1)** (strength), **Local intensity b** (how narrowly the stretch concentrates around the symmetry point), **Symmetry point** (where the stretch is strongest: put it on the sky background), **Protect shadows** and **Protect highlights** (straight line below / above them). |

For Arcsinh and GHS: **Inverse** uses the inverse curve (compresses instead of
stretching, e.g. to undo too strong a stretch); **Keep star colours** stretches
the brightness and keeps each pixel's colour (off: each colour on its own,
more saturated sky, paler stars); **Points from the background** sets the
black point just below the background of the darkest colour and, for GHS, the
symmetry point on the background.

**View** (above the preview) only changes how the preview is shown, never
the saved image, as Siril's display modes: **Linear (as saved)**,
**Logarithm**, **Square root**, **Squared**, **Asinh**, **AutoStretch**,
**Histogram equalisation**. Useful to look into the shadows or check the
background without changing anything. "view only" is shown while it is not
Linear. In Night mode, when the file will hold linear data (**Linear (for processing)** and FITS, XISF or TIFF), an orange line under the status says so: the file gets only turning and cropping, the background, colour calibration and white balance, while the preview shows the finished look.

**◐ Compare** (hold it, or hold B) shows the starting point: turned, cropped
and stretched, nothing else.

**Save** (bottom right, always in view): the file's name (a whole path can be
typed too), type and **Folder…**, one sentence on what the file will hold with
its size in pixels, **⬇ Save** and **Save as…**. When the picture has changed
since, *changed since it was saved* appears there. **Size of the file**, above
it: **Size** (full, or a longest side such as 2048 px for forums), **JPEG
quality** and the camera data. The memory saving needs is shown when the mouse
rests on **⬇ Save**; an orange line says when there is not enough. FITS / XISF
get the finished (stretched) image as 32-bit float.

**Keep settings for the next image** (left) gives several images the same look,
e.g. the panels of a panorama.

| Key | Action |
|---|---|
| Ctrl+O | Open an image |
| Ctrl+S | Save (to the file name shown) |
| Ctrl+Shift+S | Save as… |
| F | Fit the preview |
| B (hold) | Compare with the starting point |
| Ctrl+Z, Ctrl+Y | Undo, redo |

**Sky and foreground** (closed at first): a landscape under the stars often
needs the two treated differently, e.g. less noise and smaller stars in the
sky, a brighter and warmer foreground. The mask works like a layer mask in
GIMP or Photoshop: every spot can be anything from foreground (0) through
grey (both looks mixed) to sky (1). Paint it with **✎ Paint** (left button =
towards sky, right button = towards foreground, mouse wheel = brush size) or
let **◎ Detect sky** find it (sky at the top; correct it with the brush; for
a circular fisheye use **◯ Fisheye circle**, chapter 10), with **All sky**,
**Invert** and **Clear** to start over. The brush has a **size**, a
**softness** (how much of its radius fades out: 0 = a hard edge, 100 = soft
from the middle; the inner circle of the outline shows the hard core) and a
**strength** (how far one stroke moves the mask: at 50 % a stroke makes
foreground half sky; going over the same place again in one stroke does not
add up, a new stroke does). Soft, weak strokes blend the looks where sky and
land meet gradually, e.g. a glow on the horizon. Then choose **Sky** or
**Foreground** and set its light, temperature, colour and detail. **Show
mask** tints the sky blue and the foreground orange, the greys in between
(always shown while painting). The mask lies on the image itself, so it
stays in place when you turn or crop. The saved file gets the same looks; a
• after the section's name shows that they are in use.

**Masks 3, 4 and 5** (in the same section, next to Sky and Foreground) are empty at first and cover nothing until you paint them. **✚ Mask** adds them one at a time (one in use is always shown). Each has a look of its own, applied on top of the whole-frame, sky and foreground looks, only where it is painted: e.g. to fix a bad gradient at the horizon or brighten one tree. Choose the mask under **Adjust:**, paint it with the same brush (left button = where its look applies, right button = erase) and set its look; **Fill** covers the whole image, **Clear** empties it. **Show mask** tints mask 3 magenta, mask 4 green and mask 5 red. In fisheye mode no mask applies outside the circle.

**↶** (undo) and **↷** (redo) (Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z) step back and
forward through the changes; a slider drag or a brush stroke counts as one
step, and the button's tooltip says what it undoes.

**✂ Crop** crops on the image: the whole image is shown with a frame; drag to
draw a new frame, drag its edges or corners to adjust it, drag inside it to
move it. Click **✂ Crop: done** to see the result. The shape buttons and crop
sliders in **Turn and crop** set the same frame.

**Presets** (at the top, under the image): type a name and **Save** to keep
the current look: stretch, white balance, light, curves, colour, detail and the
sky and foreground looks, but not the turn, the crop or the export size (they
belong to one image). **Preset** applies a saved look to the open image
(Ctrl+Z undoes it); **Delete** removes the preset whose name is typed.
Presets are kept in the settings folder (`presets`).

**Noise reduction** works with wavelets: the image is split into layers of
fine to coarse detail, and in each the small wiggles that noise makes are
shrunk while stars, edges and structure stay. The noise is measured area by
area, so it works on linear and on stretched images alike. **Noise
reduction** treats the brightness, **Colour noise** only the colour (the
brightness stays exactly as it was).

**Saving linear.** When the image is linear (a stretch is chosen), **Linear
(for processing)** under the file name saves only the linear steps: turn and
crop, background extraction, colour calibration and white balance, for
further processing elsewhere. **Stretched (for viewing)** saves everything as
shown.

**Combine channels** (Night mode, at the top on the left) combines mono
stacks of several filters made here or in another program (FITS, XISF,
TIFF): **Add stacks…**, check the filter of each (read from the header or the
name), then **◐ Combine**. They are aligned on their stars, cut to the area
all of them cover, and the colour image opens as linear data, so every step
below works on it. The palette, strengths and Advanced settings are those of
the Star stacking tab ([8.9](#89-filters-and-narrowband-mono-cameras)); a
change re-combines the image and keeps the other adjustments.

---

## 10. Timelapse

The **Timelapse** tab makes a video from a
sequence of frames: a landscape under the night sky shot from a tripod,
with the sky turning over a still foreground. A slow zoom or a slider-like
move across the frame can give it a camera move.

**Projects:** **⬇ Save project…** keeps the frames, the looks, the mask
(and fisheye circle) and every video setting in a `.tlproj` file;
**⇪ Open project…** (Ctrl+O) brings it all back, also after the folder was
moved. Ctrl+S saves to the open project at once. "Start from the
Post-processing tab's look" is kept as a switch: it uses the image open in
Post-processing at the time.

**Frames:** add files or a folder; they play in file-name order (camera
numbering). Click one to show it in the middle; ◀ ▶ step through them.
With camera RAW frames, **RAW via** chooses how they are read: **built-in**
(the default) is fast and treats every frame alike; **rawtherapee** applies
the edits saved in RawTherapee's `.pp3` files next to the frames, but takes
several seconds per frame (about ten times as long); **auto** uses
RawTherapee only for frames that have a `.pp3` file. The tab says how many
frames have one. RawTherapee writes a `.pp3` for every photo opened in its
file browser, so having one does not mean the photo was edited.

**Frame and Video preview** (above the picture): **Frame** shows the selected
frame, for the look, the mask and the clean-up. **Video preview** shows the
video as it will be: its shape, the camera move, the deflicker and the look
(not the clean-up). **▶ Play** (Space) plays it. The frames are first read
once, small, in the background: about 45 seconds for 300 RAW frames (24 MP) on
a desktop PC. After that, changes to the look, the deflicker and the camera
move show at once.

**Cutting the ends and leaving frames out** (under the picture): the strip shows
every frame of the sequence; click or drag to go to one. **⇤ Start here** and
**End here ⇥** leave out everything before or after the selected frame, e.g.
you setting up the camera. **Leave out** takes out one frame, e.g. with a lamp
in it, and **Use all** brings all of them back. Frames left out are struck
through in the list and shaded in the strip; their files are not touched, and
the project remembers them. The thin line in the strip is the brightness of the
frames as shot, the strong one after the deflicker, so you can see what it
does.

| Key | |
|---|---|
| Space | Play or pause |
| ← → | Previous, next frame |
| Home, End | First, last frame |
| I, O | Start here, end here |
| X | Leave this frame out, or use it again |
| F | Whole frame in view |

**Look:** the same light and colour sliders as in Post-processing (exposure,
contrast, highlights, midtones, shadows, whites, blacks, temperature, tint,
saturation, vibrance, colour mixer), set separately for the **Whole frame**, the **Sky**
and the **Foreground**. Sky and foreground come on top of the whole-frame
look, only inside their part of the mask; • marks the parts you changed. The
selected frame shows the look (**Show the look**; off shows the frame as it
is). Deflicker and the camera move show in the **Video preview**. **Mask 3**, **4** and **5** add looks of their own where you paint them (empty at first), e.g. to fix a gradient at the horizon; **Show mask** tints them magenta, green and red. **✚ Mask** adds them one at a time (one in use is always shown).

**Mask:** as in Post-processing (chapter 9): **✎ Paint**, **◎ Detect sky**,
**All sky**, **Invert**, **Clear**, the brush's size, softness and strength,
**Show mask**. One mask
serves every frame, because on a tripod the foreground does not move.

For an all-sky timelapse with a circular fisheye pointing up, **◯ Fisheye
circle** finds the lit image circle and makes the sky a disc in its middle;
the ring outside it (horizon, trees, lights) is foreground. **Sky circle**
sets how much of the circle's radius is sky, and **Circle edge** (% of its
radius) turns the border into a radial gradient. Correct the rest with the
brush, e.g. a telescope or a person reaching into the sky.

**Video:**

| Setting | What it does |
|---|---|
| **Deflicker** | Evens out brightness and colour jumps between frames (exposure steps, changing light, the camera's white balance). **Light** compares each frame with its neighbours (**Smoothing**, in frames); **Strong** uses three times as many. Slow changes such as dusk stay. **Colour too** evens out each colour on its own; **Region by region** does it on a coarse grid across the frame, so large-scale changes in one part (light pollution, a passing light, dawn on one side) are evened out where they happen. Both work for ordinary and fisheye lenses. Measuring reads every frame once more. |
| **Start from the Post-processing tab's look** | Every frame first gets the settings of the image open in Post-processing (stretch, white balance, light, curves, colour, detail; not its turn and crop), then the look set here. Values measured by the automatic stretch come from the first frame and serve all, so the video does not flicker. |
| **Slider move** | As if the camera rode on a motorised slider: the video shows a part of the frame this many percent smaller (up to 20 %) and moves it across the frame, **Left → right**, **Right → left**, **Up** or **Down**. The move is smooth, not in whole-pixel steps. |
| **Slow zoom in** | Zooms in slowly over the whole video; can be combined with the slider move. |
| **Start and stop gently** | The move and the zoom speed up at the start and slow down at the end; off: the same speed all the way. The preview outlines where the video starts (bright) and ends (faint). |

**Clean-up** (under Video, in Night mode): each frame is compared with its
neighbours, so the frames must follow one another at a steady pace.

| Setting | What it does |
|---|---|
| **Take out hot pixels** | Bright dots at the same place in every frame. The stars move, so they stay. |
| **Remove satellites, planes and meteors** | What is bright in the sky in one frame only is replaced from the frames before and after, aligned on the stars. Trails that come back at the same place in the next frame can stay. It takes out meteors too: leave it off if you want to keep them. |
| **Smooth the sky** | Averages the sky over 3–9 frames aligned on the stars: less noise, less twinkling. |
| **Smooth the foreground** | Averages the still foreground over 3–9 frames: less noise. |

**Show it on the selected frame** reads the neighbouring frames and shows the
result in a few seconds; untick to compare. Sky and foreground come from the
mask; without one they are found by themselves. The clean-up makes the video
slower to make.

**Output:**

| Setting | What it does |
|---|---|
| **Format** | **MP4** (H.264) and **WebM** (VP9) are made with ffmpeg. Install it (ffmpeg.org; Windows: `winget install ffmpeg`; Linux: the package manager; macOS: Homebrew) or put it next to the program; the tab says where it found it. **Animated GIF** and **Numbered images** (TIFF or PNG 16-bit, JPEG) need nothing else. GIFs of star fields are large (about 1 MB per frame at 720p; MP4 is 5–10 times smaller), so they suit short clips. |
| **Frame rate** | 12–60 frames per second. |
| **Resolution** | As the frames, 4K, 1440p, 1080p or 720p; never scaled up. Up to 1080p, camera RAW frames are read at half size, which is quicker and still sharp enough. |
| **Shape** | The video's shape; the frame is cut to it and the preview outlines the cut. **As the frames** (no cut), **16:9**, **3:2** and **4:3** (these follow the frames' orientation), **1:1 square** (the whole circle of an all-sky fisheye) or **9:16 vertical** (phones). At 1080p: 1920 × 1080, 1620 × 1080, 1440 × 1080, 1080 × 1080 and 1080 × 1920. With a fisheye circle, the tab warns when a shape cuts off part of the sky. When the frames come from a circular fisheye, the shape is set to 1:1 by itself, until you choose one. |
| **Quality** | For MP4, WebM and JPEG images: higher = better picture, bigger file. |
| **Play forward, then back** | The frames again in reverse at the end, so the video loops smoothly. |
| **Hold last frame** | Keeps the last frame on for a few seconds. |

Below the settings: how many frames, how long the video runs and its size in
pixels. **▶ Make video** stays in view at the bottom right. It works in the background, up to eight frames at a
time (fewer when memory is short), with
a progress bar (time elapsed and time left) and **✖ Cancel** (nothing is
kept). A report then shows the frames, the video's size, frame rate and
length, the time it took, and the file with its size, or what went wrong.
For example, 69 RAW frames (24 MP) became a 1080p MP4 with deflicker in about
half a minute on a desktop PC.

---

## 11. RAW files

Supported: **Canon CR2 and CR3, Nikon NEF and NRW, Sony ARW and SRF, DNG, Fuji
RAF, Olympus ORF, Panasonic RW2, Pentax PEF, Samsung SRW**, and others. Exact
camera support depends on the decoder; the built-in one knows most cameras of
the last two decades, LibRaw (if installed) about 1250.

**RAW via** chooses the decoder:

| Option | Decoder | Character |
|---|---|---|
| **auto** | the first that works, in the order below; RawTherapee first if the photo has a `.pp3` file | recommended |
| **built-in** | the program's own decoder | always available, fast; neutral rendering with the camera's colours and white balance and no automatic brightening, so all frames keep the same exposure |
| **libraw** | `dcraw_emu` (LibRaw) | similar to built-in; for cameras the built-in decoder does not know |
| **rawtherapee** | `rawtherapee-cli` | **uses your RawTherapee edits** saved in `photo.NEF.pp3`; otherwise RawTherapee's default look |
| **darktable** | `darktable-cli` | darktable's default rendering (including lens correction where available); slowest |
| **dcraw** | `dcraw` | fallback; cannot read CR3 |

Only built-in is always available; the others appear when the program is
installed on your computer. Star stacking needs linear data, so it uses only
built-in, libraw or dcraw.

The external decoders write a 16-bit image into a temporary folder that is
deleted afterwards. Nothing is written next to your photos.

**Tip:** for consistent colours across the panorama, use the same edits (the
same `.pp3` profile) for all frames, or use **built-in** and correct the
colours afterwards.

---

## 12. FITS files (astronomy)

Files ending in **`.fits`, `.fit` or `.fts`** are read directly, with no extra
software. Supported:

| Content | Examples | How it is read |
|---|---|---|
| **8-, 16-, 32- and 64-bit integer, 32- and 64-bit float** | camera captures, stacking results | scaled to 0…1 (16-bit unsigned: 0…65535) |
| **Colour (3 planes)** | stacked results from Siril, PixInsight, DSS | as RGB |
| **Mono** | mono cameras, single filters | as grey |
| **Colour camera raw (Bayer)** | frames from ZWO, ToupTek, QHY… with a `BAYERPAT` header (RGGB, BGGR, GRBG, GBRG) | debayered; with **half size** one colour pixel per 2×2 cell (fast, clean), otherwise interpolated at full size |
| **Row order** | `ROWORDER` = `TOP-DOWN` or `BOTTOM-UP` (the FITS default) | the image is shown the right way up |

Not supported: **tile-compressed files (`.fz`)**. Decompress them first, e.g.
with `funpack`. Extra parts of a file (tables, ICC profiles) are ignored; the
first image is used.

**Notes for deep-sky mosaics:**

- Use the **deep-sky mosaic** preset. Telescope tiles only shift and rotate
  (field rotation), which the *similarity* model describes exactly.
- **Stacked, calibrated tiles** stitch best. Single short frames have few
  visible stars and a lot of noise.
- Raw colour-camera frames are not white-balanced, so they look green; the
  stretch does not change colour balance.
- Save as **FITS** to continue processing (background extraction, colour
  calibration, final stretch) in Siril or PixInsight. The FITS output keeps the
  linear values.

**Colour filter array.** Frames of colour astro cameras are debayered by the
pattern their header names (BAYERPAT). In Star stacking, **RAW conversion**
(Advanced) → **Colour filter array (FITS / XISF)** sets it by hand: **From the
file**, a pattern (RGGB, BGGR, GRBG, GBRG) for files without one, or **Mono (no
debayer)** for a mono camera whose files claim a pattern. **Half size**
debayers as super-pixels: one colour pixel per 2×2, no interpolation. Mono
images are saved as one plane in FITS and XISF.

---

## 13. Saving

Click **Save panorama…** and choose a file name. The file type follows
the extension:

| Extension | Result |
|---|---|
| `.tif` / `.tiff` | 16 bits per channel, best for further editing; saved **as shown** (with exposure and stretch) |
| `.png` | 16 bits per channel; as shown |
| `.jpg` | 8 bits per channel, smaller file; as shown |
| `.fits` / `.fit` / `.fts` | 32-bit float, three colour planes; **linear** (exposure and brightness factors applied, but **no stretch**, no clipping), for astronomy software |

**Format** (above **Output size**) chooses the type. **automatic** follows the
photos and says what it picks: JPEG when all photos are JPEG (phones), FITS or
XISF when all images are, otherwise 16-bit TIFF. The save dialog offers the
same types (on Windows under *Save as type*); a name typed without a type gets
the chosen one.

**Output size** (above the Save button) sets how big the saved panorama is, in
% of the photos' full camera resolution; the line below it shows the size in
pixels (after a preview). The buttons ¼, ½ and full are quick choices (**2× output size** is under **Advanced** in step 4).
100 % keeps all the detail; RAW files loaded with **half size** are read again
at full size while saving, so this needs more time and memory. 50 % or 25 %
give a smaller file quickly, above 100 % enlarges (no new detail). Below 100 %, each pixel of the panorama is the average of the photo pixels it covers, so a smaller panorama is also less noisy, not only smaller. A Mercator or cylindrical view enlarges the sky towards the top, though: high up the photos are shown at their own size or larger even at 25–50 %, so the sky there gets no smoother.

When parts of the panorama would be enlarged over the camera's pixels (by more
than 1.25×, in more than 2 % of it), an orange ⚠ line under the size says how
much: softer and noisier there, and a larger file for no more detail. A
smaller size helps; for a panorama up to the zenith, Stereographic or Fisheye
enlarges the top of the sky much less than Mercator, cylindrical or spherical.

Below the size, an estimate shows how much memory saving needs and how big
the file can get, next to what is free. It turns orange (⚠) when it does not
fit; hover over it for what to do. Saving then refuses with the same advice
instead of filling the memory, which would make the whole computer stop
responding. Loading stops early, with a message, when the memory is almost
full.

A large panorama is rendered in bands of rows when it does not fit in memory
in one piece; the status line then counts the bands. Only the finished
panorama is kept whole, in the file's own format (3 bytes per pixel for JPEG,
6 for 16-bit TIFF and PNG), and photos read again at full size are kept in
half precision. So a 16-bit TIFF of 20,000 × 8,000 px needs about 1 GB plus
one band and the photos, where it used to need about 8 GB. With **Smart**
blending each band is rendered with some overlap, so the bands join without a
visible step. Saving never uses more than 85 % of the memory.

Panoramas wider or taller than 60,000 px are refused. This almost always means
that one pair is matched wrongly or that the projection is unsuitable; try
cylindrical or spherical.

While the stitcher works, the status line shows the time elapsed. After
saving, a small **report** under the Save button sums it up: how many photos
are in the panorama (and how many did not match), the stitching time (loading,
matching and previews since the first photo was added), the saving time, the
size in pixels and the file with its size, or the error if saving failed.
× closes it.

**Linear or stretched.** Above **Save panorama…**, **Linear (for processing)**
saves the panorama without the stretch (exposure and brightness factors
applied), for astronomy software, and **Stretched (for viewing)** saves it as
shown. Until you choose, FITS and XISF are linear and TIFF, PNG and JPEG
stretched. Linear data needs many levels: use FITS, XISF or TIFF for it, not
JPEG or PNG. For JPEG and PNG the choice is not shown: they are always saved as shown.

**What you see and what you save.** A linear file holds the light as measured:
right for further processing, but almost black in ordinary viewers. So that the
screen does not mislead:

- **View: As saved** (the default in Panorama; Star stacking always shows it) shows what the file
  will hold. A linear file is shown brightened for the screen only; the file
  stays linear.
- A line under the picture says what the file will hold: the stretched picture
  or the linear data.
- The other **View** entries (Siril's display modes) change only the screen. An
  orange **view only** note stays next to them as long as one is chosen.
- When the file will hold linear data, what would not be in it is greyed:
  **5 · Stretch** in Panorama, **High dynamic range**, **Tone** and **Color space** in Star stacking.
  Post-processing shows an orange line instead, because its preview shows the
  finished look.
- To save the picture as you see it, choose **Stretched (for viewing)**.

**Colour profile and camera data.** TIFF, PNG and JPEG files carry a colour
profile (ICC), so editors and viewers such as darktable, GIMP or Lightroom show
them with the right colours. A picture keeps the colour space of what it was
made from: an Adobe RGB stack stays Adobe RGB (see 8), a phone photo in
Display P3 stays Display P3. RAW photos and photos without a profile give sRGB,
linear data from FITS or XISF photos linear sRGB (sRGB once stretched); a
panorama of photos with different profiles is sRGB. Pictures also carry the
camera data (EXIF) of the reference photo: camera, lens, exposure time,
aperture, ISO, focal length, date and time; the panorama is marked as upright
and as made by PanoStitch. Post-processing keeps the colour space and the
camera data of the file it opened. Stacks carry the profile only. FITS and
XISF keep their own astronomy keywords.

Untick **Camera data (EXIF)** above the Save button (Panorama and
Post-processing) to save without it. The **GPS position** the camera or phone
recorded goes along only when its own box is ticked, so a shared picture does
not give the place away. Both choices are remembered.

---

## 14. Troubleshooting

| Problem | What to try |
|---|---|
| **No window appears** | On Windows a message says why; on Linux and macOS start the program from a terminal and read the error there. The window needs OpenGL 2.0 or newer: update the graphics driver (on old PCs, the one from the maker of the graphics chip). |
| **The program closed unexpectedly** | At the next start the status line says so. The details are in `crash.log` in the settings folder (Linux `~/.config/panostitch`, Windows `%APPDATA%\panostitch`, macOS `~/Library/Application Support/panostitch`); please attach it when you report the problem. |
| **Controls cut off at the side** | Drag the edge between a side panel and the image wider. |
| **"Busy – wait…"** | A step is still running; wait for the status line to change. |
| **An image is skipped while loading** | The status line names the file and the reason. For RAW, try another converter in **RAW via**. For `.fz` FITS, decompress the file first. |
| **Panorama is mostly black** | Photos: click **Auto exposure** or raise **Exposure (EV)** (night shots often need +1.5 to +4), or edit the photos in RawTherapee (their `.pp3` files are then used). FITS and other linear data: click **Auto stretch**. |
| **FITS images look black or white after loading** | The automatic stretch on loading is based on all FITS images; one very over- or underexposed frame can throw it off. Remove such frames, then click **Auto stretch** (or **Reset stretch** and set it by hand). |
| **FITS images look green** | Raw colour-camera frames are not white-balanced. Stack and colour-calibrate them first, or correct the colour of the result in astronomy software. |
| **Few yellow keypoints** | Lower the **Corner threshold**; raise **Max keypoints**; raise **Detection size**. |
| **Keypoints mostly on grass, sky or noise** | Raise **Denoise** to 2–3. |
| **Images marked UNLINKED** | Look at them: do they really overlap another image? Photos taken by hand (a phone): choose the **handheld / phone / indoors** preset and **Match** again. Raise **Ratio test** (0.85–0.9) and **Max distance** (0.4), lower **Min. inliers**, raise **Denoise**, then **Match** again. If it still fails, switch on **show unlinked images** and place them with **Ctrl+drag**. |
| **A hole at the zenith, or sky-only frames UNLINKED** | Use the RAW files (their focal length and capture time are needed), keep **all pairs**, and **Match** again: sky-only frames are then matched by their stars. Each sky frame needs a few dozen stars and a good overlap with its neighbours. |
| **Rows looking down (or the nadir) UNLINKED** | Ground shot from close by shifts with the smallest movement of the camera (parallax), and grass at night is dark and mostly noise. Photos left out are tried once more by themselves, with the weak details of the dark parts. If some still stay out: shoot the ground rows from a panoramic head that turns around the lens, or patch the nadir later. |
| **Clouds, water, or other moving things** | They change between shots, so they cannot be matched reliably (frames showing only clouds usually stay unlinked). Shoot such parts quickly one after another, or place them by hand. |
| **A wrong pair is used** (lines in all directions, images in the wrong place) | Select it in the **Pair** menu and click **Discard pair**. With **refine** on, most such pairs are rejected automatically. |
| **Ghosting (doubled objects)** | Keep **refine** on and use **Blend → smart** (default). Remaining problems come from things that changed between shots (e.g. a torch switched on in only one photo), or from **parallax**: close objects shift against the background when the camera is not rotated around its lens (the "nodal point"). |
| **Visible brightness steps** | **◌ Vignetting** (bands in a clear sky), or **Even out**, then fine-tune per image with **Brightness (sel.)**. Patches of different colour: **Even out** (it evens the colour too). |
| **A seam where one photo is brighter on one side** | **◌ Vignetting** with **Gradients per photo** on: the sky brightened during the shooting (town lights, dawn, moon), or a flare. |
| **Horizon curved** | Adjust **Pitch** (and **Roll** if tilted). |
| **Strongly stretched top or bottom** | Use the **spherical** projection; the status line suggests it when the panorama reaches far up or down. |
| **Panorama squeezed or stretched** | Adjust **Focal (× auto)**. |
| **Huge, distorted panorama** | A wrong pair (check the pairs), or use **spherical** / **cylindrical** instead of rectilinear. |
| **Slow or out of memory** | Turn on **half size** before loading; lower **Preview size**. Full-resolution images need roughly 12 bytes per pixel each, about 300 MB for a 24 MP image (75 MB at half size). With many images, *all pairs* matching takes longer; *grid* is faster when you know the layout. When saving needs more memory than is free, the message says which **Output size** fits. |
| **Auto crop keeps only a thin strip** | The panorama is bent. Straighten it with **Pitch** and **Roll** (and choose a suitable projection) first, then **Auto crop** again. |
| **A project opens without some images** | The status line lists the missing files. They were moved or renamed, and not together with the project file. Put them back, or add them again and match. |
| **Undo does nothing** | Undo works on settled changes; wait a moment after the last change. While a step runs (*Busy*), undo waits. |
| **Everything is slow** | Turn on **half size** before loading (RAW and colour-camera FITS); lower **Preview size**. In the stacking tab, **Half size** under RAW conversion. |

---

## 15. Use without the window

`panocli` (`panocli.exe`) does what the tabs do, without a window: on a
server, over SSH, in a script, or for a batch of panoramas at night. It runs
the window's own code, so the results are the same, and it never changes the
window's settings. `panocli --help` lists the commands, `panocli COMMAND
--help` the options of one. Progress goes to the terminal (`--quiet` for
none); the exit code is 0 when the file was written, 1 with an error message
otherwise.

| Command | Does what |
|---|---|
| `panocli pano IMAGES…` | A panorama, as the Panorama tab (images, a folder, or a `.ppr`). |
| `panocli stack LIGHTS…` | Star stacking, as the Star stacking tab (also `panostack`). |
| `panocli combine STACKS…` | Mono stacks of several filters combined into colour (Post-processing, Combine channels). |
| `panocli finish IMAGE` | Post-processing: a saved preset, stretch, light, colour, size. |
| `panocli timelapse FRAMES…` | A timelapse video (MP4, WebM, GIF) or numbered images. |
| `panocli run PROJECT` | A saved project made as in the window (`.ppr`, `.stackproj`, `.tlproj`). |

**Panoramas:**

```
panocli pano shots/ -o pano.tif                          # all images of a folder
panocli pano *.NEF --preset astro --projection spherical --auto-horizon \
        --vignetting --crop -o milky_way.tif
panocli pano shots/ --size 50 --save-project pano.ppr -o small.jpg
panocli run pano.ppr -o pano.tif                     # a project set up in the window
```

`--preset` day, handheld, astro, deep-sky, macro or scan; `--projection` any of the
[Projections](#6-projections) (e.g. `cylindrical`, `fisheye`, `little_planet`);
`--blend` smart, feather, seam or average; `--yaw`, `--pitch`, `--roll` in
degrees; `--auto-horizon`; `--no-even-out` (keep each photo's brightness and colour as shot); `--vignetting` (with gradients per photo,
`--no-gradients` without), or `--corners EV` by hand; `--crop` (auto crop);
`--fill` (fill empty areas); `--size PCT`; `--no-solve` (no plate solving). `--pairs` prints each pair of images: its matched points, inliers, and whether it was accepted or why not.
A project keeps its matches and settings (an option given changes only that setting); `--rematch` matches again. The photos' camera data (EXIF) goes into the panorama: `--no-exif` leaves it out, `--gps` keeps the GPS position too (`finish` takes the same two options; the window's check boxes do not count here).

`--pre-ev EV`, `--pre-temperature X` (−100…100, or kelvin: `5500K`) and `--pre-tint X` pre-edit every
photo before stitching (see [Pre-edit photos](#41-images)); a project's groups keep their own. `--ignore-orientation`: as **Ignore EXIF orientation** (a project keeps its own choice). `--pre-hot-pixels` takes out the hot pixels, `--remove-trails` finds satellite and aircraft trails and paints them over; the output size is noted when it enlarges parts of the panorama.

**Star stacking:**

```
panocli stack --preset milky-way --darks darks/ -o night.tif lights/
panocli stack --mode trails --fade in --fill-gaps --auto-sky -o trails.jpg lights/
panocli stack --preset narrowband --darks darks/ --flats flats/ -o m16.fits lights/
panocli stack --preview lights/                          # quick check, nothing saved
```

All the tab's settings have an option: the presets (`milky-way`, `trails`,
`deep-sky`, `narrowband`), calibration frames, the sky region (`--horizon`,
`--auto-sky`, `--all-sky`), rejection, normalisation, background extraction
(`--bgx`, `--bg-model rbf`, `--bg-strength`), colour calibration, the stretch,
and for filters: `--filter 1=Ha` (a filter wheel that writes only its
position), `--palette SHO`, `--strength SII=2`, `--green`, `--magenta`,
`--cal OIII:flats=Ha` (a filter's calibration from another), `--plain` (the
stacks only, no colour image). `--ignore-orientation` stacks the frames as the sensor recorded them. Options given with `--preset` change the preset, in any order (`--preset milky-way --mode accumulation` accumulates). The frame report and the process log are
printed at the end. `panostack` is the same command (`panostack OPTIONS
LIGHTS…`).

**Combining, post-processing, timelapses:**

```
panocli combine m16_Ha.fits m16_OIII.fits m16_SII.fits --palette SHO --green 0.6 -o m16.fits
panocli combine red.fits=R green.fits=G blue.fits=B --stretch auto -o rgb.tif
panocli finish pano.tif --preset "My night look" --long-edge 2048 -o forum.jpg
panocli finish stack.fits --stretch auto --bgx --colorcal --saturation 1.2 --mix blue=0,20,-30 -o out.tif
panocli timelapse frames/ --fps 25 --resolution 4k --deflicker strong --zoom 10 -o night.mp4
```

A stack's filter comes from its FILTER keyword or name, or is given after `=`.
`--preset` uses a preset saved in the Post-processing tab; `--look FILE`
reads a preset file. The timelapse's format follows the output name (`.mp4`,
`.webm`, `.gif`, else numbered images); MP4 and WebM need ffmpeg.

More `finish` options: `--texture`, `--clarity` and `--dehaze` (−1 … 1), `--temperature` (−100 … 100, or kelvin such as `3200K`) and `--tint` (−100 … 100), `--mix COLOUR=HUE,SATURATION,BRIGHTNESS` (the colour mixer, −100 … 100 each; `red`, `orange`, `yellow`, `green`, `aqua`, `blue`, `purple` or `magenta`; repeat it for more colours), `--sharpen` (0 … 5) with `--sharpen-radius`, `--bg-rbf` (the RBF model for `--bgx`), and `--fisheye` for fisheye mode: without a value the image circle is found in the image, or give it as `CX,CY,R` (fractions of the width); `--fisheye-black` makes the outside black. For stacking, `--bg-fisheye` measures the background inside the image circle only.

**Camera move and cut ends of a timelapse:** `--zoom` and `--pan` are in percent, as in the tab (`--zoom 10`; a value up to 0.5 is read as a fraction, so `0.1` is 10 % too). `--skip-first N` and `--skip-last N` leave out the first and last N frames.

**Cleaning a timelapse with its neighbouring frames** (in the Timelapse tab: **Clean-up**, chapter 10): `--hot-pixels` takes out hot pixels (bright dots at the same place in every frame); `--remove-trails` takes the trails of planes, satellites and meteors out of the sky; `--sky-frames N` averages the sky over N frames aligned on the stars (3, 5, 7 or 9: less star flicker and sky noise), `--foreground-frames N` the foreground over N frames (less noise). `--sky-mask FILE` gives the sky for these (white = sky, black = foreground, grey = a mix; any size); without it the sky is found by itself.

**Less memory:** a server, a shared PC or a container may give the program
less memory than the machine has. Container limits (Linux cgroups) are
followed by themselves; `PANOSTITCH_MAX_MEMORY=6` keeps the program to 6 GB
on any system (in the window too). Images are then loaded fewer at a time,
and a file too large to save says which output size fits.

**Stitching from your own Rust program:** add PanoStitch as a dependency
(`panostitch = { path = "…/PanoStitch" }` in your `Cargo.toml`), then:

```rust
use panostitch::io;
use panostitch::stitcher::{self, Projection, StitchParams};

fn main() -> Result<(), String> {
    let paths = vec!["a.NEF".to_string(), "b.NEF".into(), "c.NEF".into()];
    let p = StitchParams { projection: Projection::Spherical, ..Default::default() };
    let pano = stitcher::stitch_files(&paths, &p, true, &mut |m| println!("{m}"))?;
    io::save_panorama("pano.tif", &pano)
}
```

`examples/scripted.rs` is a complete example
(`cargo run --release --example scripted -- a.NEF b.NEF c.NEF`).
`stitch_files(paths, params, raw_half, log)` loads and stitches;
`stitch(images, params, log)` stitches images already in memory.
The fields of `StitchParams`, with their defaults:

| Field | Default | Meaning |
|---|---|---|
| `layout` | Layout::All | which pairs to match: `All`, `Sequential`, `Grid` |
| `cols`, `snake` | 0 (all images), `false` | grid layout |
| `refine` | `true` | global refinement |
| `feature_scale` | `0.5` | detection scale |
| `nkeypoints` | `5000` |  |
| `denoise` | `1.5` |  |
| `ratio` | `0.8` |  |
| `max_distance` | `0.35` |  |
| `model` | `Model::Homography` | `Homography`, `Affine`, `Similarity`, `Translation` |
| `ransac_thresh` | `5.0` |  |
| `min_inliers` | `20` |  |
| `projection` | `Projection::Cylindrical` | any of [Projections](#6-projections), e.g. `Fisheye`, `LittlePlanet`, `Mollweide` |
| `blend` | `Blend::Smart` | `Smart`, `Feather`, `Seam`, `Average` |
| `sharpness` | `3.0` | feather mode: higher = narrower transitions |

**FITS mosaic with a stretched TIFF and a linear FITS result:**

```rust
use panostitch::stitcher::{Model, Projection, StitchParams};

let p = StitchParams { model: Model::Similarity, refine: false,
                       projection: Projection::Rectilinear, denoise: 0.75, ..Default::default() };
let mosaic = stitcher::stitch_files(&tiles, &p, false, &mut |_| {})?;
io::save_panorama("mosaic.fits", &mosaic)?;                          // linear
let (black, mid, white) = stitcher::auto_stretch(&mosaic, 0.25, 2.8);
io::save_panorama("mosaic.tif", &stitcher::hist_stretch(&mosaic, black, mid, white))?;
```

Star stacking from code: fill a `stacker::StackConfig` (start from
`StackConfig::default()`) and call `stacker::stack(&config, false, &progress, None)`.

---

## 16. Files

| File | Purpose |
|---|---|
| `panostitch` (`panostitch.exe`, `PanoStitch.app`) | The program (the window). |
| `panocli` (`panocli.exe`) | Everything from the command line, without a window (`panocli --help`). |
| `panostack` (`panostack.exe`) | Star stacking from the command line (`panostack --help`, the same as `panocli stack`). |
| `*.ppr`, `*.stackproj`, `*.tlproj` | Your project files (wherever you save them). |
| `ui.toml` in the settings folder | The appearance switches (see [Starting the program](#12-starting-the-program)). |
| `remembered/`, `recent_projects.txt`, `last_folder.txt` in the settings folder | The settings kept for the next session, the recent projects, the folder file dialogs start in. Delete them to start afresh. |
| `docs/manual_en.md` | This manual (English). |
| `docs/manual_cs.md`, `docs/manual_de.md`, `docs/manual_es.md`, `docs/manual_fr.md`, `docs/manual_pl.md` | The manual in Czech, German, Spanish, French and Polish. |

Source code (to build the program yourself):

| Path | Contents |
|---|---|
| `Cargo.toml` | The project and the libraries it uses. |
| `src/image.rs`, `src/io/` | Images; loading and saving (JPEG, PNG, TIFF, BMP, RAW, FITS, XISF). |
| `src/stitcher/` | Stitching: features, matching, placement, refinement, projections, blending. |
| `src/stacker/` | Star stacking. |
| `src/finish.rs` | Post-processing: geometry, stretches (MTF, arcsinh, GHS), white balance, light, curves, colour, detail. |
| `src/gui/` | The window: the four tabs, the file dialogs, the built-in manual and the window's texts in six languages (`i18n_*.rs`). |
| `src/cli.rs` | The command line (`panocli`). |
| `src/bin/` | The programs: `panostitch` (the window), `panocli` and `panostack`. |
| `tests/` | Tests: stacking on synthetic night scenes, stitching, post-processing, file formats, the tabs of the window (also clicked as a user would), the command line. Run them with `cargo test --release`. |
| `examples/scripted.rs` | Using the stitcher from your own Rust code. |

---

## 17. Frequently asked questions

**Is it free? Does it send my photos anywhere?**
It is free and open source (GNU GPL 3 or later): no account, no ads, no subscription. It never connects to the internet; your photos stay on your computer.

**Windows or macOS warns me when I start it.**
The downloads are not signed yet (signing certificates cost money). The warning is about the missing signature, not about anything found in the program. How to start it anyway: [Starting the program](#12-starting-the-program).

**Where is the Star stacking tab (or plate solving, FITS)?**
In **☀ Day** mode the tools for the night sky are hidden. Click **★ Night** at the top right. Hiding changes no setting.

**My result looks black, grey or flat.**
Night photos and astronomy frames are *linear*: the light as measured, which looks dark until it is stretched. Click **Auto stretch** (in the Panorama tab also **Auto exposure**). A file saved as **Linear (for processing)** (FITS, XISF, TIFF) looks dark in ordinary viewers; that is normal, it is meant for further processing. For a picture to look at, save **Stretched (for viewing)**, or JPEG / PNG. **View** → **As saved** shows what the file will hold; see [Saving](#13-saving).

**Some photos stay UNLINKED.**
Check that each really overlaps a neighbour (by a third or more). Photos taken by hand or with a phone: choose the **handheld / phone / indoors** preset and **Match** again. Frames with only sky need the RAW files and **all pairs**: they are then matched by their stars. Ground close to the camera shifts between shots (parallax) and may not match at all. More in [Troubleshooting](#14-troubleshooting); as a last resort, switch on **show unlinked images** and place them with **Ctrl+drag**.

**My stack shows little coloured streaks or dots.**
Hot pixels of the sensor: aligning the frames on the stars smears each one into a short red, green or blue dash. Best: take dark frames (the same exposure, ISO and temperature, with the lens cap on) and add them. Without darks, **Take out hot pixels** (Star stacking, under the light frames) takes them out.

**It is slow, or runs out of memory.**
Turn on **half size** (Panorama: **Advanced** in the left column; Star stacking: **Half size**) before loading: 4× faster, a quarter of the memory. In the Panorama tab RAW files are read again at full size for saving. When saving needs more memory than is free, the message says which **Output size** fits.

**My camera's RAW files are not read, or come out turned.**
Try another converter in **RAW via**; for a camera the built-in decoder does not know, install LibRaw and choose **libraw**. Photos turned the wrong way (shot straight up, mixed orientation tags): **Ignore EXIF orientation**. See [RAW files](#11-raw-files).

**Which format should I save?**
To share or print: JPEG (small) or 16-bit TIFF (best quality). To go on processing in the Post-processing tab, Siril or PixInsight: FITS or XISF, **Linear (for processing)**. See [Saving](#13-saving).

**Can I use it without the window?**
Yes: `panocli` does what the tabs do from a terminal (`panocli --help`), and `panocli run` runs a project saved in the window again, e.g. on other photos. See [Use without the window](#15-use-without-the-window).

**Something does not work, or you have an idea?**
Report it on the [issue board](https://github.com/AstroGibbon363/panostitch/issues): what you did, what happened, the PanoStitch version and your system. Screenshots help; if the program closed, attach `crash.log` (see [Troubleshooting](#14-troubleshooting)). A free GitHub account is needed.
