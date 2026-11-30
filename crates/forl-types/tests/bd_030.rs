#![cfg(feature = "domain-types")]

use forl_types::*;
use std::num::NonZeroI64;

fn world(name: &str) -> TimeAxis {
    TimeAxis::Sim(WorldId::parse(name).unwrap())
}

fn sim_stamp(name: &str, available: i64) -> AxisStamp {
    AxisStamp::Sim(QuadTemporalStamp::new(
        world(name), (SimTimeNs(-11), SimTimeNs(1)), Some(SimTimeNs(-2)),
        SimTimeNs(available), SimTimeNs(8), None,
    ).unwrap())
}

fn utc_stamp(available: i64) -> AxisStamp {
    AxisStamp::Utc(QuadTemporalStamp::new(
        TimeAxis::Utc, (UtcInstant(-11), UtcInstant(1)), None, UtcInstant(available),
        UtcInstant(8), Some(VintageId::parse("2026-release").unwrap()),
    ).unwrap())
}

#[test]
fn arithmetic_is_checked_and_axis_preserving() {
    assert_eq!(SimTimeNs(i64::MAX) + SimDurationNs(1), Err(TimeRefusal::SimTimeOverflow));
    assert_eq!(UtcInstant(i64::MIN) + SimDurationNs(-1), Err(TimeRefusal::SimTimeOverflow));
    assert_eq!(SimTimeNs(0) - SimTimeNs(i64::MIN), Err(TimeRefusal::SimTimeOverflow));
    assert_eq!(SimTimeNs(-1) - SimTimeNs(i64::MAX), Ok(SimDurationNs(i64::MIN)));
    assert_eq!(UtcInstant(-5) + SimDurationNs(9), Ok(UtcInstant(4)));
    assert_eq!(TimeRefusal::SimTimeOverflow.fix(), TimeFix::NarrowDomain);
    const NS_JULIAN_YEAR: i64 = 31_557_600_000_000_000;
    assert_eq!(i64::MAX / NS_JULIAN_YEAR, 292);
    assert_eq!(i64::MIN / NS_JULIAN_YEAR, -292);
    for n in [i64::MIN, -1, 0, 1, i64::MAX] {
        assert_eq!(SimTimeNs::decode(&SimTimeNs(n).encode()), Ok(SimTimeNs(n)));
        assert_eq!(UtcInstant::decode(&UtcInstant(n).encode()), Ok(UtcInstant(n)));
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
        assert_eq!(ClockPeriod::rational_seconds(p, q), ClockPeriod::fixed(expected));
    }
    for (p, q, expected) in [
        (1, 3, TimeRefusal::NonIntegralPeriod), (1, 0, TimeRefusal::NonIntegralPeriod),
        (0, 1, TimeRefusal::NonPositivePeriod), (1, -2, TimeRefusal::NonPositivePeriod),
        (i64::MAX, 1, TimeRefusal::SimTimeOverflow),
    ] {
        assert_eq!(ClockPeriod::rational_seconds(p, q), Err(expected));
    }

    for n in [0i64, -1, i64::MIN] {
        assert_eq!(ClockDecl::fixed(name.clone(), n, SimDurationNs(0)), Err(TimeRefusal::NonPositivePeriod));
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
    *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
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
            world("refinery"), (SimTimeNs(start), SimTimeNs(end)), sample.map(SimTimeNs),
            SimTimeNs(available), SimTimeNs(recorded), None,
        );
        let utc = QuadTemporalStamp::new(
            TimeAxis::Utc, (UtcInstant(start), UtcInstant(end)), sample.map(UtcInstant),
            UtcInstant(available), UtcInstant(recorded), None,
        );
        assert_eq!(sim.is_ok(), expected, "{start} {end} {sample:?} {available} {recorded}");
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
}

#[test]
fn as_of_requires_matching_axis_and_world_and_uses_availability() {
    let record = sim_stamp("refinery-a", 5);
    assert_eq!(record.available_as_of(&sim_stamp("refinery-a", 5)), Ok(true));
    assert_eq!(record.available_as_of(&sim_stamp("refinery-a", 4)), Ok(false));
    assert_eq!(record.available_as_of(&sim_stamp("refinery-b", 8)), Err(TimeRefusal::AsOfCrossWorld));
    assert_eq!(record.available_as_of(&utc_stamp(8)), Err(TimeRefusal::AsOfAxisMismatch));
    assert_eq!(utc_stamp(8).available_as_of(&record), Err(TimeRefusal::AsOfAxisMismatch));
    assert_eq!(utc_stamp(8).available_as_of(&utc_stamp(9)), Ok(true));
    assert_eq!(utc_stamp(9).available_as_of(&utc_stamp(8)), Ok(false));
    assert_eq!(TimeRefusal::AsOfCrossWorld.fix(), TimeFix::SupplyInput { field: "as_of" });
}

#[test]
fn wire_and_constructor_reject_invalid_axes_and_orderings() {
    assert_eq!(
        QuadTemporalStamp::new(TimeAxis::Utc, (SimTimeNs(1), SimTimeNs(1)), None, SimTimeNs(1), SimTimeNs(1), None),
        Err(StampError::AxisMismatch)
    );
    assert_eq!(QuadTemporalStamp::<SimTimeNs>::decode(&utc_stamp(0).encode()), Err(TimeDecodeError::Stamp(StampError::AxisMismatch)));
    assert_eq!(QuadTemporalStamp::<UtcInstant>::decode(&sim_stamp("a",0).encode()), Err(TimeDecodeError::Stamp(StampError::AxisMismatch)));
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
        (encode(1,0,1,1), StampError::ReversedValidInterval),
        (encode(1,2,0,1), StampError::CollectedBeforeValidStart),
        (encode(1,2,2,1), StampError::AvailableBeforeCollection),
    ] {
        assert_eq!(AxisStamp::decode(&wire), Err(TimeDecodeError::Stamp(reason)));
    }
    let bytes = encode(0,0,0,0);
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
    let utc = AxisStamp::Utc(QuadTemporalStamp::new(
        TimeAxis::Utc, (UtcInstant(0), UtcInstant(1)), None, UtcInstant(-1), UtcInstant(0), None,
    ).unwrap());
    let sim = AxisStamp::Sim(QuadTemporalStamp::new(
        world("w"), (SimTimeNs(0), SimTimeNs(1)), Some(SimTimeNs(0)), SimTimeNs(2),
        SimTimeNs(3), Some(VintageId::parse("v").unwrap()),
    ).unwrap());
    for (stamp, golden) in [(utc, UTC), (sim, SIM)] {
        assert_eq!(stamp.encode(), golden);
        assert_eq!(AxisStamp::decode(golden), Ok(stamp));
    }
}
