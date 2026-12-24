//! Scheduled production and real cargo on the native synthetic L0 refinery.
//!
//! This development example is material-conserving and process-energy-audited,
//! but is not a sealed gym, a custody ledger or a calibrated refinery model.
//! Heating capacity uses actual interval endpoints and a fixed hourly anchor.
//! The gas accumulator collects and seals on its own physical cycle. Events
//! inside the cycle leave the sealed gas in its chamber until the next edge.
#[allow(
    clippy::duplicate_mod,
    clippy::module_inception,
    reason = "examples and tests include each other's files by path"
)]
#[allow(dead_code)]
#[path = "plant_dispatch.rs"]
mod plant;

use forl_clock::{
    ClockDecl, ClockName, ClockSchedule, ClockSet, EventKey, IntegralRate, PriorityClass, PriorityOrder,
    RateError, ScheduledEvent, SimDurationNs, StableId, WithinClass,
};
use forl_flowsheet::network::batch_accumulator::BatchCycle;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::{
    Digest32, Encoder, MaterialAmount, SimTimeNs, Stop, WorkMeter, WorkUnits,
};
use forl_flowsheet::settlement::PlantEnergyBudget;
use forl_flowsheet::CapacityRate;
use forl_tankage::{DrawFraction, ReferenceKind, SegClassId, TankAvailability, TankContents, TankId};
use forl_unitops::cdu::Draw;
use forl_world::scheduling::{
    AdvanceBudget, AdvanceError, EventOutcome, OperationalDriver, OperationalEffect, OperationalSimulation,
};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryError, BoundaryOperation,
    IntervalOperation, OperatingEnvelopeTransition, OperatingEnvelopeTransitionError,
    OperatingTankAvailabilityError, OperatingTankAvailabilityTransition,
    OperationalState, PeriodAccountingError, PeriodContext, PhysicalCloseOperation,
    ProductDestination, ProductRoute, SettlementContext, SettlementError, SettlementResult,
    TankArrival, TankCharge,
};
use plant::{ExampleTransitionError, PRESSURE_PA, id, port};
#[allow(
    unused_imports,
    reason = "files that include this one by path use the rest"
)]
pub use plant::{
    Controls, DISTILLATE, ExampleError, FG_PER_GRAM, H2, HEAVY, HOUR_NS, Materials, NAPHTHA, Opening as FarmOpening,
    StandingPlant, StorageLimits, load_opening, settle_edited, tank, transition, with_plant,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub enum Action {
    CargoAndLift {
        lift: bool,
        oil_umol: i64,
        hydrogen_umol: i64,
    },
    Mode {
        distillate: bool,
    },
    Observe {
        label: String,
    },
    ClosePeriod {
        period_id: ReferenceKind,
    },
    HeatingCapacity {
        rate: CapacityRate,
    },
    TankAvailability {
        tank: TankId,
        availability: TankAvailability,
    },
    /// A deliberate failing handler, used by rollback regressions.
    Reject,
}

impl Action {
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        match self {
            Self::CargoAndLift {
                lift,
                oil_umol,
                hydrogen_umol,
            } => {
                out.field(&[0, u8::from(*lift)]);
                out.field(&oil_umol.to_le_bytes());
                out.field(&hydrogen_umol.to_le_bytes());
            }
            Self::Mode { distillate } => out.field(&[1, u8::from(*distillate)]),
            Self::Observe { label } => {
                out.field(&[2]);
                out.field(label.as_bytes());
            }
            Self::Reject => out.field(&[3]),
            Self::ClosePeriod { period_id } => {
                out.field(&[4]);
                out.field(period_id.as_str().as_bytes());
            }
            Self::HeatingCapacity { rate } => {
                out.field(&[5]);
                out.field(rate.digest().as_bytes());
            }
            Self::TankAvailability { tank, availability } => {
                out.field(&[6]);
                out.field(tank.as_str().as_bytes());
                out.field(&[u8::from(*availability == TankAvailability::OutOfService)]);
            }
        }
        Digest32::of("forl.scheduled-dispatch.action.v1", &out.into_bytes())
    }
}

