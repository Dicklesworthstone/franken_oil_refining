//! A catalytic cracker whose coke follows from its own heat balance, and that cracker as a unit of the refinery from crude (RC-33.60).
//!
//! The rule was stamped by two outside authorities before anything was calculated, and so was the judgment of its first four parts. Heats of formation alone
//! fail: they ask for too little coke in 35 dated runs. With one number fitted to those runs the balance follows them and foretells a second plant's coke.
//!
//! `scripts/plant/cracker_unit_reference.py` is the second calculation. Lines that begin with `number` (case, quantity, FORL, measured, second calculation,
//! allowed difference to it) or `verdict` go into the log of `scripts/e2e/rc_33_cracker_unit.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_refinery.rs"]
mod site;

use forl_balance::closure::StepMaterials;
use forl_flowsheet::coker::{Elements, GasPart};
use forl_flowsheet::cracker::heat::{
    Air, Balance, Cracking, GRAVITY, MOLECULES, MORE_J_KG, molecules,
};
use forl_flowsheet::cracker::kernel::{
    CrackerKernel, CrackerOperation, CrackerRun, GASOLINE_GRAVITY, Makes,
};
use forl_flowsheet::cracker::{COKE_HYDROGEN, NITROGEN_IN_COKE, SULFUR};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{
    ComponentIx, FlowEnthalpyPort, MaterialAmount, MolecularModel, ProcessStream, StreamInventory,
    TraceAccount, UnitKernel,
};
use forl_thermo_bridge::naphtha::LUMPS;
use forl_thermo_bridge::records::{bound_in_fuel, liquid};
use forl_unitops::crude::cuts;
use forl_unitops::fcc::{DH_C_TO_CO2_MJ_KG, DH_H_TO_H2O_MJ_KG, FccL1Card};
use site::refinery::plant::figures;
use site::refinery::{Basis, CO2, H2, N2, O2, SO2, WATER, kmol};
use site::{Towers, crudes, heavy, tonnes};
use std::collections::BTreeMap;
use std::sync::{LazyLock, OnceLock};

const SECOND: &str = include_str!("../../../tests/fixtures/plant/cracker_unit_reference.tsv");
const RUNS: &str = include_str!("../../../tests/fixtures/plant/cracker_runs.tsv");
const GRAMS: Elements = [12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942];
/// Atomic numbers in the same order.
const NUMBERS: [usize; 7] = [6, 1, 16, 7, 8, 28, 23];
/// The second plant's names, in the order of [`MOLECULES`].
const NAMES: [&str; 12] = [
    "h2", "c1", "c2", "c2=", "c3", "c3=", "nc4", "ic4", "ic4=", "c2-c4=", "t2-c4=", "c5=",
];
/// What came over with the catalyst from its regenerator, g/mol.
const STRANGERS: [(&str, f64); 3] = [("n2", 28.0134), ("co", 28.0101), ("co2", 44.0095)];
/// What the rule allows, in 100 of the printed value as a root mean square.
const HEAT_ALLOWED: f64 = 15.0;
const COKE_ALLOWED: f64 = 10.0;
const FOLLOWS_ALLOWED: f64 = 5.0;
const SECOND_ALLOWED: f64 = 10.0;
/// What the two calculations may differ by: wt% of coke, kJ/kg, and in 100 of a stream.
const COKE_APART: f64 = 0.005;
const HEAT_APART: f64 = 2.0;
const STREAM_APART: f64 = 0.01;
const ZERO_K: f64 = 273.15;

type Numbers = BTreeMap<(String, String), f64>;

/// The printed numbers of the crackers. The table is read once.
fn said(case: &str, quantity: &str) -> f64 {
    static ALL: LazyLock<Numbers> = LazyLock::new(|| {
        let wanted = ["pashikanti", "burgas-2022", "ali-rohani", "han-chung"];
        let of = |case: &str| case.strip_prefix("cracker/").map(str::to_owned);
        let rows = figures().into_iter().filter_map(|f| Some((of(f.case)?, f)));
        let rows = rows.filter(|(case, _)| wanted.iter().any(|w| case.starts_with(w)));
        let rows = rows.filter(|(_, f)| f.printed.starts_with(|c: char| c.is_ascii_digit()));
        rows.map(|(case, f)| ((case, f.quantity.to_owned()), f.value()))
            .collect()
    });
    let found = ALL.get(&(case.to_owned(), quantity.to_owned()));
    *found.unwrap_or_else(|| panic!("no figure {case} {quantity}"))
}

type Run = BTreeMap<&'static str, f64>;

/// The 35 dated runs of Burgas.
fn runs() -> &'static [Run] {
    static ALL: LazyLock<Vec<Run>> = LazyLock::new(|| {
        let mut lines = RUNS.lines().map(|line| line.split('\t'));
        let names: Vec<&str> = lines.next().unwrap().collect();
        let row = |cells: std::str::Split<'static, char>| -> Run {
            let named = names.iter().copied().zip(cells);
            let numbers = named.filter(|(name, _)| *name != "date");
            numbers
                .map(|(n, cell)| (n, cell.parse().unwrap()))
                .collect()
        };
        lines.map(row).collect()
    });
    &ALL
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn median(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut all: Vec<f64> = values.into_iter().collect();
    all.sort_by(f64::total_cmp);
    let half = all.len() / 2;
    if all.len() % 2 == 1 {
        all[half]
    } else {
        (all[half - 1] + all[half]) / 2.0
    }
}

/// The median without one of them.
fn others(values: &[f64], left_out: usize) -> f64 {
    let rest = values.iter().enumerate().filter(|(i, _)| *i != left_out);
    median(rest.map(|(_, value)| *value))
}

/// Root mean square of the differences, in 100 of what was printed.
fn miss(found: &[f64], printed: &[f64]) -> f64 {
    let each = found.iter().zip(printed).map(|(a, b)| (a / b - 1.0) * 1e2);
    let squares: Vec<f64> = each.map(|m| m * m).collect();
    mean(&squares).sqrt()
}

fn grams(gas: &GasPart) -> f64 {
    f64::from(gas.carbon) * GRAMS[0] + f64::from(gas.hydrogen) * GRAMS[1]
}

fn balance() -> &'static Balance {
    static ONE: LazyLock<Balance> =
        LazyLock::new(|| Balance::new(&GasData::gri30().unwrap(), GRAMS).unwrap());
    &ONE
}

