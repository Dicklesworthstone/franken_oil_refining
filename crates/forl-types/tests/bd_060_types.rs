//! BD-060: civil dates, period codes, event keys and the rows of the calendar, clock and priority registries.
//! The golden bytes were computed by an encoder outside this crate, so both build hosts have to agree with it.

use forl_types::{
    CalendarId, CalendarRow, CalendarRuleId, CivilDate, ClockDecl, ClockName, ClockPeriod,
    ClockRole, ClockRow, DecodeErrorKind, Digest32, EventKey, IdError, PeriodCode, PeriodRule,
    PriorityClass, PriorityOrderRow, SimDurationNs, SimTimeNs, StableId, TzTransition, UtcInstant,
};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn strict<T: std::fmt::Debug>(outcome: Result<T, IdError>, kind: &str, text: &str) {
    let error = outcome.expect_err(text);
    assert_eq!(
        (error.code, error.subcase, error.exit_code),
        (511, "strict_string_parse", 5),
        "{text}"
    );
    assert_eq!((error.kind, error.input.as_str()), (kind, text));
    assert_eq!(error.raised_by(), "forl-types");
}

#[test]
fn a_civil_date_is_checked_and_has_one_spelling() {
    let leap: CivilDate = "2028-02-29".parse().unwrap();
    assert_eq!((leap.year(), leap.month(), leap.day()), (2028, 2, 29));
    assert_eq!(leap.to_string(), "2028-02-29");
    assert_eq!(CivilDate::new(2028, 2, 29), Ok(leap));
    assert!(CivilDate::new(2000, 2, 29).is_ok());
    for (y, m, d) in [
        (2027, 2, 29),
        (1900, 2, 29),
        (2027, 4, 31),
        (2027, 0, 1),
        (2027, 13, 1),
        (2027, 1, 0),
        (0, 1, 1),
        (-1, 1, 1),
        (10_000, 1, 1),
    ] {
        assert_eq!(CivilDate::new(y, m, d).unwrap_err().code, 511);
    }
    for text in [
        "",
        "2027-02-29",
        "2027-2-28",
        "2027-02-8",
        "27-02-28",
        "2027/02/28",
        "2027-02-28 ",
        " 2027-02-28",
        "2027-02-28T00:00:00Z",
        "+027-02-28",
        "2027-+2-28",
        "2027-02-+8",
        "-027-02-28",
        "2027-02",
        "٢٠٢٧-02-28",
    ] {
        strict(text.parse::<CivilDate>(), "CivilDate", text);
    }
}

/// Every day of ten thousand years, against a count that knows only how long a month is.
#[test]
fn day_numbers_agree_with_a_count_day_by_day() {
    let (mut y, mut m, mut d) = (1i16, 1u8, 1u8);
    let mut number = -719_162i64;
    loop {
        let date = CivilDate::new(y, m, d).unwrap();
        assert_eq!(date.day_number(), number, "{date}");
        assert_eq!(CivilDate::from_day_number(number), Some(date));
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        let last = [
            31,
            28 + u8::from(leap),
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ][usize::from(m) - 1];
        if d < last {
            d += 1;
        } else if m < 12 {
            (m, d) = (m + 1, 1);
        } else if y < 9999 {
            (y, m, d) = (y + 1, 1, 1);
        } else {
            break;
        }
        number += 1;
    }
    assert_eq!(number, 2_932_896);
    assert_eq!(CivilDate::new(1970, 1, 1).unwrap().day_number(), 0);
    for outside in [i64::MIN, -719_163, 2_932_897, i64::MAX] {
        assert_eq!(CivilDate::from_day_number(outside), None);
    }
}

