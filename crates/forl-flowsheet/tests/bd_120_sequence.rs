use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::*;
use forl_flowsheet::{
    AdvanceError, FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, KernelTransition,
    KernelTransitionError, Link, Port, SequenceContextKind, SequenceError, SequenceStep,
    StepContext, UnitNode, UtilityCapacity, UtilityKind,
};
use std::collections::BTreeMap;

fn id() -> UnitId {
    UnitId::parse("sequence/UNIT-1").unwrap()
}
fn port(index: usize) -> Port {
    Port::new(id(), index)
}

fn total(reference: EnthalpyReferenceId, joules: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference, joules),
        SensibleEnthalpy::on_reference(reference, 0),
        ResidualEnthalpy::on_reference(reference, 0),
        reference,
    )
    .unwrap()
}

#[derive(Clone, Copy, Debug)]
enum Mode {
    Transfer,
    Delay,
    Sink,
    Biased,
    Fail,
    Heater,
    Recycle,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::Transfer => "transfer",
            Self::Delay => "delay",
            Self::Sink => "sink",
            Self::Biased => "biased",
            Self::Fail => "fail",
            Self::Heater => "heater",
            Self::Recycle => "recycle",
        }
    }
}

#[allow(dead_code, reason = "a failing test prints the field")]
#[derive(Debug)]
enum TestError {
    Failure,
    Network(NetworkKernelError),
}

struct Kernel {
    spec: KernelSpec,
    mode: Mode,
}

impl UnitKernel for Kernel {
    type Error = TestError;
    fn spec(&self) -> &KernelSpec {
        &self.spec
    }
    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        let reference = self.spec.card.reference();
        match self.mode {
            Mode::Fail => Err(TestError::Failure),
            Mode::Transfer => Ok(KernelOutput::transfer(inputs.to_vec())),
            Mode::Delay => {
                // A supplied discrete one-interval hold model with PV=0.
                // Existing stored material is released, and new inflow is held.
                let mut output = KernelOutput::transfer(vec![ProcessStream {
                    inventory: opening[0].inventory.clone(),
                    enthalpy: total(reference, opening[0].stored_energy_on(reference).unwrap()),
                }]);
                output.closing_holdup.push(ProcessHoldup {
                    inventory: inputs[0].inventory.clone(),
                    energy: StoredInternalEnergy::from_total_enthalpy(inputs[0].enthalpy, 0)
                        .unwrap(),
                });
                Ok(output)
            }
            Mode::Sink => {
                let mut output = KernelOutput::transfer(vec![ProcessStream {
                    inventory: StreamInventory::new(layout, [], []).unwrap(),
                    enthalpy: total(reference, 0),
                }]);
                output.sinks.push(inputs[0].clone());
                Ok(output)
            }
            Mode::Biased | Mode::Heater => {
                let input_j = inputs[0].flow_enthalpy_on(reference).unwrap();
                let delta = if matches!(self.mode, Mode::Heater) {
                    10
                } else if input_j >= 0 {
                    1
                } else {
                    -1
                };
                let mut outlet = inputs[0].clone();
                outlet.enthalpy = total(reference, input_j + delta);
                let mut output = KernelOutput::transfer(vec![outlet]);
                if matches!(self.mode, Mode::Heater) {
                    output.heat_into_unit_j = delta;
                }
                Ok(output)
            }
            Mode::Recycle => {
                let mixer = Mixer::new(self.spec.card.clone(), 2).unwrap();
                let mixed = mixer
                    .evaluate(layout, inputs, &[])
                    .map_err(TestError::Network)?;
                let splitter = ExactSplitter::new(self.spec.card.clone(), vec![1, 1]).unwrap();
                splitter
                    .evaluate(layout, &mixed.outlets, &[])
                    .map_err(TestError::Network)
            }
        }
    }
}

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, amount: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(amount.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    reference: EnthalpyReferenceId,
}

