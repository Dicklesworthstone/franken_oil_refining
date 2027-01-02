//! Keep an account of RINs: `rfs_account FILE [PACK]`. PACK is a `forl.rule-pack.v1`; without one it is the pack that ships.
//!
//! The file has one step in each line, and `#` begins a remark:
//!
//! ```text
//! start 2025                                         the account's first year
//! known 2026-12-31                                   by which day a rule has to be known, for the lines below
//! buy RIN-2025-D4-1 36000
//! open 1000000                                       settle the next year, for so many gallons
//! retire RIN-2025-D4-1 36000 diesel advanced total
//! close
//! cost 2026 3.00 1.95 1.95 1.79 - -                  dollars for D3, D4, D5, D6, D7 and a waiver credit
//! ```
//!
//! Each step answers with a line of JSON. A refusal is one too, ends the run, and its exit code is the program's. A file that cannot be read ends it with 5, and a wrong
//! command line with 2.

use forl_rulebook::day;
use forl_rulebook::gazette::RulePack;
use forl_rulebook::rfs::{
    CATEGORIES, PARTS, Parts, Prices, Retired, RfsAccount, RinLotId, cheapest, law, pack,
};
use forl_types::{CivilDate, Digest32, JsonValue, Refusal, RegistryError, UtcInstant};
use std::process::ExitCode;

const WORDS: [&str; 4] = ["cellulosic", "diesel", "advanced", "total"];

fn text(value: impl Into<String>) -> JsonValue {
    JsonValue::String(value.into())
}

fn number(value: impl ToString) -> JsonValue {
    JsonValue::Number(value.to_string())
}

fn say(members: Vec<(&str, JsonValue)>) {
    let members = members.into_iter();
    let line = JsonValue::Object(members.map(|(name, value)| (name.into(), value)).collect());
    println!("{}", line.render());
}

fn parts(parts: Parts) -> JsonValue {
    let each = CATEGORIES.iter().zip(parts).map(|(name, parts)| {
        let rins = format!("{}.{:04}", parts / PARTS, parts % PARTS);
        ((*name).to_owned(), text(rins))
    });
    JsonValue::Object(each.collect())
}

/// Why a run ends.
enum End {
    Refused(Result<Refusal, RegistryError>),
    Unread(String),
}

impl From<String> for End {
    fn from(why: String) -> Self {
        Self::Unread(why)
    }
}

/// Turn an error of the crate into its registered refusal.
fn refuse<E>(why: E) -> End
where
    for<'a> Refusal: TryFrom<&'a E, Error = RegistryError>,
{
    End::Refused(Refusal::try_from(&why))
}

fn parsed<T: std::str::FromStr>(word: &str) -> Result<T, End> {
    word.parse()
        .map_err(|_| End::Unread(format!("{word} is no number that fits here")))
}

struct Run {
    pack: RulePack,
    account: Option<RfsAccount>,
    known: UtcInstant,
}

impl Run {
    fn account(&mut self) -> Result<&mut RfsAccount, End> {
        let account = self.account.as_mut();
        account.ok_or_else(|| End::Unread("no account was started".into()))
    }

