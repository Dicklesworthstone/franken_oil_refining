//! RC-11.1: five casts meet the same month.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_casts.rs"]
mod casts;

use casts::money::OFF_GRADE;
use casts::money::desk::season::{BUDGET, CARGOES, DAY_NS, Event, HOUR_NS, Materials, Secret, knobs, season};
use casts::money::desk::{Manager, Stocks, exact, play_watched, runner};
use casts::{
    Cast, FG_IN_A_MG, FIRST_PRICES, Luck, Played, STEPS, STEPS_IN_A_PRICE, at_prices, blind_book, market, outside, pays, play, play_all, play_with_books,
};
use forl_gym_contract::observation_types::{Digest32, SimTimeNs};
use forl_gym_contract::{BranchId, WorldRunner};
use forl_plan::Q;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::OnceLock;

const SEEDS: [u64; 3] = [1, 2, 3];
const DAYS: usize = 30;

/// Three months, each with every cast, on eight workers.
fn played() -> &'static [Played] {
    static PLAYED: OnceLock<Vec<Played>> = OnceLock::new();
    PLAYED.get_or_init(|| play_all(&Materials::new(), &SEEDS, &Cast::ALL, DAYS, 8).unwrap())
}

/// Whatever a cast does, the world writes down the same cargoes, outages and prices. One stream of numbers for all would not do that.
#[test]
fn common_draws() {
    let mut months = BTreeSet::new();
    for rows in played().chunks(Cast::ALL.len()) {
        assert!(rows.iter().all(|row| (row.seed, row.exogenous) == (rows[0].seed, rows[0].exogenous)), "{rows:?}");
        assert_eq!(rows.iter().map(|row| row.season).collect::<BTreeSet<_>>().len(), rows.len(), "every cast ends elsewhere");
        months.insert(rows[0].exogenous);
    }
    assert_eq!(months.len(), SEEDS.len(), "every seed is another month");
    let m = Materials::new();
    let stream = Luck::Stream(Cell::new(1));
    let [first, second] = [Cast::Idle, Cast::Holder].map(|cast| play(&m, 1, cast, &outside(&stream, 6), 6).unwrap().exogenous);
    assert_ne!(first, second, "a shared stream drifts");
}

/// The record holds what came, and not what a cast had room for.
#[test]
fn the_record_is_whole() {
    let mut outages = 0;
    for seed in 1..=40 {
        let month = outside(&Luck::Addressed(seed), DAYS);
        let count = |wanted: fn(&Event) -> bool| month.secret.outside.iter().filter(|(_, event)| wanted(event)).count();
        assert_eq!(count(|event| matches!(event, Event::Quote { .. })), DAYS + 1);
        outages += count(|event| matches!(event, Event::Outage { .. }));
    }
    // One day in ten of 1,200.
    assert!((80..=160).contains(&outages), "{outages}");
    let m = Materials::new();
    let month = outside(&Luck::Addressed(1), DAYS);
    let mut world = runner(&m, month.secret.clone());
    let mut seen = Vec::new();
    let mut idle = Manager::new(&blind_book(), Box::new(|_| Err("no plan".into())));
    play_watched(&mut world, &mut idle, DAYS as i64, &mut |runner| {
        let outside = runner.world().unwrap().driver().plant().outside.clone();
        seen = outside.values().map(|offered| (offered.0, offered.1.clone())).collect();
        Ok(())
    })
    .unwrap();
    for wanted in &month.secret.outside {
        assert!(seen.contains(wanted), "{wanted:?}");
    }
    let cargoes = seen.iter().filter(|(_, event)| matches!(event, Event::Cargo { .. })).count();
    assert_eq!(cargoes, 9);
    assert_eq!(seen.len(), month.secret.outside.len() + cargoes);
}

