//! Two vacuum residues in a pilot coker, foretold from their carbon residue and their sulfur (US patent 6,673,234 B2; RC-33.55).
//!
//! The rule was written on the bead before any table of the patent was opened, and the forecast was posted before its yields and the products' analyses were.
//! The sulfur of the coke had been seen before. The yields hold and the split of the sulfur fails: `the_runs` states by how much.
//! Since RC-33.56 that law for the sulfur stands with the tests, and no longer in the library.

mod coker_law;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use coker_law::{SulfurSplit, sulfur_2002};
use forl_flowsheet::coker::SulfurShares;
use forl_unitops::coker::{CokerYieldsWtPct, gary_handwerk_yields, volk_2002_yields};
use plant::plant;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/coker_runs_reference.tsv");
/// What was posted on the bead before the answers were read.
const POSTED: &str = include_str!("../../../tests/fixtures/plant/coker_runs_forecast.tsv");
const ATMOSPHERE_BAR: f64 = 1.013_25;
const RUNS: [&str; 2] = ["a", "b"];
/// What the bead's rule allows: wt% of the feed for the yields, 1 in 100 of the coke's content of sulfur, and 1 in 100 of the feed's sulfur.
/// Then what the two calculations may differ by.
const ALLOWED: [f64; 3] = [3.0, 15.0, 5.0];
const APART: f64 = 0.01;

fn of(run: &str, quantity: &str) -> f64 {
    plant(&format!("coker/us-6673234-{run}"), quantity)
}

/// What the unit is set to: K at the furnace's outlet and bar at the top of the drum. The patent prints no more than "pressure".
fn setting(run: &str, gauge: bool) -> [f64; 2] {
    let bar = 10.0 * of(run, "drum_pressure") - if gauge { 0.0 } else { ATMOSPHERE_BAR };
    [of(run, "outlet") + 273.15, bar]
}

fn foretold(run: &str, gauge: bool) -> (CokerYieldsWtPct, SulfurSplit) {
    let [kelvin, bar] = setting(run, gauge);
    let yields = volk_2002_yields(of(run, "carbon_residue"), kelvin, bar).unwrap();
    (yields, sulfur_2002(kelvin, bar).unwrap())
}

fn liquid(yields: &CokerYieldsWtPct) -> f64 {
    yields.naphtha + yields.gas_oil
}

/// Every number of a run under the names of the second calculation's table.
fn numbers(run: &str, gauge: bool) -> BTreeMap<String, f64> {
    let (yields, split) = foretold(run, gauge);
    let products = [
        ("coke", yields.coke),
        ("liquid", liquid(&yields)),
        ("gas", yields.gas),
    ];
    let mut found: BTreeMap<String, f64> = products
        .iter()
        .chain(&[("gasoline", yields.naphtha)])
        .map(|(name, value)| (format!("{name}_yield"), *value))
        .collect();
    let [five, one] = split.fluids;
    for (feed, shares) in [("", split.average), ("_fluid_5", five), ("_fluid_1", one)] {
        for ((name, product), share) in
            products
                .iter()
                .zip([shares.coke, shares.liquid, shares.gas])
        {
            found.insert(format!("{name}_share{feed}"), share);
            let content = share * of(run, "sulfur") / product;
            found.insert(format!("{name}_sulfur{feed}"), content);
        }
    }
    found
}

static FORECAST: LazyLock<[BTreeMap<String, f64>; 2]> =
    LazyLock::new(|| RUNS.map(|run| numbers(run, true)));

/// In 100 of the feed's sulfur, from the products' yields and analyses. Nobody analysed the gas: it has what is left.
fn measured_shares(run: &str) -> SulfurShares {
    let part = |product: &str| of(run, product) * of(run, &format!("{product}_sulfur"));
    let coke = part("coke") / of(run, "sulfur");
    let liquid = ["gasoline", "diesel", "gas_oil"]
        .map(part)
        .iter()
        .sum::<f64>()
        / of(run, "sulfur");
    SulfurShares {
        coke,
        liquid,
        gas: 100.0 - coke - liquid,
    }
}

