//! BD-376.2: a model's shares become integer weights once, a receipt replays its split from integers, and every split of a lower layer is this one.

use forl_balance::{
    ApportionmentDomain, ApportionmentError, ApportionmentReceipt, IntegerApportioner,
    ModelWeights, TieOrder,
};
use forl_basis::cut::{CutAccount, CutAmounts, ElementWeights, SplitColumn};
use forl_basis::map::{BasisMap, CutTable};
use forl_basis::{
    ComponentIx, ComponentKind, ExactApportioner, RecipientWeight, TbpBasisPair, TbpGrid, TbpKnot,
    TbpShape,
};
use forl_stream::{MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use std::sync::Arc;

fn column() -> Digest32 {
    Digest32::of("test.column", b"layout-a/element-s/nmol")
}

fn weights_of(model: &ModelWeights) -> Vec<u64> {
    model.recipients().iter().map(|to| to.weight).collect()
}

fn deviation(model: &ModelWeights) -> u64 {
    let split = model.apportion(column(), 7).unwrap();
    split.receipt.weight_deviation
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, limit: u64) -> u64 {
        // Knuth's numbers (MMIX).
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005);
        self.0 = self.0.wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % limit
    }
}

#[test]
fn a_models_shares_are_rounded_once_and_the_receipt_says_how_far() {
    let model = |shares: &[f64], parts| ModelWeights::new(shares, parts).unwrap();
    let quarters = model(&[0.75, 2.25], 4);
    assert_eq!(
        (weights_of(&quarters), deviation(&quarters)),
        (vec![1, 3], 0)
    );

    // 2048.5 parts tie to the even 2048. Both shares get as much, so each is half a part of 4096 off, which is 2^-13.
    let half = 2048.5 / 4096.0;
    let tied = model(&[half, 1.0 - half], 4096);
    assert_eq!(
        (weights_of(&tied), deviation(&tied)),
        (vec![2048, 2048], 1 << 51)
    );
    // The next float above goes to 2049, and the parts are now 4097: 2048.5/4096 - 2049/4097 is half a part of 4096 x 4097.
    let above = model(&[f64::from_bits(half.to_bits() + 1), 1.0 - half], 4096);
    assert_eq!(weights_of(&above), [2049, 2048]);
    let far = deviation(&above) as f64 / 2_f64.powi(64);
    let expected = 0.5 / (4096.0 * 4097.0);
    // The step to the next float moves the share itself by two billionths of that.
    assert!((far / expected - 1.0).abs() < 3e-9, "{far} {expected}");

    // Shares that are whole numbers have an exact answer in integers.
    let (mut dice, mut exact) = (Dice(1), 0);
    for _ in 0..2_000 {
        let whole: Vec<_> = (0..2 + dice.below(6))
            .map(|_| dice.below(1 << 20))
            .collect();
        let sum: u64 = whole.iter().sum();
        let parts = 1 + dice.below(1 << 30);
        let shares: Vec<_> = whole.iter().map(|&n| n as f64).collect();
        let model = match ModelWeights::new(&shares, parts) {
            Ok(model) => model,
            Err(error) => {
                let nothing = whole.iter().all(|n| 2 * n * parts <= sum);
                assert!(nothing, "{error} {whole:?} {parts}");
                continue;
            }
        };
        let weights = weights_of(&model);
        let of: u64 = weights.iter().sum();
        let apart = |(&n, &w): (&u64, &u64)| {
            let (n, w) = (u128::from(n), u128::from(w));
            (w * u128::from(sum)).abs_diff(n * u128::from(of))
        };
        let most = whole.iter().zip(&weights).map(apart).max().unwrap();
        // It fits: the numerator is less than 2^54, and is multiplied by 2^64.
        let parts_of_2_64 = (most << 64).div_ceil(u128::from(sum) * u128::from(of));
        assert_eq!(u128::from(deviation(&model)), parts_of_2_64, "{whole:?}");
        exact += 1;
    }
    assert!(exact > 1_900, "{exact}");

    // A share too small to have a part of its own still counts as one that is a little off.
    let tiny = model(&[1.0, 1e-300], 1000);
    assert_eq!(weights_of(&tiny), [1000, 0]);
    assert!((1..100).contains(&deviation(&tiny)));
}

