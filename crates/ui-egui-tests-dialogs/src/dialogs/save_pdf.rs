use std::sync::Arc;

use crate::io;
use vectorz_engine::cmd::{FlattenOptions, fileio::SaveMode};
use vectorz_pdf::APP;
use vectorz_ui_egui::{VectorzApp, dialogs::open_pdf_preset as open_preset, testing::steps::dialogs::save_pdf::SAVE_SUMMARY};

mod tests;
