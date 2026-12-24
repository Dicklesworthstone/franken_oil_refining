//! Whole-world period witnesses use independently counted water, carbon, salt
//! and ash. They exercise accepted physical transactions, not injected totals.
use forl_clock::{
    ClockSet, EventKey, PriorityClass, PriorityOrder, ScheduledEvent, StableId, WithinClass,
};
use forl_flowsheet::network::*;
use forl_flowsheet::settlement::PlantEnergyBudget;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Link, Port, UnitNode,
};
use forl_tankage::{
    DrawFraction, MassEnvelope, OriginPolicy, SegClassId, SegregationRegistry, Tank, TankContents,
    TankError, TankFarm, TankId, TankSeed, TankService, TankSpec,
};
use forl_world::scheduling::{
    AdvanceBudget, AdvanceError, EventOutcome, OperationalDriver, OperationalEffect,
    OperationalSimulation,
};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryError, BoundaryOperation,
    BoundaryResult, IntervalOperation, OperationalState, PeriodAccountingError, PeriodContext,
    PeriodEnergyScope, PhysicalAccountingStart, PhysicalCloseOperation, PhysicalPeriodReceipt,
    ProductDestination, ProductRoute, SettlementContext, SettlementError, SettlementResult,
    TankArrival, TankCharge,
};
use std::collections::BTreeMap;

mod records;

const WATER: ComponentIx = ComponentIx(0);
const CARBON: ComponentIx = ComponentIx(1);
const MAX_MASS: u128 = 1_000_000_000_000_000;

fn digest(label: &str) -> Digest32 { Digest32::of("world-period-fixture", label.as_bytes()) }
fn name(label: &str) -> ReferenceKind { ReferenceKind::parse(label).unwrap() }
fn tank(number: u8) -> TankId { TankId::parse(&format!("period/TK-{number}")).unwrap() }
fn class() -> SegClassId { SegClassId::parse("fixture").unwrap() }
fn unit() -> UnitId { UnitId::parse("period/UNIT-1").unwrap() }
fn port(index: usize) -> Port { Port::new(unit(), index) }

#[derive(Clone, Copy, Debug, Default)]
struct Batch {
    water_nmol: i64,
    carbon_umol: i64,
    salt_nmol: i64,
    ash_ug: i64,
}

const fn batch(water_nmol: i64, carbon_umol: i64, salt_nmol: i64, ash_ug: i64) -> Batch {
    Batch { water_nmol, carbon_umol, salt_nmol, ash_ug }
}

// Independent formula projection: this oracle never calls inventory.elements,
// AtomicWeights::mass_fg, the allocator, or the period accumulation helpers.
fn elements(amount: Batch) -> ElementInventory {
    let mut result = ElementInventory::default();
    result.atoms_nmol[1] = 2 * i128::from(amount.water_nmol);
    result.atoms_nmol[6] = 1000 * i128::from(amount.carbon_umol);
    result.atoms_nmol[8] = i128::from(amount.water_nmol);
    result.atoms_nmol[11] = i128::from(amount.salt_nmol);
    result.atoms_nmol[17] = i128::from(amount.salt_nmol);
    result.ash_ug = i128::from(amount.ash_ug);
    result
}

fn mass_fg(amount: Batch) -> i128 {
    i128::from(amount.water_nmol) * 18_000_000
        + i128::from(amount.carbon_umol) * 12_000_000_000
        + i128::from(amount.salt_nmol) * 58_000_000
        + i128::from(amount.ash_ug) * 1_000_000_000
}

fn assert_material(receipt: &PhysicalPeriodReceipt, expected: [Batch; 5]) {
    let actual = receipt.material();
    for (actual, expected) in [
        &actual.opening, &actual.imports, &actual.exports, &actual.sinks, &actual.closing,
    ].into_iter().zip(expected) {
        assert_eq!(actual, &elements(expected));
    }
    let mass = receipt.mass();
    assert_eq!([
        mass.opening_fg, mass.imports_fg, mass.exports_fg, mass.sinks_fg, mass.closing_fg,
    ], expected.map(mass_fg));
    assert_eq!(receipt.energy_scope(), PeriodEnergyScope::ProcessOnly);
    assert_eq!(receipt.process_energy().residual_j, 0);
}

#[derive(Clone, Copy)]
enum Mode { Transfer, Delay, Sink, Recycle }

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::Transfer => "transfer", Self::Delay => "delay", Self::Sink => "sink",
            Self::Recycle => "recycle",
        }
    }
}

