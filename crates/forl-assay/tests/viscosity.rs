//! The rules of `forl_assay::viscosity` as such. What they are worth is another question: `tests/mixtures.rs` holds them against measured mixtures.

use forl_assay::residue::{Piece, divide};
use forl_assay::viscosity::{
    Between, Measured, THINNEST, THINNEST_PART, ViscosityError, index, mixed, mixed_between,
    of_index,
};

const COLD_K: f64 = 310.928;
const WARM_K: f64 = 372.039;

fn near(a: f64, b: f64, part: f64) {
    let gap = (a / b - 1.0).abs();
    assert!(gap <= part, "{a} and {b} are {gap:e} apart");
}

#[test]
fn the_line_returns_what_was_measured_and_falls_between() {
    for [thicker, thinner] in [[1.6, 0.95], [3.4, 1.2], [80.0, 16.0], [90_000.0, 400.0]] {
        let oil = Measured::new(&[[COLD_K, thicker], [WARM_K, thinner]]).expect("an oil");
        assert_eq!(oil.at(COLD_K), Ok(thicker));
        assert_eq!(oil.at(WARM_K), Ok(thinner));
        let mut last = thicker;
        for step in 1..100 {
            let kelvin = COLD_K + (WARM_K - COLD_K) * f64::from(step) / 100.0;
            let now = oil.at(kelvin).expect("between two points");
            assert!(
                now < last && now > thinner,
                "{now} at {kelvin} K after {last}"
            );
            last = now;
        }
        // Close to a measured point the line comes close to what was measured.
        near(oil.at(COLD_K + 1e-7).expect("a point"), thicker, 1e-7);
        near(oil.at(WARM_K - 1e-7).expect("a point"), thinner, 1e-7);
    }
}

#[test]
fn an_oil_with_three_points_bends_at_the_middle_one() {
    let oil = Measured::new(&[[COLD_K, 6.7], [333.15, 3.9], [WARM_K, 1.8]]).expect("three points");
    assert_eq!(oil.at(333.15), Ok(3.9));
    let half = Measured::new(&[[COLD_K, 6.7], [333.15, 3.9]]).expect("two points");
    assert_eq!(oil.at(320.0), half.at(320.0));
}

#[test]
fn an_oil_measured_once_thins_like_its_neighbor() {
    let neighbor = Measured::new(&[[333.15, 25.5], [WARM_K, 7.32]]).expect("a neighbor");
    // An oil that is the neighbor thins to where the neighbor does.
    near(
        neighbor.thins_like([333.15, 25.5], WARM_K).expect("itself"),
        7.32,
        1e-12,
    );
    let there = neighbor.thins_like([333.15, 81.5], WARM_K).expect("warmer");
    assert!(there > 7.32 && there < 81.5);
    near(
        neighbor.thins_like([WARM_K, there], 333.15).expect("back"),
        81.5,
        1e-10,
    );
    let once = Measured::new(&[[333.15, 25.5]]).expect("one point");
    assert!(once.thins_like([333.15, 81.5], 333.15).is_err());
}

#[test]
fn a_mixture_is_its_oils_by_weight() {
    // One oil alone is that oil to the last digit, whatever stands beside it with no weight.
    assert_eq!(mixed(&[[3.0, 41.7]]), Ok(41.7));
    assert_eq!(mixed(&[[0.0, 2.0], [3.0, 41.7]]), Ok(41.7));
    assert_eq!(mixed(&[[7.0, 41.7], [0.1, 41.7], [3.0, 41.7]]), Ok(41.7));
    // Rounding refuses no mixture of the thinnest oils.
    for step in 1..200 {
        let light = 0.01 * f64::from(step);
        let cst = mixed(&[[light, THINNEST], [1.0, THINNEST + 1e-15]]).expect("thin oils");
        assert!((THINNEST..=THINNEST + 1e-15).contains(&cst));
    }
    let thin = Measured::new(&[[COLD_K, THINNEST + 1e-15], [WARM_K, THINNEST]]).expect("thin");
    assert!(thin.at(340.0).expect("between") >= THINNEST);
    let parts = [[2.0, 3.1], [5.0, 700.0], [1.0, 22_000.0]];
    let all = mixed(&parts).expect("a mixture");
    assert!(all > 3.1 && all < 22_000.0);
    let back = mixed(&[parts[2], parts[0], parts[1]]).expect("in another order");
    near(all, back, 1e-12);
    let tons = mixed(&parts.map(|[weight, cst]| [weight * 1000.0, cst])).expect("in kilograms");
    near(all, tons, 1e-12);
    // Two of them first and then the third.
    let two = mixed(&parts[..2]).expect("two");
    near(
        mixed(&[[7.0, two], parts[2]]).expect("then the third"),
        all,
        1e-12,
    );
    near(
        of_index(index(all).expect("an index")).expect("back"),
        all,
        1e-12,
    );
}

