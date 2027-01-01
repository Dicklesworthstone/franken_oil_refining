//! Spike B (BD-096): the family is the frozen one, the check finds what is wrong with an answer, and the verdict on BET-06
//! follows from the results by the rule of §66.3.

use spike_b_lp::check::{Findings, Status, check};
use spike_b_lp::family::{COLS, Case, Column, ONE, ROW_FAMILIES, ROWS, SEED};
use spike_b_lp::judge::{CASES, LIMIT_NS, Matrix, Timed, Verdict, judge};
use spike_b_lp::solvers::{Handed, TIMED, solve};

const FROZEN: &str = include_str!("../catalogue.tsv");
const REFERENCE: &str = include_str!("../reference.txt");
const MS: u64 = 1_000_000;

fn frozen() -> Vec<Vec<&'static str>> {
    let lines = FROZEN.lines().filter(|line| !line.starts_with('#'));
    lines.map(|line| line.split('\t').collect()).collect()
}

/// Sell as much as possible of 10 thousand barrels at 50 dollars, of which a tank gives 4 and a purchase at 20 dollars the rest,
/// at most 5. The best is to sell 9: 450 for the sale, 100 for the purchase.
fn small() -> (Case, f64) {
    let one = i64::from(ONE);
    let column = |cost, most, part| Column {
        cost,
        most: Some(most),
        parts: vec![(0, part)],
    };
    let case = Case {
        number: 0,
        columns: vec![column(-5000, 10_000, -one), column(2000, 5_000, one)],
        rows: vec![(Some(-4000 * one), Some(-4000 * one))],
    };
    (case, -350.0)
}

fn small_check(x: &[f64]) -> Findings {
    let (case, best) = small();
    check(&case, best, Status::Optimal, x)
}

#[test]
fn generator_deterministic_by_seed() {
    assert_eq!(Case::new(7), Case::new(7));
    assert_ne!(Case::new(7).columns, Case::new(8).columns);
    assert_ne!(Case::new(7).rows, Case::new(8).rows);
    assert_eq!(Case::new(7).digest(), Case::new(7).digest());
}

/// Every problem is the one whose digest was published before the first was timed, and each has a reference.
#[test]
fn catalogue_frozen_before_timing() {
    let frozen = frozen();
    assert_eq!(frozen.len(), CASES);
    assert_eq!(REFERENCE.lines().count(), CASES);
    for ((number, cells), reference) in (0_u64..).zip(&frozen).zip(REFERENCE.lines()) {
        let case = Case::new(number);
        assert_eq!((case.rows.len(), case.columns.len()), (ROWS, COLS));
        let (count, least, most) = case.coefficients();
        let said = [
            number.to_string(),
            (SEED + number).to_string(),
            count.to_string(),
            least.to_string(),
            most.to_string(),
            case.digest(),
        ];
        assert_eq!(cells, &said, "problem {number}");
        assert!(
            reference.starts_with(&format!("{number} optimal ")),
            "reference {number}"
        );
    }
    assert_eq!(ROW_FAMILIES.iter().map(|(_, n)| n).sum::<usize>(), ROWS);
}

/// One coefficient, one price or one limit elsewhere is another digest.
#[test]
fn a_changed_problem_has_another_digest() {
    let case = Case::new(0);
    let mut other = case.clone();
    other.columns[40].parts[0].1 += 1;
    assert_ne!(case.digest(), other.digest());
    let mut other = case.clone();
    other.columns[40].cost += 1;
    assert_ne!(case.digest(), other.digest());
    let mut other = case.clone();
    other.rows[3].1 = None;
    assert_ne!(case.digest(), other.digest());
}

#[test]
fn checker_rejects_wrong_status() {
    let (case, best) = small();
    assert!(check(&case, best, Status::Optimal, &[9.0, 5.0]).valid);
    for status in [Status::Infeasible, Status::Unbounded, Status::Stopped] {
        assert!(
            !check(&case, best, status, &[9.0, 5.0]).valid,
            "{status:?} with the right numbers"
        );
    }
    assert!(!check(&case, best, Status::Optimal, &[9.0]).valid);
    assert!(!check(&case, best, Status::Optimal, &[9.0, f64::NAN]).valid);
}

#[test]
fn residual_1e6_and_objective_0_05pct() {
    // The row's size is what flows through it, 9 thousand barrels. Half of the tolerance passes, and twice of it does not.
    assert!(small_check(&[9.0 + 4.5e-6, 5.0]).valid);
    let broken = small_check(&[9.0 + 1.8e-5, 5.0]);
    assert!(!broken.valid && broken.row > 1e-6 && broken.objective < 5e-4);
    let broken = small_check(&[9.0 - 1.8e-5, 5.0]);
    assert!(
        !broken.valid && broken.row > 1e-6,
        "too little in a balance"
    );
    // Beyond a bound of a column, with the row in order.
    let beyond = small_check(&[9.0 + 2e-5, 5.0 + 2e-5]);
    assert!(!beyond.valid && beyond.column > 1e-6 && beyond.row < 1e-12);
    // Feasible and too dear: each thousand barrels less costs 30 of 350.
    let dear = |part: f64| small_check(&[9.0 - part, 5.0 - part]);
    assert!(dear(0.0055).valid && dear(0.0055).objective > 4.5e-4);
    assert!(!dear(0.0062).valid && dear(0.0062).row < 1e-12);
}

