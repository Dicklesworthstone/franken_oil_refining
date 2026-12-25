//! The month in money (RC-10.2): what it earned, what the plan said, and which of five causes made the difference.
//!
//! `provisional_money gap [DAYS]` plays DAYS (30) once in each of seven worlds. In the first everything is as the manager's book says. In
//! the next five one thing is not: its yield table, the unit, the market, a cargo's day, or the barge of one day. In the last the first four of
//! these are wrong at once. Prints a row for each cause at each midnight, one for each stock at the start and the close, and one for each
//! delivery, with the code if the world refused it.
//!
//! The plan is made before the season opens: the manager's own planner plays the book against itself, five days at a time. The season is
//! settled from delivery notes and from what the unit did to the tanks, each weighed to the milligram, at a price table that was frozen before.
#[allow(dead_code)]
#[path = "provisional_planner.rs"]
pub mod desk;

use desk::season::{Materials, Runner, Secret, Simulation, is_buffer, is_valued, on_grade, stocks_fg, weight};
use desk::{Book, Manager, PARTS, Plan, Stocks, exact, play_watched, runner};
use forl_plan::Q;
use forl_plan::gap::{Account, GapError, Line, Match, Part, Prices, Run, Season, Trade, account, matched};
use forl_world::provisional::Verdict;

/// The unit's off-gas is worth nothing. That is a price like the others, and not the lack of one.
pub const STOCKS: [&str; 5] = ["oil", "hydrogen", "product", "residue", "off-gas"];
const OIL: usize = 0;
const HYDROGEN: usize = 1;
const PRODUCT: usize = 2;
/// Product that no buyer takes as naphtha or as distillate brings four fifths.
pub const OFF_GRADE: (i128, i128) = (4, 5);
/// No denominator may grow past this. A month needs far less: it is the product of what the unit ran in each mode.
pub const LARGEST: i128 = 1 << 80;

/// A world, and the book that the manager holds in it.
pub struct World {
    pub name: &'static str,
    pub secret: Secret,
    pub book: Book,
    /// The prices of each midnight, by which the season is settled.
    pub market: Vec<Stocks>,
}

/// The table's error in the worlds where it is wrong: this many parts of the oil are booked as product and come out as residue.
pub const BOOKED_TOO_HIGH: i128 = 200;

/// The day on which one world has no barge. The plan ships from both tanks on it.
pub const NO_BARGE: i64 = 7;

pub fn worlds() -> Vec<World> {
    let told = || World {
        name: "as-told",
        secret: Secret::usual(),
        book: Book::month(1),
        market: Book::month(1).prices,
    };
    let wrong_table = |mut book: Book| {
        book.book_too_much(BOOKED_TOO_HIGH);
        book
    };
    let severe = |secret: Secret| secret.with("unit/severity-per-mille", 1000);
    let late = |secret: Secret| secret.with("cargo-2/delay-minutes", 2 * 24 * 60);
    vec![
        told(),
        World { name: "wrong-table", book: wrong_table(Book::month(1)), ..told() },
        World { name: "another-unit", secret: severe(Secret::usual()), ..told() },
        World { name: "another-market", market: Book::month(2).prices, ..told() },
        World { name: "late-cargo", secret: late(Secret::usual()), ..told() },
        World { name: "no-barge", secret: Secret { closed: vec![NO_BARGE], ..Secret::usual() }, ..told() },
        World {
            name: "all-at-once",
            secret: late(severe(Secret::usual())),
            book: wrong_table(Book::month(1)),
            market: Book::month(2).prices,
        },
    ]
}

/// The price table for the first `days` days. Stock counts at the price of its own midnight, at the start and at the close.
pub fn prices(market: &[Stocks], days: usize) -> Prices {
    let lines = |prices: &Stocks| {
        let line = |(stock, &price): (usize, &i128)| match stock {
            PRODUCT => Some(Line { good: price, off: price * OFF_GRADE.0 / OFF_GRADE.1 }),
            _ => Some(Line::flat(price)),
        };
        prices.iter().enumerate().map(line).chain([Some(Line::flat(0))]).collect::<Vec<_>>()
    };
    Prices {
        trade: market[..=days].iter().map(lines).collect(),
        opening: lines(&market[0]),
        closing: lines(&market[days]),
    }
}

