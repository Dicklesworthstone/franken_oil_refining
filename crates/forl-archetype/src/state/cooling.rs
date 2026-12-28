//! The cooling tower in the rows of `crude_state.rs` (RC-33.78).
//!
//! - **`COOLING/GASPLANT`** and its like say with `cooled` how much heat of that unit the water takes. `COOLING/oils` has both towers, the coker and the
//!   cracker together, because hot oil runs between them. `COOLING/TURBINE` is the condenser behind the turbine. `COOLING/MACHINES` and `COOLING/PUMPS` are
//!   work that machines for gas and pumps gave to what they move, less what does not come to this water (RC-33.89). `COOLING cooled` is the sum.
//! - **`COOLING/warm-water`** comes to the tower and `COOLING/cold-water` falls out of its fill. What is missing between them went away as
//!   `COOLING/evaporated` and `COOLING/drift`. `COOLING/make-up` replaces it and also `COOLING/blowdown`, which keeps the salt down.
//! - **`COOLING/air`** is the weather at Detroit's airport on 4 February 2019, in the same hour of UTC. Its `mass_flow` is that of dry air.
//!   `COOLING/moist-air` leaves the tower. `water_share` is all water in it for a kilogram of dry air, and `mist_share` the part that is mist.
//!   `heat_taken` is what the water lost by the tower's own record of water's heat. It is more than `cooled` by the heat above
//!   freezing that the make-up brings, and a little more or less because `cooled` goes by another record.
//! - **`COOLING/fans`** all turn at one speed, a share of the full one. `cells` counts pilot towers of Almería, not the cells that somebody would build.
//! - **`TURBINE power_after_fans`** is what the turbine leaves after machines, pumps and these fans. Below zero the refinery has to buy electricity.

use super::rows::{Origin, Rows};
use super::site::cooling::{CELLS, Cooled, TAKEN};
use super::site::pumps::tower_k;

const TOWER: Origin<'static> = (Some(2), "model:forl_flowsheet::cooling_tower");
const TAKES: Origin<'static> = (Some(1), "model:forl_flowsheet::cooling_tower");
const TURNED: Origin<'static> = (Some(1), "model:forl_flowsheet::fans");
const LEFT: Origin<'static> = (Some(1), "model:forl_flowsheet::steam_turbine");

/// `left_w`: what the turbine gives beyond the machines for gas and the pumps.
pub fn write(rows: &mut Rows<'_>, cooled: &Cooled, left_w: f64) {
    for (name, watt) in TAKEN.into_iter().zip(cooled.heats_w) {
        rows.row(&format!("COOLING/{name}"), "cooled", watt, "W", TAKES);
    }
    rows.row("COOLING", "cooled", cooled.heat_w(), "W", TAKES);

    let [cold_k, warm_k] = tower_k();
    let (weather, cell) = (cooled.weather, &cooled.cell);
    let falls = cooled.water_kg_s - cooled.evaporated_kg_s - cooled.drift_kg_s;
    let warm: Origin<'static> = (None, "figure:pumps/netl-b1a/hot_water");
    let cold: Origin<'static> = (None, "figure:pumps/netl-b1a/cold_water");
    let air: Origin<'static> = (None, "table:refinery_weather.tsv/air");
    let pressure: Origin<'static> = (None, "table:refinery_weather.tsv/air_pressure");
    let dew: Origin<'static> = (None, "table:refinery_weather.tsv/dew_point");
    for (place, quantity, value, unit, origin) in [
        ("warm-water", "mass_flow", cooled.water_kg_s, "kg/s", TAKES),
        ("warm-water", "temperature", warm_k, "K", warm),
        ("cold-water", "mass_flow", falls, "kg/s", TAKES),
        ("cold-water", "temperature", cold_k, "K", cold),
        ("air", "mass_flow", cooled.dry_air_kg_s, "kg/s", TAKES),
        ("air", "temperature", weather.kelvin, "K", air),
        ("air", "dew_point", weather.dew_k, "K", dew),
        ("air", "wet_bulb", cell.wet_bulb_k, "K", TOWER),
        ("air", "pressure", weather.pascal, "Pa", pressure),
        ("air", "water_share", cooled.humidity, "kg/kg", TOWER),
        ("moist-air", "temperature", cell.air_k, "K", TOWER),
        ("moist-air", "water_share", cell.water, "kg/kg", TOWER),
        ("moist-air", "mist_share", cell.mist, "kg/kg", TOWER),
        ("moist-air", "heat_taken", cooled.taken_w, "W", TAKES),
        (
            "evaporated",
            "mass_flow",
            cooled.evaporated_kg_s,
            "kg/s",
            TAKES,
        ),
        ("drift", "mass_flow", cooled.drift_kg_s, "kg/s", TAKES),
        ("blowdown", "mass_flow", cooled.blowdown_kg_s, "kg/s", TAKES),
        ("make-up", "mass_flow", cooled.make_up_kg_s(), "kg/s", TAKES),
        ("fans", "cells", CELLS, "1", TAKES),
        ("fans", "speed_share", cooled.speed, "1", TAKES),
        ("fans", "power", cooled.fans_w, "W", TURNED),
    ] {
        rows.row(&format!("COOLING/{place}"), quantity, value, unit, origin);
    }
    let left = left_w - cooled.fans_w;
    rows.row("TURBINE", "power_after_fans", left, "W", LEFT);
}