pub fn event(at: i64, class: PriorityClass, name: &str, action: Action) -> ScheduledEvent<Action> {
    ScheduledEvent::new(
        EventKey {
            t: SimTimeNs(at),
            class,
            id: StableId::logical("forl.scheduled-dispatch.event", &[name.as_bytes()]),
        },
        WithinClass::Stable,
        action.digest(),
        action,
    )
}

pub fn default_events(lift: bool) -> Vec<ScheduledEvent<Action>> {
    vec![
        event(
            3 * HOUR_NS / 2,
            PriorityClass::Commit,
            "cargo-and-lift",
            Action::CargoAndLift {
                lift,
                oil_umol: 2_000_000,
                hydrogen_umol: 7_500_000,
            },
        ),
        event(
            2 * HOUR_NS,
            PriorityClass::Commit,
            "distillate-mode",
            Action::Mode { distillate: true },
        ),
        event(
            3 * HOUR_NS,
            PriorityClass::Close,
            "closing-observation",
            Action::Observe {
                label: "end-of-run".into(),
            },
        ),
    ]
}

/// Exact cumulative quantization, so splitting an interval cannot lose grains.
/// The example's rate unit is the caller-selected integer account per hour.
pub fn integrated(rate: u64, start: SimTimeNs, end: SimTimeNs) -> Result<u64, DriverError> {
    if end <= start {
        return Err(DriverError::InvalidInterval);
    }
    IntegralRate::new(rate, SimDurationNs(HOUR_NS), SimTimeNs(0))
        .and_then(|rate| rate.integrate(start, end))
        .map_err(DriverError::Rate)
}

/// One capacity declaration shared by initial admission, each process interval,
/// logistics checks and explicit operating-mode transitions. Neither an event
/// split nor a resumed run moves its anchor or creates a fresh hourly allowance.
pub fn scheduled_controls() -> Controls {
    let controls = Controls::default();
    Controls {
        heating_capacity_rate: Some(CapacityRate::new(
            controls.heating_capacity_j, HOUR_NS, SimTimeNs(0),
        ).unwrap()),
        gas_batch_cycle: Some(BatchCycle::new(SimTimeNs(0), SimDurationNs(HOUR_NS)).unwrap()),
        ..controls
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub at: SimTimeNs,
    pub label: String,
    pub product_fg: u128,
    pub intervals: u64,
}

/// The name of the model that gives this driver's charges their heat.
pub const CHARGE_MODEL: &str = "forl.scheduled-dispatch.charge-at300K.v1";

#[derive(Clone)]
pub struct Driver<'a> {
    materials: &'a Materials,
    plant: StandingPlant<'a>,
    pub oil_umol_per_hour: u64,
    pub hydrogen_nmol_per_hour: u64,
    pub handled: Vec<StableId>,
    pub observations: Vec<Observation>,
}

#[derive(Debug)]
pub enum DriverError {
    InvalidInterval,
    InvalidCargo,
    Overflow,
    InsufficientStock,
    UnsupportedStock,
    Rate(RateError),
    Budget(Stop),
    Process(SettlementError<ExampleError>),
    Boundary(BoundaryError),
    Transition(ExampleTransitionError),
    Envelopes(OperatingEnvelopeTransitionError),
    TankAvailability(OperatingTankAvailabilityError),
    Period(PeriodAccountingError),
    ScriptedRefusal,
}

impl<'a> Driver<'a> {
    pub fn new(materials: &'a Materials) -> Self {
        Self::with_controls(materials, scheduled_controls())
    }

    pub fn with_controls(materials: &'a Materials, controls: Controls) -> Self {
        Self::on(StandingPlant::with_charge_model(materials, controls, CHARGE_MODEL))
    }

