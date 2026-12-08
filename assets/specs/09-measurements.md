# 09 — Distance Measurements

The user adds measurement lines to the document. Each line's real-world length is
calculated from the document's scale calibration (`SCALE-17`). In the UI these are
called **point-to-point** measurements, to tell them apart from area measurements
(`AREA`).

## Data

**MEAS-1 — Measurement.** A measurement consists of:
- **start point** and **end point**, in image coordinates (`DOC-3`)
- **unit**: the length unit its distance is reported in (`SCALE-2`)
- **line style**, **line colour** and **line opacity**, as for a drawn shape (`DRAW-8`):
  Thick, **blue** (`#0000FF`) and 100 % for a new measurement, unless the tool's controls say
  otherwise (`MEAS-17`)

Each measurement's unit is independent of the calibration unit and of every other
measurement's unit.

**MEAS-2 — List.** The document holds an ordered list of measurements. New measurements
are added at the end. The list is never sorted. Deleting a measurement moves every later
measurement up one place. Measurements are numbered from 1 in list order in the UI.

**MEAS-3 — Calculated distance.** A measurement's distance is derived, never stored, so
it always reflects the current calibration. It is calculated as follows:
1. Get the scale `sx`, `sy` and the calibration unit from `SCALE-17`. If the scale is
   unavailable, the distance is unavailable, for the same reason (`SCALE-18`).
2. Calculate `length = √((dx·sx)² + (dy·sy)²)`, where `(dx, dy)` = end − start in image
   pixels. The result is in the calibration unit.
3. Convert from the calibration unit to the measurement's unit (`MEAS-4`).

**MEAS-4 — Unit conversion.** `value_in_target = value × metresPer(source) /
metresPer(target)`, where `metresPer(cm) = 0.01` and `metresPer(m) = 1`.

## Tool

**MEAS-5 — Tool mode.** **Measure distance** is a tool mode (`SHELL-8`):
- its button comes directly after the Scale button (`SHELL-5`)
- its icon is a tape measure (`measuring_tape`, `SHELL-6`)
- its tooltip is "`Measure distance`"
- its controls are in the tool controls row (`MEAS-17`)

**MEAS-6 — Adding a measurement.** In Measure mode, a primary click inside the document
works like this:
1. **First click.** Sets a *pending start point*. This is presentation state
   (`ARCH-5`), not an action.
2. **Second click.** Sets the end point. One **Add measurement** action is committed,
   containing both points, with the unit and line the tool's controls show (`MEAS-17`). The
   pending start is then cleared, and the new measurement becomes the active object (`OBJ-7a`),
   so that its controls (`MEAS-16`) and its tree leaf are selected straight away.

Additional rules:
- A second click at exactly the pending start point is ignored, and the start stays
  pending.
- Clicks outside the document are ignored.
- The cursor is a crosshair while hovering over the canvas, except over the active
  object's selection box, points and resize handles (`OBJ-17`).
- The pending start is discarded when the user presses Escape, right-clicks the canvas or
  leaves Measure mode (`SHELL-10a`, `SHELL-10d`).
- A primary drag in Measure mode does nothing, unless it starts on one of the active
  object's points or resize handles, or inside its selection box (`OBJ-9`, `OBJ-15`, `OBJ-16`). In particular, it does not pan.

**MEAS-7 — Withdrawn.** Measurement endpoints used to be draggable directly in Measure
mode. Overlapping endpoints made it hard to grab the right one, so this was replaced by
object selection and bounding-box resizing (`OBJ-5` – `OBJ-11`). The active
measurement's endpoints can now be dragged again (`OBJ-15`).

## Drawing

**MEAS-8 — Visibility.** Measurements are drawn in **every** tool mode, above the image
and its outline, and above areas (`AREA-9`), circles (`CIRCLE-9`) and routes (`ROUTE-9`). Only the active measurement's end markers
can be dragged (`OBJ-15`).

**MEAS-9 — Appearance.** Everything is drawn in the measurement's line colour (`MEAS-1`):
- **Line.** From the start marker to the end marker, in its line style and at its line
  opacity, drawn as a drawn shape's line is (`DRAW-11`). Only the line uses the opacity.
- **End markers.** A filled circle with a 5 px radius at each end.
- **Label.** Drawn in a 14 px proportional font, centred at the line's midpoint and
  offset 12 px along the perpendicular (the line direction rotated 90°). The text is
  "`<n>: <distance> <unit symbol>`", with the distance formatted by `FMT-7`, or just
  "`<n>`" when the distance is unavailable.
- **Pending start.** Drawn as an end marker in the line colour the tool's controls show
  (`MEAS-17`). While the pointer is over the canvas, a 2 px dashed line of that colour (6 px dashes, 4 px gaps) runs
  from the pending start to the pointer.

## Measurements table

**MEAS-10 — Location.** The table is the Point-to-point panel (`WORK-1`), showing the active
document.
- With no document open, the panel shows "`No document open`" in weak text.
- With a document that has no measurements, it shows
  "`No measurements yet. Use the Measure distance tool to add one.`" in weak text.

**MEAS-11 — Table.** The table scrolls vertically and horizontally, has striped rows,
and has one header row followed by one row per measurement in list order (`MEAS-2`):

