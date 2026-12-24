//! Independent physical and transactional witnesses for atomic interval settlement.
#[allow(dead_code)]
#[path = "../examples/plant_dispatch.rs"]
mod fixture;
mod records;

use fixture::{
    Controls, DISTILLATE, ExampleError, ExampleTransitionError, FG_PER_GRAM, H2, HEAVY, HOUR_NS,
    Materials, N2, NAPHTHA, StorageLimits, id, load, load_controlled, port, settle, settle_edited,
    stock_inventory, tank, transition, transition_edited,
};
use forl_flowsheet::network::{
    Digest32, FlowEnthalpyPort, MaterialAmount, SimTimeNs, StoredEnergyPort, StreamInventory,
    TraceAccount,
};
use forl_flowsheet::{FlowsheetSequence, KernelTransitionError, RunError, SequenceError};
use forl_tankage::{DrawFraction, TankError};
use forl_unitops::cdu::Draw;
use forl_world::{
    OperatingTransitionError, OperationalState, ProductDestination, ProductRoute, SettlementError,
    TankCharge,
};

struct Checkpoint {
    stocks: Vec<StreamInventory>,
    farm_digest: forl_flowsheet::network::Digest32,
    state_digest: forl_flowsheet::network::Digest32,
    head: forl_flowsheet::network::Digest32,
    process: FlowsheetSequence,
    coverage: u128,
}
fn checkpoint(state: &OperationalState<'_>) -> Checkpoint {
    Checkpoint {
        stocks: stock_inventory(state),
        farm_digest: state.farm().digest(),
        state_digest: state.digest(),
        head: state.head(),
        process: state.process_sequence().clone(),
        coverage: state.farm().tank(&tank(1)).unwrap().coverage().unwrap().remaining_fg(),
    }
}
fn assert_unchanged(state: &OperationalState<'_>, before: &Checkpoint) {
    assert_eq!(stock_inventory(state), before.stocks);
    assert_eq!(state.farm().digest(), before.farm_digest);
    assert_eq!(state.digest(), before.state_digest);
    assert_eq!(state.head(), before.head);
    assert_eq!(state.process_sequence(), &before.process);
    assert_eq!(state.now(), before.process.end());
    assert_eq!(state.settled_intervals(), before.process.steps());
    assert_eq!(state.farm().tank(&tank(1)).unwrap().coverage().unwrap().remaining_fg(), before.coverage);
}
fn physical_stocks(state: &OperationalState<'_>) -> Vec<StreamInventory> {
    let mut stocks = stock_inventory(state);
    stocks.extend(
        state
            .process()
            .holdups
            .values()
            .flatten()
            .map(|h| h.inventory.clone()),
    );
    stocks
}

/// Formula projection independent of StreamInventory::elements, reaction
/// execution, and the production boundary-audit helper.
fn atoms(inventories: &[StreamInventory]) -> ([i128; 119], i128) {
    let mut totals = [0i128; 119];
    let mut ash = 0i128;
    for inventory in inventories {
        for (&component, amount) in inventory.rows() {
            match amount {
                MaterialAmount::Species { umol, carry_nmol } => {
                    let amount = i128::from(*umol) * 1000 + i128::from(*carry_nmol);
                    assert!(amount >= 0);
                    if component == H2 { totals[1] += 2 * amount; }
                    else if component == N2 { totals[7] += 2 * amount; }
                    else { panic!("unexpected fixture species"); }
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    for (z, &amount) in [6,1,16,7,8,28,23].into_iter().zip(bulk_umol) {
                        assert!(amount >= 0);
                        totals[z] += i128::from(amount) * 1000;
                    }
                    ash += i128::from(*ash_ug);
                }
            }
        }
        for (&account, &amount) in inventory.traces() {
            assert!(amount >= 0);
            let amount = i128::from(amount);
            match account {
                TraceAccount::OrganicChlorine(component) => {
                    assert_eq!(component, HEAVY);
                    totals[17] += amount;
                }
                TraceAccount::SodiumChloride => { totals[11] += amount; totals[17] += amount; }
                TraceAccount::Mercury => totals[80] += amount,
                _ => panic!("unexpected fixture trace"),
            }
        }
    }
    (totals, ash)
}
fn mass_fg(inventories: &[StreamInventory]) -> i128 {
    let (atoms, ash) = atoms(inventories);
    let weights = [
        (1,1_000_000i128), (6,12_000_000), (7,14_000_000), (8,16_000_000),
        (11,23_000_000), (16,32_000_000), (17,35_000_000), (23,51_000_000),
        (28,58_000_000), (80,200_000_000),
    ];
    weights.into_iter().map(|(z,w)| atoms[z]*w).sum::<i128>() + ash*1_000_000_000
}
fn bulk(inventory: &StreamInventory, component: forl_flowsheet::network::ComponentIx) -> [i64;7] {
    match inventory.rows().get(&component) {
        Some(MaterialAmount::Attributed { bulk_umol, .. }) => *bulk_umol,
        None => [0;7],
        _ => panic!("expected attributed material"),
    }
}
fn one_hour(
    state: &mut OperationalState<'_>,
    m: &Materials,
    index: i64,
    retained: u64,
) -> Result<forl_world::SettlementResult, SettlementError<ExampleError>> {
    settle(
        state,
        m,
        SimTimeNs(index * HOUR_NS),
        SimTimeNs((index + 1) * HOUR_NS),
        DrawFraction::new(1, retained).unwrap(),
        Controls::default(),
    )
}

