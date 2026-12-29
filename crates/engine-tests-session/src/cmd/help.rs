use serde_json::json;

mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn links() {
        let mut s = Session::new();
        assert_eq!(s.execute("help.discord", &json!({})).unwrap()["url"], "https://github.com/danish0440/vectorz/issues");
        assert_eq!(s.execute("help.appPage", &json!({})).unwrap()["url"], "https://github.com/danish0440/vectorz");
        assert_eq!(s.execute("help.github", &json!({})).unwrap()["url"], "https://github.com/danish0440/vectorz");
        assert_eq!(s.execute("help.links", &json!({})).unwrap()["website"], "https://github.com/danish0440/vectorz");
    }
}
