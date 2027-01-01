//! One digest for all receipts of a unit's splits (RC-18.6). It has to commit to everything that the digests of the single receipts commit to.

use forl_balance::{ApportionmentReceipt, IntegerApportioner};
use forl_basis::{ComponentIx, ExactApportioner, RecipientWeight};
use forl_types::{Digest32, Encoder};
use std::collections::BTreeSet;
use std::sync::Arc;

fn recipients(weights: &[u64]) -> Vec<RecipientWeight> {
    let pair = |(k, &weight)| RecipientWeight {
        component: ComponentIx(k),
        weight,
    };
    (3..).zip(weights).map(pair).collect()
}

/// Two splits as a unit leaves them: three columns over the same two outlets, then two columns over three.
fn receipts() -> Vec<ApportionmentReceipt> {
    let columns: [(&[u64], i128); 5] = [
        (&[2, 5], 100),
        (&[2, 5], 33),
        (&[2, 5], 100),
        (&[1, 1, 7], 100),
        (&[1, 1, 7], 8),
    ];
    let receipt = |(k, (weights, total)): (u8, (&[u64], i128))| {
        let column = Digest32::of("test.rc-18.6", &[k]);
        let split = IntegerApportioner.apportion(column, total, &recipients(weights));
        split.unwrap().receipt
    };
    (0..).zip(columns).map(receipt).collect()
}

/// The record behind the digest, written a second time.
#[test]
fn the_digest_is_that_of_the_written_record() {
    let mut record = Encoder::new();
    record.field(&5u64.to_le_bytes());
    let all = receipts();
    for (split, denominator) in [(&all[..3], 7u64), (&all[3..], 9)] {
        record.field(&denominator.to_le_bytes());
        let mut named = Vec::new();
        for r in split[0].recipients.iter() {
            named.extend(r.component.0.to_le_bytes());
            named.extend(r.weight.to_le_bytes());
        }
        record.field(&named);
        let columns = split.iter().map(|r| {
            let (total, left) = (r.total.to_le_bytes(), r.remainder_units.to_le_bytes());
            [&r.column.as_bytes()[..], &total, &left].concat()
        });
        record.field(&columns.collect::<Vec<_>>().concat());
    }
    let tag = "forl.balance.exact-card-apportionments.provisional.v1";
    let expected = Digest32::of(tag, &record.into_bytes());
    assert_eq!(ApportionmentReceipt::digest_all(&all), expected);
    let mut nothing = Encoder::new();
    nothing.field(&0u64.to_le_bytes());
    let expected = Digest32::of(tag, &nothing.into_bytes());
    assert_eq!(ApportionmentReceipt::digest_all(&[]), expected);
}

/// Whatever is changed in a receipt, left out, repeated or moved gives a digest of its own.
#[test]
fn every_field_of_every_receipt_counts() {
    type Change = fn(&mut ApportionmentReceipt);
    let changes: [Change; 7] = [
        |r| r.column = Digest32::of("test.rc-18.6", b"another"),
        |r| r.total += 1,
        |r| r.total = -r.total,
        |r| r.denominator += 1,
        |r| r.remainder_units += 1,
        |r| Arc::make_mut(&mut r.recipients)[0].component.0 -= 1,
        |r| Arc::make_mut(&mut r.recipients)[1].weight += 1,
    ];
    let all = receipts();
    let mut seen = BTreeSet::from([ApportionmentReceipt::digest_all(&all)]);
    let mut other = |list: &[ApportionmentReceipt], what: &str| {
        let new = seen.insert(ApportionmentReceipt::digest_all(list));
        assert!(new, "{what} went unnoticed");
    };
    for at in 0..all.len() {
        for (n, change) in changes.iter().enumerate() {
            let mut list = all.clone();
            change(&mut list[at]);
            other(&list, &format!("change {n} of receipt {at}"));
        }
        let mut list = all.clone();
        let taken = list.remove(at);
        other(&list, &format!("the loss of receipt {at}"));
        list.insert(at, taken.clone());
        list.insert(at, taken);
        other(&list, &format!("the repeat of receipt {at}"));
    }
    for at in 1..all.len() {
        let mut list = all.clone();
        list.swap(at - 1, at);
        other(
            &list,
            &format!("the exchange of receipts {} and {at}", at - 1),
        );
    }
    // A recipient that got nothing is still a recipient.
    let mut list = all.clone();
    for receipt in &mut list {
        let mut more = receipt.recipients.to_vec();
        more.push(RecipientWeight {
            component: ComponentIx(9),
            weight: 0,
        });
        receipt.recipients = more.into();
    }
    other(&list, "a recipient without weight");
}