    /// Drive a plant that stands already.
    pub fn on(plant: StandingPlant<'a>) -> Self {
        Self {
            materials: plant.materials(),
            plant,
            oil_umol_per_hour: 2_000_000,
            hydrogen_nmol_per_hour: 7_500_000_000,
            handled: Vec::new(),
            observations: Vec::new(),
        }
    }

    pub fn mode(&self) -> &'static str {
        self.plant.controls().mode
    }

    pub fn into_plant(self) -> StandingPlant<'a> {
        self.plant
    }

    fn draw_fraction(&self, available: u64, requested: u64) -> Result<DrawFraction, DriverError> {
        if requested > available {
            return Err(DriverError::InsufficientStock);
        }
        // Zero draw is valid even from an empty tank.
        if requested == 0 {
            return DrawFraction::new(0, 1).map_err(|_| DriverError::UnsupportedStock);
        }
        DrawFraction::new(requested, available - requested)
            .map_err(|_| DriverError::UnsupportedStock)
    }
}

impl<'a> OperationalDriver<'a> for Driver<'a> {
    type Event = Action;
    type Error = DriverError;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.materials.layout.digest().as_bytes());
        out.field(self.materials.weights.digest().as_bytes());
        out.field(&self.materials.caloric.identity_bytes());
        let controls = self.plant.controls();
        out.field(controls.mode.as_bytes());
        out.field(&controls.severity.to_bits().to_le_bytes());
        out.field(&controls.heating_capacity_j.to_le_bytes());
        match controls.heating_capacity_rate {
            Some(rate) => {
                out.field(&[1]);
                out.field(rate.digest().as_bytes());
            }
            None => out.field(&[0]),
        }
        match controls.gas_batch_cycle {
            Some(cycle) => {
                out.field(&[1]);
                out.field(&cycle.anchor().0.to_le_bytes());
                out.field(&cycle.period().0.to_le_bytes());
            }
            None => out.field(&[0]),
        }
        out.field(&controls.budget.to_le_bytes());
        out.field(&[u8::from(controls.reverse_records)]);
        out.field(&self.oil_umol_per_hour.to_le_bytes());
        out.field(&self.hydrogen_nmol_per_hour.to_le_bytes());
        out.field(&(self.handled.len() as u64).to_le_bytes());
        for id in &self.handled {
            out.field(id.0.as_bytes());
        }
        out.field(&(self.observations.len() as u64).to_le_bytes());
        for observation in &self.observations {
            out.field(&observation.at.0.to_le_bytes());
            out.field(observation.label.as_bytes());
            out.field(&observation.product_fg.to_le_bytes());
            out.field(&observation.intervals.to_le_bytes());
        }
        Digest32::of("forl.scheduled-dispatch.driver.v3", &out.into_bytes())
    }

    fn next_interval_boundary(
        &self,
        state: &OperationalState<'a>,
        meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, DriverError> {
        self.plant.with(|graph, kernels| {
            graph.next_interval_boundary(state.now(), kernels, meter)
                .map_err(SettlementError::Flowsheet)
        }).map_err(DriverError::Process)
    }

    fn settle_interval(
        &mut self,
        state: &mut OperationalState<'a>,
        end: SimTimeNs,
        meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, DriverError> {
        let start = state.now();
        let oil = state
            .farm()
            .tank(&tank(1))
            .ok_or(DriverError::UnsupportedStock)?;
        let gas = state
            .farm()
            .tank(&tank(2))
            .ok_or(DriverError::UnsupportedStock)?;
        let carbon = match oil.inventory().rows().get(&HEAVY) {
            Some(MaterialAmount::Attributed { bulk_umol, .. }) => {
                u64::try_from(bulk_umol[0]).map_err(|_| DriverError::UnsupportedStock)?
            }
            None => 0,
            _ => return Err(DriverError::UnsupportedStock),
        };
        let hydrogen = match gas.inventory().rows().get(&H2) {
            Some(MaterialAmount::Species { umol, carry_nmol }) => {
                u64::try_from(i128::from(*umol) * 1000 + i128::from(*carry_nmol))
                    .map_err(|_| DriverError::UnsupportedStock)?
            }
            None => 0,
            _ => return Err(DriverError::UnsupportedStock),
        };
        let carbon_rate = self
            .oil_umol_per_hour
            .checked_mul(24)
            .ok_or(DriverError::Overflow)?;
        let oil_fraction = self.draw_fraction(carbon, integrated(carbon_rate, start, end)?)?;
        let hydrogen_fraction = self.draw_fraction(
            hydrogen,
            integrated(self.hydrogen_nmol_per_hour, start, end)?,
        )?;
        let m = self.materials;
        self.plant.with(|graph, kernels| {
            let routes = graph
                .product_ports()
                .iter()
                .cloned()
                .map(|product| {
                    let destination = if product.unit == id("CUT")
                        && (product.index == Draw::Naphtha as usize
                            || product.index == Draw::Diesel as usize)
                    {
                        ProductDestination::Tank {
                            tank: tank(3),
                            segregation: SegClassId::parse("products").unwrap(),
                        }
                    } else if product == port("CUT", Draw::AtmosphericResidue as usize) {
                        ProductDestination::Tank {
                            tank: tank(4),
                            segregation: SegClassId::parse("residue").unwrap(),
                        }
                    } else {
                        ProductDestination::Export
                    };
                    ProductRoute {
                        product,
                        destination,
                    }
                })
                .collect();
            let operation = IntervalOperation {
                start,
                end,
                enthalpy_model: self.plant.charge_model(),
                charges: vec![
                    TankCharge {
                        feed: port("HCU", 0),
                        tank: tank(1),
                        fraction: oil_fraction,
                        required_spec: None,
                    },
                    TankCharge {
                        feed: port("HCU", 1),
                        tank: tank(2),
                        fraction: hydrogen_fraction,
                        required_spec: None,
                    },
                ],
                external_feeds: BTreeMap::new(),
                product_routes: routes,
            };
            // These are Intermediate-service feed tanks. This internal charge
            // neither mints product coverage nor authorizes a Product lift.
            state.settle(
                SettlementContext {
                    graph,
                    layout: &m.layout,
                    weights: &m.weights,
                    max_passes: 1,
                    meter,
                    energy_budget: PlantEnergyBudget {
                        max_abs_residual_j: 0,
                        max_cumulative_abs_residual_j: 0,
                    },
                },
                operation,
                kernels,
                |charge, inventory| {
                    let phase = if charge.feed.index == 1 {
                        CaloricPhase::Vapor
                    } else {
                        CaloricPhase::Liquid
                    };
                    m.caloric
                        .evaluate(&m.layout, inventory, &m.weights, 300.0, PRESSURE_PA, phase)
                        .map(|value| value.enthalpy)
                        .map_err(ExampleError::Caloric)
                },
            )
        })
        .map_err(DriverError::Process)
    }

    fn handle_event(
        &mut self,
        state: &mut OperationalState<'a>,
        event: &ScheduledEvent<Action>,
        meter: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Action>, DriverError> {
        meter.charge(WorkUnits(1)).map_err(DriverError::Budget)?;
        self.handled.push(event.key().id);
        let m = self.materials;
        let effect = match event.payload() {
            Action::CargoAndLift {
                lift,
                oil_umol,
                hydrogen_umol,
            } => {
                if !(0..=20_000_000).contains(oil_umol)
                    || !(0..=100_000_000).contains(hydrogen_umol)
                {
                    return Err(DriverError::InvalidCargo);
                }
                let mut operation = BoundaryOperation {
                    at: state.now(),
                    expected_head: state.head(),
                    receipts: Vec::new(),
                    draws: Vec::new(),
                };
                if *lift {
                    operation.draws.push(BoundaryDraw {
                        id: ReferenceKind::parse("scheduled-intermediate-lift").unwrap(),
                        source: tank(3),
                        fraction: DrawFraction::new(1, 0).unwrap(),
                        required_spec: None,
                        destination: BoundaryDestination::Export,
                    });
                }
                if *oil_umol > 0 {
                    operation.receipts.push(TankArrival {
                        id: ReferenceKind::parse("scheduled-oil-cargo").unwrap(),
                        tank: tank(1),
                        segregation: SegClassId::parse("feed").unwrap(),
                        contents: TankContents::plain(m.oil(*oil_umol)),
                    });
                }
                if *hydrogen_umol > 0 {
                    operation.receipts.push(TankArrival {
                        id: ReferenceKind::parse("scheduled-hydrogen-cargo").unwrap(),
                        tank: tank(2),
                        segregation: SegClassId::parse("hydrogen").unwrap(),
                        contents: TankContents::plain(m.gas(*hydrogen_umol)),
                    });
                }
                let result = self.plant.with(|graph, _| {
                    Ok(state.settle_boundary(
                        BoundaryContext {
                            graph,
                            layout: &m.layout,
                            weights: &m.weights,
                        },
                        operation,
                    ))
                })
                .map_err(DriverError::Process)?
                .map_err(DriverError::Boundary)?;
                OperationalEffect::Logistics(result)
            }
            Action::Mode { distillate } => {
                let replacement = Controls {
                    mode: if *distillate { "distillate" } else { "naphtha" },
                    ..self.plant.controls()
                };
                let receipt =
                    plant::transition(state, m, self.plant.controls(), replacement, event.payload_digest())
                        .map_err(DriverError::Transition)?;
                self.plant = self.plant.under(replacement);
                OperationalEffect::Transition(receipt)
            }
            Action::Observe { label } => {
                let observation = Observation {
                    at: state.now(),
                    label: label.clone(),
                    product_fg: state.farm().tank(&tank(3)).unwrap().mass_fg(),
                    intervals: state.settled_intervals(),
                };
                self.observations.push(observation);
                OperationalEffect::Observation(self.digest())
            }
            Action::ClosePeriod { period_id } => {
                let receipt = state.close_physical_period(
                    PeriodContext { layout: &m.layout, weights: &m.weights },
                    PhysicalCloseOperation {
                        at: state.now(),
                        expected_head: state.head(),
                        period_id: period_id.clone(),
                    },
                ).map_err(DriverError::Period)?;
                OperationalEffect::PeriodClose(receipt)
            }
            Action::HeatingCapacity { rate } => {
                let replacement = Controls {
                    heating_capacity_rate: Some(*rate),
                    ..self.plant.controls()
                };
                let next = self.plant.under(replacement);
                let operation = OperatingEnvelopeTransition {
                    at: state.now(),
                    expected_head: state.head(),
                    expected_graph: state.process_sequence().graph_digest(),
                    decision: event.payload_digest(),
                };
                let receipt = self.plant.with(|current, _| {
                    next.with(|next, _| {
                        Ok(state.transition_envelopes(current, next, operation))
                    })
                })
                .map_err(DriverError::Process)?
                .map_err(DriverError::Envelopes)?;
                self.plant = next;
                OperationalEffect::EnvelopeTransition(receipt)
            }
            Action::TankAvailability { tank, availability } => {
                let receipt = state.transition_tank_availability(OperatingTankAvailabilityTransition {
                    tank: tank.clone(),
                    at: state.now(),
                    expected_head: state.head(),
                    availability: *availability,
                    decision: event.payload_digest(),
                }).map_err(DriverError::TankAvailability)?;
                OperationalEffect::TankAvailability(receipt)
            }
            Action::Reject => {
                self.plant = self.plant.under(Controls { mode: "distillate", ..self.plant.controls() });
                return Err(DriverError::ScriptedRefusal);
            }
        };
        Ok(EventOutcome {
            effect,
            generated: Vec::new(),
        })
    }
}

pub struct Meter(pub u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

pub fn simulation<'a>(
    materials: &'a Materials,
    limits: StorageLimits,
    events: Vec<ScheduledEvent<Action>>,
) -> OperationalSimulation<'a, Driver<'a>> {
    simulation_with_controls(materials, limits, scheduled_controls(), events)
}

pub fn simulation_with_controls<'a>(
    materials: &'a Materials,
    limits: StorageLimits,
    controls: Controls,
    events: Vec<ScheduledEvent<Action>>,
) -> OperationalSimulation<'a, Driver<'a>> {
    configured_simulation(materials, limits, controls, events, false)
}

/// Attach a whole-world material accounting baseline before any scheduled work.
/// Period closes retain separate, explicitly process-only energy evidence.
pub fn simulation_with_accounting<'a>(
    materials: &'a Materials,
    limits: StorageLimits,
    controls: Controls,
    events: Vec<ScheduledEvent<Action>>,
) -> OperationalSimulation<'a, Driver<'a>> {
    configured_simulation(materials, limits, controls, events, true)
}

