//! Supplied-characterization integration witnesses, not refinery qualification.
#[allow(dead_code)]
#[path = "../examples/sulfur_treatment.rs"]
mod fixture;

use fixture::{
    CH4, CO, CO2, FURNACE_OXYGEN_UMOL, H2, H2S, MEA, N2, NH3, O2, SO2, SOUR_H2S_UMOL,
    SOUR_NH3_UMOL, SOUR_WATER_UMOL, STACK_OXYGEN_UMOL, SULFUR, Settings, WATER, acid_export_port,
    air_nitrogen_umol, id, port, run_case, species_nmol, sulfur_nmol,
};
use forl_flowsheet::network::FlowEnthalpyPort;
use forl_flowsheet::{FlowsheetResult, RunError};

/// Independent molecular sums across the external products. Recycle inventories
/// never count as fresh atoms, and MEA's C2H7NO is included in every balance.
fn assert_external_atoms(result: &FlowsheetResult, settings: Settings) {
    let amount = |component| -> i128 {
        result
            .products
            .values()
            .map(|stream| species_nmol(stream, component))
            .sum()
    };
    let sulfur_in = 1000 * i128::from(SOUR_H2S_UMOL) + i128::from(settings.sour_h2s_carry_nmol);
    let ammonia_in = 1000 * i128::from(SOUR_NH3_UMOL);
    let water_in = 1000
        * i128::from(
            SOUR_WATER_UMOL
                + settings.sws_steam_umol
                + settings.regenerator_steam_umol
                + 10 * settings.fresh_amine_umol,
        );
    let hydrogen_in = 1000 * i128::from(settings.hydrogen_umol);
    let amine_in = 1000 * i128::from(settings.fresh_amine_umol);
    let oxygen_in = 1000 * i128::from(settings.furnace_oxygen_umol + STACK_OXYGEN_UMOL);
    let nitrogen_in = 1000
        * i128::from(
            air_nitrogen_umol(settings.furnace_oxygen_umol) + air_nitrogen_umol(STACK_OXYGEN_UMOL),
        );
    assert_eq!(
        amount(CO) + amount(CO2) + amount(CH4) + 2 * amount(MEA),
        2 * amine_in,
        "carbon"
    );
    assert_eq!(
        2 * amount(H2S)
            + 3 * amount(NH3)
            + 2 * amount(WATER)
            + 2 * amount(H2)
            + 4 * amount(CH4)
            + 7 * amount(MEA),
        2 * sulfur_in + 3 * ammonia_in + 2 * water_in + 2 * hydrogen_in + 7 * amine_in,
        "hydrogen",
    );
    assert_eq!(
        amount(H2S) + amount(SO2) + amount(SULFUR),
        sulfur_in,
        "sulfur"
    );
    assert_eq!(
        amount(NH3) + 2 * amount(N2) + amount(MEA),
        ammonia_in + 2 * nitrogen_in + amine_in,
        "nitrogen"
    );
    assert_eq!(
        2 * amount(SO2)
            + amount(WATER)
            + 2 * amount(O2)
            + amount(CO)
            + 2 * amount(CO2)
            + amount(MEA),
        water_in + 2 * oxygen_in + amine_in,
        "oxygen",
    );
    assert_eq!(amount(MEA), amine_in, "solvent is neither made nor lost");
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(result.receipt.energy.cumulative_abs_residual_j, 0);
    let energy = &result.receipt.energy;
    let actual_heat: i128 = result
        .units
        .values()
        .map(|unit| i128::from(unit.heat_into_unit_j))
        .sum();
    let actual_outlets: i128 = result
        .products
        .values()
        .map(|stream| i128::from(stream.flow_enthalpy_on(energy.reference).unwrap()))
        .sum();
    assert_eq!(energy.heat_into_plant_j, actual_heat);
    assert_eq!(energy.boundary_outlet_j, actual_outlets);
    assert_eq!(energy.boundary_inlet_j + actual_heat - actual_outlets, 0);
    assert!(
        result
            .units
            .values()
            .all(|unit| unit.shaft_work_by_unit_j == 0)
    );
}

