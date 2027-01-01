//! First-order hydrodenitrogenation of one mixed stream, e.g. the actual
//! outlet of an upstream HDS bed. There is no implicit hydrogen makeup.
//! Every admitted molecular species is gaseous; all attributed cuts and
//! traces are liquid. This fixes the ideal gas pressure basis and the
//! caloric partition without claiming equilibrium, dissolution or a flash.
//! The single mixed effluent still requires a downstream separator.

pub use super::hydrotreater::HydrotreaterOperation as HdnOperation;
use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, KernelOutput, KernelSpec, MaterialAmount,
    MolecularModel, NetworkKernelError, ProcessHoldup, ProcessStream, Rung, StreamInventory,
    TotalEnthalpy, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use crate::hydrodenitrogenation::{HdnCard, HdnError, HdnProducts};
use crate::hydrotreater::{HydrotreaterComponent, HydrotreaterConditions};
use forl_stream::InventoryError;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};
use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub enum HdnKernelError {
    InvalidOperation,
    SourceCardMismatch,
    DuplicateGas(ComponentIx),
    MissingGas(ComponentIx),
    InvalidGas(ComponentIx),
    UndefinedHydrogenPartialPressure,
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Hdn(HdnError),
    Inventory(InventoryError),
    Caloric(CaloricError),
    Enthalpy(EnthalpyError),
}