/// One cracker, for a kilogram of its feed.
#[derive(Clone)]
struct Case {
    all: Cracking<'static>,
    liquids: Vec<(f64, f64)>,
}

impl Case {
    fn with(&self, more_j_kg: f64) -> Cracking<'_> {
        Cracking {
            liquids: &self.liquids,
            more_j_kg,
            ..self.all
        }
    }

    /// Wt% of the feed.
    fn coke(&self, more_j_kg: f64) -> f64 {
        100.0 * balance().coke(&self.with(more_j_kg)).unwrap()
    }

    /// J that a kilogram of the cracked oils must hold beyond the law for that much coke, wt%.
    fn more(&self, coke: f64) -> f64 {
        let open = balance().open_j(&self.with(0.0), coke / 100.0).unwrap();
        -open / self.liquids.iter().map(|oil| oil.0).sum::<f64>()
    }

    /// kJ/kg.
    fn cracking(&self, coke: f64, more_j_kg: f64) -> f64 {
        let warm = 1e3 * said("ali-rohani", "coke_heat_capacity");
        let found = balance().cracking_j(&self.with(more_j_kg), coke / 100.0, warm);
        found.unwrap() / 1e3
    }

    fn changed(&self, change: impl Fn(&mut Case)) -> Case {
        let mut other = self.clone();
        change(&mut other);
        other
    }

    /// The same weight of gas with some molecules counted as others.
    fn as_others(&self, swaps: &[(usize, usize)]) -> Case {
        self.changed(|case| {
            for &(from, to) in swaps {
                let kmol = std::mem::take(&mut case.all.gases[from]);
                case.all.gases[to] += kmol * grams(&MOLECULES[from].0) / grams(&MOLECULES[to].0);
            }
        })
    }
}

fn steam_and_air() -> [f64; 2] {
    let of = |quantity| said("pashikanti", quantity) + ZERO_K;
    [
        balance().steam_j_kmol(of("steam_temperature")).unwrap(),
        balance().air_j_kmol(of("air_temperature")).unwrap(),
    ]
}

const WATER_G: f64 = 2.0 * 1.008 + 15.999;

fn burgas(run: &Run) -> Case {
    let second = |quantity| said("pashikanti", quantity);
    let of = |quantity: &str| run[quantity] / 100.0;
    let [light, middle, heavy] = [
        "naphtha_gravity",
        "light_cycle_oil_gravity",
        "bottoms_gravity",
    ]
    .map(second);
    let density = ["burgas-2022-09", "burgas-2022-10"].map(|when| said(when, "feed_density"));
    let kilograms = 1e3 * run["feed_t_h"];
    let [steam_j_kmol, air_j_kmol] = steam_and_air();
    Case {
        all: Cracking {
            feed_kg: 1.0,
            feed_gravity: mean(&density),
            feed_k: run["feed_c"] + ZERO_K,
            outlet_k: run["outlet_c"] + ZERO_K,
            flue_k: run["dilute_c"] + ZERO_K,
            gases: molecules(["dry_gas", "c3", "c4"].map(of), GRAMS),
            hydrogen_sulfide: 0.0,
            liquids: &[],
            more_j_kg: 0.0,
            steam: (run["stripping_steam_kg_h"] + run["lift_steam_kg_h"]) / kilograms / WATER_G,
            steam_j_kmol,
            air: Air::Kilomoles(run["air_nm3_h"] / 22.414 / kilograms),
            air_j_kmol,
            coke_hydrogen: run["coke_hydrogen"],
            coke_sulfur: 0.0,
            coke_nitrogen: 0.0,
            lost_j: 0.0,
        },
        liquids: vec![
            (of("naphtha"), light),
            (of("light_cycle_oil"), middle),
            (of("heavy_cycle_oil"), middle),
            (of("slurry"), heavy),
        ],
    }
}

/// kg/h of each molecule of the second plant's three gas streams, and of hydrogen sulfide.
fn second_plants_gas() -> ([f64; 12], f64) {
    let mut made = ([0.0; 12], 0.0);
    let place = |name: &str| {
        let name = if name.ends_with("c5=") { "c5=" } else { name };
        NAMES.iter().position(|n| *n == name)
    };
    let molar = |name: &str| match place(name) {
        Some(i) => grams(&MOLECULES[i].0),
        None if name == "h2s" => 2.0 * GRAMS[1] + GRAMS[2],
        None => STRANGERS.iter().find(|s| s.0 == name).expect(name).1,
    };
    for stream in ["dry_gas_", "sour_gas_", "lpg_"] {
        let of_plant = figures()
            .into_iter()
            .filter(|f| f.case == "cracker/pashikanti");
        let parts = of_plant.filter_map(|f| Some((f.quantity.strip_prefix(stream)?, f.value())));
        let parts: Vec<(&str, f64)> = parts.filter(|(name, _)| *name != "flow").collect();
        let flow = said("pashikanti", &format!("{stream}flow"));
        let whole: f64 = parts.iter().map(|(name, part)| part * molar(name)).sum();
        for (name, part) in parts {
            let kg = flow * part * molar(name) / whole;
            match place(name) {
                Some(i) => made.0[i] += kg,
                None if name == "h2s" => made.1 += kg,
                None => {}
            }
        }
    }
    made
}

fn second_plant() -> Case {
    let of = |quantity: &str| said("pashikanti", quantity);
    let feed = of("feed_flow");
    let (gases, sulfide) = second_plants_gas();
    let [steam_j_kmol, air_j_kmol] = steam_and_air();
    let oils = ["naphtha", "light_cycle_oil", "bottoms"];
    Case {
        all: Cracking {
            feed_kg: 1.0,
            feed_gravity: of("feed_gravity"),
            feed_k: of("feed_temperature") + ZERO_K,
            outlet_k: of("outlet_temperature") + ZERO_K,
            flue_k: of("bed_temperature") + ZERO_K,
            gases: std::array::from_fn(|i| gases[i] / feed / grams(&MOLECULES[i].0)),
            hydrogen_sulfide: sulfide / feed / (2.0 * GRAMS[1] + GRAMS[2]),
            liquids: &[],
            more_j_kg: 0.0,
            steam: (of("riser_steam") + of("stripping_steam")) / feed / WATER_G,
            steam_j_kmol,
            air: Air::Leaves(of("flue_gas_o2") / 100.0),
            air_j_kmol,
            coke_hydrogen: of("authors_coke_hydrogen"),
            coke_sulfur: 0.0,
            coke_nitrogen: 0.0,
            lost_j: 0.0,
        },
        liquids: oils
            .map(|oil| {
                let flow = of(&format!("{oil}_flow"));
                (flow / feed, of(&format!("{oil}_gravity")))
            })
            .to_vec(),
    }
}

