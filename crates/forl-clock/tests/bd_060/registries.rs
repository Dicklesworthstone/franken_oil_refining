//! `registries/calendars.toml` and `registries/priority.toml` as they ship, from their bytes to a clock's next
//! boundary and to the order in which one instant's events happen.

use forl_clock::*;
use forl_registry::schemas::{self, CalendarsRows};
use forl_registry::{RegistryError, RegistrySchema};
use forl_types::{
    CalendarId, CalendarRow, CalendarRuleId, CivilDate, ClockRow, FixKind, PeriodCode, PeriodRule,
    PriorityOrderRow, Refusal,
};
use std::sync::mpsc;

const CALENDARS: &str = include_str!("../../../../registries/calendars.toml");
const PRIORITY: &str = include_str!("../../../../registries/priority.toml");
/// The site's second season, as the file has it.
const SECOND_SEASON: &str = "\n[[calendar.transition]]\nfrom = \"2028-03-12T08:00:00Z\"\n\
                             to = \"2028-11-05T07:00:00Z\"\noffset_s = -18000\n";
const SECOND: i64 = 1_000_000_000;
const HOUR: i64 = 3_600 * SECOND;
const DAY: i64 = 24 * HOUR;

fn rows() -> CalendarsRows {
    schemas::Calendars::parse(CALENDARS.as_bytes()).unwrap()
}

fn calendars() -> Calendars {
    Calendars::new(rows().calendars).unwrap()
}

fn order_row() -> PriorityOrderRow {
    schemas::Priority::parse(PRIORITY.as_bytes()).unwrap()
}

fn order() -> PriorityOrder {
    PriorityOrder::try_from(order_row()).unwrap()
}

fn site() -> CalendarId {
    CalendarId::parse("site-local:refinery-month").unwrap()
}

fn code(text: &str) -> PeriodCode {
    PeriodCode::parse(text).unwrap()
}

fn fixed(name: &str, period: i64) -> ClockDecl {
    ClockDecl::fixed(ClockName::parse(name).unwrap(), period, SimDurationNs(0)).unwrap()
}

/// The shipped text with one place in it changed.
fn planted(text: &str, old: &str, new: &str) -> String {
    assert!(text.contains(old), "{old}");
    text.replacen(old, new, 1)
}

/// One line for `scripts/e2e/bd_060_clock_order.sh`, which keeps it as evidence.
fn said(refusal: Refusal) -> Refusal {
    println!(
        "BD060-REFUSAL {{\"code\":{},\"key\":{:?},\"subcase\":{:?},\"class\":\"{:?}\",\"exit\":{},\"raised_by\":{:?},\
         \"fix\":{:?},\"input\":{:?}}}",
        refusal.code().value(),
        refusal.key(),
        refusal.subcase().unwrap_or(""),
        refusal.class(),
        refusal.exit().value(),
        refusal.raised_by(),
        refusal.fix().key(),
        refusal.what(),
    );
    refusal
}

/// The refusal that an error of the clock stands for. Time arithmetic refuses in forl-types' name.
fn refusal(error: &ClockError) -> Refusal {
    said(match error {
        ClockError::Time(time) => Refusal::try_from(time).unwrap(),
        _ => {
            let code = error.refusal_code().unwrap();
            Refusal::new(code, None, "forl-clock", error.to_string()).unwrap()
        }
    })
}

/// Three hundred years of every division, against a count that adds one day after the other.
#[test]
fn every_period_begins_where_the_one_before_it_ends() {
    let calendars = calendars();
    for row in rows().calendars {
        let id = &row.id;
        // The first covered midnight: 150 years before the epoch's own, which is six hours later in UTC.
        let leap_days = (1877..2027)
            .filter(|y| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0))
            .count() as i64;
        let into_the_day = if id.as_str() == "utc" { 6 * HOUR } else { 0 };
        let mut at = -(150 * 365 + leap_days) * DAY - into_the_day;
        let mut open: Vec<(PeriodCode, i64)> = Vec::new();
        let mut closed = 0;
        for y in 1877i16..2177 {
            let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
            let february = if leap { 29 } else { 28 };
            for (m, days) in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
                .into_iter()
                .enumerate()
            {
                for d in 1..=days {
                    let date = CivilDate::new(y, m as u8 + 1, d).unwrap();
                    for instant in [at, at + DAY - 1] {
                        assert_eq!(calendars.day_at(id, SimTimeNs(instant)), Ok(date));
                    }
                    if d == 1 {
                        for rule in &row.periods {
                            let begins = PeriodCode::containing(*rule, date);
                            if begins.first_day() != date {
                                continue;
                            }
                            let instant = SimTimeNs(at);
                            assert_eq!(calendars.period_at(id, *rule, instant), Ok(begins));
                            assert_eq!(calendars.period(id, begins).unwrap().0, instant);
                            let before = open.iter().position(|(code, _)| code.rule() == *rule);
                            if let Some((code, start)) = before.map(|n| open.swap_remove(n)) {
                                assert_eq!(code.next(), Some(begins));
                                let span = (SimTimeNs(start), instant);
                                assert_eq!(calendars.period(id, code), Ok(span));
                                closed += 1;
                            }
                            open.push((begins, at));
                        }
                    }
                    at += DAY;
                }
            }
        }
        // Of each division's periods in 300 years only the last one is still open.
        let expected: i32 = row
            .periods
            .iter()
            .map(|rule| match rule {
                PeriodRule::Day => unreachable!("no calendar lists its days"),
                PeriodRule::Month => 300 * 12 - 1,
                PeriodRule::Quarter => 300 * 4 - 1,
                PeriodRule::ComplianceYear => 300 - 1,
            })
            .sum();
        assert_eq!(closed, expected, "{id}");
    }
}

