#[allow(dead_code)]
#[path = "../examples/reformer_hydrogen.rs"]
mod fixture;

use fixture::material::{component_atoms, species_nmol};
use fixture::{
    A, BUTANE, COKE, Case, ExampleError, H2, H2S, INTERVAL_NS, N, N2, P, PROPANE, advance_interval,
    id, oil_sulfur_umol, port, run_case, with_prepared_case,
};
use forl_flowsheet::network::reformer::ReformerKernelError;
use forl_flowsheet::network::{
    FlowEnthalpyPort, MaterialAmount, SimTimeNs, StoredEnergyPort, StreamInventory,
};
use forl_flowsheet::{
    AdvanceError, FlowsheetSequence, FlowsheetState, RunError, SequenceStep, UtilityKind,
};
use forl_unitops::reformer::{CatalystStage, EndOfRunReason, ReformerError};

// Independent formula projection: these are the fixture's declared molecules,
// not the production reaction matrix or the site's material auditor.
fn atoms(inventory: &StreamInventory) -> [i128; 4] {
    let mut result = [0; 4]; // C, H, S, N in nmol atoms.
    assert!(inventory.traces().is_empty());
    for (&component, &amount) in inventory.rows() {
        match amount {
            MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                assert_eq!(ash_ug, 0);
                assert_eq!(&bulk_umol[4..], &[0, 0, 0]);
                for (sum, value) in result.iter_mut().zip(&bulk_umol[..4]) {
                    assert!(*value >= 0);
                    *sum += i128::from(*value) * 1000;
                }
            }
            MaterialAmount::Species { umol, carry_nmol } => {
                let nmol = i128::from(umol) * 1000 + i128::from(carry_nmol);
                assert!(nmol >= 0);
                let formula = match component {
                    H2 => [0, 2, 0, 0],
                    H2S => [0, 2, 1, 0],
                    PROPANE => [3, 8, 0, 0],
                    BUTANE => [4, 10, 0, 0],
                    N2 => [0, 0, 0, 2],
                    _ => panic!("unexpected fixture species"),
                };
                for (sum, count) in result.iter_mut().zip(formula) {
                    *sum += nmol * count;
                }
            }
        }
    }
    result
}

fn add(target: &mut [i128; 4], values: [i128; 4]) {
    for (sum, value) in target.iter_mut().zip(values) {
        *sum += value;
    }
}

fn assert_external_boundary(opening: &FlowsheetState, step: &SequenceStep) {
    let flow = &step.result;
    // 1 mol C7H16 + 1 mol C7H14 + 0.5 mol C7H8, plus diesel
    // with 100 mol C, 200 mol H and 1 mol S. No imported molecular H2.
    let mut incoming = [117_500_000_000, 234_000_000_000, 1_000_000_000, 0];
    for holdup in opening.holdups.values().flatten() {
        add(&mut incoming, atoms(&holdup.inventory));
    }
    let mut outgoing = [0; 4];
    for stream in flow.products.values() {
        add(&mut outgoing, atoms(&stream.inventory));
    }
    for unit in flow.units.values() {
        for sink in &unit.sinks {
            add(&mut outgoing, atoms(&sink.inventory));
        }
    }
    for holdup in flow.state.holdups.values().flatten() {
        add(&mut outgoing, atoms(&holdup.inventory));
    }
    assert_eq!(incoming, outgoing);
    assert_eq!(
        flow.receipt.material.feed_mass_fg,
        1_676_000_000_000_000_000
    );

    // Independently sum only external flow H, actual retained U and applied Q.
    // Naphtha has -416400 J at 300 K; the other external inlets have zero H.
    let reference = flow.receipt.energy.reference;
    let opening_j: i128 = opening
        .holdups
        .values()
        .flatten()
        .map(|h| i128::from(h.stored_energy_on(reference).unwrap()))
        .sum();
    let closing_j: i128 = flow
        .state
        .holdups
        .values()
        .flatten()
        .map(|h| i128::from(h.stored_energy_on(reference).unwrap()))
        .sum();
    let product_j: i128 = flow
        .products
        .values()
        .map(|s| i128::from(s.flow_enthalpy_on(reference).unwrap()))
        .sum();
    let sink_j: i128 = flow
        .units
        .values()
        .flat_map(|u| &u.sinks)
        .map(|s| i128::from(s.flow_enthalpy_on(reference).unwrap()))
        .sum();
    let heat_j: i128 = flow
        .units
        .values()
        .map(|u| i128::from(u.heat_into_unit_j))
        .sum();
    let work_j: i128 = flow
        .units
        .values()
        .map(|u| i128::from(u.shaft_work_by_unit_j))
        .sum();
    assert_eq!(
        -416_400 + opening_j + heat_j - work_j - product_j - sink_j - closing_j,
        0
    );
    assert_eq!(flow.receipt.energy.residual_j, 0);
    assert_eq!(flow.receipt.energy.cumulative_abs_residual_j, 0);
}

