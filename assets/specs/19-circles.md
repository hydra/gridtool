# 19 — Circle Measurements

The user places a circle by clicking its centre, then sizing it with the pointer and clicking
again. The enclosed area's real-world size is calculated from the document's scale calibration
(`SCALE-17`), and is listed with the point-based areas in the Areas table (`AREA-12`).

## Tool

**CIRCLE-1 — Tool mode.** **Measure circle** is a tool mode (`SHELL-8`):
- its button comes directly after the Measure route button (`SHELL-5`)
- its icon is a circle (`circle`, `SHELL-6`)
- its tooltip is "`Measure circle`"
- its controls are in the tool controls row (`CIRCLE-17`)

Clicking its button cancels whatever the previous tool was part-way through, as any switch of
tool mode does (`SHELL-10a`).

**CIRCLE-2 — Adding a circle.** In Measure circle mode, a primary click works like this:
1. **First click.** Sets a *pending centre*. It must be inside the document; a first click
   outside it is ignored. The pending centre is presentation state (`ARCH-5`), not an action.
2. **Sizing.** While the pointer is over the canvas, the circle about the pending centre
   through the pointer is shown (`CIRCLE-10`).
3. **Second click.** Fixes the circle: its radius is the distance from the centre to the
   click, which may be outside the document, and its rim point (`CIRCLE-8`) is at the click.
   One **Add circle** action (`HIST-2`) is committed,
   with the unit, line and fill the tool's controls show (`CIRCLE-17`). The pending centre is
   then cleared, and the new circle becomes the active object (`OBJ-7a`), so that its controls
   (`CIRCLE-16`) and its tree leaf are selected straight away.

Additional rules:
- A second click at exactly the pending centre is ignored, and the centre stays pending.
- The cursor is a crosshair while hovering over the canvas, except over the active object's
  selection box, points and resize handles (`OBJ-17`).
- The pending centre is discarded when the user presses Escape, right-clicks the canvas or
  leaves Measure circle mode (`SHELL-10a`, `SHELL-10d`).
- A primary drag does nothing, unless it starts on one of the active object's points or
  resize handles, or inside its selection box (`OBJ-9`, `OBJ-15`, `OBJ-16`). In particular,
  it does not pan.

## Data

**CIRCLE-6 — Circle.** A circle measurement consists of:
- **centre**: a point in image coordinates (`DOC-3`), inside the document
- **radius**: a finite number of image pixels greater than 0. The circle may reach past the
  document's edge.
- **rim angle**: where its rim point is (`CIRCLE-8`), in degrees clockwise on screen from the
  right of the centre, from 0 up to but not including 360
- **unit**: the length unit its radius is reported in, and whose square its area is reported
  in (`SCALE-2`). It is independent of the calibration unit and of other objects.
- **line style**, **line colour** and **line opacity**, as for a drawn shape (`DRAW-8`):
  Thick, **orange** (`#FF8000`) and 100 % for a new circle.
- **fill style**, **fill colour**, **fill spacing**, **fill unit**, **fill angle** and
  **fill opacity**, as for a drawn shape: Solid, no colour, 1 in the calibration's unit, 90
  and 25 % for a new circle. A fill with no colour is drawn in the line colour (`DRAW-8`).

The tool's controls can give a new circle other values (`CIRCLE-17`).

The document holds an ordered list of circles, separate from the list of areas (`AREA-6`).
New circles are added at the end, and the list is never sorted. Deleting a circle moves every
later circle up one place. Circles are numbered from 1 in list order in the UI. Each circle is
an object with its own object id (`OBJ-1`).

**CIRCLE-7 — Calculated area and radius.** A circle's area and real-world radius are derived,
never stored, so they always reflect the current calibration:
1. Get the scale `sx`, `sy` and the calibration unit from `SCALE-17`. If the scale is
   unavailable, both are unavailable, for the same reason (`SCALE-18`).
2. **Area** = `π · r² · sx · sy`, where `r` is the radius in image pixels, converted from the
   calibration unit squared to the circle's unit squared as `AREA-7` says. With different
   X and Y scales the circle is an ellipse in the real world, and this is its area.
3. **Radius** = `r · √(sx · sy)`, converted from the calibration unit to the circle's unit
   (`MEAS-4`): the radius of a real-world circle of the same area. With equal X and Y scales
   it is simply the radius.
4. **Perimeter**: the length of the edge, converted from the calibration unit to the circle's
   unit (`MEAS-4`). With different X and Y scales the circle is an ellipse in the real world,
   with semi-axes `a = r · sx` and `b = r · sy`, and its perimeter is given by Ramanujan's
   second approximation: `π (a + b) (1 + 3h / (10 + √(4 − 3h)))`, where
   `h = ((a − b) / (a + b))²`. With equal scales this is exactly `2πr` in real-world units.

**CIRCLE-8 — Centre, rim point and outline.**
- The circle's **centre** is where its label is drawn (`CIRCLE-9`), and where the view pans to
  when the circle is picked in the object tree while it is off screen (`OBJ-5`, `OBJ-5a`).
