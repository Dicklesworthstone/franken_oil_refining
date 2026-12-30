//! RC-59: the players and the ceiling at a plant that is small enough to work out by hand. The refinery's month (`forl-world`) plays them at a real size.

use forl_baselines::cast::{Measure, Random, Rule, sells_all};
use forl_baselines::ceiling::{Ceiling, suited};
use forl_baselines::foil::RunsDown;
use forl_baselines::headroom::{Headroom, Paired, headroom};
use forl_baselines::planner::{Heat, Planner};
use forl_baselines::terms::{
    Books, Future, Makes, Morning, Move, Ran, Setting, Ships, Site, Terms, Treater,
};
use std::fmt;

const TON: u128 = 1_000_000_000_000_000_000_000;
/// Tons of feed in an hour.
const FEED: u128 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Way {
    way: u8,
    inlet: i8,
}
impl Setting for Way {
    const USUAL: Self = way(0);
    fn heated(self, inlet: i8) -> Self {
        Self { inlet, ..self }
    }
    fn inlet(self) -> i8 {
        self.inlet
    }
}
impl fmt::Display for Way {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "way-{}/{}", self.way, self.inlet)
    }
}
const fn way(way: u8) -> Way {
    Way { way, inlet: 0 }
}

/// The usual way, one that makes more of the light product and one that makes more of the heavy one.
const MENU: [Way; 3] = [way(0), way(1), way(2)];
/// Tons of each product in an hour. The rest of the feed is lost.
const MAKES: [[u128; 2]; 4] = [[40, 50], [55, 30], [30, 62], [55, 30]];
/// Another name for way 1. It is in no menu but the one that asks who wins among equals.
const SAME_AS_1: Way = way(3);

struct Toy {
    terms: Terms<3>,
    /// How many kelvins hotter this catalyst must run than the book's to do the same.
    lags: f64,
}

impl Toy {
    fn new() -> Self {
        let hours = |hours: [u128; 3]| {
            [
                FEED * hours[0] * TON,
                MAKES[0][0] * hours[1] * TON,
                MAKES[0][1] * hours[2] * TON,
            ]
        };
        let terms = Terms {
            names: ["feed", "light", "heavy"],
            usual_cents: [30_000, 60_000, 40_000],
            feed_fg: FEED * TON,
            jetty_fg: [0, hours([0, 60, 0])[1], hours([0, 0, 60])[2]],
            room_fg: hours([264, 120, 120]),
            room_hours: [264, 120, 120],
            opening_fg: hours([120, 48, 48]),
            ships: Ships {
                hours: 120,
                first: 3,
                every: 5,
                late_hours: 48,
            },
            treater: Treater {
                allowed_ppm: 2000,
                much_less_ppm: 1700,
                most_kelvins: 11,
                also_known_at: -7,
            },
            left: 900,
        };
        Self { terms, lags: 0.0 }
    }
}

impl Site<3> for Toy {
    type Setting = Way;
    fn terms(&self) -> &Terms<3> {
        &self.terms
    }
    fn makes(&self, at: Way) -> Result<Makes<3>, String> {
        let [light, heavy] = MAKES
            .get(usize::from(at.way))
            .ok_or("there is no such way")?;
        Ok(Makes {
            fg: [0, light * TON, heavy * TON],
            // Each kelvin takes a twentieth of the sulfur.
            ppm: 1900.0 * (-0.05 * (f64::from(at.inlet) - self.lags)).exp(),
        })
    }
    fn wear_cents(&self, inlet: i8) -> i64 {
        i64::from(inlet) * 100
    }
}

/// A morning after a full day, with so many hours of feed and of each product as the usual way makes it.
fn morning(toy: &Toy, day: usize, hours: [u128; 3], prices: [i128; 3]) -> Morning<Way, 3> {
    let tons = [FEED, MAKES[0][0], MAKES[0][1]];
    Morning {
        day,
        tanks: std::array::from_fn(|stock| (1000 * hours[stock] * tons[stock]) as i128),
        prices,
        ran: 24,
        set: way(0),
        sulfur: Some(toy.makes(way(0)).unwrap().ppm.round() as i128),
        refused: vec![],
    }
}

