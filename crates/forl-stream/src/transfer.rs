use super::structure::{Structure, row_of, share_of, split_error};
use super::*;
use forl_basis::cut::CutAccount;
use forl_basis::{ExactApportioner, RecipientWeight};
use std::sync::Arc;

#[derive(Debug, Eq, PartialEq)]
pub enum SplitError<E> {
    InvalidRecipients,
    Apportionment(E),
    InvalidAllocation,
    Overflow,
    /// This account of a cut cannot be shared out in whole units without breaking a bound.
    NoChildren(ComponentIx, CutAccount),
}

pub struct StreamSplit<R> {
    pub children: Vec<(ComponentIx, StreamInventory)>,
    /// One receipt per nonzero physical column, in canonical account order: the slots, the cuts of known structure, the traces.
    pub receipts: Vec<R>,
}

/// Check the contract of an injected allocator before using its output as material. The amounts go into `amounts`, and nobody reads them if it
/// fails.
pub(super) fn allocate_checked<A: ExactApportioner>(
    kernel: &A,
    column: Digest32,
    total: i128,
    recipients: &Arc<[RecipientWeight]>,
    amounts: &mut Vec<i128>,
) -> Result<A::Receipt, SplitError<A::Error>> {
    use SplitError::*;
    let receipt = kernel
        .apportion_into(column, total, recipients, amounts)
        .map_err(Apportionment)?;
    if amounts.len() != recipients.len() {
        return Err(InvalidAllocation);
    }
    let mut left = total;
    for (&value, r) in amounts.iter().zip(recipients.iter()) {
        if value < 0 || value > left || (r.weight == 0 && value != 0) {
            return Err(InvalidAllocation);
        }
        left -= value;
    }
    if left != 0 {
        return Err(InvalidAllocation);
    }
    Ok(receipt)
}

fn i64_amount(n: i128) -> Result<i64, InventoryError> {
    i64::try_from(n).map_err(|_| InventoryError::Overflow)
}

// Choose a whole-µmol representation of the already apportioned physical nmol.
// Floor first. Award the remaining parent whole units to the largest fractional
// remainders (recipient order resolves ties). Rounding one child up moves exactly
// 1,000 nmol from its carry to its whole column without changing its physical stock.
fn settle_split_grains(parent_whole: i64, amounts: &[i128]) -> Option<Vec<(i64, i16)>> {
    let mut grains = Vec::with_capacity(amounts.len());
    let mut ranking = Vec::new();
    let mut extra = i128::from(parent_whole);
    for (index, &amount) in amounts.iter().enumerate() {
        let whole = amount / 1000;
        let remainder = (amount % 1000) as i16;
        extra = extra.checked_sub(whole)?;
        grains.push((i64::try_from(whole).ok()?, remainder));
        if remainder != 0 {
            ranking.push((std::cmp::Reverse(remainder), index));
        }
    }
    let extra = usize::try_from(extra).ok()?;
    if extra > ranking.len() {
        return None;
    }
    if extra > 0 && extra < ranking.len() {
        ranking.select_nth_unstable(extra);
    }
    for &(_, index) in &ranking[..extra] {
        let (whole, remainder) = &mut grains[index];
        *whole = whole.checked_add(1)?;
        *remainder -= 1000;
    }
    Some(grains)
}

/// What a mix has gathered of one slot so far.
enum Gathered {
    Species { whole: i128, carry: i128 },
    Attributed([i64; 8]),
}

impl Gathered {
    fn add(&mut self, row: MaterialAmount) -> Result<(), InventoryError> {
        match (self, row) {
            (Self::Species { whole, carry }, MaterialAmount::Species { umol, carry_nmol }) => {
                for (total, value) in [(whole, i128::from(umol)), (carry, i128::from(carry_nmol))] {
                    *total = total.checked_add(value).ok_or(InventoryError::Overflow)?;
                }
            }
            (Self::Attributed(sum), MaterialAmount::Attributed { bulk_umol, ash_ug }) => {
                for (total, value) in sum.iter_mut().zip(bulk_umol.into_iter().chain([ash_ug])) {
                    *total = total.checked_add(value).ok_or(InventoryError::Overflow)?;
                }
            }
            _ => unreachable!("the layout gives each slot its kind"),
        }
        Ok(())
    }

    fn settle(self) -> Result<MaterialAmount, InventoryError> {
        let (whole, carry) = match self {
            Self::Species { whole, carry } => (whole, carry),
            Self::Attributed([bulk_umol @ .., ash_ug]) => {
                return Ok(MaterialAmount::Attributed { bulk_umol, ash_ug });
            }
        };
        let mut amount = whole
            .checked_add(carry / 1000)
            .ok_or(InventoryError::Overflow)?;
        let mut remainder = (carry % 1000) as i16;
        if amount > i128::from(i64::MAX) && remainder < 0 {
            amount -= 1;
            remainder += 1000;
        }
        Ok(MaterialAmount::Species {
            umol: i64_amount(amount)?,
            carry_nmol: remainder,
        })
    }
}

