//! BD-111: a limit that a unit checks is the one that it tells of.

use forl_gym_contract::canon::Canon;
use forl_gym_contract::{DualRange, KnowledgeRef, ModelRef, SeatRole};
use forl_qty::{
    Amount, Capacity, CapacityBasis, CapacityDenominator, CapacityStatus, MeasureUnitId, NoBasis,
    Quantity, TemperatureDim,
};
use forl_types::{Digest32, SimDurationNs, SimTimeNs, UnitCardId};
use forl_unitops::kind::{HeaderKind, HtService, LubeService, ServiceTag, UnitKind};
use forl_unitops::network::limits::{End, LimitUse, Origin, check_all};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{PassportId, UnitId};
use forl_unitops::passport::{ConstraintPassport, HorizonSegment, Value};

fn limit(value: f64, supported: [f64; 2]) -> LimitUse {
    LimitUse::new(
        Origin::Physical,
        "some-limit",
        "some value",
        value,
        supported,
    )
}

fn near(room: f64, expected: f64) {
    assert!((room - expected).abs() < 1e-12, "{room} is not {expected}");
}

#[test]
fn room_is_one_in_the_middle_none_at_an_end_and_less_beyond() {
    let range = [750.0, 800.0];
    for (value, room, end) in [
        (775.0, 1.0, End::High),
        (790.0, 0.4, End::High),
        (760.0, 0.4, End::Low),
        (800.0, 0.0, End::High),
        (750.0, 0.0, End::Low),
        (805.0, -0.2, End::High),
        (745.0, -0.2, End::Low),
    ] {
        let one = limit(value, range);
        near(one.room(), room);
        assert_eq!(one.end(), Some(end), "{value}");
        assert_eq!(one.holds(), room >= 0.0, "{value}");
    }
}

#[test]
fn one_end_is_measured_by_itself_and_a_low_end_of_zero_is_none() {
    // At most 100, whether the quantity can be negative or not.
    for low in [0.0, f64::NEG_INFINITY] {
        near(limit(90.0, [low, 100.0]).room(), 0.1);
        near(limit(0.0, [low, 100.0]).room(), 1.0);
        assert_eq!(limit(0.0, [low, 100.0]).end(), Some(End::High));
    }
    // At most 100 taken away, from a unit that can take up nothing.
    near(limit(-90.0, [-100.0, 0.0]).room(), 0.1);
    near(limit(0.0, [-100.0, 0.0]).room(), 1.0);
    assert_eq!(limit(0.0, [-100.0, 0.0]).end(), Some(End::Low));
    assert!(!limit(1.0, [-100.0, 0.0]).holds());
    // A quantity below nothing is refused all the same.
    assert!(!limit(-1.0, [0.0, 100.0]).holds());
    // At least 200, whichever way a law writes that there is no other end.
    for high in [f64::INFINITY, f64::MAX] {
        near(limit(210.0, [200.0, high]).room(), 0.05);
        near(limit(1e9, [200.0, high]).room(), 1.0);
        assert_eq!(limit(1e9, [200.0, high]).end(), Some(End::Low));
    }
    let free = limit(5.0, [f64::NEG_INFINITY, f64::INFINITY]);
    near(free.room(), 1.0);
    assert_eq!(free.end(), None);
    // A range of one point leaves nothing.
    near(limit(3.0, [3.0, 3.0]).room(), 0.0);
    near(limit(3.5, [3.0, 3.0]).room(), -1.0);
}

