/// An app with a window context for the dialog host and no document.
pub(in crate::dialogs) fn app() -> VectorzApp {
    crate::testing::windowed(VectorzApp::new(Session::new(), Default::default()))
}
