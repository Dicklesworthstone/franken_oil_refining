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
//! - **The water in the drum** (RC-33.88). A boiler on its own, of the borrowed size, loses its fire, all of it or half. The steam in its tubes collapses and
//!   its water sinks, although as much feed water comes as steam leaves (`forl_thermo_bridge::drum`). That law was made for a boiler at 108 to 132 bar.
//!
//! It prints a row for every ten seconds: the pressure in Pa for the three sizes. Then, for every five seconds, a row that begins with `drum`: the level,
//! what the weight of the water alone would make of it (mm above the start) and the pressure (Pa), without fire and with half of it.
//!
//! numbers: published (tests/fixtures/plant)

#[allow(dead_code)]
#[path = "crude_refinery.rs"]
pub mod site;

use forl_flowsheet::network::boiling::{Boiling, Flows, Vessel};
use forl_flowsheet::network::drum::{Drum, Pool, Sizes, Standing};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::water::Saturation;
use forl_flowsheet::own_gas::{FEED_WATER_K, STEAM_PA};
use site::own_gas::{self, HOUR_S};
use site::refinery::plant::plant;

/// How much of the power station's water and steel each kilogram of steam gets here.
/// numbers: invented
pub const SIZES: [f64; 3] = [0.5, 1.0, 2.0];
/// numbers: solver
pub const STEP_S: f64 = 2.0;
/// The run ends after half an hour.
pub const SECONDS: usize = 1_800;
/// How much of its fire is left to the boiler whose drum is told.
/// numbers: invented
pub const LEFT: [f64; 2] = [0.0, 0.5];
/// The steam under a drum's surface comes and goes within about a second at this pressure, so its steps are shorter.
/// numbers: solver
const DRUM_STEP_S: f64 = 0.25;
pub const DRUM_SECONDS: usize = 300;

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
        let made = steam.made.map(|(_, kilograms)| kilograms / HOUR_S);
        let [cracker, furnace, boilers, sulfur] = made;
        // The sulfur plant's heaters only get colder with their steam. No column stands on them.
        let boil = steam.condensed.iter();
        let boil = boil.filter(|one| !one.0.starts_with("SULFUR/heater"));
        let hottest = boil.map(|one| one.2);
        Self {
            others_kg_s: cracker + furnace + sulfur,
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

/// A boiler that makes so much steam, as large as the power station's for each kilogram of it, in everything that its drum's law asks for.
pub fn borrowed_drum(steam_kg_s: f64) -> Result<Drum, GasError> {
    let printed = |quantity: &str| plant("boiler/oresund", quantity);
    let times = steam_kg_s / printed("steam_at_full_load");
    let sized = |quantity: &str| times * printed(quantity);
    let steel_j_k = |kilograms: f64| kilograms * printed("steel_heat_capacity");
    let [all, risers, drum] = ["steel", "steel_risers", "steel_drum"].map(sized);
    let sizes = Sizes {
        drum_m3: sized("volume_drum"),
        risers_m3: sized("volume_risers"),
        downcomers_m3: sized("volume_downcomers"),
        surface_m2: sized("surface_drum"),
        riser_steel_j_k: steel_j_k(risers),
        drum_steel_j_k: steel_j_k(drum),
        other_steel_j_k: steel_j_k(all - risers - drum),
        round_kg_s2: sized("circulation"),
    };
    let pool = Pool {
        rest_m3: sized("steam_in_the_drum_without_cold"),
        surge: printed("surge_through_the_surface"),
    };
    Drum::new(sizes, pool)
}

/// The boiler every quarter of a second from the moment when only so much of its fire is left. Its valve stands still, and feed water follows the steam.
pub fn sinks(boilers_kg_s: f64, left: f64) -> Result<Vec<Standing>, GasError> {
    let drum = borrowed_drum(boilers_kg_s)?;
    let feed_j_kg = Saturation::at_temperature(FEED_WATER_K)?.liquid_j_kg;
    let (mut now, heat_w) = drum.at_rest(STEAM_PA, boilers_kg_s, feed_j_kg)?;
    let flows = |b: &Boiling| {
        let steam_kg_s = boilers_kg_s * b.water.pressure_pa / STEAM_PA;
        Flows {
            heat_w: left * heat_w,
            feed_kg_s: steam_kg_s,
            feed_j_kg,
            steam_kg_s,
        }
    };
    let mut told = vec![now];
    for _ in 0..(DRUM_SECONDS as f64 / DRUM_STEP_S) as usize {
        now = drum.after(&now, DRUM_STEP_S, flows)?;
        told.push(now);
    }
    Ok(told)
}

/// By how many millimeters the weight of the water alone would have moved the level since the start.
pub fn water_alone_mm(drum: &Drum, first: &Standing, at: &Standing) -> f64 {
    1e3 * (at.held.kg - first.held.kg) / at.now.water.liquid_kg_m3 / drum.sizes().surface_m2
}

/// Pa at the end of each step, from the moment when the fire goes out.
pub fn falls(main: &Main, size: f64, step_s: f64) -> Result<Vec<f64>, GasError> {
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
    for _ in 0..(SECONDS as f64 / step_s) as usize {
        let moved = vessel.after(held, &now, step_s, flows)?;
        (held, now) = (moved.held, moved.end);
        pascal.push(now.water.pressure_pa);
    }
    Ok(pascal)
}

/// Seconds until the pressure has fallen to so much, straight between two steps. None if it does not within the run.
pub fn seconds_until(pascal: &[f64], limit: f64, step_s: f64) -> Option<f64> {
    let step = pascal.windows(2).position(|two| two[1] <= limit)?;
    let [before, after] = [pascal[step], pascal[step + 1]];
    Some(step_s * (step as f64 + (before - limit) / (before - after)))
}

fn main() {
    let main = Main::of_the_usual_hour();
    let needs = Saturation::at_temperature(main.reboiler_k).expect("water boils there");
    println!("# steam of the boilers\t{:?}\tkg/s", main.boilers_kg_s);
    println!("# steam of the others\t{:?}\tkg/s", main.others_kg_s);
    println!("# hottest reboiler\t{:?}\tK", main.reboiler_k);
    println!("# it needs more than\t{:?}\tPa", needs.pressure_pa);
    let runs = SIZES.map(|size| falls(&main, size, STEP_S).expect("the boilers boil"));
    for (size, pascal) in SIZES.iter().zip(&runs) {
        let told = |limit: f64| seconds_until(pascal, limit, STEP_S);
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
    let drum = borrowed_drum(main.boilers_kg_s).expect("a drum of that size");
    let [out, halved] = LEFT.map(|left| sinks(main.boilers_kg_s, left).expect("the water sinks"));
    println!(
        "# drum\tsecond\tlevel_out\twater_out\tpressure_out\tlevel_half\twater_half\tpressure_half"
    );
    for i in (0..out.len()).step_by((5.0 / DRUM_STEP_S) as usize) {
        print!("drum\t{}", i as f64 * DRUM_STEP_S);
        for run in [&out, &halved] {
            let at = &run[i];
            let (level, water) = (1e3 * at.level_m, water_alone_mm(&drum, &run[0], at));
            print!("\t{level}\t{water}\t{}", at.now.water.pressure_pa);
        }
        println!();
    }
}
