use serde_json::{Value, json};
use vectorz_engine::{Prefs, cmd::prefscmds::spec};
use vectorz_ui_egui::VectorzApp;

pub(crate) use vectorz_ui_egui::{
    prefs_dialog::*,
    testing::steps::prefs_dialog::{fields, is_open, set_field},
};

mod tests;
