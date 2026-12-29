use craft_geom::{Point, Rect};
use egui::Ui;
use serde_json::json;
use vectorz_doc::{LiveShape, Node, NodeKind};
use vectorz_ui_egui::{VectorzApp, panels::first_selected};

pub(crate) use vectorz_ui_egui::panels::transform::*;

mod shape;
mod tests;
