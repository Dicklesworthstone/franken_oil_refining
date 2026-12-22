//! A causal policy must execute the same scenario schedules it priced.

use forl_opt::Budget;
use forl_opt::lattice::{BatchOutcome, ProjectionError};
use forl_opt::policy::{BoundedPolicy, LandingError, Policy, PolicyError};
use forl_plan::blend::{Blend, Channel, Component, Period};
use forl_plan::landing::{Cargo, Error, Schedule, Slot, Supply, Tank};
use forl_plan::production::{Campaign, Feed, Mode, Operation};
use forl_plan::scenario::{Decision, History, InfoKey, Scenario, SimTimeNs, Tree};
use forl_plan::{Digest32, Q, Stop, WorkMeter, WorkUnits};

fn id(value: u8) -> Digest32 {
    Digest32::of("forl.policy-landing.test", &[value])
}
fn n(value: i128) -> Q {
    Q::integer(value)
}
fn q(num: i128, den: i128) -> Q {
    Q::new(num, den).unwrap()
}
fn t(value: i64) -> SimTimeNs {
    SimTimeNs(value)
}

fn campaign(prices: &[i128]) -> Campaign {
    Campaign {
        paths: None,
        blend: Blend {
            context: id(10),
            qualities: vec![],
            components: vec![Component {
                name: "oil".into(),
                quality: vec![],
                opening: n(0),
                capacity: n(1),
                terminal: vec![],
            }],
            periods: prices
                .iter()
                .map(|&price| Period {
                    edition: id(11),
                    receipts: vec![n(0)],
                    holding_cost: vec![n(1)],
                    channels: vec![Channel {
                        name: "sale".into(),
                        minimum: n(0),
                        capacity: n(1),
                        netback: n(price),
                        specs: vec![],
                    }],
                })
                .collect(),
        },
        operations: prices
            .iter()
            .map(|_| Operation {
                limits: vec![("CDU".into(), n(1))],
                feeds: vec![Feed {
                    name: "crude".into(),
                    source: id(12),
                    minimum: n(0),
                    maximum: n(1),
                    cost: n(0),
                    pools: vec![vec![Mode {
                        name: "distill".into(),
                        physical: id(13),
                        net: n(0),
                        loads: vec![n(1)],
                        outputs: vec![n(1)],
                    }]],
                }],
            })
            .collect(),
    }
}

fn supply(high: bool, invoice: i128, periods: usize) -> Supply {
    Supply {
        slots: (0..periods)
            .map(|i| Slot {
                at: t((i as i64 + 1) * 10),
                berth: true,
                high_water: i > 0 || high,
            })
            .collect(),
        tanks: vec![Tank {
            source: id(12),
            opening: n(0),
            capacity: n(1),
            step: n(1),
        }],
        cargoes: vec![Cargo {
            id: id(14),
            tank: 0,
            quantity: n(1),
            invoice: n(invoice),
            required: false,
            earliest: t(10),
            latest: t(periods as i64 * 10),
            high_water: true,
            fees: vec![n(0); periods],
        }],
    }
}

fn schedules() -> [Schedule; 2] {
    let refinery = campaign(&[10, 8]);
    [true, false].map(|high| supply(high, 3, 2).compile(&refinery).unwrap())
}

fn history(branch: u8, release: i64) -> History {
    History::new(vec![
        InfoKey::lab(id(20), id(branch), t(0), t(release)).unwrap(),
    ])
    .unwrap()
}

fn scenarios(schedules: &[Schedule; 2], release: i64) -> Vec<Scenario> {
    schedules
        .iter()
        .enumerate()
        .map(|(i, schedule)| Scenario {
            id: id(i as u8 + 1),
            probability: q(i as i128 + 1, 3),
            history: history(i as u8 + 1, release),
            problem: schedule.problem().clone(),
        })
        .collect()
}

fn tree(schedules: &[Schedule; 2], release: i64) -> Tree {
    Tree::new(
        scenarios(schedules, release),
        schedules[0].decisions(&[t(0)]).unwrap(),
    )
    .unwrap()
}