impl Fixture {
    fn new() -> Self {
        Self::with_weight(1_000_000)
    }
    fn with_weight(weight: i64) -> Self {
        let layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("sequence-test", b"layout"),
            },
            vec![(
                ComponentIx(0),
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("H2").unwrap(),
                    atoms: vec![(1, 2)].into(),
                    standard_state: ReferenceKind::parse("gas").unwrap(),
                },
            )],
        )
        .unwrap();
        let weights =
            AtomicWeights::new(Digest32::of("sequence-test", b"weights"), &[(1, weight)]).unwrap();
        Self {
            layout,
            weights,
            reference: EnthalpyReferenceId(Digest32::of("sequence-test", b"reference")),
        }
    }
    fn card(&self, name: &str, tolerance: i64) -> EnergyCard {
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(&format!("card:sequence:l0:{name}@0.1.0")).unwrap(),
                digest: Digest32::of("sequence-test.card", name.as_bytes()),
            },
            self.reference,
            tolerance,
        )
        .unwrap()
    }
    fn stream(&self, amount: i64, joules: i64) -> ProcessStream {
        ProcessStream {
            inventory: StreamInventory::new(
                &self.layout,
                [(
                    ComponentIx(0),
                    MaterialAmount::Species {
                        umol: amount,
                        carry_nmol: 0,
                    },
                )],
                [],
            )
            .unwrap(),
            enthalpy: total(self.reference, joules),
        }
    }
    fn kernel(&self, mode: Mode) -> Kernel {
        Kernel {
            spec: KernelSpec {
                card: self.card(
                    mode.name(),
                    if matches!(mode, Mode::Biased) { 1 } else { 0 },
                ),
                rung: Rung::L0,
                inlet_count: if matches!(mode, Mode::Recycle) { 2 } else { 1 },
                outlet_count: if matches!(mode, Mode::Recycle) { 2 } else { 1 },
                holdup_count: if matches!(mode, Mode::Delay) { 1 } else { 0 },
                sink_count: if matches!(mode, Mode::Sink) { 1 } else { 0 },
            },
            mode,
        }
    }
    fn graph(&self, kernel: &Kernel) -> FlowsheetGraph {
        FlowsheetGraph::new(GraphSpec {
            site: UnitId::parse("sequence/SITE-1").unwrap(),
            reference: self.reference,
            closure_card: self.card("closure", 0).unit_card().clone(),
            units: vec![UnitNode {
                id: id(),
                spec: kernel.spec.clone(),
                max_feed_mass_fg: None,
            }],
            links: if matches!(kernel.mode, Mode::Recycle) {
                vec![Link {
                    outlet: port(1),
                    inlet: port(1),
                    tear: true,
                }]
            } else {
                vec![]
            },
            feeds: vec![port(0)],
            products: vec![port(0)],
        })
        .unwrap()
    }
    fn sequence(
        &self,
        graph: &FlowsheetGraph,
        state: FlowsheetState,
        budget: i128,
    ) -> FlowsheetSequence {
        FlowsheetSequence::new(
            graph,
            &self.layout,
            &self.weights,
            SimTimeNs(0),
            state,
            budget,
        )
        .unwrap()
    }
    #[allow(clippy::too_many_arguments)]
    fn advance(
        &self,
        sequence: &mut FlowsheetSequence,
        graph: &FlowsheetGraph,
        kernel: &Kernel,
        start: i64,
        end: i64,
        amount: i64,
        joules: i64,
        meter: &mut Meter,
    ) -> Result<SequenceStep, AdvanceError<TestError>> {
        let feeds = BTreeMap::from([(port(0), self.stream(amount, joules))]);
        let kernels = BTreeMap::from([(id(), kernel as &dyn UnitKernel<Error = TestError>)]);
        sequence.advance(
            graph,
            SimTimeNs(end),
            StepContext {
                step: SimTimeNs(start),
                layout: &self.layout,
                weights: &self.weights,
                feeds: &feeds,
                max_passes: 100,
                meter,
                energy_budget: PlantEnergyBudget {
                    max_abs_residual_j: 1,
                    max_cumulative_abs_residual_j: 1,
                },
            },
            &kernels,
        )
    }
}

