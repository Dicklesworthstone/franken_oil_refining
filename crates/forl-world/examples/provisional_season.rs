//! A made-up month behind the gym contract (RC-09.2).
//!
//! `provisional_season run`            plays 30 scripted days and prints one row for each call.
//! `provisional_season restore [CUTS]` returns to CUTS saved points and plays on; every row must end at the same digest.
//!
//! The chemistry is the synthetic toy of `plant_dispatch`: one unit, four tanks, invented numbers. A planner sets the
//! rate and the mode once a day. A scheduler ships products every twelve hours. The script reaches the world only
//! through `WorldRunner`; `residual` reads the state as a trusted checker.
#[allow(dead_code)]
#[path = "scheduled_dispatch.rs"]
mod scheduled;

use forl_clock::{
    ClockDecl, ClockName, ClockSchedule, ClockSet, EventKey, PriorityClass, ScheduledEvent, SimDurationNs, StableId,
    WithinClass,
};
use forl_flowsheet::{CapacityRate, RunError};
use forl_flowsheet::network::{
    ComponentIx, Digest32, Encoder, MaterialAmount, ReferenceKind, SimTimeNs, StreamInventory, WorkMeter, WorkUnits,
};
use forl_gym_contract::canon::Opaque;
use forl_gym_contract::observation_types::{
    AccessClass, ChannelId, ObservationKey, QuadTemporalStamp, Rational, SeatId, TimeAxis, WorldId,
};
use forl_gym_contract::policy::{
    ActionKind, BoundedAction, ChannelDomain, CmpOp, Comparison, EnvelopeRef, Guard, GuardAction, IrCost, OrderScope,
    PolicyIr, SafeFallbackRef, StandingOrder,
};
use forl_gym_contract::{
    AbstainReason, ActuatorRef, AgentMove, AgentPrincipal, AuthorityClass, AutonomyRank, BranchId, CardId, ChannelRef,
    DecisionCardLite, DecisionClassId, EffectId, Fields, History, HistoryEntry, ObsRef, Refusal, ScopeRef, SeasonId, SimPrincipalId, StandingOrderId,
    StandingOrderOp, TypedArgs, VerbId, WakeTrigger, WorkBudget, WorldRunner,
};
use forl_observe::{ChannelDefinition, FreshnessPolicy, ObservationRecord, ObservationTimeline};
use forl_tankage::{DrawFraction, SegClassId, TankContents, TankService};
use forl_world::commands::CommandScope;
use forl_world::decisions::{DecisionAction, DecisionAdapter, DecisionRefusal, MoveFailure, ResourceClaim, WakeContext};
use forl_world::orders::{OrderActionKind, OrderAdapter, ScopeDefinition};
use forl_world::provisional::{Caps, Host, Opening, ProvisionalRunner, ScopePlan, SeatPlan, SyntheticPlant};
use forl_world::scheduling::{EventOutcome, OperationalDriver, OperationalEffect, OperationalSimulation};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryOperation, OperationalState, PeriodContext,
    SettlementResult, TankArrival,
};
pub use scheduled::{DriverError, HOUR_NS, Materials};
pub use scheduled::Controls;
#[allow(unused_imports, reason = "the endurance runs use them")]
pub use scheduled::{FarmOpening, StandingPlant, StorageLimits, load_opening, settle_edited, tank, transition, with_plant};
use scheduled::{DISTILLATE, ExampleError, FG_PER_GRAM, H2, HEAVY, NAPHTHA};
use std::collections::BTreeSet;
use std::sync::Arc;

pub const DAY_NS: i64 = 24 * HOUR_NS;
pub const END: SimTimeNs = SimTimeNs(30 * DAY_NS);
/// The rate the season opens with, in µmol of oil an hour. A planner may set anything up to twice this.
pub const FULL_RATE: u64 = 100_000;
/// Hydrogen for one µmol of oil.
const HYDROGEN_NMOL_PER_UMOL: u64 = 3_750;
/// More than a µmol of oil and its hydrogen weigh.
const FEED_FG_PER_UMOL: u128 = 350_000_000_000;
/// Every cargo also carries a few milligrams of sulfur, nitrogen, oxygen and ash, however small it is.
const SPARE_ROOM_FG: u128 = FG_PER_GRAM;
/// The example's standing order runs the plant at half rate from this product level on: 250 g.
pub const SLOW_DOWN_AT_FG: i128 = 250 * FG_PER_GRAM as i128;
const TANKS: [u8; 4] = [1, 2, 3, 4];
const LIMITS: StorageLimits = StorageLimits {
    product_capacity_fg: 2000 * FG_PER_GRAM,
    residue_capacity_fg: 1200 * FG_PER_GRAM,
    hydrogen_umol: 30_000_000,
};
const FEED_CAPACITY_FG: u128 = 4000 * FG_PER_GRAM;
const HYDROGEN_CAPACITY_FG: u128 = 1000 * FG_PER_GRAM;
/// What tanks 1 to 4 hold at most.
#[allow(dead_code, reason = "the ceiling uses it")]
pub const FULL_FG: [u128; 4] = [FEED_CAPACITY_FG, HYDROGEN_CAPACITY_FG, LIMITS.product_capacity_fg, LIMITS.residue_capacity_fg];

pub fn planner() -> SeatId {
    SeatId::parse("planner-1").unwrap()
}
pub fn scheduler() -> SeatId {
    SeatId::parse("scheduler-1").unwrap()
}
pub fn season() -> SeasonId {
    SeasonId::parse("synthetic-month/W1.Planning.1").unwrap()
}
pub fn channel(number: u8) -> ChannelId {
    ChannelId::parse(&format!("tank-{number}-mass")).unwrap()
}
/// Where the planner reads today's price of a stock, counted from 1 like the tanks.
pub fn price_channel(number: u8) -> ChannelId {
    ChannelId::parse(&format!("price-{number}")).unwrap()
}

/// So many days ahead a month can tell its seats what it will pay for the product and whether a barge comes.
pub const AHEAD: usize = 7;
/// Where both seats read the price of the product so many days from today, as far as anybody can know it.
pub fn product_ahead(days: usize) -> ChannelId {
    ChannelId::parse(&format!("product-price-ahead-{days}")).unwrap()
}
/// Where both seats read how many barges come so many days from today: one or none.
pub fn barges_ahead(days: usize) -> ChannelId {
    ChannelId::parse(&format!("barges-ahead-{days}")).unwrap()
}

/// Atoms (nmol) of every element, and ash (µg) in the last place.
#[derive(Clone, PartialEq, Eq)]
pub struct Elements(pub Vec<i128>);
impl Elements {
    pub fn none() -> Self {
        Self(vec![0; 120])
    }
    pub fn add(&mut self, m: &Materials, stock: &StreamInventory) {
        let counted = stock.elements(&m.layout).expect("a stock of this plant");
        for (sum, atoms) in self.0.iter_mut().zip(counted.atoms_nmol.iter().chain([&counted.ash_ug])) {
            *sum += atoms;
        }
    }
    fn digest_into(&self, out: &mut Encoder) {
        for amount in &self.0 {
            out.field(&amount.to_le_bytes());
        }
    }
    /// Everything that the tanks and the units hold.
    pub fn held(m: &Materials, state: &OperationalState<'_>) -> Self {
        let mut held = Self::none();
        state.farm().tanks().values().for_each(|tank| held.add(m, tank.inventory()));
        state.process().holdups.values().flatten().for_each(|holdup| held.add(m, &holdup.inventory));
        held
    }
    #[allow(dead_code, reason = "the twin worlds use it")]
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        self.digest_into(&mut out);
        Digest32::of("forl.provisional-season.elements.v1", &out.into_bytes())
    }
    /// What so many atoms and so much ash weigh, in femtograms.
    pub fn mass_fg(&self, m: &Materials) -> i128 {
        let mut elements = StreamInventory::new(&m.layout, [], []).unwrap().elements(&m.layout).unwrap();
        elements.atoms_nmol.copy_from_slice(&self.0[..119]);
        elements.ash_ug = self.0[119];
        m.weights.mass_fg(&elements).unwrap()
    }
}

