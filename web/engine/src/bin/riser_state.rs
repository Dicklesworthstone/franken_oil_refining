//! The riser of a working catalytic cracker, half a meter at a time, for the page's scene.
//!
//! `cargo run --release --locked --manifest-path web/engine/Cargo.toml --bin riser_state > FILE` writes a state file like those of
//! FORL's own examples, and `bun run state FILE` cuts `web/data/riser.json` from it.
//!
//! The pipe, the oil, the steam and the catalyst are those that Ali and Rohani measured in four runs of one plant
//! (`tests/fixtures/plant/figures.tsv`). What happens on the way up is `FccL1Card::riser` of `forl-unitops`, at level 2. It gives
//! the top of a pipe, and nothing in it runs downwards, so a shorter pipe gives what a longer one holds at that height.
//!
//! - `gas_oil`, `gasoline`, `gas` and `coke` are shares of the oil that came in, by weight.
//! - `seconds` is how long the catalyst has been in the pipe. FORL doesn't print it. The same oil on the same catalyst, held for
//!   a time instead of a height, has cracked as far after exactly these seconds.
//! - `gas_speed` is that of an ideal gas that fills the pipe, as in FORL.
//! - A row with the level `printed` is a figure of the plant's, and FORL's rows can be held against it.

use forl_unitops::fcc::{FccL1Card, RiserContact, RiserFeed, RiserOutlet};
use std::error::Error;
use std::io::Write;

const FIGURES: &str = include_str!("../../../../tests/fixtures/plant/figures.tsv");
const PLACES: usize = 66;
const GAS_J_MOL_K: f64 = 8.314_462_618;

/// A figure of the plant's, in the unit that it has to have.
fn figure(case: &str, quantity: &str, unit: &str) -> Result<f64, String> {
    FIGURES
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|f| f.len() > 3 && f[0] == case && f[1] == quantity && f[3] == unit)
        .and_then(|f| f[2].parse().ok())
        .ok_or_else(|| format!("{case} has no {quantity} in {unit}"))
}

struct Run {
    case: String,
    feed: RiserFeed,
    cat_to_oil: f64,
    catalyst_k: f64,
}

fn at(card: &FccL1Card, run: &Run, contact: RiserContact) -> Option<RiserOutlet> {
    let feed = RiserFeed {
        contact,
        ..run.feed
    };
    card.riser(&feed, run.cat_to_oil, run.catalyst_k).ok()
}

/// How long the catalyst has to hold the oil until `left` of it is still gas oil.
fn seconds(card: &FccL1Card, run: &Run, left: f64) -> f64 {
    let (mut early, mut late) = (0.0, 60.0);
    for _ in 0..60 {
        let middle = 0.5 * (early + late);
        // A time so long that FORL refuses to follow it is too long.
        match at(card, run, RiserContact::Seconds(middle)) {
            Some(out) if out.yields.unconverted_vgo > left => early = middle,
            _ => late = middle,
        }
    }
    0.5 * (early + late)
}