/// The published heats of four lumps with the plant's own yields, kJ/kg.
fn lumps(run: &Run) -> f64 {
    let heat = |step: &str| said("han-chung", &format!("gas_oil_to_{step}_heat"));
    let gas = run["dry_gas"] + run["c3"] + run["c4"];
    let each = [
        ("gasoline", run["naphtha"]),
        ("gas", gas),
        ("coke", run["coke"]),
    ];
    each.map(|(step, percent)| heat(step) * percent / 100.0)
        .iter()
        .sum()
}

/// Both plants under one change: the number in kJ/kg, how far the first plant's coke is missed with the others' number, and the second plant's coke.
fn judged(cases: &[Case], second: &Case) -> [f64; 3] {
    let printed: Vec<f64> = runs().iter().map(|run| run["coke"]).collect();
    let more: Vec<f64> = cases
        .iter()
        .zip(&printed)
        .map(|(c, p)| c.more(*p))
        .collect();
    let found = cases.iter().enumerate();
    let found: Vec<f64> = found.map(|(i, c)| c.coke(others(&more, i))).collect();
    let number = median(more);
    [number / 1e3, miss(&found, &printed), second.coke(number)]
}

/// All tests look at one run of the towers and the cracker behind them.
struct Settled {
    basis: &'static Basis,
    towers: &'static Towers<'static>,
    /// Oil, air and steam.
    inlets: [ProcessStream; 3],
    run: CrackerRun,
}

fn settled() -> &'static Settled {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static TOWERS: OnceLock<Towers<'static>> = OnceLock::new();
    static ALL: OnceLock<Settled> = OnceLock::new();
    ALL.get_or_init(|| {
        let basis = BASIS.get_or_init(site::basis);
        let towers = TOWERS.get_or_init(|| site::towers(basis).expect("both towers settle"));
        let gas_oils = [2, 3].map(|i: usize| towers.runs[1].output.outlets[i].inventory.clone());
        let oil = StreamInventory::mix(&basis.layout, &gas_oils).unwrap();
        let oil = basis.stream(
            oil,
            site::refinery::joints::COOLED_K,
            1e5,
            CaloricPhase::Liquid,
        );
        let fed = [1, 2].map(|i| towers.feeds[&site::refinery::port("CRACKER", i)].clone());
        let [air, steam] = fed;
        let inlets = [oil, air, steam];
        let run = towers
            .cracker
            .evaluate_with_report(&basis.layout, &inlets, &[]);
        Settled {
            basis,
            towers,
            run: run.expect("Leona's gas oils can be cracked"),
            inlets,
        }
    })
}

/// The refinery's cracker as a balance for a kilogram of Leona's gas oils, put together from the library's parts, and its coke of carbon and hydrogen, wt%.
fn leonas() -> (Case, f64) {
    let Settled {
        basis,
        towers,
        inlets,
        run,
    } = settled();
    let o = towers.cracker.operation();
    let feed = &inlets[0];
    let part = |i: usize| site::percent(basis, feed, NUMBERS[i], GRAMS[i]) / 100.0;
    let [sulfur, nitrogen, nickel, vanadium] = [2, 3, 5, 6].map(part);
    let gas = o.gas.map(|percent| percent / 100.0);
    let hydrogen_sulfide = SULFUR.hydrogen_sulfide / 100.0 * sulfur / GRAMS[2];
    let burnt = [
        SULFUR.coke / 100.0 * sulfur,
        NITROGEN_IN_COKE / 100.0 * nitrogen,
    ];
    let coke = run.coke_percent / 100.0 - burnt.iter().sum::<f64>();
    let sour = hydrogen_sulfide * (2.0 * GRAMS[1] + GRAMS[2]);
    let liquids =
        1.0 - gas.iter().sum::<f64>() - sour - burnt[0] - burnt[1] - nickel - vanadium - coke;
    let kilograms = 1e3 * tonnes(basis, feed);
    let [steam_j_kmol, air_j_kmol] = steam_and_air();
    let case = Case {
        all: Cracking {
            feed_kg: 1.0,
            feed_gravity: o.feed_gravity,
            feed_k: o.preheat_k,
            outlet_k: o.outlet_k,
            flue_k: o.flue_k,
            gases: molecules(gas, GRAMS),
            hydrogen_sulfide,
            liquids: &[],
            more_j_kg: 0.0,
            steam: kmol(&inlets[2], WATER) / kilograms,
            steam_j_kmol,
            air: Air::Kilomoles((kmol(&inlets[1], O2) + kmol(&inlets[1], N2)) / kilograms),
            air_j_kmol,
            coke_hydrogen: COKE_HYDROGEN,
            coke_sulfur: burnt[0],
            coke_nitrogen: burnt[1],
            lost_j: 0.0,
        },
        liquids: vec![
            (o.gasoline * liquids, GRAVITY[0]),
            ((1.0 - o.gasoline) * liquids, GRAVITY[1]),
        ],
    };
    (case, 100.0 * coke)
}

/// Every number that the second calculation has too.
fn ours() -> &'static Numbers {
    static ALL: LazyLock<Numbers> = LazyLock::new(calculated);
    &ALL
}

