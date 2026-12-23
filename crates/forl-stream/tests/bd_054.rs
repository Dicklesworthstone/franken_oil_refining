use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::{AtomicWeights, InventoryError, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};

fn layout() -> ComponentLayout {
    let kind = |s| ReferenceKind::parse(s).unwrap();
    let card = DependencyRef {
        kind: kind("basis"),
        digest: Digest32::of("test.basis", b"one"),
    };
    ComponentLayout::new(
        card.clone(),
        vec![
            (
                ComponentIx(2),
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("H2O").unwrap(),
                    standard_state: kind("liquid"),
                    atoms: vec![(1, 2), (8, 1)].into(),
                },
            ),
            (
                ComponentIx(4),
                ComponentKind::Pseudocomponent {
                    cut: kind("gas-oil"),
                    characterization: card,
                },
            ),
        ],
    )
    .unwrap()
}

#[test]
fn salt_hydrolysis_and_signed_water_carry_close_at_nmol_grain() {
    let basis = layout();
    let water = |carry_nmol| {
        (
            ComponentIx(2),
            MaterialAmount::Species {
                umol: 1,
                carry_nmol,
            },
        )
    };
    let before =
        StreamInventory::new(&basis, [water(0)], [(TraceAccount::MagnesiumChloride, 300)]).unwrap();
    let after = StreamInventory::new(
        &basis,
        [water(-600)],
        [
            (TraceAccount::HydrogenChloride, 600),
            (TraceAccount::MagnesiumHydroxide, 300),
        ],
    )
    .unwrap();
    let expected = before.elements(&basis).unwrap();
    assert_eq!(expected.atoms_nmol[1], 2000);
    assert_eq!(expected.atoms_nmol[8], 1000);
    assert_eq!(expected.atoms_nmol[12], 300);
    assert_eq!(expected.atoms_nmol[17], 600);
    assert_eq!(after.elements(&basis).unwrap(), expected);
}

#[test]
fn fractional_species_and_ash_contribute_exact_femtograms() {
    let basis = layout();
    let mixture = StreamInventory::new(
        &basis,
        [
            (
                ComponentIx(2),
                MaterialAmount::Species {
                    umol: 0,
                    carry_nmol: 1,
                },
            ),
            (
                ComponentIx(4),
                MaterialAmount::Attributed {
                    bulk_umol: [0, 0, 2, 0, 0, 0, 0],
                    ash_ug: 3,
                },
            ),
        ],
        [],
    )
    .unwrap();
    let weights = AtomicWeights::new(
        basis.digest(),
        &[(1, 1_007_940), (8, 15_999_000), (16, 32_060_000)],
    )
    .unwrap();
    let totals = mixture.elements(&basis).unwrap();
    assert_eq!(
        weights.mass_fg(&totals).unwrap(),
        2_015_880 + 15_999_000 + 64_120_000_000 + 3_000_000_000
    );
    let incomplete = AtomicWeights::new(basis.digest(), &[(1, 1_007_940)]).unwrap();
    assert_eq!(
        incomplete.mass_fg(&totals),
        Err(InventoryError::MissingWeight(8))
    );
}

#[test]
fn admission_rejects_wrong_material_kind_and_invalid_trace_carry() {
    let layout = layout();
    let make = |ix, umol, carry_nmol| {
        StreamInventory::new(
            &layout,
            [(
                ComponentIx(ix),
                MaterialAmount::Species { umol, carry_nmol },
            )],
            [],
        )
    };
    assert_eq!(
        make(4, 1, 0),
        Err(InventoryError::ComponentKind(ComponentIx(4)))
    );
    assert_eq!(
        make(2, 0, -1),
        Err(InventoryError::InvalidAmount(ComponentIx(2)))
    );
    assert_eq!(
        make(2, 1, 1000),
        Err(InventoryError::InvalidAmount(ComponentIx(2)))
    );
}

/// The digest follows the edition that the weights name now, also if a caller changes it later.
#[test]
fn every_edition_of_the_weights_has_its_own_digest() {
    let values = [(1, 1_008_000), (8, 15_999_000)];
    let [one, other] = ["one", "other"].map(|name| Digest32::of("test.weights", name.as_bytes()));
    let mut weights = AtomicWeights::new(one, &values).unwrap();
    let first = weights.digest();
    weights.revision = other;
    assert_ne!(weights.digest(), first);
    assert_eq!(
        weights.digest(),
        AtomicWeights::new(other, &values).unwrap().digest()
    );
    weights.revision = one;
    assert_eq!(weights.digest(), first);
    assert_ne!(
        AtomicWeights::new(one, &values[..1]).unwrap().digest(),
        first
    );
}
