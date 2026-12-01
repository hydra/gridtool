//! Dragging the active object, its points or its bounding-box handles: the live preview while
//! the pointer moves, and the document [`Action`] committed when it is released.

use gridtool::action::Action;
use gridtool::area::Area;
use gridtool::circle::Circle;
use gridtool::document::Document;
use gridtool::geometry::{Bounds, BoundsHandle, Point};
use gridtool::measurement::{Endpoint, Measurement};
use gridtool::object::ObjectId;
use gridtool::route::Route;
use gridtool::shape::DrawnShape;

/// The part of the active object a drag holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grip {
    /// One of the selection box's resize handles: every point stretches with the box.
    Bounds(BoundsHandle),
    /// One of the object's own points (for a measurement, 0 is the start and 1 the end; for
    /// a circle, 0 is the centre and 1 the rim point that sets the radius).
    Point(usize),
    /// The object as a whole: every point moves together.
    Whole,
}

/// The shape of an object that can be dragged.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Measurement(Measurement),
    Area(Area),
    Drawn(DrawnShape),
    Route(Route),
    Circle(Circle),
}

impl Shape {
    /// The shape of the object with `id`, if it is a measurement, an area, a drawn shape, a
    /// route or a circle.
    pub fn of(document: &Document, id: ObjectId) -> Option<Shape> {
        if let Some(index) = document.measurement_index(id) {
            return Some(Shape::Measurement(
                (*document.measurements()[index]).clone(),
            ));
        }
        if let Some(index) = document.shape_index(id) {
            return Some(Shape::Drawn((*document.shapes()[index]).clone()));
        }
        if let Some(index) = document.route_index(id) {
            return Some(Shape::Route((*document.routes()[index]).clone()));
        }
        if let Some(index) = document.circle_index(id) {
            return Some(Shape::Circle((*document.circles()[index]).clone()));
        }
        let index = document.area_index(id)?;
        Some(Shape::Area((*document.areas()[index]).clone()))
    }

    /// The draggable points, in order.
    pub fn points(&self) -> Vec<Point> {
        match self {
            Shape::Measurement(measurement) => Endpoint::ALL
                .map(|endpoint| measurement.point(endpoint))
                .to_vec(),
            Shape::Area(area) => area.points().to_vec(),
            Shape::Drawn(drawn) => drawn.points().to_vec(),
            Shape::Route(route) => route.points().to_vec(),
            Shape::Circle(circle) => vec![circle.center(), circle.rim()],
        }
    }

    pub fn bounds(&self) -> Bounds {
        match self {
            Shape::Measurement(measurement) => measurement.bounds(),
            Shape::Area(area) => area.bounds(),
            Shape::Drawn(drawn) => drawn.bounds(),
            Shape::Route(route) => route.bounds(),
            Shape::Circle(circle) => circle.bounds(),
        }
    }

