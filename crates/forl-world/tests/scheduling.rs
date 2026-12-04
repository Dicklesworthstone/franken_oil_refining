//! Native refinery transactions exercised through the integer event runner.
#[allow(dead_code)]
#[path = "../examples/scheduled_dispatch.rs"]
mod fixture;

use fixture::{
    Action, Controls, DriverError, FG_PER_GRAM, HOUR_NS, Materials, Meter, StorageLimits,
    default_events, event, generous_budget, integrated, scheduled_controls, simulation,
    simulation_with_controls, tank,
};
use forl_clock::{PriorityClass, SimTimeNs};
use forl_flowsheet::network::{ComponentIx, MaterialAmount, StreamInventory, TraceAccount};
use forl_flowsheet::{CapacityRate, PhysicalInterval, RunError, UtilityKind};
use forl_tankage::TankError;
use forl_world::scheduling::{
    AdvanceBudget, AdvanceError, BudgetKind, OperationalDriver, OperationalEffect,
};
use forl_world::{OperationalState, SettlementError};

fn stocks(state: &OperationalState<'_>) -> Vec<StreamInventory> {
    state
        .farm()
        .tanks()
        .values()
        .map(|tank| tank.inventory().clone())
        .chain(
            state
                .process()
                .holdups
                .values()
                .flatten()
                .map(|hold| hold.inventory.clone()),
        )
        .collect()
}

