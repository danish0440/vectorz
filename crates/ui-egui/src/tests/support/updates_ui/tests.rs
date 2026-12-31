/// The release the tests offer.
#[cfg(not(target_arch = "wasm32"))]
fn release_99() -> craft::update::Release {
    craft::update::Release {
        tag: "v99.0.0".into(),
        version: craft::update::parse_version("99.0.0"),
        name: "VectorZ 99.0.0".into(),
        html_url: "https://github.com/danish0440/vectorz/releases/tag/v99.0.0".into(),
        ..Default::default()
    }
}
