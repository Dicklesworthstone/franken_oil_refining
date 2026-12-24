//! From a boiling test and three family totals to carbon numbers: posted before the answers were read, and it fails (RC-33.49).
//!
//! Three analyses that had been read chose the rule. It then had to foretell 24 commercial solvents and one more naphtha, with 10 in 100 of the weight at
//! the wrong carbon number allowed. It misses by 23.4 and 17.3. The rival, which spreads every family as the normal paraffins boil, misses by 28.7 and 20.7.
//! Of a solvent only the grade's range is printed. The naphtha's carbon numbers were on the screen before its forecast was posted, though after the rule was,
//! so only the solvents judge blind.
//!
//! `scripts/plant/carbon_numbers_reference.py` calculated the forecast, by scaling rows and columns in turn. Lines that begin with `number` or `verdict` go
//! into the log of `scripts/e2e/rc_33_carbon_numbers.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_assay::d86::D86VolumeTemperaturesF;
use forl_flowsheet::carbon_numbers::{CARBONS, Spread, SpreadError, Totals, spread};
use plant::plant;

/// Weight at the wrong carbon number that the rule allows, in 100.
const ALLOWED: f64 = 10.0;
const ZERO_C: f64 = 273.15;
const RECOVERED: [f64; 7] = [0.0, 0.1, 0.3, 0.5, 0.7, 0.9, 1.0];
const SOLVENTS: &str = include_str!("../../../tests/fixtures/plant/solvents.tsv");
const TILES: &str = include_str!("../../../tests/fixtures/plant/carbon_tiles.tsv");
const POSTED: &str = include_str!("../../../tests/fixtures/plant/carbon_numbers_forecast.tsv");
const SECOND: &str = include_str!("../../../tests/fixtures/plant/carbon_numbers_reference.tsv");
/// The rule names the 24 that judge.
const JUDGES: [&str; 24] = [
    "CP1", "CP2", "CP3", "CP4", "CP5", "CP6", "CP10", "CP11", "CP12", "CP14", "CP15", "CP16",
    "CP18", "CP20", "CP23", "CP24", "CP25", "CP26", "CP29", "CP30", "CP33", "CP35", "CP39", "CP43",
];

type Curve = Vec<[f64; 2]>;
/// Paraffins, naphthenes and aromatics by carbon number, in the order of [`CARBONS`].
type Families = [[f64; 9]; 3];

/// The API's conversion of 1994 from a D86 test to true boiling points, °F. FORL's own refuses a solvent whose last tenth boils within one degree,
/// because an assay keeps whole degrees.
fn api_1994(d86_f: [f64; 7]) -> [f64; 7] {
    let gap = |i: usize, a: f64, b: f64| a * (d86_f[i + 1] - d86_f[i]).powf(b);
    let half = 0.87180 * d86_f[3].powf(1.0258);
    let thirty = half - gap(2, 3.0305, 0.80076);
    let ten = thirty - gap(1, 4.9004, 0.71644);
    let seventy = half + gap(3, 2.5282, 0.82002);
    let ninety = seventy + gap(4, 3.0419, 0.75497);
    [
        ten - gap(0, 7.4012, 0.60244),
        ten,
        thirty,
        half,
        seventy,
        ninety,
        ninety + gap(5, 0.11798, 1.6606),
    ]
}

fn curve(true_f: [f64; 7]) -> Curve {
    let kelvin = true_f.map(|f| (f - 32.0) / 1.8 + ZERO_C);
    RECOVERED
        .into_iter()
        .zip(kelvin)
        .map(<[f64; 2]>::from)
        .collect()
}

fn totals([paraffins, naphthenes, aromatics]: [f64; 3]) -> Totals {
    Totals {
        paraffins,
        naphthenes,
        aromatics,
    }
}

fn families(spread: &Spread) -> Families {
    [spread.paraffins, spread.naphthenes, spread.aromatics]
}

fn sum(cells: &[f64; 9]) -> f64 {
    cells.iter().sum()
}

/// Half the sum of the differences: what stands at the wrong carbon number.
fn gap(told: &[f64; 9], measured: &[f64; 9]) -> f64 {
    told.iter()
        .zip(measured)
        .map(|(a, b)| (a - b).abs())
        .sum::<f64>()
        / 2.0
}

fn cells(row: &str) -> Vec<&str> {
    row.split('\t').collect()
}

fn slot(carbon: &str) -> usize {
    let carbon: usize = carbon.parse().unwrap();
    CARBONS.iter().position(|n| *n == carbon).unwrap()
}

/// A naphtha whose D86 test and carbon numbers are both printed.
struct Naphtha {
    name: &'static str,
    curve: Curve,
    measured: Families,
    /// The heaviest group that the analysis prints for each family. It holds everything heavier.
    last: [usize; 3],
}

