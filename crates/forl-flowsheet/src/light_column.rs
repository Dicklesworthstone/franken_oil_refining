//! A column that parts light hydrocarbons, tray by tray (RC-33.42).
//!
//! Every tray closes the balance of each substance and the balance of heat. The vapor that leaves a tray has come part of the way towards equilibrium with
//! the tray's liquid (Murphree's efficiency), and that part is the same on every tray: O'Connell's number for this feed, or a number that the caller gives. The
//! overhead condenses completely, and the reboiler acts as one stage in equilibrium. Equilibrium, heats and the phases of the feed come from FrankenSim's
//! equation of state through [`forl_unitops::network::hydrocarbons`]. Nothing is fitted.
//!
//! **The feed's pressure must be the one where its temperature was measured.** Mostly that is before a valve. The same temperature taken on the tray gives
//! the feed far more heat, and the column then parts its products much worse: that is why the forecast for the dehexanizer of Porvoo failed.
//!
//! `tests/light_column.rs` and `tests/light_column_second.rs` hold the column against two columns that were measured.
//!
//! Side draws, a second feed, trays that flood or weep, vapor that takes liquid along, and heat lost through the shell are not in here.

use forl_unitops::network::gas::GasError;
use forl_unitops::network::hydrocarbons::{
    Hydrocarbons, Phase, Side, Split, ratios, tray_efficiency,
};
use std::fmt;

/// How far a tray may get towards equilibrium. The lower limit is our choice. Above 1 the vapor would hold less than nothing of the heaviest substances.
/// numbers: invented
pub const PART: [f64; 2] = [0.1, 1.0];
/// The largest change of a temperature in K, of a share and of a flow's logarithm at which a column has settled.
/// numbers: solver
const SETTLED: f64 = 1e-11;
/// The same for the efficiency.
/// numbers: solver
const SETTLED_PART: f64 = 1e-12;
/// numbers: solver
const FIRST_PART: f64 = 0.7;
/// The share of a newly found vapor flow that is taken over.
/// numbers: solver
const TAKEN: f64 = 0.7;
/// How fast the sum of the vapor's shares rises at first guess, 1/K. It sets the pace, not the result.
/// numbers: solver
const RISE: f64 = 0.03;
/// numbers: solver
const LONGEST_STEP_K: f64 = 8.0;
/// numbers: solver
const TURNS: usize = 3_000;
/// numbers: solver
const ROUNDS: usize = 50;

/// The column itself. Trays count from the bottom, as drawings do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trays {
    pub count: usize,
    pub feed: usize,
    /// On the highest and on the lowest tray. Between them the pressure rises evenly.
    pub top_pa: f64,
    pub bottom_pa: f64,
}

/// What goes in, and what is asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Load<'a> {
    pub feed_kg_s: f64,
    /// Moles, on any scale.
    pub feed_shares: &'a [f64],
    pub feed_k: f64,
    /// The pressure where that temperature was measured. `None` means on the feed's tray.
    pub feed_pa: Option<f64>,
    pub distillate_kg_s: f64,
    pub reflux_kg_s: f64,
    /// Of the reflux and of the distillate.
    pub reflux_k: f64,
}

/// How far the vapor comes towards equilibrium on a tray.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Efficiency {
    /// O'Connell's number for the feed and the two substances between which the column parts it.
    OConnell,
    Given(f64),
}

/// The two neighbours in volatility between which a column parts its feed, by their places in the list of substances.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keys {
    pub light: usize,
    pub heavy: usize,
    pub volatility: f64,
    /// Of the feed as a liquid, Pa s, at the mean of overhead and bottoms.
    pub viscosity_pa_s: f64,
}