#[test]
fn a_heat_is_checked_to_the_joule_and_a_prescribed_one_is_no_limit() {
    assert_eq!(LimitUse::heat_duty(0, [0, 0]), Ok(None));
    assert_eq!(LimitUse::heat_duty(1, [0, 0]), Err([0, 0]));
    assert_eq!(LimitUse::heat_duty(-11, [-10, 10]), Err([-10, 10]));
    near(
        LimitUse::heat_duty(-5, [-10, 10]).unwrap().unwrap().room(),
        0.5,
    );
    // The smallest and the largest number say that there is no end.
    assert_eq!(LimitUse::heat_duty(5, [i64::MIN, i64::MAX]), Ok(None));
    let gives = LimitUse::heat_duty(-90, [-100, i64::MAX]).unwrap().unwrap();
    near(gives.room(), 0.1);
    let takes = LimitUse::heat_duty(-90, [i64::MIN, 10]).unwrap().unwrap();
    assert_eq!((takes.end(), takes.room()), (Some(End::High), 1.0));
    // Two numbers that no f64 tells apart.
    let most = 1 << 60;
    assert!(
        LimitUse::heat_duty(most, [0, most])
            .unwrap()
            .unwrap()
            .holds()
    );
    assert_eq!(LimitUse::heat_duty(most + 1, [0, most]), Err([0, most]));
}

#[test]
fn what_is_no_number_never_holds() {
    let none = limit(f64::NAN, [0.0, 1.0]);
    assert!(none.room().is_nan() && !none.holds());
    assert!(none.check().is_err());
}

#[test]
fn the_nearest_of_several_values_is_the_one_that_is_told() {
    let trays = [300.0, 500.0, 655.0, 400.0];
    let told = LimitUse::nearest(
        Origin::ModelAssumption,
        "tray",
        "tray (K)",
        trays,
        [273.15, 672.04],
    );
    assert_eq!(told.unwrap().value(), 655.0);
    let none = LimitUse::nearest(Origin::ModelAssumption, "tray", "tray (K)", [], [0.0, 1.0]);
    assert_eq!(none, None);
}

#[test]
fn the_first_value_outside_refuses_with_its_name_and_its_range() {
    let all = || {
        [
            limit(1.0, [0.0, 2.0]),
            limit(7.0, [2.0, 6.0]),
            limit(9.0, [0.0, 1.0]),
        ]
    };
    let refusal = check_all(all()).unwrap_err();
    assert_eq!(
        refusal,
        ModelError::OutsideRange {
            variable: "some value",
            value: 7.0,
            supported: [2.0, 6.0],
        }
    );
    assert_eq!(refusal.refusal_code(), Some(106));
    let [first, ..] = all();
    assert_eq!(check_all([first.clone()]).unwrap(), [first]);
}

/// §16.2.7: `PP-<site>-<unit>-<name>`. A plant without a number has no passports, and no id is made up for it.
#[test]
fn a_passport_names_site_unit_and_limit() {
    let unit = UnitId::parse("SITE-000227/FCC-1").unwrap();
    let one = limit(1.0, [0.0, 2.0]);
    let id = one.passport(&unit).unwrap();
    assert_eq!(id.as_str(), "PP-SITE-000227-FCC-1-some-limit");
    assert_eq!(
        one.passport(&UnitId::parse("refinery/FCC-1").unwrap()),
        None
    );

    let given = PassportId::parse("PP-SITE-000001-H2-1-supply").unwrap();
    let named = one.with_passport(given.clone());
    assert_eq!(named.given(), Some(&given));
    assert_eq!(named.passport(&unit), Some(given));
}

#[test]
fn an_origin_has_the_plans_name() {
    let names = Origin::ALL.map(Origin::as_str);
    assert_eq!(names, ["Physical", "Contract", "Permit", "ModelAssumption"]);
}

