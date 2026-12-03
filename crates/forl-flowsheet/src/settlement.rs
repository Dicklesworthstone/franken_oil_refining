//! Existing balance-owner operations for storage surrounding a process graph.
//!
//! This material boundary includes tank and process stock. Process energy is
//! independently audited by the flowsheet sequence. Tank thermal state is not
//! inferred from flowing enthalpy and this helper makes no whole-storage energy
//! closure claim.

pub use forl_balance::closure::{
    AuditError, AuditError as MaterialBoundaryError, MaterialClosure, StepMaterials,
    audit_material_step,
};
pub use forl_balance::plant_energy::PlantEnergyBudget;
pub use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};

use crate::FlowsheetGraph;
use crate::network::{AtomicWeights, ComponentLayout, SimTimeNs, StreamInventory};

pub struct InventoryBoundary<'a> {
    pub opening: &'a [StreamInventory],
    pub closing: &'a [StreamInventory],
    pub inflows: &'a [StreamInventory],
    pub outflows: &'a [StreamInventory],
    pub sinks: &'a [StreamInventory],
}

impl FlowsheetGraph {
    /// Independently close actual atoms and ash across a caller's surrounding
    /// storage boundary using this graph's pinned site closure identity.
    pub fn audit_inventory_boundary(
        &self,
        at: SimTimeNs,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        boundary: &InventoryBoundary<'_>,
    ) -> Result<MaterialClosure, MaterialBoundaryError> {
        audit_material_step(
            &self.site,
            at,
            &self.closure_card,
            layout,
            weights,
            &StepMaterials {
                inflows: boundary.inflows,
                outflows: boundary.outflows,
                holdup_before: boundary.opening,
                holdup_after: boundary.closing,
                sinks: boundary.sinks,
            },
        )
    }
}
