use eframe::egui::Rect;
use egui_ltreeview::TreeViewState;
use gridtool::action::Action;
use gridtool::document::Document;
use gridtool::object::ObjectId;
use gridtool::units::LengthUnit;

use super::area_tool::AreaTool;
use super::circle_tool::CircleTool;
use super::grid_tool::GridTool;
use super::image_textures::ImageTextures;
use super::line_tool::LineTool;
use super::measure_tool::MeasureTool;
use super::object_tree::TreeNode;
use super::route_tool::RouteTool;
use super::scale_tool::ScaleTool;
use super::selection::Selection;
use super::tool_mode::ToolMode;
use super::viewport::{Viewport, document_rotation, document_size};

/// Presentation state for one open document: its image textures, how it is viewed, the
/// active object, and in-progress tool interactions. Nothing here is part of the document.
pub struct DocumentView {
    pub image: ImageTextures,
    /// The active tool, which each document keeps for itself.
    pub mode: ToolMode,
    /// The press that made this document active is still held, so it is not for the tool.
    pub ignore_primary_until_release: bool,
    pub viewport: Viewport,
    pub selection: Selection,
    pub scale_tool: ScaleTool,
    pub measure_tool: MeasureTool,
    pub area_tool: AreaTool,
    pub grid_tool: GridTool,
    pub line_tool: LineTool,
    pub route_tool: RouteTool,
    pub circle_tool: CircleTool,
    pub is_dragging_rotate_handle: bool,
    /// The view rotation field has a rotation typed in that is not yet committed.
    pub is_editing_rotation: bool,
    pub tree_state: TreeViewState<TreeNode>,
    /// Where the canvas was drawn last frame, in screen points; `None` before it first is.
    pub canvas_rect: Option<Rect>,
    /// Whether the document is still to be fitted to the settled canvas.
    fit_pending: bool,
    /// The active object as last checked by [`Self::tool_of_new_active_object`].
    last_active: Option<ObjectId>,
}

impl DocumentView {
    pub fn new(image: ImageTextures) -> Self {
        Self {
            image,
            mode: ToolMode::default(),
            ignore_primary_until_release: false,
            viewport: Viewport::default(),
            selection: Selection::default(),
            scale_tool: ScaleTool::default(),
            measure_tool: MeasureTool::default(),
            area_tool: AreaTool::default(),
            grid_tool: GridTool::default(),
            line_tool: LineTool::default(),
            route_tool: RouteTool::default(),
            circle_tool: CircleTool::default(),
            is_dragging_rotate_handle: false,
            is_editing_rotation: false,
            tree_state: TreeViewState::default(),
            canvas_rect: None,
            fit_pending: true,
            last_active: None,
        }
    }

    /// Notes where the canvas is this frame. A newly opened document is fitted to it, again
    /// each frame until the panels around the canvas have settled, and then left to the user.
    pub fn set_canvas_rect(&mut self, canvas: Rect, document: &Document) {
        if self.fit_pending {
            self.viewport =
                Viewport::fitting(document_size(document), canvas, document_rotation(document));
            self.fit_pending = self.canvas_rect != Some(canvas);
        }
        self.canvas_rect = Some(canvas);
    }

    /// Turns the view to the document's rotation, about the origin, unless the user is
    /// choosing a new one: so undo, redo and loading turn the view, and a rotation being
    /// dragged or typed shows until it is committed or abandoned.
    pub fn follow_document_rotation(&mut self, document: &Document) {
        let rotation = document_rotation(document);
        let choosing = self.is_dragging_rotate_handle || self.is_editing_rotation;
        if !choosing && self.viewport.rotation_degrees() != rotation {
            self.viewport
                .rotate_about(rotation, document.origin(), document_size(document));
        }
    }

    /// The action that commits the rotation the view shows, if it is not the document's.
    pub fn rotation_action(&self, document: &Document) -> Option<Action> {
        let rotation = self.viewport.rotation_degrees();
        (rotation != document_rotation(document)).then(|| Action::SetRotation(f64::from(rotation)))
    }

