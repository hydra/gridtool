//! Circle measurements: a centre and a radius on the document, whose real-world area is
//! derived from the document's scale calibration.

use std::f64::consts::PI;
use std::fmt;

use crate::angle;
use crate::calibration::{Calibration, ScaleError};
use crate::color::Rgb;
use crate::geometry::{Bounds, BoundsHandle, Point};
use crate::style::{FillAppearance, FillStyle, LineAppearance, LineStyle, Styled};
use crate::tr;
use crate::units::LengthUnit;

/// The colour of a new circle: orange.
pub const DEFAULT_COLOR: Rgb = Rgb::new(255, 128, 0);
/// How opaque the fill of a new circle is.
pub const DEFAULT_FILL_OPACITY: f32 = 0.25;
/// The line of a new circle.
pub const DEFAULT_LINE: LineAppearance = LineAppearance::new(LineStyle::Thick, DEFAULT_COLOR);
/// Where the rim point of a circle made with [`Circle::new`] is: 45° below and to the right
/// of the centre, in degrees clockwise on screen from the right.
pub const DEFAULT_RIM_ANGLE: f64 = 45.0;
/// How many straight edges approximate a circle's outline (e.g. to tell whether it is on
/// screen).
pub const OUTLINE_POINTS: usize = 64;

/// The fill of a new circle, whose fill line distance is in `unit`.
pub const fn default_fill(unit: LengthUnit) -> FillAppearance {
    FillAppearance::new(FillStyle::Solid, DEFAULT_FILL_OPACITY, unit)
}

/// A radius that is not a positive, finite number of image pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InvalidRadius(pub f64);

impl fmt::Display for InvalidRadius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&tr!("error-circle-radius", { radius: self.0 }))
    }
}

impl std::error::Error for InvalidRadius {}

/// Whether `radius` (image pixels) can be a circle's radius.
pub fn is_valid_radius(radius: f64) -> bool {
    radius.is_finite() && radius > 0.0
}

/// A circle in image coordinates, with its own display unit, line and fill.
#[derive(Debug, Clone, PartialEq)]
pub struct Circle {
    center: Point,
    /// In image pixels; always positive and finite.
    radius: f64,
    /// Where the rim point is, in degrees clockwise on screen from the right, in [0, 360).
    rim_angle: f64,
    unit: LengthUnit,
    line: LineAppearance,
    fill: FillAppearance,
}

impl Circle {
    /// A circle about `center` with `radius` image pixels, reported in `unit` and drawn with
    /// the default line and fill.
    pub fn new(center: Point, radius: f64, unit: LengthUnit) -> Result<Self, InvalidRadius> {
        if !is_valid_radius(radius) {
            return Err(InvalidRadius(radius));
        }
        Ok(Self {
            center,
            radius,
            rim_angle: DEFAULT_RIM_ANGLE,
            unit,
            line: DEFAULT_LINE,
            fill: default_fill(unit),
        })
    }

    /// A circle about `center` whose edge passes through `edge`, with its rim point there, or
    /// an error if they are the same point.
    pub fn through(center: Point, edge: Point, unit: LengthUnit) -> Result<Self, InvalidRadius> {
        let mut circle = Self::new(center, distance(center, edge), unit)?;
        circle.rim_angle = angle_to(center, edge);
        Ok(circle)
    }

    pub fn center(&self) -> Point {
        self.center
    }

    /// The radius, in image pixels.
    pub fn radius(&self) -> f64 {
        self.radius
    }

    /// The unit the radius is reported in, and the area in squared.
    pub fn unit(&self) -> LengthUnit {
        self.unit
    }

    /// The fill; unlike [`Styled::fill`], a circle is known to have one.
    pub fn stored_fill(&self) -> FillAppearance {
        self.fill
    }

    /// Real-world area enclosed, in [`Self::unit`] squared: π r², with each axis scaled by
    /// its own calibrated scale.
    pub fn area(&self, calibration: &Calibration) -> Result<f64, ScaleError> {
        let scale = calibration.scale()?;
        let area = PI * self.radius * self.radius * scale.x_per_pixel * scale.y_per_pixel;
        Ok(scale.unit.convert_area(area, self.unit))
    }

    /// Real-world length of the edge in [`Self::unit`]. With different X and Y scales the
    /// circle is an ellipse in the real world, with semi-axes `r·sx` and `r·sy`, whose
    /// perimeter is given by Ramanujan's second approximation; with equal scales it is
    /// exactly 2πr.
    pub fn perimeter(&self, calibration: &Calibration) -> Result<f64, ScaleError> {
        let scale = calibration.scale()?;
        let a = self.radius * scale.x_per_pixel.abs();
        let b = self.radius * scale.y_per_pixel.abs();
        let h = ((a - b) / (a + b)).powi(2);
        let length = PI * (a + b) * (1.0 + 3.0 * h / (10.0 + (4.0 - 3.0 * h).sqrt()));
        Ok(scale.unit.convert(length, self.unit))
    }

