//! A column for light hydrocarbons, held against the dehexanizer of the refinery in Porvoo. Its forecast was posted before it was read, and it fails
//! (RC-33.42).
//!
//! The rule stood on the bead before any digit of the paper was read (Jakobsson and others, 2002). The answers were opened at 22:43:22 UTC on
//! 2026-12-23, 36 seconds after the forecast was posted. It misses five temperatures by 5.70 K where 2.0 were allowed and puts 7.89 kg of 100 kg of
//! distillate with the wrong substance where 3.0 were allowed. Two simple rules came nearer, and no other efficiency of the trays helps.
//!
//! The rule had the feed enter with the heat that it has at its printed temperature on its tray, where 40% of it is vapor. Read as measured before a
//! valve, the same column misses by 0.96 K and 1.44 kg with nothing fitted. That was found after the answers were known and is no forecast.
//! `light_column_second.rs` tests it on another column.
//!
//! The paper's compositions are reconciled: its authors changed the analyses so that the balances close.
//!
//! The posted forecast was calculated by `scripts/plant/light_column_reference.py`. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_light_column.sh`.

#[path = "light_column/mod.rs"]
mod light_column;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::light_column::{ColumnError, Condenser, Efficiency, Load, PART, Trays, run};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::hydrocarbons::Hydrocarbons;
use light_column::{Plant, WAYS, ZERO_C, feed, printed, way};
use std::sync::LazyLock;

/// The largest misses that the rule allows: temperatures in K, distillate in kg of 100 kg.
const ALLOWED: [f64; 2] = [2.0, 3.0];

static PORVOO: LazyLock<Plant> = LazyLock::new(|| {
    let case = "dehexanizer/porvoo";
    let read = printed(case);
    let (names, mass) = feed(case);
    let oils = Hydrocarbons::new(&names).unwrap();
    let flow = 1.0 / 3600.0;
    let count = read["trays"] as usize;
    let thermometers = [
        ("overhead_temperature", 0),
        ("tray_34_temperature", count - 34),
        ("tray_31_temperature", count - 31),
        ("tray_4_temperature", count - 4),
        ("bottoms_temperature", count),
    ];
    Plant {
        case,
        posted: include_str!("../../../tests/fixtures/plant/light_column_forecast.tsv"),
        top: "distillate",
        by_mass: true,
        flow,
        trays: Trays {
            count,
            feed: read["feed_tray"] as usize,
            top_pa: 1e3 * read["top_pressure"],
            bottom_pa: 1e3 * read["bottom_pressure"],
            condenser_pa: None,
        },
        feed_mol: mass.iter().zip(oils.kg_mol()).map(|(w, m)| w / m).collect(),
        feed_kg_s: read["feed"] * flow,
        feed_k: read["feed_temperature"] + ZERO_C,
        distillate_kg_s: read["distillate"] * flow,
        reflux_kg_s: read["reflux"] * flow,
        condenser: Condenser::At(read["reflux_temperature"] + ZERO_C),
        thermometers: thermometers.map(|(q, row)| (q, row, read[q])).to_vec(),
        printed: read,
        names,
        oils,
    }
});

#[test]
fn forl_gives_the_posted_forecast() {
    let column = PORVOO.run(None, Efficiency::OConnell);
    let ways = PORVOO.ways(&column);
    let mut apart: f64 = 0.0;
    let mut posted = 0;
    for (way, found) in ways.iter().enumerate() {
        let quantities = PORVOO.quantities(found);
        posted += quantities.len();
        apart = apart.max(PORVOO.same(way, &quantities));
    }
    assert_eq!(posted, 3 * (PORVOO.posted.lines().count() - 1));
    println!("verdict most_apart {apart:.1e}");
    assert!((column.part - 0.680_878).abs() < 1e-6);
    let keys = [column.keys.light, column.keys.heavy].map(|i| PORVOO.names[i]);
    assert_eq!(keys, ["benzene", "cyclohexane"]);
}

