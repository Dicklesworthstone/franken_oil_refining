//! The most that any manager could have earned in a made-up month, with its proof (RC-31).
//!
//! `provisional_ceiling [SEEDS] [DAYS] [WORKERS]` bounds each of SEEDS (200) months, plays it with every cast, and prints one row for
//! each season and one line about them all.
//!
//! **Why no manager can beat it.** The problem knows every price, cargo and outage of the month before it begins. It keeps every balance of
//! mass and money, and drops or loosens each rule that is hard to write down: when in a day something happens, in what steps the rate moves,
//! what the grade of the product is. So every season that the plant can play is a point of this problem. The best point is worth at least as
//! much, and multipliers that the checker of `forl_opt` adds up in exact fractions prove how much that is at most.
//!
//! **Why that is more than an argument.** What each season really moved, to the femtogram, is put into the same rows. Every row and every
//! range must hold, and the money must be exactly what was booked. A row that fails means a wrong ceiling or a plant that leaks. Atoms are
//! checked beside it: they have no place in the solver's rows, where they would make the problem too large.
#[allow(dead_code)]
#[path = "provisional_casts.rs"]
pub mod casts;

use casts::money::desk::{self, season};
use season::{DAY_NS, Event, HOUR_NS, Materials};
use casts::{Books, Cast, FG_IN_A_MG, Kind, Luck, Outside, Played, each, outside_of, play_with_books};
use forl_gym_contract::observation_types::{Digest32, Encoder};
use forl_opt::check::{CheckError, check};
use forl_opt::horizon::{Ceiling, ceiling, cut_prices};
use forl_plan::Q;
use forl_plan::horizon::{Activity, Day, Horizon, Offer, Stock, Window, Yield, Yields};
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

pub const STOCKS: [&str; 5] = ["oil", "hydrogen", "product", "residue", "rounding"];
const OIL: usize = 0;
const GAS: usize = 1;
const PRODUCT: usize = 2;
const RESIDUE: usize = 3;
const ROUNDING: usize = 4;
pub const MODES: [&str; 2] = ["naphtha", "distillate"];

/// What ten thousand parts of oil give in each mode: product, residue, and gas that leaves, each at least and at most. The unit cracks half
/// of the oil one way and a quarter the other, and a quarter is left. The test `limits_follow_from_the_chemistry` works that out from the
/// atoms. The limits leave room for the sulfur, nitrogen, oxygen and metals that come with each cargo, however small it is.
pub const YIELDS: [[[i128; 2]; 3]; 2] = [[[7_599, 7_604], [2_500, 2_504], [117, 120]], [[7_570, 7_574], [2_500, 2_504], [147, 150]]];
pub const PARTS: i128 = 10_000;
/// Hydrogen for ten thousand parts of oil: at least what the atoms need, and at most with the nitrogen that comes along. What a run takes
/// beyond the least is lost.
pub const HYDROGEN: [i128; 2] = [221, 225];
const LIMITS: Yields = Yields::Limits(PARTS);
/// Oil that the unit takes in an hour at most, in milligrams.
pub const MOST_AN_HOUR: i128 = 67_632;
/// What rounding can add each time that something is settled, in milligrams. The unit works in whole micromoles then. That moves less than one of
/// the oil's molecules (0.34 mg) in each of its two reactions, and less than 0.2 mg of the oil's other elements. What it moves to the product
/// is missing in the residue, or the other way round, so together they gain less than one milligram.
pub const ROUNDED: i128 = 2;
/// The other milligram is for hydrogen, which counts fifty times: the two reactions take four molecules of it (0.008 mg), and the other
/// elements bring a fortieth of their own mass (0.005 mg).
const HYDROGEN_ROUNDED: i128 = 50;
/// Days in a block, and the work that one may take. Longer blocks give a lower ceiling and take longer.
pub const BLOCK: usize = 15;
pub const PIVOTS: u64 = 100_000;

