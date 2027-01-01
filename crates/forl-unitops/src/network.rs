//! Provisional composable material kernels for the BD-119/BD-120 development slice.
//!
//! The base adapters here perform nonreactive L0 transfers. They do not supply the
//! family-specific yield vectors, card registry, passports or rung qualification
//! required to close BD-111 or BD-119. A flowsheet must audit every returned
//! material and energy leg before publishing its next state.

pub mod amine;
pub mod batch_accumulator;
pub mod cdu;
pub mod claus_air;
pub mod coker;
pub mod cooling_water;
pub mod fired_boiler;
pub mod fired_heater;
pub use crate::fcc::network as fcc;
pub mod gas_plant;
pub mod hdn;
pub mod hydrogen;
pub mod hydrotreater;
pub mod l0;
pub mod limits;
pub mod psa;
pub mod published;
pub mod recycle_drum;
pub mod reformer;
pub mod smr;
pub mod steam;
pub mod stripping;
pub mod sulfur;
pub mod thermal;
pub mod utilities;
mod utility;
pub mod wastewater;
pub use forl_thermo_bridge::{
    boiling, caloric, drum, expansion, gas, hydrocarbons, moist_air, petroleum, records, reference,
    tube, water,
};
pub use utility::{KernelEvaluation, UnitUtilityDemand, UtilityBalanceError};

pub use forl_balance::energy::EnergyCard;
pub use forl_balance::molecular_balance::MolecularModel;
pub use forl_balance::trace::TraceReaction;
pub use forl_balance::{ApportionmentReceipt, ReactionExtent};
/// Logarithms and powers that are the same on every machine, for the models of a flowsheet.
pub use forl_qty::det;
pub use forl_stream::energy::{
    EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort, StoredEnergyPort,
};
pub use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, ElementInventory, InventoryError,
    MaterialAmount, RecipientWeight, StreamInventory, TraceAccount,
};
pub use forl_thermo_bridge::{
    FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy, StoredInternalEnergy, TotalEnthalpy,
};
pub use forl_types::{
    DependencyRef, Digest32, DigestEncoder, Encoder, Fields, HostScope, PassportId, ReferenceKind,
    Rung, SimDurationNs, SimTimeNs, SpeciesToken, Stop, UnitCardId, UnitCardRef, UnitId, WorkMeter,
    WorkUnits,
};

use forl_balance::energy::EnergyError;
use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_basis::ExactApportioner;
use forl_stream::SplitError;
use forl_thermo_bridge::{EnthalpyError, EnthalpyPartitionError};
use limits::LimitUse;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessStream {
    pub inventory: StreamInventory,
    pub enthalpy: TotalEnthalpy,
}

impl FlowEnthalpyPort for ProcessStream {
    fn flow_enthalpy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch> {
        self.enthalpy.flow_enthalpy_on(reference)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessHoldup {
    pub inventory: StreamInventory,
    pub energy: StoredInternalEnergy,
}

impl StoredEnergyPort for ProcessHoldup {
    fn stored_energy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch> {
        self.energy.stored_energy_on(reference)
    }
}

/// The immutable operating-card identity and complete physical port roster.
/// A sink is an explicitly declared material outlet, never solver slack.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelSpec {
    pub card: EnergyCard,
    pub rung: Rung,
    pub inlet_count: usize,
    pub outlet_count: usize,
    pub holdup_count: usize,
    pub sink_count: usize,
}

impl KernelSpec {
    /// A declared rung must agree with the validated card identifier.
    /// This is a development contract check, not evidence of rung admission.
    pub fn validate(&self) -> Result<(), NetworkKernelError> {
        let expected = match self.rung {
            Rung::L0 => "l0",
            Rung::L1 => "l1",
            Rung::L2 => "l2",
            Rung::L3 => "l3",
        };
        if self.card.unit_card().id.as_str().split(':').nth(2) != Some(expected) {
            return Err(NetworkKernelError::RungMismatch);
        }
        Ok(())
    }
}

/// Tentative output of one evaluation. Opening holdup is read-only; the caller
/// commits closing holdup only after the complete plant has converged and passed
/// its independent audits. Recycle trials must reuse the same opening holdup.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelOutput {
    pub outlets: Vec<ProcessStream>,
    pub closing_holdup: Vec<ProcessHoldup>,
    pub sinks: Vec<ProcessStream>,
    pub heat_into_unit_j: i64,
    pub shaft_work_by_unit_j: i64,
    pub apportionment_receipts: Vec<ApportionmentReceipt>,
    /// A reacting adapter's molecular_model borrows these actual step extents.
    pub reaction_extents: Vec<(u32, ReactionExtent)>,
    pub trace_extents_nmol: Vec<(TraceReaction, i64)>,
    /// How near the unit came to what can stop it. All of it follows from the inlets and the card, so no digest binds it.
    pub limits: Vec<LimitUse>,
}

