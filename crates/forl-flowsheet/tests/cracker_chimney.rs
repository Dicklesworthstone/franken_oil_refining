//! What a cracker's regenerator sends up its chimney and how hot its bed gets, held against commercial units (RC-33.59).
//!
//! Rule, forecast and judgment carry time stamps of two authorities. Three of four forecasts fail: the sulfur dioxide of a commercial cracker, the base line of
//! one of two others, and the bed. The split of an older pilot plant holds. By the rule the library's share of the coke is the plants' average since. The
//! forecast's own share, 3.25 in 100, stands here to say how far off it was.
//!
//! `scripts/plant/cracker_chimney_reference.py` is the second calculation. Lines that begin with `number` (case, quantity, FORL, measured, second calculation,
//! allowed difference to it) or `verdict` go into the log of `scripts/e2e/rc_33_cracker_chimney.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::coker::Elements;
use forl_flowsheet::cracker::SULFUR;
use forl_flowsheet::cracker::regenerator::{
    Fire, FlueGas, OXYGEN_IN_AIR, Regenerator, Through, burn,
};
use forl_flowsheet::network::gas::{GasData, GasError};
use plant::{Figure, figures};
use std::collections::BTreeMap;
use std::sync::LazyLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/cracker_chimney_reference.tsv");
const TOWER: &str = include_str!("../../../tests/fixtures/plant/crude_vacuum_reference.tsv");
const RUNS: &str = include_str!("../../../tests/fixtures/plant/cracker_runs.tsv");
const GRAMS: Elements = [12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942];
/// The commercial runs of US 4,153,535. The catalyst of 56, 58 and 60 got a metal that catches sulfur dioxide or burns monoxide.
const RUN: [u32; 6] = [55, 56, 57, 58, 59, 60];
const PLAIN: [u32; 3] = [55, 57, 59];
/// The two runs whose gas was also measured above the bed, where it enters the first cyclone.
const ABOVE: [u32; 2] = [59, 60];
/// What was foretold with, in 100 of the feed's sulfur: hydrogen sulfide, liquids and coke. Then the rival, the number in FORL's older example.
const FORETOLD: [f64; 3] = [42.254, 54.496, 3.25];
const RIVAL: f64 = 15.0;
/// Posted on 24 December 2026, before any answer was read: ppm and °C.
const POSTED: [(f64, f64); 6] = [
    (740.9, 736.7),
    (494.0, 755.3),
    (124.1, 646.1),
    (129.5, 608.4),
    (414.0, 752.8),
    (471.6, 733.8),
];
/// What the rule allows: a factor, in 100 of the sulfur, and K.
const FACTOR_ALLOWED: f64 = 1.5;
const SPLIT_ALLOWED: f64 = 8.0;
const BED_ALLOWED: f64 = 12.0;
/// A coke outside this contradicts its own gas analysis, wt% of hydrogen.
const HYDROGEN: std::ops::RangeInclusive<f64> = 2.0..=12.0;
const POUND: f64 = 0.453_592_37;
const SHORT_TON: f64 = 907.184_74;
/// Cubic meters.
const BARREL: f64 = 0.158_987;
/// Grams in a mole of dry air (NASA CEA, thermo.inp, the record "Air").
const DRY_AIR: f64 = 28.965_115_9;

type Numbers = BTreeMap<(String, String), f64>;

static REGENERATOR: LazyLock<Regenerator> =
    LazyLock::new(|| Regenerator::new(&GasData::gri30().unwrap()).unwrap());

/// The table is parsed once. `plant::plant` would do it at every lookup.
static FIGURES: LazyLock<Vec<Figure>> = LazyLock::new(|| {
    let all = figures().into_iter();
    all.filter(|f| f.case.starts_with("cracker/")).collect()
});

fn plant(case: &str, quantity: &str) -> f64 {
    let mut found = FIGURES
        .iter()
        .filter(|f| f.case == case && f.quantity == quantity);
    let figure = found
        .next()
        .unwrap_or_else(|| panic!("no figure {case} {quantity}"));
    assert!(found.next().is_none(), "two figures {case} {quantity}");
    figure.value()
}

