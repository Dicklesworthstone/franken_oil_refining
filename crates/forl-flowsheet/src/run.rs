use crate::limits::{PlantLimit, kilograms};
use crate::network::limits::{LimitUse, Origin};
use crate::network::{
    AtomicWeights, ComponentIx, ComponentLayout, Digest32, DigestEncoder, EnergyReferenceMismatch,
    EnthalpyReferenceId, FlowEnthalpyPort, HostScope, InventoryError, KernelEvaluation,
    KernelOutput, MaterialAmount, PassportId, ProcessHoldup, ProcessStream, RecipientWeight,
    SimTimeNs, Stop, StoredEnergyPort, StreamInventory, TotalEnthalpy, UnitId, UnitKernel,
    UnitUtilityDemand, UtilityBalanceError, WorkMeter, WorkUnits,
};
use crate::{
    CapacityRateError, EvaluatedRateEnvelopes, FlowsheetGraph, PhysicalInterval, Port, Source,
    UtilityKind, UtilityUsage, audit,
};
use forl_balance::{
    ApportionmentReceipt, IntegerApportioner,
    closure::{AuditError, MaterialClosure, StepMaterials, audit_material_step},
    integrity::IntegrityFault,
    plant_energy::{
        EnergyBoundary, EnergyLink, EnergyPort, PlantEnergyBudget, PlantEnergyError,
        PlantEnergyReceipt, PlantEnergyStep, PlantEnergyUnit, audit_plant_energy,
    },
    unit_step::{UnitStepError, UnitStepReceipt},
};
use std::collections::BTreeMap;

/// Checkpointed physical holdups and numerical recycle guesses. A failed step
/// never mutates this input. Tear guesses are not additional plant inventory.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FlowsheetState {
    pub holdups: BTreeMap<UnitId, Vec<ProcessHoldup>>,
    /// Keyed by the source outlet of every declared tear.
    pub tears: BTreeMap<Port, ProcessStream>,
}

pub struct StepContext<'a> {
    pub step: SimTimeNs,
    pub layout: &'a ComponentLayout,
    pub weights: &'a AtomicWeights,
    pub feeds: &'a BTreeMap<Port, ProcessStream>,
    pub max_passes: u32,
    /// One charge for each unit in every pass, rejected recycle passes included, whether the pass asks the unit or spares it.
    /// That a spared unit is asked once more at the end costs nothing.
    /// Kernel implementations must independently bound work inside an evaluation.
    pub meter: &'a mut dyn WorkMeter,
    pub energy_budget: PlantEnergyBudget,
}

#[derive(Debug)]
pub enum RunError<E> {
    InvalidPassBudget,
    /// A start-only run cannot evaluate a graph containing rate constraints.
    MissingInterval,
    InvalidInterval {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    CapacityRate(CapacityRateError),
    MissingKernel(UnitId),
    UnexpectedKernel(UnitId),
    /// Includes an undeclared rung, card, parameter-digest or port-schema change.
    /// Not the kernel that the graph pins, or one that answers the same inlets in two ways.
    KernelPinMismatch(UnitId),
    /// A declared physical edge must advance time; it cannot silently stall
    /// the scheduler or hide a transition in an already settled interval.
    NonFutureBoundary {
        unit: UnitId,
        after: SimTimeNs,
        boundary: SimTimeNs,
    },
    MissingFeed(Port),
    UnexpectedFeed(Port),
    MissingTear(Port),
    UnexpectedTear(Port),
    UnknownHoldupUnit(UnitId),
    PortCount {
        unit: UnitId,
        role: &'static str,
        expected: usize,
        actual: usize,
    },
    Inventory {
        unit: UnitId,
        source: InventoryError,
    },
    Reference {
        unit: UnitId,
        source: EnergyReferenceMismatch,
    },
    EmptyMaterialEnergy {
        unit: UnitId,
        role: &'static str,
        joules: i64,
    },
    Capacity {
        unit: UnitId,
        mass_fg: i128,
        maximum_fg: i128,
    },
    /// A converged trial is below its declared minimum stable feed. No state or
    /// product is published; shutdown or an unstable/off-spec model is explicit.
    UnstableFeed {
        unit: UnitId,
        passport: PassportId,
        mass_fg: i128,
        minimum_fg: i128,
    },
    /// Combined converged demand exceeds a named shared offsite service.
    UtilityCapacity {
        passport: PassportId,
        kind: UtilityKind,
        used_j: i128,
        maximum_j: i128,
    },
    /// Gross service directions must reproduce the unit's exact signed Q/W.
    UtilityBalance {
        unit: UnitId,
        source: UtilityBalanceError,
    },
    Stopped(Stop),
    Kernel {
        unit: UnitId,
        source: E,
    },
    UnitAudit {
        unit: UnitId,
        source: UnitStepError,
    },
    Nonconverged {
        passes: u32,
        unmatched: Vec<Port>,
    },
    SiteMaterial(AuditError),
    PlantEnergy(PlantEnergyError),
    ArithmeticOverflow,
}

impl<E> RunError<E> {
    /// Preserve a native kernel's refusal without requiring a new error trait.
    pub fn refusal_code_with(&self, kernel_code: impl FnOnce(&E) -> Option<u16>) -> Option<u16> {
        match self {
            Self::Kernel { source, .. } => kernel_code(source),
            _ => self.refusal_code(),
        }
    }

