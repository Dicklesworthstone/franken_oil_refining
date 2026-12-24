//! A shorter way to the end of a repeated calculation: Anderson's mixing (Journal of the ACM 12, 547, 1965).
//!
//! A calculation that is repeated with its own result ends where it changes nothing. How it moved the last few times says roughly where that is. The next round
//! starts from there and not from the last result. The end stays the same, because only a round of the calculation itself can say that nothing changes any more.

use std::collections::VecDeque;

/// How many of the last moves are kept.
/// numbers: solver
const KEPT: usize = 8;
/// A move that adds less than this part of its own square to the ones before it says nothing new.
/// numbers: solver
const NOTHING_NEW: f64 = 1e-12;

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// `a` less `part` times `b`.
fn less(a: &mut [f64], part: f64, b: &[f64]) {
    a.iter_mut().zip(b).for_each(|(a, b)| *a -= part * b);
}

#[derive(Default)]
pub(super) struct Mixing {
    /// How far the last round moved, and where it ended.
    last: Option<[Vec<f64>; 2]>,
    /// By how much both changed from round to round, the newest first.
    moves: VecDeque<[Vec<f64>; 2]>,
}

impl Mixing {
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    /// Where the next round should start after one that went from `from` to `to`.
    pub fn next(&mut self, from: &[f64], to: Vec<f64>) -> Vec<f64> {
        let mut moved = to.clone();
        less(&mut moved, 1.0, from);
        if let Some([before_moved, before_to]) = &self.last {
            let mut change = [moved.clone(), to.clone()];
            less(&mut change[0], 1.0, before_moved);
            less(&mut change[1], 1.0, before_to);
            self.moves.push_front(change);
            self.moves.truncate(KEPT);
        }
        // The mixture of all rounds whose move is the shortest: one move after the other, each made square to those before it.
        let (mut rest, mut goal) = (moved.clone(), to.clone());
        let mut square: Vec<([Vec<f64>; 2], f64)> = Vec::with_capacity(KEPT);
        for step in &self.moves {
            let [mut a, mut b] = step.clone();
            let all = dot(&a, &a);
            for ([c, d], size) in &square {
                let part = dot(&a, c) / size;
                less(&mut a, part, c);
                less(&mut b, part, d);
            }
            let size = dot(&a, &a);
            // Also false where a number is none.
            if size > NOTHING_NEW * all {
                let part = dot(&rest, &a) / size;
                less(&mut rest, part, &a);
                less(&mut goal, part, &b);
                square.push(([a, b], size));
            }
        }
        self.last = Some([moved, to]);
        goal
    }
}

#[cfg(test)]
mod tests {
    use super::Mixing;

    /// Repeated by itself, this comes a tenth closer to its end with each round.
    fn round(x: &[f64]) -> Vec<f64> {
        let rows = [[0.9, 0.05, 0.0], [0.0, 0.8, 0.1], [0.0, 0.0, -0.5]];
        let row = |(row, more): (&[f64; 3], f64)| super::dot(row, x) + more;
        rows.iter().zip([1.0, 2.0, 3.0]).map(row).collect()
    }

    const END: [f64; 3] = [15.5, 11.0, 2.0];

    fn off(x: &[f64]) -> f64 {
        let each = x.iter().zip(&END).map(|(a, b)| (a - b).abs());
        each.fold(0.0, f64::max)
    }

    /// A calculation in straight lines has ended after one round more than it has numbers.
    #[test]
    fn three_numbers_end_after_four_rounds() {
        assert!(off(&round(&END)) < 1e-12);
        let (mut mixing, mut x, mut plain) = (Mixing::default(), vec![0.0; 3], vec![0.0; 3]);
        for _ in 0..4 {
            let to = round(&x);
            x = mixing.next(&x, to);
            plain = round(&plain);
        }
        assert!(off(&x) < 1e-9, "{x:?}");
        assert!(off(&plain) > 5.0, "{plain:?}");
        // At the end nothing moves any more, and that is no direction.
        let to = round(&x);
        assert!(off(&mixing.next(&x, to)) < 1e-9);
    }

    #[test]
    fn after_forgetting_it_goes_on_from_the_last_result() {
        let mut mixing = Mixing::default();
        let mut x = vec![0.0; 3];
        for _ in 0..2 {
            let to = round(&x);
            x = mixing.next(&x, to);
        }
        assert_ne!(x, round(&round(&[0.0; 3])));
        mixing.forget();
        let to = round(&x);
        assert_eq!(mixing.next(&x, to.clone()), to);
    }
}
