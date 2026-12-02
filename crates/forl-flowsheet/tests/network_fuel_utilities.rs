//! Actual PSA-to-fuel/heat/flare integration, using synthetic supplied cards.
#[allow(dead_code)]
#[path = "../examples/fuel_utilities.rs"]
mod fixture;

use fixture::{
    C2H6, CH4, CO, CO2, H2, H2S, N2, O2, OIL, PROCESS_UMOL, RELIEF_C2H6_UMOL, RELIEF_CH4_UMOL,
    RELIEF_H2_UMOL, RELIEF_H2S_UMOL, SO2, SYNGAS_CH4_UMOL, SYNGAS_CO_UMOL, SYNGAS_CO2_UMOL,
    SYNGAS_H2_UMOL, SYNGAS_N2_UMOL, Settings, WATER, absorbed_heat_j, air_nitrogen_umol,
    fuel_energy_nanojoules, id, port, process_temperature_k, run_case, species_nmol,
};
use forl_flowsheet::FlowsheetResult;
use forl_flowsheet::network::FlowEnthalpyPort;

/// Independently sum every external molecular product, including purified H2,
/// unused makeup and unburned flare/burner fuel. Neither internal PSA tail gas
/// nor the header's supply/draw diagnostics are extra external material.
fn assert_closed(result: &FlowsheetResult, settings: Settings) {
    let output = |component| {
        result
            .products
            .values()
            .map(|stream| species_nmol(stream, component))
            .sum::<i128>()
    };
    let scaled = |base: i64, percent: u32| i128::from(base * i64::from(percent) / 100) * 1000;
    let methane = scaled(SYNGAS_CH4_UMOL, settings.feed_percent)
        + i128::from(settings.psa_methane_carry_nmol)
        + 1000 * i128::from(settings.makeup_ch4_umol)
        + scaled(RELIEF_CH4_UMOL, settings.relief_percent);
    let ethane = scaled(RELIEF_C2H6_UMOL, settings.relief_percent);
    let hydrogen = scaled(SYNGAS_H2_UMOL, settings.feed_percent)
        + scaled(RELIEF_H2_UMOL, settings.relief_percent);
    let carbon_monoxide = scaled(SYNGAS_CO_UMOL, settings.feed_percent);
    let carbon_dioxide = scaled(SYNGAS_CO2_UMOL, settings.feed_percent);
    let sulfide = scaled(RELIEF_H2S_UMOL, settings.relief_percent);
    let nitrogen = scaled(SYNGAS_N2_UMOL, settings.feed_percent)
        + 1000
            * i128::from(
                air_nitrogen_umol(settings.burner_oxygen_umol)
                    + air_nitrogen_umol(settings.flare_oxygen_umol),
            );
    let oxygen = 1000 * i128::from(settings.burner_oxygen_umol + settings.flare_oxygen_umol);
    let oil = 1000 * i128::from(PROCESS_UMOL);
    assert_eq!(
        output(CH4) + 2 * output(C2H6) + output(CO) + output(CO2) + 10 * output(OIL),
        methane + 2 * ethane + carbon_monoxide + carbon_dioxide + 10 * oil,
        "carbon",
    );
    assert_eq!(
        2 * output(H2)
            + 4 * output(CH4)
            + 6 * output(C2H6)
            + 2 * output(H2S)
            + 2 * output(WATER)
            + 22 * output(OIL),
        2 * hydrogen + 4 * methane + 6 * ethane + 2 * sulfide + 22 * oil,
        "hydrogen",
    );
    assert_eq!(
        2 * output(O2) + output(CO) + 2 * output(CO2) + output(WATER) + 2 * output(SO2),
        2 * oxygen + carbon_monoxide + 2 * carbon_dioxide,
        "oxygen",
    );
    assert_eq!(2 * output(N2), 2 * nitrogen, "nitrogen");
    assert_eq!(output(H2S) + output(SO2), sulfide, "sulfur");
    assert_eq!(output(OIL), oil, "unchanged process fluid");
    let energy = &result.receipt.energy;
    let heat: i128 = result
        .units
        .values()
        .map(|unit| i128::from(unit.heat_into_unit_j))
        .sum();
    let outlets: i128 = result
        .products
        .values()
        .map(|stream| i128::from(stream.flow_enthalpy_on(energy.reference).unwrap()))
        .sum();
    assert_eq!(energy.heat_into_plant_j, heat);
    assert_eq!(energy.boundary_outlet_j, outlets);
    assert_eq!(energy.boundary_inlet_j + heat - outlets, 0);
    assert_eq!(energy.residual_j, 0);
    assert_eq!(energy.cumulative_abs_residual_j, 0);
    assert!(
        result
            .units
            .values()
            .all(|unit| unit.shaft_work_by_unit_j == 0)
    );
    assert!(result.units[&id("HEATER")].heat_into_unit_j <= 0);
    assert!(result.units[&id("FLARE")].heat_into_unit_j <= 0);
    assert!(result.units[&id("PSA")].heat_into_unit_j.abs() <= 1);
}