/// The rule of the bead. Neither count holds, and both rivals come nearer in both.
#[test]
fn the_forecast_fails() {
    let column = PORVOO.run(None, Efficiency::OConnell);
    let scores = PORVOO.ways(&column).map(|way| PORVOO.score(&way));
    for (way, [kelvin, distillate, bottoms]) in WAYS.iter().zip(scores) {
        println!("verdict {way}_temperatures_k {kelvin:.4}");
        println!("verdict {way}_distillate_kg_in_100 {distillate:.4}");
        println!("verdict {way}_bottoms_kg_in_100 {bottoms:.4}");
    }
    let [own, sharp, fenske] = scores;
    let held = [own[0] <= ALLOWED[0], own[1] <= ALLOWED[1]];
    println!(
        "verdict counts_held {}",
        held.iter().filter(|h| **h).count()
    );
    assert_eq!(held, [false; 2]);
    assert!((own[0] - 5.703).abs() < 1e-3 && (own[1] - 7.887).abs() < 1e-3);
    for rival in [sharp, fenske] {
        assert!(rival[0] < own[0] && rival[1] < own[1], "{rival:?}");
    }
    // One fitted efficiency brings neither inside: level 1 by the rule.
    for part in [0.5, 0.65, 0.8, 1.0] {
        let other = PORVOO.run(None, Efficiency::Given(part));
        let [kelvin, distillate, _] = PORVOO.score(&way(&other));
        println!("verdict efficiency_{part}_temperatures_k {kelvin:.4}");
        assert!(
            kelvin > 2.0 * ALLOWED[0] && distillate > 2.0 * ALLOWED[1],
            "{part}"
        );
    }
}

/// Found when the answers were known: the same column, with the feed's temperature taken before a valve.
#[test]
fn a_feed_measured_before_its_valve() {
    let mut first = None;
    for (feed_pa, kelvin, distillate) in [(4e5, 0.956, 1.436), (1e6, 0.957, 1.445)] {
        let column = PORVOO.run(Some(feed_pa), Efficiency::OConnell);
        let score = PORVOO.score(&way(&column));
        println!(
            "verdict valve_{}_kpa_temperatures_k {:.4}",
            feed_pa / 1e3,
            score[0]
        );
        println!(
            "verdict valve_{}_kpa_distillate_kg_in_100 {:.4}",
            feed_pa / 1e3,
            score[1]
        );
        assert!(
            (score[0] - kelvin).abs() < 1e-3 && (score[1] - distillate).abs() < 1e-3,
            "{score:?}"
        );
        // A tenth of the feed boils in the valve, not the 40% of the forecast.
        assert!(
            (0.11..0.12).contains(&column.feed.vapor),
            "{}",
            column.feed.vapor
        );
        assert!(column.feed.kelvin < PORVOO.feed_k - 12.0);
        // Above the pressure where it boils, the pressure before the valve matters little.
        let heat = *first.get_or_insert(column.reboiler_w);
        assert!((column.reboiler_w / heat - 1.0).abs() < 2e-3);
    }
    // The reboiler then gives twice the heat.
    let posted = PORVOO.run(None, Efficiency::OConnell).reboiler_w;
    println!("verdict reboiler_mw {:.3}", posted / 1e6);
    println!("verdict valve_reboiler_mw {:.3}", first.unwrap() / 1e6);
    assert!((1.9..2.0).contains(&(first.unwrap() / posted)));
}

#[test]
fn nothing_is_lost() {
    for feed_pa in [None, Some(4e5)] {
        PORVOO.nothing_is_lost(&PORVOO.run(feed_pa, Efficiency::OConnell));
    }
    // The paper's own three streams agree within 10 kg/h.
    let read = |name: &str| PORVOO.printed[name];
    let lost: f64 = PORVOO
        .names
        .iter()
        .map(|n| {
            let stream = |s: &str| read(s) * read(&format!("{s}_{n}")) / 100.0;
            (stream("feed") - stream("distillate") - stream("bottoms")).abs()
        })
        .sum();
    assert!(lost / 2.0 < 25.0, "{lost} kg/h");
}

