//! RC-31: nobody can earn more than the ceiling, and every season that was played is a point of the problem that proves it.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_ceiling.rs"]
mod ceiling;

use ceiling::casts::money::desk::season::{DAY_NS, Elements, Event, FULL_RATE, HOUR_NS, Materials};
use ceiling::casts::money::desk::season::{abstain, card, half_rate_order, planner, scheduler, weight};
use ceiling::casts::{Books, Cast, FG_IN_A_MG, FIRST_PRICES, Kind, Luck, Outside, Played, at_prices, outside, play_by, play_with_books};
use ceiling::{ACTS, Act, BLOCK, Bounded, HYDROGEN, MOST_AN_HOUR, PARTS, PIVOTS, ROUNDED, Wrong, YIELDS};
use ceiling::{bound, digest, month, problem, shares};
use forl_clock::{ClockName, SimDurationNs, SimTimeNs};
use forl_gym_contract::{ActorPort, AgentMove, StandingOrder, StandingOrderId, StandingOrderOp, WakeTrigger};
use forl_plan::Q;
use forl_world::provisional::SeatPort;
use std::sync::OnceLock;

const DAYS: usize = 12;

struct Season {
    outside: Outside,
    bounded: Bounded,
    casts: Vec<(Played, Books)>,
}

/// Three months of twelve days, each with its ceiling and a season of every cast.
fn seasons() -> &'static [Season] {
    static SEASONS: OnceLock<Vec<Season>> = OnceLock::new();
    SEASONS.get_or_init(|| {
        let m = Materials::new();
        ceiling::casts::each(&[1, 2, 3], 3, |&seed| {
            let outside = outside(&Luck::Addressed(seed), DAYS);
            let bounded = bound(problem(&m, &outside, DAYS).unwrap(), BLOCK, PIVOTS).unwrap();
            let casts = Cast::ALL.map(|cast| play_with_books(&m, seed, cast, &outside, DAYS).unwrap()).into();
            Season { outside, bounded, casts }
        })
    })
}

/// The planner's season of the first month. It runs, buys and sells every day.
fn busy() -> (&'static Season, &'static Played, &'static Books) {
    let season = &seasons()[0];
    let (played, books) = &season.casts[2];
    (season, played, books)
}

/// What each season moved satisfies every row and every range exactly, also where one block hands its stock to the next, and its atoms add up.
#[test]
fn seasons_satisfy_rows() {
    let m = Materials::new();
    for season in seasons() {
        for days in [BLOCK, 5, 1] {
            let bounded = bound(season.bounded.horizon.clone(), days, PIVOTS).unwrap();
            assert_eq!(bounded.ceiling.blocks.len(), DAYS.div_ceil(days));
            for (played, books) in &season.casts {
                assert_eq!(bounded.holds(&m, books, played.earned), Ok(()), "{} in seed {}", played.cast, played.seed);
                assert!(played.earned < bounded.earned(books).unwrap(), "{} in seed {}", played.cast, played.seed);
            }
        }
        for (played, books) in &season.casts {
            rounds_no_more_than_it_settles(&m, &season.bounded, played, books);
            assert!(settled(books).iter().all(|&times| times <= 25), "{} in seed {}: {:?}", played.cast, played.seed, settled(books));
        }
    }
}

/// How often each day was settled.
fn settled(books: &Books) -> Vec<u64> {
    books.midnights.windows(2).map(|day| day[1].settled - day[0].settled).collect()
}

/// The season fits a problem that allows for exactly as much rounding as goes with the times that it was settled, and those are no more than
/// the month's own problem allows for.
fn rounds_no_more_than_it_settles(m: &Materials, bounded: &Bounded, played: &Played, books: &Books) {
    let times = i128::from(settled(books).iter().sum::<u64>());
    assert!(ROUNDED * times <= bounded.horizon.opening[4], "settled {times} times: {:?}", settled(books));
    let mut horizon = bounded.horizon.clone();
    horizon.opening[4] = ROUNDED * times;
    let exact = bound(horizon, BLOCK, PIVOTS).unwrap();
    assert_eq!(exact.holds(m, books, played.earned), Ok(()), "{} in seed {}, settled {times} times", played.cast, played.seed);
}