impl KernelOutput {
    /// An adiabatic transfer with no stored inventory, sinks or reactions.
    pub fn transfer(outlets: Vec<ProcessStream>) -> Self {
        Self {
            outlets,
            closing_holdup: Vec::new(),
            sinks: Vec::new(),
            heat_into_unit_j: 0,
            shaft_work_by_unit_j: 0,
            apportionment_receipts: Vec::new(),
            reaction_extents: Vec::new(),
            trace_extents_nmol: Vec::new(),
            limits: Vec::new(),
        }
    }
}

/// Pure evaluation: no clock sampling, randomness or external effects.
///
/// The associated error preserves an existing kernel's native refusal. A
/// reacting adapter must override molecular_model and return the admitted card
/// plus the extents it actually executed; the default permits transfers only.
/// The caller, not this trait, performs molecular and energy closure audits.
/// It also meters every evaluation and pins the complete spec for the run.
pub trait UnitKernel: Send + Sync {
    type Error;

    fn spec(&self) -> &KernelSpec;

    /// Earliest mandatory physical edge strictly after the supplied instant.
    /// A clocked kernel exposes its transitions independently of the caller's
    /// decision cadence. Return `None` when there is no declared future edge
    /// within the clock domain. An edge at or before `after` is invalid and
    /// the graph refuses it.
    ///
    /// This pure, bounded query must use the same card-bound parameters as
    /// evaluation. It never samples a clock or mutates a kernel. Integrated
    /// feed must still be split at the returned edge by the caller; kernels
    /// retain their own checks against intervals that cross it.
    fn next_interval_boundary(&self, _after: SimTimeNs) -> Option<SimTimeNs> {
        None
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error>;

    /// Evaluate one explicit half-open interval using its complete integrated
    /// feed. Quasi-steady kernels can use the default. Stateful clocked kernels
    /// must derive their behavior from these endpoints and the opening holdups.
    fn evaluate_interval(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        let _ = (start, end);
        self.evaluate(layout, inputs, opening_holdup)
    }

    /// Evaluate physical output and actual gross service demands together.
    /// The default describes one direction per signed Q/W term. A unit with
    /// simultaneous services, such as a reboiler and condenser, must override
    /// both detailed methods and bind their model parameters into its card.
    fn evaluate_with_utilities(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        self.evaluate(layout, inputs, opening_holdup)
            .map(KernelEvaluation::from_output)
    }

    /// Preserve an existing clocked evaluator by default. This intentionally
    /// calls evaluate_interval rather than the start-only detailed method;
    /// a clocked kernel must never lose its explicit interval endpoints.
    fn evaluate_interval_with_utilities(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        self.evaluate_interval(start, end, layout, inputs, opening_holdup)
            .map(KernelEvaluation::from_output)
    }

    /// The same evaluation with these outlets, if the unit holds enough to make up the difference. A drum at the end of a recycle does
    /// ([`recycle_drum`]), and a loop whose whole counts never repeat themselves settles through it. `None` is a unit that can only send what it makes.
    fn evaluate_sending(
        &self,
        _layout: &ComponentLayout,
        _inputs: &[ProcessStream],
        _opening_holdup: &[ProcessHoldup],
        _outlets: &[ProcessStream],
    ) -> Option<KernelOutput> {
        None
    }

    fn molecular_model<'a>(&'a self, _output: &'a KernelOutput) -> MolecularModel<'a> {
        MolecularModel::Transfer
    }
}

/// Adapt a nonreactive existing calculation without changing its error type.
/// The supplied card digest must bind every physical parameter and operating
/// point used by the closure. This wrapper cannot authenticate closure captures.
/// A reacting implementation should implement UnitKernel directly.
pub struct FnKernel<F> {
    spec: KernelSpec,
    evaluate: F,
}

impl<F> FnKernel<F> {
    pub fn new(spec: KernelSpec, evaluate: F) -> Result<Self, NetworkKernelError> {
        spec.validate()?;
        Ok(Self { spec, evaluate })
    }
}

impl<F, E> UnitKernel for FnKernel<F>
where
    F: Fn(&ComponentLayout, &[ProcessStream], &[ProcessHoldup]) -> Result<KernelOutput, E>
        + Send
        + Sync,
{
    type Error = E;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, E> {
        (self.evaluate)(layout, inputs, opening_holdup)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InputRole {
    Inlet,
    OpeningHoldup,
}

#[derive(Debug, Eq, PartialEq)]
pub enum NetworkKernelError {
    RungMismatch,
    InputCount {
        role: InputRole,
        expected: usize,
        actual: usize,
    },
    /// The chosen accounting grain would place nonzero flow enthalpy on an
    /// empty material outlet. Use a finer grain or a characterized caloric model.
    EnergyOnEmptyOutlet(usize),
    /// Empty physical material may not carry extensive inlet enthalpy.
    EnergyOnEmptyInlet(usize),
    Inventory(InventoryError),
    Split(SplitError<ApportionmentError>),
    Apportionment(ApportionmentError),
    Enthalpy(EnthalpyError),
    EnthalpyPartition(EnthalpyPartitionError),
    Energy(EnergyError),
}

impl NetworkKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::RungMismatch | Self::EnergyOnEmptyOutlet(_) => Some(106),
            Self::EnergyOnEmptyInlet(_) => Some(103),
            Self::Apportionment(_)
            | Self::Split(SplitError::Apportionment(_))
            | Self::Split(SplitError::Overflow | SplitError::InvalidAllocation)
            | Self::Inventory(InventoryError::Overflow)
            | Self::Enthalpy(EnthalpyError::Overflow)
            | Self::EnthalpyPartition(EnthalpyPartitionError::Overflow) => Some(102),
            Self::EnthalpyPartition(_) => Some(103),
            Self::Enthalpy(EnthalpyError::Reference(_)) => Some(924),
            Self::Energy(error) => error.refusal_code(),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Apportionment(_) | Self::Split(SplitError::Apportionment(_)) => {
                Some(ApportionmentError::SUBCASE)
            }
            Self::Enthalpy(EnthalpyError::Reference(_)) => Some(EnergyReferenceMismatch::SUBCASE),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Apportionment(_) | Self::Split(SplitError::Apportionment(_)) => {
                ApportionmentError::RAISED_BY
            }
            Self::Inventory(_) | Self::Split(_) => "forl-stream",
            Self::Enthalpy(_) | Self::EnthalpyPartition(_) => "forl-thermo-bridge",
            Self::Energy(_) => "forl-balance",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for NetworkKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for NetworkKernelError {}

pub fn check_inputs(
    spec: &KernelSpec,
    layout: &ComponentLayout,
    inputs: &[ProcessStream],
    opening_holdup: &[ProcessHoldup],
) -> Result<(), NetworkKernelError> {
    for (role, expected, actual) in [
        (InputRole::Inlet, spec.inlet_count, inputs.len()),
        (
            InputRole::OpeningHoldup,
            spec.holdup_count,
            opening_holdup.len(),
        ),
    ] {
        if expected != actual {
            return Err(NetworkKernelError::InputCount {
                role,
                expected,
                actual,
            });
        }
    }
    for inventory in inputs
        .iter()
        .map(|stream| &stream.inventory)
        .chain(opening_holdup.iter().map(|stock| &stock.inventory))
    {
        if inventory.layout_digest() != layout.digest() {
            return Err(NetworkKernelError::Inventory(
                InventoryError::LayoutMismatch,
            ));
        }
    }
    Ok(())
}

// Even a standalone header or splitter must not transfer phantom enthalpy.
// The flowsheet also checks this at graph boundaries, but these kernels are
// independently callable and must enforce the same physical invariant.
pub fn check_flow_inlets(
    layout: &ComponentLayout,
    inputs: &[ProcessStream],
    reference: EnthalpyReferenceId,
) -> Result<(), NetworkKernelError> {
    for (index, stream) in inputs.iter().enumerate() {
        let elements = stream
            .inventory
            .elements(layout)
            .map_err(NetworkKernelError::Inventory)?;
        let joules = stream
            .flow_enthalpy_on(reference)
            .map_err(|error| NetworkKernelError::Enthalpy(EnthalpyError::Reference(error)))?;
        if elements.ash_ug == 0
            && elements.atoms_nmol.iter().all(|amount| *amount == 0)
            && joules != 0
        {
            return Err(NetworkKernelError::EnergyOnEmptyInlet(index));
        }
    }
    Ok(())
}

// A supplied card is a source reference. Bind the actual adapter parameters as
// a derived card identity so replacing split weights cannot keep the same spec.
pub fn bind_card(
    card: &EnergyCard,
    domain: &'static str,
    parameters: &[u8],
) -> Result<EnergyCard, NetworkKernelError> {
    let mut record = Encoder::new();
    record.field(&card.unit_card().encode());
    record.field(card.reference().0.as_bytes());
    record.field(&card.max_abs_residual_j().to_le_bytes());
    record.field(parameters);
    EnergyCard::new(
        UnitCardRef {
            id: card.unit_card().id.clone(),
            digest: Digest32::of(domain, &record.into_bytes()),
        },
        card.reference(),
        card.max_abs_residual_j(),
    )
    .map_err(NetworkKernelError::Energy)
}

/// An adiabatic nonreactive header, retaining all salts and trace accounts.
/// A zero-source header emits a zero material and zero enthalpy stream.
pub struct Mixer {
    spec: KernelSpec,
}

impl Mixer {
    pub fn new(card: EnergyCard, inlet_count: usize) -> Result<Self, NetworkKernelError> {
        let count = u64::try_from(inlet_count).map_err(|_| {
            NetworkKernelError::Apportionment(ApportionmentError::TooManyRecipients)
        })?;
        let spec = KernelSpec {
            card: bind_card(
                &card,
                "forl.network.mixer-card.provisional.v1",
                &count.to_le_bytes(),
            )?,
            rung: Rung::L0,
            inlet_count,
            outlet_count: 1,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self { spec })
    }
}

impl UnitKernel for Mixer {
    type Error = NetworkKernelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference())?;
        let enthalpies: Vec<_> = inputs.iter().map(|stream| stream.enthalpy).collect();
        let enthalpy = TotalEnthalpy::sum(self.spec.card.reference(), &enthalpies)
            .map_err(NetworkKernelError::Enthalpy)?;
        let inventories: Vec<_> = inputs
            .iter()
            .map(|stream| stream.inventory.clone())
            .collect();
        let inventory =
            StreamInventory::mix(layout, &inventories).map_err(NetworkKernelError::Inventory)?;
        Ok(KernelOutput::transfer(vec![ProcessStream {
            inventory,
            enthalpy,
        }]))
    }
}

/// A nonselective, nonreactive splitter with fixed, exact card weights.
/// Output index is the apportioner's stable tie order. Material uses the existing
/// stream splitter; signed total enthalpy uses the same integer apportioner.
/// No heat of mixing, temperature or phase equilibrium is inferred here.
pub struct ExactSplitter {
    spec: KernelSpec,
    recipients: Vec<RecipientWeight>,
}

impl ExactSplitter {
    pub fn new(card: EnergyCard, weights: Vec<u64>) -> Result<Self, NetworkKernelError> {
        u32::try_from(weights.len()).map_err(|_| {
            NetworkKernelError::Apportionment(ApportionmentError::TooManyRecipients)
        })?;
        let recipients: Vec<_> = weights
            .iter()
            .enumerate()
            .map(|(index, &weight)| RecipientWeight {
                component: ComponentIx(index as u32),
                weight,
            })
            .collect();
        // Validate the actual weight vector through the one exact apportioner.
        // A zero denominator is invalid even before a nonempty feed arrives.
        IntegerApportioner
            .apportion(card.unit_card().digest, 1, &recipients)
            .map_err(NetworkKernelError::Apportionment)?;
        let mut parameters = Encoder::new();
        parameters.field(&(weights.len() as u64).to_le_bytes());
        for weight in weights {
            parameters.field(&weight.to_le_bytes());
        }
        let spec = KernelSpec {
            card: bind_card(
                &card,
                "forl.network.splitter-card.provisional.v1",
                &parameters.into_bytes(),
            )?,
            rung: Rung::L0,
            inlet_count: 1,
            outlet_count: recipients.len(),
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self { spec, recipients })
    }
}

impl UnitKernel for ExactSplitter {
    type Error = NetworkKernelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference())?;
        let feed = &inputs[0];
        let reference = self.spec.card.reference();
        let total_j = feed
            .flow_enthalpy_on(reference)
            .map_err(|error| NetworkKernelError::Enthalpy(EnthalpyError::Reference(error)))?;
        let material = feed
            .inventory
            .split(&IntegerApportioner, &self.recipients)
            .map_err(NetworkKernelError::Split)?;
        let mut energy_column = DigestEncoder::new("forl.network.split-enthalpy.provisional.v1");
        energy_column.field(&self.spec.card.unit_card().encode());
        energy_column.field(feed.inventory.digest().as_bytes());
        energy_column.field(reference.0.as_bytes());
        let energy = IntegerApportioner
            .apportion(
                energy_column.digest(),
                i128::from(total_j),
                &self.recipients,
            )
            .map_err(NetworkKernelError::Apportionment)?;
        let shares: Vec<i64> = energy
            .amounts
            .iter()
            .map(|&joules| {
                i64::try_from(joules)
                    .map_err(|_| NetworkKernelError::Enthalpy(EnthalpyError::Overflow))
            })
            .collect::<Result<_, _>>()?;
        let enthalpies = feed
            .enthalpy
            .partition(&shares)
            .map_err(NetworkKernelError::EnthalpyPartition)?;
        let mut output = KernelOutput::transfer(Vec::with_capacity(material.children.len()));
        output.apportionment_receipts = material.receipts;
        output.apportionment_receipts.push(energy.receipt);
        for (index, ((_, inventory), enthalpy)) in
            material.children.into_iter().zip(enthalpies).enumerate()
        {
            if inventory.rows().is_empty() && inventory.traces().is_empty() && shares[index] != 0 {
                return Err(NetworkKernelError::EnergyOnEmptyOutlet(index));
            }
            output.outlets.push(ProcessStream {
                inventory,
                enthalpy,
            });
        }
        Ok(output)
    }
}