impl StreamInventory {
    /// Add all material on a single versioned layout. Settle signed remainders
    /// once after gathering every leg of a blend. An admitted inventory is
    /// settled already, so a blend of one leg is that leg and keeps its digest.
    pub fn mix(layout: &ComponentLayout, feeds: &[Self]) -> Result<Self, InventoryError> {
        if let [feed] = feeds
            && feed.layout_digest() == layout.digest()
        {
            return Ok(feed.clone());
        }
        // In the order of the slots, like the rows of every feed.
        let mut gathered = Vec::<(ComponentIx, Gathered)>::new();
        let mut traces = BTreeMap::<TraceAccount, i64>::new();
        for feed in feeds {
            if feed.layout_digest() != layout.digest() {
                return Err(InventoryError::LayoutMismatch);
            }
            let size = gathered.len().max(feed.rows().len());
            let before = std::mem::replace(&mut gathered, Vec::with_capacity(size));
            let mut before = before.into_iter().peekable();
            for (&ix, &row) in feed.rows() {
                while let Some(other) = before.next_if(|other| other.0 < ix) {
                    gathered.push(other);
                }
                let mut sum = match (before.next_if(|same| same.0 == ix), row) {
                    (Some((_, sum)), _) => sum,
                    (None, MaterialAmount::Species { .. }) => {
                        Gathered::Species { whole: 0, carry: 0 }
                    }
                    (None, MaterialAmount::Attributed { .. }) => Gathered::Attributed([0; 8]),
                };
                sum.add(row)?;
                gathered.push((ix, sum));
            }
            gathered.extend(before);
            for (&account, &value) in feed.traces() {
                let total = traces.entry(account).or_default();
                *total = total.checked_add(value).ok_or(InventoryError::Overflow)?;
            }
        }
        let rows = gathered
            .into_iter()
            .map(|(ix, sum)| Ok((ix, sum.settle()?)))
            .collect::<Result<_, InventoryError>>()?;
        // An account of a cut stays known if every feed with that cut knows it. Feeds that were checked by different weights know
        // nothing together, in whatever order they come.
        let mut weights = feeds
            .iter()
            .filter_map(|feed| Some(feed.structure()?.weights));
        let first = weights.next();
        let structure = first
            .filter(|first| weights.all(|other| other == *first))
            .map(|weights| Structure::gathered(weights, feeds.iter().flat_map(Self::bound)))
            .transpose()?;
        Ok(Self::assembled(
            layout.split_columns(),
            StreamRows::in_order(rows),
            traces,
            structure,
        ))
    }

    /// How many columns a split shares out.
    fn nonzero_columns(&self) -> usize {
        let of_row = |row: &MaterialAmount| match row {
            MaterialAmount::Species { .. } => 1,
            MaterialAmount::Attributed { bulk_umol, ash_ug } => bulk_umol
                .iter()
                .chain([ash_ug])
                .filter(|n| **n != 0)
                .count(),
        };
        self.rows().values().map(of_row).sum::<usize>() + self.traces().len()
    }

