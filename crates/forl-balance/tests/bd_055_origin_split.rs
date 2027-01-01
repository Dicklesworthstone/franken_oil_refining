use forl_balance::IntegerApportioner;
use forl_basis::{
    ColumnSplit, ComponentIx, ComponentKind, ComponentLayout, ExactApportioner, RecipientWeight,
};
use forl_stream::origin::{
    OriginBudget, OriginError, OriginId, OriginInflow, OriginSplitError, OriginVec, TauRet,
};
use forl_stream::{AtomicWeights, BULK_ELEMENTS, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, ReferenceKind};
use std::cell::Cell;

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

/// A tank of 600,000 barrels holds some 80,000 t, which is 8e25 fg and far more than 64 bits. Of 500 such tanks every outlet has origins that add up to
/// its mass to the femtogram, no origin gains or loses one, and each has its share of each outlet to a hundredth of a gram. In every other tank the first
/// crude weighs no more than two kilograms, and the threshold is so low that it counts.
#[test]
fn a_full_tank_can_be_split() {
    let (_, budget) = policy();
    let layout = layout();
    let aw = AtomicWeights::new(layout.digest(), &[(1, 1_007_940), (6, 12_011_000)]).unwrap();
    let mut seed = 11u64;
    let mut draw = |below: u64| {
        // Knuth's numbers (MMIX).
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((u128::from(seed) * u128::from(below)) >> 64) as u64
    };
    let (mut heaviest, mut farthest, mut filled) = (0, 0.0_f64, 0);
    for _ in 0..500 {
        let crudes = 2 + draw(11) as u8;
        let little = draw(2) == 0;
        let tau = TauRet::new(1, if little { u32::MAX } else { 100 }).unwrap();
        let (mut parcels, mut singles) = (Vec::new(), Vec::new());
        for crude in 0..crudes {
            // Each of the others has at least 2 of 100 parts, so that none falls below the threshold.
            let carbon = match little && crude == 0 {
                true => 20_000_000 + draw(60_000_000) as i64,
                false => (1 + draw(4)) as i64 * 300_000_000_000_000 + draw(1 << 40) as i64,
            };
            let hydrogen = carbon / 1_000 * (1_200 + draw(900) as i64) + draw(1_000) as i64;
            let bulk_umol = BULK_ELEMENTS.map(|z| match z {
                1 => hydrogen,
                6 => carbon,
                _ => 0,
            });
            let ash_ug = draw(1 << 30) as i64;
            let row = MaterialAmount::Attributed { bulk_umol, ash_ug };
            let parcel = StreamInventory::new(&layout, [(ComponentIx(0), row)], []).unwrap();
            let mass = aw.mass_fg(&parcel.elements(&layout).unwrap()).unwrap();
            singles.push(OriginVec::single(id(crude), mass).unwrap());
            parcels.push(parcel);
        }
        let inflow = |origins| OriginInflow {
            origins,
            residual_history: None,
        };
        let inflows: Vec<_> = singles.iter().map(inflow).collect();
        let (tank, origins) =
            OriginVec::mix_streams(&layout, &aw, &parcels, &inflows, tau, budget).unwrap();
        let widest = [10, 1_000, 1_000_000][draw(3) as usize];
        let outlets: Vec<_> = (1..=2 + draw(4))
            .map(|ix| RecipientWeight {
                component: ComponentIx(ix as _),
                weight: 1 + draw(widest),
            })
            .collect();
        let split = inflow(&origins)
            .split_stream(
                &tank,
                &layout,
                &aw,
                &IntegerApportioner,
                &outlets,
                tau,
                budget,
            )
            .unwrap();
        // One receipt for each origin, and one more whenever an outlet was full.
        filled += split.origin_receipts.len() - origins.entries().len();
        let whole = origins.total_fg();
        heaviest = whole.max(heaviest);
        let mut left: Vec<_> = origins.entries().to_vec();
        for (_, stream, child) in &split.children {
            child.check_mass(stream, &layout, &aw).unwrap();
            assert_eq!(
                (child.entries().len(), child.residual_fg()),
                (left.len(), 0)
            );
            let part = child.total_fg() as f64 / whole as f64;
            for ((origin, rest), (of, amount)) in left.iter_mut().zip(child.entries()) {
                assert_eq!(origin, of);
                *rest -= amount;
                let all = origins.bound_fg(*of) as f64;
                farthest = farthest.max((*amount as f64 - all * part).abs());
            }
        }
        assert!(left.iter().all(|(_, rest)| *rest == 0), "{left:?}");
    }
    assert!(
        heaviest > 80_000_000_000 * 1_000_000_000_000_000,
        "{heaviest} fg"
    );
    assert!(farthest < 1e13, "{farthest} fg from its share");
    println!(
        "{heaviest} fg at most, {farthest} fg from the share at most, {filled} times an outlet was full"
    );
    assert!(filled > 100, "{filled} times an outlet was full");
}

