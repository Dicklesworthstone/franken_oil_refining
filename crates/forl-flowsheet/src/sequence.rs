//! Atomic advancement of a pinned physical flowsheet over explicit intervals.
//!
//! Amounts and duties are already integrated over each interval. This executor
//! samples no clock and infers no rates, events, or continuous dynamics. Declared
//! graph capacity rates are integrated over the explicit interval. Only an
//! audited converged interval can advance its checkpoint or cumulative totals.
//! Compatible operating kernels and physical envelopes may change through
//! separate history-bound transitions at the current accepted boundary;
//! ordinary advancement remains strict.

mod envelope_transition;
mod transition;
pub use envelope_transition::{
    EnvelopeSnapshot, EnvelopeTransition, EnvelopeTransitionError, EnvelopeTransitionReceipt,
};
pub use transition::{
    KernelChange, KernelTransition, KernelTransitionError, KernelTransitionReceipt,
};

use crate::network::{
    AtomicWeights, ComponentLayout, Digest32, DigestEncoder, ElementInventory,
    EnergyReferenceMismatch, EnthalpyReferenceId, Fields, FlowEnthalpyPort, InventoryError,
    MaterialAmount, ProcessStream, SimTimeNs, StoredEnergyPort, StreamInventory, UnitId,
    UnitKernel,
};
use crate::{FlowsheetGraph, FlowsheetResult, FlowsheetState, Port, RunError, StepContext};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SequenceContextKind {
    Graph,
    Kernels,
    Layout,
    AtomicWeights,
}

#[derive(Debug, Eq, PartialEq)]
pub enum SequenceError {
    NegativeCumulativeBudget,
    InvalidInterval {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    DiscontinuousInterval {
        expected: SimTimeNs,
        start: SimTimeNs,
    },
    ContextMismatch(SequenceContextKind),
    UnknownHoldupUnit(UnitId),
    HoldupCount {
        unit: UnitId,
        expected: usize,
        actual: usize,
    },
    MissingTear(Port),
    UnexpectedTear(Port),
    Inventory(InventoryError),
    Reference(EnergyReferenceMismatch),
    EmptyMaterialEnergy,
    ArithmeticOverflow,
    MaterialResidual {
        atomic_number: u8,
        nmol: i128,
    },
    AshResidual {
        micrograms: i128,
    },
    EnergyResidualMismatch {
        actual_j: i128,
        reported_j: i128,
    },
    CumulativeEnergy {
        used_j: i128,
        maximum_j: i128,
    },
}

impl SequenceError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::ContextMismatch(SequenceContextKind::Kernels) => Some(106),
            Self::Reference(_) => Some(924),
            Self::ArithmeticOverflow
            | Self::MaterialResidual { .. }
            | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::AshResidual { .. } => Some(101),
            Self::EmptyMaterialEnergy
            | Self::EnergyResidualMismatch { .. }
            | Self::CumulativeEnergy { .. } => Some(103),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub enum AdvanceError<E> {
    Sequence(SequenceError),
    Run(RunError<E>),
}

impl<E> From<SequenceError> for AdvanceError<E> {
    fn from(error: SequenceError) -> Self {
        Self::Sequence(error)
    }
}

impl<E> AdvanceError<E> {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Sequence(error) => error.refusal_code(),
            Self::Run(error) => error.refusal_code(),
        }
    }

    pub fn refusal_code_with(&self, kernel_code: impl FnOnce(&E) -> Option<u16>) -> Option<u16> {
        match self {
            Self::Sequence(error) => error.refusal_code(),
            Self::Run(error) => error.refusal_code_with(kernel_code),
        }
    }
}

