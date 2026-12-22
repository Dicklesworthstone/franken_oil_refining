//! Finite FIFO feed cargo extends native refinery operation from four to six
//! hours. An explicit material-share card uses 1:9 withdrawal/retention
//! weights on each adjacent batch to form a separately ordered transmix lot.
//! Actual integer allocations, including traces, determine the moved mass.
//!
//! Synthetic physical development example only. Carrier inventory closes
//! independently of the plant imports; no hydraulic transit law, BBL60 volume,
//! custody ticket, compatibility approval or calibrated refinery is implied.
#[allow(dead_code)]
#[path = "scheduled_dispatch.rs"]
mod native;

pub use native::{FG_PER_GRAM, HOUR_NS, Materials, Meter, generous_budget, tank};
use forl_clock::{EventKey, PriorityClass, PriorityOrder, ScheduledEvent, StableId, WithinClass};
use forl_flowsheet::network::{Digest32, Encoder, SimTimeNs, Stop, StreamInventory,
    WorkMeter, WorkUnits};
use forl_flowsheet::settlement::{ApportionmentReceipt, IntegerApportioner};
use forl_tankage::{DrawFraction, OriginId, OriginPolicy, OriginVec, ReferenceKind,
    SegClassId, SegregationRegistry, TankAvailability, TankContents, TankFarm,
    TankId, TankSeed, TankService, TraceAccount};
use forl_tankage::linefill::{GradeToken, LinefillBatch, LinefillGrade, LinefillParcel,
    LinefillPosition, LinefillReceipt, LinefillSpec, MaterialInterfaceCard};
use forl_world::linefill::{LinefillArrivalError, LinefillArrivalOperation,
    LinefillArrivalReceipt, LinefillArrivalResult, LinefillDelivery};
use forl_world::scheduling::{EventOutcome, OperationalDriver, OperationalEffect, OperationalSimulation};
use forl_world::{BoundaryContext, OperationalState, PeriodContext, SettlementError, SettlementResult};

pub fn reference(name: &str) -> ReferenceKind { ReferenceKind::parse(name).unwrap() }
pub fn grade(name: &str) -> GradeToken { GradeToken::parse(&format!("grade:{name}")).unwrap() }
fn class(name: &str) -> SegClassId { SegClassId::parse(name).unwrap() }
pub fn lot_a() -> ReferenceKind { reference("feed-batch-a") }
pub fn lot_b() -> ReferenceKind { reference("feed-batch-b") }
pub fn interface_lot() -> ReferenceKind { reference("feed-interface-a-b") }
pub fn all() -> DrawFraction { DrawFraction::new(1, 0).unwrap() }

fn origins() -> OriginPolicy {
    OriginPolicy { retention_numerator: 1, retention_denominator: 100, max_entries: 8 }
}

pub fn origin(name: &str) -> OriginId {
    OriginId {
        source: Digest32::of("forl.linefill-dispatch.source.v1", name.as_bytes()),
        card: Digest32::of("forl.linefill-dispatch.grade-card.v1", name.as_bytes()),
    }
}

pub fn tracked(materials: &Materials, inventory: StreamInventory, name: &str) -> TankContents {
    let mass = materials.weights.mass_fg(&inventory.elements(&materials.layout).unwrap()).unwrap();
    TankContents::tracked(inventory, OriginVec::single(origin(name), mass).unwrap())
}

/// The two physical cargoes share the fixture's carbon/hydrogen feed chemistry
/// but have distinct trace stocks and origins. Neither grade token creates it.
pub fn batch_contents(materials: &Materials, second: bool) -> TankContents {
    let base = materials.oil(2_000_000);
    let inventory = if second {
        StreamInventory::new(&materials.layout,
            base.rows().iter().map(|(component, amount)| (*component, amount.clone())),
            base.traces().iter().map(|(account, amount)| (*account,
                if *account == TraceAccount::SodiumChloride { 37 }
                else if *account == TraceAccount::Mercury { 29 } else { *amount })),
        ).unwrap()
    } else { base };
    tracked(materials, inventory, if second { "cargo-b" } else { "cargo-a" })
}

