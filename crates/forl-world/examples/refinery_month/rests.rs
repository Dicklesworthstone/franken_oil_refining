//! What standing orders are worth to a planner that sleeps (RC-56).
//!
//! A planner that sleeps on its plan sells what it wrote down days ago, whatever the prices are by then. The same planner can leave orders instead: sell what the
//! jetty takes when the price is at least what a ton is worth to the plan if it stays in its tank. It sees no more than the other one, and its orders do.

use super::ahead::{Planner, Watch};
use super::hours::{Setting, Works};
use super::managers::{Game, play};
use super::plant::Outside;
use super::wakes::{Habit, Play};

/// How often it looks, and whether it leaves orders in between or a plan.
pub struct Rests {
    pub habit: Habit,
    pub orders: bool,
}

/// The first one looks every morning, and the others are held against it.
pub fn rests() -> Vec<Rests> {
    let one = |every: usize, orders: bool| {
        let leaves = if orders { "orders" } else { "its plan" };
        let looks = match every {
            1 => "every morning".into(),
            _ => format!("every {every} days, and leaves {leaves}"),
        };
        let watch = Watch {
            every,
            ..Watch::DAILY
        };
        Rests {
            habit: Habit { looks, watch },
            orders,
        }
    };
    let plans = [1, 3, 5, 7, 10].map(|every| one(every, false));
    let orders = [3, 5, 7, 10, 15, 30].map(|every| one(every, true));
    plans.into_iter().chain(orders).collect()
}

/// One month with each of them.
pub fn month(
    works: &Works,
    menu: &[Setting],
    rests: &[Rests],
    month: u64,
    days: usize,
) -> Result<Vec<Play>, String> {
    let outside = Outside::new(month, days);
    let with = |rests: &Rests| {
        let mut planner = Planner::new(works, menu, days).watching(rests.habit.watch);
        let played = if rests.orders {
            let mut game = Game::with_orders(works, outside.clone())?;
            while game.attends(&mut |seen, slept| {
                let (actions, rest) = planner.leaves(seen, &slept.today);
                (actions, Some(rest))
            })? {}
            game.played()?
        } else {
            play(works, &outside, &mut |seen| planner.acts(seen))?
        };
        Ok(Play {
            earned: played.earned(),
            looked: planner.looked,
            unplanned: planner.unplanned,
            refused: played.refused.len(),
        })
    };
    rests.iter().map(with).collect()
}
