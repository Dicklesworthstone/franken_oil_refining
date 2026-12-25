//! RC-10.1: from what the gauges said to a checked plan, and from the plan to moves.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_planner.rs"]
mod desk;

use desk::season::{
    BUDGET, DAY_NS, FULL_RATE, Gauges, HOUR_NS, Materials, Secret, abstain, card, channel, mass, opening_of, planner, scheduler, season,
};
use desk::{Book, Manager, Mode, Plan, Proposal, Solver, Today, exact, opened, play, runner};
use forl_gym_contract::observation_types::{AccessClass, SimTimeNs};
use forl_gym_contract::{ActorPort, AgentMove, BranchId, StandingOrderOp, WorldRunner};
use forl_plan::Q;
use forl_plan::horizon::Horizon;
use forl_world::provisional::{ProvisionalRunner, Verdict};
use std::sync::Arc;

fn severe(per_mille: i64) -> Secret {
    Secret::usual().with("unit/severity-per-mille", per_mille)
}

/// Two cargoes and two products over three days. A unit of oil takes 0.1 of hydrogen. As naphtha it gives 0.8 of product and 0.2 of
/// residue, as distillate 0.6 and 0.4, and 0.1 is lost.
///
/// By hand. Whatever is made on a day can leave on the next day at the earliest. Oil made into product on day 0 or 1 is sold on day 2
/// at 30; what is made on day 2 is worth 12 at the close.
/// Day 0: its residue leaves on day 1 at 40, so distillate brings 0.6 x 30 + 0.4 x 40 = 34 and naphtha 0.8 x 30 + 0.2 x 40 = 32. Run the
/// 100 that are there as distillate: 60 of product, 40 of residue.
/// Day 1: the first cargo, 60. Its residue leaves on day 2 at 5, so naphtha wins with 25 to 20: 48 and 12. The 40 of residue bring 1,600.
/// Day 2: the second cargo, 40. At the close naphtha is worth 0.8 x 12 + 0.2 x 4 = 10.4, distillate 8.8, and the oil itself 4: 32 and 8.
/// The 108 of product bring 3,240 and the 12 of residue 60. The rest is worth 32 x 12 + 8 x 4 = 416. In all 5,316.
#[test]
fn known_two_by_two() {
    let book = Book {
        full: [200, 50, 200, 200],
        spare: [0; 4],
        table: [
            Mode { hydrogen: 1_000, product: 8_000, residue: 2_000 },
            Mode { hydrogen: 1_000, product: 6_000, residue: 4_000 },
        ],
        most_run: 100,
        most_lifted: [1_000, 1_000],
        prices: vec![[4, 0, 10, 5], [4, 0, 10, 40], [4, 0, 30, 5], [4, 0, 12, 4]],
        cargoes: vec![(1, [60, 0]), (2, [40, 0])],
        closed: [].into(),
        look: 5,
        steps: 1,
        haste: 0,
    };
    let horizon = book.problem(0, [100, 50, 0, 0]);
    let plan = Plan::checked(&horizon, 0, &exact()(&horizon).unwrap()).unwrap();
    assert_eq!(plan.certificate.upper(), Some(Q::integer(5_316)));
    assert_eq!(plan.days, [
        Today { run: [0, 100], lift: [0, 0], left: 0, more: [0; 2] },
        Today { run: [60, 0], lift: [0, 40], left: 0, more: [0; 2] },
        Today { run: [40, 0], lift: [108, 12], left: 0, more: [0; 2] },
    ]);
}

