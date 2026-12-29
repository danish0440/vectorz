use vectorz_ui_egui::VectorzApp;

pub(crate) use vectorz_ui_egui::troubleshooting::*;

mod tests {
    use vectorz_engine::Session;

    use super::*;

    #[test]
    fn the_launch_notices_name_the_command_that_copies_the_details() {
        let mut app = VectorzApp::new(Session::new(), Default::default());
        earlier_session_error(&mut app);
        assert_eq!(app.ui.status, EARLIER_SESSION_ERROR);
        assert!(EARLIER_SESSION_ERROR.contains("Help › Copy Troubleshooting Info"));
        last_session_stopped(&mut app);
        assert_eq!(app.ui.status, LAST_SESSION_STOPPED);
    }
}
