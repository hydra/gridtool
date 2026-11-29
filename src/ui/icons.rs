//! Every icon used by the UI, in one place so they can be checked against the bundled
//! font. Icons are Google Material Symbols (<https://fonts.google.com/icons>) from the
//! `egui_material_icons` crate, whose font must be registered at start-up
//! ([`egui_material_icons::initialize`]).

use egui_material_icons::MaterialIcon;
use egui_material_icons::icons as material;

pub const NEW: MaterialIcon = material::ICON_NOTE_ADD;
pub const LOAD: MaterialIcon = material::ICON_FOLDER_OPEN;
pub const SAVE: MaterialIcon = material::ICON_SAVE;
pub const SAVE_AS: MaterialIcon = material::ICON_SAVE_AS;
pub const PAN: MaterialIcon = material::ICON_PAN_TOOL;
pub const ROTATE: MaterialIcon = material::ICON_ROTATE_RIGHT;
/// A ruler.
pub const SCALE: MaterialIcon = material::ICON_STRAIGHTEN;
pub const MEASURE: MaterialIcon = material::ICON_MEASURING_TAPE;
/// A polygon outline.
pub const AREA: MaterialIcon = material::ICON_PENTAGON;
/// A path between two points.
pub const ROUTE: MaterialIcon = material::ICON_ROUTE;
/// A circle outline.
pub const CIRCLE: MaterialIcon = material::ICON_CIRCLE;
/// Shows what is folded away.
pub const EXPAND: MaterialIcon = material::ICON_CHEVRON_RIGHT;
/// Folds away what is shown.
pub const COLLAPSE: MaterialIcon = material::ICON_EXPAND_MORE;
pub const GRID: MaterialIcon = material::ICON_GRID_ON;
/// A crosshair.
pub const ORIGIN: MaterialIcon = material::ICON_MY_LOCATION;
/// Line segments joined at points.
pub const DRAW_LINE: MaterialIcon = material::ICON_POLYLINE;
pub const UNDO: MaterialIcon = material::ICON_UNDO;
pub const REDO: MaterialIcon = material::ICON_REDO;
pub const DELETE: MaterialIcon = material::ICON_DELETE;
pub const DUPLICATE: MaterialIcon = material::ICON_CONTENT_COPY;
pub const ROTATE_90_LEFT: MaterialIcon = material::ICON_ROTATE_90_DEGREES_CCW;
pub const ROTATE_90_RIGHT: MaterialIcon = material::ICON_ROTATE_90_DEGREES_CW;
pub const LOCKED: MaterialIcon = material::ICON_LOCK;
pub const UNLOCKED: MaterialIcon = material::ICON_LOCK_OPEN;
pub const PANELS: MaterialIcon = material::ICON_DASHBOARD;
pub const SETTINGS: MaterialIcon = material::ICON_SETTINGS;
pub const ABOUT: MaterialIcon = material::ICON_INFO;

#[cfg(test)]
pub const ALL: [MaterialIcon; 27] = [
    NEW,
    LOAD,
    SAVE,
    SAVE_AS,
    PAN,
    ROTATE,
    SCALE,
    MEASURE,
    AREA,
    ROUTE,
    CIRCLE,
    EXPAND,
    COLLAPSE,
    GRID,
    ORIGIN,
    DRAW_LINE,
    UNDO,
    REDO,
    DELETE,
    DUPLICATE,
    ROTATE_90_LEFT,
    ROTATE_90_RIGHT,
    LOCKED,
    UNLOCKED,
    PANELS,
    SETTINGS,
    ABOUT,
];

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, FontId, RawInput};

    #[test]
    fn every_icon_is_a_single_distinct_character() {
        for icon in ALL {
            assert_eq!(
                icon.codepoint.chars().count(),
                1,
                "{icon:?} is not a single glyph"
            );
        }
        let distinct: std::collections::HashSet<_> =
            ALL.iter().map(|icon| icon.codepoint).collect();
        assert_eq!(distinct.len(), ALL.len());
    }

    /// The icon font family holds only the bundled Material Symbols font, so this proves
    /// each icon comes from it; system fonts are not guaranteed to be present.
    #[test]
    fn every_icon_is_in_the_bundled_icon_font() {
        let ctx = egui::Context::default();
        egui_material_icons::initialize(&ctx);
        // Fonts are (re)built at the start of a frame.
        let mut output = ctx.run_ui(RawInput::default(), |_| {});
        output.textures_delta.clear();

        for icon in ALL {
            let font = FontId::new(18.0, icon.font_family());
            assert!(
                ctx.fonts_mut(|fonts| fonts.has_glyphs(&font, icon.codepoint)),
                "{icon:?} has no glyph"
            );
        }
    }
}
