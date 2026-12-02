#[allow(dead_code)]
#[path = "../examples/hydrogen_recycle.rs"]
mod fixture;

use fixture::{H2, H2S, N2, OIL, id, run_case, species_nmol};
use forl_flowsheet::RunError;
use forl_flowsheet::network::MaterialAmount;

#[path = "network_hydrogen/amine.rs"]
mod amine;

#[test]
fn reacting_recycle_closes_hydrogen_sulfur_inerts_and_total_energy() {
    let result = run_case(20, 256).unwrap();
    assert_eq!(result.receipt.units.len(), 4);
    assert_eq!(result.state.tears.len(), 1);
    assert!(result.receipt.passes > 1 && result.receipt.passes <= 256);
    let reactor = &result.units[&id("HT")];
    assert_eq!(reactor.reaction_extents.len(), 1);
    let extent = reactor.reaction_extents[0].1.0;
    assert!(extent > 0 && extent < fixture::OIL_SULFUR_UMOL);
    let product = &result.units[&id("SEP")].outlets[0];
    let MaterialAmount::Attributed { bulk_umol, ash_ug } = product.inventory.rows()[&OIL] else {
        panic!("expected the attributed oil product");
    };
    assert_eq!(bulk_umol[0], 100_000_000);
    assert_eq!(bulk_umol[1], 200_000_000 + 2 * extent);
    assert_eq!(bulk_umol[2], fixture::OIL_SULFUR_UMOL - extent);
    assert_eq!(ash_ug, 0);
    assert_eq!(species_nmol(product, H2), 0);
    assert_eq!(species_nmol(product, H2S), 0);
    let purge = &result.units[&id("PURGE")].outlets[1];
    // Independent external-boundary stoichiometry, not a repeat of adapter
    // generation: fresh H2 is either consumed at 2/S or leaves as purge.
    assert_eq!(
        species_nmol(purge, H2),
        1000 * i128::from(fixture::MAKEUP_H2_UMOL - 2 * extent)
    );
    assert_eq!(species_nmol(purge, H2S), 1000 * i128::from(extent));
    assert_eq!(
        species_nmol(purge, N2),
        1000 * i128::from(fixture::MAKEUP_N2_UMOL)
    );
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert!(reactor.heat_into_unit_j > 0);
    assert!(result.units[&id("SEP")].heat_into_unit_j < 0);
    let pressure = fixture::reactor_hydrogen_pressure(&result);
    assert!(pressure > 0.0 && pressure < 0.8 * fixture::PRESSURE_PA);
}

#[test]
fn purge_changes_recycle_purity_reactor_pressure_and_product_sulfur() {
    let low = run_case(20, 256).unwrap();
    let high = run_case(60, 256).unwrap();
    assert!(fixture::reactor_hydrogen_pressure(&high) > fixture::reactor_hydrogen_pressure(&low));
    let removal =
        |result: &forl_flowsheet::FlowsheetResult| result.units[&id("HT")].reaction_extents[0].1.0;
    assert!(removal(&high) > removal(&low));
    assert_eq!(low.receipt.graph, high.receipt.graph);
    assert_ne!(low.receipt.kernels, high.receipt.kernels);
    assert_eq!(low.receipt.energy.residual_j, 0);
    assert_eq!(high.receipt.energy.residual_j, 0);
}

#[test]
fn insufficient_passes_and_invalid_purge_have_explicit_refusals() {
    let error = run_case(20, 1).unwrap_err();
    assert!(matches!(error, RunError::Nonconverged { passes: 1, .. }));
    assert_eq!(error.refusal_code(), Some(107));
    let error = run_case(0, 256).unwrap_err();
    assert_eq!(
        error.refusal_code_with(fixture::ExampleError::refusal_code),
        Some(110)
    );
}

#[test]
fn reacting_recycle_repeats_the_same_accepted_checkpoint_and_receipt() {
    let first = run_case(20, 256).unwrap();
    let second = run_case(20, 256).unwrap();
    assert_eq!(first.products, second.products);
    assert_eq!(first.state, second.state);
    assert_eq!(first.receipt.digest(), second.receipt.digest());
}
