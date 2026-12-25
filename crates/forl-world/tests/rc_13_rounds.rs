//! RC-13.4: a round ends although a seat stays silent, and a program from outside can play the month.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_play.rs"]
mod play;

use forl_gym_contract::observation_types::{Digest32, SeatId, SimTimeNs};
use forl_gym_contract::{ActorPort, AgentMove, BranchId, WorldRunner};
use forl_world::provisional::{MoveAnswer, Patience, Round, SeatPort, Verdict};
use play::ceiling::casts::money::desk::season::{
    BUDGET, DAY_NS, HOUR_NS, Materials, Runner, abstain, card, mass, moves, planner, runner, scheduler, season,
};
use play::ceiling::casts::{Cast, Luck, outside, play as play_cast};
use play::{Ended, Heard, Wire, address, serve};
use std::collections::VecDeque;

const LIMIT: u64 = 1_000;

fn patience(repeats: u8) -> Patience {
    Patience::new(LIMIT, repeats).unwrap()
}
fn opened(m: &Materials) -> Runner<'_> {
    let mut runner = runner(m);
    runner.open(&season(), BranchId(0)).unwrap();
    runner
}
fn next(runner: &mut Runner<'_>) -> Vec<SeatPort> {
    runner.advance_to_next_wake(&BUDGET).unwrap();
    runner.ports().unwrap()
}
fn digest(runner: &Runner<'_>) -> Digest32 {
    runner.world().unwrap().digest()
}
/// The first midnight at which there is something to sell. Until then nobody asks for anything.
fn midnight(runner: &mut Runner<'_>) -> Vec<SeatPort> {
    loop {
        let ports = next(runner);
        if ports[0].message().wake.at() == SimTimeNs(DAY_NS) {
            assert_eq!(ports.iter().map(|port| port.message().wake.seat().clone()).collect::<Vec<_>>(), [planner(), scheduler()]);
            return ports;
        }
        runner.answer(ports).unwrap();
    }
}
/// Both seats want a quarter of tank 4. The planner comes first.
fn ship(port: &mut SeatPort) {
    let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
    port.apply_checked(&seat, AgentMove::Decide(card(seat.clone(), at, "ship", vec![4, 1], &[]))).unwrap();
}
fn answers(runner: &mut Runner<'_>, seat: &SeatId) -> Vec<MoveAnswer> {
    loop {
        let ports = next(runner);
        if let Some(port) = ports.iter().find(|port| port.message().wake.seat() == seat) {
            return port.message().answers.clone();
        }
        runner.answer(ports).unwrap();
    }
}
/// What the last move of a seat in the world's own record was, and why.
fn last_word(runner: &Runner<'_>, seat: &SeatId) -> String {
    let moves = runner.world().unwrap().driver().moves();
    let last = moves.iter().rev().find(|sent| sent.seat == *seat).unwrap();
    match &last.mv {
        AgentMove::Abstain { reason, .. } => reason.as_str().to_owned(),
        other => format!("{other:?}"),
    }
}
fn said<T: std::fmt::Debug>(result: Result<T, Box<forl_gym_contract::Refusal>>) -> String {
    let refusal = result.unwrap_err();
    assert_eq!(refusal.code().value(), 702, "{refusal}");
    refusal.what().to_owned()
}

#[test]
fn a_silent_seat_abstains_and_the_others_go_on() {
    let m = Materials::new();
    let mut runner = opened(&m);
    let mut ports = midnight(&mut runner);
    let held = mass(runner.world().unwrap().state(), 4);
    ports.iter_mut().for_each(ship);
    // Even a move that is already in line when the round begins does not run for a silent seat.
    let mut round = Round::new(ports.clone(), patience(2));
    let late = ports.remove(0);
    round.receive(ports.remove(0), 10).unwrap();
    assert_eq!(said(round.clone().close()), "planner-1 may still answer");
    round.expire(LIMIT - 1);
    assert_eq!(round.waiting().count(), 1, "a millisecond is left");
    round.expire(LIMIT);
    assert_eq!(round.waiting().count(), 0);
    let words = "planner-1 comes too late: the round no longer waits for it";
    assert_eq!(said(round.receive(late.clone(), LIMIT - 1)), words, "whatever its clock says");
    assert_eq!(said(round.lost(late.message(), 0)), words);
    let ports = round.close().unwrap();
    assert_eq!(ports.iter().map(|port| (port.is_silent(), port.moves().len())).collect::<Vec<_>>(), [(true, 0), (false, 1)]);
    runner.answer(ports).unwrap();
    // Had the planner's move counted, the scheduler would have lost the tank to it.
    let left = mass(runner.world().unwrap().state(), 4);
    assert!(left.abs_diff(held - held / 4) < 350_000_000_000, "the scheduler takes a quarter: {held} to {left}");
    assert_eq!(last_word(&runner, &planner()), "no-answer-in-time");
    assert!(last_word(&runner, &scheduler()).contains("ship"));
    let told = answers(&mut runner, &scheduler());
    assert!(matches!(told[..], [MoveAnswer { verdict: Verdict::Applied(_), .. }]), "{told:?}");
    let told = answers(&mut runner, &planner());
    assert_eq!(told[..], [MoveAnswer { index: 0, at: SimTimeNs(DAY_NS), verdict: Verdict::TooLate }]);
}

