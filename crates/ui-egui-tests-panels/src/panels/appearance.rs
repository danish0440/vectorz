use std::sync::Arc;

use craft::ui::{list::ThumbTarget, text::NumberField};
use serde_json::json;
use vectorz_color::Paint;
use vectorz_doc::{AppearanceItem, Node, NodeId};
use vectorz_ui_egui::{
    VectorzApp,
    testing::steps::{panel_drag::PanelDrag, panels::appearance::first_subject},
};

pub(crate) use vectorz_ui_egui::panels::appearance::*;

mod tests;
