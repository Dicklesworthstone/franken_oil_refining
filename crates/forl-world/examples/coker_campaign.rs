//! Finite-feed, clocked L0 conversion and delayed coke discharge.
//! Synthetic stoichiometry and fixed-state calorics; no refinery calibration,
//! quench/steam model, regulatory emissions or scored-gym claim.
#[path = "coker_campaign/material.rs"]
mod material;

pub use material::{COKE, FEED, Materials};
use material::{HYDROGEN, METHANE, PRESSURE_PA, TEMPERATURE_K};
use forl_clock::{ClockDecl, ClockName, ClockSchedule, ClockSet, EventKey, IntegralRate,
    PriorityClass, PriorityOrder, RateError, ScheduledEvent, StableId, WithinClass};
use forl_flowsheet::network::*;
use forl_flowsheet::network::caloric::CaloricError;
use forl_flowsheet::network::coker::{CokePartition, CokerDrumBank, DrumBankError, DrumLimits};
use forl_flowsheet::network::l0::{L0KernelError, L0Operation, L0PhaseAssignment, L0VectorKernel};
use forl_flowsheet::settlement::PlantEnergyBudget;
use forl_flowsheet::{FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Link, Port, RunError, UnitNode};
use forl_tankage::{DrawFraction, MassEnvelope, OriginPolicy, SegClassId, SegregationRegistry,
    TankContents, TankFarm, TankId, TankSeed, TankService, TankSpec};
use forl_unitops::coker::cycle::{DrumBankCycle, DrumTiming};
use forl_world::scheduling::{AdvanceBudget, AdvanceError, EventOutcome, OperationalDriver, OperationalEffect, OperationalSimulation};
use forl_world::{BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryError, BoundaryOperation,
    IntervalOperation, OperationalState, ProductDestination, ProductRoute, SettlementContext,
    SettlementError, SettlementResult, TankCharge};
use std::collections::BTreeMap;

pub const HOUR_NS: i64 = 3_600_000_000_000;
pub const FG_PER_GRAM: i128 = 1_000_000_000_000_000;
pub const FEED_UMOL_PER_HOUR: u64 = 1_000_000;

pub fn id(name: &str) -> UnitId { UnitId::parse(&format!("coker-campaign/{name}-1")).unwrap() }
pub fn port(name: &str, index: usize) -> Port { Port::new(id(name), index) }
pub fn tank(index: u8) -> TankId { TankId::parse(&format!("coker-campaign/TK-{index}")).unwrap() }
fn class(name: &str) -> SegClassId { SegClassId::parse(name).unwrap() }

pub fn cycle() -> DrumBankCycle {
    let timing = DrumTiming::new([16, 2, 3, 1, 1, 5, 1, 1, 2]
        .map(|hours| SimDurationNs(hours * HOUR_NS))).unwrap();
    DrumBankCycle::new(SimTimeNs(0), timing, [0, 16, 8, 24].into_iter()
        .map(|hours| SimDurationNs(hours * HOUR_NS)).collect()).unwrap()
}

#[derive(Debug)]
pub enum KernelError {
    Reaction(L0KernelError),
    Drums(DrumBankError<CaloricError>),
    Caloric(CaloricError),
    InvalidModel,
}

fn failure(unit: &str, source: KernelError) -> SettlementError<KernelError> {
    SettlementError::Flowsheet(RunError::Kernel { unit: id(unit), source })
}

