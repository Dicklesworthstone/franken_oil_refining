//! BD-113 acceptance tests for `card:fcc:l1:four-lump@3.0.0`:
//! - Coupled reactor–regenerator heat & coke balance convergence;
//! - Exact integer C, H, S, N, O element closure across riser products + flue gas (FE-35, INV-PS-05);
//! - IOW refusal (110) and air-blower capacity refusal (111);
//! - FullBurn vs PartialBurn regime behavior (R1-agy_1-02);
//! - Pinned oracles O-10 (delta-base) and O-27 (EPA Subpart Y Eq Y-8).

#[path = "support/fcc.rs"]
mod fcc_support;

use fcc_support::atomic_weights;
use forl_stream::{AtomicWeights, ElementInventory, InventoryError};
use forl_thermo_bridge::gas::GasData;
use forl_types::Digest32;
use forl_unitops::fcc::{
    DH_C_TO_CO_MJ_KG, DH_C_TO_CO2_MJ_KG, DH_H_TO_H2O_MJ_KG, ElementInventoryUmol, FccError,
    FccL1Card, FccStepInput, FccStepOutput, RegeneratorMode, RiserContact, RiserFeed,
    delta_base_yield, subpart_y_eq_y8_co2_tonnes,
};

fn exact_mass(elements: ElementInventoryUmol, weights: &AtomicWeights) -> i128 {
    let mut inventory = ElementInventory::default();
    for (z, amount) in [
        (6usize, elements.c),
        (1, elements.h),
        (16, elements.s),
        (7, elements.n),
        (8, elements.o),
    ] {
        inventory.atoms_nmol[z] = amount.checked_mul(1000).unwrap();
    }
    weights.mass_fg(&inventory).unwrap()
}

fn within_solve_tolerance(left: f64, right: f64, tolerance: f64) {
    assert!(
        (left - right).abs() <= tolerance * left.abs().max(right.abs()).max(1.0),
        "{left} differs from {right} beyond the declared solve tolerance {tolerance}"
    );
}

