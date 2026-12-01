use super::*;
use crate::circle::OUTLINE_POINTS;
use crate::object::ObjectKind;
use crate::style::{FillStyle, LineStyle};

/// Radius 10 about (30, 20).
fn circle() -> Circle {
    Circle::new(Point::new(30.0, 20.0), 10.0, LengthUnit::Centimetre).unwrap()
}

/// A 100 × 60 document holding [`circle`] and a measurement after it.
fn document_with_circle() -> Document {
    let mut document = Document::new(100, 60);
    Action::AddCircle(circle()).apply(&mut document).unwrap();
    Action::AddMeasurement(measurement(1.0, 2.0))
        .apply(&mut document)
        .unwrap();
    document
}

#[test]
fn adds_circles_with_their_own_ids() {
    let document = document_with_circle();

    let [stored] = document.circles() else {
        panic!("expected one circle");
    };
    assert_eq!(**stored, circle());
    assert_eq!(document.circle_index(stored.id()), Some(0));
    assert_eq!(document.object_kind(stored.id()), Some(ObjectKind::Circle));
    assert!(document.contains_object(stored.id()));
    assert_ne!(document.measurements()[0].id(), stored.id());
    assert!(Action::AddCircle(circle()).activates_new_object());
    assert!(Action::DuplicateCircle { index: 0 }.activates_new_object());
}

#[test]
fn a_circle_may_reach_past_the_edge_but_its_centre_may_not() {
    let mut document = Document::new(100, 60);

    let large = Circle::new(Point::new(50.0, 30.0), 500.0, LengthUnit::Metre).unwrap();
    Action::AddCircle(large).apply(&mut document).unwrap();

    let outside = Circle::new(Point::new(101.0, 30.0), 5.0, LengthUnit::Metre).unwrap();
    assert_eq!(
        Action::AddCircle(outside).apply(&mut document),
        Err(ActionError::PointOutsideDocument(Point::new(101.0, 30.0)))
    );
    assert_eq!(document.circles().len(), 1);
}

#[test]
fn moves_resizes_and_changes_the_unit_of_a_circle_keeping_the_rest() {
    let mut document = document_with_circle();
    let id = document.circles()[0].id();

    Action::MoveCircle {
        index: 0,
        center: Point::new(5.0, 6.0),
    }
    .apply(&mut document)
    .unwrap();
    assert_eq!(document.circles()[0].center(), Point::new(5.0, 6.0));
    assert_eq!(document.circles()[0].radius(), 10.0);

    Action::ResizeCircle {
        index: 0,
        radius: 2.5,
    }
    .apply(&mut document)
    .unwrap();
    assert_eq!(document.circles()[0].radius(), 2.5);
    assert_eq!(document.circles()[0].center(), Point::new(5.0, 6.0));

    Action::SetCircleUnit {
        index: 0,
        unit: LengthUnit::Metre,
    }
    .apply(&mut document)
    .unwrap();
    let stored = &document.circles()[0];
    assert_eq!(stored.unit(), LengthUnit::Metre);
    assert_eq!(stored.id(), id);
    assert_eq!(stored.radius(), 2.5);
}

#[test]
fn moving_the_rim_point_sets_the_radius_and_where_the_point_is() {
    let mut document = document_with_circle();

    // 15 straight above the centre, past the top of the document.
    Action::MoveCircleRim {
        index: 0,
        to: Point::new(30.0, 5.0),
    }
    .apply(&mut document)
    .unwrap();

    let stored = &document.circles()[0];
    assert_eq!(stored.radius(), 15.0);
    assert_eq!(stored.rim_angle(), 270.0);
    assert_eq!(stored.center(), Point::new(30.0, 20.0));
}

#[test]
fn a_circle_can_change_its_line_and_its_fill() {
    let mut document = document_with_circle();
    for edit in [
        StyleEdit::LineStyle(LineStyle::Dashed),
        StyleEdit::FillStyle(FillStyle::Lines, 45.0),
    ] {
        Action::SetStyle {
            target: StyleTarget::Circle(0),
            edit,
        }
        .apply(&mut document)
        .unwrap();
    }

    let stored = &document.circles()[0];
    assert_eq!(stored.line().style, LineStyle::Dashed);
    assert_eq!(stored.stored_fill().style, FillStyle::Lines);
}

#[test]
fn rejects_invalid_circle_edits() {
    let mut document = document_with_circle();
    let before = document.clone();

    let rejected = [
        Action::MoveCircle {
            index: 0,
            center: Point::new(1.0, 61.0),
        },
        Action::MoveCircle {
            index: 1,
            center: Point::new(1.0, 1.0),
        },
        Action::ResizeCircle {
            index: 0,
            radius: 0.0,
        },
        Action::ResizeCircle {
            index: 0,
            radius: f64::NAN,
        },
        Action::ResizeCircle {
            index: 1,
            radius: 3.0,
        },
        Action::MoveCircleRim {
            index: 0,
            to: Point::new(30.0, 20.0),
        },
        Action::MoveCircleRim {
            index: 1,
            to: Point::new(1.0, 1.0),
        },
        Action::SetCircleUnit {
            index: 2,
            unit: LengthUnit::Metre,
        },
        Action::SetStyle {
            target: StyleTarget::Circle(1),
            edit: StyleEdit::LineOpacity(0.5),
        },
        Action::DeleteCircle { index: 1 },
        Action::DuplicateCircle { index: 1 },
    ];
    for action in rejected {
        assert!(action.apply(&mut document).is_err(), "{action:?}");
    }
    assert_eq!(document, before);
}

