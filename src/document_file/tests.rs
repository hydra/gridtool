use super::*;
use crate::action::{Action, StyleTarget};
use crate::area::Area;
use crate::calibration::{CalibrationMethod, Line, ScalePoints};
use crate::circle::Circle;
use crate::color::Rgb;
use crate::grid::{CellDimension, CellShape, Grid, GridSource};
use crate::measurement::Measurement;
use crate::route::Route;
use crate::shape::DrawnShape;
use crate::style::{FillStyle, LineStyle, StyleEdit, Styled};
use crate::units::LengthUnit;

/// A document using every feature: calibration, measurements with a gap in their ids and
/// a changed colour, areas with every property changed, grids with every property
/// changed (one aligned to a deleted measurement), drawn shapes (a styled line and a
/// closed shape with every property changed), a moved origin, a rotated view and a styled route.
fn rich_document() -> Document {
    let mut document = Document::new(200, 100);
    let measurement = |x: f64| {
        Action::AddMeasurement(Measurement::new(
            Point::new(x, 10.0),
            Point::new(x + 20.0, 60.0),
            LengthUnit::Centimetre,
        ))
    };
    let actions = [
        Action::SetScalePoints(
            ScalePoints::new(
                CalibrationMethod::FourPoint,
                vec![
                    Point::new(1.0, 2.0),
                    Point::new(101.0, 2.0),
                    Point::new(5.5, 3.0),
                    Point::new(5.5, 93.25),
                ],
            )
            .unwrap(),
        ),
        Action::SetDistance {
            line: Line::A,
            distance: Some(12.5),
        },
        Action::SetDistance {
            line: Line::B,
            distance: Some(0.3),
        },
        Action::SetUnit(LengthUnit::Metre),
        Action::SetRotation(247.25),
        Action::AddRoute(
            Route::new(
                vec![
                    Point::new(5.0, 5.0),
                    Point::new(60.0, 5.0),
                    Point::new(60.0, 95.5),
                ],
                LengthUnit::Metre,
            )
            .unwrap(),
        ),
        Action::SetStyle {
            target: StyleTarget::Route(0),
            edit: StyleEdit::LineColor(Rgb::new(9, 8, 7)),
        },
        // A circle reaching past the document's edge, which is allowed.
        Action::AddCircle(Circle::new(Point::new(20.5, 30.0), 45.25, LengthUnit::Metre).unwrap()),
        Action::MoveCircleRim {
            index: 0,
            to: Point::new(2.0, 99.5),
        },
        Action::SetStyle {
            target: StyleTarget::Circle(0),
            edit: StyleEdit::FillStyle(FillStyle::Lines, 30.0),
        },
        Action::SetStyle {
            target: StyleTarget::Circle(0),
            edit: StyleEdit::FillColor(Some(Rgb::new(4, 5, 6))),
        },
        measurement(10.0),
        measurement(50.0),
        measurement(90.0),
        Action::SetMeasurementUnit {
            index: 2,
            unit: LengthUnit::Metre,
        },
        Action::SetStyle {
            target: StyleTarget::Measurement(0),
            edit: StyleEdit::LineColor(Rgb::new(200, 100, 0)),
        },
        Action::AddArea(
            Area::new(
                vec![
                    Point::new(10.0, 10.0),
                    Point::new(60.0, 15.5),
                    Point::new(30.0, 40.0),
                    Point::new(20.0, 25.0),
                ],
                LengthUnit::Centimetre,
            )
            .unwrap(),
        ),
        Action::DuplicateArea { index: 0 },
        Action::SetAreaUnit {
            index: 1,
            unit: LengthUnit::Metre,
        },
        Action::SetStyle {
            target: StyleTarget::Area(1),
            edit: StyleEdit::LineColor(Rgb::new(1, 2, 3)),
        },
        Action::SetStyle {
            target: StyleTarget::Area(1),
            edit: StyleEdit::LineStyle(LineStyle::Thin),
        },
        Action::SetStyle {
            target: StyleTarget::Area(1),
            edit: StyleEdit::FillStyle(FillStyle::Lines, 90.0),
        },
        Action::SetStyle {
            target: StyleTarget::Area(1),
            edit: StyleEdit::FillColor(Some(Rgb::new(7, 8, 9))),
        },
        Action::SetStyle {
            target: StyleTarget::Area(1),
            edit: StyleEdit::FillSpacing(2.5),
        },
        Action::SetStyle {
            target: StyleTarget::Area(1),
            edit: StyleEdit::FillAngle(45.0),
        },
        Action::SetStyle {
            target: StyleTarget::Area(1),
            edit: StyleEdit::FillOpacity(0.75),
        },
        Action::SetStyle {
            target: StyleTarget::Measurement(0),
            edit: StyleEdit::LineStyle(LineStyle::Dashed),
        },
        Action::SetStyle {
            target: StyleTarget::Measurement(0),
            edit: StyleEdit::LineOpacity(0.5),
        },
        Action::DeleteArea { index: 0 },
        Action::AddGrid(Grid::new(GridSource::ScaleLine(Line::B), LengthUnit::Metre)),
        Action::SetGridShape {
            index: 0,
            shape: CellShape::Rectangle,
        },
        Action::SetGridSize {
            index: 0,
            dimension: CellDimension::B,
            size: 0.01,
        },
        Action::SetGridColor {
            index: 0,
            color: Rgb::new(12, 34, 56),
        },
        Action::SetGridOpacity {
            index: 0,
            opacity: 0.25,
        },
        Action::SetOrigin(Point::new(33.5, 66.25)),
        Action::AddShape(
            DrawnShape::open(
                vec![Point::new(1.0, 1.0), Point::new(30.5, 40.0)],
                LengthUnit::Centimetre,
            )
            .unwrap(),
        ),
        Action::SetStyle {
            target: StyleTarget::Shape(0),
            edit: StyleEdit::LineStyle(LineStyle::Dashed),
        },
        Action::SetStyle {
            target: StyleTarget::Shape(0),
            edit: StyleEdit::LineColor(Rgb::new(10, 20, 30)),
        },
        Action::SetStyle {
            target: StyleTarget::Shape(0),
            edit: StyleEdit::LineOpacity(0.75),
        },
        Action::AddShape(
            DrawnShape::closed(
                vec![
                    Point::new(5.0, 5.0),
                    Point::new(50.0, 5.0),
                    Point::new(50.0, 45.0),
                ],
                LengthUnit::Metre,
            )
            .unwrap(),
        ),
        Action::SetStyle {
            target: StyleTarget::Shape(1),
            edit: StyleEdit::LineStyle(LineStyle::Thick),
        },
        Action::SetStyle {
            target: StyleTarget::Shape(1),
            edit: StyleEdit::FillStyle(FillStyle::Crosshatch, 90.0),
        },
        Action::SetStyle {
            target: StyleTarget::Shape(1),
            edit: StyleEdit::FillColor(Some(Rgb::new(40, 50, 60))),
        },
        Action::SetStyle {
            target: StyleTarget::Shape(1),
            edit: StyleEdit::FillSpacing(100.0),
        },
        Action::SetStyle {
            target: StyleTarget::Shape(1),
            edit: StyleEdit::FillUnit(LengthUnit::Centimetre),
        },
        Action::SetStyle {
            target: StyleTarget::Shape(1),
            edit: StyleEdit::FillAngle(22.5),
        },
        Action::SetStyle {
            target: StyleTarget::Shape(1),
            edit: StyleEdit::FillOpacity(0.125),
        },
    ];
    for action in actions {
        action.apply(&mut document).unwrap();
    }
    // A grid aligned to measurement 2, which is then deleted.
    let doomed = document.measurements()[1].id();
    Action::AddGrid(Grid::new(
        GridSource::Measurement(doomed),
        LengthUnit::Centimetre,
    ))
    .apply(&mut document)
    .unwrap();
    Action::DeleteMeasurement { index: 1 }
        .apply(&mut document)
        .unwrap();
    document
}