struct Kernel { spec: KernelSpec, mode: Mode }

impl UnitKernel for Kernel {
    type Error = NetworkKernelError;
    fn spec(&self) -> &KernelSpec { &self.spec }
    fn evaluate(
        &self, layout: &ComponentLayout, inputs: &[ProcessStream], opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        let reference = self.spec.card.reference();
        match self.mode {
            Mode::Transfer => Ok(KernelOutput::transfer(inputs.to_vec())),
            Mode::Delay => {
                let mut output = KernelOutput::transfer(vec![ProcessStream {
                    inventory: opening[0].inventory.clone(),
                    enthalpy: energy(reference, opening[0].stored_energy_on(reference).unwrap()),
                }]);
                output.closing_holdup.push(ProcessHoldup {
                    inventory: inputs[0].inventory.clone(),
                    energy: StoredInternalEnergy::from_total_enthalpy(inputs[0].enthalpy, 0).unwrap(),
                });
                Ok(output)
            }
            Mode::Sink => {
                let mut output = KernelOutput::transfer(vec![ProcessStream {
                    inventory: StreamInventory::new(layout, [], []).unwrap(),
                    enthalpy: energy(reference, 0),
                }]);
                output.sinks.push(inputs[0].clone());
                Ok(output)
            }
            Mode::Recycle => {
                let mixed = Mixer::new(self.spec.card.clone(), 2).unwrap()
                    .evaluate(layout, inputs, &[])?;
                ExactSplitter::new(self.spec.card.clone(), vec![1, 1]).unwrap()
                    .evaluate(layout, &mixed.outlets, &[])
            }
        }
    }
}

fn energy(reference: EnthalpyReferenceId, joules: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference, joules),
        SensibleEnthalpy::on_reference(reference, 0),
        ResidualEnthalpy::on_reference(reference, 0), reference,
    ).unwrap()
}

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, work: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(work.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits { WorkUnits(self.0) }
}

enum Feed { Tank(u8), External(ProcessStream) }

struct Fixture { layout: ComponentLayout, weights: AtomicWeights, reference: EnthalpyReferenceId }

impl Fixture {
    fn new() -> Self {
        let revision = DependencyRef { kind: name("synthetic"), digest: digest("layout") };
        let layout = ComponentLayout::new(revision.clone(), vec![
            (WATER, ComponentKind::DefinedSpecies {
                species: SpeciesToken::parse("H2O").unwrap(), atoms: vec![(1, 2), (8, 1)].into(),
                standard_state: name("liquid"),
            }),
            (CARBON, ComponentKind::Pseudocomponent {
                cut: name("carbon-and-ash"), characterization: revision,
            }),
        ]).unwrap();
        let weights = AtomicWeights::new(digest("weights"), &[
            (1, 1_000_000), (6, 12_000_000), (8, 16_000_000),
            (11, 23_000_000), (17, 35_000_000),
        ]).unwrap();
        Self { layout, weights, reference: EnthalpyReferenceId(digest("reference")) }
    }

    fn inventory(&self, amount: Batch) -> StreamInventory {
        StreamInventory::new(&self.layout, [
            (WATER, MaterialAmount::Species {
                umol: amount.water_nmol / 1000, carry_nmol: (amount.water_nmol % 1000) as i16,
            }),
            (CARBON, MaterialAmount::Attributed {
                bulk_umol: [amount.carbon_umol, 0, 0, 0, 0, 0, 0], ash_ug: amount.ash_ug,
            }),
        ], [(TraceAccount::SodiumChloride, amount.salt_nmol)]).unwrap()
    }

    fn stream(&self, amount: Batch, joules: i64) -> ProcessStream {
        ProcessStream { inventory: self.inventory(amount), enthalpy: energy(self.reference, joules) }
    }

    fn kernel(&self, mode: Mode) -> Kernel {
        let card = EnergyCard::new(UnitCardRef {
            id: UnitCardId::parse(&format!("card:period:l0:{}@0.1.0", mode.name())).unwrap(),
            digest: digest(mode.name()),
        }, self.reference, 0).unwrap();
        Kernel { mode, spec: KernelSpec {
            card, rung: Rung::L0,
            inlet_count: if matches!(mode, Mode::Recycle) { 2 } else { 1 },
            outlet_count: if matches!(mode, Mode::Recycle) { 2 } else { 1 },
            holdup_count: usize::from(matches!(mode, Mode::Delay)),
            sink_count: usize::from(matches!(mode, Mode::Sink)),
        } }
    }

