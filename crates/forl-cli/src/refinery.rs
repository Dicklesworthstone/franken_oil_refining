//! `forl refinery`: the refinery of `forl-archetype`, asked for an hour, a day or a year.

use crate::{Answer, quoted, refusals};
use forl_archetype::air::{Plume, plumes};
use forl_archetype::choice::{Built, MENU, Refusal, Row, refusal, rows};
use forl_archetype::limits::{End, Origin, PlantLimit, nearest};
use forl_archetype::site::cooling::CELLS;
use forl_archetype::site::{Hour, basis, run_dates, told};
use forl_archetype::worth::{Beside, Earned, Settings, YEARS, Yields, months};
use forl_archetype::{Crew, state, year};
use threads::Threads;

mod sulfur;
mod threads;
mod trip;

/// What an hour takes, for `hour`, `air` and `limits`.
const SETTING: [&str; 5] = ["--kerosene", "--diesel", "--gas-oil", "--merey", "--json"];

/// The same, and the years of the prices, for `crude`.
const CRUDE: [&str; 7] = [
    "--kerosene",
    "--diesel",
    "--gas-oil",
    "--merey",
    "--from",
    "--to",
    "--json",
];

const BEST: [&str; 4] = ["--merey", "--from", "--to", "--json"];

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
        ["limits", rest @ ..] => Asked::read(rest, &SETTING).and_then(|asked| limits(&asked)),
        ["crude", rest @ ..] => Asked::read(rest, &CRUDE).and_then(|asked| crude(&asked)),
        ["best", rest @ ..] => Asked::read(rest, &BEST).and_then(|asked| best(&asked)),
        ["sulfur", rest @ ..] => {
            Asked::read(rest, &sulfur::WORDS).and_then(|asked| sulfur::sulfur(&asked))
        }
        ["trip", rest @ ..] => Asked::read(rest, &trip::WORDS).and_then(|asked| trip::trip(&asked)),
        ["units", rest @ ..] => {
            Asked::read(rest, &["--kerosene", "--diesel", "--gas-oil", "--run"])
                .map(|asked| units(&asked))
        }
        ["day", rest @ ..] => Asked::read(rest, &[]).map(|_| day()),
        ["year", rest @ ..] => Asked::read(rest, &["--cells"]).map(|asked| weather(&asked)),
        _ => Err(Answer::misused(
            "ask the refinery for hour, air, limits, crude, best, trip, sulfur, units, day or year",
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
    told += &format!("\n{a_ton:.1} kg of CO2 for a ton of crude. There is no flare in here.\n");
    Ok(as_page(setting, merey, &told))
}

/// The years of the prices that are asked for.
fn years(asked: &Asked<'_>, instead: &str) -> Result<[u16; 2], Answer> {
    let [first, last] = YEARS.map(u32::from);
    let [from, to] = [("--from", 2012), ("--to", 2021)].map(|(name, usual)| asked.or(name, usual));
    if first <= from && from <= to && to <= last {
        return Ok([from as u16, to as u16]);
    }
    let what = format!("the prices reach from {first} to {last}, and --from comes before --to");
    Err(Answer::misused(&what, instead))
}

/// What a barrel of Merey is worth here beside one of Leona, year by year.
fn crude(asked: &Asked<'_>) -> Result<Answer, Answer> {
    let instead = "forl refinery crude --merey 100 --from 2012 --to 2021";
    let merey = asked.or("--merey", 100);
    if !(1..=1000).contains(&merey) {
        let what = "it takes 1 to 1000 thousandths of Merey in the mixture to say what it is worth";
        return Err(Answer::misused(what, instead));
    }
    let [from, to] = years(asked, instead)?;
    let setting = asked.setting();
    let found = Built::for_leona().and_then(|built| {
        let ran = Threads.each(&[0, merey], |&merey| {
            let (basis, site) = built.takes(merey)?;
            Ok(Yields::of(&rows(&basis, &site, setting)?))
        });
        ran.into_iter().collect::<Result<Vec<_>, Refusal>>()
    });
    let ran = found.map_err(|refusal| refused(refusal, asked.json))?;
    let beside = Beside {
        usual: ran[0],
        mixed: ran[1],
        share: f64::from(merey) / 1e3,
    };
    let years = beside.years(from, to);
    if asked.json {
        let each = years.iter().map(|year| {
            let ([leona, heavier], [leonas, mereys]) = (year.crude, year.brings);
            let (of, months, may, less) = (year.year, year.months, year.may_cost, year.discount().0);
            format!(
                r#"{{"year":{of},"months":{months},"crude_20_to_25_api":{leona},"crude_20_api_or_less":{heavier},"products_of_leona":{leonas},"products_of_merey":{mereys},"merey_may_cost":{may},"discount":{less}}}"#
            )
        });
        let each = each.collect::<Vec<_>>().join(",");
        let rest = format!(r#""unit":"dollars of the day a barrel","years":[{each}]"#);
        return Ok(as_json(setting, merey, &rest));
    }
    let mut told = String::from(CRUDE_HEAD);
    for year in &years {
        let ([leona, heavier], [leonas, mereys]) = (year.crude, year.brings);
        let (of, may, less) = (year.year, year.may_cost, year.discount().0);
        told += &format!(
            "{of:<6}{leona:>10.2}{leonas:>10.2}{mereys:>10.2}{may:>11.2}{less:>10.2}{heavier:>14.2}\n"
        );
    }
    told += CRUDE_NOTE;
    Ok(as_page(setting, merey, &told))
}

const CRUDE_HEAD: &str = "         \
      Leona's     Leona     Merey  Merey may               20 API or
year       class    brings    brings       cost  discount     less cost
";

const CRUDE_NOTE: &str = "
Dollars of the day a barrel, means of a year's months. The prices are real (EIA, refiners in the United States), the refinery is invented.
Leona's class is imported crude of 20.1 to 25.0 degrees API. At what Merey may cost, the refinery earns as much with it as with Leona.
Coke, energy, freight, sulfur and credits for renewable fuel are not in it.
This is no forecast of a price: what real crude of 20 degrees or less cost, in the last column, does not follow it (docs/twin.md).
";

/// The names of the settings in `MENU`. A is the usual one.
const LETTERS: [char; MENU.len()] = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H'];

/// Which setting of the crude tower earns the most, year by year. One that a law refuses is named and takes no part.
fn best(asked: &Asked<'_>) -> Result<Answer, Answer> {
    let (_, merey) = mixture(asked)?;
    let [from, to] = years(asked, "forl refinery best --from 2012 --to 2021")?;
    let found = Built::for_leona().and_then(|built| {
        let (basis, site) = built.takes(merey)?;
        Ok(Threads.each(&MENU, |&setting| rows(&basis, &site, setting)))
    });
    let ran = found.map_err(|refusal| refused(refusal, asked.json))?;
    // Everything is told beside the usual setting. Without it there is nothing to tell.
    if let Err(refusal) = &ran[0] {
        return Err(refused(refusal.clone(), asked.json));
    }
    let (names, yields) = LETTERS
        .iter()
        .zip(&ran)
        .filter_map(|(name, ran)| Some((*name, Yields::of(ran.as_ref().ok()?))))
        .unzip();
    let share = f64::from(merey) / 1e3;
    let settings = Settings { yields, share };
    let all = months(from, to);
    let each = all.chunk_by(|one, next| one.year == next.year);
    let ranking = Ranking {
        merey,
        names,
        years: each.map(|of| (of[0].year, settings.over(of))).collect(),
        all: settings.over(&all),
        ran,
    };
    Ok(Answer::told(if asked.json {
        ranking.json()
    } else {
        ranking.page()
    }))
}

/// What `best` found.
struct Ranking {
    merey: u32,
    /// Those that take part, in the order of the numbers in `Earned`.
    names: Vec<char>,
    years: Vec<(u16, Earned)>,
    all: Earned,
    /// An hour at each setting of `MENU`, or why there is none.
    ran: Vec<Result<Vec<Row>, Refusal>>,
}

/// The electricity that a setting leaves, MW.
fn power(rows: &[Row]) -> f64 {
    let left = rows.iter().find(|row| row.0 == "power_left");
    left.map_or(f64::NAN, |row| row.1)
}

impl Ranking {
    fn json(&self) -> String {
        let set = LETTERS.iter().zip(MENU).zip(&self.ran);
        let set = set.map(|((name, [kerosene, diesel, gas_oil]), ran)| {
            let rest = match ran {
                Ok(rows) => format!(r#""power_left_mw":{}"#, power(rows)),
                Err((code, words)) => {
                    let code = code.map_or("null".into(), |code| code.to_string());
                    format!(r#""refused":{{"code":{code},"what":{}}}"#, quoted(words))
                }
            };
            format!(
                r#"{{"setting":"{name}","kerosene":{kerosene},"diesel":{diesel},"gas_oil":{gas_oil},{rest}}}"#
            )
        });
        let set = set.collect::<Vec<_>>().join(",");
        let years = self.years.iter();
        let years = years.map(|(year, of)| format!(r#"{{"year":{year},{}}}"#, self.earned(of)));
        let years = years.collect::<Vec<_>>().join(",");
        let (merey, all) = (self.merey, self.earned(&self.all));
        let unit = "dollars of the day a barrel of crude, more than setting A";
        format!(
            r#"{{"merey":{merey},"lane":"synthetic","unit":"{unit}","settings":[{set}],"years":[{years}],"all":{{{all}}}}}"#
        ) + "\n"
    }

    fn earned(&self, of: &Earned) -> String {
        let named = |values: Vec<String>| {
            let pairs = self.names.iter().zip(values);
            let pairs = pairs.map(|(name, value)| format!(r#""{name}":{value}"#));
            pairs.collect::<Vec<_>>().join(",")
        };
        let more = named(of.more.iter().map(f64::to_string).collect());
        let won = named(of.won.iter().map(usize::to_string).collect());
        let (months, best, knowing) = (of.months, self.names[of.best()], of.knowing);
        format!(
            r#""months":{months},"best":"{best}","more":{{{more}}},"months_won":{{{won}}},"knowing_the_prices":{knowing}"#
        )
    }

    fn page(&self) -> String {
        let mut told = format!(
            "Eight settings of the crude tower, on Leona crude with {} thousandths of Merey. A is the usual one.\n\n{:9}{:>9}{:>8}{:>9}{:>16}\n",
            self.merey, "setting", "kerosene", "diesel", "gas oil", "power left, MW"
        );
        for ((name, [kerosene, diesel, gas_oil]), ran) in LETTERS.iter().zip(MENU).zip(&self.ran) {
            told += &format!("{name:<9}{kerosene:>9}{diesel:>8}{gas_oil:>9}");
            told += &match ran {
                Ok(rows) => format!("{:>16.1}\n", power(rows)),
                Err((code, _)) => {
                    let named = code.and_then(refusals::line);
                    let named = named.unwrap_or_else(|| "without a registered code".into());
                    format!("  refused: {}\n", named.trim_end())
                }
            };
        }
        told += "\nWhat a setting brings more than A\n      ";
        for name in &self.names[1..] {
            told += &format!("{name:>8}");
        }
        told += "    best  in months\n";
        let years = self.years.iter().map(|(year, of)| (year.to_string(), of));
        for (head, of) in years.chain([("all".into(), &self.all)]) {
            let more = of.more[1..].iter().map(|more| format!("{more:>8.2}"));
            let (best, more) = (of.best(), more.collect::<String>());
            let (name, won, months) = (self.names[best], of.won[best], of.months);
            told += &format!("{head:<6}{more}{name:>8}{won:>5} of {months}\n");
        }
        let (all, best) = (&self.all, self.all.best());
        told += &format!(
            "\nOver all {} months {} brings {:.2} more than A. Whoever knew the prices of every month beforehand would bring {:.2} more.\n",
            all.months, self.names[best], all.more[best], all.knowing
        );
        told + BEST_NOTE
    }
}

/// The page shows what has less room than this, as a share of all that it could have. `--json` shows the rest too.
const NEAR: f64 = 0.5;

fn limits(asked: &Asked<'_>) -> Result<Answer, Answer> {
    let (setting, merey) = mixture(asked)?;
    let found = Built::for_leona().and_then(|built| {
        let (basis, site) = built.takes(merey)?;
        nearest(&basis, &site, setting)
    });
    let all = found.map_err(|refusal| refused(refusal, asked.json))?;
    let unit = |one: &PlantLimit| {
        let unit = one.unit.as_ref().map_or("shared", |unit| unit.as_str());
        unit.strip_prefix("refinery/").unwrap_or(unit).to_owned()
    };
    if asked.json {
        let end = |value: f64| match value.is_finite() {
            true => value.to_string(),
            false => "null".into(),
        };
        let json = |one: &PlantLimit| {
            let used = &one.used;
            let passport = one.passport();
            let passport = passport.map_or("null".into(), |id| quoted(id.as_str()));
            format!(
                r#"{{"unit":{},"limit":{},"passport":{passport},"origin":{},"what":{},"value":{},"least":{},"most":{},"room":{}}}"#,
                quoted(&unit(one)),
                quoted(used.name),
                quoted(used.origin.as_str()),
                quoted(used.variable),
                used.value(),
                end(used.supported()[0]),
                end(used.supported()[1]),
                used.room()
            )
        };
        let all = all.iter().map(json).collect::<Vec<_>>().join(",");
        return Ok(as_json(setting, merey, &format!(r#""limits":[{all}]"#)));
    }
    let short = |value: f64| match value.abs() {
        size if size != 0.0 && !(1e-2..1e6).contains(&size) => format!("{value:.3e}"),
        _ => format!("{value:.3}"),
    };
    let headings = [
        "what the plant itself allows",
        "where a model was not set or tested, though the unit might go on",
    ];
    let mut told = String::from("Room: 0% is at the limit, 100% is far from it.\n");
    for (of_model, title) in headings.into_iter().enumerate() {
        told += &format!("\n{title}\n");
        let (near, far): (Vec<_>, Vec<_>) = all
            .iter()
            .filter(|one| usize::from(one.used.origin == Origin::ModelAssumption) == of_model)
            .partition(|one| one.used.room() < NEAR);
        for one in near {
            let used = &one.used;
            let [low, high] = used.supported().map(short);
            let bound = match used.end() {
                Some(End::Low) => format!("at least {low}"),
                Some(End::High) => format!("at most {high}"),
                None => "no end".into(),
            };
            told += &format!(
                "  {:>3.0}%  {:16}{}: {}, {bound}\n",
                100.0 * used.room(),
                unit(one),
                used.variable.replace('_', " "),
                short(used.value())
            );
        }
        told += &format!("  {} more with at least half of their room\n", far.len());
    }
    Ok(as_page(setting, merey, &told))
}

const BEST_NOTE: &str = "
Dollars of the day a barrel of crude. The prices are real (EIA, refiners in the United States), the refinery is invented.
The survey has no price for electricity, coke and sulfur, so they bring nothing here. The power that a setting leaves stands beside it.
Freight, catalysts, wages and credits for renewable fuel are not in it. A year's best setting is known when the year is over: this is no plan.
Nothing here looks at the quality of the products. A real refinery draws no more kerosene than may stay liquid in a cold aeroplane, and FORL does not know that limit yet.
";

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
        ..Hour::default()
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
