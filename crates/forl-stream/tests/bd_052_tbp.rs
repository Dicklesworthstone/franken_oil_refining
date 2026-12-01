use forl_basis::{ComponentIx, ComponentKind, TbpBasisPair, TbpGrid};
use forl_stream::{InventoryError, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};

fn pair(card: &[u8]) -> TbpBasisPair {
    let reference = DependencyRef {
        kind: ReferenceKind::parse("assay-characterization").unwrap(),
        digest: Digest32::of("fixture.source", card),
    };
    let species = ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse("H2O").unwrap(),
        atoms: vec![(1, 2), (8, 1)].into(),
        standard_state: ReferenceKind::parse("liquid").unwrap(),
    };
    let lump = ComponentKind::AttributedLump {
        class: ReferenceKind::parse("coke").unwrap(),
        card: reference.clone(),
    };
    TbpBasisPair::new(&reference, &[species, lump]).unwrap()
}

fn attributed(n: i64) -> MaterialAmount {
    MaterialAmount::Attributed {
        bulk_umol: [n; 7],
        ash_ug: n,
    }
}

#[test]
fn geometry_is_half_open_and_named_slots_are_outside_the_grid() {
    let grid = TbpGrid::FiveDegrees;
    assert_eq!(grid.bounds_c(ComponentIx(71)), Some((305, 310)));
    for (temperature, expected) in [
        (-51, None),
        (-50, Some(0)),
        (309, Some(71)),
        (310, Some(72)),
        (849, Some(179)),
        (850, None),
    ] {
        assert_eq!(grid.bin_at_c(temperature), expected.map(ComponentIx));
    }
    assert_eq!(grid.bounds_c(ComponentIx(180)), None);
    let fine = TbpGrid::OneDegree;
    assert_eq!(fine.bounds_c(ComponentIx(899)), Some((849, 850)));
}

#[test]
fn restriction_conserves_every_material_account_and_moves_only_bin_traces() {
    let grids = pair(b"a");
    let water = MaterialAmount::Species {
        umol: 3,
        carry_nmol: -17,
    };
    let feed = StreamInventory::new(
        grids.fine(),
        [
            (ComponentIx(0), attributed(1)),
            (ComponentIx(4), attributed(3)),
            (ComponentIx(5), attributed(6)),
            (ComponentIx(899), attributed(7)),
            (ComponentIx(900), water),
            (ComponentIx(901), attributed(9)),
        ],
        [
            (TraceAccount::OrganicChlorine(ComponentIx(6)), 11),
            (TraceAccount::OrganicChlorine(ComponentIx(7)), 17),
            (TraceAccount::OrganicChlorine(ComponentIx(834)), 2),
            (TraceAccount::SodiumChloride, 105),
        ],
    )
    .unwrap();
    let result = feed.restrict_tbp(&grids).unwrap();
    assert_eq!(result.rows()[&ComponentIx(0)], attributed(4));
    assert_eq!(result.rows()[&ComponentIx(1)], attributed(6));
    assert_eq!(result.rows()[&ComponentIx(179)], attributed(7));
    assert_eq!(result.rows()[&ComponentIx(180)], water);
    assert_eq!(result.rows()[&ComponentIx(181)], attributed(9));
    assert_eq!(
        result.traces()[&TraceAccount::OrganicChlorine(ComponentIx(1))],
        28
    );
    assert_eq!(
        result.traces()[&TraceAccount::OrganicChlorine(ComponentIx(166))],
        2
    );
    assert_eq!(result.traces()[&TraceAccount::SodiumChloride], 105);
    assert_eq!(feed.elements(grids.fine()), result.elements(grids.coarse()));
    assert_eq!(
        feed.restrict_tbp(&pair(b"other")),
        Err(InventoryError::LayoutMismatch)
    );
}

#[test]
fn restriction_refuses_a_sum_outside_the_target_grain() {
    let grids = pair(b"a");
    let feed = StreamInventory::new(
        grids.fine(),
        [
            (ComponentIx(0), attributed(i64::MAX)),
            (ComponentIx(1), attributed(1)),
        ],
        [],
    )
    .unwrap();
    assert_eq!(feed.restrict_tbp(&grids), Err(InventoryError::Overflow));
}
