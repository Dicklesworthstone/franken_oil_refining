//! A grain that a recycle leaves open is never booked as product, and a unit's rung changes only when the graph says so.

use forl_balance::closure::AuditError;
use forl_balance::molecular_balance::MolecularAuditError;
use forl_balance::plant_energy::PlantEnergyBudget;
use forl_balance::unit_step::UnitStepError;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphError, GraphSpec, Link, Port, RunError,
    StepContext, UnitNode, network::*,
};
use std::collections::BTreeMap;

const OIL: ComponentIx = ComponentIx(0);
/// Carbon that enters the site in one step.
const FED_CARBON_UMOL: i64 = 10;

fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("test/{name}-1")).unwrap()
}

fn port(name: &str, index: usize) -> Port {
    Port::new(id(name), index)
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

/// A feed joins a recycle, and a splitter sends half of the sum out and half back.
struct Loop {
    layout: ComponentLayout,
    weights: AtomicWeights,
    mixer: Mixer,
    graph: FlowsheetGraph,
    feeds: BTreeMap<Port, ProcessStream>,
}

type Kernel = dyn UnitKernel<Error = NetworkKernelError>;

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("test.reference", b"synthetic"))
}

fn card(rung: &str, name: &str) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse(&format!("card:network:{rung}:{name}@0.1.0")).unwrap(),
            digest: Digest32::of("test.card", name.as_bytes()),
        },
        reference(),
        0,
    )
    .unwrap()
}

fn halves() -> ExactSplitter {
    ExactSplitter::new(card("l0", "splitter"), vec![1, 1]).unwrap()
}

fn oil(layout: &ComponentLayout, carbon: i64, hydrogen: i64) -> ProcessStream {
    let amount = MaterialAmount::Attributed {
        bulk_umol: [carbon, hydrogen, 0, 0, 0, 0, 0],
        ash_ug: 0,
    };
    ProcessStream {
        inventory: StreamInventory::new(layout, [(OIL, amount)], []).unwrap(),
        enthalpy: TotalEnthalpy::sum(reference(), &[]).unwrap(),
    }
}

/// Carbon and hydrogen of a stream in µmol.
fn atoms(stream: &ProcessStream) -> [i64; 2] {
    match stream.inventory.rows().get(&OIL) {
        Some(MaterialAmount::Attributed { bulk_umol, .. }) => [bulk_umol[0], bulk_umol[1]],
        other => panic!("not an oil: {other:?}"),
    }
}

impl Loop {
    fn new() -> Self {
        let basis = DependencyRef {
            kind: ReferenceKind::parse("basis").unwrap(),
            digest: Digest32::of("test.flowsheet", b"synthetic-basis"),
        };
        let layout = ComponentLayout::new(
            basis.clone(),
            vec![(
                OIL,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("oil").unwrap(),
                    characterization: basis,
                },
            )],
        )
        .unwrap();
        let weights = AtomicWeights::new(
            Digest32::of("test.weights", b"synthetic"),
            &[(1, 1_000_000), (6, 12_000_000)],
        )
        .unwrap();
        let mixer = Mixer::new(card("l0", "mixer"), 2).unwrap();
        let node = |name: &str, spec: &KernelSpec| UnitNode {
            id: id(name),
            spec: spec.clone(),
            max_feed_mass_fg: None,
        };
        let graph = FlowsheetGraph::new(GraphSpec {
            site: id("SITE"),
            closure_card: card("l0", "site-closure").unit_card().clone(),
            reference: reference(),
            units: vec![node("MIX", mixer.spec()), node("SPLIT", halves().spec())],
            links: vec![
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
            feeds: vec![port("MIX", 0)],
            products: vec![port("SPLIT", 0)],
        })
        .unwrap();
        let feeds = BTreeMap::from([(port("MIX", 0), oil(&layout, FED_CARBON_UMOL, 20))]);
        Self {
            layout,
            weights,
            mixer,
            graph,
            feeds,
        }
    }

    /// Run with this splitter, from a recycle guess of `carbon` and the hydrogen that already closes.
    fn run(
        &self,
        graph: &FlowsheetGraph,
        splitter: &Kernel,
        carbon: i64,
        max_passes: u32,
    ) -> Result<FlowsheetResult, RunError<NetworkKernelError>> {
        let state = FlowsheetState {
            tears: BTreeMap::from([(port("SPLIT", 1), oil(&self.layout, carbon, 20))]),
            ..Default::default()
        };
        let kernels =
            BTreeMap::from([(id("MIX"), &self.mixer as &Kernel), (id("SPLIT"), splitter)]);
        graph.run(
            StepContext {
                step: SimTimeNs(3_600_000_000_000),
                layout: &self.layout,
                weights: &self.weights,
                feeds: &self.feeds,
                max_passes,
                meter: &mut Meter(1_000),
                energy_budget: PlantEnergyBudget {
                    max_abs_residual_j: 0,
                    max_cumulative_abs_residual_j: 0,
                },
            },
            &state,
            &kernels,
        )
    }
}

