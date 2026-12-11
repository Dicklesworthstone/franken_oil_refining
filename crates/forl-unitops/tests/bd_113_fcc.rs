//! BD-113 acceptance tests for `card:fcc:l1:four-lump@1.0.0`:
//! - Coupled reactor–regenerator heat & coke balance convergence;
//! - Exact integer C, H, S, N, O element closure across riser products + flue gas (FE-35, INV-PS-05);
//! - IOW refusal (110) and air-blower capacity refusal (111);
//! - FullBurn vs PartialBurn regime behavior (R1-agy_1-02);
//! - Pinned oracles O-10 (delta-base) and O-27 (EPA Subpart Y Eq Y-8).

#[path = "support/fcc.rs"]
mod fcc_support;

use fcc_support::atomic_weights;
use forl_stream::{AtomicWeights, InventoryError};
use forl_types::Digest32;
use forl_unitops::fcc::{
    ElementInventoryUmol, FccError, FccL1Card, FccStepInput, RegeneratorMode, delta_base_yield,
    integrate_four_lump_rk4, subpart_y_eq_y8_co2_tonnes,
};

fn nominal_input() -> FccStepInput {
    FccStepInput {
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
    let weights = atomic_weights();
    let out = card.solve(&input, &weights).expect("nominal FCC point must converge");

    // Independently summed CHSN masses: 34,399.504 + 4,800.096 +
    // 600.002900 + 199.991946 grams, for this one-second exact feed.
    assert_eq!(out.feed_mass_fg, 39_999_594_846_000_000_000);
    assert!((out.oil_feed_kg_s - 39.999_594_846).abs() < 1e-12);
    assert_eq!(out.atomic_weights_digest, weights.digest());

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
    let repeat = card.solve(&input, &weights).expect("repeat solve");
    assert_eq!(out, repeat);
}

#[test]
fn fcc_refuses_iow_110_and_air_blower_111_and_supports_partial_burn() {
    let card = FccL1Card::default();
    let weights = atomic_weights();

    // Planted defect 1: ROT above IOW limit refuses 110.
    let mut hot_rot = nominal_input();
    hot_rot.rot_k = 830.0;
    let err = card.solve(&hot_rot, &weights).unwrap_err();
    assert_eq!(err.refusal_code(), Some(110));
    assert_eq!(err.raised_by(), "forl-unitops");

    // Planted defect 2: air blower hard cap exceeded refuses 111.
    let mut small_blower = card.clone();
    small_blower.air_blower_max_kg_s = 5.0;
    let err = small_blower.solve(&nominal_input(), &weights).unwrap_err();
    assert_eq!(err.refusal_code(), Some(111));
    assert!(matches!(err, FccError::CapacityExceeded { .. }));

    // Partial burn emits significantly more CO and runs cooler regen than full burn.
    let full_out = card.solve(&nominal_input(), &weights).unwrap();
    let mut partial_card = card.clone();
    partial_card.mode = RegeneratorMode::PartialBurn {
        co_to_co2_ratio: 0.25,
    };
    // Compare regimes under an explicitly supplied cooler-bed envelope;
    // corrected coke mass need not satisfy the old full-burn defaults.
    partial_card.t_rg_min_k = 850.0;
    partial_card.max_cat_to_oil = 30.0;
    let partial_out = partial_card.solve(&nominal_input(), &weights).unwrap();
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
    let weights = atomic_weights();
    let mut nan_rot = nominal_input();
    nan_rot.rot_k = f64::NAN;
    assert!(matches!(
        card.solve(&nan_rot, &weights),
        Err(FccError::InvalidCard { .. })
    ));

    let mut all_s_coke = nominal_input();
    all_s_coke.s_to_coke_frac = 1.0;
    all_s_coke.feed_s_umol = 100_000;
    let out = card.solve(&all_s_coke, &weights).unwrap();
    assert_eq!(out.hydrocarbon_products.s, 0);
    assert_eq!(out.burned_coke.s, all_s_coke.feed_s_umol);
}

#[test]
fn scaling_inventory_and_duration_preserves_the_operating_point() {
    let card = FccL1Card::default();
    let weights = atomic_weights();
    let input = nominal_input();
    let first = card.solve(&input, &weights).unwrap();
    let mut twice = input.clone();
    twice.step_seconds *= 2.0;
    twice.feed_c_umol *= 2;
    twice.feed_h_umol *= 2;
    twice.feed_s_umol *= 2;
    twice.feed_n_umol *= 2;
    let second = card.solve(&twice, &weights).unwrap();
    assert_eq!(second.feed_mass_fg, 2 * first.feed_mass_fg);
    assert_eq!(second.oil_feed_kg_s, first.oil_feed_kg_s);
    // Integer H quads, CO pairs and O2 grains need not double exactly.
    // Actual atom closure remains exact while solved C1 values have grain-sized shifts.
    assert!((second.yields.coke - first.yields.coke).abs() < 1e-8);
    assert!((second.regen_temp_k - first.regen_temp_k).abs() < 1e-4);
    assert!((second.cat_circulation_kg_s - first.cat_circulation_kg_s).abs() < 1e-3);
    assert!((second.coke_burn_kg_s - first.coke_burn_kg_s).abs() < 1e-7);
    assert!((second.air_required_kg_s - first.air_required_kg_s).abs() < 1e-6);
    assert!((second.heat_generated_kw - first.heat_generated_kw).abs() < 0.01);
    assert_eq!(
        second.hydrocarbon_products.add(second.flue_gas.elements()),
        ElementInventoryUmol {
            c: twice.feed_c_umol, h: twice.feed_h_umol,
            s: twice.feed_s_umol, n: twice.feed_n_umol,
            o: 2 * second.flue_gas.air_o2_in,
        },
    );
}

#[test]
fn spreading_fixed_material_over_twice_the_time_halves_thermal_rates() {
    // A supplied development envelope isolates rate scaling: no fixed heat
    // loss, cooler duty or independently supplied dispersion-steam flow.
    let mut card = FccL1Card::default();
    card.regen_heat_loss_kw = 0.0;
    card.t_rg_min_k = 848.15;
    card.t_rg_max_k = 1250.0;
    card.max_cat_to_oil = 100.0;
    let weights = atomic_weights();
    let mut input = nominal_input();
    input.steam_kg_s = 0.0;
    let first = card.solve(&input, &weights).unwrap();
    input.step_seconds = 2.0;
    let second = card.solve(&input, &weights).unwrap();
    assert_eq!(second.feed_mass_fg, first.feed_mass_fg);
    assert_eq!(2.0 * second.oil_feed_kg_s, first.oil_feed_kg_s);
    assert_eq!(second.yields, first.yields);
    assert_eq!(second.burned_coke, first.burned_coke);
    assert_eq!(second.flue_gas, first.flue_gas);
    assert_eq!(2.0 * second.coke_burn_kg_s, first.coke_burn_kg_s);
    assert_eq!(2.0 * second.heat_generated_kw, first.heat_generated_kw);
    assert_eq!(2.0 * second.air_required_kg_s, first.air_required_kg_s);
}

#[test]
fn weight_provenance_changes_without_relabeling_the_physical_inventory() {
    let weights = atomic_weights();
    let other_edition = AtomicWeights::new(
        Digest32::of("forl.test.fcc.weights.v1", b"different supplied edition"),
        &[(1, 1_008_000), (6, 12_011_000), (7, 14_007_000),
          (8, 15_999_000), (16, 32_060_000)],
    ).unwrap();
    let card = FccL1Card::default();
    let first = card.solve(&nominal_input(), &weights).unwrap();
    let second = card.solve(&nominal_input(), &other_edition).unwrap();
    assert_ne!(second.atomic_weights_digest, first.atomic_weights_digest);
    assert_eq!(second.feed_mass_fg, first.feed_mass_fg);
    assert_eq!(second.yields, first.yields);
    assert_eq!(second.heat_generated_kw, first.heat_generated_kw);
    assert_eq!(second.flue_gas, first.flue_gas);
}

#[test]
fn missing_weights_and_both_exact_mass_overflows_refuse() {
    let card = FccL1Card::default();
    let missing_sulfur = AtomicWeights::new(
        Digest32::of("forl.test.fcc.weights.v1", b"missing sulfur"),
        &[(1, 1_008_000), (6, 12_011_000), (7, 14_007_000), (8, 15_999_000)],
    ).unwrap();
    assert!(matches!(card.solve(&nominal_input(), &missing_sulfur),
        Err(FccError::Inventory(InventoryError::MissingWeight(16)))));
    let weights = atomic_weights();
    for carbon in [i128::MAX, i128::MAX / 1000] {
        let mut input = nominal_input();
        input.feed_c_umol = carbon;
        let error = card.solve(&input, &weights).unwrap_err();
        assert_eq!(error.refusal_code(), Some(102));
        assert!(matches!(error, FccError::Inventory(InventoryError::Overflow)));
    }
}

#[test]
fn invalid_durations_and_unrepresentable_mass_rates_refuse() {
    let card = FccL1Card::default();
    let weights = atomic_weights();
    for seconds in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::MIN_POSITIVE] {
        let mut input = nominal_input();
        input.step_seconds = seconds;
        assert!(matches!(card.solve(&input, &weights), Err(FccError::InvalidCard { .. })));
    }
}