fn celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) / 1.8
}

fn printed(run: u32, quantity: &str) -> f64 {
    plant(&format!("cracker/us-4153535-{run}"), quantity)
}

/// What no column prints.
#[derive(Clone, Copy)]
struct Assumed {
    /// kg/m³ of the feed.
    density: f64,
    air_k: f64,
    lost_w: f64,
    /// Kilograms of water in a kilogram of the air as it was weighed.
    moisture: f64,
    /// The gas leaves with this temperature and not with the bed's, because something burns above the bed.
    gas_k: Option<f64>,
}

fn assumed() -> Assumed {
    Assumed {
        density: 1000.0 * plant("cracker/pashikanti", "feed_gravity"),
        air_k: plant("cracker/pashikanti", "air_temperature") + 273.15,
        lost_w: 1.5e6,
        moisture: 0.0,
        gas_k: None,
    }
}

fn dry_air(kmol: f64) -> FlueGas {
    FlueGas {
        carbon_dioxide: 0.0,
        carbon_monoxide: 0.0,
        oxygen: OXYGEN_IN_AIR * kmol,
        sulfur_dioxide: 0.0,
        nitrogen: (1.0 - OXYGEN_IN_AIR) * kmol,
        water: 0.0,
    }
}

struct Column {
    ppm: f64,
    bed_c: f64,
    /// Wt% of the fresh feed.
    coke: f64,
    /// Wt% of the coke.
    hydrogen: f64,
    /// Catalyst circulation over the total feed.
    ratio: f64,
}

/// One run with `share` in 100 of the feed's sulfur in its coke. Everything per hour.
fn column(run: u32, share: f64, a: Assumed) -> Column {
    let of = |quantity| printed(run, quantity);
    let total = of("feed_rate") * BARREL * a.density / 24.0;
    let feed = total / of("throughput_ratio");
    let sulfur = feed * of("feed_sulfur") / 100.0 * share / 100.0;
    let air = of("combustion_air") * POUND * (1.0 - a.moisture) / DRY_AIR;
    let [dioxide, monoxide, oxygen] =
        ["flue_carbon_dioxide", "flue_carbon_monoxide", "flue_oxygen"].map(|gas| of(gas) / 100.0);
    // The air's nitrogen says how much dry gas there is, and the oxygen that is missing from it says how much water.
    let burnt = sulfur / GRAMS[2];
    let dry = ((1.0 - OXYGEN_IN_AIR) * air + burnt) / (1.0 - dioxide - monoxide - oxygen);
    let water = 2.0 * (OXYGEN_IN_AIR * air - burnt - dry * (dioxide + monoxide / 2.0 + oxygen));
    let coke = [
        GRAMS[0] * dry * (dioxide + monoxide),
        GRAMS[1] * 2.0 * water,
        sulfur,
        0.0,
        0.0,
        0.0,
        0.0,
    ];
    let fire = Fire {
        coke,
        air,
        monoxide: monoxide / (dioxide + monoxide),
    };
    let gas = burn(&fire, GRAMS).expect("the air is enough");
    // The gas that burns out of this coke is the one that was analysed.
    for (ours, theirs) in [
        (gas.carbon_dioxide, dioxide),
        (gas.carbon_monoxide, monoxide),
        (gas.oxygen, oxygen),
    ] {
        assert!((ours / gas.dry() - theirs).abs() < 1e-12, "{run}");
    }
    let catalyst_kg = of("catalyst_circulation") * SHORT_TON * 60.0;
    let through = Through {
        catalyst_kg,
        catalyst_j_kg_k: 1000.0 * plant("cracker/ali-rohani", "catalyst_heat_capacity"),
        coke_j_kg_k: 1000.0 * plant("cracker/ali-rohani", "coke_heat_capacity"),
        stripper_k: celsius(of("stripping_temperature")) + 273.15,
        air_k: a.air_k,
        lost_j: a.lost_w * 3600.0,
    };
    let coke_kg: f64 = coke.iter().sum();
    let bed = a.gas_k.map_or_else(
        || REGENERATOR.bed(&fire, &through, GRAMS).expect("a bed"),
        |gas_k| {
            // Whatever the gas does not take away heats the catalyst.
            let brought = REGENERATOR.heat(&dry_air(air), a.air_k).unwrap()
                + coke_kg * through.coke_j_kg_k * (through.stripper_k - 298.15);
            let left = brought - REGENERATOR.heat(&gas, gas_k).unwrap() - through.lost_j;
            through.stripper_k + left / (catalyst_kg * through.catalyst_j_kg_k)
        },
    );
    Column {
        ppm: 1e6 * gas.sulfur_dioxide / gas.dry(),
        bed_c: bed - 273.15,
        coke: 100.0 * coke_kg / feed,
        hydrogen: 100.0 * coke[1] / coke_kg,
        ratio: catalyst_kg / total,
    }
}

