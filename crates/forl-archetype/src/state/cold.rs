//! The loop of propane in the rows of `crude_state.rs` (RC-33.83).
//!
//! - **`COLD/before`** is the propane between the cold places and the machine, `COLD/compressed` behind the machine, `COLD/condensed` behind the condenser and
//!   `COLD/valve` behind the valve. All of `COLD/propane mass_flow` passes each. `dryness` is the part of it that is vapor. `specific_enthalpy` counts from the
//!   ideal gas at 25 °C, so that of a liquid is negative.
//! - **`COLD/STABILIZER cooled`** is what propane takes of that column's head, below `temperature_before`. Water takes the rest: `COOLING/STABILIZER`.
//!   `COLD/RECONTACT2 cooled` is all heat of the second drum. `COLD cooled` is their sum, and `COOLING/COLD cooled` what the loop's condenser gives to the water.
//! - **`COLD/machine`** has its motor in it: `power` is electricity, and all of it ends in the propane.
//! - **`TURBINE power_after_cold`** is what the turbine leaves after machines, pumps, fans and this loop. Below zero the refinery has to buy electricity.

use super::rows::{Origin, Rows};
use super::site::cold::{APPROACH_K, Cold};

const CHILLED: Origin<'static> = (Some(1), "model:forl_flowsheet::chiller");
const LEFT: Origin<'static> = (Some(1), "model:forl_flowsheet::steam_turbine");
const APART: Origin<'static> = (
    Some(0),
    "invented:propane boils so much below the colder of the two places",
);

/// `left_w`: what the turbine gives beyond the machines for gas, the pumps and the fans.
pub fn write(rows: &mut Rows<'_>, cold: &Cold, left_w: f64) {
    rows.row("COLD/propane", "mass_flow", cold.kg_s, "kg/s", CHILLED);
    let places = ["before", "compressed", "condensed", "valve"];
    for (name, corner) in places.into_iter().zip(&cold.corners) {
        let place = format!("COLD/{name}");
        for (quantity, value, unit) in [
            ("temperature", corner.kelvin, "K"),
            ("pressure", corner.pascal, "Pa"),
            ("density", corner.kg_m3, "kg/m3"),
            ("specific_enthalpy", corner.j_kg, "J/kg"),
            ("dryness", corner.vapor, "kg/kg"),
        ] {
            rows.row(&place, quantity, value, unit, CHILLED);
        }
    }
    let [_, head_w] = cold.head_w;
    for (place, quantity, value, unit, origin) in [
        ("COLD/STABILIZER", "cooled", head_w, "W", CHILLED),
        (
            "COLD/STABILIZER",
            "temperature_before",
            cold.water_k,
            "K",
            CHILLED,
        ),
        ("COLD/RECONTACT2", "cooled", cold.drum_w, "W", CHILLED),
        ("COLD", "cooled", cold.taken_w(), "W", CHILLED),
        ("COLD", "temperature_apart", APPROACH_K, "K", APART),
        ("COLD/machine", "efficiency", cold.efficiency, "1", CHILLED),
        ("COLD/machine", "power", cold.watt, "W", CHILLED),
    ] {
        rows.row(place, quantity, value, unit, origin);
    }
    let left = left_w - cold.watt;
    rows.row("TURBINE", "power_after_cold", left, "W", LEFT);
}
