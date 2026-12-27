//! The month is closed: what its manager would have earned if all had come as expected on the first morning, what it did earn, and why the two are
//! apart (RC-39, a first part of NS-02).
//!
//! The plan is a month too. The same manager plays it, at the refinery of the book, with the prices of the first morning that drift back as the
//! planner has learned, and with ships that each come a day late. So it obeys every rule that the real month obeys, and both have the same books.
//! `forl_plan::gap` splits the difference: every price, yield, amount and day is taken once from the plan and once from what happened.

use super::ahead::Planner;
use super::hours::{Setting, Works};
use super::managers::{MENU, Manager, Played, play_as};
use super::plant::{CRUDE, DAY_NS, LATE_HOURS, Outside, STOCKS, makes_fg};
use forl_flowsheet::network::SimTimeNs;
use forl_plan::Q;
use forl_plan::gap::{Account, Line, Prices, Run, Season, Trade, account};

/// Every mass is weighed to the milligram, and what an hour makes of each product, too. All of a month's rounding is worth a few cents.
const FG_IN_A_MG: u128 = 1_000_000_000_000;
const MG_IN_A_TON: i128 = 1_000_000_000;
/// All masses and prices are whole, so only the mean over the 120 orders has a denominator.
const LARGEST: i128 = 120;

/// A month and its plan side by side.
pub struct Closed {
    pub planned: Played,
    pub actual: Played,
    /// Money here is cents for a ton times milligrams. [`cents`] makes cents of it.
    pub account: Account,
    /// What it was worked out from: the plan's books and the month's.
    books: [(Season, Prices); 2],
    flows: Vec<Setting>,
}

pub fn cents(money: Q) -> i128 {
    money.floor().div_euclid(MG_IN_A_TON)
}

impl Closed {
    /// What the wear of the catalyst did to the month. The account knows only what is bought, made and sold.
    pub fn wear(&self) -> i128 {
        self.planned.wear - self.actual.wear
    }
}

/// Plan the month as `manager` sees it on the first morning, play it, and split what lies between.
pub fn close(
    book: &Works,
    works: &Works,
    outside: &Outside,
    manager: Manager,
) -> Result<Closed, String> {
    let expected = expected(book, outside);
    let planned = play_as(book, book, &expected, manager)?;
    let actual = play_as(book, works, outside, manager)?;
    apart((planned, book, &expected), (actual, works, outside))
}

/// The month as the planner expects it on the first morning.
pub fn expected(book: &Works, outside: &Outside) -> Outside {
    let days = outside.prices.len() - 1;
    let prices = Planner::new(book, &MENU, days).foresees(outside.prices[0]);
    Outside {
        // Nothing surprises whoever plans.
        foreseen: prices.clone(),
        prices,
        late: vec![i64::from(LATE_HOURS) / 2; outside.late.len()],
    }
}

/// Split what lies between two months of the same length, each with its refinery and with what came to it from outside.
pub fn apart(
    planned: (Played, &Works, &Outside),
    actual: (Played, &Works, &Outside),
) -> Result<Closed, String> {
    let both = [&planned, &actual];
    let ran = both.iter().flat_map(|(played, ..)| &played.ran);
    // The inlet is no other way to run: what it does to the products is a matter of the yields.
    let mut flows: Vec<_> = ran.map(|ran| ran.setting.heated(0)).collect();
    flows.sort();
    flows.dedup();
    let [plan, month] = both.map(|(played, works, outside)| {
        Ok::<_, String>((season(played, works, &flows)?, prices(outside)))
    });
    let books = [plan?, month?];
    let [plan, month] = books.each_ref().map(|(season, prices)| (season, prices));
    let account = account(plan, month, LARGEST).map_err(|why| format!("{why:?}"))?;
    Ok(Closed {
        planned: planned.0,
        actual: actual.0,
        account,
        books,
        flows,
    })
}

fn mg(fg: u128) -> i128 {
    (fg / FG_IN_A_MG) as i128
}

fn prices(outside: &Outside) -> Prices {
    let flat = |cents: i64| Some(Line::flat(i128::from(cents)));
    let usual: Vec<_> = STOCKS
        .iter()
        .map(|stock| flat(stock.dollars * 100))
        .collect();
    let days = outside.prices.iter();
    Prices {
        trade: days.map(|day| day.map(flat).to_vec()).collect(),
        opening: usual.clone(),
        closing: usual,
    }
}