fn calculated() -> Numbers {
    let mut all = Numbers::new();
    let mut put = |case: &str, quantity: &str, value: f64| {
        let before = all.insert((case.into(), quantity.into()), value);
        assert_eq!(before, None, "{case} {quantity}");
    };
    let cases: Vec<Case> = runs().iter().map(burgas).collect();
    let printed = |quantity: &str| -> Vec<f64> { runs().iter().map(|r| r[quantity]).collect() };
    let (coke, heat) = (printed("coke"), printed("heat_of_reaction_kj_kg"));
    let more: Vec<f64> = cases.iter().zip(&coke).map(|(c, p)| c.more(*p)).collect();
    let number = median(more.iter().copied());
    let each = |of: &dyn Fn(usize, &Case) -> f64| -> Vec<f64> {
        cases.iter().enumerate().map(|(i, c)| of(i, c)).collect()
    };
    let columns = [
        ("heat_of_cracking", each(&|i, c| c.cracking(coke[i], 0.0))),
        ("coke", each(&|_, c| c.coke(0.0))),
        ("more", each(&|i, _| more[i] / 1e3)),
        ("coke_with_others", each(&|i, c| c.coke(others(&more, i)))),
        (
            "heat_of_cracking_with_more",
            each(&|i, c| c.cracking(coke[i], number)),
        ),
    ];
    for (quantity, column) in &columns {
        for (run, value) in runs().iter().zip(column) {
            put(&format!("run-{}", run["run"]), quantity, *value);
        }
    }
    let four: Vec<f64> = runs().iter().map(lumps).collect();
    let copy = each(&|i, _| others(&coke, i));
    put("miss", "heat_of_cracking", miss(&columns[0].1, &heat));
    put("miss", "heat_of_cracking_lumps", miss(&four, &heat));
    put("miss", "coke", miss(&columns[1].1, &coke));
    put("miss", "coke_copy", miss(&copy, &coke));
    put("miss", "coke_with_others", miss(&columns[3].1, &coke));
    let with_more = &columns[4].1;
    put("miss", "heat_of_cracking_with_more", miss(with_more, &heat));
    put("mean", "heat_of_cracking_with_more", mean(with_more));
    put("mean", "heat_of_cracking", mean(&columns[0].1));
    put("mean", "heat_of_cracking_printed", mean(&heat));
    put("mean", "heat_of_cracking_lumps", mean(&four));
    put("mean", "coke", mean(&columns[1].1));
    put("mean", "coke_printed", mean(&coke));
    put("number", "more", number / 1e3);
    let ends = |pick: fn(f64, f64) -> f64| more.iter().copied().reduce(pick).unwrap() / 1e3;
    put("number", "more_low", ends(f64::min));
    put("number", "more_high", ends(f64::max));

    let second = second_plant();
    let days: Vec<f64> = (1..=6)
        .map(|day| said(&format!("pashikanti-day-{day}"), "coke"))
        .collect();
    let [alone, with] = [0.0, number].map(|more| second.coke(more));
    put("second", "coke_printed", mean(&days));
    put("second", "coke_copy", median(coke.iter().copied()));
    put("second", "coke", alone);
    put("second", "coke_with_more", with);
    put("second", "more", second.more(mean(&days)) / 1e3);
    put("second", "heat_of_cracking", second.cracking(alone, 0.0));
    put(
        "second",
        "heat_of_cracking_with_more",
        second.cracking(with, number),
    );

    // What moves the answer.
    let change = |change: &dyn Fn(&mut Case)| -> Vec<Case> {
        cases.iter().map(|case| case.changed(change)).collect()
    };
    let lost = cases.iter().zip(runs()).map(|(case, run)| {
        // 1.5 MW for each kilogram of the feed.
        case.changed(|c| c.all.lost_j = 1.5e6 * 3.6 / run["feed_t_h"])
    });
    let hotter = |quantity: &str| said("pashikanti", quantity) + ZERO_K + 50.0;
    let air = balance().air_j_kmol(hotter("air_temperature")).unwrap();
    let steam = balance().steam_j_kmol(hotter("steam_temperature")).unwrap();
    let denser = change(&|c| c.liquids.iter_mut().for_each(|oil| oil.1 += 0.05));
    let mut changes = vec![
        ("as-judged", cases.clone(), second.clone()),
        ("1.5-mw-lost", lost.collect(), second.clone()),
        (
            "air-50-k-hotter",
            change(&|c| c.all.air_j_kmol = air),
            second.clone(),
        ),
        (
            "steam-50-k-hotter",
            change(&|c| c.all.steam_j_kmol = steam),
            second.clone(),
        ),
        ("products-0.05-denser", denser, second.clone()),
        (
            "oxygen-instead-of-air",
            change(&|c| c.all.air = second.all.air),
            second.clone(),
        ),
    ];
    // By their places in `MOLECULES`.
    let swaps: [(&str, &[(usize, usize)]); 3] = [
        ("butenes-as-isobutene", &[(9, 8), (10, 8)]),
        (
            "gas-as-paraffins",
            &[(3, 2), (5, 4), (8, 6), (9, 6), (10, 6), (11, 6)],
        ),
        ("gas-as-olefins", &[(2, 3), (4, 5), (6, 8), (7, 8)]),
    ];
    for (name, swaps) in swaps {
        let first = cases.iter().map(|case| case.as_others(swaps)).collect();
        changes.push((name, first, second.as_others(swaps)));
    }
    for (name, first, second) in &changes {
        let found = judged(first, second);
        for (quantity, value) in ["more", "miss", "second_coke"].into_iter().zip(found) {
            put(&format!("if-{name}"), quantity, value);
        }
    }

    // The refinery's own cracker, as the network runs it.
    let Settled {
        basis,
        towers,
        inlets,
        run,
    } = settled();
    let fed = tonnes(basis, &inlets[0]);
    put("leona", "feed", fed);
    put(
        "leona",
        "feed_gravity",
        towers.cracker.operation().feed_gravity,
    );
    put("leona", "coke", run.coke_percent);
    put("leona", "shift", run.shift);
    put(
        "leona",
        "duty",
        run.output.heat_into_unit_j as f64 / 1e6 / fed,
    );
    let (case, coke) = leonas();
    put("leona", "heat_of_cracking", case.cracking(coke, MORE_J_KG));
    let [gas, gasoline, cycle_oils, flue_gas, water, metals] = &run.output.outlets[..] else {
        panic!("a cracker has six outlets");
    };
    for (name, stream) in [
        ("gas", gas),
        ("gasoline", gasoline),
        ("cycle_oils", cycle_oils),
        ("flue_gas", flue_gas),
        ("steam", water),
        ("metals", metals),
        ("air", &inlets[1]),
    ] {
        put("leona", name, 100.0 * tonnes(basis, stream) / fed);
    }
    for (name, ix, grams) in [
        ("CO2", CO2, GRAMS[0] + 2.0 * GRAMS[4]),
        ("H2O", WATER, WATER_G),
        ("SO2", SO2, GRAMS[2] + 2.0 * GRAMS[4]),
        ("N2", N2, 2.0 * GRAMS[3]),
        ("O2", O2, 2.0 * GRAMS[4]),
    ] {
        let part = kmol(flue_gas, ix) * grams / 10.0 / tonnes(basis, flue_gas);
        put("leona", &format!("flue_gas_{name}"), part);
    }
    for (name, stream, elements) in [
        ("gas", gas, 3),
        ("gasoline", gasoline, 4),
        ("cycle_oils", cycle_oils, 4),
    ] {
        for (i, element) in ["C", "H", "S", "N"].into_iter().take(elements).enumerate() {
            let there = site::percent(basis, stream, NUMBERS[i], GRAMS[i]);
            put("leona", &format!("{name}_{element}"), there);
        }
    }
    all
}

