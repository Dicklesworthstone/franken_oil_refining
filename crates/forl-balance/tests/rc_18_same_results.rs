//! Shares and splits against a plain second writing of the rule, with weights and totals up to the ends of their ranges (RC-18.7).

use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, ExactApportioner, RecipientWeight};
use forl_stream::{MaterialAmount, SplitError, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, Encoder, ReferenceKind, SpeciesToken};
use std::sync::Arc;

/// SplitMix64: a fixed seed gives the same cases on every machine.
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// A number of any size up to 64 bits.
    fn any(&mut self) -> u64 {
        self.next() >> self.below(64)
    }

    /// In one of twenty cases the weights are so large that the sum of a few leaves 64 bits.
    fn recipients(&mut self, most: u64) -> Vec<RecipientWeight> {
        let count = 1 + self.below(most);
        let equal = (self.below(3) == 0).then(|| 1 + self.below(9));
        let large = self.below(20) == 0;
        (0..count)
            .map(|k| RecipientWeight {
                component: ComponentIx(5 * k as u32 + 2),
                weight: match self.below(5) {
                    0 => 0,
                    _ if large => self.next(),
                    _ => equal.unwrap_or_else(|| self.any() / count),
                },
            })
            .collect()
    }
}

/// Every recipient gets its share rounded down. The units left over go one each to the largest remainders, and of equal ones to the
/// first. The sum of the weights stays within 64 bits and every product within 128.
fn shares(
    total: i128,
    recipients: &[RecipientWeight],
) -> Result<(Vec<i128>, usize), ApportionmentError> {
    let whole: i128 = recipients.iter().map(|r| i128::from(r.weight)).sum();
    if whole > i128::from(u64::MAX) {
        return Err(ApportionmentError::DenominatorOverflow);
    }
    let magnitude = total
        .checked_abs()
        .ok_or(ApportionmentError::ProductOutOfRange)?;
    if total == 0 {
        return Ok((vec![0; recipients.len()], 0));
    }
    if whole == 0 {
        return Err(ApportionmentError::ZeroDenominator);
    }
    let mut amounts = Vec::new();
    let mut order = Vec::new();
    for (k, recipient) in recipients.iter().enumerate() {
        let product = magnitude
            .checked_mul(recipient.weight.into())
            .ok_or(ApportionmentError::ProductOutOfRange)?;
        amounts.push(product / whole);
        order.push((-(product % whole), k));
    }
    order.sort();
    let left = usize::try_from(magnitude - amounts.iter().sum::<i128>()).unwrap();
    for &(_, k) in &order[..left] {
        amounts[k] += 1;
    }
    let sign = total.signum();
    Ok((amounts.into_iter().map(|n| sign * n).collect(), left))
}

#[test]
fn every_share_follows_the_plain_rule() {
    let mut random = Random(187);
    let column = Digest32::of("test.column", b"a");
    let (mut refused, mut left_over, mut many) = ([0; 3], [0; 17], 0);
    let mut buffer = vec![7; 40];
    for round in 0..60_000 {
        // Nearly every split of a plant has a few recipients. More than eight take another path.
        let recipients = random.recipients(if round % 4 == 0 { 16 } else { 5 });
        let size = i128::from(random.any()) << random.below(64);
        let size = size + i128::from(random.below(3));
        let total = if random.below(4) == 0 { -size } else { size };
        let split = IntegerApportioner.apportion(column, total, &recipients);
        // With a list that others hold too and a buffer that still has the amounts of the last column.
        let list: Arc<[_]> = recipients.clone().into();
        let shared = IntegerApportioner.apportion_into(column, total, &list, &mut buffer);
        match (&split, &shared) {
            (Ok(split), Ok(receipt)) => {
                assert_eq!((&*split.amounts, &split.receipt), (&*buffer, receipt));
                assert!(Arc::ptr_eq(&receipt.recipients, &list));
            }
            _ => assert_eq!(split.as_ref().err(), shared.as_ref().err()),
        }
        let (amounts, left) = match shares(total, &recipients) {
            Ok(shared) => shared,
            Err(refusal) => {
                refused[match refusal {
                    ApportionmentError::ZeroDenominator => 0,
                    ApportionmentError::DenominatorOverflow => 1,
                    ApportionmentError::ProductOutOfRange => 2,
                    other => panic!("{other:?}"),
                }] += 1;
                assert_eq!(split.err(), Some(refusal));
                continue;
            }
        };
        let split = split.unwrap();
        let whole: u64 = recipients.iter().map(|r| r.weight).sum();
        assert_eq!(*split.amounts, *amounts, "{total} on {recipients:?}");
        assert_eq!(split.receipt.column, column);
        assert_eq!(split.receipt.total, total);
        assert_eq!(*split.receipt.recipients, *recipients);
        assert_eq!(split.receipt.denominator, whole);
        assert_eq!(split.receipt.remainder_units as usize, left);
        left_over[left] += 1;
        many += u32::from(recipients.len() > 8);
    }
    assert!(
        refused.iter().all(|cases| *cases > 500) && many > 3_000,
        "{refused:?}, {many}"
    );
    for (left, cases) in left_over.iter().enumerate().take(8) {
        assert!(*cases > 100, "{left} units left over: {cases}");
    }
}

