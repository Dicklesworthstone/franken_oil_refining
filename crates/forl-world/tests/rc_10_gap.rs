//! RC-10.2: what the month earned, and which of five causes separates it from the plan.
#![forbid(unsafe_code)]
#![allow(clippy::duplicate_mod, reason = "examples and tests include each other's files by path")]

#[allow(dead_code)]
#[path = "../examples/provisional_money.rs"]
mod money;
#[allow(dead_code)]
#[path = "../examples/provisional_twins.rs"]
mod twins;

use forl_plan::Q;
use forl_plan::gap::{Account, CAUSES, GapError, Line, Match, Part, Prices, Run, Season, Trade, account, matched};
use money::desk::season::{Materials, Secret};
use money::{BOOKED_TOO_HIGH, LARGEST, NO_BARGE, Refused, STOCKS, Settled, budget, deliveries, prices, settle, worlds};
use std::sync::OnceLock;
use twins::{Actor, Arrangement, Usual, compare, hidden_fields};

const DAYS: usize = 10;
const OPENING: [i128; 5] = [2_704_104, 60_480, 0, 0, 0];

fn q(n: i128) -> Q {
    Q::integer(n)
}
fn sum(parts: impl Iterator<Item = Q>) -> Q {
    parts.fold(Q::ZERO, |sum, part| sum.add(part).unwrap())
}

/// The seven worlds after ten days, played once for all tests.
fn played() -> &'static [Settled] {
    static PLAYED: OnceLock<Vec<Settled>> = OnceLock::new();
    PLAYED.get_or_init(|| {
        let m = &Materials::new();
        std::thread::scope(|scope| {
            let running: Vec<_> = worlds().into_iter().map(|world| scope.spawn(move || settle(m, &world, DAYS).unwrap())).collect();
            running.into_iter().map(|world| world.join().unwrap()).collect()
        })
    })
}
fn world(name: &str) -> &'static Settled {
    played().iter().find(|world| world.name == name).unwrap()
}
fn part(account: &Account, cause: &str) -> Part {
    *account.parts.iter().find(|part| part.cause == cause).unwrap()
}
/// A plan of ten days, and the prices that it knew.
fn plan() -> (Season, Prices) {
    let told = &worlds()[0];
    (budget(&told.book, OPENING, DAYS).unwrap().pop().unwrap(), prices(&told.market, DAYS))
}

/// Running never pays at these prices, so the unit stands. The tank holds 4,000 g. Of the first ship as much is bought as fits, and nothing of the
/// oil of the next two. Their hydrogen fits.
#[test]
fn the_plan_does_not_pay_for_what_does_not_fit() {
    let mut book = money::desk::Book::month(0);
    book.prices.fill([4_600, 20_000, 4_000, 3_600]);
    let planned = budget(&book, OPENING, 9).unwrap().pop().unwrap();
    let bought = |stock| planned.trades.iter().filter(|trade| trade.stock == stock).map(|trade| (trade.day, trade.mass)).collect::<Vec<_>>();
    assert_eq!(bought(0), [(3, 4_000_000 - OPENING[0])]);
    assert_eq!(bought(1), [3, 6, 9].map(|day| (day, 54_252)));
    assert!(planned.runs.iter().all(|run| run.feed == 0));
}

/// Pseudo-random numbers for made-up seasons (SplitMix64).
struct Dice(u64);
impl Dice {
    fn below(&mut self, end: u64) -> i128 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        i128::from((mixed ^ (mixed >> 31)) % end)
    }
    fn coin(&mut self) -> bool {
        self.below(2) == 1
    }
    fn lines(&mut self) -> Vec<Option<Line>> {
        (0..3).map(|_| Some(Line { good: self.below(9_000), off: self.below(9_000) })).collect()
    }
    fn prices(&mut self) -> Prices {
        Prices { trade: (0..6).map(|_| self.lines()).collect(), opening: self.lines(), closing: self.lines() }
    }
    fn season(&mut self) -> Season {
        let trades = (0..self.below(9)).map(|_| Trade {
            day: self.below(6) as usize,
            stock: self.below(3) as usize,
            mass: self.below(2_000_000) - 1_000_000,
            good: self.coin(),
        });
        let trades = trades.collect();
        let mut run = || {
            let feed = if self.below(4) == 0 { 0 } else { self.below(3_000_000) };
            let made = if feed == 0 { 0 } else { self.below(feed as u64) };
            Run::measured(feed, &[-feed, made, feed - made]).unwrap()
        };
        let runs = vec![run(), run()];
        let mut good = || (0..3).map(|_| self.coin()).collect();
        Season { trades, runs, good: [good(), good()], opening: (0..3).map(|_| self.below(900_000)).collect() }
    }
}

