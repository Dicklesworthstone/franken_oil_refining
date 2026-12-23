//! How much fuel a refinery's crude heater burned on two days of 1981, and how much the law foretells, one JSON object a line.
//!
//! `rc_33_crude_heater.sh` runs it twice and lets a second calculation repeat it. Heats are in J/h, shares of a gas in percent.
//!
//! - `measured`: gas by its meter, oil by the carbon in the stack
//! - `foretold`: what the crude takes up, divided by the efficiency that follows from fuel, oxygen and stack temperature
//! - `habit` and `nameplate`: the two rivals, 80% and the heater's design in proportion to the crude
//! - `foretold_…` and `measured_…`: one thing changed that nobody measured, or that can be read in two ways
//!
//! numbers: published (tests/fixtures/plant, by way of tests/crude_heater/mod.rs; the walls' 2% are invented)
#[path = "../tests/crude_heater/mod.rs"]
mod crude_heater;
#[path = "../tests/plant/mod.rs"]
mod plant;

use crude_heater::{DAYS, Day};
use forl_thermo_bridge::gas::GasData;
use forl_unitops::heater::flue::FlueError;

fn main() -> Result<(), FlueError> {
    let data = GasData::gri30()?;
    for number in DAYS {
        let day = Day::new(number, false);
        for (quantity, value) in day.rows(&data)? {
            let plant = match quantity.as_str() {
                "co2" => day.of("carbon_dioxide_dry"),
                "water" => 100.0 * day.of("stack_water"),
                _ => {
                    println!("{{\"day\":{number},\"quantity\":\"{quantity}\",\"value\":{value}}}");
                    continue;
                }
            };
            println!(
                "{{\"day\":{number},\"quantity\":\"{quantity}\",\"value\":{value},\"plant\":{plant}}}"
            );
        }
    }
    Ok(())
}
