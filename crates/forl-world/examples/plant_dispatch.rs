//! Atomic storage-to-process settlement over three contiguous intervals.
//!
//! Reuses the repository's declared synthetic L0 chemistry and caloric fixture.
//! Farm stocks are material-only. Process streams and the gas accumulator carry
//! explicit energy; no whole-farm thermal, custody, qualification or WorldRunner
//! admission is claimed.
#[allow(clippy::duplicate_mod, reason = "examples and tests include each other's files by path")]
#[path = "../../forl-flowsheet/examples/l0_conversion/material.rs"]
mod material;

use forl_balance::IntegerApportioner;
use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::batch_accumulator::{BatchAccumulator, BatchCycle, BatchError, CycleError};
use forl_flowsheet::network::caloric::{CaloricError, CaloricPhase};
use forl_flowsheet::network::l0::{L0KernelError, L0Operation, L0PhaseAssignment, L0VectorKernel};
use forl_flowsheet::network::thermal::{PtFlashSettings, ThermalFlashKernel, ThermalFlashModel, ThermalKernelError};
use forl_flowsheet::network::*;
use forl_flowsheet::{
    CapacityRate, FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Link, Port,
    RateEnvelopes, RunError, UnitNode, UtilityCapacity, UtilityCapacityRate, UtilityKind,
};
use forl_tankage::{
    DrawFraction, MassEnvelope, OriginPolicy, SegClassId, SegregationRegistry, TankContents,
    TankFarm, TankId, TankSeed, TankService, TankSpec,
};
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use forl_unitops::cdu::{CutCard, CutError, Draw, FeedAccount};
use forl_unitops::separation::{FlashBinding, FlashConditions, PhaseOutlet};
use forl_world::{
    IntervalOperation, OperatingTransition, OperatingTransitionError, OperatingTransitionReceipt,
    OperationalState, ProductDestination, ProductRoute, SettlementContext, SettlementError,
    SettlementResult, TankCharge,
};
pub use material::{DISTILLATE, H2, HEAVY, Materials, N2, NAPHTHA, PRESSURE_PA, TEMPERATURE_K};
use std::collections::BTreeMap;
use std::sync::Arc;

pub const HOUR_NS: i64 = 3_600_000_000_000;
pub const FG_PER_GRAM: u128 = 1_000_000_000_000_000;
const GAS_CONSTANT_J_PER_MOL_K: f64 = 8.314_462_618_153_24;

#[derive(Clone, Copy, Debug)]
pub struct StorageLimits {
    pub product_capacity_fg: u128,
    pub residue_capacity_fg: u128,
    pub hydrogen_umol: i64,
}
impl Default for StorageLimits {
    fn default() -> Self {
        Self {
            product_capacity_fg: 2000 * FG_PER_GRAM,
            residue_capacity_fg: 600 * FG_PER_GRAM,
            hydrogen_umol: 30_000_000,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub mode: &'static str,
    pub severity: f64,
    /// Absolute allowance for legacy, fixed-interval examples. A supplied rate
    /// replaces this limit and stays pinned across every interval and mode.
    pub heating_capacity_j: i128,
    pub heating_capacity_rate: Option<CapacityRate>,
    /// An anchored collection/sealing cycle used by scheduled dispatch.
    /// Legacy one-step examples retain their single-holdup exchange model.
    pub gas_batch_cycle: Option<BatchCycle>,
    pub budget: u64,
    pub reverse_records: bool,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            mode: "naphtha",
            severity: 0.0,
            heating_capacity_j: 10_000_000,
            heating_capacity_rate: None,
            gas_batch_cycle: None,
            budget: 3,
            reverse_records: false,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    InvalidOperation,
    Overflow,
    BufferStateMismatch,
    BatchCycle(CycleError),
    NonGasAccumulator,
    Reactor(L0KernelError),
    Cut(CutError),
    Drum(ThermalKernelError),
    Caloric(CaloricError),
    Network(NetworkKernelError),
    Inventory(InventoryError),
    Reference(EnergyReferenceMismatch),
}

#[derive(Debug)]
pub enum ExampleTransitionError {
    Setup(SettlementError<ExampleError>),
    Transition(OperatingTransitionError),
}
impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Overflow | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::Reference(_) => Some(924),
            Self::Reactor(e) => e.refusal_code(),
            Self::Drum(e) => e.refusal_code(),
            Self::Caloric(e) => e.refusal_code(),
            Self::Network(e) => e.refusal_code(),
            Self::BufferStateMismatch => Some(103),
            Self::InvalidOperation | Self::NonGasAccumulator => Some(106),
            _ => None,
        }
    }
}

pub fn id(kind: &str) -> UnitId {
    UnitId::parse(&format!("plant-dispatch/{kind}-1")).unwrap()
}
pub fn port(kind: &str, index: usize) -> Port {
    Port::new(id(kind), index)
}
pub fn tank(number: u8) -> TankId {
    TankId::parse(&format!("plant-dispatch/TK-{number}")).unwrap()
}
pub fn feed_spec() -> Digest32 {
    Digest32::of(
        "forl.plant-dispatch.feed-spec",
        b"synthetic-quality-generation-v1",
    )
}
fn class(name: &str) -> SegClassId {
    SegClassId::parse(name).unwrap()
}

pub fn stock_inventory(state: &OperationalState<'_>) -> Vec<StreamInventory> {
    state
        .farm()
        .tanks()
        .values()
        .map(|tank| tank.inventory().clone())
        .collect()
}