#[test]
fn an_index_divided_among_the_pieces_of_a_residue_adds_up_again() {
    let piece = |from_k, to_k, weight, gravity, cst| Piece {
        from_k,
        to_k,
        weight,
        gravity,
        holds: [index(cst).expect("an index")],
    };
    let cuts = [
        piece(675.0, 734.0, 9.0, 0.95, 7.3),
        piece(734.0, 793.0, 8.0, 0.97, 15.9),
    ];
    let residue = piece(793.0, 1400.0, 34.0, 1.04, 8_800.0);
    let below = |kelvin: f64| 1.0 - 0.33 * (-(kelvin - 793.0) / 250.0).exp();
    let pieces = divide([&cuts[0], &cuts[1]], &residue, below, &[823.15, 873.15]).expect("pieces");
    assert_eq!(pieces.len(), 3);
    let oils: Vec<[f64; 2]> = pieces
        .iter()
        .map(|p| [p.weight, of_index(p.holds[0]).expect("a viscosity")])
        .collect();
    assert!(oils.windows(2).all(|two| two[0][1] < two[1][1]), "{oils:?}");
    assert!(oils[0][1] > 15.9);
    near(mixed(&oils).expect("together"), 8_800.0, 1e-9);
}

#[test]
fn what_nobody_measured_is_refused() {
    use ViscosityError::{OutsideRange, Unmeasured, Unordered};
    let oil = Measured::new(&[[COLD_K, 6.7], [WARM_K, 1.8]]).expect("an oil");
    for kelvin in [COLD_K - 1.0, WARM_K + 1.0, f64::NAN, f64::INFINITY] {
        assert!(
            matches!(oil.at(kelvin), Err(Unmeasured { .. })),
            "{kelvin} K"
        );
        assert!(oil.thins_like([COLD_K, 9.0], kelvin).is_err());
    }
    for points in [
        &[[COLD_K, 1.8], [WARM_K, 6.7]][..],
        &[[WARM_K, 6.7], [COLD_K, 1.8]],
        &[[COLD_K, 6.7], [COLD_K, 1.8]],
        &[[COLD_K, 6.7], [WARM_K, 6.7]],
    ] {
        assert_eq!(Measured::new(points), Err(Unordered));
    }
    assert_eq!(Unordered.refusal_code(), Some(105));
    assert_eq!(OutsideRange.refusal_code(), None);
    assert_eq!(Measured::new(&[]), Err(OutsideRange));
    for cst in [
        THINNEST - 1e-9,
        0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(Measured::new(&[[COLD_K, cst]]), Err(OutsideRange));
        // A mixture knows thinner parts than the line does.
        let part = if cst == THINNEST - 1e-9 {
            THINNEST_PART - 1e-9
        } else {
            cst
        };
        assert_eq!(index(part), Err(OutsideRange));
        assert_eq!(mixed(&[[1.0, 5.0], [1.0, part]]), Err(OutsideRange));
        assert_eq!(
            mixed_between(&[[1.0, 5.0, 5.0], [1.0, part, 7.0]]),
            Err(OutsideRange)
        );
        assert_eq!(oil.thins_like([COLD_K, cst], WARM_K), Err(OutsideRange));
    }
    for kelvin in [0.0, -3.0, f64::NAN, f64::INFINITY] {
        assert_eq!(Measured::new(&[[kelvin, 5.0]]), Err(OutsideRange));
    }
    for weight in [-1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(mixed(&[[1.0, 5.0], [weight, 6.0]]), Err(OutsideRange));
    }
    assert_eq!(mixed(&[]), Err(OutsideRange));
    assert_eq!(mixed(&[[0.0, 5.0]]), Err(OutsideRange));
    assert_eq!(of_index(9.0), Err(OutsideRange));
}

#[test]
fn a_part_that_nobody_measured_counts_at_both_ends() {
    let known = [[70.0, 8.0], [28.0, 20.0]];
    let all_of = |extra: f64| mixed(&[known[0], known[1], [2.0, extra]]).unwrap();
    let measured = known.map(|[weight, cst]| [weight, cst, cst]);
    let with = |[thin, thick]: [f64; 2]| {
        mixed_between(&[measured[0], measured[1], [2.0, thin, thick]]).unwrap()
    };
    let light = with([0.5, 8.0]);
    assert_eq!([light.least, light.most], [0.5, 8.0].map(all_of));
    assert!(light.least < light.middle && light.middle < light.most);
    near(
        index(light.middle).unwrap(),
        (index(light.least).unwrap() + index(light.most).unwrap()) / 2.0,
        1e-12,
    );
    // The viscosity without the light part lies above both ends: leaving a part out errs to one side.
    assert!(mixed(&known).unwrap() > light.most);
    // The same weight leaves more open if it can be anything: 13 in 100 instead of 5.6.
    near(light.spread(), 0.055522, 1e-5);
    near(with([0.5, 1e12]).spread(), 0.130588, 1e-5);

    let same = mixed_between(&measured).unwrap();
    let whole = mixed(&known).unwrap();
    assert_eq!([same.least, same.most, same.middle], [whole; 3]);
    assert_eq!(same.spread(), 0.0);
    let one = mixed_between(&[[3.0, 5.0, 5.0]]).unwrap();
    assert_eq!(
        one,
        Between {
            least: 5.0,
            most: 5.0,
            middle: 5.0
        }
    );
    assert_eq!(
        mixed_between(&[[1.0, 7.0, 5.0]]),
        Err(ViscosityError::Unordered)
    );
    assert_eq!(mixed_between(&[]), Err(ViscosityError::OutsideRange));
}
