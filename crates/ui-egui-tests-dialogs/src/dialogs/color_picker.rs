use craft::{
    theme::Srgba,
    ui::dialog::{DialogId, dialog_id},
};
use serde_json::{Value, json};
use vectorz_color::{Color, Paint, cms};
use vectorz_doc::NodeId;
use vectorz_tools::params::color_json;
use vectorz_ui_egui::{VectorzApp, testing::steps::dialogs::color_picker::pump};

mod tests;