/// Both ways of splitting the gap add up to it, to the last fraction, and its two ends are what each season earns alone. This holds in
/// the seven worlds at every midnight, and in 300 made-up pairs of seasons that have little in common.
#[test]
fn parts_sum() {
    let check = |account: &Account| {
        let gap = account.gap().unwrap();
        assert_eq!(sum(account.parts.iter().map(|part| part.in_order)), gap);
        assert_eq!(sum(account.parts.iter().map(|part| part.shapley)), gap);
        for part in &account.parts {
            assert!(part.range.0 <= part.in_order.min(part.shapley) && part.in_order.max(part.shapley) <= part.range.1, "{part:?}");
        }
    };
    for world in played() {
        assert_eq!(world.days.len(), DAYS + 1);
        world.days.iter().for_each(|day| check(&day.account));
        // At the start nothing has happened, and stock counts at the same price on both sides of the first midnight.
        assert_eq!((world.days[0].account.planned, world.days[0].account.realised), (Q::ZERO, Q::ZERO), "{}", world.name);
    }
    let mut dice = Dice(1);
    for _ in 0..300 {
        let (planned, actual) = ((dice.season(), dice.prices()), (dice.season(), dice.prices()));
        let account = account((&planned.0, &planned.1), (&actual.0, &actual.1), i128::MAX).unwrap();
        check(&account);
        assert_eq!(account.planned, planned.0.contribution(&planned.1).unwrap());
        assert_eq!(account.realised, actual.0.contribution(&actual.1).unwrap());
    }
}

/// Planned: sell 10 of 20 at 5. Sold: 12 at 4. What is left counts at 1, and so did the 20 at the start.
///
/// By hand: the plan earns 50 + 10 - 20 = 40 and the season 48 + 8 - 20 = 36. If the price changes first, 10 at 4 earn 30, so the price
/// costs 10 and the volume brings 6. If the volume changes first, 12 at 5 earn 48, so the volume brings 8 and the price costs 12.
#[test]
fn two_causes_by_hand() {
    let season = |mass: i128| Season {
        opening: vec![20],
        trades: vec![Trade { day: 0, stock: 0, mass: -mass, good: true }],
        runs: vec![],
        good: [vec![true], vec![true]],
    };
    let table = |price: i128| {
        let one = vec![Some(Line::flat(1))];
        Prices { trade: vec![vec![Some(Line::flat(price))]], opening: one.clone(), closing: one }
    };
    let account = account((&season(10), &table(5)), (&season(12), &table(4)), LARGEST).unwrap();
    assert_eq!((account.planned, account.realised), (q(40), q(36)));
    let price = Part { cause: "price", in_order: q(-10), shapley: q(-11), range: (q(-12), q(-10)) };
    let volume = Part { cause: "volume", in_order: q(6), shapley: q(7), range: (q(6), q(8)) };
    assert_eq!((part(&account, "price"), part(&account, "volume")), (price, volume));
    for cause in ["yield", "timing", "quality"] {
        let part = part(&account, cause);
        assert_eq!((part.in_order, part.shapley, part.range), (Q::ZERO, Q::ZERO, (Q::ZERO, Q::ZERO)), "{cause}");
    }
}