#[test]
fn a_month_ends_when_the_calendar_says() {
    let calendars = calendars();
    let month = rows().clocks.swap_remove(4).decl;
    assert_eq!(month.name().as_str(), "month");
    let leap_year = calendars.period(&site(), code("RFS-CY:2028"));
    assert!(matches!(
        leap_year,
        Err(ClockError::CalendarRowMissing { .. })
    ));
    let from = calendars.period(&site(), code("M:2028-01")).unwrap().0;
    let through = calendars.period(&site(), code("M:2028-12")).unwrap().1;
    let schedule = calendars.schedule(month, from, through).unwrap();
    assert!(schedule.at(from).unwrap());
    let mut now = from;
    let mut lengths = Vec::new();
    while now < through {
        let next = schedule.next_after(now).unwrap();
        lengths.push((next.0 - now.0) / DAY);
        assert!(!schedule.at(SimTimeNs(next.0 - 1)).unwrap());
        now = next;
    }
    assert_eq!(
        lengths,
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31],
        "the days of a leap year's months"
    );
    // A window that begins inside a month still knows when that month ends, and one that ends inside one covers it.
    let inside = SimTimeNs(from.0 + 40 * DAY);
    let part = calendars
        .schedule(rows().clocks.swap_remove(4).decl, inside, inside)
        .unwrap();
    assert_eq!(part.next_after(inside), Ok(SimTimeNs(from.0 + 60 * DAY)));
}

/// No row, no month: neither a division that a calendar lacks nor a year past its last day is made up.
#[test]
fn calendar_row_missing_refuses_506() {
    let calendars = calendars();
    let id = |text: &str| CalendarId::parse(text).unwrap();
    let past = SimTimeNs(151 * 366 * DAY);
    let clock = |rule: &str| {
        ClockDecl::new(
            ClockName::parse("month").unwrap(),
            ClockPeriod::Civil(CalendarRuleId::parse(rule).unwrap()),
            SimDurationNs(0),
        )
        .unwrap()
    };
    let zero = SimTimeNs(0);
    for error in [
        calendars.period(&site(), code("M:2177-01")).unwrap_err(),
        calendars.period(&site(), code("M:1876-12")).unwrap_err(),
        calendars
            .period(&id("utc"), code("RFS-CY:2027"))
            .unwrap_err(),
        calendars.period(&id("rfs"), code("M:2027-01")).unwrap_err(),
        calendars
            .period(&id("site-local:another"), code("M:2027-01"))
            .unwrap_err(),
        calendars
            .period_at(&site(), PeriodRule::Month, past)
            .unwrap_err(),
        calendars.day_at(&site(), past).unwrap_err(),
        calendars.wall_at(&site(), past).unwrap_err(),
        calendars
            .schedule(clock("site-local:refinery-month:M"), zero, past)
            .unwrap_err(),
        calendars
            .schedule(clock("site-month"), zero, zero)
            .unwrap_err(),
    ] {
        assert_eq!(error.refusal_code(), Some(506), "{error}");
        let refusal = refusal(&error);
        assert_eq!(refusal.key(), "input_missing_or_unreadable");
        assert_eq!(refusal.exit().value(), 5);
        assert_eq!(refusal.fix(), &FixKind::SupplyInput { field: "input" });
    }
    let row = rows().calendars.remove(0);
    assert!(matches!(
        Calendars::new(vec![row.clone(), row]),
        Err(ClockError::DuplicateCalendar(_))
    ));
}

fn overflow(error: &ClockError) {
    let refusal = refusal(error);
    assert_eq!(refusal.code().value(), 109);
    assert_eq!(refusal.subcase(), Some("sim_time_overflow"));
    assert_eq!(refusal.exit().value(), 3);
    assert_eq!(refusal.raised_by(), "forl-types");
    assert_eq!(refusal.fix(), &FixKind::NarrowDomain);
}