#[test]
fn a_kernel_that_books_the_open_grain_of_a_recycle_as_product_is_refused() {
    let plant = Loop::new();
    let honest = halves();
    // With a guess of 8 the splitter sees 10 + 8 = 18 and returns 9: one grain of carbon is open.
    let inlet = oil(&plant.layout, 18, 40);
    let absorber = FnKernel::new(
        honest.spec().clone(),
        |layout: &ComponentLayout,
         inlets: &[ProcessStream],
         holdups: &[ProcessHoldup]|
         -> Result<_, NetworkKernelError> {
            let mut output = halves().evaluate(layout, inlets, holdups)?;
            let guess = atoms(&inlets[0])[0] - FED_CARBON_UMOL;
            let open = atoms(&output.outlets[1])[0] - guess;
            let [carbon, hydrogen] = atoms(&output.outlets[0]);
            output.outlets[0] = oil(layout, carbon + open, hydrogen);
            Ok(output)
        },
    )
    .unwrap();

    let split = honest
        .evaluate(&plant.layout, std::slice::from_ref(&inlet), &[])
        .unwrap();
    assert_eq!(
        split.outlets.iter().map(atoms).collect::<Vec<_>>(),
        [[9, 20], [9, 20]]
    );
    // The planted kernel makes the product equal to the feed, so that the site looks closed in the first pass.
    let booked = absorber
        .evaluate(&plant.layout, std::slice::from_ref(&inlet), &[])
        .unwrap();
    assert_eq!(booked.outlets[0], plant.feeds[&port("MIX", 0)]);

    let error = plant.run(&plant.graph, &absorber, 8, 32).unwrap_err();
    assert_eq!(error.refusal_code(), Some(102));
    // 18 µmol in and 10 + 9 out.
    assert!(
        matches!(
            &error,
            RunError::UnitAudit {
                unit,
                source: UnitStepError::Molecular(MolecularAuditError::Material(
                    AuditError::ElementResidual {
                        atomic_number: 6,
                        nmol: -1_000,
                    }
                )),
            } if *unit == id("SPLIT")
        ),
        "{error:?}"
    );

    // The real splitter from the same guess: one pass leaves the grain open, and a second one closes it.
    let error = plant.run(&plant.graph, &honest, 8, 1).unwrap_err();
    assert_eq!(error.refusal_code(), Some(107));
    assert!(
        matches!(&error, RunError::Nonconverged { passes: 1, unmatched } if *unmatched == [port("SPLIT", 1)]),
        "{error:?}"
    );
    let closed = plant.run(&plant.graph, &honest, 8, 2).unwrap();
    assert_eq!(closed.receipt.passes, 2);
    assert_eq!(
        closed.products[&port("SPLIT", 0)],
        plant.feeds[&port("MIX", 0)]
    );
}

#[test]
fn a_higher_rung_enters_the_same_graph_only_when_it_is_pinned() {
    let plant = Loop::new();
    let low = halves();
    // The card of the higher rung sends three quarters out.
    let inner = ExactSplitter::new(card("l0", "splitter"), vec![3, 1]).unwrap();
    let high = FnKernel::new(
        KernelSpec {
            card: card("l1", "splitter"),
            rung: Rung::L1,
            ..low.spec().clone()
        },
        move |layout: &ComponentLayout, inlets: &[ProcessStream], holdups: &[ProcessHoldup]| {
            inner.evaluate(layout, inlets, holdups)
        },
    )
    .unwrap();
    let refused_at_splitter = |graph: &FlowsheetGraph, kernel: &Kernel| {
        let error = plant.run(graph, kernel, 0, 32).unwrap_err();
        assert_eq!(error.refusal_code(), Some(106));
        assert!(
            matches!(&error, RunError::KernelPinMismatch(unit) if *unit == id("SPLIT")),
            "{error:?}"
        );
    };

    let low_result = plant.run(&plant.graph, &low, 0, 32).unwrap();
    refused_at_splitter(&plant.graph, &high);

    let mut lifted = plant.graph.clone();
    lifted
        .replace_kernel(&id("SPLIT"), high.spec().clone())
        .unwrap();
    assert_eq!(lifted.digest(), plant.graph.digest());
    assert_eq!(lifted.links(), plant.graph.links());
    assert_eq!(lifted.evaluation_order(), plant.graph.evaluation_order());
    assert_ne!(lifted.kernel_digest(), plant.graph.kernel_digest());
    assert_eq!(lifted.units()[&id("SPLIT")].spec.rung, Rung::L1);
    assert_eq!(lifted.units()[&id("MIX")].spec.rung, Rung::L0);
    let high_result = plant.run(&lifted, &high, 0, 32).unwrap();
    assert_eq!(high_result.receipt.graph, low_result.receipt.graph);
    assert_ne!(high_result.receipt.kernels, low_result.receipt.kernels);
    // Either way the feed leaves as product; the higher rung recycles less.
    let fed = &plant.feeds[&port("MIX", 0)];
    assert_eq!(&low_result.products[&port("SPLIT", 0)], fed);
    assert_eq!(&high_result.products[&port("SPLIT", 0)], fed);
    let recycled = |result: &FlowsheetResult| atoms(&result.state.tears[&port("SPLIT", 1)]);
    assert!(recycled(&high_result)[0] < recycled(&low_result)[0]);

    // Back down is a change of rung too.
    refused_at_splitter(&lifted, &low);
}

#[test]
fn a_rung_that_its_card_does_not_carry_is_refused() {
    let plant = Loop::new();
    let mut graph = plant.graph.clone();
    let error = graph
        .replace_kernel(
            &id("SPLIT"),
            KernelSpec {
                rung: Rung::L1,
                ..halves().spec().clone()
            },
        )
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(106));
    assert!(
        matches!(
            &error,
            GraphError::InvalidSpec {
                unit,
                source: NetworkKernelError::RungMismatch,
            } if *unit == id("SPLIT")
        ),
        "{error:?}"
    );
    assert_eq!(graph.kernel_digest(), plant.graph.kernel_digest());
}
