use forl_balance::{ApportionmentError, IntegerApportioner};
use forl_basis::{ComponentIx, ExactApportioner, RecipientWeight};
use forl_types::{Digest32, FixKind, Refusal};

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

/// The allocator that §14.13 replaces: a binary64 quota for each recipient, floors, and the units left over to the largest fractions. Returns the
/// amounts and how many units the floors had left.
fn by_float_quota(total: i64, weights: &[u64]) -> (Vec<i64>, i64) {
    let sum: f64 = weights.iter().map(|&w| w as f64).sum();
    let quotas: Vec<_> = weights
        .iter()
        .map(|&w| total as f64 * (w as f64 / sum))
        .collect();
    let mut amounts: Vec<_> = quotas.iter().map(|q| q.floor() as i64).collect();
    let left = total - amounts.iter().sum::<i64>();
    let mut order: Vec<_> = (0..weights.len()).collect();
    order.sort_by(|&a, &b| quotas[b].fract().total_cmp(&quotas[a].fract()));
    for &i in order.iter().take(left.max(0) as usize) {
        amounts[i] += 1;
    }
    (amounts, left)
}

/// 2^54 - 1 is no binary64 number. It rounds up to 2^54, so each half becomes 2^53, and together they are one unit too many.
#[test]
fn a_float_quota_makes_a_unit_at_two_to_the_54_and_the_integer_rule_does_not() {
    let split = |total: i64| {
        let split = IntegerApportioner
            .apportion(column(), total.into(), &weights(&[1, 1]))
            .unwrap();
        (split.amounts.to_vec(), split.receipt.remainder_units)
    };
    assert_eq!(split(10), (vec![5, 5], 0));
    assert_eq!(by_float_quota(10, &[1, 1]), (vec![5, 5], 0));
    let total = (1_i64 << 54) - 1;
    let (amounts, left) = by_float_quota(total, &[1, 1]);
    assert_eq!(amounts, [1_i64 << 53; 2]);
    assert_eq!((amounts.iter().sum::<i64>(), left), (total + 1, -1));
    assert_eq!(
        split(total),
        (vec![9_007_199_254_740_992, 9_007_199_254_740_991], 1)
    );
}

/// The rule of §14.13 by counting. A recipient gets one of the units left over if fewer recipients than there are units come before it: those with a
/// larger remainder, and those with the same one and a lower index.
fn by_rank(total: i128, weights: &[u64]) -> Vec<i128> {
    let sum: i128 = weights.iter().map(|&w| i128::from(w)).sum();
    let shares: Vec<_> = weights
        .iter()
        .map(|&w| (total * i128::from(w) / sum, total * i128::from(w) % sum))
        .collect();
    let left = total - shares.iter().map(|share| share.0).sum::<i128>();
    let before = |i: usize| {
        let ahead = |j: usize| shares[j].1 > shares[i].1 || (shares[j].1 == shares[i].1 && j < i);
        (0..shares.len()).filter(|&j| ahead(j)).count() as i128
    };
    (0..shares.len())
        .map(|i| shares[i].0 + i128::from(before(i) < left))
        .collect()
}

/// §14.13's domain: totals around 2^53, 2^54 and the largest i64 and below the number of recipients; one recipient, two and many; quotas that nearly tie.
#[test]
fn the_whole_domain_is_split_as_counting_by_rank_says() {
    let near = |center: i64| (-2..=2).filter_map(move |step| center.checked_add(step));
    let totals: Vec<_> = [1 << 53, 1 << 54, i64::MAX]
        .into_iter()
        .flat_map(near)
        .chain(0..=41)
        .collect();
    let sets = [
        vec![7],
        vec![1, 1],
        vec![1_000_000_007, 1_000_000_006],
        vec![0, 3, 0, 4],
        vec![
            333_333_333_333_333_333,
            333_333_333_333_333_334,
            333_333_333_333_333_333,
        ],
        vec![1; 40],
        (1..=40).map(|i| i * i % 11).collect(),
    ];
    let (mut below, mut rounded) = (0, 0);
    for input in &sets {
        let recipients = weights(input);
        for &total in &totals {
            let split = |x| {
                IntegerApportioner
                    .apportion(column(), x, &recipients)
                    .unwrap()
            };
            let total = i128::from(total);
            let forward = split(total);
            assert_eq!(*forward.amounts, *by_rank(total, input), "{total}");
            assert_eq!(forward.amounts.iter().sum::<i128>(), total);
            let mirrored: Vec<_> = split(-total).amounts.iter().map(|x| -x).collect();
            assert_eq!(*forward.amounts, *mirrored, "{total}");
            below += usize::from(0 < total && total < input.len() as i128);
            rounded += usize::from(forward.receipt.remainder_units > 0);
        }
    }
    assert!(below > 70, "{below} totals below the number of recipients");
    assert!(rounded > 200, "{rounded} splits with units left over");
}

