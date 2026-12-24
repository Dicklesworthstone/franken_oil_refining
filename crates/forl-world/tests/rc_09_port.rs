//! RC-09.3: a seat learns what it was told, and nothing else.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_twins.rs"]
mod twins;

use forl_gym_contract::observation_types::{SeatId, SimTimeNs};
use forl_gym_contract::{ActorPort, AgentMove, BranchId, StandingOrderOp, WakeTrigger, WorldRunner};
use forl_world::provisional::{SeatPort, Verdict, WakeMessage, observation_token, physical_state};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use twins::season::{
    BUDGET, DAY_NS, END, FULL_RATE, Gauges, HOUR_NS, Leak, Materials, Residual, Runner, Secret, abstain, card, channel,
    half_rate_order, mass, moves, perform, planner, residual, runner, scheduler, script, season,
};
use twins::{ACTORS, ARRANGEMENTS, Actor, Arrangement, FIELDS, Kind, Line, Usual, compare, draw, hidden_fields, month};

fn opened(m: &Materials) -> Runner<'_> {
    let mut runner = runner(m);
    runner.open(&season(), BranchId(0)).unwrap();
    runner
}

/// Nobody asks for anything until a wake that fits, whose ports are returned unanswered.
fn ports_when(runner: &mut Runner<'_>, fits: impl Fn(&SeatPort) -> bool) -> Vec<SeatPort> {
    let mut last = SimTimeNs(-1);
    loop {
        let wakes = runner.advance_to_next_wake(&BUDGET).unwrap();
        let ports = runner.ports().unwrap();
        assert_eq!(ports.iter().map(|port| port.message().wake.seat().clone()).collect::<Vec<_>>(), wakes.seats);
        if ports.iter().any(&fits) {
            return ports;
        }
        assert!(wakes.t > last, "a round that was answered is over");
        last = wakes.t;
        runner.answer(ports).unwrap();
    }
}

fn ports_of_day(runner: &mut Runner<'_>, day: i64) -> Vec<SeatPort> {
    ports_when(runner, |port| port.message().wake.at() == SimTimeNs(day * DAY_NS))
}

fn next_message(runner: &mut Runner<'_>, seat: &SeatId) -> WakeMessage {
    let ports = ports_when(runner, |port| port.message().wake.seat() == seat);
    ports.iter().find(|port| port.message().wake.seat() == seat).unwrap().message().clone()
}

fn ship(seat: SeatId, at: SimTimeNs, tank: u8, cites: &[&str]) -> AgentMove {
    AgentMove::Decide(card(seat, at, "ship", vec![tank, 1], cites))
}

/// A port is a value of its own: it cannot borrow from the world, and it can be sent to another thread or process.
#[test]
fn a_port_borrows_nothing() {
    fn owned<T: 'static + Send + Sync + Clone>() {}
    owned::<SeatPort>();
}

