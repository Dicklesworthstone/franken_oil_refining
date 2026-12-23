//! RC-33.15: `examples/crude_tower_state.rs`, the file that a 3D scene draws the crude tower from.
//!
//! `scripts/plant/check_state.py` reads the whole day without FORL and works out every balance again. This test holds what the file promises
//! its reader: its first hour is the tower that `plant_crude_tower.rs` judges, an hour does not depend on the others, and it has no size.
//! Two things in it are new and are compared here: the density of the hot liquid, and how much moves between the trays.

#[allow(dead_code)]
#[path = "../examples/crude_tower_state.rs"]
mod crude_tower_state;

use crude_tower_state::crude::{self, CUT_K, SIDES, stripping};
use crude_tower_state::plant::plant;
use crude_tower_state::{COLUMNS, HOURS, diesel_share, state};
use forl_unitops::crude::cuts::{WATER_KG_M3, hot_density};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

const SIMULATED: &str = "crude-column/radu-simulated";

/// The first and the last hour of the day.
fn two_hours() -> &'static str {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| state(&[0, HOURS - 1]).expect("two hours"))
}

fn rows(text: &str) -> Vec<[&str; 7]> {
    let below = text.split_once(COLUMNS).unwrap().1.trim();
    below
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>().try_into().unwrap())
        .collect()
}

/// The numbers of the first hour.
fn first_hour() -> BTreeMap<(&'static str, &'static str), f64> {
    rows(two_hours())
        .into_iter()
        .filter(|row| row[0] == "0" && !row[3].is_empty())
        .map(|row| ((row[1], row[2]), row[3].parse().unwrap()))
        .collect()
}

#[test]
fn the_first_hour_is_the_tower_that_was_judged() {
    let cuts = crude::crude(CUT_K);
    let found = crude::tower(stripping()).fractionate(&cuts).unwrap();
    let file = first_hour();
    let kg_s = |kg_h: &[f64]| kg_h.iter().sum::<f64>() / 3_600.0;

    let mut names = vec!["CDU/condenser".to_owned()];
    names.extend((1..=42).map(|k| format!("CDU/tray.{k}")));
    for name in ["kerosene", "diesel", "gas_oil"] {
        names.extend((1..=6).map(|k| format!("CDU/stripper.{name}.{k}")));
    }
    assert_eq!(names.len(), found.stages.len());
    for (name, stage) in names.iter().zip(&found.stages) {
        // To the last digit: a number is printed so that it reads back as itself.
        assert_eq!(file[&(&**name, "temperature")], stage.kelvin, "{name}");
        assert_eq!(file[&(&**name, "liquid_flow")], kg_s(&stage.liquid));
        assert_eq!(file[&(&**name, "vapor_flow")], kg_s(&stage.vapor));
    }
    let sides = SIDES.iter().map(|side| side.0).zip(&found.sides);
    let ends = [("naphtha", &found.distillate), ("residue", &found.residue)];
    for (name, product) in sides.chain(ends) {
        let stream = format!("CDU.{name}");
        assert_eq!(file[&(&*stream, "mass_flow")], kg_s(&product.cuts));
        for (i, &kg) in product.cuts.iter().enumerate() {
            assert_eq!(file[&(&*stream, &*format!("cut.{:02}", i + 1))], kg);
        }
    }
    let duty = -file[&("CDU/condenser", "heat")];
    assert_eq!(duty, found.condenser_j_h);
}