pub fn load(m: &Materials, limits: StorageLimits) -> OperationalState<'_> {
    load_controlled(m, limits, Controls::default())
}

pub fn load_controlled(
    m: &Materials,
    limits: StorageLimits,
    control: Controls,
) -> OperationalState<'_> {
    load_opening(m, limits, control, Opening {
        feed: m.oil(8_000_000), product_service: TankService::Intermediate, idle: vec![],
    })
}

/// What the farm opens with, apart from the four working tanks' own shape.
pub struct Opening {
    pub feed: StreamInventory,
    /// Only a product tank can be sampled and released.
    pub product_service: TankService,
    /// Stocks of further tanks, which no process stream touches.
    pub idle: Vec<StreamInventory>,
}

pub fn idle_tank(index: usize) -> TankId {
    TankId::parse(&format!("plant-dispatch/TK-{}", 101 + index)).unwrap()
}

pub fn load_opening(
    m: &Materials,
    limits: StorageLimits,
    control: Controls,
    opening: Opening,
) -> OperationalState<'_> {
    open_plant(&StandingPlant::new(m, control), limits, opening)
}

/// The stocks with which `plant` starts.
pub fn open_plant<'a>(plant: &StandingPlant<'a>, limits: StorageLimits, opening: Opening) -> OperationalState<'a> {
    let (m, control) = (plant.materials(), plant.controls());
    let empty = StreamInventory::new(&m.layout, [], []).unwrap();
    let initial = [
        opening.feed,
        m.gas(limits.hydrogen_umol),
        empty.clone(),
        empty.clone(),
    ];
    let names = ["feed", "hydrogen", "products", "residue"];
    let classes: Vec<_> = names.into_iter().map(class).collect();
    let registry = SegregationRegistry::new(
        classes.clone(),
        classes
            .iter()
            .cloned()
            .map(|key| (key.clone(), key))
            .collect::<Vec<_>>(),
    )
    .unwrap();
    // A larger plant than the toy starts with full tanks.
    let holds = |stock: &StreamInventory| u128::try_from(m.weights.mass_fg(&stock.elements(&m.layout).unwrap()).unwrap()).unwrap();
    let capacities = [
        holds(&initial[0]).max(4000 * FG_PER_GRAM),
        holds(&initial[1]).max(1000 * FG_PER_GRAM),
        limits.product_capacity_fg,
        limits.residue_capacity_fg,
    ];
    let mut seeds: Vec<_> = initial
        .into_iter()
        .enumerate()
        .map(|(index, inventory)| TankSeed {
            spec: TankSpec {
                id: tank(index as u8 + 1),
                service: if index == 2 { opening.product_service } else { TankService::Intermediate },
                segregation: classes[index].clone(),
                envelope: MassEnvelope {
                    heel_fg: 0,
                    minimum_stock_fg: 0,
                    maximum_fg: capacities[index],
                },
            },
            contents: TankContents::plain(inventory),
        })
        .collect();
    seeds.extend(opening.idle.into_iter().enumerate().map(|(index, inventory)| TankSeed {
        spec: TankSpec {
            id: idle_tank(index),
            service: TankService::Intermediate,
            segregation: classes[0].clone(),
            envelope: MassEnvelope { heel_fg: 0, minimum_stock_fg: 0, maximum_fg: capacities[0] },
        },
        contents: TankContents::plain(inventory),
    }));
    let mut farm = TankFarm::new(
        &m.layout,
        &m.weights,
        registry,
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        seeds,
    )
    .unwrap();
    // This is native material release coverage, not authority to ship a product.
    let released = farm.tank(&tank(1)).unwrap().mass_fg();
    farm.release(&tank(1), feed_spec(), released).unwrap();
    let zero_h = m.inlet(empty.clone(), CaloricPhase::Vapor).enthalpy;
    let process = FlowsheetState {
        holdups: BTreeMap::from([(
            id("BUFFER"),
            vec![
                ProcessHoldup {
                    inventory: empty,
                    energy: StoredInternalEnergy::from_total_enthalpy(zero_h, 0).unwrap(),
                };
                if control.gas_batch_cycle.is_some() { 2 } else { 1 }
            ],
        )]),
        tears: BTreeMap::new(),
    };
    plant.with(|graph, _| {
        let sequence =
            FlowsheetSequence::new(graph, &m.layout, &m.weights, SimTimeNs(0), process, 0)
                .map_err(SettlementError::Sequence)?;
        OperationalState::new(farm, sequence).map_err(SettlementError::State)
    })
    .unwrap()
}

fn failure(unit: &str, source: ExampleError) -> SettlementError<ExampleError> {
    SettlementError::Flowsheet(RunError::Kernel {
        unit: id(unit),
        source,
    })
}
fn batch_error(error: BatchError<ExampleError>) -> ExampleError {
    match error {
        BatchError::Network(source) => ExampleError::Network(source),
        BatchError::Thermal(source) => source,
        BatchError::Cycle(source) => ExampleError::BatchCycle(source),
        BatchError::OpeningEnergy { .. } | BatchError::EnergyOnEmptyStock => ExampleError::BufferStateMismatch,
    }
}

fn cut_error(error: CutError) -> ExampleError {
    match error {
        CutError::Inventory(error) => ExampleError::Inventory(error),
        CutError::Split(error) => ExampleError::Network(NetworkKernelError::Split(error)),
        other => ExampleError::Cut(other),
    }
}

pub struct Meter(pub u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits { WorkUnits(self.0) }
}

