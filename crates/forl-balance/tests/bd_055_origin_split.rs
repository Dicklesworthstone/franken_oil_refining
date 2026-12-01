use forl_balance::IntegerApportioner;
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, RecipientWeight};
use forl_stream::origin::{
    OriginBudget, OriginError, OriginId, OriginInflow, OriginSplitError, OriginVec, TauRet,
};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, ReferenceKind};

fn id(tag: u8) -> OriginId {
    OriginId {
        source: Digest32::from_bytes([tag; 32]),
        card: Digest32::from_bytes([tag; 32]),
    }
}

fn layout() -> ComponentLayout {
    let rev = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::from_bytes([0; 32]),
    };
    ComponentLayout::new(
        rev.clone(),
        vec![(
            ComponentIx(0),
            ComponentKind::Pseudocomponent {
                cut: ReferenceKind::parse("gas-oil").unwrap(),
                characterization: rev,
            },
        )],
    )
    .unwrap()
}

fn policy() -> (TauRet, OriginBudget) {
    (
        TauRet::new(1, 100).unwrap(),
        OriginBudget { max_entries: 16 },
    )
}

fn weights(a: u64, b: u64) -> [RecipientWeight; 2] {
    [
        RecipientWeight {
            component: ComponentIx(1),
            weight: a,
        },
        RecipientWeight {
            component: ComponentIx(2),
            weight: b,
        },
    ]
}

#[test]
fn origins_follow_the_indivisible_physical_grain() {
    let (tau, budget) = policy();
    let layout = layout();
    let aw = AtomicWeights::new(Digest32::from_bytes([5; 32]), &[]).unwrap();
    let stream = StreamInventory::new(
        &layout,
        [(
            ComponentIx(0),
            MaterialAmount::Attributed {
                bulk_umol: [0; 7],
                ash_ug: 1,
            },
        )],
        [],
    )
    .unwrap();
    let a = OriginVec::single(id(1), 400_000_000).unwrap();
    let b = OriginVec::single(id(2), 600_000_000).unwrap();
    let origins = OriginVec::merge_n_ary(&[&a, &b], tau, budget).unwrap();
    let split = OriginInflow {
        origins: &origins,
        residual_history: None,
    }
    .split_stream(
        &stream,
        &layout,
        &aw,
        &IntegerApportioner,
        &weights(1, 1),
        tau,
        budget,
    )
    .unwrap();
    assert_eq!(split.children[0].2, origins);
    assert_eq!(split.children[1].2.total_fg(), 0);
    assert_eq!(split.origin_receipts.len(), 2);
    assert_eq!(split.material_receipts.len(), 1);
    for (_, stream, v) in split.children {
        v.check_mass(&stream, &layout, &aw).unwrap();
    }
}

#[test]
fn residual_concentration_requires_history_before_publishing_daughters() {
    let (tau, budget) = policy();
    let layout = layout();
    let aw = AtomicWeights::new(Digest32::from_bytes([5; 32]), &[(80, 1)]).unwrap();
    let stream = StreamInventory::new(&layout, [], [(TraceAccount::Mercury, 1000)]).unwrap();
    let a = OriginVec::single(id(1), 991).unwrap();
    let b = OriginVec::single(id(2), 9).unwrap();
    let origins = OriginVec::merge_n_ary(&[&a, &b], tau, budget).unwrap();
    let run = |history: Option<&[(OriginId, i128)]>| {
        OriginInflow {
            origins: &origins,
            residual_history: history,
        }
        .split_stream(
            &stream,
            &layout,
            &aw,
            &IntegerApportioner,
            &weights(944, 56),
            tau,
            budget,
        )
    };
    assert!(matches!(
        run(None),
        Err(OriginSplitError::Origin(
            OriginError::ResidualHistoryRequired
        ))
    ));
    let split = run(Some(&[(id(2), 9)])).unwrap();
    assert_eq!(split.children[0].2.entries(), &[(id(1), 936)]);
    assert_eq!(split.children[0].2.residual_fg(), 8);
    assert_eq!(split.children[1].2.entries(), &[(id(1), 55), (id(2), 1)]);
    assert_eq!(split.children[1].2.residual_fg(), 0);
}

#[test]
fn an_opaque_daughter_can_rehydrate_a_subset_of_parent_cards() {
    let (tau, budget) = policy();
    let layout = layout();
    let aw = AtomicWeights::new(Digest32::from_bytes([5; 32]), &[(80, 1)]).unwrap();
    let stream = StreamInventory::new(&layout, [], [(TraceAccount::Mercury, 1000)]).unwrap();
    let major = OriginVec::single(id(1), 998).unwrap();
    let x = OriginVec::single(id(2), 1).unwrap();
    let y = OriginVec::single(id(3), 1).unwrap();
    let parent = OriginVec::merge_n_ary(&[&major, &x, &y], tau, budget).unwrap();
    let split = OriginInflow {
        origins: &parent,
        residual_history: None,
    }
    .split_stream(
        &stream,
        &layout,
        &aw,
        &IntegerApportioner,
        &weights(1, 1),
        tau,
        budget,
    )
    .unwrap();
    let first = &split.children[0].2;
    assert_eq!(first.residual_fg(), 1);
    assert_eq!(first.residual_cards().len(), 2);
    let reentry = OriginVec::single(id(2), 5).unwrap();
    let history = [(id(2), 1)];
    let restored = OriginVec::merge_with_history(
        &[
            OriginInflow {
                origins: first,
                residual_history: Some(&history),
            },
            OriginInflow {
                origins: &reentry,
                residual_history: None,
            },
        ],
        tau,
        budget,
    )
    .unwrap();
    assert_eq!(restored.entries(), &[(id(1), 499), (id(2), 6)]);
    assert!(restored.residual_cards().is_empty());
}
