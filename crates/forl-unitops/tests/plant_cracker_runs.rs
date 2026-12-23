//! The cracker in Burgas over 35 dated runs, April 2022 to August 2023 (Stratiev et al., Processes 2023, 11, 3174, supplement).
//!
//! The rule was written on RC-33.21 before anything was calculated. The regenerator alone gets a run's coke, its hydrogen, air and
//! catalyst to oil from the plant, and has to find the bed within 12 K. Then each run sets the activity and the extra coke, and
//! foretells every other run from what an operator sets. The rival copies the run that set them.
//!
//! The regenerator holds. The riser does not follow the plant. `scripts/plant/cracker_runs_reference.py` solves the same equations
//! without FORL.
mod plant;

#[path = "support/burgas.rs"]
mod burgas;
#[path = "support/fcc.rs"]
mod fcc_support;

use burgas::*;
use forl_unitops::fcc::*;
use std::collections::BTreeMap;

/// One row of the second calculation.
struct Row {
    alone: bool,
    /// Places in the list of runs.
    set_by: usize,
    run: usize,
    /// As `burgas::card` takes them. Nothing is set on the gas here.
    factors: [f64; 4],
    dry_o2: f64,
    cat_to_oil: f64,
    /// In the order of `QUANTITIES`.
    made: [f64; 5],
}

fn rows() -> Vec<Row> {
    let text = include_str!("../../../tests/fixtures/plant/cracker_runs_reference.tsv");
    let read = |cells: BTreeMap<&str, &str>| {
        let v = |name: &str| cells[name].parse::<f64>().unwrap();
        Row {
            alone: cells["row"] == "alone",
            set_by: v("set_by") as usize - 1,
            run: v("run") as usize - 1,
            factors: [v("activity"), 1.0, v("extra_coke"), v("heat_factor")],
            dry_o2: v("dry_o2"),
            cat_to_oil: v("catalyst_to_oil"),
            made: QUANTITIES.map(v),
        }
    };
    table(text).into_iter().map(read).collect()
}

/// Part 1 of the rule. The plant closed its own balances, and its air burns the coke fully in every run.
#[test]
fn the_plants_air_burns_all_its_coke() {
    let runs = runs();
    assert_eq!(runs.len(), 35);
    let mut left = Vec::new();
    for (run, row) in runs.iter().zip(rows()) {
        let [conversion, gasoline, gas, coke, _] = run.plant();
        let oils = ["light_cycle_oil", "heavy_cycle_oil", "slurry"].map(|q| run.at(q));
        let heavy: f64 = oils.iter().sum();
        assert!((gasoline + gas + coke + heavy - 99.95).abs() < 0.06);
        assert!((conversion + heavy - 100.0).abs() < 0.011);
        assert!((coke - run.at("catalyst_to_oil") * run.at("delta_coke")).abs() < 0.07);
        assert!(row.alone && (run.oxygen_left() - row.dry_o2).abs() < 1e-5);
        left.push(100.0 * run.oxygen_left());
    }
    let (low, high) = left
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
    println!("oxygen left in the dry flue gas: {low:.2} to {high:.2}%");
    assert!(low > 1.5 && high < 5.0);
}

/// Part 2. The riser's heat is scaled until it takes the plant's catalyst to oil. Then the bed is the regenerator's own answer.
#[test]
fn the_regenerator_alone_finds_the_plants_bed() {
    let (runs, weights) = (runs(), fcc_support::atomic_weights());
    let mut misses = Vec::new();
    for row in rows().iter().filter(|row| row.alone) {
        let run = &runs[row.run];
        let out = card(row.factors, run, row.dry_o2)
            .solve(&run.input(), &weights)
            .unwrap();
        println!(
            "number alone {} bed_k {:.2} {:.2} - {:.2}",
            row.run + 1,
            run.plant()[4],
            out.regen_temp_k,
            row.made[4]
        );
        assert!((out.regen_temp_k - row.made[4]).abs() < 0.3);
        assert!((out.cat_to_oil / run.at("catalyst_to_oil") - 1.0).abs() < 3e-3);
        assert!((100.0 * out.yields.coke - run.at("coke")).abs() < 0.02);
        misses.push(out.regen_temp_k - run.plant()[4]);
    }
    let typical = rms(misses.iter().copied());
    println!("verdict regenerator bed_k {typical:.2} 12.00");
    assert_eq!(misses.len(), 35);
    assert!(typical < 3.0);
}

