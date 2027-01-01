//! BD-052: the accounts of a cut, their bounds, and the maps between the two grids. The integer rule that forl-balance owns is written
//! out here once more, because this crate cannot depend on that one. `forl-balance/tests/bd_052_maps.rs` holds the maps to the real one.

use forl_basis::cut::{
    CutAccount, CutAccount::*, CutAmounts, CutSplitError, ElementWeights, OxygenEvidence,
    SplitColumn,
};
use forl_basis::map::{BasisMap, BasisMapError, CutTable};
use forl_basis::{
    ColumnSplit, ComponentIx, ExactApportioner, RecipientWeight, TbpGrid, TbpKnot, TbpShape,
};
use forl_types::{Digest32, Encoder, FixKind, Refusal};
use std::cell::Cell;
use std::collections::BTreeSet;

/// Carbon, hydrogen, sulfur, nitrogen, oxygen, nickel, vanadium.
const WEIGHTS: ElementWeights = ElementWeights([
    12_010_700, 1_007_940, 32_060_000, 14_006_700, 15_999_400, 58_693_400, 50_941_500,
]);

/// Whole shares, and what is left goes to the largest remainders, the first of equals first.
struct Plain;

#[derive(Clone, Debug, Eq, PartialEq)]
struct NoWeight;

fn plain(total: i128, to: &[RecipientWeight]) -> Result<Box<[i128]>, NoWeight> {
    let all: i128 = to.iter().map(|r| i128::from(r.weight)).sum();
    if all == 0 {
        return Err(NoWeight);
    }
    let product = |r: &RecipientWeight| total * i128::from(r.weight);
    let mut shares: Vec<_> = to.iter().map(|r| product(r) / all).collect();
    let mut order: Vec<_> = (0..to.len()).collect();
    order.sort_by_key(|i| (std::cmp::Reverse(product(&to[*i]) % all), *i));
    let left = total - shares.iter().sum::<i128>();
    order
        .iter()
        .take(left as usize)
        .for_each(|i| shares[*i] += 1);
    Ok(shares.into())
}

impl ExactApportioner for Plain {
    type Receipt = (Digest32, i128);
    type Error = NoWeight;
    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<Self::Receipt>, NoWeight> {
        Ok(ColumnSplit {
            amounts: plain(total, recipients)?,
            receipt: (column, total),
        })
    }
}

fn cut(amounts: &[(CutAccount, i64)]) -> CutAmounts {
    let mut cut = CutAmounts::default();
    for &(account, amount) in amounts {
        cut[account] = amount;
    }
    cut
}

/// A cut in which every account holds something and every bound has room.
fn honest() -> CutAmounts {
    cut(&[
        (Carbon, 6000),
        (Hydrogen, 10_500),
        (Sulfur, 30),
        (Nitrogen, 8),
        (Oxygen, 9),
        (Nickel, 1),
        (Vanadium, 2),
        (Ash, 7),
        (RefractorySulfur, 11),
        (BasicNitrogen, 3),
        (AromaticCarbon, 1500),
        (OlefinicCarbon, 20),
        (NaphthenicCarbon, 1700),
        (ParaffinicCarbon, 900),
        (ConradsonCarbon, 4000),
        (Asphaltenes, 1500),
        (Acid, 4),
        (IdealVolume, 95_000),
    ])
}

fn recipients(weights: &[u64]) -> Vec<RecipientWeight> {
    let to = |(i, &weight)| RecipientWeight {
        component: ComponentIx(i as u32),
        weight,
    };
    weights.iter().enumerate().map(to).collect()
}

fn split<A: ExactApportioner>(
    cut: &CutAmounts,
    kernel: &A,
    weights: &[u64],
) -> Result<Vec<CutAmounts>, CutSplitError<A::Error>> {
    let name = |column: SplitColumn| Digest32::of("test.column", &column.key());
    let split = cut.split(kernel, &WEIGHTS, name, &recipients(weights))?;
    Ok(split.children)
}

