//! Gas-only PSA adapter with characterized outlet enthalpies on one reference.
//! Both streams leave at the imposed temperature and explicit pressures. The
//! signed isothermal utility duty is bounded. This pressure-independent caloric
//! approximation supplies neither compression work nor an adsorption-cycle
//! thermodynamic or kinetic model.

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch, FlowEnthalpyPort,
    KernelOutput, KernelSpec, NetworkKernelError, ProcessHoldup, ProcessStream, Rung, UnitKernel,
    bind_card, check_inputs,
};
use crate::psa::{PsaCard, PsaConditions, PsaError, PsaProducts};
use forl_stream::InventoryError;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};

#[derive(Clone, Copy, Debug)]
pub struct PsaOperation {
    pub conditions: PsaConditions,
    /// Imposed common temperature of product and tail gas.
    pub temperature_k: f64,
    /// Must not exceed feed pressure; no implicit compression is admitted.
    pub product_pressure_pa: f64,
    /// Pressure-swing blowdown: strictly below product pressure.
    pub tail_gas_pressure_pa: f64,
    /// Inclusive signed utility allowance for this inventory interval, in J.
    pub heat_duty_j: [i64; 2],
}

#[derive(Debug, PartialEq, Eq)]
pub enum PsaKernelError {
    InvalidOperation,
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    EnergyOnEmptyInlet(i64),
    Overflow,
    Reference(EnergyReferenceMismatch),
    Psa(PsaError),
    Caloric(CaloricError),
    Enthalpy(EnthalpyError),
    Network(NetworkKernelError),
}

impl PsaKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(902),
            Self::DutyOutsideRange { .. } => Some(110),
            Self::EnergyOnEmptyInlet(_) => Some(106),
            Self::Overflow | Self::Enthalpy(EnthalpyError::Overflow) => Some(102),
            Self::Reference(_) | Self::Enthalpy(EnthalpyError::Reference(_)) => Some(924),
            Self::Psa(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
            Self::Network(error) => error.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        if self.refusal_code() == Some(924) {
            return Some(EnergyReferenceMismatch::SUBCASE);
        }
        match self {
            Self::Psa(error) => error.subcase(),
            Self::Network(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Psa(error) => error.raised_by(),
            Self::Network(error) => error.raised_by(),
            Self::Reference(_) => "forl-stream",
            Self::Caloric(_) | Self::Enthalpy(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for PsaKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for PsaKernelError {}

#[derive(Debug)]
pub struct PsaKernelRun {
    pub output: KernelOutput,
    pub products: PsaProducts,
}

pub struct PsaKernel<'a> {
    spec: KernelSpec,
    card: PsaCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: PsaOperation,
}

impl<'a> PsaKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source_card: EnergyCard,
        card: PsaCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: PsaOperation,
    ) -> Result<Self, PsaKernelError> {
        use PsaKernelError::*;
        if layout.digest() != card.layout_digest() {
            return Err(Psa(PsaError::Inventory(InventoryError::LayoutMismatch)));
        }
        if source_card.reference() != caloric.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source_card.reference(),
                actual: caloric.reference(),
            }));
        }
        if ![
            operation.temperature_k,
            operation.product_pressure_pa,
            operation.tail_gas_pressure_pa,
        ]
        .into_iter()
        .all(|v| v.is_finite() && v > 0.0)
            || operation.product_pressure_pa > operation.conditions.feed_pressure_pa
            || operation.tail_gas_pressure_pa >= operation.product_pressure_pa
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
        {
            return Err(InvalidOperation);
        }
        card.recoveries(operation.conditions).map_err(Psa)?;
        let mut parameters = Encoder::new();
        parameters.field(card.configuration_digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        for value in [
            operation.temperature_k,
            operation.conditions.feed_pressure_pa,
            operation.product_pressure_pa,
            operation.tail_gas_pressure_pa,
        ] {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        parameters.field(
            &operation
                .conditions
                .requested_purity
                .numerator()
                .to_le_bytes(),
        );
        parameters.field(
            &operation
                .conditions
                .requested_purity
                .denominator()
                .to_le_bytes(),
        );
        for duty in operation.heat_duty_j {
            parameters.field(&duty.to_le_bytes());
        }
        let spec = KernelSpec {
            card: bind_card(
                &source_card,
                "forl.network.psa-card.provisional.v1",
                &parameters.into_bytes(),
            )
            .map_err(Network)?,
            rung: Rung::L1,
            inlet_count: 1,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            card,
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
    ) -> Result<PsaKernelRun, PsaKernelError> {
        use PsaKernelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let feed = &inputs[0];
        let reference = self.spec.card.reference();
        let inlet_j = feed.flow_enthalpy_on(reference).map_err(Reference)?;
        let products = self
            .card
            .run(layout, &feed.inventory, self.operation.conditions)
            .map_err(Psa)?;
        if products.feed_total_nmol == 0 && inlet_j != 0 {
            return Err(EnergyOnEmptyInlet(inlet_j));
        }
        let enthalpy = |inventory, pressure| {
            self.caloric
                .evaluate(
                    layout,
                    inventory,
                    self.weights,
                    self.operation.temperature_k,
                    pressure,
                    CaloricPhase::Vapor,
                )
                .map(|value| value.enthalpy)
                .map_err(Caloric)
        };
        let product = ProcessStream {
            inventory: products.product.clone(),
            enthalpy: enthalpy(&products.product, self.operation.product_pressure_pa)?,
        };
        let tail_gas = ProcessStream {
            inventory: products.tail_gas.clone(),
            enthalpy: enthalpy(&products.tail_gas, self.operation.tail_gas_pressure_pa)?,
        };
        let total_out = i128::from(product.flow_enthalpy_on(reference).map_err(Reference)?)
            + i128::from(tail_gas.flow_enthalpy_on(reference).map_err(Reference)?);
        let duty = i64::try_from(total_out - i128::from(inlet_j)).map_err(|_| Overflow)?;
        let used = LimitUse::heat_duty(duty, self.operation.heat_duty_j).map_err(|allowed_j| {
            DutyOutsideRange {
                required_j: duty,
                allowed_j,
            }
        })?;
        let mut output = KernelOutput::transfer(vec![product, tail_gas]);
        output.heat_into_unit_j = duty;
        output.apportionment_receipts = products.receipts.clone();
        output.limits = self
            .card
            .limits(self.operation.conditions, products.feed_total_nmol);
        output.limits.extend(used);
        Ok(PsaKernelRun { output, products })
    }
}

impl UnitKernel for PsaKernel<'_> {
    type Error = PsaKernelError;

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