/// The rows' money is what was booked, to the last fraction. Something sold twice is caught, although such a season stays far below the
/// ceiling: in the money if only the book has it twice, and in the tank's balance if the delivery notes do.
#[test]
fn objective_equals_booked() {
    let (season, played, books) = busy();
    let sale = books.loaded.iter().filter(|note| note.tank == 3 && note.on_grade).min_by_key(|note| note.mass_fg).unwrap();
    let day = sale.at.0 / DAY_NS;
    let price = season.outside.market[day as usize][2];
    let twice = played.earned.add(Q::new(sale.mass_fg as i128 * price, FG_IN_A_MG).unwrap()).unwrap();
    assert!(twice < season.bounded.earned(books).unwrap());
    assert_eq!(season.bounded.rows_hold(books, twice), Err(Wrong::Money { flows: played.earned, booked: twice }));
    let mut noted = books.clone();
    noted.loaded.push(*sale);
    match season.bounded.rows_hold(&noted, twice) {
        Err(Wrong::Row(row, _)) => assert_eq!(row, format!("{day}.balance.product")),
        other => panic!("{other:?}"),
    }
    let atom = played.earned.add(Q::new(1, FG_IN_A_MG).unwrap()).unwrap();
    assert!(matches!(season.bounded.rows_hold(books, atom), Err(Wrong::Money { .. })));
}

/// Carbon that became hydrogen of the same weight. The solver's rows count mass and see nothing. The atoms do.
#[test]
fn one_element_changed_at_equal_mass() {
    let m = Materials::new();
    let one = |element: usize| {
        let mut one = Elements(vec![0; 120]);
        one.0[element] = 1;
        one.mass_fg(&m)
    };
    let (hydrogen, carbon) = (one(1), one(6));
    let (season, played, books) = busy();
    // What has been sold by every midnight, what left as gas, what came in, and what is there.
    for account in [2, 1, 0, 3] {
        let mut changed = books.clone();
        for midnight in &mut changed.midnights[5..] {
            midnight.elements[account].0[6] -= hydrogen;
            midnight.elements[account].0[1] += carbon;
        }
        assert_eq!(season.bounded.rows_hold(&changed, played.earned), Ok(()));
        match season.bounded.holds(&m, &changed, played.earned) {
            Err(Wrong::Atoms { midnight: 5, element: 1, missing }) => assert_eq!(missing.abs(), carbon),
            other => panic!("{other:?}"),
        }
    }
    let mut lighter = books.clone();
    let last = lighter.midnights.last_mut().unwrap();
    (last.elements[3].0[6], last.elements[2].0[6]) = (last.elements[3].0[6] - 1, last.elements[2].0[6] + 1);
    assert!(matches!(season.bounded.holds(&m, &lighter, played.earned), Err(Wrong::Mass { midnight: DAYS, what: "sales", .. })));
}

/// If the problem knew less product than the unit makes, its ceiling would be wrong. The first season that runs shows it: what it makes beyond
/// the limit uses up the rounding of the whole month within days.
#[test]
fn a_yield_limit_too_low_is_caught() {
    let (season, played, books) = busy();
    let mut horizon = season.bounded.horizon.clone();
    for run in &mut horizon.activities[..2] {
        let product = &mut run.yields[0];
        let less = |q: Q| q.sub(Q::new(10, PARTS).unwrap()).unwrap();
        (product.low, product.nominal, product.high) = (less(product.low), less(product.nominal), less(product.high));
        let gas = &mut run.yields[2];
        gas.high = gas.high.add(Q::new(10, PARTS).unwrap()).unwrap();
    }
    let low = bound(horizon, BLOCK, PIVOTS).unwrap();
    assert!(low.ceiling.bound < season.bounded.ceiling.bound);
    assert!(played.earned < low.earned(books).unwrap(), "the season alone does not show it");
    match low.rows_hold(books, played.earned) {
        Err(Wrong::Range(column, _)) => assert!(column.ends_with(".gain-product") || column.ends_with(".stock.rounding"), "{column}"),
        other => panic!("{other:?}"),
    }
}