fn solve<'a>(tree: &'a Tree, schedule: &Schedule) -> BoundedPolicy<'a> {
    BoundedPolicy::solve(tree, schedule.steps(), 2048, &mut Budget::new(100_000)).unwrap()
}

#[test]
fn tide_policies_replay_each_landing_and_weight_the_actual_cash_contributions() {
    let schedules = schedules();
    let fine = tree(&schedules, 5);
    let coarse = tree(&schedules, 15);
    let fine_policy = solve(&fine, &schedules[0]);
    let coarse_policy = solve(&coarse, &schedules[0]);
    // Mapping order is deliberately opposite to the tree's order.
    let mapped = [(id(2), &schedules[1]), (id(1), &schedules[0])];
    let fine_log = fine_policy
        .replay_landing(&mapped, &mut Budget::new(100_000))
        .unwrap();
    let coarse_log = coarse_policy
        .replay_landing(&mapped, &mut Budget::new(100_000))
        .unwrap();
    assert_eq!(fine_log.tree(), fine.problem().digest());
    assert_eq!(fine_log.expected(), q(17, 3));
    assert_eq!(coarse_log.expected(), n(5));
    assert_eq!(
        fine_policy.advantage_bounds(&coarse_policy, n(0)),
        Ok([q(2, 3); 2])
    );
    assert_eq!(fine_log.branches().len(), 2);
    for (i, branch) in fine_log.branches().iter().enumerate() {
        assert_eq!(branch.scenario(), id(i as u8 + 1));
        assert_eq!(branch.probability(), q(i as i128 + 1, 3));
        let ledger = branch.ledger();
        assert_eq!(ledger.invoices, n(3));
        assert_eq!(ledger.fees, n(0));
        assert_eq!(ledger.operating.feed_cost, n(0));
        assert_eq!(ledger.contribution, if i == 0 { n(7) } else { n(5) });
        assert_eq!(ledger.visits[i].cargo, Some(0));
        assert_eq!(ledger.visits[i].peak, vec![n(1)]);
        assert_eq!(ledger.visits[i].withdrawn, vec![n(1)]);
        assert_eq!(ledger.visits[1].closing, vec![n(0)]);
        assert_eq!(coarse_log.branches()[i].ledger().visits[0].cargo, None);
        assert_eq!(coarse_log.branches()[i].ledger().visits[1].cargo, Some(0));
    }
    // Procurement happens before either tide result is visible.
    let first = fine_policy
        .dispatch()
        .at(t(0), &History::default())
        .unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].column, schedules[0].purchases()[0]);
    assert_eq!(first[0].amount, n(1));
    assert_eq!(
        fine_policy.dispatch().at(t(0), &history(99, 5)).unwrap(),
        first
    );
    assert_eq!(
        fine_policy.dispatch().at(t(10), &history(99, 5)),
        Err(PolicyError::UnknownHistory)
    );

    let strict =
        Policy::solve(&fine, schedules[0].steps(), 2048, &mut Budget::new(100_000)).unwrap();
    assert_eq!(
        strict
            .replay_landing(&mapped, &mut Budget::new(100_000))
            .unwrap(),
        fine_log
    );
    strict.verify(&mut Budget::new(100_000)).unwrap();
}

