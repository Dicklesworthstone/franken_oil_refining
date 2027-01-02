//! BD-291: the gate G-TIME-01 (§57.9, §66.9). Every civil period within 150 years of the world's epoch goes to its two ends and back, each boundary is
//! where a calendar that is not ours puts it, and a clock or an instant that whole nanoseconds cannot hold refuses 109. Which of two events of one instant
//! comes first is another gate's question (G-CLK-ORDER).
//!
//! The expected instants are in `tests/fixtures/bd_291/expected.txt`, from `boundaries.py` beside it. Lines that begin with `BD291` are for
//! `scripts/e2e/bd_291_time_gate.sh`, which makes the gate's record of them.

use forl_clock::{Calendars, ClockError};
use forl_registry::RegistrySchema;
use forl_registry::schemas;
use forl_types::{
    CalendarId, CalendarRow, CivilDate, ClockPeriod, Digest32, PeriodCode, PeriodRule, Refusal,
    SimTimeNs,
};
use std::fmt::Write;

const CALENDARS: &str = include_str!("../../../registries/calendars.toml");
const EXPECTED: &str = include_str!("../../../tests/fixtures/bd_291/expected.txt");
const HOUR: i64 = 3_600_000_000_000;
const DAY: i64 = 24 * HOUR;
/// The end of February 2028 at the site, by expected.txt: a leap year's month end.
const LEAP_MONTH_END: i64 = 36_720_000_000_000_000;

fn rows() -> Vec<CalendarRow> {
    let rows = schemas::Calendars::parse(CALENDARS.as_bytes()).expect("the shipped calendars load");
    rows.calendars
}

fn row(id: &str) -> CalendarRow {
    let found = rows().into_iter().find(|row| row.id.as_str() == id);
    found.unwrap_or_else(|| panic!("no calendar {id}"))
}

fn shipped() -> Calendars {
    Calendars::new(rows()).expect("the shipped calendars")
}

/// A calendar as the gate asks it: from a period to its two ends, and from an instant to its period.
trait Judged {
    fn ends(&self, id: &CalendarId, code: PeriodCode) -> Result<(i64, i64), ClockError>;
    fn back(&self, id: &CalendarId, rule: PeriodRule, at: i64) -> Result<PeriodCode, ClockError>;
}

impl Judged for Calendars {
    fn ends(&self, id: &CalendarId, code: PeriodCode) -> Result<(i64, i64), ClockError> {
        self.period(id, code).map(|(start, end)| (start.0, end.0))
    }

    fn back(&self, id: &CalendarId, rule: PeriodRule, at: i64) -> Result<PeriodCode, ClockError> {
        self.period_at(id, rule, SimTimeNs(at))
    }
}

/// What the gate finds in one calendar.
#[derive(Default)]
struct Found {
    periods: usize,
    /// Where a period does not go to its ends and back, or does not begin where the one before it ends.
    round_trip: Vec<String>,
    /// Where a boundary is not the instant that expected.txt has.
    instants: Vec<String>,
}

fn judge(under: &impl Judged, row: &CalendarRow) -> Found {
    let (id, mut found, mut table) = (&row.id, Found::default(), String::new());
    for rule in &row.periods {
        let mut code = PeriodCode::containing(*rule, row.covers.0);
        let mut before = None;
        while code.days().1 <= row.covers.1.day_number() {
            let (start, end) = match under.ends(id, code) {
                Ok(ends) => ends,
                Err(error) => {
                    found.round_trip.push(format!("{id} {code}: {error}"));
                    break;
                }
            };
            let mut wrong = |what: String| {
                let said = format!("{id} {code} [{start}, {end}): {what}");
                found.round_trip.push(said);
            };
            if start >= end {
                wrong("it ends before it begins".into());
            }
            let mut inside = vec![(start, code), (end - 1, code)];
            if let Some((last, stop)) = before {
                inside.push((start - 1, last));
                if stop != start {
                    wrong(format!("{last} ends at {stop}"));
                }
            }
            for (at, home) in inside {
                let back = under.back(id, *rule, at);
                if back != Ok(home) {
                    wrong(format!("{at} belongs to {home} and comes back as {back:?}"));
                }
            }
            writeln!(table, "{code} {start} {end}").expect("a string takes every line");
            found.periods += 1;
            before = Some((code, end));
            match code.next() {
                Some(next) => code = next,
                None => break,
            }
        }
    }
    let digest = Digest32::of_content(table.as_bytes());
    let whole = format!("table {id} {} {digest}", found.periods);
    if !EXPECTED.lines().any(|line| line == whole) {
        found
            .instants
            .push(format!("expected.txt has no {whole:?}"));
    }
    let prefix = format!("period {id} ");
    for one in EXPECTED.lines().filter_map(|l| l.strip_prefix(&prefix)) {
        if !table.lines().any(|line| line == one) {
            found.instants.push(format!("{id}: not {one}"));
        }
    }
    found
}