    /// Real-world radius in [`Self::unit`]: the radius of a circle with the same real-world
    /// area, so with different X and Y scales it is the radius times their geometric mean.
    pub fn radius_length(&self, calibration: &Calibration) -> Result<f64, ScaleError> {
        let scale = calibration.scale()?;
        let length = self.radius * (scale.x_per_pixel * scale.y_per_pixel).sqrt();
        Ok(scale.unit.convert(length, self.unit))
    }

    /// The radius in image pixels that has the real-world length `length` in
    /// [`Self::unit`] (the inverse of [`Self::radius_length`]).
    pub fn pixels_for_length(
        &self,
        length: f64,
        calibration: &Calibration,
    ) -> Result<f64, ScaleError> {
        let scale = calibration.scale()?;
        let length = self.unit.convert(length, scale.unit);
        Ok(length / (scale.x_per_pixel * scale.y_per_pixel).sqrt())
    }

    /// The square that just contains the circle.
    pub fn bounds(&self) -> Bounds {
        let offset = Point::new(self.radius, self.radius);
        Bounds::around(
            Point::new(self.center.x - offset.x, self.center.y - offset.y),
            Point::new(self.center.x + offset.x, self.center.y + offset.y),
        )
    }

    /// Where the rim point is, in degrees clockwise on screen from the right, in [0, 360).
    pub fn rim_angle(&self) -> f64 {
        self.rim_angle
    }

    /// The rim point: the point on the edge at [`Self::rim_angle`], which can be dragged
    /// around the edge and changes the radius.
    pub fn rim(&self) -> Point {
        let radians = self.rim_angle.to_radians();
        Point::new(
            self.center.x + self.radius * radians.cos(),
            self.center.y + self.radius * radians.sin(),
        )
    }

    /// The circle with its rim point moved to `to`: the radius becomes the distance from the
    /// centre to `to`, and the rim point's angle the direction of `to`. Unchanged if `to` is
    /// the centre.
    pub fn with_rim(&self, to: Point) -> Circle {
        let radius = distance(self.center, to);
        if !is_valid_radius(radius) {
            return self.clone();
        }
        Circle {
            radius,
            rim_angle: angle_to(self.center, to),
            ..self.clone()
        }
    }

    /// [`OUTLINE_POINTS`] points evenly spaced around the edge, clockwise on screen from the
    /// rightmost.
    pub fn outline(&self) -> Vec<Point> {
        self.outline_with(OUTLINE_POINTS)
    }

    /// `count` points evenly spaced around the edge, clockwise on screen from the rightmost.
    pub fn outline_with(&self, count: usize) -> Vec<Point> {
        (0..count)
            .map(|step| {
                let angle = step as f64 / count as f64 * 2.0 * PI;
                Point::new(
                    self.center.x + self.radius * angle.cos(),
                    self.center.y + self.radius * angle.sin(),
                )
            })
            .collect()
    }

    /// The circle moved so that its centre is at `center`.
    pub fn moved_to(&self, center: Point) -> Circle {
        Circle {
            center,
            ..self.clone()
        }
    }

    /// The circle with `radius` image pixels, or unchanged if that is not a valid radius.
    pub fn with_radius(&self, radius: f64) -> Circle {
        if !is_valid_radius(radius) {
            return self.clone();
        }
        Circle {
            radius,
            ..self.clone()
        }
    }

    /// The circle after dragging bounding-box `handle` by `(dx, dy)` image pixels. The centre
    /// stays where it is, so the circle stays a circle: the radius becomes the distance from
    /// the centre to where the handle is now, along each axis the handle moves on, whichever
    /// is larger.
    pub fn resized(&self, handle: BoundsHandle, dx: f64, dy: f64) -> Circle {
        let at = self.bounds().handle_point(handle);
        let (x_edge, y_edge) = handle.edges();
        let x = x_edge.map(|_| (at.x + dx - self.center.x).abs());
        let y = y_edge.map(|_| (at.y + dy - self.center.y).abs());
        let radius = [x, y].into_iter().flatten().fold(0.0, f64::max);
        self.with_radius(radius)
    }

    pub(crate) fn set_center(&mut self, center: Point) {
        self.center = center;
    }