/// What can be done on a day, in the order of the problem's offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Run(usize),
    Land(usize),
    Sell(usize),
    /// Product that no buyer takes as naphtha or as distillate.
    SellOff,
    /// The same, still in the tank when the month closes.
    CloseOff,
    /// What rounding takes away, and the hydrogen that a run takes beyond the least.
    Lose(usize),
    /// What rounding adds.
    Gain(usize),
}
pub const ACTS: [Act; 15] = [
    Act::Run(0),
    Act::Run(1),
    Act::Land(OIL),
    Act::Land(GAS),
    Act::Sell(PRODUCT),
    Act::Sell(RESIDUE),
    Act::SellOff,
    Act::CloseOff,
    Act::Lose(OIL),
    Act::Lose(GAS),
    Act::Lose(PRODUCT),
    Act::Lose(RESIDUE),
    Act::Gain(GAS),
    Act::Gain(PRODUCT),
    Act::Gain(RESIDUE),
];
impl Act {
    pub fn name(self) -> String {
        match self {
            Self::Run(mode) => format!("run-{}", MODES[mode]),
            Self::Land(stock) => format!("land-{}", STOCKS[stock]),
            Self::Sell(stock) => format!("sell-{}", STOCKS[stock]),
            Self::SellOff => "sell-off-grade".into(),
            Self::CloseOff => "close-off-grade".into(),
            Self::Lose(stock) => format!("lose-{}", STOCKS[stock]),
            Self::Gain(stock) => format!("gain-{}", STOCKS[stock]),
        }
    }
    fn activity(self) -> Activity {
        let part = |n| Q::new(n, PARTS).expect("the parts are not zero");
        let (mut feed, mut besides, mut loads, mut yields) = (None, vec![], vec![], vec![]);
        match self {
            Self::Run(mode) => {
                (feed, besides, loads) = (Some(OIL), vec![(GAS, part(HYDROGEN[0]))], vec![(0, Q::ONE)]);
                let whole = PARTS + HYDROGEN[0];
                let [product, residue, gas] = YIELDS[mode];
                let nominal = [product[1], residue[0], whole - product[1] - residue[0]];
                yields = [Some(PRODUCT), Some(RESIDUE), None]
                    .into_iter()
                    .zip([product, residue, gas])
                    .zip(nominal)
                    .map(|((stock, [low, high]), nominal)| Yield { stock, low: part(low), nominal: part(nominal), high: part(high) })
                    .collect();
            }
            Self::Land(stock) => yields = vec![Yield::exact(stock, Q::ONE)],
            Self::Gain(GAS) => {
                let part = |n| Q::new(n, HYDROGEN_ROUNDED).expect("a number that is not zero");
                feed = Some(ROUNDING);
                yields = vec![Yield::exact(GAS, part(1)), Yield { stock: None, ..Yield::exact(GAS, part(HYDROGEN_ROUNDED - 1)) }];
            }
            Self::Gain(stock) => (feed, yields) = (Some(ROUNDING), vec![Yield::exact(stock, Q::ONE)]),
            Self::Sell(stock) | Self::Lose(stock) => feed = Some(stock),
            Self::SellOff | Self::CloseOff => feed = Some(PRODUCT),
        }
        Activity { name: self.name(), feed, besides, lead: 0, loads, yields }
    }
}

fn up_to_a_mg(fg: i128) -> i128 {
    -(-fg).div_euclid(FG_IN_A_MG)
}