#[test]
fn endogenous_hydrogen_reaches_hds_and_every_product_and_coke_atom_closes() {
    let result = run_case(Case::default(), 1).unwrap();
    let interval = &result.intervals[0];
    let step = &interval.step;
    let flow = &step.result;
    assert_eq!(flow.receipt.units.len(), 3);
    assert_eq!(flow.receipt.passes, 1);
    assert!(flow.state.tears.is_empty());
    let ref_output = &flow.units[&id("REF")];
    assert_eq!(
        ref_output
            .reaction_extents
            .iter()
            .map(|(index, extent)| (*index, extent.0))
            .collect::<Vec<_>>(),
        vec![(0, 475_000), (1, 190_000), (2, 100_000), (3, 50_000)],
    );
    let reformate = &flow.products[&port("REF", 0)].inventory;
    for (component, equivalents, hydrogen) in
        [(P, 710_000, 16), (N, 525_000, 14), (A, 1_115_000, 8)]
    {
        let actual = component_atoms(reformate, component);
        assert_eq!(&actual[..2], &[equivalents * 7, equivalents * hydrogen]);
    }
    let lpg = &flow.products[&port("REF", 2)].inventory;
    assert_eq!(species_nmol(lpg, PROPANE), 100_000_000);
    assert_eq!(species_nmol(lpg, BUTANE), 100_000_000);
    let gas = &ref_output.outlets[1].inventory;
    assert_eq!(species_nmol(gas, H2), 2_235_000_000);
    assert_eq!(interval.reformer.net_hydrogen_umol, 2_235_000);
    let header = &flow.units[&id("HEADER")];
    // Smallest p/1e6 delivering >=2 mol is p=894855. The exact
    // whole-micromole split delivers 2.000001 mol; excess remains material.
    assert_eq!(
        species_nmol(&header.outlets[0].inventory, H2),
        2_000_001_000
    );
    assert_eq!(
        species_nmol(&flow.products[&port("HEADER", 1)].inventory, H2),
        234_999_000
    );
    assert!(
        flow.products[&port("HEADER", 2)]
            .inventory
            .rows()
            .is_empty()
    );
    let treated = &flow.products[&port("HT", 0)].inventory;
    // Separate 800000 ordinary and 200000 refractory micromoles each
    // undergo the supplied 1-exp(-2) request: 691732+172933=864665.
    assert_eq!(oil_sulfur_umol(step), 135_335);
    assert_eq!(species_nmol(treated, H2S), 864_665_000);
    assert_eq!(species_nmol(treated, H2), 270_671_000);
    assert_eq!(
        species_nmol(&header.outlets[0].inventory, H2) - species_nmol(treated, H2),
        2 * species_nmol(treated, H2S),
    );
    assert_eq!(
        component_atoms(&flow.state.holdups[&id("REF")][0].inventory, COKE),
        [350_000, 100_000, 0, 0, 0, 0, 0]
    );
    assert_external_boundary(&FlowsheetState::default(), step);
}

#[test]
fn lower_ron_produces_less_actual_hydrogen_and_raises_product_sulfur() {
    let low = run_case(
        Case {
            ron_target: 95.0,
            ..Case::default()
        },
        1,
    )
    .unwrap();
    let nominal = run_case(Case::default(), 1).unwrap();
    let low_step = &low.intervals[0].step;
    let low_flow = &low_step.result;
    assert_eq!(low.intervals[0].reformer.net_hydrogen_umol, 1_660_000);
    assert_eq!(
        species_nmol(&low_flow.units[&id("HEADER")].outlets[0].inventory, H2),
        1_660_000_000
    );
    assert_eq!(oil_sulfur_umol(low_step), 170_000);
    assert_eq!(
        species_nmol(&low_flow.products[&port("HT", 0)].inventory, H2S),
        830_000_000
    );
    assert!(oil_sulfur_umol(low_step) > oil_sulfur_umol(&nominal.intervals[0].step));
    assert_eq!(
        low_flow
            .products
            .values()
            .map(|s| species_nmol(&s.inventory, H2))
            .sum::<i128>(),
        0
    );
    assert_eq!(low_flow.receipt.utilities[0].used_j, 1_140_205);
    assert_ne!(low.sequence.digest(), nominal.sequence.digest());
    assert_external_boundary(&FlowsheetState::default(), low_step);
}

