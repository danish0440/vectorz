use std::sync::mpsc::channel;

use serde_json::{Value, json};
use vectorz_ui_egui::VectorzApp;

pub(crate) use vectorz_ui_egui::{placing::*, testing::steps::placing::wait};

pub(crate) mod tests;