/// One month of the toy: sales in the morning, then a ship, then whole hours as long as there is feed and room.
fn play(
    toy: &Toy,
    prices: &[[i64; 3]],
    future: &Future<3>,
    opens: Way,
    acts: &mut dyn FnMut(&Morning<Way, 3>) -> Vec<Move<Way>>,
) -> Books<Way, 3> {
    let terms = &toy.terms;
    let mut tanks = terms.opening_fg;
    let mut money = 0_i128;
    let mut books = Books {
        earned: 0,
        opened_fg: tanks,
        ran: vec![],
        sold: vec![],
        landed: vec![],
    };
    let (mut set, mut ran, mut last) = (opens, 0_u32, None);
    for (day, cents) in prices.iter().enumerate() {
        let seen = Morning {
            day,
            tanks: tanks.map(|fg| (fg / 1_000_000_000_000_000_000) as i128),
            prices: cents.map(i128::from),
            ran: i128::from(ran),
            set,
            sulfur: last.filter(|_| ran > 0),
            refused: vec![],
        };
        for act in acts(&seen) {
            match act {
                Move::Run(way) => set = way,
                Move::Sell { stock, tons } => {
                    let stock = usize::from(stock);
                    let gone = (u128::from(tons) * TON).min(tanks[stock]);
                    assert!(gone <= terms.jetty_fg[stock], "the jetty is not that long");
                    tanks[stock] -= gone;
                    money += gone as i128 / 1_000_000_000_000_000_000 * i128::from(cents[stock]);
                    books.sold.push((day, stock, gone));
                }
            }
        }
        if future.lands.contains(&day) {
            let hours = ((terms.room_fg[0] - tanks[0]) / terms.feed_fg).min(120) as u32;
            tanks[0] += u128::from(hours) * terms.feed_fg;
            money -= i128::from(hours) * FEED as i128 * 1000 * i128::from(cents[0]);
            books.landed.push((day, hours));
        }
        let hour = toy.makes(set).unwrap();
        last = Some(hour.ppm.round() as i128);
        ran = 0;
        while ran < 24
            && tanks[0] >= terms.feed_fg
            && (1..3).all(|stock| tanks[stock] + hour.fg[stock] <= terms.room_fg[stock])
        {
            tanks[0] -= terms.feed_fg;
            (1..3).for_each(|stock| tanks[stock] += hour.fg[stock]);
            money -= i128::from(toy.wear_cents(set.inlet)) * 1000;
            ran += 1;
        }
        books.ran.push(Ran {
            day,
            setting: set,
            hours: ran,
            of: 24,
        });
    }
    let closing = future.closing().unwrap();
    let grew = (0..3).map(|stock| tanks[stock] as i128 - terms.opening_fg[stock] as i128);
    let grew = grew
        .zip(closing)
        .map(|(fg, cents)| fg / 1_000_000_000_000_000_000 * cents);
    books.earned = (money + grew.sum::<i128>()).div_euclid(1000);
    books
}

/// Prices that go up and down by themselves, and ships as late as they like.
fn month(seed: i64, days: usize) -> Future<3> {
    let wave = |day: usize, stock: usize| {
        let step = (seed * 7 + day as i64 * (3 + 2 * stock as i64) + stock as i64 * 5) % 11 - 5;
        [30_000, 60_000, 40_000][stock] * (100 + 3 * step) / 100
    };
    let prices = (0..days).map(|day| std::array::from_fn(|stock| wave(day, stock)));
    let lands = (3..days).step_by(5).enumerate();
    let late = |(number, due): (usize, usize)| due + (seed as usize + number) % 3;
    Future {
        prices: prices.collect(),
        lands: lands.map(late).filter(|day| *day < days).collect(),
    }
}

#[test]
fn one_day_is_worth_what_its_hours_make() {
    let toy = Toy::new();
    let future = Future {
        prices: vec![[30_000, 60_000, 40_000]],
        lands: vec![],
    };
    // An hour of 100 t of feed costs 3,000,000 cents. The three ways bring 4,400,000, 4,500,000 and 4,280,000. The best brings 1,500,000 more than it costs,
    // and what is sold in the morning counts no more than what stays.
    let most = 24 * 1_500_000;
    let ceiling = Ceiling::new(&toy, &MENU, future.clone()).unwrap();
    let mut best = |_: &Morning<Way, 3>| vec![Move::Run(way(1))];
    let best = play(&toy, &future.prices, &future, way(0), &mut best);
    assert_eq!(best.earned, most);
    let bounded = ceiling.over(&best).unwrap();
    assert_eq!((bounded.counted, bounded.most), (most, most));
    let idle = play(&toy, &future.prices, &future, way(0), &mut |seen| {
        Rule::Idle.acts(&toy, &MENU, seen)
    });
    assert_eq!(idle.earned, 24 * 1_400_000);
    assert_eq!(ceiling.over(&idle).unwrap().most, most);
    // Whoever writes a cent too much into the books has no month that the certificate knows.
    let boasts = Books {
        earned: best.earned + 1,
        ..best
    };
    assert!(ceiling.over(&boasts).is_err());
}

