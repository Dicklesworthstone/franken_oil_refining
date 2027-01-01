//! The plant with its 60 tanks, ships, gauges and a manager who looks at the gauges every morning.
//! numbers: invented (a made-up site)
use crate::plant::{HOUR_NS, Materials, Plant, crude, mass_fg, times};
use crate::readout::Clock;
use forl_clock::{
    ClockDecl, ClockName, ClockSchedule, ClockSet, EventKey, PriorityClass, PriorityOrder,
    ScheduledEvent, SimDurationNs, StableId, WithinClass,
};
use forl_flowsheet::network::*;
use forl_flowsheet::settlement::PlantEnergyBudget;
use forl_flowsheet::{FlowsheetSequence, FlowsheetState, Port};
use forl_gym_contract::observation_types::{
    AccessClass, AsOf, ChannelId, KnowledgeState, QuadTemporalStamp, Rational, SeatId, TimeAxis,
    WorldId,
};
use forl_observe::{
    ChannelDefinition, FreshnessPolicy, ObservationKey, ObservationRecord, ObservationTimeline,
};
use forl_tankage::{
    DrawFraction, MassEnvelope, OriginPolicy, ReferenceKind, SegClassId, SegregationRegistry,
    TankContents, TankFarm, TankId, TankSeed, TankService, TankSpec,
};
use forl_world::scheduling::{
    EventOutcome, OperationalDriver, OperationalEffect, OperationalSimulation,
};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryOperation, IntervalOperation,
    OperationalState, ProductDestination, ProductRoute, SettlementContext, SettlementResult,
    TankArrival, TankCharge,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub const TANKS: usize = 60;
pub const DAY_NS: i64 = 24 * HOUR_NS;
/// A graph that has not settled after so many passes never will.
pub const MOST_PASSES: u32 = 400;
/// Tonnes of crude an hour, if nobody says otherwise.
pub const CRUDE_T_H: u64 = 600;
/// Mol of hydrogen an hour out of the pipeline's buffer.
const HYDROGEN_MOL_H: i64 = 200_000;
const SHIP_T: f64 = 72_000.0;
const SHIP_EVERY_NS: i64 = 5 * DAY_NS;
/// The first ship. It comes in the middle of a day.
const SHIP_FIRST_NS: i64 = 2 * DAY_NS + 13 * HOUR_NS;
/// A tank for a product holds what runs down in so many hours.
const TANK_HOURS: i64 = 240;
const FG_A_GRAM: u128 = 1_000_000_000_000_000;
const FG_A_TONNE: u128 = 1_000_000 * FG_A_GRAM;

pub fn tank(n: usize) -> TankId {
    TankId::parse(&format!("spike-a/TK-{n}")).unwrap()
}
const CRUDE_TANK: usize = 1;
const HYDROGEN_TANK: usize = 2;
/// Each product has two tanks: one fills while the other one waits for its ship.
fn product_tank(rundown: usize, second: bool) -> usize {
    3 + 2 * rundown + usize::from(second)
}

fn class(name: &str) -> SegClassId {
    SegClassId::parse(name).unwrap()
}

fn world_id() -> WorldId {
    WorldId::parse("spike-a-world").unwrap()
}

fn seat() -> SeatId {
    SeatId::parse("seat-planner-1").unwrap()
}

fn channel(n: usize) -> ChannelId {
    ChannelId::parse(&format!("tank-{n:03}-level-t")).unwrap()
}

#[derive(Clone, Debug)]
pub enum Event {
    /// Every gauge is read.
    Gauges,
    /// The readings reach the manager.
    Publish,
    /// Full tanks are emptied into ships.
    Lift,
    /// The n-th ship with crude.
    Ship(u64),
    /// The manager looks at the levels and says how much crude the day gets.
    Morning,
    /// From now on the manager works by another plan, tonnes an hour.
    Plan(u64),
}

impl Event {
    fn digest(&self) -> Digest32 {
        let (kind, n) = match *self {
            Self::Gauges => (0u8, 0),
            Self::Publish => (1, 0),
            Self::Lift => (2, 0),
            Self::Ship(n) => (3, n),
            Self::Morning => (4, 0),
            Self::Plan(rate) => (5, rate),
        };
        let mut out = Encoder::new();
        out.field(&[kind]);
        out.field(&n.to_le_bytes());
        Digest32::of("forl.spike-a.event.v1", &out.into_bytes())
    }

