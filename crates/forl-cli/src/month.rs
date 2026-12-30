//! `forl month` (RC-64), and a month as tables for a person at a terminal (RC-65).
//!
//! [`Page`] stands between the month and the terminal. It reads the lines that a program would read, and no others, so a person sees what a program sees
//! and nothing more. A line that it does not know goes through as it is.
//!
//! numbers: none (the usual prices are forl-arena's)

use super::Answer;
use forl_arena::month::{call, call_on, outside::sealed_rules, plant::STOCKS};
use forl_types::JsonValue;
use std::io::{self, IsTerminal, Write};

const INVENTED: &str = "The refinery is invented, and so are its ships, its tanks and, but for `history`, its prices. No number of it belongs to a real plant.";

/// Plays what `forl month WORDS` asks for, and gives back what is left to say.
pub(crate) fn answer(words: &[String]) -> Answer {
    // Before anything else, and beside the lines that a program reads.
    eprintln!("{INVENTED}");
    let (words, look) = match words {
        [first, rest @ ..] if first == "--table" => (rest, Some(true)),
        [first, rest @ ..] if first == "--json" => (rest, Some(false)),
        _ => (words, None),
    };
    let plays = plays(words);
    if look == Some(true) && !plays {
        return Answer::misused("only `play` has tables", "forl month --table play");
    }
    let (name, given) = ("forl month", words.to_vec());
    let played = if plays && look.unwrap_or_else(|| io::stdout().is_terminal()) {
        let mut page = Page::new(io::stdout(), io::stdin().is_terminal());
        let begun = writeln!(page.to, "{RULES}").map_err(|error| error.to_string());
        begun.and_then(|()| call_on(name, given, Some(&mut page)))
    } else {
        call(name, given)
    };
    match played {
        // Whoever reads may stop early, as `head` does.
        Err(why) if !why.to_lowercase().starts_with("broken pipe") => {
            Answer::misused(&why, "forl month help")
        }
        _ => Answer::default(),
    }
}

/// Whether these words ask for a month to play. The options stand before the command, each with a word behind it.
fn plays(mut words: &[String]) -> bool {
    while let [option, _, rest @ ..] = words
        && option.starts_with("--")
    {
        words = rest;
    }
    if let [first, rest @ ..] = words
        && first == "sealed"
    {
        words = rest;
    }
    words.first().is_some_and(|word| word == "play")
}

/// What a person has to know to begin.
const RULES: &str = "
You run this refinery. Earn as much as you can: sales less crude, and what the tanks hold at the end beyond what they held at first.

  sell gasoline 8912      tons to sell this morning
  try 1100/1000/1000      what an hour would make with other flows of kerosene, diesel and gas oil out of the crude tower,
                          in thousandths of the usual ones, from 800 to 1200
  run 1100/1000/1000      the same, and the refinery runs so from now on
  done                    let the day pass

A full tank stops the refinery, and so does an empty crude tank. Ships bring crude about every five days.
`forl month help` has all the rules, and `forl month --json play` shows what a program reads.
The refinery is being worked out now, which can take half a minute.";

struct Page<W> {
    to: W,
    /// Whether somebody types at the other end.
    asks: bool,
    line: Vec<u8>,
    opening: JsonValue,
    prices: JsonValue,
    /// What an hour makes under each setting that the player asked for, by the name of the setting.
    makes: Vec<(String, JsonValue)>,
    ranked: bool,
}

impl<W: Write> Page<W> {
    fn new(to: W, asks: bool) -> Self {
        Self {
            to,
            asks,
            line: Vec::new(),
            opening: JsonValue::Null,
            prices: JsonValue::Null,
            makes: Vec::new(),
            ranked: false,
        }
    }

