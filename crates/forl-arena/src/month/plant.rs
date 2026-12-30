//! A made-up month of the refinery from crude behind the gym contract.
//!
//! The refinery is `crude_refinery.rs`, hour by hour as `hours.rs` keeps it. Everything around it is invented: the ships, the tanks, the prices and
//! what the jetty can load. Crude comes by ship every fifth day, more or less late. Each morning the manager reads the tanks and the prices, chooses how
//! much kerosene, diesel and gas oil the crude tower gives, and sells what it likes from the tanks. The refinery takes 637.5 tons of crude an hour. It
//! stands still for whole hours when the crude is gone or a product has no room. A new setting costs nothing and takes hold at once, which is kinder
//! than a real tower. The manager also says how hot the oil goes into the hydrotreater. Heat takes out more sulfur and wears the catalyst out.

use super::hours::{
    Answer, HOUR_NS, Hour, HourError, OFF_SPEC, Refinery, Setting, Works, hours_between,
};
use super::orders;
use super::site::refinery::plant::plant;
use forl_clock::{
    ClockDecl, ClockName, ClockSchedule, ClockSet, EventKey, PriorityClass, ScheduledEvent,
    SimDurationNs, StableId, WithinClass,
};
use forl_flowsheet::network::{
    Digest32, Encoder, ReferenceKind, SimTimeNs, Stop, StreamInventory, UnitCardId, UnitCardRef,
    UnitId, UnitKernel, WorkMeter, WorkUnits,
};
use forl_flowsheet::settlement::PlantEnergyBudget;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Port, RunError, UnitNode,
};
use forl_gym_contract::observation_types::{
    AccessClass, ChannelId, ObservationKey, QuadTemporalStamp, Rational, SeatId, TimeAxis, WorldId,
};
use forl_gym_contract::policy::{BoundedAction, StandingOrder};
use forl_gym_contract::{Fields, History, HistoryEntry, SeasonId, TypedArgs, VerbId};
use forl_observe::{ChannelDefinition, FreshnessPolicy, ObservationRecord, ObservationTimeline};
use forl_tankage::{
    DrawFraction, MassEnvelope, OriginPolicy, SegClassId, SegregationRegistry, TankContents,
    TankFarm, TankId, TankSeed, TankService, TankSpec,
};
use forl_world::decisions::{
    DecisionAction, DecisionAdapter, DecisionRefusal, MoveFailure, ResourceClaim, WakeContext,
};
use forl_world::orders::{OrderActionKind, OrderAdapter};
use forl_world::provisional::{Caps, Opening, ProvisionalRunner, SeatPlan, SyntheticPlant};
use forl_world::scheduling::{EventOutcome, OperationalEffect};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryError, BoundaryOperation,
    IntervalOperation, OperatingTransition, OperatingTransitionError, OperationalState,
    PeriodContext, ProductDestination, ProductRoute, SettlementContext, SettlementError,
    SettlementResult, TankArrival, TankCharge,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, LazyLock};

pub const DAY_NS: i64 = 24 * HOUR_NS;
pub const DAYS: usize = 30;
pub const FG_PER_TON: i128 = 1_000_000_000_000_000_000_000;
/// The crude of one ship, in hours of the refinery: 76,500 tons.
pub const SHIP_HOURS: u32 = 120;
/// The crude tank, in the same hours.
pub const CRUDE_ROOM_HOURS: u32 = 264;
/// A product tank holds what the usual refinery makes in so many hours, and starts with what it makes in two days.
pub const ROOM_HOURS: u32 = 120;
pub const FIRST_HOURS: u32 = 48;
/// The jetty loads as much of each product in a day as the usual refinery makes in so many hours.
pub const JETTY_HOURS: u32 = 60;
/// How large the tanks and the jetty are, in hours of what the usual refinery takes and makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    /// What each tank holds at most. In every size a month opens with the same in them.
    pub room: [u32; STOCKS.len()],
    /// What the jetty loads of each product in a day.
    pub jetty: u32,
}
impl Size {
    /// The size that every month has, unless somebody asks what another one were worth.
    pub const USUAL: Self = {
        let mut room = [ROOM_HOURS; STOCKS.len()];
        room[CRUDE] = CRUDE_ROOM_HOURS;
        Self {
            room,
            jetty: JETTY_HOURS,
        }
    };
}

/// The side products can be asked for within these bounds, in thousandths of the usual flow. The refinery itself may refuse sooner.
pub const ASKED: [u16; 2] = [800, 1200];
/// The hydrotreater's oil can come in so many kelvins colder or hotter than usual. One kelvin more, and the coldest is below what the law of its
/// bed was made for.
pub const HEATED: u8 = 11;

pub struct Stock {
    pub name: &'static str,
    /// The refinery's streams that run into it.
    pub from: &'static [&'static str],
    /// Dollars for a ton in a middling month. Invented.
    pub dollars: i64,
}

