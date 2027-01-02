//! A company's account: the RINs that it holds, what each was used for, and what it still owes (80.1407 and 80.1427; INV-REG-03).

use super::{CATEGORIES, Law, Standards, Use};
use forl_types::{Refusal, RegistryError};
use std::collections::BTreeMap;
use std::fmt;

/// The D code of a RIN: what the fuel was made of.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Code {
    D3,
    D4,
    D5,
    D6,
    D7,
}

impl Code {
    pub const ALL: [Self; 5] = [Self::D3, Self::D4, Self::D5, Self::D6, Self::D7];

    /// Which categories it may be counted toward: 80.1427(a)(2). One of cellulosic diesel may be counted toward either of the two narrow ones, and not toward both.
    pub const fn serves(self) -> [bool; 4] {
        match self {
            Self::D3 => Use::D3.serves(),
            Self::D4 => Use::D4.serves(),
            Self::D5 => Use::D5.serves(),
            Self::D6 => Use::D6.serves(),
            Self::D7 => [true; 4],
        }
    }
}

/// RINs of one kind and one year that were bought together: `RIN-2026-D4-1`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct RinLotId {
    /// The year in which the fuel was made.
    pub year: u16,
    pub code: Code,
    pub number: u32,
}

impl RinLotId {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.strip_prefix("RIN-")?.split('-');
        let (year, code, number) = (parts.next()?, parts.next()?, parts.next()?);
        let code = Code::ALL
            .into_iter()
            .find(|one| format!("{one:?}") == code)?;
        let (year, number) = (year.parse().ok()?, number.parse().ok()?);
        // What it is written like is what it is called, so no lot has two names.
        let id = Self { year, code, number };
        (id.to_string() == text).then_some(id)
    }
}

impl fmt::Display for RinLotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RIN-{:04}-{:?}-{}", self.year, self.code, self.number)
    }
}

/// Some RINs of a lot, retired once, and the categories that they are counted toward.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Retired {
    pub lot: RinLotId,
    pub rins: u64,
    pub toward: [bool; 4],
}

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

/// What cannot be done, whatever it would pay.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Breach {
    /// The account holds no such lot, or fewer RINs of it than that.
    NotHeld(RinLotId),
    /// The D code does not count toward this category.
    Ineligible { lot: RinLotId, category: usize },
    /// It was to be used up and counted toward no category.
    Idle(RinLotId),
    /// A D7 RIN was counted as cellulosic biofuel and as biomass-based diesel: 80.1427(a)(3)(ii).
    BothWays(RinLotId),
    /// Good for its own year and the next one: 80.1427(a)(6)(i).
    Vintage(RinLotId),
    /// More than a fifth of this obligation was met with RINs of the year before: 80.1427(a)(5).
    TooManyOld(usize),
    /// Short in this category two years in a row: 80.1427(b)(1).
    DeficitAgain(usize),
    /// The account's next year is this one. No year is passed over, none is opened twice, and nothing is retired or closed in a year that is not open.
    Order(u16),
    /// More RINs than can be counted.
    Uncounted(RinLotId),
}

impl fmt::Display for Breach {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let named = |category: &usize| CATEGORIES.get(*category).copied().unwrap_or("nothing");
        match self {
            Self::NotHeld(lot) => write!(f, "{lot} does not hold so many RINs"),
            Self::Ineligible { lot, category } => {
                write!(f, "{lot} does not count toward {}", named(category))
            }
            Self::Idle(lot) => write!(f, "{lot} is counted toward nothing"),
            Self::BothWays(lot) => write!(f, "{lot} is counted as cellulosic and as diesel both"),
            Self::Vintage(lot) => write!(f, "{lot} is neither of this year nor of the last"),
            Self::TooManyOld(category) => {
                write!(f, "over a fifth of {} is a year old", named(category))
            }
            Self::DeficitAgain(category) => {
                write!(f, "{} is short two years in a row", named(category))
            }
            Self::Order(year) => write!(f, "the account stands at {year}"),
            Self::Uncounted(lot) => write!(f, "{lot} would hold more RINs than can be counted"),
        }
    }
}

/// A breach, and the account as it was before it. The account itself did not change.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Refused {
    pub breach: Breach,
    pub state: Box<RfsAccount>,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}; {}", self.breach, self.state)
    }
}

impl std::error::Error for Refused {}

/// 704 `hard_requirement_breach`, with the subcases `credit_vintage_ineligible` and `deficit_carry_prohibited` for those two.
impl TryFrom<&Refused> for Refusal {
    type Error = RegistryError;

    fn try_from(why: &Refused) -> Result<Self, RegistryError> {
        let subcase = match why.breach {
            Breach::Vintage(_) => Some("credit_vintage_ineligible"),
            Breach::DeficitAgain(_) => Some("deficit_carry_prohibited"),
            _ => None,
        };
        Self::new(704, subcase, "forl-rulebook", why.to_string())
    }
}

/// The year that is being settled.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Open {
    owed: Parts,
    met: Parts,
    /// What of `met` was made in the year before.
    old: Parts,
}

