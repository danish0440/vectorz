/// An app with the window context that hosts the dialog.
fn app() -> (VectorzApp, egui::Context) {
    let mut app = VectorzApp::new(Session::new(), Default::default());
    let ctx = crate::testing::ui_context();
    *app.ui_ctx_mut() = Some(ctx.clone());
    (app, ctx)
}

fn set(app: &VectorzApp, ctx: &egui::Context, field: &str, value: Value) {
    app.dialogs().unwrap().with(|host| host.set_json_field(ctx, dialog_id(KIND), field, value)).unwrap();
}

/// OK as the button files it, then the frame that drains it.
fn confirm(app: &mut VectorzApp, ctx: &egui::Context) {
    app.dialogs().unwrap().with(|host| host.confirm_by_id(ctx, dialog_id(KIND)));
    host::pump(app, ctx);
}
