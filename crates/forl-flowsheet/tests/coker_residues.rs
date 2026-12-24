//! Where eight residues leave their sulfur in one pilot coker, foretold for the ones that the law had not seen (University of Tulsa 2005; RC-33.56).
//!
//! The rule was written on the bead before any number of the final report was opened, and the forecast was posted before its charts were read. It fails:
//! carbon residue does not order the residues, and the lines from the project's micro-coker do not even hold for the two residues they were fitted to.
//! So the library holds the measured average and how far the residues scatter about it. The law is kept with the tests (`coker_law`).

mod coker_law;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use coker_law::sulfur_2002;
use forl_flowsheet::coker::{MISS, SCATTER, SULFUR, SulfurShares};
use forl_unitops::coker::{CokeCompositionCard, volk_2002_yields};
use plant::plant;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const CHARTS: &str = include_str!("../../../tests/fixtures/plant/coker_charts.tsv");
const SECOND: &str = include_str!("../../../tests/fixtures/plant/coker_residues_reference.tsv");
/// What was posted on the bead before the charts were read.
const POSTED: &str = include_str!("../../../tests/fixtures/plant/coker_residues_forecast.tsv");
const BAR_PER_PSI: f64 = 0.068_947_572_931_683_6;
const PRODUCTS: [&str; 3] = ["coke", "liquid", "gas"];
const NEW: [&str; 4] = ["chevron", "citgo", "petrobras", "suncor"];
/// Fluid 5 and Fluid 1 of the report of 2002, whose lines are the law.
const KNOWN: [&str; 2] = ["marathon", "equilon"];
/// The final report prints no carbon residue for these.
const OTHERS: [&str; 2] = ["cerro-negro", "heavy-canadian"];
const GROUPS: [&str; 9] = [
    "hydrogen",
    "methane",
    "olefins",
    "ethane",
    "propane",
    "c4",
    "c5",
    "c6_and_more",
    "hydrogen_sulfide",
];
/// What the bead's rule allows: 1 in 100 of the sulfur, atoms per atom for the average and for one residue, 1 in 100 of the nitrogen, and mol%.
const SULFUR_ALLOWED: f64 = 5.0;
const HYDROGEN_ALLOWED: [f64; 2] = [0.05, 0.10];
const NITROGEN_ALLOWED: f64 = 10.0;
const GAS_ALLOWED: f64 = 5.0;
/// What the two calculations may differ by.
const APART: f64 = 0.01;
/// Hydrogen per carbon and nitrogen in 100 of the feed's, as they stood in FORL without a source.
const INVENTED: [f64; 2] = [0.55, 60.0];
/// mol% in the gas of a batch coker, which the forecast took.
const BATCH: [(&str, f64); 3] = [("methane", 48.0), ("ethane", 14.0), ("hydrogen", 11.0)];

type Numbers = BTreeMap<(String, String), f64>;

fn eight() -> impl Iterator<Item = &'static str> {
    NEW.into_iter().chain(KNOWN).chain(OTHERS)
}

fn mean(values: impl IntoIterator<Item = f64>) -> f64 {
    let all: Vec<f64> = values.into_iter().collect();
    assert!(!all.is_empty());
    all.iter().sum::<f64>() / all.len() as f64
}

fn rms(misses: impl IntoIterator<Item = f64>) -> f64 {
    mean(misses.into_iter().map(|m| m * m)).sqrt()
}

struct Mark {
    chapter: &'static str,
    residue: &'static str,
    run: &'static str,
    quantity: &'static str,
    percent: f64,
    how: &'static str,
}

static MARKS: LazyLock<Vec<Mark>> = LazyLock::new(|| {
    let mark = |line: &'static str| {
        let row: Vec<&str> = line.split('\t').collect();
        Mark {
            residue: row[1],
            chapter: row[2],
            run: row[3],
            quantity: row[4],
            percent: row[5].parse().unwrap(),
            how: row[6],
        }
    };
    CHARTS.lines().skip(1).map(mark).collect()
});

/// A residue's average over its marks. `filled` adds the values that no mark shows but that a run's sum gives.
fn average(chapter: &str, residue: &str, quantity: &str, filled: bool) -> f64 {
    let of = |m: &&Mark| (m.chapter, m.residue, m.quantity) == (chapter, residue, quantity);
    mean(
        MARKS
            .iter()
            .filter(of)
            .filter(|m| filled || m.how != "rest")
            .map(|m| m.percent),
    )
}