    /// Abandons whatever a tool is part-way through, without committing anything:
    /// pending scale, measurement, area or line points, a scale point drag, a drag of the
    /// active object, a rotate-handle drag, and a typed rotation. Used by Escape and when switching tool mode.
    pub fn cancel_tool(&mut self) {
        self.cancel_new_object();
        self.selection.cancel_drag();
        self.is_dragging_rotate_handle = false;
        self.is_editing_rotation = false;
    }

    /// Abandons the new object a tool is part-way through placing, without committing
    /// anything: pending scale points (and any scale point drag), a measurement start, the
    /// points of an area, line or route, and a circle's centre. Used by a right-click on the
    /// canvas, and as part of [`Self::cancel_tool`].
    pub fn cancel_new_object(&mut self) {
        self.scale_tool.cancel();
        self.measure_tool.cancel();
        self.area_tool.outline.cancel();
        self.line_tool.outline.cancel();
        self.route_tool.outline.cancel();
        self.circle_tool.cancel();
    }

    /// Leaves the current tool for another: abandons what it was part-way through, and the
    /// active object, which belongs to it.
    pub fn leave_tool(&mut self) {
        self.cancel_tool();
        self.selection.select(None);
    }

    /// If a different object has become active since the last call, the tool it belongs to,
    /// which is to become the active tool. Abandons anything a tool was part-way through, as
    /// switching to that tool would, and the tool takes the object's fill angle as the last
    /// one set for its fill style.
    pub fn tool_of_new_active_object(&mut self, document: &Document) -> Option<ToolMode> {
        let active = self.selection.active();
        if active == self.last_active {
            return None;
        }
        self.last_active = active;
        let id = active?;
        let kind = document.object_kind(id)?;
        self.cancel_tool();
        self.remember_fill_angle_of(document, id);
        Some(ToolMode::for_object(kind))
    }

    fn remember_fill_angle_of(&mut self, document: &Document, id: ObjectId) {
        if let Some(index) = document.area_index(id) {
            let fill = document.areas()[index].stored_fill();
            self.area_tool
                .settings
                .remember_fill_angle(fill.style, fill.angle);
        } else if let Some(index) = document.shape_index(id) {
            let fill = document.shapes()[index].stored_fill();
            self.line_tool
                .settings
                .remember_fill_angle(fill.style, fill.angle);
        }
    }

    /// Whether a tool has started placing a new measurement, area, shape, route or circle.
    pub fn is_placing_new_object(&self) -> bool {
        self.measure_tool.pending_start().is_some()
            || !self.area_tool.outline.points().is_empty()
            || !self.line_tool.outline.points().is_empty()
            || !self.route_tool.outline.points().is_empty()
            || self.circle_tool.pending_center().is_some()
    }

    /// Removes the most recently placed point of the area, line or route being placed
    /// (Backspace).
    pub fn remove_last_point(&mut self) {
        self.area_tool.outline.remove_last_point();
        self.line_tool.outline.remove_last_point();
        self.route_tool.outline.remove_last_point();
    }

