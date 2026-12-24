//! A column that parts light hydrocarbons, tray by tray (RC-33.42).
//!
//! Every tray closes the balance of each substance and the balance of heat. The vapor that leaves a tray has come part of the way towards equilibrium with
//! the tray's liquid (Murphree's efficiency), and that part is the same on every tray: O'Connell's number for this feed, or a number that the caller gives. The
//! reboiler acts as one stage in equilibrium, and so does a condenser that leaves some of the overhead as vapor (RC-33.44). Equilibrium, heats and the phases
//! of the feed come from FrankenSim's equation of state through [`forl_unitops::network::hydrocarbons`]. Nothing is fitted.
//!
//! **The feed's pressure must be the one where its temperature was measured.** Mostly that is before a valve. The same temperature taken on the tray gives
//! the feed far more heat, and the column then parts its products much worse: that is why the forecast for the dehexanizer of Porvoo failed.
//!
//! `tests/light_column.rs`, `tests/light_column_second.rs` and `tests/light_column_reformer.rs` hold it against columns that were measured.
//!
//! Side draws, a second feed, trays that flood or weep, vapor that takes liquid along, and heat lost through the shell are not in here.

pub mod kernel;
mod mixing;

use forl_unitops::network::gas::GasError;
use forl_unitops::network::hydrocarbons::{
    Hydrocarbons, Phase, Side, Split, ratios, tray_efficiency,
};
use mixing::Mixing;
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
/// The most that a vapor flow may fall and rise in one turn, as parts of itself, and the least liquid that a stage keeps on the way, as a part of the
/// distillate. A column that ends at one of these limits does not settle.
/// numbers: solver
const FLOW_STEP: [f64; 2] = [0.3, 0.5];
/// numbers: solver
const LEAST_LIQUID: f64 = 0.1;
/// numbers: solver
const TURNS: usize = 3_000;
/// Rounds are mixed from this change on, and no longer after one that is so many times the smallest.
/// numbers: solver
const MIXED_FROM: f64 = 2.0;
/// numbers: solver
const ASTRAY: f64 = 30.0;
/// How closely a column settles while its efficiency still changes, as a part of that change.
/// numbers: solver
const LOOSELY: f64 = 1e-3;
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
    /// `None` means as on the highest tray.
    pub condenser_pa: Option<f64>,
}

impl Trays {
    fn sound(&self) -> bool {
        self.top_pa > 0.0
            && self.bottom_pa >= self.top_pa
            && self.count > 1
            && (1..=self.count).contains(&self.feed)
    }

    /// From the highest tray to the reboiler, which has the pressure of the lowest.
    fn pascal(&self) -> Vec<f64> {
        let last = self.count - 1;
        let rise = (self.bottom_pa - self.top_pa) / last as f64;
        let rows = (0..=self.count).map(|j| self.top_pa + rise * j.min(last) as f64);
        rows.collect()
    }

    /// The feed's place in that order.
    fn row(&self) -> usize {
        self.count - self.feed
    }
}

/// How cold the condenser is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Condenser {
    /// Everything condenses, and reflux and distillate leave it at this temperature, K.
    At(f64),
    /// As cold as it must be to leave this much vapor, kg/s. With none, everything condenses and the liquid just boils.
    Leaves(f64),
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
    /// Vapor and liquid together.
    pub distillate_kg_s: f64,
    pub reflux_kg_s: f64,
    pub condenser: Condenser,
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
}

/// A column that has settled. Row 0 is the highest tray, and the last row is the reboiler.
#[derive(Clone, Debug, PartialEq)]
pub struct Settled {
    pub part: f64,
    pub keys: Keys,
    /// The feed on its tray.
    pub feed: Split,
    /// The overhead behind the condenser. Its vapor leaves, and its liquid gives the reflux and the rest of the distillate.
    pub overhead: Split,
    pub reflux_mol_s: f64,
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
    /// More distillate is asked for than comes in, or a condenser of this temperature leaves vapor.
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
    /// The overhead behind the condenser.
    overhead: Split,
    condenser_w: f64,
    reboiler_w: f64,
}

