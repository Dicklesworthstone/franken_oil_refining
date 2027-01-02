//! The month's books (a first slice of BD-125, towards NS-10): every ship, run and sale of a played month in the journal of `forl-ledger`, each once.
//!
//! The books are made from what moved, and never from what the tanks were found to hold or from what the month says that it earned. So both can be held
//! against them: a tank to the last femtogram, and the money to a cent for each priced movement and a dozen more, because the month adds up first and rounds
//! last, and books round every line and every tank.

use super::hours::{HOUR_NS, Works};
use super::managers::Played;
use super::outside::quoted;
use super::plant::{CRUDE, DAY_NS, Outside, STOCKS, makes_fg, tank, unit, wear_cents};
use forl_flowsheet::network::SimTimeNs;
use forl_ledger::{Account, Cause, FG_PER_TON, Journal, Movement};

/// What so much oil costs at so many cents a ton.
pub fn paid(mass_fg: u128, cents: i64) -> i128 {
    (mass_fg as i128 * i128::from(cents)).div_euclid(FG_PER_TON)
}

/// The books of one month, closed.
pub struct Books {
    pub journal: Journal,
    /// How many entries have a price that was paid.
    pub priced: i128,
}

/// Journal a played month: what the tanks held at first, and then all that moved, in its order. The books are made when the month is over, so a ton in a
/// tank counts from the first entry on what it counts at the end.
pub fn journal(works: &Works, outside: &Outside, played: &Played) -> Result<Books, String> {
    let closing = outside.closing();
    let opening =
        (0..STOCKS.len()).map(|stock| (tank(stock), closing[stock], played.opened[stock]));
    let mut journal = Journal::open(opening).map_err(|why| why.to_string())?;
    let crude = works.mass_fg(&works.usual().crude().inventory);
    let price = |at: SimTimeNs, stock: usize| outside.prices[(at.0 / DAY_NS) as usize][stock];
    // An hour is over before a ship is emptied or a tank is sold from at its end.
    let mut moved: Vec<(SimTimeNs, u8, Vec<Movement>)> = Vec::new();
    for ran in played.ran.iter().filter(|ran| ran.hours > 0) {
        let hour = works.at(ran.setting).map_err(|why| why.to_string())?;
        let hours = u128::from(ran.hours);
        let mut all = vec![Movement::Charge {
            tank: tank(CRUDE),
            unit: unit(),
            mass_fg: crude * hours,
        }];
        let products = (0..STOCKS.len()).filter(|stock| *stock != CRUDE);
        all.extend(products.map(|stock| Movement::Rundown {
            unit: unit(),
            tank: tank(stock),
            mass_fg: makes_fg(works, &hour, stock) * hours,
        }));
        let wear = i128::from(wear_cents(ran.setting.inlet)) * i128::from(ran.hours);
        if wear != 0 {
            all.push(Movement::Expense { paid: wear });
        }
        moved.push((SimTimeNs(ran.from.0 + i64::from(ran.of) * HOUR_NS), 0, all));
    }
    let mut priced = 0;
    for landed in played.landed.iter().filter(|landed| landed.1 > 0) {
        let mass_fg = crude * u128::from(landed.1);
        let ship = Movement::Receipt {
            tank: tank(CRUDE),
            mass_fg,
            paid: paid(mass_fg, price(landed.0, CRUDE)),
        };
        priced += 1;
        moved.push((landed.0, 1, vec![ship]));
    }
    for sold in &played.sold {
        let stock = usize::from(sold.stock);
        let sale = Movement::Lifting {
            tank: tank(stock),
            mass_fg: sold.mass_fg,
            paid: paid(sold.mass_fg, price(sold.at, stock)),
        };
        priced += 1;
        moved.push((sold.at, 2, vec![sale]));
    }
    moved.sort_by_key(|(at, kind, _)| (*at, *kind));
    let each = moved
        .into_iter()
        .flat_map(|(at, _, all)| all.into_iter().map(move |one| (at, one)));
    for (number, (at, movement)) in (1..).zip(each) {
        journal
            .post(number, at, movement)
            .map_err(|why| format!("entry {number}: {why}"))?;
    }
    Ok(Books { journal, priced })
}

pub fn dollars(cents: i128) -> String {
    format!(
        "{}{}.{:02}",
        if cents < 0 { "-" } else { "" },
        cents.abs() / 100,
        cents.abs() % 100
    )
}

/// The closed books in one line: money by its cause, cash, and what each tank holds and is worth.
pub fn told(month: u64, manager: &str, books: &Books, played: &Played) -> String {
    let journal = &books.journal;
    let mut line = format!(
        "{{\"month\":{month},\"books\":{},\"entries\":{},\"earned_usd\":{},\"month_says_usd\":{}",
        quoted(manager),
        journal.entries().count(),
        dollars(journal.earned()),
        dollars(played.earned())
    );
    let causes = [
        ("buying", Cause::Buying),
        ("making", Cause::Making),
        ("selling", Cause::Selling),
        ("wear", Cause::Spending),
    ];
    for (name, cause) in causes {
        let made = -journal.balance(&Account::Result(cause)).minor;
        line.push_str(&format!(",\"{name}_usd\":{}", dollars(made)));
    }
    line.push_str(&format!(
        ",\"cash_usd\":{},\"tanks\":[",
        dollars(journal.balance(&Account::Cash).minor)
    ));
    let tanks = (0..STOCKS.len()).map(|stock| {
        let holds = journal.balance(&Account::Stock(tank(stock)));
        format!(
            "{{\"tank\":\"{}\",\"holds\":{},\"fg\":{},\"worth_usd\":{}}}",
            tank(stock),
            quoted(STOCKS[stock].name),
            holds.mass_fg,
            dollars(holds.minor)
        )
    });
    line.push_str(&tanks.collect::<Vec<_>>().join(","));
    let kept = journal.balance(&Account::Unit(unit())).mass_fg;
    line + &format!(
        "],\"not_a_product_fg\":{kept},\"head\":\"{}\"}}",
        journal.head()
    )
}

/// What the books were opened with as entry 0, and every entry in a line of its own, debits positive, cents and femtograms.
pub fn entries(month: u64, books: &Books) -> impl Iterator<Item = String> + '_ {
    let journal = &books.journal;
    let opening = std::iter::once((0, 0, journal.opening()));
    let posted = journal
        .entries()
        .map(|(number, entry)| (*number, entry.at.0 / HOUR_NS, &entry.legs[..]));
    opening.chain(posted).map(move |(number, at_h, legs)| {
        let legs = legs.iter().map(|leg| {
            let account = match &leg.account {
                Account::Stock(tank) => tank.to_string(),
                Account::Unit(unit) => unit.to_string(),
                other => format!("{other:?}").to_lowercase(),
            };
            format!("[{},{},{}]", quoted(&account), leg.minor, leg.mass_fg)
        });
        format!(
            "{{\"month\":{month},\"entry\":{number},\"at_h\":{at_h},\"legs\":[{}]}}",
            legs.collect::<Vec<_>>().join(",")
        )
    })
}