#[test]
fn lookahead_510() {
    let m = Materials::new();
    let mut runner = opened(&m);
    let mut ports = ports_of_day(&mut runner, 2);
    let before = runner.world().unwrap().digest();
    let (seat, at) = (scheduler(), SimTimeNs(2 * DAY_NS));
    let port = ports.iter_mut().find(|port| *port.message().wake.seat() == seat).unwrap();
    // The gauges are read every six hours: sample 8 is of now and sample 9 is still to come. The scheduler may never read tank 1.
    let reading = |tank, sample| format!("{}:{sample}:0", channel(tank).as_str());
    let (now, next, foreign) = (reading(3, 8), reading(3, 9), reading(1, 8));
    for cite in [&next, &foreign] {
        let refusal = port.apply_checked(&seat, ship(seat.clone(), at, 3, &[&now, cite])).unwrap_err();
        assert_eq!((refusal.code().value(), refusal.subcase()), (510, Some("observation")));
        assert_eq!(refusal.what(), format!("{cite} was not delivered with this wake"));
    }
    let refusal = port.observe(&seat, SimTimeNs(at.0 + 1)).unwrap_err();
    assert_eq!((refusal.code().value(), refusal.subcase()), (510, Some("observation")));
    assert_eq!(port.observe(&planner(), at).unwrap_err().code().value(), 703);
    assert_eq!(port.observe(&seat, SimTimeNs(at.0 - 1)).unwrap_err().code().value(), 702);
    assert_eq!(port.observe(&seat, at).unwrap(), port.message().observations.channels());
    assert!(port.moves().is_empty(), "a refused move leaves no trace");
    port.apply_checked(&seat, ship(seat.clone(), at, 3, &[&now])).unwrap();
    assert_eq!(runner.world().unwrap().digest(), before, "the world has not heard of any of this yet");
    runner.answer(ports).unwrap();

    let told = next_message(&mut runner, &seat);
    assert!(matches!(told.answers[..], [ref answer] if matches!(answer.verdict, Verdict::Applied(_))));
    // Half a day later sample 9 is old news, and sample 10 can be cited.
    let tokens: Vec<_> = told.observations.citations().iter().map(observation_token).collect();
    assert!(tokens.contains(&format!("{}:10:0", channel(3).as_str())), "{tokens:?}");
    assert!(!tokens.iter().any(|token| token.starts_with(channel(1).as_str())), "{tokens:?}");
}

#[test]
fn same_tick_conflict() {
    let m = Materials::new();
    let at = SimTimeNs(DAY_NS);
    // Returns what the scheduler heard at once, what it heard at its next wake, and what tank 4 held then.
    let day = |rival: bool, reversed: bool| {
        let mut runner = opened(&m);
        let mut ports = ports_of_day(&mut runner, 1);
        assert_eq!(ports.len(), 2, "both seats wake at midnight");
        if reversed {
            ports.reverse();
        }
        let held = mass(runner.world().unwrap().state(), 4);
        let mut heard = None;
        for port in &mut ports {
            let seat = port.message().wake.seat().clone();
            if seat == scheduler() {
                heard = Some(format!("{:?}", port.apply_checked(&seat, ship(seat.clone(), at, 4, &[]))));
            } else {
                let mv = if rival { ship(seat.clone(), at, 4, &[]) } else { abstain(None) };
                port.apply_checked(&seat, mv).unwrap();
            }
        }
        let winner = ports.iter().map(|port| port.message().wake.clone()).find(|wake| *wake.seat() == planner()).unwrap();
        runner.answer(ports).unwrap();
        // To the micromole of oil, which weighs 350 billion femtograms.
        let left = mass(runner.world().unwrap().state(), 4);
        assert!(left.abs_diff(held - held / 4) < 350_000_000_000, "one of them takes a quarter, not both: {held} to {left}");
        (heard.unwrap(), next_message(&mut runner, &scheduler()), winner)
    };
    let (heard, mut told, winner) = day(true, false);
    let (heard_alone, mut told_alone, _) = day(false, false);
    assert!(heard.starts_with("Ok"), "{heard}");
    assert_eq!(heard, heard_alone, "on arrival the scheduler cannot tell that it has a rival");
    let [answer] = &told.answers[..] else { panic!("one move, one answer: {:?}", told.answers) };
    let Verdict::LostTo(identity) = &answer.verdict else { panic!("{answer:?}") };
    assert_eq!((&identity.seat, identity.index, answer.index, answer.at), (winner.seat(), 0, 0, at));
    assert!(matches!(told_alone.answers[0].verdict, Verdict::Applied(_)));
    // The answer is all that the scheduler learns: without it, both messages are the same.
    told.answers.clear();
    told_alone.answers.clear();
    assert_eq!(format!("{told:?}"), format!("{told_alone:?}"));
    assert_eq!(day(true, true).1.answers, day(true, false).1.answers, "whoever answers first");
}