#[test]
fn a_document_survives_a_round_trip_exactly() {
    let document = rich_document();

    let text = DocumentFile::describe(&document, "photo.png".to_owned())
        .to_ron()
        .unwrap();
    let file = DocumentFile::from_ron(&text).unwrap();

    assert_eq!(file.image(), "photo.png");
    assert_eq!(file.to_document().unwrap(), document);
}

#[test]
fn the_round_trip_keeps_ids_so_new_objects_do_not_reuse_them() {
    let document = rich_document();
    let mut loaded = DocumentFile::describe(&document, String::new())
        .to_document()
        .unwrap();
    let mut original = document.clone();

    for document in [&mut loaded, &mut original] {
        Action::DuplicateGrid { index: 0 }.apply(document).unwrap();
    }

    assert_eq!(loaded, original);
}

#[test]
fn files_are_tagged_with_their_format_version() {
    let text = DocumentFile::describe(&Document::new(4, 3), "a.png".to_owned())
        .to_ron()
        .unwrap();

    assert!(text.starts_with("V10("), "{text}");
}

/// A version 1 file exactly as the first release writes it. It must always load.
const VERSION_1_SAMPLE: &str = r#"V1((
    image: "images/photo.png",
    width: 200,
    height: 100,
    origin: (x: 33.5, y: 66.25),
    calibration: (
        points: Some((method: ThreePoint, points: [(x: 0.0, y: 0.0), (x: 20.0, y: 0.0), (x: 20.0, y: 40.0)])),
        distance_a: Some(20.0),
        distance_b: None,
        unit: Metre,
    ),
    measurements: [(id: 1, start: (x: 1.0, y: 2.0), end: (x: 3.0, y: 4.0), unit: Centimetre)],
    grids: [(
        id: 3,
        source: Measurement(1),
        shape: Rectangle,
        size_a: 10.0,
        size_b: 2.5,
        unit: Centimetre,
        color: (r: 0, g: 255, b: 0),
        opacity: 0.5,
    )],
    next_object_id: 4,
))"#;

#[test]
fn version_1_files_load() {
    let file = DocumentFile::from_ron(VERSION_1_SAMPLE).unwrap();
    let document = file.to_document().unwrap();

    assert_eq!(file.image(), "images/photo.png");
    assert_eq!((document.width(), document.height()), (200, 100));
    assert_eq!(document.origin(), Point::new(33.5, 66.25));
    assert_eq!(document.calibration().distance(Line::A), Some(20.0));
    assert_eq!(document.calibration().distance(Line::B), None);
    assert_eq!(document.calibration().unit(), LengthUnit::Metre);
    let measurement = &document.measurements()[0];
    assert_eq!(measurement.end(), Point::new(3.0, 4.0));
    let grid = &document.grids()[0];
    assert_eq!(grid.source(), GridSource::Measurement(measurement.id()));
    assert_eq!(grid.cell_size(), (10.0, 2.5));
    assert_eq!(document.next_object_id(), 4);
}

