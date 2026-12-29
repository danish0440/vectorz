fn app() -> VectorzApp {
    let mut app = crate::testing::windowed(VectorzApp::new(Session::new(), Default::default()));
    app.session.execute("file.new", &json!({"width": 100, "height": 100})).unwrap();
    app
}

fn rect(app: &mut VectorzApp) -> u64 {
    app.session.execute("shape.rectangle", &json!({"x": 10, "y": 10, "width": 20, "height": 20})).unwrap()["id"].as_u64().unwrap()
}
