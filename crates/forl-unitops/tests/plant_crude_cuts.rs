//! Do the cuts that every tower starts from have the densities of real ones? 37 crudes, cut by cut, as Stratiev and others print them
//! (Energies 2022, 15, 7765, supplement). The rule was written on the bead (RC-33.20) before anything was calculated:
//!
//! 1. one Watson factor for all cuts is good enough at a root mean square of at most 0.010 g/cm³, and if it beats a typical crude in two thirds;
//! 2. a typical shape of the factor, taken from all other crudes, replaces it if it misses by a fifth less and is better in two thirds;
//! 3. and 4. the sulfur of the cuts, and whether the tables add up, are reported.
//!
//! Lines that begin with `{"part"` go into the log of `scripts/e2e/rc_33_crude_cuts.sh`.

mod plant;

use forl_unitops::crude::cuts::{Cuts, GRAVITY_RANGE, WATER_KG_M3, WATSON_SHAPE, heat};
use std::collections::BTreeMap;

const PRINTED: &str = include_str!("../../../tests/fixtures/plant/crude_cuts.tsv");
const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/crude_cuts_reference.tsv");
/// g/cm³.
const WATER: f64 = WATER_KG_M3 / 1_000.0;
/// Where everything has boiled, °C. Nothing is printed above 550.
const END_C: f64 = 900.0;
/// A density this far from the mean of both neighbors is a slip of the print, g/cm³.
const SLIP: f64 = 0.05;
const BANDS: [(&str, f64, f64, f64); 3] = [
    ("naphtha", 70.0, 180.0, 3.0),
    ("middle distillate", 180.0, 360.0, 1.7),
    ("gas oil", 380.0, 550.0, 1.5),
];

/// °C. The residue has no upper end.
type Cut = [f64; 2];
type Cells = Vec<(Cut, f64)>;

#[derive(Clone, Debug, Default)]
struct Crude {
    name: &'static str,
    yields: Cells,
    density: Cells,
    sulfur: Cells,
    /// Density and sulfur of the whole.
    whole: [f64; 2],
}

fn number(cell: &str) -> Option<f64> {
    (cell != "-").then(|| cell.replace(',', ".").parse().expect("a number"))
}

fn borders(cells: &str) -> Vec<Cut> {
    let end = |t: &str| {
        if t.is_empty() {
            f64::INFINITY
        } else {
            t.parse().expect("a border")
        }
    };
    cells
        .split(' ')
        .map(|c| c.split_once('-').expect("two ends"))
        .map(|(a, b)| [end(a), end(b)])
        .collect()
}

/// The densities or sulfurs of one crude, with the readings that were fixed on the bead before the calculation.
fn read(name: &str, cuts: &[Cut], cells: &str) -> Cells {
    let mut values: Vec<_> = cells.split(' ').map(number).collect();
    if name == "Caspian H" {
        // Printed one column too far to the left.
        assert_eq!(values.pop(), Some(None));
        values.insert(0, None);
    }
    let mut cuts = cuts.to_vec();
    // One cell for what boils between 70 and 110 °C.
    if values[1].is_some() != values[2].is_some() {
        let one = values.remove(1);
        values[1] = one.or(values[1]);
        cuts.splice(1..3, [[70.0, 110.0]]);
    }
    let row = cuts.into_iter().zip(values);
    row.filter_map(|(cut, v)| Some((cut, v?))).collect()
}

fn crudes() -> Vec<Crude> {
    let mut heads = BTreeMap::new();
    let mut found: Vec<Crude> = Vec::new();
    for line in PRINTED.lines().skip(1) {
        let cells: Vec<&'static str> = line.split('\t').collect();
        let [nr, name, quantity, _, printed] = cells[..] else {
            panic!("five columns: {line}");
        };
        if nr == "0" {
            heads.insert(quantity, borders(printed));
            continue;
        }
        let nr: usize = nr.parse().expect("a number");
        if found.len() < nr {
            found.push(Crude {
                name,
                ..Crude::default()
            });
        }
        let crude = &mut found[nr - 1];
        assert_eq!(crude.name, name);
        match quantity {
            "whole" => {
                let mut two = printed.split(' ').map(|c| number(c).expect("a number"));
                crude.whole = [two.next().unwrap(), two.next().unwrap()];
            }
            "yield" => {
                let values = printed.split(' ').map(|c| number(c).expect("a yield"));
                crude.yields = heads["yield"].iter().copied().zip(values).collect();
            }
            "density" => crude.density = read(name, &heads["density"], printed),
            _ => crude.sulfur = read(name, &heads["sulfur"], printed),
        }
    }
    found
}

