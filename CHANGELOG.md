# Changelog

All notable changes to L-ai-SERcraft. Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
newest first.

## Unreleased

### Added

- Raster image profiles: save every value of an image except position and size (range, gamma, direction, lines per mm, speed, laser mode, S-MIN / S-MAX in % of max S) under a name and load it into any image. Each job start (Run, or start from the beginning) records the values of its raster images; the last 10 job starts can be loaded again from *Load from a recent job…*. The preset list has tabs for vector layers, raster profiles and recent raster jobs. Stored in `LayerPresets.json`.
- `docs/manual/ruler-mat-400-reduced.svg`: quick version of the ruler mat (10 mm grid, solid every 50 mm and dashed between, dashed 45° lines, Ø50 center circle; no rulers or text), drawn serpentine for little beam-off travel. Generator: `make_ruler_mat.py --reduced`.
- While a job runs (also paused) the computer stays awake: no screen saver, screen blanking, standby or hibernation, like a video player. Linux: XDG desktop portal (else `org.freedesktop.ScreenSaver`) plus a logind sleep lock; Windows: `SetThreadExecutionState`; macOS: IOKit power assertions. Released when the job ends or the app closes.

### Changed

- The *Files* group of the Parameters dock is always shown (*No file loaded* while the job is empty). A folder-plus button under the rows does the same as *File ▸ Append File* and is enabled like it.

### Removed

- The pass counter next to the job progress bar (Connection panel, "Perform multiple passes"; repeated the whole program). Passes are set per layer in the Parameters dock. The progress bar now ends under the file name box, so the run/stop button lines up with the folder button.

## 1.8.0 - 2026-12-01

### Added

- SVG layers are rows with up/down buttons; the order is the G-code order and is remembered per file. New setting "SVG layers in Inkscape order" (Settings, Vector import) makes a fresh SVG start with the last layer of the file first, like Inkscape's Layers panel.
- File list rows have up/down buttons: reorder the loaded files, the program follows (blocked while a job runs).
- File list rows have a reload button (SVG, image, G-code): SVG layer settings follow by id, then by name, and the layer order stays; an image keeps its top-left corner and width. A `*` marks a file that changed on disk.
- Status bar shows "Time Left" (projected minus elapsed) while a job runs.
- Raster image dock: *Gamma* input (0.10 to 10.00, default 1.00 = linear) bends the brightness to power curve between Start and Stop; above 1 mid grays burn lighter, below 1 darker. The histogram curve, the G-code and the preview follow; stored per file and as last used.

### Changed

- Job progress bar (Connection panel) shows the time left of the running job instead of the elapsed time; it is empty when no job runs.

### Fixed

- Job progress bar text is now black with a white halo, readable on the green bar.

## 1.7.1 - 2026-11-03

### Added

- `docs/manual/ruler-mat-400.svg`: 400 × 400 mm ruler mat to engrave onto the base board for part placement (mm rulers, 10 mm grid, X/Y tags every 50 mm, 45°/30°/60° lines, Ø50 center circle), with its generator `docs/manual/make_ruler_mat.py`. See the manual section *Ruler mat for the base board*.

## 1.7.0 - 2026-11-03

### Added