#[test]
fn material_coke_mass_heat_and_air_are_one_coupled_burn() {
    let input = nominal_input();
    let weights = atomic_weights();
    let card = FccL1Card::default();
    let out = card.solve(&input, &weights).unwrap();
    let atoms = out.burned_coke;
    // Independent reconstruction from the supplied test weight edition.
    let mass = (12.011 * atoms.c as f64
        + 1.008 * atoms.h as f64
        + 32.06 * atoms.s as f64
        + 14.007 * atoms.n as f64)
        * 1e-9;
    assert!((out.coke_burn_kg_s - mass / input.step_seconds).abs() < 1e-12);
    assert!(
        (mass - out.oil_feed_kg_s * out.yields.coke * input.step_seconds).abs() < 2e-8,
        "kinetic coke and actual element mass diverged"
    );
    assert!(
        (out.cat_circulation_kg_s * out.delta_coke_wt_frac - out.coke_burn_kg_s).abs() < 1e-12
    );

    let flue = out.flue_gas;
    let expected_heat = (flue.co2 as f64 * 12.011e-9 * 32_760.0
        + flue.co as f64 * 12.011e-9 * 9_200.0
        + atoms.h as f64 * 1.008e-9 * 119_900.0)
        / input.step_seconds;
    assert!((out.heat_generated_kw - expected_heat).abs() < 1e-8);
    let oxygen = flue.co2 + flue.co / 2 + flue.h2o / 2 + flue.so2 + flue.o2_excess;
    assert_eq!(flue.air_o2_in, oxygen);
    let expected_air = oxygen as f64 * 31.998e-9 / input.step_seconds / 0.232;
    assert!((out.air_required_kg_s - expected_air).abs() < 1e-12);

    let removed = expected_air * card.cp_air_kj_kg_k * (out.regen_temp_k - input.air_inlet_k)
        + out.oil_feed_kg_s * card.oil_heat_demand_kj_kg
        + input.steam_kg_s * card.cp_steam_kj_kg_k * (input.rot_k - input.steam_inlet_k)
        + input.cat_cooler_kw
        + card.regen_heat_loss_kw;
    assert!((removed - expected_heat).abs() / expected_heat < card.heat_balance_tol_rel);
    let yields = integrate_four_lump_rk4(
        &card.kinetics,
        input.rot_k,
        input.residence_s,
        out.delta_coke_wt_frac,
    );
    assert!((yields.coke - out.yields.coke).abs() < 1e-7);
}

