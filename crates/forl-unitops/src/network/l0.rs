//! An L0 conversion vector on actual feed and co-reactant streams.
//!
//! The native card executes its admitted reactions at exact integer extents.
//! This adapter supplies a common mixing boundary, explicit fixed phase
//! assignments and a bounded isothermal utility duty. It does not infer a
//! phase equilibrium or add a separate reaction heat to total enthalpy.

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentIx, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch,
    FlowEnthalpyPort, KernelOutput, KernelSpec, MolecularModel, NetworkKernelError, ProcessHoldup,
    ProcessStream, Rung, StreamInventory, TotalEnthalpy, TraceAccount, UnitKernel, bind_card,
    check_flow_inlets, check_inputs,
};
use crate::l0::{L0ConversionCard, L0ConversionError, L0ConversionProducts};
use forl_stream::InventoryError;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub struct L0Operation {
    pub mode: String,
    /// Named, characterized inputs to the selected delta-base vector.
    pub attributes: BTreeMap<String, f64>,
    pub temperature_k: f64,
    pub pressure_pa: f64,
    /// Inclusive signed utility heat for this accounting interval, in joules.
    /// Heat into the unit is positive; heat removed is negative.
    pub heat_duty_j: [i64; 2],
}

/// A declared caloric accounting partition, not a flash or a separator.
/// Unlisted components and free traces are evaluated as liquid. Bound organic
/// chlorine always follows its owning pseudocomponent and must not be listed
/// separately in `vapor_traces`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct L0PhaseAssignment {
    pub vapor_components: Vec<ComponentIx>,
    pub vapor_traces: Vec<TraceAccount>,
}

#[derive(Debug, PartialEq)]
pub enum L0KernelError {
    InvalidOperation,
    SourceCardMismatch,
    UnknownVaporComponent(ComponentIx),
    DuplicateVaporComponent(ComponentIx),
    DuplicateVaporTrace(TraceAccount),
    BoundTracePhase(TraceAccount),
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Conversion(L0ConversionError),
    Inventory(InventoryError),
    Caloric(CaloricError),
    Enthalpy(EnthalpyError),
}