| Column header | Contents |
|---|---|
| "`#`" | The 1-based measurement number |
| "`Color`" | A colour swatch, 28 × 14 px, filled with the measurement's line colour, with the tooltip "`Choose the line colour of this measurement`" (`MEAS-15`) |
| "`x1`" | An editable field for the start's x (`MEAS-12`) |
| "`y1`" | An editable field for the start's y (`MEAS-12`) |
| "`x2`" | An editable field for the end's x (`MEAS-12`) |
| "`y2`" | An editable field for the end's y (`MEAS-12`) |
| "`Distance`" | The calculated distance (`MEAS-3`), formatted by `FMT-7` and without a unit, or a weak "`—`" if unavailable. Hovering the "`—`" shows "`Scale: <reason>`" (`SCALE-18`) |
| "`Units`" | A unit drop-down, 50 px wide, with the tooltip "`Units of this measurement`" (`MEAS-13`) |
| (blank) | A delete button with a trash-can icon (`delete`, `SHELL-6`) at the inline icon size, and the tooltip "`Delete measurement`" (`MEAS-14`) |

The row of the active measurement is selected, and clicking a row makes its measurement active
(`OBJ-6a`).

**MEAS-12 — Editing coordinates.** Each coordinate field is a commit-on-blur field
(`FMT-9`) in its own column (`MEAS-11`).
- **Width.** All four coordinate fields have the same width:
  - **Minimum:** wide enough to show "`9999.99`" (six digits and a decimal point) in
    full, inside the field's padding. Narrower than that, the table scrolls
    horizontally instead.
  - **Growing:** any width the table leaves unused in its section is shared equally
    between the four fields, so they widen when the panel is widened and shrink back
    (down to the minimum) when it is narrowed. Other columns keep their natural width.
  - **Steady.** Once the panel stops changing width, the fields stop changing width
    and the table stays still: it is never redrawn at alternating positions. A
    difference of less than 2 px between the table and the section is left alone.
- **Contents.**
  - It displays the coordinate formatted by `FMT-6`, using the live position while the
    measurement is being dragged (`OBJ-9`, `OBJ-15`).
  - When editing ends with changed text, the text is parsed with `FMT-8`. The edited
    coordinate replaces the stored one, and the other coordinate of that point is kept.
    If the result is a valid number, lies inside the document (`DOC-4`) and differs
    from the stored point, one **Move measurement point** action is committed.
  - Otherwise nothing is committed, and the field goes back to the stored value.

**MEAS-13 — Changing a measurement's unit.** Choosing a unit different from the row's
current unit commits one **Set measurement unit** action for that row. The calibration
unit and the other measurements are not affected.

**MEAS-14 — Deleting.** Clicking the delete button commits one **Delete measurement**
action for that row.

**MEAS-15 — Changing a measurement's line colour in the table.** Clicking the colour swatch opens a colour
picker (opaque colours only) below it:
- While it is open, the swatch shows the colour being chosen.
- It closes when the user clicks outside it. If the chosen colour differs from the
  measurement's line colour, one **Set style** action is committed for that row.
- Each time it opens, it starts from the measurement's current line colour.

## Tool controls

**MEAS-16 — Controls of the active measurement.** While the active object is a measurement,
the tool controls row (`SHELL-2a`) shows, left to right, wrapping if the window is too narrow:
1. "`Measurement <n>`" in strong text, then a separator.
2. A drop-down of length units, with the tooltip "`Units of this measurement`". Picking a
   different one commits one **Set measurement unit** action.
3. A separator, then the line controls of `DRAW-13`, which commit as `DRAW-14` says.

**MEAS-17 — Controls of the Measure distance tool.** With no active object, in Measure
distance mode, the row shows:
1. "`New measurement`" in strong text, then a separator.
2. A drop-down of length units, with the tooltip "`Units of new measurements`".
3. A separator, then the same line controls as `MEAS-16`.

The row shows them again as soon as the first point of the next measurement is placed, which
clears the object just added (`OBJ-10a`), or whenever nothing is active. They decide what the
next measurement gets; changing the active measurement does not change them. Changes take effect at once and are presentation
state (`ARCH-5`): they are not actions, cannot be undone and are not saved. The unit shown
follows the calibration unit until the user picks one here.

## Acceptance criteria

- Coordinate field width (`MEAS-12`): fields start at the minimum. With 100 points
  unused by the table, each of the four fields grows by 25; with the table 40 points too
  wide, each shrinks by 10, but never below the minimum. The minimum fits "`9999.99`" and
  the field's padding.
- With the grid placing its columns by the previous frame.s widths, the fields reach the
  width that fills the section and then stay at it; a table drawn repeatedly in an
  unchanging panel settles on one layout.
- Unit conversion: 150 cm = 1.5 m, 2.5 m = 250 cm, and same-unit conversion is the
  identity.
- With sx = 0.5 and sy = 0.25 cm/px, the line (0,0)→(60,160) measures 50 cm, or 0.5 m.
- A measurement's distance is unavailable when there is no scale (reason: missing
  points).
- Adding appends in order. Adding with a point outside the document is rejected and
  leaves the document unchanged.
- Moving an endpoint changes only that endpoint. Moving it outside the document is
  rejected.
- Setting a measurement's unit changes only that measurement.
- A new measurement is Thick, blue and opaque. Setting its style changes only that
  measurement, and duplicating keeps it. A fill change is rejected, since a measurement has
  no fill.
- The next measurement gets the unit and line chosen in the tool's controls.
- Deleting the middle of three measurements leaves the first and third, in order.
- Move, set-unit and delete with an index that does not exist are rejected, and the
  document is unchanged.
- Tool behaviour:
  - Two clicks produce exactly one Add action, with the given unit.
  - Clicking the start again is ignored.
  - Cancel clears the pending start.
  - The endpoints of an inactive measurement cannot be dragged; those of the active
    measurement can (see `10`).
- Coordinate edit:
  - Editing y keeps x.
  - Non-numeric, out-of-bounds or unchanged values produce no action.
  - A row that does not exist produces no action.
- In the tool bar, Measure distance comes directly after Scale.
- Labels: "`Set measurement 2 color to #FF0000`".