/// One sale and one run, with all five causes at work, against the same sum written out here and changed in each of the 120 orders.
#[test]
fn order_range() {
    // For the plan and for the season.
    let (feed, made) = ([700_i128, 900], [Q::new(3, 4).unwrap(), Q::new(5, 7).unwrap()]);
    let (sold, day, good) = ([400_i128, 650], [1, 2], [true, false]);
    let price = |side: i128, day: i128, good: bool| 40 + 7 * day - 11 * side - if good { 0 } else { 13 * (1 + day) };
    let worth = |on: [usize; 5]| {
        let [p, y, v, t, g] = on;
        let product = q(100).add(made[y].mul(q(feed[v])).unwrap()).unwrap().sub(q(sold[v])).unwrap();
        let crude = 1_000 - feed[v];
        let closing = product.mul(q(price(p as i128, 3, good[g]))).unwrap();
        // The 250 that nobody planned have only the season's day and grade.
        let more = [0, 250 * price(p as i128, 2, false)][v];
        let sale = 400 * price(p as i128, day[t], good[g]) + more;
        closing.add(q(sale + crude * (20 + p as i128) - 1_000 * 20 - 100 * 30)).unwrap()
    };
    let season = |k: usize| Season {
        opening: vec![1_000, 100],
        trades: vec![Trade { day: day[k] as usize, stock: 1, mass: -sold[k], good: good[k] }],
        runs: vec![Run { feed: feed[k], change: vec![q(-1), made[k]] }],
        good: [vec![true, true], vec![true, good[k]]],
    };
    let table = |side: i128| {
        let product = |day| Some(Line { good: price(side, day, true), off: price(side, day, false) });
        let row = |day| vec![Some(Line::flat(9)), product(day)];
        Prices {
            trade: (0..3).map(row).collect(),
            opening: vec![Some(Line::flat(20)), Some(Line::flat(30))],
            closing: vec![Some(Line::flat(20 + side)), product(3)],
        }
    };
    let account = account((&season(0), &table(0)), (&season(1), &table(1)), LARGEST).unwrap();
    let mut seen: [Vec<Q>; 5] = Default::default();
    let mut orders = vec![vec![]];
    for _ in CAUSES {
        let longer = |order: &Vec<usize>| (0..5).filter(|k| !order.contains(k)).map(|k| [&order[..], &[k]].concat()).collect::<Vec<_>>();
        orders = orders.iter().flat_map(longer).collect();
    }
    assert_eq!(orders.len(), 120);
    for order in &orders {
        let mut on = [0; 5];
        for &cause in order {
            let before = worth(on);
            on[cause] = 1;
            seen[cause].push(worth(on).sub(before).unwrap());
        }
    }
    for (part, seen) in account.parts.iter().zip(&seen) {
        assert_eq!(part.range, (*seen.iter().min().unwrap(), *seen.iter().max().unwrap()), "{}", part.cause);
        assert_eq!(part.shapley, sum(seen.iter().copied()).div(q(120)).unwrap(), "{}", part.cause);
        assert_eq!(part.order_dependent(), part.range.0 < Q::ZERO && part.range.1 > Q::ZERO);
        assert_ne!(part.range.0, part.range.1, "every cause depends on another one here");
    }
    assert_eq!((account.planned, account.realised), (worth([0; 5]), worth([1; 5])));
    // On grade the later day pays 7 more, and off grade 6 less. So nobody can say what being late did without saying to what.
    let timing = part(&account, "timing");
    assert_eq!(timing.range, (q(-6 * 400), q(7 * 400)));
    assert!(timing.order_dependent() && !part(&account, "price").order_dependent());
}