/// A month in which nobody moves: the oil (fg) that the unit has run by each midnight, and the digest of what came from outside.
fn untouched(m: &Materials, secret: Secret, days: usize) -> (Vec<i128>, Digest32) {
    let mut world = runner(m, secret);
    let (mut ran, mut digest) = (Vec::new(), None);
    let mut idle = Manager::new(&blind_book(), Box::new(|_| Err("no plan".into())));
    play_watched(&mut world, &mut idle, days as i64, &mut |runner| {
        let plant = runner.world().unwrap().driver().plant();
        ran.push(-plant.ran.iter().map(|mode| mode[0]).sum::<i128>());
        digest = Some(plant.exogenous());
        Ok(())
    })
    .unwrap();
    (ran, digest.unwrap())
}
fn hours(hours: i64) -> SimTimeNs {
    SimTimeNs(hours * HOUR_NS)
}

/// An outage takes the feed of just its hours, at whatever hour it begins, also when a price, a reading or a wake comes at the same instant. Of
/// three that overlap, from 6 for 10 hours, from 8 for 2 and from 15 for 3, the unit stands still from 6 to 18. The feed of an hour is made
/// up of whole amounts of its components, so hours differ by some parts in a million.
#[test]
fn an_outage_stops_the_unit() {
    let m = Materials::new();
    let ran = |outages: &[(i64, i64)]| {
        let outages = outages.iter().map(|&(at, length)| (hours(at), Event::Outage { hours: length }));
        let quotes = (0..=2).map(|day| (SimTimeNs(day * DAY_NS), Event::Quote { day: day as u64, prices: FIRST_PRICES }));
        let (ran, _) = untouched(&m, Secret { outside: quotes.chain(outages).collect(), ..Secret::usual() }, 2);
        ran[2] - ran[0]
    };
    let whole = ran(&[]);
    assert!(whole > 0);
    let check = |outages: &[(i64, i64)], lost: i128| {
        let off = (ran(outages) * 48 - whole * (48 - lost)).abs();
        assert!(off * 100_000 < whole, "{outages:?}: {off} of {whole}");
    };
    (0..=24).for_each(|start| check(&[(start, 7)], 7));
    check(&[(6, 10), (8, 2), (15, 3)], 12);
}

/// The digest that the casts are compared by changes with each single thing that comes from outside.
#[test]
fn the_digest_misses_nothing() {
    let m = Materials::new();
    let quote = |price| (SimTimeNs(DAY_NS), Event::Quote { day: 1, prices: [4_600, 20_000, 6_400, price] });
    let month = |at, length, price| Secret { outside: vec![quote(price), (hours(at), Event::Outage { hours: length })], ..Secret::usual() };
    let usual = || month(30, 5, 3_600);
    let less = |name: &str| usual().with(name, usual().get(name) - 1);
    let months = [
        usual(),
        month(31, 5, 3_600),
        month(30, 6, 3_600),
        month(30, 5, 3_601),
        less("cargo-1/oil-umol"),
        less("cargo-1/hydrogen-umol"),
        usual().with("cargo-1/delay-minutes", 1),
    ];
    let count = months.len();
    let digests: BTreeSet<_> = months.into_iter().map(|secret| untouched(&m, secret, 4).1).collect();
    assert_eq!(digests.len(), count);
}