#[test]
fn duplicates_and_deletes_circles() {
    let mut document = document_with_circle();
    let original = document.circles()[0].id();

    let duplicate = Action::duplicate_object(&document, original).unwrap();
    assert_eq!(duplicate, Action::DuplicateCircle { index: 0 });
    duplicate.apply(&mut document).unwrap();
    let copy = document.circles()[1].id();
    assert_ne!(copy, original);
    assert_eq!(*document.circles()[1], *document.circles()[0]);
    assert_eq!(document.newest_object(), Some(copy));

    let delete = Action::delete_object(&document, original).unwrap();
    assert_eq!(delete, Action::DeleteCircle { index: 0 });
    delete.apply(&mut document).unwrap();
    assert_eq!(document.circles().len(), 1);
    assert_eq!(document.circles()[0].id(), copy);
}

#[test]
fn every_circle_action_can_be_undone_and_redone() {
    let actions = [
        Action::AddCircle(circle()),
        Action::MoveCircle {
            index: 0,
            center: Point::new(40.0, 41.0),
        },
        Action::ResizeCircle {
            index: 0,
            radius: 7.0,
        },
        Action::MoveCircleRim {
            index: 0,
            to: Point::new(10.0, 41.0),
        },
        Action::SetCircleUnit {
            index: 0,
            unit: LengthUnit::Metre,
        },
        Action::SetStyle {
            target: StyleTarget::Circle(0),
            edit: StyleEdit::FillOpacity(0.5),
        },
        Action::DuplicateCircle { index: 0 },
        Action::DeleteCircle { index: 0 },
    ];
    let mut editor = Editor::new(Document::new(100, 60));
    let mut states = vec![editor.document().clone()];
    for action in actions {
        assert!(editor.perform(action.clone()).unwrap(), "{action:?}");
        states.push(editor.document().clone());
    }

    for state in states.iter().rev().skip(1) {
        assert!(editor.undo());
        assert_eq!(editor.document(), state);
    }
    for state in states.iter().skip(1) {
        assert!(editor.redo());
        assert_eq!(editor.document(), state);
    }
}

#[test]
fn the_outline_and_focus_of_a_circle_are_its_edge_and_centre() {
    let document = document_with_circle();
    let id = document.circles()[0].id();

    let outline = document.object_outline(id).unwrap();
    assert!(outline.closed);
    assert_eq!(outline.points.len(), OUTLINE_POINTS);
    assert_eq!(outline.points[0], Point::new(40.0, 20.0));
    assert_eq!(
        document.object_focus_point(id),
        Some(Point::new(30.0, 20.0))
    );
}

#[test]
fn describes_circle_actions() {
    let labels = [
        (Action::AddCircle(circle()), "Add circle at (30.0, 20.0)"),
        (
            Action::MoveCircle {
                index: 0,
                center: Point::new(3.0, 4.0),
            },
            "Move circle 1 to (3.0, 4.0)",
        ),
        (
            Action::MoveCircleRim {
                index: 1,
                to: Point::new(5.0, 6.0),
            },
            "Move circle 2 rim point to (5.0, 6.0)",
        ),
        (
            Action::ResizeCircle {
                index: 1,
                radius: 5.0,
            },
            "Resize circle 2",
        ),
        (
            Action::SetCircleUnit {
                index: 0,
                unit: LengthUnit::Metre,
            },
            "Set circle 1 units to m",
        ),
        (Action::DeleteCircle { index: 2 }, "Delete circle 3"),
        (Action::DuplicateCircle { index: 0 }, "Duplicate circle 1"),
        (
            Action::SetStyle {
                target: StyleTarget::Circle(0),
                edit: StyleEdit::LineStyle(LineStyle::Dashed),
            },
            "Set circle 1 line style to Dashed",
        ),
    ];
    for (action, label) in labels {
        assert_eq!(action.to_string(), label);
    }
}

#[test]
fn describes_circle_errors() {
    let mut document = Document::new(10, 10);

    let bad_radius = Action::ResizeCircle {
        index: 0,
        radius: -1.0,
    };
    assert_eq!(
        bad_radius.apply(&mut document).unwrap_err().to_string(),
        "a circle's radius must be a positive number, got -1"
    );
    let missing = Action::DeleteCircle { index: 0 };
    assert_eq!(
        missing.apply(&mut document).unwrap_err().to_string(),
        "circle 1 does not exist (there are 0)"
    );
}