#[test]
fn every_hour_has_the_same_rows_and_does_not_depend_on_the_others() {
    let rows = rows(two_hours());
    let (first, last) = rows.split_at(rows.len() / 2);
    let time = ((HOURS - 1) * 3_600).to_string();
    assert!(first.iter().all(|row| row[0] == "0") && last.iter().all(|row| row[0] == time));
    let names = |hour: &[[&'static str; 7]]| -> Vec<_> {
        let kept = |row: &[&'static str; 7]| (row[1], row[2], row[4], row[5], row[6]);
        hour.iter().map(kept).collect()
    };
    assert_eq!(names(first), names(last));
    let known: BTreeSet<_> = first.iter().map(|row| (row[1], row[2])).collect();
    assert_eq!(known.len(), first.len(), "a quantity twice");

    // The last hour by itself, and solved a second time: the same bytes.
    let alone = state(&[HOURS - 1]).unwrap();
    let body = |text: &'static str| text.split_once(COLUMNS).unwrap().1;
    let after = body(two_hours()).find(&format!("\n{time}\t")).unwrap();
    assert!(alone.ends_with(&body(two_hours())[after..]));

    // It is another hour: the diesel that is drawn, and less residue.
    let flow = |hour: &[[&str; 7]], stream: &str| -> f64 {
        let row = hour
            .iter()
            .find(|row| (row[1], row[2]) == (stream, "mass_flow"));
        row.unwrap()[3].parse().unwrap()
    };
    let gap = flow(last, "CDU.diesel") / flow(first, "CDU.diesel") - diesel_share(HOURS - 1);
    assert!(gap.abs() < 1e-12, "{gap:e}");
    assert!(flow(last, "CDU.residue") < flow(first, "CDU.residue"));
}

/// Every kind of number in the file. A diameter, a height or a tray's distance from the next is not among them, since no source prints one.
#[test]
fn the_file_has_no_size_and_says_what_nobody_computed() {
    let mut quantities = BTreeSet::new();
    let mut empty = BTreeSet::new();
    for [_, object, quantity, value, _, level, source] in rows(two_hours()) {
        assert_eq!(value.is_empty(), source == "none", "{object} {quantity}");
        if value.is_empty() {
            empty.insert((object, quantity));
        } else {
            assert!(value.parse::<f64>().unwrap().is_finite());
        }
        let fits = match source.split(':').next().unwrap() {
            "model" => matches!(level, "1" | "3"),
            "invented" => level == "0",
            "figure" => level == "printed",
            "none" => level.is_empty(),
            _ => false,
        };
        assert!(fits, "{object} {quantity}: {level} {source}");
        if !quantity.starts_with("cut.") {
            quantities.insert(quantity);
        }
    }
    let expected = [
        "d86_95_percent",
        "enthalpy",
        "gas_amount",
        "gas_share",
        "heat",
        "liquid_density",
        "liquid_enthalpy",
        "liquid_flow",
        "mass_flow",
        "pressure",
        "steam_flow",
        "temperature",
        "vapor_density",
        "vapor_enthalpy",
        "vapor_flow",
        "water",
        "work",
    ];
    assert_eq!(quantities, BTreeSet::from(expected));
    // The steam's own pressure, and that of the oil that comes back from a cooler.
    let expected = [
        "CDU.pump.diesel.cold",
        "CDU.pump.kerosene.cold",
        "CDU.pump.naphtha.cold",
        "feed.steam",
        "feed.steam.diesel",
        "feed.steam.gas_oil",
        "feed.steam.kerosene",
    ];
    assert_eq!(empty, BTreeSet::from(expected.map(|s| (s, "pressure"))));
}

/// The law's printed constants, and the table of the National Bureau of Standards of 1937 for oils of 15 to 34.9 °API.
#[test]
fn the_density_of_hot_oil_against_a_table_of_1937() {
    let law = |name: &str| plant("oil/standing-katz", name);
    // The table's group 1 stands for 22 °API.
    let cold = 141.5 / (131.5 + 22.0) * WATER_KG_M3;
    let mut gaps = Vec::new();
    for fahrenheit in [100.0, 200.0, 300.0, 400.0, 499.0] {
        let kelvin = (fahrenheit + 459.67) / 1.8;
        let ours = hot_density(kelvin, cold);

        let lb_ft3 = 0.453_592_37 / 0.028_316_846_592;
        let (rho, warmer) = (cold / lb_ft3, fahrenheit + 459.67 - 520.0);
        let first = law("first") + law("second") * rho.powf(-law("power"));
        let second = law("third") * 1e-6 - law("fourth") * 10_f64.powf(-law("exponent") * rho);
        let printed = lb_ft3 * (rho - first * warmer + second * warmer * warmer);
        assert!((ours / printed - 1.0).abs() < 1e-12, "{ours} {printed}");

        let share = plant(
            "oil/nbs-1937",
            &format!("volume_at_60_over_{fahrenheit}_degF"),
        );
        gaps.push(ours / cold / share - 1.0);
    }
    println!("law over table, less one: {gaps:.4?}");
    assert!(
        gaps.is_sorted() && gaps[0] > 0.0 && gaps[4] < 0.035,
        "{gaps:?}"
    );
}

/// The authors print the vapor and the liquid of their simulated trays only as shares of a largest flow that they do not give. Mass balances around
/// the top of the tower give both: what rises less what falls is what leaves above. No plant has measured these flows.
#[test]
fn more_moves_between_the_trays_than_in_the_simulation_of_the_authors() {
    let share = |k: usize, of: &str| plant(SIMULATED, &format!("tray_{k}_{of}_share"));
    let flow = |name: &str| plant(SIMULATED, &format!("{name}_flow"));
    let steam = plant("crude-column/radu", "steam") + stripping().iter().sum::<f64>();
    let top = flow("naphtha") + flow("light_ends") + steam;
    // Below the kerosene's draw it is gone too, and its stripper's steam has not come in yet.
    let below = top + flow("kerosene") - stripping()[0];
    let known: Vec<_> = (6..=9)
        .map(|k| (k, top))
        .chain((14..=19).map(|k| (k, below)))
        .map(|(k, gone)| (share(k, "vapor"), share(k - 1, "liquid"), gone))
        .collect();
    // Least squares for the two largest flows, t/h.
    let sum = |f: fn(&(f64, f64, f64)) -> f64| known.iter().map(f).sum::<f64>();
    let [vv, vl, ll] = [sum(|x| x.0 * x.0), sum(|x| -x.0 * x.1), sum(|x| x.1 * x.1)];
    let [v, l] = [sum(|x| x.0 * x.2), sum(|x| -x.1 * x.2)];
    let whole = vv * ll - vl * vl;
    let (vapor, liquid) = ((v * ll - l * vl) / whole, (l * vv - v * vl) / whole);
    let worst = known
        .iter()
        .map(|x| (x.0 * vapor - x.1 * liquid - x.2).abs())
        .fold(0.0, f64::max);
    println!(
        "largest vapor {vapor:.0} t/h, largest liquid {liquid:.0} t/h, balances within {worst:.1} t/h"
    );
    assert!(worst < 4.0, "{worst}");

    let file = first_hour();
    let ratio = |k: usize| {
        let tray = format!("CDU/tray.{k}");
        let ours = file[&(&*tray, "vapor_flow")] + file[&(&*tray, "steam_flow")];
        3.6 * ours / (share(k, "vapor") * vapor)
    };
    let ratios: Vec<_> = (6..=9).chain(14..=19).map(ratio).collect();
    println!("our vapor over theirs: {ratios:.2?}");
    assert!(ratios.iter().all(|r| (1.2..1.35).contains(r)), "{ratios:?}");
}
