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
            let MaterialAmount::Attributed {
                bulk_umol: sum,
                ash_ug: ash,
            } = rows.entry(target).or_insert(MaterialAmount::Attributed {
                bulk_umol: [0; 7],
                ash_ug: 0,
            })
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
                TraceAccount::OrganicChlorine(bin) => {
                    TraceAccount::OrganicChlorine(coarse_slot(bin))
                }
                other => other,
            };
            let sum = traces.entry(target).or_default();
            *sum = sum.checked_add(amount).ok_or(InventoryError::Overflow)?;
        }
        Self::new(pair.coarse(), rows, traces)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TbpProjectionError<E> {
    LayoutMismatch,
    InvalidShape(ComponentIx),
    Split(SplitError<E>),
}

#[derive(Debug)]
pub struct TbpProjection<R> {
    pub inventory: StreamInventory,
    /// Nonzero bin columns in parent-bin and account order (Cl last).
    pub receipts: Vec<R>,
}

impl StreamInventory {
    /// Distribute every coarse bin among its five fine children using the
    /// supplied integer assay shape. An empty bin needs no shape. Named stocks,
    /// whole-stream traces and salts carry over verbatim. Restricting the
    /// result reconstructs the input, including the whole/carry representation.
    pub fn prolong_tbp<A: forl_basis::ExactApportioner>(
        &self,
        pair: &TbpBasisPair,
        shapes: &[[u64; 5]; 180],
        kernel: &A,
    ) -> Result<TbpProjection<A::Receipt>, TbpProjectionError<A::Error>> {
        use crate::transfer::allocate_checked;
        use forl_basis::RecipientWeight;
        if self.layout != pair.coarse().digest() {
            return Err(TbpProjectionError::LayoutMismatch);
        }
        let mut rows = BTreeMap::new();
        let mut traces = BTreeMap::new();
        let mut receipts = Vec::new();
        let coarse_bins = u32::from(TbpGrid::FiveDegrees.bins());
        let fine_bins = u32::from(TbpGrid::OneDegree.bins());
        for (&ix, &row) in self.rows.range(ComponentIx(coarse_bins)..) {
            rows.insert(ComponentIx(fine_bins + (ix.0 - coarse_bins)), row);
        }
        for (&account, &amount) in &self.traces {
            if !matches!(account, TraceAccount::OrganicChlorine(_)) {
                traces.insert(account, amount);
            }
        }
        for (parent, weights) in shapes.iter().enumerate() {
            let ix = ComponentIx(parent as u32);
            let trace = TraceAccount::OrganicChlorine(ix);
            let (bulk, ash) = match self.rows.get(&ix) {
                Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) => (*bulk_umol, *ash_ug),
                Some(_) => return Err(TbpProjectionError::LayoutMismatch),
                None => ([0; 7], 0),
            };
            let chlorine = self.traces.get(&trace).copied().unwrap_or(0);
            if ash == 0 && chlorine == 0 && bulk == [0; 7] {
                continue;
            }
            if weights.iter().all(|&w| w == 0) {
                return Err(TbpProjectionError::InvalidShape(ix));
            }
            let recipients: [_; 5] = std::array::from_fn(|child| RecipientWeight {
                component: ComponentIx(ix.0 * 5 + child as u32),
                weight: weights[child],
            });
            let mut children = [[0_i64; 9]; 5];
            for (account, total) in bulk.into_iter().chain([ash, chlorine]).enumerate() {
                if total == 0 {
                    continue;
                }
                let mut key = Encoder::new();
                key.field(self.layout.as_bytes());
                key.field(pair.fine().digest().as_bytes());
                key.field(&ix.0.to_le_bytes());
                key.field(&[account as u8]);
                let column = Digest32::of("forl.tbp-prolong.provisional.v1", &key.into_bytes());
                let split = allocate_checked(kernel, column, i128::from(total), &recipients)
                    .map_err(TbpProjectionError::Split)?;
                for (child, &amount) in children.iter_mut().zip(split.amounts.iter()) {
                    // The checked allocation bounds every amount by the input i64.
                    child[account] = amount as i64;
                }
                receipts.push(split.receipt);
            }
            for (recipient, child) in recipients.iter().zip(children) {
                let mut bulk_umol = [0; 7];
                bulk_umol.copy_from_slice(&child[..7]);
                if bulk_umol != [0; 7] || child[7] != 0 {
                    rows.insert(
                        recipient.component,
                        MaterialAmount::Attributed {
                            bulk_umol,
                            ash_ug: child[7],
                        },
                    );
                }
                if child[8] != 0 {
                    traces.insert(TraceAccount::OrganicChlorine(recipient.component), child[8]);
                }
            }
        }
        Ok(TbpProjection {
            inventory: Self {
                layout: pair.fine().digest(),
                rows,
                traces,
            },
            receipts,
        })
    }
}
