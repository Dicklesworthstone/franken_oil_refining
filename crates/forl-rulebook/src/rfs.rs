//! The renewable fuel obligation of 40 CFR part 80, subpart M.
//!
//! Who makes gasoline or motor diesel for use in the United States owes RINs (renewable identification numbers) for each gallon, in four categories that lie
//! within each other: cellulosic biofuel and biomass-based diesel both count as advanced biofuel, and that counts as renewable fuel. So one RIN may serve several
//! categories, and a sum over the four with a price for each pays twice. [`cheapest`] buys the least that serves all four, and carries its own proof.
//!
//! Everything is a whole number. A standard is hundredths of a percent, as the rule prints it, so 15.50% is 1,550 RINs for 10,000 gallons.

use crate::{Edition, Rulebook, Status, day};
use std::fmt;

/// The four obligations, in the order of 80.1407(a).
pub const CATEGORIES: [&str; 4] = ["cellulosic", "biomass-based diesel", "advanced", "total"];
/// Gallons in a barrel.
pub const BARREL: i128 = 42;
/// Distillate with more sulfur than this, ppm by weight, owes nothing if it is designated for another use than transport, as heating oil or for ships at sea: 80.1407(f)(9).
pub const MOTOR_DIESEL_SULFUR_PPM: f64 = 15.0;

/// RINs owed for 10,000 gallons, by category: the percentages of 80.1405(a), table 1, times a hundred.
pub type Standards = [u16; 4];

/// The standards of 2025 to 2027 as the Federal Register printed them, by the year in which the gallons were made. The first number of 2025 was lowered in April 2026,
/// after the year was over and before anybody had to settle it, so it is the lower one that the gallons of 2025 owe.
pub fn standards() -> Rulebook<u16, Standards> {
    let set_1 = (
        day(2023, 7, 12),
        "88 FR 44468 of 2023-07-12, in force 2023-09-11, 40 CFR 80.1405(a) table 1",
    );
    let set_2 = (
        day(2026, 4, 1),
        "91 FR 16388 of 2026-04-01, in force 2026-06-15, 40 CFR 80.1405(a) table 1",
    );
    let rows = [
        (2025, [81, 315, 431, 1313], set_1),
        (2025, [71, 315, 431, 1313], set_2),
        (2026, [79, 524, 642, 1550], set_2),
        (2027, [84, 537, 661, 1578], set_2),
    ];
    let editions = rows.map(|(param, value, (published, source))| Edition {
        param,
        value,
        published,
        governs_from: day(i64::from(param), 1, 1),
        status: Status::Final,
        source,
    });
    Rulebook::new(editions).expect("four rows with a source, no two alike")
}

/// What a RIN is counted as when it is retired. Only a RIN with D code 7, cellulosic diesel, leaves a choice: 80.1427(a)(3)(ii).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Use {
    D3,
    D4,
    D5,
    D6,
    D7AsCellulosic,
    D7AsDiesel,
    D7AsAdvanced,
}

impl Use {
    pub const ALL: [Self; 7] = [
        Self::D3,
        Self::D4,
        Self::D5,
        Self::D6,
        Self::D7AsCellulosic,
        Self::D7AsDiesel,
        Self::D7AsAdvanced,
    ];

    /// Which categories it serves: 80.1427(a)(2).
    pub const fn serves(self) -> [bool; 4] {
        match self {
            Self::D3 | Self::D7AsCellulosic => [true, false, true, true],
            Self::D4 | Self::D7AsDiesel => [false, true, true, true],
            Self::D5 | Self::D7AsAdvanced => [false, false, true, true],
            Self::D6 => [false, false, false, true],
        }
    }
}

/// What one RIN costs, in hundredths of a cent, by its D code. Hardly anybody offers D7.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Prices {
    pub d3: i32,
    pub d4: i32,
    pub d5: i32,
    pub d6: i32,
    pub d7: Option<i32>,
}

impl Prices {
    pub const fn of(&self, code: Use) -> Option<i32> {
        match code {
            Use::D3 => Some(self.d3),
            Use::D4 => Some(self.d4),
            Use::D5 => Some(self.d5),
            Use::D6 => Some(self.d6),
            Use::D7AsCellulosic | Use::D7AsDiesel | Use::D7AsAdvanced => self.d7,
        }
    }
}

/// A price below nothing: whoever is paid to take a RIN would take them without end. FORL-REF-106, `credit_price_outside_domain`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PriceOutsideDomain(pub Use);

impl fmt::Display for PriceOutsideDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the price of {:?} is below nothing", self.0)
    }
}

impl std::error::Error for PriceOutsideDomain {}