/// Crudes that count as one among "all others": they share a name, or both come from Kuwait.
fn family(name: &str) -> &str {
    if ["KEB", "Kuwait L"].contains(&name) {
        return "Kuwait";
    }
    let first = name.split(' ').next().unwrap().trim_end_matches(['1', '2']);
    if ["Arab", "Basrah", "CPC", "Kazakh"].contains(&first) {
        first
    } else {
        name
    }
}

/// The mean over all crudes that are no relatives of `name`. Relatives of each other count as one.
fn mean_of_others(name: &str, crudes: &[Crude], value: impl Fn(usize) -> Option<f64>) -> f64 {
    let mut families: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for (i, crude) in crudes.iter().enumerate() {
        if family(crude.name) != family(name)
            && let Some(v) = value(i)
        {
            families.entry(family(crude.name)).or_default().push(v);
        }
    }
    let mean = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len() as f64;
    families.values().map(mean).sum::<f64>() / families.len() as f64
}

impl Crude {
    fn curve(&self) -> Vec<[f64; 2]> {
        let total: f64 = self.yields.iter().map(|y| y.1).sum();
        // What the yields lack is gas.
        let mut below = 1.0 - total / 100.0;
        let mut curve = vec![[0.0, 0.0]];
        for (cut, percent) in &self.yields {
            below += percent / 100.0;
            if cut[1].is_infinite() {
                curve.push([END_C, 1.0]);
            } else if below > curve[curve.len() - 1][1] + 1e-12 {
                curve.push([cut[1], below]);
            }
        }
        curve
    }

    /// One Watson factor for the whole crude, in cuts of 10 K. The density given here is a stand-in and drops out below. It has to keep
    /// every cut inside the ranges that `Cuts` takes. One of these two does for each of the 37 crudes, and no single one for all.
    fn alike(&self) -> Cuts {
        let sliced = |stand_in: f64| {
            let slices =
                Cuts::measured(&self.curve(), 1.0, &[[END_C + 1.0, stand_in]], 10.0, 600.0);
            slices.ok().map(|cuts| (cuts, stand_in))
        };
        let (mut cuts, stand_in) = [0.86, 0.89].into_iter().find_map(sliced).expect("a crude");
        let part = self.whole[0] / WATER / stand_in;
        cuts.gravity.iter_mut().for_each(|g| *g *= part);
        cuts
    }

    fn twin(&self) -> Result<Cuts, forl_unitops::crude::CrudeError> {
        Cuts::new(&self.curve(), 1.0, 1e-3 / self.whole[0], 10.0)
    }

    fn slips(&self) -> Vec<Cut> {
        let known: Vec<_> = self.density.iter().filter(|d| d.0[1].is_finite()).collect();
        known
            .windows(3)
            .filter(|w| (w[1].1 - (w[0].1 + w[2].1) / 2.0).abs() > SLIP)
            .map(|w| w[1].0)
            .collect()
    }

    fn measured(&self, cut: Cut) -> Option<f64> {
        let found = self.density.iter().find(|d| d.0 == cut)?;
        (!self.slips().contains(&cut)).then_some(found.1)
    }

    fn judged(&self) -> Vec<(Cut, f64)> {
        let slips = self.slips();
        let mut cuts = self.density.clone();
        cuts.retain(|(c, _)| c[0] >= 70.0 && c[1].is_finite() && !slips.contains(c));
        cuts
    }
}

/// Mass and volume of what boils inside a printed cut, and from them its density in g/cm³.
fn of(cuts: &Cuts, gravity: &[f64], cut: Cut) -> f64 {
    let (mut kg, mut volume) = (0.0, 0.0);
    for i in 0..gravity.len() {
        if cuts.edges_c[i] > cut[0] - 1e-6 && cuts.edges_c[i] < cut[1] - 1e-6 {
            kg += cuts.kg_h[i];
            volume += cuts.kg_h[i] / gravity[i];
        }
    }
    kg / volume * WATER
}

