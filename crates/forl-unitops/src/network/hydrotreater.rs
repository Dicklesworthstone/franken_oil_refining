//! Two-inlet HDS with a characterized oil charge and an explicit gas stream, at one temperature. The bed tested against a
//! plant is [`super::published::hydrotreater`].
//!
//! The fixed oil fingerprint carries the admitted refractory-sulfur subaccounts
//! safely through gas-only recycle trials. It does not support changing oil or
//! recycling treated oil without a newly characterized adapter. Inlet hydrogen
//! partial pressure follows the actual gas composition under a declared ideal
//! gas assumption; the adapter does not model compression or gas dissolution.
//!
//! Effluent enthalpy uses the supplied fixed-composition caloric approximation:
//! declared gas species are evaluated as vapor and all remaining inventory as
//! liquid at the specified reactor temperature. A cut's mass-specific datum is
//! not a composition-sensitive formation law. The resulting bounded isothermal
//! duty is an accounting result, not qualified reaction-heat evidence.

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, KernelOutput, KernelSpec, MaterialAmount,
    MolecularModel, NetworkKernelError, ProcessHoldup, ProcessStream, Rung, StreamInventory,
    TotalEnthalpy, UnitKernel, bind_card, check_inputs,
};
use crate::hydrotreater::{
    HydrogenPolicy, HydrotreaterCard, HydrotreaterComponent, HydrotreaterConditions,
    HydrotreaterError, HydrotreaterProducts, RefractorySulfur,
};
use forl_stream::InventoryError;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HydrotreaterOperation {
    pub temperature_k: f64,
    /// Total gas pressure. Actual inlet gas mole fraction determines p(H2).
    pub pressure_pa: f64,
    pub lhsv_per_hour: f64,
    pub activity: f64,
    /// Inclusive signed heat-duty interval in joules for this accounting step.
    /// Heat into the reactor is positive; heat removed is negative.
    pub heat_duty_j: [i64; 2],
}

#[derive(Debug, PartialEq, Eq)]
pub enum HydrotreaterKernelError {
    InvalidOperation,
    SourceCardMismatch,
    DuplicateGasComponent(ComponentIx),
    GasComponentNotDefined(ComponentIx),
    MissingReactionGas(ComponentIx),
    GasComponentNotUnreacted(ComponentIx),
    UnexpectedGasComponent(ComponentIx),
    GasContainsTrace,
    OilContainsGas(ComponentIx),
    UndefinedHydrogenPartialPressure,
    EmptyMaterialEnergy {
        inlet: usize,
        joules: i64,
    },
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Hydrotreater(HydrotreaterError),
    Inventory(InventoryError),
    Caloric(CaloricError),
    Enthalpy(EnthalpyError),
}

