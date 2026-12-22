//! Exact dimensionless rates: independent arithmetic, telescoping, and limits.

use forl_clock::{IntegralRate, RateError, SimDurationNs, SimTimeNs};

fn rate(amount: u64, period: i64, anchor: i64) -> IntegralRate {
    IntegralRate::new(amount, SimDurationNs(period), SimTimeNs(anchor)).unwrap()
}

fn integrate(sample: &IntegralRate, start: i64, end: i64) -> Result<u64, RateError> {
    sample.integrate(SimTimeNs(start), SimTimeNs(end))
}

#[test]
fn small_intervals_match_independent_quantum_crossing_enumeration() {
    for amount in 0_u64..=7 {
        for period in 1_i64..=5 {
            for anchor in [-5_i64, 0, 4] {
                let sample = rate(amount, period, anchor);
                for start in -7_i64..=7 {
                    for end in start..=7 {
                        // Enumerate the rational grain boundaries directly.
                        // These bounds cover every possible grain index for
                        // this small domain, including negative coordinates.
                        let lower = i128::from(start) * i128::from(amount);
                        let upper = i128::from(end) * i128::from(amount);
                        let expected = (-100_i128..=100)
                            .filter(|&grain| {
                                let crossing = i128::from(anchor) * i128::from(amount)
                                    + grain * i128::from(period);
                                lower < crossing && crossing <= upper
                            })
                            .count();
                        assert_eq!(
                            integrate(&sample, start, end),
                            Ok(u64::try_from(expected).unwrap()),
                            "amount={amount}, period={period}, anchor={anchor}, start={start}, end={end}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn partitions_telescope_without_mutable_carry_or_query_order_dependence() {
    let cuts: [i64; 9] = [-25, -18, -7, -1, 0, 1, 7, 19, 44];
    for amount in [0_u64, 1, 7, 96] {
        for period in [1_i64, 3, 7, 11, i64::MAX] {
            for anchor in [i64::MIN, -13, 0, 19, i64::MAX] {
                let sample = rate(amount, period, anchor);
                let before = sample.digest();
                let whole = integrate(&sample, cuts[0], cuts[cuts.len() - 1]).unwrap();
                let pieces: Vec<u64> = cuts
                    .windows(2)
                    .map(|pair| integrate(&sample, pair[0], pair[1]).unwrap())
                    .collect();
                assert_eq!(pieces.iter().copied().sum::<u64>(), whole);
                for split in cuts {
                    let left = integrate(&sample, cuts[0], split).unwrap();
                    let right = integrate(&sample, split, cuts[cuts.len() - 1]).unwrap();
                    assert_eq!(left.checked_add(right), Some(whole));
                }
                for (index, pair) in cuts.windows(2).enumerate().rev() {
                    assert_eq!(integrate(&sample, pair[0], pair[1]), Ok(pieces[index]));
                }
                assert_eq!(sample.digest(), before);
            }
        }
    }
}

#[test]
fn full_time_axis_and_extreme_anchors_preserve_exact_counts() {
    assert_eq!(
        integrate(&rate(1, 1, i64::MAX), i64::MIN, i64::MAX),
        Ok(u64::MAX)
    );
    assert_eq!(
        integrate(&rate(0, i64::MAX, i64::MAX), i64::MIN, i64::MAX),
        Ok(0)
    );
    let dense = rate(u64::MAX, i64::MAX, i64::MIN);
    assert_eq!(integrate(&dense, i64::MAX - 1, i64::MAX), Ok(2));
    assert_eq!(integrate(&dense, i64::MAX - 2, i64::MAX - 1), Ok(3));
    assert_eq!(integrate(&dense, i64::MIN, -1), Ok(u64::MAX));
    assert_eq!(integrate(&rate(1, i64::MAX, 0), i64::MIN, i64::MAX), Ok(3));
    assert_eq!(
        integrate(&rate(1, i64::MAX, i64::MIN), i64::MIN, i64::MAX),
        Ok(2)
    );
}

#[test]
fn counts_larger_than_u64_are_typed_refusals() {
    let sample = rate(u64::MAX, 1, 0);
    assert_eq!(integrate(&sample, 0, 1), Ok(u64::MAX));
    assert_eq!(integrate(&sample, 0, 2), Err(RateError::CountOverflow));
    assert_eq!(
        integrate(&rate(2, 1, 0), i64::MIN, i64::MAX),
        Err(RateError::CountOverflow)
    );
    assert_eq!(
        integrate(&rate(u64::MAX, i64::MAX, i64::MIN), i64::MIN, i64::MAX),
        Err(RateError::CountOverflow)
    );
    assert_eq!(RateError::CountOverflow.refusal_code(), None);
}

#[test]
fn empty_intervals_are_zero_and_reversed_intervals_are_typed_refusals() {
    let sample = rate(u64::MAX, 1, i64::MIN);
    for at in [i64::MIN, -1, 0, 1, i64::MAX] {
        assert_eq!(integrate(&sample, at, at), Ok(0));
    }
    let error = RateError::ReversedInterval {
        start: SimTimeNs(5),
        end: SimTimeNs(-2),
    };
    assert_eq!(integrate(&sample, 5, -2), Err(error));
    assert_eq!(error.refusal_code(), None);
}

#[test]
fn positive_period_is_required_and_parameters_are_preserved() {
    for period in [0, -1, i64::MIN] {
        let error = IntegralRate::new(1, SimDurationNs(period), SimTimeNs(0)).unwrap_err();
        assert!(matches!(error, RateError::Time(_)));
        assert_eq!(error.refusal_code(), Some(109));
    }
    let sample = rate(17, 23, -29);
    assert_eq!(sample.amount_per_period(), 17);
    assert_eq!(sample.period(), SimDurationNs(23));
    assert_eq!(sample.anchor(), SimTimeNs(-29));
}

#[test]
fn anchor_phase_controls_quantization_and_digest_binds_all_parameters() {
    let sample = rate(7, 11, -3);
    assert_eq!(sample.digest(), rate(7, 11, -3).digest());
    for changed in [rate(8, 11, -3), rate(7, 12, -3), rate(7, 11, -2)] {
        assert_ne!(sample.digest(), changed.digest());
    }
    assert_eq!(integrate(&sample, 0, 1), Ok(1));
    assert_eq!(integrate(&rate(7, 11, -2), 0, 1), Ok(0));

    // Moving the anchor by a whole period changes its identity, while
    // adding the same integer cumulative offset at both interval endpoints.
    let shifted = rate(7, 11, 8);
    assert_ne!(sample.digest(), shifted.digest());
    for (start, end) in [(-20, -7), (-7, 0), (0, 1), (1, 11), (-20, 29)] {
        assert_eq!(
            integrate(&sample, start, end),
            integrate(&shifted, start, end)
        );
    }
}