/// The rounds hold together: a port that is missing, foreign or used twice is refused before anything runs, and a seat that says
/// nothing abstains.
#[test]
fn a_round_needs_every_port_once() {
    let m = Materials::new();
    let mut runner = opened(&m);
    let ports = ports_of_day(&mut runner, 1);
    let before = runner.world().unwrap().digest();
    let refused = |runner: &mut Runner<'_>, ports: Vec<SeatPort>| {
        let refusal = runner.answer(ports).unwrap_err();
        assert_eq!(refusal.code().value(), 702, "{refusal}");
        assert_eq!(runner.world().unwrap().digest(), before);
    };
    refused(&mut runner, vec![]);
    refused(&mut runner, vec![ports[0].clone()]);
    refused(&mut runner, vec![ports[0].clone(), ports[0].clone()]);
    refused(&mut runner, vec![ports[0].clone(), ports[1].clone(), ports[1].clone()]);
    let old = ports.clone();
    runner.answer(ports).unwrap();
    assert!(runner.ports().unwrap().is_empty(), "both have answered");
    runner.answer(vec![]).unwrap();
    assert_eq!(runner.answer(old).unwrap_err().code().value(), 702);
    let mut ports = ports_of_day(&mut runner, 2);
    let next = ports[0].message().clone();
    assert!(next.answers.is_empty(), "nothing was asked");
    // The planner may ask twice at a wake. The port itself turns the third away.
    for _ in 0..next.max_moves {
        ports[0].apply_checked(&planner(), abstain(None)).unwrap();
    }
    let third = ports[0].apply_checked(&planner(), abstain(None)).unwrap_err();
    assert_eq!((next.max_moves, third.subcase(), ports[0].moves().len()), (2, Some("move_batch_over_cap"), 2));
    let moves = runner.world().unwrap().driver().moves();
    assert!(moves.iter().all(|sent| matches!(sent.mv, AgentMove::Abstain { .. })) && !moves.is_empty());
}

/// Ports and answers are part of the season, so a snapshot brings them back.
#[test]
fn a_snapshot_keeps_the_answers() {
    let m = Materials::new();
    let mut runner = opened(&m);
    let mut ports = ports_of_day(&mut runner, 3);
    let seat = planner();
    let too_fast = AgentMove::Decide(card(seat.clone(), SimTimeNs(3 * DAY_NS), "set-rate", (9 * FULL_RATE).to_le_bytes().into(), &[]));
    ports[0].apply_checked(&seat, too_fast).unwrap();
    let empty = runner.world().unwrap().digest();
    runner.answer(ports).unwrap();
    let (saved, then) = (runner.snapshot(), runner.world().unwrap().digest());
    assert_ne!(then, empty);
    let told = next_message(&mut runner, &seat);
    assert!(matches!(&told.answers[0].verdict, Verdict::Refused { code: 702, reason, .. } if reason.contains("200000 umol")));
    runner.restore(&saved);
    assert_eq!(runner.world().unwrap().digest(), then);
    assert_eq!(next_message(&mut runner, &seat), told);
}

/// Ten twins of each arrangement for each actor. `scripts/e2e/rc_09_port.sh` plays 300.
#[test]
fn twin_worlds_same_bytes() {
    let m = Materials::new();
    for arrangement in ARRANGEMENTS {
        for actor in ACTORS {
            let report = compare(&m, Usual::new(&m, arrangement, actor, None).unwrap(), 10, 4).unwrap();
            assert_eq!(report.different, [], "{arrangement:?} {actor:?}");
            assert_eq!(report.unbalanced, [0_u64; 0], "{arrangement:?} {actor:?}");
            assert_eq!(report.usual.month.residual, Default::default());
            let redrawn: BTreeSet<String> =
                report.redrawn.iter().filter(|(_, twins)| **twins > 0).map(|(field, _)| field.to_string()).collect();
            match arrangement {
                Arrangement::Ungauged => assert!(redrawn.contains("TankParts.mass_fg") && redrawn.len() > 5, "{redrawn:?}"),
                _ => {
                    let mut expected = hidden_fields();
                    // An idle pair ships nothing in any world, gives no orders, and its abstentions change nothing.
                    if actor == Actor::Idle {
                        let same = ["Control.loaded", "Control.shipped", "DecisionCoordinator.history", "NativeOrderRuntime.history"];
                        assert!(same.iter().all(|same| expected.remove(*same)));
                    }
                    assert_eq!(redrawn, expected, "every hidden field is drawn again: {arrangement:?} {actor:?}");
                }
            }
        }
    }
}