fn nominal_input() -> FccStepInput {
    FccStepInput {
        steam_kg_s: 2.0,
        steam_inlet_k: 473.15,
        rot_k: 798.15, // 525 °C
        oil_inlet_k: 494.0,
        contact: RiserContact::Seconds(3.0),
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

fn riser_feed(input: &FccStepInput, out: &FccStepOutput) -> RiserFeed {
    RiserFeed {
        oil_kg_s: out.oil_feed_kg_s,
        oil_k: input.oil_inlet_k,
        steam_kg_s: input.steam_kg_s,
        steam_k: input.steam_inlet_k,
        contact: input.contact,
    }
}

/// The riser run again at the solved circulation and regenerator temperature.
fn replay(card: &FccL1Card, input: &FccStepInput, out: &FccStepOutput) {
    let riser = card
        .riser(&riser_feed(input, out), out.cat_to_oil, out.regen_temp_k)
        .unwrap();
    assert_eq!(riser.yields, out.yields);
    assert!((riser.temperature_k - input.rot_k).abs() < 1e-8);
}

#[test]
fn coupled_fcc_solve_closes_heat_and_exact_integer_elements() {
    let card = FccL1Card::default();
    let input = nominal_input();
    let weights = atomic_weights();
    let out = card
        .solve(&input, &weights)
        .expect("nominal FCC point must converge");

    // Independently summed CHSN masses: 34,399.504 + 4,800.096 +
    // 600.002900 + 199.991946 grams, for this one-second exact feed.
    assert_eq!(out.feed_mass_fg, 39_999_594_846_000_000_000);
    assert!((out.oil_feed_kg_s - 39.999_594_846).abs() < 1e-12);
    assert_eq!(out.atomic_weights_digest, weights.digest());

    // 1. Four-lump mass-fraction conservation (y1 + y2 + y3 + y4 == 1.0).
    let y_sum = out.yields.unconverted_vgo + out.yields.gasoline + out.yields.gas + out.yields.coke;
    assert!((y_sum - 1.0).abs() < 1e-12, "yield sum {y_sum} != 1.0");
    assert!(out.yields.gasoline > 0.30 && out.yields.coke > 0.02 && out.yields.coke < 0.12);

    // 2. Physical magnitudes near the operating ranges the plan gives (§17.3).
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

    // Longer contact cokes more, and full burn then overheats the regenerator.
    let mut long = nominal_input();
    long.contact = RiserContact::Seconds(5.0);
    assert!(matches!(
        card.solve(&long, &weights),
        Err(FccError::OutsideEnvelopeOrIow { .. })
    ));

    // At one operating point partial burn emits more CO and runs cooler than full burn.
    let partial_card = FccL1Card {
        mode: RegeneratorMode::PartialBurn {
            co_to_co2_ratio: 0.25,
        },
        ..card.clone()
    };
    let full_out = card.solve(&nominal_input(), &weights).unwrap();
    let partial_out = partial_card.solve(&nominal_input(), &weights).unwrap();
    assert!(partial_out.flue_gas.co > full_out.flue_gas.co * 20);
    assert!(partial_out.regen_temp_k < full_out.regen_temp_k);
}

#[test]
fn pinned_oracles_o_10_and_o_27_and_severity() {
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

    // A hotter riser outlet cracks more of the gas oil.
    let card = FccL1Card::default();
    let weights = atomic_weights();
    let unconverted = |rot_k| {
        let mut input = nominal_input();
        input.rot_k = rot_k;
        card.solve(&input, &weights).unwrap().yields.unconverted_vgo
    };
    assert!(unconverted(803.15) < unconverted(788.15));

    // Regression: NaN inputs never bypass IOW/validation; 100% sulfur-to-coke leaves zero hc_s.
    let mut nan_rot = nominal_input();
    nan_rot.rot_k = f64::NAN;
    assert!(matches!(
        card.solve(&nan_rot, &weights),
        Err(FccError::InvalidCard { .. })
    ));

    let mut all_s_coke = nominal_input();
    // A smaller supplied sulfur account is feasible even when all of it goes
    // to coke. It is the actual mass, not just its partition fraction, that
    // competes with carbon and hydrogen within the kinetic coke target.
    all_s_coke.feed_s_umol = 1_000_000;
    all_s_coke.s_to_coke_frac = 1.0;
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
    // Different step sizes can place a coke atom on opposite sides of one
    // integer grain. Exact material closure still holds; the intensive solve
    // agrees within its declared numerical tolerance.
    for (first, second) in [
        (first.yields.coke, second.yields.coke),
        (first.yields.gasoline, second.yields.gasoline),
        (first.regen_temp_k, second.regen_temp_k),
        (first.cat_circulation_kg_s, second.cat_circulation_kg_s),
        (first.coke_burn_kg_s, second.coke_burn_kg_s),
        (first.air_required_kg_s, second.air_required_kg_s),
        (first.heat_generated_kw, second.heat_generated_kw),
    ] {
        within_solve_tolerance(first, second, card.heat_balance_tol_rel);
    }
    assert_eq!(
        second.hydrocarbon_products.add(second.flue_gas.elements()),
        ElementInventoryUmol {
            c: twice.feed_c_umol,
            h: twice.feed_h_umol,
            s: twice.feed_s_umol,
            n: twice.feed_n_umol,
            o: 2 * second.flue_gas.air_o2_in,
        },
    );
}

#[test]
fn spreading_fixed_material_over_twice_the_time_halves_thermal_rates() {
    // A supplied development envelope isolates rate scaling: no fixed heat
    // loss, cooler duty or independently supplied dispersion-steam flow.
    let card = FccL1Card {
        regen_heat_loss_kw: 0.0,
        t_rg_min_k: 848.15,
        t_rg_max_k: 1250.0,
        max_cat_to_oil: 100.0,
        ..FccL1Card::default()
    };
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
        &[
            (1, 1_008_000),
            (6, 12_011_000),
            (7, 14_007_000),
            (8, 15_999_000),
            (16, 32_060_000),
        ],
    )
    .unwrap();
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
        &[
            (1, 1_008_000),
            (6, 12_011_000),
            (7, 14_007_000),
            (8, 15_999_000),
        ],
    )
    .unwrap();
    assert!(matches!(
        card.solve(&nominal_input(), &missing_sulfur),
        Err(FccError::Inventory(InventoryError::MissingWeight(16)))
    ));
    let weights = atomic_weights();
    for carbon in [i128::MAX, i128::MAX / 1000] {
        let mut input = nominal_input();
        input.feed_c_umol = carbon;
        let error = card.solve(&input, &weights).unwrap_err();
        assert_eq!(error.refusal_code(), Some(102));
        assert!(matches!(
            error,
            FccError::Inventory(InventoryError::Overflow)
        ));
    }
}

#[test]
fn invalid_durations_and_unrepresentable_mass_rates_refuse() {
    let card = FccL1Card::default();
    let weights = atomic_weights();
    for seconds in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::MIN_POSITIVE] {
        let mut input = nominal_input();
        input.step_seconds = seconds;
        assert!(matches!(
            card.solve(&input, &weights),
            Err(FccError::InvalidCard { .. })
        ));
    }
}

