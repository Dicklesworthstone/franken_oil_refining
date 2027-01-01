//! Checked physical-accounting arithmetic (plan §14.13).
#![forbid(unsafe_code)]

pub mod attributed_reaction;
pub mod closure;
pub mod energy;
pub mod guard;
pub mod integrity;
pub mod molecular_balance;
pub mod plant_energy;
mod reaction;
pub mod realizability;
pub mod trace;
pub mod unit_step;
pub use reaction::{FormulaColumn, ReactionColumn, ReactionError, ReactionExtent, StoichMatrix};

use forl_basis::{ColumnSplit, ExactApportioner, RecipientWeight};
use forl_types::{Digest32, DigestEncoder};
use std::cmp::Reverse;
use std::fmt;

/// Exact card weights are consumed verbatim. No floating-point model weight
/// conversion enters this implementation or the verification of its receipt.
#[derive(Clone, Copy, Debug, Default)]
pub struct IntegerApportioner;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApportionmentError {
    UnorderedRecipients,
    TooManyRecipients,
    ZeroDenominator,
    DenominatorOverflow,
    ProductOutOfRange,
}

impl ApportionmentError {
    pub const CODE: u16 = 102;
    pub const SUBCASE: &'static str = "apportionment_domain_exceeded";
    pub const RAISED_BY: &'static str = "forl-balance";
}

impl fmt::Display for ApportionmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FORL-REF-102 {}: {self:?}", Self::SUBCASE)
    }
}

impl std::error::Error for ApportionmentError {}

/// Replay inputs for exact card weights (zero quantization deviation).
/// Version 1 fixes the checked i128 product domain and lowest-index tie rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApportionmentReceipt {
    pub column: Digest32,
    pub total: i128,
    pub recipients: Box<[RecipientWeight]>,
    pub denominator: u64,
    pub remainder_units: u32,
}

impl ApportionmentReceipt {
    /// Provisional identity of the inputs and the replay rule.
    pub fn digest(&self) -> Digest32 {
        let mut body = DigestEncoder::new("forl.balance.exact-card-apportionment.provisional.v1");
        body.field(self.column.as_bytes());
        body.field(&self.total.to_le_bytes());
        body.field(&self.denominator.to_le_bytes());
        body.field(&self.remainder_units.to_le_bytes());
        for recipient in &self.recipients {
            body.field(&recipient.component.0.to_le_bytes());
            body.field(&recipient.weight.to_le_bytes());
        }
        body.digest()
    }

    /// One identity for a list of receipts, in their order. Neighbours with the
    /// same recipients name them once, so a split costs little more than its
    /// columns.
    pub fn digest_all(receipts: &[Self]) -> Digest32 {
        let mut body = DigestEncoder::new("forl.balance.exact-card-apportionments.provisional.v1");
        body.field(&(receipts.len() as u64).to_le_bytes());
        let mut packed = Vec::new();
        for split in
            receipts.chunk_by(|a, b| a.recipients == b.recipients && a.denominator == b.denominator)
        {
            body.field(&split[0].denominator.to_le_bytes());
            packed.clear();
            for recipient in &split[0].recipients {
                packed.extend_from_slice(&recipient.component.0.to_le_bytes());
                packed.extend_from_slice(&recipient.weight.to_le_bytes());
            }
            body.field(&packed);
            packed.clear();
            for receipt in split {
                packed.extend_from_slice(receipt.column.as_bytes());
                packed.extend_from_slice(&receipt.total.to_le_bytes());
                packed.extend_from_slice(&receipt.remainder_units.to_le_bytes());
            }
            body.field(&packed);
        }
        body.digest()
    }
}

/// `magnitude * weight / denominator` rounded down, and the remainder. `None` if the product does not fit into an i128.
fn share(magnitude: i128, weight: u64, denominator: u64) -> Option<(i128, u64)> {
    let product = match u64::try_from(magnitude) {
        Ok(small) => i128::try_from(u128::from(small) * u128::from(weight)).ok()?,
        Err(_) => magnitude.checked_mul(i128::from(weight))?,
    };
    // Most products are this small, and a division of 64 bits takes a fraction of the time.
    if let Ok(product) = u64::try_from(product) {
        return Some(((product / denominator).into(), product % denominator));
    }
    let divisor = i128::from(denominator);
    let floor = product / divisor;
    Some((floor, (product - floor * divisor) as u64))
}

/// Up to this many recipients, as nearly every split has, are ranked without a buffer of their own.
const FEW: usize = 8;

impl ExactApportioner for IntegerApportioner {
    type Error = ApportionmentError;
    type Receipt = ApportionmentReceipt;

    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<Self::Receipt>, Self::Error> {
        use ApportionmentError::*;

        u32::try_from(recipients.len()).map_err(|_| TooManyRecipients)?;
        if recipients
            .windows(2)
            .any(|pair| pair[0].component >= pair[1].component)
        {
            return Err(UnorderedRecipients);
        }
        let denominator = recipients.iter().try_fold(0u64, |sum, recipient| {
            sum.checked_add(recipient.weight).ok_or(DenominatorOverflow)
        })?;
        let magnitude = total.checked_abs().ok_or(ProductOutOfRange)?;
        if magnitude != 0 && denominator == 0 {
            return Err(ZeroDenominator);
        }

        let mut amounts = vec![0; recipients.len()];
        let mut remaining = magnitude;
        if magnitude != 0 {
            let (mut few, mut many) = ([(Reverse(0), 0); FEW], Vec::new());
            let ranking = match few.get_mut(..recipients.len()) {
                Some(ranking) => ranking,
                None => {
                    many.resize(recipients.len(), (Reverse(0), 0));
                    &mut many[..]
                }
            };
            for (i, recipient) in recipients.iter().enumerate() {
                let (floor, remainder) =
                    share(magnitude, recipient.weight, denominator).ok_or(ProductOutOfRange)?;
                amounts[i] = floor;
                remaining -= floor;
                ranking[i] = (Reverse(remainder), i);
            }
            // Input indices increase with ComponentIx, so the secondary key
            // gives a total, stable tie order even for sparse layouts.
            let extras = usize::try_from(remaining).map_err(|_| ProductOutOfRange)?;
            if extras >= recipients.len() {
                return Err(ProductOutOfRange);
            }
            if extras > 0 {
                // A single unit needs no order beyond the first.
                match extras {
                    1 => ranking[0] = *ranking.iter().min().expect("there is a recipient"),
                    _ => {
                        ranking.select_nth_unstable(extras);
                    }
                }
                for &(_, i) in &ranking[..extras] {
                    amounts[i] += 1;
                }
            }
            if total < 0 {
                for amount in &mut amounts {
                    *amount = -*amount;
                }
            }
        }
        Ok(ColumnSplit {
            amounts: amounts.into_boxed_slice(),
            receipt: ApportionmentReceipt {
                column,
                total,
                recipients: recipients.into(),
                denominator,
                remainder_units: u32::try_from(remaining).map_err(|_| TooManyRecipients)?,
            },
        })
    }
}
