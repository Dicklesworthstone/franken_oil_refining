//! Characterized PT and prescribed-duty PH flashes on the process-network contract.
//! Both outlets carry energies evaluated on their actual apportioned inventories.
//! The fixed-temperature mode reports required utility duty inside declared limits;
//! the fixed-duty mode retains its solver residual for independent energy audits.

use super::{
    AtomicWeights, ComponentIx, ComponentLayout, Encoder, EnergyCard, EnergyReferenceMismatch,
    FlowEnthalpyPort, InventoryError, KernelOutput, KernelSpec, NetworkKernelError, ProcessHoldup,
    ProcessStream, Rung, StreamInventory, TraceAccount, UnitKernel, bind_card, check_inputs,
};
use crate::cdu::CutError;
use crate::separation::{FlashBinding, FlashConditions, MaterialFlashError, PhaseOutlet};
use crate::thermal_flash::ph::{PhConditions, PhFlashError, flash_inventory_ph};
use crate::thermal_flash::{ThermalFlash, ThermalFlashError, flash_inventory_with_energy};
use forl_balance::ApportionmentError;
use forl_stream::SplitError;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::CaloricPackage;
use forl_types::Digest32;
use std::collections::BTreeMap;

/// Immutable property data. The constructor binds the actual tables and routes
/// into its derived card; changing any of them changes the kernel's pinned spec.
pub struct ThermalFlashModel<'a> {
    pub weights: &'a AtomicWeights,
    pub caloric: &'a CaloricPackage,
    pub bindings: BTreeMap<ComponentIx, FlashBinding>,
    pub free_traces: BTreeMap<TraceAccount, PhaseOutlet>,
}

#[derive(Clone, Copy, Debug)]
pub struct PtFlashSettings {
    pub conditions: FlashConditions,
    /// Inclusive utility limits for the whole accounting interval, not rates.
    pub minimum_heat_into_unit_j: i64,
    pub maximum_heat_into_unit_j: i64,
}

/// The target enthalpy is always the actual inlet total plus this signed duty.
/// Zero duty is an adiabatic flash. No residual is converted into extra duty.
#[derive(Clone, Copy, Debug)]
pub struct PhFlashSettings {
    pub heat_into_unit_j: i64,
    pub pressure_pa: f64,
    pub minimum_temperature_k: f64,
    pub maximum_temperature_k: f64,
    pub saturation_temperature_tolerance_k: f64,
    pub enthalpy_tolerance_j: u64,
    pub iterations: u16,
    pub beta_tolerance: f64,
    pub flash_iterations: u8,
    pub recovery_denominator: u64,
}

#[derive(Clone, Copy, Debug)]
enum Mode {
    Pt(PtFlashSettings),
    Ph(PhFlashSettings),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ThermalKernelError {
    Network(NetworkKernelError),
    InvalidSettings,
    SolverToleranceExceedsCard {
        requested_j: u64,
        allowed_j: i64,
    },
    DutyOutsideLimits {
        required_j: i64,
        minimum_j: i64,
        maximum_j: i64,
    },
    EnergyOnEmptyInlet(i64),
    HeatWithoutMaterial(i64),
    Reference(EnergyReferenceMismatch),
    Enthalpy(EnthalpyError),
    Thermal(ThermalFlashError),
    Ph(PhFlashError),
}

fn thermal_code(error: &ThermalFlashError) -> Option<u16> {
    use ThermalFlashError::*;
    match error {
        Material(MaterialFlashError::Equilibrium(error)) => error.refusal_code(),
        Material(MaterialFlashError::Inventory(InventoryError::Overflow))
        | Material(MaterialFlashError::Route(CutError::Inventory(InventoryError::Overflow)))
        | Material(MaterialFlashError::Route(CutError::Split(
            SplitError::Apportionment(_) | SplitError::Overflow | SplitError::InvalidAllocation,
        )))
        | Enthalpy(EnthalpyError::Overflow)
        | HeatOverflow => Some(102),
        Caloric(error) => error.refusal_code(),
        Enthalpy(EnthalpyError::Reference(_)) | Reference(_) => Some(924),
        Energy(error) => error.refusal_code(),
        _ => None,
    }
}

fn thermal_owner(error: &ThermalFlashError) -> &'static str {
    use ThermalFlashError::*;
    match error {
        Material(MaterialFlashError::Route(CutError::Split(SplitError::Apportionment(_)))) => {
            "forl-balance"
        }
        Material(MaterialFlashError::Inventory(_))
        | Material(MaterialFlashError::Route(CutError::Inventory(_) | CutError::Split(_)))
        | Reference(_) => "forl-stream",
        Caloric(_) | Enthalpy(_) | Material(MaterialFlashError::Equilibrium(_)) => {
            "forl-thermo-bridge"
        }
        Energy(_) => "forl-balance",
        _ => "forl-unitops",
    }
}

