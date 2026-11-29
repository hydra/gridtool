use crate::area::Area;
use crate::calibration::Calibration;
use crate::circle::Circle;
use crate::geometry::{Bounds, Point};
use crate::grid::Grid;
use crate::imaging::DecodedImage;
use crate::measurement::Measurement;
use crate::object::{Identified, ObjectId, ObjectKind};
use crate::route::Route;
use crate::shape::DrawnShape;

/// The image-space shape an object is drawn as, e.g. to tell whether it is in view.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    /// The outline's points, in order.
    pub points: Vec<Point>,
    /// Whether the last point joins the first, so that the outline encloses an area.
    pub closed: bool,
}

/// Every object of a document, for [`Document::from_parts`].
pub(crate) struct Objects {
    pub measurements: Vec<Identified<Measurement>>,
    pub areas: Vec<Identified<Area>>,
    pub grids: Vec<Identified<Grid>>,
    pub shapes: Vec<Identified<DrawnShape>>,
    pub routes: Vec<Identified<Route>>,
    pub circles: Vec<Identified<Circle>>,
}

/// The thing being edited. Modified only through [`crate::action::Action`]s.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    width: u32,
    height: u32,
    calibration: Calibration,
    measurements: Vec<Identified<Measurement>>,
    areas: Vec<Identified<Area>>,
    grids: Vec<Identified<Grid>>,
    shapes: Vec<Identified<DrawnShape>>,
    routes: Vec<Identified<Route>>,
    circles: Vec<Identified<Circle>>,
    /// The image's origin: the point the view rotates about. Always inside the document.
    origin: Point,
    /// Clockwise view rotation in degrees, in [0, 360). Saved with the document so it reopens
    /// the way it was turned; the view pivots about the origin.
    rotation: f64,
    /// The id the next added object will get. Ids are never reused within a history.
    next_object_id: u64,
}