#[test]
fn physical_holdups_telescope_across_unequal_intervals() {
    let f = Fixture::new();
    let kernel = f.kernel(Mode::Delay);
    let graph = f.graph(&kernel);
    let seed = f.stream(2, 20);
    let initial = FlowsheetState {
        holdups: BTreeMap::from([(
            id(),
            vec![ProcessHoldup {
                inventory: seed.inventory,
                energy: StoredInternalEnergy::from_total_enthalpy(seed.enthalpy, 0).unwrap(),
            }],
        )]),
        tears: BTreeMap::new(),
    };
    let mut sequence = f.sequence(&graph, initial, 0);
    let first = f
        .advance(&mut sequence, &graph, &kernel, 0, 3, 5, 50, &mut Meter(1))
        .unwrap();
    let second = f
        .advance(
            &mut sequence,
            &graph,
            &kernel,
            3,
            20,
            11,
            110,
            &mut Meter(1),
        )
        .unwrap();
    assert_eq!(
        (sequence.start(), sequence.end(), sequence.steps()),
        (SimTimeNs(0), SimTimeNs(20), 2)
    );
    assert_eq!(
        first.result.products[&port(0)].inventory.rows()[&ComponentIx(0)],
        MaterialAmount::Species {
            umol: 2,
            carry_nmol: 0
        }
    );
    assert_eq!(
        second.result.products[&port(0)].inventory.rows()[&ComponentIx(0)],
        MaterialAmount::Species {
            umol: 5,
            carry_nmol: 0
        }
    );
    let t = sequence.totals();
    assert_eq!(
        (
            t.material.inflows.atoms_nmol[1],
            t.material.outflows.atoms_nmol[1]
        ),
        (32_000, 14_000)
    );
    assert_eq!(
        (
            t.material.opening_holdup.atoms_nmol[1],
            t.material.closing_holdup.atoms_nmol[1]
        ),
        (4000, 22_000)
    );
    assert_eq!(
        (t.energy.boundary_inlet_j, t.energy.boundary_outlet_j),
        (160, 70)
    );
    assert_eq!(
        (t.energy.opening_holdup_j, t.energy.closing_holdup_j),
        (20, 110)
    );
    assert_eq!(t.energy.residual_j, 0);
    assert_eq!(sequence.state(), &second.result.state);
    assert_eq!(sequence.digest(), second.history_digest);
}

#[test]
fn gaps_overlaps_duplicate_steps_and_invalid_bounds_do_not_charge_or_publish() {
    let f = Fixture::new();
    let k = f.kernel(Mode::Transfer);
    let g = f.graph(&k);
    let mut s = f.sequence(&g, FlowsheetState::default(), 0);
    f.advance(&mut s, &g, &k, 0, 5, 1, 0, &mut Meter(1))
        .unwrap();
    let checkpoint = s.clone();
    for (start, end) in [(0, 5), (4, 10), (6, 10), (5, 5), (5, 4)] {
        let mut meter = Meter(7);
        let error = f
            .advance(&mut s, &g, &k, start, end, 1, 0, &mut meter)
            .unwrap_err();
        assert!(matches!(
            error,
            AdvanceError::Sequence(
                SequenceError::DiscontinuousInterval { .. } | SequenceError::InvalidInterval { .. }
            )
        ));
        assert_eq!(s, checkpoint);
        assert_eq!(meter.0, 7);
    }
}

#[test]
fn kernel_budget_and_utility_failures_preserve_the_entire_checkpoint() {
    let f = Fixture::new();
    for mode in [Mode::Fail, Mode::Transfer, Mode::Heater] {
        let k = f.kernel(mode);
        let mut g = f.graph(&k);
        if matches!(mode, Mode::Heater) {
            g = g
                .with_utility_capacities(vec![UtilityCapacity {
                    passport: PassportId::parse("PP-SITE-000001-UTIL-1-heating").unwrap(),
                    kind: UtilityKind::Heating,
                    units: vec![id()],
                    maximum_j: 9,
                }])
                .unwrap();
        }
        let mut s = f.sequence(&g, FlowsheetState::default(), 0);
        let before = s.clone();
        let mut meter = Meter(if matches!(mode, Mode::Transfer) { 0 } else { 1 });
        let error = f
            .advance(&mut s, &g, &k, 0, 10, 1, 0, &mut meter)
            .unwrap_err();
        assert!(matches!(error, AdvanceError::Run(_)));
        assert_eq!(s, before);
        assert_eq!(meter.0, 0);
    }
}

