/// An app with one Letter document open.
fn app_with_a_document() -> VectorzApp {
    let mut app = VectorzApp::new(Session::new(), Services::default());
    app.session.add_document(vectorz_doc::Document::new(612.0, 792.0), None);
    app.sync_views();
    app
}
