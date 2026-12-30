//! What a barrel of Merey is worth to the refinery beside a barrel of its own crude, Leona, at the prices that American refiners paid and got (RC-61),
//! and which setting of the crude tower earns the most at them ([`Settings`], RC-66).
//!
//! The refinery runs one hour on Leona alone and one on a mixture. What the second makes more or less of each product is Merey's doing, so a barrel of her
//! is worth what a barrel of Leona costs, plus or less what her products bring more or less. The difference between the two crudes is the discount at which
//! a refiner would not care which one comes.
//!
//! - **Prices** are the monthly means of the survey of the Energy Information Administration in `tests/fixtures/eia_refiner_prices`, 1983 to March 2022, in the
//!   dollars of the day. Leona has 24 degrees API and costs what imported crude of 20.1 to 25.0 cost on landing.
//! - **Each product** is sold as the survey's nearest one ([`SOLD`]). The survey knows no coke, sulfur or hydrogen, so they bring nothing here.
//! - **Not in it:** the gas and power that the refinery buys, wages, freight, catalysts and credits for renewable fuel.
//! - **The market pays something else.** Whether the gap between imported crude of 20.1 to 25.0 degrees and that of 20.0 or less follows this discount was asked
//!   once, with a rule that was stamped before the second price was opened. It does not: the heavier class was 0.38 dollars dearer on average, where FORL
//!   said 2.52 cheaper (`evidence/RC-61/NOTES.md`). So this is what Merey is worth here, and no forecast of a price.
//! - **It is the worth of a share.** The refinery stands as it was built for Leona, and its laws end at 180 to 360 thousandths of Merey, whichever setting the
//!   crude tower has. The rule by which the two crudes mix failed its own test (RC-33.84).
//!
//! numbers: published (tests/fixtures/eia_refiner_prices, table MM-1 to 40 CFR part 98, subpart MM)

use super::choice::Row;
use super::site::crudes;

/// One row a series and a year, twelve months: dollars a barrel of crude, dollars a gallon of the others.
const SURVEY: &str = include_str!("../../../tests/fixtures/eia_refiner_prices/prices.tsv");
const USUAL: &str = "crude-20-25-api";
/// The landed cost of imported crude of 20.0 degrees or less, in the same form.
const HEAVIER: &str = include_str!("../../../tests/fixtures/eia_refiner_prices/heavier_crude.tsv");
/// The years that the survey has.
pub const YEARS: [u16; 2] = [1983, 2022];
const GALLONS: f64 = 42.0;

/// Specific gravities at 60 °F, as the page prints them that prints both assays.
pub const LEONA: f64 = 0.910;
pub const MEREY: f64 = 0.968;
/// Kilograms of water in a barrel of 42 US gallons at 60 °F: 999.04 kg/m³ and 0.158987294928 m³.
const WATER_KG: f64 = 999.04 * 0.158_987_294_928;

/// A thing for sale: the refinery's streams that run into it, the product of the survey that it is sold as, and the grams in a barrel of that.
pub struct Sold {
    pub name: &'static str,
    pub from: &'static [&'static str],
    pub series: &'static str,
    pub barrel_g: u64,
}

/// Gasoline is the mean of summer's and winter's regular. The diesel holds 0.2% of sulfur and is sold as No. 2 fuel oil.
pub const SOLD: [Sold; 6] = [
    Sold {
        name: "LPG",
        from: &["LPG", "cracked LPG"],
        series: "propane",
        barrel_g: 80_600,
    },
    Sold {
        name: "gasoline",
        from: &[
            "light naphtha",
            "cracked gasoline",
            "light reformate",
            "heavy reformate",
        ],
        series: "gasoline",
        barrel_g: 116_800,
    },
    Sold {
        name: "kerosene",
        from: &["kerosene"],
        series: "jet",
        barrel_g: 129_400,
    },
    Sold {
        name: "diesel",
        from: &["diesel"],
        series: "fuel-oil-no-2",
        barrel_g: 134_200,
    },
    Sold {
        name: "coker naphtha",
        from: &["coker naphtha"],
        series: "gasoline",
        barrel_g: 115_800,
    },
    Sold {
        name: "heavy oil",
        from: &["coker gas oil", "cycle oils"],
        series: "residual-over-1-sulfur",
        barrel_g: 152_800,
    },
];