/// One hidden number of a season.
pub struct Knob {
    pub name: String,
    /// Its value in the usual month.
    pub usual: i64,
    /// A twin world draws it from here, both ends included.
    pub range: (i64, i64),
    /// A gauge reads something that follows from it.
    pub gauged: bool,
}

pub const CARGOES: i64 = 9;
pub const USUAL_OIL: i64 = 3 * 24 * FULL_RATE as i64;

/// The least and the most oil and hydrogen (umol) that a ship brings.
pub const OIL_LOTS: [i64; 2] = [5_000_000, USUAL_OIL];
pub const HYDROGEN_LOTS: [i64; 2] = [20_000_000, USUAL_OIL * 15 / 4];

/// Every hidden number: the opening stocks, two of them in tanks without a gauge, the unit's yields and heat, and each cargo.
/// The ranges keep both product tanks filled, so that a quarter of one can always be shipped.
pub fn knobs() -> Vec<Knob> {
    let knob = |name: String, usual, range, gauged| Knob { name, usual, range, gauged };
    let mut knobs = vec![
        knob("tank-1/oil-umol".into(), 8_000_000, (6_000_000, 9_500_000), true),
        knob("tank-1/extra-sulfur-umol".into(), 0, (0, 200_000), true),
        knob("tank-2/hydrogen-umol".into(), LIMITS.hydrogen_umol, (20_000_000, 40_000_000), true),
        knob("tank-3/naphtha-umol".into(), 0, (200_000, 1_000_000), true),
        knob("tank-3/distillate-umol".into(), 0, (200_000, 1_000_000), true),
        knob("tank-4/residue-umol".into(), 0, (200_000, 800_000), true),
        knob("tank-101/oil-umol".into(), 0, (1_000_000, 9_000_000), false),
        knob("tank-102/oil-umol".into(), 0, (1_000_000, 9_000_000), false),
        knob("unit/severity-per-mille".into(), 0, (0, 1000), true),
        knob("unit/heat-j-per-hour".into(), 10_000_000, (10_000_000, 40_000_000), false),
    ];
    for k in 1..=CARGOES {
        knobs.push(knob(format!("cargo-{k}/oil-umol"), USUAL_OIL, OIL_LOTS.into(), true));
        knobs.push(knob(format!("cargo-{k}/hydrogen-umol"), USUAL_OIL * 15 / 4, HYDROGEN_LOTS.into(), true));
        knobs.push(knob(format!("cargo-{k}/delay-minutes"), 0, (0, 600), true));
    }
    knobs
}

/// How the tanks' gauges read.
#[derive(Clone)]
pub enum Gauges {
    True,
    #[allow(dead_code, reason = "the twin worlds use it")]
    Off,
    /// Each reading has an error of its own, which makes it say what this list says: one row for each sample.
    #[allow(dead_code, reason = "the twin worlds use it")]
    Taped(Arc<Vec<[i128; 4]>>),
    /// True, but these samples are never taken.
    #[allow(dead_code, reason = "the planner's tests use it")]
    Missing(Arc<Vec<u64>>),
}

/// A fault planted on purpose, to see that the twin worlds find it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code, reason = "the twin worlds use it")]
pub enum Leak {
    /// The text of a refusal also says what tank 1 holds.
    RefusalText,
    /// A laboratory result about tank 1 also carries the true mass.
    LabResult,
    /// Of every load, one grain (a nanomole of hydrogen atoms) leaves without being written down.
    Grain,
    /// A shipment from an empty tank is refused. Whoever lifts a little at a time and then asks for a shipment learns what the tank held.
    EmptyTank,
}

/// How long a season is, how many wakes a seat has, and what the books have room for.
#[derive(Clone, Copy)]
pub struct Span {
    pub days: i64,
    pub wakes: u32,
    pub caps: Caps,
}
impl Span {
    pub const MONTH: Self = Self { days: END.0 / DAY_NS, wakes: 100, caps: Caps::NONE };
}

/// What a season keeps from its seats.
#[derive(Clone)]
pub struct Secret {
    pub span: Span,
    /// In the order of `knobs`.
    pub hidden: Vec<i64>,
    pub gauges: Gauges,
    pub leak: Option<Leak>,
    /// Days on which no barge comes, so that nothing leaves tanks 3 and 4.
    pub closed: Vec<i64>,
    /// Outages and prices, which the usual month has none of, and cargoes beside the nine. An outage begins on a full hour.
    pub outside: Vec<(SimTimeNs, Event)>,
}
impl Secret {
    /// The usual month.
    pub fn usual() -> Self {
        let hidden = knobs().iter().map(|knob| knob.usual).collect();
        Self { span: Span::MONTH, hidden, gauges: Gauges::True, leak: None, closed: Vec::new(), outside: Vec::new() }
    }
    pub fn get(&self, name: &str) -> i64 {
        self.hidden[Self::place(name)]
    }
    fn place(name: &str) -> usize {
        knobs().iter().position(|knob| knob.name == name).expect("a knob of this season")
    }
    /// Whether the seats are told in the morning what the days to come bring.
    pub fn tells_ahead(&self) -> bool {
        self.outside.iter().any(|(_, event)| matches!(event, Event::Outlook { .. }))
    }
    #[allow(dead_code, reason = "the planner's tests use it")]
    pub fn with(mut self, name: &str, value: i64) -> Self {
        self.hidden[Self::place(name)] = value;
        self
    }
}

#[derive(Clone, Debug)]
pub enum Action {
    Rate(u64),
    Mode { distillate: bool },
    /// Ship this many quarters of a tank's stock.
    Ship { tank: u8, quarters: u8 },
    /// Load this much from a tank, or all that it holds if that is less.
    Lift { tank: u8, milligrams: u64 },
    /// Change the rate and then break down: a move that is admitted and cannot run.
    Jam,
}
impl DecisionAction for Action {
    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        match self {
            Self::Rate(rate) => {
                out.field(&[0]);
                out.field(&rate.to_le_bytes());
            }
            Self::Mode { distillate } => out.field(&[1, u8::from(*distillate)]),
            Self::Ship { tank, quarters } => out.field(&[2, *tank, *quarters]),
            Self::Jam => out.field(&[3]),
            Self::Lift { tank, milligrams } => {
                out.field(&[4, *tank]);
                out.field(&milligrams.to_le_bytes());
            }
        }
        Digest32::of("forl.provisional-season.action.v1", &out.into_bytes())
    }
}

/// The delivery note of one load from tank 3 or 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loaded {
    pub at: SimTimeNs,
    pub tank: u8,
    pub mass_fg: u128,
    pub on_grade: bool,
}

impl HistoryEntry for Loaded {
    fn write(&self, out: &mut impl Fields) {
        out.field(&self.at.0.to_le_bytes());
        out.field(&[self.tank, self.on_grade.into()]);
        out.field(&self.mass_fg.to_le_bytes());
    }
}

/// When a cargo landed, and the oil and the hydrogen (fg) that fitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Landed(pub SimTimeNs, pub [u128; 2]);

impl HistoryEntry for Landed {
    fn write(&self, out: &mut impl Fields) {
        out.field(&self.0.0.to_le_bytes());
        self.1.iter().for_each(|mass| out.field(&mass.to_le_bytes()));
    }
}

/// An event that came from outside, as it was offered, whatever the plant made of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Offered(pub SimTimeNs, pub Event);

impl HistoryEntry for Offered {
    fn write(&self, out: &mut impl Fields) {
        let mut event = Encoder::new();
        self.1.write(&mut event);
        out.field(&self.0.0.to_le_bytes());
        out.field(&event.into_bytes());
    }
}

