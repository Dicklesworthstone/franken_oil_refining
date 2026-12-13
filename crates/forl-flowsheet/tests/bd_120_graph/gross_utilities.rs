use super::*;
use forl_flowsheet::{
    AdvanceError, CapacityRate, FlowsheetSequence, RateEnvelopes, UtilityCapacity,
    UtilityCapacityRate, UtilityKind,
};

// Supplied independent service witnesses: the physical Q/W and the reported
// gross services are intentionally separate so a forged declaration is testable.
struct GrossDuty {
    spec: KernelSpec,
    heat: i64,
    work: i64,
    demand: UnitUtilityDemand,
}

impl GrossDuty {
    fn new(f: &Fixture, heat: i64, work: i64, demand: UnitUtilityDemand) -> Self {
        Self {
            spec: f.spec("gross-duty", 1, 1, 0),
            heat,
            work,
            demand,
        }
    }
}

impl UnitKernel for GrossDuty {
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
        let inlet = inputs[0].flow_enthalpy_on(reference).unwrap();
        let mut outlet = inputs[0].clone();
        outlet.enthalpy = total(
            reference,
            i64::try_from(i128::from(inlet) + i128::from(self.heat) - i128::from(self.work))
                .unwrap(),
        );
        let mut output = KernelOutput::transfer(vec![outlet]);
        output.heat_into_unit_j = self.heat;
        output.shaft_work_by_unit_j = self.work;
        Ok(output)
    }

    fn evaluate_with_utilities(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        Ok(KernelEvaluation {
            output: self.evaluate(layout, inputs, opening)?,
            utilities: self.demand,
        })
    }

    fn evaluate_interval_with_utilities(
        &self,
        _: SimTimeNs,
        _: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        self.evaluate_with_utilities(layout, inputs, opening)
    }
}

fn service(kind: UtilityKind, maximum_j: i128, units: &[&str]) -> UtilityCapacity {
    UtilityCapacity {
        passport: PassportId::parse(&format!("PP-SITE-000001-UTIL-1-{kind:?}")).unwrap(),
        kind,
        units: units.iter().map(|name| id(name)).collect(),
        maximum_j,
    }
}

fn graph(f: &Fixture, kernel: &dyn UnitKernel<Error = NetworkKernelError>) -> FlowsheetGraph {
    f.graph(
        vec![node("A", kernel)],
        vec![],
        vec![port("A", 0)],
        vec![port("A", 0)],
    )
    .unwrap()
}

fn feeds(f: &Fixture) -> BTreeMap<Port, ProcessStream> {
    BTreeMap::from([(port("A", 0), f.stream(1, 0))])
}

fn roster(
    kernel: &dyn UnitKernel<Error = NetworkKernelError>,
) -> BTreeMap<UnitId, &dyn UnitKernel<Error = NetworkKernelError>> {
    BTreeMap::from([(id("A"), kernel)])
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

#[test]
fn simultaneous_heating_and_cooling_each_bind_at_zero_net_duty() {
    let f = Fixture::new();
    let demand = UnitUtilityDemand {
        heating_j: 80,
        cooling_j: 80,
        ..Default::default()
    };
    let kernel = GrossDuty::new(&f, 0, 0, demand);
    let base = graph(&f, &kernel);
    for kind in [UtilityKind::Heating, UtilityKind::Cooling] {
        let constrained = base
            .clone()
            .with_utility_capacities(vec![service(kind, 79, &["A"])])
            .unwrap();
        let error = f
            .run(
                &constrained,
                &FlowsheetState::default(),
                &feeds(&f),
                &roster(&kernel),
                1,
                &mut Meter(10),
            )
            .unwrap_err();
        assert!(
            matches!(error, RunError::UtilityCapacity { kind: actual, used_j: 80, maximum_j: 79, .. } if actual == kind)
        );
        assert_eq!(error.refusal_code(), Some(111));
    }
    let constrained = base
        .with_utility_capacities(vec![
            service(UtilityKind::Heating, 80, &["A"]),
            service(UtilityKind::Cooling, 80, &["A"]),
        ])
        .unwrap();
    let result = f
        .run(
            &constrained,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&kernel),
            1,
            &mut Meter(10),
        )
        .unwrap();
    assert_eq!(result.receipt.energy.heat_into_plant_j, 0);
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(result.receipt.unit_utilities[&id("A")], demand);
    assert!(
        result
            .receipt
            .utilities
            .iter()
            .all(|usage| usage.used_j == 80)
    );
}

