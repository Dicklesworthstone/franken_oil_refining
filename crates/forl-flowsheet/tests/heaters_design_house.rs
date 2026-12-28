//! What FORL's heaters burn for a tonne of feed, beside the numbers of a design house (RC-33.71).
//!
//! The report on ReCAP's four reference refineries (Amec Foster Wheeler, on SINTEF's pages) prints the fuel of each unit from the design house's own
//! database. That is a designer's experience and no measurement, so no level hangs on it. It is a third voice between FORL's heaters and those in Detroit,
//! which are far apart (RC-33.66). The rule was stamped by two outside authorities at 09:46:20 UTC on 2026-12-25, before a digit of the report was
//! uncovered.
//!
//! All heats are net, in Gcal for a tonne of feed, as the report has them. Lines that begin with `number`, `verdict` or `told` go into the log of
//! `scripts/e2e/rc_33_design_house.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::rows::parts;
use crude_state::site::own_gas::{Choices, FIRES, OwnGas, run_with};
use crude_state::site::refinery::{Basis, plant::plant};
use crude_state::site::{self, Whole, gravity, tonnes};
use crude_state::{COLUMNS, state};
use forl_flowsheet::heaters::FUEL;
use forl_flowsheet::network::ProcessStream;
use forl_flowsheet::network::gas::GasData;
use forl_thermo_bridge::records::{STANDARD_K, liquid_water};
use std::collections::BTreeMap;
use std::sync::{LazyLock, OnceLock};

const PURE: &str = include_str!("../../../tests/fixtures/plant/naphtha_hydrocarbons.tsv");
const SECOND: &str = include_str!("../../../tests/fixtures/plant/design_house_reference.tsv");
/// As the rule has it: of a number.
const CLOSE: f64 = 1e-4;
/// The five units of the rule. Taranto has no coker.
const UNITS: [&str; 5] = [
    "crude unit",
    "vacuum unit",
    "reformer",
    "gas oil hydrotreater",
    "coker",
];
/// Their names in `tests/fixtures/plant/figures.tsv`.
const CELLS: [&str; 5] = [
    "crude_unit",
    "vacuum_unit",
    "reformer",
    "gas_oil_hydrotreater",
    "coker",
];
/// As the rule has it: root mean square of FORL's misses, in 100 of the printed number. Chosen without a source.
const NEAR: f64 = 25.0;
/// What each unit is fed in the state of a day, and its heaters there.
const FED: [(&str, &[&str]); 5] = [
    ("feed.crude", &["TOWER/heater"]),
    ("TOWER.6", &["VACUUM/heater"]),
    (
        "DEHEXANIZER.0",
        &[
            "REFORMER/heater.1",
            "REFORMER/heater.2",
            "REFORMER/heater.3",
            "REFORMER/heater.4",
        ],
    ),
    ("DIESELS.0", &["HYDROTREATER/heater"]),
    ("VACUUM.4", &["COKER/heater"]),
];
const GCAL: f64 = 4.1868e9;
const BTU: f64 = 1_055.055_852_62;
const BARREL_M3: f64 = 0.158_987_294_928;
/// Water at 60 °F, kg/m³.
const WATER: f64 = 999.016;

/// All tests look at one run of the usual hour.
fn settled() -> (&'static Basis, &'static Whole<'static>, &'static OwnGas) {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static WHOLE: OnceLock<Whole<'static>> = OnceLock::new();
    static OWN: OnceLock<OwnGas> = OnceLock::new();
    let basis = BASIS.get_or_init(site::basis);
    let whole = WHOLE.get_or_init(|| site::run(basis).expect("the refinery settles"));
    let own = OWN.get_or_init(|| with(basis, whole, &Choices::default()));
    (basis, whole, own)
}

