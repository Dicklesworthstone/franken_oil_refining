//! Connected-unit oracles computed from molecular formulas and stated caloric data.
#[allow(dead_code)]
#[path = "../examples/cdu_gas_plant.rs"]
mod fixture;

use fixture::{BUTANE, Case, OIL, PENTANE, id, port, run_case, species_nmol};
use forl_flowsheet::network::{FlowEnthalpyPort, MaterialAmount, UnitUtilityDemand};
use forl_flowsheet::{RunError, UtilityKind};
use forl_unitops::cdu::Draw;

#[test]
fn actual_cdu_cut_feeds_fractionator_with_exact_material_and_energy_closure() {
    let result = run_case(Case::default()).unwrap();
    assert_eq!(result.products.len(), 8);
    assert!(
        !result
            .products
            .contains_key(&port("CDU", Draw::Naphtha as usize))
    );
    let distillate = &result.products[&port("GAS", 0)];
    let bottoms = &result.products[&port("GAS", 1)];
    assert_eq!(species_nmol(distillate, BUTANE), 47_500_000_000);
    assert_eq!(species_nmol(distillate, PENTANE), 2_500_000_000);
    assert_eq!(species_nmol(bottoms, BUTANE), 2_500_000_000);
    assert_eq!(species_nmol(bottoms, PENTANE), 47_500_000_000);
    let residue = &result.products[&port("CDU", Draw::AtmosphericResidue as usize)];
    assert_eq!(
        residue.inventory.rows()[&OIL],
        MaterialAmount::Attributed {
            bulk_umol: [100_000_000, 200_000_000, 0, 0, 0, 0, 0],
            ash_ug: 0,
        }
    );
    // Independent atom projection over every boundary product, not the site's auditor.
    let mut atoms = [0i128; 2];
    for stream in result.products.values() {
        assert!(stream.inventory.traces().is_empty());
        atoms[0] += 4 * species_nmol(stream, BUTANE) + 5 * species_nmol(stream, PENTANE);
        atoms[1] += 10 * species_nmol(stream, BUTANE) + 12 * species_nmol(stream, PENTANE);
        if let Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) =
            stream.inventory.rows().get(&OIL)
        {
            assert_eq!(*ash_ug, 0);
            atoms[0] += i128::from(bulk_umol[0]) * 1000;
            atoms[1] += i128::from(bulk_umol[1]) * 1000;
        }
    }
    assert_eq!(atoms, [550_000_000_000, 1_300_000_000_000]);
    let reference = result.receipt.energy.reference;
    assert_eq!(distillate.flow_enthalpy_on(reference).unwrap(), 176_100);
    assert_eq!(bottoms.flow_enthalpy_on(reference).unwrap(), 213_900);
    assert_eq!(residue.flow_enthalpy_on(reference).unwrap(), 168_000);
    assert_eq!(result.units[&id("CDU")].heat_into_unit_j, -706_000);
    assert_eq!(result.units[&id("GAS")].heat_into_unit_j, 0);
    assert_eq!(result.receipt.energy.heat_into_plant_j, -706_000);
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(
        result.receipt.unit_utilities[&id("GAS")],
        UnitUtilityDemand {
            heating_j: 3_111_100,
            cooling_j: 3_111_100,
            ..Default::default()
        }
    );
    for usage in &result.receipt.utilities {
        assert_eq!(
            usage.used_j,
            match usage.kind {
                UtilityKind::Heating => 3_111_100,
                UtilityKind::Cooling => 3_817_100,
                other => panic!("unexpected service {other:?}"),
            }
        );
    }
}

#[test]
fn lower_reflux_makes_same_material_products_feasible_under_shared_heat_limit() {
    let high = run_case(Case {
        heating_capacity_j: 3_000_000,
        ..Case::default()
    })
    .unwrap_err();
    assert!(matches!(
        high,
        RunError::UtilityCapacity {
            kind: UtilityKind::Heating,
            used_j: 3_111_100,
            maximum_j: 3_000_000,
            ..
        }
    ));
    assert_eq!(high.refusal_code(), Some(111));
    let low = run_case(Case {
        reflux_ratio: 1.3,
        heating_capacity_j: 3_000_000,
        ..Case::default()
    })
    .unwrap();
    assert_eq!(low.receipt.unit_utilities[&id("GAS")].heating_j, 2_700_200);
    assert_eq!(low.receipt.unit_utilities[&id("GAS")].cooling_j, 2_700_200);
    let high_unconstrained = run_case(Case::default()).unwrap();
    assert_eq!(low.products, high_unconstrained.products);
    assert_eq!(low.receipt.energy.heat_into_plant_j, -706_000);
    assert_ne!(low.receipt.digest(), high_unconstrained.receipt.digest());
}

#[test]
fn cdu_cooling_and_column_condenser_share_a_binding_cooling_capacity() {
    let error = run_case(Case {
        cooling_capacity_j: 3_817_099,
        ..Case::default()
    })
    .unwrap_err();
    assert!(matches!(
        error,
        RunError::UtilityCapacity {
            kind: UtilityKind::Cooling,
            used_j: 3_817_100,
            maximum_j: 3_817_099,
            ..
        }
    ));
    assert_eq!(error.refusal_code(), Some(111));
}

#[test]
fn changing_actual_upstream_inventory_changes_downstream_services() {
    let result = run_case(Case {
        light_feed_umol: 25_000_000,
        heating_capacity_j: 3_000_000,
        ..Case::default()
    })
    .unwrap();
    assert_eq!(
        result.receipt.unit_utilities[&id("GAS")].heating_j,
        1_555_550
    );
    assert_eq!(
        result.receipt.unit_utilities[&id("GAS")].cooling_j,
        1_555_550
    );
    assert_eq!(result.units[&id("CDU")].heat_into_unit_j, -381_000);
    assert_eq!(
        species_nmol(&result.products[&port("GAS", 0)], BUTANE),
        23_750_000_000
    );
    assert_eq!(result.receipt.energy.residual_j, 0);
}

#[test]
fn no_light_feed_leaves_only_the_real_heavy_oil_cooling_duty() {
    let result = run_case(Case {
        light_feed_umol: 0,
        heating_capacity_j: 0,
        cooling_capacity_j: 56_000,
        ..Case::default()
    })
    .unwrap();
    assert_eq!(
        result.receipt.unit_utilities[&id("GAS")],
        UnitUtilityDemand::default()
    );
    for index in 0..2 {
        assert!(
            result.products[&port("GAS", index)]
                .inventory
                .rows()
                .is_empty()
        );
    }
    assert_eq!(result.receipt.energy.heat_into_plant_j, -56_000);
    assert_eq!(result.receipt.energy.residual_j, 0);
}

#[test]
fn insufficient_stages_and_invalid_feed_refuse_before_publishing_a_result() {
    let error = run_case(Case {
        installed_stages: 5.0,
        ..Case::default()
    })
    .unwrap_err();
    assert_eq!(
        error.refusal_code_with(fixture::ExampleKernelError::refusal_code),
        Some(110)
    );
    assert!(matches!(error, RunError::Kernel { unit, .. } if unit == id("GAS")));
    let error = run_case(Case {
        light_feed_umol: -1,
        ..Case::default()
    })
    .unwrap_err();
    assert_eq!(
        error.refusal_code_with(fixture::ExampleKernelError::refusal_code),
        Some(902)
    );
}
