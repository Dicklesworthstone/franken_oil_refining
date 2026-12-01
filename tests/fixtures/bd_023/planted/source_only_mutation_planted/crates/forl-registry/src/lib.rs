//! BD-023 fixture crate.
#![forbid(unsafe_code)]
pub fn load() -> Vec<u8> {
    std::fs::read("x").unwrap_or_default()
}
