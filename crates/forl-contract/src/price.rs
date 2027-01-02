//! What a barrel costs under a contract (plan §29.2 and §29.3). Every step is exact, and only an invoice is rounded.

use crate::option::Right;
use crate::terms::{Event, Priced};
use forl_qty::{
    Amount, CurrencyId, ExactMoney, MeasureUnitId, MicroBblUnit, Money, QtyError, Rational,
    RoundingEvent, RoundingRule, UnitPrice, round_money,
};
use forl_types::{CivilDate, FactorId, KeyToken, PartyId};
use std::collections::BTreeMap;
use std::fmt;
use std::num::{NonZeroU64, NonZeroU128};

/// A number of a contract, counted in millionths: dollars a barrel, barrels, or a measured quality. A file has it as a decimal number with at most six places.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Micro(pub i64);

const ONE: i64 = 1_000_000;

/// A fraction of two whole numbers. The lower one is never zero where this is called.
fn over(num: i128, den: i128) -> Rational {
    let sign = den.signum();
    let den = NonZeroU128::new(den.unsigned_abs()).expect("no zero below the line");
    Rational::new(num * sign, den)
}

impl Micro {
    #[must_use]
    pub fn exact(self) -> Rational {
        over(self.0.into(), ONE.into())
    }

    /// `71.25`, and no exponent: what the file says is what is counted.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('-').unwrap_or(text);
        let (whole, places) = digits.split_once('.').unwrap_or((digits, ""));
        let plain = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty() || places.len() > 6 || !plain(whole) || !plain(places) {
            return None;
        }
        let number: i64 = format!("{whole}{places:0<6}").parse().ok()?;
        Some(Self(if digits == text { number } else { -number }))
    }

    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }
}

impl fmt::Display for Micro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let (all, one) = (self.0.unsigned_abs(), ONE.unsigned_abs());
        let places = format!("{:06}", all % one);
        let places = places.trim_end_matches('0');
        let dot = if places.is_empty() { "" } else { "." };
        write!(f, "{sign}{}{dot}{places}", all / one)
    }
}

/// What the publisher of an index said about a day.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Quote {
    At(Micro),
    /// A weekend or a holiday. The day counts for nothing.
    Closed,
}

/// The quotes that are known by now. `None` is a day of which nobody has heard, and no average passes over one.
pub type Board<'a> = dyn Fn(&FactorId, CivilDate) -> Option<Quote> + 'a;

/// What has happened to a delivery, and what was measured in it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Facts {
    pub happened: BTreeMap<Event, CivilDate>,
    pub measured: BTreeMap<KeyToken, Micro>,
}

/// The days whose quotes are averaged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Window {
    /// From the `first` to the `last` day after an event. Days before it are negative.
    Days {
        around: Event,
        first: i16,
        last: i16,
        /// Whether only days with a quote are counted. Then day 1 is the first quoted day after the event, and day 0 is that of the event, if it has a quote.
        quoted: bool,
    },
    /// The month of delivery, or one so many months later.
    Month { later: i8 },
}

/// What a quality that was measured adds to the price: `usd` for each `step` above `from`, and as much less for each below it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Escalator {
    pub property: KeyToken,
    pub from: Micro,
    pub step: Micro,
    pub usd: Micro,
}

