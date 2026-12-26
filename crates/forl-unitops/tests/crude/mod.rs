//! The crude unit of Radu, Bumbac and Lavric (2022) as `crude::{cuts, tower}` take it: 15,300 t/day on 42 valve trays.
//!
//! Every input is printed. Where the print leaves something open, the choice was written down on the bead before the tower was scored:
//! 340 °C and the flows of the strippers' steam are read off the authors' own flowsheet, which shows none for the light diesel;
//! pressures are above the atmosphere's; the feed enters tray 39, where their computed temperatures jump.
#![allow(dead_code)]

use super::plant::{figures, plant};
use forl_thermo_bridge::gas::GasData;
use forl_unitops::crude::cuts::{Cuts, heat, vapor_pressure};
use forl_unitops::crude::tower::{Fractionated, Pumparound, Side, Tower};
use forl_unitops::network::det;

const CASE: &str = "crude-column/radu";
const SIMULATED: &str = "crude-column/radu-simulated";
const ZERO_K: f64 = 273.15;
const BAR: f64 = 1e5;
const ATMOSPHERE: f64 = 101_325.0;
pub const CUT_K: f64 = 15.0;
pub const TRAYS: [usize; 8] = [1, 2, 4, 12, 14, 20, 25, 42];
/// Name, the tray it is drawn from, the tray its vapors return to.
pub const SIDES: [(&str, usize, usize); 4] = [
    ("kerosene", 12, 10),
    ("light_diesel", 20, 19),
    ("diesel", 25, 23),
    ("gas_oil", 35, 34),
];
const PUMPS: [(&str, usize, usize); 3] =
    [("naphtha", 4, 1), ("kerosene", 12, 10), ("diesel", 25, 23)];

pub fn curve() -> Vec<[f64; 2]> {
    let mut points = vec![[0.0, 0.0]];
    points.extend(
        figures()
            .iter()
            .filter(|f| f.case == "crude-column/radu-boiling")
            .map(|f| {
                let celsius = f
                    .quantity
                    .trim_start_matches("at_")
                    .trim_end_matches("_degC");
                [celsius.parse().expect("a temperature"), f.value() / 100.0]
            }),
    );
    points
}

/// Two more dots of the chart, °C and share. They run into each other in the print, so `figures.tsv` leaves them out.
pub const MERGED_DOTS: [[f64; 2]; 2] = [[17.0, 0.014], [35.0, 0.026]];

pub fn crude(width_k: f64) -> Cuts {
    crude_of(&curve(), width_k)
}

pub fn crude_of(curve: &[[f64; 2]], width_k: f64) -> Cuts {
    let t_day = plant(CASE, "crude");
    Cuts::new(
        curve,
        t_day * 1_000.0 / 24.0,
        plant(CASE, "crude_volume"),
        width_k,
    )
    .expect("a crude")
}

/// The tower as printed. Steam in t/h, for the four strippers in the order of [`SIDES`].
pub fn tower(stripping: [f64; 4]) -> Tower {
    let of = |quantity: &str| plant(CASE, quantity);
    let absolute = |quantity: &str| of(quantity) * BAR + ATMOSPHERE;
    Tower {
        trays: of("trays") as usize,
        feed_tray: 39,
        feed_k: of("feed_temperature") + ZERO_K,
        top_pa: absolute("top_pressure"),
        bottom_pa: absolute("bottom_pressure"),
        condenser_k: of("condenser_temperature") + ZERO_K,
        distillate_kg_h: of("naphtha_flow") * 1_000.0,
        steam_kg_h: of("steam") * 1_000.0,
        steam_k: plant(SIMULATED, "steam_temperature") + ZERO_K,
        feed_steam_kg_h: 0.0,
        sides: SIDES
            .iter()
            .zip(stripping)
            .map(|(&(name, tray, vapor_to), steam)| Side {
                tray,
                vapor_to,
                stripper_trays: 6,
                steam_kg_h: steam * 1_000.0,
                product_kg_h: of(&format!("{name}_flow")) * 1_000.0,
            })
            .collect(),
        pumparounds: PUMPS
            .iter()
            .map(|&(name, tray, back_to)| Pumparound {
                tray,
                back_to,
                cooling_k: of(&format!("{name}_pumparound_cooling")),
                heat_j_h: plant(SIMULATED, &format!("{name}_pumparound")) * 1e9,
            })
            .collect(),
        efficiency: 1.0,
    }
}