    /// Finishes the line or route being placed, leaving it open (Enter): the action that adds
    /// it, if there is enough of one to add. Only the active tool can have points placed.
    pub fn finish_open(&mut self, unit: LengthUnit) -> Option<Action> {
        self.line_tool
            .finish_open(unit)
            .or_else(|| self.route_tool.finish(unit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;
    use gridtool::action::StyleTarget;
    use gridtool::area::Area;
    use gridtool::geometry::Point;
    use gridtool::imaging::DecodedImage;
    use gridtool::measurement::Measurement;
    use gridtool::style::{FillStyle, StyleEdit};

    use crate::ui::image_textures::ImageTextures;
    use crate::ui::viewport::document_size;

    fn view() -> DocumentView {
        let image = DecodedImage {
            width: 1,
            height: 1,
            rgba: vec![255; 4],
        };
        DocumentView::new(ImageTextures::upload(
            &egui::Context::default(),
            "test",
            &image,
        ))
    }

    fn big_document() -> Document {
        Document::new(4000, 3000)
    }

    fn big_document_size() -> egui::Vec2 {
        document_size(&big_document())
    }

    fn canvas(width: f32) -> Rect {
        Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(width, 600.0))
    }

    #[test]
    fn a_new_document_is_refitted_until_the_canvas_settles() {
        let mut view = view();

        view.set_canvas_rect(canvas(800.0), &big_document());
        assert_eq!(
            view.viewport,
            Viewport::fitting(big_document_size(), canvas(800.0), 0.0)
        );

        // The panels around the canvas took their room after the first frame.
        view.set_canvas_rect(canvas(500.0), &big_document());
        assert_eq!(
            view.viewport,
            Viewport::fitting(big_document_size(), canvas(500.0), 0.0)
        );
    }

    #[test]
    fn a_rotated_document_opens_turned_and_fitted() {
        let mut document = big_document();
        Action::SetRotation(90.0).apply(&mut document).unwrap();
        let mut view = view();

        view.set_canvas_rect(canvas(800.0), &document);

        assert_eq!(
            view.viewport,
            Viewport::fitting(big_document_size(), canvas(800.0), 90.0)
        );
        assert_eq!(view.viewport.rotation_degrees(), 90.0);
    }

    #[test]
    fn once_the_canvas_has_settled_the_view_is_the_users() {
        let mut view = view();
        let document = big_document();
        view.set_canvas_rect(canvas(800.0), &document);
        view.set_canvas_rect(canvas(800.0), &document);

        view.viewport.pan_by(egui::Vec2::new(10.0, 20.0));
        let moved = view.viewport;
        view.set_canvas_rect(canvas(800.0), &document);
        assert_eq!(view.viewport, moved);

        // Resizing the window does not fit the document again.
        view.set_canvas_rect(canvas(500.0), &document);
        assert_eq!(view.viewport, moved);
    }

    #[test]
    fn the_view_turns_to_the_document_rotation_unless_one_is_being_chosen() {
        let mut document = Document::new(100, 100);
        Action::SetRotation(45.0).apply(&mut document).unwrap();
        let mut view = view();

        view.is_editing_rotation = true;
        view.follow_document_rotation(&document);
        assert_eq!(view.viewport.rotation_degrees(), 0.0);
        assert_eq!(
            view.rotation_action(&document),
            Some(Action::SetRotation(0.0))
        );

        view.is_editing_rotation = false;
        view.follow_document_rotation(&document);
        assert_eq!(view.viewport.rotation_degrees(), 45.0);
        assert_eq!(view.rotation_action(&document), None);
    }

    #[test]
    fn cancel_tool_abandons_every_operation_in_progress() {
        let document = Document::new(100, 100);
        let mut view = view();
        view.scale_tool
            .place(document.calibration(), Point::new(1.0, 1.0));
        view.measure_tool
            .place(Point::new(2.0, 2.0), LengthUnit::Metre);
        view.area_tool.outline.click(Point::new(3.0, 3.0), None);
        view.line_tool.outline.click(Point::new(4.0, 4.0), None);
        view.is_dragging_rotate_handle = true;

        view.cancel_tool();

        assert!(view.scale_tool.points(document.calibration()).is_empty());
        assert_eq!(view.measure_tool.pending_start(), None);
        assert!(view.area_tool.outline.points().is_empty());
        assert!(view.line_tool.outline.points().is_empty());
        assert!(!view.is_dragging_rotate_handle);
    }

    fn document_with_measurement_and_area() -> Document {
        let mut document = Document::new(100, 100);
        Action::AddMeasurement(Measurement::new(
            Point::new(1.0, 1.0),
            Point::new(9.0, 9.0),
            LengthUnit::Metre,
        ))
        .apply(&mut document)
        .unwrap();
        Action::AddArea(
            Area::new(
                vec![
                    Point::new(1.0, 1.0),
                    Point::new(9.0, 1.0),
                    Point::new(5.0, 9.0),
                ],
                LengthUnit::Metre,
            )
            .unwrap(),
        )
        .apply(&mut document)
        .unwrap();
        document
    }

    #[test]
    fn leaving_a_tool_abandons_its_work_and_the_active_object() {
        let document = document_with_measurement_and_area();
        let mut view = view();
        view.selection.select(Some(document.areas()[0].id()));
        view.line_tool.outline.click(Point::new(4.0, 4.0), None);

        view.leave_tool();

        assert_eq!(view.selection.active(), None);
        assert!(!view.is_placing_new_object());
    }

    #[test]
    fn a_newly_active_object_brings_its_tool_once() {
        let document = document_with_measurement_and_area();
        let mut view = view();
        assert_eq!(view.tool_of_new_active_object(&document), None);

        view.selection.select(Some(document.areas()[0].id()));
        assert_eq!(
            view.tool_of_new_active_object(&document),
            Some(ToolMode::Area)
        );
        assert_eq!(view.tool_of_new_active_object(&document), None);

        view.selection.select(Some(document.measurements()[0].id()));
        assert_eq!(
            view.tool_of_new_active_object(&document),
            Some(ToolMode::Measure)
        );

        // Reselecting after nothing was active counts as new.
        view.selection.select(None);
        assert_eq!(view.tool_of_new_active_object(&document), None);
        view.selection.select(Some(document.measurements()[0].id()));
        assert_eq!(
            view.tool_of_new_active_object(&document),
            Some(ToolMode::Measure)
        );
    }

    #[test]
    fn a_newly_active_objects_fill_angle_becomes_the_last_set_for_its_style() {
        let mut document = document_with_measurement_and_area();
        for edit in [
            StyleEdit::FillStyle(FillStyle::Crosshatch, 30.0),
            StyleEdit::FillOpacity(0.5),
        ] {
            Action::SetStyle {
                target: StyleTarget::Area(0),
                edit,
            }
            .apply(&mut document)
            .unwrap();
        }
        let mut view = view();

        view.selection.select(Some(document.areas()[0].id()));
        view.tool_of_new_active_object(&document);

        let angles = view.area_tool.settings.fill_angles();
        assert_eq!(angles.for_style(FillStyle::Crosshatch), Some(30.0));
        assert_eq!(angles.for_style(FillStyle::Lines), Some(90.0));
        // The draw tool's are its own.
        let angles = view.line_tool.settings.fill_angles();
        assert_eq!(angles.for_style(FillStyle::Crosshatch), Some(45.0));
    }

    #[test]
    fn a_newly_active_object_abandons_what_a_tool_was_placing() {
        let document = document_with_measurement_and_area();
        let mut view = view();
        view.measure_tool
            .place(Point::new(2.0, 2.0), LengthUnit::Metre);

        view.selection.select(Some(document.areas()[0].id()));
        view.tool_of_new_active_object(&document);

        assert!(!view.is_placing_new_object());
    }

    #[test]
    fn a_circle_being_placed_counts_as_placing_and_is_cancelled_with_the_tool() {
        let mut view = view();
        view.circle_tool
            .click(Point::new(1.0, 1.0), true, LengthUnit::Metre);
        assert!(view.is_placing_new_object());

        view.cancel_tool();

        assert_eq!(view.circle_tool.pending_center(), None);
        assert!(!view.is_placing_new_object());
    }

    #[test]
    fn finishing_a_line_needs_two_points_and_backspace_removes_them() {
        let mut view = view();
        view.line_tool.outline.click(Point::new(1.0, 1.0), None);
        assert_eq!(view.finish_open(LengthUnit::Metre), None);

        view.line_tool.outline.click(Point::new(2.0, 2.0), None);
        view.remove_last_point();
        assert_eq!(view.line_tool.outline.points().len(), 1);

        view.line_tool.outline.click(Point::new(3.0, 3.0), None);
        assert!(matches!(
            view.finish_open(LengthUnit::Metre),
            Some(Action::AddShape(_))
        ));
        assert!(view.line_tool.outline.points().is_empty());
    }
}