pub fn with_model<T>(
    m: &Materials, timing: &DrumBankCycle, drum_capacity_g: u64,
    apply: impl FnOnce(&FlowsheetGraph, &BTreeMap<UnitId, &dyn UnitKernel<Error = KernelError>>)
        -> Result<T, SettlementError<KernelError>>,
) -> Result<T, SettlementError<KernelError>> {
    let mut reactors = Vec::new();
    for name in ["REACTORA", "REACTORB"] {
        let source = m.card(&name.to_ascii_lowercase());
        let reactor = L0VectorKernel::new(&m.layout, source.clone(),
            m.reaction(source.unit_card().clone()), &m.weights, &m.caloric, 1,
            L0PhaseAssignment { vapor_components: vec![FEED, METHANE, HYDROGEN], vapor_traces: vec![] },
            L0Operation { mode: "synthetic".into(), attributes: BTreeMap::new(),
                temperature_k: TEMPERATURE_K, pressure_pa: PRESSURE_PA,
                heat_duty_j: [-10_000_000, 10_000_000] })
            .map_err(|error| failure(name, KernelError::Reaction(error)))?;
        reactors.push(MapError::new(reactor, KernelError::Reaction));
    }
    let drums = CokerDrumBank::new(&m.layout, &m.weights, m.card("drums"), timing.clone(),
        CokePartition { components: vec![COKE], traces: vec![] },
        DrumLimits { max_coke_mass_fg: vec![i128::from(drum_capacity_g) * FG_PER_GRAM; 4],
            heat_duty_j: [-10_000_000, 10_000_000] },
        |inventory: &StreamInventory| m.enthalpy(inventory, TEMPERATURE_K).map(|h| (h, 0)))
        .map_err(|error| failure("DRUMS", KernelError::Drums(error)))?;
    let drums = MapError::new(drums, KernelError::Drums);
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = KernelError>> = BTreeMap::from([
        (id("REACTORA"), &reactors[0] as &dyn UnitKernel<Error = KernelError>),
        (id("REACTORB"), &reactors[1] as &dyn UnitKernel<Error = KernelError>),
        (id("DRUMS"), &drums as &dyn UnitKernel<Error = KernelError>),
    ]);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"), closure_card: m.card("site").unit_card().clone(), reference: m.reference,
        units: kernels.iter().map(|(id, kernel)| UnitNode {
            id: id.clone(), spec: kernel.spec().clone(), max_feed_mass_fg: None,
        }).collect(),
        links: ["REACTORA", "REACTORB"].into_iter().enumerate().map(|(pair, name)| Link {
            outlet: port(name, 0), inlet: port("DRUMS", pair), tear: false,
        }).collect(),
        feeds: vec![port("REACTORA", 0), port("REACTORB", 0)],
        products: (0..3).map(|index| port("DRUMS", index)).collect(),
    }).map_err(|_| failure("SITE", KernelError::InvalidModel))?;
    apply(&graph, &kernels)
}

#[derive(Clone, Copy, Debug)]
pub enum Action { Observe, LiftCoke }

pub fn event(at: i64, name: &str, action: Action) -> ScheduledEvent<Action> {
    let tag = match action { Action::Observe => 0, Action::LiftCoke => 1 };
    ScheduledEvent::new(EventKey { t: SimTimeNs(at),
        class: if tag == 0 { PriorityClass::Collect } else { PriorityClass::Commit },
        id: StableId::logical("forl.coker-campaign.event", &[name.as_bytes()]),
    }, WithinClass::Stable, Digest32::of("forl.coker-campaign.action", &[tag]), action)
}

#[derive(Clone)]
pub struct Driver<'a> {
    materials: &'a Materials,
    timing: DrumBankCycle,
    drum_capacity_g: u64,
    pub observations: Vec<(SimTimeNs, Digest32)>,
}

#[derive(Debug)]
pub enum DriverError {
    Process(SettlementError<KernelError>),
    Rate(RateError),
    InvalidFeed,
    InsufficientFeed,
    Boundary(BoundaryError),
    Budget(Stop),
}

fn refusal_code(error: &AdvanceError<DriverError>) -> Option<u16> {
    let AdvanceError::Driver { source: DriverError::Process(error), .. } = error else { return None };
    error.refusal_code_with(|kernel| match kernel {
        KernelError::Reaction(error) => error.refusal_code(),
        KernelError::Drums(error) => error.refusal_code_with(CaloricError::refusal_code),
        KernelError::Caloric(error) => error.refusal_code(),
        KernelError::InvalidModel => None,
    })
}

