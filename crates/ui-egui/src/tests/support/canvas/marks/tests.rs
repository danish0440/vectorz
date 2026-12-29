fn app() -> VectorzApp {
    let mut app = VectorzApp::new(Session::new(), Default::default());
    app.session.execute("file.new", &json!({"width": 400, "height": 300})).unwrap();
    app
}
