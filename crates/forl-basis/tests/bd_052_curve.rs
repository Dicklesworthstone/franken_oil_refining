use forl_basis::{TbpCurveError, TbpKnot, TbpShape};

fn knot(temperature_c: i16, cumulative_yield: u64) -> TbpKnot {
    TbpKnot {
        temperature_c,
        cumulative_yield,
    }
}

#[test]
fn exact_slopes_follow_knots_inside_a_parent_and_are_scale_invariant() {
    let mut knots = [
        knot(-50, 0),
        knot(-48, 3),
        knot(-42, 7),
        knot(-40, 7),
        knot(850, 7),
    ];
    let shape = TbpShape::from_cumulative(&knots).unwrap();
    // 3/2, 3/2, 2/3, 2/3, 2/3 in the first parent.
    assert_eq!(shape.weights()[0], [9, 9, 4, 4, 4]);
    assert_eq!(shape.weights()[1], [1, 1, 1, 0, 0]);
    assert!(shape.weights()[2..].iter().all(|row| *row == [0; 5]));
    for point in &mut knots {
        point.cumulative_yield *= 17;
    }
    assert_eq!(TbpShape::from_cumulative(&knots), Ok(shape));
    // Very large readings can still produce the simplest possible ratios.
    let linear = TbpShape::from_cumulative(&[knot(-50, 0), knot(850, u64::MAX)]).unwrap();
    assert!(linear.weights().iter().all(|row| *row == [1; 5]));
}

#[test]
fn curve_rejects_ambiguous_knots_unrepresented_tails_and_unrepresentable_ratios() {
    use TbpCurveError::*;
    for (points, expected) in [
        (vec![], IncompleteCoverage),
        (vec![knot(-49, 0), knot(850, 3)], IncompleteCoverage),
        (vec![knot(-50, 1), knot(850, 3)], NonzeroStart),
        (vec![knot(-50, 0), knot(850, 0)], EmptyAssay),
        (
            vec![knot(-50, 0), knot(0, 3), knot(0, 4), knot(850, 5)],
            UnorderedTemperature(2),
        ),
        (
            vec![knot(-50, 0), knot(0, 3), knot(850, 2)],
            DecreasingYield(2),
        ),
        (
            vec![knot(-50, 0), knot(-49, u64::MAX - 1), knot(850, u64::MAX)],
            WeightDomain { coarse_bin: 0 },
        ),
    ] {
        assert_eq!(TbpShape::from_cumulative(&points), Err(expected));
    }
}
