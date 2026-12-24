//! RC-33.62: `examples/crude_state.rs`, the file that a 3D scene draws the refinery from crude from.
//!
//! `scripts/plant/check_state.py` reads the whole day without FORL and works out every balance again, tray by tray in both towers. This test holds what the
//! file promises its reader: every unit has the level of `docs/twin.md`, no row comes or goes between two hours, an hour does not depend on the others,
//! the reactors keep their size, and what nobody computed is empty.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::{COLUMNS, FRONT, STEP_S, UNKNOWN, diesel_share, rows::UNITS, site, state};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

const TWIN: &str = include_str!("../../../docs/twin.md");
const RUNS: &str = include_str!("../../../tests/fixtures/plant/cracker_runs.tsv");
const LAST: usize = 23;

/// The row of `docs/twin.md` that speaks for a unit before the loops. `tests/plant_state.rs` has the rows of the others.
const ROWS: [(&str, &str); 6] = [
    ("TOWER", "Crude tower in the network"),
    ("OVERHEAD", "Drum and recontactor behind the reformer"),
    ("DEHEXANIZER", "Column for light hydrocarbons"),
    ("VACUUM", "Vacuum tower in the network"),
    ("COKER", "Delayed coker in the network"),
    ("CRACKER", "Catalytic cracker in the network"),
];

/// The first and the last hour of the day, and the last hour by itself.
fn solved() -> &'static [String; 2] {
    static HOURS: OnceLock<[String; 2]> = OnceLock::new();
    HOURS.get_or_init(|| {
        std::thread::scope(|scope| {
            let both = scope.spawn(|| state(&[0, LAST]).unwrap());
            let alone = state(&[LAST]).unwrap();
            [both.join().unwrap(), alone]
        })
    })
}

type Row = [&'static str; 7];

fn rows() -> (Vec<Row>, Vec<Row>) {
    let below = solved()[0].split_once(COLUMNS).unwrap().1.trim();
    let cells = |line: &'static str| line.split('\t').collect::<Vec<_>>().try_into().unwrap();
    let mut first: Vec<Row> = below.lines().map(cells).collect();
    let last = first.split_off(first.len() / 2);
    (first, last)
}

fn number(hour: &[Row], object: &str, quantity: &str) -> f64 {
    let row = hour
        .iter()
        .find(|row| (row[1], row[2]) == (object, quantity));
    let row = row.unwrap_or_else(|| panic!("no {object} {quantity}"));
    row[3].parse().unwrap()
}

#[test]
fn every_unit_has_the_level_that_the_twin_document_gives_it() {
    let twin = |row: &str| -> u8 {
        let after = TWIN.split_once(&format!("| {row} | ")).unwrap().1;
        after.split_once(" |").unwrap().0.parse().unwrap()
    };
    for (unit, level, _) in FRONT {
        let row = ROWS.iter().find(|row| row.0 == unit);
        assert_eq!(level, row.map_or(0, |row| twin(row.1)), "{unit}");
    }
    let linked = site::LINKS
        .iter()
        .map(|link| link.0)
        .chain(site::PRODUCTS.map(|p| p.1));
    let known: BTreeSet<_> = FRONT.map(|row| row.0).into();
    assert_eq!(linked.collect::<BTreeSet<_>>(), known);

    let mut levels = BTreeMap::new();
    for [_, object, quantity, _, _, level, _] in rows().0 {
        if quantity == "heat" && !object.contains('/') {
            levels.insert(object, level.parse::<u8>().unwrap());
        }
    }
    let table = FRONT.into_iter().chain(UNITS);
    assert_eq!(levels, table.map(|row| (row.0, row.1)).collect());
}

#[test]
fn every_hour_has_the_same_rows_and_does_not_depend_on_the_others() {
    let (first, last) = rows();
    let time = (LAST * STEP_S).to_string();
    assert!(first.iter().all(|row| row[0] == "0") && last.iter().all(|row| row[0] == time));
    let names = |hour: &[Row]| -> Vec<_> {
        let kept = |row: &Row| (row[1], row[2], row[4], row[5], row[6]);
        hour.iter().map(kept).collect()
    };
    assert_eq!(names(&first), names(&last));
    let known: BTreeSet<_> = first.iter().map(|row| (row[1], row[2])).collect();
    assert_eq!(known.len(), first.len(), "a quantity twice");

    // What nobody knows is said of places that the file has.
    for (place, _) in UNKNOWN {
        let there = |name: &str| {
            name.strip_prefix(place)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '@']))
        };
        assert!(known.iter().any(|(name, _)| there(name)), "{place}");
    }

    // The last hour by itself, and solved a second time: the same bytes.
    let [both, alone] = solved();
    let after = both.find(&format!("\n{time}\tfeed.")).unwrap();
    assert!(alone.ends_with(&both[after..]));

    // Less diesel, and more of what comes after it.
    let flow = |hour: &[Row], stream: &str| number(hour, stream, "mass_flow");
    let gap = flow(&last, "TOWER.4") / flow(&first, "TOWER.4") - diesel_share(LAST);
    assert!(gap.abs() < 1e-9, "{gap:e}");
    let more = |stream: &&str| flow(&last, stream) > flow(&first, stream);
    assert!(["VACUUM.2", "VACUUM.4"].iter().all(more));
    // The heavy gas oil's draw is set.
    let gap = flow(&last, "VACUUM.3") / flow(&first, "VACUUM.3") - 1.0;
    assert!(gap.abs() < 1e-9, "{gap:e}");
    assert_eq!(flow(&last, "feed.crude"), flow(&first, "feed.crude"));
}