/// Shares out the matter as it should, and then the origins with something wrong. It is told how often it was asked before.
struct Crooked(Cell<usize>, fn(usize, &mut [i128]));

impl ExactApportioner for Crooked {
    type Receipt = ();
    type Error = ();

    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        to: &[RecipientWeight],
    ) -> Result<ColumnSplit<()>, ()> {
        let mut amounts = IntegerApportioner
            .apportion(column, total, to)
            .unwrap()
            .amounts;
        self.1(self.0.replace(self.0.get() + 1), &mut amounts);
        Ok(ColumnSplit {
            amounts,
            receipt: (),
        })
    }
}

/// One splitter gives every origin to the outlet that can hold nothing. It is not asked for ever. The other owes that outlet one femtogram of the first
/// origin, which the second could make good.
#[test]
fn a_crooked_splitter_of_a_full_tank_is_refused() {
    let (tau, budget) = policy();
    let layout = layout();
    let aw = AtomicWeights::new(layout.digest(), &[(6, 12_011_000)]).unwrap();
    let carbon = 1_000_000_000_000_007;
    let bulk_umol = BULK_ELEMENTS.map(|z| if z == 6 { carbon } else { 0 });
    let row = MaterialAmount::Attributed {
        bulk_umol,
        ash_ug: 0,
    };
    let tank = StreamInventory::new(&layout, [(ComponentIx(0), row)], []).unwrap();
    let whole = aw.mass_fg(&tank.elements(&layout).unwrap()).unwrap();
    let parts = [whole / 3, whole - whole / 3];
    let single = |(crude, mass)| OriginVec::single(id(crude), mass).unwrap();
    let singles: Vec<_> = (1..).zip(parts).map(single).collect();
    let origins = OriginVec::merge_n_ary(&[&singles[0], &singles[1]], tau, budget).unwrap();
    let inflow = OriginInflow {
        origins: &origins,
        residual_history: None,
    };
    let outlet = |(ix, weight)| RecipientWeight {
        component: ComponentIx(ix),
        weight,
    };
    let outlets = [(1, 1), (2, 1), (3, 0)].map(outlet);
    let stubborn = |asked: usize, amounts: &mut [i128]| {
        if asked > 0 {
            let all = amounts.iter().sum();
            amounts.fill(0);
            amounts[2] = all;
        }
    };
    let owing = |asked: usize, amounts: &mut [i128]| {
        if asked == 1 {
            amounts[0] += 1;
            amounts[2] -= 1;
        }
    };
    for (crooked, fair) in [
        (stubborn as fn(_, &mut _), false),
        (owing, false),
        (|_, _| {}, true),
    ] {
        let kernel = Crooked(Cell::new(0), crooked);
        let split = inflow.split_stream(&tank, &layout, &aw, &kernel, &outlets, tau, budget);
        match split {
            Ok(_) => assert!(fair),
            Err(error) => assert!(!fair && matches!(error, OriginSplitError::InvalidAllocation)),
        }
    }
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