    fn class(&self) -> PriorityClass {
        match self {
            Self::Ship(_) => PriorityClass::Exogenous,
            Self::Lift | Self::Plan(_) => PriorityClass::Commit,
            Self::Gauges => PriorityClass::Collect,
            Self::Publish => PriorityClass::Release,
            Self::Morning => PriorityClass::Wake,
        }
    }

    pub fn at(self, t: SimTimeNs) -> ScheduledEvent<Self> {
        let class = self.class();
        let within = if class == PriorityClass::Wake {
            WithinClass::Wake {
                role: "Planner".into(),
                seat: seat(),
            }
        } else {
            WithinClass::Stable
        };
        let digest = self.digest();
        let id = StableId::logical(
            "forl.spike-a.event.v1",
            &[&t.0.to_le_bytes(), digest.as_bytes()],
        );
        ScheduledEvent::new(EventKey { t, class, id }, within, digest, self)
    }
}

#[derive(Debug)]
pub enum DriverError {
    Plant(String),
    Budget(Stop),
}

fn refused(error: impl std::fmt::Debug) -> DriverError {
    DriverError::Plant(format!("{error:?}"))
}

/// What one reading of every gauge gave, in tonnes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reading {
    pub at: SimTimeNs,
    pub tonnes: Vec<i64>,
}

#[derive(Clone)]
pub struct Driver<'a> {
    plant: Arc<Plant<'a>>,
    clock: Clock,
    /// Whether an interval ends where a tank runs full.
    zooms: bool,
    timeline: ObservationTimeline,
    /// What the manager wants to run, and what runs today, t/h.
    plan_t_h: u64,
    crude_t_h: u64,
    /// Which of a product's two tanks fills.
    second: Vec<bool>,
    /// How much of each product a tonne of crude gave in the last interval, fg.
    yields_fg_t: Vec<u128>,
    full_fg: Arc<Vec<u128>>,
    readings: u64,
    /// The day's readings, for the log.
    pub today: Vec<Reading>,
}

/// Grams between two times at so many tonnes an hour. However a day is divided, its parts add up to the same.
fn grams(rate_t_h: u64, start: SimTimeNs, end: SimTimeNs) -> u64 {
    let until =
        |t: SimTimeNs| i128::from(t.0) * i128::from(rate_t_h) * 1_000_000 / i128::from(HOUR_NS);
    (until(end) - until(start)) as u64
}

impl<'a> Driver<'a> {
    pub fn plant(&self) -> &Plant<'a> {
        &self.plant
    }

    fn level_fg(state: &OperationalState<'a>, n: usize) -> u128 {
        state
            .farm()
            .tank(&tank(n))
            .expect("a tank of the site")
            .mass_fg()
    }

    /// The tank that `rundown` fills from now on.
    fn fills(&self, state: &OperationalState<'a>, rundown: usize) -> bool {
        let second = self.second[rundown];
        second ^ (Self::level_fg(state, product_tank(rundown, second)) >= self.full_fg[rundown])
    }

    fn period(&self) -> i64 {
        match self.clock {
            Clock::Hour => HOUR_NS,
            Clock::Day => DAY_NS,
        }
    }

    /// What a gauge shows: the level in whole tonnes, off by up to 3 in 10,000 of it. The same gauge and time always give the same error.
    fn shown(&self, n: usize, at: SimTimeNs, mass_fg: u128) -> i64 {
        let mut out = Encoder::new();
        out.field(&(n as u64).to_le_bytes());
        out.field(&at.0.to_le_bytes());
        let drawn = Digest32::of("forl.spike-a.gauge.v1", &out.into_bytes());
        let bytes: [u8; 8] = drawn.as_bytes()[..8].try_into().unwrap();
        let error = i128::from(u64::from_le_bytes(bytes) % 7) - 3;
        let kg = (mass_fg / (FG_A_TONNE / 1_000)) as i128;
        ((kg + kg * error / 10_000 + 500) / 1_000) as i64
    }

    fn lift(
        &self,
        state: &mut OperationalState<'a>,
    ) -> Result<Option<OperationalEffect>, DriverError> {
        let draw = |(rundown, _): (usize, &bool)| {
            let waiting = product_tank(rundown, !self.second[rundown]);
            (2 * Self::level_fg(state, waiting) >= self.full_fg[rundown]).then(|| BoundaryDraw {
                id: ReferenceKind::parse(&format!("lift-{rundown}")).unwrap(),
                source: tank(waiting),
                fraction: DrawFraction::new(1, 0).unwrap(),
                required_spec: None,
                destination: BoundaryDestination::Export,
            })
        };
        let draws: Vec<_> = self.second.iter().enumerate().filter_map(draw).collect();
        if draws.is_empty() {
            return Ok(None);
        }
        self.boundary(state, vec![], draws).map(Some)
    }

    fn boundary(
        &self,
        state: &mut OperationalState<'a>,
        receipts: Vec<TankArrival>,
        draws: Vec<BoundaryDraw>,
    ) -> Result<OperationalEffect, DriverError> {
        let m = self.plant.m;
        let operation = BoundaryOperation {
            at: state.now(),
            expected_head: state.head(),
            receipts,
            draws,
        };
        let context = BoundaryContext {
            graph: &self.plant.graph,
            layout: &m.layout,
            weights: &m.weights,
        };
        state
            .settle_boundary(context, operation)
            .map(OperationalEffect::Logistics)
            .map_err(refused)
    }

    fn ship(
        &self,
        state: &mut OperationalState<'a>,
        n: u64,
    ) -> Result<OperationalEffect, DriverError> {
        let m = self.plant.m;
        let arrival = |id: &str, n: usize, segregation: &str, contents| TankArrival {
            id: ReferenceKind::parse(id).unwrap(),
            tank: tank(n),
            segregation: class(segregation),
            contents: TankContents::plain(contents),
        };
        // One crude is heavier than the other, and they come in turns of three.
        let tilt = [0.0, 0.4, -0.3][(n % 3) as usize];
        let hydrogen = HYDROGEN_MOL_H * (SHIP_EVERY_NS / HOUR_NS) * 1_000_000;
        let receipts = vec![
            arrival("crude-cargo", CRUDE_TANK, "crude", crude(m, SHIP_T, tilt)),
            arrival("hydrogen", HYDROGEN_TANK, "hydrogen", m.gas(hydrogen)),
        ];
        self.boundary(state, receipts, vec![])
    }
}