fn of(case: &str, quantity: &str) -> f64 {
    ours()[&(case.to_owned(), quantity.to_owned())]
}

/// Streams on which the two calculations of Leona's cracker differ by more than the rule allows, when the second one takes every gas from NASA's file as the
/// rule demands. FORL takes propane from GRI-Mech 3.0, through FrankenSim. With that record in both they agree.
const TOO_FAR: [&str; 2] = ["flue_gas", "air"];

/// Judgment 5. A miss in 100 may differ by what its coke and heats may: 0.005 wt% of about 5, and 2 of about 530 kJ/kg.
#[test]
fn a_second_calculation_finds_the_same() {
    let allowed = |case: &str, quantity: &str| match (case, quantity) {
        ("miss", q) if q.starts_with("heat") => 100.0 * HEAT_APART / 530.0,
        ("miss", _) | (_, "miss") => 100.0 * COKE_APART / 5.0,
        (_, "more" | "more_low" | "more_high" | "duty") => HEAT_APART,
        (_, q) if q.starts_with("heat") => HEAT_APART,
        ("leona", "feed_gravity") => 1e-4,
        (_, q) if q.contains("coke") => COKE_APART,
        ("leona" | "leona-gri", _) => STREAM_APART,
        other => panic!("no limit for {other:?}"),
    };
    let measured = |case: &str, quantity: &str| {
        let run: Option<usize> = case.strip_prefix("run-").map(|n| n.parse().unwrap());
        match (run, quantity) {
            (Some(n), "coke" | "coke_with_others") => Some(runs()[n - 1]["coke"]),
            (Some(n), q) if q.starts_with("heat") => Some(runs()[n - 1]["heat_of_reaction_kj_kg"]),
            (None, "coke" | "coke_with_more" | "second_coke") if !case.starts_with("leona") => {
                let of_second = case != "mean";
                let place = if of_second { "second" } else { "mean" };
                Some(of(place, "coke_printed"))
            }
            _ => None,
        }
    };
    let mut worst = (0.0_f64, String::new());
    let (mut count, mut too_far) = (0, Vec::new());
    for line in SECOND.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let [case, quantity, there] = cells[..] else {
            panic!("{line}");
        };
        let ours = if case == "leona-gri" { "leona" } else { case };
        let (there, here): (f64, f64) = (there.parse().unwrap(), of(ours, quantity));
        let limit = allowed(case, quantity);
        let seen = measured(case, quantity).map_or("-".to_owned(), |m| format!("{m:.6}"));
        println!("number {case} {quantity} {here:.6} {seen} {there:.6} {limit:.6}");
        let apart = (here - there).abs() / limit;
        count += 1;
        if case == "leona" && TOO_FAR.contains(&quantity) {
            assert!(apart > 1.0 && apart < 2.0, "{quantity}: {here} and {there}");
            too_far.push(format!("{quantity} by {:.4}", here - there));
            continue;
        }
        assert!(apart <= 1.0, "{case} {quantity}: {here} and {there}");
        if apart > worst.0 {
            worst = (apart, format!("{case} {quantity}"));
        }
    }
    assert_eq!(count, ours().len() + 8);
    println!(
        "verdict second_calculation fails: {count} numbers, two of them too far apart with NASA's propane: {} in 100 of the oil, allowed {STREAM_APART}; the worst of the others, {}, uses {:.4} of what is allowed",
        too_far.join(", "),
        worst.1,
        worst.0
    );
}

/// Judgment 1.
#[test]
fn heats_of_formation_alone_ask_for_too_little_heat() {
    let [here, four] = ["heat_of_cracking", "heat_of_cracking_lumps"].map(|q| of("miss", q));
    println!(
        "verdict heat_of_cracking fails: off by {here:.1} in 100, allowed {HEAT_ALLOWED}; {:.0} kJ/kg on average where the plant says {:.0}; four published lumps off by {four:.1}",
        of("mean", "heat_of_cracking"),
        of("mean", "heat_of_cracking_printed")
    );
    assert!(here > HEAT_ALLOWED && here < four);
}

/// Judgment 2.
#[test]
fn and_for_too_little_coke() {
    let [here, copy] = ["coke", "coke_copy"].map(|q| of("miss", q));
    println!(
        "verdict coke fails: off by {here:.1} in 100, allowed {COKE_ALLOWED}; {:.2} wt% on average where the plant has {:.2}; a copy of the other runs off by {copy:.1}",
        of("mean", "coke"),
        of("mean", "coke_printed")
    );
    assert!(here > COKE_ALLOWED && copy < here);
}

/// Judgment 3.
#[test]
fn with_one_number_the_balance_follows_the_months() {
    let [here, copy] = ["coke_with_others", "coke_copy"].map(|q| of("miss", q));
    println!(
        "verdict follows holds: off by {here:.2} in 100 with the number of the other runs, allowed {FOLLOWS_ALLOWED}; a copy of the other runs off by {copy:.2}"
    );
    assert!(here <= FOLLOWS_ALLOWED && here < copy);
}

/// Judgment 4.
#[test]
fn and_foretells_a_second_plants_coke() {
    let [printed, here, copy, alone] =
        ["coke_printed", "coke_with_more", "coke_copy", "coke"].map(|q| of("second", q));
    let off = |coke: f64| 100.0 * (coke / printed - 1.0);
    println!(
        "verdict second_plant holds: {here:.2} wt% where it burned {printed:.2}, {:+.1} in 100, allowed {SECOND_ALLOWED}; the first plant's coke {:+.1}, without the number {:+.1}",
        off(here),
        off(copy),
        off(alone)
    );
    assert!(off(here).abs() <= SECOND_ALLOWED);
    assert!(off(here).abs() < off(copy).abs() && off(here).abs() < off(alone).abs());
}

