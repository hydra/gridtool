//! The editable centre and radius of the active circle, in the tool controls row. The centre
//! is in image coordinates. The radius is in the circle's unit when the document has a scale,
//! and in image pixels when it has none.

use eframe::egui;
use gridtool::action::Action;
use gridtool::circle::{self, Circle};
use gridtool::document::Document;
use gridtool::object::ObjectId;
use gridtool::tr;

use super::commit_field::CommitField;
use super::coordinate_columns::Axis;
use super::format::{format_coordinate, format_length, parse_number};

const FIELD_WIDTH: f32 = 60.0;
/// The unit symbol of a radius given in image pixels.
const PIXELS: &str = "px";

#[derive(Default)]
pub struct CircleBar {
    fields: CommitField,
}

impl CircleBar {
    /// Shows the centre's x and y fields and the radius field of the circle at list position
    /// `index`, which has `id` and is displayed as `displayed` (live while it is dragged).
    /// Returns the action for a field whose editing ended with a usable value.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        document: &Document,
        index: usize,
        id: ObjectId,
        displayed: &Circle,
    ) -> Option<Action> {
        // Every field must be drawn each frame, so collect actions eagerly.
        let mut actions = Vec::new();
        ui.label(tr!("circle-center-label"));
        for (axis, tooltip) in [
            (Axis::X, tr!("circle-center-x-tooltip")),
            (Axis::Y, tr!("circle-center-y-tooltip")),
        ] {
            let field_id = egui::Id::unique(("circle_center", id, axis));
            let current = format_coordinate(axis.of(displayed.center()));
            let (response, edited) = self.fields.show(ui, field_id, current, FIELD_WIDTH);
            response.on_hover_text(tooltip);
            actions.extend(edited.and_then(|text| center_edit(document, index, axis, &text)));
        }
        ui.separator();
        ui.label(tr!("circle-radius-label"));
        let calibration = document.calibration();
        let (current, unit) = match displayed.radius_length(calibration) {
            Ok(length) => (format_length(length), displayed.unit().symbol()),
            Err(_) => (format_coordinate(displayed.radius()), PIXELS),
        };
        let field_id = egui::Id::unique(("circle_radius", id));
        let (response, edited) = self.fields.show(ui, field_id, current, FIELD_WIDTH);
        response.on_hover_text(tr!("circle-radius-tooltip"));
        actions.extend(edited.and_then(|text| radius_edit(document, index, &text)));
        ui.label(unit);
        actions.into_iter().next()
    }
}

/// The action for typing `text` into the `axis` field of the centre of circle `index`: a move
/// if it is a number that keeps the centre inside the document and changes it.
fn center_edit(document: &Document, index: usize, axis: Axis, text: &str) -> Option<Action> {
    let circle = document.circles().get(index)?;
    let center = axis.with(circle.center(), parse_number(text)?);
    (document.contains(center) && center != circle.center())
        .then_some(Action::MoveCircle { index, center })
}

/// The action for typing `text` into the radius field of circle `index`: a resize if it is a
/// positive number that changes the radius. It is read in the circle's unit when the document
/// has a scale, and in image pixels when it has none.
fn radius_edit(document: &Document, index: usize, text: &str) -> Option<Action> {
    let circle = document.circles().get(index)?;
    let typed = parse_number(text)?;
    let radius = match circle.pixels_for_length(typed, document.calibration()) {
        Ok(pixels) => pixels,
        Err(_) => typed,
    };
    (circle::is_valid_radius(radius) && radius != circle.radius())
        .then_some(Action::ResizeCircle { index, radius })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gridtool::calibration::{CalibrationMethod, Line, ScalePoints};
    use gridtool::geometry::Point;
    use gridtool::units::LengthUnit;

    /// A 200 × 100 document with the circle of radius 10 about (50, 50).
    fn document() -> Document {
        let mut document = Document::new(200, 100);
        let circle = Circle::new(Point::new(50.0, 50.0), 10.0, LengthUnit::Centimetre).unwrap();
        Action::AddCircle(circle).apply(&mut document).unwrap();
        document
    }

    /// Calibrates `document` to 0.5 cm/px both ways.
    fn calibrate(document: &mut Document) {
        let points = ScalePoints::new(
            CalibrationMethod::TwoPoint,
            vec![Point::new(0.0, 0.0), Point::new(100.0, 0.0)],
        )
        .unwrap();
        for action in [
            Action::SetScalePoints(points),
            Action::SetDistance {
                line: Line::A,
                distance: Some(50.0),
            },
        ] {
            action.apply(document).unwrap();
        }
    }

    #[test]
    fn editing_the_centre_moves_only_that_coordinate() {
        let document = document();

        assert_eq!(
            center_edit(&document, 0, Axis::Y, "20"),
            Some(Action::MoveCircle {
                index: 0,
                center: Point::new(50.0, 20.0),
            })
        );
    }

    #[test]
    fn a_centre_outside_unchanged_or_not_a_number_is_not_committed() {
        let document = document();

        for (axis, text) in [
            (Axis::X, "250"),
            (Axis::X, "50"),
            (Axis::Y, "abc"),
            (Axis::Y, ""),
        ] {
            assert_eq!(center_edit(&document, 0, axis, text), None, "{text}");
        }
        assert_eq!(center_edit(&document, 1, Axis::X, "10"), None);
    }

    #[test]
    fn without_a_scale_the_radius_is_in_pixels() {
        let document = document();

        assert_eq!(
            radius_edit(&document, 0, "25"),
            Some(Action::ResizeCircle {
                index: 0,
                radius: 25.0,
            })
        );
    }

    #[test]
    fn with_a_scale_the_radius_is_in_the_circles_unit() {
        let mut document = document();
        calibrate(&mut document);

        // 0.5 cm/px, so 25 cm is 50 px.
        let Some(Action::ResizeCircle { radius, .. }) = radius_edit(&document, 0, "25") else {
            panic!("expected a resize");
        };
        assert!((radius - 50.0).abs() < 1e-9, "{radius}");
    }

    #[test]
    fn a_radius_that_is_not_positive_or_unchanged_is_not_committed() {
        let document = document();

        for text in ["0", "-3", "10", "x"] {
            assert_eq!(radius_edit(&document, 0, text), None, "{text}");
        }
    }
}