/// Exogenous cargo is supplied once. Receiving into the line is distinct from
/// becoming eligible at the plant; appending B cannot advance A's eligibility.
pub fn carrier(materials: &Materials) -> LinefillPosition<'_> {
    let feed = class("feed");
    let registry = SegregationRegistry::new(vec![feed.clone()],
        vec![(feed.clone(), feed.clone())]).unwrap();
    let first = grade("synthetic-feed-a");
    let second = grade("synthetic-feed-b");
    let transmix = grade("synthetic-feed-transmix");
    let mut line = LinefillPosition::new(&materials.layout, &materials.weights, registry,
        LinefillSpec {
            line: reference("synthetic-feed-line"), shipper: reference("synthetic-refinery"),
            capacity_fg: 2000 * FG_PER_GRAM, max_lots: 8, max_operations: 32,
            max_lot_ids: 16, track_origins: true, origin_policy: origins(),
            line_class: feed.clone(),
            grades: vec![first.clone(), second.clone(), transmix.clone()].into_iter()
                .map(|grade| LinefillGrade { grade, segregation: feed.clone() }).collect(),
            interfaces: vec![MaterialInterfaceCard {
                id: reference("synthetic-material-interface-10pct"),
                from: first.clone(), to: second.clone(),
                tail_fraction: DrawFraction::new(1, 9).unwrap(),
                head_fraction: DrawFraction::new(1, 9).unwrap(), transmix_grade: transmix,
            }],
        }, SimTimeNs(0)).unwrap();
    line.receive(SimTimeNs(0), &reference("load-cargo-a"), LinefillBatch {
        id: lot_a(), cycle: reference("feed-cycle-1"), grade: first,
        contents: batch_contents(materials, false), eligible_at: SimTimeNs(HOUR_NS),
    }, None, &IntegerApportioner, ApportionmentReceipt::digest).unwrap();
    line.receive(SimTimeNs(0), &reference("load-cargo-b"), LinefillBatch {
        id: lot_b(), cycle: reference("feed-cycle-1"), grade: second,
        contents: batch_contents(materials, true), eligible_at: SimTimeNs(2 * HOUR_NS),
    }, Some(interface_lot()), &IntegerApportioner, ApportionmentReceipt::digest).unwrap();
    line
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario { Flow, EmptySource, BlockedReceiver, LaterFailure }

#[derive(Clone, Debug)]
pub enum Event {
    Arrive(Vec<LinefillDelivery>),
    Native(native::Action),
    Witness,
    Reject,
}

impl Event {
    pub fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        match self {
            Self::Arrive(deliveries) => {
                bytes.field(&[0]);
                bytes.field(&(deliveries.len() as u64).to_le_bytes());
                for delivery in deliveries {
                    bytes.field(delivery.id.as_str().as_bytes());
                    bytes.field(delivery.tank.as_str().as_bytes());
                    bytes.field(delivery.expected_front.as_str().as_bytes());
                    bytes.field(&delivery.fraction.withdraw_weight().to_le_bytes());
                    bytes.field(&delivery.fraction.retained_weight().to_le_bytes());
                }
            }
            Self::Native(action) => { bytes.field(&[1]); bytes.field(action.digest().as_bytes()); }
            Self::Witness => bytes.field(&[2]),
            Self::Reject => bytes.field(&[3]),
        }
        Digest32::of("forl.linefill-dispatch.event.v1", &bytes.into_bytes())
    }
}

pub fn event(at: SimTimeNs, class: PriorityClass, name: &str, payload: Event) -> ScheduledEvent<Event> {
    ScheduledEvent::new(EventKey {
        t: at, class,
        id: StableId::logical("forl.linefill-dispatch.event-id.v1", &[name.as_bytes()]),
    }, WithinClass::Stable, payload.digest(), payload)
}

pub fn delivery(id: &str, front: ReferenceKind, fraction: DrawFraction) -> LinefillDelivery {
    LinefillDelivery { id: reference(id), tank: tank(1), expected_front: front, fraction }
}

