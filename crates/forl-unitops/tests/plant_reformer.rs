//! The catalytic reformer against two working units.
//!
//! - An Iranian refinery's three beds at 27 bar (Arani et al. 2009): feed, outlet and temperatures on days 77, 160 and 317 of
//!   one catalyst load.
//! - The four beds of a petrochemical complex in the Asia Pacific at 11 bar, with catalyst that circulates (Pashikanti 2011).
//!
//! Smith's law and Krane's run as published first. Then three factors of Krane's law are set on one unit and judged on the
//! other, both ways round. The Iranian paper lumps C8 and heavier, so every conclusion is drawn for four splits of that lump.
//! `scripts/plant/reformer_reference.py` solves the same beds a second time.
mod plant;

use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::naphtha::{LUMPS, Lump, NaphthaGas};
use forl_unitops::reformer::severity::{REACTION_HEAT_KJ_PER_MOL_H2, ReformerError};
use forl_unitops::reformer::train::*;
use plant::{least_squares, plant};
use std::collections::BTreeMap;
use std::sync::LazyLock;

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/reformer_reference.tsv");
const DAYS: [&str; 3] = ["arani-day-77", "arani-day-160", "arani-day-317"];
const CCR: &str = "pashikanti";
const PRINTED: RateLaw = RateLaw::Krane(KraneFactors::PRINTED);

/// Shares of C8, C9 and C10 in the lump of C8 and heavier. No paper prints them.
type Split = [f64; 3];
/// Used where one split has to do.
const SPLIT: Split = [0.6, 0.4, 0.0];
/// The last is heavier than the oil can be: that has boiled away at 156 °C, and half of it would be C10.
const SPLITS: [Split; 4] = [SPLIT, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.5, 0.5]];

type Class = fn(u8) -> Lump;

static GAS: LazyLock<NaphthaGas> =
    LazyLock::new(|| NaphthaGas::new(&GasData::gri30().unwrap()).unwrap());

/// A number of the plant's, and how far off counts as one miss.
struct Reading {
    quantity: String,
    plant: f64,
    one: f64,
}

struct Unit {
    name: &'static str,
    feed: Flows,
    beds: Vec<Bed>,
    readings: Vec<Reading>,
}

fn at(name: &str, quantity: &str) -> f64 {
    plant(&format!("reformer/{name}"), quantity)
}

fn sum(flows: &Flows, class: Class, carbons: impl IntoIterator<Item = u8>) -> f64 {
    carbons.into_iter().map(|n| flows[index(class(n))]).sum()
}

/// The last four rows of the feed table under the labels printed beside them, N6 and up, A6, A7, A8 and up.
fn printed_rows(day: &str) -> [f64; 4] {
    ["N6-10", "A6", "A7", "A8+"].map(|row| at(day, &format!("feed_row_printed_{row}")))
}

/// The feed of a day. Its table is read with those four rows as N6, N7, N8 and up, and A6; the test of the labels says why.
/// The other aromatics are the mean of all runs, shared between C7 and heavier like the naphthenes.
fn iranian(day: &'static str, split: Split) -> Unit {
    let mut feed = [0.0; LUMPS.len()];
    for (flow, quantity) in feed.iter_mut().zip(["h2", "c1", "c2", "c3", "c4", "c5"]) {
        *flow = at(day, &format!("feed_{quantity}"));
    }
    let [n6, n7, n8, a6] = printed_rows(day);
    let rest = at("arani", "average_aromatics") - a6;
    let a7 = rest * n7 / (n7 + n8);
    let paraffins =
        ["6", "7", "8+"].map(|n| at(day, &format!("feed_np{n}")) + at(day, &format!("feed_ip{n}")));
    let classes: [(Class, [f64; 3]); 3] = [
        (Lump::Paraffin, paraffins),
        (Lump::Naphthene, [n6, n7, n8]),
        (Lump::Aromatic, [a6, a7, rest - a7]),
    ];
    for (class, [six, seven, more]) in classes {
        feed[index(class(6))] = six;
        feed[index(class(7))] = seven;
        for (n, share) in (8..).zip(split) {
            feed[index(class(n))] = share * more;
        }
    }
    let out = |parts: &[&str]| parts.iter().map(|q| at(day, &format!("out_{q}"))).sum();
    let gases = [
        ("H2", out(&["h2"])),
        ("C1", out(&["c1"])),
        ("C2", out(&["c2"])),
        ("C3", out(&["c3"])),
        ("C4", out(&["c4"])),
        ("C5", out(&["c5"])),
        ("P6", out(&["np6", "ip6"])),
        ("P7", out(&["np7", "ip7"])),
        ("P8+", out(&["np8+", "ip8+"])),
        ("N", out(&["n"])),
        ("A6", out(&["a6"])),
        ("A7+", out(&["a7", "a8+"])),
    ];
    let falls = (1..=3).map(|i| Reading {
        quantity: format!("fall in bed {i}, K"),
        plant: at(day, &format!("inlet_{i}")) - at(day, &format!("outlet_{i}")),
        one: 5.0,
    });
    Unit {
        name: day,
        feed,
        beds: (1..=3)
            .map(|i| Bed {
                catalyst_kg: at("arani", &format!("catalyst_{i}")),
                inlet_k: at(day, &format!("inlet_{i}")),
                pressure_kpa: at(day, &format!("pressure_{i}")),
            })
            .collect(),
        readings: falls
            .chain(gases.map(|(gas, plant)| Reading {
                quantity: format!("{gas}, mol% of the outlet"),
                plant,
                one: 0.3,
            }))
            .collect(),
    }
}