fn measured(run: &str, name: &str) -> Option<f64> {
    let shares = measured_shares(run);
    Some(match name.split("_fluid").next()? {
        "coke_yield" => of(run, "coke"),
        "liquid_yield" => of(run, "liquid"),
        "gas_yield" => of(run, "gas"),
        "gasoline_yield" => of(run, "gasoline"),
        "coke_share" => shares.coke,
        "liquid_share" => shares.liquid,
        "gas_share" => shares.gas,
        "coke_sulfur" => of(run, "coke_sulfur"),
        "liquid_sulfur" => shares.liquid * of(run, "sulfur") / of(run, "liquid"),
        "gas_sulfur" => shares.gas * of(run, "sulfur") / of(run, "gas"),
        _ => return None,
    })
}

fn rows(text: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    text.lines().skip(1).map(|line| line.split('\t').collect())
}

fn rms(misses: &[f64]) -> f64 {
    (misses.iter().map(|m| m * m).sum::<f64>() / misses.len() as f64).sqrt()
}

fn verdict(name: &str, holds: bool, text: &str) {
    println!(
        "verdict {name} {}: {text}",
        if holds { "holds" } else { "fails" }
    );
}

#[test]
fn the_second_calculation() {
    let mut most: f64 = 0.0;
    let mut told = 0;
    for row in rows(SECOND) {
        let (run, way, name, second) = (row[0], row[1], row[2], row[3].parse::<f64>().unwrap());
        let own = numbers(run, way == "gauge")[name];
        let seen = measured(run, name).unwrap();
        println!("number {run} {way} {name} {own:.5} {second:.5} {seen:.4} {APART}");
        most = most.max((own - second).abs());
        told += 1;
    }
    let text = format!("{told} numbers, at most {most:.6} apart; allowed {APART}");
    verdict("second_calculation", most < APART, &text);
    assert_eq!(told, 88);
    assert!(most < 1e-5, "{most}");
}

#[test]
fn the_posted_forecast() {
    for row in rows(POSTED) {
        let own = FORECAST[usize::from(row[0] == "b")][row[1]];
        let digits = row[2].split('.').nth(1).unwrap().len() as i32;
        let posted: f64 = row[2].parse().unwrap();
        assert!(
            (own - posted).abs() <= 0.501 * 0.1_f64.powi(digits),
            "{row:?}: {own}"
        );
    }
    assert_eq!(rows(POSTED).count(), 14);
}