    /// One line of the month, as a person reads it.
    fn told(&mut self, line: &str) -> String {
        let Ok(said) = JsonValue::parse(line) else {
            return format!("{line}\n");
        };
        let has = |name: &str| said.get(name).is_some();
        let (text, waits) = if has("usual_hour_tons") {
            self.opening = said;
            return String::new();
        } else if has("tank_tons") {
            (self.morning(&said), true)
        } else if has("tons_an_hour") {
            (self.hour(&said), true)
        } else if let Some(why) = said.get("refused").and_then(JsonValue::as_str) {
            let setting = word(&said, "setting");
            (format!("  {setting} is refused: {why}\n"), true)
        } else if let Some(why) = said.get("error").and_then(JsonValue::as_str) {
            (format!("  Not done: {why}\n"), true)
        } else if let Some(JsonValue::Object(sells)) = said.get("sells") {
            (self.sale(sells), true)
        } else if has("runs") {
            // Only a sealed month answers so. Nobody knows yet whether the refinery can.
            let runs = word(&said, "runs");
            let text = format!(
                "  The refinery is told to run at {runs}. The next morning says whether it could.\n"
            );
            (text, true)
        } else if has("earned_usd") {
            (self.earned(&said), false)
        } else if has("secret") {
            (revealed(&said), false)
        } else if has("commitment") {
            (sealed(&said), false)
        } else if has("gate_eligible") {
            ("\nAll of it is invented.\n".into(), false)
        } else {
            (format!("{line}\n"), false)
        };
        match waits && self.asks {
            true => text + "> ",
            false => text,
        }
    }

    fn morning(&mut self, seen: &JsonValue) -> String {
        let (day, days) = (number(seen, "day"), number(&self.opening, "days"));
        let (set, ran) = (word(seen, "set"), number(seen, "hours_run"));
        let mut told = format!("\nDay {day:.0}, the last is {:.0}. ", days - 1.0);
        if day > 0.0 {
            told += &format!("The refinery ran {ran:.0} hours of the last 24. ");
        }
        told += &format!("It is set to {set}.");
        if let Some(JsonValue::Number(ppm)) = seen.get("diesel_sulfur_ppm") {
            told += &format!(" Yesterday's diesel had {ppm} ppm of sulfur.");
        }
        told += "\n\n                 tons in the tank  of room                 days left   most a day    USD a ton   since yesterday      usual\n";
        let made = self.makes.iter().find(|(name, _)| *name == set);
        let usual = member(&self.opening, "usual_hour_tons");
        let made = made.map_or(usual, |(_, makes)| makes);
        for (place, stock) in STOCKS.iter().enumerate() {
            let name = stock.name;
            let of = |part: &str| number(member(&self.opening, part), name);
            let (tons, room) = (number(member(seen, "tank_tons"), name), of("room_tons"));
            // The crude lasts as long as the usual hour takes the same of it, and a product's tank has room for so long.
            let (left, most) = match place {
                0 => (tons / of("usual_hour_tons"), String::new()),
                _ => (
                    (room - tons) / number(made, name),
                    grouped(of("jetty_tons_a_day"), 0),
                ),
            };
            let left = match left.is_finite() {
                true => format!("{:.1}", left / 24.0),
                false => "-".into(),
            };
            let price = number(member(seen, "usd_a_ton"), name);
            let change = match &self.prices {
                JsonValue::Null => String::new(),
                before => format!("{:+.2}", price - number(before, name)),
            };
            told += &format!(
                "  {name:15}{:>16}  {} {:>9}{left:>11}{most:>13}{price:>13.2}{change:>18}{:>11}\n",
                grouped(tons, 0),
                bar(tons / room),
                grouped(room, 0),
                stock.dollars,
            );
        }
        if let Some(JsonValue::Array(refused)) = seen.get("refused") {
            for why in refused.iter().filter_map(JsonValue::as_str) {
                told += &format!("  Refused yesterday: {why}\n");
            }
        }
        self.prices = member(seen, "usd_a_ton").clone();
        told + "\n"
    }

