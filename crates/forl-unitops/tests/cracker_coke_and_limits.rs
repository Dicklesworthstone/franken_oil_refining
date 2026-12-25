//! The cracker burns the coke that its kinetics make, refuses when no operating point is left, and keeps to its oxygen and CO box.

use forl_stream::AtomicWeights;
use forl_types::Digest32;
use forl_unitops::fcc::{
    FccError, FccL1Card, FccStepInput, FccStepOutput, FourLumpYields, RegeneratorMode,
    RiserContact, RiserFeed, RiserOutlet,
};

const HYDROGEN_KG_PER_UMOL: f64 = 1.008e-9;

fn atomic_weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("forl.test.fcc.weights.v1", b"CHSNO fixture"),
        &[
            (1, 1_008_000),
            (6, 12_011_000),
            (7, 14_007_000),
            (8, 15_999_000),
            (16, 32_060_000),
        ],
    )
    .unwrap()
}

/// About 40 kg of gas oil in one second.
fn nominal_input() -> FccStepInput {
    FccStepInput {
        steam_kg_s: 2.0,
        steam_inlet_k: 473.15,
        rot_k: 798.15,
        oil_inlet_k: 494.0,
        contact: RiserContact::Seconds(3.0),
        air_inlet_k: 423.15,
        cat_cooler_kw: 0.0,
        step_seconds: 1.0,
        feed_c_umol: 2_864_000_000,
        feed_h_umol: 4_762_000_000,
        feed_s_umol: 18_715_000,
        feed_n_umol: 14_278_000,
        s_to_coke_frac: 0.15,
        n_to_coke_frac: 0.35,
    }
}

/// The riser alone, with the feed of a solved step.
fn riser(
    card: &FccL1Card,
    input: &FccStepInput,
    oil_kg_s: f64,
    cat_to_oil: f64,
    catalyst_k: f64,
) -> RiserOutlet {
    let feed = RiserFeed {
        oil_kg_s,
        oil_k: input.oil_inlet_k,
        steam_kg_s: input.steam_kg_s,
        steam_k: input.steam_inlet_k,
        contact: input.contact,
    };
    card.riser(&feed, cat_to_oil, catalyst_k).unwrap()
}

/// Coke that the claimed operating point burns beyond what the kinetics make there, in kg/s.
fn coke_from_nowhere(
    card: &FccL1Card,
    input: &FccStepInput,
    point: &FccStepOutput,
    burned: f64,
) -> f64 {
    let kinetic = riser(
        card,
        input,
        point.oil_feed_kg_s,
        point.cat_to_oil,
        point.regen_temp_k,
    );
    burned - point.oil_feed_kg_s * kinetic.yields.coke
}

#[test]
fn renormalizing_the_yields_to_the_heat_balance_coke_is_detected() {
    let weights = atomic_weights();
    let input = nominal_input();
    let card = FccL1Card::default();
    let before = card.solve(&input, &weights).unwrap();

    // The regenerator now loses 3 % more of its heat, so at the old operating point it needs 3 % more coke.
    let extra_kw = 0.03 * before.heat_generated_kw;
    let colder = FccL1Card {
        regen_heat_loss_kw: card.regen_heat_loss_kw + extra_kw,
        ..card
    };
    // The planted rule stays where it is, declares the missing coke and scales the other yields down to fit.
    let coke = 1.03 * before.yields.coke;
    let scale = (1.0 - coke) / (1.0 - before.yields.coke);
    let planted = FourLumpYields {
        unconverted_vgo: scale * before.yields.unconverted_vgo,
        gasoline: scale * before.yields.gasoline,
        gas: scale * before.yields.gas,
        coke,
    };
    // Its yields still add up and its heat still balances. Only the liquids have shrunk for no reason.
    let sum = planted.unconverted_vgo + planted.gasoline + planted.gas + planted.coke;
    assert!((sum - 1.0).abs() < 1e-12);
    let supplied = 1.03 * before.heat_generated_kw;
    let demanded = before.heat_removed_kw + extra_kw;
    assert!((supplied / demanded - 1.0).abs() < colder.heat_balance_tol_rel);
    assert!(planted.gasoline < before.yields.gasoline);
    // The kinetics know nothing of the added coke: 3 % of about 40 kg/s times 4.8 %.
    let planted_burn = before.oil_feed_kg_s * planted.coke;
    let invented = coke_from_nowhere(&colder, &input, &before, planted_burn);
    assert!((invented - 0.03 * before.coke_burn_kg_s).abs() < 1e-6);
    assert!(invented > 0.05);

    // The real solve moves the circulation until both cokes agree: within one carbon and four hydrogen atoms a grain.
    let after = colder.solve(&input, &weights).unwrap();
    let burned = after.cat_circulation_kg_s * after.delta_coke_wt_frac;
    assert!(coke_from_nowhere(&colder, &input, &after, burned).abs() < 2e-8);
    assert!(after.yields.coke > before.yields.coke);
    assert!(after.cat_to_oil > before.cat_to_oil);
    assert!(after.regen_temp_k < before.regen_temp_k);
    assert!(after.heat_residual_rel <= colder.heat_balance_tol_rel);
}