/// Whole tens of kilojoules, for the runs say no more.
#[test]
fn the_library_holds_the_fitted_number_and_the_measured_shares() {
    let number = of("number", "more");
    assert_eq!(MORE_J_KG, 1e3 * (number / 10.0).round() * 10.0, "{number}");
    let (kilograms, _) = second_plants_gas();
    let kmol: Vec<f64> = kilograms
        .iter()
        .zip(&MOLECULES)
        .map(|(kg, part)| kg / grams(&part.0))
        .collect();
    let all: f64 = kmol.iter().sum();
    for ((part, _), kmol) in MOLECULES.iter().zip(&kmol) {
        let there = 100.0 * kmol / all;
        assert!((part.percent - there).abs() < 6e-4, "{part:?} {there}");
    }
    let second = |quantity| said("pashikanti", quantity);
    assert_eq!(
        GRAVITY,
        ["naphtha_gravity", "light_cycle_oil_gravity"].map(second)
    );
    let api = figures()
        .into_iter()
        .find(|f| f.case == "cracker/us-5770046" && f.quantity == "naphtha_api");
    let there = 141.5 / (131.5 + api.unwrap().value());
    assert!((GASOLINE_GRAVITY - there).abs() < 5e-6, "{there}");
}

fn atoms(basis: &Basis, stream: &ProcessStream) -> [i128; 119] {
    let held = stream.inventory.elements(&basis.layout).unwrap();
    assert_eq!(held.ash_ug, 0);
    held.atoms_nmol
}

fn joules(basis: &Basis, stream: &ProcessStream) -> i128 {
    i128::from(stream.flow_enthalpy_on(basis.caloric.reference()).unwrap())
}

/// Judgment 6, first half. The refinery with its new unit is closed by `tests/crude_refinery.rs`.
#[test]
fn every_atom_and_every_joule_is_accounted_for() {
    let Settled {
        basis,
        towers,
        inlets,
        run,
    } = settled();
    let sum = |streams: &[ProcessStream]| {
        let mut all = ([0_i128; 119], 0_i128);
        for stream in streams {
            for (sum, held) in all.0.iter_mut().zip(atoms(basis, stream)) {
                *sum += held;
            }
            all.1 += joules(basis, stream);
        }
        all
    };
    let (came, left) = (sum(inlets), sum(&run.output.outlets));
    assert_eq!(came.0, left.0);
    let heat = i128::from(run.output.heat_into_unit_j);
    assert_eq!(came.1 + heat, left.1);
    // Metals leave by themselves, and only they.
    let metals = atoms(basis, &run.output.outlets[5]);
    for z in 0..metals.len() {
        let there = if [28, 23].contains(&z) { came.0[z] } else { 0 };
        assert_eq!(metals[z], there, "element {z}");
    }
    assert!(metals[28] > 0 && metals[23] > 0);

    // The network replays each reaction and looks at each account of each stream.
    let MolecularModel::AttributedReactions { card, extents } =
        towers.cracker.molecular_model(&run.output)
    else {
        panic!("a cracker cracks");
    };
    let of = |streams: &[ProcessStream]| -> Vec<StreamInventory> {
        streams.iter().map(|s| s.inventory.clone()).collect()
    };
    let (inflows, outflows) = (of(inlets), of(&run.output.outlets));
    let step = StepMaterials {
        inflows: &inflows,
        outflows: &outflows,
        holdup_before: &[],
        holdup_after: &[],
        sinks: &[],
    };
    card.audit_materials(&basis.layout, &step, extents).unwrap();
    let mut wrong = extents.to_vec();
    wrong[0].1.0 += 1;
    assert!(card.audit_materials(&basis.layout, &step, &wrong).is_err());
    println!(
        "verdict books holds: Leona's gas oils, air and steam give up every atom and every joule"
    );
}

/// The unit's coke is where the library's balance closes, and the streams that leave it hold the heat that the balance counted.
#[test]
fn the_unit_answers_as_the_library_does() {
    let Settled {
        basis,
        towers,
        inlets,
        run,
    } = settled();
    let (case, coke) = leonas();
    let there = case.coke(MORE_J_KG);
    assert!((there - coke).abs() < 1e-6, "{there} {coke}");
    assert_eq!(towers.cracker.operation().gas.map(|g| g > 0.0), [true; 3]);

    // Oil, air and steam bring as much as gas, vapors, steam and flue gas carry off at their own temperatures: no heat is made or lost inside.
    let o = towers.cracker.operation();
    let price = |stream: &ProcessStream, kelvin: f64| {
        let inventory = stream.inventory.clone();
        joules(
            basis,
            &basis.stream(inventory, kelvin, 1e5, CaloricPhase::Vapor),
        ) as f64
    };
    let out = &run.output.outlets;
    // An oil at the outlet, by the Bureau's vapor above its own cold liquid.
    let hot = |stream: &ProcessStream, kelvin: f64, gravity: f64, vapor: bool| {
        let cold = cuts::heat(o.cooled_k, gravity).liquid;
        let there = cuts::heat(kelvin, gravity);
        let there = if vapor { there.vapor } else { there.liquid };
        joules(basis, stream) as f64 + 1e3 * tonnes(basis, stream) * (there - cold)
    };
    let carried = price(&out[0], o.outlet_k)
        + hot(&out[1], o.outlet_k, GRAVITY[0], true)
        + hot(&out[2], o.outlet_k, GRAVITY[1], true)
        + joules(basis, &out[3]) as f64
        + price(&out[4], o.outlet_k);
    let brought = hot(&inlets[0], o.preheat_k, o.feed_gravity, false)
        + joules(basis, &inlets[1]) as f64
        + joules(basis, &inlets[2]) as f64;
    // The network warms Leona's cuts by Watson and Nelson's law from 25 °C to 38 °C, the balance by the Bureau's.
    let open = (carried - brought) / 1e6 / tonnes(basis, &inlets[0]);
    println!("also open {open:+.3} kJ/kg between the network's streams and the balance");
    assert!(open.abs() < HEAT_APART, "{open}");

    // The same air leaves what it was asked to leave.
    let left = said("pashikanti", "flue_gas_o2") / 100.0;
    assert!((run.oxygen_left - left).abs() < 1e-9);
}

#[test]
fn a_hotter_feed_burns_less_and_a_hotter_riser_more() {
    let case = second_plant();
    let base = case.coke(MORE_J_KG);
    let with = |change: &dyn Fn(&mut Case)| case.changed(change).coke(MORE_J_KG) - base;
    assert!(with(&|c| c.all.feed_k += 50.0) < -0.1);
    assert!(with(&|c| c.all.outlet_k += 20.0) > 0.1);
    assert!(with(&|c| c.all.steam *= 2.0) > 0.0);
    assert!(with(&|c| c.all.air = Air::Leaves(0.05)) > 0.0);
    assert!(with(&|c| c.all.lost_j = 1e5) > 0.1);
    // The balance is closed at its own answer, and open by what one gram more would give.
    let more = case.with(MORE_J_KG);
    let one = |coke: f64| balance().open_j(&more, coke / 100.0).unwrap();
    assert!(one(base).abs() < 1e-3);
    assert!(one(base + 0.1) < 0.0);
}

