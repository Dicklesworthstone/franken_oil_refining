//! No table of the twin holds a NaN or an infinity (RC-33.76). Every comparison with a NaN is false, so a check that asks whether a gap is
//! too great would take one for a perfect match. The scripts that compare with these tables are planted with NaNs by
//! `scripts/plant/check_planted.py`. This test looks at the tables themselves, and runs before every push.
//! It also looks for end-to-end scripts that start a Python program in a way in which it cannot find the module beside it (RC-33.83).
use std::path::PathBuf;

/// The words in a table that Python and Rust both read as a number that is none, with their line and column from 1.
fn no_numbers(table: &str) -> Vec<(usize, usize, &str)> {
    let mut found = Vec::new();
    for (row, line) in table.lines().enumerate() {
        for (column, cell) in line.split('\t').enumerate() {
            // A cell may hold a list of numbers.
            let bad = |word: &&str| word.parse::<f64>().is_ok_and(|number| !number.is_finite());
            found.extend(
                cell.split(' ')
                    .filter(bad)
                    .map(|w| (row + 1, column + 1, w)),
            );
        }
    }
    found
}

#[test]
fn no_table_holds_a_nan_or_an_infinity() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/plant");
    let mut tables = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|kind| kind != "tsv") {
            continue;
        }
        let table = std::fs::read_to_string(&path).unwrap();
        let found = no_numbers(&table);
        assert!(found.is_empty(), "{}: {found:?}", path.display());
        tables += 1;
    }
    println!("number tables: {tables}");
    assert!(tables > 0, "the tables stand somewhere else");
}

#[test]
fn a_planted_nan_is_found_wherever_it_stands() {
    let table = "case\tfirst\tsecond\nplain\t1.5\t-\nlist\t0.1 0.2 nan\t3e-4\nlast\tNaN\t-inf\n";
    let found = vec![(3, 2, "nan"), (4, 2, "NaN"), (4, 3, "-inf")];
    assert_eq!(no_numbers(table), found);
    // Names that only begin like one are names.
    assert!(no_numbers("nantes\tinflow\tinfinite reflux\t1e300\n").is_empty());
}

/// The programs of `scripts/plant` that a script starts with `-I`, each with its line from 1. Python then does not look beside the program.
fn started_alone(script: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    for (row, line) in script.lines().enumerate() {
        if line.contains("\"-I\"") || line.contains(" -I ") {
            let named = line.split("scripts/plant/").skip(1);
            let programs = named.filter_map(|rest| rest.split_once(".py"));
            found.extend(programs.map(|(name, _)| (row + 1, name)));
        }
    }
    found
}

fn first_word(name: &str) -> &str {
    name.split([' ', '.']).next().unwrap_or(name)
}

/// The modules that a program takes in.
fn taken_in(program: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for line in program.lines().map(str::trim_start) {
        if let Some(rest) = line.strip_prefix("from ") {
            found.push(first_word(rest));
        } else if let Some(rest) = line.strip_prefix("import ") {
            found.extend(rest.split(',').map(|name| first_word(name.trim_start())));
        }
    }
    found
}

#[test]
fn no_script_starts_a_program_without_the_module_beside_it() {
    let scripts = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
    let beside = |name: &str| scripts.join("plant").join(format!("{name}.py"));
    let mut starts = 0;
    for entry in std::fs::read_dir(scripts.join("e2e")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|kind| kind != "sh") {
            continue;
        }
        let script = std::fs::read_to_string(&path).unwrap();
        for (row, name) in started_alone(&script) {
            let program = std::fs::read_to_string(beside(name)).unwrap();
            let needs = taken_in(&program);
            let missing: Vec<_> = needs.iter().filter(|name| beside(name).exists()).collect();
            let place = format!("{}:{row}", path.display());
            assert!(missing.is_empty(), "{place}: {name} needs {missing:?}");
            starts += 1;
        }
    }
    println!("number programs started alone: {starts}");
    assert!(starts > 0, "no script starts a program this way any more");
}

#[test]
fn a_program_started_alone_is_found_with_what_it_takes_in() {
    let script = "run([python, \"-I\", \"scripts/plant/first.py\", day])
run([python, \"-B\", \"scripts/plant/second.py\"])
python3 -I scripts/plant/third.py --check
";
    assert_eq!(started_alone(script), vec![(1, "first"), (3, "third")]);
    let program = "import json, gaps as g\nfrom pathlib import Path\n    from water import steam\nimport os.path\n";
    let found = vec!["json", "gaps", "pathlib", "water", "os"];
    assert_eq!(taken_in(program), found);
}
