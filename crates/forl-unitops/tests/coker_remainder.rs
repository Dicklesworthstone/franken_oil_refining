//! The coker's coke is a yield with its own composition. It never takes the carbon that the other products leave over.

use forl_unitops::coker::{CokerElementsUmol, CokerStepInput, CokerStepOutput, DelayedCokerL1Card};

fn input(feed_c_umol: i128) -> CokerStepInput {
    CokerStepInput {
        feed_kg_s: 35.0,
        ccr_wt_pct: 20.0,
        fot_k: 769.15,
        drum_pressure_barg: 1.5,
        recycle_frac: 0.10,
        drum_pairs: 2,
        fill_hours: 16,
        step_seconds: 1.0,
        feed_c_umol,
        feed_h_umol: 3_645_800_000,
        feed_s_umol: 38_200_000,
        feed_n_umol: 19_985_000,
    }
}

fn feed_elements(input: &CokerStepInput) -> CokerElementsUmol {
    CokerElementsUmol {
        c: input.feed_c_umol,
        h: input.feed_h_umol,
        s: input.feed_s_umol,
        n: input.feed_n_umol,
    }
}

fn kilograms(e: CokerElementsUmol) -> f64 {
    (12.011 * e.c as f64 + 1.008 * e.h as f64 + 32.06 * e.s as f64 + 14.007 * e.n as f64) * 1e-9
}

/// How far the weighed coke is from the coke that the yield correlation foretells, as a share of the latter.
fn beyond_its_yield(coke: CokerElementsUmol, input: &CokerStepInput, yield_wt_pct: f64) -> f64 {
    kilograms(coke) / (kilograms(feed_elements(input)) * yield_wt_pct / 100.0) - 1.0
}

/// The planted card: gas, naphtha and gas oil stay what they were, and coke is all the rest.
fn remainder_coke(input: &CokerStepInput, others: &CokerStepOutput) -> CokerElementsUmol {
    let feed = feed_elements(input);
    let gone = others.gas.add(others.naphtha).add(others.gas_oil);
    CokerElementsUmol {
        c: feed.c - gone.c,
        h: feed.h - gone.h,
        s: feed.s - gone.s,
        n: feed.n - gone.n,
    }
}

#[test]
fn coke_made_as_the_carbon_remainder_is_caught_by_its_weight() {
    let card = DelayedCokerL1Card::default();
    let usual = input(2_476_800_000);
    let before = card.solve(&usual).unwrap();
    // On the usual feed the planted card cannot be told from the real one.
    assert_eq!(remainder_coke(&usual, &before), before.coke_lump);

    // An analysis with 5 % more carbon, which no other product of the planted card takes.
    let richer = input(2_600_640_000);
    let planted = remainder_coke(&richer, &before);
    assert_eq!(planted.c - before.coke_lump.c, 123_840_000);
    let others = before.gas.add(before.naphtha).add(before.gas_oil);
    assert_eq!(planted.add(others), feed_elements(&richer));

    // Its elements close all the same. The weight gives it away: a tenth more coke than the correlation foretells.
    let after = card.solve(&richer).unwrap();
    assert!(beyond_its_yield(planted, &richer, after.yields_wt_pct.coke) > 0.10);
    for (input, out) in [(&usual, &before), (&richer, &after)] {
        assert_eq!(out.total_elements(), feed_elements(input));
        let beyond = beyond_its_yield(out.coke_lump, input, out.yields_wt_pct.coke);
        assert!(beyond.abs() < 0.01, "{beyond}");
    }

    // In the real card every product takes its share of the added carbon, and coke keeps the share that it had.
    let share =
        |part: CokerElementsUmol, of: &CokerStepInput| part.c as f64 / of.feed_c_umol as f64;
    for (old, new) in [
        (before.coke_lump, after.coke_lump),
        (before.gas, after.gas),
        (before.naphtha, after.naphtha),
        (before.gas_oil, after.gas_oil),
    ] {
        assert!((share(new, &richer) - share(old, &usual)).abs() < 1e-8);
    }
}