/// Independent formula projection. This does not call the production element
/// converter, apportioner or material-boundary audit under test.
fn atoms(inventories: &[StreamInventory]) -> ([i128; 119], i128) {
    let mut totals = [0i128; 119];
    let mut ash = 0i128;
    for inventory in inventories {
        for (&component, amount) in inventory.rows() {
            match amount {
                MaterialAmount::Species { umol, carry_nmol } => {
                    let amount = i128::from(*umol) * 1000 + i128::from(*carry_nmol);
                    assert!(amount >= 0);
                    match component {
                        ComponentIx(0) => totals[1] += 2 * amount,
                        ComponentIx(1) => totals[7] += 2 * amount,
                        _ => panic!("unexpected fixture species"),
                    }
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    for (z, &amount) in [6, 1, 16, 7, 8, 28, 23].into_iter().zip(bulk_umol) {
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
                    assert_eq!(component, ComponentIx(2));
                    totals[17] += amount;
                }
                TraceAccount::SodiumChloride => {
                    totals[11] += amount;
                    totals[17] += amount;
                }
                TraceAccount::Mercury => totals[80] += amount,
                _ => panic!("unexpected fixture trace"),
            }
        }
    }
    (totals, ash)
}

fn mass_fg(inventories: &[StreamInventory]) -> i128 {
    let (atoms, ash) = atoms(inventories);
    [
        (1, 1_000_000i128),
        (6, 12_000_000),
        (7, 14_000_000),
        (8, 16_000_000),
        (11, 23_000_000),
        (16, 32_000_000),
        (17, 35_000_000),
        (23, 51_000_000),
        (28, 58_000_000),
        (80, 200_000_000),
    ]
    .into_iter()
    .map(|(z, weight)| atoms[z] * weight)
    .sum::<i128>()
        + ash * 1_000_000_000
}

#[test]
fn scheduled_cargo_and_mode_change_close_real_atoms_and_process_energy() {
    let materials = Materials::new();
    let declared_events: std::collections::BTreeMap<_, _> = default_events(true)
        .iter()
        .map(|event| (event.key().id, (event.key(), event.digest())))
        .collect();
    let mut world = simulation(
        &materials,
        StorageLimits {
            product_capacity_fg: 800 * FG_PER_GRAM,
            ..StorageLimits::default()
        },
        default_events(true),
    );
    let mut inflows = stocks(world.state());
    inflows.push(materials.oil(2_000_000));
    inflows.push(materials.gas(7_500_000));
    let report = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(report.boundaries.len(), 4);
    assert_eq!(world.state().settled_intervals(), 4);
    assert_eq!(world.now(), SimTimeNs(3 * HOUR_NS));
    assert_eq!(world.driver().mode(), "distillate");

    let expected = [
        (0, HOUR_NS),
        (HOUR_NS, 3 * HOUR_NS / 2),
        (3 * HOUR_NS / 2, 2 * HOUR_NS),
        (2 * HOUR_NS, 3 * HOUR_NS),
    ];
    let mut outflows = stocks(world.state());
    let mut lifted_fg = 0;
    for (boundary, (start, end)) in report.boundaries.iter().zip(expected) {
        let interval = boundary
            .interval
            .as_ref()
            .expect("positive physical interval");
        assert_eq!(interval.receipt.start(), SimTimeNs(start));
        assert_eq!(interval.receipt.end(), SimTimeNs(end));
        assert_eq!(interval.flowsheet.receipt.energy.residual_j, 0);
        assert_eq!(
            interval.flowsheet.receipt.energy.cumulative_abs_residual_j,
            0
        );
        outflows.extend(
            interval
                .exports
                .values()
                .map(|stream| stream.inventory.clone()),
        );
        assert_eq!(
            boundary.receipt.event_receipts().len(),
            boundary.events.len()
        );
        for (trace, event) in boundary
            .receipt
            .event_receipts()
            .iter()
            .zip(&boundary.events)
        {
            assert_eq!(
                (trace.key, trace.scheduled_event),
                declared_events[&event.key.id]
            );
            assert_eq!(trace.effect, event.effect.digest());
        }
        for event in &boundary.events {
            if let OperationalEffect::Logistics(result) = &event.effect {
                for product in result.exports.values() {
                    lifted_fg += mass_fg(&[product.inventory().clone()]);
                    outflows.push(product.inventory().clone());
                }
            }
        }
    }
    assert_eq!(atoms(&inflows), atoms(&outflows));
    assert_eq!(mass_fg(&inflows), mass_fg(&outflows));
    // Independent synthetic chemistry: 514 g/h in naphtha mode for two
    // hours, then 512 g/h in distillate mode. The 1.5-hour lift removes 771 g.
    assert_eq!(lifted_fg, 771 * FG_PER_GRAM as i128);
    assert_eq!(
        world.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        769 * FG_PER_GRAM
    );
    assert_eq!(
        world.state().process_sequence().totals().energy.residual_j,
        0
    );
    let close = &world.driver().observations[0];
    assert_eq!(close.at, SimTimeNs(3 * HOUR_NS));
    assert_eq!(close.intervals, 4);
    assert_eq!(close.product_fg, 769 * FG_PER_GRAM);
}

#[test]
fn initial_event_permutations_have_identical_history_and_native_results() {
    let materials = Materials::new();
    let mut forward = simulation(&materials, StorageLimits::default(), default_events(true));
    let mut events = default_events(true);
    events.reverse();
    let mut reverse = simulation(&materials, StorageLimits::default(), events);
    assert_eq!(forward.digest(), reverse.digest());
    let a = forward.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    let b = reverse.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(a.is_complete() && b.is_complete());
    assert_eq!(forward.digest(), reverse.digest());
    assert_eq!(forward.head(), reverse.head());
    assert_eq!(forward.state().head(), reverse.state().head());
    assert_eq!(stocks(forward.state()), stocks(reverse.state()));
    assert_eq!(forward.driver().handled, reverse.driver().handled);
}

#[test]
fn future_hydrogen_cannot_fund_physics_ending_at_its_arrival() {
    let materials = Materials::new();
    let limits = StorageLimits {
        hydrogen_umol: 1_000_000,
        ..StorageLimits::default()
    };
    let arrival = |at| {
        event(
            at,
            PriorityClass::Commit,
            "needed-hydrogen",
            Action::CargoAndLift {
                lift: false,
                oil_umol: 0,
                hydrogen_umol: 20_000_000,
            },
        )
    };
    let mut too_late = simulation(&materials, limits, vec![arrival(HOUR_NS)]);
    let before = (too_late.digest(), too_late.head(), stocks(too_late.state()));
    let report = too_late.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(matches!(
        report.halt.as_ref(),
        Some(AdvanceError::Driver {
            event: None,
            source: DriverError::InsufficientStock,
            ..
        })
    ));
    assert!(report.boundaries.is_empty());
    assert_eq!(too_late.now(), SimTimeNs(0));
    assert_eq!(
        (too_late.digest(), too_late.head(), stocks(too_late.state())),
        before
    );
    assert!(too_late.driver().handled.is_empty());
    assert_eq!(too_late.queue().next_time(), Some(SimTimeNs(HOUR_NS)));

    let mut in_time = simulation(&materials, limits, vec![arrival(0)]);
    let report = in_time.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(
        in_time.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        514 * FG_PER_GRAM
    );
}

#[test]
fn exhausted_event_budget_rolls_back_the_whole_boundary_and_retry_applies_once() {
    let materials = Materials::new();
    let observation = event(
        HOUR_NS,
        PriorityClass::Close,
        "hour-close",
        Action::Observe {
            label: "hour".into(),
        },
    );
    let mut world = simulation(&materials, StorageLimits::default(), vec![observation]);
    let before = (
        world.digest(),
        world.head(),
        world.state().head(),
        world.driver().digest(),
    );
    let mut meter = Meter(1000);
    let report = world.advance_until(
        SimTimeNs(HOUR_NS),
        AdvanceBudget {
            max_boundaries: 2,
            max_events: 0,
        },
        &mut meter,
    );
    assert!(matches!(
        report.halt.as_ref(),
        Some(AdvanceError::BudgetExhausted {
            kind: BudgetKind::Events,
            ..
        })
    ));
    assert!(report.boundaries.is_empty());
    assert_eq!(
        (
            world.digest(),
            world.head(),
            world.state().head(),
            world.driver().digest()
        ),
        before
    );
    assert!(meter.0 < 1000, "rejected boundary work remains charged");
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut meter);
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(world.state().settled_intervals(), 1);
    assert_eq!(world.driver().handled.len(), 1);
    assert_eq!(world.driver().observations.len(), 1);
    let head = world.head();
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut meter);
    assert!(report.is_complete());
    assert!(report.boundaries.is_empty());
    assert_eq!(world.head(), head);
}

