//! The refinery's month lives in `crates/forl-arena/src/month` since RC-64, and `forl month` plays it. This example keeps its name, its words and its output.
//!
//! numbers: none (they stand in the files of that crate)

#[allow(dead_code)]
#[path = "../../forl-arena/src/month/mod.rs"]
mod held;

pub use held::*;

#[allow(dead_code)]
fn main() -> Result<(), String> {
    call("refinery_month", std::env::args().skip(1).collect())
}
