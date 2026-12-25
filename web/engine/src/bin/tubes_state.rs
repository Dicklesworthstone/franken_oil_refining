//! The tubes of a working steam reformer, from the top down, for the page's scene.
//!
//! `cargo run --release --locked --manifest-path web/engine/Cargo.toml --bin tubes_state > FILE` writes a state file like those of
//! FORL's own examples, and `bun run state FILE` cuts `web/data/tubes.json` from it.
//!
//! The tubes, the catalyst, the gas that comes in and the temperature of the walls are those that Zečević and Bolf printed of the
//! furnace at Kutina (`tests/fixtures/plant/figures.tsv`), read as `forl-unitops/tests/plant_furnace.rs` reads them. What happens
//! on the way down is `smr::tube::run_tubes` of `forl-unitops`, at level 3. Nothing is fitted.
//!
//! - Flows are those of all tubes together, and `flux` goes through a square meter of their inner wall.
//! - `metal` is the inner side of the wall, hotter than the gas by what the film holds back.
//! - `gas_speed` is that between the rings, of an ideal gas as in FORL, and `seconds` is the time since the top.
//! - `effectiveness` is the share of the catalyst that the reaction would need if gas reached all of it at once.
//! - A row with the level `printed` is a figure of the plant's, and FORL's rows can be held against it.

use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::reforming::ReformingGas;
use forl_unitops::smr::pellet::Pellet;
use forl_unitops::smr::tube::{Packing, Station, Stream, Tubes, run_tubes};
use std::error::Error;
use std::io::Write;

const FIGURES: &str = include_str!("../../../../tests/fixtures/plant/figures.tsv");
const PLANT: &str = "smr/petrokemija";
const STEPS: usize = 100;
const GAS_J_MOL_K: f64 = 8.314_462_618;
const NAMES: [&str; 6] = [
    "methane",
    "carbon_monoxide",
    "carbon_dioxide",
    "hydrogen",
    "steam",
    "nitrogen",
];

/// A figure of the plant's without its unit, which may stand behind the number.
fn figure(case: &str, quantity: &str) -> Result<f64, String> {
    FIGURES
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|f| f.len() > 3 && f[0] == case && f[1] == quantity)
        .and_then(|f| f[2].split_whitespace().next()?.parse().ok())
        .ok_or_else(|| format!("{case} has no {quantity}"))
}

