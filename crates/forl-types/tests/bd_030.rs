#![cfg(feature = "domain-types")]

use forl_types::*;
use std::num::NonZeroI64;

fn world(name: &str) -> TimeAxis {
    TimeAxis::Sim(WorldId::parse(name).unwrap())
}

fn sim_stamp(name: &str, available: i64) -> AxisStamp {
    AxisStamp::Sim(
        QuadTemporalStamp::new(
            world(name),
            (SimTimeNs(-11), SimTimeNs(1)),
            Some(SimTimeNs(-2)),
            SimTimeNs(available),
            SimTimeNs(8),
            None,
        )
        .unwrap(),
    )
}

fn utc_stamp(available: i64) -> AxisStamp {
    AxisStamp::Utc(
        QuadTemporalStamp::new(
            TimeAxis::Utc,
            (UtcInstant(-11), UtcInstant(1)),
            None,
            UtcInstant(available),
            UtcInstant(8),
            Some(VintageId::parse("2026-release").unwrap()),
        )
        .unwrap(),
    )
}

#[test]
fn arithmetic_is_checked_and_axis_preserving() {
    assert_eq!(
        SimTimeNs(i64::MAX) + SimDurationNs(1),
        Err(TimeRefusal::SimTimeOverflow)
    );
    assert_eq!(
        UtcInstant(i64::MIN) + SimDurationNs(-1),
        Err(TimeRefusal::SimTimeOverflow)
    );
    assert_eq!(
        SimTimeNs(0) - SimTimeNs(i64::MIN),
        Err(TimeRefusal::SimTimeOverflow)
    );
    assert_eq!(
        SimTimeNs(-1) - SimTimeNs(i64::MAX),
        Ok(SimDurationNs(i64::MIN))
    );
    assert_eq!(UtcInstant(-5) + SimDurationNs(9), Ok(UtcInstant(4)));
    assert_eq!(TimeRefusal::SimTimeOverflow.fix(), TimeFix::NarrowDomain);
    const NS_JULIAN_YEAR: i64 = 31_557_600_000_000_000;
    assert_eq!(i64::MAX / NS_JULIAN_YEAR, 292);
    assert_eq!(i64::MIN / NS_JULIAN_YEAR, -292);
    for n in [i64::MIN, -1, 0, 1, i64::MAX] {
        assert_eq!(SimTimeNs::decode(&SimTimeNs(n).encode()), Ok(SimTimeNs(n)));
        assert_eq!(
            UtcInstant::decode(&UtcInstant(n).encode()),
            Ok(UtcInstant(n))
        );
    }
}

#[test]
fn periods_are_exact_and_positive_on_construction_and_decode() {
    let name = ClockName::parse("ops").unwrap();
    for (p, q, expected) in [
        (3600, 1, 3_600_000_000_000),
        (28_800, 1, 28_800_000_000_000),
        (57_600, 1, 57_600_000_000_000),
        (1, 4, 250_000_000),
        (i64::MAX, i64::MAX, 1_000_000_000),
        (-1, -2, 500_000_000),
    ] {
        assert_eq!(
            ClockPeriod::rational_seconds(p, q),
            ClockPeriod::fixed(expected)
        );
    }
    for (p, q, expected) in [
        (1, 3, TimeRefusal::NonIntegralPeriod),
        (1, 0, TimeRefusal::NonIntegralPeriod),
        (0, 1, TimeRefusal::NonPositivePeriod),
        (1, -2, TimeRefusal::NonPositivePeriod),
        (i64::MAX, 1, TimeRefusal::SimTimeOverflow),
    ] {
        assert_eq!(ClockPeriod::rational_seconds(p, q), Err(expected));
    }

    for n in [0i64, -1, i64::MIN] {
        // The period constructor refuses on its own; `ClockDecl::new` re-checks, so testing only through
        // `ClockDecl` let a `ClockPeriod::fixed` that accepted negatives pass (BD-030 verifier, plant m9).
        assert_eq!(ClockPeriod::fixed(n), Err(TimeRefusal::NonPositivePeriod));
        assert_eq!(
            ClockDecl::fixed(name.clone(), n, SimDurationNs(0)),
            Err(TimeRefusal::NonPositivePeriod)
        );
        if let Some(neg) = NonZeroI64::new(n) {
            assert_eq!(
                ClockDecl::new(name.clone(), ClockPeriod::FixedNs(neg), SimDurationNs(0)),
                Err(TimeRefusal::NonPositivePeriod)
            );
        }
        let mut wire = Encoder::new();
        wire.field(&[1]);
        wire.field(b"ops");
        wire.field(&[0]);
        wire.field(&n.to_le_bytes());
        wire.field(&0i64.to_le_bytes());
        assert_eq!(
            ClockDecl::decode(&wire.into_bytes()),
            Err(TimeDecodeError::Refusal(TimeRefusal::NonPositivePeriod))
        );
    }
    for period in [
        ClockPeriod::fixed(1).unwrap(),
        ClockPeriod::Civil(CalendarRuleId::parse("month").unwrap()),
    ] {
        let clock = ClockDecl::new(name.clone(), period, SimDurationNs(-3)).unwrap();
        assert_eq!(ClockDecl::decode(&clock.encode()), Ok(clock));
    }
}