/// Gross external amounts since the initial boundary. Intermediate holdups
/// telescope; numerical tear guesses never enter these physical totals.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SequenceMaterial {
    pub inflows: ElementInventory,
    pub outflows: ElementInventory,
    pub sinks: ElementInventory,
    pub opening_holdup: ElementInventory,
    pub closing_holdup: ElementInventory,
    pub feed_mass_fg: i128,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SequenceEnergy {
    pub boundary_inlet_j: i128,
    pub boundary_outlet_j: i128,
    pub boundary_sink_j: i128,
    pub opening_holdup_j: i128,
    pub closing_holdup_j: i128,
    pub heat_into_plant_j: i128,
    pub shaft_work_by_plant_j: i128,
    pub residual_j: i128,
    /// Sum of each accepted physical interval's absolute unit residuals.
    /// Opposite signs across units or intervals cannot cancel this budget.
    pub cumulative_abs_residual_j: i128,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SequenceTotals {
    pub material: SequenceMaterial,
    pub energy: SequenceEnergy,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Pins {
    graph: Digest32,
    kernels: Digest32,
    layout: Digest32,
    weights: Digest32,
    reference: EnthalpyReferenceId,
}

/// A pure, cloneable checkpoint for replay or a separately tracked branch.
/// Private state prevents callers from installing an unaudited next interval.
/// Cloning is not a durable store transaction or global deduplication service.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlowsheetSequence {
    start: SimTimeNs,
    end: SimTimeNs,
    steps: u64,
    /// How long the last interval was, ns. Its recycles are amounts over that time.
    last_ns: Option<i128>,
    state: FlowsheetState,
    pins: Pins,
    maximum_cumulative_abs_residual_j: i128,
    totals: SequenceTotals,
    digest: Digest32,
}

#[derive(Debug)]
pub struct SequenceStep {
    pub start: SimTimeNs,
    pub end: SimTimeNs,
    pub result: FlowsheetResult,
    pub cumulative: SequenceTotals,
    pub history_digest: Digest32,
}

fn add(target: &mut i128, value: i128) -> Result<(), SequenceError> {
    *target = target
        .checked_add(value)
        .ok_or(SequenceError::ArithmeticOverflow)?;
    Ok(())
}

fn accumulate(target: &mut ElementInventory, raw: &ElementInventory) -> Result<(), SequenceError> {
    for (total, value) in target.atoms_nmol.iter_mut().zip(raw.atoms_nmol) {
        add(total, value)?;
    }
    add(&mut target.ash_ug, raw.ash_ug)
}

fn sum_material<'a>(
    layout: &ComponentLayout,
    inventories: impl IntoIterator<Item = &'a StreamInventory>,
) -> Result<ElementInventory, SequenceError> {
    let mut sum = ElementInventory::default();
    for inventory in inventories {
        accumulate(
            &mut sum,
            &inventory
                .elements(layout)
                .map_err(SequenceError::Inventory)?,
        )?;
    }
    Ok(sum)
}

fn empty(raw: &ElementInventory) -> bool {
    raw.ash_ug == 0 && raw.atoms_nmol.iter().all(|amount| *amount == 0)
}

fn encode_material(bytes: &mut impl Fields, material: &ElementInventory) {
    for value in material.atoms_nmol {
        bytes.field(&value.to_le_bytes());
    }
    bytes.field(&material.ash_ug.to_le_bytes());
}

fn encode_totals(bytes: &mut impl Fields, totals: &SequenceTotals) {
    let material = &totals.material;
    for group in [
        &material.inflows,
        &material.outflows,
        &material.sinks,
        &material.opening_holdup,
        &material.closing_holdup,
    ] {
        encode_material(bytes, group);
    }
    bytes.field(&material.feed_mass_fg.to_le_bytes());
    let energy = &totals.energy;
    for value in [
        energy.boundary_inlet_j,
        energy.boundary_outlet_j,
        energy.boundary_sink_j,
        energy.opening_holdup_j,
        energy.closing_holdup_j,
        energy.heat_into_plant_j,
        energy.shaft_work_by_plant_j,
        energy.residual_j,
        energy.cumulative_abs_residual_j,
    ] {
        bytes.field(&value.to_le_bytes());
    }
}

