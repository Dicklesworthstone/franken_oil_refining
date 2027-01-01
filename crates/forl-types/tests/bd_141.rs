//! BD-141: what a random draw of a sealed world is keyed by (§25.7). How the draws behave is `forl-vv`'s `bd_141_draws`.

use forl_types::{
    AxisId, AxisKey, DesignId, EquipId, IndexError, ItemId, ModeId, PeriodCode, TagId, WorldIndex,
};
use std::collections::BTreeSet;

fn design() -> DesignId {
    DesignId::parse("DESIGN-WK0-01").unwrap()
}

fn calendar(bucket: &str, item: Option<&str>) -> AxisKey {
    AxisKey::Calendar {
        bucket: PeriodCode::parse(bucket).unwrap(),
        item: item.map(|item| ItemId::parse(item).unwrap()),
    }
}

fn life(renewal: u32) -> AxisKey {
    AxisKey::Life {
        equipment: EquipId::parse("SITE-1/CDU-1/P-101A").unwrap(),
        mode: ModeId::parse("bearing").unwrap(),
        renewal,
    }
}

fn sample(tag: &str, k: u64) -> AxisKey {
    let tag = TagId::parse(tag).unwrap();
    AxisKey::Sample { tag, k }
}

fn index(axis: AxisId, key: AxisKey) -> WorldIndex {
    WorldIndex::new(design(), axis, key).unwrap()
}

#[test]
fn there_are_ten_axes_and_one_of_them_has_a_second_name() {
    let names: BTreeSet<_> = AxisId::ALL.into_iter().map(AxisId::token).collect();
    assert_eq!(names.len(), 10);
    for axis in AxisId::ALL {
        assert_eq!(AxisId::parse(axis.token()), Ok(axis));
    }
    assert_eq!(AxisId::parse("carrier"), Ok(AxisId::Logistics));
    // A price that an arm's own volumes move is worked out in that arm, so it is no axis.
    for text in [
        "",
        "Carrier",
        "carriers",
        "logistic",
        "market",
        "prices",
        "endogenous_prices",
    ] {
        let error = AxisId::parse(text).unwrap_err();
        let said = (error.kind, error.input.as_str(), error.code, error.subcase);
        assert_eq!(said, ("AxisId", text, 511, "strict_string_parse"));
    }
}

#[test]
fn an_axis_has_keys_of_its_own_kind_only() {
    for axis in AxisId::ALL {
        let made = [calendar("D:2027-03-14", Some("a")), life(0), sample("a", 0)]
            .map(|key| WorldIndex::new(design(), axis, key).map(|index| index.axis()));
        let mut expected = [(); 3].map(|()| Err(IndexError::Kind(axis)));
        let fits = match axis {
            AxisId::Equipment => 1,
            AxisId::Instruments => 2,
            _ => 0,
        };
        expected[fits] = Ok(axis);
        assert_eq!(made, expected);
    }
}

#[test]
fn a_market_is_drawn_by_the_day_and_a_crude_lot_by_its_name() {
    let new = |axis, key| WorldIndex::new(design(), axis, key).map(|_| ());
    for bucket in ["M:2027-03", "Q:2027Q1", "RFS-CY:2027"] {
        let error = IndexError::NotADay(PeriodCode::parse(bucket).unwrap());
        let key = || calendar(bucket, Some("brent"));
        assert_eq!(new(AxisId::MarketShocks, key()), Err(error));
        assert_eq!(new(AxisId::Macro, key()), Ok(()));
    }
    let nameless = || calendar("M:2027-03", None);
    assert_eq!(new(AxisId::CrudeLots, nameless()), Err(IndexError::NoLot));
    assert_eq!(new(AxisId::Weather, nameless()), Ok(()));
}