    fn graph(&self, mode: Mode) -> FlowsheetGraph {
        let kernel = self.kernel(mode);
        FlowsheetGraph::new(GraphSpec {
            site: UnitId::parse("period/SITE-1").unwrap(), reference: self.reference,
            closure_card: kernel.spec.card.unit_card().clone(),
            units: vec![UnitNode { id: unit(), spec: kernel.spec, max_feed_mass_fg: None }],
            links: if matches!(mode, Mode::Recycle) {
                vec![Link { outlet: port(1), inlet: port(1), tear: true }]
            } else { vec![] },
            feeds: vec![port(0)], products: vec![port(0)],
        }).unwrap()
    }

    fn state(&self, mode: Mode, opening: Batch, physical: FlowsheetState) -> OperationalState<'_> {
        self.state_with_capacity(mode, opening, physical, MAX_MASS)
    }

    fn state_with_capacity(
        &self, mode: Mode, opening: Batch, physical: FlowsheetState, last_capacity: u128,
    ) -> OperationalState<'_> {
        let seeds = (1..=4).map(|number| TankSeed {
            spec: TankSpec {
                id: tank(number), service: TankService::Intermediate, segregation: class(),
                envelope: MassEnvelope { heel_fg: 0, minimum_stock_fg: 0,
                    maximum_fg: if number == 4 { last_capacity } else { MAX_MASS } },
            },
            contents: TankContents::plain(self.inventory(if number == 1 { opening } else { Batch::default() })),
        }).collect();
        let farm = TankFarm::new(&self.layout, &self.weights,
            SegregationRegistry::new(vec![class()], vec![(class(), class())]).unwrap(),
            OriginPolicy { retention_numerator: 1, retention_denominator: 100, max_entries: 8 }, seeds,
        ).unwrap();
        let process = FlowsheetSequence::new(&self.graph(mode), &self.layout, &self.weights,
            SimTimeNs(0), physical, 0).unwrap();
        OperationalState::new(farm, process).unwrap()
    }

    fn context(&self) -> PeriodContext<'_> {
        PeriodContext { layout: &self.layout, weights: &self.weights }
    }

    fn begin(&self, state: &mut OperationalState<'_>) -> PhysicalAccountingStart {
        let head = state.head();
        state.begin_physical_accounting(self.context(), head).unwrap()
    }

    fn close(&self, state: &mut OperationalState<'_>, label: &str) -> PhysicalPeriodReceipt {
        let operation = close_request(state, label);
        state.close_physical_period(self.context(), operation).unwrap()
    }

    fn boundary(
        &self, state: &mut OperationalState<'_>, mode: Mode, request: BoundaryOperation,
    ) -> Result<BoundaryResult, BoundaryError> {
        state.settle_boundary(BoundaryContext {
            graph: &self.graph(mode), layout: &self.layout, weights: &self.weights,
        }, request)
    }

    fn arrival(&self, label: &str, destination: u8, amount: Batch) -> TankArrival {
        TankArrival { id: name(label), tank: tank(destination), segregation: class(),
            contents: TankContents::plain(self.inventory(amount)) }
    }

    #[allow(clippy::too_many_arguments)]
    fn run(
        &self, state: &mut OperationalState<'_>, mode: Mode, end: i64, feed: Feed,
        destination: ProductDestination, meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, SettlementError<NetworkKernelError>> {
        let graph = self.graph(mode);
        let kernel = self.kernel(mode);
        let kernels = BTreeMap::from([(unit(), &kernel as &dyn UnitKernel<Error = NetworkKernelError>)]);
        let (charges, external_feeds) = match feed {
            Feed::Tank(source) => (vec![TankCharge { feed: port(0), tank: tank(source),
                fraction: DrawFraction::new(1, 0).unwrap(), required_spec: None }], BTreeMap::new()),
            Feed::External(stream) => (vec![], BTreeMap::from([(port(0), stream)])),
        };
        let start = state.now();
        let opening = state.process().tears.clone();
        let result = state.settle(SettlementContext {
            graph: &graph, layout: &self.layout, weights: &self.weights, max_passes: 20, meter,
            energy_budget: PlantEnergyBudget { max_abs_residual_j: 0, max_cumulative_abs_residual_j: 0 },
        }, IntervalOperation {
            start, end: SimTimeNs(end), enthalpy_model: digest("zero-charge-enthalpy"), charges,
            external_feeds, product_routes: vec![ProductRoute { product: port(0), destination }],
        }, &kernels, |_, _| Ok(energy(self.reference, 0)))?;
        assert_eq!(result.flowsheet.receipt.digest(), records::step(&result.flowsheet, &opening, 20, self.reference));
        assert_eq!(result.receipt.digest(), records::interval(&result, self.reference));
        Ok(result)
    }

    fn idle(&self, state: &mut OperationalState<'_>, end: i64) {
        self.run(state, Mode::Transfer, end, Feed::External(self.stream(Batch::default(), 0)),
            ProductDestination::Export, &mut Meter(100)).unwrap();
    }

    fn holdup(&self, amount: Batch, joules: i64) -> FlowsheetState {
        FlowsheetState { holdups: BTreeMap::from([(unit(), vec![ProcessHoldup {
            inventory: self.inventory(amount),
            energy: StoredInternalEnergy::from_total_enthalpy(energy(self.reference, joules), 0).unwrap(),
        }])]), tears: BTreeMap::new() }
    }
}