/// How often a port was handed out and when its answer came leave no trace in the world.
#[test]
fn an_answer_to_the_second_delivery_is_an_answer() {
    let m = Materials::new();
    let ends = [0, 1, 2].map(|lost| {
        let mut runner = opened(&m);
        let ports = midnight(&mut runner);
        let mut round = Round::new(ports.clone(), patience(2));
        for original in ports {
            let mut port = original.clone();
            for k in 0..lost {
                // What was already in the lost port is not in the next one.
                ship(&mut port);
                port = round.lost(original.message(), 100 * k).unwrap().expect("two repeats are allowed");
                assert_eq!(port, original, "the very same port");
            }
            ship(&mut port);
            round.receive(port, 400 + 100 * lost).unwrap();
        }
        runner.answer(round.close().unwrap()).unwrap();
        digest(&runner)
    });
    assert_eq!(ends, [ends[0]; 3]);
}

#[test]
fn repeats_run_out_and_buy_no_time() {
    let m = Materials::new();
    let mut runner = opened(&m);
    let ports = midnight(&mut runner);
    let message = ports[0].message();
    for repeats in 0..=2 {
        let mut round = Round::new(ports.clone(), patience(repeats));
        for _ in 0..repeats {
            assert!(round.lost(message, 1).unwrap().is_some());
        }
        assert_eq!(round.waiting().count(), 2);
        assert_eq!(round.lost(message, 1).unwrap(), None, "after {repeats} repeats");
        assert_eq!(round.waiting().map(|port| port.message().wake.seat()).collect::<Vec<_>>(), [&scheduler()]);
    }
    let mut round = Round::new(ports.clone(), patience(2));
    assert!(round.lost(message, LIMIT - 1).unwrap().is_some());
    assert_eq!(round.lost(message, LIMIT).unwrap(), None, "the second repeat would come after the limit");
    let mut round = Round::new(ports.clone(), patience(2));
    assert!(round.lost(message, LIMIT - 1).unwrap().is_some());
    assert!(said(round.receive(ports[0].clone(), LIMIT)).contains("too late"), "the limit counts from the first delivery");
    assert_eq!(round.waiting().map(|port| port.message().wake.seat()).collect::<Vec<_>>(), [&scheduler()], "a late answer ends the wait for its seat");
    assert!(ports.iter().all(|port| !port.is_silent()));
}

#[test]
fn the_first_answer_stands_and_strangers_are_turned_away() {
    let m = Materials::new();
    let mut runner = opened(&m);
    let old = next(&mut runner);
    runner.answer(old.clone()).unwrap();
    let mut ports = midnight(&mut runner);
    let empty = ports.clone();
    ports.iter_mut().for_each(ship);
    let mut round = Round::new(empty.clone(), patience(2));
    round.receive(ports[1].clone(), 5).unwrap();
    assert_eq!(said(round.receive(empty[1].clone(), 6)), "scheduler-1 has answered already");
    assert_eq!(said(round.lost(empty[1].message(), 6)), "scheduler-1 has answered already");
    assert_eq!(said(round.receive(old[0].clone(), 7)), "planner-1 does not hold a port of this round");
    round.receive(ports[0].clone(), 8).unwrap();
    round.expire(u64::MAX);
    assert_eq!(round.close().unwrap(), ports, "time does not undo an answer");
    for (limit, repeats) in [(0, 0), (0, 2), (1, 3), (u64::MAX, u8::MAX)] {
        assert_eq!(said(Patience::new(limit, repeats)), "a round needs a limit above zero and at most 2 repeated deliveries");
    }
}