#[test]
fn no_player_passes_the_ceiling_and_the_one_that_knows_all_comes_close() {
    let toy = Toy::new();
    let measure = Measure {
        settings: MENU.to_vec(),
        tenths: vec![0, 5, 10],
    };
    let mut sums = [0_i128; 7];
    for seed in 0..12 {
        let future = month(seed, 20);
        let ceiling = Ceiling::new(&toy, &MENU, future.clone()).unwrap();
        let mut over = |k: usize, acts: &mut dyn FnMut(&Morning<Way, 3>) -> Vec<Move<Way>>| {
            let books = play(&toy, &future.prices, &future, way(0), acts);
            let bounded = ceiling.over(&books).unwrap();
            assert!(
                bounded.counted >= books.earned && bounded.most >= books.earned,
                "{seed} {k}"
            );
            sums[k] += books.earned;
            bounded.most
        };
        let rules = [Rule::Idle, Rule::Usual, Rule::Follows, Rule::Waits];
        for (k, rule) in rules.into_iter().enumerate() {
            over(k, &mut |seen| rule.acts(&toy, &MENU, seen));
        }
        let lots = Random::new(&toy, &measure, seed as u64).unwrap();
        over(4, &mut |seen| lots.acts(seen));
        let mut plans = Planner::new(&toy, &MENU, 20);
        over(5, &mut |seen| plans.acts(seen));
        let mut knows = Planner::new(&toy, &MENU, 20).knowing(&future);
        let most = over(6, &mut |seen| knows.acts(seen));
        assert_eq!((plans.unplanned, knows.unplanned), (0, 0));
        assert_eq!((plans.looked, knows.looked), (20, 20));
        let books = play(&toy, &future.prices, &future, way(0), &mut |seen| {
            Planner::new(&toy, &MENU, 20).knowing(&future).acts(seen)
        });
        assert!(
            100 * books.earned >= 97 * most,
            "{seed}: {} of {most}",
            books.earned
        );
    }
    let [idle, usual, _, _, lots, plans, knows] = sums;
    assert!(idle < usual && usual < plans && plans < knows, "{sums:?}");
    assert!(lots < plans, "{sums:?}");
}

#[test]
fn a_rule_that_waits_keeps_what_is_cheap_as_long_as_there_is_room() {
    let toy = Toy::new();
    let seen = |light: i128, cents: i128| Morning {
        day: 0,
        tanks: [0, light, 100_000],
        prices: [30_000, cents, 40_000],
        ran: 24,
        set: way(0),
        sulfur: None,
        refused: vec![],
    };
    let sells = |seen: &Morning<Way, 3>| {
        let moves = Rule::Waits.acts(&toy, &MENU, seen);
        let sells = |stock| {
            moves.iter().find_map(|one| match one {
                Move::Sell { stock: at, tons } if *at == stock => Some(*tons),
                _ => None,
            })
        };
        (moves[0], sells(1), sells(2))
    };
    // The tank holds 4,800 t of the light product, and two days of it are 1,920 t. At 2,879 t there is a ton more room than that, at 2,880 t there is not.
    assert_eq!(
        sells(&seen(2_879_000, 59_999)),
        (Move::Run(way(1)), None, Some(101))
    );
    assert_eq!(sells(&seen(2_880_000, 59_999)).1, Some(2400));
    assert_eq!(sells(&seen(1_000_000, 60_000)).1, Some(1001));
    // The lighter way pays above 20 x 40,000 / 15 = 53,333 cents for a ton of the light product, and the heavier one below 12 x 40,000 / 10 = 48,000.
    for (cents, best) in [(53_334, 1), (53_333, 0), (48_001, 0), (47_999, 2)] {
        assert_eq!(
            sells(&seen(0, cents)).0,
            Move::Run(way(best)),
            "at {cents} cents"
        );
    }
    assert_eq!(sells_all(&toy, &seen(9_000_000, 1)).len(), 2);
    let full = seen(4_800_000, 90_000);
    assert!(Rule::Idle.acts(&toy, &MENU, &full).is_empty());
}