/// The plan of the whole month: what the manager would do if every gauge read what its own book expects. The gas in the buffer comes and goes
/// within a day, and the plan leaves it as it was.
pub fn budget(book: &Book, opening: [i128; 5], days: usize) -> Result<Vec<Season>, String> {
    let mut trades = Vec::new();
    let mut feed = [0; 2];
    let [oil, hydrogen, product, residue, _] = opening;
    let mut stocks = [oil, hydrogen, product, residue].map(Q::integer);
    let mut seasons = Vec::new();
    let mut solver = exact();
    let mut plan: Option<Plan> = None;
    // Without the oil that the plan leaves on the ship.
    let landing = |midnight: usize, left: i128| {
        let lots = book.cargoes.iter().filter(move |(day, _)| *day == midnight);
        let trade = |day: usize, stock, mass| Trade { day, stock, mass, good: true };
        lots.flat_map(move |(day, lot)| [trade(*day, OIL, lot[OIL] - left), trade(*day, HYDROGEN, lot[HYDROGEN])]).filter(|trade| trade.mass != 0)
    };
    let mut left = 0;
    let change = |mode: usize| {
        let mode = book.table[mode];
        [-PARTS, -mode.hydrogen, mode.product, mode.residue, 0].map(|n| Q::new(n, PARTS).expect("a positive denominator"))
    };
    for day in 0..=days {
        let error = |error| format!("{error:?}");
        for trade in landing(day, left) {
            stocks[trade.stock] = stocks[trade.stock].add(Q::integer(trade.mass)).map_err(error)?;
            trades.push(trade);
        }
        seasons.push(Season {
            opening: opening.into(),
            trades: trades.clone(),
            runs: [0, 1].map(|mode| Run { feed: feed[mode], change: change(mode).into() }).into(),
            good: [vec![true; 5], vec![true; 5]],
        });
        if day == days {
            break;
        }
        if plan.as_ref().and_then(|plan| plan.today(day)).is_none() {
            let horizon = book.problem(day, stocks.map(Q::floor));
            plan = Some(Plan::checked(&horizon, day, &solver(&horizon)?)?);
        }
        let today = plan.as_ref().and_then(|plan| plan.today(day)).ok_or("a day without a plan")?;
        left = today.left;
        for mode in [0, 1] {
            feed[mode] += today.run[mode];
            for (stock, part) in stocks.iter_mut().zip(change(mode)) {
                let changed = part.mul(Q::integer(today.run[mode])).map_err(error)?;
                *stock = stock.add(changed).map_err(error)?;
            }
        }
        for (stock, mass) in (PRODUCT..).zip(today.lift).filter(|(_, mass)| *mass > 0) {
            stocks[stock] = stocks[stock].sub(Q::integer(mass)).map_err(error)?;
            trades.push(Trade { day, stock, mass: -mass, good: true });
        }
    }
    Ok(seasons)
}

/// Femtograms to milligrams, to the nearest.
pub fn weigh(fg: i128) -> i128 {
    (fg + 500_000_000_000).div_euclid(1_000_000_000_000)
}

/// Stocks that the season holds anywhere else, by name. None of them has a value line.
pub fn unvalued(world: &Simulation<'_>, m: &Materials) -> Vec<String> {
    let tanks = world.state().farm().tanks().iter().filter(|(id, _)| !is_valued(id));
    let others = tanks.filter(|(_, tank)| tank.mass_fg() > 0).map(|(id, _)| format!("{id:?}"));
    let units = world.state().process().holdups.iter().filter(|(unit, _)| !is_buffer(unit));
    let held = units.filter(|(_, holdups)| holdups.iter().any(|holdup| weight(m, &holdup.inventory) > 0));
    others.chain(held.map(|(id, _)| format!("{id:?}"))).collect()
}

/// The season so far, by its delivery notes and by what the unit did to the tanks. It is settled at a midnight, before the moves of that
/// midnight.
pub fn actual(world: &Simulation<'_>, m: &Materials, opening: [i128; 5], good_opening: bool) -> Result<Season, GapError> {
    actual_by(weigh, world, m, opening, good_opening)
}

