//! Does FORL's own library give what was foretold for the mixtures of oils from two papers (RC-33.85)?
//!
//! Boadu mixed diesel and kerosene of the Tema refinery (JASEM 2019, 23(7)), and Stratiev and others thinned three residues of the Burgas refinery with four
//! cutter stocks (Processes 2023, 11, 1733; the viscosities there are the authors' calculation). The assays of Leona and Merey (Oil and Gas Journal, 9 June 1997) print residues beside the cuts that are in them. The
//! forecast was stamped before a mixture was read. `scripts/plant/mixtures_reference.py` made it, carries the bead's limits and judges. It shares no code with
//! this.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_assay::viscosity::{Measured, mixed};
use std::collections::BTreeMap;

const STAMPED: &str = include_str!("../../../tests/fixtures/plant/mixtures_forecast.tsv");
const COLD_K: f64 = 60.0 + 273.15;
const WARM_K: f64 = 178.0 / 1.8 + 273.15;

type Rows = BTreeMap<&'static str, BTreeMap<&'static str, f64>>;

/// The rows of every case that begins so, by the rest of its name. Densities in g/cm³.
fn study(start: &str) -> Rows {
    let mut rows = Rows::new();
    for figure in plant::figures() {
        if let Some(name) = figure.case.strip_prefix(start) {
            let unit = if figure.unit == "kg/m3" { 1e-3 } else { 1.0 };
            let row = rows.entry(name).or_default();
            row.insert(figure.quantity, figure.value() * unit);
        }
    }
    rows
}

/// What was foretold by FORL's rule: {(mixture, quantity): value}.
fn stamped() -> BTreeMap<(&'static str, &'static str), f64> {
    let rows = STAMPED.lines().skip(1).map(|line| {
        let cells: Vec<_> = line.split('\t').collect();
        let [mixture, quantity, who, value] = cells[..] else {
            panic!("four cells: {line}");
        };
        (who == "forl").then(|| ((mixture, quantity), value.parse().unwrap()))
    });
    rows.flatten().collect()
}

struct Held {
    stamped: BTreeMap<(&'static str, &'static str), f64>,
    counted: BTreeMap<&'static str, usize>,
}

impl Held {
    fn against(&mut self, mixture: &str, quantity: &'static str, found: f64) {
        let foretold = self
            .stamped
            .iter()
            .find(|((m, q), _)| *m == mixture && *q == quantity);
        let foretold = *foretold
            .unwrap_or_else(|| panic!("{mixture} {quantity}: not foretold"))
            .1;
        // The table has six decimals.
        let apart = (found - foretold).abs();
        assert!(
            apart <= 1e-6 + 1e-9 * foretold,
            "{mixture} {quantity}: {found} {foretold}"
        );
        println!("forecast {mixture} {quantity} {found:.6}");
        *self.counted.entry(quantity).or_default() += 1;
    }
}

#[test]
fn the_mixtures_were_foretold_from_their_parts() {
    let mut held = Held {
        stamped: stamped(),
        counted: BTreeMap::new(),
    };

    let parts = study("component/tema-mixtures/");
    let of = |quantity| ["diesel", "kerosene"].map(|name| parts[name][quantity]);
    for (name, row) in study("blend/tema-mixtures/") {
        let volume = row["share_diesel"] / 100.0;
        let weights = [volume * of("density")[0], (1.0 - volume) * of("density")[1]];
        let oils = [0, 1].map(|i| [weights[i], of("viscosity")[i]]);
        held.against(name, "tema viscosity", mixed(&oils).unwrap());
    }

    let parts = study("component/burgas-mixtures/");
    for (name, row) in study("blend/burgas-thinned/") {
        // `vtb-a-lco-3`: residue, cutter and the number of the mixture.
        let (thick, cutter) = (&name[..5], name[6..].rsplit_once('-').unwrap().0);
        let of = |quantity| [cutter, thick].map(|name| parts[name][quantity]);
        let share = (row["share_cutter"] / 100.0).clamp(0.0, 1.0);
        for (quantity, dense) in [
            ("burgas viscosity (weight)", [1.0; 2]),
            ("burgas viscosity (volume)", of("density")),
        ] {
            let weights = [share * dense[0], (1.0 - share) * dense[1]];
            let oils = [0, 1].map(|i| [weights[i], of("viscosity_80C")[i]]);
            held.against(name, quantity, mixed(&oils).unwrap());
        }
    }

    for crude in ["leona", "merey"] {
        let cuts = study(&format!("crude/{crude}-"));
        let residues = study(&format!("residue/{crude}-"));
        for (number, whole, below) in [
            ("7", "650", "756"),
            ("8", "756", "862"),
            ("9", "862", "968"),
        ] {
            let cut = &cuts[number];
            let rest = if below == "968" {
                &cuts["10"]
            } else {
                &residues[below]
            };
            let mut warm = cut.get("viscosity_210F").copied();
            if (crude, number) == ("leona", "9") {
                // A misprint: no oil thins as little as the page says.
                let lower = &cuts["8"];
                let points = [
                    [COLD_K, lower["viscosity_140F"]],
                    [WARM_K, lower["viscosity_210F"]],
                ];
                let neighbor = Measured::new(&points).unwrap();
                warm = neighbor
                    .thins_like([COLD_K, cut["viscosity_140F"]], WARM_K)
                    .ok();
            }
            if let (Some(warm), Some(thick)) = (warm, rest.get("viscosity_210F")) {
                let oils = [[cut["yield"], warm], [rest["yield"], *thick]];
                let found = mixed(&oils).unwrap();
                held.against(&format!("{crude}-{whole}"), "residue viscosity", found);
            }
        }
        for (number, cut) in cuts {
            let points: Vec<_> = [100, 122, 140, 210]
                .into_iter()
                .filter_map(|f| {
                    let cst = cut.get(format!("viscosity_{f}F").as_str())?;
                    Some([(f64::from(f) - 32.0) / 1.8 + 273.15, *cst])
                })
                .collect();
            if let [first, middle, last] = points[..] {
                let found = Measured::new(&[first, last]).unwrap().at(middle[0]);
                held.against(
                    &format!("{crude}-{number}"),
                    "line viscosity",
                    found.unwrap(),
                );
            }
        }
    }

    // Everything about viscosities that was foretold has been calculated here, but for the lines of the two whole crudes and the shares of cutter.
    for (mixture, quantity) in held.stamped.keys() {
        println!("stamped {mixture} {quantity}");
    }
    println!("counted {:?}", held.counted);
    for quantity in ["tema viscosity", "residue viscosity"] {
        let all = held.stamped.keys().filter(|(_, q)| *q == quantity).count();
        assert_eq!(held.counted[quantity], all, "{quantity}");
    }
    assert_eq!(held.counted["tema viscosity"], 19);
    assert_eq!(held.counted["burgas viscosity (weight)"], 48);
    assert_eq!(held.counted["burgas viscosity (volume)"], 48);
}
