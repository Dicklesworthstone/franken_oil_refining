#[allow(dead_code)]
#[path = "../examples/sulfur_recovery.rs"]
mod fixture;

use fixture::{
    CH4, CO, CO2, H2, H2S, N2, NH3, O2, SO2, SULFUR, Settings, WATER, air_nitrogen_umol, id, port,
    run_case, species_nmol, unoxidized_sulfur_nmol,
};
use forl_flowsheet::FlowsheetResult;
use forl_flowsheet::network::{FlowEnthalpyPort, ProcessStream};

/// Count atoms directly from external molecular inventories, independently of
/// the graph's element projector and its stored closure receipt.
fn assert_external_atoms(result: &FlowsheetResult, settings: Settings) {
    let amount = |component| -> i128 {
        result
            .products
            .values()
            .map(|stream| species_nmol(stream, component))
            .sum()
    };
    let sulfur_in = 1000 * i128::from(settings.acid_h2s_umol) + i128::from(settings.h2s_carry_nmol);
    let co2_in = 1000 * i128::from(settings.acid_h2s_umol / 10);
    let nh3_in = 1000 * i128::from(settings.acid_h2s_umol / 50);
    let water_in = 1000 * i128::from(settings.acid_h2s_umol / 20);
    let oxygen_in =
        1000 * i128::from(settings.furnace_oxygen_umol + settings.incinerator_oxygen_umol);
    let nitrogen_in = 1000
        * i128::from(
            air_nitrogen_umol(settings.furnace_oxygen_umol)
                + air_nitrogen_umol(settings.incinerator_oxygen_umol),
        );
    assert_eq!(amount(CO) + amount(CO2) + amount(CH4), co2_in, "carbon");
    assert_eq!(
        2 * amount(H2S) + 3 * amount(NH3) + 2 * amount(WATER) + 2 * amount(H2) + 4 * amount(CH4),
        2 * sulfur_in + 3 * nh3_in + 2 * water_in,
        "hydrogen"
    );
    assert_eq!(
        amount(H2S) + amount(SO2) + amount(SULFUR),
        sulfur_in,
        "sulfur"
    );
    assert_eq!(
        amount(NH3) + 2 * amount(N2),
        nh3_in + 2 * nitrogen_in,
        "nitrogen"
    );
    assert_eq!(
        2 * amount(SO2) + amount(WATER) + 2 * amount(O2) + amount(CO) + 2 * amount(CO2),
        water_in + 2 * oxygen_in + 2 * co2_in,
        "oxygen"
    );
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(result.receipt.energy.cumulative_abs_residual_j, 0);
}

/// Independent arithmetic for the example's declared synthetic gas calorics:
/// nmol * molecular g/mol / 1e12 gives kg. No thermo package is called here.
fn expected_stack_enthalpy(stream: &ProcessStream) -> i64 {
    let t = fixture::STACK_TEMPERATURE_K - 300.0;
    let terms = [
        (H2S, 34.0, -1_000_000.0 + 1200.0 * t),
        (SO2, 64.0, -4_000_000.0 + 800.0 * t),
        (SULFUR, 32.0, 50_000.0 + 700.0 * t),
        (NH3, 17.0, -2_000_000.0 + 2100.0 * t),
        (WATER, 18.0, -13_600_000.0 + 4000.0 * t),
        (O2, 32.0, 910.0 * t),
        (N2, 28.0, 1000.0 * t),
        (CO2, 44.0, -9_000_000.0 + 900.0 * t),
        (H2, 2.0, 14_000.0 * t),
        (CO, 28.0, -4_000_000.0 + 1000.0 * t),
        (CH4, 16.0, -4_000_000.0 + 2500.0 * t),
    ];
    terms
        .into_iter()
        .map(|(component, molecular_weight, specific_h)| {
            species_nmol(stream, component) as f64 * molecular_weight / 1e12 * specific_h
        })
        .sum::<f64>()
        .round_ties_even() as i64
}

