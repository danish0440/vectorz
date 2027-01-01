/// The id of the hosted dialog on top.
pub(super) fn top(app: &VectorzApp) -> Option<egui::Id> {
    app.dialogs()?.with(|host| host.open_dialogs().last().map(|d| d.id))
}

fn install(app: &mut VectorzApp, src: &str) {
    let wasm = wat::parse_str(src).unwrap();
    app.run("plugin.install", json!({"dataBase64": vectorz_format::base64_encode(&wasm)})).unwrap();
}
