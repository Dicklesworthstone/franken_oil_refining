//! A crude tower, tray by tray: one feed, side products with their strippers, pumparounds and stripping steam. A vacuum tower is one too: its
//! feed enters on the lowest tray with the furnace's steam, and all liquid of stage 0 falls back.
//!
//! Stage 0 is the condenser, 1 the top tray, and the trays of each stripper follow the tower's. Every cut and all heat balance on
//! every stage. On each the vapor that the tray makes is in equilibrium with its liquid, steam fills its share of the pressure, and a
//! Murphree efficiency may let some of the vapor pass. The products' flows and the pumparounds' heat are given; temperatures and
//! compositions follow.
//!
//! Steam that would condense on a tray is refused. Left out: heat lost through the wall, entrained liquid, and cracking in the furnace.
//! Steam's enthalpy is FrankenSim's.

use super::CrudeError;
use super::cuts::{Cuts, HEAT_RANGE_K, Heat, heat, vapor_pressure};
use crate::network::limits::{LimitUse, Origin};
use forl_qty::det;
use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::water::Saturation;

pub const WATER_KG_KMOL: f64 = 18.015; // numbers: exact
const ROUNDS: usize = 200;
/// Largest part of any balance that may be left.
const TOLERANCE: f64 = 1e-11; // numbers: solver
/// Stands for a split that takes all: 1 / (1 + exp(-40)) is 1.
const ALL: f64 = 40.0; // numbers: solver

/// A liquid product: taken from a tray, stripped with steam, its vapors returned to a tray above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side {
    pub tray: usize,
    pub vapor_to: usize,
    /// Of the stripper. Without steam nothing rises there and the product leaves as it is drawn.
    pub stripper_trays: usize,
    pub steam_kg_h: f64,
    pub product_kg_h: f64,
}

/// Liquid drawn from a tray, cooled, and returned to a tray above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pumparound {
    pub tray: usize,
    pub back_to: usize,
    pub cooling_k: f64,
    pub heat_j_h: f64,
}

/// Trays count from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Tower {
    pub trays: usize,
    pub feed_tray: usize,
    pub feed_k: f64,
    /// Absolute.
    pub top_pa: f64,
    pub bottom_pa: f64,
    pub condenser_k: f64,
    /// 0: all of the condenser's liquid goes back.
    pub distillate_kg_h: f64,
    /// Steam under the lowest tray. A tower whose feed enters there can do without.
    pub steam_kg_h: f64,
    /// Of all steam but the feed's.
    pub steam_k: f64,
    /// Steam in the feed, as hot as the feed.
    pub feed_steam_kg_h: f64,
    pub sides: Vec<Side>,
    pub pumparounds: Vec<Pumparound>,
    /// Share of the way to equilibrium that the vapor gets on each tray.
    pub efficiency: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    pub kelvin: f64,
    pub pascal: f64,
    /// What leaves the stage, kg/h of each cut. The liquid is counted before anything is drawn from it.
    pub liquid: Vec<f64>,
    pub vapor: Vec<f64>,
    pub steam_kg_h: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Product {
    pub kelvin: f64,
    /// kg/h of each cut.
    pub cuts: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fractionated {
    /// The condenser, the trays from the top, then the trays of each stripper that has steam.
    pub stages: Vec<Stage>,
    pub distillate: Product,
    pub sides: Vec<Product>,
    pub residue: Product,
    /// Gas that the condenser leaves, kg/h of each cut.
    pub gas: Vec<f64>,
    pub reflux_kg_h: f64,
    /// Liquid that each pumparound moves.
    pub pumped_kg_h: Vec<f64>,
    /// Vapor in the feed as it enters, kg/h.
    pub flashed_kg_h: f64,
    /// What the feed's oil brings, J/h above liquid oil at 0 °C.
    pub feed_j_h: f64,
    /// Heat taken out in the condenser, J/h.
    pub condenser_j_h: f64,
    /// How near a tray came to the end of the oils' heat data, and to steam that turns to water.
    pub limits: Vec<LimitUse>,
}

/// A liquid stream's way: from a stage to a stage, the whole of it or the share that a split gives or takes.
struct Way {
    from: usize,
    to: usize,
    split: Option<usize>,
    sign: f64,
}

/// The tower as numbered stages.
struct Stages<'a> {
    tower: &'a Tower,
    cuts: &'a Cuts,
    count: usize,
    pascal: Vec<f64>,
    /// kmol/h of steam that rises from each stage, and J/h of steam that enters it.
    steam: Vec<f64>,
    steam_j: Vec<f64>,
    /// Where the vapor of each stage goes. The condenser's goes nowhere.
    rises_to: Vec<Option<usize>>,
    falls: Vec<Way>,
    /// Lowest stage of each side's stripper, if it has one.
    foot: Vec<Option<usize>>,
    fed_kmol: Vec<f64>,
    fed_j: f64,
    flashed_kg_h: f64,
    water: GasData,
}

