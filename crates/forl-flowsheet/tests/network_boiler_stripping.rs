#[allow(dead_code)]
#[path = "../examples/boiler_stripping.rs"]
mod fixture;
use fixture::{
    CH4, CO2, Case, H2S, N2, NH3, O2, SO2, SOUR_H2S_UMOL, SOUR_NH3_UMOL, SOUR_WATER_UMOL, Settings,
    WATER, id, port, run_case, species_nmol,
};
use forl_flowsheet::{RunError, UtilityKind};

fn contaminants(case: &Case) -> (i128, i128) {
    let water = &case.plant.products[&port("SWS", 0)];
    (species_nmol(water, H2S), species_nmol(water, NH3))
}

fn assert_external_boundary(settings: Settings, case: &Case) {
    // Independent molecular formula projection of every final external outlet.
    // Boiler combustion water is distinct from generated feedwater steam; both
    // are included exactly once. Internal header transfers are not new feeds.
    let mut atoms = [0_i128; 5]; // H,C,N,O,S
    for stream in case.plant.products.values() {
        for (component, formula) in [
            (WATER, [2, 0, 0, 1, 0]),
            (H2S, [2, 0, 0, 0, 1]),
            (NH3, [3, 0, 1, 0, 0]),
            (CH4, [4, 1, 0, 0, 0]),
            (O2, [0, 0, 0, 2, 0]),
            (N2, [0, 0, 2, 0, 0]),
            (CO2, [0, 1, 0, 2, 0]),
            (SO2, [0, 0, 0, 2, 1]),
        ] {
            let amount = species_nmol(stream, component);
            for (total, count) in atoms.iter_mut().zip(formula) {
                *total += amount * count;
            }
        }
    }
    let water = i128::from(SOUR_WATER_UMOL + settings.feedwater_umol);
    let hydrogen_sulfide = i128::from(SOUR_H2S_UMOL);
    let ammonia = i128::from(SOUR_NH3_UMOL);
    let methane = i128::from(settings.methane_umol);
    let oxygen = i128::from(settings.oxygen_umol);
    let expected = [
        2 * water + 2 * hydrogen_sulfide + 3 * ammonia + 4 * methane,
        methane,
        ammonia + 8 * oxygen,
        water + 2 * oxygen,
        hydrogen_sulfide,
    ];
    assert_eq!(atoms, expected.map(|amount| amount * 1000));
    assert_eq!(case.plant.receipt.energy.residual_j, 0);
    assert_eq!(case.plant.receipt.energy.shaft_work_by_plant_j, 0);
    assert_eq!(case.plant.receipt.units.len(), 4);
    assert_eq!(case.plant.receipt.passes, 1);
    assert_eq!(
        case.plant.units[&id("BOILER")].heat_into_unit_j,
        -(case.boiler.rejected_heat_j as i64)
    );
    assert_eq!(
        case.boiler.absorbed_heat_j + case.boiler.rejected_heat_j,
        case.boiler.combustion_release_j
    );
    assert!(case.boiler.absorbed_heat_j <= case.boiler.recoverable_heat_j);
    assert_eq!(
        case.boiler.generated_steam_nmol + case.boiler.unused_feedwater_nmol,
        settings.feedwater_umol as u64 * 1000
    );
}

#[test]
fn actual_combustion_funds_steam_and_treatment_with_no_inferred_external_fuel_heat() {
    let settings = Settings::default();
    let case = run_case(settings).unwrap();
    assert_eq!(case.boiler.combustion_release_j, 610_400);
    assert_eq!(case.boiler.recoverable_heat_j, 488_320);
    assert_eq!(case.boiler.absorbed_heat_j, 475_200);
    assert_eq!(case.boiler.rejected_heat_j, 135_200);
    assert_eq!(case.boiler.generated_steam_nmol, 8_000_000_000);
    assert_eq!(case.hp.delivered_water_nmol, 2_000_000_000);
    assert_eq!(case.lp.delivered_water_nmol, 6_000_000_000);
    assert_eq!(contaminants(&case), (100_000_000, 100_000_000));
    // Steam at550K carries32400J more than the SWS400K outlet carrier.
    // Its supplied sensible energy reduces the separate stripping heat duty.
    assert_eq!(case.plant.receipt.utilities[0].used_j, 202_050);
    assert_eq!(case.plant.receipt.energy.boundary_inlet_j, 0);
    assert_eq!(case.plant.receipt.energy.boundary_outlet_j, 66_850);
    assert_eq!(case.plant.receipt.energy.heat_into_plant_j, 66_850);
    assert_eq!(
        species_nmol(&case.plant.products[&port("BOILER", 2)], CO2),
        2_000_000_000
    );
    assert_external_boundary(settings, &case);
}