#[test]
fn absolute_energy_error_cannot_cancel_or_reset_at_a_new_interval() {
    let f = Fixture::new();
    let k = f.kernel(Mode::Biased);
    let g = f.graph(&k);
    let mut s = f.sequence(&g, FlowsheetState::default(), 1);
    f.advance(&mut s, &g, &k, 0, 10, 1, 100, &mut Meter(1))
        .unwrap();
    let before = s.clone();
    assert_eq!(s.totals().energy.residual_j, -1);
    let error = f
        .advance(&mut s, &g, &k, 10, 20, 1, -100, &mut Meter(1))
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(103));
    assert!(matches!(
        error,
        AdvanceError::Sequence(SequenceError::CumulativeEnergy {
            used_j: 2,
            maximum_j: 1
        })
    ));
    assert_eq!(s, before);
    let mut exact_limit = f.sequence(&g, FlowsheetState::default(), 2);
    f.advance(&mut exact_limit, &g, &k, 0, 10, 1, 100, &mut Meter(1))
        .unwrap();
    f.advance(&mut exact_limit, &g, &k, 10, 20, 1, -100, &mut Meter(1))
        .unwrap();
    assert_eq!(exact_limit.totals().energy.residual_j, 0);
    assert_eq!(exact_limit.totals().energy.cumulative_abs_residual_j, 2);
}

#[test]
fn recycle_trials_are_not_extra_physical_intervals_or_inventory() {
    let f = Fixture::new();
    let k = f.kernel(Mode::Recycle);
    let g = f.graph(&k);
    let initial = FlowsheetState {
        tears: BTreeMap::from([(port(1), f.stream(2, 20))]),
        ..FlowsheetState::default()
    };
    let mut s = f.sequence(&g, initial, 0);
    let mut meter = Meter(100);
    let step = f.advance(&mut s, &g, &k, 0, 10, 4, 40, &mut meter).unwrap();
    assert!(step.result.receipt.passes > 1);
    assert_eq!(100 - meter.0, u64::from(step.result.receipt.passes));
    assert_eq!(s.steps(), 1);
    assert_eq!(s.totals().material.inflows.atoms_nmol[1], 8000);
    assert_eq!(s.totals().material.outflows.atoms_nmol[1], 8000);
    assert_eq!(
        s.totals().material.opening_holdup,
        ElementInventory::default()
    );
    assert_eq!(
        s.totals().material.closing_holdup,
        ElementInventory::default()
    );
    assert_eq!(s.totals().energy.boundary_inlet_j, 40);
    assert_eq!(s.totals().energy.boundary_outlet_j, 40);
}

#[test]
fn declared_material_and_energy_sinks_remain_in_the_external_history() {
    let f = Fixture::new();
    let k = f.kernel(Mode::Sink);
    let g = f.graph(&k);
    let mut s = f.sequence(&g, FlowsheetState::default(), 0);
    f.advance(&mut s, &g, &k, 0, 10, 7, -30, &mut Meter(1))
        .unwrap();
    f.advance(&mut s, &g, &k, 10, 11, 2, 50, &mut Meter(1))
        .unwrap();
    assert_eq!(s.totals().material.sinks.atoms_nmol[1], 18_000);
    assert_eq!(s.totals().material.outflows, ElementInventory::default());
    assert_eq!(s.totals().energy.boundary_sink_j, 20);
    assert_eq!(s.totals().energy.residual_j, 0);
}