/// In 100 of the feed's sulfur, by the measured ppm.
fn measured_share(run: u32) -> f64 {
    let ppm = printed(run, "flue_sulfur_dioxide");
    let (mut low, mut high) = (0.0, 50.0);
    for _ in 0..60 {
        let middle = f64::midpoint(low, high);
        if column(run, middle, assumed()).ppm < ppm {
            low = middle;
        } else {
            high = middle;
        }
    }
    f64::midpoint(low, high)
}

fn rms(values: &[f64]) -> f64 {
    (values.iter().map(|v| v * v).sum::<f64>() / values.len() as f64).sqrt()
}

/// How far off as a factor, typically.
fn factor(ratios: &[f64]) -> f64 {
    rms(&ratios.iter().map(|r| r.ln()).collect::<Vec<_>>()).exp()
}

/// The factor between two numbers, whichever is larger.
fn apart(a: f64, b: f64) -> f64 {
    (a / b).max(b / a)
}

/// The slurry of the one plant whose sheet prints its sulfur, in 100 of the feed's.
fn slurry() -> f64 {
    let of = |quantity| plant("cracker/pashikanti", quantity);
    100.0 * of("bottoms_flow") * of("bottoms_sulfur") / (of("feed_flow") * of("feed_sulfur"))
}

/// In 100 of the feed's sulfur, as the article prints it (`unit` 1) or if its authors meant fractions (`unit` 100).
fn lake_charles(sulfur: f64, api: f64, unit: f64) -> f64 {
    let of = |quantity| plant("cracker/lake-charles", quantity);
    sulfur * of("slurry_sulfur_factor")
        + unit * (api * of("slurry_gravity_factor") - of("constant_taken_off"))
}

/// The geometric mean, and the scatter around it as a factor.
fn geometric(four: [f64; 4]) -> [f64; 2] {
    let logs = four.map(f64::ln);
    let middle = logs.iter().sum::<f64>() / 4.0;
    let square = logs.iter().map(|l| (l - middle).powi(2)).sum::<f64>() / 3.0;
    [middle.exp(), square.sqrt().exp()]
}

fn median_bed() -> f64 {
    let head: Vec<&str> = RUNS.lines().next().unwrap().split('\t').collect();
    let at = head.iter().position(|name| *name == "bed_c").unwrap();
    let rows = RUNS.lines().skip(1);
    let mut beds: Vec<f64> = rows
        .map(|line| line.split('\t').nth(at).unwrap().parse().unwrap())
        .collect();
    beds.sort_by(f64::total_cmp);
    assert_eq!(beds.len(), 35);
    beds[17]
}

/// kg/h of sulfur in Leona's two vacuum gas oils.
fn leona() -> f64 {
    let rows: Vec<Vec<&str>> = TOWER
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    let of = |place: &str, wanted: &dyn Fn(&[&str]) -> bool| -> f64 {
        let there = rows.iter().filter(|row| row[0] == place && wanted(row));
        there.map(|row| row[3].parse::<f64>().unwrap()).sum()
    };
    ["light_gas_oil", "heavy_gas_oil"]
        .map(|oil| of(oil, &|r| r[2] == "kg/h") * of(oil, &|r| r[1] == "sulfur") / 100.0)
        .iter()
        .sum()
}

