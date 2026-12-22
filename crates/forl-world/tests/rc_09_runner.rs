//! RC-09.2: a made-up month behind the gym contract, driven through `WorldRunner` alone.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_season.rs"]
mod season;

use forl_flowsheet::network::{MaterialAmount, WorkUnits};
use forl_gym_contract::canon::Opaque;
use forl_gym_contract::observation_types::{Digest32, SeatId, SimTimeNs};
use forl_gym_contract::{
    AbstainReason, AgentMove, BranchId, CloseKey, HandoffBody, HandoffId, HandoffKind, HandoffReplyKind,
    HandoffResponse, HandoffTarget, InfoPurchase, ObligationId, PeriodId, PlannerModelDelta, Refusal, SeasonId,
    Snapshot, StandingOrderId, StandingOrderOp, TypedHandoff, WakeTrigger, WorkBudget, WorldRunner,
};
use forl_world::provisional::{Opening, ProvisionalRunner, physical_state};
use season::{
    BUDGET, Call, DAY_NS, END, FULL_RATE, HOUR_NS, Materials, Plant, Residual, Runner, abstain, card, half_rate_order,
    instants, opening, perform, planner, residual, runner, scheduler, script,
};

fn opened(m: &Materials) -> Runner<'_> {
    let mut runner = runner(m);
    runner.open(&season::season(), BranchId(0)).unwrap();
    runner
}

fn play(runner: &mut Runner<'_>, calls: &[Call]) {
    for call in calls {
        perform(runner, call).unwrap_or_else(|refusal| panic!("{}: {refusal}", call.name()));
    }
}

fn digest(runner: &Runner<'_>) -> Digest32 {
    runner.world().unwrap().digest()
}

fn until(day: i64) -> Vec<Call> {
    let end = SimTimeNs(day * DAY_NS);
    script(&[], true).into_iter().take_while(|call| !matches!(call, Call::Until(at) if *at > end)).collect()
}

/// The calls up to a wake of both seats, before either has answered.
fn before_the_round(day: i64) -> Vec<Call> {
    let mut calls = until(day);
    while matches!(calls.last(), Some(Call::Move(..))) {
        calls.pop();
    }
    calls
}

#[track_caller]
fn assert_refused<T: std::fmt::Debug>(result: Result<T, Box<Refusal>>, code: u16, words: &str) {
    let refusal = result.expect_err("this must be refused");
    assert_eq!(refusal.code().value(), code, "{refusal}");
    assert!(refusal.what().contains(words), "{refusal}");
}

#[test]
fn thirty_day_closure() {
    let m = Materials::new();
    let mut runner = opened(&m);
    for call in script(&[], true) {
        play(&mut runner, std::slice::from_ref(&call));
        assert_eq!(residual(runner.world().unwrap()), Residual::default(), "after {}", call.name());
    }
    let world = runner.world().unwrap();
    assert_eq!((world.now(), world.state().settled_intervals()), (END, 720));
    // The daily closes are counted by the world itself and must agree.
    let closes = world.driver().closes();
    assert_eq!(closes.len(), 30);
    for close in closes {
        let mass = close.mass();
        assert_eq!(mass.opening_fg + mass.imports_fg, mass.exports_fg + mass.sinks_fg + mass.closing_fg);
        assert!(mass.exports_fg > 0, "something is shipped every day");
        assert_eq!(close.process_energy().residual_j, 0);
    }
    assert_eq!(closes.iter().filter(|close| close.mass().imports_fg > 0).count(), 9, "nine cargoes");
    assert!(runner.advance_to_next_wake(&BUDGET).unwrap().seats.is_empty(), "nobody wakes after the end");
}

