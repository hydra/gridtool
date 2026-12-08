//! Draws the document and turns mouse input into view changes or document actions,
//! according to the active tool.

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, PointerButton, Pos2, Rect, Response, Sense, Shape,
    Stroke, Vec2,
};
use gridtool::action::Action;
use gridtool::calibration::{Calibration, CalibrationMethod, Scale};
use gridtool::circle::Circle;
use gridtool::document::Document;
use gridtool::geometry::{Bounds, BoundsHandle, Point};
use gridtool::grid::GridSource;
use gridtool::measurement::Endpoint;
use gridtool::polygon;
use gridtool::style::{ObjectStyle, Styled};

use super::area_tool::AreaTool;
use super::circle_tool::CircleTool;
use super::color::to_color32;
use super::document_view::DocumentView;
use super::format::format_length;
use super::grid_display::paint_grids;
use super::grid_tool::add_grid;
use super::grip_cursor::grip_cursor;
use super::hit_test::nearest_within;
use super::image_textures::ImageTextures;
use super::line_hit::segment_at;
use super::line_tool::LineTool;
use super::measure_tool::MeasureTool;
use super::object_drag::Grip;
use super::pending_outline::{PendingOutline, PointHit};
use super::rotate_handle;
use super::route_tool::RouteTool;
use super::scale_tool::ScaleTool;
use super::selection::Selection;
use super::shape_display::{paint_fill, paint_line, paint_shapes};
use super::tool_mode::ToolMode;
use super::viewport::{DocumentTransform, Viewport, document_size};

const OUTLINE_STROKE: Stroke = Stroke {
    width: 2.0,
    color: Color32::RED,
};
const ARROW_STROKE: Stroke = Stroke {
    width: 2.0,
    color: Color32::from_rgb(0, 170, 255),
};
const SCALE_STROKE: Stroke = Stroke {
    width: 1.5,
    color: Color32::RED,
};
/// The line on to the pointer from an object being placed, whatever its style.
const PENDING_LINE_WIDTH: f32 = 2.0;
const SELECTION_COLOR: Color32 = Color32::from_rgb(128, 0, 128);
const SELECTION_STROKE: Stroke = Stroke {
    width: 1.5,
    color: SELECTION_COLOR,
};
/// Gap (screen points) between an object and its selection box, so that even a
/// perfectly level or upright line gets a box with distinct handles.
const SELECTION_PADDING: f32 = 8.0;
const RESIZE_HANDLE_SIZE: f32 = 10.0;
/// How close (in screen points) the pointer must be to a resize handle to grab it.
const RESIZE_HANDLE_GRAB_RADIUS: f32 = 8.0;
const HIGHLIGHT_STROKE: Stroke = Stroke {
    width: 5.0,
    color: Color32::from_rgba_premultiplied(255, 220, 0, 200),
};
/// How far (screen points) either side of a line still counts as hovering over it.
const LINE_HOVER_TOLERANCE: f32 = 5.0;
/// Pointer positions this close (screen points) to a line's ends are over its handles,
/// which are not part of the line's hover area.
const LINE_END_EXCLUSION: f32 = 8.0;
const SCALE_MARKER_RADIUS: f32 = 6.0;
/// Measurement ends and area corners.
const POINT_HANDLE_RADIUS: f32 = 5.0;
/// The ring around the first point of an outline being placed, once it can be closed.
const CLOSE_TARGET_RADIUS: f32 = 9.0;
const CROSSHAIR_HALF_LENGTH: f32 = 11.0;
const ORIGIN_STROKE: Stroke = Stroke {
    width: 2.0,
    color: Color32::BLUE,
};
/// Screen points, the same at every zoom level.
const ORIGIN_CIRCLE_DIAMETER: f32 = 15.0;
/// Full length of each line of the origin's cross, in screen points.
const ORIGIN_CROSS_LENGTH: f32 = 25.0;
/// How close (in screen points) the pointer must be to a point to grab it.
const POINT_GRAB_RADIUS: f32 = 10.0;
const LABEL_OFFSET: f32 = 12.0;
const LABEL_FONT_SIZE: f32 = 14.0;
pub const DASH_LENGTH: f32 = 6.0;
pub const DASH_GAP: f32 = 4.0;
/// How strongly one point of mouse-wheel scrolling changes the zoom.
const SCROLL_ZOOM_SPEED: f32 = 0.002;

/// What the user did on a canvas this frame.
#[derive(Debug, Default)]
pub struct CanvasOutput {
    /// The document action the user completed, if any.
    pub action: Option<Action>,
    /// The user clicked or began dragging on a document that is not active.
    pub activate: bool,
}

/// Shows the canvas. Only an `active` document's canvas responds to its tool. The primary button
/// on any other only makes it active; the view can still be zoomed and panned.
pub fn show(
    ui: &mut egui::Ui,
    mode: ToolMode,
    view: &mut DocumentView,
    document: &Document,
    active: bool,
) -> CanvasOutput {
    let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
    let view_center = response.rect.center();
    let document_size = document_size(document);
    view.set_canvas_rect(response.rect, document);
    view.follow_document_rotation(document);

    handle_zoom(ui, &response, view_center, &mut view.viewport);
    let activate =
        !active && (response.clicked() || response.drag_started_by(PointerButton::Primary));
    if response.drag_started_by(PointerButton::Primary) && activate {
        view.ignore_primary_until_release = true;
    }
    if view.ignore_primary_until_release && !ui.input(|input| input.pointer.primary_down()) {
        view.ignore_primary_until_release = false;
    }
    let transform = view.viewport.transform(view_center, document_size);
    let action = if active && !view.ignore_primary_until_release {
        handle_tool(ui, &response, mode, transform, view, document)
    } else {
        None
    };
    // In every mode a secondary click abandons the new object being placed, and a secondary
    // drag pans. Done after the tool so its cursor wins.
    if active && response.clicked_by(PointerButton::Secondary) {
        view.cancel_new_object();
    }
    drag_pan(ui, &response, &mut view.viewport, PointerButton::Secondary);

    let transform = view.viewport.transform(view_center, document_size);
    paint(&painter, &response, mode, transform, view, document);
    CanvasOutput { action, activate }
}

/// Lets the selection and then the tool respond to the pointer, returning the document action
/// the user completed, if any.
fn handle_tool(
    ui: &mut egui::Ui,
    response: &Response,
    mode: ToolMode,
    transform: DocumentTransform,
    view: &mut DocumentView,
    document: &Document,
) -> Option<Action> {
    // Dragging the active object, its points or its resize handles takes priority over
    // every tool.
    let selection_input = handle_selection(ui, response, transform, document, &mut view.selection);
    let action = match selection_input {
        SelectionInput::Handled(action) => action,
        SelectionInput::NotHandled => match mode {
            ToolMode::Pan => {
                handle_pan(ui, response, &mut view.viewport);
                None
            }
            ToolMode::Rotate => handle_rotate(ui, response, transform, document, view),
            ToolMode::Scale => {
                handle_scale(ui, response, transform, document, &mut view.scale_tool)
            }
            ToolMode::Measure => {
                handle_measure(ui, response, transform, document, &mut view.measure_tool)
            }
            ToolMode::Area => handle_area(ui, response, transform, document, &mut view.area_tool),
            ToolMode::Route => {
                handle_route(ui, response, transform, document, &mut view.route_tool)
            }
            ToolMode::Circle => {
                handle_circle(ui, response, transform, document, &mut view.circle_tool)
            }
            ToolMode::Grid => handle_grid(ui, response, transform, document, view),
            ToolMode::Origin => handle_origin(ui, response, transform, document),
            ToolMode::DrawLine => {
                handle_draw_line(ui, response, transform, document, &mut view.line_tool)
            }
        },
    };
    // Adding a new object and editing the active one at the same time would be confusing.
    if view.is_placing_new_object() {
        view.selection.select(None);
    }
    if mode != ToolMode::Grid {
        view.grid_tool.set_hovered(None);
    }
    if !view.selection.is_dragging()
        && !response.dragged()
        && let Some(grip) = response
            .hover_pos()
            .and_then(|pointer| drag_grip_at(transform, document, &view.selection, pointer))
    {
        ui.set_cursor_icon(grip_cursor(grip, false, transform.image_axes()));
    }
    action
}

/// Draws the document and what is on it: the image, grids, drawn shapes, areas, then the lines
/// grids align to, then tool overlays.
fn paint(
    painter: &egui::Painter,
    response: &Response,
    mode: ToolMode,
    transform: DocumentTransform,
    view: &DocumentView,
    document: &Document,
) {
    paint_document(painter, transform, &view.image);
    paint_grids(painter, transform, document, &view.selection);
    paint_shapes(painter, transform, document, &view.selection);
    paint_areas(painter, transform, document, &view.selection);
    paint_circles(painter, transform, document, &view.selection);
    paint_routes(painter, transform, document, &view.selection);
    paint_measurements(painter, transform, document, &view.selection);
    match mode {
        ToolMode::Scale => {
            let points = view.scale_tool.points(document.calibration());
            paint_scale_markers(painter, transform, &points, view.scale_tool.method());
        }
        ToolMode::Grid => {
            if let Some(points) = document.calibration().points() {
                paint_scale_markers(painter, transform, points.points(), points.method());
            }
        }
        ToolMode::Pan
        | ToolMode::Rotate
        | ToolMode::Measure
        | ToolMode::Area
        | ToolMode::Route
        | ToolMode::Circle
        | ToolMode::Origin
        | ToolMode::DrawLine => {}
    }
    paint_active_grid_source(painter, transform, document, &view.selection);
    let scale = document.calibration().scale().ok();
    let calibration_unit = document.calibration().unit();
    match mode {
        ToolMode::Rotate => {
            paint_rotate_handle(
                painter,
                transform.image_to_screen(document.origin()),
                view.viewport.rotation_radians(),
            );
        }
        ToolMode::Origin => paint_origin(painter, transform, document.origin()),
        ToolMode::Measure => {
            if let Some(start) = view.measure_tool.pending_start() {
                let style = view.measure_tool.settings.style(calibration_unit);
                paint_pending_measurement(
                    painter,
                    transform,
                    start,
                    style.line.color,
                    response.hover_pos(),
                );
            }
        }
        ToolMode::Area => {
            paint_pending_outline(
                painter,
                transform,
                scale,
                &view.area_tool.outline,
                true,
                view.area_tool.settings.style(calibration_unit),
                response.hover_pos(),
            );
        }
        ToolMode::Route => {
            paint_pending_outline(
                painter,
                transform,
                scale,
                &view.route_tool.outline,
                false,
                view.route_tool.settings.style(calibration_unit),
                response.hover_pos(),
            );
        }
        ToolMode::Circle => {
            paint_pending_circle(
                painter,
                transform,
                document,
                &view.circle_tool,
                response.hover_pos(),
            );
        }
        ToolMode::DrawLine => {
            paint_pending_outline(
                painter,
                transform,
                scale,
                &view.line_tool.outline,
                true,
                view.line_tool.settings.style(calibration_unit),
                response.hover_pos(),
            );
        }
        ToolMode::Grid => {
            if let Some(source) = view.grid_tool.hovered() {
                paint_highlighted_source(painter, transform, document, &view.selection, source);
            }
        }
        ToolMode::Pan | ToolMode::Scale => {}
    }
    if let Some(bounds) = view.selection.active_bounds(document) {
        paint_selection(painter, transform, bounds);
    }
}