// Draw each field independently. The small domain exercises equality and touching endpoints.
fn draw(state: &mut u64) -> i64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1);
    i64::from((*state >> 56) as u8) - 128
}

#[test]
fn ten_thousand_generated_cases_per_axis_obey_stamp_laws() {
    let mut seed = 689;
    let mut accepted = 0;
    for _ in 0..10_000 {
        let (start, end) = (draw(&mut seed), draw(&mut seed));
        let (available, recorded) = (draw(&mut seed), draw(&mut seed));
        let sample = (draw(&mut seed) >= 0).then(|| draw(&mut seed));
        let expected = start <= end && sample.is_none_or(|s| start <= s && s <= available);
        let sim = QuadTemporalStamp::new(
            world("refinery"),
            (SimTimeNs(start), SimTimeNs(end)),
            sample.map(SimTimeNs),
            SimTimeNs(available),
            SimTimeNs(recorded),
            None,
        );
        let utc = QuadTemporalStamp::new(
            TimeAxis::Utc,
            (UtcInstant(start), UtcInstant(end)),
            sample.map(UtcInstant),
            UtcInstant(available),
            UtcInstant(recorded),
            None,
        );
        assert_eq!(
            sim.is_ok(),
            expected,
            "{start} {end} {sample:?} {available} {recorded}"
        );
        assert_eq!(utc.is_ok(), expected);
        if let Ok(stamp) = sim {
            let stored = AxisStamp::Sim(stamp);
            assert_eq!(AxisStamp::decode(&stored.encode()), Ok(stored));
            accepted += 1;
        }
        if let Ok(stamp) = utc {
            let stored = AxisStamp::Utc(stamp);
            assert_eq!(AxisStamp::decode(&stored.encode()), Ok(stored));
        }
    }
    assert!(accepted > 1_000 && accepted < 9_000);
    println!("stamp laws (collected optional): 10000 cases per axis, {accepted} accepted");
}

/// The collected-ordering laws (`available >= collected >= valid start`) on 10^4 cases per axis, with `collected`
/// always present: the generator above supplies it on only about half its draws.
#[test]
fn ten_thousand_cases_with_collected_present_obey_the_collected_laws() {
    let mut seed = 911;
    let (mut accepted, mut before_start, mut after_available) = (0, 0, 0);
    for _ in 0..10_000 {
        let (start, end) = (draw(&mut seed), draw(&mut seed));
        let (available, recorded, sample) = (draw(&mut seed), draw(&mut seed), draw(&mut seed));
        let expected = start <= end && start <= sample && sample <= available;
        if start <= end && sample < start {
            before_start += 1;
        }
        if start <= end && start <= sample && sample > available {
            after_available += 1;
        }
        for utc in [false, true] {
            let ok = if utc {
                QuadTemporalStamp::new(
                    TimeAxis::Utc,
                    (UtcInstant(start), UtcInstant(end)),
                    Some(UtcInstant(sample)),
                    UtcInstant(available),
                    UtcInstant(recorded),
                    None,
                )
                .is_ok()
            } else {
                QuadTemporalStamp::new(
                    world("refinery"),
                    (SimTimeNs(start), SimTimeNs(end)),
                    Some(SimTimeNs(sample)),
                    SimTimeNs(available),
                    SimTimeNs(recorded),
                    None,
                )
                .is_ok()
            };
            assert_eq!(
                ok, expected,
                "utc={utc} {start} {end} {sample} {available} {recorded}"
            );
        }
        if expected {
            accepted += 1;
        }
    }
    println!(
        "stamp laws (collected present): 10000 cases per axis, {accepted} accepted, {before_start} collected before \
         valid start, {after_available} available before collected"
    );
    assert!(accepted > 500 && before_start > 500 && after_available > 500);
}

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// A full-width i64, or one within 2^20 of either end, where overflow lives.
    fn edge(&mut self) -> i64 {
        let near = (self.next() % (1 << 20)) as i64;
        match self.next() % 4 {
            0 => i64::MAX - near,
            1 => i64::MIN + near,
            _ => self.next() as i64,
        }
    }
}