/// What the seats may change.
#[derive(Clone)]
pub struct Control<'a> {
    m: &'a Materials,
    /// The unit as it is set now. It is built again only when its mode changes.
    pub unit: StandingPlant<'a>,
    pub rate: u64,
    pub shipped: Elements,
    pub loaded: History<u64, Loaded>,
    /// The days without a barge. They are fixed at the start, and with them their digest.
    closed: Arc<[i64]>,
    closed_digest: Digest32,
    /// What the planted theft takes of every load.
    stolen: i128,
    /// The planted leak: an empty tank refuses a shipment.
    tells_empty: bool,
}

impl<'a> Control<'a> {
    fn driver(&self, rate: u64) -> scheduled::Driver<'a> {
        let mut driver = scheduled::Driver::on(self.unit.clone());
        driver.oil_umol_per_hour = rate;
        driver.hydrogen_nmol_per_hour = rate * HYDROGEN_NMOL_PER_UMOL;
        driver
    }
    fn identity(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.unit.controls().mode.as_bytes());
        out.field(&self.rate.to_le_bytes());
        self.shipped.digest_into(&mut out);
        self.loaded.write(&mut out);
        out.field(self.closed_digest.as_bytes());
        Digest32::of("forl.provisional-season.control.v2", &out.into_bytes())
    }
    fn set_rate(&mut self, rate: u64) -> Result<OperationalEffect, MoveFailure<DriverError>> {
        if rate > 2 * FULL_RATE {
            return Err(MoveFailure::Refused(DecisionRefusal::PrecheckFailed));
        }
        self.rate = rate;
        Ok(OperationalEffect::Observation(self.identity()))
    }
    fn no_barge(&self, state: &OperationalState<'a>) -> bool {
        self.closed.contains(&(state.now().0 / DAY_NS))
    }
    /// Whether the tank held anything is for the gauge to tell, not for the answer, as with a lift.
    fn ship(
        &mut self,
        state: &mut OperationalState<'a>,
        number: u8,
        quarters: u8,
    ) -> Result<OperationalEffect, MoveFailure<DriverError>> {
        let stock = state.farm().tank(&tank(number)).map(|tank| tank.mass_fg()).unwrap_or_default();
        if !(3..=4).contains(&number) || !(1..=4).contains(&quarters) || self.no_barge(state) || (stock == 0 && self.tells_empty) {
            return Err(MoveFailure::Refused(DecisionRefusal::PrecheckFailed));
        }
        if stock == 0 {
            return Ok(OperationalEffect::Observation(self.identity()));
        }
        let quarters = u64::from(quarters);
        self.load(state, number, DrawFraction::new(quarters, 4 - quarters).unwrap())
    }
    /// Whether the tank held as much as was asked is for the gauge to tell, not for the answer.
    fn lift(
        &mut self,
        state: &mut OperationalState<'a>,
        number: u8,
        milligrams: u64,
    ) -> Result<OperationalEffect, MoveFailure<DriverError>> {
        if !(3..=4).contains(&number) || self.no_barge(state) {
            return Err(MoveFailure::Refused(DecisionRefusal::PrecheckFailed));
        }
        let stock = mass(state, number);
        let taken = (u128::from(milligrams) * (FG_PER_GRAM / 1000)).min(stock);
        if taken == 0 {
            return Ok(OperationalEffect::Observation(self.identity()));
        }
        let weight = |fg: u128| u64::try_from(fg).map_err(|_| MoveFailure::Fatal(DriverError::Overflow));
        self.load(state, number, DrawFraction::new(weight(taken)?, weight(stock - taken)?).unwrap())
    }
    fn load(
        &mut self,
        state: &mut OperationalState<'a>,
        number: u8,
        fraction: DrawFraction,
    ) -> Result<OperationalEffect, MoveFailure<DriverError>> {
        let operation = BoundaryOperation {
            at: state.now(),
            expected_head: state.head(),
            receipts: Vec::new(),
            draws: vec![BoundaryDraw {
                id: ReferenceKind::parse(&format!("ship-tank-{number}")).unwrap(),
                source: tank(number),
                fraction,
                required_spec: None,
                destination: BoundaryDestination::Export,
            }],
        };
        let m = self.m;
        let (before, on_grade) = (mass(state, number), number != 3 || on_grade(m, state));
        let result = self.unit.with(|graph, _| {
            let context = BoundaryContext { graph, layout: &m.layout, weights: &m.weights };
            Ok(state.settle_boundary(context, operation))
        })
        .map_err(|error| MoveFailure::Fatal(DriverError::Process(error)))?
        .map_err(|error| MoveFailure::Fatal(DriverError::Boundary(error)))?;
        for contents in result.exports.values() {
            self.shipped.add(m, contents.inventory());
            self.shipped.0[1] -= self.stolen;
        }
        let mass_fg = before - mass(state, number);
        self.loaded.push(Loaded { at: state.now(), tank: number, mass_fg, on_grade });
        Ok(OperationalEffect::Logistics(result))
    }
    fn set_mode(
        &mut self,
        state: &mut OperationalState<'a>,
        distillate: bool,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<DriverError>> {
        let change = plain("mode", state.now(), PriorityClass::Commit, scheduled::Action::Mode { distillate });
        let mut driver = self.driver(self.rate);
        let done = driver.handle_event(state, &change, meter).map_err(MoveFailure::Fatal)?;
        self.unit = driver.into_plant();
        Ok(done.effect)
    }
}

fn unit_claim() -> ResourceClaim {
    ResourceClaim::named("unit", "HCU")
}

impl<'a> DecisionAdapter<'a, Action> for Control<'a> {
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        self.identity()
    }
    fn claims(
        &self,
        _: &OperationalState<'a>,
        wake: &WakeContext,
        action: &Action,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ResourceClaim>, MoveFailure<DriverError>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        // The planner may send residue away as well, so two seats can ask for tank 4 at one instant.
        if matches!(action, Action::Ship { tank: 4, .. }) && wake.role() == "Planner" {
            return Ok(vec![ResourceClaim::named("tank", "4")]);
        }
        let (role, claim) = match action {
            Action::Rate(_) | Action::Mode { .. } | Action::Jam => ("Planner", unit_claim()),
            Action::Ship { tank, .. } | Action::Lift { tank, .. } => {
                ("Scheduler", ResourceClaim::named("tank", &tank.to_string()))
            }
        };
        if wake.role() != role {
            return Err(MoveFailure::Refused(DecisionRefusal::AccessDenied));
        }
        Ok(vec![claim])
    }
    fn apply(
        &mut self,
        state: &mut OperationalState<'a>,
        _: &WakeContext,
        action: &Action,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<DriverError>> {
        match *action {
            Action::Rate(rate) => self.set_rate(rate),
            Action::Jam => {
                self.set_rate(1)?;
                Err(MoveFailure::Fatal(DriverError::UnsupportedStock))
            }
            Action::Ship { tank, quarters } => self.ship(state, tank, quarters),
            Action::Lift { tank, milligrams } => self.lift(state, tank, milligrams),
            // The unit already runs that way.
            Action::Mode { distillate } if distillate == (self.unit.controls().mode == "distillate") => {
                Ok(OperationalEffect::Observation(self.identity()))
            }
            Action::Mode { distillate } => self.set_mode(state, distillate, meter),
        }
    }
}