/// The honest control: each solver, with the settings with which it is timed, solves the small problem right.
#[test]
fn every_solver_solves_a_small_problem() {
    let (case, best) = small();
    let handed = Handed::new(&case);
    for (name, solver) in TIMED {
        let answer = solve(solver, &handed);
        let found = check(&case, best, answer.status, &answer.x);
        assert!(found.valid, "{name}: {:?} {found:?}", answer.status);
    }
}

fn matrix(solver: &str, admitted: bool, results: Vec<Timed>) -> Matrix {
    Matrix {
        solver: solver.into(),
        admitted,
        results,
    }
}

/// All problems right: `slow` of them in `slow_ms`, and the others in `ms`.
fn right(ms: u64, slow: usize, slow_ms: u64) -> Vec<Timed> {
    let took = |n| if n < slow { slow_ms } else { ms };
    let all = (0..CASES).map(|n| Timed {
        wall_ns: took(n) * MS,
        valid: true,
    });
    all.collect()
}

fn holds(solver: &str) -> Verdict {
    Verdict::Holds {
        solver: solver.into(),
    }
}

#[test]
fn invalid_counts_as_miss() {
    let mut results = right(10, 0, 0);
    assert_eq!(judge(&[matrix("a", true, results.clone())]), holds("a"));
    results[200].valid = false;
    let one_wrong = matrix("a", true, results);
    let all = one_wrong.summary();
    assert_eq!((all.solves, all.misses), (CASES, 1));
    assert!(matches!(
        judge(std::slice::from_ref(&one_wrong)),
        Verdict::Open { .. }
    ));
    // Another solver that is right every time still decides, though it is slower.
    let other = matrix("b", true, right(90, 0, 0));
    assert_eq!(judge(&[one_wrong, other]), holds("b"));
}

#[test]
fn incomplete_matrix_cannot_discharge() {
    let mut short = right(10, 0, 0);
    short.pop();
    assert!(matches!(
        judge(&[matrix("a", true, short.clone())]),
        Verdict::Open { .. }
    ));
    // Nor does it let the simplex be pulled forward, since the solver that has not finished might be the fast one.
    let slow = matrix("b", true, right(500, 0, 0));
    assert!(matches!(
        judge(&[slow.clone(), matrix("a", true, short)]),
        Verdict::Open { .. }
    ));
    assert_eq!(judge(&[slow]), Verdict::PulledForward);
    assert!(matches!(judge(&[]), Verdict::Open { .. }));
}

#[test]
fn clarabel_only_pass_does_not_discharge() {
    let clarabel = matrix("clarabel", false, right(5, 0, 0));
    assert!(matches!(
        judge(std::slice::from_ref(&clarabel)),
        Verdict::Open { .. }
    ));
    let slow = matrix("fsci-opt/simplex", true, right(400, 0, 0));
    assert_eq!(judge(&[clarabel, slow]), Verdict::PulledForward);
}

#[test]
fn threshold_36_5s_equals_mean_100ms() {
    assert_eq!(LIMIT_NS * CASES as u64, 36_500 * MS);
    let at = matrix("a", true, right(100, 0, 0));
    assert!((at.summary().mean_ns * CASES as f64 - 36.5e9).abs() < 1.0);
    assert_eq!(judge(&[at]), holds("a"));
    let mut over = right(100, 0, 0);
    over[0].wall_ns += 1;
    assert_eq!(judge(&[matrix("a", true, over)]), Verdict::PulledForward);
}

#[test]
fn median_ok_mean_over_pulls_forward() {
    // 200 problems in 90 ms and 165 in 160 ms: 44.4 s for the year.
    let some_slow = matrix("a", true, right(90, 165, 160));
    let all = some_slow.summary();
    assert_eq!(all.median_ns, 90 * MS);
    assert!((all.mean_ns / 1e6 - 121.64).abs() < 0.01);
    assert!((all.mean_ns * CASES as f64 - 44.4e9).abs() < 1.0);
    assert_eq!(judge(&[some_slow]), Verdict::PulledForward);
}

#[test]
fn median_over_mean_ok_pulls_forward() {
    let most_slow = matrix("a", true, right(1, 200, 110));
    let all = most_slow.summary();
    assert!(all.median_ns > LIMIT_NS && all.mean_ns <= LIMIT_NS as f64);
    assert_eq!(judge(&[most_slow]), Verdict::PulledForward);
}

#[test]
fn both_at_or_under_100_holds() {
    let a = matrix("a", true, right(99, 10, 130));
    assert!(a.summary().mean_ns <= LIMIT_NS as f64);
    // The faster of two that hold is named.
    let b = matrix("b", true, right(20, 0, 0));
    assert_eq!(judge(std::slice::from_ref(&a)), holds("a"));
    assert_eq!(judge(&[a, b]), holds("b"));
}