/// Highlights the alignable line under the pointer; a click on it adds a grid.
fn handle_grid(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
    view: &mut DocumentView,
) -> Option<Action> {
    let candidates = view.grid_tool.candidate_lines(document, &view.selection);
    let segments: Vec<(Pos2, Pos2)> = candidates
        .iter()
        .map(|&(_, start, end)| {
            (
                transform.image_to_screen(start),
                transform.image_to_screen(end),
            )
        })
        .collect();
    let source_at = |position: Pos2| {
        segment_at(
            &segments,
            position,
            LINE_HOVER_TOLERANCE,
            LINE_END_EXCLUSION,
        )
        .map(|index| candidates[index].0)
    };

    let hovered = response.hover_pos().and_then(source_at);
    view.grid_tool.set_hovered(hovered);
    if hovered.is_some() {
        ui.set_cursor_icon(CursorIcon::PointingHand);
    }

    let clicked = response
        .clicked()
        .then(|| response.interact_pointer_pos())
        .flatten()?;
    add_grid(document, source_at(clicked)?)
}

/// Whether the active object's grips are handling the primary button.
enum SelectionInput {
    /// A drag of the object, a point or a resize handle is in progress (or just ended, with
    /// its action), or a point or resize handle was clicked; tools must ignore input.
    Handled(Option<Action>),
    NotHandled,
}

/// Dragging the active object, its points or its resize handles, and clearing the selection
/// when the user clicks outside its bounding box. Runs in every tool mode.
fn handle_selection(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
    selection: &mut Selection,
) -> SelectionInput {
    if selection.active().is_none() {
        return SelectionInput::NotHandled;
    }
    let Some(bounds) = selection.active_bounds(document) else {
        // Objects without a selection box (grids cover the whole document): any click
        // on the canvas counts as outside.
        if response.clicked() {
            selection.select(None);
        }
        return SelectionInput::NotHandled;
    };

    if response.drag_started_by(PointerButton::Primary)
        && let Some(origin) = press_origin(ui)
        && let Some(grip) = drag_grip_at(transform, document, selection, origin)
    {
        selection.begin_drag(document, grip, transform.screen_to_image(origin));
    }

    if selection.is_dragging() {
        if response.dragged_by(PointerButton::Primary)
            && let Some(pointer) = response.interact_pointer_pos()
        {
            selection.drag_to(document, transform.screen_to_image(pointer));
        }
        if let Some(grip) = selection.dragged_grip() {
            ui.set_cursor_icon(grip_cursor(grip, true, transform.image_axes()));
        }
        let action = response
            .drag_stopped_by(PointerButton::Primary)
            .then(|| selection.end_drag(document))
            .flatten();
        return SelectionInput::Handled(action);
    }

    if response.clicked()
        && let Some(position) = response.interact_pointer_pos()
    {
        // A grip is for dragging: a click that did not move must not place a point there.
        if grip_at(transform, document, selection, position).is_some() {
            return SelectionInput::Handled(None);
        }
        let margin = SELECTION_PADDING + RESIZE_HANDLE_SIZE / 2.0;
        if !box_contains(transform, bounds, margin, position) {
            selection.select(None);
        }
    }
    SelectionInput::NotHandled
}

/// Whether screen `position` is inside `bounds` grown by `margin` screen points.
fn box_contains(transform: DocumentTransform, bounds: Bounds, margin: f32, position: Pos2) -> bool {
    bounds
        .expanded(transform.screen_to_image_length(margin))
        .contains(transform.screen_to_image(position))
}

/// What a drag from screen `position` would hold: a point or resize handle of the active
/// object if there is one, otherwise the whole object if inside its selection box.
fn drag_grip_at(
    transform: DocumentTransform,
    document: &Document,
    selection: &Selection,
    position: Pos2,
) -> Option<Grip> {
    let bounds = selection.active_bounds(document)?;
    grip_at(transform, document, selection, position).or_else(|| {
        box_contains(transform, bounds, SELECTION_PADDING, position).then_some(Grip::Whole)
    })
}

/// The point or resize handle of the active object under screen `position`: the nearer of its nearest
/// point (within [`POINT_GRAB_RADIUS`]) and its nearest resize handle (within
/// [`RESIZE_HANDLE_GRAB_RADIUS`]).
fn grip_at(
    transform: DocumentTransform,
    document: &Document,
    selection: &Selection,
    position: Pos2,
) -> Option<Grip> {
    let bounds = selection.active_bounds(document)?;
    let points: Vec<Pos2> = selection
        .active_points(document)
        .into_iter()
        .map(|point| transform.image_to_screen(point))
        .collect();
    let point = nearest_within(&points, position, POINT_GRAB_RADIUS)
        .map(|index| (Grip::Point(index), points[index].distance(position)));
    let handle = resize_handle_at(transform, bounds, position)
        .map(|(handle, at)| (Grip::Bounds(handle), at.distance(position)));
    [point, handle]
        .into_iter()
        .flatten()
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(grip, _)| grip)
}

/// The resize handle of `bounds` under screen `position`, if any, with its position.
fn resize_handle_at(
    transform: DocumentTransform,
    bounds: Bounds,
    position: Pos2,
) -> Option<(BoundsHandle, Pos2)> {
    let handles = resize_handle_positions(transform.bounds_corners(bounds, SELECTION_PADDING));
    let positions = handles.map(|(_, position)| position);
    nearest_within(&positions, position, RESIZE_HANDLE_GRAB_RADIUS).map(|index| handles[index])
}

/// Screen positions of the eight resize handles of a selection box with the given
/// corners (top-left, top-right, bottom-right, bottom-left).
fn resize_handle_positions(corners: [Pos2; 4]) -> [(BoundsHandle, Pos2); 8] {
    let [top_left, top_right, bottom_right, bottom_left] = corners;
    let mid = |a: Pos2, b: Pos2| a.lerp(b, 0.5);
    [
        (BoundsHandle::TopLeft, top_left),
        (BoundsHandle::Top, mid(top_left, top_right)),
        (BoundsHandle::TopRight, top_right),
        (BoundsHandle::Right, mid(top_right, bottom_right)),
        (BoundsHandle::BottomRight, bottom_right),
        (BoundsHandle::Bottom, mid(bottom_right, bottom_left)),
        (BoundsHandle::BottomLeft, bottom_left),
        (BoundsHandle::Left, mid(bottom_left, top_left)),
    ]
}

/// Dashed purple box around the active object, with a square handle at each corner and
/// edge midpoint.
fn paint_selection(painter: &egui::Painter, transform: DocumentTransform, bounds: Bounds) {
    let corners = transform.bounds_corners(bounds, SELECTION_PADDING);
    let mut outline = corners.to_vec();
    outline.push(corners[0]);
    painter.extend(Shape::dashed_line(
        &outline,
        SELECTION_STROKE,
        DASH_LENGTH,
        DASH_GAP,
    ));
    for (_, position) in resize_handle_positions(corners) {
        let handle = Rect::from_center_size(position, Vec2::splat(RESIZE_HANDLE_SIZE));
        painter.rect_filled(handle, 0.0, SELECTION_COLOR);
    }
}

/// Zooms with the wheel or pinch while the pointer is over the canvas, in every mode,
/// keeping the document point under the pointer fixed on screen.
fn handle_zoom(ui: &egui::Ui, response: &Response, view_center: Pos2, viewport: &mut Viewport) {
    let Some(pointer) = response.hover_pos() else {
        return;
    };
    let (scroll, pinch) = ui.input(|input| (input.smooth_scroll_delta().y, input.zoom_delta()));
    let factor = pinch * (scroll * SCROLL_ZOOM_SPEED).exp();
    if factor != 1.0 {
        viewport.zoom_about(view_center, pointer, factor);
    }
}

fn handle_pan(ui: &egui::Ui, response: &Response, viewport: &mut Viewport) {
    if !drag_pan(ui, response, viewport, PointerButton::Primary) && response.hovered() {
        ui.set_cursor_icon(CursorIcon::Grab);
    }
}

/// Pans the view while `button` is dragging on the canvas. Returns whether it did.
fn drag_pan(
    ui: &egui::Ui,
    response: &Response,
    viewport: &mut Viewport,
    button: PointerButton,
) -> bool {
    if !response.dragged_by(button) {
        return false;
    }
    viewport.pan_by(response.drag_delta());
    ui.set_cursor_icon(CursorIcon::Grabbing);
    true
}

fn handle_rotate(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
    view: &mut DocumentView,
) -> Option<Action> {
    // The view rotates about the document origin, which the arrow starts from.
    let center = transform.image_to_screen(document.origin());
    let document_size = document_size(document);
    let rotation = view.viewport.rotation_radians();

    if response.drag_started_by(PointerButton::Primary) {
        view.is_dragging_rotate_handle = press_origin(ui)
            .is_some_and(|press| rotate_handle::is_over_tip(center, rotation, press));
    }

    if view.is_dragging_rotate_handle {
        if let Some(radians) = response
            .interact_pointer_pos()
            .and_then(|pointer| rotate_handle::rotation_towards(center, pointer))
        {
            view.viewport
                .rotate_about(radians.to_degrees(), document.origin(), document_size);
        }
        ui.set_cursor_icon(CursorIcon::Grabbing);
    } else if response
        .hover_pos()
        .is_some_and(|pointer| rotate_handle::is_over_tip(center, rotation, pointer))
    {
        ui.set_cursor_icon(CursorIcon::Grab);
    }

    // The rotation is committed once, when the drag ends.
    let finished = response.drag_stopped_by(PointerButton::Primary)
        && std::mem::take(&mut view.is_dragging_rotate_handle);
    finished.then(|| view.rotation_action(document)).flatten()
}

/// Pointer input relevant to tools that place points by clicking and move them by
/// dragging. Marker indices refer to the slice of screen positions it was read with.
struct PointGesture {
    /// A drag began on this marker this frame.
    grabbed: Option<usize>,
    /// The pointer position while a drag is in progress.
    drag_position: Option<Pos2>,
    /// A drag ended this frame.
    released: bool,
    /// A click (press and release without dragging) happened here this frame.
    clicked: Option<Pos2>,
    /// The marker under the hovering pointer.
    hovered: Option<usize>,
}

