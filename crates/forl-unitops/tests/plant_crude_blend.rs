//! Is the sulfur of a real vacuum gas oil foretold from the day's crude blend?
//!
//! The refinery in Burgas ran eleven crudes and an imported residue within 76 days and measured the sulfur of its hydrotreater's feed on 24
//! of them. The rule was written on RC-33.24 before a measured value was read. Part 1 blends each crude's laboratory cuts from 360 to
//! 540 °C. Part 2 knows only the sulfur of each whole crude and spreads it as the 37 crudes of `plant_crude_cuts` do on average. The rivals are a copy of
//! the last measurement, and the blend's sulfur times the ratio of the first measured day.
//!
//! Neither part holds: the ratio is nearer than both. FORL has no blend of crudes in `src`, so the sums stand here, and
//! `scripts/plant/crude_blend_reference.py` does them a second time.
use std::collections::BTreeMap;

const FEEDS: usize = 12;
const RESIDUE: usize = 11;
/// wt% of sulfur. The standard error of the authors' equation 9 (2.59 °C) over its slope for sulfur (16.4713 °C per wt%).
const TOLERANCE: f64 = 2.59 / 16.4713;
/// Feeds with relatives among the 37 crudes, by the family's name. Relatives take no part in a feed's typical crude.
const RELATIVES: [(&str, &str); 8] = [
    ("Urals", "Urals"),
    ("KEBCO", "Urals"),
    ("LSCO", "LSCO"),
    ("CPC", "CPC"),
    ("Helm", "Helm"),
    ("Basrah Med", "Basrah"),
    ("Arab Light", "Arab"),
    ("Kirkuk AR", "Kirkuk"),
];

type PerFeed = [f64; FEEDS];