/// Silence is no abstention of the seat's own. The plant cannot tell them apart, and the record can.
#[test]
fn silence_and_abstention_differ_only_in_the_record() {
    let m = Materials::new();
    let [idle, silent] = [false, true].map(|silent| {
        let mut runner = opened(&m);
        let mut round = Round::new(midnight(&mut runner), patience(0));
        for mut port in round.waiting().cloned().collect::<Vec<_>>() {
            let seat = port.message().wake.seat().clone();
            if !silent {
                port.apply_checked(&seat, abstain(None)).unwrap();
                round.receive(port, 0).unwrap();
            }
        }
        round.expire(LIMIT);
        runner.answer(round.close().unwrap()).unwrap();
        next(&mut runner);
        let state = runner.world().unwrap().state();
        ([1, 2, 3, 4].map(|number| mass(state, number)), digest(&runner), last_word(&runner, &scheduler()))
    });
    assert_eq!(idle.0, silent.0);
    assert_ne!(idle.1, silent.1);
    assert_ne!(idle.2, silent.2);
}

/// When the host itself fails, it drops the round and asks for the ports again. No seat has been silent, and time has not passed.
#[test]
fn a_round_that_the_host_drops_costs_nobody_anything() {
    let m = Materials::new();
    let ends = [false, true].map(|dropped| {
        let mut runner = opened(&m);
        let mut ports = midnight(&mut runner);
        if dropped {
            let before = digest(&runner);
            let mut round = Round::new(ports.clone(), patience(1));
            ship(&mut ports[1]);
            round.receive(ports[1].clone(), 1).unwrap();
            round.lost(ports[0].message(), 2).unwrap().unwrap();
            drop(round);
            assert_eq!(digest(&runner), before);
            ports = runner.ports().unwrap();
        }
        ports.iter_mut().for_each(ship);
        runner.answer(ports).unwrap();
        digest(&runner)
    });
    assert_eq!(ends[0], ends[1]);
}

/// Ten days in which seats answer, lose ports and stay silent, with readings of a clock. Their record plays the same season without one.
#[test]
fn a_season_with_silent_seats_plays_again_without_a_clock() {
    let m = Materials::new();
    let mut runner = opened(&m);
    let (mut record, mut silent, mut wakes) = (Vec::new(), 0, 0_u64);
    loop {
        let ports = next(&mut runner);
        if ports.is_empty() || ports[0].message().wake.at().0 >= 10 * DAY_NS {
            break;
        }
        let mut round = Round::new(ports.clone(), patience(1));
        for mut port in ports {
            wakes += 1;
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            for mv in moves(&seat, at) {
                port.apply_checked(&seat, mv).unwrap();
            }
            match wakes % 5 {
                0 => {}
                1 => assert!(round.receive(port, LIMIT + wakes).is_err()),
                2 => {
                    round.lost(port.message(), wakes).unwrap().unwrap();
                    round.receive(port, 2 * wakes).unwrap();
                }
                _ => round.receive(port, wakes).unwrap(),
            }
        }
        round.expire(LIMIT);
        let ports = round.close().unwrap();
        silent += ports.iter().filter(|port| port.is_silent()).count();
        record.push(ports.clone());
        runner.answer(ports).unwrap();
    }
    assert!(silent >= 8 && wakes >= 25, "{silent} of {wakes}");
    let mut again = opened(&m);
    for told in &record {
        let ports = next(&mut again);
        let mut round = Round::new(ports.clone(), patience(0));
        for (mut port, told) in ports.into_iter().zip(told) {
            if told.is_silent() {
                assert_eq!(round.lost(port.message(), 0).unwrap(), None);
                continue;
            }
            let seat = port.message().wake.seat().clone();
            for mv in told.moves() {
                port.apply_checked(&seat, mv.clone()).unwrap();
            }
            round.receive(port, 0).unwrap();
        }
        again.answer(round.close().unwrap()).unwrap();
    }
    next(&mut again);
    assert_eq!(digest(&again), digest(&runner));
}

type Answer<'p> = Box<dyn FnMut(&str, i64) -> Vec<(u64, String)> + 'p>;