struct Solver<'a> {
    oils: &'a Hydrocarbons,
    load: &'a Load<'a>,
    pascal: Vec<f64>,
    condenser_pa: f64,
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

/// The way to the temperature at which the shares of a vapor add up to 1.
fn step_k(total: f64) -> f64 {
    let step = (1.0 - total) / total / RISE;
    step.clamp(-LONGEST_STEP_K, LONGEST_STEP_K)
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
    solver.run(solver.guess()?, efficiency, FIRST_PART)
}

/// The same from where the same column settled with another load. It ends at the same place, only sooner.
pub fn run_from(
    near: &Settled,
    oils: &Hydrocarbons,
    trays: &Trays,
    load: &Load<'_>,
    efficiency: Efficiency,
) -> Result<Settled, ColumnError> {
    let solver = Solver::new(oils, trays, load)?;
    let same = near.kelvin.len() == solver.pascal.len();
    if !(same && near.liquid[0].len() == solver.shares.len()) {
        return Err(ColumnError::InvalidOperation);
    }
    let state = State {
        phases: solver.phases(&near.kelvin, &near.liquid, &near.vapor)?,
        kelvin: near.kelvin.clone(),
        liquid: near.liquid.clone(),
        vapor: near.vapor.clone(),
        vapor_mol_s: near.vapor_mol_s.clone(),
        liquid_mol_s: near.liquid_mol_s.clone(),
        distillate: near.distillate_mol_s.iter().sum(),
        overhead: near.overhead.clone(),
        condenser_w: near.condenser_w,
        reboiler_w: near.reboiler_w,
    };
    solver.run(state, efficiency, near.part)
}