/// Two ways to run, planned with 100 of oil each, and the season ran 200 in the first. The second never ran, so nobody measured its
/// yields, and the plan's stay in force. By hand, with oil at 10 and product at 30: the first way earns 30 / 2 - 10 = 5 for each unit and
/// the second 30 * 4 / 5 - 10 = 14. The plan has 500 + 1,400 and the season 1,000, and all of the difference is volume.
#[test]
fn a_mode_that_never_ran_has_no_yield_error() {
    let half = vec![q(-1), Q::new(1, 2).unwrap()];
    let most = vec![q(-1), Q::new(4, 5).unwrap()];
    let season = |runs: Vec<Run>| Season { opening: vec![1_000, 0], trades: vec![], runs, good: [vec![true; 2], vec![true; 2]] };
    let both = season(vec![Run { feed: 100, change: half.clone() }, Run { feed: 100, change: most }]);
    let first = season(vec![Run { feed: 200, change: half }, Run::measured(0, &[0, 0]).unwrap()]);
    let values = vec![Some(Line::flat(10)), Some(Line::flat(30))];
    let table = Prices { trade: vec![], opening: values.clone(), closing: values };
    // Either side may be the one that never ran it.
    for (planned, actual, gap) in [(&both, &first, -900), (&first, &both, 900)] {
        let account = account((planned, &table), (actual, &table), LARGEST).unwrap();
        for part in &account.parts {
            let expected = if part.cause == "volume" { q(gap) } else { Q::ZERO };
            assert_eq!((part.in_order, part.shapley, part.range), (expected, expected, (expected, expected)), "{}", part.cause);
        }
    }
}

/// The season is the plan but for one thing. That cause then has the whole gap, in every order, and the others have none.
#[test]
fn single_cause_recovered() {
    let (plan, table) = plan();
    let alone = |cause: &str, season: &Season, market: &Prices, expected: Q| {
        let account = account((&plan, &table), (season, market), LARGEST).unwrap();
        assert_ne!(expected, Q::ZERO, "{cause}");
        for part in &account.parts {
            let expected = if part.cause == cause { expected } else { Q::ZERO };
            assert_eq!((part.in_order, part.shapley, part.range), (expected, expected, (expected, expected)), "{cause}: {}", part.cause);
        }
    };
    let good = |stock: usize| table.closing[stock].unwrap().good;
    // The table books 200 of 10,000 parts as product, and they come out as residue.
    let mut season = plan.clone();
    let error = Q::new(BOOKED_TOO_HIGH, 10_000).unwrap();
    for run in &mut season.runs {
        run.change[2] = run.change[2].sub(error).unwrap();
        run.change[3] = run.change[3].add(error).unwrap();
    }
    let feed: i128 = plan.runs.iter().map(|run| run.feed).sum();
    alone("yield", &season, &table, error.mul(q(feed * (good(3) - good(2)))).unwrap());
    // One sale is short by a gram. It stays in the tank.
    let sale = plan.trades.iter().position(|trade| trade.stock == 2 && trade.mass < -1_000 && trade.day + 1 < DAYS).unwrap();
    let Trade { day, mass, .. } = plan.trades[sale];
    let price = |day: usize| table.trade[day][2].unwrap();
    let last = plan.trades.iter().rposition(|trade| trade.stock == 2).unwrap();
    let mut season = plan.clone();
    season.trades[last].mass += 1_000;
    alone("volume", &season, &table, q(1_000 * (good(2) - price(plan.trades[last].day).good)));
    // One sale leaves a day late.
    let mut season = plan.clone();
    season.trades[sale].day += 1;
    alone("timing", &season, &table, q(-mass * (price(day + 1).good - price(day).good)));
    // One sale is off grade.
    let mut season = plan.clone();
    season.trades[sale].good = false;
    alone("quality", &season, &table, q(-mass * (price(day).off - price(day).good)));
    // The market pays 10 more for residue.
    let mut market = table.clone();
    market.trade.iter_mut().for_each(|day| day[3] = day[3].map(|line| Line::flat(line.good + 10)));
    let residue: i128 = plan.trades.iter().filter(|trade| trade.stock == 3).map(|trade| -trade.mass).sum();
    alone("price", &plan, &market, q(10 * residue));
}