    /// What the network found not to add up, if that is what went wrong. What a unit refuses by itself is its answer to
    /// these inlets, and no fault: [`Self::refusal_code`] knows no code for it.
    pub fn integrity_fault(&self) -> Option<IntegrityFault>
    where
        E: std::fmt::Debug,
    {
        let unit = match self {
            Self::UnitAudit { unit, .. }
            | Self::UtilityBalance { unit, .. }
            | Self::EmptyMaterialEnergy { unit, .. }
            | Self::Inventory { unit, .. } => Some(unit),
            _ => None,
        };
        IntegrityFault::new(self.refusal_code(), unit, self)
    }

    /// Native kernel errors remain available in Kernel::source without coercion.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::KernelPinMismatch(_) => Some(106),
            Self::Reference { .. } => Some(924),
            Self::EmptyMaterialEnergy { .. } => Some(103),
            Self::Capacity { .. } => Some(111),
            Self::UtilityCapacity { .. } => Some(111),
            Self::UtilityBalance { source, .. } => source.refusal_code(),
            Self::UnstableFeed { .. } => Some(108),
            Self::Nonconverged { .. } => Some(107),
            Self::Stopped(Stop::Budget) => Some(903),
            Self::UnitAudit { source, .. } => source.refusal_code(),
            Self::SiteMaterial(source) => source.refusal_code(),
            Self::PlantEnergy(source) => source.refusal_code(),
            Self::Inventory {
                source: InventoryError::MissingWeight(_),
                ..
            } => Some(101),
            Self::ArithmeticOverflow
            | Self::CapacityRate(CapacityRateError::AmountOverflow)
            | Self::Inventory {
                source: InventoryError::Overflow,
                ..
            } => Some(102),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct FlowsheetReceipt {
    /// Conservative generation scope; no cross-ISA kernel qualification is inferred.
    pub host_scope: HostScope,
    pub graph: Digest32,
    pub kernels: Digest32,
    pub step: SimTimeNs,
    /// Present for explicit interval runs, including graphs with no rates.
    pub interval: Option<PhysicalInterval>,
    /// Evaluated allowances retain zero-demand rows and the fixed rate pins.
    pub rate_envelopes: Option<EvaluatedRateEnvelopes>,
    pub passes: u32,
    /// How often the next pass stepped back, because a unit refused the last guess or because the guesses went round in a circle.
    pub retreats: u32,
    /// The drums that took up what was left between the last guess and what came back. They sent the guess, and not what they would
    /// have sent by themselves.
    pub held: Vec<UnitId>,
    pub units: BTreeMap<UnitId, UnitStepReceipt>,
    pub material: MaterialClosure,
    pub energy: PlantEnergyReceipt,
    pub utilities: Vec<UtilityUsage>,
    /// The least and the most feed that the graph allows, and what came. The digest does not bind them twice: it has the graph's
    /// limits and every unit's material.
    pub feed_limits: Vec<PlantLimit>,
    /// Every accepted unit's actual gross demands, including services without
    /// a capacity passport. They are reconciled against its first-law terms.
    pub unit_utilities: BTreeMap<UnitId, UnitUtilityDemand>,
    digest: Digest32,
}

impl FlowsheetReceipt {
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Debug)]
pub struct FlowsheetResult {
    pub products: BTreeMap<Port, ProcessStream>,
    pub state: FlowsheetState,
    /// Includes declared sinks and reaction/apportionment evidence for replay.
    pub units: BTreeMap<UnitId, KernelOutput>,
    pub receipt: FlowsheetReceipt,
}

/// What a unit did with these inlets, checked and audited.
struct Done {
    inputs: Vec<ProcessStream>,
    output: KernelOutput,
    receipt: UnitStepReceipt,
    utilities: UnitUtilityDemand,
    /// The most feed that the unit may get, if the graph says so.
    capacity: Option<LimitUse>,
    /// A later pass brought the same inlets and did not ask again.
    kept: bool,
}

/// What the converged pass over the tear-cut graph computed.
#[derive(Default)]
struct Trial {
    inputs: BTreeMap<UnitId, Vec<ProcessStream>>,
    outputs: BTreeMap<UnitId, KernelOutput>,
    receipts: BTreeMap<UnitId, UnitStepReceipt>,
    utilities: BTreeMap<UnitId, UnitUtilityDemand>,
}

impl Trial {
    fn of(done: BTreeMap<UnitId, Done>) -> Self {
        let mut trial = Self::default();
        for (id, unit) in done {
            trial.inputs.insert(id.clone(), unit.inputs);
            trial.outputs.insert(id.clone(), unit.output);
            trial.receipts.insert(id.clone(), unit.receipt);
            trial.utilities.insert(id, unit.utilities);
        }
        trial
    }
}

fn ask<E>(
    kernel: &dyn UnitKernel<Error = E>,
    layout: &ComponentLayout,
    interval: Option<PhysicalInterval>,
    inputs: &[ProcessStream],
    opening: &[ProcessHoldup],
) -> Result<KernelEvaluation, E> {
    match interval {
        Some(span) => {
            kernel.evaluate_interval_with_utilities(span.start, span.end, layout, inputs, opening)
        }
        None => kernel.evaluate_with_utilities(layout, inputs, opening),
    }
}

/// Half of one recycle guess and half of another, to the grain. A guess is not plant inventory, so nothing has to balance.
fn between(
    layout: &ComponentLayout,
    reference: EnthalpyReferenceId,
    guesses: [&ProcessStream; 2],
) -> Option<ProcessStream> {
    let halves = [0, 1].map(|component| RecipientWeight {
        component: ComponentIx(component),
        weight: 1,
    });
    let mut materials = Vec::with_capacity(2);
    let mut enthalpies = Vec::with_capacity(2);
    for (which, guess) in guesses.into_iter().enumerate() {
        let split = guess.inventory.split(&IntegerApportioner, &halves).ok()?;
        materials.push(split.children.into_iter().nth(which)?.1);
        let joules = guess.enthalpy.flow_enthalpy_on(reference).ok()?;
        let shares = [joules / 2, joules - joules / 2];
        enthalpies.push(*guess.enthalpy.partition(&shares).ok()?.get(which)?);
    }
    Some(ProcessStream {
        inventory: StreamInventory::mix(layout, &materials).ok()?,
        enthalpy: TotalEnthalpy::sum(reference, &enthalpies).ok()?,
    })
}

/// What each recycle is taken to carry.
type Guesses = BTreeMap<Port, ProcessStream>;

/// Notices guesses that go round in a circle, with two earlier guesses instead of all of them: a new one is kept after 1, 2, 4, 8, … passes, so
/// that one of them lies on the circle sooner or later, and the circle leads back to it (Brent, BIT 20, 176, 1980).
struct Marks {
    kept: Guesses,
    /// The one kept before.
    before: Guesses,
    passed: u32,
}

impl Marks {
    fn new(guesses: &Guesses) -> Self {
        Self {
            kept: guesses.clone(),
            before: guesses.clone(),
            passed: 0,
        }
    }