/// Every field of every state type is in the harness's list, by the types' own source. A new one fails here until someone says
/// whether a seat may know it.
#[test]
fn every_state_field_is_listed() {
    let sources = [
        ("OperationalSimulation", include_str!("../src/scheduling.rs")),
        ("OperationalState", include_str!("../src/settlement.rs")),
        ("Host", include_str!("../src/provisional/host.rs")),
        ("NativeCommandRuntime", include_str!("../src/commands.rs")),
        ("DecisionCoordinator", include_str!("../src/decisions.rs")),
        ("NativeOrderRuntime", include_str!("../src/orders.rs")),
        ("NativeWakeRuntime", include_str!("../src/wakes.rs")),
        ("TankFarm", include_str!("../../forl-tankage/src/farm.rs")),
        ("FarmStock", include_str!("../../forl-tankage/src/model.rs")),
        ("Tank", include_str!("../../forl-tankage/src/model.rs")),
        ("TankParts", include_str!("../../forl-tankage/src/model.rs")),
        ("TankContents", include_str!("../../forl-tankage/src/model.rs")),
        ("FlowsheetSequence", include_str!("../../forl-flowsheet/src/sequence.rs")),
        ("ObservationTimeline", include_str!("../../forl-observe/src/timeline.rs")),
        ("Plant", include_str!("../examples/provisional_season.rs")),
        ("Control", include_str!("../examples/provisional_season.rs")),
        ("StandingPlant", include_str!("../examples/plant_dispatch.rs")),
        ("Controls", include_str!("../examples/plant_dispatch.rs")),
    ];
    let listed: BTreeMap<&str, Vec<&str>> =
        FIELDS.iter().map(|(owner, fields)| (*owner, fields.iter().map(|(field, _)| *field).collect())).collect();
    assert_eq!(listed.keys().copied().collect::<BTreeSet<_>>(), sources.iter().map(|(owner, _)| *owner).collect());
    for (owner, source) in sources {
        assert_eq!(listed[owner], fields_of(owner, source), "the fields of {owner}");
    }
    for (owner, fields) in FIELDS {
        for (field, kind) in *fields {
            if let Kind::Inner(inner) = kind {
                assert!(listed.contains_key(inner), "{owner}.{field} points to {inner}");
            }
        }
    }
    assert!(!hidden_fields().is_empty());
    // The reader itself: comments, attributes, visibility and bounds do not confuse it.
    let sample = "pub struct Other { x: u8 }\npub struct Tank<'a, P: Of<'a>> {\n    /// a: note\n    a: u8,\n    pub(crate) b: Map<K, V>,\n    #[x]\n    pub c_d: P,\n}\n";
    assert_eq!(fields_of("Tank", sample), ["a", "b", "c_d"]);
}

fn fields_of<'s>(owner: &str, source: &'s str) -> Vec<&'s str> {
    let named = |line: &&str| {
        let open = line.strip_prefix("pub struct ").or(line.strip_prefix("pub(crate) struct "));
        let rest = open.and_then(|rest| rest.strip_prefix(owner));
        rest.is_some_and(|rest| rest.starts_with([' ', '<']) && rest.ends_with('{'))
    };
    let mut lines = source.lines().skip_while(|line| !named(line));
    assert!(lines.next().is_some(), "{owner} is declared in this file");
    let body = lines.take_while(|line| *line != "}").map(str::trim);
    let field = |line: &'s str| {
        let line = line.strip_prefix("pub(crate) ").or(line.strip_prefix("pub ")).unwrap_or(line);
        let (name, _) = line.split_once(": ")?;
        name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_').then_some(name)
    };
    body.filter(|line| !line.starts_with("//")).filter_map(field).collect()
}

