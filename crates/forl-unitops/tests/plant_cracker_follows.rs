//! Does the cracker in Burgas follow its plant once a run has also set its heat and its gas?
//!
//! The rule was written on RC-33.22 before anything was calculated. Each of 35 dated runs sets four factors, so that its conversion, gasoline,
//! coke and catalyst to oil are the plant's. Then the card foretells the other 34 from what an operator sets, and the activity follows
//! the feed by the authors' laboratory law. One rival copies the run that set the factors. The other copies it and knows the same law.
//!
//! The model beats both in coke only. `scripts/plant/cracker_follows_reference.py` solves the same equations without FORL.
mod plant;

#[path = "support/burgas.rs"]
mod burgas;
#[path = "support/fcc.rs"]
mod fcc_support;

use burgas::*;

/// A pair of runs in the second calculation.
struct Pair {
    /// Places in the list of runs.
    set_by: usize,
    run: usize,
    factors: [f64; 4],
    dry_o2: f64,
    cat_to_oil: f64,
    /// In the order of `QUANTITIES`.
    made: [f64; 5],
}

fn pairs() -> Vec<Pair> {
    let text = include_str!("../../../tests/fixtures/plant/cracker_follows_reference.tsv");
    let read = |cells: std::collections::BTreeMap<&str, &str>| {
        let v = |name: &str| cells[name].parse::<f64>().unwrap();
        Pair {
            set_by: v("set_by") as usize - 1,
            run: v("run") as usize - 1,
            factors: ["activity", "gas_factor", "extra_coke", "heat_factor"].map(v),
            dry_o2: v("dry_o2"),
            cat_to_oil: v("catalyst_to_oil"),
            made: QUANTITIES.map(v),
        }
    };
    table(text).into_iter().map(read).collect()
}

/// Share of a run's feed that the authors' laboratory converts, by their equation 2, with the average Watson factors of two runs of 2022.
fn laboratory(run: &Run) -> f64 {
    let watson = |side: &str| {
        let of =
            |when: &str| plant::plant(&format!("cracker/burgas-{when}"), &format!("{side}_watson"));
        (of("2022-09") + of("2022-10")) / 2.0
    };
    let share = run.at("hydrocracked_share") / 100.0;
    let watson = watson("hydrotreated") * (1.0 - share) + watson("hydrocracked") * share;
    0.001_787 * (0.5013 * watson).exp()
}

/// Four factors describe the run that sets them exactly, and the bed that nobody set comes out within 5 K. That is no test of the model.
#[test]
fn a_run_can_set_four_factors() {
    let (runs, weights) = (runs(), fcc_support::atomic_weights());
    let mut seen = [false; 35];
    for pair in pairs() {
        if std::mem::replace(&mut seen[pair.set_by], true) {
            continue;
        }
        // Undo the law for the feed.
        let (set_by, told) = (&runs[pair.set_by], &runs[pair.run]);
        let odds = |run: &Run| laboratory(run) / (1.0 - laboratory(run));
        let mut factors = pair.factors;
        factors[0] *= odds(set_by) / odds(told);
        let out = card(factors, set_by, pair.dry_o2)
            .solve(&set_by.input(), &weights)
            .unwrap();
        let plant = set_by.plant();
        for (made, plant) in percent(out.yields).iter().zip(plant) {
            // The plant's figures add up to between 99.91 and 100.
            assert!((made - plant).abs() < 0.1, "{made} {plant}");
        }
        assert!((out.cat_to_oil / set_by.at("catalyst_to_oil") - 1.0).abs() < 5e-3);
        assert!((out.regen_temp_k - plant[4]).abs() < 5.5);
        for (i, name) in ["activity", "gas", "coke", "heat"].iter().enumerate() {
            println!("factor {} {name} {:.3}", pair.set_by + 1, factors[i]);
        }
    }
    assert_eq!(seen, [true; 35]);
}

