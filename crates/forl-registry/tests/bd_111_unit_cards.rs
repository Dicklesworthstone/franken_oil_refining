//! BD-111: the table of unit cards refuses a row that leaves something out, and a card's digest binds all that its row says.

use forl_registry::schemas::{LeverCredit, UnitCardRows, UnitCardTable};
use forl_registry::{ErrorKind, Milestone, REGISTRY_LOAD_REJECTED, RegistryError, hydrate};
use std::collections::BTreeSet;

const TABLE: &str = include_str!("../../../registries/unit_cards.toml");

/// A table of two, one with reactions.
const SMALL: &str = r#"
schema_version = 1

[[card]]
id = "card:smr:l1:shift@1.0.0"
model = "A shift bed"
energy_ref = "elements-298k15"
rests_on = ["a-plant"]
species = { CO = "CO", CO2 = "CO2", H2 = "H2", H2O = "H2O" }
reactions = { shift = "CO + H2O -> CO2 + H2" }
proof = "blake3:1111111111111111111111111111111111111111111111111111111111111111"

[[card]]
id = "card:ht:l1:bed@1.0.0"
service = "diesel"
model = "A bed"
energy_ref = "elements-298k15"
rests_on = []
assumed = "Everything"
"#;

fn load(text: &str) -> Result<UnitCardRows, RegistryError> {
    hydrate::<UnitCardTable>(Milestone::M1, text.as_bytes())
}

#[test]
fn the_table_loads_from_m1_on_and_no_two_cards_are_alike() {
    let cards = load(TABLE).unwrap().cards;
    let digests: BTreeSet<_> = cards.iter().map(|one| one.card().digest).collect();
    assert_eq!(digests.len(), cards.len());
    for card in &cards {
        println!("{} blake3:{}", card.id.as_str(), card.card().digest);
    }
    let early = hydrate::<UnitCardTable>(Milestone::M0, TABLE.as_bytes()).unwrap_err();
    assert!(matches!(early.kind, ErrorKind::NotInstalled { .. }));
}

#[test]
fn an_equation_is_read_with_its_numbers_and_signs() {
    let text = SMALL.replace(
        "CO + H2O -> CO2 + H2\"",
        "3 CO + H2O -> CO2 + 12 H2\"", // It balances nothing, which is not this crate's to say.
    );
    let cards = load(&text).unwrap().cards;
    let row = &cards[0];
    let read = row.reactions[0].coefficients.iter();
    let read: Vec<_> = read.map(|(name, n)| (name.as_str(), *n)).collect();
    assert_eq!(read, [("CO", -3), ("CO2", 1), ("H2", 12), ("H2O", -1)]);
    let atoms: Vec<_> = row.species.values().cloned().collect();
    assert_eq!(
        atoms,
        [
            vec![(6, 1), (8, 1)],
            vec![(6, 1), (8, 2)],
            vec![(1, 2)],
            vec![(1, 2), (8, 1)]
        ]
    );
    assert_eq!((row.kind, row.service), ("smr", None));
    assert_eq!((cards[1].kind, cards[1].service), ("ht", Some("diesel")));
}

#[test]
fn a_row_that_leaves_something_out_is_refused() {
    let smr = "card:smr:l1:shift@1.0.0";
    let ht = "card:ht:l1:bed@1.0.0";
    let diesel = "service = \"diesel\"\n";
    let reactions = "reactions = { shift = \"CO + H2O -> CO2 + H2\" }\n";
    let proof =
        "proof = \"blake3:1111111111111111111111111111111111111111111111111111111111111111\"\n";
    let zero = "model = \"A bed\"\nenergy_ref = \"elements-298k15\"\n";
    for (old, new, lint, row) in [
        // §16.2.1: the kind is one of the 25, and three of them say what they work on.
        (
            "card:ht:l1:bed",
            "card:heater:l1:bed",
            "unit_cards/kind",
            "card:heater:l1:bed@1.0.0",
        ),
        (
            "card:ht:l1:bed",
            "card:ht:l9:bed",
            "registry/bad-id",
            "card:ht:l9:bed@1.0.0",
        ),
        (diesel, "", "unit_cards/service", ht),
        (diesel, "service = \"asphalt\"\n", "unit_cards/service", ht),
        (
            "model = \"A shift bed\"\n",
            "model = \"A shift bed\"\nservice = \"diesel\"\n",
            "unit_cards/service",
            smr,
        ),
        // §55.3: a card without the zero of its heats.
        (zero, "model = \"A bed\"\n", "registry/missing-field", ht),
        ("assumed = \"Everything\"\n", "", "unit_cards/unsourced", ht),
        (
            "assumed = \"Everything\"\n",
            "assumed = \" \"\n",
            "unit_cards/unsourced",
            ht,
        ),
        (
            "[\"a-plant\"]",
            "[\"a-plant\", \"\"]",
            "unit_cards/unsourced",
            smr,
        ),
        // Equations and formulas that say nothing, or two things.
        ("CO + H2O ->", "CO + 1 H2O ->", "unit_cards/equation", smr),
        ("CO + H2O ->", "CO + 0 H2O ->", "unit_cards/equation", smr),
        (
            "CO + H2O ->",
            "CO + H2O + CO ->",
            "unit_cards/equation",
            smr,
        ),
        ("CO + H2O ->", "CO+H2O ->", "unit_cards/equation", smr),
        ("-> CO2 + H2\"", "= CO2 + H2\"", "unit_cards/equation", smr),
        ("-> CO2 + H2\"", "-> CO2 + CO\"", "unit_cards/equation", smr),
        ("H2O = \"H2O\"", "H2O = \"H2X\"", "unit_cards/equation", smr),
        ("H2O = \"H2O\"", "H2O = \"HOH\"", "unit_cards/equation", smr),
        (
            "H2O = \"H2O\"",
            "H2O = \"H02O\"",
            "unit_cards/equation",
            smr,
        ),
        ("H2O = \"H2O\"", "H2O = \"\"", "unit_cards/equation", smr),
        (
            "H2O = \"H2O\"",
            "H2O = \"H2O\", N2 = \"N2\"",
            "unit_cards/equation",
            smr,
        ),
        (", H2O = \"H2O\"", "", "unit_cards/equation", smr),
        // Reactions and the digest of their balance stand together.
        (proof, "", "unit_cards/proof", smr),
        (
            "assumed = \"Everything\"\n",
            &format!("assumed = \"Everything\"\n{proof}")[..],
            "unit_cards/proof",
            ht,
        ),
        (reactions, "", "unit_cards/proof", smr),
        (ht, smr, "unit_cards/service", smr),
        (
            &format!("{ht}\"\n{diesel}")[..],
            &format!("{smr}\"\n")[..],
            "unit_cards/id",
            smr,
        ),
    ] {
        assert_eq!(SMALL.matches(old).count(), 1, "{old}");
        let error = load(&SMALL.replace(old, new)).unwrap_err();
        assert_eq!((error.lint_id(), error.row.as_str()), (lint, row), "{new}");
        let refusal = error.refusal().unwrap().unwrap();
        assert_eq!((refusal.code().value(), refusal.exit().value()), (902, 5));
        assert_eq!(refusal.subcase(), Some(REGISTRY_LOAD_REJECTED), "{new}");
    }
}

