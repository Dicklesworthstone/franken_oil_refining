//! Does a naphtha's composition follow from its density and boiling range? A forecast was posted before it was read, and it fails (RC-33.48).
//!
//! The rule stood on the bead before any composition number of the judging paper was read. Two laws were scored on seven naphthas that had been read. The
//! better one was taken, and its 27 shares were posted at 05:15:21 UTC on 2026-12-24. The table was opened ten seconds later. Six of its nine cuts are
//! whole. The law misses their 18 shares by 15.8 volume points where 6.0 were allowed. The nearest Venezuelan cuts miss by 18.0.
//!
//! So no such law stands in FORL's library: at one boiling point an error of 0.01 in density costs about ten points of paraffins. It is kept here, so that
//! the next attempt can be measured against it.
//!
//! The posted forecast was calculated by `scripts/plant/naphtha_reference.py`. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_naphtha.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use plant::plant;

/// Root mean square miss that the rule allows, in volume points.
const ALLOWED: f64 = 6.0;
const ZERO_C: f64 = 273.15;
const BENZENE_C: f64 = 80.08;
/// The aromatics' part of the rings that boil above benzene.
const PART: f64 = 0.386;
/// No cut above this was in any of the choosing naphthas.
const LAST_C: f64 = 200.0;
const POSTED: &str = include_str!("../../../tests/fixtures/plant/naphtha_forecast.tsv");
const HYDROCARBONS: &str = include_str!("../../../tests/fixtures/plant/naphtha_hydrocarbons.tsv");
const FAMILIES: [&str; 3] = ["paraffins", "naphthenes", "aromatics"];
/// The crudes that judge, as the fixtures and as the forecast name them.
const JUDGES: [[&str; 2]; 3] = [["taq-taq", "TQ1"], ["kirkuk", "Kirkuk"], ["tawke", "Tawke"]];
const CHOOSERS: [&str; 7] = [
    "leona-1",
    "leona-2",
    "leona-3",
    "merey-1",
    "merey-2",
    "merey-3",
    "pashikanti-typical",
];

type Shares = [f64; 3];

/// What a cut shows to a crude tower.
#[derive(Clone, Copy)]
struct Seen {
    kelvin: f64,
    gravity: f64,
    /// The part that boils above benzene.
    above: f64,
}

/// The densities of the three families as parabolas over the boiling point.
struct Law([[f64; 3]; 3]);

/// The parabola through points with the least squares, from its three normal equations.
fn parabola(points: &[[f64; 2]]) -> [f64; 3] {
    let mut rows = [[0.0; 4]; 3];
    for &[x, y] in points {
        let powers = [1.0, x, x * x];
        for (row, p) in rows.iter_mut().zip(powers) {
            for (cell, q) in row.iter_mut().zip([powers[0], powers[1], powers[2], y]) {
                *cell += p * q;
            }
        }
    }
    for i in 0..3 {
        let pivot = rows[i];
        for (j, row) in rows.iter_mut().enumerate() {
            let times = if j == i { 0.0 } else { row[i] / pivot[i] };
            for (cell, p) in row.iter_mut().zip(pivot) {
                *cell -= times * p;
            }
        }
    }
    [0, 1, 2].map(|i| rows[i][3] / rows[i][i])
}

impl Law {
    fn new() -> Self {
        Self(["paraffin", "naphthene", "aromatic"].map(|family| {
            let rows = HYDROCARBONS
                .lines()
                .map(|line| line.split('\t').collect::<Vec<_>>());
            let own: Vec<_> = rows
                .filter(|cells| cells[0] == family)
                .map(|cells| {
                    [
                        (cells[3].parse::<f64>().unwrap() - 400.0) / 100.0,
                        cells[4].parse().unwrap(),
                    ]
                })
                .collect();
            assert!(own.len() >= 13, "{family}");
            parabola(&own)
        }))
    }

    fn gravities(&self, kelvin: f64) -> [f64; 3] {
        let x = (kelvin - 400.0) / 100.0;
        self.0.map(|[a, b, c]| a + x * (b + x * c))
    }

    /// The rings' share is what the density asks for, and may lie outside 0 to 1.
    fn rings(&self, seen: Seen, part: f64) -> f64 {
        let [paraffins, naphthenes, aromatics] = self.gravities(seen.kelvin);
        let part = part * seen.above;
        (seen.gravity - paraffins) / (part * aromatics + (1.0 - part) * naphthenes - paraffins)
    }

    /// Volume percent, or nothing if no mixture of the three families has this density or if the cut is too heavy for the law.
    fn shares(&self, seen: Seen) -> Option<Shares> {
        let rings = self.rings(seen, PART);
        let known = seen.kelvin <= LAST_C + ZERO_C && (0.0..=1.0).contains(&rings);
        known.then(|| parted(rings, PART * seen.above))
    }
}