/// The cheapest way to owe nothing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cheapest {
    /// RINs to buy for 10,000 gallons, by what they are counted as.
    pub buys: Vec<(Use, u32)>,
    /// What they cost, in hundredths of a cent for 10,000 gallons. That is in 10⁻⁸ dollars for one gallon.
    pub cost: i64,
    /// What one RIN owed is worth in each category, hundredths of a cent: the four numbers that prove the cost.
    pub worth: [i64; 4],
}

/// Buy each category's rest where it is cheapest, from the narrowest category to the widest. RINs only: for some years the EPA also sells waiver credits
/// (80.1456), which together with an advanced RIN stand in for a cellulosic one, and those are not tried.
pub fn cheapest(owed: Standards, prices: Prices) -> Result<Cheapest, PriceOutsideDomain> {
    let below = |code: &Use| prices.of(*code).is_some_and(|price| price < 0);
    if let Some(code) = Use::ALL.into_iter().find(below) {
        return Err(PriceOutsideDomain(code));
    }
    let best = [0, 1, 2, 3].map(|category: usize| {
        let serve = Use::ALL.into_iter().filter(|code| code.serves()[category]);
        let offered = serve.filter_map(|code| Some((i64::from(prices.of(code)?), code)));
        offered.min().expect("D3, D4, D5 and D6 have a price")
    });
    let [cellulosic, diesel, advanced, total] = owed.map(u32::from);
    let narrow = cellulosic + diesel;
    let rest = [
        cellulosic,
        diesel,
        advanced.saturating_sub(narrow),
        total.saturating_sub(advanced.max(narrow)),
    ];
    let mut buys = Vec::new();
    let mut cost = 0;
    for ((price, code), rins) in best.into_iter().zip(rest) {
        if rins > 0 {
            buys.push((code, rins));
            cost += price * i64::from(rins);
        }
    }
    // A category that the narrower ones fill anyway is worth nothing. Of the others each is worth what it costs beyond the next wider one.
    let [by_c, by_d, by_a, by_t] = best.map(|(price, _)| price);
    let of_t = if total >= advanced.max(narrow) {
        by_t
    } else {
        0
    };
    let of_a = if advanced >= narrow { by_a - of_t } else { 0 };
    let worth = [by_c - of_a - of_t, by_d - of_a - of_t, of_a, of_t];
    Ok(Cheapest { buys, cost, worth })
}

impl Cheapest {
    /// Whether no cheaper RINs would do, looked up from what stands here and not from how it was found: what is bought serves every category, by `worth` no RIN is
    /// worth more than its price, and by `worth` all that is owed is worth what was paid. Then every other purchase costs at least as much.
    pub fn proved(&self, owed: Standards, prices: Prices) -> bool {
        let bought = |category: usize| {
            let serve = self.buys.iter().filter(|buy| buy.0.serves()[category]);
            serve.map(|buy| u128::from(buy.1)).sum::<u128>()
        };
        let paid = self
            .buys
            .iter()
            .map(|(code, rins)| Some(i128::from(prices.of(*code)?) * i128::from(*rins)));
        let paid: Option<i128> = paid.sum();
        let fair = |code: Use| {
            let served = code.serves().into_iter().zip(self.worth);
            let worth: i128 = served
                .map(|(one, worth)| i128::from(one) * i128::from(worth))
                .sum();
            prices
                .of(code)
                .is_none_or(|price| worth <= i128::from(price))
        };
        let owing = owed.into_iter().zip(self.worth);
        (0..4).all(|category| bought(category) >= u128::from(owed[category]))
            && paid == Some(self.cost.into())
            && self.worth.iter().all(|one| *one >= 0)
            && Use::ALL.into_iter().all(fair)
            && owing
                .map(|(rins, one)| i128::from(rins) * i128::from(one))
                .sum::<i128>()
                == i128::from(self.cost)
    }

    /// Millionths of a dollar for a barrel. What does not come to a whole one is dropped.
    pub fn micro_usd_a_barrel(&self) -> i128 {
        i128::from(self.cost) * BARREL / 100
    }

    /// Cents for some gallons, and a begun cent counts.
    pub fn cents(&self, gallons: u64) -> i128 {
        -(-i128::from(self.cost) * i128::from(gallons)).div_euclid(1_000_000)
    }
}

/// The D code of a RIN: what the fuel was made of.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Code {
    D3,
    D4,
    D5,
    D6,
    D7,
}

/// RINs of one kind and one year, bought together.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lot {
    pub code: Code,
    /// The year in which the fuel was made.
    pub year: u16,
    pub rins: u64,
}

/// Some RINs of a lot, retired once, and the categories that they are counted toward.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Retired {
    pub lot: usize,
    pub rins: u64,
    pub toward: [bool; 4],
}