    /// Split each material account with the injected exact apportioner. Whole
    /// molecular inventories split at µmol grain. A species with a trace carry
    /// splits at nmol grain. Both stored column totals are preserved, including
    /// their signs in aggregate, and every child has nonnegative physical stock.
    ///
    /// Where the structure of a cut is known, its elements follow it ([`forl_basis::cut::CutAmounts::split`]): no child gets
    /// refractory sulfur without the sulfur.
    pub fn split<A: ExactApportioner>(
        &self,
        kernel: &A,
        recipients: &[RecipientWeight],
    ) -> Result<StreamSplit<A::Receipt>, SplitError<A::Error>> {
        use SplitError::*;
        if recipients
            .windows(2)
            .any(|p| p[0].component >= p[1].component)
            || ((!self.rows().is_empty() || !self.traces().is_empty())
                && recipients.iter().all(|r| r.weight == 0))
        {
            return Err(InvalidRecipients);
        }
        // A child becomes an inventory only when all its rows are in. The cuts of known structure come after the other slots.
        let mut children: Vec<_> = recipients
            .iter()
            .map(|r| {
                let rows = if r.weight == 0 { 0 } else { self.rows().len() };
                (Vec::with_capacity(rows), BTreeMap::new(), BTreeMap::new())
            })
            .collect();
        let mut parts = vec![[0; 8]; recipients.len()];
        let mut receipts = Vec::with_capacity(self.nonzero_columns());
        let columns = self.split_columns();
        let known = self.structure();
        // One list for all the receipts, and one buffer for the amounts of each column in turn.
        let to: Arc<[RecipientWeight]> = recipients.into();
        let mut amounts = Vec::with_capacity(recipients.len());
        let allocate = |receipts: &mut Vec<_>,
                        amounts: &mut Vec<i128>,
                        column,
                        total|
         -> Result<(), SplitError<A::Error>> {
            receipts.push(allocate_checked(kernel, column, total, &to, amounts)?);
            Ok(())
        };
        for (&ix, &row) in self.rows() {
            // An admitted row has the columns of its slot.
            let names = columns.of_slot(ix);
            match row {
                MaterialAmount::Species { umol, carry_nmol } => {
                    if carry_nmol == 0 {
                        allocate(&mut receipts, &mut amounts, names[0], i128::from(umol))?;
                        for ((rows, ..), &value) in children.iter_mut().zip(&amounts) {
                            if value != 0 {
                                let umol = i64::try_from(value).map_err(|_| Overflow)?;
                                let carry_nmol = 0;
                                rows.push((ix, MaterialAmount::Species { umol, carry_nmol }));
                            }
                        }
                    } else {
                        // Equal physical totals can have different input grains (e.g. 1, −600
                        // and 0, +400). Bind both to the receipt so replay commits to the
                        // same settlement, including cases with mixed-sign output carries.
                        let mut grain_key = Encoder::new();
                        grain_key.field(&ix.0.to_le_bytes());
                        grain_key.field(&umol.to_le_bytes());
                        grain_key.field(&carry_nmol.to_le_bytes());
                        let nmol = i128::from(umol) * 1000 + i128::from(carry_nmol);
                        let name = columns.named(b"species-grains-v2", &grain_key.into_bytes(), 1);
                        allocate(&mut receipts, &mut amounts, name, nmol)?;
                        let grains =
                            settle_split_grains(umol, &amounts).ok_or(InvalidAllocation)?;
                        for ((rows, ..), (umol, carry_nmol)) in children.iter_mut().zip(grains) {
                            if umol != 0 || carry_nmol != 0 {
                                rows.push((ix, MaterialAmount::Species { umol, carry_nmol }));
                            }
                        }
                    }
                }
                MaterialAmount::Attributed { .. }
                    if known.is_some_and(|s| s.cuts.contains_key(&ix)) => {}
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    parts.fill([0; 8]);
                    for (col, total) in bulk_umol.into_iter().chain([ash_ug]).enumerate() {
                        if total == 0 {
                            continue;
                        }
                        allocate(&mut receipts, &mut amounts, names[col], i128::from(total))?;
                        for (part, &value) in parts.iter_mut().zip(&amounts) {
                            part[col] = i64::try_from(value).map_err(|_| Overflow)?;
                        }
                    }
                    for ((rows, ..), part) in children.iter_mut().zip(&parts) {
                        if *part != [0; 8] {
                            let [bulk_umol @ .., ash_ug] = *part;
                            rows.push((ix, MaterialAmount::Attributed { bulk_umol, ash_ug }));
                        }
                    }
                }
            }
        }
        let cuts = known
            .into_iter()
            .flat_map(|s| s.cuts.iter().map(|cut| (&s.weights, cut)));
        for (weights, (&ix, whole)) in cuts {
            let name = |column: forl_basis::cut::SplitColumn| {
                let [kind, account] = column.key();
                let key = [ix.0.to_le_bytes().as_slice(), &[kind]].concat();
                columns.named(b"cut", &key, account)
            };
            let split = self
                .cut_with(ix, whole)
                .split(kernel, weights, name, recipients)
                .map_err(|error| split_error(ix, error))?;
            receipts.extend(split.receipts);
            for ((rows, _, cuts), part) in children.iter_mut().zip(split.children) {
                rows.extend(row_of(&part).map(|row| (ix, row)));
                cuts.insert(ix, share_of(whole, &part));
            }
        }
        for (&account, &total) in self.traces() {
            let name = columns.named(b"trace", &account.identity_fields().into_bytes(), 0);
            allocate(&mut receipts, &mut amounts, name, i128::from(total))?;
            for ((_, traces, _), &v) in children.iter_mut().zip(&amounts) {
                if v != 0 {
                    traces.insert(account, i64::try_from(v).map_err(|_| Overflow)?);
                }
            }
        }
        let children = recipients
            .iter()
            .zip(children)
            .map(|(r, (mut rows, traces, cuts))| {
                let structure = known.map(|s| Structure {
                    weights: s.weights,
                    cuts,
                });
                if known.is_some() {
                    rows.sort_unstable_by_key(|row| row.0);
                }
                let rows = StreamRows::in_order(rows);
                let child = Self::assembled(columns, rows, traces, structure);
                (r.component, child)
            })
            .collect();
        Ok(StreamSplit { children, receipts })
    }
}
