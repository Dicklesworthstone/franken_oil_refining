//! What the `forl` command answers (RC-58, a first slice of the plan's section 41.6; the whole is BD-101).
//!
//! [`answer`] takes the words behind `forl` and gives back what goes to standard output and standard error, and the exit code. It reads no file and no
//! clock, so the same words always get the same answer. [`run`] also knows `forl month`, which speaks with a player while it runs (RC-64).
//!
//! Exit codes are those of the plan's section 60.9: 0 answered, 2 the words were wrong, 3 a law of the plant refused, 4 this build lacks a part. A refusal
//! with a registered code exits as its row says. 1 is never used.
#![forbid(unsafe_code)]

#[cfg(feature = "month")]
mod month;
#[cfg(feature = "refinery")]
mod refinery;
mod refusals;

/// What a call gives back.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Answer {
    pub out: String,
    pub err: String,
    pub exit: u8,
}

impl Answer {
    fn told(out: String) -> Self {
        Self {
            out,
            ..Self::default()
        }
    }

    /// The words were wrong. It names one call that works.
    fn misused(what: &str, instead: &str) -> Self {
        Self {
            err: format!("forl: {what}\ntry: {instead}\n"),
            exit: 2,
            ..Self::default()
        }
    }
}

const HELP: &str = "\
forl: a refinery from crude to products, computed

  forl refinery hour     one hour: what comes and leaves, sulfur, steam and power
  forl refinery air      what goes up each chimney in that hour: CO2, CO and SO2
  forl refinery limits   what holds the refinery back in that hour: each unit's limits, the nearest first
  forl refinery crude    what a barrel of Merey crude is worth here beside Leona, at real prices of 1983 to 2022
  forl refinery best     which of eight settings of the crude tower earns the most, at the same prices
  forl refinery trip     the boilers lose their fire: how fast the steam falls, and who has to give up steam so that the rest go on
  forl refinery sulfur   one of two sulfur trains stops: how far the crude has to come down, and what every product loses
  forl refinery units    the same hour, unit by unit, a line of JSON for each quantity
  forl refinery day      24 hours, every stream and every tray, as a table (28 MB)
  forl refinery year     the cooling tower, condenser and turbine in every hour of 2019's weather
  forl month             three made-up months at this refinery: what each manager earned, and what nobody could have passed
  forl month play        run it yourself for a month: ships, eight tanks, one jetty, new prices every morning.
                         Tables at a terminal, lines of JSON for a program; --table or --json before `play` picks one
  forl month help        the rules, and how a program or an AI agent plays
  forl refusals          the codes with which FORL says no
  forl refusal 903       what one of them means, and what helps

For hour, air, limits, crude, trip and units, in thousandths of the usual flow:
  --kerosene N --diesel N --gas-oil N
Hour, air, limits, crude, best, trip, sulfur:  --merey N   thousandths of Merey crude in the Leona crude
Crude and best:  --from YEAR --to YEAR
Only trip:  --after SECONDS until steam is given up; --size N thousandths of the borrowed water and steel in the boilers
Only units: --run N     run 1 to 35 of the cracker in Burgas, instead of its middle one
Only year:  --cells N   cells of the cooling tower
Hour, air, limits, crude, best, trip, sulfur and refusal:  --json

The refinery is invented. Most of its units were held against a real plant. docs/twin.md says how well, and which were not.
";

/// Does what `forl WORDS` asks for. A month reads standard input and writes to standard output while it is played, so only what is left to say comes back.
pub fn run(words: &[String]) -> Answer {
    match words {
        [first, rest @ ..] if first == "month" => month_or_why_not(rest),
        _ => answer(words),
    }
}

#[cfg(feature = "month")]
fn month_or_why_not(words: &[String]) -> Answer {
    month::answer(words)
}

#[cfg(not(feature = "month"))]
fn month_or_why_not(_: &[String]) -> Answer {
    lacks("month")
}

/// The answer to `forl WORDS`, for every call but `forl month`.
pub fn answer(words: &[String]) -> Answer {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["help" | "--help" | "-h", ..] => Answer::told(HELP.into()),
        ["refusals"] => refusals::all(),
        ["refusal", rest @ ..] => refusals::one(rest),
        ["refinery", rest @ ..] => refinery_or_why_not(rest),
        [other, ..] => Answer::misused(&format!("there is no `{other}`"), "forl"),
    }
}

#[cfg(feature = "refinery")]
fn refinery_or_why_not(words: &[&str]) -> Answer {
    refinery::answer(words)
}

#[cfg(not(feature = "refinery"))]
fn refinery_or_why_not(_: &[&str]) -> Answer {
    lacks("refinery")
}

/// This build was made without a part.
#[cfg(not(all(feature = "month", feature = "refinery")))]
fn lacks(part: &str) -> Answer {
    Answer {
        err: format!(
            "forl: this build has no {part}\ntry: cargo install --locked --path crates/forl-cli --features refinery,month\n"
        ),
        exit: 4,
        ..Answer::default()
    }
}

/// Text as JSON writes it.
fn quoted(text: &str) -> String {
    forl_types::JsonValue::String(text.into()).render()
}
