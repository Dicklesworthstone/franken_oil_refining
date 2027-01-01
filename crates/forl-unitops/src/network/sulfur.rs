//! Molecular sulfur conversion with explicit material and heat boundaries.
//!
//! Oxidation consumes the oxygen actually present in one mixed inlet. Claus
//! conversion returns tail gas and recovered liquid sulfur as separate ports.
//! Both adapters use the native admitted reaction matrix for independent replay.
//! Their prescribed outlet states determine signed utility heat from total
//! enthalpy; no extra reaction heat, furnace fuel or oxidant is invented here.

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch, FlowEnthalpyPort,
    KernelOutput, KernelSpec, MolecularModel, NetworkKernelError, ProcessHoldup, ProcessStream,
    Rung, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use crate::oxidation::{OxidationCard, OxidationError, OxidationProducts};
use crate::sru::{ClausProducts, ClausTrainCard, SruError};
use crate::tgtu::{TgtuCard, TgtuError, TgtuProducts};
use forl_stream::StreamInventory;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OxidationOperation {
    pub temperature_k: f64,
    pub pressure_pa: f64,
    /// Inclusive signed heat into this unit, per accounting interval.
    pub heat_duty_j: [i64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClausOperation {
    pub tail_gas_temperature_k: f64,
    pub sulfur_temperature_k: f64,
    pub pressure_pa: f64,
    /// Combined stage/condenser duty at the two declared final outlet states.
    pub heat_duty_j: [i64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TgtuOperation {
    pub temperature_k: f64,
    pub pressure_pa: f64,
    /// Inclusive signed heat into this unit, per accounting interval.
    pub heat_duty_j: [i64; 2],
}

#[derive(Debug, PartialEq)]
pub enum SulfurKernelError {
    InvalidOperation,
    SourceCardMismatch,
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Oxidation(OxidationError),
    Claus(SruError),
    Tgtu(TgtuError),
    Caloric(CaloricError),
}

impl SulfurKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation | Self::SourceCardMismatch => Some(902),
            Self::DutyOutsideRange { .. } => Some(106),
            Self::Overflow => Some(102),
            Self::Reference(_) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Oxidation(error) => error.refusal_code(),
            Self::Claus(error) => error.refusal_code(),
            Self::Tgtu(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reference(_)
            | Self::Caloric(CaloricError::Reference(_))
            | Self::Caloric(CaloricError::Enthalpy(EnthalpyError::Reference(_))) => {
                Some(EnergyReferenceMismatch::SUBCASE)
            }
            Self::Network(error) => error.subcase(),
            Self::Oxidation(error) => error.subcase(),
            Self::Claus(error) => error.subcase(),
            Self::Tgtu(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reference(_) => "forl-stream",
            Self::Network(error) => error.raised_by(),
            Self::Oxidation(error) => error.raised_by(),
            Self::Claus(error) => error.raised_by(),
            Self::Tgtu(error) => error.raised_by(),
            Self::Caloric(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for SulfurKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for SulfurKernelError {}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn bind_thermal_card(
    source: &EnergyCard,
    weights: &AtomicWeights,
    caloric: &CaloricPackage,
    material_digest: super::Digest32,
    states: &[f64],
    heat_duty_j: [i64; 2],
    domain: &'static str,
) -> Result<EnergyCard, SulfurKernelError> {
    if !states.iter().copied().all(positive) || heat_duty_j[0] > heat_duty_j[1] {
        return Err(SulfurKernelError::InvalidOperation);
    }
    if source.reference() != caloric.reference() {
        return Err(SulfurKernelError::Reference(EnergyReferenceMismatch {
            expected: source.reference(),
            actual: caloric.reference(),
        }));
    }
    let mut parameters = Encoder::new();
    parameters.field(material_digest.as_bytes());
    parameters.field(weights.digest().as_bytes());
    parameters.field(&caloric.identity_bytes());
    for value in states {
        parameters.field(&value.to_bits().to_le_bytes());
    }
    for value in heat_duty_j {
        parameters.field(&value.to_le_bytes());
    }
    bind_card(source, domain, &parameters.into_bytes()).map_err(SulfurKernelError::Network)
}

fn outlet(
    layout: &ComponentLayout,
    inventory: StreamInventory,
    weights: &AtomicWeights,
    caloric: &CaloricPackage,
    temperature_k: f64,
    pressure_pa: f64,
    phase: CaloricPhase,
) -> Result<ProcessStream, SulfurKernelError> {
    let enthalpy = caloric
        .evaluate(
            layout,
            &inventory,
            weights,
            temperature_k,
            pressure_pa,
            phase,
        )
        .map_err(SulfurKernelError::Caloric)?
        .enthalpy;
    Ok(ProcessStream {
        inventory,
        enthalpy,
    })
}

fn finish_duty(
    reference: super::EnthalpyReferenceId,
    inputs: &[ProcessStream],
    output: &mut KernelOutput,
    allowed_j: [i64; 2],
) -> Result<(), SulfurKernelError> {
    let mut duty = 0_i128;
    for stream in &output.outlets {
        duty += i128::from(
            stream
                .flow_enthalpy_on(reference)
                .map_err(SulfurKernelError::Reference)?,
        );
    }
    for stream in inputs {
        duty -= i128::from(
            stream
                .flow_enthalpy_on(reference)
                .map_err(SulfurKernelError::Reference)?,
        );
    }
    let required_j = i64::try_from(duty).map_err(|_| SulfurKernelError::Overflow)?;
    let used = LimitUse::heat_duty(required_j, allowed_j).map_err(|allowed_j| {
        SulfurKernelError::DutyOutsideRange {
            required_j,
            allowed_j,
        }
    })?;
    output.heat_into_unit_j = required_j;
    output.limits.extend(used);
    Ok(())
}

#[derive(Debug)]
pub struct OxidationKernelRun {
    pub output: KernelOutput,
    pub products: OxidationProducts,
}

pub struct OxidationKernel<'a> {
    spec: KernelSpec,
    reactor: OxidationCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: OxidationOperation,
}

impl<'a> OxidationKernel<'a> {
    /// Supply a real mixed fuel/air inlet, for example from network::Mixer.
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        reactor: OxidationCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: OxidationOperation,
    ) -> Result<Self, SulfurKernelError> {
        if source.unit_card() != reactor.reactions().card() {
            return Err(SulfurKernelError::SourceCardMismatch);
        }
        let card = bind_thermal_card(
            &source,
            weights,
            caloric,
            reactor.configuration_digest(),
            &[operation.temperature_k, operation.pressure_pa],
            operation.heat_duty_j,
            "forl.network.oxidation-card.provisional.v1",
        )?;
        let reactor = reactor
            .rebind(layout, card.unit_card().clone())
            .map_err(SulfurKernelError::Oxidation)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 1,
            outlet_count: 1,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(SulfurKernelError::Network)?;
        Ok(Self {
            spec,
            reactor,
            weights,
            caloric,
            operation,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<OxidationKernelRun, SulfurKernelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)
            .map_err(SulfurKernelError::Network)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference())
            .map_err(SulfurKernelError::Network)?;
        let products = self
            .reactor
            .run(layout, &inputs[0].inventory, self.operation.temperature_k)
            .map_err(SulfurKernelError::Oxidation)?;
        let stream = outlet(
            layout,
            products.effluent.clone(),
            self.weights,
            self.caloric,
            self.operation.temperature_k,
            self.operation.pressure_pa,
            CaloricPhase::Vapor,
        )?;
        let mut output = KernelOutput::transfer(vec![stream]);
        output.reaction_extents = products.extents.to_vec();
        finish_duty(
            self.spec.card.reference(),
            inputs,
            &mut output,
            self.operation.heat_duty_j,
        )?;
        Ok(OxidationKernelRun { output, products })
    }
}

impl UnitKernel for OxidationKernel<'_> {
    type Error = SulfurKernelError;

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
        MolecularModel::Reactions {
            matrix: self.reactor.reactions(),
            extents: &output.reaction_extents,
        }
    }
}

#[derive(Debug)]
pub struct ClausKernelRun {
    pub output: KernelOutput,
    pub products: ClausProducts,
}

pub struct ClausKernel<'a> {
    spec: KernelSpec,
    train: ClausTrainCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: ClausOperation,
}

impl<'a> ClausKernel<'a> {
    /// Outlet 0 is tail gas; outlet 1 is recovered elemental sulfur (liquid).
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        train: ClausTrainCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: ClausOperation,
    ) -> Result<Self, SulfurKernelError> {
        if source.unit_card() != train.reactions().card() {
            return Err(SulfurKernelError::SourceCardMismatch);
        }
        let card = bind_thermal_card(
            &source,
            weights,
            caloric,
            train.configuration_digest(),
            &[
                operation.tail_gas_temperature_k,
                operation.sulfur_temperature_k,
                operation.pressure_pa,
            ],
            operation.heat_duty_j,
            "forl.network.claus-card.provisional.v1",
        )?;
        let train = train
            .rebind(layout, card.unit_card().clone())
            .map_err(SulfurKernelError::Claus)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 1,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(SulfurKernelError::Network)?;
        Ok(Self {
            spec,
            train,
            weights,
            caloric,
            operation,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<ClausKernelRun, SulfurKernelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)
            .map_err(SulfurKernelError::Network)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference())
            .map_err(SulfurKernelError::Network)?;
        let products = self
            .train
            .run(layout, &inputs[0].inventory)
            .map_err(SulfurKernelError::Claus)?;
        let gas = outlet(
            layout,
            products.tail_gas.clone(),
            self.weights,
            self.caloric,
            self.operation.tail_gas_temperature_k,
            self.operation.pressure_pa,
            CaloricPhase::Vapor,
        )?;
        let sulfur = outlet(
            layout,
            products.recovered_sulfur.clone(),
            self.weights,
            self.caloric,
            self.operation.sulfur_temperature_k,
            self.operation.pressure_pa,
            CaloricPhase::Liquid,
        )?;
        let mut output = KernelOutput::transfer(vec![gas, sulfur]);
        output.reaction_extents = products.extents.to_vec();
        output.apportionment_receipts = products.receipts.clone();
        finish_duty(
            self.spec.card.reference(),
            inputs,
            &mut output,
            self.operation.heat_duty_j,
        )?;
        Ok(ClausKernelRun { output, products })
    }
}

impl UnitKernel for ClausKernel<'_> {
    type Error = SulfurKernelError;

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
        MolecularModel::Reactions {
            matrix: self.train.reactions(),
            extents: &output.reaction_extents,
        }
    }
}

