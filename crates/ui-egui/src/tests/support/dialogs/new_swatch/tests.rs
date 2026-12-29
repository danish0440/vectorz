/// An app with a window for its dialogs and one open document.
fn setup() -> (egui::Context, VectorzApp) {
    let ctx = crate::testing::ui_context();
    let mut app = VectorzApp::new(Session::new(), Default::default());
    *app.ui_ctx_mut() = Some(ctx.clone());
    app.run("file.new", json!({"width": 100, "height": 100})).unwrap();
    (ctx, app)
}

/// Answers OK in the open dialog and lets the host run it.
fn ok(app: &mut VectorzApp, ctx: &egui::Context) {
    app.dialogs().unwrap().with(|h| h.confirm_by_id(ctx, dialog_id(KIND)));
    crate::dialogs::host::pump(app, ctx);
}

/// The names of the colors, gradients and patterns of library `name`.
fn library_items(app: &VectorzApp, name: &str) -> Vec<String> {
    let (_, lib) = app.session.libraries.all().iter().find(|(_, l)| l.name == name).unwrap_or_else(|| panic!("no library {name}"));
    lib.items().map(|(_, _, name)| name.to_owned()).collect()
}
