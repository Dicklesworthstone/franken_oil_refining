#[allow(dead_code)]
#[path = "../examples/l0_conversion.rs"]
mod fixture;

use fixture::{
    Case, CaseResult, DISTILLATE, H2, HEAVY, HYDROGEN_CARRY_NMOL, Materials, Mode, N2, NAPHTHA,
    NITROGEN_CARRY_NMOL, NITROGEN_UMOL, id, port, run_case, species_nmol,
};
use forl_balance::attributed_reaction::{AttributedReactionError, ReactionCoordinate};
use forl_flowsheet::network::l0::L0KernelError;
use forl_flowsheet::network::{ComponentIx, FlowEnthalpyPort, MaterialAmount, Rung, TraceAccount};
use forl_flowsheet::{RunError, UtilityKind};
use forl_unitops::cdu::Draw;
use forl_unitops::l0::{L0ConversionError, L0Credit, L0VectorBasis};

fn atoms(result: &CaseResult, component: ComponentIx) -> [i64; 7] {
    let mut total = [0i64; 7];
    for stream in result.flowsheet.products.values() {
        if let Some(MaterialAmount::Attributed { bulk_umol, .. }) =
            stream.inventory.rows().get(&component)
        {
            for (sum, amount) in total.iter_mut().zip(bulk_umol) {
                *sum += *amount;
            }
        }
    }
    total
}

fn supplied_hydrogen_nmol(case: Case) -> i128 {
    1000 * i128::from(case.hydrogen_umol)
        + if case.hydrogen_umol == 0 {
            0
        } else {
            i128::from(HYDROGEN_CARRY_NMOL)
        }
}

fn product_mass(result: &CaseResult, draw: Draw) -> i128 {
    let m = Materials::new();
    let elements = result.flowsheet.products[&port("CUT", draw as usize)]
        .inventory
        .elements(&m.layout)
        .unwrap();
    m.weights.mass_fg(&elements).unwrap()
}

// Independently enumerate the physical external accounts. No internal HCU
// effluent or reaction report is counted as another source of material.
fn assert_boundary(case: Case, result: &CaseResult) {
    let mut bulk = [0i128; 7];
    let mut ash = 0i128;
    let mut gas = [0i128; 2];
    let mut organic_chlorine = 0i128;
    let mut sodium_chloride = 0i128;
    let mut mercury = 0i128;
    for stream in result.flowsheet.products.values() {
        for amount in stream.inventory.rows().values() {
            if let MaterialAmount::Attributed { bulk_umol, ash_ug } = amount {
                for (total, amount) in bulk.iter_mut().zip(bulk_umol) {
                    *total += 1000 * i128::from(*amount);
                }
                ash += i128::from(*ash_ug);
            }
        }
        gas[0] += species_nmol(&stream.inventory, H2);
        gas[1] += species_nmol(&stream.inventory, N2);
        for (&account, &amount) in stream.inventory.traces() {
            match account {
                TraceAccount::OrganicChlorine(component) => {
                    assert_eq!(component, HEAVY);
                    organic_chlorine += i128::from(amount);
                }
                TraceAccount::SodiumChloride => sodium_chloride += i128::from(amount),
                TraceAccount::Mercury => mercury += i128::from(amount),
                _ => panic!("unexpected trace product"),
            }
        }
    }
    let equivalent = i128::from(case.feed_equivalents_umol);
    let nitrogen = 1000 * i128::from(NITROGEN_UMOL) + i128::from(NITROGEN_CARRY_NMOL);
    assert_eq!(bulk[0], 24_000 * equivalent);
    assert_eq!(
        bulk[1] + 2 * gas[0],
        50_000 * equivalent + 2 * supplied_hydrogen_nmol(case)
    );
    assert_eq!(bulk[2], 1_000_000);
    assert_eq!(bulk[3] + 2 * gas[1], 2_000_000 + 2 * nitrogen);
    assert_eq!(&bulk[4..], &[3_000_000, 17_000, 19_000]);
    assert_eq!(gas[1], nitrogen);
    assert_eq!(
        (ash, organic_chlorine, sodium_chloride, mercury),
        (29, 11, 13, 17)
    );

    let weights = [
        12_000_000i128,
        1_000_000,
        32_000_000,
        14_000_000,
        16_000_000,
        58_000_000,
        51_000_000,
    ];
    let independently_derived_mass: i128 = bulk
        .into_iter()
        .zip(weights)
        .map(|(n, w)| n * w)
        .sum::<i128>()
        + gas[0] * 2_000_000
        + gas[1] * 28_000_000
        + ash * 1_000_000_000
        + organic_chlorine * 35_000_000
        + sodium_chloride * 58_000_000
        + mercury * 200_000_000;
    assert_eq!(
        independently_derived_mass,
        result.flowsheet.receipt.material.feed_mass_fg
    );
    assert_eq!(
        independently_derived_mass,
        Draw::ALL
            .into_iter()
            .map(|d| product_mass(result, d))
            .sum::<i128>()
    );
    let energy = &result.flowsheet.receipt.energy;
    assert_eq!(energy.residual_j, 0);
    assert_eq!(energy.cumulative_abs_residual_j, 0);
    assert_eq!(energy.boundary_inlet_j, 0);
    let output_j: i128 = result
        .flowsheet
        .products
        .values()
        .map(|stream| i128::from(stream.flow_enthalpy_on(energy.reference).unwrap()))
        .sum();
    assert_eq!(output_j, energy.boundary_outlet_j);
    assert_eq!(output_j, energy.heat_into_plant_j);
    for receipt in result.flowsheet.receipt.units.values() {
        assert_eq!(receipt.energy().residual_j, 0);
        assert!(receipt.energy().card.id.as_str().contains(":l0:"));
    }
    assert!(
        result
            .flowsheet
            .units
            .values()
            .all(|unit| unit.sinks.is_empty() && unit.closing_holdup.is_empty())
    );
}