#[derive(Debug)]
pub struct TgtuKernelRun {
    pub output: KernelOutput,
    pub products: TgtuProducts,
}

pub struct TgtuKernel<'a> {
    spec: KernelSpec,
    reactor: TgtuCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: TgtuOperation,
}

impl<'a> TgtuKernel<'a> {
    /// Supply real tail gas and reducing hydrogen through an upstream mixer.
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        reactor: TgtuCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: TgtuOperation,
    ) -> Result<Self, SulfurKernelError> {
        if source.unit_card() != reactor.reactions().card() {
            return Err(SulfurKernelError::SourceCardMismatch);
        }
        let card = bind_thermal_card(
            &source,
            weights,
            caloric,
            reactor.configuration_digest(),
            &[operation.temperature_k, operation.pressure_pa],
            operation.heat_duty_j,
            "forl.network.tgtu-card.provisional.v1",
        )?;
        let reactor = reactor
            .rebind(layout, card.unit_card().clone())
            .map_err(SulfurKernelError::Tgtu)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 1,
            outlet_count: 1,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(SulfurKernelError::Network)?;
        Ok(Self {
            spec,
            reactor,
            weights,
            caloric,
            operation,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<TgtuKernelRun, SulfurKernelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)
            .map_err(SulfurKernelError::Network)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference())
            .map_err(SulfurKernelError::Network)?;
        let products = self
            .reactor
            .run(layout, &inputs[0].inventory, self.operation.temperature_k)
            .map_err(SulfurKernelError::Tgtu)?;
        let stream = outlet(
            layout,
            products.effluent.clone(),
            self.weights,
            self.caloric,
            self.operation.temperature_k,
            self.operation.pressure_pa,
            CaloricPhase::Vapor,
        )?;
        let mut output = KernelOutput::transfer(vec![stream]);
        output.reaction_extents = products.extents.to_vec();
        finish_duty(
            self.spec.card.reference(),
            inputs,
            &mut output,
            self.operation.heat_duty_j,
        )?;
        Ok(TgtuKernelRun { output, products })
    }
}

impl UnitKernel for TgtuKernel<'_> {
    type Error = SulfurKernelError;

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
        MolecularModel::Reactions {
            matrix: self.reactor.reactions(),
            extents: &output.reaction_extents,
        }
    }
}
