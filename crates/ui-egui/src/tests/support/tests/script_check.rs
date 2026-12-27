/// An app reading files from disk, whose window has a dialog host.
fn app() -> VectorzApp {
    let services = crate::Services { read: Some(Box::new(|p: &str| std::fs::read(p).map_err(|e| e.to_string()))), ..Default::default() };
    let mut app = VectorzApp::new(Session::new(), services);
    app.adopt_context(&crate::testing::ui_context());
    app
}

/// The context of the app's window.
fn window(app: &VectorzApp) -> egui::Context {
    app.ui_ctx().clone().expect("the app's window")
}

/// Closes every open dialog as its Close button does.
fn close_all(app: &VectorzApp) {
    let ctx = window(app);
    app.dialogs().unwrap().with(|h| h.open_dialogs().iter().for_each(|d| assert!(h.cancel_by_id(&ctx, d.id))));
}

/// The fields of the open report: `lines` and `groups`.
fn fields(app: &VectorzApp) -> Value {
    let host = app.dialogs().expect("the app has a dialog host");
    host.with(|h| h.open_dialogs().into_iter().find_map(|d| d.fields)).expect("the report is shown")
}

/// The report's groups. PLAN: assumed `json_fields()["groups"]` is `[{heading, notes}]`.
fn groups(app: &VectorzApp) -> Vec<Value> {
    fields(app)["groups"].as_array().cloned().unwrap_or_default()
}

/// The heading of the first group: the script's name.
fn name(app: &VectorzApp) -> String {
    groups(app).first().and_then(|g| g["heading"].as_str()).unwrap_or_default().to_string()
}
