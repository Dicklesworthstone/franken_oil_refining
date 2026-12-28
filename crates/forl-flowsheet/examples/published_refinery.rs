//! The refinery that buys what two plants printed lives in `crates/forl-archetype/src` since RC-57. This file passes it on to the tests and examples that take it in from here, and prints it.
//!
//! numbers: none (they stand in the files of that crate)

#[allow(dead_code)]
#[path = "../../forl-archetype/src/site/refinery/mod.rs"]
mod held;

pub use held::*;

use forl_flowsheet::network::ProcessStream;
use std::time::Instant;

#[allow(dead_code)]
/// The answer goes to standard output, the same bytes each time. How long it took goes to standard error.
fn main() -> Result<(), String> {
    let start = Instant::now();
    let basis = Basis::new();
    let units = Units::new(&basis);
    let outcome = run(&basis, &units, &Case::default()).map_err(|error| {
        let code = error.refusal_code_with(ExampleError::refusal_code);
        format!("refusal {code:?}: {error:?}")
    })?;
    let settled = start.elapsed().as_secs_f64();
    for line in report(&basis, &units, &outcome) {
        for (quantity, value) in &line.values {
            println!(
                r#"{{"unit":"{}","model":"{}","level":{},"quantity":"{quantity}","value":{value}}}"#,
                line.unit, line.model, line.level
            );
        }
        eprintln!(r#"{{"unit":"{}","seconds":{}}}"#, line.unit, line.seconds);
    }
    let flow = |side: &str, name: &str, unit: &str, stream: &ProcessStream| {
        let elements = stream.inventory.elements(&basis.layout).unwrap();
        let tonnes = basis.weights.mass_fg(&elements).unwrap() as f64 / 1e21;
        println!(
            r#"{{"unit":"{unit}","{side}":"{name}","t_h":{tonnes},"hydrogen_kmol_h":{}}}"#,
            kmol(stream, H2)
        );
    };
    for (name, unit, index) in FEEDS {
        flow("feed", name, unit, &outcome.feeds[&port(unit, index)]);
    }
    for (name, unit, index) in PRODUCTS {
        flow("product", name, unit, outcome.outlet(unit, index));
    }
    let receipt = &outcome.result.receipt;
    let (columns, fire) = (&outcome.columns.receipt, &outcome.fire.receipt);
    println!(
        r#"{{"unit":"SITE","passes":{},"retreats":{},"energy_residual_j":{},"receipt":"{:?}","columns_receipt":"{:?}","furnace_receipt":"{:?}"}}"#,
        receipt.passes,
        receipt.retreats,
        receipt.energy.residual_j + columns.energy.residual_j + fire.energy.residual_j,
        receipt.digest(),
        columns.digest(),
        fire.digest()
    );
    eprintln!(r#"{{"unit":"SITE","seconds":{settled}}}"#);
    Ok(())
}
