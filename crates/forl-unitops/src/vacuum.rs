//! Ideal flash followed by mechanical carryover (§16.6). The overhead holds
//! equilibrium vapor and entrained liquid. Condenser duty and product cuts
//! are separate downstream operations.
use crate::separation::MaterialFlash;
use crate::wash::{WashEvaluation, WashZoneLaw};
use crate::{WashError, split_wash_liquid};
use forl_balance::ApportionmentReceipt;
use forl_stream::{ComponentLayout, InventoryError, StreamInventory};
use forl_thermo_bridge::flash::FlashResult;

#[derive(Debug)]
pub struct VacuumProducts {
    pub equilibrium: FlashResult,
    pub overhead: StreamInventory,
    pub bottoms: StreamInventory,
    pub wash: WashEvaluation,
    /// Actual entrainment weight after checking for a carrier and a liquid source.
    pub applied_entrained_parts: u64,
    pub flash_receipts: Vec<ApportionmentReceipt>,
    pub wash_receipts: Vec<ApportionmentReceipt>,
}

pub fn wash_flash_products(
    layout: &ComponentLayout,
    flash: MaterialFlash,
    law: &WashZoneLaw,
    wash_kg_per_hour: f64,
) -> Result<VacuumProducts, WashError> {
    if layout.digest() != flash.liquid.layout_digest()
        || layout.digest() != flash.vapor.layout_digest()
    {
        return Err(WashError::Inventory(InventoryError::LayoutMismatch));
    }
    let point = law.evaluate(wash_kg_per_hour)?;
    let has_stock =
        |stream: &StreamInventory| !stream.rows().is_empty() || !stream.traces().is_empty();
    let applied = if has_stock(&flash.vapor) && has_stock(&flash.liquid) {
        point.entrained_parts
    } else {
        0
    };
    let (overhead, bottoms, receipts) = if applied == 0 {
        (flash.vapor, flash.liquid, Vec::new())
    } else {
        let result = split_wash_liquid(
            layout,
            flash.vapor,
            &flash.liquid,
            applied,
            point.total_parts,
            point,
        )?;
        (result.hvgo, result.vacuum_residue, result.receipts)
    };
    Ok(VacuumProducts {
        equilibrium: flash.equilibrium,
        overhead,
        bottoms,
        wash: point,
        applied_entrained_parts: applied,
        flash_receipts: flash.receipts,
        wash_receipts: receipts,
    })
}