#[test]
fn shares_that_are_none_are_refused() {
    use ApportionmentError::{InvalidShares, ZeroDenominator};
    let most = ModelWeights::MOST_PARTS;
    let ones: &[f64] = &[1.0, 1.0];
    for (shares, parts, expected) in [
        (&[f64::NAN, 1.0][..], 10, InvalidShares),
        (&[f64::INFINITY, 1.0], 10, InvalidShares),
        (&[-1e-300, 1.0], 10, InvalidShares),
        (&[f64::MAX, f64::MAX], 10, InvalidShares),
        (&[0.0, 0.0], 10, InvalidShares),
        (&[], 10, InvalidShares),
        (ones, 0, InvalidShares),
        (ones, most + 1, InvalidShares),
        // A third of one part is no part.
        (&[1.0; 3], 1, ZeroDenominator),
    ] {
        assert_eq!(
            ModelWeights::new(shares, parts),
            Err(expected),
            "{shares:?}"
        );
    }
    let finest = ModelWeights::new(ones, most).unwrap();
    assert_eq!(weights_of(&finest), [most / 2; 2]);
    // 102 as every apportionment outside its domain, and the split itself keeps its own.
    assert_eq!(ApportionmentError::CODE, 102);
    let error = finest.apportion(column(), i128::MAX).unwrap_err();
    assert_eq!(error, ApportionmentError::ProductOutOfRange);
}

#[test]
fn a_receipt_replays_its_split_from_integers_alone() {
    let model = ModelWeights::new(&[0.4127, 0.3311, 0.2562], 1_000).unwrap();
    let split = model.apportion(column(), 1_000_001).unwrap();
    let receipt = split.receipt;
    assert_eq!(weights_of(&model), [413, 331, 256]);
    // 413,000.413 and 331,000.331 and 256,000.256: the largest remainder gets the unit.
    assert_eq!(*split.amounts, [413_001, 331_000, 256_000]);
    assert_eq!(receipt.tie_order, TieOrder::StableComponentIx);
    assert_eq!(receipt.domain, ApportionmentDomain::CheckedI128Product);
    assert!(receipt.weight_deviation > 0);
    assert!(receipt.verify(&split.amounts));
    assert!(!receipt.verify(&[413_000, 331_000, 256_001]));
    assert!(!receipt.verify(&split.amounts[..2]));
    type Change = fn(&mut ApportionmentReceipt);
    let changes: [Change; 5] = [
        |r| r.total += 1,
        |r| r.denominator += 1,
        |r| r.remainder_units += 1,
        |r| Arc::make_mut(&mut r.recipients)[0].weight += 40,
        |r| Arc::make_mut(&mut r.recipients).swap(0, 1),
    ];
    for (n, change) in changes.iter().enumerate() {
        let mut other = receipt.clone();
        change(&mut other);
        assert!(!other.verify(&split.amounts), "change {n}");
    }

    // The deviation is part of what a receipt says, alone and in a list.
    let by_card = IntegerApportioner
        .apportion(column(), 1_000_001, model.recipients())
        .unwrap();
    assert_eq!(by_card.amounts, split.amounts);
    let by_card = by_card.receipt;
    assert_eq!(by_card.weight_deviation, 0);
    assert_ne!(by_card.digest(), receipt.digest());
    let lists = [
        vec![receipt.clone(), receipt.clone()],
        vec![receipt.clone(), by_card.clone()],
        vec![by_card.clone(), receipt.clone()],
        vec![by_card.clone(), by_card.clone()],
    ];
    let mut digests: Vec<_> = lists
        .iter()
        .map(|list| ApportionmentReceipt::digest_all(list))
        .collect();
    digests.sort_unstable();
    digests.dedup();
    assert_eq!(digests.len(), 4);
}

/// §14.13's totals: around 2^53, 2^54 and the largest i64, and fewer units than there are recipients.
fn totals() -> Vec<i64> {
    let near = |center: i64| (-2..=2).filter_map(move |step| center.checked_add(step));
    let large = [1 << 53, 1 << 54, i64::MAX].into_iter().flat_map(near);
    large.chain(0..=41).collect()
}

fn recipients(weights: &[u64]) -> Vec<RecipientWeight> {
    let to = |(ix, &weight): (u32, &u64)| RecipientWeight {
        component: ComponentIx(3 * ix + 1),
        weight,
    };
    (0..).zip(weights).map(to).collect()
}

/// What the apportioner gives when it is asked directly.
fn direct(total: i64, weights: &[u64]) -> Vec<i64> {
    let split = IntegerApportioner.apportion(column(), total.into(), &recipients(weights));
    let amounts = split.unwrap().amounts;
    let whole = |n: &i128| i64::try_from(*n).unwrap();
    amounts.iter().map(whole).collect()
}

