//! `registries/calendars.toml` and `registries/priority.toml` (BD-060; plan §25.1, §25.2, §25.4, §57.4).
//!
//! Load-time rules, each named by its lint id:
//! - `calendars/duplicate-id`: a second row with this calendar id;
//! - `calendars/dst-dependent-day`: a civil day other than 86,400 s, or boundaries on the clock on the wall
//!   (OPEN-CLK-02: refused until that is ruled);
//! - `calendars/periods`: no division, a division twice, or one that this calendar does not have: `rfs` has the
//!   compliance year alone, the others days, months and quarters;
//! - `calendars/covers`: the days covered run backwards, leave out the epoch, or lie off the simulated clock;
//! - `calendars/transition`: a season that ends before it begins, overlaps another, changes nothing, stands more than
//!   two hours off its calendar, or leaves a year out;
//! - `calendars/utc`: an offset or a season for `utc`;
//! - `calendars/control-period`: a control clock faster than 1 s or slower than 60 s (§25.2);
//! - `calendars/clock-roles`: not exactly one clock for each role, or two of one name;
//! - `calendars/month-is-civil`: a fixed period for months or years, or a civil one for a shorter clock;
//! - `calendars/unknown-rule`: a clock on a calendar or division that no row has;
//! - `calendars/hierarchy`: a deciding clock less than four times as slow as the next faster one (§25.2);
//! - `priority/class-order`: not every class exactly once;
//! - `priority/role-order`: a role twice or without a proper name, or `Hse` and `Reliability` not in front (§25.4,
//!   OPEN-CLK-01).

use crate::read::{Obj, R, document, invariant, is_utc_instant};
use crate::{ErrorKind, Milestone, RegistrySchema};
use forl_types::{
    CalendarId, CalendarRow, CalendarRuleId, CivilDate, ClockDecl, ClockName, ClockPeriod,
    ClockRole, ClockRow, PeriodRule, PriorityClass, PriorityOrderRow, SimDurationNs, TzTransition,
    UtcInstant, civil_year, is_role_name,
};
use std::collections::BTreeSet;

/// `registries/calendars.toml`: the calendars, and the clocks that run on them.
pub struct Calendars;

/// `registries/priority.toml`: what comes first when things happen at one instant.
pub struct Priority;

const CALENDARS: &str = "calendars";
const PRIORITY: &str = "priority";
const SECOND: i128 = 1_000_000_000;
const DAY_S: i64 = 86_400;
/// No place has ever moved its clocks by more.
const SEASON_S: i32 = 7_200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarsRows {
    pub source: String,
    pub calendars: Vec<CalendarRow>,
    /// One a role, in the order of the file.
    pub clocks: Vec<ClockRow>,
}

/// `YYYY-MM-DDTHH:MM:SSZ`; a leap second has no place on a clock whose days are all alike.
fn utc(o: &mut Obj<'_>, key: &str) -> R<UtcInstant> {
    let text = o.str(key)?;
    let instant = || {
        if !text.is_ascii() || !is_utc_instant(&text) || &text[17..19] == "60" {
            return None;
        }
        let day = text[..10].parse::<CivilDate>().ok()?.day_number();
        let two = |at: usize| text[at..at + 2].parse::<i64>().ok();
        let seconds = day * DAY_S + two(11)? * 3_600 + two(14)? * 60 + two(17)?;
        i64::try_from(i128::from(seconds) * SECOND).ok()
    };
    match instant() {
        Some(ns) => Ok(UtcInstant(ns)),
        None => o.fail(
            ErrorKind::BadValue,
            key,
            format!("{text:?} is not a UTC instant YYYY-MM-DDTHH:MM:SSZ of this clock"),
        ),
    }
}

fn day(o: &mut Obj<'_>, key: &str) -> R<CivilDate> {
    let text = o.str(key)?;
    match text.parse() {
        Ok(day) => Ok(day),
        Err(error) => o.fail(ErrorKind::BadValue, key, format!("{error}")),
    }
}

