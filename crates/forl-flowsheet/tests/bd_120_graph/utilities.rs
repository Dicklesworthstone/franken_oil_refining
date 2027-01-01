use super::*;
use forl_flowsheet::{
    FeedFloor, FeedFloorError, UtilityCapacity, UtilityCapacityError, UtilityKind,
};
use std::collections::BTreeSet;

// Supplied synthetic duties isolate shared service accounting from any fitted
// thermochemical model. Each unit independently closes H_in + Q - W = H_out.
pub(super) struct Duty {
    spec: KernelSpec,
    heat: i64,
    work: i64,
}

impl Duty {
    pub(super) fn new(f: &Fixture, name: &str, heat: i64, work: i64) -> Self {
        Self {
            spec: f.spec(name, 1, 1, 0),
            heat,
            work,
        }
    }
}

impl UnitKernel for Duty {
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
        let reference = self.spec.card.reference();
        let inlet_j = inputs[0].flow_enthalpy_on(reference).unwrap();
        let outlet_j = i128::from(inlet_j) + i128::from(self.heat) - i128::from(self.work);
        let mut outlet = inputs[0].clone();
        outlet.enthalpy = total(reference, i64::try_from(outlet_j).unwrap());
        let mut output = KernelOutput::transfer(vec![outlet]);
        output.heat_into_unit_j = self.heat;
        output.shaft_work_by_unit_j = self.work;
        Ok(output)
    }
}

pub(super) fn service(
    name: &str,
    kind: UtilityKind,
    units: &[&str],
    maximum_j: i128,
) -> UtilityCapacity {
    UtilityCapacity {
        passport: PassportId::parse(&format!("PP-SITE-000001-UTIL-1-{name}")).unwrap(),
        kind,
        units: units.iter().map(|unit| id(unit)).collect(),
        maximum_j,
    }
}

fn parallel(f: &Fixture, a: &Duty, b: &Duty) -> FlowsheetGraph {
    f.graph(
        vec![node("A", a), node("B", b)],
        vec![],
        vec![port("A", 0), port("B", 0)],
        vec![port("A", 0), port("B", 0)],
    )
    .unwrap()
}

fn roster<'a>(
    a: &'a Duty,
    b: &'a Duty,
) -> BTreeMap<UnitId, &'a dyn UnitKernel<Error = NetworkKernelError>> {
    BTreeMap::from([
        (id("A"), a as &dyn UnitKernel<Error = NetworkKernelError>),
        (id("B"), b as &dyn UnitKernel<Error = NetworkKernelError>),
    ])
}

fn feeds(f: &Fixture) -> BTreeMap<Port, ProcessStream> {
    BTreeMap::from([
        (port("A", 0), f.stream(1, 0)),
        (port("B", 0), f.stream(1, 0)),
    ])
}

#[test]
fn individually_balanced_heaters_can_overdraw_one_shared_utility() {
    let f = Fixture::new();
    let a = Duty::new(&f, "heat-a", 40, 0);
    let b = Duty::new(&f, "heat-b", 70, 0);
    let base = parallel(&f, &a, &b);
    let graph = base
        .clone()
        .with_utility_capacities(vec![service(
            "steam",
            UtilityKind::Heating,
            &["A", "B"],
            100,
        )])
        .unwrap();
    let state = FlowsheetState::default();
    let before = state.clone();
    let mut meter = Meter(10);
    let error = f
        .run(&graph, &state, &feeds(&f), &roster(&a, &b), 1, &mut meter)
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert!(matches!(error, RunError::UtilityCapacity {
        passport, kind: UtilityKind::Heating, used_j: 110, maximum_j: 100,
    } if passport == graph.utility_capacities()[0].passport));
    assert_eq!(meter.0, 8); // Both actual kernels and their unit audits ran.
    assert_eq!(state, before);

    let graph = base
        .with_utility_capacities(vec![service(
            "steam",
            UtilityKind::Heating,
            &["A", "B"],
            110,
        )])
        .unwrap();
    let result = f
        .run(
            &graph,
            &state,
            &feeds(&f),
            &roster(&a, &b),
            1,
            &mut Meter(10),
        )
        .unwrap();
    assert_eq!(result.receipt.utilities[0].used_j, 110);
    assert_eq!(result.receipt.utilities[0].maximum_j, 110);
    assert_eq!(result.receipt.energy.heat_into_plant_j, 110);
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(
        result.products[&port("A", 0)]
            .flow_enthalpy_on(f.reference)
            .unwrap(),
        40,
    );
    assert_eq!(
        result.products[&port("B", 0)]
            .flow_enthalpy_on(f.reference)
            .unwrap(),
        70,
    );
}