#[test]
fn three_intervals_settle_real_stock_reactions_rundowns_exports_and_process_energy() {
    let m = Materials::new();
    let mut state = load(&m,StorageLimits::default());
    let opening = physical_stocks(&state);
    assert_eq!(mass_fg(&opening),2_764_390_002_437_000_000);
    let mut exports = Vec::new();
    let mut previous = state.head();
    for (index,retained) in [3,2,1].into_iter().enumerate() {
        let before = checkpoint(&state);
        let result = one_hour(&mut state,&m,index as i64,retained).unwrap();
        assert!(result.flowsheet.units.values().any(|unit|!unit.apportionment_receipts.is_empty()));
        assert_eq!(result.flowsheet.receipt.digest(),records::step(&result.flowsheet,&before.process.state().tears,1,m.reference));
        assert_eq!(result.receipt.digest(),records::interval(&result,m.reference));
        assert_eq!(result.receipt.previous(),previous);
        assert_eq!(result.receipt.before_state(),before.state_digest);
        assert_eq!(result.receipt.after_state(),state.digest());
        assert_eq!(result.receipt.digest(),state.head());
        assert_eq!(result.receipt.sequence(),state.settled_intervals());
        assert_eq!(result.receipt.start(),SimTimeNs(index as i64*HOUR_NS));
        assert_eq!(result.receipt.end(),state.now());
        previous = state.head();

        assert_eq!(result.charges.len(),2);
        assert_eq!(result.rundowns.len(),2);
        let joint = result.rundowns.iter().find(|r|r.tank==tank(3)).unwrap();
        assert_eq!(joint.products.len(),2);
        assert!(joint.products.contains(&port("CUT",Draw::Naphtha as usize)));
        assert!(joint.products.contains(&port("CUT",Draw::Diesel as usize)));
        // The two real run-down streams arrive as one n-ary receipt.
        assert_eq!(state.farm().tank(&tank(3)).unwrap().generation(),index as u64+1);
        assert_eq!(state.farm().tank(&tank(4)).unwrap().generation(),index as u64+1);
        let feed = state.farm().tank(&tank(1)).unwrap();
        assert_eq!(feed.coverage().unwrap().remaining_fg(),feed.mass_fg());
        assert_eq!(result.flowsheet.units[&id("HCU")].reaction_extents[0].1.0,1_000_000);
        assert_eq!(result.flowsheet.units[&id("HCU")].reaction_extents[1].1.0,500_000);

        // Gas leaving the accumulator is its actual prior stock, not the
        // newly generated off-gas plus a duplicated stock delta.
        assert_eq!(result.exports[&port("BUFFER",0)].inventory,
            before.process.state().holdups[&id("BUFFER")][0].inventory);
        exports.extend(result.exports.values().map(|s|s.inventory.clone()));
        let mut closing_and_exports = physical_stocks(&state);
        closing_and_exports.extend(exports.iter().cloned());
        assert_eq!(atoms(&opening),atoms(&closing_and_exports));
        assert_eq!(mass_fg(&opening),mass_fg(&closing_and_exports));

        let reference = m.reference;
        let input_j: i128 = result.charges.iter()
            .map(|c|i128::from(c.enthalpy.flow_enthalpy_on(reference).unwrap())).sum();
        let output_j: i128 = result.flowsheet.products.values()
            .map(|s|i128::from(s.flow_enthalpy_on(reference).unwrap())).sum();
        let opening_j: i128 = before.process.state().holdups.values().flatten()
            .map(|h|i128::from(h.stored_energy_on(reference).unwrap())).sum();
        let closing_j: i128 = state.process().holdups.values().flatten()
            .map(|h|i128::from(h.stored_energy_on(reference).unwrap())).sum();
        let heat: i128 = result.flowsheet.units.values().map(|u|i128::from(u.heat_into_unit_j)).sum();
        let work: i128 = result.flowsheet.units.values().map(|u|i128::from(u.shaft_work_by_unit_j)).sum();
        assert_eq!(input_j+opening_j+heat-output_j-closing_j-work,0);
        assert_eq!(result.flowsheet.receipt.energy.residual_j,0);
        assert_eq!(result.flowsheet.receipt.energy.cumulative_abs_residual_j,0);
        assert_eq!(state.process_sequence().totals().energy.residual_j,0);
        assert_eq!(state.process_sequence().totals().energy.cumulative_abs_residual_j,0);
        if index==0 { assert!(work>0); }
    }
    assert_eq!(state.now(),SimTimeNs(3*HOUR_NS));
    assert_eq!(state.settled_intervals(),3);
    assert_eq!(state.farm().tank(&tank(3)).unwrap().mass_fg(),1542*FG_PER_GRAM);
    let products = state.farm().tank(&tank(3)).unwrap().inventory();
    assert_eq!(&bulk(products,NAPHTHA)[..2],&[72_000_000,168_000_000]);
    assert_eq!(&bulk(products,DISTILLATE)[..2],&[36_000_000,78_000_000]);
    let residue = state.farm().tank(&tank(4)).unwrap().inventory();
    assert_eq!(bulk(residue,HEAVY),[36_000_000,75_000_000,750,1500,2250,12,14]);
    assert!(matches!(residue.rows().get(&HEAVY),Some(MaterialAmount::Attributed { ash_ug:21,.. })));
    assert_eq!(residue.traces()[&TraceAccount::OrganicChlorine(HEAVY)],8);
    assert_eq!(residue.traces()[&TraceAccount::SodiumChloride],9);
    assert_eq!(residue.traces()[&TraceAccount::Mercury],12);
}

