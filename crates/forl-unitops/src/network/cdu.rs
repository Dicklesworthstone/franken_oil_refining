//! Seven-cut CDU transfer with caloric states on the actual material products.
//!
//! Recoveries are a declared L0 operating point. This adapter does not solve a
//! column or infer phase equilibrium. Every draw has its own declared phase,
//! temperature and pressure on one common caloric reference; its energy is
//! evaluated after native integer apportionment. The required signed utility
//! duty is bounded explicitly and must pass the caller's independent audit.

use super::{
    AtomicWeights, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch, FlowEnthalpyPort,
    InventoryError, KernelOutput, KernelSpec, NetworkKernelError, ProcessHoldup, ProcessStream,
    Rung, StreamInventory, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use crate::cdu::{CutCard, CutError, Draw};
use forl_balance::ApportionmentError;
use forl_stream::SplitError;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricEvaluation, CaloricPackage, CaloricPhase};

/// One characterized product state. Array positions always follow `Draw::ALL`.
#[derive(Clone, Copy, Debug)]
pub struct CutOutletState {
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub phase: CaloricPhase,
}

#[derive(Clone, Copy, Debug)]
pub struct CduOperation {
    pub outlets: [CutOutletState; 7],
    /// Inclusive [minimum, maximum] heat into the unit for this interval, J.
    /// Negative values represent cooling. This is a duty bound, not a setpoint.
    pub heat_duty_j: [i64; 2],
}

#[derive(Debug)]
pub struct CduReport {
    /// Wider sums allow valid individual ports whose aggregate exceeds i64.
    pub inlet_enthalpy_j: i128,
    pub outlet_enthalpy_j: i128,
    pub required_heat_j: i64,
    /// Actual product evaluations, including each port's quantization residual.
    pub outlet_caloric: [CaloricEvaluation; 7],
}

