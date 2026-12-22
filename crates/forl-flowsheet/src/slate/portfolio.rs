//! Incremental processing value for a finite cargo (§15.8).
//!
//! A site can reroute its existing purchases when accepting a new one. The
//! candidate is compulsory in the second solve and its invoice is excluded.
//! Negative incremental value and physical infeasibility are distinct.

use super::{Limits, Loads, PlanError, Resource, RouteBook, Search, SlatePlan};
use crate::network::{Digest32, Encoder, WorkMeter};
use forl_unitops::slate::CrudeParcel;
use std::collections::BTreeSet;

/// Two distinct physical lots may use the same assay. A lot can appear
/// only once, irrespective of how many pools its route book contains.
#[derive(Clone, Copy)]
pub struct Lot<'a> {
    pub id: Digest32,
    pub parcel: &'a CrudeParcel,
    pub book: &'a RouteBook,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PortfolioError {
    DuplicateLot(Digest32),
    InconsistentPrices,
    MixedEvidence,
    Plan(PlanError),
}

impl From<PlanError> for PortfolioError {
    fn from(e: PlanError) -> Self {
        Self::Plan(e)
    }
}

/// A period has one price edition, physical limit vector and ordered list
/// of committed lots. The period identity binds the processing window and
/// the commercial assumptions, even for an empty base.
pub struct Period<'a> {
    pub edition: Digest32,
    pub prices: Digest32,
    pub limits: Limits,
    pub committed: Vec<Lot<'a>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Increment {
    pub base: SlatePlan,
    pub with: SlatePlan,
    /// Selected value of the candidate routes before the invoice.
    pub candidate_micro_usd: i128,
    /// Contribution lost on previously committed material. Nonnegative
    /// since removing a candidate can only increase available capacity.
    pub displaced_micro_usd: i128,
    pub incremental_micro_usd: i128,
    pub binding: BTreeSet<Resource>,
}

impl Period<'_> {
    fn search<'a>(&'a self, candidate: Option<Lot<'a>>) -> Result<Search<'a>, PortfolioError> {
        let mut ids = BTreeSet::new();
        let mut blocks = Vec::new();
        let mut bytes = Encoder::new();
        bytes.field(self.edition.as_bytes());
        bytes.field(self.prices.as_bytes());
        bytes.field(&(self.committed.len() as u64).to_le_bytes());
        bytes.field(&[u8::from(candidate.is_some())]);
        let committed: &'a [Lot<'a>] = &self.committed;
        for lot in committed.iter().copied().chain(candidate) {
            if !ids.insert(lot.id) {
                return Err(PortfolioError::DuplicateLot(lot.id));
            }
            if lot.book.parcel() != lot.parcel.digest() {
                return Err(PlanError::StaleParcel.into());
            }
            if lot.book.prices() != self.prices {
                return Err(PortfolioError::InconsistentPrices);
            }
            if self
                .committed
                .first()
                .is_some_and(|first| first.parcel.lane() != lot.parcel.lane())
            {
                return Err(PortfolioError::MixedEvidence);
            }
            bytes.field(lot.id.as_bytes());
            bytes.field(lot.book.digest().as_bytes());
            blocks.extend(lot.book.blocks().iter().map(Vec::as_slice));
        }
        Ok(Search {
            digest: Digest32::of("forl.slate.portfolio.v1", &bytes.into_bytes()),
            blocks,
        })
    }

    pub fn solve(
        &self,
        candidate: Option<Lot<'_>>,
        meter: &mut dyn WorkMeter,
    ) -> Result<SlatePlan, PortfolioError> {
        Ok(self.search(candidate)?.solve(&self.limits, meter)?)
    }

    pub fn check(
        &self,
        candidate: Option<Lot<'_>>,
        plan: &SlatePlan,
    ) -> Result<Loads, PortfolioError> {
        Ok(self.search(candidate)?.check(&self.limits, plan)?)
    }

    /// Offer-by-offer re-optimization. The base must itself be feasible.
    /// A stopped or overflowing search never yields a partial valuation.
    pub fn increment(
        &self,
        candidate: Lot<'_>,
        meter: &mut dyn WorkMeter,
    ) -> Result<Increment, PortfolioError> {
        let old = self.search(None)?;
        let joint = self.search(Some(candidate))?;
        let base = old.solve(&self.limits, meter)?;
        old.check(&self.limits, &base)?;
        let with = joint.solve(&self.limits, meter)?;
        let slack = joint.check(&self.limits, &with)?;
        let mut candidate_micro_usd = 0i128;
        for (block, &i) in candidate
            .book
            .blocks()
            .iter()
            .zip(&with.choices[old.blocks.len()..])
        {
            candidate_micro_usd = candidate_micro_usd
                .checked_add(block[i].value_micro_usd)
                .ok_or(PlanError::Overflow)?;
        }
        let incremental_micro_usd = with
            .value_micro_usd
            .checked_sub(base.value_micro_usd)
            .ok_or(PlanError::Overflow)?;
        let displaced_micro_usd = candidate_micro_usd
            .checked_sub(incremental_micro_usd)
            .ok_or(PlanError::Overflow)?;
        if displaced_micro_usd < 0 {
            return Err(PlanError::StalePlan.into());
        }
        let binding = slack
            .into_iter()
            .filter_map(|(row, unused)| {
                (unused == 0
                    && joint
                        .blocks
                        .iter()
                        .copied()
                        .flatten()
                        .any(|r| r.loads.get(&row).is_some_and(|&x| x > 0)))
                .then_some(row)
            })
            .collect();
        Ok(Increment {
            base,
            with,
            candidate_micro_usd,
            displaced_micro_usd,
            incremental_micro_usd,
            binding,
        })
    }
}
