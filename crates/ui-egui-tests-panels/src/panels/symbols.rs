use std::sync::Arc;

use egui::Ui;
use serde_json::{Value, json};
use vectorz_doc::{Node, NodeId, NodeKind};
use vectorz_ui_egui::{VectorzApp, testing::steps::panel_drag::PanelDrag};

pub(crate) use vectorz_ui_egui::panels::symbols::*;

mod tests;
