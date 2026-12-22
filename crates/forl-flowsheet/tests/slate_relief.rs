//! §13.10 paired re-solves. These synthetic offers isolate the gate predicate
//! from any single process model or market forecast.
#[path = "../examples/crude_slate/assays.rs"]
mod assays;

use forl_flowsheet::network::{Digest32, Stop, UnitId, WorkMeter, WorkUnits};
use forl_flowsheet::slate::relief::{ReliefError, ReliefStudy};
use forl_flowsheet::slate::{Limits, Loads, PlanError, Resource::*, Route, RouteBook};
use forl_unitops::slate::CrudeParcel;
use std::collections::BTreeSet;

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

const PIT: i128 = 270_000_000_000_000_000;
const BUDGET: u64 = 100_000;

fn limits() -> Limits {
    Limits {
        site: UnitId::parse("slate-study/SITE-1").unwrap(),
        capacity: Loads::from([
            (HydrogenNmol, 10),
            (SulfurNmol, 8),
            (AmineNmol, 12),
            (CokerFeedFg, PIT),
        ]),
    }
}

fn sulfur() -> Loads {
    Loads::from([(HydrogenNmol, 5), (SulfurNmol, 1), (AmineNmol, 2)])
}

fn bottoms() -> Loads {
    Loads::from([(CokerFeedFg, 1)])
}

fn study() -> ReliefStudy {
    ReliefStudy::new(limits(), sulfur(), bottoms()).unwrap()
}

fn prices() -> Digest32 {
    Digest32::of("forl.slate.relief.fixture", b"prices")
}

fn book(parcel: &CrudeParcel, heavy: bool, slack: i128) -> RouteBook {
    let route = |name: &str, value_micro_usd, loads| Route {
        name: name.into(),
        parcel: parcel.digest(),
        physical: Digest32::of("forl.slate.relief.fixture", name.as_bytes()),
        value_micro_usd,
        loads,
    };
    // Each base optimum can touch the same four limits. Heavy requires
    // the entire sulfur vector and one extra fg of coker throughput to
    // upgrade the corresponding pool. Direct sale at a loss is explicit.
    let [h, s, a, b] = if heavy {
        [15, 9, 14, PIT + 1]
    } else {
        [10, 8, 12, PIT]
    };
    let treating = vec![
        route(
            "base-grade",
            101,
            Loads::from([
                (HydrogenNmol, 10 - slack),
                (SulfurNmol, 8 - slack),
                (AmineNmol, 12 - slack),
            ]),
        ),
        route(
            "premium",
            123,
            Loads::from([(HydrogenNmol, h), (SulfurNmol, s), (AmineNmol, a)]),
        ),
    ];
    let residue = vec![
        route(
            "partial-upgrade",
            -5,
            Loads::from([(CokerFeedFg, PIT - slack)]),
        ),
        route("full-upgrade", 9, Loads::from([(CokerFeedFg, b)])),
    ];
    RouteBook::new(parcel, prices(), vec![treating, residue]).unwrap()
}

#[test]
fn each_vector_is_valued_by_changing_only_its_own_capacities() {
    let light = assays::parcel(false);
    let heavy = assays::parcel(true);
    let l = book(&light, false, 0);
    let h = book(&heavy, true, 0);
    let mut budget = Budget(BUDGET);
    let result = study()
        .compare((&light, &l), (&heavy, &h), &mut budget)
        .unwrap();
    assert!(result.supports_swap());
    let mut work = 0;
    for (comparison, increment, choice, gain) in [
        (&result.sulfur, sulfur(), vec![1, 0], 22),
        (&result.bottoms, bottoms(), vec![0, 1], 14),
    ] {
        let expected: BTreeSet<_> = increment.keys().copied().collect();
        assert_eq!(comparison.light.binding, expected);
        assert_eq!(comparison.heavy.binding, expected);
        assert_eq!(comparison.light.base.value_micro_usd, 132);
        assert_eq!(comparison.light.gain_micro_usd, 0);
        let pair = &comparison.heavy;
        assert_eq!(pair.base.value_micro_usd, 96);
        assert_eq!(pair.base.choices, [0, 0]);
        assert_eq!(pair.relieved.choices, choice);
        assert_eq!(pair.relieved.value_micro_usd, 96 + gain);
        assert_eq!(pair.gain_micro_usd, gain);
        let mut relaxed = limits();
        for (row, delta) in increment {
            *relaxed.capacity.get_mut(&row).unwrap() += delta;
        }
        assert_eq!(pair.relieved.used, relaxed.capacity);
        h.check(&heavy, &limits(), &pair.base).unwrap();
        h.check(&heavy, &relaxed, &pair.relieved).unwrap();
        assert!(h.check(&heavy, &limits(), &pair.relieved).is_err());
        for control in [&comparison.slack_light, &comparison.slack_heavy] {
            assert_eq!(control.base.choices, [1, 1]);
            assert_eq!(control.base.value_micro_usd, 132);
            assert_eq!(control.relieved.value_micro_usd, 132);
            assert_eq!(control.gain_micro_usd, 0);
            assert!(control.binding.is_empty());
        }
        for solve in [
            &comparison.light,
            &comparison.heavy,
            &comparison.slack_light,
            &comparison.slack_heavy,
        ] {
            assert_ne!(solve.base.problem(), solve.relieved.problem());
            work += solve.base.evaluated + solve.relieved.evaluated;
        }
    }
    assert_eq!(BUDGET - budget.0, work);
}