/// A limit of the rule that no price can buy: FORL-REF-704, `hard_requirement_breach`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Breach {
    NoSuchLot(usize),
    /// More RINs of this lot were retired than it holds.
    Twice(usize),
    /// The D code does not count toward this category.
    Ineligible {
        lot: usize,
        category: usize,
    },
    /// A D7 RIN was counted as cellulosic biofuel and as biomass-based diesel: 80.1427(a)(3)(ii).
    BothWays(usize),
    /// Good for its own year and the next one: 80.1427(a)(6)(i). `credit_vintage_ineligible`.
    Vintage(usize),
    /// More than a fifth of this obligation was met with RINs of the year before: 80.1427(a)(5).
    TooManyOld(usize),
    /// Short in this category two years in a row: 80.1427(b)(1). `deficit_carry_prohibited`.
    DeficitAgain(usize),
}

impl fmt::Display for Breach {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let named = |category: &usize| CATEGORIES.get(*category).copied().unwrap_or("nothing");
        match self {
            Self::NoSuchLot(lot) => write!(f, "there is no lot {lot}"),
            Self::Twice(lot) => write!(f, "lot {lot} does not hold so many RINs"),
            Self::Ineligible { lot, category } => {
                write!(f, "lot {lot} does not count toward {}", named(category))
            }
            Self::BothWays(lot) => {
                write!(f, "lot {lot} is counted as cellulosic and as diesel both")
            }
            Self::Vintage(lot) => write!(f, "lot {lot} is of the wrong year"),
            Self::TooManyOld(category) => {
                write!(f, "over a fifth of {} is a year old", named(category))
            }
            Self::DeficitAgain(category) => {
                write!(f, "{} is short two years in a row", named(category))
            }
        }
    }
}

impl std::error::Error for Breach {}

/// RINs in ten-thousandths, by category. A standard has two places of a percent, so what whole gallons owe is exact in these.
pub type Parts = [u128; 4];
pub const PARTS: u128 = 10_000;

/// What a year's gallons owe, with what was carried in from the year before: 80.1407(a).
pub fn obligation(owed: Standards, gallons: u64, carried: Parts) -> Parts {
    std::array::from_fn(|k| {
        let own = u128::from(owed[k]) * u128::from(gallons);
        own.saturating_add(carried[k])
    })
}

/// A year that is closed, and what of it goes into the next one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Closed {
    /// What is short in each category. The next year owes it as well.
    pub short: Parts,
    /// The lots with what is left of them. A RIN is used in one year only: 80.1427(a)(6)(ii).
    pub lots: Vec<Lot>,
}

/// Close a year: hold what was retired against what its gallons owe and against the rule's limits. `carried` is what the year before was short of, and `lots` are
/// what it left and what was bought since.
pub fn settle(
    year: u16,
    standards: Standards,
    gallons: u64,
    carried: Parts,
    lots: &[Lot],
    retired: &[Retired],
) -> Result<Closed, Breach> {
    let owed = obligation(standards, gallons, carried);
    let mut left = lots.to_vec();
    let mut met = [0u128; 4];
    let mut old = [0u128; 4];
    for one in retired {
        let lot = lots.get(one.lot).ok_or(Breach::NoSuchLot(one.lot))?;
        let rest = left[one.lot].rins.checked_sub(one.rins);
        left[one.lot].rins = rest.ok_or(Breach::Twice(one.lot))?;
        if lot.year != year && lot.year.checked_add(1) != Some(year) {
            return Err(Breach::Vintage(one.lot));
        }
        if one.toward[0] && one.toward[1] && lot.code == Code::D7 {
            return Err(Breach::BothWays(one.lot));
        }
        let serves = match lot.code {
            Code::D3 => Use::D3.serves(),
            Code::D4 => Use::D4.serves(),
            Code::D5 => Use::D5.serves(),
            Code::D6 => Use::D6.serves(),
            Code::D7 => [true; 4],
        };
        for category in (0..4).filter(|category| one.toward[*category]) {
            if !serves[category] {
                let lot = one.lot;
                return Err(Breach::Ineligible { lot, category });
            }
            let parts = u128::from(one.rins) * PARTS;
            met[category] += parts;
            if lot.year != year {
                old[category] += parts;
            }
        }
    }
    if let Some(category) = (0..4).find(|k| old[*k] * 5 > owed[*k]) {
        return Err(Breach::TooManyOld(category));
    }
    let short: Parts = std::array::from_fn(|k| owed[k].saturating_sub(met[k]));
    if let Some(category) = (0..4).find(|k| carried[*k] > 0 && short[*k] > 0) {
        return Err(Breach::DeficitAgain(category));
    }
    Ok(Closed { short, lots: left })
}