/// The same with a scale of the caller's own. It takes femtograms, and `opening` is in what it gives.
pub fn actual_by(
    weigh: impl Fn(i128) -> i128 + Copy,
    world: &Simulation<'_>,
    m: &Materials,
    opening: [i128; 5],
    good_opening: bool,
) -> Result<Season, GapError> {
    if !unvalued(world, m).is_empty() {
        return Err(GapError::NoValue(STOCKS.len()));
    }
    let (plant, control) = (world.driver().plant(), world.driver().control());
    let day = |at: forl_gym_contract::observation_types::SimTimeNs| (at.0 / desk::season::DAY_NS) as usize;
    let bought = plant.landed.values().flat_map(|desk::season::Landed(at, lot)| {
        [OIL, HYDROGEN].map(|stock| Trade { day: day(*at), stock, mass: weigh(lot[stock] as i128), good: true })
    });
    let sold = control.loaded.values().map(|note| Trade {
        day: day(note.at),
        stock: usize::from(note.tank) - 1,
        mass: -weigh(note.mass_fg as i128),
        good: note.on_grade,
    });
    let good = |product: bool| vec![true, true, product, true, true];
    Ok(Season {
        opening: opening.into(),
        trades: bought.chain(sold).filter(|trade| trade.mass != 0).collect(),
        runs: plant.ran.iter().map(|ran| Run::measured(-weigh(ran[OIL]), &ran.map(weigh))).collect::<Result<_, _>>()?,
        good: [good(good_opening), good(on_grade(m, world.state()))],
    })
}

/// One midnight of a world in money.
pub struct Day {
    pub day: usize,
    pub account: Account,
    /// What the tanks hold less what the notes say, in milligrams.
    pub unweighed: [i128; 5],
}

pub struct Settled {
    pub name: &'static str,
    pub days: Vec<Day>,
    pub matches: Vec<Match>,
    pub planned: Season,
    pub season: Season,
    pub refused: Vec<Refused>,
}

/// A lift that the world refused. The mass counts down, like that of a sale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    pub day: usize,
    pub stock: usize,
    pub mass: i128,
    pub code: u16,
}

/// Each delivery as planned and as it came, with the refusal that it met on its planned day, unless it had left before. A refused lift that
/// the month's plan did not foresee has a row of its own, without a mass on either side. A lift is refused whole and stands in one row, also
/// where the planned delivery left in parts later, so the refused masses can be added up.
pub fn deliveries(world: &Settled) -> Vec<(Match, Option<Refused>)> {
    let mut left = world.refused.clone();
    let mut rows = Vec::new();
    for &found in &world.matches {
        let met = left.iter().position(|refused| {
            let due = found.mass[0] != 0 && (found.day[0], found.stock) == (refused.day, refused.stock);
            due && (found.mass[1] == 0 || found.day[1] > refused.day)
        });
        rows.push((found, met.map(|at| left.remove(at))));
    }
    let alone = |refused: Refused| {
        (Match { stock: refused.stock, mass: [0; 2], day: [refused.day; 2], good: [true; 2] }, Some(refused))
    };
    rows.extend(left.into_iter().map(alone));
    rows
}

/// Play a world and settle it at every midnight.
pub fn settle(m: &Materials, world: &World, days: usize) -> Result<Settled, String> {
    let mut manager = Manager::new(&world.book, exact());
    let mut seasons = Vec::new();
    let mut start = None;
    let mut watch = |runner: &Runner<'_>| {
        let world = runner.world().expect("an open season");
        let held = stocks_fg(m, world.state()).map(weigh);
        let &mut (opening, good) = start.get_or_insert((held, on_grade(m, world.state())));
        let season = actual(world, m, opening, good).map_err(|error| format!("{error:?}: {:?}", unvalued(world, m)))?;
        seasons.push((season, held));
        Ok(())
    };
    play_watched(&mut runner(m, world.secret.clone()), &mut manager, days as i64, &mut watch)?;
    let (opening, _) = start.ok_or("no midnight")?;
    let plans = budget(&world.book, opening, days)?;
    let mut settled = Vec::new();
    for (day, (planned, (season, held))) in plans.iter().zip(&seasons).enumerate() {
        let (book, market) = (prices(&world.book.prices, day), prices(&world.market, day));
        let account = account((planned, &book), (season, &market), LARGEST).map_err(|error| format!("day {day}: {error:?}"))?;
        let noted = season.closing().map_err(|error| format!("{error:?}"))?;
        settled.push(Day { day, account, unweighed: [0, 1, 2, 3, 4].map(|k| held[k] - noted[k].round_even()) });
    }
    let refused = manager.sent.iter().filter_map(|sent| match (sent.lift, &sent.verdict) {
        (Some((stock, mass)), Some(Verdict::Refused { code, .. })) => Some(Refused { day: sent.day, stock, mass: -mass, code: *code }),
        _ => None,
    });
    let (planned, season) = (plans[days].clone(), seasons.pop().ok_or("no midnight")?.0);
    Ok(Settled { name: world.name, days: settled, matches: matched(&planned, &season), planned, season, refused: refused.collect() })
}

