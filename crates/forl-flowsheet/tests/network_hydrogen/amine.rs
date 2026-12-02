use super::*;
use fixture::{MEA, lean_h2s_nmol, run_configured_case};
use forl_flowsheet::FlowsheetResult;

fn extent(result: &FlowsheetResult) -> i64 {
    result.units[&id("HT")].reaction_extents[0].1.0
}

fn check_boundary(result: &FlowsheetResult, makeup: i64, amine: Option<i64>) {
    let removed = extent(result);
    let purge = &result.units[&id("PURGE")].outlets[1];
    let product = &result.units[&id("SEP")].outlets[0];
    let rich = amine.map(|_| &result.units[&id("AMINE")].outlets[1]);
    // Lean-solvent H2S is an actual external feed, not refinery sulfur removed.
    assert_eq!(
        species_nmol(purge, H2),
        1000 * i128::from(makeup - 2 * removed)
    );
    assert_eq!(
        species_nmol(purge, N2),
        1000 * i128::from(fixture::MAKEUP_N2_UMOL)
    );
    assert_eq!(
        species_nmol(purge, H2S) + rich.map_or(0, |s| species_nmol(s, H2S)),
        1000 * i128::from(removed) + amine.map_or(0, lean_h2s_nmol)
    );
    assert_eq!(species_nmol(purge, MEA), 0);
    assert_eq!(species_nmol(product, MEA), 0);
    if let (Some(amount), Some(rich)) = (amine, rich) {
        assert_eq!(species_nmol(rich, MEA), 1000 * i128::from(amount));
        assert_eq!(species_nmol(rich, H2), 0);
        assert_eq!(species_nmol(rich, N2), 0);
        assert!(species_nmol(rich, H2S) <= i128::from(amount) * 1000 * 45 / 100);
    }
    let MaterialAmount::Attributed { bulk_umol, .. } = product.inventory.rows()[&OIL] else {
        panic!("expected oil inventory");
    };
    assert_eq!(bulk_umol[0], 100_000_000);
    assert_eq!(bulk_umol[1], 200_000_000 + 2 * removed);
    assert_eq!(bulk_umol[2], fixture::OIL_SULFUR_UMOL - removed);
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(result.receipt.energy.cumulative_abs_residual_j, 0);
}

#[test]
fn amine_recycle_exports_actual_sulfur_and_preserves_every_external_balance() {
    let amine = 8_000_000;
    let result = run_configured_case(50, 512, fixture::MAKEUP_H2_UMOL, Some(amine)).unwrap();
    assert_eq!(result.receipt.units.len(), 5);
    assert_eq!(result.state.tears.len(), 1);
    assert!(result.receipt.passes > 1);
    check_boundary(&result, fixture::MAKEUP_H2_UMOL, Some(amine));
    let rich = &result.units[&id("AMINE")].outlets[1];
    assert!(species_nmol(rich, H2S) > lean_h2s_nmol(amine));
    let raw = &result.units[&id("SEP")].outlets[1];
    let sweet = &result.units[&id("AMINE")].outlets[0];
    assert!(species_nmol(sweet, H2S) < species_nmol(raw, H2S));
    assert_eq!(species_nmol(sweet, H2), species_nmol(raw, H2));
    assert_eq!(species_nmol(sweet, N2), species_nmol(raw, N2));
    assert!(result.units[&id("AMINE")].reaction_extents.is_empty());
}

#[test]
fn solvent_circulation_moves_acid_slip_hydrogen_purity_and_hds_conversion_together() {
    let untreated = run_case(50, 512).unwrap();
    let limited = run_configured_case(50, 512, fixture::MAKEUP_H2_UMOL, Some(1_000_000)).unwrap();
    let treated = run_configured_case(50, 512, fixture::MAKEUP_H2_UMOL, Some(8_000_000)).unwrap();
    for (result, amine) in [
        (&untreated, None),
        (&limited, Some(1_000_000)),
        (&treated, Some(8_000_000)),
    ] {
        check_boundary(result, fixture::MAKEUP_H2_UMOL, amine);
    }
    assert!(
        fixture::reactor_hydrogen_pressure(&limited)
            > fixture::reactor_hydrogen_pressure(&untreated)
    );
    assert!(
        fixture::reactor_hydrogen_pressure(&treated) > fixture::reactor_hydrogen_pressure(&limited)
    );
    assert!(extent(&limited) > extent(&untreated));
    assert!(extent(&treated) > extent(&limited));
    let purged_acid = |r: &FlowsheetResult| species_nmol(&r.units[&id("PURGE")].outlets[1], H2S);
    assert!(purged_acid(&treated) < purged_acid(&limited));
    assert!(purged_acid(&limited) < purged_acid(&untreated));
    assert_eq!(limited.receipt.graph, treated.receipt.graph);
    assert_ne!(limited.receipt.digest(), treated.receipt.digest());
}

#[test]
fn scarce_makeup_finishes_the_plant_at_the_actual_stoichiometric_limit() {
    // At 100% purge this kinetic request exceeds the actual 100,000 umol H2.
    // Exactly 50,000 umol sulfur can react under the declared 2 H2/S column.
    for amine in [None, Some(1_000_000)] {
        let result = run_configured_case(100, 32, 100_000, amine).unwrap();
        assert_eq!(extent(&result), 50_000);
        assert_eq!(species_nmol(&result.units[&id("PURGE")].outlets[1], H2), 0);
        check_boundary(&result, 100_000, amine);
    }
}

#[test]
fn absent_makeup_preserves_oil_sulfur_even_with_loaded_solvent_contact() {
    for amine in [None, Some(8_000_000)] {
        let result = run_configured_case(50, 512, 0, amine).unwrap();
        assert_eq!(extent(&result), 0);
        assert_eq!(fixture::reactor_hydrogen_pressure(&result), 0.0);
        check_boundary(&result, 0, amine);
    }
}

#[test]
fn treated_recycle_replays_and_rejects_incomplete_or_negative_feed_cases() {
    let first = run_configured_case(50, 512, fixture::MAKEUP_H2_UMOL, Some(8_000_000)).unwrap();
    let second = run_configured_case(50, 512, fixture::MAKEUP_H2_UMOL, Some(8_000_000)).unwrap();
    assert_eq!(first.products, second.products);
    assert_eq!(first.state, second.state);
    assert_eq!(first.receipt.digest(), second.receipt.digest());
    let short = run_configured_case(50, 1, fixture::MAKEUP_H2_UMOL, Some(8_000_000)).unwrap_err();
    assert_eq!(short.refusal_code(), Some(107));
    for (makeup, amine) in [(-1, None), (1, Some(-1))] {
        let error = run_configured_case(50, 512, makeup, amine).unwrap_err();
        assert_eq!(
            error.refusal_code_with(fixture::ExampleError::refusal_code),
            Some(110)
        );
    }
}
