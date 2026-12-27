//! What the refinery would have earned at real prices (RC-52): those that American refiners paid for crude and got for their products, month by month from
//! January 1983 to March 2022, as the Energy Information Administration surveyed them. After that month the survey of products ended.
//!
//! A settled hour knows no price, so forty years need no hour more than one day does. What is reckoned is the gross margin: what the products bring less what the
//! crude costs, in the dollars of the day. Wages, bought gas and power, credits for renewable fuel and freight are not in it.
//!
//! Each stock is sold as the survey's nearest product, by the tons a barrel of table MM-1 to 40 CFR part 98, subpart MM. LPG counts as propane, the diesel with its
//! 0.2% of sulfur as No. 2 fuel oil, heavy oil as residual fuel oil above 1% sulfur, and coker naphtha brings a barrel of gasoline's price. The survey knows no
//! coke, so coke brings nothing. The crude costs what imported crude of 20.1 to 25.0 degrees API cost on landing: Leona has 24.
//!
//! Whether the margin moves like those of real companies was asked once, with a rule that was stamped before the answer was opened. It does not:
//! `evidence/RC-52/NOTES.md`.

use super::hours::{Hour, Setting, Works};
use super::plant::{STOCKS, makes_fg};

/// One row a series and a year, twelve months: dollars a barrel of crude, dollars a gallon of the others.
const SURVEY: &str = include_str!("../../../../tests/fixtures/eia_refiner_prices/prices.tsv");

/// The years that the table has.
pub const YEARS: [u16; 2] = [1983, 2022];

/// A stock, the product of the survey that it is sold as, and the femtograms in a barrel of it. Gasoline is the mean of summer's and winter's regular.
const SOLD: [(&str, &str, u128); 6] = [
    ("lpg", "propane", 80_600_000_000_000_000_000),
    ("gasoline", "gasoline", 116_800_000_000_000_000_000),
    ("kerosene", "jet", 129_400_000_000_000_000_000),
    ("diesel", "fuel-oil-no-2", 134_200_000_000_000_000_000),
    ("coker-naphtha", "gasoline", 115_800_000_000_000_000_000),
    (
        "heavy-oil",
        "residual-over-1-sulfur",
        152_800_000_000_000_000_000,
    ),
];
const CRUDE: &str = "crude-20-25-api";
/// Femtograms in a barrel of Leona, whose gravity is 0.910 at 60 °F, where water has 999.04 kg/m³.
const CRUDE_BARREL_FG: u128 = 144_539_547_083_630_930_000;
const GALLONS: u128 = 42;

/// A month's prices, in millionths of a dollar: for a barrel of crude, and for a gallon of what each stock of [`SOLD`] is sold as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Month {
    pub year: u16,
    /// From 1.
    pub month: u8,
    pub crude: u128,
    pub sold: [u128; SOLD.len()],
}

/// "0.857" dollars in millionths of a dollar. Nothing where the survey withheld or did not have the price.
fn micro_usd(cell: &str) -> Result<Option<u128>, String> {
    if ["-", "NA", "W"].contains(&cell) {
        return Ok(None);
    }
    let (whole, part) = cell.split_once('.').unwrap_or((cell, ""));
    let digits = format!("{whole}{part:0<6}");
    match digits.parse() {
        Ok(value) if part.len() <= 6 => Ok(Some(value)),
        _ => Err(format!("{cell:?} is no price")),
    }
}

/// The months of these years that have every price.
pub fn months(first: u16, last: u16) -> Result<Vec<Month>, String> {
    let rows = SURVEY
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>());
    let rows: Vec<_> = rows.collect();
    let of = |series: &str, year: u16| -> Result<Vec<Option<u128>>, String> {
        let year = year.to_string();
        let row = rows
            .iter()
            .find(|row| row[0] == series && row[1] == year)
            .ok_or(format!("no prices of {series} in {year}"))?;
        row[2..].iter().map(|cell| micro_usd(cell)).collect()
    };
    let mut all = vec![];
    for year in first..=last {
        let crude = of(CRUDE, year)?;
        let sold = SOLD.iter().map(|sold| of(sold.1, year));
        let sold = sold.collect::<Result<Vec<_>, _>>()?;
        for (month, crude) in (1..).zip(crude) {
            let whole: Option<Vec<_>> =
                sold.iter().map(|row| row[usize::from(month) - 1]).collect();
            if let (Some(crude), Some(sold)) = (crude, whole) {
                all.push(Month {
                    year,
                    month,
                    crude,
                    sold: std::array::from_fn(|stock| sold[stock]),
                });
            }
        }
    }
    Ok(all)
}

/// What an hour makes of each stock of [`SOLD`], and the crude that it takes, fg.
pub struct Yields {
    pub setting: Setting,
    crude_fg: u128,
    sold_fg: [u128; SOLD.len()],
}

