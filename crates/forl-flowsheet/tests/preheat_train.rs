//! A preheat train with one number for all its exchangers, held against three refineries (RC-33.63). **Both forecasts fail.**
//!
//! - The first law takes its number from a refinery in Gothenburg (Andersson 2025) and foretells the crude's temperature before the heater in Suez
//!   (Abo-mousa and others 2023): 165 °C, where the plant has 253. 15 K were allowed, and all three rivals are closer.
//! - The second law takes it from Suez and foretells a refinery in South Africa (Mammen 2014, a design): 243 °C, where its table has 224. It is closer
//!   than all four rivals, and outside the 15 K. One exchanger there is far smaller than the others, and one number for all cannot know that.
//!
//! Rules and forecasts were stamped by two outside authorities before the answers were read: the first at 22:23:46 and 22:30:39 UTC on 2026-12-24, the
//! second at 22:32:14. The tests calculate every foretold number again. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_preheat_train.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::train::{
    Carrier, Enters, Exchanger, Part, Passed, TrainError, UNITS, Warmed, passes, warm,
};
use forl_unitops::crude::cuts::heat;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const ZERO_C: f64 = 273.15;
const KCAL: f64 = 4_184.0;
const MW: f64 = 3.6e9;
/// K, for the crude before the heater.
const ALLOWED_K: f64 = 15.0;
/// Root mean square of the misses of the exchangers' heats, in 100 of their mean.
const ALLOWED_HEAT: f64 = 40.0;

static FIGURES: LazyLock<BTreeMap<(&str, &str), f64>> = LazyLock::new(|| {
    let ours = plant::figures()
        .into_iter()
        .filter(|f| f.case.starts_with("train/"));
    ours.map(|f| ((f.case, f.quantity), f.value())).collect()
});

fn printed(refinery: &str, place: &str, quantity: &str) -> f64 {
    let (case, quantity) = (format!("train/{refinery}"), format!("{place}/{quantity}"));
    *FIGURES
        .get(&(case.as_str(), quantity.as_str()))
        .unwrap_or_else(|| panic!("{case} {quantity}"))
}

fn kelvin(refinery: &str, place: &str, quantity: &str) -> f64 {
    printed(refinery, place, quantity) + ZERO_C
}

/// An exchanger by its name, and the one that its hot stream comes from.
type Place = (&'static str, Option<&'static str>);

enum Step {
    /// Branches side by side.
    Meet(&'static [&'static [Place]]),
    Change(f64),
}
use Step::{Change, Meet};

struct Train {
    names: Vec<&'static str>,
    parts: Vec<Part>,
    crude_k: f64,
}

impl Train {
    /// `of` gives the hot stream and the crude of an exchanger, and the temperature with which the hot stream comes from outside.
    fn new(crude_k: f64, steps: &[Step], of: impl Fn(&str) -> (Carrier, Carrier, f64)) -> Self {
        let places = steps.iter().filter_map(|step| match step {
            Meet(branches) => Some(branches.iter().flat_map(|branch| branch.iter())),
            Change(_) => None,
        });
        let names: Vec<&str> = places.flatten().map(|place| place.0).collect();
        let exchanger = |(name, after): &Place| {
            let (hot, crude, outside_k) = of(name);
            let before = after.and_then(|other| names.iter().position(|name| *name == other));
            Exchanger {
                hot,
                enters: before.map_or(Enters::At(outside_k), Enters::After),
                crude,
                most_j_h: None,
            }
        };
        let parts = steps
            .iter()
            .map(|step| match step {
                Change(kelvin) => Part::Vessel(*kelvin),
                Meet(branches) => Part::Branches(
                    branches
                        .iter()
                        .map(|branch| branch.iter().map(exchanger).collect())
                        .collect(),
                ),
            })
            .collect();
        Self {
            names,
            parts,
            crude_k,
        }
    }

    fn warm(&self, units: f64) -> Warmed {
        warm(self.crude_k, &self.parts, units).unwrap()
    }

    fn at(&self, warmed: &Warmed, name: &str) -> Passed {
        warmed.exchangers[self.names.iter().position(|other| *other == name).unwrap()]
    }

    /// The number of transfer units that gives the crude this temperature behind the train.
    fn units_for(&self, wanted_k: f64) -> f64 {
        let (mut low, mut high) = (0.01, 10.0);
        for _ in 0..60 {
            let middle = f64::midpoint(low, high);
            if self.warm(middle).kelvin < wanted_k {
                low = middle;
            } else {
                high = middle;
            }
        }
        f64::midpoint(low, high)
    }
}