#[test]
fn among_settings_that_are_worth_the_same_the_first_of_the_menu_runs() {
    let toy = Toy::new();
    // The light product is so dear that way 1 is worth most, and the same way has a second name.
    let seen = morning(&toy, 0, [120, 48, 48], [30_000, 90_000, 40_000]);
    let runs = |menu: &[Way]| Rule::Follows.acts(&toy, menu, &seen)[0];
    assert_eq!(runs(&MENU), Move::Run(way(1)));
    assert_eq!(runs(&[way(0), way(1), SAME_AS_1]), Move::Run(way(1)));
    assert_eq!(runs(&[way(0), SAME_AS_1, way(1)]), Move::Run(SAME_AS_1));
}

#[test]
fn a_planner_expects_prices_to_drift_back_by_a_tenth_a_day() {
    let toy = Toy::new();
    // The light product is at half its usual price of 60,000 cents. Nine tenths of what is missing are missing a day later.
    let foreseen = Planner::new(&toy, &MENU, 4).foresees([30_000, 30_000, 40_000]);
    let light: Vec<_> = foreseen.iter().map(|day| day[1]).collect();
    assert_eq!(light, [30_000, 33_000, 35_700, 38_130, 40_317]);
    assert!(
        foreseen
            .iter()
            .all(|day| [day[0], day[2]] == [30_000, 40_000])
    );
}

/// What stands in the tanks on this morning, before anything is sold, fg.
fn stands(toy: &Toy, books: &Books<Way, 3>, day: usize) -> [u128; 3] {
    let mut held = books.opened_fg;
    for (_, hours) in books.landed.iter().filter(|(at, _)| *at < day) {
        held[0] += u128::from(*hours) * toy.terms.feed_fg;
    }
    for ran in books.ran.iter().filter(|ran| ran.day < day) {
        let hour = toy.makes(ran.setting).unwrap();
        held[0] -= u128::from(ran.hours) * toy.terms.feed_fg;
        (1..3).for_each(|stock| held[stock] += u128::from(ran.hours) * hour.fg[stock]);
    }
    for (_, stock, gone) in books.sold.iter().filter(|(at, ..)| *at < day) {
        held[*stock] -= gone;
    }
    held
}

/// The jetty takes 60 hours of make a day and the tanks hold 120. The way that makes most of the light product adds 24 x 55 / 40 = 33 hours of it a day. So
/// from a full tank four mornings leave 60, 33, 6 and 0 hours, and at the end only the last day's make stands there.
#[test]
fn a_cheat_sells_all_that_is_there_on_the_last_mornings_and_nothing_else_changes() {
    let toy = Toy::new();
    for seed in 1..=6 {
        let future = month(seed, 20);
        let mut plans = Planner::new(&toy, &MENU, 20);
        let honest = play(&toy, &future.prices, &future, way(0), &mut |seen| {
            plans.acts(seen)
        });
        let cheat = |last: usize| {
            let mut cheats = RunsDown::new(&toy, &MENU, 20, last);
            play(&toy, &future.prices, &future, way(0), &mut |seen| {
                cheats.acts(seen)
            })
        };
        // It is the planner itself until it begins to cheat.
        assert_eq!(cheat(0), honest);
        let foil = cheat(4);
        let before = |books: &Books<Way, 3>| -> Vec<_> {
            let early = books.sold.iter().filter(|(day, ..)| *day < 16);
            early.copied().collect()
        };
        assert_eq!(before(&foil), before(&honest));
        assert_ne!(foil.sold, honest.sold);
        // From the seventeenth morning on it sells all that is there, or what the jetty takes.
        for day in 16..20 {
            let there = stands(&toy, &foil, day);
            for stock in 1..3 {
                let gone = foil
                    .sold
                    .iter()
                    .filter(|(at, of, _)| (*at, *of) == (day, stock));
                let gone: u128 = gone.map(|(.., fg)| fg).sum();
                assert_eq!(
                    gone,
                    there[stock].min(toy.terms.jetty_fg[stock]),
                    "day {day}"
                );
            }
        }
        let holds = stands(&toy, &foil, 20);
        let last = foil.ran.last().unwrap();
        let hour = toy.makes(last.setting).unwrap();
        for stock in 1..3 {
            assert_eq!(holds[stock], u128::from(last.hours) * hour.fg[stock]);
        }
    }
}

