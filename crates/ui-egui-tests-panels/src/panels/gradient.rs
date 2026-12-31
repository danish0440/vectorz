use std::sync::Arc;

use craft::behavior::{CancelReason, EditEvent, EditEvents, GestureId, Mixed};
use egui::Ui;
use serde_json::{Value, json};
use vectorz_color::{Color, ContourDirection, GradientKind, GradientPaint, GradientStop, Paint};
use vectorz_ui_egui::{
    VectorzApp,
    testing::steps::panels::{
        active_paint,
        gradient::{apply_location, current, end_lost_location_scrub, percent},
    },
};

pub(crate) use vectorz_ui_egui::panels::gradient::*;

mod tests;
