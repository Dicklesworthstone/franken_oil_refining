//! The five players that every other one is to be measured against, in the refinery's month (RC-59, a first part of BD-166).
//!
//! The plan's §36.3 names them. BL-NULL holds what runs and trades nothing. BL-SQ runs as usual and sells what it makes. BL-LP makes a linear plan every
//! morning and is the reference. BL-ORACLE makes the same plan with every price and ship in its hand. BL-RAND draws lots. All five are players of
//! `forl-baselines`, and one certificate a month says what nobody could have passed.

use super::ahead::{Ceiling, Planner, moves};
use super::entrant::{Beside, student};
use super::hours::{Setting, Works};
use super::managers::play;
use super::outside::quoted;
use super::plant::Outside;
use forl_baselines::cast::{Measure, Random, Rule};
use forl_baselines::headroom::{Headroom, headroom};

/// Their names in the plan and what they are here.
pub const CASTS: [(&str, &str); 5] = [
    ("BL-NULL", "idle"),
    ("BL-SQ", "usual"),
    ("BL-LP", "plans ahead"),
    ("BL-ORACLE", "cheats and knows all"),
    ("BL-RAND", "draws lots"),
];
/// The places of the reference, of the one that knows everything and of the one that draws lots.
const LP: usize = 2;
const ORACLE: usize = 3;
const RAND: usize = 4;

/// What lots are drawn from every morning: one of the menu's settings, and of each product nothing, half or all of what the jetty loads in a day.
pub fn measure(menu: &[Setting]) -> Measure<Setting> {
    Measure {
        settings: menu.to_vec(),
        tenths: vec![0, 5, 10],
    }
}

/// One month, in cents.
pub struct Month {
    pub earned: [i128; CASTS.len()],
    /// What a certificate allows anybody.
    pub most: i128,
}

pub fn month(works: &Works, menu: &[Setting], month: u64, days: usize) -> Result<Month, String> {
    let outside = Outside::new(month, days);
    let ceiling = Ceiling::new(works, menu, &outside)?;
    let measure = measure(menu);
    let lots = Random::new(works, &measure, month)?;
    let mut plans = Planner::new(works, menu, days);
    let mut knows = Planner::new(works, menu, days).knowing(&outside);
    let mut most = i128::MIN;
    let mut earned = [0; CASTS.len()];
    for (k, earned) in earned.iter_mut().enumerate() {
        let played = play(works, &outside, &mut |seen| match k {
            LP => plans.acts(seen),
            ORACLE => knows.acts(seen),
            RAND => moves(lots.acts(seen)),
            _ => moves([Rule::Idle, Rule::Usual][k].acts(works, menu, seen)),
        })?;
        // Every one of them runs settings of the menu only, so this is one number.
        most = most.max(ceiling.over(&played)?.most);
        *earned = played.earned();
    }
    if plans.unplanned + knows.unplanned > 0 {
        return Err(format!("month {month}: a planner found no plan"));
    }
    Ok(Month { earned, most })
}

/// A line for each month, one for each cast, and one for each of the two orders that must hold by what the casts are.
pub fn told(months: &[Month], first: u64, days: u64) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for (month, one) in (first..).zip(months) {
        let earned = CASTS.iter().zip(one.earned);
        let earned = earned.map(|((name, _), cents)| format!("{}:{}", quoted(name), cents / 100));
        lines.push(format!(
            "{{\"month\":{month},\"earned_usd\":{{{}}},\"nobody_more_than_usd\":{}}}",
            earned.collect::<Vec<_>>().join(","),
            // Rounded up, or it would be no ceiling.
            one.most.div_euclid(100) + i128::from(one.most.rem_euclid(100) > 0),
        ));
    }
    let of = |k: usize| months.iter().map(|one| one.earned[k]).collect::<Vec<_>>();
    let most: Vec<_> = months.iter().map(|one| one.most).collect();
    let sure = u32::try_from(months.len().saturating_sub(1)).map_err(|why| why.to_string())?;
    let sure = student(sure.max(1), 0.975);
    for (k, (name, is)) in CASTS.into_iter().enumerate() {
        let mean = of(k).iter().sum::<i128>() / 100 / months.len().max(1) as i128;
        let mut line = format!(
            "{{\"cast\":{},\"is\":{},\"months\":{},\"days\":{days},\"earned_usd\":{mean},\"of_what_anybody_could\":{:.3}",
            quoted(name),
            quoted(is),
            months.len(),
            of(k).iter().sum::<i128>() as f64 / most.iter().sum::<i128>() as f64,
        );
        let apart: Vec<_> = months
            .iter()
            .map(|one| (one.earned[k] - one.earned[LP]) as f64 / 100.0)
            .collect();
        if let Some(beside) = Beside::of(&apart).filter(|_| k != LP) {
            line += &format!(
                ",\"beside\":\"BL-LP\",\"earns_more_usd\":{:.0},\"give_or_take_usd\":{:.0},\"says\":{}",
                beside.more,
                beside.give_or_take,
                quoted(beside.says()),
            );
        }
        line += &match headroom(&of(k), &of(LP), &of(ORACLE), Some(&most), sure)? {
            Headroom::Share(share) => format!(",\"headroom\":{share:.3}"),
            Headroom::Undefined => ",\"headroom\":\"undefined\"".into(),
            Headroom::Unproven => ",\"headroom\":\"budgeted clairvoyant\"".into(),
        };
        lines.push(line + "}");
    }
    for (k, name) in [(LP, "BL-LP"), (RAND, "BL-RAND")] {
        let apart = months.iter().map(|one| one.earned[ORACLE] - one.earned[k]);
        let held = apart.clone().filter(|cents| *cents >= 0).count();
        lines.push(format!(
            "{{\"order\":\"BL-ORACLE >= {name}\",\"months\":{},\"held\":{held},\"least_usd\":{}}}",
            months.len(),
            apart.min().unwrap_or(0) / 100,
        ));
    }
    Ok(lines)
}
