use craft::{behavior::press::MAX_CLICK_TIME, ui::list::TrailingPart};
use serde_json::json;
use vectorz_ui_egui::VectorzApp;

pub(crate) use vectorz_ui_egui::{
    panels::artboards::*,
    testing::steps::panels::artboards::{picked, run, select, selected},
};

mod tests;