fn parted(rings: f64, part: f64) -> Shares {
    [1.0 - rings, rings * (1.0 - part), rings * part].map(|share| 100.0 * share)
}

fn case(cut: &str) -> &'static str {
    let found = plant::figures().into_iter();
    let mut names = found.filter_map(|f| {
        f.case
            .strip_prefix("naphtha/")
            .filter(|c| *c == cut)
            .map(|_| f.case)
    });
    names.next().unwrap_or_else(|| panic!("no naphtha {cut}"))
}

/// A naphtha that was read before the rule, with its analysis turned into volume percent.
fn chooser(law: &Law, cut: &str) -> (Seen, Shares) {
    let case = case(cut);
    let marks = [10, 30, 50, 70, 90].map(|share| {
        let quantity = format!("d86_{share}");
        let figure = plant::figures()
            .into_iter()
            .find(|f| f.case == case && f.quantity == quantity);
        let figure = figure.unwrap();
        match figure.unit {
            "degF" => (figure.value() - 32.0) / 1.8 + ZERO_C,
            _ => figure.value() + ZERO_C,
        }
    });
    let kelvin = marks.iter().sum::<f64>() / 5.0;
    // Straight lines between the marks, and half a step beyond the first and the last.
    let mut curve = vec![[1.5 * marks[0] - 0.5 * marks[1], 0.0]];
    curve.extend(
        marks
            .iter()
            .zip([10.0, 30.0, 50.0, 70.0, 90.0])
            .map(|(&k, s)| [k, s]),
    );
    curve.push([1.5 * marks[4] - 0.5 * marks[3], 100.0]);
    let benzene = BENZENE_C + ZERO_C;
    let below = match curve.iter().position(|mark| mark[0] > benzene) {
        Some(0) => 0.0,
        Some(i) => {
            let ([k0, s0], [k1, s1]) = (curve[i - 1], curve[i]);
            s0 + (s1 - s0) * (benzene - k0) / (k1 - k0)
        }
        None => 100.0,
    };
    let gravities = law.gravities(kelvin);
    let volumes = [0, 1, 2].map(|i| plant(case, FAMILIES[i]) / gravities[i]);
    let whole: f64 = volumes.iter().sum();
    let seen = Seen {
        kelvin,
        gravity: plant(case, "specific_gravity"),
        above: 1.0 - below / 100.0,
    };
    (seen, volumes.map(|v| 100.0 * v / whole))
}

/// The three cuts of a judging crude as the rule sees them: from the densities of two wide cuts, by one Watson factor up to 93 °C and a straight line to
/// that of 225 °C.
fn judged(crude: &str) -> [Seen; 3] {
    let kelvin = |celsius: f64| celsius + ZERO_C;
    let factor = |celsius: f64, gravity: f64| (1.8 * kelvin(celsius)).cbrt() / gravity;
    let low = factor(93.0, plant(case(crude), "gravity_to_150"));
    let high = factor(225.0, plant(case(crude), "gravity_150_to_300"));
    [1, 2, 3].map(|i| {
        let own = case(&format!("{crude}-{i}"));
        let last = plant(own, "cut_to");
        let first = if i == 1 { 36.0 } else { plant(own, "cut_from") };
        let middle = if i == 1 { 58.0 } else { (first + last) / 2.0 };
        let watson = low + (high - low) * ((middle - 93.0) / 132.0).max(0.0);
        Seen {
            kelvin: kelvin(middle),
            gravity: (1.8 * kelvin(middle)).cbrt() / watson,
            above: ((last - BENZENE_C) / (last - first)).clamp(0.0, 1.0),
        }
    })
}

/// The posted rows of one law, cut by cut: crude, cut, density and shares.
fn posted(law: &str) -> Vec<(&'static str, &'static str, f64, Shares)> {
    let rows = POSTED
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>());
    let own = rows.filter(|cells| cells[4] == law).map(|cells| {
        let number = |i: usize| cells[i].parse::<f64>().unwrap();
        (
            cells[0],
            cells[1],
            number(3),
            [number(5), number(6), number(7)],
        )
    });
    own.collect()
}

/// A Kurdish analysis, if its rows add up to between 97 and 103.
fn analysis(cut: &str) -> Option<Shares> {
    let case = case(cut);
    let rows = plant::figures()
        .into_iter()
        .filter(|f| f.case == case && !f.quantity.starts_with("cut_"));
    let rows: Vec<_> = rows.map(|f| (f.quantity, f.value())).collect();
    let whole: f64 = rows.iter().map(|row| row.1).sum();
    let share = |family: &str| rows.iter().find(|row| row.0 == family).map(|row| row.1);
    (97.0..=103.0)
        .contains(&whole)
        .then(|| FAMILIES.map(|family| share(family).unwrap()))
}

fn rms(pairs: &[(Shares, Shares)]) -> f64 {
    let squares = pairs
        .iter()
        .flat_map(|(a, b)| [0, 1, 2].map(|i| (a[i] - b[i]).powi(2)));
    (squares.sum::<f64>() / (3 * pairs.len()) as f64).sqrt()
}

