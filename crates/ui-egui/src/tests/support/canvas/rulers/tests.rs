fn app() -> VectorzApp {
    let mut app = VectorzApp::new(Session::new(), Default::default());
    app.session.execute("file.new", &json!({"width": 400, "height": 300})).unwrap();
    app.ui.view.rulers = true;
    app.ui.view.smart_guides = false;
    app.ui.view.snap_to_point = false;
    app
}

fn undo_len(app: &VectorzApp) -> usize {
    app.session.active().unwrap().history.undo.len()
}
