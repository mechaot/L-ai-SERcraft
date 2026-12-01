# Manual: multi-layer SVG from Inkscape

L-ai-SERcraft gives every layer of an SVG its own laser settings: speed, passes, power, laser mode, hatch fill
and colour filter. This page shows the workflow with a small example: a circle that is **cut** out and a
black box in its middle that is **engraved** (filled).

Example file: [`manual/layers-example.svg`](manual/layers-example.svg) (100 × 100 mm). Screenshots: Inkscape
1.4 and L-ai-SERcraft.

Photos and other bitmaps (JPG, PNG, BMP, GIF) are described further down:
[Raster images in the Parameters dock](#manual-raster-images-in-the-parameters-dock). Several files in one job
(for example a photo and a cut outline) are described further down:
[Several files in one job](#manual-several-files-in-one-job). A ruler mat to engrave onto the base board is at
the end: [Ruler mat for the base board](#manual-ruler-mat-for-the-base-board).

## How layers are read

* Every **top-level layer** of the SVG becomes one row in the *Layer* list of the *Parameters* dock. The
  row shows the Inkscape layer name and the number of shapes, e.g. `Cut (1)`. Click a row to edit its settings,
  tick its box to enable it.
* Sublayers belong to their top-level layer and share its settings.
* Objects outside any layer are collected in the pseudo-layer `(ungrouped)`, which starts at the top of the list.
* The list order is the **G-code order**: the first row is converted first. Move a row with its up and down
  buttons; the order is remembered per file. A new SVG starts in **file order**. In the Inkscape *Layers and
  Objects* panel the file order runs from the **bottom** row to the **top** row, so the panel shows it
  reversed. The setting *SVG layers in Inkscape order* (Settings, Vector import) makes a new SVG start in the
  panel order instead.
* Put the cut layer last so that it is cut after the engraving. Otherwise the part may shift or fall out before
  it is engraved.
* The file list has up and down buttons too: they change the order of the loaded files in the program. The
  reload button reads a file again (layer settings follow by id, then by name; the layer order stays). A `*`
  in the row says the file changed on disk. Reordering and reloading are off while a job runs.
* Hidden or locked Inkscape layers **are still converted**. To skip a layer, untick *Enabled* in L-ai-SERcraft.
* Text is burned as the outline of its letters, set in the fonts installed on this computer. A missing font is
  replaced by a similar one (generic `sans-serif`, `serif` and `monospace` map to e.g. DejaVu or Liberation).
  The whole text takes the colour and style of its `<text>` element; differently coloured parts (`<tspan>`)
  are not kept apart. For the exact letter shapes on every computer, use *Path ▸ Object to Path* in Inkscape.
  Embedded bitmaps are ignored.
* Save as **Inkscape SVG**. *Plain SVG* removes the layer names, so the layers then show up under their ids
  (`layer1`, `layer2`, …).

## 1. Document

*File ▸ Document Properties* (`Ctrl+Shift+D`): set the units to **mm** and the size to the work area you need,
here 100 × 100 mm. Keep *Scale* at 1.0 so that one user unit is 1 mm.

![Document Properties: format Custom, 100 × 100 mm, scale 1.0](manual/img/inkscape-document-properties.png)

## 2. Layers

1. Open *Layer ▸ Layers and Objects* (`Ctrl+Shift+L`).
2. Rename the default layer to `Cut`: double-click its name in the panel.
3. *Layer ▸ Add Layer* (`Ctrl+Shift+N`): enter the name `Fill`, choose position **Below current** and click *Add*.

![Add Layer dialog: layer name and position](manual/img/inkscape-add-layer.png)

Result: `Cut` is above `Fill` in the panel, so `Fill` is engraved first and `Cut` runs last. To change the
order later, drag a layer in the panel or use *Layer ▸ Raise Layer* / *Lower Layer*.

## 3. Cut layer: circular outline

1. Click the `Cut` layer in the panel to make it the current layer.
2. Ellipse tool (`E`). Hold `Ctrl` and drag to draw a circle. For exact values, set `cx = 50`, `cy = 50`
   and `r = 45` in the XML editor (step 5). The X/Y/W/H toolbar includes the stroke width (90.3 mm here).
3. *Object ▸ Fill and Stroke* (`Ctrl+Shift+F`): set *Fill* to none (✕) and *Stroke paint* to a flat colour,
   here red `ff0000ff`. Use a thin stroke (0.1–0.3 mm). The laser follows the centre line, so the stroke width
   only affects the look in Inkscape.

![Circle selected: status bar shows "Circle in layer Cut"](manual/img/inkscape-layers-cut.png)

![Fill and Stroke: stroke paint flat red](manual/img/inkscape-stroke-paint.png)

## 4. Fill layer: blackened box

1. Click the `Fill` layer in the panel.
2. Rectangle tool (`R`). Draw a square and set X = 30, Y = 30, W = 40, H = 40 mm in the toolbar.
3. Fill: flat black, stroke: none.

The black fill only shows the intention in Inkscape. L-ai-SERcraft reads the **outline** of the shape and fills
it with hatch lines when *Fill closed shapes* is on for this layer (step 6). Hatch fill needs **closed**
shapes: rectangles, circles, ellipses, polygons, closed paths and text. Every letter is made of closed
outlines, so the holes of `o`, `8` or `%` stay empty.

![Box selected: status bar shows "Rectangle in layer Fill"](manual/img/inkscape-layers-fill.png)

## 5. Check and save

*Edit ▸ XML Editor* (`Ctrl+Shift+X`). Each layer must be a `<g … inkscape:label="…">` **directly** under
`<svg>`, with the shapes inside. `layer1` (Fill) comes before `layer2` (Cut).

![XML editor: two top-level layer groups](manual/img/inkscape-xml-editor.png)

Save with *File ▸ Save As…*, type **Inkscape SVG (\*.svg)**.

## 6. Configure in L-ai-SERcraft

Open the file with *File ▸ Open File* or the folder button next to *Filename*. SVGs load directly into the
*Parameters* dock on the right. Pick a layer in the *Layer* box. All other settings in the dock apply to
that layer only.

![Layer picker with the layers Fill and Cut](manual/img/app-layer-picker.png)

Example values. Speed and power depend on your laser and material, so test them on scrap first.

| setting | Fill | Cut |
|---|---|---|
| Speed ▸ Laser | 2000 mm/min | 300 mm/min |
| Speed ▸ Passes | 1 | 3 |
| Laser Options ▸ Laser Mode | M3 - Constant Power | M3 - Constant Power |
| Laser Options ▸ S-MAX | 300 (30 %) | 1000 (100 %) |
| Fill ▸ Fill closed shapes | on | off |
| Fill ▸ Line distance / Angle | 0.20 mm / 45° | – |
| Filter ▸ Color | All | All |

The preview draws the selected layer in red.

![Fill layer selected: hatch fill 0.2 mm at 45°, 30 % power](manual/img/app-fill-layer.png)

![Cut layer selected: 3 passes, 300 mm/min, 100 % power](manual/img/app-cut-layer.png)

How the settings behave:

* **The G-code regenerates** after every edit. No apply button is needed. Lines and *Estimated Time* in the
  status bar update with it.
* **Saved per file.** Settings are stored for each SVG file path and come back when the same file is opened
  again.
* **Enabled** off skips the layer. Example: engrave first, check the result, then enable `Cut` only.
* **Sync layer settings** copies the current layer's values, except *Enabled*, to all other layers.
* **Presets:** type a name (e.g. `Cut 3 mm plywood`) in *Preset name* and click the save button. Later, pick the
  preset in the *Preset* box for any layer. The database button opens the preset list (tab *Vector layers*).
* **Fill options:**
  * *Line distance* sets the hatch spacing: smaller is darker and slower.
  * *Cross hatch (+90°)* adds a second, perpendicular hatch.
  * *Fill per shape* finishes each shape before moving to the next. Turn it off to hatch row by row
    across the whole layer.
* **Colour filter:** keeps only the shapes of the layer whose stroke colour (or fill colour, when there is no
  stroke) is red, green, blue or black. When the layers already separate the jobs, leave it on *All*.

## Troubleshooting

| symptom | fix |
|---|---|
| only `(ungrouped)` in the Layer picker | the shapes are not in a layer: select them, *Layer ▸ Move Selection to Layer…* |
| layer names show as `layer1`, `layer2` | the file was saved as Plain SVG: save as Inkscape SVG |
| cut runs before the engraving | move the cut layer to the top of the Inkscape panel |
| no hatch lines | *Fill closed shapes* is off for that layer, or the path is not closed (join the end nodes with the Node tool, `N`) |
| text is missing | no font is installed (Linux: e.g. `fonts-dejavu-core`), or the text sits in `<defs>`: *Path ▸ Object to Path* before saving |
| letters look different than in Inkscape | the font is not installed on this computer: install it, or *Path ▸ Object to Path* before saving |
| a hidden Inkscape layer is burned | hidden layers are converted too: untick *Enabled* in the Parameters dock |

# Manual: raster images in the Parameters dock

A raster image (JPG, JPEG, BMP, PNG, GIF) opens with *File ▸ Open File* straight into the dock on the right, the
same place where SVG settings live, and is engraved **line to line**. The G-code is generated at once and
regenerates after every committed edit: Enter or leaving an input field, or releasing a histogram marker. The
preview follows, also after the target size changed.

## Profiles and recent jobs

A **profile** holds every value of the dock except position and size: Start, Stop, Gamma, direction, lines per
mm, engraving speed, laser mode, S-MIN and S-MAX.

* **Save:** type a name (e.g. `Slate photo`) in *Profile name* and click the save button, or press Enter. The same
  name overwrites. The saved profile becomes the selected one.
* **Load:** pick it in the *Profile* box. Its values replace the current ones, position and size stay, and the
  G-code regenerates. *(modified)* shows when the values differ from the selected profile; to go back to the
  saved values, pick *(none)* and then the profile again. *(none)* keeps the values.
* **Recent jobs:** every job start (*Run*, or *start from the beginning* in the resume question) saves the values
  of each raster image in the job. The last 10 job starts are kept, older ones drop out. *Load from a recent
  job…* lists them by start time and file name; picking one loads its values like a profile (no profile is
  selected afterwards). Resuming from a line or running from a position adds no entry.
* Power is stored in % of the machine's maximum S value (`$30`), so a profile also fits a machine with another
  `$30`.
* The database button opens the preset list. Its *Raster profiles* tab lists and deletes profiles, the *Recent
  raster jobs* tab shows the history. Profiles and history are in the same file as the layer presets
  (`LayerPresets.json` in the configuration folder).

## Brightness to power

The histogram shows how many pixels have each brightness (0 = black … 255 = white, bar height on a log scale).
The strip under it is the brightness scale. Two markers set the **map** from brightness to laser power: drag
them, or type the values into *Start* and *Stop*. The orange curve is the resulting power; the scale on the
right ends at the machine's maximum S value.

| rule | effect |
|---|---|
| *Start* gets **S-MAX**, *Stop* gets **S-MIN**, linear in between (with *Gamma* 1.00) | normal map, e.g. Start 16, Stop 210: darker pixels burn harder |
| *Start* is larger than *Stop* | **inverted** map, e.g. Start 210, Stop 16: brighter pixels burn harder. Allowed, no warning |
| brightness **outside** the range between both markers | power 0, **not burned**. The laser skips these parts with fast moves, which also shortens the job |
| *Start* = *Stop* | only exactly this brightness burns, with S-MAX |

Notes:

* Brightness is the grey value of the pixel (luma weights 0.299 / 0.587 / 0.114) laid over white, so transparent
  areas count as white.
* The default map is 0 … 254: pure white (255) never burns, even when S-MIN is above 0. The last used map is
  the start value for the next image.
* **Gamma** (0.10 … 10.00, default 1.00 = linear) bends the curve between *Start* and *Stop*, like the
  midtone slider of a levels tool: the position between the two markers (0 … 1) is raised to the power
  1 / gamma. Above 1, mid grays get less power and the result gets lighter; below 1 they get more power and the
  result gets darker. *Start* and *Stop* keep S-MAX and S-MIN. The curve in the histogram and the preview
  follow. Example with Start 0, Stop 254, S-MIN 0, S-MAX 1000, mid gray 127: gamma 1 gives S500, gamma 2 gives
  S293, gamma 0.5 gives S750. The last used gamma is the start value for the next image.
* Without hardware PWM (*Support Hardware PWM* off in the settings) the S-MIN, S-MAX and Gamma inputs are hidden
  and every pixel inside the range burns fully (on/off).

## Position and size

The first two rows are inputs, the third is calculated:

* **Lower left** X / Y in mm is the job offset. Changing it moves the image, the size stays.
* **Size** W / H is the width and height of the engraving in mm (0.01 to 10000).
* **Upper right** X / Y is lower left plus size. It is shown read-only and cannot be edited.

The lock symbol between *W* and *H* keeps the aspect ratio. It is **closed at every start of the program**. While
it is closed, committing a width recalculates the height and committing a height recalculates the width, both
with the ratio the target had before the edit (not necessarily the ratio of the image: the image is stretched to
the rectangle). Click the lock to open it: then width and height are independent. Switching the lock does not
change any value and does not regenerate the G-code. When the size is zero or invalid, the closed lock uses the
ratio of the image. Below the inputs the dock shows, read-only:

* the aspect ratio of the target and, in brackets, of the image,
* the size of the raster in pixels (width × height).

Width and height must be greater than 0. Otherwise a red message appears, no G-code is generated and *Run* does
nothing until the values are valid again.

## Line to line, speed and laser

* **Direction:** Horizontal, Vertical or Diagonal.
* **Quality:** lines per mm, 0.1 to 20 (50 with *Raster Hi-Res* in the settings). Higher quality makes a finer
  raster and a longer job. Very large targets are limited by the memory limit of the converter.
* **Engraving speed** in mm/min, **Laser Mode** (M3 constant, M4 dynamic power) and **S-MIN** / **S-MAX**.

All values are saved for each image file and come back when the same file is opened again. A new file starts with
the last used values.

## Classic import dialog

*Classic import dialog…* at the bottom hands the image to the original raster dialog, which also offers
dithering, vectorize and centerline. If you cancel that dialog the image returns to the file list (at the end of
the job). A result of the dialog is listed as a *G-code* file without parameters. Entries of `.lps` project files
always open in the classic dialog.

# Manual: several files in one job

*File ▸ Open File* replaces the whole job with one file. *File ▸ Append File* adds another file behind the ones that
are loaded, for example a photo and an SVG with the cut outline, or two SVGs. The program is the concatenation of
one **block** of G-code per file, in the order of the list.

## The file list

The top of the dock always shows a group *Files*, with one row per loaded file (*No file loaded* while it is
empty). The folder icon with the plus under the rows does the same as *File ▸ Append File*: it opens the file
chooser and adds the file behind the others. It is disabled while a job runs, like the menu entry.

Each row has:

* a short type tag (*SVG*, *IMG*, *G-code*) and the file name. Hover the name for the full path.
* *…* behind the name while the file is generated, a red *!* when it failed. Hover the mark for the reason.
* the **×** button removes the file from the job: its commands leave the program, the others stay as they are.
  It is disabled while a file is being generated.
* a click on a row selects the file. With more files than fit (six rows) the list scrolls.

The dock below the list is the editor of the **selected** file: the layers, presets, speed, power, fill and filter
of an SVG, or the histogram, position and size, line and laser settings of an image. Switch between the files and
tweak each one, for example place the photo and then choose its power so that it fits to the power of the SVG
layers. G-code files (*G-code* tag) have no parameters. Every edit regenerates **only the block of that file**,
the preview follows, and the other files are not touched. Their position in the program moves when a block in
front of them gets longer or shorter. Values are saved per file path, as before.

## Preview

With more than one file the preview draws the **selected** file in red: the selected layer of an SVG that has
several layers, otherwise the whole file. Disabled layers of all SVG files are hidden.

## Good to know

* One file is generated at a time. Edits made meanwhile are queued, and the selected file goes first.
* *Run* waits until every file is generated. A file with invalid values (an image with width 0, an SVG with all
  layers off) blocks *Run* until it is fixed.
* *Append File* with a G-code file adds it as a *G-code* row. A plain *Open File* of any file drops all rows.
* Programs from the *Generate* menu (cutting test, power vs speed, shake test) replace the job. They appear as
  one *(program)* row without parameters.
* An `.lps` project opens its SVG entries as editable rows, its raster entries through the classic dialog as
  *G-code* rows.

# Manual: ruler mat for the base board

A ruler grid engraved onto the base board of the laser makes it easy to place parts, like the cutting mat on a
dressmaker's desk. The numbers are **machine coordinates**: origin bottom-left, X to the right, Y up. A part
laid on the ringed crossing tagged *X150 Y250* sits where the G-code moves to `X150 Y250`.

File: [`manual/ruler-mat-400.svg`](manual/ruler-mat-400.svg) (400 × 400 mm). Generator:
[`manual/make_ruler_mat.py`](manual/make_ruler_mat.py).

![Ruler mat, 400 × 400 mm: mm rulers on all edges, 10 mm grid, coordinate tags, 45°, 30° and 60° lines, Ø50 center circle](manual/ruler-mat-400.svg)

## What is on it

| Element | Look | Labels |
| --- | --- | --- |
| ruler band, 10 mm wide, all four edges | mm ticks: 2 mm, 3.5 mm at every 5, 5 mm at every 10 | every 10 mm; side numbers read along the edge |
| grid, 10 mm, from 10 to 390 mm | solid | every 50 mm crossing is ringed; its *X… Y…* tag sits in the cell up-right of the ring |
| 45° lines through the grid crossings, every 100 mm | long dash (8 on, 3 off) | *45°* along the line |
| 30° and 60° lines through the center, both directions | dash-dot | *30°*, *60°* along the line, twice per side |
| center circle, Ø 50 mm | short dash | *Ø50*, cross at the center |

## Engrave it

* Open the SVG with *File ▸ Open File*. It has one colour (black) and engraves as lines, no fill.
* All lines and text lie inside 0 … 400 mm. Check with a frame run that the laser reaches the whole board; the
  outer border at 0 and 400 mm needs the full travel.
* The text is single-stroke (Hershey font from `crates/hershey`), so every letter is one thin
  line and not an outline.
* Dashes are real short lines, the importer ignores `stroke-dasharray`.
* About 44 m of burned line: roughly 45 minutes at 1000 mm/min plus travel.

## Quick version

File: [`manual/ruler-mat-400-reduced.svg`](manual/ruler-mat-400-reduced.svg). Only the 10 mm grid (10 … 390 mm),
the dashed 45° lines and the dashed Ø 50 center circle. It has no ruler band, border, text, rings, 30°/60° lines or
center cross. It lies at the same place as the full mat, so you can engrave the full mat over it later.

| Element | Look | Layer |
| --- | --- | --- |
| grid lines every 50 mm (50 … 350) | solid | `grid_50` |
| the other 10 mm grid lines | dashed (3 on, 2 off), a dash centered on every crossing | `grid_10` |
| 45° lines, every 100 mm | long dash (8 on, 3 off) | `diag_45` |
| center circle, Ø 50 mm | short dash | `center_circle` |

* About 23 m of burned line: roughly 25 minutes at 1000 mm/min plus the short hops between dashes.
* The lines run back and forth (serpentine), so beam-off travel is only the 2 mm gaps between dashes plus a few
  metres between lines. The full mat travels several hundred metres between its many small strokes.
* The layers are separate rows in the job list, so the solid 50 mm lines can get more power than the rest.

## Other sizes

`make_ruler_mat.py` writes the SVG (Python 3, stdlib only). The constants at the top set board size, band width,
text heights, dash patterns, the 45° spacing (`DIAG_SPACING`, 0 for the two main diagonals only) and the circle.
The script refuses to write when a line or text leaves the board or two labels overlap.

```sh
python3 -I docs/manual/make_ruler_mat.py            # writes docs/manual/ruler-mat-400.svg
python3 -I docs/manual/make_ruler_mat.py mat.svg    # other output file
python3 -I docs/manual/make_ruler_mat.py --reduced  # writes docs/manual/ruler-mat-400-reduced.svg
```