impl<'a> OrderAdapter<'a> for Control<'a> {
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        self.identity()
    }
    fn apply(
        &mut self,
        state: &mut OperationalState<'a>,
        _: &StandingOrder,
        action: &BoundedAction,
        _: OrderActionKind,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<DriverError>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        // A set point is a rate. A recipe is a mode and a rate.
        let (mode, rate) = match action.body.bytes[..] {
            [mode, ref rate @ ..] if rate.len() == 8 => (Some(mode == 1), rate),
            ref rate => (None, rate),
        };
        let Ok(rate) = rate.try_into().map(u64::from_le_bytes) else {
            return Err(MoveFailure::Refused(DecisionRefusal::PrecheckFailed));
        };
        let set = self.set_rate(rate)?;
        match mode {
            Some(distillate) if distillate != (self.unit.controls().mode == "distillate") => self.set_mode(state, distillate, meter),
            _ => Ok(set),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A ship with oil and hydrogen. What does not fit stays on board.
    Cargo { oil_umol: i64, hydrogen_umol: i64 },
    /// Read the four tanks, and again six hours later.
    Gauge(u64),
    /// The unit breaks down and stands still for so many hours.
    #[allow(dead_code, reason = "the casts use it")]
    Outage { hours: i64 },
    /// The prices of a day, in the order oil, hydrogen, product, residue.
    #[allow(dead_code, reason = "the casts use it")]
    Quote { day: u64, prices: [i128; 4] },
    /// What everybody is told in the morning about the days to come, today first: the price of the product, and whether a barge comes.
    #[allow(dead_code, reason = "the casts use it")]
    Outlook { day: u64, product: Vec<i128>, barges: Vec<bool> },
}
impl HistoryEntry for Event {
    fn write(&self, out: &mut impl Fields) {
        match self {
            Self::Cargo { oil_umol, hydrogen_umol } => {
                out.field(&[0]);
                [oil_umol, hydrogen_umol].iter().for_each(|lot| out.field(&lot.to_le_bytes()));
            }
            Self::Gauge(sample) => {
                out.field(&[1]);
                out.field(&sample.to_le_bytes());
            }
            Self::Outage { hours } => {
                out.field(&[2]);
                out.field(&hours.to_le_bytes());
            }
            Self::Quote { day, prices } => {
                out.field(&[3]);
                out.field(&day.to_le_bytes());
                prices.iter().for_each(|price| out.field(&price.to_le_bytes()));
            }
            Self::Outlook { day, product, barges } => {
                out.field(&[4]);
                out.field(&day.to_le_bytes());
                product.iter().for_each(|price| out.field(&price.to_le_bytes()));
                barges.iter().for_each(|comes| out.field(&[u8::from(*comes)]));
            }
        }
    }
}

/// The rate of one hour. The plant sets it when the hour or the plan changes, never in between, so a cut inside an hour
/// changes nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Running {
    hour: i64,
    plan: u64,
    rate: u64,
}

#[derive(Clone)]
pub struct Plant<'a> {
    m: &'a Materials,
    pub running: Option<Running>,
    /// What the tanks and the units held at the start.
    pub opened: Arc<Elements>,
    pub received: Elements,
    pub exported: Elements,
    /// By how much the unit has changed tanks 1 to 4 and the gas in its own buffer (fg), as naphtha and as distillate.
    pub ran: [[i128; 5]; 2],
    pub landed: History<u64, Landed>,
    /// Everything that came from outside.
    pub outside: History<u64, Offered>,
    /// The unit stands still until then.
    pub down_until: Option<SimTimeNs>,
    pub gauges: Gauges,
    /// The last instant at which the gauges are read.
    end: SimTimeNs,
    leak: Option<Leak>,
    /// What tank 1 holds, kept for the planted fault only.
    seen_fg: u128,
}

impl Plant<'_> {
    /// One digest for the events that came from outside: cargoes, outages and prices. No move can change it. It leaves out what a month fixes
    /// at its start: the opening stocks, the gauges, a leak and the days without a barge.
    #[allow(dead_code, reason = "the casts use it")]
    pub fn exogenous(&self) -> Digest32 {
        self.outside.head()
    }
    /// The planned rate, or what the feed, the hydrogen and the room in the tanks allow for the whole hour.
    fn running(&self, control: &Control<'_>, state: &OperationalState<'_>) -> Result<Running, DriverError> {
        let hour = state.now().0.div_euclid(HOUR_NS);
        match self.running {
            Some(running) if running.hour == hour && running.plan == control.rate => return Ok(running),
            _ => {}
        }
        if self.down_until.is_some_and(|end| state.now() < end) {
            return Ok(Running { hour, plan: control.rate, rate: 0 });
        }
        let stock = |number: u8| state.farm().tank(&tank(number)).ok_or(DriverError::UnsupportedStock);
        let amount = |number: u8, component: ComponentIx| -> Result<u64, DriverError> {
            let quanta = match stock(number)?.inventory().rows().get(&component) {
                Some(MaterialAmount::Attributed { bulk_umol, .. }) => i128::from(bulk_umol[0]),
                Some(MaterialAmount::Species { umol, carry_nmol }) => i128::from(*umol) * 1000 + i128::from(*carry_nmol),
                None => 0,
            };
            u64::try_from(quanta).map_err(|_| DriverError::UnsupportedStock)
        };
        let room = |number: u8, capacity: u128| -> Result<u64, DriverError> {
            let free = capacity.saturating_sub(stock(number)?.mass_fg() + SPARE_ROOM_FG) / FEED_FG_PER_UMOL;
            u64::try_from(free).map_err(|_| DriverError::Overflow)
        };
        let rate = control
            .rate
            .min(amount(1, HEAVY)? / 24)
            .min(amount(2, H2)? / HYDROGEN_NMOL_PER_UMOL)
            .min(room(3, LIMITS.product_capacity_fg)?)
            .min(room(4, LIMITS.residue_capacity_fg)?);
        Ok(Running { hour, plan: control.rate, rate })
    }
}

fn plain<T: Clone>(name: &str, at: SimTimeNs, class: PriorityClass, payload: T) -> ScheduledEvent<T> {
    let id = StableId::logical("forl.provisional-season.event.v1", &[name.as_bytes(), &at.0.to_le_bytes()]);
    ScheduledEvent::new(EventKey { t: at, class, id }, WithinClass::Stable, id.0, payload)
}

#[allow(dead_code, reason = "the tests use it")]
pub fn cargo(name: &str, at: i64) -> ScheduledEvent<Event> {
    let lot = Event::Cargo { oil_umol: USUAL_OIL, hydrogen_umol: USUAL_OIL * 15 / 4 };
    plain(name, SimTimeNs(at), PriorityClass::Exogenous, lot)
}