#[test]
fn positive_discrete_gains_without_a_binding_heavy_passport_do_not_pass() {
    let light = assays::parcel(false);
    let heavy = assays::parcel(true);
    let l = book(&light, false, 0);
    let h = book(&heavy, true, 1);
    let result = study()
        .compare((&light, &l), (&heavy, &h), &mut Budget(BUDGET))
        .unwrap();
    assert_eq!(result.sulfur.heavy.gain_micro_usd, 22);
    assert_eq!(result.bottoms.heavy.gain_micro_usd, 14);
    assert!(result.sulfur.heavy.binding.is_empty());
    assert!(result.bottoms.heavy.binding.is_empty());
    assert!(!result.supports_swap());
}

#[test]
fn binding_and_a_gain_on_only_one_arm_do_not_establish_the_swap() {
    let light = assays::parcel(false);
    let heavy = assays::parcel(true);
    let l = book(&light, false, 0);
    let h = book(&heavy, true, 0);
    // The light coker upgrade now also requires the single extra fg.
    let mut routes = l.blocks().to_vec();
    routes[1][1].loads.insert(CokerFeedFg, PIT + 1);
    let constrained = RouteBook::new(&light, prices(), routes).unwrap();
    let result = study()
        .compare((&light, &constrained), (&heavy, &h), &mut Budget(BUDGET))
        .unwrap();
    assert_eq!(result.sulfur.light.gain_micro_usd, 0);
    assert_eq!(result.sulfur.heavy.gain_micro_usd, 22);
    assert_eq!(result.bottoms.light.gain_micro_usd, 14);
    assert_eq!(result.bottoms.heavy.gain_micro_usd, 14);
    assert!(result.bottoms.heavy.binding.contains(&CokerFeedFg));
    assert!(!result.supports_swap());
}

#[test]
fn row_units_do_not_change_the_verdict_and_incomplete_re_solves_never_publish() {
    let light = assays::parcel(false);
    let heavy = assays::parcel(true);
    let l = book(&light, false, 0);
    let h = book(&heavy, true, 0);
    let study = study();
    let mut meter = Budget(BUDGET);
    study
        .compare((&light, &l), (&heavy, &h), &mut meter)
        .unwrap();
    let full = BUDGET - meter.0;
    let mut short = Budget(full - 1);
    assert_eq!(
        study.compare((&light, &l), (&heavy, &h), &mut short),
        Err(ReliefError::Plan(PlanError::Stopped(Stop::Budget)))
    );
    assert_eq!(short.0, 0);
    for row in [HydrogenNmol, AmineNmol, SulfurNmol, CokerFeedFg] {
        let mut meter = Budget(BUDGET);
        study
            .check_scale((&light, &l), (&heavy, &h), row, 1000, &mut meter)
            .unwrap();
        assert_eq!(BUDGET - meter.0, 2 * full);
        let mut short = Budget(2 * full - 1);
        assert!(
            study
                .check_scale((&light, &l), (&heavy, &h), row, 1000, &mut short)
                .is_err()
        );
    }
    for scale in [0, 1, -1, i128::MAX] {
        assert!(
            study
                .check_scale(
                    (&light, &l),
                    (&heavy, &h),
                    CokerFeedFg,
                    scale,
                    &mut Budget(BUDGET),
                )
                .is_err()
        );
    }
}