#[test]
fn permuted_charge_and_rundown_records_have_identical_physical_and_history_results() {
    let m = Materials::new();
    let mut first = load(&m, StorageLimits::default());
    let mut second = load(&m, StorageLimits::default());
    for (index, retained) in [3, 2, 1].into_iter().enumerate() {
        let a = one_hour(&mut first, &m, index as i64, retained).unwrap();
        let b = settle(
            &mut second,
            &m,
            SimTimeNs(index as i64 * HOUR_NS),
            SimTimeNs((index as i64 + 1) * HOUR_NS),
            DrawFraction::new(1, retained).unwrap(),
            Controls {
                reverse_records: true,
                ..Controls::default()
            },
        )
        .unwrap();
        assert_eq!(a.receipt.digest(), b.receipt.digest());
        assert_eq!(first.digest(), second.digest());
        assert_eq!(first.head(), second.head());
        assert_eq!(first.process_sequence(), second.process_sequence());
        assert_eq!(stock_inventory(&first), stock_inventory(&second));
    }
}

#[test]
fn late_residue_capacity_refusal_restores_charges_coverage_process_history_and_time() {
    let m = Materials::new();
    let mut state = load(
        &m,
        StorageLimits {
            residue_capacity_fg: FG_PER_GRAM,
            ..StorageLimits::default()
        },
    );
    let before = checkpoint(&state);
    let error = one_hour(&mut state, &m, 0, 3).unwrap_err();
    assert!(matches!(error,SettlementError::Tank {
        source:TankError::MaximumMassExceeded { ref tank,.. },..
    } if *tank==fixture::tank(4)));
    assert_eq!(
        error.refusal_code_with(ExampleError::refusal_code),
        Some(111)
    );
    assert_unchanged(&state, &before);
    assert_eq!(state.farm().tank(&tank(3)).unwrap().mass_fg(), 0);
    let accepted = one_hour(&mut state, &m, 0, 1023).unwrap();
    assert_eq!(accepted.receipt.previous(), before.head);
    assert_eq!(state.settled_intervals(), 1);
    assert!(state.farm().tank(&tank(4)).unwrap().mass_fg() <= FG_PER_GRAM);
}

