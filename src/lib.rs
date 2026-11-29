//! Headless core of GridTool: the document model and every action that can be applied
//! to it, with undo/redo history.
//!
//! Nothing in this crate depends on the GUI, so all document operations can be driven
//! from unit tests or a command-line front end. What it says about them, in history labels and
//! error messages, is in the language chosen in [`i18n`].

pub mod action;
pub mod angle;
pub mod area;
pub mod calibration;
pub mod circle;
pub mod color;
pub mod document;
pub mod document_file;
pub mod editor;
pub mod geometry;
pub mod grid;
pub mod i18n;
pub mod imaging;
pub mod measurement;
pub mod object;
pub mod polygon;
pub mod route;
pub mod shape;
pub mod style;
pub mod units;