#[test]
fn a_card_s_digest_binds_all_that_its_row_says_but_the_proof() {
    let digest = |text: &str| load(text).unwrap().cards[0].card().digest;
    let usual = digest(SMALL);
    for (old, new) in [
        ("shift@1.0.0", "shift@1.0.1"),
        ("A shift bed", "A shift bed of iron"),
        ("rests_on = [\"a-plant\"]", "rests_on = [\"another\"]"),
        (
            "rests_on = [\"a-plant\"]",
            "rests_on = [\"a-plant\"]\nassumed = \"Steady\"",
        ),
        ("{ shift =", "{ water-gas ="),
        ("CO + H2O -> CO2 + H2\"", "2 CO + H2O -> CO2 + H2\""),
        ("CO2 = \"CO2\"", "CO2 = \"CO3\""),
    ] {
        assert_eq!(SMALL.matches(old).count(), 1, "{old}");
        assert_ne!(digest(&SMALL.replace(old, new)), usual, "{new}");
    }
    let second = |text: &str| load(text).unwrap().cards[1].card().digest;
    assert_ne!(second(SMALL), second(&SMALL.replace("diesel", "kero")));
    let energy = SMALL.replacen("elements-298k15", "steam-tables", 1);
    assert_ne!(digest(&energy), usual);
    assert_eq!(digest(&SMALL.replace("blake3:1111", "blake3:2222")), usual);
}

/// BD-119: a vector of level 0 is a unit itself, or it is what a planner has of a unit that runs by a deeper model. The row says which.
#[test]
fn a_planner_s_card_names_the_card_by_which_its_unit_runs() {
    let id = "card:ht:l0:vector@1.0.0";
    let bed = "card:ht:l1:bed@1.0.0";
    let with = |truth: &str| {
        format!(
            "{SMALL}\n[[card]]\nid = \"{id}\"\nservice = \"diesel\"\nmodel = \"A vector\"\n\
             energy_ref = \"elements-298k15\"\nrests_on = []\nassumed = \"Two hours\"\n{truth}"
        )
    };
    let plain = load(&with("")).unwrap().cards;
    let told = load(&with(&format!("truth = \"{bed}\"\n"))).unwrap().cards;
    for (rows, rung, credit) in [
        (&plain, "l0", LeverCredit::DecisionOnly),
        (&told, "l1", LeverCredit::Full),
    ] {
        let row = &rows[2];
        assert_eq!((row.id.as_str(), row.truth_rung()), (id, rung));
        assert_eq!(row.credit(), credit);
        assert_eq!(
            (rows[1].truth_rung(), rows[1].credit()),
            ("l1", LeverCredit::Full)
        );
    }
    assert_ne!(plain[2].card().digest, told[2].card().digest);

    let shift = "card:smr:l1:shift@1.0.0";
    let kerosene = with(&format!("truth = \"{bed}\"\n"));
    let (front, back) = kerosene.rsplit_once("diesel").unwrap();
    for (text, row) in [
        // No card at all, one of no table, of another kind, and of the same level.
        (with("truth = \"the bed\"\n"), id),
        (with("truth = \"card:ht:l1:tube@1.0.0\"\n"), id),
        (with(&format!("truth = \"{shift}\"\n")), id),
        (with(&format!("truth = \"{id}\"\n")), id),
        // A bed for another oil.
        (format!("{front}kero{back}"), id),
        // A deeper card that names one.
        (format!("{SMALL}truth = \"{bed}\"\n"), bed),
    ] {
        let error = load(&text).unwrap_err();
        let found = (error.lint_id(), error.row.as_str());
        assert_eq!(found, ("unit_cards/truth", row), "{text}");
    }
}

#[test]
fn a_proof_is_held_against_the_one_worked_out_again() {
    let row = load(SMALL).unwrap().cards.remove(0);
    row.confirm(row.proof.unwrap()).unwrap();
    let error = row.confirm(row.card().digest).unwrap_err();
    assert_eq!(error.lint_id(), "unit_cards/proof");
    assert!(error.detail.contains(&row.card().digest.to_string()));
}
