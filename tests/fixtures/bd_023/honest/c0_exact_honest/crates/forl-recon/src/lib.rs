//! BD-023 fixture crate.
#![forbid(unsafe_code)]
pub fn read(held: forl_claim::ExactValue) -> i128 {
    held.value()
}
