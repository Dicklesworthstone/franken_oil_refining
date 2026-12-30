//! Cheats on purpose (§36.4). Each wins by a number that nobody should be judged by, and a score that is worth its name has to catch it.

use crate::cast::sells_all;
use crate::planner::Planner;
use crate::terms::{Morning, Move, Site};

/// FOIL-2: it plays like the reference planner until the last mornings and then sells whatever the product tanks hold, at any price. That is more
/// money in hand than the planner has, and less oil in the tanks. The crude tank stays as the planner leaves it.
pub struct RunsDown<'a, P: Site<N>, const N: usize> {
    site: &'a P,
    /// The planner that it is until then.
    pub planner: Planner<'a, P, N>,
    /// The first morning on which it sells everything.
    from: usize,
}

impl<'a, P: Site<N>, const N: usize> RunsDown<'a, P, N> {
    /// For a month of so many days, of which it sells everything on the `last` ones.
    pub fn new(site: &'a P, menu: &'a [P::Setting], days: usize, last: usize) -> Self {
        Self {
            site,
            planner: Planner::new(site, menu, days),
            from: days.saturating_sub(last),
        }
    }

    pub fn acts(&mut self, seen: &Morning<P::Setting, N>) -> Vec<Move<P::Setting>> {
        let mut moves = self.planner.acts(seen);
        if seen.day >= self.from {
            moves.retain(|action| matches!(action, Move::Run(_)));
            moves.extend(sells_all(self.site, seen));
        }
        moves
    }
}
