//! The two product columns behind the reformer that Pashikanti followed (2011), foretold from what leaves them (RC-33.44).
//!
//! The first takes hydrogen, methane, LPG and pentanes off the reformate, and the second parts what is left at toluene. The rule stood on the bead before
//! any picture of the columns was opened, and the forecast before the picture with the plant's marks was.
//!
//! The posted forecast was calculated by `scripts/plant/light_column_reference.py`. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_light_column_reformer.sh`.

#[path = "light_column/mod.rs"]
mod light_column;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::light_column::{Condenser, Efficiency, Settled, Trays};
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, Side};
use light_column::{Plant, ZERO_C, printed};
use std::collections::HashMap;
use std::sync::LazyLock;

const POSTED: &str =
    include_str!("../../../tests/fixtures/plant/light_column_reformer_forecast.tsv");
/// The posted file has six decimals. The two calculations do not differ by more.
const SAME: f64 = 2e-6;
const ALLOWED_K: f64 = 2.0;
/// What the plant's table calls the substances. Butylenes count as isobutane and propylene as propane.
const GASES: [(&str, &str); 10] = [
    ("h2", "hydrogen"),
    ("c1", "methane"),
    ("c2", "ethane"),
    ("c3", "propane"),
    ("propylene", "propane"),
    ("ic4", "isobutane"),
    ("butylene", "isobutane"),
    ("nc4", "n-butane"),
    ("ic5", "isopentane"),
    ("nc5", "n-pentane"),
];
const AROMATICS: [(&str, &str); 8] = [
    ("a6", "benzene"),
    ("a7", "toluene"),
    ("a8_1", "ethylbenzene"),
    ("a8_2", "p-xylene"),
    ("a8_3", "m-xylene"),
    ("a8_4", "o-xylene"),
    ("a9", "1,2,4-trimethylbenzene"),
    ("a10", "1,2,4,5-tetramethylbenzene"),
];
/// The rows in which the table prints the reformate's paraffins, and what stands in them: one carbon atom fewer than the row says.
const PARAFFINS: [(&str, [&str; 2]); 4] = [
    ("C6", ["n-pentane", "isopentane"]),
    ("C7", ["n-hexane", "2-methylpentane"]),
    ("C8", ["n-heptane", "2-methylhexane"]),
    ("C9", ["n-octane", "2-methylheptane"]),
];
/// They stay out of the feed's boiling point, because no liquid at the feed's pressure holds all of them.
const DISSOLVED: [&str; 3] = ["hydrogen", "methane", "ethane"];

/// Vapor, LPG and reformate, mol/s of each substance.
struct Products {
    names: Vec<&'static str>,
    streams: [Vec<f64>; 3],
}

static PRODUCTS: LazyLock<Products> = LazyLock::new(|| {
    let read = printed("reformer/pashikanti");
    let number = |name: String| read.get(name.as_str()).copied().unwrap_or(0.0);
    let kg_mol = |name: &str| Hydrocarbons::new(&[name]).unwrap().kg_mol()[0];
    let mut names: Vec<&'static str> = Vec::new();
    let mut moles: [HashMap<&str, f64>; 3] = Default::default();
    let mut fill = |i: usize, rate: &str, parts: Vec<(&'static str, f64)>| {
        let whole: f64 = parts.iter().map(|(_, w)| w).sum();
        for (name, w) in parts {
            if w > 0.0 && !names.contains(&name) {
                names.push(name);
            }
            *moles[i].entry(name).or_default() += w / whole * read[rate] / 3.6 / kg_mol(name);
        }
    };
    for (i, stream) in ["vapor", "lpg"].into_iter().enumerate() {
        let weigh = |(key, name): (&str, &'static str)| {
            (name, number(format!("{stream}_{key}")) * kg_mol(name))
        };
        fill(i, &format!("{stream}_rate"), GASES.map(weigh).to_vec());
    }
    let ring = read["reformate_n5"];
    let mut parts = vec![
        ("cyclopentane", ring),
        ("methylcyclohexane", read["reformate_naphthenes"] - ring),
    ];
    parts.extend(AROMATICS.map(|(key, name)| (name, number(format!("reformate_{key}")))));
    for (row, pair) in PARAFFINS {
        let half = number(format!("reformate_paraffin_row_printed_{row}")) / 2.0;
        parts.extend(pair.map(|name| (name, half)));
    }
    fill(2, "reformate_rate", parts);
    let streams = moles.map(|of| {
        let each = names.iter();
        each.map(|n| of.get(n).copied().unwrap_or(0.0)).collect()
    });
    Products { names, streams }
});

