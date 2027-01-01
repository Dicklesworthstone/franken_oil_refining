use forl_basis::{
    ComponentKind, TbpBasisPair, TbpBindingError, TbpGrid, TbpLump, TbpSpecies, TbpSpeciesBinding,
};
use forl_stream::{ElementInventory, InventoryError, MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind, Refusal, SpeciesToken};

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

/// The stream of §14.3: five molecules at their formulas, C8 aromatics and coke as lumps with atoms of their own, and one boiling range. The section
/// leaves the atoms of the coke and of the range open; they are made up here.
#[test]
fn the_acceptance_stream_closes_and_its_lumps_stay_lumps() {
    use TbpSpecies::*;
    let pair = TbpBasisPair::refinery(&card("assay"), binding, lump).unwrap();
    let layout = pair.coarse();
    let grid = TbpGrid::FiveDegrees;
    let molecules = [
        (Propane, 1000),
        (Isobutane, 400),
        (NormalButane, 600),
        (Ethanol, 50),
        (Mtbe, 80),
    ];
    let [aromatics, coke] = [TbpLump::C8Aromatics, TbpLump::Coke].map(|lump| lump.slot(grid));
    let range = grid.bin_at_c(305).unwrap();
    let attributed = [
        // 300 umol of C8H10.
        (aromatics, [2400, 3000, 0, 0, 0, 0, 0], 0),
        (coke, [900, 450, 12, 5, 0, 1, 2], 7),
        (range, [6000, 10_500, 30, 4, 3, 0, 0], 0),
    ];
    let as_molecule = |umol| MaterialAmount::Species {
        umol,
        carry_nmol: 0,
    };
    let rows =
        molecules
            .map(|(species, umol)| (species.slot(grid), as_molecule(umol)))
            .into_iter()
            .chain(attributed.map(|(ix, bulk_umol, ash_ug)| {
                (ix, MaterialAmount::Attributed { bulk_umol, ash_ug })
            }));
    let stream = StreamInventory::new(layout, rows, []).unwrap();
    // C 3000 + 1600 + 2400 + 100 + 400 + 2400 + 900 + 6000, H 8000 + 4000 + 6000 + 300 + 960 + 3000 + 450 + 10,500, O 50 + 80 + 3, in umol.
    let mut expected = ElementInventory {
        ash_ug: 7,
        ..Default::default()
    };
    for (element, umol) in [
        (6, 16_800),
        (1, 33_210),
        (8, 133),
        (16, 12 + 30),
        (7, 5 + 4),
        (28, 1),
        (23, 2),
    ] {
        expected.atoms_nmol[element] = 1000 * umol;
    }
    assert_eq!(stream.elements(layout).unwrap(), expected);
    for (species, _) in molecules {
        let formula = layout.bind_species(species.slot(grid)).unwrap();
        assert_eq!(formula.atoms.as_ref(), species.formula());
    }
    for lump in [aromatics, coke] {
        let error = layout.bind_species(lump).unwrap_err();
        assert_eq!(error.refusal_code(), Some(917));
        let refusal =
            Refusal::new(917, error.subcase(), "forl-basis", format!("{error:?}")).unwrap();
        assert_eq!(refusal.subcase(), Some("lump_bound_as_molecule"));
        assert_eq!(refusal.exit().value(), 5);
    }
    // Nor does the coke's slot take 900 umol of a molecule in place of its atoms.
    assert_eq!(
        StreamInventory::new(layout, [(coke, as_molecule(900))], []),
        Err(InventoryError::ComponentKind(coke))
    );
}

/// 180 ranges of five degrees from -50 to 850 C, then 23 molecules, then 6 lumps. A range's name keeps to the letters that a species table allows.
#[test]
fn the_slots_have_a_fixed_order_and_the_ranges_lawful_names() {
    let pair = TbpBasisPair::refinery(&card("assay"), binding, lump).unwrap();
    let grid = TbpGrid::FiveDegrees;
    let (ranges, named) = pair.coarse().slots().split_at(180);
    let mut lower = -50;
    for (ix, kind) in ranges {
        let ComponentKind::Pseudocomponent { cut, .. } = kind else {
            panic!("{ix:?} is no boiling range");
        };
        assert_eq!(grid.bounds_c(*ix), Some((lower, lower + 5)));
        lower += 5;
        let name = cut.as_str();
        assert_eq!(name, format!("tbp5c.v1.b{:04}", ix.0));
        assert!(name.len() <= 128 && name.starts_with(|c: char| c.is_ascii_alphanumeric()));
        assert!(
            name.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_+-.()[]".contains(c))
        );
        SpeciesToken::parse(name).unwrap();
    }
    assert_eq!(lower, 850);
    // (305 + 50) / 5 = 71.
    let hot = grid.bin_at_c(305).unwrap();
    assert_eq!(hot, ranges[71].0);
    assert_eq!(grid.bounds_c(hot), Some((305, 310)));
    let (molecules, lumps) = named.split_at(23);
    assert!(
        molecules
            .iter()
            .all(|(_, kind)| matches!(kind, ComponentKind::DefinedSpecies { .. }))
    );
    assert_eq!(lumps.len(), 6);
    assert!(
        lumps
            .iter()
            .all(|(_, kind)| matches!(kind, ComponentKind::AttributedLump { .. }))
    );
}

/// Why the two renewable fuels have a slot each (§14.3): a biodiesel is an ester and brings two atoms of oxygen a molecule, here methyl
/// oleate, C19H36O2. Renewable diesel is a paraffin and brings none, here heptadecane, C17H36.
#[test]
fn only_the_ester_brings_oxygen() {
    let pair = TbpBasisPair::refinery(&card("assay"), binding, lump).unwrap();
    let (fine, coarse) = (TbpGrid::OneDegree, TbpGrid::FiveDegrees);
    let row = |bulk_umol| MaterialAmount::Attributed {
        bulk_umol,
        ash_ug: 0,
    };
    let ester = row([19_000, 36_000, 0, 0, 2_000, 0, 0]);
    let paraffin = row([17_000, 36_000, 0, 0, 0, 0, 0]);
    let rows = [
        (TbpLump::Fame.slot(fine), ester),
        (TbpLump::RenewableDiesel.slot(fine), paraffin),
    ];
    let blend = StreamInventory::new(pair.fine(), rows, []).unwrap();
    let blend = blend.restrict_tbp(&pair).unwrap();
    let of = |lump: TbpLump| blend.rows()[&lump.slot(coarse)];
    assert_eq!(of(TbpLump::Fame), ester);
    assert_eq!(of(TbpLump::RenewableDiesel), paraffin);
    let elements = blend.elements(pair.coarse()).unwrap();
    assert_eq!(elements.atoms_nmol[8], 2_000_000);
    assert_eq!(elements.atoms_nmol[6], 36_000_000);
}
