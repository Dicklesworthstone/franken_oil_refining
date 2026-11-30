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

fn i64_amount(n: i128) -> Result<i64, InventoryError> {
    i64::try_from(n).map_err(|_| InventoryError::Overflow)
}

impl StreamInventory {
    /// Add all material on a single versioned layout. Settle signed remainders
    /// once after gathering every leg of a blend.
    pub fn mix(layout: &ComponentLayout, feeds: &[Self]) -> Result<Self, InventoryError> {
        let mut whole_and_carry = BTreeMap::<ComponentIx, (i128, i128)>::new();
        let mut attributed = BTreeMap::<ComponentIx, [i64; 8]>::new();
        let mut traces = BTreeMap::<TraceAccount, i64>::new();
        for feed in feeds {
            if feed.layout != layout.digest() { return Err(InventoryError::LayoutMismatch); }
            for (&ix, &row) in &feed.rows {
                match row {
                    MaterialAmount::Species { umol, carry_nmol } => {
                        let (whole, carry) = whole_and_carry.entry(ix).or_default();
                        *whole = whole.checked_add(i128::from(umol)).ok_or(InventoryError::Overflow)?;
                        *carry = carry.checked_add(i128::from(carry_nmol)).ok_or(InventoryError::Overflow)?;
                    }
                    MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                        let sum = attributed.entry(ix).or_default();
                        for (total, value) in sum.iter_mut().zip(bulk_umol.into_iter().chain([ash_ug])) {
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
            let mut amount = whole.checked_add(carry / 1000).ok_or(InventoryError::Overflow)?;
            let mut remainder = (carry % 1000) as i16;
            if amount > i128::from(i64::MAX) && remainder < 0 {
                amount -= 1;
                remainder += 1000;
            }
            rows.insert(ix, MaterialAmount::Species { umol: i64_amount(amount)?, carry_nmol: remainder });
        }
        for (ix, sum) in attributed {
            let mut bulk_umol = [0; 7];
            bulk_umol.copy_from_slice(&sum[..7]);
            rows.insert(ix, MaterialAmount::Attributed { bulk_umol, ash_ug: sum[7] });
        }
        Ok(Self { layout: layout.digest(), rows, traces })
    }

    /// Split each material account with the injected exact apportioner. Whole
    /// molecular inventories split at µmol grain. A species with a trace carry
    /// splits at nmol grain so that no recipient gets negative physical stock.
    pub fn split<A: ExactApportioner>(
        &self, kernel: &A, recipients: &[RecipientWeight],
    ) -> Result<StreamSplit<A::Receipt>, SplitError<A::Error>> {
        use SplitError::*;
        if recipients.windows(2).any(|p| p[0].component >= p[1].component)
            || ((!self.rows.is_empty() || !self.traces.is_empty()) && recipients.iter().all(|r| r.weight == 0)) {
            return Err(InvalidRecipients);
        }
        let mut children: Vec<_> = recipients.iter().map(|r| (r.component, Self {
            layout: self.layout, rows: BTreeMap::new(), traces: BTreeMap::new(),
        })).collect();
        let mut receipts = Vec::new();
        let mut allocate = |kind: &[u8], key: &[u8], column: u8, total: i128| {
            let mut e = Encoder::new();
            e.field(self.layout.as_bytes());
            e.field(kind);
            e.field(key);
            e.field(&[column]);
            let id = Digest32::of("forl.stream-apportionment.provisional.v1", &e.into_bytes());
            let split = kernel.apportion(id, total, recipients).map_err(Apportionment)?;
            if split.amounts.len() != recipients.len() { return Err(InvalidAllocation); }
            let mut left = total;
            for (&value, r) in split.amounts.iter().zip(recipients) {
                if value < 0 || value > left || (r.weight == 0 && value != 0) { return Err(InvalidAllocation); }
                left -= value;
            }
            if left != 0 { return Err(InvalidAllocation); }
            receipts.push(split.receipt);
            Ok(split.amounts)
        };
        for (&ix, &row) in &self.rows {
            let key = ix.0.to_le_bytes();
            match row {
                MaterialAmount::Species { umol, carry_nmol } => {
                    let fine = carry_nmol != 0;
                    let total = if fine { i128::from(umol) * 1000 + i128::from(carry_nmol) } else { i128::from(umol) };
                    let values = allocate(b"species", &key, u8::from(fine), total)?;
                    for ((_, child), &value) in children.iter_mut().zip(values.iter()) {
                        if value == 0 { continue; }
                        let (mut whole, mut carry) = if fine { (value / 1000, (value % 1000) as i16) } else { (value, 0) };
                        if carry_nmol < 0 && carry > 0 {
                            whole += 1;
                            carry -= 1000;
                        }
                        child.rows.insert(ix, MaterialAmount::Species {
                            umol: i64::try_from(whole).map_err(|_| Overflow)?, carry_nmol: carry,
                        });
                    }
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    for (col, total) in bulk_umol.into_iter().chain([ash_ug]).enumerate() {
                        if total == 0 { continue; }
                        let values = allocate(b"attributed", &key, col as u8, i128::from(total))?;
                        for ((_, child), &value) in children.iter_mut().zip(values.iter()) {
                            if value == 0 { continue; }
                            let entry = child.rows.entry(ix).or_insert(MaterialAmount::Attributed { bulk_umol: [0;7], ash_ug: 0 });
                            let MaterialAmount::Attributed { bulk_umol, ash_ug } = entry else { return Err(InvalidAllocation); };
                            let amount = i64::try_from(value).map_err(|_| Overflow)?;
                            if col == 7 { *ash_ug = amount; } else { bulk_umol[col] = amount; }
                        }
                    }
                }
            }
        }
        for (&account, &total) in &self.traces {
            let values = allocate(b"trace", &account.identity_fields().into_bytes(), 0, i128::from(total))?;
            for ((_, child), &v) in children.iter_mut().zip(values.iter()) {
                if v != 0 { child.traces.insert(account, i64::try_from(v).map_err(|_| Overflow)?); }
            }
        }
        Ok(StreamSplit { children, receipts })
    }
}