/// The tanks, the crude first. What runs into none of them leaves unsold: water, flue gases, liquid sulfur and the surplus hydrogen.
pub const STOCKS: [Stock; 8] = [
    Stock {
        name: "crude",
        from: &[],
        dollars: 480,
    },
    Stock {
        name: "lpg",
        from: &["LPG", "cracked LPG"],
        dollars: 450,
    },
    Stock {
        name: "gasoline",
        from: &[
            "light naphtha",
            "cracked gasoline",
            "light reformate",
            "heavy reformate",
        ],
        dollars: 700,
    },
    Stock {
        name: "kerosene",
        from: &["kerosene"],
        dollars: 740,
    },
    Stock {
        name: "diesel",
        from: &["diesel"],
        dollars: 710,
    },
    Stock {
        name: "coker-naphtha",
        from: &["coker naphtha"],
        dollars: 520,
    },
    Stock {
        name: "heavy-oil",
        from: &["coker gas oil", "cycle oils", OFF_SPEC],
        dollars: 430,
    },
    Stock {
        name: "coke",
        from: &["coke"],
        dollars: 90,
    },
];
pub const CRUDE: usize = 0;

pub fn tank(stock: usize) -> TankId {
    TankId::parse(&format!("refinery-month/TK-{}", stock + 1)).unwrap()
}
fn class(stock: usize) -> SegClassId {
    SegClassId::parse(STOCKS[stock].name).unwrap()
}
pub fn level(stock: usize) -> ChannelId {
    ChannelId::parse(&format!("tank-{}", STOCKS[stock].name)).unwrap()
}
pub fn price(stock: usize) -> ChannelId {
    ChannelId::parse(&format!("price-{}", STOCKS[stock].name)).unwrap()
}
/// Hours that the refinery ran since the morning before.
pub fn ran() -> ChannelId {
    ChannelId::parse("hours-run").unwrap()
}
/// Sulfur in the diesel that was made since the morning before, whole ppm. No news if none was made.
pub fn sulfur() -> ChannelId {
    ChannelId::parse("diesel-sulfur").unwrap()
}
/// How the refinery is set: three flows and the hydrotreater's inlet.
pub fn set(place: usize) -> ChannelId {
    ChannelId::parse(["set-kerosene", "set-diesel", "set-gas-oil", "set-inlet"][place]).unwrap()
}
pub fn manager() -> SeatId {
    SeatId::parse("manager-1").unwrap()
}
pub fn season() -> SeasonId {
    SeasonId::parse("refinery-month/W1.Planning.1").unwrap()
}
pub fn unit() -> UnitId {
    UnitId::parse("refinery-month/REFINERY-1").unwrap()
}
fn port(index: usize) -> Port {
    Port::new(unit(), index)
}

/// Tons of a stock that an hour makes.
pub fn makes_fg(works: &Works, hour: &Hour, stock: usize) -> u128 {
    let runs_in = hour
        .leaves
        .iter()
        .filter(|(name, _)| STOCKS[stock].from.contains(name));
    runs_in
        .map(|(_, stream)| works.mass_fg(&stream.inventory))
        .sum()
}

/// Catalyst that an hour wears out, in cents beyond an hour at the usual inlet. A colder hour wears out less, so there it is less than nothing.
///
/// The charge is Bandar Abbas's 52 t at 11.3 dollars a pound: nickel and molybdenum on alumina in dollars of 2020 (PNNL-33622, table 4). How long it
/// lasts is another diesel unit's. That one had 30 °F between its coldest and its hottest bed and used up 1.1 of them a month, and 5.6 a month while it
/// ran 14 °F more severely. That every kelvin adds the same share is this month's own reading of those two rates.
pub fn wear_cents(kelvins: i8) -> i64 {
    let (cents_an_hour, each_kelvin) = *WEAR;
    (cents_an_hour * (each_kelvin.powi(i32::from(kelvins)) - 1.0)).round() as i64
}

/// Cents an hour at the usual inlet, and how many times as much with each kelvin more. Read once, because planners ask for it all the time.
static WEAR: LazyLock<(f64, f64)> = LazyLock::new(|| {
    const POUNDS: f64 = 1000.0 / 0.453_592_37;
    const HOURS_IN_A_MONTH: f64 = 365.25 * 2.0;
    let of = |quantity: &str| plant("hydrotreater/diesel-2011", quantity);
    let dollars = plant("hydrotreater/bandar-abbas", "catalyst") * POUNDS * 11.3;
    let hours = (of("bed_highest") - of("bed_lowest")) / of("ageing") * HOURS_IN_A_MONTH;
    let kelvins_more_severe = of("warming_back_to_10_ppm") / 1.8;
    let each_kelvin = (of("ageing_severe") / of("ageing")).powf(1.0 / kelvins_more_severe);
    (100.0 * dollars / hours, each_kelvin)
});

// ---------------------------------------------------------------------------------------------------------------------------
// What comes from outside
// ---------------------------------------------------------------------------------------------------------------------------

/// A month's prices and ships. The same seed gives the same month, whatever the manager does.
#[derive(Clone, Debug)]
pub struct Outside {
    /// Of each morning and each stock, cents for a ton. The last morning is the one after the month.
    pub prices: Vec<[i64; STOCKS.len()]>,
    /// What the walk itself expected of each morning's prices the evening before. No player is told.
    pub foreseen: Vec<[i64; STOCKS.len()]>,
    /// By how many hours each ship is late.
    pub late: Vec<i64>,
}

/// A small generator of whole numbers (SplitMix64). It has no use beyond a made-up month.
pub struct Dice(pub u64);
impl Dice {
    pub fn below(&mut self, sides: u64) -> i64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) % sides) as i64
    }
}

/// The morning on which the first ship is due, and the days between two.
pub const SHIPS: [usize; 2] = [3, 5];
/// A ship comes up to so many hours late.
pub const LATE_HOURS: u32 = 48;

