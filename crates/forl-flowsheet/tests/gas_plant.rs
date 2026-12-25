//! A whole gas plant, held against a refinery in China (RC-33.67). The stamped forecast fails on the towers' temperatures and holds on the products.
//!
//! The plant is the one of Sun, Yu, Yin and others (Processes 11 (2023) 2140). The paper prints the feeds, what each product may still hold, and in its
//! Table 4 eight temperatures and four products that it calls industrial. They are industrial by the authors' word; no instrument is named. Table 1, the
//! gas, was seen before the rule was stamped at 02:48:43 UTC on 2026-12-25. Tables 2 and 3 and the feeds were opened after that, and the answers 32 seconds
//! after the forecast was stamped, at 02:55:55 UTC.
//!
//! What the paper leaves open was settled by the rule or, for the stages of the side coolers, by the forecast: a drum of 40 °C at the absorber's pressure,
//! side coolers on the 7th and 13th stage that bring their liquid to 40 °C, ideal stages, and no water.
//!
//! `scripts/plant/gas_plant_reference.py` is the second calculation. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_gas_plant.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::gas_plant::{Absorber, Desorber, Plant, Run, Stabilizer, reabsorb};
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, Side};
use forl_flowsheet::staged::{Cold, Column, ColumnError, Feed, Limit, Open, Settled, Start};
use forl_thermo_bridge::petroleum::{self, Cut};
use std::collections::HashMap;
use std::sync::LazyLock;

const CASE: &str = "gas-plant/sun-2023";
const ZERO_C: f64 = 273.15;
const ATMOSPHERE: f64 = 101_325.0;
const TOWERS: [&str; 4] = ["absorber", "reabsorber", "desorber", "stabilizer"];
const PRODUCTS: [&str; 4] = ["dry_gas", "lpg", "gasoline", "rich_oil"];
const FEEDS: [&str; 3] = ["rich_gas", "naphtha", "lean_oil"];
const SHARES: [u32; 7] = [0, 10, 30, 50, 70, 90, 100];
/// What the rule allows: K, and the part of the three feeds.
const ALLOWED: [f64; 2] = [5.0, 0.02];
/// What the rule allows between the two calculations: K, and parts of a flow.
const SECOND: [f64; 2] = [0.01, 1e-4];
/// And in the books: parts of the feeds, and of the heat that enters a tower.
const BOOKS: [f64; 2] = [1e-8, 1e-9];

static PRINTED: LazyLock<HashMap<&'static str, f64>> = LazyLock::new(|| {
    let rows = plant::figures().into_iter().filter(|f| f.case == CASE);
    rows.map(|f| (f.quantity, f.value())).collect()
});