/// A version 2 file exactly as the release that added areas writes it. It must always
/// load.
const VERSION_2_SAMPLE: &str = r#"V2((
    image: "photo.png",
    width: 200,
    height: 100,
    origin: (x: 100.0, y: 50.0),
    calibration: (
        points: None,
        distance_a: None,
        distance_b: None,
        unit: Centimetre,
    ),
    measurements: [(id: 1, start: (x: 1.0, y: 2.0), end: (x: 3.0, y: 4.0), unit: Metre, color: (r: 255, g: 0, b: 0))],
    areas: [(
        id: 2,
        points: [(x: 10.0, y: 10.0), (x: 50.0, y: 10.0), (x: 50.0, y: 40.0)],
        unit: Metre,
        color: (r: 0, g: 255, b: 255),
    )],
    grids: [],
    next_object_id: 3,
))"#;

#[test]
fn version_1_files_get_default_colours_and_no_areas() {
    let document = DocumentFile::from_ron(VERSION_1_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    assert_eq!(document.measurements()[0].line().color, Rgb::BLUE);
    assert!(document.areas().is_empty());
    assert!(document.shapes().is_empty());
}

/// A version 3 file exactly as the release that added drawn shapes writes it. It must
/// always load.
const VERSION_3_SAMPLE: &str = r#"V3((
    image: "photo.png",
    width: 200,
    height: 100,
    origin: (x: 100.0, y: 50.0),
    calibration: (
        points: None,
        distance_a: None,
        distance_b: None,
        unit: Centimetre,
    ),
    measurements: [],
    areas: [],
    grids: [],
    shapes: [(
        id: 1,
        points: [(x: 1.0, y: 2.0), (x: 30.0, y: 2.0)],
        closed: false,
        line_style: Dashed,
        line_color: (r: 1, g: 2, b: 3),
        line_opacity: 0.75,
        fill_style: None,
        fill_color: (r: 255, g: 128, b: 0),
        fill_spacing: 10.0,
        fill_unit: Centimetre,
        fill_angle: 0.0,
        fill_opacity: 0.5,
    ), (
        id: 2,
        points: [(x: 10.0, y: 10.0), (x: 50.0, y: 10.0), (x: 50.0, y: 40.0)],
        closed: true,
        line_style: Thick,
        line_color: (r: 255, g: 128, b: 0),
        line_opacity: 1.0,
        fill_style: Crosshatch,
        fill_color: (r: 4, g: 5, b: 6),
        fill_spacing: 2.5,
        fill_unit: Metre,
        fill_angle: 45.0,
        fill_opacity: 0.25,
    )],
    next_object_id: 3,
))"#;

