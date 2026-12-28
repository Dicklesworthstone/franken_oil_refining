//! The CO₂ plant beside the refinery at Mongstad in Norway over time (`forl_unitops::amine::moving`): sizes and settings of a real plant, FORL's laws.
//!
//!     cargo run --locked --release -p forl-flowsheet --example amine_moves
//!     cargo run --locked --release -p forl-flowsheet --example amine_moves -- tests
//!
//! - **Without a word** the plant stands still in its first setting. Then the gas, the reboiler's heat, the solvent or all three fall by a fifth from
//!   one moment to the next. It prints a row for every five minutes: the CO₂ taken from the gas and the CO₂ driven out of the solvent, kg/s, for
//!   each of the four. The last rows say after how many minutes the CO₂ driven out has made half and nine tenths of its way.
//! - **With `tests`** it prints the forecast for the plant's ten settings at rest and for its three recorded tests, a row for every quarter of a
//!   minute, in the form that `scripts/plant/amine_moves_reference.py --judge` reads.
//!
//! What goes into the gas side answers at once. What comes out at the other end answers late, because about 38 m³ of solvent lie between them.
//!
//! numbers: published (tests/fixtures/plant)

#[path = "../../forl-unitops/tests/plant/mongstad.rs"]
mod mongstad;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_unitops::amine::equilibrium::AmineModelError;
use forl_unitops::amine::moving::{CO2_KG_MOL, Given, Plant, Told};

/// What is left of a flow that falls.
/// numbers: invented
const LEFT: f64 = 0.8;
/// How long the plant is watched. After that time the slowest of the four has long settled.
/// numbers: solver
const MINUTES: usize = 720;
const NAMES: [&str; 4] = ["gas", "heat", "solvent", "all"];

fn kg_s(told: &Told) -> [f64; 2] {
    [told.taken_mol_s, told.driven_mol_s].map(|mol| mol * CO2_KG_MOL)
}

/// CO₂ taken and driven out, kg/s, before the fall and after each quarter of a minute.
fn falls(name: &str) -> Result<Vec<[f64; 2]>, AmineModelError> {
    let (calm, metres) = mongstad::case(1);
    let mut plant = Plant::at_rest(mongstad::sizes(metres), &calm)?;
    let left = |what: &str| {
        if name == what || name == "all" {
            LEFT
        } else {
            1.0
        }
    };
    let after = Given {
        gas_mol_s: left("gas") * calm.gas_mol_s,
        co2_mol_s: left("gas") * calm.co2_mol_s,
        rich_kg_s: left("solvent") * calm.rich_kg_s,
        reboiler_w: left("heat") * calm.reboiler_w,
        ..calm
    };
    let mut out = vec![kg_s(&plant.step(&calm, mongstad::STEP_S)?)];
    for _ in 0..4 * MINUTES {
        out.push(kg_s(&plant.step(&after, mongstad::STEP_S)?));
    }
    Ok(out)
}

/// The first minute from which on the CO₂ driven out has this share of its way behind it.
fn behind(run: &[[f64; 2]], share: f64) -> f64 {
    let [from, to] = [run[0][1], run[run.len() - 1][1]];
    let before = run
        .iter()
        .rposition(|[_, driven]| (driven - from) / (to - from) < share);
    before.map_or(0.0, |i| (i + 1) as f64 / 4.0)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("tests") {
        println!("test\tminute\tdriven_kg_s\ttaken_kg_s");
        for number in 1..=10 {
            let (given, metres) = mongstad::case(number);
            let mut plant = Plant::at_rest(mongstad::sizes(metres), &given)?;
            let [taken, driven] = kg_s(&plant.step(&given, 120.0)?);
            println!("case-{number}\t-\t{driven:.5}\t{taken:.5}");
        }
        for (test, still) in mongstad::TESTS {
            mongstad::run(test, still, |minute, told| {
                let [taken, driven] = kg_s(told);
                println!("{test}\t{minute}\t{driven:.5}\t{taken:.5}");
            })?;
        }
        return Ok(());
    }
    let runs = NAMES
        .into_iter()
        .map(falls)
        .collect::<Result<Vec<_>, _>>()?;
    let heads = NAMES.map(|n| format!("{n}_taken_kg_s\t{n}_driven_kg_s"));
    println!("minute\t{}", heads.join("\t"));
    for i in (0..=4 * MINUTES).step_by(20) {
        let cells: Vec<_> = runs
            .iter()
            .map(|run| format!("{:.4}\t{:.4}", run[i][0], run[i][1]))
            .collect();
        println!("{}\t{}", i / 4, cells.join("\t"));
    }
    for (name, run) in NAMES.iter().zip(&runs) {
        let [half, most] = [0.5, 0.9].map(|share| behind(run, share));
        println!(
            "# {name} less by a fifth: half of the way of the CO2 driven out after {half} min, nine tenths after {most} min"
        );
    }
    Ok(())
}
