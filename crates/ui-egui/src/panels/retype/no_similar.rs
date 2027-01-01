//! The web has no font store, so the Retype panel lists no fonts to download there.

use egui::Ui;
use serde_json::{Value, json};

use crate::VectorzApp;

pub(super) fn reset(_: &mut VectorzApp) {}

pub(super) fn look(_: &mut VectorzApp, _: Option<craft_geom::Rect>, _: &[usize]) {}

pub(crate) fn poll(_: &mut VectorzApp) {}

pub(crate) fn busy(_: &VectorzApp) -> bool {
    false
}

pub(super) fn command(_: &mut VectorzApp, _: &str, _: &Value) -> Result<(), String> {
    Err("Fonts can't be downloaded on the web".into())
}

pub(super) fn list(_: &VectorzApp) -> Value {
    json!({ "searching": false, "truncated": false, "fonts": [], "downloadAccess": "", "downloading": false, "downloadProgress": null, "error": null })
}

pub(super) fn shown(_: &VectorzApp) -> bool {
    false
}

pub(super) fn show(_: &mut VectorzApp, _: &mut Ui) {}