struct State {
    kelvin: Vec<f64>,
    /// ln of the vapor that each stage makes over its liquid, in kmol.
    ratio: Vec<f64>,
    /// Shares of a tray's liquid: the reflux, each side draw, each pumparound; as ln(s / (1 - s)).
    splits: Vec<f64>,
}

/// Everything that follows from a state.
struct Flows {
    liquid: Vec<Vec<f64>>,
    vapor: Vec<Vec<f64>>,
    left: Vec<f64>,
}

/// Solves `a x = b` for `width` right-hand sides in place, rows first, with partial pivoting.
pub(crate) fn solve(a: &mut [f64], b: &mut [f64], n: usize, width: usize) -> bool {
    for k in 0..n {
        let pivot = (k..n).fold(k, |p, i| {
            if a[i * n + k].abs() > a[p * n + k].abs() {
                i
            } else {
                p
            }
        });
        let top = a[pivot * n + k];
        if !top.is_finite() || top == 0.0 {
            return false;
        }
        if pivot != k {
            for j in 0..n {
                a.swap(k * n + j, pivot * n + j);
            }
            for j in 0..width {
                b.swap(k * width + j, pivot * width + j);
            }
        }
        for i in k + 1..n {
            let factor = a[i * n + k] / a[k * n + k];
            if factor != 0.0 {
                for j in k..n {
                    a[i * n + j] -= factor * a[k * n + j];
                }
                for j in 0..width {
                    b[i * width + j] -= factor * b[k * width + j];
                }
            }
        }
    }
    for k in (0..n).rev() {
        for j in 0..width {
            let mut sum = b[k * width + j];
            for i in k + 1..n {
                sum -= a[k * n + i] * b[i * width + j];
            }
            b[k * width + j] = sum / a[k * n + k];
        }
    }
    true
}

/// kg/h of each cut in the vapor of an oil at equilibrium. Steam only thins the vapor.
pub fn flash(
    cuts: &Cuts,
    kelvin: f64,
    pascal: f64,
    steam_kg_h: f64,
) -> Result<Vec<f64>, CrudeError> {
    super::within("kelvin", kelvin, HEAT_RANGE_K)?;
    let positive = |v: f64| v.is_finite() && v > 0.0;
    if !(positive(pascal) && steam_kg_h.is_finite() && steam_kg_h >= 0.0) {
        return Err(CrudeError::InvalidSpecification);
    }
    let over: Vec<f64> = cuts
        .boiling_k
        .iter()
        .map(|&b| vapor_pressure(kelvin, b).0 / pascal)
        .collect();
    let steam = steam_kg_h / WATER_KG_KMOL;
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..60 {
        let share = 0.5 * (low + high); // numbers: solver
        let sum: f64 = cuts
            .kg_h
            .iter()
            .zip(&cuts.kg_kmol)
            .zip(&over)
            .map(|((m, w), k)| m / w * (k - 1.0) / (1.0 + share * (k - 1.0)))
            .sum();
        if sum + steam / share > 0.0 {
            low = share;
        } else {
            high = share;
        }
    }
    Ok(cuts
        .kg_h
        .iter()
        .zip(&over)
        .map(|(m, k)| m * low * k / (1.0 + low * (k - 1.0)))
        .collect())
}

impl Tower {
    fn check(&self, cuts: &Cuts) -> Result<(), CrudeError> {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let not_negative = |v: f64| v.is_finite() && v >= 0.0;
        let above = |to: usize, from: usize| to >= 1 && to < from && from < self.trays;
        let sides = self.sides.iter().all(|s| {
            above(s.vapor_to, s.tray)
                && not_negative(s.steam_kg_h)
                && (s.steam_kg_h == 0.0 || (1..=12).contains(&s.stripper_trays))
                && positive(s.product_kg_h)
        });
        let pumps = self
            .pumparounds
            .iter()
            .all(|p| above(p.back_to, p.tray) && positive(p.cooling_k) && positive(p.heat_j_h));
        let asked: f64 =
            self.distillate_kg_h + self.sides.iter().map(|s| s.product_kg_h).sum::<f64>();
        let sound = (3..=80).contains(&self.trays)
            && (2..=self.trays).contains(&self.feed_tray)
            && sides
            && pumps
            && positive(self.top_pa)
            && self.bottom_pa.is_finite()
            && self.bottom_pa >= self.top_pa
            && not_negative(self.steam_kg_h)
            && (self.steam_kg_h > 0.0 || self.feed_tray == self.trays)
            && not_negative(self.feed_steam_kg_h)
            && not_negative(self.distillate_kg_h)
            // Something has to leave at the top.
            && self.steam_kg_h + self.feed_steam_kg_h + self.distillate_kg_h > 0.0
            && asked < cuts.kg_h.iter().sum()
            && positive(self.efficiency)
            && self.efficiency <= 1.0;
        if !sound {
            return Err(CrudeError::InvalidSpecification);
        }
        for (name, kelvin) in [("feed_k", self.feed_k), ("condenser_k", self.condenser_k)] {
            super::within(name, kelvin, HEAT_RANGE_K)?;
        }
        Ok(())
    }