/// Mole percent at the outlet, with the heavy lumps split like the feed's and naphthenes, a tenth of a percent, as C7.
fn iranian_outlet(day: &str, split: Split) -> Flows {
    let out = |parts: &[&str]| -> f64 { parts.iter().map(|q| at(day, &format!("out_{q}"))).sum() };
    let mut y = [0.0; LUMPS.len()];
    for (y, quantity) in y.iter_mut().zip(["h2", "c1", "c2", "c3", "c4", "c5"]) {
        *y = out(&[quantity]);
    }
    for (lump, percent) in [
        (Lump::Paraffin(6), out(&["np6", "ip6"])),
        (Lump::Paraffin(7), out(&["np7", "ip7"])),
        (Lump::Naphthene(7), out(&["n"])),
        (Lump::Aromatic(6), out(&["a6"])),
        (Lump::Aromatic(7), out(&["a7"])),
    ] {
        y[index(lump)] = percent;
    }
    for (n, share) in (8..).zip(split) {
        y[index(Lump::Paraffin(n))] = share * out(&["np8+", "ip8+"]);
        y[index(Lump::Aromatic(n))] = share * out(&["a8+"]);
    }
    y
}

fn atoms(flows: &Flows, element: usize) -> f64 {
    let each = LUMPS.iter().zip(flows);
    each.map(|(l, f)| f64::from(l.atoms()[element]) * f).sum()
}

fn eight(prefix: &str) -> f64 {
    (1..=4).map(|i| at(CCR, &format!("{prefix}_a8_{i}"))).sum()
}

/// Mole percent of a stream of the continuous unit, as hydrogen and C1 to C5.
fn gas_of(stream: &str) -> [f64; 6] {
    let printed = |parts: &[&str]| {
        parts
            .iter()
            .map(|q| at(CCR, &format!("{stream}_{q}")))
            .sum()
    };
    let olefin = |q| if stream == "lpg" { printed(&[q]) } else { 0.0 };
    let butylene = if stream == "vapor" {
        printed(&["butylene"])
    } else {
        olefin("butylene")
    };
    let propylene = if stream == "recycle" {
        printed(&["propylene"])
    } else {
        olefin("propylene")
    };
    [
        printed(&["h2"]),
        printed(&["c1"]),
        printed(&["c2"]),
        printed(&["c3"]) + propylene,
        printed(&["ic4", "nc4"]) + butylene,
        printed(&["ic5", "nc5"]),
    ]
}

/// The continuous unit. Naphtha is printed in weight percent, and hydrogen as moles per mole of it.
fn continuous() -> Unit {
    let mut feed = [0.0; LUMPS.len()];
    let kg = at(CCR, "feed_rate") * 1000.0;
    for (n, p, r, a) in [
        (6, true, true, true),
        (7, true, true, true),
        (8, true, true, false),
        (9, true, true, true),
        (10, true, true, false),
    ] {
        for (there, class, letter) in [
            (p, Lump::Paraffin as fn(u8) -> Lump, 'p'),
            (r, Lump::Naphthene, 'n'),
            (a, Lump::Aromatic, 'a'),
        ] {
            if there {
                let share = at(CCR, &format!("feed_{letter}{n}"));
                feed[index(class(n))] = kg * share / 100.0 / molar_mass(class(n));
            }
        }
    }
    feed[index(Lump::Aromatic(8))] = kg * eight("feed") / 100.0 / molar_mass(Lump::Aromatic(8));
    let five = at(CCR, "feed_p5") + at(CCR, "feed_n5");
    feed[5] = kg * five / 100.0 / molar_mass(Lump::Paraffin(5));
    let hydrogen = at(CCR, "hydrogen_to_oil") * feed.iter().sum::<f64>();
    let recycle = gas_of("recycle");
    for (flow, share) in feed.iter_mut().zip(recycle) {
        *flow += hydrogen * share / recycle[0];
    }
    let mut readings: Vec<_> = (1..=4)
        .map(|i| Reading {
            quantity: format!("fall in bed {i}, K"),
            plant: at(CCR, &format!("drop_{i}")),
            one: 5.0,
        })
        .collect();
    let weights = [
        ("P", at(CCR, "reformate_paraffins")),
        (
            "N6+",
            at(CCR, "reformate_naphthenes") - at(CCR, "reformate_n5"),
        ),
        ("A6", at(CCR, "reformate_a6")),
        ("A7", at(CCR, "reformate_a7")),
        ("A8", eight("reformate")),
        ("A9", at(CCR, "reformate_a9")),
        ("A10", at(CCR, "reformate_a10")),
    ];
    readings.extend(weights.map(|(lump, plant)| Reading {
        quantity: format!("{lump}, wt% of the reformate"),
        plant,
        one: 2.0,
    }));
    Unit {
        name: CCR,
        feed,
        beds: (1..=4)
            .map(|i| Bed {
                catalyst_kg: at(CCR, &format!("catalyst_{i}")),
                inlet_k: at(CCR, &format!("inlet_{i}")) + 273.15,
                pressure_kpa: at(CCR, &format!("pressure_{i}")),
            })
            .collect(),
        readings,
    }
}