#[test]
fn congested_storage_retains_prior_progress_and_the_unexecuted_mode_event() {
    let materials = Materials::new();
    let mut world = simulation(
        &materials,
        StorageLimits {
            product_capacity_fg: 800 * FG_PER_GRAM,
            ..StorageLimits::default()
        },
        default_events(false),
    );
    let report = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    match report.halt.as_ref() {
        Some(AdvanceError::Driver {
            event: None,
            source:
                DriverError::Process(SettlementError::Tank {
                    source:
                        TankError::MaximumMassExceeded {
                            actual_fg,
                            maximum_fg,
                            ..
                        },
                    ..
                }),
            ..
        }) => {
            assert_eq!(*actual_fg, 1028 * FG_PER_GRAM);
            assert_eq!(*maximum_fg, 800 * FG_PER_GRAM);
        }
        other => panic!("expected native product-capacity refusal, got {other:?}"),
    }
    assert_eq!(report.boundaries.len(), 2);
    assert_eq!(world.now(), SimTimeNs(3 * HOUR_NS / 2));
    assert_eq!(world.state().settled_intervals(), 2);
    assert_eq!(
        world.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        771 * FG_PER_GRAM
    );
    assert_eq!(world.driver().mode(), "naphtha");
    assert_eq!(world.driver().handled.len(), 1);
    assert_eq!(world.queue().next_time(), Some(SimTimeNs(2 * HOUR_NS)));
    let before = (world.digest(), world.head(), stocks(world.state()));
    let retry = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(retry.halt.is_some());
    assert!(retry.boundaries.is_empty());
    assert_eq!(
        (world.digest(), world.head(), stocks(world.state())),
        before
    );
}