    /// What an hour makes, beside the usual hour.
    fn hour(&mut self, said: &JsonValue) -> String {
        let (setting, makes) = (word(said, "setting"), member(said, "tons_an_hour"));
        let usual = member(&self.opening, "usual_hour_tons");
        let mut told = format!("  An hour at {setting} makes, in tons:\n   ");
        let mut more = 0.0;
        for stock in &STOCKS[1..] {
            let tons = number(makes, stock.name);
            let beside = tons - number(usual, stock.name);
            more += beside * number(&self.prices, stock.name);
            told += &format!(" {} {tons:.1} ({beside:+.1})", stock.name);
        }
        let (ppm, left) = (
            number(said, "diesel_sulfur_ppm"),
            number(said, "power_left_mw"),
        );
        let (more, than) = (
            grouped(more.abs(), 0),
            if more < 0.0 { "less" } else { "more" },
        );
        told += &format!(
            "\n    It is worth {more} USD {than} than the usual hour at this morning's prices, before what heat costs in catalyst.\n    \
             The diesel has {ppm:.0} ppm of sulfur, and {left:.1} MW of power are left over.\n"
        );
        self.makes.retain(|(name, _)| *name != setting);
        self.makes.push((setting.into(), makes.clone()));
        told
    }

    fn sale(&self, sells: &[(String, JsonValue)]) -> String {
        let each = sells.iter().map(|(name, _)| {
            let (tons, price) = (number_in(sells, name), number(&self.prices, name));
            format!(
                "  {} t of {name} go out today, for {} USD if the tank holds them.\n",
                grouped(tons, 0),
                grouped(tons * price, 0)
            )
        });
        each.collect()
    }

    /// What somebody earned in the month.
    fn earned(&mut self, said: &JsonValue) -> String {
        let mut told = String::new();
        if !self.ranked {
            told += "\nWhat the month brought, in USD\n\n                              earned   of what was possible          sales          crude    tanks' change       catalyst\n";
            self.ranked = true;
        }
        let usd = |name: &str| grouped(number(said, name), 0);
        let most = number(said, "most_usd");
        let share = match most > 0.0 {
            true => format!("{:.1} %", 100.0 * number(said, "earned_usd") / most),
            false => "-".into(),
        };
        told + &format!(
            "  {:20}{:>14}{share:>23}{:>15}{:>15}{:>17}{:>15}\n",
            word(said, "manager"),
            usd("earned_usd"),
            usd("sales_usd"),
            usd("crude_usd"),
            usd("stocks_usd"),
            usd("wear_usd"),
        )
    }
}

impl<W: Write> Write for Page<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        for part in bytes.split_inclusive(|byte| *byte == b'\n') {
            self.line.extend_from_slice(part);
            if part.ends_with(b"\n") {
                let line = String::from_utf8_lossy(&std::mem::take(&mut self.line)).into_owned();
                let told = self.told(line.trim_end());
                self.to.write_all(told.as_bytes())?;
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.to.flush()
    }
}

/// A sealed month hides how active its catalyst is, and gives its word beforehand.
fn sealed(said: &JsonValue) -> String {
    format!(
        "\n{}\n\nThe last number of a setting, as in 1000/1000/1000+3, is how many kelvins hotter or colder than usual the oil goes into the hydrotreater. Hotter\ntakes out more sulfur and wears the catalyst out. The catalyst was settled before the first morning, under this seal:\n  {}\n",
        sealed_rules(),
        word(said, "commitment")
    )
}

fn revealed(said: &JsonValue) -> String {
    let (secret, times) = (word(said, "secret"), number(said, "catalyst"));
    format!(
        "\nThe catalyst was {times:.4} times as active as the book says. The secret behind it is {secret}, and the seal was\n  {}\n`forl month sealed check {secret}` works both out again.\n",
        word(said, "commitment")
    )
}

const NOTHING: &JsonValue = &JsonValue::Null;

fn member<'a>(said: &'a JsonValue, name: &str) -> &'a JsonValue {
    said.get(name).unwrap_or(NOTHING)
}