/// St1 in Gothenburg. A hot stream that passes two exchangers enters the second as it leaves the first.
fn gothenburg() -> Train {
    let own = |place: &str, quantity: &str| printed("gothenburg", place, quantity);
    let shell = |name: &str| ["crude_rate", "crude_out"].map(|quantity| own(name, quantity));
    let ([a, x], [b, y]) = (shell("E-102"), shell("E-103"));
    let desalter = own("E-104", "crude_in") - (a * x + b * y) / (a + b);
    let drum = own("E-106AB", "crude_in") - own("E-107AB", "crude_out");
    let steps = [
        Meet(&[&[("E-101AB", Some("E-102"))]]),
        Meet(&[&[("E-107C", None)], &[("E-107D", Some("E-103"))]]),
        Meet(&[&[("E-122ABCD", None)]]),
        Meet(&[&[("E-102", None)], &[("E-103", None)]]),
        Change(desalter),
        Meet(&[&[("E-104", Some("E-106AB"))]]),
        Meet(&[&[("E-105AB", Some("E-105C"))]]),
        Meet(&[&[("E-107AB", Some("E-120CD"))]]),
        Change(drum),
        Meet(&[&[("E-106AB", Some("E-120AB"))]]),
        Meet(&[&[("E-105C", None)]]),
        Meet(&[&[("E-120AB", None)], &[("E-120CD", None)]]),
        Meet(&[&[("E-121", None)]]),
    ];
    Train::new(own("E-101AB", "crude_in") + ZERO_C, &steps, |name| {
        let [hot, crude] =
            ["hot_rate", "crude_rate"].map(|q| Carrier::constant(1e3 * own(name, q)));
        (hot, crude, own(name, "hot_in") + ZERO_C)
    })
}

/// The groups of exchangers in Suez between which the crude's temperature is printed.
const SUEZ: [&[&str]; 4] = [
    &["E-1", "E-2", "E-3", "E-4"],
    &["E-5", "E-6"],
    &["E-7", "E-8", "E-9"],
    &["E-10"],
];

fn suez_hot(exchanger: &str) -> (&'static str, f64) {
    let stream = match exchanger {
        "E-1" | "E-9" => "gas_oil",
        "E-2" | "E-6" | "E-7" | "E-10" => "fuel_oil",
        "E-3" => "kerosene",
        "E-4" => "top_pumparound",
        "E-5" | "E-8" => "bottom_pumparound",
        _ => panic!("{exchanger}"),
    };
    let [flow, capacity] = ["flow", "heat_capacity"].map(|q| printed("suez", stream, q));
    (stream, KCAL * flow * capacity)
}

/// What the hot stream of an exchanger in Suez loses there, J/h.
fn suez_heat(exchanger: &str) -> f64 {
    let [from, to] = ["hot_in", "hot_out"].map(|q| printed("suez", exchanger, q));
    suez_hot(exchanger).1 * (from - to)
}

/// Suez Oil Petroleum Company, from the crude's heat capacity rate in each of the four groups, J/(h K).
fn suez(rates: [f64; 4]) -> Train {
    let crude = |quantity: &str| printed("suez", "crude", quantity);
    let steps = [
        Meet(&[
            &[("E-1", Some("E-9"))],
            &[("E-2", Some("E-6"))],
            &[("E-3", None), ("E-4", None)],
        ]),
        Change(crude("behind_desalter") - crude("before_desalter")),
        Meet(&[&[("E-5", Some("E-8"))], &[("E-6", Some("E-7"))]]),
        Change(crude("behind_drum") - crude("before_drum")),
        Meet(&[&[("E-9", None)], &[("E-7", Some("E-10"))], &[("E-8", None)]]),
        Meet(&[&[("E-10", None)]]),
    ];
    Train::new(crude("in") + ZERO_C, &steps, |name| {
        let (stream, rate) = suez_hot(name);
        let group = SUEZ.iter().position(|group| group.contains(&name)).unwrap();
        let share = [3.0, 2.0, 3.0, 1.0][group];
        let hot_k = kelvin("suez", stream, "hot_in");
        (
            Carrier::constant(rate),
            Carrier::constant(rates[group] / share),
            hot_k,
        )
    })
}

/// The crude's rates with one heat capacity for all of it. Vapor leaves at the drum.
fn suez_as_printed(capacity: f64) -> [f64; 4] {
    let [all, liquid] = ["flow", "liquid_behind_the_drum"]
        .map(|quantity| KCAL * capacity * printed("suez", "crude", quantity));
    [all, all, liquid, liquid]
}

/// The crude's rates as the hot streams' heat gives them.
fn suez_as_heated() -> [f64; 4] {
    let crude = |quantity: &str| printed("suez", "crude", quantity);
    let ends = [
        ["in", "before_desalter"],
        ["behind_desalter", "before_drum"],
        ["behind_drum", "before_E-10"],
        ["before_E-10", "heater_inlet"],
    ];
    std::array::from_fn(|i| {
        let given: f64 = SUEZ[i].iter().map(|name| suez_heat(name)).sum();
        given / (crude(ends[i][1]) - crude(ends[i][0]))
    })
}

