//! Civil dates, the named periods of a calendar, and the rows that `registries/calendars.toml` and
//! `registries/priority.toml` are read into (plan §25.1, §25.2, §57.4; BD-060).
//!
//! Integers only. Nothing here knows a time zone or asks the host for a date. Which instant of a simulated clock a
//! civil day begins at is a [`CalendarRow`]'s to say.

use crate::ids::{CalendarId, CalendarRuleId, IdCell, IdError};
use crate::{
    ClockDecl, ClockPeriod, DecodeError, DecodeErrorKind, Decoder, Encoder, PriorityClass,
    TimeDecodeError, UtcInstant,
};
use std::{fmt, ops::RangeInclusive, str::FromStr};

/// A day of the proleptic Gregorian calendar, in the years 1 to 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate {
    y: i16,
    m: u8,
    d: u8,
}

const LAST_YEAR: i16 = 9999;

fn days_in_month(y: i16, m: u8) -> u8 {
    match m {
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Decimal digits and nothing else; `u16::from_str` would take a sign.
fn number(text: &str) -> Option<u16> {
    (!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

fn year(text: &str) -> Option<i16> {
    let year = (text.len() == 4).then(|| number(text)).flatten()?;
    i16::try_from(year).ok().filter(|y| *y > 0)
}

fn month(text: &str) -> Option<u8> {
    let month = (text.len() == 2).then(|| number(text)).flatten()?;
    u8::try_from(month).ok().filter(|m| (1..=12).contains(m))
}

impl CivilDate {
    pub fn new(y: i16, m: u8, d: u8) -> Result<Self, IdError> {
        if (1..=LAST_YEAR).contains(&y)
            && (1..=12).contains(&m)
            && (1..=days_in_month(y, m)).contains(&d)
        {
            Ok(Self { y, m, d })
        } else {
            let text = format!("{y:04}-{m:02}-{d:02}");
            Err(IdError::strict("CivilDate", IdCell::Text(&text)))
        }
    }

    pub fn year(self) -> i16 {
        self.y
    }

    pub fn month(self) -> u8 {
        self.m
    }

    pub fn day(self) -> u8 {
        self.d
    }

    /// Days since 1970-01-01. The year is taken to begin in March, so that a leap day is its last.
    pub fn day_number(self) -> i64 {
        let y = i64::from(self.y) - i64::from(self.m <= 2);
        let from_march = (i64::from(self.m) + 9) % 12;
        let day_of_year = (153 * from_march + 2) / 5 + i64::from(self.d) - 1;
        365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + day_of_year - 719_468
    }

    /// The day with this number, if it lies in the years 1 to 9999.
    pub fn from_day_number(days: i64) -> Option<Self> {
        let days = days.checked_add(719_468)?;
        let era = days.div_euclid(146_097);
        let of_era = days.rem_euclid(146_097);
        let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
        let day_of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let from_march = (5 * day_of_year + 2) / 153;
        let d = day_of_year - (153 * from_march + 2) / 5 + 1;
        let m = (from_march + 2) % 12 + 1;
        let y = year_of_era + era * 400 + i64::from(m <= 2);
        Self::new(
            i16::try_from(y).ok()?,
            u8::try_from(m).ok()?,
            u8::try_from(d).ok()?,
        )
        .ok()
    }

    pub fn encode(self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(&self.y.to_le_bytes());
        out.field(&[self.m]);
        out.field(&[self.d]);
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Decoder::new("forl.civil_date.v1", bytes);
        let y = i16::from_le_bytes(input.fixed()?);
        let [m] = input.fixed()?;
        let [d] = input.fixed()?;
        let date = Self::new(y, m, d).map_err(|_| input.error(DecodeErrorKind::InvalidValue))?;
        input.finish()?;
        Ok(date)
    }
}

impl fmt::Display for CivilDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.y, self.m, self.d)
    }
}

impl FromStr for CivilDate {
    type Err = IdError;

    /// `YYYY-MM-DD` and no other spelling.
    fn from_str(text: &str) -> Result<Self, IdError> {
        let parts = || {
            let (y, rest) = text.split_once('-')?;
            let (m, d) = rest.split_once('-')?;
            let d = (d.len() == 2).then(|| number(d)).flatten()?;
            Self::new(year(y)?, month(m)?, u8::try_from(d).ok()?).ok()
        };
        parts().ok_or_else(|| IdError::strict("CivilDate", IdCell::Text(text)))
    }
}

/// The civil year that an instant lies in where the time is this far from UTC.
pub fn civil_year(at: UtcInstant, offset_s: i32) -> Option<i16> {
    let local = at.0.div_euclid(1_000_000_000) + i64::from(offset_s);
    CivilDate::from_day_number(local.div_euclid(86_400)).map(CivilDate::year)
}

/// How a calendar divides its years. The plan names two more, a GHGRP reporting year (M1) and FA's fiscal periods
/// (M3); until a calendar brings one its codes do not parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PeriodRule {
    /// What the shocks of a market are drawn by (§25.7).
    Day,
    Month,
    Quarter,
    /// The compliance year of the Renewable Fuel Standard.
    ComplianceYear,
}