impl L0KernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation
            | Self::SourceCardMismatch
            | Self::UnknownVaporComponent(_)
            | Self::DuplicateVaporComponent(_)
            | Self::DuplicateVaporTrace(_)
            | Self::BoundTracePhase(_) => Some(902),
            Self::DutyOutsideRange { .. } => Some(106),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Enthalpy(EnthalpyError::Overflow) => Some(102),
            Self::Reference(_) | Self::Enthalpy(EnthalpyError::Reference(_)) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Conversion(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
            Self::Inventory(_) => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reference(_)
            | Self::Enthalpy(EnthalpyError::Reference(_))
            | Self::Caloric(CaloricError::Reference(_))
            | Self::Caloric(CaloricError::Enthalpy(EnthalpyError::Reference(_))) => {
                Some(EnergyReferenceMismatch::SUBCASE)
            }
            Self::Network(error) => error.subcase(),
            Self::Conversion(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Network(error) => error.raised_by(),
            Self::Conversion(error) => error.raised_by(),
            Self::Inventory(_) | Self::Reference(_) => "forl-stream",
            Self::Caloric(_) | Self::Enthalpy(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for L0KernelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for L0KernelError {}

#[derive(Debug)]
pub struct L0KernelRun {
    pub output: KernelOutput,
    pub products: L0ConversionProducts,
}

pub struct L0VectorKernel<'a> {
    spec: KernelSpec,
    reactor: L0ConversionCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    vapor_components: BTreeSet<ComponentIx>,
    vapor_traces: BTreeSet<TraceAccount>,
    operation: L0Operation,
}

impl<'a> L0VectorKernel<'a> {
    /// All inlets are actual inventory; no missing co-reactant is supplied by
    /// the model. The native conversion policy refuses jointly infeasible
    /// extents. The complete effluent leaves one outlet for a separately
    /// characterized separation or downstream reaction.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        layout: &ComponentLayout,
        source_card: EnergyCard,
        reactor: L0ConversionCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        inlet_count: usize,
        phases: L0PhaseAssignment,
        operation: L0Operation,
    ) -> Result<Self, L0KernelError> {
        use L0KernelError::*;
        if source_card.unit_card() != reactor.reactions().card() {
            return Err(SourceCardMismatch);
        }
        if source_card.reference() != caloric.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source_card.reference(),
                actual: caloric.reference(),
            }));
        }
        if inlet_count == 0
            || ![operation.temperature_k, operation.pressure_pa]
                .into_iter()
                .all(|value| value.is_finite() && value > 0.0)
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
        {
            return Err(InvalidOperation);
        }
        // Reject unknown variables, missing values, invalid modes and DOE
        // extrapolation before binding the operating point to a network card.
        reactor
            .evaluate_mode(&operation.mode, &operation.attributes)
            .map_err(Conversion)?;
        let mut vapor_components = BTreeSet::new();
        for component in phases.vapor_components {
            if layout
                .slots()
                .binary_search_by_key(&component, |(ix, _)| *ix)
                .is_err()
            {
                return Err(UnknownVaporComponent(component));
            }
            if !vapor_components.insert(component) {
                return Err(DuplicateVaporComponent(component));
            }
        }
        let mut vapor_traces = BTreeSet::new();
        for account in phases.vapor_traces {
            if matches!(account, TraceAccount::OrganicChlorine(_)) {
                return Err(BoundTracePhase(account));
            }
            if !vapor_traces.insert(account) {
                return Err(DuplicateVaporTrace(account));
            }
        }
        let mut parameters = Encoder::new();
        parameters.field(reactor.configuration_digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(
            &u64::try_from(inlet_count)
                .map_err(|_| Overflow)?
                .to_le_bytes(),
        );
        parameters.field(operation.mode.as_bytes());
        parameters.field(&(operation.attributes.len() as u64).to_le_bytes());
        for (name, value) in &operation.attributes {
            parameters.field(name.as_bytes());
            parameters.field(&value.to_bits().to_le_bytes());
        }
        for value in [operation.temperature_k, operation.pressure_pa] {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        for value in operation.heat_duty_j {
            parameters.field(&value.to_le_bytes());
        }
        parameters.field(&(vapor_components.len() as u64).to_le_bytes());
        for component in &vapor_components {
            parameters.field(&component.0.to_le_bytes());
        }
        // Use the stream owner's canonical trace-key encoding for this set of
        // phase declarations. These unit markers are configuration bytes only;
        // they never enter a physical input, output or balance.
        let trace_roster =
            StreamInventory::new(layout, [], vapor_traces.iter().map(|&account| (account, 1)))
                .map_err(Inventory)?;
        parameters.field(trace_roster.digest().as_bytes());
        let card = bind_card(
            &source_card,
            "forl.network.l0-conversion-card.provisional.v1",
            &parameters.into_bytes(),
        )
        .map_err(Network)?;
        let reactor = reactor
            .rebind(layout, card.unit_card().clone())
            .map_err(Conversion)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L0,
            inlet_count,
            outlet_count: 1,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            reactor,
            weights,
            caloric,
            vapor_components,
            vapor_traces,
            operation,
        })
    }

    fn trace_is_vapor(&self, account: TraceAccount) -> bool {
        match account {
            TraceAccount::OrganicChlorine(component) => self.vapor_components.contains(&component),
            _ => self.vapor_traces.contains(&account),
        }
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<L0KernelRun, L0KernelError> {
        use L0KernelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Network)?;
        let inlet_j = inputs.iter().try_fold(0i128, |sum, input| {
            let joules = input.flow_enthalpy_on(reference).map_err(Reference)?;
            sum.checked_add(i128::from(joules)).ok_or(Overflow)
        })?;
        let inventories: Vec<_> = inputs.iter().map(|input| input.inventory.clone()).collect();
        let feed = StreamInventory::mix(layout, &inventories).map_err(Inventory)?;
        let products = self
            .reactor
            .run(
                layout,
                &feed,
                &self.operation.mode,
                &self.operation.attributes,
            )
            .map_err(Conversion)?;
        let phase_inventory = |vapor: bool| {
            StreamInventory::new(
                layout,
                products
                    .effluent
                    .rows()
                    .iter()
                    .filter(|(component, _)| self.vapor_components.contains(*component) == vapor)
                    .map(|(&component, &amount)| (component, amount)),
                products
                    .effluent
                    .traces()
                    .iter()
                    .filter(|(account, _)| self.trace_is_vapor(**account) == vapor)
                    .map(|(&account, &amount)| (account, amount)),
            )
            .map_err(Inventory)
        };
        let phase_enthalpy = |inventory: &StreamInventory, phase| {
            self.caloric
                .evaluate(
                    layout,
                    inventory,
                    self.weights,
                    self.operation.temperature_k,
                    self.operation.pressure_pa,
                    phase,
                )
                .map(|evaluation| evaluation.enthalpy)
                .map_err(Caloric)
        };
        let enthalpy = TotalEnthalpy::sum(
            reference,
            &[
                phase_enthalpy(&phase_inventory(false)?, CaloricPhase::Liquid)?,
                phase_enthalpy(&phase_inventory(true)?, CaloricPhase::Vapor)?,
            ],
        )
        .map_err(Enthalpy)?;
        let outlet_j = i128::from(enthalpy.flow_enthalpy_on(reference).map_err(Reference)?);
        let duty_j =
            i64::try_from(outlet_j.checked_sub(inlet_j).ok_or(Overflow)?).map_err(|_| Overflow)?;
        let used =
            LimitUse::heat_duty(duty_j, self.operation.heat_duty_j).map_err(|allowed_j| {
                DutyOutsideRange {
                    required_j: duty_j,
                    allowed_j,
                }
            })?;
        let mut output = KernelOutput::transfer(vec![ProcessStream {
            inventory: products.effluent.clone(),
            enthalpy,
        }]);
        output.heat_into_unit_j = duty_j;
        output.limits.extend(used);
        output.apportionment_receipts = products.receipts.clone();
        output.reaction_extents = products.extents.clone();
        Ok(L0KernelRun { output, products })
    }
}

impl UnitKernel for L0VectorKernel<'_> {
    type Error = L0KernelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        self.evaluate_with_report(layout, inputs, opening_holdup)
            .map(|run| run.output)
    }

    fn molecular_model<'b>(&'b self, output: &'b KernelOutput) -> MolecularModel<'b> {
        MolecularModel::AttributedReactions {
            card: self.reactor.reactions(),
            extents: &output.reaction_extents,
        }
    }
}