/// Off from Gulf's raw gas oil, over the four shares.
fn off_gulf(shares: [f64; 4]) -> f64 {
    let names = ["hydrogen_sulfide", "gasoline", "cycle_oil", "flue_gas"];
    let there = names.map(|n| plant("cracker/us-3997430-raw", &format!("sulfur_in_{n}")));
    rms(&[0, 1, 2, 3].map(|i| shares[i] - there[i]))
}

/// Every number, under the names of the second calculation's table.
static NUMBERS: LazyLock<Numbers> = LazyLock::new(|| {
    let mut found = Numbers::new();
    let mut put = |case: &str, quantity: &str, value: f64| {
        let old = found.insert((case.into(), quantity.into()), value);
        assert!(old.is_none(), "{case} {quantity}");
    };
    let usual = assumed();
    let columns = RUN.map(|run| column(run, FORETOLD[2], usual));
    let copy = median_bed();
    let mut beds = [Vec::new(), Vec::new()];
    for (run, ours) in RUN.into_iter().zip(&columns) {
        let case = format!("run-{run}");
        put(&case, "sulfur_dioxide", ours.ppm);
        put(&case, "bed", ours.bed_c);
        put(&case, "coke", ours.coke);
        put(&case, "coke_hydrogen", ours.hydrogen);
        put(&case, "catalyst_to_oil", ours.ratio);
        put(&case, "sulfur_share", measured_share(run));
        let denser = Assumed {
            density: usual.density + 30.0,
            ..usual
        };
        let more = column(run, FORETOLD[2], denser).ppm - ours.ppm;
        put(&case, "sulfur_dioxide_by_denser_feed", more);
        for (name, other) in [
            (
                "bed_by_hotter_air",
                Assumed {
                    air_k: usual.air_k + 50.0,
                    ..usual
                },
            ),
            (
                "bed_by_no_loss",
                Assumed {
                    lost_w: 0.0,
                    ..usual
                },
            ),
            (
                "bed_by_more_loss",
                Assumed {
                    lost_w: 5e6,
                    ..usual
                },
            ),
            (
                "bed_by_wet_air",
                Assumed {
                    moisture: 0.05,
                    ..usual
                },
            ),
        ] {
            put(
                &case,
                name,
                column(run, FORETOLD[2], other).bed_c - ours.bed_c,
            );
        }
        let bed = celsius(printed(run, "bed_temperature"));
        assert!(HYDROGEN.contains(&ours.hydrogen), "{run}");
        beds[0].push(ours.bed_c - bed);
        beds[1].push(copy - bed);
    }
    for run in ABOVE {
        let gas_k = Some(celsius(printed(run, "cyclone_inlet_temperature")) + 273.15);
        let case = format!("run-{run}");
        let there = column(run, FORETOLD[2], Assumed { gas_k, ..usual });
        let at = RUN.iter().position(|r| *r == run).unwrap();
        put(&case, "bed_by_hot_gas", there.bed_c - columns[at].bed_c);
    }
    put("miss", "bed", rms(&beds[0]));
    put("miss", "bed_rival", rms(&beds[1]));

    let of_plain = |share: f64| {
        PLAIN.map(|run| column(run, share, usual).ppm / printed(run, "flue_sulfur_dioxide"))
    };
    put("miss", "sulfur_dioxide", factor(&of_plain(FORETOLD[2])));
    put("miss", "sulfur_dioxide_rival", factor(&of_plain(RIVAL)));

    let api = 141.5 / plant("cracker/pashikanti", "bottoms_gravity") - 131.5;
    let lake = [1.0, 100.0].map(|unit| lake_charles(slurry(), api, unit));
    let alma = slurry() * plant("cracker/alma", "slurry_sulfur_factor");
    put("plant", "sulfur_in_slurry", slurry());
    put("plant", "slurry_gravity", api);
    put("base-line", "lake_charles", lake[0]);
    put("base-line", "lake_charles_in_fractions", lake[1]);
    put("base-line", "alma", alma);

    let pilot = ["gas", "liquid", "coke"]
        .map(|part| plant("cracker/healy-hertwig", &format!("sulfur_in_{part}")));
    let bed_mean = |quantity: &str| {
        let all = (1..=14).map(|n| plant(&format!("cracker/niper-658-{n}"), quantity));
        all.sum::<f64>() / 14.0
    };
    let [liquid, coke] = ["sulfur_in_liquid", "sulfur_in_coke"].map(bed_mean);
    let laboratory = [100.0 - liquid - coke, liquid, coke];
    let off = |shares: [f64; 3]| rms(&[0, 1, 2].map(|i| shares[i] - pilot[i]));
    put("miss", "split", off(FORETOLD));
    put("miss", "split_rival", off(laboratory));

    // What follows.
    let unit = PLAIN
        .map(|run| measured_share(run).ln())
        .iter()
        .sum::<f64>()
        / 3.0;
    let gulf = plant("cracker/us-3997430-raw", "sulfur_in_flue_gas");
    let [mean, spread] = geometric([unit.exp(), lake[0], alma, gulf]);
    put("plants", "patent", unit.exp());
    put("plants", "share", mean);
    put("plants", "spread", spread);
    let sour = 100.0 - SULFUR.gasoline - SULFUR.cycle_oils - mean;
    put("plants", "hydrogen_sulfide", sour);
    let [mean, spread] = geometric([unit.exp(), lake[1], alma, gulf]);
    put("plants", "share_in_fractions", mean);
    put("plants", "spread_in_fractions", spread);
    let now = [
        SULFUR.hydrogen_sulfide,
        SULFUR.gasoline,
        SULFUR.cycle_oils,
        SULFUR.coke,
    ];
    put("miss", "gulf_with_plants_share", off_gulf(now));
    put(
        "miss",
        "sulfur_dioxide_with_plants_share",
        factor(&of_plain(SULFUR.coke)),
    );
    put("leona", "sulfur", leona() / 1000.0);
    put("leona", "sulfur_burnt", leona() / 1e5 * SULFUR.coke);
    put(
        "leona",
        "sulfur_as_hydrogen_sulfide",
        leona() / 1e5 * SULFUR.hydrogen_sulfide,
    );
    found
});

