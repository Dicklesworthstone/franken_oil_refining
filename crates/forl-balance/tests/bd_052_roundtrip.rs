use forl_balance::IntegerApportioner;
use forl_basis::{
    ColumnSplit, ComponentIx, ComponentKind, ExactApportioner, RecipientWeight, TbpBasisPair,
};
use forl_stream::{MaterialAmount, SplitError, StreamInventory, TbpProjectionError, TraceAccount};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};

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
    shapes[179] = [0, 0, 0, 0, 1];
    assert_eq!(
        feed.prolong_tbp(&pair, &shapes, &Misroute).unwrap_err(),
        TbpProjectionError::Split(SplitError::InvalidAllocation)
    );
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
