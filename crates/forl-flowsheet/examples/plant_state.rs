//! The state of a refinery, hour by hour, in one file that a 3D scene can draw (RC-33.7).
//!
//! The refinery is the one in `published_refinery.rs`. This example runs it for a day and prints every stream and unit. One
//! input changes: each hour a little less diesel comes than in the hour before.
//!
//! The file is text with tabs. Lines that start with `#` come first, each with a key, so that a reader can skip those it does
//! not know:
//!
//! ```text
//! # format      forl.plant-state   1
//! # start       2026-01-01T00:00:00Z          what time_s counts from
//! # step_s      3600                          how long a row holds, from its time_s on
//! # hour        3600       feed.diesel  0.998 the share of its usual flow that this stream has in this hour
//! # place       @          what follows it in an object's name: the share of the length from the inlet
//! # component   CH4        C:1 H:4            the atoms in one molecule
//! # connect     SMR.0      SMR      KNOCKOUT  a stream, where it leaves and where it enters; `-` is outside the site
//! ```
//!
//! Then one row per time, object and quantity, under the names `time_s object quantity value unit level source`. Every hour has
//! the same rows in the same order.
//!
//! - **Amounts are totals of one step**: `amount.*` and `oil.*` in mol, `enthalpy`, `heat` and `work` in J. Divide by `step_s`
//!   for a rate. Moles and joules are the ledger's own and are printed without rounding, so they balance exactly. `amount.*`
//!   counts molecules; the diesel is no molecule, and `oil.*` gives its elements.
//! - **`gas_amount`** is all the gas in mol that crosses a place in the reformer's beds or the furnace tubes in one step, through
//!   the whole ring or all tubes together. Its speed follows with the pressure, the temperature and the open cross-section.
//! - **An object with `@`** is a place inside a unit: `SMR/tube@0.3` lies three tenths of the way from the inlet. The reformer's
//!   gas crosses its beds from the side, and there the length is `depth`.
//! - **`gas_share`** is the gas in a stream by mass: 1 for a gas, 0 for a liquid. It is empty where nobody has worked out how
//!   much boils. The models take the diesel for a liquid that dissolves nothing. The separators part gas and liquid completely.
//! - **An empty value** was not computed. Zero is a computed zero. A size that no source prints has no row.
//! - **`source`** starts with `model:` and a module, with `figure:` and a row of `tests/fixtures/plant/figures.tsv`, or with
//!   `invented:`. For an empty value it is `none`.
//! - **`level`** is that of the model behind the number, as in `docs/twin.md`: 0 for an invented number, `printed` for a figure
//!   from a source, and empty for an empty value. The plants print what enters and leaves a unit or a bed. No plant has checked
//!   the places between.
//! - **A reformer bed is a ring.** Its thickness is `depth`, and its `inner_radius` is invented. Its height follows from its mass:
//!   `catalyst / (catalyst_density * pi * depth * (2 * inner_radius + depth))`, which is 8 to 10 m.
//! - **The reformer's catalyst density** is a default of the simulator that its source used. The source does not say whether it
//!   is that of the pellets or of the bed. If it is the pellets', the beds are 2.5 times as high.
//! - **The reformer's `catalyst_void`**, the share of a bed between the pellets, is a default of the same simulator.
//! - **`REFORMER/exchanger`** lets the last bed's outlet warm the feed, which boils in it. The first heater gives the rest. The refinery's books know
//!   both parts together: `heat_passed` and the `heat` of the four heaters are the heat of `REFORMER`, and `heat_passed` taken from the `heat` of
//!   `REFSEP/cooler` leaves the heat of `REFSEP`.
//! - **A heater's fire.** `gross_heat` is what its fuel holds with the water of its flue gas condensed: the heater's `heat`, its `stack_loss` and its
//!   `wall_loss`. The fuel is the gas that a refinery in Detroit burned, not this refinery's own. How far such heaters are from that refinery's
//!   measured ones stands in `docs/twin.md` (RC-33.66).
//! - **The shift beds** come in the order of the gas: `SHIFT/cooler.1`, `SHIFT/bed.1` and so on. The model knows their ends only, `@0`
//!   and `@1`, and no size of a bed, because its gas comes to rest in each.
//! - **The furnace** burns three gases. Each has a row `net_heat`, its heat of combustion with the water as vapor. `FURNACE/tubes` gives the
//!   steam reformer's tubes their heat, and `FURNACE/steam-and-walls` is what neither they nor the flue gas took. No source prints the size of
//!   the stack, so its gas has a flow and no speed.
//! - **Each hour is a steady state of its own.** Nothing between two hours is computed.
//!
//! numbers: published (tests/fixtures/plant/figures.tsv, through `published_refinery.rs`; the hourly flow of diesel is invented)

