use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetState, GraphError, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode, network::*,
};
use std::collections::BTreeMap;

#[path = "bd_120_graph/envelopes.rs"]
mod envelopes;
#[path = "bd_120_graph/gross_utilities.rs"]
mod gross_utilities;
#[path = "bd_120_graph/limits.rs"]
mod limits;
#[path = "bd_120_graph/rates.rs"]
mod rates;
#[path = "bd_120_graph/recycle_drum.rs"]
mod recycle_drum;
#[path = "bd_120_graph/stepping_back.rs"]
mod stepping_back;
#[path = "bd_120_graph/tears.rs"]
mod tears;
#[path = "bd_120_graph/unchanged_inlets.rs"]
mod unchanged_inlets;
#[path = "bd_120_graph/utilities.rs"]
mod utilities;

fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("test/{name}-1")).unwrap()
}

fn port(name: &str, index: usize) -> Port {
    Port::new(id(name), index)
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

struct Fixture {
    layout: ComponentLayout,
    weights: AtomicWeights,
    reference: EnthalpyReferenceId,
}

impl Fixture {
    fn new() -> Self {
        let basis = DependencyRef {
            kind: ReferenceKind::parse("basis").unwrap(),
            digest: Digest32::of("test.flowsheet", b"synthetic-basis"),
        };
        let layout = ComponentLayout::new(
            basis.clone(),
            vec![
                (
                    ComponentIx(0),
                    ComponentKind::Pseudocomponent {
                        cut: ReferenceKind::parse("oil").unwrap(),
                        characterization: basis,
                    },
                ),
                (
                    ComponentIx(1),
                    ComponentKind::DefinedSpecies {
                        species: SpeciesToken::parse("H2").unwrap(),
                        standard_state: ReferenceKind::parse("gas").unwrap(),
                        atoms: vec![(1, 2)].into(),
                    },
                ),
            ],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("test.weights", b"synthetic"),
            &[
                (1, 1_000_000),
                (6, 12_000_000),
                (16, 32_000_000),
                (11, 23_000_000),
                (17, 35_000_000),
            ],
        )
        .unwrap();
        Self {
            layout,
            weights,
            reference: EnthalpyReferenceId(Digest32::of("test.reference", b"synthetic")),
        }
    }

    fn card(&self, name: &str) -> EnergyCard {
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(&format!("card:network:l0:{name}@0.1.0")).unwrap(),
                digest: Digest32::of("test.card", name.as_bytes()),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    fn stream(&self, carbon: i64, joules: i64) -> ProcessStream {
        ProcessStream {
            inventory: StreamInventory::new(
                &self.layout,
                [(
                    ComponentIx(0),
                    MaterialAmount::Attributed {
                        bulk_umol: [carbon, 2 * carbon, 0, 0, 0, 0, 0],
                        ash_ug: 0,
                    },
                )],
                [],
            )
            .unwrap(),
            enthalpy: total(self.reference, joules),
        }
    }

    fn rich_feed(&self) -> ProcessStream {
        ProcessStream {
            inventory: StreamInventory::new(
                &self.layout,
                [
                    (
                        ComponentIx(0),
                        MaterialAmount::Attributed {
                            bulk_umol: [10, 20, 2, 0, 0, 0, 0],
                            ash_ug: 1,
                        },
                    ),
                    (
                        ComponentIx(1),
                        MaterialAmount::Species {
                            umol: 3,
                            carry_nmol: -1,
                        },
                    ),
                ],
                [
                    (TraceAccount::SodiumChloride, 7),
                    (TraceAccount::OrganicChlorine(ComponentIx(0)), 5),
                ],
            )
            .unwrap(),
            enthalpy: total(self.reference, -1000),
        }
    }

    fn graph(
        &self,
        units: Vec<UnitNode>,
        links: Vec<Link>,
        feeds: Vec<Port>,
        products: Vec<Port>,
    ) -> Result<FlowsheetGraph, GraphError> {
        FlowsheetGraph::new(GraphSpec {
            site: id("SITE"),
            closure_card: self.card("site-closure").unit_card().clone(),
            reference: self.reference,
            units,
            links,
            feeds,
            products,
        })
    }

    fn run<E>(
        &self,
        graph: &FlowsheetGraph,
        state: &FlowsheetState,
        feeds: &BTreeMap<Port, ProcessStream>,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
        max_passes: u32,
        meter: &mut dyn WorkMeter,
    ) -> Result<forl_flowsheet::FlowsheetResult, RunError<E>> {
        graph.run(
            StepContext {
                step: SimTimeNs(3_600_000_000_000),
                layout: &self.layout,
                weights: &self.weights,
                feeds,
                max_passes,
                meter,
                energy_budget: PlantEnergyBudget {
                    max_abs_residual_j: 0,
                    max_cumulative_abs_residual_j: 0,
                },
            },
            state,
            kernels,
        )
    }

    fn spec(&self, name: &str, inlets: usize, outlets: usize, holdups: usize) -> KernelSpec {
        KernelSpec {
            card: self.card(name),
            rung: Rung::L0,
            inlet_count: inlets,
            outlet_count: outlets,
            holdup_count: holdups,
            sink_count: 0,
        }
    }
}

fn node<K: UnitKernel + ?Sized>(name: &str, kernel: &K) -> UnitNode {
    UnitNode {
        id: id(name),
        spec: kernel.spec().clone(),
        max_feed_mass_fg: None,
    }
}

struct Recycle {
    fixture: Fixture,
    mixer: Mixer,
    splitter: ExactSplitter,
    graph: FlowsheetGraph,
    feeds: BTreeMap<Port, ProcessStream>,
    state: FlowsheetState,
}

impl Recycle {
    fn new() -> Self {
        let fixture = Fixture::new();
        let mixer = Mixer::new(fixture.card("mixer"), 2).unwrap();
        let splitter = ExactSplitter::new(fixture.card("splitter"), vec![1, 1]).unwrap();
        let graph = fixture
            .graph(
                vec![node("SPLIT", &splitter), node("MIX", &mixer)],
                vec![
                    Link {
                        outlet: port("MIX", 0),
                        inlet: port("SPLIT", 0),
                        tear: false,
                    },
                    Link {
                        outlet: port("SPLIT", 1),
                        inlet: port("MIX", 1),
                        tear: true,
                    },
                ],
                vec![port("MIX", 0)],
                vec![port("SPLIT", 0)],
            )
            .unwrap();
        let feeds = BTreeMap::from([(port("MIX", 0), fixture.rich_feed())]);
        let state = FlowsheetState {
            tears: BTreeMap::from([(port("SPLIT", 1), fixture.stream(0, 0))]),
            ..Default::default()
        };
        Self {
            fixture,
            mixer,
            splitter,
            graph,
            feeds,
            state,
        }
    }

    fn kernels(&self) -> BTreeMap<UnitId, &dyn UnitKernel<Error = NetworkKernelError>> {
        BTreeMap::from([
            (
                id("MIX"),
                &self.mixer as &dyn UnitKernel<Error = NetworkKernelError>,
            ),
            (
                id("SPLIT"),
                &self.splitter as &dyn UnitKernel<Error = NetworkKernelError>,
            ),
        ])
    }
}

#[test]
fn recycle_closes_every_atom_species_trace_carry_and_signed_joule() {
    let c = Recycle::new();
    let mut meter = Meter(128);
    let result = c
        .fixture
        .run(&c.graph, &c.state, &c.feeds, &c.kernels(), 32, &mut meter)
        .unwrap();
    assert_eq!(result.products[&port("SPLIT", 0)], c.feeds[&port("MIX", 0)]);
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(result.receipt.energy.cumulative_abs_residual_j, 0);
    assert_eq!(result.receipt.host_scope, HostScope::OneHost);
    assert!(result.receipt.passes > 1);
    assert_eq!(meter.0, 128 - 2 * u64::from(result.receipt.passes));
    assert_eq!(
        result.state.tears[&port("SPLIT", 1)],
        result.units[&id("SPLIT")].outlets[1],
    );
    let warmed = c
        .fixture
        .run(
            &c.graph,
            &result.state,
            &c.feeds,
            &c.kernels(),
            1,
            &mut meter,
        )
        .unwrap();
    assert_eq!(warmed.receipt.passes, 1);
    assert_eq!(warmed.products, result.products);
}

#[test]
fn nonconvergence_and_budget_exhaustion_return_no_partial_state() {
    let c = Recycle::new();
    let before = c.state.clone();
    let error = c
        .fixture
        .run(
            &c.graph,
            &c.state,
            &c.feeds,
            &c.kernels(),
            1,
            &mut Meter(100),
        )
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(107));
    assert!(matches!(error, RunError::Nonconverged { passes: 1, .. }));
    assert_eq!(c.state, before);
    let error = c
        .fixture
        .run(
            &c.graph,
            &c.state,
            &c.feeds,
            &c.kernels(),
            32,
            &mut Meter(1),
        )
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(903));
    assert!(matches!(error, RunError::Stopped(Stop::Budget)));
    assert_eq!(c.state, before);
}