/// Parts 2 to 5 and 7. The coupled card solves every pair and agrees with the second calculation.
#[test]
fn a_copy_that_knows_the_feed_is_better() {
    let (runs, weights) = (runs(), fcc_support::atomic_weights());
    // For each setting run and quantity: the misses of the model, of the copy, and of the copy that knows the feed.
    let mut misses = vec![[const { [const { Vec::new() }; 3] }; 5]; 35];
    let mut furthest = [0.0_f64; 5];
    for pair in pairs() {
        let (set_by, told) = (&runs[pair.set_by], &runs[pair.run]);
        let out = card(pair.factors, set_by, pair.dry_o2)
            .solve(&told.input(), &weights)
            .unwrap();
        let [conversion, gasoline, gas, coke] = percent(out.yields);
        let made = [conversion, gasoline, gas, coke, out.regen_temp_k];
        assert!((out.cat_to_oil / pair.cat_to_oil - 1.0).abs() < 0.01);
        let (copy, plant) = (set_by.plant(), told.plant());
        let feed = laboratory(told) / laboratory(set_by);
        for i in 0..5 {
            furthest[i] = furthest[i].max((made[i] - pair.made[i]).abs());
            let knows = if i == 4 { copy[i] } else { copy[i] * feed };
            for (list, foretold) in misses[pair.set_by][i]
                .iter_mut()
                .zip([made[i], copy[i], knows])
            {
                list.push(foretold - plant[i]);
            }
        }
    }
    println!("furthest from the second calculation: {furthest:.4?}");
    assert!(furthest[..4].iter().all(|v| *v < 0.05) && furthest[4] < 0.5);

    let mut better = Vec::new();
    for (i, name) in QUANTITIES.iter().enumerate() {
        let typical = |who: usize| rms(misses.iter().flat_map(|run| run[i][who].iter().copied()));
        let [model, copy, knows] = [0, 1, 2].map(typical);
        let wins = misses.iter().filter(|run| {
            let [model, copy, knows] = [0, 1, 2].map(|who| rms(run[i][who].iter().copied()));
            model < copy.min(knows)
        });
        println!(
            "verdict {name} {model:.3} {copy:.3} {knows:.3} {}",
            wins.count()
        );
        assert_eq!(
            misses.iter().map(|run| run[i][0].len()).sum::<usize>(),
            1_190
        );
        if model < copy.min(knows) {
            better.push(*name);
        }
    }
    // The rule asks for conversion, gasoline, coke and the bed, all four.
    assert_eq!(better, ["coke"]);
}

/// Seen after the verdict: the riser's outlet moves the model far too much. The plant's own regression over its runs gives 0.12 wt% of
/// conversion for a kelvin at a fixed ratio of catalyst to oil. In the card the ratio rises as well, because the heat balance asks for it.
#[test]
fn the_outlet_moves_the_model_too_much() {
    let (runs, weights) = (runs(), fcc_support::atomic_weights());
    let mut moved = Vec::new();
    for pair in pairs()
        .iter()
        .filter(|pair| pair.run == (pair.set_by + 1) % 35)
    {
        let card = card(pair.factors, &runs[pair.set_by], pair.dry_o2);
        let input = runs[pair.run].input();
        let cooler = card.solve(&input, &weights).unwrap();
        let warmer = forl_unitops::fcc::FccStepInput {
            rot_k: input.rot_k + 5.0,
            ..input
        };
        let warmer = card.solve(&warmer, &weights).unwrap();
        moved.push((
            (percent(warmer.yields)[0] - percent(cooler.yields)[0]) / 5.0,
            (warmer.cat_to_oil - cooler.cat_to_oil) / 5.0,
        ));
    }
    let n = moved.len() as f64;
    let conversion = moved.iter().map(|m| m.0).sum::<f64>() / n;
    let catalyst = moved.iter().map(|m| m.1).sum::<f64>() / n;
    println!(
        "a kelvin at the outlet: {conversion:+.2} wt% of conversion, {catalyst:+.2} of catalyst to oil"
    );
    assert!(conversion > 0.4 && catalyst > 0.15);
}
