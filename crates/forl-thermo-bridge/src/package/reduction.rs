//! Many narrow cuts of an oil as few components (§55.1).
//!
//! FrankenSim splits at most 64 components, and an oil has 180 cuts. Each cut goes into one lump, the lumps are split, and each cut parts as its lump does.
//! No cut's mass or element is touched on the way, because only a split fraction comes back.

use super::{PhaseWeights, ThermoError, within};
use forl_stream::ComponentIx;
use fs_thermochem::eos::peng_robinson::MAX_PENG_ROBINSON_COMPONENTS_V1;

/// Which lump each cut goes into.
#[derive(Clone, Debug, PartialEq)]
pub struct Reduction {
    /// Of each cut, in the order in which they boil.
    boils_k: Vec<f64>,
    lump_of: Vec<usize>,
    lumps: usize,
}

/// What a lump holds of a stream.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lump {
    pub kg: f64,
    /// The mean of its cuts by weight. `None` when it is empty.
    pub boils_k: Option<f64>,
}

impl Reduction {
    /// The lumps have the numbers from 0 on, and none is left out.
    pub fn new(boils_k: Vec<f64>, lump_of: Vec<usize>) -> Result<Self, ThermoError> {
        let lumps = lump_of.iter().max().map_or(0, |last| last + 1);
        within(
            "components",
            lumps as f64,
            [1.0, MAX_PENG_ROBINSON_COMPONENTS_V1 as f64],
        )?;
        let rises = boils_k.windows(2).all(|two| two[0] < two[1]);
        let ends = [boils_k.first(), boils_k.last()].map(|k| k.is_some_and(|k| k.is_finite()));
        let whole = (0..lumps).all(|lump| lump_of.contains(&lump));
        if boils_k.len() == lump_of.len() && rises && ends == [true; 2] && whole {
            Ok(Self {
                boils_k,
                lump_of,
                lumps,
            })
        } else {
            Err(ThermoError::Malformed("cuts and their lumps"))
        }
    }

    /// The lumps of a stream, from the mass of each cut.
    ///
    /// A lump stands for its cuts by where it boils on average. If the cut that boils there belongs to another lump, then to reduce what has been
    /// reduced gives something else, and nothing that a flash says of the lump holds for its cuts. That is refused with 925.
    pub fn lumps(&self, kg: &[f64]) -> Result<Vec<Lump>, ThermoError> {
        if kg.len() != self.boils_k.len() || !kg.iter().all(|x| x.is_finite() && *x >= 0.0) {
            return Err(ThermoError::Malformed("the masses of the cuts"));
        }
        let mut sums = vec![[0.0; 2]; self.lumps];
        for ((&lump, kg), kelvin) in self.lump_of.iter().zip(kg).zip(&self.boils_k) {
            sums[lump][0] += kg;
            sums[lump][1] += kg * kelvin;
        }
        let each = sums.into_iter().enumerate().map(|(lump, [kg, moment])| {
            if kg == 0.0 {
                return Ok(Lump { kg, boils_k: None });
            }
            let mean = moment / kg;
            if self.lump_of[self.nearest(mean)] != lump {
                return Err(ThermoError::Reduction {
                    lump,
                    boils_k: mean,
                });
            }
            Ok(Lump {
                kg,
                boils_k: Some(mean),
            })
        });
        each.collect()
    }

    /// The cut that boils nearest to a temperature.
    fn nearest(&self, kelvin: f64) -> usize {
        let next = self.boils_k.partition_point(|k| *k < kelvin);
        let last = self.boils_k.len() - 1;
        if next == 0 {
            0
        } else if next > last || kelvin - self.boils_k[next - 1] <= self.boils_k[next] - kelvin {
            next - 1
        } else {
            next
        }
    }

    /// The parts of every cut, from those of the lumps. The lumps have their numbers as slots, and the cuts get `slots`, in order.
    pub fn cuts(
        &self,
        lumps: &PhaseWeights,
        slots: &[ComponentIx],
    ) -> Result<PhaseWeights, ThermoError> {
        if slots.len() != self.lump_of.len() || slots.windows(2).any(|two| two[0] >= two[1]) {
            return Err(ThermoError::Malformed("the slots of the cuts"));
        }
        let of = self.lump_of.iter().map(|&lump| ComponentIx(lump as u32));
        lumps.shared_out(slots.iter().copied().zip(of))
    }
}