/// The bounds, written without the crate's own code.
fn holds(cut: &CutAmounts) -> bool {
    let n = |account| i128::from(cut[account]);
    let atoms = [Carbon, Hydrogen, Sulfur, Nitrogen, Oxygen, Nickel, Vanadium];
    let pg: i128 = atoms
        .iter()
        .zip(WEIGHTS.0)
        .map(|(a, w)| n(*a) * i128::from(w))
        .sum();
    let ug = |account| n(account) * 1_000_000;
    let mass = pg + ug(Ash);
    CutAccount::ALL.iter().all(|a| cut[*a] >= 0)
        && n(RefractorySulfur) <= n(Sulfur)
        && n(BasicNitrogen) <= n(Nitrogen)
        && n(AromaticCarbon) + n(OlefinicCarbon) + n(NaphthenicCarbon) + n(ParaffinicCarbon)
            <= n(Carbon)
        && 2 * n(Acid) <= n(Oxygen)
        && ug(ConradsonCarbon) <= mass
        && ug(Asphaltenes) <= mass
}

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        // SplitMix64.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> i64 {
        (self.next() % n) as i64
    }

    /// Often nothing, often a few units, sometimes a tank full.
    fn amount(&mut self) -> i64 {
        let size = [1, 1, 8, 1000, 1 << 40][self.below(5) as usize];
        self.below(size)
    }

    fn cut(&mut self) -> CutAmounts {
        let mut cut = CutAmounts::default();
        for account in [Hydrogen, Nickel, Vanadium, Ash, IdealVolume] {
            cut[account] = self.amount();
        }
        for (whole, parts) in [
            (Sulfur, &[RefractorySulfur][..]),
            (Nitrogen, &[BasicNitrogen]),
            (
                Carbon,
                &[
                    AromaticCarbon,
                    OlefinicCarbon,
                    NaphthenicCarbon,
                    ParaffinicCarbon,
                ],
            ),
        ] {
            cut[whole] = self.amount();
            for part in parts {
                cut[*part] = self.amount();
                cut[whole] += cut[*part];
            }
        }
        cut[Acid] = self.amount();
        cut[Oxygen] = 2 * cut[Acid] + self.amount();
        let ug = (cut.mass_fg(&WEIGHTS) / 1_000_000_000) as i64;
        // Every other one weighs as much as it can, less what whole units need.
        for account in [ConradsonCarbon, Asphaltenes] {
            cut[account] = match self.below(4) {
                0 => 0,
                1 => (ug - 5).max(0),
                _ => self.below(ug.max(1) as u64),
            };
        }
        cut
    }

    fn table(&mut self, grid: TbpGrid) -> CutTable {
        let cuts = (0..grid.bins()).map(|_| self.cut()).collect();
        CutTable::new(grid, cuts).unwrap()
    }

    /// A boiling curve with a reading every five degrees and some between, so that the children differ.
    fn shape(&mut self) -> TbpShape {
        let mut sum = 0;
        let mut knots = vec![TbpKnot {
            temperature_c: -50,
            cumulative_yield: 0,
        }];
        for temperature_c in -49..=850 {
            if self.below(3) == 0 || temperature_c % 5 == 0 {
                sum += 1 + self.below(50) as u64;
                knots.push(TbpKnot {
                    temperature_c,
                    cumulative_yield: sum,
                });
            }
        }
        TbpShape::from_cumulative(&knots).unwrap()
    }
}

fn even() -> TbpShape {
    let knot = |temperature_c, cumulative_yield| TbpKnot {
        temperature_c,
        cumulative_yield,
    };
    TbpShape::from_cumulative(&[knot(-50, 0), knot(850, 900)]).unwrap()
}

// ---------------------------------------------------------------------------------------------------------------------
// One cut: its bounds, its mixtures and its children
// ---------------------------------------------------------------------------------------------------------------------

/// A quota in floating point.
struct Float;

impl ExactApportioner for Float {
    type Receipt = (Digest32, i128);
    type Error = NoWeight;
    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<Self::Receipt>, NoWeight> {
        let all: f64 = recipients.iter().map(|r| r.weight as f64).sum();
        let quota = |r: &RecipientWeight| (total as f64 * (r.weight as f64 / all)).round() as i128;
        Ok(ColumnSplit {
            amounts: recipients.iter().map(quota).collect(),
            receipt: (column, total),
        })
    }
}

/// The tabbed lines of a fixture, without its notes.
fn cases(file: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    let lines = file.lines().filter(|line| !line.starts_with('#'));
    lines.map(|line| line.split('\t').collect())
}

