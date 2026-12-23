//! A third factor for the cracker's riser, on gas oil to gas, judged on three plants (RC-33.18).
//!
//! The rule was written on the bead before anything was calculated. At each plant the activity is set to that plant's conversion.
//! Then `gas` and `coke` are set on one plant and foretell gasoline, gas and coke at another, beside a rival that copies the first
//! one's shares. The plants: A, Ali and Rohani's unit, which prints no gas (part 4, in `plant_cracker`); B, a unit in the Asia-Pacific
//! region; C, the residue cracker at Khartoum. D is the design of Port Harcourt. It is shown and does not count.
//!
//! The factor is not adopted: it describes any one plant and foretells another no better than a copy does. So the card has no such
//! factor, and here it is multiplied into the constant. `scripts/plant/cracker_gas_reference.py` solves the same with SciPy.
mod plant;

#[path = "support/fcc.rs"]
mod fcc_support;
#[allow(dead_code)]
#[path = "support/pashikanti.rs"]
mod pashikanti;

use forl_unitops::fcc::*;
use pashikanti::{CONTACT_S, on_day, percent};
use std::collections::HashMap;

const PRODUCTS: [&str; 3] = ["gasoline", "gas", "coke"];

/// The second calculation: case and quantity.
struct Second(HashMap<(&'static str, &'static str), f64>);

impl Second {
    fn read() -> Self {
        let text = include_str!("../../../tests/fixtures/plant/cracker_gas_reference.tsv");
        let row = |line: &'static str| {
            let cells: Vec<&str> = line.split('\t').collect();
            ((cells[0], cells[1]), cells[2].parse().unwrap())
        };
        Self(text.lines().skip(1).map(row).collect())
    }
    fn of(&self, case: &str, quantity: &str) -> f64 {
        *self
            .0
            .get(&(case, quantity))
            .unwrap_or_else(|| panic!("no {quantity} in {case}"))
    }
    /// FORL's constants with the three factors of a case.
    fn kinetics(&self, case: &str) -> FourLumpKinetics {
        let mut kinetics = FourLumpKinetics {
            activity: self.of(case, "activity_seconds") / CONTACT_S,
            coke: self.of(case, "coke_factor"),
            ..FourLumpKinetics::default()
        };
        kinetics.frequency_per_s[1] *= self.of(case, "gas_factor");
        kinetics
    }
}

fn khartoum(quantity: &str) -> f64 {
    plant::plant("cracker/khartoum", quantity)
}

fn design(quantity: &str) -> f64 {
    plant::plant("cracker/port-harcourt", quantity)
}

/// Gasoline, gas and coke as printed, and the conversion, all in percent of the feed.
fn printed(plant: &str) -> ([f64; 3], f64) {
    match plant {
        "B" => (pashikanti::truth(), pashikanti::conversion()),
        "C" => (
            [
                khartoum("gasoline"),
                khartoum("lpg") + khartoum("dry_gas"),
                khartoum("coke"),
            ]
            .map(|v| 100.0 * v),
            100.0 * (1.0 - khartoum("gas_oil") - khartoum("diesel")),
        ),
        _ => {
            let share = |q: &str| 100.0 * design(q) / design("feed_flow");
            (
                [
                    share("gasoline_flow"),
                    share("fuel_gas_flow") + share("c3_flow") + share("c4_flow"),
                    share("coke_flow"),
                ],
                100.0 - share("light_cycle_oil_flow") - share("bottoms_flow"),
            )
        }
    }
}

fn scaled(products: [f64; 3], conversion: f64) -> [f64; 3] {
    let sum: f64 = products.iter().sum();
    products.map(|v| v * conversion / sum)
}

fn truth(plant: &str) -> [f64; 3] {
    let (products, conversion) = printed(plant);
    scaled(products, conversion)
}

/// One of B's other days: conversion and scaled products.
fn day(d: usize) -> ([f64; 3], f64) {
    let conversion = 100.0 - on_day(d, "diesel") - on_day(d, "slurry");
    let gas = on_day(d, "lpg") + on_day(d, "dry_gas");
    (
        scaled([on_day(d, "gasoline"), gas, on_day(d, "coke")], conversion),
        conversion,
    )
}

/// The products of one plant in its own shares, at another conversion.
fn copy(plant: &str, conversion: f64) -> [f64; 3] {
    truth(plant).map(|v| v * conversion / printed(plant).1)
}

fn feed(plant: &str, steam: f64) -> RiserFeed {
    let (oil_kg_s, oil_k) = match plant {
        "B" => return pashikanti::feed(),
        "C" => (khartoum("feed_flow"), khartoum("feed_temperature")),
        _ => (design("feed_flow") / 3600.0, design("feed_temperature")),
    };
    RiserFeed {
        oil_kg_s,
        oil_k,
        steam_kg_s: steam * oil_kg_s,
        // Not printed at C and D. B's.
        steam_k: pashikanti::kelvin("steam_temperature"),
        contact: RiserContact::Seconds(CONTACT_S),
    }
}