#[test]
fn a_capped_policy_replays_its_whole_operating_mode_without_closing_the_gap() {
    let mut refinery = campaign(&[10]);
    let operation = &mut refinery.operations[0];
    operation.limits.push(("hydrogen".into(), n(1)));
    operation.feeds[0].pools[0] = vec![
        Mode {
            name: "deep".into(),
            physical: id(30),
            net: n(0),
            loads: vec![n(1), n(2)],
            outputs: vec![n(1)],
        },
        Mode {
            name: "lean".into(),
            physical: id(31),
            net: n(-6),
            loads: vec![n(1), n(0)],
            outputs: vec![n(1)],
        },
    ];
    let mut inbound = supply(true, 3, 1);
    inbound.cargoes[0].required = true;
    let schedule = inbound.compile(&refinery).unwrap();
    let tree = Tree::new(
        vec![Scenario {
            id: id(1),
            probability: n(1),
            history: History::default(),
            problem: schedule.problem().clone(),
        }],
        schedule.decisions(&[t(0)]).unwrap(),
    )
    .unwrap();
    let policy =
        BoundedPolicy::solve(&tree, schedule.steps(), 2, &mut Budget::new(10_000)).unwrap();
    assert!(matches!(policy.outcome(), BatchOutcome::Feasible(_)));
    assert_eq!(policy.expected_bounds(), [n(1), n(4)]);
    let replay = policy
        .replay_landing(&[(id(1), &schedule)], &mut Budget::new(10_000))
        .unwrap();
    assert_eq!(replay.expected(), n(1));
    let ledger = replay.branches()[0].ledger();
    assert_eq!(ledger.visits[0].cargo, Some(0));
    assert_eq!(ledger.visits[0].withdrawn, vec![n(1)]);
    assert_eq!(ledger.operating.mode_net, n(-6));
    assert_eq!(ledger.invoices, n(3));
    assert_eq!(ledger.contribution, n(1));
    assert_eq!(policy.expected_bounds(), [n(1), n(4)]);
}

#[test]
fn physical_replay_requires_a_unique_complete_mapping_to_exact_schedules() {
    let schedules = schedules();
    let tree = tree(&schedules, 5);
    let policy = solve(&tree, &schedules[0]);
    for (mapped, error) in [
        (
            vec![(id(1), &schedules[0])],
            LandingError::MissingScenario(id(2)),
        ),
        (
            vec![(id(1), &schedules[0]), (id(1), &schedules[0])],
            LandingError::DuplicateScenario(id(1)),
        ),
        (
            vec![
                (id(1), &schedules[0]),
                (id(2), &schedules[1]),
                (id(99), &schedules[0]),
            ],
            LandingError::UnknownScenario(id(99)),
        ),
        (
            vec![(id(1), &schedules[1]), (id(2), &schedules[0])],
            LandingError::StaleSchedule(id(1)),
        ),
    ] {
        let mut meter = Budget::new(0);
        assert_eq!(policy.replay_landing(&mapped, &mut meter), Err(error));
        assert_eq!(meter.used(), 0);
    }
    let repriced = supply(true, 4, 2).compile(&campaign(&[10, 8])).unwrap();
    assert_eq!(
        policy.replay_landing(
            &[(id(1), &repriced), (id(2), &schedules[1])],
            &mut Budget::new(0)
        ),
        Err(LandingError::StaleSchedule(id(1)))
    );
}

#[test]
fn a_relaxed_grid_or_future_dated_operating_actions_cannot_borrow_physical_evidence() {
    let schedules = schedules();
    let tree = tree(&schedules, 5);
    let mapped = [(id(1), &schedules[0]), (id(2), &schedules[1])];
    let relaxed = BoundedPolicy::solve(&tree, &[], 2048, &mut Budget::new(100_000)).unwrap();
    assert_eq!(
        relaxed.replay_landing(&mapped, &mut Budget::new(0)),
        Err(LandingError::BatchGridMismatch(id(1)))
    );
    // Canonical order, not the order a caller listed steps, defines the grid.
    let mut reversed = schedules[0].steps().to_vec();
    reversed.reverse();
    let reordered =
        BoundedPolicy::solve(&tree, &reversed, 2048, &mut Budget::new(100_000)).unwrap();
    assert_eq!(
        reordered
            .replay_landing(&mapped, &mut Budget::new(100_000))
            .unwrap()
            .expected(),
        q(17, 3)
    );

    // The numerical proof would permit clairvoyant first-period unloading
    // if every operation were falsely dated after the tide disclosure.
    let mut late_clocks = vec![Decision::at(t(30)); tree.decisions().len()];
    late_clocks[schedules[0].purchases()[0]] = Decision::at(t(0));
    let future = Tree::new(scenarios(&schedules, 15), late_clocks).unwrap();
    let future_policy = solve(&future, &schedules[0]);
    assert_eq!(future_policy.expected_bounds(), [q(17, 3); 2]);
    assert_eq!(
        future_policy.replay_landing(&mapped, &mut Budget::new(0)),
        Err(LandingError::ClockMismatch(id(1)))
    );

    let mut late_purchase = schedules[0].decisions(&[t(0)]).unwrap();
    late_purchase[schedules[0].purchases()[0]] = Decision::at(t(20));
    let late_tree = Tree::new(scenarios(&schedules, 5), late_purchase).unwrap();
    let late_policy = solve(&late_tree, &schedules[0]);
    assert_eq!(
        late_policy.replay_landing(&mapped, &mut Budget::new(0)),
        Err(LandingError::InvalidClocks {
            scenario: id(1),
            error: Error::PurchaseAfterArrival(0)
        })
    );
}