#[test]
fn an_idle_cast_reaches_the_end_with_full_tanks() {
    let m = Materials::new();
    let mut runner = opened(&m);
    play(&mut runner, &script(&[], false));
    let world = runner.world().unwrap();
    assert_eq!(residual(world), Residual::default());
    // Nobody ships, so the tanks fill and the unit throttles itself: more than a gram of gas on the first day, less than a
    // milligram on the last, and no cargo finds room.
    let closes = world.driver().closes();
    let mass = |day: usize| closes[day].mass();
    assert!(mass(0).exports_fg > 1_000_000_000_000_000 && mass(29).exports_fg < 1_000_000_000_000, "{:?}", mass(29));
    assert_eq!(mass(29).imports_fg, 0);
    assert_eq!(world.driver().control().rate, FULL_RATE, "the plan itself has not changed");
}

#[test]
fn restore_equals_uninterrupted() {
    let m = Materials::new();
    let cuts = instants(9, 20);
    let calls = script(&cuts, true);
    let mut whole = opened(&m);
    play(&mut whole, &calls);
    let expected = digest(&whole);
    std::thread::scope(|scope| {
        for part in cuts.chunks(5) {
            let (calls, m) = (&calls, &m);
            scope.spawn(move || {
                let mut runner = opened(m);
                let mut saved = Vec::new();
                for (step, call) in calls.iter().enumerate() {
                    play(&mut runner, std::slice::from_ref(call));
                    // Also between the answers of the two seats, once in each part.
                    let between = saved.len() == 2 && matches!(call, Call::Move(seat, _) if *seat == planner());
                    if between || matches!(call, Call::Until(at) if part.contains(at)) {
                        saved.push((step + 1, runner.snapshot(), digest(&runner)));
                    }
                }
                assert_eq!(digest(&runner), expected, "taking a snapshot changes nothing");
                assert_eq!(saved.len(), part.len() + 1);
                for (step, snapshot, then) in &saved {
                    runner.restore(snapshot);
                    assert_eq!(digest(&runner), *then);
                    play(&mut runner, &calls[*step..]);
                    assert_eq!(digest(&runner), expected, "from call {step}");
                }
            });
        }
    });
}

/// Four days whose opening lists its events, closes, seats and channels in another order for every `turn`.
/// Day 3 brings two cargoes, a close, a gauge reading and both wakes at one instant.
fn crowded(m: &Materials, turn: usize) -> (Digest32, Digest32) {
    let mut runner = ProvisionalRunner::new(|id: &SeasonId| {
        let mut opening: Opening<'_, Plant<'_>> = opening(m, id)?;
        opening.events.push(season::cargo("second-cargo", 3 * DAY_NS));
        if turn % 2 == 1 {
            opening.events.reverse();
            opening.closes.reverse();
            opening.seats.reverse();
            opening.channels.reverse();
        }
        let (events, closes) = (opening.events.len(), opening.closes.len());
        opening.events.rotate_left(turn % events);
        opening.closes.rotate_left(turn * 3 % closes);
        Some(opening)
    });
    runner.open(&season::season(), BranchId(0)).unwrap();
    play(&mut runner, &until(4));
    (digest(&runner), runner.balances().receipt)
}

#[test]
fn same_time_order() {
    let m = Materials::new();
    let expected = crowded(&m, 0);
    for turn in 1..8 {
        assert_eq!(crowded(&m, turn), expected, "order {turn}");
    }
}

