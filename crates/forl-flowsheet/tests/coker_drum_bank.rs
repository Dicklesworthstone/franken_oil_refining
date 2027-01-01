//! Physical coke residence on the native graph. Every number below is an
//! explicit synthetic test input, not a refinery correlation or admitted card.

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::coker::{CokePartition, CokerDrumBank, DrumBankError, DrumLimits};
use forl_flowsheet::{
    AdvanceError, FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Port, RunError,
    SequenceTotals, StepContext, UnitNode, UtilityCapacity, UtilityKind, network::*,
};
use forl_unitops::coker::cycle::{CycleError, DrumBankCycle, DrumTiming};
use std::collections::BTreeMap;

const COKE: ComponentIx = ComponentIx(0);
const OIL: ComponentIx = ComponentIx(1);
const HYDROGEN: ComponentIx = ComponentIx(2);

fn id() -> UnitId {
    UnitId::parse("test/COKER-1").unwrap()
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
            digest: Digest32::of("test.coker", b"synthetic-basis"),
        };
        let layout = ComponentLayout::new(
            basis.clone(),
            vec![
                (
                    COKE,
                    ComponentKind::AttributedLump {
                        class: ReferenceKind::parse("coke").unwrap(),
                        card: basis.clone(),
                    },
                ),
                (
                    OIL,
                    ComponentKind::Pseudocomponent {
                        cut: ReferenceKind::parse("oil").unwrap(),
                        characterization: basis,
                    },
                ),
                (
                    HYDROGEN,
                    ComponentKind::DefinedSpecies {
                        species: SpeciesToken::parse("H2").unwrap(),
                        atoms: vec![(1, 2)].into(),
                        standard_state: ReferenceKind::parse("gas").unwrap(),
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
                (7, 14_000_000),
                (8, 16_000_000),
                (11, 23_000_000),
                (14, 28_000_000),
                (16, 32_000_000),
                (17, 35_000_000),
                (23, 51_000_000),
                (28, 58_000_000),
            ],
        )
        .unwrap();
        Self {
            layout,
            weights,
            reference: EnthalpyReferenceId(Digest32::of("test.reference", b"coker")),
        }
    }

    fn card(&self, name: &str) -> EnergyCard {
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(&format!("card:network:l0:{name}@0.1.0")).unwrap(),
                digest: Digest32::of("test.coker.card", name.as_bytes()),
            },
            self.reference,
            0,
        )
        .unwrap()
    }

    fn material(&self, coke: i64, oil: i64, hydrogen: i64) -> StreamInventory {
        StreamInventory::new(
            &self.layout,
            [
                (
                    COKE,
                    MaterialAmount::Attributed {
                        bulk_umol: [coke, 0, 0, 0, 0, 0, 0],
                        ash_ug: 0,
                    },
                ),
                (
                    OIL,
                    MaterialAmount::Attributed {
                        bulk_umol: [oil, 2 * oil, 0, 0, 0, 0, 0],
                        ash_ug: 0,
                    },
                ),
                (
                    HYDROGEN,
                    MaterialAmount::Species {
                        umol: hydrogen,
                        carry_nmol: 0,
                    },
                ),
            ],
            [],
        )
        .unwrap()
    }

    // Additive synthetic law: one grain per atom-nmol or ash-ug; H=4g,
    // PV=g, U=3g. This keeps trace carry and every declared atom observable.
    fn thermal(&self, inventory: &StreamInventory) -> Result<(TotalEnthalpy, u64), ()> {
        let elements = inventory.elements(&self.layout).map_err(|_| ())?;
        let grains = elements
            .atoms_nmol
            .iter()
            .try_fold(elements.ash_ug, |sum, &n| sum.checked_add(n))
            .ok_or(())?;
        let grains = i64::try_from(grains).map_err(|_| ())?;
        Ok((
            total(self.reference, grains.checked_mul(4).ok_or(())?),
            u64::try_from(grains).map_err(|_| ())?,
        ))
    }

    fn stream(&self, inventory: StreamInventory, joules: i64) -> ProcessStream {
        ProcessStream {
            inventory,
            enthalpy: total(self.reference, joules),
        }
    }

    fn at_state(&self, inventory: StreamInventory) -> ProcessStream {
        let enthalpy = self.thermal(&inventory).unwrap().0;
        ProcessStream {
            inventory,
            enthalpy,
        }
    }

    fn stock(&self, inventory: StreamInventory) -> ProcessHoldup {
        let (enthalpy, pv) = self.thermal(&inventory).unwrap();
        ProcessHoldup {
            inventory,
            energy: StoredInternalEnergy::from_total_enthalpy(enthalpy, pv).unwrap(),
        }
    }

    fn initial(&self, drums: usize) -> FlowsheetState {
        FlowsheetState {
            holdups: BTreeMap::from([(id(), vec![self.stock(self.material(0, 0, 0)); drums])]),
            tears: BTreeMap::new(),
        }
    }

    fn bank(
        &self,
        cycle: DrumBankCycle,
        partition: CokePartition,
        limits: DrumLimits,
    ) -> impl UnitKernel<Error = DrumBankError<()>> + '_ {
        CokerDrumBank::new(
            &self.layout,
            &self.weights,
            self.card("coker-caloric"),
            cycle,
            partition,
            limits,
            move |inventory: &StreamInventory| self.thermal(inventory),
        )
        .unwrap()
    }

    fn graph(&self, bank: &dyn UnitKernel<Error = DrumBankError<()>>) -> FlowsheetGraph {
        FlowsheetGraph::new(GraphSpec {
            site: UnitId::parse("test/SITE-1").unwrap(),
            closure_card: self.card("closure").unit_card().clone(),
            reference: self.reference,
            units: vec![UnitNode {
                id: id(),
                spec: bank.spec().clone(),
                max_feed_mass_fg: None,
            }],
            links: vec![],
            feeds: (0..bank.spec().inlet_count).map(port).collect(),
            products: (0..bank.spec().outlet_count).map(port).collect(),
        })
        .unwrap()
    }
}

