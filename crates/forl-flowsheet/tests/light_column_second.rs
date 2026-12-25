//! The same column for light hydrocarbons, held against a debutanizer in its test run of 27 August 2001. The posted forecast fails on one of four counts
//! by 0.29 K (RC-33.43).
//!
//! The paper is by de Villiers, Wilkinson and Summers (2005) and does not name the plant. This time the rule said beforehand that the feed keeps its heat
//! from before the valve. The answers were opened at 22:51:38 UTC on 2026-12-23, 21 seconds after the forecast was posted. The feed after its valve and
//! both products hold, and both rivals are beaten twice. The three temperatures of the column miss by 2.29 K where 2.0 were allowed.
//!
//! The rule compares the lower thermometer with the lowest tray, which is tray 2. A footnote of the paper puts it on tray 3. Its digits were covered when
//! the rule was written, and I read past them when I scored. On tray 3 the same forecast misses by 0.93 K. That correction came after the answers, so the
//! forecast stays failed.
//!
//! The posted forecast was calculated by `scripts/plant/light_column_reference.py`. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_light_column_second.sh`.

#[path = "light_column/mod.rs"]
mod light_column;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::light_column::{Condenser, Efficiency, Settled, Trays};
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, Split};
use light_column::{Plant, WAYS, ZERO_C, feed, printed, way};
use std::sync::LazyLock;

const ATMOSPHERE: f64 = 101_325.0;
/// The largest misses that the rule allows: temperatures of the column and of the feed after its valve in K, products in mol of 100 mol.
const ALLOWED: [f64; 4] = [2.0, 2.0, 1.0, 1.0];

static DEBUTANIZER: LazyLock<Plant> = LazyLock::new(|| {
    let case = "debutanizer/test-run-2001";
    let read = printed(case);
    let (names, feed_mol) = feed(case);
    let tray = |name: &str| read[name] as usize;
    let count = tray("highest_tray") - tray("lowest_contacting_tray") + 1;
    let flow = 1.0 / 86.4;
    let barg = |name: &str| read[name] * 1e5 + ATMOSPHERE;
    Plant {
        case,
        posted: include_str!("../../../tests/fixtures/plant/light_column_second_forecast.tsv"),
        top: "top_product",
        by_mass: false,
        flow,
        oils: Hydrocarbons::new(&names).unwrap(),
        trays: Trays {
            count,
            feed: tray("tray_below_feed") - tray("lowest_contacting_tray") + 1,
            top_pa: barg("overhead_pressure"),
            bottom_pa: barg("bottoms_pressure"),
            condenser_pa: None,
        },
        feed_mol,
        // The rule takes the sum of the products, as the authors do. The meter shows 7% more.
        feed_kg_s: read["feed_sum_of_products"] * flow,
        feed_k: read["feed_temperature"] + ZERO_C,
        distillate_kg_s: read["top_product"] * flow,
        reflux_kg_s: read["reflux"] * flow,
        condenser: Condenser::At(read["reflux_temperature"] + ZERO_C),
        thermometers: vec![
            ("overhead_temperature", 0, read["overhead_temperature"]),
            (
                "lowest_tray_temperature",
                count - 1,
                read["tray_3_temperature"],
            ),
            (
                "reboiler_return_temperature",
                count,
                read["reboiler_return_temperature"],
            ),
        ],
        printed: read,
        names,
    }
});

fn before_pa() -> f64 {
    DEBUTANIZER.printed["feed_pressure"] * 1e5 + ATMOSPHERE
}

fn posted() -> Settled {
    DEBUTANIZER.run(Some(before_pa()), Efficiency::OConnell)
}

/// The feed at the pressure that the paper gives it behind the valve.
fn after_valve() -> Split {
    let (oils, shares) = (&DEBUTANIZER.oils, &DEBUTANIZER.feed_mol);
    let pascal = DEBUTANIZER.printed["feed_pressure_after_valve"] * 1e5 + ATMOSPHERE;
    let before = oils.split(DEBUTANIZER.feed_k, before_pa(), shares).unwrap();
    oils.through_valve(&before, shares, pascal).unwrap()
}