/// A column that has settled. Row 0 is the highest tray, and the last row is the reboiler.
#[derive(Clone, Debug, PartialEq)]
pub struct Settled {
    pub part: f64,
    pub keys: Keys,
    /// The feed on its tray.
    pub feed: Split,
    pub kelvin: Vec<f64>,
    pub pascal: Vec<f64>,
    /// Vapor that leaves each stage and liquid that leaves it, mol/s.
    pub vapor_mol_s: Vec<f64>,
    pub liquid_mol_s: Vec<f64>,
    /// Shares of each substance on each stage.
    pub liquid: Vec<Vec<f64>>,
    pub vapor: Vec<Vec<f64>>,
    /// Each substance in the products, mol/s.
    pub distillate_mol_s: Vec<f64>,
    pub bottoms_mol_s: Vec<f64>,
    pub condenser_w: f64,
    pub reboiler_w: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ColumnError {
    /// A tray that does not exist, lists of different length, or a flow, share or pressure that is not positive.
    InvalidOperation,
    /// More distillate is asked for than comes in.
    NothingLeft,
    /// A stage without liquid or without vapor, or on which the equation of state knows one phase only.
    DryStage(usize),
    NotSettled,
    /// A temperature, pressure or efficiency outside its range, or no phase.
    Gas(GasError),
}

impl ColumnError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidOperation => Some(110),
            Self::NothingLeft | Self::DryStage(_) => Some(106),
            Self::NotSettled => Some(107),
            Self::Gas(error) => error.refusal_code(),
        }
    }
}

impl fmt::Display for ColumnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ColumnError {}

impl From<GasError> for ColumnError {
    fn from(error: GasError) -> Self {
        Self::Gas(error)
    }
}

/// What one turn of the solver knows of every stage.
struct State {
    kelvin: Vec<f64>,
    liquid: Vec<Vec<f64>>,
    vapor: Vec<Vec<f64>>,
    phases: Vec<[Phase; 2]>,
    vapor_mol_s: Vec<f64>,
    liquid_mol_s: Vec<f64>,
    distillate: f64,
    condenser_w: f64,
    reboiler_w: f64,
}

struct Solver<'a> {
    oils: &'a Hydrocarbons,
    load: &'a Load<'a>,
    pascal: Vec<f64>,
    /// The feed's row, its flow in mol/s, each substance's share, and its state on the tray.
    row: usize,
    feed: f64,
    shares: Vec<f64>,
    split: Split,
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// Shares that add up to 1, and what they added up to before.
fn whole(shares: &mut [f64]) -> f64 {
    let all: f64 = shares.iter().sum();
    shares.iter_mut().for_each(|x| *x /= all);
    all
}

fn difference(a: &[f64], b: &[f64]) -> f64 {
    let each = a.iter().zip(b).map(|(a, b)| (a - b).abs());
    each.fold(0.0, f64::max)
}

/// Runs a column until nothing in it changes any more.
pub fn run(
    oils: &Hydrocarbons,
    trays: &Trays,
    load: &Load<'_>,
    efficiency: Efficiency,
) -> Result<Settled, ColumnError> {
    let solver = Solver::new(oils, trays, load)?;
    let mut part = match efficiency {
        Efficiency::Given(part) => part,
        Efficiency::OConnell => FIRST_PART,
    };
    let mut state = solver.guess()?;
    for _ in 0..ROUNDS {
        state = solver.settle(state, part)?;
        let keys = solver.keys(&state)?;
        let next = match efficiency {
            Efficiency::Given(part) => part,
            Efficiency::OConnell => tray_efficiency(keys.viscosity_pa_s, keys.volatility)?,
        };
        if (next - part).abs() < SETTLED_PART {
            return solver.finish(state, part, keys);
        }
        part = next;
    }
    Err(ColumnError::NotSettled)
}