/// The ±292.27-year range as a property: on 10^4 full-width draws, every checked operation equals i64's own checked
/// arithmetic, overflow is 109 `sim_time_overflow`, and every instant round-trips its codec on both axes.
#[test]
fn full_width_i64_arithmetic_is_checked_and_round_trips() {
    const DRAWS: usize = 10_000;
    let mut rng = XorShift(0x2545_F491_4F6C_DD1D);
    let (mut fit, mut overflowed) = (0, 0);
    for _ in 0..DRAWS {
        let (a, b) = (rng.edge(), rng.edge());
        let want = |r: Option<i64>| r.ok_or(TimeRefusal::SimTimeOverflow);
        assert_eq!(
            SimTimeNs(a) + SimDurationNs(b),
            want(a.checked_add(b)).map(SimTimeNs)
        );
        assert_eq!(
            SimTimeNs(a) - SimDurationNs(b),
            want(a.checked_sub(b)).map(SimTimeNs)
        );
        assert_eq!(
            UtcInstant(a) + SimDurationNs(b),
            want(a.checked_add(b)).map(UtcInstant)
        );
        assert_eq!(
            UtcInstant(a) - SimDurationNs(b),
            want(a.checked_sub(b)).map(UtcInstant)
        );
        assert_eq!(
            SimTimeNs(a) - SimTimeNs(b),
            want(a.checked_sub(b)).map(SimDurationNs)
        );
        assert_eq!(
            UtcInstant(a) - UtcInstant(b),
            want(a.checked_sub(b)).map(SimDurationNs)
        );
        assert_eq!(
            SimDurationNs(a) + SimDurationNs(b),
            want(a.checked_add(b)).map(SimDurationNs)
        );
        assert_eq!(
            SimDurationNs(a) - SimDurationNs(b),
            want(a.checked_sub(b)).map(SimDurationNs)
        );
        assert_eq!(SimTimeNs::decode(&SimTimeNs(a).encode()), Ok(SimTimeNs(a)));
        assert_eq!(
            UtcInstant::decode(&UtcInstant(a).encode()),
            Ok(UtcInstant(a))
        );
        if a.checked_add(b).is_some() {
            fit += 1;
        } else {
            overflowed += 1;
        }
    }
    println!(
        "full-width i64 laws: {DRAWS} draws, instant + duration fit {fit}, overflowed {overflowed}"
    );
    assert!(
        fit > 1_000 && overflowed > 1_000,
        "both outcomes are exercised"
    );
}

#[test]
fn the_range_is_plus_or_minus_292_27_years() {
    const NS_PER_JULIAN_YEAR: i128 = 31_557_600_000_000_000;
    assert_eq!(i128::from(i64::MAX) * 100 / NS_PER_JULIAN_YEAR, 29_227);
    assert_eq!(i128::from(i64::MIN) * 100 / NS_PER_JULIAN_YEAR, -29_227);
    assert_eq!(
        SimTimeNs(i64::MAX) + SimDurationNs(1),
        Err(TimeRefusal::SimTimeOverflow)
    );
    assert_eq!(
        SimTimeNs(i64::MIN) - SimDurationNs(1),
        Err(TimeRefusal::SimTimeOverflow)
    );
}

/// Each `TimeRefusal` is its registered 109 row: code, exit, raiser, subcase and fix, here and through the catalogue.
#[test]
fn every_time_refusal_is_its_registered_109_row() {
    for (error, subcase, fix) in [
        (
            TimeRefusal::SimTimeOverflow,
            "sim_time_overflow",
            TimeFix::NarrowDomain,
        ),
        (
            TimeRefusal::NonIntegralPeriod,
            "non_integral_period",
            TimeFix::DeclareIntegralPeriod,
        ),
        (
            TimeRefusal::NonPositivePeriod,
            "non_positive_period",
            TimeFix::DeclareIntegralPeriod,
        ),
        (
            TimeRefusal::AsOfAxisMismatch,
            "as_of_axis_mismatch",
            TimeFix::SupplyInput { field: "as_of" },
        ),
        (
            TimeRefusal::AsOfCrossWorld,
            "as_of_cross_world",
            TimeFix::SupplyInput { field: "as_of" },
        ),
    ] {
        assert_eq!(
            (
                TimeRefusal::CODE,
                TimeRefusal::EXIT,
                TimeRefusal::RAISER,
                error.subcase(),
                error.fix()
            ),
            (109, 3, "forl-types", subcase, fix)
        );
        let row = Refusal::try_from(&error).expect("a registered 109 row");
        assert_eq!(
            (
                row.code().value(),
                row.subcase(),
                row.exit().value(),
                row.raised_by()
            ),
            (109, Some(subcase), 3, "forl-types")
        );
        let registered = refusal_catalogue()
            .expect("the generated catalogue validates")
            .row(109)
            .and_then(|r| r.subcases.iter().find(|s| s.key == subcase))
            .and_then(|s| s.fix)
            .unwrap_or_else(|| panic!("109/{subcase} registers its own fix"));
        let expected = match fix {
            TimeFix::NarrowDomain => FixKind::NarrowDomain,
            TimeFix::DeclareIntegralPeriod => FixKind::DeclareIntegralPeriod,
            TimeFix::SupplyInput { field } => FixKind::SupplyInput { field },
        };
        assert_eq!(registered, expected, "109/{subcase}: the catalogue's fix");
    }
}

/// The e2e's planted fixtures through the public API: an overflowing instant and a 1/3 s period refuse 109 with exit
/// 3; a stamp whose axis tag disagrees with its type is a typed rejection, never a silent conversion.
#[test]
fn planted_overflow_third_second_and_mismatched_tag_refuse() {
    let overflow = (SimTimeNs(i64::MAX) + SimDurationNs(1)).unwrap_err();
    let third = ClockPeriod::rational_seconds(1, 3).unwrap_err();
    for (error, subcase) in [
        (overflow, "sim_time_overflow"),
        (third, "non_integral_period"),
    ] {
        let row = Refusal::try_from(&error).unwrap();
        assert_eq!(
            (row.code().value(), row.subcase(), row.exit().value()),
            (109, Some(subcase), 3)
        );
    }
    let sim = AxisStamp::Sim(
        QuadTemporalStamp::new(
            world("w"),
            (SimTimeNs(0), SimTimeNs(1)),
            None,
            SimTimeNs(1),
            SimTimeNs(1),
            None,
        )
        .unwrap(),
    );
    let bytes = sim.encode();
    assert!(
        QuadTemporalStamp::<UtcInstant>::decode(&bytes).is_err(),
        "a Sim tag never decodes as Utc"
    );
    let utc = utc_stamp(5).encode();
    assert!(
        QuadTemporalStamp::<SimTimeNs>::decode(&utc).is_err(),
        "a Utc tag never decodes as Sim"
    );
}