fn main() -> Result<(), Box<dyn Error>> {
    let plant = "cracker/ali-rohani";
    let (diameter, height) = (
        figure(plant, "riser_diameter", "m")?,
        figure(plant, "riser_height", "m")?,
    );
    let molar = [
        figure(plant, "gas_oil_molar_mass", "kg/kmol")?,
        figure(plant, "gasoline_molar_mass", "kg/kmol")?,
        figure(plant, "gas_molar_mass", "kg/kmol")?,
        figure(plant, "steam_molar_mass", "kg/kmol")?,
    ];
    let card = FccL1Card::default();
    let mut out = std::io::stdout().lock();
    writeln!(out, "# format\tforl.plant-state\t1")?;
    writeln!(out, "# start\t2026-01-01T00:00:00Z")?;
    writeln!(out, "# step_s\t1")?;
    writeln!(out, "# place\t@\theight above the foot of the riser, m")?;
    writeln!(out, "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource")?;
    let model = "model:forl_unitops::fcc::riser";
    for (quantity, value) in [("diameter", diameter), ("height", height)] {
        writeln!(
            out,
            "0\tRISER\t{quantity}\t{value}\tm\tprinted\tfigure:{plant}/riser_{quantity}"
        )?;
    }
    for number in 1..=4 {
        let case = format!("{plant}-{number}");
        let oil = figure(&case, "feed_flow", "kg/s")?;
        let pressure = figure(&case, "inlet_pressure", "kPa")? * 1_000.0;
        let run = Run {
            feed: RiserFeed {
                oil_kg_s: oil,
                oil_k: figure(&case, "feed_temperature", "K")?,
                steam_kg_s: oil * figure(&case, "steam", "wt% feed")? / 100.0,
                steam_k: figure(&case, "steam_temperature", "K")?,
                contact: RiserContact::Seconds(1.0),
            },
            cat_to_oil: figure(&case, "catalyst_to_oil", "kg/kg")?,
            catalyst_k: figure(&case, "catalyst_temperature", "K")?,
            case,
        };
        let object = format!("RISER/run.{number}");
        for (quantity, value, unit, from) in [
            ("oil", run.feed.oil_kg_s, "kg/s", "feed_flow"),
            ("oil_temperature", run.feed.oil_k, "K", "feed_temperature"),
            ("steam", run.feed.steam_kg_s, "kg/s", "steam"),
            (
                "steam_temperature",
                run.feed.steam_k,
                "K",
                "steam_temperature",
            ),
            (
                "catalyst",
                run.cat_to_oil * run.feed.oil_kg_s,
                "kg/s",
                "catalyst_to_oil",
            ),
            (
                "catalyst_temperature",
                run.catalyst_k,
                "K",
                "catalyst_temperature",
            ),
            ("pressure", pressure, "Pa", "inlet_pressure"),
            (
                "gasoline",
                figure(&run.case, "gasoline", "wt% feed")? / 100.0,
                "kg/kg",
                "gasoline",
            ),
            (
                "coke",
                figure(&run.case, "coke", "wt% feed")? / 100.0,
                "kg/kg",
                "coke",
            ),
            (
                "temperature",
                figure(&run.case, "outlet_temperature", "K")?,
                "K",
                "outlet_temperature",
            ),
        ] {
            writeln!(
                out,
                "0\t{object}\t{quantity}\t{value}\t{unit}\tprinted\tfigure:{}/{from}",
                run.case
            )?;
        }
        for place in 0..=PLACES {
            // The foot itself is a pipe of no length, which FORL refuses. A micrometre of pipe cracks nothing yet.
            let up = (height * place as f64 / PLACES as f64).max(1e-6);
            let contact = RiserContact::Pipe {
                diameter_m: diameter,
                height_m: up,
                pressure_pa: pressure,
            };
            let state = at(&card, &run, contact)
                .ok_or_else(|| format!("{object} has no state at {up} m"))?;
            let y = state.yields;
            let steam = run.feed.steam_kg_s / run.feed.oil_kg_s;
            let kmol = y.unconverted_vgo / molar[0]
                + y.gasoline / molar[1]
                + y.gas / molar[2]
                + steam / molar[3];
            let area = std::f64::consts::PI * diameter * diameter / 4.0;
            let speed = run.feed.oil_kg_s * kmol * 1_000.0 * GAS_J_MOL_K * state.temperature_k
                / pressure
                / area;
            let held = seconds(&card, &run, y.unconverted_vgo);
            for (quantity, value, unit) in [
                ("temperature", state.temperature_k, "K"),
                ("gas_oil", y.unconverted_vgo, "kg/kg"),
                ("gasoline", y.gasoline, "kg/kg"),
                ("gas", y.gas, "kg/kg"),
                ("coke", y.coke, "kg/kg"),
                ("gas_speed", speed, "m/s"),
                ("seconds", held, "s"),
            ] {
                writeln!(
                    out,
                    "0\t{object}@{:.1}\t{quantity}\t{value:.9}\t{unit}\t2\t{model}",
                    height * place as f64 / PLACES as f64
                )?;
            }
        }
    }
    Ok(())
}
