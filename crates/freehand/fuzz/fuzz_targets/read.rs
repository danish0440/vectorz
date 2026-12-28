#![cfg_attr(not(test), no_main)]

#[cfg(test)]
use crate as vectorz_freehand;
#[cfg(not(test))]
use libfuzzer_sys::fuzz_target;

// Arbitrary bytes through the sniff and the whole reader, at the default safety limits.
#[cfg(not(test))]
fuzz_target!(|bytes: &[u8]| {
    let _ = exercise(bytes);
});

pub(crate) fn exercise(bytes: &[u8]) -> Result<vectorz_freehand::Document, vectorz_freehand::Error> {
    let _ = vectorz_freehand::is_freehand(bytes);
    let _ = vectorz_freehand::has_drawing_structure(bytes);
    let _ = vectorz_freehand::may_be_drawing(bytes);
    vectorz_freehand::read(bytes, vectorz_freehand::Limits::default())
}