/// Oil costs 10. A unit of it makes 0.8 of product at 5 and 0.2 of residue at 5, so running loses half its worth. The tank holds 200 and has
/// 150. A ship with 100 comes at the next midnight, and one with 30 a day later.
///
/// By hand: 50 of the first ship fit. The other 50 stay on board and are not paid for, and so does the second ship. The unit stands. A plan
/// that had to take both ships would run 80 at a loss. The 200 are worth 2,000 at the close, and the 80 left behind count 9 each: 2,720.
/// With room for everything (400) nothing stays on board: 280 at 10. And if running pays, with product at 12, 100 run on each day. That makes
/// room for both ships. If oil falls from 10 to 8, all of it still comes on board where there is room: 280 at 8.
#[test]
fn what_does_not_fit_is_not_bought() {
    let made = |full: i128, oil: [i128; 3], product: i128| {
        let mode = Mode { hydrogen: 1_000, product: 8_000, residue: 2_000 };
        let book = Book {
            full: [full, 50, 1_000, 1_000],
            spare: [0; 4],
            table: [mode, mode],
            most_run: 100,
            most_lifted: [1_000, 1_000],
            prices: oil.map(|price| [price, 0, product, 5]).to_vec(),
            cargoes: vec![(1, [100, 0]), (2, [30, 0])],
            closed: [].into(),
            look: 5,
            steps: 1,
            haste: 0,
        };
        let horizon = book.problem(0, [150, 50, 0, 0]);
        let plan = Plan::checked(&horizon, 0, &exact()(&horizon).unwrap()).unwrap();
        let sum = |of: &dyn Fn(&Today) -> i128| plan.days.iter().map(of).sum::<i128>();
        (plan.certificate.upper().unwrap(), sum(&|day| day.run[0] + day.run[1]), sum(&|day| day.left))
    };
    assert_eq!(made(200, [10; 3], 5), (Q::integer(2_720), 0, 80));
    assert_eq!(made(400, [10; 3], 5), (Q::integer(2_800), 0, 0));
    assert_eq!(made(400, [10, 8, 8], 5), (Q::integer(2_240), 0, 0));
    let (_, ran, left) = made(200, [10; 3], 12);
    assert_eq!((ran, left), (200, 0));
}

/// Running never pays at these prices, so the unit stands and three ships find less and less room. The planner does not take the oil that
/// stays on board for oil that the gauge should show. A ship counts oil 3.5% too heavy when it asks for room, so the first one leaves 46 g
/// empty. That is more than the 20 g that a gauge may be off, and brings one new plan. The next two leave 2 g and 1 g.
#[test]
fn what_stays_on_the_ship_is_not_missed() {
    let m = Materials::new();
    let mut book = Book::month(1);
    book.prices.fill([4_600, 20_000, 4_000, 3_600]);
    let mut manager = Manager::new(&book, exact());
    play(&mut runner(&m, severe(0)), &mut manager, 10).unwrap();
    let empty = [3, 6, 9].map(|day: usize| (book.full[0] - manager.midnights[day].stocks[0], manager.midnights[day].contradicted));
    assert!((46_000..47_000).contains(&empty[0].0) && empty[1].0 < 3_000 && empty[2].0 < 1_000, "{empty:?}");
    assert_eq!(empty.map(|(_, tank)| tank), [Some(1), None, None]);
}

/// The first ten days, and then the whole month, in a world that the table describes. The gauges never contradict a plan, so each
/// plan is played to its end.
#[test]
fn ten_days_and_the_month() {
    let m = Materials::new();
    let book = Book::month(1);
    let month = |days: i64| {
        let mut manager = Manager::new(&book, exact());
        play(&mut runner(&m, severe(0)), &mut manager, days).unwrap();
        assert_eq!(manager.midnights.len() as i64, days);
        manager
    };
    let (ten, manager) = (month(10), month(30));
    assert_eq!(format!("{:?}", ten.midnights), format!("{:?}", &manager.midnights[..10]));
    assert!(ten.sent.len() >= 10);
    for sent in &manager.sent {
        assert!(matches!(sent.verdict, Some(Verdict::Applied(_))), "{sent:?}");
    }
    let made: Vec<_> = manager.midnights.iter().filter(|note| note.made_today).map(|note| note.day).collect();
    assert_eq!(made, [0, 5, 10, 15, 20, 25]);
    for note in &manager.midnights {
        assert_eq!((note.contradicted, note.rejected.as_deref(), note.observations.len()), (None, None, 4), "{note:?}");
        assert!(note.plan.is_some());
        assert_eq!(note.expected.is_some(), note.day > 0);
        // The table counts in 1/10,000 and the unit in atoms, so they part by a gram at most.
        for (seen, expected) in note.stocks.iter().zip(note.expected.into_iter().flatten()) {
            assert!((seen - expected).abs() < 1_000, "{note:?}");
        }
    }
    // The unit runs what the plan asks for, to half a step of the rate (19.4 g of oil a day), and does not let the halves add up. That
    // cannot hold on a day when the unit stands or is at its top rate.
    let (mut owed, mut compared) = (0, 0);
    for (note, next) in manager.midnights.iter().zip(&manager.midnights[1..]) {
        let landed: i128 = book.cargoes.iter().filter(|(midnight, _)| *midnight == next.day).map(|(_, lot)| lot[0]).sum();
        let today = note.today.unwrap();
        owed = if note.made_today { 0 } else { owed } + today.run[0] + today.run[1] - (note.stocks[0] + landed - next.stocks[0]);
        let order = manager.sent.iter().find(|sent| sent.day == note.day && sent.seat == planner()).unwrap();
        if !["run naphtha at 0", "run naphtha at 200000"].contains(&order.what.as_str()) {
            assert!(owed.abs() < 19_600, "{owed} mg after day {}", note.day);
            compared += 1;
        }
    }
    assert!(compared > 8, "{compared}");
}