/// A boundary that lies off the simulated clock refuses as an overflow and never wraps.
#[test]
fn overflow_refuses_109() {
    let hourly = ClockSet::new(vec![ClockSchedule::fixed(fixed("ops", HOUR)).unwrap()]).unwrap();
    overflow(&hourly.next_after(SimTimeNs(i64::MAX)).unwrap_err());
    let mut row = rows().calendars.remove(0);
    row.covers.1 = CivilDate::new(9999, 1, 1).unwrap();
    let calendars = Calendars::new(vec![row.clone()]).unwrap();
    for (text, fits) in [
        ("M:2318-01", true),
        ("M:2320-01", false),
        ("M:9998-01", false),
    ] {
        let outcome = calendars.period(&row.id, code(text));
        if fits {
            assert!(outcome.is_ok(), "{text}");
        } else {
            let error = outcome.unwrap_err();
            assert_eq!(error, ClockError::Time(TimeRefusal::SimTimeOverflow));
            overflow(&error);
        }
    }
}

/// In autumn the clocks on the wall show one hour twice. The calendar's day does not notice.
#[test]
fn daylight_saving_labels_an_instant_and_moves_no_boundary() {
    let calendars = calendars();
    let day = |text: &str| text.parse::<CivilDate>().unwrap();
    let midnight = |text: &str| {
        let date = day(text);
        let month = PeriodCode::containing(PeriodRule::Month, date);
        let start = calendars.period(&site(), month).unwrap().0;
        start.0 + i64::from(date.day() - 1) * DAY
    };
    let wall = |at: i64| calendars.wall_at(&site(), SimTimeNs(at)).unwrap();

    let autumn = midnight("2027-11-07");
    assert_eq!(wall(autumn + HOUR / 2), (day("2027-11-07"), 5_400));
    assert_eq!(wall(autumn + 3 * HOUR / 2), (day("2027-11-07"), 5_400));
    assert_eq!(wall(autumn + HOUR - 1), (day("2027-11-07"), 7_199));
    assert_eq!(wall(autumn + HOUR), (day("2027-11-07"), 3_600));

    let spring = midnight("2027-03-14");
    assert_eq!(wall(spring + 2 * HOUR - 1), (day("2027-03-14"), 7_199));
    assert_eq!(wall(spring + 2 * HOUR), (day("2027-03-14"), 10_800));

    // Half an hour before the site's midnight in July the wall has the next date already; the calendar has not.
    let july = midnight("2027-07-10") - HOUR / 2;
    assert_eq!(wall(july), (day("2027-07-10"), 1_800));
    assert_eq!(
        calendars.day_at(&site(), SimTimeNs(july)),
        Ok(day("2027-07-09"))
    );
    for text in ["2027-03-14", "2027-11-07"] {
        let start = SimTimeNs(midnight(text));
        let end = SimTimeNs(start.0 + DAY);
        assert_eq!(calendars.day_at(&site(), start), Ok(day(text)));
        assert_eq!(
            calendars.day_at(&site(), SimTimeNs(end.0 - 1)),
            Ok(day(text))
        );
        assert_ne!(calendars.day_at(&site(), end), Ok(day(text)));
    }
    let utc = CalendarId::parse("utc").unwrap();
    assert_eq!(
        calendars.wall_at(&utc, SimTimeNs(0)),
        Ok((day("2027-01-01"), 6 * 3_600))
    );
}

/// 15 U.S.C. 260a(a): from the second Sunday of March to the first of November, each at two o'clock on the wall. Every
/// shipped season is worked out again here, and the wall is read on both sides of both its ends.
#[test]
fn every_shipped_season_is_the_laws() {
    let (calendars, row) = (calendars(), rows().calendars.remove(1));
    // 1970-01-04 was a Sunday, and it is day 3.
    let sunday = |y: i16, m: u8, nth: i64| {
        let first = CivilDate::new(y, m, 1).unwrap().day_number();
        first + (3 - first).rem_euclid(7) + 7 * (nth - 1)
    };
    assert_eq!(row.season_years(), Some(2027..=2036));
    assert_eq!(row.transitions.len(), 10);
    for (season, y) in row.transitions.iter().zip(2027i16..) {
        // Two o'clock is 08:00 UTC by standard time and 07:00 UTC by summer time.
        let from = sunday(y, 3, 2) * DAY + 8 * HOUR;
        let to = sunday(y, 11, 1) * DAY + 7 * HOUR;
        assert_eq!(
            (season.from.0, season.to.0, season.offset_s),
            (from, to, -18_000),
            "{y}"
        );
        let seconds = |utc: i64| {
            let at = SimTimeNs(utc - row.epoch.0);
            calendars.wall_at(&row.id, at).unwrap().1
        };
        assert_eq!(
            [from - 1, from, to - 1, to].map(seconds),
            [7_199, 10_800, 7_199, 3_600],
            "{y}"
        );
    }
}

