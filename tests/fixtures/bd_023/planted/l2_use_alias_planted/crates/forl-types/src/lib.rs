//! BD-023 fixture crate.
#![forbid(unsafe_code)]
use std::fs as f;
pub fn load() -> Vec<u8> {
    f::read("x").unwrap_or_default()
}