pub fn events(scenario: Scenario) -> Vec<ScheduledEvent<Event>> {
    let mut events = Vec::new();
    for (hour, front, id) in [(1, lot_a(), "receive-a"),
        (2, interface_lot(), "receive-interface"), (3, lot_b(), "receive-b")]
    {
        events.push(event(SimTimeNs(hour * HOUR_NS), PriorityClass::Commit, id,
            Event::Arrive(vec![delivery(id, front, all())])));
        events.push(event(SimTimeNs(hour * HOUR_NS), PriorityClass::Collect,
            &format!("witness-{hour}"), Event::Witness));
    }
    match scenario {
        Scenario::Flow => {}
        Scenario::EmptySource => events.push(event(SimTimeNs(4 * HOUR_NS),
            PriorityClass::Commit, "source-exhausted", Event::Arrive(vec![
                delivery("attempt-fourth-cargo", lot_b(), all()),
            ]))),
        Scenario::BlockedReceiver => events.push(event(SimTimeNs(HOUR_NS),
            PriorityClass::Exogenous, "receiver-outage", Event::Native(native::Action::TankAvailability {
                tank: tank(1), availability: TankAvailability::OutOfService,
            }))),
        Scenario::LaterFailure => events.push(event(SimTimeNs(2 * HOUR_NS),
            PriorityClass::Release, "later-failure", Event::Reject)),
    }
    events.push(event(SimTimeNs(6 * HOUR_NS), PriorityClass::Close, "physical-period",
        Event::Native(native::Action::ClosePeriod { period_id: reference("linefill-physical-period") })));
    events
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveryWitness {
    pub at: SimTimeNs,
    pub id: ReferenceKind,
    pub tank: TankId,
    pub parcel: LinefillParcel,
    pub source_receipt: LinefillReceipt,
    pub arrival_receipt: LinefillArrivalReceipt,
    pub material_proofs: Vec<Digest32>,
    pub origin_proofs: Vec<Digest32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub at: SimTimeNs,
    pub feed_fg: u128,
    pub product_fg: u128,
    pub carrier_fg: u128,
    pub delivered_lots: usize,
}

#[derive(Clone)]
pub struct Driver<'a> {
    materials: &'a Materials,
    native: native::Driver<'a>,
    line: LinefillPosition<'a>,
    delivered: Vec<DeliveryWitness>,
    snapshots: Vec<Snapshot>,
}

#[derive(Debug)]
pub enum DriverError {
    Native(native::DriverError),
    Context(SettlementError<native::ExampleError>),
    Arrival(LinefillArrivalError),
    Budget(Stop),
    WrongPhase,
    ScriptedFailure,
}

pub fn settle_arrival(state: &mut OperationalState<'_>, line: &mut LinefillPosition<'_>,
    materials: &Materials, operation: LinefillArrivalOperation)
    -> Result<LinefillArrivalResult, DriverError>
{
    native::with_plant(materials, native::scheduled_controls(), |graph, _| {
        Ok(state.settle_linefill_arrivals(line, BoundaryContext {
            graph, layout: &materials.layout, weights: &materials.weights,
        }, operation))
    }).map_err(DriverError::Context)?.map_err(DriverError::Arrival)
}

impl<'a> Driver<'a> {
    pub fn line(&self) -> &LinefillPosition<'a> { &self.line }
    pub fn delivered(&self) -> &[DeliveryWitness] { &self.delivered }
    pub fn snapshots(&self) -> &[Snapshot] { &self.snapshots }
}

