//! Does a blend of crudes distill as the rule says that adds up its parts (RC-33.84)?
//!
//! Stratiev and others distilled seven crudes, an imported residue and twelve blends of them (Processes 2023, 11, 1879, CC BY 4.0). FORL had density and
//! six cuts of each part and the shares, and its forecast was stamped before a blend was read. `scripts/plant/crude_blends_reference.py` calculates the same
//! without FORL's code and carries the bead's limits.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_assay::crude::{Crude, Cut};
use std::collections::BTreeMap;

const STAMPED: &str = include_str!("../../../tests/fixtures/plant/crude_blends_forecast.tsv");
const CUTS: usize = 6;
/// Between which temperatures the six cuts lie does not matter here, only that they are the same for all.
const EDGES_C: [f64; CUTS + 1] = [0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 1000.0];

type Rows = BTreeMap<&'static str, BTreeMap<&'static str, f64>>;

/// The study's rows of one kind: `component` or `blend`.
fn study(kind: &str) -> Rows {
    let start = format!("{kind}/blend-study/");
    let mut rows = Rows::new();
    for figure in plant::figures() {
        if let Some(name) = figure.case.strip_prefix(&start) {
            let row = rows.entry(name).or_default();
            row.insert(figure.quantity, figure.value());
        }
    }
    rows
}

/// A component with its cuts scaled to the whole. A cut that its page leaves out counts as nothing.
fn component(name: &str, density: f64, row: &BTreeMap<&str, f64>) -> Crude {
    let weight = |i: usize| row.get(format!("yield_{}", i + 1).as_str()).copied();
    let weights: [f64; CUTS] = std::array::from_fn(|i| weight(i).unwrap_or(0.0));
    let all: f64 = weights.iter().sum();
    let mut under = 0.0;
    let mut curve = vec![[EDGES_C[0], 0.0]];
    let cuts = std::array::from_fn::<_, CUTS, _>(|i| {
        let weight = 100.0 * weights[i] / all;
        under = f64::min(under + weight / 100.0, 1.0);
        curve.push([EDGES_C[i + 1], under]);
        Cut {
            from_c: EDGES_C[i],
            to_c: EDGES_C[i + 1],
            weight,
            // The paper prints no density of a cut.
            gravity: density,
            holds: [0.0; 6],
            groups: None,
            runs: [None; 2],
        }
    });
    Crude::new(name, density, cuts.to_vec(), curve).expect("a component")
}

/// Shares of the blend's weight. A blend with residue prints the shares of the crudes in what is not residue.
fn shares(blend: &BTreeMap<&'static str, f64>) -> Vec<(&'static str, f64)> {
    let of = |start: &str| -> Vec<_> {
        let found = blend.iter();
        found
            .filter_map(|(k, v)| Some((k.strip_prefix(start)?, v / 100.0)))
            .collect()
    };
    let mut all = of("share_");
    let left = 1.0 - all.iter().map(|part| part.1).sum::<f64>();
    let rest = of("of_the_rest_");
    all.extend(rest.into_iter().map(|(name, share)| (name, left * share)));
    all
}

/// Density, and the six cuts in 100 of the weight.
fn numbers(crude: &Crude) -> [f64; CUTS + 1] {
    std::array::from_fn(|i| match i {
        0 => crude.gravity(),
        _ => crude.cuts()[i - 1].weight,
    })
}

fn quantity(i: usize) -> String {
    match i {
        0 => "density".into(),
        _ => format!("yield_{i}"),
    }
}

#[test]
fn the_blends_were_foretold_from_their_parts() {
    let parts = study("component");
    let stamped: BTreeMap<_, f64> = STAMPED
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            let [blend, who, quantity, value] = cells[..] else {
                panic!("four cells: {line}");
            };
            ((blend, who, quantity), value.parse().unwrap())
        })
        .collect();
    let mut blends = study("blend");
    assert_eq!((parts.len(), blends.len()), (8, 12));
    // A blend that was cut at other temperatures than its parts cannot be foretold from them.
    blends.retain(|_, row| !row.contains_key("cut_otherwise"));
    let [mut density, mut yields] = [Vec::new(), Vec::new()];
    for (name, row) in &blends {
        // The densities count at the temperature of the blend's own table. Where a component has none there, the yields still count.
        let at = format!("density_at_{:.0}", row["density_at"]);
        let shares = shares(row);
        let known = shares
            .iter()
            .all(|(part, _)| parts[part].contains_key(at.as_str()));
        let made: Vec<_> = shares
            .iter()
            .map(|(part, share)| {
                let density = if known { parts[part][at.as_str()] } else { 1.0 };
                (component(part, density, &parts[part]), *share)
            })
            .collect();
        let mixed: Vec<_> = made.iter().map(|(part, share)| (part, *share)).collect();
        let found = numbers(&Crude::mixed(*name, &mixed).expect("a blend"));
        // What was measured is scaled to the whole as the parts are, if its page prints all six cuts.
        let cuts: Vec<_> = (1..=CUTS)
            .filter_map(|i| row.get(quantity(i).as_str()))
            .collect();
        let scale = match cuts.len() {
            CUTS => 100.0 / cuts.into_iter().sum::<f64>(),
            _ => 1.0,
        };
        for (i, found) in found.into_iter().enumerate() {
            let quantity = quantity(i);
            if i == 0 && !known {
                assert!(!stamped.contains_key(&(*name, "forl", "density")), "{name}");
                continue;
            }
            let foretold = stamped[&(*name, "forl", quantity.as_str())];
            assert!((found - foretold).abs() < 1e-6, "{name} {quantity}");
            println!("forecast {name} {quantity} {found:.6}");
            if let Some(measured) = row.get(quantity.as_str()) {
                let miss = found - measured * if i == 0 { 1.0 } else { scale };
                if i == 0 {
                    density.push(miss);
                } else {
                    yields.push(miss);
                }
            }
        }
    }
    let rms = |all: &[f64]| (all.iter().map(|x| x * x).sum::<f64>() / all.len() as f64).sqrt();
    println!(
        "found yields {:.4} wt% over {}, densities {:.6} g/cm3 over {}",
        rms(&yields),
        yields.len(),
        rms(&density),
        density.len()
    );
}