#[derive(Debug)]
pub struct CduKernelRun {
    pub output: KernelOutput,
    pub report: CduReport,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CduKernelError {
    InvalidOperation,
    SourceCardKind,
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Cut(CutError),
    Inventory(InventoryError),
    Caloric(CaloricError),
}

impl CduKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation | Self::SourceCardKind => Some(902),
            Self::DutyOutsideRange { .. } => Some(110),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Cut(CutError::Inventory(InventoryError::Overflow))
            | Self::Cut(CutError::Split(
                SplitError::Apportionment(_) | SplitError::Overflow | SplitError::InvalidAllocation,
            )) => Some(102),
            Self::Reference(_) => Some(EnergyReferenceMismatch::CODE),
            Self::Network(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
            _ => None,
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
            Self::Cut(CutError::Split(SplitError::Apportionment(_))) => {
                Some(ApportionmentError::SUBCASE)
            }
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Network(error) => error.raised_by(),
            Self::Reference(_) | Self::Inventory(_) => "forl-stream",
            Self::Cut(CutError::Split(SplitError::Apportionment(_))) => {
                ApportionmentError::RAISED_BY
            }
            Self::Cut(CutError::Inventory(_) | CutError::Split(_)) => "forl-stream",
            Self::Caloric(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for CduKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for CduKernelError {}

/// Nonreactive L0 adapter with seven physical outlets and no hidden material
/// sinks or holdups. All inlet enthalpies and all product states share the
/// supplied caloric reference. The derived card pins every numerical setting.
pub struct CduKernel<'a> {
    spec: KernelSpec,
    cut: CutCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: CduOperation,
}

impl<'a> CduKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        cut: CutCard,
        inlet_count: usize,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: CduOperation,
    ) -> Result<Self, CduKernelError> {
        if inlet_count == 0
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
            || operation.outlets.iter().any(|state| {
                !state.temperature_k.is_finite()
                    || state.temperature_k <= 0.0
                    || !state.pressure_pa.is_finite()
                    || state.pressure_pa <= 0.0
            })
        {
            return Err(CduKernelError::InvalidOperation);
        }
        if source.unit_card().id.as_str().split(':').nth(1) != Some("cdu") {
            return Err(CduKernelError::SourceCardKind);
        }
        if cut.layout_digest() != layout.digest() {
            return Err(CduKernelError::Inventory(InventoryError::LayoutMismatch));
        }
        if source.reference() != caloric.reference() {
            return Err(CduKernelError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let inlet_count_u64 = u64::try_from(inlet_count).map_err(|_| CduKernelError::Overflow)?;
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(cut.configuration_digest().as_bytes());
        parameters.field(&inlet_count_u64.to_le_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        for state in operation.outlets {
            parameters.field(&state.temperature_k.to_bits().to_le_bytes());
            parameters.field(&state.pressure_pa.to_bits().to_le_bytes());
            parameters.field(&[match state.phase {
                CaloricPhase::Liquid => 0,
                CaloricPhase::Vapor => 1,
            }]);
        }
        for bound in operation.heat_duty_j {
            parameters.field(&bound.to_le_bytes());
        }
        let card = bind_card(
            &source,
            "forl.network.cdu.provisional.v1",
            &parameters.into_bytes(),
        )
        .map_err(CduKernelError::Network)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L0,
            inlet_count,
            outlet_count: Draw::ALL.len(),
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(CduKernelError::Network)?;
        Ok(Self {
            spec,
            cut,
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
    ) -> Result<CduKernelRun, CduKernelError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)
            .map_err(CduKernelError::Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(CduKernelError::Network)?;
        let mut inlet_enthalpy_j = 0i128;
        for input in inputs {
            let enthalpy = input
                .flow_enthalpy_on(reference)
                .map_err(CduKernelError::Reference)?;
            inlet_enthalpy_j = inlet_enthalpy_j
                .checked_add(i128::from(enthalpy))
                .ok_or(CduKernelError::Overflow)?;
        }
        let materials: Vec<_> = inputs.iter().map(|input| input.inventory.clone()).collect();
        let mixed = StreamInventory::mix(layout, &materials).map_err(CduKernelError::Inventory)?;
        let products = self.cut.run(layout, &mixed).map_err(CduKernelError::Cut)?;
        let mut outlets = Vec::with_capacity(Draw::ALL.len());
        let mut evaluations = Vec::with_capacity(Draw::ALL.len());
        let mut outlet_enthalpy_j = 0i128;
        for (inventory, state) in products.streams.into_iter().zip(self.operation.outlets) {
            let evaluation = self
                .caloric
                .evaluate(
                    layout,
                    &inventory,
                    self.weights,
                    state.temperature_k,
                    state.pressure_pa,
                    state.phase,
                )
                .map_err(CduKernelError::Caloric)?;
            let enthalpy = evaluation
                .enthalpy
                .flow_enthalpy_on(reference)
                .map_err(CduKernelError::Reference)?;
            outlet_enthalpy_j = outlet_enthalpy_j
                .checked_add(i128::from(enthalpy))
                .ok_or(CduKernelError::Overflow)?;
            outlets.push(ProcessStream {
                inventory,
                enthalpy: evaluation.enthalpy.clone(),
            });
            evaluations.push(evaluation);
        }
        let required_heat_j = i64::try_from(
            outlet_enthalpy_j
                .checked_sub(inlet_enthalpy_j)
                .ok_or(CduKernelError::Overflow)?,
        )
        .map_err(|_| CduKernelError::Overflow)?;
        if !(self.operation.heat_duty_j[0]..=self.operation.heat_duty_j[1])
            .contains(&required_heat_j)
        {
            return Err(CduKernelError::DutyOutsideRange {
                required_j: required_heat_j,
                allowed_j: self.operation.heat_duty_j,
            });
        }
        let mut output = KernelOutput::transfer(outlets);
        output.heat_into_unit_j = required_heat_j;
        output.apportionment_receipts = products.receipts;
        Ok(CduKernelRun {
            output,
            report: CduReport {
                inlet_enthalpy_j,
                outlet_enthalpy_j,
                required_heat_j,
                outlet_caloric: evaluations
                    .try_into()
                    .expect("one caloric evaluation per draw"),
            },
        })
    }
}

impl UnitKernel for CduKernel<'_> {
    type Error = CduKernelError;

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