    /// Separates `cuts` into the asked flows, or says why it cannot.
    pub fn fractionate(&self, cuts: &Cuts) -> Result<Fractionated, CrudeError> {
        self.check(cuts)?;
        let stages = Stages::new(self, cuts)?;
        let mut state = stages.start();
        let (mut at, mut jacobian) = stages.balance(&state, true)?;
        let size = |left: &[f64]| det::sqrt(left.iter().map(|v| v * v).sum::<f64>());
        for _ in 0..ROUNDS {
            if at.left.iter().all(|v| v.abs() < TOLERANCE) {
                return stages.accept(&state, at);
            }
            let mut step: Vec<f64> = at.left.iter().map(|v| -v).collect();
            let unknowns = step.len();
            if !solve(&mut jacobian, &mut step, unknowns, 1) {
                break;
            }
            let hottest = step[..stages.count - 1]
                .iter()
                .fold(0.0_f64, |m, v| m.max(v.abs()));
            let widest = step[stages.count - 1..]
                .iter()
                .fold(0.0_f64, |m, v| m.max(v.abs()));
            // At most 25 K and a factor of 2.2 in one step, and shorter while that brings the balances no closer.
            // numbers: solver
            let mut share = (25.0 / hottest).min(0.8 / widest).min(1.0);
            let before = size(&at.left);
            let mut next = state.moved(&step, share);
            for _ in 0..8 {
                if let Ok((flows, _)) = stages.balance(&next, false)
                    && size(&flows.left) < before * (1.0 - 0.1 * share)
                {
                    break;
                }
                share *= 0.5; // numbers: solver
                next = state.moved(&step, share);
            }
            state = next;
            (at, jacobian) = stages.balance(&state, true)?;
        }
        Err(CrudeError::NoConvergence {
            residual: size(&at.left),
        })
    }
}

impl State {
    fn moved(&self, step: &[f64], share: f64) -> Self {
        let n = self.kelvin.len();
        let mut next = Self {
            kelvin: self.kelvin.clone(),
            ratio: self.ratio.clone(),
            splits: self.splits.clone(),
        };
        let (kelvin, rest) = step.split_at(n - 1);
        let (ratio, splits) = rest.split_at(n);
        for (old, by) in next.kelvin[1..]
            .iter_mut()
            .zip(kelvin)
            .chain(next.ratio.iter_mut().zip(ratio))
            .chain(next.splits.iter_mut().zip(splits))
        {
            *old += share * by;
        }
        next
    }
}

