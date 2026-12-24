//! How well do the last two cuts of a crude foretell the next (RC-33.54)?
//!
//! The rule was written on the bead before the first calculation: sulfur from 490 to 540 °C on the straight line through the two cuts below, density by their
//! Watson factor, 36 and 37 crudes. The crudes' figures were in the repository before the rule (RC-33.20), so this is no blind forecast.
//!
//! Lines that begin with `number` (case, quantity, FORL, measured, second calculation, allowed difference to it) or `verdict` go into the log of
//! `scripts/e2e/rc_33_crude_vacuum.sh`.

use forl_assay::residue::{Piece, ResidueError, beyond, divide};
use std::collections::BTreeMap;

const CUTS: &str = include_str!("../../../tests/fixtures/plant/crude_cuts.tsv");
const SECOND: &str = include_str!("../../../tests/fixtures/plant/crude_vacuum_reference.tsv");
const ZERO_C: f64 = 273.15;
/// In 100 of the measured sulfur, and in g/cm³: the bead's rule.
const ALLOWED: [f64; 2] = [10.0, 0.010];

type Cells = BTreeMap<&'static str, f64>;

/// Yield, density and sulfur of each printed cut of 37 crudes, by the cut's borders in °C.
fn crudes() -> Vec<(&'static str, [Cells; 3])> {
    let kinds = ["yield", "density", "sulfur"];
    let mut borders: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut found: Vec<(&str, [Cells; 3])> = Vec::new();
    for line in CUTS.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        let (name, quantity, printed) = (row[1], row[2], row[4].split(' '));
        let Some(kind) = kinds.iter().position(|k| *k == quantity) else {
            continue;
        };
        if name == "borders" {
            borders.insert(quantity, printed.collect());
            continue;
        }
        let mut values: Vec<Option<f64>> =
            printed.map(|c| c.replace(',', ".").parse().ok()).collect();
        if name == "Caspian H" && kind > 0 {
            // Printed one column too far to the left.
            assert_eq!(values.pop(), Some(None));
            values.insert(0, None);
        }
        // The table goes through all crudes once for each quantity.
        let place = found.iter().position(|crude| crude.0 == name);
        let place = place.unwrap_or(found.len());
        if place == found.len() {
            found.push((name, Default::default()));
        }
        let cells = &mut found[place].1[kind];
        for (cut, value) in borders[quantity].iter().zip(values) {
            cells.extend(value.map(|value| (*cut, value)));
        }
    }
    found
}

fn second() -> BTreeMap<(&'static str, &'static str), f64> {
    let rows = SECOND.lines().skip(1).map(|line| {
        let cells: Vec<&str> = line.split('\t').collect();
        ((cells[0], cells[1]), cells[3].parse().unwrap())
    });
    rows.collect()
}

fn root_mean_square(values: &[f64]) -> f64 {
    (values.iter().map(|v| v * v).sum::<f64>() / values.len() as f64).sqrt()
}

/// Two cuts as one: their mean by weight, or by volume for a density.
fn joined(weights: [f64; 2], values: [f64; 2], by_volume: bool) -> f64 {
    let [a, b] = weights;
    let [x, y] = values;
    if by_volume {
        (a + b) / (a / x + b / y)
    } else {
        (a * x + b * y) / (a + b)
    }
}

/// Everything above 490 °C as one.
fn all_above(yields: &Cells, cells: &Cells, by_volume: bool) -> f64 {
    let heavy = yields["490-550"];
    let next = cells["490-540"];
    // One crude prints no density from 540 to 550 °C.
    let between = cells.get("540-550").copied().unwrap_or(next);
    let below = joined([5.0 / 6.0, 1.0 / 6.0], [next, between], by_volume);
    joined([heavy, yields["550-"]], [below, cells["550-"]], by_volume)
}

