//! What `forl` answers, by itself and as a program (RC-58).

use forl_cli::{Answer, answer};
use forl_types::{JsonValue, refusal_catalogue};
use std::process::Command;

fn ask(words: &str) -> Answer {
    let words: Vec<String> = words.split_whitespace().map(str::to_owned).collect();
    answer(&words)
}

fn json(text: &str) -> JsonValue {
    JsonValue::parse(text.trim_end()).unwrap_or_else(|error| panic!("{error}: {text}"))
}

fn member<'a>(value: &'a JsonValue, name: &str) -> &'a JsonValue {
    let JsonValue::Object(members) = value else {
        panic!("no object: {value:?}");
    };
    let found = members.iter().find(|(known, _)| known == name);
    &found.unwrap_or_else(|| panic!("no {name} in {value:?}")).1
}

#[test]
fn every_registered_refusal_answers_by_code_and_by_key() {
    let all = ask("refusals");
    let rows: Vec<_> = refusal_catalogue().expect("it loads").rows().collect();
    assert_eq!(all.out.lines().count(), rows.len() + 1);
    for row in rows {
        let by_code = ask(&format!("refusal {}", row.code));
        assert_eq!(by_code.exit, 0, "{}", by_code.err);
        assert!(by_code.out.contains(row.key));
        assert_eq!(by_code, ask(&format!("refusal {}", row.key)));
        assert_eq!(by_code, ask(&format!("refusal FORL-REF-{}", row.code)));
        let told = json(&ask(&format!("refusal {} --json", row.code)).out);
        assert_eq!(member(&told, "key"), &JsonValue::String(row.key.into()));
        let exit = JsonValue::Number(row.exit.to_string());
        assert_eq!(member(&told, "exit"), &exit);
    }
}

#[test]
fn wrong_words_exit_2_and_name_a_call_that_works() {
    let mut asked = vec!["refine", "refusal", "refusal 1", "refusal 903 106"];
    if cfg!(feature = "refinery") {
        asked.extend([
            "refinery",
            "refinery month",
            "refinery hour --diesel",
            "refinery hour --diesel much",
            "refinery hour --diesel -5",
            "refinery hour --diesel 900 --diesel 910",
            "refinery hour --run 1",
            "refinery hour --merey 1001",
            "refinery air --merey 1001",
            "refinery limits --merey 1001",
            "refinery crude --merey 0",
            "refinery crude --from 1982",
            "refinery crude --from 2015 --to 2010",
            "refinery best --diesel 920",
            "refinery best --merey 1001",
            "refinery best --to 2023",
            "refinery trip --after 1801",
            "refinery trip --size 99",
            "refinery trip --cells 3",
            "refinery sulfur --after 20",
            "refinery sulfur --merey 1001",
            "refinery units --run 36",
            "refinery day --cells 3",
            "refinery year --cells 0",
        ]);
    }
    for words in asked {
        let told = ask(words);
        assert_eq!((told.exit, told.out.as_str()), (2, ""), "{words}");
        let lines = &mut told.err.lines();
        let instead = lines.find_map(|line| line.strip_prefix("try: forl"));
        let instead = instead.unwrap_or_else(|| panic!("{words}: {}", told.err));
        // The refinery's own calls take minutes, and the tests below make them.
        if !instead.contains("refinery") {
            assert_eq!(ask(instead).exit, 0, "{instead}");
        }
    }
}

#[test]
fn the_program_prints_and_exits_as_the_library_says() {
    for words in ["", "refusal 903", "refusal 1"] {
        let told = Command::new(env!("CARGO_BIN_EXE_forl"))
            .args(words.split_whitespace())
            .output()
            .expect("it starts");
        let expected = ask(words);
        assert_eq!(told.stdout, expected.out.as_bytes());
        assert_eq!(told.stderr, expected.err.as_bytes());
        assert_eq!(told.status.code(), Some(expected.exit.into()));
    }
}