/// What lies outside the domain is refused before a unit is handed out, with the subcase that the register keeps for it.
#[test]
fn outside_its_domain_a_split_has_its_registered_subcase_and_exit() {
    use ApportionmentError::*;
    for (total, input, expected) in [
        (1, [0, 0], ZeroDenominator),
        (i128::MAX, [1, 2], ProductOutOfRange),
    ] {
        let error = IntegerApportioner
            .apportion(column(), total, &weights(&input))
            .unwrap_err();
        assert_eq!(error, expected);
        let refusal = Refusal::new(
            ApportionmentError::CODE,
            Some(ApportionmentError::SUBCASE),
            ApportionmentError::RAISED_BY,
            error.to_string(),
        )
        .unwrap();
        assert_eq!(refusal.code().value(), 102);
        assert_eq!(refusal.subcase(), Some("apportionment_domain_exceeded"));
        assert_eq!(refusal.exit().value(), 3);
        assert_eq!(refusal.fix(), &FixKind::NarrowDomain);
    }
}

/// A flow cut into timesteps gives other parts than the whole flow, but nothing is lost, and each step moves a part by less than one unit.
#[test]
fn the_same_flow_in_other_timesteps_conserves_and_drifts_less_than_a_unit_a_step() {
    let steps_of = |total: i128, steps: i128, input: &[u64]| {
        let mut sums = vec![0; input.len()];
        for step in 0..steps {
            let flow = total / steps + i128::from(step < total % steps);
            let split = IntegerApportioner
                .apportion(column(), flow, &weights(input))
                .unwrap();
            for (sum, amount) in sums.iter_mut().zip(&split.amounts) {
                *sum += amount;
            }
        }
        sums
    };
    // Two units for four equal recipients go to the first two, three times over.
    assert_eq!(steps_of(6, 1, &[1; 4]), [2, 2, 1, 1]);
    assert_eq!(steps_of(6, 3, &[1; 4]), [3, 3, 0, 0]);
    let (total, input) = (1_000_001, [4127, 3311, 2562]);
    for steps in [1, 2, 3, 7, 24, 365] {
        let sums = steps_of(total, steps, &input);
        assert_eq!(sums.iter().sum::<i128>(), total);
        for (sum, weight) in sums.iter().zip(input) {
            let drift = sum * 10_000 - total * i128::from(weight);
            assert!(drift.abs() < steps * 10_000, "{steps} steps: {drift}");
        }
    }
}

/// A model's floating weights are rounded once, to 4096ths here. 2048.5 of them ties to the even 2048, and the next float above is 2049. Units move, but
/// each ledger conserves, and its receipt replays it without the floats.
#[test]
fn one_ulp_in_a_weight_may_move_units_but_loses_none() {
    let rounded = |shares: [f64; 2]| {
        let sum: f64 = shares.iter().sum();
        shares.map(|share| (share / sum * 4096.0).round_ties_even() as u64)
    };
    let half = 2048.5 / 4096.0;
    let before = rounded([half, 1.0 - half]);
    let after = rounded([f64::from_bits(half.to_bits() + 1), 1.0 - half]);
    assert_eq!((before, after), ([2048, 2048], [2049, 2048]));
    // 1,000,001 x 2049 / 4097 = 500,122 rest 2215 and 1,000,001 x 2048 / 4097 = 499,878 rest 1882: the unit left over goes to the first.
    for (input, expected) in [(before, [500_001, 500_000]), (after, [500_123, 499_878])] {
        let split = IntegerApportioner
            .apportion(column(), 1_000_001, &weights(&input))
            .unwrap();
        assert_eq!(*split.amounts, expected);
        let receipt = &split.receipt;
        let replay = IntegerApportioner
            .apportion(receipt.column, receipt.total, &receipt.recipients)
            .unwrap();
        assert_eq!(replay, split);
    }
}