#[test]
fn cooling_cannot_satisfy_a_heating_capacity_or_cancel_its_demand() {
    let f = Fixture::new();
    let a = Duty::new(&f, "heater", 120, 0);
    let b = Duty::new(&f, "cooler", -100, 0);
    let base = parallel(&f, &a, &b);
    for (name, kind, capacity, demand) in [
        ("steam", UtilityKind::Heating, 119, 120),
        ("cooling-water", UtilityKind::Cooling, 99, 100),
    ] {
        let graph = base
            .clone()
            .with_utility_capacities(vec![service(name, kind, &["A", "B"], capacity)])
            .unwrap();
        let error = f
            .run(
                &graph,
                &FlowsheetState::default(),
                &feeds(&f),
                &roster(&a, &b),
                1,
                &mut Meter(10),
            )
            .unwrap_err();
        assert!(matches!(error, RunError::UtilityCapacity { used_j, .. } if used_j == demand));
    }
    let graph = base
        .with_utility_capacities(vec![
            service("steam", UtilityKind::Heating, &["A", "B"], 120),
            service("cooling-water", UtilityKind::Cooling, &["A", "B"], 100),
        ])
        .unwrap();
    let result = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&a, &b),
            1,
            &mut Meter(10),
        )
        .unwrap();
    assert_eq!(result.receipt.energy.heat_into_plant_j, 20);
    assert_eq!(
        result
            .receipt
            .utilities
            .iter()
            .map(|u| u.used_j)
            .collect::<Vec<_>>(),
        [100, 120],
    );
}

#[test]
fn shaft_import_export_are_separate_and_minimum_signed_value_is_safe() {
    let f = Fixture::new();
    let a = Duty::new(&f, "compressor", 0, i64::MIN);
    let b = Duty::new(&f, "turbine", 0, i64::MAX);
    let imported = i128::from(i64::MAX) + 1;
    let graph = parallel(&f, &a, &b)
        .with_utility_capacities(vec![
            service("drive", UtilityKind::ShaftWorkInput, &["A", "B"], imported),
            service(
                "generation",
                UtilityKind::ShaftWorkOutput,
                &["A", "B"],
                i128::from(i64::MAX),
            ),
        ])
        .unwrap();
    let feeds = BTreeMap::from([
        (port("A", 0), f.stream(1, -1)),
        (port("B", 0), f.stream(1, i64::MAX)),
    ]);
    let result = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &feeds,
            &roster(&a, &b),
            1,
            &mut Meter(10),
        )
        .unwrap();
    assert_eq!(result.receipt.utilities[0].used_j, imported);
    assert_eq!(result.receipt.utilities[1].used_j, i128::from(i64::MAX));
    assert_eq!(result.receipt.energy.shaft_work_by_plant_j, -1);
    assert_eq!(result.receipt.energy.residual_j, 0);
    let limited = graph
        .with_utility_capacities(vec![service(
            "drive",
            UtilityKind::ShaftWorkInput,
            &["A", "B"],
            imported - 1,
        )])
        .unwrap();
    let error = f
        .run(
            &limited,
            &FlowsheetState::default(),
            &feeds,
            &roster(&a, &b),
            1,
            &mut Meter(10),
        )
        .unwrap_err();
    assert!(matches!(error, RunError::UtilityCapacity { used_j, .. } if used_j == imported));
}