/// `PricingFormula` of plan §29.2, in dollars a barrel.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Pricing {
    IndexAverage {
        index: FactorId,
        window: Window,
        differential: Micro,
        escalators: Vec<Escalator>,
    },
    Netback {
        index: FactorId,
        window: Window,
        deductions: Vec<(KeyToken, Micro)>,
    },
    /// The posting that is in force at the rack on the day of delivery, less a discount.
    RackMinus {
        rack: FactorId,
        minus: Micro,
    },
    Fixed {
        usd: Micro,
    },
    TollingFee {
        usd: Micro,
        owner_of_feed: PartyId,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PriceError {
    /// The price waits for something that has not happened.
    NotYet(Event),
    /// Nobody has said yet what this index did on this day.
    NoQuote {
        index: FactorId,
        day: CivilDate,
    },
    /// All days of the window were closed, or thirty in a row.
    NeverQuoted {
        index: FactorId,
        near: CivilDate,
    },
    NotMeasured(KeyToken),
    /// (29.2): the differential is not the one that makes the window worth as much as the reference.
    OutOfParity {
        stated: Micro,
        wanted: Rational,
    },
    /// An option is worth this much more than its holder pays for it.
    FreeOption {
        short_usd: Rational,
    },
    /// The worlds of an option do not come in the order of what its holder knows, or there are none.
    Worlds(&'static str),
    Size(QtyError),
    /// Too large to be counted, or a day outside the calendar.
    TooFar,
}

impl fmt::Display for PriceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let usd = |r: &Rational| format!("{}/{}", r.num(), r.den());
        match self {
            Self::NotYet(event) => write!(f, "the price waits for the {}", event.word()),
            Self::NoQuote { index, day } => write!(f, "no word yet of {index} on {day}"),
            Self::NeverQuoted { index, near } => {
                write!(f, "{index} was not quoted on any of the days near {near}")
            }
            Self::NotMeasured(property) => write!(f, "nobody has measured {property}"),
            Self::OutOfParity { stated, wanted } => write!(
                f,
                "the differential is {stated} and has to be {} $/bbl",
                usd(wanted)
            ),
            Self::FreeOption { short_usd } => write!(
                f,
                "the option is worth {} $/bbl more than its holder pays",
                usd(short_usd)
            ),
            Self::Worlds(what) => f.write_str(what),
            Self::Size(why) => write!(f, "{why}"),
            Self::TooFar => f.write_str("a number or a day is too large"),
        }
    }
}

impl std::error::Error for PriceError {}

impl From<QtyError> for PriceError {
    fn from(why: QtyError) -> Self {
        Self::Size(why)
    }
}

type R<T> = Result<T, PriceError>;

impl Facts {
    pub fn day(&self, event: Event) -> R<CivilDate> {
        let day = self.happened.get(&event);
        day.copied().ok_or(PriceError::NotYet(event))
    }
}

fn shift(day: CivilDate, by: i64) -> R<CivilDate> {
    CivilDate::from_day_number(day.day_number() + by).ok_or(PriceError::TooFar)
}

/// The first day of the month that comes so many months later.
pub(crate) fn month_later(day: CivilDate, later: i64) -> R<CivilDate> {
    let month = i64::from(day.year()) * 12 + i64::from(day.month()) - 1 + later;
    let year = i16::try_from(month.div_euclid(12)).map_err(|_| PriceError::TooFar)?;
    let month = u8::try_from(month.rem_euclid(12) + 1).map_err(|_| PriceError::TooFar)?;
    CivilDate::new(year, month, 1).map_err(|_| PriceError::TooFar)
}

fn asked(board: &Board<'_>, index: &FactorId, day: CivilDate) -> R<Option<Micro>> {
    match board(index, day) {
        Some(Quote::At(usd)) => Ok(Some(usd)),
        Some(Quote::Closed) => Ok(None),
        None => Err(PriceError::NoQuote {
            index: index.clone(),
            day,
        }),
    }
}

/// The next quote after or before this day, `step` being 1 or -1, and its day.
fn next(board: &Board<'_>, index: &FactorId, day: CivilDate, step: i64) -> R<(CivilDate, Micro)> {
    for n in 1..=30 {
        let day = shift(day, n * step)?;
        if let Some(usd) = asked(board, index, day)? {
            return Ok((day, usd));
        }
    }
    let (index, near) = (index.clone(), day);
    Err(PriceError::NeverQuoted { index, near })
}

