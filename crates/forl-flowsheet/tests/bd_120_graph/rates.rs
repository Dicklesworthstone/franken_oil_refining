use super::*;
use forl_flowsheet::{
    AdvanceError, CapacityRate, CapacityRateError, FeedCapacityRate, FeedFloor, FeedFloorError,
    FeedFloorRate, FlowsheetSequence, PhysicalInterval, RateEnvelopeError, RateEnvelopes,
    SequenceContextKind, SequenceError, UtilityCapacity, UtilityCapacityError, UtilityCapacityRate,
    UtilityKind,
};

fn rate(amount: i128, period: i64) -> CapacityRate {
    CapacityRate::new(amount, period, SimTimeNs(0)).unwrap()
}

fn passport(name: &str) -> PassportId {
    PassportId::parse(&format!("PP-SITE-000001-UTIL-1-{name}")).unwrap()
}

fn context<'a>(
    f: &'a Fixture,
    start: i64,
    feeds: &'a BTreeMap<Port, ProcessStream>,
    meter: &'a mut Meter,
) -> StepContext<'a> {
    StepContext {
        step: SimTimeNs(start),
        layout: &f.layout,
        weights: &f.weights,
        feeds,
        max_passes: 1,
        meter,
        energy_budget: PlantEnergyBudget {
            max_abs_residual_j: 0,
            max_cumulative_abs_residual_j: 0,
        },
    }
}

fn once(f: &Fixture, kernel: &dyn UnitKernel<Error = NetworkKernelError>) -> FlowsheetGraph {
    f.graph(
        vec![node("A", kernel)],
        vec![],
        vec![port("A", 0)],
        vec![port("A", 0)],
    )
    .unwrap()
}

fn heat_rate(amount: i128, period: i64, units: &[&str]) -> RateEnvelopes {
    RateEnvelopes {
        utility_capacities: vec![UtilityCapacityRate {
            passport: passport("heat-rate"),
            kind: UtilityKind::Heating,
            units: units.iter().map(|name| id(name)).collect(),
            maximum_energy: rate(amount, period),
        }],
        ..RateEnvelopes::default()
    }
}

// One joule of heat per micromole of the synthetic CH2 feed. Changing only
// the integrated feed changes duty, without changing the physical kernel pin.
struct Heater {
    spec: KernelSpec,
}

impl UnitKernel for Heater {
    type Error = NetworkKernelError;
    fn spec(&self) -> &KernelSpec {
        &self.spec
    }
    fn evaluate(
        &self,
        _: &ComponentLayout,
        inputs: &[ProcessStream],
        _: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        let carbon = match inputs[0].inventory.rows().get(&ComponentIx(0)) {
            Some(MaterialAmount::Attributed { bulk_umol, .. }) => bulk_umol[0],
            None => 0,
            _ => panic!("fixture expects attributed oil"),
        };
        let reference = self.spec.card.reference();
        let mut outlet = inputs[0].clone();
        outlet.enthalpy = total(
            reference,
            inputs[0].flow_enthalpy_on(reference).unwrap() + carbon,
        );
        let mut output = KernelOutput::transfer(vec![outlet]);
        output.heat_into_unit_j = carbon;
        Ok(output)
    }
}

#[test]
fn integer_allowance_telescopes_across_odd_negative_and_reordered_intervals() {
    let r = rate(5, 11);
    let bounds = [-29, -17, -1, 0, 3, 7, 15, 44];
    let pieces: Vec<_> = bounds
        .windows(2)
        .map(|pair| r.integrate(SimTimeNs(pair[0]), SimTimeNs(pair[1])).unwrap())
        .collect();
    assert_eq!(
        pieces.iter().sum::<i128>(),
        r.integrate(SimTimeNs(-29), SimTimeNs(44)).unwrap()
    );
    for (pair, value) in bounds.windows(2).zip(&pieces).rev() {
        assert_eq!(
            *value,
            r.integrate(SimTimeNs(pair[0]), SimTimeNs(pair[1])).unwrap()
        );
        // Independent small-number cumulative formula uses Euclidean floor.
        assert_eq!(
            *value,
            (5_i128 * i128::from(pair[1])).div_euclid(11)
                - (5_i128 * i128::from(pair[0])).div_euclid(11)
        );
    }
    assert_eq!(rate(1, 3).integrate(SimTimeNs(0), SimTimeNs(1)).unwrap(), 0);
    assert_eq!(rate(1, 3).integrate(SimTimeNs(1), SimTimeNs(2)).unwrap(), 0);
    assert_eq!(rate(1, 3).integrate(SimTimeNs(2), SimTimeNs(3)).unwrap(), 1);
    assert_eq!(r.integrate(SimTimeNs(-4), SimTimeNs(-4)).unwrap(), 0);
}

