# 07 — Actions and History

## Actions

**HIST-1 — Definition.** An action is a self-contained value that describes one change to
a document. Actions are the **only** way a document changes (`DOC-6`). Every action can
be applied in the core without a UI (`ARCH-3`).

**HIST-2 — Action catalogue.** Opening an image is **not** an action, and neither is any
change of pan or zoom. A change of view rotation is (`ARCH-4`).

| Action | Parameters | Effect | Validation (if it fails, the document is unchanged) | History label |
|---|---|---|---|---|
| **Set scale points** | method, the list of points | Replaces the calibration point set | The point count equals the method's count, and every point is inside the document (`DOC-4`) | "`Set <method> scale points`", e.g. "`Set 3-point scale points`" |
| **Move scale point** | index (0-based), new position | Moves one existing point | A point set exists, the index exists, and the position is inside the document | "`Move scale point <index+1> to (<x>, <y>)`", with x and y to 1 decimal place |
| **Set distance** | line (A/B), a positive distance | Sets the line's real-world length | The distance is finite and > 0 | "`Set distance <line> to <value>`". The value is written in the shortest form that converts back to the same number, e.g. `50`, `12.5` |
| **Clear distance** | line (A/B) | Removes the line's length | — | "`Clear distance <line>`" |
| **Set units** | unit | Changes the calibration length unit | — | "`Set units to <symbol>`" |
| **Set origin** | point | Moves the document origin (`ORIGIN-1`) | The point is inside the document | "`Set origin to (<x>, <y>)`", with coordinates to 1 decimal place |
| **Set view rotation** | angle in degrees | Sets the document's view rotation (`DOC-1`), wrapped into [0, 360) as `VIEW-15` says | The angle is finite | "`Set view rotation to <angle>°`", with the wrapped angle written as for **Set distance**, e.g. "`Set view rotation to 315°`" for −45 |
| **Add measurement** | start point, end point, unit | Appends a measurement to the end of the list (`MEAS-2`) and gives it the next object id (`OBJ-1`) | Both points are inside the document | "`Add measurement from (<x1>, <y1>) to (<x2>, <y2>)`", with coordinates to 1 decimal place |
| **Move measurement point** | index (0-based), endpoint (start/end), new position | Moves one end of one measurement | The index exists and the position is inside the document | "`Move measurement <index+1> <start\|end> to (<x>, <y>)`", e.g. "`Move measurement 2 end to (3.0, 4.0)`" |
| **Resize measurement** | index, new start, new end | Replaces both ends of one measurement at once; its id and unit are kept (`OBJ-9`) | The index exists and both points are inside the document | "`Resize measurement <index+1> to (<x1>, <y1>) - (<x2>, <y2>)`", with coordinates to 1 decimal place |
| **Move measurement** | index, new start, new end | Replaces both ends of one measurement at once, moved together; its id and unit are kept (`OBJ-16`) | The index exists and both points are inside the document | "`Move measurement <index+1> to (<x1>, <y1>) - (<x2>, <y2>)`", with coordinates to 1 decimal place |
| **Set measurement unit** | index, unit | Changes the unit of one measurement only | The index exists | "`Set measurement <index+1> units to <symbol>`" |
| **Add area** | the points (3 or more, in order), unit | Appends an area to the end of the area list (`AREA-6`), in the default colour cyan, and gives it the next object id (`OBJ-1`) | Every point is inside the document | "`Add area with <count> points`" |
| **Move area point** | index, point number (0-based), new position | Moves one point of one area (`OBJ-15`) | The index and the point exist, and the position is inside the document | "`Move area <index+1> point <point+1> to (<x>, <y>)`", with coordinates to 1 decimal place |
| **Resize area** | index, the new points | Replaces every point of one area at once; its id, unit and colour are kept (`OBJ-9`) | The index exists, the number of points is unchanged, and every point is inside the document | "`Resize area <index+1>`" |
| **Move area** | index, the new points | Replaces every point of one area at once, moved together; its id, unit and style are kept (`OBJ-16`) | The index exists, the number of points is unchanged, and every point is inside the document | "`Move area <index+1>`" |
| **Set area unit** | index, unit | Changes the unit one area is reported in (`AREA-13`) | The index exists | "`Set area <index+1> units to <symbol>`", where the symbol is the length unit's (`cm`, `m`) |
| **Delete area** | index | Removes one area; later ones move up | The index exists | "`Delete area <index+1>`" |
| **Duplicate area** | index | Appends an exact copy (every point, the unit and the colour) to the end of the area list, with the next object id (`OBJ-12`) | The index exists | "`Duplicate area <index+1>`" |
| **Add grid** | grid (source and properties) | Appends a grid to the end of the list (`GRID-2`) and gives it the next object id | The source exists, both cell sizes are finite and > 0, and the opacity is in [0, 1] | "`Add grid aligned to scale line <A\|B>`", or "`Add grid aligned to a measurement`" |
| **Set grid cell shape** | index, shape | Changes the cell shape | The index exists | "`Set grid <index+1> cell shape to <Square\|Rectangle>`" |
| **Set grid cell size** | index, dimension (L/A/B), size | Sets A (A), B (B), or both (L) | The index exists and the size is finite and > 0 | "`Set grid <index+1> size <L\|A\|B> to <value>`", with the value written as for **Set distance** |
| **Set grid units** | index, unit | Changes the unit of one grid's cell sizes, keeping the size values (`GRID-1`) | The index exists | "`Set grid <index+1> units to <symbol>`" |
| **Set grid colour** | index, RGB colour | Changes the line colour | The index exists | "`Set grid <index+1> color to #RRGGBB`", in upper-case hex |
| **Set grid opacity** | index, opacity | Changes the opacity | The index exists and the opacity is in [0, 1] | "`Set grid <index+1> opacity to <percent>%`", rounded to a whole percent |
| **Delete measurement** | index | Removes one measurement; later ones move up. Grids aligned to it remain, without an alignment line (`GRID-4`) | The index exists | "`Delete measurement <index+1>`" |
| **Duplicate measurement** | index | Appends an exact copy (both endpoints, the unit and the colour) to the end of the list, with the next object id (`OBJ-12`) | The index exists | "`Duplicate measurement <index+1>`" |
| **Duplicate grid** | index | Appends an exact copy (alignment source, shape, both cell sizes, unit, colour and opacity) to the end of the list, with the next object id (`OBJ-12`). A grid whose alignment line is missing can still be duplicated | The index exists | "`Duplicate grid <index+1>`" |
| **Delete grid** | index | Removes one grid; later ones move up | The index exists | "`Delete grid <index+1>`" |
| **Add shape** | the shape (`DRAW-8`) | Appends a drawn shape to the end of the shape list and gives it the next object id (`OBJ-1`) | Every point is inside the document | "`Add line with <count> points`" for an open shape, or "`Add closed shape with <count> points`" |
| **Move shape point** | index, point number (0-based), new position | Moves one point of one shape (`OBJ-15`) | The index and the point exist, and the position is inside the document | "`Move shape <index+1> point <point+1> to (<x>, <y>)`", with coordinates to 1 decimal place |
| **Resize shape** | index, the new points | Replaces every point of one shape at once; its id, closed state and style are kept (`OBJ-9`) | The index exists, the number of points is unchanged, and every point is inside the document | "`Resize shape <index+1>`" |
| **Move shape** | index, the new points | Replaces every point of one shape at once, moved together; its id, closed state and style are kept (`OBJ-16`) | The index exists, the number of points is unchanged, and every point is inside the document | "`Move shape <index+1>`" |
| **Set style** | a measurement, area, shape, route or circle by index, one style change (`DRAW-18`) | Changes how one object is drawn | The index exists; a fill change needs an object that encloses an area (not a measurement, an open shape or a route); an opacity is in [0, 1]; a fill spacing is finite and > 0; a fill angle is from 0 up to but not including 360 | "`Set <measurement\|area\|shape\|route\|circle> <index+1> <change>`" (`DRAW-18`) |
| **Delete shape** | index | Removes one shape; later ones move up | The index exists | "`Delete shape <index+1>`" |
| **Duplicate shape** | index | Appends an exact copy (every point, the closed state and the style) to the end of the shape list, with the next object id (`OBJ-12`) | The index exists | "`Duplicate shape <index+1>`" |
| **Add route** | the route (`ROUTE-6`) | Appends a route to the end of the route list and gives it the next object id (`OBJ-1`) | Every point is inside the document | "`Add route with <count> points`" |
| **Move route point** | index, point number (0-based), new position | Moves one point of one route (`OBJ-15`, `ROUTE-15`), so the end of one segment and the start of the next | The index and the point exist, and the position is inside the document | "`Move route <index+1> point <point+1> to (<x>, <y>)`", with coordinates to 1 decimal place |
| **Resize route** | index, the new points | Replaces every point of one route at once; its id, unit and style are kept (`OBJ-9`) | The index exists, the number of points is unchanged, and every point is inside the document | "`Resize route <index+1>`" |
| **Move route** | index, the new points | Replaces every point of one route at once, moved together; its id, unit and style are kept (`OBJ-16`) | The index exists, the number of points is unchanged, and every point is inside the document | "`Move route <index+1>`" |
| **Set route unit** | index, unit | Changes the unit of one route's lengths (`ROUTE-15`) | The index exists | "`Set route <index+1> units to <unit symbol>`" |
| **Delete route** | index | Removes one route; later ones move up | The index exists | "`Delete route <index+1>`" |
| **Duplicate route** | index | Appends an exact copy (every point, the unit and the style) to the end of the route list, with the next object id (`OBJ-12`) | The index exists | "`Duplicate route <index+1>`" |
| **Add circle** | the circle (`CIRCLE-6`) | Appends a circle to the end of the circle list and gives it the next object id (`OBJ-1`) | The centre is inside the document, and the style is valid | "`Add circle at (<x>, <y>)`", the centre with coordinates to 1 decimal place |
| **Move circle** | index, new centre | Moves one circle, keeping its radius, id, unit and style (`CIRCLE-15`, `CIRCLE-16`) | The index exists, and the centre is inside the document | "`Move circle <index+1> to (<x>, <y>)`", with coordinates to 1 decimal place |
| **Move circle rim point** | index, the rim point's new position | Moves one circle's rim point (`CIRCLE-8`): the radius becomes the distance from the centre to it, and the rim angle its direction; the centre, id, unit and style are kept (`CIRCLE-15`) | The index exists, and the position is not the centre; it may be outside the document | "`Move circle <index+1> rim point to (<x>, <y>)`", with coordinates to 1 decimal place |
| **Resize circle** | index, new radius in image pixels | Changes one circle's radius, keeping its centre, rim angle, id, unit and style (`CIRCLE-15`, `CIRCLE-16`) | The index exists, and the radius is finite and > 0 | "`Resize circle <index+1>`" |
| **Set circle unit** | index, unit | Changes the unit of one circle's radius and area (`CIRCLE-12`, `CIRCLE-16`) | The index exists | "`Set circle <index+1> units to <unit symbol>`" |
| **Delete circle** | index | Removes one circle; later ones move up | The index exists | "`Delete circle <index+1>`" |
| **Duplicate circle** | index | Appends an exact copy (the centre, radius, unit and style) to the end of the circle list, with the next object id (`OBJ-12`) | The index exists | "`Duplicate circle <index+1>`" |

