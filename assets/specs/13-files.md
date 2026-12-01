# 13 — Document Files: New, Load, Save, Save As

A document can be saved to a file and loaded again. The file describes the document
completely, so loading it re-creates the exact document state (`DOC-1`).

## What is saved

**FILE-1 — Contents.** A document file holds:
- the image reference (`FILE-3`) and the image size in pixels
- the origin (`ORIGIN-1`)
- the view rotation (`DOC-1`)
- the calibration (`SCALE-20`): the point set and method, both distances and the unit
- every measurement (`MEAS-1`), in list order, with its object id, endpoints, unit, and
  line style, colour and opacity
- every area (`AREA-6`), in list order, with its object id, points, unit, line style, colour
  and opacity, and fill style, colour, spacing, unit, angle and opacity
- every grid (`GRID-1`), in list order, with its object id, alignment source (a scale
  line, or a measurement by object id, which may refer to a deleted measurement), shape,
  sizes A and B (both, even for square cells), unit, colour and opacity
- every drawn shape (`DRAW-8`), in list order, with its object id, points, closed state,
  line style, colour and opacity, and fill style, colour, spacing, unit, angle and opacity
- every route (`ROUTE-6`), in list order, with its object id, points, unit, and line style,
  colour and opacity
- every circle (`CIRCLE-6`), in list order, with its object id, centre, radius, rim angle, unit, line
  style, colour and opacity, and fill style, colour, spacing, unit, angle and opacity
- the object id counter (`OBJ-1`), so ids are never reused after loading

**FILE-2 — Not saved.** These are **not** saved:
- the history (`HIST`). A loaded document starts with an empty history.
- the rest of the view state (`VIEW`): pan and zoom. A loaded document starts with the
  default view (`VIEW-2`), turned to the rotation it was saved with.
- presentation state: the tool mode, the active object and tool progress.

**FILE-3 — The image is referenced, not embedded.** The file stores the image's path:
- **Relative** when the image is in the document file's folder or below it, written with
  `/` separators (for example `images/photo.png`), so a folder holding both can be moved.
- **Absolute** otherwise.

When loading, a relative reference is resolved against the document file's folder.

## File format

**FILE-4 — Format.** Files use the RON text format, with the extension `.ron`. A file is
written in full to a temporary file next to the target and then moved into place, so a
failed save never leaves a half-written document.

**FILE-5 — Versioned description, separate from runtime state.** The file holds a
*description* of the document in a versioned format. It is not a dump of the runtime
data structures:
- **Tagged.** The top level names its version, for example `V5(( … ))`.
- **Converted on save.** Saving converts the runtime document to the current version's
  description.
- **Converted on load.** Loading converts a description of **any** supported version back
  to the runtime document. An older version is first migrated, version by version, to the
  current one (`FILE-6a`).
- **Never edited.** A released version's description never changes. Format changes add a
  new version, and the loader keeps accepting every earlier version. The automated tests
  MUST include a literal sample of each released version that must still load.

**FILE-6 — Version 1.** Version 1 is a record with these fields: (no longer written; still loaded)
- `image`: string (`FILE-3`)
- `width`, `height`: whole numbers
- `origin`: `(x, y)`
- `calibration`:
  - `points`: an optional `(method: ThreePoint|FourPoint, points: [(x, y), …])`
  - `distance_a`, `distance_b`: optional numbers
  - `unit`: `Centimetre|Metre`
- `measurements`: a list of `(id, start, end, unit)`
- `grids`: a list of `(id, source, shape, size_a, size_b, unit, color: (r, g, b), opacity)`
  - `source` is `ScaleLineA`, `ScaleLineB`, or `Measurement(<id>)`
  - `shape` is `Square|Rectangle`
- `next_object_id`: a whole number

**FILE-6a — Version 2.** (no longer written; still loaded) Version 2 is version 1 with these changes:
- `measurements`: a list of `(id, start, end, unit, color: (r, g, b))`
- `areas`, after `measurements`: a list of `(id, points: [(x, y), …], unit, color: (r, g, b))`

Every other field is exactly as in version 1. A version 1 file is migrated to version 2
by giving every measurement the default colour, blue (`MEAS-1`), and adding no areas.

**FILE-6b — Version 3.** (no longer written; still loaded) Version 3 is version 2 with this change:
- `shapes`, after `grids`: a list of `(id, points: [(x, y), …], closed, line_style,
  line_color: (r, g, b), line_opacity, fill_style, fill_color: (r, g, b), fill_spacing,
  fill_unit, fill_angle, fill_opacity)`
  - `closed` is `true` or `false`
  - `line_style` is `Thin|Thick|Dashed`
  - `fill_style` is `None|Solid|Lines|Crosshatch`
  - `fill_unit` is `Centimetre|Metre`
  - `fill_angle` is in degrees, from 0 up to but not including 180