impl<'a> Stages<'a> {
    fn new(tower: &'a Tower, cuts: &'a Cuts) -> Result<Self, CrudeError> {
        let trays = tower.trays;
        let water = GasData::gri30()?;
        let entering = |kg_h: f64, kelvin: f64| -> Result<f64, CrudeError> {
            let kmol = kg_h / WATER_KG_KMOL;
            Ok(kmol * 1_000.0 * water.enthalpy_j(kelvin, &[("H2O", 1.0)])?)
        };
        let mut pascal = vec![tower.top_pa];
        pascal.extend((0..trays).map(|i| {
            tower.top_pa + (tower.bottom_pa - tower.top_pa) * i as f64 / (trays - 1) as f64
        }));
        let mut steam = vec![tower.steam_kg_h / WATER_KG_KMOL; trays + 1];
        let mut steam_j = vec![0.0; trays + 1];
        steam_j[trays] = entering(tower.steam_kg_h, tower.steam_k)?;
        for s in &mut steam[1..=tower.feed_tray] {
            *s += tower.feed_steam_kg_h / WATER_KG_KMOL;
        }
        steam_j[tower.feed_tray] += entering(tower.feed_steam_kg_h, tower.feed_k)?;
        let mut rises_to: Vec<Option<usize>> = (0..=trays).map(|i| i.checked_sub(1)).collect();
        let way = |from, to, split, sign| Way {
            from,
            to,
            split,
            sign,
        };
        let mut falls: Vec<Way> = (1..trays).map(|i| way(i, i + 1, None, 1.0)).collect();
        falls.push(way(0, 1, Some(0), 1.0));
        let mut foot = Vec::new();
        for (i, side) in tower.sides.iter().enumerate() {
            falls.push(way(side.tray, side.tray + 1, Some(1 + i), -1.0));
            if side.steam_kg_h == 0.0 {
                foot.push(None);
                continue;
            }
            let (first, kmol) = (pascal.len(), side.steam_kg_h / WATER_KG_KMOL);
            let last = first + side.stripper_trays - 1;
            for s in &mut steam[1..=side.vapor_to] {
                *s += kmol;
            }
            falls.push(way(side.tray, first, Some(1 + i), 1.0));
            falls.extend((first..last).map(|k| way(k, k + 1, None, 1.0)));
            rises_to.push(Some(side.vapor_to));
            rises_to.extend((first..last).map(Some));
            pascal.extend(
                (first..=last)
                    .map(|_| pascal[side.tray])
                    .collect::<Vec<_>>(),
            );
            steam.extend((first..=last).map(|_| kmol));
            steam_j.extend((first..=last).map(|_| 0.0));
            steam_j[last] = entering(side.steam_kg_h, tower.steam_k)?;
            foot.push(Some(last));
        }
        for (i, pump) in tower.pumparounds.iter().enumerate() {
            let split = Some(1 + tower.sides.len() + i);
            falls.push(way(pump.tray, pump.tray + 1, split, -1.0));
            falls.push(way(pump.tray, pump.back_to, split, 1.0));
        }
        steam[0] = steam[1];
        let fed_kmol = cuts
            .kg_h
            .iter()
            .zip(&cuts.kg_kmol)
            .map(|(m, w)| m / w)
            .collect();
        let mut stages = Self {
            tower,
            cuts,
            count: pascal.len(),
            pascal,
            steam,
            steam_j,
            rises_to,
            falls,
            foot,
            fed_kmol,
            fed_j: 0.0,
            flashed_kg_h: 0.0,
            water,
        };
        stages.feed()?;
        Ok(stages)
    }

    /// Heat and vapor of the crude as it leaves the furnace line, at equilibrium.
    fn feed(&mut self) -> Result<(), CrudeError> {
        let (kelvin, pascal) = (self.tower.feed_k, self.pascal[self.tower.feed_tray]);
        let vapor = flash(self.cuts, kelvin, pascal, self.tower.feed_steam_kg_h)?;
        (self.fed_j, self.flashed_kg_h) = (0.0, vapor.iter().sum());
        for ((kg, vapor), &gravity) in self.cuts.kg_h.iter().zip(&vapor).zip(&self.cuts.gravity) {
            let at = heat(kelvin, gravity);
            self.fed_j += (kg - vapor) * at.liquid + vapor * at.vapor;
        }
        Ok(())
    }

    /// Where the steps begin: a straight line of temperatures, and round shares.
    /// numbers: solver
    fn start(&self) -> State {
        let tower = self.tower;
        let line = |i: usize| {
            let down = (i as f64 / tower.feed_tray as f64).min(1.0);
            let top = tower.condenser_k + 45.0;
            top + (tower.feed_k - 20.0 - top) * down
        };
        let mut kelvin: Vec<f64> = (0..=tower.trays).map(line).collect();
        kelvin[0] = tower.condenser_k;
        let mut ratio: Vec<f64> = (0..=tower.trays)
            .map(|i| if i < tower.feed_tray { 3.0 } else { 0.35 })
            .collect();
        ratio[0] = 0.4;
        for side in tower.sides.iter().filter(|s| s.steam_kg_h > 0.0) {
            for k in 0..side.stripper_trays {
                kelvin.push(kelvin[side.tray] - 2.0 * (k + 1) as f64);
                ratio.push(0.25);
            }
        }
        let logit = |s: f64| det::ln(s / (1.0 - s));
        let mut splits = vec![if tower.distillate_kg_h > 0.0 {
            logit(0.6)
        } else {
            ALL
        }];
        splits.extend(tower.sides.iter().map(|_| logit(0.25)));
        splits.extend(tower.pumparounds.iter().map(|_| logit(0.4)));
        State {
            kelvin,
            ratio: ratio.into_iter().map(det::ln).collect(),
            splits,
        }
    }