fn with(basis: &Basis, whole: &Whole<'_>, choices: &Choices) -> OwnGas {
    run_with(basis, whole, &site::parted(basis, whole), choices).expect("it burns")
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// What a mole of water gives when it condenses at 25 °C, J.
static CONDENSED: LazyLock<f64> = LazyLock::new(|| {
    let vapor = GasData::gri30().unwrap().record("H2O").unwrap();
    vapor.enthalpy(STANDARD_K).unwrap() - liquid_water().enthalpy(STANDARD_K).unwrap()
});

/// What goes into each unit, t/h.
fn feeds(basis: &Basis, whole: &Whole<'_>) -> [f64; 5] {
    let rest = &whole.rest;
    [
        &whole.inlets("TOWER")[0],
        &whole.inlets("VACUUM")[0],
        // Without the gas that the reformer gets back.
        &rest.inlets("NAPHTHA")[0],
        &rest.inlets("HYDROTREATER")[0],
        &whole.inlets("COKER")[0],
    ]
    .map(|stream| tonnes(basis, stream))
}

/// The heat of the fuel that each unit burns, J/h: net, or gross.
fn burned(own: &OwnGas, net: bool) -> [f64; 5] {
    ["TOWER", "VACUUM", "REFORMER", "HYDROTREATER", "COKER"].map(|unit| {
        let fires = FIRES.iter().zip(&own.fired);
        let fires = fires.filter(|(fire, _)| fire.1.split('/').next() == Some(unit));
        let each = fires.map(|(_, fired)| {
            let condensed = if net {
                fired.flue.water * *CONDENSED
            } else {
                0.0
            };
            fired.gross_j - condensed
        });
        each.sum()
    })
}

/// Gcal for a tonne of feed.
fn each_tonne(heat: [f64; 5], feeds: [f64; 5]) -> [f64; 5] {
    std::array::from_fn(|i| heat[i] / feeds[i] / GCAL)
}

/// A heat for each tonne of crude, over the crude unit and the vacuum unit as FORL's own fires stand to each other.
fn split(whole: f64, ours: [f64; 5], feeds: [f64; 5]) -> [f64; 2] {
    let share = feeds[1] / feeds[0];
    let times = whole / (ours[0] + share * ours[1]);
    [ours[0] * times, ours[1] * times]
}

/// Specific gravity of the reformer's naphtha: each lump as dense as the mean of the pure substances of its family and carbon number.
fn naphtha_gravity(basis: &Basis, stream: &ProcessStream) -> f64 {
    let mut pure: BTreeMap<(char, u32), Vec<f64>> = BTreeMap::new();
    for line in PURE.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        let family = cells[0].chars().next().unwrap();
        let more = match family {
            'p' => -2.016,
            'n' => 0.0,
            _ => 6.048,
        };
        let kg_kmol: f64 = cells[5].parse().unwrap();
        let carbon = ((kg_kmol + more) / 14.027).round() as u32;
        let gravity = cells[4].parse().unwrap();
        pure.entry((family, carbon)).or_default().push(gravity);
    }
    let [mut kg, mut volume] = [0.0; 2];
    for molecule in parts(basis).molecules {
        let formula = molecule.name.strip_prefix('C');
        let Some((carbon, hydrogen)) = formula.and_then(|f| f.split_once('H')) else {
            continue;
        };
        let (Ok(carbon), Ok(hydrogen)) = (carbon.parse::<u32>(), hydrogen.parse::<u32>()) else {
            continue;
        };
        let kmol = site::refinery::kmol(stream, molecule.ix);
        if carbon < 5 || kmol <= 0.0 {
            continue;
        }
        let family = match i64::from(hydrogen) - 2 * i64::from(carbon) {
            2 => 'p',
            0 => 'n',
            _ => 'a',
        };
        let mass = kmol * (f64::from(carbon) * 12.011 + f64::from(hydrogen) * 1.008);
        kg += mass;
        volume += mass / mean(&pure[&(family, carbon)]);
    }
    kg / volume
}

/// Printed heat over printed barrels, J of gross heat a barrel. The interheaters' test of 2015 has three runs.
fn barrel(case: &str) -> f64 {
    let of = |run: &str| {
        let at = |quantity: &str| plant(&format!("stack/{case}"), &format!("{quantity}{run}"));
        at("heat_input") * 1e6 * BTU / (at("charge_rate") / 24.0)
    };
    match case {
        "inter-2015" => mean(&["_1", "_2", "_3"].map(of)),
        _ => of(""),
    }
}

/// The first rival: Detroit's heats, on FORL's densities.
fn detroit(ours: [f64; 5], feeds: [f64; 5]) -> [f64; 5] {
    let (basis, whole, _) = settled();
    let net = 1.0 - FUEL.hydrogen / 2.0 * *CONDENSED;
    let tonne = |joule: f64, gravity: f64| joule * net / (gravity * WATER * BARREL_M3 / 1e3) / GCAL;
    let dense = |stream: &ProcessStream| gravity(basis, &stream.inventory);
    let months = [
        "2017-08", "2018-06", "2019-01", "2019-06", "2019-08", "2019-10",
    ];
    let crude = mean(&months.map(|month| barrel(&format!("crude-{month}"))));
    let crude = tonne(crude, dense(&whole.inlets("TOWER")[0]));
    let [tower, vacuum] = split(crude, ours, feeds);
    let years = |heater: &str| {
        mean(&["2015", "2018", "2020"].map(|year| barrel(&format!("{heater}-{year}"))))
    };
    let naphtha = naphtha_gravity(basis, &whole.rest.inlets("NAPHTHA")[0]);
    [
        tower,
        vacuum,
        tonne(years("charge") + years("inter"), naphtha),
        tonne(
            barrel("gas-oil-2020"),
            dense(&whole.rest.inlets("HYDROTREATER")[0]),
        ),
        tonne(barrel("coker-2020"), dense(&whole.inlets("COKER")[0])),
    ]
}