/// Outside the years of the seasons nobody has said what the wall shows, and the calendar's day still stands.
#[test]
fn a_year_without_seasons_has_no_wall_time() {
    let calendars = calendars();
    let new_year = |y: i16| {
        let month = PeriodCode::parse(&format!("M:{y}-01")).unwrap();
        calendars.period(&site(), month).unwrap().0.0
    };
    for (at, year) in [(new_year(2027) - 1, 2026), (new_year(2037), 2037)] {
        assert_eq!(
            calendars.day_at(&site(), SimTimeNs(at)).unwrap().year(),
            year
        );
        let error = calendars.wall_at(&site(), SimTimeNs(at)).unwrap_err();
        assert_eq!(refusal(&error).code().value(), 506);
        assert!(error.to_string().contains(&year.to_string()), "{error}");
    }
    for at in [new_year(2027), new_year(2037) - 1] {
        assert!(calendars.wall_at(&site(), SimTimeNs(at)).is_ok());
    }
    // Clocks that never change show the same in every year.
    let utc = CalendarId::parse("utc").unwrap();
    assert!(calendars.wall_at(&utc, SimTimeNs(new_year(2037))).is_ok());
}

/// What the loader refuses, by its lint id and row, each planted in the shipped file.
#[test]
fn a_planted_row_refuses_902_registry_load_rejected() {
    let calendars = |old: &str, new: &str| {
        schemas::Calendars::parse(planted(CALENDARS, old, new).as_bytes()).unwrap_err()
    };
    let priority = |old: &str, new: &str| {
        schemas::Priority::parse(planted(PRIORITY, old, new).as_bytes()).unwrap_err()
    };
    let in_row = |id: &str, old: &str, new: &str| {
        let head = CALENDARS.find(&format!("id = \"{id}\"")).unwrap();
        let text = format!(
            "{}{}",
            &CALENDARS[..head],
            planted(&CALENDARS[head..], old, new)
        );
        schemas::Calendars::parse(text.as_bytes()).unwrap_err()
    };
    let site = "site-local:refinery-month";
    let month = "rule = \"site-local:refinery-month:M\"";
    let cases: Vec<(RegistryError, &str, &str)> = vec![
        (
            in_row(site, "day_s = 86400", "day_s = 82800"),
            "calendars/dst-dependent-day",
            site,
        ),
        (
            in_row(site, "\"fixed-offset\"", "\"wall-clock\""),
            "calendars/dst-dependent-day",
            site,
        ),
        (
            in_row("rfs", "\"rfs\"", "\"utc\""),
            "calendars/periods",
            "utc",
        ),
        (
            in_row("rfs", "\"RFS-CY\"", "\"M\""),
            "calendars/periods",
            "rfs",
        ),
        (
            in_row(site, "[\"M\", \"Q\"]", "[\"M\", \"M\"]"),
            "calendars/periods",
            site,
        ),
        (
            in_row(site, "[\"M\", \"Q\"]", "[]"),
            "calendars/periods",
            site,
        ),
        (
            in_row("utc", "\"utc\"", &format!("\"{site}\"")),
            "calendars/duplicate-id",
            site,
        ),
        (
            in_row(site, "\"2177-01-01\"", "\"2027-01-01\""),
            "calendars/covers",
            site,
        ),
        (
            in_row(site, "\"1877-01-01\"", "\"1700-01-01\""),
            "calendars/covers",
            site,
        ),
        (
            in_row(site, "\"2027-11-07T07:00:00Z\"", "\"2027-03-01T07:00:00Z\""),
            "calendars/transition",
            site,
        ),
        (
            in_row(site, "\"2027-11-07T07:00:00Z\"", "\"2028-11-07T07:00:00Z\""),
            "calendars/transition",
            site,
        ),
        (
            in_row(site, "offset_s = -18000", "offset_s = -21600"),
            "calendars/transition",
            site,
        ),
        (
            in_row(site, "offset_s = -18000", "offset_s = -14399"),
            "calendars/transition",
            site,
        ),
        (
            in_row(site, SECOND_SEASON, ""),
            "calendars/transition",
            site,
        ),
        (
            in_row("utc", "offset_s = 0", "offset_s = 3600"),
            "calendars/utc",
            "utc",
        ),
        (
            in_row(
                "utc",
                "end_day = \"2177-01-01\"\n",
                &format!(
                    "end_day = \"2177-01-01\"\n{}",
                    SECOND_SEASON.replace("-18000", "3600")
                ),
            ),
            "calendars/utc",
            "utc",
        ),
        (
            calendars(month, "period_ns = 2592000000000000"),
            "calendars/month-is-civil",
            "Month",
        ),
        (
            calendars("period_ns = 86400000000000", "rule = \"utc:M\""),
            "calendars/month-is-civil",
            "Day",
        ),
        (
            calendars(month, "rule = \"site-local:elsewhere:M\""),
            "calendars/unknown-rule",
            "Month",
        ),
        (
            calendars(month, "rule = \"rfs:M\""),
            "calendars/unknown-rule",
            "Month",
        ),
        (
            calendars("role = \"Shift\"", "role = \"Day\""),
            "calendars/clock-roles",
            "Shift",
        ),
        (
            calendars("name = \"shift\"", "name = \"day\""),
            "calendars/clock-roles",
            "-",
        ),
        (
            calendars("period_ns = 3600000000000", "period_ns = 28800000000000"),
            "calendars/hierarchy",
            "Day",
        ),
        (
            calendars("period_ns = 60000000000", "period_ns = 60000000001"),
            "calendars/control-period",
            "Control",
        ),
        (
            calendars("period_ns = 60000000000", "period_ns = 999999999"),
            "calendars/control-period",
            "Control",
        ),
        (
            calendars("period_ns = 60000000000", "period_ns = 0"),
            "registry/bad-value",
            "Control",
        ),
        (
            calendars("\"2027-01-01T06:00:00Z\"", "\"2027-01-01T06:00:60Z\""),
            "registry/bad-value",
            "-",
        ),
        (
            priority("name = \"Expire\"", "name = \"Close\""),
            "priority/class-order",
            "Close",
        ),
        (
            priority(
                "\"Hse\",\n    \"Reliability\"",
                "\"Reliability\",\n    \"Hse\"",
            ),
            "priority/role-order",
            "-",
        ),
        (
            priority("\"Logistics\"", "\"Planner\""),
            "priority/role-order",
            "-",
        ),
        (
            priority("\"Logistics\"", "\"Logistics \""),
            "priority/role-order",
            "-",
        ),
        (
            priority("\"Logistics\"", "\"\""),
            "priority/role-order",
            "-",
        ),
    ];
    for (error, lint, row) in cases {
        assert_eq!(
            (error.lint_id(), error.row.as_str()),
            (lint, row),
            "{error}"
        );
        let refusal = said(error.refusal().unwrap().unwrap());
        assert_eq!(refusal.code().value(), 902);
        assert_eq!(refusal.subcase(), Some("registry_load_rejected"));
        assert_eq!(refusal.exit().value(), 5);
        assert_eq!(refusal.raised_by(), "forl-registry");
        let text = refusal.to_string();
        let file = format!("{}.toml", error.registry);
        for part in [file.as_str(), lint, row] {
            assert!(text.contains(part), "{text} does not name {part}");
        }
    }
    // Four times is far enough, and the ten seasons with both instants in UTC load.
    let nearest = planted(
        CALENDARS,
        "period_ns = 3600000000000",
        "period_ns = 21600000000000",
    );
    assert!(schemas::Calendars::parse(nearest.as_bytes()).is_ok());
    let fastest = planted(
        CALENDARS,
        "period_ns = 60000000000",
        "period_ns = 1000000000",
    );
    assert!(schemas::Calendars::parse(fastest.as_bytes()).is_ok());
    assert_eq!(rows().calendars[1].transitions.len(), 10);
}

