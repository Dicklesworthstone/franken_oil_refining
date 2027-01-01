#![cfg(feature = "domain-types")]

use forl_types::{IdCell, LineupId, MovementId, PartyId, SegClassId, TankId, TicketId, UnitId};

#[test]
fn tank_identity_keeps_source_spelling_and_requires_a_tank_endpoint() {
    let tank = TankId::parse("SITE-000042/TK-0007").unwrap();
    assert_eq!(tank.as_str(), "SITE-000042/TK-0007");
    assert_eq!(TankId::decode(&tank.encode()).unwrap(), tank);
    for text in [
        "SITE-000042/CDU-7",
        "SITE-000042/tk-7",
        "SITE-000042/TK-",
        "SITE-000042/TK--1",
        "SITE-000042/TK-1/extra",
        "/TK-1",
        "SITE-000042/TK-1 ",
    ] {
        assert_eq!(TankId::parse(text).unwrap_err().code, 511, "{text}");
    }
    let error = TankId::from_cell(IdCell::Integer(7)).unwrap_err();
    assert_eq!(error.subcase, "strict_string_parse");
    assert_eq!(error.raised_by(), "forl-types");
}

#[test]
fn tank_and_unit_records_are_not_interchangeable() {
    let tank = TankId::parse("site/TK-1").unwrap();
    let unit = UnitId::parse("site/TK-1").unwrap();
    assert_ne!(tank.encode(), unit.encode());
    assert_eq!(TankId::decode(&unit.encode()).unwrap_err().code(), 902);
    assert_eq!(UnitId::decode(&tank.encode()).unwrap_err().code(), 902);
}

#[test]
fn segregation_keys_are_strict_strings_and_roundtrip_without_normalizing() {
    let class = SegClassId::parse("SEG:clean-distillate.v1").unwrap();
    assert_eq!(SegClassId::decode(&class.encode()).unwrap(), class);
    for text in ["", " clean", "clean ", "clean/diesel", "clean+diesel"] {
        assert_eq!(SegClassId::parse(text).unwrap_err().code, 511);
    }
    assert!(SegClassId::from_cell(IdCell::Float(1.0)).is_err());
    assert!(SegClassId::decode(&TankId::parse("site/TK-1").unwrap().encode()).is_err());
}

/// The names in a movement ledger (section 20.5). A move may stand below another one, such as the draws of a blend, and a party has one written form.
#[test]
fn a_movement_its_papers_and_its_parties_have_strict_names() {
    let movement = MovementId::parse("2027-01-01/blend-3/b").unwrap();
    assert_eq!(MovementId::decode(&movement.encode()).unwrap(), movement);
    let party = PartyId::parse("PTY-000017").unwrap();
    assert_eq!(PartyId::decode(&party.encode()).unwrap(), party);
    for text in ["PTY-17", "PTY-0000017", "pty-000017", "PTY-00001x", "acme"] {
        assert_eq!(PartyId::parse(text).unwrap_err().code, 511, "{text}");
    }
    for text in ["", "/", "a//b", "a b"] {
        assert_eq!(MovementId::parse(text).unwrap_err().code, 511, "{text}");
    }
    // Two kinds of names with the same text are two records.
    let (ticket, lineup) = (TicketId::parse("A-1"), LineupId::parse("A-1"));
    assert_ne!(ticket.unwrap().encode(), lineup.unwrap().encode());
}