Every other field is exactly as in version 2. A version 2 file is migrated to version 3 by
adding no shapes.

**FILE-6c — Version 4.** (no longer written; still loaded) Version 4 is version 3 with these changes:
- `measurements`: each is `(id, start, end, unit, line_style, line_color: (r, g, b),
  line_opacity)`, in place of `color`
- `areas`: each is `(id, points, unit, line_style, line_color: (r, g, b), line_opacity,
  fill_style, fill_color: (r, g, b), fill_spacing, fill_unit, fill_angle, fill_opacity)`, in
  place of `color`

The new values are written as for shapes (`FILE-6b`). Every other field is exactly as in
version 3. A version 3 file is migrated to version 4 keeping how each object looked:
- a measurement gets a Thick line in its colour, at 100 % opacity
- an area gets a Thick line in its colour, at 100 % opacity, and a Solid fill in its colour,
  at 25 % opacity, with spacing 10 in the area's unit and angle 0

**FILE-6d — Version 5.** (no longer written; still loaded) Version 5 is version 4 with two changes to `areas` and `shapes`:
- `fill_color` is optional, written `None` or `Some((r, g, b))` (`DRAW-8`)
- `fill_angle` is measured clockwise from vertical, so 0 is vertical and 90 is horizontal, instead
  of clockwise from the image's x axis

Every other field is exactly as in version 4. A version 4 file is migrated to version 5 keeping
how each object looks: each fill keeps its colour, and each fill angle has 90 added, within a half
turn. An angle that was not valid stays invalid, so loading still rejects it (`FILE-7`).

**FILE-6e — Version 6.** (no longer written; still loaded) Version 6 has the same fields as version 5, with one change:
`fill_angle` may be from 0 up to but not including 360 (`DRAW-8`). A version 5 file is migrated to
version 6 unchanged. Fill angles in files of version 5 and earlier are still limited as those
versions say, so one of a half turn or more is rejected there (`FILE-7`).

**FILE-6f — Version 7.** (no longer written; still loaded) Version 7 has the same fields as version 6, with one change: the
point set's `method` may also be `TwoPoint`, with two points (`SCALE-1`). A version 6 file is migrated
to version 7 unchanged. A file of version 6 or earlier with a `TwoPoint` method is rejected (`FILE-7`).

**FILE-6g — Version 8.** (no longer written; still loaded) Version 8 is version 7 with one more field, after `origin`:
- `rotation`: a number, the view rotation clockwise in degrees, from 0 up to but not
  including 360 (`DOC-1`)

A version 7 file, and so every earlier one, is migrated to version 8 with a rotation of 0, as
those versions were always shown unrotated when opened.

**FILE-6h — Version 9.** (no longer written; still loaded) Version 9 is version 8 with one more field, after `shapes`:
- `routes`: the list of routes (`ROUTE-6`), each with `id`, `points` (2 or more), `unit`,
  `line_style`, `line_color` and `line_opacity`, written as for a measurement's line

A version 8 file, and so every earlier one, is migrated to version 9 with no routes, as those
versions had none.

**FILE-6i — Version 10 (current).** Version 10 is version 9 with one more field, after
`routes`:
- `circles`: the list of circles (`CIRCLE-6`), each with `id`, `center`, `radius` (in image
  pixels), `rim_angle` (in degrees, from 0 up to but not including 360; 45 if missing, as in
  files from before it was stored), `unit`, `line_style`, `line_color` and `line_opacity`, and `fill_style`,
  `fill_color`, `fill_spacing`, `fill_unit`, `fill_angle` and `fill_opacity`, written as for an
  area's line and fill

A version 9 file, and so every earlier one, is migrated to version 10 with no circles, as those
versions had none.

**FILE-7 — Validation on load.** A loaded description is checked as strictly as actions
check their inputs (`HIST-2`), so a hand-edited or damaged file cannot produce an invalid
document. Loading fails when:
- the size is zero
- a point (scale point, measurement endpoint, area point, shape point, route point, circle centre or origin) is
  outside the document
- an area has fewer than 3 points, a closed shape fewer than 3, an open shape fewer
  than 2, or a route fewer than 2
- an open shape has a fill style other than `None`
- the number of scale points does not match the method
- the method is `TwoPoint` in a file of version 6 or earlier
- a distance, cell size, circle radius or fill spacing is not finite and > 0
- an opacity is outside [0, 1]
- a fill angle is not from 0 up to but not including 360 or, in a file of version 5 or earlier, 180
- a circle's rim angle is not from 0 up to but not including 360
- the view rotation is not from 0 up to but not including 360, or is not a number
- an object id is 0, used twice, or not below `next_object_id`

**FILE-8 — Loading the image.** After the description is valid, the referenced image is
decoded (`IMG-5`). Loading fails if the image cannot be read or decoded, or if its size
differs from the stored size.