/// Adapt different native error types to one flowsheet error without losing
/// a reacting kernel's molecular model. The physical card and evaluation are
/// forwarded unchanged; the mapper only handles a failed evaluation.
pub struct MapError<K, F> {
    inner: K,
    map_error: F,
}

impl<K, F> MapError<K, F> {
    pub fn new(inner: K, map_error: F) -> Self {
        Self { inner, map_error }
    }

    pub fn inner(&self) -> &K {
        &self.inner
    }
}

impl<K, F, E> UnitKernel for MapError<K, F>
where
    K: UnitKernel,
    F: Fn(K::Error) -> E + Send + Sync,
{
    type Error = E;

    fn spec(&self) -> &KernelSpec {
        self.inner.spec()
    }

    fn next_interval_boundary(&self, after: SimTimeNs) -> Option<SimTimeNs> {
        self.inner.next_interval_boundary(after)
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        self.inner
            .evaluate(layout, inputs, opening_holdup)
            .map_err(&self.map_error)
    }

    fn evaluate_interval(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, E> {
        self.inner
            .evaluate_interval(start, end, layout, inputs, opening_holdup)
            .map_err(&self.map_error)
    }

    fn molecular_model<'a>(&'a self, output: &'a KernelOutput) -> MolecularModel<'a> {
        self.inner.molecular_model(output)
    }

    fn evaluate_with_utilities(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, E> {
        self.inner
            .evaluate_with_utilities(layout, inputs, opening_holdup)
            .map_err(&self.map_error)
    }

    fn evaluate_interval_with_utilities(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, E> {
        self.inner
            .evaluate_interval_with_utilities(start, end, layout, inputs, opening_holdup)
            .map_err(&self.map_error)
    }

    fn evaluate_sending(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
        outlets: &[ProcessStream],
    ) -> Option<KernelOutput> {
        self.inner
            .evaluate_sending(layout, inputs, opening_holdup, outlets)
    }
}
