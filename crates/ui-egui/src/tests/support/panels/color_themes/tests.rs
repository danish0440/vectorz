fn app() -> VectorzApp {
    let mut app = VectorzApp::new(Session::new(), Default::default());
    app.run("file.new", json!({"width": 100, "height": 100})).unwrap();
    app
}

fn themes(app: &VectorzApp) -> &[ColorTheme] {
    &app.session.prefs.color_themes
}

/// The panel over `app` in a fixture, settled; the app stays reachable through the `Rc`.
fn fixture(app: &Rc<RefCell<VectorzApp>>) -> Fixture {
    let shared = Rc::clone(app);
    let mut fx = Fixture::new(move |ui| show(&mut shared.borrow_mut(), ui));
    fx.room(vec2(300.0, 700.0)).settle();
    fx
}