**HIST-3 — Errors.** A rejected action returns an error describing why, and changes
nothing. The UI should never produce an invalid action. If one is rejected anyway, it is
logged and has no other effect.

## History

**HIST-4 — Model.** The history is an ordered list of recorded actions plus a
**position**: the number of entries that are currently applied, from 0 to the length of
the list. Entries before the position are *done*. Entries at or after it are *undone*
and can be redone.

**HIST-5 — Performing an action.**
1. The action is applied to a copy of the document. If it fails, the error is returned
   and **nothing changes**. In particular, the entries that could be redone are kept.
2. If the result is equal to the current document, the action is a **no-op**. It is not
   recorded, and the entries that could be redone are kept.
3. Otherwise, every entry at or after the position is **discarded**, the action is added
   to the end, the document is updated and the position moves forward by one.

Example: perform 5 actions, undo 2, then perform 1 new action. The history now holds 4
entries, the position is 4, and redo is unavailable.

**HIST-6 — Undo.** If the position is greater than 0, it moves back by one and the
document returns to its exact state before that entry. Otherwise undo does nothing.

**HIST-7 — Redo.** If the position is less than the number of entries, the document
becomes its exact state after the entry at the position, and the position moves forward
by one. Otherwise redo does nothing.

**HIST-8 — Scope.** Each open document has its own history. Opening an image starts
an empty history (`IMG-7`), and so does loading a document (`FILE-13`). The history is
never saved (`FILE-2`). Saving is not an action and does not change the history.