fn stack_sulfur(result: &FlowsheetResult) -> i128 {
    sulfur_nmol(&result.products[&port("INCINERATOR", 0)])
}

fn recovered_acid(result: &FlowsheetResult) -> i128 {
    let acid = result
        .products
        .get(&port("REGEN", 1))
        .or_else(|| result.products.get(&port("ACIDSPLIT", 1)))
        .expect("one external wet-acid product, including an empty full-return export");
    sulfur_nmol(acid)
}

#[test]
fn synthetic_nominal_chain_matches_independent_material_and_energy_answers() {
    let settings = Settings::default();
    let result = run_case(settings).unwrap();
    assert_eq!(result.receipt.units.len(), 13);
    assert_eq!(result.products.len(), 6);
    assert!(result.receipt.passes > 1);
    assert_eq!(result.state.tears.len(), 1);
    assert_eq!(
        result.state.tears[&port("SPLIT", 0)],
        result.units[&id("SPLIT")].outlets[0]
    );
    let unit = |name, component| species_nmol(&result.units[&id(name)].outlets[0], component);
    assert_eq!(unit("FURNACE", H2S), 4_000_000_000);
    assert_eq!(unit("FURNACE", SO2), 2_000_000_000);
    assert_eq!(unit("FURNACE", NH3), 0);
    assert_eq!(unit("CLAUS", H2S), 126_000_000);
    assert_eq!(unit("CLAUS", SO2), 63_000_000);
    assert_eq!(unit("TGTU", H2S), 189_000_000);
    assert_eq!(unit("TGTU", SO2), 0);
    assert_eq!(unit("TGTU", H2), 111_000_000);
    assert_eq!(unit("SOLVENT", MEA), 400_000_000);
    assert_eq!(unit("SOLVENT", H2S), 2_000_000);
    assert_eq!(
        species_nmol(&result.units[&id("AMINE")].outlets[1], H2S),
        180_000_000
    );
    assert_eq!(unit("REGEN", H2S), 4_000_000);
    assert_eq!(recovered_acid(&result), 176_000_000);
    assert_eq!(
        species_nmol(&result.products[&port("SPLIT", 1)], H2S),
        2_000_000
    );
    assert_eq!(
        species_nmol(&result.products[&port("SPLIT", 1)], MEA),
        200_000_000
    );
    assert_eq!(
        species_nmol(&result.products[&port("CLAUS", 1)], SULFUR),
        5_811_000_000
    );
    assert_eq!(
        species_nmol(&result.products[&port("QUENCH", 0)], WATER),
        12_180_000_000
    );
    let stack = &result.products[&port("INCINERATOR", 0)];
    assert_eq!(species_nmol(stack, SO2), 11_000_000);
    assert_eq!(species_nmol(stack, WATER), 122_000_000);
    assert_eq!(species_nmol(stack, H2S), 0);
    assert_eq!(species_nmol(stack, NH3), 0);
    assert_external_atoms(&result, settings);

    // Independently apply the fixture's formation + cp*(T-300) + phase latent
    // coefficients to each known external inventory, rounding each port once.
    // Water-bottom 30 mol at 400 K: .54 kg * -15.6 MJ/kg = -8,424,000 J.
    // Quench 12.18 mol at 350 K: .21924 kg * -15.8 MJ/kg = -3,463,992 J.
    // Acid .176 mol H2S + 1 mol steam at 400 K: -242,865.92 J.
    // Purge .2 mol MEA + 2 mol water + .002 mol H2S at 400 K: -607,409.84 J.
    // Stack .011 mol SO2, .122 mol H2O, 8.928 mol O2 and 45.541427 mol N2
    // at 1600 K sums to 1,975,156.0708 J. Sulfur at 450 K is 19,524.96 J.
    let reference = result.receipt.energy.reference;
    for (product, expected_j) in [
        (port("SWS", 0), -8_424_000),
        (port("QUENCH", 0), -3_463_992),
        (port("REGEN", 1), -242_866),
        (port("SPLIT", 1), -607_410),
        (port("INCINERATOR", 0), 1_975_156),
        (port("CLAUS", 1), 19_525),
    ] {
        assert_eq!(
            result.products[&product]
                .flow_enthalpy_on(reference)
                .unwrap(),
            expected_j
        );
    }
    // The independently rounded liquid feed, fresh solvent, and two steam feeds
    // contribute -8,727,626, -616,075, -1,425,600 and -237,600 J respectively.
    assert_eq!(result.receipt.energy.boundary_inlet_j, -11_006_901);
    assert_eq!(result.receipt.energy.boundary_outlet_j, -10_743_587);
    assert_eq!(result.receipt.energy.heat_into_plant_j, 263_314);
}