/// Gravities whose Watson factors have this shape and whose volumes add up to the crude's.
fn shaped(alike: &Cuts, ratio: impl Fn(f64) -> f64) -> Vec<f64> {
    let boiling = alike.boiling_k.iter().zip(&alike.gravity);
    let raw: Vec<f64> = boiling.map(|(k, g)| g / ratio(k - 273.15)).collect();
    let sum = |g: &[f64]| -> f64 { alike.kg_h.iter().zip(g).map(|(m, g)| m / g).sum() };
    let part = sum(&raw) / sum(&alike.gravity);
    raw.iter().map(|g| g * part).collect()
}

/// All that the rule asks for, once for every crude.
struct Study {
    crudes: Vec<Crude>,
    alike: Vec<Cuts>,
    cuts: Vec<Cut>,
}

impl Study {
    fn new() -> Self {
        let crudes = crudes();
        let alike = crudes.iter().map(Crude::alike).collect();
        // The first crude has a density in every cut.
        let cuts = crudes[0].density.iter().map(|d| d.0).collect();
        Self {
            crudes,
            alike,
            cuts,
        }
    }

    /// Upper end of each cut and the mean ratio of its Watson factor to its crude's, in all crudes but the relatives of `name`.
    fn shape(&self, name: &str) -> Vec<[f64; 2]> {
        let mut shape: Vec<[f64; 2]> = self
            .cuts
            .iter()
            .map(|&cut| {
                let ratio = mean_of_others(name, &self.crudes, |i| {
                    let density = self.crudes[i].measured(cut)?;
                    Some(of(&self.alike[i], &self.alike[i].gravity, cut) / density)
                });
                [cut[1], ratio]
            })
            .collect();
        let gap = shape.iter().position(|s| s[0] == 390.0).expect("a cut");
        let mean = (shape[gap - 1][1] + shape[gap][1]) / 2.0;
        shape.insert(gap, [380.0, mean]);
        shape
    }

    fn typical(&self, i: usize, cut: Cut) -> f64 {
        let mean = |cut: Cut| {
            mean_of_others(self.crudes[i].name, &self.crudes, |j| {
                self.crudes[j].measured(cut)
            })
        };
        if cut != [70.0, 110.0] {
            return mean(cut);
        }
        let parts = [[70.0, 100.0], [100.0, 110.0]];
        let cuts = &self.alike[i];
        let (mut kg, mut volume) = (0.0, 0.0);
        for part in parts {
            let inside = cuts
                .edges_c
                .iter()
                .zip(&cuts.kg_h)
                .filter(|(e, _)| **e > part[0] - 1e-6 && **e < part[1] - 1e-6);
            let mass: f64 = inside.map(|(_, m)| m).sum();
            kg += mass;
            volume += mass / mean(part);
        }
        kg / volume
    }

    fn sulfur(&self, i: usize, cut: Cut) -> f64 {
        let crude = &self.crudes[i];
        let log = |cut: Cut| {
            mean_of_others(crude.name, &self.crudes, |j| {
                let other = &self.crudes[j];
                let found = other.sulfur.iter().find(|s| s.0 == cut)?;
                Some((found.1 / other.whole[1]).ln())
            })
        };
        let mean = if cut == [70.0, 110.0] {
            (log([70.0, 100.0]) + log([100.0, 110.0])) / 2.0
        } else {
            log(cut)
        };
        crude.whole[1] * mean.exp()
    }

    /// Foretold density of each printed cut, by one factor and by the shape of all others.
    fn foretold(&self, i: usize) -> [Vec<f64>; 2] {
        let (crude, alike) = (&self.crudes[i], &self.alike[i]);
        let shape = self.shape(crude.name);
        let by_shape = shaped(alike, |c| shape[shape.partition_point(|s| s[0] <= c)][1]);
        [&alike.gravity, &by_shape].map(|g| {
            let cuts = crude.density.iter();
            cuts.map(|d| of(alike, g, d.0)).collect()
        })
    }
}

