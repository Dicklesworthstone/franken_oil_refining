//! Clocked units publish their own physical edges through the pinned graph.
use forl_flowsheet::network::batch_accumulator::{BatchAccumulator, BatchCycle, BatchError};
use forl_flowsheet::{FlowsheetGraph, GraphSpec, Port, RunError, UnitNode, network::*};
use std::collections::BTreeMap;

fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("boundaries/{name}-1")).unwrap()
}

fn card(name: &str) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse(&format!("card:boundary:l0:{name}@0.1.0")).unwrap(),
            digest: Digest32::of("test.boundary.card", name.as_bytes()),
        },
        EnthalpyReferenceId(Digest32::of("test.boundary.reference", b"synthetic")),
        0,
    )
    .unwrap()
}

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

struct Edge {
    spec: KernelSpec,
    at: Option<SimTimeNs>,
}

impl Edge {
    fn new(name: &str, at: Option<i64>) -> Self {
        Self {
            spec: KernelSpec {
                card: card(name),
                rung: Rung::L0,
                inlet_count: 0,
                outlet_count: 0,
                holdup_count: 0,
                sink_count: 0,
            },
            at: at.map(SimTimeNs),
        }
    }
}

impl UnitKernel for Edge {
    type Error = ();
    fn spec(&self) -> &KernelSpec {
        &self.spec
    }
    fn next_interval_boundary(&self, _: SimTimeNs) -> Option<SimTimeNs> {
        self.at
    }
    fn evaluate(
        &self,
        _: &ComponentLayout,
        _: &[ProcessStream],
        _: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        panic!("a boundary query must not evaluate physical material")
    }
}

fn graph<E>(kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>) -> FlowsheetGraph {
    let mut feeds = Vec::new();
    let mut products = Vec::new();
    let units = kernels
        .iter()
        .map(|(id, kernel)| {
            feeds.extend((0..kernel.spec().inlet_count).map(|index| Port::new(id.clone(), index)));
            products
                .extend((0..kernel.spec().outlet_count).map(|index| Port::new(id.clone(), index)));
            UnitNode {
                id: id.clone(),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            }
        })
        .collect();
    FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        closure_card: card("closure").unit_card().clone(),
        reference: card("closure").reference(),
        units,
        links: Vec::new(),
        feeds,
        products,
    })
    .unwrap()
}

#[test]
fn earliest_physical_edge_is_found_across_every_pinned_unit() {
    let late = Edge::new("late", Some(17));
    let early = Edge::new("early", Some(4));
    let steady = Edge::new("steady", None);
    let kernels: BTreeMap<_, &dyn UnitKernel<Error = ()>> = BTreeMap::from([
        (id("A"), &late as &dyn UnitKernel<Error = ()>),
        (id("B"), &early as &dyn UnitKernel<Error = ()>),
        (id("C"), &steady as &dyn UnitKernel<Error = ()>),
    ]);
    let mut meter = Meter(3);
    assert_eq!(
        graph(&kernels)
            .next_interval_boundary(SimTimeNs(0), &kernels, &mut meter)
            .unwrap(),
        Some(SimTimeNs(4))
    );
    assert_eq!(meter.0, 0);
}

#[test]
fn pin_or_roster_mismatch_refuses_before_using_any_boundary() {
    let edge = Edge::new("edge", Some(7));
    let kernels: BTreeMap<_, &dyn UnitKernel<Error = ()>> =
        BTreeMap::from([(id("A"), &edge as &dyn UnitKernel<Error = ()>)]);
    let graph = graph(&kernels);
    let mut meter = Meter(10);
    let missing: BTreeMap<UnitId, &dyn UnitKernel<Error = ()>> = BTreeMap::new();
    assert!(
        matches!(graph.next_interval_boundary(SimTimeNs(0), &missing, &mut meter),
        Err(RunError::MissingKernel(unit)) if unit == id("A"))
    );
    let replacement = Edge::new("replacement", Some(1));
    let changed: BTreeMap<_, &dyn UnitKernel<Error = ()>> =
        BTreeMap::from([(id("A"), &replacement as &dyn UnitKernel<Error = ()>)]);
    assert!(
        matches!(graph.next_interval_boundary(SimTimeNs(0), &changed, &mut meter),
        Err(RunError::KernelPinMismatch(unit)) if unit == id("A"))
    );
    let mut extra = kernels;
    extra.insert(id("B"), &edge);
    assert!(
        matches!(graph.next_interval_boundary(SimTimeNs(0), &extra, &mut meter),
        Err(RunError::UnexpectedKernel(unit)) if unit == id("B"))
    );
    assert_eq!(meter.0, 10);
}