fn measured(residue: &str, filled: bool) -> [f64; 3] {
    let of = |quantity| average("sulfur", residue, quantity, filled);
    [of("coke"), of("liquid"), of("gas") + of("water")]
}

fn carbon_residue(residue: &str) -> f64 {
    plant(&format!("coker/tulsa-final-{residue}"), "carbon_residue")
}

/// °F and psig in the middle of the final report's two temperatures and two pressures, and at their four corners.
fn settings() -> ([f64; 2], [[f64; 2]; 4]) {
    let of = |quantity: &str| plant("coker/tulsa-final", quantity);
    let outlet = [of("outlet_low"), of("outlet_high")];
    let pressure = [of("pressure_low"), of("pressure_high")];
    let half = |[a, b]: [f64; 2]| f64::midpoint(a, b);
    (
        [half(outlet), half(pressure)],
        [0, 1, 2, 3].map(|i: usize| [outlet[i / 2], pressure[i % 2]]),
    )
}

/// K and bar.
fn units([fahrenheit, psig]: [f64; 2]) -> (f64, f64) {
    ((fahrenheit - 32.0) / 1.8 + 273.15, psig * BAR_PER_PSI)
}

fn known(at: [f64; 2]) -> [[f64; 3]; 2] {
    let (kelvin, bar) = units(at);
    let three = |s: SulfurShares| [s.coke, s.liquid, s.gas];
    sulfur_2002(kelvin, bar).unwrap().fluids.map(three)
}

/// The candidate: a straight line in the carbon residue through the two known residues. Outside them it gives nothing.
fn candidate(carbon_residue_wt: f64, at: [f64; 2]) -> Option<[f64; 3]> {
    let [low, high] = KNOWN.map(carbon_residue);
    if !(low..=high).contains(&carbon_residue_wt) {
        return None;
    }
    let [five, one] = known(at);
    let part = (carbon_residue_wt - low) / (high - low);
    Some([0, 1, 2].map(|k| five[k] + part * (one[k] - five[k])))
}

fn law() -> [f64; 3] {
    let [five, one] = known(settings().0);
    [0, 1, 2].map(|k| f64::midpoint(five[k], one[k]))
}

fn nearer(residue: &str) -> [f64; 3] {
    let own = carbon_residue(residue);
    let [low, high] = KNOWN.map(carbon_residue);
    known(settings().0)[usize::from(own - low >= high - own)]
}

/// The feed of the report of 2002 with the residue's density and carbon residue.
fn fluid(residue: &str) -> String {
    let own = format!("coker/tulsa-final-{residue}");
    let same = |case: &String| {
        ["gravity", "carbon_residue"]
            .iter()
            .all(|q| (plant(case, q) - plant(&own, q)).abs() < 1e-9)
    };
    let mut found = (1..=6)
        .map(|n| format!("coker/tulsa-fluid-{n}"))
        .filter(same);
    let only = found.next().unwrap();
    assert!(found.next().is_none());
    only
}

fn per_carbon(hydrogen: f64, carbon: f64) -> f64 {
    hydrogen / 1.008 / (carbon / 12.011)
}

fn hydrogen_per_carbon(residue: &str) -> f64 {
    let of = |element| average("coke", residue, element, false);
    per_carbon(of("hydrogen"), of("carbon"))
}

/// In 100 of the feed's nitrogen, with the coke's yield by the yields' law. That law refuses Equilon, whose carbon residue is 29.4 wt% where it ends at 29.
fn nitrogen_share(residue: &str) -> Option<f64> {
    let (kelvin, bar) = units(settings().0);
    let coke = volk_2002_yields(carbon_residue(residue), kelvin, bar)
        .ok()?
        .coke;
    Some(coke * average("coke", residue, "nitrogen", false) / plant(&fluid(residue), "nitrogen"))
}

fn matched() -> impl Iterator<Item = &'static str> {
    NEW.into_iter().chain(KNOWN)
}