/// Two days at prices that do not move, without cargo or outage. Worked out on paper: there is time for all the oil and hydrogen for all of
/// it, and each milligram is worth most as naphtha. It gives at most 0.7604 of product. Product and residue are at most 1.0221 less 0.0117 of
/// gas, which leaves 0.2500 for the residue. So a milligram brings 0.7604 x 6500 + 0.25 x 3600 = 5842.6, and saves its share of the hydrogen
/// only if it does not run: 0.0221 x 20000 = 442, and 4600 for itself. Running earns 800.6. On top comes what rounding can add: two milligrams
/// of product, the dearest thing that a whole milligram can become, for each of 24 times a day and for both ends of 100 orders.
#[test]
fn hand_case_exact() {
    let m = Materials::new();
    let mut outside = at_prices(&Luck::Addressed(1), vec![FIRST_PRICES; 3]);
    outside.secret.outside.retain(|(_, event)| matches!(event, Event::Quote { .. }));
    let horizon = problem(&m, &outside, 2).unwrap();
    let [oil, hydrogen] = [horizon.opening[0], horizon.opening[1]];
    assert!(oil < 48 * MOST_AN_HOUR && oil * HYDROGEN[0] < hydrogen * PARTS);
    let rounded = 2 * (2 * 24 + 2 * 100) * 6_500;
    let by_hand = Q::new(oil * 58_426 - oil * 4_420, 10).unwrap().add(Q::integer(hydrogen * 20_000 + rounded)).unwrap();
    let bounded = bound(horizon, BLOCK, PIVOTS).unwrap();
    assert_eq!(bounded.ceiling.bound, by_hand.ceil());

    // The best that the plant itself can do is the same: full rate from the first hour. The tank must be emptied once, or the unit stops.
    let mut turns = |ports: &mut [SeatPort]| {
        for port in ports {
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            let mv = match at.0 {
                0 if seat == planner() => Some(card(seat.clone(), at, "set-rate", (2 * FULL_RATE).to_le_bytes().into(), &[])),
                DAY_NS if seat == scheduler() => {
                    Some(card(seat.clone(), at, "lift", [&[3][..], &2_000_000_u64.to_le_bytes()].concat(), &[]))
                }
                _ => None,
            };
            port.apply_checked(&seat, mv.map_or(abstain(None), AgentMove::Decide)).map_err(|refusal| refusal.to_string())?;
        }
        Ok(())
    };
    let (played, books) = play_by(&m, 0, "by hand", &outside, 2, &mut turns).unwrap();
    assert_eq!(bounded.holds(&m, &books, played.earned), Ok(()));
    let left = books.midnights[2].stocks[0];
    assert!(left < FG_IN_A_MG * 1_000, "all oil has run: {left} fg are left");
    let [most, best] = [bounded.earned(&books).unwrap(), played.earned].map(|earned| earned.num() as f64 / earned.den() as f64 / 1e8);
    println!("two days by hand: ceiling {most:.4} cents, the best real two days {best:.4}, {:.4} apart", most - best);
    assert!(best < most && most - best < 0.2, "{best} of {most}");
}

