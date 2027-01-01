use std::cell::RefCell;

use forl_basis::cut::{AttributeError, CutAccount, CutAccount::*, OxygenEvidence, OxygenShort};
use forl_basis::{ColumnSplit, ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::origin::{
    OriginBudget, OriginId, OriginInflow, OriginSplitError, OriginVec, TauRet,
};
use forl_stream::{
    AtomicWeights, ExactApportioner, InventoryError, MaterialAmount, RecipientWeight, SplitError,
    StreamInventory, StructureError, TraceAccount, acid_umol,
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
struct Fixed<'a>(&'a [i128]);
impl ExactApportioner for Fixed<'_> {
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

/// No share is negative, none goes to a recipient without a claim, together they are the stock, and each recipient has one.
#[test]
fn a_split_takes_only_shares_of_the_stock() {
    let stock = StreamInventory::new(&layout(), [], [(TraceAccount::Mercury, 10)]).unwrap();
    let split = |weights: [u64; 2], amounts: &[i128]| {
        let recipients = [0, 1].map(|k| RecipientWeight {
            component: ComponentIx(k),
            weight: weights[k as usize],
        });
        let split = stock.split(&Fixed(amounts), &recipients);
        split.map(|split| split.children.len())
    };
    assert_eq!(split([1, 1], &[4, 6]), Ok(2));
    assert_eq!(split([1, 0], &[10, 0]), Ok(2));
    let wrong: [(_, &[i128]); 7] = [
        ([1, 1], &[-1, 11]),
        ([1, 1], &[11, -1]),
        ([1, 1], &[4, 5]),
        ([1, 1], &[4, 7]),
        ([1, 0], &[9, 1]),
        ([1, 0], &[10]),
        ([1, 1], &[4, 6, 0]),
    ];
    for (weights, amounts) in wrong {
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

fn oil_weights(carbon: i64) -> AtomicWeights {
    let others = [
        (1, 1_007_940),
        (7, 14_006_700),
        (8, 15_999_400),
        (16, 32_060_000),
        (23, 50_941_500),
        (28, 58_693_400),
    ];
    let values: Vec<_> = others.into_iter().chain([(6, carbon)]).collect();
    AtomicWeights::new(Digest32::of("test.weights", b"oil"), &values).unwrap()
}

fn oil(bulk_umol: [i64; 7]) -> StreamInventory {
    let row = MaterialAmount::Attributed {
        bulk_umol,
        ash_ug: 0,
    };
    StreamInventory::new(&layout(), [(ComponentIx(4), row)], []).unwrap()
}

/// §14.4: 5,630.79 kg at an acid number of 2.0 hold 200,721,125 µmol, and carboxylic acids then need twice as much oxygen.
#[test]
fn the_worked_acid_number_needs_its_oxygen() {
    let layout = layout();
    let weights = oil_weights(12_010_700);
    let cut = ComponentIx(4);
    // The plan prints the mass to 10 g. This one lies inside that.
    let mass_fg = 5_630_789_575_400_000_000_000;
    assert_eq!(acid_umol(2.0, mass_fg), Some(200_721_125));
    // 1.6 µmol of potassium hydroxide are nearer to two than to one.
    assert_eq!(acid_umol(1.0, 89_768_960_000_000), Some(2));
    for no_amount in [-1e-9, f64::NAN, f64::INFINITY, 1e15] {
        assert_eq!(acid_umol(no_amount, mass_fg), None, "{no_amount}");
    }

    let acid = 200_721_125;
    let needed = 2 * acid;
    println!(
        "case {{\"case\": \"acid\", \"mass_fg\": \"{mass_fg}\", \"umol\": {acid}, \"oxygen_umol\": {needed}}}"
    );
    let stream = |oxygen| oil([400_000_000_000, 800_000_000_000, 0, 0, oxygen, 0, 0]);
    let say = |oxygen, evidence| {
        stream(oxygen).with_structure(&layout, &weights, [(cut, [(Acid, acid)], evidence)])
    };
    let (known, short) = say(needed, OxygenEvidence::Declared).unwrap();
    assert!(short.is_empty());
    // 400,000 mol of carbon and 800,000 mol of hydrogen weigh 5,610.632 kg, the oxygen 6.42283513465 kg.
    let expected = 2.004_890_370_7;
    let found = known.acid_number(&layout, &weights, cut..=cut).unwrap();
    assert!((found.unwrap() - expected).abs() < 1e-9, "{found:?}");
    assert_eq!(known.account(cut, Acid), Some(acid));

    // One atom less: a made-up assay is refused, a measured one gets a note, and an unmeasured one learns what is missing.
    let lacking = OxygenShort {
        found: needed - 1,
        needed: needed.into(),
    };
    let refused = say(needed - 1, OxygenEvidence::Declared).unwrap_err();
    assert_eq!(
        refused,
        StructureError::Inconsistent {
            component: cut,
            error: AttributeError::OxygenBelowAcid(lacking)
        }
    );
    assert_eq!(refused.to_refusal().unwrap().unwrap().code().value(), 105);
    for evidence in [OxygenEvidence::Measured, OxygenEvidence::Unmeasured] {
        let (known, short) = say(needed - 1, evidence).unwrap();
        assert_eq!(short.get(&cut), Some(&lacking));
        assert_eq!(known.account(cut, Acid), Some(acid));
    }
}

#[test]
fn what_nobody_said_of_a_cut_stays_unknown() {
    let layout = layout();
    let weights = oil_weights(12_010_700);
    let (water, cut) = (ComponentIx(2), ComponentIx(4));
    let plain = oil([50, 90, 4, 2, 6, 0, 0]);
    let say = |ix, said: &[(CutAccount, i64)]| {
        let said = said.to_vec();
        plain.with_structure(&layout, &weights, [(ix, said, OxygenEvidence::Declared)])
    };
    let (known, _) = say(cut, &[(Acid, 0), (RefractorySulfur, 4)]).unwrap();
    // The elements are the row's. Of the rest only what was said is known, a zero too.
    assert_eq!(known.account(cut, Sulfur), Some(4));
    assert_eq!(known.account(cut, Acid), Some(0));
    assert_eq!(known.account(cut, RefractorySulfur), Some(4));
    assert_eq!(known.account(cut, Asphaltenes), None);
    assert_eq!(plain.account(cut, Acid), None);
    let number = |stream: &StreamInventory| stream.acid_number(&layout, &weights, cut..=cut);
    assert_eq!(number(&known), Ok(Some(0.0)));
    assert_eq!(number(&plain), Ok(None));
    // An empty slot holds no acid, and an empty stream has no acid number.
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    assert_eq!(empty.account(cut, Acid), Some(0));
    assert_eq!(number(&empty), Ok(None));

    // What is known belongs to what a stream is. A stream of which nothing is known is the one that it was before this account.
    assert_ne!(known, plain);
    assert_ne!(known.digest(), plain.digest());
    let less = say(cut, &[(RefractorySulfur, 4)]).unwrap().0;
    assert_ne!(less.digest(), known.digest());
    assert_eq!(say(cut, &[]).unwrap().0.digest(), plain.digest());
    // It is said anew, not added.
    let again = known.with_structure(&layout, &weights, [(cut, [], OxygenEvidence::Declared)]);
    assert_eq!(again.unwrap().0, plain);
    let other = oil_weights(12_011_000);
    let said = [(Acid, 0), (RefractorySulfur, 4)];
    let by_others = plain.with_structure(&layout, &other, [(cut, said, OxygenEvidence::Declared)]);
    assert_ne!(by_others.unwrap().0.digest(), known.digest());

    use StructureError::*;
    let sulfur = AttributeError::PartsAboveWhole {
        whole: Sulfur,
        parts: 5,
        held: 4,
    };
    for (ix, said, expected) in [
        (water, vec![(Acid, 0)], NotACut(water)),
        (cut, vec![(Sulfur, 4)], OfTheRow(cut, Sulfur)),
        (cut, vec![(Ash, 0)], OfTheRow(cut, Ash)),
        (cut, vec![(Acid, 1), (Acid, 1)], Twice(cut, Acid)),
        (
            cut,
            vec![(RefractorySulfur, 5)],
            Inconsistent {
                component: cut,
                error: sulfur,
            },
        ),
    ] {
        let error = say(ix, &said).unwrap_err();
        assert_eq!(error, expected);
        assert_eq!(error.to_refusal().unwrap().unwrap().code().value(), 105);
    }
    // Said in two parts, it is still one cut.
    let kinds = [AromaticCarbon, ParaffinicCarbon];
    let in_two = kinds.map(|kind| (cut, [(kind, 26)], OxygenEvidence::Declared));
    let error = plain.with_structure(&layout, &weights, in_two).unwrap_err();
    assert!(matches!(error, Inconsistent { .. }), "{error:?}");
    let unweighed = AtomicWeights::new(Digest32::of("test.weights", b"none"), &[(1, 1)]).unwrap();
    let said = [(cut, [(Acid, 1)], OxygenEvidence::Declared)];
    let error = plain.with_structure(&layout, &unweighed, said).unwrap_err();
    assert_eq!(error, Inventory(InventoryError::MissingWeight(6)));
    assert_eq!(error.to_refusal().unwrap(), None);
}

/// Two crudes whose residues begin at different temperatures need a layout with a slot for each. What is known of a cut goes with it.
#[test]
fn what_is_known_of_a_cut_moves_with_it() {
    let (here, weights) = (layout(), oil_weights(12_010_700));
    let (water, cut) = (ComponentIx(2), ComponentIx(4));
    let (there, far) = (ComponentIx(7), ComponentIx(9));
    let kind = |ix| {
        here.slots()
            .iter()
            .find(|slot| slot.0 == ix)
            .unwrap()
            .1
            .clone()
    };
    let slots = vec![
        (water, kind(water)),
        (cut, kind(cut)),
        (there, kind(cut)),
        (far, kind(cut)),
    ];
    let card = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("test.basis", b"two"),
    };
    let wide = ComponentLayout::new(card, slots).unwrap();
    let chlorine = |ix| (TraceAccount::OrganicChlorine(ix), 8);
    let salt = (TraceAccount::SodiumChloride, 3);
    let made = |layout: &ComponentLayout, ix| {
        let bulk_umol = [50, 90, 4, 2, 6, 0, 0];
        let row = MaterialAmount::Attributed {
            bulk_umol,
            ash_ug: 0,
        };
        let oil = StreamInventory::new(layout, [(ix, row)], [chlorine(ix), salt]).unwrap();
        let said = [(ix, [(Acid, 2)], OxygenEvidence::Declared)];
        oil.with_structure(layout, &weights, said).unwrap().0
    };
    let crude = made(&here, cut);
    let to = |place| move |ix| if ix == cut { place } else { ix };
    for place in [cut, there] {
        let moved = crude.onto(&wide, to(place)).unwrap();
        assert_eq!(moved, made(&wide, place));
        assert_eq!(moved.digest(), made(&wide, place).digest());
        assert_eq!(moved.account(place, Acid), Some(2));
    }
    // A cut is no water and has to go somewhere, and two cuts do not become one.
    assert!(matches!(
        crude.onto(&wide, to(water)),
        Err(InventoryError::ComponentKind(_))
    ));
    assert!(crude.onto(&wide, to(ComponentIx(5))).is_err());
    let both = StreamInventory::mix(&wide, &[made(&wide, cut), made(&wide, there)]).unwrap();
    let error = both.onto(&wide, |_| far).unwrap_err();
    assert_eq!(error, InventoryError::DuplicateComponent(far));
}

/// A stream that kept its mass would keep it when a new edition of the weights comes out.
#[test]
fn no_mass_is_stored() {
    let layout = layout();
    let stream = oil([1_000, 2_000, 3, 0, 5, 0, 0]);
    let editions = [12_010_700, 12_011_000].map(oil_weights);
    let digest = stream.digest();
    let derived = |weights: &AtomicWeights| {
        let atoms = stream.elements(&layout).unwrap();
        weights.mass_fg(&atoms).unwrap()
    };
    // 1,000 µmol of carbon are 300 fg/nmol heavier in the second edition.
    let follows = |mass: &dyn Fn(&AtomicWeights) -> i128| {
        mass(&editions[1]) - mass(&editions[0]) == 1_000_000 * 300
    };
    assert!(follows(&derived));
    assert!(follows(&|weights| {
        stream
            .cut_mass_fg(&layout, weights, ComponentIx(4))
            .unwrap()
    }));
    assert_eq!(stream.digest(), digest);
    // The planted one weighs itself once.
    let stored = derived(&editions[0]);
    assert!(!follows(&|_| stored));
    assert_eq!(stored, 14_202_757_000_000);
}

#[test]
fn an_amount_that_leaves_its_range_is_a_102() {
    let most = oil([i64::MAX, 0, 0, 0, 0, 0, 0]);
    let more = oil([1, 0, 0, 0, 0, 0, 0]);
    let error = StreamInventory::mix(&layout(), &[most, more]).unwrap_err();
    assert_eq!(error, InventoryError::Overflow);
    assert_eq!(error.refusal_code(), Some(102));
    assert_eq!(InventoryError::LayoutMismatch.refusal_code(), None);
}