fn amounts(text: &str) -> CutAmounts {
    let mut cut = CutAmounts::default();
    for pair in text.split_whitespace() {
        let (name, amount) = pair.split_once('=').unwrap();
        let account = CutAccount::ALL
            .into_iter()
            .find(|a| format!("{a:?}") == name);
        cut[account.unwrap()] = amount.parse().unwrap();
    }
    cut
}

/// One line for the script `bd_052_basis_maps.sh`, which keeps it as evidence.
fn log(file: &str, case: &[&str], refusal: Option<&Refusal>, output: &str) {
    let output_digest = Digest32::of_content(output.as_bytes());
    let input = Digest32::of_content(case.join("\t").as_bytes());
    let refused = refusal.map_or(String::new(), |r| {
        format!(
            r#", "code": {}, "key": "{}", "class": "{:?}", "exit": {}, "owner": "{}", "raised_by": "{}", "fix": {:?}, "subcase": null, "what": {:?}"#,
            r.code().value(),
            r.key(),
            r.class(),
            r.exit().value(),
            r.owner(),
            r.raised_by(),
            format!("{:?}", r.fix()),
            r.what(),
        )
    });
    println!(
        r#"case {{"fixture": "{file}", "case": "{}", "input": "{input}", "output": "{output_digest}"{refused}}}"#,
        case[0]
    );
}

#[test]
fn every_cut_of_the_fixtures_is_judged_as_it_says() {
    const HONEST: &str = include_str!("../../../tests/fixtures/bd_052/honest/cuts.tsv");
    const PLANTED: &str = include_str!("../../../tests/fixtures/bd_052/planted/cuts.tsv");
    let check = |case: &[&str]| {
        let evidence = match case[1] {
            "Declared" => OxygenEvidence::Declared,
            "Measured" => OxygenEvidence::Measured,
            "Unmeasured" => OxygenEvidence::Unmeasured,
            other => panic!("{other}"),
        };
        amounts(case[2]).check(&WEIGHTS, evidence)
    };
    for case in cases(HONEST) {
        let found = format!("{:?}", check(&case).unwrap());
        assert_eq!(found, case[3], "{}", case[0]);
        assert_eq!(holds(&amounts(case[2])), found == "None", "{}", case[0]);
        log("honest/cuts.tsv", &case, None, &found);
    }
    for case in cases(PLANTED) {
        let error = check(&case).unwrap_err();
        assert_eq!(format!("{error:?}"), case[3], "{}", case[0]);
        assert!(!holds(&amounts(case[2])), "{}", case[0]);
        let refusal = error.to_refusal().unwrap();
        assert_eq!(refusal.key(), "attribute_inconsistency");
        assert_eq!(
            (refusal.exit().value(), refusal.raised_by()),
            (3, "forl-basis")
        );
        log("planted/cuts.tsv", &case, Some(&refusal), case[3]);
    }
}

#[test]
fn every_split_of_the_fixtures_ends_as_it_says() {
    const HONEST: &str = include_str!("../../../tests/fixtures/bd_052/honest/splits.tsv");
    const PLANTED: &str = include_str!("../../../tests/fixtures/bd_052/planted/splits.tsv");
    let children = |case: &[&str]| {
        let weights: Vec<u64> = case[1].split(',').map(|w| w.parse().unwrap()).collect();
        let cut = amounts(case[3]);
        match case[2] {
            "Integer" => split(&cut, &Plain, &weights),
            "Float" => split(&cut, &Float, &weights),
            other => panic!("{other}"),
        }
    };
    for case in cases(HONEST) {
        let expected: Vec<_> = case[4].split('|').map(amounts).collect();
        assert_eq!(children(&case).unwrap(), expected, "{}", case[0]);
        let whole = expected
            .iter()
            .try_fold(CutAmounts::default(), CutAmounts::mixed);
        assert_eq!(whole, Some(amounts(case[3])), "{}", case[0]);
        log("honest/splits.tsv", &case, None, case[4]);
    }
    for case in cases(PLANTED) {
        let error = children(&case).unwrap_err();
        assert_eq!(format!("{error:?}"), case[4], "{}", case[0]);
        let error = BasisMapError::Split {
            map: BasisMap::restriction().digest(),
            cut: ComponentIx(71),
            error,
        };
        let refusal = error.to_refusal().unwrap().unwrap();
        assert_eq!(refusal.key(), "nonconservative_basis_map");
        assert_eq!(
            (refusal.exit().value(), refusal.raised_by()),
            (3, "forl-basis")
        );
        assert_eq!(refusal.fix(), &FixKind::FixBasisMap);
        log("planted/splits.tsv", &case, Some(&refusal), case[4]);
    }
    // Whom nobody has a share for, the kernel refuses by itself. An empty cut asks for nothing.
    let error = split(&honest(), &Plain, &[0, 0]).unwrap_err();
    assert_eq!(error, CutSplitError::Apportionment(NoWeight));
    let nothing = split(&CutAmounts::default(), &Plain, &[0, 0]);
    assert_eq!(nothing.unwrap(), [CutAmounts::default(); 2]);
}

