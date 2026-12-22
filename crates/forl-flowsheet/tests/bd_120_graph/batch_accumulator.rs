use super::*;
use forl_flowsheet::network::batch_accumulator::{
    BatchAccumulator, BatchCycle, BatchError, CycleError,
};
use forl_flowsheet::{AdvanceError, FlowsheetSequence, SequenceTotals};

fn context<'a>(
    f: &'a Fixture,
    start: i64,
    feed: &'a BTreeMap<Port, ProcessStream>,
    meter: &'a mut Meter,
) -> StepContext<'a> {
    StepContext {
        step: SimTimeNs(start),
        layout: &f.layout,
        weights: &f.weights,
        feeds: feed,
        max_passes: 1,
        meter,
        energy_budget: PlantEnergyBudget {
            max_abs_residual_j: 0,
            max_cumulative_abs_residual_j: 0,
        },
    }
}

fn accumulator(f: &Fixture, cycle: BatchCycle) -> impl UnitKernel<Error = BatchError<()>> + '_ {
    let thermal = move |inventory: &StreamInventory| -> Result<_, ()> {
        let carbon = inventory.elements(&f.layout).map_err(|_| ())?.atoms_nmol[6] / 1000;
        let moles = i64::try_from(carbon).map_err(|_| ())?;
        Ok((total(f.reference, 4 * moles), moles as u64))
    };
    // Real heterogeneous graphs use MapError. A wrapper that loses endpoints
    // would call start-only evaluate and fail this fixture.
    MapError::new(
        BatchAccumulator::new(f.card("batch"), cycle, thermal).unwrap(),
        |error: BatchError<()>| error,
    )
}

fn initial(f: &Fixture) -> FlowsheetState {
    let empty = f.stream(0, 0);
    let stock = ProcessHoldup {
        inventory: empty.inventory,
        energy: StoredInternalEnergy::from_total_enthalpy(empty.enthalpy, 0).unwrap(),
    };
    FlowsheetState {
        holdups: BTreeMap::from([(id("BATCH"), vec![stock.clone(), stock])]),
        tears: BTreeMap::new(),
    }
}

fn cycle() -> BatchCycle {
    BatchCycle::new(SimTimeNs(0), SimDurationNs(10)).unwrap()
}

fn run_series(edges: &[i64]) -> (FlowsheetState, SequenceTotals) {
    let f = Fixture::new();
    let kernel = accumulator(&f, cycle());
    let outlet = port("BATCH", 0);
    let graph = f
        .graph(
            vec![node("BATCH", &kernel)],
            vec![],
            vec![outlet.clone()],
            vec![outlet.clone()],
        )
        .unwrap();
    let kernels: BTreeMap<_, &dyn UnitKernel<Error = BatchError<()>>> = BTreeMap::from([(
        id("BATCH"),
        &kernel as &dyn UnitKernel<Error = BatchError<()>>,
    )]);
    let mut sequence =
        FlowsheetSequence::new(&graph, &f.layout, &f.weights, SimTimeNs(0), initial(&f), 0)
            .unwrap();
    let mut meter = Meter(100);
    for endpoints in edges.windows(2) {
        let (start, end) = (endpoints[0], endpoints[1]);
        // Ten umol C in cycle one, twenty in cycle two, then zero.
        let amount = (end - start)
            * if start < 10 {
                1
            } else if start < 20 {
                2
            } else {
                0
            };
        let feed = BTreeMap::from([(outlet.clone(), f.stream(amount, 2 * amount))]);
        let step = sequence
            .advance(
                &graph,
                SimTimeNs(end),
                context(&f, start, &feed, &mut meter),
                &kernels,
            )
            .unwrap();
        let delivered = match end {
            20 => 10,
            30 => 20,
            _ => 0,
        };
        assert_eq!(
            step.result.products[&outlet],
            f.stream(delivered, 4 * delivered)
        );
        assert_eq!(step.result.receipt.energy.residual_j, 0);
        let stocks = &sequence.state().holdups[&id("BATCH")];
        let collecting = if end < 10 {
            end
        } else if end < 20 {
            2 * (end - 10)
        } else {
            0
        };
        let sealed = if (10..20).contains(&end) {
            10
        } else if (20..30).contains(&end) {
            20
        } else {
            0
        };
        for (stock, carbon) in stocks.iter().zip([collecting, sealed]) {
            assert_eq!(stock.inventory, f.stream(carbon, 0).inventory);
            assert_eq!(stock.stored_energy_on(f.reference).unwrap(), 3 * carbon);
        }
    }
    (sequence.state().clone(), sequence.totals().clone())
}

