//! Interaction state of the Measure circle tool: a placed centre awaiting a click on the
//! circle's edge. Produces document [`Action`]s but never changes the document itself.
//! Existing circles are edited through the selection (centre, rim point and bounding box) and
//! the tool controls.

use gridtool::action::Action;
use gridtool::circle::Circle;
use gridtool::geometry::Point;
use gridtool::style::Styled;
use gridtool::units::LengthUnit;

use super::new_object_settings::NewObjectSettings;

#[derive(Debug)]
pub struct CircleTool {
    pending_center: Option<Point>,
    /// What the next circle gets.
    pub settings: NewObjectSettings,
}

impl Default for CircleTool {
    fn default() -> Self {
        Self {
            pending_center: None,
            settings: NewObjectSettings::for_circles(),
        }
    }
}

impl CircleTool {
    /// The centre of a circle whose size has not been set yet.
    pub fn pending_center(&self) -> Option<Point> {
        self.pending_center
    }

    /// The circle that would be added if the edge were placed at image point `edge`, with
    /// the tool's settings given the calibration's unit: what is shown while sizing it.
    pub fn preview(&self, edge: Point, calibration_unit: LengthUnit) -> Option<Circle> {
        let center = self.pending_center?;
        let mut circle =
            Circle::through(center, edge, self.settings.unit(calibration_unit)).ok()?;
        circle.adopt(&self.settings.style(calibration_unit));
        Some(circle)
    }

    /// A click at image point `point`. The first click places the centre, and must be inside
    /// the document (`inside`); the second, anywhere but on the centre, sets the radius and
    /// returns the action that adds the circle.
    pub fn click(
        &mut self,
        point: Point,
        inside: bool,
        calibration_unit: LengthUnit,
    ) -> Option<Action> {
        if self.pending_center.is_none() {
            if inside {
                self.pending_center = Some(point);
            }
            return None;
        }
        let circle = self.preview(point, calibration_unit)?;
        self.pending_center = None;
        Some(Action::AddCircle(circle))
    }

    /// Abandons a circle in progress.
    pub fn cancel(&mut self) {
        self.pending_center = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gridtool::style::{FillStyle, LineStyle, StyleEdit};

    const UNIT: LengthUnit = LengthUnit::Metre;
    const CENTER: Point = Point::new(10.0, 10.0);

    #[test]
    fn two_clicks_add_one_circle_through_the_second() {
        let mut tool = CircleTool::default();

        assert_eq!(tool.click(CENTER, true, UNIT), None);
        assert_eq!(tool.pending_center(), Some(CENTER));

        let action = tool.click(Point::new(13.0, 14.0), true, UNIT);

        let Some(Action::AddCircle(circle)) = action else {
            panic!("expected a circle, got {action:?}");
        };
        assert_eq!(circle.center(), CENTER);
        assert_eq!(circle.radius(), 5.0);
        // The rim point is where the second click was.
        let rim = circle.rim();
        assert!(
            (rim.x - 13.0).abs() < 1e-9 && (rim.y - 14.0).abs() < 1e-9,
            "{rim:?}"
        );
        assert_eq!(tool.pending_center(), None);
    }

    #[test]
    fn the_centre_must_be_inside_but_the_edge_need_not_be() {
        let mut tool = CircleTool::default();

        assert_eq!(tool.click(CENTER, false, UNIT), None);
        assert_eq!(tool.pending_center(), None);

        tool.click(CENTER, true, UNIT);
        assert!(matches!(
            tool.click(Point::new(-5.0, 10.0), false, UNIT),
            Some(Action::AddCircle(_))
        ));
    }

    #[test]
    fn clicking_the_centre_again_is_ignored() {
        let mut tool = CircleTool::default();
        tool.click(CENTER, true, UNIT);

        assert_eq!(tool.click(CENTER, true, UNIT), None);
        assert_eq!(tool.pending_center(), Some(CENTER));
        assert_eq!(tool.preview(CENTER, UNIT), None);
    }

    #[test]
    fn cancel_drops_the_centre() {
        let mut tool = CircleTool::default();
        tool.click(CENTER, true, UNIT);

        tool.cancel();

        assert_eq!(tool.pending_center(), None);
        assert_eq!(tool.preview(Point::new(20.0, 10.0), UNIT), None);
    }

    #[test]
    fn a_new_circle_gets_the_tools_unit_and_style() {
        let mut tool = CircleTool::default();
        tool.settings.set_unit(LengthUnit::Centimetre);
        tool.settings.apply(StyleEdit::LineStyle(LineStyle::Dashed));
        tool.settings
            .apply(StyleEdit::FillStyle(FillStyle::Lines, 45.0));
        tool.click(CENTER, true, UNIT);

        let Some(Action::AddCircle(circle)) = tool.click(Point::new(20.0, 10.0), true, UNIT) else {
            panic!("expected a circle");
        };
        assert_eq!(circle.unit(), LengthUnit::Centimetre);
        assert_eq!(circle.line().style, LineStyle::Dashed);
        assert_eq!(circle.line().color, gridtool::circle::DEFAULT_COLOR);
        assert_eq!(circle.stored_fill().style, FillStyle::Lines);
    }
}