impl Naphtha {
    fn new(
        name: &'static str,
        d86_c: impl Fn(u8) -> f64,
        last: [usize; 3],
        measured: impl Fn(usize, usize) -> f64,
    ) -> Self {
        let mut table = [[0.0; 9]; 3];
        for (family, row) in table.iter_mut().enumerate() {
            for (cell, carbon) in row.iter_mut().zip(CARBONS) {
                if carbon <= last[family] && (family < 2 || carbon >= 6) {
                    *cell = measured(family, carbon);
                }
            }
        }
        let d86_f = [0, 10, 30, 50, 70, 90, 100].map(|at| d86_c(at) * 1.8 + 32.0);
        let converted = D86VolumeTemperaturesF::new(d86_f)
            .unwrap()
            .to_tbp()
            .unwrap();
        let true_f = *converted.tbp_fahrenheit();
        for (ours, plain) in true_f.iter().zip(api_1994(d86_f)) {
            assert!((ours - plain).abs() < 1e-9, "{name}: {ours} {plain}");
        }
        Self {
            name,
            curve: curve(true_f),
            measured: table,
            last,
        }
    }

    /// `[csir, typical, asia-pacific]`. The first one judges. The others are two of the three that chose the rule.
    fn all() -> [Self; 3] {
        let csir = "naphtha/csir";
        let typical = "naphtha/pashikanti-typical";
        let unit = "reformer/pashikanti";
        [
            Self::new(
                "csir",
                |at| plant(csir, &format!("d86_{at}")),
                [9, 9, 9],
                |family, n| {
                    let plus = if n == 9 { "+" } else { "" };
                    let at = |class: &str| plant(csir, &format!("{class}_c{n}{plus}"));
                    match family {
                        0 => at("normal_paraffins") + at("isoparaffins"),
                        1 => at("naphthenes"),
                        _ => at("aromatics"),
                    }
                },
            ),
            Self::new(
                "typical",
                |at| plant(typical, &format!("d86_{at}")),
                [10, 10, 9],
                |family, n| plant(typical, &format!("{}{n}", ["p", "n", "a"][family])),
            ),
            Self::new(
                "asia-pacific",
                |at| plant(unit, &format!("feed_d86_{at}")),
                [10, 10, 9],
                |family, n| match (family, n) {
                    (2, 8) => (1..=4).map(|i| plant(unit, &format!("feed_a8_{i}"))).sum(),
                    _ => plant(unit, &format!("feed_{}{n}", ["p", "n", "a"][family])),
                },
            ),
        ]
    }

    /// The totals that the law is told. The patent prints its own, which differ from the sums by its rounding.
    fn totals(&self) -> [f64; 3] {
        let at = |quantity| plant("naphtha/csir", quantity);
        if self.name == "csir" {
            [
                at("normal_paraffins") + at("isoparaffins"),
                at("naphthenes"),
                at("aromatics"),
            ]
        } else {
            self.measured.each_ref().map(sum)
        }
    }

    fn told(&self) -> Families {
        families(&spread(&self.curve, totals(self.totals())).unwrap())
    }

    fn miss(&self) -> f64 {
        let mut told = self.told();
        for (row, last) in told.iter_mut().zip(self.last) {
            for i in 0..CARBONS.len() {
                if CARBONS[i] > last {
                    row[last - CARBONS[0]] += std::mem::take(&mut row[i]);
                }
            }
        }
        told.iter()
            .zip(&self.measured)
            .map(|(told, measured)| gap(told, measured))
            .sum()
    }
}

/// A solvent of the report: its grade's range, the totals told to the law, and what was measured as saturates and aromatics.
struct Solvent {
    curve: Curve,
    totals: [f64; 3],
    measured: [[f64; 9]; 2],
}

fn solvent(name: &str) -> Solvent {
    let mut classes = [0.0; 5];
    let mut measured = [[0.0; 9]; 2];
    let mut range = [0.0; 2];
    for row in SOLVENTS
        .lines()
        .skip(1)
        .map(cells)
        .filter(|row| row[0] == name)
    {
        let class = [
            "normal paraffins",
            "isoparaffins",
            "cycloparaffins",
            "unidentified paraffins",
            "aromatics",
        ]
        .iter()
        .position(|class| *class == row[4])
        .unwrap();
        range = [row[2], row[3]].map(|f| f.parse().unwrap());
        classes[class] = row[5].parse().unwrap();
        for (i, cell) in row[6..]
            .iter()
            .enumerate()
            .filter(|(_, cell)| **cell != "-")
        {
            measured[usize::from(class == 4)][i + 1] += cell.parse::<f64>().unwrap();
        }
    }
    let [normal, iso, cyclic, rest, aromatic] = classes;
    // The unidentified ones are shared like the identified branched and cyclic ones.
    let part = if iso + cyclic > 0.0 {
        iso / (iso + cyclic)
    } else {
        1.0
    };
    let whole = classes.iter().sum::<f64>() / 100.0;
    let [from, to] = range;
    Solvent {
        curve: curve(api_1994(RECOVERED.map(|share| from + (to - from) * share))),
        totals: [
            (normal + iso + rest * part) / whole,
            (cyclic + rest * (1.0 - part)) / whole,
            aromatic / whole,
        ],
        measured,
    }
}