#[test]
fn shaft_import_and_export_do_not_cancel_inside_one_unit() {
    let f = Fixture::new();
    let demand = UnitUtilityDemand {
        shaft_work_input_j: 100,
        shaft_work_output_j: 110,
        ..Default::default()
    };
    let kernel = GrossDuty::new(&f, 0, 10, demand);
    let base = graph(&f, &kernel);
    for (kind, actual) in [
        (UtilityKind::ShaftWorkInput, 100),
        (UtilityKind::ShaftWorkOutput, 110),
    ] {
        let constrained = base
            .clone()
            .with_utility_capacities(vec![service(kind, actual - 1, &["A"])])
            .unwrap();
        let error = f
            .run(
                &constrained,
                &FlowsheetState::default(),
                &feeds(&f),
                &roster(&kernel),
                1,
                &mut Meter(10),
            )
            .unwrap_err();
        assert!(matches!(error, RunError::UtilityCapacity { used_j, .. } if used_j == actual));
    }
    let result = f
        .run(
            &base,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&kernel),
            1,
            &mut Meter(10),
        )
        .unwrap();
    assert_eq!(result.receipt.energy.shaft_work_by_plant_j, 10);
    assert_eq!(result.receipt.unit_utilities[&id("A")], demand);
    assert_eq!(
        result.products[&port("A", 0)]
            .flow_enthalpy_on(f.reference)
            .unwrap(),
        -10
    );
}

#[test]
fn forged_service_totals_refuse_even_without_capacity_passports() {
    let f = Fixture::new();
    let state = FlowsheetState::default();
    let before = state.clone();
    for (demand, expected) in [
        (
            UnitUtilityDemand {
                heating_j: 20,
                cooling_j: 19,
                ..Default::default()
            },
            UtilityBalanceError::Heat {
                declared_net_j: 1,
                output_net_j: 0,
            },
        ),
        (
            UnitUtilityDemand {
                shaft_work_input_j: 20,
                shaft_work_output_j: 19,
                ..Default::default()
            },
            UtilityBalanceError::ShaftWork {
                declared_net_j: -1,
                output_net_j: 0,
            },
        ),
    ] {
        let kernel = GrossDuty::new(&f, 0, 0, demand);
        let mut meter = Meter(10);
        let error = f
            .run(
                &graph(&f, &kernel),
                &state,
                &feeds(&f),
                &roster(&kernel),
                1,
                &mut meter,
            )
            .unwrap_err();
        assert_eq!(error.refusal_code(), Some(103));
        assert!(matches!(error, RunError::UtilityBalance { source, .. } if source == expected));
        assert_eq!(meter.0, 9);
        assert_eq!(state, before);
    }
}

#[test]
fn gross_services_are_receipted_when_no_passport_constrains_them() {
    let f = Fixture::new();
    let a = GrossDuty::new(
        &f,
        0,
        0,
        UnitUtilityDemand {
            heating_j: 80,
            cooling_j: 80,
            ..Default::default()
        },
    );
    let b = GrossDuty::new(
        &f,
        0,
        0,
        UnitUtilityDemand {
            heating_j: 81,
            cooling_j: 81,
            ..Default::default()
        },
    );
    // Adversarial evaluations keep both pins and physical products identical.
    // The independent receipt must still bind the different gross demands.
    let base = graph(&f, &a);
    let one = f
        .run(
            &base,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&a),
            1,
            &mut Meter(10),
        )
        .unwrap();
    let two = f
        .run(
            &base,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&b),
            1,
            &mut Meter(10),
        )
        .unwrap();
    assert_eq!(one.products, two.products);
    assert_eq!(one.receipt.energy.digest, two.receipt.energy.digest);
    assert_eq!(
        one.receipt.units[&id("A")].digest(),
        two.receipt.units[&id("A")].digest()
    );
    assert!(one.receipt.utilities.is_empty());
    assert_ne!(one.receipt.digest(), two.receipt.digest());
}