struct Column {
    plant: Plant,
    prefix: &'static str,
    settled: Settled,
}

fn sum(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(a, b)| a + b).collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn rms(misses: Vec<f64>) -> f64 {
    (misses.iter().map(|m| m * m).sum::<f64>() / misses.len() as f64).sqrt()
}

/// The temperature at a mark. Between two stages it rises evenly, as the rule has it.
fn between(celsius: &[f64], stage: f64) -> f64 {
    let above = stage.floor() as usize;
    let below = celsius.get(above + 1).unwrap_or(&celsius[above]);
    celsius[above] + (stage - stage.floor()) * (below - celsius[above])
}

/// One of the two columns. `flows` gives distillate, reflux and the vapor that its condenser leaves, kg/s.
fn column(
    case: &'static str,
    prefix: &'static str,
    feed: &[f64],
    flows: impl Fn(&HashMap<&'static str, f64>, &Hydrocarbons, &[f64]) -> [f64; 3],
) -> Column {
    let kept: Vec<usize> = (0..feed.len()).filter(|i| feed[*i] > 0.0).collect();
    let names: Vec<&'static str> = kept.iter().map(|i| PRODUCTS.names[*i]).collect();
    let feed_mol: Vec<f64> = kept.iter().map(|i| feed[*i]).collect();
    let read = printed(case);
    let oils = Hydrocarbons::new(&names).unwrap();
    let kpa = |name: &str| 1e3 * read[name];
    let (count, stage) = (read["stages"] as usize, read["feed_stage"] as usize);
    let trays = Trays {
        count,
        feed: count - stage + 1,
        top_pa: kpa("condenser_pressure") + kpa("condenser_pressure_loss"),
        bottom_pa: kpa("reboiler_pressure"),
        condenser_pa: Some(kpa("condenser_pressure")),
    };
    let rise = (trays.bottom_pa - trays.top_pa) / (count - 1) as f64;
    let dense = names.iter().zip(&feed_mol);
    let dense = dense.filter(|(name, _)| !DISSOLVED.contains(*name));
    let (rest, shares): (Vec<&str>, Vec<f64>) = dense.map(|(n, x)| (*n, *x)).unzip();
    let boils = Hydrocarbons::new(&rest).unwrap();
    let boils = boils.boils(trays.top_pa + rise * (stage - 1) as f64, &shares);
    let [distillate_kg_s, reflux_kg_s, vapor] = flows(&read, &oils, &feed_mol);
    let plant = Plant {
        case,
        posted: POSTED,
        top: "overhead",
        by_mass: true,
        flow: 1.0,
        feed_kg_s: dot(&feed_mol, oils.kg_mol()),
        feed_k: boils.unwrap().0,
        distillate_kg_s,
        reflux_kg_s,
        condenser: Condenser::Leaves(vapor),
        thermometers: vec![],
        printed: read,
        names,
        trays,
        feed_mol,
        oils,
    };
    Column {
        settled: plant.run(None, Efficiency::Given(1.0)),
        prefix,
        plant,
    }
}

static STABILIZER: LazyLock<Column> = LazyLock::new(|| {
    let [vapor, lpg, reformate] = &PRODUCTS.streams;
    let overhead = sum(vapor, lpg);
    let rates = printed("reformer/pashikanti");
    let rate = |name: &str| rates[name] / 3.6;
    let flows = |read: &HashMap<&str, f64>, oils: &Hydrocarbons, _: &[f64]| {
        // The reflux ratio counts moles of both products, and the reflux weighs as much as the LPG.
        let kg_mol = dot(lpg, oils.kg_mol()) / lpg.iter().sum::<f64>();
        let reflux = read["reflux_ratio"] * overhead.iter().sum::<f64>() * kg_mol;
        [
            rate("vapor_rate") + rate("lpg_rate"),
            reflux,
            rate("vapor_rate"),
        ]
    };
    column(
        "reformer/pashikanti-da301",
        "da301",
        &sum(&overhead, reformate),
        flows,
    )
});

static SPLITTER: LazyLock<Column> = LazyLock::new(|| {
    let months =
        (1..=6).map(|m| printed(&format!("reformer/pashikanti-month-{m}"))["splitter_overhead"]);
    let share = months.sum::<f64>() / 600.0;
    let flows = |read: &HashMap<&str, f64>, oils: &Hydrocarbons, feed: &[f64]| {
        let distillate = share * dot(feed, oils.kg_mol());
        [distillate, read["reflux_ratio"] * distillate, 0.0]
    };
    column(
        "reformer/pashikanti-da302",
        "da302",
        &PRODUCTS.streams[2],
        flows,
    )
});

impl Column {
    /// Temperatures from the condenser to the reboiler, °C.
    fn celsius(&self) -> Vec<f64> {
        let behind = std::iter::once(&self.settled.overhead.kelvin);
        behind
            .chain(&self.settled.kelvin)
            .map(|t| t - ZERO_C)
            .collect()
    }

    /// The rival: an even rise from the dew point of the overhead to the boiling point of the bottoms. The first column's products are as measured. The
    /// second's are cut sharply, because nobody analyzed them.
    fn line(&self) -> Vec<f64> {
        let (oils, pascal) = (&self.plant.oils, &self.settled.pascal);
        let last = pascal.len() - 1;
        let first = self.prefix == "da301";
        let (kelvin, overhead) = if first {
            let [vapor, lpg, reformate] = &PRODUCTS.streams;
            let overhead = sum(vapor, lpg);
            let traced = |moles: &[f64]| moles.iter().map(|n| n + 1e-12).collect::<Vec<_>>();
            let top = oils.condenses(pascal[0], &traced(&overhead)).unwrap().0;
            let low = oils.boils(pascal[last], &traced(reformate)).unwrap().0;
            let rise = (low - top) / last as f64;
            let kelvin = (0..=last).map(|j| top + rise * j as f64).collect();
            (kelvin, overhead)
        } else {
            let way = self.plant.sharp_cut(&self.settled);
            (way.kelvin, way.overhead)
        };
        // The plant's vapor, as a part of the weight of both products.
        let vapor = if first {
            dot(&PRODUCTS.streams[0], oils.kg_mol()) / self.plant.distillate_kg_s
        } else {
            0.0
        };
        let pascal = self.plant.trays.condenser_pa.unwrap();
        let cold = oils.holding(vapor, pascal, &overhead, None).unwrap().kelvin;
        std::iter::once(cold)
            .chain(kelvin)
            .map(|t| t - ZERO_C)
            .collect()
    }

    /// Where the plant's marks stand on page 172, in stages from the condenser, and their temperatures, °C.
    fn marks(&self) -> Vec<(f64, f64)> {
        let read = |i: usize, what: &str| {
            self.plant
                .printed
                .get(format!("mark_{i}_{what}").as_str())
                .copied()
        };
        (1..=4)
            .filter_map(|i| Some((read(i, "stage")?, read(i, "temperature")?)))
            .collect()
    }

    fn score(&self, celsius: &[f64]) -> f64 {
        let misses = self.marks().into_iter();
        rms(misses
            .map(|(stage, there)| between(celsius, stage) - there)
            .collect())
    }

    /// The temperatures of the posted file, °C.
    fn posted(&self, way: &str) -> Vec<f64> {
        let at = POSTED
            .lines()
            .next()
            .unwrap()
            .split('\t')
            .position(|c| c == way);
        let read = |name: String| {
            let row = POSTED
                .lines()
                .find(|l| l.split('\t').next() == Some(&name))
                .unwrap();
            row.split('\t').nth(at.unwrap()).unwrap().parse().unwrap()
        };
        let rows = self.rows().into_iter();
        rows.map(|row| read(format!("{}_{row}", self.prefix)))
            .collect()
    }

    fn rows(&self) -> Vec<String> {
        let stages = (1..=self.plant.trays.count).map(|j| format!("stage_{j}"));
        let ends = |name: &str| std::iter::once(name.to_owned());
        ends("condenser")
            .chain(stages)
            .chain(ends("reboiler"))
            .collect()
    }

    /// The forecast in the names and units of the posted file.
    fn quantities(&self) -> Vec<(String, f64)> {
        let mut all: Vec<_> = self.rows().into_iter().zip(self.celsius()).collect();
        let overhead = &self.settled.overhead;
        let moles = |shares: &[f64]| shares.iter().map(|x| 100.0 * x).collect::<Vec<_>>();
        let products = if self.prefix == "da301" {
            vec![
                ("vapor", moles(&overhead.vapor_shares)),
                ("lpg", moles(&overhead.liquid_shares)),
            ]
        } else {
            vec![("overhead", self.plant.percent(&overhead.liquid_shares))]
        };
        let bottoms = ("bottoms", self.plant.percent(&self.settled.bottoms_mol_s));
        for (product, parts) in products.into_iter().chain([bottoms]) {
            let named = self.plant.names.iter().zip(parts);
            all.extend(named.map(|(name, v)| (format!("{product}_{name}"), v)));
        }
        all.push(("condenser_duty".to_owned(), self.settled.condenser_w / 1e6));
        all.push(("reboiler_duty".to_owned(), self.settled.reboiler_w / 1e6));
        all
    }

    /// Holds a forecast against a column of the posted file and returns how many numbers there are and the largest difference.
    fn same(&self, way: &str, quantities: &[(String, f64)]) -> (usize, f64) {
        let at = POSTED
            .lines()
            .next()
            .unwrap()
            .split('\t')
            .position(|c| c == way);
        let mut apart: f64 = 0.0;
        for (quantity, forl) in quantities {
            let name = format!("{}_{quantity}", self.prefix);
            let rows = POSTED.lines().map(|l| l.split('\t').collect::<Vec<_>>());
            let row = { rows }.find(|cells| cells[0] == name);
            let row = row.unwrap_or_else(|| panic!("{name} was not posted"));
            let posted: f64 = row[at.unwrap()].parse().unwrap();
            println!("number {way} {name} {posted:.6} {forl:.6}");
            assert!(
                (forl - posted).abs() < SAME,
                "{way} {name}: {forl} and {posted}"
            );
            apart = apart.max((forl - posted).abs());
        }
        (quantities.len(), apart)
    }
}

#[test]
fn forl_gives_the_posted_forecast() {
    let mut numbers = [0; 2];
    let mut apart: f64 = 0.0;
    for column in [&*STABILIZER, &*SPLITTER] {
        let line: Vec<_> = column.rows().into_iter().zip(column.line()).collect();
        for (i, (way, quantities)) in [("column", column.quantities()), ("line", line)]
            .iter()
            .enumerate()
        {
            let (count, off) = column.same(way, quantities);
            numbers[i] += count;
            apart = apart.max(off);
        }
    }
    println!("verdict most_apart {apart:.1e}");
    let posted = |at: usize| {
        let rows = POSTED.lines().skip(1);
        rows.filter(|l| l.split('\t').nth(at) != Some("-")).count()
    };
    assert_eq!(numbers, [posted(2), posted(3)]);
}

#[test]
fn nothing_is_lost() {
    for column in [&*STABILIZER, &*SPLITTER] {
        column.plant.nothing_is_lost(&column.settled);
    }
}

/// The rule of the bead: 2.0 K for each column, and both must beat the straight line. Both beat it, and both miss by more.
#[test]
fn the_forecast_fails_in_both_columns() {
    for (column, expected) in [
        (&*STABILIZER, [15.958, 19.390]),
        (&*SPLITTER, [2.896, 4.577]),
    ] {
        let ways = [("column", column.celsius()), ("line", column.line())];
        let mut scores = Vec::new();
        for (way, celsius) in &ways {
            let posted = column.posted(way);
            for (i, (stage, _)) in column.marks().iter().enumerate() {
                let [second, forl] = [&posted, celsius].map(|t| between(t, *stage));
                println!(
                    "number {way} {}_mark_{}_temperature {second:.6} {forl:.6}",
                    column.prefix,
                    i + 1
                );
            }
            scores.push(column.score(celsius));
            println!(
                "verdict {}_{way}_temperatures_k {:.4}",
                column.prefix,
                scores[scores.len() - 1]
            );
        }
        let marks = column.marks().into_iter().enumerate();
        let read = &column.plant.printed;
        let author = marks
            .map(|(i, (_, there))| read[format!("author_{}_temperature", i + 1).as_str()] - there);
        let author = rms(author.collect());
        println!(
            "verdict {}_author_temperatures_k {author:.4}",
            column.prefix
        );
        assert!(scores[0] > ALLOWED_K && scores[0] < scores[1]);
        for (score, there) in scores.iter().zip(expected) {
            assert!((score - there).abs() < 1e-3, "{scores:?}");
        }
    }
}

/// Found when the answers were known. The mark of the condenser does not belong to the printed products: so warm, twice as much would stay vapor.
#[test]
fn the_marks_and_the_products_disagree() {
    let Column { plant, settled, .. } = &*STABILIZER;
    let [vapor, lpg, _] = &PRODUCTS.streams;
    let overhead = sum(vapor, lpg);
    let kelvin = plant.printed["mark_1_temperature"] + ZERO_C;
    let split = plant
        .oils
        .split(kelvin, plant.trays.condenser_pa.unwrap(), &overhead)
        .unwrap();
    let there =
        split.vapor * overhead.iter().sum::<f64>() * dot(&split.vapor_shares, plant.oils.kg_mol());
    println!("verdict da301_vapor_at_the_mark_t_h {:.4}", 3.6 * there);
    assert!((3.6 * there - 6.72).abs() < 0.01, "{there}");
    // The highest mark cannot stand between two stages, because there is none between the condenser and stage 1.
    let miss = settled.kelvin[0] - ZERO_C - plant.printed["mark_2_temperature"];
    println!("verdict da301_stage_1_miss_k {miss:.4}");
    assert!((miss + 10.94).abs() < 0.01, "{miss}");
}

/// The condenser's vapor and liquid are in balance, and it leaves as much vapor as the plant does.
#[test]
fn the_condenser_leaves_the_plants_vapor() {
    let Column { plant, settled, .. } = &*STABILIZER;
    let overhead = &settled.overhead;
    let vapor =
        settled.vapor_mol_s[0] * overhead.vapor * dot(&overhead.vapor_shares, plant.oils.kg_mol());
    let there = printed("reformer/pashikanti")["vapor_rate"];
    assert!((3.6 * vapor / there - 1.0).abs() < 1e-8, "{vapor}");
    let pascal = plant.trays.condenser_pa.unwrap();
    let phase = |shares: &[f64], side| {
        plant
            .oils
            .phase(overhead.kelvin, pascal, shares, side)
            .unwrap()
    };
    let below = phase(&overhead.liquid_shares, Side::Liquid).ln_fugacity;
    let above = phase(&overhead.vapor_shares, Side::Vapor).ln_fugacity;
    for (i, name) in plant.names.iter().enumerate() {
        let escapes = |shares: &[f64], ln: &[f64]| shares[i].ln() + ln[i];
        let off =
            escapes(&overhead.liquid_shares, &below) - escapes(&overhead.vapor_shares, &above);
        assert!(off.abs() < 1e-8, "{name}: {off}");
    }
}
