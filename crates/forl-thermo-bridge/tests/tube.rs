//! The mean difference of temperature between two streams that pass each other at a wall (RC-33.63).

use forl_thermo_bridge::tube::mean_difference;

/// Along the heat that has passed, one over the difference is the wall that each piece needs. The mean follows from their sum, here by Simpson's rule.
#[test]
fn the_mean_difference_is_that_of_many_small_pieces() {
    const PIECES: u32 = 20_000;
    for [one, other] in [[80.0, 20.0], [20.0, 80.0], [150.0, 5.0], [40.0, 39.0]] {
        let wall = |i: u32| 1.0 / (one + (other - one) * f64::from(i) / f64::from(PIECES));
        let inner: f64 = (1..PIECES)
            .map(|i| if i % 2 == 1 { 4.0 } else { 2.0 } * wall(i))
            .sum();
        let whole = (wall(0) + inner + wall(PIECES)) / (3.0 * f64::from(PIECES));
        let found = mean_difference([one, other]);
        assert!((found * whole - 1.0).abs() < 1e-9, "{one} {other}: {found}");
        assert!(found > one.min(other) && found < f64::midpoint(one, other));
    }
    assert_eq!(mean_difference([7.0, 7.0]), 7.0);
}

/// Close to equal differences the logarithm gives way to a series. Both say the same where they meet.
#[test]
fn the_series_meets_the_logarithm() {
    let [below, above] = [0.009_999_999, 0.010_000_001].map(|x: f64| {
        let found = mean_difference([50.0 * (1.0 + x), 50.0 * (1.0 - x)]);
        // x over its inverse hyperbolic tangent
        found / 50.0 * (x.atanh() / x)
    });
    assert!(
        (below - 1.0).abs() < 1e-13 && (above - 1.0).abs() < 1e-13,
        "{below} {above}"
    );
}
