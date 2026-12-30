//! What a tank counts when the month is over, and what it then brings (RC-48, a first slice of BD-163).
//!
//! A month ends, and its tanks still hold something. What that counts is a rule. Until RC-48 a ton counted its usual price, whatever the market paid. A
//! manager that sells what is dear and keeps what is cheap ends with tanks full of what is cheap, and was paid for it as if it were not. Now a ton counts
//! what it fetched on the last morning. Everybody can see that price, and it makes no difference any more whether the last load is sold or kept.
//!
//! [`runs_out`] sets no price at all. It empties the tanks over the jetty on the mornings after the month, at the prices of those mornings. What a rule
//! counted and nobody paid, the rule made up.

use super::ahead::{Planner, usual_prices};
use super::entrant::Beside;
use super::hours::{Setting, Works};
use super::managers::play;
use super::plant::{CRUDE, FG_PER_TON, Outside, SHIP_HOURS, SHIPS, STOCKS, jetty_fg};

/// What each tank holds, fg.
pub type Tanks = [u128; STOCKS.len()];

/// What a ton in the tanks counts at the end, and what a ton that stood there at first is taken off at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counts {
    /// The last morning's price: the rule of the game.
    Market,
    /// The price of a middling month: the rule until RC-48, kept to show what is wrong with it.
    Usual,
}

impl Counts {
    pub const ALL: [Self; 2] = [Self::Market, Self::Usual];

    pub fn name(self) -> &'static str {
        match self {
            Self::Market => "the last morning's prices",
            Self::Usual => "the usual prices",
        }
    }

    /// Cents for a ton, after so many days.
    pub fn prices(self, outside: &Outside, days: usize) -> [i128; STOCKS.len()] {
        match self {
            Self::Market => outside.prices[days - 1].map(i128::from),
            Self::Usual => usual_prices(),
        }
    }

    /// What the tanks count for more at the end than they did at first, cents.
    pub fn grown(self, outside: &Outside, days: usize, opened: &Tanks, left: &Tanks) -> i128 {
        let worth = |tanks: &Tanks| -> i128 {
            let each = tanks.iter().zip(self.prices(outside, days));
            each.map(|(&held, cents)| held as i128 * cents).sum()
        };
        (worth(left) - worth(opened)) / FG_PER_TON
    }
}

/// The month of this number with its own ships, and after its last day as many days again.
pub fn goes_on(month: u64, days: usize) -> Outside {
    // A longer month begins with the same prices. Its ships would come at other hours.
    let mut outside = Outside::new(month, 2 * days);
    let late = Outside::new(month, days).late;
    outside.late[..late.len()].copy_from_slice(&late);
    outside
}

/// Where a stock goes on the mornings after so many days: cents for a ton, and how much fits. A product goes over the jetty. Crude is not sold. What is
/// there need not be bought from the next ships.
fn ways(works: &Works, after: &Outside, days: usize, stock: usize) -> Vec<(i128, u128)> {
    let way = |day: usize, most| Some((i128::from(after.prices.get(day)?[stock]), most));
    if stock != CRUDE {
        let most = jetty_fg(works, stock);
        return (days..).map_while(|day| way(day, most)).collect();
    }
    let ship = works.mass_fg(&works.usual().crude().inventory) * u128::from(SHIP_HOURS);
    let lands = after.late.iter().zip((SHIPS[0]..).step_by(SHIPS[1]));
    lands
        .map(|(late, due)| due + (late / 24) as usize)
        .filter(|&day| day >= days)
        .map_while(|day| way(day, ship))
        .collect()
}

/// What so much brings, cents times femtograms. Nothing if the ways are too few for it.
fn brings(ways: &[(i128, u128)], mut mass: u128) -> Option<i128> {
    let mut money = 0;
    for &(cents, most) in ways {
        let load = mass.min(most);
        money += cents * load as i128;
        mass -= load;
    }
    (mass == 0).then_some(money)
}

/// What the tanks bring for more on the mornings after so many days than what they held at first would bring then, cents.
pub fn runs_out(
    works: &Works,
    after: &Outside,
    days: usize,
    opened: &Tanks,
    left: &Tanks,
) -> Result<i128, String> {
    let mut money = 0;
    for (stock, sort) in STOCKS.iter().enumerate() {
        let ways = ways(works, after, days, stock);
        let both = brings(&ways, left[stock]).zip(brings(&ways, opened[stock]));
        let (left, opened) =
            both.ok_or_else(|| format!("{days} more days are too few to empty the {}", sort.name))?;
        money += left - opened;
    }
    Ok(money / FG_PER_TON)
}

/// What a month left in its tanks, cents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Left {
    /// What it counts for, by [`Counts::ALL`].
    pub counted: [i128; 2],
    pub brought: i128,
}

impl Left {
    /// What this rule counted and nobody paid.
    pub fn made_up(&self, counts: Counts) -> i128 {
        self.counted[counts as usize] - self.brought
    }
}

/// A month as somebody plays it who plans ahead and does not know that it ends.
pub fn left(works: &Works, menu: &[Setting], month: u64, days: usize) -> Result<Left, String> {
    let (outside, after) = (Outside::new(month, days), goes_on(month, days));
    let mut planner = Planner::new(works, menu, 2 * days);
    let played = play(works, &outside, &mut |seen| planner.acts(seen))?;
    let (opened, left) = (&played.stood[0], &played.stood[days]);
    Ok(Left {
        counted: Counts::ALL.map(|counts| counts.grown(&outside, days, opened, left)),
        brought: runs_out(works, &after, days, opened, left)?,
    })
}

/// What a month left in one line, dollars.
pub fn told(month: u64, left: &Left) -> String {
    let each = Counts::ALL.map(|counts| {
        format!(
            "{{\"counts\":\"{}\",\"counted_usd\":{},\"made_up_usd\":{}}}",
            counts.name(),
            left.counted[counts as usize] / 100,
            left.made_up(counts) / 100
        )
    });
    format!(
        "{{\"month\":{month},\"brought_usd\":{},\"rules\":[{}]}}",
        left.brought / 100,
        each.join(",")
    )
}

/// What each rule makes up in a month on the mean, dollars, with the 95% interval around it. Nothing for less than two months.
pub fn mean(months: &[Left]) -> Vec<String> {
    let lines = Counts::ALL.iter().filter_map(|&counts| {
        let made_up = months
            .iter()
            .map(|left| left.made_up(counts) as f64 / 100.0);
        let beside = Beside::of(&made_up.collect::<Vec<_>>())?;
        Some(format!(
            "{{\"counts\":\"{}\",\"months\":{},\"makes_up_usd\":{:.0},\"give_or_take_usd\":{:.0}}}",
            counts.name(),
            months.len(),
            beside.more,
            beside.give_or_take
        ))
    });
    lines.collect()
}