static UNITS: LazyLock<Vec<Unit>> = LazyLock::new(|| {
    let days = DAYS.map(|day| iranian(day, SPLIT));
    days.into_iter().chain([continuous()]).collect()
});

fn unit(name: &str) -> &'static Unit {
    UNITS.iter().find(|u| u.name == name).unwrap()
}

/// An outlet as the Iranian paper prints it, in mole percent.
fn outlet_percent(out: &Flows) -> Vec<f64> {
    let total: f64 = out.iter().sum();
    let y = out.map(|f| 100.0 * f / total);
    let heavy = [
        sum(&y, Lump::Paraffin, [6]),
        sum(&y, Lump::Paraffin, [7]),
        sum(&y, Lump::Paraffin, 8..=10),
        sum(&y, Lump::Naphthene, 6..=10),
        sum(&y, Lump::Aromatic, [6]),
        sum(&y, Lump::Aromatic, 7..=10),
    ];
    y[..6].iter().copied().chain(heavy).collect()
}

impl Unit {
    fn run(&self, law: &RateLaw) -> Vec<BedOutlet> {
        run_train(&GAS, law, &self.feed, &self.beds).unwrap()
    }

    /// The model's figure for each reading.
    fn model(&self, law: &RateLaw) -> Vec<f64> {
        let outlets = self.run(law);
        let out = outlets.last().unwrap().flows;
        let falls = self
            .beds
            .iter()
            .zip(&outlets)
            .map(|(bed, o)| bed.inlet_k - o.kelvin);
        let shares: Vec<f64> = if self.name == CCR {
            let kg = at(CCR, "reformate_rate") * 10.0;
            let weight: Flows = std::array::from_fn(|i| out[i] * molar_mass(LUMPS[i]) / kg);
            [
                sum(&weight, Lump::Paraffin, 6..=10),
                sum(&weight, Lump::Naphthene, 6..=10),
            ]
            .into_iter()
            .chain((6..=10).map(|n| weight[index(Lump::Aromatic(n))]))
            .collect()
        } else {
            outlet_percent(&out)
        };
        falls.chain(shares).collect()
    }

    fn misses(&self, model: &[f64]) -> Vec<f64> {
        self.readings
            .iter()
            .zip(model)
            .map(|(r, m)| (m - r.plant) / r.one)
            .collect()
    }

    fn score(&self, law: &RateLaw) -> f64 {
        root_mean_square(&self.misses(&self.model(law)))
    }
}

fn root_mean_square(misses: &[f64]) -> f64 {
    (misses.iter().map(|m| m * m).sum::<f64>() / misses.len() as f64).sqrt()
}

/// Three factors that bring the law as near as they can to one unit's readings.
fn set_on(unit: &Unit) -> KraneFactors {
    let factors = |logs: &[f64]| KraneFactors {
        dehydrogenation: logs[0].exp(),
        cyclization: logs[1].exp(),
        cracking: logs[2].exp(),
    };
    factors(&least_squares(&[0.0; 3], &[1e-4; 3], &[-3.0; 3], |logs| {
        unit.misses(&unit.model(&RateLaw::Krane(factors(logs))))
    }))
}

// ---------------------------------------------------------------------------------------------------------------------------
// The law is the printed one, and a second solution agrees
// ---------------------------------------------------------------------------------------------------------------------------