/// A month's prices, dollars: for a barrel of crude like Leona, and for a barrel of what each of [`SOLD`] is sold as.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Month {
    pub year: u16,
    /// From 1.
    pub month: u8,
    pub crude: f64,
    /// Imported crude of 20.0 degrees or less.
    pub heavier: f64,
    pub sold: [f64; SOLD.len()],
}

/// The twelve months of a series in a year. A price that the survey withheld or did not have is no number.
fn series(name: &str, year: u16) -> [Option<f64>; 12] {
    let year = year.to_string();
    let lines = SURVEY.lines().chain(HEAVIER.lines());
    let mut rows = lines.map(|line| line.split('\t').collect::<Vec<_>>());
    let row = rows.find(|row| row[0] == name && row[1] == year);
    std::array::from_fn(|month| row.as_ref()?.get(month + 2)?.parse().ok())
}

/// The months from one year to another in which the survey has every price that is needed.
pub fn months(first: u16, last: u16) -> Vec<Month> {
    let years = first.max(YEARS[0])..=last.min(YEARS[1]);
    let of = |year| {
        let [crude, heavier] = [USUAL, "crude-20-api-or-less"].map(|name| series(name, year));
        let sold = SOLD.each_ref().map(|sold| series(sold.series, year));
        (0..12).filter_map(move |month| {
            let mut dollars = [0.0; SOLD.len()];
            for (dollars, sold) in dollars.iter_mut().zip(&sold) {
                *dollars = sold[month]? * GALLONS;
            }
            Some(Month {
                year,
                month: month as u8 + 1,
                crude: crude[month]?,
                heavier: heavier[month]?,
                sold: dollars,
            })
        })
    };
    years.flat_map(of).collect()
}

/// Dollars of the day, for a barrel or a ton. An estimate and no account: accounts are whole cents (`forl_qty`'s `Money`).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Dollars(pub f64);

/// Barrels of each of [`SOLD`] that a ton of crude makes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Yields(pub [f64; SOLD.len()]);

impl Yields {
    /// From the rows of an hour, which name each product in tons.
    pub fn of(rows: &[Row]) -> Self {
        let crude_t = crudes::kg_h() / 1e3;
        let made = |from: &str| {
            let name = format!("product.{}", from.replace(' ', "_"));
            let row = rows.iter().find(|row| row.0 == name);
            row.unwrap_or_else(|| panic!("the refinery makes {from}")).1
        };
        Self(SOLD.each_ref().map(|sold| {
            let tons: f64 = sold.from.iter().map(|from| made(from)).sum();
            tons * 1e6 / sold.barrel_g as f64 / crude_t
        }))
    }

    /// Dollars that the products of a ton of crude bring.
    pub fn brings(&self, month: &Month) -> Dollars {
        let sold = self.0.iter().zip(month.sold);
        Dollars(sold.map(|(barrels, price)| barrels * price).sum())
    }
}

/// The refinery on its own crude, and on a mixture with this share of Merey in its weight.
#[derive(Clone, Copy, Debug)]
pub struct Beside {
    pub usual: Yields,
    pub mixed: Yields,
    pub share: f64,
}

/// Means of the months of a year that have every price, dollars a barrel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Year {
    pub year: u16,
    pub months: usize,
    /// What crude of Leona's class cost, and crude of 20.0 degrees or less.
    pub crude: [f64; 2],
    /// What the products of a barrel of Leona and of Merey bring.
    pub brings: [f64; 2],
    /// The most that a barrel of Merey may cost.
    pub may_cost: f64,
}

/// Tons in a barrel of Leona and of Merey.
fn barrels_t() -> [f64; 2] {
    [LEONA, MEREY].map(|gravity| gravity * WATER_KG / 1e3)
}

