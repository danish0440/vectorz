/// One frame of the canvas inside a central panel. → nothing; the app's view is set by it.
fn frame(app: &mut VectorzApp, ctx: &egui::Context, events: Vec<Event>) {
    app.sync_views();
    let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1000.0, 700.0))), events, ..Default::default() };
    let mut out = ctx.run_ui(raw, |ui| {
        egui::CentralPanel::default().show(ui, |ui| canvas::show(app, ui));
    });
    out.textures_delta.clear();
}

/// A new 400 × 300 document with the canvas shown once, so the view exists.
fn app_with_canvas() -> (VectorzApp, egui::Context) {
    let mut app = VectorzApp::new(Session::new(), Default::default());
    app.run("file.new", json!({"width": 400, "height": 300})).unwrap();
    let ctx = crate::testing::ui_context();
    frame(&mut app, &ctx, vec![]);
    (app, ctx)
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() }
}
