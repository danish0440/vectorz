//! What the reader knows a legacy `.ai` file VectorZ wrote by. The writer is
//! `vectorz-eps`'s `legacy_ai`.

/// The prolog's procedure set, as `%%DocumentSuppliedResources` names it: a file that has it is
/// read from its program when its layers are asked for ([`crate::import_with`]).
pub const PROCSET: &str = "VectorZ_Legacy 1 0";