/// Money is rounded here and nowhere before. A unit is a hundredth of a cent for a kilogram, times a milligram.
fn money(amount: Q) -> i128 {
    amount.round_even()
}

#[allow(dead_code, reason = "the tests include this file")]
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some("gap") {
        return Err("usage: provisional_money gap [DAYS]".into());
    }
    let days = args.next().map_or(Ok(30), |text| text.parse().map_err(|_| format!("not a number: {text}")))?;
    let m = Materials::new();
    let settled = std::thread::scope(|scope| {
        let m = &m;
        let running: Vec<_> = worlds().into_iter().map(|world| scope.spawn(move || settle(m, &world, days))).collect();
        running.into_iter().map(|world| world.join().expect("a world panicked")).collect::<Result<Vec<_>, _>>()
    })?;
    println!("# file gap.csv");
    println!("world,day,planned,realised,gap,cause,in_order,shapley,lowest,highest,note,largest_denominator,largest_unweighed_mg");
    for world in &settled {
        for Day { day, account, unweighed } in &world.days {
            let failed = |error| format!("{error:?}");
            let gap = account.gap().map_err(failed)?;
            for part in [|part: &Part| part.in_order, |part: &Part| part.shapley] {
                let sum = account.parts.iter().try_fold(Q::ZERO, |sum, one| sum.add(part(one))).map_err(failed)?;
                if sum != gap {
                    return Err(format!("{} day {day}: the parts add up to {sum:?} and not to {gap:?}", world.name));
                }
            }
            for part in &account.parts {
                println!(
                    "{},{day},{},{},{},{},{},{},{},{},{},{},{}",
                    world.name,
                    money(account.planned),
                    money(account.realised),
                    money(gap),
                    part.cause,
                    money(part.in_order),
                    money(part.shapley),
                    money(part.range.0),
                    money(part.range.1),
                    if part.order_dependent() { "order-dependent" } else { "" },
                    account.largest_denominator,
                    unweighed.iter().map(|rest| rest.abs()).max().unwrap_or(0),
                );
            }
        }
    }
    println!("# file stocks.csv");
    println!("world,side,stock,opening_mg,opening_price,closing_mg,closing_on_grade,closing_price,closing_worth");
    for (world, told) in settled.iter().zip(worlds()) {
        for (side, season, market) in [("plan", &world.planned, &told.book.prices), ("season", &world.season, &told.market)] {
            let table = prices(market, days);
            let closing = season.closing().map_err(|error| format!("{error:?}"))?;
            for (stock, name) in STOCKS.into_iter().enumerate() {
                let line = |lines: &[Option<Line>], end: usize| {
                    let line = lines[stock].ok_or("a stock without a price")?;
                    Ok::<_, String>(if season.good[end][stock] { line.good } else { line.off })
                };
                let (opening, close) = (line(&table.opening, 0)?, line(&table.closing, 1)?);
                let worth = closing[stock].mul(Q::integer(close)).map_err(|error| format!("{error:?}"))?;
                println!(
                    "{},{side},{name},{},{opening},{},{},{close},{}",
                    world.name, season.opening[stock], money(closing[stock]), season.good[1][stock], money(worth)
                );
            }
        }
    }
    println!("# file deliveries.csv");
    println!("world,stock,planned_mg,actual_mg,planned_day,actual_day,on_grade,refused_day,refused_mg,code");
    for world in &settled {
        for (found, refused) in deliveries(world) {
            let day = |side: usize| if found.mass[side] == 0 { String::new() } else { found.day[side].to_string() };
            println!(
                "{},{},{},{},{},{},{},{}",
                world.name,
                STOCKS[found.stock],
                found.mass[0],
                found.mass[1],
                day(0),
                day(1),
                found.good[1],
                refused.map_or(",,".into(), |refused| format!("{},{},{}", refused.day, refused.mass, refused.code))
            );
        }
    }
    Ok(())
}