fn state_digest(
    state: &FlowsheetState,
    reference: EnthalpyReferenceId,
) -> Result<Digest32, SequenceError> {
    let mut bytes = DigestEncoder::new("forl.flowsheet.sequence-state.provisional.v1");
    bytes.field(&(state.holdups.len() as u64).to_le_bytes());
    for (unit, holdups) in &state.holdups {
        bytes.field(unit.as_str().as_bytes());
        bytes.field(&(holdups.len() as u64).to_le_bytes());
        for holdup in holdups {
            bytes.field(holdup.inventory.digest().as_bytes());
            bytes.field(
                &holdup
                    .stored_energy_on(reference)
                    .map_err(SequenceError::Reference)?
                    .to_le_bytes(),
            );
        }
    }
    bytes.field(&(state.tears.len() as u64).to_le_bytes());
    for (port, stream) in &state.tears {
        port.encode_into(&mut bytes);
        bytes.field(stream.inventory.digest().as_bytes());
        bytes.field(
            &stream
                .flow_enthalpy_on(reference)
                .map_err(SequenceError::Reference)?
                .to_le_bytes(),
        );
    }
    Ok(bytes.digest())
}

/// What flows in `now` ns at the rate at which `stream` came in `before` ns. None if it cannot be written down.
fn at_its_rate(
    layout: &ComponentLayout,
    reference: EnthalpyReferenceId,
    stream: &ProcessStream,
    [now, before]: [i128; 2],
) -> Option<ProcessStream> {
    let share = |amount: i64| {
        i128::from(amount)
            .checked_mul(now)
            .and_then(|amount| i64::try_from(amount / before).ok())
    };
    let mut rows = Vec::with_capacity(stream.inventory.rows().len());
    for (&component, &amount) in stream.inventory.rows() {
        let amount = match amount {
            MaterialAmount::Species { umol, .. } => MaterialAmount::Species {
                umol: share(umol)?,
                carry_nmol: 0,
            },
            MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                let mut bulk = bulk_umol;
                for amount in &mut bulk {
                    *amount = share(*amount)?;
                }
                MaterialAmount::Attributed {
                    bulk_umol: bulk,
                    ash_ug: share(ash_ug)?,
                }
            }
        };
        rows.push((component, amount));
    }
    let mut traces = Vec::with_capacity(stream.inventory.traces().len());
    for (&account, &amount) in stream.inventory.traces() {
        traces.push((account, share(amount)?));
    }
    let inventory = StreamInventory::new(layout, rows, traces).ok()?;
    let here = stream.flow_enthalpy_on(reference).ok()?;
    let joules = if empty(&inventory.elements(layout).ok()?) {
        0
    } else {
        share(here)?
    };
    Some(ProcessStream {
        inventory,
        enthalpy: stream.enthalpy.add_heat(joules.checked_sub(here)?).ok()?,
    })
}