/// One way to fill what the paper leaves open.
#[derive(Clone, Copy)]
struct Choice {
    drum_c: f64,
    width_k: f64,
    /// Added to every printed pressure.
    gauge_pa: f64,
    coolers: bool,
    /// Which of the two printed flows of lean oil, and by what it becomes kg/s.
    lean: (&'static str, f64),
    /// The boiling curves' parts are of the mass and not of the volume.
    by_mass: bool,
}

const T_H: f64 = 1.0 / 3.6;
const FORECAST: Choice = Choice {
    drum_c: 40.0,
    width_k: 12.0,
    gauge_pa: 0.0,
    coolers: true,
    lean: ("industrial_lean_oil", T_H),
    by_mass: false,
};

/// What comes in, in mol/s of each substance, and the substances themselves. The reabsorber knows the lean oil's cuts besides.
struct Feeds {
    oils: Hydrocarbons,
    wide: Hydrocarbons,
    gas: Vec<f64>,
    gasoline: Vec<f64>,
    lean: Vec<f64>,
}

struct Outcome {
    choice: Choice,
    feeds: Feeds,
    run: Run,
    /// FrankenSim's equation takes 64 substances at most. Finer cuts make more in this tower.
    reabsorber: Result<Settled, ColumnError>,
}

fn sum(list: &[f64]) -> f64 {
    list.iter().sum()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn rms(misses: &[f64]) -> f64 {
    (dot(misses, misses) / misses.len() as f64).sqrt()
}

/// An oil's cuts, and each one's part of its mass.
fn oil(name: &str, choice: Choice) -> (Vec<Cut>, Vec<f64>) {
    let curve = SHARES.map(|share| {
        [
            f64::from(share) / 100.0,
            PRINTED[format!("{name}_tbp_{share}").as_str()],
        ]
    });
    // The paper names no temperature for its densities. The rule takes 20 °C.
    let density = PRINTED[format!("{name}_density").as_str()];
    let gravity = petroleum::gravity(20.0 + ZERO_C, density).unwrap();
    let (cuts, mass) = petroleum::cuts(name, &curve, gravity, choice.width_k).unwrap();
    if !choice.by_mass {
        return (cuts, mass);
    }
    let volumes: Vec<f64> = mass.iter().zip(&cuts).map(|(m, c)| m / c.gravity).collect();
    let all = sum(&volumes);
    (cuts, volumes.iter().map(|v| v / all).collect())
}

impl Feeds {
    fn new(choice: Choice) -> Self {
        let rows = plant::figures().into_iter().filter(|f| f.case == CASE);
        let (names, shares): (Vec<&str>, Vec<f64>) = rows
            .filter_map(|f| Some((f.quantity.strip_prefix("rich_gas_")?, f.value())))
            .unzip();
        assert_eq!(names.len(), 20);
        assert!((sum(&shares) - 100.0).abs() < 1e-9);
        let ((light, light_mass), (heavy, heavy_mass)) =
            (oil("naphtha", choice), oil("lean_oil", choice));
        let both: Vec<Cut> = light.iter().chain(&heavy).cloned().collect();
        let oils = Hydrocarbons::with_cuts(&names, &light).unwrap();
        let wide = Hydrocarbons::with_cuts(&names, &both).unwrap();
        let (m, n) = (names.len(), names.len() + light.len());
        let kg_s = |name: &str| PRINTED[name] * T_H;
        let kg = wide.kg_mol();
        let gas_mol = kg_s("industrial_rich_gas") / dot(&shares, &kg[..m]);
        let filled = |before: usize, flows: Vec<f64>, all: usize| {
            let mut list = vec![0.0; before];
            list.extend(flows);
            list.resize(all, 0.0);
            list
        };
        let cuts = |mass: &[f64], kg_s: f64, first: usize| -> Vec<f64> {
            let each = mass.iter().zip(&kg[first..]);
            each.map(|(part, kg)| part * kg_s / kg).collect()
        };
        let (lean, to_kg_s) = choice.lean;
        Self {
            gas: filled(0, shares.iter().map(|x| x * gas_mol).collect(), n),
            gasoline: filled(m, cuts(&light_mass, kg_s("industrial_naphtha"), m), n),
            lean: filled(n, cuts(&heavy_mass, PRINTED[lean] * to_kg_s, n), kg.len()),
            oils,
            wide,
        }
    }

    /// Substances with three or four carbon atoms, and those that are heavier.
    fn kinds(&self) -> [Vec<usize>; 2] {
        let of = |wanted: fn(Option<[u16; 5]>) -> bool| {
            let each = self.oils.atoms().enumerate();
            each.filter_map(|(i, atoms)| wanted(atoms).then_some(i))
                .collect()
        };
        [
            of(|atoms| matches!(atoms, Some([3 | 4, ..]))),
            of(|atoms| atoms.is_none_or(|[carbon, ..]| carbon > 4)),
        ]
    }
}

fn pascal(tower: &str, choice: Choice) -> f64 {
    1e6 * PRINTED[format!("{tower}_pressure").as_str()] + choice.gauge_pa
}

fn stages(tower: &str) -> usize {
    PRINTED[format!("{tower}_stages").as_str()] as usize
}

fn kelvin(name: &str) -> f64 {
    PRINTED[name] + ZERO_C
}

/// The plant, with every feed multiplied by `times`.
fn layout<'a>(feeds: &'a Feeds, flows: [&'a [f64]; 2], choice: Choice) -> Plant<'a> {
    let part = |name: &str| PRINTED[name] / 100.0;
    let back = kelvin("stabilized_gasoline_cooled");
    Plant {
        oils: &feeds.oils,
        gas_mol_s: flows[0],
        gasoline_mol_s: flows[1],
        gasoline_k: kelvin("naphtha_temperature"),
        drum_k: choice.drum_c + ZERO_C,
        drum_pa: pascal("absorber", choice),
        absorber: Absorber {
            stages: stages("absorber"),
            pascal: pascal("absorber", choice),
            gasoline_stage: PRINTED["absorber_feed_stage_naphtha"] as usize,
            returns_k: back,
            left: part("absorber_middle_limit"),
            coolers: if choice.coolers {
                vec![(7, back), (13, back)]
            } else {
                vec![]
            },
        },
        desorber: Desorber {
            stages: stages("desorber"),
            pascal: pascal("desorber", choice),
            left: part("desorber_light_limit"),
        },
        stabilizer: Stabilizer {
            stages: stages("stabilizer"),
            pascal: pascal("stabilizer", choice),
            feed_stage: PRINTED["stabilizer_feed_stage"] as usize,
            over: part("stabilizer_heavy_limit"),
            left: part("stabilizer_middle_limit"),
        },
    }
}

/// The absorber's gas in the reabsorber, and the states in which gas and oil get there.
fn washed(feeds: &Feeds, run: &Run, lean: &[f64], choice: Choice) -> Result<Settled, ColumnError> {
    let mut gas = run.gas.clone();
    gas.resize(lean.len(), 0.0);
    let p = pascal("reabsorber", choice);
    let states = [
        [run.absorber.kelvin[0], pascal("absorber", choice)],
        [kelvin("lean_oil_temperature"), p],
    ];
    reabsorb(
        &feeds.wide,
        [&gas, lean],
        states,
        &vec![p; stages("reabsorber")],
    )
}

fn outcome(choice: Choice) -> Outcome {
    let feeds = Feeds::new(choice);
    let run = layout(&feeds, [&feeds.gas, &feeds.gasoline], choice)
        .run()
        .unwrap();
    let reabsorber = washed(&feeds, &run, &feeds.lean, choice);
    Outcome {
        choice,
        feeds,
        run,
        reabsorber,
    }
}

static PLANT: LazyLock<Outcome> = LazyLock::new(|| outcome(FORECAST));

type Numbers = HashMap<String, f64>;

impl Outcome {
    /// Eight temperatures in °C, four products in t/h, and what is told beside them, under the names of the second calculation's table.
    fn numbers(&self) -> Numbers {
        let (run, feeds) = (&self.run, &self.feeds);
        let washed = self.reabsorber.as_ref().ok();
        let towers = [
            Some(&run.absorber),
            washed,
            Some(&run.desorber),
            Some(&run.stabilizer),
        ];
        let mut found = Numbers::new();
        for (name, tower) in TOWERS.iter().zip(towers) {
            let Some(tower) = tower else { continue };
            // The stabilizer's top is the vapor under its condenser.
            let top = usize::from(*name == "stabilizer");
            let last = tower.kelvin.len() - 1;
            found.insert(format!("{name}_top"), tower.kelvin[top] - ZERO_C);
            found.insert(format!("{name}_bottom"), tower.kelvin[last] - ZERO_C);
        }
        let t_h = |moles: &[f64], oils: &Hydrocarbons| 3.6 * dot(moles, oils.kg_mol());
        let [middle, heavy] = feeds.kinds();
        let gases = self.feeds.gas.iter().filter(|n| **n > 0.0).count();
        let of = |moles: &[f64], wanted: &dyn Fn(usize) -> bool| {
            let part: f64 = (0..moles.len())
                .filter(|i| wanted(*i))
                .map(|i| moles[i])
                .sum();
            100.0 * part / sum(moles)
        };
        let light: Vec<usize> = feeds
            .oils
            .atoms()
            .enumerate()
            .filter_map(|(i, atoms)| match atoms {
                Some([1 | 2, hydrogen, 0, 0, 0]) if hydrogen > 0 => Some(i),
                _ => None,
            })
            .collect();
        let megawatts = |w: f64| w / 1e6;
        let last = |tower: &Settled| tower.given_w[tower.given_w.len() - 1];
        let mut put = |name: &str, value: f64| found.insert(name.to_owned(), value);
        if let Some(tower) = washed {
            let dry = &tower.vapor[0];
            put("dry_gas", t_h(dry, &feeds.wide));
            put("rich_oil", t_h(tower.bottoms(), &feeds.wide));
            put(
                "middle_and_heavy_in_dry_gas",
                of(dry, &|i| {
                    i < gases && (middle.contains(&i) || heavy.contains(&i))
                }),
            );
        }
        put("lpg", t_h(&run.lpg, &feeds.oils));
        put("gasoline", t_h(&run.gasoline, &feeds.oils));
        put(
            "gasoline_that_goes_round",
            t_h(&run.returns_mol_s, &feeds.oils),
        );
        put("reflux_ratio", run.stabilizer.open[0]);
        put("desorber_reboiler", megawatts(last(&run.desorber)));
        put("stabilizer_reboiler", megawatts(last(&run.stabilizer)));
        put(
            "stabilizer_condenser",
            megawatts(-run.stabilizer.given_w[0]),
        );
        put(
            "stabilizer_condenser_temperature",
            run.stabilizer.kelvin[0] - ZERO_C,
        );
        put("stabilizer_feed_temperature", run.feed_k - ZERO_C);
        put("light_in_lpg", of(&run.lpg, &|i| light.contains(&i)));
        for (i, w) in run.absorber.cooled_w.iter().enumerate() {
            put(&format!("side_cooler_{}", i + 1), megawatts(*w));
        }
        found
    }

    /// The rule's rival: towers without a column, and the sharp cut.
    fn rival(&self) -> Numbers {
        let feeds = &self.feeds;
        let all: Vec<f64> = feeds
            .gas
            .iter()
            .zip(&feeds.gasoline)
            .map(|(a, b)| a + b)
            .collect();
        let [middle, heavy] = feeds.kinds();
        let only = |wanted: &dyn Fn(usize) -> bool| -> Vec<f64> {
            let each = all.iter().enumerate();
            each.map(|(i, n)| if wanted(i) { *n } else { 0.0 })
                .collect()
        };
        let lpg = only(&|i| middle.contains(&i));
        let gasoline = only(&|i| heavy.contains(&i));
        let gas = only(&|i| !middle.contains(&i) && !heavy.contains(&i));
        let at = |tower: &str| pascal(tower, self.choice);
        let boils = |tower: &str, moles: &[f64]| feeds.oils.boils(at(tower), moles).unwrap().0;
        let together: Vec<f64> = lpg.iter().zip(&gasoline).map(|(a, b)| a + b).collect();
        let back = PRINTED["stabilized_gasoline_cooled"];
        let washes = back.max(PRINTED["naphtha_temperature"]);
        let t_h = |moles: &[f64]| 3.6 * dot(moles, feeds.oils.kg_mol());
        let dew = feeds.oils.condenses(at("stabilizer"), &lpg).unwrap().0;
        Numbers::from(
            [
                ("absorber_top", washes),
                ("absorber_bottom", self.choice.drum_c),
                ("reabsorber_top", PRINTED["lean_oil_temperature"]),
                ("reabsorber_bottom", washes),
                ("desorber_top", self.choice.drum_c),
                ("desorber_bottom", boils("desorber", &together) - ZERO_C),
                ("stabilizer_top", dew - ZERO_C),
                ("stabilizer_bottom", boils("stabilizer", &gasoline) - ZERO_C),
                ("dry_gas", t_h(&gas)),
                ("lpg", t_h(&lpg)),
                ("gasoline", t_h(&gasoline)),
                ("rich_oil", PRINTED["industrial_lean_oil"]),
            ]
            .map(|(name, value)| (name.to_owned(), value)),
        )
    }
}

fn ends() -> Vec<String> {
    let each = TOWERS.iter();
    each.flat_map(|t| ["top", "bottom"].map(|end| format!("{t}_{end}")))
        .collect()
}

/// By how much the numbers miss a column of Table 4: eight temperatures in K, and four products in t/h.
fn misses(found: &Numbers, column: &str) -> [Vec<f64>; 2] {
    let miss = |name: &str| found[name] - PRINTED[format!("{column}_{name}").as_str()];
    [
        ends().iter().map(|name| miss(name)).collect(),
        PRODUCTS.iter().map(|name| miss(name)).collect(),
    ]
}

/// The columns of the second calculation's table.
fn reference() -> HashMap<&'static str, Numbers> {
    let text = include_str!("../../../tests/fixtures/plant/gas_plant_reference.tsv");
    let mut lines = text.lines().map(|l| l.split('\t').collect::<Vec<_>>());
    let head = lines.next().unwrap();
    let mut columns: HashMap<&str, Numbers> =
        head[1..].iter().map(|c| (*c, Numbers::new())).collect();
    for cells in lines {
        for (column, cell) in head[1..].iter().zip(&cells[1..]) {
            if let Ok(value) = cell.parse() {
                let into = columns.get_mut(column).unwrap();
                into.insert(cells[0].to_owned(), value);
            }
        }
    }
    columns
}

/// The largest difference between two sets of numbers: temperatures in K, and all others as parts of the reference.
fn apart(found: &Numbers, there: &Numbers) -> [f64; 2] {
    let mut most = [0.0_f64; 2];
    for (name, number) in found {
        let value = there[name];
        let gap = (number - value).abs();
        let kelvin = ["_top", "_bottom", "_temperature"]
            .iter()
            .any(|end| name.ends_with(end));
        let i = usize::from(!kelvin);
        most[i] = most[i].max(if kelvin { gap } else { gap / value.abs() });
    }
    most
}

#[test]
fn the_forecast_fails_on_the_temperatures_and_holds_on_the_products() {
    let (ours, rival) = (PLANT.numbers(), PLANT.rival());
    let [kelvin, tonnes] = misses(&ours, "industrial");
    let [rival_kelvin, rival_tonnes] = misses(&rival, "industrial");
    let names = ends();
    let each = names.iter().map(String::as_str).chain(PRODUCTS);
    for (name, miss) in each.zip(kelvin.iter().chain(&tonnes)) {
        println!(
            "number {name} forl {:.2} rival {:.2} plant {} miss {miss:+.2}",
            ours[name],
            rival[name],
            PRINTED[format!("industrial_{name}").as_str()],
        );
    }
    let fed = FEEDS.map(|name| PRINTED[format!("industrial_{name}").as_str()]);
    let allowed = ALLOWED[1] * sum(&fed);
    let (kelvin, tonnes) = (rms(&kelvin), rms(&tonnes));
    let (rival_kelvin, rival_tonnes) = (rms(&rival_kelvin), rms(&rival_tonnes));
    println!(
        "verdict temperatures miss {kelvin:.2} allowed {}",
        ALLOWED[0]
    );
    println!("verdict temperatures-rival forl {kelvin:.2} without-a-column {rival_kelvin:.2}");
    println!("verdict products miss {tonnes:.2} allowed {allowed:.3} sharp-cut {rival_tonnes:.2}");
    // Judgments 1 and 2 fail, and 3 holds: level 1.
    assert!(kelvin > ALLOWED[0] && kelvin > rival_kelvin);
    assert!(tonnes < allowed && tonnes < rival_tonnes);

    // The plant's own flows do not close, by the loss that the paper prints.
    let made = PRODUCTS.map(|name| PRINTED[format!("industrial_{name}").as_str()]);
    let loss = sum(&fed) - sum(&made);
    println!("number plant's own flows lack {loss:.3} t/h");
    assert!((loss - PRINTED["industrial_loss"]).abs() < 1e-9);

    // The desorber's bottom alone makes most of the miss. Without it FORL stays behind its rival too.
    let without = |found: &Numbers| {
        let [mut list, _] = misses(found, "industrial");
        list.remove(names.iter().position(|n| n == "desorber_bottom").unwrap());
        rms(&list)
    };
    let (ours_without, rival_without) = (without(&ours), without(&rival));
    println!(
        "number without the desorber's bottom forl {ours_without:.2} rival {rival_without:.2}"
    );
    assert!(ours_without > ALLOWED[0] && ours_without > rival_without);

    // The authors' simulation, which judges nothing.
    let [kelvin, tonnes] = misses(&ours, "simulated");
    println!(
        "number against the authors' simulation {:.2} K {:.2} t/h",
        rms(&kelvin),
        rms(&tonnes)
    );
}

/// The paper prints the desorber's bottoms twice, and the two prints exclude each other. That was found after the judgment and changes nothing in it.
#[test]
fn the_paper_contradicts_itself_on_the_desorber() {
    let ours = PLANT.numbers()["desorber_bottom"];
    let (table, annex) = (
        PRINTED["industrial_desorber_bottom"],
        PRINTED["annex_desorber_bottoms_temperature"],
    );
    println!("number desorber's bottoms forl {ours:.1} annex {annex} table {table}");
    assert!((ours - annex).abs() < 2.0 && (ours - table).abs() > 60.0);
    // How much of its molecules would have to be ethane and ethylene, in their printed proportion, for that liquid to boil as cold as the table says?
    let (run, oils) = (&PLANT.run, &PLANT.feeds.oils);
    let names: Vec<&str> = oils.names().collect();
    let place = |name: &str| names.iter().position(|n| *n == name).unwrap();
    let light = ["ethane", "ethylene"].map(|name| {
        let printed = PRINTED[format!("annex_desorber_bottoms_{name}").as_str()];
        (place(name), printed)
    });
    let whole = sum(&light.map(|(_, printed)| printed));
    let with = |part: f64| {
        let mut moles = run.desorber.bottoms().to_vec();
        light.iter().for_each(|(i, _)| moles[*i] = 0.0);
        let rest = sum(&moles);
        for (i, printed) in light {
            moles[i] = rest * part / (1.0 - part) * printed / whole;
        }
        let p = pascal("desorber", FORECAST);
        oils.boils(p, &moles).unwrap().0 - ZERO_C
    };
    let (mut low, mut high) = (0.0, 0.5);
    for _ in 0..40 {
        let middle = f64::midpoint(low, high);
        (low, high) = if with(middle) > table {
            (middle, high)
        } else {
            (low, middle)
        };
    }
    let limit = PRINTED["desorber_light_limit"];
    println!(
        "number to boil at {table} it would hold {:.1} mol% of C2, allowed {limit}",
        100.0 * low
    );
    assert!(100.0 * low > 20.0 * limit);
}

#[test]
fn the_second_calculation_agrees_and_so_does_each_other_choice() {
    let reference = reference();
    let own = apart(&PLANT.numbers(), &reference["forecast"]);
    let rival = apart(&PLANT.rival(), &reference["rival"]);
    println!(
        "verdict second-calculation {:.1e} K and {:.1e} of a flow, allowed {} and {}",
        own[0], own[1], SECOND[0], SECOND[1]
    );
    for gaps in [own, rival] {
        assert!(gaps[0] < SECOND[0] && gaps[1] < SECOND[1], "{gaps:?}");
    }
    let whole = reference["forecast"].len();
    assert_eq!(PLANT.numbers().len(), whole);
    assert_eq!(PLANT.rival().len(), reference["rival"].len());
    // What the rule wants told. Riazi and Daubert's critical data and the coefficients between hydrocarbons are in the second calculation alone.
    let table_2 = ("lean_oil_flow", 1.0 / 3_600.0);
    let ways = [
        (
            "drum_35",
            Choice {
                drum_c: 35.0,
                ..FORECAST
            },
        ),
        (
            "drum_45",
            Choice {
                drum_c: 45.0,
                ..FORECAST
            },
        ),
        (
            "cuts_6",
            Choice {
                width_k: 6.0,
                ..FORECAST
            },
        ),
        (
            "gauge",
            Choice {
                gauge_pa: ATMOSPHERE,
                ..FORECAST
            },
        ),
        (
            "no_coolers",
            Choice {
                coolers: false,
                ..FORECAST
            },
        ),
        (
            "lean_oil_of_table_2",
            Choice {
                lean: table_2,
                ..FORECAST
            },
        ),
        (
            "by_mass",
            Choice {
                by_mass: true,
                ..FORECAST
            },
        ),
    ];
    assert_eq!(reference.len(), ways.len() + 4);
    let all = ways.map(|(name, choice)| {
        let there = &reference[name];
        (name, std::thread::spawn(move || outcome(choice)), there)
    });
    for (name, found, there) in all {
        let outcome = found.join().unwrap();
        let found = outcome.numbers();
        let gaps = apart(&found, there);
        println!(
            "number {name} second calculation {:.1e} K and {:.1e} of a flow, {} numbers",
            gaps[0],
            gaps[1],
            found.len()
        );
        assert!(
            gaps[0] < SECOND[0] && gaps[1] < SECOND[1],
            "{name} {gaps:?}"
        );
        // Without coolers their two heats are missing, and of the finest cuts there are too many for the reabsorber: two temperatures and three numbers
        // of its products.
        let missing = match name {
            "no_coolers" => 2,
            "cuts_6" => 5,
            _ => 0,
        };
        assert_eq!(found.len() + missing, whole, "{name}");
        assert_eq!(outcome.reabsorber.is_err(), name == "cuts_6");
        if let Err(error) = &outcome.reabsorber {
            println!("number {name} in the reabsorber: {error}");
            assert_eq!(error.refusal_code(), Some(106));
            continue;
        }
        let [kelvin, tonnes] = misses(&found, "industrial");
        println!(
            "number {name} misses {:.2} K {:.2} t/h",
            rms(&kelvin),
            rms(&tonnes)
        );
        // No choice saves the temperatures.
        assert!(rms(&kelvin) > ALLOWED[0]);
    }
}

/// Heat of a flow above the ideal gases at 25 °C, W.
fn watts(oils: &Hydrocarbons, moles: &[f64], kelvin: f64, pascal: f64, side: Side) -> f64 {
    let mol_s = sum(moles);
    if mol_s == 0.0 {
        return 0.0;
    }
    let shares: Vec<f64> = moles.iter().map(|n| n / mol_s).collect();
    mol_s * oils.phase(kelvin, pascal, &shares, side).unwrap().j_mol
}

/// What a tower lacks in its books, as a part of all heat that enters it.
fn heat_gap(oils: &Hydrocarbons, tower: &Settled, p: f64, fed_w: &[f64]) -> f64 {
    let last = tower.kelvin.len() - 1;
    let drawn = tower.drawn();
    let (top, bottom) = (tower.kelvin[0], tower.kelvin[last]);
    let out = watts(oils, &tower.vapor[0], top, p, Side::Vapor)
        + watts(oils, &drawn, top, p, Side::Liquid)
        + watts(oils, tower.bottoms(), bottom, p, Side::Liquid);
    let (given, cooled) = (sum(&tower.given_w), sum(&tower.cooled_w));
    let enters: f64 = fed_w.iter().map(|w| w.abs()).sum::<f64>()
        + tower.given_w.iter().filter(|w| **w > 0.0).sum::<f64>();
    (sum(fed_w) + given - cooled - out).abs() / enters
}

#[test]
fn the_books_close_over_the_plant_and_each_tower() {
    let Outcome {
        feeds,
        run,
        reabsorber,
        ..
    } = &*PLANT;
    let reabsorber = reabsorber.as_ref().unwrap();
    let all = sum(&feeds.gas) + sum(&feeds.gasoline) + sum(&feeds.lean);
    let wide = |moles: &[f64], i: usize| moles.get(i).copied().unwrap_or(0.0);
    let gap = (0..feeds.lean.len()).map(|i| {
        let enters = wide(&feeds.gas, i) + wide(&feeds.gasoline, i) + feeds.lean[i];
        let leaves = reabsorber.vapor[0][i]
            + reabsorber.bottoms()[i]
            + wide(&run.lpg, i)
            + wide(&run.gasoline, i);
        (enters - leaves).abs() / all
    });
    let gap = gap.fold(0.0, f64::max);

    let oils = &feeds.oils;
    let split = |oils: &Hydrocarbons, moles: &[f64], kelvin: f64, pascal: f64| {
        sum(moles) * oils.split(kelvin, pascal, moles).unwrap().j_mol
    };
    let [a, d, b, r] =
        ["absorber", "desorber", "stabilizer", "reabsorber"].map(|tower| pascal(tower, FORECAST));
    let met = sum(&run.drum_mol_s);
    let part =
        |shares: &[f64], moles: f64| -> Vec<f64> { shares.iter().map(|x| x * moles).collect() };
    let up = part(&run.drum.vapor_shares, met * run.drum.vapor);
    let down = part(&run.drum.liquid_shares, met * (1.0 - run.drum.vapor));
    let drum_k = FORECAST.drum_c + ZERO_C;
    let mut gas = run.gas.clone();
    gas.resize(feeds.lean.len(), 0.0);
    let towers = [
        heat_gap(
            oils,
            &run.absorber,
            a,
            &[
                split(
                    oils,
                    &run.returns_mol_s,
                    kelvin("stabilized_gasoline_cooled"),
                    a,
                ),
                split(oils, &feeds.gasoline, kelvin("naphtha_temperature"), a),
                watts(oils, &up, drum_k, a, Side::Vapor),
            ],
        ),
        heat_gap(
            oils,
            &run.desorber,
            d,
            &[watts(oils, &down, drum_k, a, Side::Liquid)],
        ),
        heat_gap(
            oils,
            &run.stabilizer,
            b,
            &[watts(
                oils,
                run.desorber.bottoms(),
                run.feed_k,
                b,
                Side::Liquid,
            )],
        ),
        heat_gap(
            &feeds.wide,
            reabsorber,
            r,
            &[
                split(&feeds.wide, &feeds.lean, kelvin("lean_oil_temperature"), r),
                split(&feeds.wide, &gas, run.absorber.kelvin[0], a),
            ],
        ),
    ];
    println!(
        "verdict books substance {gap:.1e} of the feeds, allowed {:.0e}",
        BOOKS[0]
    );
    println!(
        "verdict books-heat absorber {:.1e} desorber {:.1e} stabilizer {:.1e} reabsorber {:.1e}, allowed {:.0e}",
        towers[0], towers[1], towers[2], towers[3], BOOKS[1]
    );
    assert!(gap < BOOKS[0]);
    assert!(towers.iter().all(|gap| *gap < BOOKS[1]), "{towers:?}");

    // Nothing runs backwards, and what each product may hold is what it holds.
    let settled = [&run.absorber, &run.desorber, &run.stabilizer, reabsorber];
    let flows = settled.iter().flat_map(|t| t.liquid.iter().chain(&t.vapor));
    assert!(flows.flatten().all(|n| *n >= 0.0));
    let [middle, heavy] = feeds.kinds();
    let held = |moles: &[f64], list: &[usize]| {
        list.iter().map(|i| moles[*i]).sum::<f64>() / sum(moles) * 100.0
    };
    for (found, limit) in [
        (held(&run.gas, &middle), "absorber_middle_limit"),
        (held(&run.lpg, &heavy), "stabilizer_heavy_limit"),
        (held(&run.gasoline, &middle), "stabilizer_middle_limit"),
    ] {
        assert!(
            (found / PRINTED[limit] - 1.0).abs() < 1e-8,
            "{limit} {found}"
        );
    }
}

#[test]
fn twice_the_feeds_make_twice_every_flow_at_the_same_temperatures() {
    let feeds = &PLANT.feeds;
    let twice = |list: &[f64]| list.iter().map(|n| 2.0 * n).collect::<Vec<_>>();
    let (gas, gasoline) = (twice(&feeds.gas), twice(&feeds.gasoline));
    let double = layout(feeds, [&gas, &gasoline], FORECAST).run().unwrap();
    let one = &PLANT.run;
    let warmer = [
        (&double.absorber, &one.absorber),
        (&double.desorber, &one.desorber),
        (&double.stabilizer, &one.stabilizer),
    ]
    .into_iter()
    .flat_map(|(a, b)| a.kelvin.iter().zip(&b.kelvin))
    .fold(0.0_f64, |most, (a, b)| most.max((a - b).abs()));
    let all = sum(&feeds.gas) + sum(&feeds.gasoline);
    let more = [
        (&double.gas, &one.gas),
        (&double.lpg, &one.lpg),
        (&double.gasoline, &one.gasoline),
        (&double.returns_mol_s, &one.returns_mol_s),
    ]
    .into_iter()
    .flat_map(|(a, b)| a.iter().zip(b))
    .fold(0.0_f64, |most, (a, b)| most.max((a / 2.0 - b).abs() / all));
    println!("number twice the feeds {warmer:.1e} K {more:.1e} of the feeds");
    // The loop itself ends at 1e-9 of the feeds.
    assert!(warmer < 1e-6 && more < 1e-9);
}

/// A tower with nothing but two feeds, and the same tower with a side cooler.
#[test]
fn a_side_cooler_takes_the_heat_that_its_liquid_loses() {
    let Outcome { feeds, run, .. } = &*PLANT;
    let oils = &feeds.oils;
    let p = pascal("absorber", FORECAST);
    let rows = 8;
    let pressures = vec![p; rows];
    let fed = |row: usize, moles: &[f64], kelvin: f64| {
        Feed::new(row, sum(moles), &oils.split(kelvin, p, moles).unwrap())
    };
    let met = sum(&run.drum_mol_s) * run.drum.vapor;
    let up: Vec<f64> = run.drum.vapor_shares.iter().map(|x| x * met).collect();
    let column = |coolers: Vec<(usize, f64)>| Column {
        oils,
        pascal: &pressures,
        feeds: vec![
            fed(0, &run.returns_mol_s, 313.15),
            fed(rows - 1, &up, 313.15),
        ],
        part: vec![1.0; rows],
        condenser: None,
        reboiler: None,
        coolers,
        open: vec![],
    };
    let start = || Start {
        kelvin: vec![318.0; rows],
        vapor_mol_s: vec![0.8 * met; rows],
        open: vec![],
        shares: None,
    };
    let (plain, cold) = (column(vec![]), column(vec![(3, 305.0)]));
    let (warm, cooled) = (
        plain.run(start(), 1e-10).unwrap(),
        cold.run(start(), 1e-10).unwrap(),
    );
    let fed_w = plain.feeds.iter().map(|f| f.watts).collect::<Vec<_>>();
    // No condenser, no reboiler: no row asks for heat, and the books close with the cooler's.
    for (tower, coolers) in [(&warm, 0), (&cooled, 1)] {
        assert_eq!(tower.cooled_w.len(), coolers);
        let most = tower.given_w.iter().fold(0.0_f64, |m, w| m.max(w.abs()));
        let gap = heat_gap(oils, tower, p, &fed_w);
        println!(
            "number a tower with {coolers} coolers lacks {most:.1e} W on a row and {gap:.1e} of its heat"
        );
        assert!(most < 1e-3 && gap < BOOKS[1]);
    }
    let takes = watts(oils, &cooled.liquid[3], cooled.kelvin[3], p, Side::Liquid)
        - watts(oils, &cooled.liquid[3], 305.0, p, Side::Liquid);
    assert!(takes > 0.0 && (cooled.cooled_w[0] / takes - 1.0).abs() < 1e-9);
    // A colder wash keeps more propylene out of the gas.
    let propylene = oils.names().position(|n| n == "propylene").unwrap();
    println!(
        "number side cooler {:.3} MW, propylene in the gas {:.1} to {:.1} mol/s",
        cooled.cooled_w[0] / 1e6,
        warm.vapor[0][propylene],
        cooled.vapor[0][propylene]
    );
    assert!(cooled.vapor[0][propylene] < warm.vapor[0][propylene]);
}

#[test]
fn what_no_gas_plant_can_do_is_refused() {
    let feeds = &PLANT.feeds;
    let sound = || layout(feeds, [&feeds.gas, &feeds.gasoline], FORECAST);
    let refused = |plant: Plant| {
        let error = plant.run().unwrap_err();
        (error.refusal_code().unwrap(), error)
    };
    // Parts that do not exist.
    let mut plant = sound();
    plant.stabilizer.feed_stage = 21;
    assert_eq!(refused(plant), (110, ColumnError::InvalidOperation));
    let mut plant = sound();
    plant.absorber.coolers = vec![(20, 313.15)];
    assert_eq!(refused(plant), (110, ColumnError::InvalidOperation));
    let mut plant = sound();
    plant.gas_mol_s = &feeds.gas[1..];
    assert_eq!(refused(plant), (110, ColumnError::InvalidOperation));
    // A product that may hold all or nothing of something.
    let mut plant = sound();
    plant.stabilizer.over = 1.0;
    assert_eq!(refused(plant), (110, ColumnError::InvalidOperation));
    // A drum so hot that nothing stays liquid.
    let mut plant = sound();
    plant.drum_k = 480.0;
    let (code, error) = refused(plant);
    println!("number a drum of 480 K is refused with {code}: {error}");
    assert_eq!(code, 106);
    // Two stages cannot keep propylene and butanes out of the gas, however much gasoline goes round.
    let mut plant = sound();
    plant.absorber = Absorber {
        stages: 2,
        gasoline_stage: 2,
        left: 1e-6,
        coolers: vec![],
        ..plant.absorber
    };
    let (code, error) = refused(plant);
    println!("number a limit out of reach is refused with {code}: {error}");
    assert_eq!((code, error), (107, ColumnError::NotSettled));

    // The same of a single tower: a condenser that is to leave more vapor than comes in, and one asked for reflux where there is no condenser.
    let oils = &feeds.oils;
    let p = pascal("stabilizer", FORECAST);
    let pressures = [p; 5];
    let bottoms = PLANT.run.desorber.bottoms();
    let split = oils.split(380.0, p, bottoms).unwrap();
    let column = |condenser, open| Column {
        oils,
        pascal: &pressures,
        feeds: vec![Feed::new(2, sum(bottoms), &split)],
        part: vec![1.0; 5],
        condenser,
        reboiler: None,
        coolers: vec![],
        open,
    };
    let start = |open: Vec<f64>| Start {
        kelvin: vec![380.0; 5],
        vapor_mol_s: vec![sum(bottoms) / 2.0; 5],
        open,
        shares: None,
    };
    let fed_kg = dot(bottoms, oils.kg_mol());
    let greedy = column(Some((Cold::Leaves(2.0 * fed_kg), 0.5)), vec![]);
    assert_eq!(
        greedy.run(start(vec![]), 1e-9),
        Err(ColumnError::InvalidOperation)
    );
    let without = column(None, vec![(Open::Reflux, Limit::InBottoms(&[0], 0.1))]);
    assert_eq!(
        without.run(start(vec![1.0]), 1e-9),
        Err(ColumnError::InvalidOperation)
    );
}