/// A solver that is stopped early leaves its block in smaller pieces. The ceiling gets looser and still covers every season.
#[test]
fn early_stop_is_looser_not_lower() {
    let m = Materials::new();
    for season in seasons() {
        let needed = season.bounded.ceiling.blocks.iter().map(|block| block.attempt.pivots).max().unwrap();
        let mut last = season.bounded.ceiling.bound;
        for pivots in [needed - 1, needed / 4] {
            let early = bound(season.bounded.horizon.clone(), BLOCK, pivots).unwrap();
            assert!(!early.ceiling.split.is_empty() && early.ceiling.bound >= season.bounded.ceiling.bound, "{pivots} of {needed}");
            assert_ne!(early.multipliers, season.bounded.multipliers);
            for (played, books) in &season.casts {
                assert_eq!(early.holds(&m, books, played.earned), Ok(()));
            }
            last = last.max(early.ceiling.bound);
        }
        assert!(last > season.bounded.ceiling.bound, "stopping early costs something");
        assert!(bound(season.bounded.horizon.clone(), BLOCK, 1).is_err(), "no work, no ceiling");
    }
}

/// If something can be made from nothing and sold without end, there is no ceiling, and nobody makes one up.
#[test]
fn unbounded_gives_no_ceiling() {
    let mut horizon = seasons()[0].bounded.horizon.clone();
    let place = |name: &str| horizon.activities.iter().position(|act| act.name == name).unwrap();
    let [gain, sell] = ["gain-residue", "sell-residue"].map(place);
    horizon.activities[gain].feed = None;
    for act in [gain, sell] {
        horizon.days[4].offers[act].maximum = None;
    }
    let why = bound(horizon, BLOCK, PIVOTS).err().unwrap();
    assert!(why.contains("NoBound") && why.contains("Unbounded"), "{why}");
}

/// The problem knows when the unit is down, when each cargo comes and what everything costs on each day. A problem that forgot an outage
/// would still have a ceiling, and a worse one.
#[test]
fn the_problem_knows_the_month() {
    let m = Materials::new();
    // Prices that tell the days apart.
    let market: Vec<_> = (0..=6).map(|day| FIRST_PRICES.map(|price| price + day)).collect();
    let mut outside = at_prices(&Luck::Addressed(1), market.clone());
    outside.secret.outside.retain(|(_, event)| matches!(event, Event::Quote { .. }));
    // Down from 20:00 on day 1 for 30 hours. Two hours of that overlap with a second outage.
    for (hour, hours) in [(44, 30), (72, 4)] {
        outside.secret.outside.push((SimTimeNs(hour * DAY_NS / 24), Event::Outage { hours }));
    }
    outside.secret = outside.secret.with("cargo-1/delay-minutes", 600).with("cargo-1/oil-umol", 5_000_000);
    let horizon = problem(&m, &outside, 6).unwrap();
    let hours: Vec<_> = horizon.days.iter().map(|day| day.limits[0] / MOST_AN_HOUR).collect();
    assert_eq!(hours, [24, 20, 0, 20, 24, 24]);
    let offer = |day: usize, act: Act| &horizon.days[day].offers[ACTS.iter().position(|&one| one == act).unwrap()];
    let lot = |day: usize| offer(day, Act::Land(0)).maximum.unwrap();
    let grams = weight(&m, &m.oil(5_000_000)) / FG_IN_A_MG;
    assert_eq!([0, 1, 2, 3, 4, 5].map(lot), [0, 0, 0, grams + 1, 0, 0]);
    for (day, prices) in market.iter().take(6).enumerate() {
        let [oil, gas, product, residue] = *prices;
        let [landed, sold] = [[Act::Land(0), Act::Land(1)], [Act::Sell(2), Act::Sell(3)]].map(|acts| acts.map(|act| offer(day, act).profit));
        assert_eq!((landed, sold), ([-oil, -gas], [product, residue]), "day {day}");
        assert_eq!(offer(day, Act::SellOff).profit, product * 4 / 5);
    }
    assert_eq!((horizon.closing, offer(5, Act::CloseOff).profit), ([&market[6][..], &[0]].concat(), market[6][2] * 4 / 5));
    // A cargo that lands between two hours has the month settled once more.
    assert_eq!(horizon.opening[4], ROUNDED * (24 * 6 + 2 * 100));
    outside.secret = outside.secret.with("cargo-1/delay-minutes", 601);
    assert_eq!(problem(&m, &outside, 6).unwrap().opening[4], ROUNDED * (24 * 6 + 1 + 2 * 100));
}