#[test]
fn the_shipped_clocks_have_their_roles_and_their_first_boundary() {
    let physics = fixed("physics", 60 * SECOND);
    let bindings: Vec<ClockBinding> = rows()
        .clocks
        .into_iter()
        .map(|row| ClockBinding::new(row, &physics).unwrap())
        .collect();
    assert_eq!(
        bindings.iter().map(ClockBinding::role).collect::<Vec<_>>(),
        ClockRole::ALL
    );
    let year = calendars()
        .period(&CalendarId::parse("rfs").unwrap(), code("RFS-CY:2027"))
        .unwrap();
    assert_eq!(year, (SimTimeNs(0), SimTimeNs(365 * DAY)));
    let clocks = ClockSet::bound(&bindings, &calendars(), year.0, year.1).unwrap();
    let names = |at: i64| -> Vec<String> {
        let due = clocks.at(SimTimeNs(at)).unwrap();
        due.iter().map(|name| name.as_str().to_owned()).collect()
    };
    let every = ["capital", "control", "day", "month", "ops", "shift"];
    assert_eq!(names(0), every);
    assert_eq!(names(365 * DAY), every);
    assert_eq!(names(31 * DAY), ["control", "day", "month", "ops", "shift"]);
    assert_eq!(names(30 * DAY), ["control", "day", "ops", "shift"]);
    assert_eq!(names(8 * HOUR), ["control", "ops", "shift"]);
    let next = clocks.next_after(SimTimeNs(31 * DAY - 1)).unwrap().unwrap();
    assert_eq!((next.at, next.clocks.len()), (SimTimeNs(31 * DAY), 5));
}

#[test]
fn clock_finer_than_physics_109() {
    let row = |period: i64| ClockRow {
        role: ClockRole::Control,
        decl: fixed("control", period),
    };
    let physics = fixed("physics", 60 * SECOND);
    let error = ClockBinding::new(row(30 * SECOND), &physics).unwrap_err();
    assert_eq!(error.refusal_code(), Some(109));
    let refusal = refusal(&error);
    assert_eq!(refusal.key(), "clock_finer_than_physics");
    assert_eq!(refusal.subcase(), None);
    assert_eq!(refusal.exit().value(), 3);
    assert_eq!(
        refusal.fix(),
        &FixKind::None {
            why: "declare a finer physics clock"
        }
    );
    let bound = ClockBinding::new(row(60 * SECOND), &physics).unwrap();
    assert_eq!(bound.clock().period(), physics.period());

    // February is shorter than a step of thirty days. The same calendar's months fit each other.
    let month = rows().clocks.swap_remove(4);
    let steps = |days: i64| fixed("physics", days * DAY);
    assert!(ClockBinding::new(month.clone(), &steps(28)).is_ok());
    assert!(matches!(
        ClockBinding::new(month.clone(), &steps(30)),
        Err(ClockError::FinerThanPhysics { .. })
    ));
    let same = month.decl.clone();
    assert!(ClockBinding::new(month, &same).is_ok());
}

