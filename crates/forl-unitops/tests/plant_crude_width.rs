//! RC-33.16: do ten printed flooding figures give the crude tower's width? They do not, so the state file has none.
//!
//! The paper prints how much capacity ten trays have left before they flood, and no width. A published flooding law turns the flows of a tray into
//! the area it needs. If that law explained the ten figures, one area would fit them all. The rule was fixed on the bead before the law was
//! chosen: foretell each tray from an area set on the other nine, and miss by less than half of what their average flooding misses by, with the
//! flows of FORL's tower and with those of the authors' own simulation.
//!
//! The laws stand here and not in the crate, because nothing uses them. `scripts/plant/crude_width_reference.py` does all of it again without FORL.

#[allow(dead_code)]
#[path = "../examples/crude_tower_state.rs"]
mod crude_tower_state;

use crude_tower_state::crude::{self, CUT_K, stripping};
use crude_tower_state::plant::plant;
use crude_tower_state::{COLUMNS, state};
use forl_unitops::crude::cuts::Cuts;
use forl_unitops::crude::tower::Stage;
use std::collections::BTreeMap;

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/crude_width_reference.tsv");
const TEN: [usize; 10] = [1, 4, 10, 12, 19, 20, 23, 25, 34, 35];
/// The lines of the chart, mm.
const SPACINGS: [f64; 6] = [150.0, 225.0, 300.0, 450.0, 600.0, 900.0];

/// m/s through a tray's net area at which it floods, at a surface tension of 20 mN/m and before the densities: Fair's chart as an equation (Ujile and
/// Iminabo 2014, eq. 11). Nothing outside the chart.
fn capacity(spacing_mm: f64, flow_parameter: f64) -> Option<f64> {
    let of = |name: &str| plant("trays/fair", name);
    let within = |x: f64, name: &str| {
        (of(&format!("smallest_{name}"))..=of(&format!("largest_{name}"))).contains(&x)
    };
    (within(spacing_mm, "spacing") && within(flow_parameter, "flow_parameter")).then(|| {
        of("constant")
            + of("factor")
                * 1e-4
                * spacing_mm.powf(of("spacing_power"))
                * (-of("flow_factor") * flow_parameter.powf(of("flow_power"))).exp()
    })
}

/// Eq. 10 there, from mass flows and densities.
fn flow_parameter(liquid: f64, vapor: f64, liquid_kg_m3: f64, vapor_kg_m3: f64) -> f64 {
    liquid / vapor * (vapor_kg_m3 / liquid_kg_m3).sqrt()
}

/// What eq. 12 there makes of the capacity: the vapor's speed at flood, m/s.
fn flood_speed(capacity: f64, mn_m: f64, liquid_kg_m3: f64, vapor_kg_m3: f64) -> f64 {
    let of = |name: &str| plant("trays/fair", name);
    capacity
        * (mn_m / of("tension")).powf(of("tension_power"))
        * ((liquid_kg_m3 - vapor_kg_m3) / vapor_kg_m3).sqrt()
}

/// Weinaug and Katz, as printed in the Pennsylvania State University's course PNG 520, eq. 18.21.
fn parachor(kg_kmol: f64) -> f64 {
    let of = |name: &str| plant("oil/parachor", name);
    -of("constant")
        + of("first") * kg_kmol
        + of("second") * 1e-4 * kg_kmol * kg_kmol
        + of("third") * 1e3 / kg_kmol
}

/// Macleod and Sugden's law for a mixture, mN/m (eq. 18.20 there). The steam's own part is left out.
fn tension(cuts: &Cuts, stage: &Stage, liquid_kg_m3: f64, vapor_kg_m3: f64) -> f64 {
    let falls: f64 = stage.liquid.iter().sum();
    let rises = stage.vapor.iter().sum::<f64>() + stage.steam_kg_h;
    let root: f64 = (0..cuts.kg_kmol.len())
        .map(|i| {
            let (liquid, vapor) = (stage.liquid[i] / falls, stage.vapor[i] / rises);
            // mol/cm³ in the liquid less that in the vapor.
            let more = (liquid_kg_m3 * liquid - vapor_kg_m3 * vapor) / 1e3 / cuts.kg_kmol[i];
            parachor(cuts.kg_kmol[i]) * more
        })
        .sum();
    root.powi(4)
}