    fn came_back(&self, guesses: &Guesses) -> bool {
        self.passed > 0 && *guesses == self.kept
    }

    fn pass(&mut self, guesses: &Guesses) {
        self.passed += 1;
        if self.passed.is_power_of_two() {
            self.before = std::mem::replace(&mut self.kept, guesses.clone());
        }
    }
}

fn count<E>(
    unit: &UnitId,
    role: &'static str,
    expected: usize,
    actual: usize,
) -> Result<(), RunError<E>> {
    if expected == actual {
        Ok(())
    } else {
        Err(RunError::PortCount {
            unit: unit.clone(),
            role,
            expected,
            actual,
        })
    }
}

impl FlowsheetGraph {
    /// Run one accounting interval. Each pass evaluates the tear-cut DAG in a
    /// canonical order using the previous pass's tears (a bounded fixed point).
    /// Opening holdups are held fixed through all passes. Only the converged,
    /// independently checked result may be installed as the next state.
    ///
    /// Kernels must be pure functions of their inputs/opening holdups and pinned
    /// card data. Interior state mutation or IO during evaluate violates this
    /// contract; Rust's shared receiver does not itself prove purity.
    /// Graphs with rate constraints require run_interval and refuse here.
    pub fn run<E>(
        &self,
        context: StepContext<'_>,
        state: &FlowsheetState,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
    ) -> Result<FlowsheetResult, RunError<E>> {
        if !self.rate_envelopes.is_empty() {
            return Err(RunError::MissingInterval);
        }
        self.run_scoped(context, state, kernels, None, 0)
    }

    /// Run exactly [context.step, end). All physical amounts and kernel duties
    /// are supplied totals. Clocked kernels receive the exact endpoints, and
    /// explicitly declared capacity rates are
    /// integrated here. The graph pin and its fixed rate anchors are preserved.
    pub fn run_interval<E>(
        &self,
        end: SimTimeNs,
        context: StepContext<'_>,
        state: &FlowsheetState,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
    ) -> Result<FlowsheetResult, RunError<E>> {
        self.run_interval_stepping_back(end, context, state, kernels, 0)
    }

    /// `run_interval` for kernels that refuse what their model does not cover. A recycle guess on the way to the answer can
    /// lie outside such a range although the answer does not. When a unit refuses a pass, the next pass takes the middle
    /// between the refused guess and the last one that every unit accepted, at most `retreats` times in the whole run.
    ///
    /// Close to the answer the guesses are whole numbers that move by a few counts. They can go round in a circle there, and
    /// then no pass would ever repeat itself. When a guess comes back, the loop looks at a guess from well before the circle.
    /// The next pass goes as far beyond the circle as that one lay before it, and comes in from the other side. If this ends
    /// in a circle too, the loop goes halfway back, then four times as far beyond, and so on by turns. Each of these steps
    /// uses up a retreat.
    ///
    /// The unit's own refusal is returned when it refuses the opening guess or the last pass, when the retreats are used
    /// up, or when there is nothing left between the two guesses. Every other refusal is final, as in `run_interval`, and
    /// passes that run out are still `Nonconverged`. The opening state never changes, and the answer still has to repeat
    /// itself exactly.
    pub fn run_interval_stepping_back<E>(
        &self,
        end: SimTimeNs,
        context: StepContext<'_>,
        state: &FlowsheetState,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
        retreats: u32,
    ) -> Result<FlowsheetResult, RunError<E>> {
        let start = context.step;
        if end <= start {
            return Err(RunError::InvalidInterval { start, end });
        }
        self.run_scoped(
            context,
            state,
            kernels,
            Some(PhysicalInterval { start, end }),
            retreats,
        )
    }

