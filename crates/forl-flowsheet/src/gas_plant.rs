//! A gas plant: how a cracker's gas and its raw gasoline become dry gas, LPG and a gasoline that no longer boils over (RC-33.67).
//!
//! The compressed gas meets the absorber's bottoms and the desorber's overhead in a drum. The drum's gas goes up the absorber, where the raw gasoline and some
//! of the finished gasoline wash propylene and butanes out of it. The drum's liquid goes down the desorber, which boils ethane and lighter gases out of it. The
//! stabilizer parts what is left into LPG and gasoline, and part of that gasoline goes back to the absorber. A light oil washes the last gasoline out of the
//! dry gas in a tower of its own ([`reabsorb`]). Every tower is a column of [`crate::staged`].
//!
//! The caller says what each product may still hold, and the plant finds what it takes: how much gasoline goes round, the reflux, and the heat of both
//! reboilers. It is the layout of Sun, Yu, Yin and others (Processes 11 (2023) 2140, Figure 2), on whose plant in China `tests/gas_plant.rs` tried it. **It
//! failed there on the towers' temperatures** and held on the flows of the products. `tests/gas_plant_bio_bio.rs` holds columns like these and [`reabsorb`]
//! against a second plant, in Chile: they hold on its design and on a measured day's temperatures, and fail on that day's fuel gas (RC-33.69).
//!
//! Water, the compressor, the sulfur that amines take out, and trays that flood are not in here. Stages are ideal.

pub mod kernel;

use crate::mixing::Mixing;
use crate::staged::{Cold, Column, ColumnError, Feed, Limit, Open, Settled, Start, dot};
use forl_unitops::network::hydrocarbons::{Hydrocarbons, Split};

/// The loop ends when no flow of a substance changes by more than this part of what comes in of that substance. Measured against all that comes in, a rare
/// one would still be on its way.
/// numbers: solver
const REPEATS: f64 = 1e-10;
/// How far a tower settles on the way.
/// numbers: solver
const SETTLED: f64 = 1e-9;
/// Rounds are mixed once the flows change by less than this part.
/// numbers: solver
const MIXED_FROM: f64 = 0.02;
/// The most that mixing may take a flow away from the last round's, as parts of it.
/// numbers: solver
const ASIDE: [f64; 2] = [0.5, 2.0];
/// A trace of everything keeps every substance's balance defined, mol/s.
/// numbers: solver
const TRACE: f64 = 1e-12;
/// numbers: solver
const ROUNDS: usize = 120;
/// First guesses, which set the pace and not the result. How much warmer than its washes the absorber is, and how much warmer than the drum the desorber's
/// ends are, K; the ends of the stabilizer's trays and its condenser, K; and the gasoline that goes round as a part of the raw gasoline.
/// numbers: solver
const WARMER_K: [f64; 3] = [8.0, 10.0, 85.0];
/// numbers: solver
const STABILIZER_K: [f64; 3] = [318.0, 335.0, 445.0];
/// numbers: solver
const ROUND: f64 = 0.6;