impl HdnKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation
            | Self::SourceCardMismatch
            | Self::DuplicateGas(_)
            | Self::MissingGas(_)
            | Self::InvalidGas(_) => Some(902),
            Self::UndefinedHydrogenPartialPressure | Self::DutyOutsideRange { .. } => Some(106),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Caloric(CaloricError::Inventory(InventoryError::Overflow))
            | Self::Enthalpy(EnthalpyError::Overflow) => Some(102),
            Self::Reference(_) | Self::Enthalpy(EnthalpyError::Reference(_)) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Hdn(error) => error.refusal_code(),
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
            Self::Hdn(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Network(error) => error.raised_by(),
            Self::Hdn(error) => error.raised_by(),
            Self::Inventory(_) | Self::Caloric(CaloricError::Inventory(_)) | Self::Reference(_) => {
                "forl-stream"
            }
            Self::Caloric(_) | Self::Enthalpy(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for HdnKernelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for HdnKernelError {}

#[derive(Debug)]
pub struct HdnKernelRun {
    pub output: KernelOutput,
    pub products: HdnProducts,
    pub hydrogen_partial_pressure_pa: f64,
}

pub struct HdnKernel<'a> {
    spec: KernelSpec,
    reactor: HdnCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: HdnOperation,
}

impl<'a> HdnKernel<'a> {
    /// Require the complete gas roster at admission, even for an initially
    /// empty ammonia or hydrogen account. Omitting H2S or a diluent from a
    /// mixed feed would otherwise artificially increase hydrogen pressure.
    pub fn new(
        layout: &ComponentLayout,
        source_card: EnergyCard,
        reactor: HdnCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        gas_components: impl IntoIterator<Item = ComponentIx>,
        operation: HdnOperation,
    ) -> Result<Self, HdnKernelError> {
        use HdnKernelError::*;
        if source_card.unit_card() != reactor.reactions().card() {
            return Err(SourceCardMismatch);
        }
        if source_card.reference() != caloric.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source_card.reference(),
                actual: caloric.reference(),
            }));
        }
        let conditions = [
            operation.temperature_k,
            operation.pressure_pa,
            operation.lhsv_per_hour,
        ];
        if !conditions.into_iter().all(|v| v.is_finite() && v > 0.0)
            || !(0.0..=1.0).contains(&operation.activity)
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
        {
            return Err(InvalidOperation);
        }
        let stoich = reactor.stoichiometry();
        let required = [stoich.hydrogen, stoich.ammonia];
        let mut gases = BTreeSet::new();
        for ix in gas_components {
            if layout.bind_species(ix).is_err()
                || (!required.contains(&ix)
                    && reactor.components().get(&ix) != Some(&HydrotreaterComponent::Unreacted))
            {
                return Err(InvalidGas(ix));
            }
            if !gases.insert(ix) {
                return Err(DuplicateGas(ix));
            }
        }
        for (ix, kind) in layout.slots() {
            if matches!(kind, ComponentKind::DefinedSpecies { .. })
                && (required.contains(ix) || reactor.components().contains_key(ix))
                && !gases.contains(ix)
            {
                return Err(MissingGas(*ix));
            }
        }
        let mut parameters = Encoder::new();
        parameters.field(reactor.reactions().digest().as_bytes());
        parameters.field(reactor.configuration_digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(&(gases.len() as u64).to_le_bytes());
        for ix in gases {
            parameters.field(&ix.0.to_le_bytes());
        }
        for value in conditions.into_iter().chain([operation.activity]) {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        for value in operation.heat_duty_j {
            parameters.field(&value.to_le_bytes());
        }
        let card = bind_card(
            &source_card,
            "forl.network.hdn-card.provisional.v1",
            &parameters.into_bytes(),
        )
        .map_err(Network)?;
        let reactor = reactor
            .rebind(layout, card.unit_card().clone())
            .map_err(Hdn)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 1,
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
            operation,
        })
    }

    fn hydrogen_pressure(&self, inlet: &StreamInventory) -> Result<f64, HdnKernelError> {
        let mut hydrogen = 0i128;
        let mut total = 0i128;
        for (&ix, &amount) in inlet.rows() {
            if let MaterialAmount::Species { umol, carry_nmol } = amount {
                let nmol = i128::from(umol) * 1000 + i128::from(carry_nmol);
                total = total.checked_add(nmol).ok_or(HdnKernelError::Overflow)?;
                if ix == self.reactor.stoichiometry().hydrogen {
                    hydrogen = nmol;
                }
            }
        }
        if hydrogen == 0 {
            // Includes complete consumption of the available H2 by the HDS bed.
            return Ok(0.0);
        }
        let pressure = self.operation.pressure_pa * (hydrogen as f64 / total as f64);
        if !(pressure.is_finite() && pressure > 0.0) {
            return Err(HdnKernelError::UndefinedHydrogenPartialPressure);
        }
        Ok(pressure)
    }

    fn effluent_enthalpy(
        &self,
        layout: &ComponentLayout,
        effluent: &StreamInventory,
    ) -> Result<TotalEnthalpy, HdnKernelError> {
        use HdnKernelError::*;
        let (gas, oil): (Vec<_>, Vec<_>) = effluent
            .rows()
            .iter()
            .map(|(&ix, &amount)| (ix, amount))
            .partition(|(_, amount)| matches!(amount, MaterialAmount::Species { .. }));
        let vapor = StreamInventory::new(layout, gas, []).map_err(Inventory)?;
        let liquid = StreamInventory::new(
            layout,
            oil,
            effluent.traces().iter().map(|(&ix, &amount)| (ix, amount)),
        )
        .map_err(Inventory)?;
        let evaluate = |inventory: &StreamInventory, phase| {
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
        TotalEnthalpy::sum(
            self.spec.card.reference(),
            &[
                evaluate(&liquid, CaloricPhase::Liquid)?,
                evaluate(&vapor, CaloricPhase::Vapor)?,
            ],
        )
        .map_err(Enthalpy)
    }

    /// Report the actual H2-limited chemistry and signed isothermal duty.
    /// The duty uses the supplied mass-specific caloric cards, with no
    /// separately added reaction-heat term or implied heat qualification.
    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<HdnKernelRun, HdnKernelError> {
        use HdnKernelError::*;
        let reference = self.spec.card.reference();
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        check_flow_inlets(layout, inputs, reference).map_err(Network)?;
        let inlet = &inputs[0];
        let hydrogen_partial_pressure_pa = self.hydrogen_pressure(&inlet.inventory)?;
        let products = self
            .reactor
            .run(
                layout,
                &inlet.inventory,
                self.weights,
                HydrotreaterConditions {
                    temperature_k: self.operation.temperature_k,
                    hydrogen_partial_pressure_pa,
                    lhsv_per_hour: self.operation.lhsv_per_hour,
                    activity: self.operation.activity,
                },
            )
            .map_err(Hdn)?;
        let enthalpy = self.effluent_enthalpy(layout, &products.effluent)?;
        let duty = enthalpy
            .flow_enthalpy_on(reference)
            .map_err(Reference)?
            .checked_sub(inlet.flow_enthalpy_on(reference).map_err(Reference)?)
            .ok_or(Overflow)?;
        let used = LimitUse::heat_duty(duty, self.operation.heat_duty_j).map_err(|allowed_j| {
            DutyOutsideRange {
                required_j: duty,
                allowed_j,
            }
        })?;
        let mut output = KernelOutput::transfer(vec![ProcessStream {
            inventory: products.effluent.clone(),
            enthalpy,
        }]);
        output.heat_into_unit_j = duty;
        output.limits.extend(used);
        output.apportionment_receipts = products.receipts.clone();
        output.reaction_extents = products.reaction_extents.clone();
        Ok(HdnKernelRun {
            output,
            products,
            hydrogen_partial_pressure_pa,
        })
    }
}

impl UnitKernel for HdnKernel<'_> {
    type Error = HdnKernelError;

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