fn makeup_used(result: &FlowsheetResult, settings: Settings) -> i128 {
    1000 * i128::from(settings.makeup_ch4_umol)
        - species_nmol(&result.products[&port("HEADER", 2)], CH4)
}

#[test]
fn default_psa_header_heater_and_flare_match_independent_known_answers() {
    let settings = Settings::default();
    let result = run_case(settings).unwrap();
    assert_eq!(result.units.len(), 5);
    assert_eq!(result.products.len(), 5);
    assert_eq!(result.receipt.passes, 1);
    assert!(result.state.tears.is_empty());
    let hydrogen = &result.products[&port("PSA", 0)];
    for (component, expected) in [
        (H2, 3_000_000),
        (CH4, 10_000),
        (CO, 5_000),
        (CO2, 5_000),
        (N2, 1_000),
    ] {
        assert_eq!(
            species_nmol(hydrogen, component),
            1000 * i128::from(expected)
        );
    }
    let tail = &result.units[&id("PSA")].outlets[1];
    assert_eq!(fuel_energy_nanojoules(tail), 1_189_800_000_000_000);
    let delivered = &result.units[&id("HEADER")].outlets[0];
    for (component, expected) in [
        (H2, 800_000),
        (CH4, 792_000),
        (CO, 396_000),
        (CO2, 396_000),
        (N2, 79_200),
    ] {
        assert_eq!(
            species_nmol(delivered, component),
            1000 * i128::from(expected)
        );
    }
    assert_eq!(fuel_energy_nanojoules(delivered), 951_840_000_000_000);
    assert_eq!(makeup_used(&result, settings), 0);
    assert_eq!(absorbed_heat_j(&result), 284_000);
    assert_eq!(process_temperature_k(&result), 500.0);
    let burner = &result.products[&port("HEATER", 1)];
    for (component, expected) in [
        (CO2, 1_584_000),
        (WATER, 2_384_000),
        (O2, 818_000),
        (N2, 11_364_914),
    ] {
        assert_eq!(species_nmol(burner, component), 1000 * i128::from(expected));
    }
    for component in [H2, CH4, CO, H2S, C2H6] {
        assert_eq!(species_nmol(burner, component), 0);
    }
    let flare = &result.products[&port("FLARE", 0)];
    for (component, expected) in [
        (CO2, 488_060),
        (WATER, 781_060),
        (SO2, 980),
        (H2S, 20),
        (CH4, 5_560),
        (C2H6, 200),
        (H2, 4_200),
        (CO, 1_980),
        (O2, 267_940),
        (N2, 3_781_704),
    ] {
        assert_eq!(species_nmol(flare, component), 1000 * i128::from(expected));
    }
    // Only the .5 mol incoming CO2 carries formation energy: -220,000 J.
    // PSA product carries -.005 mol * 440 kJ/mol = -2,200 J.
    // Actual burner gas: -(1.584 * 440 + 2.384 * 180) kJ = -1,126,080 J.
    // Actual flare gas: -(0.48806 * 440 + .78106 * 180 + .00098 * 320) kJ,
    // rounded once, is -355,651 J. Heated oil is +284,000 J; unused CH4 is 0 J.
    let reference = result.receipt.energy.reference;
    for (product, expected_j) in [
        (port("PSA", 0), -2_200),
        (port("HEADER", 2), 0),
        (port("HEATER", 0), 284_000),
        (port("HEATER", 1), -1_126_080),
        (port("FLARE", 0), -355_651),
    ] {
        assert_eq!(
            result.products[&product]
                .flow_enthalpy_on(reference)
                .unwrap(),
            expected_j
        );
    }
    assert_eq!(result.units[&id("HEATER")].heat_into_unit_j, -667_840);
    assert_eq!(result.units[&id("FLARE")].heat_into_unit_j, -312_091);
    assert_eq!(result.receipt.energy.boundary_inlet_j, -220_000);
    assert_eq!(result.receipt.energy.boundary_outlet_j, -1_199_931);
    assert_eq!(result.receipt.energy.heat_into_plant_j, -979_931);
    assert_closed(&result, settings);
}