impl Document {
    /// Creates a document of `width` × `height` pixels, with its origin at the centre.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            calibration: Calibration::default(),
            measurements: Vec::new(),
            areas: Vec::new(),
            grids: Vec::new(),
            shapes: Vec::new(),
            routes: Vec::new(),
            circles: Vec::new(),
            origin: Point::new(f64::from(width) / 2.0, f64::from(height) / 2.0),
            rotation: 0.0,
            next_object_id: 1,
        }
    }

    /// The image's origin, in image coordinates.
    pub fn origin(&self) -> Point {
        self.origin
    }

    pub(crate) fn set_origin(&mut self, origin: Point) {
        self.origin = origin;
    }

    /// The clockwise view rotation, in degrees within [0, 360).
    pub fn rotation(&self) -> f64 {
        self.rotation
    }

    /// Sets the view rotation, which must already be normalised (see [`crate::angle`]).
    pub(crate) fn set_rotation(&mut self, degrees: f64) {
        debug_assert!(crate::angle::is_normalized_degrees(degrees));
        self.rotation = degrees;
    }

    /// Creates a document the same size as `image`.
    pub fn sized_to(image: &DecodedImage) -> Self {
        Self::new(image.width, image.height)
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// The document rectangle, from the origin to (width, height).
    pub fn bounds(&self) -> Bounds {
        Bounds::around(
            Point::new(0.0, 0.0),
            Point::new(f64::from(self.width), f64::from(self.height)),
        )
    }

    /// Whether `point` lies within the document (edges included).
    pub fn contains(&self, point: Point) -> bool {
        (0.0..=f64::from(self.width)).contains(&point.x)
            && (0.0..=f64::from(self.height)).contains(&point.y)
    }

    /// The nearest point to `point` that lies within the document.
    pub fn clamp(&self, point: Point) -> Point {
        Point::new(
            point.x.clamp(0.0, f64::from(self.width)),
            point.y.clamp(0.0, f64::from(self.height)),
        )
    }

    pub fn calibration(&self) -> &Calibration {
        &self.calibration
    }

    pub(crate) fn calibration_mut(&mut self) -> &mut Calibration {
        &mut self.calibration
    }

    /// Distance measurements, in the order they were added.
    pub fn measurements(&self) -> &[Identified<Measurement>] {
        &self.measurements
    }

    /// List position of the measurement with `id`, if it exists.
    pub fn measurement_index(&self, id: ObjectId) -> Option<usize> {
        self.measurements.iter().position(|m| m.id() == id)
    }

    /// Area measurements, in the order they were added.
    pub fn areas(&self) -> &[Identified<Area>] {
        &self.areas
    }

    /// List position of the area with `id`, if it exists.
    pub fn area_index(&self, id: ObjectId) -> Option<usize> {
        self.areas.iter().position(|area| area.id() == id)
    }

    /// Grids, in the order they were added.
    pub fn grids(&self) -> &[Identified<Grid>] {
        &self.grids
    }

    /// List position of the grid with `id`, if it exists.
    pub fn grid_index(&self, id: ObjectId) -> Option<usize> {
        self.grids.iter().position(|grid| grid.id() == id)
    }

    /// Route measurements, in the order they were added.
    pub fn routes(&self) -> &[Identified<Route>] {
        &self.routes
    }

    /// List position of the route with `id`, if it exists.
    pub fn route_index(&self, id: ObjectId) -> Option<usize> {
        self.routes.iter().position(|route| route.id() == id)
    }

    /// Circle measurements, in the order they were added.
    pub fn circles(&self) -> &[Identified<Circle>] {
        &self.circles
    }

    /// List position of the circle with `id`, if it exists.
    pub fn circle_index(&self, id: ObjectId) -> Option<usize> {
        self.circles.iter().position(|circle| circle.id() == id)
    }

    /// What sort of object `id` is, or `None` if there is no such object.
    pub fn object_kind(&self, id: ObjectId) -> Option<ObjectKind> {
        if self.measurement_index(id).is_some() {
            Some(ObjectKind::Measurement)
        } else if self.area_index(id).is_some() {
            Some(ObjectKind::Area)
        } else if self.grid_index(id).is_some() {
            Some(ObjectKind::Grid)
        } else if self.shape_index(id).is_some() {
            Some(ObjectKind::Shape)
        } else if self.route_index(id).is_some() {
            Some(ObjectKind::Route)
        } else if self.circle_index(id).is_some() {
            Some(ObjectKind::Circle)
        } else {
            None
        }
    }

    /// Drawn shapes, in the order they were added.
    pub fn shapes(&self) -> &[Identified<DrawnShape>] {
        &self.shapes
    }

    /// List position of the drawn shape with `id`, if it exists.
    pub fn shape_index(&self, id: ObjectId) -> Option<usize> {
        self.shapes.iter().position(|shape| shape.id() == id)
    }

    /// Whether any object with `id` exists.
    pub fn contains_object(&self, id: ObjectId) -> bool {
        self.measurement_index(id).is_some()
            || self.area_index(id).is_some()
            || self.grid_index(id).is_some()
            || self.shape_index(id).is_some()
            || self.route_index(id).is_some()
            || self.circle_index(id).is_some()
    }

    /// The image point to bring into view for an object: the centre of a measurement's
    /// or route's bounding box, the centre of an area ([`Area::center`]), circle or drawn
    /// shape ([`DrawnShape::center`]), or the midpoint of a grid's alignment line. `None` if the
    /// object (or a grid's alignment line) does not exist.
    pub fn object_focus_point(&self, id: ObjectId) -> Option<Point> {
        if let Some(index) = self.measurement_index(id) {
            return Some(self.measurements[index].bounds().center());
        }
        if let Some(index) = self.area_index(id) {
            return Some(self.areas[index].center());
        }
        if let Some(index) = self.shape_index(id) {
            return Some(self.shapes[index].center());
        }
        if let Some(index) = self.route_index(id) {
            return Some(self.routes[index].bounds().center());
        }
        if let Some(index) = self.circle_index(id) {
            return Some(self.circles[index].center());
        }
        let grid = &self.grids[self.grid_index(id)?];
        let (start, end) = grid.source_line(self).ok()?;
        Some(Bounds::around(start, end).center())
    }

    /// The shape of an object: a measurement's line, an area's or circle's closed outline
    /// (a circle's approximated by [`Circle::outline`]), a drawn shape's or route's points, or a grid's alignment line. `None` if the object (or a grid's
    /// alignment line) does not exist.
    pub fn object_outline(&self, id: ObjectId) -> Option<Outline> {
        if let Some(index) = self.shape_index(id) {
            let shape = &self.shapes[index];
            return Some(Outline {
                points: shape.points().to_vec(),
                closed: shape.is_closed(),
            });
        }
        if let Some(index) = self.measurement_index(id) {
            let measurement = &self.measurements[index];
            return Some(Outline {
                points: vec![measurement.start(), measurement.end()],
                closed: false,
            });
        }
        if let Some(index) = self.area_index(id) {
            return Some(Outline {
                points: self.areas[index].points().to_vec(),
                closed: true,
            });
        }
        if let Some(index) = self.route_index(id) {
            return Some(Outline {
                points: self.routes[index].points().to_vec(),
                closed: false,
            });
        }
        if let Some(index) = self.circle_index(id) {
            return Some(Outline {
                points: self.circles[index].outline(),
                closed: true,
            });
        }
        let grid = &self.grids[self.grid_index(id)?];
        let (start, end) = grid.source_line(self).ok()?;
        Some(Outline {
            points: vec![start, end],
            closed: false,
        })
    }

    /// The most recently added object, if it still exists.
    pub fn newest_object(&self) -> Option<ObjectId> {
        let id = ObjectId::new(self.next_object_id.checked_sub(1)?);
        self.contains_object(id).then_some(id)
    }

    pub(crate) fn measurements_mut(&mut self) -> &mut Vec<Identified<Measurement>> {
        &mut self.measurements
    }

    pub(crate) fn routes_mut(&mut self) -> &mut Vec<Identified<Route>> {
        &mut self.routes
    }

    /// Adds a route read from a file, keeping its id. The caller checks the id is free.
    pub(crate) fn add_loaded_route(&mut self, route: Identified<Route>) {
        self.routes.push(route);
    }

    pub(crate) fn circles_mut(&mut self) -> &mut Vec<Identified<Circle>> {
        &mut self.circles
    }

    /// Adds a circle read from a file, keeping its id. The caller checks the id is free.
    pub(crate) fn add_loaded_circle(&mut self, circle: Identified<Circle>) {
        self.circles.push(circle);
    }

    pub(crate) fn areas_mut(&mut self) -> &mut Vec<Identified<Area>> {
        &mut self.areas
    }

    pub(crate) fn grids_mut(&mut self) -> &mut Vec<Identified<Grid>> {
        &mut self.grids
    }

    pub(crate) fn shapes_mut(&mut self) -> &mut Vec<Identified<DrawnShape>> {
        &mut self.shapes
    }

    /// The id the next added object will get.
    pub(crate) fn next_object_id(&self) -> u64 {
        self.next_object_id
    }

    /// Rebuilds a document from its parts, e.g. when loading a saved file. The caller
    /// is responsible for the parts being consistent.
    pub(crate) fn from_parts(
        width: u32,
        height: u32,
        calibration: Calibration,
        objects: Objects,
        origin: Point,
        next_object_id: u64,
    ) -> Self {
        Self {
            width,
            height,
            calibration,
            measurements: objects.measurements,
            areas: objects.areas,
            grids: objects.grids,
            shapes: objects.shapes,
            routes: objects.routes,
            circles: objects.circles,
            origin,
            rotation: 0.0,
            next_object_id,
        }
    }

    pub(crate) fn allocate_object_id(&mut self) -> ObjectId {
        let id = ObjectId::new(self.next_object_id);
        self.next_object_id += 1;
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::units::LengthUnit;

    #[test]
    fn takes_its_size_from_the_image() {
        let image = DecodedImage {
            width: 640,
            height: 480,
            rgba: vec![0; 640 * 480 * 4],
        };

        let document = Document::sized_to(&image);

        assert_eq!((document.width(), document.height()), (640, 480));
    }

    #[test]
    fn the_origin_defaults_to_the_centre() {
        assert_eq!(Document::new(100, 50).origin(), Point::new(50.0, 25.0));
        assert_eq!(Document::new(5, 3).origin(), Point::new(2.5, 1.5));
    }

    #[test]
    fn contains_points_inside_and_on_the_edges() {
        let document = Document::new(100, 50);

        assert!(document.contains(Point::new(0.0, 0.0)));
        assert!(document.contains(Point::new(100.0, 50.0)));
        assert!(document.contains(Point::new(42.5, 10.0)));
        assert!(!document.contains(Point::new(-0.1, 10.0)));
        assert!(!document.contains(Point::new(10.0, 50.1)));
    }

    #[test]
    fn clamps_points_to_its_bounds() {
        let document = Document::new(100, 50);

        assert_eq!(
            document.clamp(Point::new(-5.0, 70.0)),
            Point::new(0.0, 50.0)
        );
        assert_eq!(
            document.clamp(Point::new(20.0, 30.0)),
            Point::new(20.0, 30.0)
        );
    }

    fn add_measurement(document: &mut Document) {
        Action::AddMeasurement(Measurement::new(
            Point::new(1.0, 1.0),
            Point::new(2.0, 2.0),
            LengthUnit::Centimetre,
        ))
        .apply(document)
        .unwrap();
    }

    #[test]
    fn objects_get_distinct_ids_that_survive_deleting_others() {
        let mut document = Document::new(10, 10);
        for _ in 0..3 {
            add_measurement(&mut document);
        }
        let ids: Vec<_> = document.measurements().iter().map(|m| m.id()).collect();
        assert_ne!(ids[0], ids[1]);
        assert_ne!(ids[1], ids[2]);

        Action::DeleteMeasurement { index: 0 }
            .apply(&mut document)
            .unwrap();

        assert_eq!(document.measurement_index(ids[2]), Some(1));
        assert!(!document.contains_object(ids[0]));
    }

    #[test]
    fn the_newest_object_is_the_last_added_while_it_exists() {
        let mut document = Document::new(10, 10);
        assert_eq!(document.newest_object(), None);

        add_measurement(&mut document);
        add_measurement(&mut document);
        assert_eq!(
            document.newest_object(),
            Some(document.measurements()[1].id())
        );

        Action::DeleteMeasurement { index: 1 }
            .apply(&mut document)
            .unwrap();
        assert_eq!(document.newest_object(), None);
    }

    #[test]
    fn ids_are_not_reused_after_a_delete() {
        let mut document = Document::new(10, 10);
        add_measurement(&mut document);
        let first = document.measurements()[0].id();
        Action::DeleteMeasurement { index: 0 }
            .apply(&mut document)
            .unwrap();

        add_measurement(&mut document);

        assert_ne!(document.measurements()[0].id(), first);
    }
}
