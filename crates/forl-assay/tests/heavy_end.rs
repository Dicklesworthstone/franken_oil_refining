//! How far does Riazi's distribution foretell what boils above the end of a crude's assay (RC-33.52)?
//!
//! The rule was written on the bead before the first fit. It fails: `the_hidden_cuts` states by how much, and that the average of the other crudes does
//! no worse. Merey was foretold before its residue's points were read, and holds on one point.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_assay::heavy_end::{COLDEST_K, HeavyEnd, HeavyEndError};
use plant::plant;
use std::collections::BTreeMap;

const CUTS: &str = include_str!("../../../tests/fixtures/plant/crude_cuts.tsv");
const SECOND: &str = include_str!("../../../tests/fixtures/plant/heavy_end_reference.tsv");
/// What was posted on the bead for Merey, in vol%, before its residue was read.
const POSTED: &str = include_str!("../../../tests/fixtures/plant/heavy_end_forecast.tsv");
const ZERO_C: f64 = 273.15;
/// °C: up to where a crude's curve is taken as known, and the cut point that is foretold.
const KNOWN_C: [f64; 2] = [360.0, 490.0];
const HIDDEN_C: f64 = 550.0;
/// In 100 of the crude's weight, for each of [`KNOWN_C`], and of its volume for Merey: the bead's rule.
const ALLOWED: [f64; 2] = [3.0, 1.0];
const ALLOWED_VOLUME: f64 = 4.0;
/// °F: where the narrow cuts of Leona and Merey end.
const END_F: f64 = 968.0;
/// The second calculation may differ by so much in T0, K, and in a share, in 100.
const APART: [f64; 2] = [0.5, 0.01];

/// Temperature and the share that boils below.
type Curve = Vec<[f64; 2]>;

fn celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) / 1.8
}

fn fit(curve: &[[f64; 2]]) -> HeavyEnd {
    let kelvin: Curve = curve.iter().map(|[c, x]| [c + ZERO_C, *x]).collect();
    HeavyEnd::fit(&kelvin).expect("a law")
}

/// 37 crudes: °C and the share of the weight. What the cuts lack to 100 is gas.
fn crudes() -> Vec<(&'static str, Curve)> {
    let rows = CUTS.lines().skip(1).map(|line| {
        let cells: Vec<&str> = line.split('\t').collect();
        (cells[1], cells[2], cells[4])
    });
    let mut ends = Vec::new();
    let mut found = Vec::new();
    for (name, _, printed) in rows.filter(|row| row.1 == "yield") {
        if name == "borders" {
            let end = |cut: &str| cut.split('-').nth(1).unwrap().parse::<f64>().ok();
            ends = printed.split(' ').map(end).collect();
            continue;
        }
        let cuts: Vec<f64> = printed.split(' ').map(|c| c.parse().unwrap()).collect();
        assert_eq!(cuts.len(), ends.len(), "{name}");
        let mut above: f64 = 0.0;
        let mut curve = Vec::new();
        for (end, cut) in ends.iter().zip(&cuts).rev() {
            // Cuts that add up to 100 leave a rounding error where nothing has boiled yet.
            let share = 1.0 - above / 100.0;
            assert!(share > -1e-12, "{name}: {share}");
            curve.extend(end.map(|end| [end, share.max(0.0)]));
            above += cut;
        }
        curve.reverse();
        found.push((name, curve));
    }
    found
}

fn at(curve: &[[f64; 2]], place: f64) -> f64 {
    let i = curve
        .partition_point(|p| p[0] < place)
        .clamp(1, curve.len() - 1);
    let ([from, low], [to, high]) = (curve[i - 1], curve[i]);
    low + (high - low) * (place - from) / (to - from)
}

/// The rival that goes on with the slope of the last 100 K.
fn straight(curve: &[[f64; 2]], place: f64) -> f64 {
    let [end, share] = curve[curve.len() - 1];
    let slope = (share - at(curve, end - 100.0)) / 100.0;
    f64::min(share + slope * (place - end), 1.0)
}

