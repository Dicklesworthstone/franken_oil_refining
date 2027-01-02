//! RC-33.62: `examples/crude_state.rs`, the file that a 3D scene draws the refinery from crude from.
//!
//! `scripts/plant/check_state.py` reads the whole day without FORL and works out every balance again, tray by tray in both towers. This test holds what the
//! file promises its reader: every unit has the level of `docs/twin.md`, no row comes or goes between two hours, an hour does not depend on the others,
//! the reactors keep their size, and what nobody computed is empty.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::{
    COLUMNS, FRONT, STEP_S, UNKNOWN, burning, diesel_share, rows::UNITS, site, state, treating,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

const TWIN: &str = include_str!("../../../docs/twin.md");
const RUNS: &str = include_str!("../../../tests/fixtures/plant/cracker_runs.tsv");
const LAST: usize = 23;

/// The row of `docs/twin.md` that speaks for a unit before the loops. `tests/plant_state.rs` has the rows of the others.
const ROWS: [(&str, &str); 7] = [
    ("TOWER", "Crude tower in the network"),
    ("OVERHEAD", "Drum and recontactor behind the reformer"),
    ("DEHEXANIZER", "Column for light hydrocarbons"),
    ("VACUUM", "Vacuum tower in the network"),
    ("COKER", "Delayed coker in the network"),
    ("CRACKER", "Catalytic cracker in the network"),
    ("GASPLANT", "Gas plant"),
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

/// The level of a row in `docs/twin.md`.
fn twin(row: &str) -> u8 {
    let after = TWIN.split_once(&format!("| {row} | ")).unwrap().1;
    after.split_once(" |").unwrap().0.parse().unwrap()
}

/// The crude on its way to its heater (RC-33.63). `check_state.py` works out the heat of every exchanger again and looks whether temperatures cross.
#[test]
fn the_train_keeps_its_order_all_day() {
    let (first, last) = rows();
    let level = twin("Preheat train").to_string();
    let computed = first
        .iter()
        .filter(|row| row[6] == "model:forl_flowsheet::train");
    assert!(computed.clone().all(|row| row[5] == level));
    // The heat of each exchanger, both temperatures behind it, the crude's with its water and behind the desalter, and what is left for a pumparound's
    // cooler. Then the brine and its exchanger: three temperatures and a heat.
    let pumped = |row: &&(_, _, site::preheat::Leaves)| {
        matches!(row.2, site::preheat::Leaves::Pumparound(_))
    };
    let coolers = site::preheat::ORDER.iter().filter(pumped).count();
    assert_eq!(
        computed.count(),
        3 * site::preheat::ORDER.len() + 2 + coolers + 4
    );

    let header = solved()[0].split_once(COLUMNS).unwrap().0;
    let inside = header
        .lines()
        .filter_map(|line| line.strip_prefix("# inside\t"));
    let inside: Vec<Vec<_>> = inside.map(|line| line.split('\t').collect()).collect();
    // The streams that come to a place, or leave it: the crude, then the hot one.
    let at = |place: &str, end: usize| -> [&str; 2] {
        let mut found: Vec<_> = inside
            .iter()
            .filter(|row| row[end] == place)
            .map(|row| row[0])
            .collect();
        found.sort_by_key(|name| !name.starts_with("PREHEAT/"));
        found.try_into().unwrap()
    };
    let number_of = site::preheat::ORDER.len();
    for hour in [&first, &last] {
        let kelvin = |name: &str| number(hour, name, "temperature");
        let mut before = 0.0;
        for i in 1..=number_of {
            let place = format!("PREHEAT/exchanger.{i}");
            let ([crude, hot], [warmer, cooled]) = (at(&place, 2), at(&place, 1));
            assert!(kelvin(hot) >= before, "{place} in another order");
            assert!(
                kelvin(cooled) > kelvin(crude) && kelvin(hot) > kelvin(warmer),
                "{place}"
            );
            assert!(number(hour, &place, "heat_passed") > 0.0, "{place}");
            before = kelvin(hot);
        }
        // The water that comes to the valve is colder than the crude there, and the brine gave it all that it has.
        let warmer = format!("PREHEAT/crude.{}", site::preheat::BEFORE_THE_DESALTER);
        assert!(kelvin(&warmer) > kelvin("PREHEAT/crude.desalted"));
        assert!(kelvin("DESALTER/brine") == kelvin("PREHEAT/crude.desalted"));
        assert!(kelvin("DESALTER/wash.warm") < kelvin("DESALTER/brine"));
        let held = |name: &str| number(hour, &format!("DESALTER/{name}"), "heat_content");
        let passed = number(hour, "DESALTER/exchanger", "heat_passed");
        for gave in [
            held("brine") - held("brine.cooled"),
            held("wash.warm") - held("wash.2"),
        ] {
            assert!((gave - passed).abs() < 1.0, "{gave} {passed}");
        }
        let salt = |name: &str| number(hour, name, "salt");
        let left = salt("PREHEAT/crude") - salt("PREHEAT/crude.desalted");
        assert!((left - salt("DESALTER/brine")).abs() < 1e-9);
        let last = format!("PREHEAT/crude.{number_of}");
        let line = format!("# inside\t{last}\tPREHEAT/exchanger.{number_of}\tTOWER/heater\n");
        assert!(header.contains(&line), "{line}");
    }
}

/// What eleven heaters, the boilers and the sulfur plant burn, and what the outlets of three reactors and a stripper spare the heaters behind them (RC-33.66, RC-33.70,
/// RC-33.72).
/// `check_state.py` adds up every fire again.
#[test]
fn every_fire_has_the_level_that_the_twin_document_gives_it() {
    let level = twin("Heaters, heat for each barrel").to_string();
    let first = rows().0;
    let of = |source: &'static str| first.iter().filter(move |row| row[6].starts_with(source));
    let computed = of("model:forl_flowsheet::heaters");
    assert!(computed.clone().all(|row| row[5] == level));
    // At each fire the fuel's heat, the stack's heat and temperature, the air and five gases. At four exchangers the heat and five temperatures, then
    // what the reformer's leaves for the cooler behind it and for the heater.
    assert_eq!(computed.count(), 13 * 9 + 4 * 6 + 2);
    let walls = of("invented:2 in 100 of what the fuel holds");
    assert!(walls.clone().all(|row| row[2] == "wall_loss"));
    assert_eq!(walls.count(), 13);
}

#[test]
fn every_unit_has_the_level_that_the_twin_document_gives_it() {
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

    // What washes and burns the refinery's own gas (RC-33.70). Two of these units only join and part streams, and one sets the oils' vapor aside.
    let own: Vec<_> = burning::units()
        .into_iter()
        .map(|(unit, of)| (unit, of.0.unwrap()))
        .collect();
    for (unit, level) in &own {
        let known = match *unit {
            "OILVAPOR" | "FUELGAS" | "BURNERS" => 0,
            "GASABSORBER" | "GASREGENERATOR" => twin("Refinery from crude"),
            "SULFUR" => twin("Sulfur plant"),
            _ => twin("Fired heaters, coolers"),
        };
        assert_eq!(*level, known, "{unit}");
    }
    // What treats a copy of the naphtha (RC-33.72).
    let treating = treating::units().map(|(unit, of)| (unit, of.0.unwrap()));
    assert!(
        treating
            .iter()
            .all(|row| row.1 == twin("Naphtha hydrotreater"))
    );

    let mut levels = BTreeMap::new();
    for [_, object, quantity, _, _, level, _] in rows().0 {
        if quantity == "heat" && !object.contains('/') {
            levels.insert(object, level.parse::<u8>().unwrap());
        }
    }
    let table = FRONT.into_iter().chain(UNITS).map(|row| (row.0, row.1));
    assert_eq!(levels, table.chain(own).chain(treating).collect());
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
    // The stabilizer's condenser lets no vapor out, so there is none to have a density.
    let condenser = "GASPLANT/stabilizer.1";
    let vapor = ["compressibility", "vapor_density"].map(|quantity| (condenser, quantity));
    let expected_empty = expected.into_iter().flat_map(both).chain(vapor);
    let is_runs = |cell: &(&str, &str)| cell.1.starts_with("viscosity_");
    let (runs, empty): (BTreeSet<_>, BTreeSet<_>) = empty.into_iter().partition(is_runs);
    assert_eq!(empty, expected_empty.collect());
    // How thick an oil runs is only said where its page measured enough of it.
    let known = [
        ("TOWER.3", "333K"),
        ("TOWER.4", "333K"),
        ("TOWER.5", "333K"),
        ("TOWER.5", "372K"),
        ("TOWER.6", "372K"),
        ("DIESELS.0", "333K"),
        ("GASOILS.0", "372K"),
        ("VACUUM.2", "333K"),
        ("VACUUM.2", "372K"),
        ("VACUUM.3", "372K"),
        ("VACUUM.4", "372K"),
    ];
    let units = [("TOWER", 8), ("DIESELS", 1), ("VACUUM", 6), ("GASOILS", 1)];
    let streams = units.map(|(unit, outlets)| (0..outlets).map(move |i| format!("{unit}.{i}")));
    let mut unsaid = BTreeSet::new();
    for stream in streams.into_iter().flatten() {
        for kelvin in ["333K", "372K"] {
            if !known.contains(&(stream.as_str(), kelvin)) {
                let quantity = |end| (stream.clone(), format!("viscosity_{kelvin}{end}"));
                unsaid.extend(["", ".least", ".most"].map(quantity));
            }
        }
    }
    let runs: BTreeSet<_> = runs
        .into_iter()
        .map(|(o, q)| (o.to_owned(), q.to_owned()))
        .collect();
    assert_eq!(runs, unsaid);
    let (first, _) = rows();
    assert_eq!(number(&first, condenser, "vapor_flow"), 0.0);
    assert!(number(&first, "GASPLANT/stabilizer.2", "vapor_flow") > 0.0);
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