#[test]
fn shared_demands_widen_to_i128_before_summing() {
    let f = Fixture::new();
    let a = Duty::new(&f, "large-a", i64::MAX, 0);
    let b = Duty::new(&f, "large-b", i64::MAX, 0);
    let expected = 2 * i128::from(i64::MAX);
    let graph = parallel(&f, &a, &b)
        .with_utility_capacities(vec![service(
            "steam",
            UtilityKind::Heating,
            &["A", "B"],
            expected,
        )])
        .unwrap();
    let result = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&a, &b),
            1,
            &mut Meter(10),
        )
        .unwrap();
    assert_eq!(result.receipt.utilities[0].used_j, expected);
    assert_eq!(result.receipt.energy.boundary_outlet_j, expected);
    assert_eq!(result.receipt.energy.residual_j, 0);
}

#[test]
fn zero_availability_is_an_outage_and_membership_is_explicit() {
    let f = Fixture::new();
    let a = Duty::new(&f, "cold-a", 0, 0);
    let b = Duty::new(&f, "hot-b", 1, 0);
    let base = parallel(&f, &a, &b);
    let graph = base
        .clone()
        .with_utility_capacities(vec![service("a-supply", UtilityKind::Heating, &["A"], 0)])
        .unwrap();
    let result = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&a, &b),
            1,
            &mut Meter(10),
        )
        .unwrap();
    assert_eq!(result.receipt.utilities[0].used_j, 0);
    assert_eq!(result.receipt.energy.heat_into_plant_j, 1);
    let unavailable = base
        .with_utility_capacities(vec![service("b-supply", UtilityKind::Heating, &["B"], 0)])
        .unwrap();
    let error = f
        .run(
            &unavailable,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&a, &b),
            1,
            &mut Meter(10),
        )
        .unwrap_err();
    assert!(matches!(
        error,
        RunError::UtilityCapacity {
            used_j: 1,
            maximum_j: 0,
            ..
        }
    ));
}

#[test]
fn numerical_recycle_warmup_is_not_a_physical_utility_overload() {
    let f = Fixture::new();
    let reference = f.reference;
    let heater = FnKernel::new(
        f.spec("recycle-heater", 2, 1, 0),
        move |layout: &ComponentLayout,
              inputs: &[ProcessStream],
              _: &[ProcessHoldup]|
              -> Result<_, NetworkKernelError> {
            let inventory = StreamInventory::mix(
                layout,
                &[inputs[0].inventory.clone(), inputs[1].inventory.clone()],
            )
            .map_err(NetworkKernelError::Inventory)?;
            // Synthetic fixed outlet state for the exactly 20-umol C stream.
            let inlet_j = inputs
                .iter()
                .map(|s| s.flow_enthalpy_on(reference).unwrap())
                .sum::<i64>();
            let mut output = KernelOutput::transfer(vec![ProcessStream {
                inventory,
                enthalpy: total(reference, 100),
            }]);
            output.heat_into_unit_j = 100 - inlet_j;
            Ok(output)
        },
    )
    .unwrap();
    let splitter = ExactSplitter::new(f.card("half"), vec![1, 1]).unwrap();
    let graph = f
        .graph(
            vec![node("HEAT", &heater), node("SPLIT", &splitter)],
            vec![
                Link {
                    outlet: port("HEAT", 0),
                    inlet: port("SPLIT", 0),
                    tear: false,
                },
                Link {
                    outlet: port("SPLIT", 1),
                    inlet: port("HEAT", 1),
                    tear: true,
                },
            ],
            vec![port("HEAT", 0)],
            vec![port("SPLIT", 0)],
        )
        .unwrap()
        .with_utility_capacities(vec![service("steam", UtilityKind::Heating, &["HEAT"], 50)])
        .unwrap();
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = NetworkKernelError>> = BTreeMap::from([
        (
            id("HEAT"),
            &heater as &dyn UnitKernel<Error = NetworkKernelError>,
        ),
        (
            id("SPLIT"),
            &splitter as &dyn UnitKernel<Error = NetworkKernelError>,
        ),
    ]);
    let state = FlowsheetState {
        tears: BTreeMap::from([(port("SPLIT", 1), f.stream(10, 0))]),
        ..Default::default()
    };
    let before = state.clone();
    let feeds = BTreeMap::from([(port("HEAT", 0), f.stream(10, 0))]);
    // The first numerical pass needs 100 J; its actual returned tear carries
    // 50 J. The next pass's physical fixed point needs exactly 50 J.
    let result = f
        .run(&graph, &state, &feeds, &kernels, 2, &mut Meter(10))
        .unwrap();
    assert_eq!(result.receipt.passes, 2);
    assert_eq!(result.receipt.utilities[0].used_j, 50);
    assert_eq!(result.products[&port("SPLIT", 0)], f.stream(10, 50));
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(state, before);
    let too_small = graph
        .with_utility_capacities(vec![service("steam", UtilityKind::Heating, &["HEAT"], 49)])
        .unwrap();
    let error = f
        .run(&too_small, &state, &feeds, &kernels, 2, &mut Meter(10))
        .unwrap_err();
    assert!(matches!(
        error,
        RunError::UtilityCapacity {
            used_j: 50,
            maximum_j: 49,
            ..
        }
    ));
    assert_eq!(state, before);
}

