//! BD-111: a unit's card comes from `registries/unit_cards.toml`, and its reactions balance or it does not load.

use forl_registry::schemas::{UNIT_KINDS, UNIT_SERVICES};
use forl_stream::energy::EnthalpyReferenceId;
use forl_types::Digest32;
use forl_unitops::cards::{UnitCardError, UnitCards};
use forl_unitops::kind::{HeaderKind, HtService, LubeService, ServiceTag, UnitKind};

const TABLE: &str = include_str!("../../../registries/unit_cards.toml");
const TUBES: &str = "card:smr:l2:xu-froment-tubes@1.0.0";
const SHIFT: &str = "card:smr:l1:shift-beds-at-equilibrium@1.0.0";

#[test]
fn the_registry_and_this_crate_know_the_same_kinds_and_services() {
    let kinds: Vec<_> = UnitKind::ALL.iter().map(|kind| kind.as_str()).collect();
    assert_eq!(kinds.join(" "), UNIT_KINDS);
    let names = [
        HtService::ALL.iter().map(|one| one.as_str()).collect(),
        LubeService::ALL.iter().map(|one| one.as_str()).collect(),
        HeaderKind::ALL
            .iter()
            .map(|one| one.as_str())
            .collect::<Vec<_>>(),
    ];
    for ((kind, known), names) in UNIT_SERVICES.iter().zip(names) {
        assert_eq!(names.join(" "), *known, "{kind}");
    }
}

#[test]
fn every_card_loads_with_its_kind_its_service_and_its_reactions() {
    let cards = UnitCards::load(TABLE.as_bytes()).unwrap();
    for card in cards.all() {
        assert_eq!(UnitKind::of_card(&card.card().id), Some(card.kind()));
        assert_eq!(*card.card(), card.row().card());
        assert_eq!(card.reactions().is_some(), card.row().proof.is_some());
        if let Some(tag) = card.service() {
            assert_eq!(tag.kind(), card.kind());
        }
    }
    let of = |id| cards.get(id).unwrap();
    let diesel = of("card:ht:l1:diesel-bed-warmed-by-its-reactions@1.0.0");
    assert_eq!(diesel.service(), Some(ServiceTag::Ht(HtService::Diesel)));
    let header = of("card:header:l1:hydrogen-by-priority@1.0.0");
    assert_eq!(header.service(), Some(ServiceTag::Header(HeaderKind::H2)));
    let [tubes, shift] = [TUBES, SHIFT].map(|id| of(id).reactions().unwrap());
    assert_eq!((tubes.reactions().len(), shift.reactions().len()), (2, 1));
    // The proof names its card, so it cannot be copied from one row to another.
    assert_ne!(tubes.proof(), shift.proof());
    assert_eq!(tubes.card(), of(TUBES).card());

    let none = cards.get("card:smr:l2:xu-froment-tubes@2.0.0").unwrap_err();
    assert!(matches!(none, UnitCardError::Unknown(_)));
    assert_eq!((none.refusal_code(), none.subcase()), (None, None));
}

/// Criteria 7 and 9: no part of this crate says what forl-balance and forl-registry have to say.
#[test]
fn reactions_that_do_not_balance_and_a_wrong_proof_refuse_the_whole_table() {
    let shift = "shift = \"CO + H2O -> CO2 + H2\"";
    assert_eq!(TABLE.matches(shift).count(), 1);
    let worse = TABLE.replace(shift, "shift = \"CO + H2O -> CO2 + 2 H2\"");
    let error = UnitCards::load(worse.as_bytes()).unwrap_err();
    assert_eq!(error.refusal_code(), Some(102));
    assert_eq!(error.subcase(), Some("reaction_matrix_not_conserving"));
    assert!(error.to_string().starts_with(SHIFT), "{error}");

    // It balances, but it is not what the proof was made for.
    let twice = TABLE.replace(shift, "shift = \"2 CO + 2 H2O -> 2 CO2 + 2 H2\"");
    let error = UnitCards::load(twice.as_bytes()).unwrap_err();
    assert_eq!(error.refusal_code(), Some(902));
    assert_eq!(error.subcase(), Some("registry_load_rejected"));
    let UnitCardError::Registry(said) = error else {
        panic!("{error}")
    };
    assert_eq!((said.lint_id(), &*said.row), ("unit_cards/proof", SHIFT));
    let refusal = said.refusal().unwrap().unwrap();
    assert_eq!(refusal.raised_by(), "forl-registry");
}

#[test]
fn a_network_that_counts_from_another_zero_gets_no_card() {
    let cards = UnitCards::load(TABLE.as_bytes()).unwrap();
    let card = cards.get(TUBES).unwrap();
    let zero = EnthalpyReferenceId(Digest32::of("test", b"zero"));
    let taken = card.energy("elements-298k15", zero).unwrap();
    assert_eq!((taken.unit_card(), taken.reference()), (card.card(), zero));
    assert_eq!(taken.max_abs_residual_j(), 0);
    let error = card.energy("steam-tables", zero).unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(error.subcase(), Some("energy_reference_mismatch"));
}