/// In this month naphtha always pays more. A table that says otherwise makes the plan choose distillate, and the order of that plan
/// changes the unit's mode together with its rate.
#[test]
fn a_plan_chooses_the_mode() {
    let m = Materials::new();
    let mut book = Book::month(1);
    book.table[0].product -= 200;
    let mut manager = Manager::new(&book, exact());
    let mut runner = runner(&m, severe(0));
    play(&mut runner, &mut manager, 5).unwrap();
    assert!(manager.midnights.iter().all(|note| note.contradicted.is_none()), "{:?}", manager.midnights);
    let ordered: Vec<_> = manager.sent.iter().filter(|sent| sent.what.starts_with("run distillate at ")).collect();
    assert!(ordered.len() >= 3 && ordered.iter().all(|sent| matches!(sent.verdict, Some(Verdict::Applied(_)))), "{:?}", manager.sent);
    let last = manager.sent.iter().rfind(|sent| sent.what.starts_with("run ")).unwrap();
    let control = runner.world().unwrap().driver().control();
    assert_eq!(last.what, format!("run {} at {}", control.unit.controls().mode, control.rate));
    assert_eq!(control.unit.controls().mode, "distillate");
}

/// The unit makes more product and less residue than the table says. The first gauges that show it bring a new plan, and nothing
/// that was left of the old one is sent.
///
/// By hand: the first plan lets the unit stand on day 0, so only its first hour runs, on 33.8 g of oil. A fifth of that is not residue
/// but product: 6.8 g. That is more than half a percent of the residue tank (6 g) and less than that of the product tank (10 g).
#[test]
fn replan_on_contradiction() {
    let m = Materials::new();
    let book = Book::month(1);
    let mut manager = Manager::new(&book, exact());
    let mut runner = runner(&m, severe(1_000));
    play(&mut runner, &mut manager, 10).unwrap();
    let at = manager.midnights.iter().position(|note| note.contradicted.is_some()).expect("a contradiction");
    let (old, new) = (&manager.midnights[at - 1], &manager.midnights[at]);
    assert_eq!((new.day, new.contradicted), (1, Some(4)), "{new:?}");
    let (old_tag, new_tag) = (&old.plan.as_ref().unwrap().0, &new.plan.as_ref().unwrap().0);
    assert!(new.made_today && new.rejected.is_none() && old_tag != new_tag);
    assert_eq!(new.withdrawn, 4, "the first plan was made on day 0 for five days");
    // What the world was sent.
    let midnight = SimTimeNs(at as i64 * DAY_NS);
    let mut replaced = false;
    for sent in runner.world().unwrap().driver().moves() {
        let id = match &sent.mv {
            AgentMove::Order(StandingOrderOp::Install(order)) => order.id.as_str().to_owned(),
            AgentMove::Order(StandingOrderOp::Replace { supersedes, next }) => {
                replaced |= sent.at == midnight && supersedes.as_str().contains(old_tag.as_str());
                next.id.as_str().to_owned()
            }
            AgentMove::Decide(card) => card.id.as_str().to_owned(),
            _ => continue,
        };
        assert_eq!(id.contains(old_tag.as_str()), sent.at < midnight, "{id} at {} ns", sent.at.0);
    }
    assert!(replaced, "the new plan's order takes the place of the old one");
}