#[test]
fn version_3_files_load() {
    let document = DocumentFile::from_ron(VERSION_3_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    let [line, closed] = document.shapes() else {
        panic!("expected two shapes");
    };
    assert!(!line.is_closed());
    assert_eq!(line.points()[1], Point::new(30.0, 2.0));
    assert_eq!(line.line().style, LineStyle::Dashed);
    assert_eq!(line.line().color, Rgb::new(1, 2, 3));
    assert_eq!(line.line().opacity, 0.75);
    assert!(closed.is_closed());
    assert_eq!(closed.line().style, LineStyle::Thick);
    assert_eq!(closed.stored_fill().style, FillStyle::Crosshatch);
    assert_eq!(closed.stored_fill().color, Some(Rgb::new(4, 5, 6)));
    assert_eq!(closed.stored_fill().spacing, 2.5);
    assert_eq!(closed.stored_fill().unit, LengthUnit::Metre);
    assert_eq!(closed.stored_fill().angle, 135.0);
    assert_eq!(closed.stored_fill().opacity, 0.25);
    assert_eq!(document.next_object_id(), 3);
}

#[test]
fn version_2_files_load_without_shapes() {
    let document = DocumentFile::from_ron(VERSION_2_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    assert!(document.shapes().is_empty());
}

#[test]
fn invalid_shapes_are_rejected() {
    let valid = || match DocumentFile::from_ron(VERSION_3_SAMPLE).unwrap() {
        DocumentFile::V3(file) => DocumentV5::from(DocumentV4::from(file)),
        _ => unreachable!("the sample is version 3"),
    };
    type Corruption = fn(&mut DocumentV5);
    let cases: [(Corruption, InvalidDocument); 9] = [
        (
            |f| f.shapes[0].points.truncate(1),
            InvalidDocument::TooFewShapePoints(1),
        ),
        (
            |f| f.shapes[1].points.truncate(2),
            InvalidDocument::TooFewShapePoints(2),
        ),
        (
            |f| f.shapes[0].points[0].x = 201.0,
            InvalidDocument::PointOutside(Point::new(201.0, 2.0)),
        ),
        (
            |f| f.shapes[0].fill_style = f.shapes[1].fill_style,
            InvalidDocument::FilledOpenShape(1),
        ),
        (
            |f| f.shapes[1].line_opacity = 1.5,
            InvalidDocument::BadOpacity(1.5),
        ),
        (
            |f| f.shapes[1].fill_spacing = 0.0,
            InvalidDocument::NotPositive(0.0),
        ),
        (
            |f| f.shapes[1].fill_angle = 360.0,
            InvalidDocument::BadFillAngle(360.0),
        ),
        (
            |f| f.shapes[1].fill_angle = -1.0,
            InvalidDocument::BadFillAngle(-1.0),
        ),
        (|f| f.shapes[1].id = 1, InvalidDocument::BadObjectId(1)),
    ];

    for (corrupt, expected) in cases {
        let mut file = valid();
        corrupt(&mut file);
        assert_eq!(file.to_document(), Err(expected));
    }
}

#[test]
fn version_2_files_load() {
    let document = DocumentFile::from_ron(VERSION_2_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    let measurement = &document.measurements()[0];
    assert_eq!(measurement.line().color, Rgb::new(255, 0, 0));
    assert_eq!(measurement.unit(), LengthUnit::Metre);
    let area = &document.areas()[0];
    assert_eq!(area.points().len(), 3);
    assert_eq!(area.points()[1], Point::new(50.0, 10.0));
    assert_eq!(area.unit(), LengthUnit::Metre);
    assert_eq!(area.line().color, Rgb::CYAN);
    assert_eq!(document.next_object_id(), 3);
}

#[test]
fn earlier_files_keep_how_their_measurements_and_areas_looked() {
    let document = DocumentFile::from_ron(VERSION_2_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    let line = document.measurements()[0].line();
    assert_eq!(line.style, LineStyle::Thick);
    assert_eq!(line.color, Rgb::new(255, 0, 0));
    assert_eq!(line.opacity, 1.0);

    let area = &document.areas()[0];
    assert_eq!(area.line().style, LineStyle::Thick);
    assert_eq!(area.line().color, Rgb::CYAN);
    assert_eq!(area.line().opacity, 1.0);
    let fill = area.stored_fill();
    assert_eq!(fill.style, FillStyle::Solid);
    assert_eq!(fill.color, Some(Rgb::CYAN));
    assert_eq!(fill.opacity, 0.25);
    assert_eq!(fill.spacing, 10.0);
    assert_eq!(fill.unit, area.unit());
    assert_eq!(fill.angle, 90.0);
}

/// A version 4 file exactly as the release that added measurement and area styles writes it.
/// It must always load.
const VERSION_4_SAMPLE: &str = r#"V4((
    image: "photo.png",
    width: 200,
    height: 100,
    origin: (x: 100.0, y: 50.0),
    calibration: (
        points: None,
        distance_a: None,
        distance_b: None,
        unit: Centimetre,
    ),
    measurements: [(
        id: 1,
        start: (x: 10.0, y: 10.0),
        end: (x: 50.0, y: 10.0),
        unit: Metre,
        line_style: Dashed,
        line_color: (r: 1, g: 2, b: 3),
        line_opacity: 0.75,
    )],
    areas: [(
        id: 2,
        points: [(x: 10.0, y: 10.0), (x: 50.0, y: 10.0), (x: 30.0, y: 40.0)],
        unit: Metre,
        line_style: Thin,
        line_color: (r: 4, g: 5, b: 6),
        line_opacity: 0.5,
        fill_style: Crosshatch,
        fill_color: (r: 7, g: 8, b: 9),
        fill_spacing: 2.5,
        fill_unit: Centimetre,
        fill_angle: 45.0,
        fill_opacity: 0.25,
    )],
    grids: [],
    shapes: [],
    next_object_id: 3,
))"#;

#[test]
fn version_4_files_load() {
    let document = DocumentFile::from_ron(VERSION_4_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    let line = document.measurements()[0].line();
    assert_eq!(line.style, LineStyle::Dashed);
    assert_eq!(line.color, Rgb::new(1, 2, 3));
    assert_eq!(line.opacity, 0.75);

    let area = &document.areas()[0];
    assert_eq!(area.line().style, LineStyle::Thin);
    assert_eq!(area.line().color, Rgb::new(4, 5, 6));
    assert_eq!(area.line().opacity, 0.5);
    let fill = area.stored_fill();
    assert_eq!(fill.style, FillStyle::Crosshatch);
    assert_eq!(fill.color, Some(Rgb::new(7, 8, 9)));
    assert_eq!(fill.spacing, 2.5);
    assert_eq!(fill.unit, LengthUnit::Centimetre);
    assert_eq!(fill.angle, 135.0);
    assert_eq!(fill.opacity, 0.25);
}

/// A version 5 file exactly as the release that made fill colours optional writes it. It
/// must always load.
const VERSION_5_SAMPLE: &str = r#"V5((
    image: "photo.png",
    width: 200,
    height: 100,
    origin: (x: 100.0, y: 50.0),
    calibration: (
        points: None,
        distance_a: None,
        distance_b: None,
        unit: Centimetre,
    ),
    measurements: [],
    areas: [(
        id: 1,
        points: [(x: 10.0, y: 10.0), (x: 50.0, y: 10.0), (x: 30.0, y: 40.0)],
        unit: Metre,
        line_style: Thin,
        line_color: (r: 4, g: 5, b: 6),
        line_opacity: 0.5,
        fill_style: Solid,
        fill_color: None,
        fill_spacing: 2.5,
        fill_unit: Centimetre,
        fill_angle: 45.0,
        fill_opacity: 0.25,
    )],
    grids: [],
    shapes: [(
        id: 2,
        points: [(x: 10.0, y: 10.0), (x: 50.0, y: 10.0), (x: 30.0, y: 40.0)],
        closed: true,
        line_style: Dashed,
        line_color: (r: 1, g: 2, b: 3),
        line_opacity: 1.0,
        fill_style: Lines,
        fill_color: Some((r: 7, g: 8, b: 9)),
        fill_spacing: 1.0,
        fill_unit: Metre,
        fill_angle: 0.0,
        fill_opacity: 0.5,
    )],
    next_object_id: 3,
))"#;

#[test]
fn version_5_files_load_with_and_without_a_fill_colour() {
    let document = DocumentFile::from_ron(VERSION_5_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    assert_eq!(document.areas()[0].stored_fill().color, None);
    assert_eq!(
        document.shapes()[0].stored_fill().color,
        Some(Rgb::new(7, 8, 9))
    );
}

#[test]
fn version_5_files_keep_their_fill_angles_as_written() {
    let document = DocumentFile::from_ron(VERSION_5_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    assert_eq!(document.areas()[0].stored_fill().angle, 45.0);
    assert_eq!(document.shapes()[0].stored_fill().angle, 0.0);
}

#[test]
fn an_invalid_version_4_fill_angle_is_still_rejected() {
    for degrees in [180.0, -1.0] {
        let DocumentFile::V4(mut file) = DocumentFile::from_ron(VERSION_4_SAMPLE).unwrap() else {
            unreachable!("the sample is version 4");
        };
        file.areas[0].fill_angle = degrees;

        assert_eq!(
            DocumentFile::V4(file).to_document(),
            Err(InvalidDocument::BadFillAngle(degrees))
        );
    }
}

#[test]
fn a_fill_without_a_colour_of_its_own_stays_that_way_when_saved() {
    let mut document = Document::new(200, 100);
    let points = vec![
        Point::new(1.0, 1.0),
        Point::new(20.0, 1.0),
        Point::new(10.0, 20.0),
    ];
    Action::AddArea(Area::new(points, LengthUnit::Metre).unwrap())
        .apply(&mut document)
        .unwrap();

    let text = DocumentFile::describe(&document, "a.png".to_owned())
        .to_ron()
        .unwrap();
    let loaded = DocumentFile::from_ron(&text)
        .unwrap()
        .to_document()
        .unwrap();

    assert_eq!(loaded, document);
    assert_eq!(loaded.areas()[0].stored_fill().color, None);
}

#[test]
fn invalid_measurement_and_area_styles_are_rejected() {
    let valid = || match DocumentFile::from_ron(VERSION_4_SAMPLE).unwrap() {
        DocumentFile::V4(file) => DocumentV5::from(file),
        _ => unreachable!("the sample is version 4"),
    };
    type Corruption = fn(&mut DocumentV5);
    let cases: [(Corruption, InvalidDocument); 5] = [
        (
            |f| f.measurements[0].line_opacity = 1.5,
            InvalidDocument::BadOpacity(1.5),
        ),
        (
            |f| f.areas[0].line_opacity = -0.5,
            InvalidDocument::BadOpacity(-0.5),
        ),
        (
            |f| f.areas[0].fill_opacity = 1.5,
            InvalidDocument::BadOpacity(1.5),
        ),
        (
            |f| f.areas[0].fill_spacing = 0.0,
            InvalidDocument::NotPositive(0.0),
        ),
        (
            |f| f.areas[0].fill_angle = 360.0,
            InvalidDocument::BadFillAngle(360.0),
        ),
    ];

    for (corrupt, expected) in cases {
        let mut file = valid();
        corrupt(&mut file);
        assert_eq!(file.to_document(), Err(expected));
    }
}

#[test]
fn invalid_contents_are_rejected() {
    let valid = || match DocumentFile::from_ron(VERSION_1_SAMPLE).unwrap() {
        DocumentFile::V1(file) => {
            DocumentV5::from(DocumentV4::from(DocumentV3::from(DocumentV2::from(file))))
        }
        _ => unreachable!("the sample is version 1"),
    };
    type Corruption = fn(&mut DocumentV5);
    let cases: [(Corruption, InvalidDocument); 7] = [
        (|f| f.width = 0, InvalidDocument::EmptySize),
        (
            |f| f.origin.x = 200.5,
            InvalidDocument::PointOutside(Point::new(200.5, 66.25)),
        ),
        (
            |f| {
                f.calibration
                    .points
                    .as_mut()
                    .unwrap()
                    .points
                    .pop()
                    .map(drop)
                    .unwrap()
            },
            InvalidDocument::WrongScalePointCount,
        ),
        (
            |f| f.calibration.distance_a = Some(-1.0),
            InvalidDocument::NotPositive(-1.0),
        ),
        (
            |f| f.grids[0].opacity = 1.5,
            InvalidDocument::BadOpacity(1.5),
        ),
        (|f| f.grids[0].id = 1, InvalidDocument::BadObjectId(1)),
        (|f| f.next_object_id = 3, InvalidDocument::BadObjectId(3)),
    ];

    for (corrupt, expected) in cases {
        let mut file = valid();
        corrupt(&mut file);
        assert_eq!(file.to_document(), Err(expected));
    }
}

#[test]
fn images_beside_or_below_the_document_are_referenced_relatively() {
    let folder = std::env::temp_dir().join("gridtool_docs");
    let document = folder.join("plan.ron");

    assert_eq!(image_reference(&folder.join("a.png"), &document), "a.png");
    assert_eq!(
        image_reference(&folder.join("images").join("b.png"), &document),
        "images/b.png"
    );
    let elsewhere = std::env::temp_dir().join("other").join("c.png");
    assert_eq!(
        image_reference(&elsewhere, &document),
        elsewhere.to_string_lossy()
    );

    assert_eq!(
        resolve_image("images/b.png", &document),
        folder.join("images/b.png")
    );
    assert_eq!(
        resolve_image(&elsewhere.to_string_lossy(), &document),
        elsewhere
    );
}

#[test]
fn the_document_extension_is_added_when_missing() {
    assert_eq!(with_extension(Path::new("plan")), PathBuf::from("plan.ron"));
    assert_eq!(
        with_extension(Path::new("plan.RON")),
        PathBuf::from("plan.RON")
    );
    assert_eq!(
        with_extension(Path::new("plan.txt")),
        PathBuf::from("plan.txt.ron")
    );
}

/// A fresh folder in the temp directory, removed when dropped.
struct TempFolder(PathBuf);

impl TempFolder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "gridtool_{name}_{}_{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn write_png(path: &Path, width: u32, height: u32) {
    image::RgbaImage::from_pixel(width, height, image::Rgba([1, 2, 3, 255]))
        .save(path)
        .unwrap();
}

#[test]
fn saving_and_loading_restores_the_document_and_its_image() {
    let folder = TempFolder::new("save_load");
    let image_path = folder.0.join("photo.png");
    write_png(&image_path, 200, 100);
    let path = folder.0.join("plan.ron");
    let document = rich_document();

    save(&path, &document, &image_path).unwrap();
    let loaded = load(&path).unwrap();

    assert_eq!(loaded.document, document);
    assert_eq!(loaded.image_path, image_path);
    assert_eq!(loaded.image.size(), [200, 100]);
    assert!(
        fs::read_to_string(&path)
            .unwrap()
            .contains("image: \"photo.png\"")
    );
}

#[test]
fn saving_replaces_an_existing_file() {
    let folder = TempFolder::new("overwrite");
    let image_path = folder.0.join("photo.png");
    write_png(&image_path, 4, 3);
    let path = folder.0.join("plan.ron");
    fs::write(&path, "old contents").unwrap();

    save(&path, &Document::new(4, 3), &image_path).unwrap();

    assert!(load(&path).is_ok());
    assert!(!folder.0.join("plan.ron.tmp").exists());
}

#[test]
fn loading_reports_what_went_wrong() {
    let folder = TempFolder::new("load_errors");
    let path = folder.0.join("plan.ron");

    assert!(matches!(load(&path), Err(LoadError::Io(_))));

    fs::write(&path, "not a document").unwrap();
    assert!(matches!(load(&path), Err(LoadError::Parse(_))));

    save(&path, &Document::new(4, 3), &folder.0.join("missing.png")).unwrap();
    assert!(matches!(load(&path), Err(LoadError::Image { .. })));

    write_png(&folder.0.join("missing.png"), 5, 3);
    assert!(matches!(
        load(&path),
        Err(LoadError::ImageSizeMismatch {
            expected: (4, 3),
            actual: (5, 3),
            ..
        })
    ));
}

#[test]
fn invalid_areas_are_rejected() {
    let valid = || match DocumentFile::from_ron(VERSION_2_SAMPLE).unwrap() {
        DocumentFile::V2(file) => DocumentV5::from(DocumentV4::from(DocumentV3::from(file))),
        _ => unreachable!("the sample is version 2"),
    };

    let mut two_points = valid();
    two_points.areas[0].points.pop();
    assert_eq!(
        two_points.to_document(),
        Err(InvalidDocument::TooFewAreaPoints(2))
    );

    let mut outside = valid();
    outside.areas[0].points[0].y = -1.0;
    assert_eq!(
        outside.to_document(),
        Err(InvalidDocument::PointOutside(Point::new(10.0, -1.0)))
    );

    let mut reused_id = valid();
    reused_id.areas[0].id = 1;
    assert_eq!(
        reused_id.to_document(),
        Err(InvalidDocument::BadObjectId(1))
    );
}

#[test]
fn only_version_6_allows_a_fill_angle_of_a_half_turn_or_more() {
    let DocumentFile::V5(mut file) = DocumentFile::from_ron(VERSION_5_SAMPLE).unwrap() else {
        unreachable!("the sample is version 5");
    };
    file.areas[0].fill_angle = 225.0;

    assert_eq!(
        DocumentFile::V5(file.clone()).to_document(),
        Err(InvalidDocument::BadFillAngle(225.0))
    );
    let document = DocumentFile::V6(file.clone()).to_document().unwrap();
    assert_eq!(document.areas()[0].stored_fill().angle, 225.0);

    file.areas[0].fill_angle = 360.0;
    assert_eq!(
        DocumentFile::V6(file).to_document(),
        Err(InvalidDocument::BadFillAngle(360.0))
    );
}

#[test]
fn a_version_6_file_reads_as_version_5_does_apart_from_its_tag() {
    let text = VERSION_5_SAMPLE.replacen("V5(", "V6(", 1);

    let version_6 = DocumentFile::from_ron(&text).unwrap().to_document();
    let version_5 = DocumentFile::from_ron(VERSION_5_SAMPLE)
        .unwrap()
        .to_document();

    assert_eq!(version_6, version_5);
}

/// A document with a 2-point scale, described as the current version.
fn two_point_file() -> DocumentV5 {
    let mut document = Document::new(200, 100);
    Action::SetScalePoints(
        ScalePoints::new(
            CalibrationMethod::TwoPoint,
            vec![Point::new(10.0, 10.0), Point::new(110.0, 10.0)],
        )
        .unwrap(),
    )
    .apply(&mut document)
    .unwrap();
    Action::SetDistance {
        line: Line::A,
        distance: Some(50.0),
    }
    .apply(&mut document)
    .unwrap();
    DocumentV5::describe(&document, "a.png".to_owned())
}

#[test]
fn a_two_point_scale_survives_saving_and_loading() {
    let text = DocumentFile::V7(two_point_file()).to_ron().unwrap();
    assert!(text.contains("method: TwoPoint"), "{text}");

    let document = DocumentFile::from_ron(&text)
        .unwrap()
        .to_document()
        .unwrap();

    let points = document.calibration().points().unwrap();
    assert_eq!(points.method(), CalibrationMethod::TwoPoint);
    assert_eq!(points.points().len(), 2);
    assert_eq!(document.calibration().scale().unwrap().y_per_pixel, 0.5);
}

#[test]
fn only_version_7_allows_a_two_point_scale() {
    let file = two_point_file();

    assert!(DocumentFile::V7(file.clone()).to_document().is_ok());
    for older in [DocumentFile::V5(file.clone()), DocumentFile::V6(file)] {
        assert_eq!(
            older.to_document(),
            Err(InvalidDocument::TwoPointNotInVersion)
        );
    }
}

#[test]
fn a_version_7_file_reads_as_version_6_does_apart_from_its_tag() {
    let version_6 = VERSION_5_SAMPLE.replacen("V5(", "V6(", 1);
    let version_7 = VERSION_5_SAMPLE.replacen("V5(", "V7(", 1);

    assert_eq!(
        DocumentFile::from_ron(&version_7).unwrap().to_document(),
        DocumentFile::from_ron(&version_6).unwrap().to_document()
    );
}

#[test]
fn a_two_point_scale_with_the_wrong_number_of_points_is_rejected() {
    let mut file = two_point_file();
    let mut points = file.calibration.points.take().unwrap();
    points.points.pop();
    file.calibration.points = Some(points);

    assert_eq!(
        DocumentFile::V7(file).to_document(),
        Err(InvalidDocument::WrongScalePointCount)
    );
}

/// A version 8 file exactly as the release that saved the view rotation writes it. It must
/// always load.
const VERSION_8_SAMPLE: &str = r#"V8((
    image: "photo.png",
    width: 200,
    height: 100,
    origin: (x: 20.0, y: 30.0),
    rotation: 112.5,
    calibration: (
        points: Some((method: TwoPoint, points: [(x: 10.0, y: 10.0), (x: 110.0, y: 10.0)])),
        distance_a: Some(50.0),
        distance_b: None,
        unit: Centimetre,
    ),
    measurements: [(
        id: 1,
        start: (x: 1.0, y: 2.0),
        end: (x: 3.0, y: 4.0),
        unit: Metre,
        line_style: Thick,
        line_color: (r: 0, g: 0, b: 255),
        line_opacity: 1.0,
    )],
    areas: [],
    grids: [],
    shapes: [],
    next_object_id: 2,
))"#;

