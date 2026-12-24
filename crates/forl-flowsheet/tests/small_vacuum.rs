//! The vacuum tower of a small refinery, foretold from its feed (Osipov and others 2021; RC-33.53).
//!
//! The rule was written on the bead before any number of the unit was read, and the forecast was posted before the gas oil's flow and the tar's analysis
//! were. Nothing is fitted to the plant. It fails: `the_plant` states by how much. Two thirds of the feed's boiling curve are the law of RC-33.52, because
//! the plant's distillation ends at 32 vol%.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_assay::d1160::{Correction, SHARES};
use forl_assay::heavy_end::HeavyEnd;
use forl_unitops::crude::CrudeError;
use forl_unitops::crude::cuts::{Cuts, WATER_KG_M3, heavy_molar_mass, molar_mass};
use forl_unitops::crude::tower::{Fractionated, Pumparound, Side, Tower, flash};
use plant::plant;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/small_vacuum_reference.tsv");
/// What was posted on the bead before the answers were read.
const POSTED: &str = include_str!("../../../tests/fixtures/plant/small_vacuum_forecast.tsv");
const ZERO_C: f64 = 273.15;
const MMHG: f64 = 133.322_368;
const FEED: &str = "vacuum-column/osipov";
/// The two ways of running: tar for bitumen, and tar that is sold.
const WAYS: [&str; 2] = ["vacuum-column/osipov-1", "vacuum-column/osipov-2"];
/// Slices of 15 K up to 700 °C, and what boils above is one: the bead's rule.
const WIDTH_K: f64 = 15.0;
const LAST_C: f64 = 700.0;
/// The tray, counted from the top, onto which the cold gas oil comes back.
const BACK: usize = 1;
/// vol% at which the plant's tar was distilled.
const TAR: [u32; 4] = [6, 12, 23, 34];
/// What the bead's rule allows: vol% of the feed, K and kg/m³ against the plant. Then K and vol% between the two calculations.
const ALLOWED: [f64; 3] = [5.0, 15.0, 10.0];
const APART: [f64; 2] = [0.1, 0.1];

/// Which of the authors' pressures stands at the bottom.
#[derive(Clone, Copy, Debug)]
enum Bottom {
    /// The tar's, unless it is above 200 mm Hg and so a pump's. Then the feed's behind the valve.
    Rule,
    Tar,
    Feed,
}

/// What the bead's rule fixes, and what is told beside it with another value.
#[derive(Clone, Copy, Debug)]
struct Choice {
    efficiency: f64,
    /// Liquid that falls onto the feed tray, vol% of the feed.
    overflash: f64,
    /// Above 32 vol% the curve follows the law of the heavy end. If not, a straight line through the last two points.
    law: bool,
    bottom: Bottom,
}

fn rule() -> Choice {
    Choice {
        efficiency: plant("tray-efficiency/oconnell", "coefficient") / 100.0,
        overflash: plant("crude-column/jechura", "overflash"),
        law: true,
        bottom: Bottom::Rule,
    }
}

fn kelvin(case: &str, quantity: &str) -> f64 {
    plant(case, quantity) + ZERO_C
}

/// The straight line through the two points next to a share.
fn line(points: &[[f64; 2]], share: f64) -> f64 {
    let i = points
        .partition_point(|p| p[1] <= share)
        .clamp(1, points.len() - 1);
    let ([from, low], [to, high]) = (points[i - 1], points[i]);
    from + (to - from) * (share - low) / (high - low)
}

/// The feed's true boiling curve: K at one atmosphere and the share of the volume that boils below.
struct Curve {
    points: Vec<[f64; 2]>,
    above: HeavyEnd,
    law: bool,
}