fn timing() -> DrumTiming {
    DrumTiming::new([16, 1, 2, 1, 1, 3, 1, 1, 6].map(SimDurationNs)).unwrap()
}

fn cycle() -> DrumBankCycle {
    DrumBankCycle::new(
        SimTimeNs(0),
        timing(),
        vec![SimDurationNs(0), SimDurationNs(16)],
    )
    .unwrap()
}

fn partition() -> CokePartition {
    CokePartition {
        components: vec![COKE],
        traces: vec![TraceAccount::SodiumChloride],
    }
}

fn limits(drums: usize) -> DrumLimits {
    DrumLimits {
        max_coke_mass_fg: vec![i128::MAX; drums],
        heat_duty_j: [i64::MIN, i64::MAX],
    }
}

fn roster(
    bank: &dyn UnitKernel<Error = DrumBankError<()>>,
) -> BTreeMap<UnitId, &dyn UnitKernel<Error = DrumBankError<()>>> {
    BTreeMap::from([(id(), bank)])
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
fn native_graph_closes_actual_coke_storage_with_internal_energy_and_pv_work() {
    let f = Fixture::new();
    let bank = f.bank(cycle(), partition(), limits(2));
    let graph = f.graph(&bank);
    let feeds = BTreeMap::from([(port(0), f.stream(f.material(2, 3, 4), 38_000))]);
    let result = graph
        .run_interval(
            SimTimeNs(1),
            context(&f, 0, &feeds, &mut Meter(100)),
            &f.initial(2),
            &roster(&bank),
        )
        .unwrap();
    assert_eq!(result.products[&port(0)], f.at_state(f.material(0, 3, 4)));
    assert_eq!(result.products[&port(1)], f.at_state(f.material(0, 0, 0)));
    assert_eq!(result.state.holdups[&id()][0], f.stock(f.material(2, 0, 0)));
    assert_eq!(result.state.holdups[&id()][1], f.stock(f.material(0, 0, 0)));
    let energy = &result.receipt.energy;
    assert_eq!(energy.boundary_inlet_j, 38_000);
    assert_eq!(energy.boundary_outlet_j, 68_000);
    assert_eq!(energy.opening_holdup_j, 0);
    assert_eq!(energy.closing_holdup_j, 6_000);
    assert_eq!(energy.heat_into_plant_j, 38_000);
    assert_eq!(energy.shaft_work_by_plant_j, 2_000);
    assert_eq!(energy.residual_j, 0);
    assert_eq!(energy.cumulative_abs_residual_j, 0);
    assert!(result.units[&id()].sinks.is_empty());
    assert!(result.units[&id()].reaction_extents.is_empty());
}

#[test]
fn all_coke_atoms_ash_and_selected_traces_wait_until_cut_finishes() {
    let f = Fixture::new();
    let coke = StreamInventory::new(
        &f.layout,
        [(
            COKE,
            MaterialAmount::Attributed {
                bulk_umol: [2, 1, 1, 1, 1, 1, 1],
                ash_ug: 1,
            },
        )],
        [(TraceAccount::SodiumChloride, 7)],
    )
    .unwrap();
    let fluid = StreamInventory::new(
        &f.layout,
        [
            (
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: [3, 6, 1, 1, 0, 0, 0],
                    ash_ug: 0,
                },
            ),
            (
                HYDROGEN,
                MaterialAmount::Species {
                    umol: 4,
                    carry_nmol: -1,
                },
            ),
        ],
        [
            (TraceAccount::OrganicChlorine(OIL), 9),
            (TraceAccount::Silicon, 11),
        ],
    )
    .unwrap();
    let feed = StreamInventory::mix(&f.layout, &[coke.clone(), fluid.clone()]).unwrap();
    let bank = f.bank(cycle(), partition(), limits(2));
    let graph = f.graph(&bank);
    let mut sequence =
        FlowsheetSequence::new(&graph, &f.layout, &f.weights, SimTimeNs(0), f.initial(2), 0)
            .unwrap();
    let mut meter = Meter(100);
    let mut start = 0;
    // The offset drum reaches its own Cut end at 8; its empty opening stock
    // cannot manufacture a discharge from a cycle begun before this run.
    while start < 32 {
        let end = graph
            .next_interval_boundary(SimTimeNs(start), &roster(&bank), &mut meter)
            .unwrap()
            .unwrap()
            .0;
        let inventory = if start == 0 {
            feed.clone()
        } else {
            f.material(0, 0, 0)
        };
        let feeds = BTreeMap::from([(port(0), f.at_state(inventory))]);
        let step = sequence
            .advance(
                &graph,
                SimTimeNs(end),
                context(&f, start, &feeds, &mut meter),
                &roster(&bank),
            )
            .unwrap();
        assert_eq!(
            step.result.products[&port(0)].inventory,
            if start == 0 {
                fluid.clone()
            } else {
                f.material(0, 0, 0)
            }
        );
        assert_eq!(
            step.result.products[&port(1)].inventory,
            if end == 24 {
                coke.clone()
            } else {
                f.material(0, 0, 0)
            }
        );
        assert_eq!(
            sequence.state().holdups[&id()][0].inventory,
            if end < 24 {
                coke.clone()
            } else {
                f.material(0, 0, 0)
            }
        );
        assert_eq!(
            sequence.state().holdups[&id()][1].inventory,
            f.material(0, 0, 0)
        );
        assert_eq!(step.result.receipt.energy.residual_j, 0);
        start = end;
    }
    assert_eq!(
        sequence.totals().material.inflows,
        feed.elements(&f.layout).unwrap()
    );
    assert_eq!(
        sequence.totals().material.outflows,
        feed.elements(&f.layout).unwrap()
    );
    assert_eq!(
        sequence.totals().material.closing_holdup,
        ElementInventory::default()
    );
    assert_eq!(sequence.totals().energy.shaft_work_by_plant_j, 0);

    // Retaining the pseudo owner also retains its organic chlorine. The coke
    // attributed-lump slot cannot itself own organic chlorine in this basis.
    let all_heavy = f.bank(
        cycle(),
        CokePartition {
            components: vec![COKE, OIL],
            traces: partition().traces,
        },
        limits(2),
    );
    let output = all_heavy
        .evaluate_interval(
            SimTimeNs(0),
            SimTimeNs(1),
            &f.layout,
            &[f.at_state(feed)],
            &f.initial(2).holdups[&id()],
        )
        .unwrap();
    assert_eq!(
        output.closing_holdup[0].inventory.traces()[&TraceAccount::OrganicChlorine(OIL)],
        9
    );
    assert!(
        !output.outlets[0]
            .inventory
            .traces()
            .contains_key(&TraceAccount::OrganicChlorine(OIL))
    );
    assert_eq!(
        output.outlets[0].inventory.traces()[&TraceAccount::Silicon],
        11
    );
    assert_eq!(
        output.outlets[0].inventory.rows()[&HYDROGEN],
        MaterialAmount::Species {
            umol: 4,
            carry_nmol: -1
        }
    );
}