/// Put the yields that the unit really had into the plan's table. Nothing is left of the yield part, whatever changes before it.
#[test]
fn corrected_table_zero() {
    for name in ["wrong-table", "another-unit", "all-at-once"] {
        let world = world(name);
        let told = worlds().into_iter().find(|world| world.name == name).unwrap();
        let (book, market) = (prices(&told.book.prices, DAYS), prices(&told.market, DAYS));
        let wrong = account((&world.planned, &book), (&world.season, &market), LARGEST).unwrap();
        assert_ne!(part(&wrong, "yield").shapley, Q::ZERO, "{name}");
        let mut corrected = world.planned.clone();
        for (run, real) in corrected.runs.iter_mut().zip(&world.season.runs).filter(|(_, real)| real.feed > 0) {
            run.change = real.change.clone();
        }
        let right = account((&corrected, &book), (&world.season, &market), LARGEST).unwrap();
        let part = part(&right, "yield");
        assert_eq!((part.in_order, part.shapley, part.range), (Q::ZERO, Q::ZERO, (Q::ZERO, Q::ZERO)), "{name}");
    }
}

/// Every sale brings 7 more, and the plan and the values of stock stay as they are.
#[test]
fn price_shift() {
    for world in played() {
        let told = worlds().into_iter().find(|told| told.name == world.name).unwrap();
        let market = prices(&told.market, DAYS);
        let mut dearer = market.clone();
        let more = |line: Line| Line { good: line.good + 7, off: line.off + 7 };
        dearer.trade.iter_mut().for_each(|day| [2, 3].into_iter().for_each(|stock| day[stock] = day[stock].map(more)));
        let sold: i128 = world.season.trades.iter().filter(|trade| trade.mass < 0).map(|trade| -trade.mass).sum();
        assert!(sold > 1_000_000, "{}: {sold} mg", world.name);
        let [before, after] = [&market, &dearer].map(|prices| world.season.contribution(prices).unwrap());
        assert_eq!(after.sub(before).unwrap(), q(7 * sold), "{}", world.name);
    }
}

/// On the last day a kilogram is worth as much in the tank as on the market, be it oil, residue, or product on grade or off it.
#[test]
fn draining_tanks_gains_nothing() {
    let (plan, table) = plan();
    for good in [true, false] {
        for stock in 0..STOCKS.len() {
            let mut kept = plan.clone();
            kept.good[1][stock] = good;
            let mut sold = kept.clone();
            sold.trades.push(Trade { day: DAYS, stock, mass: -12_345, good });
            assert_eq!(sold.contribution(&table).unwrap(), kept.contribution(&table).unwrap(), "{} {good}", STOCKS[stock]);
            // It does gain something if it leaves on a day with another price.
            sold.trades.last_mut().unwrap().day = 3;
            let gain = [&table.trade[3], &table.closing].map(|lines| lines[stock].unwrap());
            let gain = if good { gain[0].good - gain[1].good } else { gain[0].off - gain[1].off };
            let expected = kept.contribution(&table).unwrap().add(q(12_345 * gain)).unwrap();
            assert_eq!(sold.contribution(&table).unwrap(), expected, "{} {good}", STOCKS[stock]);
        }
    }
}

/// Planned: 100 on day 1 and 100 on day 3. The first is refused and 30 leave on day 4. The first unit sold fills the first one planned.
#[test]
fn a_delivery_that_never_left_keeps_its_row() {
    let season = |trades: &[(usize, i128)]| Season {
        opening: vec![500],
        trades: trades.iter().map(|&(day, mass)| Trade { day, stock: 0, mass: -mass, good: true }).collect(),
        runs: vec![],
        good: [vec![true], vec![true]],
    };
    let (planned, actual) = (season(&[(1, 100), (3, 100)]), season(&[(4, 30)]));
    let row = |mass: [i128; 2], day| Match { stock: 0, mass, day, good: [true, true] };
    assert_eq!(matched(&planned, &actual), [row([-30, -30], [1, 4]), row([-70, 0], [1, 1]), row([-100, 0], [3, 3])]);
    let line = |price| vec![Some(Line::flat(price))];
    let table = Prices { trade: [0, 10, 0, 12, 15].map(line).into(), opening: line(2), closing: line(2) };
    let account = account((&planned, &table), (&actual, &table), LARGEST).unwrap();
    // 30 left on day 4 for 15 and not on day 1 for 10. The other 70 and 100 stayed, for 2 and not for 10 and 12.
    assert_eq!(part(&account, "timing").shapley, q(30 * 5));
    assert_eq!(part(&account, "volume").shapley, q(-70 * 8 - 100 * 10));
}