## Unsaved changes

**FILE-9 — Tracking.** An open document **has unsaved changes** when it differs from the
document as it was last loaded or saved:
- The comparison is by value. Undoing back to the saved state therefore means no unsaved
  changes.
- A document that has never been saved (one started from an image) always has unsaved
  changes.
- Opening a document by loading, or saving it, sets the reference point.

## Tool bar

**FILE-10 — File buttons.** The main tool bar (`SHELL-5`) starts with the file buttons, in
this order, followed by a 16 px spacer:

| Button | Icon meaning (current Material Symbols icon) | Tooltip | Enabled |
|---|---|---|---|
| New | new document (`note_add`) | "`New…`" | always |
| Load | open folder (`folder_open`) | "`Load…`" | always |
| Save | save (`save`) | "`Save`" | only when a document is open **and** it has unsaved changes (`FILE-9`) |
| Save as | save as (`save_as`) | "`Save as…`" | when a document is open |

Save and Save as act on the active document (`WORK-10`).

## Commands

**FILE-11 — Unsaved changes dialog.** Closing a document (`FILE-12`) and closing the window
(`FILE-17`) lose what is open. If a document has unsaved changes, each of these first brings it
forward and shows a modal dialog:
- **Title:** "`Unsaved changes`"
- **Question:** "`Do you want to save <name> now?`", where `<name>` is the document's name
  as on its tab, without the "`*`" (`WORK-7`).
- **Buttons:** "`Yes`", "`No`", "`Cancel`", left to right.
- **Default:** **Cancel** has keyboard focus when the dialog opens, so Enter picks it.
  Escape, or clicking outside the dialog, also means Cancel.

The answers:
- **Yes:** save as **Save** would (`FILE-14`), which may ask for a file name. If the save
  completes, carry out the command. If it is cancelled or fails, stop and keep the
  document as it was.
- **No:** carry out the command without saving.
- **Cancel:** close the dialog. Nothing else changes, including the document, its history
  and its file.

With no unsaved changes, the command is carried out straight away.

**FILE-12 — New and closing.** **New** starts a new document from an image the user chooses, as
`IMG-2` to `IMG-7` say; nothing already open is affected, so it asks nothing. A document is closed
by the close button on its tab (`WORK-7`), which first asks about unsaved changes (`FILE-11`).
What is then shown is up to the workspace (`WORK-10`, `WORK-13`).

**FILE-13 — Load.** Shows the native open dialog, titled "`Load document`", with one
filter, "`GridTool document`" (`*.ron`).
- **Cancelled:** nothing changes.
- **Success:** the loaded document opens and becomes active (`WORK-10`), with an empty history
  and the default view, and the open documents are kept. Its file becomes the document's file,
  and it has no unsaved changes.
- **Already open:** if the chosen file is the file of an open document, nothing is loaded and
  that document becomes active.
- **Failure** (`FILE-7`, `FILE-8`, or an unreadable file): an error dialog titled
  "`Could not load document`" shows "`<path>: <reason>`" with one "`OK`" button. The open
  documents are kept.

**FILE-17 — Closing the window.** When the user closes the application window (the
window's close button, or the system's close shortcut):
- The window stays open while the Unsaved changes dialog (`FILE-11`) is shown for each document
  with unsaved changes in turn, in the order they were opened. **Yes** saves that document and
  **No** leaves it unsaved, and either moves on to the next. **Cancel**, or a cancelled or failed
  save, ends it there: the window and every document stay open, those already saved stay saved, and
  a later attempt asks about all that remain unsaved. After the last, the window closes.
- With no unsaved changes anywhere, or no document open, the window closes straight away.
- While any dialog is already open, closing the window does nothing.

**FILE-14 — Save.** If the document has a file (it was loaded or saved before), write to
it without asking. Otherwise behave as **Save as**.

**FILE-15 — Save as.** Always asks for a file name:
- **Dialog.** The native save dialog, titled "`Save document as`", with the
  "`GridTool document`" (`*.ron`) filter. It starts with the document's file, or for a
  never-saved document a file named after the image (`photo.png` → `photo.ron`) in the
  image's folder.
- **Cancelled:** nothing is saved, and any command waiting on the save (`FILE-11`) is
  abandoned.
- **Extension.** If the chosen name does not end in `.ron` (any letter case), `.ron` is
  appended.
- **Overwriting.** The native dialog asks before returning an existing file. If `.ron`
  was appended and the resulting file exists, the application asks itself with a modal
  dialog:
  - title "`File already exists`"
  - message "`<name> already exists. Do you want to replace it?`"
  - buttons "`Yes`" and "`No`", with **No** the default

  No abandons the save.
- **Success:** the file becomes the document's file, and the document has no unsaved
  changes.
- **Failure:** an error dialog titled "`Could not save document`" shows
  "`<path>: <reason>`". The document keeps its unsaved changes.

