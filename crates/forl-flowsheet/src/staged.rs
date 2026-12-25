//! A column of any kind, row by row (RC-33.67).
//!
//! Rows count from the top. Every row closes the balance of each substance and the balance of heat. A column may have a condenser as its first row and a
//! reboiler as its last, or neither, as an absorber has it. It may be fed on any row, and a side cooler may take a row's liquid and hand it on colder.
//!
//! **What is asked for.** A caller names the heat of nothing. A column with a reboiler is told what its products or its last row shall be ([`Limit`]), and
//! the reboiler's heat follows. A feed's amount or the reflux may be left open too ([`Open`]), each with a limit of its own.
//!
//! **How it is solved.** Unknown are each row's temperature and the vapor that leaves it, and what is left open. Near a state the equation of state is as good
//! as straight lines: how much more of each substance goes into the vapor, and what heat it brings, a little warmer or colder ([`Stage`]). With these lines
//! each substance's balance over the rows is solved exactly, and Newton's method finds temperatures and flows for all rows at once. Then the equation of
//! state is asked again, until nothing moves any more. So the end is the equation's own, and the lines only lead there.
//!
//! `tests/gas_plant.rs` holds it against a gas plant, and [`crate::light_column`] runs on it. Side draws, trays that flood or weep, vapor that takes liquid
//! along and heat lost through the shell are not in here.

use forl_unitops::network::gas::GasError;
use forl_unitops::network::hydrocarbons::{Hydrocarbons, RANGE_K, Side, Split, Stage, off, ratios};
use std::fmt;

/// How far a tray may get towards equilibrium. The lower limit is our choice. Above 1 the vapor would hold less than nothing of the heaviest substances.
/// numbers: invented
pub const PART: [f64; 2] = [0.1, 1.0];
/// Where Newton's method ends: no balance misses by more, as a part of what goes through it.
/// numbers: solver
const BALANCED: f64 = 1e-12;
/// A balance that misses by more than this has not been closed, however little the column still moves.
/// numbers: solver
const OPEN: f64 = 1e-9;
/// By how much a temperature in K and a flow, as a part of itself, are moved to see what follows.
/// numbers: solver
const NUDGE: [f64; 2] = [1e-4, 1e-6];
/// The most that a temperature in K and a flow, as a part of itself, change in one step.
/// numbers: solver
const LONGEST: [f64; 2] = [20.0, 0.7];
/// What a mole brings in heat, J, so that balances of heat and of moles weigh alike.
/// numbers: solver
const J_MOL: f64 = 1e4;
/// The temperature of a condenser or a reboiler that is known counts by this many K.
/// numbers: solver
const COLD_K: f64 = 100.0;
/// numbers: solver
const TURNS: usize = 100;
/// numbers: solver
const STEPS: usize = 40;
/// numbers: solver
const HALVINGS: usize = 20;
/// How often the shares are renewed with the first temperatures and flows, before either may move.
/// numbers: solver
const FIRST: usize = 6;
/// A liquid is denser than its vapor by more than this. The choice is ours.
/// numbers: invented
const TWO_PHASES: f64 = 2.0;

/// What enters a row, in mol/s of each substance, and the heat that it brings, W. Vapor mixes with the vapor from below.
#[derive(Clone, Debug, PartialEq)]
pub struct Feed {
    pub row: usize,
    pub vapor: Vec<f64>,
    pub liquid: Vec<f64>,
    pub watts: f64,
}

impl Feed {
    /// `mol_s` of a mixture at rest.
    pub fn new(row: usize, mol_s: f64, split: &Split) -> Self {
        let of = |part: f64, shares: &[f64]| shares.iter().map(|x| mol_s * part * x).collect();
        Self {
            row,
            vapor: of(split.vapor, &split.vapor_shares),
            liquid: of(1.0 - split.vapor, &split.liquid_shares),
            watts: mol_s * split.j_mol,
        }
    }
}

/// How cold a condenser is. It is a row of its own, in equilibrium.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cold {
    /// Everything condenses and leaves at this temperature, K.
    At(f64),
    /// Everything condenses, and the liquid just boils.
    Boiling,
    /// As cold as it must be to leave this much vapor, kg/s.
    Leaves(f64),
}