/// The second rival: Taranto's fuel of 2005. It has no coker.
fn taranto(ours: [f64; 5], feeds: [f64; 5]) -> [f64; 4] {
    let of = |quantity: &str| plant("refinery/taranto-2005", quantity);
    let heat = |fuel: &str| plant("fuel/eu-defaults", fuel) * 1e9;
    let burnt = |unit: &str, feed: &str| {
        let oil = of(&format!("{unit}_fuel_oil")) * heat("residual_fuel_oil_heat");
        let gas = of(&format!("{unit}_fuel_gas")) * heat("refinery_gas_heat");
        (oil + gas) / of(feed) / GCAL
    };
    let [tower, vacuum] = split(burnt("crude_units", "tower_charge"), ours, feeds);
    [
        tower,
        vacuum,
        burnt("reformer", "reformer_feed"),
        burnt("hds_2", "hds_2_feed"),
    ]
}

#[test]
fn what_is_foretold_and_what_two_plants_would_say() {
    let (basis, whole, own) = settled();
    let feeds = feeds(basis, whole);
    let ours = each_tonne(burned(own, true), feeds);
    let there = detroit(ours, feeds);
    let italy = taranto(ours, feeds);
    for (i, unit) in UNITS.iter().enumerate() {
        println!(
            "forecast {unit}: {:.4} Gcal for a tonne of {:.1} t/h; Detroit {:.4}; Taranto {}",
            ours[i],
            feeds[i],
            there[i],
            italy
                .get(i)
                .map_or("has none".to_owned(), |x| format!("{x:.4}"))
        );
    }
    let share = feeds[1] / feeds[0];
    let both = |of: &[f64]| of[0] + share * of[1];
    println!(
        "forecast crude and vacuum units for a tonne of crude: {:.4}; Detroit {:.4}; Taranto {:.4}; residue {share:.4} t",
        both(&ours),
        both(&there),
        both(&italy)
    );

    let gross = each_tonne(burned(own, false), feeds);
    for i in 0..5 {
        println!("told gross {}: {:.4}", UNITS[i], gross[i]);
        // A flame that makes water gives less when the water stays vapor. No gas burns to water alone.
        assert!(gross[i] > ours[i] && ours[i] > 0.8 * gross[i]);
    }
    let close = Choices {
        approach_k: plant("reformer-exchanger/litvinov", "approach"),
        ..Choices::default()
    };
    let bare = Choices {
        recycle: 0.0,
        ..Choices::default()
    };
    for (name, unit, choices) in [
        ("hydrotreater behind an exchanger of 48 K", 3, close),
        ("coker without recycle", 4, bare),
    ] {
        let other = with(basis, whole, &choices);
        // The crude's heater warms steam as well, and how hot that comes hangs on how much the turbine swallows (RC-33.89). The crude takes the same.
        let [now, usual] = [&other, own].map(|own| own.fired[0].given_j - own.steam.superheat_j());
        assert!((now / usual - 1.0).abs() < 1e-9, "{now} {usual}");
        let other = each_tonne(burned(&other, true), feeds);
        println!("told {name}: {:.4}", other[unit]);
        assert!(other[unit] < ours[unit]);
        for i in (0..5).filter(|i| *i != unit) {
            if i > 0 {
                assert!((other[i] / ours[i] - 1.0).abs() < 1e-9, "{}", UNITS[i]);
            }
        }
    }
    println!(
        "told a mole of water gives {:.1} J when it condenses; the net heat of the gas is {:.5} of its gross heat, Detroit's {:.5}",
        *CONDENSED,
        ours[0] / gross[0],
        1.0 - FUEL.hydrogen / 2.0 * *CONDENSED
    );
    let naphtha = naphtha_gravity(basis, &whole.rest.inlets("NAPHTHA")[0]);
    let dense = |stream: &ProcessStream| gravity(basis, &stream.inventory);
    println!(
        "told specific gravities: crude {:.4}, naphtha {naphtha:.4}, diesel {:.4}, residue to the coker {:.4}",
        dense(&whole.inlets("TOWER")[0]),
        dense(&whole.rest.inlets("HYDROTREATER")[0]),
        dense(&whole.inlets("COKER")[0])
    );
}

