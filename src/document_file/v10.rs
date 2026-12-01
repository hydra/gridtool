//! Version 10 of the saved-document format: version 9 with circle measurements.
//!
//! Like every version, these types never change once released. Parts that did not change
//! since earlier versions reuse their types.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::angle;
use crate::circle::{self, Circle};
use crate::document::Document;
use crate::geometry::Point;
use crate::object::{Identified, ObjectId};
use crate::style::Styled;

use super::InvalidDocument;
use super::v1::{CalibrationV1, ColorV1, GridV1, PointV1, UnitV1};
use super::v3::{FillStyleV3, LineStyleV3};
use super::v4::MeasurementV4;
use super::v5::{AreaV5, ShapeV5, stored_fill, stored_line};
use super::v9::{DocumentV9, RouteV9};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentV10 {
    /// The image file, relative to the document file where possible.
    pub image: String,
    /// Image size in pixels; checked against the image when loading.
    pub width: u32,
    pub height: u32,
    pub origin: PointV1,
    /// Clockwise view rotation in degrees, in [0, 360).
    pub rotation: f64,
    pub calibration: CalibrationV1,
    pub measurements: Vec<MeasurementV4>,
    pub areas: Vec<AreaV5>,
    pub grids: Vec<GridV1>,
    pub shapes: Vec<ShapeV5>,
    pub routes: Vec<RouteV9>,
    pub circles: Vec<CircleV10>,
    /// The id the next added object will get.
    pub next_object_id: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CircleV10 {
    pub id: u64,
    /// Inside the document.
    pub center: PointV1,
    /// In image pixels; positive.
    pub radius: f64,
    /// Where the rim point is, in degrees clockwise on screen from the right, in [0, 360).
    /// Files written before it was stored put it at 45°.
    #[serde(default = "default_rim_angle")]
    pub rim_angle: f64,
    pub unit: UnitV1,
    pub line_style: LineStyleV3,
    pub line_color: ColorV1,
    pub line_opacity: f32,
    pub fill_style: FillStyleV3,
    /// `None` if the fill is drawn in the line's colour.
    pub fill_color: Option<ColorV1>,
    /// The real-world distance between fill lines, in `fill_unit`.
    pub fill_spacing: f64,
    pub fill_unit: UnitV1,
    /// Degrees clockwise from vertical, in [0, 360).
    pub fill_angle: f64,
    pub fill_opacity: f32,
}

fn default_rim_angle() -> f64 {
    circle::DEFAULT_RIM_ANGLE
}

impl DocumentV10 {
    fn with_circles(file: DocumentV9, circles: Vec<CircleV10>) -> Self {
        let DocumentV9 {
            image,
            width,
            height,
            origin,
            rotation,
            calibration,
            measurements,
            areas,
            grids,
            shapes,
            routes,
            next_object_id,
        } = file;
        Self {
            image,
            width,
            height,
            origin,
            rotation,
            calibration,
            measurements,
            areas,
            grids,
            shapes,
            routes,
            circles,
            next_object_id,
        }
    }

    /// Everything but the circles, which is all that version 9 has.
    fn without_circles(&self) -> DocumentV9 {
        DocumentV9 {
            image: self.image.clone(),
            width: self.width,
            height: self.height,
            origin: self.origin,
            rotation: self.rotation,
            calibration: self.calibration.clone(),
            measurements: self.measurements.clone(),
            areas: self.areas.clone(),
            grids: self.grids.clone(),
            shapes: self.shapes.clone(),
            routes: self.routes.clone(),
            next_object_id: self.next_object_id,
        }
    }

    /// Describes `document`, whose image is referred to as `image`.
    pub fn describe(document: &Document, image: String) -> Self {
        let circles = document
            .circles()
            .iter()
            .map(|circle| {
                let line = circle.line();
                let fill = circle.stored_fill();
                CircleV10 {
                    id: circle.id().raw(),
                    center: circle.center().into(),
                    radius: circle.radius(),
                    rim_angle: circle.rim_angle(),
                    unit: circle.unit().into(),
                    line_style: line.style.into(),
                    line_color: line.color.into(),
                    line_opacity: line.opacity,
                    fill_style: fill.style.into(),
                    fill_color: fill.color.map(Into::into),
                    fill_spacing: fill.spacing,
                    fill_unit: fill.unit.into(),
                    fill_angle: fill.angle,
                    fill_opacity: fill.opacity,
                }
            })
            .collect();
        Self::with_circles(DocumentV9::describe(document, image), circles)
    }

    /// Re-creates the runtime document, checking everything an action would have checked.
    pub fn to_document(&self) -> Result<Document, InvalidDocument> {
        let mut document = self.without_circles().to_document()?;
        let mut circle_ids = HashSet::new();
        for stored in &self.circles {
            let center = Point::from(stored.center);
            if !document.contains(center) {
                return Err(InvalidDocument::PointOutside(center));
            }
            let mut circle = Circle::new(center, stored.radius, stored.unit.into())
                .map_err(|circle::InvalidRadius(radius)| InvalidDocument::NotPositive(radius))?;
            if !angle::is_normalized_degrees(stored.rim_angle) {
                return Err(InvalidDocument::BadRimAngle(stored.rim_angle));
            }
            circle.set_rim_angle(stored.rim_angle);
            *circle.line_mut() =
                stored_line(stored.line_style, stored.line_color, stored.line_opacity)?;
            *circle.fill_mut().expect("a circle has a fill") = stored_fill(
                stored.fill_style,
                stored.fill_color,
                stored.fill_spacing,
                stored.fill_unit,
                stored.fill_angle,
                stored.fill_opacity,
            )?;
            let id = stored.id;
            let taken = document.contains_object(ObjectId::new(id));
            if id == 0 || id >= self.next_object_id || taken || !circle_ids.insert(id) {
                return Err(InvalidDocument::BadObjectId(id));
            }
            document.add_loaded_circle(Identified::new(ObjectId::new(id), circle));
        }
        Ok(document)
    }
}