fn destination(number: u8) -> ProductDestination {
    ProductDestination::Tank { tank: tank(number), segregation: class() }
}

fn boundary_request(state: &OperationalState<'_>) -> BoundaryOperation {
    BoundaryOperation { at: state.now(), expected_head: state.head(), receipts: vec![], draws: vec![] }
}

fn draw(label: &str, source: u8, destination: BoundaryDestination) -> BoundaryDraw {
    BoundaryDraw { id: name(label), source: tank(source), fraction: DrawFraction::new(1, 0).unwrap(),
        required_spec: None, destination }
}

fn close_request(state: &OperationalState<'_>, label: &str) -> PhysicalCloseOperation {
    PhysicalCloseOperation { at: state.now(), expected_head: state.head(), period_id: name(label) }
}

type Checkpoint = (Digest32, Digest32, Option<Digest32>, FlowsheetSequence, BTreeMap<TankId, Tank>);
fn snapshot(state: &OperationalState<'_>) -> Checkpoint {
    (state.digest(), state.head(), state.physical_accounting_digest(),
        state.process_sequence().clone(), state.farm().tanks().clone())
}

#[test]
fn real_world_crossings_exclude_charges_rundowns_and_internal_transfers() {
    let f = Fixture::new();
    let opening = batch(12_000, 4, 2, 6);
    let cargo = batch(3_001, 2, 1, 3);
    let direct_feed = batch(5_002, 3, 4, 1);
    let mut state = f.state(Mode::Transfer, opening, FlowsheetState::default());
    let physical = snapshot(&state);
    let start = f.begin(&mut state);
    assert_eq!(start.opening(), &elements(opening));
    assert_eq!(start.previous(), physical.1);
    assert_eq!(start.before_state(), physical.0);
    assert_eq!(start.after_state(), state.digest());
    assert_eq!(state.head(), start.digest());
    assert_eq!(state.process_sequence(), &physical.3);
    assert_eq!(state.farm().tanks(), &physical.4);

    let mut request = boundary_request(&state);
    request.receipts.push(f.arrival("initial-cargo", 2, cargo));
    f.boundary(&mut state, Mode::Transfer, request).unwrap();
    f.run(&mut state, Mode::Transfer, 10, Feed::Tank(1), destination(3), &mut Meter(100)).unwrap();
    let mut request = boundary_request(&state);
    request.draws.push(draw("internal-transfer", 3, BoundaryDestination::Tank(tank(2))));
    f.boundary(&mut state, Mode::Transfer, request).unwrap();
    let mut request = boundary_request(&state);
    request.draws.push(draw("physical-lift", 2, BoundaryDestination::Export));
    f.boundary(&mut state, Mode::Transfer, request).unwrap();
    f.run(&mut state, Mode::Transfer, 20, Feed::External(f.stream(direct_feed, 17)),
        ProductDestination::Export, &mut Meter(100)).unwrap();

    let before_close = snapshot(&state);
    let receipt = f.close(&mut state, "P1");
    assert_material(&receipt, [opening, batch(8_003, 5, 5, 4), batch(20_003, 9, 7, 10),
        Batch::default(), Batch::default()]);
    assert_eq!((receipt.start(), receipt.end(), receipt.index()), (SimTimeNs(0), SimTimeNs(20), 1));
    assert_eq!(receipt.opening_head(), start.digest());
    assert_eq!(receipt.previous(), before_close.1);
    assert_eq!(receipt.before_state(), before_close.0);
    assert_eq!(receipt.after_state(), state.digest());
    assert_eq!(receipt.digest(), state.head());
    assert_eq!(receipt.settled_intervals(), 2);
    assert_eq!(receipt.logistics_transactions(), 3);
    assert_eq!(receipt.process_energy().boundary_inlet_j, 17);
    assert_eq!(receipt.process_energy().boundary_outlet_j, 17);
    assert_eq!(state.process_sequence(), &before_close.3);
    assert_eq!(state.farm().tanks(), &before_close.4);
    assert_ne!(state.physical_accounting_digest(), before_close.2);
}