/// The one number of the law is the best for the seven naphthas, to three decimals, and it is no good one: a constant mean comes nearer.
#[test]
fn seven_naphthas_set_the_one_number_and_a_constant_mean_beats_the_law() {
    let law = Law::new();
    let seven = CHOOSERS.map(|cut| chooser(&law, cut));
    let miss = |part: f64| {
        let pairs = seven.map(|(seen, found)| {
            let rings = law.rings(seen, part).clamp(0.0, 1.0);
            (parted(rings, part * seen.above), found)
        });
        rms(&pairs)
    };
    let own = miss(PART);
    let better = (0..=1000)
        .map(|i| f64::from(i) / 1000.0)
        .find(|&part| miss(part) < own - 1e-9);
    assert_eq!(better, None);
    let mean = [0, 1, 2].map(|i| seven.iter().map(|s| s.1[i]).sum::<f64>() / 7.0);
    let constant = rms(&seven.map(|(_, found)| (mean, found)));
    println!("verdict choosing {own:.2} {constant:.2}");
    assert!((own - 10.13).abs() < 0.01 && (constant - 8.55).abs() < 0.01);
}

/// This calculation and that of the script share no code. What the law says of a cut gives back the density that went in.
#[test]
fn the_posted_forecast_comes_out_again() {
    let law = Law::new();
    let (mut worst, posted) = (0.0_f64, posted("B"));
    assert_eq!(posted.len(), 9);
    let cuts = JUDGES
        .into_iter()
        .flat_map(|[crude, name]| judged(crude).map(|seen| (name, seen)));
    for ((name, seen), (crude, cut, gravity, second)) in cuts.zip(posted) {
        assert_eq!(name, crude);
        let shares = law.shares(seen).unwrap();
        assert!((shares.iter().sum::<f64>() - 100.0).abs() < 1e-9);
        let gravities = law.gravities(seen.kelvin);
        let back: f64 = [0, 1, 2]
            .iter()
            .map(|&i| shares[i] / 100.0 * gravities[i])
            .sum();
        assert!((back - seen.gravity).abs() < 1e-12 && (seen.gravity - gravity).abs() < 1e-6);
        for ((family, first), second) in FAMILIES.iter().zip(shares).zip(second) {
            println!("number {crude}:{cut} {family} {first:.4} {second:.4}");
            worst = worst.max((first - second).abs());
        }
    }
    println!("verdict apart {worst:.1e}");
    assert!(worst < 1e-3);
}

#[test]
fn the_forecast_misses_by_more_than_the_rule_allows() {
    let score = |law: &str| {
        let cuts = JUDGES
            .into_iter()
            .flat_map(|[crude, _]| [1, 2, 3].map(|i| analysis(&format!("{crude}-{i}"))));
        let pairs: Vec<_> = posted(law)
            .into_iter()
            .zip(cuts)
            .filter_map(|(row, found)| Some((row.3, found?)))
            .collect();
        // The columns of Tawke hold iso-paraffins without the normal ones.
        assert_eq!(pairs.len(), 6);
        rms(&pairs)
    };
    let [own, rival, other] = ["B", "rival", "A"].map(score);
    println!("verdict law {own:.2}\nverdict rival {rival:.2}\nverdict other_law {other:.2}");
    println!("verdict allowed {ALLOWED:.2}");
    assert!(
        (own - 15.81).abs() < 0.01 && (rival - 17.95).abs() < 0.01 && (other - 12.09).abs() < 0.01
    );
    assert!(
        own > ALLOWED && own < rival,
        "the outcome on the bead is another"
    );
}

/// One hundredth in density is about ten points of paraffins. That is why it fails, and why the law has to refuse what lies outside.
#[test]
fn a_hundredth_in_density_is_ten_points_and_what_no_mixture_has_is_refused() {
    let law = Law::new();
    let cut = |celsius: f64, gravity| Seen {
        kelvin: celsius + ZERO_C,
        gravity,
        above: 1.0,
    };
    let [lighter, heavier] =
        [0.745, 0.755].map(|gravity| law.shares(cut(120.0, gravity)).unwrap()[0]);
    println!("verdict hundredth {:.2}", lighter - heavier);
    assert!((9.0..11.0).contains(&(lighter - heavier)));
    let [paraffins, naphthenes, aromatics] = law.gravities(120.0 + ZERO_C);
    assert!(paraffins < naphthenes && naphthenes < aromatics);
    assert!(law.shares(cut(120.0, paraffins - 1e-6)).is_none());
    assert!(law.shares(cut(120.0, aromatics)).is_none());
    assert!(law.shares(cut(LAST_C, 0.80)).is_some());
    assert!(law.shares(cut(LAST_C + 0.1, 0.80)).is_none());
}