impl Window {
    /// The quotes that fall into it, in no order.
    fn quotes(self, index: &FactorId, facts: &Facts, board: &Board<'_>) -> R<Vec<Micro>> {
        let within = |from: CivilDate, days: std::ops::Range<i64>| {
            let quotes = days.map(|n| asked(board, index, shift(from, n)?));
            let quotes: R<Vec<Option<Micro>>> = quotes.collect();
            quotes.map(|all| all.into_iter().flatten().collect::<Vec<_>>())
        };
        let (near, quotes) = match self {
            Self::Month { later } => {
                let first = month_later(facts.day(Event::Delivery)?, later.into())?;
                let days = month_later(first, 1)?.day_number() - first.day_number();
                (first, within(first, 0..days)?)
            }
            Self::Days {
                around,
                first,
                last,
                quoted: false,
            } => {
                let near = facts.day(around)?;
                (near, within(near, first.into()..i64::from(last) + 1)?)
            }
            Self::Days {
                around,
                first,
                last,
                quoted: true,
            } => {
                let near = facts.day(around)?;
                let mut quotes = Vec::new();
                if first <= 0 && last >= 0 {
                    quotes.extend(asked(board, index, near)?);
                }
                for (step, nearest, farthest) in [(1, first, last), (-1, -last, -first)] {
                    let mut day = near;
                    for n in 1..=farthest {
                        let (at, usd) = next(board, index, day, step)?;
                        day = at;
                        if n >= nearest {
                            quotes.push(usd);
                        }
                    }
                }
                (near, quotes)
            }
        };
        if quotes.is_empty() {
            let index = index.clone();
            return Err(PriceError::NeverQuoted { index, near });
        }
        Ok(quotes)
    }

    pub fn average(self, index: &FactorId, facts: &Facts, board: &Board<'_>) -> R<Rational> {
        let quotes = self.quotes(index, facts, board)?;
        let sum: i128 = quotes.iter().map(|usd| i128::from(usd.0)).sum();
        let count = i128::try_from(quotes.len()).map_err(|_| PriceError::TooFar)?;
        Ok(over(sum, count * i128::from(ONE)))
    }
}

/// The price of a barrel, and the terms that it is made of.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Price {
    pub lines: Vec<(String, Rational)>,
    pub usd: Rational,
}

impl Price {
    fn of(lines: Vec<(String, Rational)>) -> R<Self> {
        let sum = lines
            .iter()
            .try_fold(Rational::from_int(0), |sum, (_, usd)| sum.checked_add(*usd));
        Ok(Self { usd: sum?, lines })
    }
}

impl Pricing {
    /// The terms of the price, as far as the facts and the quotes are known. A price below nothing is a price.
    fn lines(&self, facts: &Facts, board: &Board<'_>) -> R<Vec<(String, Rational)>> {
        let less = |usd: Micro| over(-i128::from(usd.0), ONE.into());
        Ok(match self {
            Self::IndexAverage {
                index,
                window,
                differential,
                escalators,
            } => {
                let mut lines = vec![
                    (index.to_string(), window.average(index, facts, board)?),
                    ("differential".into(), differential.exact()),
                ];
                for one in escalators {
                    let measured = facts.measured.get(&one.property);
                    let measured =
                        measured.ok_or_else(|| PriceError::NotMeasured(one.property.clone()))?;
                    let above = i128::from(measured.0) - i128::from(one.from.0);
                    let usd = above * i128::from(one.usd.0);
                    let usd = over(usd, i128::from(one.step.0) * i128::from(ONE));
                    lines.push((one.property.to_string(), usd));
                }
                lines
            }
            Self::Netback {
                index,
                window,
                deductions,
            } => {
                let mut lines = vec![(index.to_string(), window.average(index, facts, board)?)];
                lines.extend(
                    deductions
                        .iter()
                        .map(|(what, usd)| (what.to_string(), less(*usd))),
                );
                lines
            }
            Self::RackMinus { rack, minus } => {
                let day = facts.day(Event::Delivery)?;
                let usd = match asked(board, rack, day)? {
                    Some(usd) => usd,
                    None => next(board, rack, day, -1)?.1,
                };
                vec![
                    (rack.to_string(), usd.exact()),
                    ("discount".into(), less(*minus)),
                ]
            }
            Self::Fixed { usd } => vec![("fixed".into(), usd.exact())],
            Self::TollingFee { usd, .. } => vec![("fee".into(), usd.exact())],
        })
    }

    pub fn price(&self, facts: &Facts, board: &Board<'_>) -> R<Price> {
        Price::of(self.lines(facts, board)?)
    }

