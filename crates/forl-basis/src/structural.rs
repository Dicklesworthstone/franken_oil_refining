//! Conservation-preserving projections of disjoint structural sub-accounts (§14.11).

use crate::{ComponentIx, ExactApportioner, RecipientWeight};
use forl_types::Digest32;

/// An elemental amount and N mutually exclusive sub-accounts, all in the
/// same integer unit. Their complement is implicit. Examples include sulfur
/// and refractory sulfur, or carbon and its four named structural accounts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructuralInventory<const N: usize> {
    pub total: i64,
    pub subaccounts: [i64; N],
}

/// Children follow component order. Receipts follow sub-account order with
/// the receipt for the unclassified complement last.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StructuralProjection<R, const N: usize> {
    pub children: Vec<(ComponentIx, StructuralInventory<N>)>,
    pub receipts: Vec<R>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StructuralMapError<E> {
    /// Refusal 104: the parent does not admit the declared decomposition.
    InvalidParent,
    /// Each disjoint category, including the complement, needs its own identity.
    RepeatedColumn,
    /// A lower-layer refusal retains the apportioner's original raise site.
    Apportionment(E),
    /// Refusal 104: the injected kernel failed its split contract.
    InvalidSplit,
}

impl<const N: usize> StructuralInventory<N> {
    /// Split the disjoint parts and derive each child's parent by summation.
    /// The caller supplies revision-bound identities for its N named parts
    /// and their complement. Unclassified material stays on the ledger.
    pub fn prolong<A: ExactApportioner>(
        &self,
        kernel: &A,
        subaccount_columns: [Digest32; N],
        complement_column: Digest32,
        recipients: &[RecipientWeight],
    ) -> Result<StructuralProjection<A::Receipt, N>, StructuralMapError<A::Error>> {
        use StructuralMapError::*;

        let mut complement = self.total;
        if complement < 0 {
            return Err(InvalidParent);
        }
        for (i, &amount) in self.subaccounts.iter().enumerate() {
            if amount < 0 || amount > complement {
                return Err(InvalidParent);
            }
            let column = subaccount_columns[i];
            if subaccount_columns[..i].contains(&column) || column == complement_column {
                return Err(RepeatedColumn);
            }
            complement -= amount;
        }

        let empty = Self {
            total: 0,
            subaccounts: [0; N],
        };
        let mut children: Vec<_> = recipients.iter().map(|r| (r.component, empty)).collect();
        let mut receipts = Vec::with_capacity(N + 1);
        let parts = subaccount_columns
            .into_iter()
            .zip(self.subaccounts)
            .chain(std::iter::once((complement_column, complement)));
        for (part, (column, amount)) in parts.enumerate() {
            let split = kernel
                .apportion(column, i128::from(amount), recipients)
                .map_err(Apportionment)?;
            if split.amounts.len() != children.len() {
                return Err(InvalidSplit);
            }
            let mut unallocated = amount;
            for ((_, child), &quantity) in children.iter_mut().zip(split.amounts.iter()) {
                let value = i64::try_from(quantity).map_err(|_| InvalidSplit)?;
                if value < 0 || value > unallocated {
                    return Err(InvalidSplit);
                }
                unallocated -= value;
                // Amounts are nonnegative and each source part contributes at
                // most its own amount to a child; the sum is <= self.total.
                child.total += value;
                if part < N {
                    child.subaccounts[part] = value;
                }
            }
            if unallocated != 0 {
                return Err(InvalidSplit);
            }
            receipts.push(split.receipt);
        }
        Ok(StructuralProjection { children, receipts })
    }
}
