//! FUG design applied to the actual inventory, with an installed-stage feasibility check.
use super::{GasPlantError, MolarBasis, Outlet, material};
use crate::fug::{FugDesign, FugFeed, KeyRecoverySpec, UnderwoodOptions, design_column};
use crate::recovery::quantize_fraction;
use forl_balance::ApportionmentReceipt;
use forl_stream::{AtomicWeights, ComponentIx, ComponentLayout, StreamInventory, TraceAccount};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub enum ColumnBinding {
    Volatile {
        molar_basis: MolarBasis,
        relative_volatility: f64,
    },
    /// An explicitly segregated phase that does not enter the FUG calculation.
    Bypass(Outlet),
}

#[derive(Clone, Copy, Debug)]
pub struct ColumnOperation {
    pub keys: KeyRecoverySpec,
    pub reflux_ratio: f64,
    pub installed_theoretical_stages: f64,
    pub underwood: UnderwoodOptions,
    pub recovery_denominator: u64,
}

#[derive(Debug)]
pub struct ColumnProducts {
    pub distillate: StreamInventory,
    pub bottoms: StreamInventory,
    /// None only when there is no participating molecular stock.
    pub design: Option<FugDesign>,
    pub receipts: Vec<ApportionmentReceipt>,
}

/// Design key/non-key recoveries on this feed, reject an unattainable stage demand,
/// and route every original species, element, ash and trace account conservatively.
/// Relative volatilities must have been evaluated at the declared operating point.
pub fn column_inventory(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    feed: &StreamInventory,
    bindings: &BTreeMap<ComponentIx, ColumnBinding>,
    free_traces: &BTreeMap<TraceAccount, Outlet>,
    operation: ColumnOperation,
) -> Result<ColumnProducts, GasPlantError> {
    use GasPlantError::*;
    if operation.recovery_denominator == 0 {
        return Err(ZeroDenominator);
    }
    if !operation.installed_theoretical_stages.is_finite()
        || operation.installed_theoretical_stages < 0.0
        || !operation.reflux_ratio.is_finite()
        || operation.reflux_ratio < 0.0
    {
        return Err(InvalidOperatingPoint);
    }
    material::check_layout(layout, feed)?;
    let mut bins = Vec::new();
    let mut overhead_parts = BTreeMap::new();
    for component in material::active_components(feed) {
        match *bindings.get(&component).ok_or(MissingBinding(component))? {
            ColumnBinding::Bypass(outlet) => {
                overhead_parts.insert(
                    component,
                    match outlet {
                        Outlet::Overhead => operation.recovery_denominator,
                        Outlet::Bottoms => 0,
                    },
                );
            }
            ColumnBinding::Volatile {
                molar_basis,
                relative_volatility,
            } => {
                bins.push(FugFeed {
                    component,
                    amount_nmol: material::amount_nmol(
                        layout,
                        weights,
                        feed,
                        component,
                        molar_basis,
                    )?,
                    relative_volatility,
                });
            }
        }
    }
    let design = if bins.is_empty() {
        None
    } else {
        let result = design_column(
            &bins,
            operation.keys,
            operation.reflux_ratio,
            operation.underwood,
        )
        .map_err(Fug)?;
        if result.required_stages > operation.installed_theoretical_stages {
            return Err(InsufficientStages {
                installed: operation.installed_theoretical_stages,
                required: result.required_stages,
            });
        }
        for row in &result.recoveries {
            overhead_parts.insert(
                row.component,
                quantize_fraction(row.distillate_fraction, operation.recovery_denominator),
            );
        }
        Some(result)
    };
    let (distillate, bottoms, receipts) = material::route(
        layout,
        feed,
        &overhead_parts,
        free_traces,
        operation.recovery_denominator,
    )?;
    Ok(ColumnProducts {
        distillate,
        bottoms,
        design,
        receipts,
    })
}