impl<'a> SyntheticPlant<'a> for Plant<'a> {
    type Event = Event;
    type Action = Action;
    type Control = Control<'a>;
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.m.layout.digest().as_bytes());
        out.field(self.m.weights.digest().as_bytes());
        out.field(&self.m.caloric.identity_bytes());
        if let Some(running) = self.running {
            out.field(&running.hour.to_le_bytes());
            out.field(&running.plan.to_le_bytes());
            out.field(&running.rate.to_le_bytes());
        }
        self.received.digest_into(&mut out);
        self.exported.digest_into(&mut out);
        self.ran.iter().flatten().for_each(|change| out.field(&change.to_le_bytes()));
        self.landed.write(&mut out);
        self.outside.write(&mut out);
        if let Some(end) = self.down_until {
            out.field(&end.0.to_le_bytes());
        }
        Digest32::of("forl.provisional-season.plant.v2", &out.into_bytes())
    }
    fn period_context(&self) -> PeriodContext<'_> {
        PeriodContext { layout: &self.m.layout, weights: &self.m.weights }
    }
    fn action(&self, verb: &VerbId, args: &TypedArgs) -> Option<Action> {
        if args.0.schema != format!("forl.provisional-season.{}", verb.as_str()) || args.0.version != 1 {
            return None;
        }
        match (verb.as_str(), &args.0.bytes[..]) {
            ("set-rate", bytes) => Some(Action::Rate(u64::from_le_bytes(bytes.try_into().ok()?))),
            ("set-mode", &[mode @ 0..=1]) => Some(Action::Mode { distillate: mode == 1 }),
            ("ship", &[tank, quarters]) => Some(Action::Ship { tank, quarters }),
            ("lift", &[tank, ref mass @ ..]) => {
                Some(Action::Lift { tank, milligrams: u64::from_le_bytes(mass.try_into().ok()?) })
            }
            ("jam", []) => Some(Action::Jam),
            _ => None,
        }
    }
    fn refusal(error: &DriverError) -> Option<(u16, &'static str)> {
        let code = match error {
            DriverError::Budget(stop) => RunError::<()>::Stopped(*stop).refusal_code(),
            DriverError::Process(error) => error.refusal_code_with(ExampleError::refusal_code),
            _ => None,
        };
        code.map(|code| (code, "forl-flowsheet"))
    }
    fn reason(&self, action: &Action, refusal: &DecisionRefusal) -> String {
        let rule = match (action, refusal) {
            (_, DecisionRefusal::AccessDenied) => "another role decides this".to_owned(),
            (Action::Rate(_), _) => format!("the unit runs at {} umol of oil an hour at most", 2 * FULL_RATE),
            (Action::Lift { .. }, _) => "a lift takes from tank 3 or 4, on a day with a barge".to_owned(),
            (Action::Ship { tank: 3..=4, quarters: 1..=4 }, _) => "a ship takes from tank 3 or 4, on a day with a barge".to_owned(),
            (Action::Ship { .. }, _) => "a ship takes one to four quarters of tank 3 or 4".to_owned(),
            _ => "the plant refuses this".to_owned(),
        };
        match self.leak {
            Some(Leak::RefusalText) => format!("{rule}; tank 1 holds {} fg", self.seen_fg),
            _ => rule,
        }
    }
    fn next_interval_boundary(
        &self,
        control: &Control<'a>,
        state: &OperationalState<'a>,
        meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, DriverError> {
        control.driver(0).next_interval_boundary(state, meter)
    }
    fn settle_interval(
        &mut self,
        control: &Control<'a>,
        state: &mut OperationalState<'a>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, DriverError> {
        let running = self.running(control, state)?;
        let before = stocks_fg(self.m, state);
        let result = control.driver(running.rate).settle_interval(state, end, meter)?;
        let changed = &mut self.ran[usize::from(control.unit.controls().mode == "distillate")];
        for ((after, before), change) in stocks_fg(self.m, state).into_iter().zip(before).zip(changed) {
            *change += after - before;
        }
        self.running = Some(running);
        self.seen_fg = state.farm().tank(&tank(1)).map_or(0, |tank| tank.mass_fg());
        for stream in result.exports.values() {
            self.exported.add(self.m, &stream.inventory);
        }
        Ok(result)
    }
    fn handle_event(
        &mut self,
        control: &Control<'a>,
        state: &mut OperationalState<'a>,
        timeline: &mut ObservationTimeline,
        event: &ScheduledEvent<Event>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Event>, DriverError> {
        let now = state.now();
        if !matches!(event.payload(), Event::Gauge(_)) {
            self.outside.push(Offered(now, event.payload().clone()));
        }
        match event.payload() {
            Event::Outage { hours } => {
                let end = SimTimeNs(now.0 + hours * HOUR_NS);
                self.down_until = self.down_until.max(Some(end));
                Ok(EventOutcome { effect: OperationalEffect::Observation(event.digest()), generated: Vec::new() })
            }
            Event::Quote { day, prices } => {
                tell(timeline, now, *day, (1..).zip(prices).map(|(number, price)| (price_channel(number), *price)));
                Ok(EventOutcome { effect: OperationalEffect::Observation(event.digest()), generated: Vec::new() })
            }
            Event::Outlook { day, product, barges } => {
                let product = product.iter().enumerate().map(|(days, price)| (product_ahead(days), *price));
                let barges = barges.iter().enumerate().map(|(days, comes)| (barges_ahead(days), i128::from(*comes)));
                tell(timeline, now, *day, product.chain(barges));
                Ok(EventOutcome { effect: OperationalEffect::Observation(event.digest()), generated: Vec::new() })
            }
            Event::Cargo { oil_umol, hydrogen_umol } => {
                let fits = |capacity: u128, held: u128, lot: i64, fg_per_umol: u128| {
                    let room = capacity.saturating_sub(held + SPARE_ROOM_FG) / fg_per_umol;
                    lot.min(i64::try_from(room).unwrap_or(i64::MAX))
                };
                let oil_umol = fits(FEED_CAPACITY_FG, mass(state, 1), *oil_umol, FEED_FG_PER_UMOL);
                // The gas carries a little nitrogen, so hydrogen counts as twice its weight.
                let hydrogen_umol = fits(HYDROGEN_CAPACITY_FG, mass(state, 2), *hydrogen_umol, 4_000_000_000);
                if oil_umol <= 0 && hydrogen_umol <= 0 {
                    // Both tanks are full, or the ship is empty. It leaves as it came.
                    self.landed.push(Landed(now, [0, 0]));
                    return Ok(EventOutcome { effect: OperationalEffect::Observation(event.digest()), generated: Vec::new() });
                }
                let cargo = scheduled::Action::CargoAndLift { lift: false, oil_umol, hydrogen_umol };
                let landing = plain("landing", now, PriorityClass::Commit, cargo);
                let before = [1, 2].map(|number| mass(state, number));
                let done = control.driver(0).handle_event(state, &landing, meter)?;
                self.landed.push(Landed(now, [0, 1].map(|k| mass(state, k as u8 + 1) - before[k])));
                if oil_umol > 0 {
                    self.received.add(self.m, &self.m.oil(oil_umol));
                }
                if hydrogen_umol > 0 {
                    self.received.add(self.m, &self.m.gas(hydrogen_umol));
                }
                Ok(EventOutcome { effect: done.effect, generated: Vec::new() })
            }
            Event::Gauge(sample) => {
                let axis = TimeAxis::Sim(timeline.world().clone());
                let stamp = QuadTemporalStamp::new(axis, (now, now), Some(now), now, now, None).unwrap();
                let missing = matches!(&self.gauges, Gauges::Missing(samples) if samples.contains(sample));
                for number in TANKS.into_iter().filter(|_| !missing) {
                    let truth = i128::try_from(mass(state, number)).unwrap();
                    let error = match &self.gauges {
                        Gauges::Taped(tape) => tape[*sample as usize][usize::from(number) - 1] - truth,
                        _ => 0,
                    };
                    let value = Rational::from_int(truth + error);
                    let key = ObservationKey { sample: *sample, revision: 0 };
                    let record = ObservationRecord::new(channel(number), key, stamp.clone(), value, false);
                    timeline.queue_observation(record).expect("one reading for each time");
                }
                if self.leak == Some(Leak::LabResult) {
                    let truth = Rational::from_int(i128::try_from(mass(state, 1)).unwrap());
                    let key = ObservationKey { sample: *sample, revision: 0 };
                    let record = ObservationRecord::new(lab(), key, stamp.clone(), truth, false);
                    timeline.queue_observation(record).expect("one result for each time");
                }
                let next = SimTimeNs(now.0 + 6 * HOUR_NS);
                let again = plain("gauge", next, PriorityClass::Collect, Event::Gauge(sample + 1));
                let generated = if next <= self.end { vec![again] } else { Vec::new() };
                Ok(EventOutcome { effect: OperationalEffect::Observation(event.digest()), generated })
            }
        }
    }
}

fn clock(name: &str, hours: i64) -> ClockSchedule {
    let declared = ClockDecl::fixed(ClockName::parse(name).unwrap(), hours * HOUR_NS, SimDurationNs(0)).unwrap();
    ClockSchedule::fixed(declared).unwrap()
}

pub fn throughput() -> OrderScope {
    OrderScope(Digest32::of("forl.provisional-season.scope.v1", b"throughput"))
}
pub fn limits() -> EnvelopeRef {
    EnvelopeRef(Digest32::of("forl.provisional-season.envelope.v1", b"up-to-the-full-rate"))
}
pub fn fallback() -> SafeFallbackRef {
    SafeFallbackRef(Digest32::of("forl.provisional-season.fallback.v1", b"quarter-rate"))
}
pub fn set_point(rate: u64) -> BoundedAction {
    BoundedAction {
        kind: ActionKind::Setpoint,
        actuator: ActuatorRef::parse("HCU-rate").unwrap(),
        body: Opaque { schema: "forl.provisional-season.rate".into(), version: 1, bytes: rate.to_le_bytes().into() },
    }
}

fn lab() -> ChannelId {
    ChannelId::parse("tank-1-lab").unwrap()
}

/// Tell whole numbers at once, each on its channel, as the news of a day.
fn tell(timeline: &mut ObservationTimeline, now: SimTimeNs, day: u64, news: impl Iterator<Item = (ChannelId, i128)>) {
    let axis = TimeAxis::Sim(timeline.world().clone());
    let stamp = QuadTemporalStamp::new(axis, (now, now), Some(now), now, now, None).unwrap();
    for (channel, number) in news {
        let key = ObservationKey { sample: day, revision: 0 };
        let record = ObservationRecord::new(channel, key, stamp.clone(), Rational::from_int(number), false);
        timeline.queue_observation(record).expect("one number for each day");
    }
}

/// The oil that tank 1 opens with.
fn feed(m: &Materials, umol: i64, extra_sulfur_umol: i64) -> StreamInventory {
    let oil = m.oil(umol);
    let rows = oil.rows().iter().map(|(&component, &amount)| match amount {
        MaterialAmount::Attributed { mut bulk_umol, ash_ug } => {
            bulk_umol[2] += extra_sulfur_umol;
            (component, MaterialAmount::Attributed { bulk_umol, ash_ug })
        }
        other => (component, other),
    });
    StreamInventory::new(&m.layout, rows, oil.traces().iter().map(|(&trace, &amount)| (trace, amount))).unwrap()
}

/// The stocks at the start. What the product tanks hold arrives before the first instant of the season.
fn stocks<'a>(m: &'a Materials, controls: Controls, secret: &Secret) -> OperationalState<'a> {
    let idle = [secret.get("tank-101/oil-umol"), secret.get("tank-102/oil-umol")];
    let mut state = scheduled::load_opening(
        m,
        StorageLimits { hydrogen_umol: secret.get("tank-2/hydrogen-umol"), ..LIMITS },
        controls,
        FarmOpening {
            feed: feed(m, secret.get("tank-1/oil-umol"), secret.get("tank-1/extra-sulfur-umol")),
            product_service: TankService::Intermediate,
            idle: idle.into_iter().filter(|umol| *umol > 0).map(|umol| m.oil(umol)).collect(),
        },
    );
    let cut = |component, umol: i64, carbon: i64| {
        let bulk_umol = [carbon * umol, (2 * carbon + 2) * umol, 0, 0, 0, 0, 0];
        (umol > 0).then_some((component, MaterialAmount::Attributed { bulk_umol, ash_ug: 0 }))
    };
    let products = [
        cut(NAPHTHA, secret.get("tank-3/naphtha-umol"), 6),
        cut(DISTILLATE, secret.get("tank-3/distillate-umol"), 12),
    ];
    let products = StreamInventory::new(&m.layout, products.into_iter().flatten(), []).unwrap();
    let residue = secret.get("tank-4/residue-umol");
    let mut receipts = Vec::new();
    if !products.rows().is_empty() {
        receipts.push((3, "products", products));
    }
    if residue > 0 {
        receipts.push((4, "residue", m.oil(residue)));
    }
    if !receipts.is_empty() {
        let arrival = |(number, class, inventory): (u8, &str, StreamInventory)| TankArrival {
            id: ReferenceKind::parse(&format!("opening-tank-{number}")).unwrap(),
            tank: tank(number),
            segregation: SegClassId::parse(class).unwrap(),
            contents: TankContents::plain(inventory),
        };
        let operation = BoundaryOperation {
            at: state.now(),
            expected_head: state.head(),
            receipts: receipts.into_iter().map(arrival).collect(),
            draws: Vec::new(),
        };
        scheduled::with_plant(m, controls, |graph, _| {
            let context = BoundaryContext { graph, layout: &m.layout, weights: &m.weights };
            Ok(state.settle_boundary(context, operation))
        })
        .unwrap()
        .unwrap();
    }
    state
}

