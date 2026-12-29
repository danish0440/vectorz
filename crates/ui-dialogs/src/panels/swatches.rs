//! The part of `panels::swatches` that builds apart from the app.

pub mod dnd;
pub mod index;

pub use crate::panels::swatches::dnd::HeldRows;

use crate::panels::swatches::index::SwatchIndex;
use vectorz_color::Swatch;
use vectorz_doc::Document;