fn pv_j(inventory: &StreamInventory) -> Result<u64, ExampleError> {
    if !inventory.traces().is_empty() {
        return Err(ExampleError::NonGasAccumulator);
    }
    let mut nmol = 0i128;
    for (&component, amount) in inventory.rows() {
        if component != H2 && component != N2 {
            return Err(ExampleError::NonGasAccumulator);
        }
        let MaterialAmount::Species { umol, carry_nmol } = amount else {
            return Err(ExampleError::NonGasAccumulator);
        };
        nmol = nmol
            .checked_add(i128::from(*umol) * 1000 + i128::from(*carry_nmol))
            .ok_or(ExampleError::Overflow)?;
    }
    // Explicit ideal-gas PV at the fixed process temperature. This is C1
    // caloric accounting rounded once to integer joules; material stays exact.
    let pv = (nmol as f64 * GAS_CONSTANT_J_PER_MOL_K * TEMPERATURE_K / 1e9).round_ties_even();
    if !pv.is_finite() || !(0.0..9_223_372_036_854_775_808.0).contains(&pv) {
        return Err(ExampleError::Overflow);
    }
    Ok(pv as u64)
}

pub fn settle(
    state: &mut OperationalState<'_>,
    m: &Materials,
    start: SimTimeNs,
    end: SimTimeNs,
    fraction: DrawFraction,
    control: Controls,
) -> Result<SettlementResult, SettlementError<ExampleError>> {
    settle_edited(state, m, start, end, fraction, control, |_| {})
}

pub type Kernel<'a> = Box<dyn UnitKernel<Error = ExampleError> + 'a>;

/// The kernels and the graph for one set of controls.
struct Built<'a> {
    graph: FlowsheetGraph,
    kernels: BTreeMap<UnitId, Kernel<'a>>,
}

impl Built<'_> {
    fn apply<T>(
        &self,
        apply: impl FnOnce(
            &FlowsheetGraph,
            &BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>>,
        ) -> Result<T, SettlementError<ExampleError>>,
    ) -> Result<T, SettlementError<ExampleError>> {
        let kernels = self
            .kernels
            .iter()
            .map(|(id, kernel)| (id.clone(), &**kernel as &dyn UnitKernel<Error = ExampleError>))
            .collect();
        apply(&self.graph, &kernels)
    }
}

/// Further units behind the separator, one after the other: a larger plant than the toy (RC-12.2). Each sends its side product to a tank of its own,
/// `idle_tank(n)` for the n-th, and the rest on to the next. What the last one of a row leaves goes where the separator's product went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tail {
    /// The separator shares the further cuts evenly among naphtha, diesel and residue, and the units stand behind the three in turn. Otherwise all
    /// further cuts are residue, and every unit stands behind it.
    pub three_rows: bool,
    /// Cut a tenth off every account. Rung L0.
    pub splitters: usize,
    /// Boil off what is light enough, each one hotter than the one before. Rung L1: a phase equilibrium of all the cuts.
    pub drums: usize,
}

/// A drum's liquid leaves at its first outlet and its vapour at the second. The splitters have the same order.
const REST: usize = 0;
const SIDE: usize = 1;

impl Tail {
    fn units(self) -> impl Iterator<Item = UnitId> {
        let named = |kind: &'static str| move |n| UnitId::parse(&format!("plant-dispatch/{kind}-{}", n + 1)).unwrap();
        (0..self.splitters).map(named("SPLIT")).chain((0..self.drums).map(named("DRUM")))
    }

    /// The draws of the separator that get further cuts, from the lightest to the heaviest.
    fn draws(self) -> &'static [Draw] {
        if self.three_rows { &[Draw::Naphtha, Draw::Diesel, Draw::AtmosphericResidue] } else { &[Draw::AtmosphericResidue] }
    }

    /// The draw that a further cut leaves the separator with.
    fn draw(self, m: &Materials, cut: ComponentIx) -> Draw {
        let cuts: Vec<_> = m.extra_cuts().collect();
        let place = cuts.iter().position(|&known| known == cut).unwrap();
        self.draws()[place * self.draws().len() / cuts.len()]
    }

    /// The units behind the `row`-th of these draws, in the order of the flow.
    fn row(self, row: usize) -> impl Iterator<Item = UnitId> {
        self.units().skip(row).step_by(self.draws().len())
    }

    /// Every product of the plant and where it goes.
    fn products(self) -> Vec<(Port, ProductDestination)> {
        let to = |tank, segregation| ProductDestination::Tank { tank, segregation: class(segregation) };
        let mut products: Vec<_> = (0..7)
            .filter(|&index| index != Draw::OffGas as usize)
            .map(|index| {
                let row = self.draws().iter().position(|&draw| draw as usize == index);
                let last = row.and_then(|row| self.row(row).last()).map_or(port("CUT", index), |unit| Port::new(unit, REST));
                let place = if [Draw::Naphtha as usize, Draw::Diesel as usize].contains(&index) {
                    to(tank(3), "products")
                } else if index == Draw::AtmosphericResidue as usize {
                    to(tank(4), "residue")
                } else {
                    ProductDestination::Export
                };
                (last, place)
            })
            .collect();
        products.push((port("BUFFER", 0), ProductDestination::Export));
        products.extend(self.units().enumerate().map(|(n, unit)| (Port::new(unit, SIDE), to(idle_tank(n), "feed"))));
        products
    }

    /// Each draw goes through every unit of its row in turn.
    fn links(self) -> Vec<Link> {
        let mut links = Vec::new();
        for (row, &draw) in self.draws().iter().enumerate() {
            let mut from = port("CUT", draw as usize);
            for unit in self.row(row) {
                let outlet = std::mem::replace(&mut from, Port::new(unit.clone(), REST));
                links.push(Link { outlet, inlet: Port::new(unit, 0), tear: false });
            }
        }
        links
    }

    /// The temperature of the `n`-th drum: the mean boiling point of the molecules in its row, where a mixture always has two phases, and 2 K more
    /// for each drum before it.
    fn drum_k(self, m: &Materials, n: usize) -> f64 {
        let rows = self.draws().len();
        let draw = self.draws()[(self.splitters + n) % rows];
        let further: Vec<_> = m.extra_cuts().filter(|&cut| self.draw(m, cut) == draw).collect();
        let row = made_up_cuts(m).into_iter().filter(|(cut, ..)| further.contains(cut));
        let [moles, sum] = row.fold([0.0; 2], |[moles, sum], (_, boils_k, along)| {
            let share = 1.0 / molar_mass_fg_per_nmol(along) as f64;
            [moles + share, sum + share * boils_k]
        });
        sum / moles + 2.0 * (n / rows) as f64
    }
}