fn name_of(lump: Lump) -> String {
    match lump {
        Lump::Hydrogen => "H2".into(),
        Lump::Paraffin(n) => format!("P{n}"),
        Lump::Naphthene(n) => format!("N{n}"),
        Lump::Aromatic(n) => format!("A{n}"),
    }
}

#[test]
fn krane_is_copied_as_printed() {
    let printed: BTreeMap<_, _> = plant::figures()
        .into_iter()
        .filter(|f| f.case == "reformer/krane" && f.quantity.contains('>'))
        .map(|f| (f.quantity.to_owned(), f.value()))
        .collect();
    let steps = krane_steps();
    let ours: BTreeMap<_, _> = steps
        .iter()
        .map(|s| {
            let fragment = s
                .fragment
                .map_or(String::new(), |f| format!("+{}", name_of(f)));
            (
                format!("{}>{}{fragment}", name_of(s.from), name_of(s.to)),
                s.rate,
            )
        })
        .collect();
    assert_eq!(ours, printed);
    assert_eq!(ours.len(), steps.len());

    let krane = |quantity: &str| plant("reformer/krane", quantity);
    for (class, name, exponent) in [
        (StepClass::Cyclization, "cyclization", "cyclization"),
        (
            StepClass::ParaffinCracking,
            "paraffin_cracking",
            "paraffin_cracking",
        ),
        (
            StepClass::Dehydrogenation,
            "dehydrogenation",
            "dehydrogenation",
        ),
        (StepClass::Hydrogenation, "hydrogenation", "dehydrogenation"),
        (
            StepClass::NaphtheneCracking,
            "naphthene_cracking",
            "dealkylation",
        ),
        (StepClass::Dealkylation, "dealkylation", "dealkylation"),
        (StepClass::RingOpening, "ring_opening", ""),
        (StepClass::AromaticOpening, "aromatic_opening", ""),
    ] {
        assert_eq!(class.activation(), krane(&format!("activation_{name}")));
        // Table 3 gives every other reaction an exponent of zero.
        let printed = match exponent {
            "" => 0.0,
            other => krane(&format!("pressure_{other}")),
        };
        assert_eq!(class.pressure_exponent(), printed);
    }
    assert_eq!(BASE_K, krane("base_temperature"));
    let kpa = (krane("base_pressure") + 14.695_949) * 6.894_757_3;
    assert!((BASE_KPA - kpa).abs() < 0.01, "{kpa}");
}

/// SciPy, with NASA's heats for hydrogen and C1 to C3 where the crate has FrankenSim's.
#[test]
fn a_second_solution_agrees() {
    let mut widest = [0.0_f64; 3];
    for (law, name) in [
        (RateLaw::Smith, "smith"),
        (PRINTED, "krane"),
        (
            RateLaw::Krane(KraneFactors {
                dehydrogenation: 2.0,
                cyclization: 1.2,
                cracking: 1.7,
            }),
            "krane-2-1.2-1.7",
        ),
    ] {
        for unit in UNITS.iter() {
            let outlets = unit.run(&law);
            let kept = |quantity: &str| -> f64 {
                let row = format!("{}\t{name}\t{quantity}\t", unit.name);
                let line = REFERENCE.lines().find_map(|l| l.strip_prefix(&row));
                line.unwrap().parse().unwrap()
            };
            for (i, outlet) in outlets.iter().enumerate() {
                let off = (outlet.kelvin - kept(&format!("outlet_{}", i + 1))).abs();
                widest[0] = widest[0].max(off);
            }
            let flows = outlets.last().unwrap().flows;
            let total: f64 = flows.iter().sum();
            for (lump, flow) in LUMPS.into_iter().zip(flows) {
                let off = 100.0 * (flow - kept(&name_of(lump))).abs() / total;
                widest[1] = widest[1].max(off);
            }
        }
    }
    for name in [DAYS[0], CCR] {
        let ours = set_on(unit(name));
        for (quantity, factor) in [
            ("dehydrogenation", ours.dehydrogenation),
            ("cyclization", ours.cyclization),
            ("cracking", ours.cracking),
        ] {
            let row = format!("{name}\tset\t{quantity}\t");
            let line = REFERENCE.lines().find_map(|l| l.strip_prefix(&row));
            let kept: f64 = line.unwrap().parse().unwrap();
            widest[2] = widest[2].max((factor / kept - 1.0).abs());
        }
    }
    let [kelvin, percent, factor] = widest;
    println!(
        "largest differences: {kelvin:.3} K, {percent:.4} mol% of a flow, {factor:.4} of a factor"
    );
    assert!(
        kelvin < 0.5 && percent < 0.02 && factor < 0.02,
        "{widest:?}"
    );
}

