use craft::{behavior::Selection, color_ui::ui::SwatchKey};
use egui::{Rect, vec2};
use serde_json::{Value, json};
use vectorz_color::Paint;
use vectorz_doc::Document;
use vectorz_ui_egui::{VectorzApp, testing::steps::panels::swatches::selected};

pub(crate) use vectorz_ui_egui::panels::swatches::*;

mod tests;