#[test]
fn scarce_hydrogen_leaves_actual_so2_and_raises_stack_sulfur() {
    let nominal = run_case(Settings::default()).unwrap();
    for hydrogen_umol in [0, 30_000] {
        let settings = Settings {
            hydrogen_umol,
            ..Settings::default()
        };
        let result = run_case(settings).unwrap();
        let tgtu = &result.units[&id("TGTU")].outlets[0];
        assert_eq!(species_nmol(tgtu, H2), 0);
        assert_eq!(
            species_nmol(tgtu, SO2),
            63_000_000 - 1000 * i128::from(hydrogen_umol / 3)
        );
        assert!(stack_sulfur(&result) > stack_sulfur(&nominal));
        assert!(recovered_acid(&result) < recovered_acid(&nominal));
        assert_eq!(
            result.products[&port("CLAUS", 1)],
            nominal.products[&port("CLAUS", 1)]
        );
        assert_external_atoms(&result, settings);
    }
}

#[test]
fn steam_shortage_changes_returned_lean_loading_and_downstream_slip() {
    let nominal = run_case(Settings::default()).unwrap();
    let limited_settings = Settings {
        regenerator_steam_umol: 200_000,
        ..Settings::default()
    };
    let absent_settings = Settings {
        regenerator_steam_umol: 0,
        ..Settings::default()
    };
    let limited = run_case(limited_settings).unwrap();
    let absent = run_case(absent_settings).unwrap();
    assert!(recovered_acid(&nominal) > recovered_acid(&limited));
    assert!(recovered_acid(&limited) > recovered_acid(&absent));
    assert_eq!(recovered_acid(&absent), 0);
    assert!(stack_sulfur(&nominal) < stack_sulfur(&limited));
    assert!(stack_sulfur(&limited) < stack_sulfur(&absent));
    let lean_acid =
        |result: &FlowsheetResult| species_nmol(&result.units[&id("REGEN")].outlets[0], H2S);
    assert!(lean_acid(&nominal) < lean_acid(&limited));
    assert!(lean_acid(&limited) < lean_acid(&absent));
    for (result, settings) in [(&limited, limited_settings), (&absent, absent_settings)] {
        assert_eq!(
            species_nmol(&result.units[&id("SOLVENT")].outlets[0], MEA),
            400_000_000
        );
        assert_eq!(
            species_nmol(&result.products[&port("REGEN", 1)], WATER),
            1000 * i128::from(settings.regenerator_steam_umol)
        );
        assert_external_atoms(result, settings);
    }
}

#[test]
fn real_solvent_circulation_limits_treatment_and_zero_makeup_gives_no_capture() {
    let nominal = run_case(Settings::default()).unwrap();
    let limited_settings = Settings {
        fresh_amine_umol: 50_000,
        ..Settings::default()
    };
    let absent_settings = Settings {
        fresh_amine_umol: 0,
        ..Settings::default()
    };
    let limited = run_case(limited_settings).unwrap();
    let absent = run_case(absent_settings).unwrap();
    assert!(stack_sulfur(&nominal) < stack_sulfur(&limited));
    assert!(stack_sulfur(&limited) < stack_sulfur(&absent));
    assert_eq!(stack_sulfur(&absent), 189_000_000);
    assert_eq!(recovered_acid(&absent), 0);
    for (result, settings) in [(&limited, limited_settings), (&absent, absent_settings)] {
        assert_eq!(
            species_nmol(&result.units[&id("SOLVENT")].outlets[0], MEA),
            2000 * i128::from(settings.fresh_amine_umol)
        );
        assert_external_atoms(result, settings);
    }
}