impl<'a> OperationalDriver<'a> for Driver<'a> {
    type Event = Event;
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        let Self {
            plant,
            clock,
            zooms,
            timeline,
            plan_t_h,
            crude_t_h,
            second,
            yields_fg_t,
            full_fg,
            readings,
            today,
        } = self;
        out.field(plant.graph.digest().as_bytes());
        out.field(&[*clock as u8, u8::from(*zooms)]);
        out.field(timeline.evaluator_digest().as_bytes());
        for n in [*plan_t_h, *crude_t_h, *readings, today.len() as u64] {
            out.field(&n.to_le_bytes());
        }
        out.field(
            &second
                .iter()
                .map(|&second| u8::from(second))
                .collect::<Vec<_>>(),
        );
        for amount in yields_fg_t.iter().chain(full_fg.iter()) {
            out.field(&amount.to_le_bytes());
        }
        // The readings themselves stand in the timeline.
        Digest32::of("forl.spike-a.driver.v1", &out.into_bytes())
    }

    /// Where the next tank runs full, if the world zooms: rounded up to a whole minute, so that it is full then.
    fn next_interval_boundary(
        &self,
        state: &OperationalState<'a>,
        meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, DriverError> {
        meter.charge(WorkUnits(1)).map_err(DriverError::Budget)?;
        if !self.zooms {
            return Ok(None);
        }
        let minute = HOUR_NS as u128 / 60;
        let full = |rundown: usize| {
            let rate = self.yields_fg_t[rundown] * u128::from(self.crude_t_h);
            let level = Self::level_fg(state, product_tank(rundown, self.fills(state, rundown)));
            let room = self.full_fg[rundown].saturating_sub(level);
            (rate > 0).then(|| (room.div_ceil(rate / 60 + 1).max(1) * minute) as i64)
        };
        let soonest = (0..self.second.len()).filter_map(full).min();
        Ok(soonest.map(|after| SimTimeNs(state.now().0 + after)))
    }

    fn settle_interval(
        &mut self,
        state: &mut OperationalState<'a>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, DriverError> {
        let start = state.now();
        let plant = Arc::clone(&self.plant);
        let m = plant.m;
        self.second = (0..self.second.len())
            .map(|rundown| self.fills(state, rundown))
            .collect();
        let before: Vec<u128> = self
            .second
            .iter()
            .enumerate()
            .map(|(k, &second)| Self::level_fg(state, product_tank(k, second)))
            .collect();
        let charge = |feed: &Port, n: usize, wanted: u64| {
            let held = (Self::level_fg(state, n) / FG_A_GRAM) as u64;
            let left = held.checked_sub(wanted).ok_or_else(|| {
                DriverError::Plant(format!("tank {n} holds {held} g, {wanted} are wanted"))
            })?;
            let fraction = DrawFraction::new(wanted, left).map_err(refused)?;
            Ok(TankCharge {
                feed: feed.clone(),
                tank: tank(n),
                fraction,
                required_spec: None,
            })
        };
        let hydrogen =
            2 * (HYDROGEN_MOL_H as u64) * ((end.0 - start.0) / 1_000_000_000) as u64 / 3_600;
        let charges = vec![
            charge(&plant.crude, CRUDE_TANK, grams(self.crude_t_h, start, end))?,
            charge(&plant.hydrogen, HYDROGEN_TANK, hydrogen)?,
        ];
        let into = |(k, product): (usize, &Port)| ProductRoute {
            product: product.clone(),
            destination: ProductDestination::Tank {
                tank: tank(product_tank(k, self.second[k])),
                segregation: class(&format!("product-{k}")),
            },
        };
        let out = |product: &Port| ProductRoute {
            product: product.clone(),
            destination: ProductDestination::Export,
        };
        let product_routes = plant
            .rundowns
            .iter()
            .enumerate()
            .map(into)
            .chain(plant.exports.iter().map(out))
            .collect();
        let operation = IntervalOperation {
            start,
            end,
            enthalpy_model: plant.charge_model,
            charges,
            external_feeds: BTreeMap::new(),
            product_routes,
        };
        let context = SettlementContext {
            graph: &plant.graph,
            layout: &m.layout,
            weights: &m.weights,
            max_passes: MOST_PASSES,
            meter,
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0,
                max_cumulative_abs_residual_j: 0,
            },
        };
        let settled = state.settle(context, operation, &plant.kernels(), |charge, inventory| {
            plant.charge_heat(&charge.feed, inventory)
        });
        let settled = settled.map_err(refused)?;
        let crude_g = u128::from(grams(self.crude_t_h, start, end)).max(1);
        for (k, before) in before.into_iter().enumerate() {
            let gained = Self::level_fg(state, product_tank(k, self.second[k])) - before;
            self.yields_fg_t[k] = gained / crude_g * 1_000_000;
        }
        Ok(settled)
    }

    fn handle_event(
        &mut self,
        state: &mut OperationalState<'a>,
        event: &ScheduledEvent<Event>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Event>, DriverError> {
        meter.charge(WorkUnits(1)).map_err(DriverError::Budget)?;
        let now = state.now();
        let later = |event: Event, ns: i64| vec![event.at(SimTimeNs(now.0 + ns))];
        let (effect, generated) = match *event.payload() {
            Event::Gauges => {
                if (now.0 - self.period()) % DAY_NS == 0 {
                    self.today.clear();
                }
                let level = |n: usize| self.shown(n, now, Self::level_fg(state, n));
                let reading = Reading {
                    at: now,
                    tonnes: (1..=TANKS).map(level).collect(),
                };
                for (k, &tonnes) in reading.tonnes.iter().enumerate() {
                    let axis = TimeAxis::Sim(world_id());
                    let stamp = QuadTemporalStamp::new(
                        axis,
                        (now, SimTimeNs(now.0 + self.period())),
                        Some(now),
                        now,
                        now,
                        None,
                    )
                    .map_err(refused)?;
                    let key = ObservationKey {
                        sample: self.readings,
                        revision: 0,
                    };
                    let record = ObservationRecord::new(
                        channel(k + 1),
                        key,
                        stamp,
                        Rational::from_int(i128::from(tonnes)),
                        false,
                    );
                    self.timeline.queue_observation(record).map_err(refused)?;
                }
                self.readings += 1;
                self.today.push(reading);
                (None, later(Event::Gauges, self.period()))
            }
            Event::Publish => {
                self.timeline.advance_to(now).map_err(refused)?;
                (None, later(Event::Publish, self.period()))
            }
            Event::Morning => {
                let query = AsOf::at(TimeAxis::Sim(world_id()), now).map_err(refused)?;
                let seen = self.timeline.observe(&seat(), &query).map_err(refused)?;
                let crude = channel(CRUDE_TANK);
                let shown = seen
                    .channels()
                    .iter()
                    .find(|(channel, _)| *channel == crude)
                    .map(|(_, value)| &value.state);
                // Less than five days of crude: the manager saves some.
                let short = matches!(shown, Some(KnowledgeState::Known { value, .. }) if value.num() < i128::from(self.plan_t_h * 120));
                self.crude_t_h = if short {
                    self.plan_t_h * 17 / 20
                } else {
                    self.plan_t_h
                };
                (None, later(Event::Morning, DAY_NS))
            }
            Event::Plan(rate) => {
                self.plan_t_h = rate;
                self.crude_t_h = rate;
                (None, vec![])
            }
            Event::Lift => (self.lift(state)?, later(Event::Lift, DAY_NS)),
            Event::Ship(n) => (
                Some(self.ship(state, n)?),
                later(Event::Ship(n + 1), SHIP_EVERY_NS),
            ),
        };
        Ok(EventOutcome {
            effect: effect.unwrap_or_else(|| OperationalEffect::Observation(self.digest())),
            generated,
        })
    }
}