/// The digest of the multipliers covers both parts of each fraction.
#[test]
fn the_digest_covers_whole_fractions() {
    let of = |parts: &[(i128, i128)]| digest(parts.iter().map(|&(num, den)| Q::new(num, den).unwrap()).collect::<Vec<_>>().iter());
    let all = [of(&[(1, 2)]), of(&[(1, 3)]), of(&[(2, 3)]), of(&[(1, 2), (1, 3)]), of(&[(1, 3), (1, 2)])];
    for (k, one) in all.iter().enumerate() {
        assert!(all[k + 1..].iter().all(|other| other != one));
    }
}

/// The limits of the yields belong to one plant. Another one gets no ceiling, rather than a wrong one.
#[test]
fn another_plant_gets_no_ceiling() {
    let m = Materials::new();
    for (what, value) in [("unit/severity-per-mille", 400), ("tank-1/extra-sulfur-umol", 1)] {
        let mut other = outside(&Luck::Addressed(1), DAYS);
        other.secret = other.secret.with(what, value);
        let why = problem(&m, &other, DAYS).err().unwrap();
        assert!(why.contains(what), "{why}");
    }
    // The problem knows only whole hours without the unit.
    let mut other = outside(&Luck::Addressed(1), DAYS);
    other.secret.outside.push((SimTimeNs(DAY_NS + HOUR_NS / 2), Event::Outage { hours: 3 }));
    let why = problem(&m, &other, DAYS).err().unwrap();
    assert!(why.contains("full hour"), "{why}");
}

/// Splitmix64.
fn dice(mut state: u64) -> impl FnMut(u64) -> u64 {
    move |most| {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % most
    }
}

/// The k-th order. It asks to be renewed at one time and ends at another, wakes the planner at the first or at the second, and replaces an
/// earlier one if that still holds. The world takes no order that wakes nobody.
fn order(k: usize, [renew, end]: [i64; 2], wakes_early: bool, replaces: Option<usize>) -> AgentMove {
    let id = |k: usize| StandingOrderId::parse(&format!("odd-{k}")).unwrap();
    let at_the_end = WakeTrigger::OrderFallbackFired { order: id(k), infeasible: false };
    let wake = if wakes_early { WakeTrigger::OrderExpiring { order: id(k) } } else { at_the_end };
    let next = StandingOrder {
        id: id(k),
        renew_lead_ns: SimDurationNs(end - renew),
        escalate_when: vec![wake],
        ..half_rate_order(SimTimeNs(end))
    };
    AgentMove::Order(replaces.map_or(StandingOrderOp::Install(next.clone()), |old| StandingOrderOp::Replace { supersedes: id(old), next }))
}

