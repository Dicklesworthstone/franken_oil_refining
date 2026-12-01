use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_basis::{ComponentIx, ExactApportioner, RecipientWeight};
use forl_types::Digest32;

fn weights(values: &[u64]) -> Vec<RecipientWeight> {
    values
        .iter()
        .enumerate()
        .map(|(i, &weight)| RecipientWeight {
            component: ComponentIx((3 * i + 1) as u32),
            weight,
        })
        .collect()
}

fn column() -> Digest32 {
    Digest32::of("test.column", b"layout-a/element-s/nmol")
}

#[test]
fn exact_card_known_answers_and_signed_trace_carries() {
    let cases: &[(i128, &[u64], &[i128], u32)] = &[
        (
            (1 << 54) - 1,
            &[1, 1],
            &[9_007_199_254_740_992, 9_007_199_254_740_991],
            1,
        ),
        (
            i128::from(i64::MAX),
            &[1, 1, 1],
            &[
                3_074_457_345_618_258_603,
                3_074_457_345_618_258_602,
                3_074_457_345_618_258_602,
            ],
            1,
        ),
        (i128::MAX, &[1, 1], &[i128::MAX / 2 + 1, i128::MAX / 2], 1),
        (6, &[1, 1, 1, 1], &[2, 2, 1, 1], 2),
        (
            1_000_001,
            &[4127, 3311, 2562],
            &[412_701, 331_100, 256_200],
            1,
        ),
        (1, &[0, 1, 0], &[0, 1, 0], 0),
        (0, &[0, 0], &[0, 0], 0),
        (0, &[], &[], 0),
    ];
    for &(total, input, expected, extras) in cases {
        let recipients = weights(input);
        for sign in [-1, 1] {
            let split = IntegerApportioner
                .apportion(column(), sign * total, &recipients)
                .unwrap();
            let signed: Vec<_> = expected.iter().map(|x| *x * sign).collect();
            assert_eq!(&*split.amounts, signed.as_slice());
            assert_eq!(split.receipt.remainder_units, extras);
            assert_eq!(split.receipt.denominator, input.iter().sum::<u64>());
            let receipt = &split.receipt;
            let replay = IntegerApportioner
                .apportion(receipt.column, receipt.total, &receipt.recipients)
                .unwrap();
            assert_eq!(replay, split);
        }
    }
}

#[test]
fn replay_identity_binds_layout_weights_and_total() {
    let recipients = weights(&[1, 1]);
    let receipt = IntegerApportioner
        .apportion(column(), 101, &recipients)
        .unwrap()
        .receipt;
    let other = Digest32::of("test.column", b"layout-b/element-s/nmol");
    for split in [
        IntegerApportioner.apportion(other, 101, &recipients),
        IntegerApportioner.apportion(column(), 102, &recipients),
        IntegerApportioner.apportion(column(), 101, &weights(&[2, 2])),
    ] {
        assert_ne!(split.unwrap().receipt.digest(), receipt.digest());
    }
}

#[test]
fn refuses_outside_declared_domain_before_arithmetic() {
    use ApportionmentError::*;
    for (total, values, expected) in [
        (1, vec![], ZeroDenominator),
        (-7, vec![0, 0], ZeroDenominator),
        (i128::MIN, vec![1], ProductOutOfRange),
        (i128::MAX, vec![1, 2], ProductOutOfRange),
        (0, vec![u64::MAX, 1], DenominatorOverflow),
    ] {
        assert_eq!(
            IntegerApportioner.apportion(column(), total, &weights(&values)),
            Err(expected)
        );
    }
    let mut pairs = weights(&[1, 9]);
    pairs.reverse();
    assert_eq!(
        IntegerApportioner.apportion(column(), 1, &pairs),
        Err(UnorderedRecipients)
    );
    pairs[1] = pairs[0];
    assert_eq!(
        IntegerApportioner.apportion(column(), 1, &pairs),
        Err(UnorderedRecipients)
    );
}

#[test]
fn differential_against_ordered_remainders_on_small_exact_domain() {
    // Independent oracle: count the other quotas that outrank each
    // recipient, avoiding the kernel's partition/select operation.
    let column = column();
    for a in 0..=4 {
        for b in 0..=4 {
            for c in 0..=4 {
                let recipients = weights(&[a, b, c]);
                let d = i128::from(a + b + c);
                if d == 0 {
                    continue;
                }
                for x in 0..=67 {
                    let products = [a, b, c].map(|w| x * i128::from(w));
                    let residues = products.map(|p| p % d);
                    let extras = x - products.iter().map(|p| p / d).sum::<i128>();
                    let result = IntegerApportioner
                        .apportion(column, x, &recipients)
                        .unwrap();
                    for (i, p) in products.into_iter().enumerate() {
                        let rank = (0..3)
                            .filter(|&j| {
                                residues[j] > residues[i] || (residues[j] == residues[i] && j < i)
                            })
                            .count();
                        assert_eq!(
                            result.amounts[i],
                            p / d + i128::from((rank as i128) < extras)
                        );
                    }
                    assert_eq!(result.amounts.iter().sum::<i128>(), x);
                }
            }
        }
    }
}