#[cfg(not(feature = "refinery"))]
#[test]
fn a_build_without_the_refinery_says_how_to_get_it() {
    let told = ask("refinery hour");
    assert_eq!((told.exit, told.out.as_str()), (4, ""));
    assert!(told.err.contains("--features refinery"));
}

#[cfg(feature = "refinery")]
mod refinery {
    use super::*;
    use std::collections::BTreeMap;

    /// The rows of an hour in JSON, by name.
    fn rows(told: &Answer) -> BTreeMap<String, f64> {
        assert_eq!((told.exit, told.err.as_str()), (0, ""));
        let told = json(&told.out);
        let JsonValue::Array(rows) = member(&told, "rows") else {
            panic!("no rows");
        };
        let of = |row| match (member(row, "name"), member(row, "value")) {
            (JsonValue::String(name), JsonValue::Number(value)) => {
                (name.clone(), value.parse().expect("a number"))
            }
            other => panic!("{other:?}"),
        };
        rows.iter().map(of).collect()
    }

    /// Less diesel drawn from the crude tower leaves more for the units behind it. The books close all the same.
    #[test]
    fn an_hour_with_less_diesel_makes_less_of_it_and_closes_its_books() {
        let [usual, less] =
            ["", "--diesel 920"].map(|set| rows(&ask(&format!("refinery hour --json {set}"))));
        for hour in [&usual, &less] {
            assert_eq!((hour["atoms_lost"], hour["heat_lost"]), (0.0, 0.0));
        }
        let residue = "vacuum_residue";
        println!("told residue {} and {} t/h", usual[residue], less[residue]);
        assert!(less[residue] > usual[residue]);
        let names = |hour: &BTreeMap<String, f64>| hour.keys().cloned().collect::<Vec<_>>();
        println!("told rows {:?}", names(&usual));
        let diesel = |hour: &BTreeMap<String, f64>| hour["product.diesel"];
        println!("told diesel {} and {} t/h", diesel(&usual), diesel(&less));
        assert!(diesel(&less) < diesel(&usual));
    }

    /// The hour on paper has the same rows as the one in JSON.
    #[test]
    fn the_page_shows_every_row() {
        let page = ask("refinery hour");
        assert_eq!(page.exit, 0, "{}", page.err);
        println!("told\n{}", page.out);
        let shown = page.out.lines().filter(|line| line.starts_with("  "));
        assert_eq!(shown.count(), rows(&ask("refinery hour --json")).len());
    }

    /// All chimneys together are the sum of each.
    #[test]
    fn the_chimneys_add_up() {
        let told = ask("refinery air --json");
        assert_eq!((told.exit, told.err.as_str()), (0, ""));
        let told = json(&told.out);
        let number = |one: &JsonValue, name: &str| match member(one, name) {
            JsonValue::Number(value) => value.parse::<f64>().expect("a number"),
            other => panic!("{other:?}"),
        };
        let JsonValue::Array(each) = member(&told, "chimneys") else {
            panic!("no chimneys");
        };
        for gas in ["co2_t_h", "co_kg_h", "so2_kg_h"] {
            let sum: f64 = each.iter().map(|one| number(one, gas)).sum();
            let all = number(member(&told, "all"), gas);
            println!("told {gas}: {all} from {} chimneys", each.len());
            assert!((sum - all).abs() <= 1e-9 * all, "{gas}: {sum} and {all}");
        }
        let page = ask("refinery air");
        println!("told\n{}", page.out);
        assert_eq!(page.exit, 0);
        for one in each {
            let JsonValue::String(gas) = member(one, "gas") else {
                panic!("no name");
            };
            assert!(page.out.contains(gas.as_str()), "{gas}");
        }
    }

