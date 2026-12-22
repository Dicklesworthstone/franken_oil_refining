#[allow(dead_code)]
#[path = "../examples/fcc_regenerator.rs"]
mod fixture;

use fixture::material::*;
use fixture::{Settings, advance, id, outlet, port, run_case, source, with_prepared_case};
use forl_emissions::{Pollutant, SourceClass};
use forl_flowsheet::network::fcc::FccKernelError;
use forl_flowsheet::network::{FlowEnthalpyPort, MaterialAmount, SimTimeNs, StreamInventory};
use forl_flowsheet::{AdvanceError, FlowsheetSequence, FlowsheetState, RunError, UtilityKind};

// Independent formula table, not the adapter's reaction matrix or material auditor.
// Columns are C, H, S, N and O, all in exact atom nanomoles.
fn atoms(inventory: &StreamInventory) -> [i128; 5] {
    assert!(inventory.traces().is_empty());
    let mut result = [0; 5];
    for (&component, &amount) in inventory.rows() {
        match amount {
            MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                assert!(component == OIL || component == HYDROCARBONS);
                assert_eq!(ash_ug, 0);
                assert_eq!(&bulk_umol[4..], &[0, 0, 0]);
                for (sum, value) in result.iter_mut().zip(bulk_umol) {
                    *sum += i128::from(value) * 1_000;
                }
            }
            MaterialAmount::Species { umol, carry_nmol } => {
                let n = i128::from(umol) * 1_000 + i128::from(carry_nmol);
                assert!(n >= 0);
                let formula = match component {
                    O2 => [0, 0, 0, 0, 2],
                    N2 => [0, 0, 0, 2, 0],
                    CO2 => [1, 0, 0, 0, 2],
                    CO => [1, 0, 0, 0, 1],
                    H2O => [0, 2, 0, 0, 1],
                    SO2 => [0, 0, 1, 0, 2],
                    _ => panic!("unexpected fixture species"),
                };
                for (sum, count) in result.iter_mut().zip(formula) {
                    *sum += n * count;
                }
            }
        }
    }
    result
}

fn total<'a>(inventories: impl Iterator<Item = &'a StreamInventory>) -> [i128; 5] {
    let mut result = [0; 5];
    for inventory in inventories {
        for (sum, value) in result.iter_mut().zip(atoms(inventory)) {
            *sum += value;
        }
    }
    result
}

#[test]
fn actual_air_steam_and_hydrocarbon_products_close_every_atom_and_derived_mass() {
    let settings = Settings::default();
    let case = run_case(settings).unwrap();
    let flow = &case.step.result;
    let m = Materials::new();
    let incoming = total(
        [
            m.feed(),
            m.air(settings.oxygen_umol, settings.nitrogen_umol),
            m.steam(),
        ]
        .iter(),
    );
    let outgoing = total(flow.products.values().map(|s| &s.inventory));
    assert_eq!(incoming, outgoing);
    let expected_mass: i128 = incoming
        .into_iter()
        .zip([12_011_000, 1_008_000, 32_060_000, 14_007_000, 15_999_000])
        .map(|(amount, weight)| amount * weight)
        .sum();
    assert_eq!(flow.receipt.material.feed_mass_fg, expected_mass);
    assert!(flow.state.holdups.is_empty());
    assert!(flow.units[&id()].sinks.is_empty());
    assert_eq!(flow.receipt.energy.residual_j, 0);
    assert_eq!(flow.receipt.energy.cumulative_abs_residual_j, 0);
    assert_eq!(
        species_nmol(&flow.products[&port(0)].inventory, H2O),
        i128::from(STEAM_UMOL) * 1_000
    );
    assert!(!flow.products[&port(0)].inventory.rows().contains_key(&OIL));
    assert!(
        flow.products[&port(0)]
            .inventory
            .rows()
            .contains_key(&HYDROCARBONS)
    );
    let input_h: i128 = [
        m.inlet(m.feed(), 494.0),
        m.inlet(m.air(settings.oxygen_umol, settings.nitrogen_umol), 423.15),
        m.inlet(m.steam(), 473.15),
    ]
    .iter()
    .map(|s| i128::from(s.flow_enthalpy_on(m.reference).unwrap()))
    .sum();
    let output_h: i128 = flow
        .products
        .values()
        .map(|s| i128::from(s.flow_enthalpy_on(m.reference).unwrap()))
        .sum();
    assert_eq!(
        input_h + i128::from(flow.units[&id()].heat_into_unit_j),
        output_h
    );
    let heat: i128 = flow
        .receipt
        .utilities
        .iter()
        .filter(|u| u.kind == UtilityKind::Heating)
        .map(|u| u.used_j)
        .sum();
    let cooling: i128 = flow
        .receipt
        .utilities
        .iter()
        .filter(|u| u.kind == UtilityKind::Cooling)
        .map(|u| u.used_j)
        .sum();
    assert_eq!(
        heat - cooling,
        i128::from(flow.units[&id()].heat_into_unit_j)
    );
    assert!(heat + cooling > 0);
}

#[test]
fn extra_offered_air_is_returned_without_creating_more_cracking_or_emissions() {
    let normal = run_case(Settings::default()).unwrap();
    let extra = run_case(Settings {
        oxygen_umol: 2 * NOMINAL_OXYGEN_UMOL,
        nitrogen_umol: 2 * NOMINAL_NITROGEN_UMOL,
        ..Settings::default()
    })
    .unwrap();
    for index in [0, 1] {
        assert_eq!(
            normal.step.result.products[&port(index)].inventory,
            extra.step.result.products[&port(index)].inventory
        );
    }
    let a = &normal.step.result.products[&port(2)].inventory;
    let b = &extra.step.result.products[&port(2)].inventory;
    assert_eq!(
        species_nmol(b, O2) - species_nmol(a, O2),
        i128::from(NOMINAL_OXYGEN_UMOL) * 1_000
    );
    assert_eq!(
        species_nmol(b, N2) - species_nmol(a, N2),
        i128::from(NOMINAL_NITROGEN_UMOL) * 1_000
    );
    assert_eq!(normal.emissions.total(), extra.emissions.total());
    assert_ne!(
        normal.step.result.receipt.digest(),
        extra.step.result.receipt.digest()
    );
}

