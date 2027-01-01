//! Actual fuel/air combustion coupled to a bounded process heating duty.
//!
//! Inlets are process, fuel and air; outlets are heated process and actual flue
//! gas. Fuel heating-value metadata never becomes an extra energy source:
//! useful heat comes only from the actual fuel/air enthalpy minus the actual
//! flue enthalpy. A supplied recovery fraction bounds useful heat. Remaining
//! release is explicit rejected heat, including unused capacity or no process.
//!
//! Conversion and flue temperature are supplied characterization. This is a
//! single-phase process heater, not a flame-temperature, steam/IF97, burner
//! stability, radiation, emissions-permit or startup/ignition model.

use super::limits::{LimitUse, Origin};
use super::{
    AtomicWeights, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch, FlowEnthalpyPort,
    KernelOutput, KernelSpec, MolecularModel, NetworkKernelError, ProcessHoldup, ProcessStream,
    Rung, TraceAccount, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use crate::combustion::{CombustionCard, CombustionError, CombustionProducts};
use crate::network::thermal::ThermalKernelError;
use crate::separation::{FlashBinding, PhaseOutlet};
use crate::thermal_flash::ph::{PhConditions, flash_inventory_ph};
use forl_stream::{InventoryError, StreamInventory};
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricPackage, CaloricPhase};
use std::collections::BTreeMap;

