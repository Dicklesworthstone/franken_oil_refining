//! `forl refinery trip`: the boilers lose their fire, and somebody has to give up steam before the others stop.
//!
//! numbers: none (they stand in `forl_archetype::trip`)

use super::{Answer, Asked, as_json, as_page, mixture, quoted, refused};
use forl_archetype::choice::{Built, Refusal, hour, refusal};
use forl_archetype::site::{self, own_gas};
use forl_archetype::trip::{Main, ORDER, SECONDS, STEAM_PA, Shed, Wait, sheds};

pub(super) const WORDS: [&str; 7] = [
    "--after",
    "--size",
    "--kerosene",
    "--diesel",
    "--gas-oil",
    "--merey",
    "--json",
];

/// How long it takes until somebody acts, s, if nobody says so. And the step of the calculation, s.
/// numbers: invented
const AFTER_S: u32 = 20;
/// numbers: solver
const STEP_S: f64 = 1.0;
/// Pa in a bar.
/// numbers: exact
const BAR: f64 = 1e5;

/// The refinery's steam in the hour that is asked for.
fn main_of(setting: [u32; 3], merey: u32) -> Result<Main, Refusal> {
    let (basis, site) = Built::for_leona()?.takes(merey)?;
    let whole = site::run_in(&basis, hour(setting), &site).map_err(refusal)?;
    let own = own_gas::run(&basis, &whole, &site::parted(&basis, &whole)).map_err(refusal)?;
    Main::of(&own.steam).map_err(|error| (None, format!("{error:?}")))
}

pub(super) fn trip(asked: &Asked<'_>) -> Result<Answer, Answer> {
    let instead = "forl refinery trip --after 20 --size 1000";
    let (setting, merey) = mixture(asked)?;
    let (after_s, size) = (asked.or("--after", AFTER_S), asked.or("--size", 1000));
    if after_s as usize > SECONDS {
        let what = format!("the run ends after {SECONDS} seconds");
        return Err(Answer::misused(&what, instead));
    }
    if !(100..=10_000).contains(&size) {
        let what = "the boilers hold 100 to 10000 thousandths of the borrowed water and steel";
        return Err(Answer::misused(what, instead));
    }
    let found = main_of(setting, merey).and_then(|main| {
        let shed = sheds(&main, f64::from(size) / 1e3, f64::from(after_s), STEP_S);
        Ok((main, shed.map_err(|error| (None, format!("{error:?}")))?))
    });
    let (main, shed) = found.map_err(|refusal| refused(refusal, asked.json))?;
    Ok(if asked.json {
        as_json(setting, merey, &json(&main, &shed, after_s, size))
    } else {
        as_page(setting, merey, &page(&main, &shed, after_s, size))
    })
}

fn json(main: &Main, shed: &[Shed], after_s: u32, size: u32) -> String {
    let users = main.users.iter().map(|user| {
        let (name, kg_s, stops) = (quoted(user.name), user.kg_s, user.stops_pa / BAR);
        let place = user
            .place()
            .map_or("null".into(), |at| (at + 1).to_string());
        format!(r#"{{"name":{name},"kg_s":{kg_s},"stops_bar":{stops},"gives_up":{place}}}"#)
    });
    let users = users.collect::<Vec<_>>().join(",");
    let runs = shed.iter().map(|run| {
        let (groups, stay) = (run.groups, run.stay_kg_s);
        let [lowest, last] = [run.lowest_pa, run.last_pa].map(|pascal| pascal / BAR);
        let stops = run.stops.map_or("null".into(), |(name, second)| {
            format!(r#"{{"name":{},"second":{second}}}"#, quoted(name))
        });
        let (enough, until) = match run.wait {
            Wait::Until(second) => (true, second.to_string()),
            Wait::NotNeeded => (true, "null".into()),
            Wait::TooLittle => (false, "null".into()),
        };
        format!(
            r#"{{"groups":{groups},"stay_kg_s":{stay},"lowest_bar":{lowest},"last_bar":{last},"stops_first":{stops},"enough":{enough},"until_second":{until}}}"#
        )
    });
    let runs = runs.collect::<Vec<_>>().join(",");
    let (boilers, others) = (main.boilers_kg_s, main.others_kg_s);
    format!(
        r#""after_s":{after_s},"size":{size},"boilers_kg_s":{boilers},"others_kg_s":{others},"users":[{users}],"runs":[{runs}]"#
    )
}

fn page(main: &Main, shed: &[Shed], after_s: u32, size: u32) -> String {
    let mut told = format!(
        "In that hour the boilers lose their fire. They made {:.1} of {:.1} kg/s of steam, at {:.1} bar. The cracker, the hydrogen plant and the sulfur plant go on with {:.1}.\n{after_s} seconds later these give up their steam, each line with all lines above it:\n\n",
        main.boilers_kg_s,
        main.all_kg_s(),
        STEAM_PA / BAR,
        main.others_kg_s,
    );
    told += &format!(
        "{:32}{:>9}{:>9}{:>12}  {:32}{}\n{:32}{:>9}{:>9}{:>12}\n",
        "",
        "steam",
        "lowest",
        "after half",
        "the first of the others to stop",
        "enough?",
        "",
        "left kg/s",
        "bar",
        "an hour bar",
    );
    for run in shed {
        let gives_up = match run.groups {
            0 => "nobody",
            groups => ORDER[groups - 1].0,
        };
        let stops = run.stops.map_or("none".into(), |(name, second)| {
            format!("{name} after {second:.0} s")
        });
        let enough = match run.wait {
            Wait::Until(second) => format!("yes, within {second:.0} s"),
            Wait::NotNeeded => "not needed".into(),
            Wait::TooLittle => "no".into(),
        };
        told += &format!(
            "{gives_up:32}{:>9.1}{:>9.1}{:>12.1}  {stops:32}{enough}\n",
            run.stay_kg_s,
            run.lowest_pa / BAR,
            run.last_pa / BAR,
        );
    }
    told += "\nwho takes steam                      kg/s    stops below bar\n";
    let mut users: Vec<_> = main.users.iter().collect();
    users.sort_by(|a, b| b.stops_pa.total_cmp(&a.stops_pa));
    for user in users {
        let stops = match user.stops_pa {
            0.0 => "it only gets less".into(),
            pascal => format!("{:.1}", pascal / BAR),
        };
        told += &format!("  {:30}{:>9.2}    {stops}\n", user.name, user.kg_s);
    }
    told += &format!(
        "\nNobody printed how much water and steel these boilers hold. This is {:.2} times what a power station's boiler holds for as much steam;\nhalf of it leaves half the time (--size 500). The order in which steam is given up is FORL's own.\nWhat gives up its steam stops working. The power that the turbine then lacks, and a flare for the gas that is left over, are not in it.\n",
        f64::from(size) / 1e3
    );
    told
}
