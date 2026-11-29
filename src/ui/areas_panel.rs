//! The Areas table: the document's point-based areas and then its circles, each in document
//! order, with what kind of area each is, its area and perimeter, its units and colour, and a
//! delete button.
//! The active object's row is selected, and clicking a row makes its object active.

use eframe::egui;
use gridtool::action::{Action, StyleTarget};
use gridtool::area::Area;
use gridtool::calibration::ScaleError;
use gridtool::circle::Circle;
use gridtool::document::Document;
use gridtool::object::ObjectId;
use gridtool::style::{StyleEdit, Styled};
use gridtool::tr;
use gridtool::units::LengthUnit;

use super::color_swatch;
use super::format::format_length;
use super::icon_button::inline_icon_text;
use super::icons;
use super::selection::Selection;
use super::table_rows::{TableOutput, TableRows, row_color};
use super::unit_picker;

fn column_headers() -> [String; 7] {
    [
        "#".to_owned(),
        tr!("column-color"),
        tr!("column-kind"),
        tr!("column-area"),
        tr!("column-perimeter"),
        tr!("column-units"),
        String::new(),
    ]
}

/// Draws the table into `ui`, returning what the user did. The row of the active object is
/// selected and, if `reveal`, scrolled into view.
pub fn show(
    ui: &mut egui::Ui,
    document: &Document,
    selection: &Selection,
    reveal: bool,
) -> TableOutput {
    if document.areas().is_empty() && document.circles().is_empty() {
        ui.weak(tr!("areas-empty"));
        return TableOutput::default();
    }

    let active = selection.active();
    let rows = area_rows(document, selection);
    let selected_row = active.and_then(|id| rows.iter().position(|row| row.id == id));
    let headers = column_headers();
    egui::ScrollArea::both()
        .id_salt("areas_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            let mut table_rows = TableRows::default();
            let table = egui::Grid::new("areas_table")
                .with_row_color(row_color(selected_row))
                .num_columns(headers.len())
                .show(ui, |ui| {
                    for header in headers {
                        ui.strong(header);
                    }
                    ui.end_row();

                    let mut action = None;
                    for area_row in &rows {
                        let row_action = table_rows.row(ui, area_row.id, |ui| row(ui, area_row));
                        action = action.or(row_action);
                    }
                    action
                });
            let pick = table_rows.finish(ui, table.response.rect, active.filter(|_| reveal));
            TableOutput::new(table.inner, pick)
        })
        .inner
}

/// What kind of area a row shows, with its place in the list of its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    /// An outline through placed points.
    Points(usize),
    Circle(usize),
}

impl Kind {
    fn index(self) -> usize {
        match self {
            Kind::Points(index) | Kind::Circle(index) => index,
        }
    }

    /// What the Kind column says.
    fn name(self) -> String {
        match self {
            Kind::Points(_) => tr!("area-kind-points"),
            Kind::Circle(_) => tr!("area-kind-circle"),
        }
    }

    fn style_target(self) -> StyleTarget {
        match self {
            Kind::Points(index) => StyleTarget::Area(index),
            Kind::Circle(index) => StyleTarget::Circle(index),
        }
    }

    fn color_tooltip(self) -> String {
        match self {
            Kind::Points(_) => tr!("area-color-tooltip"),
            Kind::Circle(_) => tr!("circle-color-tooltip"),
        }
    }

    fn unit_tooltip(self) -> String {
        match self {
            Kind::Points(_) => tr!("area-unit-tooltip"),
            Kind::Circle(_) => tr!("circle-unit-tooltip"),
        }
    }

    fn delete_tooltip(self) -> String {
        match self {
            Kind::Points(_) => tr!("area-delete-tooltip"),
            Kind::Circle(_) => tr!("circle-delete-tooltip"),
        }
    }
}

/// One row of the table, as displayed: live while its object is being dragged.
struct AreaRow {
    id: ObjectId,
    kind: Kind,
    color: gridtool::color::Rgb,
    value: Result<f64, ScaleError>,
    /// In `unit`.
    perimeter: Result<f64, ScaleError>,
    unit: LengthUnit,
}

impl AreaRow {
    fn of_area(document: &Document, index: usize, id: ObjectId, area: &Area) -> Self {
        Self {
            id,
            kind: Kind::Points(index),
            color: area.line().color,
            value: area.area(document.calibration()),
            perimeter: area.perimeter(document.calibration()),
            unit: area.unit(),
        }
    }

    fn of_circle(document: &Document, index: usize, id: ObjectId, circle: &Circle) -> Self {
        Self {
            id,
            kind: Kind::Circle(index),
            color: circle.line().color,
            value: circle.area(document.calibration()),
            perimeter: circle.perimeter(document.calibration()),
            unit: circle.unit(),
        }
    }
}

/// The rows of the table, in order: every point-based area, then every circle.
fn area_rows(document: &Document, selection: &Selection) -> Vec<AreaRow> {
    let areas = document.areas().iter().enumerate().map(|(index, stored)| {
        let area = selection.displayed_area(stored.id(), stored);
        AreaRow::of_area(document, index, stored.id(), &area)
    });
    let circles = document
        .circles()
        .iter()
        .enumerate()
        .map(|(index, stored)| {
            let circle = selection.displayed_circle(stored.id(), stored);
            AreaRow::of_circle(document, index, stored.id(), &circle)
        });
    areas.chain(circles).collect()
}

