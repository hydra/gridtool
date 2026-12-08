# 14 — Area Measurements

The user outlines a region of the image by clicking its corners. The enclosed area's
real-world size is calculated from the document's scale calibration (`SCALE-17`). An
outline may be convex or concave.

## Tool

**AREA-1 — Tool mode.** **Measure area** is a tool mode (`SHELL-8`):
- its button comes directly after the Measure distance button (`SHELL-5`)
- its icon is a polygon (`pentagon`, `SHELL-6`)
- its tooltip is "`Measure area`"
- its controls are in the tool controls row (`AREA-17`)

Clicking its button cancels whatever the previous tool was part-way through, as any
switch of tool mode does (`SHELL-10a`).

**AREA-2 — Placing points.** In Measure area mode, each primary click inside the document
places the next point of a new outline:
- The points placed so far are presentation state (`ARCH-5`), not an action.
- Clicks outside the document are ignored, unless they land on a placed point
  (`AREA-3`, `AREA-4`).
- A primary drag does nothing, unless it starts on one of the active object's points or
  resize handles, or inside its selection box (`OBJ-9`, `OBJ-15`, `OBJ-16`). In particular, it does not pan.
- The points are discarded when the user presses Escape, right-clicks the canvas or leaves
  Measure area mode (`SHELL-10a`, `SHELL-10d`).

**AREA-3 — Removing the last point.** At any time before the outline is finished:
- Pressing **Backspace** removes the most recently placed point (`SHELL-10b`).
- A primary click within 10 px of the most recently placed point removes it.

**AREA-4 — Finishing.** A primary click within 10 px of the **first** point finishes the
outline, once at least **3** points are placed:
1. One **Add area** action (`HIST-2`) is committed, with the placed points in order and the
   unit, line and fill the tool's controls show (`AREA-17`).
2. The placed points are cleared, ready for the next outline.
3. The new area becomes the active object (`OBJ-7a`), so that its controls (`AREA-16`) and its
   tree leaf are selected straight away.

Further rules:
- With fewer than 3 points, a click on the first point does nothing. With a single
  point, the first point is also the last, so a click on it removes it (`AREA-3`).
- When the first and the last point are both within 10 px of the click, the nearer one
  counts. On a tie, the last point counts.

**AREA-5 — Cursor.** While hovering over the canvas in Measure area mode, the cursor is:
- a pointing hand over the last point, or over the first point once the outline can be
  finished
- a crosshair elsewhere
- as `OBJ-17` says over the active object's selection box, points and resize handles

## Data

**AREA-6 — Area.** An area measurement consists of:
- **points**: 3 or more points in image coordinates (`DOC-3`), in order. The outline runs
  from each point to the next and from the last back to the first.
- **unit**: the length unit whose square the area is reported in (`SCALE-2`), for example
  centimetres for cm². It is independent of the calibration unit and of other objects.
- **line style**, **line colour** and **line opacity**, as for a drawn shape (`DRAW-8`):
  Thick, **cyan** (`#00FFFF`) and 100 % for a new area.
- **fill style**, **fill colour**, **fill spacing**, **fill unit**, **fill angle** and
  **fill opacity**, as for a drawn shape: Solid, no colour, 1 in the calibration's unit, 90
  and 25 % for a new area. A fill with no colour is drawn in the line colour (`DRAW-8`).

The tool's controls can give a new area other values (`AREA-17`).

The document holds an ordered list of areas, separate from the list of point-to-point
measurements (`MEAS-2`). New areas are added at the end, and the list is never sorted.
Deleting an area moves every later area up one place. Areas are numbered from 1 in list
order in the UI. Each area is an object with its own object id (`OBJ-1`).

**AREA-7 — Calculated area.** An area's size is derived, never stored, so it always
reflects the current calibration:
1. Get the scale `sx`, `sy` and the calibration unit from `SCALE-17`. If the scale is
   unavailable, the area is unavailable, for the same reason (`SCALE-18`).
2. Calculate the enclosed area in square image pixels with the shoelace formula:
   `A = |Σ (xᵢ·yᵢ₊₁ − xᵢ₊₁·yᵢ)| / 2`, over every edge including the last-to-first one.
   For an outline that crosses itself, oppositely wound parts cancel out.
3. Multiply by `sx · sy`. The result is in the calibration unit squared.
4. Convert to the area's unit squared:
   `value_in_target = value × (metresPer(source) / metresPer(target))²` (`MEAS-4`).

**AREA-7a — Calculated perimeter.** An area's perimeter is derived, never stored, in the same
way:
1. Get the scale as in `AREA-7`. If it is unavailable, the perimeter is unavailable, for the
   same reason.