#[test]
fn malformed_capacity_rosters_refuse_configuration() {
    let f = Fixture::new();
    let a = Duty::new(&f, "a", 0, 0);
    let b = Duty::new(&f, "b", 0, 0);
    let graph = parallel(&f, &a, &b);
    assert!(matches!(
        graph
            .clone()
            .with_utility_capacities(vec![service("bad", UtilityKind::Heating, &[], 0)]),
        Err(UtilityCapacityError::EmptyUnits(_)),
    ));
    assert!(matches!(
        graph.clone().with_utility_capacities(vec![service(
            "bad",
            UtilityKind::Heating,
            &["A"],
            -1
        )]),
        Err(UtilityCapacityError::NegativeCapacity(_)),
    ));
    assert!(matches!(
        graph.clone().with_utility_capacities(vec![service("bad", UtilityKind::Heating, &["A", "A"], 0)]),
        Err(UtilityCapacityError::DuplicateUnit { unit, .. }) if unit == id("A"),
    ));
    assert!(matches!(
        graph.clone().with_utility_capacities(vec![service("bad", UtilityKind::Heating, &["MISSING"], 0)]),
        Err(UtilityCapacityError::UnknownUnit { unit, .. }) if unit == id("MISSING"),
    ));
    let rule = service("same", UtilityKind::Heating, &["A"], 0);
    assert!(matches!(
        graph
            .clone()
            .with_utility_capacities(vec![rule.clone(), rule.clone()]),
        Err(UtilityCapacityError::DuplicatePassport(_)),
    ));
    let floor = FeedFloor {
        unit: id("A"),
        passport: rule.passport.clone(),
        inlets: vec![0],
        minimum_mass_fg: 1,
    };
    assert!(matches!(
        graph
            .clone()
            .with_feed_floors(vec![floor.clone()])
            .unwrap()
            .with_utility_capacities(vec![rule.clone()]),
        Err(UtilityCapacityError::DuplicatePassport(_)),
    ));
    assert!(matches!(
        graph
            .with_utility_capacities(vec![rule])
            .unwrap()
            .with_feed_floors(vec![floor]),
        Err(FeedFloorError::DuplicatePassport(_)),
    ));
}