/// A product just below, at and above the end of 64, 127 and 128 bits.
#[test]
fn no_share_changes_where_a_product_leaves_its_range() {
    let column = Digest32::of("test.column", b"b");
    let ends = [
        u64::MAX,
        u64::MAX - 1,
        1 << 63,
        (1 << 63) - 1,
        1 << 32,
        3,
        1,
    ];
    let mut refused = 0;
    for weight in ends {
        for other in [0, 1, 2, u64::MAX - weight] {
            let recipients = [(0, weight), (1, other)].map(|(ix, weight)| RecipientWeight {
                component: ComponentIx(ix),
                weight,
            });
            for total in ends.map(i128::from) {
                for total in [
                    total,
                    -total,
                    total << 32,
                    total << 62,
                    total << 63,
                    i128::MAX,
                    i128::MIN,
                ] {
                    let split = IntegerApportioner.apportion(column, total, &recipients);
                    match shares(total, &recipients) {
                        Ok((amounts, _)) => assert_eq!(*split.unwrap().amounts, *amounts),
                        Err(refusal) => {
                            assert_eq!(split.err(), Some(refusal));
                            refused += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(refused > 100, "{refused}");
}

const SLOTS: u32 = 12;

/// Species, cuts, a lump and an unresolved slot in turn, with gaps between their indices.
fn layout() -> ComponentLayout {
    let kind = |name: &str| ReferenceKind::parse(name).unwrap();
    let revision = DependencyRef {
        kind: kind("basis"),
        digest: Digest32::of("test.rc-18-7", b"split"),
    };
    let species = [("H2", 1), ("N2", 7), ("O2", 8), ("Cl2", 17)];
    let slots = (0..SLOTS).map(|k| {
        let (name, z) = species[k as usize / 3];
        let what = match (k % 3, k) {
            (0, _) => ComponentKind::DefinedSpecies {
                species: SpeciesToken::parse(name).unwrap(),
                standard_state: kind("gas"),
                atoms: vec![(z, 2)].into(),
            },
            (_, 5) => ComponentKind::AttributedLump {
                class: kind("solids"),
                card: revision.clone(),
            },
            (_, 10) => ComponentKind::Unresolved {
                reason: kind("not-measured"),
            },
            _ => ComponentKind::Pseudocomponent {
                cut: kind(&format!("cut-{k}")),
                characterization: revision.clone(),
            },
        };
        (ComponentIx(2 * k + 1), what)
    });
    ComponentLayout::new(revision.clone(), slots.collect()).unwrap()
}

fn name(layout: &ComponentLayout, what: &[u8], key: &[u8], column: u8) -> Digest32 {
    let mut record = Encoder::new();
    record.field(layout.digest().as_bytes());
    record.field(what);
    record.field(key);
    record.field(&[column]);
    let tag = "forl.stream-apportionment.provisional.v1";
    Digest32::of(tag, &record.into_bytes())
}

/// What a split gives: the children, and of each column its name, its total and how many units rounding down left over.
type Shared = (Vec<StreamInventory>, Vec<(Digest32, i128, usize)>);

/// Each column shared out by itself, in the order of the accounts. The first one that cannot be shared out refuses the split.
fn split_of(
    layout: &ComponentLayout,
    stock: &StreamInventory,
    recipients: &[RecipientWeight],
) -> Result<Shared, SplitError<ApportionmentError>> {
    let unordered =
        (1..recipients.len()).any(|k| recipients[k - 1].component >= recipients[k].component);
    let empty = stock.rows().is_empty() && stock.traces().is_empty();
    if unordered || (!empty && recipients.iter().all(|r| r.weight == 0)) {
        return Err(SplitError::InvalidRecipients);
    }
    let mut columns = Vec::new();
    let mut share = |column, total: i128| {
        let (amounts, left) = shares(total, recipients).map_err(SplitError::Apportionment)?;
        columns.push((column, total, left));
        Ok(amounts)
    };
    let mut children = vec![(Vec::new(), Vec::new()); recipients.len()];
    for (&ix, &row) in stock.rows() {
        let key = ix.0.to_le_bytes();
        match row {
            MaterialAmount::Species {
                umol,
                carry_nmol: 0,
            } => {
                let parts = share(name(layout, b"species", &key, 0), umol.into())?;
                for (child, part) in children.iter_mut().zip(parts) {
                    let (umol, carry_nmol) = (part as i64, 0);
                    child
                        .0
                        .push((ix, MaterialAmount::Species { umol, carry_nmol }));
                }
            }
            MaterialAmount::Species { umol, carry_nmol } => {
                let mut grains = Encoder::new();
                grains.field(&key);
                grains.field(&umol.to_le_bytes());
                grains.field(&carry_nmol.to_le_bytes());
                let column = name(layout, b"species-grains-v2", &grains.into_bytes(), 1);
                let parts = share(column, i128::from(umol) * 1_000 + i128::from(carry_nmol))?;
                // The whole units that rounding down leaves over go to the largest rests, and of equal ones to the first.
                let mut order: Vec<_> = (0..parts.len()).collect();
                order.sort_by_key(|&k| (-(parts[k] % 1_000), k));
                let down: i128 = parts.iter().map(|part| part / 1_000).sum();
                let up = &order[..(i128::from(umol) - down) as usize];
                for (k, (child, &part)) in children.iter_mut().zip(&parts).enumerate() {
                    let whole = part / 1_000 + i128::from(up.contains(&k));
                    let row = MaterialAmount::Species {
                        umol: whole as i64,
                        carry_nmol: (part - 1_000 * whole) as i16,
                    };
                    child.0.push((ix, row));
                }
            }
            MaterialAmount::Attributed {
                bulk_umol: [c, h, s, n, o, ni, v],
                ash_ug,
            } => {
                let mut of_child = vec![[0; 8]; recipients.len()];
                for (k, total) in [c, h, s, n, o, ni, v, ash_ug].into_iter().enumerate() {
                    if total != 0 {
                        let parts =
                            share(name(layout, b"attributed", &key, k as u8), total.into())?;
                        for (child, part) in of_child.iter_mut().zip(parts) {
                            child[k] = part as i64;
                        }
                    }
                }
                for (child, [c, h, s, n, o, ni, v, ash_ug]) in children.iter_mut().zip(of_child) {
                    let bulk_umol = [c, h, s, n, o, ni, v];
                    child
                        .0
                        .push((ix, MaterialAmount::Attributed { bulk_umol, ash_ug }));
                }
            }
        }
    }
    for (&account, &nmol) in stock.traces() {
        let (slot, z) = match account {
            TraceAccount::OrganicChlorine(ix) => (ix.0.to_le_bytes().to_vec(), 17),
            TraceAccount::Mercury => (Vec::new(), 80),
            other => panic!("{other:?}"),
        };
        let mut key = Encoder::new();
        for part in [&slot[..], &[z], &1u16.to_le_bytes()] {
            key.field(part);
        }
        let parts = share(name(layout, b"trace", &key.into_bytes(), 0), nmol.into())?;
        for (child, part) in children.iter_mut().zip(parts) {
            child.1.push((account, part as i64));
        }
    }
    let children = children
        .into_iter()
        .map(|(rows, traces)| StreamInventory::new(layout, rows, traces).unwrap());
    Ok((children.collect(), columns))
}

#[test]
fn a_split_shares_out_every_column_by_itself() {
    let layout = layout();
    let mut random = Random(1_870);
    let (mut fine, mut empty, mut carried, mut carry_alone) = (0, 0, 0, 0);
    let (mut recipients_refused, mut weights_refused, mut products_refused) = (0, 0, 0);
    for _ in 0..6_000 {
        let mut recipients = random.recipients(11);
        if recipients.len() > 1 && random.below(20) == 0 {
            recipients.swap(0, 1);
        }
        let nothing = random.below(20) == 0;
        let mut rows = Vec::new();
        let amount = |random: &mut Random| match random.below(3) {
            0 => 0,
            _ if nothing => 0,
            _ => (random.any() >> 1) as i64,
        };
        for k in 0..SLOTS {
            let row = if k % 3 == 0 {
                let umol = amount(&mut random);
                // A stock is not below nothing, so a species without a whole unit has no negative carry.
                let lowest = if umol == 0 { 0 } else { -999 };
                let carry_nmol = match random.below(2) {
                    _ if nothing => 0,
                    0 => 0,
                    _ => lowest + random.below((1_000 - lowest) as u64) as i16,
                };
                carried += u32::from(carry_nmol != 0);
                carry_alone += u32::from(umol == 0 && carry_nmol != 0);
                MaterialAmount::Species { umol, carry_nmol }
            } else {
                MaterialAmount::Attributed {
                    bulk_umol: std::array::from_fn(|_| amount(&mut random)),
                    ash_ug: amount(&mut random),
                }
            };
            rows.push((ComponentIx(2 * k + 1), row));
        }
        let traces = [
            TraceAccount::OrganicChlorine(ComponentIx(3)),
            TraceAccount::Mercury,
        ]
        .map(|account| (account, amount(&mut random)));
        let stock = StreamInventory::new(&layout, rows, traces).unwrap();

        let split = stock.split(&IntegerApportioner, &recipients);
        let (children, columns) = match split_of(&layout, &stock, &recipients) {
            Ok(shared) => shared,
            Err(refusal) => {
                match refusal {
                    SplitError::InvalidRecipients => recipients_refused += 1,
                    SplitError::Apportionment(ApportionmentError::DenominatorOverflow) => {
                        weights_refused += 1
                    }
                    SplitError::Apportionment(ApportionmentError::ProductOutOfRange) => {
                        products_refused += 1
                    }
                    other => panic!("{other:?}"),
                }
                assert_eq!(split.err(), Some(refusal));
                continue;
            }
        };
        let split = split.unwrap();
        assert_eq!(split.receipts.len(), columns.len());
        for (receipt, (column, total, left)) in split.receipts.iter().zip(columns) {
            assert_eq!((receipt.column, receipt.total), (column, total));
            assert_eq!(receipt.remainder_units as usize, left);
            assert_eq!(*receipt.recipients, *recipients);
            assert_eq!(
                receipt.denominator,
                recipients.iter().map(|r| r.weight).sum::<u64>()
            );
        }
        assert_eq!(split.children.len(), recipients.len());
        for ((child, recipient), expected) in split.children.iter().zip(&recipients).zip(children) {
            assert_eq!(child.0, recipient.component);
            assert_eq!(child.1, expected);
            assert_eq!(child.1.digest(), expected.digest());
        }
        fine += 1;
        empty += u32::from(stock.rows().is_empty() && stock.traces().is_empty());
    }
    println!(
        "{fine} fine, {empty} of them empty; {carried} carries, {carry_alone} without a whole unit"
    );
    println!(
        "refused: {recipients_refused} recipients, {weights_refused} sums of weights, {products_refused} products"
    );
    assert!(fine > 3_000 && empty > 100 && carried > 5_000 && carry_alone > 1_000);
    assert!(recipients_refused > 100 && weights_refused > 100 && products_refused > 100);
}