impl<'a> OperationalDriver<'a> for Driver<'a> {
    type Event = Event;
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(self.native.digest().as_bytes());
        bytes.field(self.line.digest().as_bytes());
        bytes.field(self.line.head().as_bytes());
        bytes.field(&(self.delivered.len() as u64).to_le_bytes());
        for delivered in &self.delivered {
            bytes.field(delivered.arrival_receipt.digest().as_bytes());
            bytes.field(delivered.source_receipt.digest().as_bytes());
            bytes.field(delivered.parcel.digest().as_bytes());
            bytes.field(delivered.id.as_str().as_bytes());
            bytes.field(delivered.tank.as_str().as_bytes());
            for proofs in [&delivered.material_proofs, &delivered.origin_proofs] {
                bytes.field(&(proofs.len() as u64).to_le_bytes());
                for proof in proofs { bytes.field(proof.as_bytes()); }
            }
        }
        bytes.field(&(self.snapshots.len() as u64).to_le_bytes());
        for snapshot in &self.snapshots {
            bytes.field(&snapshot.at.0.to_le_bytes());
            bytes.field(&snapshot.feed_fg.to_le_bytes());
            bytes.field(&snapshot.product_fg.to_le_bytes());
            bytes.field(&snapshot.carrier_fg.to_le_bytes());
            bytes.field(&(snapshot.delivered_lots as u64).to_le_bytes());
        }
        Digest32::of("forl.linefill-dispatch.driver.v1", &bytes.into_bytes())
    }

    fn next_interval_boundary(
        &self, state: &OperationalState<'a>, meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, Self::Error> {
        self.native.next_interval_boundary(state, meter).map_err(DriverError::Native)
    }

    fn settle_interval(&mut self, state: &mut OperationalState<'a>, end: SimTimeNs,
        meter: &mut dyn WorkMeter) -> Result<SettlementResult, DriverError>
    {
        self.native.settle_interval(state, end, meter).map_err(DriverError::Native)
    }

    fn handle_event(&mut self, state: &mut OperationalState<'a>, event: &ScheduledEvent<Event>,
        meter: &mut dyn WorkMeter) -> Result<EventOutcome<Event>, DriverError>
    {
        let effect = match event.payload() {
            Event::Arrive(deliveries) => {
                if event.key().class != PriorityClass::Commit { return Err(DriverError::WrongPhase); }
                meter.charge(WorkUnits(1)).map_err(DriverError::Budget)?;
                let operation = LinefillArrivalOperation {
                    at: state.now(), expected_world_head: state.head(), expected_line_head: self.line.head(),
                    deliveries: deliveries.clone(),
                };
                let result = settle_arrival(state, &mut self.line, self.materials, operation)?;
                for delivered in result.deliveries {
                    self.delivered.push(DeliveryWitness {
                        at: state.now(), id: delivered.id, tank: delivered.tank,
                        parcel: delivered.discharge.parcel.expect("native adapter admits positive parcels only"),
                        source_receipt: delivered.discharge.receipt,
                        arrival_receipt: result.receipt.clone(),
                        material_proofs: delivered.discharge.material_receipts.iter()
                            .map(ApportionmentReceipt::digest).collect(),
                        origin_proofs: delivered.discharge.origin_receipts.iter()
                            .map(ApportionmentReceipt::digest).collect(),
                    });
                }
                OperationalEffect::Logistics(result.boundary)
            }
            Event::Native(action) => {
                let native_event = ScheduledEvent::new(event.key(), event.within().clone(),
                    action.digest(), action.clone());
                let outcome = self.native.handle_event(state, &native_event, meter)
                    .map_err(DriverError::Native)?;
                let generated = outcome.generated.into_iter().map(|event| {
                    let payload = Event::Native(event.payload().clone());
                    ScheduledEvent::new(event.key(), event.within().clone(), payload.digest(), payload)
                }).collect();
                return Ok(EventOutcome { effect: outcome.effect, generated });
            }
            Event::Witness => {
                meter.charge(WorkUnits(1)).map_err(DriverError::Budget)?;
                self.snapshots.push(Snapshot {
                    at: state.now(), feed_fg: state.farm().tank(&tank(1)).unwrap().mass_fg(),
                    product_fg: state.farm().tank(&tank(3)).unwrap().mass_fg(),
                    carrier_fg: self.line.mass_fg(), delivered_lots: self.delivered.len(),
                });
                OperationalEffect::Observation(event.payload_digest())
            }
            Event::Reject => return Err(DriverError::ScriptedFailure),
        };
        Ok(EventOutcome { effect, generated: Vec::new() })
    }
}