/// Judgments 1 to 3 of the bead.
#[test]
fn the_next_cut_follows_the_last_two() {
    let second = second();
    let mut sulfur: Vec<[f64; 3]> = Vec::new();
    let mut density: Vec<[f64; 3]> = Vec::new();
    let mut worst = 0.0_f64;
    let mut compare = |place: &str, name: &str, found: f64, measured: Option<f64>, allowed: f64| {
        let there = second[&(place, name)];
        let measured = measured.map_or("-".into(), |m| m.to_string());
        let case = name.replace(' ', "_");
        println!("number {place} {case} {found:.7} {measured} {there:.7} {allowed}");
        assert!((found - there).abs() <= allowed, "{name}: {found} {there}");
        worst = worst.max((found - there).abs() / allowed);
    };
    let crudes = crudes();
    assert_eq!(crudes.len(), 37);
    for (name, [yields, densities, sulfurs]) in &crudes {
        let two = ["430-470", "470-490"];
        let weights = two.map(|cut| yields[cut]);
        let piece = |from: f64, to: f64, weight: f64, gravity: f64, sulfur: f64| Piece {
            from_k: from + ZERO_C,
            to_k: to + ZERO_C,
            weight,
            gravity,
            holds: [sulfur],
        };
        let last_density = joined(weights, two.map(|cut| densities[cut]), true);
        // One crude's sulfur ends below 490 °C.
        let judged = sulfurs.contains_key("490-540");
        let last_sulfur = joined(weights, two.map(|cut| sulfurs[cut]), false);
        let before = piece(
            390.0,
            430.0,
            yields["390-430"],
            densities["390-430"],
            sulfurs["390-430"],
        );
        let last = piece(
            430.0,
            490.0,
            weights.iter().sum(),
            last_density,
            last_sulfur,
        );
        let (gravity, [foretold]) = beyond([&before, &last], 515.0 + ZERO_C).expect("a cut");
        let measured = densities["490-540"];
        let ways = [gravity, last_density, all_above(yields, densities, true)];
        density.push(ways.map(|way| way - measured));
        compare(
            "next_cut",
            &format!("density/{name}"),
            gravity,
            Some(measured),
            1e-6,
        );
        if judged {
            let measured = sulfurs["490-540"];
            let ways = [foretold, last_sulfur, all_above(yields, sulfurs, false)];
            sulfur.push(ways.map(|way| 100.0 * (way / measured - 1.0)));
            let name = format!("sulfur/{name}");
            compare("next_cut", &name, foretold, Some(measured), 1e-6);
        }
    }
    assert_eq!([sulfur.len(), density.len()], [36, 37]);
    let unit = ["% of the measured sulfur", "g/cm³"];
    for (i, (kind, misses)) in [("sulfur", &sulfur), ("density", &density)]
        .into_iter()
        .enumerate()
    {
        let of = |way: usize| -> Vec<f64> { misses.iter().map(|miss| miss[way]).collect() };
        let [law, last, whole] = [0, 1, 2].map(|way| root_mean_square(&of(way)));
        let lean = of(0).iter().sum::<f64>() / misses.len() as f64;
        for (name, found) in [
            ("foretold", law),
            ("as_the_last_cut", last),
            ("all_above_as_one", whole),
            ("foretold_on_average", lean),
        ] {
            compare("judgment", &format!("{kind}_{name}"), found, None, 1e-6);
        }
        println!(
            "verdict next_{kind} holds: {law:.4} {}, {} allowed; as in the last cut {last:.4}, all above as one {whole:.4}; on average {lean:+.4}",
            unit[i], ALLOWED[i]
        );
        assert!(law <= ALLOWED[i] && law < last && law < whole, "{kind}");
    }
    println!("also residue numbers: at most {worst:.1e} of what is allowed apart");
}

/// Two cuts and a residue, made up.
fn made_up() -> [Piece<2>; 3] {
    let piece = |from_k, to_k, weight, gravity, holds| Piece {
        from_k,
        to_k,
        weight,
        gravity,
        holds,
    };
    [
        piece(700.0, 750.0, 8.0, 0.92, [1.5, 0.0]),
        piece(750.0, 800.0, 7.0, 0.94, [1.8, 0.1]),
        piece(800.0, 1_300.0, 30.0, 1.02, [3.0, 15.0]),
    ]
}