#[test]
fn wide_cumulatives_are_checked_and_an_overflowing_interval_is_atomic() {
    let f = Fixture::with_weight(i64::MAX);
    let k = f.kernel(Mode::Transfer);
    let g = f.graph(&k);
    let mut s = f.sequence(&g, FlowsheetState::default(), 0);
    let amount = i64::MAX / 2000;
    f.advance(&mut s, &g, &k, 0, 10, amount, i64::MAX, &mut Meter(1))
        .unwrap();
    f.advance(&mut s, &g, &k, 10, 20, amount, i64::MAX, &mut Meter(1))
        .unwrap();
    assert!(s.totals().material.inflows.atoms_nmol[1] > i128::from(i64::MAX));
    assert_eq!(s.totals().energy.boundary_inlet_j, 2 * i128::from(i64::MAX));
    let before = s.clone();
    let error = f
        .advance(&mut s, &g, &k, 20, 30, amount, i64::MAX, &mut Meter(1))
        .unwrap_err();
    assert!(matches!(
        error,
        AdvanceError::Sequence(SequenceError::ArithmeticOverflow)
    ));
    assert_eq!(s, before);
}

#[test]
fn history_binds_boundaries_inputs_checkpoints_and_lifetime_budget() {
    let f = Fixture::new();
    let k = f.kernel(Mode::Transfer);
    let g = f.graph(&k);
    let run = |end, amount, budget| {
        let mut s = f.sequence(&g, FlowsheetState::default(), budget);
        f.advance(&mut s, &g, &k, 0, end, amount, 10, &mut Meter(1))
            .unwrap();
        s
    };
    let a = run(10, 1, 0);
    assert_eq!(a, run(10, 1, 0));
    assert_ne!(a.digest(), run(11, 1, 0).digest());
    assert_ne!(a.digest(), run(10, 2, 0).digest());
    assert_ne!(a.digest(), run(10, 1, 1).digest());
    let mut resumed = a.clone();
    f.advance(&mut resumed, &g, &k, 10, 20, 3, 30, &mut Meter(1))
        .unwrap();
    let mut same = run(10, 1, 0);
    f.advance(&mut same, &g, &k, 10, 20, 3, 30, &mut Meter(1))
        .unwrap();
    assert_eq!(resumed, same);
}

#[test]
fn changing_the_graph_kernel_layout_or_weights_refuses_before_work() {
    let f = Fixture::new();
    let k = f.kernel(Mode::Transfer);
    let g = f.graph(&k);
    for kind in [
        SequenceContextKind::Graph,
        SequenceContextKind::Kernels,
        SequenceContextKind::Layout,
        SequenceContextKind::AtomicWeights,
    ] {
        let mut s = f.sequence(&g, FlowsheetState::default(), 0);
        let before = s.clone();
        let mut changed = g.clone();
        let changed_layout = ComponentLayout::new(
            DependencyRef {
                kind: ReferenceKind::parse("synthetic").unwrap(),
                digest: Digest32::of("sequence-test", b"changed-layout"),
            },
            f.layout.slots().to_vec(),
        )
        .unwrap();
        let changed_weights = AtomicWeights::new(
            Digest32::of("sequence-test", b"changed-weights"),
            &[(1, 1_000_000)],
        )
        .unwrap();
        if kind == SequenceContextKind::Graph {
            changed = changed
                .with_utility_capacities(vec![UtilityCapacity {
                    passport: PassportId::parse("PP-SITE-000001-UTIL-1-added").unwrap(),
                    kind: UtilityKind::Heating,
                    units: vec![id()],
                    maximum_j: 10,
                }])
                .unwrap();
        }
        if kind == SequenceContextKind::Kernels {
            changed
                .replace_kernel(&id(), f.kernel(Mode::Heater).spec)
                .unwrap();
        }
        let mut meter = Meter(1);
        let feeds = BTreeMap::from([(port(0), f.stream(1, 0))]);
        let kernels = BTreeMap::from([(id(), &k as &dyn UnitKernel<Error = TestError>)]);
        let error = s
            .advance(
                &changed,
                SimTimeNs(10),
                StepContext {
                    step: SimTimeNs(0),
                    layout: if kind == SequenceContextKind::Layout {
                        &changed_layout
                    } else {
                        &f.layout
                    },
                    weights: if kind == SequenceContextKind::AtomicWeights {
                        &changed_weights
                    } else {
                        &f.weights
                    },
                    feeds: &feeds,
                    max_passes: 1,
                    meter: &mut meter,
                    energy_budget: PlantEnergyBudget {
                        max_abs_residual_j: 0,
                        max_cumulative_abs_residual_j: 0,
                    },
                },
                &kernels,
            )
            .unwrap_err();
        assert!(
            matches!(error, AdvanceError::Sequence(SequenceError::ContextMismatch(actual)) if actual == kind)
        );
        assert_eq!(s, before);
        assert_eq!(meter.0, 1);
    }
}