#[test]
fn handler_failure_rolls_back_driver_mutation_and_completed_interval() {
    let materials = Materials::new();
    let mut world = simulation(
        &materials,
        StorageLimits::default(),
        vec![
            event(
                2 * HOUR_NS,
                PriorityClass::Commit,
                "staged-cargo-and-lift",
                Action::CargoAndLift {
                    lift: true,
                    oil_umol: 2_000_000,
                    hydrogen_umol: 7_500_000,
                },
            ),
            event(
                2 * HOUR_NS,
                PriorityClass::Collect,
                "reject-after-mutation",
                Action::Reject,
            ),
        ],
    );
    let first = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(first.is_complete());
    let before = (
        world.digest(),
        world.head(),
        world.state().head(),
        world.driver().digest(),
    );
    let report = world.advance_until(SimTimeNs(2 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(matches!(
        report.halt.as_ref(),
        Some(AdvanceError::Driver {
            event: Some(_),
            source: DriverError::ScriptedRefusal,
            ..
        })
    ));
    assert_eq!(
        report.events_attempted, 2,
        "cargo/lift ran before the failing handler"
    );
    assert!(report.boundaries.is_empty());
    assert_eq!(
        (
            world.digest(),
            world.head(),
            world.state().head(),
            world.driver().digest()
        ),
        before
    );
    assert_eq!(world.now(), SimTimeNs(HOUR_NS));
    assert_eq!(world.driver().mode(), "naphtha");
    assert!(world.driver().handled.is_empty());
    assert_eq!(world.queue().next_time(), Some(SimTimeNs(2 * HOUR_NS)));
}

#[test]
fn due_now_event_never_integrates_a_zero_length_interval_or_replays() {
    let materials = Materials::new();
    let due = event(
        0,
        PriorityClass::Close,
        "opening-observation",
        Action::Observe {
            label: "opening".into(),
        },
    );
    let mut world = simulation(&materials, StorageLimits::default(), vec![due.clone()]);
    let native_head = world.state().head();
    let report = world.advance_until(SimTimeNs(0), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete());
    assert_eq!(report.boundaries.len(), 1);
    assert!(report.boundaries[0].interval.is_none());
    assert_eq!(world.state().settled_intervals(), 0);
    assert_eq!(world.state().head(), native_head);
    assert_eq!(world.driver().observations[0].product_fg, 0);
    let head = world.head();
    assert!(world.enqueue(vec![due]).is_err());
    assert_eq!(world.head(), head);
    let report = world.advance_until(SimTimeNs(0), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete() && report.boundaries.is_empty());
}

#[test]
fn stopping_between_physics_ticks_integrates_only_the_elapsed_charge() {
    let materials = Materials::new();
    let mut world = simulation(&materials, StorageLimits::default(), vec![]);
    let first = world.advance_until(SimTimeNs(HOUR_NS / 4), generous_budget(), &mut Meter(1000));
    assert!(first.is_complete(), "{:?}", first.halt);
    assert_eq!(
        world.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        1285 * FG_PER_GRAM / 10
    );
    let second = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(second.is_complete(), "{:?}", second.halt);
    assert_eq!(
        world.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        514 * FG_PER_GRAM
    );
    assert_eq!(world.state().settled_intervals(), 2);
}

#[test]
fn heating_allowances_follow_event_splits_without_changing_graph_pins() {
    let materials = Materials::new();
    let mut world = simulation(&materials, StorageLimits::default(), default_events(true));
    let graph = world.state().process_sequence().graph_digest();
    let initial_kernels = world.state().process_sequence().kernel_digest();
    let report = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let expected = [10_000_000, 5_000_000, 5_000_000, 10_000_000];
    assert_eq!(report.boundaries.len(), expected.len());
    let mut total = 0;
    let mut declaration = None;
    for (boundary, maximum_j) in report.boundaries.iter().zip(expected) {
        let interval = boundary.interval.as_ref().unwrap();
        let receipt = &interval.flowsheet.receipt;
        assert_eq!(receipt.graph, graph);
        let expected_interval = PhysicalInterval {
            start: interval.receipt.start(), end: interval.receipt.end(),
        };
        assert_eq!(receipt.interval, Some(expected_interval));
        let allowances = receipt.rate_envelopes.as_ref().expect("rate evidence");
        assert_eq!(allowances.interval(), expected_interval);
        if let Some(pinned) = declaration {
            assert_eq!(allowances.declarations_digest(), pinned);
        } else {
            declaration = Some(allowances.declarations_digest());
        }
        assert_eq!(allowances.utility_capacities().len(), 1);
        assert_eq!(allowances.utility_capacities()[0].maximum_j, maximum_j);
        assert_eq!(receipt.utilities.len(), 1);
        let heating = &receipt.utilities[0];
        assert_eq!(heating.kind, UtilityKind::Heating);
        assert_eq!(heating.maximum_j, maximum_j);
        assert!(heating.used_j > 0 && heating.used_j <= maximum_j);
        total += heating.maximum_j;
    }
    assert_eq!(total, 30_000_000); // Three hours, including two half-hour intervals.
    assert_eq!(world.state().process_sequence().graph_digest(), graph);
    assert_ne!(world.state().process_sequence().kernel_digest(), initial_kernels);
    assert_eq!(world.driver().mode(), "distillate");
    // These assertions qualify only the fixed rate allowance. The fixture's
    // one-interval gas buffer still does not have clock-independent dynamics.
}

#[test]
fn short_interval_cannot_borrow_the_whole_hour_heating_allowance() {
    let materials = Materials::new();
    let end = SimTimeNs(HOUR_NS / 4);
    let fixed = Controls {
        heating_capacity_j: 300_000,
        ..Controls::default()
    };
    let mut old_limit = simulation_with_controls(
        &materials, StorageLimits::default(), fixed, vec![],
    );
    let accepted = old_limit.advance_until(end, generous_budget(), &mut Meter(1000));
    assert!(accepted.is_complete(), "{:?}", accepted.halt);
    let old_heating = &accepted.boundaries[0].interval.as_ref().unwrap()
        .flowsheet.receipt.utilities[0];
    assert_eq!(old_heating.maximum_j, 300_000);
    // The declared synthetic feed needs more than 75 kJ in this quarter-hour,
    // but less than the old 300 kJ allowance assigned to every interval.
    assert!(old_heating.used_j > 75_000 && old_heating.used_j <= 300_000);

    let rate = Controls {
        heating_capacity_rate: Some(CapacityRate::new(
            300_000, HOUR_NS, SimTimeNs(0),
        ).unwrap()),
        ..fixed
    };
    let mut limited = simulation_with_controls(
        &materials, StorageLimits::default(), rate, vec![],
    );
    let before = (
        limited.digest(), limited.head(), limited.state().head(),
        limited.driver().digest(), stocks(limited.state()),
    );
    let mut meter = Meter(1000);
    let refused = limited.advance_until(end, generous_budget(), &mut meter);
    match refused.halt.as_ref() {
        Some(AdvanceError::Driver {
            event: None,
            source: DriverError::Process(SettlementError::Flowsheet(
                RunError::UtilityCapacity { kind, used_j, maximum_j, .. },
            )),
            ..
        }) => {
            assert_eq!(*kind, UtilityKind::Heating);
            assert_eq!(*maximum_j, 75_000);
            assert_eq!(*used_j, old_heating.used_j);
        }
        other => panic!("expected native rate-limited heating refusal, got {other:?}"),
    }
    assert!(refused.boundaries.is_empty());
    assert_eq!(limited.now(), SimTimeNs(0));
    assert_eq!(limited.state().settled_intervals(), 0);
    assert_eq!((
        limited.digest(), limited.head(), limited.state().head(),
        limited.driver().digest(), stocks(limited.state()),
    ), before);
    assert!(meter.0 < 1000, "rejected rate-boundary work remains charged");
}

#[test]
fn heating_rate_declaration_is_bound_to_driver_and_initial_graph() {
    let materials = Materials::new();
    let controls = scheduled_controls();
    let base = simulation_with_controls(
        &materials, StorageLimits::default(), controls, vec![],
    );
    for altered_rate in [
        None,
        Some(CapacityRate::new(9_000_000, HOUR_NS, SimTimeNs(0)).unwrap()),
        Some(CapacityRate::new(10_000_000, HOUR_NS / 2, SimTimeNs(0)).unwrap()),
        Some(CapacityRate::new(10_000_000, HOUR_NS, SimTimeNs(1)).unwrap()),
    ] {
        let altered = simulation_with_controls(
            &materials, StorageLimits::default(),
            Controls { heating_capacity_rate: altered_rate, ..controls }, vec![],
        );
        assert_ne!(base.driver().digest(), altered.driver().digest());
        assert_ne!(
            base.state().process_sequence().graph_digest(),
            altered.state().process_sequence().graph_digest(),
        );
        assert_ne!(base.digest(), altered.digest());
    }
}

#[test]
fn boundary_budget_pause_and_resume_matches_uninterrupted_execution() {
    let materials = Materials::new();
    let mut paused = simulation(&materials, StorageLimits::default(), default_events(true));
    let mut full = simulation(&materials, StorageLimits::default(), default_events(true));
    let report = paused.advance_until(
        SimTimeNs(3 * HOUR_NS),
        AdvanceBudget {
            max_boundaries: 1,
            max_events: 32,
        },
        &mut Meter(1000),
    );
    assert!(matches!(
        report.halt.as_ref(),
        Some(AdvanceError::BudgetExhausted {
            kind: BudgetKind::Boundaries,
            ..
        })
    ));
    assert_eq!(report.boundaries.len(), 1);
    assert_eq!(paused.now(), SimTimeNs(HOUR_NS));
    let remainder =
        paused.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    let all = full.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(remainder.is_complete() && all.is_complete());
    assert_eq!(paused.digest(), full.digest());
    assert_eq!(paused.head(), full.head());
}

#[test]
fn no_work_budget_publishes_no_simulation_progress() {
    let materials = Materials::new();
    let mut world = simulation(&materials, StorageLimits::default(), default_events(true));
    let before = (world.digest(), world.head(), world.state().head());
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(0));
    assert!(matches!(
        report.halt.as_ref(),
        Some(AdvanceError::WorkStopped { .. })
    ));
    assert!(report.boundaries.is_empty());
    assert_eq!((world.digest(), world.head(), world.state().head()), before);
}

#[test]
fn exact_rate_integration_carries_fractional_grains_across_splits() {
    let half = HOUR_NS / 2;
    assert_eq!(integrated(7, SimTimeNs(0), SimTimeNs(half)).unwrap(), 3);
    assert_eq!(
        integrated(7, SimTimeNs(half), SimTimeNs(HOUR_NS)).unwrap(),
        4
    );
    assert_eq!(integrated(7, SimTimeNs(0), SimTimeNs(HOUR_NS)).unwrap(), 7);
    assert_eq!(integrated(7, SimTimeNs(-half), SimTimeNs(0)).unwrap(), 4);
    let cuts = [0, 1, 17, half, HOUR_NS - 1, HOUR_NS];
    let sum: u64 = cuts
        .windows(2)
        .map(|pair| integrated(19, SimTimeNs(pair[0]), SimTimeNs(pair[1])).unwrap())
        .sum();
    assert_eq!(sum, 19);
    assert!(integrated(1, SimTimeNs(1), SimTimeNs(1)).is_err());
}

#[test]
fn earlier_class_at_same_boundary_sees_state_before_later_lift() {
    let materials = Materials::new();
    let events = vec![
        event(
            HOUR_NS,
            PriorityClass::Commit,
            "lift",
            Action::CargoAndLift {
                lift: true,
                oil_umol: 0,
                hydrogen_umol: 0,
            },
        ),
        event(
            HOUR_NS,
            PriorityClass::Close,
            "close-before-lift",
            Action::Observe {
                label: "closed".into(),
            },
        ),
        event(
            HOUR_NS,
            PriorityClass::Collect,
            "sample-after-lift",
            Action::Observe {
                label: "sample".into(),
            },
        ),
    ];
    let mut world = simulation(&materials, StorageLimits::default(), events);
    let report = world.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut Meter(1000));
    assert!(report.is_complete(), "{:?}", report.halt);
    let observations = &world.driver().observations;
    assert_eq!(observations.len(), 2);
    assert_eq!(observations[0].label, "closed");
    assert_eq!(observations[0].product_fg, 514 * FG_PER_GRAM);
    assert_eq!(observations[1].label, "sample");
    assert_eq!(observations[1].product_fg, 0);
    assert_eq!(world.state().settled_intervals(), 1);
}