    fn run_scoped<E>(
        &self,
        mut context: StepContext<'_>,
        state: &FlowsheetState,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
        interval: Option<PhysicalInterval>,
        max_retreats: u32,
    ) -> Result<FlowsheetResult, RunError<E>> {
        use RunError::*;
        let rate_envelopes = if self.rate_envelopes.is_empty() {
            None
        } else {
            Some(
                self.rate_envelopes
                    .evaluate(interval.ok_or(MissingInterval)?)
                    .map_err(CapacityRate)?,
            )
        };
        if context.max_passes == 0 {
            return Err(InvalidPassBudget);
        }
        if context.energy_budget.max_abs_residual_j < 0
            || context.energy_budget.max_cumulative_abs_residual_j < 0
        {
            return Err(PlantEnergy(PlantEnergyError::InvalidBudget));
        }
        for id in kernels.keys() {
            if !self.units.contains_key(id) {
                return Err(UnexpectedKernel(id.clone()));
            }
        }
        for (id, node) in &self.units {
            let kernel = kernels.get(id).ok_or_else(|| MissingKernel(id.clone()))?;
            if kernel.spec() != &node.spec {
                return Err(KernelPinMismatch(id.clone()));
            }
        }
        for port in context.feeds.keys() {
            if !self.feeds.contains(port) {
                return Err(UnexpectedFeed(port.clone()));
            }
        }
        for port in &self.feeds {
            let stream = context
                .feeds
                .get(port)
                .ok_or_else(|| MissingFeed(port.clone()))?;
            self.check_stream(&port.unit, stream, context.layout)?;
        }
        for port in state.tears.keys() {
            if !self.tears.contains(port) {
                return Err(UnexpectedTear(port.clone()));
            }
        }
        for port in &self.tears {
            let stream = state
                .tears
                .get(port)
                .ok_or_else(|| MissingTear(port.clone()))?;
            self.check_stream(&port.unit, stream, context.layout)?;
        }
        for id in state.holdups.keys() {
            if !self.units.contains_key(id) {
                return Err(UnknownHoldupUnit(id.clone()));
            }
        }
        for (id, node) in &self.units {
            let opening = state.holdups.get(id).map(Vec::as_slice).unwrap_or(&[]);
            count(id, "opening_holdup", node.spec.holdup_count, opening.len())?;
            for holdup in opening {
                self.check_holdup(id, holdup, context.layout)?;
            }
        }
        let mut tears = state.tears.clone();
        let mut accepted: Option<BTreeMap<Port, ProcessStream>> = None;
        let mut retreats = 0;
        let mut marks = Marks::new(&tears);
        let mut circles = 0;
        let mut done = BTreeMap::new();
        for pass in 1..=context.max_passes {
            let trial = self.trial(
                &mut context,
                state,
                kernels,
                interval,
                rate_envelopes.as_ref(),
                &tears,
                &mut done,
            );
            match (trial, &accepted) {
                (Ok(()), _) => {}
                (Err(refusal @ Kernel { .. }), Some(good))
                    if retreats < max_retreats && pass < context.max_passes =>
                {
                    match self.middle(context.layout, [good, &tears]) {
                        Some(closer) if closer != *good && closer != tears => tears = closer,
                        _ => return Err(refusal),
                    }
                    // Only passes that every unit accepts can go round in a circle.
                    marks = Marks::new(&tears);
                    retreats += 1;
                    continue;
                }
                (Err(refusal), _) => return Err(refusal),
            }
            let mut next_tears = BTreeMap::new();
            let mut unmatched = Vec::new();
            for port in &self.tears {
                let next = done[&port.unit].output.outlets[port.index].clone();
                if tears[port] != next {
                    unmatched.push(port.clone());
                }
                next_tears.insert(port.clone(), next);
            }
            let drums =
                self.sending_the_guess(&context, state, kernels, &tears, &unmatched, &done)?;
            let held: Vec<_> = drums.keys().cloned().collect();
            if !drums.is_empty() {
                done.extend(drums);
                unmatched.clear();
                next_tears.clone_from(&tears);
            }
            if unmatched.is_empty() {
                for (id, unit) in done.iter().filter(|(_, unit)| unit.kept) {
                    let opening = state.holdups.get(id).map(Vec::as_slice).unwrap_or(&[]);
                    let again = ask(kernels[id], context.layout, interval, &unit.inputs, opening);
                    let same = again.is_ok_and(|again| {
                        again.output == unit.output && again.utilities == unit.utilities
                    });
                    if !same {
                        return Err(KernelPinMismatch(id.clone()));
                    }
                }
                let capacities: Vec<_> = done
                    .iter()
                    .filter_map(|(id, unit)| Some(PlantLimit::at(id, unit.capacity.clone()?)))
                    .collect();
                let Trial {
                    inputs: all_inputs,
                    outputs,
                    receipts,
                    utilities: unit_utilities,
                } = Trial::of(done);
                // Recycle guesses are numerical trials, not physical operating
                // points. Apply floors only to the converged inlet inventories.
                let mut feed_limits = self.check_feed_floors(
                    context.layout,
                    context.weights,
                    &all_inputs,
                    rate_envelopes
                        .as_ref()
                        .map(|rates| rates.feed_floors.as_slice())
                        .unwrap_or(&[]),
                )?;
                feed_limits.extend(capacities);
                return self.finish(
                    &context,
                    state,
                    pass,
                    retreats,
                    held,
                    all_inputs,
                    outputs,
                    receipts,
                    unit_utilities,
                    next_tears,
                    interval,
                    rate_envelopes,
                    feed_limits,
                );
            }
            if pass == context.max_passes {
                return Err(Nonconverged {
                    passes: pass,
                    unmatched,
                });
            }
            let mut aside = None;
            if retreats < max_retreats && marks.came_back(&next_tears) {
                let guesses = [&marks.before, &next_tears];
                aside = match circles % 2 {
                    0 => self.beyond(context.layout, guesses, 1 << circles.min(20)),
                    _ => self.middle(context.layout, guesses),
                };
                circles += 1;
            }
            if let Some(aside) = aside
                && aside != next_tears
            {
                next_tears = aside;
                retreats += 1;
                marks = Marks::new(&next_tears);
            } else {
                marks.pass(&next_tears);
            }
            accepted = Some(std::mem::replace(&mut tears, next_tears));
        }
        unreachable!("positive pass budget either converges or refuses")
    }