#[test]
fn an_unused_zero_capacity_row_cannot_provide_a_binding_witness() {
    let light = assays::parcel(false);
    let heavy = assays::parcel(true);
    let l = book(&light, false, 1);
    let h = book(&heavy, true, 1);
    let mut cap = limits();
    cap.capacity.insert(FuelOilFg, 0);
    let study = ReliefStudy::new(
        cap,
        sulfur(),
        Loads::from([(CokerFeedFg, 1), (FuelOilFg, 1)]),
    )
    .unwrap();
    let result = study
        .compare((&light, &l), (&heavy, &h), &mut Budget(BUDGET))
        .unwrap();
    assert_eq!(result.bottoms.heavy.gain_micro_usd, 14);
    assert!(result.bottoms.heavy.binding.is_empty());
    assert!(!result.bottoms.supports_swap());
}

#[test]
fn relief_limits_and_differences_must_fit_even_if_each_objective_fits() {
    let mut cap = limits();
    cap.capacity.insert(CokerFeedFg, i128::MAX);
    assert_eq!(
        ReliefStudy::new(cap, sulfur(), bottoms()),
        Err(ReliefError::Plan(PlanError::Overflow))
    );

    let light = assays::parcel(false);
    let heavy = assays::parcel(true);
    let l = book(&light, false, 0);
    let mut blocks = book(&heavy, true, 0).blocks().to_vec();
    blocks[0][0].value_micro_usd = i128::MIN;
    blocks[0][1].value_micro_usd = 1;
    for route in &mut blocks[1] {
        route.value_micro_usd = 0;
    }
    let h = RouteBook::new(&heavy, prices(), blocks).unwrap();
    assert_eq!(
        h.solve(&limits(), &mut Budget(BUDGET))
            .unwrap()
            .value_micro_usd,
        i128::MIN
    );
    assert_eq!(
        study().compare((&light, &l), (&heavy, &h), &mut Budget(BUDGET)),
        Err(ReliefError::Plan(PlanError::Overflow))
    );
}

#[test]
fn stale_assays_mixed_prices_and_noncomparable_route_books_cannot_pass() {
    let light = assays::parcel(false);
    let heavy = assays::parcel(true);
    let l = book(&light, false, 0);
    let h = book(&heavy, true, 0);
    let newer = assays::parcel_at(true, 2);
    assert_eq!(newer.whole(), heavy.whole());
    let repriced = RouteBook::new(
        &heavy,
        Digest32::of("forl.slate.relief.fixture", b"other"),
        h.blocks().to_vec(),
    )
    .unwrap();
    let truncated = RouteBook::new(&heavy, prices(), h.blocks()[..1].to_vec()).unwrap();
    for second in [
        (&newer, &h),
        (&heavy, &repriced),
        (&light, &l),
        (&heavy, &truncated),
    ] {
        assert!(
            study()
                .compare((&light, &l), second, &mut Budget(BUDGET))
                .is_err()
        );
    }
}

#[test]
fn only_positive_increments_on_installed_resources_of_the_right_group_are_valid() {
    for wrong in [
        Loads::new(),
        Loads::from([(HydrogenNmol, 0)]),
        Loads::from([(SulfurNmol, -1)]),
        Loads::from([(HydrogenNmol, 5), (CokerFeedFg, 1)]),
    ] {
        assert!(ReliefStudy::new(limits(), wrong, bottoms()).is_err());
    }
    for wrong in [
        Loads::new(),
        Loads::from([(AmineNmol, 1)]),
        Loads::from([(CokerFeedFg, 0)]),
        Loads::from([(CokerFeedFg, -1)]),
        Loads::from([(FuelOilFg, 10)]),
    ] {
        assert!(ReliefStudy::new(limits(), sulfur(), wrong).is_err());
    }
    for row in [FccFeedFg, FuelOilFg] {
        let mut alternate = limits();
        alternate.capacity.remove(&CokerFeedFg);
        alternate.capacity.insert(row, PIT);
        assert!(
            ReliefStudy::new(
                alternate,
                Loads::from([(HydrogenNmol, 1)]),
                Loads::from([(row, 1)]),
            )
            .is_ok()
        );
    }
}