#[test]
fn non_integral_fixed_period_refuses_109() {
    // A third of a second, as a fraction and as the tenths of nanoseconds that it would take.
    for (p, q) in [(1, 3), (3_333_333_333, 10_000_000_000)] {
        let refusal =
            said(Refusal::try_from(&ClockPeriod::rational_seconds(p, q).unwrap_err()).unwrap());
        assert_eq!(refusal.code().value(), 109);
        assert_eq!(refusal.subcase(), Some("non_integral_period"));
        assert_eq!(refusal.exit().value(), 3);
        assert_eq!(refusal.raised_by(), "forl-types");
        assert_eq!(refusal.fix(), &FixKind::DeclareIntegralPeriod);
    }
    for (p, q, ns) in [
        (1, 8, 125_000_000),
        (3_600, 1, 3_600_000_000_000),
        (28_800, 1, 28_800_000_000_000),
        (57_600, 1, 57_600_000_000_000),
    ] {
        let period = ClockPeriod::rational_seconds(p, q).unwrap();
        assert_eq!(period.lengths(), Some((ns, ns)));
    }
}

/// Two moves of one seat with one number: the queue takes neither first.
#[test]
fn undeclared_tie_refuses_944() {
    let mut queue = EventQueue::new(SimTimeNs(0), order());
    let mut push = |n: u8| {
        queue.push(ScheduledEvent::new(
            EventKey {
                t: SIX,
                class: PriorityClass::ApplyMove,
                id: StableId::logical("move", &[&[n]]),
            },
            WithinClass::ApplyMove {
                role: "Planner".into(),
                seat: SeatId::parse("seat-1").unwrap(),
                move_index: 0,
            },
            Digest32::of("test.move", &[n]),
            n,
        ))
    };
    push(1).unwrap();
    let error = push(2).unwrap_err();
    let code = error.refusal_code().unwrap();
    let refusal = said(Refusal::new(code, None, "forl-clock", error.to_string()).unwrap());
    assert_eq!(refusal.key(), "event_order_ambiguous");
    assert_eq!((refusal.code().value(), refusal.exit().value()), (944, 3));
    assert_eq!(refusal.fix(), &FixKind::DeclarePrecedence);
}

/// The registry's order is §25.4's, and its digest the one that a run of that order binds.
#[test]
fn the_shipped_order_is_the_plans() {
    let row = order_row();
    assert_eq!(row.classes, PriorityClass::ALL);
    assert_eq!(row.roles[..2], ["Hse", "Reliability"]);
    let order = order();
    assert_eq!(
        order.digest(),
        PriorityOrder::canonical(row.roles.clone())
            .unwrap()
            .digest()
    );
    for (rank, role) in row.roles.iter().enumerate() {
        assert_eq!(order.role_rank(role), Ok(rank as u32));
    }
    let mut twice = row;
    twice.classes[1] = PriorityClass::Close;
    assert_eq!(
        PriorityOrder::try_from(twice),
        Err(PriorityError::DuplicateClass(PriorityClass::Close))
    );
}