fn run_series(edges: &[i64]) -> (FlowsheetState, SequenceTotals) {
    let f = Fixture::new();
    let bank = f.bank(cycle(), partition(), limits(2));
    let graph = f.graph(&bank);
    let mut sequence =
        FlowsheetSequence::new(&graph, &f.layout, &f.weights, SimTimeNs(0), f.initial(2), 0)
            .unwrap();
    let mut meter = Meter(1_000);
    for endpoints in edges.windows(2) {
        let (start, end) = (endpoints[0], endpoints[1]);
        let amount = end - start;
        let feeds = BTreeMap::from([(
            port(0),
            f.stream(f.material(amount, amount, amount), 12_000 * amount),
        )]);
        let step = sequence
            .advance(
                &graph,
                SimTimeNs(end),
                context(&f, start, &feeds, &mut meter),
                &roster(&bank),
            )
            .unwrap();
        assert_eq!(step.result.receipt.energy.residual_j, 0);
        assert_eq!(
            step.result.products[&port(1)].inventory,
            f.material(if end == 24 { 16 } else { 0 }, 0, 0)
        );
    }
    (sequence.state().clone(), sequence.totals().clone())
}

#[test]
fn caller_refinement_preserves_integrated_delivery_storage_and_energy() {
    let required = [0, 1, 3, 4, 5, 8, 9, 10, 16, 17, 19, 20, 21, 24, 25, 26, 32];
    let refined: Vec<_> = (0..=32).collect();
    let whole = run_series(&required);
    assert_eq!(whole, run_series(&refined));
    let f = Fixture::new();
    assert_eq!(whole.0.holdups[&id()][0], f.stock(f.material(0, 0, 0)));
    assert_eq!(whole.0.holdups[&id()][1], f.stock(f.material(16, 0, 0)));
    assert_eq!(whole.1.energy.boundary_inlet_j, 384_000);
    assert_eq!(whole.1.energy.boundary_outlet_j, 704_000);
    assert_eq!(whole.1.energy.closing_holdup_j, 48_000);
    assert_eq!(whole.1.energy.heat_into_plant_j, 384_000);
    assert_eq!(whole.1.energy.shaft_work_by_plant_j, 16_000);
    assert_eq!(whole.1.energy.cumulative_abs_residual_j, 0);
}

