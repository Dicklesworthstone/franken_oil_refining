//! The CO₂ plant beside the refinery at Mongstad in Norway, as `forl_unitops::amine::moving` takes it: sizes, its ten settings at rest and its three
//! tests, all from the tables in `tests/fixtures/plant/`. The test `plant_amine_moves` and the example `amine_moves` share it. Whoever takes it in
//! has `mod plant` beside it.

use super::plant::plant;
use forl_unitops::amine::equilibrium::{Amine, AmineModelError, Solvent};
use forl_unitops::amine::moving::{Given, Packing, Plant, Sizes, Told};

const INPUTS: &str = include_str!("../../../../tests/fixtures/plant/amine_moves_inputs.tsv");
/// Solvent without its CO₂, kg/m³.
const DENSE: f64 = 1_010.0;
/// The one number set on this plant: with it case 1 gives its 0.95 kg/s.
const EXCHANGER_W_K: f64 = 421.6e3;
/// Of the gas in the three tests, vol%. The record does not say it.
const CARBON_MOIST: [f64; 2] = [3.62, 3.7];
/// The three tests, and for how many minutes each stands still at its start.
pub const TESTS: [(&str, f64); 3] = [("gas_down", 1.0), ("gas_up", 1.0), ("solvent_down", 5.0)];
/// Four steps to a minute.
pub const STEP_S: f64 = 15.0;

fn here(quantity: &str) -> f64 {
    plant("amine-plant/mongstad", quantity)
}

/// The plant with so many metres of packing in use.
pub fn sizes(metres: f64) -> Sizes {
    let holds = |place: &str| DENSE * here(&format!("holds_{place}"));
    let [rich, lean] = ["exchanger_rich", "exchanger_lean"].map(|side| 0.5 * holds(side));
    let packing = here("packing_area");
    Sizes {
        solvent: Solvent {
            amine: Amine::Monoethanolamine,
            mass_fraction: here("amine") / 100.0,
            bound_acid: 0.0,
        },
        absorber: Packing {
            cells: metres as usize,
            area_m2: here("absorber_length") * here("absorber_width") * metres * packing,
            held_kg: holds("absorber_packing") * metres / 24.0,
            pascal: 1e5 * here("gas_pressure"),
        },
        stripper: Packing {
            cells: 8,
            area_m2: here("stripper_section") * here("stripper_packing") * packing,
            held_kg: holds("stripper_packing"),
            pascal: 0.5e5 * (here("stripper_pressure_least") + here("stripper_pressure_most")),
        },
        sumps_kg: [
            holds("absorber_sump"),
            holds("stripper_sump") + holds("reboiler"),
        ],
        pipes_kg: [
            holds("cold_rich_pipe") + rich,
            holds("hot_rich_pipe") + rich,
            holds("hot_lean_pipes") + lean,
            holds("cold_lean_pipes") + lean + holds("lean_cooler"),
        ],
        exchanger_w_k: EXCHANGER_W_K,
        exchanger_kg_s: 15.6,
        condenser_k: 298.15,
    }
}

/// Gas in mol/s with its CO₂ and water in vol%, solvent with its CO₂ in kg/s, kilowatts in the reboiler.
pub fn given(mol_s: f64, [co2, water]: [f64; 2], rich_kg_s: f64, kilowatt: f64) -> Given {
    Given {
        gas_mol_s: mol_s * (1.0 - (co2 + water) / 100.0),
        co2_mol_s: mol_s * co2 / 100.0,
        gas_k: 273.15 + here("gas_temperature"),
        gas_j_mol_k: 29.3,
        rich_kg_s,
        reboiler_w: 1e3 * kilowatt,
        lean_k: 273.15 + here("lean_temperature"),
    }
}

/// One of the ten settings, and the metres of packing in use.
pub fn case(number: usize) -> (Given, f64) {
    let of = |quantity: &str| plant(&format!("amine-plant/mongstad-case-{number}"), quantity);
    let kelvin = 273.15 + here("standard_temperature");
    let mol_m3 = 1e3 * here("standard_pressure") / 8.314_462_618 / kelvin;
    let gas = given(
        of("gas") * mol_m3 / 3_600.0,
        [of("gas_co2"), of("gas_water")],
        of("rich_solvent"),
        of("reboiler"),
    );
    (gas, of("packing"))
}

/// Runs one of the three tests from its recorded gas, solvent and heat. `tell` gets the plant at rest as minute 0, and then after each step with its minute.
pub fn run(
    test: &str,
    still: f64,
    mut tell: impl FnMut(f64, &Told),
) -> Result<(), AmineModelError> {
    let rows: Vec<[f64; 4]> = INPUTS
        .lines()
        .filter_map(|line| line.strip_prefix(test)?.strip_prefix('\t'))
        .map(|line| {
            let mut cells = line.split('\t').map(|cell| cell.parse().unwrap());
            [(); 4].map(|()| cells.next().unwrap())
        })
        .collect();
    // A record need not begin at minute 0. Before its first minute it stands still.
    let at = |minute: f64| {
        let minute = minute.max(rows[0][0]);
        let i = rows.iter().rposition(|r| r[0] <= minute).unwrap();
        let i = i.min(rows.len() - 2);
        let x = (minute - rows[i][0]) / (rows[i + 1][0] - rows[i][0]);
        [1, 2, 3].map(|j| rows[i][j] + x * (rows[i + 1][j] - rows[i][j]))
    };
    let [co2, water] = CARBON_MOIST;
    let kg_mol = (co2 * 44.01 + water * 18.015 + (100.0 - co2 - water) * 28.77) / 1e5;
    let inlet =
        |[gas, solvent, kilowatt]: [f64; 3]| given(gas / kg_mol, CARBON_MOIST, solvent, kilowatt);
    let calm: Vec<_> = rows.iter().filter(|r| r[0] <= still).collect();
    let start = [1, 2, 3].map(|j| calm.iter().map(|r| r[j]).sum::<f64>() / calm.len() as f64);
    let mut plant = Plant::at_rest(sizes(24.0), &inlet(start))?;
    tell(0.0, &plant.clone().step(&inlet(start), STEP_S)?);
    for quarter in 1..=4 * rows[rows.len() - 1][0] as usize {
        let middle = (quarter as f64 - 0.5) / 4.0;
        tell(
            quarter as f64 / 4.0,
            &plant.step(&inlet(at(middle)), STEP_S)?,
        );
    }
    Ok(())
}