/// The needle coke patent's runs: hydrogen per carbon in the coke, and the coke's nitrogen and sulfur in 100 of the feed's.
fn patent() -> [(String, [f64; 3]); 6] {
    [0, 1, 2, 3, 4, 5].map(|i| {
        let (stream, plant_name) = (["1", "5", "6"][i / 2], ["amoco", "parc"][i % 2]);
        let feed = format!("coker/us-5286371-{stream}");
        let run = format!("{feed}-{plant_name}");
        let share = |element: &str| {
            plant(&run, "coke") * plant(&run, &format!("coke_{element}")) / plant(&feed, element)
        };
        let ratio = per_carbon(plant(&run, "coke_hydrogen"), plant(&run, "coke_carbon"));
        (
            format!("patent-{stream}-{plant_name}"),
            [ratio, share("nitrogen"), share("sulfur")],
        )
    })
}

/// Root mean square over some residues and all three products, in 100 of the sulfur.
fn miss<'a>(
    names: impl IntoIterator<Item = &'a str>,
    filled: bool,
    forecast: impl Fn(&str) -> [f64; 3],
) -> f64 {
    rms(names.into_iter().flat_map(|name| {
        let (own, seen) = (forecast(name), measured(name, filled));
        [0, 1, 2].map(|k| own[k] - seen[k])
    }))
}

/// Every number, under the names of the second calculation's table.
static NUMBERS: LazyLock<Numbers> = LazyLock::new(|| {
    let mut found = Numbers::new();
    let mut put = |case: &str, quantity: String, value: f64| {
        assert!(found.insert((case.into(), quantity), value).is_none());
    };
    let (middle, corners) = settings();
    for (k, product) in PRODUCTS.into_iter().enumerate() {
        put("law", product.into(), law()[k]);
        for name in matched() {
            let own = |at| candidate(carbon_residue(name), at).unwrap()[k];
            let at = corners.map(own);
            put(name, format!("foretold_{product}"), own(middle));
            put(
                name,
                format!("foretold_{product}_least"),
                at.into_iter().fold(f64::INFINITY, f64::min),
            );
            put(
                name,
                format!("foretold_{product}_most"),
                at.into_iter().fold(0.0, f64::max),
            );
        }
    }
    for (filled, way) in [(false, "drawn"), (true, "filled")] {
        let seen: Vec<[f64; 3]> = eight().map(|name| measured(name, filled)).collect();
        for (k, product) in PRODUCTS.into_iter().enumerate() {
            for (name, shares) in eight().zip(&seen) {
                put(name, format!("{product}_{way}"), shares[k]);
            }
            let middle = mean(seen.iter().map(|s| s[k]));
            put("average", format!("{product}_{way}"), middle);
            let scatter = rms(seen.iter().map(|s| s[k] - middle));
            put("scatter", format!("{product}_{way}"), scatter);
        }
        let all = |k: usize| seen.iter().map(|s| s[k]).sum::<f64>();
        let left_out = rms(seen
            .iter()
            .flat_map(|s| [0, 1, 2].map(|k| (all(k) - s[k]) / 7.0 - s[k])));
        for (name, value) in [
            (
                "candidate",
                miss(NEW, filled, |n| {
                    candidate(carbon_residue(n), middle).unwrap()
                }),
            ),
            ("law", miss(NEW, filled, |_| law())),
            ("nearer", miss(NEW, filled, nearer)),
            (
                "law_on_six",
                miss(NEW.into_iter().chain(OTHERS), filled, |_| law()),
            ),
            (
                "own_lines",
                miss(KNOWN, filled, |n| {
                    known(middle)[usize::from(n == "equilon")]
                }),
            ),
            ("average_left_out", left_out),
        ] {
            put("miss", format!("{name}_{way}"), value);
        }
        for group in GROUPS {
            let of = |name| average("gas", name, group, filled);
            for name in eight().chain(["mrp"]) {
                put(name, format!("gas_{group}_{way}"), of(name));
            }
            put(
                "average",
                format!("gas_{group}_{way}"),
                mean(eight().map(of)),
            );
        }
    }
    for name in eight() {
        put(
            name,
            "hydrogen_per_carbon".into(),
            hydrogen_per_carbon(name),
        );
    }
    put(
        "average",
        "hydrogen_per_carbon".into(),
        mean(eight().map(hydrogen_per_carbon)),
    );
    for name in matched() {
        if let Some(share) = nitrogen_share(name) {
            put(name, "nitrogen_share".into(), share);
        }
    }
    put(
        "average",
        "nitrogen_share".into(),
        mean(matched().filter_map(nitrogen_share)),
    );
    let petrobras = fluid("petrobras");
    put(
        "petrobras",
        "nitrogen_share_second_laboratory".into(),
        nitrogen_share("petrobras").unwrap() * plant(&petrobras, "nitrogen")
            / plant(&petrobras, "nitrogen_second_laboratory"),
    );
    for (k, quantity) in ["hydrogen_per_carbon", "nitrogen_share", "sulfur_share"]
        .into_iter()
        .enumerate()
    {
        for (case, values) in patent() {
            put(&case, quantity.into(), values[k]);
        }
        put(
            "patent",
            quantity.into(),
            mean(patent().map(|(_, values)| values[k])),
        );
    }
    found
});

