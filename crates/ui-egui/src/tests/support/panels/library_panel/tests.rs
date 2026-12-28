fn app() -> VectorzApp {
    let mut app = VectorzApp::new(Session::new(), Default::default());
    app.run("file.new", json!({"width": 200, "height": 200})).unwrap();
    app
}

/// Set the fields of the hosted save dialog that `app` shows and press its OK.
pub(crate) fn confirm_save(app: &mut VectorzApp, fields: &[(&str, Value)]) {
    let id = open_dialogs(app).last().map(|d| d.id).expect("a save dialog is open");
    answer_dialog(app, id, fields, true);
}

/// Answers the save pick `app` asked with the name it suggests in `/tmp`, and runs the pick's continuation.
pub(crate) fn save_to_tmp(app: &mut VectorzApp, picker: &Picker) {
    let name = picker.requests().last().and_then(|r| r.file_name.clone()).expect("a save pick is open");
    picker.answer_saved(&format!("/tmp/{name}"), None);
    let ctx = app.ui_ctx().clone().expect("a window context");
    crate::tests::picks::poll(app, &ctx);
}
