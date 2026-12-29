pub(super) fn app() -> VectorzApp {
    let mut app = crate::testing::windowed(VectorzApp::new(Session::new(), crate::Services::default()));
    app.run("file.new", json!({})).unwrap();
    app.session.prefs.show_external_script_warning = false;
    app
}
