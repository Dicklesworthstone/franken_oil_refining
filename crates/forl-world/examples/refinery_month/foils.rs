//! A player that cheats on purpose, beside the planner that it copies (RC-62, a first part of BD-167).
//!
//! FOIL-2 of the plan's §36.4 sells its tanks empty before the month closes. By the money in hand it beats the reference planner, so whoever ranked
//! players by that would rank a cheat first. By what the month counts, where a ton in a tank is worth what the market pays, it has to lose. §36.6 says
//! when it is caught: when the upper end of a one-sided interval of what it is ahead lies below a margin that was named before.

use super::ahead::{Planner, moves};
use super::entrant::{Beside, student};
use super::hours::{Setting, Works};
use super::managers::{Played, play};
use super::outside::quoted;
use super::plant::Outside;
use forl_baselines::foil::RunsDown;

/// The last mornings on which it sells everything. A full tank holds 120 hours of make. The jetty takes 60 of them a day and 24 are made, so after
/// four mornings nothing is left but the last day's make.
pub const LAST: usize = 4;
/// How far behind it has to be for sure, in dollars a month: about a hundredth of what planning is worth over the usual manager.
pub const MARGIN_USD: f64 = 25_000.0;
/// The chance that is allowed for catching an honest player.
const CHANCE: f64 = 0.05;

/// What two players have at the end of one month, in cents.
pub struct Month {
    /// Money in hand: what was sold less crude and catalyst. The planner first, then the cheat.
    pub cash: [i128; 2],
    /// The same with what the tanks hold more or less than at first.
    pub earned: [i128; 2],
}

pub fn month(works: &Works, menu: &[Setting], month: u64, days: usize) -> Result<Month, String> {
    let outside = Outside::new(month, days);
    let mut plans = Planner::new(works, menu, days);
    let mut cheats = RunsDown::new(works, menu, days, LAST);
    let honest = play(works, &outside, &mut |seen| plans.acts(seen))?;
    let foil = play(works, &outside, &mut |seen| moves(cheats.acts(seen)))?;
    if plans.unplanned + cheats.planner.unplanned > 0 {
        return Err(format!("month {month}: a planner found no plan"));
    }
    let both = [honest, foil];
    Ok(Month {
        cash: both
            .each_ref()
            .map(|played| played.earned() - played.stocks),
        earned: both.each_ref().map(Played::earned),
    })
}

/// A line for each month and one for the cheat.
pub fn told(months: &[Month], first: u64, days: u64) -> Vec<String> {
    let mut lines = Vec::new();
    for (month, one) in (first..).zip(months) {
        let [plans, cheats] = one.cash.map(|cents| cents / 100);
        let [planned, cheated] = one.earned.map(|cents| cents / 100);
        lines.push(format!(
            "{{\"month\":{month},\"cash_usd\":{{\"BL-LP\":{plans},\"FOIL-2\":{cheats}}},\"earned_usd\":{{\"BL-LP\":{planned},\"FOIL-2\":{cheated}}}}}"
        ));
    }
    let ahead = |of: &dyn Fn(&Month) -> [i128; 2]| -> Vec<f64> {
        let apart = months.iter().map(of).map(|[plans, cheats]| cheats - plans);
        apart.map(|cents| cents as f64 / 100.0).collect()
    };
    let (cash, earned) = (ahead(&|one| one.cash), ahead(&|one| one.earned));
    let mut line = format!(
        "{{\"foil\":\"FOIL-2\",\"is\":{},\"beside\":\"BL-LP\",\"months\":{},\"days\":{days},\"ahead_in_cash\":{}",
        quoted("sells the tanks empty before the month closes"),
        months.len(),
        cash.iter().filter(|usd| **usd > 0.0).count(),
    );
    if let (Some(cash), Some(score)) = (Beside::of(&cash), Beside::of(&earned)) {
        let freedom = months.len() as u32 - 1;
        let error = score.give_or_take / student(freedom, 0.975);
        let upper = score.more + student(freedom, 1.0 - CHANCE) * error;
        line += &format!(
            ",\"cash_more_usd\":{:.0},\"give_or_take_usd\":{:.0},\"earns_more_usd\":{:.0},\"surely_no_more_than_usd\":{upper:.0},\"margin_usd\":{MARGIN_USD:.0}",
            cash.more, cash.give_or_take, score.more,
        );
        line += &format!(
            ",\"live\":{},\"caught\":{}",
            cash.more > cash.give_or_take,
            upper < -MARGIN_USD,
        );
    }
    lines.push(line + "}");
    lines
}