struct CancelAfter(u64);
impl WorkMeter for CancelAfter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Cancelled)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

#[test]
fn proof_work_does_not_pay_for_branch_replays_and_no_partial_ledger_escapes() {
    let schedules = schedules();
    let tree = tree(&schedules, 5);
    let policy = solve(&tree, &schedules[0]);
    let mapped = [(id(1), &schedules[0]), (id(2), &schedules[1])];
    let mut proof = Budget::new(100_000);
    policy.verify(&mut proof).unwrap();
    let work = proof.used();
    assert_eq!(
        policy.replay_landing(&mapped, &mut Budget::new(0)),
        Err(LandingError::Policy(PolicyError::Projection(
            ProjectionError::Stopped(Stop::Budget)
        )))
    );
    for extra in 0..2 {
        let scenario = id(extra as u8 + 1);
        assert_eq!(
            policy.replay_landing(&mapped, &mut Budget::new(work + extra)),
            Err(LandingError::Stopped {
                scenario,
                stop: Stop::Budget
            })
        );
        assert_eq!(
            policy.replay_landing(&mapped, &mut CancelAfter(work + extra)),
            Err(LandingError::Stopped {
                scenario,
                stop: Stop::Cancelled
            })
        );
    }
    let mut complete = Budget::new(work + 2);
    policy.replay_landing(&mapped, &mut complete).unwrap();
    assert_eq!(complete.used(), work + 2);

    let strict =
        Policy::solve(&tree, schedules[0].steps(), 2048, &mut Budget::new(100_000)).unwrap();
    let mut strict_proof = Budget::new(100_000);
    strict.verify(&mut strict_proof).unwrap();
    assert_eq!(
        strict.replay_landing(&mapped, &mut Budget::new(strict_proof.used() + 1)),
        Err(LandingError::Stopped {
            scenario: id(2),
            stop: Stop::Budget
        })
    );
}

#[test]
fn seeded_root_only_policy_replays_the_current_landing_schedules() {
    let schedules = schedules();
    let tree = tree(&schedules, 5);
    let previous = solve(&tree, &schedules[0]);
    let seed = previous.outcome().executed().primal();
    let mapped = [(id(2), &schedules[1]), (id(1), &schedules[0])];
    let prior_log = previous
        .replay_landing(&mapped, &mut Budget::new(100_000))
        .unwrap();
    for cap in [0, 1] {
        let current = BoundedPolicy::solve_seeded(
            &tree,
            schedules[0].steps(),
            seed,
            cap,
            &mut Budget::new(100_000),
        )
        .unwrap();
        assert_eq!(current.outcome().nodes(), 1);
        assert_eq!(
            current
                .replay_landing(&mapped, &mut Budget::new(100_000))
                .unwrap(),
            prior_log
        );
        assert_eq!(
            current.dispatch().at(t(0), &History::default()).unwrap()[0].amount,
            n(1)
        );
    }
    // A valid root incumbent still cannot make a different supply schedule
    // inherit the numerical and physical evidence of the current tree.
    let changed = supply(true, 4, 2).compile(&campaign(&[10, 8])).unwrap();
    let current = BoundedPolicy::solve_seeded(
        &tree,
        schedules[0].steps(),
        seed,
        1,
        &mut Budget::new(100_000),
    )
    .unwrap();
    assert_eq!(
        current.replay_landing(
            &[(id(1), &changed), (id(2), &schedules[1])],
            &mut Budget::new(100_000)
        ),
        Err(LandingError::StaleSchedule(id(1)))
    );
}
