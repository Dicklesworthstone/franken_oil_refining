//! A drum in which a mixture comes to rest and parts into gas and liquid, and the loop that carries its gas back to where it came from (RC-33.45).
//!
//! Gas and liquid leave in equilibrium, by FrankenSim's equation of state through [`forl_unitops::network::hydrocarbons`]. Nothing is fitted. A drum that
//! is too small, liquid that the gas takes along, and water are not in here.
//!
//! `tests/reformer_drum.rs` holds a drum and two recontacting steps behind a reformer against the plant's own analyses of the gas.

pub mod kernel;

use crate::light_column::ColumnError;
use forl_unitops::network::hydrocarbons::{Hydrocarbons, Side};

/// The largest change of a share in the gas from one turn to the next at which the loop has settled.
/// numbers: solver
const SETTLED: f64 = 1e-12;
/// numbers: solver
const TURNS: usize = 1_000;

/// What flows, mol/s of each substance, with its heat above the ideal gases at 25 °C, W.
#[derive(Clone, Debug, PartialEq)]
pub struct Stream {
    pub mol_s: Vec<f64>,
    pub w: f64,
}

/// A mixture at rest at one temperature, K, and one pressure, Pa.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drum {
    pub kelvin: f64,
    pub pascal: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parted {
    /// Nothing flows in a phase that does not exist.
    pub gas: Stream,
    pub liquid: Stream,
    /// Heat and work that the streams take up together on their way into the drum. Negative where a cooler takes more than a compressor gives.
    pub heat_and_work_w: f64,
}

/// A drum whose gas goes back in part, turns into what it came from, and arrives again.
#[derive(Clone, Debug, PartialEq)]
pub struct Loop {
    /// mol/s of each substance that go back.
    pub recycle_mol_s: Vec<f64>,
    /// The rest of the gas.
    pub gas: Stream,
    pub liquid: Stream,
    pub turns: usize,
}

impl Drum {
    /// Streams that meet here, come to rest, and part.
    pub fn part(&self, oils: &Hydrocarbons, streams: &[&Stream]) -> Result<Parted, ColumnError> {
        let mut feed = vec![0.0; oils.kg_mol().len()];
        for stream in streams {
            if stream.mol_s.len() != feed.len() || !stream.w.is_finite() {
                return Err(ColumnError::InvalidOperation);
            }
            for (all, mol_s) in feed.iter_mut().zip(&stream.mol_s) {
                *all += mol_s;
            }
        }
        let [gas, liquid] = self.rest(oils, &feed)?;
        let before: f64 = streams.iter().map(|stream| stream.w).sum();
        Ok(Parted {
            heat_and_work_w: gas.w + liquid.w - before,
            gas,
            liquid,
        })
    }

    /// The drum behind a reactor whose gas goes round. `net` is what the reactors make in one passage and what therefore leaves in the end. As much gas
    /// goes back as carries `carrier_mol_s` of the substance `carrier`.
    pub fn with_recycle(
        &self,
        oils: &Hydrocarbons,
        net: &[f64],
        carrier: usize,
        carrier_mol_s: f64,
    ) -> Result<Loop, ColumnError> {
        let wanted = carrier_mol_s.is_finite() && carrier_mol_s > 0.0;
        if !wanted || net.len() != oils.kg_mol().len() || net.get(carrier).is_none_or(|n| *n <= 0.0)
        {
            return Err(ColumnError::InvalidOperation);
        }
        // To begin with, the carrier alone goes round.
        let mut shares = vec![0.0; net.len()];
        shares[carrier] = 1.0;
        for turns in 1..=TURNS {
            let back = carrier_mol_s / shares[carrier];
            let feed: Vec<f64> = net.iter().zip(&shares).map(|(n, y)| n + back * y).collect();
            let [gas, liquid] = self.rest(oils, &feed)?;
            let all: f64 = gas.mol_s.iter().sum();
            if all <= back {
                return Err(ColumnError::NothingLeft);
            }
            let next: Vec<f64> = gas.mol_s.iter().map(|n| n / all).collect();
            let moves = next.iter().zip(&shares).map(|(a, b)| (a - b).abs());
            let settled = moves.fold(0.0, f64::max) < SETTLED;
            shares = next;
            if settled {
                let left = 1.0 - back / all;
                return Ok(Loop {
                    recycle_mol_s: shares.iter().map(|y| back * y).collect(),
                    gas: Stream {
                        mol_s: gas.mol_s.iter().map(|n| n * left).collect(),
                        w: gas.w * left,
                    },
                    liquid,
                    turns,
                });
            }
        }
        Err(ColumnError::NotSettled)
    }

    /// Gas and liquid of a mixture at rest.
    fn rest(&self, oils: &Hydrocarbons, feed: &[f64]) -> Result<[Stream; 2], ColumnError> {
        let all: f64 = feed.iter().sum();
        if !(all.is_finite() && all > 0.0) || feed.iter().any(|n| *n < 0.0) {
            return Err(ColumnError::InvalidOperation);
        }
        let split = oils.split(self.kelvin, self.pascal, feed)?;
        let stream = |part: f64, shares: &[f64], side| -> Result<Stream, ColumnError> {
            let j_mol = if part <= 0.0 {
                0.0
            } else if part >= 1.0 {
                split.j_mol
            } else {
                oils.phase(self.kelvin, self.pascal, shares, side)?.j_mol
            };
            Ok(Stream {
                mol_s: shares.iter().map(|x| part * all * x).collect(),
                w: part * all * j_mol,
            })
        };
        Ok([
            stream(split.vapor, &split.vapor_shares, Side::Vapor)?,
            stream(1.0 - split.vapor, &split.liquid_shares, Side::Liquid)?,
        ])
    }
}