impl Curve {
    fn new(law: bool) -> Self {
        let printed: Vec<[f64; 2]> = [0, 8, 24, 32]
            .into_iter()
            .map(|percent| {
                [
                    kelvin(FEED, &format!("d1160_{percent}")),
                    f64::from(percent) / 100.0,
                ]
            })
            .collect();
        let half = HeavyEnd::fit(&printed).unwrap().kelvin(SHARES[3]).unwrap();
        let [first, tenth, third] = [0, 1, 2].map(|i| line(&printed, SHARES[i]));
        let correction = Correction::of_d1160([first, tenth, third, half]).unwrap();
        let points: Vec<[f64; 2]> = printed
            .iter()
            .map(|&[k, share]| [correction.to_true(k, share), share])
            .collect();
        let [last_k, last] = points[points.len() - 1];
        let above = HeavyEnd::fit(&points)
            .unwrap()
            .through(last_k, last)
            .unwrap();
        Self { points, above, law }
    }

    fn share(&self, kelvin: f64) -> f64 {
        let n = self.points.len();
        if kelvin > self.points[n - 1][0] && self.law {
            return self.above.share(kelvin);
        }
        let i = self
            .points
            .partition_point(|p| p[0] <= kelvin)
            .clamp(1, n - 1);
        let ([from, low], [to, high]) = (self.points[i - 1], self.points[i]);
        (low + (high - low) * (kelvin - from) / (to - from)).clamp(0.0, 1.0)
    }
}

/// The feed as slices with one Watson factor, which gives them the printed density together.
fn slices(curve: &Curve, way: &str) -> Cuts {
    let start = curve.points[0][0] - ZERO_C;
    let count = ((LAST_C - start) / WIDTH_K).ceil();
    let width = (LAST_C - start) / count;
    let mut edges_c: Vec<f64> = (0..=count as usize)
        .map(|i| start + width * i as f64)
        .collect();
    let mut boiling_k: Vec<f64> = edges_c
        .windows(2)
        .map(|e| 0.5 * (e[0] + e[1]) + ZERO_C)
        .collect();
    boiling_k.push(LAST_C + ZERO_C);
    // Nothing is known of where the last slice ends, and nothing depends on it.
    edges_c.push(LAST_C + WIDTH_K);
    let last = boiling_k.len() - 1;
    let volume: Vec<f64> = (0..=last)
        .map(|i| {
            let to = if i == last {
                1.0
            } else {
                curve.share(edges_c[i + 1] + ZERO_C)
            };
            to - curve.share(edges_c[i] + ZERO_C)
        })
        .collect();
    let roots: Vec<f64> = boiling_k.iter().map(|k| (1.8 * k).cbrt()).collect();
    let weighed: f64 = roots.iter().zip(&volume).map(|(r, v)| r * v).sum();
    let watson = weighed * WATER_KG_M3 / plant(FEED, "density");
    let gravity: Vec<f64> = roots.iter().map(|r| r / watson).collect();
    let m3_h = plant(way, "feed");
    Cuts {
        kg_kmol: boiling_k
            .iter()
            .zip(&gravity)
            .map(|(&b, &g)| {
                if b > 873.15 {
                    heavy_molar_mass(b, g)
                } else {
                    molar_mass(b, g)
                }
            })
            .collect(),
        kg_h: volume
            .iter()
            .zip(&gravity)
            .map(|(v, g)| v * m3_h * g * WATER_KG_M3)
            .collect(),
        edges_c,
        boiling_k,
        gravity,
        watson,
    }
}

/// m³/h, cold.
fn volume(cuts: &Cuts, kg_h: &[f64]) -> f64 {
    let each = kg_h.iter().zip(&cuts.gravity);
    each.map(|(m, g)| m / g).sum::<f64>() / WATER_KG_M3
}