#[test]
fn as_of_requires_matching_axis_and_world_and_uses_availability() {
    let record = sim_stamp("refinery-a", 5);
    assert_eq!(
        record.available_as_of(&sim_stamp("refinery-a", 5)),
        Ok(true)
    );
    assert_eq!(
        record.available_as_of(&sim_stamp("refinery-a", 4)),
        Ok(false)
    );
    assert_eq!(
        record.available_as_of(&sim_stamp("refinery-b", 8)),
        Err(TimeRefusal::AsOfCrossWorld)
    );
    assert_eq!(
        record.available_as_of(&utc_stamp(8)),
        Err(TimeRefusal::AsOfAxisMismatch)
    );
    assert_eq!(
        utc_stamp(8).available_as_of(&record),
        Err(TimeRefusal::AsOfAxisMismatch)
    );
    assert_eq!(utc_stamp(8).available_as_of(&utc_stamp(9)), Ok(true));
    assert_eq!(utc_stamp(9).available_as_of(&utc_stamp(8)), Ok(false));
    assert_eq!(
        TimeRefusal::AsOfCrossWorld.fix(),
        TimeFix::SupplyInput { field: "as_of" }
    );
}

#[test]
fn wire_and_constructor_reject_invalid_axes_and_orderings() {
    assert_eq!(
        QuadTemporalStamp::new(
            TimeAxis::Utc,
            (SimTimeNs(1), SimTimeNs(1)),
            None,
            SimTimeNs(1),
            SimTimeNs(1),
            None
        ),
        Err(StampError::AxisMismatch)
    );
    assert_eq!(
        QuadTemporalStamp::<SimTimeNs>::decode(&utc_stamp(0).encode()),
        Err(TimeDecodeError::Stamp(StampError::AxisMismatch))
    );
    assert_eq!(
        QuadTemporalStamp::<UtcInstant>::decode(&sim_stamp("a", 0).encode()),
        Err(TimeDecodeError::Stamp(StampError::AxisMismatch))
    );
    let encode = |start: i64, end: i64, sample: i64, available: i64| {
        let mut wire = Encoder::new();
        wire.field(&[1]);
        wire.field(&[1]);
        wire.field(&start.to_le_bytes());
        wire.field(&end.to_le_bytes());
        wire.field(&[1]);
        wire.field(&sample.to_le_bytes());
        wire.field(&available.to_le_bytes());
        wire.field(&0i64.to_le_bytes());
        wire.field(&[0]);
        wire.into_bytes()
    };
    for (wire, reason) in [
        (encode(1, 0, 1, 1), StampError::ReversedValidInterval),
        (encode(1, 2, 0, 1), StampError::CollectedBeforeValidStart),
        (encode(1, 2, 2, 1), StampError::AvailableBeforeCollection),
    ] {
        assert_eq!(
            AxisStamp::decode(&wire),
            Err(TimeDecodeError::Stamp(reason))
        );
    }
    let bytes = encode(0, 0, 0, 0);
    assert_eq!(AxisStamp::decode(&bytes).unwrap().encode(), bytes);
    for length in 0..bytes.len() {
        assert!(AxisStamp::decode(&bytes[..length]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0);
    assert!(AxisStamp::decode(&trailing).is_err());
}

#[test]
fn stamp_v1_has_stable_golden_bytes_on_each_axis() {
    const UTC: &[u8] = b"\x01\x01\x01\x01\x08\0\0\0\0\0\0\0\0\x08\x01\0\0\0\0\0\0\0\x01\0\x08\xff\xff\xff\xff\xff\xff\xff\xff\x08\0\0\0\0\0\0\0\0\x01\0";
    const SIM: &[u8] = b"\x01\x01\x01\0\x01w\x08\0\0\0\0\0\0\0\0\x08\x01\0\0\0\0\0\0\0\x01\x01\x08\0\0\0\0\0\0\0\0\x08\x02\0\0\0\0\0\0\0\x08\x03\0\0\0\0\0\0\0\x01\x01\x01v";
    let utc = AxisStamp::Utc(
        QuadTemporalStamp::new(
            TimeAxis::Utc,
            (UtcInstant(0), UtcInstant(1)),
            None,
            UtcInstant(-1),
            UtcInstant(0),
            None,
        )
        .unwrap(),
    );
    let sim = AxisStamp::Sim(
        QuadTemporalStamp::new(
            world("w"),
            (SimTimeNs(0), SimTimeNs(1)),
            Some(SimTimeNs(0)),
            SimTimeNs(2),
            SimTimeNs(3),
            Some(VintageId::parse("v").unwrap()),
        )
        .unwrap(),
    );
    for (stamp, golden) in [(utc, UTC), (sim, SIM)] {
        assert_eq!(stamp.encode(), golden);
        assert_eq!(AxisStamp::decode(golden), Ok(stamp));
    }
}

#[test]
fn duration_arithmetic_and_instant_subtraction_are_checked() {
    assert_eq!(SimTimeNs(10) - SimDurationNs(3), Ok(SimTimeNs(7)));
    assert_eq!(UtcInstant(10) - SimDurationNs(-3), Ok(UtcInstant(13)));
    assert_eq!(SimDurationNs(10) + SimDurationNs(-3), Ok(SimDurationNs(7)));
    assert_eq!(
        SimDurationNs(-10) - SimDurationNs(-3),
        Ok(SimDurationNs(-7))
    );
    assert_eq!(SimDurationNs(10) * -3, Ok(SimDurationNs(-30)));
    assert_eq!(-SimDurationNs(-10), Ok(SimDurationNs(10)));
    let overflow = Err(TimeRefusal::SimTimeOverflow);
    assert_eq!(SimTimeNs(i64::MIN) - SimDurationNs(1), overflow);
    assert_eq!(SimTimeNs(i64::MAX) - SimDurationNs(-1), overflow);
    assert_eq!(
        UtcInstant(i64::MIN) - SimDurationNs(1),
        Err(TimeRefusal::SimTimeOverflow)
    );
    assert_eq!(
        SimDurationNs(i64::MAX) + SimDurationNs(1),
        Err(TimeRefusal::SimTimeOverflow)
    );
    assert_eq!(
        SimDurationNs(i64::MIN) - SimDurationNs(1),
        Err(TimeRefusal::SimTimeOverflow)
    );
    assert_eq!(
        SimDurationNs(i64::MAX) * 2,
        Err(TimeRefusal::SimTimeOverflow)
    );
    assert_eq!(-SimDurationNs(i64::MIN), Err(TimeRefusal::SimTimeOverflow));
    assert_eq!(
        UtcInstant(10).checked_duration_since(UtcInstant(13)),
        Ok(SimDurationNs(-3))
    );
    for ns in [i64::MIN, -1, 0, 1, i64::MAX] {
        let encoded = SimDurationNs(ns).encode();
        assert_eq!(SimDurationNs::decode(&encoded), Ok(SimDurationNs(ns)));
        assert_eq!(encoded, SimTimeNs(ns).encode());
        for cut in 0..encoded.len() {
            assert!(SimDurationNs::decode(&encoded[..cut]).is_err());
        }
        let mut trailing = encoded;
        trailing.push(0);
        assert!(SimDurationNs::decode(&trailing).is_err());
    }
}

#[test]
fn as_of_keeps_availability_and_ledger_cutoffs_independent() {
    let utc = QuadTemporalStamp::new(
        TimeAxis::Utc,
        (UtcInstant(0), UtcInstant(10)),
        Some(UtcInstant(5)),
        UtcInstant(20),
        UtcInstant(40),
        None,
    )
    .unwrap();
    let sim = QuadTemporalStamp::new(
        world("refinery-a"),
        (SimTimeNs(0), SimTimeNs(10)),
        Some(SimTimeNs(5)),
        SimTimeNs(20),
        SimTimeNs(40),
        None,
    )
    .unwrap();
    for (available, recorded, expected) in [
        (19, 40, false),
        (20, 39, false),
        (20, 40, true),
        (30, 50, true),
    ] {
        let utc_query =
            AsOf::new(TimeAxis::Utc, UtcInstant(available), UtcInstant(recorded)).unwrap();
        let sim_query = AsOf::new(
            world("refinery-a"),
            SimTimeNs(available),
            SimTimeNs(recorded),
        )
        .unwrap();
        assert_eq!(utc.visible_as_of(&utc_query), Ok(expected));
        assert_eq!(sim.visible_as_of(&sim_query), Ok(expected));
        assert_eq!(
            AxisStamp::Utc(utc.clone()).visible_as_of(&AxisAsOf::from(utc_query)),
            Ok(expected)
        );
        assert_eq!(
            AxisStamp::Sim(sim.clone()).visible_as_of(&AxisAsOf::from(sim_query)),
            Ok(expected)
        );
    }
    // Backfill was available at 20 but had not yet entered FORL's ledger.
    assert_eq!(
        utc.visible_as_of(&AsOf::at(TimeAxis::Utc, UtcInstant(20)).unwrap()),
        Ok(false)
    );
    // This record reached the ledger first and was withheld pending QA.
    let withheld = QuadTemporalStamp::new(
        TimeAxis::Utc,
        (UtcInstant(0), UtcInstant(10)),
        Some(UtcInstant(5)),
        UtcInstant(40),
        UtcInstant(20),
        None,
    )
    .unwrap();
    assert_eq!(
        withheld.visible_as_of(&AsOf::at(TimeAxis::Utc, UtcInstant(20)).unwrap()),
        Ok(false)
    );
    assert_eq!(
        withheld.visible_as_of(&AsOf::at(TimeAxis::Utc, UtcInstant(40)).unwrap()),
        Ok(true)
    );
}

#[test]
fn as_of_refuses_mixed_axes_and_worlds_even_if_cutoffs_would_hide_the_record() {
    let record = sim_stamp("refinery-a", 100);
    let wrong_world = AsOf::at(world("refinery-b"), SimTimeNs(0)).unwrap();
    assert_eq!(
        record.visible_as_of(&AxisAsOf::Sim(wrong_world)),
        Err(TimeRefusal::AsOfCrossWorld)
    );
    let utc = AxisAsOf::Utc(AsOf::at(TimeAxis::Utc, UtcInstant(0)).unwrap());
    assert_eq!(
        record.visible_as_of(&utc),
        Err(TimeRefusal::AsOfAxisMismatch)
    );
    let sim = AxisAsOf::Sim(AsOf::at(world("refinery-a"), SimTimeNs(0)).unwrap());
    assert_eq!(
        utc_stamp(100).visible_as_of(&sim),
        Err(TimeRefusal::AsOfAxisMismatch)
    );
    assert_eq!(
        AsOf::at(TimeAxis::Utc, SimTimeNs(0)),
        Err(StampError::AxisMismatch)
    );
    assert_eq!(
        AsOf::at(world("refinery-a"), UtcInstant(0)),
        Err(StampError::AxisMismatch)
    );
    let query = AsOf::new(TimeAxis::Utc, UtcInstant(12), UtcInstant(34)).unwrap();
    assert_eq!(query.axis(), &TimeAxis::Utc);
    assert_eq!(query.available_through(), UtcInstant(12));
    assert_eq!(query.recorded_through(), UtcInstant(34));
}

#[test]
fn recorded_time_remains_independent_at_signed_extremes() {
    for recorded in [i64::MIN, -1, 0, 20, i64::MAX] {
        let stamp = QuadTemporalStamp::new(
            TimeAxis::Utc,
            (UtcInstant(0), UtcInstant(10)),
            Some(UtcInstant(5)),
            UtcInstant(20),
            UtcInstant(recorded),
            None,
        )
        .unwrap();
        assert_eq!(stamp.recorded(), UtcInstant(recorded));
        assert_eq!(
            QuadTemporalStamp::<UtcInstant>::decode(&stamp.encode()),
            Ok(stamp)
        );
    }
    assert_eq!(
        ClockPeriod::rational_seconds(i64::MIN, i64::MIN),
        ClockPeriod::fixed(1_000_000_000),
    );
}

#[test]
fn positive_clock_periods_compose_with_checked_signed_durations() {
    let clock = ClockDecl::fixed(
        ClockName::parse("hourly").unwrap(),
        3_600_000_000_000,
        SimDurationNs(-7),
    )
    .unwrap();
    let ClockPeriod::FixedNs(period) = clock.period() else {
        panic!("expected fixed clock")
    };
    let span = SimDurationNs(period.get());
    let mut wake = clock.phase();
    for ordinal in 1..=10_000 {
        let next = (wake + span).unwrap();
        assert!(next > wake);
        assert_eq!(next, (clock.phase() + (span * ordinal).unwrap()).unwrap());
        wake = next;
    }
}

#[test]
fn temporal_envelopes_preserve_existing_bytes_and_validate_identity() {
    for stamp in [sim_stamp("refinery-a", 20), utc_stamp(20)] {
        let snapshot = Verified::new(stamp.clone());
        assert_eq!(snapshot.schema(), "forl.axis_stamp.v1");
        assert_eq!(snapshot.canonical_bytes(), stamp.encode());
        let decoded =
            Verified::<AxisStamp>::from_wire(snapshot.id(), snapshot.canonical_bytes()).unwrap();
        assert_eq!(decoded.body().unwrap(), stamp);
        assert_eq!(decoded, snapshot);
    }
    let original = Verified::new(utc_stamp(20));
    assert!(matches!(
        Verified::<AxisStamp>::from_wire(original.id(), &utc_stamp(21).encode()),
        Err(EnvelopeError::Identity(_))
    ));
    assert!(matches!(
        Verified::<QuadTemporalStamp<SimTimeNs>>::from_wire(
            original.id(),
            original.canonical_bytes()
        ),
        Err(EnvelopeError::Decode(TimeDecodeError::Stamp(
            StampError::AxisMismatch
        )))
    ));
}

#[test]
fn even_correctly_hashed_negative_clock_bytes_remain_a_domain_refusal() {
    let mut wire = Encoder::new();
    wire.field(&[1]);
    wire.field(b"invalid-clock");
    wire.field(&[0]);
    wire.field(&(-1_i64).to_le_bytes());
    wire.field(&0_i64.to_le_bytes());
    let wire = wire.into_bytes();
    let asserted = Digest32::of("forl.clock_decl.v1", &wire);
    assert!(matches!(
        Verified::<ClockDecl>::from_wire(asserted, &wire),
        Err(EnvelopeError::Decode(TimeDecodeError::Refusal(
            TimeRefusal::NonPositivePeriod
        )))
    ));
    let clock = ClockDecl::fixed(
        ClockName::parse("hourly").unwrap(),
        3_600_000_000_000,
        SimDurationNs(-10),
    )
    .unwrap();
    let snapshot = Verified::new(clock.clone());
    assert_eq!(snapshot.canonical_bytes(), clock.encode());
    assert_eq!(
        Verified::<ClockDecl>::from_wire(snapshot.id(), snapshot.canonical_bytes())
            .unwrap()
            .body()
            .unwrap(),
        clock
    );
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The golden stamp set: every stamp shape (both axes, with and without `collected` and vintage), the bare stamps,
/// clock declarations of each period kind and the instants at the ends of the range.
fn golden_stamp_rows() -> Vec<(String, Vec<u8>)> {
    let mut rows = Vec::new();
    for (collected, vintage) in [
        (None, None),
        (Some(0), None),
        (None, Some("v")),
        (Some(0), Some("2026-release")),
    ] {
        let utc = QuadTemporalStamp::new(
            TimeAxis::Utc,
            (UtcInstant(-11), UtcInstant(1)),
            collected.map(UtcInstant),
            UtcInstant(5),
            UtcInstant(8),
            vintage.map(|v| VintageId::parse(v).unwrap()),
        )
        .unwrap();
        let sim = QuadTemporalStamp::new(
            world("refinery-a"),
            (SimTimeNs(-11), SimTimeNs(1)),
            collected.map(SimTimeNs),
            SimTimeNs(5),
            SimTimeNs(8),
            vintage.map(|v| VintageId::parse(v).unwrap()),
        )
        .unwrap();
        let tag = format!("collected={collected:?},vintage={vintage:?}");
        rows.push((
            format!("QuadTemporalStamp<UtcInstant>[{tag}]"),
            utc.encode(),
        ));
        rows.push((format!("QuadTemporalStamp<SimTimeNs>[{tag}]"), sim.encode()));
        rows.push((
            format!("AxisStamp::Utc[{tag}]"),
            AxisStamp::Utc(utc).encode(),
        ));
        rows.push((
            format!("AxisStamp::Sim[{tag}]"),
            AxisStamp::Sim(sim).encode(),
        ));
    }
    let name = ClockName::parse("plant-clock").unwrap();
    for (label, period) in [
        ("fixed", ClockPeriod::fixed(1_000_000_000).unwrap()),
        ("rational", ClockPeriod::rational_seconds(3, 2).unwrap()),
        (
            "civil",
            ClockPeriod::Civil(CalendarRuleId::parse("month").unwrap()),
        ),
    ] {
        let clock = ClockDecl::new(name.clone(), period, SimDurationNs(-3)).unwrap();
        rows.push((format!("ClockDecl[{label}]"), clock.encode()));
    }
    for n in [i64::MIN, -1, 0, 1, i64::MAX] {
        rows.push((format!("SimTimeNs({n})"), SimTimeNs(n).encode()));
        rows.push((format!("UtcInstant({n})"), UtcInstant(n).encode()));
    }
    rows
}

/// The golden stamp set's canonical bytes, in `golden_stamp_rows()` order. Generated once from this crate's encoders
/// (2026-12-03) and pinned: a change is a wire-format change and needs a migration record, never a quiet re-pin.
const GOLDEN_STAMPS: [(&str, &str); 29] = [
    (
        "QuadTemporalStamp<UtcInstant>[collected=None,vintage=None]",
        "0101010108f5ffffffffffffff08010000000000000001000805000000000000000808000000000000000100",
    ),
    (
        "QuadTemporalStamp<SimTimeNs>[collected=None,vintage=None]",
        "010101000a726566696e6572792d6108f5ffffffffffffff08010000000000000001000805000000000000000808000000000000000100",
    ),
    (
        "AxisStamp::Utc[collected=None,vintage=None]",
        "0101010108f5ffffffffffffff08010000000000000001000805000000000000000808000000000000000100",
    ),
    (
        "AxisStamp::Sim[collected=None,vintage=None]",
        "010101000a726566696e6572792d6108f5ffffffffffffff08010000000000000001000805000000000000000808000000000000000100",
    ),
    (
        "QuadTemporalStamp<UtcInstant>[collected=Some(0),vintage=None]",
        "0101010108f5ffffffffffffff08010000000000000001010800000000000000000805000000000000000808000000000000000100",
    ),
    (
        "QuadTemporalStamp<SimTimeNs>[collected=Some(0),vintage=None]",
        "010101000a726566696e6572792d6108f5ffffffffffffff08010000000000000001010800000000000000000805000000000000000808000000000000000100",
    ),
    (
        "AxisStamp::Utc[collected=Some(0),vintage=None]",
        "0101010108f5ffffffffffffff08010000000000000001010800000000000000000805000000000000000808000000000000000100",
    ),
    (
        "AxisStamp::Sim[collected=Some(0),vintage=None]",
        "010101000a726566696e6572792d6108f5ffffffffffffff08010000000000000001010800000000000000000805000000000000000808000000000000000100",
    ),
    (
        "QuadTemporalStamp<UtcInstant>[collected=None,vintage=Some(\"v\")]",
        "0101010108f5ffffffffffffff080100000000000000010008050000000000000008080000000000000001010176",
    ),
    (
        "QuadTemporalStamp<SimTimeNs>[collected=None,vintage=Some(\"v\")]",
        "010101000a726566696e6572792d6108f5ffffffffffffff080100000000000000010008050000000000000008080000000000000001010176",
    ),
    (
        "AxisStamp::Utc[collected=None,vintage=Some(\"v\")]",
        "0101010108f5ffffffffffffff080100000000000000010008050000000000000008080000000000000001010176",
    ),
    (
        "AxisStamp::Sim[collected=None,vintage=Some(\"v\")]",
        "010101000a726566696e6572792d6108f5ffffffffffffff080100000000000000010008050000000000000008080000000000000001010176",
    ),
    (
        "QuadTemporalStamp<UtcInstant>[collected=Some(0),vintage=Some(\"2026-release\")]",
        "0101010108f5ffffffffffffff080100000000000000010108000000000000000008050000000000000008080000000000000001010c323032362d72656c65617365",
    ),
    (
        "QuadTemporalStamp<SimTimeNs>[collected=Some(0),vintage=Some(\"2026-release\")]",
        "010101000a726566696e6572792d6108f5ffffffffffffff080100000000000000010108000000000000000008050000000000000008080000000000000001010c323032362d72656c65617365",
    ),
    (
        "AxisStamp::Utc[collected=Some(0),vintage=Some(\"2026-release\")]",
        "0101010108f5ffffffffffffff080100000000000000010108000000000000000008050000000000000008080000000000000001010c323032362d72656c65617365",
    ),
    (
        "AxisStamp::Sim[collected=Some(0),vintage=Some(\"2026-release\")]",
        "010101000a726566696e6572792d6108f5ffffffffffffff080100000000000000010108000000000000000008050000000000000008080000000000000001010c323032362d72656c65617365",
    ),
    (
        "ClockDecl[fixed]",
        "01010b706c616e742d636c6f636b01000800ca9a3b0000000008fdffffffffffffff",
    ),
    (
        "ClockDecl[rational]",
        "01010b706c616e742d636c6f636b010008002f68590000000008fdffffffffffffff",
    ),
    (
        "ClockDecl[civil]",
        "01010b706c616e742d636c6f636b0101056d6f6e746808fdffffffffffffff",
    ),
    ("SimTimeNs(-9223372036854775808)", "080000000000000080"),
    ("UtcInstant(-9223372036854775808)", "080000000000000080"),
    ("SimTimeNs(-1)", "08ffffffffffffffff"),
    ("UtcInstant(-1)", "08ffffffffffffffff"),
    ("SimTimeNs(0)", "080000000000000000"),
    ("UtcInstant(0)", "080000000000000000"),
    ("SimTimeNs(1)", "080100000000000000"),
    ("UtcInstant(1)", "080100000000000000"),
    ("SimTimeNs(9223372036854775807)", "08ffffffffffffff7f"),
    ("UtcInstant(9223372036854775807)", "08ffffffffffffff7f"),
];

/// `Digest32::of(GOLDEN_STAMP_TAG, body)` over the rows framed as canonical fields; computed independently (Python,
/// LEB128 framing and `b3sum`) when the set was pinned. The e2e compares it across ISAs.
const GOLDEN_STAMP_TAG: &str = "forl.test.bd-030.golden-stamps.v1";
const GOLDEN_STAMP_DIGEST: &str =
    "7d1fdc3b2afc1a7146ae16f845433742ebb223facf8c3e0646a3e8b45dd01e3e";

#[test]
fn golden_stamp_vectors_are_pinned() {
    let rows = golden_stamp_rows();
    assert_eq!(rows.len(), GOLDEN_STAMPS.len(), "one pinned vector per row");
    let mut body = Encoder::new();
    for ((name, bytes), (want_name, want)) in rows.iter().zip(GOLDEN_STAMPS) {
        assert_eq!(name, want_name, "row order");
        assert_eq!(hex(bytes), want, "{name}: canonical bytes");
        body.field(name.as_bytes());
        body.field(bytes);
    }
    let digest = Digest32::of(GOLDEN_STAMP_TAG, &body.into_bytes()).to_string();
    println!("golden stamp digest {digest} over {} rows", rows.len());
    assert_eq!(digest, GOLDEN_STAMP_DIGEST, "the golden stamp set's digest");
}

/// An eighth of a second is 1,000,000,000 / 8 = 125,000,000 ns. A third is no whole number of them, and it is not rounded.
#[test]
fn an_eighth_of_a_second_is_a_period_and_a_third_is_refused() {
    assert_eq!(
        ClockPeriod::rational_seconds(1, 8).unwrap(),
        ClockPeriod::fixed(125_000_000).unwrap()
    );
    let error = ClockPeriod::rational_seconds(1, 3).unwrap_err();
    let refusal = Refusal::try_from(&error).unwrap();
    assert_eq!(refusal.code().value(), 109);
    assert_eq!(refusal.subcase(), Some("non_integral_period"));
    assert_eq!(refusal.exit().value(), 3);
    assert_eq!(refusal.raised_by(), "forl-types");
    assert_eq!(refusal.fix(), &FixKind::DeclareIntegralPeriod);
}
