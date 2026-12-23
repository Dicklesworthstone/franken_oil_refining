//! What does a boiler behind a gas turbine give on a cold, a mild and a hot day? (RC-33.41)
//!
//!     cargo run --locked -p forl-flowsheet --example turbine_with_boiler
//!
//! The turbine is the one in Turkey whose two numbers were fitted to its hours. The boiler is invented: steam as at the refinery of Trecate, a pinch of 15 K,
//! and no steam for the burner. It only shows how the two units work together. No plant has this pair.
//!
//! numbers: invented

use forl_flowsheet::exhaust_boiler::{
    ExhaustBoiler, GENERATOR, LOST_BY_BOTH, LOST_BY_TURBINE, Stream, Water,
};
use forl_flowsheet::gas_turbine::{GasTurbine, TURKEY, TurbineInlet};
use forl_flowsheet::network::expansion::{HotGas, METHANE_KG};
use forl_flowsheet::network::gas::GasData;
use std::error::Error;

const ZERO_C: f64 = 273.15;

fn main() -> Result<(), Box<dyn Error>> {
    let data = GasData::gri30()?;
    let gas = HotGas::new(&data)?;
    let turbine = GasTurbine {
        gas,
        machine: TURKEY,
    };
    let boiler = ExhaustBoiler { gas, pinch_k: 15.0 };
    // Joules of lower heat in a kilogram of methane.
    let lower = 1.0 / (gas.burned(1.0)?[3] * METHANE_KG);
    println!("air   fuel   electricity   exhaust   steam   chimney   electricity and steam");
    println!(" °C     MW            MW        °C     t/h        °C   share of the fuel's heat");
    for air_c in [0.0, 15.0, 30.0] {
        let hot = turbine.run(&TurbineInlet {
            air_k: air_c + ZERO_C,
            water: 0.0,
            air_pa: 100_900.0,
            discharge_pa: 1_300_000.0,
            fired_k: 1_360.0,
            exhaust_pa: 103_800.0,
        })?;
        let fuel_w = hot.methane_kg_s * lower;
        let water = Water {
            feed_k: 125.3 + ZERO_C,
            drum_pa: 4_041_325.0,
            steam_pa: 4_041_325.0,
            steam_k: 399.9 + ZERO_C,
            blowdown_kg_s: 0.1,
            lost_w: (LOST_BY_BOTH - LOST_BY_TURBINE) * fuel_w,
        };
        let from = Stream {
            mol_s: hot.exhaust,
            kelvin: hot.exhaust_k,
        };
        let out = boiler.run(&from, &water)?;
        let electricity = GENERATOR * hot.power_w;
        println!(
            "{air_c:3.0}  {:5.1}  {:12.1}  {:8.1}  {:6.1}  {:8.1}   {:.1} % and {:.1} %",
            fuel_w / 1e6,
            electricity / 1e6,
            hot.exhaust_k - ZERO_C,
            out.steam_kg_s * 3.6,
            out.chimney_k - ZERO_C,
            100.0 * electricity / fuel_w,
            100.0 * out.heat_w / fuel_w,
        );
    }
    Ok(())
}
