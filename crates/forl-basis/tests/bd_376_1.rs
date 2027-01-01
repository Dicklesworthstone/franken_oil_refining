//! BD-376.1: one layout says what each slot of the refinery's basis is, and nothing but a molecule leaves it as one.

use ComponentKind::{AttributedLump, DefinedSpecies, Pseudocomponent, Unresolved};
use forl_basis::{
    Census, ComponentIx, ComponentKind, ComponentLayout, FixtureStoreId, IsomerClass, LayoutError,
    SpeciesCrosswalkRow, SpeciesOrigin, TbpBasisPair, TbpGrid, TbpLump, TbpSpecies,
    TbpSpeciesBinding, slot_isomer_class,
};
use forl_types::{DependencyRef, Digest32, FixKind, ReferenceKind, Refusal, SpeciesToken};

const COARSE: TbpGrid = TbpGrid::FiveDegrees;
/// The layout with the made-up cards and tokens of this file. It moves with any slot, kind, name or formula.
const PINNED: &str = "6c0f71c21807d7644c2ee85b679eef4bf1f78f6ec8eea46d705ab194f597a753";

fn name(of: &str) -> ReferenceKind {
    ReferenceKind::parse(of).unwrap()
}

fn card(of: &str) -> DependencyRef {
    DependencyRef {
        kind: name("fixture-card"),
        digest: Digest32::of("fixture", of.as_bytes()),
    }
}

fn token(slot: TbpSpecies) -> SpeciesToken {
    SpeciesToken::parse(&format!("fixture.{slot:?}")).unwrap()
}

fn layout() -> ComponentLayout {
    let species = |slot| {
        Some(TbpSpeciesBinding {
            token: token(slot),
            standard_state: name("fixture-state"),
        })
    };
    let lump = |slot| Some(card(&format!("{slot:?}")));
    let pair = TbpBasisPair::refinery(&card("assay"), species, lump).unwrap();
    pair.coarse().clone()
}

/// The row that belongs to a species.
fn row(slot: TbpSpecies) -> SpeciesCrosswalkRow {
    SpeciesCrosswalkRow {
        token: token(slot),
        origin: SpeciesOrigin::FixtureOnly {
            store: FixtureStoreId::new("bd-376-1"),
            prefix: "fixture".into(),
        },
        isomer: slot_isomer_class(slot),
        elements: slot.formula().to_vec(),
        molar_mass_ug_per_mol: 1,
        std_state: name("fixture-state"),
        cas: None,
    }
}

fn refusal(error: LayoutError) -> Refusal {
    let code = error.refusal_code().expect("a registered code");
    let said = format!("{error:?}");
    Refusal::new(code, error.subcase(), "forl-basis", said).unwrap()
}