fn offset(o: &mut Obj<'_>) -> R<i32> {
    let seconds = o.int("offset_s")?;
    match i32::try_from(seconds) {
        Ok(offset) if seconds.abs() < DAY_S => Ok(offset),
        _ => o.fail(
            ErrorKind::BadValue,
            "offset_s",
            format!("{seconds} s is no offset from UTC"),
        ),
    }
}

fn calendar_row(mut o: Obj<'_>, epoch: UtcInstant) -> R<CalendarRow> {
    let text = o.str("id")?;
    o.set_row(&text);
    let id = match CalendarId::parse(&text) {
        Ok(id) => id,
        Err(error) => return o.fail(ErrorKind::BadId, "id", format!("{error}")),
    };
    let day_s = o.int("day_s")?;
    let wall = o.pick(
        "boundaries",
        &[("fixed-offset", false), ("wall-clock", true)],
    )?;
    if day_s != DAY_S || wall {
        return Err(o.invariant(
            "calendars/dst-dependent-day",
            if wall { "boundaries" } else { "day_s" },
            "a civil day is 86,400 s at a fixed offset until OPEN-CLK-02 is ruled",
        ));
    }
    let offset_s = offset(&mut o)?;
    let mut periods = Vec::new();
    for token in o.strs("periods")? {
        let rule = PeriodRule::from_token(&token).filter(|rule| {
            (*rule == PeriodRule::ComplianceYear) == (text == "rfs") && !periods.contains(rule)
        });
        let Some(rule) = rule else {
            return Err(o.invariant(
                "calendars/periods",
                "periods",
                format!("{token:?} is twice there, or no division of this calendar"),
            ));
        };
        periods.push(rule);
    }
    if periods.is_empty() {
        return Err(o.invariant("calendars/periods", "periods", "it divides nothing"));
    }
    let covers = (day(&mut o, "first_day")?, day(&mut o, "end_day")?);
    // Midnights as nanoseconds of the simulated clock.
    let midnight = |date: CivilDate| {
        (i128::from(date.day_number()) * i128::from(DAY_S) - i128::from(offset_s)) * SECOND
            - i128::from(epoch.0)
    };
    let (start, end) = (midnight(covers.0), midnight(covers.1));
    if start > 0 || end <= 0 || i64::try_from(start).is_err() || i64::try_from(end).is_err() {
        return Err(o.invariant(
            "calendars/covers",
            "first_day",
            format!(
                "{} to {} must hold the epoch and fit the simulated clock",
                covers.0, covers.1
            ),
        ));
    }
    let mut transitions: Vec<TzTransition> = Vec::new();
    for mut t in o.opt_tables("transition")? {
        t.set_row(&text);
        let season = TzTransition {
            from: utc(&mut t, "from")?,
            to: utc(&mut t, "to")?,
            offset_s: offset(&mut t)?,
        };
        // The same civil year as the season before it, or the next one: a year without a season would pass for one in
        // which the clocks never changed.
        let follows = |before: &TzTransition| {
            let years = [before.to, season.from].map(|at| civil_year(at, offset_s));
            before.to <= season.from
                && matches!(years, [Some(last), Some(next)] if next - last <= 1)
        };
        if season.from >= season.to
            || season.offset_s == offset_s
            || season.offset_s.abs_diff(offset_s) > SEASON_S.unsigned_abs()
            || !transitions.last().is_none_or(follows)
        {
            return Err(t.invariant(
                "calendars/transition",
                "from",
                "a season begins after the one before it and at most a year later, ends later than it begins, and has \
                 an offset of its own within two hours of the calendar's",
            ));
        }
        t.finish()?;
        transitions.push(season);
    }
    if text == "utc" && (offset_s != 0 || !transitions.is_empty()) {
        return Err(o.invariant(
            "calendars/utc",
            "offset_s",
            "UTC has no offset and no seasons",
        ));
    }
    // Whose dates these are: a law or a published table, never the host's.
    let zone_table = if transitions.is_empty() {
        String::new()
    } else {
        o.text("zone_table_basis")?;
        o.text("zone_table")?
    };
    o.opt_str("note")?;
    o.finish()?;
    Ok(CalendarRow {
        id,
        epoch,
        offset_s,
        periods,
        covers,
        zone_table,
        transitions,
    })
}