#[test]
fn sws_steam_controls_actual_water_contamination_and_sulfur_feed_to_the_train() {
    for (sws_steam_umol, expected_h2s, expected_nh3) in [
        (3_000_000, 1_200_000_000, 60_000_000),
        (0, 6_000_000_000, 120_000_000),
    ] {
        let settings = Settings {
            sws_steam_umol,
            ..Settings::default()
        };
        let result = run_case(settings).unwrap();
        let water = &result.products[&port("SWS", 0)];
        assert_eq!(species_nmol(water, H2S), expected_h2s);
        assert_eq!(species_nmol(water, NH3), expected_nh3);
        assert_eq!(species_nmol(water, WATER), 30_000_000_000);
        assert_eq!(
            species_nmol(&result.units[&id("SWS")].outlets[1], WATER),
            1000 * i128::from(sws_steam_umol)
        );
        if sws_steam_umol == 0 {
            assert_eq!(stack_sulfur(&result), 0);
            assert_eq!(recovered_acid(&result), 0);
            assert_eq!(species_nmol(&result.products[&port("CLAUS", 1)], SULFUR), 0);
        }
        assert_external_atoms(&result, settings);
    }
}

#[test]
fn signed_sulfur_carries_survive_stripping_reactions_and_solvent_recycle() {
    for sour_h2s_carry_nmol in [-731, 731] {
        let settings = Settings {
            sour_h2s_carry_nmol,
            regenerator_steam_umol: 200_000,
            ..Settings::default()
        };
        let result = run_case(settings).unwrap();
        assert_external_atoms(&result, settings);
        let sulfur_out: i128 = result.products.values().map(sulfur_nmol).sum();
        assert_eq!(sulfur_out, 6_000_000_000 + i128::from(sour_h2s_carry_nmol));
        assert_eq!(
            result.state.tears[&port("SPLIT", 0)],
            result.units[&id("SPLIT")].outlets[0]
        );
    }
}

#[test]
fn insufficient_passes_and_invalid_controls_refuse_instead_of_publishing_a_trial() {
    let error = run_case(Settings {
        max_passes: 1,
        ..Settings::default()
    })
    .unwrap_err();
    assert!(matches!(error, RunError::Nonconverged { passes: 1, .. }));
    assert_eq!(error.refusal_code(), Some(107));
    for settings in [
        Settings {
            hydrogen_umol: -1,
            ..Settings::default()
        },
        Settings {
            regenerator_steam_umol: -1,
            ..Settings::default()
        },
        Settings {
            fresh_amine_umol: -1,
            ..Settings::default()
        },
        Settings {
            sws_steam_umol: 30_000_001,
            ..Settings::default()
        },
        Settings {
            max_passes: 0,
            ..Settings::default()
        },
        Settings {
            max_passes: 1025,
            ..Settings::default()
        },
    ] {
        let error = run_case(settings).unwrap_err();
        assert_eq!(
            error.refusal_code_with(fixture::ExampleError::refusal_code),
            Some(110)
        );
    }
}

#[test]
fn repeated_complete_runs_have_identical_products_recycles_and_receipts() {
    let a = run_case(Settings::default()).unwrap();
    let b = run_case(Settings::default()).unwrap();
    assert_eq!(a.products, b.products);
    assert_eq!(a.state, b.state);
    assert_eq!(a.receipt.digest(), b.receipt.digest());
    assert_eq!(a.receipt.energy.digest, b.receipt.energy.digest);
    assert_eq!(a.receipt.material.digest, b.receipt.material.digest);
    for (unit, receipt) in &a.receipt.units {
        assert_eq!(receipt.digest(), b.receipt.units[unit].digest());
    }
}

fn assert_both_tears_are_actual_returned_streams(result: &FlowsheetResult) {
    assert_eq!(result.state.tears.len(), 2);
    for unit in ["SPLIT", "ACIDSPLIT"] {
        assert_eq!(
            result.state.tears[&port(unit, 0)],
            result.units[&id(unit)].outlets[0],
            "accepted {unit} tear must match actual inventory and integer joules",
        );
    }
}