impl PeriodRule {
    pub const ALL: [Self; 4] = [Self::Day, Self::Month, Self::Quarter, Self::ComplianceYear];

    /// What a code begins with, and what a calendar's row and a clock's rule call the division.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Day => "D",
            Self::Month => "M",
            Self::Quarter => "Q",
            Self::ComplianceYear => "RFS-CY",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|rule| rule.token() == token)
    }

    /// The days of its shortest and of its longest period.
    pub const fn days(self) -> (i64, i64) {
        match self {
            Self::Day => (1, 1),
            Self::Month => (28, 31),
            Self::Quarter => (90, 92),
            Self::ComplianceYear => (365, 366),
        }
    }

    /// None for a day, which is no number of months.
    const fn months(self) -> Option<u8> {
        match self {
            Self::Day => None,
            Self::Month => Some(1),
            Self::Quarter => Some(3),
            Self::ComplianceYear => Some(12),
        }
    }
}

/// One named period: `D:2027-03-14`, `M:2027-03`, `Q:2027Q1` or `RFS-CY:2027`. Its text is its identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeriodCode {
    rule: PeriodRule,
    first: CivilDate,
}

impl PeriodCode {
    pub fn parse(text: &str) -> Result<Self, IdError> {
        let parts = || {
            let (token, rest) = text.split_once(':')?;
            let rule = PeriodRule::from_token(token)?;
            let (y, m) = match rule {
                PeriodRule::Day => {
                    let first = rest.parse().ok()?;
                    return Some(Self { rule, first });
                }
                PeriodRule::Month => {
                    let (y, m) = rest.split_once('-')?;
                    (year(y)?, month(m)?)
                }
                PeriodRule::Quarter => {
                    let (y, n) = rest.split_once('Q')?;
                    let n = ["1", "2", "3", "4"].iter().position(|q| *q == n)?;
                    (year(y)?, 3 * n as u8 + 1)
                }
                PeriodRule::ComplianceYear => (year(rest)?, 1),
            };
            let first = CivilDate { y, m, d: 1 };
            Some(Self { rule, first })
        };
        parts().ok_or_else(|| IdError::strict("PeriodCode", IdCell::Text(text)))
    }

    /// The period of this division that a day lies in.
    pub fn containing(rule: PeriodRule, day: CivilDate) -> Self {
        let first = rule.months().map_or(day, |months| CivilDate {
            m: (day.m - 1) / months * months + 1,
            d: 1,
            ..day
        });
        Self { rule, first }
    }

    pub fn rule(self) -> PeriodRule {
        self.rule
    }

    pub fn first_day(self) -> CivilDate {
        self.first
    }

    /// The period after this one; none follows the year 9999.
    pub fn next(self) -> Option<Self> {
        let day = CivilDate::from_day_number(self.days().1)?;
        Some(Self::containing(self.rule, day))
    }

    /// The numbers of its first day and of the day after its last.
    pub fn days(self) -> (i64, i64) {
        let first = self.first.day_number();
        let Some(months) = self.rule.months() else {
            return (first, first + 1);
        };
        let m = self.first.m + months - 1;
        let d = days_in_month(self.first.y, m);
        let last = CivilDate { m, d, ..self.first };
        (first, last.day_number() + 1)
    }