fn configured_simulation<'a>(
    materials: &'a Materials,
    limits: StorageLimits,
    controls: Controls,
    events: Vec<ScheduledEvent<Action>>,
    accounting: bool,
) -> OperationalSimulation<'a, Driver<'a>> {
    let mut clocks = vec![ClockSchedule::fixed(
        ClockDecl::fixed(ClockName::parse("ops").unwrap(), HOUR_NS, SimDurationNs(0)).unwrap(),
    ).unwrap()];
    if let Some(cycle) = controls.gas_batch_cycle {
        clocks.push(ClockSchedule::fixed(ClockDecl::fixed(
            ClockName::parse("gas-batch").unwrap(), cycle.period().0, SimDurationNs(cycle.anchor().0),
        ).unwrap()).unwrap());
    }
    let clocks = ClockSet::new(clocks).unwrap();
    let mut state = plant::load_controlled(materials, limits, controls);
    if accounting {
        let head = state.head();
        state.begin_physical_accounting(
            PeriodContext { layout: &materials.layout, weights: &materials.weights }, head,
        ).expect("synthetic opening inventories admit exact physical accounting");
    }
    OperationalSimulation::new(
        state,
        Driver::with_controls(materials, controls),
        PriorityOrder::canonical(Vec::new()).unwrap(),
        clocks,
        events,
    )
    .unwrap()
}

