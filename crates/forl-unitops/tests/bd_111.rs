//! BD-111: a limit that a unit checks is the one that it tells of.

use forl_unitops::network::limits::{End, LimitUse, Origin, check_all};
use forl_unitops::network::published::ModelError;
use forl_unitops::network::{PassportId, UnitId};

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