    /// The page shows the near ones of the limits that `--json` shows, and a limit says the same in both.
    #[test]
    fn the_limits_stand_in_order_and_the_page_shows_the_near_ones() {
        let told = ask("refinery limits --json");
        assert_eq!((told.exit, told.err.as_str()), (0, ""));
        let told = json(&told.out);
        let JsonValue::Array(each) = member(&told, "limits") else {
            panic!("no limits");
        };
        let room = |one: &JsonValue| match member(one, "room") {
            JsonValue::Number(value) => value.parse::<f64>().expect("a number"),
            other => panic!("{other:?}"),
        };
        let rooms: Vec<_> = each.iter().map(room).collect();
        assert!(rooms.is_sorted(), "{rooms:?}");
        assert!(rooms[0] >= 0.0, "a limit is broken, and the hour stands");
        let page = ask("refinery limits");
        assert_eq!(page.exit, 0, "{}", page.err);
        println!("told\n{}", page.out);
        let shown = page.out.lines().filter(|line| line.contains("%  "));
        assert_eq!(
            shown.count(),
            rooms.iter().filter(|room| **room < 0.5).count()
        );
    }

    /// Five runs, from nobody to all four groups, and the page tells the same pressures and names every user of steam.
    #[test]
    fn a_trip_tells_who_has_to_give_up_steam() {
        let told = ask("refinery trip --json");
        assert_eq!((told.exit, told.err.as_str()), (0, ""));
        let told = json(&told.out);
        let page = ask("refinery trip");
        println!("told\n{}", page.out);
        assert_eq!(page.exit, 0);
        let list = |name: &str| match member(&told, name) {
            JsonValue::Array(all) => all.clone(),
            other => panic!("{other:?}"),
        };
        for user in list("users") {
            let JsonValue::String(name) = member(&user, "name") else {
                panic!("no name");
            };
            assert!(page.out.contains(name.as_str()), "{name}");
        }
        let runs = list("runs");
        assert_eq!(runs.len(), 5);
        for run in &runs {
            let JsonValue::Number(lowest) = member(run, "lowest_bar") else {
                panic!("no pressure");
            };
            let lowest = format!("{:>9.1}", lowest.parse::<f64>().expect("a number"));
            assert!(page.out.contains(&lowest), "{lowest}");
        }
        let enough = |run: &JsonValue| member(run, "enough") == &JsonValue::Bool(true);
        assert!(!enough(&runs[0]), "the boilers were not needed");
        assert!(enough(&runs[4]), "nothing saves the rest");
    }

    /// The page tells what the answer for programs says, and both hours have the same rows.
    #[test]
    fn a_stopped_sulfur_train_holds_back_the_crude() {
        // Each settles the refinery several times over, so they run beside each other.
        let (told, page) = std::thread::scope(|both| {
            let told = both.spawn(|| ask("refinery sulfur --json"));
            let page = ask("refinery sulfur");
            (told.join().expect("the command ends"), page)
        });
        assert_eq!((told.exit, told.err.as_str()), (0, ""));
        let told = json(&told.out);
        println!("told\n{}", page.out);
        assert_eq!(page.exit, 0);
        let number = |of: &JsonValue, name: &str| match member(of, name) {
            JsonValue::Number(one) => one.parse::<f64>().expect("a number"),
            other => panic!("{name}: {other:?}"),
        };
        let [crude, least, minutes] =
            ["crude", "least_crude", "flare_rule_minutes"].map(|name| number(&told, name));
        assert!(least < crude && crude < 1.0, "{least} {crude}");
        for shown in [
            format!("{:.1}% of the usual", 100.0 * crude),
            format!("Below {:.1}%", 100.0 * least),
            format!("after {minutes:.0} minutes"),
        ] {
            assert!(page.out.contains(&shown), "{shown}");
        }
        // The flare's steam leaves too little heat, and natural gas mends that to the limit itself.
        let flare = member(&told, "flare");
        let zone = |name: &str| {
            let JsonValue::Array(limits) = member(flare, name) else {
                panic!("no limits");
            };
            let name = JsonValue::String("nhv-cz".into());
            let zone = limits.iter().find(|one| member(one, "name") == &name);
            let zone = zone.expect("a release has this limit");
            let holds = member(zone, "holds") == &JsonValue::Bool(true);
            (number(zone, "value"), number(zone, "least"), holds)
        };
        let (alone, least, holds) = zone("without_natural_gas");
        assert!(alone < least && !holds, "{alone} {least}");
        let (mended, _, holds) = zone("with_it");
        assert!(holds && mended - least < 1e-3, "{mended} {least}");
        for shown in [
            format!("which leaves {alone:.0}."),
            format!(
                "asks for {least:.0}, so {:.0} kg/h",
                number(flare, "natural_gas_kg_h")
            ),
        ] {
            assert!(page.out.contains(&shown), "{shown}");
        }
        let JsonValue::Array(rows) = member(&told, "rows") else {
            panic!("no rows");
        };
        let products = rows.iter().filter(|row| {
            matches!(member(row, "name"), JsonValue::String(name) if name.starts_with("product."))
        });
        let mut lost = 0;
        for row in products {
            lost += i32::from(number(row, "after") < number(row, "before"));
        }
        assert!(lost > 10, "{lost} products came down with the crude");
    }

