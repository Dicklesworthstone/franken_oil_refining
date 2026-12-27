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
//! It is one kind of the columns in [`crate::staged`], which solve it: one feed, a condenser and a reboiler, products that are asked for by weight, and trays
//! that are all equally good. Side draws, trays that flood or weep, vapor that takes liquid along, and heat lost through the shell are not in here.

pub mod kernel;

use crate::staged::{self, Cold, Column, Feed, Limit, Start, dot, part_in_range};
pub use crate::staged::{ColumnError, PART};
use forl_unitops::network::gas::GasError;
use forl_unitops::network::hydrocarbons::{Hydrocarbons, Side, Split, tray_efficiency};

/// The largest change of a temperature in K, of a share and of a flow's logarithm at which a column has settled.
/// numbers: solver
const SETTLED: f64 = 1e-11;
/// The same for the efficiency.
/// numbers: solver
const SETTLED_PART: f64 = 1e-12;
/// numbers: solver
const FIRST_PART: f64 = 0.7;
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
    pub(crate) fn sound(&self) -> bool {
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

impl Load<'_> {
    fn vapor_kg_s(&self) -> f64 {
        match self.condenser {
            Condenser::At(_) => 0.0,
            Condenser::Leaves(vapor) => vapor,
        }
    }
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

struct Solver<'a> {
    oils: &'a Hydrocarbons,
    load: &'a Load<'a>,
    /// The condenser, the trays from the top down, and the reboiler.
    pascal: Vec<f64>,
    /// The feed's place in that order, its flow in mol/s, each substance's share, and its state on the tray.
    row: usize,
    feed: f64,
    shares: Vec<f64>,
    split: Split,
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
    let over = &near.overhead;
    let up = near.vapor_mol_s[0];
    let with = |first: f64, rest: &[f64]| [&[first], rest].concat();
    let rows = |first: &Vec<f64>, rest: &[Vec<f64>]| {
        let mut all = vec![first.clone()];
        all.extend_from_slice(rest);
        all
    };
    let start = Start {
        kelvin: with(over.kelvin, &near.kelvin),
        vapor_mol_s: with((up * over.vapor).max(f64::MIN_POSITIVE), &near.vapor_mol_s),
        open: vec![],
        shares: Some([
            rows(&over.liquid_shares, &near.liquid),
            rows(&over.vapor_shares, &near.vapor),
        ]),
    };
    solver.run(start, efficiency, near.part)
}

impl<'a> Solver<'a> {
    fn new(oils: &'a Hydrocarbons, trays: &Trays, load: &'a Load<'a>) -> Result<Self, ColumnError> {
        let flows = [load.feed_kg_s, load.distillate_kg_s, load.reflux_kg_s];
        let sound = flows.iter().all(|flow| flow.is_finite() && *flow > 0.0)
            && (0.0..=load.distillate_kg_s).contains(&load.vapor_kg_s())
            && load.feed_shares.len() == oils.kg_mol().len()
            && load.feed_shares.iter().all(|x| x.is_finite() && *x > 0.0)
            && trays.sound();
        if !sound {
            return Err(ColumnError::InvalidOperation);
        }
        if load.distillate_kg_s >= load.feed_kg_s {
            return Err(ColumnError::NothingLeft);
        }
        let mut pascal = trays.pascal();
        pascal.insert(0, trays.condenser_pa.unwrap_or(trays.top_pa));
        let row = trays.row() + 1;
        let all: f64 = load.feed_shares.iter().sum();
        let shares: Vec<f64> = load.feed_shares.iter().map(|x| x / all).collect();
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

    fn column(&self, part: f64) -> Column<'_> {
        let last = self.pascal.len() - 1;
        let mut parts = vec![part; last + 1];
        (parts[0], parts[last]) = (1.0, 1.0);
        let vapor = self.load.vapor_kg_s();
        let cold = match self.load.condenser {
            Condenser::At(kelvin) => Cold::At(kelvin),
            Condenser::Leaves(_) if vapor > 0.0 => Cold::Leaves(vapor),
            Condenser::Leaves(_) => Cold::Boiling,
        };
        let (distillate, reflux) = (self.load.distillate_kg_s, self.load.reflux_kg_s);
        let condensed = reflux + distillate - vapor;
        // Where all the distillate leaves as vapor, rounding may put a hair more reflux into the sum than condenses.
        let falls = (reflux / condensed).min(1.0); // numbers: exact
        Column {
            oils: self.oils,
            pascal: &self.pascal,
            feeds: vec![Feed::new(self.row, self.feed, &self.split)],
            part: parts,
            condenser: Some((cold, falls)),
            reboiler: Some(Limit::CondensedKg(condensed)),
            coolers: vec![],
            open: vec![],
        }
    }