/// The cracker is as hot as the plant was on the day that the header names.
#[test]
fn the_cracker_follows_the_dated_runs_of_the_plant() {
    let mut lines = RUNS.lines().map(|line| line.split('\t'));
    let heads: Vec<_> = lines.next().unwrap().collect();
    let table: Vec<Vec<_>> = lines.map(Iterator::collect).collect();
    let (first, last) = rows();
    for (run, hour) in [(0, &first), (LAST, &last)] {
        let of = |column: &str| table[run][heads.iter().position(|h| *h == column).unwrap()];
        let date: Vec<_> = of("date").split('.').rev().collect();
        let line = format!("# run\t{}\tCRACKER\t{}\n", run * STEP_S, date.join("-"));
        assert!(solved()[0].contains(&line), "{line}");
        for (place, column) in [
            ("CRACKER/regenerator", "bed_c"),
            ("CRACKER/riser@1", "outlet_c"),
            ("CRACKER.3", "dilute_c"),
        ] {
            let printed = of(column).parse::<f64>().unwrap() + 273.15;
            assert!((number(hour, place, "temperature") - printed).abs() < 1e-9);
        }
    }
    let circulated = |hour: &[Row]| number(hour, "CRACKER/riser", "catalyst_flow");
    assert_ne!(circulated(&first), circulated(&last));
}

/// A reactor does not grow with what comes to it.
#[test]
fn the_reactors_keep_their_size() {
    let (first, last) = rows();
    let sizes = |hour: &[Row]| -> Vec<_> {
        let fixed = |row: &&Row| {
            !row[1].starts_with("TOWER")
                && ["catalyst_mass", "catalyst", "tubes", "length", "depth"].contains(&row[2])
        };
        let kept = hour.iter().filter(fixed);
        kept.map(|row| (row[1], row[2], row[3])).collect()
    };
    assert!(sizes(&first).len() > 20, "{}", sizes(&first).len());
    assert_eq!(sizes(&first), sizes(&last));
}

/// What a reader may not take for a number: nobody has computed it.
#[test]
fn what_nobody_computed_is_empty() {
    let mut pressures = BTreeSet::new();
    let mut empty = BTreeSet::new();
    for [_, object, quantity, value, _, level, source] in rows().0 {
        assert_eq!(value.is_empty(), source == "none", "{object} {quantity}");
        match value.parse::<f64>() {
            Ok(number) => assert!(number.is_finite()),
            Err(_) if quantity == "pressure" => _ = pressures.insert(object),
            Err(_) => _ = empty.insert((object, quantity)),
        }
        let kind = source.split(':').next().unwrap();
        let fits = match kind {
            "model" => matches!(level, "1" | "2" | "3" | "4"),
            "invented" => level == "0",
            "figure" | "table" => level == "printed",
            "none" => level.is_empty(),
            _ => false,
        };
        assert!(fits, "{object} {quantity}: {level} {source}");
    }
    println!("no pressure {pressures:?}");
    // Nothing flows in the first five, and the last two boil in part where cold streams meet.
    let expected = [
        "HEADER.2",
        "HEADER.3",
        "OVERHEAD.1",
        "VACUUM.0",
        "VACUUM.1",
        "NAPHTHA.0",
        "REFOIL.0",
    ];
    let both = |stream| [(stream, "gas_share"), (stream, "temperature")];
    assert_eq!(empty, expected.into_iter().flat_map(both).collect());
    let (first, _) = rows();
    let flows = expected.map(|stream| number(&first, stream, "mass_flow"));
    assert!(flows[..5].iter().all(|flow| *flow == 0.0), "{flows:?}");
    assert!(flows[5..].iter().all(|flow| *flow > 0.0), "{flows:?}");
    // The towers, the coker and the cracker print no pressure for what leaves them.
    let has = |stream: &str| pressures.contains(stream);
    assert!(
        ["TOWER.4", "VACUUM.4", "COKER.0", "CRACKER.0"]
            .into_iter()
            .all(has)
    );
    assert!(
        !["OVERHEAD.0", "DEHEXANIZER.0", "TOWER/diesel"]
            .into_iter()
            .any(has)
    );
}