/// A manager that has the month settled as often as it can. Each time that it wakes on the second day it gives an order that soon wakes it again
/// and ends later that day. Both cut the day, although the next order replaces this one. It always tries a second order as well, and the world
/// drops that: only one move at an instant gets the unit. So all but two of the times that the problem allows are used.
#[test]
fn orders_cannot_cut_a_day_more_often() {
    let m = Materials::new();
    for seed in [1, 2, 3] {
        let outside = outside(&Luck::Addressed(seed), 3);
        let bounded = bound(problem(&m, &outside, 3).unwrap(), BLOCK, PIVOTS).unwrap();
        let (mut roll, mut wakes) = (dice(seed), 0);
        let mut turns = |ports: &mut [SeatPort]| {
            for port in ports {
                let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at().0);
                let end_of_day = 2 * DAY_NS;
                // Beyond the hundred wakes that a season pays for, a wake takes only an abstention.
                let paid = port.message().access.economic_allowed();
                if seat != planner() || !paid || !(DAY_NS..end_of_day - HOUR_NS / 2).contains(&at) {
                    port.apply_checked(&seat, abstain(None)).map_err(|refusal| refusal.to_string())?;
                    continue;
                }
                let mut later = |from: i64| from + 1 + roll((end_of_day - from - 2) as u64) as i64;
                let soon = at + 14 * HOUR_NS / 60 + 1;
                // The order of the last wake has an even number.
                let mut give = |k: usize, renew: i64, replaces: Option<usize>| {
                    port.apply_checked(&seat, order(k, [renew, later(renew)], true, replaces)).map_err(|refusal| refusal.to_string())
                };
                give(2 * wakes, soon, (2 * wakes).checked_sub(2))?;
                give(2 * wakes + 1, soon + 7, Some(2 * wakes))?;
                wakes += 1;
            }
            Ok(())
        };
        let (played, books) = play_by(&m, seed, "many orders", &outside, 3, &mut turns).unwrap();
        assert_eq!(bounded.holds(&m, &books, played.earned), Ok(()), "seed {seed}");
        assert!(played.earned < bounded.earned(&books).unwrap(), "seed {seed}");
        rounds_no_more_than_it_settles(&m, &bounded, &played, &books);
        let (times, room) = (settled(&books), bounded.horizon.opening[4] / ROUNDED);
        println!("seed {seed}: orders at {wakes} wakes, settled {times:?} times, room for {room}");
        assert_eq!(times[1], 24 + 2 * wakes as u64, "seed {seed}");
        assert!(room - i128::from(times.iter().sum::<u64>()) < 3, "seed {seed}: {times:?}, room for {room}");
    }
}

/// A manager that never touches the rate has every hour rounded the same way, so nothing evens out. The four rates differ in what a half and a
/// quarter of them leave over.
#[test]
fn one_odd_rate_all_month() {
    let m = Materials::new();
    let rates: Vec<u64> = [0, 1_000].into_iter().flat_map(|k| (1..=4).map(move |left| 4 * k + left)).collect();
    ceiling::casts::each(&rates, 4, |&rate| {
        let outside = outside(&Luck::Addressed(rate), DAYS);
        let bounded = bound(problem(&m, &outside, DAYS).unwrap(), BLOCK, PIVOTS).unwrap();
        let mut turns = |ports: &mut [SeatPort]| {
            for port in ports {
                let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
                let mv = if seat == planner() && at.0 == 0 {
                    AgentMove::Decide(card(seat.clone(), at, "set-rate", rate.to_le_bytes().into(), &[]))
                } else {
                    abstain(None)
                };
                port.apply_checked(&seat, mv).map_err(|refusal| refusal.to_string())?;
            }
            Ok(())
        };
        let (played, books) = play_by(&m, rate, "one rate", &outside, DAYS, &mut turns).unwrap();
        assert!(books.midnights[DAYS].ran.iter().any(|mode| mode[0] < 0), "it ran at {rate}");
        assert_eq!(bounded.holds(&m, &books, played.earned), Ok(()), "rate {rate}");
        rounds_no_more_than_it_settles(&m, &bounded, &played, &books);
    });
}

