//! What does more reflux buy in a column that parts butanes from pentanes? (RC-33.42)
//!
//!     cargo run --locked -p forl-flowsheet --example light_column
//!
//! The feed has the substances of a debutanizer in round numbers, and the column is invented. Every tray is calculated with FrankenSim's equation of state.
//! The plants that the model was held against are in `docs/twin.md`.
//!
//! numbers: invented

use forl_flowsheet::light_column::{Condenser, Efficiency, Load, Trays, run};
use forl_flowsheet::network::hydrocarbons::Hydrocarbons;
use std::error::Error;

const ZERO_C: f64 = 273.15;

fn main() -> Result<(), Box<dyn Error>> {
    println!("lane=synthetic gate_eligible=false");
    let names = [
        "propane",
        "isobutane",
        "n-butane",
        "isopentane",
        "n-pentane",
        "n-hexane",
        "n-heptane",
    ];
    let oils = Hydrocarbons::new(&names)?;
    let trays = Trays {
        count: 30,
        feed: 15,
        top_pa: 500_000.0,
        bottom_pa: 520_000.0,
        condenser_pa: None,
    };
    println!(
        "reflux   overhead   bottoms   reboiler   pentanes above   butanes below   a tray's efficiency"
    );
    println!("  kg/s         °C        °C         MW            mol %           mol %");
    for reflux_kg_s in [6.0, 10.0, 14.0, 18.0] {
        let load = Load {
            feed_kg_s: 20.0,
            feed_shares: &[2.0, 15.0, 45.0, 10.0, 12.0, 10.0, 6.0],
            feed_k: 110.0 + ZERO_C,
            feed_pa: Some(1_500_000.0),
            distillate_kg_s: 11.0,
            reflux_kg_s,
            condenser: Condenser::At(40.0 + ZERO_C),
        };
        let column = run(&oils, &trays, &load, Efficiency::OConnell)?;
        let share = |moles: &[f64], of: [usize; 2]| {
            100.0 * (moles[of[0]] + moles[of[1]]) / moles.iter().sum::<f64>()
        };
        println!(
            "{reflux_kg_s:6.0}  {:9.1} {:9.1}  {:9.2}  {:15.3} {:15.3}  {:16.3}",
            column.kelvin[0] - ZERO_C,
            column.kelvin[trays.count] - ZERO_C,
            column.reboiler_w / 1e6,
            share(&column.distillate_mol_s, [3, 4]),
            share(&column.bottoms_mol_s, [1, 2]),
            column.part,
        );
    }
    Ok(())
}