- Its **rim point** is the point on its edge at its rim angle, in image coordinates. A new
  circle's rim point is where the click that sized it was (`CIRCLE-2`). Dragging it moves it
  around the edge and changes the radius (`CIRCLE-15`).
- Its **bounding box** (`OBJ-2`) is the square from `centre − r` to `centre + r` on each axis.
- To tell whether it is on screen (`OBJ-5`) its outline is taken as 64 points evenly spaced
  around its edge.

## Drawing

**CIRCLE-9 — Circles on the canvas.** Circles are drawn in **every** tool mode, above areas
(`AREA-9`) and below routes (`ROUTE-9`):
- **Fill.** In its fill style, colour and opacity, drawn as a closed shape's fill is
  (`DRAW-11`).
- **Outline.** The circle's edge, in its line style, colour and opacity (`DRAW-11`). It is
  drawn as enough straight edges that they cannot be seen: one per 1⅓ screen points of
  radius, but at least 32 and at most 256.
- **Radius line.** A thin dashed line, 1 px wide, in the line colour (6 px dashes, 4 px gaps),
  from the centre to the rim point.
- **Radius.** With a scale, "`r <radius> <unit>`", the radius formatted by `FMT-7`, beside the
  middle of the radius line, placed as a measurement's label is (`MEAS-9`), in the line
  colour and a 14 px proportional font.
- **Point markers.** A filled circle with a 5 px radius at the centre and at the rim point,
  in its line colour.
- **Label.** In its line colour, drawn in a 14 px proportional font, centred at the centre.
  The text is "`<n>: <area> <unit²>`", with the area formatted by `FMT-7`, or just "`<n>`"
  when the scale is unavailable.

The active circle also shows its selection box (`OBJ-8`).

**CIRCLE-10 — The circle being placed.** In Measure circle mode, with the line and fill the
tool's controls show (`CIRCLE-17`):
- the pending centre as a point marker, in the line colour
- while the pointer is over the canvas and not at the centre, the circle through the pointer,
  with its rim point at the pointer, drawn as `CIRCLE-9` says (so with its radius line and
  radius) but with "`<area> <unit²>`" at the centre instead of its label, all following the
  pointer

## Object tree

**CIRCLE-11 — Tree leaves.** Each circle is a leaf in the "`Circles`" folder inside
"`Measurements`" (`OBJ-4`), labelled "`Circle <n> (<area> <unit²>)`", with the area formatted
by `FMT-7`, or "`Circle <n>`" when the area is unavailable.

## Areas table

**CIRCLE-12 — Rows.** Every circle has a row in the Areas table (`AREA-12`), after the rows of
the point-based areas, in list order (`CIRCLE-6`). Its cells are as for an area's row, with:
- "`#`": the 1-based circle number
- "`Kind`": "`Circle`"
- "`Color`": the tooltip "`Choose the line colour of this circle`"; a different colour
  commits one **Set style** action for the circle
- "`Area`" and "`Perimeter`": the calculated area and perimeter (`CIRCLE-7`), live while the
  circle is dragged
- "`Units`": the tooltip "`Units of this circle`"; a different unit commits one **Set circle
  unit** action
- the delete button: the tooltip "`Delete circle`"; it commits one **Delete circle** action

## Editing

**CIRCLE-15 — Editing a circle.** A circle is an object (`OBJ`), so:
- picking it in the object tree makes it the active object and, if none of it is on screen,
  pans the view to its centre and zooms out if it does not fit (`OBJ-5`, `OBJ-5a`)
- while active, it shows a selection box (`OBJ-8`), and it can be duplicated and deleted with
  the object tool bar (`OBJ-12`, `OBJ-13`)
- it is saved and loaded with the document (`FILE-1`, `FILE-6i`)

It always stays a circle, and its centre always stays inside the document:
- **Dragging the centre**, or inside the selection box (`OBJ-16`), moves it. The centre moves
  by the pointer's movement and stops at the document's edge; the radius is kept. One **Move
  circle** action is committed.
- **Dragging the rim point** (`OBJ-15`) moves it by the pointer's movement, to anywhere but
  the centre, inside the document or not. The radius becomes the distance from the centre to
  the rim point, and the rim angle its direction, so the point can be taken all the way round
  the edge. One **Move circle rim point** action is committed.
- Moving the circle or changing its radius any other way keeps the rim angle.
- **Dragging a resize handle** (`OBJ-9`) keeps the centre where it is. The radius becomes the
  distance from the centre to where the handle has been dragged, measured along each axis the
  handle moves on (x for the left and right handles, y for the top and bottom ones, both for a
  corner), whichever is larger. One **Resize circle** action is committed. A drag that would
  leave no radius changes nothing.

If a drag changes nothing, no action is committed.

## Tool controls

**CIRCLE-16 — Controls of the active circle.** While the active object is a circle, the tool
controls row (`SHELL-2a`) shows, left to right, wrapping if the window is too narrow:
1. "`Circle <n>`" in strong text, then a separator.
2. A drop-down of area units, with the tooltip "`Units of this circle`". Picking a different
   one commits one **Set circle unit** action.