/// The longest step of a morning in thousandths of the usual price: of all prices together, and of each by itself.
pub const STEPS: [u64; 2] = [15, 25];

impl Outside {
    /// Prices walk from day to day, each by itself and all together with the crude's, and drift back to their middle.
    pub fn new(seed: u64, days: usize) -> Self {
        let mut dice = Dice(seed);
        let mut own = [0_i64; STOCKS.len()];
        let mut all = 0_i64;
        let mut step = |at: &mut i64, most: u64| *at += dice.below(2 * most + 1) - most as i64;
        // Every usual price ends in 0, so no cent is lost here.
        let price = |all: i64, own: &[i64; STOCKS.len()]| -> [i64; STOCKS.len()] {
            std::array::from_fn(|stock| STOCKS[stock].dollars * (1000 + all + own[stock]) / 10)
        };
        let mornings = (0..=days).map(|_| {
            all = all * 15 / 16;
            own.iter_mut().for_each(|at| *at = *at * 15 / 16);
            let foreseen = price(all, &own);
            step(&mut all, STEPS[0]);
            own.iter_mut().for_each(|at| step(at, STEPS[1]));
            (price(all, &own), foreseen)
        });
        let (prices, foreseen) = mornings.unzip();
        let ships = (SHIPS[0]..days).step_by(SHIPS[1]);
        let late = ships
            .map(|_| dice.below(u64::from(LATE_HOURS) + 1))
            .collect();
        Self {
            prices,
            foreseen,
            late,
        }
    }

    /// What a ton counts when the month is over, cents: what it fetched on the last morning. What stood in the tanks at first is taken off at the same prices.
    pub fn closing(&self) -> [i64; STOCKS.len()] {
        // The morning after the last day brings prices too, and nobody sells at them.
        self.prices[self.prices.len() - 2]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The gauges are read and the prices come.
    Morning {
        day: u64,
        prices: [i64; STOCKS.len()],
    },
    Ship {
        hours: u32,
    },
}
impl HistoryEntry for Event {
    fn write(&self, out: &mut impl Fields) {
        match self {
            Self::Morning { day, prices } => {
                out.field(&[0]);
                out.field(&day.to_le_bytes());
                prices
                    .iter()
                    .for_each(|price| out.field(&price.to_le_bytes()));
            }
            Self::Ship { hours } => {
                out.field(&[1]);
                out.field(&hours.to_le_bytes());
            }
        }
    }
}

fn event(name: &str, at: SimTimeNs, class: PriorityClass, payload: Event) -> ScheduledEvent<Event> {
    let id = StableId::logical(
        "forl.refinery-month.event.v1",
        &[name.as_bytes(), &at.0.to_le_bytes()],
    );
    ScheduledEvent::new(
        EventKey { t: at, class, id },
        WithinClass::Stable,
        id.0,
        payload,
    )
}

// ---------------------------------------------------------------------------------------------------------------------------
// What a manager may do
// ---------------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Run(Setting),
    /// So many tons, or what the tank holds if that is less.
    Sell {
        stock: u8,
        tons: u32,
    },
}
impl Action {
    pub fn verb(self) -> &'static str {
        match self {
            Self::Run(_) => "run",
            Self::Sell { .. } => "sell",
        }
    }
    pub fn bytes(self) -> Vec<u8> {
        match self {
            Self::Run(setting) => setting.bytes().into(),
            Self::Sell { stock, tons } => [&[stock][..], &tons.to_le_bytes()].concat(),
        }
    }
}
impl DecisionAction for Action {
    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.verb().as_bytes());
        out.field(&self.bytes());
        Digest32::of("forl.refinery-month.action.v1", &out.into_bytes())
    }
}

#[derive(Debug)]
pub enum PlantError {
    Settle(SettlementError<HourError>),
    Boundary(BoundaryError),
    Transition(OperatingTransitionError),
    Budget(Stop),
    /// A tank does not hold what this plant puts into it.
    Stock(usize),
}

/// Whole kilograms, as a gauge shows them.
pub fn kilograms(fg: u128) -> i128 {
    (fg / 1_000_000_000_000_000_000) as i128
}

/// One load of a product.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sold {
    pub at: SimTimeNs,
    pub stock: u8,
    pub mass_fg: u128,
}
impl HistoryEntry for Sold {
    fn write(&self, out: &mut impl Fields) {
        out.field(&self.at.0.to_le_bytes());
        out.field(&[self.stock]);
        out.field(&self.mass_fg.to_le_bytes());
    }
}

/// Whole hours under one setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ran {
    pub from: SimTimeNs,
    pub setting: Setting,
    pub hours: u32,
    /// How many hours the clock had.
    pub of: u32,
}
impl HistoryEntry for Ran {
    fn write(&self, out: &mut impl Fields) {
        out.field(&self.from.0.to_le_bytes());
        out.field(&self.setting.bytes());
        out.field(&self.hours.to_le_bytes());
        out.field(&self.of.to_le_bytes());
    }
}

/// When a ship came, and the hours of crude that fitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Landed(pub SimTimeNs, pub u32);
impl HistoryEntry for Landed {
    fn write(&self, out: &mut impl Fields) {
        out.field(&self.0.0.to_le_bytes());
        out.field(&self.1.to_le_bytes());
    }
}

