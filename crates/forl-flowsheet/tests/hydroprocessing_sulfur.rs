#[allow(dead_code)]
#[path = "../examples/hydroprocessing_sulfur.rs"]
mod fixture;

use fixture::*;
use forl_emissions::{Pollutant, SourceClass};
use forl_flowsheet::RunError;
use forl_flowsheet::network::sulfur::SulfurKernelError;
use forl_unitops::sru::SruError;

// Audit all five elements across the six external product streams, counting
// only the original oil, hydrogen, wash water, steam and single air charge.
fn closed(s: Settings) -> Case {
    let case = run_case(s).unwrap();
    let r = &case.plant;
    assert_eq!(r.receipt.passes, 1);
    assert_eq!(r.receipt.units.len(), 11);
    assert_eq!(r.products.len(), 6);
    assert!(!r.products.contains_key(&port("SWS", 1)));
    let sum = |ix| {
        r.products
            .values()
            .map(|p| species_nmol(p, ix))
            .sum::<i128>()
    };
    let oil = case.oil_atoms().map(|umol| 1000 * i128::from(umol));
    let feed = CHARGE_UMOL.map(|umol| 1000 * i128::from(umol));
    let water = 1000 * i128::from(WASH_UMOL + s.steam_umol);
    let oxygen = 1000 * i128::from(s.oxygen_umol);
    let nitrogen = 1000 * i128::from(s.oxygen_umol * 79 / 21);
    assert_eq!(oil[0] + sum(CO) + sum(CO2) + sum(CH4), feed[0]);
    assert_eq!(
        oil[1] + 2 * (sum(H2) + sum(WATER) + sum(H2S)) + 3 * sum(NH3) + 4 * sum(CH4),
        feed[1] + 2 * (1000 * i128::from(s.hydrogen_umol) + water),
    );
    assert_eq!(oil[2] + sum(H2S) + sum(SO2) + sum(SULFUR), feed[2]);
    assert_eq!(oil[3] + sum(NH3) + 2 * sum(N2), feed[3] + 2 * nitrogen);
    assert_eq!(
        oil[4] + sum(WATER) + sum(CO) + 2 * (sum(O2) + sum(SO2) + sum(CO2)),
        feed[4] + water + 2 * oxygen,
    );
    let energy = &r.receipt.energy;
    assert_eq!(
        energy.boundary_inlet_j + energy.heat_into_plant_j,
        energy.boundary_outlet_j
    );
    assert_eq!(energy.residual_j, 0);
    assert_eq!(energy.cumulative_abs_residual_j, 0);

    let sources = case.emissions.sources();
    assert_eq!(sources.len(), 1);
    let source = sources.keys().next().unwrap();
    assert_eq!(source.unit, id("INCINERATOR"));
    assert_eq!(source.class, SourceClass::SruTailGas);
    let total = case.emissions.total();
    for (pollutant, ix, mass_fg_per_nmol) in [
        (Pollutant::So2, SO2, 64_000_000),
        (Pollutant::H2s, H2S, 34_000_000),
    ] {
        let record = total.pollutant(pollutant).unwrap();
        let nmol = case.nmol("INCINERATOR", 0, ix);
        assert_eq!(record.amount_nmol(), nmol);
        assert_eq!(record.mass_fg(), nmol * mass_fg_per_nmol);
    }
    assert_eq!(
        total.elements().atoms_nmol[16],
        case.nmol("INCINERATOR", 0, H2S) + case.nmol("INCINERATOR", 0, SO2)
    );
    assert_eq!(
        case.nmol("SWS", 1, H2S),
        case.nmol("CLAUS", 1, SULFUR) + total.elements().atoms_nmol[16]
    );
    case
}

#[test]
fn actual_overhead_controls_both_oxygen_services_and_recovered_sulfur() {
    let s = Settings::default();
    let c = closed(s);
    let h2s = c.nmol("SWS", 1, H2S);
    let ammonia = c.nmol("SWS", 1, NH3);
    assert!(h2s > 0 && ammonia > 0);
    assert!(c.nmol("WASH", 0, H2S) > 0);
    assert!(c.nmol("SWS", 0, H2S) > 0);
    for ix in [H2S, NH3, WATER] {
        assert_eq!(c.nmol("AIR", 0, ix), c.nmol("SWS", 1, ix));
    }
    let demand = 3000 * (ammonia / 4000 + h2s / 6000);
    assert_eq!(c.nmol("AIR", 0, O2), demand);
    assert_eq!(
        c.nmol("AIR", 1, O2),
        1000 * i128::from(s.oxygen_umol) - demand
    );
    let balance = c.nmol("FURNACE", 0, H2S) - 2 * c.nmol("FURNACE", 0, SO2);
    assert!((0..6000).contains(&balance));
    assert!(c.nmol("FURNACE", 0, NH3) < 4000);
    let sulfur = c.nmol("CLAUS", 1, SULFUR);
    // Three nominal conversions of 65%, 70%, 70% recover about 96.85%.
    assert!((96 * h2s..97 * h2s).contains(&(100 * sulfur)));
    assert!(c.nmol("CLAUS", 0, H2S) > 0);
    assert!(c.nmol("INCINERATOR", 0, H2S) < 2000);
    assert!(c.nmol("INCINERATOR", 0, SO2) > c.nmol("CLAUS", 0, SO2));
    let replay = closed(s);
    assert_eq!(c.plant.receipt.digest(), replay.plant.receipt.digest());
    assert_eq!(c.emissions.digest(), replay.emissions.digest());
}