fn row(ui: &mut egui::Ui, area_row: &AreaRow) -> Option<Action> {
    // Every cell must be drawn each frame, so collect actions eagerly.
    let mut actions = Vec::new();
    let kind = area_row.kind;
    let index = kind.index();
    ui.label((index + 1).to_string());

    actions.extend(
        color_swatch::show(
            ui,
            egui::Id::unique((kind, "color")),
            area_row.color,
            color_swatch::ROW_SWATCH_SIZE,
            &kind.color_tooltip(),
        )
        .committed
        .map(|color| Action::SetStyle {
            target: kind.style_target(),
            edit: StyleEdit::LineColor(color),
        }),
    );

    ui.label(kind.name());

    for measured in [&area_row.value, &area_row.perimeter] {
        match measured {
            Ok(value) => {
                ui.label(format_length(*value));
            }
            Err(reason) => {
                ui.weak("—")
                    .on_hover_text(tr!("scale-problem", { reason: reason }));
            }
        }
    }

    actions.extend(
        unit_picker::show_area(ui, (kind, "unit"), area_row.unit, &kind.unit_tooltip()).map(
            |unit| match kind {
                Kind::Points(index) => Action::SetAreaUnit { index, unit },
                Kind::Circle(index) => Action::SetCircleUnit { index, unit },
            },
        ),
    );

    if ui
        .button(inline_icon_text(icons::DELETE))
        .on_hover_text(kind.delete_tooltip())
        .clicked()
    {
        actions.push(match kind {
            Kind::Points(index) => Action::DeleteArea { index },
            Kind::Circle(index) => Action::DeleteCircle { index },
        });
    }

    actions.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, FontId, Modifiers, PointerButton, Pos2, RawInput, Rect};
    use gridtool::geometry::Point;
    use gridtool::units::LengthUnit;

    fn document_with_areas(count: usize) -> Document {
        let mut document = Document::new(100, 100);
        for _ in 0..count {
            let points = [(1.0, 1.0), (50.0, 1.0), (20.0, 40.0)].map(|(x, y)| Point::new(x, y));
            Action::AddArea(Area::new(points.to_vec(), LengthUnit::Metre).unwrap())
                .apply(&mut document)
                .unwrap();
        }
        document
    }

    /// Clicks down the first column, returning the objects whose rows were picked, in order.
    fn picks_from_clicking_down_the_table(document: &Document) -> Vec<gridtool::object::ObjectId> {
        let ctx = egui::Context::default();
        let selection = Selection::default();
        let mut picks = Vec::new();
        let mut frame = |events: Vec<Event>| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_max(Pos2::ZERO, Pos2::new(500.0, 400.0))),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                picks.extend(show(ui, document, &selection, false).pick);
            });
            output.textures_delta.clear();
        };
        frame(Vec::new());
        for y in (0..200).step_by(4) {
            let pos = Pos2::new(12.0, y as f32);
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            for events in [
                vec![Event::PointerMoved(pos)],
                vec![button(true)],
                vec![button(false)],
            ] {
                frame(events);
            }
        }
        picks
    }

    #[test]
    fn clicking_a_row_picks_its_area_and_the_header_picks_nothing() {
        let document = document_with_areas(2);
        let ids: Vec<_> = document.areas().iter().map(|area| area.id()).collect();

        let mut picks = picks_from_clicking_down_the_table(&document);
        picks.dedup();

        assert_eq!(picks, ids);
    }

    #[test]
    fn circles_follow_the_areas_and_their_rows_pick_them() {
        let mut document = document_with_areas(1);
        let circle = Circle::new(Point::new(50.0, 50.0), 5.0, LengthUnit::Metre).unwrap();
        Action::AddCircle(circle).apply(&mut document).unwrap();
        let ids = [document.areas()[0].id(), document.circles()[0].id()];

        let rows = area_rows(&document, &Selection::default());
        let kinds: Vec<_> = rows.iter().map(|row| row.kind).collect();
        assert_eq!(kinds, [Kind::Points(0), Kind::Circle(0)]);

        let mut picks = picks_from_clicking_down_the_table(&document);
        picks.dedup();
        assert_eq!(picks, ids);
    }

    #[test]
    fn the_kind_column_says_how_the_area_was_made() {
        assert_eq!(column_headers()[2], "Kind");
        assert_eq!(column_headers()[4], "Perimeter");
        assert_eq!(Kind::Points(0).name(), "Points");
        assert_eq!(Kind::Circle(0).name(), "Circle");
    }

    #[test]
    fn the_colour_is_in_the_second_column() {
        assert_eq!(column_headers()[1], "Color");
    }

    #[test]
    fn area_unit_symbols_are_in_the_default_font() {
        let ctx = egui::Context::default();
        // Fonts are built at the start of a frame.
        let mut output = ctx.run_ui(RawInput::default(), |_| {});
        output.textures_delta.clear();

        for unit in LengthUnit::ALL {
            let symbol = unit.area_symbol();
            assert!(
                ctx.fonts_mut(|fonts| fonts.has_glyphs(&FontId::proportional(14.0), symbol)),
                "{symbol} has no glyph"
            );
        }
    }
}