fn rms(misses: &[f64]) -> f64 {
    (misses.iter().map(|m| m * m).sum::<f64>() / misses.len() as f64).sqrt()
}

fn log(part: usize, crude: &str, quantity: &str, numbers: [Option<f64>; 3], ok: bool) {
    let [measured, foretold, rival] =
        numbers.map(|n| n.map_or("null".to_owned(), |n| format!("{n:.6}")));
    println!(
        r#"{{"part":{part},"crude":"{crude}","quantity":"{quantity}","measured":{measured},"foretold":{foretold},"rival":{rival},"ok":{ok}}}"#
    );
}

#[test]
fn the_printed_tables_are_whole() {
    let crudes = crudes();
    assert_eq!(crudes.len(), 37);
    let printed = PRINTED.lines().filter(|l| !l.starts_with("0\t")).skip(1);
    let numbers = printed
        .flat_map(|l| l.rsplit('\t').next().unwrap().split(' '))
        .filter(|c| *c != "-")
        .count();
    assert_eq!(numbers, 2_530);
    let mut slips = Vec::new();
    for crude in &crudes {
        let total: f64 = crude.yields.iter().map(|y| y.1).sum();
        assert!((95.0..=100.5).contains(&total), "{} {total}", crude.name);
        for cells in [&crude.yields, &crude.density, &crude.sulfur] {
            // Each cut begins where the one before ends. No density and no sulfur is printed for 360 to 380 °C, and Kuwait L has one empty
            // cell between two others.
            for pair in cells.windows(2) {
                let gap = [pair[0].0[1], pair[1].0[0]];
                let known =
                    gap == [360.0, 380.0] || (crude.name, gap) == ("Kuwait L", [540.0, 550.0]);
                assert!(gap[0] == gap[1] || known, "{} {gap:?}", crude.name);
            }
        }
        assert!(crude.density.iter().all(|d| (0.6..1.2).contains(&d.1)));
        assert!(crude.sulfur.iter().all(|s| s.1 > 0.0 && s.1 < 10.0));
        slips.extend(crude.slips().into_iter().map(|c| (crude.name, c)));
    }
    // 0.738 at 240 to 260 °C, between 0.825 and 0.858. The rule also calls the cut after it a slip, because this one is its neighbor.
    assert_eq!(
        slips,
        [("Prinos", [240.0, 260.0]), ("Prinos", [260.0, 280.0])]
    );
    let merged = |cells: fn(&Crude) -> &Cells| -> Vec<&str> {
        let has = crudes
            .iter()
            .filter(|c| cells(c).iter().any(|d| d.0 == [70.0, 110.0]));
        has.map(|c| c.name).collect()
    };
    let six = ["Oryx", "Okwuib", "Varandey", "Aseng", "Kumkol", "Bonga"];
    assert_eq!(merged(|c| &c.density), six);
    assert_eq!(
        merged(|c| &c.sulfur),
        ["Oryx", "Okwuib", "Varandey", "Aseng", "Bonga"]
    );
}