fn clock_row(mut o: Obj<'_>, calendars: &[CalendarRow]) -> R<ClockRow> {
    let role = o.pick("role", &ClockRole::ALL.map(|role| (role.name(), role)))?;
    o.set_row(role.name());
    let text = o.str("name")?;
    let name = match ClockName::parse(&text) {
        Ok(name) => name,
        Err(error) => return o.fail(ErrorKind::BadId, "name", format!("{error}")),
    };
    let civil = matches!(role, ClockRole::Month | ClockRole::Capital);
    if civil != o.has("rule") || civil == o.has("period_ns") {
        return Err(o.invariant(
            "calendars/month-is-civil",
            if civil { "rule" } else { "period_ns" },
            "months and years have a calendar's rule, and only they; every other clock a period in nanoseconds",
        ));
    }
    let phase = SimDurationNs(o.int("phase_ns")?);
    let period = if civil {
        let text = o.str("rule")?;
        let known = |rule: &CalendarRuleId| {
            rule.division().is_some_and(|(id, division)| {
                calendars
                    .iter()
                    .any(|row| row.id == id && row.periods.contains(&division))
            })
        };
        match CalendarRuleId::parse(&text) {
            Ok(rule) if known(&rule) && phase.0 == 0 => ClockPeriod::Civil(rule),
            _ => {
                return Err(o.invariant(
                    "calendars/unknown-rule",
                    "rule",
                    format!(
                        "{text:?} with a phase of {} ns is no row's calendar:division",
                        phase.0
                    ),
                ));
            }
        }
    } else {
        let ns = o.int("period_ns")?;
        match ClockPeriod::fixed(ns) {
            Ok(_)
                if role == ClockRole::Control
                    && !(SECOND..=60 * SECOND).contains(&i128::from(ns)) =>
            {
                return Err(o.invariant(
                    "calendars/control-period",
                    "period_ns",
                    "the control clock runs at 1 to 60 s",
                ));
            }
            Ok(period) => period,
            Err(refusal) => return o.fail(ErrorKind::BadValue, "period_ns", format!("{refusal}")),
        }
    };
    o.opt_str("note")?;
    let decl = match ClockDecl::new(name, period, phase) {
        Ok(decl) => decl,
        Err(refusal) => return o.fail(ErrorKind::BadValue, "period_ns", format!("{refusal}")),
    };
    o.finish()?;
    Ok(ClockRow { role, decl })
}

impl RegistrySchema for Calendars {
    const NAME: &'static str = CALENDARS;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M0;
    const OWNER: &'static str = "BD-060";
    type Rows = CalendarsRows;