/// One thing that happens at 06:00 of the twelfth day (§25.4, premise 7).
#[derive(Clone, Debug, PartialEq)]
enum Happening {
    /// "Hold the blend ratio unless RON is below 91.5."
    ExpiresOrder7,
    ReleasesRon {
        tenths: u32,
    },
    RunsStandingOrders,
    Wakes(&'static str),
    Moves(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ron {
    Known { tenths: u32 },
    Pending { expected_at: SimTimeNs },
    Unknown,
}

#[derive(Debug, PartialEq)]
struct Morning {
    log: Vec<String>,
    /// What the planner saw of the sample, and whether order 7 still stood.
    planner: Option<(Ron, bool)>,
    order_7_fired: bool,
}

const SIX: SimTimeNs = SimTimeNs(12 * DAY + 6 * HOUR);

/// Plays 06:00 to its end. The result comes out at `release`, and the laboratory has said when if `published`.
fn morning(order: PriorityOrder, release: SimTimeNs, published: bool) -> Morning {
    let happens = |at: SimTimeNs, class, what: Happening| {
        let within = match what {
            Happening::Wakes(role) => WithinClass::Wake {
                role: role.into(),
                seat: SeatId::parse("seat-1").unwrap(),
            },
            Happening::Moves(role) => WithinClass::ApplyMove {
                role: role.into(),
                seat: SeatId::parse("seat-1").unwrap(),
                move_index: 0,
            },
            _ => WithinClass::Stable,
        };
        let text = format!("{what:?}");
        ScheduledEvent::new(
            EventKey {
                t: at,
                class,
                id: StableId::logical("morning", &[text.as_bytes()]),
            },
            within,
            Digest32::of("test.morning", text.as_bytes()),
            what,
        )
    };
    let priority = order.digest();
    let mut queue = EventQueue::new(SimTimeNs(12 * DAY), order);
    for event in [
        happens(SIX, PriorityClass::Wake, Happening::Wakes("Planner")),
        happens(SIX, PriorityClass::Wake, Happening::Wakes("Hse")),
        happens(
            release,
            PriorityClass::Release,
            Happening::ReleasesRon { tenths: 913 },
        ),
        happens(SIX, PriorityClass::Execute, Happening::RunsStandingOrders),
        happens(SIX, PriorityClass::Expire, Happening::ExpiresOrder7),
    ] {
        queue.push(event).unwrap();
    }
    let mut ron = if published {
        Ron::Pending {
            expected_at: release,
        }
    } else {
        Ron::Unknown
    };
    let mut stands = true;
    let mut morning = Morning {
        log: Vec::new(),
        planner: None,
        order_7_fired: false,
    };
    while queue.next_time() == Some(SIX) {
        let head = queue.peek().unwrap();
        let (key, digest) = (head.key(), head.payload_digest());
        let event = queue.acknowledge(key, digest).unwrap();
        let what = event.payload().clone();
        match what {
            Happening::ExpiresOrder7 => stands = false,
            Happening::ReleasesRon { tenths } => ron = Ron::Known { tenths },
            Happening::RunsStandingOrders => {
                morning.order_7_fired =
                    stands && matches!(ron, Ron::Known { tenths } if tenths < 915);
            }
            Happening::Wakes(role) => {
                if role == "Planner" {
                    morning.planner = Some((ron, stands));
                }
                let answer = happens(SIX, PriorityClass::ApplyMove, Happening::Moves(role));
                queue.push(answer).unwrap();
            }
            Happening::Moves(_) => {}
        }
        morning.log.push(format!("{} {what:?}", key.class.tag()));
    }
    ordered(
        "premise7",
        release.0 - SIX.0,
        priority,
        morning.log.join("\n").as_bytes(),
        &morning.log,
    );
    morning
}

/// The digest of an order that events happened in and, where they are few, the events, each with its class in front.
/// For the evidence of both build hosts.
fn ordered(what: &str, case: i64, priority: Digest32, sequence: &[u8], log: &[String]) {
    let digest = Digest32::of("test.sequence", sequence);
    println!(
        "BD060-ORDER {{\"what\":\"{what}\",\"case\":{case},\"sequence\":\"{digest}\",\"priority\":\"{priority}\",\"log\":{log:?}}}"
    );
}

#[test]
fn premise7_trace() {
    let seen = morning(order(), SIX, true);
    assert_eq!(
        seen.log,
        [
            "1 ExpiresOrder7",
            "5 ReleasesRon { tenths: 913 }",
            "7 RunsStandingOrders",
            "8 Wakes(\"Hse\")",
            "8 Wakes(\"Planner\")",
            "9 Moves(\"Hse\")",
            "9 Moves(\"Planner\")",
        ]
    );
    assert_eq!(seen.planner, Some((Ron::Known { tenths: 913 }, false)));
    assert!(!seen.order_7_fired, "the order had expired at 06:00");

    // The order of the classes is what decides it: with expiry after execution the same morning runs the order.
    let mut row = order_row();
    row.classes = vec![
        PriorityClass::Close,
        PriorityClass::Exogenous,
        PriorityClass::Commit,
        PriorityClass::Collect,
        PriorityClass::Release,
        PriorityClass::Authority,
        PriorityClass::Execute,
        PriorityClass::Expire,
        PriorityClass::Wake,
        PriorityClass::ApplyMove,
    ];
    let other = PriorityOrder::try_from(row).unwrap();
    assert_ne!(other.digest(), order().digest());
    assert!(morning(other, SIX, true).order_7_fired);
}

#[test]
fn premise7_twin_plus_1ns() {
    let later = SimTimeNs(SIX.0 + 1);
    for published in [true, false] {
        let seen = morning(order(), later, published);
        assert!(!seen.log.iter().any(|line| line.contains("913")));
        let expected = if published {
            Ron::Pending { expected_at: later }
        } else {
            Ron::Unknown
        };
        assert_eq!(seen.planner, Some((expected, false)));
        assert!(!seen.order_7_fired);
    }
}

/// Batches of events from 1, 2, 4 and 8 threads arrive in whatever order the threads finish. The queue's does not move.
#[test]
fn insertion_order_invariance() {
    let roles = order_row().roles;
    let events: Vec<ScheduledEvent<u64>> = (0..960u64)
        .map(|n| {
            // Forty instants of twenty-four events, spread by a multiplier that shares no factor with them.
            let mixed = n * 577 % 960;
            let class = PriorityClass::ALL[(mixed % 10) as usize];
            let role = roles[(mixed / 10 % 10) as usize].clone();
            let seat = SeatId::parse(&format!("seat-{}", mixed / 100)).unwrap();
            let within = match class {
                PriorityClass::Wake => WithinClass::Wake { role, seat },
                PriorityClass::ApplyMove => WithinClass::ApplyMove {
                    role,
                    seat,
                    move_index: n as u32,
                },
                _ => WithinClass::Stable,
            };
            ScheduledEvent::new(
                EventKey {
                    t: SimTimeNs((mixed / 24) as i64),
                    class,
                    id: StableId::logical("batch", &[&n.to_le_bytes()]),
                },
                within,
                Digest32::of("test.batch", &n.to_le_bytes()),
                n,
            )
        })
        .collect();
    let drained = |arrived: Vec<ScheduledEvent<u64>>| {
        let mut queue = EventQueue::new(SimTimeNs(0), order());
        for event in arrived {
            queue.push(event).unwrap();
        }
        let before = queue.digest();
        let mut out = Vec::new();
        while !queue.is_empty() {
            let head = queue.peek().unwrap();
            let (key, digest) = (head.key(), head.payload_digest());
            out.push(*queue.acknowledge(key, digest).unwrap().payload());
        }
        (before, out, queue.digest())
    };
    let reference = drained(events.clone());
    assert_eq!(reference.1.len(), 960);
    assert_ne!(reference.1, (0..960).collect::<Vec<_>>());
    // The same on every host: this is the digest that the first host found.
    let sequence: Vec<u8> = reference.1.iter().flat_map(|n| n.to_le_bytes()).collect();
    assert_eq!(
        Digest32::of("test.sequence", &sequence).to_string(),
        "6868323c5722bd0e40d765d26ea7a1d61bbf114fb290ffebabda5c048cdb6620"
    );
    for workers in [1usize, 2, 4, 8] {
        for _ in 0..4 {
            let (send, receive) = mpsc::channel();
            std::thread::scope(|scope| {
                for worker in 0..workers {
                    let (send, events) = (send.clone(), &events);
                    scope.spawn(move || {
                        for event in events.iter().skip(worker).step_by(workers) {
                            send.send(event.clone()).unwrap();
                        }
                    });
                }
            });
            drop(send);
            let arrived: Vec<_> = receive.iter().collect();
            let seen = drained(arrived);
            assert_eq!(seen, reference, "{workers} workers");
            let sequence: Vec<u8> = seen.1.iter().flat_map(|n| n.to_le_bytes()).collect();
            ordered("workers", workers as i64, order().digest(), &sequence, &[]);
        }
    }
    let mut backwards = events;
    backwards.reverse();
    assert_eq!(drained(backwards), reference);
}

/// The way from a period code to an instant is in integers, in all three crates that it passes through, and none of
/// them asks the host what time it is.
#[test]
fn no_float_in_calendar_path() {
    for (name, text) in [
        ("civil.rs", include_str!("../../../forl-types/src/civil.rs")),
        ("calendars.rs", include_str!("../../src/calendars.rs")),
        ("schedule.rs", include_str!("../../src/schedule.rs")),
        (
            "clock.rs",
            include_str!("../../../forl-registry/src/schemas/clock.rs"),
        ),
    ] {
        for word in ["f64", "f32", "std::time", "SystemTime", "Instant::now"] {
            assert!(!text.contains(word), "{name} has {word}");
        }
    }
}

/// §60.3: forl-types and forl-runtime, and nothing else. Only these tests read a registry.
#[test]
fn clock_deps_types_runtime_only() {
    let manifest = include_str!("../../Cargo.toml");
    let section = |head: &str| -> Vec<&str> {
        manifest
            .split_once(&format!("\n[{head}]\n"))
            .map(|(_, rest)| rest.split("\n[").next().unwrap())
            .unwrap_or_default()
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.split(['.', ' ', '=']).next().unwrap())
            .collect()
    };
    let allowed = ["forl-types", "forl-runtime"];
    let named = section("dependencies");
    assert!(
        !named.is_empty() && named.iter().all(|name| allowed.contains(name)),
        "{named:?}"
    );
    assert_eq!(section("dev-dependencies"), ["forl-registry"]);
    assert!(!manifest.contains("build-dependencies") && !manifest.contains("target."));
}

/// Every row that ships goes through its canonical bytes and comes back.
#[test]
fn shipped_rows_survive_their_canonical_bytes() {
    let rows = rows();
    for row in &rows.calendars {
        assert_eq!(CalendarRow::decode(&row.encode()).as_ref(), Ok(row));
    }
    for row in &rows.clocks {
        assert_eq!(ClockRow::decode(&row.encode()).as_ref(), Ok(row));
    }
    let order = order_row();
    assert_eq!(PriorityOrderRow::decode(&order.encode()), Ok(order));
    let mut fewer = rows.calendars.clone();
    let whole = Calendars::new(rows.calendars).unwrap().digest();
    fewer[1].transitions.pop();
    assert_ne!(Calendars::new(fewer).unwrap().digest(), whole);
}
