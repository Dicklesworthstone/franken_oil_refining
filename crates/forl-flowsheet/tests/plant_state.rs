//! RC-33.7: `examples/plant_state.rs`, the file that a 3D scene draws a refinery from.
//!
//! `scripts/plant/check_state.py` reads the whole day without FORL and works out every balance again. This test holds what the
//! file promises its reader: every unit has a level and it is the one in `docs/twin.md`, no row comes or goes between two hours,
//! an hour does not depend on the others, and what nobody computed is empty.

#[allow(dead_code)]
#[path = "../examples/plant_state.rs"]
mod plant_state;

use plant_state::refinery::{FEEDS, LINKS, PRODUCTS};
use plant_state::{COLUMNS, STEP_S, UNITS, diesel_share, state};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

const TWIN: &str = include_str!("../../../docs/twin.md");

/// The row of `docs/twin.md` that speaks for a unit. The joining units have none there: they are invented.
const ROWS: [(&str, &str); 12] = [
    ("REFORMER", "Catalytic reformer"),
    ("REFSEP", "Drum and recontactor behind the reformer"),
    ("RECONTACT1", "Drum and recontactor behind the reformer"),
    ("RECONTACT2", "Drum and recontactor behind the reformer"),
    ("STABILIZER", "Column for light hydrocarbons"),
    ("SPLITTER", "Column for light hydrocarbons"),
    ("SMR", "Steam reformer, tubes"),
    ("SHIFT", "Shift beds"),
    ("FURNACE", "Stack of a hydrogen plant"),
    ("HYDROTREATER", "Hydrotreater, bed"),
    ("ABSORBER", "Amine absorber and its regenerator, MDEA"),
    ("REGENERATOR", "Amine absorber and its regenerator, MDEA"),
];

/// The first and the last hour of the day.
fn two_hours() -> &'static str {
    static HOURS: OnceLock<String> = OnceLock::new();
    HOURS.get_or_init(|| state(&[0, 23]).unwrap())
}

fn rows(text: &str) -> Vec<[&str; 7]> {
    let below = text.split_once(COLUMNS).unwrap().1.trim();
    below
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>().try_into().unwrap())
        .collect()
}

/// The units of the refinery that these levels leave out, or that `docs/twin.md` puts at another level.
fn without_a_level(levels: &[(&str, u8, &str)]) -> Vec<String> {
    let linked = LINKS.iter().flat_map(|link| [link.0, link.2]);
    let outside = PRODUCTS
        .iter()
        .map(|product| product.1)
        .chain(FEEDS.iter().map(|feed| feed.1));
    let all: BTreeSet<_> = linked.chain(outside).collect();
    let twin = |unit: &str| {
        let Some(row) = ROWS.iter().find(|row| row.0 == unit) else {
            return Some(0);
        };
        let row = TWIN.split_once(&format!("| {} | ", row.1))?.1;
        row.split_once(" |")?.0.parse().ok()
    };
    let known = |unit: &str| levels.iter().find(|row| row.0 == unit).map(|row| row.1);
    let wrong = all
        .into_iter()
        .filter(|unit| known(unit).is_none() || known(unit) != twin(unit));
    wrong.map(str::to_string).collect()
}

#[test]
fn every_unit_has_the_level_that_the_twin_document_gives_it() {
    assert_eq!(without_a_level(&UNITS), [""; 0]);
    // The same check finds a unit that has none, and one that claims too much.
    let forgotten: Vec<_> = UNITS.into_iter().filter(|row| row.0 != "PSA").collect();
    assert_eq!(without_a_level(&forgotten), ["PSA"]);
    let proud = UNITS.map(|(unit, level, source)| (unit, level.max(1), source));
    assert_eq!(without_a_level(&proud).len(), 12);

    let mut levels = BTreeMap::new();
    for [_, object, quantity, _, _, level, _] in rows(two_hours()) {
        if quantity == "heat" && !object.contains('/') {
            levels.insert(object, level.parse::<u8>().unwrap());
        }
    }
    let table: BTreeMap<_, _> = UNITS.into_iter().map(|row| (row.0, row.1)).collect();
    assert_eq!(levels, table);
}