struct Tray {
    flooded: f64,
    vapor_kg_m3: f64,
    liquid_kg_m3: f64,
    mn_m: f64,
    /// kg/s of vapor that rises, liquid that falls, and all liquid before anything is drawn from it. In our tower and in the authors'.
    flows: [[f64; 3]; 2],
}

/// The ten trays with the flows and densities that the scene's file gives for its first hour.
fn trays() -> Vec<Tray> {
    let text = state(&[0]).expect("an hour");
    let (head, rows) = text.split_once(COLUMNS).unwrap();
    let file: BTreeMap<(&str, &str), f64> = rows
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cells| cells.len() == 7 && !cells[3].is_empty())
        .map(|cells| ((cells[1], cells[2]), cells[3].parse().unwrap()))
        .collect();
    let drawn = |tray: &str| -> f64 {
        head.lines()
            .filter_map(|line| line.strip_prefix("# inside\t"))
            .map(|line| line.split('\t').collect::<Vec<_>>())
            .filter(|cells| cells[1] == tray && file[&(cells[0], "gas_share")] == 0.0)
            .map(|cells| file[&(cells[0], "mass_flow")])
            .sum()
    };

    let cuts = crude::crude(CUT_K);
    let found = crude::tower(stripping()).fractionate(&cuts).unwrap();
    let [vapor, liquid, _] = crude::largest_flows_of_the_authors();
    TEN.iter()
        .map(|&k| {
            let name = format!("CDU/tray.{k}");
            let of = |quantity: &str| file[&(&*name, quantity)];
            let (vapor_kg_m3, liquid_kg_m3) = (of("vapor_density"), of("liquid_density"));
            let falls = crude::share(k, "liquid") * liquid / 3.6;
            let left = plant(
                "crude-column/radu-simulated",
                &format!("tray_{k}_capacity_left"),
            );
            Tray {
                flooded: 1.0 - left / 100.0,
                vapor_kg_m3,
                liquid_kg_m3,
                mn_m: tension(&cuts, &found.stages[k], liquid_kg_m3, vapor_kg_m3),
                flows: [
                    [
                        of("vapor_flow") + of("steam_flow"),
                        of("liquid_flow") - drawn(&name),
                        of("liquid_flow"),
                    ],
                    // The authors print no drawn flows. Ours are added.
                    [
                        crude::share(k, "vapor") * vapor / 3.6,
                        falls,
                        falls + drawn(&name),
                    ],
                ],
            }
        })
        .collect()
}

/// Root of the mean squared miss in points of flooding, when each tray is foretold from the others: by one area for all, and by their average.
/// Third: the area from all ten, m².
fn judge(needed: &[f64], flooded: &[f64]) -> [f64; 3] {
    let n = needed.len();
    let fit = |without: usize| {
        let sum = |f: &dyn Fn(usize) -> f64| (0..n).filter(|&i| i != without).map(f).sum::<f64>();
        let share = sum(&|i| needed[i] * flooded[i]) / sum(&|i| needed[i] * needed[i]);
        (share, sum(&|i| flooded[i]) / (n - 1) as f64)
    };
    let (mut law, mut rival) = (0.0, 0.0);
    for i in 0..n {
        let (share, average) = fit(i);
        law += (share * needed[i] - flooded[i]).powi(2);
        rival += (average - flooded[i]).powi(2);
    }
    let points = |sum: f64| 100.0 * (sum / n as f64).sqrt();
    [points(law), points(rival), 1.0 / fit(n).0]
}

/// By the second calculation.
fn reference(case: &str, quantity: &str, at: &str) -> f64 {
    REFERENCE
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|cells| cells[..3] == [case, quantity, at])
        .unwrap_or_else(|| panic!("no {case} {quantity} {at}"))[3]
        .parse()
        .unwrap()
}

/// The example's vapor density, 0.523 kg/m³ at 18 kg/cm², cannot be that of a liquefied gas's vapor. It tests the arithmetic, not a column.
#[test]
fn the_flooding_law_gives_the_example_of_its_print_and_nothing_outside_the_chart() {
    let of = |name: &str| plant("trays/ujile-example", name);
    let (heavy, light) = (of("liquid_density"), of("vapor_density"));
    let flow = flow_parameter(of("liquid_flow"), of("vapor_flow"), heavy, light);
    assert!((flow - of("flow_parameter")).abs() < 5e-6, "{flow}");
    let found = capacity(of("spacing"), flow).unwrap();
    assert!((found - of("capacity")).abs() < 5e-4, "{found}");
    let speed = of("vapor_flow") / 3_600.0 / light / of("net_area");
    let flood = flood_speed(found, of("surface_tension"), heavy, light);
    let percent = 100.0 * speed / (of("system_factor") * flood);
    println!("flow parameter {flow:.5}, capacity {found:.4} m/s, {percent:.2}% of flood");
    assert!((percent - of("flooding")).abs() < 0.2, "{percent}");

    for (spacing, flow) in [(149.0, 0.1), (901.0, 0.1), (600.0, 0.009), (600.0, 2.1)] {
        assert_eq!(capacity(spacing, flow), None, "{spacing} {flow}");
    }
    assert!(capacity(f64::NAN, 0.1).is_none() && capacity(600.0, f64::NAN).is_none());
}

