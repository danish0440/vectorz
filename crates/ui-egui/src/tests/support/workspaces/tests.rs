fn app() -> VectorzApp {
    VectorzApp::new(vectorz_engine::Session::new(), crate::Services::default())
}

fn id_of(ui: &UiState, name: &str) -> String {
    find(ui, name).unwrap().id.clone()
}
