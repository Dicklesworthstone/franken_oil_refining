//! Independent exhaustive reference for the finite routing problem (§13.10).
//! The oracle uses dense rows and mixed-radix indexing, visits every complete
//! combination and never consults the solver about feasibility or ordering.
#[path = "../examples/crude_slate/assays.rs"]
mod assays;

use forl_flowsheet::network::{Digest32, Stop, UnitId, WorkMeter, WorkUnits};
use forl_flowsheet::slate::{Limits, Loads, PlanError, Resource, Route, RouteBook};
use forl_unitops::slate::CrudeParcel;

const ROWS: [Resource; 4] = [
    Resource::HydrogenNmol,
    Resource::SulfurNmol,
    Resource::AmineNmol,
    Resource::CokerFeedFg,
];

struct Budget(u64);
impl WorkMeter for Budget {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }

    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

type Offer = (i128, [i128; 4]);

fn prices() -> Digest32 {
    Digest32::of("forl.slate.oracle", b"price-edition")
}

fn loads(values: [i128; 4]) -> Loads {
    ROWS.into_iter().zip(values).collect()
}

fn limits(capacity: [i128; 4]) -> Limits {
    Limits {
        site: UnitId::parse("slate-oracle/SITE-1").unwrap(),
        capacity: loads(capacity),
    }
}

fn routes(parcel: &CrudeParcel, offers: &[Vec<Offer>]) -> Vec<Vec<Route>> {
    offers
        .iter()
        .enumerate()
        .map(|(i, block)| {
            block
                .iter()
                .enumerate()
                .map(|(j, &(value_micro_usd, used))| {
                    let name = format!("route-{i}-{j}");
                    let physical = Digest32::of("forl.slate.oracle", name.as_bytes());
                    Route {
                        name,
                        parcel: parcel.digest(),
                        physical,
                        value_micro_usd,
                        loads: loads(used).into_iter().filter(|(_, n)| *n != 0).collect(),
                    }
                })
                .collect()
        })
        .collect()
}

fn exhaustive(offers: &[Vec<Offer>], capacity: [i128; 4]) -> Option<(i128, Vec<usize>, [i128; 4])> {
    let count: usize = offers.iter().map(Vec::len).product();
    let mut best: Option<(i128, Vec<usize>, [i128; 4])> = None;
    // Visit in reverse lexicographic order so choosing the first tie fails.
    for mut code in (0..count).rev() {
        let mut choices = vec![0; offers.len()];
        let mut used = [0; 4];
        let mut value = 0;
        for (i, block) in offers.iter().enumerate().rev() {
            let j = code % block.len();
            code /= block.len();
            choices[i] = j;
            value += block[j].0;
            for (total, n) in used.iter_mut().zip(block[j].1) {
                *total += n;
            }
        }
        if used.iter().zip(capacity).any(|(&n, cap)| n > cap) {
            continue;
        }
        if best
            .as_ref()
            .is_none_or(|(score, pick, _)| value > *score || (value == *score && &choices < pick))
        {
            best = Some((value, choices, used));
        }
    }
    best
}

