#[allow(dead_code)]
#[path = "../examples/hydrogen_dispatch.rs"]
mod fixture;

use fixture::{
    Case, CaseResult, H2, H2S, N2, OIL, OIL_SULFUR_UMOL, id, oil_sulfur_umol, port, run_case,
    species_nmol,
};
use forl_flowsheet::network::{FlowEnthalpyPort, MaterialAmount};
use forl_flowsheet::{RunError, UtilityKind};
use forl_unitops::hydrogen_header::HydrogenDeliveryStatus;

fn removal(result: &CaseResult, consumer: &str) -> i64 {
    OIL_SULFUR_UMOL - oil_sulfur_umol(result, consumer)
}

// Independently enumerate only the physical external boundary. Internal header
// transfers must not create a second copy of hydrogen in the site balance.
fn assert_external_atoms(case: Case, result: &CaseResult) {
    let gas = |component| -> i128 {
        result
            .flowsheet
            .products
            .values()
            .map(|s| species_nmol(s, component))
            .sum()
    };
    let mut oil = [0i128; 3];
    for stream in result.flowsheet.products.values() {
        if let Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) =
            stream.inventory.rows().get(&OIL)
        {
            for (total, amount) in oil.iter_mut().zip(&bulk_umol[..3]) {
                *total += 1000 * i128::from(*amount);
            }
            assert_eq!(*ash_ug, 0);
        }
    }
    assert_eq!(oil[0], 2 * 100_000_000_000);
    assert_eq!(
        oil[1] + 2 * gas(H2) + 2 * gas(H2S),
        2 * 200_000_000_000
            + 2000 * i128::from(case.primary_hydrogen_umol + case.backup_hydrogen_umol),
    );
    assert_eq!(oil[2] + gas(H2S), 2000 * i128::from(OIL_SULFUR_UMOL));
    assert_eq!(2 * gas(N2), 2000 * i128::from(case.primary_nitrogen_umol));
    assert_eq!(result.flowsheet.receipt.energy.residual_j, 0);
    for consumer in ["HTA", "HTB"] {
        let unit = &result.flowsheet.units[&id(consumer)];
        assert_eq!(unit.reaction_extents[0].1.0, removal(result, consumer));
        assert_eq!(
            species_nmol(&unit.outlets[0], H2S),
            1000 * i128::from(removal(result, consumer))
        );
    }
}

#[test]
fn adequate_supply_drives_two_real_reactions_and_closes_the_external_boundary() {
    let case = Case::default();
    let result = run_case(case).unwrap();
    assert_eq!(result.flowsheet.receipt.units.len(), 3);
    assert_eq!(result.flowsheet.receipt.passes, 1);
    assert!(result.flowsheet.state.tears.is_empty());
    for consumer in ["HTA", "HTB"] {
        assert_eq!(removal(&result, consumer), 500_000);
        assert_eq!(oil_sulfur_umol(&result, consumer), 500_000);
    }
    for delivery in &result.allocation.consumers {
        assert_eq!(delivery.status, HydrogenDeliveryStatus::Met);
        assert_eq!(delivery.delivered.hydrogen_nmol, 1_000_000_000);
        assert_eq!(delivery.delivered.total_nmol, 1_050_000_000);
        assert_eq!(delivery.unserved_hydrogen_nmol, 0);
    }
    assert_eq!(
        species_nmol(&result.flowsheet.products[&port("HEADER", 2)], H2),
        0
    );
    assert_external_atoms(case, &result);
}

#[test]
fn scarce_supply_changes_actual_product_sulfur_in_the_declared_priority_order() {
    let first_case = Case {
        backup_hydrogen_umol: 0,
        ..Case::default()
    };
    let first = run_case(first_case).unwrap();
    let second_case = Case {
        a_first: false,
        ..first_case
    };
    let second = run_case(second_case).unwrap();
    assert_eq!(
        (removal(&first, "HTA"), removal(&first, "HTB")),
        (500_000, 0)
    );
    assert_eq!(
        (removal(&second, "HTA"), removal(&second, "HTB")),
        (0, 500_000)
    );
    for result in [&first, &second] {
        assert_eq!(
            result.allocation.consumers[0].status,
            HydrogenDeliveryStatus::Met
        );
        assert_eq!(
            result.allocation.consumers[1].status,
            HydrogenDeliveryStatus::SupplyLimited
        );
        assert_eq!(
            result.allocation.consumers[1].unserved_hydrogen_nmol,
            1_000_000_000
        );
        assert!(result.allocation.consumers[1].binding_passport.is_some());
    }
    assert_ne!(
        first.flowsheet.receipt.digest(),
        second.flowsheet.receipt.digest()
    );
    assert_external_atoms(first_case, &first);
    assert_external_atoms(second_case, &second);
}

#[test]
fn inadequate_source_pressure_preserves_unused_gas_and_reduces_treatment() {
    let case = Case {
        backup_pressure_pa: 2_000_000,
        ..Case::default()
    };
    let result = run_case(case).unwrap();
    assert_eq!(
        (removal(&result, "HTA"), removal(&result, "HTB")),
        (500_000, 0)
    );
    assert!(!result.allocation.sources[1].admitted_to_header);
    assert!(result.allocation.sources[1].binding_passport.is_some());
    let unused = &result.flowsheet.products[&port("HEADER", 4)];
    assert_eq!(species_nmol(unused, H2), 1_000_000_000);
    assert_eq!(species_nmol(unused, N2), 0);
    // The supplied pure H2 is 0.002 kg with cp=14,000 J/(kg K),
    // at 350 K on a 300 K reference: its entire 1,400 J is retained.
    let reference = result.flowsheet.receipt.energy.reference;
    assert_eq!(unused.flow_enthalpy_on(reference).unwrap(), 1400);
    assert_eq!(
        result.flowsheet.units[&id("HEADER")].shaft_work_by_unit_j,
        0
    );
    assert_external_atoms(case, &result);
}