/// Atoms (nmol) and ash (µg).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Atoms(pub Vec<i128>);
impl Atoms {
    fn none() -> Self {
        Self(vec![0; 120])
    }
    fn add(&mut self, works: &Works, stock: &StreamInventory) {
        let counted = stock
            .elements(works.layout())
            .expect("a stock of this refinery");
        for (sum, atoms) in self
            .0
            .iter_mut()
            .zip(counted.atoms_nmol.iter().chain([&counted.ash_ug]))
        {
            *sum += atoms;
        }
    }
    fn write(&self, out: &mut Encoder) {
        self.0
            .iter()
            .for_each(|amount| out.field(&amount.to_le_bytes()));
    }
    fn held(works: &Works, state: &OperationalState<'_>) -> Self {
        let mut held = Self::none();
        state
            .farm()
            .tanks()
            .values()
            .for_each(|tank| held.add(works, tank.inventory()));
        held
    }
}

/// The refinery as it is set: one unit between its tanks and the outside.
struct Standing<'a> {
    kernel: Refinery<'a>,
    graph: FlowsheetGraph,
}

impl<'a> Standing<'a> {
    fn new(works: &'a Works, hour: Arc<Hour>) -> Self {
        let kernel = Refinery::new(works, hour);
        let site = UnitCardRef {
            id: UnitCardId::parse("card:site:l0:refinery-month@0.1.0").unwrap(),
            digest: Digest32::of("forl.refinery-month.site.v1", &around(works.size)),
        };
        let spec = kernel.spec().clone();
        let graph = FlowsheetGraph::new(GraphSpec {
            site: UnitId::parse("refinery-month/SITE-1").unwrap(),
            reference: works.basis.caloric.reference(),
            closure_card: site,
            feeds: (0..spec.inlet_count).map(port).collect(),
            products: (0..spec.outlet_count).map(port).collect(),
            links: Vec::new(),
            units: vec![UnitNode {
                id: unit(),
                spec,
                max_feed_mass_fg: None,
            }],
        });
        Self {
            graph: graph.unwrap(),
            kernel,
        }
    }
}

/// The site's card in words. Another size is another site.
fn around(size: Size) -> Vec<u8> {
    let mut words = b"tanks around one unit".to_vec();
    if size != Size::USUAL {
        let hours = size.room.iter().chain([&size.jetty]);
        words.extend(hours.flat_map(|hours| hours.to_le_bytes()));
    }
    words
}

/// What the manager may change, and what came of it.
#[derive(Clone)]
pub struct Control<'a> {
    works: &'a Works,
    standing: Arc<Standing<'a>>,
    pub sold: History<u64, Sold>,
    gone: Atoms,
}

impl<'a> Control<'a> {
    pub fn hour(&self) -> &Arc<Hour> {
        &self.standing.kernel.hour
    }
    fn identity(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.hour().digest().as_bytes());
        self.sold.write(&mut out);
        self.gone.write(&mut out);
        Digest32::of("forl.refinery-month.control.v1", &out.into_bytes())
    }
    fn context(&self) -> BoundaryContext<'_> {
        BoundaryContext {
            graph: &self.standing.graph,
            layout: self.works.layout(),
            weights: &self.works.basis.weights,
        }
    }

    fn run(
        &mut self,
        state: &mut OperationalState<'a>,
        setting: Setting,
        decision: Digest32,
    ) -> Result<OperationalEffect, MoveFailure<PlantError>> {
        if setting == self.hour().setting {
            return Ok(OperationalEffect::Observation(self.identity()));
        }
        let refused = MoveFailure::Refused(DecisionRefusal::PrecheckFailed);
        let Ok(hour) = asked(self.works, setting) else {
            return Err(refused);
        };
        let next = Standing::new(self.works, hour);
        let operation = OperatingTransition {
            at: state.now(),
            expected_head: state.head(),
            expected_kernels: state.process_sequence().kernel_digest(),
            decision,
        };
        let done = state.transition_kernels(&self.standing.graph, &next.graph, operation);
        let done = done.map_err(|error| MoveFailure::Fatal(PlantError::Transition(error)))?;
        self.standing = Arc::new(next);
        Ok(OperationalEffect::Transition(done))
    }

    /// Whether the tank held as much is for the gauge to tell, not for the answer.
    fn sell(
        &mut self,
        state: &mut OperationalState<'a>,
        stock: u8,
        tons: u32,
    ) -> Result<OperationalEffect, MoveFailure<PlantError>> {
        let place = usize::from(stock);
        let today = state.now().0.div_euclid(DAY_NS);
        let before: u128 = self
            .sold
            .values()
            .filter(|sold| sold.stock == stock && sold.at.0.div_euclid(DAY_NS) == today)
            .map(|sold| sold.mass_fg)
            .sum();
        let asked = u128::from(tons) * FG_PER_TON as u128;
        if !(1..STOCKS.len()).contains(&place) || before + asked > jetty_fg(self.works, place) {
            return Err(MoveFailure::Refused(DecisionRefusal::PrecheckFailed));
        }
        let held = mass_fg(state, place);
        let taken = asked.min(held);
        if taken == 0 {
            return Ok(OperationalEffect::Observation(self.identity()));
        }
        // In milligrams, because the weights of a fraction are whole numbers of 64 bits.
        let milligrams = |fg: u128| {
            u64::try_from(fg / 1_000_000_000_000)
                .map_err(|_| MoveFailure::Fatal(PlantError::Stock(place)))
        };
        let fraction = if taken == held {
            DrawFraction::new(1, 0)
        } else {
            DrawFraction::new(milligrams(taken)?, milligrams(held - taken)?)
        };
        let operation = BoundaryOperation {
            at: state.now(),
            expected_head: state.head(),
            receipts: Vec::new(),
            draws: vec![BoundaryDraw {
                id: ReferenceKind::parse(&format!("sell-{}", STOCKS[place].name)).unwrap(),
                source: tank(place),
                fraction: fraction.map_err(|_| MoveFailure::Fatal(PlantError::Stock(place)))?,
                required_spec: None,
                destination: BoundaryDestination::Export,
            }],
        };
        let result = state.settle_boundary(self.context(), operation);
        let result = result.map_err(|error| MoveFailure::Fatal(PlantError::Boundary(error)))?;
        for contents in result.exports.values() {
            self.gone.add(self.works, contents.inventory());
        }
        self.sold.push(Sold {
            at: state.now(),
            stock,
            mass_fg: held - mass_fg(state, place),
        });
        Ok(OperationalEffect::Logistics(result))
    }
}