3. A separator, then "`Centre`" and two commit-on-blur fields (`FMT-9`), 60 points wide, for
   the centre's x and y, with the tooltips "`x of the centre of this circle`" and "`y of the
   centre of this circle`". Each shows its coordinate formatted by `FMT-6`, live while the
   circle is dragged. When editing ends with changed text, it is parsed with `FMT-8`, and
   replaces that coordinate, keeping the other. If the result is a valid number, lies inside
   the document and differs from the stored centre, one **Move circle** action is committed.
4. A separator, then "`Radius`", a commit-on-blur field 60 points wide with the tooltip
   "`Radius of this circle`", and the unit symbol after it:
   - With a scale, the field shows the real-world radius (`CIRCLE-7`) formatted by `FMT-7`,
     and its unit is the circle's unit.
   - Without one, it shows the radius in image pixels formatted by `FMT-6`, and its unit is
     "`px`".

   When editing ends with changed text, it is parsed with `FMT-8` and read in that unit. If
   the result is greater than 0 and differs from the stored radius, one **Resize circle**
   action is committed.
5. A separator, then the line and fill controls of `DRAW-13`, which commit as `DRAW-14` says.

Text that is not committed goes back to the stored value.

**CIRCLE-17 — Controls of the Measure circle tool.** With no active object, in Measure circle
mode, the row shows:
1. "`New circle`" in strong text, then a separator.
2. A drop-down of area units, with the tooltip "`Units of new circles`".
3. A separator, then the same line and fill controls as `CIRCLE-16`.

They work as the Measure distance tool's do (`MEAS-17`). The circle's unit and the fill unit
each follow the calibration unit until the user picks one here.

## Acceptance criteria

- Calculation (`CIRCLE-7`):
  - With sx = 0.5 and sy = 0.25 cm/px, a circle of radius 40 px has an area of 200π cm², or
    0.02π m², and a radius of √200 cm.
  - That circle's perimeter is 96.884 cm (semi-axes 20 cm and 10 cm). With 0.5 cm/px on both
    axes, a circle of radius 40 px has a perimeter of exactly 40π cm.
  - The area, radius and perimeter are unavailable without a scale (reason: missing points).
- A circle needs a finite radius greater than 0. A new circle is Thick and orange, with a
  Solid fill at 25 % and no colour of its own.
- Bounds and rim (`CIRCLE-8`): radius 10 about (100, 100) has the bounding box (90, 90) to
  (110, 110), and its rim point is 10 from the centre, at 45° below and to the right of it.
  A circle about (10, 10) through (10, 4) has its rim point there, at 270°.
- Moving the rim point of radius 10 about (100, 100) to (80, 100) gives a radius of 20 at
  180°; moving it onto the centre changes nothing. Resizing keeps the rim angle.
- Resizing with a handle (`CIRCLE-15`), radius 10: the right handle dragged by (5, 3) gives 15;
  the top handle dragged down by 4 gives 6; the top-left corner dragged by (−2, −6) gives 16;
  the right handle dragged 25 to the left gives 15; dragged exactly onto the centre, nothing
  changes.
- Actions:
  - Adding appends in order, with ids distinct from other objects'. Adding a circle whose
    centre is outside the document is rejected; one reaching past the edge is not.
  - Moving keeps the radius; resizing keeps the centre; setting the unit or style changes only
    that circle.
  - These are rejected and leave the document unchanged: a centre outside the document, a
    radius that is not greater than 0 or not finite, a rim point moved onto the centre, and any
    circle action with an index that does not exist.
  - Duplicating copies every property with a new id, and the copy becomes the newest object.
    Duplicate and delete are found for a circle by its id.
  - Labels: "`Add circle at (30.0, 20.0)`", "`Move circle 1 to (3.0, 4.0)`",
    "`Move circle 2 rim point to (5.0, 6.0)`", "`Resize circle 2`",
    "`Set circle 1 units to m`", "`Delete circle 3`",
    "`Duplicate circle 1`", "`Set circle 1 line style to Dashed`".
- Tool (`CIRCLE-2`):
  - Two clicks produce exactly one Add circle action, through the second click.
  - A first click outside the document places nothing; a second one outside it is allowed.
  - Clicking the centre again is ignored. Cancel clears the pending centre.
- Editing (`CIRCLE-15`, `CIRCLE-16`):
  - Dragging the rim point of radius 20 from 45° to 30 straight below the centre commits one
    Move circle rim point action to that point.
  - Dragging the centre by (10, 5) moves the circle by that much.
  - A centre field edit keeps the other coordinate. Non-numeric, out-of-bounds or unchanged
    values produce no action.
  - Without a scale the radius field is in pixels; at 0.5 cm/px, typing 25 into the radius of
    a centimetre circle gives a radius of 50 px. A radius of 0, a negative one or an unchanged
    one produces no action.
- In the tool bar, Measure circle comes directly after Measure route, and Grid directly after
  Measure circle.