#[test]
fn graph_and_receipts_are_independent_of_node_and_link_insertion_order() {
    let c = Recycle::new();
    let other = c
        .fixture
        .graph(
            vec![node("MIX", &c.mixer), node("SPLIT", &c.splitter)],
            vec![
                Link {
                    outlet: port("SPLIT", 1),
                    inlet: port("MIX", 1),
                    tear: true,
                },
                Link {
                    outlet: port("MIX", 0),
                    inlet: port("SPLIT", 0),
                    tear: false,
                },
            ],
            vec![port("MIX", 0)],
            vec![port("SPLIT", 0)],
        )
        .unwrap();
    assert_eq!(c.graph.digest(), other.digest());
    assert_eq!(other.evaluation_order(), &[id("MIX"), id("SPLIT")]);
    let a = c
        .fixture
        .run(
            &c.graph,
            &c.state,
            &c.feeds,
            &c.kernels(),
            32,
            &mut Meter(128),
        )
        .unwrap();
    let b = c
        .fixture
        .run(
            &other,
            &c.state,
            &c.feeds,
            &c.kernels(),
            32,
            &mut Meter(128),
        )
        .unwrap();
    assert_eq!(a.receipt.digest(), b.receipt.digest());
    assert_eq!(a.state, b.state);
}

