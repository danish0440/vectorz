/// The family of the first run of the type `id`.
fn font_of(app: &VectorzApp, id: u64) -> String {
    first_style(app, id).font_family
}

fn first_style(app: &VectorzApp, id: u64) -> vectorz_doc::CharStyle {
    match &app.session.active().unwrap().doc.node(vectorz_doc::NodeId(id)).unwrap().kind {
        NodeKind::Text(t) => t.first_style(),
        _ => panic!("not type"),
    }
}