/// RMS of the three temperatures with the lower thermometer on tray 3, where the paper has it.
fn on_tray_3(kelvin: &[f64]) -> f64 {
    let mut thermometers = DEBUTANIZER.thermometers.clone();
    thermometers[1].1 -= 1;
    let misses = thermometers.iter();
    let misses = misses.map(|(_, row, there)| kelvin[*row] - ZERO_C - there);
    (misses.map(|m| m * m).sum::<f64>() / 3.0).sqrt()
}

#[test]
fn forl_gives_the_posted_forecast() {
    let column = posted();
    let ways = DEBUTANIZER.ways(&column);
    let mut apart: f64 = 0.0;
    let mut numbers = 0;
    for (way, found) in ways.iter().enumerate() {
        let mut quantities = DEBUTANIZER.quantities(found);
        if way == 0 {
            let valve = after_valve().kelvin - ZERO_C;
            quantities.push(("feed_after_valve_temperature".to_owned(), valve));
        }
        numbers += quantities.len();
        apart = apart.max(DEBUTANIZER.same(way, &quantities));
    }
    // The rivals say nothing of the valve.
    assert_eq!(numbers, 3 * (DEBUTANIZER.posted.lines().count() - 1) - 2);
    println!("verdict most_apart {apart:.1e}");
    assert!((column.part - 0.698_313).abs() < 1e-6);
    let keys = [column.keys.light, column.keys.heavy].map(|i| DEBUTANIZER.names[i]);
    assert_eq!(keys, ["n-butane", "isopentane"]);
}

/// The rule of the bead: three of four counts hold, and both rivals are beaten twice.
#[test]
fn the_forecast_fails_by_a_third_of_a_kelvin() {
    let column = posted();
    let ways = DEBUTANIZER.ways(&column);
    let scores = ways.clone().map(|way| DEBUTANIZER.score(&way));
    for (way, [kelvin, top, bottoms]) in WAYS.iter().zip(scores) {
        println!("verdict {way}_temperatures_k {kelvin:.4}");
        println!("verdict {way}_top_product_mol_in_100 {top:.4}");
        println!("verdict {way}_bottoms_mol_in_100 {bottoms:.4}");
    }
    let [own, sharp, fenske] = scores;
    let valve = after_valve().kelvin - ZERO_C - DEBUTANIZER.printed["feed_after_valve_temperature"];
    println!("verdict feed_after_valve_miss_k {valve:.4}");
    let misses = [own[0], valve.abs(), own[1], own[2]];
    let held: Vec<bool> = misses.iter().zip(ALLOWED).map(|(m, a)| *m <= a).collect();
    println!(
        "verdict counts_held {}",
        held.iter().filter(|h| **h).count()
    );
    assert_eq!(held, [false, true, true, true]);
    assert!((own[0] - 2.289).abs() < 1e-3, "{own:?}");
    for rival in [sharp, fenske] {
        assert!(own[0] < rival[0] && own[1] + own[2] < rival[1] + rival[2]);
    }
    // One fitted efficiency brings all four inside: level 2 by the rule.
    let fitted = DEBUTANIZER.run(Some(before_pa()), Efficiency::Given(0.64));
    let [kelvin, top, bottoms] = DEBUTANIZER.score(&way(&fitted));
    println!("verdict efficiency_0.64_temperatures_k {kelvin:.4}");
    println!("verdict efficiency_0.64_bottoms_mol_in_100 {bottoms:.4}");
    assert!(kelvin <= ALLOWED[0] && top <= ALLOWED[2] && bottoms <= ALLOWED[3]);
}