fn number(case: &str, quantity: &str) -> f64 {
    NUMBERS[&(case.to_owned(), quantity.to_owned())]
}

fn measured(case: &str, quantity: &str) -> Option<f64> {
    let run = case.strip_prefix("run-")?.parse().unwrap();
    match quantity {
        "sulfur_dioxide" => Some(printed(run, "flue_sulfur_dioxide")),
        "bed" => Some(celsius(printed(run, "bed_temperature"))),
        "catalyst_to_oil" => Some(printed(run, "catalyst_to_oil")),
        _ => None,
    }
}

/// What the rule allows between the two calculations: ppm, K, and everything else.
fn agreement(quantity: &str) -> f64 {
    match quantity {
        "sulfur_dioxide" => 0.5,
        name if name.starts_with("bed") => 0.05,
        _ => 0.01,
    }
}

fn verdict(name: &str, holds: bool, text: &str) {
    let word = if holds { "holds" } else { "fails" };
    println!("verdict {name} {word}: {text}");
}

fn rounded(value: f64, digits: i32) -> f64 {
    let scale = 10_f64.powi(digits);
    (scale * value).round() / scale
}

#[test]
fn a_second_calculation_finds_the_same() {
    let (mut told, mut good) = (0, 0);
    let mut most: f64 = 0.0;
    for line in SECOND.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        let (own, second) = (number(row[0], row[1]), row[2].parse::<f64>().unwrap());
        let seen = measured(row[0], row[1]).map_or("-".to_owned(), |m| format!("{m:.4}"));
        // The factors of the scores are miss/sulfur_dioxide…, not ppm.
        let allowed = if row[0] == "miss" {
            0.01
        } else {
            agreement(row[1])
        };
        println!(
            "number {} {} {own:.5} {seen} {second:.5} {allowed}",
            row[0], row[1]
        );
        good += i32::from((own - second).abs() <= allowed);
        most = most.max((own - second).abs() / allowed);
        told += 1;
    }
    assert_eq!(told, i32::try_from(NUMBERS.len()).unwrap());
    let text = format!("{told} numbers, the worst uses {most:.4} of what is allowed");
    verdict("second_calculation", good == told, &text);
    assert_eq!(good, told);
}

