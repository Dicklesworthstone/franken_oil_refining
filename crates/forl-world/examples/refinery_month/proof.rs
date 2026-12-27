//! A month for somebody who does not trust FORL (RC-44, towards NS-16): its facts, what was done in it, and the worths that prove what nobody could have passed.
//! `scripts/verify/check_month.py` checks a line of it with nothing but Python's own whole numbers and says why the proof holds.
//!
//! Prices are cents for a ton, masses femtograms, times hours of the month. The tanks stand in the order of `STOCKS`, crude first. What they hold at the
//! end counts at the last of the prices, and so does what they held at first.

use super::ahead::{Ceiling, ships};
use super::hours::{HOUR_NS, Works};
use super::managers::Played;
use super::outside::quoted;
use super::plant::{
    CRUDE, CRUDE_ROOM_HOURS, Outside, ROOM_HOURS, SHIP_HOURS, STOCKS, jetty_fg, makes_fg,
    wear_cents,
};

fn list(items: impl IntoIterator<Item = impl ToString>) -> String {
    let items: Vec<_> = items.into_iter().map(|item| item.to_string()).collect();
    format!("[{}]", items.join(","))
}

/// One played month in one line.
pub fn told(
    month: u64,
    manager: &str,
    works: &Works,
    outside: &Outside,
    ceiling: &Ceiling<'_>,
    played: &Played,
) -> Result<String, String> {
    let usual = works.usual();
    let crude = works.mass_fg(&usual.crude().inventory);
    let settings = ceiling.settings(played);
    let tanks = (0..STOCKS.len()).map(|stock| {
        let room = match stock {
            CRUDE => crude * u128::from(CRUDE_ROOM_HOURS),
            _ => makes_fg(works, &usual, stock) * u128::from(ROOM_HOURS),
        };
        format!(
            "{{\"name\":{},\"room_fg\":{room},\"opens_fg\":{}}}",
            quoted(STOCKS[stock].name),
            played.opened[stock]
        )
    });
    let jetty = (0..STOCKS.len()).map(|stock| match stock {
        CRUDE => 0,
        _ => jetty_fg(works, stock),
    });
    let made = settings.iter().map(|setting| {
        let hour = works.at(*setting).map_err(|why| why.to_string())?;
        Ok(format!(
            "{{\"setting\":{},\"wear_cents_h\":{},\"makes_fg_h\":{}}}",
            quoted(&setting.to_string()),
            wear_cents(setting.inlet),
            list((1..STOCKS.len()).map(|stock| makes_fg(works, &hour, stock)))
        ))
    });
    let made = made.collect::<Result<Vec<_>, String>>()?;
    let ran = played.ran.iter().map(|ran| {
        let setting = settings.iter().position(|one| *one == ran.setting);
        let setting = setting.expect("its settings are in the list");
        list([
            ran.from.0 / HOUR_NS,
            i64::from(ran.of),
            setting as i64,
            i64::from(ran.hours),
        ])
    });
    let sold = played.sold.iter().map(|sold| {
        let at = (sold.at.0 / HOUR_NS) as u128;
        list([at, u128::from(sold.stock), sold.mass_fg])
    });
    let landed = played.landed.iter();
    let landed = landed.map(|landed| list([landed.0.0 / HOUR_NS, i64::from(landed.1)]));
    let ships = ships(outside).map(|(_, hour)| list([hour, i64::from(SHIP_HOURS)]));
    let mornings = &outside.prices[..outside.prices.len() - 1];
    let parts = [
        format!("\"proof\":{month}"),
        format!("\"manager\":{}", quoted(manager)),
        format!("\"earned_cents\":{}", played.earned()),
        format!("\"most_cents\":{}", ceiling.over(played)?.most),
        format!("\"crude_fg_h\":{crude}"),
        format!("\"tanks\":{}", list(tanks)),
        format!("\"jetty_fg\":{}", list(jetty)),
        format!("\"settings\":{}", list(made)),
        format!("\"prices\":{}", list(mornings.iter().map(list))),
        format!("\"ships\":{}", list(ships)),
        format!("\"ran\":{}", list(ran)),
        format!("\"sold\":{}", list(sold)),
        format!("\"landed\":{}", list(landed)),
        format!("\"worths\":{}", list(ceiling.worths().map(list))),
    ];
    Ok(format!("{{{}}}", parts.join(",")))
}