#[test]
fn full_time_axis_does_not_overflow_absolute_products_or_span() {
    assert_eq!(
        rate(1, 1)
            .integrate(SimTimeNs(i64::MIN), SimTimeNs(i64::MAX))
            .unwrap(),
        i128::from(u64::MAX)
    );
    let r = CapacityRate::new(i128::MAX, i64::MAX, SimTimeNs(i64::MIN)).unwrap();
    assert_eq!(
        r.integrate(SimTimeNs(i64::MAX - 1), SimTimeNs(i64::MAX))
            .unwrap(),
        i128::from(u64::MAX) + 3
    );
    assert_eq!(
        rate(i128::MAX, 1)
            .integrate(SimTimeNs(-1), SimTimeNs(0))
            .unwrap(),
        i128::MAX
    );
    assert_eq!(
        rate(i128::MAX, 1).integrate(SimTimeNs(-1), SimTimeNs(1)),
        Err(CapacityRateError::AmountOverflow)
    );
    assert_eq!(
        rate(0, 1)
            .integrate(SimTimeNs(i64::MIN), SimTimeNs(i64::MAX))
            .unwrap(),
        0
    );
    assert!(matches!(
        rate(1, 1).integrate(SimTimeNs(2), SimTimeNs(1)),
        Err(CapacityRateError::ReversedInterval { .. })
    ));
    assert_eq!(
        CapacityRate::new(-1, 1, SimTimeNs(0)),
        Err(CapacityRateError::NegativeAmount)
    );
    assert_eq!(
        CapacityRate::new(1, 0, SimTimeNs(0)),
        Err(CapacityRateError::NonpositivePeriod)
    );
    assert_eq!(
        CapacityRate::new(1, -1, SimTimeNs(0)),
        Err(CapacityRateError::NonpositivePeriod)
    );
}