/// Each draw is one of its own. In 40 months no price goes with another one, with its own day before or with the next seed's, and lots,
/// delays and outages use all of their ranges.
#[test]
fn every_draw_is_its_own() {
    let paths: Vec<_> = (1..=40).map(|seed| market(&Luck::Addressed(seed), DAYS)).collect();
    let up = |seed: usize, day: usize, stock: usize| paths[seed][day + 1][stock] > paths[seed][day][stock];
    // Of all pairs of steps, how many go the same way. Half of them would, if they had nothing to do with each other.
    let half = |what: &str, pairs: Vec<bool>| {
        let (same, all) = (pairs.iter().filter(|same| **same).count(), pairs.len());
        assert!(all > 1_000 && (40 * all..60 * all).contains(&(100 * same)), "{what}: {same} of {all}");
    };
    let each = |seeds: usize, days: usize| (0..seeds).flat_map(move |seed| (0..days).map(move |day| (seed, day)));
    for one in 0..4 {
        half("up", each(40, DAYS).map(|(seed, day)| up(seed, day, one)).collect());
        half("the day before", each(40, DAYS - 1).map(|(seed, day)| up(seed, day, one) == up(seed, day + 1, one)).collect());
        half("the next seed", each(39, DAYS).map(|(seed, day)| up(seed, day, one) == up(seed + 1, day, one)).collect());
        for other in 0..one {
            half("another stock", each(40, DAYS).map(|(seed, day)| up(seed, day, one) == up(seed, day, other)).collect());
        }
    }
    let months: Vec<_> = (1..=40).map(|seed| outside(&Luck::Addressed(seed), DAYS).secret).collect();
    let spread = |what: &str, drawn: Vec<i64>, (least, most): (i64, i64), different: usize| {
        let tenth = (most - least) / 10;
        let (low, high) = (*drawn.iter().min().unwrap(), *drawn.iter().max().unwrap());
        assert!(least <= low && low <= least + tenth && most - tenth <= high && high <= most, "{what}: {low} to {high}");
        let found = drawn.iter().collect::<BTreeSet<_>>().len();
        assert!(found >= different, "{what}: {found} different ones of {}", drawn.len());
    };
    for what in ["oil-umol", "hydrogen-umol", "delay-minutes"] {
        let range = knobs().iter().find(|knob| knob.name == format!("cargo-1/{what}")).unwrap().range;
        let drawn = months.iter().flat_map(|month| (1..=CARGOES).map(move |cargo| month.get(&format!("cargo-{cargo}/{what}"))));
        spread(what, drawn.collect(), range, 180);
    }
    let outages: Vec<_> = months.iter().flat_map(|month| &month.outside).filter_map(|(at, event)| match event {
        Event::Outage { hours } => Some((at.0 / HOUR_NS % 24, *hours)),
        _ => None,
    }).collect();
    spread("start", outages.iter().map(|(start, _)| *start).collect(), (0, 23), 18);
    spread("length", outages.iter().map(|(_, length)| *length).collect(), (6, 24), 15);
}

/// The same cast twice on the same luck: no difference, in no seed, to the last fraction.
#[test]
fn identical_casts_zero() {
    let m = Materials::new();
    let again = play_all(&m, &SEEDS, &Cast::ALL, DAYS, 3).unwrap();
    for (one, other) in played().iter().zip(&again) {
        assert_eq!(one.earned.sub(other.earned).unwrap(), Q::ZERO);
        assert_eq!(one, other);
    }
}

#[test]
fn worker_count() {
    let m = Materials::new();
    let [one, eight] = [1, 8].map(|workers| play_all(&m, &SEEDS, &Cast::ALL, 6, workers).unwrap());
    assert_eq!(one, eight);
    assert_eq!(one.iter().map(|row| (row.seed, row.cast)).collect::<Vec<_>>(), SEEDS.iter().flat_map(|&seed| Cast::ALL.map(|cast| (seed, cast.name()))).collect::<Vec<_>>());
}

/// Tanks that nobody empties fill up, and the month still ends.
#[test]
fn idle_finishes() {
    for row in played() {
        assert_eq!(row.days_closed, DAYS, "{row:?}");
    }
}