#[test]
fn shared_capacity_identity_is_canonical_and_composes_with_feed_floors() {
    let f = Fixture::new();
    let a = Duty::new(&f, "a", 0, 0);
    let b = Duty::new(&f, "b", 0, 0);
    let base = parallel(&f, &a, &b);
    let heating = service("steam", UtilityKind::Heating, &["B", "A"], 100);
    let cooling = service("cooling", UtilityKind::Cooling, &["A", "B"], 100);
    let floor = FeedFloor {
        unit: id("A"),
        passport: PassportId::parse("PP-SITE-000001-CDU-1-charge").unwrap(),
        inlets: vec![0],
        minimum_mass_fg: 1,
    };
    let first = base
        .clone()
        .with_feed_floors(vec![floor.clone()])
        .unwrap()
        .with_utility_capacities(vec![heating.clone(), cooling.clone()])
        .unwrap();
    let mut reversed_heating = heating.clone();
    reversed_heating.units.reverse();
    let second = base
        .clone()
        .with_utility_capacities(vec![cooling.clone(), reversed_heating])
        .unwrap()
        .with_feed_floors(vec![floor.clone()])
        .unwrap();
    assert_eq!(first.digest(), second.digest());
    assert_eq!(first.utility_capacities(), second.utility_capacities());
    assert_eq!(first.kernel_digest(), base.kernel_digest());
    let repeated = first
        .clone()
        .with_utility_capacities(first.utility_capacities().to_vec())
        .unwrap();
    assert_eq!(first.digest(), repeated.digest());
    let only_floor = base.clone().with_feed_floors(vec![floor]).unwrap();
    assert_eq!(
        first
            .clone()
            .with_utility_capacities(vec![])
            .unwrap()
            .digest(),
        only_floor.digest(),
    );
    let only_utilities = base
        .clone()
        .with_utility_capacities(vec![heating, cooling])
        .unwrap();
    assert_eq!(
        first.with_feed_floors(vec![]).unwrap().digest(),
        only_utilities.digest()
    );
    assert_eq!(
        only_utilities
            .with_utility_capacities(vec![])
            .unwrap()
            .digest(),
        base.digest()
    );
}

#[test]
fn every_capacity_parameter_is_bound_into_complete_receipts() {
    let f = Fixture::new();
    let a = Duty::new(&f, "a", 0, 0);
    let b = Duty::new(&f, "b", 0, 0);
    let base = parallel(&f, &a, &b);
    let run = |rule| {
        let graph = base.clone().with_utility_capacities(vec![rule]).unwrap();
        f.run(
            &graph,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&a, &b),
            1,
            &mut Meter(10),
        )
        .unwrap()
    };
    let rule = service("service", UtilityKind::Heating, &["A"], 100);
    let baseline = run(rule.clone());
    assert_eq!(baseline.receipt.digest(), run(rule).receipt.digest());
    for changed in [
        service("service", UtilityKind::Heating, &["A"], 101),
        service("service", UtilityKind::Cooling, &["A"], 100),
        service("service", UtilityKind::Heating, &["B"], 100),
        service("service", UtilityKind::Heating, &["A", "B"], 100),
        service("renamed", UtilityKind::Heating, &["A"], 100),
    ] {
        let other = run(changed);
        assert_eq!(baseline.products, other.products);
        assert_eq!(baseline.receipt.kernels, other.receipt.kernels);
        assert_ne!(baseline.receipt.graph, other.receipt.graph);
        assert_ne!(baseline.receipt.digest(), other.receipt.digest());
    }
}

#[test]
fn validated_boundary_projection_excludes_internal_recycles() {
    let c = Recycle::new();
    assert_eq!(c.graph.feed_ports(), &BTreeSet::from([port("MIX", 0)]));
    assert_eq!(c.graph.product_ports(), &BTreeSet::from([port("SPLIT", 0)]));
    assert_eq!(c.graph.links().len(), 2);
    assert!(
        c.graph
            .links()
            .iter()
            .any(|link| link.tear && link.outlet == port("SPLIT", 1))
    );
    for link in c.graph.links() {
        assert!(!c.graph.product_ports().contains(&link.outlet));
        assert!(!c.graph.feed_ports().contains(&link.inlet));
    }
}
