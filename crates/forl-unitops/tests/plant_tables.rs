//! No table of the twin holds a NaN or an infinity (RC-33.76). Every comparison with a NaN is false, so a check that asks whether a gap is
//! too great would take one for a perfect match. The scripts that compare with these tables are planted with NaNs by
//! `scripts/plant/check_planted.py`. This test looks at the tables themselves, and runs before every push.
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