#[test]
fn the_parachor_law_stays_within_8_percent_of_its_own_table() {
    let gaps = [
        ("pentane", 72.15),
        ("hexane", 86.18),
        ("heptane", 100.2),
        ("octane", 114.23),
    ]
    .map(|(name, kg_kmol)| parachor(kg_kmol) / plant("oil/parachor", name) - 1.0);
    println!("law over table, less one: {gaps:.3?}");
    assert!(gaps.iter().all(|g| g.abs() < 0.08), "{gaps:?}");
}

#[test]
fn the_ten_flooding_figures_do_not_give_the_towers_width() {
    let trays = trays();
    let flooded: Vec<f64> = trays.iter().map(|t| t.flooded).collect();
    for (k, tray) in TEN.iter().zip(&trays) {
        let second = reference("tension", "-", &k.to_string());
        assert!(
            (tray.mn_m / second - 1.0).abs() < 1e-5,
            "{} {second}",
            tray.mn_m
        );
    }
    let pulls: Vec<f64> = trays.iter().map(|t| t.mn_m).collect();
    println!("surface tension, mN/m: {pulls:.1?}");

    // A tray's net area is the whole cross-section less one downcomer. The paper prints no downcomer. This share is that of the law's example.
    let example = |name: &str| plant("trays/ujile-example", name);
    let net = example("net_area") / example("cross_section");
    let mut best = [f64::INFINITY; 2];
    let (mut narrow, mut wide) = (f64::INFINITY, 0.0_f64);
    for (tower, whose) in ["ours", "authors"].into_iter().enumerate() {
        for (liquid, which) in [(1, "falls"), (2, "whole")] {
            // With two passes each half of the tray carries half of the liquid. With four, one tray would lie left of the chart.
            for passes in [1.0, 2.0] {
                for law in ["law", "even"] {
                    for spacing in SPACINGS {
                        let needed: Vec<f64> = trays
                            .iter()
                            .map(|t| {
                                let (heavy, light) = (t.liquid_kg_m3, t.vapor_kg_m3);
                                let up = t.flows[tower][0];
                                let flow = flow_parameter(t.flows[tower][liquid], up, heavy, light);
                                let pull = if law == "law" { t.mn_m } else { 20.0 };
                                let found = capacity(spacing, flow / passes).expect("on the chart");
                                up / light / flood_speed(found, pull, heavy, light)
                            })
                            .collect();
                        let [miss, rival, area] = judge(&needed, &flooded);
                        let width = (4.0 * area / net / std::f64::consts::PI).sqrt();
                        let case = format!("{whose}_{which}_{passes}_{law}");
                        let at = format!("{spacing}");
                        for (found, quantity) in [(miss, "miss"), (width, "width")] {
                            let second = reference(&case, quantity, &at);
                            assert!(
                                (found / second - 1.0).abs() < 1e-5,
                                "{case} {at} {quantity}: {found} {second}"
                            );
                        }
                        assert!((rival / reference("rival", "miss", "0") - 1.0).abs() < 1e-6);
                        best[tower] = best[tower].min(miss / rival);
                        (narrow, wide) = (narrow.min(width), wide.max(width));
                    }
                }
            }
        }
    }
    println!(
        "miss over the rival's, at best: our flows {:.2}, the authors' {:.2}",
        best[0], best[1]
    );
    println!("widths that would follow: {narrow:.1} to {wide:.1} m");
    // The rule asks for less than half with both. With our flows no variant comes near.
    assert!(best[0] > 0.8, "{best:?}");
    // With the authors' own flows the law sees more, and still only about half.
    assert!((0.45..0.6).contains(&best[1]), "{best:?}");
    // What the figures would allow is no width.
    assert!(wide / narrow > 1.9, "{narrow} {wide}");
}
