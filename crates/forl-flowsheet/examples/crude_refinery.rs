//! The refinery that starts from crude lives in `crates/forl-archetype/src` since RC-57. This file passes it on to the tests and examples that take it in from here, and prints it.
//!
//! numbers: none (they stand in the files of that crate)

#[allow(dead_code)]
#[path = "../../forl-archetype/src/site/mod.rs"]
mod held;

pub use held::*;

/// The answer goes to standard output, the same bytes each time. How long it took goes to standard error.
#[allow(dead_code)]
fn main() -> Result<(), String> {
    let told = told(&basis(), Hour::default()).map_err(|error| {
        let code = error.refusal_code_with(refinery::ExampleError::refusal_code);
        format!("refusal {code:?}: {error:?}")
    })?;
    print!("{}", told.lines);
    eprint!("{}", told.seconds);
    Ok(())
}