/// Stages count from the top, beginning with 1, as drawings and other simulators count them.
#[derive(Clone, Debug, PartialEq)]
pub struct Absorber {
    pub stages: usize,
    pub pascal: f64,
    /// Where the raw gasoline enters. The finished gasoline enters at the top.
    pub gasoline_stage: usize,
    /// The temperature with which the finished gasoline comes back, K.
    pub returns_k: f64,
    /// Molecules with three and four carbon atoms, as a part of the gas that leaves.
    pub left: f64,
    /// Stages whose liquid a side cooler brings to a temperature, K.
    pub coolers: Vec<(usize, f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Desorber {
    /// The last one is the reboiler.
    pub stages: usize,
    pub pascal: f64,
    /// Methane, ethane and ethylene, as a part of the molecules in its bottoms.
    pub left: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stabilizer {
    /// The first one is the condenser, the last one the reboiler.
    pub stages: usize,
    pub pascal: f64,
    pub feed_stage: usize,
    /// Molecules with five carbon atoms and more, as a part of the LPG.
    pub over: f64,
    /// Molecules with three and four, as a part of the gasoline.
    pub left: f64,
}

#[derive(Clone, Debug)]
pub struct Plant<'a> {
    /// The gases first, and behind them the raw gasoline's cuts.
    pub oils: &'a Hydrocarbons,
    /// What comes in, mol/s of each substance.
    pub gas_mol_s: &'a [f64],
    pub gasoline_mol_s: &'a [f64],
    pub gasoline_k: f64,
    pub drum_k: f64,
    pub drum_pa: f64,
    pub absorber: Absorber,
    pub desorber: Desorber,
    pub stabilizer: Stabilizer,
}

/// The second absorber, whose oil goes back to the cracker's main fractionator. That tower is not calculated: whatever the oil took out of the gas leaves
/// there overhead and comes back with the raw gas, and nothing of the oil comes with it.
#[derive(Clone, Debug)]
pub struct Wash<'a> {
    /// The plant's substances, and behind them the oil's cuts.
    pub oils: &'a Hydrocarbons,
    /// Moles of each of them for each kilogram of gas that comes to be washed.
    pub oil_mol_kg: &'a [f64],
    pub oil_k: f64,
    pub stages: usize,
    pub pascal: f64,
}

impl Wash<'_> {
    fn run(
        &self,
        gas: &[f64],
        gas_state: [f64; 2],
        last: Option<&Settled>,
    ) -> Result<Settled, ColumnError> {
        let kg = dot(gas, self.oils.kg_mol());
        let oil: Vec<f64> = self.oil_mol_kg.iter().map(|n| n * kg).collect();
        let mut wide = gas.to_vec();
        wide.resize(oil.len(), 0.0);
        let states = [gas_state, [self.oil_k, self.pascal]];
        reabsorb_from(
            last,
            self.oils,
            [&wide, &oil],
            states,
            &vec![self.pascal; self.stages],
        )
    }
}

/// A gas plant in which nothing changes any more.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// What meets in the drum, mol/s of each substance, and its phases.
    pub drum_mol_s: Vec<f64>,
    pub drum: Split,
    pub absorber: Settled,
    pub desorber: Settled,
    /// Its feed enters boiling, at this temperature, K.
    pub feed_k: f64,
    pub stabilizer: Settled,
    /// Finished gasoline that goes round, mol/s of each substance.
    pub returns_mol_s: Vec<f64>,
    /// What goes to the reabsorber, the LPG, and the gasoline that leaves, mol/s of each substance.
    pub gas: Vec<f64>,
    pub lpg: Vec<f64>,
    pub gasoline: Vec<f64>,
    pub rounds: usize,
}

/// Which substances a limit means: methane to ethylene, those with three and four carbon atoms, and all that boil above them.
struct Kinds {
    /// Of all substances.
    many: usize,
    light: Vec<usize>,
    middle: Vec<usize>,
    heavy: Vec<usize>,
}

impl Kinds {
    fn of(oils: &Hydrocarbons) -> Self {
        let mut kinds = Self {
            many: oils.kg_mol().len(),
            light: vec![],
            middle: vec![],
            heavy: vec![],
        };
        for (i, atoms) in oils.atoms().enumerate() {
            match atoms {
                Some([1 | 2, _, 0, 0, 0]) => kinds.light.push(i),
                Some([3 | 4, _, 0, 0, 0]) => kinds.middle.push(i),
                None => kinds.heavy.push(i),
                Some([carbon, ..]) if carbon > 4 => kinds.heavy.push(i),
                // Hydrogen and the gases that are no hydrocarbons go with the light ones and are named by no limit.
                Some(_) => {}
            }
        }
        kinds
    }
}

fn sum(moles: &[f64]) -> f64 {
    moles.iter().sum()
}

/// `mol_s` in the proportions of `like`.
fn scaled(like: &[f64], mol_s: f64) -> Vec<f64> {
    let all = sum(like);
    like.iter().map(|n| n / all * mol_s).collect()
}

fn even(from: f64, to: f64, rows: usize) -> impl Iterator<Item = f64> {
    let last = (rows - 1).max(1) as f64;
    (0..rows).map(move |j| from + (to - from) * j as f64 / last)
}