/// The refusals that the moving seats meet say nothing about a stock. With a fault that makes them do so, the first twin shows
/// it, and halving finds the stock.
#[test]
fn refusal_text_no_leak() {
    let m = Materials::new();
    let clean = Usual::new(&m, Arrangement::GaugesOff, Actor::Moving, None).unwrap();
    let codes: BTreeSet<u16> = clean.month.refusals.iter().map(|refusal| refusal.code).collect();
    assert_eq!(codes, [510, 702, 703, 902].into(), "{:?}", clean.month.refusals);
    // The trusted side has more to say about the move that broke down.
    let jam = clean.month.refusals.iter().find(|refusal| refusal.seat == planner() && refusal.at.0 == 8 * DAY_NS);
    assert_eq!(jam.unwrap().reason, "the world could not run this move");
    let lost = |seat: SeatId| {
        let told = clean.month.lines.iter().filter(|line| line.seat == seat && line.text.contains("LostTo"));
        told.map(|line| line.at.0 / DAY_NS).collect::<Vec<_>>()
    };
    // The scheduler loses tank 4 to the planner. On day 7 the planner's second move for the unit loses to its own first.
    assert_eq!((lost(scheduler()), lost(planner())), (vec![1, 15, 22], vec![8]));

    for arrangement in [Arrangement::GaugesOff, Arrangement::Taped] {
        let leaky = Usual::new(&m, arrangement, Actor::Moving, Some(Leak::RefusalText)).unwrap();
        assert_eq!(found(&m, &leaky), Some(0), "the first twin shows it: {arrangement:?}");
    }
    // Nobody refuses an idle pair anything, and in (b) tank 1 is as usual, so there the same fault stays unseen.
    for (arrangement, actor) in [(Arrangement::GaugesOff, Actor::Idle), (Arrangement::Ungauged, Actor::Moving)] {
        assert_eq!(found(&m, &Usual::new(&m, arrangement, actor, Some(Leak::RefusalText)).unwrap()), None);
    }
}

/// A laboratory result that also carries the true mass shows only where the true mass differs and the gauges read alike.
#[test]
fn a_true_value_beside_a_reading_is_found() {
    let m = Materials::new();
    for (arrangement, expected) in [(Arrangement::GaugesOff, None), (Arrangement::Ungauged, None), (Arrangement::Taped, Some(0))] {
        let leaky = Usual::new(&m, arrangement, Actor::Idle, Some(Leak::LabResult)).unwrap();
        assert_eq!(found(&m, &leaky), expected, "{arrangement:?}");
    }
}

/// The first of three twins whose seats are told something else. Halving must then name a number of tank 1.
fn found(m: &Materials, usual: &Usual) -> Option<u64> {
    for twin in 0..3 {
        let hidden = draw(twin, usual.arrangement);
        let month = usual.twin(m, hidden.clone(), usize::MAX).unwrap();
        if let Some(there) = twins::difference(&usual.month.lines, &month.lines) {
            let (names, months) = usual.narrow(m, &hidden, &there).unwrap();
            assert!(names.len() == 1 && names[0].starts_with("tank-1/"), "{names:?}");
            assert!(months <= 12, "{months} months to halve {} numbers", hidden.len());
            return Some(twin);
        }
    }
    None
}

/// The lines of one seat that differ between two months.
fn changed<'l>(seat: &SeatId, one: &'l [Line], other: &'l [Line]) -> Vec<(&'l Line, &'l Line)> {
    let of = |lines: &'l [Line]| lines.iter().filter(|line| line.seat == *seat).collect::<Vec<_>>();
    let (one, other) = (of(one), of(other));
    assert!(one.len() == other.len() && !one.is_empty());
    one.into_iter().zip(other).filter(|(one, other)| one != other).collect()
}