    fn run(
        &self,
        mut start: Start,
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
            part_in_range(part)?;
            let state = self.column(part).run(start, within);
            let state = state.map_err(|error| match error {
                // Stages count from the highest tray.
                ColumnError::DryStage(row) => ColumnError::DryStage(row.saturating_sub(1)),
                other => other,
            })?;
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
            start = state.start();
        }
        Err(ColumnError::NotSettled)
    }

    /// The lightest substances above, the rest below, and an even rise of temperature.
    fn guess(&self) -> Result<Start, ColumnError> {
        let (oils, kg_mol, load) = (self.oils, self.oils.kg_mol(), self.load);
        let mut order: Vec<(f64, usize)> = oils.critical_k().zip(0..).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        // A trace of everything keeps each boiling point defined.
        let trace = self.feed * f64::EPSILON;
        let lightest = |mut room: f64| {
            let (mut above, mut below) = (vec![trace; kg_mol.len()], vec![trace; kg_mol.len()]);
            for &(_, i) in &order {
                let all = self.feed * self.shares[i];
                let goes = all.min(room / kg_mol[i]);
                room -= goes * kg_mol[i];
                above[i] += goes;
                below[i] += all - goes;
            }
            (above, below)
        };
        let (above, below) = lightest(load.distillate_kg_s);
        let last = self.pascal.len() - 1;
        // A liquid that holds hydrogen may boil at no temperature, but every vapor condenses somewhere.
        let cold = |vapor: f64, rising: &[f64]| match load.condenser {
            Condenser::At(kelvin) => Ok(kelvin),
            Condenser::Leaves(_) => {
                let held = oils.holding(vapor, self.pascal[0], rising, None);
                held.map(|split| split.kelvin)
            }
        };
        let bottom = oils.boils(self.pascal[last], &below)?.0;
        let vapor = load.vapor_kg_s() / load.distillate_kg_s;
        let distillate: f64 = above.iter().sum();
        let (top, cold, up) = match oils.condenses(self.pascal[1], &above) {
            Ok((top, _)) => {
                let up = distillate * (1.0 + load.reflux_kg_s / load.distillate_kg_s);
                (top, cold(vapor, &above)?, up)
            }
            // Little but hydrogen: it condenses below every temperature of the search. What rises to the condenser holds the reflux too.
            Err(GasError::NoConvergence { .. }) => {
                let rising_kg_s = load.distillate_kg_s + load.reflux_kg_s;
                let (rising, _) = lightest(rising_kg_s);
                let top = oils.condenses(self.pascal[1], &rising)?.0;
                let cold = cold(load.vapor_kg_s() / rising_kg_s, &rising)?;
                (top, cold, rising.iter().sum())
            }
            Err(error) => return Err(error.into()),
        };
        let step = (bottom - top) / (last - 1) as f64;
        let mut kelvin = vec![cold];
        kelvin.extend((0..last).map(|j| top + step * j as f64));
        let under = (up - self.split.vapor * self.feed).max(distillate);
        let mut vapor_mol_s = vec![(vapor * distillate).max(f64::MIN_POSITIVE)];
        vapor_mol_s.extend((1..=last).map(|j| if j <= self.row { up } else { under }));
        Ok(Start {
            kelvin,
            vapor_mol_s,
            open: vec![],
            shares: None,
        })
    }

    fn mean_k(&self, state: &staged::Settled) -> f64 {
        f64::midpoint(state.kelvin[1], state.kelvin[self.pascal.len() - 1])
    }

    /// Of the feed as a liquid, Pa s, at the mean of overhead and bottoms.
    fn viscosity(&self, state: &staged::Settled) -> Result<f64, ColumnError> {
        Ok(self.oils.viscosity(self.mean_k(state), &self.shares)?)
    }

    /// The substance that boils hardest of all that go mostly overhead, and the one that boils easiest of the rest.
    fn keys(&self, state: &staged::Settled) -> Result<Keys, ColumnError> {
        let last = self.pascal.len() - 1;
        let pascal = f64::midpoint(self.pascal[1], self.pascal[last]);
        let k = self
            .oils
            .ratios(self.mean_k(state), pascal, &self.shares, &self.shares)?;
        let overhead = overhead(state);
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

    fn finish(
        &self,
        mut state: staged::Settled,
        part: f64,
        keys: Keys,
    ) -> Result<Settled, ColumnError> {
        let (oils, last) = (self.oils, self.pascal.len() - 1);
        let (kelvin, pascal) = (state.kelvin[0], self.pascal[0]);
        if let Condenser::At(_) = self.load.condenser {
            if oils.split(kelvin, pascal, &state.vapor[1])?.vapor > 0.0 {
                return Err(ColumnError::NothingLeft);
            }
            state.vapor_shares[0].clone_from(&state.liquid_shares[0]);
        }
        let total =
            |rows: &[Vec<f64>]| -> Vec<f64> { rows.iter().map(|n| n.iter().sum()).collect() };
        let (up, down) = (total(&state.vapor), total(&state.liquid));
        let vapor = up[0] / (up[0] + down[0]);
        let heat = |shares: &[f64], side| -> Result<f64, ColumnError> {
            Ok(oils.phase(kelvin, pascal, shares, side)?.j_mol)
        };
        let mut j_mol = (1.0 - vapor) * heat(&state.liquid_shares[0], Side::Liquid)?;
        if vapor > 0.0 {
            j_mol += vapor * heat(&state.vapor_shares[0], Side::Vapor)?;
        }
        Ok(Settled {
            part,
            keys,
            feed: self.split.clone(),
            overhead: Split {
                kelvin,
                vapor,
                liquid_shares: state.liquid_shares.remove(0),
                vapor_shares: state.vapor_shares.remove(0),
                j_mol,
            },
            reflux_mol_s: state.runs_down * down[0],
            distillate_mol_s: overhead(&state),
            bottoms_mol_s: state.bottoms().to_vec(),
            kelvin: state.kelvin.split_off(1),
            pascal: self.pascal[1..].to_vec(),
            vapor_mol_s: up[1..].to_vec(),
            liquid_mol_s: down[1..].to_vec(),
            liquid: state.liquid_shares,
            vapor: state.vapor_shares,
            condenser_w: -state.given_w[0],
            reboiler_w: state.given_w[last],
        })
    }
}

/// Everything that leaves at the top, mol/s of each substance.
fn overhead(state: &staged::Settled) -> Vec<f64> {
    let both = state.vapor[0].iter().zip(state.drawn());
    both.map(|(gas, liquid)| gas + liquid).collect()
}