/// A played month as the account wants it: what it opened with, what it bought and sold, and what each way to run made of the crude.
fn season(played: &Played, works: &Works, flows: &[Setting]) -> Result<Season, String> {
    let day = |at: SimTimeNs| (at.0 / DAY_NS) as usize;
    let crude = mg(works.mass_fg(&works.usual().crude().inventory));
    let sold = played.sold.iter().map(|sold| Trade {
        day: day(sold.at),
        stock: usize::from(sold.stock),
        mass: -mg(sold.mass_fg),
        good: true,
    });
    let landed = played.landed.iter().map(|landed| Trade {
        day: day(landed.0),
        stock: CRUDE,
        mass: crude * i128::from(landed.1),
        good: true,
    });
    let mut runs = Vec::new();
    for flows in flows {
        let mut hours = 0;
        let mut changed = [0; STOCKS.len()];
        for ran in &played.ran {
            if ran.setting.heated(0) != *flows || ran.hours == 0 {
                continue;
            }
            let hour = works.at(ran.setting).map_err(|why| why.to_string())?;
            let ran = i128::from(ran.hours);
            hours += ran;
            changed[CRUDE] -= crude * ran;
            for (stock, changed) in changed.iter_mut().enumerate().skip(1) {
                *changed += mg(makes_fg(works, &hour, stock)) * ran;
            }
        }
        let each = |all: &i128| Q::integer(all / hours.max(1));
        runs.push(Run {
            feed: hours,
            change: changed.iter().map(each).collect(),
        });
    }
    Ok(Season {
        opening: played.opened.map(mg).to_vec(),
        trades: landed.chain(sold).collect(),
        runs,
        // A diesel with too much sulfur runs into another tank, so what a tank holds is always good.
        good: [vec![true; STOCKS.len()], vec![true; STOCKS.len()]],
    })
}

/// One line: what was planned, what was earned, and what each cause did with its range over all orders.
pub fn told(month: u64, manager: Manager, closed: &Closed) -> String {
    let dollars = |cents: i128| cents / 100;
    let mut line = format!(
        "{{\"month\":{month},\"closes\":\"{}\",\"planned_usd\":{},\"earned_usd\":{}",
        manager.name(),
        dollars(closed.planned.earned()),
        dollars(closed.actual.earned())
    );
    for part in closed
        .account
        .parts
        .iter()
        .filter(|part| part.cause != "quality")
    {
        let [low, high] = [part.range.0, part.range.1].map(|end| dollars(cents(end)));
        line.push_str(&format!(
            ",\"{0}_usd\":{1},\"{0}_range_usd\":[{low},{high}]",
            part.cause,
            dollars(cents(part.shapley))
        ));
    }
    line + &format!(",\"wear_usd\":{}}}", dollars(closed.wear()))
}

/// The books behind that line, for whoever wants to split the difference again: prices in cents a ton by day and stock, and trades and runs in milligrams.
pub fn books(month: u64, manager: Manager, closed: &Closed) -> [String; 2] {
    let list = |all: Vec<String>| format!("[{}]", all.join(","));
    std::array::from_fn(|side| {
        let (season, prices) = &closed.books[side];
        let row = |lines: &Vec<Option<Line>>| {
            let good = lines.iter().flatten().map(|line| line.good.to_string());
            list(good.collect())
        };
        let trade = |trade: &Trade| format!("[{},{},{}]", trade.day, trade.stock, trade.mass);
        let run = |(run, flows): (&Run, &Setting)| {
            let each = run.change.iter().map(|part| part.floor().to_string());
            format!(
                "{{\"set\":\"{flows}\",\"hours\":{},\"each_mg\":{}}}",
                run.feed,
                list(each.collect())
            )
        };
        format!(
            "{{\"month\":{month},\"closes\":\"{}\",\"books\":\"{}\",\"opened_mg\":{:?},\"cents_a_ton\":{},\"stocks_cents_a_ton\":{},\"trades_mg\":{},\"runs\":{}}}",
            manager.name(),
            ["planned", "earned"][side],
            season.opening,
            list(prices.trade.iter().map(row).collect()),
            row(&prices.opening),
            list(season.trades.iter().map(trade).collect()),
            list(season.runs.iter().zip(&closed.flows).map(run).collect())
        )
    })
}