#[test]
fn refused_move_no_change() {
    let m = Materials::new();
    let mut runner = opened(&m);
    play(&mut runner, &before_the_round(1));
    let now = SimTimeNs(DAY_NS);
    let decide = |seat: SeatId, at: SimTimeNs, verb: &str, bytes: Vec<u8>, cites: &[&str]| {
        AgentMove::Decide(card(seat, at, verb, bytes, cites))
    };
    let opaque = || Opaque { schema: "forl.test".into(), version: 1, bytes: vec![1] };
    let handoff = HandoffId::parse("handoff-1").unwrap();
    let half = || (FULL_RATE / 2).to_le_bytes().to_vec();
    let outage = WakeTrigger::OrderExpiring { order: StandingOrderId::parse("half-rate-1").unwrap() };
    let mut foreign_order = half_rate_order(SimTimeNs(3 * DAY_NS));
    foreign_order.limits.0 = Digest32::of_content(b"other limits");

    // Refused at the door: nothing changes, and the seat may still move.
    let at_the_door: Vec<(SeatId, AgentMove, u16, &str)> = vec![
        (SeatId::parse("nobody-1").unwrap(), abstain(None), 702, "not awake"),
        (scheduler(), abstain(None), 702, "WakeOutstanding"),
        (planner(), decide(scheduler(), now, "set-rate", half(), &[]), 703, "another seat"),
        (planner(), decide(planner(), SimTimeNs(0), "set-rate", half(), &[]), 702, "dated"),
        (planner(), decide(planner(), now, "open-valve", half(), &[]), 902, "no verb open-valve"),
        (planner(), decide(planner(), now, "set-rate", vec![1], &[]), 902, "no verb set-rate"),
        (planner(), decide(planner(), now, "set-rate", half(), &["tank-3-mass:9:0"]), 510, "not delivered"),
        (planner(), AgentMove::Purchase(InfoPurchase(opaque())), 902, "Purchase"),
        (planner(), AgentMove::ModelUpdate(PlannerModelDelta(opaque())), 902, "ModelUpdate"),
        (
            planner(),
            AgentMove::Handoff(TypedHandoff {
                id: handoff.clone(),
                kind: HandoffKind::PlanHandoff,
                from: planner(),
                to: HandoffTarget::Seat(scheduler()),
                passports: Vec::new(),
                deadline: END,
                obligation: ObligationId::parse("obligation-1").unwrap(),
                body: HandoffBody(opaque()),
            }),
            902,
            "Handoff",
        ),
        (
            planner(),
            AgentMove::HandoffReply(HandoffResponse {
                handoff,
                status: HandoffReplyKind::Ack,
                verified_passports: Vec::new(),
                note: String::new(),
            }),
            902,
            "HandoffReply",
        ),
        (planner(), abstain(Some(outage)), 902, "cannot wake a seat on OrderExpiring"),
        (planner(), abstain(Some(clock("shift"))), 902, "UnknownClock"),
    ];
    for (seat, mv, code, words) in at_the_door {
        let before = (digest(&runner), runner.balances());
        assert_refused(runner.apply_checked(&seat, mv), code, words);
        assert_eq!((digest(&runner), runner.balances()), before, "{words}");
    }

    // Refused when it runs: the plant is as it was, and the seat has used a move.
    let refused_late: Vec<(SeatId, AgentMove, u16)> = vec![
        (planner(), decide(planner(), now, "set-rate", (9 * FULL_RATE).to_le_bytes().into(), &[]), 702),
        (planner(), AgentMove::Order(StandingOrderOp::Install(foreign_order)), 702),
        (scheduler(), decide(scheduler(), now, "set-rate", half(), &[]), 703),
        (scheduler(), decide(scheduler(), now, "ship", vec![1, 4], &[]), 702),
    ];
    for (seat, mv, code) in refused_late {
        let world = runner.world().unwrap();
        let before = (physical_state(world), world.driver().control().rate, runner.balances());
        assert_refused(runner.apply_checked(&seat, mv), code, "move");
        let world = runner.world().unwrap();
        assert_eq!((physical_state(world), world.driver().control().rate, runner.balances()), before);
        assert_eq!(residual(world), Residual::default());
    }
    // The planner may move twice at one wake, and has. The scheduler sorts later, so the planner's turn is over anyway.
    let third = runner.apply_checked(&planner(), abstain(None));
    assert_eq!(third.unwrap_err().subcase(), Some("move_batch_over_cap"));
    assert!(runner.advance_to_next_wake(&BUDGET).unwrap().seats == [scheduler()], "both have answered; the next is at noon");
}

fn clock(name: &str) -> WakeTrigger {
    WakeTrigger::Clock(forl_clock::ClockName::parse(name).unwrap())
}