#[test]
fn version_8_files_load_with_their_rotation() {
    let document = DocumentFile::from_ron(VERSION_8_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    assert_eq!(document.rotation(), 112.5);
    assert_eq!(document.origin(), Point::new(20.0, 30.0));
    assert_eq!(document.measurements().len(), 1);
    assert_eq!(
        document.calibration().points().unwrap().method(),
        CalibrationMethod::TwoPoint
    );
}

#[test]
fn files_from_before_version_8_load_unrotated() {
    let version_7 = VERSION_5_SAMPLE.replacen("V5(", "V7(", 1);
    let document = DocumentFile::from_ron(&version_7)
        .unwrap()
        .to_document()
        .unwrap();

    assert_eq!(document.rotation(), 0.0);
}

#[test]
fn a_rotation_outside_one_turn_is_rejected() {
    for rotation in ["360.0", "-1.0", "NaN", "inf"] {
        let text =
            VERSION_8_SAMPLE.replacen("rotation: 112.5", &format!("rotation: {rotation}"), 1);
        let result = DocumentFile::from_ron(&text).unwrap().to_document();

        assert!(
            matches!(result, Err(InvalidDocument::BadRotation(_))),
            "{rotation}: {result:?}"
        );
    }
}

/// A version 9 file exactly as the release that added routes writes it. It must always load.
const VERSION_9_SAMPLE: &str = r#"V9((
    image: "photo.png",
    width: 200,
    height: 100,
    origin: (x: 100.0, y: 50.0),
    rotation: 0.0,
    calibration: (
        points: None,
        distance_a: None,
        distance_b: None,
        unit: Centimetre,
    ),
    measurements: [],
    areas: [],
    grids: [],
    shapes: [],
    routes: [(
        id: 2,
        points: [(x: 10.0, y: 10.0), (x: 50.0, y: 10.0), (x: 50.0, y: 40.0)],
        unit: Metre,
        line_style: Dashed,
        line_color: (r: 1, g: 2, b: 3),
        line_opacity: 0.5,
    )],
    next_object_id: 3,
))"#;