impl Beside {
    /// What a ton of Merey makes in the place of a ton of Leona, barrels of each product.
    pub fn merey(&self) -> Yields {
        Yields(std::array::from_fn(|of| {
            let usual = self.usual.0[of];
            usual + (self.mixed.0[of] - usual) / self.share
        }))
    }

    /// The most that a barrel of Merey may cost, dollars, while a barrel of Leona costs what crude of her class does. The refinery then earns
    /// the same with a ton of either.
    pub fn may_cost(&self, month: &Month) -> Dollars {
        let [leona_t, merey_t] = barrels_t();
        let more = self.merey().brings(month).0 - self.usual.brings(month).0;
        Dollars(merey_t * (month.crude / leona_t + more))
    }

    /// The years from one to another that have a month with every price.
    pub fn years(&self, first: u16, last: u16) -> Vec<Year> {
        let all = months(first, last);
        let each = all.chunk_by(|one, next| one.year == next.year);
        each.map(|months| {
            let mean = |of: &dyn Fn(&Month) -> f64| {
                months.iter().map(of).sum::<f64>() / months.len() as f64
            };
            let [leona_t, merey_t] = barrels_t();
            let merey = self.merey();
            Year {
                year: months[0].year,
                months: months.len(),
                crude: [mean(&|month| month.crude), mean(&|month| month.heavier)],
                brings: [
                    leona_t * mean(&|month| self.usual.brings(month).0),
                    merey_t * mean(&|month| merey.brings(month).0),
                ],
                may_cost: mean(&|month| self.may_cost(month).0),
            }
        })
        .collect()
    }
}

/// The refinery on one crude at several settings of its crude tower, the usual one first.
#[derive(Clone, Debug)]
pub struct Settings {
    pub yields: Vec<Yields>,
    /// The share of Merey in the weight of the crude.
    pub share: f64,
}

/// What the prices of some months say of [`Settings`], in their order. Dollars of the day for a barrel of crude.
#[derive(Clone, Debug, PartialEq)]
pub struct Earned {
    pub months: usize,
    /// What a setting brings more than the usual one, mean of the months.
    pub more: Vec<f64>,
    /// The months in which it brings the most. Among equals the first counts.
    pub won: Vec<usize>,
    /// What the best setting of every single month brings more than the usual one: only somebody who knows the prices beforehand gets that.
    pub knowing: f64,
}

/// The place of the greatest number, the first among equals.
fn greatest(all: &[f64]) -> usize {
    (1..all.len()).fold(0, |best, of| if all[of] > all[best] { of } else { best })
}

impl Settings {
    /// The crude costs the same at every setting, so only the products count. The volumes of the two crudes are added.
    pub fn over(&self, months: &[Month]) -> Earned {
        let [leona_t, merey_t] = barrels_t();
        let barrels = (1.0 - self.share) / leona_t + self.share / merey_t;
        let count = self.yields.len();
        let mut earned = Earned {
            months: months.len(),
            more: vec![0.0; count],
            won: vec![0; count],
            knowing: 0.0,
        };
        let part = 1.0 / months.len().max(1) as f64;
        for month in months {
            let brings = self.yields.iter().map(|of| of.brings(month).0 / barrels);
            let brings: Vec<_> = brings.collect();
            let best = greatest(&brings);
            earned.won[best] += 1;
            earned.knowing += part * (brings[best] - brings[0]);
            for (more, brought) in earned.more.iter_mut().zip(&brings) {
                *more += part * (brought - brings[0]);
            }
        }
        earned
    }
}

impl Earned {
    /// The setting that brings the most over all these months.
    pub fn best(&self) -> usize {
        greatest(&self.more)
    }
}

impl Year {
    /// By how much a barrel of Merey has to be cheaper than one of Leona, so that a refiner does not care which comes.
    pub fn discount(&self) -> Dollars {
        Dollars(self.crude[0] - self.may_cost)
    }
}