pub fn simulation<'a>(materials: &'a Materials, scenario: Scenario)
    -> OperationalSimulation<'a, Driver<'a>>
{
    simulation_with_events(materials, events(scenario))
}

pub fn simulation_with_events<'a>(materials: &'a Materials, events: Vec<ScheduledEvent<Event>>)
    -> OperationalSimulation<'a, Driver<'a>>
{
    let controls = native::scheduled_controls();
    let base = native::simulation_with_controls(materials, native::StorageLimits {
        product_capacity_fg: 4000 * FG_PER_GRAM, residue_capacity_fg: 2000 * FG_PER_GRAM,
        hydrogen_umol: 60_000_000,
    }, controls, Vec::new());
    let classes: Vec<_> = ["feed", "hydrogen", "products", "residue"].into_iter().map(class).collect();
    let registry = SegregationRegistry::new(classes.clone(), classes.into_iter()
        .map(|value| (value.clone(), value)).collect::<Vec<_>>()).unwrap();
    let seeds = base.state().farm().tanks().values().map(|tank_stock| {
        let mut spec = tank_stock.spec().clone();
        let contents = if spec.id == tank(1) {
            spec.service = TankService::Crude;
            tracked(materials, tank_stock.inventory().clone(), "opening-feed")
        } else { tank_stock.contents().clone() };
        TankSeed { spec, contents }
    }).collect();
    let mut farm = TankFarm::new(&materials.layout, &materials.weights, registry, origins(), seeds).unwrap();
    let opening_feed = farm.tank(&tank(1)).unwrap().mass_fg();
    farm.release(&tank(1), Digest32::of("forl.linefill-dispatch.opening-coverage", b"fixture"),
        opening_feed).unwrap();
    let mut state = OperationalState::new(farm, base.state().process_sequence().clone()).unwrap();
    let head = state.head();
    state.begin_physical_accounting(PeriodContext { layout: &materials.layout, weights: &materials.weights },
        head).unwrap();
    OperationalSimulation::new(state, Driver {
        materials, native: native::Driver::with_controls(materials, controls),
        line: carrier(materials), delivered: Vec::new(), snapshots: Vec::new(),
    }, PriorityOrder::canonical(Vec::new()).unwrap(), base.clocks().clone(), events).unwrap()
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 1 { return Err("expected [flow|empty|blocked|rollback]".into()); }
    let scenario = match args.first().map(String::as_str).unwrap_or("flow") {
        "flow" => Scenario::Flow, "empty" => Scenario::EmptySource,
        "blocked" => Scenario::BlockedReceiver, "rollback" => Scenario::LaterFailure,
        _ => return Err("expected flow, empty, blocked or rollback".into()),
    };
    let materials = Materials::new();
    let mut world = simulation(&materials, scenario);
    let report = world.advance_until(SimTimeNs(6 * HOUR_NS), generous_budget(), &mut Meter(1000));
    println!("at_ns,lot,grade,transmix,delivered_fg,source_receipt,arrival_receipt");
    for delivery in world.driver().delivered() {
        println!("{},{},{},{},{},{},{}", delivery.at.0, delivery.parcel.lot,
            delivery.parcel.grade, delivery.parcel.transmix, delivery.source_receipt.moved_mass_fg(),
            delivery.source_receipt.digest(), delivery.arrival_receipt.digest());
    }
    eprintln!("lane=synthetic gate_eligible=false reached_ns={} carrier_remaining_fg={} accepted_deliveries={} feed_remaining_fg={} product_fg={} process_energy_residual_j={} complete={}",
        world.now().0, world.driver().line().mass_fg(), world.driver().delivered().len(),
        world.state().farm().tank(&tank(1)).unwrap().mass_fg(),
        world.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        world.state().process_sequence().totals().energy.residual_j, report.is_complete());
    if let Some(error) = &report.halt { eprintln!("native boundary refused: {error:?}"); }
    if scenario == Scenario::Flow && !report.is_complete() {
        return Err("finite FIFO feed demonstration did not complete".into());
    }
    if scenario != Scenario::Flow && report.is_complete() {
        return Err("fixture expected a native boundary refusal".into());
    }
    Ok(())
}
