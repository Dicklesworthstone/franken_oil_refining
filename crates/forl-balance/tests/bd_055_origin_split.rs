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

/// After each of 10,000 generated splits the entries and the residual of every outlet add up to its mass exactly, and the outlets to the parent.
/// Mercury has a grain of one nanomole, which weighs 1 fg here, so masses can be small enough for every way of rounding.
#[test]
fn entries_and_residual_add_up_to_the_mass_after_every_split() {
    let (tau, budget) = policy();
    let layout = layout();
    let aw = AtomicWeights::new(Digest32::from_bytes([5; 32]), &[(80, 1)]).unwrap();
    let mut seed = 5u32;
    let mut draw = |below: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % below
    };
    let (mut with_residual, mut refused) = (0, 0);
    for _ in 0..10_000 {
        let origins = 1 + draw(12) as u8;
        // A few origins are far smaller than the others, so that the threshold hides some.
        let amounts: Vec<(OriginId, i128)> = (0..origins)
            .map(|n| {
                let below = if draw(3) == 0 { 10 } else { 1000 };
                (id(n), i128::from(1 + draw(below)))
            })
            .collect();
        let total: i128 = amounts.iter().map(|(_, mass)| mass).sum();
        let grains = i64::try_from(total).unwrap();
        let stream = StreamInventory::new(&layout, [], [(TraceAccount::Mercury, grains)]).unwrap();
        let single: Vec<_> = amounts
            .iter()
            .map(|&(origin, mass)| OriginVec::single(origin, mass).unwrap())
            .collect();
        let refs: Vec<_> = single.iter().collect();
        let parent = OriginVec::merge_n_ary(&refs, tau, budget).unwrap();
        let hidden: Vec<_> = amounts
            .iter()
            .copied()
            .filter(|(origin, _)| parent.entries().iter().all(|(kept, _)| kept != origin))
            .collect();
        let outlets: Vec<_> = (1..=2 + draw(4))
            .map(|ix| RecipientWeight {
                component: ComponentIx(ix as _),
                weight: u64::from(1 + draw(1000)),
            })
            .collect();
        let run = |residual_history| {
            OriginInflow {
                origins: &parent,
                residual_history,
            }
            .split_stream(
                &stream,
                &layout,
                &aw,
                &IntegerApportioner,
                &outlets,
                tau,
                budget,
            )
        };
        with_residual += usize::from(parent.residual_fg() > 0);
        let split = match run(None) {
            Ok(split) => split,
            Err(OriginSplitError::Origin(OriginError::ResidualHistoryRequired)) => {
                assert!(parent.residual_fg() > 0);
                refused += 1;
                run(Some(&hidden)).unwrap()
            }
            Err(error) => panic!("{error:?}"),
        };
        let mut sum = 0;
        for (_, stream, origins) in &split.children {
            let mass = i128::from(
                stream
                    .traces()
                    .get(&TraceAccount::Mercury)
                    .copied()
                    .unwrap_or(0),
            );
            let entries: i128 = origins.entries().iter().map(|(_, mass)| mass).sum();
            assert_eq!(entries + origins.residual_fg(), mass);
            sum += mass;
        }
        assert_eq!((split.children.len(), sum), (outlets.len(), total));
        for &(origin, mass) in &amounts {
            let seen: i128 = split
                .children
                .iter()
                .flat_map(|(_, _, origins)| origins.entries())
                .filter(|(known, _)| *known == origin)
                .map(|(_, mass)| mass)
                .sum();
            assert!(seen <= mass, "{seen} fg of an origin of {mass} fg");
        }
    }
    assert!(
        with_residual > 1000 && refused > 100,
        "{with_residual} with a residual, {refused} refused"
    );
}
