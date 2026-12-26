//! The refinery's month for a manager from outside: any program or person that can write a line and read one.
//!
//! `help` has the words, and the program prints them when a month begins.

use super::hours::{Hour, Setting, Works};
use super::managers::{Manager, Morning, Played, play};
use super::plant::{
    ASKED, Action, CRUDE, CRUDE_ROOM_HOURS, FG_PER_TON, JETTY_HOURS, LATE_HOURS, Outside,
    ROOM_HOURS, SHIP_HOURS, SHIPS, STOCKS, asked, jetty_fg, loads, makes_fg,
};
use std::io::{BufRead, Write};

/// All that a player has to know.
pub fn help() -> String {
    let usual: Vec<_> = STOCKS
        .iter()
        .map(|stock| format!("{} {}", stock.name, stock.dollars))
        .collect();
    let ([least, most], [first, every], managers) = (ASKED, SHIPS, Manager::ALL.len());
    format!(
        "\
You run a made-up refinery for a month. Earn as much as you can: your sales less the crude that comes by ship, both at their day's
prices, and what the tanks hold at the end beyond what they held at first, at the usual prices.

The program writes lines of JSON. The first one has the usual hour, the room of the tanks and the jetty's limits, all in tons. It can take
half a minute. Then each morning brings a line with the day (the first is 0), the tanks, the prices in dollars a ton, the hours that the
refinery ran since yesterday, and what of yesterday was refused after all, which is nothing as a rule. Answer with any of these lines. Each gets
one line back, except done.

  try 1100/1000/1000   what an hour under this setting makes and the power left over, or why the refinery refuses it. Nothing changes
  run 1100/1000/1000   the same answer, and if the refinery can, it runs so until you give another setting. It begins at 1000/1000/1000
  sell diesel 2400     whole tons to sell this morning. Lines for the same product add up, and the answer has the sum so far
  done                 let the day begin

A setting is the kerosene, the diesel and the gas oil that the crude tower gives, in thousandths of the usual flows, from {least} to {most}. An
hour takes the same crude under every setting. A new one takes up to half a minute to work out. The refinery refuses a setting when one of
its units would leave what its model covers. As a rule less diesel raises the hydrotreater's gas over oil, and more kerosene lowers it. Much
more diesel or gas oil than usual leaves what its reaction rates cover. Nobody buys the power left over.

When a product's tank is full or the crude is gone, the refinery stands. A sale takes all that the tank holds if you ask for more than that. The
jetty takes {JETTY_HOURS} usual hours of each product in a day at most, and a line that would go beyond is refused at once and does not count. A ship with {SHIP_HOURS} hours of crude is due every {every} days from day {first} on and comes up to {LATE_HOURS} hours late.
It is paid when it lands, and only what the tank has room for is landed and paid.
Prices walk around the usual ones, in dollars a ton: {}.

MONTH is a number that picks the prices and the ships. The same number brings the same month. At the end one line says what you earned,
and {managers} more what others earned in the same month: four simple managers, a planner, and the same planner when it cheats and knows every
price and ship ahead. In these lines most_usd is what nobody could have passed, not even with every price known ahead, under the settings that
the planner chooses from and those that this line's player ran. earned_usd is sales_usd less crude_usd plus stocks_usd, and changes counts new settings while it ran. missing_nmol and missing_j are the atoms and the joules that the books cannot account for; and world is a fingerprint of
all that the refinery did. The last line only says that all of it is synthetic.",
        usual.join(", ")
    )
}

pub fn setting(text: &str) -> Result<Setting, String> {
    let flows = text
        .split('/')
        .map(str::parse)
        .collect::<Result<Vec<u16>, _>>()
        .map_err(|error| format!("{text}: {error}"))?;
    match flows[..] {
        [kerosene, diesel, gas_oil] => Ok(Setting {
            kerosene,
            diesel,
            gas_oil,
        }),
        _ => Err(format!("{text}: three flows, as in 1000/950/1000")),
    }
}

pub fn quoted(text: &str) -> String {
    let plain = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        "\"{}\"",
        plain.replace(|letter: char| letter.is_control(), " ")
    )
}

/// What a setting makes of its crude, as one line.
pub fn told(works: &Works, setting: Setting, hour: Result<&Hour, &str>) -> String {
    let name = format!(
        "{}/{}/{}",
        setting.kerosene, setting.diesel, setting.gas_oil
    );
    match hour {
        Ok(hour) => {
            let makes = (1..STOCKS.len()).map(|stock| {
                let tons = makes_fg(works, hour, stock) as f64 / FG_PER_TON as f64;
                format!("\"{}\":{tons:.3}", STOCKS[stock].name)
            });
            let makes = makes.collect::<Vec<_>>().join(",");
            let left = hour.left_w / 1e6;
            format!(
                "{{\"setting\":\"{name}\",\"tons_an_hour\":{{{makes}}},\"power_left_mw\":{left:.3}}}"
            )
        }
        Err(why) => format!("{{\"setting\":\"{name}\",\"refused\":{}}}", quoted(why)),
    }
}

/// From stock `first` on.
fn named(first: usize, numbers: &[i128], scale: f64) -> String {
    let each = STOCKS
        .iter()
        .zip(numbers)
        .skip(first)
        .map(|(stock, number)| format!("\"{}\":{:.2}", stock.name, *number as f64 / scale));
    each.collect::<Vec<_>>().join(",")
}

