//! A refinery's vacuum tower before and after its rebuild, one JSON object a line: what the plant got, what an equilibrium flash
//! foretells, and what goes on in the tower above it.
//!
//! Nothing is set on the plant. `rc_33_vacuum_tower.sh` runs it twice and lets a second solver repeat it.
//!
//! - `part` 1: gas oil in vol% of the crude after the rebuild, with two rivals. `part` 2: the temperature of the flash zone before it that
//!   the plant's yield needs, which has to lie between two limits. `rule` says whether a line follows the rule written down
//!   beforehand or a choice made after its result was seen
//! - `part` 4: draw temperatures, heat and overflash with the plant's yields, reported and not judged
//! - `stage`: one stage of a tower, from the cold top to the flash zone
//!
//! numbers: published (tests/fixtures/plant, by way of tests/vacuum/mod.rs; stages, top temperature and the heavy pumparound's share are invented)
#[path = "../tests/plant/mod.rs"]
mod plant;
#[path = "../tests/vacuum/mod.rs"]
mod vacuum;

use forl_unitops::crude::CrudeError;
use forl_unitops::crude::tower::Tower;
use plant::plant;
use vacuum::{AFTER, BEFORE, Choice, Feed, RULE, SPREAD, fahrenheit, gas_oil};

/// A change to the tower as assumed.
type Change = fn(&mut Tower);

fn main() -> Result<(), CrudeError> {
    let feed_k = vacuum::kelvin(plant(AFTER, "flash_zone_temperature"));
    let choices = [
        ("rule", true, RULE),
        (
            "rule, Watson's factor 11.8",
            true,
            Choice {
                watson: 11.8,
                ..RULE
            },
        ),
        (
            "rule, Watson's factor 12.2",
            true,
            Choice {
                watson: 12.2,
                ..RULE
            },
        ),
        (
            "rule, narrower light end",
            true,
            Choice {
                narrow: true,
                ..RULE
            },
        ),
        ("spread", false, SPREAD),
        (
            "watson-12.2",
            false,
            Choice {
                watson: 12.2,
                ..SPREAD
            },
        ),
        (
            "narrow",
            false,
            Choice {
                narrow: true,
                ..SPREAD
            },
        ),
    ];
    for (name, rule, choice) in choices {
        let feed = Feed::new(choice);
        let [boiling_k, pure] = feed.without_a_mixture();
        println!(
            "{{\"part\":1,\"case\":\"{name}\",\"rule\":{rule},\"quantity\":\"gas_oil_after\",\"unit\":\"vol% crude\",\"measured\":{},\"foretold\":{},\"rival\":{{\"as_before\":{},\"without_a_mixture\":{pure}}},\"boiling_k\":{boiling_k}}}",
            gas_oil(AFTER),
            feed.goes_up(AFTER, feed_k)?,
            gas_oil(BEFORE),
        );
        let warm = feed.warm_enough(BEFORE, gas_oil(BEFORE))?;
        println!(
            "{{\"part\":2,\"case\":\"{name}\",\"rule\":{rule},\"quantity\":\"kelvin_before\",\"unit\":\"K\",\"measured\":null,\"foretold\":{warm},\"rival\":null,\"degf\":{}}}",
            fahrenheit(warm)
        );
    }

    let feed = Feed::new(SPREAD);
    let kg = |of: &[f64]| of.iter().sum::<f64>();
    let changes: [(&str, Change); 5] = [
        ("after", |_| {}),
        ("heavy pumparound -15%", |t| {
            t.pumparounds[0].heat_j_h *= 0.85;
        }),
        ("heavy pumparound +10%", |t| {
            t.pumparounds[0].heat_j_h *= 1.1;
        }),
        ("top 20 K warmer", |t| t.condenser_k += 20.0),
        ("little-steam", |t| {
            t.feed_steam_kg_h *= 0.2;
            t.condenser_k += 20.0;
            t.pumparounds[0].cooling_k = 90.0;
        }),
    ];
    for (name, change) in changes {
        let mut tower = feed.tower(1.0);
        change(&mut tower);
        let found = tower.fractionate(&feed.cuts)?;
        let r = vacuum::report(&feed.cuts, &tower, &found);
        println!(
            "{{\"part\":4,\"case\":\"{name}\",\"light_degf\":{},\"heavy_degf\":{},\"overflash_wt_percent_of_feed\":{},\"light_btu_lb\":{},\"heavy_btu_lb\":{},\"light_95_degf\":{},\"heavy_5_degf\":{},\"top_heat\":{}}}",
            r.light_f,
            r.heavy_f,
            r.overflash,
            r.light_heat,
            r.heavy_heat,
            r.light_95_f,
            r.heavy_5_f,
            found.condenser_j_h
        );
        if name.contains(' ') {
            continue;
        }
        for (i, s) in found.stages.iter().enumerate() {
            println!(
                "{{\"case\":\"{name}\",\"stage\":{i},\"kelvin\":{},\"liquid_kg_h\":{},\"vapor_kg_h\":{}}}",
                s.kelvin,
                kg(&s.liquid),
                kg(&s.vapor)
            );
        }
    }
    Ok(())
}