#[test]
fn nominal_chain_closes_atoms_and_independent_formation_sensible_and_latent_energy() {
    let settings = Settings::default();
    let result = run_case(settings).unwrap();
    assert_eq!(result.receipt.units.len(), 5);
    assert_eq!(result.receipt.passes, 1);
    assert!(result.state.tears.is_empty());
    let furnace = &result.units[&id("FURNACE")].outlets[0];
    assert_eq!(species_nmol(furnace, H2S), 4_000_000_000);
    assert_eq!(species_nmol(furnace, SO2), 2_000_000_000);
    assert_eq!(species_nmol(furnace, O2), 0);
    assert_eq!(species_nmol(furnace, NH3), 0);
    let sulfur = &result.products[&port("CLAUS", 1)];
    let stack = &result.products[&port("INCINERATOR", 0)];
    // 1 - (1-.65)*(1-.70)*(1-.70) = .9685, with aligned exact extents.
    assert_eq!(species_nmol(sulfur, SULFUR), 5_811_000_000);
    assert_eq!(species_nmol(stack, SO2), 189_000_000);
    assert_eq!(unoxidized_sulfur_nmol(stack), 0);
    assert_eq!(species_nmol(stack, WATER), 6_480_000_000);
    assert_external_atoms(&result, settings);

    let energy = &result.receipt.energy;
    let stack_j = expected_stack_enthalpy(stack);
    let sulfur_j = (species_nmol(sulfur, SULFUR) as f64 * 32.0 / 1e12
        * 700.0
        * (fixture::SULFUR_TEMPERATURE_K - 300.0))
        .round_ties_even() as i64;
    // The four acid-gas species at 350 K give -504397.8 J; both 300 K
    // synthetic air feeds carry zero reference enthalpy.
    assert_eq!(energy.boundary_inlet_j, -504_398);
    assert_eq!(stack.flow_enthalpy_on(energy.reference).unwrap(), stack_j);
    assert_eq!(sulfur.flow_enthalpy_on(energy.reference).unwrap(), sulfur_j);
    assert_eq!(
        energy.boundary_outlet_j,
        i128::from(stack_j) + i128::from(sulfur_j)
    );
    let actual_heat: i128 = result
        .units
        .values()
        .map(|unit| i128::from(unit.heat_into_unit_j))
        .sum();
    assert_eq!(energy.heat_into_plant_j, actual_heat);
    assert_eq!(
        -504_398 + actual_heat - i128::from(stack_j) - i128::from(sulfur_j),
        0
    );
    assert!(result.units[&id("CLAUS")].heat_into_unit_j < 0);
    assert!(
        result
            .units
            .values()
            .all(|unit| unit.shaft_work_by_unit_j == 0)
    );
}

#[test]
fn actual_furnace_air_moves_the_ratio_and_recovery_in_both_directions() {
    let nominal = run_case(Settings::default()).unwrap();
    let under = Settings {
        furnace_oxygen_umol: 1_590_000,
        ..Settings::default()
    };
    let low = run_case(under).unwrap();
    let over = Settings {
        furnace_oxygen_umol: 4_590_000,
        ..Settings::default()
    };
    let high = run_case(over).unwrap();
    let low_furnace = &low.units[&id("FURNACE")].outlets[0];
    let high_furnace = &high.units[&id("FURNACE")].outlets[0];
    assert_eq!(
        species_nmol(low_furnace, H2S),
        5 * species_nmol(low_furnace, SO2)
    );
    assert_eq!(
        species_nmol(high_furnace, H2S),
        species_nmol(high_furnace, SO2)
    );
    let recovered =
        |result: &FlowsheetResult| species_nmol(&result.products[&port("CLAUS", 1)], SULFUR);
    assert_eq!(recovered(&low), 0, "the r=5 quadratic is clamped to zero");
    assert!(recovered(&high) < recovered(&nominal));
    assert_eq!(
        species_nmol(&low.products[&port("INCINERATOR", 0)], SO2),
        6_000_000_000
    );
    assert_external_atoms(&low, under);
    assert_external_atoms(&high, over);
}

#[test]
fn reduced_converter_activity_raises_the_actual_stack_sulfur_load() {
    let nominal = run_case(Settings::default()).unwrap();
    let settings = Settings {
        stage_activity: 0.5,
        ..Settings::default()
    };
    let reduced = run_case(settings).unwrap();
    let sulfur =
        |result: &FlowsheetResult| species_nmol(&result.products[&port("CLAUS", 1)], SULFUR);
    let stack =
        |result: &FlowsheetResult| species_nmol(&result.products[&port("INCINERATOR", 0)], SO2);
    assert!(sulfur(&reduced) < sulfur(&nominal));
    assert!(stack(&reduced) > stack(&nominal));
    assert_eq!(sulfur(&reduced) + stack(&reduced), 6_000_000_000);
    assert_eq!(nominal.receipt.graph, reduced.receipt.graph);
    assert_ne!(nominal.receipt.kernels, reduced.receipt.kernels);
    assert_external_atoms(&reduced, settings);
}

