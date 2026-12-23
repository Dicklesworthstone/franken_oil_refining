//! RC-09.2: a made-up month behind the gym contract, driven through `WorldRunner` alone.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_season.rs"]
mod season;

use forl_clock::{ClockDecl, ClockName, ClockSchedule, SimDurationNs};
use forl_flowsheet::network::{MaterialAmount, WorkUnits};
use forl_gym_contract::canon::Opaque;
use forl_gym_contract::observation_types::{Digest32, KnowledgeState, Rational, SeatId, SimTimeNs};
use forl_gym_contract::policy::{IrCost, StandingOrder};
use forl_gym_contract::{
    AbstainReason, AgentMove, BranchId, CloseKey, HandoffBody, HandoffId, HandoffKind, HandoffReplyKind,
    HandoffResponse, HandoffTarget, InfoPurchase, ObligationId, PeriodId, PlannerModelDelta, Refusal, SeasonId,
    Snapshot, StandingOrderId, StandingOrderOp, TypedHandoff, WakeTrigger, WorkBudget, WorldRunner,
};
use forl_world::orders::OrderNoticeKind;
use forl_world::provisional::{Opening, ProvisionalRunner, physical_state};
use season::{
    BUDGET, Call, DAY_NS, END, FULL_RATE, HOUR_NS, SLOW_DOWN_AT_FG, Materials, Plant, Residual, Runner, abstain, card, channel, half_rate_order,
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
    for close in &closes {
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
        (planner(), abstain(Some(clock("shift"))), 902, "planner-1 has no such clock"),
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
fn a_move_that_breaks_down_is_taken_out_again() {
    let m = Materials::new();
    let calls = until(3);
    let mut whole = opened(&m);
    play(&mut whole, &calls);
    let mut runner = opened(&m);
    for call in &calls {
        if let Call::Move(seat, _) = call
            && *seat == planner()
        {
            let now = runner.world().unwrap().now();
            let before = (digest(&runner), runner.balances());
            let jam = AgentMove::Decide(card(planner(), now, "jam", Vec::new(), &[]));
            assert_refused(runner.apply_checked(&planner(), jam), 902, "the season stopped");
            assert_eq!((digest(&runner), runner.balances()), before);
        }
        play(&mut runner, std::slice::from_ref(call));
    }
    assert_eq!(digest(&runner), digest(&whole), "nothing of it is left, and the seat keeps its moves");
}

#[test]
fn every_admitted_move_is_kept_whole() {
    let m = Materials::new();
    let mut runner = opened(&m);
    let calls = until(3);
    play(&mut runner, &calls);
    let sent = calls.iter().filter_map(|call| match call {
        Call::Move(seat, mv) => Some((seat, mv)),
        _ => None,
    });
    let host = runner.world().unwrap().driver();
    assert!(host.moves().iter().map(|kept| (&kept.seat, &kept.mv)).eq(sent), "with every field of every card");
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

    // `restore` cannot report a failure, so every later call does until the season is opened or restored again. The two that
    // cannot refuse answer as if no season were open, not from the world of before.
    let nothing = season::runner(&m).balances();
    let good = runner.snapshot();
    let (before, balances) = (digest(&runner), runner.balances());
    runner.restore(&Snapshot { bytes: vec![7; 32] });
    assert!(runner.snapshot().bytes.is_empty());
    assert_eq!(runner.balances(), nothing);
    assert_ne!(balances, nothing);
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
    let (mut woken, mut told) = (Vec::new(), Vec::new());
    while runner.world().unwrap().now() < SimTimeNs(2 * DAY_NS) {
        let wakes = runner.advance_to_next_wake(&BUDGET).unwrap();
        for seat in wakes.seats {
            let hour = wakes.t.0 / HOUR_NS;
            told.extend(runner.world().unwrap().driver().notices(&seat).iter().map(|notice| (hour, notice.kind())));
            runner.apply_checked(&seat, abstain(None)).unwrap();
            assert!(runner.world().unwrap().driver().notices(&seat).is_empty(), "an answer acknowledges them");
            woken.push((seat, hour));
        }
        assert_eq!(residual(runner.world().unwrap()), Residual::default());
    }
    // The clocks wake the planner at hours 24 and 48. Every other time it is the order that asks for its owner.
    let extra: Vec<_> = woken.iter().filter(|(seat, hour)| *seat == planner() && hour % 24 != 0).collect();
    assert_eq!(extra, [&(planner(), 19), &(planner(), 31)], "twelve hours before the order ends, and when it ends");
    let hours = |kind| told.iter().filter(|(_, told)| *told == kind).map(|(hour, _)| *hour).collect::<Vec<_>>();
    assert_eq!((hours(OrderNoticeKind::Expiring), hours(OrderNoticeKind::Expired)), (vec![19], vec![31]), "{told:?}");
    assert_eq!(runner.world().unwrap().driver().control().rate, FULL_RATE / 4, "its fallback is a quarter of the rate");
}

#[test]
fn an_order_runs_its_rule_at_every_tick() {
    let m = Materials::new();
    let mut runner = opened(&m);
    runner.advance_to_next_wake(&BUDGET).unwrap();
    let install = AgentMove::Order(StandingOrderOp::Install(half_rate_order(SimTimeNs(10 * DAY_NS))));
    runner.apply_checked(&planner(), install).unwrap();
    runner.apply_checked(&planner(), abstain(Some(clock("hour")))).unwrap();
    runner.apply_checked(&scheduler(), abstain(None)).unwrap();
    assert_eq!(runner.world().unwrap().driver().control().rate, FULL_RATE, "installing it changes nothing yet");
    let mut rates = Vec::new();
    for hour in 1..=48 {
        let wakes = runner.advance_to_next_wake(&BUDGET).unwrap();
        assert_eq!(wakes.t, SimTimeNs(hour * HOUR_NS));
        let world = runner.world().unwrap();
        // What the owner sees at this instant is what the rule saw just before.
        let seen = world.observe_as_of(&planner(), wakes.t).unwrap();
        let level = seen.channels().iter().find(|(name, _)| name.as_str() == channel(3).as_str()).map(|(_, value)| &value.state);
        let enough = match level {
            Some(KnowledgeState::Known { value, .. }) => {
                assert_eq!(value.den().get(), 1, "a gauge reads whole femtograms");
                value.num() >= SLOW_DOWN_AT_FG
            }
            _ => false,
        };
        let rate = world.driver().control().rate;
        assert_eq!(rate, if enough { FULL_RATE / 2 } else { FULL_RATE / 4 }, "hour {hour}: {level:?}");
        let fell_back = OrderNoticeKind::FallbackFired { infeasible: false };
        let told = world.driver().notices(&planner()).iter().any(|notice| notice.kind() == fell_back);
        assert_eq!(told, !enough, "its owner hears of every fallback");
        assert_eq!(residual(world), Residual::default());
        rates.push(rate);
        for seat in wakes.seats {
            let next = (seat == planner()).then(|| clock("hour"));
            runner.apply_checked(&seat, abstain(next)).unwrap();
        }
    }
    assert!(rates.contains(&(FULL_RATE / 4)) && rates.contains(&(FULL_RATE / 2)), "both the rule and its fallback ran");
}

/// The contract allows 64 rules. Here only the last of them applies, and it must be the one that runs.
#[test]
fn an_order_of_any_length_runs_as_written() {
    let m = Materials::new();
    for never in [0, 20, 21, 63] {
        let mut runner = opened(&m);
        runner.advance_to_next_wake(&BUDGET).unwrap();
        let mut order = half_rate_order(SimTimeNs(10 * DAY_NS));
        let mut applies = order.rule.rules.pop().unwrap();
        let mut full = applies.clone();
        applies.guard.comparisons[0].rhs = Rational::from_int(0);
        full.guard.comparisons[0].rhs = Rational::from_int(1900 * SLOW_DOWN_AT_FG / 250);
        order.rule.rules = vec![full; never];
        order.rule.rules.push(applies);
        order.cost_bound = order.rule.cost();
        let too_cheap = IrCost(order.cost_bound.0 - 1);
        let install = |order| AgentMove::Order(StandingOrderOp::Install(order));
        let refused = runner.apply_checked(&planner(), install(StandingOrder { cost_bound: too_cheap, ..order.clone() }));
        assert!(refused.is_err(), "{never}: an order that costs more than it says is not admitted");
        runner.apply_checked(&planner(), install(order)).unwrap();
        runner.apply_checked(&scheduler(), abstain(None)).unwrap();
        runner.advance_until(SimTimeNs(HOUR_NS), &BUDGET).unwrap();
        assert_eq!(runner.world().unwrap().driver().control().rate, FULL_RATE / 2, "{never} rules before the one that applies");
    }
}

/// Every five minutes for 15 days: 4,320 ticks. No count that the host keeps may stop the season.
#[test]
fn a_fast_scope_clock_reaches_the_end() {
    let (m, end) = (Materials::new(), SimTimeNs(15 * DAY_NS));
    let mut runner = ProvisionalRunner::new(|id: &SeasonId| {
        let mut opening = opening(&m, id)?;
        opening.end = end;
        opening.events.retain(|event| event.key().t <= end);
        opening.closes.truncate(15);
        let name = ClockName::parse("five-minutes").unwrap();
        opening.scopes[0].clock =
            ClockSchedule::fixed(ClockDecl::fixed(name, HOUR_NS / 12, SimDurationNs(0)).unwrap()).unwrap();
        Some(opening)
    });
    runner.open(&season::season(), BranchId(0)).unwrap();
    runner.advance_to_next_wake(&BUDGET).unwrap();
    runner.apply_checked(&planner(), AgentMove::Order(StandingOrderOp::Install(half_rate_order(end)))).unwrap();
    runner.apply_checked(&scheduler(), abstain(None)).unwrap();
    loop {
        let wakes = runner.advance_to_next_wake(&BUDGET).unwrap();
        if wakes.seats.is_empty() {
            assert_eq!(wakes.t, end);
            break;
        }
        for seat in wakes.seats {
            runner.apply_checked(&seat, abstain(None)).unwrap();
        }
    }
    assert_eq!(residual(runner.world().unwrap()), Residual::default());
}

/// The order ends at hour 5 and wakes its owner, who has no other reason to be awake.
#[test]
fn a_wake_for_a_notice_takes_only_an_abstention() {
    let m = Materials::new();
    let mut runner = opened(&m);
    runner.advance_to_next_wake(&BUDGET).unwrap();
    let ends = SimTimeNs(5 * HOUR_NS);
    let install = |id: &str, expires| {
        let mut order = half_rate_order(expires);
        order.id = StandingOrderId::parse(id).unwrap();
        order.escalate_when = vec![WakeTrigger::OrderExpiring { order: order.id.clone() }];
        AgentMove::Order(StandingOrderOp::Install(order))
    };
    runner.apply_checked(&planner(), install("short-1", ends)).unwrap();
    runner.apply_checked(&scheduler(), abstain(None)).unwrap();
    let wakes = runner.advance_to_next_wake(&BUDGET).unwrap();
    assert_eq!((wakes.t, wakes.seats), (ends, vec![planner()]));
    let kinds = runner.world().unwrap().driver().notices(&planner()).iter().map(|notice| notice.kind());
    assert!(kinds.collect::<Vec<_>>().contains(&OrderNoticeKind::Expiring), "the warning was due before the order began");
    assert_refused(runner.apply_checked(&planner(), install("next-1", SimTimeNs(20 * HOUR_NS))), 702, "");
    runner.apply_checked(&planner(), abstain(Some(clock("hour")))).unwrap();
    assert_eq!(runner.advance_to_next_wake(&BUDGET).unwrap().t, SimTimeNs(6 * HOUR_NS));
    runner.apply_checked(&planner(), install("next-2", SimTimeNs(20 * HOUR_NS))).unwrap();
}

#[test]
fn a_seat_without_wakes_is_told_while_it_can_be() {
    let m = Materials::new();
    let with_wakes = |planner_wakes, scheduler_wakes| {
        let m = &m;
        let mut runner = ProvisionalRunner::new(move |id: &SeasonId| {
            let mut opening = opening(m, id)?;
            opening.seats[0].wakes_per_season = planner_wakes;
            opening.seats[1].wakes_per_season = scheduler_wakes;
            Some(opening)
        });
        runner.open(&season::season(), BranchId(0)).unwrap();
        runner
    };
    // The planner is on its last wake, so no clock can wake it again.
    let mut runner = with_wakes(1, 100);
    runner.advance_to_next_wake(&BUDGET).unwrap();
    let before = digest(&runner);
    assert_refused(runner.apply_checked(&planner(), abstain(Some(clock("hour")))), 710, "used up its wakes");
    assert_eq!(digest(&runner), before);
    runner.apply_checked(&planner(), abstain(None)).unwrap();
    runner.apply_checked(&scheduler(), abstain(None)).unwrap();
    while runner.world().unwrap().now() < SimTimeNs(3 * DAY_NS) {
        let wakes = runner.advance_to_next_wake(&BUDGET).unwrap();
        assert_eq!(wakes.seats, [scheduler()]);
        runner.apply_checked(&scheduler(), abstain(None)).unwrap();
    }
    assert_eq!(runner.world().unwrap().driver().missed_wakes(), [(planner(), SimTimeNs(DAY_NS))], "its daily clock, once");
    // Nobody can wake: the first set is empty, and only because the season is over.
    let mut runner = with_wakes(0, 0);
    let wakes = runner.advance_to_next_wake(&WorkBudget { units: WorkUnits(100_000_000) }).unwrap();
    assert_eq!((wakes.t, wakes.seats), (END, Vec::new()));
}

#[test]
fn a_clock_past_the_end_is_refused() {
    let m = Materials::new();
    let mut runner = ProvisionalRunner::new(|id: &SeasonId| {
        let mut opening = opening(&m, id)?;
        opening.end = SimTimeNs(DAY_NS);
        opening.events.retain(|event| event.key().t <= opening.end);
        opening.closes.truncate(1);
        Some(opening)
    });
    runner.open(&season::season(), BranchId(0)).unwrap();
    for awake in [2, 1, 2] {
        let seats = runner.advance_to_next_wake(&BUDGET).unwrap().seats;
        assert_eq!(seats.len(), awake);
        for seat in seats {
            if runner.world().unwrap().now() == SimTimeNs(DAY_NS) && seat == planner() {
                assert_refused(runner.apply_checked(&seat, abstain(Some(clock("hour")))), 702, "before the season ends");
            }
            runner.apply_checked(&seat, abstain(None)).unwrap();
        }
    }
    assert_eq!(runner.world().unwrap().now(), SimTimeNs(DAY_NS));
    assert!(runner.advance_to_next_wake(&BUDGET).unwrap().seats.is_empty(), "the season is over");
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
    // Every interval rounds what it draws and what it makes to whole units. 40 more intervals move at most one unit each in
    // the feed tanks and four in the products; the balance stays exact.
    for (tank, (whole, cut)) in whole.iter().zip(&cut).enumerate() {
        assert!(whole.rows().keys().eq(cut.rows().keys()));
        let mut most = 0;
        for pair in whole.rows().values().zip(cut.rows().values()) {
            most = match pair {
                (MaterialAmount::Attributed { bulk_umol: a, .. }, MaterialAmount::Attributed { bulk_umol: b, .. }) => {
                    a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).fold(most, u64::max)
                }
                (MaterialAmount::Species { umol: a, .. }, MaterialAmount::Species { umol: b, .. }) => most.max(a.abs_diff(*b)),
                _ => panic!("the same component in two forms"),
            };
        }
        println!("tank {}: at most {most} umol of an element or gas", tank + 1);
        assert!(most <= if tank < 2 { 40 } else { 4 * 40 }, "tank {}: {most} umol", tank + 1);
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