2. Add up the real-world length of every edge of the outline, including the one from the last
   point back to the first, each measured as a measurement's distance is (`MEAS-3`). The result
   is in the calibration unit.
3. Convert it to the area's unit (`MEAS-4`).

**AREA-8 — Centre.** An area's centre is the centroid (centre of mass) of the enclosed
area. If the outline encloses no area, it is the centre of the bounding box (`OBJ-2`). The
centre is where the label is drawn (`AREA-9`), and where the view pans to when the area is
picked in the object tree while it is off screen (`OBJ-5`, `OBJ-5a`).

## Drawing

**AREA-9 — Areas on the canvas.** Areas are drawn in **every** tool mode, above the grids
and below the point-to-point measurements (`MEAS-8`):
- **Fill.** In its fill style, colour and opacity, drawn as a closed shape's fill is
  (`DRAW-11`). Concave outlines are split into triangles (ear clipping), so only the inside
  is filled. An outline that crosses itself may be only partly filled. Fill lines are laid
  out as in `DRAW-10`, so they need a calibrated scale.
- **Outline.** A closed line through the points, in its line style, colour and opacity
  (`DRAW-11`).
- **Point markers.** A filled circle with a 5 px radius at each point, in its line colour.
- **Label.** In its line colour, drawn in a 14 px proportional font, centred at the area's centre
  (`AREA-8`). The text is "`<n>: <area> <unit²>`", with the area formatted by `FMT-7` and
  the unit's area symbol (`cm²` or `m²`), or just "`<n>`" when the area is unavailable.

The active area also shows its selection box (`OBJ-8`).

**AREA-10 — The outline being placed.** In Measure area mode, with the line and fill the
tool's controls show (`AREA-17`):
- each placed point as a point marker, in the line colour
- a line through the placed points, in order, in the line style, colour and opacity
- while the pointer is over the canvas, a 2 px dashed line in the line colour (6 px dashes, 4 px gaps) from
  the last point to the pointer
- once the outline can be finished (`AREA-4`), a 9 px radius ring around the first point

While the pointer is over the first point and the outline can be finished, the dashed
line is replaced by a preview of the finished area: the closed outline and its fill, as in
`AREA-9`.

## Object tree

**AREA-11 — Tree leaves.** Each area is a leaf in the "`Area`" folder inside
"`Measurements`" (`OBJ-4`), labelled "`Area <n> (<area> <unit²>)`", with the area
formatted by `FMT-7`, or "`Area <n>`" when the area is unavailable.

## Areas table

**AREA-12 — Location and table.** The table is the Areas panel (`WORK-1`), showing the active
document.
- With no document open, the panel shows "`No document open`" in weak text.
- With a document that has no areas and no circles, it shows
  "`No areas yet. Use the Measure area or Measure circle tool to add one.`" in weak text.

The table scrolls vertically and horizontally, has striped rows, and has one header row
followed by one row per area in list order (`AREA-6`), then one row per circle in list order
(`CIRCLE-12`):

| Column header | Contents |
|---|---|
| "`#`" | The 1-based area number |
| "`Color`" | A colour swatch, 28 × 14 px, filled with the area's line colour, with the tooltip "`Choose the line colour of this area`" (`AREA-13`) |
| "`Kind`" | How the area was made: "`Points`" for an area outlined through placed points, "`Circle`" for a circle (`CIRCLE-12`) |
| "`Area`" | The calculated area (`AREA-7`), formatted by `FMT-7` and without a unit, or a weak "`—`" if unavailable. Hovering the "`—`" shows "`Scale: <reason>`" (`SCALE-18`) |
| "`Perimeter`" | The calculated perimeter (`AREA-7a`), in the length unit whose square the area is in (cm for cm², m for m²), formatted and shown as the area is |
| "`Units`" | A drop-down of area units, "`cm²`" and "`m²`", 50 px wide, with the tooltip "`Units of this area`" (`AREA-13`) |
| (blank) | A delete button with a trash-can icon (`delete`, `SHELL-6`) at the inline icon size, and the tooltip "`Delete area`" (`AREA-14`) |

While an area's points or resize handles are dragged (`OBJ-9`, `OBJ-15`), its row shows
the live area and perimeter.

The row of the active area or circle is selected, and clicking a row makes its object active
(`OBJ-6a`).

**AREA-13 — Changing an area's unit or line colour in the table.**
- Choosing a unit different from the row's current unit commits one **Set area unit**
  action for that row. The calibration unit and other objects are not affected.
- The colour swatch works as for measurements (`MEAS-15`). When the picker closes on a
  different colour, one **Set style** action is committed for that row.