    fn step(&mut self, words: &[&str]) -> Result<(), End> {
        match words {
            ["start", year] => {
                self.account = Some(RfsAccount::starting(parsed(year)?, [0; 4]));
                say(vec![("step", text("start")), ("year", number(year))]);
            }
            ["known", date] => {
                let date: CivilDate = date.parse().map_err(|why| format!("{date}: {why}"))?;
                if !(1700..=2200).contains(&date.year()) {
                    return Err(format!("{} is out of the calendar", date.year()).into());
                }
                self.known = day(
                    i64::from(date.year()),
                    i64::from(date.month()),
                    i64::from(date.day()),
                );
            }
            ["buy", lot, rins] => {
                let id = named(lot)?;
                let rins = parsed(rins)?;
                self.account()?.buy(id, rins).map_err(refuse)?;
                say(vec![
                    ("step", text("buy")),
                    ("lot", text(*lot)),
                    ("rins", number(rins)),
                ]);
            }
            ["open", gallons] => {
                let known = self.known;
                let year = self.account()?.year();
                let law = law(&self.pack, year, known).map_err(refuse)?;
                let gallons = parsed(gallons)?;
                let account = self.account()?;
                account.open(&law, gallons).map_err(refuse)?;
                let sources = law.sources.iter().map(text).collect();
                say(vec![
                    ("step", text("open")),
                    ("year", number(year)),
                    ("gallons", number(gallons)),
                    ("standards", text(format!("{:?}", law.standards))),
                    ("sources", JsonValue::Array(sources)),
                    ("carried", parts(account.carried())),
                    ("owes", parts(account.owing())),
                ]);
            }
            ["retire", lot, rins, toward @ ..] => {
                let mut one = Retired {
                    lot: named(lot)?,
                    rins: parsed(rins)?,
                    toward: [false; 4],
                };
                for word in toward {
                    let place = WORDS.iter().position(|known| known == word);
                    one.toward[place.ok_or_else(|| format!("{word} is no category"))?] = true;
                }
                let account = self.account()?;
                account.retire(&[one]).map_err(refuse)?;
                say(vec![
                    ("step", text("retire")),
                    ("lot", text(*lot)),
                    ("rins", number(one.rins)),
                    ("toward", text(toward.join(" "))),
                    ("owes", parts(account.owing())),
                ]);
            }
            ["close"] => {
                let account = self.account()?;
                let year = account.year();
                let short = account.close().map_err(refuse)?;
                let left = account.lots().iter();
                let left = left.map(|(lot, rins)| (lot.to_string(), number(rins)));
                say(vec![
                    ("step", text("close")),
                    ("year", number(year)),
                    ("short", parts(short)),
                    ("left", JsonValue::Object(left.collect())),
                ]);
            }
            ["cost", year, d3, d4, d5, d6, d7, waiver] => {
                let law = law(&self.pack, parsed(year)?, self.known).map_err(refuse)?;
                let [d7, waiver] = [d7, waiver].map(|word| Some(*word).filter(|word| *word != "-"));
                // A price that is none is refused here, before anything is reckoned: the line below is not there then.
                let prices = Prices::usd([d3, d4, d5, d6], d7, waiver).map_err(refuse)?;
                say(vec![
                    ("step", text("prices")),
                    ("card", text(format!("{prices:?}"))),
                ]);
                let found = cheapest(law.standards, prices).map_err(refuse)?;
                let each = [prices.d3, prices.d4, prices.d5, prices.d6].map(i64::from);
                let each = law.standards.into_iter().zip(each);
                let four: i64 = each.map(|(rins, price)| i64::from(rins) * price).sum();
                let exact = found.usd_a_barrel();
                say(vec![
                    ("step", text("cost")),
                    ("year", number(law.year)),
                    ("buys", text(format!("{:?}", found.buys))),
                    (
                        "proved",
                        JsonValue::Bool(found.proved(law.standards, prices)),
                    ),
                    ("micro_usd_a_barrel", number(found.micro_usd_a_barrel())),
                    (
                        "usd_a_barrel",
                        text(format!("{}/{}", exact.num(), exact.den())),
                    ),
                    // What it would come to if each category were paid for on its own.
                    ("four_times_micro_usd", number(four * 42 / 100)),
                ]);
            }
            _ => return Err(format!("{} is no step", words.join(" ")).into()),
        }
        Ok(())
    }
}

fn named(lot: &str) -> Result<RinLotId, End> {
    RinLotId::parse(lot).ok_or_else(|| End::Unread(format!("{lot} is no lot")))
}

fn load(file: &str, own: Option<&String>) -> Result<(String, RulePack), String> {
    let read = |path: &str| std::fs::read_to_string(path).map_err(|why| format!("{path}: {why}"));
    let steps = read(file)?;
    let pack = match own {
        Some(path) => RulePack::parse(&read(path)?).map_err(|why| format!("{path}: {why}"))?,
        None => pack().map_err(|why| why.to_string())?,
    };
    say(vec![
        ("step", text("inputs")),
        (
            "steps",
            text(Digest32::of_content(steps.as_bytes()).to_string()),
        ),
        ("pack", text(pack.name.as_str())),
        ("editions", number(pack.editions().len())),
    ]);
    Ok((steps, pack))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (file, own) = match &args[..] {
        [file] => (file, None),
        [file, own] => (file, Some(own)),
        _ => {
            eprintln!("rfs_account FILE [PACK]");
            return ExitCode::from(2);
        }
    };
    let (steps, pack) = match load(file, own) {
        Ok(both) => both,
        Err(why) => {
            eprintln!("rfs_account: {why}");
            return ExitCode::from(5);
        }
    };
    let mut run = Run {
        pack,
        account: None,
        known: UtcInstant(i64::MAX),
    };
    for (place, line) in steps.lines().enumerate() {
        let words = line.split('#').next().unwrap_or_default();
        let words: Vec<&str> = words.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let refusal = match run.step(&words) {
            Ok(()) => continue,
            Err(End::Refused(Ok(refusal))) => refusal,
            Err(End::Refused(Err(why))) => {
                eprintln!("rfs_account: line {}: {why}", place + 1);
                return ExitCode::from(5);
            }
            Err(End::Unread(why)) => {
                eprintln!("rfs_account: line {}: {why}", place + 1);
                return ExitCode::from(5);
            }
        };
        say(vec![
            ("step", text("refused")),
            ("line", number(place + 1)),
            ("asked", text(words.join(" "))),
            ("code", number(refusal.code().value())),
            ("key", text(refusal.key())),
            ("subcase", refusal.subcase().map_or(JsonValue::Null, text)),
            ("class", text(format!("{:?}", refusal.class()))),
            ("exit", number(refusal.exit().value())),
            ("owner", text(refusal.owner())),
            ("raised_by", text(refusal.raised_by())),
            ("fix", text(refusal.fix().key())),
            ("what", text(refusal.what())),
        ]);
        return ExitCode::from(refusal.exit().value());
    }
    ExitCode::SUCCESS
}