#[test]
fn partial_and_full_wet_acid_return_raise_actual_recovery_without_double_counting() {
    let exported = run_case(Settings::default()).unwrap();
    let original_sulfur = species_nmol(&exported.products[&port("CLAUS", 1)], SULFUR);
    for (acid_recycle_percent, sulfur_umol, stack_umol) in
        [(50, 5_883_636, 26_364), (100, 5_914_914, 83_086)]
    {
        let settings = Settings {
            acid_recycle_percent,
            ..Settings::default()
        };
        let result = run_case(settings).unwrap();
        assert_eq!(result.receipt.units.len(), 15);
        assert_eq!(result.products.len(), 6);
        assert!(!result.products.contains_key(&port("REGEN", 1)));
        assert_both_tears_are_actual_returned_streams(&result);
        let returned = &result.units[&id("ACIDSPLIT")].outlets[0];
        let exported_acid = &result.products[&acid_export_port(settings)];
        let returned_h2s = 176_000_000 * i128::from(acid_recycle_percent) / 100;
        let returned_water = 1_000_000_000 * i128::from(acid_recycle_percent) / 100;
        assert_eq!(species_nmol(returned, H2S), returned_h2s);
        assert_eq!(species_nmol(returned, WATER), returned_water);
        assert_eq!(species_nmol(exported_acid, H2S), 176_000_000 - returned_h2s);
        assert_eq!(
            species_nmol(exported_acid, WATER),
            1_000_000_000 - returned_water
        );
        let mixed = &result.units[&id("ACIDMIX")].outlets[0];
        assert_eq!(species_nmol(mixed, H2S), 6_000_000_000 + returned_h2s);
        assert_eq!(species_nmol(mixed, WATER), 6_000_000_000 + returned_water);
        assert_eq!(
            species_nmol(&result.units[&id("FURNACE")].outlets[0], H2S),
            4_000_000_000 + returned_h2s,
        );
        // Independently applying the three supplied converter curves gives
        // these integer extents at fixed real furnace air. Acid return raises
        // the ratio above 2:1; increased recovery need not reduce stack sulfur.
        let recovered = species_nmol(&result.products[&port("CLAUS", 1)], SULFUR);
        assert_eq!(recovered, i128::from(sulfur_umol) * 1000);
        assert_eq!(stack_sulfur(&result), i128::from(stack_umol) * 1000);
        assert!(recovered > original_sulfur);
        assert!(stack_sulfur(&result) > stack_sulfur(&exported));
        assert_external_atoms(&result, settings);
        if acid_recycle_percent == 100 {
            assert!(exported_acid.inventory.rows().is_empty());
            assert!(exported_acid.inventory.traces().is_empty());
            assert_eq!(recovered_acid(&result), 0);
            assert_eq!(
                exported_acid
                    .flow_enthalpy_on(result.receipt.energy.reference)
                    .unwrap(),
                0,
            );
        }
    }
}

#[test]
fn extra_actual_furnace_air_can_treat_the_returned_acid_load() {
    let fixed = Settings {
        acid_recycle_percent: 100,
        ..Settings::default()
    };
    let adjusted = Settings {
        // Returning 176,000 umol H2S adds 88,000 umol O2 to the ideal
        // one-third-oxidation air requirement. Every added N2 molecule is
        // also supplied and counted; primitive reaction grains stay visible.
        furnace_oxygen_umol: FURNACE_OXYGEN_UMOL + 88_000,
        ..fixed
    };
    let fixed_result = run_case(fixed).unwrap();
    let adjusted_result = run_case(adjusted).unwrap();
    let furnace = &adjusted_result.units[&id("FURNACE")].outlets[0];
    assert_eq!(species_nmol(furnace, H2S), 4_117_334_000);
    assert_eq!(species_nmol(furnace, SO2), 2_058_666_000);
    assert_eq!(species_nmol(furnace, O2), 1_000);
    assert_eq!(
        species_nmol(&adjusted_result.products[&port("CLAUS", 1)], SULFUR),
        5_981_457_000,
    );
    assert_eq!(stack_sulfur(&adjusted_result), 16_543_000);
    // The incinerator's primitive 2 H2S extent leaves the odd final umol
    // unoxidized; the sulfur accounting must include that real residual.
    let stack = &adjusted_result.products[&port("INCINERATOR", 0)];
    assert_eq!(species_nmol(stack, SO2), 16_542_000);
    assert_eq!(species_nmol(stack, H2S), 1_000);
    assert!(stack_sulfur(&adjusted_result) < stack_sulfur(&fixed_result));
    assert_eq!(
        species_nmol(&adjusted_result.units[&id("ACIDSPLIT")].outlets[0], H2S),
        176_000_000,
    );
    assert_both_tears_are_actual_returned_streams(&adjusted_result);
    assert_external_atoms(&fixed_result, fixed);
    assert_external_atoms(&adjusted_result, adjusted);
}

