//! Wastewater treatment with actual inlet and three complete outlet inventories.
//!
//! The native card supplies physical recoveries, not biological reactions.
//! All three products have explicit caloric states at the characterized point.
//! Their outlet-minus-inlet total enthalpy is the signed utility duty; a missing
//! caloric account, foreign datum or duty outside the declared band refuses.

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch, FlowEnthalpyPort,
    KernelOutput, KernelSpec, NetworkKernelError, ProcessHoldup, ProcessStream, Rung, UnitKernel,
    bind_card, check_flow_inlets, check_inputs,
};
use crate::wastewater::{WastewaterCard, WastewaterError, WastewaterProducts};
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};

/// Prescribed product state. The native recovery characterization must be for
/// exactly this point; the adapter never extrapolates separation performance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WastewaterOperation {
    pub temperature_k: f64,
    pub pressure_pa: f64,
    /// Inclusive signed heat into the treatment control volume, in joules over
    /// the same accounting interval as the native material capacity.
    pub heat_duty_j: [i64; 2],
}

#[derive(Debug, PartialEq)]
pub enum WastewaterKernelError {
    InvalidOperation,
    LayoutMismatch,
    UncharacterizedOperatingPoint,
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Treatment(WastewaterError),
    Caloric(CaloricError),
}

impl WastewaterKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation | Self::LayoutMismatch => Some(902),
            Self::UncharacterizedOperatingPoint | Self::DutyOutsideRange { .. } => Some(106),
            Self::Overflow => Some(102),
            Self::Reference(_) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Treatment(error) => error.refusal_code(),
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
            Self::Treatment(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reference(_) => "forl-stream",
            Self::Network(error) => error.raised_by(),
            Self::Treatment(error) => error.raised_by(),
            Self::Caloric(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for WastewaterKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for WastewaterKernelError {}

#[derive(Debug)]
pub struct WastewaterKernelRun {
    pub output: KernelOutput,
    pub products: WastewaterProducts,
}

pub struct WastewaterKernel<'a> {
    spec: KernelSpec,
    treatment: WastewaterCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: WastewaterOperation,
}

impl<'a> WastewaterKernel<'a> {
    /// All declared inlets are actual wastewater sources. Outlets are ordered
    /// [effluent, recovered oil, treatment residue], including empty products.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        treatment: WastewaterCard,
        inlet_count: usize,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: WastewaterOperation,
    ) -> Result<Self, WastewaterKernelError> {
        use WastewaterKernelError::*;
        if inlet_count == 0
            || !operation.temperature_k.is_finite()
            || operation.temperature_k <= 0.0
            || !operation.pressure_pa.is_finite()
            || operation.pressure_pa <= 0.0
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
        {
            return Err(InvalidOperation);
        }
        if layout.digest() != treatment.layout_digest() {
            return Err(LayoutMismatch);
        }
        if weights.digest() != treatment.weights_digest() {
            return Err(Treatment(WastewaterError::WeightEditionMismatch));
        }
        if treatment.operating_point() != (operation.temperature_k, operation.pressure_pa) {
            return Err(UncharacterizedOperatingPoint);
        }
        if source.reference() != caloric.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let count = u64::try_from(inlet_count).map_err(|_| InvalidOperation)?;
        let mut bytes = Encoder::new();
        bytes.field(treatment.configuration_digest().as_bytes());
        bytes.field(&count.to_le_bytes());
        bytes.field(weights.digest().as_bytes());
        bytes.field(&caloric.identity_bytes());
        bytes.field(&operation.temperature_k.to_bits().to_le_bytes());
        bytes.field(&operation.pressure_pa.to_bits().to_le_bytes());
        for duty in operation.heat_duty_j {
            bytes.field(&duty.to_le_bytes());
        }
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.wastewater-card.provisional.v1",
                &bytes.into_bytes(),
            )
            .map_err(Network)?,
            rung: Rung::L1,
            inlet_count,
            outlet_count: 3,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            treatment,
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
    ) -> Result<WastewaterKernelRun, WastewaterKernelError> {
        use WastewaterKernelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference()).map_err(Network)?;
        let feeds: Vec<_> = inputs
            .iter()
            .map(|stream| stream.inventory.clone())
            .collect();
        let products = self
            .treatment
            .run(layout, self.weights, &feeds)
            .map_err(Treatment)?;
        let mut outlets = Vec::with_capacity(3);
        let mut duty = 0_i128;
        for inventory in [
            products.effluent.clone(),
            products.recovered_oil.clone(),
            products.treatment_residue.clone(),
        ] {
            let enthalpy = self
                .caloric
                .evaluate(
                    layout,
                    &inventory,
                    self.weights,
                    self.operation.temperature_k,
                    self.operation.pressure_pa,
                    CaloricPhase::Liquid,
                )
                .map_err(Caloric)?
                .enthalpy;
            duty = duty
                .checked_add(i128::from(
                    enthalpy
                        .flow_enthalpy_on(self.spec.card.reference())
                        .map_err(Reference)?,
                ))
                .ok_or(Overflow)?;
            outlets.push(ProcessStream {
                inventory,
                enthalpy,
            });
        }
        for inlet in inputs {
            duty = duty
                .checked_sub(i128::from(
                    inlet
                        .flow_enthalpy_on(self.spec.card.reference())
                        .map_err(Reference)?,
                ))
                .ok_or(Overflow)?;
        }
        let required_j = i64::try_from(duty).map_err(|_| Overflow)?;
        let used =
            LimitUse::heat_duty(required_j, self.operation.heat_duty_j).map_err(|allowed_j| {
                DutyOutsideRange {
                    required_j,
                    allowed_j,
                }
            })?;
        let mut output = KernelOutput::transfer(outlets);
        output.heat_into_unit_j = required_j;
        output.limits.extend(used);
        output.apportionment_receipts = products.receipts.clone();
        Ok(WastewaterKernelRun { output, products })
    }
}

impl UnitKernel for WastewaterKernel<'_> {
    type Error = WastewaterKernelError;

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
}