impl PointGesture {
    fn read(ui: &egui::Ui, response: &Response, markers: &[Pos2]) -> Self {
        let marker_at = |position| nearest_within(markers, position, POINT_GRAB_RADIUS);
        Self {
            grabbed: response
                .drag_started_by(PointerButton::Primary)
                .then(|| press_origin(ui).and_then(marker_at))
                .flatten(),
            drag_position: response
                .dragged_by(PointerButton::Primary)
                .then(|| response.interact_pointer_pos())
                .flatten(),
            released: response.drag_stopped_by(PointerButton::Primary),
            clicked: response
                .clicked()
                .then(|| response.interact_pointer_pos())
                .flatten(),
            hovered: response.hover_pos().and_then(marker_at),
        }
    }

    /// Grabbing hand while dragging, open hand over a grabbable marker, otherwise a
    /// crosshair if clicking would place a point.
    fn update_cursor(
        &self,
        ui: &egui::Ui,
        response: &Response,
        is_dragging: bool,
        can_grab: bool,
        can_place: bool,
    ) {
        if is_dragging {
            ui.set_cursor_icon(CursorIcon::Grabbing);
        } else if can_grab && self.hovered.is_some() {
            ui.set_cursor_icon(CursorIcon::Grab);
        } else if can_place && response.hovered() {
            ui.set_cursor_icon(CursorIcon::Crosshair);
        }
    }
}

fn handle_scale(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
    tool: &mut ScaleTool,
) -> Option<Action> {
    let calibration = document.calibration();
    let is_placing = tool.is_placing(calibration);
    let markers: Vec<Pos2> = tool
        .points(calibration)
        .into_iter()
        .map(|point| transform.image_to_screen(point))
        .collect();
    let gesture = PointGesture::read(ui, response, &markers);

    if !is_placing && let Some(index) = gesture.grabbed {
        tool.begin_drag(calibration, index);
    }
    if tool.is_dragging()
        && let Some(position) = gesture.drag_position
    {
        tool.drag_to(document.clamp(transform.screen_to_image(position)));
    }
    gesture.update_cursor(ui, response, tool.is_dragging(), !is_placing, is_placing);

    if gesture.released {
        return tool.end_drag();
    }
    if is_placing && let Some(position) = gesture.clicked {
        let point = transform.screen_to_image(position);
        if document.contains(point) {
            return tool.place(calibration, point);
        }
    }
    None
}

fn handle_measure(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
    tool: &mut MeasureTool,
) -> Option<Action> {
    let gesture = PointGesture::read(ui, response, &[]);
    gesture.update_cursor(ui, response, false, false, true);

    if let Some(position) = gesture.clicked {
        let point = transform.screen_to_image(position);
        if document.contains(point) {
            return tool.place(point, document.calibration().unit());
        }
    }
    None
}

/// The first click places a circle's centre, inside the document; the second, anywhere,
/// sets its radius and adds it.
fn handle_circle(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
    tool: &mut CircleTool,
) -> Option<Action> {
    let gesture = PointGesture::read(ui, response, &[]);
    gesture.update_cursor(ui, response, false, false, true);

    let point = transform.screen_to_image(gesture.clicked?);
    tool.click(
        point,
        document.contains(point),
        document.calibration().unit(),
    )
}

/// Each click places the next corner of an area. Clicking the first point closes the
/// outline (once it has three points); clicking the last point removes it.
fn handle_area(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
    tool: &mut AreaTool,
) -> Option<Action> {
    let (point, hit) = outline_click(ui, response, transform, document, &tool.outline, true)?;
    tool.click(point, hit, document.calibration().unit())
}

/// Each click places the next point of a route; double-clicking the last point finishes it,
/// and clicking the last point once removes it. A route is never closed.
fn handle_route(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
    tool: &mut RouteTool,
) -> Option<Action> {
    let (point, hit) = outline_click(ui, response, transform, document, &tool.outline, false)?;
    tool.click(
        point,
        hit,
        response.double_clicked(),
        document.calibration().unit(),
    )
}

/// Each click places the next point of a line. Clicking the first point joins it up into a
/// closed shape (once it has three points); double-clicking the last point finishes it
/// open; clicking the last point removes it.
fn handle_draw_line(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
    tool: &mut LineTool,
) -> Option<Action> {
    let (point, hit) = outline_click(ui, response, transform, document, &tool.outline, true)?;
    tool.click(
        point,
        hit,
        response.double_clicked(),
        document.calibration().unit(),
    )
}

/// Updates the cursor for a tool placing the points of `outline`, and returns the image
/// point of a click this frame that the tool should act on, with the placed point it landed
/// on, if any. Clicks outside the document count only if they land on a placed point. Only a
/// `closable` outline can be finished on its first point.
fn outline_click(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
    outline: &PendingOutline,
    closable: bool,
) -> Option<(Point, Option<PointHit>)> {
    let on_screen = to_screen(transform, outline.points());
    let hit_at = |position| PendingOutline::hit_at(&on_screen, position, POINT_GRAB_RADIUS);
    match response.hover_pos().and_then(hit_at) {
        Some(PointHit::Last) => ui.set_cursor_icon(CursorIcon::PointingHand),
        Some(PointHit::First) if closable && outline.can_close() => {
            ui.set_cursor_icon(CursorIcon::PointingHand)
        }
        _ if response.hovered() => ui.set_cursor_icon(CursorIcon::Crosshair),
        _ => {}
    }

    let clicked = response
        .clicked()
        .then(|| response.interact_pointer_pos())
        .flatten()?;
    let hit = hit_at(clicked);
    let point = transform.screen_to_image(clicked);
    (hit.is_some() || document.contains(point)).then_some((point, hit))
}

/// A click anywhere on the image moves the document origin there.
fn handle_origin(
    ui: &egui::Ui,
    response: &Response,
    transform: DocumentTransform,
    document: &Document,
) -> Option<Action> {
    let gesture = PointGesture::read(ui, response, &[]);
    gesture.update_cursor(ui, response, false, false, true);

    let point = transform.screen_to_image(gesture.clicked?);
    (document.contains(point) && point != document.origin()).then_some(Action::SetOrigin(point))
}

fn press_origin(ui: &egui::Ui) -> Option<Pos2> {
    ui.input(|input| input.pointer.press_origin())
}

fn paint_document(painter: &egui::Painter, transform: DocumentTransform, image: &ImageTextures) {
    image.paint(painter, transform);

    // The outline's centre line sits half a stroke outside the document, so the whole
    // stroke lies around the document rather than on top of it.
    let outline = transform.corners_outset(OUTLINE_STROKE.width / 2.0);
    painter.add(Shape::closed_line(outline.to_vec(), OUTLINE_STROKE));
}

fn paint_rotate_handle(painter: &egui::Painter, center: Pos2, rotation_radians: f32) {
    let tip = rotate_handle::tip(center, rotation_radians);
    painter.arrow(center, tip - center, ARROW_STROKE);
    painter.circle_stroke(tip, rotate_handle::GRAB_RADIUS, ARROW_STROKE);
}

/// Draws the calibration lines (where both ends are placed) and a marker per point.
fn paint_scale_markers(
    painter: &egui::Painter,
    transform: DocumentTransform,
    points: &[Point],
    method: CalibrationMethod,
) {
    let positions: Vec<Pos2> = points
        .iter()
        .map(|&point| transform.image_to_screen(point))
        .collect();

    for &line in method.lines() {
        let Some((start, end)) = method.line_endpoints(line) else {
            continue;
        };
        if let (Some(&start), Some(&end)) = (positions.get(start), positions.get(end)) {
            paint_labelled_line(painter, start, end, SCALE_STROKE, line.to_string());
        }
    }

    for (index, &position) in positions.iter().enumerate() {
        paint_scale_point(painter, transform, position, index + 1);
    }
}

/// A calibration point marker: circle, crosshair aligned with the image axes, and number.
fn paint_scale_point(
    painter: &egui::Painter,
    transform: DocumentTransform,
    position: Pos2,
    number: usize,
) {
    let [x_axis, y_axis] = transform.image_axes();
    paint_crosshair(
        painter,
        transform,
        position,
        SCALE_MARKER_RADIUS,
        CROSSHAIR_HALF_LENGTH,
        SCALE_STROKE,
    );
    let label_position =
        position + (x_axis + y_axis).normalized() * (LABEL_OFFSET + SCALE_MARKER_RADIUS);
    paint_label(
        painter,
        label_position,
        number.to_string(),
        SCALE_STROKE.color,
    );
}

/// A circle with a cross through it, at a fixed screen size. The cross's arms follow the
/// image axes, so they turn with the view rotation.
fn paint_crosshair(
    painter: &egui::Painter,
    transform: DocumentTransform,
    position: Pos2,
    radius: f32,
    arm_length: f32,
    stroke: Stroke,
) {
    painter.circle_stroke(position, radius, stroke);
    for axis in transform.image_axes() {
        let arm = axis * arm_length;
        painter.line_segment([position - arm, position + arm], stroke);
    }
}

/// Marks the document origin (shown only in Origin mode).
fn paint_origin(painter: &egui::Painter, transform: DocumentTransform, origin: Point) {
    paint_crosshair(
        painter,
        transform,
        transform.image_to_screen(origin),
        ORIGIN_CIRCLE_DIAMETER / 2.0,
        ORIGIN_CROSS_LENGTH / 2.0,
        ORIGIN_STROKE,
    );
}

/// The image-space ends of a grid alignment source as currently displayed.
fn source_segment(
    document: &Document,
    selection: &Selection,
    source: GridSource,
) -> Option<(Point, Point)> {
    match source {
        GridSource::ScaleLine(line) => document
            .calibration()
            .points()
            .and_then(|points| points.line(line)),
        GridSource::Measurement(id) => {
            let stored = &document.measurements()[document.measurement_index(id)?];
            let measurement = selection.displayed(id, stored);
            Some((measurement.start(), measurement.end()))
        }
    }
}

/// Always shows the scale line the active grid is aligned to, even in modes that hide
/// scale lines. (Measurements are drawn in every mode already.)
fn paint_active_grid_source(
    painter: &egui::Painter,
    transform: DocumentTransform,
    document: &Document,
    selection: &Selection,
) {
    let Some(index) = selection.active().and_then(|id| document.grid_index(id)) else {
        return;
    };
    let GridSource::ScaleLine(line) = document.grids()[index].source() else {
        return;
    };
    let Some(points) = document.calibration().points() else {
        return;
    };
    let (Some((start_index, end_index)), Some((start, end))) =
        (points.method().line_endpoints(line), points.line(line))
    else {
        return;
    };
    let [start, end] = [start, end].map(|point| transform.image_to_screen(point));
    paint_labelled_line(painter, start, end, SCALE_STROKE, line.to_string());
    paint_scale_point(painter, transform, start, start_index + 1);
    paint_scale_point(painter, transform, end, end_index + 1);
}

/// Highlights the line the grid tool would align a new grid to.
fn paint_highlighted_source(
    painter: &egui::Painter,
    transform: DocumentTransform,
    document: &Document,
    selection: &Selection,
    source: GridSource,
) {
    if let Some((start, end)) = source_segment(document, selection, source) {
        painter.line_segment(
            [
                transform.image_to_screen(start),
                transform.image_to_screen(end),
            ],
            HIGHLIGHT_STROKE,
        );
    }
}