/// From where the same tower settled in the last round, or else from a first guess.
fn settle(column: &Column, last: Option<&Settled>, guess: Start) -> Result<Settled, ColumnError> {
    match last.map(|last| column.run(last.start(), SETTLED)) {
        Some(Ok(settled)) => Ok(settled),
        _ => column.run(guess, SETTLED),
    }
}

/// One round's towers.
struct Round {
    drum_mol_s: Vec<f64>,
    drum: Split,
    absorber: Settled,
    desorber: Settled,
    feed_k: f64,
    stabilizer: Settled,
    returns: f64,
}

impl Plant<'_> {
    fn sound(&self) -> bool {
        let many = self.oils.kg_mol().len();
        let flows = |moles: &[f64]| {
            moles.len() == many
                && moles.iter().all(|n| n.is_finite() && *n >= 0.0)
                && sum(moles) > 0.0
        };
        let (a, b) = (&self.absorber, &self.stabilizer);
        flows(self.gas_mol_s)
            && flows(self.gasoline_mol_s)
            && [a.stages, self.desorber.stages, b.stages]
                .iter()
                .all(|n| *n > 1)
            && (1..=a.stages).contains(&a.gasoline_stage)
            && (2..=b.stages).contains(&b.feed_stage)
            && a.coolers
                .iter()
                .all(|(stage, _)| (1..a.stages).contains(stage))
    }

    fn feed(
        &self,
        row: usize,
        moles: &[f64],
        kelvin: f64,
        pascal: f64,
    ) -> Result<Feed, ColumnError> {
        Ok(Feed::new(
            row,
            sum(moles),
            &self.oils.split(kelvin, pascal, moles)?,
        ))
    }

    fn part(
        &self,
        returned: &[f64],
        before: Option<&Round>,
        kinds: &Kinds,
    ) -> Result<Round, ColumnError> {
        let many = self.gas_mol_s.len();
        let (bottoms, rest) = returned.split_at(many);
        let (desorbed, rest) = rest.split_at(many);
        let (back, washed) = rest.split_at(many);
        let meets = self.gas_mol_s.iter().zip(bottoms).zip(desorbed);
        let mut meets: Vec<f64> = meets.map(|((a, b), c)| a + b + c).collect();
        meets.iter_mut().zip(washed).for_each(|(n, d)| *n += d);
        let drum = self.oils.split(self.drum_k, self.drum_pa, &meets)?;
        let all = sum(&meets);
        let (vapor, liquid) = (drum.vapor * all, (1.0 - drum.vapor) * all);
        if !(vapor > 0.0 && liquid > 0.0) {
            return Err(ColumnError::NothingLeft);
        }

        // The absorber, with as much finished gasoline as its gas needs.
        let (a, raw) = (&self.absorber, sum(self.gasoline_mol_s));
        let last = a.stages - 1;
        let gas = self.feed(
            last,
            &scaled(&drum.vapor_shares, vapor),
            self.drum_k,
            self.drum_pa,
        )?;
        let pascal = vec![a.pascal; a.stages];
        let column = Column {
            oils: self.oils,
            pascal: &pascal,
            feeds: vec![
                self.feed(0, &scaled(back, raw), a.returns_k, a.pascal)?,
                self.feed(
                    a.gasoline_stage - 1,
                    self.gasoline_mol_s,
                    self.gasoline_k,
                    a.pascal,
                )?,
                gas,
            ],
            part: vec![1.0; a.stages],
            condenser: None,
            reboiler: None,
            coolers: a.coolers.iter().map(|(stage, k)| (stage - 1, *k)).collect(),
            open: vec![(Open::Feed(0), Limit::InVapor(&kinds.middle, a.left))],
        };
        let guess = Start {
            kelvin: vec![self.gasoline_k + WARMER_K[0]; a.stages],
            vapor_mol_s: even(0.7 * vapor, 0.95 * vapor, a.stages).collect(), // numbers: solver
            open: vec![ROUND],
            shares: None,
        };
        let absorber = settle(&column, before.map(|b| &b.absorber), guess)?;

        // The desorber boils until its bottoms hold no more light gas than they may.
        let d = &self.desorber;
        let pascal = vec![d.pascal; d.stages];
        let column = Column {
            oils: self.oils,
            pascal: &pascal,
            feeds: vec![self.feed(
                0,
                &scaled(&drum.liquid_shares, liquid),
                self.drum_k,
                self.drum_pa,
            )?],
            part: vec![1.0; d.stages],
            condenser: None,
            reboiler: Some(Limit::InBottoms(&kinds.light, d.left)),
            coolers: vec![],
            open: vec![],
        };
        let [_, top, bottom] = WARMER_K;
        let guess = Start {
            kelvin: even(self.drum_k + top, self.drum_k + bottom, d.stages).collect(),
            vapor_mol_s: vec![0.4 * liquid; d.stages], // numbers: solver
            open: vec![],
            shares: None,
        };
        let desorber = settle(&column, before.map(|b| &b.desorber), guess)?;

        // The stabilizer, with the reflux that the LPG needs.
        let (b, feed) = (&self.stabilizer, desorber.bottoms());
        let feed_k = self.oils.boils(b.pascal, feed)?.0;
        let pascal = vec![b.pascal; b.stages];
        let boiling = Split {
            kelvin: feed_k,
            vapor: 0.0,
            liquid_shares: scaled(feed, 1.0),
            vapor_shares: scaled(feed, 1.0),
            j_mol: self
                .oils
                .phase(
                    feed_k,
                    b.pascal,
                    feed,
                    forl_unitops::network::hydrocarbons::Side::Liquid,
                )?
                .j_mol,
        };
        let column = Column {
            oils: self.oils,
            pascal: &pascal,
            feeds: vec![Feed::new(b.feed_stage - 1, sum(feed), &boiling)],
            part: vec![1.0; b.stages],
            condenser: Some((Cold::Boiling, 0.5)),
            reboiler: Some(Limit::InBottoms(&kinds.middle, b.left)),
            coolers: vec![],
            open: vec![(Open::Reflux, Limit::InDrawn(&kinds.heavy, b.over))],
        };
        let heavy: f64 = kinds.heavy.iter().map(|i| feed[*i]).sum();
        let [cold, top, bottom] = STABILIZER_K;
        let mut kelvin = vec![cold];
        kelvin.extend(even(top, bottom, b.stages - 1));
        let guess = Start {
            kelvin,
            vapor_mol_s: vec![3.0 * (sum(feed) - heavy); b.stages], // numbers: solver
            open: vec![2.0],
            shares: None,
        };
        let stabilizer = settle(&column, before.map(|b| &b.stabilizer), guess)?;
        Ok(Round {
            returns: absorber.open[0] * raw,
            drum_mol_s: meets,
            drum,
            absorber,
            desorber,
            feed_k,
            stabilizer,
        })
    }

    /// Goes round until the plant repeats itself.
    pub fn run(&self) -> Result<Run, ColumnError> {
        Ok(self.turn(None)?.0)
    }

    /// The same with a second absorber, whose oil hands back what it took.
    pub fn run_washed(&self, wash: &Wash) -> Result<(Run, Settled), ColumnError> {
        let (run, washed) = self.turn(Some(wash))?;
        Ok((run, washed.ok_or(ColumnError::NotSettled)?))
    }

    fn turn(&self, wash: Option<&Wash>) -> Result<(Run, Option<Settled>), ColumnError> {
        if !self.sound() {
            return Err(ColumnError::InvalidOperation);
        }
        let kinds = Kinds::of(self.oils);
        let come = self.gas_mol_s.iter().zip(self.gasoline_mol_s);
        // At first guess the absorber's bottoms hold much gasoline, and what goes round is mostly gasoline.
        let first = |gas: f64, oil: f64| come.clone().map(move |(a, b)| gas * a + oil * b + TRACE);
        // numbers: solver
        let mut from: Vec<f64> = first(0.4, 1.7)
            .chain(first(0.3, 0.0))
            .chain(first(0.001, ROUND))
            .collect();
        if wash.is_some() {
            from.extend(first(0.0, 0.0));
        }
        let all = sum(self.gas_mol_s) + sum(self.gasoline_mol_s);
        let mut mixing = Mixing::default();
        let (mut last, mut washed): (Option<Round>, Option<Settled>) = (None, None);
        for rounds in 1..=ROUNDS {
            let round = self.part(&from, last.as_ref(), &kinds)?;
            if let Some(wash) = wash {
                let gas = &round.absorber;
                let state = [gas.kelvin[0], self.absorber.pascal];
                washed = Some(wash.run(&gas.vapor[0], state, washed.as_ref())?);
            }
            let taken = washed.iter().flat_map(|w| &w.bottoms()[..kinds.many]);
            let finished = round.stabilizer.bottoms();
            let returns = scaled(finished, round.returns);
            let bottoms = round.absorber.bottoms().iter();
            let to = bottoms.chain(&round.desorber.vapor[0]).chain(&returns);
            let to = to.chain(taken);
            let to: Vec<f64> = to.map(|n| n + TRACE).collect();
            let moves = to.iter().zip(&from).map(|(to, from)| (to - from).abs());
            let change = moves.clone().fold(0.0, f64::max) / all;
            let allowed = come.clone().map(|(a, b)| REPEATS * (a + b) + TRACE);
            if moves.zip(allowed.cycle()).all(|(moved, most)| moved < most) {
                let gasoline = finished.iter().zip(&returns).map(|(n, back)| n - back);
                let run = Run {
                    gas: round.absorber.vapor[0].clone(),
                    lpg: round.stabilizer.drawn(),
                    gasoline: gasoline.collect(),
                    returns_mol_s: returns,
                    drum_mol_s: round.drum_mol_s,
                    drum: round.drum,
                    absorber: round.absorber,
                    desorber: round.desorber,
                    feed_k: round.feed_k,
                    stabilizer: round.stabilizer,
                    rounds,
                };
                return Ok((run, washed));
            }
            if !change.is_finite() {
                break;
            }
            from = if change > MIXED_FROM {
                to
            } else {
                let near: Vec<[f64; 2]> = to.iter().map(|n| ASIDE.map(|part| part * n)).collect();
                let mixed = mixing.next(&from, to);
                mixed
                    .iter()
                    .zip(near)
                    .map(|(n, [low, high])| n.clamp(low, high))
                    .collect()
            };
            last = Some(round);
        }
        Err(ColumnError::NotSettled)
    }
}

