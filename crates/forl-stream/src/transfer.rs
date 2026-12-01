use super::*;
use forl_basis::{ExactApportioner, RecipientWeight};

#[derive(Debug, Eq, PartialEq)]
pub enum SplitError<E> {
    InvalidRecipients,
    Apportionment(E),
    InvalidAllocation,
    Overflow,
}

pub struct StreamSplit<R> {
    pub children: Vec<(ComponentIx, StreamInventory)>,
    /// One receipt per nonzero physical column, in canonical account order.
    pub receipts: Vec<R>,
}

/// Check the contract of an injected allocator before using its output as material.
pub(super) fn allocate_checked<A: ExactApportioner>(
    kernel: &A,
    column: Digest32,
    total: i128,
    recipients: &[RecipientWeight],
) -> Result<forl_basis::ColumnSplit<A::Receipt>, SplitError<A::Error>> {
    use SplitError::*;
    let split = kernel
        .apportion(column, total, recipients)
        .map_err(Apportionment)?;
    if split.amounts.len() != recipients.len() {
        return Err(InvalidAllocation);
    }
    let mut left = total;
    for (&value, r) in split.amounts.iter().zip(recipients) {
        if value < 0 || value > left || (r.weight == 0 && value != 0) {
            return Err(InvalidAllocation);
        }
        left -= value;
    }
    if left != 0 {
        return Err(InvalidAllocation);
    }
    Ok(split)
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

impl StreamInventory {
    /// Add all material on a single versioned layout. Settle signed remainders
    /// once after gathering every leg of a blend.
    pub fn mix(layout: &ComponentLayout, feeds: &[Self]) -> Result<Self, InventoryError> {
        let mut whole_and_carry = BTreeMap::<ComponentIx, (i128, i128)>::new();
        let mut attributed = BTreeMap::<ComponentIx, [i64; 8]>::new();
        let mut traces = BTreeMap::<TraceAccount, i64>::new();
        for feed in feeds {
            if feed.layout != layout.digest() {
                return Err(InventoryError::LayoutMismatch);
            }
            for (&ix, &row) in &feed.rows {
                match row {
                    MaterialAmount::Species { umol, carry_nmol } => {
                        let (whole, carry) = whole_and_carry.entry(ix).or_default();
                        *whole = whole
                            .checked_add(i128::from(umol))
                            .ok_or(InventoryError::Overflow)?;
                        *carry = carry
                            .checked_add(i128::from(carry_nmol))
                            .ok_or(InventoryError::Overflow)?;
                    }
                    MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                        let sum = attributed.entry(ix).or_default();
                        for (total, value) in
                            sum.iter_mut().zip(bulk_umol.into_iter().chain([ash_ug]))
                        {
                            *total = total.checked_add(value).ok_or(InventoryError::Overflow)?;
                        }
                    }
                }
            }
            for (&account, &value) in &feed.traces {
                let total = traces.entry(account).or_default();
                *total = total.checked_add(value).ok_or(InventoryError::Overflow)?;
            }
        }
        let mut rows = BTreeMap::new();
        for (ix, (whole, carry)) in whole_and_carry {
            let mut amount = whole
                .checked_add(carry / 1000)
                .ok_or(InventoryError::Overflow)?;
            let mut remainder = (carry % 1000) as i16;
            if amount > i128::from(i64::MAX) && remainder < 0 {
                amount -= 1;
                remainder += 1000;
            }
            rows.insert(
                ix,
                MaterialAmount::Species {
                    umol: i64_amount(amount)?,
                    carry_nmol: remainder,
                },
            );
        }
        for (ix, sum) in attributed {
            let mut bulk_umol = [0; 7];
            bulk_umol.copy_from_slice(&sum[..7]);
            rows.insert(
                ix,
                MaterialAmount::Attributed {
                    bulk_umol,
                    ash_ug: sum[7],
                },
            );
        }
        Ok(Self {
            layout: layout.digest(),
            rows,
            traces,
        })
    }

    /// Split each material account with the injected exact apportioner. Whole
    /// molecular inventories split at µmol grain. A species with a trace carry
    /// splits at nmol grain. Both stored column totals are preserved, including
    /// their signs in aggregate, and every child has nonnegative physical stock.
    pub fn split<A: ExactApportioner>(
        &self,
        kernel: &A,
        recipients: &[RecipientWeight],
    ) -> Result<StreamSplit<A::Receipt>, SplitError<A::Error>> {
        use SplitError::*;
        if recipients
            .windows(2)
            .any(|p| p[0].component >= p[1].component)
            || ((!self.rows.is_empty() || !self.traces.is_empty())
                && recipients.iter().all(|r| r.weight == 0))
        {
            return Err(InvalidRecipients);
        }
        let mut children: Vec<_> = recipients
            .iter()
            .map(|r| {
                (
                    r.component,
                    Self {
                        layout: self.layout,
                        rows: BTreeMap::new(),
                        traces: BTreeMap::new(),
                    },
                )
            })
            .collect();
        let mut receipts = Vec::new();
        let mut allocate = |kind: &[u8], key: &[u8], column: u8, total: i128| {
            let mut e = Encoder::new();
            e.field(self.layout.as_bytes());
            e.field(kind);
            e.field(key);
            e.field(&[column]);
            let id = Digest32::of("forl.stream-apportionment.provisional.v1", &e.into_bytes());
            let split = allocate_checked(kernel, id, total, recipients)?;
            receipts.push(split.receipt);
            Ok(split.amounts)
        };
        for (&ix, &row) in &self.rows {
            let key = ix.0.to_le_bytes();
            match row {
                MaterialAmount::Species { umol, carry_nmol } => {
                    if carry_nmol == 0 {
                        let amounts = allocate(b"species", &key, 0, i128::from(umol))?;
                        for ((_, child), &value) in children.iter_mut().zip(amounts.iter()) {
                            if value != 0 {
                                child.rows.insert(
                                    ix,
                                    MaterialAmount::Species {
                                        umol: i64::try_from(value).map_err(|_| Overflow)?,
                                        carry_nmol: 0,
                                    },
                                );
                            }
                        }
                    } else {
                        // Equal physical totals can have different input grains (e.g. 1, −600
                        // and 0, +400). Bind both to the receipt so replay commits to the
                        // same settlement, including cases with mixed-sign output carries.
                        let mut grain_key = Encoder::new();
                        grain_key.field(&key);
                        grain_key.field(&umol.to_le_bytes());
                        grain_key.field(&carry_nmol.to_le_bytes());
                        let nmol = i128::from(umol) * 1000 + i128::from(carry_nmol);
                        let amounts =
                            allocate(b"species-grains-v2", &grain_key.into_bytes(), 1, nmol)?;
                        let grains =
                            settle_split_grains(umol, &amounts).ok_or(InvalidAllocation)?;
                        for ((_, child), (umol, carry_nmol)) in children.iter_mut().zip(grains) {
                            if umol != 0 || carry_nmol != 0 {
                                child
                                    .rows
                                    .insert(ix, MaterialAmount::Species { umol, carry_nmol });
                            }
                        }
                    }
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    for (col, total) in bulk_umol.into_iter().chain([ash_ug]).enumerate() {
                        if total == 0 {
                            continue;
                        }
                        let values = allocate(b"attributed", &key, col as u8, i128::from(total))?;
                        for ((_, child), &value) in children.iter_mut().zip(values.iter()) {
                            if value == 0 {
                                continue;
                            }
                            let entry =
                                child.rows.entry(ix).or_insert(MaterialAmount::Attributed {
                                    bulk_umol: [0; 7],
                                    ash_ug: 0,
                                });
                            let MaterialAmount::Attributed { bulk_umol, ash_ug } = entry else {
                                return Err(InvalidAllocation);
                            };
                            let amount = i64::try_from(value).map_err(|_| Overflow)?;
                            if col == 7 {
                                *ash_ug = amount;
                            } else {
                                bulk_umol[col] = amount;
                            }
                        }
                    }
                }
            }
        }
        for (&account, &total) in &self.traces {
            let values = allocate(
                b"trace",
                &account.identity_fields().into_bytes(),
                0,
                i128::from(total),
            )?;
            for ((_, child), &v) in children.iter_mut().zip(values.iter()) {
                if v != 0 {
                    child
                        .traces
                        .insert(account, i64::try_from(v).map_err(|_| Overflow)?);
                }
            }
        }
        Ok(StreamSplit { children, receipts })
    }
}