/// The rule's judgments. Only the share of the sulfur in the liquids fails.
#[test]
fn the_runs() {
    let miss = |guess: &dyn Fn(&str, usize) -> [f64; 3]| {
        let each = [0, 1].map(|i| {
            let run = RUNS[i];
            let seen = [of(run, "coke"), of(run, "liquid"), of(run, "gas")];
            let own = guess(run, i);
            [0, 1, 2].map(|k| own[k] - seen[k])
        });
        (each, rms(&each.concat()))
    };
    let three = |y: CokerYieldsWtPct| [y.coke, liquid(&y), y.gas];
    let (each, law) = miss(&|run, _| three(foretold(run, true).0));
    let text = format!(
        "coke {:+.2} and {:+.2}, liquid {:+.2} and {:+.2}, gas {:+.2} and {:+.2} wt% of the feed, {law:.2} together; allowed {}",
        each[0][0], each[1][0], each[0][1], each[1][1], each[0][2], each[1][2], ALLOWED[0]
    );
    verdict("yields", law <= ALLOWED[0], &text);

    let content = |guess: &dyn Fn(&str, usize) -> f64| {
        [0, 1].map(|i| 100.0 * (guess(RUNS[i], i) / of(RUNS[i], "coke_sulfur") - 1.0))
    };
    let coke = content(&|_, i| FORECAST[i]["coke_sulfur"]);
    let text = format!(
        "{:.2} and {:.2} wt% where {} and {} were measured, {:+.1} and {:+.1} in 100, {:.1} together; allowed {}. Not blind",
        FORECAST[0]["coke_sulfur"],
        FORECAST[1]["coke_sulfur"],
        of("a", "coke_sulfur"),
        of("b", "coke_sulfur"),
        coke[0],
        coke[1],
        rms(&coke),
        ALLOWED[1]
    );
    verdict("coke_sulfur", rms(&coke) <= ALLOWED[1], &text);

    let seen = RUNS.map(|run| measured_shares(run).liquid);
    let share = [0, 1].map(|i| FORECAST[i]["liquid_share"] - seen[i]);
    let text = format!(
        "{:.1} and {:.1} in 100 of the sulfur where {:.1} and {:.1} were measured, {:.1} apart; allowed {}",
        FORECAST[0]["liquid_share"],
        FORECAST[1]["liquid_share"],
        seen[0],
        seen[1],
        rms(&share),
        ALLOWED[2]
    );
    verdict("liquid_sulfur", rms(&share) <= ALLOWED[2], &text);

    let gary =
        |run: &str, _: usize| three(gary_handwerk_yields(of(run, "carbon_residue")).unwrap());
    let textbook = miss(&gary).1;
    let feeds_coke = rms(&content(&|run, _| of(run, "sulfur")));
    let feeds_liquid = rms(&[0, 1].map(|i| FORECAST[i]["liquid_yield"] - seen[i]));
    let beaten = law < textbook && rms(&coke) < feeds_coke && rms(&share) < feeds_liquid;
    let text = format!(
        "Gary and Handwerk's rule misses the yields by {textbook:.2}. The feed's own content of sulfur in every product misses the coke's by {feeds_coke:.1} in 100 and the liquids' share by {feeds_liquid:.1}"
    );
    verdict("rivals", beaten, &text);

    // Told, and not in the rule: docs/twin.md asks a model at level 3 to beat a copy of what it was set on. This one does not.
    let refineries = [1, 2, 3].map(|n| format!("coker/tulsa-refinery-{n}"));
    let residue = |case: &str| plant(case, "coke_gary_handwerk_is_1.6_times_residue") / 1.6;
    let copy = miss(&|run, _| {
        let own = of(run, "carbon_residue");
        let apart = |case: &String| (residue(case) - own).abs();
        let near = refineries
            .iter()
            .min_by(|a, b| apart(a).total_cmp(&apart(b)))
            .unwrap();
        ["coke", "liquid", "gas"].map(|product| plant(near, product))
    })
    .1;
    println!(
        "also copy: the authors' own refinery with the nearest carbon residue misses the yields by {copy:.2}"
    );

    // What docs/twin.md states.
    let one = |v: f64| (10.0 * v).round() / 10.0;
    assert_eq!([law, textbook, copy].map(one), [2.5, 3.8, 1.8]);
    assert_eq!(coke.map(one), [-11.0, 0.1]);
    assert_eq!([rms(&coke), feeds_coke].map(one), [7.8, 26.0]);
    assert_eq!(seen.map(one), [32.3, 32.7]);
    assert_eq!([rms(&share), feeds_liquid].map(one), [19.2, 32.4]);
}