/// The absorber's gas, washed once more with a heavier oil. `oils` hold the substances of both. Gas and oil come in their own state, temperature in K and
/// pressure in Pa, and `pascal` has one pressure for each stage.
pub fn reabsorb(
    oils: &Hydrocarbons,
    flows: [&[f64]; 2],
    states: [[f64; 2]; 2],
    pascal: &[f64],
) -> Result<Settled, ColumnError> {
    reabsorb_from(None, oils, flows, states, pascal)
}

fn reabsorb_from(
    last: Option<&Settled>,
    oils: &Hydrocarbons,
    [gas, oil]: [&[f64]; 2],
    [gas_state, oil_state]: [[f64; 2]; 2],
    pascal: &[f64],
) -> Result<Settled, ColumnError> {
    let stages = pascal.len();
    let many = oils.kg_mol().len();
    if stages < 2 || gas.len() != many || oil.len() != many {
        return Err(ColumnError::InvalidOperation);
    }
    let feed = |row, moles: &[f64], [kelvin, pascal]: [f64; 2]| -> Result<Feed, ColumnError> {
        Ok(Feed::new(
            row,
            sum(moles),
            &oils.split(kelvin, pascal, moles)?,
        ))
    };
    let column = Column {
        oils,
        pascal,
        feeds: vec![feed(0, oil, oil_state)?, feed(stages - 1, gas, gas_state)?],
        part: vec![1.0; stages],
        condenser: None,
        reboiler: None,
        coolers: vec![],
        open: vec![],
    };
    let guess = Start {
        kelvin: vec![oil_state[0] + 5.0; stages], // numbers: solver
        vapor_mol_s: even(0.8 * sum(gas), sum(gas), stages).collect(), // numbers: solver
        open: vec![],
        shares: None,
    };
    settle(&column, last, guess)
}
