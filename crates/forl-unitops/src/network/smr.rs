//! One-inlet, one-outlet SMR adapter with explicit isothermal utility duty.
//!
//! The inlet is a real mixed gas/steam inventory. The two reaction extents
//! come from the characterized equilibrium card. All outlet material is
//! evaluated as vapor at the physical outlet temperature on the common
//! enthalpy reference. Heat equals total outlet minus actual inlet enthalpy;
//! reaction enthalpy is not added a second time. This boundary does not invent
//! furnace fuel, combustion products, tail-gas firing or steam export. The tubes tested against a plant are
//! [`super::published::reactors`].

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch, FlowEnthalpyPort,
    KernelOutput, KernelSpec, MolecularModel, NetworkKernelError, ProcessHoldup, ProcessStream,
    Rung, UnitKernel, bind_card, check_inputs,
};
use crate::smr::{SmrCard, SmrConditions, SmrError, SmrProducts};
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmrOperation {
    pub conditions: SmrConditions,
    /// Inclusive signed utility heat for this accounting interval, in joules.
    pub heat_duty_j: [i64; 2],
}

#[derive(Debug, PartialEq)]
pub enum SmrKernelError {
    InvalidOperation,
    SourceCardMismatch,
    EmptyInletEnergy,
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Reactor(SmrError),
    Caloric(CaloricError),
}

impl SmrKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation | Self::SourceCardMismatch => Some(902),
            Self::EmptyInletEnergy | Self::DutyOutsideRange { .. } => Some(106),
            Self::Overflow => Some(102),
            Self::Reference(_) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Reactor(error) => error.refusal_code(),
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
            Self::Reactor(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reference(_) => "forl-stream",
            Self::Network(error) => error.raised_by(),
            Self::Reactor(error) => error.raised_by(),
            Self::Caloric(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for SmrKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for SmrKernelError {}

#[derive(Debug)]
pub struct SmrKernelRun {
    pub output: KernelOutput,
    pub products: SmrProducts,
}

pub struct SmrKernel<'a> {
    spec: KernelSpec,
    reactor: SmrCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: SmrOperation,
}

impl<'a> SmrKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source_card: EnergyCard,
        reactor: SmrCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: SmrOperation,
    ) -> Result<Self, SmrKernelError> {
        use SmrKernelError::*;
        if source_card.unit_card() != reactor.reactions().card() {
            return Err(SourceCardMismatch);
        }
        if source_card.reference() != caloric.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source_card.reference(),
                actual: caloric.reference(),
            }));
        }
        let c = operation.conditions;
        if ![c.temperature_k, c.pressure_pa]
            .into_iter()
            .all(|v| v.is_finite() && v > 0.0)
            || !c.approach_temperature_k.is_finite()
            || c.approach_temperature_k < 0.0
            || operation.heat_duty_j[0] > operation.heat_duty_j[1]
        {
            return Err(InvalidOperation);
        }
        let mut parameters = Encoder::new();
        parameters.field(reactor.configuration_digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        for value in [c.temperature_k, c.pressure_pa, c.approach_temperature_k] {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        for value in operation.heat_duty_j {
            parameters.field(&value.to_le_bytes());
        }
        let card = bind_card(
            &source_card,
            "forl.network.smr-card.provisional.v1",
            &parameters.into_bytes(),
        )
        .map_err(Network)?;
        let reactor = reactor
            .rebind(layout, card.unit_card().clone())
            .map_err(Reactor)?;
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

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<SmrKernelRun, SmrKernelError> {
        use SmrKernelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let feed = &inputs[0];
        let reference = self.spec.card.reference();
        let inlet_j = feed.flow_enthalpy_on(reference).map_err(Reference)?;
        if feed.inventory.rows().is_empty() && feed.inventory.traces().is_empty() && inlet_j != 0 {
            return Err(EmptyInletEnergy);
        }
        let products = self
            .reactor
            .run(layout, &feed.inventory, self.operation.conditions)
            .map_err(Reactor)?;
        let c = self.operation.conditions;
        let enthalpy = self
            .caloric
            .evaluate(
                layout,
                &products.effluent,
                self.weights,
                c.temperature_k,
                c.pressure_pa,
                CaloricPhase::Vapor,
            )
            .map_err(Caloric)?
            .enthalpy;
        let outlet_j = enthalpy.flow_enthalpy_on(reference).map_err(Reference)?;
        let duty_j =
            i64::try_from(i128::from(outlet_j) - i128::from(inlet_j)).map_err(|_| Overflow)?;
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
        output.reaction_extents = products.extents.to_vec();
        Ok(SmrKernelRun { output, products })
    }
}

impl UnitKernel for SmrKernel<'_> {
    type Error = SmrKernelError;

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