#[test]
fn realized_coke_and_oxygen_independently_explain_the_reported_rates_and_heat() {
    let weights = atomic_weights();
    for mode in [
        RegeneratorMode::FullBurn {
            co_to_co2_ratio: 0.005,
            excess_o2_frac: 0.02,
        },
        RegeneratorMode::PartialBurn {
            co_to_co2_ratio: 0.25,
        },
    ] {
        let card = FccL1Card {
            mode,
            ..FccL1Card::default()
        };
        let input = nominal_input();
        let out = card.solve(&input, &weights).unwrap();
        let coke_mass = exact_mass(out.burned_coke, &weights);
        assert_eq!(out.coke_mass_fg, coke_mass);
        assert_eq!(
            exact_mass(out.hydrocarbon_products, &weights) + coke_mass,
            out.feed_mass_fg
        );
        within_solve_tolerance(
            out.coke_burn_kg_s,
            coke_mass as f64 / 1e18 / input.step_seconds,
            1e-12,
        );

        // The kinetic target is fixed before atom quantization. Unrepresented
        // mass stays in hydrocarbons and cannot become free heat or carbon.
        let mass_loss = out
            .kinetic_coke_target_floor_fg
            .checked_sub(coke_mass)
            .unwrap();
        let grain_bound = exact_mass(
            ElementInventoryUmol {
                c: 1,
                h: 4,
                ..ElementInventoryUmol::default()
            },
            &weights,
        );
        assert!(mass_loss >= 0 && mass_loss < grain_bound);
        assert_eq!(out.coke_mass_residual_fg, mass_loss as f64);
        assert!(out.coke_mass_quantization_bound_fg >= grain_bound as f64);
        within_solve_tolerance(
            out.coke_burn_kg_s,
            out.cat_circulation_kg_s * out.delta_coke_wt_frac,
            1e-12,
        );

        let carbon_to_co2 = exact_mass(
            ElementInventoryUmol {
                c: out.flue_gas.co2,
                ..ElementInventoryUmol::default()
            },
            &weights,
        ) as f64
            / 1e18;
        let carbon_to_co = exact_mass(
            ElementInventoryUmol {
                c: out.flue_gas.co,
                ..ElementInventoryUmol::default()
            },
            &weights,
        ) as f64
            / 1e18;
        let burned_hydrogen = exact_mass(
            ElementInventoryUmol {
                h: 2 * out.flue_gas.h2o,
                ..ElementInventoryUmol::default()
            },
            &weights,
        ) as f64
            / 1e18;
        let generated_kw = 1000.0
            * (carbon_to_co2 * DH_C_TO_CO2_MJ_KG
                + carbon_to_co * DH_C_TO_CO_MJ_KG
                + burned_hydrogen * DH_H_TO_H2O_MJ_KG)
            / input.step_seconds;
        within_solve_tolerance(out.heat_generated_kw, generated_kw, 1e-12);

        let oxygen = exact_mass(
            ElementInventoryUmol {
                o: 2 * out.flue_gas.air_o2_in,
                ..ElementInventoryUmol::default()
            },
            &weights,
        );
        assert_eq!(out.air_oxygen_mass_fg, oxygen);
        within_solve_tolerance(
            out.air_required_kg_s,
            oxygen as f64 / 1e18 / input.step_seconds / card.air_oxygen_mass_frac,
            1e-12,
        );
        assert!(out.heat_residual_rel <= card.heat_balance_tol_rel);
        assert_eq!(
            out.hydrocarbon_products.add(out.burned_coke),
            ElementInventoryUmol {
                c: input.feed_c_umol,
                h: input.feed_h_umol,
                s: input.feed_s_umol,
                n: input.feed_n_umol,
                o: 0,
            }
        );
    }
}

#[test]
fn oxygen_weights_and_impossible_coke_composition_cannot_be_ignored() {
    let card = FccL1Card::default();
    let without_oxygen = AtomicWeights::new(
        Digest32::of("forl.test.fcc.weights.v1", b"no oxygen"),
        &[
            (1, 1_008_000),
            (6, 12_011_000),
            (7, 14_007_000),
            (16, 32_060_000),
        ],
    )
    .unwrap();
    assert!(matches!(
        card.solve(&nominal_input(), &without_oxygen),
        Err(FccError::Inventory(InventoryError::MissingWeight(8)))
    ));
    let weights = atomic_weights();
    let mut starved = nominal_input();
    starved.feed_h_umol = 1;
    assert!(
        card.solve(&starved, &weights).is_err(),
        "the declared coke hydrogen cannot be silently clamped to available feed"
    );
    let mut sulfur_heavy = nominal_input();
    sulfur_heavy.s_to_coke_frac = 1.0;
    assert!(
        card.solve(&sulfur_heavy, &weights).is_err(),
        "sulfur occupies real coke mass and cannot coexist with the old fictitious carbon heat"
    );
}