#[test]
fn disappearing_primary_and_bounded_makeup_change_actual_process_heat() {
    for (makeup_ch4_umol, expected_heat) in [(100_000, 60_000), (0, 0)] {
        let settings = Settings {
            feed_percent: 0,
            makeup_ch4_umol,
            ..Settings::default()
        };
        let result = run_case(settings).unwrap();
        assert_eq!(species_nmol(&result.products[&port("PSA", 0)], H2), 0);
        assert_eq!(
            makeup_used(&result, settings),
            1000 * i128::from(makeup_ch4_umol)
        );
        assert_eq!(absorbed_heat_j(&result), expected_heat);
        assert_eq!(
            process_temperature_k(&result),
            300.0 + expected_heat as f64 / 1420.0
        );
        assert!(
            fuel_energy_nanojoules(&result.units[&id("HEADER")].outlets[0])
                < i128::from(settings.fuel_demand_j) * 1_000_000_000
        );
        assert_closed(&result, settings);
    }
    let ample = Settings {
        requested_heat_j: 2_000_000,
        fuel_demand_j: 2_000_000,
        burner_oxygen_umol: 8_000_000,
        ..Settings::default()
    };
    let result = run_case(ample).unwrap();
    assert_eq!(
        absorbed_heat_j(&result),
        852_000,
        "600 K available temperature rise at 1420 J/K"
    );
    assert_eq!(process_temperature_k(&result), 900.0);
    assert_closed(&result, ample);
}

#[test]
fn psa_purity_and_recovery_trade_changes_real_tail_fuel_and_makeup_draw() {
    let stricter = Settings {
        fuel_demand_j: 1_100_000,
        ..Settings::default()
    };
    let looser = Settings {
        psa_purity_percent: 90,
        ..stricter
    };
    let strict_run = run_case(stricter).unwrap();
    let loose_run = run_case(looser).unwrap();
    assert_eq!(
        species_nmol(&strict_run.products[&port("PSA", 0)], H2),
        3_000_000_000
    );
    assert_eq!(
        species_nmol(&loose_run.products[&port("PSA", 0)], H2),
        3_600_000_000
    );
    assert_eq!(
        fuel_energy_nanojoules(&strict_run.units[&id("PSA")].outlets[1]),
        1_189_800_000_000_000
    );
    assert_eq!(
        fuel_energy_nanojoules(&loose_run.units[&id("PSA")].outlets[1]),
        990_000_000_000_000
    );
    assert_eq!(makeup_used(&strict_run, stricter), 0);
    assert_eq!(makeup_used(&loose_run, looser), 138_000_000);
    for (result, settings) in [(&strict_run, stricter), (&loose_run, looser)] {
        let product = &result.products[&port("PSA", 0)];
        let total: i128 = [H2, CH4, CO, CO2, N2]
            .into_iter()
            .map(|component| species_nmol(product, component))
            .sum();
        assert!(100 * species_nmol(product, H2) >= i128::from(settings.psa_purity_percent) * total);
        assert_closed(result, settings);
    }
}

#[test]
fn unused_primary_and_explicit_relief_reach_real_flare_products() {
    let baseline_settings = Settings {
        flare_oxygen_umol: 5_000_000,
        ..Settings::default()
    };
    let baseline = run_case(baseline_settings).unwrap();
    let unused_settings = Settings {
        fuel_demand_j: 0,
        ..baseline_settings
    };
    let unused = run_case(unused_settings).unwrap();
    assert_eq!(absorbed_heat_j(&unused), 0);
    assert_eq!(makeup_used(&unused, unused_settings), 0);
    assert!(
        species_nmol(&unused.products[&port("FLARE", 0)], CO2)
            > species_nmol(&baseline.products[&port("FLARE", 0)], CO2)
    );
    assert_eq!(
        species_nmol(&unused.products[&port("FLARE", 0)], H2S),
        20_000
    );
    assert_eq!(
        species_nmol(&unused.products[&port("FLARE", 0)], SO2),
        980_000
    );
    let more_relief_settings = Settings {
        relief_percent: 300,
        ..baseline_settings
    };
    let more_relief = run_case(more_relief_settings).unwrap();
    assert_eq!(
        species_nmol(&more_relief.products[&port("FLARE", 0)], H2S),
        60_000
    );
    assert_eq!(
        species_nmol(&more_relief.products[&port("FLARE", 0)], SO2),
        2_940_000
    );
    let no_relief_settings = Settings {
        relief_percent: 0,
        ..baseline_settings
    };
    let no_relief = run_case(no_relief_settings).unwrap();
    assert_eq!(species_nmol(&no_relief.products[&port("FLARE", 0)], SO2), 0);
    assert_eq!(species_nmol(&no_relief.products[&port("FLARE", 0)], H2S), 0);
    for (result, settings) in [
        (&baseline, baseline_settings),
        (&unused, unused_settings),
        (&more_relief, more_relief_settings),
        (&no_relief, no_relief_settings),
    ] {
        assert_closed(result, settings);
    }
}