impl HydrotreaterKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation
            | Self::SourceCardMismatch
            | Self::DuplicateGasComponent(_)
            | Self::GasComponentNotDefined(_)
            | Self::MissingReactionGas(_)
            | Self::GasComponentNotUnreacted(_) => Some(902),
            Self::UnexpectedGasComponent(_)
            | Self::GasContainsTrace
            | Self::OilContainsGas(_)
            | Self::UndefinedHydrogenPartialPressure
            | Self::DutyOutsideRange { .. } => Some(106),
            Self::EmptyMaterialEnergy { .. } => Some(103),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Enthalpy(EnthalpyError::Overflow) => Some(102),
            Self::Reference(_) | Self::Enthalpy(EnthalpyError::Reference(_)) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Hydrotreater(error) => error.refusal_code(),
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
            Self::Hydrotreater(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Network(error) => error.raised_by(),
            Self::Hydrotreater(error) => error.raised_by(),
            Self::Inventory(_) | Self::Reference(_) => "forl-stream",
            Self::Caloric(_) | Self::Enthalpy(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for HydrotreaterKernelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for HydrotreaterKernelError {}

#[derive(Debug)]
pub struct HydrotreaterKernelRun {
    pub output: KernelOutput,
    /// Includes the exact remaining refractory subaccounts. Generic material
    /// streams do not carry these; a subsequent oil reactor needs admission.
    pub products: HydrotreaterProducts,
    pub hydrogen_partial_pressure_pa: f64,
}

pub struct HydrotreaterKernel<'a> {
    spec: KernelSpec,
    reactor: HydrotreaterCard,
    refractory: RefractorySulfur,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    gas_components: BTreeSet<ComponentIx>,
    operation: HydrotreaterOperation,
    hydrogen_policy: HydrogenPolicy,
}

impl<'a> HydrotreaterKernel<'a> {
    /// Inlet 0 is the exact characterized oil inventory. Inlet 1 may change
    /// during recycle solving but contains only explicitly declared molecular
    /// gas species, with no traces or oil. H2 and H2S must both be in the roster.
    /// All other gas species must have an explicit Unreacted reactor role.
    ///
    /// The source energy and reaction cards must agree. This constructor binds
    /// every physical parameter into one derived identity and re-admits the
    /// same exact reaction columns under that identity for independent audit.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        layout: &ComponentLayout,
        source_card: EnergyCard,
        reactor: HydrotreaterCard,
        refractory: RefractorySulfur,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        gas_components: impl IntoIterator<Item = ComponentIx>,
        operation: HydrotreaterOperation,
    ) -> Result<Self, HydrotreaterKernelError> {
        Self::new_with_hydrogen_policy(
            layout,
            source_card,
            reactor,
            refractory,
            weights,
            caloric,
            gas_components,
            operation,
            HydrogenPolicy::LimitToAvailable,
        )
    }

    /// Select a shortage response explicitly. `new` uses LimitToAvailable so
    /// a supply shortage raises product sulfur instead of aborting the plant.
    /// RequireKineticConversion retains the original native reaction refusal.
    /// The selected policy is bound into the derived operation-card identity.
    #[allow(clippy::too_many_arguments)]
    pub fn new_with_hydrogen_policy(
        layout: &ComponentLayout,
        source_card: EnergyCard,
        reactor: HydrotreaterCard,
        refractory: RefractorySulfur,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        gas_components: impl IntoIterator<Item = ComponentIx>,
        operation: HydrotreaterOperation,
        hydrogen_policy: HydrogenPolicy,
    ) -> Result<Self, HydrotreaterKernelError> {
        use HydrotreaterKernelError::*;
        if source_card.unit_card() != reactor.reactions().card() {
            return Err(SourceCardMismatch);
        }
        if source_card.reference() != caloric.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source_card.reference(),
                actual: caloric.reference(),
            }));
        }
        if ![
            operation.temperature_k,
            operation.pressure_pa,
            operation.lhsv_per_hour,
        ]
        .into_iter()
        .all(|value| value.is_finite() && value > 0.0)
            || !operation.activity.is_finite()
            || !(0.0..=1.0).contains(&operation.activity)
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
        {
            return Err(InvalidOperation);
        }
        let mut gases = BTreeSet::new();
        for component in gas_components {
            if !matches!(
                layout.slots().iter().find(|(ix, _)| *ix == component),
                Some((_, ComponentKind::DefinedSpecies { .. }))
            ) {
                return Err(GasComponentNotDefined(component));
            }
            if !gases.insert(component) {
                return Err(DuplicateGasComponent(component));
            }
        }
        let stoichiometry = reactor.stoichiometry();
        for component in [stoichiometry.hydrogen, stoichiometry.hydrogen_sulfide] {
            if !gases.contains(&component) {
                return Err(MissingReactionGas(component));
            }
        }
        for &component in &gases {
            if component != stoichiometry.hydrogen
                && component != stoichiometry.hydrogen_sulfide
                && reactor.components().get(&component) != Some(&HydrotreaterComponent::Unreacted)
            {
                return Err(GasComponentNotUnreacted(component));
            }
        }
        for (&component, role) in reactor.components() {
            if *role == HydrotreaterComponent::Oil
                && !refractory.amounts_umol().contains_key(&component)
            {
                return Err(Hydrotreater(HydrotreaterError::MissingRefractorySulfur(
                    component,
                )));
            }
        }
        for &component in refractory.amounts_umol().keys() {
            if reactor.components().get(&component) != Some(&HydrotreaterComponent::Oil) {
                return Err(Hydrotreater(HydrotreaterError::UnexpectedRefractorySulfur(
                    component,
                )));
            }
        }
        let mut parameters = Encoder::new();
        parameters.field(reactor.configuration_digest().as_bytes());
        parameters.field(refractory.material_digest().as_bytes());
        parameters.field(&(refractory.amounts_umol().len() as u64).to_le_bytes());
        for (component, amount) in refractory.amounts_umol() {
            parameters.field(&component.0.to_le_bytes());
            parameters.field(&amount.to_le_bytes());
        }
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(&(gases.len() as u64).to_le_bytes());
        for component in &gases {
            parameters.field(&component.0.to_le_bytes());
        }
        for value in [
            operation.temperature_k,
            operation.pressure_pa,
            operation.lhsv_per_hour,
            operation.activity,
        ] {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        for value in operation.heat_duty_j {
            parameters.field(&value.to_le_bytes());
        }
        parameters.field(&[hydrogen_policy.tag()]);
        let card = bind_card(
            &source_card,
            "forl.network.hydrotreater-card.provisional.v2",
            &parameters.into_bytes(),
        )
        .map_err(Network)?;
        let reactor = reactor
            .rebind(layout, card.unit_card().clone())
            .map_err(Hydrotreater)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 2,
            outlet_count: 1,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            reactor,
            refractory,
            weights,
            caloric,
            gas_components: gases,
            operation,
            hydrogen_policy,
        })
    }

    /// Pin downstream quality and mass limits to the same edition and values
    /// used for HDS kinetics and enthalpy.
    pub fn weights_digest(&self) -> super::Digest32 {
        self.weights.digest()
    }

    /// Derive a trial from the fixed service template and one projected lot.
    /// Both severity and activity enter the operation identity. Always derive
    /// sibling trials from the same template, including on a repeated interval.
    pub fn at_closing_activity(
        &self,
        layout: &ComponentLayout,
        cycle: &crate::hydrotreater::catalyst::CatalystCycle,
    ) -> Result<Self, HydrotreaterKernelError> {
        let temperature_k = cycle
            .last_wabt_k()
            .ok_or(HydrotreaterKernelError::InvalidOperation)?;
        Self::new_with_hydrogen_policy(
            layout,
            self.spec.card.clone(),
            self.reactor.clone(),
            self.refractory.clone(),
            self.weights,
            self.caloric,
            self.gas_components.iter().copied(),
            HydrotreaterOperation {
                temperature_k,
                activity: cycle.activity(),
                ..self.operation
            },
            self.hydrogen_policy,
        )
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<HydrotreaterKernelRun, HydrotreaterKernelError> {
        use HydrotreaterKernelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let oil = &inputs[0];
        let gas = &inputs[1];
        if oil.inventory.digest() != self.refractory.material_digest() {
            return Err(Hydrotreater(HydrotreaterError::StaleRefractorySulfur));
        }
        for component in oil.inventory.rows().keys() {
            if self.gas_components.contains(component) {
                return Err(OilContainsGas(*component));
            }
        }
        if gas.inventory.traces().values().any(|&amount| amount != 0) {
            return Err(GasContainsTrace);
        }
        let mut gas_nmol = 0i128;
        let mut hydrogen_nmol = 0i128;
        for (&component, amount) in gas.inventory.rows() {
            if !self.gas_components.contains(&component) {
                return Err(UnexpectedGasComponent(component));
            }
            let MaterialAmount::Species { umol, carry_nmol } = amount else {
                return Err(GasComponentNotDefined(component));
            };
            let nmol = i128::from(*umol) * 1000 + i128::from(*carry_nmol);
            gas_nmol = gas_nmol.checked_add(nmol).ok_or(Overflow)?;
            if component == self.reactor.stoichiometry().hydrogen {
                hydrogen_nmol = nmol;
            }
        }
        let hydrogen_partial_pressure_pa =
            if hydrogen_nmol == 0 && self.hydrogen_policy == HydrogenPolicy::LimitToAvailable {
                // Exactly absent H2 has zero partial pressure, including an empty
                // gas inlet. No arbitrary pressure is supplied to the kinetic law.
                0.0
            } else if gas_nmol > 0 && hydrogen_nmol > 0 {
                self.operation.pressure_pa * (hydrogen_nmol as f64 / gas_nmol as f64)
            } else {
                return Err(UndefinedHydrogenPartialPressure);
            };
        if !hydrogen_partial_pressure_pa.is_finite() {
            return Err(UndefinedHydrogenPartialPressure);
        }
        let reference = self.spec.card.reference();
        let mut inlet_j = 0i128;
        for (inlet, input) in inputs.iter().enumerate() {
            let joules = input.flow_enthalpy_on(reference).map_err(Reference)?;
            let elements = input.inventory.elements(layout).map_err(Inventory)?;
            if elements.ash_ug == 0 && elements.atoms_nmol.iter().all(|n| *n == 0) && joules != 0 {
                return Err(EmptyMaterialEnergy { inlet, joules });
            }
            inlet_j = inlet_j.checked_add(i128::from(joules)).ok_or(Overflow)?;
        }
        let mixed = StreamInventory::mix(layout, &[oil.inventory.clone(), gas.inventory.clone()])
            .map_err(Inventory)?;
        let refractory = RefractorySulfur::new(
            layout,
            &mixed,
            self.refractory
                .amounts_umol()
                .iter()
                .map(|(&ix, &amount)| (ix, amount)),
        )
        .map_err(Hydrotreater)?;
        let products = self
            .reactor
            .run_with_hydrogen_policy(
                layout,
                &mixed,
                &refractory,
                self.weights,
                HydrotreaterConditions {
                    temperature_k: self.operation.temperature_k,
                    hydrogen_partial_pressure_pa,
                    lhsv_per_hour: self.operation.lhsv_per_hour,
                    activity: self.operation.activity,
                },
                self.hydrogen_policy,
            )
            .map_err(Hydrotreater)?;
        // This is a caloric accounting partition of one complete effluent,
        // not a gas/liquid equilibrium or separation calculation.
        let vapor = StreamInventory::new(
            layout,
            products
                .effluent
                .rows()
                .iter()
                .filter(|(ix, _)| self.gas_components.contains(*ix))
                .map(|(&ix, &amount)| (ix, amount)),
            [],
        )
        .map_err(Inventory)?;
        let liquid = StreamInventory::new(
            layout,
            products
                .effluent
                .rows()
                .iter()
                .filter(|(ix, _)| !self.gas_components.contains(*ix))
                .map(|(&ix, &amount)| (ix, amount)),
            products
                .effluent
                .traces()
                .iter()
                .map(|(&account, &amount)| (account, amount)),
        )
        .map_err(Inventory)?;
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
                .map(|value| value.enthalpy)
                .map_err(Caloric)
        };
        let enthalpy = TotalEnthalpy::sum(
            reference,
            &[
                phase_enthalpy(&liquid, CaloricPhase::Liquid)?,
                phase_enthalpy(&vapor, CaloricPhase::Vapor)?,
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
        output.reaction_extents = products
            .extents
            .iter()
            .map(|extent| (extent.component.0, extent.sulfur_removed))
            .collect();
        Ok(HydrotreaterKernelRun {
            output,
            products,
            hydrogen_partial_pressure_pa,
        })
    }
}

impl UnitKernel for HydrotreaterKernel<'_> {
    type Error = HydrotreaterKernelError;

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

    fn molecular_model<'a>(&'a self, output: &'a KernelOutput) -> MolecularModel<'a> {
        MolecularModel::AttributedReactions {
            card: self.reactor.reactions(),
            extents: &output.reaction_extents,
        }
    }
}