/// The plan's own list (§16.2.1), in its order and with its words.
#[test]
fn there_are_exactly_the_25_kinds_of_the_plan() {
    let plan = "Cdu Vdu Desalter GasPlant Fcc Hcu Ht Reformer Isom Alky Poly Coker Visb Sda Smr Psa Sru Tgtu Amine Sws \
                Lube AsphaltBlow Tank Header Flare";
    let named: Vec<_> = UnitKind::ALL
        .iter()
        .map(|kind| format!("{kind:?}"))
        .collect();
    assert_eq!(named.join(" "), plan);
    assert_eq!(named.len(), 25);
    for &kind in UnitKind::ALL {
        assert_eq!(kind.as_str(), format!("{kind:?}").to_ascii_lowercase());
        assert_eq!(UnitKind::parse(kind.as_str()), Some(kind));
        let card = UnitCardId::parse(&format!("card:{}:l1:some-law@1.0.0", kind.as_str())).unwrap();
        assert_eq!(UnitKind::of_card(&card), Some(kind));
        let id = format!("SITE-000227/{}-1", kind.as_str().to_ascii_uppercase());
        assert_eq!(
            UnitKind::of_unit(&UnitId::parse(&id).unwrap()),
            Some(kind),
            "{id}"
        );
    }
    let splitter = UnitCardId::parse("card:splitter:l0:fixed@1.0.0").unwrap();
    assert_eq!(UnitKind::of_card(&splitter), None);
    let plant = UnitId::parse("SITE-000227/HYDROTREATER-1").unwrap();
    assert_eq!(UnitKind::of_unit(&plant), None, "the id says HT");
}

#[test]
fn a_service_is_a_tag_beside_one_kind() {
    let words = |all: Vec<String>| all.join(" ");
    let ht = HtService::ALL.iter().map(|one| format!("{one:?}"));
    assert_eq!(
        words(ht.collect()),
        "Naphtha FccGasoline Kero Diesel Vgo Resid"
    );
    let lube = LubeService::ALL.iter().map(|one| format!("{one:?}"));
    assert_eq!(
        words(lube.collect()),
        "Extraction SolventDewax HydroDewax Hydrofinish"
    );
    let header = HeaderKind::ALL.iter().map(|one| format!("{one:?}"));
    assert_eq!(
        words(header.collect()),
        "H2 FuelGas SteamHp SteamMp SteamLp Bfw Condensate CoolingWater Power Wastewater"
    );
    assert_eq!(ServiceTag::Ht(HtService::Vgo).kind(), UnitKind::Ht);
    assert_eq!(
        ServiceTag::Lube(LubeService::Extraction).kind(),
        UnitKind::Lube
    );
    assert_eq!(ServiceTag::Header(HeaderKind::H2).kind(), UnitKind::Header);
}

const DAY_NS: i64 = 86_400_000_000_000;

fn day(n: i64) -> SimTimeNs {
    SimTimeNs(n * DAY_NS)
}

fn evidence(n: u8) -> KnowledgeRef {
    KnowledgeRef(Digest32::from_bytes([n; 32]))
}

/// So many thousand barrels on a day on which the unit runs, as its builder wrote.
fn nameplate(thousand_barrels: i128) -> Value {
    let stream_day = CapacityDenominator::StreamDay;
    let basis = CapacityBasis::new(stream_day, CapacityStatus::Nameplate, None).unwrap();
    let per_day = Amount::new(thousand_barrels * 1_000_000_000);
    Value::from(&Capacity::new(per_day, basis).unwrap())
}

fn crude_tower() -> ConstraintPassport {
    let ahead = |start, end, thousand_barrels, by| HorizonSegment {
        start: day(start),
        end: day(end),
        value: nameplate(thousand_barrels),
        evidence: evidence(by),
    };
    ConstraintPassport {
        id: PassportId::parse("PP-SITE-000227-CDU-1-nameplate").unwrap(),
        origin: Origin::Physical,
        owner: SeatRole::UnitEngineer,
        value: nameplate(100),
        schedule: Some(vec![ahead(45, 81, 0, 2), ahead(81, 90, 60, 3)]),
        evidence: evidence(1),
        verified_at: day(10),
        staleness_budget_ns: SimDurationNs(7 * DAY_NS),
        consumers: vec![ModelRef(Digest32::from_bytes([9; 32]))],
        dual: DualRange::new(0.8, 2.3, true),
    }
}

