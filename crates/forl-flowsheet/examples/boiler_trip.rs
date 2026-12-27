//! The boilers of the refinery of `crude_refinery.rs` lose their fire in its usual hour: how the pressure of the steam main falls, second by second (RC-33.86).
//!
//!     cargo run --locked --release -p forl-flowsheet --example boiler_trip
//!
//! - **Who makes the steam.** The cracker's flue gas and the hydrogen plant's furnace go on as before. The boilers' fire is out from one second to the next.
//! - **Who takes it.** Every valve stays as it is, so the steam that the refinery takes goes with the pressure. A real refinery would shed users to save the rest.
//! - **What holds the pressure up** is the heat in the boiling water and in the steel of everything that makes steam. When the pressure falls, water boils
//!   without fire (`forl_thermo_bridge::boiling`).
//! - **Feed water** follows the steam, so that the weight in the boilers stays the same.
//! - **The sizes are borrowed.** Nobody printed how much water and steel this refinery's boilers hold. They get those of a power station's boiler, for each
//!   kilogram of steam that it makes at full load, and also half and double of it.
//!
//! It prints a row for every ten seconds: the pressure in Pa for the three sizes.
//!
//! numbers: published (tests/fixtures/plant)

#[allow(dead_code)]
#[path = "crude_refinery.rs"]
pub mod site;

use forl_flowsheet::network::boiling::{Boiling, Flows, Vessel};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::water::Saturation;
use forl_flowsheet::own_gas::{FEED_WATER_K, STEAM_PA};
use site::own_gas::{self, HOUR_S};
use site::refinery::plant::plant;

/// How much of the power station's water and steel each kilogram of steam gets here.
/// numbers: invented
pub const SIZES: [f64; 3] = [0.5, 1.0, 2.0];
/// numbers: solver
const STEP_S: f64 = 2.0;
/// The run ends after half an hour.
pub const SECONDS: usize = 1_800;

/// The steam of the usual hour, kg/s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Main {
    /// By what still makes steam when the boilers' fire is out.
    pub others_kg_s: f64,
    pub boilers_kg_s: f64,
    /// The hottest reboiler on this main needs steam that condenses above this, K.
    pub reboiler_k: f64,
}

impl Main {
    pub fn of_the_usual_hour() -> Self {
        let basis = site::basis();
        let whole = site::run(&basis).expect("the refinery settles");
        let dry = site::parted(&basis, &whole);
        let steam = own_gas::run(&basis, &whole, &dry).expect("it burns").steam;
        let [cracker, furnace, boilers] = steam.made.map(|(_, kilograms)| kilograms / HOUR_S);
        let hottest = steam.condensed.iter().map(|one| one.2);
        Self {
            others_kg_s: cracker + furnace,
            boilers_kg_s: boilers,
            reboiler_k: hottest.fold(0.0, f64::max),
        }
    }

    pub fn all_kg_s(&self) -> f64 {
        self.others_kg_s + self.boilers_kg_s
    }
}

/// The boiling part of a boiler that makes so much steam at full load, as large as the power station's: the vessel, and the water in it, kg.
pub fn borrowed(steam_kg_s: f64, size: f64) -> Result<(Vessel, f64), GasError> {
    let printed = |quantity: &str| plant("boiler/oresund", quantity);
    let times = size * steam_kg_s / printed("steam_at_full_load");
    let volume_m3: f64 = ["drum", "risers", "downcomers"]
        .map(|part| printed(&format!("volume_{part}")))
        .iter()
        .sum();
    let steel_j_k = printed("steel") * printed("steel_heat_capacity");
    let vessel = Vessel::new(times * volume_m3, times * steel_j_k)?;
    Ok((vessel, times * printed("water")))
}

/// Pa at the end of each step of two seconds, from the moment when the fire goes out.
pub fn falls(main: &Main, size: f64) -> Result<Vec<f64>, GasError> {
    let kg_s = main.all_kg_s();
    let (vessel, water_kg) = borrowed(kg_s, size)?;
    let (mut held, mut now) = vessel.filled(STEAM_PA, water_kg)?;
    let feed_j_kg = Saturation::at_temperature(FEED_WATER_K)?.liquid_j_kg;
    // What evaporates the water of those that go on. The superheaters are not a part of the vessel.
    let heat_w = main.others_kg_s * (now.water.vapor_j_kg - feed_j_kg);
    let flows = |b: &Boiling| {
        let steam_kg_s = kg_s * b.water.pressure_pa / STEAM_PA;
        Flows {
            heat_w,
            feed_kg_s: steam_kg_s,
            feed_j_kg,
            steam_kg_s,
        }
    };
    let mut pascal = vec![STEAM_PA];
    for _ in 0..(SECONDS as f64 / STEP_S) as usize {
        let moved = vessel.after(held, &now, STEP_S, flows)?;
        (held, now) = (moved.held, moved.end);
        pascal.push(now.water.pressure_pa);
    }
    Ok(pascal)
}

/// Seconds until the pressure has fallen to so much, straight between two steps. None if it does not within the run.
pub fn seconds_until(pascal: &[f64], limit: f64) -> Option<f64> {
    let step = pascal.windows(2).position(|two| two[1] <= limit)?;
    let [before, after] = [pascal[step], pascal[step + 1]];
    Some(STEP_S * (step as f64 + (before - limit) / (before - after)))
}

fn main() {
    let main = Main::of_the_usual_hour();
    let needs = Saturation::at_temperature(main.reboiler_k).expect("water boils there");
    println!("# steam of the boilers\t{:?}\tkg/s", main.boilers_kg_s);
    println!("# steam of the others\t{:?}\tkg/s", main.others_kg_s);
    println!("# hottest reboiler\t{:?}\tK", main.reboiler_k);
    println!("# it needs more than\t{:?}\tPa", needs.pressure_pa);
    let runs = SIZES.map(|size| falls(&main, size).expect("the boilers boil"));
    for (size, pascal) in SIZES.iter().zip(&runs) {
        let told = |limit: f64| seconds_until(pascal, limit);
        println!(
            "# {size} times the borrowed size: a tenth lost\t{:?}\ttoo cold for that reboiler\t{:?}\thalf lost\t{:?}\ts",
            told(0.9 * STEAM_PA),
            told(needs.pressure_pa),
            told(0.5 * STEAM_PA),
        );
    }
    println!("second\thalf_size\tborrowed_size\tdouble_size");
    let every = (10.0 / STEP_S) as usize;
    for i in (0..runs[0].len()).step_by(every) {
        let [half, one, double] = [0, 1, 2].map(|run: usize| runs[run][i]);
        println!("{}\t{half}\t{one}\t{double}", i as f64 * STEP_S);
    }
}