#[test]
fn unavailable_pair_rejects_even_non_coke_feed_without_mutating_sequence() {
    let f = Fixture::new();
    let gap = DrumBankCycle::new(
        SimTimeNs(0),
        DrumTiming::new([4, 1, 1, 1, 1, 1, 1, 1, 1].map(SimDurationNs)).unwrap(),
        vec![SimDurationNs(0), SimDurationNs(6)],
    )
    .unwrap();
    let bank = f.bank(gap, partition(), limits(2));
    let graph = f.graph(&bank);
    let mut sequence =
        FlowsheetSequence::new(&graph, &f.layout, &f.weights, SimTimeNs(4), f.initial(2), 0)
            .unwrap();
    let before = sequence.clone();
    let feeds = BTreeMap::from([(port(0), f.at_state(f.material(0, 1, 1)))]);
    let error = sequence.advance(
        &graph,
        SimTimeNs(5),
        context(&f, 4, &feeds, &mut Meter(100)),
        &roster(&bank),
    );
    assert!(matches!(
        error,
        Err(AdvanceError::Run(RunError::Kernel {
            source: DrumBankError::NoFillingDrum { pair: 0 },
            ..
        }))
    ));
    assert_eq!(sequence, before);
    let feeds = BTreeMap::from([(port(0), f.at_state(f.material(0, 0, 0)))]);
    sequence
        .advance(
            &graph,
            SimTimeNs(5),
            context(&f, 4, &feeds, &mut Meter(100)),
            &roster(&bank),
        )
        .unwrap();
}