#[test]
fn final_stack_species_and_only_that_stack_drive_fcc_emission_masses() {
    let case = run_case(Settings::default()).unwrap();
    assert_eq!(source().class, SourceClass::FccRegenerator);
    assert_eq!(case.emissions.sources().len(), 1);
    assert!(case.attribution.source_for(&outlet(0)).unwrap().is_none());
    assert!(case.attribution.source_for(&outlet(2)).unwrap().is_none());
    let flue = &case.step.result.products[&port(1)].inventory;
    for (component, pollutant, molecular_weight) in [
        (CO2, Pollutant::Co2, 44_009_000i128),
        (CO, Pollutant::Co, 28_010_000),
        (SO2, Pollutant::So2, 64_058_000),
    ] {
        let record = case.emissions.total().pollutant(pollutant).unwrap();
        let n = species_nmol(flue, component);
        assert!(n > 0);
        assert_eq!(record.amount_nmol(), n);
        assert_eq!(record.mass_fg(), n * molecular_weight);
    }
    assert_eq!(case.period.total(), case.emissions.total());
    assert_eq!(
        case.interval.execution_digest(),
        case.step.result.receipt.digest()
    );
    assert_eq!(case.period.steps(), 1);
    assert_eq!(case.sequence.steps(), 1);
}

#[test]
fn partial_burn_routes_more_actual_carbon_monoxide_without_relabeling_it_co2() {
    let full = run_case(Settings::default()).unwrap();
    let partial = run_case(Settings {
        partial_burn: true,
        ..Settings::default()
    })
    .unwrap();
    let co = |case: &fixture::Case| {
        case.emissions
            .total()
            .pollutant(Pollutant::Co)
            .unwrap()
            .amount_nmol()
    };
    assert!(co(&partial) > 20 * co(&full));
    for case in [&full, &partial] {
        let carbon = case
            .emissions
            .total()
            .pollutant(Pollutant::Co2)
            .unwrap()
            .amount_nmol()
            + co(case);
        assert_eq!(case.emissions.total().elements().atoms_nmol[6], carbon);
    }
}

#[test]
fn depleted_air_refuses_without_advancing_any_accepted_sequence_state() {
    with_prepared_case(Settings::default(), |m, graph, feeds, kernels| {
        let mut sequence = FlowsheetSequence::new(
            graph,
            &m.layout,
            &m.weights,
            SimTimeNs(0),
            FlowsheetState::default(),
            0,
        )
        .unwrap();
        advance(&mut sequence, m, graph, feeds, kernels).unwrap();
        let before = sequence.digest();
        let mut depleted = feeds.clone();
        depleted.insert(port(1), m.inlet(m.air(1_000, 3_760), 423.15));
        assert!(matches!(
            advance(&mut sequence, m, graph, &depleted, kernels),
            Err(AdvanceError::Run(RunError::Kernel {
                source: FccKernelError::OxygenShortage { .. },
                ..
            }))
        ));
        assert_eq!(sequence.digest(), before);
        assert_eq!(sequence.steps(), 1);
        assert_eq!(sequence.end(), SimTimeNs(fixture::INTERVAL_NS));
        advance(&mut sequence, m, graph, feeds, kernels).unwrap();
        assert_eq!(sequence.steps(), 2);
        assert_eq!(sequence.end(), SimTimeNs(2 * fixture::INTERVAL_NS));
    })
    .unwrap();
}

#[test]
fn declared_caloric_correction_and_real_utility_capacity_both_bind() {
    assert!(matches!(
        run_case(Settings {
            caloric_correction_limit_w: 0,
            ..Settings::default()
        }),
        Err(fixture::ExampleError::Plant(AdvanceError::Run(
            RunError::Kernel {
                source: FccKernelError::CaloricCorrectionLimit { .. },
                ..
            }
        )))
    ));
    with_prepared_case(
        Settings {
            heating_capacity_j: 0,
            cooling_capacity_j: 0,
            ..Settings::default()
        },
        |m, graph, feeds, kernels| {
            let mut sequence = FlowsheetSequence::new(
                graph,
                &m.layout,
                &m.weights,
                SimTimeNs(0),
                FlowsheetState::default(),
                0,
            )
            .unwrap();
            let before = sequence.digest();
            assert!(matches!(
                advance(&mut sequence, m, graph, feeds, kernels),
                Err(AdvanceError::Run(RunError::UtilityCapacity { .. }))
            ));
            assert_eq!(sequence.digest(), before);
            assert_eq!(sequence.steps(), 0);
            assert_eq!(sequence.end(), SimTimeNs(0));
        },
    )
    .unwrap();
}

#[test]
fn repeated_native_runs_have_identical_physical_and_emission_receipts() {
    let first = run_case(Settings::default()).unwrap();
    let second = run_case(Settings::default()).unwrap();
    assert_eq!(
        first.step.result.receipt.digest(),
        second.step.result.receipt.digest()
    );
    assert_eq!(first.sequence.digest(), second.sequence.digest());
    assert_eq!(first.interval, second.interval);
    assert_eq!(first.period, second.period);
}