fn rows(text: &'static str) -> Vec<Vec<&'static str>> {
    text.lines().map(|l| l.split('\t').collect()).collect()
}

fn ends(cut: &str) -> [f64; 2] {
    let (a, b) = cut.split_once('-').unwrap();
    [a, b].map(|t| t.parse().unwrap_or(f64::INFINITY))
}

/// The family of one of the 37 crudes: "Arab L" and "Arab H" are one, and so are the two of Kuwait.
fn family(name: &str) -> &str {
    if ["KEB", "Kuwait L"].contains(&name) {
        return "Kuwait";
    }
    let first = name.split(' ').next().unwrap().trim_end_matches(['1', '2']);
    let shared = ["Arab", "Basrah", "CPC", "Kazakh"].contains(&first);
    if shared { first } else { name }
}

struct Refinery {
    names: Vec<&'static str>,
    /// °C, both ends of each cut.
    cuts: Vec<[f64; 2]>,
    /// wt% of each cut in each feed.
    yields: Vec<PerFeed>,
    /// wt% of sulfur of each cut; NaN where none is printed.
    laboratory: Vec<PerFeed>,
    /// wt% of sulfur of each feed.
    whole: PerFeed,
    /// Yield and sulfur of the cut from 360 to 540 °C, as the authors print them.
    gas_oil: [PerFeed; 2],
    /// wt% of each feed on each day.
    shares: Vec<PerFeed>,
    /// Day, measured sulfur, and the one that the authors calculated.
    measured: Vec<(usize, f64, f64)>,
}

fn per_feed(cells: &[&str]) -> PerFeed {
    std::array::from_fn(|k| cells[k].parse().unwrap_or(f64::NAN))
}

fn refinery() -> Refinery {
    let table = rows(include_str!(
        "../../../tests/fixtures/plant/crude_blend_cuts.tsv"
    ));
    let mut printed: BTreeMap<(&str, &str), PerFeed> = BTreeMap::new();
    let (mut cuts, mut yields, mut before) = (Vec::new(), Vec::new(), [0.0; FEEDS]);
    for row in &table[1..] {
        let cells = per_feed(&row[2..]);
        if row[0] == "yield up to the end" {
            // A dash stands where nothing has boiled yet.
            let now = cells.map(|v| if v.is_nan() { 0.0 } else { v });
            cuts.push(row[1]);
            yields.push(std::array::from_fn(|k| now[k] - before[k]));
            before = now;
        }
        printed.insert((row[0], row[1]), cells);
    }
    cuts.push("550-");
    yields.push(printed[&("yield", "550-")]);
    let sulfur = |cut: &&str| *printed.get(&("sulfur", *cut)).unwrap_or(&[f64::NAN; FEEDS]);
    let laboratory = between_neighbors(cuts.iter().map(sulfur).collect(), &cuts);
    let days = rows(include_str!(
        "../../../tests/fixtures/plant/crude_blend.tsv"
    ));
    let marks = rows(include_str!(
        "../../../tests/fixtures/plant/gas_oil_sulfur.tsv"
    ));
    assert_eq!(days[0][1..], table[0][2..]);
    let mark = |m: &Vec<&str>| {
        (
            m[0].parse().unwrap(),
            m[1].parse().unwrap(),
            m[2].parse().unwrap(),
        )
    };
    Refinery {
        names: table[0][2..].to_vec(),
        cuts: cuts.iter().map(|c| ends(c)).collect(),
        yields,
        laboratory,
        whole: printed[&("sulfur", "whole")],
        gas_oil: ["yield", "sulfur"].map(|q| printed[&(q, "360-540")]),
        shares: days[1..].iter().map(|d| per_feed(&d[1..])).collect(),
        measured: marks[1..].iter().map(mark).collect(),
    }
}

/// No sulfur is printed for 360 to 380 °C. It is the mean of both neighbors, or the next cut's where there is no other.
fn between_neighbors(mut cells: Vec<PerFeed>, cuts: &[&str]) -> Vec<PerFeed> {
    let at = cuts.iter().position(|c| *c == "360-380").unwrap();
    cells[at] = std::array::from_fn(|k| {
        let [a, b] = [cells[at - 1][k], cells[at + 1][k]];
        if a.is_nan() { b } else { (a + b) / 2.0 }
    });
    cells
}

impl Refinery {
    /// The sulfur of each cut when only that of the whole feed is known.
    fn typical(&self) -> Vec<PerFeed> {
        let printed = rows(include_str!("../../../tests/fixtures/plant/crude_cuts.tsv"));
        let of = |quantity: &'static str| {
            let rows = printed[1..].iter().filter(move |r| r[2] == quantity);
            rows.map(|r| (r[1], r[4].split(' ').collect::<Vec<_>>()))
        };
        let number = |cell: &str| cell.replace(',', ".").parse::<f64>().ok();
        let whole: BTreeMap<_, _> = of("whole")
            .filter_map(|(name, cells)| Some((name, number(cells[1])?)))
            .collect();
        let mut sulfur: Vec<_> = of("sulfur").collect();
        let heads = sulfur.remove(0).1;
        // The logarithm of a cut's share in the whole crude's sulfur, averaged over the families that are no relatives.
        let share = |cut: [f64; 2], relative: Option<&str>| {
            let at = heads.iter().position(|h| ends(h) == cut)?;
            let mut families: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
            for (name, cells) in &sulfur {
                // One crude is printed one column too far to the left.
                let column = at.checked_sub(usize::from(*name == "Caspian H"))?;
                if let Some(s) = number(cells[column])
                    && Some(family(name)) != relative
                {
                    let logs = families.entry(family(name)).or_default();
                    logs.push((s / whole[name]).ln());
                }
            }
            let mean = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len() as f64;
            Some((families.values().map(mean).sum::<f64>() / families.len() as f64).exp())
        };
        let relative = |k: usize| {
            let found = RELATIVES.iter().find(|r| r.0 == self.names[k]);
            found.map(|r| r.1)
        };
        let spread = |cut: &[f64; 2]| {
            std::array::from_fn(|k| {
                let known = cut[0] >= 340.0;
                let share = known.then(|| share(*cut, relative(k))).flatten();
                share.map_or(f64::NAN, |s| s * self.whole[k])
            })
        };
        let labels = self.cuts.iter().map(|c| format!("{}-{}", c[0], c[1]));
        let labels: Vec<_> = labels.collect();
        let labels: Vec<_> = labels.iter().map(String::as_str).collect();
        let mut cells = between_neighbors(self.cuts.iter().map(spread).collect(), &labels);
        // The residue is no whole crude: its cuts are scaled until they add up to its printed sulfur.
        let own = || (0..self.cuts.len()).filter(|&i| self.yields[i][RESIDUE] > 0.0);
        let kg: f64 = own().map(|i| self.yields[i][RESIDUE]).sum();
        let sum: f64 = own()
            .map(|i| self.yields[i][RESIDUE] * cells[i][RESIDUE])
            .sum();
        for i in own() {
            cells[i][RESIDUE] *= self.whole[RESIDUE] * kg / sum;
        }
        cells
    }

    /// wt% of sulfur in what boils between 360 and 540 °C on one day, counted from 1.
    fn gas_oil(&self, day: usize, sulfur: &[PerFeed]) -> f64 {
        let (mut kg, mut s) = (0.0, 0.0);
        for (i, cut) in self.cuts.iter().enumerate() {
            if cut[0] >= 360.0 && cut[1] <= 540.0 {
                for k in 0..FEEDS {
                    let oil = self.shares[day - 1][k] * self.yields[i][k];
                    if oil > 0.0 {
                        kg += oil;
                        s += oil * sulfur[i][k];
                    }
                }
            }
        }
        s / kg
    }

    /// wt% of sulfur in the whole blend.
    fn blend(&self, day: usize) -> f64 {
        let shares = &self.shares[day - 1];
        let sulfur = shares.iter().zip(&self.whole).map(|(a, b)| a * b);
        sulfur.sum::<f64>() / shares.iter().sum::<f64>()
    }
}