/// The season as it opens. The same id gives the same season every time.
pub fn opening<'a>(m: &'a Materials, id: &SeasonId) -> Option<Opening<'a, Plant<'a>>> {
    opening_of(m, id, &Secret::usual())
}

/// The same season with other hidden numbers. Everything that a seat is told in advance stays as it is.
pub fn opening_of<'a>(m: &'a Materials, id: &SeasonId, secret: &Secret) -> Option<Opening<'a, Plant<'a>>> {
    if id != &season() {
        return None;
    }
    let heat = i128::from(secret.get("unit/heat-j-per-hour"));
    let controls = Controls {
        severity: secret.get("unit/severity-per-mille") as f64 / 1000.0,
        heating_capacity_rate: Some(CapacityRate::new(heat, HOUR_NS, SimTimeNs(0)).unwrap()),
        ..scheduled::scheduled_controls()
    };
    let state = stocks(m, controls, secret);
    let plant = Plant {
        m,
        running: None,
        opened: Arc::new(Elements::held(m, &state)),
        received: Elements::none(),
        exported: Elements::none(),
        ran: [[0; 5]; 2],
        landed: History::new("forl.provisional-season.landed.v1"),
        outside: History::new("forl.provisional-season.exogenous.v2"),
        down_until: None,
        gauges: secret.gauges.clone(),
        end: SimTimeNs(secret.span.days * DAY_NS),
        leak: secret.leak,
        seen_fg: state.farm().tank(&tank(1)).unwrap().mass_fg(),
    };
    let readers = |seats: &[SeatId]| AccessClass::SeatRestricted(seats.iter().cloned().collect::<BTreeSet<_>>());
    let mut channels = Vec::from(TANKS.map(|number| ChannelDefinition {
        channel: channel(number),
        access: if number < 3 { readers(&[planner()]) } else { readers(&[planner(), scheduler()]) },
        freshness: FreshnessPolicy::Unlimited,
    }));
    if secret.leak == Some(Leak::LabResult) {
        let freshness = FreshnessPolicy::Unlimited;
        channels.push(ChannelDefinition { channel: lab(), access: readers(&[planner()]), freshness });
    }
    if secret.outside.iter().any(|(_, event)| matches!(event, Event::Quote { .. })) {
        channels.extend(TANKS.map(|number| ChannelDefinition {
            channel: price_channel(number),
            access: readers(&[planner()]),
            freshness: FreshnessPolicy::Unlimited,
        }));
    }
    if secret.tells_ahead() {
        channels.extend((0..=AHEAD).flat_map(|days| [product_ahead(days), barges_ahead(days)]).map(|channel| ChannelDefinition {
            channel,
            access: readers(&[planner(), scheduler()]),
            freshness: FreshnessPolicy::Unlimited,
        }));
    }
    let seat = |seat, role: &str, max_moves_per_wake, routine, on_request| SeatPlan {
        seat,
        role: role.into(),
        max_moves_per_wake,
        wakes_per_season: secret.span.wakes,
        routine,
        on_request,
    };
    let product_level = ChannelDomain {
        lo: Some(Rational::from_int(0)),
        hi: Some(Rational::from_int(LIMITS.product_capacity_fg as i128)),
        integer: true,
        max_age_ns: DAY_NS as u64,
    };
    let mut events = Vec::new();
    if !matches!(secret.gauges, Gauges::Off) {
        events.push(plain("gauge", SimTimeNs(0), PriorityClass::Collect, Event::Gauge(0)));
    }
    events.extend((1..=CARGOES).map(|k| {
        let of = |what: &str| secret.get(&format!("cargo-{k}/{what}"));
        let at = SimTimeNs(3 * k * DAY_NS + of("delay-minutes") * 60_000_000_000);
        let lot = Event::Cargo { oil_umol: of("oil-umol"), hydrogen_umol: of("hydrogen-umol") };
        plain("cargo", at, PriorityClass::Exogenous, lot)
    }));
    events.extend(secret.outside.iter().map(|(at, event)| {
        let name = match event {
            Event::Quote { .. } => "quote",
            Event::Outlook { .. } => "outlook",
            Event::Cargo { .. } => "cargo",
            _ => "outage",
        };
        plain(name, *at, PriorityClass::Exogenous, event.clone())
    }));
    let day = |day: i64| (SimTimeNs(day * DAY_NS), ReferenceKind::parse(&format!("day-{day:02}")).unwrap());
    let mut closed = Encoder::new();
    secret.closed.iter().for_each(|day| closed.field(&day.to_le_bytes()));
    Some(Opening {
        world: WorldId::parse("provisional-season").unwrap(),
        state,
        plant,
        control: Control {
            m,
            unit: StandingPlant::with_charge_model(m, controls, scheduled::CHARGE_MODEL),
            rate: FULL_RATE,
            shipped: Elements::none(),
            loaded: History::new("forl.provisional-season.loaded.v1"),
            closed: secret.closed.clone().into(),
            closed_digest: Digest32::of("forl.provisional-season.closed.v1", &closed.into_bytes()),
            stolen: i128::from(secret.leak == Some(Leak::Grain)),
            tells_empty: secret.leak == Some(Leak::EmptyTank),
        },
        channels,
        roles: vec!["Planner".into(), "Scheduler".into()],
        seats: vec![
            seat(planner(), "Planner", 2, vec![clock("day", 24)], vec![clock("hour", 1)]),
            seat(scheduler(), "Scheduler", 3, vec![clock("shift", 12)], Vec::new()),
        ],
        scopes: vec![ScopePlan { clock: clock("hour", 1), scope: CommandScope {
            definition: ScopeDefinition {
                scope: throughput(),
                seats: [planner()].into(),
                domains: [(channel_ref(), product_level)].into(),
                actions: vec![set_point(FULL_RATE / 2), set_point(FULL_RATE)],
                limits: limits(),
                fallback: fallback(),
                fallback_action: set_point(FULL_RATE / 4),
                reference_action: set_point(FULL_RATE),
                critical: Vec::new(),
            },
            claims: vec![unit_claim()],
        } }],
        clocks: ClockSet::new(vec![clock("ops", 1)]).unwrap(),
        events,
        closes: (1..=secret.span.days).map(day).collect(),
        end: SimTimeNs(secret.span.days * DAY_NS),
        caps: secret.span.caps,
    })
}

