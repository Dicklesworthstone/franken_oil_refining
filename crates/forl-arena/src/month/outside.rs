//! The refinery's month for a manager from outside: any program or person that can write a line and read one.
//!
//! `help` has the words, and the program prints them when a month begins.

use super::ahead::{COLDER, HOTTER};
use super::hours::{Hour, OPENS_AT, SULFUR_PPM, Setting, Works};
use super::managers::{Game, Manager, Morning, Played};
use super::orders::{Orders, Rest, Slept, Word};
use super::plant::{
    ASKED, Action, CRUDE, FG_PER_TON, HEATED, JETTY_HOURS, LATE_HOURS, Outside, SHIP_HOURS, SHIPS,
    STOCKS, askable, asked, jetty_fg, loads, makes_fg, wear_cents,
};
use std::io::{BufRead, ErrorKind, Write};

/// All that a player has to know.
pub fn help() -> String {
    format!(
        "\
{}

MONTH is a number that picks the prices and the ships. The same number brings the same month. At the end one line says what you earned,
and {} more what others earned in the same month: four simple managers, a planner, and the same planner when it cheats and knows every
price and ship ahead. In these lines wear_usd is that catalyst, and most_usd is what nobody could have passed, not even with every price known ahead, under the settings that
the planner chooses from and those that this line's player ran. earned_usd is sales_usd less crude_usd plus stocks_usd less wear_usd, and changes counts new settings
after its first hour.
Two parts of earned_usd come from products that stood in the tanks overnight: held_usd is what the maker of the prices expected that to bring, and
luck_usd is the rest, which nobody could know. missing_nmol and missing_j are the atoms and the joules that the books cannot account for;
unplanned counts the mornings on which a planner had no plan; and world is a fingerprint of all that the refinery did. The last line only says that all of it is synthetic.",
        rules(),
        Manager::ALL.len()
    )
}

/// How a month is played, whoever it is played for.
pub fn rules() -> String {
    let usual: Vec<_> = STOCKS
        .iter()
        .map(|stock| format!("{} {}", stock.name, stock.dollars))
        .collect();
    let ([least, most], [first, every]) = (ASKED, SHIPS);
    let dearer = |kelvins| wear_cents(kelvins) / 100;
    let [three, six, nine, eleven] = [3, 6, 9, 11].map(dearer);
    format!(
        "\
You run a made-up refinery for a month. Earn as much as you can: your sales less the crude that comes by ship, both at their day's
prices, and what the tanks hold at the end beyond what they held at first, at the last morning's prices, less the catalyst that you wear out by
heat. So a load brings the same on the last morning, sold or kept, as long as its tank has room for the day.

The program writes lines of JSON. The first one has the days of the month and, in tons, the usual hour, the room of the tanks and the jetty's limits. It can take
half a minute. Then each morning brings a line with the day (the first is 0), the tanks, the prices in dollars a ton, the hours that the
refinery ran since yesterday, how it is set, the sulfur that the lab found in yesterday's diesel, and what of yesterday was refused after all, which
is nothing as a rule. Answer with any of these lines. Each gets one line back, except done.

  try 1100/1000/1000   what an hour under this setting makes and the power left over, or why the refinery refuses it. Nothing changes
  run 1100/1000/1000   the same answer, and if the refinery can, it runs so until you give another setting. It begins at 1000/1000/1000
  sell diesel 2400     whole tons to sell this morning. Lines for the same product add up, and the answer has the sum so far
  done                 let the day begin

A setting is the kerosene, the diesel and the gas oil that the crude tower gives, in thousandths of the usual flows, from {least} to {most}. An
hour takes the same crude under every setting. A new one takes up to half a minute to work out. The refinery refuses a setting when one of
its units would leave what its model covers. As a rule that is the hydrotreater's oil over catalyst: less diesel or gas oil lowers it, much more of
either takes it too high, and more kerosene lowers it a little. Nobody buys the power left over.

A setting may end with the heat of the hydrotreater: 1100/1000/1000+3 sends the oil in 3 kelvins hotter than usual, and 1100/1000/1000-3 as many
colder, up to {HEATED} either way. Heat takes out more sulfur. Diesel with more than {SULFUR_PPM} ppm of it runs into the heavy-oil tank and is sold as heavy
oil. Heat also wears the catalyst out: 3 kelvins cost {three} dollars an hour more than the usual inlet, 6 cost {six}, 9 cost {nine} and 11 cost {eleven}.

When a product's tank is full or the crude is gone, the refinery stands. A sale takes all that the tank holds if you ask for more than that. The
jetty takes {JETTY_HOURS} usual hours of each product in a day at most, and a line that would go beyond is refused at once and does not count. A ship with {SHIP_HOURS} hours of crude is due every {every} days from day {first} on and comes up to {LATE_HOURS} hours late.
It is paid when it lands, and only what the tank has room for is landed and paid. No line announces one: the crude tank is fuller.
Prices walk around the usual ones, in dollars a ton: {}.",
        usual.join(", ")
    )
}