#[test]
fn initial_checkpoint_validation_rejects_missing_holdups_tears_and_phantom_energy() {
    let f = Fixture::new();
    let delay = f.kernel(Mode::Delay);
    let delayed = f.graph(&delay);
    assert!(matches!(
        FlowsheetSequence::new(
            &delayed,
            &f.layout,
            &f.weights,
            SimTimeNs(0),
            FlowsheetState::default(),
            0
        ),
        Err(SequenceError::HoldupCount { .. })
    ));
    let recycle = f.kernel(Mode::Recycle);
    let recycled = f.graph(&recycle);
    assert!(matches!(
        FlowsheetSequence::new(
            &recycled,
            &f.layout,
            &f.weights,
            SimTimeNs(0),
            FlowsheetState::default(),
            0
        ),
        Err(SequenceError::MissingTear(_))
    ));
    let state = FlowsheetState {
        tears: BTreeMap::from([(port(1), f.stream(0, 1))]),
        ..FlowsheetState::default()
    };
    assert!(matches!(
        FlowsheetSequence::new(&recycled, &f.layout, &f.weights, SimTimeNs(0), state, 0),
        Err(SequenceError::EmptyMaterialEnergy)
    ));
    let transfer = f.kernel(Mode::Transfer);
    let graph = f.graph(&transfer);
    assert!(matches!(
        FlowsheetSequence::new(
            &graph,
            &f.layout,
            &f.weights,
            SimTimeNs(0),
            FlowsheetState::default(),
            -1
        ),
        Err(SequenceError::NegativeCumulativeBudget)
    ));
}

fn transition_request(sequence: &FlowsheetSequence, decision: &[u8]) -> KernelTransition {
    KernelTransition {
        at: sequence.end(),
        expected_sequence: sequence.digest(),
        expected_kernels: sequence.kernel_digest(),
        decision: Digest32::of("sequence-test.operating-decision", decision),
    }
}