#[test]
fn mixing_does_not_care_for_the_order_and_never_wraps() {
    let mut random = Random(52);
    for _ in 0..200 {
        let mut cuts: Vec<_> = (0..7).map(|_| random.cut()).collect();
        let sum = |cuts: &[CutAmounts]| {
            let nothing = CutAmounts::default();
            cuts.iter().try_fold(nothing, |sum, cut| sum.mixed(cut))
        };
        let all = sum(&cuts).unwrap();
        assert!(holds(&all), "bounds that hold in each hold in the mixture");
        cuts.rotate_left(3);
        cuts.swap(0, 5);
        assert_eq!(sum(&cuts).unwrap(), all);
        let halves = (sum(&cuts[..4]).unwrap(), sum(&cuts[4..]).unwrap());
        assert_eq!(halves.0.mixed(&halves.1).unwrap(), all);
    }
    for account in CutAccount::ALL {
        let full = cut(&[(account, i64::MAX)]);
        assert_eq!(full.mixed(&CutAmounts::default()), Some(full));
        assert_eq!(full.mixed(&cut(&[(account, 1)])), None);
    }
}

/// What a broken kernel does to the split with this number.
#[derive(Clone, Copy, Debug)]
enum Break {
    Loses,
    Makes,
    MakesTwoToThe64,
    MovesToNobody,
    BelowZero,
    LeavesOneOut,
}

struct Broken {
    how: Break,
    at: usize,
    seen: Cell<usize>,
}