#[test]
fn declared_process_sinks_remain_separate_from_product_exports() {
    let f = Fixture::new();
    let opening = batch(1_000, 2, 1, 4);
    let inflow = batch(3_001, 1, 3, 2);
    let mut state = f.state(Mode::Sink, opening, FlowsheetState::default());
    f.begin(&mut state);
    f.run(&mut state, Mode::Sink, 10, Feed::External(f.stream(inflow, 15)),
        ProductDestination::Export, &mut Meter(100)).unwrap();
    let receipt = f.close(&mut state, "sink-period");
    assert_material(&receipt, [opening, inflow, Batch::default(), inflow, opening]);
    assert_eq!(receipt.process_energy().boundary_inlet_j, 15);
    assert_eq!(receipt.process_energy().boundary_sink_j, 15);
    assert_eq!(receipt.process_energy().boundary_outlet_j, 0);
}

#[test]
fn physical_process_holdups_and_their_energy_telescope_between_periods() {
    let f = Fixture::new();
    let mut state = f.state(Mode::Delay, batch(1_000, 0, 0, 0),
        f.holdup(batch(2_000, 0, 0, 0), 20));
    f.begin(&mut state);
    f.run(&mut state, Mode::Delay, 3, Feed::External(f.stream(batch(5_000, 0, 0, 0), 50)),
        ProductDestination::Export, &mut Meter(100)).unwrap();
    let first = f.close(&mut state, "held-first");
    assert_material(&first, [batch(3_000, 0, 0, 0), batch(5_000, 0, 0, 0),
        batch(2_000, 0, 0, 0), Batch::default(), batch(6_000, 0, 0, 0)]);
    assert_eq!((first.process_energy().opening_holdup_j, first.process_energy().closing_holdup_j), (20, 50));
    assert_eq!((first.process_energy().boundary_inlet_j, first.process_energy().boundary_outlet_j), (50, 20));

    f.run(&mut state, Mode::Delay, 20, Feed::External(f.stream(batch(11_000, 0, 0, 0), 110)),
        ProductDestination::Export, &mut Meter(100)).unwrap();
    let second = f.close(&mut state, "held-second");
    assert_material(&second, [batch(6_000, 0, 0, 0), batch(11_000, 0, 0, 0),
        batch(5_000, 0, 0, 0), Batch::default(), batch(12_000, 0, 0, 0)]);
    assert_eq!((second.start(), second.end(), second.index()), (SimTimeNs(3), SimTimeNs(20), 2));
    assert_eq!(second.opening_head(), first.digest());
    assert_eq!(second.material().opening, first.material().closing);
    assert_eq!((second.process_energy().opening_holdup_j, second.process_energy().closing_holdup_j), (50, 110));
    assert_eq!((second.process_energy().boundary_inlet_j, second.process_energy().boundary_outlet_j), (110, 50));
    assert_eq!(first.settled_intervals(), 1);
    assert_eq!(second.settled_intervals(), 1);
}