#[test]
fn explicit_operating_change_keeps_physical_holdup_totals_and_strict_advance() {
    let f = Fixture::new();
    let old = f.kernel(Mode::Delay);
    let current = f.graph(&old);
    let seed = f.stream(2, 20);
    let initial = FlowsheetState {
        holdups: BTreeMap::from([(
            id(),
            vec![ProcessHoldup {
                inventory: seed.inventory,
                energy: StoredInternalEnergy::from_total_enthalpy(seed.enthalpy, 0).unwrap(),
            }],
        )]),
        tears: BTreeMap::new(),
    };
    let mut sequence = f.sequence(&current, initial, 0);
    f.advance(&mut sequence, &current, &old, 0, 3, 5, 50, &mut Meter(1))
        .unwrap();
    let before = sequence.clone();
    let mut next = f.kernel(Mode::Delay);
    next.spec.card = f.card("delay-new-operating-point", 0);
    let mut replacement = current.clone();
    replacement
        .replace_kernel(&id(), next.spec.clone())
        .unwrap();
    let request = transition_request(&sequence, b"change-after-first-interval");
    let receipt = sequence
        .transition_kernels(&current, &replacement, request.clone())
        .unwrap();
    assert_eq!(sequence.state(), before.state());
    assert_eq!(sequence.totals(), before.totals());
    assert_eq!(
        (sequence.start(), sequence.end(), sequence.steps()),
        (before.start(), before.end(), before.steps())
    );
    assert_eq!(
        sequence.maximum_cumulative_abs_residual_j(),
        before.maximum_cumulative_abs_residual_j()
    );
    assert_eq!(receipt.previous(), before.digest());
    assert_eq!(receipt.digest(), sequence.digest());
    assert_eq!(receipt.changes().len(), 1);
    assert_eq!(receipt.changes()[0].before, old.spec);
    assert_eq!(receipt.changes()[0].after, next.spec);
    assert_eq!(sequence.graph_digest(), before.graph_digest());
    assert_eq!(sequence.kernel_digest(), replacement.kernel_digest());
    let mut repeated = before.clone();
    assert_eq!(
        receipt,
        repeated
            .transition_kernels(&current, &replacement, request)
            .unwrap()
    );
    assert_eq!(sequence, repeated);

    // An old caller cannot keep running its stale card after the explicit change.
    let accepted_control = sequence.clone();
    let mut meter = Meter(7);
    let error = f
        .advance(&mut sequence, &current, &old, 3, 20, 11, 110, &mut meter)
        .unwrap_err();
    assert!(matches!(
        error,
        AdvanceError::Sequence(SequenceError::ContextMismatch(SequenceContextKind::Kernels))
    ));
    assert_eq!(sequence, accepted_control);
    assert_eq!(meter.0, 7);
    let second = f
        .advance(
            &mut sequence,
            &replacement,
            &next,
            3,
            20,
            11,
            110,
            &mut Meter(1),
        )
        .unwrap();
    assert_eq!(
        second.result.products[&port(0)].inventory.rows()[&ComponentIx(0)],
        MaterialAmount::Species {
            umol: 5,
            carry_nmol: 0
        }
    );
    assert_eq!(sequence.steps(), 2);
    assert_eq!(sequence.totals().energy.boundary_inlet_j, 160);
    assert_eq!(sequence.totals().energy.boundary_outlet_j, 70);
    assert_eq!(sequence.totals().energy.closing_holdup_j, 110);
    assert_eq!(sequence.totals().energy.residual_j, 0);
}

#[test]
fn operating_change_cannot_erase_spent_lifetime_energy_budget() {
    let f = Fixture::new();
    let old = f.kernel(Mode::Biased);
    let current = f.graph(&old);
    let mut sequence = f.sequence(&current, FlowsheetState::default(), 1);
    f.advance(&mut sequence, &current, &old, 0, 10, 1, 100, &mut Meter(1))
        .unwrap();
    let mut next = f.kernel(Mode::Biased);
    next.spec.card = f.card("biased-new-operating-point", 1);
    let mut replacement = current.clone();
    replacement
        .replace_kernel(&id(), next.spec.clone())
        .unwrap();
    let request = transition_request(&sequence, b"same-numerical-budget");
    sequence
        .transition_kernels(&current, &replacement, request)
        .unwrap();
    assert_eq!(sequence.totals().energy.cumulative_abs_residual_j, 1);
    assert_eq!(sequence.maximum_cumulative_abs_residual_j(), 1);
    let before = sequence.clone();
    let error = f
        .advance(
            &mut sequence,
            &replacement,
            &next,
            10,
            20,
            1,
            -100,
            &mut Meter(1),
        )
        .unwrap_err();
    assert!(matches!(
        error,
        AdvanceError::Sequence(SequenceError::CumulativeEnergy {
            used_j: 2,
            maximum_j: 1
        })
    ));
    assert_eq!(sequence, before);
}