#[test]
fn actual_hydrogen_shortage_is_atomic_and_a_larger_real_gas_draw_can_retry() {
    let m = Materials::new();
    let mut state = load(
        &m,
        StorageLimits {
            hydrogen_umol: 10_000_000,
            ..StorageLimits::default()
        },
    );
    let before = checkpoint(&state);
    let error = one_hour(&mut state, &m, 0, 3).unwrap_err();
    assert!(matches!(
        error,
        SettlementError::Flowsheet(RunError::Kernel { .. })
    ));
    assert_eq!(
        error.refusal_code_with(ExampleError::refusal_code),
        Some(105)
    );
    assert_unchanged(&state, &before);
    let result = settle_edited(
        &mut state,
        &m,
        SimTimeNs(0),
        SimTimeNs(HOUR_NS),
        DrawFraction::new(1, 3).unwrap(),
        Controls::default(),
        |operation| {
            operation
                .charges
                .iter_mut()
                .find(|c| c.tank == tank(2))
                .unwrap()
                .fraction = DrawFraction::new(1, 0).unwrap();
        },
    )
    .unwrap();
    assert_eq!(result.charges.len(), 2);
    assert_eq!(state.farm().tank(&tank(2)).unwrap().mass_fg(), 0);
    assert_eq!(state.settled_intervals(), 1);
}

#[test]
fn shared_utility_capacity_refusal_preserves_every_operational_checkpoint() {
    let m = Materials::new();
    let control = Controls {
        heating_capacity_j: 0,
        ..Controls::default()
    };
    let mut state = load_controlled(&m, StorageLimits::default(), control);
    let before = checkpoint(&state);
    let error = settle(
        &mut state,
        &m,
        SimTimeNs(0),
        SimTimeNs(HOUR_NS),
        DrawFraction::new(1, 3).unwrap(),
        control,
    )
    .unwrap_err();
    assert!(matches!(
        error,
        SettlementError::Flowsheet(RunError::UtilityCapacity { .. })
    ));
    assert_eq!(
        error.refusal_code_with(ExampleError::refusal_code),
        Some(111)
    );
    assert_unchanged(&state, &before);
}

#[test]
fn exhausted_work_does_not_publish_a_partially_evaluated_interval() {
    let m = Materials::new();
    let mut state = load(&m, StorageLimits::default());
    let before = checkpoint(&state);
    let error = settle(
        &mut state,
        &m,
        SimTimeNs(0),
        SimTimeNs(HOUR_NS),
        DrawFraction::new(1, 3).unwrap(),
        Controls {
            budget: 2,
            ..Controls::default()
        },
    )
    .unwrap_err();
    assert_eq!(
        error.refusal_code_with(ExampleError::refusal_code),
        Some(903)
    );
    assert_unchanged(&state, &before);
    one_hour(&mut state, &m, 0, 3).unwrap();
    assert_eq!(state.settled_intervals(), 1);
}