    /// J/kmol of steam and its slope.
    fn steam_heat(&self, kelvin: f64) -> Result<[f64; 2], CrudeError> {
        let at = |k: f64| self.water.enthalpy_j(k, &[("H2O", 1_000.0)]);
        // A difference over 0.2 K: the slope only guides the steps.
        Ok([at(kelvin)?, (at(kelvin + 0.1)? - at(kelvin - 0.1)?) / 0.2]) // numbers: solver
    }

    /// What the balances leave, and how that changes with each unknown, rows first.
    #[allow(clippy::too_many_lines)]
    fn balance(&self, state: &State, slopes: bool) -> Result<(Flows, Vec<f64>), CrudeError> {
        let (n, cuts, tower) = (self.count, self.cuts, self.tower);
        let kinds = cuts.boiling_k.len();
        let share: Vec<f64> = state
            .splits
            .iter()
            .map(|x| 1.0 / (1.0 + det::exp(-x)))
            .collect();
        let splits = share.len();
        let unknowns = 2 * n - 1 + splits;
        let (ratio_at, split_at) = (n - 1, 2 * n - 1);
        for &kelvin in &state.kelvin {
            super::within("kelvin", kelvin, HEAT_RANGE_K)?;
        }

        // Liquid that comes to a stage (rows) from a stage (columns).
        let mut down = vec![0.0; n * n];
        for w in &self.falls {
            down[w.to * n + w.from] += w.sign * w.split.map_or(1.0, |s| share[s]);
        }
        // Vapor that leaves a stage, from the vapor that each stage makes. All vapor comes from stages with higher numbers.
        let pass = |i: usize| if i == 0 { 0.0 } else { 1.0 - tower.efficiency };
        let mut leaving = vec![0.0; n * n];
        for i in (0..n).rev() {
            leaving[i * n + i] = 1.0;
            for from in (0..n).filter(|&k| self.rises_to[k] == Some(i)) {
                for j in 0..n {
                    leaving[i * n + j] += pass(i) * leaving[from * n + j];
                }
            }
        }
        // The same less what comes from below: what the vapor carries off a stage.
        let mut net = leaving.clone();
        for from in 0..n {
            if let Some(to) = self.rises_to[from] {
                for j in 0..n {
                    net[to * n + j] -= leaving[from * n + j];
                }
            }
        }

        let (mut liquid, mut vapor) = (vec![vec![0.0; kinds]; n], vec![vec![0.0; kinds]; n]);
        let (mut sum_liquid, mut sum_made) = (vec![0.0; n], vec![0.0; n]);
        // J/h in the liquid and vapor that leave each stage, and their slopes with its temperature.
        let (mut liquid_j, mut vapor_j) = (vec![[0.0; 2]; n], vec![[0.0; 2]; n]);
        let side_foot = |i: usize| self.foot[i].unwrap_or(tower.sides[i].tray);
        let (mut distillate, mut products) = (0.0, vec![0.0; tower.sides.len()]);
        let mut cooled = vec![[0.0; 2]; tower.pumparounds.len()];
        let mut jacobian = if slopes {
            vec![0.0; unknowns * unknowns]
        } else {
            Vec::new()
        };
        // Slopes of the sums above with each unknown, stage by stage.
        let blank = || {
            if slopes {
                vec![0.0; n * unknowns]
            } else {
                Vec::new()
            }
        };
        let [mut by_liquid, mut by_made, mut by_liquid_j, mut by_vapor_j] =
            [blank(), blank(), blank(), blank()];
        let mut by_product = vec![0.0; (1 + tower.sides.len()) * unknowns];
        let mut by_cooled = vec![0.0; tower.pumparounds.len() * unknowns];

        let width = if slopes { 2 * n + 1 } else { 1 };
        for c in 0..kinds {
            let (boiling, kg) = (cuts.boiling_k[c], cuts.kg_kmol[c]);
            // Made vapor over liquid on each stage, and its slope with temperature.
            let over: Vec<[f64; 2]> = (0..n)
                .map(|i| {
                    let (p, slope) = vapor_pressure(state.kelvin[i], boiling);
                    let per = det::exp(state.ratio[i]) / self.pascal[i];
                    [p * per, slope * per]
                })
                .collect();
            let mut matrix = vec![0.0; n * n];
            for i in 0..n {
                for j in 0..n {
                    matrix[i * n + j] = net[i * n + j] * over[j][0] - down[i * n + j];
                }
                matrix[i * n + i] += 1.0;
            }
            // Right-hand sides: the feed, then for the slopes the net vapor and one mole into each stage.
            let mut right = vec![0.0; n * width];
            right[tower.feed_tray * width] = self.fed_kmol[c];
            if slopes {
                for i in 0..n {
                    right[i * width + 1..i * width + 1 + n].copy_from_slice(&net[i * n..][..n]);
                    right[i * width + 1 + n + i] = 1.0;
                }
            }
            if !solve(&mut matrix, &mut right, n, width) {
                return Err(CrudeError::NoConvergence {
                    residual: f64::INFINITY,
                });
            }
            let l: Vec<f64> = (0..n).map(|i| right[i * width]).collect();
            let made: Vec<f64> = (0..n).map(|i| over[i][0] * l[i]).collect();
            let rising = |made: &[f64]| -> Vec<f64> {
                (0..n)
                    .map(|i| (i..n).map(|j| leaving[i * n + j] * made[j]).sum())
                    .collect()
            };
            let v = rising(&made);
            let heats: Vec<Heat> = state
                .kelvin
                .iter()
                .map(|&k| heat(k, cuts.gravity[c]))
                .collect();
            let cold: Vec<Heat> = tower
                .pumparounds
                .iter()
                .map(|p| heat(state.kelvin[p.tray] - p.cooling_k, cuts.gravity[c]))
                .collect();
            for i in 0..n {
                (liquid[i][c], vapor[i][c]) = (l[i] * kg, v[i] * kg);
                sum_liquid[i] += l[i];
                sum_made[i] += made[i];
                liquid_j[i][0] += l[i] * kg * heats[i].liquid;
                liquid_j[i][1] += l[i] * kg * heats[i].liquid_slope;
                vapor_j[i][0] += v[i] * kg * heats[i].vapor;
                vapor_j[i][1] += v[i] * kg * heats[i].vapor_slope;
            }
            distillate += l[0] * kg;
            for (i, product) in products.iter_mut().enumerate() {
                *product += l[side_foot(i)] * kg;
            }
            for ((sum, p), cold) in cooled.iter_mut().zip(&tower.pumparounds).zip(&cold) {
                let hot = &heats[p.tray];
                sum[0] += l[p.tray] * kg * (hot.liquid - cold.liquid);
                sum[1] += l[p.tray] * kg * (hot.liquid_slope - cold.liquid_slope);
            }
            if !slopes {
                continue;
            }
            for u in 0..unknowns {
                // How the liquid moves: one stage makes more or less vapor, or one split changes.
                let mut dl = vec![0.0; n];
                let mut own = None;
                if u < split_at {
                    let (stage, more) = if u < ratio_at {
                        (u + 1, over[u + 1][1] * l[u + 1])
                    } else {
                        (u - ratio_at, made[u - ratio_at])
                    };
                    own = Some((stage, more));
                    for (i, d) in dl.iter_mut().enumerate() {
                        *d = -right[i * width + 1 + stage] * more;
                    }
                } else {
                    let s = u - split_at;
                    let per = share[s] * (1.0 - share[s]);
                    for w in self.falls.iter().filter(|w| w.split == Some(s)) {
                        for (i, d) in dl.iter_mut().enumerate() {
                            *d += right[i * width + 1 + n + w.to] * w.sign * per * l[w.from];
                        }
                    }
                }
                let mut dmade: Vec<f64> = (0..n).map(|i| over[i][0] * dl[i]).collect();
                if let Some((stage, more)) = own {
                    dmade[stage] += more;
                }
                let dv = rising(&dmade);
                for i in 0..n {
                    let at = i * unknowns + u;
                    by_liquid[at] += dl[i];
                    by_made[at] += dmade[i];
                    by_liquid_j[at] += dl[i] * kg * heats[i].liquid;
                    by_vapor_j[at] += dv[i] * kg * heats[i].vapor;
                }
                by_product[u] += dl[0] * kg;
                for i in 0..tower.sides.len() {
                    by_product[(1 + i) * unknowns + u] += dl[side_foot(i)] * kg;
                }
                for (i, p) in tower.pumparounds.iter().enumerate() {
                    by_cooled[i * unknowns + u] +=
                        dl[p.tray] * kg * (heats[p.tray].liquid - cold[i].liquid);
                }
            }
        }
        for i in 0..n {
            let [steam, slope] = self.steam_heat(state.kelvin[i])?;
            vapor_j[i][0] += self.steam[i] * steam;
            vapor_j[i][1] += self.steam[i] * slope;
            if slopes && i > 0 {
                by_liquid_j[i * unknowns + i - 1] += liquid_j[i][1];
                by_vapor_j[i * unknowns + i - 1] += vapor_j[i][1];
            }
        }

        let mut left = Vec::with_capacity(unknowns);
        // Heat on every stage but the condenser, as a share of what the feed brings.
        for i in 1..n {
            let mut sum = self.steam_j[i] - liquid_j[i][0] - vapor_j[i][0];
            if i == tower.feed_tray {
                sum += self.fed_j;
            }
            let mut come = |from: usize, weight: f64, of: &[[f64; 2]], by: &[f64]| {
                sum += weight * of[from][0];
                if slopes {
                    for u in 0..unknowns {
                        jacobian[(i - 1) * unknowns + u] +=
                            weight * by[from * unknowns + u] / self.fed_j;
                    }
                }
            };
            for from in (0..n).filter(|&k| down[i * n + k] != 0.0) {
                come(from, down[i * n + from], &liquid_j, &by_liquid_j);
            }
            for from in (0..n).filter(|&k| self.rises_to[k] == Some(i)) {
                come(from, 1.0, &vapor_j, &by_vapor_j);
            }
            for p in tower.pumparounds.iter().filter(|p| p.back_to == i) {
                sum -= p.heat_j_h;
            }
            left.push(sum / self.fed_j);
            if slopes {
                for u in 0..unknowns {
                    jacobian[(i - 1) * unknowns + u] -=
                        (by_liquid_j[i * unknowns + u] + by_vapor_j[i * unknowns + u]) / self.fed_j;
                }
                for w in self.falls.iter().filter(|w| w.to == i) {
                    if let Some(s) = w.split {
                        let per = w.sign * share[s] * (1.0 - share[s]);
                        jacobian[(i - 1) * unknowns + split_at + s] +=
                            per * liquid_j[w.from][0] / self.fed_j;
                    }
                }
            }
        }
        // The vapor that a stage makes, with its steam, over its liquid is the ratio.
        for i in 0..n {
            let (all, per) = self.with_steam(i, sum_made[i])?;
            left.push(det::ln(all / sum_liquid[i]) - state.ratio[i]);
            if slopes {
                let row = (n - 1 + i) * unknowns;
                for u in 0..unknowns {
                    jacobian[row + u] = per * by_made[i * unknowns + u] / all
                        - by_liquid[i * unknowns + u] / sum_liquid[i];
                }
                jacobian[row + ratio_at + i] -= 1.0;
            }
        }
        // The products' flows and the pumparounds' heat.
        if tower.distillate_kg_h == 0.0 {
            if slopes {
                jacobian[left.len() * unknowns + split_at] = 1.0;
            }
            left.push(state.splits[0] - ALL);
        }
        let mut specify = |sum: f64, wanted: f64, by: &[f64], split: Option<(usize, f64)>| {
            let row = left.len() * unknowns;
            let part = split.map_or(
                1.0,
                |(s, sign)| {
                    if sign > 0.0 { share[s] } else { 1.0 - share[s] }
                },
            );
            left.push(det::ln(part * sum / wanted));
            if slopes {
                for u in 0..unknowns {
                    jacobian[row + u] = by[u] / sum;
                }
                if let Some((s, sign)) = split {
                    jacobian[row + split_at + s] +=
                        sign * if sign > 0.0 { 1.0 - share[s] } else { share[s] };
                }
            }
        };
        if tower.distillate_kg_h > 0.0 {
            specify(
                distillate,
                tower.distillate_kg_h,
                &by_product[..unknowns],
                Some((0, -1.0)),
            );
        }
        for (i, side) in tower.sides.iter().enumerate() {
            let split = self.foot[i].is_none().then_some((1 + i, 1.0));
            let by = &by_product[(1 + i) * unknowns..][..unknowns];
            specify(products[i], side.product_kg_h, by, split);
        }
        for (i, pump) in tower.pumparounds.iter().enumerate() {
            let by = &mut by_cooled[i * unknowns..][..unknowns];
            by[pump.tray - 1] += cooled[i][1];
            let split = Some((1 + tower.sides.len() + i, 1.0));
            specify(cooled[i][0], pump.heat_j_h, by, split);
        }
        Ok((
            Flows {
                liquid,
                vapor,
                left,
            },
            jacobian,
        ))
    }