#[test]
fn no_two_keys_have_the_same_bytes() {
    let mut keys = vec![
        index(AxisId::Equipment, life(0)),
        index(AxisId::Equipment, life(1)),
        index(AxisId::Instruments, sample("a", 0)),
        index(AxisId::Instruments, sample("a", 1)),
        index(AxisId::Instruments, sample("b", 0)),
    ];
    for axis in [AxisId::Weather, AxisId::Demand] {
        for bucket in ["D:2027-03-01", "D:2027-03-02", "M:2027-03"] {
            for item in [None, Some("a"), Some("b")] {
                keys.push(index(axis, calendar(bucket, item)));
            }
        }
    }
    let other = DesignId::parse("DESIGN-WK0-02").unwrap();
    keys.push(WorldIndex::new(other, AxisId::Equipment, life(0)).unwrap());
    for (equipment, mode) in [("P-101A", "bearing"), ("SITE-1/CDU-1/P-101A", "seal")] {
        let equipment = EquipId::parse(equipment).unwrap();
        let mode = ModeId::parse(mode).unwrap();
        let renewal = 0;
        let key = AxisKey::Life {
            equipment,
            mode,
            renewal,
        };
        keys.push(index(AxisId::Equipment, key));
    }
    let bytes: BTreeSet<_> = keys.iter().map(WorldIndex::encode).collect();
    assert_eq!(bytes.len(), keys.len());
}

/// The bytes that every machine has to give, worked out by hand: each part after its length.
#[test]
fn a_key_has_the_same_bytes_on_every_machine() {
    let part = |text: &str| [&[text.len() as u8], text.as_bytes()].concat();
    let number = |bytes: &[u8]| [&[bytes.len() as u8], bytes].concat();
    let parts = |texts: &[&str]| -> Vec<u8> { texts.iter().flat_map(|text| part(text)).collect() };
    let market = index(
        AxisId::MarketShocks,
        calendar("D:2027-03-14", Some("brent")),
    );
    let expected = [
        "DESIGN-WK0-01",
        "market_shocks",
        "Calendar",
        "D:2027-03-14",
        "brent",
    ];
    assert_eq!(market.encode(), parts(&expected));
    let macro_ = index(AxisId::Macro, calendar("Q:2027Q1", None));
    let expected = ["DESIGN-WK0-01", "macro", "Calendar", "Q:2027Q1", ""];
    assert_eq!(macro_.encode(), parts(&expected));
    let bearing = index(AxisId::Equipment, life(258));
    let expected = [
        "DESIGN-WK0-01",
        "equipment",
        "Life",
        "SITE-1/CDU-1/P-101A",
        "bearing",
    ];
    let expected = [parts(&expected), number(&[2, 1, 0, 0])].concat();
    assert_eq!(bearing.encode(), expected);
    let level = index(AxisId::Instruments, sample("TK-101/level", 1 << 40));
    let expected = ["DESIGN-WK0-01", "instruments", "Sample", "TK-101/level"];
    let expected = [parts(&expected), number(&[0, 0, 0, 0, 0, 1, 0, 0])].concat();
    assert_eq!(level.encode(), expected);
}

#[test]
fn a_repair_begins_a_life_and_the_count_never_begins_again() {
    let first = index(AxisId::Equipment, life(0));
    let second = first.next_life().unwrap();
    assert_eq!(second, index(AxisId::Equipment, life(1)));
    let last = index(AxisId::Equipment, life(u32::MAX));
    assert_eq!(last.next_life(), Err(IndexError::NoNextLife));
    let weather = index(AxisId::Weather, calendar("D:2027-03-14", None));
    assert_eq!(weather.next_life(), Err(IndexError::NoNextLife));
    assert_eq!(
        (weather.design(), weather.axis()),
        (&design(), AxisId::Weather)
    );
    assert_eq!(weather.key(), &calendar("D:2027-03-14", None));
}

#[test]
fn a_machine_may_stand_in_its_unit_but_no_part_of_its_name_is_empty() {
    for text in ["P-101A", "SITE-1/CDU-1/P-101A", "a:b.c_d/e"] {
        assert_eq!(EquipId::parse(text).unwrap().as_str(), text);
        assert_eq!(ItemId::parse(text).unwrap().as_str(), text);
        assert_eq!(TagId::parse(text).unwrap().as_str(), text);
    }
    for text in ["", "/", "a/", "/a", "a//b", "a b", "a/-b", "é"] {
        assert_eq!(EquipId::parse(text).unwrap_err().code, 511, "{text}");
    }
    assert!(ModeId::parse("bearing").is_ok() && ModeId::parse("a/b").is_err());
}
