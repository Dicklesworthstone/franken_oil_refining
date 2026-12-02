// Use the runnable example as the integration fixture so the public command
// and regression exercise the same existing CDU material adapter.
#[allow(dead_code)]
#[path = "../examples/recycle_cdu.rs"]
mod fixture;

use forl_flowsheet::RunError;
use forl_flowsheet::network::{ComponentIx, MaterialAmount};

#[test]
fn existing_cdu_closes_its_recycle_on_exact_inventory_and_energy() {
    let result = fixture::run_case(128).unwrap();
    // Independent rational fixed-point calculation from zero: 45 evaluations
    // of R_light=round((10000+R_light)/5) and
    // R_heavy=round(4*(10000+R_heavy)/5), with the declared stable ties.
    assert_eq!(result.receipt.passes, 45);
    assert_eq!(result.receipt.units.len(), 2);
    let mut product_umol = [0i128; 2];
    for stream in result.products.values() {
        for (&ix, amount) in stream.inventory.rows() {
            let MaterialAmount::Species { umol, carry_nmol } = amount else {
                panic!("unexpected fixture material");
            };
            assert_eq!(*carry_nmol, 0);
            product_umol[ix.0 as usize] += i128::from(*umol);
        }
    }
    assert_eq!(product_umol, [10_000, 10_000]);
    let recycle = result.state.tears.values().next().unwrap();
    assert_eq!(
        recycle.inventory.rows()[&ComponentIx(0)],
        MaterialAmount::Species {
            umol: 2500,
            carry_nmol: 0
        }
    );
    assert_eq!(
        recycle.inventory.rows()[&ComponentIx(1)],
        MaterialAmount::Species {
            umol: 39998,
            carry_nmol: 0
        }
    );
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(result.receipt.energy.boundary_inlet_j, 50_000);
    assert_eq!(result.receipt.energy.boundary_outlet_j, 50_000);
    assert_eq!(result.receipt.material.feed_mass_fg, 2_280_000_000_000_000);
}

#[test]
fn insufficient_tear_budget_returns_107_instead_of_a_partial_plant() {
    let error = fixture::run_case(1).unwrap_err();
    assert_eq!(error.refusal_code(), Some(107));
    assert!(matches!(error, RunError::Nonconverged { passes: 1, .. }));
}

#[test]
fn repeated_cdu_recycle_has_the_same_complete_receipt() {
    let left = fixture::run_case(128).unwrap();
    let right = fixture::run_case(128).unwrap();
    assert_eq!(left.receipt.digest(), right.receipt.digest());
    assert_eq!(left.products, right.products);
    assert_eq!(left.state, right.state);
}
