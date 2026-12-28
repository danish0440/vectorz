fn new_app(services: Services) -> VectorzApp {
    crate::testing::windowed(VectorzApp::new(Session::new(), services))
}
