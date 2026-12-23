//! Complete interval coverage is separate from selecting accounting timestamps.
use super::*;

fn interval(
    f: &Fixture,
    start: i64,
    end: i64,
    rows: &[(ComponentIx, i64, i16)],
) -> EmissionInterval {
    EmissionInterval::new(
        SimTimeNs(start),
        SimTimeNs(end),
        f.run(start, f.inventory(rows)),
        digest(&format!("execution-{start}-{end}")),
    )
    .unwrap()
}

fn integrate(
    start: i64,
    end: i64,
    intervals: &[&EmissionInterval],
) -> Result<EmissionPeriod, PeriodError> {
    EmissionPeriod::integrate(SimTimeNs(start), SimTimeNs(end), intervals.iter().copied())
}

#[test]
fn unequal_intervals_sum_amounts_once_and_preserve_subgram_mass() {
    let f = Fixture::new();
    let a = interval(&f, 0, 3, &[(SO2, 5_000, 0), (WATER, 10_000, 0)]);
    let b = interval(&f, 3, 20, &[(SO2, 5_000, 0), (WATER, 20_000, 0)]);
    let period = integrate(0, 20, &[&b, &a]).unwrap();
    assert_eq!(period.start(), SimTimeNs(0));
    assert_eq!(period.end(), SimTimeNs(20));
    assert_eq!(period.steps(), 2);
    assert_eq!(period.interval_digests(), &[a.digest(), b.digest()]);
    let so2 = period.total().pollutant(Pollutant::So2).unwrap();
    assert_eq!(so2.amount_nmol(), 10_000_000);
    assert_eq!(so2.mass_fg(), 640_600_000_000_000);
    assert_eq!(so2.rounded_grams(), 1);
    assert_eq!(
        a.physical()
            .total()
            .pollutant(Pollutant::So2)
            .unwrap()
            .rounded_grams(),
        0
    );
    assert_eq!(
        period.total().unreported_elements().atoms_nmol[1],
        60_000_000
    );
    assert_eq!(
        period.total().unreported_elements().atoms_nmol[8],
        30_000_000
    );
    let owner = f.plan.source_for(&f.flare).unwrap().unwrap();
    assert_eq!(period.sources()[owner], *period.total());
    let ordered = integrate(0, 20, &[&a, &b]).unwrap();
    assert_eq!(period, ordered);
}

#[test]
fn missing_time_refuses_even_when_the_timestamp_sum_would_look_valid() {
    let f = Fixture::new();
    let before = interval(&f, 0, 3, &[(SO2, 5_000, 0)]);
    let after = interval(&f, 4, 10, &[(SO2, 5_000, 0)]);
    // The existing accounting-entry query deliberately does not assert coverage.
    let timestamps = EmissionWindow::integrate(
        SimTimeNs(0),
        SimTimeNs(10),
        [before.physical(), after.physical()],
    )
    .unwrap();
    assert_eq!(timestamps.steps(), 2);
    assert_eq!(
        integrate(0, 10, &[&after, &before]),
        Err(PeriodError::Gap {
            start: SimTimeNs(3),
            end: SimTimeNs(4),
        })
    );
    assert_eq!(
        integrate(-1, 3, &[&before]),
        Err(PeriodError::Gap {
            start: SimTimeNs(-1),
            end: SimTimeNs(0),
        })
    );
    assert_eq!(
        integrate(0, 10, &[&before]),
        Err(PeriodError::Gap {
            start: SimTimeNs(3),
            end: SimTimeNs(10),
        })
    );
}

#[test]
fn absent_coverage_is_distinct_from_an_explicit_zero_interval() {
    let f = Fixture::new();
    assert_eq!(
        integrate(0, 10, &[]),
        Err(PeriodError::Gap {
            start: SimTimeNs(0),
            end: SimTimeNs(10),
        })
    );
    let empty = interval(&f, 0, 10, &[]);
    let period = integrate(0, 10, &[&empty]).unwrap();
    assert_eq!(period.total().mass_fg(), 0);
    assert_eq!(period.steps(), 1);
    assert_eq!(period.sources().len(), 1);
    assert_eq!(period.total().elements(), &ElementInventory::default());
}