    /// The same formula with this much more to pay for a barrel. A netback and a fee have no place for it.
    #[must_use]
    pub fn dearer(&self, usd: Micro) -> Option<Self> {
        let mut dearer = self.clone();
        match &mut dearer {
            Self::IndexAverage { differential, .. } => {
                *differential = differential.checked_add(usd)?;
            }
            Self::Fixed { usd: fixed } => *fixed = fixed.checked_add(usd)?,
            Self::RackMinus { minus, .. } => *minus = Micro(minus.0.checked_sub(usd.0)?),
            Self::Netback { .. } | Self::TollingFee { .. } => return None,
        }
        Some(dearer)
    }
}

/// What is to be paid for a delivery.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Invoice {
    pub price: Price,
    pub exact: ExactMoney,
    pub usd: Money,
    pub rounding: RoundingEvent,
}

impl Priced {
    /// The formula, and what the holders of its options pay for them. A buyer's option makes the barrel dearer, and a seller's one cheaper.
    pub fn price(&self, facts: &Facts, board: &Board<'_>) -> R<Price> {
        let mut lines = self.price.lines(facts, board)?;
        for option in &self.options {
            let usd = i128::from(option.premium.0);
            let usd = if option.holder_buys { usd } else { -usd };
            lines.push((option.right.word().into(), over(usd, ONE.into())));
        }
        Price::of(lines)
    }

    /// What a barrel costs under the window of the formula, and under each that an option lets its holder take in its place. What the option costs is not in it: `worth`
    /// takes these numbers, one world after another, and says what it should.
    pub fn by_window(&self, facts: &Facts, board: &Board<'_>) -> R<Vec<Rational>> {
        let others = self
            .options
            .iter()
            .filter_map(|option| match &option.right {
                Right::Window(windows) => Some(windows),
                _ => None,
            });
        let mut all = vec![self.price.price(facts, board)?.usd];
        for other in others.flatten() {
            let mut price = self.price.clone();
            if let Pricing::IndexAverage { window, .. } | Pricing::Netback { window, .. } =
                &mut price
            {
                *window = *other;
            }
            all.push(price.price(facts, board)?.usd);
        }
        Ok(all)
    }

    /// The invoice for so many barrels, in the volume basis of the leg.
    pub fn invoice(
        &self,
        barrels: Micro,
        facts: &Facts,
        board: &Board<'_>,
        rule: RoundingRule,
    ) -> R<Invoice> {
        let price = self.price(facts, board)?;
        let cents = price.usd.checked_mul(Rational::from_int(100))?;
        let den = NonZeroU64::try_from(cents.den()).map_err(|_| PriceError::TooFar)?;
        let (usd, bbl) = (CurrencyId::parse("USD")?, MeasureUnitId::parse("bbl")?);
        let basis = self.leg.quantity.measure.basis();
        let unit = UnitPrice::new(cents.num(), den, usd, bbl, Some(basis.clone()))?;
        let volume = Amount::<MicroBblUnit>::new(barrels.0.into());
        let exact = unit.cost(volume, Some(&basis))?;
        let (usd, rounding) = round_money(rule, &exact)?;
        Ok(Invoice {
            price,
            exact,
            usd,
            rounding,
        })
    }
}

/// (29.2): what is expected of two averages at the time of the quote, and what was agreed on top.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Parity {
    pub reference: Rational,
    pub window: Rational,
    pub negotiated: Micro,
    pub tolerance: Micro,
}

impl Parity {
    /// Reference less window, and never the other way round: the differential closes the gap between them.
    pub fn differential(&self) -> R<Rational> {
        let gap = self.reference.checked_sub(self.window)?;
        Ok(gap.checked_add(self.negotiated.exact())?)
    }

    /// INV-MKT-06 for the differential that a contract states.
    pub fn check(&self, stated: Micro) -> R<()> {
        let wanted = self.differential()?;
        let off = stated.exact().checked_sub(wanted)?;
        let size = Rational::new(off.num().abs(), off.den());
        if size.checked_sub(self.tolerance.exact())?.num() > 0 {
            return Err(PriceError::OutOfParity { stated, wanted });
        }
        Ok(())
    }
}