/// Synthetic like all chemistry here: boiling points and molar masses that rise evenly from the first cut to the last. Each cut comes with its
/// boiling point in kelvins and its place between 0 and 1. No drum gets so hot that it leaves the range of the heat model.
fn made_up_cuts(m: &Materials) -> Vec<(ComponentIx, f64, f64)> {
    // The toy's three cuts are the lightest of each third, so each boils like the further cuts of its row.
    let mut cuts: Vec<_> = m.extra_cuts().collect();
    let third = cuts.len() / 3;
    for (place, cut) in [(2 * third, HEAVY), (third, DISTILLATE), (0, NAPHTHA)] {
        cuts.insert(place, cut);
    }
    let along = |k| k as f64 / cuts.len() as f64;
    cuts.iter().enumerate().map(|(k, &cut)| (cut, 450.0 + 230.0 * along(k), along(k))).collect()
}

fn molar_mass_fg_per_nmol(along: f64) -> u64 {
    120_000_000 + (480_000_000.0 * along) as u64
}

fn boiling(m: &Materials) -> BTreeMap<ComponentIx, FlashBinding> {
    let mut bindings: BTreeMap<_, _> = made_up_cuts(m)
        .into_iter()
        .map(|(cut, boils_k, along)| {
            let pressure =
                LeeKeslerCard::from_normal_boiling_point(1.35 * boils_k, 2_500_000.0, boils_k, 440.0, 1.34 * boils_k).unwrap();
            (cut, FlashBinding::Attributed { pressure, molar_mass_fg_per_nmol: molar_mass_fg_per_nmol(along) })
        })
        .collect();
    bindings.extend([H2, N2].map(|gas| (gas, FlashBinding::Bypass(PhaseOutlet::Vapor))));
    bindings
}

fn drum(m: &Materials, temperature_k: f64) -> Result<ThermalFlashKernel<'_>, ThermalKernelError> {
    ThermalFlashKernel::pt(
        m.card("card:drum:l1:plant-dispatch@0.1.0"),
        &m.layout,
        ThermalFlashModel {
            weights: &m.weights,
            caloric: &m.caloric,
            bindings: boiling(m),
            free_traces: [TraceAccount::SodiumChloride, TraceAccount::Mercury].map(|trace| (trace, PhaseOutlet::Liquid)).into(),
        },
        PtFlashSettings {
            conditions: FlashConditions {
                temperature_k,
                pressure_pa: 100_000.0,
                beta_tolerance: 1e-12,
                iterations: 48,
                recovery_denominator: 1_000_000,
            },
            minimum_heat_into_unit_j: i64::MIN / 4,
            maximum_heat_into_unit_j: i64::MAX / 4,
        },
    )
}

fn splitter(m: &Materials) -> Result<impl UnitKernel<Error = ExampleError> + '_, SettlementError<ExampleError>> {
    // The recipients are the two outlets by number.
    let shares = [(REST, 9), (SIDE, 1)].map(|(outlet, weight)| RecipientWeight { component: ComponentIx(outlet as u32), weight });
    let spec = KernelSpec {
        card: m.card("card:splitter:l0:plant-dispatch@0.1.0"),
        rung: Rung::L0,
        inlet_count: 1,
        outlet_count: 2,
        holdup_count: 0,
        sink_count: 0,
    };
    FnKernel::new(spec, move |_: &ComponentLayout, inputs: &[ProcessStream], opening: &[ProcessHoldup]| {
        if inputs.len() != 1 || !opening.is_empty() {
            return Err(ExampleError::InvalidOperation);
        }
        let parts = inputs[0].inventory.split(&IntegerApportioner, &shares).map_err(|e| ExampleError::Network(NetworkKernelError::Split(e)))?;
        let mut output = KernelOutput::transfer(Vec::with_capacity(2));
        output.apportionment_receipts = parts.receipts;
        let flow = |stream: &ProcessStream| stream.flow_enthalpy_on(m.reference).map(i128::from).map_err(ExampleError::Reference);
        let mut heat = -flow(&inputs[0])?;
        for (_, inventory) in parts.children {
            let enthalpy = m
                .caloric
                .evaluate(&m.layout, &inventory, &m.weights, TEMPERATURE_K, PRESSURE_PA, CaloricPhase::Liquid)
                .map_err(ExampleError::Caloric)?
                .enthalpy;
            output.outlets.push(ProcessStream { inventory, enthalpy });
            heat += flow(&output.outlets[output.outlets.len() - 1])?;
        }
        output.heat_into_unit_j = i64::try_from(heat).map_err(|_| ExampleError::Overflow)?;
        Ok(output)
    })
    .map_err(|e| failure("SPLIT", ExampleError::Network(e)))
}