#[test]
fn overlapping_constraints_agree_with_independent_enumeration() {
    // The high premium draws compete for hydrogen, sulfur and amine. The
    // bottoms route can instead pay a loss to avoid using coker capacity.
    let offers = vec![
        vec![(23, [4, 3, 1, 0]), (15, [2, 1, 2, 0]), (-4, [0, 0, 0, 0])],
        vec![(19, [3, 2, 2, 0]), (10, [1, 2, 0, 0]), (-3, [0, 0, 0, 0])],
        vec![(17, [1, 1, 0, 5]), (6, [0, 0, 0, 2]), (-7, [0, 0, 0, 0])],
        vec![(13, [2, 1, 1, 2]), (-2, [0, 0, 0, 1])],
    ];
    let parcel = assays::parcel(true);
    let book = RouteBook::new(&parcel, prices(), routes(&parcel, &offers)).unwrap();
    for h2 in [0, 1, 2, 4, 6, 10] {
        for sulfur in [0, 2, 3, 7] {
            for amine in [0, 1, 4] {
                for coker in [0, 1, 3, 5, 7] {
                    let capacity = [h2, sulfur, amine, coker];
                    let result = book.solve(&limits(capacity), &mut Budget(10_000));
                    if let Some((value, choices, used)) = exhaustive(&offers, capacity) {
                        let actual = result.unwrap();
                        assert_eq!(actual.choices, choices, "{capacity:?}");
                        assert_eq!(actual.value_micro_usd, value, "{capacity:?}");
                        assert_eq!(actual.used, loads(used), "{capacity:?}");
                        let slack = std::array::from_fn(|i| capacity[i] - used[i]);
                        assert_eq!(
                            book.check(&parcel, &limits(capacity), &actual).unwrap(),
                            loads(slack)
                        );
                    } else {
                        assert!(matches!(result, Err(PlanError::NoFeasible)), "{capacity:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn one_microdollar_beats_input_order_and_exact_ties_use_full_choice_vectors() {
    let parcel = assays::parcel(false);
    let large = 1_i128 << 54;
    let offers = vec![
        vec![(large, [1, 0, 0, 0]), (large + 1, [1, 0, 0, 0])],
        vec![(10, [2, 0, 0, 0]), (11, [3, 0, 0, 0])],
        vec![(5, [1, 0, 0, 0]), (6, [2, 0, 0, 0])],
    ];
    let book = RouteBook::new(&parcel, prices(), routes(&parcel, &offers)).unwrap();
    let cap = limits([5, 0, 0, 0]);
    let mut budget = Budget(1000);
    let plan = book.solve(&cap, &mut budget).unwrap();
    assert_eq!(plan.value_micro_usd, large + 17);
    assert_eq!(plan.choices, vec![1, 0, 1]);
    assert_eq!(plan.used, cap.capacity);
    // A partial search must not return an incumbent as an optimal solution.
    let work = 1000 - budget.0;
    assert_eq!(plan.evaluated, work);
    assert!(work > 0 && plan.pruned > 0);
    assert!(matches!(
        book.solve(&cap, &mut Budget(work - 1)),
        Err(PlanError::Stopped(Stop::Budget))
    ));
    assert_eq!(
        book.solve(&cap, &mut Budget(work)).unwrap().choices,
        plan.choices
    );
}

#[test]
fn a_replay_requires_the_same_assay_prices_limits_and_untampered_material_result() {
    let parcel = assays::parcel(false);
    let offers = vec![vec![(12, [1, 1, 0, 0]), (11, [1, 1, 0, 0])]];
    let book = RouteBook::new(&parcel, prices(), routes(&parcel, &offers)).unwrap();
    let cap = limits([2, 1, 0, 0]);
    let plan = book.solve(&cap, &mut Budget(10)).unwrap();
    assert_eq!(
        book.check(&parcel, &cap, &plan).unwrap(),
        loads([1, 0, 0, 0])
    );
    assert_eq!(
        book.check(&assays::parcel_at(false, 2), &cap, &plan),
        Err(PlanError::StaleParcel)
    );
    let repriced = RouteBook::new(
        &parcel,
        Digest32::of("forl.slate.oracle", b"new-edition"),
        routes(&parcel, &offers),
    )
    .unwrap();
    assert_eq!(
        repriced.check(&parcel, &cap, &plan),
        Err(PlanError::StalePlan)
    );
    assert_eq!(
        book.check(&parcel, &limits([3, 1, 0, 0]), &plan),
        Err(PlanError::StalePlan)
    );
    let mut altered = plan.clone();
    altered.used.insert(Resource::SulfurNmol, 0);
    assert_eq!(
        book.check(&parcel, &cap, &altered),
        Err(PlanError::StalePlan)
    );
    let mut changed = plan;
    changed.choices[0] = 1;
    changed.value_micro_usd = 11;
    assert_eq!(
        book.check(&parcel, &cap, &changed),
        Err(PlanError::StalePlan)
    );
}

#[test]
fn a_one_femtogram_capacity_increment_changes_the_optimum_above_binary64_precision() {
    let parcel = assays::parcel(true);
    let large = 1_i128 << 54;
    let offers = vec![
        vec![(12, [1, 0, 0, large]), (3, [0, 0, 0, large - 1])],
        vec![(6, [0, 0, 0, 1])],
    ];
    let book = RouteBook::new(&parcel, prices(), routes(&parcel, &offers)).unwrap();
    let binding = book
        .solve(&limits([1, 0, 0, large]), &mut Budget(100))
        .unwrap();
    let relieved = book
        .solve(&limits([1, 0, 0, large + 1]), &mut Budget(100))
        .unwrap();
    assert_eq!(binding.choices, vec![1, 0]);
    assert_eq!(relieved.choices, vec![0, 0]);
    assert_eq!(relieved.value_micro_usd - binding.value_micro_usd, 9);
    assert_eq!(binding.used[&Resource::CokerFeedFg], large);
    assert_eq!(relieved.used[&Resource::CokerFeedFg], large + 1);
}

#[test]
fn stale_assay_in_a_dominated_route_and_invalid_rows_are_never_ignored() {
    let parcel = assays::parcel(true);
    let reissued = assays::parcel_at(true, 2);
    assert_eq!(parcel.whole(), reissued.whole());
    let offers = vec![vec![(8, [1, 1, 0, 0]), (-10, [2, 2, 0, 0])]];
    let mut stale = routes(&parcel, &offers);
    stale[0][1].parcel = reissued.digest();
    assert!(matches!(
        RouteBook::new(&parcel, prices(), stale),
        Err(PlanError::StaleParcel)
    ));
    let mut negative = routes(&parcel, &offers);
    negative[0][1].loads.insert(Resource::SulfurNmol, -1);
    assert!(matches!(
        RouteBook::new(&parcel, prices(), negative),
        Err(PlanError::InvalidRoutes)
    ));
    assert!(matches!(
        RouteBook::new(&parcel, prices(), vec![vec![]]),
        Err(PlanError::InvalidRoutes)
    ));

    let book = RouteBook::new(&parcel, prices(), routes(&parcel, &offers)).unwrap();
    let mut missing = limits([2, 2, 0, 0]);
    missing.capacity.remove(&Resource::SulfurNmol);
    assert!(matches!(
        book.solve(&missing, &mut Budget(100)),
        Err(PlanError::MissingCapacity(Resource::SulfurNmol))
    ));
    assert!(matches!(
        book.solve(&limits([-1, 2, 0, 0]), &mut Budget(100)),
        Err(PlanError::InvalidLimits)
    ));
}

#[test]
fn overflowing_required_objective_never_wraps_or_saturates() {
    let parcel = assays::parcel(true);
    let offers = vec![vec![(i128::MAX, [1, 0, 0, 0])], vec![(1, [1, 0, 0, 0])]];
    let result = RouteBook::new(&parcel, prices(), routes(&parcel, &offers))
        .and_then(|book| book.solve(&limits([2, 0, 0, 0]), &mut Budget(100)));
    assert!(matches!(result, Err(PlanError::Overflow)));
}