fn word<'a>(said: &'a JsonValue, name: &str) -> &'a str {
    member(said, name).as_str().unwrap_or("-")
}

/// A number, or no number at all if there is none.
fn number(said: &JsonValue, name: &str) -> f64 {
    match member(said, name) {
        JsonValue::Number(text) => text.parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

fn number_in(members: &[(String, JsonValue)], name: &str) -> f64 {
    number(&JsonValue::Object(members.to_vec()), name)
}

/// 1234567.8 as 1,234,568.
fn grouped(number: f64, places: usize) -> String {
    if !number.is_finite() {
        return "-".into();
    }
    let plain = format!("{:.places$}", number.abs());
    let (whole, rest) = plain.split_at(plain.find('.').unwrap_or(plain.len()));
    let mut told = String::new();
    for (place, digit) in whole.chars().enumerate() {
        if place > 0 && (whole.len() - place).is_multiple_of(3) {
            told.push(',');
        }
        told.push(digit);
    }
    let zero = plain.bytes().all(|byte| matches!(byte, b'0' | b'.'));
    let sign = if number < 0.0 && !zero { "-" } else { "" };
    format!("{sign}{told}{rest}")
}

/// How full a tank is, in ten steps. Only an empty tank shows none, and only a full one shows ten.
fn bar(share: f64) -> String {
    let full = match share {
        share if share >= 1.0 => 10,
        share if share > 0.0 => ((share * 10.0) as usize).clamp(1, 9),
        _ => 0,
    };
    format!("[{}{}]", "#".repeat(full), ".".repeat(10 - full))
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPENING: &str = r#"{"days":3,"usual_hour_tons":{"crude":600.00,"lpg":50.00,"gasoline":100.00,"kerosene":50.00,"diesel":100.00,"coker-naphtha":25.00,"heavy-oil":150.00,"coke":50.00},"room_tons":{"crude":144000.00,"lpg":6000.00,"gasoline":12000.00,"kerosene":6000.00,"diesel":12000.00,"coker-naphtha":3000.00,"heavy-oil":18000.00,"coke":6000.00},"jetty_tons_a_day":{"lpg":3000.00,"gasoline":6000.00,"kerosene":3000.00,"diesel":6000.00,"coker-naphtha":1500.00,"heavy-oil":9000.00,"coke":3000.00},"ship_tons":72000.00}"#;

    fn morning(day: u8, gasoline: &str, set: &str) -> String {
        format!(
            r#"{{"day":{day},"tank_tons":{{"crude":72000.00,"lpg":2400.00,"gasoline":4800.00,"kerosene":2400.00,"diesel":12000.00,"coker-naphtha":0.00,"heavy-oil":7200.00,"coke":2400.00}},"usd_a_ton":{{"crude":480.00,"lpg":450.00,"gasoline":{gasoline},"kerosene":740.00,"diesel":710.00,"coker-naphtha":520.00,"heavy-oil":430.00,"coke":90.00}},"hours_run":24,"set":"{set}","diesel_sulfur_ppm":1861,"refused":["the tank for coke is empty"]}}"#
        )
    }

    /// 60 t of gasoline an hour more than usual, and 30 t of heavy oil less.
    const HOUR: &str = r#"{"setting":"1200/1000/1000","tons_an_hour":{"lpg":50.000,"gasoline":160.000,"kerosene":50.000,"diesel":100.000,"coker-naphtha":25.000,"heavy-oil":120.000,"coke":50.000},"diesel_sulfur_ppm":1500,"power_left_mw":7.250}"#;

    /// What a person sees of these lines.
    fn page(asks: bool, lines: &[&str]) -> String {
        let mut seen = Vec::new();
        let mut page = Page::new(&mut seen, asks);
        for line in lines {
            writeln!(page, "{line}").unwrap();
        }
        String::from_utf8(seen).unwrap()
    }

    /// The words of the row that begins with `name`.
    fn row<'a>(page: &'a str, name: &str) -> Vec<&'a str> {
        let rows = page
            .lines()
            .map(|line| line.split_whitespace().collect::<Vec<_>>());
        let mut found = rows.filter(|words| words.first() == Some(&name));
        let row = found.next_back().expect(name);
        row[1..].to_vec()
    }

    #[test]
    fn a_morning_says_how_long_each_tank_lasts() {
        let shown = page(false, &[OPENING, &morning(0, "700.00", "1000/1000/1000")]);
        // 72,000 t at 600 t an hour.
        assert_eq!(
            row(&shown, "crude"),
            ["72,000", "[#####.....]", "144,000", "5.0", "480.00", "480"]
        );
        // Room for 7,200 t more at 100 t an hour.
        assert_eq!(
            row(&shown, "gasoline"),
            [
                "4,800",
                "[####......]",
                "12,000",
                "3.0",
                "6,000",
                "700.00",
                "700"
            ]
        );
        assert_eq!(
            row(&shown, "diesel")[1..4],
            ["[##########]", "12,000", "0.0"]
        );
        assert_eq!(row(&shown, "coker-naphtha")[1], "[..........]");
        for part in [
            "Day 0, the last is 2.",
            "set to 1000/1000/1000",
            "1861 ppm",
            "Refused yesterday: the tank for coke is empty",
        ] {
            assert!(shown.contains(part), "{part}: {shown}");
        }
        assert!(
            !shown.contains("ran 24 hours"),
            "nothing ran before the first morning: {shown}"
        );
    }

    #[test]
    fn the_next_morning_knows_the_last_ones_prices_and_the_new_setting() {
        let shown = page(
            false,
            &[
                OPENING,
                &morning(0, "700.00", "1000/1000/1000"),
                HOUR,
                &morning(1, "693.50", "1200/1000/1000"),
                r#"{"sells":{"gasoline":1000}}"#,
                &morning(2, "695.00", "1000/1000/1000"),
            ],
        );
        let (second, third) = shown.rsplit_once("\nDay 2").unwrap();
        // 7,200 t at the new 160 t an hour.
        assert_eq!(
            row(second, "gasoline")[3..],
            ["1.9", "6,000", "693.50", "-6.50", "700"]
        );
        assert_eq!(row(second, "lpg")[6..7], ["+0.00"]);
        assert!(
            second.contains("for 693,500 USD"),
            "today's price: {second}"
        );
        // The usual setting again, and what has changed since yesterday, not since the first morning.
        assert_eq!(
            row(third, "gasoline")[3..],
            ["3.0", "6,000", "695.00", "+1.50", "700"]
        );
        assert!(
            shown.contains("The refinery ran 24 hours of the last 24."),
            "{shown}"
        );
    }

    #[test]
    fn an_hour_is_worth_what_the_mornings_prices_say() {
        let shown = page(
            false,
            &[OPENING, &morning(0, "700.00", "1000/1000/1000"), HOUR],
        );
        // 60 t at 700 and 30 t at 430.
        for part in [
            "gasoline 160.0 (+60.0)",
            "heavy-oil 120.0 (-30.0)",
            "worth 29,100 USD more",
            "1500 ppm",
            "7.2 MW",
        ] {
            assert!(shown.contains(part), "{part}: {shown}");
        }
        // As much of both the other way.
        let worse = HOUR
            .replace("160.000", "40.000")
            .replace("120.000", "180.000");
        let shown = page(
            false,
            &[OPENING, &morning(0, "700.00", "1000/1000/1000"), &worse],
        );
        assert!(shown.contains("worth 29,100 USD less"), "{shown}");
    }

    #[test]
    fn whoever_types_is_asked_after_every_answer_and_never_when_the_month_is_over() {
        let first = morning(0, "700.00", "1000/1000/1000");
        let answers = [
            (
                r#"{"sells":{"gasoline":6000}}"#,
                "6,000 t of gasoline go out today, for 4,200,000 USD",
            ),
            (
                r#"{"error":"no product is called petrol"}"#,
                "Not done: no product is called petrol",
            ),
            (
                r#"{"setting":"1200/1200/1200","refused":"too much oil"}"#,
                "1200/1200/1200 is refused: too much oil",
            ),
            (
                r#"{"runs":"1100/1000/1000"}"#,
                "The refinery is told to run at 1100/1000/1000.",
            ),
        ];
        for (line, part) in answers {
            let shown = page(true, &[OPENING, &first, line]);
            assert!(shown.contains(part) && shown.ends_with("\n> "), "{shown}");
            assert!(!page(false, &[OPENING, &first, line]).contains("> "));
        }
        let end = r#"{"month":1,"manager":"you","earned_usd":750000,"most_usd":1000000,"sales_usd":2000000,"crude_usd":1000000,"stocks_usd":-250000,"wear_usd":0}"#;
        let shown = page(
            true,
            &[
                end,
                &end.replace("you", "plans ahead"),
                r#"{"lane":"synthetic","gate_eligible":false}"#,
            ],
        );
        assert_eq!(
            row(&shown, "you"),
            [
                "750,000",
                "75.0",
                "%",
                "2,000,000",
                "1,000,000",
                "-250,000",
                "0"
            ]
        );
        assert_eq!(shown.matches("What the month brought").count(), 1);
        assert!(shown.ends_with("All of it is invented.\n"), "{shown}");
        // Nobody proved what was possible.
        assert_eq!(
            row(&page(true, &[&end.replace("most_usd", "other")]), "you")[1],
            "-"
        );
    }

    #[test]
    fn a_line_that_nobody_knows_goes_through_as_it_is() {
        for line in [r#"{"new":"ab12"}"#, "no JSON at all"] {
            assert_eq!(page(true, &[line]), format!("{line}\n"));
        }
        // A line may come in pieces.
        let mut seen = Vec::new();
        let mut page = Page::new(&mut seen, false);
        for piece in ["{\"n", "ew\":\"ab12\"}", "\nmore"] {
            page.write_all(piece.as_bytes()).unwrap();
        }
        assert_eq!(seen, b"{\"new\":\"ab12\"}\n");
    }

    #[test]
    fn a_sealed_month_shows_its_seal_first_and_its_secret_last() {
        let shown = page(true, &[r#"{"commitment":"ab12"}"#]);
        assert!(
            shown.contains("  ab12\n") && !shown.contains(['{', '>']),
            "{shown}"
        );
        assert!(
            shown.contains("nobody tells you") && shown.contains("kelvins hotter"),
            "{shown}"
        );
        let end = r#"{"month":3,"secret":"77","catalyst":0.8125,"commitment":"ab12"}"#;
        let shown = page(true, &[end]);
        for part in ["0.8125 times as active", "sealed check 77", "  ab12\n"] {
            assert!(shown.contains(part), "{part}: {shown}");
        }
        assert!(!shown.contains(['{', '>']), "{shown}");
    }

    #[test]
    fn only_a_month_to_play_has_tables() {
        for (words, yes) in [
            ("play", true),
            ("--hours h.tsv --tanks jetty=90 sealed play 3", true),
            ("sealed enter 2 5 -- play", false),
            ("--hours play", false),
            ("orders 1", false),
            ("", false),
        ] {
            let words: Vec<_> = words.split_whitespace().map(String::from).collect();
            assert_eq!(plays(&words), yes, "{words:?}");
        }
    }

    #[test]
    fn numbers_are_grouped_and_never_minus_zero() {
        for (number, places, text) in [
            (0.0, 0, "0"),
            (-0.2, 0, "0"),
            (999.6, 0, "1,000"),
            (-1_234_567.8, 0, "-1,234,568"),
            (1234.5, 1, "1,234.5"),
            (f64::NAN, 0, "-"),
        ] {
            assert_eq!(grouped(number, places), text);
        }
        assert_eq!([bar(0.001), bar(0.999)], ["[#.........]", "[#########.]"]);
    }
}