    /// kmol/h of vapor made on a stage with its steam, and the slope of that with the first.
    fn with_steam(&self, stage: usize, made: f64) -> Result<(f64, f64), CrudeError> {
        if stage > 0 {
            return Ok((made + self.tower.efficiency * self.steam[stage], 1.0));
        }
        // In the condenser as much steam stays with the gas as saturates it, if there is that much.
        let wet = Saturation::at_temperature(self.tower.condenser_k)?.pressure_pa / self.pascal[0];
        let all = made / (1.0 - wet);
        if wet < 1.0 && all - made < self.steam[0] {
            Ok((all, 1.0 / (1.0 - wet)))
        } else {
            Ok((made + self.steam[0], 1.0))
        }
    }

    /// Refuses a tower with a tray on which its steam would turn to water, and says how near the nearest came to it.
    fn stays_dry(&self, state: &State, flows: &Flows) -> Result<Option<LimitUse>, CrudeError> {
        let mut nearest: Option<LimitUse> = None;
        for i in 1..self.count {
            let oil: f64 = flows.vapor[i]
                .iter()
                .zip(&self.cuts.kg_kmol)
                .map(|(m, w)| m / w)
                .sum();
            let steam_pa = self.pascal[i] * self.steam[i] / (self.steam[i] + oil);
            // Steam of 100 bar still boils at 600 K, and no crude tower comes near that.
            // numbers: solver
            if state.kelvin[i] < 600.0 {
                let most = Saturation::at_temperature(state.kelvin[i])?.pressure_pa;
                let (variable, supported) = ("steam's pressure on a tray", [0.0, most]);
                super::within(variable, steam_pa, supported)?;
                let here = LimitUse::new(
                    Origin::Physical,
                    "steam-on-a-tray",
                    variable,
                    steam_pa,
                    supported,
                );
                if nearest.as_ref().is_none_or(|one| here.room() < one.room()) {
                    nearest = Some(here);
                }
            }
        }
        Ok(nearest)
    }