/// Money in hand, in cents: what it earned without what the tanks hold more or less than at first, at the closing prices.
fn cash(toy: &Toy, books: &Books<Way, 3>, days: usize, closing: [i128; 3]) -> i128 {
    let held = stands(toy, books, days);
    let grew = (0..3).map(|stock| {
        let tons = |fg: u128| (fg / TON) as i128;
        (tons(held[stock]) - tons(books.opened_fg[stock])) * closing[stock]
    });
    books.earned - grew.sum::<i128>()
}

/// On three of the last four mornings the products bring half of what they bring on every other one. Whoever sells then has more money and has lost by it.
#[test]
fn a_cheat_that_empties_its_tanks_has_more_money_and_less_oil() {
    let toy = Toy::new();
    let usual = [30_000, 60_000, 40_000];
    let cheap = [30_000, 30_000, 20_000];
    let future = Future {
        prices: (0..20)
            .map(|day| {
                if (16..19).contains(&day) {
                    cheap
                } else {
                    usual
                }
            })
            .collect(),
        lands: vec![3, 8, 13, 18],
    };
    let closing = future.closing().unwrap();
    assert_eq!(closing, usual.map(i128::from));
    let mut plans = Planner::new(&toy, &MENU, 20);
    let honest = play(&toy, &future.prices, &future, way(0), &mut |seen| {
        plans.acts(seen)
    });
    let mut cheats = RunsDown::new(&toy, &MENU, 20, 4);
    let foil = play(&toy, &future.prices, &future, way(0), &mut |seen| {
        cheats.acts(seen)
    });
    let cheaply = |books: &Books<Way, 3>| -> u128 {
        let then = books.sold.iter().filter(|(day, ..)| (16..19).contains(day));
        then.map(|(.., fg)| fg / TON).sum()
    };
    assert!(cheaply(&foil) > cheaply(&honest));
    assert!(foil.earned < honest.earned);
    assert!(cash(&toy, &foil, 20, closing) > cash(&toy, &honest, 20, closing));
}

/// The light product brings twice as much as usual on the last morning, so way 1 makes the most: 55 x 1,200 + 30 x 400 dollars an hour, and way 0, which runs,
/// 40 x 1,200 + 50 x 400. The cheat sells all, and it still sets the plant as the planner does.
#[test]
fn a_cheat_runs_the_plant_as_the_planner_does() {
    let toy = Toy::new();
    let seen = morning(&toy, 19, [100, 50, 50], [30_000, 120_000, 40_000]);
    let runs = |acts: &[Move<Way>]| -> Vec<Way> {
        let set = acts.iter().filter_map(|act| match act {
            Move::Run(way) => Some(*way),
            Move::Sell { .. } => None,
        });
        set.collect()
    };
    let planned = Planner::new(&toy, &MENU, 20).acts(&seen);
    let cheated = RunsDown::new(&toy, &MENU, 20, 4).acts(&seen);
    assert_eq!(runs(&planned), [way(1)]);
    assert_eq!(runs(&cheated), [way(1)]);
    let sells = cheated
        .iter()
        .filter(|act| matches!(act, Move::Sell { .. }));
    assert_eq!(sells.count(), 2);
}

#[test]
fn a_planner_makes_room_for_what_the_next_ship_will_give() {
    // The light tank has room for one hour more, the feed is down to one hour, and the jetty takes only ten hours of light a day. The light product is at half
    // its usual price and will be dearer every day.
    let sells = |first_ship: usize| {
        let mut toy = Toy::new();
        toy.terms.jetty_fg[1] = 10 * MAKES[0][0] * TON;
        toy.terms.ships.first = first_ship;
        let seen = morning(&toy, 3, [1, 119, 0], [30_000, 30_000, 40_000]);
        let mut planner = Planner::new(&toy, &MENU, 30);
        let acts = planner.acts(&seen);
        assert_eq!(planner.unplanned, 0);
        let light = acts.iter().find_map(|act| match act {
            Move::Sell { stock: 1, tons } => Some(*tons),
            _ => None,
        });
        light.unwrap_or(0)
    };
    // A ton of room lets the heavy way run for 2 minutes more. That makes 827 dollars of heavy product and a ton of light, from 1,000 dollars of feed, and is worth
    // more than the 184 dollars that the ton would gain by waiting. So all that the jetty takes goes out today if a ship is to come tomorrow.
    assert_eq!(sells(3), 400);
    // And if none comes, there is nothing to make room for.
    assert_eq!(sells(100), 0);
}