fn below(kelvin: f64) -> f64 {
    0.7 + 0.3 * (kelvin - 800.0) / 500.0
}

#[test]
fn pieces_add_up_to_the_residue() {
    let [before, last, residue] = made_up();
    let pieces = divide([&before, &last], &residue, below, &[850.0, 900.0]).unwrap();
    assert_eq!(pieces.len(), 3);
    let weight: f64 = pieces.iter().map(|p| p.weight).sum();
    let volume: f64 = pieces.iter().map(|p| p.weight / p.gravity).sum();
    assert!((weight / 30.0 - 1.0).abs() < 1e-14, "{weight}");
    assert!((volume / (30.0 / 1.02) - 1.0).abs() < 1e-14, "{volume}");
    for what in 0..2 {
        let held: f64 = pieces.iter().map(|p| p.weight * p.holds[what]).sum();
        let whole = 30.0 * residue.holds[what];
        assert!((held / whole - 1.0).abs() < 1e-14, "{held}");
    }
    assert_eq!([pieces[0].from_k, pieces[2].to_k], [800.0, 1_300.0]);
    assert!(pieces.windows(2).all(|two| two[0].to_k == two[1].from_k));
    // The middle of the first piece lies one cut's width above the last cut, so the line goes on by one step.
    assert!((pieces[0].holds[0] - 2.1).abs() < 1e-12 && (pieces[0].holds[1] - 0.2).abs() < 1e-12);
    assert!((pieces[0].gravity - 0.94 * (825.0_f64 / 775.0).cbrt()).abs() < 1e-14);
    // Each of the first two takes a tenth of the residue's volume.
    for piece in &pieces[..2] {
        assert!((piece.weight / piece.gravity - 3.0 / 1.02).abs() < 1e-12);
    }
    // Without a temperature the residue comes back as it was.
    let one = divide([&before, &last], &residue, below, &[]).unwrap();
    assert_eq!(one.len(), 1);
    assert!((one[0].holds[1] - 15.0).abs() < 1e-13);
}

#[test]
fn a_division_that_leaves_less_than_nothing_is_refused() {
    let [before, last, residue] = made_up();
    let ask = |cuts: [&Piece<2>; 2], residue: &Piece<2>, ends: &[f64]| {
        divide(cuts, residue, below, ends).unwrap_err()
    };
    let cuts = [&before, &last];
    // More of the second thing would lie in the piece than the residue has.
    let clean = Piece {
        holds: [3.0, 0.01],
        ..residue
    };
    let error = ask(cuts, &clean, &[850.0]);
    assert_eq!(error, ResidueError::NothingLeft { what: Some(1) });
    assert_eq!(error.refusal_code(), Some(105));
    // The line falls below zero.
    let falling = Piece {
        holds: [1.5, 0.3],
        ..before
    };
    let error = ask([&falling, &last], &residue, &[850.0]);
    assert_eq!(error, ResidueError::NothingLeft { what: Some(1) });
    // A residue much lighter than the last cut has too little weight for so dense a piece.
    let light = Piece {
        gravity: 0.5,
        ..residue
    };
    let error = ask(cuts, &light, &[1_250.0]);
    assert_eq!(error, ResidueError::NothingLeft { what: None });
    for ends in [&[790.0][..], &[900.0, 850.0], &[1_300.0]] {
        let error = ask(cuts, &residue, ends);
        assert_eq!(error, ResidueError::Unordered, "{ends:?}");
        assert_eq!(error.refusal_code(), Some(105));
    }
    assert_eq!(
        ask([&last, &before], &residue, &[850.0]),
        ResidueError::Unordered
    );
    let nothing = Piece {
        weight: 0.0,
        ..residue
    };
    let error = ask(cuts, &nothing, &[850.0]);
    assert_eq!(error, ResidueError::OutsideRange);
    assert_eq!(error.refusal_code(), None);
    // Nothing is foretold inside the last cut.
    assert_eq!(beyond(cuts, 775.0), Err(ResidueError::Unordered));
    assert_eq!(beyond(cuts, f64::NAN), Err(ResidueError::Unordered));
}