#[test]
fn a_second_calculation_gives_the_same_densities() {
    let study = Study::new();
    let head = borders(
        REFERENCE
            .lines()
            .next()
            .unwrap()
            .rsplit('\t')
            .next()
            .unwrap(),
    );
    assert_eq!(head, study.cuts);
    let theirs: BTreeMap<(&str, &str), Vec<f64>> = REFERENCE
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            let values = cells[2].split(' ').filter_map(number).collect();
            ((cells[0], cells[1]), values)
        })
        .collect();
    assert_eq!(theirs.len(), 37 * 5);
    let (mut worst, mut compared) = (0.0_f64, 0);
    for (i, crude) in study.crudes.iter().enumerate() {
        let twin = shaped(&study.alike[i], |c| {
            WATSON_SHAPE[WATSON_SHAPE.partition_point(|s| s[0] <= c)][1]
        });
        let [one, shape] = study.foretold(i);
        let cuts = || crude.density.iter().map(|d| d.0);
        let typical = cuts().map(|c| study.typical(i, c)).collect();
        let sulfur = crude.sulfur.iter().map(|s| study.sulfur(i, s.0)).collect();
        // The twin's own cuts, or, where it refuses the crude, what they would be.
        let twins = match crude.twin() {
            Ok(own) => cuts().map(|c| of(&own, &own.gravity, c)).collect(),
            Err(_) => cuts().map(|c| of(&study.alike[i], &twin, c)).collect(),
        };
        let ours: [(&str, Vec<f64>); 5] = [
            ("one_factor", one),
            ("typical_crude", typical),
            ("typical_shape", shape),
            ("twin", twins),
            ("sulfur", sulfur),
        ];
        for (quantity, ours) in ours {
            let theirs = &theirs[&(crude.name, quantity)];
            assert_eq!(theirs.len(), ours.len(), "{} {quantity}", crude.name);
            for (a, b) in ours.iter().zip(theirs) {
                // The table has six decimals, and some sulfurs are as small as 0.001%.
                let gap = if quantity == "sulfur" {
                    (a - b).abs()
                } else {
                    (a / b - 1.0).abs()
                };
                worst = worst.max(gap);
                compared += 1;
            }
        }
    }
    println!("{compared} numbers, largest difference {worst:.1e}");
    assert!(compared > 4_000 && worst < 2e-6, "{compared} {worst}");
}

/// Part 1 fails and part 2 holds, whether or not the crudes that the older laws refused are counted.
#[test]
fn a_typical_shape_replaces_one_factor_for_all_cuts() {
    let study = Study::new();
    let mut rows = Vec::new();
    for (i, crude) in study.crudes.iter().enumerate() {
        let [one, shape] = study.foretold(i);
        let judged = crude.judged();
        let at = |c: Cut| crude.density.iter().position(|d| d.0 == c).unwrap();
        let misses = [
            judged.iter().map(|&(c, d)| one[at(c)] - d).collect(),
            judged
                .iter()
                .map(|&(c, d)| study.typical(i, c) - d)
                .collect(),
            judged.iter().map(|&(c, d)| shape[at(c)] - d).collect(),
        ];
        let [a, b, c] = misses.each_ref().map(|m: &Vec<f64>| rms(m));
        log(
            1,
            crude.name,
            "density_rms_g_cm3",
            [None, Some(a), Some(b)],
            a < b,
        );
        log(
            2,
            crude.name,
            "density_rms_g_cm3",
            [None, Some(c), Some(a)],
            c < a,
        );
        // Under the older limits, with one factor: gravities of 0.64 to 1.00.
        let within = study.alike[i]
            .gravity
            .iter()
            .all(|g| (0.64..=1.0).contains(g));
        rows.push((within, misses));
    }
    for (title, all, crudes, cuts) in [("accepted", false, 28, 584), ("all", true, 37, 765)] {
        let part: Vec<_> = rows.iter().filter(|r| all || r.0).map(|r| &r.1).collect();
        let total = [0, 1, 2].map(|k| {
            let every: Vec<f64> = part.iter().flat_map(|m| m[k].iter().copied()).collect();
            (rms(&every), every.len())
        });
        let better = |a: usize, b: usize| part.iter().filter(|m| rms(&m[a]) < rms(&m[b])).count();
        let [(one, n), (typical, _), (shape, _)] = total;
        println!(
            "{title}: {} crudes, {n} cuts: one factor {one:.4}, typical crude {typical:.4}, typical shape {shape:.4} g/cm³; one factor beats the typical crude in {}, the shape beats one factor in {}",
            part.len(),
            better(0, 1),
            better(2, 0)
        );
        assert_eq!((part.len(), n), (crudes, cuts));
        assert!(one > 0.010 && 3 * better(0, 1) < 2 * crudes, "{one}");
        assert!(shape < 0.8 * one && 3 * better(2, 0) >= 2 * crudes);
        log(
            1,
            title,
            "density_rms_g_cm3",
            [None, Some(one), Some(typical)],
            false,
        );
        log(
            2,
            title,
            "density_rms_g_cm3",
            [None, Some(shape), Some(one)],
            true,
        );
    }
}