const FIVE: [[u64; 5]; 6] = [
    [1, 1, 1, 1, 1],
    [0, 3, 0, 4, 0],
    [7, 0, 0, 0, 0],
    [1_000_000_007, 1_000_000_006, 1_000_000_007, 1, 0],
    [
        333_333_333,
        333_333_334,
        333_333_333,
        333_333_333,
        333_333_334,
    ],
    [1, 2, 3, 4, 5],
];

fn pair() -> TbpBasisPair {
    let card = DependencyRef {
        kind: ReferenceKind::parse("fixture-cut").unwrap(),
        digest: Digest32::of("fixture", b"assay"),
    };
    let gas = ["H2S", "CH4"].map(|name| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: vec![(1, 2), (16, 1)].into(),
        standard_state: ReferenceKind::parse("gas").unwrap(),
    });
    TbpBasisPair::new(&card, &gas).unwrap()
}

/// BD-054's split of a stream: every column of every slot and every trace, over one recipient, two and many.
#[test]
fn a_stream_is_split_as_the_apportioner_splits_each_column() {
    let pair = pair();
    let (cut, whole, carried) = (ComponentIx(71), ComponentIx(180), ComponentIx(181));
    let mut sets: Vec<Vec<u64>> = FIVE.iter().map(|five| five.to_vec()).collect();
    sets.extend([vec![7], vec![1, 1], vec![1; 40]]);
    for total in totals().into_iter().filter(|&total| total > 0) {
        let nmol = total % 1_000_000 + 499;
        let grains = |nmol: i64| ((nmol + 500) / 1000, ((nmol + 500) % 1000 - 500) as i16);
        let (umol, carry_nmol) = grains(nmol);
        let bulk_umol = [total, 0, total - 1, 1, 0, 0, 17];
        let feed = [
            (
                cut,
                MaterialAmount::Attributed {
                    bulk_umol,
                    ash_ug: total,
                },
            ),
            (
                whole,
                MaterialAmount::Species {
                    umol: total,
                    carry_nmol: 0,
                },
            ),
            (carried, MaterialAmount::Species { umol, carry_nmol }),
        ];
        let traces = [(TraceAccount::Mercury, total)];
        let stream = StreamInventory::new(pair.coarse(), feed, traces).unwrap();
        for weights in &sets {
            let split = stream
                .split(&IntegerApportioner, &recipients(weights))
                .unwrap();
            let bulk = bulk_umol.map(|amount| direct(amount, weights));
            let (all, carried_nmol) = (direct(total, weights), direct(nmol, weights));
            for (child, (_, part)) in split.children.iter().enumerate() {
                let row = part.rows().get(&cut).copied();
                let found = match row {
                    Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) => (bulk_umol, ash_ug),
                    None => ([0; 7], 0),
                    other => panic!("{other:?}"),
                };
                let expected = std::array::from_fn(|element| bulk[element][child]);
                assert_eq!(found, (expected, all[child]), "{total} {weights:?}");
                let nmol = |ix| match part.rows().get(&ix) {
                    Some(MaterialAmount::Species { umol, carry_nmol }) => {
                        i128::from(*umol) * 1000 + i128::from(*carry_nmol)
                    }
                    None => 0,
                    other => panic!("{other:?}"),
                };
                assert_eq!(nmol(whole), i128::from(all[child]) * 1000);
                assert_eq!(nmol(carried), i128::from(carried_nmol[child]));
                let mercury = part.traces().get(&TraceAccount::Mercury);
                assert_eq!(mercury.copied().unwrap_or(0), all[child]);
            }
        }
    }
}

/// BD-054's refinement of a stream by an assay's shapes: each cut of five degrees over its five.
#[test]
fn a_stream_is_refined_as_the_apportioner_splits_each_column() {
    let pair = pair();
    let totals = totals();
    let at = |parent: usize| (totals[parent % totals.len()], FIVE[parent % FIVE.len()]);
    let shapes: [_; 180] = std::array::from_fn(|parent| at(parent).1);
    let held = (0..180).filter(|&parent| at(parent).0 > 0);
    let row = |parent| {
        let bulk_umol = [at(parent).0; 7];
        let ash_ug = at(parent).0;
        let row = MaterialAmount::Attributed { bulk_umol, ash_ug };
        (ComponentIx(parent as u32), row)
    };
    let stream = StreamInventory::new(pair.coarse(), held.map(row), []).unwrap();
    let fine = stream.prolong_tbp(&pair, &shapes, &IntegerApportioner);
    let fine = fine.unwrap().inventory;
    for parent in 0..180 {
        let (total, weights) = at(parent);
        for (child, amount) in (0..).zip(direct(total, &weights)) {
            let row = fine.rows().get(&ComponentIx(parent as u32 * 5 + child));
            let bulk_umol = [amount; 7];
            let ash_ug = amount;
            let expected = MaterialAmount::Attributed { bulk_umol, ash_ug };
            assert_eq!(row.copied(), (amount > 0).then_some(expected), "{parent}");
        }
    }
}