    pub fn encode(self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(self.to_string().as_bytes());
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Decoder::new("forl.period_code.v1", bytes);
        let code =
            Self::parse(input.text()?).map_err(|_| input.error(DecodeErrorKind::InvalidValue))?;
        input.finish()?;
        Ok(code)
    }
}

impl fmt::Display for PeriodCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let CivilDate { y, m, .. } = self.first;
        match self.rule {
            PeriodRule::Day => write!(f, "D:{}", self.first),
            PeriodRule::Month => write!(f, "M:{y:04}-{m:02}"),
            PeriodRule::Quarter => write!(f, "Q:{y:04}Q{}", m.div_ceil(3)),
            PeriodRule::ComplianceYear => write!(f, "RFS-CY:{y:04}"),
        }
    }
}

impl FromStr for PeriodCode {
    type Err = IdError;

    fn from_str(text: &str) -> Result<Self, IdError> {
        Self::parse(text)
    }
}

/// A season in which the clocks on the wall stand off the calendar's own offset. Both of its ends are instants, so an
/// hour that the wall shows twice has two different instants and is never counted twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TzTransition {
    pub from: UtcInstant,
    pub to: UtcInstant,
    /// What the wall shows less UTC, in seconds.
    pub offset_s: i32,
}

/// One calendar of `registries/calendars.toml`: how its civil days lie on the simulated clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarRow {
    pub id: CalendarId,
    /// The instant that `SimTimeNs(0)` stands for.
    pub epoch: UtcInstant,
    /// Civil time less UTC, in seconds. A day begins at midnight of this offset the whole year round (OPEN-CLK-02).
    pub offset_s: i32,
    pub periods: Vec<PeriodRule>,
    /// The first day it speaks of, and the day after the last.
    pub covers: (CivilDate, CivilDate),
    /// The version of the table that the transitions come from; empty without any.
    pub zone_table: String,
    /// For labels only; no boundary follows them.
    pub transitions: Vec<TzTransition>,
}

impl CalendarRow {
    /// The years that its seasons speak of, first and last; none for a calendar whose clocks never change.
    pub fn season_years(&self) -> Option<RangeInclusive<i16>> {
        let (first, last) = (self.transitions.first()?, self.transitions.last()?);
        Some(civil_year(first.from, self.offset_s)?..=civil_year(last.to, self.offset_s)?)
    }

    pub fn encode(&self) -> Vec<u8> {
        let Self {
            id,
            epoch,
            offset_s,
            periods,
            covers,
            zone_table,
            transitions,
        } = self;
        let mut out = Encoder::new();
        out.field(id.as_str().as_bytes());
        out.field(&epoch.0.to_le_bytes());
        out.field(&offset_s.to_le_bytes());
        out.field(&(periods.len() as u64).to_le_bytes());
        for rule in periods {
            out.field(rule.token().as_bytes());
        }
        out.field(&covers.0.encode());
        out.field(&covers.1.encode());
        out.field(zone_table.as_bytes());
        out.field(&(transitions.len() as u64).to_le_bytes());
        for TzTransition { from, to, offset_s } in transitions {
            out.field(&from.0.to_le_bytes());
            out.field(&to.0.to_le_bytes());
            out.field(&offset_s.to_le_bytes());
        }
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Decoder::new("forl.calendar_row.v1", bytes);
        let id = CalendarId::parse(input.text()?)
            .map_err(|_| input.error(DecodeErrorKind::InvalidValue))?;
        let epoch = UtcInstant(i64::from_le_bytes(input.fixed()?));
        let offset_s = i32::from_le_bytes(input.fixed()?);
        let mut periods = Vec::new();
        for _ in 0..u64::from_le_bytes(input.fixed()?) {
            let rule = PeriodRule::from_token(input.text()?);
            periods.push(rule.ok_or_else(|| input.error(DecodeErrorKind::InvalidValue))?);
        }
        let covers = (
            CivilDate::decode(input.field()?)?,
            CivilDate::decode(input.field()?)?,
        );
        let zone_table = input.text()?.to_owned();
        let mut transitions = Vec::new();
        for _ in 0..u64::from_le_bytes(input.fixed()?) {
            transitions.push(TzTransition {
                from: UtcInstant(i64::from_le_bytes(input.fixed()?)),
                to: UtcInstant(i64::from_le_bytes(input.fixed()?)),
                offset_s: i32::from_le_bytes(input.fixed()?),
            });
        }
        input.finish()?;
        Ok(Self {
            id,
            epoch,
            offset_s,
            periods,
            covers,
            zone_table,
            transitions,
        })
    }
}

