//! A crude tower of 15,300 t/day tray by tray, one JSON object a line: what its plant measured, what the tower gives and what one
//! would guess without a tower.
//!
//! Nothing is set on the plant. `rc_33_crude_tower.sh` runs it twice and lets a second solver repeat it.
//!
//! - `score`: root mean square misses in K of the twelve temperatures and the five 95% points, for the tower and for the guess, and
//!   for the tower with everything varied that the print leaves open
//! - `quantity`: one of the seventeen measured numbers
//! - `stage`: one stage, from the condenser down, then the strippers'
//!
//! numbers: published (tests/fixtures/plant, by way of tests/crude/mod.rs; the variations are invented)
#[path = "../tests/crude/mod.rs"]
mod crude;
#[path = "../tests/plant/mod.rs"]
mod plant;

use crude::{CUT_K, stripping};
use forl_unitops::crude::CrudeError;
use forl_unitops::crude::tower::Tower;

/// A change to the printed tower.
type Change = fn(&mut Tower);

fn main() -> Result<(), CrudeError> {
    let measured = crude::measured();
    let cuts = crude::crude(CUT_K);
    let tower = crude::tower(stripping());
    let found = tower.fractionate(&cuts)?;
    let (computed, guess) = (crude::computed(&cuts, &found), crude::guess(&tower));
    let score = |name: &str, by: &str, numbers: &[f64]| {
        let [warm, points] = crude::misses(numbers, &measured);
        println!(
            "{{\"score\":\"{name}\",\"by\":\"{by}\",\"temperatures_k\":{warm},\"points_k\":{points}}}"
        );
    };
    score("as printed", "tower", &computed);
    score("as printed", "guess", &guess);
    for (i, (name, plant)) in measured.iter().enumerate() {
        println!(
            "{{\"quantity\":\"{name}\",\"unit\":\"degC\",\"measured\":{plant},\"computed\":{},\"guess\":{}}}",
            computed[i], guess[i]
        );
    }
    let kg = |of: &[f64]| of.iter().sum::<f64>();
    for (name, value) in [
        ("residue", kg(&found.residue.cuts)),
        ("gas", kg(&found.gas)),
        ("reflux", found.reflux_kg_h),
        ("flashed", found.flashed_kg_h),
    ] {
        println!("{{\"flow\":\"{name}\",\"kg_h\":{value}}}");
    }
    println!("{{\"condenser_j_h\":{}}}", found.condenser_j_h);
    for (i, s) in found.stages.iter().enumerate() {
        println!(
            "{{\"stage\":{i},\"kelvin\":{},\"liquid_kg_h\":{},\"vapor_kg_h\":{},\"steam_kg_h\":{}}}",
            s.kelvin,
            kg(&s.liquid),
            kg(&s.vapor),
            s.steam_kg_h
        );
    }

    let changes: [(&str, Change); 7] = [
        ("efficiency 0.7", |t| t.efficiency = 0.7),
        ("efficiency 0.5", |t| t.efficiency = 0.5),
        ("diesel steam 0.8 t/h", |t| t.sides[2].steam_kg_h = 800.0),
        ("light diesel steam 0.1 t/h", |t| {
            t.sides[1].steam_kg_h = 100.0;
        }),
        ("pressures absolute", |t| {
            t.top_pa -= 101_325.0;
            t.bottom_pa -= 101_325.0;
        }),
        ("pumparounds +10%", |t| {
            t.pumparounds.iter_mut().for_each(|p| p.heat_j_h *= 1.1);
        }),
        ("pumparounds -10%", |t| {
            t.pumparounds.iter_mut().for_each(|p| p.heat_j_h *= 0.9);
        }),
    ];
    for (name, change) in changes {
        let mut other = tower.clone();
        change(&mut other);
        let found = other.fractionate(&cuts)?;
        score(name, "tower", &crude::computed(&cuts, &found));
    }
    for width in [30.0, 7.5] {
        let other = crude::crude(width);
        let found = tower.fractionate(&other)?;
        let name = format!("cuts of {width} K");
        score(&name, "tower", &crude::computed(&other, &found));
    }
    let mut curve = crude::curve();
    curve.splice(1..1, crude::MERGED_DOTS);
    let other = crude::crude_of(&curve, CUT_K);
    let found = tower.fractionate(&other)?;
    score(
        "the chart's merged dots",
        "tower",
        &crude::computed(&other, &found),
    );
    Ok(())
}