#[test]
fn transition_history_prevents_replay_after_a_same_boundary_mode_cycle() {
    let f = Fixture::new();
    let first = f.kernel(Mode::Transfer);
    let second = f.kernel(Mode::Heater);
    let a = f.graph(&first);
    let b = f.graph(&second);
    let mut sequence = f.sequence(&a, FlowsheetState::default(), 0);
    let original = transition_request(&sequence, b"first-change");
    let mut wrong_time = original.clone();
    wrong_time.at = SimTimeNs(1);
    let before = sequence.clone();
    assert!(matches!(
        sequence.transition_kernels(&a, &b, wrong_time),
        Err(KernelTransitionError::BoundaryMismatch { .. })
    ));
    assert_eq!(sequence, before);
    let mut wrong_kernel = original.clone();
    wrong_kernel.expected_kernels = Digest32::of("sequence-test", b"stale-kernel");
    assert!(matches!(
        sequence.transition_kernels(&a, &b, wrong_kernel),
        Err(KernelTransitionError::ExpectedKernelsMismatch { .. })
    ));
    assert_eq!(sequence, before);
    assert!(matches!(
        sequence.transition_kernels(&b, &a, original.clone()),
        Err(KernelTransitionError::CurrentContextMismatch(
            SequenceContextKind::Kernels
        ))
    ));
    assert_eq!(sequence, before);
    sequence
        .transition_kernels(&a, &b, original.clone())
        .unwrap();
    let restore = transition_request(&sequence, b"explicit-revert");
    sequence.transition_kernels(&b, &a, restore).unwrap();
    assert_eq!(sequence.end(), SimTimeNs(0));
    assert_eq!(sequence.steps(), 0);
    assert_eq!(sequence.kernel_digest(), a.kernel_digest());
    assert_ne!(sequence.digest(), before.digest());
    let after_cycle = sequence.clone();
    assert!(matches!(
        sequence.transition_kernels(&a, &b, original),
        Err(KernelTransitionError::SequenceMismatch { .. })
    ));
    assert_eq!(sequence, after_cycle);
}

#[test]
fn control_transition_cannot_change_physical_scope_reference_rung_or_tolerance() {
    let f = Fixture::new();
    let old = f.kernel(Mode::Transfer);
    let current = f.graph(&old);
    let next = f.kernel(Mode::Heater);
    let replacement = f.graph(&next);
    let sequence = f.sequence(&current, FlowsheetState::default(), 0);
    let limited = replacement
        .clone()
        .with_utility_capacities(vec![UtilityCapacity {
            passport: PassportId::parse("PP-SITE-000001-UTIL-1-heating").unwrap(),
            kind: UtilityKind::Heating,
            units: vec![id()],
            maximum_j: 10,
        }])
        .unwrap();
    let closure_changed = FlowsheetGraph::new(GraphSpec {
        site: UnitId::parse("sequence/SITE-1").unwrap(),
        reference: f.reference,
        closure_card: f
            .card("different-closure-definition", 0)
            .unit_card()
            .clone(),
        units: vec![UnitNode {
            id: id(),
            spec: next.spec.clone(),
            max_feed_mass_fg: None,
        }],
        links: vec![],
        feeds: vec![port(0)],
        products: vec![port(0)],
    })
    .unwrap();
    let mut looser = f.kernel(Mode::Heater);
    looser.spec.card = f.card("looser-numerical-check", 1);
    let mut higher = f.kernel(Mode::Heater);
    higher.spec.rung = Rung::L1;
    higher.spec.card = EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:sequence:l1:higher@0.1.0").unwrap(),
            digest: Digest32::of("sequence-test", b"higher-rung"),
        },
        f.reference,
        0,
    )
    .unwrap();
    let mut foreign = Fixture::new();
    foreign.reference = EnthalpyReferenceId(Digest32::of("sequence-test", b"foreign-reference"));
    let foreign_graph = foreign.graph(&foreign.kernel(Mode::Heater));
    let alternatives = vec![
        (current.clone(), KernelTransitionError::NoKernelChanges),
        (limited, KernelTransitionError::StructuralChange),
        (
            f.graph(&f.kernel(Mode::Delay)),
            KernelTransitionError::StructuralChange,
        ),
        (closure_changed, KernelTransitionError::ClosureCardChange),
        (
            f.graph(&looser),
            KernelTransitionError::NumericalToleranceChange(id()),
        ),
        (f.graph(&higher), KernelTransitionError::RungChange(id())),
        (
            foreign_graph,
            KernelTransitionError::Reference(EnergyReferenceMismatch {
                expected: f.reference,
                actual: foreign.reference,
            }),
        ),
    ];
    for (replacement, expected) in alternatives {
        let mut candidate = sequence.clone();
        let request = transition_request(&candidate, b"incompatible-change");
        assert_eq!(
            candidate
                .transition_kernels(&current, &replacement, request)
                .unwrap_err(),
            expected
        );
        assert_eq!(candidate, sequence);
    }
}
