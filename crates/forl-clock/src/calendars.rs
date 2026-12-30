//! Which instants a civil period begins and ends at, and which clocks decide over which physics (§25.2, §57.4).
//!
//! A boundary is looked up in the rows of `registries/calendars.toml` and worked out in integers (INV-TIME-03). A
//! period that no row covers refuses 506; none is ever made up from an average month.

use crate::{ClockError, ClockSchedule, ClockSet};
use forl_types::{
    CalendarId, CalendarRow, CivilDate, ClockDecl, ClockPeriod, ClockRole, ClockRow, Digest32,
    Encoder, PeriodCode, PeriodRule, SimTimeNs, TimeRefusal,
};
use std::collections::BTreeMap;

const SECOND: i128 = 1_000_000_000;
const DAY: i128 = 86_400 * SECOND;

/// The calendars of a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Calendars {
    rows: BTreeMap<CalendarId, CalendarRow>,
    digest: Digest32,
}

impl Calendars {
    pub fn new(rows: Vec<CalendarRow>) -> Result<Self, ClockError> {
        let mut by_id = BTreeMap::new();
        for row in rows {
            let id = row.id.clone();
            if by_id.insert(id.clone(), row).is_some() {
                return Err(ClockError::DuplicateCalendar(id));
            }
        }
        let mut out = Encoder::new();
        for row in by_id.values() {
            out.field(&row.encode());
        }
        Ok(Self {
            rows: by_id,
            digest: Digest32::of("forl.calendars.v1", &out.into_bytes()),
        })
    }

    /// Binds every row, transitions included.
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    fn row(&self, calendar: &CalendarId) -> Result<&CalendarRow, ClockError> {
        self.rows
            .get(calendar)
            .ok_or_else(|| missing(calendar, "any period".into()))
    }

    /// The first instant of a period and the first after it: `[start, end)`.
    pub fn period(
        &self,
        calendar: &CalendarId,
        code: PeriodCode,
    ) -> Result<(SimTimeNs, SimTimeNs), ClockError> {
        let row = self.row(calendar)?;
        let (first, end) = code.days();
        if !row.periods.contains(&code.rule())
            || first < row.covers.0.day_number()
            || end > row.covers.1.day_number()
        {
            return Err(missing(calendar, code.to_string()));
        }
        Ok((midnight(row, first)?, midnight(row, end)?))
    }

    /// The civil day that an instant lies in.
    pub fn day_at(&self, calendar: &CalendarId, at: SimTimeNs) -> Result<CivilDate, ClockError> {
        let row = self.row(calendar)?;
        let (day, _) = civil(row, at, row.offset_s);
        Some(day)
            .filter(|day| (row.covers.0.day_number()..row.covers.1.day_number()).contains(day))
            .and_then(CivilDate::from_day_number)
            .ok_or_else(|| missing(calendar, format!("the day of {at:?}")))
    }

    /// The period of this division that an instant lies in.
    pub fn period_at(
        &self,
        calendar: &CalendarId,
        rule: PeriodRule,
        at: SimTimeNs,
    ) -> Result<PeriodCode, ClockError> {
        let code = PeriodCode::containing(rule, self.day_at(calendar, at)?);
        self.period(calendar, code)?;
        Ok(code)
    }

    /// What the clocks on the wall show: the date and the seconds since its midnight. A label only. The same reading
    /// can belong to two instants, so nothing is ever scheduled by it. A row with seasons speaks of whole years, from
    /// that of its first season to that of its last. In any other year nobody has said what the wall shows.
    pub fn wall_at(
        &self,
        calendar: &CalendarId,
        at: SimTimeNs,
    ) -> Result<(CivilDate, u32), ClockError> {
        let row = self.row(calendar)?;
        let year = self.day_at(calendar, at)?.year();
        if row
            .season_years()
            .is_some_and(|years| !years.contains(&year))
        {
            return Err(missing(calendar, format!("the seasons of {year}")));
        }
        let utc = i128::from(at.0) + i128::from(row.epoch.0);
        let offset_s = row
            .transitions
            .iter()
            .find(|season| (i128::from(season.from.0)..i128::from(season.to.0)).contains(&utc))
            .map_or(row.offset_s, |season| season.offset_s);
        let (day, into) = civil(row, at, offset_s);
        CivilDate::from_day_number(day)
            .map(|date| (date, (into / SECOND) as u32))
            .ok_or_else(|| missing(calendar, format!("the day of {at:?}")))
    }