#[test]
fn mappings_must_cover_each_physical_feed_and_product_exactly_once() {
    let m = Materials::new();
    for mutant in 0..7 {
        let mut state = load(&m, StorageLimits::default());
        let before = checkpoint(&state);
        let error = settle_edited(
            &mut state,
            &m,
            SimTimeNs(0),
            SimTimeNs(HOUR_NS),
            DrawFraction::new(1, 3).unwrap(),
            Controls {
                budget: 0,
                ..Controls::default()
            },
            |operation| match mutant {
                0 => {
                    operation.charges.pop();
                }
                1 => operation.charges.push(TankCharge {
                    feed: port("HCU", 0),
                    tank: tank(3),
                    fraction: DrawFraction::new(1, 3).unwrap(),
                    required_spec: None,
                }),
                2 => {
                    operation.product_routes.pop();
                }
                3 => operation.product_routes.push(ProductRoute {
                    product: operation.product_routes[0].product.clone(),
                    destination: ProductDestination::Export,
                }),
                4 => {
                    operation.external_feeds.insert(
                        port("HCU", 2),
                        m.inlet(
                            m.gas(1),
                            forl_flowsheet::network::caloric::CaloricPhase::Vapor,
                        ),
                    );
                }
                5 => operation.charges[1].tank = tank(1),
                6 => operation.product_routes.push(ProductRoute {
                    product: port("CUT", 99),
                    destination: ProductDestination::Export,
                }),
                _ => unreachable!(),
            },
        )
        .unwrap_err();
        match mutant {
            0 => assert!(matches!(error, SettlementError::MissingFeed(_))),
            1 => assert!(matches!(error, SettlementError::DuplicateFeed(_))),
            2 => assert!(matches!(error, SettlementError::MissingProduct(_))),
            3 => assert!(matches!(error, SettlementError::DuplicateProduct(_))),
            4 => assert!(matches!(error, SettlementError::UnexpectedFeed(_))),
            5 => assert!(matches!(error, SettlementError::DuplicateSourceTank(_))),
            6 => assert!(matches!(error, SettlementError::UnexpectedProduct(_))),
            _ => unreachable!(),
        }
        assert_unchanged(&state, &before);
    }
}

#[test]
fn replay_overlap_gap_and_zero_length_intervals_refuse_without_duplicate_delivery() {
    let m = Materials::new();
    let mut state = load(&m, StorageLimits::default());
    one_hour(&mut state, &m, 0, 3).unwrap();
    let before = checkpoint(&state);
    for (start, end) in [
        (0, HOUR_NS),
        (HOUR_NS - 1, 2 * HOUR_NS),
        (2 * HOUR_NS, 3 * HOUR_NS),
        (HOUR_NS, HOUR_NS),
        (HOUR_NS, HOUR_NS - 1),
    ] {
        let error = settle(
            &mut state,
            &m,
            SimTimeNs(start),
            SimTimeNs(end),
            DrawFraction::new(1, 3).unwrap(),
            Controls::default(),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            SettlementError::StartMismatch { .. } | SettlementError::InvalidInterval { .. }
        ));
        assert_unchanged(&state, &before);
    }
}

#[test]
fn a_new_model_or_utility_policy_cannot_silently_repin_the_running_sequence() {
    let m = Materials::new();
    let mut state = load(&m, StorageLimits::default());
    one_hour(&mut state, &m, 0, 3).unwrap();
    let before = checkpoint(&state);
    for control in [
        Controls {
            mode: "distillate",
            ..Controls::default()
        },
        Controls {
            heating_capacity_j: 9_000_000,
            ..Controls::default()
        },
    ] {
        let error = settle(
            &mut state,
            &m,
            SimTimeNs(HOUR_NS),
            SimTimeNs(2 * HOUR_NS),
            DrawFraction::new(1, 2).unwrap(),
            control,
        )
        .unwrap_err();
        assert!(matches!(
            error,
            SettlementError::Sequence(SequenceError::ContextMismatch(_))
        ));
        assert_unchanged(&state, &before);
    }
}

#[test]
fn accumulated_product_limit_keeps_prior_intervals_and_accepts_a_smaller_current_charge() {
    let m = Materials::new();
    let mut state = load(
        &m,
        StorageLimits {
            product_capacity_fg: 1100 * FG_PER_GRAM,
            ..StorageLimits::default()
        },
    );
    one_hour(&mut state, &m, 0, 3).unwrap();
    one_hour(&mut state, &m, 1, 2).unwrap();
    assert_eq!(
        state.farm().tank(&tank(3)).unwrap().mass_fg(),
        1028 * FG_PER_GRAM
    );
    let before = checkpoint(&state);
    let error = one_hour(&mut state, &m, 2, 1).unwrap_err();
    assert_eq!(
        error.refusal_code_with(ExampleError::refusal_code),
        Some(111)
    );
    assert_unchanged(&state, &before);
    let result = one_hour(&mut state, &m, 2, 15).unwrap();
    assert_eq!(result.receipt.previous(), before.head);
    assert_eq!(
        state.farm().tank(&tank(3)).unwrap().mass_fg(),
        1092 * FG_PER_GRAM + FG_PER_GRAM / 4
    );
    assert_eq!(state.settled_intervals(), 3);
    assert!(result.flowsheet.units[&id("BUFFER")].shaft_work_by_unit_j < 0);
    assert_eq!(result.flowsheet.receipt.energy.residual_j, 0);
}