#[test]
fn missing_atoms_cannot_supply_phantom_heat() {
    let card = FccL1Card::default();
    let weights = atomic_weights();
    let mut hydrogen_starved = nominal_input();
    hydrogen_starved.feed_h_umol = 4;
    let error = card.solve(&hydrogen_starved, &weights).unwrap_err();
    assert!(matches!(error, FccError::MaterialInfeasible { .. }));
    assert_eq!(error.refusal_code(), Some(108));

    let mut sulfur_overloaded = nominal_input();
    sulfur_overloaded.feed_s_umol = 4_000_000_000;
    sulfur_overloaded.s_to_coke_frac = 1.0;
    assert!(matches!(
        card.solve(&sulfur_overloaded, &weights),
        Err(FccError::MaterialInfeasible { .. })
    ));
}

#[test]
fn infeasible_trial_endpoint_does_not_hide_a_materially_feasible_heat_root() {
    let card = FccL1Card::default();
    let weights = atomic_weights();
    let mut input = nominal_input();
    // At ROT+50 K the kinetic H demand exceeds this inventory, while the
    // coupled root near 959 K burns less H and is inside the DEFAULT envelope.
    input.feed_h_umol = 128_000_000;
    let out = card.solve(&input, &weights).expect("search the feasible trial domain");
    assert!((950.0..970.0).contains(&out.regen_temp_k));
    assert!(out.burned_coke.h <= input.feed_h_umol);
    assert!(out.hydrocarbon_products.h >= 0);
    assert!(out.heat_residual_rel <= card.heat_balance_tol_rel);
    let exact_mass_fg = out.burned_coke.mass_fg(&weights).unwrap();
    assert!((out.coke_burn_kg_s - exact_mass_fg as f64 / 1e18).abs() < 1e-12);
    assert_eq!(
        out.hydrocarbon_products.add(out.flue_gas.elements()),
        ElementInventoryUmol {
            c: input.feed_c_umol,
            h: input.feed_h_umol,
            s: input.feed_s_umol,
            n: input.feed_n_umol,
            o: 2 * out.flue_gas.air_o2_in,
        }
    );
}

