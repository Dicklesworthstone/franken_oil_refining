//! BD-113 acceptance tests for `card:fcc:l1:four-lump@1.0.0`:
//! - Coupled reactor–regenerator heat & coke balance convergence;
//! - Exact integer C, H, S, N, O element closure across riser products + flue gas (FE-35, INV-PS-05);
//! - IOW refusal (110) and air-blower capacity refusal (111);
//! - FullBurn vs PartialBurn regime behavior (R1-agy_1-02);
//! - Pinned oracles O-10 (delta-base) and O-27 (EPA Subpart Y Eq Y-8).

use forl_unitops::fcc::{
    ElementInventoryUmol, FccError, FccL1Card, FccStepInput, RegeneratorMode, delta_base_yield,
    integrate_four_lump_rk4, subpart_y_eq_y8_co2_tonnes,
};

fn nominal_input() -> FccStepInput {
    FccStepInput {
        oil_feed_kg_s: 40.0,
        steam_kg_s: 2.0,
        steam_inlet_k: 473.15,
        rot_k: 798.15, // 525 °C
        residence_s: 3.0,
        air_inlet_k: 423.15,
        cat_cooler_kw: 0.0,
        step_seconds: 1.0,
        // Exact integer element moles for ~40 kg/s VGO step (~86 wt% C, ~12 wt% H, ~1.5 wt% S, ~0.5 wt% N)
        feed_c_umol: 2_864_000_000,
        feed_h_umol: 4_762_000_000,
        feed_s_umol: 18_715_000,
        feed_n_umol: 14_278_000,
        s_to_coke_frac: 0.15,
        n_to_coke_frac: 0.35,
    }
}

#[test]
fn coupled_fcc_solve_closes_heat_and_exact_integer_elements() {
    let card = FccL1Card::default();
    let input = nominal_input();
    let out = card.solve(&input).expect("nominal FCC point must converge");

    // 1. Four-lump mass-fraction conservation (y1 + y2 + y3 + y4 == 1.0).
    let y_sum = out.yields.unconverted_vgo + out.yields.gasoline + out.yields.gas + out.yields.coke;
    assert!((y_sum - 1.0).abs() < 1e-12, "yield sum {y_sum} != 1.0");
    assert!(out.yields.gasoline > 0.30 && out.yields.coke > 0.02 && out.yields.coke < 0.12);

    // 2. Physical magnitudes within RR6 §4.1 operating ranges.
    assert!(
        (933.15..=1033.15).contains(&out.regen_temp_k),
        "T_rg {} K out of expected band",
        out.regen_temp_k
    );
    assert!(
        (3.0..=10.0).contains(&out.cat_to_oil),
        "C/O {} out of expected band",
        out.cat_to_oil
    );
    assert!(
        out.heat_residual_rel < 1e-6,
        "heat residual {} too large",
        out.heat_residual_rel
    );

    // 3. EXACT integer element closure (C, H, S, N, O) across feed + air == products + flue gas!
    let total_in = ElementInventoryUmol {
        c: input.feed_c_umol,
        h: input.feed_h_umol,
        s: input.feed_s_umol,
        n: input.feed_n_umol,
        o: 2 * out.flue_gas.air_o2_in,
    };
    let total_out = out.hydrocarbon_products.add(out.flue_gas.elements());
    assert_eq!(total_in, total_out, "FCC element conservation violated!");
    assert!(out.flue_gas.co2 > out.flue_gas.co * 100);
    assert!(out.flue_gas.so2 > 0);

    // 4. Determinism: identical inputs yield bit-identical yields and integer inventories.
    let repeat = card.solve(&input).expect("repeat solve");
    assert_eq!(out, repeat);
}

#[test]
fn fcc_refuses_iow_110_and_air_blower_111_and_supports_partial_burn() {
    let card = FccL1Card::default();

    // Planted defect 1: ROT above IOW limit refuses 110.
    let mut hot_rot = nominal_input();
    hot_rot.rot_k = 830.0;
    let err = card.solve(&hot_rot).unwrap_err();
    assert_eq!(err.refusal_code(), Some(110));
    assert_eq!(err.raised_by(), "forl-unitops");

    // Planted defect 2: air blower hard cap exceeded refuses 111.
    let mut small_blower = card.clone();
    small_blower.air_blower_max_kg_s = 5.0;
    let err = small_blower.solve(&nominal_input()).unwrap_err();
    assert_eq!(err.refusal_code(), Some(111));
    assert!(matches!(err, FccError::CapacityExceeded { .. }));

    // Partial burn emits significantly more CO and runs cooler regen than full burn.
    let full_out = card.solve(&nominal_input()).unwrap();
    let mut partial_card = card.clone();
    partial_card.mode = RegeneratorMode::PartialBurn {
        co_to_co2_ratio: 0.25,
    };
    let partial_out = partial_card.solve(&nominal_input()).unwrap();
    assert!(partial_out.flue_gas.co > full_out.flue_gas.co * 20);
    assert!(partial_out.regen_temp_k < full_out.regen_temp_k);
}

#[test]
fn pinned_oracles_o_10_and_o_27_and_rk4_monotonicity() {
    // O-10 (Jechura delta-base): base 8.1, d(Kw)=1.0 @ 1.0, d(API)=3.6 @ 0.5 -> 10.9.
    let y = delta_base_yield(8.1, &[(1.0, 1.0), (3.6, 0.5)]);
    assert!((y - 10.9).abs() < 1e-12, "O-10 expected 10.9, got {y}");

    // O-27 (EPA Subpart Y Eq Y-8): 10 MMbbl/yr * 7.3 * 0.001 * 0.94 * 44/12 = 251,606.67 -> 251,607 t.
    let co2_t = subpart_y_eq_y8_co2_tonnes(10_000_000.0, 7.3, 0.94);
    assert!(
        (co2_t - 251_606.666_666_7).abs() < 1e-3,
        "O-27 expected ~251606.67, got {co2_t}"
    );
    assert_eq!(co2_t.round() as u64, 251_607);

    // Higher ROT increases conversion (lower unconverted VGO) at fixed delta coke.
    let kin = FccL1Card::default().kinetics;
    let y_low = integrate_four_lump_rk4(&kin, 780.0, 3.0, 0.008);
    let y_high = integrate_four_lump_rk4(&kin, 810.0, 3.0, 0.008);
    assert!(y_high.unconverted_vgo < y_low.unconverted_vgo);

    // Regression: NaN inputs never bypass IOW/validation; 100% sulfur-to-coke leaves zero hc_s.
    let card = FccL1Card::default();
    let mut nan_rot = nominal_input();
    nan_rot.rot_k = f64::NAN;
    assert!(matches!(
        card.solve(&nan_rot),
        Err(FccError::InvalidCard { .. })
    ));

    let mut all_s_coke = nominal_input();
    all_s_coke.s_to_coke_frac = 1.0;
    let out = card.solve(&all_s_coke).unwrap();
    assert_eq!(out.hydrocarbon_products.s, 0);
    assert_eq!(out.burned_coke.s, all_s_coke.feed_s_umol);
}