#[allow(dead_code)]
#[path = "published_refinery.rs"]
pub mod refinery;

#[path = "../../forl-archetype/src/state/rows.rs"]
pub mod rows;

use refinery::{Basis, Case, ExampleError, FEEDS, Units, run};
use rows::{Parts, Rows, feed_name, outlets, parts};
use std::fmt::Write;

pub use rows::UNITS;

/// A date for the scene's clock. The plants' papers give none.
pub const START: &str = "2026-01-01T00:00:00Z";
pub const STEP_S: usize = 3_600;
pub const HOURS: usize = 24;
pub const COLUMNS: &str = "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource";

/// The diesel's flow over its usual one. At 6% less, the hydrotreater would have more gas per oil than its plant ever had.
pub fn diesel_share(hour: usize) -> f64 {
    1.0 - 0.002 * hour as f64
}

fn hour(basis: &Basis, units: &Units<'_>, parts: &Parts, hour: usize) -> Result<String, String> {
    let case = Case {
        diesel: diesel_share(hour),
        ..Case::default()
    };
    let outcome = run(basis, units, &case).map_err(|error| {
        let code = error.refusal_code_with(ExampleError::refusal_code);
        format!("hour {hour}: refusal {code:?}: {error:?}")
    })?;
    let mut rows = Rows {
        fuel: forl_flowsheet::heaters::FUEL,
        basis,
        parts,
        time_s: hour * STEP_S,
        text: String::new(),
    };
    for which in 0..FEEDS.len() {
        rows.feed(&outcome, which);
    }
    rows.behind(units, &outcome);
    Ok(rows.text)
}

/// The file with these hours of the day. The hours are independent, and each has a thread of its own.
pub fn state(hours: &[usize]) -> Result<String, String> {
    let basis = Basis::new();
    let units = Units::new(&basis);
    let parts = parts(&basis);
    let mut text = format!("# format\tforl.plant-state\t1\n# start\t{START}\n# step_s\t{STEP_S}\n");
    text.push_str("# place\t@\tshare of the length from the inlet\n");
    for &hour in hours {
        let time_s = hour * STEP_S;
        writeln!(
            text,
            "# hour\t{time_s}\tfeed.diesel\t{:.3}",
            diesel_share(hour)
        )
        .unwrap();
    }
    for (molecule, atoms) in parts.molecules.iter().zip(&parts.atoms) {
        writeln!(text, "# component\t{}\t{atoms}", molecule.name).unwrap();
    }
    for (name, to, _) in FEEDS {
        writeln!(text, "# connect\t{}\t-\t{to}", feed_name(name)).unwrap();
    }
    for (from, index, to, _) in outlets() {
        writeln!(text, "# connect\t{from}.{index}\t{from}\t{to}").unwrap();
    }
    writeln!(text, "{COLUMNS}").unwrap();

    let (basis, units, parts) = (&basis, &units, &parts);
    let solved: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = hours
            .iter()
            .map(|&i| scope.spawn(move || hour(basis, units, parts, i)))
            .collect();
        let answers = threads.into_iter().map(|thread| thread.join().unwrap());
        answers.collect()
    });
    for rows in solved {
        text.push_str(&rows?);
    }
    Ok(text)
}

fn main() -> Result<(), String> {
    let day: Vec<_> = (0..HOURS).collect();
    print!("{}", state(&day)?);
    Ok(())
}