/// The RINs of an obligated party and what it owes, from one year to the next.
///
/// Every step is done whole or not at all.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RfsAccount {
    /// The year that is open, or the next one to be opened.
    year: u16,
    open: Option<Open>,
    /// What the last year was short of. This one owes it as well.
    carried: Parts,
    lots: BTreeMap<RinLotId, u64>,
    /// Which RINs served which categories, in the order in which they were retired, each with the year that it settled.
    retired: Vec<(u16, Retired)>,
}

/// Ten-thousandths of a RIN as RINs.
fn rins(parts: u128) -> String {
    format!("{}.{:04}", parts / PARTS, parts % PARTS)
}

impl fmt::Display for RfsAccount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: holds", self.year)?;
        let held = self.lots.iter().filter(|(_, rins)| **rins > 0);
        for (lot, rins) in held {
            write!(f, " {lot} {rins}")?;
        }
        for (name, parts) in [("carried in", self.carried), ("owes", self.owing())] {
            write!(f, "; {name}")?;
            for (category, parts) in CATEGORIES.iter().zip(parts) {
                write!(f, " {category} {}", rins(parts))?;
            }
        }
        Ok(())
    }
}

impl RfsAccount {
    /// An account that starts with `year`. What the year before left behind is `carried`: nothing, or what it was short of.
    pub fn starting(year: u16, carried: Parts) -> Self {
        Self {
            year,
            open: None,
            carried,
            lots: BTreeMap::new(),
            retired: Vec::new(),
        }
    }

    pub const fn year(&self) -> u16 {
        self.year
    }

    /// The RINs that nobody has used.
    pub const fn lots(&self) -> &BTreeMap<RinLotId, u64> {
        &self.lots
    }

    pub const fn carried(&self) -> Parts {
        self.carried
    }

    /// What was used, and which categories each of them served.
    pub fn retired(&self) -> &[(u16, Retired)] {
        &self.retired
    }

    /// What the open year still lacks in each category. Before a year is opened that is what was carried into it.
    pub fn owing(&self) -> Parts {
        match &self.open {
            Some(open) => std::array::from_fn(|k| open.owed[k].saturating_sub(open.met[k])),
            None => self.carried,
        }
    }

    fn refused(&self, breach: Breach) -> Refused {
        Refused {
            breach,
            state: Box::new(self.clone()),
        }
    }

    pub fn buy(&mut self, lot: RinLotId, rins: u64) -> Result<(), Refused> {
        let held = self.lots.get(&lot).copied().unwrap_or(0);
        let sum = held.checked_add(rins);
        let sum = sum.ok_or_else(|| self.refused(Breach::Uncounted(lot)))?;
        self.lots.insert(lot, sum);
        Ok(())
    }

    /// Begin to settle a year, once its gallons are known: what they owe by its law, and what was carried in.
    pub fn open(&mut self, law: &Law, gallons: u64) -> Result<(), Refused> {
        if self.open.is_some() || law.year != self.year {
            return Err(self.refused(Breach::Order(self.year)));
        }
        self.open = Some(Open {
            owed: obligation(law.standards, gallons, self.carried),
            ..Open::default()
        });
        Ok(())
    }

    /// Use RINs for the open year. If one of them may not be used like that, none is.
    pub fn retire(&mut self, all: &[Retired]) -> Result<(), Refused> {
        let mut next = self.clone();
        match next.take(all) {
            Ok(()) => {
                *self = next;
                Ok(())
            }
            Err(breach) => Err(self.refused(breach)),
        }
    }

    fn take(&mut self, all: &[Retired]) -> Result<(), Breach> {
        let year = self.year;
        let open = self.open.as_mut().ok_or(Breach::Order(year))?;
        for one in all {
            let lot = one.lot;
            let held = self.lots.get_mut(&lot).ok_or(Breach::NotHeld(lot))?;
            *held = held.checked_sub(one.rins).ok_or(Breach::NotHeld(lot))?;
            let old = lot.year.checked_add(1) == Some(year);
            if lot.year != year && !old {
                return Err(Breach::Vintage(lot));
            }
            if one.toward == [false; 4] {
                return Err(Breach::Idle(lot));
            }
            if one.toward[0] && one.toward[1] && lot.code == Code::D7 {
                return Err(Breach::BothWays(lot));
            }
            let parts = u128::from(one.rins) * PARTS;
            for category in (0..4).filter(|category| one.toward[*category]) {
                if !lot.code.serves()[category] {
                    return Err(Breach::Ineligible { lot, category });
                }
                open.met[category] += parts;
                if old {
                    open.old[category] += parts;
                }
            }
            self.retired.push((year, *one));
        }
        match (0..4).find(|k| open.old[*k] * 5 > open.owed[*k]) {
            Some(category) => Err(Breach::TooManyOld(category)),
            None => Ok(()),
        }
    }

    /// Close the open year on the day when it has to be settled, and go on to the next. What is short goes with it, once: whoever was short in the same category the year
    /// before has to find the RINs first, and the year stays open.
    pub fn close(&mut self) -> Result<Parts, Refused> {
        let next = self.year.checked_add(1).filter(|_| self.open.is_some());
        let next = next.ok_or_else(|| self.refused(Breach::Order(self.year)))?;
        let short = self.owing();
        if let Some(category) = (0..4).find(|k| self.carried[*k] > 0 && short[*k] > 0) {
            return Err(self.refused(Breach::DeficitAgain(category)));
        }
        (self.year, self.open, self.carried) = (next, None, short);
        Ok(short)
    }
}