#[test]
fn graph_refuses_unowned_duplicate_out_of_range_and_unbroken_cycle_ports() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("mixer"), 1).unwrap();
    assert!(matches!(
        f.graph(
            vec![node("MIX", &mixer)],
            vec![],
            vec![port("MIX", 0)],
            vec![]
        ),
        Err(GraphError::UnconnectedPort { inlet: false, .. })
    ));
    assert!(matches!(
        f.graph(
            vec![node("MIX", &mixer)],
            vec![],
            vec![port("MIX", 0), port("MIX", 0)],
            vec![port("MIX", 0)]
        ),
        Err(GraphError::DuplicatePort { inlet: true, .. })
    ));
    assert!(matches!(
        f.graph(
            vec![node("MIX", &mixer)],
            vec![],
            vec![port("MIX", 0)],
            vec![port("MIX", 1)]
        ),
        Err(GraphError::InvalidPort { inlet: false, .. })
    ));
    let cycle = Link {
        outlet: port("MIX", 0),
        inlet: port("MIX", 0),
        tear: false,
    };
    assert!(matches!(
        f.graph(vec![node("MIX", &mixer)], vec![cycle], vec![], vec![]),
        Err(GraphError::UnbrokenCycle { .. })
    ));
}

#[test]
fn outlet_cannot_be_duplicated_as_both_internal_stream_and_product() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("mixer"), 1).unwrap();
    let link = Link {
        outlet: port("A", 0),
        inlet: port("B", 0),
        tear: false,
    };
    let error = f
        .graph(
            vec![node("A", &mixer), node("B", &mixer)],
            vec![link],
            vec![port("A", 0)],
            vec![port("A", 0), port("B", 0)],
        )
        .unwrap_err();
    assert!(matches!(
        error,
        GraphError::DuplicatePort { inlet: false, .. }
    ));
}