/// t/h of steam to the four strippers, read off the authors' flowsheet. It draws none to the light diesel. The diesel's is blurred: 0.6 or
/// 0.8.
pub fn stripping() -> [f64; 4] {
    let of = |name: &str| plant(SIMULATED, &format!("{name}_steam"));
    [of("kerosene"), 0.0, of("diesel"), of("gas_oil")]
}

/// A flow in the authors' chart, as a share of the largest one, which they do not give.
pub fn share(tray: usize, of: &str) -> f64 {
    plant(SIMULATED, &format!("tray_{tray}_{of}_share"))
}

/// The largest vapor and the largest liquid of that chart, t/h. Mass balances around the top of the tower give both: what rises less what falls
/// is what leaves above. Third: the largest gap left in those ten balances.
pub fn largest_flows_of_the_authors() -> [f64; 3] {
    let flow = |name: &str| plant(SIMULATED, &format!("{name}_flow"));
    let steam = plant(CASE, "steam") + stripping().iter().sum::<f64>();
    let top = flow("naphtha") + flow("light_ends") + steam;
    // Below the kerosene's draw it is gone too, and its stripper's steam has not come in yet.
    let below = top + flow("kerosene") - stripping()[0];
    let known: Vec<_> = (6..=9)
        .map(|k| (k, top))
        .chain((14..=19).map(|k| (k, below)))
        .map(|(k, gone)| (share(k, "vapor"), share(k - 1, "liquid"), gone))
        .collect();
    // Least squares for the two.
    let sum = |f: fn(&(f64, f64, f64)) -> f64| known.iter().map(f).sum::<f64>();
    let [vv, vl, ll] = [sum(|x| x.0 * x.0), sum(|x| -x.0 * x.1), sum(|x| x.1 * x.1)];
    let [v, l] = [sum(|x| x.0 * x.2), sum(|x| -x.1 * x.2)];
    let whole = vv * ll - vl * vl;
    let (vapor, liquid) = ((v * ll - l * vl) / whole, (l * vv - v * vl) / whole);
    let worst = known
        .iter()
        .map(|x| (x.0 * vapor - x.1 * liquid - x.2).abs())
        .fold(0.0, f64::max);
    [vapor, liquid, worst]
}

/// The seventeen measured numbers, °C, in the same order as [`computed`] and [`guess`].
pub fn measured() -> Vec<(String, f64)> {
    names()
        .into_iter()
        .map(|name| {
            let value = plant(CASE, &name);
            (name, value)
        })
        .collect()
}

pub fn names() -> Vec<String> {
    let mut names: Vec<String> = TRAYS
        .iter()
        .map(|k| format!("tray_{k}_temperature"))
        .collect();
    names.extend(SIDES.iter().map(|s| format!("{}_temperature", s.0)));
    names.push("naphtha_d86_95_percent".to_owned());
    names.extend(SIDES.iter().map(|s| format!("{}_d86_95_percent", s.0)));
    names
}

pub fn computed(cuts: &Cuts, found: &Fractionated) -> Vec<f64> {
    let mut out: Vec<f64> = TRAYS
        .iter()
        .map(|&k| found.stages[k].kelvin - ZERO_K)
        .collect();
    out.extend(found.sides.iter().map(|p| p.kelvin - ZERO_K));
    let point = |kg_h: &[f64]| cuts.d86_95_c(kg_h).expect("a product");
    out.push(point(&found.distillate.cuts));
    out.extend(found.sides.iter().map(|p| point(&p.cuts)));
    out
}