fn number(case: &str, quantity: &str) -> f64 {
    NUMBERS[&(case.to_owned(), quantity.to_owned())]
}

fn verdict(name: &str, holds: bool, text: &str) {
    println!(
        "verdict {name} {}: {text}",
        if holds { "holds" } else { "fails" }
    );
}

fn tenth(value: f64) -> f64 {
    (10.0 * value).round() / 10.0
}

#[test]
fn the_second_calculation() {
    let mut most: f64 = 0.0;
    let mut told = 0;
    for line in SECOND.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        let (own, second) = (number(row[0], row[1]), row[2].parse::<f64>().unwrap());
        println!("number {} {} {own:.5} {second:.5} {APART}", row[0], row[1]);
        most = most.max((own - second).abs());
        told += 1;
    }
    assert_eq!(told, NUMBERS.len());
    let text = format!("{told} numbers, at most {most:.6} apart; allowed {APART}");
    verdict("second_calculation", most < APART, &text);
    assert!(most < 1e-5, "{most}");
}

/// The marks are read right if a run's shares add up. Marks of a run that cannot be told, and runs that lack one, are left out here.
#[test]
fn the_runs_add_up() {
    let mut runs: BTreeMap<_, Vec<&Mark>> = BTreeMap::new();
    for mark in MARKS.iter() {
        assert!(["drawn", "rest", "unsure"].contains(&mark.how));
        runs.entry((mark.chapter, mark.residue, mark.run))
            .or_default()
            .push(mark);
    }
    let count = |chapter: &str| runs.keys().filter(|k| k.0 == chapter).count();
    assert_eq!(["sulfur", "gas", "coke"].map(count), [92, 79, 101]);
    let mut whole = [0, 0];
    for ((chapter, residue, run), marks) in &runs {
        let (i, all, allowed) = match *chapter {
            "sulfur" => (0, 4, 2.05),
            "gas" => (1, 9, 0.15),
            _ => continue,
        };
        if marks.len() == all && marks.iter().all(|m| m.how != "rest") {
            let sum: f64 = marks.iter().map(|m| m.percent).sum();
            assert!(
                (sum - 100.0).abs() < allowed,
                "{chapter} {residue} {run}: {sum}"
            );
            whole[i] += 1;
        }
    }
    println!(
        "also {} of 92 sulfur runs and {} of 79 gas runs show every mark, and all of them add up",
        whole[0], whole[1]
    );
    assert!(whole[0] >= 90 && whole[1] >= 50, "{whole:?}");
}

#[test]
fn the_posted_forecast() {
    let mut told = 0;
    for line in POSTED.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        let digits = row[2].split('.').nth(1).unwrap().len() as i32;
        let posted: f64 = row[2].parse().unwrap();
        let own = if row[1] == "coke_nitrogen" {
            // wt% of nitrogen that the coke would hold with 60 in 100 of the feed's.
            let Some(share) = nitrogen_share(row[0]) else {
                assert_eq!(row[0], "equilon", "the yields' law refuses it");
                continue;
            };
            INVENTED[1] / share * average("coke", row[0], "nitrogen", false)
        } else {
            number(row[0], row[1])
        };
        assert!(
            (own - posted).abs() <= 0.501 * 0.1_f64.powi(digits),
            "{row:?}: {own}"
        );
        told += 1;
    }
    assert_eq!(told, 62);
}