#[test]
fn attachment_starts_from_current_stock_and_excludes_historical_process_throughput() {
    let f = Fixture::new();
    let mut prior = f.state(Mode::Delay, batch(1_000, 0, 0, 0),
        f.holdup(batch(2_000, 0, 0, 0), 20));
    f.run(&mut prior, Mode::Delay, 3, Feed::External(f.stream(batch(5_000, 0, 0, 0), 50)),
        ProductDestination::Export, &mut Meter(100)).unwrap();
    assert_eq!(prior.physical_accounting_digest(), None);
    let mut state = OperationalState::new(prior.farm().clone(), prior.process_sequence().clone()).unwrap();
    let start = f.begin(&mut state);
    assert_eq!(start.at(), SimTimeNs(3));
    assert_eq!(start.opening(), &elements(batch(6_000, 0, 0, 0)));
    f.run(&mut state, Mode::Delay, 20, Feed::External(f.stream(batch(11_000, 0, 0, 0), 110)),
        ProductDestination::Export, &mut Meter(100)).unwrap();
    let receipt = f.close(&mut state, "attached");
    assert_material(&receipt, [batch(6_000, 0, 0, 0), batch(11_000, 0, 0, 0),
        batch(5_000, 0, 0, 0), Batch::default(), batch(12_000, 0, 0, 0)]);
    assert_eq!(receipt.start(), SimTimeNs(3));
    assert_eq!(receipt.settled_intervals(), 1);
    assert_eq!(state.process_sequence().steps(), 2);
    assert_eq!((receipt.process_energy().boundary_inlet_j, receipt.process_energy().boundary_outlet_j), (110, 50));
    assert_eq!(receipt.process_energy().opening_holdup_j, 50);
}

#[test]
fn numerical_recycle_guesses_never_become_opening_or_closing_physical_stock() {
    let f = Fixture::new();
    let opening = batch(1_000, 0, 0, 0);
    let circulating = batch(4_000, 0, 0, 0);
    let physical = FlowsheetState { holdups: BTreeMap::new(),
        tears: BTreeMap::from([(port(1), f.stream(circulating, 0))]) };
    let mut state = f.state(Mode::Recycle, opening, physical);
    let start = f.begin(&mut state);
    assert_eq!(start.opening(), &elements(opening));
    f.run(&mut state, Mode::Recycle, 10, Feed::External(f.stream(circulating, 0)),
        ProductDestination::Export, &mut Meter(100)).unwrap();
    let receipt = f.close(&mut state, "recycle");
    assert_material(&receipt, [opening, circulating, circulating, Batch::default(), opening]);
    assert!(!state.process().tears.is_empty());
}

/// A recycle that starts away from its solution. `run` holds the record of the step, which has both the guess and what was accepted.
#[test]
fn a_step_records_the_guess_of_a_recycle_and_what_it_accepted() {
    let f = Fixture::new();
    let guess = f.stream(batch(5_000, 0, 0, 0), 0);
    let physical = FlowsheetState { holdups: BTreeMap::new(), tears: BTreeMap::from([(port(1), guess.clone())]) };
    let mut state = f.state(Mode::Recycle, Batch::default(), physical);
    let result = f.run(&mut state, Mode::Recycle, 10, Feed::External(f.stream(batch(4_000, 0, 0, 0), 0)),
        ProductDestination::Export, &mut Meter(100)).unwrap();
    assert!((2..20).contains(&result.flowsheet.receipt.passes));
    assert_ne!(state.process().tears[&port(1)].inventory, guess.inventory);
}

#[test]
fn one_or_two_closes_count_last_interval_once_and_midnight_cargo_in_next_period() {
    let f = Fixture::new();
    let mut whole = f.state(Mode::Transfer, Batch::default(), FlowsheetState::default());
    f.begin(&mut whole);
    let mut split = whole.clone();
    for state in [&mut whole, &mut split] {
        f.run(state, Mode::Transfer, 10, Feed::External(f.stream(batch(100_000, 0, 0, 0), 0)),
            destination(2), &mut Meter(100)).unwrap();
    }
    let first = f.close(&mut split, "before-midnight");
    assert_material(&first, [Batch::default(), batch(100_000, 0, 0, 0), Batch::default(),
        Batch::default(), batch(100_000, 0, 0, 0)]);
    assert_eq!(first.logistics_transactions(), 0);
    for (index, state) in [&mut whole, &mut split].into_iter().enumerate() {
        let mut request = boundary_request(state);
        request.receipts.push(f.arrival("midnight-cargo", 2, batch(7_000, 0, 0, 0)));
        f.boundary(state, Mode::Transfer, request).unwrap();
        let accepted = snapshot(state);
        let premature = close_request(state, "misordered-close");
        let error = state.close_physical_period(f.context(), premature).unwrap_err();
        if index == 0 {
            assert_eq!(error, PeriodAccountingError::LateClose { at: SimTimeNs(10) });
        } else {
            assert_eq!(error, PeriodAccountingError::InvalidPeriod { start: SimTimeNs(10), end: SimTimeNs(10) });
        }
        assert_eq!(snapshot(state), accepted);
        f.idle(state, 20);
    }
    let second = f.close(&mut split, "after-midnight");
    let complete = f.close(&mut whole, "whole-horizon");
    assert_material(&second, [batch(100_000, 0, 0, 0), batch(7_000, 0, 0, 0),
        Batch::default(), Batch::default(), batch(107_000, 0, 0, 0)]);
    assert_material(&complete, [Batch::default(), batch(107_000, 0, 0, 0),
        Batch::default(), Batch::default(), batch(107_000, 0, 0, 0)]);
    assert_eq!(first.material().closing, second.material().opening);
    assert_eq!(complete.material().closing, second.material().closing);
    assert_eq!(complete.mass().imports_fg, first.mass().imports_fg + second.mass().imports_fg);
    assert_eq!(complete.settled_intervals(), first.settled_intervals() + second.settled_intervals());
    assert_eq!(second.logistics_transactions(), 1);
    assert_eq!(whole.farm().tanks(), split.farm().tanks());
    assert_eq!(whole.process_sequence(), split.process_sequence());
}