fn decision(name: &[u8]) -> Digest32 {
    Digest32::of("world-test.operating-decision", name)
}

#[test]
fn explicit_naphtha_to_distillate_decision_changes_actual_products_without_restarting() {
    let m = Materials::new();
    let mut state = load(&m, StorageLimits::default());
    let opening = physical_stocks(&state);
    let first = one_hour(&mut state, &m, 0, 3).unwrap();
    let before = checkpoint(&state);
    let distillate = Controls {
        mode: "distillate",
        ..Controls::default()
    };
    let changed = transition(
        &mut state,
        &m,
        Controls::default(),
        distillate,
        decision(b"prioritize-distillate"),
    )
    .unwrap();
    assert_eq!(stock_inventory(&state), before.stocks);
    assert_eq!(state.farm().digest(), before.farm_digest);
    assert_eq!(state.process(), before.process.state());
    assert_eq!(state.process_sequence().totals(), before.process.totals());
    assert_eq!(state.now(), before.process.end());
    assert_eq!(state.settled_intervals(), before.process.steps());
    assert_eq!(
        state.process_sequence().maximum_cumulative_abs_residual_j(),
        before.process.maximum_cumulative_abs_residual_j()
    );
    assert_eq!(changed.previous(), before.head);
    assert_eq!(changed.before_state(), before.state_digest);
    assert_eq!(changed.after_state(), state.digest());
    assert_eq!(changed.digest(), state.head());
    assert_eq!(changed.process().previous(), before.process.digest());
    assert_eq!(
        changed.process().digest(),
        state.process_sequence().digest()
    );
    assert_eq!(changed.process().changes().len(), 1);
    assert_eq!(changed.process().changes()[0].unit, id("HCU"));
    let second = settle(
        &mut state,
        &m,
        SimTimeNs(HOUR_NS),
        SimTimeNs(2 * HOUR_NS),
        DrawFraction::new(1, 2).unwrap(),
        distillate,
    )
    .unwrap();
    assert_eq!(second.receipt.previous(), changed.digest());
    assert_eq!(state.settled_intervals(), 2);
    let extents = &second.flowsheet.units[&id("HCU")].reaction_extents;
    assert_eq!(extents[0].1.0, 500_000);
    assert_eq!(extents[1].1.0, 1_000_000);
    assert_eq!(
        state.farm().tank(&tank(3)).unwrap().mass_fg(),
        1026 * FG_PER_GRAM
    );
    let products = state.farm().tank(&tank(3)).unwrap().inventory();
    assert_eq!(&bulk(products, NAPHTHA)[..2], &[36_000_000, 84_000_000]);
    assert_eq!(&bulk(products, DISTILLATE)[..2], &[36_000_000, 78_000_000]);
    let mut accounted = physical_stocks(&state);
    accounted.extend(
        first
            .exports
            .values()
            .chain(second.exports.values())
            .map(|stream| stream.inventory.clone()),
    );
    assert_eq!(atoms(&opening), atoms(&accounted));
    assert_eq!(mass_fg(&opening), mass_fg(&accounted));
    assert_eq!(state.process_sequence().totals().energy.residual_j, 0);
    assert_eq!(
        state
            .process_sequence()
            .totals()
            .energy
            .cumulative_abs_residual_j,
        0
    );
}