/// The instants at which the site's wall clocks change, and what they show just before and at each, against expected.txt.
fn seasons(row: &CalendarRow) -> Vec<String> {
    let calendars = Calendars::new(vec![row.clone()]).expect("one calendar");
    let wall = |at: i64| {
        let (_, second) = calendars.wall_at(&row.id, SimTimeNs(at)).expect("a season");
        i64::from(second)
    };
    let expected = EXPECTED.lines().filter_map(|l| l.strip_prefix("season "));
    let expected: Vec<Vec<i64>> = expected
        .map(|line| line.split(' ').map(|n| n.parse().unwrap()).collect())
        .collect();
    let mut wrong = Vec::new();
    if expected.len() != row.transitions.len() {
        wrong.push(format!("{} seasons", row.transitions.len()));
    }
    for (want, season) in expected.iter().zip(&row.transitions) {
        let (begin, end) = (want[1], want[2]);
        let ends = [season.from, season.to].map(|utc| utc.0 - row.epoch.0);
        let shown = [begin - 1, begin, end - 1, end].map(wall);
        if ends != [begin, end] || shown[..] != want[3..] {
            wrong.push(format!("{}: {ends:?}, the wall shows {shown:?}", want[0]));
        }
    }
    wrong
}

fn gate_line(arm: &str, control: &str, name: &str, holds: bool, told: &str) {
    println!(
        "BD291-GATE {{\"gate\":\"G-TIME-01\",\"arm\":{arm:?},\"control\":{control:?},\"name\":{name:?},\"holds\":{holds},\"told\":{told:?}}}"
    );
}

/// What the gate must find nothing wrong with.
fn honest(id: &str, periods: usize) {
    let row = row(id);
    let found = judge(&shipped(), &row);
    let faults = [found.round_trip, found.instants].concat();
    let told = match faults.first() {
        Some(fault) => fault.clone(),
        None => format!(
            "{periods} periods from {} to {}",
            row.covers.0, row.covers.1
        ),
    };
    let holds = faults.is_empty() && found.periods == periods;
    gate_line("round_trip", "honest", id, holds, &told);
    assert!(holds, "{id}: {} periods, {faults:#?}", found.periods);
}

#[test]
fn round_trip_utc_months_quarters() {
    honest("utc", 300 * (12 + 4));
}