#[test]
fn actual_oxygen_shortage_withholds_heat_and_retains_unburned_fuel_and_sulfur() {
    for (oxygen, expected_heat, remaining_methane) in
        [(500_000, 174_000, 792_000_000), (0, 0, 792_000_000)]
    {
        let settings = Settings {
            burner_oxygen_umol: oxygen,
            ..Settings::default()
        };
        let result = run_case(settings).unwrap();
        assert_eq!(absorbed_heat_j(&result), expected_heat);
        assert_eq!(
            species_nmol(&result.products[&port("HEATER", 1)], CH4),
            remaining_methane
        );
        assert_eq!(species_nmol(&result.products[&port("HEATER", 1)], O2), 0);
        assert_closed(&result, settings);
    }
    let settings = Settings {
        flare_oxygen_umol: 0,
        ..Settings::default()
    };
    let result = run_case(settings).unwrap();
    let flare = &result.products[&port("FLARE", 0)];
    assert_eq!(species_nmol(flare, H2S), 1_000_000);
    assert_eq!(species_nmol(flare, SO2), 0);
    assert_eq!(species_nmol(flare, CH4), 278_000_000);
    assert_eq!(species_nmol(flare, WATER), 0);
    assert_eq!(result.units[&id("FLARE")].heat_into_unit_j, 0);
    assert_closed(&result, settings);
}

#[test]
fn signed_carries_close_and_an_unavailable_energy_quantum_refuses() {
    for carry in [-731, 731] {
        let settings = Settings {
            psa_methane_carry_nmol: carry,
            ..Settings::default()
        };
        let result = run_case(settings).unwrap();
        assert_closed(&result, settings);
        let product_methane = species_nmol(&result.products[&port("PSA", 0)], CH4);
        let tail_methane = species_nmol(&result.units[&id("PSA")].outlets[1], CH4);
        assert_eq!(
            product_methane + tail_methane,
            1_000_000_000 + i128::from(carry)
        );
    }
    // At this small feed, p=54/1000 assigns -118 J to delivered gas while
    // its actual 267 umol of CO2 evaluates to -117 J at the declared 300 K.
    // No oxygen means no reaction release to cover that one-joule difference.
    let error = run_case(Settings {
        feed_percent: 1,
        makeup_ch4_umol: 0,
        burner_oxygen_umol: 0,
        fuel_demand_j: 640,
        ..Settings::default()
    })
    .unwrap_err();
    assert!(matches!(
        error,
        forl_flowsheet::RunError::Kernel {
            source: fixture::ExampleError::FiredHeater(
                forl_flowsheet::network::fired_heater::FiredHeaterError::FlueStateRequiresHeat {
                    required_j: 1
                }
            ),
            ..
        }
    ));
}

#[test]
fn unsupported_controls_refuse_before_publishing_a_graph_trial() {
    for settings in [
        Settings {
            psa_purity_percent: 89,
            ..Settings::default()
        },
        Settings {
            psa_purity_percent: 100,
            ..Settings::default()
        },
        Settings {
            feed_percent: 401,
            ..Settings::default()
        },
        Settings {
            makeup_ch4_umol: -1,
            ..Settings::default()
        },
        Settings {
            burner_oxygen_umol: -1,
            ..Settings::default()
        },
        Settings {
            flare_oxygen_umol: -1,
            ..Settings::default()
        },
        Settings {
            fuel_demand_j: 10_000_001,
            ..Settings::default()
        },
        Settings {
            requested_heat_j: 2_000_001,
            ..Settings::default()
        },
        Settings {
            relief_percent: 1001,
            ..Settings::default()
        },
        Settings {
            psa_methane_carry_nmol: 1000,
            ..Settings::default()
        },
        Settings {
            feed_percent: 0,
            psa_methane_carry_nmol: 1,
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
fn repeated_graph_runs_preserve_products_actual_heat_and_complete_receipts() {
    let settings = Settings::default();
    let first = run_case(settings).unwrap();
    let second = run_case(settings).unwrap();
    assert_eq!(first.products, second.products);
    assert_eq!(first.units, second.units);
    assert_eq!(first.state, second.state);
    assert_eq!(first.receipt.digest(), second.receipt.digest());
    assert_eq!(first.receipt.energy.digest, second.receipt.energy.digest);
    assert_closed(&first, settings);
}