#[test]
fn late_interval_failure_preserves_the_accepted_mode_decision_and_all_prior_totals() {
    let m = Materials::new();
    let mut state = load(
        &m,
        StorageLimits {
            product_capacity_fg: 1000 * FG_PER_GRAM,
            ..StorageLimits::default()
        },
    );
    one_hour(&mut state, &m, 0, 3).unwrap();
    let distillate = Controls {
        mode: "distillate",
        ..Controls::default()
    };
    let changed = transition(
        &mut state,
        &m,
        Controls::default(),
        distillate,
        decision(b"mode-before-capacity-limit"),
    )
    .unwrap();
    let before = checkpoint(&state);
    let error = settle(
        &mut state,
        &m,
        SimTimeNs(HOUR_NS),
        SimTimeNs(2 * HOUR_NS),
        DrawFraction::new(1, 2).unwrap(),
        distillate,
    )
    .unwrap_err();
    assert!(matches!(
        error,
        SettlementError::Tank {
            source: TankError::MaximumMassExceeded { .. },
            ..
        }
    ));
    assert_unchanged(&state, &before);
    assert_eq!(state.head(), changed.digest());
    let retry = settle(
        &mut state,
        &m,
        SimTimeNs(HOUR_NS),
        SimTimeNs(2 * HOUR_NS),
        DrawFraction::new(1, 3).unwrap(),
        distillate,
    )
    .unwrap();
    assert_eq!(retry.receipt.previous(), changed.digest());
    assert_eq!(
        state.farm().tank(&tank(3)).unwrap().mass_fg(),
        898 * FG_PER_GRAM
    );
    assert_eq!(state.settled_intervals(), 2);
    assert_eq!(state.process_sequence().totals().energy.residual_j, 0);
}

#[test]
fn stale_or_misaddressed_operating_decisions_cannot_mutate_a_running_world() {
    let m = Materials::new();
    let mut state = load(&m, StorageLimits::default());
    one_hour(&mut state, &m, 0, 3).unwrap();
    let distillate = Controls {
        mode: "distillate",
        ..Controls::default()
    };
    for mutant in 0..3 {
        let before = checkpoint(&state);
        let error = transition_edited(
            &mut state,
            &m,
            Controls::default(),
            distillate,
            decision(b"stale-command"),
            |operation| match mutant {
                0 => operation.expected_head = decision(b"not-the-current-world"),
                1 => operation.expected_kernels = decision(b"not-the-current-kernels"),
                2 => operation.at = SimTimeNs(operation.at.0 + 1),
                _ => unreachable!(),
            },
        )
        .unwrap_err();
        match mutant {
            0 => assert!(matches!(
                error,
                ExampleTransitionError::Transition(OperatingTransitionError::HeadMismatch { .. })
            )),
            1 => assert!(matches!(
                error,
                ExampleTransitionError::Transition(OperatingTransitionError::Process(
                    KernelTransitionError::ExpectedKernelsMismatch { .. }
                ))
            )),
            2 => assert!(matches!(
                error,
                ExampleTransitionError::Transition(OperatingTransitionError::Process(
                    KernelTransitionError::BoundaryMismatch { .. }
                ))
            )),
            _ => unreachable!(),
        }
        assert_unchanged(&state, &before);
    }
    let original_head = state.head();
    transition(
        &mut state,
        &m,
        Controls::default(),
        distillate,
        decision(b"first-mode-change"),
    )
    .unwrap();
    transition(
        &mut state,
        &m,
        distillate,
        Controls::default(),
        decision(b"explicit-mode-revert"),
    )
    .unwrap();
    let after_cycle = checkpoint(&state);
    let error = transition_edited(
        &mut state,
        &m,
        Controls::default(),
        distillate,
        decision(b"first-mode-change"),
        |operation| operation.expected_head = original_head,
    )
    .unwrap_err();
    assert!(matches!(
        error,
        ExampleTransitionError::Transition(OperatingTransitionError::HeadMismatch { .. })
    ));
    assert_unchanged(&state, &after_cycle);
}

#[test]
fn explicit_mode_transition_cannot_relax_the_shared_utility_envelope() {
    let m = Materials::new();
    let mut state = load(&m, StorageLimits::default());
    one_hour(&mut state, &m, 0, 3).unwrap();
    let before = checkpoint(&state);
    let altered = Controls {
        mode: "distillate",
        heating_capacity_j: 20_000_000,
        ..Controls::default()
    };
    let error = transition(
        &mut state,
        &m,
        Controls::default(),
        altered,
        decision(b"attempted-capacity-relaxation"),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        ExampleTransitionError::Transition(OperatingTransitionError::Process(
            KernelTransitionError::StructuralChange
        ))
    ));
    assert_unchanged(&state, &before);
}