#[test]
fn the_forecast_is_the_one_that_was_posted() {
    for (run, (ppm, bed)) in RUN.into_iter().zip(POSTED) {
        let ours = column(run, FORETOLD[2], assumed());
        assert_eq!(
            (rounded(ours.ppm, 1), rounded(ours.bed_c, 1)),
            (ppm, bed),
            "{run}"
        );
    }
}

#[test]
fn the_laboratorys_share_misses_a_commercial_chimney() {
    let of = |name| rounded(number("miss", name), 3);
    let [miss, rival, now] = [
        "sulfur_dioxide",
        "sulfur_dioxide_rival",
        "sulfur_dioxide_with_plants_share",
    ]
    .map(of);
    let shares = PLAIN.map(|run| rounded(measured_share(run), 2));
    verdict(
        "sulfur_dioxide",
        miss < FACTOR_ALLOWED && miss < rival,
        &format!(
            "three runs off by a factor of {miss}, allowed {FACTOR_ALLOWED}; {RIVAL} in 100 is off by {rival}; the chimneys mean {shares:?} in 100 of the feed's sulfur"
        ),
    );
    println!("also the plants' average is off by {now}, but it was made from these runs");
    assert_eq!([miss, rival], [1.588, 3.726]);
    assert_eq!(shares, [2.54, 4.82, 6.24]);
    // The metals do what the patent added them for.
    for pair in RUN.chunks(2) {
        assert!(measured_share(pair[1]) < measured_share(pair[0]));
    }
}

#[test]
fn one_of_two_base_lines_is_out_of_reach() {
    let lake = ["lake_charles", "lake_charles_in_fractions"]
        .map(|name| rounded(number("base-line", name), 2));
    let alma = rounded(number("base-line", "alma"), 2);
    let off = |value: f64| rounded(apart(value, FORETOLD[2]), 2);
    verdict(
        "base_lines",
        [lake[0], alma].iter().all(|v| off(*v) < FACTOR_ALLOWED),
        &format!(
            "Lake Charles {} in 100, a factor of {}, or {} and {} if its formula means fractions; Alma {alma}, a factor of {}; allowed {FACTOR_ALLOWED} each",
            lake[0],
            off(lake[0]),
            lake[1],
            off(lake[1]),
            off(alma),
        ),
    );
    assert_eq!((lake, alma), ([2.50, 4.26], 6.67));
    assert!(off(lake[0]) < FACTOR_ALLOWED && off(lake[1]) < FACTOR_ALLOWED);
    assert!(off(alma) > FACTOR_ALLOWED);
}

#[test]
fn an_older_pilot_plant_splits_its_sulfur_alike() {
    let [miss, rival] = ["split", "split_rival"].map(|name| rounded(number("miss", name), 2));
    verdict(
        "pilot_plant",
        miss < SPLIT_ALLOWED && miss < rival,
        &format!(
            "gas, liquids and coke off by {miss} in 100, allowed {SPLIT_ALLOWED}; the laboratory's average {rival}"
        ),
    );
    assert_eq!([miss, rival], [3.21, 15.23]);
}

