//! Lee and Kesler's critical data, which every cut of an oil gets, against hydrocarbons whose critical points were measured (RC-33.68).
//!
//! `critical_points.tsv` holds every hydrocarbon with a boiling point above 299 K that stands in three tables of the `chemicals` package: critical points with
//! their errors and boiling points from the CRC Handbook, and densities from the VDI Heat Atlas. Nothing was fitted here, and nobody chose among them. Whether
//! some of them were among the substances to which the law was once fitted is not known. For those that melt above 60 °F the density's law runs on below its
//! range.

use forl_thermo_bridge::petroleum::{CUT_BOILS_K, CUT_GRAVITY, WATER_KG_M3, critical, molar_mass};

const POINTS: &str = include_str!("../../../tests/fixtures/plant/critical_points.tsv");
/// 60 °F.
const COLD_K: f64 = (60.0 + 459.67) / 1.8;

struct Point {
    name: &'static str,
    boils_k: f64,
    gravity: f64,
    /// Critical temperature, critical pressure and molar mass, and by what part of each the law misses.
    measured: [f64; 3],
    misses: [f64; 3],
}

fn points() -> Vec<Point> {
    let mut lines = POINTS
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>());
    let head = lines.next().unwrap();
    lines
        .map(|cells| {
            let text = |name: &str| cells[head.iter().position(|h| *h == name).unwrap()];
            let of = |name: &str| text(name).parse::<f64>().unwrap();
            // VDI Heat Atlas, saturated liquid.
            let left = 1.0 - COLD_K / of("density_k");
            let powers = [0.35, 2.0 / 3.0, 1.0, 4.0 / 3.0].map(|p| left.powf(p));
            let names = ["density_a", "density_b", "density_c", "density_d"];
            let rises = names.into_iter().zip(powers).map(|(n, p)| of(n) * p);
            let gravity = (of("density_critical") + rises.sum::<f64>()) / WATER_KG_M3;
            let boils_k = of("boils_k");
            let [kelvin, pascal] = critical(boils_k, gravity);
            let weighs = 12.011 * of("carbon") + 1.008 * of("hydrogen");
            let measured = [of("measured_k"), of("measured_pa"), weighs];
            let law = [kelvin, pascal, molar_mass(boils_k, gravity)];
            Point {
                name: text("substance"),
                boils_k,
                gravity,
                measured,
                misses: std::array::from_fn(|i| law[i] / measured[i] - 1.0),
            }
        })
        .collect()
}

#[test]
fn the_law_for_cuts_knows_pure_hydrocarbons() {
    let all = points();
    let ends = |of: fn(&Point) -> f64| {
        let each = all.iter().map(of);
        each.fold([f64::MAX, f64::MIN], |[a, b], x| [a.min(x), b.max(x)])
    };
    let [boils, gravities] = [ends(|p| p.boils_k), ends(|p| p.gravity)];
    println!(
        "number {} hydrocarbons boil at {:.1} to {:.1} K, gravities {:.4} to {:.4}",
        all.len(),
        boils[0],
        boils[1],
        gravities[0],
        gravities[1]
    );
    assert_eq!(all.len(), 51);
    // What the limits of a cut claim.
    assert!(CUT_BOILS_K[0] < boils[0] && boils[1] < CUT_BOILS_K[1]);
    assert!(CUT_GRAVITY[0] < gravities[0] && gravities[1] < CUT_GRAVITY[1]);
    // What was found once, rounded up: a coefficient that is copied wrongly moves it.
    let what = ["critical temperature", "critical pressure", "molar mass"];
    let found = [[0.901, 2.01], [4.17, 11.9], [4.25, 11.1]];
    for (i, (what, [usual, most])) in what.into_iter().zip(found).enumerate() {
        let squares: f64 = all.iter().map(|p| p.misses[i] * p.misses[i]).sum();
        let mean = 100.0 * (squares / all.len() as f64).sqrt();
        let by = |p: &&Point| p.misses[i].abs();
        let worst = all.iter().max_by(|a, b| by(a).total_cmp(&by(b))).unwrap();
        println!(
            "number {what}: {mean:.3}% root mean square, {:+.2}% at most, {} ({:.5e} measured)",
            100.0 * worst.misses[i],
            worst.name,
            worst.measured[i]
        );
        assert!(mean < usual && mean > usual - 0.02, "{what}: {mean}");
        assert!(100.0 * by(&worst) < most, "{what}: {}", worst.name);
    }
}