/// What the second calculation says for each day: with the cuts, with the whole crude's sulfur, and the ratio.
fn second() -> Vec<[f64; 3]> {
    let table = rows(include_str!(
        "../../../tests/fixtures/plant/crude_blend_reference.tsv"
    ));
    let row = |r: &Vec<&str>| [1, 2, 3].map(|i| r[i].parse().unwrap());
    table[1..].iter().map(row).collect()
}

fn rms(misses: &[f64]) -> f64 {
    (misses.iter().map(|m| m * m).sum::<f64>() / misses.len() as f64).sqrt()
}

#[test]
fn the_tables_agree_with_one_another() {
    let plant = refinery();
    assert_eq!((plant.shares.len(), plant.measured.len()), (76, 24));
    // Table 2 of the paper prints the largest share of each feed.
    let largest = [
        92.0, 38.2, 57.8, 43.6, 31.4, 17.1, 17.1, 12.5, 55.0, 49.5, 23.7, 26.6,
    ];
    for (k, most) in largest.into_iter().enumerate() {
        let found = plant.shares.iter().map(|d| d[k]).fold(0.0, f64::max);
        assert!((found - most).abs() < 0.07, "{}", plant.names[k]);
    }
    // The crudes add up, and the residue comes on top.
    for day in &plant.shares {
        assert!((day[..RESIDUE].iter().sum::<f64>() - 100.0).abs() < 0.2);
    }
    // Each feed's cuts add up to it.
    for k in 0..FEEDS {
        let whole: f64 = plant.yields.iter().map(|y| y[k]).sum();
        assert!((whole - 100.0).abs() < 0.11, "{} {whole}", plant.names[k]);
    }
    // The authors calculated the same quantity from their tables 1 and 11. That ties the marks of their drawing to days.
    for (n, &(day, _, calculated)) in plant.measured.iter().enumerate() {
        let made = |residue: f64| {
            let mut weight = plant.shares[day - 1];
            weight[RESIDUE] *= residue;
            let kg = |k: usize| weight[k] * plant.gas_oil[0][k];
            let sulfur = (0..FEEDS).map(|k| kg(k) * plant.gas_oil[1][k]).sum::<f64>();
            sulfur / (0..FEEDS).map(kg).sum::<f64>()
        };
        if n < 19 {
            assert!((made(0.0) - calculated).abs() < 0.004, "day {day}");
        } else {
            assert!(
                made(0.0) < calculated && calculated < made(1.0),
                "day {day}"
            );
        }
    }
}

#[test]
fn neither_way_foretells_the_feed_better_than_a_ratio() {
    let plant = refinery();
    let typical = plant.typical();
    let ratio = plant.measured[0].1 / plant.blend(plant.measured[0].0);
    let foretold = |day| {
        [
            plant.gas_oil(day, &plant.laboratory),
            plant.gas_oil(day, &typical),
            ratio * plant.blend(day),
        ]
    };
    let second = second();
    assert_eq!(second.len(), plant.shares.len());
    for (i, theirs) in second.iter().enumerate() {
        for (a, b) in foretold(i + 1).iter().zip(theirs) {
            assert!((a - b).abs() < 2e-6, "day {}: {a} {b}", i + 1);
        }
    }
    let mut misses = [const { Vec::new() }; 4];
    let mut last = f64::NAN;
    for &(day, measured, _) in &plant.measured {
        let [lab, spread, scaled] = foretold(day);
        let theirs = second[day - 1];
        println!(
            "number {day} with_the_cuts {measured:.3} {lab:.4} {scaled:.4} {:.4}",
            theirs[0]
        );
        println!(
            "number {day} with_the_whole {measured:.3} {spread:.4} {scaled:.4} {:.4}",
            theirs[1]
        );
        // Judged are the days that have a measurement before them.
        if last.is_finite() {
            for (list, made) in misses.iter_mut().zip([lab, spread, last, scaled]) {
                list.push(made - measured);
            }
        }
        last = measured;
    }
    assert_eq!(misses[0].len(), 23);
    let [lab, spread, copy, scaled] = misses.map(|m| rms(&m));
    println!("verdict with_the_cuts {lab:.4} {scaled:.4} {copy:.4}");
    println!("verdict with_the_whole {spread:.4} {scaled:.4} {copy:.4}");
    // Part 1 had to stay within the tolerance and below both rivals, part 2 below the ratio.
    assert!(lab > TOLERANCE && lab > scaled && lab < copy);
    assert!(spread > scaled);
}