#[test]
fn the_heat_balance_misses_the_beds_of_commercial_crackers() {
    let [miss, rival] = ["bed", "bed_rival"].map(|name| rounded(number("miss", name), 1));
    let each = RUN.map(|run| {
        let bed = celsius(printed(run, "bed_temperature"));
        rounded(number(&format!("run-{run}"), "bed") - bed, 1)
    });
    verdict(
        "bed",
        miss < BED_ALLOWED && miss < rival,
        &format!(
            "six runs off by {miss} K, allowed {BED_ALLOWED}; one by one {each:?}; {} °C for every bed {rival}",
            median_bed()
        ),
    );
    assert_eq!([miss, rival], [34.9, 40.2]);
    assert_eq!(each, [48.9, 48.0, 0.0, -9.9, 47.8, 15.5]);
    // No assumption that the rule names brings the three hot ones back.
    for run in [55, 56, 59] {
        for name in ["bed_by_more_loss", "bed_by_wet_air"] {
            assert!(number(&format!("run-{run}"), name) > -15.0);
        }
    }
}

/// Something does burn above the bed: in runs 59 and 60 the gas enters the cyclone hotter than the bed. Only told, because it was read after the judgment.
#[test]
fn hot_gas_above_the_bed_explains_a_tenth_of_the_miss() {
    for run in ABOVE {
        let [above, bed] =
            ["cyclone_inlet_temperature", "bed_temperature"].map(|t| celsius(printed(run, t)));
        let of = |quantity| number(&format!("run-{run}"), quantity);
        let (miss, less) = (of("bed") - bed, -of("bed_by_hot_gas"));
        println!(
            "also run {run}: the gas is {:.1} K hotter than the bed, which takes {less:.1} of the {miss:.1} K",
            above - bed
        );
        assert!(
            above > bed && less > 0.0 && less < miss / 5.0,
            "{run}: {less} {miss}"
        );
    }
}

/// How much heat would have to stay out of the bed for the hot runs to fit. Only told.
#[test]
fn the_hot_runs_ask_for_heat_that_never_reached_the_bed() {
    for run in [55, 56, 59] {
        let bed = celsius(printed(run, "bed_temperature")) + 273.15;
        let (mut low, mut high) = (0.0, 60e6);
        for _ in 0..60 {
            let lost_w = f64::midpoint(low, high);
            let there = Assumed {
                lost_w,
                ..assumed()
            };
            if column(run, FORETOLD[2], there).bed_c + 273.15 > bed {
                low = lost_w;
            } else {
                high = lost_w;
            }
        }
        let missing = f64::midpoint(low, high) - assumed().lost_w;
        println!(
            "also run {run}: {:.1} MW would have to stay out of the bed",
            missing / 1e6
        );
        assert!((20e6..32e6).contains(&missing), "{missing}");
    }
}

#[test]
fn the_library_holds_the_plants_average() {
    let [share, sour] = ["share", "hydrogen_sulfide"].map(|name| number("plants", name));
    assert!((SULFUR.coke - share).abs() < 5.1e-3, "{share}");
    assert!((SULFUR.hydrogen_sulfide - sour).abs() < 5.1e-3, "{sour}");
    let whole = SULFUR.hydrogen_sulfide + SULFUR.gasoline + SULFUR.cycle_oils + SULFUR.coke;
    assert!((whole - 100.0).abs() < 1e-9);
    let gulf = rounded(number("miss", "gulf_with_plants_share"), 2);
    println!(
        "also with a spread of a factor of {:.2} ({:.2} and {:.2} if Lake Charles means fractions); Gulf's oil is then missed by {gulf}, and its own share is in the average",
        number("plants", "spread"),
        number("plants", "share_in_fractions"),
        number("plants", "spread_in_fractions"),
    );
    assert!(gulf < SPLIT_ALLOWED);
    println!(
        "also Leona's vacuum gas oils bring {:.2} t/h of sulfur: {:.2} would leave as hydrogen sulfide and {:.2} up the chimney",
        number("leona", "sulfur"),
        number("leona", "sulfur_as_hydrogen_sulfide"),
        number("leona", "sulfur_burnt"),
    );
}

/// 100 kg of a coke with everything in it, metals too.
const COKE: Elements = [90.0, 6.0, 2.0, 1.4, 0.5, 0.04, 0.06];

