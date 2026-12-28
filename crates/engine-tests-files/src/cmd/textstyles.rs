use serde_json::{Value, json};
use vectorz_doc::{
    CharStyle, Node, NodeId, NodeKind, ParaStyle,
    text::{NORMAL_CHAR, NORMAL_PARA},
};
use vectorz_engine::Session;

pub(crate) use vectorz_engine::cmd::textstyles::*;

mod tests;
