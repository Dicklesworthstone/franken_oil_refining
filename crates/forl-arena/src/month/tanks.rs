//! What another tank would be worth, and which one, or a faster jetty (RC-54).
//!
//! The same planner plays the same months, with the same ships and the same prices, once at the refinery as it is and once for each thing that could be
//! built. Every tank opens a month with what it holds today, so more room is all that a larger one brings. What the planner then earns more is what the
//! tank earned: it can wait longer for a good price, or it keeps the refinery from standing when a ship is late or a product finds no room. The ceilings
//! say how much there was to win for somebody who knows every price and ship beforehand.
//!
//! No refinery of this kind has been watched while it built a tank. The prices are the month's own, which are invented, and a tank earns by how much they
//! move. Nothing here is taken off for what a tank costs to build and to keep.

use super::ahead::{Ceiling, Planner};
use super::entrant::Beside;
use super::hours::{Setting, Works};
use super::managers::play;
use super::outside::quoted;
use super::plant::{
    CRUDE, FG_PER_TON, FIRST_HOURS, Outside, SHIP_HOURS, SHIPS, STOCKS, Size, jetty_fg, room_fg,
};

/// The most crude, in hours, that is there when a ship has come and the refinery never stood: what a month opens with and a ship, less what was run
/// before the first one was due. Two ships are due no closer together than the refinery needs to use one up, so later ones find no more.
const CRUDE_UNSTOOD: u32 = 2 * SHIP_HOURS - 24 * SHIPS[0] as u32;
const _: () = assert!(24 * SHIPS[1] as u32 >= SHIP_HOURS);

/// Sizes from words such as `gasoline=168,jetty=90`: how many hours of the usual refinery a tank holds or the jetty loads in a day. What is not named stays
/// as it is. A tank must have room for what it holds when a month opens. The one for crude must have room for every ship as long as the refinery never
/// stands, because the ceiling and `scripts/verify/check_month.py` count on that: they let crude stay on a ship only for hours in which it stood.
pub fn size(words: &str) -> Result<Size, String> {
    let mut size = Size::USUAL;
    let mut named = Vec::new();
    for word in words.split(',') {
        let (name, hours) = word.split_once('=').ok_or(format!("{word}: NAME=HOURS"))?;
        let hours: u32 = hours.parse().map_err(|error| format!("{word}: {error}"))?;
        if named.contains(&name) {
            return Err(format!("{name} stands there twice"));
        }
        named.push(name);
        let stock = STOCKS.iter().position(|stock| stock.name == name);
        let (least, place) = match stock {
            Some(CRUDE) => (CRUDE_UNSTOOD, &mut size.room[CRUDE]),
            Some(stock) => (FIRST_HOURS, &mut size.room[stock]),
            None if name == "jetty" => (1, &mut size.jetty),
            None => {
                let names = STOCKS.each_ref().map(|stock| stock.name).join(", ");
                return Err(format!(
                    "{name}: the tanks are {names}, and there is the jetty"
                ));
            }
        };
        if !(least..=MOST_HOURS).contains(&hours) {
            return Err(format!("{word}: from {least} to {MOST_HOURS} hours"));
        }
        *place = hours;
    }
    Ok(size)
}
/// Nearly three months. Nothing in a month of thirty days can use more.
const MOST_HOURS: u32 = 2000;

/// The refinery with one thing built.
pub struct Site {
    pub built: String,
    pub works: Works,
}

/// The refinery as it is, with each tank larger by so many hours of the usual refinery, with all of them, with a jetty that loads half as much again, and
/// with all of that.
pub fn sites(works: &Works, hours: u32) -> Vec<Site> {
    let now = works.size;
    let larger = |stocks: std::ops::Range<usize>, jetty: u32| {
        let mut size = now;
        size.room[stocks].iter_mut().for_each(|room| *room += hours);
        size.jetty = jetty;
        size
    };
    let (none, all, faster) = (0..0, 0..STOCKS.len(), now.jetty + now.jetty / 2);
    let tank = |stock: usize| {
        let built = format!("a larger tank of {}", STOCKS[stock].name);
        (built, larger(stock..stock + 1, now.jetty))
    };
    let nothing = [("nothing".into(), now)];
    let more = [
        (
            "larger tanks of everything".into(),
            larger(all.clone(), now.jetty),
        ),
        ("a faster jetty".into(), larger(none, faster)),
        (
            "larger tanks and a faster jetty".into(),
            larger(all, faster),
        ),
    ];
    let each = nothing.into_iter().chain((0..STOCKS.len()).map(tank));
    let site = |(built, size): (String, Size)| Site {
        built,
        works: works.with_size(size),
    };
    each.chain(more).map(site).collect()
}

