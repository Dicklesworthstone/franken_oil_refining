//! Attribute a physical stream split at the actual integer mass of each outlet.
use super::*;
use crate::SplitError;
use forl_basis::{ComponentIx, ExactApportioner, RecipientWeight};

#[derive(Debug, PartialEq, Eq)]
pub enum OriginSplitError<E> {
    Material(SplitError<E>),
    Origin(OriginError),
    WeightDomain,
    Apportionment(E),
    InvalidAllocation,
}

impl<E> OriginSplitError<E> {
    /// Integer weight outside §14.13's u64 apportionment domain.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::WeightDomain => Some(102),
            Self::Origin(error) => error.refusal_code(),
            _ => None,
        }
    }
}

pub struct AttributedSplit<R> {
    pub children: Vec<(ComponentIx, StreamInventory, OriginVec)>,
    pub material_receipts: Vec<R>,
    pub origin_receipts: Vec<R>,
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl OriginInflow<'_> {
    /// The material kernel may split at whole µmol or nmol grain. Use its
    /// actual child masses as quotas. An independent fg split using the
    /// original card weights need not agree with these physical masses.
    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is a separate declared input of the operation"
    )]
    pub fn split_stream<A: ExactApportioner>(
        self,
        parent: &StreamInventory,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        kernel: &A,
        recipients: &[RecipientWeight],
        tau: TauRet,
        budget: OriginBudget,
    ) -> Result<AttributedSplit<A::Receipt>, OriginSplitError<A::Error>> {
        use OriginSplitError::*;

        self.origins
            .check_mass(parent, layout, weights)
            .map_err(Origin)?;
        let split = parent.split(kernel, recipients).map_err(Material)?;
        let mut remaining = Vec::with_capacity(split.children.len());
        let mut children = Vec::with_capacity(split.children.len());
        for (ix, stream) in split.children {
            let elements = stream
                .elements(layout)
                .map_err(|e| Origin(OriginError::Inventory(e)))?;
            let mass = weights
                .mass_fg(&elements)
                .map_err(|e| Origin(OriginError::Inventory(e)))?;
            remaining.push(mass);
            children.push((ix, stream, OriginVec::default()));
        }

        let mut rows: BTreeMap<_, _> = self.origins.entries.iter().copied().collect();
        let mut residual = self.origins.residual_fg;
        if let Some(history) = self.residual_history {
            self.origins
                .restore_residual(history, &mut rows)
                .map_err(Origin)?;
            residual = 0;
        }
        let mut receipts = Vec::new();
        let parent_origin = self.origins.digest();
        let parent_material = parent.digest();
        let weight_edition = weights.digest();
        // Allocate one row at a time against the unfilled material mass.
        // Row <= sum(capacities), so integral largest-remainder allocations
        // fit every capacity. The last row exactly fills all outlets.
        for (id, mass) in rows
            .into_iter()
            .map(|(id, mass)| (Some(id), mass))
            .chain((residual > 0).then_some((None, residual)))
        {
            let divisor = remaining.iter().copied().fold(0, gcd);
            if divisor == 0 {
                return Err(InvalidAllocation);
            }
            let quotas: Vec<_> = recipients
                .iter()
                .zip(&remaining)
                .map(|(recipient, &capacity)| {
                    let weight = u64::try_from(capacity / divisor).map_err(|_| WeightDomain)?;
                    Ok(RecipientWeight {
                        component: recipient.component,
                        weight,
                    })
                })
                .collect::<Result<_, OriginSplitError<A::Error>>>()?;
            let mut column = Encoder::new();
            column.field(parent_origin.as_bytes());
            column.field(parent_material.as_bytes());
            column.field(weight_edition.as_bytes());
            if let Some(origin) = id {
                column.field(origin.source.as_bytes());
                column.field(origin.card.as_bytes());
            }
            let key = Digest32::of("forl.origin-split.provisional.v1", &column.into_bytes());
            let allocation = kernel
                .apportion(key, mass, &quotas)
                .map_err(Apportionment)?;
            if allocation.amounts.len() != children.len() {
                return Err(InvalidAllocation);
            }
            let mut left = mass;
            for ((&amount, (_, _, child)), capacity) in allocation
                .amounts
                .iter()
                .zip(children.iter_mut())
                .zip(&mut remaining)
            {
                if amount < 0 || amount > *capacity || amount > left {
                    return Err(InvalidAllocation);
                }
                if amount > 0 {
                    match id {
                        Some(origin) => child.entries.push((origin, amount)),
                        None => {
                            child.residual_fg = amount;
                            child
                                .residual_cards
                                .clone_from(&self.origins.residual_cards);
                        }
                    }
                    left -= amount;
                    *capacity -= amount;
                }
            }
            if left != 0 {
                return Err(InvalidAllocation);
            }
            receipts.push(allocation.receipt);
        }
        if remaining.iter().any(|&mass| mass != 0) {
            return Err(InvalidAllocation);
        }
        for (_, stream, child) in &mut children {
            // A rounded outlet can concentrate previously truncated material.
            // Run the same crossing check as a merge before returning any child.
            *child = OriginVec::merge_n_ary(&[child], tau, budget).map_err(Origin)?;
            child.check_mass(stream, layout, weights).map_err(Origin)?;
        }
        Ok(AttributedSplit {
            children,
            material_receipts: split.receipts,
            origin_receipts: receipts,
        })
    }
}