pub type World<'a> = OperationalSimulation<'a, Driver<'a>>;

/// A farm of 60 tanks. `held` and `room` belong to the products' tanks: their stocks, and how many femtograms each of a pair may hold.
fn farm<'a>(m: &'a Materials, held: Vec<StreamInventory>, room: &[u128]) -> TankFarm<'a> {
    let empty = || StreamInventory::new(&m.layout, [], []).unwrap();
    let seed = |n: usize, segregation: SegClassId, maximum_fg: u128, inventory| TankSeed {
        spec: TankSpec {
            id: tank(n),
            service: TankService::Intermediate,
            segregation,
            envelope: MassEnvelope {
                heel_fg: 0,
                minimum_stock_fg: 0,
                maximum_fg,
            },
        },
        contents: TankContents::plain(inventory),
    };
    let mut classes = vec![class("crude"), class("hydrogen")];
    let mut seeds = vec![
        seed(
            CRUDE_TANK,
            class("crude"),
            300_000 * FG_A_TONNE,
            crude(m, 100_000.0, 0.1),
        ),
        seed(
            HYDROGEN_TANK,
            class("hydrogen"),
            2_000 * FG_A_TONNE,
            m.gas(300_000_000_000_000),
        ),
    ];
    for (rundown, (stock, &room)) in held.into_iter().zip(room).enumerate() {
        let own = class(&format!("product-{rundown}"));
        seeds.push(seed(product_tank(rundown, false), own.clone(), room, stock));
        seeds.push(seed(
            product_tank(rundown, true),
            own.clone(),
            room,
            empty(),
        ));
        classes.push(own);
    }
    // The rest holds crude that waits.
    for n in seeds.len() + 1..=TANKS {
        seeds.push(seed(
            n,
            class("crude"),
            100_000 * FG_A_TONNE,
            crude(m, 30_000.0 + 1_000.0 * n as f64, 0.02 * (n % 10) as f64),
        ));
    }
    let registry = SegregationRegistry::new(
        classes.clone(),
        classes
            .into_iter()
            .map(|one| (one.clone(), one))
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let policy = OriginPolicy {
        retention_numerator: 1,
        retention_denominator: 100,
        max_entries: 8,
    };
    TankFarm::new(&m.layout, &m.weights, registry, policy, seeds).unwrap()
}

