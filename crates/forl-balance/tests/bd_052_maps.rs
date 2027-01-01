//! BD-052: the maps of forl-basis with the integer rule of this crate, beside the map that a whole stream takes.

use forl_balance::IntegerApportioner;
use forl_basis::cut::{CutAccount::*, CutAmounts, CutSplitError, ElementWeights, SplitColumn};
use forl_basis::map::{BasisMap, BasisMapError, CutTable};
use forl_basis::{ComponentIx, TbpBasisPair, TbpGrid, TbpKnot, TbpShape};
use forl_stream::{MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind};

const WEIGHTS: ElementWeights = ElementWeights([
    12_010_700, 1_007_940, 32_060_000, 14_006_700, 15_999_400, 58_693_400, 50_941_500,
]);

/// The shares of the five children of every cut are 1, 3, 3, 0 and 2.
fn shape() -> TbpShape {
    let mut sum = 0;
    let mut knots = vec![];
    for degree in 0..=900 {
        knots.push(TbpKnot {
            temperature_c: degree - 50,
            cumulative_yield: sum,
        });
        sum += [1, 3, 3, 0, 2][degree as usize % 5];
    }
    TbpShape::from_cumulative(&knots).unwrap()
}

fn table(cuts: &[(usize, CutAmounts)]) -> CutTable {
    let mut all = vec![CutAmounts::default(); 180];
    for &(bin, cut) in cuts {
        all[bin] = cut;
    }
    CutTable::new(TbpGrid::FiveDegrees, all).unwrap()
}

/// Elements that have no parts go to the same children by either map, to the last atom.
#[test]
fn a_table_and_a_stream_are_refined_alike() {
    let shape = shape();
    assert_eq!(shape.weights()[71], [1, 3, 3, 0, 2]);
    let card = DependencyRef {
        kind: ReferenceKind::parse("fixture-cut").unwrap(),
        digest: Digest32::of("fixture", b"assay"),
    };
    let pair = TbpBasisPair::new(&card, &[]).unwrap();
    let mut cuts = Vec::new();
    let mut rows = Vec::new();
    for bin in (0..180).step_by(7) {
        let n = bin as i64;
        let bulk_umol = [
            i64::MAX - n,
            3 + n * n,
            319 * n,
            71,
            1,
            n % 7,
            (1 << 54) - 1,
        ];
        let mut cut = CutAmounts::default();
        cut.0[..7].copy_from_slice(&bulk_umol);
        cut[Ash] = 13 * n;
        cuts.push((bin, cut));
        let ash_ug = 13 * n;
        rows.push((
            ComponentIx(bin as u32),
            MaterialAmount::Attributed { bulk_umol, ash_ug },
        ));
    }
    let coarse = table(&cuts);
    let map = BasisMap::prolongation(shape.clone(), WEIGHTS);
    let fine = map.apply(&coarse, &IntegerApportioner).unwrap();
    let feed = StreamInventory::new(pair.coarse(), rows, []).unwrap();
    let stream = feed
        .prolong_tbp(&pair, shape.weights(), &IntegerApportioner)
        .unwrap()
        .inventory;
    for (bin, cut) in fine.table.cuts().iter().enumerate() {
        let of_the_stream = match stream.rows().get(&ComponentIx(bin as u32)) {
            Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) => (*bulk_umol, *ash_ug),
            Some(other) => panic!("{other:?}"),
            None => ([0; 7], 0),
        };
        assert_eq!((cut.0[..7].try_into().unwrap(), cut[Ash]), of_the_stream);
    }
    let back = BasisMap::restriction().apply(&fine.table, &IntegerApportioner);
    assert_eq!(back.unwrap().table, coarse);
    // Whoever keeps the receipts can replay every split and knows which column each was.
    assert!(!fine.receipts.is_empty());
    let mut columns: Vec<_> = fine.receipts.iter().map(|r| r.column).collect();
    columns.sort();
    columns.dedup();
    assert_eq!(columns.len(), fine.receipts.len());
}

/// 4 µmol of sulfur, 3 of them hard to remove, over 1, 3, 3 and 0 shares of 7. Split alone, the first child would get none of the
/// sulfur and one of its hard part.
#[test]
fn a_child_has_the_sulfur_for_its_refractory_part() {
    let mut knots = vec![(-50, 0), (305, 355), (306, 356), (307, 359), (308, 362)];
    knots.extend([(310, 362), (850, 902)]);
    let knots: Vec<_> = knots
        .into_iter()
        .map(|(temperature_c, cumulative_yield)| TbpKnot {
            temperature_c,
            cumulative_yield,
        })
        .collect();
    let map = BasisMap::prolongation(TbpShape::from_cumulative(&knots).unwrap(), WEIGHTS);
    let mut cut = CutAmounts::default();
    (cut[Sulfur], cut[RefractorySulfur]) = (4, 3);
    let coarse = table(&[(71, cut)]);
    let fine = map.apply(&coarse, &IntegerApportioner).unwrap().table;
    let children = &fine.cuts()[355..360];
    let of = |account| children.iter().map(|c| c[account]).collect::<Vec<_>>();
    assert_eq!(of(Sulfur), [1, 2, 1, 0, 0]);
    assert_eq!(of(RefractorySulfur), [1, 1, 1, 0, 0]);
    let back = BasisMap::restriction().apply(&fine, &IntegerApportioner);
    assert_eq!(back.unwrap().table, coarse);

    // Both atoms of oxygen weigh 31 whole µg, and by themselves 15 each: no children can hold the coke.
    let (mut cut, bin) = (CutAmounts::default(), 0);
    (cut[Oxygen], cut[ConradsonCarbon]) = (2, 31);
    let error = map.apply(&table(&[(bin, cut)]), &IntegerApportioner);
    let error = error.unwrap_err();
    assert_eq!(
        error,
        BasisMapError::Split {
            map: map.steps().next().unwrap(),
            cut: ComponentIx(0),
            error: CutSplitError::NoChildren(ConradsonCarbon)
        }
    );
    assert_ne!(
        SplitColumn::Account(Sulfur).key(),
        SplitColumn::Unclassified(Sulfur).key()
    );
}