#[test]
fn unsigned_unit_demands_sum_in_i128_without_net_cancellation() {
    let f = Fixture::new();
    let demand = UnitUtilityDemand {
        heating_j: u64::MAX,
        cooling_j: u64::MAX,
        ..Default::default()
    };
    let a = GrossDuty::new(&f, 0, 0, demand);
    let b = GrossDuty::new(&f, 0, 0, demand);
    let expected = 2 * i128::from(u64::MAX);
    let graph = f
        .graph(
            vec![node("A", &a), node("B", &b)],
            vec![],
            vec![port("A", 0), port("B", 0)],
            vec![port("A", 0), port("B", 0)],
        )
        .unwrap()
        .with_utility_capacities(vec![service(UtilityKind::Heating, expected, &["B", "A"])])
        .unwrap();
    let inputs = BTreeMap::from([
        (port("A", 0), f.stream(1, 0)),
        (port("B", 0), f.stream(1, 0)),
    ]);
    let kernels: BTreeMap<_, &dyn UnitKernel<Error = NetworkKernelError>> = BTreeMap::from([
        (id("A"), &a as &dyn UnitKernel<Error = NetworkKernelError>),
        (id("B"), &b as &dyn UnitKernel<Error = NetworkKernelError>),
    ]);
    let result = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &inputs,
            &kernels,
            1,
            &mut Meter(10),
        )
        .unwrap();
    assert_eq!(result.receipt.utilities[0].used_j, expected);
    assert_eq!(result.receipt.energy.heat_into_plant_j, 0);
    let constrained = graph
        .with_utility_capacities(vec![service(
            UtilityKind::Heating,
            expected - 1,
            &["A", "B"],
        )])
        .unwrap();
    assert!(
        matches!(f.run(&constrained, &FlowsheetState::default(), &inputs, &kernels, 1, &mut Meter(10)),
        Err(RunError::UtilityCapacity { used_j, .. }) if used_j == expected)
    );
}

#[test]
fn gross_rate_capacity_refusal_preserves_the_accepted_sequence() {
    let f = Fixture::new();
    let kernel = GrossDuty::new(
        &f,
        0,
        0,
        UnitUtilityDemand {
            heating_j: 50,
            cooling_j: 50,
            ..Default::default()
        },
    );
    let service = service(UtilityKind::Heating, 0, &["A"]);
    let graph = graph(&f, &kernel)
        .with_rate_envelopes(RateEnvelopes {
            utility_capacities: vec![UtilityCapacityRate {
                passport: service.passport,
                kind: service.kind,
                units: service.units,
                maximum_energy: CapacityRate::new(5, 1, SimTimeNs(0)).unwrap(),
            }],
            ..Default::default()
        })
        .unwrap();
    let mut sequence = FlowsheetSequence::new(
        &graph,
        &f.layout,
        &f.weights,
        SimTimeNs(0),
        FlowsheetState::default(),
        0,
    )
    .unwrap();
    let inputs = feeds(&f);
    let kernels = roster(&kernel);
    let mut meter = Meter(10);
    let accepted = sequence
        .advance(
            &graph,
            SimTimeNs(10),
            context(&f, 0, &inputs, &mut meter),
            &kernels,
        )
        .unwrap();
    assert_eq!(accepted.result.receipt.utilities[0].used_j, 50);
    assert_eq!(accepted.result.receipt.utilities[0].maximum_j, 50);
    let before = sequence.clone();
    let error = sequence
        .advance(
            &graph,
            SimTimeNs(11),
            context(&f, 10, &inputs, &mut meter),
            &kernels,
        )
        .unwrap_err();
    assert!(matches!(
        error,
        AdvanceError::Run(RunError::UtilityCapacity {
            used_j: 50,
            maximum_j: 5,
            ..
        })
    ));
    assert_eq!(sequence, before);
    assert_eq!(meter.0, 8);
}