#[test]
fn event_budget_is_shared_across_all_boundaries_in_one_advance() {
    let materials = Materials::new();
    let mut world = simulation(
        &materials,
        StorageLimits::default(),
        vec![
            event(
                HOUR_NS,
                PriorityClass::Close,
                "close-one",
                Action::Observe {
                    label: "one".into(),
                },
            ),
            event(
                2 * HOUR_NS,
                PriorityClass::Close,
                "close-two",
                Action::Observe {
                    label: "two".into(),
                },
            ),
        ],
    );
    let mut meter = Meter(1000);
    let report = world.advance_until(
        SimTimeNs(2 * HOUR_NS),
        AdvanceBudget {
            max_boundaries: 8,
            max_events: 1,
        },
        &mut meter,
    );
    assert!(matches!(
        report.halt.as_ref(),
        Some(AdvanceError::BudgetExhausted {
            kind: BudgetKind::Events,
            ..
        })
    ));
    assert_eq!(report.boundaries.len(), 1);
    assert_eq!(report.events_attempted, 1);
    assert_eq!(world.now(), SimTimeNs(HOUR_NS));
    assert_eq!(world.driver().observations.len(), 1);
    let remaining = meter.0;
    let retry = world.advance_until(
        SimTimeNs(2 * HOUR_NS),
        AdvanceBudget {
            max_boundaries: 8,
            max_events: 1,
        },
        &mut meter,
    );
    assert!(retry.is_complete(), "{:?}", retry.halt);
    assert!(meter.0 < remaining);
    assert_eq!(world.driver().observations.len(), 2);
    assert_eq!(world.state().settled_intervals(), 2);
}