/// And what else in a sealed month.
pub fn sealed_help() -> String {
    format!(
        "\
{}

Before the month a line gives the commitment to what is hidden. After it another line tells the catalyst and the secret that it was drawn from, and
refinery_month sealed check SECRET makes the same catalyst and the same commitment again. Those who played the same month at the end: one who never
changes the setting, one who plans with the book's catalyst, one who goes {HOTTER} kelvins hotter after a diesel with too much sulfur and {COLDER} colder when there
is much less of it than allowed, one who works out the inlet from the lab's number, one who was told, and the one who cheats.",
        sealed_rules()
    )
}

/// How a sealed month is played, whoever it is played for.
pub fn sealed_rules() -> String {
    format!(
        "\
This month is sealed: the hydrotreater's catalyst is not the one that try knows. It is between three quarters and one and a half times as active, and
nobody tells you. try answers from the book, for the usual catalyst. run is only passed on: whether the refinery could do it stands in the next
morning's line, and if not, it runs on as before. The month opens at 1000/1000/1000{OPENS_AT}, where each of the possible catalysts can run."
    )
}

pub fn setting(text: &str) -> Result<Setting, String> {
    // The first sign, if there is one, begins the heat.
    let (flows, heat) = text.split_at(text.find(['+', '-']).unwrap_or(text.len()));
    let inlet = match heat {
        "" => Ok(0),
        heat => heat.parse::<i8>(),
    };
    let inlet = inlet.map_err(|_| format!("{text}: whole kelvins, as in 1000/950/1000+3"))?;
    let flows = flows
        .split('/')
        .map(str::parse)
        .collect::<Result<Vec<u16>, _>>()
        .map_err(|error| format!("{text}: {error}"))?;
    match flows[..] {
        [kerosene, diesel, gas_oil] => Ok(Setting {
            kerosene,
            diesel,
            gas_oil,
            inlet,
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
    match hour {
        Ok(hour) => {
            let makes = (1..STOCKS.len()).map(|stock| {
                let tons = makes_fg(works, hour, stock) as f64 / FG_PER_TON as f64;
                format!("\"{}\":{tons:.3}", STOCKS[stock].name)
            });
            let makes = makes.collect::<Vec<_>>().join(",");
            let (left, ppm) = (hour.left_w / 1e6, hour.sulfur_ppm);
            format!(
                "{{\"setting\":\"{setting}\",\"tons_an_hour\":{{{makes}}},\"diesel_sulfur_ppm\":{ppm:.0},\"power_left_mw\":{left:.3}}}"
            )
        }
        Err(why) => format!("{{\"setting\":\"{setting}\",\"refused\":{}}}", quoted(why)),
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

/// How many days the month has, and what stays the same all month, in tons.
fn opening(works: &Works, days: usize) -> String {
    let usual = works.usual();
    let crude = works.mass_fg(&usual.crude().inventory) as i128;
    let (mut hour, mut room, mut jetty) =
        ([crude; STOCKS.len()], [0; STOCKS.len()], [0; STOCKS.len()]);
    for stock in 1..STOCKS.len() {
        hour[stock] = makes_fg(works, &usual, stock) as i128;
        room[stock] = hour[stock] * i128::from(works.size.room[stock]);
        jetty[stock] = jetty_fg(works, stock) as i128 / FG_PER_TON * FG_PER_TON;
    }
    room[CRUDE] = crude * i128::from(works.size.room[CRUDE]);
    // No crude goes over the jetty.
    let [hour, room, jetty] = [(0, hour), (0, room), (1, jetty)]
        .map(|(first, tons)| named(first, &tons, FG_PER_TON as f64));
    let ship = (crude * i128::from(SHIP_HOURS)) as f64 / FG_PER_TON as f64;
    format!(
        "{{\"days\":{days},\"usual_hour_tons\":{{{hour}}},\"room_tons\":{{{room}}},\"jetty_tons_a_day\":{{{jetty}}},\"ship_tons\":{ship:.2}}}"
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
        "{{\"day\":{},\"tank_tons\":{{{tanks}}},\"usd_a_ton\":{{{prices}}},\"hours_run\":{},\"set\":\"{}\",\"diesel_sulfur_ppm\":{},\"refused\":[{refused}]}}",
        seen.day,
        seen.ran,
        seen.set,
        seen.sulfur.map_or("null".into(), |ppm| ppm.to_string()),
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

/// Somebody who plays with words.
pub trait Player {
    /// A line for it to read.
    fn hear(&mut self, line: &str);
    /// Its next line, or nothing if none will come any more. The error says what is wrong with the line.
    fn say(&mut self) -> Option<Result<String, String>>;
}

/// The longest line that a player may write, in bytes.
const LONGEST: usize = 200;

/// The next line, or nothing at the end. No more of a line is kept than it may have, however long it gets.
pub fn next_line(hears: &mut impl BufRead) -> Option<Result<String, String>> {
    let (mut line, mut begun) = (Vec::new(), false);
    loop {
        let part = match hears.fill_buf() {
            Ok(part) => part,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            // A broken pipe is an end too.
            Err(_) => &[],
        };
        if part.is_empty() {
            if begun {
                break;
            }
            return None;
        }
        begun = true;
        let end = part.iter().position(|byte| *byte == b'\n');
        let read = end.unwrap_or(part.len());
        let room = LONGEST + 1 - line.len();
        line.extend_from_slice(&part[..read.min(room)]);
        hears.consume(read + usize::from(end.is_some()));
        if end.is_some() {
            break;
        }
    }
    let line = String::from_utf8(line).ok();
    let line = line.filter(|line| line.len() <= LONGEST);
    Some(line.ok_or(format!("a line is text of at most {LONGEST} bytes")))
}

struct Pipes<R, W> {
    hears: R,
    says: W,
    broken: Option<String>,
}

impl<R: BufRead, W: Write> Player for Pipes<R, W> {
    fn hear(&mut self, line: &str) {
        let sent = writeln!(self.says, "{line}").and_then(|()| self.says.flush());
        if let Err(error) = sent {
            self.broken.get_or_insert(error.to_string());
        }
    }

    fn say(&mut self) -> Option<Result<String, String>> {
        next_line(&mut self.hears)
    }
}

/// Play a month with somebody at the other end of two pipes. `works` is the refinery that runs, and `book` the one that answers questions. In a
/// sealed month they are not the same, and nothing that a player hears before the end comes from `works` but the gauges and the refusals.
pub fn play_outside(
    book: &Works,
    works: &Works,
    outside: &Outside,
    hears: impl BufRead,
    says: impl Write,
) -> Result<Played, String> {
    let mut pipes = Pipes {
        hears,
        says,
        broken: None,
    };
    let (played, _) = play_with(book, works, outside, &mut pipes)?;
    match pipes.broken {
        Some(error) => Err(format!("the player is gone: {error}")),
        None => Ok(played),
    }
}

/// The month for a player who may leave standing orders and sleep.
pub fn sleep_outside(
    works: &Works,
    outside: &Outside,
    hears: impl BufRead,
    says: impl Write,
) -> Result<Played, String> {
    let mut pipes = Pipes {
        hears,
        says,
        broken: None,
    };
    let (played, _) = plays([works, works], outside, &mut pipes, true)?;
    match pipes.broken {
        Some(error) => Err(format!("the player is gone: {error}")),
        None => Ok(played),
    }
}

/// The same with any player. If no more lines come, the refinery runs on as it was set and sells nothing more, and the number is the day on which that
/// began.
pub fn play_with(
    book: &Works,
    works: &Works,
    outside: &Outside,
    player: &mut dyn Player,
) -> Result<(Played, Option<usize>), String> {
    plays([book, works], outside, player, false)
}

/// What the morning's line says beside the rest to a player who slept.
fn since(slept: &Slept) -> String {
    let woken = slept.woken.iter().map(|when| quoted(&when.to_string()));
    let sold = slept.sold.map(|fg| fg as i128);
    format!(
        ",\"slept\":{},\"woken_by\":[{}],\"orders_sold_tons\":{{{}}}}}",
        slept.mornings.unwrap_or(0),
        woken.collect::<Vec<_>>().join(","),
        named(1, &sold, FG_PER_TON as f64)
    )
}

fn plays(
    [book, works]: [&Works; 2],
    outside: &Outside,
    player: &mut dyn Player,
    sleeps: bool,
) -> Result<(Played, Option<usize>), String> {
    let mut gone = None;
    let mut orders = Orders::default();
    let sealed = !std::ptr::eq(book, works);
    player.hear(&opening(book, outside.prices.len() - 1));
    let mut acts = |seen: &Morning, slept: &Slept| {
        let line = morning(seen);
        player.hear(&match line.strip_suffix('}') {
            Some(line) if slept.mornings.is_some() => format!("{line}{}", since(slept)),
            _ => line,
        });
        // What the orders of this morning have already sent over the jetty, in tons.
        let gone_out = slept.today.map(|fg| fg.div_ceil(FG_PER_TON as u128) as u64);
        let rests = |mornings: usize, orders: &Orders| {
            sleeps.then(|| Rest {
                mornings,
                orders: orders.clone(),
            })
        };
        // Of two moves for one tank or for the refinery the month takes the first and drops the other. So there is one of each.
        let (mut run, mut sells) = (None, [0; STOCKS.len()]);
        loop {
            let said = player.say();
            if said.is_none() {
                gone.get_or_insert(seen.day);
            }
            let word = match &said {
                Some(Ok(line)) if sleeps => orders.hears(line),
                _ => None,
            };
            let mornings = match word {
                None => None,
                Some(Ok(Word::Sleep(mornings))) => Some(mornings),
                Some(Ok(Word::Noted(line))) => {
                    player.hear(&line);
                    continue;
                }
                Some(Err(why)) => {
                    player.hear(&format!("{{\"error\":{}}}", quoted(&why)));
                    continue;
                }
            };
            // A sleep ends the morning like done.
            let said = said.filter(|_| mornings.is_none());
            match said.map_or(Ok(Said::Done), |line| command(&line?)) {
                Ok(Said::Done) => {
                    let sold = sells.iter().enumerate().filter(|(_, tons)| **tons > 0);
                    let sold = sold.map(|(stock, tons)| Action::Sell {
                        stock: stock as u8,
                        tons: *tons as u32,
                    });
                    let moves = run.map(Action::Run).into_iter().chain(sold).collect();
                    return (moves, rests(mornings.unwrap_or(1), &orders));
                }
                Ok(Said::Sell(stock, tons)) => {
                    let (name, sum) = (STOCKS[stock].name, sells[stock] + tons);
                    let all = u128::from(sum + gone_out[stock]);
                    if all * FG_PER_TON as u128 > jetty_fg(book, stock) {
                        player.hear(&format!("{{\"error\":{}}}", quoted(&loads(book, stock))));
                    } else {
                        sells[stock] = sum;
                        player.hear(&format!("{{\"sells\":{{\"{name}\":{sum}}}}}"));
                    }
                }
                Ok(Said::Run(setting)) if sealed => match askable(setting) {
                    Ok(()) => {
                        run = Some(setting);
                        player.hear(&format!("{{\"runs\":\"{setting}\"}}"));
                    }
                    Err(why) => player.hear(&format!("{{\"error\":{}}}", quoted(&why))),
                },
                Ok(said @ (Said::Try(setting) | Said::Run(setting))) => {
                    let hour = asked(book, setting);
                    player.hear(&told(book, setting, hour.as_deref().map_err(|why| &**why)));
                    if matches!(said, Said::Run(_)) && hour.is_ok() {
                        run = Some(setting);
                    }
                }
                Err(why) => player.hear(&format!("{{\"error\":{}}}", quoted(&why))),
            }
        }
    };
    let mut game = if sleeps {
        Game::with_orders(works, outside.clone())?
    } else {
        Game::new(works, outside.clone())?
    };
    while game.attends(&mut acts)? {}
    Ok((game.played()?, gone))
}