impl<'a> Solver<'a> {
    fn new(oils: &'a Hydrocarbons, trays: &Trays, load: &'a Load<'a>) -> Result<Self, ColumnError> {
        let flows = [
            load.feed_kg_s,
            load.distillate_kg_s,
            load.reflux_kg_s,
            trays.top_pa,
        ];
        let sound = flows.iter().all(|flow| flow.is_finite() && *flow > 0.0)
            && load.feed_shares.len() == oils.kg_mol().len()
            && load.feed_shares.iter().all(|x| x.is_finite() && *x > 0.0)
            && trays.bottom_pa >= trays.top_pa
            && trays.count > 1
            && (1..=trays.count).contains(&trays.feed);
        if !sound {
            return Err(ColumnError::InvalidOperation);
        }
        if load.distillate_kg_s >= load.feed_kg_s {
            return Err(ColumnError::NothingLeft);
        }
        let last = trays.count - 1;
        let rise = (trays.bottom_pa - trays.top_pa) / last as f64;
        // The reboiler has the pressure of the lowest tray.
        let rows = (0..=trays.count).map(|j| trays.top_pa + rise * j.min(last) as f64);
        let pascal: Vec<f64> = rows.collect();
        let row = trays.count - trays.feed;
        let mut shares = load.feed_shares.to_vec();
        whole(&mut shares);
        let mut split = oils.split(load.feed_k, load.feed_pa.unwrap_or(pascal[row]), &shares)?;
        if load.feed_pa.is_some() {
            split = oils.through_valve(&split, &shares, pascal[row])?;
        }
        Ok(Self {
            feed: load.feed_kg_s / dot(&shares, oils.kg_mol()),
            oils,
            load,
            pascal,
            row,
            shares,
            split,
        })
    }

    fn phases(
        &self,
        kelvin: &[f64],
        liquid: &[Vec<f64>],
        vapor: &[Vec<f64>],
    ) -> Result<Vec<[Phase; 2]>, ColumnError> {
        let rows = kelvin
            .iter()
            .zip(&self.pascal)
            .zip(liquid.iter().zip(vapor));
        let each = rows.map(|((t, p), (x, y))| {
            Ok([
                self.oils.phase(*t, *p, x, Side::Liquid)?,
                self.oils.phase(*t, *p, y, Side::Vapor)?,
            ])
        });
        each.collect()
    }

    /// The lightest substances above, the rest below, an even rise of temperature, and the feed's shares everywhere.
    fn guess(&self) -> Result<State, ColumnError> {
        let (oils, kg_mol) = (self.oils, self.oils.kg_mol());
        let mut order: Vec<(f64, usize)> = oils.critical_k().zip(0..).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        // A trace of everything keeps each boiling point defined.
        let trace = self.feed * f64::EPSILON;
        let (mut above, mut below) = (vec![trace; kg_mol.len()], vec![trace; kg_mol.len()]);
        let mut room = self.load.distillate_kg_s;
        for (_, i) in order {
            let all = self.feed * self.shares[i];
            let goes = all.min(room / kg_mol[i]);
            room -= goes * kg_mol[i];
            above[i] += goes;
            below[i] += all - goes;
        }
        let stages = self.pascal.len();
        let top = oils.boils(self.pascal[0], &above)?.0;
        let bottom = oils.boils(self.pascal[stages - 1], &below)?.0;
        let step = (bottom - top) / (stages - 1) as f64;
        let kelvin: Vec<f64> = (0..stages).map(|j| top + step * j as f64).collect();
        let distillate: f64 = above.iter().sum();
        let up = distillate * (1.0 + self.load.reflux_kg_s / self.load.distillate_kg_s);
        let under = (up - self.split.vapor * self.feed).max(distillate);
        let rows = (0..stages).map(|j| if j <= self.row { up } else { under });
        let same = vec![self.shares.clone(); stages];
        Ok(State {
            phases: self.phases(&kelvin, &same, &same)?,
            kelvin,
            liquid: same.clone(),
            vapor: same,
            vapor_mol_s: rows.collect(),
            liquid_mol_s: vec![0.0; stages],
            distillate,
            condenser_w: 0.0,
            reboiler_w: 0.0,
        })
    }

    fn settle(&self, mut state: State, part: f64) -> Result<State, ColumnError> {
        if !(PART[0]..=PART[1]).contains(&part) {
            return Err(ColumnError::Gas(GasError::OutsideDomain {
                variable: "part_of_the_way_to_equilibrium",
                value: part,
                supported: PART,
            }));
        }
        for _ in 0..TURNS {
            let change = self.turn(&mut state, part)?;
            if change < SETTLED {
                return Ok(state);
            }
            if !change.is_finite() {
                break;
            }
        }
        Err(ColumnError::NotSettled)
    }

