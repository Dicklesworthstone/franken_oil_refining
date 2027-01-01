//! Attribute a physical stream split at the actual integer mass of each outlet.
use super::*;
use crate::SplitError;
use forl_basis::{ComponentIx, ExactApportioner, RecipientWeight};

#[derive(Debug, PartialEq, Eq)]
pub enum OriginSplitError<E> {
    Material(SplitError<E>),
    Origin(OriginError),
    Apportionment(E),
    InvalidAllocation,
}

impl<E> OriginSplitError<E> {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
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

/// The finest unit in which the room of the outlets gives weights that §14.13's kernel takes: together below 2^64, and none whose product with `mass`
/// goes beyond an i128. Up to a few kilograms it divides every room, and the second value says so. For 100,000 t it is less than a tenth of a gram.
/// `None` if there is no room.
fn unit(mass: i128, rooms: impl Iterator<Item = i128> + Clone) -> Option<(i128, bool)> {
    let exact = rooms.clone().fold(0, gcd);
    if exact == 0 {
        return None;
    }
    let largest = rooms.clone().max()? / exact;
    let sum = rooms.sum::<i128>() / exact;
    let coarser = |held: i128, most: i128| (held - 1) / most + 1;
    let coarser = coarser(largest, i128::MAX / mass).max(coarser(sum, u64::MAX.into()));
    Some((exact * coarser, coarser == 1))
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
        // fit every capacity while the unit divides them all. In a coarser one
        // an outlet can be given more than it holds: it is filled, and what
        // is over goes to the others. The last row exactly fills all outlets.
        for (id, mass) in rows
            .into_iter()
            .map(|(id, mass)| (Some(id), mass))
            .chain((residual > 0).then_some((None, residual)))
        {
            let mut column = Encoder::new();
            column.field(parent_origin.as_bytes());
            column.field(parent_material.as_bytes());
            column.field(weight_edition.as_bytes());
            if let Some(origin) = id {
                column.field(origin.source.as_bytes());
                column.field(origin.card.as_bytes());
            }
            let key = Digest32::of("forl.origin-split.provisional.v1", &column.into_bytes());
            let mut given = vec![0; children.len()];
            let mut left = mass;
            // Every round but the last fills an outlet.
            for _ in 0..children.len() {
                let (unit, exact) =
                    unit(left, remaining.iter().copied()).ok_or(InvalidAllocation)?;
                let quota = |(to, &room): (&RecipientWeight, &i128)| RecipientWeight {
                    component: to.component,
                    weight: (room / unit) as u64,
                };
                let quotas: Vec<_> = recipients.iter().zip(&remaining).map(quota).collect();
                let allocation = kernel
                    .apportion(key, left, &quotas)
                    .map_err(Apportionment)?;
                let amounts = &allocation.amounts;
                let sum = amounts.iter().try_fold(0i128, |sum, &amount| {
                    sum.checked_add(amount).filter(|_| amount >= 0)
                });
                let overfull = amounts
                    .iter()
                    .zip(&remaining)
                    .any(|(amount, room)| amount > room);
                if amounts.len() != children.len() || sum != Some(left) || exact && overfull {
                    return Err(InvalidAllocation);
                }
                for ((&amount, given), room) in amounts.iter().zip(&mut given).zip(&mut remaining) {
                    let amount = amount.min(*room);
                    *given += amount;
                    *room -= amount;
                    left -= amount;
                }
                receipts.push(allocation.receipt);
                if left == 0 {
                    break;
                }
            }
            for (amount, (_, _, child)) in given.into_iter().zip(&mut children) {
                match id {
                    _ if amount == 0 => {}
                    Some(origin) => child.entries.push((origin, amount)),
                    None => {
                        child.residual_fg = amount;
                        child
                            .residual_cards
                            .clone_from(&self.origins.residual_cards);
                    }
                }
            }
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
