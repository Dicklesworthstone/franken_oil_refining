//! How often a manager has to decide, and what it costs to look less often (RC-55).
//!
//! The planner makes a plan for ten days every morning, does the first of them, and makes a new plan the next morning. Here it plays the same months
//! again and follows a plan for longer: for a fixed number of days, or until a price or a ship is not where the plan took it to be. Those are the standing orders
//! and wakes of the plan's BET-10, given to a planner and not to an AI agent. It says how much there is to lose by looking less often. It does not say what
//! an agent would lose, nor how many words it would save.

use super::ahead::{Planner, Watch};
use super::entrant::Beside;
use super::hours::{Setting, Works};
use super::managers::play;
use super::outside::quoted;
use super::plant::Outside;

/// When the planner looks up, in words and as a rule.
pub struct Habit {
    pub looks: String,
    pub watch: Watch,
}

/// Every morning comes first. The others are held against it.
pub fn habits() -> Vec<Habit> {
    let every = |days: usize| Habit {
        looks: match days {
            1 => "every morning".into(),
            _ => format!("every {days} days"),
        },
        watch: Watch {
            every: days,
            ..Watch::DAILY
        },
    };
    let ten = Watch {
        every: 10,
        price: None,
        ships: true,
    };
    let ships = Habit {
        looks: "when a ship is early or late, or after 10 days".into(),
        watch: ten,
    };
    let price = |thousandths: i128| Habit {
        looks: format!(
            "the same, or when a price is {}% off the plan's",
            thousandths / 10
        ),
        watch: Watch {
            price: Some(thousandths),
            ..ten
        },
    };
    let days = [1, 2, 3, 5, 7, 10].map(every);
    let prices = [80, 60, 40, 30, 20].map(price);
    days.into_iter().chain([ships]).chain(prices).collect()
}

pub struct Play {
    /// Cents.
    pub earned: i128,
    /// Mornings on which it made a plan.
    pub looked: usize,
    /// Mornings without a plan.
    pub unplanned: usize,
    /// Moves that were refused.
    pub refused: usize,
}

/// One month with each of the habits.
pub fn month(
    works: &Works,
    menu: &[Setting],
    habits: &[Habit],
    month: u64,
    days: usize,
) -> Result<Vec<Play>, String> {
    let outside = Outside::new(month, days);
    let with = |habit: &Habit| {
        let mut planner = Planner::new(works, menu, days).watching(habit.watch);
        let played = play(works, &outside, &mut |seen| planner.acts(seen))?;
        Ok(Play {
            earned: played.earned(),
            looked: planner.looked,
            unplanned: planner.unplanned,
            refused: played.refused.len(),
        })
    };
    habits.iter().map(with).collect()
}

/// A line for each month and then one for each habit: how often it looked up, and dollars a month beyond the planner that looks every morning, with the 95%
/// interval around the mean.
pub fn told(habits: &[Habit], plays: &[Vec<Play>], first: u64, days: u64) -> Vec<String> {
    let mut lines = Vec::new();
    for (month, with) in (first..).zip(plays) {
        let of = |number: &dyn Fn(&Play) -> String| {
            with.iter().map(number).collect::<Vec<_>>().join(",")
        };
        lines.push(format!(
            "{{\"month\":{month},\"earned_usd\":[{}],\"looked\":[{}],\"unplanned\":[{}],\"refused\":[{}]}}",
            of(&|play| (play.earned / 100).to_string()),
            of(&|play| play.looked.to_string()),
            of(&|play| play.unplanned.to_string()),
            of(&|play| play.refused.to_string()),
        ));
    }
    for (k, habit) in habits.iter().enumerate() {
        let looked: usize = plays.iter().map(|month| month[k].looked).sum();
        let more: Vec<_> = plays
            .iter()
            .map(|month| (month[k].earned - month[0].earned) as f64 / 100.0)
            .collect();
        let mut line = format!(
            "{{\"looks\":{},\"months\":{},\"days\":{days},\"looked_a_month\":{:.1}",
            quoted(&habit.looks),
            plays.len(),
            looked as f64 / plays.len() as f64,
        );
        // One month does not say how much they differ.
        if let Some(beside) = Beside::of(&more) {
            line += &format!(
                ",\"earns_more_usd\":{:.0},\"give_or_take_usd\":{:.0}",
                beside.more, beside.give_or_take
            );
        }
        lines.push(line + "}");
    }
    lines
}