pub fn channel_ref() -> ChannelRef {
    ChannelRef::parse(channel(3).as_str()).unwrap()
}

/// "Run at half rate while the product tank holds at least 250 g", until `expires`. Below that the scope's fallback runs.
pub fn half_rate_order(expires: SimTimeNs) -> StandingOrder {
    let enough = Comparison {
        terms: vec![(channel_ref(), Rational::from_int(1))],
        op: CmpOp::Ge,
        rhs: Rational::from_int(SLOW_DOWN_AT_FG),
    };
    StandingOrder {
        id: StandingOrderId::parse("half-rate-1").unwrap(),
        seat: planner(),
        scope: throughput(),
        rule: PolicyIr {
            inputs: vec![channel_ref()],
            outputs: vec![ActuatorRef::parse("HCU-rate").unwrap()],
            rules: vec![GuardAction {
                guard: Guard { comparisons: vec![enough] },
                action: set_point(FULL_RATE / 2),
            }],
            counters: Vec::new(),
        },
        limits: limits(),
        escalate_when: vec![WakeTrigger::OrderExpiring { order: StandingOrderId::parse("half-rate-1").unwrap() }],
        critical: Vec::new(),
        expires,
        renew_lead_ns: SimDurationNs(12 * HOUR_NS),
        fallback: fallback(),
        cost_bound: IrCost(64),
    }
}

pub type Simulation<'a> = OperationalSimulation<'a, Host<'a, Plant<'a>>>;
pub type Runner<'a> = ProvisionalRunner<'a, Plant<'a>>;

pub fn runner(m: &Materials) -> Runner<'_> {
    ProvisionalRunner::new(move |id| opening(m, id))
}

#[allow(dead_code, reason = "the twin worlds use it")]
pub fn runner_of(m: &Materials, secret: Secret) -> Runner<'_> {
    ProvisionalRunner::new(move |id| opening_of(m, id, &secret))
}

/// The mass in a tank, in femtograms.
pub fn mass(state: &OperationalState<'_>, number: u8) -> u128 {
    state.farm().tank(&tank(number)).unwrap().mass_fg()
}

/// What the tanks 1 to 4 and the unit's gas buffer hold, in femtograms.
pub fn stocks_fg(m: &Materials, state: &OperationalState<'_>) -> [i128; 5] {
    let buffers = state.process().holdups.iter().filter(|(unit, _)| is_buffer(unit));
    let gas = buffers.flat_map(|(_, holdups)| holdups).map(|holdup| weight(m, &holdup.inventory)).sum();
    let [oil, hydrogen, product, residue] = TANKS.map(|number| mass(state, number) as i128);
    [oil, hydrogen, product, residue, gas]
}

/// One of tanks 1 to 4.
pub fn is_valued(id: &forl_tankage::TankId) -> bool {
    TANKS.iter().any(|&number| tank(number) == *id)
}

/// The unit's off-gas waits here until it leaves.
pub fn is_buffer(unit: &impl std::fmt::Debug) -> bool {
    format!("{unit:?}").contains("/BUFFER-")
}

pub fn weight(m: &Materials, stock: &StreamInventory) -> i128 {
    m.weights.mass_fg(&stock.elements(&m.layout).expect("a stock of this plant")).expect("a small mass")
}

/// Whether what tank 3 holds can be sold as naphtha or as distillate: one of the two is 65% of its weight. The planner is not told.
pub fn on_grade(m: &Materials, state: &OperationalState<'_>) -> bool {
    let held = state.farm().tank(&tank(3)).expect("a tank of this farm").inventory();
    let cuts = [NAPHTHA, DISTILLATE].map(|component| {
        let row = held.rows().get(&component).map(|&amount| (component, amount));
        weight(m, &StreamInventory::new(&m.layout, row, []).expect("a part of a stock"))
    });
    cuts.iter().max().is_some_and(|most| most * 100 >= (cuts[0] + cuts[1]) * 65)
}

/// What is missing or left over, counted by the plant's own list of everything that came in and went out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Residual {
    /// The largest difference of any element (nmol) or of ash (µg).
    pub element: i128,
    pub mass_fg: i128,
    pub energy_j: i128,
    /// The sum of the absolute differences of every unit in every settled interval so far.
    pub every_interval_j: i128,
}

pub fn residual(world: &Simulation<'_>) -> Residual {
    let (host, state) = (world.driver(), world.state());
    let (plant, control) = (host.plant(), host.control());
    let m = plant.m;
    let now = Elements::held(m, state);
    let missing: Vec<i128> = (0..now.0.len())
        .map(|k| plant.opened.0[k] + plant.received.0[k] - plant.exported.0[k] - control.shipped.0[k] - now.0[k])
        .collect();
    let energy = &state.process_sequence().totals().energy;
    Residual {
        element: missing.iter().copied().max_by_key(|amount| amount.abs()).unwrap(),
        mass_fg: Elements(missing).mass_fg(m),
        energy_j: energy.opening_holdup_j + energy.boundary_inlet_j + energy.heat_into_plant_j
            - energy.shaft_work_by_plant_j
            - energy.boundary_outlet_j
            - energy.boundary_sink_j
            - energy.closing_holdup_j,
        every_interval_j: energy.cumulative_abs_residual_j,
    }
}

/// One call of the contract.
#[allow(clippy::large_enum_variant, reason = "a value lives for one step; boxing would only add an allocation")]
#[derive(Clone, Debug)]
pub enum Call {
    Until(SimTimeNs),
    /// Ask who is awake, and expect these seats.
    Wakes(Vec<SeatId>),
    Move(SeatId, AgentMove),
}
impl Call {
    pub fn name(&self) -> String {
        match self {
            Self::Until(_) => "advance".into(),
            Self::Wakes(seats) => format!("wakes:{}", seats.len()),
            Self::Move(seat, AgentMove::Decide(card)) => format!("{}:{}", seat.as_str(), card.verb.as_str()),
            Self::Move(seat, AgentMove::Order(_)) => format!("{}:order", seat.as_str()),
            Self::Move(seat, _) => format!("{}:abstain", seat.as_str()),
        }
    }
}

