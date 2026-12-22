#[allow(dead_code)]
#[path = "../examples/steam_stripping.rs"]
mod fixture;
use fixture::{
    Case, H2S, NH3, SOUR_H2S_UMOL, SOUR_NH3_UMOL, SOUR_WATER_UMOL, Settings, WATER, id, port,
    run_case, species_nmol,
};
use forl_flowsheet::network::FlowEnthalpyPort;
use forl_flowsheet::{RunError, UtilityKind};
use forl_unitops::network::steam::SteamDeliveryStatus;

fn residuals(case: &Case) -> (i128, i128) {
    let water = &case.plant.products[&port("SWS", 0)];
    (species_nmol(water, H2S), species_nmol(water, NH3))
}
fn assert_boundary(settings: Settings, case: &Case) {
    // Each nonreacting species must appear exactly once at the external
    // boundary; internal HP surplus and LP delivery are not new supplies.
    for (component, expected_umol) in [
        (WATER, SOUR_WATER_UMOL + settings.supply_water_umol),
        (H2S, SOUR_H2S_UMOL),
        (NH3, SOUR_NH3_UMOL),
    ] {
        assert_eq!(
            case.plant
                .products
                .values()
                .map(|s| species_nmol(s, component))
                .sum::<i128>(),
            1000 * i128::from(expected_umol)
        );
    }
    assert_eq!(case.plant.receipt.energy.residual_j, 0);
    assert_eq!(case.plant.receipt.units.len(), 3);
    assert_eq!(case.plant.receipt.passes, 1);
    assert!(case.plant.state.tears.is_empty());
    assert_eq!(case.plant.units[&id("HP")].heat_into_unit_j, 0);
    assert_eq!(case.plant.units[&id("LP")].heat_into_unit_j, 0);
    assert_eq!(case.plant.receipt.energy.shaft_work_by_plant_j, 0);
}

#[test]
fn physical_high_pressure_surplus_drives_actual_sour_water_stripping() {
    let settings = Settings::default();
    let case = run_case(settings).unwrap();
    assert_eq!(case.hp_consumers[0].delivered_water_nmol, 2_000_000_000);
    assert_eq!(case.lp_consumers[0].delivered_water_nmol, 6_000_000_000);
    assert_eq!(case.hp_consumers[0].status, SteamDeliveryStatus::Met);
    assert_eq!(case.lp_consumers[0].status, SteamDeliveryStatus::Met);
    assert_eq!(residuals(&case), (100_000_000, 100_000_000));
    let acid = &case.plant.products[&port("SWS", 1)];
    assert_eq!(species_nmol(acid, WATER), 6_000_000_000);
    assert_eq!(species_nmol(acid, H2S), 900_000_000);
    assert_eq!(species_nmol(acid, NH3), 300_000_000);
    // Supplied calorics: 230880J to heat all sour liquid, plus100kJ/kg
    // to vaporize0.0306kg H2S and0.0051kg NH3. Steam exits at its inlet h.
    assert_eq!(case.plant.receipt.utilities[0].used_j, 234_450);
    assert_eq!(case.plant.receipt.energy.boundary_inlet_j, 432_000);
    assert_eq!(case.plant.receipt.energy.boundary_outlet_j, 666_450);
    assert_boundary(settings, &case);
}

#[test]
fn reduced_real_supply_leaves_more_sulfur_and_ammonia_in_the_water() {
    let settings = Settings {
        supply_water_umol: 5_000_000,
        ..Settings::default()
    };
    let case = run_case(settings).unwrap();
    assert_eq!(case.hp_consumers[0].delivered_water_nmol, 2_000_000_000);
    assert_eq!(case.lp_consumers[0].delivered_water_nmol, 3_000_000_000);
    assert_eq!(case.lp_consumers[0].unserved_water_nmol, 3_000_000_000);
    assert_eq!(
        case.lp_consumers[0].status,
        SteamDeliveryStatus::SupplyLimited
    );
    assert!(case.lp_consumers[0].binding_passport.is_some());
    assert_eq!(residuals(&case), (500_000_000, 300_000_000));
    assert_eq!(case.plant.receipt.utilities[0].used_j, 232_750);
    assert_boundary(settings, &case);
}

#[test]
fn high_pressure_priority_competes_with_low_pressure_treatment_for_the_same_water() {
    let settings = Settings {
        hp_demand_umol: 5_000_000,
        ..Settings::default()
    };
    let case = run_case(settings).unwrap();
    assert_eq!(case.hp_consumers[0].delivered_water_nmol, 5_000_000_000);
    assert_eq!(case.lp_consumers[0].delivered_water_nmol, 3_000_000_000);
    assert_eq!(residuals(&case), (500_000_000, 300_000_000));
    let baseline = run_case(Settings::default()).unwrap();
    assert!(residuals(&case).0 > residuals(&baseline).0);
    assert!(residuals(&case).1 > residuals(&baseline).1);
    assert_ne!(case.plant.receipt.digest(), baseline.plant.receipt.digest());
    assert_boundary(settings, &case);
}