/// A small column for what holds in every column.
fn small<'a>(oils: &'a Hydrocarbons, reflux_kg_s: f64) -> (Trays, Load<'a>) {
    let trays = Trays {
        count: 12,
        feed: 6,
        top_pa: 5e5,
        bottom_pa: 5.2e5,
        condenser_pa: None,
    };
    let load = Load {
        feed_kg_s: 10.0,
        feed_shares: &[0.3, 0.3, 0.2, 0.2],
        feed_k: 330.0,
        feed_pa: None,
        distillate_kg_s: 5.0,
        reflux_kg_s,
        condenser: Condenser::At(310.0),
    };
    assert_eq!(oils.kg_mol().len(), load.feed_shares.len());
    (trays, load)
}

fn butanes() -> Hydrocarbons {
    Hydrocarbons::new(&["isobutane", "n-butane", "isopentane", "n-pentane"]).unwrap()
}

#[test]
fn more_trays_more_reflux_and_better_trays_part_better() {
    let oils = butanes();
    let lost = |trays: &Trays, load: &Load<'_>, part: f64| {
        let column = run(&oils, trays, load, Efficiency::Given(part)).unwrap();
        // Butanes that leave with the bottoms, mol/s.
        column.bottoms_mol_s[0] + column.bottoms_mol_s[1]
    };
    let (trays, load) = small(&oils, 8.0);
    let base = lost(&trays, &load, 0.7);
    assert!(lost(&trays, &load, 0.9) < base);
    assert!(lost(&trays, &small(&oils, 12.0).1, 0.7) < base);
    let taller = Trays {
        count: 20,
        feed: 10,
        ..trays
    };
    assert!(lost(&taller, &load, 0.7) < base);
    // A colder reflux condenses vapor on the highest tray, so it works like more reflux.
    let colder = Load {
        condenser: Condenser::At(290.0),
        ..load
    };
    assert!(lost(&trays, &colder, 0.7) < base);
}

/// The more vapor a condenser leaves, the warmer it is. One that leaves none is a condenser of which the temperature is known.
#[test]
fn a_condenser_may_leave_vapor() {
    let oils = butanes();
    let (trays, load) = small(&oils, 8.0);
    let given = Efficiency::Given(0.8);
    let kg_s = |moles: &[f64]| -> f64 { moles.iter().zip(oils.kg_mol()).map(|(n, m)| n * m).sum() };
    let run = |condenser| run(&oils, &trays, &Load { condenser, ..load }, given);
    let mut kelvin = Vec::new();
    for left in [0.0, 0.1, 1.0, 5.0] {
        let column = run(Condenser::Leaves(left)).unwrap();
        let up = column.vapor_mol_s[0] * column.overhead.vapor;
        let vapor: Vec<f64> = column
            .overhead
            .vapor_shares
            .iter()
            .map(|y| up * y)
            .collect();
        assert!(
            (kg_s(&vapor) - left).abs() < 1e-8,
            "{left}: {}",
            kg_s(&vapor)
        );
        assert!((kg_s(&column.distillate_mol_s) - load.distillate_kg_s).abs() < 1e-8);
        kelvin.push(column.overhead.kelvin);
    }
    assert!(kelvin.is_sorted_by(|a, b| a < b), "{kelvin:?}");
    let boils = run(Condenser::Leaves(0.0)).unwrap();
    let below = run(Condenser::At(kelvin[0] - 1e-5)).unwrap();
    for (one, other) in boils.kelvin.iter().zip(&below.kelvin) {
        assert!((one - other).abs() < 1e-4, "{one} and {other}");
    }
    assert!((boils.reboiler_w / below.reboiler_w - 1.0).abs() < 1e-6);
    assert_eq!(
        run(Condenser::At(kelvin[1])).unwrap_err(),
        ColumnError::NothingLeft
    );
}