impl CalendarRuleId {
    /// A clock's rule names a calendar and one of its divisions, `rfs:RFS-CY` for one.
    pub fn division(&self) -> Option<(CalendarId, PeriodRule)> {
        let (calendar, token) = self.as_str().rsplit_once(':')?;
        Some((
            CalendarId::parse(calendar).ok()?,
            PeriodRule::from_token(token)?,
        ))
    }
}

impl ClockPeriod {
    /// Its shortest and its longest length in nanoseconds; none for a rule that names no division.
    pub fn lengths(&self) -> Option<(i64, i64)> {
        const DAY: i64 = 86_400 * 1_000_000_000;
        match self {
            Self::FixedNs(ns) => Some((ns.get(), ns.get())),
            Self::Civil(rule) => {
                let (least, most) = rule.division()?.1.days();
                Some((least * DAY, most * DAY))
            }
        }
    }
}

/// Whose rhythm a clock is (§25.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClockRole {
    Control,
    Ops,
    /// Laboratory returns and tank gauges. It observes: §25.2 leaves it out of the ratios between neighbouring clocks, though it
    /// lists the decisions on laboratory and data quality beside it.
    Shift,
    Day,
    Month,
    /// Turnarounds and capital.
    Capital,
}

impl ClockRole {
    pub const ALL: [Self; 6] = [
        Self::Control,
        Self::Ops,
        Self::Shift,
        Self::Day,
        Self::Month,
        Self::Capital,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Control => "Control",
            Self::Ops => "Ops",
            Self::Shift => "Shift",
            Self::Day => "Day",
            Self::Month => "Month",
            Self::Capital => "Capital",
        }
    }

    pub const fn decides(self) -> bool {
        !matches!(self, Self::Shift)
    }
}

/// One clock of `registries/calendars.toml`: a role and the declaration it runs on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockRow {
    pub role: ClockRole,
    pub decl: ClockDecl,
}

impl ClockRow {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(self.role.name().as_bytes());
        out.field(&self.decl.encode());
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, TimeDecodeError> {
        let mut input = Decoder::new("forl.clock_row.v1", bytes);
        let name = input.text()?;
        let role = ClockRole::ALL
            .into_iter()
            .find(|role| role.name() == name)
            .ok_or_else(|| input.error(DecodeErrorKind::InvalidValue))?;
        let decl = ClockDecl::decode(input.field()?)?;
        input.finish()?;
        Ok(Self { role, decl })
    }
}

/// `registries/priority.toml`: the order of the ten classes at one instant, and the order of the roles whose moves
/// meet in it (§25.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriorityOrderRow {
    pub classes: Vec<PriorityClass>,
    pub roles: Vec<String>,
}

/// Whether a role may have this name: ASCII letters and digits, with `-`, `_`, `.` and `:` between them.
pub fn is_role_name(text: &str) -> bool {
    let plain = |b: &u8| b.is_ascii_alphanumeric();
    let bytes = text.as_bytes();
    bytes.first().is_some_and(plain)
        && bytes.last().is_some_and(plain)
        && bytes.iter().all(|b| plain(b) || b"-_.:".contains(b))
}

impl PriorityOrderRow {
    pub fn encode(&self) -> Vec<u8> {
        let Self { classes, roles } = self;
        let mut out = Encoder::new();
        out.field(&classes.iter().map(|class| class.tag()).collect::<Vec<_>>());
        for role in roles {
            out.field(role.as_bytes());
        }
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Decoder::new("forl.priority_order_row.v1", bytes);
        let classes = input
            .field()?
            .iter()
            .map(|tag| PriorityClass::ALL.get(usize::from(*tag)).copied())
            .collect::<Option<_>>()
            .ok_or_else(|| input.error(DecodeErrorKind::InvalidValue))?;
        let mut roles = Vec::new();
        while !input.is_empty() {
            roles.push(input.text()?.to_owned());
        }
        Ok(Self { classes, roles })
    }
}