fn main() -> Result<(), Box<dyn Error>> {
    let at = |quantity: &str| figure(PLANT, quantity);
    let share = |quantity: &str| Ok::<_, String>(at(quantity)? / 100.0 * at("feed_flow")?);
    // Methane is what the other printed gases leave. Argon and helium, 0.01%, count as nitrogen.
    let (h2, co2) = (share("feed_hydrogen")?, share("feed_carbon_dioxide")?);
    let n2 = share("feed_nitrogen")? + share("feed_argon_helium")?;
    let ch4 = at("feed_flow")? - h2 - co2 - n2;
    let feed = Stream {
        kelvin: at("inlet_temperature")?,
        pascal: at("inlet_pressure")? * 1e5,
        kmol_h: [ch4, 0.0, co2, h2, ch4 * at("steam_to_carbon")?, n2],
    };
    let tubes = Tubes {
        count: at("tubes")?,
        length_m: at("tube_heated_length")?,
        inner_m: at("tube_inside_diameter")?,
        outer_m: at("tube_outside_diameter")?,
        // Of another furnace's alloy. The paper names its alloy and not its conductivity.
        metal: figure("furnace/aguirre", "tube_metal_conductivity")?,
    };
    let porosity = at("catalyst_porosity")?;
    let packing = Packing {
        pellet: Pellet {
            depth_m: at("catalyst_characteristic_length")?,
            density_kg_m3: at("catalyst_bulk_density")? / (1.0 - porosity),
            porosity,
            tortuosity: at("catalyst_tortuosity")?,
            pore_radius_m: at("catalyst_pore_radius")? * 1e-10,
            activity: 1.0,
        },
        outer_m: at("ring_outside_diameter")? * 1e-3,
        void: porosity,
    };
    let gas = ReformingGas::new(&GasData::gri30()?)?;
    let run = |wall_c: f64| run_tubes(&gas, tubes, packing, feed, |_| wall_c + 273.15, STEPS);

    let mut out = std::io::stdout().lock();
    writeln!(out, "# format\tforl.plant-state\t1")?;
    writeln!(out, "# start\t2026-01-01T00:00:00Z")?;
    writeln!(out, "# step_s\t1")?;
    writeln!(
        out,
        "# place\t@\tdepth below the top of the heated tubes, m"
    )?;
    writeln!(out, "time_s\tobject\tquantity\tvalue\tunit\tlevel\tsource")?;
    for (quantity, value, unit, from) in [
        ("tubes", tubes.count, "count", "tubes"),
        ("length", tubes.length_m, "m", "tube_heated_length"),
        (
            "inside_diameter",
            tubes.inner_m,
            "m",
            "tube_inside_diameter",
        ),
        (
            "outside_diameter",
            tubes.outer_m,
            "m",
            "tube_outside_diameter",
        ),
        (
            "ring_diameter",
            packing.outer_m,
            "m",
            "ring_outside_diameter",
        ),
        ("catalyst", at("catalyst")? * 1e3, "kg", "catalyst"),
        ("fuel", at("fuel_flow")?, "kmol/h", "fuel_flow"),
    ] {
        writeln!(
            out,
            "0\tTUBES\t{quantity}\t{value}\t{unit}\tprinted\tfigure:{PLANT}/{from}"
        )?;
    }
    let mean = |when: &str| {
        Ok::<_, String>(
            (at(&format!("wall_low_{when}"))? + at(&format!("wall_high_{when}"))?) / 2.0,
        )
    };
    // The design point first, then the plant before and after it cooled its walls.
    for (name, wall, outlet, from) in [
        (
            "design",
            at("skin_temperature")?,
            "outlet_temperature",
            "skin_temperature",
        ),
        (
            "before",
            mean("before")?,
            "outlet_before",
            "wall_low_before+wall_high_before",
        ),
        (
            "after",
            mean("after")?,
            "outlet_after",
            "wall_low_after+wall_high_after",
        ),
    ] {
        let object = format!("TUBES/{name}");
        writeln!(
            out,
            "0\t{object}\twall\t{}\tK\tprinted\tfigure:{PLANT}/{from}",
            wall + 273.15
        )?;
        writeln!(
            out,
            "0\t{object}\ttemperature\t{}\tK\tprinted\tfigure:{PLANT}/{outlet}",
            at(outlet)? + 273.15
        )?;
        if name == "design" {
            for gas in ["methane", "carbon_monoxide", "carbon_dioxide"] {
                writeln!(
                    out,
                    "0\t{object}\t{gas}_dry\t{}\tmol/mol\tprinted\tfigure:{PLANT}/outlet_{gas}",
                    at(&format!("outlet_{gas}"))? / 100.0
                )?;
            }
        }
        let stations = run(wall)?;
        let mut seconds = 0.0;
        let mut before: Option<(f64, f64)> = None;
        for station in &stations {
            let Station {
                depth_m, stream, ..
            } = *station;
            let total: f64 = stream.kmol_h.iter().sum();
            let area = std::f64::consts::PI / 4.0 * tubes.inner_m * tubes.inner_m * tubes.count;
            let speed =
                total / 3.6 * GAS_J_MOL_K * stream.kelvin / stream.pascal / (area * packing.void);
            if let Some((depth, slower)) = before {
                seconds += (depth_m - depth) * 0.5 * (1.0 / slower + 1.0 / speed);
            }
            before = Some((depth_m, speed));
            let mut rows = vec![
                ("temperature", stream.kelvin, "K"),
                ("metal", stream.kelvin + station.flux / station.film, "K"),
                ("pressure", stream.pascal, "Pa"),
                ("heat", station.heat_w, "W"),
                ("flux", station.flux, "W/m2"),
                ("effectiveness", station.effectiveness, "1"),
                ("gas_speed", speed, "m/s"),
                ("seconds", seconds, "s"),
            ];
            // At the very top there is no carbon monoxide yet, and so no equilibrium to be short of.
            if stream.kmol_h[1] > 0.0 {
                rows.push(("short_of_rest", station.short_of_equilibrium_k(&gas)?, "K"));
            }
            for (name, flow) in NAMES.iter().zip(stream.kmol_h) {
                rows.push((name, flow, "kmol/h"));
            }
            for (quantity, value, unit) in rows {
                writeln!(
                    out,
                    "0\t{object}@{depth_m:.4}\t{quantity}\t{value:.9}\t{unit}\t3\tmodel:forl_unitops::smr::tube"
                )?;
            }
        }
    }
    Ok(())
}