pub const BUDGET: WorkBudget = WorkBudget { units: WorkUnits(1_000_000) };

pub fn perform(runner: &mut dyn WorldRunner, call: &Call) -> Result<(), Box<Refusal>> {
    match call {
        Call::Until(at) => runner.advance_until(*at, &BUDGET).map(|step| assert_eq!(step.t, *at)),
        Call::Wakes(expected) => runner.advance_to_next_wake(&BUDGET).map(|wakes| assert_eq!(&wakes.seats, expected)),
        Call::Move(seat, mv) => runner.apply_checked(seat, mv.clone()).map(|_| ()),
    }
}

pub fn abstain(wake_on: Option<WakeTrigger>) -> AgentMove {
    AgentMove::Abstain { reason: AbstainReason::parse("nothing-to-change").unwrap(), wake_on }
}

pub fn card(seat: SeatId, at: SimTimeNs, verb: &str, bytes: Vec<u8>, cites: &[&str]) -> DecisionCardLite {
    let class = DecisionClassId::parse("DC-01").unwrap();
    DecisionCardLite {
        id: CardId::parse(&format!("{}-{}-{verb}", seat.as_str(), at.0)).unwrap(),
        seat,
        as_of: at,
        class: class.clone(),
        verb: VerbId::parse(verb).unwrap(),
        args: TypedArgs(Opaque { schema: format!("forl.provisional-season.{verb}"), version: 1, bytes }),
        alternatives: Vec::new(),
        slots: Vec::new(),
        flip_conditions: Vec::new(),
        authority: AuthorityClass {
            class,
            level: AutonomyRank::new(1).unwrap(),
            actor: AgentPrincipal::parse("scripted-seat").unwrap(),
            approver: SimPrincipalId::parse("scripted-approver").unwrap(),
            scope: ScopeRef(Digest32::of("forl.provisional-season.authority.v1", b"month")),
            effect: EffectId::parse("synthetic-only").unwrap(),
        },
        cites: cites.iter().map(|cite| ObsRef::parse(cite).unwrap()).collect(),
    }
}

/// When the order that the planner installs on day 21 ends.
const ORDER_ENDS: SimTimeNs = SimTimeNs(24 * DAY_NS);

/// The scripted moves of a seat at one of its wakes.
pub fn moves(seat: &SeatId, at: SimTimeNs) -> Vec<AgentMove> {
    let decide =
        |verb: &str, bytes: Vec<u8>, cites: &[&str]| AgentMove::Decide(card(seat.clone(), at, verb, bytes, cites));
    let (day, shift) = (at.0 / DAY_NS, at.0 / (12 * HOUR_NS));
    let mut moves = Vec::new();
    if seat == &planner() {
        match day % 5 {
            2 => moves.push(decide("set-mode", vec![1], &[])),
            4 => moves.push(decide("set-mode", vec![0], &[])),
            _ => {}
        }
        let rate = match day {
            6 => Some(FULL_RATE * 3 / 5),
            13 => Some(FULL_RATE * 6 / 5),
            20 | 25 => Some(FULL_RATE),
            _ => None,
        };
        moves.extend(rate.map(|rate| decide("set-rate", rate.to_le_bytes().into(), &[])));
        if day == 21 {
            moves.push(AgentMove::Order(StandingOrderOp::Install(half_rate_order(ORDER_ENDS))));
        }
    } else if shift > 0 {
        let reading = format!("{}:{}:0", channel(3).as_str(), at.0 / (6 * HOUR_NS));
        moves.push(decide("ship", vec![3, 3], &[&reading]));
        if shift % 2 == 0 {
            moves.push(decide("ship", vec![4, 3], &[]));
        }
    }
    if moves.is_empty() {
        moves.push(abstain(None));
    }
    moves
}

/// Thirty days, hour by hour, with stops at `extra` other instants. Every seat abstains unless it is `moving`.
pub fn script(extra: &[SimTimeNs], moving: bool) -> Vec<Call> {
    let mut times: BTreeSet<SimTimeNs> = (0..=30 * 24).map(|hour| SimTimeNs(hour * HOUR_NS)).collect();
    times.extend(extra);
    let mut calls = Vec::new();
    for at in times {
        calls.push(Call::Until(at));
        // Twelve hours before its order ends, the order asks for the planner.
        let called = |seat: &SeatId| *seat == planner() && at.0 == ORDER_ENDS.0 - 12 * HOUR_NS;
        let awake: Vec<_> = [(planner(), 24), (scheduler(), 12)]
            .into_iter()
            .filter(|(seat, hours)| at.0 % (hours * HOUR_NS) == 0 || (moving && called(seat)))
            .map(|(seat, _)| seat)
            .collect();
        if awake.is_empty() {
            continue;
        }
        calls.push(Call::Wakes(awake.clone()));
        for seat in awake {
            let round = if moving { moves(&seat, at) } else { vec![abstain(None)] };
            calls.extend(round.into_iter().map(|mv| Call::Move(seat.clone(), mv)));
        }
    }
    calls
}

/// `count` instants inside the month from a fixed seed (SplitMix64), none of them on an hour.
pub fn instants(seed: u64, count: usize) -> Vec<SimTimeNs> {
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    };
    let mut found = BTreeSet::new();
    while found.len() < count {
        let at = i64::try_from(next() % END.0 as u64).unwrap();
        if at % HOUR_NS != 0 {
            found.insert(SimTimeNs(at));
        }
    }
    found.into_iter().collect()
}

fn play(runner: &mut Runner<'_>, calls: &[Call]) -> Result<(), String> {
    for call in calls {
        perform(runner, call).map_err(|refusal| format!("{}: {refusal}", call.name()))?;
    }
    Ok(())
}

fn run(runner: &mut Runner<'_>) -> Result<(), String> {
    println!("step,event,t_ns,rate,element_residual,mass_residual_fg,energy_residual_j,every_interval_j,state");
    for (step, call) in script(&[], true).iter().enumerate() {
        play(runner, std::slice::from_ref(call))?;
        let world = runner.world().expect("an open season");
        let (left, state) = (residual(world), world.state());
        println!(
            "{step},{},{},{},{},{},{},{},{}",
            call.name(),
            state.now().0,
            world.driver().control().rate,
            left.element,
            left.mass_fg,
            left.energy_j,
            left.every_interval_j,
            state.digest()
        );
    }
    Ok(())
}

fn restore(runner: &mut Runner<'_>, count: usize) -> Result<(), String> {
    let cuts = instants(9, count);
    let calls = script(&cuts, true);
    let mut saved = Vec::new();
    for (step, call) in calls.iter().enumerate() {
        play(runner, std::slice::from_ref(call))?;
        if matches!(call, Call::Until(at) if cuts.contains(at)) {
            saved.push((step + 1, runner.snapshot()));
        }
    }
    let whole = runner.world().expect("an open season").digest();
    println!("cut,t_ns,calls_replayed,digest,same");
    println!("none,0,{},{whole},true", calls.len());
    let mut different = 0;
    for (cut, (step, snapshot)) in saved.iter().enumerate() {
        runner.restore(snapshot);
        let at = runner.world().expect("an open season").now();
        play(runner, &calls[*step..])?;
        let digest = runner.world().expect("an open season").digest();
        different += u32::from(digest != whole);
        println!("{cut},{},{},{digest},{}", at.0, calls.len() - step, digest == whole);
    }
    if different == 0 { Ok(()) } else { Err(format!("{different} runs ended elsewhere")) }
}

fn main() -> Result<(), String> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let m = Materials::new();
    let mut runner = runner(&m);
    runner.open(&season(), BranchId(0)).map_err(|refusal| refusal.to_string())?;
    println!("# lane={} gate_eligible={}", forl_world::provisional::LANE, forl_world::provisional::GATE_ELIGIBLE);
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["run"] => run(&mut runner),
        ["restore"] => restore(&mut runner, 24),
        ["restore", count] => restore(&mut runner, count.parse().map_err(|_| "CUTS is a number")?),
        _ => Err("expected run, or restore [CUTS]".into()),
    }
}