/// Controls and the plant built for them (RC-18.1). It is built once, however many hours it runs. Both are private and change together,
/// so the plant always is the one that the controls describe. Controls that no plant can follow are refused when the plant is used.
#[derive(Clone)]
pub struct StandingPlant<'a> {
    m: &'a Materials,
    controls: Controls,
    tail: Tail,
    charge_model: Digest32,
    built: Option<Arc<Built<'a>>>,
}

impl<'a> StandingPlant<'a> {
    pub fn new(m: &'a Materials, controls: Controls) -> Self {
        Self::with_charge_model(m, controls, "forl.plant-dispatch.charge-enthalpy-at300K")
    }

    /// `name` is the caller's name for the model that gives a charge its heat. The records of an interval carry its digest.
    pub fn with_charge_model(m: &'a Materials, controls: Controls, name: &'static str) -> Self {
        let charge_model = Digest32::of(name, &m.caloric.identity_bytes());
        Self::built(m, controls, Tail::default(), charge_model)
    }

    fn built(m: &'a Materials, controls: Controls, tail: Tail, charge_model: Digest32) -> Self {
        Self { m, controls, tail, charge_model, built: build(m, controls, tail).ok().map(Arc::new) }
    }

    /// The same plant under other controls.
    pub fn under(&self, controls: Controls) -> Self {
        Self::built(self.m, controls, self.tail, self.charge_model)
    }

    /// The same plant with these units behind the residue.
    pub fn with_tail(&self, tail: Tail) -> Self {
        Self::built(self.m, self.controls, tail, self.charge_model)
    }

    /// The same plant with every kernel inside another, for a measurement.
    pub fn wrapping(&self, mut wrap: impl FnMut(&UnitId, Kernel<'a>) -> Kernel<'a>) -> Self {
        let mut built = build(self.m, self.controls, self.tail).unwrap();
        built.kernels = built.kernels.into_iter().map(|(id, kernel)| (id.clone(), wrap(&id, kernel))).collect();
        Self { built: Some(Arc::new(built)), ..self.clone() }
    }

    pub fn charge_model(&self) -> Digest32 {
        self.charge_model
    }

    pub fn materials(&self) -> &'a Materials {
        self.m
    }

    pub fn controls(&self) -> Controls {
        self.controls
    }

    pub fn with<T>(
        &self,
        apply: impl FnOnce(
            &FlowsheetGraph,
            &BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>>,
        ) -> Result<T, SettlementError<ExampleError>>,
    ) -> Result<T, SettlementError<ExampleError>> {
        match &self.built {
            Some(built) => built.apply(apply),
            None => build(self.m, self.controls, self.tail)?.apply(apply),
        }
    }
}

pub fn with_plant<T>(
    m: &Materials,
    control: Controls,
    apply: impl FnOnce(
        &FlowsheetGraph,
        &BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>>,
    ) -> Result<T, SettlementError<ExampleError>>,
) -> Result<T, SettlementError<ExampleError>> {
    build(m, control, Tail::default())?.apply(apply)
}

