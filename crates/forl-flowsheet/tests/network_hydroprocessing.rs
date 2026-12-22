#[allow(dead_code)]
#[path = "../examples/hydroprocessing.rs"]
mod fixture;

use fixture::{
    CHARGE_UMOL, ExampleError, H2, H2S, NH3, Settings, WATER, id, oil_atoms, port, run_case,
    species_nmol,
};
use forl_flowsheet::network::stripping::StrippingKernelError;
use forl_flowsheet::{FlowsheetResult, RunError};
use forl_unitops::sws::SwsError;

// Reconstruct the external balance independently. No internal reactor outlet
// or rich wash is an additional supply of sulfur, nitrogen or hydrogen.
fn closed(s: Settings) -> FlowsheetResult {
    let r = run_case(s).unwrap();
    assert_eq!(r.receipt.passes, 1);
    assert_eq!(r.receipt.units.len(), 6);
    assert_eq!(r.products.len(), 5);
    let oil = oil_atoms(&r);
    let sulfur = CHARGE_UMOL[2] - oil[2];
    let nitrogen = CHARGE_UMOL[3] - oil[3];
    assert_eq!(r.units[&id("HDS")].reaction_extents[0].1.0, sulfur);
    assert_eq!(r.units[&id("HDN")].reaction_extents[0].1.0, nitrogen);
    assert_eq!(oil[0], CHARGE_UMOL[0]);
    assert_eq!(oil[1], CHARGE_UMOL[1] + 2 * sulfur + 5 * nitrogen);
    assert_eq!(oil[4..], CHARGE_UMOL[4..]);
    let nmol = |ix| {
        r.products
            .values()
            .map(|stream| species_nmol(stream, ix))
            .sum::<i128>()
    };
    assert_eq!(nmol(H2S), 1000 * i128::from(sulfur));
    assert_eq!(nmol(NH3), 1000 * i128::from(nitrogen));
    assert_eq!(
        nmol(H2),
        1000 * i128::from(s.hydrogen_umol - 2 * sulfur - 4 * nitrogen)
    );
    assert_eq!(nmol(WATER), 1000 * i128::from(s.wash_umol + s.steam_umol));
    assert_eq!(
        species_nmol(&r.products[&port("SWS", 0)], WATER),
        1000 * i128::from(s.wash_umol)
    );
    assert_eq!(
        species_nmol(&r.products[&port("SWS", 1)], WATER),
        1000 * i128::from(s.steam_umol)
    );
    let energy = &r.receipt.energy;
    assert_eq!(energy.boundary_sink_j, 0);
    assert_eq!(energy.shaft_work_by_plant_j, 0);
    assert_eq!(
        energy.boundary_inlet_j + energy.heat_into_plant_j,
        energy.boundary_outlet_j
    );
    assert_eq!(energy.residual_j, 0);
    assert_eq!(energy.cumulative_abs_residual_j, 0);
    r
}

#[test]
fn mixed_hds_effluent_sets_hdn_pressure_and_feeds_actual_wash_and_stripping() {
    let r = closed(Settings::default());
    // At the HDS reference state the rate ln(2) removes half the sulfur.
    // Then y_H2 = 1.5 / (1.5 + 0.5). HDN removes 250000 * (1 - exp(-1.5)).
    assert_eq!(oil_atoms(&r)[2..4], [500_000, 55_783]);
    let residue = &r.products[&port("WASH", 0)];
    let flashed = &r.products[&port("FLASH", 1)];
    assert!(species_nmol(residue, H2) > 0);
    assert!(species_nmol(flashed, H2) > 0);
    for ix in [NH3, H2S] {
        assert!(species_nmol(residue, ix) > 0);
        assert_eq!(species_nmol(flashed, ix), 0);
        let water = species_nmol(&r.products[&port("SWS", 0)], ix);
        let recovered = species_nmol(&r.products[&port("SWS", 1)], ix);
        assert!(water > 0 && recovered > 100 * water);
    }
    // 4.5 mol steam at 18 g/mol and 2.5 MJ/kg on the synthetic datum.
    assert_eq!(r.receipt.energy.boundary_inlet_j, 202_500);
    assert!(r.units[&id("SEP")].heat_into_unit_j < 0);
    assert!(r.units[&id("SWS")].heat_into_unit_j > 0);
}