/// Solvers that are wrong in four ways. The old plan is played on, and when it is used up the standing order is all that is left.
#[test]
fn rejected_certificate_not_applied() {
    type Spoil = fn(&Horizon, &mut Proposal);
    let faults: [(&str, Spoil); 4] = [
        // One more of everything than there is.
        ("RowViolation", |_, proposal| proposal.primal[0] = proposal.primal[0].add(Q::integer(1_000)).unwrap()),
        // The best plan for a month in which nothing can be sold for anything. It is possible, but it is not the best for this one.
        ("GapExceeded", |horizon, proposal| {
            let mut worthless = horizon.clone();
            worthless.days.iter_mut().flat_map(|day| &mut day.offers).for_each(|offer| offer.profit = 0);
            let other = exact()(&worthless).unwrap();
            assert_eq!(other.days, proposal.days);
            proposal.primal = other.primal;
        }),
        // The right plan with a proof that proves next to nothing.
        ("GapExceeded", |_, proposal| proposal.dual.fill(Q::ZERO)),
        ("WrongLength", |_, proposal| proposal.primal.truncate(3)),
    ];
    let m = Materials::new();
    let book = Book::month(1);
    for (error, spoil) in faults {
        let mut calls = 0;
        let mut honest = exact();
        let solver: Solver = Box::new(move |horizon| {
            calls += 1;
            let mut proposal = honest(horizon)?;
            if calls > 1 {
                spoil(horizon, &mut proposal);
            }
            Ok(proposal)
        });
        let mut manager = Manager::new(&book, solver);
        let mut runner = runner(&m, severe(1_000));
        play(&mut runner, &mut manager, 8).unwrap();
        let first = manager.midnights[0].plan.clone().unwrap();
        let mut wanted = 0;
        for note in &manager.midnights[1..] {
            assert!(!note.made_today && note.withdrawn == 0, "{error}: {note:?}");
            assert_eq!(note.plan, (note.day < 5).then(|| first.clone()), "{error}: {note:?}");
            if note.contradicted.is_some() || note.day >= 5 {
                wanted += 1;
                assert!(note.rejected.as_ref().is_some_and(|why| why.contains(error)), "{error}: {note:?}");
            }
        }
        assert!(wanted > 3);
        assert!(manager.sent.iter().all(|sent| sent.day < 5), "{error}: nothing is made up when there is no plan");
        // The last order was given on day 4 and nobody renewed it.
        assert_eq!(runner.world().unwrap().driver().control().rate, FULL_RATE / 4, "{error}");
    }
}

/// The solver has no answer on days 5 and 6. Nobody renews the order of day 4, so the unit falls back to a quarter at midnight of day 6
/// and is still there in the first hour of day 7, when there is a plan again. That plan's first day comes out as expected.
#[test]
fn a_plan_after_the_fallback() {
    let m = Materials::new();
    let book = Book::month(1);
    let (mut calls, mut honest) = (0, exact());
    let solver: Solver = Box::new(move |horizon| {
        calls += 1;
        if calls == 2 || calls == 3 { Err("no answer".into()) } else { honest(horizon) }
    });
    let mut manager = Manager::new(&book, solver);
    play(&mut runner(&m, severe(0)), &mut manager, 10).unwrap();
    let days = |wanted: fn(&desk::Midnight) -> bool| manager.midnights.iter().filter(|note| wanted(note)).map(|note| note.day).collect::<Vec<_>>();
    assert_eq!(days(|note| note.made_today), [0, 7]);
    assert_eq!(days(|note| note.rejected.is_some()), [5, 6]);
    let rate = |day| {
        let order = manager.sent.iter().find(|sent| sent.day == day && sent.seat == planner()).unwrap();
        order.what.rsplit(' ').next().unwrap().parse::<u64>().unwrap()
    };
    assert!(rate(4) > FULL_RATE, "the last order ran much faster than the fallback: {}", rate(4));
    for note in &manager.midnights {
        assert_eq!(note.contradicted, None, "{note:?}");
        for (seen, expected) in note.stocks.iter().zip(note.expected.into_iter().flatten()) {
            assert!((seen - expected).abs() < 1_000, "{note:?}");
        }
    }
    assert!(manager.midnights[8].expected.is_some());
}