#[test]
fn two_modes_change_real_products_and_stoichiometric_hydrogen_consumption() {
    let first_case = Case::default();
    let second_case = Case {
        mode: Mode::Distillate,
        ..first_case
    };
    let first = run_case(first_case).unwrap();
    let second = run_case(second_case).unwrap();
    // One mole of the synthetic heavy feed: two modes convert 0.75 mol,
    // allocating it 2:1 or 1:2 to the two declared cracking columns.
    for (result, naphtha_c, naphtha_h, distillate_c, distillate_h, consumed) in [
        (
            &first,
            12_000_000,
            28_000_000,
            6_000_000,
            13_000_000,
            1_750_000_000i128,
        ),
        (
            &second,
            6_000_000,
            14_000_000,
            12_000_000,
            26_000_000,
            1_250_000_000,
        ),
    ] {
        assert_eq!(&atoms(result, NAPHTHA)[..2], &[naphtha_c, naphtha_h]);
        assert_eq!(
            &atoms(result, DISTILLATE)[..2],
            &[distillate_c, distillate_h]
        );
        assert_eq!(&atoms(result, HEAVY)[..2], &[6_000_000, 12_500_000]);
        let gas = &result.flowsheet.products[&port("CUT", Draw::OffGas as usize)].inventory;
        assert_eq!(
            supplied_hydrogen_nmol(first_case) - species_nmol(gas, H2),
            consumed
        );
    }
    assert_eq!(product_mass(&first, Draw::Naphtha), 172_000_000_000_000_000);
    assert_eq!(product_mass(&first, Draw::Diesel), 85_000_000_000_000_000);
    assert_eq!(product_mass(&second, Draw::Naphtha), 86_000_000_000_000_000);
    assert_eq!(product_mass(&second, Draw::Diesel), 170_000_000_000_000_000);
    assert_eq!(
        first.flowsheet.receipt.material.feed_mass_fg,
        343_390_002_437_000_000
    );
    assert_ne!(
        first.flowsheet.receipt.kernels,
        second.flowsheet.receipt.kernels
    );
    assert_ne!(
        first.flowsheet.receipt.digest(),
        second.flowsheet.receipt.digest()
    );
    assert_boundary(first_case, &first);
    assert_boundary(second_case, &second);
}

