//! BD-115 acceptance tests for the reformer's severity card (L1) and Smith's constants of 1959 (L2; plan §17.8, O-23,
//! INV-PS-05). `plant_reformer.rs` runs the L2 law in the beds of two working units.

use forl_unitops::reformer::severity::{
    ANCHEYTA_MTHS_TARGET, PnaComposition, REACTION_HEAT_KJ_PER_MOL_H2, ReformerElementsUmol,
    ReformerError, ReformerL1Card, ReformerStepInput,
};
use forl_unitops::reformer::train::SmithRates;

fn nominal_feed() -> PnaComposition {
    PnaComposition {
        paraffins: 0.45,
        naphthenes: 0.40,
        aromatics: 0.15,
    }
}

fn nominal_input() -> ReformerStepInput {
    ReformerStepInput {
        feed_bbl_per_day: 30_000.0,
        feed_pna: nominal_feed(),
        feed_sulfur_ppmw: 0.10,
        ron_target: 100.0,
        pressure_bar: 6.0,
        h2_hc_ratio: 4.0,
        catalyst_activity: 0.95,
        step_seconds: 1.0,
        // ~35 kg/s heavy naphtha step (~85.5 wt% C, ~14.5 wt% H)
        feed_c_umol: 2_491_000_000,
        feed_h_umol: 5_034_000_000,
    }
}

#[test]
fn pinned_oracle_o_23_smith_rates() {
    // O-23 (§17.8): at 900 °F (1359.67 °R), K_p1 = 2.1646e5 atm³, k_f1 = 0.095591.
    let rates = SmithRates::at_rankine(1359.67);
    for (found, pinned) in [
        (rates.aromatic_equilibrium, 2.1646e5),
        (rates.dehydrogenation, 0.095591),
    ] {
        assert!((found / pinned - 1.0).abs() < 1e-4, "{found} {pinned}");
    }
}

#[test]
fn l1_reformer_closes_exact_elements_monotonic_in_ron_and_n2a() {
    let card = ReformerL1Card::default();
    let input = nominal_input();
    let out = card.solve(&input).expect("nominal reformer step converges");

    // 1. Exact i128 C and H element conservation across reformate + LPG + H2 + catalyst coke holdup.
    let expected = ReformerElementsUmol {
        c: input.feed_c_umol,
        h: input.feed_h_umol,
    };
    assert_eq!(out.total_elements(), expected);
    assert!(out.h2_make_umol_h2 > 0);
    assert!(out.catalyst_coke_holdup.c > 0);
    assert_eq!(out.next_mths_target, ANCHEYTA_MTHS_TARGET);

    // 2. The duty is the hydrogen made times the heat of making it; the step lasts one second.
    let mol_h2 = out.h2_make_umol_h2 as f64 * 1e-6;
    let duty = mol_h2 * REACTION_HEAT_KJ_PER_MOL_H2;
    assert!((out.reaction_duty_kw / duty - 1.0).abs() < 1e-12);

    // 3. Monotonicity with severity (RON 96 -> 102): H2 make & WAIT increase, C5+ decreases.
    let mut low_ron = input.clone();
    low_ron.ron_target = 96.0;
    let mut high_ron = input.clone();
    high_ron.ron_target = 102.0;
    let o_low = card.solve(&low_ron).unwrap();
    let o_high = card.solve(&high_ron).unwrap();
    assert!(o_high.h2_scf_per_bbl > o_low.h2_scf_per_bbl);
    assert!(o_high.h2_make_umol_h2 > o_low.h2_make_umol_h2);
    assert!(o_high.wait_k > o_low.wait_k);
    assert!(o_high.c5_plus_mass_frac < o_low.c5_plus_mass_frac);

    // 4. Monotonicity with feed N + 2A: richer naphthenic/aromatic feed yields more H2.
    let mut lean = input.clone();
    lean.feed_pna = PnaComposition {
        paraffins: 0.70,
        naphthenes: 0.20,
        aromatics: 0.10,
    };
    let mut rich = input.clone();
    rich.feed_pna = PnaComposition {
        paraffins: 0.25,
        naphthenes: 0.55,
        aromatics: 0.20,
    };
    assert!(card.solve(&rich).unwrap().h2_scf_per_bbl > card.solve(&lean).unwrap().h2_scf_per_bbl);
}

#[test]
fn l1_reformer_refuses_110_iow_and_111_capacity() {
    let card = ReformerL1Card::default();

    // Planted defect 1: feed sulfur >= 0.5 ppm refuses 110.
    let mut sour = nominal_input();
    sour.feed_sulfur_ppmw = 1.2;
    let err = card.solve(&sour).unwrap_err();
    assert_eq!(err.refusal_code(), Some(110));
    assert_eq!(err.raised_by(), "forl-unitops");

    // Planted defect 2: RON target above 104 refuses 110.
    let mut over_ron = nominal_input();
    over_ron.ron_target = 106.0;
    assert_eq!(card.solve(&over_ron).unwrap_err().refusal_code(), Some(110));

    // Planted defect 3: furnace duty cap exceeded refuses 111.
    let mut small_furnace = card.clone();
    small_furnace.max_furnace_duty_kw = 1_000.0;
    let err = small_furnace.solve(&nominal_input()).unwrap_err();
    assert_eq!(err.refusal_code(), Some(111));
    assert!(matches!(err, ReformerError::CapacityExceeded { .. }));

    // Planted defect 4: CCR regen capacity exceeded refuses 111.
    let mut small_regen = card.clone();
    small_regen.max_coke_regen_umol_c_s = 100;
    assert_eq!(
        small_regen
            .solve(&nominal_input())
            .unwrap_err()
            .refusal_code(),
        Some(111)
    );

    // Regression: NaN or negative feed sulfur never bypasses IOW check.
    let mut nan_s = nominal_input();
    nan_s.feed_sulfur_ppmw = f64::NAN;
    assert!(matches!(
        card.solve(&nan_s),
        Err(ReformerError::InvalidCard { .. })
    ));
    let mut neg_s = nominal_input();
    neg_s.feed_sulfur_ppmw = -0.1;
    assert!(matches!(
        card.solve(&neg_s),
        Err(ReformerError::InvalidCard { .. })
    ));
}