#[test]
fn tighter_supply_limits_hdn_first_then_hds_and_never_borrows_hydrogen() {
    for (hydrogen_umol, retained) in [
        (1_200_003, [500_000, 200_000]),
        (800_000, [600_000, 250_000]),
        (0, [1_000_000, 250_000]),
    ] {
        let r = closed(Settings {
            hydrogen_umol,
            ..Settings::default()
        });
        assert_eq!(oil_atoms(&r)[2..4], retained);
        let outlet = &r.units[&id("HDN")].outlets[0];
        // Three remaining micromoles cannot fund the four needed to remove another µmol of N.
        assert_eq!(
            species_nmol(outlet, H2),
            if hydrogen_umol == 1_200_003 { 3000 } else { 0 }
        );
    }
}

#[test]
fn increasing_first_bed_severity_can_leave_the_second_bed_starved() {
    let s = Settings {
        hydrogen_umol: 1_600_000,
        ..Settings::default()
    };
    let normal = closed(s);
    let hot = closed(Settings {
        hds_temperature_k: 640.0,
        ..s
    });
    assert_eq!(oil_atoms(&normal)[2..4], [500_000, 100_000]);
    assert_eq!(oil_atoms(&hot)[2..4], [200_000, 250_000]);
    assert!(species_nmol(&normal.products[&port("SWS", 1)], NH3) > 0);
    assert_eq!(species_nmol(&hot.products[&port("SWS", 1)], NH3), 0);
    assert_ne!(normal.receipt.digest(), hot.receipt.digest());
}

#[test]
fn wash_shortage_moves_contaminants_to_gas_and_steam_loss_leaves_them_in_water() {
    let s = Settings::default();
    let base = closed(s);
    let dry = closed(Settings {
        wash_umol: 15_000_000,
        ..s
    });
    let cold = closed(Settings { steam_umol: 0, ..s });
    assert_eq!(oil_atoms(&dry), oil_atoms(&base));
    assert_eq!(oil_atoms(&cold), oil_atoms(&base));
    for ix in [H2S, NH3] {
        let residue = port("WASH", 0);
        let water = port("SWS", 0);
        assert!(
            species_nmol(&dry.products[&residue], ix) > species_nmol(&base.products[&residue], ix)
        );
        assert_eq!(cold.products[&residue], base.products[&residue]);
        assert!(
            species_nmol(&cold.products[&water], ix) > species_nmol(&base.products[&water], ix)
        );
        assert_eq!(species_nmol(&cold.products[&port("SWS", 1)], ix), 0);
    }
    assert!(cold.units[&id("SWS")].heat_into_unit_j < base.units[&id("SWS")].heat_into_unit_j);
}

#[test]
fn downstream_capacity_applies_to_water_plus_actual_absorbed_load() {
    let s = Settings {
        hydrogen_umol: 0,
        wash_umol: 31_000_000,
        ..Settings::default()
    };
    closed(s); // exactly at capacity
    // Two µmol H2 convert one µmol S. The wash takes up that whole grain.
    let error = run_case(Settings {
        hydrogen_umol: 2,
        ..s
    })
    .unwrap_err();
    assert_eq!(
        error.refusal_code_with(ExampleError::refusal_code),
        Some(111)
    );
    assert!(matches!(error, RunError::Kernel {
        unit,
        source: ExampleError::Stripping(StrippingKernelError::Sws(
            SwsError::SourFeedCapacityExceeded {
                actual_nmol: 31_000_001_000, maximum_nmol: 31_000_000_000,
            },
        )),
    } if unit == id("SWS")));
}

#[test]
fn irregular_stocks_replay_and_bad_controls_refuse_before_composition() {
    let s = Settings {
        hydrogen_umol: 2_035_781,
        hds_temperature_k: 611.5,
        wash_umol: 27_777_777,
        steam_umol: 1_296_307,
    };
    let a = closed(s);
    let b = closed(s);
    assert_eq!(a.products, b.products);
    assert_eq!(a.receipt.digest(), b.receipt.digest());
    for invalid in [
        Settings {
            hydrogen_umol: -1,
            ..s
        },
        Settings {
            hds_temperature_k: f64::NAN,
            ..s
        },
        Settings { wash_umol: 0, ..s },
        Settings {
            steam_umol: -1,
            ..s
        },
    ] {
        assert_eq!(
            run_case(invalid)
                .unwrap_err()
                .refusal_code_with(ExampleError::refusal_code),
            Some(110)
        );
    }
}