/// The hour under a setting, if somebody may ask for it and the refinery can run like that.
pub fn asked(works: &Works, setting: Setting) -> Answer {
    askable(setting)?;
    works.at(setting)
}

/// Whether anybody may ask for it. Whether the refinery can run like that is another question.
pub fn askable(setting: Setting) -> Result<(), String> {
    let shares = [setting.kerosene, setting.diesel, setting.gas_oil];
    if shares
        .iter()
        .any(|share| !(ASKED[0]..=ASKED[1]).contains(share))
    {
        return Err(format!(
            "each of the three flows can be set from {} to {} thousandths of the usual one",
            ASKED[0], ASKED[1]
        ));
    }
    if setting.inlet.unsigned_abs() > HEATED {
        return Err(format!(
            "the hydrotreater's oil can come in from {HEATED} K colder to {HEATED} K hotter than usual"
        ));
    }
    Ok(())
}

/// The most of a product that the jetty loads in a day.
pub fn jetty_fg(works: &Works, stock: usize) -> u128 {
    makes_fg(works, &works.usual(), stock) * u128::from(works.size.jetty)
}

/// The most that a tank holds.
pub fn room_fg(works: &Works, stock: usize) -> u128 {
    let usual = works.usual();
    let hour = match stock {
        CRUDE => works.mass_fg(&usual.crude().inventory),
        _ => makes_fg(works, &usual, stock),
    };
    hour * u128::from(works.size.room[stock])
}

pub fn mass_fg(state: &OperationalState<'_>, stock: usize) -> u128 {
    state
        .farm()
        .tank(&tank(stock))
        .expect("a tank of this farm")
        .mass_fg()
}

impl<'a> DecisionAdapter<'a, Action> for Control<'a> {
    type Error = PlantError;

    fn digest(&self) -> Digest32 {
        self.identity()
    }
    fn claims(
        &self,
        _: &OperationalState<'a>,
        _: &WakeContext,
        action: &Action,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ResourceClaim>, MoveFailure<PlantError>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        Ok(vec![match action {
            Action::Run(_) => ResourceClaim::named("unit", "REFINERY"),
            Action::Sell { stock, .. } => ResourceClaim::named("tank", &stock.to_string()),
        }])
    }
    fn apply(
        &mut self,
        state: &mut OperationalState<'a>,
        _: &WakeContext,
        action: &Action,
        _: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<PlantError>> {
        match *action {
            Action::Run(setting) => self.run(state, setting, action.digest()),
            Action::Sell { stock, tons } => self.sell(state, stock, tons),
        }
    }
}

