use std::cell::RefCell;

use forl_basis::{ColumnSplit, ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::origin::{
    OriginBudget, OriginId, OriginInflow, OriginSplitError, OriginVec, TauRet,
};
use forl_stream::{
    AtomicWeights, ExactApportioner, InventoryError, MaterialAmount, RecipientWeight, SplitError,
    StreamInventory, TraceAccount,
};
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
fn every_trace_account_holds_the_atoms_of_its_formula() {
    use TraceAccount::*;
    let layout = layout();
    let accounts: [(TraceAccount, &[(&str, i128)]); 14] = [
        (OrganicChlorine(ComponentIx(4)), &[("Cl", 1)]),
        (HydrogenChloride, &[("H", 1), ("Cl", 1)]),
        (Mercury, &[("Hg", 1)]),
        (Arsenic, &[("As", 1)]),
        (Silicon, &[("Si", 1)]),
        (Sodium, &[("Na", 1)]),
        (Iron, &[("Fe", 1)]),
        (SodiumChloride, &[("Na", 1), ("Cl", 1)]),
        (MagnesiumChloride, &[("Mg", 1), ("Cl", 2)]),
        (CalciumChloride, &[("Ca", 1), ("Cl", 2)]),
        (SodiumHydroxide, &[("Na", 1), ("O", 1), ("H", 1)]),
        (MagnesiumHydroxide, &[("Mg", 1), ("O", 2), ("H", 2)]),
        (CalciumHydroxide, &[("Ca", 1), ("O", 2), ("H", 2)]),
        (AmmoniumChloride, &[("N", 1), ("H", 4), ("Cl", 1)]),
    ];
    let number = |symbol| match symbol {
        "H" => 1,
        "N" => 7,
        "O" => 8,
        "Na" => 11,
        "Mg" => 12,
        "Si" => 14,
        "Cl" => 17,
        "Ca" => 20,
        "Fe" => 26,
        "As" => 33,
        "Hg" => 80,
        _ => unreachable!("{symbol}"),
    };
    for (account, formula) in accounts {
        let stock = StreamInventory::new(&layout, [], [(account, 1)]).unwrap();
        let mut atoms = [0; 119];
        for &(symbol, count) in formula {
            atoms[number(symbol)] = count;
        }
        assert_eq!(
            stock.elements(&layout).unwrap().atoms_nmol,
            atoms,
            "{account:?}"
        );
    }
}

/// Hands out these amounts, whatever was asked for.
struct Fixed([i128; 2]);
impl ExactApportioner for Fixed {
    type Receipt = ();
    type Error = ();
    fn apportion(
        &self,
        _column: Digest32,
        _total: i128,
        _recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<()>, ()> {
        Ok(ColumnSplit {
            amounts: self.0.into(),
            receipt: (),
        })
    }
}

/// No share is negative, none goes to a recipient without a claim, and together they are the stock.
#[test]
fn a_split_takes_only_shares_of_the_stock() {
    let stock = StreamInventory::new(&layout(), [], [(TraceAccount::Mercury, 10)]).unwrap();
    let split = |weights: [u64; 2], amounts| {
        let recipients = [0, 1].map(|k| RecipientWeight {
            component: ComponentIx(k),
            weight: weights[k as usize],
        });
        let split = stock.split(&Fixed(amounts), &recipients);
        split.map(|split| split.children.len())
    };
    assert_eq!(split([1, 1], [4, 6]), Ok(2));
    assert_eq!(split([1, 0], [10, 0]), Ok(2));
    for (weights, amounts) in [
        ([1, 1], [-1, 11]),
        ([1, 1], [11, -1]),
        ([1, 1], [4, 5]),
        ([1, 1], [4, 7]),
        ([1, 0], [9, 1]),
    ] {
        assert_eq!(split(weights, amounts), Err(SplitError::InvalidAllocation));
    }
}

/// Hands out one list of amounts for each question, the last one first.
struct InTurn(RefCell<Vec<[i128; 3]>>);
impl ExactApportioner for InTurn {
    type Receipt = ();
    type Error = ();
    fn apportion(
        &self,
        _column: Digest32,
        _total: i128,
        _recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<()>, ()> {
        Ok(ColumnSplit {
            amounts: self.0.borrow_mut().pop().ok_or(())?.into(),
            receipt: (),
        })
    }
}

/// The allocator that splits a stock also splits its origins. That answer is checked as well: a share below nothing is refused,
/// also beside shares that add up without it.
#[test]
fn a_split_takes_only_shares_of_the_origins() {
    let layout = layout();
    // One nanomole of mercury weighs one femtogram here.
    let weights = AtomicWeights::new(Digest32::of("test.weights", b"grain"), &[(80, 1)]).unwrap();
    let stock = StreamInventory::new(&layout, [], [(TraceAccount::Mercury, 10)]).unwrap();
    let origin = OriginId {
        source: Digest32::from_bytes([1; 32]),
        card: Digest32::from_bytes([2; 32]),
    };
    let origins = OriginVec::single(origin, 10).unwrap();
    let split = |shares| {
        let recipients = [(0, 4), (1, 6), (2, 0)].map(|(k, weight)| RecipientWeight {
            component: ComponentIx(k),
            weight,
        });
        let split = OriginInflow {
            origins: &origins,
            residual_history: None,
        }
        .split_stream(
            &stock,
            &layout,
            &weights,
            &InTurn(RefCell::new(vec![shares, [4, 6, 0]])),
            &recipients,
            TauRet::new(1, 100).unwrap(),
            OriginBudget { max_entries: 16 },
        )?;
        Ok(split.children.iter().map(|c| c.2.total_fg()).collect())
    };
    assert_eq!(split([4, 6, 0]), Ok(vec![4, 6, 0]));
    for shares in [[4, 6, -1], [-1, 6, 0], [6, 4, 0], [4, 5, 0], [4, 6, 1]] {
        assert_eq!(split(shares), Err(OriginSplitError::InvalidAllocation));
    }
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

/// Oil with less than no ash, or with less than none of one element, is no material. The rest of it may be fine.
#[test]
fn admission_rejects_oil_with_one_negative_account() {
    let layout = layout();
    let make = |bulk_umol, ash_ug| {
        let oil = MaterialAmount::Attributed { bulk_umol, ash_ug };
        StreamInventory::new(&layout, [(ComponentIx(4), oil)], [])
    };
    assert!(make([5, 9, 0, 0, 0, 0, 0], 1).is_ok());
    for refused in [
        make([5, 9, 0, 0, 0, 0, 0], -1),
        make([5, 9, 0, 0, 0, 0, -1], 1),
    ] {
        assert_eq!(refused, Err(InventoryError::InvalidAmount(ComponentIx(4))));
    }
}

/// The digest binds the edition and every weight.
#[test]
fn every_edition_of_the_weights_has_its_own_digest() {
    let values = [(1, 1_008_000), (8, 15_999_000)];
    let [one, other] = ["one", "other"].map(|name| Digest32::of("test.weights", name.as_bytes()));
    let weights = AtomicWeights::new(one, &values).unwrap();
    let first = weights.digest();
    assert_eq!(weights.revision(), one);
    assert_eq!(AtomicWeights::new(one, &values).unwrap().digest(), first);
    assert_ne!(AtomicWeights::new(other, &values).unwrap().digest(), first);
    assert_ne!(
        AtomicWeights::new(one, &values[..1]).unwrap().digest(),
        first
    );
}
