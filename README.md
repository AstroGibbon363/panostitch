# PanoStitch

<p align="center">
  <b>Website: <a href="https://astrogibbon.github.io">astrogibbon.github.io</a></b><br>
  <a href="https://astrogibbon.github.io/#download">Download</a> ·
  <a href="https://astrogibbon.github.io/#guides">Step-by-step guides</a> ·
  <a href="https://astrogibbon.github.io/#showcase">Showcase</a> ·
  <a href="https://astrogibbon.github.io/#faq">FAQ</a><br>
  <a href="https://astrogibbon.github.io/cs/">Česky</a> ·
  <a href="https://astrogibbon.github.io/de/">Deutsch</a> ·
  <a href="https://astrogibbon.github.io/es/">Español</a> ·
  <a href="https://astrogibbon.github.io/fr/">Français</a> ·
  <a href="https://astrogibbon.github.io/pl/">Polski</a>
</p>

<p align="center">
  <img src="docs/images/konice-allsky.jpg" width="520" alt="All-sky night panorama in the tunnel view: the Milky Way in the middle, trees around the horizon and the meadow at the edge">
  <br>
  <em>All-sky panorama near Konice, Czech Republic: 120 frames (Nikon Z6 II, Tokina 11–20 mm),
  stitched with PanoStitch from the horizon up to the zenith, shown in the tunnel view.</em>
</p>

A desktop program for landscape and night-sky photography, in four tabs:

- **Panorama stitcher:** joins overlapping photos (JPEG, TIFF, PNG, camera RAW,
  FITS, XISF) into a panorama or mosaic, from day landscapes to Milky Way
  panoramas up to the zenith, with the sky frames plate solved on a star
  catalogue, a sky grid, and satellite and aircraft trails taken out.
- **Star stacking:** stacks star images (aligned stars or star trails) with
  calibration frames and the sky and the landscape handled apart; filters and
  narrowband from mono cameras are combined into colour.
- **Post-processing:** crop, stretch, white balance, curves, a colour mixer and noise
  for a panorama, a stack or any photo.
- **Timelapse:** a video from a series of frames, with deflicker and a gentle
  camera move: played before it is made, bad frames left out, satellites and
  hot pixels taken out.

**☀ Day / ★ Night** switches between the tools for daylight photos and the
full set for the night sky. Everything also runs from the command line,
without a window (`panocli`, see below).

## Screenshots

<table>
<tr>
<td width="50%"><img src="docs/images/screen-panorama.jpg" alt="The Panorama stitcher tab: an all-sky night panorama in the tunnel view, with the projection, compose and stretch controls"><br><sub><b>Panorama stitcher</b>: 120 frames of a night sky stitched up to the zenith, shown in the tunnel view.</sub></td>
<td width="50%"><img src="docs/images/screen-stacking.jpg" alt="The Star stacking tab: a stacked Milky Way, the input groups on the left and the post-processing on the right"><br><sub><b>Star stacking</b>: 11 Milky Way frames aligned on the stars, with background extraction and an automatic stretch.</sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/images/screen-post-processing.jpg" alt="The Post-processing tab: turn and crop, white balance and light sliders, the image and the save options"><br><sub><b>Post-processing</b>: turn and crop, white balance, light, curves, colour and noise, then save at the size you want.</sub></td>
<td width="50%"><img src="docs/images/screen-welcome.jpg" alt="The welcome window: language and the choice between day photos and the night sky"><br><sub><b>First start</b>: pick the language and ☀ Day photos or ★ Night sky; only the tools for what you shoot are shown.</sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/images/screen-timelapse.jpg" alt="The Timelapse tab: the video preview of an all-sky fisheye sequence, the strip of frames under it and the clean-up and output options"><br><sub><b>Timelapse</b>: 208 all-sky frames played before the video is made; the strip under the picture cuts off the ends and leaves frames out.</sub></td>
<td width="50%"></td>
</tr>
</table>

It is one small native program written in Rust, with no runtime to install.
The `main` branch holds the latest release; development happens on the
branch of the next version (e.g. `v0.6`). The first version, written in
Julia, is kept on the `julia` branch. Downloads for Linux,
Windows and macOS (Apple Silicon and Intel) are on the [Releases page](https://github.com/AstroGibbon363/panostitch/releases/latest); `CHANGELOG.md` lists what changed.

**First start on macOS:** `PanoStitch.app` is not signed by Apple, so macOS
refuses to open it the first time. Open *System Settings → Privacy & Security*
and click *Open Anyway* (on macOS 14 and older: right-click the app, *Open*),
or run `xattr -dr com.apple.quarantine` on the unzipped folder in Terminal.

**Menu entry on Linux:** the zip holds `panostitch.desktop` and its icon. In the
unzipped folder:

```
install -Dm755 panostitch ~/.local/bin/panostitch
install -Dm644 panostitch.png ~/.local/share/icons/hicolor/512x512/apps/panostitch.png
install -Dm644 panostitch.desktop ~/.local/share/applications/panostitch.desktop
```

(`~/.local/bin` must be in your `PATH`.)

## Running

```
panostitch [images or project files …]   # the window
panocli COMMAND [options]                # the same without a window (panocli --help)
```

**User manual:** [English](docs/manual_en.md) · [Česky](docs/manual_cs.md) ·
[Deutsch](docs/manual_de.md) · [Español](docs/manual_es.md) ·
[Français](docs/manual_fr.md) · [Polski](docs/manual_pl.md). The same manual is
inside the program (F1 opens the chapter of the tab you are in). The Timelapse tab
makes MP4 and WebM videos with ffmpeg if it is installed (optional; animated
GIF and numbered images work without it).

## Command line

`panocli` runs the tabs' own code without a window (a server, SSH, scripts,
batches), so the results match the window's. Each command lists its options
with `--help`; the exit code is 0 when the file was written.