impl<'a> Solver<'a> {
    fn new(oils: &'a Hydrocarbons, trays: &Trays, load: &'a Load<'a>) -> Result<Self, ColumnError> {
        let flows = [load.feed_kg_s, load.distillate_kg_s, load.reflux_kg_s];
        let vapor = match load.condenser {
            Condenser::At(_) => 0.0,
            Condenser::Leaves(vapor) => vapor,
        };
        let sound = flows.iter().all(|flow| flow.is_finite() && *flow > 0.0)
            && (0.0..=load.distillate_kg_s).contains(&vapor)
            && load.feed_shares.len() == oils.kg_mol().len()
            && load.feed_shares.iter().all(|x| x.is_finite() && *x > 0.0)
            && trays.sound();
        if !sound {
            return Err(ColumnError::InvalidOperation);
        }
        if load.distillate_kg_s >= load.feed_kg_s {
            return Err(ColumnError::NothingLeft);
        }
        let (pascal, row) = (trays.pascal(), trays.row());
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
            condenser_pa: trays.condenser_pa.unwrap_or(trays.top_pa),
            pascal,
            row,
            shares,
            split,
        })
    }

    fn run(
        &self,
        mut state: State,
        efficiency: Efficiency,
        first: f64,
    ) -> Result<Settled, ColumnError> {
        let mut part = match efficiency {
            Efficiency::Given(part) => part,
            Efficiency::OConnell => first,
        };
        let mut within = match efficiency {
            Efficiency::Given(_) => SETTLED,
            Efficiency::OConnell => LOOSELY,
        };
        for _ in 0..ROUNDS {
            state = self.settle(state, part, within)?;
            let keys = self.keys(&state)?;
            let next = match efficiency {
                Efficiency::Given(part) => part,
                Efficiency::OConnell => tray_efficiency(self.viscosity(&state)?, keys.volatility)?,
            };
            let change = (next - part).abs();
            if change < SETTLED_PART && within <= SETTLED {
                return self.finish(state, part, keys);
            }
            within = (LOOSELY * change).clamp(SETTLED, within);
            part = next;
        }
        Err(ColumnError::NotSettled)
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
        // A liquid that holds hydrogen may boil at no temperature, but every vapor condenses somewhere.
        let top = oils.condenses(self.pascal[0], &above)?.0;
        let bottom = oils.boils(self.pascal[stages - 1], &below)?.0;
        let step = (bottom - top) / (stages - 1) as f64;
        let kelvin: Vec<f64> = (0..stages).map(|j| top + step * j as f64).collect();
        // The reflux rises with the distillate and comes back.
        let distillate = whole(&mut above);
        let overhead = self.condense(self.load.distillate_kg_s, &above, None)?;
        let reflux = self.reflux(&overhead);
        let falls = overhead.liquid_shares.iter().map(|x| reflux * x);
        let both = above.iter_mut().zip(falls);
        both.for_each(|(share, falls)| *share = distillate * *share + falls);
        let up = whole(&mut above);
        let overhead = Split {
            vapor: overhead.vapor * distillate / up,
            ..overhead
        };
        let under = (up - self.split.vapor * self.feed).max(distillate);
        let rows = (0..stages).map(|j| if j <= self.row { up } else { under });
        let same = vec![self.shares.clone(); stages];
        let phases = self.phases(&kelvin, &same, &same)?;
        let mut vapor = same.clone();
        vapor[0] = above;
        Ok(State {
            phases,
            overhead,
            kelvin,
            liquid: same,
            vapor,
            vapor_mol_s: rows.collect(),
            liquid_mol_s: vec![0.0; stages],
            distillate,
            condenser_w: 0.0,
            reboiler_w: 0.0,
        })
    }

    /// What rises into the condenser, kg/s.
    fn up_kg_s(&self) -> f64 {
        self.load.distillate_kg_s + self.load.reflux_kg_s
    }

    fn reflux(&self, overhead: &Split) -> f64 {
        self.load.reflux_kg_s / dot(&overhead.liquid_shares, self.oils.kg_mol())
    }

    /// What the condenser makes of an overhead of this weight, kg/s. A search for its temperature begins at `near`.
    fn condense(
        &self,
        kg_s: f64,
        shares: &[f64],
        near: Option<&Split>,
    ) -> Result<Split, ColumnError> {
        let (oils, pascal) = (self.oils, self.condenser_pa);
        match self.load.condenser {
            Condenser::Leaves(vapor) => Ok(oils.holding(vapor / kg_s, pascal, shares, near)?),
            Condenser::At(kelvin) => Ok(Split {
                kelvin,
                vapor: 0.0,
                liquid_shares: shares.to_vec(),
                vapor_shares: shares.to_vec(),
                j_mol: oils.phase(kelvin, pascal, shares, Side::Liquid)?.j_mol,
            }),
        }
    }

    fn settle(&self, mut state: State, part: f64, within: f64) -> Result<State, ColumnError> {
        if !(PART[0]..=PART[1]).contains(&part) {
            return Err(ColumnError::Gas(GasError::OutsideDomain {
                variable: "part_of_the_way_to_equilibrium",
                value: part,
                supported: PART,
            }));
        }
        let (mut mixing, mut least) = (Mixing::default(), MIXED_FROM);
        for _ in 0..TURNS {
            let from = self.numbers(&state);
            let change = self.turn(&mut state, part)?;
            if change < within {
                return Ok(state);
            }
            if !change.is_finite() {
                break;
            }
            if change < MIXED_FROM && change < ASTRAY * least {
                least = least.min(change);
                let to = mixing.next(&from, self.numbers(&state));
                if !self.start_from(&mut state, &to) {
                    mixing.forget();
                }
            } else {
                mixing.forget();
                least = MIXED_FROM;
            }
        }
        Err(ColumnError::NotSettled)
    }

    /// All that the next turn takes from the last one, in numbers of like weight.
    fn numbers(&self, state: &State) -> Vec<f64> {
        let shares = state.liquid.iter().chain(&state.vapor);
        let shares = shares.chain([&state.overhead.liquid_shares]).flatten();
        let warm = state.kelvin.iter().chain([&state.overhead.kelvin]);
        let flows = state.vapor_mol_s.iter().chain([&state.distillate]);
        let all = shares.copied().chain(warm.map(|t| RISE * t));
        all.chain(flows.map(|v| v / self.feed)).collect()
    }

    /// Puts such numbers in their places, where they are possible. False if no phase exists there; then nothing changes.
    fn start_from(&self, state: &mut State, numbers: &[f64]) -> bool {
        let (many, stages) = (self.shares.len(), self.pascal.len());
        let (shares, rest) = numbers.split_at(many * (2 * stages + 1));
        let (warm, flows) = rest.split_at(stages + 1);
        let mut rows = shares.chunks_exact(many);
        let mut mixed = |old: &[f64]| -> Vec<f64> {
            let new = rows.next().unwrap_or(old);
            let kept = new.iter().zip(old);
            let mut row: Vec<f64> = kept.map(|(n, o)| if *n > 0.0 { *n } else { *o }).collect();
            whole(&mut row);
            row
        };
        let liquid: Vec<_> = state.liquid.iter().map(|x| mixed(x)).collect();
        let vapor: Vec<_> = state.vapor.iter().map(|y| mixed(y)).collect();
        let overhead = mixed(&state.overhead.liquid_shares);
        let near = |new: f64, old: f64| new.clamp(old - LONGEST_STEP_K, old + LONGEST_STEP_K);
        let kelvin = warm.iter().zip(&state.kelvin);
        let kelvin: Vec<f64> = kelvin.map(|(t, old)| near(t / RISE, *old)).collect();
        let Ok(phases) = self.phases(&kelvin, &liquid, &vapor) else {
            return false;
        };
        let bounded =
            |new: f64, old: f64| new.clamp((1.0 - FLOW_STEP[0]) * old, (1.0 + FLOW_STEP[1]) * old);
        for (old, new) in state.vapor_mol_s.iter_mut().zip(flows) {
            *old = bounded(new * self.feed, *old);
        }
        state.distillate = bounded(flows[stages] * self.feed, state.distillate);
        state.overhead.liquid_shares = overhead;
        state.overhead.kelvin = near(warm[stages] / RISE, state.overhead.kelvin);
        (state.kelvin, state.liquid, state.vapor, state.phases) = (kelvin, liquid, vapor, phases);
        true
    }

    /// One round through all balances. Returns the largest change that it made.
    fn turn(&self, state: &mut State, part: f64) -> Result<f64, ColumnError> {
        let (oils, last) = (self.oils, self.pascal.len() - 1);
        for j in 0..=last {
            let under = state.vapor_mol_s.get(j + 1).unwrap_or(&0.0);
            let fed = if j >= self.row { self.feed } else { 0.0 };
            state.liquid_mol_s[j] = under + fed - state.distillate;
        }
        let (mut liquid, mut vapor) = self.substances(state, part);
        liquid.iter_mut().chain(&mut vapor).for_each(|shares| {
            whole(shares);
        });

        // A liquid boils where the shares of its vapor add up to 1.
        let boiling = self.phases(&state.kelvin, &liquid, &vapor)?;
        let kelvin: Vec<f64> = (0..=last)
            .map(|j| {
                let [below, above] = &boiling[j];
                let total = dot(&ratios(below, above), &liquid[j]);
                state.kelvin[j] + step_k(total)
            })
            .collect();
        let phases = self.phases(&kelvin, &liquid, &vapor)?;

        // Heat: what passes between the top and each stage.
        let overhead = self.condense(self.up_kg_s(), &vapor[0], Some(&state.overhead))?;
        let cold = oils.phase(
            overhead.kelvin,
            self.condenser_pa,
            &overhead.liquid_shares,
            Side::Liquid,
        )?;
        let up = self.up_kg_s() / dot(&vapor[0], oils.kg_mol());
        let reflux = self.reflux(&overhead);
        let distillate = up - reflux;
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
        let before = &state.overhead;
        change = change
            .max(difference(&overhead.liquid_shares, &before.liquid_shares))
            .max((overhead.kelvin - before.kelvin).abs())
            .max((overhead.vapor - before.vapor).abs());

        for (j, (old, new)) in state.vapor_mol_s.iter_mut().zip(flows).enumerate() {
            let step = TAKEN * (new - *old);
            let fed = if j > self.row { self.feed } else { 0.0 };
            let least = distillate * (1.0 + LEAST_LIQUID) - fed;
            *old += step.clamp(-FLOW_STEP[0] * *old, FLOW_STEP[1] * *old);
            *old = old.max(least).max(LEAST_LIQUID * distillate);
        }
        state.condenser_w = up * (phases[0][1].j_mol - overhead.j_mol);
        let bottoms = self.feed - distillate;
        let leaves = up * overhead.j_mol - reflux * cold.j_mol + bottoms * phases[last][0].j_mol;
        state.reboiler_w = state.condenser_w + leaves - fed_w;
        state.distillate = distillate;
        state.overhead = overhead;
        (state.kelvin, state.liquid, state.vapor, state.phases) = (kelvin, liquid, vapor, phases);
        Ok(change)
    }

    /// Each substance's balance over all stages, solved from the top down and back up. What rises from a tray is `part * k * x`, and the rest of it is what
    /// came to the tray from below.
    fn substances(&self, state: &State, part: f64) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
        let last = self.pascal.len() - 1;
        // In proportion to the vapor that rises in this turn, so that no substance is asked for more than there is.
        let up = self.up_kg_s() / dot(&state.vapor[0], self.oils.kg_mol());
        let reflux = self.reflux(&state.overhead) * state.vapor_mol_s[0] / up;
        let k: Vec<Vec<f64>> = state.phases.iter().map(|[x, y]| ratios(x, y)).collect();
        let mut liquid = state.liquid.clone();
        let mut vapor = state.vapor.clone();
        let fed_vapor = self.split.vapor * self.feed;
        let mut steps = vec![[0.0; 5]; last + 1];
        for i in 0..self.shares.len() {
            // On each stage x = p + q * (share in the vapor from below). The reflux is what the condenser makes liquid of the overhead.
            let wet = state.overhead.liquid_shares[i] / state.vapor[0][i];
            let (mut p, mut q, mut comes) = (0.0, wet, reflux);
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
        let reflux = self.reflux(&state.overhead);
        let rises = state.vapor[0]
            .iter()
            .map(|y| (state.distillate + reflux) * y);
        let falls = state.overhead.liquid_shares.iter().map(|x| reflux * x);
        [
            rises.zip(falls).map(|(up, down)| up - down).collect(),
            state.liquid[last].iter().map(|x| bottoms * x).collect(),
        ]
    }

    fn mean_k(&self, state: &State) -> f64 {
        f64::midpoint(state.kelvin[0], state.kelvin[self.pascal.len() - 1])
    }

    /// Of the feed as a liquid, Pa s, at the mean of overhead and bottoms.
    fn viscosity(&self, state: &State) -> Result<f64, ColumnError> {
        Ok(self.oils.viscosity(self.mean_k(state), &self.shares)?)
    }

    /// The substance that boils hardest of all that go mostly overhead, and the one that boils easiest of the rest.
    fn keys(&self, state: &State) -> Result<Keys, ColumnError> {
        let last = self.pascal.len() - 1;
        let pascal = f64::midpoint(self.pascal[0], self.pascal[last]);
        let k = self
            .oils
            .ratios(self.mean_k(state), pascal, &self.shares, &self.shares)?;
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
        let reflux_mol_s = self.reflux(&state.overhead);
        if let Condenser::At(kelvin) = self.load.condenser {
            let split = self
                .oils
                .split(kelvin, self.condenser_pa, &state.vapor[0])?;
            if split.vapor > 0.0 {
                return Err(ColumnError::NothingLeft);
            }
        }
        Ok(Settled {
            part,
            keys,
            feed: self.split.clone(),
            overhead: state.overhead,
            reflux_mol_s,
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