/// Maximum useful fraction of net release at the prescribed flue state.
/// This is not an HHV/LHV burner efficiency and is never applied twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeatRecoveryFraction {
    pub numerator: u32,
    pub denominator: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiredHeaterOperation {
    pub combustion_temperature_k: f64,
    pub flue_temperature_k: f64,
    pub pressure_pa: f64,
    pub process_phase: CaloricPhase,
    pub process_temperature_k: [f64; 2],
    pub requested_heat_j: u64,
    pub maximum_absorbed_heat_j: u64,
    pub recovery: HeatRecoveryFraction,
    pub maximum_rejected_heat_j: u64,
    /// Bounded PH inversion iterations. The process has prescribed phase
    /// routing, so this does not invoke a two-phase equilibrium model.
    pub temperature_iterations: u16,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FiredHeaterReport {
    pub requested_heat_j: u64,
    pub combustion_release_j: u64,
    pub recoverable_heat_j: u64,
    pub absorbed_heat_j: u64,
    pub rejected_heat_j: u64,
    pub unserved_heat_j: u64,
    pub outlet_temperature_k: f64,
    pub fuel_limited: bool,
    pub capacity_limited: bool,
    pub temperature_limited: bool,
    pub no_process_flow: bool,
}

#[derive(Debug)]
pub struct FiredHeaterRun {
    pub output: KernelOutput,
    pub combustion: CombustionProducts,
    pub report: FiredHeaterReport,
}

#[derive(Debug, PartialEq)]
pub enum FiredHeaterError {
    InvalidOperation,
    SourceCardMismatch,
    /// Holding the declared flue state would require external energy. No
    /// external firing heat is allowed to conceal this shortage.
    FlueStateRequiresHeat {
        required_j: i128,
    },
    ProcessOutsideDomain {
        inlet_j: i64,
        admitted_j: [i64; 2],
    },
    RejectedHeatLimit {
        actual_j: u64,
        maximum_j: u64,
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Inventory(InventoryError),
    Combustion(CombustionError),
    Caloric(CaloricError),
    Enthalpy(EnthalpyError),
    Thermal(ThermalKernelError),
}

impl FiredHeaterError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation | Self::SourceCardMismatch => Some(902),
            Self::FlueStateRequiresHeat { .. } | Self::RejectedHeatLimit { .. } => Some(111),
            Self::ProcessOutsideDomain { .. } => Some(106),
            Self::Overflow | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::Reference(_) | Self::Enthalpy(EnthalpyError::Reference(_)) => Some(924),
            Self::Enthalpy(EnthalpyError::Overflow) => Some(102),
            Self::Network(error) => error.refusal_code(),
            Self::Combustion(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
            Self::Thermal(error) => error.refusal_code(),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reference(_) | Self::Enthalpy(EnthalpyError::Reference(_)) => {
                Some(EnergyReferenceMismatch::SUBCASE)
            }
            Self::Network(error) => error.subcase(),
            Self::Combustion(error) => error.subcase(),
            Self::Thermal(error) => error.subcase(),
            Self::Caloric(CaloricError::Reference(_))
            | Self::Caloric(CaloricError::Enthalpy(EnthalpyError::Reference(_))) => {
                Some(EnergyReferenceMismatch::SUBCASE)
            }
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reference(_) | Self::Inventory(_) => "forl-stream",
            Self::Network(error) => error.raised_by(),
            Self::Combustion(error) => error.raised_by(),
            Self::Caloric(_) | Self::Enthalpy(_) => "forl-thermo-bridge",
            Self::Thermal(error) => error.raised_by(),
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for FiredHeaterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for FiredHeaterError {}

pub struct FiredHeaterKernel<'a> {
    spec: KernelSpec,
    reactor: CombustionCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    operation: FiredHeaterOperation,
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

impl<'a> FiredHeaterKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        reactor: CombustionCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        operation: FiredHeaterOperation,
    ) -> Result<Self, FiredHeaterError> {
        let op = operation;
        if !positive(op.combustion_temperature_k)
            || !positive(op.flue_temperature_k)
            || !positive(op.pressure_pa)
            || !op.process_temperature_k.into_iter().all(positive)
            || op.process_temperature_k[0] > op.process_temperature_k[1]
            || op.recovery.denominator == 0
            || op.recovery.numerator > op.recovery.denominator
            || op.temperature_iterations == 0
            || op.temperature_iterations > 256
            || [
                op.requested_heat_j,
                op.maximum_absorbed_heat_j,
                op.maximum_rejected_heat_j,
            ]
            .into_iter()
            .any(|value| value > i64::MAX as u64)
        {
            return Err(FiredHeaterError::InvalidOperation);
        }
        if source.unit_card() != reactor.reactions().card() {
            return Err(FiredHeaterError::SourceCardMismatch);
        }
        if source.reference() != caloric.reference() {
            return Err(FiredHeaterError::Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(reactor.configuration_digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        for value in [
            op.combustion_temperature_k,
            op.flue_temperature_k,
            op.pressure_pa,
            op.process_temperature_k[0],
            op.process_temperature_k[1],
        ] {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        parameters.field(&[match op.process_phase {
            CaloricPhase::Liquid => 0,
            CaloricPhase::Vapor => 1,
        }]);
        for value in [
            op.requested_heat_j,
            op.maximum_absorbed_heat_j,
            op.maximum_rejected_heat_j,
        ] {
            parameters.field(&value.to_le_bytes());
        }
        parameters.field(&op.recovery.numerator.to_le_bytes());
        parameters.field(&op.recovery.denominator.to_le_bytes());
        parameters.field(&op.temperature_iterations.to_le_bytes());
        let card = bind_card(
            &source,
            "forl.network.fired-heater.provisional.v1",
            &parameters.into_bytes(),
        )
        .map_err(FiredHeaterError::Network)?;
        let reactor = reactor
            .rebind(layout, card.unit_card().clone())
            .map_err(FiredHeaterError::Combustion)?;
        let spec = KernelSpec {
            card,
            rung: Rung::L1,
            inlet_count: 3,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(FiredHeaterError::Network)?;
        Ok(Self {
            spec,
            reactor,
            weights,
            caloric,
            operation: op,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<FiredHeaterRun, FiredHeaterError> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)
            .map_err(FiredHeaterError::Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(FiredHeaterError::Network)?;
        let op = self.operation;
        let mixed = StreamInventory::mix(
            layout,
            &[inputs[1].inventory.clone(), inputs[2].inventory.clone()],
        )
        .map_err(FiredHeaterError::Inventory)?;
        let combustion = self
            .reactor
            .run(layout, &mixed, op.combustion_temperature_k)
            .map_err(FiredHeaterError::Combustion)?;
        let flue_enthalpy = self
            .caloric
            .evaluate(
                layout,
                &combustion.effluent,
                self.weights,
                op.flue_temperature_k,
                op.pressure_pa,
                CaloricPhase::Vapor,
            )
            .map_err(FiredHeaterError::Caloric)?
            .enthalpy;
        let inlet_j = |stream: &ProcessStream| {
            stream
                .flow_enthalpy_on(reference)
                .map_err(FiredHeaterError::Reference)
        };
        let fuel_air_j = i128::from(inlet_j(&inputs[1])?) + i128::from(inlet_j(&inputs[2])?);
        let flue_j = flue_enthalpy
            .flow_enthalpy_on(reference)
            .map_err(FiredHeaterError::Reference)?;
        let release = fuel_air_j - i128::from(flue_j);
        if release < 0 {
            return Err(FiredHeaterError::FlueStateRequiresHeat {
                required_j: -release,
            });
        }
        let release = u64::try_from(release).map_err(|_| FiredHeaterError::Overflow)?;
        if release > i64::MAX as u64 {
            return Err(FiredHeaterError::Overflow);
        }
        let recoverable = u64::try_from(
            u128::from(release) * u128::from(op.recovery.numerator)
                / u128::from(op.recovery.denominator),
        )
        .map_err(|_| FiredHeaterError::Overflow)?;
        let process = &inputs[0];
        let process_in_j = inlet_j(process)?;
        let lower_j = self
            .caloric
            .evaluate(
                layout,
                &process.inventory,
                self.weights,
                op.process_temperature_k[0],
                op.pressure_pa,
                op.process_phase,
            )
            .map_err(FiredHeaterError::Caloric)?
            .enthalpy
            .flow_enthalpy_on(reference)
            .map_err(FiredHeaterError::Reference)?;
        let upper_j = self
            .caloric
            .evaluate(
                layout,
                &process.inventory,
                self.weights,
                op.process_temperature_k[1],
                op.pressure_pa,
                op.process_phase,
            )
            .map_err(FiredHeaterError::Caloric)?
            .enthalpy
            .flow_enthalpy_on(reference)
            .map_err(FiredHeaterError::Reference)?;
        if !(lower_j..=upper_j).contains(&process_in_j) {
            return Err(FiredHeaterError::ProcessOutsideDomain {
                inlet_j: process_in_j,
                admitted_j: [lower_j, upper_j],
            });
        }
        let temperature_capacity = u64::try_from(i128::from(upper_j) - i128::from(process_in_j))
            .map_err(|_| FiredHeaterError::Overflow)?;
        let elements = process
            .inventory
            .elements(layout)
            .map_err(FiredHeaterError::Inventory)?;
        let no_process_flow =
            elements.ash_ug == 0 && elements.atoms_nmol.iter().all(|value| *value == 0);
        let absorbed = if no_process_flow {
            0
        } else {
            op.requested_heat_j
                .min(recoverable)
                .min(op.maximum_absorbed_heat_j)
                .min(temperature_capacity)
        };
        let rejected = release - absorbed;
        if rejected > op.maximum_rejected_heat_j {
            return Err(FiredHeaterError::RejectedHeatLimit {
                actual_j: rejected,
                maximum_j: op.maximum_rejected_heat_j,
            });
        }
        let target = process
            .enthalpy
            .add_heat(absorbed as i64)
            .map_err(FiredHeaterError::Enthalpy)?;
        let phase = match op.process_phase {
            CaloricPhase::Liquid => PhaseOutlet::Liquid,
            CaloricPhase::Vapor => PhaseOutlet::Vapor,
        };
        let bindings: BTreeMap<_, _> = layout
            .slots()
            .iter()
            .map(|(component, _)| (*component, FlashBinding::Bypass(phase)))
            .collect();
        let traces: BTreeMap<_, _> = process
            .inventory
            .traces()
            .keys()
            .filter(|trace| !matches!(trace, TraceAccount::OrganicChlorine(_)))
            .map(|trace| (*trace, phase))
            .collect();
        let result = flash_inventory_ph(
            layout,
            &process.inventory,
            self.weights,
            &bindings,
            &traces,
            self.caloric,
            PhConditions {
                target,
                pressure_pa: op.pressure_pa,
                minimum_temperature_k: op.process_temperature_k[0],
                maximum_temperature_k: op.process_temperature_k[1],
                saturation_temperature_tolerance_k: 1e-9,
                enthalpy_tolerance_j: 0,
                iterations: op.temperature_iterations,
                beta_tolerance: 1e-12,
                flash_iterations: 32,
                recovery_denominator: 1,
            },
        )
        .map_err(|error| FiredHeaterError::Thermal(ThermalKernelError::Ph(error)))?;
        let temperature_k = result.temperature_k;
        let material = result.flash.material;
        let (inventory, enthalpy) = match op.process_phase {
            CaloricPhase::Liquid => (material.liquid, result.flash.liquid_energy.enthalpy),
            CaloricPhase::Vapor => (material.vapor, result.flash.vapor_energy.enthalpy),
        };
        let mut output = KernelOutput::transfer(vec![
            ProcessStream {
                inventory,
                enthalpy,
            },
            ProcessStream {
                inventory: combustion.effluent.clone(),
                enthalpy: flue_enthalpy,
            },
        ]);
        output.heat_into_unit_j = -(rejected as i64);
        let heat = |joules: u64| joules as f64;
        output.limits = vec![
            LimitUse::at_most(
                "absorbed-heat",
                "heat into the process (J)",
                heat(absorbed),
                heat(op.maximum_absorbed_heat_j),
            ),
            LimitUse::at_most(
                "rejected-heat",
                "heat that is lost (J)",
                heat(rejected),
                heat(op.maximum_rejected_heat_j),
            ),
            LimitUse::new(
                Origin::Physical,
                "process-temperature",
                "process after the fire (K)",
                temperature_k,
                op.process_temperature_k,
            ),
        ];
        output.apportionment_receipts = material.receipts;
        output.reaction_extents = combustion.extents.clone();
        Ok(FiredHeaterRun {
            output,
            combustion,
            report: FiredHeaterReport {
                requested_heat_j: op.requested_heat_j,
                combustion_release_j: release,
                recoverable_heat_j: recoverable,
                absorbed_heat_j: absorbed,
                rejected_heat_j: rejected,
                unserved_heat_j: op.requested_heat_j - absorbed,
                outlet_temperature_k: temperature_k,
                fuel_limited: recoverable < op.requested_heat_j,
                capacity_limited: op.maximum_absorbed_heat_j < op.requested_heat_j,
                temperature_limited: temperature_capacity < op.requested_heat_j,
                no_process_flow,
            },
        })
    }
}

impl UnitKernel for FiredHeaterKernel<'_> {
    type Error = FiredHeaterError;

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