#[test]
fn incinerator_oxygen_shortage_leaves_real_sulfur_instead_of_claiming_complete_combustion() {
    let settings = Settings {
        incinerator_oxygen_umol: 0,
        ..Settings::default()
    };
    let result = run_case(settings).unwrap();
    let tail = &result.units[&id("CLAUS")].outlets[0];
    let stack = &result.products[&port("INCINERATOR", 0)];
    assert_eq!(species_nmol(stack, H2S), 126_000_000);
    assert_eq!(species_nmol(stack, SO2), 63_000_000);
    assert_eq!(species_nmol(stack, H2S), species_nmol(tail, H2S));
    assert_eq!(
        unoxidized_sulfur_nmol(stack) + species_nmol(stack, SO2),
        189_000_000
    );
    assert!(
        result.units[&id("INCINERATOR")]
            .reaction_extents
            .iter()
            .all(|(_, extent)| extent.0 == 0)
    );
    assert_external_atoms(&result, settings);
}

#[test]
fn odd_and_carried_sulfur_stays_explicit_at_the_reaction_grain() {
    for carry in [-731, 731] {
        let settings = Settings {
            acid_h2s_umol: 6_000_001,
            h2s_carry_nmol: carry,
            ..Settings::default()
        };
        let result = run_case(settings).unwrap();
        let sulfur = &result.products[&port("CLAUS", 1)];
        let stack = &result.products[&port("INCINERATOR", 0)];
        let unoxidized = unoxidized_sulfur_nmol(stack);
        assert!(
            unoxidized > 0 && unoxidized < 2000,
            "whole reaction extents retain the final grain: {unoxidized}"
        );
        assert!(
            species_nmol(stack, O2) > 0,
            "grain residue persists despite available oxygen"
        );
        assert_eq!(
            species_nmol(sulfur, SULFUR) + species_nmol(stack, SO2) + unoxidized,
            6_000_001_000 + i128::from(carry)
        );
        assert_external_atoms(&result, settings);
    }
}

#[test]
fn cold_furnace_carries_ammonia_to_the_next_unit_without_losing_nitrogen() {
    let settings = Settings {
        furnace_temperature_k: 1400.0,
        ..Settings::default()
    };
    let result = run_case(settings).unwrap();
    let furnace = &result.units[&id("FURNACE")].outlets[0];
    let tail = &result.units[&id("CLAUS")].outlets[0];
    assert_eq!(species_nmol(furnace, NH3), 120_000_000);
    assert_eq!(species_nmol(tail, NH3), 120_000_000);
    // This fixture deliberately supplies a second hot oxidizer. Its actual
    // oxygen-supported nitrogen destruction is separate from the cold furnace.
    assert_eq!(
        species_nmol(&result.products[&port("INCINERATOR", 0)], NH3),
        0
    );
    assert_external_atoms(&result, settings);
}

#[test]
fn replay_empty_inputs_and_capacity_refusals_remain_deterministic() {
    let settings = Settings::default();
    let first = run_case(settings).unwrap();
    let second = run_case(settings).unwrap();
    assert_eq!(first.products, second.products);
    assert_eq!(first.receipt.digest(), second.receipt.digest());
    let empty_settings = Settings {
        acid_h2s_umol: 0,
        furnace_oxygen_umol: 0,
        incinerator_oxygen_umol: 0,
        ..settings
    };
    let empty = run_case(empty_settings).unwrap();
    assert!(
        empty
            .products
            .values()
            .all(|stream| stream.inventory.rows().is_empty())
    );
    assert_eq!(empty.receipt.energy.heat_into_plant_j, 0);
    assert_external_atoms(&empty, empty_settings);
    let capacity = run_case(Settings {
        acid_h2s_umol: 8_000_000,
        ..settings
    })
    .unwrap_err();
    assert_eq!(
        capacity.refusal_code_with(fixture::ExampleError::refusal_code),
        Some(111)
    );
    let invalid = run_case(Settings {
        stage_activity: f64::NAN,
        ..settings
    })
    .unwrap_err();
    assert_eq!(
        invalid.refusal_code_with(fixture::ExampleError::refusal_code),
        Some(110)
    );
}