    /// The schedule of a clock over `[from, through]`. A fixed period needs no calendar. A civil one begins with the
    /// boundary at or before `from` and ends with the first at or after `through`, all of them this calendar's.
    pub fn schedule(
        &self,
        clock: ClockDecl,
        from: SimTimeNs,
        through: SimTimeNs,
    ) -> Result<ClockSchedule, ClockError> {
        if through < from {
            return Err(ClockError::ReversedWindow {
                now: from,
                stop: through,
            });
        }
        let ClockPeriod::Civil(rule) = clock.period() else {
            return ClockSchedule::fixed(clock);
        };
        let Some((calendar, division)) = rule.division() else {
            return Err(ClockError::UnknownRule(rule.clone()));
        };
        let mut code = self.period_at(&calendar, division, from)?;
        let mut boundaries = vec![self.period(&calendar, code)?.0];
        loop {
            let end = self.period(&calendar, code)?.1;
            boundaries.push(end);
            if end >= through {
                break;
            }
            code = code
                .next()
                .ok_or_else(|| missing(&calendar, format!("the period after {code}")))?;
        }
        // So that `at(from)` knows the first boundary for one.
        let before = boundaries[0].0.checked_sub(1).map(SimTimeNs);
        let before = before.ok_or(ClockError::Time(TimeRefusal::SimTimeOverflow))?;
        ClockSchedule::civil(clock, self.digest, before, boundaries)
    }
}

fn missing(calendar: &CalendarId, period: String) -> ClockError {
    ClockError::CalendarRowMissing {
        calendar: calendar.clone(),
        period,
    }
}

/// Midnight of the day with this number.
fn midnight(row: &CalendarRow, day: i64) -> Result<SimTimeNs, ClockError> {
    let utc = i128::from(day) * DAY - i128::from(row.offset_s) * SECOND;
    i64::try_from(utc - i128::from(row.epoch.0))
        .map(SimTimeNs)
        .map_err(|_| ClockError::Time(TimeRefusal::SimTimeOverflow))
}

/// The number of the civil day at this offset and the nanoseconds since its midnight.
fn civil(row: &CalendarRow, at: SimTimeNs, offset_s: i32) -> (i64, i128) {
    let local = i128::from(at.0) + i128::from(row.epoch.0) + i128::from(offset_s) * SECOND;
    // Two i64 and a day's offset: the quotient has six digits.
    (local.div_euclid(DAY) as i64, local.rem_euclid(DAY))
}

/// A role's clock, bound to the physics that it decides over. There is none for a clock that would decide more often
/// than the physics moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockBinding {
    role: ClockRole,
    clock: ClockDecl,
}

impl ClockBinding {
    pub fn new(row: ClockRow, physics: &ClockDecl) -> Result<Self, ClockError> {
        let ClockRow { role, decl: clock } = row;
        if clock.period() != physics.period() {
            let (shortest, _) = lengths(&clock)?;
            let (_, step) = lengths(physics)?;
            if shortest < step {
                return Err(ClockError::FinerThanPhysics {
                    clock: clock.name().clone(),
                    physics: physics.name().clone(),
                });
            }
        }
        Ok(Self { role, clock })
    }

    pub fn role(&self) -> ClockRole {
        self.role
    }

    pub fn clock(&self) -> &ClockDecl {
        &self.clock
    }
}

fn lengths(clock: &ClockDecl) -> Result<(i64, i64), ClockError> {
    let period = clock.period();
    match (period.lengths(), period) {
        (Some(lengths), _) => Ok(lengths),
        (None, ClockPeriod::Civil(rule)) => Err(ClockError::UnknownRule(rule.clone())),
        (None, ClockPeriod::FixedNs(_)) => unreachable!("a fixed period has a length"),
    }
}

impl ClockSet {
    /// The clocks of these bindings over `[from, through]`.
    pub fn bound(
        bindings: &[ClockBinding],
        calendars: &Calendars,
        from: SimTimeNs,
        through: SimTimeNs,
    ) -> Result<Self, ClockError> {
        bindings
            .iter()
            .map(|binding| calendars.schedule(binding.clock.clone(), from, through))
            .collect::<Result<_, _>>()
            .and_then(Self::new)
    }
}