    /// Sets the radius; the caller checks it with [`is_valid_radius`].
    pub(crate) fn set_radius(&mut self, radius: f64) {
        self.radius = radius;
    }

    pub(crate) fn set_unit(&mut self, unit: LengthUnit) {
        self.unit = unit;
    }

    /// Sets the rim point's angle, wrapped into [0, 360).
    pub(crate) fn set_rim_angle(&mut self, degrees: f64) {
        self.rim_angle = angle::normalize_degrees(degrees);
    }
}

fn distance(a: Point, b: Point) -> f64 {
    (b.x - a.x).hypot(b.y - a.y)
}

/// The direction from `from` to `to`, in degrees clockwise on screen from the right, in
/// [0, 360).
fn angle_to(from: Point, to: Point) -> f64 {
    angle::normalize_degrees((to.y - from.y).atan2(to.x - from.x).to_degrees())
}

impl Styled for Circle {
    fn line(&self) -> LineAppearance {
        self.line
    }

    fn fill(&self) -> Option<FillAppearance> {
        Some(self.fill)
    }

    fn line_mut(&mut self) -> &mut LineAppearance {
        &mut self.line
    }

    fn fill_mut(&mut self) -> Option<&mut FillAppearance> {
        Some(&mut self.fill)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::calibration::{CalibrationMethod, Line, ScalePoints};
    use crate::document::Document;

    /// A calibration of 0.5 cm/px horizontally and 0.25 cm/px vertically.
    fn calibrated() -> Calibration {
        let mut document = Document::new(500, 500);
        let points = ScalePoints::new(
            CalibrationMethod::ThreePoint,
            vec![
                Point::new(10.0, 10.0),
                Point::new(110.0, 10.0),
                Point::new(110.0, 210.0),
            ],
        )
        .unwrap();
        for action in [
            Action::SetScalePoints(points),
            Action::SetDistance {
                line: Line::A,
                distance: Some(50.0),
            },
            Action::SetDistance {
                line: Line::B,
                distance: Some(50.0),
            },
        ] {
            action.apply(&mut document).unwrap();
        }
        document.calibration().clone()
    }

    fn circle(radius: f64, unit: LengthUnit) -> Circle {
        Circle::new(Point::new(100.0, 100.0), radius, unit).unwrap()
    }

    fn assert_near(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-9, "{actual} != {expected}");
    }

    #[test]
    fn needs_a_positive_finite_radius() {
        let center = Point::new(1.0, 1.0);
        for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(Circle::new(center, radius, LengthUnit::Metre).is_err());
        }
        assert!(Circle::through(center, center, LengthUnit::Metre).is_err());

