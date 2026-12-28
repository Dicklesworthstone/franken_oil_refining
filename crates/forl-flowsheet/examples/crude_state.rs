//! The refinery's day lives in `crates/forl-archetype/src` since RC-57. This file passes it on to the tests and examples that take it in from here, and prints it.
//!
//! numbers: none (they stand in the files of that crate)

#[allow(dead_code)]
#[path = "../../forl-archetype/src/lib.rs"]
mod archetype;

use archetype::Crew;
#[path = "../../forl-cli/src/refinery/threads.rs"]
mod threads;

pub use archetype::state::*;

/// These hours of the day, each on a thread.
pub fn state(hours: &[usize]) -> Result<String, String> {
    archetype::state::state(hours, &threads::Threads)
}

#[allow(dead_code)]
fn main() -> Result<(), String> {
    let day: Vec<_> = (0..HOURS).collect();
    print!("{}", state(&day)?);
    Ok(())
}