/// Crudes that count as one, as in RC-33.20.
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

/// The mean over the crudes, relatives as one, without a crude and its relatives.
fn mean(values: &[(&str, f64)], without: Option<&str>) -> f64 {
    let mut families: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for (name, value) in values {
        if without.map(family) != Some(family(name)) {
            families.entry(family(name)).or_default().push(*value);
        }
    }
    let count = families.len() as f64;
    let each = families.values();
    each.map(|v| v.iter().sum::<f64>() / v.len() as f64)
        .sum::<f64>()
        / count
}

/// The rows of the second calculation for one oil: quantity and value.
fn second(known: &str, name: &str) -> BTreeMap<&'static str, f64> {
    let rows = SECOND.lines().skip(1).map(|line| {
        let cells: Vec<&str> = line.split('\t').collect();
        (cells[0], cells[1], cells[2], cells[3].parse().unwrap())
    });
    rows.filter(|row| (row.0, row.1) == (known, name))
        .map(|row| (row.2, row.3))
        .collect()
}

/// The largest difference, in parts of what is allowed.
fn compare(known: &str, name: &str, ours: &[(&str, f64)]) -> f64 {
    let theirs = second(known, name);
    let mut worst = 0.0;
    for (quantity, value) in ours {
        let allowed = APART[usize::from(*quantity != "start_k")];
        let apart = (value - theirs[quantity]).abs() / allowed;
        println!(
            "number {known} {} {quantity} {value:.5} {:.5} {allowed}",
            name.replace(' ', "_"),
            theirs[quantity]
        );
        assert!(apart <= 1.0, "{known} {name} {quantity}: {value}");
        worst = f64::max(worst, apart);
    }
    worst
}

#[test]
fn a_curve_made_from_the_law_returns_it() {
    let law = HeavyEnd::new(255.0, 6.5, 1.8).unwrap();
    let points: Curve = (0..12)
        .map(|i| 340.0 + 35.0 * f64::from(i))
        .map(|kelvin| [kelvin, law.share(kelvin)])
        .collect();
    let [start, a, b] = HeavyEnd::fit(&points).unwrap().parameters();
    assert!(
        (start - 255.0).abs() < 1e-3 && (a - 6.5).abs() < 1e-4 && (b - 1.8).abs() < 1e-5,
        "{start} {a} {b}"
    );
    // Both ways, and nothing up to T0.
    for share in [0.01, 0.4, 0.9, 0.999] {
        let back = law.share(law.kelvin(share).unwrap());
        assert!((back - share).abs() < 1e-12, "{back}");
    }
    assert_eq!(law.kelvin(0.0), Ok(255.0));
    assert_eq!([law.share(255.0), law.share(100.0)], [0.0; 2]);
    // Led through a point, T0 and B stay.
    let led = law.through(800.0, 0.7).unwrap();
    assert!((led.share(800.0) - 0.7).abs() < 1e-14);
    assert_eq!(led.parameters()[0], 255.0);
    assert_eq!(led.parameters()[2], 1.8);
}

