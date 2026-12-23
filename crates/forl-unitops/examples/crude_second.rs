//! The crude tower at a second refinery, Salahaldin 1 at Baiji, one JSON object a line: what its plant measured, what the tower gives, and what
//! a guess and a copy of the first refinery's tower would say.
//!
//! Nothing is set on the plant. `rc_33_crude_second.sh` runs it twice and lets a second solver repeat it.
//!
//! - `tray`: one of the four trays whose temperatures the control room shows, °C
//! - `verdict`: root mean square miss over the four trays, K, of the tower, its rivals and the authors' simulation, and of the tower with each
//!   thing varied that the print leaves open
//! - `flow`: what the printed volumes come to, kg/h, and the heat of condenser and pumparounds, J/h
//! - `stage`: one stage, from the condenser down, then the gas oil's stripper
//!
//! numbers: published (tests/fixtures/plant, by way of tests/crude_second/mod.rs; the variations are invented)
#[path = "../tests/crude_second/mod.rs"]
mod crude_second;
#[path = "../tests/plant/mod.rs"]
mod plant;

use crude_second::{TRAYS, as_printed, miss, read, run, total, variants};
use forl_unitops::crude::CrudeError;

/// numbers: solver
const CLOSE: f64 = 1e-9;

fn main() -> Result<(), CrudeError> {
    let (_, tower, found) = run(&as_printed(), CLOSE)?;
    let [plant, ours, guess, copy, authors] = [
        crude_second::measured(),
        read(&found),
        crude_second::guess(),
        crude_second::copy(),
        crude_second::authors(),
    ];
    for (i, tray) in TRAYS.iter().enumerate() {
        println!(
            "{{\"case\":\"as_printed\",\"tray\":{tray},\"plant\":{},\"tower\":{},\"guess\":{},\"copy\":{},\"authors\":{}}}",
            plant[i], ours[i], guess[i], copy[i], authors[i]
        );
    }
    let verdict = |case: &str, by: &str, celsius: [f64; 4]| {
        println!(
            "{{\"verdict\":\"{case}\",\"by\":\"{by}\",\"miss_k\":{},\"celsius\":{celsius:?}}}",
            miss(celsius)
        );
    };
    verdict("as_printed", "tower", ours);
    verdict("as_printed", "guess", guess);
    verdict("as_printed", "copy", copy);
    verdict("as_printed", "authors", authors);
    for (case, setup) in variants() {
        verdict(case, "tower", read(&run(&setup, CLOSE)?.2));
    }
    for (name, value) in [
        ("light_kg_h", tower.distillate_kg_h),
        ("kerosene_kg_h", tower.sides[0].product_kg_h),
        ("gas_oil_kg_h", tower.sides[1].product_kg_h),
        ("residue_kg_h", total(&found.residue.cuts)),
        ("flashed_kg_h", found.flashed_kg_h),
        ("top_pumparound_j_h", tower.pumparounds[0].heat_j_h),
        ("middle_pumparound_j_h", tower.pumparounds[1].heat_j_h),
        ("condenser_j_h", found.condenser_j_h),
    ] {
        println!("{{\"flow\":\"{name}\",\"value\":{value}}}");
    }
    for (i, s) in found.stages.iter().enumerate() {
        println!(
            "{{\"stage\":{i},\"kelvin\":{},\"liquid_kg_h\":{},\"vapor_kg_h\":{},\"steam_kg_h\":{}}}",
            s.kelvin,
            total(&s.liquid),
            total(&s.vapor),
            s.steam_kg_h
        );
    }
    Ok(())
}
