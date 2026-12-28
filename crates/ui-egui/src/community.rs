//! Community and project links: the Discord button (app bar) and the URLs About and Home list.
//! Icons are Lucide's (ISC); Discord's own logo is a trademark, so the button uses a chat icon
//! on GitHub's colour with the word "Help".

use craft::behavior::IconId;
use craft::ui::buttons::Button;
use craft::ui::contract::{Props, Show};
use craft::ui::primitives::IconSpec;
use craft::ui::style::DataColor;
use egui::{Color32, Ui};

use crate::VectorzApp;

/// Discord's brand colour (a colour, not a logo).
const DISCORD: Color32 = Color32::from_rgb(0x58, 0x65, 0xF2);

/// The Discord button: the app's filled push button with no edge, as production's app bar drew it, with Discord's colour
/// on its icon alone. It opens the community link.
pub fn discord_button(app: &mut VectorzApp, ui: &mut Ui) {
    let icon = IconSpec::svg(IconId::new("message-circle")).data_color(DataColor::new(DISCORD));
    let shown = Button::new(tl!("Help")).icon(icon).tooltip(tl!("Join the community on GitHub")).show(ui);
    if shown.clicks > 0 {
        app.open_link("help.discord");
    }
}

/// The website, app page and GitHub links as (English label, URL), in that order: the one source
/// About and Home list them from.
pub fn link_urls(app: &mut VectorzApp) -> [(&'static str, String); 3] {
    let l = app.session.execute("help.links", &serde_json::json!({})).unwrap_or_default();
    let url = |k: &str| l[k].as_str().unwrap_or("").to_string();
    [
        (tl!("Upstream project"), url("website")),
        (tl!("VectorZ on GitHub"), url("appPage")),
        (tl!("Source code on GitHub"), url("github")),
    ]
}