#[test]
fn sequence_shares_one_pinned_allowance_across_unequal_event_boundaries() {
    let f = Fixture::new();
    let heater = Heater {
        spec: f.spec("rate-heater", 1, 1, 0),
    };
    let graph = once(&f, &heater)
        .with_rate_envelopes(heat_rate(5, 10, &["A"]))
        .unwrap();
    let kernels = BTreeMap::from([(
        id("A"),
        &heater as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let opening = FlowsheetState::default();
    let mut sequence = FlowsheetSequence::new(
        &graph,
        &f.layout,
        &f.weights,
        SimTimeNs(0),
        opening.clone(),
        0,
    )
    .unwrap();
    let mut used = 0;
    let mut allowed = 0;
    let mut meter = Meter(20);
    for (start, end, amount) in [(0, 3, 1), (3, 7, 2), (7, 10, 2)] {
        let feeds = BTreeMap::from([(port("A", 0), f.stream(amount, 0))]);
        let step = sequence
            .advance(
                &graph,
                SimTimeNs(end),
                context(&f, start, &feeds, &mut meter),
                &kernels,
            )
            .unwrap();
        let receipt = &step.result.receipt;
        assert_eq!(receipt.graph, graph.digest());
        assert_eq!(
            receipt.interval,
            Some(PhysicalInterval {
                start: SimTimeNs(start),
                end: SimTimeNs(end)
            })
        );
        let rates = receipt.rate_envelopes.as_ref().unwrap();
        assert_eq!(rates.interval(), receipt.interval.unwrap());
        assert_eq!(rates.declarations_digest(), graph.rate_envelopes().digest());
        assert_eq!(rates.utility_capacities()[0].maximum_j, i128::from(amount));
        used += receipt.utilities[0].used_j;
        allowed += receipt.utilities[0].maximum_j;
    }
    assert_eq!((used, allowed), (5, 5));
    let feeds = BTreeMap::from([(port("A", 0), f.stream(5, 0))]);
    let mut whole =
        FlowsheetSequence::new(&graph, &f.layout, &f.weights, SimTimeNs(0), opening, 0).unwrap();
    whole
        .advance(
            &graph,
            SimTimeNs(10),
            context(&f, 0, &feeds, &mut meter),
            &kernels,
        )
        .unwrap();
    assert_eq!(sequence.totals(), whole.totals());
    assert_eq!(sequence.state(), whole.state());
}

#[test]
fn split_interval_cannot_reuse_full_period_heat_and_failed_state_stays_accepted() {
    let f = Fixture::new();
    let heater = Heater {
        spec: f.spec("rate-heater", 1, 1, 0),
    };
    let graph = once(&f, &heater)
        .with_rate_envelopes(heat_rate(5, 10, &["A"]))
        .unwrap();
    let kernels = BTreeMap::from([(
        id("A"),
        &heater as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let mut sequence = FlowsheetSequence::new(
        &graph,
        &f.layout,
        &f.weights,
        SimTimeNs(0),
        FlowsheetState::default(),
        0,
    )
    .unwrap();
    let before = sequence.clone();
    let mut meter = Meter(10);
    let feeds = BTreeMap::from([(port("A", 0), f.stream(5, 0))]);
    let error = sequence
        .advance(
            &graph,
            SimTimeNs(3),
            context(&f, 0, &feeds, &mut meter),
            &kernels,
        )
        .unwrap_err();
    assert!(matches!(
        error,
        AdvanceError::Run(RunError::UtilityCapacity {
            used_j: 5,
            maximum_j: 1,
            ..
        })
    ));
    assert_eq!(sequence, before);
    assert_eq!(meter.0, 9);
    sequence
        .advance(
            &graph,
            SimTimeNs(10),
            context(&f, 0, &feeds, &mut meter),
            &kernels,
        )
        .unwrap();
    assert_eq!(sequence.end(), SimTimeNs(10));
}

#[test]
fn shared_rate_sums_real_unit_duties() {
    let f = Fixture::new();
    let a = Heater {
        spec: f.spec("rate-a", 1, 1, 0),
    };
    let b = Heater {
        spec: f.spec("rate-b", 1, 1, 0),
    };
    let graph = f
        .graph(
            vec![node("A", &a), node("B", &b)],
            vec![],
            vec![port("A", 0), port("B", 0)],
            vec![port("A", 0), port("B", 0)],
        )
        .unwrap()
        .with_rate_envelopes(heat_rate(10, 10, &["B", "A"]))
        .unwrap();
    let kernels = BTreeMap::from([
        (id("A"), &a as &dyn UnitKernel<Error = NetworkKernelError>),
        (id("B"), &b as &dyn UnitKernel<Error = NetworkKernelError>),
    ]);
    let feeds = BTreeMap::from([
        (port("A", 0), f.stream(3, 0)),
        (port("B", 0), f.stream(3, 0)),
    ]);
    let error = graph
        .run_interval(
            SimTimeNs(5),
            context(&f, 0, &feeds, &mut Meter(10)),
            &FlowsheetState::default(),
            &kernels,
        )
        .unwrap_err();
    assert!(matches!(
        error,
        RunError::UtilityCapacity {
            used_j: 6,
            maximum_j: 5,
            ..
        }
    ));
}

#[test]
fn feed_rate_ceiling_and_floor_use_actual_interval_and_preserve_absolute_caps() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("feed-rate"), 1).unwrap();
    let base = once(&f, &mixer);
    let mass = f
        .weights
        .mass_fg(&f.stream(1, 0).inventory.elements(&f.layout).unwrap())
        .unwrap();
    let rates = RateEnvelopes {
        feed_capacities: vec![FeedCapacityRate {
            unit: id("A"),
            maximum_mass: rate(10 * mass, 10),
        }],
        feed_floors: vec![FeedFloorRate {
            unit: id("A"),
            passport: passport("feed-rate"),
            inlets: vec![0],
            minimum_mass: rate(4 * mass, 10),
        }],
        ..RateEnvelopes::default()
    };
    let graph = base.with_rate_envelopes(rates.clone()).unwrap();
    let kernels = BTreeMap::from([(
        id("A"),
        &mixer as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let run = |graph: &FlowsheetGraph, amount| {
        let feeds = BTreeMap::from([(port("A", 0), f.stream(amount, 0))]);
        graph.run_interval(
            SimTimeNs(5),
            context(&f, 0, &feeds, &mut Meter(10)),
            &FlowsheetState::default(),
            &kernels,
        )
    };
    assert!(
        matches!(run(&graph, 1), Err(RunError::UnstableFeed { minimum_fg, .. }) if minimum_fg == 2 * mass)
    );
    assert!(
        matches!(run(&graph, 6), Err(RunError::Capacity { maximum_fg, .. }) if maximum_fg == 5 * mass)
    );
    let result = run(&graph, 5).unwrap();
    let allowances = result.receipt.rate_envelopes.unwrap();
    assert_eq!(allowances.feed_capacities()[&id("A")], 5 * mass);
    assert_eq!(allowances.feed_floors()[0].minimum_mass_fg, 2 * mass);
    let mut capped = node("A", &mixer);
    capped.max_feed_mass_fg = Some(3 * mass);
    let absolute = f
        .graph(vec![capped], vec![], vec![port("A", 0)], vec![port("A", 0)])
        .unwrap()
        .with_rate_envelopes(rates)
        .unwrap();
    assert!(
        matches!(run(&absolute, 4), Err(RunError::Capacity { maximum_fg, .. }) if maximum_fg == 3 * mass)
    );
    assert!(run(&absolute, 3).is_ok());
}

#[test]
fn missing_invalid_and_overflowing_intervals_refuse_before_work() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("invalid-interval"), 1).unwrap();
    let base = once(&f, &mixer);
    let graph = base
        .clone()
        .with_rate_envelopes(heat_rate(5, 10, &["A"]))
        .unwrap();
    let kernels = BTreeMap::from([(
        id("A"),
        &mixer as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let feeds = BTreeMap::from([(port("A", 0), f.stream(1, 0))]);
    let state = FlowsheetState::default();
    let mut meter = Meter(10);
    assert!(matches!(
        graph.run(context(&f, 0, &feeds, &mut meter), &state, &kernels),
        Err(RunError::MissingInterval)
    ));
    for end in [0, -1] {
        assert!(matches!(
            base.run_interval(
                SimTimeNs(end),
                context(&f, 0, &feeds, &mut meter),
                &state,
                &kernels
            ),
            Err(RunError::InvalidInterval { .. })
        ));
    }
    let huge = base
        .with_rate_envelopes(heat_rate(i128::MAX, 1, &["A"]))
        .unwrap();
    let error = huge
        .run_interval(
            SimTimeNs(2),
            context(&f, 0, &feeds, &mut meter),
            &state,
            &kernels,
        )
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(102));
    assert!(matches!(
        error,
        RunError::CapacityRate(CapacityRateError::AmountOverflow)
    ));
    assert_eq!(meter.0, 10);
}

#[test]
fn zero_demand_receipts_bind_all_allowances_and_interval_endpoints() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("zero-demand"), 1).unwrap();
    let base = once(&f, &mixer);
    let mut rates = heat_rate(0, 10, &["A"]);
    rates.feed_capacities.push(FeedCapacityRate {
        unit: id("A"),
        maximum_mass: rate(0, 10),
    });
    let graph = base.clone().with_rate_envelopes(rates).unwrap();
    let kernels = BTreeMap::from([(
        id("A"),
        &mixer as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let feeds = BTreeMap::from([(port("A", 0), f.stream(0, 0))]);
    let run = |graph: &FlowsheetGraph, end| {
        graph
            .run_interval(
                SimTimeNs(end),
                context(&f, 0, &feeds, &mut Meter(10)),
                &FlowsheetState::default(),
                &kernels,
            )
            .unwrap()
    };
    let a = run(&graph, 1);
    let b = run(&graph, 2);
    assert_eq!(a.products, b.products);
    assert_ne!(a.receipt.digest(), b.receipt.digest());
    assert_eq!(a.receipt.utilities[0].used_j, 0);
    assert_eq!(a.receipt.utilities[0].maximum_j, 0);
    let allowance = a.receipt.rate_envelopes.as_ref().unwrap();
    assert_eq!(allowance.feed_capacities()[&id("A")], 0);
    assert_eq!(allowance.utility_capacities()[0].maximum_j, 0);
    assert_ne!(
        allowance.digest(),
        b.receipt.rate_envelopes.as_ref().unwrap().digest()
    );
    // Even an absolute-only explicit interval binds the supplied endpoint.
    assert_ne!(
        run(&base, 1).receipt.digest(),
        run(&base, 2).receipt.digest()
    );
}

#[test]
fn canonical_rate_pins_survive_other_builders_and_changed_rates_cannot_enter_sequence() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("rate-pins"), 1).unwrap();
    let base = once(&f, &mixer);
    let static_utility = UtilityCapacity {
        passport: passport("absolute"),
        kind: UtilityKind::Heating,
        units: vec![id("A")],
        maximum_j: 100,
    };
    let static_floor = FeedFloor {
        unit: id("A"),
        passport: passport("floor"),
        inlets: vec![0],
        minimum_mass_fg: 1,
    };
    let a = base
        .clone()
        .with_rate_envelopes(heat_rate(5, 10, &["A"]))
        .unwrap()
        .with_feed_floors(vec![static_floor.clone()])
        .unwrap()
        .with_utility_capacities(vec![static_utility.clone()])
        .unwrap();
    let b = base
        .clone()
        .with_utility_capacities(vec![static_utility])
        .unwrap()
        .with_feed_floors(vec![static_floor])
        .unwrap()
        .with_rate_envelopes(heat_rate(5, 10, &["A"]))
        .unwrap();
    assert_eq!(a.digest(), b.digest());
    let rate_only = base
        .clone()
        .with_rate_envelopes(heat_rate(5, 10, &["A"]))
        .unwrap();
    assert_eq!(
        a.with_feed_floors(vec![])
            .unwrap()
            .with_utility_capacities(vec![])
            .unwrap()
            .digest(),
        rate_only.digest()
    );
    assert_eq!(
        rate_only
            .clone()
            .with_rate_envelopes(RateEnvelopes::default())
            .unwrap()
            .digest(),
        base.digest()
    );
    let mut altered = heat_rate(5, 10, &["A"]);
    altered.utility_capacities[0].maximum_energy = CapacityRate::new(5, 10, SimTimeNs(10)).unwrap();
    let shifted = base.with_rate_envelopes(altered).unwrap();
    assert_ne!(shifted.digest(), rate_only.digest()); // Equal outputs do not erase altered provenance.
    assert_eq!(shifted.kernel_digest(), rate_only.kernel_digest());
    let mut sequence = FlowsheetSequence::new(
        &rate_only,
        &f.layout,
        &f.weights,
        SimTimeNs(0),
        FlowsheetState::default(),
        0,
    )
    .unwrap();
    let before = sequence.clone();
    let kernels = BTreeMap::from([(
        id("A"),
        &mixer as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let feeds = BTreeMap::from([(port("A", 0), f.stream(1, 0))]);
    let mut meter = Meter(10);
    assert!(matches!(
        sequence.advance(
            &shifted,
            SimTimeNs(10),
            context(&f, 0, &feeds, &mut meter),
            &kernels
        ),
        Err(AdvanceError::Sequence(SequenceError::ContextMismatch(
            SequenceContextKind::Graph
        )))
    ));
    assert_eq!(sequence, before);
    assert_eq!(meter.0, 10);
}

#[test]
fn malformed_rate_groups_and_cross_builder_passport_collisions_refuse() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("invalid-rates"), 1).unwrap();
    let base = once(&f, &mixer);
    for units in [vec![], vec!["MISSING"], vec!["A", "A"]] {
        assert!(
            base.clone()
                .with_rate_envelopes(heat_rate(1, 1, &units))
                .is_err()
        );
    }
    let rates = heat_rate(5, 10, &["A"]);
    let same_utility = UtilityCapacity {
        passport: passport("heat-rate"),
        kind: UtilityKind::Heating,
        units: vec![id("A")],
        maximum_j: 10,
    };
    let same_floor = FeedFloor {
        unit: id("A"),
        passport: passport("heat-rate"),
        inlets: vec![0],
        minimum_mass_fg: 1,
    };
    assert!(matches!(
        base.clone()
            .with_rate_envelopes(rates.clone())
            .unwrap()
            .with_utility_capacities(vec![same_utility.clone()]),
        Err(UtilityCapacityError::DuplicatePassport(_))
    ));
    assert!(matches!(
        base.clone()
            .with_utility_capacities(vec![same_utility])
            .unwrap()
            .with_rate_envelopes(rates.clone()),
        Err(RateEnvelopeError::DuplicatePassport(_))
    ));
    assert!(matches!(
        base.clone()
            .with_rate_envelopes(rates.clone())
            .unwrap()
            .with_feed_floors(vec![same_floor.clone()]),
        Err(FeedFloorError::DuplicatePassport(_))
    ));
    assert!(matches!(
        base.clone()
            .with_feed_floors(vec![same_floor])
            .unwrap()
            .with_rate_envelopes(rates),
        Err(RateEnvelopeError::DuplicatePassport(_))
    ));
    for inlets in [vec![], vec![1], vec![0, 0]] {
        let rates = RateEnvelopes {
            feed_floors: vec![FeedFloorRate {
                unit: id("A"),
                passport: passport("bad-floor"),
                inlets,
                minimum_mass: rate(1, 1),
            }],
            ..RateEnvelopes::default()
        };
        assert!(base.clone().with_rate_envelopes(rates).is_err());
    }
    let duplicated = FeedCapacityRate {
        unit: id("A"),
        maximum_mass: rate(1, 1),
    };
    assert!(matches!(
        base.with_rate_envelopes(RateEnvelopes {
            feed_capacities: vec![duplicated.clone(), duplicated],
            ..RateEnvelopes::default()
        }),
        Err(RateEnvelopeError::DuplicateUnitCapacity(_))
    ));
}