/// The refinery in South Africa: the train behind its preflash column, whose hot streams go on to the first one, and that first one.
struct SouthAfrica {
    first: Train,
    second: Train,
    warmed: [Warmed; 2],
}

fn south_africa(units: f64) -> SouthAfrica {
    let own = |place: &str, quantity: &str| printed("south-africa", place, quantity);
    let of = |name: &str| {
        let [hot, crude] = ["hot_rate", "crude_rate"].map(|q| Carrier::constant(MW * own(name, q)));
        (hot, crude, own(name, "hot_in") + ZERO_C)
    };
    let steps = [Meet(&[&[("10-E-08", None)]]), Meet(&[&[("10-E-22", None)]])];
    let second = Train::new(own("10-E-08", "crude_in") + ZERO_C, &steps, of);
    let behind = second.warm(units);
    let desalter = own("10-E-17&18", "crude_in") - own("10-E-03", "crude_out");
    let steps = [
        Meet(&[&[("10-E-01", None)]]),
        Meet(&[&[("10-E-02", None)]]),
        Meet(&[&[("10-E-04", None)]]),
        Meet(&[&[("10-E-03", Some("10-E-17&18"))]]),
        Change(desalter),
        Meet(&[&[("10-E-17&18", None)]]),
        Meet(&[&[("10-E-06", None)]]),
        Meet(&[&[("10-E-07", None)]]),
        Meet(&[&[("10-E-05", None)]]),
        Meet(&[&[("10-E-21", None)]]),
    ];
    let first = Train::new(own("10-E-01", "crude_in") + ZERO_C, &steps, |name| {
        let (hot, crude, outside_k) = of(name);
        let before = match name {
            "10-E-06" => Some("10-E-22"),
            "10-E-07" => Some("10-E-08"),
            _ => None,
        };
        let hot_k = before.map_or(outside_k, |other| second.at(&behind, other).hot_out_k);
        (hot, crude, hot_k)
    });
    let warmed = [first.warm(units), behind];
    SouthAfrica {
        first,
        second,
        warmed,
    }
}

impl SouthAfrica {
    /// Every exchanger's name, its heat as foretold and as printed, MW.
    fn heats(&self) -> Vec<(&'static str, f64, f64)> {
        [&self.first, &self.second]
            .into_iter()
            .zip(&self.warmed)
            .flat_map(|(train, warmed)| train.names.iter().zip(&warmed.exchangers))
            .map(|(name, passed)| {
                let heat = printed("south-africa", name, "heat");
                (*name, passed.joule_h / MW, heat)
            })
            .collect()
    }
}

/// A part of the crude's way for the rivals: from, to and heat capacity rate. The last one is open.
type Way = (f64, Option<f64>, f64);