    fn parse(bytes: &[u8]) -> R<CalendarsRows> {
        let t = document(CALENDARS, bytes)?;
        let mut root = Obj::root(CALENDARS, &t);
        root.version("schema_version", 1)?;
        let source = root.text("source")?;
        let epoch = utc(&mut root, "epoch")?;
        let mut calendars: Vec<CalendarRow> = Vec::new();
        for o in root.tables("calendar")? {
            let row = calendar_row(o, epoch)?;
            if calendars.iter().any(|other| other.id == row.id) {
                return Err(invariant(
                    CALENDARS,
                    "calendars/duplicate-id",
                    row.id.as_str(),
                    "id",
                    "a second row with this id",
                ));
            }
            calendars.push(row);
        }
        let mut clocks = Vec::new();
        for o in root.tables("clock")? {
            clocks.push(clock_row(o, &calendars)?);
        }
        root.finish()?;
        let names: BTreeSet<_> = clocks.iter().map(|clock| clock.decl.name()).collect();
        let mut deciding = Vec::new();
        for role in ClockRole::ALL {
            let mut of_role = clocks.iter().filter(|clock| clock.role == role);
            let (Some(clock), None) = (of_role.next(), of_role.next()) else {
                return Err(invariant(
                    CALENDARS,
                    "calendars/clock-roles",
                    role.name(),
                    "clock",
                    "each role has exactly one clock",
                ));
            };
            if role.decides() {
                deciding.push(clock);
            }
        }
        if names.len() != clocks.len() {
            return Err(invariant(
                CALENDARS,
                "calendars/clock-roles",
                "-",
                "clock",
                "two clocks have one name",
            ));
        }
        // From the fastest role to the slowest, as `ClockRole::ALL` has them.
        for pair in deciding.windows(2) {
            let far = match (
                pair[0].decl.period().lengths(),
                pair[1].decl.period().lengths(),
            ) {
                (Some((_, faster)), Some((slower, _))) => slower / 4 >= faster,
                _ => false,
            };
            if !far {
                return Err(invariant(
                    CALENDARS,
                    "calendars/hierarchy",
                    pair[1].role.name(),
                    "clock",
                    format!(
                        "it must be at least four times as slow as {}",
                        pair[0].role.name()
                    ),
                ));
            }
        }
        Ok(CalendarsRows {
            source,
            calendars,
            clocks,
        })
    }

    fn count(rows: &CalendarsRows) -> usize {
        rows.calendars.len() + rows.clocks.len()
    }
}

/// §25.4's names of the classes.
const CLASSES: [(&str, PriorityClass); 10] = [
    ("Close", PriorityClass::Close),
    ("Expire", PriorityClass::Expire),
    ("Exogenous", PriorityClass::Exogenous),
    ("Commit", PriorityClass::Commit),
    ("Collect", PriorityClass::Collect),
    ("Release", PriorityClass::Release),
    ("Authority", PriorityClass::Authority),
    ("Execute", PriorityClass::Execute),
    ("Wake", PriorityClass::Wake),
    ("ApplyMove", PriorityClass::ApplyMove),
];

impl RegistrySchema for Priority {
    const NAME: &'static str = PRIORITY;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M0;
    const OWNER: &'static str = "BD-060";
    type Rows = PriorityOrderRow;

    fn parse(bytes: &[u8]) -> R<PriorityOrderRow> {
        let t = document(PRIORITY, bytes)?;
        let mut root = Obj::root(PRIORITY, &t);
        root.version("schema_version", 1)?;
        root.text("source")?;
        let mut classes: Vec<PriorityClass> = Vec::new();
        for mut o in root.tables("class")? {
            let class = o.pick("name", &CLASSES)?;
            o.set_row(format!("{class:?}"));
            o.text("items")?;
            if classes.contains(&class) {
                return Err(o.invariant(
                    "priority/class-order",
                    "name",
                    "this class is twice there",
                ));
            }
            o.finish()?;
            classes.push(class);
        }
        if classes.len() != CLASSES.len() {
            return Err(invariant(
                PRIORITY,
                "priority/class-order",
                "-",
                "class",
                format!("{} of the ten classes", classes.len()),
            ));
        }
        let roles = root.strs("roles")?;
        let distinct: BTreeSet<_> = roles.iter().collect();
        if distinct.len() != roles.len()
            || !roles.iter().all(|role| is_role_name(role))
            || roles.first().map(String::as_str) != Some("Hse")
            || roles.get(1).map(String::as_str) != Some("Reliability")
        {
            return Err(root.invariant(
                "priority/role-order",
                "roles",
                "each role once and by a proper name, Hse first and Reliability second",
            ));
        }
        root.finish()?;
        Ok(PriorityOrderRow { classes, roles })
    }

    fn count(rows: &PriorityOrderRow) -> usize {
        rows.classes.len() + rows.roles.len()
    }
}