/// The gauges of tanks 1 and 2 are the planner's alone. When they read a tenth less, the planner sees it and the scheduler does not.
#[test]
fn a_seat_does_not_learn_what_the_other_reads() {
    let m = Materials::new();
    for actor in ACTORS {
        let usual = month(&m, &Secret::usual(), actor, usize::MAX).unwrap();
        let mut tape = usual.truth.clone();
        tape.iter_mut().for_each(|row| row[..2].iter_mut().for_each(|mass| *mass -= *mass / 10));
        let secret = Secret { gauges: Gauges::Taped(Arc::new(tape)), ..Secret::usual() };
        let twin = month(&m, &secret, actor, usize::MAX).unwrap();
        assert!(changed(&planner(), &usual.lines, &twin.lines).len() > 20, "{actor:?}");
        assert_eq!(changed(&scheduler(), &usual.lines, &twin.lines), [], "{actor:?}");
    }
}

/// When the planner makes no moves, the scheduler hears of it three times: where it lost tank 4 to the planner, it now gets it. When
/// the scheduler makes none, the planner hears nothing, because it never lost to the scheduler.
#[test]
fn a_seat_learns_only_that_it_lost_to_the_other() {
    let m = Materials::new();
    let usual = month(&m, &Secret::usual(), Actor::Moving, usize::MAX).unwrap();
    let alone = |actor| {
        let secret = Secret { gauges: Gauges::Taped(Arc::new(usual.truth.clone())), ..Secret::usual() };
        let twin = month(&m, &secret, actor, usize::MAX).unwrap();
        assert_ne!(usual.truth, twin.truth, "the other seat's moves mattered");
        twin
    };
    let twin = alone(Actor::SchedulerMoves);
    let mut days = Vec::new();
    for (lost, won) in changed(&scheduler(), &usual.lines, &twin.lines) {
        // The two texts part at the verdict of the last answer and are the same again after it.
        let at = lost.text.bytes().zip(won.text.bytes()).position(|(a, b)| a != b).unwrap();
        let after = |line: &Line, verdict: &str| {
            let rest = line.text[at..].strip_prefix(verdict).unwrap_or_else(|| panic!("{verdict}: {line:?}"));
            rest[rest.find("max_moves").expect("the answers come before the cap")..].to_owned()
        };
        assert!(lost.text[..at].ends_with("verdict: "));
        assert_eq!(after(lost, "LostTo("), after(won, "Applied("));
        days.push(lost.at.0 / DAY_NS);
    }
    assert_eq!(days, [1, 15, 22]);
    let twin = alone(Actor::PlannerMoves);
    assert_eq!(changed(&planner(), &usual.lines, &twin.lines), []);
}

/// A wake that brings only a notice takes no other move. The answer says so, and does not blame the plant's rules for it.
#[test]
fn a_refusal_that_is_not_the_plants_says_so() {
    let m = Materials::new();
    // `spent`: the planner first uses up all of its wakes on its hourly clock.
    for (spent, expected) in [(false, 702), (true, 710)] {
        let mut runner = opened(&m);
        let mut order = half_rate_order(SimTimeNs(24 * DAY_NS));
        // Its owner does not ask to be woken when it runs out. The notice comes all the same.
        order.escalate_when = vec![WakeTrigger::OrderFallbackFired { order: order.id.clone(), infeasible: true }];
        let mut install = Some(AgentMove::Order(StandingOrderOp::Install(order)));
        loop {
            let mut ports = ports_when(&mut runner, |port| *port.message().wake.seat() == planner());
            let port = ports.iter_mut().find(|port| *port.message().wake.seat() == planner()).unwrap();
            let (at, access) = (port.message().wake.at(), port.message().access.clone());
            let answers = &port.message().answers;
            assert!(answers.iter().all(|answer| matches!(answer.verdict, Verdict::Applied(_))), "{at:?} {answers:?}");
            if !access.economic_allowed() {
                assert_eq!((at.0, access.budget_exhausted()), (24 * DAY_NS - 12 * HOUR_NS, spent));
                let rate = card(planner(), at, "set-rate", FULL_RATE.to_le_bytes().into(), &[]);
                port.apply_checked(&planner(), AgentMove::Decide(rate)).unwrap();
                runner.answer(ports).unwrap();
                break;
            }
            let hour = || WakeTrigger::Clock(forl_clock::ClockName::parse("hour").unwrap());
            let next = (spent && port.message().wakes_left > 0).then(hour);
            for mv in install.take().into_iter().chain([abstain(next)]) {
                port.apply_checked(&planner(), mv).unwrap();
            }
            runner.answer(ports).unwrap();
        }
        let told = next_message(&mut runner, &planner());
        let [answer] = &told.answers[..] else { panic!("{:?}", told.answers) };
        let Verdict::Refused { code, reason, .. } = &answer.verdict else { panic!("{answer:?}") };
        assert_eq!((*code, reason.as_str()), (expected, "this wake brings a notice and takes only an abstention"));
    }
}