/// What is asked of a product.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Limit<'a> {
    /// All liquid that the condenser makes, what runs down and what leaves, kg/s.
    CondensedKg(f64),
    /// The part of all molecules that these substances are, in the liquid that leaves the last row.
    InBottoms(&'a [usize], f64),
    /// The same in the vapor that leaves the first row.
    InVapor(&'a [usize], f64),
    /// The same in the condenser's liquid.
    InDrawn(&'a [usize], f64),
    /// The temperature of the last row, K, as an operator sets a reboiler.
    BottomsAt(f64),
}

/// What a column may find for itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
    /// By what this feed is multiplied.
    Feed(usize),
    /// Moles that the condenser returns for each mole of liquid that it lets go.
    Reflux,
}

#[derive(Clone, Debug)]
pub struct Column<'a> {
    pub oils: &'a Hydrocarbons,
    pub pascal: &'a [f64],
    pub feeds: Vec<Feed>,
    /// How far each row's vapor comes towards equilibrium with the row's liquid.
    pub part: Vec<f64>,
    /// The first row as a condenser, and the part of its liquid that runs down as reflux.
    pub condenser: Option<(Cold, f64)>,
    /// The last row as a reboiler, by what it is to reach.
    pub reboiler: Option<Limit<'a>>,
    /// Rows whose liquid a side cooler hands on at another temperature, K.
    pub coolers: Vec<(usize, f64)>,
    pub open: Vec<(Open, Limit<'a>)>,
}

/// Where the search begins. It sets the pace, not the result.
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    pub kelvin: Vec<f64>,
    pub vapor_mol_s: Vec<f64>,
    /// One number for each that is open.
    pub open: Vec<f64>,
    /// Shares in each row's liquid and in its vapor, if they are known.
    pub shares: Option<[Vec<Vec<f64>>; 2]>,
}

/// A column that has settled.
#[derive(Clone, Debug, PartialEq)]
pub struct Settled {
    pub kelvin: Vec<f64>,
    /// What leaves each row, mol/s of each substance. The first row's liquid is all of it, reflux and product.
    pub liquid: Vec<Vec<f64>>,
    pub vapor: Vec<Vec<f64>>,
    /// The same as shares. A condenser without vapor shows the first bubble that its liquid would give.
    pub liquid_shares: Vec<Vec<f64>>,
    pub vapor_shares: Vec<Vec<f64>>,
    pub open: Vec<f64>,
    /// The part of the condenser's liquid that runs down.
    pub runs_down: f64,
    /// Heat that each row needs from outside, W: the reboiler's, and the condenser's with a minus. The others need none.
    pub given_w: Vec<f64>,
    /// What each side cooler takes, W.
    pub cooled_w: Vec<f64>,
    pub turns: usize,
}

impl Settled {
    /// The condenser's liquid that leaves, mol/s of each substance.
    pub fn drawn(&self) -> Vec<f64> {
        let part = 1.0 - self.runs_down;
        self.liquid[0].iter().map(|n| part * n).collect()
    }

    pub fn bottoms(&self) -> &[f64] {
        &self.liquid[self.liquid.len() - 1]
    }