/// A cut of known structure shares out the parts that exclude each other, and a whole is the sum of its parts (§14.11).
fn cut_of(total: i64) -> CutAmounts {
    use CutAccount::*;
    let mut cut = CutAmounts::default();
    for account in [Hydrogen, Nickel, Vanadium, Ash, IdealVolume] {
        cut[account] = total;
    }
    for (whole, part) in [(Sulfur, RefractorySulfur), (Nitrogen, BasicNitrogen)] {
        (cut[whole], cut[part]) = (total, total / 3);
    }
    (cut[Oxygen], cut[Acid]) = (total, total / 5);
    cut[Carbon] = total;
    for (class, of) in [
        (AromaticCarbon, 2),
        (OlefinicCarbon, 7),
        (NaphthenicCarbon, 5),
        (ParaffinicCarbon, 11),
    ] {
        cut[class] = total / of;
    }
    cut
}

/// The children of a cut, each amount from a question of its own.
fn children_of(cut: &CutAmounts, weights: &[u64]) -> Vec<CutAmounts> {
    use CutAccount::*;
    let mut children = vec![CutAmounts::default(); weights.len()];
    let mut give = |to: &[(CutAccount, i64)], total| {
        for (child, amount) in children.iter_mut().zip(direct(total, weights)) {
            for &(account, each) in to {
                child[account] += each * amount;
            }
        }
    };
    for account in [Hydrogen, Nickel, Vanadium, Ash, IdealVolume] {
        give(&[(account, 1)], cut[account]);
    }
    let carbon = [
        AromaticCarbon,
        OlefinicCarbon,
        NaphthenicCarbon,
        ParaffinicCarbon,
    ];
    for (whole, parts, each) in [
        (Sulfur, &[RefractorySulfur][..], 1),
        (Nitrogen, &[BasicNitrogen], 1),
        (Oxygen, &[Acid], 2),
        (Carbon, &carbon, 1),
    ] {
        let mut rest = cut[whole];
        for &part in parts {
            give(&[(part, 1), (whole, each)], cut[part]);
            rest -= each * cut[part];
        }
        give(&[(whole, 1)], rest);
    }
    children
}

const WEIGHTS: ElementWeights = ElementWeights([
    12_011_000, 1_007_940, 32_060_000, 14_007_000, 15_999_000, 58_693_000, 50_942_000,
]);

/// BD-052's split of a cut, and its map from five degrees to one.
#[test]
fn a_cut_and_a_table_of_cuts_are_split_as_the_apportioner_splits_each_part() {
    let name = |column: SplitColumn| Digest32::of("test.column", &column.key());
    for total in totals() {
        for weights in FIVE {
            let cut = cut_of(total);
            let split = cut.split(&IntegerApportioner, &WEIGHTS, name, &recipients(&weights));
            assert_eq!(split.unwrap().children, children_of(&cut, &weights));
        }
    }

    // A boiling curve that rises by these weights from degree to degree.
    let mut knots = vec![TbpKnot {
        temperature_c: -50,
        cumulative_yield: 0,
    }];
    let steps = (0..180).flat_map(|parent| FIVE[parent % FIVE.len()]);
    for (temperature_c, step) in (-49..).zip(steps) {
        let cumulative_yield = knots[knots.len() - 1].cumulative_yield + step;
        knots.push(TbpKnot {
            temperature_c,
            cumulative_yield,
        });
    }
    let shape = TbpShape::from_cumulative(&knots).unwrap();
    let totals = totals();
    let cuts: Vec<_> = (0..180).map(|k| cut_of(totals[k % totals.len()])).collect();
    let table = CutTable::new(TbpGrid::FiveDegrees, cuts.clone()).unwrap();
    let map = BasisMap::prolongation(shape.clone(), WEIGHTS);
    let fine = map.apply(&table, &IntegerApportioner).unwrap();
    let expected = cuts.iter().zip(shape.weights());
    let expected: Vec<_> = expected
        .flat_map(|(cut, weights)| children_of(cut, weights))
        .collect();
    assert_eq!(fine.table.cuts(), expected);
    // Each receipt gives what it says, without a float.
    for receipt in &fine.receipts {
        let split =
            IntegerApportioner.apportion(receipt.column, receipt.total, &receipt.recipients);
        assert!(receipt.verify(&split.unwrap().amounts));
    }
}