#[test]
fn the_layout_counts_its_slots_and_its_width() {
    let layout = layout();
    let census = Census {
        species: 23,
        lumps: 6,
        cuts: 180,
        unresolved: 0,
    };
    assert_eq!(layout.census(), census);
    assert_eq!(census.slots(), layout.slots().len());
    // The plan's (180 × 18 + 6 × 9 + 23 × 2) × 8 B (§14.4).
    assert_eq!(census.dense_bytes(), 26_720);
    let one = |census: Census| census.dense_bytes();
    let none = Census::default();
    assert_eq!(one(Census { cuts: 1, ..none }), 144);
    assert_eq!(one(Census { lumps: 1, ..none }), 72);
    let unresolved = Census {
        unresolved: 1,
        ..none
    };
    assert_eq!((one(unresolved), unresolved.slots()), (72, 1));

    // Two slots each for the renewable lumps, and for the two oxygenates that were one.
    let class = |lump: TbpLump| match layout.kind(lump.slot(COARSE)) {
        Ok(AttributedLump { class, .. }) => class.as_str().to_owned(),
        other => panic!("{other:?}"),
    };
    assert_eq!(class(TbpLump::Fame), "FAME");
    assert_eq!(class(TbpLump::RenewableDiesel), "renewable-diesel");
    let atoms = |slot: TbpSpecies| layout.bind_species(slot.slot(COARSE)).unwrap().atoms;
    assert_eq!(*atoms(TbpSpecies::Mtbe), [(1, 12), (6, 5), (8, 1)]);
    assert_eq!(*atoms(TbpSpecies::Ethanol), [(1, 6), (6, 2), (8, 1)]);
    for bin in 0..180 {
        let kind = layout.kind(ComponentIx(bin)).unwrap();
        assert!(matches!(kind, Pseudocomponent { .. }), "{bin}: {kind:?}");
    }
    let digest = layout.digest().to_string();
    println!(r#"case {{"case": "layout", "digest": "{digest}"}}"#);
    assert_eq!(digest, PINNED);
}

#[test]
fn only_a_defined_species_is_a_molecule() {
    let layout = layout();
    for slot in TbpSpecies::ALL {
        assert!(layout.bind_species(slot.slot(COARSE)).is_ok(), "{slot:?}");
    }
    let unresolved = ComponentLayout::new(
        card("basis"),
        vec![(
            ComponentIx(0),
            Unresolved {
                reason: name("not-characterized"),
            },
        )],
    )
    .unwrap();
    // Coke asked for its molecule is coke made into elemental carbon.
    let lumps =
        TbpLump::ALL.map(|lump| (&layout, lump.slot(COARSE), Some("lump_bound_as_molecule")));
    let others = [
        (&layout, ComponentIx(71), None),
        (&unresolved, ComponentIx(0), None),
    ];
    for (layout, ix, subcase) in lumps.into_iter().chain(others) {
        let refusal = refusal(layout.bind_species(ix).unwrap_err());
        assert_eq!((refusal.code().value(), refusal.exit().value()), (917, 5));
        assert_eq!(refusal.key(), "pseudo_bound_as_species");
        assert_eq!(refusal.subcase(), subcase, "{ix:?}");
        let class = "attributed_lump";
        assert_eq!(refusal.fix(), &FixKind::NarrowClaim { class });
    }
    let missing = layout.bind_species(ComponentIx(209)).unwrap_err();
    assert_eq!(missing, LayoutError::MissingComponent(ComponentIx(209)));
    assert_eq!(missing.refusal_code(), None);
}

#[test]
fn a_crosswalk_row_of_another_kind_is_refused_when_it_is_bound() {
    let layout = layout();
    for slot in TbpSpecies::ALL {
        let ix = slot.slot(COARSE);
        let bound = layout.bind_row(ix, &row(slot)).unwrap();
        assert_eq!(bound, layout.bind_species(ix).unwrap());
    }
    let propane = row(TbpSpecies::Propane);
    let mut lump = propane.clone();
    lump.isomer = IsomerClass::Lump;
    let at = TbpSpecies::Propane.slot(COARSE);
    // A lump's row at a species, and a species' row at a lump and at a cut.
    for (ix, row) in [
        (at, &lump),
        (TbpLump::C4Olefins.slot(COARSE), &propane),
        (ComponentIx(71), &propane),
    ] {
        let refusal = refusal(layout.bind_row(ix, row).unwrap_err());
        assert_eq!((refusal.code().value(), refusal.exit().value()), (917, 5));
        assert_eq!(refusal.subcase(), Some("isomer_class_kind_mismatch"));
        assert_eq!(refusal.fix(), &FixKind::FixBasisMap, "{ix:?}");
    }
    // A lump's row agrees with a lump, which is no molecule all the same.
    let coke = TbpLump::Coke.slot(COARSE);
    let error = layout.bind_row(coke, &lump);
    assert_eq!(error, Err(LayoutError::LumpBoundAsMolecule(coke)));

    // The right kind and another species: by its name, its atoms, or its state.
    let mut others = [propane.clone(), propane.clone(), propane];
    others[0].token = token(TbpSpecies::Propene);
    others[1].elements[0].1 = 6;
    others[2].std_state = name("liquid");
    for other in &others {
        let error = layout.bind_row(at, other);
        assert_eq!(
            error,
            Err(LayoutError::RowOfAnotherSpecies(at)),
            "{other:?}"
        );
    }
}

/// 10,000 shuffles of the slots: each is refused, or it is the one order that the layout has.
#[test]
fn a_layout_has_one_order_and_every_kind_moves_its_digest() {
    let layout = layout();
    let build = |slots| ComponentLayout::new(layout.revision().clone(), slots);
    assert_eq!(build(layout.slots().to_vec()).unwrap(), layout);
    // Four slots, so that chance finds the right order as well. The numbers are Knuth's (MMIX).
    let few: Vec<_> = layout.slots()[178..182].to_vec();
    let ours = build(few.clone()).unwrap();
    let (mut dice, mut sorted) = (1_u64, 0);
    for _ in 0..10_000 {
        let mut slots = few.clone();
        for last in (1..slots.len()).rev() {
            dice = dice
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            slots.swap(last, (dice >> 33) as usize % (last + 1));
        }
        match build(slots.clone()) {
            Ok(built) => {
                assert_eq!((built.digest(), &slots), (ours.digest(), &few));
                sorted += 1;
            }
            Err(error) => {
                assert_eq!(error, LayoutError::EmptyOrUnordered);
                assert_ne!(slots, few);
            }
        }
    }
    // One in 24.
    assert!((300..550).contains(&sorted), "{sorted}");

    let kinds = [
        Unresolved {
            reason: name("c4-olefins"),
        },
        Pseudocomponent {
            cut: name("c4-olefins"),
            characterization: card("C4Olefins"),
        },
        DefinedSpecies {
            species: token(TbpSpecies::Isobutane),
            atoms: TbpSpecies::Isobutane.formula().into(),
            standard_state: name("c4-olefins"),
        },
    ];
    let mut digests = vec![layout.digest()];
    for kind in kinds {
        let mut slots = layout.slots().to_vec();
        slots[TbpLump::C4Olefins.slot(COARSE).0 as usize].1 = kind;
        digests.push(build(slots).unwrap().digest());
    }
    digests.sort_unstable();
    digests.dedup();
    assert_eq!(digests.len(), 4);
}