| Command | Does what |
|---|---|
| `panocli pano IMAGES…` | Panorama (images, a folder, or a `.ppr`) |
| `panocli stack LIGHTS…` | Star stacking, calibration, filters and narrowband (also `panostack`) |
| `panocli combine STACKS…` | Mono stacks of several filters into one colour image |
| `panocli finish IMAGE` | Post-processing: a saved preset, stretch, light, colour, size |
| `panocli timelapse FRAMES…` | Timelapse video (MP4, WebM, GIF) or numbered images |
| `panocli run PROJECT` | A project saved in the window (`.ppr`, `.stackproj`, `.tlproj`) |

```
# Panoramas
panocli pano shots/ -o pano.tif
panocli pano phone/*.jpg --preset handheld --pairs -o cafe.jpg
panocli pano *.NEF --preset astro --projection spherical --auto-horizon \
        --vignetting --crop -o milky_way.tif
panocli run pano.ppr -o pano.tif

# Star stacking
panocli stack --preset milky-way --darks darks/ -o night.tif lights/
panocli stack --mode trails --fade in --fill-gaps --auto-sky -o trails.jpg lights/
panocli stack --preset narrowband --darks darks/ --flats flats/ -o m16.fits lights/

# Combining filters, post-processing, timelapses
panocli combine m16_Ha.fits m16_OIII.fits m16_SII.fits --palette SHO --green 0.6 -o m16.fits
panocli finish stack.fits --stretch auto --bgx --colorcal --long-edge 2048 -o forum.jpg
panocli timelapse frames/ --fps 25 --resolution 4k --deflicker strong --zoom 10 -o night.mp4
```

The whole list of options is in the manual, chapter 15
([English](docs/manual_en.md#15-use-without-the-window)). `PANOSTITCH_MAX_MEMORY=6`
keeps the program to 6 GB (container limits are followed by themselves).

## Building

Needs Rust (https://rustup.rs). On Linux also the usual X11/Wayland and OpenGL
development libraries (present on any desktop install).

```
cargo build --release      # target/release/panostitch, panocli and panostack
cargo test --release       # engine, post-processing, time-lapse, file formats, the window's tabs (headless, also clicked as a user would), the command line
```

Build on each target system (Windows, macOS, Linux); the result is a single
executable of about 15 MB that needs nothing else.

## Layout

| Path | Contents |
|---|---|
| `src/image.rs` | Float images, blur, resize, statistics |
| `src/io/` | Loading and saving: JPEG/PNG/TIFF/BMP, FITS, XISF, camera RAW |
| `src/stitcher/` | Features, matching, RANSAC, placement, bundle adjustment, projections, blending |
| `src/stacker/` | Calibration, star detection and alignment, combining, post-processing, the run |
| `src/finish.rs` | The Post-processing tab's engine: geometry, stretches (MTF, arcsinh, GHS), white balance, light, curves, colour, detail, sky and foreground looks |
| `src/mixer.rs` | The colour mixer: hue, saturation and brightness of eight colours |
| `src/timelapse.rs` | Time-lapse videos: shapes and sizes, camera move, deflicker, projects, GIF and numbered images, MP4 / WebM through ffmpeg |
| `src/gui/` | The window (egui): stitcher, stacking, post-processing and timelapse tabs, file dialogs, the built-in manual (`help.rs`), texts in six languages (`i18n.rs`, `i18n_*.rs`) |
| `src/cli.rs` | The command line (`panocli`): the tabs run without a window |
| `src/bin/` | `panostitch` (window), `panocli` and `panostack` (command line) |
| `tests/` | Tests: stacking on synthetic night scenes, stitching, post-processing, time-lapse videos, file formats, the window's tabs (also by real clicks), the command line, translations and the manuals' links |
| `examples/` | Using the library from your own Rust code |
| `docs/` | User manual in English, Czech, German, Spanish, French and Polish (Markdown) |

Camera RAW files are decoded by a built-in pure-Rust decoder (`rawler`).
LibRaw's `dcraw_emu`, RawTherapee, darktable or dcraw are used too if installed
(choose under "RAW via" / "RAW conversion"). File dialogs use zenity, kdialog
or yad on Linux, AppleScript on macOS and PowerShell on Windows; without them,
type paths into the path box.

## License

PanoStitch is free software under the GNU General Public License, version 3
or later (see `LICENSE`). The DejaVu fonts in `assets/fonts` have their own
free license (`assets/fonts/LICENSE-DejaVu.txt`). The star catalogue of the plate
solver (`assets/stars/stars.bin`: positions and magnitudes of the Hipparcos and
Tycho-2 stars to magnitude 8, ESA) is made from the star data of KStars
(GPL-2.0-or-later) by `tools/make_star_catalog.py`. The names on the sky grid
(`assets/stars/labels.tsv`, made by `tools/make_sky_labels.py`) come from
KStars' star names and from OpenNGC by Mattia Verga
(https://github.com/mattiaverga/OpenNGC, CC-BY-SA-4.0): the Messier objects
and other bright deep-sky objects, with their positions and sizes. The constellation lines, names and
borders (`assets/stars/constellations.tsv`, made by
`tools/make_constellations.py`) come from KStars (GPL-2.0-or-later), its
Western sky culture.
