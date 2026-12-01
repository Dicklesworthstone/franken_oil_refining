//! Exact transfer of a material inventory between the §14.3 TBP grids.
use super::*;
use forl_basis::{TbpBasisPair, TbpGrid};

fn coarse_slot(fine: ComponentIx) -> ComponentIx {
    let fine_bins = u32::from(TbpGrid::OneDegree.bins());
    let coarse_bins = u32::from(TbpGrid::FiveDegrees.bins());
    if fine.0 < fine_bins {
        ComponentIx(fine.0 / 5)
    } else {
        ComponentIx(coarse_bins + (fine.0 - fine_bins))
    }
}

impl StreamInventory {
    /// Sum the five fine children of every coarse bin, using the same map for
    /// bin-associated organic chlorine. Named inventories and whole-stream
    /// trace and salt accounts pass through at their original grain.
    pub fn restrict_tbp(&self, pair: &TbpBasisPair) -> Result<Self, InventoryError> {
        if self.layout != pair.fine().digest() {
            return Err(InventoryError::LayoutMismatch);
        }
        let mut rows = BTreeMap::new();
        for (&fine, &row) in &self.rows {
            let target = coarse_slot(fine);
            if fine.0 >= u32::from(TbpGrid::OneDegree.bins()) {
                rows.insert(target, row);
                continue;
            }
            let MaterialAmount::Attributed { bulk_umol, ash_ug } = row else {
                return Err(InventoryError::ComponentKind(fine));
            };
            let MaterialAmount::Attributed { bulk_umol: sum, ash_ug: ash } =
                rows.entry(target).or_insert(MaterialAmount::Attributed { bulk_umol: [0; 7], ash_ug: 0 })
            else {
                return Err(InventoryError::ComponentKind(target));
            };
            for (total, value) in sum.iter_mut().zip(bulk_umol) {
                *total = total.checked_add(value).ok_or(InventoryError::Overflow)?;
            }
            *ash = ash.checked_add(ash_ug).ok_or(InventoryError::Overflow)?;
        }
        let mut traces = BTreeMap::<_, i64>::new();
        for (&account, &amount) in &self.traces {
            let target = match account {
                TraceAccount::OrganicChlorine(bin) => TraceAccount::OrganicChlorine(coarse_slot(bin)),
                other => other,
            };
            let sum = traces.entry(target).or_default();
            *sum = sum.checked_add(amount).ok_or(InventoryError::Overflow)?;
        }
        Self::new(pair.coarse(), rows, traces)
    }
}