impl ThermalKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Network(error) => error.refusal_code(),
            Self::InvalidSettings | Self::SolverToleranceExceedsCard { .. } => Some(902),
            Self::DutyOutsideLimits { .. } | Self::HeatWithoutMaterial(_) => Some(110),
            Self::EnergyOnEmptyInlet(_) => Some(106),
            Self::Reference(_) | Self::Enthalpy(EnthalpyError::Reference(_)) => Some(924),
            Self::Enthalpy(EnthalpyError::Overflow) => Some(102),
            Self::Thermal(error) => thermal_code(error),
            Self::Ph(error) => error.refusal_code().or_else(|| match error {
                PhFlashError::Thermal(error) => thermal_code(error),
                _ => None,
            }),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        if self.refusal_code() == Some(924) {
            return Some(EnergyReferenceMismatch::SUBCASE);
        }
        match self {
            Self::Network(error) => error.subcase(),
            Self::Thermal(ThermalFlashError::Material(MaterialFlashError::Route(
                CutError::Split(SplitError::Apportionment(_)),
            )))
            | Self::Ph(PhFlashError::Thermal(ThermalFlashError::Material(
                MaterialFlashError::Route(CutError::Split(SplitError::Apportionment(_))),
            ))) => Some(ApportionmentError::SUBCASE),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Network(error) => error.raised_by(),
            Self::Reference(_) | Self::Ph(PhFlashError::Reference(_)) => "forl-stream",
            Self::Enthalpy(_) => "forl-thermo-bridge",
            Self::Thermal(error) | Self::Ph(PhFlashError::Thermal(error)) => thermal_owner(error),
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for ThermalKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ThermalKernelError {}

/// One inlet and two outlets in stable [liquid, vapor] order, with no stored
/// material, reaction or hidden sink. L1 labels the existing characterized model;
/// it is not a claim of per-service or per-decision qualification.
pub struct ThermalFlashKernel<'a> {
    spec: KernelSpec,
    layout: Digest32,
    model: ThermalFlashModel<'a>,
    mode: Mode,
}

impl<'a> ThermalFlashKernel<'a> {
    pub fn pt(
        card: EnergyCard,
        layout: &ComponentLayout,
        model: ThermalFlashModel<'a>,
        settings: PtFlashSettings,
    ) -> Result<Self, ThermalKernelError> {
        let c = settings.conditions;
        if !valid_state(c.temperature_k, c.pressure_pa)
            || !valid_recovery(c.beta_tolerance, c.recovery_denominator)
            || settings.minimum_heat_into_unit_j > settings.maximum_heat_into_unit_j
        {
            return Err(ThermalKernelError::InvalidSettings);
        }
        Self::new(card, layout, model, Mode::Pt(settings))
    }

    pub fn ph(
        card: EnergyCard,
        layout: &ComponentLayout,
        model: ThermalFlashModel<'a>,
        settings: PhFlashSettings,
    ) -> Result<Self, ThermalKernelError> {
        let c = settings;
        if !valid_state(c.minimum_temperature_k, c.pressure_pa)
            || !c.maximum_temperature_k.is_finite()
            || c.maximum_temperature_k < c.minimum_temperature_k
            || !c.saturation_temperature_tolerance_k.is_finite()
            || c.saturation_temperature_tolerance_k <= 0.0
            || !valid_recovery(c.beta_tolerance, c.recovery_denominator)
        {
            return Err(ThermalKernelError::InvalidSettings);
        }
        if c.enthalpy_tolerance_j > card.max_abs_residual_j() as u64 {
            return Err(ThermalKernelError::SolverToleranceExceedsCard {
                requested_j: c.enthalpy_tolerance_j,
                allowed_j: card.max_abs_residual_j(),
            });
        }
        Self::new(card, layout, model, Mode::Ph(settings))
    }

