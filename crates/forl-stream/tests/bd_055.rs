use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::origin::{OriginBudget, OriginError, OriginId, OriginInflow, OriginVec, TauRet};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind};

const BUDGET: OriginBudget = OriginBudget { max_entries: 64 };

fn id(n: u8) -> OriginId {
    OriginId {
        source: Digest32::from_bytes([n; 32]),
        card: Digest32::from_bytes([n; 32]),
    }
}

fn single(n: u8, mass: i128) -> OriginVec {
    OriginVec::single(id(n), mass).unwrap()
}

fn pct() -> TauRet {
    TauRet::new(1, 100).unwrap()
}

#[test]
fn all_simultaneous_contributions_count_before_retention() {
    let mut feeds: Vec<_> = (0..8).map(|n| single(n, 100)).collect();
    feeds.extend([single(8, 50), single(8, 200)]);
    let mut inputs: Vec<_> = feeds.iter().collect();
    let result = OriginVec::merge_n_ary(&inputs, pct(), BUDGET).unwrap();
    assert_eq!(result.total_fg(), 1050);
    assert_eq!(result.entries().len(), 9);
    assert_eq!(result.entries()[8], (id(8), 250));
    assert_eq!(result.residual_fg(), 0);
    inputs.reverse();
    assert_eq!(
        OriginVec::merge_n_ary(&inputs, pct(), BUDGET).unwrap(),
        result
    );
    let error =
        OriginVec::merge_n_ary(&inputs, pct(), OriginBudget { max_entries: 8 }).unwrap_err();
    assert_eq!(error.refusal_code(), Some(105));
}

#[test]
fn check_history_when_an_origin_might_reenter() {
    let heel = OriginVec::merge_n_ary(&[&single(1, 991), &single(2, 9)], pct(), BUDGET).unwrap();
    assert_eq!(heel.residual_fg(), 9);
    assert_eq!(
        heel.residual_cards().iter().copied().collect::<Vec<_>>(),
        vec![id(2).card]
    );
    assert_eq!(heel.bound_fg(id(2)), 9);
    assert!(!heel.crosses_threshold(id(2), pct()));
    let feed = single(2, 3);
    assert_eq!(
        OriginVec::merge_n_ary(&[&heel, &feed], pct(), BUDGET).unwrap_err(),
        OriginError::ResidualHistoryRequired
    );
    assert!(OriginVec::merge_n_ary(&[&heel, &single(3, 500)], pct(), BUDGET).is_ok());
    let mix = |history: &[(OriginId, i128)]| {
        OriginVec::merge_with_history(
            &[
                OriginInflow {
                    origins: &heel,
                    residual_history: Some(history),
                },
                OriginInflow {
                    origins: &feed,
                    residual_history: None,
                },
            ],
            pct(),
            BUDGET,
        )
    };
    let result = mix(&[(id(2), 9)]).unwrap();
    assert_eq!(result.entries(), &[(id(1), 991), (id(2), 12)]);
    assert_eq!(result.residual_fg(), 0);
    assert!(result.residual_cards().is_empty());
    assert_eq!(
        mix(&[(id(2), 8)]).unwrap_err(),
        OriginError::InvalidResidualHistory
    );
    assert_eq!(
        mix(&[(id(3), 9)]).unwrap_err(),
        OriginError::InvalidResidualHistory
    );
}

/// Origins 2 and 3 are below the threshold and together make 9 fg of residual. Their history names both and their true sum.
#[test]
fn a_history_that_could_not_have_been_is_refused() {
    let heel = [single(1, 991), single(2, 5), single(3, 4)];
    let heel = OriginVec::merge_n_ary(&heel.each_ref(), pct(), BUDGET).unwrap();
    assert_eq!(heel.residual_fg(), 9);
    let feed = single(2, 3);
    let mix = |history: &[(OriginId, i128)]| {
        let inflow = |origins, residual_history| OriginInflow {
            origins,
            residual_history,
        };
        let inflows = [inflow(&heel, Some(history)), inflow(&feed, None)];
        OriginVec::merge_with_history(&inflows, pct(), BUDGET).map(|mixed| mixed.total_fg())
    };
    assert_eq!(mix(&[(id(2), 5), (id(3), 4)]), Ok(1003));
    for history in [
        &[(id(2), 10), (id(3), -1)][..],
        &[(id(2), 9), (id(3), 0)],
        &[(id(2), 5), (id(4), 4)],
        &[(id(2), 10)],
        &[(id(2), 5)],
    ] {
        assert_eq!(mix(history), Err(OriginError::InvalidResidualHistory));
    }
}

