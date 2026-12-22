//! Gas-plant material adapters for the declared Kremser and FUG models (§16.7).
//! Molar characterizations drive the property model; original C0 accounts are split exactly.
pub mod column;
mod material;
pub mod quality;

pub use material::MolarBasis;

use crate::cdu::CutError;
use crate::fug::FugError;
use crate::kremser::{KremserError, absorbed_fraction};
use crate::recovery::quantize_fraction;
use forl_balance::ApportionmentReceipt;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentLayout, InventoryError, StreamInventory, TraceAccount,
};
use std::collections::BTreeMap;

/// Generic two-product route, also used for explicitly excluded phases and traces.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outlet {
    Overhead,
    Bottoms,
}

#[derive(Debug)]
pub enum GasPlantError {
    ZeroDenominator,
    MissingBinding(ComponentIx),
    WrongStockKind(ComponentIx),
    InvalidMolarMass(ComponentIx),
    MoleGrain(ComponentIx),
    MissingTraceRoute(TraceAccount),
    BoundTraceRoute(ComponentIx),
    /// This constant-flow Kremser adapter requires an initially solute-free,
    /// nonvolatile solvent. Loaded-solvent equilibrium needs a different model.
    LoadedLeanSolvent(ComponentIx),
    InvalidOperatingPoint,
    InsufficientStages {
        installed: f64,
        required: f64,
    },
    InvalidAcidGasBinding(ComponentIx),
    EmptyProduct,
    CapacityExceeded {
        actual_mol_per_second: f64,
        maximum_mol_per_second: f64,
    },
    Inventory(InventoryError),
    Route(CutError),
    Kremser(KremserError),
    Fug(FugError),
}

impl GasPlantError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Kremser(error) => error.refusal_code(),
            Self::Fug(error) => error.refusal_code(),
            Self::InsufficientStages { .. }
            | Self::CapacityExceeded { .. }
            | Self::InvalidOperatingPoint => Some(110),
            Self::LoadedLeanSolvent(_) | Self::MoleGrain(_) => Some(106),
            Self::Inventory(InventoryError::Overflow) => Some(102),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AbsorberBinding {
    pub molar_basis: MolarBasis,
    /// Evaluated molar equilibrium ratio y/x at the operating T and P.
    pub equilibrium_k: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct AbsorberOperation {
    pub theoretical_stages: u16,
    pub recovery_denominator: u64,
}

#[derive(Debug)]
pub struct AbsorberRecovery {
    pub component: ComponentIx,
    pub absorbed_fraction: f64,
    pub absorbed_parts: u64,
}

#[derive(Debug)]
pub struct AbsorberProducts {
    pub residue_gas: StreamInventory,
    /// Includes every account in the actual lean solvent inlet.
    pub rich_liquid: StreamInventory,
    pub gas_amount_nmol: u128,
    /// False for zero stages or either zero phase flow; every gas account then bypasses.
    pub contact_active: bool,
    pub lean_amount_nmol: u128,
    pub recoveries: Vec<AbsorberRecovery>,
    pub receipts: Vec<ApportionmentReceipt>,
}

/// Contact one interval's gas and solute-free lean solvent under a constant-molar-flow
/// Kremser card. The phase flow ratio comes from these inventories on the same interval.
/// This slice retains the nonvolatile solvent; it does not model solvent evaporation
/// or desorption from an already loaded lean inlet.
#[allow(
    clippy::too_many_arguments,
    reason = "each argument is a separate declared input of the operation"
)]
pub fn absorb_inventory(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    gas: &StreamInventory,
    lean: &StreamInventory,
    gas_bindings: &BTreeMap<ComponentIx, AbsorberBinding>,
    lean_bindings: &BTreeMap<ComponentIx, MolarBasis>,
    gas_traces: &BTreeMap<TraceAccount, Outlet>,
    operation: AbsorberOperation,
) -> Result<AbsorberProducts, GasPlantError> {
    use GasPlantError::*;
    if operation.recovery_denominator == 0 {
        return Err(ZeroDenominator);
    }
    material::check_layout(layout, gas)?;
    material::check_layout(layout, lean)?;
    let gas_active = material::active_components(gas);
    let lean_active = material::active_components(lean);
    if let Some(ix) = gas_active.intersection(&lean_active).next() {
        return Err(LoadedLeanSolvent(*ix));
    }
    let mut gas_moles = BTreeMap::new();
    let mut gas_amount_nmol = 0u128;
    for &ix in &gas_active {
        let binding = gas_bindings.get(&ix).ok_or(MissingBinding(ix))?;
        let amount = material::amount_nmol(layout, weights, gas, ix, binding.molar_basis)?;
        gas_amount_nmol += u128::from(amount);
        gas_moles.insert(ix, amount);
    }
    let mut lean_amount_nmol = 0u128;
    for ix in lean_active {
        let basis = *lean_bindings.get(&ix).ok_or(MissingBinding(ix))?;
        lean_amount_nmol += u128::from(material::amount_nmol(layout, weights, lean, ix, basis)?);
    }
    let mut recoveries = Vec::new();
    let mut overhead_parts = BTreeMap::new();
    for ix in gas_moles.keys() {
        let fraction = absorbed_fraction(
            operation.theoretical_stages,
            lean_amount_nmol as f64,
            gas_amount_nmol as f64,
            gas_bindings[ix].equilibrium_k,
        )
        .map_err(Kremser)?;
        let absorbed_parts = quantize_fraction(fraction, operation.recovery_denominator);
        overhead_parts.insert(*ix, operation.recovery_denominator - absorbed_parts);
        recoveries.push(AbsorberRecovery {
            component: *ix,
            absorbed_fraction: fraction,
            absorbed_parts,
        });
    }
    let contact_active =
        operation.theoretical_stages > 0 && gas_amount_nmol > 0 && lean_amount_nmol > 0;
    // A trace route describes separation during active contact. With no contact,
    // free traces bypass with the entire gas inlet instead of entering a missing phase.
    let applied_traces = gas_traces
        .iter()
        .map(|(&account, &outlet)| {
            (
                account,
                if contact_active {
                    outlet
                } else {
                    Outlet::Overhead
                },
            )
        })
        .collect();
    let (residue_gas, absorbed, receipts) = material::route(
        layout,
        gas,
        &overhead_parts,
        &applied_traces,
        operation.recovery_denominator,
    )?;
    let rich_liquid = StreamInventory::mix(layout, &[lean.clone(), absorbed]).map_err(Inventory)?;
    Ok(AbsorberProducts {
        residue_gas,
        rich_liquid,
        gas_amount_nmol,
        contact_active,
        lean_amount_nmol,
        recoveries,
        receipts,
    })
}

/// Enforce an explicitly supplied gas-handling limit on the actual interval stock.
/// Empty and trace-only stocks contribute no modeled molecular flow.
pub fn check_gas_capacity(
    amount_nmol: u128,
    interval_seconds: f64,
    maximum_mol_per_second: f64,
) -> Result<f64, GasPlantError> {
    if !interval_seconds.is_finite()
        || interval_seconds <= 0.0
        || !maximum_mol_per_second.is_finite()
        || maximum_mol_per_second < 0.0
    {
        return Err(GasPlantError::InvalidOperatingPoint);
    }
    let actual = amount_nmol as f64 / 1.0e9 / interval_seconds;
    if !actual.is_finite() || actual > maximum_mol_per_second {
        return Err(GasPlantError::CapacityExceeded {
            actual_mol_per_second: actual,
            maximum_mol_per_second,
        });
    }
    Ok(actual)
}