#[test]
fn atoms_and_heat_close() {
    for law in [RateLaw::Smith, PRINTED] {
        for unit in UNITS.iter() {
            let mut before = unit.feed;
            for (bed, after) in unit.beds.iter().zip(unit.run(&law)) {
                for element in 0..2 {
                    let kept = atoms(&after.flows, element) / atoms(&before, element);
                    assert!((kept - 1.0).abs() < 1e-12);
                }
                let heat = |kelvin, flows: &Flows| -> f64 {
                    let h = GAS.enthalpies(kelvin).unwrap();
                    h.iter().zip(flows).map(|(h, f)| h * f).sum()
                };
                let [into, out] = [heat(bed.inlet_k, &before), heat(after.kelvin, &after.flows)];
                assert!((into - out).abs() < 1e-9 * into.abs(), "{into} {out}");
                before = after.flows;
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// What the plants say about themselves
// ---------------------------------------------------------------------------------------------------------------------------

/// Carbon and hydrogen in the feed and the outlet's mole fractions each give the outlet's total flow. With each row one step
/// up, N6, N7, N8 and up, and A6, the two totals agree within 1% whatever the split of C8 and up. The naphthenes then come as
/// near the mean that the paper prints elsewhere as the isoparaffins come to theirs. The row labelled as naphthenes holds a
/// seventh of that mean.
#[test]
fn the_labels_of_four_feed_rows_are_one_step_off() {
    let mut found = Vec::new();
    for day in DAYS {
        let of_mean = |flow: f64, mean: &str| flow / at("arani", mean);
        let isoparaffins = ["6", "7", "8+"].map(|n| at(day, &format!("feed_ip{n}")));
        let isoparaffins = of_mean(isoparaffins.iter().sum(), "average_iso_paraffins");
        let [labelled, a6, a7, a8] = printed_rows(day);
        let as_labelled = of_mean(labelled, "average_naphthenes");
        for split in SPLITS {
            let feed = iranian(day, split).feed;
            let out = iranian_outlet(day, split);
            let mut printed = feed;
            printed[index(Lump::Naphthene(6))..].fill(0.0);
            for (lump, flow) in [
                (Lump::Naphthene(7), labelled),
                (Lump::Aromatic(6), a6),
                (Lump::Aromatic(7), a7),
                (Lump::Aromatic(8), a8),
            ] {
                printed[index(lump)] = flow;
            }
            let apart = |feed: &Flows| {
                let [carbon, hydrogen] = [0, 1].map(|e| atoms(feed, e) / atoms(&out, e));
                (hydrogen / carbon - 1.0).abs()
            };
            let [before, after] = [apart(&printed), apart(&feed)];
            let rings = sum(&feed, Lump::Naphthene, 6..=10);
            let rings = of_mean(rings, "average_naphthenes");
            println!(
                "{day}, {split:?}: totals from H and C {:.1}% apart as labelled, {:.1}% one step up; of the means: naphthenes {as_labelled:.2} and {rings:.2}, isoparaffins {isoparaffins:.2}",
                100.0 * before,
                100.0 * after
            );
            found.push([before, after, as_labelled, rings, isoparaffins]);
        }
    }
    for [before, after, as_labelled, rings, isoparaffins] in found {
        assert!(after < 0.01 && before > 2.0 * after, "{before} {after}");
        assert!(as_labelled < 0.15 && (rings - 1.0).abs() < 0.07, "{rings}");
        assert!((isoparaffins - 1.0).abs() < 0.07, "{isoparaffins}");
    }
}

/// A second paper describes a unit with the same three catalyst masses, and prints how its naphtha boils.
#[test]
fn the_iranian_oil_has_boiled_away_at_156_degrees() {
    for i in 1..=3 {
        let bed = format!("catalyst_{i}");
        assert_eq!(at("mohaddecy", &bed), at("arani", &bed));
    }
    assert_eq!(at("mohaddecy", "feed_boils_up_to"), 156.0);
}

/// How far the gas must cool to pay for the products that the plant itself reports.
#[test]
fn heat_of_reaction_from_the_plants_own_analyses() {
    let fall = |feed: &Flows, made: &Flows| {
        let [warm, cold] = [760.0, 740.0].map(|k| GAS.enthalpies(k).unwrap());
        let dot = |a: &Flows, b: &Flows| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let mean = std::array::from_fn(|i| feed[i] + made[i] / 2.0);
        let capacity = (dot(&mean, &warm) - dot(&mean, &cold)) / 20.0;
        let middle = std::array::from_fn(|i| (warm[i] + cold[i]) / 2.0);
        let heat = dot(made, &middle);
        (heat / capacity, heat / made[0] / 1000.0)
    };
    let mut found = Vec::new();
    for day in DAYS {
        for split in SPLITS {
            let unit = iranian(day, split);
            let out = iranian_outlet(day, split);
            let total = atoms(&unit.feed, 0) / atoms(&out, 0);
            let made = std::array::from_fn(|i| out[i] * total - unit.feed[i]);
            let (computed, per_hydrogen) = fall(&unit.feed, &made);
            let measured: f64 = unit.readings[..3].iter().map(|r| r.plant).sum();
            println!(
                "{day}, {split:?}: the analyses pay for {computed:.0} K, the thermometers show {measured:.0} K; {per_hydrogen:.0} kJ per mole of net hydrogen"
            );
            found.push((computed / measured, per_hydrogen));
        }
    }
    // The plant's analyses and thermometers disagree by 8 to 15%, so no model can meet both.
    for (share, per_hydrogen) in found {
        assert!((0.85..0.93).contains(&share), "{share}");
        assert!((71.0..89.0).contains(&per_hydrogen), "{per_hydrogen}");
    }

    let unit = continuous();
    let mut made = unit.feed.map(|f| -f);
    // The recycle passes through, so only the fresh oil is used up.
    let recycle = gas_of("recycle");
    let hydrogen = unit.feed[0];
    for (flow, share) in made.iter_mut().zip(recycle) {
        *flow += hydrogen * share / recycle[0];
    }
    for stream in ["rich_gas", "vapor", "lpg"] {
        let share = gas_of(stream);
        let mass: f64 = share
            .iter()
            .zip(LUMPS)
            .map(|(y, l)| y * molar_mass(l))
            .sum();
        let kmol = 1000.0 * at(CCR, &format!("{stream}_rate")) / mass;
        for (flow, y) in made.iter_mut().zip(share) {
            *flow += kmol * y;
        }
    }
    let kg = at(CCR, "reformate_rate") * 10.0;
    let mut add = |lump: Lump, percent: f64| made[index(lump)] += kg * percent / molar_mass(lump);
    // Between C6 and C8. The table seems to give the paraffins one row too low, and nothing in it can prove that.
    add(Lump::Paraffin(7), at(CCR, "reformate_paraffins"));
    add(Lump::Naphthene(7), at(CCR, "reformate_naphthenes"));
    for (n, percent) in [
        (6, at(CCR, "reformate_a6")),
        (7, at(CCR, "reformate_a7")),
        (8, eight("reformate")),
        (9, at(CCR, "reformate_a9")),
        (10, at(CCR, "reformate_a10")),
    ] {
        add(Lump::Aromatic(n), percent);
    }
    let (computed, per_hydrogen) = fall(&unit.feed, &made);
    let measured: f64 = (1..=4).map(|i| at(CCR, &format!("drop_{i}"))).sum();
    println!(
        "{CCR}: the analyses pay for {computed:.0} K, the thermometers show {measured:.0} K; {per_hydrogen:.0} kJ per mole of net hydrogen"
    );
    assert!((0.95..1.08).contains(&(computed / measured)), "{computed}");
    assert!((60.0..68.0).contains(&per_hydrogen), "{per_hydrogen}");
}

/// Smith's constants, as a thesis of 1971 prints them from the paper of 1959: ln k = offset - slope / T(°R).
#[test]
fn smiths_constants_are_the_printed_ones() {
    let smith = |quantity: &str| plant("reformer/smith", quantity);
    let printed = |step: &str, rankine: f64| {
        smith(&format!("{step}_offset")) - smith(&format!("{step}_slope")) / rankine
    };
    for rankine in [1_300.0, 1_400.0, 1_460.0] {
        let law = SmithRates::at_rankine(rankine);
        for (ours, theirs) in [
            (law.dehydrogenation, printed("dehydrogenation", rankine)),
            (
                law.aromatic_equilibrium,
                printed("aromatic_equilibrium", rankine),
            ),
            (law.ring_opening, printed("ring_opening", rankine)),
            (law.cracking, printed("cracking", rankine)),
            // The one that rises as it cools: slope / T - offset.
            (
                law.paraffin_equilibrium,
                -printed("paraffin_equilibrium", rankine),
            ),
        ] {
            assert!((ours.ln() - theirs).abs() < 1e-9, "{} {theirs}", ours.ln());
        }
    }
}

/// The slope of Smith's equilibrium constant holds a heat of reaction. It is NASA's, and three times the severity card's figure.
#[test]
fn smiths_equilibrium_holds_the_heat_of_dehydrogenation() {
    let [cold, hot] = [740.0, 800.0];
    let ln_k = |kelvin: f64| {
        SmithRates::at_rankine(1.8 * kelvin)
            .aromatic_equilibrium
            .ln()
    };
    let slope = 8.314_462_618e-3 * (ln_k(hot) - ln_k(cold)) / (1.0 / cold - 1.0 / hot);
    let h = GAS.enthalpies(770.0).unwrap();
    let nasa = (h[index(Lump::Aromatic(7))] + 3.0 * h[0] - h[index(Lump::Naphthene(7))]) / 1000.0;
    println!(
        "naphthene to aromatic at 770 K: {slope:.1} kJ/mol from Smith's constant, {nasa:.1} from the heats"
    );
    // The same heat as Smith printed it, in Btu per pound-mole.
    let printed = plant("reformer/smith", "dehydrogenation_heat") * 1.055_055_852 / 453.592_37;
    assert!((slope / nasa - 1.0).abs() < 0.05);
    assert!((slope / printed - 1.0).abs() < 0.005, "{slope} {printed}");
    assert!((printed / 3.0 - REACTION_HEAT_KJ_PER_MOL_H2).abs() < 0.1);
}

// ---------------------------------------------------------------------------------------------------------------------------
// The laws against the plants
// ---------------------------------------------------------------------------------------------------------------------------

fn compare(unit: &Unit, laws: &[(&str, RateLaw)]) {
    let models: Vec<_> = laws.iter().map(|(_, law)| unit.model(law)).collect();
    print!("\n{:<28}{:>9}", unit.name, "plant");
    for (name, _) in laws {
        print!("{name:>22}");
    }
    println!();
    for (i, reading) in unit.readings.iter().enumerate() {
        print!("  {:<26}{:>9.2}", reading.quantity, reading.plant);
        for model in &models {
            print!("{:>22.2}", model[i]);
        }
        println!();
    }
    print!("  {:<35}", "misses, root mean square");
    for model in &models {
        print!("{:>22.2}", root_mean_square(&unit.misses(model)));
    }
    println!();
}

/// Nothing is set. One miss is 5 K, 0.3 mol% of the outlet gas or 2 wt% of the reformate.
#[test]
fn the_laws_as_published() {
    for unit in UNITS.iter() {
        compare(
            unit,
            &[("Smith 1959", RateLaw::Smith), ("Krane 1959", PRINTED)],
        );
    }
    let paraffins = |law| unit(CCR).model(law)[4] / unit(CCR).readings[4].plant;
    // At 11 bar Smith's law cracks nearly every paraffin. Krane's leaves two thirds too many, and misses by a quarter less.
    assert!(paraffins(&RateLaw::Smith) < 0.05);
    assert!((1.5..1.8).contains(&paraffins(&PRINTED)));
    let [smith, krane] = [&RateLaw::Smith, &PRINTED].map(|law| unit(CCR).score(law));
    assert!((0.7..0.8).contains(&(krane / smith)), "{smith} {krane}");
    // At 27 bar neither is the better one: that turns on the split of C8 and up.
    println!("\nmisses, root mean square, by the split of C8 and up: Smith, Krane");
    let mut wins = [0, 0];
    for split in SPLITS {
        for day in DAYS {
            let unit = iranian(day, split);
            let [smith, krane] = [&RateLaw::Smith, &PRINTED].map(|law| unit.score(law));
            println!("  {split:?} {day}: {smith:.2} {krane:.2}");
            wins[usize::from(krane < smith)] += 1;
            assert!((1.0..2.3).contains(&smith) && (1.0..2.3).contains(&krane));
        }
    }
    assert!(wins[0] > 3 && wins[1] > 3, "{wins:?}");
}

/// Three factors set on one unit and judged on the other.
#[test]
fn factors_set_on_one_unit_help_the_other() {
    let [iran, ccr] = [DAYS[0], CCR].map(|name| set_on(unit(name)));
    println!("set on {}: {iran:.2?}\nset on {CCR}: {ccr:.2?}", DAYS[0]);
    for unit in UNITS.iter() {
        compare(
            unit,
            &[
                ("as published", PRINTED),
                ("set on day 77", RateLaw::Krane(iran)),
                ("set on pashikanti", RateLaw::Krane(ccr)),
            ],
        );
    }
    // The simplest guess for the other plant copies the three falls of day 77 and is 34 K off. The model set on day 77 is 10 K off.
    let [from, to] = [DAYS[0], CCR].map(|name| &unit(name).readings[..3]);
    let mean = |falls: Vec<f64>| {
        falls
            .iter()
            .zip(to)
            .map(|(f, r)| (f - r.plant).abs())
            .sum::<f64>()
            / 3.0
    };
    let copy = mean(from.iter().map(|r| r.plant).collect());
    let model = mean(unit(CCR).model(&RateLaw::Krane(iran))[..3].to_vec());
    println!(
        "the first three falls at {CCR}: a copy of day 77 is {copy:.1} K off, the model set on it {model:.1}"
    );
    assert!((copy - 34.3).abs() < 0.1 && model < 11.0);
    // Both ask for the same cyclization within 5% and the same cracking within a fifth. Dehydrogenation differs by half.
    assert!((iran.cyclization / ccr.cyclization - 1.0).abs() < 0.05);
    assert!((iran.cracking / ccr.cracking - 1.0).abs() < 0.2);
    assert!((1.4..1.7).contains(&(ccr.dehydrogenation / iran.dehydrogenation)));
}

/// The same for every split of the Iranian feed's heavy end, which no paper prints.
#[test]
fn that_help_does_not_hang_on_the_split_of_the_heavy_end() {
    let published = unit(CCR).score(&PRINTED);
    let ccr = RateLaw::Krane(set_on(unit(CCR)));
    let mut worse = Vec::new();
    println!("misses, root mean square: as published, with factors from the other unit");
    for split in SPLITS {
        let iran = RateLaw::Krane(set_on(&iranian(DAYS[0], split)));
        let score = unit(CCR).score(&iran);
        println!("  {split:?} day 77 to {CCR}: {published:.2} {score:.2}");
        // Half of the miss is gone whatever the split.
        assert!(score < 0.55 * published, "{split:?}: {score}");
        for day in DAYS {
            let unit = iranian(day, split);
            let [before, after] = [unit.score(&PRINTED), unit.score(&ccr)];
            println!("  {split:?} {CCR} to {day}: {before:.2} {after:.2}");
            if after > 0.9 * before {
                worse.push((split, day));
            }
        }
    }
    // The other way round one case in twelve gets worse, with a heavier oil than this one can be.
    assert_eq!(worse, [(SPLITS[3], DAYS[2])]);
}

/// Operators hold a reformer steady. Within one unit the best guess is the new feed plus what the beds made on day 77, with
/// day 77's temperatures. It misses by 0.6 of what the model does, or less. Repeating day 77's outlet is no fair rival: the
/// recycle gas has changed, and the model is told so.
#[test]
fn within_one_unit_the_last_make_is_the_better_guess() {
    println!(
        "misses, root mean square: the model set on day 77; day 77's make added; day 77 repeated"
    );
    for split in SPLITS {
        let first = iranian(DAYS[0], split);
        let iran = RateLaw::Krane(set_on(&first));
        let out = iranian_outlet(DAYS[0], split);
        let total = atoms(&first.feed, 0) / atoms(&out, 0);
        let before: Vec<f64> = first.readings.iter().map(|r| r.plant).collect();
        for day in &DAYS[1..] {
            let unit = iranian(day, split);
            let flows: Flows =
                std::array::from_fn(|i| (unit.feed[i] + out[i] * total - first.feed[i]).max(0.0));
            let guess = [&before[..3], &outlet_percent(&flows)].concat();
            let [make, repeat] = [&guess, &before].map(|g| root_mean_square(&unit.misses(g)));
            let model = unit.score(&iran);
            println!("  {split:?} {day}: {model:.2}; {make:.2}; {repeat:.2}");
            assert!(make < 0.65 * model && model < 1.7, "{day}: {model} {make}");
        }
    }
}

#[test]
fn a_train_refuses_what_its_data_do_not_cover() {
    let unit = unit(DAYS[0]);
    let with = |change: fn(&mut Flows, &mut Bed), law: &RateLaw| {
        let (mut feed, mut bed) = (unit.feed, unit.beds[0]);
        change(&mut feed, &mut bed);
        run_train(&GAS, law, &feed, &[bed]).unwrap_err()
    };
    let outside: [fn(&mut Flows, &mut Bed); 4] = [
        |_, bed| bed.inlet_k = 700.0,
        |_, bed| bed.inlet_k = f64::NAN,
        |_, bed| bed.pressure_kpa = 400.0,
        // Paraffins alone over far too much catalyst: cracking heats the bed out of the range.
        |feed, bed| {
            feed[index(Lump::Naphthene(6))..].fill(0.0);
            bed.catalyst_kg = 1e6;
            bed.inlet_k = 800.0;
        },
    ];
    for change in outside {
        let error = with(change, &PRINTED);
        assert_eq!(error.refusal_code(), Some(110), "{error}");
    }
    let invalid: [fn(&mut Flows, &mut Bed); 4] = [
        |feed, _| feed[0] = 0.0,
        |feed, _| feed[3] = -1.0,
        |feed, _| feed[6..].fill(0.0),
        |_, bed| bed.catalyst_kg = 0.0,
    ];
    for change in invalid {
        let error = with(change, &PRINTED);
        assert!(
            matches!(error, ReformerError::InvalidCard { .. }),
            "{error}"
        );
    }
    let backwards = RateLaw::Krane(KraneFactors {
        cracking: -1.0,
        ..KraneFactors::PRINTED
    });
    assert!(matches!(
        with(|_, _| (), &backwards),
        ReformerError::InvalidCard { .. }
    ));
}