impl ExactApportioner for Broken {
    type Receipt = ();
    type Error = NoWeight;
    fn apportion(
        &self,
        _: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<()>, NoWeight> {
        let mut amounts = plain(total, recipients)?;
        if self.seen.replace(self.seen.get() + 1) == self.at {
            let most = (0..amounts.len()).max_by_key(|i| amounts[*i]).unwrap();
            match self.how {
                Break::Loses => amounts[most] -= 1,
                Break::Makes => amounts[most] += 1,
                // In 64 bits this adds up to the total.
                Break::MakesTwoToThe64 => {
                    let most = i128::from(i64::MAX);
                    amounts = [most, most, 2, total, 0].into();
                }
                // The total stays, but somebody without a share gets one.
                Break::MovesToNobody => {
                    amounts[most] -= 1;
                    amounts[4] += 1;
                }
                // The total stays here too, and both have a weight.
                Break::BelowZero => amounts = [-1, total + 1, 0, 0, 0].into(),
                Break::LeavesOneOut => amounts = amounts[..4].into(),
            }
        }
        Ok(ColumnSplit {
            amounts,
            receipt: (),
        })
    }
}

#[test]
fn a_map_that_loses_or_moves_one_unit_of_any_account_refuses_104() {
    let mut cuts = vec![CutAmounts::default(); 180];
    cuts[71] = honest();
    let table = CutTable::new(TbpGrid::FiveDegrees, cuts).unwrap();
    // Four children share, and the last one has nothing to boil.
    let mut knots = vec![(-50, 0), (305, 355)];
    knots.extend([(306, 356), (307, 359), (308, 363), (309, 364), (310, 364)]);
    knots.push((850, 904));
    let knots: Vec<_> = knots
        .into_iter()
        .map(|(temperature_c, cumulative_yield)| TbpKnot {
            temperature_c,
            cumulative_yield,
        })
        .collect();
    let map = BasisMap::prolongation(TbpShape::from_cumulative(&knots).unwrap(), WEIGHTS);
    let apply = |how, at| {
        let seen = Cell::new(0);
        let kernel = Broken { how, at, seen };
        (map.apply(&table, &kernel), kernel.seen.get())
    };
    // Eight parts, the four remainders of their wholes, five accounts by themselves, and two that are weighed.
    let splits = 7 + 4 + 5 + 2;
    let (whole, asked) = apply(Break::Loses, splits);
    assert_eq!(asked, splits);
    let back = BasisMap::restriction().apply(&whole.unwrap().table, &Plain);
    assert_eq!(back.unwrap().table, table);
    for how in [
        Break::Loses,
        Break::Makes,
        Break::MakesTwoToThe64,
        Break::MovesToNobody,
        Break::BelowZero,
        Break::LeavesOneOut,
    ] {
        for at in 0..splits {
            let error = apply(how, at).0.unwrap_err();
            assert!(
                matches!(
                    error,
                    BasisMapError::Split {
                        cut: ComponentIx(71),
                        error: CutSplitError::NotConserved { .. },
                        ..
                    }
                ),
                "{how:?} at {at}: {error:?}"
            );
            let refusal = error.to_refusal().unwrap().unwrap();
            assert_eq!(refusal.key(), "nonconservative_basis_map");
            assert_eq!(
                (refusal.exit().value(), refusal.raised_by()),
                (3, "forl-basis")
            );
            assert_eq!(refusal.fix(), &FixKind::FixBasisMap);
        }
    }
}

/// A receipt names what was split. If two amounts had one name, one receipt could stand for the other.
#[test]
fn every_amount_of_a_cut_has_a_name_of_its_own() {
    let both = |account| {
        [
            SplitColumn::Account(account),
            SplitColumn::Unclassified(account),
        ]
    };
    let names = CutAccount::ALL.into_iter().flat_map(both);
    let names: BTreeSet<_> = names.map(SplitColumn::key).collect();
    assert_eq!(names.len(), 36);
}

// ---------------------------------------------------------------------------------------------------------------------
// The maps
// ---------------------------------------------------------------------------------------------------------------------

/// INV-SP-03: 10,000 tables of 180 cuts would take minutes in a build without optimisation. These are as many cuts as 56 of them, and
/// `forl-balance/tests/bd_052_roundtrip.rs` takes 10,000 streams there and back.
#[test]
fn what_was_refined_comes_back_and_every_child_keeps_the_bounds() {
    let mut random = Random(1);
    let mut uneven = 0;
    for _ in 0..56 {
        let coarse = random.table(TbpGrid::FiveDegrees);
        let map = BasisMap::prolongation(random.shape(), WEIGHTS);
        let mapped = map.apply(&coarse, &Plain).unwrap();
        let (fine, receipts) = (mapped.table, mapped.receipts);
        assert_eq!((fine.grid(), fine.cuts().len()), (TbpGrid::OneDegree, 900));
        assert!(coarse.cuts().iter().all(holds) && fine.cuts().iter().all(holds));
        assert!(!receipts.is_empty());
        let there_and_back = BasisMap::restriction().after(&map).unwrap();
        assert_eq!(there_and_back.apply(&coarse, &Plain).unwrap().table, coarse);
        uneven += (0..180)
            .filter(|&p| fine.cuts()[5 * p] != fine.cuts()[5 * p + 1])
            .count();
        // Back and there is something else: the coarse table does not know how its cuts were made up.
        let other = random.table(TbpGrid::OneDegree);
        let lost = map.after(&BasisMap::restriction()).unwrap();
        assert_ne!(lost.apply(&other, &Plain).unwrap().table, other);
    }
    assert!(
        uneven > 5000,
        "{uneven} cuts whose first two children differ"
    );
}

#[test]
fn a_restriction_adds_five_children_and_refuses_what_no_account_can_hold() {
    let mut cuts = vec![CutAmounts::default(); 900];
    for (i, cut) in cuts.iter_mut().enumerate() {
        for (k, account) in CutAccount::ALL.into_iter().enumerate() {
            cut[account] = (i * 100 + k) as i64;
        }
    }
    let fine = CutTable::new(TbpGrid::OneDegree, cuts.clone()).unwrap();
    let coarse = BasisMap::restriction().apply(&fine, &Plain).unwrap();
    assert!(coarse.receipts.is_empty());
    for (parent, cut) in coarse.table.cuts().iter().enumerate() {
        for (k, account) in CutAccount::ALL.into_iter().enumerate() {
            assert_eq!(cut[account], (5 * (500 * parent + 200 + k)) as i64);
        }
    }
    cuts[359][Vanadium] = i64::MAX;
    let full = CutTable::new(TbpGrid::OneDegree, cuts).unwrap();
    let error = BasisMap::restriction().apply(&full, &Plain).unwrap_err();
    assert_eq!(error, BasisMapError::OutOfRange(ComponentIx(71)));
    assert_eq!(error.to_refusal().unwrap().unwrap().code().value(), 104);
}

#[test]
fn a_map_takes_only_a_table_of_its_own_basis() {
    let map = BasisMap::prolongation(even(), WEIGHTS);
    let fine = CutTable::new(TbpGrid::OneDegree, vec![honest(); 900]).unwrap();
    let error = map.apply(&fine, &Plain).unwrap_err();
    assert_eq!(error, BasisMapError::OtherBasis);
    assert!(map.after(&map).is_none());
    assert!(
        BasisMap::identity(TbpGrid::OneDegree)
            .after(&BasisMap::restriction())
            .is_none()
    );
    assert!(CutTable::new(TbpGrid::OneDegree, vec![honest(); 180]).is_none());
    // The kernel's own refusal is not turned into a 104.
    let knots =
        [(-50, 0), (0, 1), (5, 1), (850, 2)].map(|(temperature_c, cumulative_yield)| TbpKnot {
            temperature_c,
            cumulative_yield,
        });
    let gap = BasisMap::prolongation(TbpShape::from_cumulative(&knots).unwrap(), WEIGHTS);
    let coarse = CutTable::new(TbpGrid::FiveDegrees, vec![honest(); 180]).unwrap();
    let error = gap.apply(&coarse, &Plain).unwrap_err();
    assert_eq!(error.kernel(), Some(&NoWeight));
    assert_eq!(error.to_refusal().unwrap(), None);
}

#[test]
fn the_digest_of_a_table_covers_every_cut_and_the_grid() {
    let table = |grid: TbpGrid, bin: usize| {
        let mut cuts = vec![CutAmounts::default(); usize::from(grid.bins())];
        cuts[bin][Nickel] = 1;
        CutTable::new(grid, cuts).unwrap().digest()
    };
    let grids = [TbpGrid::FiveDegrees, TbpGrid::OneDegree];
    let all: BTreeSet<_> = grids
        .into_iter()
        .flat_map(|grid| [0, 1, 179].map(|bin| table(grid, bin)))
        .collect();
    assert_eq!(all.len(), 6);
    let empty = |grid: TbpGrid| vec![CutAmounts::default(); usize::from(grid.bins())];
    let nothing = CutTable::new(grids[0], empty(grids[0])).unwrap();
    assert!(!all.contains(&nothing.digest()));
}

/// 10,000 chains of three to eight registered maps, each with a generated table: wherever the brackets stand, they are the same map
/// and give the same bytes.
#[test]
fn brackets_change_neither_the_digest_nor_the_table() {
    let mut random = Random(7);
    let refining: Vec<_> = (0..4)
        .map(|_| BasisMap::prolongation(random.shape(), WEIGHTS))
        .collect();
    let restriction = BasisMap::restriction();
    let grids = [TbpGrid::OneDegree, TbpGrid::FiveDegrees];
    let stay = grids.map(BasisMap::identity);
    // Two filled cuts, as a narrow product has few.
    let tables: Vec<[CutTable; 2]> = (0..50)
        .map(|_| {
            grids.map(|grid| {
                let mut cuts = vec![CutAmounts::default(); usize::from(grid.bins())];
                for _ in 0..2 {
                    cuts[random.below(u64::from(grid.bins())) as usize] = random.cut();
                }
                CutTable::new(grid, cuts).unwrap()
            })
        })
        .collect();
    let mut digests = BTreeSet::new();
    let mut names = BTreeSet::new();
    for chain in 0..10_000 {
        let start = random.below(2) as usize;
        let mut at = start;
        let length = 3 + random.below(6) as usize;
        let mut maps = Vec::new();
        let mut name = vec![start];
        for _ in 0..length {
            let (kind, map) = match (at, random.below(3)) {
                (_, 0) => (0, &stay[at]),
                (0, _) => (1, &restriction),
                _ => {
                    let which = random.below(4) as usize;
                    (2 + which, &refining[which])
                }
            };
            at = usize::from(map.target() == TbpGrid::FiveDegrees);
            name.push(kind);
            maps.push(map.clone());
        }
        // One after the other from the left; and in two halves, each from the right.
        let left = maps[1..]
            .iter()
            .fold(maps[0].clone(), |all, next| next.after(&all).unwrap());
        let join = |maps: &[BasisMap]| {
            let (last, rest) = maps.split_last().unwrap();
            let before = |all: BasisMap, before| all.after(before).unwrap();
            rest.iter().rev().fold(last.clone(), before)
        };
        let half = 1 + random.below(length as u64 - 1) as usize;
        let halves = join(&maps[half..]).after(&join(&maps[..half])).unwrap();
        assert_eq!(left.digest(), halves.digest());
        assert_eq!(left.steps().len(), length);
        assert!(left.steps().eq(halves.steps()));
        assert_eq!(left.source(), maps[0].source());
        assert_eq!(left.target(), maps[length - 1].target());
        let new = names.insert(name);
        assert_eq!(new, digests.insert(left.digest()), "one name, one digest");
        let table = &tables[chain % tables.len()][start];
        let mapped = left.apply(table, &Plain).unwrap();
        assert_eq!(mapped, halves.apply(table, &Plain).unwrap());
        // And the maps one by one, without any that is put together.
        if chain % 10 == 0 {
            let one = |table: CutTable, map: &BasisMap| map.apply(&table, &Plain).unwrap().table;
            let one_by_one = maps.iter().fold(table.clone(), one);
            assert_eq!(mapped.table, one_by_one);
        }
    }
    assert!(digests.len() > 4000, "{} different maps", digests.len());
}

/// The digest of three different maps, whichever two are joined first. It covers the sequence of registered maps and never the digest
/// of a pair, which would depend on the brackets.
#[test]
fn the_digest_is_that_of_the_flat_sequence() {
    let h = BasisMap::prolongation(even(), WEIGHTS);
    let g = BasisMap::restriction();
    let f = BasisMap::prolongation(Random(3).shape(), WEIGHTS);
    let flat = f.after(&g).unwrap().after(&h).unwrap();
    assert_eq!(
        f.after(&g.after(&h).unwrap()).unwrap().digest(),
        flat.digest()
    );
    let single = |map: &BasisMap| map.steps().next().unwrap();
    assert!(flat.steps().eq([single(&h), single(&g), single(&f)]));
    let written_out = |maps: &[&BasisMap]| {
        let mut record = Encoder::new();
        record.field(&(maps.len() as u64).to_le_bytes());
        for map in maps {
            record.field(single(map).as_bytes());
        }
        Digest32::of("forl.basis-map.provisional.v1", &record.into_bytes())
    };
    assert_eq!(flat.digest(), written_out(&[&h, &g, &f]));
    assert_eq!(
        flat.digest().to_string(),
        "e4b381d13bdc616da8242d0fd5142350453493c4879039c6925f519a2f185e63",
        "a changed digest is a changed map: give the basis a new revision"
    );
    // The same three in another order.
    let swapped = h.after(&g).unwrap().after(&f).unwrap();
    assert_ne!(swapped.digest(), flat.digest());
    // The atomic weights belong to the map, since they decide how much a child can hold.
    let mut other = WEIGHTS;
    other.0[0] += 1;
    assert_ne!(BasisMap::prolongation(even(), other).digest(), h.digest());
    // An identity is a map like every other, and it counts.
    let stays = BasisMap::identity(TbpGrid::OneDegree);
    let longer = stays.after(&flat).unwrap().digest();
    assert_eq!(longer, written_out(&[&h, &g, &f, &stays]));
    let stays = BasisMap::identity(TbpGrid::FiveDegrees);
    let longer = flat.after(&stays).unwrap().digest();
    assert_eq!(longer, written_out(&[&stays, &h, &g, &f]));
}