impl<'a> OrderAdapter<'a> for Control<'a> {
    type Error = PlantError;

    fn digest(&self) -> Digest32 {
        self.identity()
    }
    /// An order sells like a manager who stands there, and by the same rules.
    fn apply(
        &mut self,
        state: &mut OperationalState<'a>,
        _: &StandingOrder,
        action: &BoundedAction,
        _: OrderActionKind,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<PlantError>> {
        meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
        let (stock, tons) =
            orders::loaded(action).ok_or(MoveFailure::Refused(DecisionRefusal::PrecheckFailed))?;
        self.sell(state, stock, tons)
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// The plant
// ---------------------------------------------------------------------------------------------------------------------------

/// Why a sale is too large.
pub fn loads(works: &Works, stock: usize) -> String {
    let tons = jetty_fg(works, stock) / FG_PER_TON as u128;
    let name = STOCKS[stock].name;
    format!("the jetty loads at most {tons} tons of {name} in a day")
}

#[derive(Clone)]
pub struct Plant<'a> {
    works: &'a Works,
    opened: Arc<Atoms>,
    came: Atoms,
    left: Atoms,
    /// Of the diesel that was made since the morning, whole ppm.
    sulfur: Option<u32>,
    pub ran: History<u64, Ran>,
    pub landed: History<u64, Landed>,
    since_morning: u32,
}

impl<'a> Plant<'a> {
    /// Whole hours that the crude and every tank's room allow, `most` at the utmost.
    fn hours(
        &self,
        control: &Control<'a>,
        state: &OperationalState<'a>,
        most: u32,
    ) -> Result<[u32; 2], PlantError> {
        let crude = state
            .farm()
            .tank(&tank(CRUDE))
            .ok_or(PlantError::Stock(CRUDE))?;
        let there = self
            .works
            .hours_of(crude.inventory())
            .ok_or(PlantError::Stock(CRUDE))?;
        let mut hours = most.min(there);
        for stock in 1..STOCKS.len() {
            let free = room_fg(self.works, stock).saturating_sub(mass_fg(state, stock));
            let fits = free / makes_fg(self.works, control.hour(), stock).max(1);
            hours = hours.min(u32::try_from(fits).unwrap_or(u32::MAX));
        }
        Ok([hours, there])
    }
}

fn tell(
    timeline: &mut ObservationTimeline,
    now: SimTimeNs,
    day: u64,
    news: impl Iterator<Item = (ChannelId, i128)>,
) {
    let axis = TimeAxis::Sim(timeline.world().clone());
    let stamp = QuadTemporalStamp::new(axis, (now, now), Some(now), now, now, None).unwrap();
    for (channel, number) in news {
        let key = ObservationKey {
            sample: day,
            revision: 0,
        };
        let record = ObservationRecord::new(
            channel,
            key,
            stamp.clone(),
            Rational::from_int(number),
            false,
        );
        timeline
            .queue_observation(record)
            .expect("one number for each morning");
    }
}

impl<'a> SyntheticPlant<'a> for Plant<'a> {
    type Event = Event;
    type Action = Action;
    type Control = Control<'a>;
    type Error = PlantError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.works.layout().digest().as_bytes());
        out.field(self.works.basis.weights.digest().as_bytes());
        self.came.write(&mut out);
        self.left.write(&mut out);
        self.ran.write(&mut out);
        self.landed.write(&mut out);
        out.field(&self.since_morning.to_le_bytes());
        out.field(&self.sulfur.map_or([0xff; 4], u32::to_le_bytes));
        Digest32::of("forl.refinery-month.plant.v1", &out.into_bytes())
    }
    fn period_context(&self) -> PeriodContext<'_> {
        PeriodContext {
            layout: self.works.layout(),
            weights: &self.works.basis.weights,
        }
    }
    fn action(&self, verb: &VerbId, args: &TypedArgs) -> Option<Action> {
        if args.0.schema != format!("forl.refinery-month.{}", verb.as_str()) || args.0.version != 1
        {
            return None;
        }
        match (verb.as_str(), &args.0.bytes[..]) {
            ("run", &[a, b, c, d, e, f, inlet]) => {
                let [kerosene, diesel, gas_oil] = [[a, b], [c, d], [e, f]].map(u16::from_le_bytes);
                Some(Action::Run(Setting {
                    kerosene,
                    diesel,
                    gas_oil,
                    inlet: i8::from_le_bytes([inlet]),
                }))
            }
            ("sell", &[stock, ref tons @ ..]) => Some(Action::Sell {
                stock,
                tons: u32::from_le_bytes(tons.try_into().ok()?),
            }),
            _ => None,
        }
    }
    fn refusal(error: &PlantError) -> Option<(u16, &'static str)> {
        let code = match error {
            PlantError::Budget(stop) => RunError::<()>::Stopped(*stop).refusal_code(),
            PlantError::Settle(error) => error.refusal_code_with(|_: &HourError| None),
            _ => None,
        };
        code.map(|code| (code, "forl-flowsheet"))
    }
    fn reason(&self, action: &Action, _: &DecisionRefusal) -> String {
        match *action {
            Action::Run(setting) => match asked(self.works, setting) {
                Err(told) => told.as_ref().into(),
                Ok(_) => "the refinery refuses this".into(),
            },
            Action::Sell { stock, .. } => match STOCKS.get(usize::from(stock)) {
                Some(_) if usize::from(stock) != CRUDE => loads(self.works, stock.into()),
                _ => format!("the products are 1 to {}", STOCKS.len() - 1),
            },
        }
    }
    fn next_interval_boundary(
        &self,
        _: &Control<'a>,
        _: &OperationalState<'a>,
        _: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, PlantError> {
        Ok(None)
    }
    fn settle_interval(
        &mut self,
        control: &Control<'a>,
        state: &mut OperationalState<'a>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, PlantError> {
        let (start, works) = (state.now(), self.works);
        let of = hours_between(start, end);
        let [hours, there] = self.hours(control, state, of)?;
        let (graph, kernel) = (&control.standing.graph, &control.standing.kernel);
        let hour = control.hour();
        let failed = |source| {
            PlantError::Settle(SettlementError::ChargeEnthalpy {
                feed: port(0),
                source,
            })
        };
        let mut feeds = BTreeMap::new();
        for (index, (_, stream)) in hour.comes.iter().enumerate().skip(1) {
            feeds.insert(port(index), works.times(stream, hours).map_err(failed)?);
        }
        let fed: Vec<_> = feeds
            .values()
            .map(|stream| stream.inventory.clone())
            .collect();
        let routes = hour
            .leaves
            .iter()
            .enumerate()
            .map(|(index, (name, _))| ProductRoute {
                product: port(index),
                destination: match (1..STOCKS.len())
                    .find(|stock| STOCKS[*stock].from.contains(name))
                {
                    Some(stock) => ProductDestination::Tank {
                        tank: tank(stock),
                        segregation: class(stock),
                    },
                    None => ProductDestination::Export,
                },
            });
        // An empty tank has no parts to divide by.
        let fraction = DrawFraction::new(
            hours.into(),
            u64::from(there - hours).max(u64::from(there == 0)),
        );
        let operation = IntervalOperation {
            start,
            end,
            enthalpy_model: Digest32::of(
                "forl.refinery-month.charge.v1",
                works.usual().digest().as_bytes(),
            ),
            charges: vec![TankCharge {
                feed: port(0),
                tank: tank(CRUDE),
                fraction: fraction.map_err(|_| PlantError::Stock(CRUDE))?,
                required_spec: None,
            }],
            external_feeds: feeds,
            product_routes: routes.collect(),
        };
        let context = SettlementContext {
            graph,
            layout: works.layout(),
            weights: &works.basis.weights,
            max_passes: 1,
            meter,
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0,
                max_cumulative_abs_residual_j: 0,
            },
        };
        let kernels: BTreeMap<_, &dyn UnitKernel<Error = HourError>> =
            BTreeMap::from([(unit(), kernel as _)]);
        // The crude comes from its tank as warm as the refinery takes it.
        let result = state.settle(context, operation, &kernels, |_, _| {
            works.times(hour.crude(), hours).map(|crude| crude.enthalpy)
        });
        let result = result.map_err(PlantError::Settle)?;
        // Only what was settled counts.
        for stock in &fed {
            self.came.add(works, stock);
        }
        for stream in result.exports.values() {
            self.left.add(works, &stream.inventory);
        }
        if of > 0 {
            self.ran.push(Ran {
                from: start,
                setting: hour.setting,
                hours,
                of,
            });
        }
        self.since_morning += hours;
        if hours > 0 {
            self.sulfur = Some(hour.sulfur_ppm.round() as u32);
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
    ) -> Result<EventOutcome<Event>, PlantError> {
        meter.charge(WorkUnits(1)).map_err(PlantError::Budget)?;
        let now = state.now();
        let seen = OperationalEffect::Observation(event.digest());
        let effect = match *event.payload() {
            Event::Morning { day, prices } => {
                // Whole kilograms and whole cents.
                let levels =
                    (0..STOCKS.len()).map(|stock| (level(stock), kilograms(mass_fg(state, stock))));
                let prices = prices
                    .iter()
                    .enumerate()
                    .map(|(stock, cents)| (price(stock), i128::from(*cents)));
                let ran = [(ran(), i128::from(std::mem::take(&mut self.since_morning)))];
                let Setting {
                    kerosene,
                    diesel,
                    gas_oil,
                    inlet,
                } = control.hour().setting;
                let set_to = [kerosene, diesel, gas_oil].map(i128::from);
                let set_to = set_to.into_iter().chain([i128::from(inlet)]).enumerate();
                let lab = self.sulfur.take().map(|ppm| (sulfur(), i128::from(ppm)));
                let news = levels.chain(prices).chain(ran).chain(lab);
                tell(
                    timeline,
                    now,
                    day,
                    news.chain(set_to.map(|(place, number)| (set(place), number))),
                );
                seen
            }
            Event::Ship { hours } => {
                let crude = state
                    .farm()
                    .tank(&tank(CRUDE))
                    .ok_or(PlantError::Stock(CRUDE))?;
                let there = self
                    .works
                    .hours_of(crude.inventory())
                    .ok_or(PlantError::Stock(CRUDE))?;
                let hours = hours.min(self.works.size.room[CRUDE].saturating_sub(there));
                if hours == 0 {
                    self.landed.push(Landed(now, 0));
                    return Ok(EventOutcome {
                        effect: seen,
                        generated: Vec::new(),
                    });
                }
                let cargo = self
                    .works
                    .times(self.works.usual().crude(), hours)
                    .map_err(|_| PlantError::Stock(CRUDE))?;
                let landed = cargo.inventory.clone();
                let operation = BoundaryOperation {
                    at: now,
                    expected_head: state.head(),
                    receipts: vec![TankArrival {
                        id: ReferenceKind::parse("ship").unwrap(),
                        tank: tank(CRUDE),
                        segregation: class(CRUDE),
                        contents: TankContents::plain(cargo.inventory),
                    }],
                    draws: Vec::new(),
                };
                let done = state.settle_boundary(control.context(), operation);
                let done = done.map_err(PlantError::Boundary)?;
                self.came.add(self.works, &landed);
                self.landed.push(Landed(now, hours));
                OperationalEffect::Logistics(done)
            }
        };
        Ok(EventOutcome {
            effect,
            generated: Vec::new(),
        })
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// The opening
// ---------------------------------------------------------------------------------------------------------------------------

pub fn clock(name: &str, hours: i64) -> ClockSchedule {
    let declared = ClockDecl::fixed(
        ClockName::parse(name).unwrap(),
        hours * HOUR_NS,
        SimDurationNs(0),
    )
    .unwrap();
    ClockSchedule::fixed(declared).unwrap()
}

fn farm(works: &Works) -> TankFarm<'_> {
    let usual = works.usual();
    let seeds = (0..STOCKS.len()).map(|stock| {
        let holds = match stock {
            CRUDE => vec![(usual.crude(), SHIP_HOURS)],
            _ => {
                let runs_in = usual
                    .leaves
                    .iter()
                    .filter(|(name, _)| STOCKS[stock].from.contains(name));
                runs_in.map(|(_, stream)| (stream, FIRST_HOURS)).collect()
            }
        };
        let parts: Vec<_> = holds
            .into_iter()
            .map(|(stream, hours)| works.times(stream, hours).unwrap().inventory)
            .collect();
        TankSeed {
            spec: TankSpec {
                id: tank(stock),
                service: TankService::Intermediate,
                segregation: class(stock),
                envelope: MassEnvelope {
                    heel_fg: 0,
                    minimum_stock_fg: 0,
                    maximum_fg: room_fg(works, stock),
                },
            },
            contents: TankContents::plain(StreamInventory::mix(works.layout(), &parts).unwrap()),
        }
    });
    let classes: Vec<_> = (0..STOCKS.len()).map(class).collect();
    let alone = classes
        .iter()
        .map(|class| (class.clone(), class.clone()))
        .collect::<Vec<_>>();
    let registry = SegregationRegistry::new(classes, alone).unwrap();
    let origins = OriginPolicy {
        retention_numerator: 1,
        retention_denominator: 100,
        max_entries: 8,
    };
    TankFarm::new(
        works.layout(),
        &works.basis.weights,
        registry,
        origins,
        seeds.collect(),
    )
    .unwrap()
}

/// With `sleeps` the manager may also leave standing orders (`orders.rs`).
pub fn opening<'a>(
    works: &'a Works,
    id: &SeasonId,
    outside: &Outside,
    sleeps: bool,
) -> Option<Opening<'a, Plant<'a>>> {
    if id != &season() {
        return None;
    }
    let days = outside.prices.len() - 1;
    let hour = works.at(works.opens);
    let standing = Standing::new(works, hour.expect("the hour of the opening runs"));
    let empty = FlowsheetState {
        holdups: BTreeMap::new(),
        tears: BTreeMap::new(),
    };
    let sequence = FlowsheetSequence::new(
        &standing.graph,
        works.layout(),
        &works.basis.weights,
        SimTimeNs(0),
        empty,
        0,
    )
    .unwrap();
    let state = OperationalState::new(farm(works), sequence).unwrap();
    let at = |day: usize| SimTimeNs(day as i64 * DAY_NS);
    let mut events: Vec<_> = (0..=days)
        .map(|day| {
            event(
                "morning",
                at(day),
                PriorityClass::Collect,
                Event::Morning {
                    day: day as u64,
                    prices: outside.prices[day],
                },
            )
        })
        .collect();
    let end = at(days);
    for (number, late) in outside.late.iter().enumerate() {
        let due = SimTimeNs(at(SHIPS[0] + SHIPS[1] * number).0 + late * HOUR_NS);
        // A ship that would come after the month does not count.
        if due < end {
            events.push(event(
                "ship",
                due,
                PriorityClass::Exogenous,
                Event::Ship { hours: SHIP_HOURS },
            ));
        }
    }
    let channels = (0..STOCKS.len())
        .flat_map(|stock| [level(stock), price(stock)])
        .chain([ran(), sulfur()])
        .chain((0..4).map(set));
    let channels = channels.map(|channel| ChannelDefinition {
        channel,
        access: AccessClass::SeatRestricted(BTreeSet::from([manager()])),
        freshness: FreshnessPolicy::Unlimited,
    });
    let plant = Plant {
        works,
        opened: Arc::new(Atoms::held(works, &state)),
        came: Atoms::none(),
        left: Atoms::none(),
        sulfur: None,
        ran: History::new("forl.refinery-month.ran.v1"),
        landed: History::new("forl.refinery-month.landed.v1"),
        since_morning: 0,
    };
    Some(Opening {
        world: WorldId::parse("refinery-month").unwrap(),
        state,
        plant,
        control: Control {
            works,
            standing: Arc::new(standing),
            sold: History::new("forl.refinery-month.sold.v1"),
            gone: Atoms::none(),
        },
        channels: channels.collect(),
        roles: vec!["Manager".into()],
        seats: vec![SeatPlan {
            seat: manager(),
            role: "Manager".into(),
            // A setting, and one load of each product. An order for each of them comes on top.
            max_moves_per_wake: STOCKS.len() as u8 * if sleeps { 2 } else { 1 },
            wakes_per_season: days as u32 + 1,
            routine: vec![clock("day", 24)],
            on_request: Vec::new(),
        }],
        scopes: if sleeps {
            orders::scopes(works)
        } else {
            Vec::new()
        },
        clocks: ClockSet::new(vec![clock("ops", 24)]).unwrap(),
        events,
        closes: (1..=days)
            .map(|day| {
                (
                    at(day),
                    ReferenceKind::parse(&format!("day-{day:02}")).unwrap(),
                )
            })
            .collect(),
        end,
        caps: Caps::NONE,
    })
}

pub type Runner<'a> = ProvisionalRunner<'a, Plant<'a>>;

pub fn runner(works: &Works, outside: Outside) -> Runner<'_> {
    ProvisionalRunner::new(move |id| opening(works, id, &outside, false))
}

/// The same month for a manager who may leave standing orders.
pub fn runner_with_orders(works: &Works, outside: Outside) -> Runner<'_> {
    ProvisionalRunner::new(move |id| opening(works, id, &outside, true))
}

/// The largest difference of any element (nmol) or of ash (µg) between what the tanks hold and what came, left and was sold, by the plant's own list.
pub fn missing(plant: &Plant<'_>, control: &Control<'_>, state: &OperationalState<'_>) -> i128 {
    let now = Atoms::held(plant.works, state);
    let each = (0..now.0.len()).map(|k| {
        plant.opened.0[k] + plant.came.0[k] - plant.left.0[k] - control.gone.0[k] - now.0[k]
    });
    each.max_by_key(|amount| amount.abs()).unwrap()
}