/// The month as one problem, in milligrams and in hundredths of a cent for a kilogram.
pub fn problem(m: &Materials, outside: &Outside, days: usize) -> Result<Horizon, String> {
    // The limits of the yields are those of the plant that every cast runs, and of no other.
    for (what, usual) in [("unit/severity-per-mille", 0), ("tank-1/extra-sulfur-umol", 0)] {
        if outside.secret.get(what) != usual {
            return Err(format!("the yields are not known for another {what}"));
        }
    }
    let full = season::FULL_FG.map(|fg| up_to_a_mg(fg as i128));
    let opened = desk::opened(m, &outside.secret, &season::season()).ok_or("no such season")?;
    let opening = season::stocks_fg(m, &opened.state);
    // How often a month can be settled at most, whoever manages it. All clocks strike on full hours. Between two of them a cargo can land, and
    // a standing order can end or ask to be renewed. It does each once, also after another one has replaced it, and all of them may do so on
    // one day. A wake brings one order at most for each scope: the world lets one move at an instant have what a scope runs, and takes
    // nothing but an abstention at a wake beyond those that a season pays for.
    let may_order = |seat| opened.scopes.iter().filter(|plan| plan.scope.definition.seats.contains(seat)).count() as i128;
    let orders: i128 = opened.seats.iter().map(|plan| may_order(&plan.seat) * i128::from(plan.wakes_per_season)).sum();
    let mut settled = 24 * days as i128 + 2 * orders;
    let mut runs = vec![[true; 24]; days];
    for (at, event) in &outside.secret.outside {
        if let Event::Outage { hours } = event {
            if at.0 % HOUR_NS != 0 {
                return Err("an outage does not start on a full hour".into());
            }
            for hour in (at.0 / HOUR_NS..).take(*hours as usize).map(|hour| hour as usize).filter(|hour| hour / 24 < days) {
                runs[hour / 24][hour % 24] = false;
            }
        }
    }
    let mut lots = vec![[0; 2]; days];
    for cargo in 1..=season::CARGOES {
        let [oil, hydrogen, late] = ["oil-umol", "hydrogen-umol", "delay-minutes"].map(|what| outside.secret.get(&format!("cargo-{cargo}/{what}")));
        let day = 3 * cargo as usize + late as usize / (24 * 60);
        if day < days {
            settled += i128::from(late % 60 != 0);
            for (lot, stock) in lots[day].iter_mut().zip([m.oil(oil), m.gas(hydrogen)]) {
                *lot += up_to_a_mg(season::weight(m, &stock));
            }
        }
    }
    let rounding = ROUNDED * settled;
    let most_run = 24 * MOST_AN_HOUR;
    // Nobody pays for rounding.
    let worth = |prices: &[i128]| [prices, &[0]].concat();
    let day = |day: usize| {
        let prices = outside.market[day];
        let barge = !outside.secret.closed.contains(&(day as i64));
        let offer = |act: &Act| {
            let (maximum, profit) = match *act {
                // The hours in which the unit is up are the limit.
                Act::Run(_) => (most_run, 0),
                Act::Land(stock) => (lots[day][stock], -prices[stock]),
                Act::Sell(stock) => (if barge { full[stock] + most_run } else { 0 }, prices[stock]),
                Act::SellOff => (if barge { full[PRODUCT] + most_run } else { 0 }, off_grade(prices[PRODUCT])),
                Act::CloseOff if day + 1 == days => (full[PRODUCT], off_grade(outside.market[days][PRODUCT])),
                Act::CloseOff => (0, 0),
                // The part of a milligram that the tank opens with.
                Act::Lose(OIL) => (1, 0),
                Act::Lose(GAS) => ((HYDROGEN[1] - HYDROGEN[0]) * most_run / PARTS + rounding, 0),
                Act::Lose(_) | Act::Gain(_) => (rounding, 0),
            };
            Offer { maximum: Some(maximum), profit }
        };
        Day {
            limits: vec![runs[day].iter().filter(|&&runs| runs).count() as i128 * MOST_AN_HOUR],
            arrivals: vec![],
            offers: ACTS.iter().map(offer).collect(),
            marks: worth(&prices),
        }
    };
    Ok(Horizon {
        context: Digest32::of("forl.provisional-ceiling.problem.v1", &(days as u64).to_le_bytes()),
        units: vec!["unit".into()],
        stocks: STOCKS
            .iter()
            .zip(full.into_iter().chain([rounding]))
            .map(|(name, full)| Stock { name: (*name).into(), minimum: 0, maximum: full })
            .collect(),
        activities: ACTS.iter().map(|act| act.activity()).collect(),
        days: (0..days).map(day).collect(),
        opening: opening[..4].iter().map(|&fg| up_to_a_mg(fg)).chain([rounding]).collect(),
        closing: worth(&outside.market[days]),
        overnight: false,
    })
}

fn off_grade(price: i128) -> i128 {
    price * casts::money::OFF_GRADE.0 / casts::money::OFF_GRADE.1
}

/// A month's ceiling, and all that its proof needs.
pub struct Bounded {
    pub horizon: Horizon,
    pub ceiling: Ceiling,
    /// Of the multipliers of all blocks.
    pub multipliers: Digest32,
}

/// Bound a problem block by block. An error means that this month has no ceiling, and says why.
pub fn bound(horizon: Horizon, block: usize, pivots: u64) -> Result<Bounded, String> {
    let ceiling = ceiling(&horizon, block, pivots, LIMITS, |cut| cut_prices(&horizon, cut, pivots)).map_err(|refusal| format!("{refusal:?}"))?;
    let multipliers = digest(ceiling.blocks.iter().flat_map(|block| block.certificate.dual()));
    Ok(Bounded { horizon, ceiling, multipliers })
}