fn build(m: &Materials, control: Controls, tail: Tail) -> Result<Built<'_>, SettlementError<ExampleError>> {
    if control.heating_capacity_rate.is_none() && control.heating_capacity_j < 0 {
        return Err(failure("HCU", ExampleError::InvalidOperation));
    }
    let source = m.card("card:hcu:l0:plant-dispatch@0.1.0");
    let reactor = L0VectorKernel::new(
        &m.layout,
        source.clone(),
        m.reactor(source.unit_card().clone()),
        &m.weights,
        &m.caloric,
        2,
        L0PhaseAssignment {
            vapor_components: vec![H2, N2],
            vapor_traces: vec![],
        },
        L0Operation {
            mode: control.mode.into(),
            attributes: BTreeMap::from([("severity".into(), control.severity)]),
            temperature_k: TEMPERATURE_K,
            pressure_pa: PRESSURE_PA,
            heat_duty_j: [-10_000_000, 10_000_000],
        },
    )
    .map_err(|e| failure("HCU", ExampleError::Reactor(e)))?;
    let reactor = MapError::new(reactor, ExampleError::Reactor);
    let mut routes = vec![
        (FeedAccount::Component(H2), Draw::OffGas.exclusive()),
        (FeedAccount::Component(N2), Draw::OffGas.exclusive()),
        (
            FeedAccount::Component(HEAVY),
            Draw::AtmosphericResidue.exclusive(),
        ),
        (FeedAccount::Component(NAPHTHA), Draw::Naphtha.exclusive()),
        (FeedAccount::Component(DISTILLATE), Draw::Diesel.exclusive()),
        (
            FeedAccount::FreeTrace(TraceAccount::SodiumChloride),
            Draw::AtmosphericResidue.exclusive(),
        ),
        (
            FeedAccount::FreeTrace(TraceAccount::Mercury),
            Draw::AtmosphericResidue.exclusive(),
        ),
    ];
    routes.extend(m.extra_cuts().map(|cut| (FeedAccount::Component(cut), tail.draw(m, cut).exclusive())));
    let cut = CutCard::new(&m.layout, routes.iter().copied()).map_err(|e| failure("CUT", cut_error(e)))?;
    let mut binding = Encoder::new();
    binding.field(m.layout.digest().as_bytes());
    binding.field(m.weights.digest().as_bytes());
    binding.field(&m.caloric.identity_bytes());
    binding.field(&TEMPERATURE_K.to_bits().to_le_bytes());
    binding.field(&PRESSURE_PA.to_bits().to_le_bytes());
    for (account, weights) in routes {
        match account {
            FeedAccount::Component(component) => {
                binding.field(&[0]);
                binding.field(&component.0.to_le_bytes());
            }
            FeedAccount::FreeTrace(trace) => {
                binding.field(&[1]);
                binding.field(
                    StreamInventory::new(&m.layout, [], [(trace, 1)])
                        .unwrap()
                        .digest()
                        .as_bytes(),
                );
            }
        }
        for weight in weights {
            binding.field(&weight.to_le_bytes());
        }
    }
    let separator_card = EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:separator:l0:plant-dispatch@0.1.0").unwrap(),
            digest: Digest32::of("forl.plant-dispatch.routing", &binding.into_bytes()),
        },
        m.reference,
        0,
    )
    .unwrap();
    let phase_h = move |inventory: &StreamInventory, phase: CaloricPhase| {
        m.caloric
            .evaluate(
                &m.layout,
                inventory,
                &m.weights,
                TEMPERATURE_K,
                PRESSURE_PA,
                phase,
            )
            .map(|result| result.enthalpy)
            .map_err(ExampleError::Caloric)
    };
    let separator = FnKernel::new(
        KernelSpec {
            card: separator_card,
            rung: Rung::L0,
            inlet_count: 1,
            outlet_count: 7,
            holdup_count: 0,
            sink_count: 0,
        },
        move |layout: &ComponentLayout, inputs: &[ProcessStream], opening: &[ProcessHoldup]| {
            if inputs.len() != 1 || !opening.is_empty() {
                return Err(ExampleError::InvalidOperation);
            }
            let cuts = cut.run(layout, &inputs[0].inventory).map_err(cut_error)?;
            let mut output = KernelOutput::transfer(Vec::with_capacity(7));
            output.apportionment_receipts = cuts.receipts;
            let mut outlet_j = 0i128;
            for (index, inventory) in cuts.streams.into_iter().enumerate() {
                let phase = if index == Draw::OffGas as usize {
                    CaloricPhase::Vapor
                } else {
                    CaloricPhase::Liquid
                };
                let enthalpy = phase_h(&inventory, phase)?;
                outlet_j += i128::from(
                    enthalpy
                        .flow_enthalpy_on(m.reference)
                        .map_err(ExampleError::Reference)?,
                );
                output.outlets.push(ProcessStream {
                    inventory,
                    enthalpy,
                });
            }
            let inlet_j = i128::from(
                inputs[0]
                    .flow_enthalpy_on(m.reference)
                    .map_err(ExampleError::Reference)?,
            );
            output.heat_into_unit_j =
                i64::try_from(outlet_j - inlet_j).map_err(|_| ExampleError::Overflow)?;
            Ok(output)
        },
    )
    .map_err(|e| failure("CUT", ExampleError::Network(e)))?;
    let mut buffer_binding = Encoder::new();
    buffer_binding.field(m.layout.digest().as_bytes());
    buffer_binding.field(m.weights.digest().as_bytes());
    buffer_binding.field(&m.caloric.identity_bytes());
    buffer_binding.field(&TEMPERATURE_K.to_bits().to_le_bytes());
    buffer_binding.field(&PRESSURE_PA.to_bits().to_le_bytes());
    buffer_binding.field(&GAS_CONSTANT_J_PER_MOL_K.to_bits().to_le_bytes());
    buffer_binding.field(if control.gas_batch_cycle.is_some() {
        b"clocked-two-chamber-constant-TP-piston-accumulator;PV-ties-even-J"
    } else {
        b"one-interval-constant-TP-piston-accumulator;PV-ties-even-J"
    });
    let buffer_card = EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:header:l0:plant-dispatch-buffer@0.1.0").unwrap(),
            digest: Digest32::of("forl.plant-dispatch.gas-buffer", &buffer_binding.into_bytes()),
        },
        m.reference,
        0,
    ).unwrap();
    let buffer = FnKernel::new(
        KernelSpec {
            card: buffer_card.clone(),
            rung: Rung::L0,
            inlet_count: 1,
            outlet_count: 1,
            holdup_count: 1,
            sink_count: 0,
        },
        move |_: &ComponentLayout, inputs: &[ProcessStream], opening: &[ProcessHoldup]| {
            if inputs.len() != 1 || opening.len() != 1 {
                return Err(ExampleError::InvalidOperation);
            }
            let previous_h = phase_h(&opening[0].inventory, CaloricPhase::Vapor)?;
            let previous_pv = pv_j(&opening[0].inventory)?;
            let previous_u = StoredInternalEnergy::from_total_enthalpy(previous_h, previous_pv)
                .map_err(|e| ExampleError::Network(NetworkKernelError::Enthalpy(e)))?;
            if opening[0].energy != previous_u {
                return Err(ExampleError::BufferStateMismatch);
            }
            let closing_h = phase_h(&inputs[0].inventory, CaloricPhase::Vapor)?;
            let closing_pv = pv_j(&inputs[0].inventory)?;
            let closing_u = StoredInternalEnergy::from_total_enthalpy(closing_h, closing_pv)
                .map_err(|e| ExampleError::Network(NetworkKernelError::Enthalpy(e)))?;
            let work = i128::from(closing_pv) - i128::from(previous_pv);
            let du = i128::from(
                closing_u
                    .stored_energy_on(m.reference)
                    .map_err(ExampleError::Reference)?,
            ) - i128::from(
                previous_u
                    .stored_energy_on(m.reference)
                    .map_err(ExampleError::Reference)?,
            );
            let heat =
                du + i128::from(
                    previous_h
                        .flow_enthalpy_on(m.reference)
                        .map_err(ExampleError::Reference)?,
                ) - i128::from(
                    inputs[0]
                        .flow_enthalpy_on(m.reference)
                        .map_err(ExampleError::Reference)?,
                ) + work;
            let mut output = KernelOutput::transfer(vec![ProcessStream {
                inventory: opening[0].inventory.clone(),
                enthalpy: previous_h,
            }]);
            output.closing_holdup.push(ProcessHoldup {
                inventory: inputs[0].inventory.clone(),
                energy: closing_u,
            });
            output.shaft_work_by_unit_j =
                i64::try_from(work).map_err(|_| ExampleError::Overflow)?;
            output.heat_into_unit_j = i64::try_from(heat).map_err(|_| ExampleError::Overflow)?;
            Ok(output)
        },
    )
    .map_err(|e| failure("BUFFER", ExampleError::Network(e)))?;
    let gas_thermal = move |stock: &StreamInventory| -> Result<_, ExampleError> {
        Ok((phase_h(stock, CaloricPhase::Vapor)?, pv_j(stock)?))
    };
    let batch_buffer = control.gas_batch_cycle.map(|cycle| {
        BatchAccumulator::new(buffer_card, cycle, gas_thermal)
            .map(|kernel| MapError::new(kernel, batch_error))
            .map_err(|error| failure("BUFFER", ExampleError::Network(error)))
    }).transpose()?;
    let buffer_kernel: Box<dyn UnitKernel<Error = ExampleError> + '_> = match batch_buffer {
        Some(clocked) => Box::new(clocked),
        None => Box::new(buffer),
    };
    let mut kernels: BTreeMap<UnitId, Box<dyn UnitKernel<Error = ExampleError> + '_>> = BTreeMap::from([
        (id("HCU"), Box::new(reactor) as Box<dyn UnitKernel<Error = ExampleError> + '_>),
        (id("CUT"), Box::new(separator) as Box<dyn UnitKernel<Error = ExampleError> + '_>),
        (id("BUFFER"), buffer_kernel),
    ]);
    for (n, unit) in tail.units().enumerate() {
        let kernel: Box<dyn UnitKernel<Error = ExampleError> + '_> = if n < tail.splitters {
            Box::new(splitter(m)?)
        } else {
            let drum = drum(m, tail.drum_k(m, n - tail.splitters)).map_err(|e| failure("DRUM", ExampleError::Drum(e)))?;
            Box::new(MapError::new(drum, ExampleError::Drum))
        };
        kernels.insert(unit, kernel);
    }
    let mut links = vec![
        Link { outlet: port("HCU", 0), inlet: port("CUT", 0), tear: false },
        Link { outlet: port("CUT", Draw::OffGas as usize), inlet: port("BUFFER", 0), tear: false },
    ];
    links.extend(tail.links());
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: m.reference,
        closure_card: m
            .card("card:site:l0:plant-dispatch@0.1.0")
            .unit_card()
            .clone(),
        units: kernels
            .iter()
            .map(|(id, kernel)| UnitNode {
                id: id.clone(),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            })
            .collect(),
        links,
        feeds: vec![port("HCU", 0), port("HCU", 1)],
        products: tail.products().into_iter().map(|(product, _)| product).collect(),
    })
    .unwrap();
    let passport = PassportId::parse("PP-SITE-000001-HCU-1-heat").unwrap();
    let units = kernels.keys().cloned().collect();
    let graph = match control.heating_capacity_rate {
        Some(rate) => graph.with_rate_envelopes(RateEnvelopes {
            utility_capacities: vec![UtilityCapacityRate {
                passport,
                kind: UtilityKind::Heating,
                units,
                maximum_energy: rate,
            }],
            ..RateEnvelopes::default()
        }).unwrap(),
        None => graph.with_utility_capacities(vec![UtilityCapacity {
            passport,
            kind: UtilityKind::Heating,
            units,
            maximum_j: control.heating_capacity_j,
        }]).unwrap(),
    };
    Ok(Built { graph, kernels })
}

