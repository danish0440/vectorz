use craft::keymap::CommandRef;
use serde_json::{Value, json};
use vectorz_ui_egui::VectorzApp;

pub(crate) use craft::menu::Node;
pub(crate) use vectorz_ui_egui::{menus::*, testing::steps::menus::PLACEHOLDER};

mod invoke;
pub(crate) mod model;
mod tests;