#[test]
fn a_feed_that_cannot_carry_the_operating_point_refuses_instead_of_taking_another_trial() {
    let weights = atomic_weights();
    let card = FccL1Card::default();
    let rich = FccStepInput {
        feed_h_umol: 128_000_000,
        ..nominal_input()
    };
    let solved = card.solve(&rich, &weights).unwrap();
    // A tenth less hydrogen than the coke of that operating point holds. The feed loses 0.04 % of its mass, no more.
    let poor = FccStepInput {
        feed_h_umol: solved.burned_coke.h * 9 / 10,
        ..rich
    };
    let hydrogen_kg_s = poor.feed_h_umol as f64 * HYDROGEN_KG_PER_UMOL;
    let hydrogen_in_coke = |cat_to_oil, catalyst_k| {
        let out = riser(&card, &poor, solved.oil_feed_kg_s, cat_to_oil, catalyst_k);
        assert!((out.temperature_k - poor.rot_k).abs() < 0.5, "{out:?}");
        out.yields.coke * solved.oil_feed_kg_s * card.coke_h_mass_frac
    };
    assert!(hydrogen_in_coke(solved.cat_to_oil, solved.regen_temp_k) > 1.05 * hydrogen_kg_s);
    // At 1250 K a separate solve of the same equations needs a catalyst-to-oil ratio of 2.264 for this riser outlet. The
    // coke made there is possible, but it is far too little to keep the catalyst so hot.
    assert!(hydrogen_in_coke(2.264, 1_250.0) < 0.7 * hydrogen_kg_s);

    let error = card.solve(&poor, &weights).unwrap_err();
    assert!(matches!(error, FccError::HeatBalanceUnconverged), "{error}");
    assert_eq!(error.refusal_code(), Some(107));
    assert_eq!(error.raised_by(), "forl-unitops");
}

#[test]
fn a_burn_outside_the_oxygen_and_co_box_is_never_solved() {
    let weights = atomic_weights();
    let solve = |mode| {
        // The other limits are out of the way, so that only the box can refuse.
        let card = FccL1Card {
            mode,
            t_rg_min_k: 800.0,
            t_rg_max_k: 1_250.0,
            max_cat_to_oil: 100.0,
            air_blower_max_kg_s: 1_000.0,
            ..FccL1Card::default()
        };
        card.solve(&nominal_input(), &weights)
    };
    let full = |co_to_co2_ratio, excess_o2_frac| RegeneratorMode::FullBurn {
        co_to_co2_ratio,
        excess_o2_frac,
    };
    let partial = |co_to_co2_ratio| RegeneratorMode::PartialBurn { co_to_co2_ratio };
    for mode in [
        full(0.0001, 0.02),
        full(0.02, 0.02),
        full(0.005, 0.01),
        full(0.005, 0.05),
        partial(0.1),
        partial(0.25),
    ] {
        assert!(solve(mode).is_ok(), "{mode:?}");
    }
    for mode in [
        full(0.000_09, 0.02),
        full(0.021, 0.02),
        full(0.005, 0.009),
        full(0.005, 0.051),
        // Between the two ways to burn lies afterburning, for which the model has nothing.
        full(0.05, 0.02),
        partial(0.05),
        partial(1.51),
    ] {
        let error = solve(mode).unwrap_err();
        assert!(
            matches!(error, FccError::OutsideBox { .. }),
            "{mode:?}: {error}"
        );
        assert_eq!(error.refusal_code(), Some(106));
        assert_eq!(error.raised_by(), "forl-unitops");
    }
    // No number is no place outside the box but a mistake of the caller.
    for mode in [
        partial(f64::NAN),
        full(f64::INFINITY, 0.02),
        full(0.005, f64::NAN),
    ] {
        let error = solve(mode).unwrap_err();
        assert!(
            matches!(error, FccError::InvalidCard { .. }),
            "{mode:?}: {error}"
        );
        assert_eq!(error.refusal_code(), None);
    }
}