#[test]
fn inclusive_capacity_is_checked_for_opening_and_collected_coke() {
    let f = Fixture::new();
    let capacity = f
        .weights
        .mass_fg(&f.material(4, 0, 0).elements(&f.layout).unwrap())
        .unwrap();
    let mut envelope = limits(2);
    envelope.max_coke_mass_fg[0] = capacity;
    let bank = f.bank(cycle(), partition(), envelope);
    let empty = f.stock(f.material(0, 0, 0));
    // At t=1 the filling drum may legitimately contain an earlier receipt.
    let opening = [f.stock(f.material(5, 0, 0)), empty.clone()];
    let feed = f.at_state(f.material(0, 0, 0));
    assert!(
        matches!(bank.evaluate_interval(SimTimeNs(1), SimTimeNs(3), &f.layout, &[feed], &opening),
        Err(DrumBankError::Capacity { drum: 0, maximum_fg, .. }) if maximum_fg == capacity)
    );
    let opening = [f.stock(f.material(3, 0, 0)), empty];
    let feed = f.at_state(f.material(2, 0, 0));
    assert!(
        matches!(bank.evaluate_interval(SimTimeNs(1), SimTimeNs(3), &f.layout, &[feed], &opening),
        Err(DrumBankError::Capacity { drum: 0, maximum_fg, .. }) if maximum_fg == capacity)
    );
    let feed = f.at_state(f.material(1, 0, 0));
    let output = bank
        .evaluate_interval(SimTimeNs(1), SimTimeNs(3), &f.layout, &[feed], &opening)
        .unwrap();
    assert_eq!(output.closing_holdup[0], f.stock(f.material(4, 0, 0)));
    // The drum is full.
    let coke = output.limits.iter().find(|one| one.name == "drum-coke");
    let coke = coke.expect("the filling drum tells of its coke");
    assert_eq!((coke.value(), coke.room()), (capacity as f64 / 1e18, 0.0));
}

#[test]
fn malformed_opening_stocks_and_post_cut_resurrection_are_refused() {
    let f = Fixture::new();
    let bank = f.bank(cycle(), partition(), limits(2));
    let feeds = [f.at_state(f.material(0, 0, 0))];
    let vacant = f.stock(f.material(0, 0, 0));
    let mut poisoned = f.stock(f.material(1, 0, 0));
    poisoned.energy = vacant.energy;
    assert!(matches!(
        bank.evaluate_interval(
            SimTimeNs(1),
            SimTimeNs(3),
            &f.layout,
            &feeds,
            &[poisoned, vacant.clone()]
        ),
        Err(DrumBankError::OpeningEnergy { drum: 0 })
    ));
    assert!(matches!(
        bank.evaluate_interval(
            SimTimeNs(1),
            SimTimeNs(3),
            &f.layout,
            &feeds,
            &[f.stock(f.material(0, 1, 0)), vacant.clone()]
        ),
        Err(DrumBankError::OpeningNonCoke { drum: 0 })
    ));
    // Exact Fill start, Head, Test and WarmUp all follow a completed cut.
    for (start, end) in [(0, 1), (24, 25), (25, 26), (26, 32), (32, 33)] {
        assert!(matches!(
            bank.evaluate_interval(
                SimTimeNs(start),
                SimTimeNs(end),
                &f.layout,
                &feeds,
                &[f.stock(f.material(1, 0, 0)), vacant.clone()]
            ),
            Err(DrumBankError::StockAfterCut { drum: 0 })
        ));
    }
    let phantom = CokerDrumBank::new(
        &f.layout,
        &f.weights,
        f.card("phantom-caloric"),
        cycle(),
        partition(),
        limits(2),
        |_: &StreamInventory| Ok::<_, ()>((total(f.reference, 1), 0)),
    )
    .unwrap();
    assert!(matches!(
        phantom.evaluate_interval(
            SimTimeNs(0),
            SimTimeNs(1),
            &f.layout,
            &feeds,
            &[vacant.clone(), vacant]
        ),
        Err(DrumBankError::EnergyOnEmptyStock)
    ));
}