/// A player for the tests. It hears every line and may answer a wake with lines of its own, each with the time at which it comes.
struct Player<'p> {
    answer: Answer<'p>,
    coming: VecDeque<(u64, String)>,
    said: Vec<String>,
    /// So many rounds are played. Then the line goes dead.
    rounds: usize,
    begun: usize,
    sent: usize,
    /// How often in a row it had nothing to say.
    quiet: u32,
}
const WAKE: &str = "{\"t\":\"wake\",\"to\":\"";
impl<'p> Player<'p> {
    fn new(answer: impl FnMut(&str, i64) -> Vec<(u64, String)> + 'p) -> Self {
        Self { answer: Box::new(answer), coming: VecDeque::new(), said: Vec::new(), rounds: usize::MAX, begun: 0, sent: 0, quiet: 0 }
    }
    fn said(&self, start: &str) -> Vec<&String> {
        self.said.iter().filter(|line| line.starts_with(start)).collect()
    }
    fn wakes(&self) -> usize {
        self.said.iter().map(|line| line.matches(WAKE).count()).sum()
    }
}
impl Wire for Player<'_> {
    fn say(&mut self, line: &str) -> Result<(), String> {
        for rest in line.split(WAKE).skip(1) {
            let to = rest.split('"').next().unwrap();
            let hour = to.split('@').nth(1).unwrap().parse().unwrap();
            self.coming.extend((self.answer)(to, hour));
        }
        self.said.push(line.to_owned());
        Ok(())
    }
    fn start(&mut self) {
        self.rounds = self.rounds.saturating_sub(1);
        self.begun += 1;
    }
    fn hear(&mut self, limit_ms: u64) -> Heard {
        if self.rounds == 0 {
            return Heard::Gone;
        }
        let Some((at, line)) = self.coming.pop_front() else {
            self.quiet += 1;
            assert!(self.quiet < 3, "the round is over at {limit_ms} ms, and still it waits");
            return Heard::Nothing(limit_ms);
        };
        (self.quiet, self.sent) = (0, self.sent + 1);
        Heard::Line(line, at)
    }
}
fn served(m: &Materials, seed: u64, days: usize, player: &mut Player<'_>) -> Ended {
    serve(m, seed, days, patience(2), player).unwrap()
}
fn done(to: &str) -> (u64, String) {
    (1, format!("{to} done"))
}

/// The commands say what the moves of the scripted cast say, so they earn the same.
#[test]
fn commands_move_the_plant_as_the_casts_do() {
    let m = Materials::new();
    let (seed, days) = (1, 20);
    let outside = outside(&Luck::Addressed(seed), days);
    let mut idle = Player::new(|to, _| vec![done(to)]);
    let ended = served(&m, seed, days, &mut idle);
    let cast = play_cast(&m, seed, Cast::Idle, &outside, days).unwrap();
    assert_eq!((ended.played.earned, ended.played.exogenous), (cast.earned, cast.exogenous));
    let mut scripted = Player::new(|to, hour| {
        let (day, shift) = (hour / 24, hour / 12);
        let mut lines = Vec::new();
        if to.starts_with("planner") {
            lines.extend(match day % 5 {
                2 => Some("set-mode distillate".to_owned()),
                4 => Some("set-mode naphtha".to_owned()),
                _ => None,
            });
            lines.extend(match day {
                6 => Some("set-rate 60000".to_owned()),
                13 => Some("set-rate 120000".to_owned()),
                _ => None,
            });
        } else if shift > 0 {
            lines.push(format!("ship 3 3 cite=tank-3-mass:{}:0", hour / 6));
            lines.extend((shift % 2 == 0).then(|| "ship 4 3".to_owned()));
        }
        lines.into_iter().map(|line| (1, format!("{to} {line}"))).chain([done(to)]).collect()
    });
    let ended = served(&m, seed, days, &mut scripted);
    let cast = play_cast(&m, seed, Cast::Scripted, &outside, days).unwrap();
    assert_eq!((ended.played.earned, ended.played.ran, ended.played.sold), (cast.earned, cast.ran, cast.sold));
    assert!(scripted.said("{\"t\":\"refused\"").is_empty() && scripted.said("{\"t\":\"unknown\"").is_empty());
    let most = ended.ceiling.expect("the season is one that the ceiling covers");
    assert!(cast.earned < most, "nobody beats the ceiling");
}