#[test]
fn collection_and_sealed_residence_follow_real_edges_across_arbitrary_intermediate_events() {
    let whole = run_series(&[0, 10, 20, 30]);
    let refined = run_series(&[0, 3, 9, 10, 11, 17, 20, 21, 27, 29, 30]);
    assert_eq!(whole, refined);
    assert_eq!(whole.1.energy.boundary_inlet_j, 60);
    assert_eq!(whole.1.energy.boundary_outlet_j, 120);
    assert_eq!(whole.1.energy.heat_into_plant_j, 60);
    assert_eq!(whole.1.energy.shaft_work_by_plant_j, 0);
}

#[test]
fn missing_crossed_edges_and_bad_opening_energy_refuse_without_advancing() {
    let f = Fixture::new();
    let kernel = accumulator(&f, cycle());
    let outlet = port("BATCH", 0);
    let graph = f
        .graph(
            vec![node("BATCH", &kernel)],
            vec![],
            vec![outlet.clone()],
            vec![outlet.clone()],
        )
        .unwrap();
    let kernels: BTreeMap<_, &dyn UnitKernel<Error = BatchError<()>>> = BTreeMap::from([(
        id("BATCH"),
        &kernel as &dyn UnitKernel<Error = BatchError<()>>,
    )]);
    let mut meter = Meter(100);
    let opening = initial(&f);
    let feeds = BTreeMap::from([(outlet, f.stream(7, 14))]);
    assert!(matches!(
        graph.run(context(&f, 0, &feeds, &mut meter), &opening, &kernels),
        Err(RunError::Kernel {
            source: BatchError::Cycle(CycleError::MissingInterval),
            ..
        })
    ));
    let mut sequence = FlowsheetSequence::new(
        &graph,
        &f.layout,
        &f.weights,
        SimTimeNs(0),
        opening.clone(),
        0,
    )
    .unwrap();
    let before = sequence.clone();
    let crossed = sequence.advance(
        &graph,
        SimTimeNs(17),
        context(&f, 0, &feeds, &mut meter),
        &kernels,
    );
    assert!(matches!(
        crossed,
        Err(AdvanceError::Run(RunError::Kernel {
            source: BatchError::Cycle(CycleError::CrossedEdge {
                edge: SimTimeNs(10)
            }),
            ..
        }))
    ));
    assert_eq!(sequence, before);
    let mut poisoned = opening;
    poisoned.holdups.get_mut(&id("BATCH")).unwrap()[1].inventory = f.stream(1, 0).inventory;
    let bad = graph.run_interval(
        SimTimeNs(10),
        context(&f, 0, &feeds, &mut meter),
        &poisoned,
        &kernels,
    );
    assert!(matches!(
        bad,
        Err(RunError::Kernel {
            source: BatchError::OpeningEnergy { chamber: 1 },
            ..
        })
    ));
}

#[test]
fn phase_period_and_extreme_signed_clock_values_have_unambiguous_edges_and_pins() {
    assert_eq!(
        BatchCycle::new(SimTimeNs(0), SimDurationNs(0)),
        Err(CycleError::NonpositivePeriod)
    );
    let c = BatchCycle::new(SimTimeNs(-7), SimDurationNs(10)).unwrap();
    assert_eq!(c.seals_at_end(SimTimeNs(-20), SimTimeNs(-17)), Ok(true));
    assert_eq!(c.seals_at_end(SimTimeNs(-17), SimTimeNs(-8)), Ok(false));
    assert_eq!(
        c.seals_at_end(SimTimeNs(-17), SimTimeNs(-6)),
        Err(CycleError::CrossedEdge {
            edge: SimTimeNs(-7)
        })
    );
    let extreme = BatchCycle::new(SimTimeNs(i64::MIN), SimDurationNs(i64::MAX)).unwrap();
    assert_eq!(
        extreme.seals_at_end(SimTimeNs(i64::MAX - 1), SimTimeNs(i64::MAX)),
        Ok(false)
    );
    let f = Fixture::new();
    assert_ne!(accumulator(&f, cycle()).spec(), accumulator(&f, c).spec());
    let longer = BatchCycle::new(SimTimeNs(0), SimDurationNs(20)).unwrap();
    assert_ne!(
        accumulator(&f, cycle()).spec(),
        accumulator(&f, longer).spec()
    );
}