    /// The discount is what is left of the price of Leona's class, and the page tells the same years.
    #[test]
    fn a_barrel_of_merey_has_a_price_in_every_year() {
        let told = ask("refinery crude --from 2010 --to 2012 --json");
        assert_eq!((told.exit, told.err.as_str()), (0, ""));
        let told = json(&told.out);
        let JsonValue::Array(years) = member(&told, "years") else {
            panic!("no years");
        };
        let page = ask("refinery crude --from 2010 --to 2012").out;
        println!("told\n{page}");
        assert_eq!(years.len(), 3);
        for year in years {
            let number = |name: &str| match member(year, name) {
                JsonValue::Number(value) => value.parse::<f64>().expect("a number"),
                other => panic!("{other:?}"),
            };
            let left = number("crude_20_to_25_api") - number("merey_may_cost");
            assert!((left - number("discount")).abs() < 1e-9);
            assert!(number("products_of_leona") > number("crude_20_to_25_api"));
            let starts = number("year").to_string();
            let row = page.lines().find(|line| line.starts_with(&starts));
            let last = row.and_then(|row| row.split_whitespace().last());
            let heavier = format!("{:.2}", number("crude_20_api_or_less"));
            assert_eq!(last, Some(heavier.as_str()));
        }
    }

    /// With 200 thousandths of Merey the plant's laws refuse some settings. They are named with their codes, and the best of the others is told.
    #[test]
    fn the_best_setting_is_told_and_a_refused_one_is_named() {
        let words = "refinery best --merey 200 --from 2019 --to 2020";
        let told = ask(&format!("{words} --json"));
        assert_eq!((told.exit, told.err.as_str()), (0, ""));
        let told = json(&told.out);
        let page = ask(words).out;
        println!("told\n{page}");
        let list = |of: &JsonValue, name: &str| match member(of, name) {
            JsonValue::Array(all) => all.clone(),
            other => panic!("{other:?}"),
        };
        let pairs = |of: &JsonValue, name: &str| -> Vec<(String, f64)> {
            let JsonValue::Object(pairs) = member(of, name) else {
                panic!("no {name}");
            };
            let number = |value: &JsonValue| match value {
                JsonValue::Number(value) => value.parse().expect("a number"),
                other => panic!("{other:?}"),
            };
            let pairs = pairs
                .iter()
                .map(|(key, value)| (key.clone(), number(value)));
            pairs.collect()
        };
        let (mut stay, mut refused) = (Vec::new(), 0);
        for setting in list(&told, "settings") {
            let JsonValue::String(name) = member(&setting, "setting") else {
                panic!("no name");
            };
            let JsonValue::Object(members) = &setting else {
                panic!("no object");
            };
            let line = page
                .lines()
                .find(|line| line.starts_with(&format!("{name}  ")));
            let line = line.expect("a line for each setting");
            match members.iter().find(|(known, _)| known == "refused") {
                None => stay.push(name.clone()),
                Some((_, why)) => {
                    let JsonValue::Number(code) = member(why, "code") else {
                        panic!("{name} is refused without a code: {why:?}");
                    };
                    assert!(
                        line.contains(&format!("refused: FORL-REF-{code} ")),
                        "{line}"
                    );
                    refused += 1;
                }
            }
        }
        println!("told {refused} refused, {stay:?} stay");
        assert!(refused > 0 && stay.len() > 1 && stay[0] == "A");
        let mut years = list(&told, "years");
        assert_eq!(years.len(), 2);
        years.push(member(&told, "all").clone());
        for year in &years {
            let (more, won) = (pairs(year, "more"), pairs(year, "months_won"));
            assert_eq!(
                more.iter().map(|(name, _)| name).collect::<Vec<_>>(),
                stay.iter().collect::<Vec<_>>()
            );
            let JsonValue::String(best) = member(year, "best") else {
                panic!("no best");
            };
            let most = more.iter().map(|(_, more)| *more).fold(0.0, f64::max);
            let of_best = more
                .iter()
                .find(|(name, _)| name == best)
                .expect("it takes part");
            assert_eq!(of_best.1, most);
            let months: f64 = won.iter().map(|(_, won)| won).sum();
            assert_eq!(
                member(year, "months"),
                &JsonValue::Number(months.to_string())
            );
        }
        // Pure Merey is refused before any setting is tried.
        let told = ask("refinery best --merey 1000");
        println!("told {}", told.err);
        assert_eq!(told.out, "");
        assert!(told.err.starts_with("FORL-REF-902 "));
        let why = "\nrefinery/TOWER-1 has no answer for this hour: ";
        assert!(told.err.contains(why), "{}", told.err);
    }