/// Found when the answers were known: the thermometer stands one tray higher than the rule has it.
#[test]
fn the_thermometer_of_tray_3() {
    let column = posted();
    let tray = DEBUTANIZER.printed["lower_thermometer_tray"]
        - DEBUTANIZER.printed["lowest_contacting_tray"];
    assert!((tray - 1.0).abs() < f64::EPSILON);
    let row = DEBUTANIZER.trays.count - 2;
    println!(
        "verdict tray_3_temperature_c {:.4}",
        column.kelvin[row] - ZERO_C
    );
    let ways = DEBUTANIZER.ways(&column).map(|way| on_tray_3(&way.kelvin));
    for (way, kelvin) in WAYS.iter().zip(ways) {
        println!("verdict tray_3_{way}_temperatures_k {kelvin:.4}");
    }
    assert!((ways[0] - 0.928).abs() < 1e-3);
    assert!(ways[0] < ALLOWED[0] && ways[1] > 2.0 * ALLOWED[0] && ways[2] > 2.0 * ALLOWED[0]);
    // The authors' own simulation, whose efficiency they fitted to this run, misses by as much.
    let simulated = printed("debutanizer/authors-simulation");
    let names = [
        "overhead_temperature",
        "tray_3_temperature",
        "reboiler_return_temperature",
    ];
    let theirs = names.map(|q| simulated[q] - DEBUTANIZER.printed[q]);
    let theirs = (theirs.iter().map(|m| m * m).sum::<f64>() / 3.0).sqrt();
    println!("verdict tray_3_authors_temperatures_k {theirs:.4}");
    assert!((ways[0] / theirs - 1.0).abs() < 0.05);
}

/// The liquid that falls from the lowest tray becomes the bottoms and the vapor from the reboiler. With the printed bottoms it cannot be as cold as the
/// thermometer says. That shows, without the footnote, that the thermometer does not stand there.
#[test]
fn the_lowest_tray_cannot_be_that_cold() {
    let oils = &DEBUTANIZER.oils;
    let bottoms: Vec<f64> = DEBUTANIZER
        .names
        .iter()
        .map(|n| DEBUTANIZER.printed[format!("bottoms_{n}").as_str()])
        .collect();
    let pascal = DEBUTANIZER.trays.bottom_pa;
    let (_, vapor) = oils.boils(pascal, &bottoms).unwrap();
    let all: f64 = bottoms.iter().sum();
    let measured = DEBUTANIZER.printed["tray_3_temperature"];
    let column = posted();
    let last = column.pascal.len() - 1;
    let own = column.vapor_mol_s[last] / column.bottoms_mol_s.iter().sum::<f64>();
    let mut before = f64::INFINITY;
    // Vapor from the reboiler for each mole of bottoms. The most is no bottoms at all.
    for ratio in [own, 2.0 * own, 1e6] {
        let falls: Vec<f64> = bottoms
            .iter()
            .zip(&vapor)
            .map(|(b, v)| b / all + ratio * v)
            .collect();
        let boils = oils.boils(pascal, &falls).unwrap().0 - ZERO_C;
        println!("verdict lowest_tray_with_{ratio:.1}_vapor_c {boils:.4}");
        assert!(boils < before && boils > measured + 1.5, "{boils}");
        before = boils;
    }
}

#[test]
fn nothing_is_lost() {
    DEBUTANIZER.nothing_is_lost(&posted());
    // The two printed products make the feed of the authors' balance.
    let read = |name: &str| DEBUTANIZER.printed.get(name).copied().unwrap_or(0.0);
    let stream = |product: &str| -> Vec<f64> {
        let shares = DEBUTANIZER
            .names
            .iter()
            .map(|n| read(&format!("{product}_{n}")));
        let mass: Vec<f64> = shares
            .zip(DEBUTANIZER.oils.kg_mol())
            .map(|(x, m)| x * m)
            .collect();
        let whole: f64 = mass.iter().sum();
        mass.iter().map(|m| m / whole).collect()
    };
    let [feed, top, low] = ["feed", "top_product", "bottoms"].map(stream);
    let lost: f64 = (0..feed.len())
        .map(|i| {
            (read("feed_sum_of_products") * feed[i]
                - read("top_product") * top[i]
                - read("bottoms") * low[i])
                .abs()
        })
        .sum();
    assert!(lost / 2.0 < 0.5, "{lost} t/d");
}

/// Since RC-33.67 another solver runs this column. It finds what the first one found.
#[test]
fn the_first_solver_found_the_same() {
    let gaps = light_column::since_the_first_solver(DEBUTANIZER.case, &posted());
    assert!(gaps[0] < light_column::SINCE[0] && gaps[1] < light_column::SINCE[1]);
}