/// The scheduler may not read tank 3, so its port refuses every lift that cites the gauge there. The lift from tank 4 goes out under the
/// same number, and its answer is its own.
#[test]
fn a_refused_move_keeps_its_refusal() {
    let m = Materials::new();
    let book = Book::month(1);
    let mut world = ProvisionalRunner::new(|id| {
        let mut opening = opened(&m, &severe(0), id)?;
        opening.channels.iter_mut().find(|known| known.channel == channel(3))?.access = AccessClass::SeatRestricted([planner()].into());
        Some(opening)
    });
    let mut manager = Manager::new(&book, exact());
    play(&mut world, &mut manager, 6).unwrap();
    let lifts = |stock| manager.sent.iter().filter(move |sent| sent.lift.is_some_and(|(from, _)| from == stock)).collect::<Vec<_>>();
    let (product, residue) = (lifts(2), lifts(3));
    assert!(product.iter().all(|sent| matches!(sent.verdict, Some(Verdict::Refused { code: 510, .. }))), "{product:?}");
    assert!(residue.iter().all(|sent| matches!(sent.verdict, Some(Verdict::Applied(_)))), "{residue:?}");
    assert!(product.iter().any(|one| residue.iter().any(|other| (one.day, one.index) == (other.day, other.index))), "one day has both");
}

/// The scope takes no order that a plan needs, so the world refuses them all. None was ever installed, so none is ever replaced.
#[test]
fn a_refused_order_is_not_replaced() {
    let m = Materials::new();
    let book = Book::month(1);
    let mut world = ProvisionalRunner::new(|id| opening_of(&m, id, &severe(0)));
    let mut manager = Manager::new(&book, exact());
    world.open(&season(), BranchId(0)).unwrap();
    let mut orders = 0;
    while orders < 4 {
        world.advance_to_next_wake(&BUDGET).unwrap();
        let mut ports = world.ports().unwrap();
        manager.turn(&mut ports).unwrap();
        for mv in ports.iter().flat_map(|port| port.moves()) {
            if let AgentMove::Order(order) = mv {
                assert!(matches!(order, StandingOrderOp::Install(_)), "{order:?}");
                orders += 1;
            }
        }
        world.answer(ports).unwrap();
    }
    let told: Vec<_> = manager.sent.iter().filter(|sent| sent.seat == planner() && sent.day < 3).collect();
    assert!(told.len() == 3 && told.iter().all(|sent| matches!(sent.verdict, Some(Verdict::Refused { .. }))), "{told:?}");
}

/// On day 1 the planner's port is full before the order comes, so the port refuses it and the world never hears of it. The order of day 0
/// stays the one that is installed, and the order of day 2 is taken.
#[test]
fn an_order_that_its_port_refuses_was_never_given() {
    let m = Materials::new();
    let book = Book::month(1);
    let mut world = runner(&m, severe(0));
    let mut manager = Manager::new(&book, exact());
    world.open(&season(), BranchId(0)).unwrap();
    loop {
        let now = world.advance_to_next_wake(&BUDGET).unwrap().t;
        if now.0 > 3 * DAY_NS {
            break;
        }
        let mut ports = world.ports().unwrap();
        if now.0 == DAY_NS {
            let port = ports.iter_mut().find(|port| *port.message().wake.seat() == planner()).unwrap();
            while port.apply_checked(&planner(), abstain(None)).is_ok() {}
        }
        manager.turn(&mut ports).unwrap();
        world.answer(ports).unwrap();
    }
    let orders: Vec<_> = manager.sent.iter().filter(|sent| sent.seat == planner() && sent.day < 3).collect();
    let [first, second, third] = orders[..] else { panic!("{orders:?}") };
    assert!(matches!(first.verdict, Some(Verdict::Applied(_))), "{first:?}");
    assert!(matches!(second.verdict, Some(Verdict::Refused { .. })), "{second:?}");
    assert!(matches!(third.verdict, Some(Verdict::Applied(_))), "{third:?}");
    // What the world was sent on day 2 does not name the order that it never got.
    let sent = world.world().unwrap().driver().moves().into_iter().filter(|sent| sent.at.0 == 2 * DAY_NS);
    let ops: Vec<_> = sent.filter_map(|sent| if let AgentMove::Order(op) = &sent.mv { Some(op) } else { None }).collect();
    assert_eq!(ops.len(), 1);
    if let StandingOrderOp::Replace { supersedes, .. } = ops[0] {
        assert!(supersedes.as_str().ends_with("d00"), "{supersedes:?}");
    }
}