fn kernel(
    basis: &Basis,
    makes: Makes,
    o: CrackerOperation,
) -> Result<CrackerKernel<'_>, ModelError> {
    let data = GasData::gri30().unwrap();
    let card = basis.card("cracker:l1");
    let (weights, caloric) = (&basis.weights, &basis.caloric);
    CrackerKernel::new(&card, &basis.layout, makes, o, weights, caloric, &data)
}

/// Judgment 6, second half.
#[test]
fn what_no_cracker_can_do_is_refused() {
    let Settled {
        basis,
        towers,
        inlets,
        ..
    } = settled();
    let layout = &basis.layout;
    let good = *towers.cracker.operation();
    let run = |inlets: &[ProcessStream; 3]| {
        let found = towers.cracker.evaluate_with_report(layout, inlets, &[]);
        found.err()
    };
    let with = |index: usize, stream: ProcessStream| {
        let mut changed = inlets.clone();
        changed[index] = stream;
        run(&changed)
    };
    assert_eq!(run(inlets), None);

    // An hour of a gas oil as one of Leona's cuts.
    let cut = heavy(*crudes::HEAVY.end());
    let oil = |elements: Elements, ash_ug: i64| {
        let amount = match crudes::attributed(1e5, elements) {
            MaterialAmount::Attributed { bulk_umol, .. } => {
                MaterialAmount::Attributed { bulk_umol, ash_ug }
            }
            other => other,
        };
        let inventory = StreamInventory::new(layout, [(cut, amount)], []).unwrap();
        basis.stream(inventory, 311.0, 1e5, CaloricPhase::Liquid)
    };
    let raw = [86.4, 12.0, 1.5, 0.1, 0.0, 0.0, 0.0];
    let ash = with(0, oil(raw, 1));
    assert_eq!(ash, Some(ModelError::UncharacterizedComponent(cut)));
    let mut traced = inlets[0].clone();
    let rows = traced.inventory.rows().iter().map(|(ix, n)| (*ix, *n));
    let salt = [(TraceAccount::SodiumChloride, 1_000)];
    traced.inventory = StreamInventory::new(layout, rows, salt).unwrap();
    assert_eq!(with(0, traced), Some(ModelError::TraceInventory));
    // Oxygen in the oil, whose way was measured nowhere.
    let outside = |error: Option<ModelError>| {
        let error = error.expect("a refusal");
        assert!(matches!(error, ModelError::OutsideRange { .. }), "{error}");
        assert_eq!(error.refusal_code(), Some(106));
    };
    outside(with(0, oil([85.4, 12.0, 1.5, 0.1, 1.0, 0.0, 0.0], 0)));
    // Too little hydrogen for the gas alone.
    outside(with(0, oil([97.0, 1.5, 1.4, 0.1, 0.0, 0.0, 0.0], 0)));

    // Half the air cannot burn that coke, and less nitrogen is no air. A gas in the air or in the steam that does not belong there.
    let vapor = |rows: &[(ComponentIx, f64)]| {
        let inventory = basis.molecules(rows.iter().copied());
        basis.stream(inventory, 464.15, 1e5, CaloricPhase::Vapor)
    };
    let [oxygen, nitrogen] = [O2, N2].map(|ix| kmol(&inlets[1], ix));
    let little = with(1, vapor(&[(O2, oxygen / 2.0), (N2, nitrogen / 2.0)]));
    let little = little.expect("a refusal");
    let of_air = matches!(
        little,
        ModelError::Gas(GasError::OutsideDomain { variable, .. }) if variable.contains("air")
    );
    assert!(of_air, "{little}");
    outside(with(1, vapor(&[(O2, oxygen), (N2, nitrogen / 2.0)])));
    let strange = with(1, vapor(&[(O2, oxygen), (N2, nitrogen), (H2, 1.0)]));
    assert_eq!(strange, Some(ModelError::UncharacterizedComponent(H2)));
    let strange = with(2, vapor(&[(WATER, 1.0), (CO2, 1.0)]));
    assert_eq!(strange, Some(ModelError::UncharacterizedComponent(CO2)));

    // Operations that no cracker has, and a component that is not what the unit counts with.
    let wrong = |change: fn(&mut CrackerOperation)| {
        let mut o = good;
        change(&mut o);
        kernel(basis, site::cracked(), o).err()
    };
    for change in [
        (|o| o.gas = [40.0, 40.0, 40.0]) as fn(&mut CrackerOperation),
        |o| o.gas[1] = f64::NAN,
        |o| o.gasoline = 1.2,
        |o| o.outlet_k = 0.0,
        |o| o.feed_gravity = -1.0,
    ] {
        assert_eq!(wrong(change), Some(ModelError::InvalidOperation));
    }
    let mut makes = site::cracked();
    makes.gases[7] = makes.gases[8];
    let isobutene = makes.gases[8];
    let refused = kernel(basis, makes, good).err();
    assert_eq!(refused, Some(ModelError::WrongFormula(isobutene)));
    makes.gases[7] = makes.gasoline;
    let refused = kernel(basis, makes, good).err();
    assert_eq!(
        refused,
        Some(ModelError::UncharacterizedComponent(makes.gasoline))
    );
    // A feed so hot that it needs no coke, although all that air has to be warmed too.
    let mut o = good;
    o.preheat_k = 1_500.0;
    let hot = kernel(basis, site::cracked(), o).unwrap();
    outside(hot.evaluate_with_report(layout, inlets, &[]).err());
}