## Architecture

**FILE-16 — Headless.** Converting, saving, loading and validating are part of the core
and do not depend on the UI (`ARCH-3`), so a command-line front end can load and save
documents. The UI only supplies file names (through an interface that tests can replace)
and shows the dialogs.

## Acceptance criteria

- **Round trip.** A document using every feature, saved and loaded, is exactly equal to
  the original. That means:
  - four-point calibration, both distances, metre unit
  - measurements with a gap in their ids, with mixed units
  - a rectangle grid with every property changed
  - a grid aligned to a deleted measurement
  - a moved origin
  - a measurement with a changed colour, and areas with a changed unit and colour and a
    gap in their ids
  - a styled open line, and a closed shape with every style changed

  Duplicating a grid then gives the same next id in both.
- The written text starts with `V7(`.
- A 2-point scale survives saving and loading, is rejected from a version 5 or version 6 file, and
  with the wrong number of points is rejected. A version 7 file otherwise reads as a version 6 file
  does.
- A literal version 1 sample loads with the expected values; its measurements are blue and
  it has no areas or shapes.
- A literal version 2 sample loads with the expected values, including a measurement's
  colour and an area's points, unit and colour. It has no shapes.
- A literal version 3 sample loads with the expected values, including an open and a closed
  shape's points and styles.
- A literal version 4 sample loads with the expected values, including a measurement's and an
  area's styles.
- A fill angle of 225 loads from a version 6 file and is rejected from a version 5 file, and of 360
  is rejected from both. A version 6 file otherwise reads as a version 5 file does.
- A literal version 5 sample loads with the expected values, including a fill with no colour
  and one with a colour. A fill with no colour is still none after saving and loading.
- Migrated files keep how their objects looked (`FILE-6c`, `FILE-6d`): a version 4 fill angle of
  45 becomes 135, and of 0 becomes 90. A version 4 fill angle of 180 or -1 is rejected.
- Each `FILE-7` failure is rejected with its reason. This includes an area with 2 points, an area point outside
  the document, an area reusing a measurement's id, an open shape with 1 point, a closed
  shape with 2 points, a shape point outside the document, an open shape with a fill, a
  shape opacity of 1.5, a fill spacing of 0, a fill angle of 360 or -1 (or of 180 in a file of version 5 or earlier), a shape reusing
  another shape's id, and a measurement's or area's opacity, fill spacing or fill angle out of
  range.
- Image references:
  - `a.png` beside the document is stored as `a.png`
  - an image in `images/` below it is stored as `images/b.png`
  - an image elsewhere is stored as an absolute path
  - each resolves back to the original path
- `plan` gets `.ron`, `plan.RON` is unchanged, and `plan.txt` becomes `plan.txt.ron`.
- Saving over an existing file replaces it and leaves no temporary file behind.
- Loading reports read, parse, missing-image and image-size-mismatch errors.
- Session flows, with scripted file dialogs and real files:
  - **Cancelling the image dialog:** opens nothing and asks nothing.
  - **Freshly opened image:** has unsaved changes.
  - **Closing a document, then Cancel:** keeps the document and its history. The dialog's title,
    question, buttons and default are as `FILE-11` says.
  - **Closing a document, then No:** closes it without showing any file dialog.
  - **Closing a document, then Yes:** saves, then closes it.
  - **Closing a document, then Yes, then cancelling the save dialog:** keeps the document.
  - **Closing one document:** leaves the others, and asks by the name of the one closing.
  - **Closing a saved document that is not active:** asks nothing and keeps the active one.
  - **Opening:** adds a document, keeps the others and asks nothing. The same image can be opened
    twice.
  - **Failed image open:** shows the error dialog and keeps the open documents.
  - **Load of a file already open:** switches to its document.
  - **Save:** acts on the active document only.
  - **Closing the window:** asks about each unsaved document in turn. Cancel keeps them all, and
    the next attempt starts over.
  - **Save:**
    - It asks once, adding `.ron`.
    - A later Save writes to the same file without asking.
  - **Save dialog suggestion:** first `photo.ron` beside the image, then the current file.
  - **Undo back to the saved state:** no unsaved changes. One more undo brings them back.
  - **Load:** restores the saved document, with no history, no unsaved changes, and the
    loaded file as its file.
  - **Failed load:** shows the error dialog and keeps the open document.
  - **Save as to a name whose `.ron` file exists:**
    - It asks about replacing.
    - No keeps the old file.
    - Yes replaces it.
  - **Save as to an existing `.ron` file returned by the dialog:** does not ask again.
  - **Failed save** (missing folder): shows the error dialog and keeps unsaved changes.
- Dialog, simulated with key events:
  - Enter on a freshly shown Unsaved changes dialog answers Cancel.
  - Escape on the overwrite dialog answers No.
