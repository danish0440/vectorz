fn effects(app: &VectorzApp, item: Option<usize>) -> Vec<vectorz_doc::Effect> {
    first_selected(app).unwrap().appearance.effects_at(item).cloned().unwrap_or_default()
}
