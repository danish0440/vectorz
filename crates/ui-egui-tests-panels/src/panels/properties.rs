use egui::Ui;
use serde_json::json;
use vectorz_doc::NodeKind;
use vectorz_ui_egui::{VectorzApp, testing::steps::panels::properties::tool_section::commit_tool_draft};

pub(crate) use vectorz_ui_egui::panels::properties::*;

mod artboard_sections;
mod document_sections;
pub(crate) mod quick_actions;
mod tests;