/// The rule's judgments, and what docs/twin.md states of them. All six fail.
#[test]
fn the_judgments() {
    let missed = |name: &str| number("miss", &format!("{name}_drawn"));
    let (own, law, near) = (missed("candidate"), missed("law"), missed("nearer"));
    let text =
        format!("{own:.2} in 100 of the sulfur on four new residues; allowed {SULFUR_ALLOWED}");
    verdict("candidate", own <= SULFUR_ALLOWED, &text);
    let text = format!(
        "the average of the two known residues misses by {law:.2}, the nearer one by {near:.2}"
    );
    verdict("rivals", own < law && own < near, &text);

    let six = missed("law_on_six");
    let text =
        format!("{six:.2} in 100 of the sulfur on six new residues; allowed {SULFUR_ALLOWED}");
    verdict("law_of_2002", six <= SULFUR_ALLOWED, &text);
    let outside: Vec<&str> = NEW
        .into_iter()
        .chain(OTHERS)
        .filter(|name| {
            let [_, liquid, gas] = measured(name, false);
            !(32.0..=60.0).contains(&liquid) || !(10.0..=30.0).contains(&gas)
        })
        .collect();
    let text = format!(
        "{} of six lie outside: {}",
        outside.len(),
        outside.join(", ")
    );
    verdict("range_of_rc_33_55", outside.is_empty(), &text);

    let ratio = number("average", "hydrogen_per_carbon");
    let each: Vec<f64> = eight().map(hydrogen_per_carbon).collect();
    let far = each
        .iter()
        .map(|r| (r - INVENTED[0]).abs())
        .fold(0.0, f64::max);
    let text = format!(
        "{ratio:.3} atoms per atom of carbon where {} was invented, and one residue is {far:.3} away; allowed {} and {}",
        INVENTED[0], HYDROGEN_ALLOWED[0], HYDROGEN_ALLOWED[1]
    );
    let near_enough = (ratio - INVENTED[0]).abs() <= HYDROGEN_ALLOWED[0];
    verdict(
        "coke_hydrogen",
        near_enough && far <= HYDROGEN_ALLOWED[1],
        &text,
    );

    let share = number("average", "nitrogen_share");
    let text = format!(
        "{share:.1} in 100 of the feed's nitrogen where {} was invented; allowed {NITROGEN_ALLOWED}",
        INVENTED[1]
    );
    verdict(
        "coke_nitrogen",
        (share - INVENTED[1]).abs() <= NITROGEN_ALLOWED,
        &text,
    );

    let gas = BATCH.map(|(group, batch)| (number("average", &format!("gas_{group}_drawn")), batch));
    let text = format!(
        "methane {:.1} mol% where {} was foretold, ethane {:.1} where {}, hydrogen {:.1} where {}; allowed {GAS_ALLOWED}",
        gas[0].0, gas[0].1, gas[1].0, gas[1].1, gas[2].0, gas[2].1
    );
    let holds = gas.map(|(seen, batch)| (seen - batch).abs() <= GAS_ALLOWED);
    verdict("gas", holds == [true; 3], &text);

    assert_eq!([own, law, near, six].map(tenth), [13.7, 13.7, 16.0, 12.2]);
    assert!(law < own, "the simpler law is the better one");
    assert_eq!(outside, NEW);
    assert_eq!((1000.0 * ratio).round(), 435.0);
    assert_eq!(tenth(share), 108.0);
    assert_eq!(holds, [false, false, true]);
    // The values that no mark shows change nothing.
    for name in ["candidate", "law", "nearer", "law_on_six"] {
        let filled = number("miss", &format!("{name}_filled"));
        assert!((filled - missed(name)).abs() < 1e-9, "{name}");
    }
    for (group, holds) in [("methane", false), ("ethane", false), ("hydrogen", true)] {
        let batch = BATCH.iter().find(|b| b.0 == group).unwrap().1;
        let filled = number("average", &format!("gas_{group}_filled"));
        assert_eq!((filled - batch).abs() <= GAS_ALLOWED, holds, "{group}");
    }
}