#[test]
fn exact_feed_tear_and_kernel_rosters_are_required() {
    let c = Recycle::new();
    assert!(matches!(
        c.fixture.run(
            &c.graph,
            &c.state,
            &BTreeMap::new(),
            &c.kernels(),
            32,
            &mut Meter(128),
        ),
        Err(RunError::MissingFeed(_))
    ));
    assert!(matches!(
        c.fixture.run(
            &c.graph,
            &FlowsheetState::default(),
            &c.feeds,
            &c.kernels(),
            32,
            &mut Meter(128),
        ),
        Err(RunError::MissingTear(_))
    ));
    let mut feeds = c.feeds.clone();
    feeds.insert(port("MIX", 1), c.fixture.rich_feed());
    assert!(matches!(
        c.fixture.run(
            &c.graph,
            &c.state,
            &feeds,
            &c.kernels(),
            32,
            &mut Meter(128),
        ),
        Err(RunError::UnexpectedFeed(_))
    ));
    let mut kernels = c.kernels();
    kernels.remove(&id("MIX"));
    assert!(matches!(
        c.fixture
            .run(&c.graph, &c.state, &c.feeds, &kernels, 32, &mut Meter(128),),
        Err(RunError::MissingKernel(_))
    ));
}

#[test]
fn offsite_capacity_binds_on_gross_inlet_mass() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("header"), 1).unwrap();
    let feed = f.rich_feed();
    let mass = f
        .weights
        .mass_fg(&feed.inventory.elements(&f.layout).unwrap())
        .unwrap();
    let mut header = node("HEADER", &mixer);
    header.max_feed_mass_fg = Some(mass - 1);
    let graph = f
        .graph(
            vec![header],
            vec![],
            vec![port("HEADER", 0)],
            vec![port("HEADER", 0)],
        )
        .unwrap();
    let kernels = BTreeMap::from([(
        id("HEADER"),
        &mixer as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let error = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &BTreeMap::from([(port("HEADER", 0), feed)]),
            &kernels,
            1,
            &mut Meter(10),
        )
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
}

#[test]
fn undeclared_parameter_swaps_refuse_and_explicit_repin_keeps_topology() {
    let c = Recycle::new();
    let changed = ExactSplitter::new(c.fixture.card("splitter"), vec![3, 1]).unwrap();
    let mut kernels = c.kernels();
    kernels.insert(id("SPLIT"), &changed);
    let error = c
        .fixture
        .run(&c.graph, &c.state, &c.feeds, &kernels, 32, &mut Meter(128))
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(106));
    let mut graph = c.graph.clone();
    graph
        .replace_kernel(&id("SPLIT"), changed.spec().clone())
        .unwrap();
    assert_eq!(graph.digest(), c.graph.digest());
    assert_ne!(graph.kernel_digest(), c.graph.kernel_digest());
    let output = c
        .fixture
        .run(&graph, &c.state, &c.feeds, &kernels, 32, &mut Meter(128))
        .unwrap();
    assert_eq!(output.products[&port("SPLIT", 0)], c.feeds[&port("MIX", 0)]);
}