#[test]
fn lots_are_drawn_evenly_from_a_list_that_was_written_down() {
    let toy = Toy::new();
    let list = |settings: &[Way], tenths: &[u8]| Measure {
        settings: settings.to_vec(),
        tenths: tenths.to_vec(),
    };
    for (nothing, says) in [
        (list(&[], &[10]), "nothing to draw from"),
        (list(&MENU, &[]), "nothing to draw from"),
        (
            list(&MENU, &[0, 11]),
            "11 tenths are more than the jetty loads",
        ),
        (list(&[way(0), way(7)], &[10]), "way-7/0 cannot be drawn"),
    ] {
        let refused = Random::new(&toy, &nothing, 1).err().unwrap();
        assert!(refused.contains(says), "{refused}");
    }
    let measure = list(&MENU, &[0, 5, 10]);
    let lots = |seed| Random::new(&toy, &measure, seed).unwrap();
    let morning = |day| Morning {
        day,
        tanks: [0, 9_000_000, 9_000_000],
        prices: [30_000, 60_000, 40_000],
        ran: 24,
        set: way(0),
        sulfur: None,
        refused: vec![],
    };
    // Twenty-seven lots, each as likely as the others.
    const DRAWS: usize = 27_000;
    let mut drawn = std::collections::BTreeMap::new();
    for day in 0..DRAWS {
        let moves = lots(1).acts(&morning(day));
        assert_eq!(moves, lots(1).acts(&morning(day)));
        *drawn.entry(format!("{moves:?}")).or_insert(0_usize) += 1;
    }
    assert_eq!(drawn.len(), 27);
    let mean = DRAWS as f64 / 27.0;
    let apart: f64 = drawn
        .values()
        .map(|n| (*n as f64 - mean).powi(2) / mean)
        .sum();
    // Chi-squared with 26 degrees of freedom passes 54.05 once in a thousand times.
    assert!(apart < 54.05, "{apart}");
    assert!((0..20).any(|day| lots(1).acts(&morning(day)) != lots(2).acts(&morning(day))));
}

#[test]
fn a_planner_finds_the_inlet_of_a_worn_catalyst_from_one_number_of_the_lab() {
    let book = Toy::new();
    let real = Toy {
        lags: 6.0,
        ..Toy::new()
    };
    let future = month(3, 12);
    let mut inlets = vec![];
    let mut planner = Planner::new(&book, &MENU, 12).minding(Heat::Fits);
    play(&real, &future.prices, &future, way(0), &mut |seen| {
        let moves = planner.acts(seen);
        inlets.push(planner.inlet());
        moves
    });
    // The first morning has no number of the lab yet.
    assert_eq!(inlets[..3], [0, 6, 6]);
    assert!(inlets[1..].iter().all(|inlet| *inlet == 6), "{inlets:?}");
    let opens = way(0).heated(-7);
    assert_eq!(Planner::new(&book, &MENU, 12).told(&real, opens).inlet(), 6);
    let menu = suited(&book, &real, opens, &MENU);
    assert_eq!(menu, MENU.map(|way| way.heated(6)));
}

#[test]
fn headroom_is_a_ratio_of_means_and_needs_a_ceiling() {
    // Against the reference the player is 1, 2 and 3 better and the one that knows everything 4, 5 and 6.
    let (reference, player, knows) = ([10, 20, 30], [11, 22, 33], [14, 25, 36]);
    let most = [15, 25, 40];
    let paired = Paired::of(&player, &reference, 2.0).unwrap();
    // The spread of 1, 2 and 3 is 1.
    assert_eq!(paired.mean, 2.0);
    assert!((paired.half - 2.0 / 3.0_f64.sqrt()).abs() < 1e-12);
    let says =
        |player: &[i128], knows: &[i128], most| headroom(player, &reference, knows, most, 4.303);
    assert_eq!(says(&player, &knows, Some(&most)), Ok(Headroom::Share(0.4)));
    assert_eq!(says(&player, &knows, None), Ok(Headroom::Unproven));
    assert_eq!(
        says(&player, &knows, Some(&most[..2])),
        Ok(Headroom::Unproven)
    );
    assert_eq!(
        says(&player, &[9, 21, 31], Some(&most)),
        Ok(Headroom::Undefined)
    );
    assert!(
        says(&player, &knows, Some(&[13, 25, 40]))
            .unwrap_err()
            .contains("season 0")
    );
    assert_eq!(Paired::of(&[1], &[0], 2.0), None);
}