    /// The shape after `grip` is moved by `(dx, dy)` image pixels, with every point kept
    /// inside `document`. Moving the whole shape stops at the document's edge, so that it
    /// keeps its form. A circle's centre is kept inside, but its edge may go beyond.
    fn dragged(&self, document: &Document, grip: Grip, dx: f64, dy: f64) -> Shape {
        let clamp = |point: Point| document.clamp(point);
        let moved = |point: Point| Point::new(point.x + dx, point.y + dy);
        let (whole_dx, whole_dy) = self.bounds().limit_move(document.bounds(), dx, dy);
        // Clamped too, as rounding could otherwise take a point just past the edge.
        let whole = |point: Point| clamp(Point::new(point.x + whole_dx, point.y + whole_dy));
        match (self, grip) {
            (Shape::Measurement(measurement), Grip::Whole) => {
                Shape::Measurement(measurement.map_points(whole))
            }
            (Shape::Area(area), Grip::Whole) => Shape::Area(area.map_points(whole)),
            (Shape::Drawn(drawn), Grip::Whole) => Shape::Drawn(drawn.map_points(whole)),
            (Shape::Route(route), Grip::Whole) => Shape::Route(route.map_points(whole)),
            (Shape::Measurement(measurement), Grip::Bounds(handle)) => {
                Shape::Measurement(measurement.resized(handle, dx, dy).map_points(clamp))
            }
            (Shape::Measurement(measurement), Grip::Point(index)) => {
                let endpoint = endpoint(index);
                let to = clamp(moved(measurement.point(endpoint)));
                Shape::Measurement(measurement.with_point(endpoint, to))
            }
            (Shape::Area(area), Grip::Bounds(handle)) => {
                Shape::Area(area.resized(handle, dx, dy).map_points(clamp))
            }
            (Shape::Area(area), Grip::Point(index)) => match area.points().get(index) {
                Some(&point) => Shape::Area(area.with_point(index, clamp(moved(point)))),
                None => self.clone(),
            },
            (Shape::Drawn(drawn), Grip::Bounds(handle)) => {
                Shape::Drawn(drawn.resized(handle, dx, dy).map_points(clamp))
            }
            (Shape::Drawn(drawn), Grip::Point(index)) => match drawn.points().get(index) {
                Some(&point) => Shape::Drawn(drawn.with_point(index, clamp(moved(point)))),
                None => self.clone(),
            },
            (Shape::Route(route), Grip::Bounds(handle)) => {
                Shape::Route(route.resized(handle, dx, dy).map_points(clamp))
            }
            (Shape::Route(route), Grip::Point(index)) => match route.points().get(index) {
                Some(&point) => Shape::Route(route.with_point(index, clamp(moved(point)))),
                None => self.clone(),
            },
            (Shape::Circle(circle), Grip::Whole | Grip::Point(0)) => {
                Shape::Circle(circle.moved_to(clamp(moved(circle.center()))))
            }
            (Shape::Circle(circle), Grip::Point(_)) => {
                Shape::Circle(circle.with_rim(moved(circle.rim())))
            }
            (Shape::Circle(circle), Grip::Bounds(handle)) => {
                Shape::Circle(circle.resized(handle, dx, dy))
            }
        }
    }

    /// The action that turns the object at list position `index` from `self` into
    /// `edited` by way of `grip`.
    fn edit_action(&self, edited: &Shape, index: usize, grip: Grip) -> Option<Action> {
        if edited == self {
            return None;
        }
        Some(match (edited, grip) {
            (Shape::Measurement(measurement), Grip::Whole) => Action::MoveMeasurement {
                index,
                start: measurement.start(),
                end: measurement.end(),
            },
            (Shape::Area(area), Grip::Whole) => Action::MoveArea {
                index,
                points: area.points().to_vec(),
            },
            (Shape::Drawn(drawn), Grip::Whole) => Action::MoveShape {
                index,
                points: drawn.points().to_vec(),
            },
            (Shape::Measurement(measurement), Grip::Bounds(_)) => Action::ResizeMeasurement {
                index,
                start: measurement.start(),
                end: measurement.end(),
            },
            (Shape::Measurement(measurement), Grip::Point(point)) => {
                let endpoint = endpoint(point);
                Action::MoveMeasurementPoint {
                    index,
                    endpoint,
                    to: measurement.point(endpoint),
                }
            }
            (Shape::Area(area), Grip::Bounds(_)) => Action::ResizeArea {
                index,
                points: area.points().to_vec(),
            },
            (Shape::Area(area), Grip::Point(point)) => Action::MoveAreaPoint {
                index,
                point,
                to: *area.points().get(point)?,
            },
            (Shape::Drawn(drawn), Grip::Bounds(_)) => Action::ResizeShape {
                index,
                points: drawn.points().to_vec(),
            },
            (Shape::Drawn(drawn), Grip::Point(point)) => Action::MoveShapePoint {
                index,
                point,
                to: *drawn.points().get(point)?,
            },
            (Shape::Route(route), Grip::Whole) => Action::MoveRoute {
                index,
                points: route.points().to_vec(),
            },
            (Shape::Route(route), Grip::Bounds(_)) => Action::ResizeRoute {
                index,
                points: route.points().to_vec(),
            },
            (Shape::Route(route), Grip::Point(point)) => Action::MoveRoutePoint {
                index,
                point,
                to: *route.points().get(point)?,
            },
            (Shape::Circle(circle), Grip::Whole | Grip::Point(0)) => Action::MoveCircle {
                index,
                center: circle.center(),
            },
            (Shape::Circle(circle), Grip::Point(_)) => Action::MoveCircleRim {
                index,
                to: circle.rim(),
            },
            (Shape::Circle(circle), Grip::Bounds(_)) => Action::ResizeCircle {
                index,
                radius: circle.radius(),
            },
        })
    }