/// Managers that do anything they are allowed to, up to every hour: any rate from almost nothing to the highest, either mode, and loads and
/// ships of any size from both tanks. Every second one also gives standing orders, which end and wake it at any nanosecond. The limits are not
/// cut to fit the casts.
#[test]
fn any_manager_satisfies_rows() {
    let m = Materials::new();
    let seeds: Vec<u64> = (101..=124).collect();
    let seen = ceiling::casts::each(&seeds, 8, |&seed| {
        let outside = outside(&Luck::Addressed(seed), DAYS);
        let bounded = bound(problem(&m, &outside, DAYS).unwrap(), BLOCK, PIVOTS).unwrap();
        let mut roll = dice(seed);
        let (mut wakes, mut odd, mut orders, mut holds_until) = (0, 0, 0, 0);
        let mut turns = |ports: &mut [SeatPort]| {
            for port in ports {
                let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
                wakes += 1;
                odd += usize::from(at.0 % HOUR_NS != 0);
                if seat == planner() && seed % 2 == 0 && roll(3) == 0 {
                    let end = at.0 + 2 + roll(DAY_NS as u64) as i64;
                    let renew = at.0 + 1 + roll((end - at.0 - 1) as u64) as i64;
                    let last = (at.0 < holds_until).then(|| orders - 1);
                    let _ = port.apply_checked(&seat, order(orders, [renew, end], roll(2) == 0, last));
                    holds_until = end;
                    orders += 1;
                    continue;
                }
                let (verb, bytes) = if seat == planner() {
                    let any = roll(2 * FULL_RATE + 1);
                    let rate = [0, 1, 7, any, any, 2 * FULL_RATE, 2 * FULL_RATE][roll(7) as usize];
                    if roll(3) == 0 { ("set-mode", vec![roll(2) as u8]) } else { ("set-rate", rate.to_le_bytes().into()) }
                } else {
                    let tank = 3 + roll(2) as u8;
                    let any = [1, roll(100_000), roll(3_000_000)][roll(3) as usize];
                    if roll(2) == 0 { ("ship", vec![tank, 1 + roll(4) as u8]) } else { ("lift", [&[tank][..], &any.to_le_bytes()].concat()) }
                };
                // Moves that a port refuses do not count, and an empty tank is no reason to stop.
                let _ = port.apply_checked(&seat, AgentMove::Decide(card(seat.clone(), at, verb, bytes, &[])));
                if seat == planner() && roll(4) > 0 {
                    let _ = port.apply_checked(&seat, abstain(Some(WakeTrigger::Clock(ClockName::parse("hour").unwrap()))));
                }
            }
            Ok(())
        };
        let (played, books) = play_by(&m, seed, "anything", &outside, DAYS, &mut turns).unwrap();
        assert_eq!(bounded.holds(&m, &books, played.earned), Ok(()), "seed {seed}");
        assert!(played.earned < bounded.earned(&books).unwrap(), "seed {seed}");
        let ran = books.midnights[DAYS].ran.map(|mode| mode[0] < 0);
        rounds_no_more_than_it_settles(&m, &bounded, &played, &books);
        (wakes, ran, books.loaded.iter().any(|note| !note.on_grade), books.loaded.len(), odd)
    });
    // They did use their freedom. The routine is 36 wakes.
    assert!(seen.iter().all(|(wakes, ..)| *wakes > 4 * DAYS), "{seen:?}");
    assert!(seen.iter().filter(|(_, ran, ..)| *ran == [true, true]).count() > 12, "{seen:?}");
    assert!(seen.iter().filter(|(.., odd)| *odd > 3).count() > 6, "{seen:?}");
    assert!(seen.iter().any(|(_, _, off_grade, ..)| *off_grade), "{seen:?}");
}

/// A share is a sum over all months divided by a sum over all months, and there is none if idle left nothing to earn.
#[test]
fn shares_are_sums_over_sums() {
    // The ceiling, idle, scripted, planner, holder, rule.
    let rows = [[10.0, 2.0, 4.0, 8.0, 0.0, 9.0], [5.0, 3.0, 3.0, 4.0, 5.0, 4.0]];
    assert_eq!(shares(&rows), Some([0.0, 0.2, 0.7, 0.0, 0.8]));
    assert_eq!(shares(&[[2.0, 2.0, 1.0, 1.0, 1.0, 1.0]]), None);
    assert_eq!(shares(&[]), None);
}