#[test]
fn round_trip_site_local_with_dst() {
    honest("site-local:refinery-month", 300 * (12 + 4));
    let wrong = seasons(&row("site-local:refinery-month"));
    let told = wrong.first().map_or("ten summer times", String::as_str);
    gate_line("round_trip", "honest", "seasons", wrong.is_empty(), told);
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn round_trip_rfs_compliance_years() {
    honest("rfs", 300);
}

/// The gate speaks for every calendar that ships. A new one needs its instants in expected.txt and a test above.
#[test]
fn every_shipped_calendar_is_judged() {
    let ids: Vec<String> = rows().iter().map(|row| row.id.to_string()).collect();
    assert_eq!(ids, ["utc", "site-local:refinery-month", "rfs"]);
}

/// The site's calendar with one boundary moved: where a period begins, where one ends, on the way back, or everywhere alike.
struct Moved {
    shipped: Calendars,
    boundary: i64,
    by: i64,
    starts: bool,
    ends: bool,
    back: bool,
}

impl Judged for Moved {
    fn ends(&self, id: &CalendarId, code: PeriodCode) -> Result<(i64, i64), ClockError> {
        let (start, end) = self.shipped.ends(id, code)?;
        let moved = |at: i64, here: bool| match here && at == self.boundary {
            true => at + self.by,
            false => at,
        };
        Ok((moved(start, self.starts), moved(end, self.ends)))
    }

    fn back(&self, id: &CalendarId, rule: PeriodRule, at: i64) -> Result<PeriodCode, ClockError> {
        let (old, new) = (self.boundary, self.boundary + self.by);
        // What lies between the old boundary and the new one changes sides.
        let asked = match self.back && (old.min(new)..old.max(new)).contains(&at) {
            true if new > old => old - 1,
            true => old,
            false => at,
        };
        self.shipped.back(id, rule, asked)
    }
}

fn moved(by: i64, [starts, ends, back]: [bool; 3]) -> Moved {
    Moved {
        shipped: shipped(),
        boundary: LEAP_MONTH_END,
        by,
        starts,
        ends,
        back,
    }
}

/// Liveness: one boundary that is off by one unit, at one place, breaks the round trip.
#[test]
fn planted_off_by_one_boundary() {
    let site = row("site-local:refinery-month");
    for (name, by, at) in [
        ("a month ends a nanosecond late", 1, [false, true, false]),
        ("a month ends a day early", -DAY, [false, true, false]),
        ("a month begins a nanosecond late", 1, [true, false, false]),
        (
            "both ends moved and not the way back",
            1,
            [true, true, false],
        ),
        ("only the way back moved", 1, [false, false, true]),
    ] {
        let found = judge(&moved(by, at), &site);
        let first = found.round_trip.first().cloned().unwrap_or_default();
        let caught = first.contains("M:2028-0");
        gate_line("round_trip", "planted", name, caught, &first);
        assert!(caught, "{name}: {:?}", found.round_trip);
    }
}

/// A shift on both ways alike passes every round trip, and only instants that come from elsewhere show it (X2 finding 137).
#[test]
fn independent_boundary_instants_catch_coherent_shift() {
    let site = row("site-local:refinery-month");
    let mut later = site.clone();
    later.epoch.0 += 1;
    let mut elsewhere = site.clone();
    elsewhere.offset_s += 3_600;
    let whole = |row: &CalendarRow| judge(&Calendars::new(vec![row.clone()]).unwrap(), row);
    for (name, found) in [
        (
            "one month end a nanosecond late on both ways",
            judge(&moved(1, [true; 3]), &site),
        ),
        ("every boundary a nanosecond early", whole(&later)),
        ("every boundary an hour early", whole(&elsewhere)),
    ] {
        assert_eq!(found.round_trip, Vec::<String>::new(), "{name}");
        let first = found.instants.first().cloned().unwrap_or_default();
        let caught = found.instants.len() > 1;
        gate_line("round_trip", "planted", name, caught, &first);
        assert!(caught, "{name}: {:?}", found.instants);
    }
    for (name, from, to) in [
        ("summer time begins a nanosecond late", 1, 0),
        ("summer time ends a nanosecond early", 0, -1),
    ] {
        let mut row = site.clone();
        row.transitions[4].from.0 += from;
        row.transitions[4].to.0 += to;
        let wrong = seasons(&row);
        let first = wrong.first().cloned().unwrap_or_default();
        gate_line("round_trip", "planted", name, wrong.len() == 1, &first);
        assert_eq!(wrong.len(), 1, "{name}: {wrong:?}");
    }
}

/// Instants from all over the span, and not only from the edges of the periods.
#[test]
fn an_instant_lies_in_its_period() {
    let (calendars, rows) = (shipped(), rows());
    let mut seed = 291_u64;
    for _ in 0..20_000 {
        // Steele, Lea and Flood's SplitMix64.
        seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut word = (seed ^ (seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        word = (word ^ (word >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        word ^= word >> 31;
        let gap = (word % (149 * 365 * DAY as u64)) as i64;
        let at = if word >> 63 == 1 { -gap } else { gap };
        for row in &rows {
            for rule in &row.periods {
                let code = calendars.back(&row.id, *rule, at).unwrap();
                let (start, end) = calendars.ends(&row.id, code).unwrap();
                assert!((start..end).contains(&at), "{} {code}: {at}", row.id);
            }
        }
    }
}

/// The refusal's fields, held to what the catalogue says and told to the script.
fn refused(arm: &str, refusal: &Refusal, code: u16, subcase: Option<&str>, exit: u8, by: &str) {
    println!(
        "BD291-REFUSAL {{\"arm\":{arm:?},\"code\":{},\"key\":{:?},\"subcase\":{:?},\"class\":\"{:?}\",\"exit\":{},\"raised_by\":{:?},\"fix\":{:?},\"input\":{:?}}}",
        refusal.code().value(),
        refusal.key(),
        refusal.subcase().unwrap_or(""),
        refusal.class(),
        refusal.exit().value(),
        refusal.raised_by(),
        refusal.fix().key(),
        refusal.what(),
    );
    let said = (
        refusal.code().value(),
        refusal.subcase(),
        refusal.exit().value(),
        refusal.raised_by(),
    );
    assert_eq!(said, (code, subcase, exit, by), "{refusal}");
}

#[test]
fn non_integral_clockdecl_refuses_109() {
    for (p, q) in [(1, 3), (3_333_333_333, 10_000_000_000)] {
        let why = ClockPeriod::rational_seconds(p, q).unwrap_err();
        let refusal = Refusal::try_from(&why).unwrap();
        let subcase = Some("non_integral_period");
        refused(
            "non_integral_clockdecl",
            &refusal,
            109,
            subcase,
            3,
            "forl-types",
        );
        assert_eq!(refusal.fix().key(), "declare_integral_period");
    }
    let eighth = ClockPeriod::rational_seconds(1, 8).unwrap();
    assert_eq!(eighth.lengths(), Some((125_000_000, 125_000_000)));
}

/// `SimTimeNs` reaches 292.27 years to either side. The months that hold its first and its last instant refuse, and their neighbours do not.
#[test]
fn overflow_refuses_109() {
    let mut row = row("utc");
    let day = |y: i16| CivilDate::new(y, 1, 1).unwrap();
    row.covers = (day(1700), day(2400));
    let calendars = Calendars::new(vec![row.clone()]).unwrap();
    let ends = |text: &str| calendars.ends(&row.id, PeriodCode::parse(text).unwrap());
    for text in ["M:1734-10", "M:2319-03"] {
        let (start, end) = ends(text).unwrap();
        assert_eq!(end - start, 31 * DAY, "{text}");
    }
    for text in ["M:1734-09", "M:2319-04", "M:2399-12"] {
        let Err(ClockError::Time(why)) = ends(text) else {
            panic!("{text} has two ends: {:?}", ends(text));
        };
        let refusal = Refusal::try_from(&why).unwrap();
        let subcase = Some("sim_time_overflow");
        refused("overflow", &refusal, 109, subcase, 3, "forl-types");
        assert_eq!(refusal.fix().key(), "narrow_domain");
    }
}

fn load(old: &str, new: &str) -> Refusal {
    // The change is in the site's own row, or in the month's clock, each of which has its text once.
    let at = CALENDARS
        .find("id = \"site-local:refinery-month\"")
        .unwrap();
    let (head, tail) = CALENDARS.split_at(at);
    assert!(tail.contains(old), "{old}");
    let text = format!("{head}{}", tail.replacen(old, new, 1));
    let error = schemas::Calendars::parse(text.as_bytes()).unwrap_err();
    error.refusal().unwrap().unwrap()
}

/// A day of 23 hours, a day by the wall's clock and a month of a fixed length: none of them loads.
#[test]
fn dst_dependent_row_refuses_902() {
    for (old, new, lint, row) in [
        (
            "day_s = 86400",
            "day_s = 82800",
            "calendars/dst-dependent-day",
            "site-local:refinery-month",
        ),
        (
            "\"fixed-offset\"",
            "\"wall-clock\"",
            "calendars/dst-dependent-day",
            "site-local:refinery-month",
        ),
        (
            "rule = \"site-local:refinery-month:M\"",
            "period_ns = 2628000000000000",
            "",
            "calendars.toml",
        ),
    ] {
        let refusal = load(old, new);
        let subcase = Some("registry_load_rejected");
        refused("dst_row", &refusal, 902, subcase, 5, "forl-registry");
        for part in ["calendars.toml", lint, row] {
            assert!(refusal.to_string().contains(part), "{refusal}");
        }
    }
}

#[test]
fn missing_row_refuses_506() {
    let calendars = shipped();
    for (id, text) in [
        ("site-local:another", "M:2027-01"),
        ("rfs", "M:2027-01"),
        ("utc", "M:2177-01"),
    ] {
        let id = CalendarId::parse(id).unwrap();
        let why = calendars
            .ends(&id, PeriodCode::parse(text).unwrap())
            .unwrap_err();
        let code = why.refusal_code().unwrap();
        let refusal = Refusal::new(code, None, "forl-clock", why.to_string()).unwrap();
        refused("missing_row", &refusal, 506, None, 5, "forl-clock");
    }
}