#[test]
fn a_period_code_has_one_spelling_and_two_ends() {
    let day = |text: &str| text.parse::<CivilDate>().unwrap();
    for (text, rule, first, next, length) in [
        (
            "D:2028-02-28",
            PeriodRule::Day,
            "2028-02-28",
            "D:2028-02-29",
            1,
        ),
        (
            "D:2027-12-31",
            PeriodRule::Day,
            "2027-12-31",
            "D:2028-01-01",
            1,
        ),
        (
            "M:2027-03",
            PeriodRule::Month,
            "2027-03-01",
            "M:2027-04",
            31,
        ),
        (
            "M:2028-02",
            PeriodRule::Month,
            "2028-02-01",
            "M:2028-03",
            29,
        ),
        (
            "M:2027-12",
            PeriodRule::Month,
            "2027-12-01",
            "M:2028-01",
            31,
        ),
        (
            "Q:2027Q1",
            PeriodRule::Quarter,
            "2027-01-01",
            "Q:2027Q2",
            90,
        ),
        (
            "Q:2027Q4",
            PeriodRule::Quarter,
            "2027-10-01",
            "Q:2028Q1",
            92,
        ),
        (
            "RFS-CY:2027",
            PeriodRule::ComplianceYear,
            "2027-01-01",
            "RFS-CY:2028",
            365,
        ),
    ] {
        let code = PeriodCode::parse(text).unwrap();
        assert_eq!(code.to_string(), text);
        assert_eq!(code.rule(), rule);
        assert_eq!(code.first_day(), day(first));
        let (start, end) = code.days();
        assert_eq!((start, end - start), (day(first).day_number(), length));
        let following = code.next().unwrap();
        assert_eq!(following.to_string(), next);
        assert_eq!(following.days().0, end);
        for number in [start, end - 1] {
            let inside = CivilDate::from_day_number(number).unwrap();
            assert_eq!(PeriodCode::containing(rule, inside), code);
        }
        let outside = CivilDate::from_day_number(end).unwrap();
        assert_eq!(PeriodCode::containing(rule, outside), following);
        assert_eq!(PeriodCode::decode(&code.encode()), Ok(code));
    }
    for last in ["D:9999-12-31", "M:9999-12", "Q:9999Q4", "RFS-CY:9999"] {
        assert_eq!(PeriodCode::parse(last).unwrap().next(), None);
    }
    for text in [
        "",
        "D:2027-03",
        "D:2027-02-29",
        "D:2027-3-01",
        "M:2027-3",
        "m:2027-03",
        "M:2027-13",
        "M:2027-00",
        "M:0000-01",
        "M:2027-03-01",
        "M:2027",
        "M2027-03",
        "Q:2027Q5",
        "Q:2027Q0",
        "Q:2027Q01",
        "Q:2027-Q1",
        "Q:2027",
        "RFS-CY:27",
        "RFS-CY:+027",
        "RFS-CY:2027 ",
        "GHGRP-RY:2027",
        "FA:SITE-1/2027-03",
        "M:٢٠٢٧-03",
    ] {
        strict(PeriodCode::parse(text), "PeriodCode", text);
    }
}

#[test]
fn a_calendar_id_is_one_of_the_three_that_have_rows() {
    for text in ["utc", "rfs", "site-local:SITE-000412", "site-local:a"] {
        assert_eq!(CalendarId::parse(text).unwrap().as_str(), text);
    }
    for text in [
        "UTC",
        "ghgrp",
        "fa:SITE-1",
        "site-local",
        "site-local:",
        "site-local: a",
    ] {
        strict(CalendarId::parse(text), "CalendarId", text);
    }
    let division = |text: &str| CalendarRuleId::parse(text).unwrap().division();
    assert_eq!(
        division("site-local:a:M"),
        Some((
            CalendarId::parse("site-local:a").unwrap(),
            PeriodRule::Month
        ))
    );
    assert_eq!(
        division("rfs:RFS-CY"),
        Some((
            CalendarId::parse("rfs").unwrap(),
            PeriodRule::ComplianceYear
        ))
    );
    for text in ["utc", "utc:X", "month:M", "site-month"] {
        assert_eq!(division(text), None, "{text}");
    }
}

fn row() -> CalendarRow {
    let day = |text: &str| text.parse().unwrap();
    CalendarRow {
        id: CalendarId::parse("site-local:S-1").unwrap(),
        epoch: UtcInstant(1_798_783_200_000_000_000),
        offset_s: -21_600,
        periods: vec![PeriodRule::Month, PeriodRule::Quarter],
        covers: (day("2027-01-01"), day("2028-01-01")),
        zone_table: "z.v1".into(),
        transitions: vec![TzTransition {
            from: UtcInstant(1_805_011_200_000_000_000),
            to: UtcInstant(1_825_570_800_000_000_000),
            offset_s: -18_000,
        }],
    }
}

fn clock() -> ClockRow {
    ClockRow {
        role: ClockRole::Capital,
        decl: ClockDecl::new(
            ClockName::parse("month").unwrap(),
            ClockPeriod::Civil(CalendarRuleId::parse("rfs:RFS-CY").unwrap()),
            SimDurationNs(0),
        )
        .unwrap(),
    }
}