/// Draws every measurement as a labelled line in its style, with a handle at each end.
fn paint_measurements(
    painter: &egui::Painter,
    transform: DocumentTransform,
    document: &Document,
    selection: &Selection,
) {
    for (index, stored) in document.measurements().iter().enumerate() {
        let measurement = selection.displayed(stored.id(), stored);
        let [start, end] =
            Endpoint::ALL.map(|endpoint| transform.image_to_screen(measurement.point(endpoint)));
        let label = match measurement.distance(document.calibration()) {
            Ok(distance) => format!(
                "{}: {} {}",
                index + 1,
                format_length(distance),
                measurement.unit()
            ),
            Err(_) => (index + 1).to_string(),
        };
        let line = measurement.line();
        let color = to_color32(line.color);
        paint_line(painter, line, &[start, end], false);
        paint_line_label(painter, start, end, label, color);
        for position in [start, end] {
            paint_point_handle(painter, position, color);
        }
    }
}

/// Draws the placed start of a new measurement and a dashed line to the pointer.
fn paint_pending_measurement(
    painter: &egui::Painter,
    transform: DocumentTransform,
    start: Point,
    rgb: gridtool::color::Rgb,
    pointer: Option<Pos2>,
) {
    let color = to_color32(rgb);
    let start = transform.image_to_screen(start);
    if let Some(pointer) = pointer {
        painter.extend(Shape::dashed_line(
            &[start, pointer],
            Stroke::new(PENDING_LINE_WIDTH, color),
            DASH_LENGTH,
            DASH_GAP,
        ));
    }
    paint_point_handle(painter, start, color);
}

/// Draws every area as an outline in its line and fill styles, with a handle at each corner
/// and its area written at its centre, in its line colour.
fn paint_areas(
    painter: &egui::Painter,
    transform: DocumentTransform,
    document: &Document,
    selection: &Selection,
) {
    let scale = document.calibration().scale().ok();
    for (index, stored) in document.areas().iter().enumerate() {
        let area = selection.displayed_area(stored.id(), stored);
        let color = to_color32(area.line().color);
        let on_screen = to_screen(transform, area.points());
        paint_fill(
            painter,
            transform,
            scale,
            area.stored_fill(),
            area.stored_fill().drawn_color(area.line().color),
            area.points(),
            &on_screen,
        );
        paint_line(painter, area.line(), &on_screen, true);
        for &position in &on_screen {
            paint_point_handle(painter, position, color);
        }
        let label = match area.area(document.calibration()) {
            Ok(value) => format!(
                "{}: {} {}",
                index + 1,
                format_length(value),
                area.unit().area_symbol()
            ),
            Err(_) => (index + 1).to_string(),
        };
        paint_label(
            painter,
            transform.image_to_screen(area.center()),
            label,
            color,
        );
    }
}

/// How many straight edges to draw a circle of `screen_radius` points with: enough that the
/// edges cannot be seen.
fn circle_segments(screen_radius: f32) -> usize {
    ((screen_radius * 0.75) as usize).clamp(32, 256)
}

/// The width of the dashed line from a circle's centre to its rim point.
const RADIUS_LINE_WIDTH: f32 = 1.0;

/// Draws `circle` in its fill and line styles, a thin dashed line from its centre to its rim
/// point with the radius written beside its middle (when there is a scale), and handles at
/// the centre and rim point. Returns the screen position of the centre.
fn paint_circle(
    painter: &egui::Painter,
    transform: DocumentTransform,
    calibration: &Calibration,
    circle: &Circle,
) -> Pos2 {
    let center = transform.image_to_screen(circle.center());
    let rim = transform.image_to_screen(circle.rim());
    let points = circle.outline_with(circle_segments(center.distance(rim)));
    let on_screen = to_screen(transform, &points);
    let line = circle.line();
    let fill = circle.stored_fill();
    paint_fill(
        painter,
        transform,
        calibration.scale().ok(),
        fill,
        fill.drawn_color(line.color),
        &points,
        &on_screen,
    );
    paint_line(painter, line, &on_screen, true);
    let color = to_color32(line.color);
    painter.extend(Shape::dashed_line(
        &[center, rim],
        Stroke::new(RADIUS_LINE_WIDTH, color),
        DASH_LENGTH,
        DASH_GAP,
    ));
    if let Ok(radius) = circle.radius_length(calibration) {
        let text = format!("r {} {}", format_length(radius), circle.unit());
        paint_line_label(painter, center, rim, text, color);
    }
    paint_point_handle(painter, center, color);
    paint_point_handle(painter, rim, color);
    center
}

/// Draws every circle with its number and area written at its centre, in its line colour.
/// Without a scale only the number is written.
fn paint_circles(
    painter: &egui::Painter,
    transform: DocumentTransform,
    document: &Document,
    selection: &Selection,
) {
    let calibration = document.calibration();
    for (index, stored) in document.circles().iter().enumerate() {
        let circle = selection.displayed_circle(stored.id(), stored);
        let center = paint_circle(painter, transform, calibration, &circle);
        let label = match circle.area(calibration) {
            Ok(area) => format!(
                "{}: {} {}",
                index + 1,
                format_length(area),
                circle.unit().area_symbol(),
            ),
            Err(_) => (index + 1).to_string(),
        };
        paint_label(painter, center, label, to_color32(circle.line().color));
    }
}

/// Draws the centre of a circle being placed and, while the pointer is over the canvas, the
/// circle through the pointer, drawn as a finished one is with its rim point at the pointer,
/// and its area written at the centre.
fn paint_pending_circle(
    painter: &egui::Painter,
    transform: DocumentTransform,
    document: &Document,
    tool: &CircleTool,
    pointer: Option<Pos2>,
) {
    let Some(center) = tool.pending_center() else {
        return;
    };
    let calibration = document.calibration();
    let unit = calibration.unit();
    let color = to_color32(tool.settings.style(unit).line.color);
    let center_on_screen = transform.image_to_screen(center);
    let preview =
        pointer.and_then(|pointer| tool.preview(transform.screen_to_image(pointer), unit));
    if let Some(circle) = preview {
        paint_circle(painter, transform, calibration, &circle);
        if let Ok(area) = circle.area(calibration) {
            let text = format!("{} {}", format_length(area), circle.unit().area_symbol());
            paint_label(painter, center_on_screen, text, color);
        }
    }
    paint_point_handle(painter, center_on_screen, color);
}

/// Draws every route as a line through its points in its line style, with a handle at each
/// point, each segment's length beside its middle, and the route's number and total length
/// beyond its end, in its line colour. Without a scale only the number is written.
fn paint_routes(
    painter: &egui::Painter,
    transform: DocumentTransform,
    document: &Document,
    selection: &Selection,
) {
    for (index, stored) in document.routes().iter().enumerate() {
        let route = selection.displayed_route(stored.id(), stored);
        let line = route.line();
        let color = to_color32(line.color);
        let on_screen = to_screen(transform, route.points());
        paint_line(painter, line, &on_screen, false);
        for &position in &on_screen {
            paint_point_handle(painter, position, color);
        }
        let lengths = route.segment_lengths(document.calibration()).ok();
        if let Some(lengths) = &lengths {
            for (pair, length) in on_screen.windows(2).zip(lengths) {
                paint_line_label(painter, pair[0], pair[1], format_length(*length), color);
            }
        }
        let total = match lengths {
            Some(lengths) => format!(
                "{}: {} {}",
                index + 1,
                format_length(lengths.iter().sum()),
                route.unit()
            ),
            None => (index + 1).to_string(),
        };
        if let [.., before, end] = on_screen[..] {
            paint_end_label(painter, before, end, total, color);
        }
    }
}

/// Writes `label` just beyond `end`, the end of a line arriving from `before`, so that it
/// reads on from the line instead of covering it.
fn paint_end_label(painter: &egui::Painter, before: Pos2, end: Pos2, text: String, color: Color32) {
    let direction = (end - before).normalized();
    let align = |component: f32| {
        if component > 0.4 {
            egui::Align::Min
        } else if component < -0.4 {
            egui::Align::Max
        } else {
            egui::Align::Center
        }
    };
    painter.text(
        end + direction * LABEL_OFFSET,
        Align2([align(direction.x), align(direction.y)]),
        text,
        FontId::proportional(LABEL_FONT_SIZE),
        color,
    );
}

/// Draws an outline being placed: the points so far joined by a line in `style`, and a
/// dashed line on to the pointer. Over the first point of a `closable` outline, once it can
/// be closed, the outline is shown closed and filled, as it will be drawn.
fn paint_pending_outline(
    painter: &egui::Painter,
    transform: DocumentTransform,
    scale: Option<Scale>,
    outline: &PendingOutline,
    closable: bool,
    style: ObjectStyle,
    pointer: Option<Pos2>,
) {
    let points = outline.points();
    let on_screen = to_screen(transform, points);
    let (Some(&first), Some(&last)) = (on_screen.first(), on_screen.last()) else {
        return;
    };
    let stroke = Stroke::new(PENDING_LINE_WIDTH, to_color32(style.line.color));
    let can_close = closable && outline.can_close();
    let closing = can_close
        && pointer
            .and_then(|pointer| PendingOutline::hit_at(&on_screen, pointer, POINT_GRAB_RADIUS))
            == Some(PointHit::First);

    if closing {
        if let Some(fill) = style.fill {
            let color = fill.drawn_color(style.line.color);
            paint_fill(painter, transform, scale, fill, color, points, &on_screen);
        }
        paint_line(painter, style.line, &on_screen, true);
    } else {
        paint_line(painter, style.line, &on_screen, false);
        if let Some(pointer) = pointer {
            painter.extend(Shape::dashed_line(
                &[last, pointer],
                stroke,
                DASH_LENGTH,
                DASH_GAP,
            ));
        }
    }
    for &position in &on_screen {
        paint_point_handle(painter, position, stroke.color);
    }
    if can_close {
        painter.circle_stroke(first, CLOSE_TARGET_RADIUS, stroke);
    }
}

/// Fills the outline through `points` (image coordinates, drawn at `on_screen`) with
/// `color`. Concave outlines are triangulated.
pub fn fill_outline(painter: &egui::Painter, points: &[Point], on_screen: &[Pos2], color: Color32) {
    let mut mesh = egui::Mesh::default();
    for &position in on_screen {
        mesh.colored_vertex(position, color);
    }
    for triangle in polygon::triangulate(points) {
        let [a, b, c] = triangle.map(|index| index as u32);
        mesh.add_triangle(a, b, c);
    }
    painter.add(mesh);
}

pub fn to_screen(transform: DocumentTransform, points: &[Point]) -> Vec<Pos2> {
    points
        .iter()
        .map(|&point| transform.image_to_screen(point))
        .collect()
}

/// A measurement end, area corner or point of the active drawn shape.
pub fn paint_point_handle(painter: &egui::Painter, position: Pos2, color: Color32) {
    painter.circle_filled(position, POINT_HANDLE_RADIUS, color);
}