/// What one would say without a tower. A draw is as hot as crude boils, at the tower's pressure, once all lighter products are over; other
/// trays lie on straight lines between the draws, the condenser and the feed; and the cuts do not overlap.
pub fn guess(tower: &Tower) -> Vec<f64> {
    let curve = curve();
    let reach = |share: f64| -> f64 {
        let i = curve
            .partition_point(|p| p[1] <= share)
            .clamp(1, curve.len() - 1);
        let ([c0, s0], [c1, s1]) = (curve[i - 1], curve[i]);
        c0 + (c1 - c0) * (share - s0) / (s1 - s0)
    };
    let kg_h = plant(CASE, "crude") * 1_000.0 / 24.0;
    let flows: Vec<f64> = std::iter::once(tower.distillate_kg_h)
        .chain(tower.sides.iter().map(|s| s.product_kg_h))
        .map(|m| m / kg_h)
        .collect();
    let residue = plant(CASE, "residue_flow") * 1_000.0 / kg_h;
    let mut below = 1.0 - residue - flows.iter().sum::<f64>();
    let pascal = |tray: usize| {
        tower.top_pa
            + (tower.bottom_pa - tower.top_pa) * (tray - 1) as f64 / (tower.trays - 1) as f64
    };
    let draws: Vec<usize> = std::iter::once(4)
        .chain(tower.sides.iter().map(|s| s.tray))
        .collect();
    let mut line = vec![(0, tower.condenser_k - ZERO_K)];
    let mut points = Vec::new();
    for (&tray, share) in draws.iter().zip(&flows) {
        let boiling_k = reach(below) + ZERO_K;
        let (mut low, mut high) = (250.0, 900.0);
        for _ in 0..80 {
            let middle = 0.5 * (low + high);
            if vapor_pressure(middle, boiling_k).0 < pascal(tray) {
                low = middle;
            } else {
                high = middle;
            }
        }
        line.push((tray, low - ZERO_K));
        // The product's own piece of the curve, as a crude of two thousand slices.
        let edges: Vec<f64> = (0..=2_000)
            .map(|i| reach(below + share * f64::from(i) / 2_000.0))
            .collect();
        let gravity: Vec<f64> = edges
            .windows(2)
            .map(|e| det::exp(det::ln(1.8 * ((e[0] + e[1]) / 2.0 + ZERO_K)) / 3.0))
            .collect();
        let slices = Cuts {
            kg_h: vec![1.0; gravity.len()],
            boiling_k: Vec::new(),
            kg_kmol: Vec::new(),
            edges_c: edges,
            gravity,
            watson: 1.0,
        };
        points.push(slices.d86_95_c(&slices.kg_h).expect("a slice"));
        below += share;
    }
    let feed_c = tower.feed_k - ZERO_K;
    line.extend([(tower.feed_tray, feed_c), (tower.trays, feed_c)]);
    let mut out: Vec<f64> = TRAYS
        .iter()
        .map(|&k| {
            let i = line.partition_point(|p| p.0 <= k).clamp(1, line.len() - 1);
            let ((t0, c0), (t1, c1)) = (line[i - 1], line[i]);
            c0 + (c1 - c0) * (k - t0) as f64 / (t1 - t0) as f64
        })
        .collect();
    out.extend(line[2..6].iter().map(|p| p.1));
    out.extend(points);
    out
}

/// Root of the mean squared miss, K: of the twelve temperatures, and of the five 95% points.
pub fn misses(found: &[f64], measured: &[(String, f64)]) -> [f64; 2] {
    let rms = |range: std::ops::Range<usize>| {
        let n = range.len() as f64;
        let sum: f64 = range.map(|i| det::powi(found[i] - measured[i].1, 2)).sum();
        (sum / n).sqrt()
    };
    [rms(0..12), rms(12..17)]
}

fn total(kg: &[f64]) -> f64 {
    kg.iter().sum()
}