/// Told, not judged: what else the rule asked for.
#[test]
fn what_else_the_patent_says() {
    for (i, run) in RUNS.into_iter().enumerate() {
        let (absolute, _) = foretold(run, false);
        println!(
            "also {run} pressure read as absolute: coke {:.2}, liquid {:.2}, gas {:.2} wt%",
            absolute.coke,
            liquid(&absolute),
            absolute.gas
        );
        let gasoline = [FORECAST[i]["gasoline_yield"], of(run, "gasoline")];
        println!(
            "also {run} gasoline: {:.2} wt% where {:.2} was measured",
            gasoline[0], gasoline[1]
        );
        // docs/twin.md states these.
        let miss = gasoline[0] - gasoline[1];
        assert!((miss - [1.7, 3.1][i]).abs() < 0.05, "{miss}");
    }
    let oils = ["oil-a", "oil-b"];
    for run in RUNS.into_iter().chain(oils) {
        let shares = measured_shares(run);
        let content = shares.liquid * of(run, "sulfur") / of(run, "liquid");
        let parts = ["gasoline", "diesel", "gas_oil"]
            .map(|product| of(run, &format!("{product}_sulfur")) / content);
        println!(
            "also {run} measured: sulfur in coke {:.1}, liquid {:.1}, gas {:.1} in 100; the liquid holds {:.2} of the feed's content, gasoline {:.2}, diesel {:.2} and gas oil {:.2} of the liquid's",
            shares.coke,
            shares.liquid,
            shares.gas,
            content / of(run, "sulfur"),
            parts[0],
            parts[1],
            parts[2]
        );
        let all: f64 = ["gas", "gasoline", "diesel", "gas_oil", "coke"]
            .iter()
            .map(|product| of(run, product))
            .sum();
        assert!((all - 100.0).abs() < 0.011, "{run}: {all}");
        // The measured split lies outside both of the report's feeds, not only off their average.
        let [kelvin, bar] = setting(run, true);
        let [five, one] = sulfur_2002(kelvin, bar).unwrap().fluids;
        assert!(shares.liquid < one.liquid && one.liquid < five.liquid);
        assert!(shares.gas > one.gas && one.gas > five.gas);
    }
    // The yields' law begins at 16 wt% of carbon residue, and the deasphalted oils have less.
    for run in oils {
        let [kelvin, bar] = setting(run, true);
        let refused = volk_2002_yields(of(run, "carbon_residue"), kelvin, bar);
        assert_eq!(refused.unwrap_err().refusal_code(), Some(110));
    }
}

/// With the feed's sulfur in the place of the space velocity, as the report's own words have it, its lines cannot be.
#[test]
fn the_report_mislabels_a_letter() {
    let line = |fluid: u32, product: &str, third: f64| {
        let case = format!("coker/tulsa-sulfur-{fluid}");
        let part = |name: &str| plant(&case, &format!("{product}_{name}"));
        // 930 °F and 20 psig lie within both feeds' ranges.
        part("outlet") * 930.0
            + part("pressure") * 20.0
            + part("velocity") * third
            + part("constant")
    };
    assert!(line(5, "liquid", 2.62) > 3000.0);
    assert!(line(1, "liquid", 0.0551) > 100.0);
    assert!(line(5, "gas", 0.0262) < 0.0 && line(1, "gas", 0.0551) < 0.0);
    let velocity = plant("coker/tulsa-yields", "velocity");
    for fluid in [5, 1] {
        let shares = ["coke", "liquid", "gas"].map(|product| line(fluid, product, velocity));
        assert!(shares.iter().all(|s| (8.0..65.0).contains(s)), "{shares:?}");
        assert!(
            (shares.iter().sum::<f64>() - 100.0).abs() < 0.5,
            "{shares:?}"
        );
    }
}

#[test]
fn shares_add_up_and_other_settings_are_refused() {
    let bar = 0.068_947_572_931_683_6;
    let kelvin = |fahrenheit: f64| (fahrenheit - 32.0) / 1.8 + 273.15;
    for fahrenheit in [900.5, 910.0, 930.0, 949.5] {
        for psig in [6.5, 20.0, 39.5] {
            let split = sulfur_2002(kelvin(fahrenheit), psig * bar).unwrap();
            for s in [split.average, split.fluids[0], split.fluids[1]] {
                assert!((s.coke + s.liquid + s.gas - 100.0).abs() < 1e-9);
                assert!([s.coke, s.liquid, s.gas].iter().all(|v| *v > 5.0));
            }
        }
    }
    // Fluid 1 was coked at 910 °F and above. Colder counts as 910, and only for that feed.
    let [cold, warm] = [901.0, 910.0].map(|f| sulfur_2002(kelvin(f), 20.0 * bar).unwrap().fluids);
    assert!((cold[1].coke - warm[1].coke).abs() < 1e-9);
    assert!(cold[0].coke > warm[0].coke);
    for (fahrenheit, psig) in [(899.0, 20.0), (951.0, 20.0), (930.0, 5.0), (930.0, 41.0)] {
        let refused = sulfur_2002(kelvin(fahrenheit), psig * bar).unwrap_err();
        assert_eq!(refused.refusal_code(), Some(106));
    }
    assert!(sulfur_2002(f64::NAN, 1.0).is_err());
}
