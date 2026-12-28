//! What the `forl` command answers (RC-58, a first slice of the plan's section 41.6; the whole is BD-101).
//!
//! [`answer`] takes the words behind `forl` and gives back what goes to standard output and standard error, and the exit code. It reads no file and no
//! clock, so the same words always get the same answer.
//!
//! Exit codes are those of the plan's section 60.9: 0 answered, 2 the words were wrong, 3 a law of the plant refused, 4 this build lacks a part. A refusal
//! with a registered code exits as its row says. 1 is never used.
#![forbid(unsafe_code)]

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
  forl refinery crude    what a barrel of Merey crude is worth here beside Leona, at real prices of 1983 to 2022
  forl refinery units    the same hour, unit by unit, a line of JSON for each quantity
  forl refinery day      24 hours, every stream and every tray, as a table (28 MB)
  forl refinery year     the cooling tower, condenser and turbine in every hour of 2019's weather
  forl refusals          the codes with which FORL says no
  forl refusal 903       what one of them means, and what helps

For hour, air, crude and units, in thousandths of the usual flow:
  --kerosene N --diesel N --gas-oil N
Hour, air, crude:  --merey N   thousandths of Merey crude in the Leona crude
Only crude: --from YEAR --to YEAR
Only units: --run N     run 1 to 35 of the cracker in Burgas, instead of its middle one
Only year:  --cells N   cells of the cooling tower
Hour, air, crude and refusal:  --json

The refinery is invented. Most of its units were held against a real plant. docs/twin.md says how well, and which were not.
";

/// The answer to `forl WORDS`.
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
    Answer {
        err: "forl: this build has no refinery\ntry: cargo install --locked --path crates/forl-cli --features refinery\n".into(),
        exit: 4,
        ..Answer::default()
    }
}

/// Text as JSON writes it.
fn quoted(text: &str) -> String {
    forl_types::JsonValue::String(text.into()).render()
}
