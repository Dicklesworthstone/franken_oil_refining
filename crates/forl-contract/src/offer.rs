//! H-B6-D1 (plan §29.5): offers that arrive by a script. Whoever makes them has no state and answers to nobody. What an offer asks above its formula lies in a band
//! that somebody has declared.

use crate::price::{Micro, month_later};
use crate::read::ContractError;
use crate::terms::{Contract, Priced, Terms};
use forl_types::{CivilDate, ContractId, FieldError, JsonFields as Fields, JsonValue, KeyToken};

pub const FORMAT: &str = "forl.offer-script.v1";

/// How many offers of one kind come in a month, and what they ask.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OfferScript {
    /// The book in the ids of its contracts.
    pub book: KeyToken,
    /// Who declared the band, and from what.
    pub declared_by: String,
    /// At least and at most so many in a month.
    pub offers: (u16, u16),
    /// The premium of an offer, in dollars a barrel: from, to, and the step between two that are possible. Each is as likely as any other.
    pub premium: (Micro, Micro, Micro),
    /// So many days an offer stands.
    pub open_days: u16,
    /// The contract that is offered. Every offer gets an id and days of its own.
    pub contract: Contract,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Offer {
    pub made: CivilDate,
    pub until: CivilDate,
    pub premium: Micro,
    /// The terms with the premium in every price, for the month after the offer.
    pub contract: Contract,
}

/// What a draw is for. An offer more in a month moves no draw of the others.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Draw {
    HowMany,
    Day(u16),
    Premium(u16),
}

/// One of `count` equally likely numbers from zero on, for a draw of 64 bits.
fn pick(draw: u64, count: u64) -> u64 {
    let product = u128::from(draw) * u128::from(count);
    u64::try_from(product >> 64).unwrap_or(0)
}

fn bad<T>(row: &str, what: &str) -> Result<T, ContractError> {
    Err(FieldError::new(row, what).into())
}

impl OfferScript {
    pub fn parse(text: &str) -> Result<Self, ContractError> {
        let row = "the script";
        let json = JsonValue::parse(text);
        let json = json.map_err(|why| FieldError::new(row, why.to_string()))?;
        let mut o = Fields::open(row, &json)?;
        if o.text("format")? != FORMAT {
            return bad(row, "is of another format");
        }
        let count = |o: &mut Fields<'_>, k: &str| -> Result<u16, ContractError> {
            let Ok(count) = u16::try_from(o.count(k)?) else {
                return bad(row, "a count is too large");
            };
            Ok(count)
        };
        let usd = |o: &mut Fields<'_>, k: &str| -> Result<Micro, ContractError> {
            let number = match o.need(k)? {
                JsonValue::Number(text) => Micro::parse(text),
                _ => None,
            };
            number.map_or_else(|| bad(row, &format!("`{k}` is no price")), Ok)
        };
        let book = o.text("book")?;
        let Ok(book) = KeyToken::parse(&book) else {
            return bad(row, "`book` is no name");
        };
        let script = Self {
            book,
            declared_by: o.text("declared_by")?,
            offers: (count(&mut o, "offers_from")?, count(&mut o, "offers_to")?),
            premium: (
                usd(&mut o, "premium_from")?,
                usd(&mut o, "premium_to")?,
                usd(&mut o, "premium_step")?,
            ),
            open_days: count(&mut o, "open_days")?,
            contract: Contract::from_json(o.need("contract")?)?,
        };
        o.finish()?;
        let (from, to, step) = script.premium;
        // Up to 999 offers have a number of three digits.
        if script.offers.0 > script.offers.1 || script.offers.1 > 999 {
            return bad(row, "so many offers cannot come in a month");
        }
        let wide = i128::from(to.0) - i128::from(from.0);
        if step.0 <= 0 || wide < 0 || wide % i128::from(step.0) != 0 {
            return bad(row, "the band of the premium has no whole number of steps");
        }
        if !matches!(
            script.contract.terms,
            Terms::CrudeOffer(_) | Terms::ProductSale(..)
        ) {
            // OPEN-MKT-03: at first there are sellers of crude and buyers of products, and nobody else.
            return bad(row, "only crude and products are offered");
        }
        for premium in [from, to] {
            if script.at(premium).is_none() {
                return bad(row, "a price of the contract has no place for a premium");
            }
        }
        ContractId::parse(&script.name(2000, 1, 1))
            .map_err(|why| FieldError::new(row, why.to_string()))?;
        Ok(script)
    }

    fn name(&self, year: i16, month: u8, number: u16) -> String {
        format!("CTR-{}-{year:04}{month:02}{number:03}", self.book)
    }

    /// The contract with this premium in the price of each leg.
    fn at(&self, premium: Micro) -> Option<Contract> {
        let mut contract = self.contract.clone();
        let (Terms::CrudeOffer(sale) | Terms::ProductSale(sale, _)) = &mut contract.terms else {
            return None;
        };
        let dearer = |one: &Priced| {
            let price = one.price.dearer(premium)?;
            Some(Priced {
                price,
                ..one.clone()
            })
        };
        sale.legs = sale.legs.iter().map(dearer).collect::<Option<_>>()?;
        Some(contract)
    }

    /// The offers of one month, in the order of their days. `draw` gives the same 64 bits whenever it is asked for the same thing in the same month.
    /// `None` if the month lies at the end of the calendar.
    pub fn month(&self, year: i16, month: u8, draw: impl Fn(Draw) -> u64) -> Option<Vec<Offer>> {
        let first = CivilDate::new(year, month, 1).ok()?;
        let next = month_later(first, 1).ok()?;
        let after = month_later(first, 2).ok()?;
        let days = u64::try_from(next.day_number() - first.day_number()).ok()?;
        let (least, most) = self.offers;
        let more = pick(draw(Draw::HowMany), u64::from(most - least) + 1);
        let count = least + u16::try_from(more).ok()?;
        let (from, to, step) = self.premium;
        let steps = u64::try_from(to.0.checked_sub(from.0)? / step.0).ok()?;
        let offer = |n: u16| {
            let day = i64::try_from(pick(draw(Draw::Day(n)), days)).ok()?;
            let made = first.day_number() + day;
            let up = i64::try_from(pick(draw(Draw::Premium(n)), steps + 1)).ok()?;
            let premium = Micro(from.0 + up * step.0);
            let mut contract = self.at(premium)?;
            contract.id = ContractId::parse(&self.name(year, month, n)).ok()?;
            contract.first_day = next;
            contract.last_day = CivilDate::from_day_number(after.day_number() - 1)?;
            Some(Offer {
                made: CivilDate::from_day_number(made)?,
                until: CivilDate::from_day_number(made + i64::from(self.open_days))?,
                premium,
                contract,
            })
        };
        let mut offers: Vec<Offer> = (1..=count).map(offer).collect::<Option<_>>()?;
        offers.sort_by(|a, b| (a.made, &a.contract.id).cmp(&(b.made, &b.contract.id)));
        Some(offers)
    }
}