**AREA-14 — Deleting.** Clicking the delete button commits one **Delete area** action for
that row.

## Editing

**AREA-15 — Editing an area.** An area is an object (`OBJ`), so:
- picking it in the object tree makes it the active object and, if none of it is on
  screen, pans the view to its centre and zooms out if it does not fit (`OBJ-5`,
  `OBJ-5a`, `AREA-8`)
- while active, it shows a selection box whose handles stretch every point (`OBJ-8`,
  `OBJ-9`, `OBJ-9b`), each of its points can be dragged (`OBJ-15`), and dragging inside its box moves it (`OBJ-16`)
- it can be duplicated and deleted with the object tool bar (`OBJ-12`, `OBJ-13`)
- it is saved and loaded with the document (`FILE-1`, `FILE-6a`)

## Tool controls

**AREA-16 — Controls of the active area.** While the active object is an area, the tool
controls row (`SHELL-2a`) shows, left to right, wrapping if the window is too narrow:
1. "`Area <n>`" in strong text, then a separator.
2. A drop-down of area units, with the tooltip "`Units of this area`". Picking a different one
   commits one **Set area unit** action.
3. A separator, then the line and fill controls of `DRAW-13`, which commit as `DRAW-14` says.

**AREA-17 — Controls of the Measure area tool.** With no active object, in Measure area mode,
the row shows:
1. "`New area`" in strong text, then a separator.
2. A drop-down of area units, with the tooltip "`Units of new areas`".
3. A separator, then the same line and fill controls as `AREA-16`.

They work as the Measure distance tool's do (`MEAS-17`). The area unit and the fill unit each
follow the calibration unit until the user picks one here.

## Acceptance criteria

- The next area gets the unit, line and fill chosen in the tool's controls.
- A new area has a Thick cyan line and a Solid fill at 25 % with no colour of its own, so it is
  drawn in cyan and follows any change to the line colour.

- Calculation (`AREA-7`):
  - With sx = 0.5 and sy = 0.25 cm/px, the 40 × 80 px rectangle from (10, 20) is 400 cm²,
    or 0.04 m².
  - The area is unavailable without a scale (reason: missing points).
- Perimeter (`AREA-7a`): with sx = 0.5 and sy = 0.25 cm/px, the 40 × 80 px rectangle from
  (10, 20) has a perimeter of 80 cm, or 0.8 m. It is unavailable without a scale.
  - The shoelace area is the same for either winding: a 4 × 3 rectangle is 12 px², and
    an L shape (a 20 × 20 square less a 10 × 10 corner) is 300 px².
  - 1.5 m² = 15 000 cm², and 20 000 cm² = 2 m².
- Centre (`AREA-8`): the 4 × 2 rectangle from (0, 0) and the triangle (0, 0), (6, 0),
  (0, 3) both have their centre at (2, 1). Three points on one line enclose no area.
- Fill: a rectangle splits into 2 triangles and the L shape into 4. In both windings,
  the triangles add up to the full area. A collinear extra point on an edge is handled,
  and three points on one line give no triangles.
- An area needs at least 3 points. A new area is cyan.
- Actions:
  - Adding appends in order, with ids distinct from measurement ids. Adding with a point
    outside the document is rejected.
  - Moving a point changes only that point. Resizing replaces every point and keeps the
    id, unit and colour.
  - These are rejected and leave the document unchanged: a point number that does not
    exist, a position outside the document, a resize with a different number of points,
    and any area action with an index that does not exist.
  - Setting the unit or colour changes only that area, not the calibration unit.
  - Duplicating copies every property with a new id, and the copy becomes the newest
    object. Deleting the middle of three areas leaves the first and third, in order.
  - Duplicate and delete are found for an area by its id. Duplicating an area activates
    the copy; adding one does not activate it.
  - Labels: "`Add area with 3 points`", "`Move area 1 point 3 to (1.0, 2.0)`",
    "`Resize area 2`", "`Set area 1 units to m`", "`Set area 1 line color to #00FFFF`",
    "`Delete area 3`", "`Duplicate area 1`".
- Tool (`AREA-2` – `AREA-4`):
  - Three clicks, then a click 5 px from the first point, commit exactly one Add area
    action with the three points in order, and clear the placed points.
  - With 2 points, clicking the first point does nothing.
  - Clicking the last point removes it. Backspace removes the last point, and does
    nothing with no points.
  - Clicks outside the document are ignored.
  - The nearer of the first and the last point is hit; a single point counts as the last.
- The area unit symbols `cm²` and `m²` exist in the UI font.
- In the tool bar, Measure area comes directly after Measure distance, and Grid
  directly after Measure area.