#[test]
fn the_twins_shape_is_the_mean_of_these_crudes() {
    let study = Study::new();
    let found = study.shape("none of them");
    assert_eq!(found.len(), WATSON_SHAPE.len());
    for (ours, twin) in found.iter().zip(&WATSON_SHAPE) {
        assert_eq!(ours[0], twin[0]);
        assert!((ours[1] - twin[1]).abs() < 5.1e-5, "{ours:?} {twin:?}");
    }
    // The twin takes all of them.
    let heaviest = |c: &Crude| {
        let cuts = c.twin().unwrap_or_else(|why| panic!("{}: {why}", c.name));
        cuts.gravity.into_iter().fold(0.0, f64::max)
    };
    let most = study.crudes.iter().map(heaviest).fold(0.0, f64::max);
    println!("the heaviest cut of all has a gravity of {most:.4}");
    assert!((most - 1.0756).abs() < 1e-4, "{most}");
}

#[test]
fn a_typical_distribution_foretells_the_sulfur_of_gas_oil_only() {
    let study = Study::new();
    for (band, low, high, most) in BANDS {
        let (mut own, mut rival) = (Vec::new(), Vec::new());
        for (i, crude) in study.crudes.iter().enumerate() {
            for &(cut, s) in &crude.sulfur {
                if cut[0] >= low && cut[1] <= high {
                    own.push((study.sulfur(i, cut) / s).ln());
                    rival.push((crude.whole[1] / s).ln());
                }
            }
        }
        let (own, rival) = (rms(&own).exp(), rms(&rival).exp());
        println!("{band}: off by a factor of {own:.2}; as much as in the crude: {rival:.2}");
        assert!(own < most && own < rival, "{band}: {own} {rival}");
        let usable = own <= 1.5;
        assert_eq!(usable, band == "gas oil");
        log(
            3,
            band,
            "sulfur_error_factor",
            [None, Some(own), Some(rival)],
            usable,
        );
    }
}

/// The cuts' volumes and sulfur beside what is printed for the whole crude. Gaps are filled from the neighbors, by boiling point.
#[test]
fn the_tables_add_up_to_the_crudes() {
    let study = Study::new();
    let mut off = [Vec::new(), Vec::new()];
    for (crude, alike) in study.crudes.iter().zip(&study.alike) {
        for (k, quantity) in ["density", "sulfur"].into_iter().enumerate() {
            let mut cells = [&crude.density, &crude.sulfur][k].clone();
            if k == 0 {
                let slips = crude.slips();
                cells.retain(|c| !slips.contains(&c.0));
            }
            if cells.last().unwrap().0[1].is_finite() {
                println!("{}: no {quantity} for the residue", crude.name);
                continue;
            }
            let known: Vec<[f64; 2]> = (0..alike.kg_h.len())
                .filter_map(|i| {
                    let c = alike.edges_c[i];
                    let cell = cells
                        .iter()
                        .find(|d| c > d.0[0] - 1e-6 && c < d.0[1] - 1e-6)?;
                    Some([alike.boiling_k[i], cell.1])
                })
                .collect();
            let value = |k: f64| {
                let i = known.partition_point(|p| p[0] < k);
                if i == 0 || i == known.len() {
                    return known[i.min(known.len() - 1)][1];
                }
                let ([a, u], [b, v]) = (known[i - 1], known[i]);
                u + (v - u) * (k - a) / (b - a)
            };
            let sum = |f: &dyn Fn(f64) -> f64| -> f64 {
                let cuts = alike.boiling_k.iter().zip(&alike.kg_h);
                cuts.map(|(&k, m)| m * f(value(k))).sum()
            };
            let found = if k == 0 {
                1.0 / sum(&|d| 1.0 / d)
            } else {
                sum(&|s| s)
            };
            let printed = crude.whole[k];
            log(
                4,
                crude.name,
                quantity,
                [Some(printed), Some(found), None],
                true,
            );
            off[k].push((found / printed, crude.name));
        }
    }
    for (k, quantity) in ["density", "sulfur"].into_iter().enumerate() {
        off[k].sort_by(|a, b| a.0.total_cmp(&b.0));
        let (low, high) = (off[k][0], off[k][off[k].len() - 1]);
        println!(
            "{quantity}: cuts over crude from {low:.3?} to {high:.3?}, {} crudes",
            off[k].len()
        );
    }
    // Volumes close within 2%. Sulfur closes within a sixth, but for three light crudes.
    assert!(off[0].iter().all(|r| (0.98..1.02).contains(&r.0)));
    let far = off[1].iter().filter(|r| !(0.86..1.16).contains(&r.0));
    let far: Vec<_> = far.map(|r| r.1).collect();
    assert_eq!(far, ["Kazakh1", "Kazakh2", "El Sharara"]);
}

