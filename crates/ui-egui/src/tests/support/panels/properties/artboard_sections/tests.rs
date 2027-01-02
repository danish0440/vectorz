/// Three artboards with the Artboard tool in use, the first active and `selected` selected.
fn three_boards(selected: &[usize]) -> VectorzApp {
    let mut app = VectorzApp::new(vectorz_engine::Session::new(), Default::default());
    app.run("file.new", json!({"width": 200, "height": 100, "units": "Points", "artboards": 3})).unwrap();
    app.select_tool("artboard");
    artboards::select(&mut app, 0);
    app.session.set_tool_option("selected", &json!(selected));
    app
}

fn doc(panel: &Panel) -> vectorz_doc::Document {
    vectorz_doc::Document::clone(&panel.app().session.active().unwrap().doc)
}
