//! BD-023 fixture crate.
#![forbid(unsafe_code)]
pub fn run() -> bool {
    std::process::Command::new("true").status().is_ok()
}