/// The tower with a gas oil of so many kg/h, and so much heat, J/h, and cooling, K, in the oil that comes back.
fn tower(way: &str, choice: Choice, [product_kg_h, heat_j_h, cooling_k]: [f64; 3]) -> Tower {
    let tray = |quantity: &str| plant(FEED, quantity) as usize;
    let [on_tar, on_feed] = ["tar_pressure", "feed_pressure"].map(|name| plant(way, name));
    let bottom = match choice.bottom {
        Bottom::Rule if on_tar > 200.0 => on_feed,
        Bottom::Rule | Bottom::Tar => on_tar,
        Bottom::Feed => on_feed,
    };
    Tower {
        trays: tray("trays"),
        feed_tray: tray("feed_tray"),
        feed_k: kelvin(way, "feed_zone_temperature"),
        top_pa: plant(way, "top_pressure") * MMHG,
        bottom_pa: bottom * MMHG,
        condenser_k: kelvin(way, "top_temperature"),
        distillate_kg_h: 0.0,
        steam_kg_h: plant(way, "steam"),
        steam_k: kelvin(way, "steam_temperature"),
        feed_steam_kg_h: 0.0,
        sides: vec![Side {
            tray: tray("draw_tray"),
            vapor_to: tray("draw_tray") - 1,
            stripper_trays: 0,
            steam_kg_h: 0.0,
            product_kg_h,
        }],
        pumparounds: vec![Pumparound {
            tray: tray("draw_tray"),
            back_to: tray("return_tray"),
            cooling_k,
            heat_j_h,
        }],
        efficiency: choice.efficiency,
    }
}

/// What the rule asks of the tower, and what it is: tray 1 as warm as the measured top, so much liquid on the feed tray, and gas oil that comes back as cold
/// as measured. In K, vol% of the feed, and K.
fn misses(
    cuts: &Cuts,
    way: &str,
    choice: Choice,
    at: [f64; 3],
) -> Result<([f64; 3], Fractionated), CrudeError> {
    let asked = tower(way, choice, at);
    let found = asked.fractionate(cuts)?;
    let falls = &found.stages[asked.feed_tray - 1].liquid;
    let draw_k = found.stages[asked.sides[0].tray].kelvin;
    let left = [
        found.stages[BACK].kelvin - asked.condenser_k,
        100.0 * volume(cuts, falls) / plant(way, "feed") - choice.overflash,
        draw_k - at[2] - kelvin(way, "returning_temperature"),
    ];
    Ok((left, found))
}

/// The tower that does what the rule asks. The result does not depend on the start, but not every start leads there.
fn run(
    curve: &Curve,
    way: &str,
    choice: Choice,
) -> Result<(Cuts, Tower, Fractionated), CrudeError> {
    let cuts = slices(curve, way);
    let rises = without_trays(&cuts, way, choice);
    let mut last = CrudeError::NoConvergence { residual: 1.0 };
    for (part, heat) in STARTS {
        // Gas oil as a part of what a flash sends up, so many J for each kg of it, and oil that is cooled by 150 K.
        let first = [part * rises, part * rises * heat, 150.0];
        match newton(&cuts, way, choice, first) {
            Ok((tower, found)) => return Ok((cuts, tower, found)),
            Err(error) => last = error,
        }
    }
    Err(last)
}

const STARTS: [(f64, f64); 6] = [
    (0.7, 5e5),
    (0.6, 4e5),
    (0.5, 4e5),
    (0.4, 3e5),
    (0.3, 3e5),
    (0.2, 3e5),
];

