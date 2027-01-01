use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_basis::{
    ColumnSplit, ComponentIx, ComponentKind, ExactApportioner, RecipientWeight, TbpBasisPair,
};
use forl_stream::{MaterialAmount, SplitError, StreamInventory, TbpProjectionError, TraceAccount};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use std::cell::Cell;
use std::collections::BTreeMap;

fn pair() -> TbpBasisPair {
    let card = DependencyRef {
        kind: ReferenceKind::parse("fixture-cut").unwrap(),
        digest: Digest32::of("fixture", b"assay"),
    };
    let named = ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse("H2S").unwrap(),
        atoms: vec![(1, 2), (16, 1)].into(),
        standard_state: ReferenceKind::parse("gas").unwrap(),
    };
    TbpBasisPair::new(&card, &[named]).unwrap()
}

#[test]
fn refine_then_restrict_reconstructs_the_entire_feed() {
    let pair = pair();
    let mut rows = Vec::new();
    let mut traces = Vec::new();
    let mut shapes = [[0; 5]; 180];
    for b in 0..180u32 {
        let n = i64::from(b);
        if b % 3 != 0 {
            rows.push((
                ComponentIx(b),
                MaterialAmount::Attributed {
                    bulk_umol: [1, 3 + n, n * 319, 71, 53, n % 7, 17],
                    ash_ug: n * 13,
                },
            ));
        }
        if b % 2 == 0 {
            traces.push((TraceAccount::OrganicChlorine(ComponentIx(b)), 1 + n));
        }
        shapes[b as usize] = [0, 2, u64::from(b + 1), 7, 2];
    }
    let gas = MaterialAmount::Species {
        umol: 11,
        carry_nmol: -49,
    };
    rows.push((ComponentIx(180), gas));
    traces.push((TraceAccount::CalciumChloride, 701));
    let feed = StreamInventory::new(pair.coarse(), rows, traces).unwrap();
    let projection = feed
        .prolong_tbp(&pair, &shapes, &IntegerApportioner)
        .unwrap();
    assert_eq!(projection.inventory.rows()[&ComponentIx(900)], gas);
    assert_eq!(
        projection.inventory.traces()[&TraceAccount::CalciumChloride],
        701
    );
    // Parent 0 contains only one nmol of organic chlorine. Largest remainder
    // puts it in child 3. No material leaks into a zero-weight child.
    assert_eq!(
        projection.inventory.traces()[&TraceAccount::OrganicChlorine(ComponentIx(3))],
        1
    );
    for b in 0..180 {
        assert!(
            !projection
                .inventory
                .rows()
                .contains_key(&ComponentIx(5 * b))
        );
        assert!(
            !projection
                .inventory
                .traces()
                .contains_key(&TraceAccount::OrganicChlorine(ComponentIx(5 * b)))
        );
    }
    assert_eq!(
        projection.inventory.elements(pair.fine()),
        feed.elements(pair.coarse())
    );
    assert_eq!(projection.inventory.restrict_tbp(&pair).unwrap(), feed);
    assert!(!projection.receipts.is_empty());
    assert_eq!(
        projection.receipts,
        feed.prolong_tbp(&pair, &shapes, &IntegerApportioner)
            .unwrap()
            .receipts
    );
}

/// A cut of nothing but ash, and one without any, arrive in the fine grid like every other.
#[test]
fn a_cut_of_ash_alone_and_one_without_ash_are_refined_whole() {
    let pair = pair();
    let cut = |b, carbon, ash_ug| {
        let bulk_umol = [carbon, 0, 0, 0, 0, 0, 0];
        (
            ComponentIx(b),
            MaterialAmount::Attributed { bulk_umol, ash_ug },
        )
    };
    let feed = StreamInventory::new(pair.coarse(), [cut(10, 0, 40), cut(11, 40, 0)], []).unwrap();
    let fine = feed
        .prolong_tbp(&pair, &[[1; 5]; 180], &IntegerApportioner)
        .unwrap()
        .inventory;
    assert_eq!(fine.rows().len(), 10);
    assert_eq!(fine.elements(pair.fine()), feed.elements(pair.coarse()));
    assert_eq!(fine.restrict_tbp(&pair).unwrap(), feed);
}

struct Misroute;
impl ExactApportioner for Misroute {
    type Receipt = ();
    type Error = ();
    fn apportion(
        &self,
        _: Digest32,
        total: i128,
        _: &[RecipientWeight],
    ) -> Result<ColumnSplit<()>, ()> {
        Ok(ColumnSplit {
            amounts: vec![total, 0, 0, 0, 0].into(),
            receipt: (),
        })
    }
}