/// The steps add up to nothing and are equally likely, because 64 bits hold as many even numbers as odd ones. So the mean of a later
/// price is today's price. Here for all 1,024 ways that ten days can go, in whole numbers.
#[test]
fn prices_have_no_drift() {
    assert_eq!(STEPS.iter().sum::<i128>(), 0);
    assert_eq!(u128::from(u64::MAX) % STEPS.len() as u128, STEPS.len() as u128 - 1);
    let first = FIRST_PRICES;
    for start in first {
        assert_eq!(start % STEPS_IN_A_PRICE, 0, "no step is rounded");
        assert!(start - DAYS as i128 * start / STEPS_IN_A_PRICE > 0, "it cannot reach zero");
        let paths = 1_i128 << 10;
        let end = |path: i128| start + (0..10).map(|day| STEPS[((path >> day) & 1) as usize] * start / STEPS_IN_A_PRICE).sum::<i128>();
        assert_eq!((0..paths).map(end).sum::<i128>(), paths * start);
    }
    // And the list is made of these steps. The price of product that is off grade is a fixed part of the other one, on every day.
    let list = market(&Luck::Addressed(5), DAYS);
    let lines = casts::money::prices(&list, DAYS);
    for line in lines.trade.iter().chain([&lines.opening, &lines.closing]).map(|day| day[2].unwrap()) {
        assert_eq!(line.off * OFF_GRADE.1, line.good * OFF_GRADE.0);
    }
    for days in list.windows(2) {
        for stock in 0..4 {
            assert!(STEPS.contains(&((days[1][stock] - days[0][stock]) * STEPS_IN_A_PRICE / first[stock])));
        }
    }
}

/// Three of the casts trade without looking at prices, so what they earn is linear in them. On a path and on its mirror image, which is as
/// likely, they earn together twice what they earn at prices that never move. For the holder that is exactly nothing. The planner does
/// better than nothing at still prices.
#[test]
fn the_holder_expects_nothing() {
    let m = Materials::new();
    let luck = Luck::Addressed(7);
    let path = market(&luck, DAYS);
    let mirrored: Vec<Stocks> = path.iter().map(|day| std::array::from_fn(|stock| 2 * path[0][stock] - day[stock])).collect();
    let still = vec![path[0]; DAYS + 1];
    let earned = |cast, prices: &[Stocks]| play(&m, 7, cast, &at_prices(&luck, prices.into()), DAYS).unwrap().earned;
    for cast in [Cast::Idle, Cast::Scripted, Cast::Holder] {
        let [one, other, without] = [&path, &mirrored, &still].map(|prices| earned(cast, prices));
        assert_ne!(one, without, "{cast:?}");
        assert_eq!(one.add(other).unwrap(), without.add(without).unwrap(), "{cast:?}");
        assert_eq!(without == Q::ZERO, cast == Cast::Holder, "{cast:?}: {without:?}");
    }
    assert!([Cast::Planner, Cast::Rule].iter().all(|&cast| earned(cast, &still) > Q::ZERO));
}

/// Oil for which there is no room stays on the ship and is not paid for, so nobody has to run at a loss to make room. In this month running
/// loses money on most days of its second half, and the planner once ran 11 kg of oil on them. An order acts from the next full hour on, so the
/// first hour of such a day may still run.
#[test]
fn nobody_runs_at_a_loss_to_make_room() {
    let (m, seed) = (Materials::new(), 91);
    let month = outside(&Luck::Addressed(seed), DAYS);
    for cast in [Cast::Planner, Cast::Rule] {
        let (_, books) = play_with_books(&m, seed, cast, &month, DAYS).unwrap();
        let ran = |day: usize| (0..2).map(|mode| books.midnights[day].ran[mode][0] - books.midnights[day + 1].ran[mode][0]).sum::<i128>() / FG_IN_A_MG;
        let (well, badly): (Vec<_>, Vec<_>) = (0..DAYS).partition(|&day| pays(&month.market[day]));
        let [well, badly] = [well, badly].map(|days| (days.len(), days.into_iter().map(ran).sum::<i128>()));
        assert!(badly.0 >= 8 && badly.1 < 70_000 * badly.0 as i128, "{cast:?}: {badly:?}");
        assert!(well.1 > 800_000 * well.0 as i128 / 2, "{cast:?}: {well:?}");
    }
}

