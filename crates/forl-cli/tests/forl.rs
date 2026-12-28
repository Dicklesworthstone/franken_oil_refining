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

    /// The hydrotreater's law ends before this setting.
    #[test]
    fn a_law_of_the_plant_refuses_with_its_code() {
        let told = ask("refinery hour --diesel 800");
        println!("told {}", told.err);
        assert_eq!((told.exit, told.out.as_str()), (3, ""));
        assert!(told.err.starts_with("FORL-REF-106 "));
        let told = ask("refinery hour --diesel 800 --json");
        assert_eq!((told.exit, told.err.as_str()), (3, ""));
        let refused = json(&told.out);
        let code = member(member(&refused, "refused"), "code");
        assert_eq!(code, &JsonValue::Number("106".into()));
    }

    /// However far a setting is from the plant, it gets an answer or a refusal.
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
            assert!(matches!(told.exit, 0 | 3), "{words}: {}", told.exit);
        }
    }
}