    /// The list position of `id` in the list this kind of shape lives in.
    fn index_in(&self, document: &Document, id: ObjectId) -> Option<usize> {
        match self {
            Shape::Measurement(_) => document.measurement_index(id),
            Shape::Area(_) => document.area_index(id),
            Shape::Drawn(_) => document.shape_index(id),
            Shape::Route(_) => document.route_index(id),
            Shape::Circle(_) => document.circle_index(id),
        }
    }
}

fn endpoint(index: usize) -> Endpoint {
    if index == 0 {
        Endpoint::Start
    } else {
        Endpoint::End
    }
}

/// A drag of one grip of the active object, from the press to the pointer's current
/// position.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectDrag {
    grip: Grip,
    press: Point,
    pointer: Point,
    original: Shape,
    preview: Shape,
}

impl ObjectDrag {
    /// Starts dragging `grip` of `shape`, with the pointer pressed at image point `press`.
    pub fn new(shape: Shape, grip: Grip, press: Point) -> Self {
        Self {
            grip,
            press,
            pointer: press,
            preview: shape.clone(),
            original: shape,
        }
    }

    /// The shape as it would be if the drag ended now.
    pub fn preview(&self) -> &Shape {
        &self.preview
    }

    /// The grip as it is now: a resize handle dragged past the opposite edge of the box has
    /// become the handle on that side.
    pub fn grip(&self) -> Grip {
        match self.grip {
            Grip::Bounds(handle) => Grip::Bounds(self.original.bounds().handle_after_drag(
                handle,
                self.pointer.x - self.press.x,
                self.pointer.y - self.press.y,
            )),
            grip => grip,
        }
    }

    /// Updates the preview for the pointer at image point `pointer`: the grip moves by
    /// the pointer's movement since the press.
    pub fn drag_to(&mut self, document: &Document, pointer: Point) {
        self.pointer = pointer;
        self.preview = self.original.dragged(
            document,
            self.grip,
            pointer.x - self.press.x,
            pointer.y - self.press.y,
        );
    }