    /// One round through all balances. Returns the largest change that it made.
    fn turn(&self, state: &mut State, part: f64) -> Result<f64, ColumnError> {
        let (oils, last) = (self.oils, self.pascal.len() - 1);
        let ratio = self.load.reflux_kg_s / self.load.distillate_kg_s;
        for j in 0..=last {
            let under = state.vapor_mol_s.get(j + 1).unwrap_or(&0.0);
            let fed = if j >= self.row { self.feed } else { 0.0 };
            state.liquid_mol_s[j] = under + fed - state.distillate;
        }
        let (mut liquid, mut vapor) = self.substances(state, part, ratio * state.distillate);
        liquid.iter_mut().chain(&mut vapor).for_each(|shares| {
            whole(shares);
        });

        // A liquid boils where the shares of its vapor add up to 1.
        let boiling = self.phases(&state.kelvin, &liquid, &vapor)?;
        let kelvin: Vec<f64> = (0..=last)
            .map(|j| {
                let [below, above] = &boiling[j];
                let total = dot(&ratios(below, above), &liquid[j]);
                let step = (1.0 - total) / total / RISE;
                state.kelvin[j] + step.clamp(-LONGEST_STEP_K, LONGEST_STEP_K)
            })
            .collect();
        let phases = self.phases(&kelvin, &liquid, &vapor)?;

        // Heat: what passes between the top and each stage.
        let distillate = self.load.distillate_kg_s / dot(&vapor[0], oils.kg_mol());
        let reflux = ratio * distillate;
        let cold = oils.phase(self.load.reflux_k, self.pascal[0], &vapor[0], Side::Liquid)?;
        let up = distillate + reflux;
        let fed_w = self.feed * self.split.j_mol;
        let mut flows = vec![up];
        for j in 0..last {
            let falls = phases[j][0].j_mol;
            let fed = if j >= self.row {
                fed_w - self.feed * falls
            } else {
                0.0
            };
            let over = up * (phases[0][1].j_mol - falls) - reflux * (cold.j_mol - falls) - fed;
            flows.push(over / (phases[j + 1][1].j_mol - falls));
        }
        let relative = flows.iter().zip(&state.vapor_mol_s);
        let relative = relative.map(|(new, old)| (new / old - 1.0).abs());
        let mut change = relative.fold(difference(&kelvin, &state.kelvin), f64::max);
        for (new, old) in liquid.iter().zip(&state.liquid) {
            change = change.max(difference(new, old));
        }

        let old = state.vapor_mol_s.iter_mut().zip(flows);
        old.for_each(|(old, new)| *old += TAKEN * (new - *old));
        state.condenser_w = up * (phases[0][1].j_mol - cold.j_mol);
        let bottoms = self.feed - distillate;
        let leaves = distillate * cold.j_mol + bottoms * phases[last][0].j_mol;
        state.reboiler_w = state.condenser_w + leaves - fed_w;
        state.distillate = distillate;
        (state.kelvin, state.liquid, state.vapor, state.phases) = (kelvin, liquid, vapor, phases);
        Ok(change)
    }