        let circle = Circle::through(center, Point::new(4.0, 5.0), LengthUnit::Metre).unwrap();
        assert_eq!(circle.radius(), 5.0);
        assert_eq!(circle.line().color, DEFAULT_COLOR);
    }

    #[test]
    fn area_is_pi_r_squared_with_both_axis_scales_and_the_unit() {
        // 40 px is 20 cm across and 10 cm down: an ellipse of 20 × 10 cm semi-axes, 200π cm².
        let centimetres = circle(40.0, LengthUnit::Centimetre)
            .area(&calibrated())
            .unwrap();
        assert_near(centimetres, 200.0 * PI);
        let metres = circle(40.0, LengthUnit::Metre).area(&calibrated()).unwrap();
        assert_near(metres, 0.02 * PI);
    }

    #[test]
    fn radius_length_uses_the_geometric_mean_of_the_scales() {
        // √(0.5 · 0.25) = 0.353… cm/px; 40 px = √200 cm, so π r² is the area.
        let circle = circle(40.0, LengthUnit::Centimetre);
        let radius = circle.radius_length(&calibrated()).unwrap();
        assert_near(radius, 200f64.sqrt());
        assert_near(PI * radius * radius, circle.area(&calibrated()).unwrap());

        let back = circle.pixels_for_length(radius, &calibrated()).unwrap();
        assert_near(back, 40.0);
    }

    #[test]
    fn perimeter_is_that_of_the_real_world_ellipse() {
        // Semi-axes of 20 cm and 10 cm: Ramanujan gives 96.884… cm.
        let centimetres = circle(40.0, LengthUnit::Centimetre)
            .perimeter(&calibrated())
            .unwrap();
        assert!((centimetres - 96.88448).abs() < 1e-4, "{centimetres}");
        let metres = circle(40.0, LengthUnit::Metre)
            .perimeter(&calibrated())
            .unwrap();
        assert!((metres - 0.9688448).abs() < 1e-6, "{metres}");
    }

    #[test]
    fn with_equal_scales_the_perimeter_is_two_pi_r() {
        let mut document = Document::new(500, 500);
        let points = ScalePoints::new(
            CalibrationMethod::TwoPoint,
            vec![Point::new(0.0, 0.0), Point::new(100.0, 0.0)],
        )
        .unwrap();
        Action::SetScalePoints(points).apply(&mut document).unwrap();
        Action::SetDistance {
            line: Line::A,
            distance: Some(50.0),
        }
        .apply(&mut document)
        .unwrap();

        // 0.5 cm/px: radius 40 px is 20 cm.
        let perimeter = circle(40.0, LengthUnit::Centimetre)
            .perimeter(document.calibration())
            .unwrap();
        assert_near(perimeter, 40.0 * PI);
    }

    #[test]
    fn measurements_are_unavailable_without_a_scale() {
        let circle = circle(10.0, LengthUnit::Metre);
        let none = Calibration::default();
        assert_eq!(circle.perimeter(&none), Err(ScaleError::MissingPoints));
        assert_eq!(circle.area(&none), Err(ScaleError::MissingPoints));
        assert_eq!(circle.radius_length(&none), Err(ScaleError::MissingPoints));
    }

    #[test]
    fn bounds_rim_and_outline() {
        let circle = circle(10.0, LengthUnit::Metre);

        assert_eq!(
            circle.bounds(),
            Bounds::around(Point::new(90.0, 90.0), Point::new(110.0, 110.0))
        );
        let rim = circle.rim();
        assert_near(distance(circle.center(), rim), 10.0);
        assert!(rim.x > 100.0 && rim.y > 100.0);
        assert_eq!(circle.rim_angle(), DEFAULT_RIM_ANGLE);
        let outline = circle.outline();
        assert_eq!(outline.len(), OUTLINE_POINTS);
        assert_eq!(outline[0], Point::new(110.0, 100.0));
        for point in outline {
            assert_near(distance(circle.center(), point), 10.0);
        }
    }

    #[test]
    fn resizing_keeps_the_centre_and_stays_a_circle() {
        let circle = circle(10.0, LengthUnit::Metre);

        let wider = circle.resized(BoundsHandle::Right, 5.0, 3.0);
        assert_eq!((wider.center(), wider.radius()), (circle.center(), 15.0));

        let smaller = circle.resized(BoundsHandle::Top, 0.0, 4.0);
        assert_eq!(smaller.radius(), 6.0);

        // A corner follows whichever axis moved further from the centre.
        let corner = circle.resized(BoundsHandle::TopLeft, -2.0, -6.0);
        assert_eq!(corner.radius(), 16.0);

        // Past the centre, the handle measures from the other side.
        let flipped = circle.resized(BoundsHandle::Right, -25.0, 0.0);
        assert_eq!(flipped.radius(), 15.0);

        // Exactly onto the centre is no circle at all, so nothing changes.
        assert_eq!(circle.resized(BoundsHandle::Left, 10.0, 0.0), circle);
    }

    #[test]
    fn a_circle_through_a_point_has_its_rim_point_there() {
        let circle = Circle::through(
            Point::new(10.0, 10.0),
            Point::new(10.0, 4.0),
            LengthUnit::Metre,
        )
        .unwrap();

        assert_eq!(circle.rim_angle(), 270.0);
        assert_near(circle.rim().x, 10.0);
        assert_near(circle.rim().y, 4.0);
    }

    #[test]
    fn moving_the_rim_point_sets_the_radius_and_where_it_is() {
        let circle = circle(10.0, LengthUnit::Metre);

        let moved = circle.with_rim(Point::new(80.0, 100.0));
        assert_eq!(moved.radius(), 20.0);
        assert_eq!(moved.rim_angle(), 180.0);
        assert_eq!(moved.center(), circle.center());

        // Onto the centre is no circle at all, so nothing changes.
        assert_eq!(circle.with_rim(circle.center()), circle);
    }

    #[test]
    fn resizing_keeps_the_rim_point_where_it_is() {
        let circle = circle(10.0, LengthUnit::Metre).with_rim(Point::new(100.0, 90.0));

        let resized = circle.resized(BoundsHandle::Right, 5.0, 0.0);

        assert_eq!(resized.rim_angle(), 270.0);
        assert_eq!(resized.radius(), 15.0);
    }

    #[test]
    fn moving_keeps_the_radius() {
        let moved = circle(10.0, LengthUnit::Metre).moved_to(Point::new(5.0, 6.0));

        assert_eq!(moved.center(), Point::new(5.0, 6.0));
        assert_eq!(moved.radius(), 10.0);
    }
}