#[test]
fn accepted_coke_changes_later_temperature_and_stored_energy_without_changing_the_target() {
    let result = run_case(Case::default(), 2).unwrap();
    let first = &result.intervals[0];
    let second = &result.intervals[1];
    assert_eq!(result.sequence.steps(), 2);
    assert_eq!(result.sequence.end(), SimTimeNs(2 * INTERVAL_NS));
    assert_eq!(
        result.sequence.totals().material.feed_mass_fg,
        3_352_000_000_000_000_000
    );
    for (interval, mass, wait, activity) in [
        (
            first,
            4_300_000_000_000_000u128,
            767.2,
            0.841_979_173_168_499_9,
        ),
        (
            second,
            8_600_000_000_000_000u128,
            784.4,
            0.708_928_928_049_510_8,
        ),
    ] {
        assert_eq!(interval.reformer.ron_target, 100.0);
        assert_eq!(interval.reformer.closing_coke_mass_fg, mass);
        assert!((interval.reformer.closing_wait_k - wait).abs() < 1e-10);
        assert!((interval.reformer.closing_activity - activity).abs() < 1e-12);
        assert_eq!(oil_sulfur_umol(&interval.step), 135_335);
    }
    assert_eq!(
        second.reformer.opening_coke_mass_fg,
        first.reformer.closing_coke_mass_fg
    );
    assert_eq!(
        second.reformer.opening_activity,
        first.reformer.closing_activity
    );
    let reference = result.sequence.reference();
    assert_eq!(
        first.step.result.state.holdups[&id("REF")][0]
            .stored_energy_on(reference)
            .unwrap(),
        2009
    );
    assert_eq!(
        second.step.result.state.holdups[&id("REF")][0]
            .stored_energy_on(reference)
            .unwrap(),
        4165
    );
    // Independent supplied-caloric arithmetic: first (REF, HDS) duties are
    // (376218,800932) J. Warming real accumulated coke and products gives
    // (385621,799968) J in interval two; warmer H2 lowers the HDS duty.
    assert_eq!(
        first.step.result.units[&id("REF")].heat_into_unit_j,
        376_218
    );
    assert_eq!(first.step.result.units[&id("HT")].heat_into_unit_j, 800_932);
    assert_eq!(
        second.step.result.units[&id("REF")].heat_into_unit_j,
        385_621
    );
    assert_eq!(
        second.step.result.units[&id("HT")].heat_into_unit_j,
        799_968
    );
    assert_eq!(first.step.result.receipt.utilities[0].used_j, 1_177_150);
    assert_eq!(second.step.result.receipt.utilities[0].used_j, 1_185_589);
    assert_external_boundary(&FlowsheetState::default(), &first.step);
    assert_external_boundary(&first.step.result.state, &second.step);
    let replay = run_case(Case::default(), 2).unwrap();
    assert_eq!(replay.sequence, result.sequence);
    assert_eq!(
        replay.intervals[1].step.result.products,
        second.step.result.products
    );
}

#[test]
fn end_of_run_preserves_two_accepted_intervals_and_their_complete_checkpoint() {
    with_prepared_case(Case::default(), |m, graph, feeds, kernels, _, initial| {
        let mut sequence =
            FlowsheetSequence::new(graph, &m.layout, &m.weights, SimTimeNs(0), initial, 0).unwrap();
        for index in 1..=2 {
            advance_interval(
                &mut sequence,
                graph,
                m,
                feeds,
                kernels,
                SimTimeNs(index * INTERVAL_NS),
            )
            .unwrap();
        }
        let accepted = sequence.clone();
        let error = advance_interval(
            &mut sequence,
            graph,
            m,
            feeds,
            kernels,
            SimTimeNs(3 * INTERVAL_NS),
        )
        .unwrap_err();
        assert_eq!(
            error.refusal_code_with(ExampleError::refusal_code),
            Some(110)
        );
        assert!(matches!(error, AdvanceError::Run(RunError::Kernel {
            unit,
            source: ExampleError::Reformer(ReformerKernelError::Reformer(
                ReformerError::EndOfRun {
                    stage: CatalystStage::Closing,
                    reason: EndOfRunReason::Temperature,
                }
            )),
        }) if unit == id("REF")));
        assert_eq!(sequence, accepted);
        assert_eq!(sequence.steps(), 2);
    })
    .unwrap();
}

#[test]
fn late_shared_heat_refusal_keeps_products_coke_time_totals_and_history_at_the_first_boundary() {
    let case = Case {
        available_heat_j: 1_177_150,
        ..Case::default()
    };
    with_prepared_case(case, |m, graph, feeds, kernels, _, initial| {
        let mut sequence =
            FlowsheetSequence::new(graph, &m.layout, &m.weights, SimTimeNs(0), initial, 0).unwrap();
        let first = advance_interval(
            &mut sequence,
            graph,
            m,
            feeds,
            kernels,
            SimTimeNs(INTERVAL_NS),
        )
        .unwrap();
        assert_eq!(
            first.result.receipt.utilities[0].used_j,
            case.available_heat_j
        );
        let accepted = sequence.clone();
        let error = advance_interval(
            &mut sequence,
            graph,
            m,
            feeds,
            kernels,
            SimTimeNs(2 * INTERVAL_NS),
        )
        .unwrap_err();
        assert_eq!(error.refusal_code(), Some(111));
        assert!(matches!(
            error,
            AdvanceError::Run(RunError::UtilityCapacity {
                kind: UtilityKind::Heating,
                used_j: 1_185_589,
                maximum_j: 1_177_150,
                ..
            })
        ));
        // Each individual duty fits; it is the independently summed shared
        // demand that refuses after all three tentative units have evaluated.
        assert!(
            [385_621, 799_968]
                .iter()
                .all(|&duty| duty < case.available_heat_j)
        );
        assert_eq!(sequence, accepted);
        assert_eq!(sequence.state(), &first.result.state);
        assert_eq!(sequence.end(), SimTimeNs(INTERVAL_NS));
    })
    .unwrap();
}