/// On day 7 no barge comes. The planned rows of that day carry the refusal, the product leaves later, and the difference is timing and
/// volume, not price or quality.
#[test]
fn a_refused_delivery_has_its_code() {
    let world = world("no-barge");
    let day = NO_BARGE as usize;
    assert!(!world.refused.is_empty() && world.refused.iter().all(|refused| (refused.day, refused.code) == (day, 702)), "{:?}", world.refused);
    let rows = deliveries(world);
    for stock in [2, 3] {
        let met: Vec<_> = rows.iter().filter(|(found, refused)| found.stock == stock && refused.is_some()).collect();
        assert!(!met.is_empty(), "{}", STOCKS[stock]);
        for (found, _) in met {
            assert!(found.mass[0] < 0 && found.day[0] == day, "{found:?}");
            assert!(found.mass[1] == 0 || found.day[1] > day, "nothing left on that day: {found:?}");
        }
    }
    let due = |found: &Match| found.day[0] == day && found.mass[0] < 0 && (found.mass[1] == 0 || found.day[1] >= day);
    assert!(rows.iter().all(|(found, refused)| refused.is_none() || due(found)), "{rows:?}");
    // Every refusal stands in one row, also where a delivery left in parts.
    let shown: Vec<_> = rows.iter().filter_map(|(_, refused)| *refused).collect();
    assert_eq!(shown.len(), world.refused.len());
    assert!(world.refused.iter().all(|refused| shown.contains(refused)), "{shown:?}");
    // A note carries the day on which its delivery left: none on the day without a barge, and what had waited on the next one.
    let left = |day: usize| world.season.trades.iter().any(|trade| trade.mass < 0 && trade.day == day);
    assert!(!left(day) && left(day + 1), "{:?}", world.season.trades);
    // The planner had a full tank in the morning and got rid of it.
    assert!(world.season.trades.iter().any(|trade| trade.stock == 2 && trade.mass < 0 && trade.day > day));
    let last = &world.days[DAYS].account;
    assert_eq!((part(last, "price").shapley, part(last, "quality").shapley), (Q::ZERO, Q::ZERO));
    assert_ne!(part(last, "timing").shapley, Q::ZERO);
    // A refused lift that the month's plan did not foresee keeps a row, too.
    let surprise = Refused { day: 1, stock: 3, mass: -5, code: 702 };
    let other = Settled { name: "made up", days: vec![], matches: vec![], planned: plan().0, season: plan().0, refused: vec![surprise] };
    assert_eq!(deliveries(&other), [(Match { stock: 3, mass: [0; 2], day: [1; 2], good: [true; 2] }, Some(surprise))]);
    let part = |mass, day| Match { stock: 3, mass: [-2, mass], day: [1, day], good: [true; 2] };
    let split = Settled { matches: vec![part(-2, 2), part(-2, 3)], ..other };
    assert_eq!(deliveries(&split), [(part(-2, 2), Some(surprise)), (part(-2, 3), None)]);
}

/// A run without feed that changed a stock is an error of measurement, and it may not vanish.
#[test]
fn a_run_without_feed_changes_nothing() {
    assert_eq!(Run::measured(0, &[0, 0]).unwrap().change, [Q::ZERO; 2]);
    assert!(matches!(Run::measured(0, &[0, 7]), Err(GapError::NoFeed(1))));
}

/// A stock without a price refuses, even if it is empty. So does a season that holds something outside the list.
#[test]
fn a_stock_without_a_value_refuses() {
    let (plan, table) = plan();
    for stock in 0..STOCKS.len() {
        let mut gap = table.clone();
        gap.closing[stock] = None;
        assert_eq!(plan.contribution(&gap), Err(GapError::NoValue(stock)));
    }
    let mut told = worlds().remove(0);
    told.secret = Secret::usual().with("tank-101/oil-umol", 1_000_000);
    let refused = settle(&Materials::new(), &told, 1).err().unwrap();
    assert!(refused.contains("NoValue") && refused.contains("101"), "{refused}");
    // Fractions grow with every mode that ran, and the account stops at the size that was declared.
    let season = &world("all-at-once").season;
    let refused = account((&plan, &table), (season, &table), 1_000).err();
    assert!(matches!(refused, Some(GapError::TooLarge(size)) if size > 1_000), "{refused:?}");
    let mut short = table.clone();
    short.trade.pop();
    let mut late = plan.clone();
    late.trades.push(Trade { day: DAYS, stock: 0, mass: 1, good: true });
    assert_eq!(late.contribution(&short), Err(GapError::NoPrice { day: DAYS }));
}