/// FORL's riser in one case of the second calculation: products in percent and the outlet. It must give what SciPy gives.
fn riser(second: &Second, case: &str, plant: &str) -> ([f64; 3], f64) {
    let card = FccL1Card {
        kinetics: second.kinetics(case),
        ..FccL1Card::default()
    };
    let out = card
        .riser(
            &feed(plant, second.of(case, "steam")),
            second.of(case, "catalyst_to_oil"),
            second.of(case, "catalyst_k"),
        )
        .unwrap_or_else(|error| panic!("{case}: {error}"));
    let made = percent(out.yields);
    for (ours, quantity) in made.iter().zip(PRODUCTS) {
        let theirs = 100.0 * second.of(case, quantity);
        assert!(
            (ours - theirs).abs() < 0.02,
            "{case} {quantity}: {ours} {theirs}"
        );
    }
    let off = out.temperature_k - second.of(case, "outlet_k");
    assert!(off.abs() < 0.1, "{case}: {off} K");
    (made, out.temperature_k)
}

fn off(ours: [f64; 3], truth: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| ours[i] - truth[i])
}

fn size(misses: [f64; 3]) -> f64 {
    misses.iter().map(|m| m.abs()).sum()
}

/// A line for the log: part, case, plant, quantity, plant's number, FORL's, the rival's and SciPy's.
fn say(part: u8, case: &str, plant: &str, quantity: &str, numbers: [f64; 4]) {
    let [measured, foretold, rival, second] = numbers;
    println!(
        "number {part} {case} {plant} {quantity} {measured:.2} {foretold:.2} {rival:.2} {second:.2}"
    );
}

fn say_products(
    second: &Second,
    part: u8,
    case: &str,
    plant: &str,
    truth: [f64; 3],
    made: [f64; 3],
    rival: [f64; 3],
) {
    for (i, quantity) in PRODUCTS.into_iter().enumerate() {
        let theirs = 100.0 * second.of(case, quantity);
        say(
            part,
            case,
            plant,
            quantity,
            [truth[i], made[i], rival[i], theirs],
        );
    }
}

/// What the figures say before any model is asked. A plant's weights never close this well: D's add up to within 4 in 100,000.
#[test]
fn two_plants_and_a_design() {
    for (plant, weighed, converted) in [
        ("B", 70.06, 73.70),
        ("C", 76.23, 76.65),
        ("D", 73.40, 73.40),
    ] {
        let (products, conversion) = printed(plant);
        let sum: f64 = products.iter().sum();
        println!(
            "{plant}: {conversion:.2} wt% converted, gasoline, gas and coke weigh {sum:.2}: {products:.2?}"
        );
        assert!((sum - weighed).abs() < 0.01 && (conversion - converted).abs() < 0.01);
    }
    let (products, conversion) = printed("D");
    let gap = (products.iter().sum::<f64>() - conversion) / 100.0 * design("feed_flow");
    assert!((gap - 9.0).abs() < 0.01, "{gap} kg/h");
    for f in plant::figures() {
        match f.case {
            "cracker/port-harcourt" => assert_eq!(f.kind, "design"),
            "cracker/khartoum" => assert_eq!(
                f.kind == "measured",
                !f.quantity.starts_with("authors_"),
                "{f:?}"
            ),
            _ => {}
        }
    }
    // The second calculation reads the circulation by itself.
    let second = Second::read();
    for (case, ratio) in [
        ("own-C", khartoum("catalyst_flow") / khartoum("feed_flow")),
        ("own-D", design("catalyst_flow") / design("feed_flow")),
    ] {
        assert!(
            (second.of(case, "catalyst_to_oil") - ratio).abs() < 1e-6,
            "{case}: {ratio}"
        );
    }
}

/// With the three factors set on a plant, the riser gives that plant's products. So four lumps can describe each of them.
#[test]
fn three_factors_describe_any_one_plant() {
    let second = Second::read();
    for plant in ["B", "C", "D"] {
        let case = format!("own-{plant}");
        let (made, _) = riser(&second, &case, plant);
        println!(
            "{plant}: gas x {:.3}, coke x {:.3}",
            second.of(&case, "gas_factor"),
            second.of(&case, "coke_factor")
        );
        assert!(size(off(made, truth(plant))) < 0.05);
    }
}

