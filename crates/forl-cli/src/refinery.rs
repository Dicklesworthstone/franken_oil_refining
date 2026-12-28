//! `forl refinery`: the refinery of `forl-archetype`, asked for an hour, a day or a year.

use crate::{Answer, quoted, refusals};
use forl_archetype::air::{Plume, plumes};
use forl_archetype::choice::{Built, Refusal, Row, refusal, rows};
use forl_archetype::site::cooling::CELLS;
use forl_archetype::site::{Hour, basis, run_dates, told};
use forl_archetype::{Crew, state, year};
use threads::Threads;

mod threads;

/// What an hour takes, for `hour` and for `air`.
const SETTING: [&str; 5] = ["--kerosene", "--diesel", "--gas-oil", "--merey", "--json"];

/// The words behind a verb: `--name NUMBER` pairs and `--json`.
struct Asked<'a> {
    numbers: Vec<(&'a str, u32)>,
    json: bool,
}

impl<'a> Asked<'a> {
    fn read(words: &[&'a str], known: &[&str]) -> Result<Self, Answer> {
        let instead = "forl refinery hour --diesel 920";
        let mut asked = Self {
            numbers: Vec::new(),
            json: false,
        };
        let mut words = words.iter();
        while let Some(word) = words.next() {
            if !known.contains(word) {
                let known = known.join(", ");
                let what = match known.as_str() {
                    "" => format!("`{word}` has no place here"),
                    known => format!("`{word}` has no place here; it takes {known}"),
                };
                return Err(Answer::misused(&what, instead));
            }
            if *word == "--json" {
                asked.json = true;
                continue;
            }
            let Some(number) = words.next().and_then(|number| number.parse().ok()) else {
                let what = format!("`{word}` needs a whole number behind it");
                return Err(Answer::misused(&what, instead));
            };
            if asked.numbers.iter().any(|(name, _)| name == word) {
                return Err(Answer::misused(&format!("`{word}` stands twice"), instead));
            }
            asked.numbers.push((word, number));
        }
        Ok(asked)
    }

    fn or(&self, name: &str, usual: u32) -> u32 {
        let found = self.numbers.iter().find(|(known, _)| *known == name);
        found.map_or(usual, |(_, number)| *number)
    }

    /// Kerosene, diesel and gas oil in thousandths of their usual flows.
    fn setting(&self) -> [u32; 3] {
        ["--kerosene", "--diesel", "--gas-oil"].map(|name| self.or(name, 1000))
    }
}

pub(crate) fn answer(words: &[&str]) -> Answer {
    let given = match words {
        ["hour", rest @ ..] => Asked::read(rest, &SETTING).and_then(|asked| hour(&asked)),
        ["air", rest @ ..] => Asked::read(rest, &SETTING).and_then(|asked| air(&asked)),
        ["units", rest @ ..] => {
            Asked::read(rest, &["--kerosene", "--diesel", "--gas-oil", "--run"])
                .map(|asked| units(&asked))
        }
        ["day", rest @ ..] => Asked::read(rest, &[]).map(|_| day()),
        ["year", rest @ ..] => Asked::read(rest, &["--cells"]).map(|asked| weather(&asked)),
        _ => Err(Answer::misused(
            "ask the refinery for hour, air, units, day or year",
            "forl refinery hour",
        )),
    };
    given.unwrap_or_else(|misused| misused)
}

/// A law of the plant said no.
fn refused((code, words): Refusal, json: bool) -> Answer {
    let exit = code.and_then(refusals::exit).unwrap_or(3);
    let named = code.and_then(refusals::line);
    let named = named.unwrap_or_else(|| "a refusal without a registered code".into());
    if json {
        let code = code.map_or("null".into(), |code| code.to_string());
        return Answer {
            out: format!(
                r#"{{"refused":{{"code":{code},"exit":{exit},"helps":{},"what":{}}}}}"#,
                quoted(&named),
                quoted(&words)
            ) + "\n",
            exit,
            ..Answer::default()
        };
    }
    Answer {
        err: format!("{named}\n{words}\n"),
        exit,
        ..Answer::default()
    }
}

/// The setting of an hour, and the thousandths of Merey in its crude.
fn mixture(asked: &Asked<'_>) -> Result<([u32; 3], u32), Answer> {
    match asked.or("--merey", 0) {
        merey @ 0..=1000 => Ok((asked.setting(), merey)),
        _ => Err(Answer::misused(
            "a mixture holds at most 1000 thousandths of Merey",
            "forl refinery hour --merey 200",
        )),
    }
}

/// One line of JSON: the setting, and `rest` behind it.
fn as_json([kerosene, diesel, gas_oil]: [u32; 3], merey: u32, rest: &str) -> Answer {
    let set = format!(
        r#""kerosene":{kerosene},"diesel":{diesel},"gas_oil":{gas_oil},"merey":{merey},"lane":"synthetic""#
    );
    Answer::told(format!("{{{set},{rest}}}\n"))
}

/// The hour in words, and `rest` below it.
fn as_page([kerosene, diesel, gas_oil]: [u32; 3], merey: u32, rest: &str) -> Answer {
    Answer::told(format!(
        "One hour at {kerosene}, {diesel} and {gas_oil} thousandths of the usual kerosene, diesel and gas oil, from Leona crude with {merey} thousandths of Merey.\n\n{rest}"
    ))
}

fn hour(asked: &Asked<'_>) -> Result<Answer, Answer> {
    let (setting, merey) = mixture(asked)?;
    let found = Built::for_leona().and_then(|built| {
        let (basis, site) = built.takes(merey)?;
        rows(&basis, &site, setting)
    });
    let rows = found.map_err(|refusal| refused(refusal, asked.json))?;
    if !asked.json {
        return Ok(as_page(setting, merey, &page(&rows)));
    }
    let rows = rows.iter().map(|(name, value, unit)| {
        let (name, unit) = (quoted(name), quoted(unit));
        format!(r#"{{"name":{name},"value":{value},"unit":{unit}}}"#)
    });
    let rows = rows.collect::<Vec<_>>().join(",");
    Ok(as_json(setting, merey, &format!(r#""rows":[{rows}]"#)))
}

fn air(asked: &Asked<'_>) -> Result<Answer, Answer> {
    let (setting, merey) = mixture(asked)?;
    let found = Built::for_leona().and_then(|built| {
        let (basis, site) = built.takes(merey)?;
        plumes(&basis, &site, setting)
    });
    let found = found.map_err(|refusal| refused(refusal, asked.json))?;
    let a_ton = 1e3 * found.all.co2_t_h / found.crude_t_h;
    if asked.json {
        let json = |one: &Plume| {
            let (gas, kind) = (quoted(one.gas), quoted(one.kind));
            let (co2, co, so2) = (one.co2_t_h, one.co_kg_h, one.so2_kg_h);
            format!(
                r#"{{"gas":{gas},"kind":{kind},"co2_t_h":{co2},"co_kg_h":{co},"so2_kg_h":{so2}}}"#
            )
        };
        let each: Vec<_> = found.each.iter().map(json).collect();
        let (each, all) = (each.join(","), json(&found.all));
        let rest = format!(r#""co2_kg_a_ton_of_crude":{a_ton},"all":{all},"chimneys":[{each}]"#);
        return Ok(as_json(setting, merey, &rest));
    }
    let mut told = format!(
        "{:46}{:>9}{:>9}{:>9}\n",
        "", "CO2 t/h", "CO kg/h", "SO2 kg/h"
    );
    for one in found.each.iter().chain([&found.all]) {
        let (co2, co, so2) = (one.co2_t_h, one.co_kg_h, one.so2_kg_h);
        told += &format!("{:46}{co2:>9.3}{co:>9.3}{so2:>9.3}\n", one.gas);
    }
    told += &format!(
        "\n{a_ton:.1} kg of CO2 for a ton of crude. There is no sulfur plant: the acid gases leave unburnt and are not in here.\n"
    );
    Ok(as_page(setting, merey, &told))
}

/// The rows of an hour under headings, in the order in which one asks for them.
fn page(rows: &[Row]) -> String {
    let heading = |name: &str| match name {
        _ if name.starts_with("product.") => 0,
        "fuel_gas_burnt"
        | "turbine"
        | "gas_machines"
        | "pumps"
        | "propane_loop"
        | "cooling_fans"
        | "heat_into_the_tower"
        | "power_left"
        | "steam_left" => 1,
        "atoms_lost" | "heat_lost" | "beside" => 3,
        _ => 2,
    };
    let headings = [
        "leaves the site, before it burns its own gas",
        "steam and power",
        "inside the units",
        "the books (atoms and heat have to be 0)",
    ];
    let mut told = String::new();
    for (number, title) in headings.into_iter().enumerate() {
        told += &format!("{title}\n");
        for (name, value, unit) in rows.iter().filter(|row| heading(&row.0) == number) {
            let name = name.strip_prefix("product.").unwrap_or(name);
            told += &format!("  {name:32}{value:>12.3} {unit}\n");
        }
    }
    told
}

fn units(asked: &Asked<'_>) -> Answer {
    let run = asked.or("--run", 0) as usize;
    let runs = run_dates().len();
    if run > runs {
        return Answer::misused(
            &format!("the plant in Burgas has runs 1 to {runs}"),
            "forl refinery units --run 1",
        );
    }
    let [kerosene, diesel, gas_oil] = asked.setting().map(|share| f64::from(share) / 1e3);
    let hour = Hour {
        kerosene,
        diesel,
        gas_oil,
        run: run.checked_sub(1),
    };
    match told(&basis(), hour) {
        Ok(told) => Answer::told(told.lines),
        Err(error) => refused(refusal(error), false),
    }
}

fn day() -> Answer {
    let hours: Vec<_> = (0..state::HOURS).collect();
    match state::state(&hours, &Threads) {
        Ok(table) => Answer::told(table),
        Err(words) => refused((None, words), false),
    }
}

fn weather(asked: &Asked<'_>) -> Answer {
    let cells = asked.numbers.first().map_or(CELLS, |cells| cells.1.into());
    if cells < 1.0 {
        return Answer::misused("a tower has a cell", "forl refinery year --cells 3000");
    }
    Answer::told(year::table(cells, &Threads))
}
