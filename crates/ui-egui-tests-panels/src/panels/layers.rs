use std::sync::Arc;

use egui::Ui;
use serde_json::json;
use vectorz_doc::{Document, Node, NodeId};
use vectorz_ui_egui::VectorzApp;

pub(crate) use vectorz_ui_egui::panels::layers::*;

mod tests;
mod tests_columns;
mod tests_drop;
mod tests_opacity;
mod tests_reveal;