fn opened<'a>(
    plant: &Arc<Plant<'a>>,
    farm: TankFarm<'a>,
    full_fg: Vec<u128>,
    clock: Clock,
    zooms: bool,
) -> World<'a> {
    let m = plant.m;
    let empty = StreamInventory::new(&m.layout, [], []).unwrap();
    let nothing = m.inlet(empty, forl_flowsheet::network::caloric::CaloricPhase::Vapor);
    let process = FlowsheetState {
        holdups: plant.stock.clone(),
        tears: plant
            .tear
            .iter()
            .map(|port| (port.clone(), nothing.clone()))
            .collect(),
    };
    let sequence = FlowsheetSequence::new(
        &plant.graph,
        &m.layout,
        &m.weights,
        SimTimeNs(0),
        process,
        0,
    )
    .unwrap();
    let state = OperationalState::new(farm, sequence).unwrap();
    let readers = BTreeSet::from([seat()]);
    let definitions = (1..=TANKS).map(|n| ChannelDefinition {
        channel: channel(n),
        access: AccessClass::SeatRestricted(readers.clone()),
        freshness: FreshnessPolicy::Unlimited,
    });
    let mut timeline =
        ObservationTimeline::new(world_id(), SimTimeNs(0), definitions.collect()).unwrap();
    timeline.advance_to(SimTimeNs(0)).unwrap();
    let driver = Driver {
        plant: Arc::clone(plant),
        clock,
        zooms,
        timeline,
        plan_t_h: CRUDE_T_H,
        crude_t_h: CRUDE_T_H,
        second: vec![false; full_fg.len()],
        yields_fg_t: vec![0; full_fg.len()],
        full_fg: Arc::new(full_fg),
        readings: 0,
        today: Vec::new(),
    };
    let period = driver.period();
    let ops = ClockDecl::fixed(ClockName::parse("ops").unwrap(), period, SimDurationNs(0)).unwrap();
    let clocks = ClockSet::new(vec![ClockSchedule::fixed(ops).unwrap()]).unwrap();
    let mut events = vec![
        Event::Lift.at(SimTimeNs(DAY_NS)),
        Event::Ship(0).at(SimTimeNs(SHIP_FIRST_NS)),
    ];
    if plant.stages.observation {
        events.extend([Event::Gauges, Event::Publish].map(|event| event.at(SimTimeNs(period))));
        events.push(Event::Morning.at(SimTimeNs(DAY_NS)));
    }
    let order = PriorityOrder::canonical(vec!["Planner".into()]).unwrap();
    OperationalSimulation::new(state, driver, order, clocks, events).unwrap()
}