#[test]
fn bounded_severity_changes_conversion_without_creating_carbon() {
    let case = Case {
        severity: 1.0,
        ..Case::default()
    };
    let result = run_case(case).unwrap();
    assert_eq!(&atoms(&result, NAPHTHA)[..2], &[14_400_000, 33_600_000]);
    assert_eq!(&atoms(&result, DISTILLATE)[..2], &[8_400_000, 18_200_000]);
    assert_eq!(&atoms(&result, HEAVY)[..2], &[1_200_000, 2_500_000]);
    let gas = &result.flowsheet.products[&port("CUT", Draw::OffGas as usize)].inventory;
    assert_eq!(
        supplied_hydrogen_nmol(case) - species_nmol(gas, H2),
        2_150_000_000
    );
    assert_eq!(
        product_mass(&result, Draw::Naphtha),
        206_400_000_000_000_000
    );
    assert_eq!(product_mass(&result, Draw::Diesel), 119_000_000_000_000_000);
    assert_eq!(result.flowsheet.receipt.utilities[0].used_j, 216_625);
    assert_boundary(case, &result);
}

#[test]
fn scarce_hydrogen_including_the_negative_carry_refuses_the_whole_charge() {
    for hydrogen_umol in [0, 1_000_000, 1_750_000] {
        let error = run_case(Case {
            hydrogen_umol,
            ..Case::default()
        })
        .unwrap_err();
        assert_eq!(
            error.refusal_code_with(fixture::ExampleError::refusal_code),
            Some(105)
        );
        assert!(matches!(
            error,
            RunError::Kernel {
                source: fixture::ExampleError::Reactor(L0KernelError::Conversion(
                    L0ConversionError::Reaction(AttributedReactionError::NegativeInventory(
                        ReactionCoordinate::Species(H2)
                    ))
                )),
                ..
            }
        ));
    }
    // The nominal 1.75 mol stream has a -37 nmol carry and is insufficient.
    // One additional whole µmol leaves precisely 963 nmol, without a fake top-up.
    let case = Case {
        hydrogen_umol: 1_750_001,
        ..Case::default()
    };
    let result = run_case(case).unwrap();
    assert_eq!(
        species_nmol(&result.flowsheet.products[&port("CUT", 0)].inventory, H2),
        963
    );
    assert_boundary(case, &result);
}

#[test]
fn a_real_shared_heat_capacity_binds_the_converted_operating_point() {
    let base = run_case(Case::default()).unwrap();
    // Independent caloric calculation at 650 K: naphtha103200 J,
    // distillate55250 J, retained material59227 J and actual gas7448 J.
    assert_eq!(base.flowsheet.units[&id("HCU")].heat_into_unit_j, 225_125);
    assert_eq!(base.flowsheet.units[&id("CUT")].heat_into_unit_j, 0);
    assert_eq!(base.flowsheet.receipt.utilities[0].used_j, 225_125);
    let equal = run_case(Case {
        available_heat_j: 225_125,
        ..Case::default()
    })
    .unwrap();
    assert_eq!(base.flowsheet.products, equal.flowsheet.products);
    let error = run_case(Case {
        available_heat_j: 225_124,
        ..Case::default()
    })
    .unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(matches!(
        error,
        RunError::UtilityCapacity {
            kind: UtilityKind::Heating,
            used_j: 225_125,
            maximum_j: 225_124,
            ..
        }
    ));
    let distillate = run_case(Case {
        mode: Mode::Distillate,
        ..Case::default()
    })
    .unwrap();
    assert_eq!(distillate.flowsheet.receipt.utilities[0].used_j, 233_675);
}

