//! Two-inlet, two-outlet amine contact on the process-network contract.
//! Ports are [gas, lean solvent] -> [sweet gas, rich solvent]. The prescribed
//! state evaluates both actual product inventories on one supplied caloric
//! reference. Required signed duty is bounded explicitly; solution chemistry,
//! regenerator steam and heats of chemical absorption are not inferred. The columns tested against plants are
//! [`super::published::amine`].

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch, FlowEnthalpyPort,
    InventoryError, KernelOutput, KernelSpec, NetworkKernelError, ProcessHoldup, ProcessStream,
    Rung, UnitKernel, bind_card, check_inputs,
};
use crate::amine::{AmineCard, AmineError, AmineProducts};
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};

#[derive(Clone, Copy, Debug)]
pub struct AmineOperation {
    pub temperature_k: f64,
    pub pressure_pa: f64,
    /// Inclusive signed utility limits for this accounting interval, in J.
    pub heat_duty_j: [i64; 2],
}

#[derive(Debug, PartialEq, Eq)]
pub enum AmineKernelError {
    InvalidOperation,
    UncharacterizedOperatingPoint,
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    EmptyMaterialEnergy {
        inlet: usize,
        joules: i64,
    },
    Overflow,
    Network(NetworkKernelError),
    Amine(AmineError),
    Inventory(InventoryError),
    Reference(EnergyReferenceMismatch),
    Caloric(CaloricError),
}

impl AmineKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(902),
            Self::UncharacterizedOperatingPoint => Some(106),
            Self::DutyOutsideRange { .. } => Some(110),
            Self::EmptyMaterialEnergy { .. } => Some(103),
            Self::Overflow | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::Reference(_) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Amine(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reference(_)
            | Self::Caloric(
                CaloricError::Reference(_) | CaloricError::Enthalpy(EnthalpyError::Reference(_)),
            ) => Some(EnergyReferenceMismatch::SUBCASE),
            Self::Network(error) => error.subcase(),
            Self::Amine(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Network(error) => error.raised_by(),
            Self::Amine(error) => error.raised_by(),
            Self::Inventory(_) | Self::Reference(_) => "forl-stream",
            Self::Caloric(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for AmineKernelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for AmineKernelError {}

#[derive(Debug)]
pub struct AmineKernelRun {
    pub output: KernelOutput,
    pub products: AmineProducts,
}

pub struct AmineKernel<'a> {
    spec: KernelSpec,
    absorber: AmineCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: AmineOperation,
}

impl<'a> AmineKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        card: EnergyCard,
        absorber: AmineCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: AmineOperation,
    ) -> Result<Self, AmineKernelError> {
        if layout.digest() != absorber.layout_digest() {
            return Err(AmineKernelError::Amine(AmineError::LayoutMismatch));
        }
        if !operation.temperature_k.is_finite()
            || operation.temperature_k <= 0.0
            || !operation.pressure_pa.is_finite()
            || operation.pressure_pa <= 0.0
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
        {
            return Err(AmineKernelError::InvalidOperation);
        }
        if absorber.operating_point() != (operation.temperature_k, operation.pressure_pa) {
            return Err(AmineKernelError::UncharacterizedOperatingPoint);
        }
        if card.reference() != caloric.reference() {
            return Err(AmineKernelError::Reference(EnergyReferenceMismatch {
                expected: card.reference(),
                actual: caloric.reference(),
            }));
        }
        let mut bytes = Encoder::new();
        bytes.field(absorber.configuration_digest().as_bytes());
        bytes.field(weights.digest().as_bytes());
        bytes.field(&caloric.identity_bytes());
        bytes.field(&operation.temperature_k.to_bits().to_le_bytes());
        bytes.field(&operation.pressure_pa.to_bits().to_le_bytes());
        for duty in operation.heat_duty_j {
            bytes.field(&duty.to_le_bytes());
        }
        let spec = KernelSpec {
            card: bind_card(
                &card,
                "forl.network.amine-card.provisional.v1",
                &bytes.into_bytes(),
            )
            .map_err(AmineKernelError::Network)?,
            rung: Rung::L1,
            inlet_count: 2,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(AmineKernelError::Network)?;
        Ok(Self {
            spec,
            absorber,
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
    ) -> Result<AmineKernelRun, AmineKernelError> {
        use AmineKernelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let mut inlet_j = 0i128;
        for (inlet, stream) in inputs.iter().enumerate() {
            let joules = stream
                .flow_enthalpy_on(self.spec.card.reference())
                .map_err(Reference)?;
            let elements = stream.inventory.elements(layout).map_err(Inventory)?;
            if elements.ash_ug == 0 && elements.atoms_nmol.iter().all(|n| *n == 0) && joules != 0 {
                return Err(EmptyMaterialEnergy { inlet, joules });
            }
            inlet_j = inlet_j.checked_add(i128::from(joules)).ok_or(Overflow)?;
        }
        let products = self
            .absorber
            .run(layout, &inputs[0].inventory, &inputs[1].inventory)
            .map_err(Amine)?;
        let sweet_enthalpy = self
            .caloric
            .evaluate(
                layout,
                &products.sweet_gas,
                self.weights,
                self.operation.temperature_k,
                self.operation.pressure_pa,
                CaloricPhase::Vapor,
            )
            .map_err(Caloric)?
            .enthalpy;
        let rich_enthalpy = self
            .caloric
            .evaluate(
                layout,
                &products.rich_solvent,
                self.weights,
                self.operation.temperature_k,
                self.operation.pressure_pa,
                CaloricPhase::Liquid,
            )
            .map_err(Caloric)?
            .enthalpy;
        let outlet_j = i128::from(
            sweet_enthalpy
                .flow_enthalpy_on(self.spec.card.reference())
                .map_err(Reference)?,
        )
        .checked_add(i128::from(
            rich_enthalpy
                .flow_enthalpy_on(self.spec.card.reference())
                .map_err(Reference)?,
        ))
        .ok_or(Overflow)?;
        let required_j =
            i64::try_from(outlet_j.checked_sub(inlet_j).ok_or(Overflow)?).map_err(|_| Overflow)?;
        let used =
            LimitUse::heat_duty(required_j, self.operation.heat_duty_j).map_err(|allowed_j| {
                DutyOutsideRange {
                    required_j,
                    allowed_j,
                }
            })?;
        let mut output = KernelOutput::transfer(vec![
            ProcessStream {
                inventory: products.sweet_gas.clone(),
                enthalpy: sweet_enthalpy,
            },
            ProcessStream {
                inventory: products.rich_solvent.clone(),
                enthalpy: rich_enthalpy,
            },
        ]);
        output.heat_into_unit_j = required_j;
        output.limits.extend(used);
        output.apportionment_receipts = products.receipts.clone();
        Ok(AmineKernelRun { output, products })
    }
}

impl UnitKernel for AmineKernel<'_> {
    type Error = AmineKernelError;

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