/// What stays the same all month, in tons.
fn opening(works: &Works) -> String {
    let usual = works.usual();
    let crude = works.mass_fg(&usual.crude().inventory) as i128;
    let (mut hour, mut room, mut jetty) =
        ([crude; STOCKS.len()], [0; STOCKS.len()], [0; STOCKS.len()]);
    for stock in 1..STOCKS.len() {
        hour[stock] = makes_fg(works, &usual, stock) as i128;
        room[stock] = hour[stock] * i128::from(ROOM_HOURS);
        jetty[stock] = jetty_fg(works, stock) as i128 / FG_PER_TON * FG_PER_TON;
    }
    room[CRUDE] = crude * i128::from(CRUDE_ROOM_HOURS);
    // No crude goes over the jetty.
    let [hour, room, jetty] = [(0, hour), (0, room), (1, jetty)]
        .map(|(first, tons)| named(first, &tons, FG_PER_TON as f64));
    let ship = (crude * i128::from(SHIP_HOURS)) as f64 / FG_PER_TON as f64;
    format!(
        "{{\"usual_hour_tons\":{{{hour}}},\"room_tons\":{{{room}}},\"jetty_tons_a_day\":{{{jetty}}},\"ship_tons\":{ship:.2}}}"
    )
}

fn morning(seen: &Morning) -> String {
    let refused = seen
        .refused
        .iter()
        .map(|why| quoted(why))
        .collect::<Vec<_>>()
        .join(",");
    let (tanks, prices) = (named(0, &seen.tanks, 1000.0), named(0, &seen.prices, 100.0));
    format!(
        "{{\"day\":{},\"tank_tons\":{{{tanks}}},\"usd_a_ton\":{{{prices}}},\"hours_run\":{},\"refused\":[{refused}]}}",
        seen.day, seen.ran
    )
}

#[derive(Clone, Copy)]
enum Said {
    Sell(usize, u64),
    Try(Setting),
    Run(Setting),
    Done,
}

fn command(line: &str) -> Result<Said, String> {
    match line.split_whitespace().collect::<Vec<_>>()[..] {
        ["done"] => Ok(Said::Done),
        ["try", flows] => Ok(Said::Try(setting(flows)?)),
        ["run", flows] => Ok(Said::Run(setting(flows)?)),
        ["sell", name, tons] => {
            let stock = (1..STOCKS.len())
                .find(|stock| STOCKS[*stock].name == name)
                .ok_or_else(|| format!("no product is called {name}"))?;
            let whole = tons.parse::<u32>();
            let tons = whole.map_err(|_| format!("{tons}: whole tons, as in sell diesel 2400"))?;
            Ok(Said::Sell(stock, tons.into()))
        }
        _ => Err("try K/D/G, run K/D/G, sell PRODUCT TONS or done".into()),
    }
}

/// Play a month with somebody at the other end of two pipes.
pub fn play_outside(
    works: &Works,
    outside: &Outside,
    mut hears: impl BufRead,
    mut says: impl Write,
) -> Result<Played, String> {
    let mut broken = None;
    let mut say = |line: String| {
        let sent = writeln!(says, "{line}").and_then(|()| says.flush());
        if let Err(error) = sent {
            broken.get_or_insert(error.to_string());
        }
    };
    say(opening(works));
    let mut acts = |seen: &Morning| {
        say(morning(seen));
        // Of two moves for one tank or for the refinery the month takes the first and drops the other. So there is one of each.
        let (mut run, mut sells) = (None, [0; STOCKS.len()]);
        loop {
            let mut line = String::new();
            // The end of what it says, or a broken pipe.
            let ended = hears.read_line(&mut line).unwrap_or(0) == 0;
            match if ended {
                Ok(Said::Done)
            } else {
                command(&line)
            } {
                Ok(Said::Done) => {
                    let sold = sells.iter().enumerate().filter(|(_, tons)| **tons > 0);
                    let sold = sold.map(|(stock, tons)| Action::Sell {
                        stock: stock as u8,
                        tons: *tons as u32,
                    });
                    return run.map(Action::Run).into_iter().chain(sold).collect();
                }
                Ok(Said::Sell(stock, tons)) => {
                    let (name, sum) = (STOCKS[stock].name, sells[stock] + tons);
                    if u128::from(sum) * FG_PER_TON as u128 > jetty_fg(works, stock) {
                        say(format!("{{\"error\":{}}}", quoted(&loads(works, stock))));
                    } else {
                        sells[stock] = sum;
                        say(format!("{{\"sells\":{{\"{name}\":{sum}}}}}"));
                    }
                }
                Ok(said @ (Said::Try(setting) | Said::Run(setting))) => {
                    let hour = asked(works, setting);
                    say(told(works, setting, hour.as_deref().map_err(|why| &**why)));
                    if matches!(said, Said::Run(_)) && hour.is_ok() {
                        run = Some(setting);
                    }
                }
                Err(why) => say(format!("{{\"error\":{}}}", quoted(&why))),
            }
        }
    };
    let played = play(works, outside, &mut acts)?;
    match broken {
        Some(error) => Err(format!("the player is gone: {error}")),
        None => Ok(played),
    }
}