/// What a unit gets: the average of the eight residues, how far they scatter, and what the average misses a residue by that it has not seen.
#[test]
fn the_library_holds_what_was_measured() {
    let of = |s: SulfurShares| [s.coke, s.liquid, s.gas];
    let raw = PRODUCTS.map(|p| number("average", &format!("{p}_drawn")));
    let all: f64 = raw.iter().sum();
    let scatter = PRODUCTS.map(|p| number("scatter", &format!("{p}_drawn")));
    for k in 0..3 {
        assert!((of(SULFUR)[k] - 100.0 * raw[k] / all).abs() < 0.005, "{k}");
        assert_eq!(of(SCATTER)[k], tenth(scatter[k]), "{k}");
    }
    assert!((of(SULFUR).iter().sum::<f64>() - 100.0).abs() < 1e-9);
    assert_eq!(MISS, tenth(number("miss", "average_left_out_drawn")));
    // It beats the law it replaces, although that was fitted to two of the eight.
    let law = miss(eight(), false, |_| law());
    println!(
        "also the average of 2005 misses a residue left out by {MISS}, the law of 2002 misses the eight by {law:.1}"
    );
    assert!(MISS < law - 2.0, "{law}");

    let card = CokeCompositionCard::default();
    let shown = |value: f64| (1000.0 * value).round() / 1000.0;
    let hydrogen = number("average", "hydrogen_per_carbon");
    assert_eq!(card.atomic_h_to_c, shown(hydrogen));
    assert_eq!(card.sulfur_to_coke_frac, shown(SULFUR.coke / 100.0));
    // The University's nitrogen is more than all of the feed's, so the card has the patent's.
    let nitrogen = patent().map(|(_, values)| values[1]);
    assert!(nitrogen.iter().all(|share| (0.0..=100.0).contains(share)));
    assert_eq!(card.nitrogen_to_coke_frac, shown(mean(nitrogen) / 100.0));
}

/// Told, not judged.
#[test]
fn what_else_the_reports_say() {
    let own = number("miss", "own_lines_drawn");
    println!("also the lines of 2002 miss their own two residues in the pilot plant by {own:.1}");
    assert_eq!(tenth(own), 11.0);
    for name in eight() {
        let [coke, liquid, gas] = measured(name, false);
        println!(
            "also {name} measured: sulfur in coke {coke:.1}, liquid {liquid:.1}, gas and water {gas:.1} in 100; coke with {:.3} hydrogen per carbon; hydrogen sulfide {:.1} mol% of the gas",
            hydrogen_per_carbon(name),
            number(name, "gas_hydrogen_sulfide_drawn")
        );
    }
    // Most sulfur in the feed, most hydrogen sulfide in the gas, and the least with the least.
    let sulfide = |name: &str| number(name, "gas_hydrogen_sulfide_drawn");
    let feed = |name: &str| plant(&fluid(name), "sulfur");
    let most = |key: &dyn Fn(&str) -> f64| {
        let mut names: Vec<&str> = matched().collect();
        names.sort_by(|a, b| key(a).total_cmp(&key(b)));
        [names[0], names[5]]
    };
    assert_eq!(most(&sulfide), most(&feed));

    // Another plant: the two residues of RC-33.55, which the average has not seen either.
    let other = ["a", "b"].map(|run| {
        let of = |quantity: &str| plant(&format!("coker/us-6673234-{run}"), quantity);
        let part = |p: &str| of(p) * of(&format!("{p}_sulfur")) / of("sulfur");
        let coke = part("coke");
        let liquid = part("gasoline") + part("diesel") + part("gas_oil");
        [coke, liquid, 100.0 - coke - liquid]
    });
    let shares = [SULFUR.coke, SULFUR.liquid, SULFUR.gas];
    let apart = rms(other
        .iter()
        .flat_map(|seen| [0, 1, 2].map(|k| shares[k] - seen[k])));
    println!(
        "also the average misses the two residues of another pilot plant by {apart:.1}, not blind"
    );
    assert_eq!(tenth(apart), 6.4);

    let second = number("petrobras", "nitrogen_share_second_laboratory");
    println!(
        "also petrobras' nitrogen in the coke: {:.0} in 100 of the feed's by one laboratory's analysis of the feed, {second:.0} by another's",
        number("petrobras", "nitrogen_share")
    );
    for (case, [ratio, nitrogen, sulfur]) in patent() {
        println!(
            "also {case}: {ratio:.3} hydrogen per carbon in the coke, {nitrogen:.1} of the nitrogen and {sulfur:.1} of the sulfur in 100"
        );
        assert!((ratio - CokeCompositionCard::default().atomic_h_to_c).abs() < 0.05);
    }
}

#[test]
fn a_residue_beyond_the_two_known_ones_gets_nothing() {
    let at = settings().0;
    assert!(candidate(carbon_residue("marathon") - 0.01, at).is_none());
    assert!(candidate(carbon_residue("equilon") + 0.01, at).is_none());
    // At the ends it is the known residue itself.
    for (name, own) in KNOWN.into_iter().zip(known(at)) {
        let line = candidate(carbon_residue(name), at).unwrap();
        assert!((0..3).all(|k| (line[k] - own[k]).abs() < 1e-9));
    }
    assert!(nitrogen_share("equilon").is_none());
}