    /// The search for a column that differs a little may begin here.
    pub fn start(&self) -> Start {
        let flows = self.vapor.iter().map(|n| n.iter().sum::<f64>());
        Start {
            kelvin: self.kelvin.clone(),
            vapor_mol_s: flows.map(|v| v.max(f64::MIN_POSITIVE)).collect(),
            open: self.open.clone(),
            shares: Some([self.liquid_shares.clone(), self.vapor_shares.clone()]),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ColumnError {
    /// A row or tray that does not exist, lists of different length, a flow, share or pressure that is not positive, or a product larger than the feeds.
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

pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

pub(crate) fn part_in_range(part: f64) -> Result<(), ColumnError> {
    if (PART[0]..=PART[1]).contains(&part) {
        return Ok(());
    }
    Err(ColumnError::Gas(GasError::OutsideDomain {
        variable: "part_of_the_way_to_equilibrium",
        value: part,
        supported: PART,
    }))
}

fn shares(moles: &[f64]) -> Vec<f64> {
    let all: f64 = moles.iter().sum();
    moles.iter().map(|n| n / all).collect()
}

/// The first row in which a substance would run against its phase, because the row's liquid or its vapor has run out.
fn backwards(liquid: &[Vec<f64>], vapor: &[Vec<f64>]) -> Option<usize> {
    let mut rows = liquid.iter().zip(vapor);
    rows.position(|(x, y)| x.iter().chain(y).any(|share| *share < 0.0))
}

/// What the feeds bring, row by row, for what is left open.
struct Fed {
    /// Of each substance: vapor and liquid together, and the vapor alone.
    all: Vec<f64>,
    vapor: Vec<f64>,
    mol: Vec<f64>,
    vapor_mol: Vec<f64>,
    watts: Vec<f64>,
    runs_down: f64,
}

/// The equation of state's lines for every row, and what the side coolers hand on, J/mol of each substance.
struct Lines {
    rows: Vec<Stage>,
    chilled: Vec<Vec<f64>>,
}

/// The rows' balances at one point of the search.
struct Balance {
    /// By how much each balance and each limit is missed.
    off: Vec<f64>,
    liquid: Vec<f64>,
    vapor: Vec<f64>,
    given_w: Vec<f64>,
    cooled_w: Vec<f64>,
}

impl Balance {
    /// Infinite where a row has run dry.
    fn length(&self) -> f64 {
        let square: f64 = self.off.iter().map(|x| x * x).sum();
        if square.is_finite() {
            square.sqrt()
        } else {
            f64::INFINITY
        }
    }

    fn largest(&self) -> f64 {
        self.off.iter().fold(0.0, |most, x| x.abs().max(most))
    }
}

/// Solves `matrix * x = right` in place, row by row with the largest pivot. False if there is no answer.
fn solve(matrix: &mut [f64], right: &mut [f64]) -> bool {
    let n = right.len();
    for i in 0..n {
        let size = |j: &usize| matrix[j * n + i].abs();
        let Some(best) = (i..n).max_by(|a, b| size(a).total_cmp(&size(b))) else {
            return false;
        };
        let pivot = matrix[best * n + i];
        if !(pivot.is_finite() && pivot != 0.0) {
            return false;
        }
        if best != i {
            let (above, below) = matrix.split_at_mut(best * n);
            above[i * n..(i + 1) * n].swap_with_slice(&mut below[..n]);
            right.swap(i, best);
        }
        let (above, below) = matrix.split_at_mut((i + 1) * n);
        let row = &above[i * n + i..];
        let (known, rest) = right.split_at_mut(i + 1);
        for (line, value) in below.chunks_exact_mut(n).zip(rest) {
            let part = line[i] / row[0];
            if part != 0.0 {
                let pairs = line[i..].iter_mut().zip(row);
                pairs.for_each(|(a, b)| *a -= part * b);
                *value -= part * known[i];
            }
        }
    }
    for i in (0..n).rev() {
        let row = &matrix[i * n..(i + 1) * n];
        let later = dot(&row[i + 1..], &right[i + 1..]);
        right[i] = (right[i] - later) / row[i];
    }
    right.iter().all(|x| x.is_finite())
}

impl Column<'_> {
    fn rows(&self) -> usize {
        self.pascal.len()
    }

    fn many(&self) -> usize {
        self.oils.kg_mol().len()
    }

    /// Whether the condenser leaves no vapor.
    fn dry(&self) -> bool {
        matches!(self.condenser, Some((Cold::At(_) | Cold::Boiling, _)))
    }

    fn sound(&self, start: &Start) -> Result<(), ColumnError> {
        let (n, many) = (self.rows(), self.many());
        let flows = |moles: &[f64]| moles.len() == many && moles.iter().all(|x| *x >= 0.0);
        let positive = |list: &[f64]| list.iter().all(|x| x.is_finite() && *x > 0.0);
        let total = |feed: &Feed| -> f64 { feed.vapor.iter().chain(&feed.liquid).sum() };
        let each = self.feeds.iter();
        let fed_kg =
            each.map(|f| dot(&f.vapor, self.oils.kg_mol()) + dot(&f.liquid, self.oils.kg_mol()));
        let fed_kg: f64 = fed_kg.sum();
        let limit = |limit: &Limit| match limit {
            Limit::CondensedKg(kg) => *kg > 0.0 && kg.is_finite() && self.condenser.is_some(),
            Limit::InBottoms(list, share)
            | Limit::InVapor(list, share)
            | Limit::InDrawn(list, share) => {
                *share > 0.0 && *share < 1.0 && !list.is_empty() && list.iter().all(|i| *i < many)
            }
            Limit::BottomsAt(kelvin) => *kelvin > 0.0 && kelvin.is_finite(),
        };
        let rising = self
            .feeds
            .iter()
            .any(|f| f.row + 1 == n && f.vapor.iter().any(|x| *x > 0.0));
        let sound = n > 1
            && positive(self.pascal)
            && self.part.len() == n
            && (self.part[n - 1] == 1.0 || rising)
            && self
                .feeds
                .iter()
                .all(|f| f.row < n && flows(&f.vapor) && flows(&f.liquid))
            && self
                .feeds
                .iter()
                .all(|f| f.watts.is_finite() && total(f) > 0.0)
            && fed_kg.is_finite()
            && fed_kg > 0.0
            && self.reboiler.iter().all(limit)
            && self.open.iter().all(|(open, asked)| {
                limit(asked)
                    && match open {
                        Open::Feed(i) => *i < self.feeds.len(),
                        Open::Reflux => self.condenser.is_some(),
                    }
            })
            && self.coolers.iter().all(|(row, k)| row + 1 < n && *k > 0.0)
            && self.condenser.iter().all(|(cold, down)| {
                *down > 0.0
                    && *down <= 1.0
                    && match cold {
                        Cold::At(kelvin) => *kelvin > 0.0,
                        Cold::Boiling => true,
                        Cold::Leaves(kg) => *kg > 0.0 && *kg < fed_kg,
                    }
            })
            && [start.kelvin.len(), start.vapor_mol_s.len()] == [n, n]
            && start.open.len() == self.open.len()
            && [&start.kelvin, &start.vapor_mol_s, &start.open]
                .iter()
                .all(|list| positive(list))
            && start
                .shares
                .iter()
                .flatten()
                .all(|rows| rows.len() == n && rows.iter().all(|row| flows(row)));
        if !sound {
            return Err(ColumnError::InvalidOperation);
        }
        let limits = self.open.iter().map(|(_, limit)| limit);
        let boils = self
            .reboiler
            .iter()
            .chain(limits)
            .filter_map(|limit| match limit {
                Limit::BottomsAt(kelvin) => Some(*kelvin),
                _ => None,
            });
        let cold = self.condenser.iter().filter_map(|(cold, _)| match cold {
            Cold::At(kelvin) => Some(*kelvin),
            _ => None,
        });
        let mut told = boils
            .chain(cold)
            .chain(self.coolers.iter().map(|(_, k)| *k));
        if let Some(kelvin) = told.find(|k| *k < RANGE_K[0] || *k > RANGE_K[1]) {
            return Err(ColumnError::Gas(GasError::OutsideDomain {
                variable: "temperature_k",
                value: kelvin,
                supported: RANGE_K,
            }));
        }
        self.part.iter().try_for_each(|part| part_in_range(*part))
    }

    /// Runs the column until no temperature in K, no share and no flow, as a part of itself, moves by more than `within`.
    pub fn run(&self, start: Start, within: f64) -> Result<Settled, ColumnError> {
        self.sound(&start)?;
        let n = self.rows();
        let mut at = [start.kelvin, start.vapor_mol_s, start.open].concat();
        if self.dry() {
            at[n] = 1.0;
        }
        let [mut liquid, mut vapor] = match start.shares {
            Some(shares) => shares,
            None => self.first(&at)?,
        };
        for turn in 1..=TURNS {
            let lines = self.lines(&at[..n], &liquid, &vapor)?;
            let before = at.clone();
            let balance = self.newton(&mut at, &lines)?;
            let [new_liquid, new_vapor] = self.shares(&at, &balance, &lines);
            let moves = at.iter().zip(&before).enumerate();
            let moves =
                moves.map(|(i, (new, old))| if i < n { new - old } else { new / old - 1.0 });
            let pairs = [(&new_liquid, &liquid), (&new_vapor, &vapor)];
            let turned = pairs
                .iter()
                .flat_map(|(new, old)| new.iter().flatten().zip(old.iter().flatten()));
            let all = moves.chain(turned.map(|(new, old)| new - old));
            // A number that is none counts as infinitely far.
            let change = all.fold(
                0.0,
                |most: f64, x| if x.abs() <= most { most } else { x.abs() },
            );
            (liquid, vapor) = (new_liquid, new_vapor);
            if !change.is_finite() {
                break;
            }
            if change < within && balance.largest() < OPEN {
                return self.finish(&at, balance, &lines, [liquid, vapor], turn);
            }
            // The equation of state knows no share below nothing.
            if let Some(row) = backwards(&liquid, &vapor) {
                return Err(ColumnError::DryStage(row));
            }
        }
        // One that wants to be warmer or colder than the equation was tested says so.
        match at[..n]
            .iter()
            .find(|t| **t <= RANGE_K[0] || **t >= RANGE_K[1])
        {
            Some(kelvin) => Err(ColumnError::Gas(GasError::OutsideDomain {
                variable: "temperature_k",
                value: *kelvin,
                supported: RANGE_K,
            })),
            None => Err(ColumnError::NotSettled),
        }
    }

    /// What the substances do at the first temperatures and flows.
    fn first(&self, at: &[f64]) -> Result<[Vec<Vec<f64>>; 2], ColumnError> {
        let n = self.rows();
        let states = || at[..n].iter().zip(self.pascal);
        let mut k: Vec<f64> = states()
            .flat_map(|(t, p)| self.oils.first_ratios(*t, *p))
            .collect();
        let mut found = [Vec::new(), Vec::new()];
        for _ in 0..FIRST {
            let (liquid, vapor, _) = self.substances(at, &k, &self.fed(&at[2 * n..]));
            let rows = |flat: &[f64]| {
                flat.chunks_exact(self.many())
                    .map(shares)
                    .collect::<Vec<_>>()
            };
            found = [rows(&liquid), rows(&vapor)];
            if self.dry() {
                let [liquid, vapor] = &mut found;
                vapor[0].clone_from(&liquid[0]);
            }
            let countless = found.iter().flatten().flatten().any(|x| !x.is_finite());
            if countless || backwards(&found[0], &found[1]).is_some() {
                return Err(ColumnError::NotSettled);
            }
            k.clear();
            for ((t, p), (x, y)) in states().zip(found[0].iter().zip(&found[1])) {
                let below = self.oils.phase(*t, *p, x, Side::Liquid)?;
                let above = self.oils.phase(*t, *p, y, Side::Vapor)?;
                k.extend(ratios(&below, &above));
            }
        }
        Ok(found)
    }

    fn lines(
        &self,
        kelvin: &[f64],
        liquid: &[Vec<f64>],
        vapor: &[Vec<f64>],
    ) -> Result<Lines, ColumnError> {
        let states = kelvin.iter().zip(self.pascal).zip(liquid.iter().zip(vapor));
        let rows = states.map(|((t, p), (x, y))| self.oils.stage(*t, *p, x, y));
        let chilled = self.coolers.iter().map(|(row, k)| {
            let cold = self
                .oils
                .partials(*k, self.pascal[*row], &liquid[*row], Side::Liquid)?;
            Ok(cold.j_mol)
        });
        Ok(Lines {
            rows: rows.collect::<Result<_, _>>()?,
            chilled: chilled.collect::<Result<_, GasError>>()?,
        })
    }

    fn fed(&self, open: &[f64]) -> Fed {
        let (n, many) = (self.rows(), self.many());
        let mut fed = Fed {
            all: vec![0.0; n * many],
            vapor: vec![0.0; n * many],
            mol: vec![0.0; n],
            vapor_mol: vec![0.0; n],
            watts: vec![0.0; n],
            runs_down: self.condenser.map_or(1.0, |(_, down)| down),
        };
        let mut times = vec![1.0; self.feeds.len()];
        for ((what, _), number) in self.open.iter().zip(open) {
            match what {
                Open::Feed(i) => times[*i] = *number,
                Open::Reflux => fed.runs_down = number / (1.0 + number),
            }
        }
        for (feed, times) in self.feeds.iter().zip(times) {
            let here = feed.row * many..(feed.row + 1) * many;
            let all = fed.all[here.clone()].iter_mut().zip(&mut fed.vapor[here]);
            for ((all, gas), (v, l)) in all.zip(feed.vapor.iter().zip(&feed.liquid)) {
                *all += times * (v + l);
                *gas += times * v;
            }
            let vapor: f64 = feed.vapor.iter().sum();
            fed.vapor_mol[feed.row] += times * vapor;
            fed.mol[feed.row] += times * (vapor + feed.liquid.iter().sum::<f64>());
            fed.watts[feed.row] += times * feed.watts;
        }
        fed
    }

    /// Each substance's balance over all rows, solved from the top down and back up, for the ratios `k`. What rises from a row is `part * k` times what its
    /// liquid holds, and the rest of it is what came to the row as vapor. Returns liquid and vapor that leave the rows, substance by substance, and the
    /// liquid of each row that the flows alone ask for.
    fn substances(&self, at: &[f64], k: &[f64], fed: &Fed) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
        let (n, many) = (self.rows(), self.many());
        let mut rises = at[n..2 * n].to_vec();
        if self.dry() {
            rises[0] = 0.0;
        }
        let under = |j: usize| rises.get(j + 1).copied().unwrap_or(0.0);
        let down = |j: usize| if j == 0 { fed.runs_down } else { 1.0 };
        let (mut falls, mut comes) = (vec![0.0; n], 0.0);
        for (j, falls) in falls.iter_mut().enumerate() {
            *falls = comes + fed.mol[j] + under(j) - rises[j];
            comes = down(j) * *falls;
        }
        // In every row the liquid's amount of a substance is p + q times what comes from below as vapor.
        let mut line = vec![[0.0; 2]; many];
        let mut steps = Vec::with_capacity(n * many);
        let mut passes = Vec::with_capacity(n);
        for (j, part) in self.part.iter().enumerate() {
            let pass = if *part < 1.0 {
                (1.0 - part) * rises[j] / (under(j) + fed.vapor_mol[j])
            } else {
                0.0
            };
            let (over, down) = (part * rises[j] / falls[j], down(j));
            let here = j * many..(j + 1) * many;
            let gas = fed.all[here.clone()].iter().zip(&fed.vapor[here.clone()]);
            for ((line, k), (all, gas)) in line.iter_mut().zip(&k[here]).zip(gas) {
                let [from_above, returned] = *line;
                let (strips, brings, stays) = (over * k, pass * gas, 1.0 - returned);
                let below = 1.0 + stays * strips;
                let p = (from_above + all - stays * brings) / below;
                let q = (1.0 - stays * pass) / below;
                steps.push([strips, brings, p, q]);
                *line = [down * p, down * q];
            }
            passes.push(pass);
        }
        let (mut liquid, mut vapor) = (vec![0.0; n * many], vec![0.0; n * many]);
        let mut rising = vec![0.0; many];
        for (j, pass) in passes.iter().enumerate().rev() {
            let here = j * many..(j + 1) * many;
            let out = liquid[here.clone()]
                .iter_mut()
                .zip(&mut vapor[here.clone()]);
            let each = rising.iter_mut().zip(&steps[here]).zip(out);
            for ((rising, [strips, brings, p, q]), (l, v)) in each {
                *l = p + q * *rising;
                *rising = strips * *l + pass * *rising + brings;
                *v = *rising;
            }
        }
        (liquid, vapor, falls)
    }

    fn balance(&self, at: &[f64], k: &[f64], lines: &Lines) -> Balance {
        let (n, many) = (self.rows(), self.many());
        let fed = self.fed(&at[2 * n..]);
        let (liquid, vapor, falls) = self.substances(at, k, &fed);
        let heat = |moles: &[f64], heats: &[[f64; 2]], warmer: f64| -> f64 {
            let each = moles.iter().zip(heats);
            each.map(|(mol, [here, rise])| mol * (here + rise * warmer))
                .sum()
        };
        let mut given = vec![0.0; n];
        let mut cooled = vec![0.0; self.coolers.len()];
        let mut comes = 0.0;
        for (j, row) in lines.rows.iter().enumerate() {
            let here = j * many..(j + 1) * many;
            let warmer = at[j] - row.kelvin;
            let mut falls = heat(&liquid[here.clone()], &row.liquid, warmer);
            let rises = heat(&vapor[here.clone()], &row.vapor, warmer);
            given[j] += falls + rises - fed.watts[j] - comes;
            if j > 0 {
                given[j - 1] -= rises;
            }
            for (i, (at, _)) in self.coolers.iter().enumerate() {
                if *at == j {
                    let cold = dot(&liquid[here.clone()], &lines.chilled[i]);
                    let down = if j == 0 { fed.runs_down } else { 1.0 };
                    cooled[i] = down * (falls - cold);
                    falls = cold;
                }
            }
            comes = if j == 0 { fed.runs_down * falls } else { falls };
        }
        let scale: f64 = J_MOL * fed.mol.iter().sum::<f64>();
        let rows = liquid.chunks_exact(many).zip(&falls);
        let mut all: Vec<f64> = rows
            // Below nothing there is no liquid, and the logarithm is no number.
            .map(|(moles, falls)| off(moles.iter().sum(), *falls))
            .collect();
        all.extend(given.iter().map(|watts| -watts / scale));
        let kg = |moles: &[f64]| dot(moles, self.oils.kg_mol());
        if let Some((cold, _)) = self.condenser {
            all[0] = match cold {
                Cold::At(kelvin) => (at[0] - kelvin) / COLD_K,
                Cold::Boiling => off(
                    dot(&k[..many], &liquid[..many]),
                    liquid[..many].iter().sum(),
                ),
                Cold::Leaves(_) => all[0],
            };
            all[n] = match cold {
                Cold::At(_) | Cold::Boiling => off(at[n], 1.0),
                Cold::Leaves(wanted) => off(kg(&vapor[..many]), wanted),
            };
        }
        let miss = |limit: &Limit| {
            let last = &liquid[(n - 1) * many..];
            let within = |moles: &[f64], list: &[usize], share: f64| {
                let some: f64 = list.iter().map(|i| moles[*i]).sum();
                off(some, share * moles.iter().sum::<f64>())
            };
            match limit {
                Limit::CondensedKg(wanted) => off(kg(&liquid[..many]), *wanted),
                Limit::InBottoms(list, share) => within(last, list, *share),
                Limit::InVapor(list, share) => within(&vapor[..many], list, *share),
                Limit::InDrawn(list, share) => within(&liquid[..many], list, *share),
                Limit::BottomsAt(kelvin) => (at[n - 1] - kelvin) / COLD_K,
            }
        };
        if let Some(limit) = &self.reboiler {
            all[2 * n - 1] = miss(limit);
        }
        all.extend(self.open.iter().map(|(_, limit)| miss(limit)));
        Balance {
            off: all,
            liquid,
            vapor,
            given_w: given,
            cooled_w: cooled,
        }
    }

    fn ratios(&self, at: &[f64], lines: &Lines) -> Vec<f64> {
        let mut k = vec![0.0; self.rows() * self.many()];
        let rows = k.chunks_exact_mut(self.many()).zip(&lines.rows);
        rows.zip(at)
            .for_each(|((k, row), kelvin)| row.ratios_at(*kelvin, k));
        k
    }

    /// Closes all balances along the equation's lines.
    fn newton(&self, at: &mut Vec<f64>, lines: &Lines) -> Result<Balance, ColumnError> {
        let (n, many, size) = (self.rows(), self.many(), at.len());
        // Temperatures move by K, everything else by a part of itself, and never below nothing.
        let moved = |i: usize, from: f64, step: f64| {
            if i < n {
                (from + step).clamp(RANGE_K[0], RANGE_K[1])
            } else if step < 0.0 {
                from / (1.0 - step)
            } else {
                from * (1.0 + step)
            }
        };
        let mut k = self.ratios(at, lines);
        let mut now = self.balance(at, &k, lines);
        for _ in 0..STEPS {
            if now.largest() < BALANCED {
                break;
            }
            if !now.length().is_finite() {
                return Err(ColumnError::NotSettled);
            }
            let mut matrix = vec![0.0; size * size];
            for i in 0..size {
                let nudge = NUDGE[usize::from(i >= n)];
                let here = at[i];
                let mut look = |step: f64| {
                    at[i] = moved(i, here, step);
                    if i < n {
                        lines.rows[i].ratios_at(at[i], &mut k[i * many..(i + 1) * many]);
                    }
                    self.balance(at, &k, lines).off
                };
                let (more, less) = (look(nudge), look(-nudge));
                at[i] = here;
                if i < n {
                    lines.rows[i].ratios_at(here, &mut k[i * many..(i + 1) * many]);
                }
                let column = matrix[i..].iter_mut().step_by(size);
                let slopes = more.iter().zip(&less).map(|(a, b)| (a - b) / (2.0 * nudge));
                column.zip(slopes).for_each(|(place, slope)| *place = slope);
            }
            let mut step: Vec<f64> = now.off.iter().map(|x| -x).collect();
            if !solve(&mut matrix, &mut step) {
                return Err(ColumnError::NotSettled);
            }
            let widest = |part: &[f64]| part.iter().fold(0.0, |most: f64, x| x.abs().max(most));
            let mut part = (LONGEST[0] / widest(&step[..n]))
                .min(LONGEST[1] / widest(&step[n..]))
                .min(1.0);
            let mut better = None;
            for _ in 0..HALVINGS {
                let there = at.iter().zip(&step).enumerate();
                let there: Vec<f64> = there
                    .map(|(i, (from, s))| moved(i, *from, part * s))
                    .collect();
                let k_there = self.ratios(&there, lines);
                let found = self.balance(&there, &k_there, lines);
                if found.length() < now.length() {
                    better = Some((there, k_there, found));
                    break;
                }
                part /= 2.0;
            }
            // Nothing nearer means that only the last digits are left, or that the lines lead nowhere. The caller tells the two apart.
            let Some(better) = better else { break };
            (*at, k, now) = better;
        }
        Ok(now)
    }

    fn shares(&self, at: &[f64], balance: &Balance, lines: &Lines) -> [Vec<Vec<f64>>; 2] {
        let many = self.many();
        let rows = |flat: &[f64]| flat.chunks_exact(many).map(shares).collect::<Vec<_>>();
        let (liquid, mut vapor) = (rows(&balance.liquid), rows(&balance.vapor));
        if self.dry() {
            let mut k = vec![0.0; many];
            lines.rows[0].ratios_at(at[0], &mut k);
            let bubble: Vec<f64> = k.iter().zip(&liquid[0]).map(|(k, x)| k * x).collect();
            vapor[0] = shares(&bubble);
        }
        [liquid, vapor]
    }

    fn finish(
        &self,
        at: &[f64],
        balance: Balance,
        lines: &Lines,
        shares: [Vec<Vec<f64>>; 2],
        turns: usize,
    ) -> Result<Settled, ColumnError> {
        let (n, many) = (self.rows(), self.many());
        for (row, stage) in lines.rows.iter().enumerate().skip(usize::from(self.dry())) {
            let [below, above] = stage.compressibility;
            if above < TWO_PHASES * below {
                return Err(ColumnError::DryStage(row));
            }
        }
        // The balances also close with a flow that runs backwards.
        for (flows, first) in [
            (&balance.liquid, 0),
            (&balance.vapor, usize::from(self.dry())),
        ] {
            let rows = flows.chunks_exact(many).enumerate().skip(first);
            for (row, moles) in rows {
                if moles.iter().any(|n| *n < 0.0) {
                    return Err(ColumnError::DryStage(row));
                }
            }
        }
        let rows = |flat: &[f64]| flat.chunks_exact(many).map(<[f64]>::to_vec).collect();
        let [liquid_shares, vapor_shares] = shares;
        Ok(Settled {
            kelvin: at[..n].to_vec(),
            liquid: rows(&balance.liquid),
            vapor: rows(&balance.vapor),
            liquid_shares,
            vapor_shares,
            runs_down: self.fed(&at[2 * n..]).runs_down,
            open: at[2 * n..].to_vec(),
            given_w: balance.given_w,
            cooled_w: balance.cooled_w,
            turns,
        })
    }
}
