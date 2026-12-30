//! What it is worth to the planner to choose from every setting that somebody has worked out, and not from a menu of eight (RC-53).
//!
//! The menu was drawn up by hand. An AI agent that played ten months against the planner looked at other settings before it began, ran one of them in every
//! month, and was ahead in all nine that it played (`evidence/RC-49`). A long list does not fit in the planner's table, so the solver brings in a setting only
//! where the prices of its plan say that it pays (`forl_opt::horizon::Among`). The plan is then proved for the whole list.
//!
//! A ceiling holds for the settings that it counts with. So there are two: over the menu, and over the whole list.

use super::ahead::{Ceiling, Planner};
use super::entrant::Beside;
use super::hours::{Setting, Works};
use super::managers::{Played, play};
use super::plant::Outside;
use std::time::{Duration, Instant};

/// A month that the planner played twice.
pub struct Wide {
    pub month: u64,
    /// What it earned and what nobody could have passed, cents: with the menu, and with the whole list.
    pub earned: [i128; 2],
    pub most: [i128; 2],
    /// Mornings without a plan.
    pub unplanned: [usize; 2],
    /// The settings that ran with the whole list, and for how many hours each.
    pub ran: Vec<(Setting, u32)>,
    pub took: [Duration; 2],
}

/// The menu, and behind it every other setting that was worked out and runs. How hot the hydrotreater runs is no part of the list: the planner sets that itself.
pub fn list(works: &Works, menu: &[Setting]) -> Vec<Setting> {
    let mut list = menu.to_vec();
    let known = works.known().into_iter().map(|(setting, _)| setting);
    list.extend(known.filter(|setting| setting.inlet == 0 && !menu.contains(setting)));
    list
}

pub fn wide(
    works: &Works,
    menu: &[Setting],
    list: &[Setting],
    month: u64,
    days: usize,
) -> Result<Wide, String> {
    let outside = Outside::new(month, days);
    let ahead = |menu: &[Setting]| -> Result<(Played, i128, usize, Duration), String> {
        let start = Instant::now();
        let mut planner = Planner::new(works, menu, days);
        let played = play(works, &outside, &mut |seen| planner.acts(seen))?;
        let took = start.elapsed();
        let most = Ceiling::new(works, menu, &outside)?.over(&played)?.most;
        Ok((played, most, planner.unplanned, took))
    };
    let (short, long) = (ahead(menu)?, ahead(list)?);
    let mut ran = Vec::new();
    for part in long.0.ran.iter().filter(|part| part.hours > 0) {
        match ran.iter_mut().find(|(setting, _)| *setting == part.setting) {
            Some((_, hours)) => *hours += part.hours,
            None => ran.push((part.setting, part.hours)),
        }
    }
    Ok(Wide {
        month,
        earned: [short.0.earned(), long.0.earned()],
        most: [short.1, long.1],
        unplanned: [short.2, long.2],
        ran,
        took: [short.3, long.3],
    })
}

pub fn told(month: &Wide) -> String {
    let ran = month.ran.iter();
    let ran = ran.map(|(setting, hours)| format!("\"{setting}\":{hours}"));
    let [menu, list] = [0, 1].map(|k| {
        format!(
            "{{\"earned_usd\":{},\"most_usd\":{},\"unplanned\":{},\"ms\":{}}}",
            month.earned[k] / 100,
            // Told in whole dollars that nobody passed either.
            -(-month.most[k]).div_euclid(100),
            month.unplanned[k],
            month.took[k].as_millis()
        )
    });
    format!(
        "{{\"month\":{},\"menu\":{menu},\"list\":{list},\"list_ran_hours\":{{{}}}}}",
        month.month,
        ran.collect::<Vec<_>>().join(",")
    )
}

/// How much more the planner earned with the whole list, and how much higher the ceiling is, dollars a month with the 95% interval around the mean. Nothing for
/// less than two months.
pub fn mean(months: &[Wide], menu: usize, list: usize) -> Option<String> {
    let more = |of: &dyn Fn(&Wide) -> [i128; 2]| {
        let more = months.iter().map(|month| {
            let [short, long] = of(month);
            (long - short) as f64 / 100.0
        });
        Beside::of(&more.collect::<Vec<_>>())
    };
    let (earned, most) = (more(&|month| month.earned)?, more(&|month| month.most)?);
    let ahead = months
        .iter()
        .filter(|month| month.earned[1] > month.earned[0]);
    Some(format!(
        "{{\"months\":{},\"menu\":{menu},\"list\":{list},\"list_earns_more_usd\":{:.0},\"give_or_take_usd\":{:.0},\"months_with_more\":{},\
         \"ceiling_higher_usd\":{:.0},\"ceiling_give_or_take_usd\":{:.0}}}",
        months.len(),
        earned.more,
        earned.give_or_take,
        ahead.count(),
        most.more,
        most.give_or_take
    ))
}