struct ClockedDuty {
    spec: KernelSpec,
}

impl UnitKernel for ClockedDuty {
    type Error = NetworkKernelError;
    fn spec(&self) -> &KernelSpec {
        &self.spec
    }
    fn evaluate(
        &self,
        _: &ComponentLayout,
        _: &[ProcessStream],
        _: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        Err(NetworkKernelError::RungMismatch)
    }
    fn evaluate_interval_with_utilities(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        _: &ComponentLayout,
        inputs: &[ProcessStream],
        _: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        let duration = end.0 - start.0;
        let reference = self.spec.card.reference();
        let mut output = KernelOutput::transfer(inputs.to_vec());
        output.outlets[0].enthalpy = total(
            reference,
            inputs[0].flow_enthalpy_on(reference).unwrap() + duration,
        );
        output.heat_into_unit_j = duration;
        Ok(KernelEvaluation {
            output,
            utilities: UnitUtilityDemand {
                heating_j: 10 * duration as u64,
                cooling_j: 9 * duration as u64,
                ..Default::default()
            },
        })
    }
}

#[test]
fn interval_evaluation_and_error_mapping_preserve_gross_services() {
    let f = Fixture::new();
    let kernel = MapError::new(
        ClockedDuty {
            spec: f.spec("clocked-gross", 1, 1, 0),
        },
        |error| format!("{error:?}"),
    );
    let graph = f
        .graph(
            vec![node("A", &kernel)],
            vec![],
            vec![port("A", 0)],
            vec![port("A", 0)],
        )
        .unwrap()
        .with_utility_capacities(vec![service(UtilityKind::Heating, 50, &["A"])])
        .unwrap();
    let kernels: BTreeMap<_, &dyn UnitKernel<Error = String>> =
        BTreeMap::from([(id("A"), &kernel as &dyn UnitKernel<Error = String>)]);
    let inputs = feeds(&f);
    let result = graph
        .run_interval(
            SimTimeNs(12),
            context(&f, 7, &inputs, &mut Meter(10)),
            &FlowsheetState::default(),
            &kernels,
        )
        .unwrap();
    assert_eq!(result.receipt.utilities[0].used_j, 50);
    assert_eq!(result.receipt.unit_utilities[&id("A")].cooling_j, 45);
    assert_eq!(result.receipt.energy.heat_into_plant_j, 5);
    let error = graph
        .run(
            context(&f, 7, &inputs, &mut Meter(10)),
            &FlowsheetState::default(),
            &kernels,
        )
        .unwrap_err();
    assert!(matches!(error, RunError::Kernel { source, .. } if source == "RungMismatch"));
}

#[test]
fn legacy_net_projection_handles_signed_extremes_and_error_adapters() {
    for heat in [i64::MIN, -1, 0, 1, i64::MAX] {
        for work in [i64::MIN, -1, 0, 1, i64::MAX] {
            let mut output = KernelOutput::transfer(vec![]);
            output.heat_into_unit_j = heat;
            output.shaft_work_by_unit_j = work;
            let demand = UnitUtilityDemand::from_output(&output);
            demand.check(&output).unwrap();
            assert!(demand.heating_j == 0 || demand.cooling_j == 0);
            assert!(demand.shaft_work_input_j == 0 || demand.shaft_work_output_j == 0);
        }
    }
    let f = Fixture::new();
    let plain = Mixer::new(f.card("net-compatibility"), 1).unwrap();
    let mapped = MapError::new(
        Mixer::new(f.card("net-compatibility"), 1).unwrap(),
        |error| error,
    );
    let graph = graph(&f, &plain);
    let one = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&plain),
            1,
            &mut Meter(10),
        )
        .unwrap();
    let two = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &feeds(&f),
            &roster(&mapped),
            1,
            &mut Meter(10),
        )
        .unwrap();
    assert_eq!(one.receipt.digest(), two.receipt.digest());
    assert_eq!(
        one.receipt.unit_utilities[&id("A")],
        UnitUtilityDemand::default()
    );
}