#[test]
fn wet_return_water_exits_the_quench_even_when_sws_supplies_no_acid() {
    let settings = Settings {
        sws_steam_umol: 0,
        acid_recycle_percent: 100,
        ..Settings::default()
    };
    let result = run_case(settings).unwrap();
    let returned = &result.units[&id("ACIDSPLIT")].outlets[0];
    assert_eq!(sulfur_nmol(returned), 0);
    assert_eq!(species_nmol(returned, WATER), 1_000_000_000);
    assert_eq!(
        species_nmol(&result.products[&port("QUENCH", 0)], WATER),
        1_000_000_000,
    );
    assert_eq!(
        species_nmol(&result.products[&port("SWS", 0)], H2S),
        6_000_000_000
    );
    assert_eq!(species_nmol(&result.products[&port("CLAUS", 1)], SULFUR), 0);
    assert_eq!(stack_sulfur(&result), 0);
    assert_eq!(recovered_acid(&result), 0);
    assert_both_tears_are_actual_returned_streams(&result);
    assert_external_atoms(&result, settings);
}

#[test]
fn two_tear_work_limit_and_invalid_recycle_or_air_controls_refuse() {
    let error = run_case(Settings {
        acid_recycle_percent: 100,
        max_passes: 1,
        ..Settings::default()
    })
    .unwrap_err();
    assert_eq!(error.refusal_code(), Some(107));
    let RunError::Nonconverged { passes, unmatched } = error else {
        panic!("both real recycles must be unresolved after the initial empty guess");
    };
    assert_eq!(passes, 1);
    assert!(unmatched.contains(&port("SPLIT", 0)));
    assert!(unmatched.contains(&port("ACIDSPLIT", 0)));
    for settings in [
        Settings {
            acid_recycle_percent: 101,
            ..Settings::default()
        },
        Settings {
            furnace_oxygen_umol: -1,
            ..Settings::default()
        },
        Settings {
            furnace_oxygen_umol: 10_000_001,
            ..Settings::default()
        },
    ] {
        let error = run_case(settings).unwrap_err();
        assert_eq!(
            error.refusal_code_with(fixture::ExampleError::refusal_code),
            Some(110)
        );
    }
}

#[test]
fn recycling_beyond_sru_capacity_refuses_without_publishing_a_trial() {
    // A large solvent supply can return much more acid than the fixed-air
    // furnace/Claus train can convert. The actual acid load hits the SRU
    // nameplate; no sulfur is exported silently to force convergence.
    let error = run_case(Settings {
        fresh_amine_umol: 2_500_000,
        regenerator_steam_umol: 10_000_000,
        acid_recycle_percent: 100,
        ..Settings::default()
    })
    .unwrap_err();
    assert_eq!(
        error.refusal_code_with(fixture::ExampleError::refusal_code),
        Some(111)
    );
    let RunError::Kernel { unit, source } = error else {
        panic!("expected the actual SRU capacity to bind");
    };
    assert_eq!(unit, id("CLAUS"));
    let fixture::ExampleError::Sulfur(forl_flowsheet::network::sulfur::SulfurKernelError::Claus(
        forl_unitops::sru::SruError::CapacityExceeded {
            actual_sulfur_nmol,
            maximum_sulfur_nmol,
        },
    )) = source
    else {
        panic!("expected native SRU capacity details");
    };
    assert_eq!(maximum_sulfur_nmol, 7_000_000_000);
    assert!(actual_sulfur_nmol > maximum_sulfur_nmol);
}
