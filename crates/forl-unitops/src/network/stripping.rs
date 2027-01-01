//! Steam-driven sour-water stripping and amine regeneration with explicit ports.
//!
//! Inlets are [liquid feed, actual stripping steam]; outlets are [treated liquid,
//! wet acid gas]. The material cards specify the phase routing. Both products'
//! actual caloric states determine signed utility heat on one common reference.
//! This adapter supplies no unrecorded steam, acid sink or latent-heat credit.

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentLayout, Digest32, Encoder, EnergyCard, EnergyReferenceMismatch,
    FlowEnthalpyPort, KernelOutput, KernelSpec, NetworkKernelError, ProcessHoldup, ProcessStream,
    Rung, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use crate::amine_regenerator::{
    AmineRegeneratorCard, AmineRegeneratorError, AmineRegeneratorProducts,
};
use crate::sws::{SwsCard, SwsError, SwsProducts};
use forl_stream::StreamInventory;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrippingOperation {
    pub temperature_k: f64,
    pub pressure_pa: f64,
    /// Inclusive signed utility heat into the whole unit, per accounting interval.
    pub heat_duty_j: [i64; 2],
}

#[derive(Debug, PartialEq)]
pub enum StrippingKernelError {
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
    Sws(SwsError),
    Regenerator(AmineRegeneratorError),
    Caloric(CaloricError),
}

impl StrippingKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation | Self::LayoutMismatch => Some(902),
            Self::UncharacterizedOperatingPoint | Self::DutyOutsideRange { .. } => Some(106),
            Self::Overflow => Some(102),
            Self::Reference(_) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Sws(error) => error.refusal_code(),
            Self::Regenerator(error) => error.refusal_code(),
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
            Self::Sws(error) => error.subcase(),
            Self::Regenerator(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reference(_) => "forl-stream",
            Self::Network(error) => error.raised_by(),
            Self::Sws(error) => error.raised_by(),
            Self::Regenerator(error) => error.raised_by(),
            Self::Caloric(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for StrippingKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for StrippingKernelError {}

struct StrippingThermal<'a> {
    spec: KernelSpec,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: StrippingOperation,
}

impl<'a> StrippingThermal<'a> {
    fn new(
        source: EnergyCard,
        material_digest: Digest32,
        material_point: (f64, f64),
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: StrippingOperation,
        domain: &'static str,
    ) -> Result<Self, StrippingKernelError> {
        if !operation.temperature_k.is_finite()
            || operation.temperature_k <= 0.0
            || !operation.pressure_pa.is_finite()
            || operation.pressure_pa <= 0.0
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
        {
            return Err(StrippingKernelError::InvalidOperation);
        }
        if material_point != (operation.temperature_k, operation.pressure_pa) {
            return Err(StrippingKernelError::UncharacterizedOperatingPoint);
        }
        if source.reference() != caloric.reference() {
            return Err(StrippingKernelError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let mut bytes = Encoder::new();
        bytes.field(material_digest.as_bytes());
        bytes.field(weights.digest().as_bytes());
        bytes.field(&caloric.identity_bytes());
        bytes.field(&operation.temperature_k.to_bits().to_le_bytes());
        bytes.field(&operation.pressure_pa.to_bits().to_le_bytes());
        for duty in operation.heat_duty_j {
            bytes.field(&duty.to_le_bytes());
        }
        let spec = KernelSpec {
            card: bind_card(&source, domain, &bytes.into_bytes())
                .map_err(StrippingKernelError::Network)?,
            rung: Rung::L1,
            inlet_count: 2,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(StrippingKernelError::Network)?;
        Ok(Self {
            spec,
            weights,
            caloric,
            operation,
        })
    }

    fn check(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<(), StrippingKernelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)
            .map_err(StrippingKernelError::Network)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference())
            .map_err(StrippingKernelError::Network)
    }

    fn finish(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        liquid: StreamInventory,
        gas: StreamInventory,
    ) -> Result<KernelOutput, StrippingKernelError> {
        let mut outlets = Vec::with_capacity(2);
        let mut duty = 0_i128;
        for (inventory, phase) in [(liquid, CaloricPhase::Liquid), (gas, CaloricPhase::Vapor)] {
            let enthalpy = self
                .caloric
                .evaluate(
                    layout,
                    &inventory,
                    self.weights,
                    self.operation.temperature_k,
                    self.operation.pressure_pa,
                    phase,
                )
                .map_err(StrippingKernelError::Caloric)?
                .enthalpy;
            duty += i128::from(
                enthalpy
                    .flow_enthalpy_on(self.spec.card.reference())
                    .map_err(StrippingKernelError::Reference)?,
            );
            outlets.push(ProcessStream {
                inventory,
                enthalpy,
            });
        }
        for inlet in inputs {
            duty -= i128::from(
                inlet
                    .flow_enthalpy_on(self.spec.card.reference())
                    .map_err(StrippingKernelError::Reference)?,
            );
        }
        let required_j = i64::try_from(duty).map_err(|_| StrippingKernelError::Overflow)?;
        let used =
            LimitUse::heat_duty(required_j, self.operation.heat_duty_j).map_err(|allowed_j| {
                StrippingKernelError::DutyOutsideRange {
                    required_j,
                    allowed_j,
                }
            })?;
        let mut output = KernelOutput::transfer(outlets);
        output.heat_into_unit_j = required_j;
        output.limits.extend(used);
        Ok(output)
    }
}

#[derive(Debug)]
pub struct SwsKernelRun {
    pub output: KernelOutput,
    pub products: SwsProducts,
}

pub struct SwsKernel<'a> {
    thermal: StrippingThermal<'a>,
    stripper: SwsCard,
}

impl<'a> SwsKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        stripper: SwsCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: StrippingOperation,
    ) -> Result<Self, StrippingKernelError> {
        if layout.digest() != stripper.layout_digest() {
            return Err(StrippingKernelError::LayoutMismatch);
        }
        let thermal = StrippingThermal::new(
            source,
            stripper.configuration_digest(),
            stripper.operating_point(),
            weights,
            caloric,
            operation,
            "forl.network.sws-card.provisional.v1",
        )?;
        Ok(Self { thermal, stripper })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<SwsKernelRun, StrippingKernelError> {
        self.thermal.check(layout, inputs, opening_holdup)?;
        let products = self
            .stripper
            .run(layout, &inputs[0].inventory, &inputs[1].inventory)
            .map_err(StrippingKernelError::Sws)?;
        let mut output = self.thermal.finish(
            layout,
            inputs,
            products.stripped_water.clone(),
            products.acid_gas.clone(),
        )?;
        output.apportionment_receipts = products.receipts.clone();
        Ok(SwsKernelRun { output, products })
    }
}