/// §42.4's list, and every field is in the bytes: a passport that differs in one of them has other bytes.
#[test]
fn a_passport_has_the_plans_fields_and_each_is_in_its_bytes() {
    assert_eq!(
        ConstraintPassport::FIELDS.join(" "),
        "id origin owner value schedule evidence verified_at staleness_budget_ns consumers dual"
    );
    let base = crude_tower();
    let changes: [fn(&mut ConstraintPassport); 14] = [
        |p| p.id = PassportId::parse("PP-SITE-000227-CDU-2-nameplate").unwrap(),
        |p| p.origin = Origin::Permit,
        |p| p.owner = SeatRole::Hse,
        |p| p.value = nameplate(99),
        |p| p.schedule = None,
        |p| p.schedule.as_mut().unwrap()[0].start = day(44),
        |p| p.schedule.as_mut().unwrap()[0].end = day(80),
        |p| p.schedule.as_mut().unwrap()[1].value = nameplate(61),
        |p| p.schedule.as_mut().unwrap()[1].evidence = evidence(4),
        |p| p.evidence = evidence(4),
        |p| p.verified_at = day(11),
        |p| p.staleness_budget_ns = SimDurationNs(DAY_NS),
        |p| p.consumers.clear(),
        |p| p.dual = DualRange::new(0.8, 2.3, false),
    ];
    let mut seen = vec![base.canonical_bytes()];
    for change in changes {
        let mut other = base.clone();
        change(&mut other);
        seen.push(other.canonical_bytes());
    }
    let all = seen.len();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), all);
    assert_eq!(base.canonical_bytes(), crude_tower().canonical_bytes());
}

/// E084: the prices of a degenerate program are a range and never a point.
#[test]
fn a_degenerate_dual_is_never_a_point() {
    assert_eq!(DualRange::new(1.5, 1.5, true), None);
    let one = DualRange::new(1.5, 1.5, false).unwrap();
    assert_eq!((one.lo(), one.hi(), one.degenerate()), (1.5, 1.5, false));
    let range = DualRange::new(0.8, 2.3, true).unwrap();
    assert_eq!(
        (range.lo(), range.hi(), range.degenerate()),
        (0.8, 2.3, true)
    );
    for (lo, hi) in [(2.3, 0.8), (f64::NAN, 1.0), (0.0, f64::INFINITY)] {
        assert_eq!(DualRange::new(lo, hi, false), None, "{lo} to {hi}");
    }
}

#[test]
fn a_value_keeps_its_unit_and_its_basis() {
    let capacity = nameplate(100).capacity().unwrap();
    assert_eq!(capacity.basis().per(), CapacityDenominator::StreamDay);
    assert_eq!(Value::from(&capacity), nameplate(100));

    let unit = MeasureUnitId::parse("K").unwrap();
    let kelvin = |value| Quantity::<TemperatureDim>::new(value, unit.clone(), NoBasis).unwrap();
    let value = Value::from(&kelvin(672.04));
    assert_eq!(value, Value::from(&kelvin(672.04)));
    assert_ne!(value, Value::from(&kelvin(672.03)));
    assert!(value.capacity().is_err());
}

#[test]
fn a_confirmation_grows_old_and_a_schedule_says_what_comes() {
    let passport = crude_tower();
    for (now, stale) in [(9, true), (10, false), (17, false), (18, true)] {
        assert_eq!(passport.is_stale(day(now)), stale, "day {now}");
    }
    assert!(passport.is_stale(SimTimeNs(i64::MAX)) && passport.is_stale(SimTimeNs(i64::MIN)));
    for (now, barrels, by) in [
        (44, 100, 1),
        (45, 0, 2),
        (80, 0, 2),
        (81, 60, 3),
        (90, 100, 1),
    ] {
        assert_eq!(
            passport.at(day(now)),
            (&nameplate(barrels), evidence(by)),
            "day {now}"
        );
    }
}
