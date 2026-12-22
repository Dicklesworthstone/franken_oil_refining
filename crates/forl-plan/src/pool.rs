//! One homogeneous mixing pool fed on demand from two segregated stocks.
//! During its designated period every channel gets the same composition
//! from the pool. Other components bypass it. Unused source inventory
//! stays segregated. There is no mixed heel or interperiod pool carry.

use crate::production::Compiled;
use crate::{Arithmetic, Digest32, Encoder, ModelError, Problem, Q, Row, Sense, encode_q};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pool {
    pub period: usize,
    pub first: usize,
    pub second: usize,
    /// Limit on the total mass processed by the pool during this period.
    pub capacity: Q,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PoolError {
    InvalidPool,
    InvalidRange,
    InvalidDraw,
    Arithmetic(Arithmetic),
    Model(ModelError),
}

impl From<Arithmetic> for PoolError {
    fn from(e: Arithmetic) -> Self {
        Self::Arithmetic(e)
    }
}

impl Pool {
    fn draws(&self, plant: &Compiled) -> Result<Vec<(usize, usize)>, PoolError> {
        let period = plant
            .blend()
            .periods
            .get(self.period)
            .ok_or(PoolError::InvalidPool)?;
        if self.first == self.second || self.capacity < Q::ZERO || period.flows.is_empty() {
            return Err(PoolError::InvalidPool);
        }
        period
            .flows
            .iter()
            .map(|v| {
                Ok((
                    *v.get(self.first).ok_or(PoolError::InvalidPool)?,
                    *v.get(self.second).ok_or(PoolError::InvalidPool)?,
                ))
            })
            .collect()
    }

    /// A point interval fixes the recipe. For a nonzero interval each
    /// delivery may independently use any ratio in the interval, yielding
    /// an outer relaxation of all common recipes inside it. Zero deliveries
    /// satisfy these rows without assigning an artificial assay.
    pub fn restrict(&self, plant: &Compiled, lo: Q, hi: Q) -> Result<Problem, PoolError> {
        if lo < Q::ZERO || hi > Q::ONE || hi < lo {
            return Err(PoolError::InvalidRange);
        }
        let base = plant.problem();
        let mut rows = base.rows().to_vec();
        let mut total = Vec::new();
        for (channel, (a, b)) in self.draws(plant)?.into_iter().enumerate() {
            total.extend([(a, Q::ONE), (b, Q::ONE)]);
            // a = f(a+b) when fixed. Otherwise lo(a+b) <= a <= hi(a+b).
            if lo == hi || hi < Q::ONE {
                rows.push(Row {
                    name: format!("pool_fraction.max.{channel}"),
                    sense: if lo == hi {
                        Sense::Equal
                    } else {
                        Sense::AtMost
                    },
                    rhs: Q::ZERO,
                    terms: vec![(a, Q::ONE.sub(hi)?), (b, hi.neg()?)],
                });
            }
            if lo != hi && lo > Q::ZERO {
                rows.push(Row {
                    name: format!("pool_fraction.min.{channel}"),
                    sense: Sense::AtMost,
                    rhs: Q::ZERO,
                    terms: vec![(a, lo.sub(Q::ONE)?), (b, lo)],
                });
            }
        }
        rows.push(Row {
            name: "pool_throughput".into(),
            sense: Sense::AtMost,
            terms: total,
            rhs: self.capacity,
        });
        let mut e = Encoder::new();
        e.field(base.digest().as_bytes());
        for i in [self.period, self.first, self.second] {
            e.field(&(i as u64).to_le_bytes());
        }
        for x in [self.capacity, lo, hi] {
            encode_q(&mut e, x);
        }
        let context = Digest32::of("forl.plan.common-pool.v1", &e.into_bytes());
        Problem::new(context, base.variables().to_vec(), rows).map_err(PoolError::Model)
    }

    /// Replay the actual pool flow separately from the generated rows.
    /// The campaign checker still validates all other plant constraints.
    pub fn throughput(&self, plant: &Compiled, f: Q, primal: &[Q]) -> Result<Q, PoolError> {
        if !(Q::ZERO..=Q::ONE).contains(&f) {
            return Err(PoolError::InvalidRange);
        }
        if primal.len() != plant.problem().variables().len() {
            return Err(PoolError::InvalidDraw);
        }
        let mut total = Q::ZERO;
        for (a, b) in self.draws(plant)? {
            let flow = primal[a].add(primal[b])?;
            if primal[a] < Q::ZERO || primal[b] < Q::ZERO || primal[a] != f.mul(flow)? {
                return Err(PoolError::InvalidDraw);
            }
            total = total.add(flow)?;
        }
        if total > self.capacity {
            return Err(PoolError::InvalidDraw);
        }
        Ok(total)
    }
}
