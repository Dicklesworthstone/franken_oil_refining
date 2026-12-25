//! Couple the material flash to characterized phase enthalpies (§16.4, §55.3).
//! Energy is evaluated on the actual integer product inventories, including
//! explicit bypass stock and free traces, after the molar equilibrium solve.
use crate::cdu::CutError;
use crate::separation::{
    FlashBinding, FlashConditions, MaterialFlash, MaterialFlashError, PhaseOutlet, flash_inventory,
};
use forl_balance::energy::{EnergyCard, EnergyError, EnergyReceipt, EnergyStep, audit_energy};
use forl_stream::energy::{EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentLayout, InventoryError, SplitError, StreamInventory,
    TraceAccount,
};
use forl_thermo_bridge::caloric::{CaloricError, CaloricEvaluation, CaloricPackage, CaloricPhase};
use forl_thermo_bridge::{EnthalpyError, TotalEnthalpy};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum ThermalFlashError {
    Material(MaterialFlashError),
    Caloric(CaloricError),
    Enthalpy(EnthalpyError),
    Reference(EnergyReferenceMismatch),
    Energy(EnergyError),
    HeatOverflow,
}

impl ThermalFlashError {
    /// The code of whatever refused below, unchanged.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Material(MaterialFlashError::Equilibrium(error)) => error.refusal_code(),
            Self::Material(
                MaterialFlashError::Inventory(InventoryError::Overflow)
                | MaterialFlashError::Route(
                    CutError::Inventory(InventoryError::Overflow)
                    | CutError::Split(
                        SplitError::Apportionment(_)
                        | SplitError::Overflow
                        | SplitError::InvalidAllocation,
                    ),
                ),
            )
            | Self::Enthalpy(EnthalpyError::Overflow)
            | Self::HeatOverflow => Some(102),
            Self::Caloric(error) => error.refusal_code(),
            Self::Enthalpy(EnthalpyError::Reference(_)) | Self::Reference(_) => Some(924),
            Self::Energy(error) => error.refusal_code(),
            Self::Material(_) => None,
        }
    }
}

#[derive(Debug)]
pub struct ThermalFlash {
    pub material: MaterialFlash,
    pub liquid_energy: CaloricEvaluation,
    pub vapor_energy: CaloricEvaluation,
    pub total_enthalpy: TotalEnthalpy,
    reference: EnthalpyReferenceId,
}

impl ThermalFlash {
    /// Signed heat into the flash over the complete accounting interval.
    /// A negative result is the cooling required to reach this PT state.
    pub fn required_heat_from(
        &self,
        inlet: &dyn FlowEnthalpyPort,
    ) -> Result<i64, ThermalFlashError> {
        let input = inlet
            .flow_enthalpy_on(self.reference)
            .map_err(ThermalFlashError::Reference)?;
        let output = self
            .total_enthalpy
            .flow_enthalpy_on(self.reference)
            .map_err(ThermalFlashError::Reference)?;
        i64::try_from(i128::from(output) - i128::from(input))
            .map_err(|_| ThermalFlashError::HeatOverflow)
    }

    /// Audit the caller's supplied duty against both actual phase outlets.
    pub fn audit_heat(
        &self,
        card: &EnergyCard,
        inlet: &dyn FlowEnthalpyPort,
        heat_into_unit_j: i64,
    ) -> Result<EnergyReceipt, ThermalFlashError> {
        audit_energy(
            card,
            &EnergyStep {
                inlets: &[inlet],
                outlets: &[&self.liquid_energy.enthalpy, &self.vapor_energy.enthalpy],
                heat_into_unit_j,
                ..EnergyStep::default()
            },
        )
        .map_err(ThermalFlashError::Energy)
    }
}

/// Property and caloric cards are supplied explicitly on their declared
/// domains. The caloric model owns each phase's complete enthalpy, so the
/// molar vapor fraction never becomes a multiplier on mass-specific latent heat.
pub fn flash_inventory_with_energy(
    layout: &ComponentLayout,
    feed: &StreamInventory,
    weights: &AtomicWeights,
    bindings: &BTreeMap<ComponentIx, FlashBinding>,
    free_traces: &BTreeMap<TraceAccount, PhaseOutlet>,
    caloric: &CaloricPackage,
    conditions: FlashConditions,
) -> Result<ThermalFlash, ThermalFlashError> {
    let material = flash_inventory(layout, feed, weights, bindings, free_traces, conditions)
        .map_err(ThermalFlashError::Material)?;
    evaluate_products(layout, weights, caloric, conditions, material)
}

fn evaluate_products(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    caloric: &CaloricPackage,
    conditions: FlashConditions,
    material: MaterialFlash,
) -> Result<ThermalFlash, ThermalFlashError> {
    let liquid_energy = caloric
        .evaluate(
            layout,
            &material.liquid,
            weights,
            conditions.temperature_k,
            conditions.pressure_pa,
            CaloricPhase::Liquid,
        )
        .map_err(ThermalFlashError::Caloric)?;
    let vapor_energy = caloric
        .evaluate(
            layout,
            &material.vapor,
            weights,
            conditions.temperature_k,
            conditions.pressure_pa,
            CaloricPhase::Vapor,
        )
        .map_err(ThermalFlashError::Caloric)?;
    let reference = caloric.reference();
    let total_enthalpy =
        TotalEnthalpy::sum(reference, &[liquid_energy.enthalpy, vapor_energy.enthalpy])
            .map_err(ThermalFlashError::Enthalpy)?;
    Ok(ThermalFlash {
        material,
        liquid_energy,
        vapor_energy,
        total_enthalpy,
        reference,
    })
}

pub mod ph;