- SVG import converts `<text>` to glyph outline paths using the installed system fonts (no more Inkscape "Object to Path" needed); per-`<tspan>` colours are not kept (whole text uses the `<text>` element's style).

## 1.6.0 - 2026-10-29

### Added

- `packaging/install-linux.sh`: install with start menu / app overview entry (KDE, GNOME, LXDE, XFCE), from a source build or an AppImage. As root system-wide to `/usr` (works with `noexec` home directories), otherwise per user to `~/.local`; `--uninstall` removes it.

## 1.5.3 - 2026-10-28

### Removed

- *Tools > Install CH340 Driver* menu item (it only showed a hint; Linux kernels ship the ch341 driver).

## 1.5.2 - 2026-10-28

### Fixed

- Linux/Wayland: window title bar shows the app name (was a blank gray bar).

### Removed

- Help button of the connection-failed message box (opened lasergrbl.com).
- lasergrbl.com reference in the custom button description (all languages).
- Google Translate link in the legal disclaimer (and its text in all languages).
- Dev gallery demo link.

## 1.5.1 - 2026-10-28

### Changed

- Language selection moved from the main menu to a new *Language* tab in Settings; a changed language asks for a restart on *Save*.

## 1.5.0 - 2026-10-27

### Added
- Several files in one job: after *Append File* the Parameters dock lists every loaded file (SVG, image, G-code) in a
  *Files* group. A click on a row selects the file and shows its full editor (SVG: layers, presets, speed, power,
  fill, filter; image: histogram map, position and size, line and laser settings). An edit regenerates only that
  file's part of the G-code; the other files are not touched and the preview updates. Each row has a remove button.
  The preview draws the selected file in red when there are several. See the manual, "Several files in one job".
- Dev: `LASERGRBL_DEV_SEQ` knows `open=PATH` and `append=PATH`. `GrblFile::replace_block`, `remove_block`,
  `load_serial` and `raise_file_loaded` edit the program block by block.

### Changed
- Programs of the *Generate* menu replace the job and show up as one *(program)* row without parameters.
- The classic import dialog result of an image is listed as a *G-code* row. A cancelled dialog puts the image back at
  the end of the list.
- *Run* is also refused while an SVG has every layer disabled (it was silently deferred before).

## 1.4.0 - 2026-10-26

### Added
- Raster images (jpg, jpeg, bmp, png, gif) open straight into the Parameters dock instead of the modal import dialog.
  The dock engraves line to line and regenerates the G-code after every edit: brightness histogram with draggable
  start / stop markers (brightness → S-MAX / S-MIN, inverted maps allowed, brightness outside the range is not
  burned), lower-left corner and size in mm (upper right is calculated; an aspect lock between width and height,
  closed at every start; aspect ratios shown), direction, quality, engraving speed, laser mode and S-MIN / S-MAX.
  Values are remembered per file.
- Button "Classic import dialog…" in the image dock opens the old dialog (dithering, vectorize, centerline). `.lps`
  project entries still use the classic dialog.
- `LayerPresets.json` is created with the example preset on first start (also after a broken file is moved to `.bak`).

### Changed
- Crash dialog and issue detector point to https://github.com/mechaot/L-ai-SERcraft/issues instead of the LaserGRBL tracker.
- Longer and Ortur menus keep only the WiFi setup entry: the vendor links (support, YouTube, manuals, firmware) were LaserGRBL partner pages and are gone.
- "Help online" opens the manual in this repository. The info buttons still open the LaserGRBL documentation, see README.
- Parameters dock and image dock: the info buttons in Laser Options (links to lasergrbl.com) are gone; the laser mode combo uses the full width.
- Settings texts no longer say that LaserGRBL does something; other languages fall back to English for them.
- Dev: all tests now write only to temp folders (`lg_base::paths::isolate_for_tests`), never to `~/.config/L-ai-SERcraft`. `tools/check_test_isolation.py` runs every test alone with a scratch HOME/XDG and fails on any file left behind; CI runs it on Linux.
- Dev: test scratch files live in one folder per test process, `<temp>/lg-tests/<tag>-<pid>-<time>` (`lg_base::paths::test_dir`, `isolate_for_tests`), which is removed when the process exits; leftovers of killed runs and old `lg_*` folders are swept after one hour. `tools/check_test_isolation.py` also fails on anything a test leaves in its temp dir.

### Removed
- Unused texts of the removed donate, community, auto-update and Telegram features from all language files.

## 1.3.0 - 2026-10-26

### Changed
- Renamed from L-ai-SERctrl to L-ai-SERcraft: window title, UI texts in all languages, splash screen, docs, packages (binary `laisercraft`, app id `io.github.mechaot.laisercraft`, package files `L-ai-SERcraft-<version>-...`).
- Config folder is now `L-ai-SERcraft`; on first start an existing `L-ai-SERctrl` folder is copied over (else the old `LaserGRBL` folder, as before).

### Added
- GitHub Actions CI (`.github/workflows/ci.yml`): lint, tests, AppImage, Windows and macOS packages, source tarball; master builds go to the rolling `nightly` pre-release, `v*` tags make a release.
- User manual `docs/MANUAL.md`: multi-layer SVG from Inkscape (cut and fill layer) with screenshots.

Commits: c5bb65a, ada09a4

## 1.2.1 - 2026-10-25

### Changed
- Rebrand to **L-ai-SERctrl**: new name in window title, dialogs, logs and all 20 language files.
- Technical rename: binary `laiserctrl`, packages `L-ai-SERctrl-<version>-...`, desktop entry and AppStream id
  `io.github.mechaot.laiserctrl`.
- Config folder is now `L-ai-SERctrl`; an existing `LaserGRBL` config folder is copied over automatically once
  on first start (the old folder stays untouched).
- New original splash screen and app icon.
- New "License & Credits" dialog crediting LaserGRBL and its author Diego Settimi, with the GPL text.
- Parameters dock: group boxes span the full width.

### Removed
- Donate entry/button and the online-links section (Help online, FAQ, Facebook community) of the help menu.

### Legal
- GPLv3 fork notices: `LICENSE.md` names Andreas Pösch (L-ai-SERctrl) and Diego Settimi with the LaserGRBL
  contributors (LaserGRBL), carries the modification notice (GPLv3 section 5a) and states that the project is
  independent and not endorsed by LaserGRBL. The LaserGRBL license text is unchanged.
- New `NOTICE.md`: authors, LaserGRBL contributors and translators (README credits and git history), and
  third-party code and assets with their licenses (GRBL-Plotter, Potrace, Clipper, Cyotek dithering, Hershey
  fonts, Material Design Icons, ...).
- SPDX license and copyright headers in every Rust, Python and shell source file; `tools/check_headers.py`
  checks them in CI.
- Licenses of the Rust dependencies: `THIRD_PARTY_RUST.md` (generated by `tools/gen_third_party.py`) and
  `THIRD_PARTY_LICENSES.txt` in the release packages.
- Release packages contain `LICENSE.md`, `NOTICE.md`, `CHANGELOG.md` and `THIRD_PARTY_LICENSES.txt`; the
  complete source ships next to them as `L-ai-SERctrl-<version>-source.tar.gz` (GPLv3 section 6).
- "License & Credits" dialog: both copyright holders, the legal notice with the no-warranty statement, the
  independence statement, the third-party credits and the full NOTICE text.
- Authors in the package metadata, AppStream developer name and README updated.

### Fixed
- Flaky dock tests (process-wide firmware setting leaked between tests).

Commits: 5882687

## 1.2.0 - 2026-10-25

### Added
- Hatch fill for closed shapes per layer: line distance, angle, optional cross hatch.
- "Fill per shape" ordering option for hatch fill.
- Layer presets store the fill settings.

Commits: 1678e92, 141e886

## 1.1.3 - 2026-10-25

### Changed
- Named layer presets replace the material database: save the layer settings under a name, pick a preset,
  delete presets in the list. Stored as a JSON file in the config folder. The raster import dialog can pick a
  preset too.

Commits: 2b2bba1

## 1.1.2 - 2026-10-25

### Changed
- Parameters dock: Apply button removed, G-code regenerates automatically after each edit.

### Fixed
- Edits made during a running generation were lost.

Commits: 6457821

## 1.1.1 - 2026-10-20

### Added
- GitLab CI: clippy, tests, Linux AppImage, Windows and macOS packages.

### Removed
- Telemetry and the update check.

Commits: 0b005d9, c60bab4, 01ed282

## 1.1.0 - 2026-10-20

### Added
- Parameters dock replaces the modal SVG import dialog.
- Per-layer SVG settings: layer picker, enable, passes, speed, power, laser mode, colour filter, sync,
  per-file storage and preview highlight.

Commits: bb85589, e20c84e

## 1.0.0 - 2026-10-20

First release. The changelog starts here.

### Added
- **Rust port of LaserGRBL 7.14.1** by Diego Settimi and the LaserGRBL contributors (C#/WinForms, Windows
  only) to Rust/egui, running on Linux, Windows and macOS. G-code generation is checked against the original with golden tests.
- AppImage builder.
- Source and architecture documents.

Credit: L-ai-SERctrl is based on [LaserGRBL](https://github.com/arkypita/LaserGRBL) by Diego Settimi and
the LaserGRBL contributors.

Commits: 47cd1b3, 1bff3d3, f38b1fa
