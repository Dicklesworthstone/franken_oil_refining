//! BD-024 fixture crate.
#![forbid(unsafe_code)]

pub fn read() -> std::io::Result<Vec<u8>> {
    std::fs::read("x")
}