/// The most that hot streams can warm the crude if exchangers cost nothing: at no temperature may more heat be asked for above it than there is.
fn warmest(way: &[Way], hot: &[(f64, f64)]) -> f64 {
    let fits = |out: f64| {
        let ends: Vec<_> = way
            .iter()
            .map(|(from, to, rate)| (*from, to.unwrap_or(out), *rate))
            .collect();
        let steps = ends.iter().flat_map(|end| [end.0, end.1]);
        steps.chain(hot.iter().map(|stream| stream.0)).all(|at| {
            let asked: f64 = ends
                .iter()
                .map(|(from, to, rate)| rate * (to - from.max(at)).max(0.0))
                .sum();
            let given: f64 = hot.iter().map(|(from, r)| r * (from - at).max(0.0)).sum();
            asked <= given * (1.0 + 1e-12)
        })
    };
    let hottest = hot.iter().map(|stream| stream.0).fold(0.0, f64::max);
    let (mut low, mut high) = (way[way.len() - 1].0, hottest);
    for _ in 0..80 {
        let middle = f64::midpoint(low, high);
        if fits(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

fn taken(way: &[Way], out: f64) -> f64 {
    let each = |(from, to, rate): &Way| rate * (to.unwrap_or(out) - from);
    way.iter().map(each).sum()
}

/// What the rivals carry from one refinery to another: its last temperature of the crude, the distance from there to its hottest stream, and the share
/// of the most possible heat.
#[derive(Clone, Copy)]
struct Copied {
    last: f64,
    distance: f64,
    share: f64,
}

impl Copied {
    fn from(way: &[Way], hot: &[(f64, f64)], last: f64) -> Self {
        let hottest = hot.iter().map(|stream| stream.0).fold(0.0, f64::max);
        Self {
            last,
            distance: hottest - last,
            share: taken(way, last) / taken(way, warmest(way, hot)),
        }
    }

    /// `hottest` is the refinery's hottest stream. It need not be among those of this part of the train.
    fn to(self, way: &[Way], hot: &[(f64, f64)], hottest: f64) -> [f64; 3] {
        let (from, _, rate) = way[way.len() - 1];
        let missing = self.share * taken(way, warmest(way, hot)) - taken(way, from);
        [self.last, hottest - self.distance, from + missing / rate]
    }
}

fn mean(all: &[f64]) -> f64 {
    all.iter().sum::<f64>() / all.len() as f64
}

/// Gothenburg's way in three parts, each with the mean of its exchangers' rates, and its eight hot streams.
fn copied_from_gothenburg() -> Copied {
    let own = |place: &str, quantity: &str| printed("gothenburg", place, quantity);
    let rates = |names: &[&str]| -> f64 { names.iter().map(|n| own(n, "crude_rate")).sum() };
    let split = rates(&["E-102", "E-103"]);
    let before = ["E-102", "E-103"].map(|n| own(n, "crude_rate") * own(n, "crude_out"));
    let way = [
        (
            own("E-101AB", "crude_in"),
            Some((before[0] + before[1]) / split),
            mean(&[
                rates(&["E-101AB"]),
                rates(&["E-107C", "E-107D"]),
                rates(&["E-122ABCD"]),
                split,
            ]),
        ),
        (
            own("E-104", "crude_in"),
            Some(own("E-107AB", "crude_out")),
            rates(&["E-104", "E-105AB", "E-107AB"]) / 3.0,
        ),
        (
            own("E-106AB", "crude_in"),
            None,
            rates(&["E-106AB", "E-105C", "E-120AB", "E-120CD", "E-121"]) / 4.0,
        ),
    ];
    let hot = [
        "E-102",
        "E-103",
        "E-107C",
        "E-122ABCD",
        "E-105C",
        "E-120AB",
        "E-120CD",
        "E-121",
    ]
    .map(|name| (own(name, "hot_in"), own(name, "hot_rate")));
    Copied::from(&way, &hot, own("E-121", "crude_out"))
}

fn suez_way(rates: [f64; 4]) -> (Vec<Way>, Vec<(f64, f64)>) {
    let crude = |quantity: &str| printed("suez", "crude", quantity);
    let mut way = vec![
        (crude("in"), Some(crude("before_desalter")), rates[0]),
        (
            crude("behind_desalter"),
            Some(crude("before_drum")),
            rates[1],
        ),
    ];
    if rates[2] == rates[3] {
        way.push((crude("behind_drum"), None, rates[2]));
    } else {
        way.push((crude("behind_drum"), Some(crude("before_E-10")), rates[2]));
        way.push((crude("before_E-10"), None, rates[3]));
    }
    let hot = ["E-9", "E-10", "E-3", "E-4", "E-8"].map(|name| {
        let (stream, rate) = suez_hot(name);
        (printed("suez", stream, "hot_in"), rate)
    });
    (way, hot.to_vec())
}

fn south_africa_way(plant: &SouthAfrica) -> (Vec<Way>, Vec<(f64, f64)>) {
    let own = |place: &str, quantity: &str| printed("south-africa", place, quantity);
    let rates: Vec<f64> = plant
        .first
        .names
        .iter()
        .map(|n| own(n, "crude_rate"))
        .collect();
    let way = vec![(own("10-E-01", "crude_in"), None, mean(&rates))];
    // The two mean pumparounds are one stream, which enters at the hotter exchanger.
    let once = plant.first.names.iter().filter(|name| **name != "10-E-03");
    let hot = once.map(|name| {
        let passed = plant.first.at(&plant.warmed[0], name);
        (passed.hot_in_k - ZERO_C, own(name, "hot_rate"))
    });
    (way, hot.collect())
}

/// The heats' misses in 100 of the plant's mean, and the same if every exchanger passed the same heat.
fn heat_misses(heats: &[(&str, f64, f64)]) -> [f64; 2] {
    let count = heats.len() as f64;
    let sum = |column: fn(&(&str, f64, f64)) -> f64| heats.iter().map(column).sum::<f64>();
    let (even, plant) = (sum(|h| h.1) / count, sum(|h| h.2) / count);
    let rms = |foretold: &dyn Fn(&(&str, f64, f64)) -> f64| {
        let squares = heats.iter().map(|h| (foretold(h) - h.2).powi(2));
        100.0 * (squares.sum::<f64>() / count).sqrt() / plant
    };
    [rms(&|h| h.1), rms(&|_| even)]
}

fn close(found: f64, posted: f64, within: f64, what: &str) {
    assert!(
        (found - posted).abs() <= within,
        "{what}: {found}, posted {posted}"
    );
}

#[test]
fn one_exchanger_follows_the_textbook() {
    // Heat over the most that the smaller rate could take, for counterflow.
    let share = |units: f64, ratio: f64| {
        if ratio == 1.0 {
            units / (1.0 + units)
        } else {
            let e = (-units * (1.0 - ratio)).exp();
            (1.0 - e) / (1.0 - ratio * e)
        }
    };
    for units in [0.01, 0.3, UNITS, 4.0] {
        for [hot, crude] in [[1e8, 1e8], [1e8, 3e8], [3e8, 1e8], [1e6, 9e8]] {
            let found = passes(
                Carrier::constant(hot),
                Carrier::constant(crude),
                [600.0, 300.0],
                units,
            );
            let small = hot.min(crude);
            let known = share(units, small / hot.max(crude)) * small * 300.0;
            assert!((found / known - 1.0).abs() < 1e-11, "{units} {hot} {crude}");
        }
    }
    // No area passes nothing. However large it is, no stream passes the other's inlet.
    let [hot, crude] = [2e8, 3e8].map(Carrier::constant);
    assert!(passes(hot, crude, [600.0, 300.0], 0.0) < 1e-6);
    let most = 2e8 * 300.0;
    let nearly = passes(hot, crude, [600.0, 300.0], 200.0) / most;
    assert!(nearly > 1.0 - 1e-12 && nearly <= 1.0, "{nearly}");
    // Heat never runs backwards.
    assert_eq!(passes(hot, crude, [300.0, 300.0], 1.0), 0.0);
    assert_eq!(passes(hot, crude, [290.0, 300.0], 1.0), 0.0);
}

#[test]
fn an_oil_carries_what_the_law_for_its_cuts_gives() {
    let (kg_h, gravity) = ([120e3, 80e3, 40e3], [0.72, 0.85, 1.04]);
    let oil = Carrier::oil(&kg_h, &gravity);
    for kelvin in [273.15, 303.15, 400.0, 550.0, 672.04] {
        let one = |(m, &g): (&f64, &f64)| m * heat(kelvin, g).liquid;
        let law: f64 = kg_h.iter().zip(&gravity).map(one).sum();
        let found = oil.joule_h(kelvin);
        assert!((found - law).abs() <= 1e-13 * 1e12, "{found} {law}");
        assert!((oil.kelvin(found) - kelvin).abs() < 1e-10);
        let half = oil.share(0.5);
        assert!((half.joule_h(kelvin) * 2.0 - found).abs() <= 1e-13 * 1e12);
        assert!((half.kelvin(0.5 * found) - kelvin).abs() < 1e-10);
    }
}

#[test]
fn the_first_law_fails_in_suez_and_in_south_africa() {
    let train = gothenburg();
    let last = printed("gothenburg", "E-121", "crude_out");
    let units = train.units_for(last + ZERO_C);
    close(units, 0.552_818_683_178_981, 1e-9, "transfer units");
    println!("number gothenburg:units forecast {units:.6}");
    let warmed = train.warm(units);
    for name in &train.names {
        let passed = train.at(&warmed, name);
        println!(
            "told gothenburg {name}: hot {:.1} to {:.1}, crude {:.1} to {:.1} °C, {:.0} kW",
            passed.hot_in_k - ZERO_C,
            passed.hot_out_k - ZERO_C,
            passed.crude_in_k - ZERO_C,
            passed.crude_out_k - ZERO_C,
            passed.joule_h / 3.6e6,
        );
    }
    let copied = copied_from_gothenburg();
    close(copied.share, 0.6009, 5e-5, "share of the most heat");

    let modes = [
        ("suez", 165.43, [191.0, 197.5, 165.7], 38.3),
        ("suez-stabilizer", 165.63, [191.0, 197.5, 165.9], 38.2),
    ];
    for (case, posted, rivals, heats_posted) in modes {
        let rates = suez_as_printed(printed(case, "crude", "heat_capacity"));
        let plant = printed(case, "crude", "heater_inlet");
        let train = suez(rates);
        let warmed = train.warm(units);
        let found = warmed.kelvin - ZERO_C;
        close(found, posted, 0.005, case);
        let (way, hot) = suez_way(rates);
        let others = copied.to(&way, &hot, printed("suez", "fuel_oil", "hot_in"));
        for (other, posted) in others.iter().zip(rivals) {
            close(*other, posted, 0.05, "rival");
        }
        println!("number {case}:heater_inlet forecast {found:.2} plant {plant:.0}");
        println!(
            "verdict {case} miss {:.1} rivals {:.1} {:.1} {:.1} allowed {ALLOWED_K}",
            found - plant,
            others[0] - plant,
            others[1] - plant,
            others[2] - plant,
        );
        // Failed, and all three rivals are closer, the last by a few tenths of a kelvin.
        assert!((found - plant).abs() > ALLOWED_K);
        let closer = |other: &f64| (other - plant).abs() < (found - plant).abs();
        assert!(others.iter().all(closer), "{others:?}");
        let heats: Vec<_> = train
            .names
            .iter()
            .zip(&warmed.exchangers)
            .map(|(name, passed)| (*name, passed.joule_h / MW, suez_heat(name) / MW))
            .collect();
        let [miss, even] = heat_misses(&heats);
        close(miss, heats_posted, 0.05, "heats");
        println!("verdict {case}-heats {miss:.1} equal {even:.1} allowed {ALLOWED_HEAT}");
        assert!(miss < ALLOWED_HEAT && miss < even);
    }

    let plant = south_africa(units);
    let printed_c = printed("south-africa", "crude", "heater_inlet");
    let found = plant.warmed[0].kelvin - ZERO_C;
    close(found, 204.59, 0.005, "south-africa");
    let (way, hot) = south_africa_way(&plant);
    let hottest = printed("south-africa", "10-E-22", "hot_in");
    let others = copied.to(&way, &hot, hottest);
    for (other, posted) in others.iter().zip([191.0, 245.5, 192.1]) {
        close(*other, posted, 0.05, "rival");
    }
    println!("number south-africa:first_law forecast {found:.2} plant {printed_c}");
    println!(
        "verdict south-africa miss {:.1} rivals {:.1} {:.1} {:.1} allowed {ALLOWED_K}",
        found - printed_c,
        others[0] - printed_c,
        others[1] - printed_c,
        others[2] - printed_c,
    );
    // The hottest stream of all meets the crude behind the preflash column. With the hottest one before it, this rival would come close by chance.
    let before = printed("south-africa", "10-E-05", "hot_in") - copied.distance;
    println!(
        "told south-africa: with the first train's own hottest stream the second rival gives {before:.1}"
    );
    assert!((found - printed_c).abs() > ALLOWED_K);
    let [miss, even] = heat_misses(&plant.heats());
    close(miss, 49.2, 0.05, "heats");
    println!("verdict south-africa-heats {miss:.1} equal {even:.1} allowed {ALLOWED_HEAT}");
    assert!(miss > ALLOWED_HEAT && miss < even);
}

#[test]
fn the_second_law_beats_its_rivals_and_fails_all_the_same() {
    let rates = suez_as_heated();
    let train = suez(rates);
    let last = printed("suez", "crude", "heater_inlet");
    let units = train.units_for(last + ZERO_C);
    close(units, UNITS, 1e-9, "transfer units");
    println!("number suez:units forecast {units:.6}");
    // What the hot streams give is far less than the crude's printed heat capacity asks for. The paper's own heat for the crude does not fit it either.
    let crude = |quantity: &str| printed("suez", "crude", quantity);
    let flows = [
        "flow",
        "flow",
        "liquid_behind_the_drum",
        "liquid_behind_the_drum",
    ]
    .map(crude);
    let found: [f64; 4] = std::array::from_fn(|i| rates[i] / flows[i] / KCAL);
    let whole = 1e6 * crude("heat") / crude("flow") / (crude("heater_outlet") - crude("in"));
    println!(
        "told suez: the crude takes {:.3}, {:.3}, {:.3} and {:.3} kcal/(kg K) in the train and {whole:.3} up to the heater's outlet, where {} is printed",
        found[0],
        found[1],
        found[2],
        found[3],
        crude("heat_capacity"),
    );

    let plant = south_africa(units);
    let printed_c = printed("south-africa", "crude", "heater_inlet");
    let foretold = plant.warmed[0].kelvin - ZERO_C;
    close(foretold, 242.82, 0.005, "south-africa");
    let (way, hot) = suez_way(rates);
    let copied = Copied::from(&way, &hot, last);
    let (way, hot) = south_africa_way(&plant);
    let hottest = printed("south-africa", "10-E-22", "hot_in");
    let [own, distance, share] = copied.to(&way, &hot, hottest);
    let rivals = [own, distance, share, 204.59];
    for (rival, posted) in rivals.iter().zip([253.0, 301.0, 246.7, 204.6]) {
        close(*rival, posted, 0.05, "rival");
    }
    println!("number south-africa:second_law forecast {foretold:.2} plant {printed_c}");
    println!(
        "verdict south-africa-second miss {:.1} rivals {:.1} {:.1} {:.1} {:.1} allowed {ALLOWED_K}",
        foretold - printed_c,
        rivals[0] - printed_c,
        rivals[1] - printed_c,
        rivals[2] - printed_c,
        rivals[3] - printed_c,
    );
    let miss = (foretold - printed_c).abs();
    assert!(miss > ALLOWED_K);
    assert!(rivals.iter().all(|r| (r - printed_c).abs() > miss));
    let heats = plant.heats();
    let [spread, even] = heat_misses(&heats);
    close(spread, 44.1, 0.05, "heats");
    println!(
        "verdict south-africa-second-heats {spread:.1} equal {even:.1} allowed {ALLOWED_HEAT}"
    );
    assert!(spread > ALLOWED_HEAT && spread < even);
    for (name, foretold, plant) in &heats {
        println!("told south-africa {name}: {foretold:.2} MW, printed {plant:.2}");
    }

    // The crude is followed well until the last exchanger, which is far smaller than the others.
    let behind = |name: &str| {
        let found = plant.first.at(&plant.warmed[0], name).crude_out_k;
        found - kelvin("south-africa", name, "crude_out")
    };
    let (last, others) = plant.first.names.split_last().unwrap();
    let largest = others.iter().map(|n| behind(n).abs()).fold(0.0, f64::max);
    println!(
        "told south-africa: up to {largest:.1} K off before {last}, {:.1} K behind it",
        behind(last)
    );
    assert!(largest < 9.0 && behind(others[others.len() - 1]).abs() < 1.5);
    let second = plant.warmed[1].kelvin - ZERO_C;
    println!(
        "told south-africa: before the second heater {second:.1}, printed {}",
        printed("south-africa", "crude", "second_heater_inlet"),
    );
    println!(
        "told south-africa: the running text prints {} before the first heater, the table {printed_c}",
        printed("south-africa", "crude", "heater_inlet_in_the_text"),
    );
    let back = gothenburg().warm(units).kelvin - ZERO_C;
    println!("told gothenburg: {back:.1} with the second number, printed 191");
}

/// `scripts/plant/preheat_train_reference.py` takes the heat from the textbook's closed form, and the library counts through each exchanger.
struct Second {
    left: BTreeMap<&'static str, f64>,
    widest: f64,
}

impl Second {
    fn read() -> Self {
        let table = include_str!("../../../tests/fixtures/plant/preheat_train_reference.tsv");
        let rows = table
            .strip_prefix("case\tquantity\tvalue\n")
            .unwrap()
            .lines();
        let rows = rows.map(|row| row.rsplit_once('\t').unwrap());
        Self {
            left: rows
                .map(|(key, value)| (key, value.parse().unwrap()))
                .collect(),
            widest: 0.0,
        }
    }

    fn compare(&mut self, case: &str, quantity: &str, found: f64) {
        let key = format!("{case}\t{quantity}");
        let second = self
            .left
            .remove(key.as_str())
            .unwrap_or_else(|| panic!("{key}"));
        self.widest = self.widest.max((found - second).abs());
        close(found, second, 0.01, &key);
    }

    fn train(&mut self, case: &str, train: &Train, warmed: &Warmed) {
        for name in &train.names {
            let passed = train.at(warmed, name);
            for (end, kelvin) in [
                ("hot_out", passed.hot_out_k),
                ("crude_out", passed.crude_out_k),
            ] {
                self.compare(case, &format!("{name}/{end}"), kelvin - ZERO_C);
            }
        }
    }
}

#[test]
fn a_second_calculation_finds_the_same_temperatures() {
    let mut second = Second::read();
    let count = second.left.len();
    let train = gothenburg();
    let first_law = train.units_for(kelvin("gothenburg", "E-121", "crude_out"));
    second.compare("first-law", "units", first_law);
    second.train("gothenburg", &train, &train.warm(first_law));
    for case in ["suez", "suez-stabilizer"] {
        let train = suez(suez_as_printed(printed(case, "crude", "heat_capacity")));
        let warmed = train.warm(first_law);
        second.compare(case, "heater_inlet", warmed.kelvin - ZERO_C);
        second.train(case, &train, &warmed);
    }
    let train = suez(suez_as_heated());
    let second_law = train.units_for(kelvin("suez", "crude", "heater_inlet"));
    second.compare("second-law", "units", second_law);
    second.train("suez-second", &train, &train.warm(second_law));
    for (case, units) in [
        ("south-africa", first_law),
        ("south-africa-second", second_law),
    ] {
        let plant = south_africa(units);
        let [first, behind] = &plant.warmed;
        second.compare(case, "heater_inlet", first.kelvin - ZERO_C);
        second.compare(case, "second_heater_inlet", behind.kelvin - ZERO_C);
        second.train(case, &plant.first, first);
        second.train(case, &plant.second, behind);
    }
    assert!(second.left.is_empty(), "{:?}", second.left);
    println!(
        "verdict second-calculation gap {:.1e} numbers {count} allowed 0.01",
        second.widest
    );
}

/// Two hot oils and a pumparound in a train of three exchangers.
fn small(most_j_h: Option<f64>) -> (Carrier, Vec<Part>) {
    let oil = |kg_h: f64, gravity: f64| Carrier::oil(&[kg_h], &[gravity]);
    let crude = oil(400e3, 0.87);
    let one = |hot, enters, most_j_h, crude| Exchanger {
        hot,
        enters,
        crude,
        most_j_h,
    };
    let parts = vec![
        Part::Branches(vec![vec![one(
            oil(90e3, 1.0),
            Enters::After(2),
            None,
            crude,
        )]]),
        Part::Branches(vec![
            vec![one(
                oil(150e3, 0.8),
                Enters::At(480.0),
                most_j_h,
                crude.share(0.4),
            )],
            vec![one(
                oil(90e3, 1.0),
                Enters::At(620.0),
                None,
                crude.share(0.6),
            )],
        ]),
    ];
    (crude, parts)
}

#[test]
fn heat_is_handed_on_to_the_joule_and_never_crosses() {
    let (crude, parts) = small(None);
    let warmed = warm(303.15, &parts, UNITS).unwrap();
    let mut all = 0.0;
    for passed in &warmed.exchangers {
        assert_eq!(passed.joule_h.fract(), 0.0);
        assert!(passed.joule_h > 0.0);
        assert!(passed.hot_out_k > passed.crude_in_k && passed.hot_in_k > passed.crude_out_k);
        all += passed.joule_h;
    }
    // The first exchanger's hot stream comes from the last one, to the last digit.
    assert_eq!(
        warmed.exchangers[0].hot_in_k,
        warmed.exchangers[2].hot_out_k
    );
    let gained = crude.joule_h(warmed.kelvin) - crude.joule_h(303.15);
    assert!((gained - all).abs() < 0.01, "{gained} {all}");
    assert_eq!(warmed.behind_k.last(), Some(&warmed.kelvin));

    // A pumparound gives what its tower asks for and no more.
    let free = warmed.exchangers[1].joule_h;
    let (_, parts) = small(Some(0.5 * free));
    let held = warm(303.15, &parts, UNITS).unwrap();
    assert_eq!(held.exchangers[1].joule_h, (0.5 * free).floor());
    assert!(held.kelvin < warmed.kelvin);

    // More area, more heat.
    let more = warm(303.15, &parts, 2.0 * UNITS).unwrap();
    assert!(more.kelvin > held.kelvin);
}

#[test]
fn what_is_no_train_is_refused() {
    let steady = Carrier::constant(1e8);
    let one = |enters| {
        vec![Part::Branches(vec![vec![Exchanger {
            hot: steady,
            enters,
            crude: steady,
            most_j_h: None,
        }]])]
    };
    let refused = |parts: &[Part], units| warm(300.0, parts, units).unwrap_err();
    // A hot stream that comes from itself, or from nowhere.
    for enters in [Enters::After(0), Enters::After(7), Enters::At(f64::NAN)] {
        assert_eq!(refused(&one(enters), 1.0), TrainError::InvalidTrain);
    }
    let train = one(Enters::At(400.0));
    for units in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(refused(&train, units), TrainError::InvalidTrain);
    }
    // A stream that carries nothing, a part without an exchanger, and one stream in two places.
    let mut still = train.clone();
    if let Part::Branches(branches) = &mut still[0] {
        branches[0][0].hot = Carrier::constant(0.0);
    }
    let twice: Vec<Part> = [Enters::At(400.0), Enters::After(0), Enters::After(0)]
        .into_iter()
        .flat_map(one)
        .collect();
    for parts in [still, Vec::new(), vec![Part::Branches(Vec::new())], twice] {
        assert_eq!(refused(&parts, 1.0), TrainError::InvalidTrain);
    }
    // The law for an oil's heat ends at 672 K.
    let (_, mut parts) = small(None);
    if let Part::Branches(branches) = &mut parts[1] {
        branches[1][0].enters = Enters::At(700.0);
    }
    let error = refused(&parts, UNITS);
    assert_eq!(error, TrainError::OutsideRange { kelvin: 700.0 });
    assert_eq!(error.refusal_code(), 106);
    assert_eq!(TrainError::InvalidTrain.refusal_code(), 110);

    // A hot stream that comes too cold gives nothing, and both temperatures stay.
    let warmed = warm(300.0, &one(Enters::At(290.0)), 1.0).unwrap();
    let cold = Passed {
        hot_in_k: 290.0,
        hot_out_k: 290.0,
        crude_in_k: 300.0,
        crude_out_k: 300.0,
        joule_h: 0.0,
    };
    assert_eq!(warmed.exchangers, [cold]);
    assert_eq!(warmed.kelvin, 300.0);
}