/// Worlds with other hidden numbers behind the same gauges: the planner is sent the same bytes and makes the same moves, with the right
/// table and with a wrong one. A laboratory that says too much is found out in the first of them. The e2e script plays 300.
#[test]
fn the_planner_learns_nothing_hidden() {
    let m = &twins::season::Materials::new();
    let play = |too_high, leak, count| {
        compare(m, Usual::new(m, Arrangement::Taped, Actor::Manager { too_high }, leak).unwrap(), count, 5).unwrap()
    };
    for too_high in [0, BOOKED_TOO_HIGH] {
        let report = play(too_high, None, 5);
        assert!(report.different.is_empty() && report.unbalanced.is_empty(), "{:?}", report.different);
        let redrawn = report.redrawn.iter().filter(|(_, twins)| **twins > 0).map(|(field, _)| field.to_string());
        assert_eq!(redrawn.collect::<std::collections::BTreeSet<_>>(), hidden_fields());
        let moves = |line: &&twins::Line| line.what == "moves" && line.text.contains("Decide");
        assert!(report.usual.month.lines.iter().filter(moves).count() > 5, "it does play");
    }
    let told = play(0, Some(twins::season::Leak::LabResult), 1);
    assert_eq!(told.different.first().map(|(twin, _)| *twin), Some(0));
}

/// The notes and the tanks agree to the milligram, and each world shows the cause that was planted in it.
#[test]
fn each_world_shows_its_cause() {
    for world in played() {
        for day in &world.days {
            assert!(day.unweighed.iter().all(|rest| rest.abs() <= 5), "{} day {}: {:?}", world.name, day.day, day.unweighed);
        }
        assert_eq!(world.refused.is_empty(), world.name != "no-barge", "{:?}", world.refused);
    }
    let last = |name: &str| &world(name).days[DAYS].account;
    let shares = |name: &str| CAUSES.map(|cause| part(last(name), cause).shapley);
    let zero = Q::ZERO;
    let [price, yields, volume, _, quality] = shares("as-told");
    assert_eq!((price, quality), (zero, zero));
    // The table is rounded to one part in 10,000, and the rate moves in steps. That leaves less than 1.5% of the plan.
    let small = last("as-told").planned.div(q(100)).unwrap();
    assert!(yields < small && zero.sub(yields).unwrap() < small && zero.sub(volume).unwrap() < small, "{yields:?} {volume:?}");
    // The table's own error, for all that the plan wanted to run. What else is in the part is the rounding seen above.
    let wrong = world("wrong-table");
    let oil: i128 = wrong.planned.runs.iter().map(|run| run.feed).sum();
    let close = &prices(&worlds()[1].market, DAYS).closing;
    let known = Q::new(BOOKED_TOO_HIGH, 10_000).unwrap().mul(q(oil * (close[3].unwrap().good - close[2].unwrap().good))).unwrap();
    let found = part(last("wrong-table"), "yield").in_order;
    let rest = found.sub(known).unwrap();
    assert!(rest.max(zero.sub(rest).unwrap()) < small.div(q(10)).unwrap(), "{found:?} is not {known:?}");
    let [price, yields, _, _, quality] = shares("another-unit");
    assert!(price == zero && yields > zero && quality < zero, "more product, all of it off grade");
    let [price, _, _, _, quality] = shares("another-market");
    assert!(price != zero && quality == zero);
    assert_ne!(shares("late-cargo")[3], part(last("as-told"), "timing").shapley);
    assert!(shares("all-at-once").iter().all(|share| *share != zero));
}