#[test]
fn invalid_kinetics_and_air_composition_are_rejected_before_solving() {
    let weights = atomic_weights();
    for value in [f64::NAN, f64::INFINITY, -1.0] {
        for field in 0..17 {
            let mut card = FccL1Card::default();
            let k = &mut card.kinetics;
            match field {
                0..5 => k.frequency_per_s[field] = value,
                5..10 => k.activation_j_mol[field - 5] = value,
                10..15 => k.heat_kj_kg[field - 10] = value,
                15 => k.activity = value,
                _ => k.coke = value,
            }
            assert!(matches!(
                card.solve(&nominal_input(), &weights),
                Err(FccError::InvalidCard { .. })
            ));
        }
    }
    for value in [0.0, -0.1, 1.01, f64::NAN, f64::INFINITY] {
        let card = FccL1Card {
            air_oxygen_mass_frac: value,
            ..FccL1Card::default()
        };
        assert!(matches!(
            card.solve(&nominal_input(), &weights),
            Err(FccError::InvalidCard { .. })
        ));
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

    let gas = GasData::gri30().unwrap();
    let warming = |kelvin: f64, species: &[(&str, f64)]| {
        (gas.enthalpy_j(kelvin, species).unwrap() - gas.enthalpy_j(300.0, species).unwrap())
            / 1_000.0
            / input.step_seconds
    };
    let mol = |umol: i128| umol as f64 * 1e-6;
    let nitrogen = expected_air * input.step_seconds * 0.768 / 0.028_014;
    let hot = [
        ("CO2", mol(flue.co2 + flue.so2)),
        ("CO", mol(flue.co)),
        ("H2O", mol(flue.h2o)),
        ("O2", mol(flue.o2_excess)),
        ("N2", mol(flue.n2_from_coke) + nitrogen),
    ];
    let removed = warming(out.regen_temp_k, &hot)
        - warming(input.air_inlet_k, &[("O2", mol(oxygen)), ("N2", nitrogen)])
        - out.coke_burn_kg_s * card.cp_coke_kj_kg_k * (input.rot_k - 300.0)
        + out.cat_circulation_kg_s * card.cp_cat_kj_kg_k * (out.regen_temp_k - input.rot_k)
        + input.cat_cooler_kw
        + card.regen_heat_loss_kw;
    assert!((removed - expected_heat).abs() / expected_heat < card.heat_balance_tol_rel);
    replay(&card, &input, &out);
}

/// Riser outlet 500 to 540 °C as in plan §17.3, over wide ranges of contact, feed preheat and steam and both ways to burn.
/// The regenerator and circulation limits are off, so that no failure to converge can hide behind a refusal. One refusal is
/// right: when half the carbon leaves as CO, a short contact makes too little coke to heat the oil.
#[test]
fn the_coupled_solve_converges_over_the_operating_box() {
    let weights = atomic_weights();
    let mut solved = 0;
    let mut inside = 0;
    let mut cold = 0;
    for mode in [
        RegeneratorMode::FullBurn {
            co_to_co2_ratio: 0.005,
            excess_o2_frac: 0.02,
        },
        RegeneratorMode::PartialBurn {
            co_to_co2_ratio: 0.25,
        },
        RegeneratorMode::PartialBurn {
            co_to_co2_ratio: 1.0,
        },
    ] {
        let limits = FccL1Card::default();
        let card = FccL1Card {
            mode,
            rot_min_k: 773.15,
            rot_max_k: 813.15,
            t_rg_min_k: 800.0,
            t_rg_max_k: 1_250.0,
            max_cat_to_oil: 100.0,
            air_blower_max_kg_s: 1_000.0,
            ..limits.clone()
        };
        for rot_k in [773.15, 783.15, 793.15, 803.15, 813.15] {
            for seconds in [2.0, 2.5, 3.0, 3.5, 4.0] {
                for oil_inlet_k in [450.0, 500.0, 550.0, 600.0, 650.0] {
                    for steam_kg_s in [0.0, 2.0, 4.0] {
                        let input = FccStepInput {
                            rot_k,
                            contact: RiserContact::Seconds(seconds),
                            oil_inlet_k,
                            steam_kg_s,
                            ..nominal_input()
                        };
                        let out = match card.solve(&input, &weights) {
                            Ok(out) => out,
                            Err(error) => {
                                let at = format!(
                                    "{mode:?} {rot_k} K {seconds} s {oil_inlet_k} K {steam_kg_s} kg/s: {error:?}"
                                );
                                assert_eq!(mode.co_fraction(), 0.5, "{at}");
                                assert!(seconds < 2.5, "{at}");
                                assert!(matches!(error, FccError::HeatInfeasible { .. }), "{at}");
                                assert_eq!(error.refusal_code(), Some(108));
                                cold += 1;
                                continue;
                            }
                        };
                        assert!(out.heat_residual_rel <= card.heat_balance_tol_rel);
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
                        replay(&card, &input, &out);
                        solved += 1;
                        inside += usize::from(
                            (limits.t_rg_min_k..=limits.t_rg_max_k).contains(&out.regen_temp_k)
                                && out.cat_to_oil <= limits.max_cat_to_oil,
                        );
                    }
                }
            }
        }
    }
    println!(
        "{solved} operating points solved, {inside} of them within the card's own limits; {cold} cannot heat themselves"
    );
    assert_eq!(solved + cold, 1_125);
    assert!(cold < 30);
    assert!(inside > solved / 4);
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
    input.feed_h_umol = 128_000_000;
    let out = card
        .solve(&input, &weights)
        .expect("search the feasible trial domain");
    // A separate Python solve of the same equations by bisection gives 970.22 K and a catalyst-to-oil ratio of 6.323.
    assert!((out.regen_temp_k - 970.22).abs() < 0.05, "{out:?}");
    assert!((out.cat_to_oil - 6.323).abs() < 0.005, "{out:?}");
    // At the cool end of the search it gives a ratio of 23.8. That much catalyst makes coke with more hydrogen than the
    // feed holds, so the search must pass over trials that are impossible.
    let cool = card
        .riser(&riser_feed(&input, &out), 23.8, input.rot_k + 50.0)
        .unwrap();
    assert!((cool.temperature_k - input.rot_k).abs() < 0.5);
    let feed_hydrogen_kg_s = input.feed_h_umol as f64 * 1.008e-9;
    let coke_hydrogen_kg_s = cool.yields.coke * out.oil_feed_kg_s * card.coke_h_mass_frac;
    assert!(coke_hydrogen_kg_s > 1.4 * feed_hydrogen_kg_s);
    assert!(out.burned_coke.h <= input.feed_h_umol);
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
    replay(&card, &input, &out);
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
fn impossible_limits_rates_and_inlets_refuse() {
    let input = nominal_input();
    let weights = atomic_weights();
    let card = FccL1Card {
        t_rg_min_k: -1.0,
        ..FccL1Card::default()
    };
    assert!(matches!(
        card.solve(&input, &weights),
        Err(FccError::InvalidCard { .. })
    ));
    let mut card = FccL1Card::default();
    card.kinetics.frequency_per_s[2] = f64::MAX;
    card.kinetics.activation_j_mol[2] = 0.0;
    assert!(matches!(
        card.solve(&input, &weights),
        Err(FccError::HeatBalanceUnconverged)
    ));
    let card = FccL1Card::default();
    let pipe = |diameter_m| RiserContact::Pipe {
        diameter_m,
        height_m: 33.0,
        pressure_pa: 180_000.0,
    };
    for (oil_inlet_k, contact) in [
        // Above its boiling point the feed is no liquid.
        (card.oil_vaporization_k + 1.0, input.contact),
        (494.0, RiserContact::Seconds(0.0)),
        (494.0, pipe(f64::NAN)),
        (494.0, pipe(-0.8)),
    ] {
        let input = FccStepInput {
            oil_inlet_k,
            contact,
            ..input.clone()
        };
        assert!(matches!(
            card.solve(&input, &weights),
            Err(FccError::InvalidCard { .. })
        ));
    }

    // FrankenSim's gas data begin at 300 K, and no regenerator stands 1250 K.
    let cold_air = FccStepInput {
        air_inlet_k: 290.0,
        ..input.clone()
    };
    let error = card.solve(&cold_air, &weights).unwrap_err();
    assert!(matches!(error, FccError::GasData { .. }), "{error}");
    assert_eq!(error.refusal_code(), Some(106));
    let too_long = FccStepInput {
        contact: RiserContact::Seconds(14.0),
        ..input.clone()
    };
    let error = card.solve(&too_long, &weights).unwrap_err();
    assert!(error.to_string().ends_with("above 1250 K"), "{error}");
    assert_eq!(error.refusal_code(), Some(110));
}