#[test]
fn air_capacity_uses_the_same_oxygen_that_leaves_in_flue_species() {
    let input = nominal_input();
    let weights = atomic_weights();
    let mut card = FccL1Card::default();
    let out = card.solve(&input, &weights).unwrap();
    card.air_blower_max_kg_s = out.air_required_kg_s;
    assert_eq!(card.solve(&input, &weights).unwrap(), out);
    card.air_blower_max_kg_s -= 1e-6;
    assert!(matches!(
        card.solve(&input, &weights),
        Err(FccError::CapacityExceeded { .. })
    ));
}

#[test]
fn invalid_kinetics_and_kelvin_limits_refuse() {
    let input = nominal_input();
    let weights = atomic_weights();
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let mut card = FccL1Card::default();
        card.kinetics.k14_0 = bad;
        assert!(matches!(card.solve(&input, &weights), Err(FccError::InvalidCard { .. })));
        let mut card = FccL1Card::default();
        card.kinetics.e14_j_mol = bad;
        assert!(matches!(card.solve(&input, &weights), Err(FccError::InvalidCard { .. })));
    }
    let mut card = FccL1Card::default();
    card.t_rg_min_k = -1.0;
    assert!(matches!(card.solve(&input, &weights), Err(FccError::InvalidCard { .. })));
    let mut card = FccL1Card::default();
    card.kinetics.k14_0 = f64::MAX;
    card.kinetics.e14_j_mol = 0.0;
    assert!(matches!(card.solve(&input, &weights), Err(FccError::HeatBalanceUnconverged)));
}