    /// The hydrotreater's law ends before this setting.
    #[test]
    fn a_law_of_the_plant_refuses_with_its_code() {
        let told = ask("refinery hour --diesel 800");
        println!("told {}", told.err);
        assert_eq!((told.exit, told.out.as_str()), (3, ""));
        assert!(told.err.starts_with("FORL-REF-106 "));
        let why = "\nrefinery/HYDROTREATER-1 has no answer for this hour: ";
        assert!(told.err.contains(why), "{}", told.err);
        let told = ask("refinery hour --diesel 800 --json");
        assert_eq!((told.exit, told.err.as_str()), (3, ""));
        let refused = json(&told.out);
        let code = member(member(&refused, "refused"), "code");
        assert_eq!(code, &JsonValue::Number("106".into()));
    }

    /// However far a setting is from the plant, it gets an answer or a registered refusal with that refusal's exit code. Pure Merey is refused with 902.
    #[test]
    fn no_number_makes_it_panic() {
        let mut asked = vec![
            "hour --merey 1000".to_owned(),
            "units --run 1".into(),
            "units --run 35".into(),
        ];
        for flow in ["--kerosene", "--diesel", "--gas-oil"] {
            asked.extend([0, 1, u32::MAX].map(|number| format!("hour {flow} {number}")));
        }
        for words in asked {
            let told = ask(&format!("refinery {words}"));
            let said = told.err.lines().next().unwrap_or("an answer");
            println!("told {words}: exit {} {said}", told.exit);
            let refused = said.strip_prefix("FORL-REF-");
            let Some(code) = refused.and_then(|said| said.split(' ').next()) else {
                assert_eq!((told.exit, told.err.as_str()), (0, ""), "{words}");
                continue;
            };
            let row = json(&ask(&format!("refusal {code} --json")).out);
            let exit = JsonValue::Number(told.exit.to_string());
            assert_eq!(member(&row, "exit"), &exit, "{words}");
        }
    }
}