#[test]
fn version_9_files_load_with_their_routes() {
    let document = DocumentFile::from_ron(VERSION_9_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    let [route] = document.routes() else {
        panic!("expected one route");
    };
    assert_eq!(route.points().len(), 3);
    assert_eq!(route.points()[1], Point::new(50.0, 10.0));
    assert_eq!(route.unit(), LengthUnit::Metre);
    let line = route.line();
    assert_eq!(line.style, LineStyle::Dashed);
    assert_eq!(line.color, Rgb::new(1, 2, 3));
    assert_eq!(line.opacity, 0.5);
    assert_eq!(document.newest_object(), Some(route.id()));
}

#[test]
fn files_from_before_version_9_load_without_routes() {
    let document = DocumentFile::from_ron(VERSION_8_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    assert!(document.routes().is_empty());
}

#[test]
fn invalid_routes_are_rejected() {
    let cases = [
        (
            "points: [(x: 10.0, y: 10.0), (x: 50.0, y: 10.0), (x: 50.0, y: 40.0)]",
            "points: [(x: 10.0, y: 10.0)]",
            InvalidDocument::TooFewRoutePoints(1),
        ),
        (
            "(x: 50.0, y: 40.0)",
            "(x: 50.0, y: 140.0)",
            InvalidDocument::PointOutside(Point::new(50.0, 140.0)),
        ),
        ("id: 2", "id: 3", InvalidDocument::BadObjectId(3)),
        ("id: 2", "id: 0", InvalidDocument::BadObjectId(0)),
        (
            "line_opacity: 0.5",
            "line_opacity: 1.5",
            InvalidDocument::BadOpacity(1.5),
        ),
    ];
    for (from, to, expected) in cases {
        let text = VERSION_9_SAMPLE.replacen(from, to, 1);
        let result = DocumentFile::from_ron(&text).unwrap().to_document();

        assert_eq!(result, Err(expected), "{to}");
    }
}

#[test]
fn a_route_cannot_reuse_the_id_of_another_object() {
    let text = VERSION_9_SAMPLE.replacen(
        "measurements: [],",
        "measurements: [(id: 2, start: (x: 1.0, y: 2.0), end: (x: 3.0, y: 4.0), unit: Metre, line_style: Thick, line_color: (r: 0, g: 0, b: 255), line_opacity: 1.0)],",
        1,
    );

    assert_eq!(
        DocumentFile::from_ron(&text).unwrap().to_document(),
        Err(InvalidDocument::BadObjectId(2))
    );
}

/// A version 10 file exactly as the release that added circles writes it. It must always load.
const VERSION_10_SAMPLE: &str = r#"V10((
    image: "photo.png",
    width: 200,
    height: 100,
    origin: (x: 100.0, y: 50.0),
    rotation: 0.0,
    calibration: (
        points: None,
        distance_a: None,
        distance_b: None,
        unit: Centimetre,
    ),
    measurements: [],
    areas: [],
    grids: [],
    shapes: [],
    routes: [],
    circles: [(
        id: 4,
        center: (x: 30.0, y: 40.0),
        radius: 12.5,
        rim_angle: 300.0,
        unit: Metre,
        line_style: Dashed,
        line_color: (r: 1, g: 2, b: 3),
        line_opacity: 0.5,
        fill_style: Lines,
        fill_color: None,
        fill_spacing: 2.0,
        fill_unit: Centimetre,
        fill_angle: 45.0,
        fill_opacity: 0.25,
    )],
    next_object_id: 5,
))"#;