#[test]
fn what_the_contract_or_the_world_lacks_refuses_902() {
    let m = Materials::new();
    let mut runner = runner(&m);
    assert_refused(runner.advance_until(END, &BUDGET), 702, "no season is open");
    assert!(runner.snapshot().bytes.is_empty());
    let unknown = SeasonId::parse("synthetic-month/W2.Planning.1").unwrap();
    assert_refused(runner.open(&unknown, BranchId(0)), 902, "no season");
    runner.open(&season::season(), BranchId(0)).unwrap();
    let period = PeriodId::parse("2026-01").unwrap();
    let key = CloseKey(Digest32::of_content(b"close-1"));
    assert_refused(runner.close_period(&period, &key), 902, "no prices");

    // `restore` cannot fail, so every later call does until the season is opened or restored again.
    let good = runner.snapshot();
    let before = digest(&runner);
    runner.restore(&Snapshot { bytes: vec![7; 32] });
    assert_refused(runner.advance_until(END, &BUDGET), 902, "restore failed");
    assert_refused(runner.advance_to_next_wake(&BUDGET), 902, "restore failed");
    assert_refused(runner.apply_checked(&planner(), abstain(None)), 902, "restore failed");
    runner.restore(&good);
    assert_eq!(digest(&runner), before);
    assert_eq!(runner.advance_to_next_wake(&BUDGET).unwrap().seats, [planner(), scheduler()]);
}

#[test]
fn time_waits_for_every_answer() {
    let m = Materials::new();
    let mut runner = opened(&m);
    assert_eq!(runner.advance_to_next_wake(&BUDGET).unwrap().seats, [planner(), scheduler()]);
    runner.apply_checked(&planner(), abstain(Some(clock("hour")))).unwrap();
    assert_refused(runner.advance_until(SimTimeNs(HOUR_NS), &BUDGET), 702, "scheduler-1 is awake");
    assert_eq!(runner.advance_to_next_wake(&BUDGET).unwrap().seats, [scheduler()], "the one that owes an answer");
    runner.apply_checked(&scheduler(), abstain(None)).unwrap();
    // The planner asked for the next hour.
    let wakes = runner.advance_to_next_wake(&BUDGET).unwrap();
    assert_eq!((wakes.t, wakes.seats), (SimTimeNs(HOUR_NS), vec![planner()]));
    // Running past a wake stops at it.
    runner.apply_checked(&planner(), abstain(None)).unwrap();
    assert_refused(runner.advance_until(END, &BUDGET), 702, "awake");
    assert_eq!(runner.world().unwrap().now(), SimTimeNs(12 * HOUR_NS));
    assert_refused(runner.advance_until(SimTimeNs(0), &BUDGET), 702, "has passed");
    assert_refused(runner.advance_until(SimTimeNs(END.0 + 1), &BUDGET), 702, "the season ends");
}

#[test]
fn a_spent_budget_keeps_what_was_settled() {
    let m = Materials::new();
    let calls = until(1);
    let mut whole = opened(&m);
    play(&mut whole, &calls);
    let mut runner = opened(&m);
    let mut stops = 0;
    for call in &calls {
        let Call::Until(at) = call else {
            play(&mut runner, std::slice::from_ref(call));
            continue;
        };
        // Grow the budget until the step fits.
        for units in 0.. {
            let budget = WorkBudget { units: WorkUnits(units) };
            let from = runner.world().unwrap().now();
            match runner.advance_until(*at, &budget) {
                Ok(step) => {
                    assert!(step.work.0 <= units);
                    break;
                }
                Err(refusal) => {
                    assert_eq!((refusal.code().value(), refusal.raised_by()), (903, "forl-flowsheet"));
                    let world = runner.world().unwrap();
                    assert!(from <= world.now() && world.now() <= *at);
                    assert_eq!(residual(world), Residual::default());
                    stops += 1;
                }
            }
        }
    }
    assert!(stops > 24, "every hour stops at least once");
    assert_eq!(digest(&runner), digest(&whole));
}

#[test]
fn a_branch_leaves_the_season_alone() {
    let m = Materials::new();
    let mut runner = opened(&m);
    play(&mut runner, &until(2));
    let root = digest(&runner);
    runner.open(&season::season(), BranchId(1)).unwrap();
    assert_eq!(digest(&runner), root, "a branch starts as a copy");
    runner.advance_until(SimTimeNs(2 * DAY_NS + HOUR_NS), &BUDGET).unwrap();
    let branch = digest(&runner);
    let saved = runner.snapshot();
    runner.open(&season::season(), BranchId(0)).unwrap();
    assert_eq!(digest(&runner), root);
    runner.restore(&saved);
    assert_eq!(digest(&runner), branch, "a snapshot knows its branch");
}

