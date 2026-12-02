#[allow(dead_code)]
#[path = "../examples/hydrogen_production.rs"]
mod fixture;

use fixture::{CH4, CO, CO2, H2, H2S, OIL, WATER, id, run_case, species_nmol};
use forl_flowsheet::network::MaterialAmount;

#[test]
fn production_and_treatment_close_the_independent_external_atom_boundary() {
    let methane = 1_000_000;
    let result = run_case(methane, 90, 1100.0).unwrap();
    assert_eq!(result.receipt.units.len(), 5);
    assert_eq!(result.receipt.passes, 1);
    assert!(result.state.tears.is_empty());
    let smr = &result.units[&id("SMR")];
    let x = smr.reaction_extents[0].1.0;
    let y = smr.reaction_extents[1].1.0;
    // Independently inverted synthetic equilibrium at the plan's FX-EDR-20
    // state. Integer projection can move either fitted extent by one quantum.
    assert!((x - 700_000).abs() <= 2, "SMR extent: {x}");
    assert!((y - 300_000).abs() <= 2, "shift extent: {y}");
    let gas = &smr.outlets[0];
    for (component, amount) in [
        (CH4, methane - x),
        (WATER, 3 * methane - x - y),
        (CO, x - y),
        (CO2, y),
        (H2, 3 * x + y),
    ] {
        assert_eq!(species_nmol(gas, component), i128::from(amount) * 1000);
    }

    let psa = &result.units[&id("PSA")];
    assert_eq!(
        species_nmol(&psa.outlets[0], H2) + species_nmol(&psa.outlets[1], H2),
        1000 * i128::from(3 * x + y)
    );
    let removed = result.units[&id("HT")].reaction_extents[0].1.0;
    let treated_oil = &result.units[&id("SEP")].outlets[0];
    let MaterialAmount::Attributed { bulk_umol, ash_ug } = treated_oil.inventory.rows()[&OIL]
    else {
        panic!("oil product must retain attributed elemental accounts");
    };
    assert_eq!(bulk_umol[0], 100_000_000);
    assert_eq!(bulk_umol[1], 200_000_000 + 2 * removed);
    assert_eq!(bulk_umol[2], fixture::OIL_SULFUR_UMOL - removed);
    assert_eq!(ash_ug, 0);

    let external_species = |component| -> i128 {
        result
            .products
            .values()
            .map(|stream| species_nmol(stream, component))
            .sum()
    };
    let c = external_species(CH4)
        + external_species(CO)
        + external_species(CO2)
        + 1000 * i128::from(bulk_umol[0]);
    let h = 4 * external_species(CH4)
        + 2 * external_species(WATER)
        + 2 * external_species(H2)
        + 2 * external_species(H2S)
        + 1000 * i128::from(bulk_umol[1]);
    let o = external_species(WATER) + external_species(CO) + 2 * external_species(CO2);
    let s = external_species(H2S) + 1000 * i128::from(bulk_umol[2]);
    assert_eq!(c, 1000 * i128::from(100_000_000 + methane));
    assert_eq!(h, 1000 * i128::from(200_000_000 + 10 * methane));
    assert_eq!(o, 1000 * i128::from(3 * methane));
    assert_eq!(s, 1000 * i128::from(fixture::OIL_SULFUR_UMOL));
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert!(smr.heat_into_unit_j > 0);
    assert!(result.units[&id("KO")].heat_into_unit_j < 0);
}

#[test]
fn lower_methane_supply_causes_less_sulfur_removal_without_failing_the_run() {
    let low = run_case(250_000, 90, 1100.0).unwrap();
    let high = run_case(1_000_000, 90, 1100.0).unwrap();
    let removal =
        |result: &forl_flowsheet::FlowsheetResult| result.units[&id("HT")].reaction_extents[0].1.0;
    assert!(removal(&high) > removal(&low));
    let delivered = species_nmol(&low.units[&id("PSA")].outlets[0], H2);
    assert_eq!(i128::from(removal(&low)), delivered / 2000);
    assert!(species_nmol(&low.units[&id("SEP")].outlets[1], H2) < 2000);
    assert_eq!(low.receipt.energy.residual_j, 0);
    assert_eq!(high.receipt.energy.residual_j, 0);
}

#[test]
fn purification_trades_recovered_hydrogen_against_purity_and_sulfur_removal() {
    let recovery = run_case(250_000, 90, 1100.0).unwrap();
    let purity = run_case(250_000, 99, 1100.0).unwrap();
    let product =
        |result: &forl_flowsheet::FlowsheetResult| result.units[&id("PSA")].outlets[0].clone();
    assert!(
        fixture::hydrogen_purity(&product(&purity)).unwrap()
            > fixture::hydrogen_purity(&product(&recovery)).unwrap()
    );
    assert!(fixture::hydrogen_purity(&product(&purity)).unwrap() >= 0.99);
    assert!(species_nmol(&product(&purity), H2) < species_nmol(&product(&recovery), H2));
    assert!(
        purity.units[&id("HT")].reaction_extents[0].1.0
            < recovery.units[&id("HT")].reaction_extents[0].1.0
    );
    assert_eq!(recovery.receipt.graph, purity.receipt.graph);
    assert_ne!(recovery.receipt.kernels, purity.receipt.kernels);
}

#[test]
fn higher_reformer_temperature_changes_actual_hydrogen_production() {
    let low = run_case(250_000, 90, 1000.0).unwrap();
    let high = run_case(250_000, 90, 1200.0).unwrap();
    assert!(
        species_nmol(&high.units[&id("SMR")].outlets[0], H2)
            > species_nmol(&low.units[&id("SMR")].outlets[0], H2)
    );
    assert!(
        high.units[&id("HT")].reaction_extents[0].1.0
            > low.units[&id("HT")].reaction_extents[0].1.0
    );
    assert!(high.units[&id("SMR")].heat_into_unit_j > low.units[&id("SMR")].heat_into_unit_j);
}

#[test]
fn no_production_retains_all_oil_sulfur_and_has_no_fabricated_hydrogen() {
    let result = run_case(0, 90, 1100.0).unwrap();
    assert_eq!(result.units[&id("HT")].reaction_extents[0].1.0, 0);
    assert!(fixture::hydrogen_purity(&result.units[&id("PSA")].outlets[0]).is_none());
    assert_eq!(result.units[&id("SMR")].heat_into_unit_j, 0);
    let MaterialAmount::Attributed { bulk_umol, .. } =
        result.units[&id("SEP")].outlets[0].inventory.rows()[&OIL]
    else {
        panic!("expected oil inventory");
    };
    assert_eq!(bulk_umol[2], fixture::OIL_SULFUR_UMOL);
    assert_eq!(result.receipt.energy.residual_j, 0);
}

#[test]
fn complete_receipt_repeats_and_invalid_operating_requests_refuse() {
    let first = run_case(250_000, 99, 1100.0).unwrap();
    let second = run_case(250_000, 99, 1100.0).unwrap();
    assert_eq!(first.products, second.products);
    assert_eq!(first.receipt.digest(), second.receipt.digest());
    for (methane, purity, temperature) in [
        (-1, 90, 1100.0),
        (250_000, 100, 1100.0),
        (250_000, 90, f64::NAN),
    ] {
        let error = run_case(methane, purity, temperature).unwrap_err();
        assert_eq!(
            error.refusal_code_with(fixture::ExampleError::refusal_code),
            Some(110)
        );
    }
}