#[test]
fn duplicate_and_partially_overlapping_intervals_are_never_double_counted() {
    let f = Fixture::new();
    let a = interval(&f, 0, 5, &[]);
    let overlap = interval(&f, 4, 10, &[]);
    assert_eq!(
        integrate(0, 10, &[&overlap, &a]),
        Err(PeriodError::Overlap {
            previous_end: SimTimeNs(5),
            next_start: SimTimeNs(4),
        })
    );
    assert_eq!(
        integrate(0, 5, &[&a, &a]),
        Err(PeriodError::Overlap {
            previous_end: SimTimeNs(5),
            next_start: SimTimeNs(0),
        })
    );
    let inside = interval(&f, 1, 2, &[]);
    assert_eq!(
        integrate(0, 5, &[&inside, &a]),
        Err(PeriodError::Overlap {
            previous_end: SimTimeNs(5),
            next_start: SimTimeNs(1),
        })
    );
}

#[test]
fn partial_intervals_require_refined_physics_not_proportional_allocation() {
    let f = Fixture::new();
    let burst = interval(&f, 0, 10, &[(SO2, 1_000_000, 0)]);
    for (start, end) in [(1, 10), (0, 9), (1, 9)] {
        assert_eq!(
            integrate(start, end, &[&burst]),
            Err(PeriodError::PartialInterval {
                start: SimTimeNs(0),
                end: SimTimeNs(10),
            })
        );
    }
}

#[test]
fn period_boundary_keeps_the_last_interval_once_across_adjacent_closes() {
    let f = Fixture::new();
    let prior = interval(&f, -10, 0, &[(CO2, 9_000_000, 0)]);
    let a = interval(&f, 0, 10, &[(CO2, 1_000_000, 0)]);
    let b = interval(&f, 10, 20, &[(CO2, 2_000_000, 0)]);
    let later = interval(&f, 20, 30, &[(CO2, 9_000_000, 0)]);
    let history = [&later, &a, &prior, &b];
    let first = integrate(0, 10, &history).unwrap();
    let second = integrate(10, 20, &history).unwrap();
    let whole = integrate(0, 20, &history).unwrap();
    assert_eq!(first.interval_digests(), &[a.digest()]);
    assert_eq!(second.interval_digests(), &[b.digest()]);
    assert_eq!(whole.interval_digests(), &[a.digest(), b.digest()]);
    let mass =
        |period: &EmissionPeriod| period.total().pollutant(Pollutant::Co2).unwrap().mass_fg();
    assert_eq!(mass(&whole), 132_030_000_000_000_000);
    assert_eq!(mass(&whole), mass(&first) + mass(&second));
    // Immediate termination at the closing boundary needs no next-period entry.
    assert_eq!(first, integrate(0, 10, &[&a]).unwrap());
}

#[test]
fn interval_admission_rejects_invalid_bounds_and_timestamp_mismatch() {
    let f = Fixture::new();
    let physical = f.run(0, f.inventory(&[]));
    for (start, end) in [(0, 0), (1, 0)] {
        assert_eq!(
            EmissionInterval::new(
                SimTimeNs(start),
                SimTimeNs(end),
                physical.clone(),
                digest("run"),
            ),
            Err(PeriodError::InvalidWindow {
                start: SimTimeNs(start),
                end: SimTimeNs(end),
            })
        );
        assert_eq!(
            integrate(start, end, &[]),
            Err(PeriodError::InvalidWindow {
                start: SimTimeNs(start),
                end: SimTimeNs(end),
            })
        );
    }
    assert_eq!(
        EmissionInterval::new(SimTimeNs(1), SimTimeNs(2), physical, digest("run")),
        Err(PeriodError::TimestampMismatch {
            start: SimTimeNs(1),
            at: SimTimeNs(0),
        })
    );
}