#[test]
fn a_standing_order_runs_ends_and_wakes_its_owner() {
    let m = Materials::new();
    let mut runner = opened(&m);
    runner.advance_to_next_wake(&BUDGET).unwrap();
    let ends = SimTimeNs(DAY_NS + 7 * HOUR_NS);
    let mut silent = half_rate_order(ends);
    silent.escalate_when.clear();
    let refused = runner.apply_checked(&planner(), AgentMove::Order(StandingOrderOp::Install(silent)));
    assert_refused(refused, 711, "planner-1 move 0");
    let install = AgentMove::Order(StandingOrderOp::Install(half_rate_order(ends)));
    runner.apply_checked(&planner(), install).unwrap();
    runner.apply_checked(&scheduler(), abstain(None)).unwrap();
    let mut woken = Vec::new();
    while runner.world().unwrap().now() < SimTimeNs(2 * DAY_NS) {
        let wakes = runner.advance_to_next_wake(&BUDGET).unwrap();
        for seat in wakes.seats {
            runner.apply_checked(&seat, abstain(None)).unwrap();
            woken.push((seat, wakes.t.0 / HOUR_NS));
        }
        assert_eq!(residual(runner.world().unwrap()), Residual::default());
    }
    // The clocks wake the planner at hours 24 and 48. Every other time it is the order that asks for its owner.
    let extra: Vec<_> = woken.iter().filter(|(seat, hour)| *seat == planner() && hour % 24 != 0).collect();
    assert_eq!(extra, [&(planner(), 19), &(planner(), 31)], "twelve hours before the order ends, and when it ends");
    assert_eq!(runner.world().unwrap().driver().control().rate, FULL_RATE / 2, "its fallback is half the rate");
}

#[test]
fn a_cut_inside_an_hour_moves_only_rounding() {
    let m = Materials::new();
    let play_with = |cuts: &[SimTimeNs]| {
        let mut runner = opened(&m);
        play(&mut runner, &script(cuts, true));
        let world = runner.world().unwrap();
        assert_eq!(residual(world), Residual::default());
        let tanks: Vec<_> = world.state().farm().tanks().values().map(|tank| tank.inventory().clone()).collect();
        (world.state().settled_intervals(), tanks)
    };
    let (hours, whole) = play_with(&[]);
    let (more, cut) = play_with(&instants(4, 40));
    assert_eq!((hours, more), (720, 760));
    // The feed drawn is the same to the last unit. The unit rounds its products in every interval it settles, so 40 more
    // intervals move a few µmol between the products; the balance stays exact.
    assert_eq!(whole[..2], cut[..2], "oil and hydrogen");
    for (whole, cut) in whole[2..].iter().zip(&cut[2..]) {
        assert!(whole.rows().keys().eq(cut.rows().keys()));
        for pair in whole.rows().values().zip(cut.rows().values()) {
            let (MaterialAmount::Attributed { bulk_umol: a, .. }, MaterialAmount::Attributed { bulk_umol: b, .. }) = pair
            else {
                panic!("the products are oil cuts");
            };
            assert!(a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 4 * 40), "{a:?} {b:?}");
        }
    }
}

#[test]
fn an_abstention_names_its_reason() {
    // The world does not read the reason, but the receipt binds it.
    let m = Materials::new();
    let receipt = |reason: &str| {
        let mut runner = opened(&m);
        runner.advance_to_next_wake(&BUDGET).unwrap();
        let reason = AbstainReason::parse(reason).unwrap();
        runner.apply_checked(&planner(), AgentMove::Abstain { reason, wake_on: None }).unwrap()
    };
    assert_eq!(receipt("busy"), receipt("busy"));
    assert_ne!(receipt("busy"), receipt("idle"));
}
