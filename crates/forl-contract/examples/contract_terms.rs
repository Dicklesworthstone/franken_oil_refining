//! Contracts from outside. Every answer is a line of JSON.
//!
//! - `contract_terms read FILE [NAME]`: the contracts of a file that holds them by name, or one of them. Each line has the digest of its terms.
//! - `contract_terms price FILE NAME QUOTES`: what the first leg costs. QUOTES holds `quotes` (index, day, dollars or `closed`), `happened` (event, day),
//!   `measured` (property, number) and `barrels`.
//! - `contract_terms parity REFERENCE WINDOW NEGOTIATED STATED`: (29.2), and whether the stated differential is the right one.
//! - `contract_terms worth HOLDER FILE`: what it is worth to choose. Each line of FILE is a world: what the holder knows, and two prices in dollars.
//!
//! A refusal is a line too, and its exit code is the program's. Anything else that is wrong ends it with 5, and a wrong command line with 2.

use forl_contract::{
    Contract, ContractError, Event, Facts, Micro, Parity, PriceError, Quote, worth,
};
use forl_qty::{Rational, RoundingMode, RoundingPoint, RoundingRule};
use forl_types::{CivilDate, FactorId, JsonFields, JsonValue, KeyToken};
use std::collections::BTreeMap;
use std::process::ExitCode;

type Said<T> = Result<T, Box<dyn std::error::Error>>;

fn text(what: impl ToString) -> JsonValue {
    JsonValue::String(what.to_string())
}

fn say(fields: Vec<(&str, JsonValue)>) {
    let fields = fields.into_iter().map(|(k, v)| (k.to_owned(), v));
    println!("{}", JsonValue::Object(fields.collect()).render());
}

/// `num/den`, because a third has no end as a decimal number.
fn exact(usd: Rational) -> JsonValue {
    text(format!("{}/{}", usd.num(), usd.den()))
}

fn load(file: &str) -> Said<JsonValue> {
    let json = std::fs::read_to_string(file)?;
    Ok(JsonValue::parse(&json).map_err(|why| format!("{file}: {why}"))?)
}

/// 0, or the exit code of the refusal.
fn read(file: &str, only: Option<&str>) -> Said<u8> {
    let JsonValue::Object(all) = load(file)? else {
        return Err("the file holds no contracts by name".into());
    };
    let mut worst = 0;
    let mut count = 0;
    for (name, json) in &all {
        if only.is_some_and(|only| only != name) {
            continue;
        }
        count += 1;
        match Contract::from_json(json) {
            Ok(one) => say(vec![
                ("answer", text("read")),
                ("name", text(name)),
                ("id", text(&one.id)),
                ("kind", text(one.terms.kind().word())),
                ("family", text(one.terms.kind().family().word())),
                (
                    "legs",
                    JsonValue::Number(one.terms.legs().len().to_string()),
                ),
                ("may_be_fitted", JsonValue::Bool(one.may_be_fitted())),
                ("digest", text(one.digest())),
            ]),
            Err(why) => worst = worst.max(refuse(name, &why)?),
        }
    }
    if count == 0 {
        return Err("no contract has that name".into());
    }
    Ok(worst)
}

fn refuse(name: &str, why: &ContractError) -> Said<u8> {
    let Some(refusal) = why.refusal()? else {
        return Err(why.to_string().into());
    };
    say(vec![
        ("answer", text("refused")),
        ("name", text(name)),
        (
            "code",
            JsonValue::Number(refusal.code().value().to_string()),
        ),
        ("key", text(refusal.key())),
        ("subcase", refusal.subcase().map_or(JsonValue::Null, text)),
        ("class", text(format!("{:?}", refusal.class()))),
        (
            "exit",
            JsonValue::Number(refusal.exit().value().to_string()),
        ),
        ("raised_by", text(refusal.raised_by())),
        ("fix", text(refusal.fix().key())),
        ("what", text(refusal.what())),
    ]);
    Ok(refusal.exit().value())
}

fn number(o: &mut JsonFields<'_>, k: &str) -> Said<Micro> {
    match o.need(k)? {
        JsonValue::Number(text) => Micro::parse(text).ok_or_else(|| format!("{k}: {text}").into()),
        _ => Err(format!("{k} is no number").into()),
    }
}