#[test]
fn trace_only_bins_need_a_valid_shape_and_a_valid_allocation() {
    let pair = pair();
    let feed = StreamInventory::new(
        pair.coarse(),
        [],
        [(TraceAccount::OrganicChlorine(ComponentIx(179)), 3)],
    )
    .unwrap();
    let mut shapes = [[0; 5]; 180];
    assert_eq!(
        feed.prolong_tbp(&pair, &shapes, &IntegerApportioner)
            .unwrap_err(),
        TbpProjectionError::InvalidShape(ComponentIx(179))
    );
    let refusal = |error: TbpProjectionError<_>| error.to_refusal().unwrap().unwrap();
    let error = feed.prolong_tbp(&pair, &shapes, &IntegerApportioner);
    let empty = refusal(error.unwrap_err());
    assert_eq!(empty.subcase(), Some("apportionment_domain_exceeded"));
    assert_eq!(
        (empty.code().value(), empty.raised_by()),
        (102, "forl-stream")
    );
    shapes[179] = [0, 0, 0, 0, 1];
    assert_eq!(
        feed.prolong_tbp(&pair, &shapes, &Misroute).unwrap_err(),
        TbpProjectionError::Split(SplitError::InvalidAllocation)
    );
    let lossy = refusal(TbpProjectionError::Split(SplitError::InvalidAllocation));
    assert_eq!(lossy.key(), "nonconservative_basis_map");
    assert_eq!((lossy.exit().value(), lossy.raised_by()), (3, "forl-basis"));
    let kernels_own = ApportionmentError::ProductOutOfRange;
    let kernels_own = TbpProjectionError::Split(SplitError::Apportionment(kernels_own));
    assert_eq!(kernels_own.to_refusal().unwrap(), None);
    let fine = feed
        .prolong_tbp(&pair, &shapes, &IntegerApportioner)
        .unwrap()
        .inventory;
    assert_eq!(
        fine.traces()[&TraceAccount::OrganicChlorine(ComponentIx(899))],
        3
    );
    assert_eq!(
        fine.prolong_tbp(&pair, &shapes, &IntegerApportioner)
            .unwrap_err(),
        TbpProjectionError::LayoutMismatch
    );
}

/// Three filled cuts in each feed, with amounts from nothing to nearly the largest, an ash, a chlorine, a gas with a signed carry and a salt.
#[test]
fn ten_thousand_generated_feeds_come_back_as_they_went() {
    let pair = pair();
    let mut seed = 52u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        i64::from(seed >> 8)
    };
    let mut shapes = [[1; 5]; 180];
    let (mut rounded, mut huge) = (0, 0);
    for _ in 0..10_000 {
        let mut rows = BTreeMap::new();
        let mut traces = BTreeMap::from([(TraceAccount::CalciumChloride, draw())]);
        for _ in 0..3 {
            let bin = draw() as usize % 180;
            for weight in &mut shapes[bin] {
                *weight = draw() as u64 % 1000;
            }
            shapes[bin][draw() as usize % 5] += 1;
            let account: [i64; 9] = std::array::from_fn(|_| match draw() % 8 {
                0 => 0,
                1 => i64::MAX - draw(),
                2 => (1 << 54) - 1 - draw() % 3,
                _ => draw(),
            });
            huge += account.iter().filter(|&&amount| amount > 1 << 53).count();
            let [bulk_umol @ .., ash_ug, chlorine] = account;
            let ix = ComponentIx(bin as u32);
            rows.insert(ix, MaterialAmount::Attributed { bulk_umol, ash_ug });
            traces.insert(TraceAccount::OrganicChlorine(ix), chlorine);
        }
        let gas = MaterialAmount::Species {
            umol: 1 + draw(),
            carry_nmol: (draw() % 1999 - 999) as i16,
        };
        rows.insert(ComponentIx(180), gas);
        let feed = StreamInventory::new(pair.coarse(), rows, traces).unwrap();
        let fine = feed
            .prolong_tbp(&pair, &shapes, &IntegerApportioner)
            .unwrap();
        assert_eq!(fine.inventory.restrict_tbp(&pair).unwrap(), feed);
        let uneven = |receipt: &&ApportionmentReceipt| receipt.remainder_units > 0;
        rounded += fine.receipts.iter().filter(uneven).count();
    }
    assert!(rounded > 100_000, "{rounded} splits with units left over");
    assert!(huge > 50_000, "{huge} amounts beyond binary64");
}

