/// An app with a 200 x 200 document.
fn app() -> VectorzApp {
    let mut app = VectorzApp::new(Session::new(), Default::default());
    app.run("file.new", json!({"width": 200, "height": 200})).unwrap();
    app
}

/// A 10-point-tall rectangle at `x`, added to the library as graphic `name` when there is one →
/// its ids.
fn art(app: &mut VectorzApp, x: f64, name: Option<&str>) -> Vec<vectorz_doc::NodeId> {
    let id = app.run("shape.rectangle", json!({"x": x, "y": 10, "width": 10.0 + x, "height": 20})).unwrap()["id"].as_u64().unwrap();
    if let Some(name) = name {
        app.run("library.add", json!({"kind": "graphic", "ids": [id], "name": name})).unwrap();
    }
    vec![vectorz_doc::NodeId(id)]
}

/// The open dialog opened last, and the value of its field `name`.
fn last_dialog(app: &VectorzApp) -> (craft::ui::dialog::DialogId, Value) {
    let open = open_dialogs(app);
    let last = open.last().expect("a dialog is open");
    (last.id, last.fields.as_ref().and_then(|f| f.get("name")).cloned().unwrap_or_default())
}

/// Type "Sale" at 31 pt, added to the document → its id.
fn sale(app: &mut VectorzApp) -> NodeId {
    NodeId(app.run("text.create", json!({"x": 10, "y": 80, "text": "Sale", "size": 31})).unwrap()["id"].as_u64().unwrap())
}