#[test]
fn failed_native_transactions_and_invalid_closes_preserve_complete_accounting() {
    let f = Fixture::new();
    let opening = batch(2_001, 3, 2, 4);
    let mut state = f.state_with_capacity(Mode::Transfer, opening, FlowsheetState::default(), 0);
    let missing = close_request(&state, "missing");
    assert_eq!(state.close_physical_period(f.context(), missing), Err(PeriodAccountingError::NotActive));
    f.begin(&mut state);
    let original = snapshot(&state);
    assert_eq!(state.begin_physical_accounting(f.context(), original.1), Err(PeriodAccountingError::AlreadyActive));
    let zero = close_request(&state, "zero-duration");
    assert!(matches!(state.close_physical_period(f.context(), zero), Err(PeriodAccountingError::InvalidPeriod { .. })));
    assert_eq!(snapshot(&state), original);

    let mut request = boundary_request(&state);
    request.draws.push(draw("tentative-lift", 1, BoundaryDestination::Export));
    request.receipts.push(f.arrival("early-good", 2, batch(1_000, 0, 0, 0)));
    request.receipts.push(f.arrival("late-full", 4, batch(1_000, 0, 0, 0)));
    assert!(matches!(f.boundary(&mut state, Mode::Transfer, request), Err(BoundaryError::Tank {
        source: TankError::MaximumMassExceeded { .. }, ..
    })));
    assert_eq!(snapshot(&state), original);
    assert!(f.run(&mut state, Mode::Transfer, 10, Feed::Tank(1), destination(4), &mut Meter(100)).is_err());
    assert_eq!(snapshot(&state), original);

    f.idle(&mut state, 10);
    let before_close = snapshot(&state);
    let mut stale = close_request(&state, "first");
    stale.expected_head = original.1;
    assert!(matches!(state.close_physical_period(f.context(), stale), Err(PeriodAccountingError::HeadMismatch { .. })));
    let mut future = close_request(&state, "first");
    future.at = SimTimeNs(11);
    assert!(matches!(state.close_physical_period(f.context(), future), Err(PeriodAccountingError::TimeMismatch { .. })));
    let changed_layout = ComponentLayout::new(DependencyRef {
        kind: name("synthetic"), digest: digest("changed-layout"),
    }, f.layout.slots().to_vec()).unwrap();
    let changed_weights = AtomicWeights::new(digest("changed-weights"), &[
        (1, 1_000_000), (6, 12_000_000), (8, 16_000_000),
        (11, 23_000_000), (17, 35_000_000),
    ]).unwrap();
    for (context, error) in [
        (PeriodContext { layout: &changed_layout, weights: &f.weights }, PeriodAccountingError::ContextLayoutMismatch),
        (PeriodContext { layout: &f.layout, weights: &changed_weights }, PeriodAccountingError::ContextWeightsMismatch),
    ] {
        let request = close_request(&state, "first");
        assert_eq!(state.close_physical_period(context, request), Err(error));
    }
    assert_eq!(snapshot(&state), before_close);
    let first = f.close(&mut state, "first");
    assert_material(&first, [opening, Batch::default(), Batch::default(), Batch::default(), opening]);
    assert_eq!(first.logistics_transactions(), 0);
    assert_eq!(first.settled_intervals(), 1);
    f.idle(&mut state, 20);
    let before_duplicate = snapshot(&state);
    let duplicate = close_request(&state, "first");
    assert_eq!(state.close_physical_period(f.context(), duplicate), Err(PeriodAccountingError::DuplicatePeriod(name("first"))));
    assert_eq!(snapshot(&state), before_duplicate);
    let second = f.close(&mut state, "second");
    assert_eq!(second.start(), first.end());
    assert_eq!(second.opening_head(), first.digest());
}