#[test]
fn unit_audit_catches_material_created_by_a_kernel() {
    let f = Fixture::new();
    let fake = FnKernel::new(
        f.spec("fake", 1, 1, 0),
        |_: &ComponentLayout,
         input: &[ProcessStream],
         _: &[ProcessHoldup]|
         -> Result<_, NetworkKernelError> {
            Ok(KernelOutput::transfer(vec![
                input[0].clone(),
                input[0].clone(),
            ]))
        },
    )
    .unwrap();
    // An undeclared second outlet is rejected before even reaching the audit.
    let graph = f
        .graph(
            vec![node("BAD", &fake)],
            vec![],
            vec![port("BAD", 0)],
            vec![port("BAD", 0)],
        )
        .unwrap();
    let feeds = BTreeMap::from([(port("BAD", 0), f.rich_feed())]);
    let kernels = BTreeMap::from([(
        id("BAD"),
        &fake as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    assert!(matches!(
        f.run(
            &graph,
            &FlowsheetState::default(),
            &feeds,
            &kernels,
            1,
            &mut Meter(10)
        ),
        Err(RunError::PortCount { role: "outlet", .. })
    ));
    let doubled = FnKernel::new(
        f.spec("doubled", 1, 1, 0),
        |layout: &ComponentLayout,
         input: &[ProcessStream],
         _: &[ProcessHoldup]|
         -> Result<_, NetworkKernelError> {
            let mut stream = input[0].clone();
            stream.inventory = StreamInventory::mix(
                layout,
                &[stream.inventory.clone(), stream.inventory.clone()],
            )
            .map_err(NetworkKernelError::Inventory)?;
            Ok(KernelOutput::transfer(vec![stream]))
        },
    )
    .unwrap();
    let graph = f
        .graph(
            vec![node("BAD", &doubled)],
            vec![],
            vec![port("BAD", 0)],
            vec![port("BAD", 0)],
        )
        .unwrap();
    let kernels = BTreeMap::from([(
        id("BAD"),
        &doubled as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let error = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &feeds,
            &kernels,
            1,
            &mut Meter(10),
        )
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(102));
}

#[test]
fn connected_energy_reference_and_empty_material_are_checked_before_evaluation() {
    let f = Fixture::new();
    let mixer = Mixer::new(f.card("header"), 1).unwrap();
    let graph = f
        .graph(
            vec![node("A", &mixer)],
            vec![],
            vec![port("A", 0)],
            vec![port("A", 0)],
        )
        .unwrap();
    let kernels = BTreeMap::from([(
        id("A"),
        &mixer as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let mut feed = f.rich_feed();
    feed.enthalpy = total(EnthalpyReferenceId(Digest32::of("wrong", b"reference")), 0);
    let mut meter = Meter(10);
    let error = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &BTreeMap::from([(port("A", 0), feed)]),
            &kernels,
            1,
            &mut meter,
        )
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(924));
    assert_eq!(meter.0, 10);
    let error = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &BTreeMap::from([(port("A", 0), f.stream(0, 10))]),
            &kernels,
            1,
            &mut meter,
        )
        .unwrap_err();
    assert!(matches!(
        error,
        RunError::EmptyMaterialEnergy { role: "flow", .. }
    ));
    assert_eq!(error.refusal_code(), Some(103));
    assert_eq!(meter.0, 10);
}

#[test]
fn closing_holdup_is_published_once_after_recycle_trials() {
    let c = Recycle::new();
    let r = c.fixture.reference;
    let accumulating = FnKernel::new(
        c.fixture.spec("accumulator", 2, 1, 1),
        move |layout: &ComponentLayout,
              input: &[ProcessStream],
              opening: &[ProcessHoldup]|
              -> Result<_, NetworkKernelError> {
            // Retain the fresh feed and circulate the second inlet unchanged.
            let inventory = StreamInventory::mix(
                layout,
                &[opening[0].inventory.clone(), input[0].inventory.clone()],
            )
            .map_err(NetworkKernelError::Inventory)?;
            let old = opening[0].energy.stored_energy_on(r).unwrap();
            let fresh = input[0].flow_enthalpy_on(r).unwrap();
            let stored =
                StoredInternalEnergy::from_total_enthalpy(total(r, old + fresh), 0).unwrap();
            let mut output = KernelOutput::transfer(vec![input[1].clone()]);
            output.closing_holdup.push(ProcessHoldup {
                inventory,
                energy: stored,
            });
            Ok(output)
        },
    )
    .unwrap();
    let graph = c
        .fixture
        .graph(
            vec![node("HOLD", &accumulating), node("SPLIT", &c.splitter)],
            vec![
                Link {
                    outlet: port("HOLD", 0),
                    inlet: port("SPLIT", 0),
                    tear: false,
                },
                Link {
                    outlet: port("SPLIT", 1),
                    inlet: port("HOLD", 1),
                    tear: true,
                },
            ],
            vec![port("HOLD", 0)],
            vec![port("SPLIT", 0)],
        )
        .unwrap();
    let initial = c.fixture.stream(10, 0);
    let state = FlowsheetState {
        tears: BTreeMap::from([(port("SPLIT", 1), initial)]),
        holdups: BTreeMap::from([(
            id("HOLD"),
            vec![ProcessHoldup {
                inventory: c.fixture.stream(0, 0).inventory,
                energy: StoredInternalEnergy::from_total_enthalpy(total(r, 0), 0).unwrap(),
            }],
        )]),
    };
    let before = state.clone();
    let feed = c.fixture.rich_feed();
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = NetworkKernelError>> = BTreeMap::from([
        (
            id("HOLD"),
            &accumulating as &dyn UnitKernel<Error = NetworkKernelError>,
        ),
        (
            id("SPLIT"),
            &c.splitter as &dyn UnitKernel<Error = NetworkKernelError>,
        ),
    ]);
    let result = c
        .fixture
        .run(
            &graph,
            &state,
            &BTreeMap::from([(port("HOLD", 0), feed.clone())]),
            &kernels,
            32,
            &mut Meter(128),
        )
        .unwrap();
    assert!(result.receipt.passes > 1);
    assert_eq!(
        result.state.holdups[&id("HOLD")][0].inventory,
        feed.inventory
    );
    assert_eq!(
        result.state.holdups[&id("HOLD")][0]
            .energy
            .stored_energy_on(r)
            .unwrap(),
        -1000
    );
    assert_eq!(state, before);
}

#[test]
fn native_kernel_error_is_preserved_and_can_relay_its_code() {
    let f = Fixture::new();
    let refusing = FnKernel::new(
        f.spec("refusal", 1, 1, 0),
        |_: &ComponentLayout,
         _: &[ProcessStream],
         _: &[ProcessHoldup]|
         -> Result<KernelOutput, NetworkKernelError> {
            Err(NetworkKernelError::Apportionment(
                forl_balance::ApportionmentError::ZeroDenominator,
            ))
        },
    )
    .unwrap();
    let graph = f
        .graph(
            vec![node("A", &refusing)],
            vec![],
            vec![port("A", 0)],
            vec![port("A", 0)],
        )
        .unwrap();
    let kernels = BTreeMap::from([(
        id("A"),
        &refusing as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let error = f
        .run(
            &graph,
            &FlowsheetState::default(),
            &BTreeMap::from([(port("A", 0), f.rich_feed())]),
            &kernels,
            1,
            &mut Meter(10),
        )
        .unwrap_err();
    assert_eq!(
        error.refusal_code_with(NetworkKernelError::refusal_code),
        Some(102)
    );
    match error {
        RunError::Kernel { source, .. } => {
            assert_eq!(source.raised_by(), "forl-balance");
            assert_eq!(source.subcase(), Some("apportionment_domain_exceeded"));
        }
        other => panic!("{other:?}"),
    }
}

#[path = "bd_120_graph/batch_accumulator.rs"]
mod batch_accumulator;