fn through() -> Through {
    Through {
        catalyst_kg: 10_000.0,
        catalyst_j_kg_k: 1150.0,
        coke_j_kg_k: 1087.0,
        stripper_k: 780.0,
        air_k: 460.0,
        lost_j: 1e7,
    }
}

#[test]
fn atoms_and_heat_close() {
    for monoxide in [0.0, 0.4, 1.0] {
        let fire = Fire {
            coke: COKE,
            air: 55.0,
            monoxide,
        };
        let gas = burn(&fire, GRAMS).unwrap();
        let kmol: Elements = std::array::from_fn(|i| COKE[i] / GRAMS[i]);
        let carbon = gas.carbon_dioxide + gas.carbon_monoxide;
        let oxygen = 2.0 * (gas.carbon_dioxide + gas.oxygen + gas.sulfur_dioxide)
            + gas.carbon_monoxide
            + gas.water;
        for (name, out, brought) in [
            ("carbon", carbon, kmol[0]),
            ("hydrogen", 2.0 * gas.water, kmol[1]),
            ("sulfur", gas.sulfur_dioxide, kmol[2]),
            ("oxygen", oxygen, kmol[4] + 2.0 * OXYGEN_IN_AIR * fire.air),
        ] {
            assert!((out - brought).abs() < 1e-12, "{name}: {out} {brought}");
        }
        let nitrogen = 2.0 * gas.nitrogen - 2.0 * (1.0 - OXYGEN_IN_AIR) * fire.air;
        assert!((nitrogen - kmol[3]).abs() < 1e-12);

        let bed = REGENERATOR.bed(&fire, &through(), GRAMS).unwrap();
        let t = through();
        let air = dry_air(fire.air);
        let brought = REGENERATOR.heat(&air, t.air_k).unwrap()
            + COKE.iter().sum::<f64>() * t.coke_j_kg_k * (t.stripper_k - 298.15);
        let taken = REGENERATOR.heat(&gas, bed).unwrap()
            + t.catalyst_kg * t.catalyst_j_kg_k * (bed - t.stripper_k)
            + t.lost_j;
        assert!((brought - taken).abs() < 1.0, "{} J", brought - taken);
    }
    // Monoxide keeps most of the carbon's heat.
    let bed = |monoxide| {
        let fire = Fire {
            coke: COKE,
            air: 55.0,
            monoxide,
        };
        REGENERATOR.bed(&fire, &through(), GRAMS).unwrap()
    };
    assert!(bed(0.0) > bed(0.5) && bed(0.5) > bed(1.0));
}

#[test]
fn what_cannot_burn_is_refused() {
    let fire = Fire {
        coke: COKE,
        air: 55.0,
        monoxide: 0.2,
    };
    let mut less = COKE;
    less[1] = -1.0;
    let cases = [
        ("too little air", Fire { air: 30.0, ..fire }),
        ("less than nothing", Fire { coke: less, ..fire }),
        (
            "air that is no number",
            Fire {
                air: f64::NAN,
                ..fire
            },
        ),
        (
            "more monoxide than carbon",
            Fire {
                monoxide: 1.1,
                ..fire
            },
        ),
    ];
    for (name, fire) in cases {
        let refusal = burn(&fire, GRAMS).expect_err(name);
        assert!(
            matches!(refusal, GasError::OutsideDomain { .. }),
            "{name}: {refusal:?}"
        );
        assert_eq!(refusal.refusal_code(), Some(106), "{name}");
    }
    let cold = Through {
        air_k: 100.0,
        ..through()
    };
    let refusal = REGENERATOR.bed(&fire, &cold, GRAMS).expect_err("cold air");
    assert_eq!(refusal.refusal_code(), Some(106));
    // A bed that would have to be hotter than any that is looked for.
    let none = Through {
        catalyst_kg: 0.0,
        lost_j: 0.0,
        ..through()
    };
    let fire = Fire {
        air: 44.0,
        monoxide: 0.0,
        ..fire
    };
    let refusal = REGENERATOR
        .bed(&fire, &none, GRAMS)
        .expect_err("no catalyst");
    assert_eq!(refusal, GasError::NoConvergence { iterations: 0 });
}