/// A month at one site.
pub struct Play {
    /// What the planner earned and what nobody could have passed, cents.
    pub earned: i128,
    pub most: i128,
    /// Hours that the refinery ran.
    pub hours: u32,
    /// Mornings without a plan.
    pub unplanned: usize,
}

/// One month at each of the sites.
pub fn month(
    sites: &[Site],
    menu: &[Setting],
    month: u64,
    days: usize,
) -> Result<Vec<Play>, String> {
    let outside = Outside::new(month, days);
    let at = |site: &Site| {
        let mut planner = Planner::new(&site.works, menu, days);
        let played = play(&site.works, &outside, &mut |seen| planner.acts(seen))?;
        let ceiling = Ceiling::new(&site.works, menu, &outside)?.over(&played)?;
        Ok(Play {
            earned: played.earned(),
            most: ceiling.most,
            hours: played.hours,
            unplanned: planner.unplanned,
        })
    };
    sites.iter().map(at).collect()
}

/// Of `number` in each month at a site, how much larger it is than at the first site.
fn more(plays: &[Vec<Play>], site: usize, number: impl Fn(&Play) -> f64) -> Vec<f64> {
    let apart = |month: &Vec<Play>| number(&month[site]) - number(&month[0]);
    plays.iter().map(apart).collect()
}

/// A line for each month and then one for each thing built: dollars a month beyond the refinery as it is, with the 95% interval around the mean.
pub fn told(
    works: &Works,
    sites: &[Site],
    plays: &[Vec<Play>],
    first: u64,
    days: u64,
) -> Vec<String> {
    let list = |numbers: Vec<String>| numbers.join(",");
    let mut lines = Vec::new();
    for (month, at) in (first..).zip(plays) {
        let of = |number: &dyn Fn(&Play) -> String| list(at.iter().map(number).collect());
        lines.push(format!(
            "{{\"month\":{month},\"earned_usd\":[{}],\"most_usd\":[{}],\"hours\":[{}],\"unplanned\":[{}]}}",
            of(&|play| (play.earned / 100).to_string()),
            // Told in whole dollars that nobody passed either.
            of(&|play| (-(-play.most).div_euclid(100)).to_string()),
            of(&|play| play.hours.to_string()),
            of(&|play| play.unplanned.to_string()),
        ));
    }
    let tons = |fg: u128| fg as f64 / FG_PER_TON as f64;
    for (k, site) in sites.iter().enumerate() {
        let room = |works: &Works| -> f64 {
            (0..STOCKS.len())
                .map(|stock| tons(room_fg(works, stock)))
                .sum()
        };
        let loads = |works: &Works| -> f64 {
            (1..STOCKS.len())
                .map(|stock| tons(jetty_fg(works, stock)))
                .sum()
        };
        let mut parts = vec![
            format!("\"built\":{}", quoted(&site.built)),
            format!("\"months\":{}", plays.len()),
            format!("\"days\":{days}"),
            format!("\"room_tons_more\":{:.0}", room(&site.works) - room(works)),
            format!(
                "\"jetty_tons_a_day_more\":{:.0}",
                loads(&site.works) - loads(works)
            ),
        ];
        let hours = more(plays, k, |play| f64::from(play.hours));
        parts.push(format!(
            "\"ran_hours_more\":{:.2}",
            hours.iter().sum::<f64>() / hours.len() as f64
        ));
        let earned = more(plays, k, |play| play.earned as f64 / 100.0);
        parts.push(format!(
            "\"months_with_more\":{}",
            earned.iter().filter(|more| **more > 0.0).count()
        ));
        for (name, more) in [
            ("earns", earned),
            ("ceiling", more(plays, k, |play| play.most as f64 / 100.0)),
        ] {
            // One month does not say how much they differ.
            if let Some(beside) = Beside::of(&more) {
                parts.push(format!("\"{name}_more_usd\":{:.0}", beside.more));
                parts.push(format!(
                    "\"{name}_give_or_take_usd\":{:.0}",
                    beside.give_or_take
                ));
            }
        }
        lines.push(format!("{{{}}}", parts.join(",")));
    }
    lines
}