#[test]
fn exact_extent_grains_and_every_trace_survive_the_downstream_routes() {
    let case = Case {
        feed_equivalents_umol: 3,
        hydrogen_umol: 10,
        ..Case::default()
    };
    let result = run_case(case).unwrap();
    // Half of3 rounds the reacting recipient down on its exact tie; a quarter
    // of3 rounds up. Two whole cracking extents execute, with one retained.
    assert_eq!(&atoms(&result, NAPHTHA)[..2], &[24, 56]);
    assert_eq!(&atoms(&result, DISTILLATE)[..2], &[24, 52]);
    assert_eq!(&atoms(&result, HEAVY)[..2], &[24, 50]);
    let residue =
        &result.flowsheet.products[&port("CUT", Draw::AtmosphericResidue as usize)].inventory;
    assert_eq!(
        residue.traces().get(&TraceAccount::OrganicChlorine(HEAVY)),
        Some(&11)
    );
    assert_eq!(
        residue.traces().get(&TraceAccount::SodiumChloride),
        Some(&13)
    );
    assert_eq!(residue.traces().get(&TraceAccount::Mercury), Some(&17));
    let MaterialAmount::Attributed { bulk_umol, ash_ug } = residue.rows()[&HEAVY] else {
        panic!("heavy cut");
    };
    assert_eq!(&bulk_umol[2..], &[1000, 2000, 3000, 17, 19]);
    assert_eq!(ash_ug, 29);
    assert_eq!(
        species_nmol(&result.flowsheet.products[&port("CUT", 0)].inventory, H2),
        5963
    );
    assert!(
        !result.flowsheet.units[&id("HCU")]
            .apportionment_receipts
            .is_empty()
    );
    assert!(
        !result.flowsheet.units[&id("CUT")]
            .apportionment_receipts
            .is_empty()
    );
    assert_eq!(result.flowsheet.units[&id("HCU")].heat_into_unit_j, 176);
    assert_eq!(result.flowsheet.units[&id("CUT")].heat_into_unit_j, -1);
    assert_eq!(result.flowsheet.receipt.energy.heat_into_plant_j, 175);
    assert_eq!(result.flowsheet.receipt.utilities[0].used_j, 176);
    assert_boundary(case, &result);
}

#[test]
fn extrapolation_and_invalid_quantities_return_typed_refusals() {
    for severity in [-0.01, 1.01] {
        let error = run_case(Case {
            severity,
            ..Case::default()
        })
        .unwrap_err();
        assert_eq!(
            error.refusal_code_with(fixture::ExampleError::refusal_code),
            Some(106)
        );
    }
    for case in [
        Case {
            hydrogen_umol: -1,
            ..Case::default()
        },
        Case {
            feed_equivalents_umol: -1,
            ..Case::default()
        },
        Case {
            available_heat_j: -1,
            ..Case::default()
        },
    ] {
        assert_eq!(
            run_case(case)
                .unwrap_err()
                .refusal_code_with(fixture::ExampleError::refusal_code),
            Some(110)
        );
    }
}

#[test]
fn repeated_execution_keeps_l0_decision_only_identity_and_complete_evidence() {
    let first = run_case(Case::default()).unwrap();
    let second = run_case(Case::default()).unwrap();
    assert_eq!(first.conversion.rung, Rung::L0);
    assert_eq!(first.conversion.credit, L0Credit::DecisionOnly);
    assert_eq!(
        first.conversion.basis,
        L0VectorBasis::ReactantConversionFraction
    );
    assert_eq!(first.flowsheet.products, second.flowsheet.products);
    assert_eq!(
        first.flowsheet.receipt.digest(),
        second.flowsheet.receipt.digest()
    );
    assert_eq!(
        first.conversion.extents,
        first.flowsheet.units[&id("HCU")].reaction_extents
    );
    assert_eq!(
        first.conversion.effluent,
        first.flowsheet.units[&id("HCU")].outlets[0].inventory
    );
    assert_eq!(first.flowsheet.receipt.units.len(), 2);
    assert_eq!(first.flowsheet.receipt.passes, 1);
}