    /// Each substance's balance over all stages, solved from the top down and back up. What rises from a tray is `part * k * x`, and the rest of it is what
    /// came to the tray from below.
    fn substances(&self, state: &State, part: f64, reflux: f64) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
        let last = self.pascal.len() - 1;
        let k: Vec<Vec<f64>> = state.phases.iter().map(|[x, y]| ratios(x, y)).collect();
        let mut liquid = state.liquid.clone();
        let mut vapor = state.vapor.clone();
        let fed_vapor = self.split.vapor * self.feed;
        let mut steps = vec![[0.0; 5]; last + 1];
        for i in 0..self.shares.len() {
            // On each stage x = p + q * (share in the vapor from below). The reflux is the condensed overhead.
            let (mut p, mut q, mut comes) = (0.0, 1.0, reflux);
            for (j, step) in steps.iter_mut().enumerate() {
                let under = state.vapor_mol_s.get(j + 1).copied().unwrap_or(0.0);
                // What part of the entering vapor comes from below, what the feed brings with it, and all the feed brings.
                let (from_below, mut with_feed, mut fed) = if j == self.row {
                    let all = under + fed_vapor;
                    (
                        under / all,
                        fed_vapor * self.split.vapor_shares[i] / all,
                        self.feed * self.shares[i],
                    )
                } else {
                    (1.0, 0.0, 0.0)
                };
                let part = if j == last { 1.0 } else { part };
                let (rises, passes) = (part * k[j][i], (1.0 - part) * from_below);
                with_feed *= 1.0 - part;
                let leaves = state.vapor_mol_s[j] - comes * q;
                fed += comes * p - leaves * with_feed;
                let below = state.liquid_mol_s[j] + leaves * rises;
                (p, q) = (fed / below, (under - leaves * passes) / below);
                *step = [p, q, rises, passes, with_feed];
                comes = state.liquid_mol_s[j];
            }
            let mut under = 0.0;
            for (j, [p, q, rises, passes, with_feed]) in steps.iter().enumerate().rev() {
                let x = p + q * under;
                under = rises * x + passes * under + with_feed;
                (liquid[j][i], vapor[j][i]) = (x, under);
            }
        }
        (liquid, vapor)
    }

    fn products(&self, state: &State) -> [Vec<f64>; 2] {
        let bottoms = self.feed - state.distillate;
        let last = state.liquid.len() - 1;
        [
            (state.distillate, &state.vapor[0]),
            (bottoms, &state.liquid[last]),
        ]
        .map(|(flow, shares)| shares.iter().map(|x| flow * x).collect())
    }

    /// The substance that boils hardest of all that go mostly overhead, and the one that boils easiest of the rest.
    fn keys(&self, state: &State) -> Result<Keys, ColumnError> {
        let last = self.pascal.len() - 1;
        let kelvin = f64::midpoint(state.kelvin[0], state.kelvin[last]);
        let pascal = f64::midpoint(self.pascal[0], self.pascal[last]);
        let k = self
            .oils
            .ratios(kelvin, pascal, &self.shares, &self.shares)?;
        let [overhead, _] = self.products(state);
        let goes_up = |i: &usize| overhead[*i] > 0.5 * self.feed * self.shares[*i];
        let all = 0..k.len();
        let light = all
            .clone()
            .filter(goes_up)
            .min_by(|a, b| k[*a].total_cmp(&k[*b]));
        let heavy = all
            .filter(|i| !goes_up(i))
            .max_by(|a, b| k[*a].total_cmp(&k[*b]));
        let (Some(light), Some(heavy)) = (light, heavy) else {
            return Err(ColumnError::NothingLeft);
        };
        Ok(Keys {
            light,
            heavy,
            volatility: k[light] / k[heavy],
            viscosity_pa_s: self.oils.viscosity(kelvin, &self.shares)?,
        })
    }

    fn finish(&self, state: State, part: f64, keys: Keys) -> Result<Settled, ColumnError> {
        let flows = state.vapor_mol_s.iter().zip(&state.liquid_mol_s);
        for (stage, ((vapor, liquid), [below, above])) in flows.zip(&state.phases).enumerate() {
            let two = above.compressibility > 2.0 * below.compressibility;
            if !(*vapor > 0.0 && *liquid > 0.0 && two) {
                return Err(ColumnError::DryStage(stage));
            }
        }
        let [distillate_mol_s, bottoms_mol_s] = self.products(&state);
        Ok(Settled {
            part,
            keys,
            feed: self.split.clone(),
            kelvin: state.kelvin,
            pascal: self.pascal.clone(),
            vapor_mol_s: state.vapor_mol_s,
            liquid_mol_s: state.liquid_mol_s,
            liquid: state.liquid,
            vapor: state.vapor,
            distillate_mol_s,
            bottoms_mol_s,
            condenser_w: state.condenser_w,
            reboiler_w: state.reboiler_w,
        })
    }
}