/// The posted shares of a way, as saturates and aromatics.
fn posted(sample: &str, way: &str) -> [[f64; 9]; 2] {
    let mut out = [[0.0; 9]; 2];
    let rows = POSTED.lines().skip(1).map(cells);
    for row in rows.filter(|row| row[1] == sample && row[2] == way) {
        out[usize::from(row[3] == "A")][slot(row[4])] = row[5].parse().unwrap();
    }
    out
}

fn second(naphtha: &str) -> Families {
    let mut out = [[0.0; 9]; 3];
    for row in SECOND
        .lines()
        .skip(1)
        .map(cells)
        .filter(|row| row[0] == naphtha)
    {
        let family = ["P", "N", "A"].iter().position(|f| *f == row[1]).unwrap();
        out[family][slot(row[2])] = row[3].parse().unwrap();
    }
    out
}

#[test]
fn both_sums_hold_and_each_tile_ends_where_the_handbook_says() {
    for naphtha in Naphtha::all() {
        for (row, whole) in naphtha.told().iter().zip(naphtha.totals()) {
            assert!(row.iter().all(|w| *w >= 0.0), "{} {row:?}", naphtha.name);
            assert!((sum(row) - whole).abs() < 1e-10, "{}", naphtha.name);
        }
    }
    // A straight curve from 30 to 230 °C: 1 K is half a percent. Each family's part of a slice is the same all the way up, so the ends can be read off.
    // The library has them to 0.1 K.
    let curve = [[0.0, 30.0 + ZERO_C], [1.0, 230.0 + ZERO_C]];
    let boiled = |c: f64| ((c - 30.0) / 200.0).clamp(0.0, 1.0);
    let ends = |family: &str| -> Vec<f64> {
        let rows = TILES.lines().skip(1).map(cells);
        rows.filter(|row| row[0] == family)
            .map(|row| row[4].parse::<f64>().unwrap() - ZERO_C)
            .collect()
    };
    let [p, n, a] = ["paraffin", "naphthene", "aromatic"].map(ends);
    assert_eq!([p.len(), n.len(), a.len()], [8, 8, 7]);
    let only = |given| families(&spread(&curve, totals(given)).unwrap());
    let paraffins = only([1.0, 0.0, 0.0])[0];
    let mut before = 0.0;
    for (told, end) in paraffins.iter().zip(p.iter().copied().chain([230.0])) {
        assert!((told - (boiled(end) - before)).abs() < 6e-4, "{end}");
        before = boiled(end);
    }
    // As many naphthenes as boil above pentane, and as many aromatics as boil above hexane: nothing is left for the others there.
    for (family, ends, start) in [(1, &n, p[0]), (2, &a, p[1])] {
        let most = 1.0 - boiled(start);
        let mut given = [1.0 - most * 0.999, 0.0, 0.0];
        given[family] = most * 0.999;
        let row = only(given)[family];
        let mut before = boiled(start);
        for (told, end) in row[family - 1..]
            .iter()
            .zip(ends.iter().copied().chain([230.0]))
        {
            assert!(
                (told - (boiled(end) - before)).abs() < 2e-3,
                "{family} {end}"
            );
            before = boiled(end).max(before);
        }
    }
}

#[test]
fn the_scale_and_the_points_on_a_straight_line_do_not_matter() {
    let naphtha = &Naphtha::all()[1];
    let told = naphtha.told();
    let tenth = spread(&naphtha.curve, totals(naphtha.totals().map(|w| w / 10.0))).unwrap();
    let mut finer = Curve::new();
    for pair in naphtha.curve.windows(2) {
        finer.push(pair[0]);
        finer.push([0, 1].map(|i| (pair[0][i] + pair[1][i]) / 2.0));
    }
    finer.push(naphtha.curve[6]);
    let finer = spread(&finer, totals(naphtha.totals())).unwrap();
    for ((a, b), c) in told
        .iter()
        .flatten()
        .zip(families(&tenth).iter().flatten())
        .zip(families(&finer).iter().flatten())
    {
        assert!((a - 10.0 * b).abs() < 1e-10, "{a} {b}");
        assert!((a - c).abs() < 1e-10, "{a} {c}");
    }
}

