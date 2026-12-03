//! BD-115 acceptance tests for catalytic reformer L1 severity-indexed card and
//! L2 Smith (1959) four-reaction P/N/A kinetics card (§17.8; O-23, H-SP-ENTH, INV-PS-05).

use forl_unitops::reformer_smith::{
    ANCHEYTA_MTHS_TARGET, NOMINAL_REFORMER_DH_KJ_PER_MOL_H2, PnaComposition, ReformerElementsUmol,
    ReformerError, ReformerL1Card, ReformerStepInput, fahrenheit_to_rankine,
    integrate_smith_pna_rk4, smith_rates_rankine,
};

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
fn pinned_oracle_o_23_smith_rates_and_rk4_aromatization() {
    // O-23 (§17.8): at 900 °F (1359.67 °R), K_p1 = 2.1646e5 atm³, k_f1 = 0.095591.
    let t_r = fahrenheit_to_rankine(900.0);
    assert!((t_r - 1359.67).abs() < 1e-12);
    let rates = smith_rates_rankine(t_r);
    assert!(
        (rates.k_p1_atm3 - 2.1646e5).abs() / 2.1646e5 < 1e-3,
        "O-23 K_p1 expected ~2.1646e5, got {}",
        rates.k_p1_atm3
    );
    assert!(
        (rates.k_f1 - 0.095591).abs() / 0.095591 < 1e-3,
        "O-23 k_f1 expected ~0.095591, got {}",
        rates.k_f1
    );
    assert_eq!(rates.k_f3, rates.k_f4);

    // L2 Smith RK4 dehydrogenates naphthenes into aromatics + H2 and boosts RON.
    let res = integrate_smith_pna_rk4(nominal_feed(), 783.15, 6.0, 4.0, 15.0).unwrap();
    assert!(res.out_a > nominal_feed().aromatics);
    assert!(res.out_n < nominal_feed().naphthenes);
    assert!(res.net_h2_mol_per_mol_feed > 0.5);
    assert!(res.estimated_ron > 90.0);
    // Molar balance across carbon-backbone lumps (P + N + A + L_cracked == 1.0).
    let lump_sum = res.out_p + res.out_n + res.out_a + res.light_cracked_mol_per_mol_feed;
    assert!((lump_sum - 1.0).abs() < 1e-9, "lump sum {lump_sum} != 1.0");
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

    // 2. Energy heat within 15% of H-SP-ENTH (+105 kJ/mol H2).
    let rel_dh = (out.dh_kj_per_mol_h2 - NOMINAL_REFORMER_DH_KJ_PER_MOL_H2).abs()
        / NOMINAL_REFORMER_DH_KJ_PER_MOL_H2;
    assert!(rel_dh < 0.15, "H-SP-ENTH relative error {rel_dh} >= 15%");
    assert!(out.reaction_duty_kw > 0.0);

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