impl UnitKernel for SwsKernel<'_> {
    type Error = StrippingKernelError;

    fn spec(&self) -> &KernelSpec {
        &self.thermal.spec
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

#[derive(Debug)]
pub struct AmineRegeneratorKernelRun {
    pub output: KernelOutput,
    pub products: AmineRegeneratorProducts,
}

pub struct AmineRegeneratorKernel<'a> {
    thermal: StrippingThermal<'a>,
    regenerator: AmineRegeneratorCard,
}

impl<'a> AmineRegeneratorKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        regenerator: AmineRegeneratorCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: StrippingOperation,
    ) -> Result<Self, StrippingKernelError> {
        if layout.digest() != regenerator.layout_digest() {
            return Err(StrippingKernelError::LayoutMismatch);
        }
        let thermal = StrippingThermal::new(
            source,
            regenerator.configuration_digest(),
            regenerator.operating_point(),
            weights,
            caloric,
            operation,
            "forl.network.amine-regenerator-card.provisional.v1",
        )?;
        Ok(Self {
            thermal,
            regenerator,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<AmineRegeneratorKernelRun, StrippingKernelError> {
        self.thermal.check(layout, inputs, opening_holdup)?;
        let products = self
            .regenerator
            .run(layout, &inputs[0].inventory, &inputs[1].inventory)
            .map_err(StrippingKernelError::Regenerator)?;
        let mut output = self.thermal.finish(
            layout,
            inputs,
            products.lean_solvent.clone(),
            products.acid_gas.clone(),
        )?;
        output.apportionment_receipts = products.receipts.clone();
        Ok(AmineRegeneratorKernelRun { output, products })
    }
}

impl UnitKernel for AmineRegeneratorKernel<'_> {
    type Error = StrippingKernelError;

    fn spec(&self) -> &KernelSpec {
        &self.thermal.spec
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