#[test]
fn version_10_files_load_with_their_circles() {
    let document = DocumentFile::from_ron(VERSION_10_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    let [circle] = document.circles() else {
        panic!("expected one circle");
    };
    assert_eq!(circle.center(), Point::new(30.0, 40.0));
    assert_eq!(circle.radius(), 12.5);
    assert_eq!(circle.rim_angle(), 300.0);
    assert_eq!(circle.unit(), LengthUnit::Metre);
    let line = circle.line();
    assert_eq!(line.style, LineStyle::Dashed);
    assert_eq!(line.color, Rgb::new(1, 2, 3));
    assert_eq!(line.opacity, 0.5);
    let fill = circle.stored_fill();
    assert_eq!(fill.style, FillStyle::Lines);
    assert_eq!(fill.color, None);
    assert_eq!(fill.spacing, 2.0);
    assert_eq!(fill.unit, LengthUnit::Centimetre);
    assert_eq!(fill.angle, 45.0);
    assert_eq!(document.newest_object(), Some(circle.id()));
}

#[test]
fn a_version_10_circle_without_a_rim_angle_has_its_rim_point_at_45_degrees() {
    let text = VERSION_10_SAMPLE.replacen("        rim_angle: 300.0,\n", "", 1);
    assert!(!text.contains("rim_angle"));

    let document = DocumentFile::from_ron(&text)
        .unwrap()
        .to_document()
        .unwrap();

    assert_eq!(document.circles()[0].rim_angle(), 45.0);
}

#[test]
fn files_from_before_version_10_load_without_circles() {
    let document = DocumentFile::from_ron(VERSION_9_SAMPLE)
        .unwrap()
        .to_document()
        .unwrap();

    assert!(document.circles().is_empty());
}

#[test]
fn invalid_circles_are_rejected() {
    let cases = [
        (
            "center: (x: 30.0, y: 40.0)",
            "center: (x: 30.0, y: 140.0)",
            InvalidDocument::PointOutside(Point::new(30.0, 140.0)),
        ),
        (
            "radius: 12.5",
            "radius: 0.0",
            InvalidDocument::NotPositive(0.0),
        ),
        (
            "radius: 12.5",
            "radius: -1.0",
            InvalidDocument::NotPositive(-1.0),
        ),
        (
            "rim_angle: 300.0",
            "rim_angle: 360.0",
            InvalidDocument::BadRimAngle(360.0),
        ),
        ("id: 4", "id: 5", InvalidDocument::BadObjectId(5)),
        ("id: 4", "id: 0", InvalidDocument::BadObjectId(0)),
        (
            "line_opacity: 0.5",
            "line_opacity: 1.5",
            InvalidDocument::BadOpacity(1.5),
        ),
        (
            "fill_spacing: 2.0",
            "fill_spacing: 0.0",
            InvalidDocument::NotPositive(0.0),
        ),
    ];
    for (from, to, expected) in cases {
        let text = VERSION_10_SAMPLE.replacen(from, to, 1);
        let result = DocumentFile::from_ron(&text).unwrap().to_document();

        assert_eq!(result, Err(expected), "{to}");
    }
}

#[test]
fn a_circle_cannot_reuse_the_id_of_another_object() {
    let text = VERSION_10_SAMPLE.replacen(
        "measurements: [],",
        "measurements: [(id: 4, start: (x: 1.0, y: 2.0), end: (x: 3.0, y: 4.0), unit: Metre, line_style: Thick, line_color: (r: 0, g: 0, b: 255), line_opacity: 1.0)],",
        1,
    );

    assert_eq!(
        DocumentFile::from_ron(&text).unwrap().to_document(),
        Err(InvalidDocument::BadObjectId(4))
    );
}