#[test]
fn missing_or_crossed_edges_and_excess_heat_refuse_before_publishing() {
    let f = Fixture::new();
    let bank = f.bank(cycle(), partition(), limits(2));
    let graph = f.graph(&bank);
    let opening = f.initial(2);
    let feeds = BTreeMap::from([(port(0), f.stream(f.material(1, 0, 0), 2_000))]);
    assert!(matches!(
        graph.run(
            context(&f, 0, &feeds, &mut Meter(100)),
            &opening,
            &roster(&bank)
        ),
        Err(RunError::Kernel {
            source: DrumBankError::MissingInterval,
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
    assert!(matches!(
        sequence.advance(
            &graph,
            SimTimeNs(3),
            context(&f, 0, &feeds, &mut Meter(100)),
            &roster(&bank)
        ),
        Err(AdvanceError::Run(RunError::Kernel {
            source: DrumBankError::Cycle(CycleError::CrossedBoundary { at: SimTimeNs(1) }),
            ..
        }))
    ));
    assert_eq!(sequence, before);
    for (maximum, accepted) in [(1_999, false), (2_000, true)] {
        let mut envelope = limits(2);
        envelope.heat_duty_j = [0, maximum];
        let bank = f.bank(cycle(), partition(), envelope);
        let output = bank.evaluate_interval(
            SimTimeNs(0),
            SimTimeNs(1),
            &f.layout,
            &[feeds[&port(0)].clone()],
            &opening.holdups[&id()],
        );
        if accepted {
            assert_eq!(output.unwrap().heat_into_unit_j, 2_000);
        } else {
            assert!(matches!(
                output,
                Err(DrumBankError::DutyOutsideRange {
                    required_j: 2_000,
                    ..
                })
            ));
        }
    }
}

#[test]
fn timing_partition_and_limits_are_pinned_before_boundary_discovery_or_execution() {
    let f = Fixture::new();
    let baseline = f.bank(cycle(), partition(), limits(2));
    let graph = f.graph(&baseline);
    let mut changed_capacity = limits(2);
    changed_capacity.max_coke_mass_fg[0] -= 1;
    let mut changed_heat = limits(2);
    changed_heat.heat_duty_j[1] -= 1;
    let configurations = [
        (
            DrumBankCycle::new(SimTimeNs(1), timing(), cycle().offsets().to_vec()).unwrap(),
            partition(),
            limits(2),
        ),
        (
            DrumBankCycle::new(
                SimTimeNs(0),
                timing(),
                vec![SimDurationNs(16), SimDurationNs(0)],
            )
            .unwrap(),
            partition(),
            limits(2),
        ),
        (
            DrumBankCycle::new(
                SimTimeNs(0),
                DrumTiming::new([16, 1, 2, 1, 1, 2, 2, 1, 6].map(SimDurationNs)).unwrap(),
                cycle().offsets().to_vec(),
            )
            .unwrap(),
            partition(),
            limits(2),
        ),
        (
            cycle(),
            CokePartition {
                components: vec![OIL],
                traces: partition().traces,
            },
            limits(2),
        ),
        (
            cycle(),
            CokePartition {
                components: vec![COKE],
                traces: vec![TraceAccount::Silicon],
            },
            limits(2),
        ),
        (cycle(), partition(), changed_capacity),
        (cycle(), partition(), changed_heat),
    ];
    let feeds = BTreeMap::from([(port(0), f.at_state(f.material(1, 1, 0)))]);
    for (cycle, partition, limits) in configurations {
        let changed = f.bank(cycle, partition, limits);
        assert_ne!(baseline.spec(), changed.spec());
        assert!(
            matches!(graph.next_interval_boundary(SimTimeNs(0), &roster(&changed), &mut Meter(100)),
            Err(RunError::KernelPinMismatch(unit)) if unit == id())
        );
        assert!(
            matches!(graph.run_interval(SimTimeNs(1), context(&f, 0, &feeds, &mut Meter(100)),
            &f.initial(2), &roster(&changed)), Err(RunError::KernelPinMismatch(unit)) if unit == id())
        );
    }
    // Input identity changes actual material, without changing the model card.
    let one = baseline
        .evaluate_interval(
            SimTimeNs(0),
            SimTimeNs(1),
            &f.layout,
            &[f.at_state(f.material(1, 0, 0))],
            &f.initial(2).holdups[&id()],
        )
        .unwrap();
    let two = baseline
        .evaluate_interval(
            SimTimeNs(0),
            SimTimeNs(1),
            &f.layout,
            &[f.at_state(f.material(2, 0, 0))],
            &f.initial(2).holdups[&id()],
        )
        .unwrap();
    assert_ne!(one.closing_holdup[0], two.closing_holdup[0]);
}

fn service(kind: UtilityKind, maximum_j: i128) -> UtilityCapacity {
    UtilityCapacity {
        passport: PassportId::parse(&format!("PP-SITE-000001-UTIL-1-{kind:?}")).unwrap(),
        kind,
        units: vec![id()],
        maximum_j,
    }
}

#[test]
fn opposing_pair_heat_and_simultaneous_fill_cut_work_keep_both_gross_directions() {
    let f = Fixture::new();
    let two_pairs = DrumBankCycle::new(
        SimTimeNs(0),
        timing(),
        [0, 16, 0, 16].map(SimDurationNs).to_vec(),
    )
    .unwrap();
    let bank = f.bank(two_pairs, partition(), limits(4));
    let graph = f.graph(&bank);
    let opening = f.initial(4);
    let feeds = BTreeMap::from([
        (port(0), f.stream(f.material(0, 1, 0), 11_900)),
        (port(1), f.stream(f.material(0, 1, 0), 12_100)),
    ]);
    let result = graph
        .run_interval(
            SimTimeNs(1),
            context(&f, 0, &feeds, &mut Meter(100)),
            &opening,
            &roster(&bank),
        )
        .unwrap();
    assert_eq!(result.receipt.energy.heat_into_plant_j, 0);
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(
        result.receipt.unit_utilities[&id()],
        UnitUtilityDemand {
            heating_j: 100,
            cooling_j: 100,
            ..Default::default()
        }
    );
    for kind in [UtilityKind::Heating, UtilityKind::Cooling] {
        let constrained = graph
            .clone()
            .with_utility_capacities(vec![service(kind, 99)])
            .unwrap();
        assert!(
            matches!(constrained.run_interval(SimTimeNs(1), context(&f, 0, &feeds, &mut Meter(100)), &opening, &roster(&bank)),
            Err(RunError::UtilityCapacity { kind: actual, used_j: 100, maximum_j: 99, .. }) if actual == kind)
        );
    }

    let bank = f.bank(cycle(), partition(), limits(2));
    let graph = f.graph(&bank);
    let mut opening = f.initial(2);
    opening.holdups.get_mut(&id()).unwrap()[1] = f.stock(f.material(1, 0, 0));
    let feeds = BTreeMap::from([(port(0), f.at_state(f.material(1, 0, 0)))]);
    let result = graph
        .run_interval(
            SimTimeNs(8),
            context(&f, 7, &feeds, &mut Meter(100)),
            &opening,
            &roster(&bank),
        )
        .unwrap();
    assert_eq!(result.products[&port(1)], f.at_state(f.material(1, 0, 0)));
    assert_eq!(result.receipt.energy.shaft_work_by_plant_j, 0);
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(
        result.receipt.unit_utilities[&id()],
        UnitUtilityDemand {
            shaft_work_input_j: 1_000,
            shaft_work_output_j: 1_000,
            ..Default::default()
        }
    );
    for kind in [UtilityKind::ShaftWorkInput, UtilityKind::ShaftWorkOutput] {
        let constrained = graph
            .clone()
            .with_utility_capacities(vec![service(kind, 999)])
            .unwrap();
        assert!(
            matches!(constrained.run_interval(SimTimeNs(8), context(&f, 7, &feeds, &mut Meter(100)), &opening, &roster(&bank)),
            Err(RunError::UtilityCapacity { kind: actual, used_j: 1_000, maximum_j: 999, .. }) if actual == kind)
        );
    }
}