/// Every cut and all heat, stage by stage, added up here from what leaves each stage.
pub fn balances(cuts: &Cuts, tower: &Tower, found: &Fractionated) -> [f64; 2] {
    let (n, kinds) = (found.stages.len(), cuts.kg_h.len());
    let gas = GasData::gri30().expect("gas data");
    let steam_j = |k: f64| gas.enthalpy_j(k, &[("H2O", 1_000.0)]).expect("steam") / 18.015;
    // What comes to each stage less what leaves it: kg/h of each cut, then J/h.
    let mut sum = vec![vec![0.0; kinds + 1]; n];
    let mut carry = |to: usize, kg: &[f64], share: f64, kelvin: f64, vapor: bool, steam: f64| {
        let mut joule = steam * steam_j(kelvin);
        for (c, m) in kg.iter().enumerate() {
            let at = heat(kelvin, cuts.gravity[c]);
            sum[to][c] += share * m;
            joule += share * m * if vapor { at.vapor } else { at.liquid };
        }
        sum[to][kinds] += joule;
    };
    let stage = |i: usize| &found.stages[i];
    for i in 1..n {
        let s = stage(i);
        carry(i, &s.liquid, -1.0, s.kelvin, false, 0.0);
        carry(i, &s.vapor, -1.0, s.kelvin, true, -s.steam_kg_h);
    }
    for i in 1..tower.trays {
        let (above, below) = (stage(i), stage(i + 1));
        carry(i + 1, &above.liquid, 1.0, above.kelvin, false, 0.0);
        carry(i, &below.vapor, 1.0, below.kelvin, true, below.steam_kg_h);
    }
    let reflux = found.reflux_kg_h / total(&stage(0).liquid);
    carry(1, &stage(0).liquid, reflux, stage(0).kelvin, false, 0.0);
    carry(tower.trays, &[], 0.0, tower.steam_k, true, tower.steam_kg_h);
    let (line, steam) = (tower.feed_tray, tower.feed_steam_kg_h);
    carry(line, &[], 0.0, tower.feed_k, true, steam);
    let mut first = tower.trays + 1;
    for (side, product) in tower.sides.iter().zip(&found.sides) {
        let from = stage(side.tray);
        let mut drawn = total(&product.cuts);
        if side.steam_kg_h > 0.0 {
            let last = first + side.stripper_trays - 1;
            let top = stage(first);
            drawn += total(&top.vapor);
            carry(
                side.vapor_to,
                &top.vapor,
                1.0,
                top.kelvin,
                true,
                top.steam_kg_h,
            );
            let share = drawn / total(&from.liquid);
            carry(first, &from.liquid, share, from.kelvin, false, 0.0);
            for k in first..last {
                carry(k + 1, &stage(k).liquid, 1.0, stage(k).kelvin, false, 0.0);
                let below = stage(k + 1);
                carry(k, &below.vapor, 1.0, below.kelvin, true, below.steam_kg_h);
            }
            carry(last, &[], 0.0, tower.steam_k, true, side.steam_kg_h);
            first = last + 1;
        }
        let share = drawn / total(&from.liquid);
        carry(side.tray + 1, &from.liquid, -share, from.kelvin, false, 0.0);
    }
    for (pump, moved) in tower.pumparounds.iter().zip(&found.pumped_kg_h) {
        let from = stage(pump.tray);
        let share = moved / total(&from.liquid);
        carry(pump.tray + 1, &from.liquid, -share, from.kelvin, false, 0.0);
        let cooler = from.kelvin - pump.cooling_k;
        carry(pump.back_to, &from.liquid, share, cooler, false, 0.0);
    }
    // The feed, flashed here once more from what the tower says evaporates: its heat is checked by the whole tower's balance below.
    for (c, m) in cuts.kg_h.iter().enumerate() {
        sum[tower.feed_tray][c] += m;
    }
    let fed_j = -sum[tower.feed_tray][kinds];
    let whole = total(&cuts.kg_h);
    let mut worst = [0.0_f64; 2];
    for (i, row) in sum.iter().enumerate().skip(1) {
        for &m in &row[..kinds] {
            worst[0] = worst[0].max(m.abs() / whole);
        }
        if i != tower.feed_tray {
            worst[1] = worst[1].max(row[kinds].abs() / fed_j);
        }
    }
    // The feed's heat, from its own flash.
    let over = |c: usize| {
        let pa = tower.top_pa
            + (tower.bottom_pa - tower.top_pa) * (tower.feed_tray - 1) as f64
                / (tower.trays - 1) as f64;
        vapor_pressure(tower.feed_k, cuts.boiling_k[c]).0 / pa
    };
    let kmol: Vec<f64> = cuts
        .kg_h
        .iter()
        .zip(&cuts.kg_kmol)
        .map(|(m, w)| m / w)
        .collect();
    let gone = |f: f64| -> Vec<f64> {
        (0..kinds)
            .map(|c| cuts.kg_h[c] * f * over(c) / (1.0 + f * (over(c) - 1.0)))
            .collect()
    };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..60 {
        let f = 0.5 * (low + high);
        let left = tower.feed_steam_kg_h / 18.015 / f
            + (0..kinds)
                .map(|c| kmol[c] * (over(c) - 1.0) / (1.0 + f * (over(c) - 1.0)))
                .sum::<f64>();
        if left > 0.0 { low = f } else { high = f }
    }
    let flashed = gone(low);
    let own: f64 = (0..kinds)
        .map(|c| {
            let at = heat(tower.feed_k, cuts.gravity[c]);
            (cuts.kg_h[c] - flashed[c]) * at.liquid + flashed[c] * at.vapor
        })
        .sum();
    worst[1] = worst[1].max((fed_j / own - 1.0).abs());
    worst
}