    /// The action for the drag of object `id`, if it changed anything.
    pub fn finish(self, document: &Document, id: ObjectId) -> Option<Action> {
        let index = self.original.index_in(document, id)?;
        self.original.edit_action(&self.preview, index, self.grip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gridtool::units::LengthUnit;

    /// A 100 × 100 document with the measurement (10, 10)–(40, 30) and the triangle
    /// (50, 50), (90, 50), (70, 90).
    fn document() -> Document {
        let mut document = Document::new(100, 100);
        Action::AddMeasurement(Measurement::new(
            Point::new(10.0, 10.0),
            Point::new(40.0, 30.0),
            LengthUnit::Centimetre,
        ))
        .apply(&mut document)
        .unwrap();
        Action::AddArea(
            Area::new(
                vec![
                    Point::new(50.0, 50.0),
                    Point::new(90.0, 50.0),
                    Point::new(70.0, 90.0),
                ],
                LengthUnit::Centimetre,
            )
            .unwrap(),
        )
        .apply(&mut document)
        .unwrap();
        document
    }

    fn drag(
        document: &Document,
        id: ObjectId,
        grip: Grip,
        press: Point,
        to: Point,
    ) -> Option<Action> {
        let mut drag = ObjectDrag::new(Shape::of(document, id).unwrap(), grip, press);
        drag.drag_to(document, to);
        drag.finish(document, id)
    }

    #[test]
    fn dragging_a_measurement_point_moves_that_end_by_the_pointer_movement() {
        let document = document();
        let id = document.measurements()[0].id();

        // Grabbed 2 px off the end's centre; the end moves by the movement, not to the
        // pointer.
        let action = drag(
            &document,
            id,
            Grip::Point(1),
            Point::new(42.0, 30.0),
            Point::new(52.0, 35.0),
        );

        assert_eq!(
            action,
            Some(Action::MoveMeasurementPoint {
                index: 0,
                endpoint: Endpoint::End,
                to: Point::new(50.0, 35.0),
            })
        );
    }

    #[test]
    fn dragging_an_area_point_moves_only_that_point_and_stays_inside() {
        let document = document();
        let id = document.areas()[0].id();

        let action = drag(
            &document,
            id,
            Grip::Point(2),
            Point::new(70.0, 90.0),
            Point::new(75.0, 150.0),
        );

        assert_eq!(
            action,
            Some(Action::MoveAreaPoint {
                index: 0,
                point: 2,
                to: Point::new(75.0, 100.0),
            })
        );
    }

    #[test]
    fn dragging_an_area_handle_stretches_every_point() {
        let document = document();
        let id = document.areas()[0].id();

        // The bottom edge from y = 90 up to y = 70 halves the height.
        let action = drag(
            &document,
            id,
            Grip::Bounds(BoundsHandle::Bottom),
            Point::new(70.0, 90.0),
            Point::new(70.0, 70.0),
        );

        assert_eq!(
            action,
            Some(Action::ResizeArea {
                index: 0,
                points: vec![
                    Point::new(50.0, 50.0),
                    Point::new(90.0, 50.0),
                    Point::new(70.0, 70.0),
                ],
            })
        );
    }

    #[test]
    fn dragging_a_measurement_handle_resizes_it() {
        let document = document();
        let id = document.measurements()[0].id();

        let action = drag(
            &document,
            id,
            Grip::Bounds(BoundsHandle::Right),
            Point::new(40.0, 20.0),
            Point::new(60.0, 0.0),
        );

        assert_eq!(
            action,
            Some(Action::ResizeMeasurement {
                index: 0,
                start: Point::new(10.0, 10.0),
                end: Point::new(60.0, 30.0),
            })
        );
    }

    /// The document's drawn line (10, 10), (40, 10), (40, 30).
    fn document_with_drawn_line() -> (Document, ObjectId) {
        let mut document = document();
        Action::AddShape(
            DrawnShape::open(
                vec![
                    Point::new(10.0, 10.0),
                    Point::new(40.0, 10.0),
                    Point::new(40.0, 30.0),
                ],
                LengthUnit::Centimetre,
            )
            .unwrap(),
        )
        .apply(&mut document)
        .unwrap();
        let id = document.shapes()[0].id();
        (document, id)
    }

    #[test]
    fn dragging_a_drawn_shapes_point_moves_only_that_point_and_stays_inside() {
        let (document, id) = document_with_drawn_line();

        let action = drag(
            &document,
            id,
            Grip::Point(1),
            Point::new(40.0, 10.0),
            Point::new(50.0, -20.0),
        );

        assert_eq!(
            action,
            Some(Action::MoveShapePoint {
                index: 0,
                point: 1,
                to: Point::new(50.0, 0.0),
            })
        );
    }

    #[test]
    fn dragging_a_drawn_shapes_handle_stretches_every_point() {
        let (document, id) = document_with_drawn_line();

        // The right edge from x = 40 to x = 70 doubles the width.
        let action = drag(
            &document,
            id,
            Grip::Bounds(BoundsHandle::Right),
            Point::new(40.0, 20.0),
            Point::new(70.0, 20.0),
        );

        assert_eq!(
            action,
            Some(Action::ResizeShape {
                index: 0,
                points: vec![
                    Point::new(10.0, 10.0),
                    Point::new(70.0, 10.0),
                    Point::new(70.0, 30.0),
                ],
            })
        );
    }

    #[test]
    fn a_drag_that_changes_nothing_produces_no_action() {
        let document = document();
        let id = document.areas()[0].id();
        let press = Point::new(50.0, 50.0);

        assert_eq!(drag(&document, id, Grip::Point(0), press, press), None);
    }

    #[test]
    fn the_preview_follows_the_pointer() {
        let document = document();
        let id = document.areas()[0].id();
        let mut drag = ObjectDrag::new(
            Shape::of(&document, id).unwrap(),
            Grip::Point(0),
            Point::new(50.0, 50.0),
        );

        drag.drag_to(&document, Point::new(55.0, 45.0));

        assert_eq!(drag.preview().points()[0], Point::new(55.0, 45.0));
        assert_eq!(
            drag.preview().bounds(),
            Bounds::around(Point::new(55.0, 45.0), Point::new(90.0, 90.0))
        );
    }

    #[test]
    fn dragging_the_whole_of_each_kind_moves_every_point_by_the_pointer_movement() {
        let (document, shape_id) = document_with_drawn_line();
        let press = Point::new(30.0, 20.0);
        let to = Point::new(35.0, 28.0);

        assert_eq!(
            drag(
                &document,
                document.measurements()[0].id(),
                Grip::Whole,
                press,
                to
            ),
            Some(Action::MoveMeasurement {
                index: 0,
                start: Point::new(15.0, 18.0),
                end: Point::new(45.0, 38.0),
            })
        );
        assert_eq!(
            drag(&document, document.areas()[0].id(), Grip::Whole, press, to),
            Some(Action::MoveArea {
                index: 0,
                points: vec![
                    Point::new(55.0, 58.0),
                    Point::new(95.0, 58.0),
                    Point::new(75.0, 98.0),
                ],
            })
        );
        assert_eq!(
            drag(&document, shape_id, Grip::Whole, press, to),
            Some(Action::MoveShape {
                index: 0,
                points: vec![
                    Point::new(15.0, 18.0),
                    Point::new(45.0, 18.0),
                    Point::new(45.0, 38.0),
                ],
            })
        );
    }

    #[test]
    fn a_whole_object_stops_at_the_document_edge_and_keeps_its_form() {
        let document = document();
        let id = document.areas()[0].id();

        // The triangle (50, 50), (90, 50), (70, 90) can go 10 right and 10 down, and 50 up.
        let action = drag(
            &document,
            id,
            Grip::Whole,
            Point::new(60.0, 60.0),
            Point::new(160.0, -40.0),
        );

        assert_eq!(
            action,
            Some(Action::MoveArea {
                index: 0,
                points: vec![
                    Point::new(60.0, 0.0),
                    Point::new(100.0, 0.0),
                    Point::new(80.0, 40.0),
                ],
            })
        );
    }

    #[test]
    fn a_move_that_ends_where_it_started_produces_no_action() {
        let document = document();
        let id = document.areas()[0].id();
        let press = Point::new(60.0, 60.0);

        assert_eq!(drag(&document, id, Grip::Whole, press, press), None);
    }

    #[test]
    fn the_grip_of_a_resize_follows_the_pointer_across_the_box() {
        let document = document();
        let id = document.areas()[0].id();
        let handle = Grip::Bounds(BoundsHandle::BottomRight);
        let press = Point::new(90.0, 90.0);
        let mut drag = ObjectDrag::new(Shape::of(&document, id).unwrap(), handle, press);
        assert_eq!(drag.grip(), handle);

        // Past the left edge, at x = 50.
        drag.drag_to(&document, Point::new(40.0, 90.0));
        assert_eq!(drag.grip(), Grip::Bounds(BoundsHandle::BottomLeft));

        // And back.
        drag.drag_to(&document, Point::new(60.0, 90.0));
        assert_eq!(drag.grip(), handle);
    }

    #[test]
    fn grids_have_no_shape() {
        let mut document = document();
        let source = gridtool::grid::GridSource::Measurement(document.measurements()[0].id());
        Action::AddGrid(gridtool::grid::Grid::new(source, LengthUnit::Centimetre))
            .apply(&mut document)
            .unwrap();

        assert_eq!(Shape::of(&document, document.grids()[0].id()), None);
    }
}