#[test]
fn m0_time_types_goldens() {
    let date = CivilDate::new(2028, 2, 29).unwrap();
    assert_eq!(hex(&date.encode()), "02ec070102011d");
    assert_eq!(CivilDate::decode(&date.encode()), Ok(date));

    for (text, golden) in [
        ("M:2027-03", "094d3a323032372d3033"),
        ("Q:2027Q1", "08513a323032375131"),
        ("RFS-CY:2027", "0b5246532d43593a32303237"),
    ] {
        assert_eq!(hex(&PeriodCode::parse(text).unwrap().encode()), golden);
    }

    let key = EventKey {
        t: SimTimeNs(5),
        class: PriorityClass::Wake,
        id: StableId(Digest32::from_bytes([7; 32])),
    };
    assert_eq!(
        hex(&key.encode()),
        format!("0805000000000000000201082120{}", "07".repeat(32))
    );
    assert_eq!(EventKey::decode(&key.encode()), Ok(key));

    assert_eq!(
        hex(&row().encode()),
        "0e736974652d6c6f63616c3a532d310800c0f03fca8ff61804a0abffff080200000000000000014d0151\
         0702eb07010101010702ec0701010101047a2e76310801000000000000000800009a7f1fb00c19080060\
         5366f8ba551904b0b9ffff"
    );
    assert_eq!(CalendarRow::decode(&row().encode()), Ok(row()));

    assert_eq!(
        hex(&clock().encode()),
        "074361706974616c1e0101056d6f6e746801010a7266733a5246532d4359080000000000000000"
    );
    assert_eq!(ClockRow::decode(&clock().encode()), Ok(clock()));

    let order = PriorityOrderRow {
        classes: PriorityClass::ALL.to_vec(),
        roles: vec!["Hse".into(), "Reliability".into()],
    };
    assert_eq!(
        hex(&order.encode()),
        "0a00010203040506070809034873650b52656c696162696c697479"
    );
    assert_eq!(PriorityOrderRow::decode(&order.encode()), Ok(order));
}

/// A record that is cut short, runs on or holds a value outside its vocabulary does not decode.
#[test]
fn a_damaged_record_does_not_decode() {
    let bytes = row().encode();
    for end in 0..bytes.len() {
        assert!(CalendarRow::decode(&bytes[..end]).is_err(), "{end}");
    }
    let mut longer = bytes.clone();
    longer.push(0);
    assert_eq!(
        CalendarRow::decode(&longer).unwrap_err().kind,
        DecodeErrorKind::TrailingBytes
    );
    // `site-local` with a capital letter, the 30th of February, a division that no calendar has, an eleventh class.
    let mut other = bytes.clone();
    other[1] = b'S';
    assert!(CalendarRow::decode(&other).is_err());
    assert_eq!(
        CivilDate::decode(&[2, 0xec, 7, 1, 2, 1, 30])
            .unwrap_err()
            .kind,
        DecodeErrorKind::InvalidValue
    );
    let at = bytes.windows(2).position(|pair| pair == [1, b'M']).unwrap();
    let mut other = bytes;
    other[at + 1] = b'W';
    assert_eq!(
        CalendarRow::decode(&other).unwrap_err().kind,
        DecodeErrorKind::InvalidValue
    );
    assert!(PriorityOrderRow::decode(&[1, 10]).is_err());
    let mut other = clock().encode();
    other[1] = b'c';
    assert!(ClockRow::decode(&other).is_err());
}

#[test]
fn a_period_knows_how_long_it_can_be() {
    const DAY: i64 = 86_400_000_000_000;
    let civil = |text: &str| ClockPeriod::Civil(CalendarRuleId::parse(text).unwrap());
    assert_eq!(ClockPeriod::fixed(60).unwrap().lengths(), Some((60, 60)));
    assert_eq!(civil("utc:M").lengths(), Some((28 * DAY, 31 * DAY)));
    assert_eq!(civil("utc:Q").lengths(), Some((90 * DAY, 92 * DAY)));
    assert_eq!(civil("rfs:RFS-CY").lengths(), Some((365 * DAY, 366 * DAY)));
    assert_eq!(civil("month").lengths(), None);
    // The bounds are the shortest and longest that 400 years have.
    for rule in PeriodRule::ALL {
        let first = CivilDate::new(2000, 1, 1).unwrap();
        let mut code = PeriodCode::containing(rule, first);
        let mut seen = (i64::MAX, 0);
        while code.first_day().year() < 2400 {
            let (start, end) = code.days();
            seen = (seen.0.min(end - start), seen.1.max(end - start));
            code = code.next().unwrap();
        }
        assert_eq!(seen, rule.days(), "{rule:?}");
    }
}