/// What the reformer's four heaters burn, and what its outlet spares the first (RC-33.66).
#[test]
fn every_fire_has_the_level_that_the_twin_document_gives_it() {
    let row = TWIN.split_once("| Heaters, heat for each barrel | ");
    let level = row.unwrap().1.split_once(" |").unwrap().0;
    let rows = rows(two_hours());
    let first = &rows[..rows.len() / 2];
    let of = |source: &'static str| first.iter().filter(move |row| row[6].starts_with(source));
    let computed = of("model:forl_flowsheet::heaters");
    assert!(computed.clone().all(|row| row[5] == level));
    // As in `crude_state.rs`, where the two towers have a heater each besides.
    assert_eq!(computed.count(), 4 * 8 + 6 + 2);
    assert_eq!(of("invented:2 in 100 of what the fuel holds").count(), 4);
}

#[test]
fn every_hour_has_the_same_rows_and_does_not_depend_on_the_others() {
    let rows = rows(two_hours());
    let (first, last) = rows.split_at(rows.len() / 2);
    let time = (23 * STEP_S).to_string();
    assert!(first.iter().all(|row| row[0] == "0") && last.iter().all(|row| row[0] == time));
    let names = |hour: &[[&'static str; 7]]| -> Vec<_> {
        let kept = |row: &[&'static str; 7]| (row[1], row[2], row[4], row[5], row[6]);
        hour.iter().map(kept).collect()
    };
    assert_eq!(names(first), names(last));
    let known: BTreeSet<_> = first.iter().map(|row| (row[1], row[2])).collect();
    assert_eq!(known.len(), first.len(), "a quantity twice");

    // The last hour by itself, and solved a second time: the same bytes.
    let alone = state(&[23]).unwrap();
    let body = |text: &'static str| text.split_once(COLUMNS).unwrap().1;
    let after = body(two_hours()).find(&format!("\n{time}\t")).unwrap();
    assert!(alone.ends_with(&body(two_hours())[after..]));

    // It is another hour. The oil that did not come shows, to the gram an hour.
    let flow = |hour: &[[&str; 7]]| -> f64 {
        let row = hour
            .iter()
            .find(|row| (row[1], row[2]) == ("feed.diesel", "mass_flow"));
        row.unwrap()[3].parse().unwrap()
    };
    let gap = flow(last) / flow(first) - diesel_share(23) / diesel_share(0);
    assert!(gap.abs() < 1e-10, "{gap:e}");
}

/// What a reader may not take for a number: nobody has computed it.
#[test]
fn what_nobody_computed_is_empty() {
    let mut pressures = BTreeSet::new();
    let mut empty = BTreeSet::new();
    for [_, object, quantity, value, _, level, source] in rows(two_hours()) {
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
            "figure" => level == "printed",
            "none" => level.is_empty(),
            _ => false,
        };
        assert!(fits, "{object} {quantity}: {level} {source}");
    }
    // Two mixtures whose phases nobody has worked out, and two streams in which nothing flows.
    let expected = ["HEADER.2", "HEADER.3", "NAPHTHA.0", "REFOIL.0"]
        .map(|stream| ["gas_share", "temperature"].map(|of| (stream, of)));
    assert_eq!(empty, BTreeSet::from_iter(expected.into_iter().flatten()));
    // Known: one feed, and all that leaves the twelve units with a published model, and two products behind their coolers. The joints have no pressures.
    let joints = |stream: &&str| {
        stream
            .split_once('.')
            .is_some_and(|(unit, _)| !ROWS.iter().any(|row| row.0 == unit))
    };
    assert!(pressures.iter().all(joints), "{pressures:?}");
    assert_eq!(
        pressures.len(),
        LINKS.len() + PRODUCTS.len() + FEEDS.len() - 23
    );
}