#[derive(Clone)]
struct CloseDriver<'a> { fixture: &'a Fixture, disguise_as_observation: bool }

impl<'a> OperationalDriver<'a> for CloseDriver<'a> {
    type Event = ();
    type Error = String;
    fn digest(&self) -> Digest32 {
        Digest32::of("world-period-driver", &[u8::from(self.disguise_as_observation)])
    }
    fn settle_interval(
        &mut self, state: &mut OperationalState<'a>, end: SimTimeNs, meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        // One nmol of water per ns; shortened scheduled intervals use their
        // actual span, so an event cannot mint another full-interval feed.
        let amount = end.0.checked_sub(state.now().0).ok_or("interval overflow")?;
        self.fixture.run(state, Mode::Transfer, end.0,
            Feed::External(self.fixture.stream(batch(amount, 0, 0, 0), 0)), destination(2), meter)
            .map_err(|error| format!("{error:?}"))
    }
    fn handle_event(
        &mut self, state: &mut OperationalState<'a>, _: &ScheduledEvent<()>, _: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<()>, Self::Error> {
        let request = close_request(state, "scheduled-period");
        let receipt = state.close_physical_period(self.fixture.context(), request)
            .map_err(|error| error.to_string())?;
        let effect = if self.disguise_as_observation { OperationalEffect::Observation(receipt.digest()) }
            else { OperationalEffect::PeriodClose(receipt) };
        Ok(EventOutcome { effect, generated: vec![] })
    }
}

fn scheduled_close<'a>(
    f: &'a Fixture, class: PriorityClass, disguise_as_observation: bool,
) -> OperationalSimulation<'a, CloseDriver<'a>> {
    let mut state = f.state(Mode::Transfer, Batch::default(), FlowsheetState::default());
    f.begin(&mut state);
    let event = ScheduledEvent::new(EventKey {
        t: SimTimeNs(10), class, id: StableId(digest("scheduled-close")),
    }, WithinClass::Stable, digest("close-payload"), ());
    OperationalSimulation::new(state, CloseDriver { fixture: f, disguise_as_observation },
        PriorityOrder::canonical(vec![]).unwrap(), ClockSet::new(vec![]).unwrap(), vec![event],
    ).unwrap()
}

#[test]
fn scheduler_accepts_native_close_only_in_close_class_and_rolls_back_false_effects() {
    let f = Fixture::new();
    let mut accepted = scheduled_close(&f, PriorityClass::Close, false);
    let report = accepted.advance_until(SimTimeNs(10),
        AdvanceBudget { max_boundaries: 2, max_events: 2 }, &mut Meter(100));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(report.boundaries.len(), 1);
    let OperationalEffect::PeriodClose(receipt) = &report.boundaries[0].events[0].effect else {
        panic!("native physical-period receipt required");
    };
    assert_material(receipt, [Batch::default(), batch(10, 0, 0, 0), Batch::default(),
        Batch::default(), batch(10, 0, 0, 0)]);
    assert_eq!(receipt.settled_intervals(), 1);
    assert!(accepted.queue().is_empty());

    for (class, disguised) in [(PriorityClass::Execute, false), (PriorityClass::Close, true)] {
        let mut rejected = scheduled_close(&f, class, disguised);
        let before = (snapshot(rejected.state()), rejected.digest(), rejected.head(), rejected.queue().digest());
        let mut meter = Meter(100);
        let report = rejected.advance_until(SimTimeNs(10),
            AdvanceBudget { max_boundaries: 2, max_events: 2 }, &mut meter);
        assert!(matches!(report.halt, Some(AdvanceError::InvalidEventReceipt { .. })));
        assert!(report.boundaries.is_empty());
        assert_eq!((snapshot(rejected.state()), rejected.digest(), rejected.head(), rejected.queue().digest()), before);
        assert!(meter.remaining().0 < 100);
    }
}