/// Newton's method for the gas oil, the heat and the cooling.
fn newton(
    cuts: &Cuts,
    way: &str,
    choice: Choice,
    mut at: [f64; 3],
) -> Result<(Tower, Fractionated), CrudeError> {
    let (mut left, mut found) = misses(cuts, way, choice, at)?;
    for _ in 0..60 {
        if left.iter().all(|v| v.abs() < 1e-7) {
            return Ok((tower(way, choice, at), found));
        }
        let steps = [1e-5 * at[0], 1e-5 * at[1], 1e-3];
        let mut slope = [[0.0; 3]; 3];
        for j in 0..3 {
            let mut moved = at;
            moved[j] += steps[j];
            let (other, _) = misses(cuts, way, choice, moved)?;
            for i in 0..3 {
                slope[i][j] = (other[i] - left[i]) / steps[j];
            }
        }
        let step = solve(slope, left);
        let widest = (step[0] / at[0])
            .abs()
            .max((step[1] / at[1]).abs())
            .max((step[2] / 200.0).abs());
        let mut part = (0.2 / widest).min(1.0);
        loop {
            let next = std::array::from_fn(|i| at[i] - part * step[i]);
            match misses(cuts, way, choice, next) {
                Ok(new) => {
                    at = next;
                    (left, found) = new;
                    break;
                }
                Err(error) if part < 1e-3 => return Err(error),
                Err(_) => part *= 0.5,
            }
        }
    }
    Err(CrudeError::NoConvergence {
        residual: left.iter().fold(0.0, |most, v| v.abs().max(most)),
    })
}