/// An answer to an old wake cannot slip into the next one, nonsense costs nothing, and the commands that counted play the season again.
#[test]
fn late_and_broken_lines_change_nothing_and_the_record_plays_again() {
    let m = Materials::new();
    let (seed, days) = (2, 6);
    let mut told: Vec<String> = Vec::new();
    let mut player = Player::new(|to, hour| {
        if told.iter().any(|wake| wake == to) {
            // It has asked for this wake again, and what it said before is forgotten.
            return vec![done(to)];
        }
        let mut lines = vec![(1, "hello".to_owned()), (1, format!("{to} dance 3")), (1, format!("{to} set-rate fast"))];
        lines.extend([(1, format!("{to} lift 3 5 cite=no\u{7}where")), (1, "nobody@3 done".to_owned())]);
        // The port turns this away: no such reading has been delivered.
        lines.push((1, format!("{to} ship 3 1 cite=tank-3-mass:999:0")));
        // The seat's wake before this one.
        let seat = to.split('@').next();
        lines.extend(told.iter().rev().find(|wake| wake.split('@').next() == seat).map(|old| (2, format!("{old} ship 3 4"))));
        told.push(to.to_owned());
        match hour {
            // Said, but never finished.
            48 => lines.push((3, format!("{to} ship 4 4"))),
            60 => lines.push((LIMIT, format!("{to} done"))),
            72 => lines.extend([(3, format!("{to} ship 3 4")), (4, format!("{to} again"))]),
            _ if to.starts_with("scheduler") => lines.extend([(3, format!("{to} lift 3 200000")), (4, format!("{to} done"))]),
            // The scheduler still owes its answer when the planner says it twice.
            _ => lines.extend([(3, format!("{to} set-rate 150000")), (4, format!("{to} done")), (5, format!("{to} done"))]),
        }
        lines
    });
    let ended = served(&m, seed, days, &mut player);
    assert_eq!(player.said.len(), 1 + player.begun + player.sent, "one line for the season, one for each round and one for each command");
    assert_eq!(ended.heard.iter().filter(|line| line.ends_with(" silent")).count(), 3, "both seats at hour 48 and one at hour 60");
    assert_eq!(player.said("{\"t\":\"unknown\"").len(), 4 * player.wakes() - 4 * 2, "hour 72 tells two wakes again");
    let refused = player.said("{\"t\":\"refused\"");
    assert!(refused.iter().any(|line| line.contains("that wake is over, and the answer comes too late")), "{refused:?}");
    assert!(refused.iter().any(|line| line.contains("scheduler-1 comes too late: the round no longer waits for it")), "{refused:?}");
    assert!(refused.iter().any(|line| line.contains("planner-1 has answered already")), "{refused:?}");
    assert!(refused.iter().any(|line| line.contains("no seat has such a wake now")), "{refused:?}");
    assert!(refused.iter().any(|line| line.contains("\"code\":510") && line.contains("was not delivered with this wake")), "{refused:?}");
    assert!(player.said("{\"t\":\"round\"").iter().any(|line| line.contains("\"last\":[{\"result\":\"too late\"}]")));
    assert!(player.said.iter().all(|line| !line.contains('\n') && !line.contains('\u{7}')));
    // At hour 72 both seats asked for the wake again, so what they had said before never ran.
    let last = |to: &str| {
        let wake = player.said.iter().flat_map(|line| line.split(WAKE)).find(|rest| rest.starts_with(to)).unwrap();
        wake.split("\"last\":").nth(1).unwrap().to_owned()
    };
    assert!(last("scheduler-1@84").starts_with("[]") && last("planner-1@96").starts_with("[]"));
    assert!(last("scheduler-1@96").starts_with("[{\"move\":0,"));

    let mut record: VecDeque<_> = ended.heard.iter().cloned().collect();
    let mut again = Player::new(|to, _| {
        let mine = record.iter().take_while(|line| line.split('@').nth(1).unwrap().split(' ').next() == to.split('@').nth(1)).count();
        record.drain(..mine).map(|line| (0, line)).collect()
    });
    let second = served(&m, seed, days, &mut again);
    assert_eq!((second.played.season, second.played.earned), (ended.played.season, ended.played.earned));
    assert_eq!(second.heard, ended.heard);
    assert!(again.said("{\"t\":\"refused\"").is_empty() && again.said("{\"t\":\"unknown\"").is_empty(), "the record holds only what counted");
}

/// If the player goes away, the plant runs on without it to the end of the month, and nothing waits.
#[test]
fn a_player_who_leaves_does_not_stop_the_plant() {
    let m = Materials::new();
    let mut player = Player::new(|to, _| vec![done(to)]);
    player.rounds = 4;
    let ended = served(&m, 3, 5, &mut player);
    assert_eq!(ended.played.days_closed, 5);
    assert!(ended.heard.iter().filter(|line| line.ends_with("silent")).count() >= 9, "{:?}", ended.heard);
    assert!(ended.played.ran > 0);
    assert!(player.said.iter().any(|line| line.contains(&format!("scheduler-1@{}", 5 * 24 - 12))));
}

#[test]
fn a_wake_is_addressed_by_its_seat_and_hour() {
    let m = Materials::new();
    let mut runner = opened(&m);
    let names: Vec<_> = midnight(&mut runner).iter().map(address).collect();
    assert_eq!((names, HOUR_NS * 24), (vec!["planner-1@24".to_owned(), "scheduler-1@24".to_owned()], DAY_NS));
}