impl FlowsheetSequence {
    /// Pin an initial physical checkpoint and a lifetime numerical error budget.
    /// The checkpoint is validated without evaluating a kernel or charging work.
    pub fn new(
        graph: &FlowsheetGraph,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        start: SimTimeNs,
        initial: FlowsheetState,
        max_cumulative_abs_residual_j: i128,
    ) -> Result<Self, SequenceError> {
        if max_cumulative_abs_residual_j < 0 {
            return Err(SequenceError::NegativeCumulativeBudget);
        }
        for unit in initial.holdups.keys() {
            if !graph.units.contains_key(unit) {
                return Err(SequenceError::UnknownHoldupUnit(unit.clone()));
            }
        }
        let mut opening = ElementInventory::default();
        let mut stored_j = 0i128;
        for (unit, node) in &graph.units {
            let holdups = initial.holdups.get(unit).map(Vec::as_slice).unwrap_or(&[]);
            if holdups.len() != node.spec.holdup_count {
                return Err(SequenceError::HoldupCount {
                    unit: unit.clone(),
                    expected: node.spec.holdup_count,
                    actual: holdups.len(),
                });
            }
            for holdup in holdups {
                let raw = holdup
                    .inventory
                    .elements(layout)
                    .map_err(SequenceError::Inventory)?;
                weights.mass_fg(&raw).map_err(SequenceError::Inventory)?;
                let joules = holdup
                    .stored_energy_on(graph.reference)
                    .map_err(SequenceError::Reference)?;
                if empty(&raw) && joules != 0 {
                    return Err(SequenceError::EmptyMaterialEnergy);
                }
                accumulate(&mut opening, &raw)?;
                add(&mut stored_j, i128::from(joules))?;
            }
        }
        for port in initial.tears.keys() {
            if !graph.tears.contains(port) {
                return Err(SequenceError::UnexpectedTear(port.clone()));
            }
        }
        for port in &graph.tears {
            let stream = initial
                .tears
                .get(port)
                .ok_or_else(|| SequenceError::MissingTear(port.clone()))?;
            let raw = stream
                .inventory
                .elements(layout)
                .map_err(SequenceError::Inventory)?;
            weights.mass_fg(&raw).map_err(SequenceError::Inventory)?;
            let joules = stream
                .flow_enthalpy_on(graph.reference)
                .map_err(SequenceError::Reference)?;
            if empty(&raw) && joules != 0 {
                return Err(SequenceError::EmptyMaterialEnergy);
            }
        }
        let totals = SequenceTotals {
            material: SequenceMaterial {
                opening_holdup: opening.clone(),
                closing_holdup: opening,
                ..SequenceMaterial::default()
            },
            energy: SequenceEnergy {
                opening_holdup_j: stored_j,
                closing_holdup_j: stored_j,
                ..SequenceEnergy::default()
            },
        };
        let pins = Pins {
            graph: graph.digest(),
            kernels: graph.kernel_digest(),
            layout: layout.digest(),
            weights: weights.digest(),
            reference: graph.reference,
        };
        let mut bytes = DigestEncoder::new("forl.flowsheet.sequence-open.provisional.v1");
        for digest in [
            pins.graph,
            pins.kernels,
            pins.layout,
            pins.weights,
            pins.reference.0,
        ] {
            bytes.field(digest.as_bytes());
        }
        bytes.field(&start.0.to_le_bytes());
        bytes.field(&max_cumulative_abs_residual_j.to_le_bytes());
        bytes.field(state_digest(&initial, pins.reference)?.as_bytes());
        encode_totals(&mut bytes, &totals);
        Ok(Self {
            start,
            end: start,
            steps: 0,
            last_ns: None,
            state: initial,
            pins,
            maximum_cumulative_abs_residual_j: max_cumulative_abs_residual_j,
            totals,
            digest: bytes.digest(),
        })
    }

    /// Pinned energy basis for every accepted physical interval.
    pub fn reference(&self) -> EnthalpyReferenceId {
        self.pins.reference
    }
    /// Admitted graph and kernel identities for surrounding physical transactions.
    pub fn graph_digest(&self) -> Digest32 {
        self.pins.graph
    }
    pub fn kernel_digest(&self) -> Digest32 {
        self.pins.kernels
    }
    /// Material context shared with storage around this process boundary.
    pub fn layout_digest(&self) -> Digest32 {
        self.pins.layout
    }
    pub fn weights_digest(&self) -> Digest32 {
        self.pins.weights
    }