#[test]
fn a_source_pressure_failure_preserves_the_unused_supply_instead_of_stripping() {
    let settings = Settings {
        supply_pressure_pa: 1_000_000,
        ..Settings::default()
    };
    let case = run_case(settings).unwrap();
    assert!(!case.hp_sources[0].admitted_to_header);
    assert!(case.hp_sources[0].binding_passport.is_some());
    let unused = &case.plant.products[&port("HP", 2)];
    assert_eq!(species_nmol(unused, WATER), 8_000_000_000);
    assert_eq!(
        unused
            .flow_enthalpy_on(case.plant.receipt.energy.reference)
            .unwrap(),
        432_000
    );
    assert_eq!(case.lp_consumers[0].delivered_water_nmol, 0);
    assert_eq!(residuals(&case), (1_000_000_000, 400_000_000));
    assert_eq!(case.plant.receipt.utilities[0].used_j, 230_880);
    assert_boundary(settings, &case);
}

#[test]
fn cold_or_uncharacterized_water_cannot_be_used_as_free_stripping_steam() {
    for settings in [
        Settings {
            hot_supply: false,
            ..Settings::default()
        },
        Settings {
            quality_known: false,
            ..Settings::default()
        },
    ] {
        let case = run_case(settings).unwrap();
        let status = if settings.quality_known {
            SteamDeliveryStatus::QualityLimited
        } else {
            SteamDeliveryStatus::QualityUnspecified
        };
        assert_eq!(case.hp_consumers[0].status, status);
        assert_eq!(case.lp_consumers[0].status, status);
        assert_eq!(case.lp_consumers[0].delivered_water_nmol, 0);
        assert_eq!(residuals(&case), (1_000_000_000, 400_000_000));
        assert_eq!(
            species_nmol(&case.plant.products[&port("LP", 1)], WATER),
            8_000_000_000
        );
        assert_boundary(settings, &case);
    }
}

#[test]
fn a_complete_supply_outage_retains_all_sour_contaminants() {
    let settings = Settings {
        supply_water_umol: 0,
        ..Settings::default()
    };
    let case = run_case(settings).unwrap();
    assert_eq!(
        case.hp_consumers[0].status,
        SteamDeliveryStatus::SupplyLimited
    );
    assert_eq!(
        case.lp_consumers[0].status,
        SteamDeliveryStatus::SupplyLimited
    );
    assert_eq!(residuals(&case), (1_000_000_000, 400_000_000));
    for c in [WATER, H2S, NH3] {
        assert_eq!(species_nmol(&case.plant.products[&port("SWS", 1)], c), 0);
    }
    assert_boundary(settings, &case);
}

#[test]
fn excess_low_pressure_material_is_an_explicit_vent_product() {
    let settings = Settings {
        supply_water_umol: 10_000_000,
        ..Settings::default()
    };
    let case = run_case(settings).unwrap();
    let vent = &case.plant.products[&port("LP", 1)];
    assert_eq!(species_nmol(vent, WATER), 2_000_000_000);
    assert_eq!(
        vent.flow_enthalpy_on(case.plant.receipt.energy.reference)
            .unwrap(),
        108_000
    );
    assert_eq!(residuals(&case), (100_000_000, 100_000_000));
    assert_boundary(settings, &case);
}

#[test]
fn actual_stripping_heat_is_bounded_even_when_steam_material_is_available() {
    let equal = run_case(Settings {
        available_stripping_heat_j: 234_450,
        ..Settings::default()
    })
    .unwrap();
    assert_eq!(equal.plant.receipt.utilities[0].used_j, 234_450);
    let error = run_case(Settings {
        available_stripping_heat_j: 234_449,
        ..Settings::default()
    })
    .unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(matches!(
        error,
        RunError::UtilityCapacity {
            kind: UtilityKind::Heating,
            used_j: 234_450,
            maximum_j: 234_449,
            ..
        }
    ));
}

#[test]
fn irregular_quantized_supply_repeats_and_invalid_operating_inputs_refuse() {
    let settings = Settings {
        supply_water_umol: 8_000_003,
        ..Settings::default()
    };
    let a = run_case(settings).unwrap();
    let b = run_case(settings).unwrap();
    assert_eq!(a.plant.products, b.plant.products);
    assert_eq!(a.plant.receipt.digest(), b.plant.receipt.digest());
    assert_boundary(settings, &a);
    for settings in [
        Settings {
            supply_water_umol: -1,
            ..Settings::default()
        },
        Settings {
            supply_pressure_pa: 0,
            ..Settings::default()
        },
        Settings {
            hp_demand_umol: -1,
            ..Settings::default()
        },
        Settings {
            available_stripping_heat_j: -1,
            ..Settings::default()
        },
    ] {
        assert_eq!(
            run_case(settings)
                .unwrap_err()
                .refusal_code_with(fixture::ExampleError::refusal_code),
            Some(110)
        );
    }
}