/// The gauges are not read at midnight of day 1. The message still has the reading of the evening before, and nobody takes it for a new
/// one: nothing is sent, nothing is expected, and the next reading brings a new plan. Without any gauge there is never a plan.
#[test]
fn a_silent_gauge_is_not_an_empty_tank() {
    let m = Materials::new();
    let book = Book::month(1);
    let month = |gauges: Gauges| {
        let mut manager = Manager::new(&book, exact());
        play(&mut runner(&m, Secret { gauges, ..severe(0) }), &mut manager, 6).unwrap();
        manager
    };
    let manager = month(Gauges::Missing(Arc::new(vec![4])));
    let silent = &manager.midnights[1];
    assert_eq!((silent.rejected.as_deref(), silent.withdrawn, silent.today), (Some("a gauge is silent"), 4, None), "{silent:?}");
    assert!(silent.observations.is_empty() && manager.sent.iter().all(|sent| sent.day != 1));
    let made: Vec<_> = manager.midnights.iter().filter(|note| note.made_today).map(|note| note.day).collect();
    assert_eq!(made, [0, 2]);
    for note in &manager.midnights {
        assert_eq!((note.contradicted, note.expected.is_some()), (None, note.day > 2), "{note:?}");
    }
    let blind = month(Gauges::Off);
    assert!(blind.sent.is_empty() && blind.midnights.iter().all(|note| note.plan.is_none() && note.rejected.is_some()));
}

/// Product that is on hand on day 1 brings a hundred times its price, and there is room for 758,500 mg of it. A plan counts yields in
/// thousandths, so a thousand grams of oil make 760,000 as naphtha and 757,000 as distillate. Nothing sells after day 1, so oil that is
/// saved for later is worth nothing, and residue brings money until then: the plan runs all thousand, half of it in each mode. An order
/// runs one mode, so that plan is not played on: day 1 has a new one, and no gauge had to object.
#[test]
fn a_day_in_two_modes_is_not_played_on() {
    let m = Materials::new();
    let mut book = Book::month(1);
    (book.most_run, book.full[2]) = (1_000_000, 758_500 + book.spare[2]);
    book.prices.iter_mut().for_each(|day| (day[0], day[1]) = (0, 0));
    book.prices[1][2] *= 100;
    book.prices[2..].fill([0; 4]);
    let mut manager = Manager::new(&book, exact());
    play(&mut runner(&m, severe(0)), &mut manager, 3).unwrap();
    let [first, second, ..] = &manager.midnights[..] else { panic!() };
    assert_eq!(first.today.unwrap().run, [500_000, 500_000]);
    assert!(second.made_today && second.contradicted.is_none() && second.withdrawn == 4, "{second:?}");
}

/// Of all the oil 0.3% comes out as product and not as residue: 4.9 g on a day at the top rate. No single day shows it (6 g would), and
/// the days of one plan together do.
#[test]
fn small_errors_add_up() {
    let m = Materials::new();
    let book = Book::month(1);
    let mut manager = Manager::new(&book, exact());
    play(&mut runner(&m, severe(15)), &mut manager, 30).unwrap();
    let limit = |k: usize| book.full[k] / 200;
    let found = manager.midnights.iter().find(|note| note.contradicted.is_some()).expect("found in the end");
    let k = found.contradicted.unwrap() - 1;
    assert!(found.made_today && found.drift[k].abs() > limit(k));
    for note in &manager.midnights {
        for (k, (seen, expected)) in note.stocks.iter().zip(note.expected.into_iter().flatten()).enumerate() {
            assert!((seen - expected).abs() < limit(k), "one day shows it: {note:?}");
        }
    }
}

/// The book announces hydrogen that cannot fit, and a plan can leave only oil on the ship. The report names the rows that rule out every
/// plan, and nothing is sent. The cargo never comes, so on the next day there is a plan again.
#[test]
fn no_plan_names_its_reason() {
    let m = Materials::new();
    let mut book = Book::month(1);
    book.cargoes[0] = (1, [0, 3_500_000]);
    let mut manager = Manager::new(&book, exact());
    play(&mut runner(&m, severe(0)), &mut manager, 2).unwrap();
    let why = manager.midnights[0].rejected.as_ref().expect("no plan");
    assert!(why.contains("Infeasible") && why.contains("0.balance.hydrogen"), "{why}");
    assert_eq!(manager.midnights[0].plan, None);
    assert!(manager.midnights[1].made_today);
    assert!(manager.sent.iter().all(|sent| sent.day == 1) && !manager.sent.is_empty());
}