pub fn digest<'a>(multipliers: impl Iterator<Item = &'a Q>) -> Digest32 {
    let mut out = Encoder::new();
    for price in multipliers {
        out.field(&price.num().to_le_bytes());
        out.field(&price.den().to_le_bytes());
    }
    Digest32::of("forl.provisional-ceiling.multipliers.v1", &out.into_bytes())
}

/// What is wrong with a season, or with its ceiling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// A row of the problem does not hold, and by how much.
    Row(String, Q),
    /// An amount is outside its range.
    Range(String, Q),
    /// The season did something that the problem has no place for.
    NoPlace(String),
    /// Between two midnights the atoms of an element (or ash, 119) do not add up, and by how many nanomoles (or micrograms).
    Atoms { midnight: usize, element: usize, missing: i128 },
    /// The atoms of something weigh other than its mass says.
    Mass { midnight: usize, what: &'static str, missing_fg: i128 },
    /// What the flows are worth is not what was booked.
    Money { flows: Q, booked: Q },
    Arithmetic(String),
}

impl std::fmt::Display for Wrong {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Row(row, _) => write!(out, "row {row} does not hold"),
            Self::Range(column, _) => write!(out, "{column} is outside its range"),
            Self::NoPlace(flow) => write!(out, "nothing allows {flow}"),
            Self::Atoms { midnight, element, .. } => write!(out, "element {element} does not add up at midnight {midnight}"),
            Self::Mass { midnight, what, .. } => write!(out, "the {what} do not weigh what their atoms do at midnight {midnight}"),
            Self::Money { .. } => write!(out, "the money is not what was booked"),
            Self::Arithmetic(why) => out.write_str(why),
        }
    }
}

fn mg(fg: i128) -> Q {
    Q::new(fg, FG_IN_A_MG).expect("a milligram is not zero")
}

/// Everything that a season moved, by the name of the problem's column.
fn flows(horizon: &Horizon, books: &Books) -> Result<BTreeMap<String, Q>, forl_plan::Arithmetic> {
    let days = horizon.days.len();
    let mut flows = BTreeMap::new();
    let mut put = |name: String, amount: Q| {
        if amount != Q::ZERO {
            assert!(flows.insert(name, amount).is_none(), "one amount for each column");
        }
    };
    let on = |day: usize, at: forl_gym_contract::observation_types::SimTimeNs| at.0.div_euclid(DAY_NS) as usize == day;
    let mut rounding = Q::integer(horizon.opening[ROUNDING]);
    for day in 0..days {
        let name = |act: Act| format!("{day}.{}", act.name());
        let mut lost = [Q::ZERO; 4];
        let mut gained = [Q::ZERO; 4];
        if day == 0 {
            // The problem opens with whole milligrams.
            for (stock, lost) in lost.iter_mut().enumerate() {
                *lost = Q::integer(horizon.opening[stock]).sub(mg(books.midnights[0].stocks[stock]))?;
            }
        }
        for mode in 0..MODES.len() {
            let limits = &horizon.activities[mode];
            let changed = |stock: usize| mg(books.midnights[day + 1].ran[mode][stock] - books.midnights[day].ran[mode][stock]);
            let run = changed(OIL).neg()?;
            put(name(Act::Run(mode)), run);
            let beyond = changed(GAS).neg()?.sub(run.mul(limits.besides[0].1)?)?;
            let side = if beyond < Q::ZERO { &mut gained } else { &mut lost };
            side[GAS] = side[GAS].add(beyond.max(beyond.neg()?))?;
            for limits in limits.yields.iter().filter(|limits| limits.stock.is_some()) {
                let stock = limits.stock.expect("it has one");
                let [low, high] = [run.mul(limits.low)?, run.mul(limits.high)?];
                let made = changed(stock).max(low).min(high);
                put(format!("{}.{}", name(Act::Run(mode)), STOCKS[stock]), made);
                let rest = changed(stock).sub(made)?;
                let side = if rest > Q::ZERO { &mut gained } else { &mut lost };
                side[stock] = side[stock].add(rest.max(rest.neg()?))?;
            }
        }
        gained[GAS] = gained[GAS].mul(Q::integer(HYDROGEN_ROUNDED))?;
        for stock in 0..4 {
            put(name(Act::Lose(stock)), lost[stock]);
            put(name(Act::Gain(stock)), gained[stock]);
            rounding = rounding.sub(gained[stock])?;
        }
        put(format!("{day}.stock.{}", STOCKS[ROUNDING]), rounding);
        for stock in [OIL, GAS] {
            let landed = books.landed.iter().filter(|lot| on(day, lot.0)).map(|lot| lot.1[stock] as i128);
            put(name(Act::Land(stock)), mg(landed.sum()));
        }
        for (act, tank, on_grade) in [(Act::Sell(PRODUCT), 3, true), (Act::SellOff, 3, false), (Act::Sell(RESIDUE), 4, true)] {
            let sold = books.loaded.iter().filter(|note| on(day, note.at) && note.tank == tank && note.on_grade == on_grade);
            put(name(act), mg(sold.map(|note| note.mass_fg as i128).sum()));
        }
        // A cargo that lands at midnight belongs to the day that begins, and the books were read after it.
        let mut left = [0, 1, 2, 3].map(|stock| books.midnights[day + 1].stocks[stock]);
        for season::Landed(_, lot) in books.landed.iter().filter(|lot| lot.0.0 == (day as i64 + 1) * DAY_NS) {
            left[OIL] -= lot[OIL] as i128;
            left[GAS] -= lot[GAS] as i128;
        }
        if day + 1 == days && !books.good[1] {
            put(name(Act::CloseOff), mg(left[PRODUCT]));
            left[PRODUCT] = 0;
        }
        for (stock, left) in left.into_iter().enumerate() {
            put(format!("{day}.stock.{}", STOCKS[stock]), mg(left));
        }
    }
    Ok(flows)
}