    pub fn start(&self) -> SimTimeNs {
        self.start
    }
    pub fn end(&self) -> SimTimeNs {
        self.end
    }
    pub fn steps(&self) -> u64 {
        self.steps
    }
    pub fn state(&self) -> &FlowsheetState {
        &self.state
    }
    pub fn totals(&self) -> &SequenceTotals {
        &self.totals
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn maximum_cumulative_abs_residual_j(&self) -> i128 {
        self.maximum_cumulative_abs_residual_j
    }

    /// Advance exactly [context.step, end), using the accepted prior checkpoint.
    /// A refusal preserves state, time, totals and receipt. Consumed work remains
    /// charged to the caller's meter, including failed/trial evaluations.
    ///
    /// Recycle guesses that a unit refuses, or that go round in a circle, are stepped back from
    /// (`FlowsheetGraph::run_interval_stepping_back`). Every such step uses up a pass, so `max_passes` bounds them as well.
    ///
    /// The first guess of a recycle is what came back in the last interval. If this one is longer or shorter, it is what
    /// would have come back at the same rate.
    pub fn advance<E>(
        &mut self,
        graph: &FlowsheetGraph,
        end: SimTimeNs,
        context: StepContext<'_>,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
    ) -> Result<SequenceStep, AdvanceError<E>> {
        let start = context.step;
        if start >= end {
            return Err(SequenceError::InvalidInterval { start, end }.into());
        }
        if start != self.end {
            return Err(SequenceError::DiscontinuousInterval {
                expected: self.end,
                start,
            }
            .into());
        }
        for (kind, expected, actual) in [
            (SequenceContextKind::Graph, self.pins.graph, graph.digest()),
            (
                SequenceContextKind::Kernels,
                self.pins.kernels,
                graph.kernel_digest(),
            ),
            (
                SequenceContextKind::Layout,
                self.pins.layout,
                context.layout.digest(),
            ),
            (
                SequenceContextKind::AtomicWeights,
                self.pins.weights,
                context.weights.digest(),
            ),
        ] {
            if expected != actual {
                return Err(SequenceError::ContextMismatch(kind).into());
            }
        }
        let layout = context.layout;
        let feeds = context.feeds;
        let retreats = context.max_passes;
        let now_ns = i128::from(end.0) - i128::from(start.0);
        let mut guessed = None;
        if let Some(before_ns) = self.last_ns.filter(|&before_ns| before_ns != now_ns) {
            let lengths = [now_ns, before_ns];
            let tears = self.state.tears.iter().map(|(port, stream)| {
                let guess = at_its_rate(layout, self.pins.reference, stream, lengths)?;
                Some((port.clone(), guess))
            });
            guessed = tears.collect::<Option<_>>().map(|tears| FlowsheetState {
                holdups: self.state.holdups.clone(),
                tears,
            });
        }
        let opening = guessed.as_ref().unwrap_or(&self.state);
        let result = graph
            .run_interval_stepping_back(end, context, opening, kernels, retreats)
            .map_err(AdvanceError::Run)?;
        let mut totals = self.totals.clone();
        accumulate(
            &mut totals.material.inflows,
            &sum_material(layout, feeds.values().map(|stream| &stream.inventory))?,
        )?;
        accumulate(
            &mut totals.material.outflows,
            &sum_material(
                layout,
                result.products.values().map(|stream| &stream.inventory),
            )?,
        )?;
        accumulate(
            &mut totals.material.sinks,
            &sum_material(
                layout,
                result
                    .units
                    .values()
                    .flat_map(|output| &output.sinks)
                    .map(|stream| &stream.inventory),
            )?,
        )?;
        totals.material.closing_holdup = sum_material(
            layout,
            result
                .state
                .holdups
                .values()
                .flatten()
                .map(|holdup| &holdup.inventory),
        )?;
        add(
            &mut totals.material.feed_mass_fg,
            result.receipt.material.feed_mass_fg,
        )?;
        let energy = &result.receipt.energy;
        add(&mut totals.energy.boundary_inlet_j, energy.boundary_inlet_j)?;
        add(
            &mut totals.energy.boundary_outlet_j,
            energy.boundary_outlet_j,
        )?;
        add(&mut totals.energy.boundary_sink_j, energy.boundary_sink_j)?;
        add(
            &mut totals.energy.heat_into_plant_j,
            energy.heat_into_plant_j,
        )?;
        add(
            &mut totals.energy.shaft_work_by_plant_j,
            energy.shaft_work_by_plant_j,
        )?;
        add(&mut totals.energy.residual_j, energy.residual_j)?;
        add(
            &mut totals.energy.cumulative_abs_residual_j,
            energy.cumulative_abs_residual_j,
        )?;
        totals.energy.closing_holdup_j = energy.closing_holdup_j;
        if totals.energy.cumulative_abs_residual_j > self.maximum_cumulative_abs_residual_j {
            return Err(SequenceError::CumulativeEnergy {
                used_j: totals.energy.cumulative_abs_residual_j,
                maximum_j: self.maximum_cumulative_abs_residual_j,
            }
            .into());
        }
        check_totals(&totals)?;
        let steps = self
            .steps
            .checked_add(1)
            .ok_or(SequenceError::ArithmeticOverflow)?;
        let mut bytes = DigestEncoder::new("forl.flowsheet.sequence-interval.provisional.v1");
        bytes.field(self.digest.as_bytes());
        bytes.field(&start.0.to_le_bytes());
        bytes.field(&end.0.to_le_bytes());
        bytes.field(&steps.to_le_bytes());
        bytes.field(result.receipt.digest().as_bytes());
        bytes.field(state_digest(&self.state, self.pins.reference)?.as_bytes());
        bytes.field(state_digest(&result.state, self.pins.reference)?.as_bytes());
        encode_totals(&mut bytes, &totals);
        let history_digest = bytes.digest();
        // No fallible operation follows publication of the complete checkpoint.
        self.state = result.state.clone();
        self.end = end;
        self.steps = steps;
        self.last_ns = Some(now_ns);
        self.totals = totals.clone();
        self.digest = history_digest;
        Ok(SequenceStep {
            start,
            end,
            result,
            cumulative: totals,
            history_digest,
        })
    }
}

fn balance(
    inflow: i128,
    opening: i128,
    outflow: i128,
    sink: i128,
    closing: i128,
) -> Result<i128, SequenceError> {
    inflow
        .checked_add(opening)
        .and_then(|n| n.checked_sub(outflow))
        .and_then(|n| n.checked_sub(sink))
        .and_then(|n| n.checked_sub(closing))
        .ok_or(SequenceError::ArithmeticOverflow)
}

fn check_totals(totals: &SequenceTotals) -> Result<(), SequenceError> {
    let m = &totals.material;
    for z in 0..119 {
        let nmol = balance(
            m.inflows.atoms_nmol[z],
            m.opening_holdup.atoms_nmol[z],
            m.outflows.atoms_nmol[z],
            m.sinks.atoms_nmol[z],
            m.closing_holdup.atoms_nmol[z],
        )?;
        if nmol != 0 {
            return Err(SequenceError::MaterialResidual {
                atomic_number: z as u8,
                nmol,
            });
        }
    }
    let micrograms = balance(
        m.inflows.ash_ug,
        m.opening_holdup.ash_ug,
        m.outflows.ash_ug,
        m.sinks.ash_ug,
        m.closing_holdup.ash_ug,
    )?;
    if micrograms != 0 {
        return Err(SequenceError::AshResidual { micrograms });
    }
    let e = &totals.energy;
    let actual_j = balance(
        e.boundary_inlet_j,
        e.opening_holdup_j,
        e.boundary_outlet_j,
        e.boundary_sink_j,
        e.closing_holdup_j,
    )?
    .checked_add(e.heat_into_plant_j)
    .and_then(|n| n.checked_sub(e.shaft_work_by_plant_j))
    .ok_or(SequenceError::ArithmeticOverflow)?;
    if actual_j != e.residual_j {
        return Err(SequenceError::EnergyResidualMismatch {
            actual_j,
            reported_j: e.residual_j,
        });
    }
    Ok(())
}
