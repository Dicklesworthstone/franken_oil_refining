use forl_types::UtcInstant;
use std::fmt;

/// The first moment of a civil day, UTC.
///
/// # Panics
///
/// If the calendar has no such day, or if it lies outside the years 1678 to 2261, which nanoseconds in 64 bits can count.
pub const fn day(year: i64, month: i64, day: i64) -> UtcInstant {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + leap as i64,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    assert!(1678 <= year && year <= 2261, "a year that can be counted");
    assert!(1 <= month && month <= 12, "a month from 1 to 12");
    assert!(1 <= day && day <= days, "a day of that month");
    // Years begin in March here, so that a leap day is the last of its year.
    let year = if month > 2 { year } else { year - 1 };
    let of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let days = year * 365 + year / 4 - year / 100 + year / 400 + of_year - 719_468;
    UtcInstant(days * 86_400 * 1_000_000_000)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    /// Announced for comment. It never governs.
    Proposed,
    Final,
}

/// What one publication says about one parameter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edition<P, V> {
    pub param: P,
    pub value: V,
    /// The day it was published. Nobody could rely on it before.
    pub published: UtcInstant,
    /// The first day of what it governs. That may lie long before the day on which it was published: a rule of April 2026 lowered what the gallons of 2025 owe.
    pub governs_from: UtcInstant,
    pub status: Status,
    /// The publication, the day on which it came into force, and the paragraph.
    pub source: &'static str,
}

/// All editions of some parameters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rulebook<P, V>(Vec<Edition<P, V>>);

/// Why a book cannot be made.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BookError<P> {
    NoSource(P),
    /// Two final editions of one parameter, published on one day and governing from one day: which of them holds?
    Twice(P),
}

/// Why no edition answers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuleError<P> {
    /// The book has no final edition. FORL-REF-812, `rule_parameter_missing`.
    Missing(P),
    /// The first final edition was published on this later day. FORL-REF-510, `rule_edition`.
    NotYetKnown(P, UtcInstant),
    /// What was public then governs from this later day on only.
    NotYetGoverned(P, UtcInstant),
}

impl<P: fmt::Debug> fmt::Display for RuleError<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(param) => write!(f, "the rulebook has nothing for {param:?}"),
            Self::NotYetKnown(param, _) => {
                write!(f, "what governs {param:?} was not yet published")
            }
            Self::NotYetGoverned(param, _) => {
                write!(f, "{param:?} was not yet governed on that day")
            }
        }
    }
}

impl<P: fmt::Debug> std::error::Error for RuleError<P> {}

impl<P: Clone + Eq, V> Rulebook<P, V> {
    pub fn new(editions: impl IntoIterator<Item = Edition<P, V>>) -> Result<Self, BookError<P>> {
        let editions: Vec<_> = editions.into_iter().collect();
        for (place, one) in editions.iter().enumerate() {
            if one.source.trim().is_empty() {
                return Err(BookError::NoSource(one.param.clone()));
            }
            let same = |other: &&Edition<P, V>| {
                (&other.param, other.published, other.governs_from)
                    == (&one.param, one.published, one.governs_from)
                    && (other.status, one.status) == (Status::Final, Status::Final)
            };
            if editions[..place].iter().any(|other| same(&other)) {
                return Err(BookError::Twice(one.param.clone()));
            }
        }
        Ok(Self(editions))
    }

    pub fn editions(&self) -> &[Edition<P, V>] {
        &self.0
    }

    /// The edition that governs `param` for what was done on the day `done`, as somebody could know it at the moment `known`: of the final editions published by
    /// then and governing that day, the one that began to govern last, and of two such the one published last.
    pub fn at(
        &self,
        param: &P,
        done: UtcInstant,
        known: UtcInstant,
    ) -> Result<&Edition<P, V>, RuleError<P>> {
        let of = || {
            let all = self.0.iter();
            all.filter(|one| one.param == *param && one.status == Status::Final)
        };
        let public = || of().filter(|one| one.published <= known);
        let governs = public().filter(|one| one.governs_from <= done);
        if let Some(one) = governs.max_by_key(|one| (one.governs_from, one.published)) {
            return Ok(one);
        }
        if let Some(first) = public().map(|one| one.governs_from).min() {
            return Err(RuleError::NotYetGoverned(param.clone(), first));
        }
        Err(match of().map(|one| one.published).min() {
            Some(first) => RuleError::NotYetKnown(param.clone(), first),
            None => RuleError::Missing(param.clone()),
        })
    }
}