## UI

**HIST-9 — Undo/Redo buttons.**
- The Undo and Redo buttons are on the main tool bar (`SHELL-5`). Undo is enabled
  exactly when undo is possible, and Redo exactly when redo is possible. Both are
  disabled when no document is open.
- Every user-facing action MUST be undoable and redoable through these buttons.

**HIST-10 — History panel.**
- The history list is the History panel (`WORK-1`), showing the active document.
- It is a list that scrolls **both
  vertically and horizontally**. Rows do not wrap, so long labels scroll horizontally.
- With no document open, the list shows "`No document open`" in weak text.
- With a document open, the list shows:
  1. A first row, "`Opened image`", which stands for position 0.
  2. One row per recorded entry, oldest first, labelled as in `HIST-2`. This includes
     undone entries.
- The row for the current position is **highlighted** as selected. Exactly one row is
  highlighted: "`Opened image`" when the position is 0, and otherwise the row of the most
  recently applied entry.
- Undone rows are drawn in weak, italic text.
- Clicking a row has no effect.

## Acceptance criteria

- A new editor has nothing to undo or redo, and no entries.
- Performing an action records it, changes the document, enables undo and sets the
  position to 1.
- After two actions, undo, undo, then redo, redo, the document goes through exactly the
  intermediate states. Extra undo or redo calls return "nothing done".
- The 5-actions / undo 2 / new action scenario gives 4 entries, position 4, no redo, and
  the state left by the third action plus the new one.
- A no-op action (e.g. setting the current unit) is not recorded.
- A failed action (e.g. moving a point when there are none) leaves the document unchanged
  and keeps the redoable entries.
- Every action type applies correctly, and every validation failure listed in `HIST-2`
  is rejected and leaves the document unchanged.
- History labels match `HIST-2` exactly.
