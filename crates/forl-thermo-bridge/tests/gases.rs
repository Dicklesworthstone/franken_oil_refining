//! What a gas plant adds to the light hydrocarbons (RC-33.67): the gases of a cracker and its olefins, the coefficients between two substances, oils as cuts,
//! and each substance's part of a phase's heat. Two tables and an equation of state written here say what is right.

use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::hydrocarbons::{Hydrocarbons, Side};
use forl_thermo_bridge::petroleum::{self, CUT_BOILS_K, CUT_GRAVITY, Cut, WATER_KG_M3};
use std::collections::HashMap;

const HYDROCARBONS: &str = include_str!("../../../tests/fixtures/plant/hydrocarbons.tsv");
/// Copied out of the packages `chemicals` 1.5.2 and `thermo` 0.6.1. `scripts/plant/check_figures.py` compares both tables with the archives.
const GASES: &str = include_str!("../../../tests/fixtures/plant/gases.tsv");
const PAIRS: &str = include_str!("../../../tests/fixtures/plant/interactions.tsv");
const FIGURES: &str = include_str!("../../../tests/fixtures/plant/figures.tsv");
const R: f64 = 8.314_462_618_153_24;
const ATMOSPHERE: f64 = 101_325.0;

type Row = HashMap<&'static str, &'static str>;

fn rows(table: &'static str) -> Vec<Row> {
    let mut lines = table.lines().map(|l| l.split('\t'));
    let head: Vec<_> = lines.next().unwrap().collect();
    let cells = lines.map(|cells| head.iter().copied().zip(cells).collect());
    cells.collect()
}

fn read(row: &Row, column: &str) -> f64 {
    row[column].parse().unwrap()
}

fn printed(case: &str, quantity: &str) -> f64 {
    let row = format!("{case}\t{quantity}\t");
    let rest = FIGURES.lines().find_map(|l| l.strip_prefix(&row)).unwrap();
    rest.split('\t').next().unwrap().parse().unwrap()
}