#[test]
fn it_refuses_points_that_are_no_curve() {
    let good = [[350.0, 0.1], [450.0, 0.2], [550.0, 0.4], [650.0, 0.6]];
    assert!(HeavyEnd::fit(&good).is_ok());
    assert_eq!(HeavyEnd::fit(&good[..3]), Err(HeavyEndError::TooFewPoints));
    let with = |point: usize, value: [f64; 2]| {
        let mut points = good;
        points[point] = value;
        HeavyEnd::fit(&points)
    };
    let unordered = with(2, [440.0, 0.4]).unwrap_err();
    assert_eq!(unordered, HeavyEndError::Unordered { point: 2 });
    assert_eq!(unordered.refusal_code(), Some(105));
    assert_eq!(
        with(2, [550.0, 0.15]),
        Err(HeavyEndError::Unordered { point: 2 })
    );
    for (point, value) in [
        (3, [650.0, 1.0]),
        (1, [f64::NAN, 0.2]),
        (0, [350.0, -0.1]),
        (0, [COLDEST_K, 0.1]),
    ] {
        assert_eq!(
            with(point, value),
            Err(HeavyEndError::OutsideRange { point })
        );
    }
    assert_eq!(
        HeavyEnd::new(250.0, 0.0, 1.5),
        Err(HeavyEndError::InvalidParameter)
    );
    let law = HeavyEnd::new(250.0, 5.0, 1.5).unwrap();
    assert_eq!(law.kelvin(1.0), Err(HeavyEndError::InvalidParameter));
    assert_eq!(
        law.through(240.0, 0.5),
        Err(HeavyEndError::InvalidParameter)
    );
}

/// Judgments 1 to 3 of the bead. They fail, and the test holds the numbers with which they do.
#[test]
fn the_hidden_cuts() {
    let crudes = crudes();
    assert_eq!(crudes.len(), 37);
    let mut worst = 0.0;
    for (known, allowed) in KNOWN_C.into_iter().zip(ALLOWED) {
        let part = |curve: &Curve| {
            let known = at(curve, known);
            (at(curve, HIDDEN_C) - known) / (1.0 - known)
        };
        let parts: Vec<(&str, f64)> = crudes.iter().map(|(n, c)| (*n, part(c))).collect();
        let mut squares = [const { Vec::new() }; 3];
        for (name, curve) in &crudes {
            let used = &curve[..curve.partition_point(|p| p[0] <= known)];
            let [_, last] = used[used.len() - 1];
            let law = fit(used);
            let guesses = [
                law.share(HIDDEN_C + ZERO_C),
                straight(used, HIDDEN_C),
                last + (1.0 - last) * mean(&parts, Some(name)),
            ]
            .map(|share| 100.0 * share);
            let measured = 100.0 * at(curve, HIDDEN_C);
            for (list, guess) in squares.iter_mut().zip(guesses) {
                list.push((*name, (guess - measured) * (guess - measured)));
            }
            let ours = [
                ("start_k", law.parameters()[0]),
                ("law", guesses[0]),
                ("straight", guesses[1]),
                ("others", guesses[2]),
                ("measured", measured),
            ];
            worst = f64::max(worst, compare(&format!("{known}"), name, &ours));
        }
        let [law, line, others] = squares.map(|list| mean(&list, None).sqrt());
        println!(
            "verdict from_{known} fails: the law misses what boils below 550 °C by {law:.3} in 100, the straight line by {line:.3}, the other crudes' \
             average by {others:.3}; allowed {allowed}"
        );
        assert!(
            law > allowed && law < line && others < law,
            "{law} {line} {others}"
        );
    }
    println!("verdict second_calculation holds: at most {worst:.4} of what is allowed");
}

/// °C and the share of the volume of Leona or Merey that boils below, at the ends of the narrow cuts.
fn volumes(crude: &str) -> Curve {
    let figures: Vec<_> = plant::figures().into_iter().collect();
    let of = |number: usize, quantity: &str| {
        let kind = if (1..=3).contains(&number) {
            "naphtha"
        } else {
            "crude"
        };
        let case = format!("{kind}/{crude}-{number}");
        let found = figures
            .iter()
            .find(|f| f.case == case && f.quantity == quantity);
        found.map(|f| f.value())
    };
    let mut above = 0.0;
    let mut curve = Vec::new();
    for number in (0..=10).rev() {
        if let Some(end) = of(number, "cut_to") {
            curve.push([celsius(end), 1.0 - above / 100.0]);
        }
        above += of(number, "volume_yield").unwrap_or(0.0);
    }
    curve.reverse();
    curve
}