#[test]
fn fuel_and_oxygen_shortages_reduce_real_steam_and_leave_more_liquid_contaminants() {
    for settings in [
        Settings {
            methane_umol: 1_000_000,
            oxygen_umol: 2_000_000,
            ..Settings::default()
        },
        Settings {
            oxygen_umol: 2_000_000,
            ..Settings::default()
        },
    ] {
        let case = run_case(settings).unwrap();
        // Independent gross heat:305200J for1molCH4 with2molO2+8molN2;
        // an additional unburned molCH4 at400K consumes1600J of that release.
        let expected_release = if settings.methane_umol == 1_000_000 {
            305_200
        } else {
            303_600
        };
        assert_eq!(case.boiler.combustion_release_j, expected_release);
        assert!(case.boiler.fuel_limited);
        assert!((4_080_000_000..4_120_000_000).contains(&case.boiler.generated_steam_nmol));
        assert!((2_080_000_000..2_120_010_000).contains(&case.lp.delivered_water_nmol));
        assert!(contaminants(&case).0 > 600_000_000);
        assert!(contaminants(&case).1 > 300_000_000);
        assert_eq!(case.oxygen_limited, settings.methane_umol == 2_000_000);
        let flue = &case.plant.products[&port("BOILER", 2)];
        assert_eq!(species_nmol(flue, CO2), 1_000_000_000);
        assert_eq!(
            species_nmol(flue, CH4),
            i128::from(settings.methane_umol - 1_000_000) * 1000
        );
        assert_external_boundary(settings, &case);
    }
}

#[test]
fn fuel_or_oxygen_outage_cannot_manufacture_steam_or_remove_contaminants() {
    for settings in [
        Settings {
            methane_umol: 0,
            ..Settings::default()
        },
        Settings {
            oxygen_umol: 0,
            ..Settings::default()
        },
    ] {
        let case = run_case(settings).unwrap();
        assert_eq!(case.boiler.generated_steam_nmol, 0);
        assert_eq!(case.boiler.combustion_release_j, 0);
        assert_eq!(case.boiler.unused_feedwater_nmol, 8_000_000_000);
        assert_eq!(case.lp.delivered_water_nmol, 0);
        assert_eq!(contaminants(&case), (1_000_000_000, 400_000_000));
        assert_eq!(case.plant.receipt.utilities[0].used_j, 230_880);
        assert_eq!(
            species_nmol(&case.plant.products[&port("BOILER", 2)], CO2),
            0
        );
        assert_external_boundary(settings, &case);
    }
}

#[test]
fn a_feedwater_outage_rejects_available_heat_without_turning_combustion_water_into_steam_supply() {
    let settings = Settings {
        feedwater_umol: 0,
        ..Settings::default()
    };
    let case = run_case(settings).unwrap();
    assert_eq!(case.boiler.generated_steam_nmol, 0);
    assert_eq!(case.boiler.absorbed_heat_j, 0);
    assert_eq!(case.boiler.rejected_heat_j, 610_400);
    assert_eq!(
        species_nmol(&case.plant.products[&port("BOILER", 2)], WATER),
        4_000_000_000
    );
    assert_eq!(contaminants(&case), (1_000_000_000, 400_000_000));
    assert_external_boundary(settings, &case);
}

#[test]
fn water_and_nameplate_limits_bind_actual_generation_and_preserve_unused_water() {
    for settings in [
        Settings {
            feedwater_umol: 5_000_000,
            ..Settings::default()
        },
        Settings {
            maximum_steam_umol: 5_000_000,
            ..Settings::default()
        },
    ] {
        let case = run_case(settings).unwrap();
        assert_eq!(case.boiler.generated_steam_nmol, 5_000_000_000);
        assert_eq!(case.boiler.absorbed_heat_j, 297_000);
        assert_eq!(case.lp.delivered_water_nmol, 3_000_000_000);
        assert_eq!(contaminants(&case), (500_000_000, 300_000_000));
        assert_eq!(case.plant.receipt.utilities[0].used_j, 216_550);
        assert_eq!(
            case.boiler.water_limited,
            settings.feedwater_umol == 5_000_000
        );
        assert_eq!(
            case.boiler.capacity_limited,
            settings.maximum_steam_umol == 5_000_000
        );
        assert_external_boundary(settings, &case);
    }
}

#[test]
fn higher_priority_steam_demand_competes_for_the_same_fuel_funded_supply() {
    let settings = Settings {
        hp_demand_umol: 5_000_000,
        ..Settings::default()
    };
    let case = run_case(settings).unwrap();
    assert_eq!(case.boiler.generated_steam_nmol, 8_000_000_000);
    assert_eq!(case.hp.delivered_water_nmol, 5_000_000_000);
    assert_eq!(case.lp.delivered_water_nmol, 3_000_000_000);
    assert_eq!(contaminants(&case), (500_000_000, 300_000_000));
    assert_external_boundary(settings, &case);
}

#[test]
fn stripping_still_requires_its_actual_independent_heating_service() {
    let exact = run_case(Settings {
        available_stripping_heat_j: 202_050,
        ..Settings::default()
    })
    .unwrap();
    assert_eq!(exact.plant.receipt.utilities[0].used_j, 202_050);
    let error = run_case(Settings {
        available_stripping_heat_j: 202_049,
        ..Settings::default()
    })
    .unwrap_err();
    assert!(matches!(
        error,
        RunError::UtilityCapacity {
            kind: UtilityKind::Heating,
            used_j: 202_050,
            maximum_j: 202_049,
            ..
        }
    ));
}

#[test]
fn complete_receipts_repeat_and_invalid_controls_refuse_before_execution() {
    let a = run_case(Settings::default()).unwrap();
    let b = run_case(Settings::default()).unwrap();
    assert_eq!(a.plant.receipt.digest(), b.plant.receipt.digest());
    assert_eq!(a.plant.products, b.plant.products);
    for settings in [
        Settings {
            methane_umol: -1,
            ..Settings::default()
        },
        Settings {
            oxygen_umol: -1,
            ..Settings::default()
        },
        Settings {
            feedwater_umol: -1,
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