/// The site on its first day. What an hour gives to each product is found first, by an hour with tanks that hold everything. Then each product
/// gets two tanks that fill in ten days, and the first of them starts somewhere between empty and nearly full.
pub fn open<'a>(plant: &Arc<Plant<'a>>, clock: Clock, zooms: bool) -> World<'a> {
    let m = plant.m;
    let count = plant.rundowns.len();
    let huge = vec![1_000_000 * FG_A_TONNE; count];
    let empty = vec![StreamInventory::new(&m.layout, [], []).unwrap(); count];
    let mut trial = opened(
        plant,
        farm(m, empty, &huge),
        huge.clone(),
        Clock::Hour,
        false,
    );
    advance(&mut trial, SimTimeNs(HOUR_NS), u64::MAX).expect("the first hour settles");
    let hourly = |k: usize| {
        trial
            .state()
            .farm()
            .tank(&tank(product_tank(k, false)))
            .unwrap()
            .inventory()
            .clone()
    };
    let hourly: Vec<_> = (0..count).map(hourly).collect();
    let filled: Vec<u128> = hourly
        .iter()
        .map(|stock| mass_fg(m, stock) * TANK_HOURS as u128)
        .collect();
    let full = filled.iter().map(|mass| mass / 100 * 95).collect();
    // A tank just short of its mark in the morning takes another day of its product, a tenth of what it holds.
    let room: Vec<u128> = filled.iter().map(|mass| mass / 100 * 106).collect();
    let held = hourly
        .iter()
        .enumerate()
        .map(|(k, stock)| times(m, stock, TANK_HOURS * ((7 * k as i64) % 9) / 10))
        .collect();
    opened(plant, farm(m, held, &room), full, clock, zooms)
}

struct Meter {
    left: u64,
    /// Somebody asked for more than was left.
    stopped: bool,
}

impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        match self.left.checked_sub(units.0) {
            Some(left) => self.left = left,
            None => self.stopped = true,
        }
        if self.stopped {
            Err(Stop::Budget)
        } else {
            Ok(())
        }
    }

    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.left)
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum Halt {
    /// The work that was paid for is done (903).
    Budget,
    Refused(String),
}

pub type Boundary = forl_world::scheduling::ScheduledBoundaryResult;

/// Runs the world until `stop`, and gives what it did on the way and what is left of `work`.
pub fn advance(
    world: &mut World<'_>,
    stop: SimTimeNs,
    work: u64,
) -> Result<(Vec<Boundary>, u64), Halt> {
    use forl_world::scheduling::AdvanceBudget;
    let mut meter = Meter {
        left: work,
        stopped: false,
    };
    let most = AdvanceBudget {
        max_boundaries: u64::MAX,
        max_events: u64::MAX,
    };
    let report = world.advance_until(stop, most, &mut meter);
    match report.halt {
        None => Ok((report.boundaries, meter.left)),
        Some(_) if meter.stopped => Err(Halt::Budget),
        Some(error) => Err(Halt::Refused(format!("{error:?}"))),
    }
}
