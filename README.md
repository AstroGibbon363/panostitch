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
  panoramas up to the zenith.
- **Star stacking:** stacks star images (aligned stars or star trails) with
  calibration frames and the sky and the landscape handled apart.
- **Post-processing:** crop, stretch, white balance, curves, colour and noise
  for a panorama, a stack or any photo.
- **Timelapse:** a video from a series of frames, with deflicker and a gentle
  camera move.

**☀ Day / ★ Night** switches between the tools for daylight photos and the
full set for the night sky.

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
</table>

It is one small native program written in Rust, with no runtime to install.
The `main` branch holds the latest release; development happens on the
branch of the next version (e.g. `v0.5`). The first version, written in
Julia, is kept on the `julia` branch. Downloads for Linux
and Windows are on the [Releases page](https://github.com/AstroGibbon363/panostitch/releases/latest) (on macOS, build from source as below); `CHANGELOG.md` lists what changed.

## Running

```
panostitch [images or project files …]   # the window
panostack [options] LIGHT_FRAMES_OR_FOLDER # star stacking, no window (see --help)
```

**User manual:** [English](docs/manual_en.md) · [Česky](docs/manual_cs.md) ·
[Deutsch](docs/manual_de.md) · [Español](docs/manual_es.md) ·
[Français](docs/manual_fr.md) · [Polski](docs/manual_pl.md). The same manual is
inside the program (F1 opens the chapter of the tab you are in). The Timelapse tab
makes MP4 and WebM videos with ffmpeg if it is installed (optional; animated
GIF and numbered images work without it).

## Building

Needs Rust (https://rustup.rs). On Linux also the usual X11/Wayland and OpenGL
development libraries (present on any desktop install).

```
cargo build --release      # target/release/panostitch and panostack
cargo test --release       # engine, post-processing, time-lapse, file formats, and the window's tabs (headless)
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
| `src/timelapse.rs` | Time-lapse videos: shapes and sizes, camera move, deflicker, projects, GIF and numbered images, MP4 / WebM through ffmpeg |
| `src/gui/` | The window (egui): stitcher, stacking, post-processing and timelapse tabs, file dialogs, the built-in manual (`help.rs`), texts in six languages (`i18n.rs`, `i18n_*.rs`) |
| `src/bin/` | `panostitch` (window) and `panostack` (command line) |
| `tests/` | Tests: stacking on synthetic night scenes, stitching, post-processing, time-lapse videos, file formats, the window's tabs, translations and the manuals' links |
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
free license (`assets/fonts/LICENSE-DejaVu.txt`).
