//! Exact transfer of a material inventory between the §14.3 TBP grids.
use super::structure::{Structure, share_of, split_error};
use super::*;
use forl_basis::{TbpBasisPair, TbpGrid};
use forl_types::{Refusal, RegistryError};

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
        if self.layout_digest() != pair.fine().digest() {
            return Err(InventoryError::LayoutMismatch);
        }
        let mut rows = BTreeMap::new();
        for (&fine, &row) in self.rows() {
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
        for (&account, &amount) in self.traces() {
            let target = match account {
                TraceAccount::OrganicChlorine(bin) => {
                    TraceAccount::OrganicChlorine(coarse_slot(bin))
                }
                other => other,
            };
            let sum = traces.entry(target).or_default();
            *sum = sum.checked_add(amount).ok_or(InventoryError::Overflow)?;
        }
        let restricted = Self::new(pair.coarse(), rows, traces)?;
        // An account of a coarse cut is known if each of its filled children knows it.
        let Some(structure) = self.structure() else {
            return Ok(restricted);
        };
        let children = self.bound().map(|(fine, known)| (coarse_slot(fine), known));
        let structure = Structure::gathered(structure.weights, children)?;
        Ok(restricted.knowing(structure))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TbpProjectionError<E> {
    LayoutMismatch,
    InvalidShape(ComponentIx),
    Split(SplitError<E>),
}

impl<E: std::fmt::Debug> TbpProjectionError<E> {
    /// 102 for a cut whose shape has no weights, else 104. Nothing for the kernel's own refusal, which keeps its code and its
    /// raise site.
    ///
    /// # Errors
    ///
    /// The catalogue does not know the code.
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RegistryError> {
        match self {
            Self::Split(SplitError::Apportionment(_)) => Ok(None),
            Self::InvalidShape(_) => Refusal::new(
                102,
                Some("apportionment_domain_exceeded"),
                "forl-stream",
                format!("{self:?}"),
            )
            .map(Some),
            _ => forl_basis::map::not_conservative(self).map(Some),
        }
    }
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
        use std::sync::Arc;
        if self.layout_digest() != pair.coarse().digest() {
            return Err(TbpProjectionError::LayoutMismatch);
        }
        let mut rows = BTreeMap::new();
        let mut traces = BTreeMap::new();
        let mut receipts = Vec::new();
        let mut amounts = Vec::with_capacity(5);
        let mut cuts = BTreeMap::new();
        let coarse_bins = u32::from(TbpGrid::FiveDegrees.bins());
        let fine_bins = u32::from(TbpGrid::OneDegree.bins());
        for (&ix, &row) in self.rows().range(ComponentIx(coarse_bins)..) {
            rows.insert(ComponentIx(fine_bins + (ix.0 - coarse_bins)), row);
        }
        for (&account, &amount) in self.traces() {
            if !matches!(account, TraceAccount::OrganicChlorine(_)) {
                traces.insert(account, amount);
            }
        }
        for (parent, weights) in shapes.iter().enumerate() {
            let ix = ComponentIx(parent as u32);
            let trace = TraceAccount::OrganicChlorine(ix);
            let (bulk, ash) = match self.rows().get(&ix) {
                Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) => (*bulk_umol, *ash_ug),
                Some(_) => return Err(TbpProjectionError::LayoutMismatch),
                None => ([0; 7], 0),
            };
            let chlorine = self.traces().get(&trace).copied().unwrap_or(0);
            let known = self
                .structure()
                .and_then(|s| Some((&s.weights, s.cuts.get(&ix)?)));
            if ash == 0 && chlorine == 0 && bulk == [0; 7] && known.is_none() {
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
            let name = |account: &[u8]| {
                let mut key = Encoder::new();
                key.field(self.layout_digest().as_bytes());
                key.field(pair.fine().digest().as_bytes());
                key.field(&ix.0.to_le_bytes());
                key.field(account);
                Digest32::of("forl.tbp-prolong.provisional.v1", &key.into_bytes())
            };
            // The elements of a known cut follow its structure. Its chlorine is an account of its own either way.
            if let Some((weights, whole)) = known {
                let split = self
                    .cut_with(ix, whole)
                    .split(kernel, weights, |c| name(&c.key()), &recipients)
                    .map_err(|error| TbpProjectionError::Split(split_error(ix, error)))?;
                receipts.extend(split.receipts);
                for ((recipient, child), part) in
                    recipients.iter().zip(&mut children).zip(&split.children)
                {
                    child[..8].copy_from_slice(&part.0[..8]);
                    cuts.insert(recipient.component, share_of(whole, part));
                }
            }
            let to: Arc<[RecipientWeight]> = recipients.into();
            let bulk = if known.is_some() { [0; 7] } else { bulk };
            let ash = if known.is_some() { 0 } else { ash };
            for (account, total) in bulk.into_iter().chain([ash, chlorine]).enumerate() {
                if total == 0 {
                    continue;
                }
                let column = name(&[account as u8]);
                let receipt =
                    allocate_checked(kernel, column, i128::from(total), &to, &mut amounts)
                        .map_err(TbpProjectionError::Split)?;
                for (child, &amount) in children.iter_mut().zip(&amounts) {
                    // The checked allocation bounds every amount by the input i64.
                    child[account] = amount as i64;
                }
                receipts.push(receipt);
            }
            for (recipient, child) in recipients.iter().zip(children) {
                if child[..8] != [0; 8] {
                    let [bulk_umol @ .., ash_ug, _] = child;
                    let row = MaterialAmount::Attributed { bulk_umol, ash_ug };
                    rows.insert(recipient.component, row);
                }
                if child[8] != 0 {
                    traces.insert(TraceAccount::OrganicChlorine(recipient.component), child[8]);
                }
            }
        }
        Ok(TbpProjection {
            inventory: Self::assembled(
                pair.fine().split_columns(),
                rows.into(),
                traces,
                self.structure().map(|s| Structure {
                    weights: s.weights,
                    cuts,
                }),
            ),
            receipts,
        })
    }
}