#[test]
fn invalid_later_kernel_and_exhausted_query_never_return_a_partial_minimum() {
    let valid = Edge::new("valid", Some(8));
    for invalid in [0, -1] {
        let bad = Edge::new("bad", Some(invalid));
        let kernels: BTreeMap<_, &dyn UnitKernel<Error = ()>> = BTreeMap::from([
            (id("A"), &valid as &dyn UnitKernel<Error = ()>),
            (id("B"), &bad as &dyn UnitKernel<Error = ()>),
        ]);
        let graph = graph(&kernels);
        let mut meter = Meter(10);
        assert!(
            matches!(graph.next_interval_boundary(SimTimeNs(0), &kernels, &mut meter),
            Err(RunError::NonFutureBoundary { unit, after: SimTimeNs(0), boundary })
                if unit == id("B") && boundary == SimTimeNs(invalid))
        );
        assert_eq!(meter.0, 8);
        let error = graph
            .next_interval_boundary(SimTimeNs(0), &kernels, &mut Meter(1))
            .unwrap_err();
        assert!(matches!(&error, RunError::Stopped(Stop::Budget)));
        assert_eq!(error.refusal_code(), Some(903));
    }
}

#[test]
fn batch_phase_and_map_error_forward_the_same_physical_edges() {
    let cycle = BatchCycle::new(SimTimeNs(-7), SimDurationNs(10)).unwrap();
    let batch = BatchAccumulator::new(
        card("batch"),
        cycle,
        |_: &StreamInventory| -> Result<(TotalEnthalpy, u64), ()> {
            panic!("boundary discovery must not invoke calorics")
        },
    )
    .unwrap();
    let mapped = MapError::new(batch, |error: BatchError<()>| error);
    let kernels: BTreeMap<_, &dyn UnitKernel<Error = BatchError<()>>> = BTreeMap::from([(
        id("BATCH"),
        &mapped as &dyn UnitKernel<Error = BatchError<()>>,
    )]);
    let graph = graph(&kernels);
    let mut meter = Meter(10);
    for (after, expected) in [(-20, -17), (-17, -7), (-8, -7), (-7, 3), (0, 3), (3, 13)] {
        assert_eq!(
            graph
                .next_interval_boundary(SimTimeNs(after), &kernels, &mut meter)
                .unwrap(),
            Some(SimTimeNs(expected))
        );
    }
}

#[test]
fn batch_edge_query_handles_the_complete_signed_clock_domain() {
    let cycle = BatchCycle::new(SimTimeNs(i64::MIN), SimDurationNs(i64::MAX)).unwrap();
    assert_eq!(
        cycle.next_boundary(SimTimeNs(i64::MIN)),
        Some(SimTimeNs(-1))
    );
    assert_eq!(
        cycle.next_boundary(SimTimeNs(-1)),
        Some(SimTimeNs(i64::MAX - 1))
    );
    assert_eq!(cycle.next_boundary(SimTimeNs(i64::MAX - 1)), None);
    assert_eq!(cycle.next_boundary(SimTimeNs(i64::MAX)), None);
    let unit = BatchCycle::new(SimTimeNs(i64::MAX), SimDurationNs(1)).unwrap();
    assert_eq!(
        unit.next_boundary(SimTimeNs(i64::MIN)),
        Some(SimTimeNs(i64::MIN + 1))
    );
    assert_eq!(
        unit.next_boundary(SimTimeNs(i64::MAX - 1)),
        Some(SimTimeNs(i64::MAX))
    );
    assert_eq!(unit.next_boundary(SimTimeNs(i64::MAX)), None);
}