/// Every midnight's atoms: what was there and came in is there or has left, element by element, and each sum weighs what the books say.
pub fn atoms_add_up(m: &Materials, books: &Books) -> Result<(), Wrong> {
    for (midnight, pair) in (1..).zip(books.midnights.windows(2)) {
        let between = |k: usize| {
            let [before, now] = [0, 1].map(|at: usize| &pair[at].elements[k].0);
            season::Elements(now.iter().zip(before).map(|(now, before)| now - before).collect())
        };
        let [came, gas, sold, held] = [0, 1, 2, 3].map(between);
        for element in 0..held.0.len() {
            let missing = came.0[element] - gas.0[element] - sold.0[element] - held.0[element];
            if missing != 0 {
                return Err(Wrong::Atoms { midnight, element, missing });
            }
        }
        let (from, to) = ((midnight as i64 - 1) * DAY_NS, midnight as i64 * DAY_NS);
        let landed: u128 = books.landed.iter().filter(|lot| from < lot.0.0 && lot.0.0 <= to).flat_map(|lot| lot.1).sum();
        let loaded: u128 = books.loaded.iter().filter(|note| from <= note.at.0 && note.at.0 < to).map(|note| note.mass_fg).sum();
        for (what, elements, mass) in [("cargoes", &came, landed as i128), ("sales", &sold, loaded as i128)] {
            let missing_fg = mass - elements.mass_fg(m);
            if missing_fg != 0 {
                return Err(Wrong::Mass { midnight, what, missing_fg });
            }
        }
    }
    for (midnight, books) in books.midnights.iter().enumerate() {
        let missing_fg = books.stocks.iter().sum::<i128>() - books.elements[3].mass_fg(m);
        if missing_fg != 0 {
            return Err(Wrong::Mass { midnight, what: "stocks", missing_fg });
        }
    }
    Ok(())
}

impl Bounded {
    /// The windows of the proof, compiled again from the month.
    fn windows(&self) -> impl Iterator<Item = (Window, &[Q])> {
        self.ceiling.blocks.iter().map(|block| {
            let days = block.attempt.days.clone();
            let opening = self.ceiling.cuts.get(&days.start).map(Vec::as_slice);
            let closing = self.ceiling.cuts.get(&days.end).unwrap_or(&self.horizon.closing);
            let window = self.horizon.compile(days, opening, closing, LIMITS).expect("it compiled before");
            (window, block.certificate.dual())
        })
    }
    /// What no manager's month earns more than.
    pub fn earned(&self, books: &Books) -> Result<Q, forl_plan::Arithmetic> {
        Q::integer(self.ceiling.bound).sub(self.opening_worth(books)?)
    }
    /// The product counts as off grade if the season opens with such a mixture.
    fn opening_worth(&self, books: &Books) -> Result<Q, forl_plan::Arithmetic> {
        let price = |(stock, &price): (usize, &i128)| if stock == PRODUCT && !books.good[0] { off_grade(price) } else { price };
        let prices = self.horizon.marks(0).iter().enumerate().map(price);
        let stocks = books.midnights[0].stocks.iter().zip(prices);
        stocks.map(|(&fg, price)| mg(fg).mul(Q::integer(price))).try_fold(Q::ZERO, |sum, worth| sum.add(worth?))
    }

