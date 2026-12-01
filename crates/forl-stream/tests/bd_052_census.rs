use forl_basis::{
    ComponentKind, TbpBasisPair, TbpBindingError, TbpGrid, TbpLump, TbpSpecies, TbpSpeciesBinding,
};
use forl_stream::{MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};

fn card(name: &str) -> DependencyRef {
    DependencyRef {
        kind: ReferenceKind::parse("fixture-card").unwrap(),
        digest: Digest32::of("fixture", name.as_bytes()),
    }
}

// Isolated fixture identities; production callers supply crosswalk rows.
fn binding(slot: TbpSpecies) -> Option<TbpSpeciesBinding> {
    Some(TbpSpeciesBinding {
        token: SpeciesToken::parse(&format!("fixture.{slot:?}")).unwrap(),
        standard_state: ReferenceKind::parse("fixture-state").unwrap(),
    })
}

fn lump(slot: TbpLump) -> Option<DependencyRef> {
    Some(card(&format!("{slot:?}")))
}

#[test]
fn complete_census_and_material_projection_share_the_same_layout() {
    use TbpSpecies::*;
    let pair = TbpBasisPair::refinery(&card("assay"), binding, lump).unwrap();
    for (grid, layout) in [
        (TbpGrid::FiveDegrees, pair.coarse()),
        (TbpGrid::OneDegree, pair.fine()),
    ] {
        assert_eq!(layout.slots().len(), usize::from(grid.bins()) + 29);
        for species in TbpSpecies::ALL {
            let formula = layout.bind_species(species.slot(grid)).unwrap();
            assert_eq!(formula.atoms.as_ref(), species.formula());
        }
        for lump in TbpLump::ALL {
            let ix = lump.slot(grid);
            assert!(matches!(
                &layout.slots()[ix.0 as usize].1,
                ComponentKind::AttributedLump { .. }
            ));
            assert_eq!(
                layout.bind_species(ix).unwrap_err().refusal_code(),
                Some(917)
            );
        }
    }
    let grid = TbpGrid::OneDegree;
    let feed = StreamInventory::new(
        pair.fine(),
        [
            (Propane, 1000),
            (Isobutane, 400),
            (NormalButane, 600),
            (Ethanol, 50),
            (Mtbe, 80),
        ]
        .map(|(s, umol)| {
            (
                s.slot(grid),
                MaterialAmount::Species {
                    umol,
                    carry_nmol: 0,
                },
            )
        }),
        [],
    )
    .unwrap();
    let coarse = feed.restrict_tbp(&pair).unwrap();
    let elements = coarse.elements(pair.coarse()).unwrap();
    assert_eq!(elements.atoms_nmol[6], 7_500_000);
    assert_eq!(elements.atoms_nmol[1], 19_260_000);
    assert_eq!(elements.atoms_nmol[8], 130_000);
    assert_eq!(coarse.rows().len(), 5);
}

#[test]
fn missing_cards_and_ambiguous_molecular_bindings_fail_at_admission() {
    let assay = card("assay");
    assert!(matches!(
        TbpBasisPair::refinery(&assay, binding, |_| None),
        Err(TbpBindingError::MissingLumpCard(TbpLump::C4Olefins))
    ));
    assert!(matches!(
        TbpBasisPair::refinery(&assay, |_| None, lump),
        Err(TbpBindingError::MissingSpecies(TbpSpecies::Hydrogen))
    ));
    for (target, token) in [
        (TbpSpecies::Isobutane, "C4H10"),
        (TbpSpecies::Ethanol, "C2H6O"),
        (TbpSpecies::Water, "H2S"),
    ] {
        let lookup = |s| {
            let mut b = binding(s)?;
            if s == target {
                b.token = SpeciesToken::parse(token).unwrap();
            }
            Some(b)
        };
        assert!(matches!(
            TbpBasisPair::refinery(&assay, lookup, lump),
            Err(TbpBindingError::ReservedSpecies(_))
        ));
    }
    let duplicate = |s| {
        binding(if s == TbpSpecies::NormalButane {
            TbpSpecies::Isobutane
        } else {
            s
        })
    };
    assert!(matches!(
        TbpBasisPair::refinery(&assay, duplicate, lump),
        Err(TbpBindingError::DuplicateSpecies(_))
    ));
}