#[test]
fn a_notice_reaches_the_seat_through_its_port() {
    let m = Materials::new();
    let usual = Usual::new(&m, Arrangement::Taped, Actor::Moving, None).unwrap();
    let called = SimTimeNs(24 * DAY_NS - 12 * HOUR_NS);
    let line = usual.month.lines.iter().find(|line| line.seat == planner() && line.at == called && line.what == "wake");
    assert!(line.expect("the order calls its owner before it ends").text.contains("OrderNotice"));
}

/// The script of RC-09.2, spoken through a port. The function knows an `ActorPort` and not the type behind it.
fn speak(port: &mut dyn ActorPort, seat: &SeatId, at: SimTimeNs) -> usize {
    assert!(!port.observe(seat, at).unwrap().is_empty(), "{} reads something at every wake", seat.as_str());
    let round = moves(seat, at);
    for (place, mv) in (0..).zip(&round) {
        assert_eq!(port.apply_checked(seat, mv.clone()).unwrap().move_id, place);
    }
    round.len()
}

/// The clock goes on through a `WorldRunner`, again without the type behind it.
fn advance(runner: &mut dyn WorldRunner, at: SimTimeNs) {
    assert_eq!(runner.advance_until(at, &BUDGET).unwrap().t, at);
}

/// RC-09: thirty days in which time passes through the one trait and both seats read and act through the other, without a residual
/// at any step. Sent move by move through `WorldRunner` alone, the same script ends in the same physical state.
#[test]
fn a_month_through_both_traits_closes_at_every_step() {
    let m = Materials::new();
    let mut runner = opened(&m);
    let closed = |runner: &Runner<'_>, at: i64| {
        assert_eq!(residual(runner.world().unwrap()), Residual::default(), "in hour {at}");
    };
    let (mut rounds, mut asked, mut applied) = (0, 0, 0);
    for at in 0..=END.0 / HOUR_NS {
        advance(&mut runner, SimTimeNs(at * HOUR_NS));
        closed(&runner, at);
        let mut ports = runner.ports().unwrap();
        if ports.is_empty() {
            continue;
        }
        let wakes = runner.advance_to_next_wake(&BUDGET).unwrap();
        assert_eq!((wakes.t, wakes.seats.len()), (SimTimeNs(at * HOUR_NS), ports.len()), "the round is still open");
        for (port, seat) in ports.iter_mut().zip(&wakes.seats) {
            let answers = &port.message().answers;
            assert!(answers.iter().all(|answer| matches!(answer.verdict, Verdict::Applied(_))), "{answers:?}");
            applied += answers.len();
            asked += speak(port, seat, wakes.t);
        }
        rounds += 1;
        runner.answer(ports).unwrap();
        closed(&runner, at);
    }
    let world = runner.world().unwrap();
    assert_eq!((world.now(), world.state().settled_intervals(), world.driver().closes().len()), (END, 720, 30));
    println!("{rounds} rounds, {asked} moves asked for, {applied} of them told as applied before the end");
    assert!(rounds > 60 && applied > 100, "{rounds} {applied}");

    let mut alone = opened(&m);
    for call in script(&[], true) {
        perform(&mut alone, &call).unwrap_or_else(|refusal| panic!("{}: {refusal}", call.name()));
    }
    assert_eq!(physical_state(world), physical_state(alone.world().unwrap()));
}
