fn app() -> VectorzApp {
    let mut app = VectorzApp::new(Session::new(), Default::default());
    app.run("file.new", json!({"width": 300, "height": 300})).unwrap();
    app
}

/// An app with a window, which the dialogs open in.
fn app_with_window() -> VectorzApp {
    crate::testing::windowed(app())
}

/// An app whose open path's middle anchor is direct-selected and has both handles, from Make Smooth.
fn app_with_smooth_anchor() -> VectorzApp {
    let mut app = app();
    let r = app.run("path.create", json!({"anchors": [{"x": 10, "y": 10}, {"x": 110, "y": 10}, {"x": 110, "y": 110}], "closed": false})).unwrap();
    let id = vectorz_doc::NodeId(r["id"].as_u64().unwrap());
    app.session
        .select(|_, sel| {
            sel.set([id]);
            sel.anchors.insert(id, [(0, 1)].into_iter().collect());
        })
        .unwrap();
    app.run("addon.pathtools.smooth", json!({})).unwrap();
    app
}

/// Runs `f` on the held options dialog, `None` when none is open.
fn held<R>(app: &VectorzApp, f: impl FnOnce(Option<&mut HostedParamDialog>) -> R) -> R {
    app.dialogs().expect("the window's dialogs").with(|h| f(h.get_mut::<HostedParamDialog>()))
}

/// The straight lines the active tool draws over the canvas: Measure & Inspect's normals, and its last measurement's.
fn lines(app: &mut VectorzApp) -> usize {
    let view = app.view_info();
    let overlays = app.session.overlays(view);
    overlays.iter().filter(|overlay| matches!(overlay, vectorz_tools::Overlay::Line { .. })).count()
}