/// Largest remainders over binary64 quotas.
struct FloatQuota;
impl ExactApportioner for FloatQuota {
    type Receipt = ();
    type Error = ();
    fn apportion(
        &self,
        _: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<()>, ()> {
        let sum: f64 = recipients.iter().map(|r| r.weight as f64).sum();
        let quotas: Vec<_> = recipients
            .iter()
            .map(|r| total as f64 * (r.weight as f64 / sum))
            .collect();
        let mut amounts: Vec<_> = quotas.iter().map(|q| q.floor() as i128).collect();
        let left = total - amounts.iter().sum::<i128>();
        let mut order: Vec<_> = (0..quotas.len()).collect();
        order.sort_by(|&a, &b| quotas[b].fract().total_cmp(&quotas[a].fract()));
        for &i in order.iter().take(left.max(0) as usize) {
            amounts[i] += 1;
        }
        Ok(ColumnSplit {
            amounts: amounts.into(),
            receipt: (),
        })
    }
}

/// 2^54 - 1 rounds up to 2^54 as a float. Two halves of 2^53 are one carbon atom more than there were, and the total is checked.
#[test]
fn a_float_quota_makes_an_atom_at_two_to_the_54_and_is_refused() {
    let pair = pair();
    let mut shapes = [[0; 5]; 180];
    shapes[71] = [1, 1, 0, 0, 0];
    let feed = |carbon| {
        let cut = MaterialAmount::Attributed {
            bulk_umol: [carbon, 0, 0, 0, 0, 0, 0],
            ash_ug: 0,
        };
        StreamInventory::new(pair.coarse(), [(ComponentIx(71), cut)], []).unwrap()
    };
    let exact = |feed: &StreamInventory| {
        feed.prolong_tbp(&pair, &shapes, &IntegerApportioner)
            .unwrap()
            .inventory
    };
    // Seven atoms are 3.5 and 3.5. The float gets small numbers right.
    let small = feed(7);
    assert_eq!(
        small
            .prolong_tbp(&pair, &shapes, &FloatQuota)
            .unwrap()
            .inventory,
        exact(&small)
    );
    let large = feed((1 << 54) - 1);
    assert_eq!(
        large.prolong_tbp(&pair, &shapes, &FloatQuota).unwrap_err(),
        TbpProjectionError::Split(SplitError::InvalidAllocation)
    );
    let fine = exact(&large);
    let carbon = |bin| match fine.rows()[&ComponentIx(bin)] {
        MaterialAmount::Attributed { bulk_umol, .. } => bulk_umol[0],
        MaterialAmount::Species { .. } => panic!("a cut is no molecule"),
    };
    // Cut 71 has the fine cuts 355 to 359.
    let half = 1_i64 << 53;
    assert_eq!([carbon(355), carbon(356)], [half, half - 1]);
    assert_eq!(fine.restrict_tbp(&pair).unwrap(), large);
}

/// The integer rule, except that one unit of the column with this number gets lost.
struct Leak {
    column: usize,
    seen: Cell<usize>,
}

impl ExactApportioner for Leak {
    type Receipt = ApportionmentReceipt;
    type Error = ApportionmentError;
    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<Self::Receipt>, Self::Error> {
        let mut split = IntegerApportioner.apportion(column, total, recipients)?;
        if self.seen.replace(self.seen.get() + 1) == self.column {
            *split.amounts.iter_mut().max().unwrap() -= 1;
        }
        Ok(split)
    }
}

/// Seven elements, ash and chlorine: a map that loses one unit of any of them is refused, and without the loss the same map gives the feed back.
#[test]
fn a_map_that_drops_one_unit_of_any_column_is_refused() {
    let pair = pair();
    let ix = ComponentIx(71);
    let cut = MaterialAmount::Attributed {
        bulk_umol: [6000, 10_500, 30, 4, 3, 1, 2],
        ash_ug: 7,
    };
    let chlorine = (TraceAccount::OrganicChlorine(ix), 11);
    let feed = StreamInventory::new(pair.coarse(), [(ix, cut)], [chlorine]).unwrap();
    let shapes = [[4, 3, 2, 1, 5]; 180];
    let refine = |column| {
        let seen = Cell::new(0);
        let kernel = Leak { column, seen };
        let fine = feed.prolong_tbp(&pair, &shapes, &kernel);
        (fine, kernel.seen.get())
    };
    for column in 0..9 {
        let (fine, seen) = refine(column);
        assert_eq!(
            fine.unwrap_err(),
            TbpProjectionError::Split(SplitError::InvalidAllocation),
            "column {column}"
        );
        assert_eq!(seen, column + 1);
    }
    let (fine, seen) = refine(9);
    assert_eq!(seen, 9);
    assert_eq!(fine.unwrap().inventory.restrict_tbp(&pair).unwrap(), feed);
}