/// What the rule wants told and does not judge.
#[test]
fn what_the_number_may_be_and_what_the_cracker_makes_of_leona() {
    // How far liquids of FORL's own records lie from the law that gives an oil its heat of formation.
    let law = bound_in_fuel([0, 1, 2, 3, 4].map(|i| GRAMS[i] / 1e3));
    for lump in LUMPS {
        let Some(record) = liquid(lump) else {
            continue;
        };
        let [carbon, hydrogen] = lump.atoms().map(f64::from);
        let kilograms = (carbon * GRAMS[0] + hydrogen * GRAMS[1]) / 1e3;
        let apart = record.formation() - carbon * law[0].1 - hydrogen * law[1].1;
        println!(
            "also beyond_the_law {lump:?}: {:+.0} kJ/kg",
            apart / kilograms / 1e3
        );
    }

    // The second plant's six dated cokes, beside the one that the balance foretells.
    let there = of("second", "coke_with_more");
    for day in 1..=6 {
        let printed = said(&format!("pashikanti-day-{day}"), "coke");
        println!(
            "also second_plant day {day}: {printed:.1} wt% printed, {there:.2} foretold, {:+.1} in 100",
            100.0 * (there / printed - 1.0)
        );
    }

    // The number makes the heat of cracking larger than the plant says. FORL's older card has other constants for two more heats of the same balance.
    let older = FccL1Card::default();
    let gases = GasData::gri30().unwrap();
    let [dioxide, water] = ["CO2", "H2O"].map(|gas| gases.record(gas).unwrap().formation());
    let heats: Vec<[f64; 4]> = runs()
        .iter()
        .map(|run| {
            let c = burgas(run).all;
            let (feed, there) = (
                cuts::heat(c.feed_k, c.feed_gravity),
                cuts::heat(c.outlet_k, c.feed_gravity),
            );
            let boils = older.oil_vaporization_k;
            let hydrogen = run["coke_hydrogen"] / 100.0;
            // Burnt to carbon dioxide and steam at 25 °C, J/mol.
            let [carbon, half] = [law[0].1 - dioxide, law[1].1 - water / 2.0];
            let law_gives = carbon * (1.0 - hydrogen) / GRAMS[0] + half * hydrogen / GRAMS[1];
            [
                (there.vapor - feed.liquid) / 1e3,
                older.cp_oil_liquid_kj_kg_k * (boils - c.feed_k)
                    + older.oil_vaporization_kj_kg
                    + older.cp_oil_vapor_kj_kg_k * (c.outlet_k - boils),
                law_gives * run["coke"] / 100.0,
                (DH_C_TO_CO2_MJ_KG * (1.0 - hydrogen) + DH_H_TO_H2O_MJ_KG * hydrogen)
                    * run["coke"]
                    * 10.0,
            ]
        })
        .collect();
    let [oil, older_oil, fuel, older_fuel] =
        [0, 1, 2, 3].map(|i| mean(&heats.iter().map(|h| h[i]).collect::<Vec<f64>>()));
    println!(
        "also heat_of_cracking with the number {:.0} kJ/kg on average where the plant says {:.0}, {:.1} in 100 off",
        of("mean", "heat_of_cracking_with_more"),
        of("mean", "heat_of_cracking_printed"),
        of("miss", "heat_of_cracking_with_more")
    );
    println!(
        "also other_constants warming and boiling a kilogram of oil takes {oil:.0} kJ here and {older_oil:.0} by the older card, its coke gives {fuel:.0} here and {older_fuel:.0} by the older card"
    );

    // The plant's own ratio of catalyst to oil, beside what its riser takes up at 1.15 kJ/(kg K).
    let warm = said("ali-rohani", "catalyst_heat_capacity");
    let circulates = |case: &Case, coke: f64, bed_k: f64| {
        let c = &case.all;
        let feed = cuts::heat(c.outlet_k, c.feed_gravity).vapor
            - cuts::heat(c.feed_k, c.feed_gravity).liquid;
        let steam = c.steam * (balance().steam_j_kmol(c.outlet_k).unwrap() - c.steam_j_kmol);
        let taken = case.cracking(coke, MORE_J_KG) + (feed + steam) / 1e3;
        taken / warm / (bed_k - c.outlet_k)
    };
    let ratios: Vec<(f64, f64)> = runs()
        .iter()
        .map(|run| {
            let found = circulates(&burgas(run), run["coke"], run["bed_c"] + ZERO_K);
            (found, run["catalyst_to_oil"])
        })
        .collect();
    let [found, printed] = [0, 1].map(|side| -> Vec<f64> {
        let pick = |pair: &(f64, f64)| if side == 0 { pair.0 } else { pair.1 };
        ratios.iter().map(pick).collect()
    });
    println!(
        "also catalyst_to_oil in Burgas: {:.2} on average where the plant says {:.2}, {:.1} in 100 apart run by run",
        mean(&found),
        mean(&printed),
        miss(&found, &printed)
    );

    let Settled {
        basis,
        towers,
        inlets,
        run,
    } = settled();
    let (case, coke) = leonas();
    let bed = site::middle_run(|run| run("bed_c")) + ZERO_K;
    println!(
        "also leona {:.2} kg of catalyst for a kilogram of oil with a bed of {:.0} °C",
        circulates(&case, coke, bed),
        bed - ZERO_K
    );
    let fed = tonnes(basis, &inlets[0]);
    println!(
        "also leona {fed:.2} t/h of both gas oils, gravity {:.4}: coke {:.2} wt%, {:.2} t/h; {:.2} wt% without the number; heat of cracking {:.0} kJ/kg",
        towers.cracker.operation().feed_gravity,
        run.coke_percent,
        run.coke_percent / 100.0 * fed,
        case.coke(0.0),
        of("leona", "heat_of_cracking")
    );
    let names = [
        "gas",
        "gasoline",
        "cycle_oils",
        "flue_gas",
        "condensed_steam",
        "metals",
    ];
    for (name, stream) in names.into_iter().zip(&run.output.outlets) {
        let part = |i: usize| site::percent(basis, stream, NUMBERS[i], GRAMS[i]);
        println!(
            "also leona {name} {:.4} t/h, {:.2} wt% of the oil: hydrogen {:.2}, sulfur {:.3}, nitrogen {:.4} wt%",
            tonnes(basis, stream),
            100.0 * tonnes(basis, stream) / fed,
            part(1),
            part(2),
            part(3)
        );
    }
    let flue = &run.output.outlets[3];
    println!(
        "also leona chimney {:.0} kg/h of sulfur dioxide, {:.0} t/h of carbon dioxide, {:.0} t/h of air",
        kmol(flue, SO2) * (GRAMS[2] + 2.0 * GRAMS[4]),
        kmol(flue, CO2) * (GRAMS[0] + 2.0 * GRAMS[4]) / 1e3,
        tonnes(basis, &inlets[1])
    );
    println!(
        "also leona gives {:.1} MW when its products are cooled, liquids hold {:+.2} wt% of hydrogen beside oils of their densities",
        -run.output.heat_into_unit_j as f64 / 3.6e9,
        run.shift
    );
}
