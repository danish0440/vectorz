//! A 100 × 100 document, selecting in it, and drawing it.

use craft_geom::Affine;
use serde_json::{Value, json};
use vectorz_doc::NodeId;
use vectorz_engine::Session;
use vectorz_render::Rendered;

include!("../../engine/src/tests/support/shared/clip.rs");

/// The active document's 100×100 artboard, rendered transparent.
pub fn render(s: &Session) -> Rendered {
    vectorz_render::Renderer::new().render(&s.doc().unwrap().doc, 100, 100, Affine::IDENTITY, &Default::default())
}