/// Parts 3 to 5. FORL's riser is the second calculation's at every pair, and the coupled card finds the same bed as far as it looks,
/// up to 1250 K.
#[test]
fn the_riser_does_not_follow_the_plant() {
    let (runs, weights) = (runs(), fcc_support::atomic_weights());
    let (mut solved, mut refused) = (0, 0);
    let mut pairs = [const { [Vec::new(), Vec::new()] }; 5];
    for row in rows().iter().filter(|row| !row.alone) {
        let (run, card) = (
            &runs[row.run],
            card(row.factors, &runs[row.set_by], row.dry_o2),
        );
        let riser = card
            .riser(&run.feed(), row.cat_to_oil, row.made[4])
            .unwrap();
        assert!((riser.temperature_k - run.outlet_k()).abs() < 0.1);
        let made = percent(riser.yields);
        for (ours, second) in made.iter().zip(row.made) {
            assert!((ours - second).abs() < 0.02, "{ours} {second}");
        }
        let bed = match card.solve(&run.input(), &weights) {
            Ok(out) => {
                assert!((out.regen_temp_k - row.made[4]).abs() < 0.5);
                assert!((out.cat_to_oil / row.cat_to_oil - 1.0).abs() < 0.01);
                solved += 1;
                format!("{:.2}", out.regen_temp_k)
            }
            // Hotter than any regenerator stands, and hotter than the card looks. The second calculation must say so too.
            Err(error) => {
                assert!(matches!(error.refusal_code(), Some(107 | 110)), "{error:?}");
                assert!(row.made[4] > 1_249.5, "{}", row.made[4]);
                refused += 1;
                "-".to_string()
            }
        };
        let truth = run.plant();
        if row.set_by == row.run {
            let number = row.run + 1;
            println!(
                "number own {number} bed_k {:.2} {bed} - {:.2}",
                truth[4], row.made[4]
            );
            for i in [1, 2] {
                let q = QUANTITIES[i];
                println!(
                    "number own {number} {q} {:.2} {:.2} - {:.2}",
                    truth[i], made[i], row.made[i]
                );
            }
            continue;
        }
        let copy = runs[row.set_by].plant();
        let ours = [made[0], made[1], made[2], made[3], row.made[4]];
        for (i, [model, rival]) in pairs.iter_mut().enumerate() {
            model.push(ours[i] - truth[i]);
            rival.push(copy[i] - truth[i]);
        }
    }
    println!("the coupled card finds {solved} beds and refuses {refused} above 1250 K");
    // Three beds lie within 0.3 K of 1250 K, where the two calculations may fall on different sides.
    assert_eq!(solved + refused, 35 * 35);
    assert!((726..=730).contains(&solved), "{solved}");
    let typical = pairs.map(|both| both.map(|v| (v.len(), rms(v.into_iter()))));
    let mut better = Vec::new();
    for (name, [(n, model), (_, rival)]) in QUANTITIES.iter().zip(typical) {
        println!("verdict pairs {name} {model:.3} {rival:.3}");
        assert_eq!(n, 1_190);
        if model < rival {
            better.push(*name);
        }
    }
    // The rule asks for conversion, gasoline and coke, all three. It gets coke.
    assert_eq!(better, ["coke"]);
}

/// Seen after the verdict. The plant's riser takes up about twice the heat that the published law gives, and turns more of what cracks
/// into gas. Whether the heat is chemistry is open: in 2018, before the rebuild, the plant's own balance agreed with the published heats.
#[test]
fn the_plants_riser_takes_twice_the_published_heat() {
    let (runs, rows) = (runs(), rows());
    let alone: Vec<_> = rows.iter().filter(|row| row.alone).collect();
    let n = alone.len() as f64;
    let heat = alone.iter().map(|row| row.factors[3]).sum::<f64>() / n;
    let off = |i: usize| {
        alone
            .iter()
            .map(|row| row.made[i] - runs[row.run].plant()[i])
            .sum::<f64>()
            / n
    };
    println!(
        "heat factor {heat:.2}; gasoline {:+.2} wt%, gas {:+.2}",
        off(1),
        off(2)
    );
    assert!(
        alone
            .iter()
            .all(|row| (1.75..2.4).contains(&row.factors[3]))
    );
    assert!((heat - 2.09).abs() < 0.01);
    assert!(off(1) > 9.0 && off(2) < -9.0);

    // What catalyst and steam bring beyond warming and boiling the oil, beside the heat of cracking that the plant works out.
    let card = FccL1Card::default();
    let mut beside = Vec::new();
    for row in alone {
        let (run, feed, outlet) = (
            &runs[row.run],
            runs[row.run].feed(),
            runs[row.run].outlet_k(),
        );
        let catalyst = row.cat_to_oil * card.cp_cat_kj_kg_k * (row.made[4] - outlet);
        let steam =
            feed.steam_kg_s / feed.oil_kg_s * card.cp_steam_kj_kg_k * (feed.steam_k - outlet);
        let oil = card.cp_oil_liquid_kj_kg_k * (card.oil_vaporization_k - feed.oil_k)
            + card.oil_vaporization_kj_kg
            + card.cp_oil_vapor_kj_kg_k * (outlet - card.oil_vaporization_k);
        beside.push([catalyst + steam - oil, run.at("heat_of_reaction_kj_kg")]);
    }
    let [ours, plants] = [0, 1].map(|i| beside.iter().map(|both| both[i]).sum::<f64>() / n);
    println!("cracking takes {ours:.0} kJ/kg of oil, by the plant's own balance {plants:.0}");
    assert!((ours - 514.0).abs() < 1.0 && (plants - 530.9).abs() < 0.1);
    assert!(beside.iter().all(|[o, p]| (o - p).abs() < 60.0));
    assert_eq!(
        plant::plant("cracker/burgas-2018-09", "heat_of_reaction"),
        309.0
    );
}