/// Logarithms of both fugacity coefficients of a half-and-half mixture by Peng and Robinson, 1976. `critical` holds temperature, pressure and acentric factor.
fn equation(t: f64, p: f64, critical: [[f64; 3]; 2], pair: f64, side: Side) -> [f64; 2] {
    let root2 = f64::sqrt(2.0);
    let each = critical.map(|[tc, pc, w]| {
        let m = 0.374_64 + 1.542_26 * w - 0.269_92 * w * w;
        let alpha = (1.0 + m * (1.0 - (t / tc).sqrt())).powi(2);
        [
            0.457_24 * (R * tc).powi(2) / pc * alpha,
            0.077_80 * R * tc / pc,
        ]
    });
    let [[a1, b1], [a2, b2]] = each;
    let across = (a1 * a2).sqrt() * (1.0 - pair);
    let (a, b) = ((a1 + a2 + 2.0 * across) / 4.0, f64::midpoint(b1, b2));
    let (big_a, big_b) = (a * p / (R * t).powi(2), b * p / (R * t));
    // The liquid is the smallest root above B and the vapor the largest. Between B, the cubic's two turning points and the ideal gas it only rises or falls.
    let [c2, c1, c0] = [
        big_b - 1.0,
        big_a - 3.0 * big_b * big_b - 2.0 * big_b,
        -(big_a * big_b - big_b * big_b - big_b.powi(3)),
    ];
    let cubic = |z: f64| ((z + c2) * z + c1) * z + c0;
    let bend = c2 * c2 - 3.0 * c1;
    let turns = [-1.0, 1.0].map(|sign| (sign * bend.max(0.0).sqrt() - c2) / 3.0);
    let mut edges = vec![big_b, 2.0 + big_b];
    edges.extend(turns.into_iter().filter(|z| *z > big_b && *z < 2.0 + big_b));
    edges.sort_by(f64::total_cmp);
    let mut roots = vec![];
    for ends in edges.windows(2) {
        let (mut low, mut high) = (ends[0], ends[1]);
        if cubic(low) * cubic(high) > 0.0 {
            continue;
        }
        for _ in 0..80 {
            let middle = f64::midpoint(low, high);
            if cubic(low) * cubic(middle) > 0.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        roots.push(f64::midpoint(low, high));
    }
    let z = match side {
        Side::Liquid => roots[0],
        Side::Vapor => roots[roots.len() - 1],
    };
    let log = ((z + (1.0 + root2) * big_b) / (z + (1.0 - root2) * big_b)).ln();
    [(a1, b1), (a2, b2)].map(|(own, volume)| {
        let near = f64::midpoint(own, across);
        volume / b * (z - 1.0)
            - (z - big_b).ln()
            - big_a / (2.0 * root2 * big_b) * (2.0 * near / a - volume / b) * log
    })
}

#[test]
fn every_gas_and_every_pair_is_the_tables() {
    let gases = rows(GASES);
    assert_eq!(gases.len(), 13);
    for row in &gases {
        let name = row["substance"];
        let alone = Hydrocarbons::with_cuts(&[name], &[]).unwrap();
        let atoms = ["carbon", "hydrogen", "sulfur", "nitrogen", "oxygen"];
        let counts = atoms.map(|element| read(row, element));
        assert_eq!(
            alone.atoms().next().unwrap().unwrap().map(f64::from),
            counts,
            "{name}"
        );
        let weights = [12.011e-3, 1.008e-3, 32.06e-3, 14.007e-3, 15.999e-3];
        let kg: f64 = counts.iter().zip(weights).map(|(n, w)| n * w).sum();
        assert!((alone.kg_mol()[0] - kg).abs() < 1e-15, "{name}");
        let kelvin = alone.critical_k().next().unwrap();
        assert!((kelvin - read(row, "critical_k")).abs() < 1e-12, "{name}");
        // The second calculation's heat of the ideal gas at 600 K above the one at 25 °C.
        let heat = alone.ideal_j_mol(600.0, &[1.0]).unwrap();
        assert!(
            (heat - read(row, "ideal_600_k_j_mol")).abs() < 1e-3,
            "{name}: {heat}"
        );
        // Nothing here says how viscous such a liquid is.
        let refused = alone.viscosity(300.0, &[1.0]).unwrap_err();
        assert_eq!(refused.refusal_code(), Some(106), "{name}");
    }

    let known: HashMap<&str, [f64; 3]> = rows(HYDROCARBONS)
        .iter()
        .chain(&gases)
        .map(|row| {
            let critical = ["critical_k", "critical_pa", "acentric"].map(|c| read(row, c));
            (row["substance"], critical)
        })
        .collect();
    let gases: Vec<&str> = gases.iter().map(|row| row["substance"]).collect();
    // Between two hydrocarbons, olefins among them, FORL's coefficient is zero whatever is printed.
    let inert = |name: &str| {
        [
            "hydrogen",
            "nitrogen",
            "oxygen",
            "carbon monoxide",
            "carbon dioxide",
            "hydrogen sulfide",
        ]
        .contains(&name)
    };
    let (mut with, mut without, mut largest) = (0, 0, 0.0_f64);
    for row in rows(PAIRS) {
        let both = [row["first"], row["second"]];
        let counts = both.iter().any(|name| inert(name));
        let pair = if counts {
            read(&row, "coefficient")
        } else {
            0.0
        };
        (with, without) = (with + u32::from(counts), without + u32::from(!counts));
        assert!(counts || !both.iter().all(|n| gases.contains(n)) || pair == 0.0);
        let oils = Hydrocarbons::with_cuts(&both, &[]).unwrap();
        let critical = both.map(|name| known[name]);
        for (kelvin, pascal, side) in [
            (300.0, 4e5, Side::Vapor),
            (420.0, 1.2e6, Side::Vapor),
            (260.0, 2.5e6, Side::Liquid),
        ] {
            let there = equation(kelvin, pascal, critical, pair, side);
            let found = oils.phase(kelvin, pascal, &[0.5, 0.5], side).unwrap();
            for (a, b) in found.ln_fugacity.iter().zip(there) {
                largest = largest.max((a - b).abs());
                assert!((a - b).abs() < 1e-9, "{both:?} at {kelvin} K: {a} and {b}");
            }
        }
    }
    println!(
        "number {with} pairs with a gas that is no hydrocarbon, {without} between hydrocarbons, largest difference {largest:.1e}"
    );
    assert_eq!((with, without), (56, 64));
}

/// Lee and Kesler's critical data, with the constants that the figures' table holds.
#[test]
fn critical_data_are_the_printed_laws() {
    let case = "oil/lee-kesler-1976";
    let k: Vec<f64> = (1..=6)
        .map(|i| printed(case, &format!("kelvin_{i}")))
        .collect();
    let b: Vec<f64> = (1..=10)
        .map(|i| printed(case, &format!("ln_bar_{i}")))
        .collect();
    for t in [320.0, 408.0, 480.0, 545.0, 640.0] {
        for s in [0.66, 0.74, 0.83, 0.97] {
            let kelvin = k[0] + k[1] * s + (k[2] + k[3] * s) * t + (k[4] - k[5] * s) * 1e5 / t;
            let ln_bar = b[0] - b[1] / s - (b[2] + b[3] / s + b[4] / (s * s)) * 1e-3 * t
                + (b[5] + b[6] / s + b[7] / (s * s)) * 1e-6 * t * t
                - (b[8] + b[9] / (s * s)) * 1e-10 * t * t * t;
            let [found_k, found_pa] = petroleum::critical(t, s);
            assert!((found_k / kelvin - 1.0).abs() < 1e-14);
            assert!((found_pa / (ln_bar.exp() * 1e5) - 1.0).abs() < 1e-13);
        }
    }
}

fn naphtha() -> (f64, Vec<Cut>, Vec<f64>) {
    let case = "gas-plant/sun-2023";
    let curve = [0, 10, 30, 50, 70, 90, 100].map(|share| {
        [
            f64::from(share) / 100.0,
            printed(case, &format!("naphtha_tbp_{share}")),
        ]
    });
    let gravity = petroleum::gravity(293.15, printed(case, "naphtha_density")).unwrap();
    let (cuts, mass) = petroleum::cuts("naphtha", &curve, gravity, 12.0).unwrap();
    (gravity, cuts, mass)
}

#[test]
fn the_cuts_of_an_oil_weigh_and_fill_what_the_oil_does() {
    let (gravity, cuts, mass) = naphtha();
    // At 20 °C it weighs again what the paper prints.
    let there = printed("gas-plant/sun-2023", "naphtha_density");
    let weighs = petroleum::hot_density(293.15, gravity * WATER_KG_M3);
    assert!((weighs - there).abs() < 1e-6, "{weighs}");
    assert_eq!(cuts.len(), 13);
    assert!((mass.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    let volume: f64 = mass.iter().zip(&cuts).map(|(m, c)| m / c.gravity).sum();
    assert!((volume * gravity - 1.0).abs() < 1e-12);
    // One Watson factor for all of them, evenly spaced boiling points, and heavier molecules in later cuts.
    let factor = |c: &Cut| petroleum::watson_root(c.boils_k) / c.gravity;
    for pair in cuts.windows(2) {
        assert!((factor(&pair[0]) / factor(&pair[1]) - 1.0).abs() < 1e-12);
        assert!((pair[1].boils_k - pair[0].boils_k - 151.0 / 13.0).abs() < 1e-9);
        assert!(pair[1].kg_mol > pair[0].kg_mol);
    }
    // The equation of state lets each of them boil where it boils.
    let mut largest = 0.0_f64;
    for cut in &cuts {
        let alone = Hydrocarbons::with_cuts(&[], std::slice::from_ref(cut)).unwrap();
        let boils = alone.boils(ATMOSPHERE, &[1.0]).unwrap().0;
        largest = largest.max((boils - cut.boils_k).abs());
        assert_eq!(alone.atoms().next(), Some(None));
        assert_eq!(alone.names().next(), Some(cut.name.as_str()));
        // Its vapor is the Bureau's.
        let heat = |kelvin| petroleum::heat(kelvin, cut.gravity).vapor * cut.kg_mol;
        let found = alone.ideal_j_mol(450.0, &[1.0]).unwrap();
        assert!((found / (heat(450.0) - heat(298.15)) - 1.0).abs() < 1e-12);
    }
    println!(
        "number {} cuts, boiling points kept within {largest:.1e} K",
        cuts.len()
    );
    assert!(largest < 1e-6);
}

#[test]
fn an_oil_outside_the_laws_is_refused() {
    let whole = [[0.0, 60.0], [1.0, 200.0]];
    let code = |error: GasError| error.refusal_code();
    let refused = |curve: &[[f64; 2]], gravity, width| {
        code(petroleum::cuts("oil", curve, gravity, width).unwrap_err())
    };
    assert_eq!(refused(&whole, CUT_GRAVITY[1] + 0.01, 10.0), Some(106));
    assert_eq!(refused(&whole, CUT_GRAVITY[0] - 0.01, 10.0), Some(106));
    // Curves that fall, that begin or end in the middle, that have no point, and cuts without width.
    for (curve, width) in [
        (&[[0.0, 60.0], [0.5, 50.0], [1.0, 200.0]][..], 10.0),
        (&[[0.1, 60.0], [1.0, 200.0]], 10.0),
        (&[[0.0, 60.0], [0.9, 200.0]], 10.0),
        (&[], 10.0),
        (&whole, 0.0),
    ] {
        assert!(petroleum::cuts("oil", curve, 0.74, width).is_err());
    }
    // A cut that boils beyond the range of the critical data.
    let (_, cuts, _) = naphtha();
    for boils_k in [CUT_BOILS_K[0] - 1.0, CUT_BOILS_K[1] + 1.0, f64::NAN] {
        let cut = Cut {
            boils_k,
            ..cuts[0].clone()
        };
        assert_eq!(
            code(Hydrocarbons::with_cuts(&["propane"], &[cut]).unwrap_err()),
            Some(106)
        );
    }
}

/// Wet gas over raw gasoline: what a stage of an absorber holds.
fn stage() -> (Hydrocarbons, Vec<f64>, Vec<f64>) {
    let names = [
        "hydrogen",
        "nitrogen",
        "carbon dioxide",
        "ethylene",
        "propylene",
        "isobutane",
    ];
    let (_, cuts, mass) = naphtha();
    let oils = Hydrocarbons::with_cuts(&names, &cuts).unwrap();
    let mut feed = vec![2.0, 2.0, 0.5, 1.5, 3.0, 2.0];
    feed.extend(mass.iter().map(|m| 8.0 * m));
    let whole: f64 = feed.iter().sum();
    let feed: Vec<f64> = feed.iter().map(|n| n / whole).collect();
    let split = oils.split(315.0, 1.24e6, &feed).unwrap();
    assert!(split.vapor > 0.1 && split.vapor < 0.9);
    (oils, split.liquid_shares, split.vapor_shares)
}

#[test]
fn each_substance_has_its_part_of_the_heat() {
    let (oils, x, y) = stage();
    let mut largest = [0.0_f64; 3];
    for (shares, side) in [(&x, Side::Liquid), (&y, Side::Vapor)] {
        for kelvin in [300.0, 360.0] {
            let whole = oils.phase(kelvin, 1.24e6, shares, side).unwrap();
            let parts = oils.partials(kelvin, 1.24e6, shares, side).unwrap();
            assert_eq!(parts.ln_fugacity, whole.ln_fugacity);
            assert_eq!(parts.compressibility, whole.compressibility);
            // Weighted by the shares the parts are the whole.
            let sum: f64 = shares.iter().zip(&parts.j_mol).map(|(x, h)| x * h).sum();
            largest[0] = largest[0].max((sum - whole.j_mol).abs());
            // The slope is how the fugacity turns with temperature.
            let [cold, warm] = [kelvin - 0.01, kelvin + 0.01]
                .map(|t| oils.phase(t, 1.24e6, shares, side).unwrap().ln_fugacity);
            for (i, slope) in parts.slope.iter().enumerate() {
                largest[1] = largest[1].max((slope - (warm[i] - cold[i]) / 0.02).abs());
            }
            // One mole more of a substance brings its part of the heat, at the same temperature and pressure.
            let heat = |i: usize, more: f64| {
                let mut moles = shares.clone();
                moles[i] += more;
                let all: f64 = moles.iter().sum();
                let shares: Vec<f64> = moles.iter().map(|n| n / all).collect();
                all * oils.phase(kelvin, 1.24e6, &shares, side).unwrap().j_mol
            };
            for (i, j_mol) in parts.j_mol.iter().enumerate() {
                let step = 1e-5;
                let found = if shares[i] > step {
                    (heat(i, step) - heat(i, -step)) / (2.0 * step)
                } else {
                    (heat(i, step) - heat(i, 0.0)) / step
                };
                largest[2] = largest[2].max((j_mol - found).abs());
            }
        }
    }
    println!(
        "number parts of the heat: sum {:.1e} J/mol, slopes {:.1e} 1/K, by one more mole {:.1e} J/mol",
        largest[0], largest[1], largest[2]
    );
    assert!(
        largest[0] < 1e-6 && largest[1] < 1e-6 && largest[2] < 1.0,
        "{largest:?}"
    );
}

#[test]
fn a_stage_says_how_its_ratios_and_heats_change() {
    let (oils, x, y) = stage();
    let stage = oils.stage(315.0, 1.24e6, &x, &y).unwrap();
    let mut ratios = vec![0.0; x.len()];
    stage.ratios_at(315.0, &mut ratios);
    let there = oils.ratios(315.0, 1.24e6, &x, &y).unwrap();
    for (i, (a, b)) in ratios.iter().zip(&there).enumerate() {
        assert!((a / b - 1.0).abs() < 1e-12);
        // Both phases are in balance here.
        assert!((x[i] * a - y[i]).abs() < 1e-9);
    }
    // Two kelvin away the straight line over 1/T is still close, and much closer than the ratios themselves moved.
    stage.ratios_at(317.0, &mut ratios);
    let there = oils.ratios(317.0, 1.24e6, &x, &y).unwrap();
    let (mut off, mut moved) = (0.0_f64, 0.0_f64);
    for ((line, exact), (x, y)) in ratios.iter().zip(&there).zip(x.iter().zip(&y)) {
        off = off.max((line / exact - 1.0).abs());
        moved = moved.max((exact / (y / x) - 1.0).abs());
    }
    println!("number two kelvin on: the line is {off:.1e} off, the ratios moved by {moved:.1e}");
    assert!(off < moved / 100.0);
    // How the heats rise is their difference over one kelvin.
    let parts = |kelvin| {
        oils.partials(kelvin, 1.24e6, &y, Side::Vapor)
            .unwrap()
            .j_mol
    };
    for (i, (a, b)) in parts(315.0).iter().zip(&parts(316.0)).enumerate() {
        assert!((stage.vapor[i][0] - a).abs() < 1e-9 && (stage.vapor[i][1] - (b - a)).abs() < 1e-9);
    }
    assert!(stage.compressibility[1] > 2.0 * stage.compressibility[0]);
}
