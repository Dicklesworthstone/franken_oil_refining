//! The refinery's year of weather lives in `crates/forl-archetype/src` since RC-57. This file passes it on to the tests and examples that take it in from here, and prints it.
//!
//! numbers: none (they stand in the files of that crate)

#[allow(dead_code)]
#[path = "../../forl-archetype/src/lib.rs"]
mod archetype;

pub use archetype::Crew;
#[path = "../../forl-cli/src/refinery/threads.rs"]
mod threads;
pub use threads::Threads;

pub use archetype::year::*;

/// A number behind the command is the number of the tower's cells.
#[allow(dead_code)]
fn main() -> Result<(), String> {
    let cells = std::env::args().nth(1).map(|cells| cells.parse());
    let cells = cells.unwrap_or(Ok(site::cooling::CELLS));
    let cells = cells.map_err(|error| format!("cells: {error}"))?;
    print!("{}", table(cells, &Threads));
    Ok(())
}