pub fn generous_budget() -> AdvanceBudget {
    AdvanceBudget {
        max_boundaries: 16,
        max_events: 32,
    }
}

fn main() -> Result<(), String> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    if arguments.len() > 1 {
        return Err("expected [lift|hold]".into());
    }
    let lift = match arguments.first().map(String::as_str).unwrap_or("lift") {
        "lift" => true,
        "hold" => false,
        _ => return Err("expected lift or hold".into()),
    };
    let materials = Materials::new();
    let mut world = simulation(
        &materials,
        StorageLimits {
            product_capacity_fg: 800 * FG_PER_GRAM,
            ..StorageLimits::default()
        },
        default_events(lift),
    );
    let report = world.advance_until(SimTimeNs(3 * HOUR_NS), generous_budget(), &mut Meter(1000));
    println!("lane=synthetic gate_eligible=false scope=scheduled-physical-operations");
    println!("reached_ns,accepted_boundaries,process_intervals,product_stock_fg,mode,checkpoint");
    println!(
        "{},{},{},{},{},{}",
        report.reached.0,
        report.boundaries.len(),
        world.state().settled_intervals(),
        world.state().farm().tank(&tank(3)).unwrap().mass_fg(),
        world.driver().mode(),
        world.digest()
    );
    if let Some(error) = report.halt {
        let code = match &error {
            AdvanceError::Driver { source: DriverError::Process(error), .. } => error.refusal_code_with(ExampleError::refusal_code),
            _ => None,
        };
        return Err(format!(
            "scheduled boundary refused with accepted progress retained: refusal {code:?}: {error:?}"
        ));
    }
    Ok(())
}