fn price(file: &str, name: &str, quotes: &str) -> Said<u8> {
    let all = load(file)?;
    let contract = Contract::from_json(all.get(name).ok_or("no contract has that name")?)?;
    let json = load(quotes)?;
    let mut o = JsonFields::open(quotes, &json)?;
    let mut board = BTreeMap::new();
    for row in o.list("quotes")? {
        let mut row = JsonFields::open("a quote", row)?;
        let index: FactorId = row.text("index")?.parse()?;
        let day: CivilDate = row.text("day")?.parse()?;
        let quote = match row.peek("usd").and_then(JsonValue::as_str) {
            Some("closed") => {
                row.need("usd")?;
                Quote::Closed
            }
            _ => Quote::At(number(&mut row, "usd")?),
        };
        row.finish()?;
        if board.insert((index, day), quote).is_some() {
            return Err("two quotes for one day".into());
        }
    }
    let mut facts = Facts::default();
    for row in o.list("happened")? {
        let mut row = JsonFields::open("an event", row)?;
        let event = row.pick("event", Event::WORDS)?;
        facts.happened.insert(event, row.text("day")?.parse()?);
        row.finish()?;
    }
    for row in o.list("measured")? {
        let mut row = JsonFields::open("a measurement", row)?;
        let property: KeyToken = row.text("property")?.parse()?;
        facts.measured.insert(property, number(&mut row, "is")?);
        row.finish()?;
    }
    let barrels = number(&mut o, "barrels")?;
    o.finish()?;
    let legs = contract.terms.priced();
    let leg = legs.first().ok_or("nothing in it has a price")?;
    let rule = RoundingRule {
        mode: RoundingMode::HalfEven,
        granularity_minor: 1,
        at: RoundingPoint::Invoice,
    };
    let board = |index: &FactorId, day| board.get(&(index.clone(), day)).copied();
    let invoice = leg.invoice(barrels, &facts, &board, rule)?;
    let lines = invoice.price.lines.into_iter();
    say(vec![
        ("answer", text("priced")),
        ("id", text(&contract.id)),
        (
            "lines",
            JsonValue::Object(lines.map(|(k, usd)| (k, exact(usd))).collect()),
        ),
        ("usd_a_bbl", exact(invoice.price.usd)),
        ("cents", JsonValue::Number(invoice.usd.minor.to_string())),
        ("left_out_cents", exact(invoice.rounding.residual())),
    ]);
    Ok(0)
}

fn parity(words: &[String; 4]) -> Said<u8> {
    let mut numbers = [Micro(0); 4];
    for (number, word) in numbers.iter_mut().zip(words) {
        *number = Micro::parse(word).ok_or("that is no price")?;
    }
    let [reference, window, negotiated, stated] = numbers;
    let parity = Parity {
        reference: reference.exact(),
        window: window.exact(),
        negotiated,
        tolerance: Micro(0),
    };
    let differential = parity.differential()?;
    let fits = match parity.check(stated) {
        Ok(()) => true,
        Err(PriceError::OutOfParity { .. }) => false,
        Err(why) => return Err(why.into()),
    };
    say(vec![
        ("answer", text("parity")),
        ("differential", exact(differential)),
        (
            "invoice_with_stated",
            exact(window.exact().checked_add(stated.exact())?),
        ),
        ("fits", JsonValue::Bool(fits)),
    ]);
    Ok(0)
}

fn choose(holder: &str, file: &str) -> Said<u8> {
    let buys = match holder {
        "buyer" => true,
        "seller" => false,
        _ => return Err("the holder is the buyer or the seller".into()),
    };
    let worlds = std::fs::read_to_string(file)?;
    let worlds = worlds.lines().map(|line| {
        let mut words = line.split(' ');
        let knows = words.next()?.parse::<u64>().ok()?;
        let mut usd = || Micro::parse(words.next()?);
        let world = (knows, [usd()?.0, usd()?.0]);
        words.next().is_none().then_some(world)
    });
    let worlds: Option<Vec<_>> = worlds.collect();
    let choice = worth(buys, worlds.ok_or("a world is `knows price price`")?)?;
    say(vec![
        ("answer", text("worth")),
        ("bound", exact(choice.bound)),
        ("free", exact(choice.free)),
        ("worth", exact(choice.worth)),
    ]);
    Ok(0)
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["read", file] => read(file, None),
        ["read", file, name] => read(file, Some(name)),
        ["price", file, name, quotes] => price(file, name, quotes),
        ["parity", a, b, c, d] => parity(&[a, b, c, d].map(String::from)),
        ["worth", holder, file] => choose(holder, file),
        _ => {
            eprintln!("contract_terms read|price|parity|worth: see the head of the file");
            return ExitCode::from(2);
        }
    };
    match done {
        Ok(code) => ExitCode::from(code),
        Err(why) => {
            eprintln!("contract_terms: {why}");
            ExitCode::from(5)
        }
    }
}
