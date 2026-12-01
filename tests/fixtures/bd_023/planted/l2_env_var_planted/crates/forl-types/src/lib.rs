//! BD-023 fixture crate.
#![forbid(unsafe_code)]
pub fn home() -> Option<String> {
    std::env::var("HOME").ok()
}