impl Yields {
    pub fn new(works: &Works, setting: Setting, hour: &Hour) -> Self {
        Self {
            setting,
            crude_fg: works.mass_fg(&hour.crude().inventory),
            sold_fg: SOLD.map(|(name, ..)| {
                let stock = STOCKS.iter().position(|stock| stock.name == name);
                makes_fg(works, hour, stock.expect("a stock of the month"))
            }),
        }
    }

    /// Gross margin at a month's prices, millionths of a dollar for a barrel of crude.
    pub fn margin(&self, at: &Month) -> i128 {
        let sold = self.sold_fg.iter().zip(SOLD).zip(at.sold);
        let income: u128 = sold
            .map(|((&fg, (.., barrel)), price)| micro_barrels(fg, barrel) * GALLONS * price)
            .sum();
        let crude = micro_barrels(self.crude_fg, CRUDE_BARREL_FG);
        (income as i128 - (crude * at.crude) as i128) / crude as i128
    }
}

fn micro_barrels(fg: u128, barrel_fg: u128) -> u128 {
    fg / (barrel_fg / 1_000_000)
}

/// Dollars, from millionths of a dollar that belong to so many months.
fn mean(margins: impl IntoIterator<Item = i128>) -> f64 {
    let (sum, count) = margins
        .into_iter()
        .fold((0, 0), |(sum, count), one| (sum + one, count + 1));
    sum as f64 / f64::from(count.max(1)) / 1e6
}

/// The setting that earns most at these prices. The first of them, if several do.
fn best<'a>(yields: &'a [Yields], at: &Month) -> &'a Yields {
    let first = &yields[0];
    yields.iter().skip(1).fold(first, |best, one| {
        if one.margin(at) > best.margin(at) {
            one
        } else {
            best
        }
    })
}

/// A line a year, and one for all the years: what the usual setting earned, what the one setting did that is best over all of them, and what a refiner would
/// have earned who changed to the best setting each month, by the prices of the month before or, as nobody can, by those of the month itself.
pub fn told(yields: &[Yields], months: &[Month]) -> Result<Vec<String>, String> {
    let usual = yields
        .iter()
        .find(|one| one.setting == Setting::USUAL)
        .ok_or("the usual setting is not among them")?;
    if months.is_empty() {
        return Err("no month of these years has all its prices".into());
    }
    let mut lines = vec![];
    for year in months.chunk_by(|a, b| a.year == b.year) {
        let crude = mean(year.iter().map(|at| at.crude as i128));
        let own = mean(year.iter().map(|at| usual.margin(at)));
        let most = mean(year.iter().map(|at| best(yields, at).margin(at)));
        lines.push(format!(
            "{{\"year\":{},\"months\":{},\"crude_usd_a_barrel\":{crude:.2},\"usual_usd_a_barrel\":{own:.2},\"best_usd_a_barrel\":{most:.2}}}",
            year[0].year,
            year.len()
        ));
    }
    let next = |a: &Month, b: &Month| {
        12 * u32::from(a.year) + u32::from(a.month) + 1
            == 12 * u32::from(b.year) + u32::from(b.month)
    };
    let pairs: Vec<_> = months
        .windows(2)
        .filter(|two| next(&two[0], &two[1]))
        .collect();
    let over = |setting: &Yields| mean(pairs.iter().map(|two| setting.margin(&two[1])));
    let one =
        yields.iter().skip(1).fold(
            &yields[0],
            |best, one| {
                if over(one) > over(best) { one } else { best }
            },
        );
    let by = |place: usize| {
        let earned = pairs
            .iter()
            .map(|two| best(yields, &two[place]).margin(&two[1]));
        mean(earned)
    };
    let mut chosen: Vec<_> = pairs
        .iter()
        .map(|two| best(yields, &two[1]).setting.bytes())
        .collect();
    let changes = chosen.windows(2).filter(|two| two[0] != two[1]).count();
    chosen.sort_unstable();
    chosen.dedup();
    lines.push(format!(
        "{{\"settings\":{},\"months\":{},\"barrels_a_day\":{},\"usual_usd_a_barrel\":{:.4},\"one\":\"{}\",\"one_usd_a_barrel\":{:.4},\"by_last_month_usd_a_barrel\":{:.4},\"by_the_month_usd_a_barrel\":{:.4},\"best_ones\":{},\"changes\":{changes}}}",
        yields.len(),
        pairs.len(),
        micro_barrels(24 * usual.crude_fg, CRUDE_BARREL_FG) / 1_000_000,
        over(usual),
        one.setting,
        over(one),
        by(0),
        by(1),
        chosen.len()
    ));
    Ok(lines)
}