/// Residue, °F and the share of the crude's volume that boils below, where a residue's points lie above the narrow cuts.
fn beyond(crude: &str) -> Vec<(u32, f64, f64)> {
    let figures: Vec<_> = plant::figures().into_iter().collect();
    let mut found = Vec::new();
    for start in [650, 756, 862] {
        let case = format!("residue/{crude}-{start}");
        let whole = plant(&case, "volume_yield") / 100.0;
        for share in [10.0, 30.0, 50.0, 70.0] {
            let name = format!("astm_{share}");
            let point = figures
                .iter()
                .find(|f| f.case == case && f.quantity == name);
            if let Some(f) = point.map(|f| f.value()).filter(|f| *f > END_F) {
                found.push((start, f, 1.0 - whole * (1.0 - share / 100.0)));
            }
        }
    }
    found
}

/// Judgment 4. Merey's law was posted before its residue was read. Leona's points had been seen, and its last ones look like the end of the still.
#[test]
fn two_crudes_whose_residues_were_distilled() {
    for crude in ["leona", "merey"] {
        let curve = volumes(crude);
        let law = fit(&curve);
        let mut ours = vec![
            ("start_k", law.parameters()[0]),
            ("known", 100.0 * curve[curve.len() - 1][1]),
        ];
        let mut names = Vec::new();
        for (start, f, measured) in beyond(crude) {
            let guesses = [
                law.share(celsius(f) + ZERO_C),
                straight(&curve, celsius(f)),
                measured,
            ];
            for (what, share) in ["law", "straight", "measured"].into_iter().zip(guesses) {
                names.push((format!("{what}_{start}@{f}"), 100.0 * share));
            }
            let miss = 100.0 * (guesses[0] - measured);
            if crude == "merey" {
                assert!(miss.abs() < 100.0 * (guesses[1] - measured).abs());
                assert!(miss.abs() <= ALLOWED_VOLUME);
                println!(
                    "verdict merey holds on one point: {:.2} vol% below {f} °F where {:.2} came over, {miss:.2} apart; allowed {ALLOWED_VOLUME}",
                    100.0 * guesses[0],
                    100.0 * measured
                );
            } else {
                println!("also leona's residue above {start} °F at {f} °F: {miss:.2} vol% apart");
                // The three residues end at the same temperature with different shares of the crude: no boiling points.
                assert_eq!(f > 1_028.0, miss < -2.0);
            }
        }
        ours.extend(names.iter().map(|(name, share)| (name.as_str(), *share)));
        compare("520", crude, &ours);
    }
    // The posted forecast is this calculation.
    let curve = volumes("merey");
    let law = fit(&curve);
    for line in POSTED.lines().skip(1) {
        let cells: Vec<Option<f64>> = line.split('\t').map(|c| c.parse().ok()).collect();
        let at = celsius(cells[0].unwrap());
        let guesses = [law.share(at + ZERO_C), straight(&curve, at)];
        for (guess, posted) in guesses.into_iter().zip(&cells[1..]) {
            assert!(
                (100.0 * guess - posted.unwrap()).abs() <= 0.006,
                "{line}: {guess}"
            );
        }
    }
    // The paper keeps B at 1.5 for every oil. The rule here let it run.
    assert_eq!(plant("law/riazi-boiling", "b"), 1.5);
    assert!((law.parameters()[2] - 2.325).abs() < 0.001);
    // Leona's curve as FORL uses it: the law, led through the end of the last narrow cut.
    let curve = volumes("leona");
    let [end, share] = curve[curve.len() - 1];
    let led = fit(&curve).through(end + ZERO_C, share).unwrap();
    for f in [1_000.0, 1_100.0, 1_300.0] {
        println!(
            "also leona below {f} °F: {:.2} vol%",
            100.0 * led.share(celsius(f) + ZERO_C)
        );
    }
    println!(
        "also leona has boiled to 99 vol% at {:.0} °C",
        led.kelvin(0.99).unwrap() - ZERO_C
    );
}