#[test]
fn exact_threshold_and_full_mass_range() {
    for (p, q) in [(0, 100), (1, 0), (2, 100)] {
        assert_eq!(TauRet::new(p, q), Err(OriginError::InvalidThreshold));
    }
    assert_eq!(OriginVec::single(id(1), -1), Err(OriginError::InvalidMass));
    let result = OriginVec::merge_n_ary(&[&single(1, 99), &single(2, 1)], pct(), BUDGET).unwrap();
    assert_eq!(result.entries().len(), 2);
    assert!(result.crosses_threshold(id(2), pct()));
    let below = i128::MAX / 100;
    let result = OriginVec::merge_n_ary(
        &[&single(1, i128::MAX - below), &single(2, below)],
        pct(),
        BUDGET,
    )
    .unwrap();
    assert_eq!(result.entries().len(), 1);
    assert_eq!(result.total_fg(), i128::MAX);
    assert_eq!(
        OriginVec::merge_n_ary(&[&result, &single(1, 1)], pct(), BUDGET).unwrap_err(),
        OriginError::Overflow
    );
    assert_eq!(
        OriginVec::merge_n_ary(&[], pct(), OriginBudget { max_entries: 0 })
            .unwrap()
            .total_fg(),
        0
    );
}

#[test]
fn reproducible_permutations_match_independent_mass_sums() {
    let mut seed = 7u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 8
    };
    for _ in 0..10_000 {
        let mut amounts = [0i128; 14];
        let mut inputs = Vec::new();
        for _ in 0..16 {
            let n = (draw() % 14) as usize;
            let mass = i128::from(draw() % 1000);
            amounts[n] += mass;
            inputs.push(single(n as u8, mass));
        }
        let total: i128 = amounts.iter().sum();
        let mut order: Vec<_> = inputs.iter().collect();
        let a = OriginVec::merge_n_ary(&order, pct(), BUDGET).unwrap();
        for i in (1..order.len()).rev() {
            order.swap(i, draw() as usize % (i + 1));
        }
        let b = OriginVec::merge_n_ary(&order, pct(), BUDGET).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.digest(), b.digest());
        let expected: Vec<_> = amounts
            .iter()
            .enumerate()
            .filter(|(_, m)| **m > 0 && **m * 100 >= total)
            .map(|(i, &m)| (id(i as u8), m))
            .collect();
        assert_eq!(a.entries(), expected.as_slice());
        assert_eq!(a.total_fg(), total);
    }
}

#[test]
fn mixing_checks_each_material_mass_before_origin_aggregation() {
    let edition = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::from_bytes([4; 32]),
    };
    let layout = ComponentLayout::new(
        edition.clone(),
        vec![(
            ComponentIx(0),
            ComponentKind::Pseudocomponent {
                cut: ReferenceKind::parse("gas-oil").unwrap(),
                characterization: edition,
            },
        )],
    )
    .unwrap();
    let stream = |ash_ug| {
        StreamInventory::new(
            &layout,
            [(
                ComponentIx(0),
                MaterialAmount::Attributed {
                    bulk_umol: [0; 7],
                    ash_ug,
                },
            )],
            [],
        )
        .unwrap()
    };
    let weights = AtomicWeights::new(Digest32::from_bytes([5; 32]), &[]).unwrap();
    let streams = [stream(7), stream(3)];
    let a = single(1, 7_000_000_000);
    let b = single(2, 3_000_000_000);
    let feed = [
        OriginInflow {
            origins: &a,
            residual_history: None,
        },
        OriginInflow {
            origins: &b,
            residual_history: None,
        },
    ];
    let (mixed, origins) =
        OriginVec::mix_streams(&layout, &weights, &streams, &feed, pct(), BUDGET).unwrap();
    origins.check_mass(&mixed, &layout, &weights).unwrap();
    let swapped = [feed[1], feed[0]];
    assert!(matches!(
        OriginVec::mix_streams(&layout, &weights, &streams, &swapped, pct(), BUDGET),
        Err(OriginError::MassMismatch { .. })
    ));
}

#[test]
fn retained_entry_budget_applies_after_all_inflows_are_known() {
    let mut inputs = vec![single(0, 1000)];
    inputs.extend((1..=20).map(|n| single(n, 1)));
    let refs: Vec<_> = inputs.iter().collect();
    let result = OriginVec::merge_n_ary(&refs, pct(), OriginBudget { max_entries: 1 }).unwrap();
    assert_eq!(result.entries(), &[(id(0), 1000)]);
    assert_eq!(result.residual_fg(), 20);
    assert_eq!(result.residual_cards().len(), 20);
}
