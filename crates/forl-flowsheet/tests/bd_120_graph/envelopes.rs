use super::*;
use forl_flowsheet::{FeedFloor, FeedFloorError};

fn floor(unit: &str, name: &str, inlets: Vec<usize>, minimum_mass_fg: i128) -> FeedFloor {
    FeedFloor {
        unit: id(unit),
        passport: PassportId::parse(&format!("PP-SITE-000001-CDU-1-{name}")).unwrap(),
        inlets,
        minimum_mass_fg,
    }
}

fn once_through(f: &Fixture, mixer: &Mixer) -> FlowsheetGraph {
    f.graph(
        vec![node("CDU", mixer)],
        vec![],
        (0..mixer.spec().inlet_count)
            .map(|i| port("CDU", i))
            .collect(),
        vec![port("CDU", 0)],
    )
    .unwrap()
}

#[test]
fn forty_percent_charge_is_unstable_and_utility_flow_cannot_mask_it() {
    let f = Fixture::new();
    // A material pass-through isolates the floor from any fitted column law.
    let mixer = Mixer::new(f.card("minimum-charge"), 2).unwrap();
    let minimum = 60 * 14_000_000_000i128; // 60 umol C + 120 umol H.
    let graph = once_through(&f, &mixer)
        .with_feed_floors(vec![floor("CDU", "minimum-charge", vec![0], minimum)])
        .unwrap();
    let kernels = BTreeMap::from([(
        id("CDU"),
        &mixer as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let state = FlowsheetState::default();
    let original_state = state.clone();
    // The second inlet deliberately exceeds the entire design charge, but is
    // excluded by this passport; neither air nor wash water can fill a feed gap.
    let feeds = BTreeMap::from([
        (port("CDU", 0), f.stream(40, 0)),
        (port("CDU", 1), f.stream(1000, 0)),
    ]);
    let error = f
        .run(&graph, &state, &feeds, &kernels, 1, &mut Meter(10))
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(108));
    assert!(matches!(
        error,
        RunError::UnstableFeed { unit, passport, mass_fg, minimum_fg }
            if unit == id("CDU")
                && passport == graph.feed_floors()[0].passport
                && mass_fg == 40 * 14_000_000_000
                && minimum_fg == minimum
    ));
    assert_eq!(state, original_state);
    for charge in [60, 100] {
        let feeds = BTreeMap::from([
            (port("CDU", 0), f.stream(charge, 0)),
            (port("CDU", 1), f.stream(1000, 0)),
        ]);
        let result = f
            .run(&graph, &state, &feeds, &kernels, 1, &mut Meter(10))
            .unwrap();
        assert_eq!(result.products[&port("CDU", 0)], f.stream(charge + 1000, 0));
        assert_eq!(result.receipt.energy.residual_j, 0);
    }
}

#[test]
fn zero_feed_does_not_silently_mean_a_running_unit_has_shut_down() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("minimum-charge"), 1).unwrap();
    let graph = once_through(&f, &mixer)
        .with_feed_floors(vec![floor("CDU", "minimum-charge", vec![0], 1)])
        .unwrap();
    let kernels = BTreeMap::from([(
        id("CDU"),
        &mixer as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let error = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &BTreeMap::from([(port("CDU", 0), f.stream(0, 0))]),
            &kernels,
            1,
            &mut Meter(10),
        )
        .unwrap_err();
    assert!(matches!(
        error,
        RunError::UnstableFeed {
            mass_fg: 0,
            minimum_fg: 1,
            ..
        }
    ));
}

#[test]
fn floor_uses_exact_signed_carries_salts_and_ash_at_the_equality_boundary() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("minimum-charge"), 1).unwrap();
    let feed = ProcessStream {
        inventory: StreamInventory::new(
            &f.layout,
            [
                (
                    ComponentIx(0),
                    MaterialAmount::Attributed {
                        bulk_umol: [0; 7],
                        ash_ug: 1,
                    },
                ),
                (
                    ComponentIx(1),
                    MaterialAmount::Species {
                        umol: 1,
                        carry_nmol: -1,
                    },
                ),
            ],
            [(TraceAccount::SodiumChloride, 7)],
        )
        .unwrap(),
        enthalpy: total(f.reference, 0),
    };
    // 999 nmol H2 * 2,000,000 fg/nmol + 7 nmol NaCl * 58,000,000
    // fg/nmol + 1 ug ash. No floating-point or whole-micromole conversion.
    let exact_mass = 3_404_000_000i128;
    let kernels = BTreeMap::from([(
        id("CDU"),
        &mixer as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let feeds = BTreeMap::from([(port("CDU", 0), feed.clone())]);
    for minimum in [exact_mass, exact_mass + 1] {
        let graph = once_through(&f, &mixer)
            .with_feed_floors(vec![floor("CDU", "minimum-charge", vec![0], minimum)])
            .unwrap();
        let result = f.run(
            &graph,
            &FlowsheetState::default(),
            &feeds,
            &kernels,
            1,
            &mut Meter(10),
        );
        if minimum == exact_mass {
            assert_eq!(result.unwrap().products[&port("CDU", 0)], feed);
        } else {
            assert!(
                matches!(result, Err(RunError::UnstableFeed { mass_fg, .. }) if mass_fg == exact_mass)
            );
        }
    }
}

#[test]
fn cold_recycle_guesses_do_not_trigger_a_physical_floor_before_convergence() {
    let c = Recycle::new();
    let fresh_mass = c
        .fixture
        .weights
        .mass_fg(
            &c.feeds[&port("MIX", 0)]
                .inventory
                .elements(&c.fixture.layout)
                .unwrap(),
        )
        .unwrap();
    let graph = c
        .graph
        .clone()
        .with_feed_floors(vec![floor(
            "MIX",
            "minimum-circulation",
            vec![0, 1],
            fresh_mass + 1,
        )])
        .unwrap();
    let before = c.state.clone();
    let result = c
        .fixture
        .run(
            &graph,
            &c.state,
            &c.feeds,
            &c.kernels(),
            32,
            &mut Meter(128),
        )
        .unwrap();
    assert!(result.receipt.passes > 1);
    assert_eq!(result.products[&port("SPLIT", 0)], c.feeds[&port("MIX", 0)]);
    assert_eq!(c.state, before);
    let warm = c
        .fixture
        .run(
            &graph,
            &result.state,
            &c.feeds,
            &c.kernels(),
            1,
            &mut Meter(128),
        )
        .unwrap();
    assert_eq!(warm.products, result.products);
    assert_eq!(warm.receipt.passes, 1);
}

#[test]
fn floor_sets_are_canonical_idempotent_and_do_not_rebind_reaction_cards() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("minimum-charge"), 2).unwrap();
    let base = once_through(&f, &mixer);
    let a = floor("CDU", "charge", vec![1, 0], 10);
    let b = floor("CDU", "process", vec![0], 5);
    let first = base
        .clone()
        .with_feed_floors(vec![a.clone(), b.clone()])
        .unwrap();
    let second = base.clone().with_feed_floors(vec![b, a]).unwrap();
    assert_eq!(first.digest(), second.digest());
    assert_eq!(first.feed_floors(), second.feed_floors());
    assert_ne!(base.digest(), first.digest());
    assert_eq!(first.kernel_digest(), base.kernel_digest());
    let repeated = first
        .clone()
        .with_feed_floors(first.feed_floors().to_vec())
        .unwrap();
    assert_eq!(first.digest(), repeated.digest());
    assert_eq!(
        repeated.with_feed_floors(vec![]).unwrap().digest(),
        base.digest()
    );
    let changed = base
        .with_feed_floors(vec![floor("CDU", "charge", vec![0, 1], 11)])
        .unwrap();
    assert_ne!(first.digest(), changed.digest());
}

#[test]
fn malformed_or_impossible_floor_sets_refuse_before_running() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("minimum-charge"), 2).unwrap();
    let graph = once_through(&f, &mixer);
    for (inlets, minimum) in [
        (vec![], 1),
        (vec![0, 0], 1),
        (vec![2], 1),
        (vec![0], 0),
        (vec![0], -1),
    ] {
        assert!(
            graph
                .clone()
                .with_feed_floors(vec![floor("CDU", "bad", inlets, minimum)])
                .is_err()
        );
    }
    assert!(matches!(
        graph
            .clone()
            .with_feed_floors(vec![floor("UNKNOWN", "bad", vec![0], 1)]),
        Err(FeedFloorError::UnknownUnit(_)),
    ));
    let rule = floor("CDU", "charge", vec![0], 1);
    assert!(matches!(
        graph.with_feed_floors(vec![rule.clone(), rule]),
        Err(FeedFloorError::DuplicatePassport(_)),
    ));
    let mut capped = node("CDU", &mixer);
    capped.max_feed_mass_fg = Some(10);
    let graph = f
        .graph(
            vec![capped],
            vec![],
            vec![port("CDU", 0), port("CDU", 1)],
            vec![port("CDU", 0)],
        )
        .unwrap();
    assert!(matches!(
        graph.with_feed_floors(vec![floor("CDU", "impossible", vec![0], 11)]),
        Err(FeedFloorError::AboveUnitCapacity(_)),
    ));
}

#[test]
fn floor_changes_are_bound_into_successful_receipts() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("minimum-charge"), 1).unwrap();
    let base = once_through(&f, &mixer);
    let kernels = BTreeMap::from([(
        id("CDU"),
        &mixer as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let feeds = BTreeMap::from([(port("CDU", 0), f.stream(100, 0))]);
    let run = |minimum| {
        let graph = base
            .clone()
            .with_feed_floors(vec![floor("CDU", "charge", vec![0], minimum)])
            .unwrap();
        f.run(
            &graph,
            &FlowsheetState::default(),
            &feeds,
            &kernels,
            1,
            &mut Meter(10),
        )
        .unwrap()
    };
    let a = run(100);
    let b = run(101);
    assert_eq!(a.products, b.products);
    assert_eq!(a.receipt.kernels, b.receipt.kernels);
    assert_ne!(a.receipt.graph, b.receipt.graph);
    assert_ne!(a.receipt.digest(), b.receipt.digest());
    assert_eq!(a.receipt.digest(), run(100).receipt.digest());
}