    /// Put what a season moved into every row of the problem, and into the balances of its atoms. If all hold and the money is what was
    /// booked, the season is below the ceiling by the checker's own sums.
    pub fn holds(&self, m: &Materials, books: &Books, booked: Q) -> Result<(), Wrong> {
        atoms_add_up(m, books)?;
        self.rows_hold(books, booked)
    }

    pub fn rows_hold(&self, books: &Books, booked: Q) -> Result<(), Wrong> {
        let sums = |error| Wrong::Arithmetic(format!("{error:?}"));
        let mut flows = flows(&self.horizon, books).map_err(sums)?;
        let (mut worth, mut most) = (Q::ZERO, 0);
        for (window, multipliers) in self.windows() {
            let first = window.days().start;
            // What one block closes with, the next one opens with.
            for stock in STOCKS.iter().filter(|_| first > 0) {
                let left = flows.remove(&format!("{}.stock.{stock}", first - 1)).unwrap_or(Q::ZERO);
                flows.insert(format!("opening.{stock}"), left);
            }
            let columns = window.problem().variables();
            let last = format!("{}.stock.", window.days().end - 1);
            let take = |name: &String| {
                // The next block still needs what this one closes with.
                let amount = if name.starts_with(&last) { flows.get(name).copied() } else { flows.remove(name) };
                amount.unwrap_or(Q::ZERO)
            };
            let amounts: Vec<_> = columns.iter().map(|column| &column.name).map(take).collect();
            let found = check(window.problem(), &amounts, multipliers).map_err(|error| match error {
                CheckError::RowViolation { row, slack } => Wrong::Row(window.problem().rows()[row].name.clone(), slack),
                CheckError::OutsideBox { column } => Wrong::Range(columns[column].name.clone(), amounts[column]),
                other => Wrong::Arithmetic(format!("{other:?}")),
            })?;
            worth = worth.add(found.lower()).map_err(sums)?;
            most += found.upper().ok_or_else(|| Wrong::Arithmetic("a block without a bound".into()))?.ceil();
        }
        let last = format!("{}.stock.", self.horizon.days.len() - 1);
        if let Some(name) = flows.keys().find(|name| !name.starts_with(&last)) {
            return Err(Wrong::NoPlace(name.clone()));
        }
        assert_eq!(most, self.ceiling.bound, "the multipliers give the ceiling again");
        let flows = worth.sub(self.opening_worth(books).map_err(sums)?).map_err(sums)?;
        if flows != booked {
            return Err(Wrong::Money { flows, booked });
        }
        assert!(worth <= Q::integer(most), "the checker has shown that this cannot be");
        Ok(())
    }
}

/// One month: its ceiling, and each cast's season with what is wrong with it.
pub struct Month {
    pub seed: u64,
    /// What no manager earns more than, and the digest of the multipliers, or why there is no ceiling.
    pub ceiling: Result<(Q, Digest32), String>,
    pub seasons: Vec<Result<(Played, Option<Wrong>), String>>,
}

pub fn month(m: &Materials, kind: Kind, seed: u64, days: usize) -> Month {
    let outside = outside_of(kind, &Luck::Addressed(seed), days);
    let bounded = problem(m, &outside, days).and_then(|horizon| bound(horizon, BLOCK, PIVOTS));
    let mut most = Err("no season was played".to_owned());
    let seasons = Cast::ALL.map(|cast| {
        let (played, books) = play_with_books(m, seed, cast, &outside, days)?;
        let wrong = match &bounded {
            Ok(bounded) => {
                most = bounded.earned(&books).map(|earned| (earned, bounded.multipliers)).map_err(|error| format!("{error:?}"));
                bounded.holds(m, &books, played.earned).err()
            }
            Err(why) => {
                most = Err(why.clone());
                atoms_add_up(m, &books).err()
            }
        };
        Ok((played, wrong))
    });
    Month { seed, ceiling: most, seasons: seasons.into() }
}