#[test]
fn intervals_and_periods_bind_execution_receipts_and_physical_boundaries() {
    let f = Fixture::new();
    let physical = f.run(0, f.inventory(&[(CO2, 1_000_000, 0)]));
    let make = |end, receipt| {
        EmissionInterval::new(SimTimeNs(0), SimTimeNs(end), physical.clone(), receipt).unwrap()
    };
    let a = make(10, digest("execution-a"));
    let b = make(10, digest("execution-b"));
    let c = make(20, digest("execution-a"));
    assert_eq!(a.physical(), &physical);
    assert_eq!(a.execution_digest(), digest("execution-a"));
    assert_ne!(a.digest(), b.digest());
    assert_ne!(a.digest(), c.digest());
    assert_ne!(
        integrate(0, 10, &[&a]).unwrap().digest(),
        integrate(0, 10, &[&b]).unwrap().digest()
    );
    assert_ne!(
        integrate(0, 10, &[&a]).unwrap().digest(),
        integrate(0, 20, &[&c]).unwrap().digest()
    );
}

#[test]
fn complete_periods_still_reject_changed_graph_routes_layout_and_weights() {
    let f = Fixture::new();
    let a = interval(&f, 0, 5, &[(CO2, 1_000_000, 0)]);
    let graph = AttributionPlan::new(
        digest("new-graph"),
        [air(f.flare.clone(), SourceClass::Flare)],
    )
    .unwrap();
    let routes = AttributionPlan::new(
        f.plan.graph_digest(),
        [air(f.flare.clone(), SourceClass::StationaryCombustion)],
    )
    .unwrap();
    let layout = ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("synthetic").unwrap(),
            digest: digest("new-layout"),
        },
        f.layout.slots().to_vec(),
    )
    .unwrap();
    let weights =
        AtomicWeights::new(f.weights.revision(), &[(6, 12_011_000), (8, 16_000_000)]).unwrap();
    for (plan, layout, weights) in [
        (&graph, &f.layout, &f.weights),
        (&routes, &f.layout, &f.weights),
        (&f.plan, &layout, &f.weights),
        (&f.plan, &f.layout, &weights),
    ] {
        let inventory = StreamInventory::new(
            layout,
            [(
                CO2,
                MaterialAmount::Species {
                    umol: 1_000_000,
                    carry_nmol: 0,
                },
            )],
            [],
        )
        .unwrap();
        let physical = PhysicalEmissions::evaluate(
            plan,
            layout,
            weights,
            SimTimeNs(5),
            &BTreeMap::from([(f.flare.clone(), inventory)]),
        )
        .unwrap();
        let b =
            EmissionInterval::new(SimTimeNs(5), SimTimeNs(10), physical, digest("run")).unwrap();
        assert_eq!(
            integrate(0, 10, &[&a, &b]),
            Err(PeriodError::Emission(EmissionError::WindowContextMismatch(
                SimTimeNs(5)
            )))
        );
    }
}

#[test]
fn period_overflow_refuses_without_mutating_admitted_intervals() {
    let f = Fixture::new();
    // Each amount is below i128::MAX, while their two-interval sum exceeds it.
    let weights = AtomicWeights::new(
        digest("overflow-weights"),
        &[(6, 1_i64 << 52), (8, 1_i64 << 52)],
    )
    .unwrap();
    let make = |start, end| {
        let physical = PhysicalEmissions::evaluate(
            &f.plan,
            &f.layout,
            &weights,
            SimTimeNs(start),
            &BTreeMap::from([(f.flare.clone(), f.inventory(&[(CO2, i64::MAX, 0)]))]),
        )
        .unwrap();
        EmissionInterval::new(SimTimeNs(start), SimTimeNs(end), physical, digest("run")).unwrap()
    };
    let a = make(0, 5);
    let b = make(5, 10);
    let before = [a.digest(), b.digest()];
    assert!(a.physical().total().mass_fg() > i128::MAX / 2);
    assert_eq!(
        integrate(0, 10, &[&a, &b]),
        Err(PeriodError::Emission(EmissionError::ArithmeticOverflow))
    );
    assert_eq!(before, [a.digest(), b.digest()]);
}