impl<'a> OperationalDriver<'a> for Driver<'a> {
    type Event = Action;
    type Error = DriverError;
    fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(self.materials.layout.digest().as_bytes());
        bytes.field(self.materials.weights.digest().as_bytes());
        bytes.field(&self.materials.caloric.identity_bytes());
        bytes.field(&self.drum_capacity_g.to_le_bytes());
        bytes.field(&FEED_UMOL_PER_HOUR.to_le_bytes());
        bytes.field(&self.timing.anchor().0.to_le_bytes());
        for duration in self.timing.timing().durations() { bytes.field(&duration.0.to_le_bytes()); }
        for offset in self.timing.offsets() { bytes.field(&offset.0.to_le_bytes()); }
        for (at, state) in &self.observations {
            bytes.field(&at.0.to_le_bytes()); bytes.field(state.as_bytes());
        }
        Digest32::of("forl.coker-campaign.driver.v1", &bytes.into_bytes())
    }
    fn next_interval_boundary(&self, state: &OperationalState<'a>, meter: &mut dyn WorkMeter)
        -> Result<Option<SimTimeNs>, DriverError>
    {
        with_model(self.materials, &self.timing, self.drum_capacity_g,
            |graph, kernels| graph.next_interval_boundary(state.now(), kernels, meter)
                .map_err(SettlementError::Flowsheet)).map_err(DriverError::Process)
    }
    fn settle_interval(&mut self, state: &mut OperationalState<'a>, end: SimTimeNs, meter: &mut dyn WorkMeter)
        -> Result<SettlementResult, DriverError>
    {
        let start = state.now();
        let rate = IntegralRate::new(FEED_UMOL_PER_HOUR, SimDurationNs(HOUR_NS), SimTimeNs(0))
            .map_err(DriverError::Rate)?;
        let active = self.timing.filling_drums_at(start);
        let mut charges = Vec::new();
        for (pair, reactor) in ["REACTORA", "REACTORB"].into_iter().enumerate() {
            let available = match state.farm().tank(&tank(pair as u8 + 1)).ok_or(DriverError::InvalidFeed)?
                .inventory().rows().get(&FEED) {
                Some(MaterialAmount::Species { umol, carry_nmol: 0 }) => u64::try_from(*umol).map_err(|_| DriverError::InvalidFeed)?,
                None => 0,
                _ => return Err(DriverError::InvalidFeed),
            };
            let requested = if active.iter().any(|drum| drum / 2 == pair) {
                rate.integrate(start, end).map_err(DriverError::Rate)?
            } else { 0 };
            if requested > available { return Err(DriverError::InsufficientFeed); }
            let fraction = if requested == 0 { DrawFraction::new(0, 1) }
                else { DrawFraction::new(requested, available - requested) }
                .map_err(|_| DriverError::InvalidFeed)?;
            charges.push(TankCharge { feed: port(reactor, 0), tank: tank(pair as u8 + 1), fraction, required_spec: None });
        }
        let m = self.materials;
        with_model(m, &self.timing, self.drum_capacity_g, |graph, kernels| {
            state.settle(SettlementContext { graph, layout: &m.layout, weights: &m.weights,
                max_passes: 1, meter, energy_budget: PlantEnergyBudget {
                    max_abs_residual_j: 0, max_cumulative_abs_residual_j: 0,
                } }, IntervalOperation {
                start, end, enthalpy_model: m.card("charge").unit_card().digest,
                charges, external_feeds: BTreeMap::new(), product_routes: (0..3).map(|index| ProductRoute {
                    product: port("DRUMS", index), destination: if index == 2 {
                        ProductDestination::Tank { tank: tank(3), segregation: class("coke") }
                    } else { ProductDestination::Export },
                }).collect(),
            }, kernels, |_, inventory| m.enthalpy(inventory, 300.0).map_err(KernelError::Caloric))
        }).map_err(DriverError::Process)
    }
    fn handle_event(&mut self, state: &mut OperationalState<'a>, event: &ScheduledEvent<Action>, meter: &mut dyn WorkMeter)
        -> Result<EventOutcome<Action>, DriverError>
    {
        meter.charge(WorkUnits(1)).map_err(DriverError::Budget)?;
        let effect = match event.payload() {
            Action::Observe => {
                self.observations.push((state.now(), state.digest()));
                OperationalEffect::Observation(self.digest())
            },
            Action::LiftCoke => {
                let m = self.materials;
                let result = with_model(m, &self.timing, self.drum_capacity_g, |graph, _| {
                    Ok(state.settle_boundary(BoundaryContext { graph, layout: &m.layout, weights: &m.weights },
                        BoundaryOperation { at: state.now(), expected_head: state.head(), receipts: vec![],
                            draws: vec![BoundaryDraw { id: ReferenceKind::parse("coke-lift").unwrap(),
                                source: tank(3), fraction: DrawFraction::new(1, 0).unwrap(), required_spec: None,
                                destination: BoundaryDestination::Export }] }))
                }).map_err(DriverError::Process)?.map_err(DriverError::Boundary)?;
                OperationalEffect::Logistics(result)
            },
        };
        Ok(EventOutcome { effect, generated: vec![] })
    }
}

pub fn simulation(m: &Materials, pit_capacity_g: u64, drum_capacity_g: u64, events: Vec<ScheduledEvent<Action>>)
    -> OperationalSimulation<'_, Driver<'_>>
{
    let empty = StreamInventory::new(&m.layout, [], []).unwrap();
    let classes = vec![class("feed"), class("coke")];
    let registry = SegregationRegistry::new(classes.clone(), classes.iter()
        .map(|class| (class.clone(), class.clone())).collect::<Vec<_>>()).unwrap();
    let farm = TankFarm::new(&m.layout, &m.weights, registry,
        OriginPolicy { retention_numerator: 1, retention_denominator: 100, max_entries: 8 },
        (1..=3).map(|index| TankSeed { spec: TankSpec { id: tank(index), service: TankService::Intermediate,
            segregation: class(if index == 3 { "coke" } else { "feed" }), envelope: MassEnvelope {
                heel_fg: 0, minimum_stock_fg: 0,
                maximum_fg: (if index == 3 { pit_capacity_g } else { 60_000 }) as u128 * FG_PER_GRAM as u128,
            } }, contents: TankContents::plain(if index == 3 { empty.clone() } else { m.feed(1_000_000_000) })
        }).collect()).unwrap();
    let timing = cycle();
    let stock = ProcessHoldup { inventory: empty.clone(),
        energy: StoredInternalEnergy::from_total_enthalpy(m.enthalpy(&empty, TEMPERATURE_K).unwrap(), 0).unwrap() };
    let physical = FlowsheetState { holdups: BTreeMap::from([(id("DRUMS"), vec![stock; 4])]), tears: BTreeMap::new() };
    let state = with_model(m, &timing, drum_capacity_g, |graph, _| {
        let process = FlowsheetSequence::new(graph, &m.layout, &m.weights, SimTimeNs(0), physical, 0)
            .map_err(SettlementError::Sequence)?;
        OperationalState::new(farm, process).map_err(SettlementError::State)
    }).unwrap();
    let clocks = ClockSet::new(vec![ClockSchedule::fixed(ClockDecl::fixed(
        ClockName::parse("day").unwrap(), 24 * HOUR_NS, SimDurationNs(0)).unwrap()).unwrap()]).unwrap();
    OperationalSimulation::new(state, Driver { materials: m, timing, drum_capacity_g, observations: vec![] },
        PriorityOrder::canonical(Vec::new()).unwrap(), clocks, events).unwrap()
}

pub struct Meter(pub u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?; Ok(())
    }
    fn remaining(&self) -> WorkUnits { WorkUnits(self.0) }
}
pub fn budget() -> AdvanceBudget { AdvanceBudget { max_boundaries: 10_000, max_events: 1000 } }

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let parsed = args.iter().map(|value| value.parse::<u64>()).collect::<Result<Vec<_>, _>>();
    let values = match parsed {
        Ok(values) if values.len() <= 3 && values.iter().all(|&value| value > 0) => values,
        _ => { eprintln!("usage: coker_campaign [hours (1..720)] [pit_capacity_g] [drum_capacity_g]"); std::process::exit(2); }
    };
    let hours = values.first().copied().unwrap_or(72);
    let pit = values.get(1).copied().unwrap_or(2000);
    let drum = values.get(2).copied().unwrap_or(300);
    if hours > 720 { eprintln!("hours must be in 1..720"); std::process::exit(2); }
    let materials = Materials::new();
    let mut run = simulation(&materials, pit, drum, vec![]);
    let report = run.advance_until(SimTimeNs(hours as i64 * HOUR_NS), budget(), &mut Meter(1_000_000));
    eprintln!("lane=synthetic gate_eligible=false; fixed-state L0 drum campaign; finite feed; no steam/quench/emissions model");
    println!("end_h,cut_coke_g,retained_coke_g,energy_residual_j");
    for boundary in &report.boundaries {
        if let Some(interval) = &boundary.interval {
            let mass = |stock: &StreamInventory| materials.weights.mass_fg(&stock.elements(&materials.layout).unwrap()).unwrap();
            let cut = mass(&interval.flowsheet.products[&port("DRUMS", 2)].inventory);
            let held: i128 = interval.flowsheet.state.holdups[&id("DRUMS")].iter().map(|stock| mass(&stock.inventory)).sum();
            println!("{:.6},{:.6},{:.6},{}", interval.receipt.end().0 as f64 / HOUR_NS as f64,
                cut as f64 / FG_PER_GRAM as f64, held as f64 / FG_PER_GRAM as f64,
                interval.flowsheet.receipt.energy.residual_j);
        }
    }
    eprintln!("accepted_through_h={:.6} pit_coke_g={:.6}", run.now().0 as f64 / HOUR_NS as f64,
        run.state().farm().tank(&tank(3)).unwrap().mass_fg() as f64 / FG_PER_GRAM as f64);
    if let Some(error) = report.halt {
        eprintln!("refused without publishing failed boundary: refusal {:?}: {error:?}", refusal_code(&error));
        std::process::exit(3);
    }
}