/// Part 1. The factors of one plant foretell the products of another no better than its shares do.
#[test]
fn the_factors_do_not_carry_over() {
    let second = Second::read();
    let judge = |source: &str, target: &str| {
        let case = format!("{source}-to-{target}");
        let (made, _) = riser(&second, &case, target);
        let rival = copy(source, printed(target).1);
        say_products(&second, 1, &case, target, truth(target), made, rival);
        let sizes = [made, rival].map(|v| size(off(v, truth(target))));
        println!(
            "{case}: sum of the misses {:.2}, rival {:.2}",
            sizes[0], sizes[1]
        );
        sizes
    };
    for (source, target) in [("B", "C"), ("C", "B")] {
        let [model, rival] = judge(source, target);
        assert!(model > rival, "the rule would hold");
    }
    // The design and B are alike, and there the factors do better than the shares. It does not count, because D was not measured.
    for (source, target) in [("B", "D"), ("D", "B"), ("C", "D"), ("D", "C")] {
        let [model, rival] = judge(source, target);
        assert!(model < rival);
    }
}

/// Part 2. Nor do they foretell B's other days better than B's shares do.
#[test]
fn the_factors_do_not_foretell_another_day() {
    let second = Second::read();
    let mut mean = [0.0; 2];
    for d in 1..=6 {
        let case = format!("day-{d}");
        let (truth, conversion) = day(d);
        let (made, _) = riser(&second, &case, "B");
        let rival = copy("B", conversion);
        say_products(&second, 2, &case, "B", truth, made, rival);
        for (mean, value) in mean.iter_mut().zip([made, rival]) {
            *mean += off(value, truth)[0].abs() / 6.0;
        }
    }
    println!(
        "mean miss in gasoline {:.2} wt%, rival {:.2}",
        mean[0], mean[1]
    );
    assert!(mean[0] > mean[1], "the rule would hold");
}

/// Part 3. The riser's outlet at C comes out 33 K too cold with the catalyst at the 905 K of the paper's tables. That is a hair more
/// than half of the rival's miss, so the rule is not met. The paper's text also gives 933 K, where it would be.
#[test]
fn the_heat_misses_the_rule_by_a_hair() {
    let second = Second::read();
    let first = |q: &str| {
        (1..=4)
            .map(|p| plant::plant(&format!("cracker/ali-rohani-{p}"), q))
            .sum::<f64>()
            / 4.0
    };
    let fall = first("catalyst_temperature") - first("outlet_temperature");
    let judge = |case: &str, plant: &str, printed: f64| {
        let (_, outlet) = riser(&second, case, plant);
        let rival = second.of(case, "catalyst_k") - fall;
        say(
            3,
            case,
            plant,
            "outlet_k",
            [printed, outlet, rival, second.of(case, "outlet_k")],
        );
        [outlet - printed, rival - printed]
    };
    let outlet = khartoum("outlet_temperature");
    assert_eq!(
        second.of("C-905-dry", "catalyst_k"),
        khartoum("catalyst_temperature")
    );
    for (case, holds) in [
        ("C-905-dry", false),
        ("C-905-steam", false),
        ("C-933-dry", true),
        ("C-933-steam", true),
    ] {
        let [model, rival] = judge(case, "C", outlet);
        println!("{case}: {model:+.2} K, allowed {:.2}", rival.abs() / 2.0);
        assert_eq!(model.abs() < rival.abs() / 2.0, holds, "{case}");
    }
    judge("own-D", "D", design("outlet_temperature"));
}

/// Part 5, which does not count because B's coke had been seen. With B's own factors the card's regenerator is 5 K off with the flue
/// gas that B's catalyst carried over and no free oxygen, and 195 K too hot with full burn.
#[test]
fn the_bed_with_the_plants_own_factors() {
    let second = Second::read();
    let weights = fcc_support::atomic_weights();
    let [_, co, co2] = pashikanti::carried();
    let plant = pashikanti::kelvin("bed_temperature");
    let copied = (1..=4)
        .map(|p| plant::plant(&format!("cracker/ali-rohani-{p}"), "catalyst_temperature"))
        .sum::<f64>()
        / 4.0;
    for (case, co_to_co2, dry_o2) in [
        ("bed-full", 0.005, pashikanti::at("flue_gas_o2") / 100.0),
        ("bed-carried-no-oxygen", co / co2, 0.0),
    ] {
        riser(&second, case, "B");
        let card = pashikanti::card(second.kinetics(case), co_to_co2, dry_o2);
        let out = card.solve(&pashikanti::input(0.0), &weights).unwrap();
        let theirs = second.of(case, "catalyst_k");
        say(
            5,
            case,
            "B",
            "bed_k",
            [plant, out.regen_temp_k, copied, theirs],
        );
        assert!(
            (out.regen_temp_k - theirs).abs() < 0.1,
            "{case}: {}",
            out.regen_temp_k
        );
        assert!((out.cat_to_oil / second.of(case, "catalyst_to_oil") - 1.0).abs() < 1e-3);
    }
    // The card has no burn with carbon monoxide and free oxygen together. Its riser agrees there, and the bed is SciPy's alone.
    riser(&second, "bed-carried", "B");
    println!(
        "with both: {:+.1} K",
        second.of("bed-carried", "catalyst_k") - plant
    );
}
