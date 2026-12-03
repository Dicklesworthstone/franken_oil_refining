#[allow(dead_code)]
#[path = "../examples/emissions.rs"]
mod fixture;

use fixture::{Settings, id, port, run_case, source};
use forl_emissions::{EmissionWindow, Pollutant, SourceClass};

#[test]
fn actual_burner_and_flare_species_have_independent_exact_emission_masses() {
    let case = run_case(Settings::default()).unwrap();
    assert_eq!(case.emissions.sources().len(), 2);
    let burner = &case.emissions.sources()[&source("HEATER", SourceClass::StationaryCombustion)];
    let flare = &case.emissions.sources()[&source("FLARE", SourceClass::Flare)];
    // Actual fixture amounts, independently derived from the original feed,
    // PSA split, fuel allocation and admitted combustion extents.
    for (emissions, pollutant, nmol, fg_per_nmol) in [
        (burner, Pollutant::Co2, 1_584_000_000i128, 44_000_000i128),
        (flare, Pollutant::Co2, 488_060_000, 44_000_000),
        (flare, Pollutant::Co, 1_980_000, 28_000_000),
        (flare, Pollutant::Ch4, 5_560_000, 16_000_000),
        (flare, Pollutant::So2, 980_000, 64_000_000),
        (flare, Pollutant::H2s, 20_000, 34_000_000),
    ] {
        let record = emissions.pollutant(pollutant).unwrap();
        assert_eq!(record.amount_nmol(), nmol);
        assert_eq!(record.mass_fg(), nmol * fg_per_nmol);
    }
    let total = case.emissions.total();
    assert_eq!(
        total.pollutant(Pollutant::Co2).unwrap().mass_fg(),
        91_170_640_000_000_000
    );
    // 200 umol C2H6 -> 400000 nmol carbon outside the named records.
    assert_eq!(total.unreported_elements().atoms_nmol[6], 400_000);
    let accounted_c = total.pollutant(Pollutant::Co2).unwrap().amount_nmol()
        + total.pollutant(Pollutant::Co).unwrap().amount_nmol()
        + total.pollutant(Pollutant::Ch4).unwrap().amount_nmol()
        + total.unreported_elements().atoms_nmol[6];
    assert_eq!(accounted_c, 2_080_000_000);
    assert_eq!(total.elements().atoms_nmol[6], accounted_c);
    assert_eq!(total.elements().atoms_nmol[16], 1_000_000);
    assert_eq!(case.plant.receipt.energy.residual_j, 0);
}

#[test]
fn non_air_products_and_internal_fuel_are_never_added_as_emissions() {
    let case = run_case(Settings::default()).unwrap();
    assert_eq!(case.attribution.air_outlets().len(), 2);
    for (unit, index) in [("PSA", 0), ("HEADER", 2), ("HEATER", 0)] {
        assert!(
            case.attribution
                .source_for(&fixture::outlet(unit, index))
                .unwrap()
                .is_none()
        );
    }
    for (unit, index) in [("PSA", 1), ("HEADER", 0), ("HEADER", 1)] {
        assert!(
            case.attribution
                .source_for(&fixture::outlet(unit, index))
                .is_err()
        );
    }
    // Actual exported oil contains50mol carbon and unused makeup1mol CH4;
    // neither is air. The final emissions contain only2.08mol carbon.
    assert_eq!(
        case.emissions.total().elements().atoms_nmol[6],
        2_080_000_000
    );
    assert_eq!(case.plant.products.len(), 5);
    assert!(case.plant.units.contains_key(&id("HEADER")));
}

#[test]
fn flare_oxygen_shortage_retains_h2s_instead_of_labeling_all_sulfur_so2() {
    let normal = run_case(Settings::default()).unwrap();
    let no_air = run_case(Settings {
        flare_oxygen_umol: 0,
        ..Settings::default()
    })
    .unwrap();
    let flare_source = source("FLARE", SourceClass::Flare);
    let before = &normal.emissions.sources()[&flare_source];
    let after = &no_air.emissions.sources()[&flare_source];
    assert_eq!(
        before.pollutant(Pollutant::So2).unwrap().amount_nmol(),
        980_000
    );
    assert_eq!(after.pollutant(Pollutant::So2).unwrap().amount_nmol(), 0);
    assert_eq!(
        after.pollutant(Pollutant::H2s).unwrap().amount_nmol(),
        1_000_000
    );
    assert_eq!(
        before.elements().atoms_nmol[16],
        after.elements().atoms_nmol[16]
    );
    assert!(
        after.pollutant(Pollutant::Ch4).unwrap().amount_nmol()
            > before.pollutant(Pollutant::Ch4).unwrap().amount_nmol()
    );
    assert_ne!(normal.emissions.digest(), no_air.emissions.digest());
}

#[test]
fn burner_air_shortage_changes_actual_species_and_retains_total_stack_carbon() {
    let normal = run_case(Settings::default()).unwrap();
    let limited = run_case(Settings {
        burner_oxygen_umol: 500_000,
        ..Settings::default()
    })
    .unwrap();
    let owner = source("HEATER", SourceClass::StationaryCombustion);
    let before = &normal.emissions.sources()[&owner];
    let after = &limited.emissions.sources()[&owner];
    assert!(
        after.pollutant(Pollutant::Co2).unwrap().mass_fg()
            < before.pollutant(Pollutant::Co2).unwrap().mass_fg()
    );
    assert!(after.pollutant(Pollutant::Ch4).unwrap().amount_nmol() > 0);
    assert_eq!(
        before.elements().atoms_nmol[6],
        after.elements().atoms_nmol[6]
    );
    assert_eq!(limited.plant.receipt.energy.residual_j, 0);
}

#[test]
fn exact_amounts_repeat_and_window_boundary_is_half_open() {
    use forl_emissions::SimTimeNs;
    let a = run_case(Settings::default()).unwrap();
    let b = run_case(Settings::default()).unwrap();
    assert_eq!(a.emissions, b.emissions);
    assert_eq!(a.plant.receipt.digest(), b.plant.receipt.digest());
    let at = a.plant.receipt.step.0;
    let included =
        EmissionWindow::integrate(SimTimeNs(at), SimTimeNs(at + 1), [&a.emissions]).unwrap();
    let excluded =
        EmissionWindow::integrate(SimTimeNs(at - 1), SimTimeNs(at), [&a.emissions]).unwrap();
    assert_eq!(
        included
            .total()
            .pollutant(Pollutant::So2)
            .unwrap()
            .mass_fg(),
        62_720_000_000_000
    );
    assert_eq!(
        excluded
            .total()
            .pollutant(Pollutant::So2)
            .unwrap()
            .mass_fg(),
        0
    );
    assert!(
        EmissionWindow::integrate(
            SimTimeNs(at),
            SimTimeNs(at + 1),
            [&a.emissions, &b.emissions]
        )
        .is_err()
    );
    assert!(a.plant.products.contains_key(&port("FLARE", 0)));
}