    fn accept(&self, state: &State, flows: Flows) -> Result<Fractionated, CrudeError> {
        let wettest = self.stays_dry(state, &flows)?;
        let trays = LimitUse::nearest(
            Origin::ModelAssumption,
            "tray-temperature",
            "oil on a tray (K)",
            state.kelvin.iter().copied(),
            HEAT_RANGE_K,
        );
        let (tower, n) = (self.tower, self.count);
        let share = |s: usize| 1.0 / (1.0 + det::exp(-state.splits[s]));
        let part = |stage: usize, share: f64| Product {
            kelvin: state.kelvin[stage],
            cuts: flows.liquid[stage].iter().map(|m| share * m).collect(),
        };
        let kg = |of: &[f64]| of.iter().sum::<f64>();
        let sides = (0..tower.sides.len())
            .map(|i| match self.foot[i] {
                Some(foot) => part(foot, 1.0),
                None => part(tower.sides[i].tray, share(1 + i)),
            })
            .collect();
        let pumped_kg_h = tower
            .pumparounds
            .iter()
            .enumerate()
            .map(|(i, p)| share(1 + tower.sides.len() + i) * kg(&flows.liquid[p.tray]))
            .collect();
        // What the vapor from the top tray holds and the condenser's two streams do not.
        let gas_kmol: f64 = flows.vapor[0]
            .iter()
            .zip(&self.cuts.kg_kmol)
            .map(|(m, w)| m / w)
            .sum();
        let wet_gas = self.with_steam(0, gas_kmol)?.0 - gas_kmol;
        let at = |stage: usize, vapor: bool| -> f64 {
            let of = if vapor {
                &flows.vapor[stage]
            } else {
                &flows.liquid[stage]
            };
            of.iter()
                .zip(&self.cuts.gravity)
                .map(|(m, &g)| {
                    let h = heat(state.kelvin[stage], g);
                    m * if vapor { h.vapor } else { h.liquid }
                })
                .sum()
        };
        let cooled = self.steam_heat(state.kelvin[1])?[0] - self.steam_heat(state.kelvin[0])?[0];
        let latent = Saturation::at_temperature(tower.condenser_k)?.latent_j_kg() * WATER_KG_KMOL;
        let condenser_j_h = at(1, true) - at(0, true) - at(0, false)
            + self.steam[1] * cooled
            + (self.steam[1] - wet_gas) * latent;
        let steam = |i: usize| if i == 0 { wet_gas } else { self.steam[i] };
        Ok(Fractionated {
            distillate: part(0, 1.0 - share(0)),
            sides,
            residue: part(tower.trays, 1.0),
            gas: flows.vapor[0].clone(),
            reflux_kg_h: share(0) * kg(&flows.liquid[0]),
            pumped_kg_h,
            flashed_kg_h: self.flashed_kg_h,
            feed_j_h: self.fed_j,
            condenser_j_h,
            limits: wettest.into_iter().chain(trays).collect(),
            stages: (0..n)
                .map(|i| Stage {
                    kelvin: state.kelvin[i],
                    pascal: self.pascal[i],
                    liquid: flows.liquid[i].clone(),
                    vapor: flows.vapor[i].clone(),
                    steam_kg_h: steam(i) * WATER_KG_KMOL,
                })
                .collect(),
        })
    }
}