/// Where all the distillate leaves as vapor, all that condenses is reflux. In doubles the share of these refluxes comes out a hair above one, and such a
/// column was refused as if nothing flowed (found with RC-33.84).
#[test]
fn rounding_refuses_no_column() {
    let oils = butanes();
    for reflux in [6.2, 6.7] {
        let (trays, load) = small(&oils, reflux);
        let all = load.distillate_kg_s;
        assert!(reflux / (reflux + all - all) > 1.0, "{reflux} rounds well");
        let load = Load {
            condenser: Condenser::Leaves(all),
            ..load
        };
        let column = run(&oils, &trays, &load, Efficiency::Given(0.8)).unwrap();
        let up: f64 = column.vapor_mol_s[0];
        let leaves: f64 = column.distillate_mol_s.iter().sum();
        assert!((column.reflux_mol_s + leaves - up).abs() < 1e-8 * up);
    }
}

#[test]
fn what_a_column_cannot_do_is_refused() {
    let oils = butanes();
    let (trays, load) = small(&oils, 8.0);
    let given = Efficiency::Given(0.7);
    let refused = |trays: &Trays, load: &Load<'_>, part| run(&oils, trays, load, part).unwrap_err();
    for (trays, load) in [
        (Trays { feed: 0, ..trays }, load),
        (Trays { feed: 13, ..trays }, load),
        (
            Trays {
                count: 1,
                feed: 1,
                ..trays
            },
            load,
        ),
        (
            Trays {
                bottom_pa: 4.9e5,
                ..trays
            },
            load,
        ),
        (
            trays,
            Load {
                feed_shares: &[0.5, 0.5],
                ..load
            },
        ),
        (
            trays,
            Load {
                feed_shares: &[0.5, 0.5, 0.0, 0.0],
                ..load
            },
        ),
        (
            trays,
            Load {
                feed_kg_s: f64::NAN,
                ..load
            },
        ),
        (
            trays,
            Load {
                reflux_kg_s: 0.0,
                ..load
            },
        ),
        (
            trays,
            Load {
                condenser: Condenser::Leaves(5.1),
                ..load
            },
        ),
        (
            trays,
            Load {
                condenser: Condenser::Leaves(f64::NAN),
                ..load
            },
        ),
    ] {
        let error = refused(&trays, &load, given);
        assert_eq!(error, ColumnError::InvalidOperation);
        assert_eq!(error.refusal_code(), Some(110));
    }
    let all = Load {
        distillate_kg_s: 10.0,
        ..load
    };
    let error = refused(&trays, &all, given);
    assert_eq!(
        (error.refusal_code(), error),
        (Some(106), ColumnError::NothingLeft)
    );
    for part in [PART[0] - 0.01, PART[1] + 0.01] {
        let error = refused(&trays, &load, Efficiency::Given(part));
        assert!(
            matches!(error, ColumnError::Gas(GasError::OutsideDomain { .. })),
            "{error}"
        );
        assert_eq!(error.refusal_code(), Some(106));
    }
    // Pressures and temperatures outside the range where the equation was held against measurements.
    for load in [
        Load {
            feed_k: 700.0,
            ..load
        },
        Load {
            feed_pa: Some(6.1e6),
            ..load
        },
        Load {
            condenser: Condenser::At(200.0),
            ..load
        },
    ] {
        assert_eq!(refused(&trays, &load, given).refusal_code(), Some(106));
    }
    // No measured vapor pressure holds a tray at 27 bar.
    let high = Trays {
        bottom_pa: 2.7e6,
        ..trays
    };
    assert_eq!(refused(&high, &load, given).refusal_code(), Some(106));
    // A trickle of reflux cannot keep liquid on the trays.
    let dry = Load {
        reflux_kg_s: 0.01,
        ..load
    };
    let error = refused(&trays, &dry, given);
    assert!(matches!(error, ColumnError::DryStage(_)), "{error}");
    assert_eq!(error.refusal_code(), Some(106));
}

/// Since RC-33.67 another solver runs this column. It finds what the first one found.
#[test]
fn the_first_solver_found_the_same() {
    let gaps =
        light_column::since_the_first_solver(PORVOO.case, &PORVOO.run(None, Efficiency::OConnell));
    assert!(gaps[0] < light_column::SINCE[0] && gaps[1] < light_column::SINCE[1]);
}