/// What the command prints for a month is what the parts of this test give.
#[test]
fn a_month_has_its_ceiling_and_its_seasons() {
    let found = month(&Materials::new(), Kind::Plain, 2, DAYS);
    let season = &seasons()[1];
    let (most, digest) = found.ceiling.unwrap();
    assert_eq!((most, digest), (season.bounded.earned(&season.casts[0].1).unwrap(), season.bounded.multipliers));
    for (found, (played, _)) in found.seasons.into_iter().zip(&season.casts) {
        let (found, wrong) = found.unwrap();
        assert_eq!((&found, wrong), (played, None));
    }
}

/// The limits follow from the atoms. The oil is C24H50. A half of it takes up six hydrogen atoms and becomes four C6H14, a quarter takes up two and
/// becomes two C12H26, or the other way round. A quarter stays, with all the sulfur, nitrogen, oxygen, metals and ash. Each cargo brings the
/// same few milligrams of those, however small it is, so they are at most ten cargoes' worth in the oil that the tank opens with.
#[test]
fn limits_follow_from_the_chemistry() {
    let m = Materials::new();
    let one = |element: usize| {
        let mut one = Elements(vec![0; 120]);
        one.0[element] = 1;
        one.mass_fg(&m)
    };
    let (h, c) = (one(1), one(6));
    let oil = 24 * c + 50 * h;
    let share = |num: i128, den: i128| Q::new(num, den).unwrap();
    // The other elements, as a part of the oil that comes with them.
    let umol = 1_000_000;
    let other = weight(&m, &m.oil(umol as i64)) - umol * 1000 * oil;
    let opened = weight(&m, &m.oil(8_000_000)) - other;
    let most_other = share(10 * other, opened + 10 * other);
    let nitrogen = weight(&m, &m.gas(umol as i64)) - umol * 1000 * 2 * h;
    let least_gas = 20_000_000 * 1000 * 2 * h;
    for (cracked, limits) in [[2, 1], [1, 2]].into_iter().zip(YIELDS) {
        // In quarters of the oil.
        let product = share(cracked[0] * (oil + 6 * h) + cracked[1] * (oil + 2 * h), 4 * oil);
        for other in [Q::ZERO, most_other] {
            let pure = Q::ONE.sub(other).unwrap();
            let product = product.mul(pure).unwrap();
            let residue = share(1, 4).mul(pure).unwrap().add(other).unwrap();
            let gas = share(PARTS + HYDROGEN[0], PARTS).sub(product).unwrap().sub(residue).unwrap();
            for (part, [low, high]) in [product, residue, gas].into_iter().zip(limits) {
                assert!(share(low, PARTS) <= part && part <= share(high, PARTS), "{cracked:?}: {part:?} is not between {low} and {high}");
            }
            // Three and three quarter molecules of hydrogen for one of oil, with the nitrogen of a whole cargo in the smallest one.
            let hydrogen = share(15 * h, 2 * oil).mul(pure).unwrap();
            let with_nitrogen = hydrogen.mul(share(least_gas + nitrogen, least_gas)).unwrap();
            assert!(share(HYDROGEN[0], PARTS) <= hydrogen && with_nitrogen <= share(HYDROGEN[1], PARTS), "{hydrogen:?}, {with_nitrogen:?}");
        }
    }
    let hour = share(2 * i128::from(FULL_RATE) * 1000 * oil, FG_IN_A_MG).div(Q::ONE.sub(most_other).unwrap()).unwrap();
    assert!(hour <= Q::integer(MOST_AN_HOUR) && Q::integer(MOST_AN_HOUR - 10) < hour, "{hour:?}");
}

/// The same month gives the same rows, the same ceiling and the same multipliers on every run.
#[test]
fn same_month_same_ceiling() {
    let m = Materials::new();
    let season = &seasons()[1];
    let again = bound(problem(&m, &season.outside, DAYS).unwrap(), BLOCK, PIVOTS).unwrap();
    assert_eq!((again.ceiling.bound, again.multipliers), (season.bounded.ceiling.bound, season.bounded.multipliers));
    assert_ne!(again.multipliers, seasons()[0].bounded.multipliers);
}
