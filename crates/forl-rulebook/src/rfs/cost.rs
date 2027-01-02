//! What the obligation costs: the cheapest purchase that serves all four categories (plan (30.7)).

use super::Standards;
use forl_qty::Rational;
use forl_types::{Refusal, RegistryError};
use std::fmt;
use std::num::NonZeroU128;

/// Gallons in a barrel.
pub const BARREL: i128 = 42;

/// What is bought, by what it is counted as. Only a RIN with D code 7, cellulosic diesel, leaves a choice: 80.1427(a)(3)(ii). The last one is no RIN: in a year whose
/// cellulosic volume it has lowered, the EPA sells credits that stand in for the cellulosic obligation of that year and for no other (80.1456(b)(4) and (c)(4)).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Use {
    D3,
    D4,
    D5,
    D6,
    D7AsCellulosic,
    D7AsDiesel,
    D7AsAdvanced,
    WaiverCredit,
}

impl Use {
    pub const ALL: [Self; 8] = [
        Self::D3,
        Self::D4,
        Self::D5,
        Self::D6,
        Self::D7AsCellulosic,
        Self::D7AsDiesel,
        Self::D7AsAdvanced,
        Self::WaiverCredit,
    ];

    /// Which categories it serves: 80.1427(a)(2).
    pub const fn serves(self) -> [bool; 4] {
        match self {
            Self::D3 | Self::D7AsCellulosic => [true, false, true, true],
            Self::D4 | Self::D7AsDiesel => [false, true, true, true],
            Self::D5 | Self::D7AsAdvanced => [false, false, true, true],
            Self::D6 => [false, false, false, true],
            Self::WaiverCredit => [true, false, false, false],
        }
    }
}

/// What one RIN costs, in hundredths of a cent, by its D code. Hardly anybody offers D7, and the EPA sells waiver credits for some years only.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Prices {
    pub d3: i32,
    pub d4: i32,
    pub d5: i32,
    pub d6: i32,
    pub d7: Option<i32>,
    pub waiver: Option<i32>,
}

impl Prices {
    /// Prices in dollars as they are written, D3 to D6 first. One is refused that is no plain number, is below nothing by however little, goes beyond the hundredth of
    /// a cent or is above $214,748.3647. Nobody will ask for more for a RIN, and every sum is exact up to there.
    pub fn usd(
        [d3, d4, d5, d6]: [&str; 4],
        d7: Option<&str>,
        waiver: Option<&str>,
    ) -> Result<Self, PriceOutsideDomain> {
        let one = |code, usd: &str| {
            let said = || usd.to_owned();
            hundredths(usd).ok_or_else(|| PriceOutsideDomain { code, said: said() })
        };
        Ok(Self {
            d3: one(Use::D3, d3)?,
            d4: one(Use::D4, d4)?,
            d5: one(Use::D5, d5)?,
            d6: one(Use::D6, d6)?,
            d7: d7.map(|usd| one(Use::D7AsAdvanced, usd)).transpose()?,
            waiver: waiver.map(|usd| one(Use::WaiverCredit, usd)).transpose()?,
        })
    }

    pub const fn of(&self, code: Use) -> Option<i32> {
        match code {
            Use::D3 => Some(self.d3),
            Use::D4 => Some(self.d4),
            Use::D5 => Some(self.d5),
            Use::D6 => Some(self.d6),
            Use::D7AsCellulosic | Use::D7AsDiesel | Use::D7AsAdvanced => self.d7,
            Use::WaiverCredit => self.waiver,
        }
    }
}

/// `1.79` dollars are 17,900 hundredths of a cent.
fn hundredths(usd: &str) -> Option<i32> {
    let (whole, part) = usd.split_once('.').unwrap_or((usd, "0"));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let fits = digits(whole) && digits(part) && part.len() <= 4;
    fits.then(|| format!("{whole}{part:0<4}").parse().ok())?
}

/// A price by which nothing can be reckoned. Below nothing, whoever is paid to take a RIN would take them without end. What depends on the cost is then withheld: it
/// is this error in place of a number, and no other number stands in for it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PriceOutsideDomain {
    pub code: Use,
    /// The price in dollars, as it was given.
    pub said: String,
}

impl fmt::Display for PriceOutsideDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} at {} dollars: a price is a number from 0 to 214748.3647 with four digits after the point at most",
            self.code, self.said
        )
    }
}

impl std::error::Error for PriceOutsideDomain {}

/// 106 `credit_price_outside_domain`.
impl TryFrom<&PriceOutsideDomain> for Refusal {
    type Error = RegistryError;

