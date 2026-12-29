use serde_json::json;
use vectorz_effects::svg_filter::defaults::DEFAULT_FILTERS;
use vectorz_ui_egui::VectorzApp;

mod tests {
    use super::*;
    use vectorz_engine::Session;

    include!("../../../ui-egui/src/tests/support/dialogs/svg_filter/tests.rs");

    #[test]
    fn the_dialog_draws_its_filters_and_buttons() {
        let mut app = app();
        rect(&mut app);
        let mut p = crate::tests::panel_harness::Panel::new(app, crate::tests::picks::dialogs);
        crate::menus::invoke(&mut p.app(), "ui.svgFilterDialog", json!({}));
        p.frame();
        for name in [DEFAULT_FILTERS[0].name, "New", "OK", "Cancel"] {
            assert!(p.shows(name), "{name} is drawn");
        }
    }
}