pub fn settle_edited(
    state: &mut OperationalState<'_>,
    m: &Materials,
    start: SimTimeNs,
    end: SimTimeNs,
    fraction: DrawFraction,
    control: Controls,
    edit: impl FnOnce(&mut IntervalOperation),
) -> Result<SettlementResult, SettlementError<ExampleError>> {
    settle_on(state, &StandingPlant::new(m, control), start, end, fraction, edit)
}

/// The heat that a charge brings at 300 K: hydrogen as a gas, oil as a liquid.
pub fn charge_heat(m: &Materials, feed: &Port, inventory: &StreamInventory) -> Result<TotalEnthalpy, ExampleError> {
    let phase = if feed.index == 1 { CaloricPhase::Vapor } else { CaloricPhase::Liquid };
    let state = m.caloric.evaluate(&m.layout, inventory, &m.weights, 300.0, PRESSURE_PA, phase);
    state.map(|result| result.enthalpy).map_err(ExampleError::Caloric)
}

pub fn settle_on(
    state: &mut OperationalState<'_>,
    plant: &StandingPlant<'_>,
    start: SimTimeNs,
    end: SimTimeNs,
    fraction: DrawFraction,
    edit: impl FnOnce(&mut IntervalOperation),
) -> Result<SettlementResult, SettlementError<ExampleError>> {
    let (m, control) = (plant.materials(), plant.controls());
    plant.with(|graph, kernels| {
        let mut operation = IntervalOperation {
            start,
            end,
            enthalpy_model: plant.charge_model(),
            charges: vec![
                TankCharge {
                    feed: port("HCU", 0),
                    tank: tank(1),
                    fraction,
                    required_spec: Some(feed_spec()),
                },
                TankCharge {
                    feed: port("HCU", 1),
                    tank: tank(2),
                    fraction,
                    required_spec: None,
                },
            ],
            external_feeds: BTreeMap::new(),
            product_routes: plant.tail.products().into_iter().map(|(product, destination)| ProductRoute { product, destination }).collect(),
        };
        if control.reverse_records {
            operation.charges.reverse();
            operation.product_routes.reverse();
        }
        edit(&mut operation);
        state.settle(
            SettlementContext {
                graph,
                layout: &m.layout,
                weights: &m.weights,
                max_passes: 1,
                meter: &mut Meter(control.budget),
                energy_budget: PlantEnergyBudget {
                    max_abs_residual_j: 0,
                    max_cumulative_abs_residual_j: 0,
                },
            },
            operation,
            kernels,
            |charge, inventory| charge_heat(m, &charge.feed, inventory),
        )
    })
}