/// By hand: 10,000 parts of oil cost 46,000,000, their hydrogen 4,460,000, and their 2,500 of residue bring 9,000,000. So the 7,603 of product
/// have to bring 41,460,000, and that is 5,453.1 a part. In twelve hours at the top rate the unit runs 811 g of oil and makes 617 g of product.
/// That is the most that a midnight finds, if everything was sold at noon.
#[test]
fn the_rule_is_what_the_card_says() {
    assert!(pays(&[4_600, 20_000, 5_454, 3_600]) && !pays(&[4_600, 20_000, 5_453, 3_600]));
    let (_, books) = play_with_books(&Materials::new(), 91, Cast::Rule, &outside(&Luck::Addressed(91), DAYS), DAYS).unwrap();
    let product = books.midnights.iter().map(|night| night.stocks[2] / FG_IN_A_MG).max().unwrap();
    assert!((400_000..620_000).contains(&product), "{product}");
    let ran = books.midnights.windows(2).map(|night| (night[0].ran[0][0] - night[1].ran[0][0]) / FG_IN_A_MG).max().unwrap();
    assert!(ran > 1_500_000, "{ran}");
}

/// Two months that are the same until midnight of day 9 and have other prices, outages and cargoes after it. Every message of the first nine
/// days is the same to the letter while the planner plays, so nothing that it is told gives the rest away.
#[test]
fn nobody_knows_tomorrow() {
    let m = Materials::new();
    let part = 9 * DAY_NS;
    for (one, two) in [(4, 5), (6, 7)] {
        let [month, later] = [one, two].map(|seed| outside(&Luck::Addressed(seed), 14).secret);
        let mut joined = month.clone();
        joined.outside.retain(|(at, _)| at.0 <= part);
        joined.outside.extend(later.outside.iter().filter(|(at, _)| at.0 > part).cloned());
        for cargo in 4..=CARGOES {
            for what in ["oil-umol", "hydrogen-umol", "delay-minutes"] {
                let name = format!("cargo-{cargo}/{what}");
                joined = joined.with(&name, later.get(&name));
            }
        }
        let [first, second] = [month, joined].map(|secret| {
            let (mut world, mut manager) = (runner(&m, secret), Manager::new(&blind_book(), exact()));
            world.open(&season(), BranchId(0)).unwrap();
            let mut told = Vec::new();
            loop {
                let now = world.advance_to_next_wake(&BUDGET).unwrap().t;
                let mut ports = world.ports().unwrap();
                if ports.is_empty() || now.0 > 14 * DAY_NS {
                    return told;
                }
                told.extend(ports.iter().map(|port| (now, format!("{:?}", port.message()))));
                manager.turn(&mut ports).unwrap();
                world.answer(ports).unwrap();
            }
        });
        let other = first.iter().zip(&second).position(|(one, two)| one != two).expect("the months part");
        assert!(other >= 20 && first[other].0.0 > part, "message {other} at {:?}", first[other].0);
    }
}

/// On every morning the planner makes a new plan, and in the problem that it solves each day to come has the prices of this morning.
#[test]
fn the_planner_expects_todays_prices() {
    assert!(blind_book().prices.iter().all(|day| *day == FIRST_PRICES), "and before the first quote, the opening ones");
    let m = Materials::new();
    let month = outside(&Luck::Addressed(6), 12);
    let asked: Rc<RefCell<Vec<Vec<Stocks>>>> = Rc::default();
    let (seen, mut honest) = (asked.clone(), exact());
    let solver = Box::new(move |horizon: &_| {
        let horizon: &forl_plan::horizon::Horizon = horizon;
        let days = horizon.days.iter().map(|day| &day.marks).chain([&horizon.closing]);
        seen.borrow_mut().push(days.map(|marks| marks[..].try_into().unwrap()).collect());
        honest(horizon)
    });
    let mut manager = Manager::new(&blind_book(), solver);
    play_watched(&mut runner(&m, month.secret.clone()), &mut manager, 12, &mut |_| Ok(())).unwrap();
    let asked = asked.borrow();
    assert_eq!(asked.len(), manager.midnights.len());
    assert!(asked.len() >= 12);
    for (day, prices) in asked.iter().enumerate() {
        assert!(prices.len() > 1 && prices.iter().all(|known| *known == month.market[day]), "day {day}: {prices:?}");
    }
}