/// Root mean square of the misses, in 100 of the printed number, over these units.
fn rms(of: &[f64], real: &[f64; 5], units: &[usize]) -> f64 {
    let misses = units.iter().map(|i| (of[*i] / real[*i] - 1.0).powi(2));
    100.0 * (misses.sum::<f64>() / units.len() as f64).sqrt()
}

/// The first three judgments. The report prints 0.000 for its coker, and the rule says that such a unit is left out and not replaced.
#[test]
fn the_design_house_judges_four_units() {
    let (basis, whole, own) = settled();
    let feeds = feeds(basis, whole);
    let ours = each_tonne(burned(own, true), feeds);
    let there = detroit(ours, feeds);
    let italy = taranto(ours, feeds);
    let real = CELLS.map(|cell| plant("heaters/recap", cell));
    let [judged, left]: [Vec<usize>; 2] = [true, false].map(|has| {
        let units = 0..UNITS.len();
        units.filter(|i| (real[*i] > 0.0) == has).collect()
    });
    let left = left.iter().map(|i| UNITS[*i]).collect::<Vec<_>>();
    assert_eq!(left, ["coker"]);
    for i in &judged {
        let miss = |of: f64| 100.0 * (of / real[*i] - 1.0);
        println!(
            "told {}: the design house {:.3}; FORL {:+.1} in 100, Detroit {:+.1}, Taranto {:+.1}",
            UNITS[*i],
            real[*i],
            miss(ours[*i]),
            miss(there[*i]),
            miss(italy[*i])
        );
    }

    let near = rms(&ours, &real, &judged);
    let [far, italian] = [rms(&there, &real, &judged), rms(&italy, &real, &judged)];
    let word = |holds: bool| if holds { "holds" } else { "fails" };
    println!(
        "verdict near {} {near:.1} without {}",
        word(near <= NEAR),
        left.join(", ")
    );
    println!(
        "verdict copies {} {far:.1} {near:.1} {italian:.1}",
        word(near < far && near < italian)
    );
    let share = feeds[1] / feeds[0];
    let both = |of: &[f64; 5]| of[0] + share * of[1];
    let [house, forl, detroit] = [both(&real), both(&ours), both(&there)];
    let apart = |of: f64| (of / house).ln().abs();
    let alone = if apart(forl) < apart(detroit) {
        "Detroit"
    } else {
        "FORL"
    };
    println!("verdict alone {alone} {house:.4} {forl:.4} {detroit:.4}");
    // What was found: too far off, a little nearer than Taranto's copy, and Detroit is the odd one out.
    assert!(near > NEAR && near < italian && italian < far);
    assert_eq!(alone, "Detroit");
}

/// The fourth judgment: `scripts/plant/design_house_reference.py` finds the same for the first hour of a day.
#[test]
fn a_second_calculation_finds_the_same_in_the_first_hour() {
    let text = state(&[0]).unwrap();
    let below = text.split_once(COLUMNS).unwrap().1.trim();
    let mut there = BTreeMap::new();
    for line in below.lines() {
        let cells: Vec<_> = line.split('\t').collect();
        if let Ok(value) = cells[3].parse::<f64>() {
            there.insert((cells[1], cells[2]), value);
        }
    }
    let mut worst: f64 = 0.0;
    let rows: Vec<Vec<_>> = SECOND
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    assert_eq!(rows.len(), UNITS.len());
    for ((row, unit), (stream, heaters)) in rows.iter().zip(UNITS).zip(FED) {
        assert_eq!(row[0], unit);
        let [fed, second] = [1, 2].map(|i| row[i].parse::<f64>().unwrap());
        let feed = there[&(stream, "mass_flow")];
        assert!(
            (feed / fed - 1.0).abs() < 1e-9,
            "{unit} gets {feed} and got {fed}: run design_house_reference.py --write on a new day"
        );
        let net = heaters.iter().map(|heater| {
            let water = there[&(*heater, "flue_gas.H2O")];
            there[&(*heater, "gross_heat")] - water * *CONDENSED
        });
        let forl = net.sum::<f64>() / GCAL / (feed * 3.6);
        let gap = (forl / second - 1.0).abs();
        println!(
            "number {unit} net_heat Gcal/t {forl:.9e} {second:.9e} {:.3e}",
            CLOSE * second
        );
        assert!(gap <= CLOSE, "{unit}: {forl} and {second}, {gap:.1e} apart");
        worst = worst.max(gap);
    }
    println!("verdict second 5 numbers, at most {worst:.1e} apart ({CLOSE:.0e})");
}