/// Urals has a density for every cut but 360 to 380 °C, where the mean of its neighbors stands in.
#[test]
fn a_measured_crude_keeps_its_densities() {
    let urals = &crudes()[0];
    assert_eq!(urals.name, "Urals");
    let mut cells: Vec<[f64; 2]> = urals
        .density
        .iter()
        .map(|(cut, d)| [cut[1].min(END_C + 1.0), d / WATER])
        .collect();
    let gap = cells.iter().position(|c| c[0] == 390.0).unwrap();
    cells.insert(gap, [380.0, (cells[gap - 1][1] + cells[gap][1]) / 2.0]);
    let curve = urals.curve();
    let cuts = Cuts::measured(&curve, 5.0e5, &cells, 10.0, 600.0).expect("a crude");
    for &(cut, printed) in &urals.density {
        let found = of(&cuts, &cuts.gravity, cut);
        assert!((found / printed - 1.0).abs() < 1e-12, "{cut:?} {found}");
    }
    let whole = 5.0e5 / cuts.m3_h() / 1_000.0;
    println!(
        "Urals from its cuts: {whole:.4} g/cm³, printed {}",
        urals.whole[0]
    );
    assert!((whole / urals.whole[0] - 1.0).abs() < 2e-3);
    // Its own factor stays within 0.2% of the one from the printed density of the whole.
    assert!((cuts.watson / urals.twin().unwrap().watson - 1.0).abs() < 2e-3);

    let refuse = |cells: &[[f64; 2]], code: u32| {
        let refused = Cuts::measured(&curve, 5.0e5, cells, 10.0, 600.0).expect_err("a refusal");
        assert_eq!(
            refused.refusal_code().map(u32::from),
            Some(code),
            "{refused}"
        );
    };
    refuse(&[], 902);
    refuse(&cells[..cells.len() - 1], 902);
    let changed = |i: usize, cell: [f64; 2]| {
        let mut other = cells.clone();
        other[i] = cell;
        other
    };
    refuse(&changed(3, [100.0, 0.75]), 902);
    refuse(&changed(3, [130.0, f64::NAN]), 902);
    refuse(&changed(3, [130.0, -0.75]), 902);
    refuse(&changed(cells.len() - 1, [901.0, 1.10]), 106);
    refuse(&changed(0, [70.0, 0.60]), 106);
}

/// Outside the oils with which the law for heat was compared, the nearest of them stands in.
#[test]
fn a_cut_beyond_the_heat_laws_oils_gets_the_heat_of_the_nearest() {
    for kelvin in [300.0, 450.0, 640.0] {
        assert_eq!(heat(kelvin, GRAVITY_RANGE[1]), heat(kelvin, 1.0));
        assert_eq!(heat(kelvin, GRAVITY_RANGE[0]), heat(kelvin, 0.64));
        assert!(heat(kelvin, 0.65).liquid < heat(kelvin, 0.64).liquid);
        assert!(heat(kelvin, 0.99).liquid > heat(kelvin, 1.0).liquid);
    }
    // The Bureau calls 0 to 15 °API the range of petroleum asphalts, and the one whose heat it measured lies inside.
    let bureau = |quantity: &str| plant::plant("oil/nbs-1929", quantity);
    let [heaviest, lightest] =
        ["asphalt_api_from", "asphalt_api_to"].map(|q| 141.5 / (131.5 + bureau(q)));
    assert!((GRAVITY_RANGE[1] - heaviest).abs() < 1e-3, "{heaviest}");
    assert!((lightest..heaviest).contains(&bureau("asphalt_gravity")));
}