#[test]
fn what_is_no_naphtha_is_refused() {
    use SpreadError::{InvalidOperation, NoSuchNaphtha, TooHeavy};
    let naphtha = &Naphtha::all()[0];
    let good = &naphtha.curve;
    let given = naphtha.totals();
    let refused = |curve: &[[f64; 2]], given| spread(curve, totals(given)).unwrap_err();
    let mut falls = good.clone();
    falls[3][1] = falls[1][1];
    let mut short = good.clone();
    short.pop();
    let hot: Curve = good.iter().map(|[share, k]| [*share, k + 90.0]).collect();
    for curve in [&[][..], &good[..1], &good[1..], &short, &falls] {
        assert_eq!(refused(curve, given), InvalidOperation, "{curve:?}");
    }
    for odd in [f64::NAN, f64::INFINITY, -300.0] {
        for at in [0, 6] {
            let mut curve = good.clone();
            curve[at][1] = odd;
            assert_eq!(refused(&curve, given), InvalidOperation, "{at} {odd}");
        }
    }
    for odd in [
        [-1.0, 50.0, 10.0],
        [0.0; 3],
        [f64::NAN, 1.0, 1.0],
        [f64::INFINITY, 1.0, 1.0],
    ] {
        assert_eq!(refused(good, odd), InvalidOperation, "{odd:?}");
    }
    assert_eq!(refused(&hot, given), TooHeavy);
    // Half of this cut boils below hexane, so 60 in 100 cannot be aromatics, and all of it cannot be rings.
    let light = [
        [0.0, 20.0 + ZERO_C],
        [0.5, 68.7 + ZERO_C],
        [1.0, 100.0 + ZERO_C],
    ];
    assert_eq!(refused(&light, [40.0, 0.0, 60.0]), NoSuchNaphtha);
    assert_eq!(refused(&light, [0.0, 100.0, 0.0]), NoSuchNaphtha);
    assert!(spread(&light, totals([60.0, 0.0, 40.0])).is_ok());
    assert_eq!(
        [InvalidOperation, TooHeavy, NoSuchNaphtha].map(|e| e.refusal_code()),
        [110, 106, 106]
    );
}

#[test]
fn a_second_calculation_gives_the_same_shares() {
    let mut worst = 0.0f64;
    for naphtha in Naphtha::all() {
        let second = second(naphtha.name);
        for (family, (row, other)) in naphtha.told().iter().zip(&second).enumerate() {
            for ((told, other), carbon) in row.iter().zip(other).zip(CARBONS) {
                worst = worst.max((told - other).abs());
                let letter = ["P", "N", "A"][family];
                println!(
                    "number {} {letter}{carbon} {told:.4} {other:.4}",
                    naphtha.name
                );
            }
        }
    }
    // The posted shares come from 2,000 slices of the curve and three decimals.
    let mut coarse = 0.0f64;
    for name in JUDGES {
        let sample = solvent(name);
        let [p, n, a] = families(&spread(&sample.curve, totals(sample.totals)).unwrap());
        let saturates: [f64; 9] = std::array::from_fn(|i| p[i] + n[i]);
        for (told, other) in [saturates, a].iter().zip(&posted(name, "law")) {
            for (told, other) in told.iter().zip(other) {
                coarse = coarse.max((told - other).abs());
            }
        }
    }
    println!("verdict second_calculation {worst:.4} {coarse:.4}");
    assert!(worst < 0.01, "{worst}");
    assert!(coarse < 0.06, "{coarse}");
}

#[test]
fn the_posted_forecast_fails_but_beats_the_ruler() {
    let mean = |way: &str| {
        let misses = JUDGES.map(|name| {
            let measured = solvent(name).measured;
            let told = posted(name, way);
            gap(&told[0], &measured[0]) + gap(&told[1], &measured[1])
        });
        misses.iter().sum::<f64>() / JUDGES.len() as f64
    };
    let [law, ruler] = ["law", "ruler"].map(mean);
    println!("verdict solvents {law:.2} {ruler:.2} {ALLOWED:.1}");
    assert!((law - 23.39).abs() < 0.005 && (ruler - 28.66).abs() < 0.005);
    assert!(law > ALLOWED && law < ruler);

    let [judge, typical, unit] = Naphtha::all().map(|naphtha| naphtha.miss());
    println!("verdict naphtha {judge:.2} {ALLOWED:.1}");
    println!("verdict choosing_naphthas {typical:.2} {unit:.2}");
    // The bead has 17.29, 10.14 and 9.29, from 2,000 slices of the curve. With 60,000 the second calculation gives these.
    // The rival misses the judge by 20.73, which the second calculation says.
    assert!(
        (judge - 17.30).abs() < 0.005 && judge > ALLOWED && judge < 20.73,
        "{judge}"
    );
    assert!((typical - 10.12).abs() < 0.005, "{typical}");
    assert!((unit - 9.28).abs() < 0.005, "{unit}");
}
