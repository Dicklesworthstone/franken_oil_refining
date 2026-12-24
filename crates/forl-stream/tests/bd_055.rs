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

/// How the inflows of one step are grouped does not matter either. Groups that are joined first, at a threshold that hides nothing, and then together
/// give the same bytes as all inflows at once.
#[test]
fn any_grouping_of_the_same_inflows_gives_the_same_bytes() {
    let fine = TauRet::new(1, u32::MAX).unwrap();
    let mut seed = 11u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 8
    };
    let mut hidden = 0;
    for _ in 0..10_000 {
        let inflows: Vec<_> = (0..16)
            .map(|_| single((draw() % 14) as u8, i128::from(draw() % 1000)))
            .collect();
        let refs: Vec<_> = inflows.iter().collect();
        let at_once = OriginVec::merge_n_ary(&refs, pct(), BUDGET).unwrap();
        let mut groups = vec![Vec::new(); 1 + draw() as usize % 6];
        for inflow in &inflows {
            let group = draw() as usize % groups.len();
            groups[group].push(inflow);
        }
        let joined: Vec<_> = groups
            .iter()
            .map(|group| OriginVec::merge_n_ary(group, fine, BUDGET).unwrap())
            .collect();
        assert!(joined.iter().all(|group| group.residual_fg() == 0));
        let refs: Vec<_> = joined.iter().collect();
        let grouped = OriginVec::merge_n_ary(&refs, pct(), BUDGET).unwrap();
        assert_eq!(grouped, at_once);
        assert_eq!(grouped.digest(), at_once.digest());
        hidden += usize::from(at_once.residual_fg() > 0);
    }
    assert!(
        hidden > 1000,
        "the threshold hid something only {hidden} times"
    );
}

/// The merger that §14.7 warns of: it takes two inflows at a time and keeps the eight largest origins each time.
fn pairwise_top_eight(feeds: &[(u8, i128)]) -> (Vec<(u8, i128)>, i128) {
    let (mut kept, mut residual) = (Vec::<(u8, i128)>::new(), 0);
    for &(origin, mass) in feeds {
        match kept.iter_mut().find(|(known, _)| *known == origin) {
            Some((_, sum)) => *sum += mass,
            None => kept.push((origin, mass)),
        }
        // Of equal masses the later origin goes.
        kept.sort_by_key(|&(origin, mass)| (-mass, origin));
        residual += kept
            .drain(kept.len().min(8)..)
            .map(|(_, mass)| mass)
            .sum::<i128>();
    }
    (kept, residual)
}

/// §14.7, case B1: eight origins of 100 and one, X, that comes as 50 and as 200.
#[test]
fn a_pairwise_merger_of_eight_loses_what_the_n_ary_rule_keeps() {
    const X: u8 = 8;
    let fine = TauRet::new(1, u32::MAX).unwrap();
    let eight: Vec<_> = (0..8).map(|n| (n, 100)).collect();
    let mut pairwise = Vec::new();
    for (first, last) in [(50, 200), (200, 50)] {
        let feeds = [&eight[..], &[(X, first), (X, last)]].concat();
        let (kept, residual) = pairwise_top_eight(&feeds);
        let of_x = kept.iter().find(|(n, _)| *n == X).unwrap().1;
        pairwise.push((of_x, residual));

        let group: Vec<_> = feeds[..9]
            .iter()
            .map(|&(n, mass)| single(n, mass))
            .collect();
        let refs: Vec<_> = group.iter().collect();
        let group = OriginVec::merge_n_ary(&refs, fine, BUDGET).unwrap();
        let mixed = OriginVec::merge_n_ary(&[&group, &single(X, last)], pct(), BUDGET).unwrap();
        assert_eq!(mixed.entries()[8], (id(X), 250));
        assert_eq!((mixed.entries().len(), mixed.residual_fg()), (9, 0));
    }
    assert_eq!(pairwise, [(200, 150), (250, 100)]);
}

/// Nine origins of a ninth each are more than fit inline, and all of them stay. A threshold of 0.10 cannot be set: one percent is the most.
#[test]
fn nine_equal_shares_are_all_retained() {
    assert_eq!(TauRet::new(1, 10), Err(OriginError::InvalidThreshold));
    let nine: Vec<_> = (0..9).map(|n| single(n, 100)).collect();
    let refs: Vec<_> = nine.iter().collect();
    let mixed = OriginVec::merge_n_ary(&refs, pct(), BUDGET).unwrap();
    let expected: Vec<_> = (0..9).map(|n| (id(n), 100)).collect();
    assert_eq!((mixed.entries(), mixed.residual_fg()), (&expected[..], 0));
}