/// Build both complete operating points, then explicitly change the running
/// checkpoint at its settled boundary. A fresh decision preserves the existing
/// physical stocks, process holdup and cumulative budget; it does not reopen them.
pub fn transition(
    state: &mut OperationalState<'_>,
    m: &Materials,
    current: Controls,
    replacement: Controls,
    decision: Digest32,
) -> Result<OperatingTransitionReceipt, ExampleTransitionError> {
    transition_edited(state, m, current, replacement, decision, |_| {})
}

pub fn transition_edited(
    state: &mut OperationalState<'_>,
    m: &Materials,
    current: Controls,
    replacement: Controls,
    decision: Digest32,
    edit: impl FnOnce(&mut OperatingTransition),
) -> Result<OperatingTransitionReceipt, ExampleTransitionError> {
    let mut operation = OperatingTransition {
        at: state.now(),
        expected_head: state.head(),
        expected_kernels: state.process_sequence().kernel_digest(),
        decision,
    };
    edit(&mut operation);
    with_plant(m, current, |current_graph, _| {
        with_plant(m, replacement, |replacement_graph, _| {
            Ok(state.transition_kernels(current_graph, replacement_graph, operation))
        })
    })
    .map_err(ExampleTransitionError::Setup)?
    .map_err(ExampleTransitionError::Transition)
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 3 {
        return Err("expected [product_capacity_g] [residue_capacity_g] [hydrogen_umol]".into());
    }
    let mut limits = StorageLimits::default();
    if let Some(value) = args.first() {
        limits.product_capacity_fg =
            value.parse::<u64>().map_err(|e| e.to_string())? as u128 * FG_PER_GRAM;
    }
    if let Some(value) = args.get(1) {
        limits.residue_capacity_fg =
            value.parse::<u64>().map_err(|e| e.to_string())? as u128 * FG_PER_GRAM;
    }
    if let Some(value) = args.get(2) {
        limits.hydrogen_umol = value.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if !(0..=100_000_000).contains(&limits.hydrogen_umol) {
        return Err("hydrogen_umol must be in [0,100000000]".into());
    }
    let m = Materials::new();
    let mut state = load(&m, limits);
    println!(
        "lane=synthetic gate_eligible=false scope=material-settlement process_energy=audited tank_thermal_state=unmodelled"
    );
    println!(
        "interval,mode,start_ns,end_ns,product_stock_fg,residue_stock_fg,export_mass_fg,process_energy_residual_j"
    );
    let mut control = Controls::default();
    for (index, retained) in [3, 2, 1].into_iter().enumerate() {
        let start = SimTimeNs(index as i64 * HOUR_NS);
        let end = SimTimeNs(start.0 + HOUR_NS);
        if index == 2 {
            let replacement = Controls {
                mode: "distillate",
                ..control
            };
            let changed = transition(
                &mut state,
                &m,
                control,
                replacement,
                Digest32::of("forl.plant-dispatch.decision", b"third-interval-distillate"),
            )
            .map_err(|error| format!("operating transition refused: {error:?}"))?;
            eprintln!(
                "operating_change_at_ns={} mode={} decision={} receipt={}",
                changed.at().0,
                replacement.mode,
                changed.decision(),
                changed.digest()
            );
            control = replacement;
        }
        let result = settle(
            &mut state,
            &m,
            start,
            end,
            DrawFraction::new(1, retained).unwrap(),
            control,
        )
        .map_err(|error| {
            format!(
                "refusal {:?}: {error:?}",
                error.refusal_code_with(ExampleError::refusal_code)
            )
        })?;
        let exports: i128 = result
            .exports
            .values()
            .map(|s| {
                m.weights
                    .mass_fg(&s.inventory.elements(&m.layout).unwrap())
                    .unwrap()
            })
            .sum();
        println!(
            "{},{},{},{},{},{},{},{}",
            index + 1,
            control.mode,
            start.0,
            end.0,
            state.farm().tank(&tank(3)).unwrap().mass_fg(),
            state.farm().tank(&tank(4)).unwrap().mass_fg(),
            exports,
            result.flowsheet.receipt.energy.residual_j
        );
    }
    eprintln!(
        "settled_intervals={} state={:?} chain={:?}",
        state.settled_intervals(),
        state.digest(),
        state.head()
    );
    Ok(())
}