#[test]
fn insufficient_header_purity_leaves_hydrogen_in_surplus_and_sulfur_in_oil() {
    let case = Case {
        minimum_purity_percent: 100,
        ..Case::default()
    };
    let result = run_case(case).unwrap();
    for consumer in ["HTA", "HTB"] {
        assert_eq!(removal(&result, consumer), 0);
        assert_eq!(oil_sulfur_umol(&result, consumer), OIL_SULFUR_UMOL);
    }
    for delivery in &result.allocation.consumers {
        assert_eq!(delivery.status, HydrogenDeliveryStatus::PurityLimited);
        assert_eq!(delivery.delivered.total_nmol, 0);
        assert!(delivery.binding_passport.is_some());
    }
    let surplus = &result.flowsheet.products[&port("HEADER", 2)];
    assert_eq!(species_nmol(surplus, H2), 2_000_000_000);
    assert_eq!(species_nmol(surplus, N2), 100_000_000);
    assert_external_atoms(case, &result);
}

#[test]
fn a_hydrogen_outage_cannot_fabricate_treatment_or_remove_inert_gas() {
    let case = Case {
        primary_hydrogen_umol: 0,
        backup_hydrogen_umol: 0,
        ..Case::default()
    };
    let result = run_case(case).unwrap();
    assert_eq!((removal(&result, "HTA"), removal(&result, "HTB")), (0, 0));
    for stream in result.flowsheet.products.values() {
        assert_eq!(species_nmol(stream, H2), 0);
        assert_eq!(species_nmol(stream, H2S), 0);
    }
    assert_eq!(
        species_nmol(&result.flowsheet.products[&port("HEADER", 2)], N2),
        100_000_000
    );
    assert_external_atoms(case, &result);
}

#[test]
fn the_two_reactors_share_one_real_heating_capacity() {
    let baseline = run_case(Case::default()).unwrap();
    let used = baseline.flowsheet.receipt.utilities[0].used_j;
    // Independently calculated from 1.417 kg oil, 0.017 kg H2S and
    // 0.0014 kg N2 at 600 K: H_out=839740 J, H_in=1470 J per unit.
    assert_eq!(used, 1_676_540);
    let individual =
        ["HTA", "HTB"].map(|name| baseline.flowsheet.units[&id(name)].heat_into_unit_j);
    assert!(individual.iter().all(|heat| *heat > 0));
    assert_eq!(
        used,
        individual
            .iter()
            .map(|heat| i128::from(*heat))
            .sum::<i128>()
    );
    let equal = run_case(Case {
        available_heat_j: used,
        ..Case::default()
    })
    .unwrap();
    assert_eq!(baseline.flowsheet.products, equal.flowsheet.products);
    assert_eq!(equal.flowsheet.receipt.utilities[0].maximum_j, used);
    let error = run_case(Case {
        available_heat_j: used - 1,
        ..Case::default()
    })
    .unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(matches!(error, RunError::UtilityCapacity {
        kind: UtilityKind::Heating, used_j, maximum_j, ..
    } if used_j == used && maximum_j == used - 1));
    // The smaller shared capacity still exceeds either individual heater duty.
    assert!(individual.iter().all(|heat| i128::from(*heat) < used - 1));
}

#[test]
fn partial_supply_and_rounding_preserve_atoms_and_actual_hydrogen_stoichiometry() {
    let case = Case {
        primary_hydrogen_umol: 1_000_003,
        primary_nitrogen_umol: 123_457,
        backup_hydrogen_umol: 400_007,
        ..Case::default()
    };
    let result = run_case(case).unwrap();
    assert!(removal(&result, "HTA") > removal(&result, "HTB"));
    for report in &result.allocation.consumers {
        let output = &result.flowsheet.units[&report.consumer].outlets[0];
        let consumed = report.delivered.hydrogen_nmol as i128 - species_nmol(output, H2);
        assert_eq!(consumed, 2 * species_nmol(output, H2S));
        assert_eq!(
            report.unserved_hydrogen_nmol,
            report
                .requested_hydrogen_nmol
                .saturating_sub(report.delivered.hydrogen_nmol)
        );
    }
    assert_external_atoms(case, &result);
}

#[test]
fn complete_receipts_repeat_and_invalid_requests_return_typed_refusals() {
    let first = run_case(Case::default()).unwrap();
    let second = run_case(Case::default()).unwrap();
    assert_eq!(first.flowsheet.products, second.flowsheet.products);
    assert_eq!(
        first.flowsheet.receipt.digest(),
        second.flowsheet.receipt.digest()
    );
    for case in [
        Case {
            primary_hydrogen_umol: -1,
            ..Case::default()
        },
        Case {
            backup_pressure_pa: 0,
            ..Case::default()
        },
        Case {
            minimum_purity_percent: 101,
            ..Case::default()
        },
        Case {
            available_heat_j: -1,
            ..Case::default()
        },
    ] {
        let error = run_case(case).unwrap_err();
        assert_eq!(
            error.refusal_code_with(fixture::ExampleError::refusal_code),
            Some(110)
        );
    }
}