/// What no manager earns more than in this month. The idle cast plays it, because the stocks at the start are read off a season.
pub fn ceiling_of(m: &Materials, seed: u64, outside: &Outside, days: usize) -> Result<Q, String> {
    let bounded = problem(m, outside, days).and_then(|horizon| bound(horizon, BLOCK, PIVOTS))?;
    let (_, books) = play_with_books(m, seed, Cast::Idle, outside, days)?;
    bounded.earned(&books).map_err(|error| format!("{error:?}"))
}

/// The first `seeds` months, each with its ceiling and a season of every cast.
pub fn study(m: &Materials, seeds: u64, days: usize, workers: usize) -> Vec<Month> {
    study_of(m, Kind::Plain, 1..=seeds, days, workers)
}

/// The same for months of either kind, from one number to another.
pub fn study_of(m: &Materials, kind: Kind, seeds: RangeInclusive<u64>, days: usize, workers: usize) -> Vec<Month> {
    let seeds: Vec<_> = seeds.collect();
    each(&seeds, workers, |&seed| month(m, kind, seed, days))
}

/// What could be earned in a month and what each cast earned, in cents.
pub type Row = [f64; 1 + CASTS];
pub const CASTS: usize = Cast::ALL.len();

pub fn cents(amount: Q) -> f64 {
    amount.round_even() as f64 / 1e8
}

/// How much of what the idle cast left to earn each cast got: the sum of all months divided by the sum of all months. Nothing, if idle left
/// nothing.
pub fn shares(rows: &[Row]) -> Option<[f64; CASTS]> {
    let sum = |k: usize| rows.iter().map(|row| row[k] - row[1]).sum::<f64>();
    (sum(0) > 0.0).then(|| std::array::from_fn(|k| sum(1 + k) / sum(0)))
}

#[allow(dead_code, reason = "the tests include this file")]
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut number = |usual: usize| args.next().map_or(Ok(usual), |text| text.parse().map_err(|_| format!("not a number: {text}")));
    let (seeds, days) = (number(200)?, number(30)?);
    let workers = number(std::thread::available_parallelism().map_or(1, usize::from))?;
    let months = study(&Materials::new(), seeds as u64, days, workers);
    let plain = |text: String| text.replace([',', '"', '\n'], " ");
    println!("# file ceiling.csv");
    println!("seed,ceiling,multipliers_digest,cast,contribution,first_violated_row,share");
    let mut rows: Vec<Row> = Vec::new();
    for month in &months {
        let most = month.ceiling.as_ref().ok().map(|(most, _)| cents(*most));
        let earned = month.seasons.iter().map(|season| match season {
            Ok((played, None)) => Some(cents(played.earned)),
            _ => None,
        });
        let row: Option<Row> = std::iter::once(most).chain(earned).collect::<Option<Vec<_>>>().and_then(|row| row.try_into().ok());
        let parts = row.and_then(|row| shares(&[row]));
        rows.extend(row);
        let (most, digest) = match &month.ceiling {
            Ok((most, digest)) => (most.ceil().to_string(), digest.to_string()),
            Err(why) => ("no ceiling".into(), plain(why.clone())),
        };
        for (k, (season, cast)) in month.seasons.iter().zip(Cast::ALL).enumerate() {
            let (earned, wrong) = match season {
                Ok((played, wrong)) => {
                    let wrong = wrong.as_ref().map_or("none".into(), |wrong| plain(format!("{wrong}: {wrong:?}")));
                    (played.earned.round_even().to_string(), wrong)
                }
                Err(why) => (String::new(), plain(why.clone())),
            };
            let share = parts.map_or(String::new(), |parts| format!("{:.6}", parts[k]));
            println!("{},{most},{digest},{},{earned},{wrong},{share}", month.seed, cast.name());
        }
    }
    println!("# file shares.csv");
    println!("cast,share_of_what_idle_left_to_earn,months");
    if let Some(shares) = shares(&rows) {
        for (cast, share) in Cast::ALL.iter().zip(shares) {
            println!("{},{share:.6},{}", cast.name(), rows.len());
        }
    }
    Ok(())
}