/// Cramer's rule.
fn solve(a: [[f64; 3]; 3], b: [f64; 3]) -> [f64; 3] {
    let determinant = |m: [[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let whole = determinant(a);
    std::array::from_fn(|j| {
        let mut other = a;
        for i in 0..3 {
            other[i][j] = b[i];
        }
        determinant(other) / whole
    })
}

/// The residue's D1160 temperatures, K, at the shares at which the plant's tar was distilled, and its density.
fn tar(cuts: &Cuts, found: &Fractionated) -> ([f64; 4], f64) {
    let kg = &found.residue.cuts;
    let all = volume(cuts, kg);
    let mut below = 0.0;
    let mut points = Vec::new();
    for ((m, g), edges) in kg.iter().zip(&cuts.gravity).zip(cuts.edges_c.windows(2)) {
        points.push([edges[0] + ZERO_C, below]);
        below += m / g / WATER_KG_M3 / all;
    }
    let at = |share: f64| line(&points, share);
    // No tray leaves a residue whose first drop boils like the feed's: the start is taken at 1 vol%.
    let correction = Correction::of_true([at(0.01), at(0.1), at(0.3), at(0.5)]).unwrap();
    let printed = TAR.map(|percent| {
        let share = f64::from(percent) / 100.0;
        correction.to_d1160(at(share), share)
    });
    (printed, kg.iter().sum::<f64>() / all)
}

/// kg/h that an equilibrium flash sends up in the feed zone, with the unit's steam.
fn without_trays(cuts: &Cuts, way: &str, choice: Choice) -> f64 {
    flashed(cuts, way, choice).iter().sum()
}

fn flashed(cuts: &Cuts, way: &str, choice: Choice) -> Vec<f64> {
    let tower = tower(way, choice, [1.0; 3]);
    let part = (tower.feed_tray - 1) as f64 / (tower.trays - 1) as f64;
    let pascal = tower.top_pa + (tower.bottom_pa - tower.top_pa) * part;
    flash(cuts, tower.feed_k, pascal, plant(way, "steam")).unwrap()
}

/// Everything that is compared, by name: vol% of the feed, °C and kg/m³.
fn numbers(curve: &Curve, way: &str, choice: Choice) -> BTreeMap<String, f64> {
    let (cuts, tower, found) = run(curve, way, choice).unwrap();
    let part = |kg_h: &[f64]| 100.0 * volume(&cuts, kg_h) / plant(way, "feed");
    let (points, density) = tar(&cuts, &found);
    let mut all = BTreeMap::from(
        [
            ("gas_oil", part(&found.sides[0].cuts)),
            ("top", part(&found.gas)),
            ("tar", part(&found.residue.cuts)),
            ("flash", part(&flashed(&cuts, way, choice))),
            ("tar_density", density),
        ]
        .map(|(name, value)| (name.to_string(), value)),
    );
    for (percent, k) in TAR.iter().zip(points) {
        all.insert(format!("tar_{percent}"), k - ZERO_C);
    }
    for (i, stage) in found.stages[..=tower.trays].iter().enumerate() {
        all.insert(format!("stage_{i}"), stage.kelvin - ZERO_C);
    }
    all
}

/// The rule's tower for both ways of running.
static FOUND: LazyLock<[BTreeMap<String, f64>; 2]> = LazyLock::new(|| {
    let curve = Curve::new(true);
    WAYS.map(|way| numbers(&curve, way, rule()))
});

/// Way, quantity and value of a table.
fn table(text: &'static str) -> impl Iterator<Item = (&'static str, &'static str, f64)> {
    text.lines().skip(1).map(|line| {
        let cells: Vec<&str> = line.split('\t').collect();
        (cells[0], cells[1], cells[2].parse().unwrap())
    })
}

/// What the plant printed for one of [`numbers`].
fn measured(way: &str, name: &str) -> Option<f64> {
    match name {
        "gas_oil" => Some(100.0 * plant(way, "gas_oil") / plant(way, "feed")),
        "stage_13" => Some(plant(way, "bottom_temperature")),
        // The tar was analysed for the first way of running only.
        "tar_density" | "tar_6" | "tar_12" | "tar_23" | "tar_34" if way == WAYS[0] => {
            Some(plant(way, name))
        }
        _ => None,
    }
}

fn rms(misses: &[f64]) -> f64 {
    (misses.iter().map(|m| m * m).sum::<f64>() / misses.len() as f64).sqrt()
}

/// vol% of the feed that boils below the cut between gas oil and residue of another plant, after its rebuild.
fn cut() -> f64 {
    let fahrenheit = plant("vacuum-column/lujan-after", "heavy_gas_oil_cut_point");
    100.0 * Curve::new(true).share((fahrenheit - 32.0) / 1.8 + ZERO_C)
}

fn verdict(name: &str, holds: bool, text: &str) {
    println!(
        "verdict {name} {}: {text}",
        if holds { "holds" } else { "fails" }
    );
}

#[test]
fn the_second_calculation() {
    let curve = Curve::new(true);
    let mut most: f64 = 0.0;
    for (way, name, second) in table(SECOND) {
        let own = match name.strip_prefix("true_") {
            Some(i) => curve.points[i.parse::<usize>().unwrap()][0] - ZERO_C,
            None => FOUND[way.parse::<usize>().unwrap() - 1][name],
        };
        let products = ["gas_oil", "top", "tar", "flash"];
        let allowed = APART[usize::from(products.contains(&name))];
        let seen = WAYS
            .iter()
            .find(|w| w.ends_with(way))
            .and_then(|w| measured(w, name));
        let seen = seen.map_or("-".to_string(), |v| format!("{v:.2}"));
        println!("number {way} {name} {own:.5} {second:.5} {seen} {allowed}");
        most = most.max((own - second).abs() / allowed);
    }
    let text = format!("at most {most:.3} of what is allowed");
    verdict("second_calculation", most < 1.0, &text);
    assert!(most < 0.2, "{most}");
}

#[test]
fn the_posted_forecast() {
    for (way, name, posted) in table(POSTED) {
        let own = match name {
            "cut" => cut(),
            _ => FOUND[way.parse::<usize>().unwrap() - 1][name],
        };
        assert!(
            (own - posted).abs() < 0.06,
            "{way} {name}: {own}, posted {posted}"
        );
    }
}

/// Only the last of the rule's four judgments holds.
#[test]
fn the_plant() {
    let drawn = WAYS.map(|way| measured(way, "gas_oil").unwrap());
    let own = [0, 1].map(|i| FOUND[i]["gas_oil"]);
    let misses = |guess: [f64; 2]| [guess[0] - drawn[0], guess[1] - drawn[1]];
    let gas_oil = misses(own);
    let text = format!(
        "{:.2} and {:.2} vol% of the feed where the plant drew {:.2} and {:.2}, {:+.2} and {:+.2}; allowed {}",
        own[0], own[1], drawn[0], drawn[1], gas_oil[0], gas_oil[1], ALLOWED[0]
    );
    let holds = gas_oil.iter().all(|m| m.abs() <= ALLOWED[0]);
    verdict("gas_oil", holds, &text);

    let points = TAR.map(|percent| {
        let name = format!("tar_{percent}");
        FOUND[0][&name] - plant(WAYS[0], &name)
    });
    let distilled = rms(&points);
    let text = format!(
        "{distilled:.1} K at 6, 12, 23 and 34 vol% ({:+.1}, {:+.1}, {:+.1}, {:+.1}); allowed {}",
        points[0], points[1], points[2], points[3], ALLOWED[1]
    );
    verdict("tar_distillation", distilled <= ALLOWED[1], &text);

    let [own, seen] = [FOUND[0]["tar_density"], plant(WAYS[0], "tar_density")];
    let density = own - seen;
    let text = format!(
        "{own:.1} kg/m3 where {seen:.1} was measured, {density:+.1}; allowed {}",
        ALLOWED[2]
    );
    verdict("tar_density", density.abs() <= ALLOWED[2], &text);

    let tower = rms(&gas_oil);
    let rivals = [
        rms(&misses([0, 1].map(|i| FOUND[i]["flash"]))),
        rms(&misses([cut(); 2])),
    ];
    let text = format!(
        "the tower misses the gas oil by {tower:.2} vol%, a flash without trays by {:.2}, another plant's cut point by {:.2}",
        rivals[0], rivals[1]
    );
    verdict("rivals", rivals.iter().all(|r| tower < *r), &text);

    let lowest = [0, 1].map(|i| FOUND[i]["stage_13"] - measured(WAYS[i], "stage_13").unwrap());
    println!(
        "also lowest_tray: {:+.1} and {:+.1} K from the measured one",
        lowest[0], lowest[1]
    );
    // What docs/twin.md states.
    let one = |v: f64| (10.0 * v).round() / 10.0;
    assert_eq!(gas_oil.map(one), [13.5, -6.5]);
    assert_eq!([distilled, density, tower].map(one), [23.7, 13.0, 10.6]);
    assert_eq!(rivals.map(one), [25.2, 36.0]);
    assert_eq!(lowest.map(one), [0.0, -8.5]);
}

/// Told, not judged: how the forecast moves with what nobody printed. The curve above 32 vol% decides more than trays and overflash.
#[test]
fn what_moves_it() {
    let own = rule();
    let [mut less, mut more, mut straight] = [own; 3];
    less.efficiency = 0.3;
    more.overflash = 6.0;
    straight.law = false;
    let [mut on_tar, mut on_feed] = [own; 2];
    on_tar.bottom = Bottom::Tar;
    on_feed.bottom = Bottom::Feed;
    let told = [
        ("efficiency_0.3", less),
        ("overflash_6", more),
        ("straight_line", straight),
        ("tar_pressure", on_tar),
        ("feed_pressure", on_feed),
    ];
    let moved = told.map(|(name, choice)| {
        let curve = Curve::new(choice.law);
        let found = WAYS.map(|way| numbers(&curve, way, choice));
        println!(
            "also {name}: gas oil {:.2} and {:.2} vol%, tar {:.2} and {:.2}, {:.1} kg/m3",
            found[0]["gas_oil"],
            found[1]["gas_oil"],
            found[0]["tar"],
            found[1]["tar"],
            found[0]["tar_density"]
        );
        [0, 1].map(|i| found[i]["gas_oil"] - FOUND[i]["gas_oil"])
    });
    for i in 0..2 {
        assert!(moved[0][i].abs() < 0.5, "{moved:?}");
        assert!(moved[1][i].abs() < 3.0, "{moved:?}");
        assert!(moved[2][i] < -8.0, "{moved:?}");
    }
}