/// Draws a line with `label` beside its midpoint.
fn paint_labelled_line(
    painter: &egui::Painter,
    start: Pos2,
    end: Pos2,
    stroke: Stroke,
    label: String,
) {
    painter.line_segment([start, end], stroke);
    paint_line_label(painter, start, end, label, stroke.color);
}

/// Writes `label` beside the midpoint of the line from `start` to `end`.
fn paint_line_label(
    painter: &egui::Painter,
    start: Pos2,
    end: Pos2,
    label: String,
    color: Color32,
) {
    let normal = (end - start).normalized().rot90();
    paint_label(
        painter,
        start.lerp(end, 0.5) + normal * LABEL_OFFSET,
        label,
        color,
    );
}

fn paint_label(painter: &egui::Painter, position: Pos2, text: String, color: Color32) {
    painter.text(
        position,
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(LABEL_FONT_SIZE),
        color,
    );
}

/// Headless tests that feed raw pointer events through a real egui context.
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, RawInput};
    use gridtool::imaging::DecodedImage;
    use gridtool::measurement::Measurement;
    use gridtool::route::Route;
    use gridtool::shape::DrawnShape;
    use gridtool::units::LengthUnit;

    const SCREEN: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(800.0, 600.0));
    /// Where the test measurement's start, image point (50, 50) of the 200×100 test
    /// document, is drawn at the default view. Its end (150, 50) is at (450, 300).
    const MEASUREMENT_START_ON_SCREEN: Pos2 = Pos2::new(350.0, 300.0);
    const MEASUREMENT_MIDDLE_ON_SCREEN: Pos2 = Pos2::new(400.0, 300.0);
    /// On the test measurement, inside its selection box and clear of its points and handles.
    const INSIDE_MEASUREMENT_BOX: Pos2 = Pos2::new(370.0, 300.0);
    /// The selection box's right-edge handle: the end, pushed out by the padding.
    const RIGHT_RESIZE_HANDLE: Pos2 = Pos2::new(450.0 + SELECTION_PADDING, 300.0);
    const EMPTY_SPOT: Pos2 = Pos2::new(600.0, 500.0);
    /// Image points of a test triangle, and where they are drawn at the default view (the
    /// document's top-left corner is at (300, 250) on screen).
    const TRIANGLE: [(f64, f64); 3] = [(20.0, 20.0), (60.0, 20.0), (40.0, 60.0)];
    const TRIANGLE_ON_SCREEN: [Pos2; 3] = [
        Pos2::new(320.0, 270.0),
        Pos2::new(360.0, 270.0),
        Pos2::new(340.0, 310.0),
    ];
    const DRAG_BY: Vec2 = Vec2::new(40.0, 25.0);

    struct Harness {
        ctx: egui::Context,
        mode: ToolMode,
        view: DocumentView,
        document: Document,
        actions: Vec<Action>,
        /// The cursor asked for by the last frame.
        cursor: CursorIcon,
    }

    impl Harness {
        fn new(mode: ToolMode) -> Self {
            let ctx = egui::Context::default();
            let image = DecodedImage {
                width: 1,
                height: 1,
                rgba: vec![255; 4],
            };
            let image = ImageTextures::upload(&ctx, "test", &image);
            let mut document = Document::new(200, 100);
            Action::AddMeasurement(Measurement::new(
                Point::new(50.0, 50.0),
                Point::new(150.0, 50.0),
                LengthUnit::Centimetre,
            ))
            .apply(&mut document)
            .unwrap();
            let mut harness = Self {
                ctx,
                mode,
                view: DocumentView::new(image),
                document,
                actions: Vec::new(),
                cursor: CursorIcon::Default,
            };
            // Lay out until the canvas rect is known and has settled.
            harness.frame(Vec::new());
            harness.frame(Vec::new());
            harness
        }

        fn frame(&mut self, events: Vec<Event>) {
            let input = RawInput {
                screen_rect: Some(SCREEN),
                events,
                ..Default::default()
            };
            let ctx = self.ctx.clone();
            let mut output = ctx.run_ui(input, |ui| {
                self.actions
                    .extend(show(ui, self.mode, &mut self.view, &self.document, true).action);
            });
            // There is no renderer to upload textures to.
            output.textures_delta.clear();
            self.cursor = output.platform_output.cursor_icon;
        }

        /// Presses the primary button at `from` and drags on to `to`, without releasing it.
        fn press_and_drag(&mut self, from: Pos2, to: Pos2) {
            self.frame(vec![Event::PointerMoved(from)]);
            self.frame(vec![Event::PointerButton {
                pos: from,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }]);
            self.frame(vec![Event::PointerMoved(to)]);
        }

        fn cursor_over(&mut self, position: Pos2) -> CursorIcon {
            self.frame(vec![Event::PointerMoved(position)]);
            self.cursor
        }

        fn drag(&mut self, button: PointerButton, from: Pos2, by: Vec2) {
            let press = |pos, pressed| Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            };
            let to = from + by;
            self.frame(vec![Event::PointerMoved(from)]);
            self.frame(vec![press(from, true)]);
            self.frame(vec![Event::PointerMoved(from + by * 0.5)]);
            self.frame(vec![Event::PointerMoved(to)]);
            self.frame(vec![press(to, false)]);
            self.frame(Vec::new());
        }

        fn click(&mut self, at: Pos2) {
            self.click_with(PointerButton::Primary, at);
        }

        fn right_click(&mut self, at: Pos2) {
            self.click_with(PointerButton::Secondary, at);
        }

        fn click_with(&mut self, button: PointerButton, at: Pos2) {
            let press = |pressed| Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            };
            self.frame(vec![Event::PointerMoved(at)]);
            self.frame(vec![press(true)]);
            self.frame(vec![press(false)]);
            self.frame(Vec::new());
        }

        fn select_measurement(&mut self) {
            let id = self.document.measurements()[0].id();
            self.view.selection.select(Some(id));
        }

        /// Adds the triangle (20, 20), (60, 20), (40, 60) and makes it the active object.
        /// On screen its corners are at [`TRIANGLE_ON_SCREEN`].
        fn select_new_area(&mut self) {
            Action::AddArea(
                gridtool::area::Area::new(
                    TRIANGLE.iter().map(|&(x, y)| Point::new(x, y)).collect(),
                    LengthUnit::Centimetre,
                )
                .unwrap(),
            )
            .apply(&mut self.document)
            .unwrap();
            let id = self.document.areas()[0].id();
            self.view.selection.select(Some(id));
        }

        /// Adds the closed shape through the points of [`TRIANGLE`] and makes it the active
        /// object. On screen its points are at [`TRIANGLE_ON_SCREEN`].
        fn select_new_shape(&mut self) {
            Action::AddShape(
                DrawnShape::closed(triangle_points(), LengthUnit::Centimetre).unwrap(),
            )
            .apply(&mut self.document)
            .unwrap();
            let id = self.document.shapes()[0].id();
            self.view.selection.select(Some(id));
        }

        /// Lets enough time pass that the next click is not part of a double-click.
        fn settle(&mut self) {
            for _ in 0..30 {
                self.frame(Vec::new());
            }
        }

        /// How far the view has been panned from its default.
        fn pan(&self) -> Vec2 {
            self.view
                .viewport
                .transform(Pos2::ZERO, Vec2::ZERO)
                .center()
                .to_vec2()
        }

        fn transform(&self) -> DocumentTransform {
            self.view
                .viewport
                .transform(SCREEN.center(), Vec2::new(200.0, 100.0))
        }
    }

    #[test]
    fn the_view_rotates_about_the_origin_and_the_arrow_starts_there() {
        let mut harness = Harness::new(ToolMode::Rotate);
        let origin = Point::new(50.0, 50.0);
        Action::SetOrigin(origin)
            .apply(&mut harness.document)
            .unwrap();
        harness
            .view
            .viewport
            .zoom_about(SCREEN.center(), Pos2::new(350.0, 300.0), 3.0);
        let pivot = harness.transform().image_to_screen(origin);

        // Zoomed ×3 about the origin, which stays at (350, 300). The tip is still 200 px
        // right of the origin; drag it to straight below.
        let tip = rotate_handle::tip(pivot, 0.0);
        harness.drag(
            PointerButton::Primary,
            tip,
            Vec2::new(-rotate_handle::ARROW_LENGTH, rotate_handle::ARROW_LENGTH),
        );
        let [Action::SetRotation(degrees)] = harness.actions[..] else {
            panic!("one rotation should be recorded, got {:?}", harness.actions);
        };
        assert!((degrees - 90.0).abs() < 1e-3);

        // Once the app has applied it, the view stays turned, about the origin.
        harness.actions[0].apply(&mut harness.document).unwrap();
        harness.frame(Vec::new());
        assert!((harness.view.viewport.rotation_degrees() - 90.0).abs() < 1e-3);
        let now = harness.transform().image_to_screen(origin);
        assert!((now - pivot).length() < 1e-2, "origin moved to {now:?}");
    }

    #[test]
    fn the_view_follows_a_change_to_the_document_rotation_about_the_origin() {
        let mut harness = Harness::new(ToolMode::Pan);
        let origin = Point::new(50.0, 50.0);
        Action::SetOrigin(origin)
            .apply(&mut harness.document)
            .unwrap();
        harness.frame(Vec::new());
        let pivot = harness.transform().image_to_screen(origin);

        // As undo or redo would.
        Action::SetRotation(30.0)
            .apply(&mut harness.document)
            .unwrap();
        harness.frame(Vec::new());

        assert_eq!(harness.view.viewport.rotation_degrees(), 30.0);
        let now = harness.transform().image_to_screen(origin);
        assert!((now - pivot).length() < 1e-2, "origin moved to {now:?}");
        assert!(harness.actions.is_empty());
    }

    #[test]
    fn a_rotation_being_dragged_shows_until_the_drag_ends() {
        let mut harness = Harness::new(ToolMode::Rotate);
        let center = harness
            .transform()
            .image_to_screen(harness.document.origin());
        let tip = rotate_handle::tip(center, 0.0);

        harness.press_and_drag(tip, center + Vec2::new(0.0, rotate_handle::ARROW_LENGTH));
        harness.frame(Vec::new());

        assert!((harness.view.viewport.rotation_degrees() - 90.0).abs() < 1e-3);
        assert_eq!(harness.document.rotation(), 0.0);
        assert!(harness.actions.is_empty());
    }

    #[test]
    fn escape_while_dragging_the_rotation_turns_the_view_back() {
        let mut harness = Harness::new(ToolMode::Rotate);
        let center = harness
            .transform()
            .image_to_screen(harness.document.origin());
        let tip = rotate_handle::tip(center, 0.0);
        harness.press_and_drag(tip, center + Vec2::new(0.0, rotate_handle::ARROW_LENGTH));

        harness.view.cancel_tool();
        harness.frame(Vec::new());

        assert_eq!(harness.view.viewport.rotation_degrees(), 0.0);
        assert!(harness.actions.is_empty());
    }

    #[test]
    fn clicking_the_image_in_origin_mode_sets_the_origin() {
        let mut harness = Harness::new(ToolMode::Origin);
        // The document spans (300, 250)–(500, 350) on screen.
        harness.click(Pos2::new(320.0, 260.0));

        assert_eq!(harness.actions, [Action::SetOrigin(Point::new(20.0, 10.0))]);
    }

    #[test]
    fn clicking_outside_the_image_in_origin_mode_does_nothing() {
        let mut harness = Harness::new(ToolMode::Origin);
        harness.click(EMPTY_SPOT);
        // Clicking the current origin (the centre) changes nothing either.
        harness.click(SCREEN.center());

        assert!(harness.actions.is_empty());
    }

    #[test]
    fn measurement_is_where_the_tests_expect() {
        let harness = Harness::new(ToolMode::Measure);
        let transform = harness
            .view
            .viewport
            .transform(SCREEN.center(), Vec2::new(200.0, 100.0));

        assert_eq!(
            transform.image_to_screen(Point::new(50.0, 50.0)),
            MEASUREMENT_START_ON_SCREEN
        );
    }

    #[test]
    fn resize_handles_sit_at_corners_and_edge_midpoints() {
        let corners = [
            Pos2::new(0.0, 0.0),
            Pos2::new(10.0, 0.0),
            Pos2::new(10.0, 20.0),
            Pos2::new(0.0, 20.0),
        ];

        let handles = resize_handle_positions(corners);

        assert_eq!(handles.len(), BoundsHandle::ALL.len());
        assert!(handles.contains(&(BoundsHandle::TopLeft, Pos2::new(0.0, 0.0))));
        assert!(handles.contains(&(BoundsHandle::Right, Pos2::new(10.0, 10.0))));
        assert!(handles.contains(&(BoundsHandle::Bottom, Pos2::new(5.0, 20.0))));
    }

    #[test]
    fn right_drag_pans_in_every_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);

            harness.drag(PointerButton::Secondary, EMPTY_SPOT, DRAG_BY);

            assert_eq!(harness.pan(), DRAG_BY, "{mode:?} should pan");
            assert!(harness.actions.is_empty(), "{mode:?} should not edit");
        }
    }

    #[test]
    fn right_click_abandons_the_new_object_being_placed_in_every_mode() {
        let placing = |harness: &Harness| {
            harness.view.is_placing_new_object()
                || !harness
                    .view
                    .scale_tool
                    .points(harness.document.calibration())
                    .is_empty()
        };
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            harness.click(TRIANGLE_ON_SCREEN[0]);
            let places_objects = !matches!(
                mode,
                ToolMode::Pan | ToolMode::Rotate | ToolMode::Grid | ToolMode::Origin
            );
            assert_eq!(placing(&harness), places_objects, "{mode:?}");

            harness.right_click(TRIANGLE_ON_SCREEN[1]);

            assert!(!placing(&harness), "{mode:?}");
            assert_eq!(harness.pan(), Vec2::ZERO, "{mode:?} should not pan");
        }
    }

    #[test]
    fn right_click_commits_nothing_and_placing_starts_afresh() {
        let mut harness = Harness::new(ToolMode::Area);
        harness.click(TRIANGLE_ON_SCREEN[0]);
        harness.click(TRIANGLE_ON_SCREEN[1]);
        harness.right_click(EMPTY_SPOT);

        harness.click(TRIANGLE_ON_SCREEN[2]);

        assert!(harness.actions.is_empty());
        assert_eq!(harness.view.area_tool.outline.points().len(), 1);
    }

    #[test]
    fn right_drag_on_a_resize_handle_pans_instead_of_resizing() {
        let mut harness = Harness::new(ToolMode::Pan);
        harness.select_measurement();

        harness.drag(PointerButton::Secondary, RIGHT_RESIZE_HANDLE, DRAG_BY);

        assert_eq!(harness.pan(), DRAG_BY);
        assert!(harness.actions.is_empty());
    }

    #[test]
    fn left_drag_on_a_resize_handle_resizes_in_every_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            harness.select_measurement();

            harness.drag(PointerButton::Primary, RIGHT_RESIZE_HANDLE, DRAG_BY);

            // The right edge only moves horizontally; it carries the line's end.
            assert_eq!(
                harness.actions,
                [Action::ResizeMeasurement {
                    index: 0,
                    start: Point::new(50.0, 50.0),
                    end: Point::new(190.0, 50.0),
                }],
                "{mode:?}"
            );
            assert_eq!(harness.pan(), Vec2::ZERO, "{mode:?} should not pan");
        }
    }

    #[test]
    fn dragging_inside_the_box_moves_the_active_object_in_every_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            harness.select_measurement();
            let id = harness.view.selection.active();

            harness.drag(PointerButton::Primary, INSIDE_MEASUREMENT_BOX, DRAG_BY);

            assert_eq!(
                harness.actions,
                [Action::MoveMeasurement {
                    index: 0,
                    start: Point::new(90.0, 75.0),
                    end: Point::new(190.0, 75.0),
                }],
                "{mode:?}"
            );
            assert_eq!(harness.pan(), Vec2::ZERO, "{mode:?} should not pan");
            assert_eq!(harness.view.selection.active(), id, "{mode:?}");
        }
    }

    #[test]
    fn dragging_inside_the_box_moves_active_areas_and_shapes() {
        // The middle of the box around the triangle, clear of its points and handles.
        let inside = Pos2::new(340.0, 290.0);
        let moved = vec![
            Point::new(60.0, 45.0),
            Point::new(100.0, 45.0),
            Point::new(80.0, 85.0),
        ];

        let mut harness = Harness::new(ToolMode::Area);
        harness.select_new_area();
        harness.drag(PointerButton::Primary, inside, DRAG_BY);
        assert_eq!(
            harness.actions,
            [Action::MoveArea {
                index: 0,
                points: moved.clone(),
            }]
        );

        let mut harness = Harness::new(ToolMode::DrawLine);
        harness.select_new_shape();
        harness.drag(PointerButton::Primary, inside, DRAG_BY);
        assert_eq!(
            harness.actions,
            [Action::MoveShape {
                index: 0,
                points: moved,
            }]
        );
    }

    #[test]
    fn a_drag_from_outside_the_box_does_not_move_the_active_object() {
        let mut harness = Harness::new(ToolMode::Pan);
        harness.select_measurement();

        // Just beyond the padding, and clear of the handles.
        let outside = MEASUREMENT_MIDDLE_ON_SCREEN + Vec2::new(30.0, SELECTION_PADDING + 1.0);
        harness.drag(PointerButton::Primary, outside, DRAG_BY);

        assert!(harness.actions.is_empty());
        assert_eq!(harness.pan(), DRAG_BY);
    }

    #[test]
    fn the_cursor_shows_what_a_drag_would_do() {
        let mut harness = Harness::new(ToolMode::Measure);
        harness.select_measurement();
        let [left, right, top, bottom] = [
            MEASUREMENT_START_ON_SCREEN.x - SELECTION_PADDING,
            MEASUREMENT_MIDDLE_ON_SCREEN.x * 2.0 - MEASUREMENT_START_ON_SCREEN.x
                + SELECTION_PADDING,
            MEASUREMENT_MIDDLE_ON_SCREEN.y - SELECTION_PADDING,
            MEASUREMENT_MIDDLE_ON_SCREEN.y + SELECTION_PADDING,
        ];
        let middle = MEASUREMENT_MIDDLE_ON_SCREEN;

        for (position, cursor) in [
            (Pos2::new(left, top), CursorIcon::ResizeNwSe),
            (Pos2::new(right, bottom), CursorIcon::ResizeNwSe),
            (Pos2::new(right, top), CursorIcon::ResizeNeSw),
            (Pos2::new(left, bottom), CursorIcon::ResizeNeSw),
            (Pos2::new(middle.x, top), CursorIcon::ResizeVertical),
            (Pos2::new(middle.x, bottom), CursorIcon::ResizeVertical),
            (Pos2::new(left, middle.y), CursorIcon::ResizeHorizontal),
            (Pos2::new(right, middle.y), CursorIcon::ResizeHorizontal),
            (INSIDE_MEASUREMENT_BOX, CursorIcon::Move),
            (MEASUREMENT_START_ON_SCREEN, CursorIcon::Grab),
            (EMPTY_SPOT, CursorIcon::Crosshair),
        ] {
            assert_eq!(harness.cursor_over(position), cursor, "{position:?}");
        }
    }

    #[test]
    fn the_cursor_stays_on_the_grip_during_a_drag() {
        let mut harness = Harness::new(ToolMode::Measure);
        harness.select_measurement();
        harness.press_and_drag(INSIDE_MEASUREMENT_BOX, INSIDE_MEASUREMENT_BOX + DRAG_BY);
        assert_eq!(harness.cursor, CursorIcon::Move);

        let mut harness = Harness::new(ToolMode::Measure);
        harness.select_measurement();
        harness.press_and_drag(
            MEASUREMENT_START_ON_SCREEN,
            MEASUREMENT_START_ON_SCREEN + DRAG_BY,
        );
        assert_eq!(harness.cursor, CursorIcon::Grabbing);
    }

    #[test]
    fn a_resize_cursor_follows_the_corner_across_the_box() {
        let mut harness = Harness::new(ToolMode::Area);
        harness.select_new_area();
        // The bottom-right handle of the 40 × 40 box around the triangle.
        let corner = TRIANGLE_ON_SCREEN[1] + Vec2::new(SELECTION_PADDING, 40.0 + SELECTION_PADDING);
        harness.press_and_drag(corner, corner + Vec2::new(10.0, 10.0));
        assert_eq!(harness.cursor, CursorIcon::ResizeNwSe);

        for (by, cursor, name) in [
            (Vec2::new(-60.0, 0.0), CursorIcon::ResizeNeSw, "bottom-left"),
            (Vec2::new(-60.0, -60.0), CursorIcon::ResizeNwSe, "top-left"),
            (Vec2::new(0.0, -60.0), CursorIcon::ResizeNeSw, "top-right"),
            (
                Vec2::new(10.0, 10.0),
                CursorIcon::ResizeNwSe,
                "bottom-right",
            ),
        ] {
            harness.frame(vec![Event::PointerMoved(corner + by)]);
            assert_eq!(harness.cursor, cursor, "{name}");
        }
    }

    #[test]
    fn the_ends_of_an_inactive_measurement_cannot_be_dragged() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);

            harness.drag(PointerButton::Primary, MEASUREMENT_START_ON_SCREEN, DRAG_BY);

            assert!(harness.actions.is_empty(), "{mode:?}");
        }
    }

    #[test]
    fn clicking_outside_the_selection_box_clears_it_in_every_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            harness.select_measurement();

            harness.click(EMPTY_SPOT);
            assert_eq!(harness.view.selection.active(), None, "{mode:?} outside");
        }
    }

    /// Modes in which a click starts placing a new object.
    const PLACING_MODES: [ToolMode; 5] = [
        ToolMode::Measure,
        ToolMode::Area,
        ToolMode::Route,
        ToolMode::Circle,
        ToolMode::DrawLine,
    ];

    #[test]
    fn clicking_inside_the_selection_box_keeps_it_unless_a_tool_starts_a_new_object() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            harness.select_measurement();

            // On the line, but clear of its handles.
            harness.click(MEASUREMENT_MIDDLE_ON_SCREEN - Vec2::new(30.0, 0.0));

            let active = harness.view.selection.active();
            if PLACING_MODES.contains(&mode) {
                assert_eq!(active, None, "{mode:?}");
                assert!(harness.view.is_placing_new_object(), "{mode:?}");
            } else {
                assert!(active.is_some(), "{mode:?}");
            }
        }
    }

    #[test]
    fn placing_a_new_object_leaves_nothing_to_drag() {
        for mode in PLACING_MODES {
            let mut harness = Harness::new(mode);
            harness.select_measurement();

            harness.click(MEASUREMENT_MIDDLE_ON_SCREEN + Vec2::new(0.0, 30.0));
            assert_eq!(harness.view.selection.active(), None, "{mode:?}");

            let before = harness.actions.len();
            harness.drag(PointerButton::Primary, RIGHT_RESIZE_HANDLE, DRAG_BY);
            assert_eq!(harness.actions.len(), before, "{mode:?} dragged something");
        }
    }

    #[test]
    fn clicking_a_grip_of_the_active_object_places_nothing_and_keeps_it() {
        for mode in PLACING_MODES {
            let mut harness = Harness::new(mode);
            harness.select_measurement();

            for grip in [MEASUREMENT_START_ON_SCREEN, RIGHT_RESIZE_HANDLE] {
                harness.click(grip);

                assert!(harness.view.selection.active().is_some(), "{mode:?}");
                assert!(!harness.view.is_placing_new_object(), "{mode:?}");
            }
        }
    }

    fn grid_on_the_measurement(harness: &Harness) -> Action {
        let id = harness.document.measurements()[0].id();
        Action::AddGrid(gridtool::grid::Grid::new(
            GridSource::Measurement(id),
            LengthUnit::Centimetre,
        ))
    }

    #[test]
    fn clicking_a_measurement_line_in_grid_mode_adds_a_grid() {
        let mut harness = Harness::new(ToolMode::Grid);
        harness
            .view
            .grid_tool
            .set_via(super::super::grid_tool::GridVia::Measurement);

        harness.click(MEASUREMENT_MIDDLE_ON_SCREEN + Vec2::new(0.0, 4.0));

        assert_eq!(harness.actions, [grid_on_the_measurement(&harness)]);
    }

    #[test]
    fn grid_mode_ignores_line_ends_and_clicks_too_far_from_the_line() {
        let mut harness = Harness::new(ToolMode::Grid);
        harness
            .view
            .grid_tool
            .set_via(super::super::grid_tool::GridVia::Measurement);

        harness.click(MEASUREMENT_START_ON_SCREEN + Vec2::new(4.0, 0.0));
        harness.click(MEASUREMENT_MIDDLE_ON_SCREEN + Vec2::new(0.0, 7.0));

        assert!(harness.actions.is_empty());
    }

    #[test]
    fn via_scale_does_not_pick_measurement_lines() {
        let mut harness = Harness::new(ToolMode::Grid);

        harness.click(MEASUREMENT_MIDDLE_ON_SCREEN);

        assert!(harness.actions.is_empty());
    }

    #[test]
    fn hovering_a_line_in_grid_mode_highlights_it() {
        let mut harness = Harness::new(ToolMode::Grid);
        harness
            .view
            .grid_tool
            .set_via(super::super::grid_tool::GridVia::Measurement);
        let id = harness.document.measurements()[0].id();

        harness.frame(vec![Event::PointerMoved(MEASUREMENT_MIDDLE_ON_SCREEN)]);
        assert_eq!(
            harness.view.grid_tool.hovered(),
            Some(GridSource::Measurement(id))
        );

        harness.frame(vec![Event::PointerMoved(EMPTY_SPOT)]);
        assert_eq!(harness.view.grid_tool.hovered(), None);
    }

    #[test]
    fn any_click_on_the_canvas_clears_an_active_grid() {
        let mut harness = Harness::new(ToolMode::Pan);
        grid_on_the_measurement(&harness)
            .apply(&mut harness.document)
            .unwrap();
        let grid_id = harness.document.grids()[0].id();
        harness.view.selection.select(Some(grid_id));

        harness.click(MEASUREMENT_MIDDLE_ON_SCREEN);

        assert_eq!(harness.view.selection.active(), None);
    }

    #[test]
    fn left_drag_pans_only_in_pan_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);

            harness.drag(PointerButton::Primary, EMPTY_SPOT, DRAG_BY);

            let expected = if mode == ToolMode::Pan {
                DRAG_BY
            } else {
                Vec2::ZERO
            };
            assert_eq!(harness.pan(), expected, "{mode:?}");
        }
    }

    #[test]
    fn the_pan_cursor_grabs_while_hovering_and_dragging() {
        let mut harness = Harness::new(ToolMode::Pan);

        assert_eq!(harness.cursor_over(EMPTY_SPOT), CursorIcon::Grab);

        harness.press_and_drag(EMPTY_SPOT, EMPTY_SPOT + DRAG_BY);
        assert_eq!(harness.cursor, CursorIcon::Grabbing);
    }

    #[test]
    fn right_dragging_shows_the_grabbing_cursor_in_every_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            harness.frame(vec![Event::PointerMoved(EMPTY_SPOT)]);
            harness.frame(vec![Event::PointerButton {
                pos: EMPTY_SPOT,
                button: PointerButton::Secondary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }]);
            harness.frame(vec![Event::PointerMoved(EMPTY_SPOT + DRAG_BY)]);

            assert_eq!(harness.cursor, CursorIcon::Grabbing, "{mode:?}");
        }
    }

    #[test]
    fn mouse_wheel_zooms_in_every_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            let size = Vec2::new(200.0, 100.0);
            let corner =
                |h: &Harness| h.view.viewport.transform(SCREEN.center(), size).corners()[0];
            let before = corner(&harness);

            harness.frame(vec![Event::PointerMoved(SCREEN.center())]);
            harness.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0.0, 100.0),
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source: egui::MouseWheelSource::Wheel,
            }]);
            for _ in 0..30 {
                harness.frame(Vec::new()); // Let smooth scrolling settle.
            }

            assert!(
                corner(&harness).x < before.x,
                "{mode:?} should zoom in on scroll up"
            );
        }
    }

    #[test]
    fn wheel_zoom_keeps_the_point_under_the_cursor_in_every_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            let cursor = Pos2::new(470.0, 330.0);
            let under_cursor = harness.transform().screen_to_image(cursor);

            harness.frame(vec![Event::PointerMoved(cursor)]);
            harness.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0.0, 300.0),
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source: egui::MouseWheelSource::Wheel,
            }]);
            for _ in 0..30 {
                harness.frame(Vec::new()); // Let smooth scrolling settle.
            }

            assert!(
                harness.view.viewport.zoom() > 1.5,
                "{mode:?} should zoom in"
            );
            let now = harness.transform().image_to_screen(under_cursor);
            assert!(
                (now - cursor).length() < 1e-2,
                "{mode:?} moved the point under the cursor to {now:?}"
            );
        }
    }

    fn triangle_points() -> Vec<Point> {
        TRIANGLE.iter().map(|&(x, y)| Point::new(x, y)).collect()
    }

    #[test]
    fn clicking_points_then_the_first_point_adds_a_closed_shape() {
        let mut harness = Harness::new(ToolMode::DrawLine);
        for corner in TRIANGLE_ON_SCREEN {
            harness.click(corner);
        }
        assert!(harness.actions.is_empty());

        harness.click(TRIANGLE_ON_SCREEN[0] + Vec2::new(4.0, -3.0));

        let expected = DrawnShape::closed(triangle_points(), LengthUnit::Centimetre).unwrap();
        assert_eq!(harness.actions, [Action::AddShape(expected)]);
        assert!(harness.view.line_tool.outline.points().is_empty());
    }

    #[test]
    fn double_clicking_finishes_an_open_line_ending_at_the_double_clicked_point() {
        let mut harness = Harness::new(ToolMode::DrawLine);
        harness.click(TRIANGLE_ON_SCREEN[0]);
        harness.settle();
        harness.click(TRIANGLE_ON_SCREEN[1]);
        assert!(harness.actions.is_empty());

        harness.click(TRIANGLE_ON_SCREEN[1]);

        let expected =
            DrawnShape::open(triangle_points()[..2].to_vec(), LengthUnit::Centimetre).unwrap();
        assert_eq!(harness.actions, [Action::AddShape(expected)]);
    }

    #[test]
    fn double_clicking_the_last_point_finishes_a_route_and_the_first_point_does_not_close_it() {
        let mut harness = Harness::new(ToolMode::Route);
        for corner in TRIANGLE_ON_SCREEN {
            harness.click(corner);
            harness.settle();
        }
        harness.click(TRIANGLE_ON_SCREEN[0]);
        assert!(harness.actions.is_empty());
        assert_eq!(harness.view.route_tool.outline.points().len(), 4);

        harness.click(TRIANGLE_ON_SCREEN[0]);

        let mut points = triangle_points();
        points.push(points[0]);
        let expected = Route::new(points, LengthUnit::Centimetre).unwrap();
        assert_eq!(harness.actions, [Action::AddRoute(expected)]);
        assert!(harness.view.route_tool.outline.points().is_empty());
    }

    #[test]
    fn a_slow_click_on_the_last_point_of_a_route_removes_it() {
        let mut harness = Harness::new(ToolMode::Route);
        harness.click(TRIANGLE_ON_SCREEN[0]);
        harness.settle();
        harness.click(TRIANGLE_ON_SCREEN[1]);
        harness.settle();

        harness.click(TRIANGLE_ON_SCREEN[1]);

        assert!(harness.actions.is_empty());
        assert_eq!(harness.view.route_tool.outline.points().len(), 1);
    }

    /// Radius 20 about (100, 30), drawn on screen about (400, 280).
    fn test_circle() -> Circle {
        Circle::new(Point::new(100.0, 30.0), 20.0, LengthUnit::Centimetre).unwrap()
    }

    impl Harness {
        /// Adds [`test_circle`] and makes it the active object.
        fn select_new_circle(&mut self) {
            Action::AddCircle(test_circle())
                .apply(&mut self.document)
                .unwrap();
            let id = self.document.circles()[0].id();
            self.view.selection.select(Some(id));
        }

        /// Where the active circle's `point` (0 the centre, 1 the rim point) is on screen.
        fn circle_point_on_screen(&self, point: usize) -> Pos2 {
            let points = self.view.selection.active_points(&self.document);
            self.transform().image_to_screen(points[point])
        }
    }

    #[test]
    fn clicking_the_centre_then_the_edge_adds_a_circle() {
        let mut harness = Harness::new(ToolMode::Circle);

        harness.click(Pos2::new(400.0, 280.0));
        assert!(harness.actions.is_empty());
        assert_eq!(
            harness.view.circle_tool.pending_center(),
            Some(Point::new(100.0, 30.0))
        );
        // 12 across and 16 down: 20 from the centre.
        harness.click(Pos2::new(412.0, 296.0));

        let expected = Circle::through(
            Point::new(100.0, 30.0),
            Point::new(112.0, 46.0),
            LengthUnit::Centimetre,
        )
        .unwrap();
        assert_eq!(harness.actions, [Action::AddCircle(expected)]);
        assert_eq!(harness.view.circle_tool.pending_center(), None);
    }

    #[test]
    fn the_centre_of_a_circle_must_be_on_the_document() {
        let mut harness = Harness::new(ToolMode::Circle);

        harness.click(Pos2::new(250.0, 280.0));

        assert_eq!(harness.view.circle_tool.pending_center(), None);
    }

    #[test]
    fn dragging_the_rim_point_of_the_active_circle_moves_it_round_and_changes_the_radius() {
        let mut harness = Harness::new(ToolMode::Pan);
        harness.select_new_circle();
        let rim = harness.circle_point_on_screen(1);
        // From 45° down to the right to straight below the centre, 30 away.
        let to = Pos2::new(400.0, 310.0);

        harness.drag(PointerButton::Primary, rim, to - rim);

        let [Action::MoveCircleRim { index: 0, to }] = harness.actions[..] else {
            panic!("expected a rim move, got {:?}", harness.actions);
        };
        assert!(
            (to.x - 100.0).abs() < 1e-3 && (to.y - 60.0).abs() < 1e-3,
            "{to:?}"
        );
    }

    #[test]
    fn dragging_the_centre_of_the_active_circle_moves_it() {
        let mut harness = Harness::new(ToolMode::Circle);
        harness.select_new_circle();
        let center = harness.circle_point_on_screen(0);

        harness.drag(PointerButton::Primary, center, Vec2::new(10.0, 5.0));

        assert_eq!(
            harness.actions,
            [Action::MoveCircle {
                index: 0,
                center: Point::new(110.0, 35.0),
            }]
        );
    }

    #[test]
    fn the_active_circles_box_handles_change_its_radius_about_its_centre() {
        let mut harness = Harness::new(ToolMode::Pan);
        harness.select_new_circle();
        // The right edge of the box (x = 120), pushed out by the padding, level with the centre.
        let right_handle = Pos2::new(420.0 + SELECTION_PADDING, 280.0);

        harness.drag(PointerButton::Primary, right_handle, Vec2::new(10.0, 0.0));

        assert_eq!(
            harness.actions,
            [Action::ResizeCircle {
                index: 0,
                radius: 30.0,
            }]
        );
    }

    #[test]
    fn a_slow_click_on_the_last_point_of_a_line_removes_it() {
        let mut harness = Harness::new(ToolMode::DrawLine);
        harness.click(TRIANGLE_ON_SCREEN[0]);
        harness.settle();
        harness.click(TRIANGLE_ON_SCREEN[1]);
        harness.settle();

        harness.click(TRIANGLE_ON_SCREEN[1]);

        assert!(harness.actions.is_empty());
        assert_eq!(harness.view.line_tool.outline.points().len(), 1);
    }

    #[test]
    fn the_active_shapes_points_and_handles_can_be_dragged_in_every_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            harness.select_new_shape();

            harness.drag(PointerButton::Primary, TRIANGLE_ON_SCREEN[2], DRAG_BY);

            assert_eq!(
                harness.actions,
                [Action::MoveShapePoint {
                    index: 0,
                    point: 2,
                    to: Point::new(80.0, 85.0),
                }],
                "{mode:?}"
            );
            assert_eq!(harness.pan(), Vec2::ZERO, "{mode:?} should not pan");
        }
    }

    #[test]
    fn the_active_shapes_box_handles_stretch_it() {
        let mut harness = Harness::new(ToolMode::Pan);
        harness.select_new_shape();
        // The right edge handle, as for the area with these points.
        let right_handle = Pos2::new(360.0 + SELECTION_PADDING, 290.0);

        harness.drag(PointerButton::Primary, right_handle, Vec2::new(40.0, 0.0));

        assert_eq!(
            harness.actions,
            [Action::ResizeShape {
                index: 0,
                points: vec![
                    Point::new(20.0, 20.0),
                    Point::new(100.0, 20.0),
                    Point::new(60.0, 60.0),
                ],
            }]
        );
    }

    #[test]
    fn clicking_outside_an_active_shapes_box_clears_it() {
        let mut harness = Harness::new(ToolMode::Pan);
        harness.select_new_shape();

        harness.click(TRIANGLE_ON_SCREEN[0] + Vec2::new(20.0, 10.0));
        assert!(harness.view.selection.active().is_some());

        harness.click(EMPTY_SPOT);
        assert_eq!(harness.view.selection.active(), None);
    }

    #[test]
    fn every_fill_and_line_style_can_be_painted_at_any_zoom() {
        use gridtool::action::StyleTarget;
        use gridtool::style::{FillStyle, LineStyle, StyleEdit};

        let mut harness = Harness::new(ToolMode::Pan);
        harness.select_new_shape();
        let paint_at_every_zoom = |harness: &mut Harness| {
            for fill in FillStyle::ALL {
                for line in LineStyle::ALL {
                    for action in [
                        Action::SetStyle {
                            target: StyleTarget::Shape(0),
                            edit: StyleEdit::FillStyle(fill, 90.0),
                        },
                        Action::SetStyle {
                            target: StyleTarget::Shape(0),
                            edit: StyleEdit::LineStyle(line),
                        },
                    ] {
                        action.apply(&mut harness.document).unwrap();
                    }
                    for factor in [1024.0, 1.0 / 1024.0, 1.0] {
                        harness
                            .view
                            .viewport
                            .zoom_about(SCREEN.center(), SCREEN.center(), factor);
                        harness.frame(Vec::new());
                    }
                }
            }
        };

        // Without a scale, the fill lines are left out.
        paint_at_every_zoom(&mut harness);

        for action in [
            Action::SetScalePoints(
                gridtool::calibration::ScalePoints::new(
                    gridtool::calibration::CalibrationMethod::ThreePoint,
                    vec![
                        Point::new(0.0, 0.0),
                        Point::new(20.0, 0.0),
                        Point::new(20.0, 40.0),
                    ],
                )
                .unwrap(),
            ),
            Action::SetDistance {
                line: gridtool::calibration::Line::A,
                distance: Some(20.0),
            },
            Action::SetDistance {
                line: gridtool::calibration::Line::B,
                distance: Some(40.0),
            },
            Action::SetStyle {
                target: StyleTarget::Shape(0),
                edit: StyleEdit::FillAngle(30.0),
            },
        ] {
            action.apply(&mut harness.document).unwrap();
        }
        paint_at_every_zoom(&mut harness);
    }

    #[test]
    fn clicking_corners_then_the_first_point_adds_an_area() {
        let mut harness = Harness::new(ToolMode::Area);
        for corner in TRIANGLE_ON_SCREEN {
            harness.click(corner);
        }
        assert!(harness.actions.is_empty());
        assert_eq!(harness.view.area_tool.outline.points().len(), 3);

        // Within reach of the first point, not exactly on it.
        harness.click(TRIANGLE_ON_SCREEN[0] + Vec2::new(4.0, -3.0));

        let expected = gridtool::area::Area::new(
            TRIANGLE.iter().map(|&(x, y)| Point::new(x, y)).collect(),
            LengthUnit::Centimetre,
        )
        .unwrap();
        assert_eq!(harness.actions, [Action::AddArea(expected)]);
        assert!(harness.view.area_tool.outline.points().is_empty());
    }

    #[test]
    fn clicking_the_last_point_removes_it_and_clicks_outside_are_ignored() {
        let mut harness = Harness::new(ToolMode::Area);
        harness.click(TRIANGLE_ON_SCREEN[0]);
        harness.click(TRIANGLE_ON_SCREEN[1]);

        harness.click(TRIANGLE_ON_SCREEN[1] + Vec2::new(2.0, 2.0));
        assert_eq!(
            harness.view.area_tool.outline.points(),
            [Point::new(20.0, 20.0)]
        );

        harness.click(EMPTY_SPOT);
        assert_eq!(harness.view.area_tool.outline.points().len(), 1);
        assert!(harness.actions.is_empty());
    }

    #[test]
    fn the_first_point_does_not_close_fewer_than_three_points() {
        let mut harness = Harness::new(ToolMode::Area);
        harness.click(TRIANGLE_ON_SCREEN[0]);
        harness.click(TRIANGLE_ON_SCREEN[1]);

        harness.click(TRIANGLE_ON_SCREEN[0]);

        assert_eq!(harness.view.area_tool.outline.points().len(), 2);
        assert!(harness.actions.is_empty());
    }

    #[test]
    fn the_active_areas_points_can_be_dragged_in_every_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            harness.select_new_area();

            harness.drag(PointerButton::Primary, TRIANGLE_ON_SCREEN[2], DRAG_BY);

            assert_eq!(
                harness.actions,
                [Action::MoveAreaPoint {
                    index: 0,
                    point: 2,
                    to: Point::new(80.0, 85.0),
                }],
                "{mode:?}"
            );
            assert_eq!(harness.pan(), Vec2::ZERO, "{mode:?} should not pan");
        }
    }

    #[test]
    fn the_active_areas_box_handles_stretch_it() {
        let mut harness = Harness::new(ToolMode::Pan);
        harness.select_new_area();
        // The right edge handle: the triangle's right edge (x = 60), pushed out by the
        // padding, halfway down (y = 40).
        let right_handle = Pos2::new(360.0 + SELECTION_PADDING, 290.0);

        harness.drag(PointerButton::Primary, right_handle, Vec2::new(40.0, 0.0));

        assert_eq!(
            harness.actions,
            [Action::ResizeArea {
                index: 0,
                points: vec![
                    Point::new(20.0, 20.0),
                    Point::new(100.0, 20.0),
                    Point::new(60.0, 60.0),
                ],
            }]
        );
    }

    #[test]
    fn the_active_measurements_ends_can_be_dragged_in_every_mode() {
        for mode in ToolMode::ALL {
            let mut harness = Harness::new(mode);
            harness.select_measurement();

            harness.drag(PointerButton::Primary, MEASUREMENT_START_ON_SCREEN, DRAG_BY);

            assert_eq!(
                harness.actions,
                [Action::MoveMeasurementPoint {
                    index: 0,
                    endpoint: Endpoint::Start,
                    to: Point::new(90.0, 75.0),
                }],
                "{mode:?}"
            );
        }
    }
}