    fn try_from(why: &PriceOutsideDomain) -> Result<Self, RegistryError> {
        let subcase = Some("credit_price_outside_domain");
        Self::new(106, subcase, "forl-rulebook", why.to_string())
    }
}

/// The cheapest way to owe nothing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cheapest {
    /// What to buy for 10,000 gallons, by what it is counted as.
    pub buys: Vec<(Use, u32)>,
    /// What that costs, in hundredths of a cent for 10,000 gallons. That is in 10⁻⁸ dollars for one gallon.
    pub cost: i64,
    /// What one RIN owed is worth in each category, hundredths of a cent: the four numbers that prove the cost.
    pub worth: [i64; 4],
}

/// Buy each category's rest where it is cheapest, from the narrowest category to the widest, with as many waiver credits as pay.
///
/// This is a linear program whose corners are all whole numbers, because every column serves categories that stand side by side in the order diesel, advanced,
/// total, cellulosic. So the answer is exact, and no fraction is ever formed.
pub fn cheapest(owed: Standards, prices: Prices) -> Result<Cheapest, PriceOutsideDomain> {
    for code in Use::ALL {
        if let Some(price) = prices.of(code).filter(|price| *price < 0) {
            let said = format!("{:?}", f64::from(price) / 1e4);
            return Err(PriceOutsideDomain { code, said });
        }
    }
    let best = [0, 1, 2, 3].map(|category: usize| {
        let rins = Use::ALL.into_iter().filter(|code| {
            // A credit serves one category only, so how many of them pay is asked below.
            code.serves()[category] && *code != Use::WaiverCredit
        });
        let offered = rins.filter_map(|code| Some((i64::from(prices.of(code)?), code)));
        offered.min().expect("D3, D4, D5 and D6 have a price")
    });
    let [cellulosic, diesel, advanced, total] = owed.map(i64::from);
    let waiver = prices.waiver.map(i64::from);
    // The cost with so many credits. Between the numbers where one of the two rests runs out it is a straight line, so the least lies at one of those or at an end.
    let fill = |credits: i64| {
        let narrow = cellulosic - credits + diesel;
        let rest = [
            cellulosic - credits,
            diesel,
            (advanced - narrow).max(0),
            (total - advanced.max(narrow)).max(0),
        ];
        let rins = best.iter().zip(rest).map(|((price, _), rins)| price * rins);
        let cost = rins.sum::<i64>() + credits * waiver.unwrap_or(0);
        (cost, credits, rest)
    };
    let narrow = cellulosic + diesel;
    let turns = [0, narrow - total, narrow - advanced, cellulosic];
    let most = if waiver.is_some() { cellulosic } else { 0 };
    let filled = turns.map(|credits| fill(credits.clamp(0, most)));
    let (cost, credits, rest) = filled.into_iter().min().expect("four of them");
    let bought = best.into_iter().map(|(_, code)| code).zip(rest);
    let bought = bought.chain([(Use::WaiverCredit, credits)]);
    let buys = bought
        .filter(|(_, rins)| *rins > 0)
        .map(|(code, rins)| (code, rins as u32));

    // The proof: what an advanced RIN is worth, for the advanced category and for the total together, fixes the rest. What is owed is worth the most at a turn again.
    let [by_c, by_d, by_a, by_t] = best.map(|(price, _)| price);
    let weigh = |both: i64| {
        let of_t = if total >= advanced { both.min(by_t) } else { 0 };
        let of_c = (by_c - both).min(waiver.unwrap_or(i64::MAX));
        let worth = [of_c, by_d - both, both - of_t, of_t];
        let owing = owed.into_iter().map(i64::from).zip(worth);
        (owing.map(|(rins, one)| rins * one).sum::<i64>(), worth)
    };
    let turns = [0, by_t, by_c - waiver.unwrap_or(0), by_a];
    let weighed = turns.map(|both| weigh(both.clamp(0, by_a)));
    let (_, worth) = weighed.into_iter().max().expect("four of them");
    Ok(Cheapest {
        buys: buys.collect(),
        cost,
        worth,
    })
}

impl Cheapest {
    /// Whether nothing cheaper would do, looked up from what stands here and not from how it was found: what is bought serves every category, by `worth` nothing is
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

    /// Dollars for a barrel, exactly.
    pub fn usd_a_barrel(&self) -> Rational {
        const UNIT: NonZeroU128 = NonZeroU128::new(100_000_000).expect("not zero");
        Rational::new(i128::from(self.cost) * BARREL, UNIT)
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