    fn new(
        card: EnergyCard,
        layout: &ComponentLayout,
        model: ThermalFlashModel<'a>,
        mode: Mode,
    ) -> Result<Self, ThermalKernelError> {
        if card.reference() != model.caloric.reference() {
            return Err(ThermalKernelError::Reference(EnergyReferenceMismatch {
                expected: card.reference(),
                actual: model.caloric.reference(),
            }));
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(model.weights.digest().as_bytes());
        parameters.field(&model.caloric.identity_bytes());
        parameters.field(&(model.bindings.len() as u64).to_le_bytes());
        for (&ix, &binding) in &model.bindings {
            if layout
                .slots()
                .binary_search_by_key(&ix, |slot| slot.0)
                .is_err()
            {
                return Err(ThermalKernelError::Network(NetworkKernelError::Inventory(
                    InventoryError::UnknownComponent(ix),
                )));
            }
            parameters.field(&ix.0.to_le_bytes());
            match binding {
                FlashBinding::Defined(card) => {
                    parameters.field(b"defined");
                    parameters.field(&card.identity_bytes());
                }
                FlashBinding::Attributed {
                    pressure,
                    molar_mass_fg_per_nmol,
                } => {
                    if molar_mass_fg_per_nmol == 0 {
                        return Err(ThermalKernelError::InvalidSettings);
                    }
                    parameters.field(b"attributed");
                    parameters.field(&pressure.identity_bytes());
                    parameters.field(&molar_mass_fg_per_nmol.to_le_bytes());
                }
                FlashBinding::Bypass(phase) => {
                    parameters.field(b"bypass");
                    encode_phase(&mut parameters, phase);
                }
            }
        }
        parameters.field(&(model.free_traces.len() as u64).to_le_bytes());
        for (&trace, &phase) in &model.free_traces {
            if let TraceAccount::OrganicChlorine(ix) = trace {
                return Err(ThermalKernelError::Thermal(ThermalFlashError::Material(
                    MaterialFlashError::BoundTraceRoute(ix),
                )));
            }
            // Reuse the stream owner's canonical chemical identity encoding.
            let identity = StreamInventory::new(layout, [], [(trace, 1)]).map_err(|error| {
                ThermalKernelError::Network(NetworkKernelError::Inventory(error))
            })?;
            parameters.field(identity.digest().as_bytes());
            encode_phase(&mut parameters, phase);
        }
        match mode {
            Mode::Pt(c) => {
                parameters.field(b"pt");
                for value in [
                    c.conditions.temperature_k,
                    c.conditions.pressure_pa,
                    c.conditions.beta_tolerance,
                ] {
                    parameters.field(&value.to_bits().to_le_bytes());
                }
                parameters.field(&[c.conditions.iterations]);
                parameters.field(&c.conditions.recovery_denominator.to_le_bytes());
                parameters.field(&c.minimum_heat_into_unit_j.to_le_bytes());
                parameters.field(&c.maximum_heat_into_unit_j.to_le_bytes());
            }
            Mode::Ph(c) => {
                parameters.field(b"ph");
                parameters.field(&c.heat_into_unit_j.to_le_bytes());
                for value in [
                    c.pressure_pa,
                    c.minimum_temperature_k,
                    c.maximum_temperature_k,
                    c.saturation_temperature_tolerance_k,
                    c.beta_tolerance,
                ] {
                    parameters.field(&value.to_bits().to_le_bytes());
                }
                parameters.field(&c.enthalpy_tolerance_j.to_le_bytes());
                parameters.field(&c.iterations.to_le_bytes());
                parameters.field(&[c.flash_iterations]);
                parameters.field(&c.recovery_denominator.to_le_bytes());
            }
        }
        let spec = KernelSpec {
            card: bind_card(
                &card,
                "forl.network.thermal-flash-card.provisional.v1",
                &parameters.into_bytes(),
            )
            .map_err(ThermalKernelError::Network)?,
            rung: Rung::L1,
            inlet_count: 1,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(ThermalKernelError::Network)?;
        Ok(Self {
            spec,
            layout: layout.digest(),
            model,
            mode,
        })
    }

    fn output(
        &self,
        flash: ThermalFlash,
        inlet: &ProcessStream,
        heat_into_unit_j: i64,
    ) -> Result<KernelOutput, ThermalKernelError> {
        flash
            .audit_heat(&self.spec.card, inlet, heat_into_unit_j)
            .map_err(ThermalKernelError::Thermal)?;
        let mut output = KernelOutput::transfer(vec![
            ProcessStream {
                inventory: flash.material.liquid,
                enthalpy: flash.liquid_energy.enthalpy,
            },
            ProcessStream {
                inventory: flash.material.vapor,
                enthalpy: flash.vapor_energy.enthalpy,
            },
        ]);
        output.heat_into_unit_j = heat_into_unit_j;
        output.apportionment_receipts = flash.material.receipts;
        Ok(output)
    }
}

fn valid_state(temperature_k: f64, pressure_pa: f64) -> bool {
    temperature_k.is_finite() && temperature_k > 0.0 && pressure_pa.is_finite() && pressure_pa > 0.0
}

fn valid_recovery(beta_tolerance: f64, denominator: u64) -> bool {
    beta_tolerance.is_finite() && beta_tolerance > 0.0 && beta_tolerance < 1.0 && denominator > 0
}

fn encode_phase(record: &mut Encoder, phase: PhaseOutlet) {
    record.field(match phase {
        PhaseOutlet::Liquid => b"liquid",
        PhaseOutlet::Vapor => b"vapor",
    });
}

impl UnitKernel for ThermalFlashKernel<'_> {
    type Error = ThermalKernelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        check_inputs(&self.spec, layout, inputs, opening_holdup)
            .map_err(ThermalKernelError::Network)?;
        if layout.digest() != self.layout {
            return Err(ThermalKernelError::Network(NetworkKernelError::Inventory(
                InventoryError::LayoutMismatch,
            )));
        }
        let feed = &inputs[0];
        let inlet_j = feed
            .flow_enthalpy_on(self.spec.card.reference())
            .map_err(ThermalKernelError::Reference)?;
        let empty = feed.inventory.rows().is_empty() && feed.inventory.traces().is_empty();
        if empty && inlet_j != 0 {
            return Err(ThermalKernelError::EnergyOnEmptyInlet(inlet_j));
        }
        match self.mode {
            Mode::Pt(c) => {
                let flash = flash_inventory_with_energy(
                    layout,
                    &feed.inventory,
                    self.model.weights,
                    &self.model.bindings,
                    &self.model.free_traces,
                    self.model.caloric,
                    c.conditions,
                )
                .map_err(ThermalKernelError::Thermal)?;
                let heat = flash
                    .required_heat_from(feed)
                    .map_err(ThermalKernelError::Thermal)?;
                if !(c.minimum_heat_into_unit_j..=c.maximum_heat_into_unit_j).contains(&heat) {
                    return Err(ThermalKernelError::DutyOutsideLimits {
                        required_j: heat,
                        minimum_j: c.minimum_heat_into_unit_j,
                        maximum_j: c.maximum_heat_into_unit_j,
                    });
                }
                self.output(flash, feed, heat)
            }
            Mode::Ph(c) => {
                if empty && c.heat_into_unit_j != 0 {
                    return Err(ThermalKernelError::HeatWithoutMaterial(c.heat_into_unit_j));
                }
                let target = feed
                    .enthalpy
                    .add_heat(c.heat_into_unit_j)
                    .map_err(ThermalKernelError::Enthalpy)?;
                let result = flash_inventory_ph(
                    layout,
                    &feed.inventory,
                    self.model.weights,
                    &self.model.bindings,
                    &self.model.free_traces,
                    self.model.caloric,
                    PhConditions {
                        target,
                        pressure_pa: c.pressure_pa,
                        minimum_temperature_k: c.minimum_temperature_k,
                        maximum_temperature_k: c.maximum_temperature_k,
                        saturation_temperature_tolerance_k: c.saturation_temperature_tolerance_k,
                        enthalpy_tolerance_j: c.enthalpy_tolerance_j,
                        iterations: c.iterations,
                        beta_tolerance: c.beta_tolerance,
                        flash_iterations: c.flash_iterations,
                        recovery_denominator: c.recovery_denominator,
                    },
                )
                .map_err(ThermalKernelError::Ph)?;
                self.output(result.flash, feed, c.heat_into_unit_j)
            }
        }
    }
}