#[test]
fn losing_steam_or_hydrogen_reduces_actual_sulfur_and_furnace_air_demand() {
    let s = Settings::default();
    let base = closed(s);
    let scarce = closed(Settings {
        hydrogen_umol: 800_000,
        ..s
    });
    assert_eq!(scarce.oil_atoms()[2..4], [600_000, 250_000]);
    assert_eq!(scarce.nmol("SWS", 1, NH3), 0);
    assert!(scarce.nmol("SWS", 1, H2S) < base.nmol("SWS", 1, H2S));
    assert!(scarce.nmol("AIR", 0, O2) < base.nmol("AIR", 0, O2));
    assert!(scarce.nmol("CLAUS", 1, SULFUR) < base.nmol("CLAUS", 1, SULFUR));
    let cold = closed(Settings {
        steam_umol: 0,
        capacity_nmol: 0,
        ..s
    });
    assert_eq!(cold.oil_atoms(), base.oil_atoms());
    assert_eq!(
        cold.nmol("SWS", 0, H2S),
        base.nmol("SWS", 0, H2S) + base.nmol("SWS", 1, H2S)
    );
    assert_eq!(cold.nmol("AIR", 0, O2), 0);
    assert_eq!(cold.nmol("CLAUS", 1, SULFUR), 0);
    assert_eq!(cold.emissions.total().elements().atoms_nmol[16], 0);
}

#[test]
fn both_underburn_and_overburn_destroy_the_claus_ratio() {
    let s = Settings::default();
    let base = closed(s);
    for trim in [0, 300] {
        let off = closed(Settings {
            sulfur_trim_percent: trim,
            ..s
        });
        assert_eq!(off.nmol("SWS", 1, H2S), base.nmol("SWS", 1, H2S));
        assert_eq!(off.nmol("CLAUS", 1, SULFUR), 0);
        assert!(off.nmol("INCINERATOR", 0, SO2) > base.nmol("INCINERATOR", 0, SO2));
        if trim == 0 {
            assert_eq!(off.nmol("FURNACE", 0, SO2), 0);
        } else {
            assert!(off.nmol("FURNACE", 0, H2S) < 2000);
        }
        assert_eq!(off.plant.receipt.graph, base.plant.receipt.graph);
        assert_ne!(off.plant.receipt.kernels, base.plant.receipt.kernels);
    }
}

#[test]
fn shared_air_exhaustion_first_starves_stack_then_the_furnace() {
    let s = Settings::default();
    let base = closed(s);
    let oxygen_umol = i64::try_from(base.nmol("AIR", 0, O2) / 1000).unwrap();
    let limited = closed(Settings { oxygen_umol, ..s });
    assert_eq!(limited.nmol("AIR", 1, O2), 0);
    assert_eq!(
        limited.nmol("CLAUS", 1, SULFUR),
        base.nmol("CLAUS", 1, SULFUR)
    );
    assert_eq!(
        limited.nmol("INCINERATOR", 0, H2S),
        limited.nmol("CLAUS", 0, H2S)
    );
    assert!(limited.nmol("INCINERATOR", 0, H2S) > base.nmol("INCINERATOR", 0, H2S));
    let outage = closed(Settings {
        oxygen_umol: 0,
        ..s
    });
    assert_eq!(outage.nmol("CLAUS", 1, SULFUR), 0);
    assert_eq!(outage.nmol("INCINERATOR", 0, SO2), 0);
    for ix in [H2S, NH3] {
        assert_eq!(outage.nmol("INCINERATOR", 0, ix), outage.nmol("SWS", 1, ix));
    }
}

#[test]
fn downstream_capacity_is_measured_in_nmol_of_actual_overhead_sulfur() {
    let s = Settings::default();
    let capacity_nmol = closed(s).nmol("SWS", 1, H2S);
    closed(Settings { capacity_nmol, ..s });
    let error = run_case(Settings {
        capacity_nmol: capacity_nmol - 1,
        ..s
    })
    .unwrap_err();
    let CaseError::Plant(error) = error else {
        panic!("expected plant refusal")
    };
    assert_eq!(
        error.refusal_code_with(ExampleError::refusal_code),
        Some(111)
    );
    assert!(matches!(error, RunError::Kernel {
        unit,
        source: ExampleError::Sulfur(SulfurKernelError::Claus(
            SruError::CapacityExceeded { actual_sulfur_nmol, maximum_sulfur_nmol },
        )),
    } if unit == id("CLAUS") && actual_sulfur_nmol == capacity_nmol
         && maximum_sulfur_nmol == capacity_nmol - 1));
}