/// The manager plays the same, move for move, whatever the tanks really hold, if the gauges say the same.
#[test]
fn inputs_are_observations_only() {
    let m = Materials::new();
    let book = Book::month(1);
    let month = |secret: Secret| {
        let mut manager = Manager::new(&book, exact());
        let mut runner = runner(&m, secret);
        play(&mut runner, &mut manager, 10).unwrap();
        let held = [1, 2, 3, 4].map(|number| mass(runner.world().unwrap().state(), number));
        (format!("{:?} {:?}", manager.midnights, manager.sent), manager, held)
    };
    let (_, first, _) = month(severe(0));
    // Four readings a day. The manager plans at midnight, so the other three may say anything.
    let milligram = 1_000_000_000_000;
    let mut tape: Vec<_> = first.midnights.iter().flat_map(|note| [note.stocks.map(|mg| mg * milligram); 4]).collect();
    tape.extend([tape[tape.len() - 1]; 120]);
    let taped = |secret: Secret| Secret { gauges: Gauges::Taped(Arc::new(tape.clone())), ..secret };
    let (usual, manager, held) = month(taped(severe(0)));
    assert_eq!(manager.midnights.iter().filter(|note| note.made_today).count(), 2);
    let others = [
        severe(700).with("tank-1/oil-umol", 9_000_000).with("tank-3/naphtha-umol", 700_000),
        severe(0).with("cargo-1/oil-umol", 5_000_000).with("cargo-2/hydrogen-umol", 20_000_000),
        severe(300).with("tank-2/hydrogen-umol", 40_000_000).with("unit/heat-j-per-hour", 40_000_000),
    ];
    for secret in others {
        let (other, _, really) = month(taped(secret));
        assert_ne!(held, really, "the tanks hold something else");
        assert_eq!(usual, other);
    }
    // Without the tape the same worlds do change its mind: the test can see a difference.
    assert_ne!(month(severe(700)).0, month(severe(0)).0);
}

/// A lift takes what was asked, or all that is there. The answer does not say which.
#[test]
fn a_lift_takes_what_is_there() {
    let m = Materials::new();
    let verdicts = [(3_u8, 100_000_u64), (3, u64::MAX), (4, 0), (1, 100_000)].map(|(tank, milligrams)| {
        let mut runner = runner(&m, severe(0));
        runner.open(&season(), BranchId(0)).unwrap();
        assert_eq!(runner.advance_to_next_wake(&BUDGET).unwrap().t, SimTimeNs(0));
        let ports = runner.ports().unwrap();
        runner.answer(ports).unwrap();
        let at = SimTimeNs(12 * HOUR_NS);
        assert_eq!(runner.advance_to_next_wake(&BUDGET).unwrap().t, at);
        let before = mass(runner.world().unwrap().state(), tank);
        let mut ports = runner.ports().unwrap();
        let bytes = [&[tank][..], &milligrams.to_le_bytes()].concat();
        ports[0].apply_checked(&scheduler(), AgentMove::Decide(card(scheduler(), at, "lift", bytes, &[]))).unwrap();
        runner.answer(ports).unwrap();
        let taken = before - mass(runner.world().unwrap().state(), tank);
        let asked = u128::from(milligrams) * 1_000_000_000_000;
        let expected = if tank == 1 { 0 } else { asked.min(before) };
        // To a micromole of each cut.
        assert!(taken.abs_diff(expected) < 700_000_000_000, "tank {tank}: {taken} of {before} fg, asked for {asked}");
        assert!(tank == 1 || before > 0);
        loop {
            runner.advance_to_next_wake(&BUDGET).unwrap();
            let ports = runner.ports().unwrap();
            if let Some(port) = ports.iter().find(|port| *port.message().wake.seat() == scheduler()) {
                return port.message().answers[0].verdict.clone();
            }
            assert_eq!(ports[0].message().wake.seat(), &planner());
            runner.answer(ports).unwrap();
        }
    });
    let [enough, too_much, nothing, wrong] = verdicts;
    assert!([enough, too_much, nothing].iter().all(|verdict| matches!(verdict, Verdict::Applied(_))));
    let Verdict::Refused { code, reason, .. } = wrong else { panic!("tank 1 is not for sale: {wrong:?}") };
    assert_eq!((code, reason.as_str()), (702, "a lift takes from tank 3 or 4, on a day with a barge"));
}