    /// The middle between two sets of guesses. None if one of them cannot be halved.
    fn middle(&self, layout: &ComponentLayout, guesses: [&Guesses; 2]) -> Option<Guesses> {
        let [one, other] = guesses;
        let halfway = |(port, guess): (&Port, &ProcessStream)| {
            let guesses = [&one[port], guess];
            Some((port.clone(), between(layout, self.reference, guesses)?))
        };
        other.iter().map(halfway).collect()
    }

    /// Beyond the second set of guesses, `times` as far as the first lies on the other side of it. None if that cannot be
    /// written down.
    fn beyond(
        &self,
        layout: &ComponentLayout,
        guesses: [&Guesses; 2],
        times: i64,
    ) -> Option<Guesses> {
        let [before, now] = guesses;
        let ahead = |(port, guess): (&Port, &ProcessStream)| {
            let guesses = [&before[port], guess];
            Some((port.clone(), past(layout, self.reference, guesses, times)?))
        };
        now.iter().map(ahead).collect()
    }

    /// Bring every unit to these recycle guesses, in canonical order. A kernel has no memory of its
    /// own, and its opening and its interval are those of the pass before. So a unit that meets the
    /// same inlets again keeps what it did, and the converged run asks it once more to be sure. The
    /// meter counts it all the same: what is left to do must not decide where a budget ends a run.
    #[allow(
        clippy::too_many_arguments,
        reason = "a pass reads all that a run knows"
    )]
    fn trial<E>(
        &self,
        context: &mut StepContext<'_>,
        state: &FlowsheetState,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
        interval: Option<PhysicalInterval>,
        rate_envelopes: Option<&EvaluatedRateEnvelopes>,
        tears: &BTreeMap<Port, ProcessStream>,
        done: &mut BTreeMap<UnitId, Done>,
    ) -> Result<(), RunError<E>> {
        use RunError::*;
        for id in &self.order {
            let node = &self.units[id];
            let kernel = kernels[id];
            if kernel.spec() != &node.spec {
                return Err(KernelPinMismatch(id.clone()));
            }
            let mut inlets = Vec::with_capacity(node.spec.inlet_count);
            for index in 0..node.spec.inlet_count {
                let inlet = Port::new(id.clone(), index);
                inlets.push(match &self.sources[&inlet] {
                    Source::Feed => &context.feeds[&inlet],
                    Source::Link { outlet, tear: true } => &tears[outlet],
                    Source::Link {
                        outlet,
                        tear: false,
                    } => &done[&outlet.unit].output.outlets[outlet.index],
                });
            }
            let same = |last: &Done| last.inputs.iter().eq(inlets.iter().copied());
            if done.get(id).is_some_and(same) {
                context.meter.charge(WorkUnits(1)).map_err(Stopped)?;
                done.get_mut(id).expect("it was just there").kept = true;
                continue;
            }
            let inputs: Vec<_> = inlets.into_iter().cloned().collect();
            let rate_maximum = rate_envelopes
                .and_then(|rates| rates.feed_capacities.get(id))
                .copied();
            let maximum_fg = match (node.max_feed_mass_fg, rate_maximum) {
                (Some(absolute), Some(rate)) => Some(absolute.min(rate)),
                (absolute, rate) => absolute.or(rate),
            };
            let mut capacity = None;
            if let Some(maximum_fg) = maximum_fg {
                let mut mass_fg = 0i128;
                for stream in &inputs {
                    let elements = stream
                        .inventory
                        .elements(context.layout)
                        .map_err(|source| Inventory {
                            unit: id.clone(),
                            source,
                        })?;
                    let mass = context
                        .weights
                        .mass_fg(&elements)
                        .map_err(|source| Inventory {
                            unit: id.clone(),
                            source,
                        })?;
                    mass_fg = mass_fg.checked_add(mass).ok_or(ArithmeticOverflow)?;
                }
                if mass_fg > maximum_fg {
                    return Err(Capacity {
                        unit: id.clone(),
                        mass_fg,
                        maximum_fg,
                    });
                }
                capacity = Some(LimitUse::new(
                    Origin::Physical,
                    "most-feed",
                    "feed of the interval (kg)",
                    kilograms(mass_fg),
                    [0.0, kilograms(maximum_fg)],
                ));
            }
            let opening = state.holdups.get(id).map(Vec::as_slice).unwrap_or(&[]);
            context.meter.charge(WorkUnits(1)).map_err(Stopped)?;
            let evaluation =
                ask(kernel, context.layout, interval, &inputs, opening).map_err(|source| {
                    Kernel {
                        unit: id.clone(),
                        source,
                    }
                })?;
            let unit = self.checked(context, id, kernel, inputs, opening, evaluation, capacity)?;
            done.insert(id.clone(), unit);
        }
        Ok(())
    }

    /// What a unit answered, if it has every port of its roster and keeps material and energy.
    #[allow(
        clippy::too_many_arguments,
        reason = "an audit reads all that the unit had and gave"
    )]
    fn checked<E>(
        &self,
        context: &StepContext<'_>,
        id: &UnitId,
        kernel: &dyn UnitKernel<Error = E>,
        inputs: Vec<ProcessStream>,
        opening: &[ProcessHoldup],
        evaluation: KernelEvaluation,
        capacity: Option<LimitUse>,
    ) -> Result<Done, RunError<E>> {
        use RunError::*;
        let node = &self.units[id];
        evaluation
            .utilities
            .check(&evaluation.output)
            .map_err(|source| UtilityBalance {
                unit: id.clone(),
                source,
            })?;
        let output = evaluation.output;
        // A unit refuses beyond a limit that it tells of. Builds with debug assertions see to that.
        debug_assert!(
            output.limits.iter().all(LimitUse::holds),
            "{id:?} went beyond its own limit: {:?}",
            output.limits
        );
        if kernel.spec() != &node.spec {
            return Err(KernelPinMismatch(id.clone()));
        }
        count(id, "outlet", node.spec.outlet_count, output.outlets.len())?;
        count(
            id,
            "closing_holdup",
            node.spec.holdup_count,
            output.closing_holdup.len(),
        )?;
        count(id, "sink", node.spec.sink_count, output.sinks.len())?;
        for stream in output.outlets.iter().chain(&output.sinks) {
            self.check_stream(id, stream, context.layout)?;
        }
        for holdup in &output.closing_holdup {
            self.check_holdup(id, holdup, context.layout)?;
        }
        let receipt = audit::audit(
            id,
            context.step,
            context.layout,
            context.weights,
            kernel,
            &inputs,
            opening,
            &output,
        )
        .map_err(|source| UnitAudit {
            unit: id.clone(),
            source,
        })?;
        Ok(Done {
            inputs,
            output,
            receipt,
            utilities: evaluation.utilities,
            capacity,
            kept: false,
        })
    }

    /// The units behind these recycles as they are when each sends the guess that the pass began with. Nothing if one of them cannot do that.
    fn sending_the_guess<E>(
        &self,
        context: &StepContext<'_>,
        state: &FlowsheetState,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
        tears: &Guesses,
        unmatched: &[Port],
        done: &BTreeMap<UnitId, Done>,
    ) -> Result<BTreeMap<UnitId, Done>, RunError<E>> {
        let mut drums = BTreeMap::new();
        for id in unmatched.iter().map(|port| &port.unit) {
            if drums.contains_key(id) {
                continue;
            }
            let unit = &done[id];
            let mut outlets = unit.output.outlets.clone();
            for port in unmatched.iter().filter(|port| port.unit == *id) {
                outlets[port.index] = tears[port].clone();
            }
            let opening = state.holdups.get(id).map(Vec::as_slice).unwrap_or(&[]);
            let sent =
                kernels[id].evaluate_sending(context.layout, &unit.inputs, opening, &outlets);
            let Some(output) = sent.filter(|sent| sent.outlets == outlets) else {
                return Ok(BTreeMap::new());
            };
            let (inputs, capacity) = (unit.inputs.clone(), unit.capacity.clone());
            let evaluation = KernelEvaluation::from_output(output);
            let drum = self.checked(
                context,
                id,
                kernels[id],
                inputs,
                opening,
                evaluation,
                capacity,
            )?;
            drums.insert(id.clone(), drum);
        }
        Ok(drums)
    }

    fn check_stream<E>(
        &self,
        id: &UnitId,
        stream: &ProcessStream,
        layout: &ComponentLayout,
    ) -> Result<(), RunError<E>> {
        let material = stream
            .inventory
            .elements(layout)
            .map_err(|source| RunError::Inventory {
                unit: id.clone(),
                source,
            })?;
        let joules = stream
            .enthalpy
            .flow_enthalpy_on(self.reference)
            .map_err(|source| RunError::Reference {
                unit: id.clone(),
                source,
            })?;
        if material.ash_ug == 0 && material.atoms_nmol.iter().all(|v| *v == 0) && joules != 0 {
            return Err(RunError::EmptyMaterialEnergy {
                unit: id.clone(),
                role: "flow",
                joules,
            });
        }
        Ok(())
    }

    fn check_holdup<E>(
        &self,
        id: &UnitId,
        holdup: &ProcessHoldup,
        layout: &ComponentLayout,
    ) -> Result<(), RunError<E>> {
        let material = holdup
            .inventory
            .elements(layout)
            .map_err(|source| RunError::Inventory {
                unit: id.clone(),
                source,
            })?;
        let joules = holdup
            .energy
            .stored_energy_on(self.reference)
            .map_err(|source| RunError::Reference {
                unit: id.clone(),
                source,
            })?;
        if material.ash_ug == 0 && material.atoms_nmol.iter().all(|v| *v == 0) && joules != 0 {
            return Err(RunError::EmptyMaterialEnergy {
                unit: id.clone(),
                role: "holdup",
                joules,
            });
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn finish<E>(
        &self,
        context: &StepContext<'_>,
        opening: &FlowsheetState,
        passes: u32,
        retreats: u32,
        held: Vec<UnitId>,
        inputs: BTreeMap<UnitId, Vec<ProcessStream>>,
        outputs: BTreeMap<UnitId, KernelOutput>,
        receipts: BTreeMap<UnitId, UnitStepReceipt>,
        unit_utilities: BTreeMap<UnitId, UnitUtilityDemand>,
        tears: BTreeMap<Port, ProcessStream>,
        interval: Option<PhysicalInterval>,
        rate_envelopes: Option<EvaluatedRateEnvelopes>,
        feed_limits: Vec<PlantLimit>,
    ) -> Result<FlowsheetResult, RunError<E>> {
        // Only a converged pass is a physical operating point. Trial duties
        // can exceed the service while an initial recycle guess warms up.
        let utilities = self.check_utility_capacities(
            &unit_utilities,
            rate_envelopes
                .as_ref()
                .map(|rates| rates.utility_capacities.as_slice())
                .unwrap_or(&[]),
        )?;
        let products: BTreeMap<_, _> = self
            .products
            .iter()
            .map(|port| {
                (
                    port.clone(),
                    outputs[&port.unit].outlets[port.index].clone(),
                )
            })
            .collect();
        let feed_materials: Vec<_> = context
            .feeds
            .values()
            .map(|p| p.inventory.clone())
            .collect();
        let product_materials: Vec<_> = products.values().map(|p| p.inventory.clone()).collect();
        let opening_materials: Vec<_> = opening
            .holdups
            .values()
            .flatten()
            .map(|p| p.inventory.clone())
            .collect();
        let closing_materials: Vec<_> = outputs
            .values()
            .flat_map(|o| &o.closing_holdup)
            .map(|p| p.inventory.clone())
            .collect();
        let sink_materials: Vec<_> = outputs
            .values()
            .flat_map(|o| &o.sinks)
            .map(|p| p.inventory.clone())
            .collect();
        let material = audit_material_step(
            &self.site,
            context.step,
            &self.closure_card,
            context.layout,
            context.weights,
            &StepMaterials {
                inflows: &feed_materials,
                outflows: &product_materials,
                holdup_before: &opening_materials,
                holdup_after: &closing_materials,
                sinks: &sink_materials,
            },
        )
        .map_err(RunError::SiteMaterial)?;
        let energy_views: BTreeMap<_, _> = outputs
            .iter()
            .map(|(id, output)| {
                let holdups = opening.holdups.get(id).map(Vec::as_slice).unwrap_or(&[]);
                (
                    id.clone(),
                    audit::EnergyViews::new(&inputs[id], holdups, output),
                )
            })
            .collect();
        let expected: Vec<_> = self.units.keys().cloned().collect();
        let energy_units: Vec<_> = energy_views
            .iter()
            .map(|(id, view)| PlantEnergyUnit {
                unit: id,
                card: &self.units[id].spec.card,
                energy: view.step(),
            })
            .collect();
        let energy_port = |p: &Port| EnergyPort {
            unit: p.unit.clone(),
            index: p.index,
        };
        let links: Vec<_> = self
            .links
            .iter()
            .map(|link| EnergyLink {
                outlet: energy_port(&link.outlet),
                inlet: energy_port(&link.inlet),
            })
            .collect();
        let feed_ports: Vec<_> = self.feeds.iter().map(energy_port).collect();
        let product_ports: Vec<_> = self.products.iter().map(energy_port).collect();
        let sink_ports: Vec<_> = self
            .units
            .iter()
            .flat_map(|(id, node)| {
                (0..node.spec.sink_count).map(move |index| EnergyPort {
                    unit: id.clone(),
                    index,
                })
            })
            .collect();
        let energy = audit_plant_energy(PlantEnergyStep {
            step: context.step,
            reference: self.reference,
            expected_units: &expected,
            units: &energy_units,
            links: &links,
            boundary: EnergyBoundary {
                inlets: &feed_ports,
                outlets: &product_ports,
                sinks: &sink_ports,
            },
            budget: context.energy_budget,
        })
        .map_err(RunError::PlantEnergy)?;
        let kernels = self.kernel_digest();
        let mut bytes = DigestEncoder::new("forl.flowsheet.step.provisional.v2");
        bytes.field(self.digest().as_bytes());
        bytes.field(kernels.as_bytes());
        bytes.field(&HostScope::OneHost.encode());
        bytes.field(&context.step.0.to_le_bytes());
        bytes.field(&passes.to_le_bytes());
        bytes.field(&context.max_passes.to_le_bytes());
        bytes.field(material.digest.as_bytes());
        bytes.field(energy.digest.as_bytes());
        bytes.field(&(receipts.len() as u64).to_le_bytes());
        for (id, receipt) in &receipts {
            bytes.field(id.as_str().as_bytes());
            bytes.field(receipt.digest().as_bytes());
            let splits = ApportionmentReceipt::digest_all(&outputs[id].apportionment_receipts);
            bytes.field(splits.as_bytes());
        }
        // Bind both warm-start guesses and the accepted tears. Initial guesses
        // may differ from physical steady-state flows, but never enter closure.
        for streams in [&opening.tears, &tears] {
            bytes.field(&(streams.len() as u64).to_le_bytes());
            for (port, stream) in streams {
                port.encode_into(&mut bytes);
                bytes.field(stream.inventory.digest().as_bytes());
                let joules =
                    stream
                        .enthalpy
                        .flow_enthalpy_on(self.reference)
                        .map_err(|source| RunError::Reference {
                            unit: port.unit.clone(),
                            source,
                        })?;
                bytes.field(&joules.to_le_bytes());
            }
        }
        if !utilities.is_empty() {
            bytes.field(b"utility-usage-v1");
            bytes.field(&(utilities.len() as u64).to_le_bytes());
            for usage in &utilities {
                bytes.field(usage.passport.as_str().as_bytes());
                bytes.field(usage.kind.tag());
                bytes.field(&usage.used_j.to_le_bytes());
                bytes.field(&usage.maximum_j.to_le_bytes());
            }
        }
        // Net-only demands are already fully bound by the audited Q/W and
        // retain the existing receipt bytes. Bind every additional gross pair
        // even when no shared service passport constrains that unit.
        let gross: Vec<_> = unit_utilities
            .iter()
            .filter(|(id, demand)| **demand != UnitUtilityDemand::from_output(&outputs[*id]))
            .collect();
        if !gross.is_empty() {
            bytes.field(b"gross-unit-utilities-v1");
            bytes.field(&(gross.len() as u64).to_le_bytes());
            for (id, demand) in gross {
                bytes.field(id.as_str().as_bytes());
                bytes.field(&demand.heating_j.to_le_bytes());
                bytes.field(&demand.cooling_j.to_le_bytes());
                bytes.field(&demand.shaft_work_input_j.to_le_bytes());
                bytes.field(&demand.shaft_work_output_j.to_le_bytes());
            }
        }
        if retreats != 0 {
            bytes.field(b"recycle-retreats-v1");
            bytes.field(&retreats.to_le_bytes());
        }
        if !held.is_empty() {
            bytes.field(b"recycle-held-v1");
            bytes.field(&(held.len() as u64).to_le_bytes());
            for id in &held {
                bytes.field(id.as_str().as_bytes());
            }
        }
        if let Some(interval) = interval {
            bytes.field(b"physical-interval-v1");
            bytes.field(&interval.start.0.to_le_bytes());
            bytes.field(&interval.end.0.to_le_bytes());
        }
        if let Some(rates) = &rate_envelopes {
            bytes.field(b"evaluated-rate-envelopes-v1");
            bytes.field(rates.digest().as_bytes());
        }
        let digest = bytes.digest();
        let holdups = outputs
            .iter()
            .filter(|(_, o)| !o.closing_holdup.is_empty())
            .map(|(id, o)| (id.clone(), o.closing_holdup.clone()))
            .collect();
        Ok(FlowsheetResult {
            products,
            state: FlowsheetState { holdups, tears },
            units: outputs,
            receipt: FlowsheetReceipt {
                host_scope: HostScope::OneHost,
                graph: self.digest(),
                kernels,
                step: context.step,
                interval,
                rate_envelopes,
                passes,
                retreats,
                held,
                units: receipts,
                material,
                energy,
                utilities,
                feed_limits,
                unit_utilities,
                digest,
            },
        })
    }
}

/// The second guess, changed once more by `times` of what it differs from the first. Nothing falls below zero, and what only one of them has stays as it
/// is in the second. A guess is not plant inventory, so nothing has to balance.
fn past(
    layout: &ComponentLayout,
    reference: EnthalpyReferenceId,
    guesses: [&ProcessStream; 2],
    times: i64,
) -> Option<ProcessStream> {
    let [before, now] = guesses;
    let ahead = |now: i64, before: i64| {
        let more = i128::from(times) * (i128::from(now) - i128::from(before));
        i64::try_from((i128::from(now) + more).max(0)).ok()
    };
    let mut rows = Vec::new();
    for (&component, &amount) in now.inventory.rows() {
        let amount = match (amount, before.inventory.rows().get(&component)) {
            (
                MaterialAmount::Species { umol, .. },
                Some(&MaterialAmount::Species { umol: was, .. }),
            ) => MaterialAmount::Species {
                umol: ahead(umol, was)?,
                carry_nmol: 0,
            },
            (
                MaterialAmount::Attributed { bulk_umol, ash_ug },
                Some(&MaterialAmount::Attributed { bulk_umol: was, .. }),
            ) => {
                let mut bulk = bulk_umol;
                for (amount, was) in bulk.iter_mut().zip(was) {
                    *amount = ahead(*amount, was)?;
                }
                MaterialAmount::Attributed {
                    bulk_umol: bulk,
                    ash_ug,
                }
            }
            (amount, _) => amount,
        };
        rows.push((component, amount));
    }
    let traces = now.inventory.traces().iter();
    let traces = traces.map(|(&account, &amount)| (account, amount));
    let [here, was] = [now, before].map(|stream| stream.enthalpy.flow_enthalpy_on(reference));
    let more = here.ok()?.checked_sub(was.ok()?)?.checked_mul(times)?;
    Some(ProcessStream {
        inventory: StreamInventory::new(layout, rows, traces).ok()?,
        enthalpy: now.enthalpy.add_heat(more).ok()?,
    })
}
