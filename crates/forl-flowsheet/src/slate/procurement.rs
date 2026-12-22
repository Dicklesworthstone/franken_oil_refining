//! Finite cargo bids over a sequence of independent processing periods.
//!
//! Commitments are fixed to their periods, with full routing recourse. A new
//! cargo must be processed in exactly one eligible period. The caller models
//! storage and receiving, supplying the actual admission receipt and only
//! periods reachable from that path. No implicit inventory transfer, borrowing
//! of capacity, disposal, or interpolation across periods is assumed.
//!
//! The result is exact on supplied microUSD route objectives. It provides
//! neither a continuous solver certificate nor a validated crude valuation.

use super::bid::{Bid, BidError, Ranking, Terms, price, rank};
use super::netback::Netbacks;
use super::portfolio::{Increment, Lot, Period, PortfolioError};
use super::{Limits, PlanError, RouteBook, SlatePlan};
use crate::network::{Digest32, WorkMeter};
use forl_unitops::slate::CrudeParcel;
use std::collections::BTreeSet;

#[derive(Clone)]
pub struct Slot<'a> {
    pub netbacks: &'a Netbacks,
    pub limits: Limits,
    pub committed: Vec<Lot<'a>>,
}

impl<'a> Slot<'a> {
    fn period(&self) -> Period<'a> {
        Period {
            edition: self.netbacks.digest(),
            prices: self.netbacks.digest(),
            limits: self.limits.clone(),
            committed: self.committed.clone(),
        }
    }
}

#[derive(Clone)]
pub struct Cargo<'a> {
    pub id: Digest32,
    pub parcel: &'a CrudeParcel,
    /// A failed compatibility or tank reachability screen has no receipt.
    pub admission: Option<Digest32>,
    pub terms: Terms,
    /// One entry per period. None means the lot cannot be run then.
    pub books: Vec<Option<&'a RouteBook>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Exclusion {
    Receiving,
    Unavailable,
    Capacity,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Alternative {
    pub id: Digest32,
    pub admission: Digest32,
    pub period: usize,
    pub change: Increment,
    pub with_micro_usd: i128,
    pub bid: Bid,
    /// Eligible periods in which no joint processing plan exists.
    pub blocked: Vec<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Decision {
    pub base: Vec<SlatePlan>,
    pub base_micro_usd: i128,
    /// Feasible offers only. Ranking indices address this vector.
    pub alternatives: Vec<Alternative>,
    pub excluded: Vec<(Digest32, Exclusion)>,
    pub ranking: Ranking,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProcurementError {
    InvalidWindow,
    MissingReceipt,
    DuplicateLot(Digest32),
    Portfolio(PortfolioError),
    Bid(BidError),
    Overflow,
}

impl From<PortfolioError> for ProcurementError {
    fn from(error: PortfolioError) -> Self {
        Self::Portfolio(error)
    }
}

/// Compare every admitted lot with buying nothing. A blocked slot is a
/// physical result. Other solver failures abort the entire comparison, so
/// an unfinished competitor can never promote an already evaluated offer.
pub fn evaluate(
    slots: &[Slot<'_>],
    offers: &[Cargo<'_>],
    meter: &mut dyn WorkMeter,
) -> Result<Decision, ProcurementError> {
    use ProcurementError::*;
    let first = slots.first().ok_or(InvalidWindow)?;
    let decision_time = first.netbacks.window().as_of;
    let mut next = first.netbacks.window().start;
    let mut ids = BTreeSet::new();
    let mut base = Vec::with_capacity(slots.len());
    let mut base_micro_usd = 0i128;
    for slot in slots {
        let window = slot.netbacks.window();
        if slot.limits.site != first.limits.site
            || window.as_of != decision_time
            || window.start != next
        {
            return Err(InvalidWindow);
        }
        next = window.end;
        for lot in &slot.committed {
            if !ids.insert(lot.id) {
                return Err(DuplicateLot(lot.id));
            }
        }
        let period = slot.period();
        let plan = period.solve(None, meter)?;
        period.check(None, &plan)?;
        base_micro_usd = base_micro_usd
            .checked_add(plan.value_micro_usd)
            .ok_or(Overflow)?;
        base.push(plan);
    }
    let mut alternatives = Vec::new();
    let mut excluded = Vec::new();
    for offer in offers {
        if !ids.insert(offer.id) {
            return Err(DuplicateLot(offer.id));
        }
        if offer.books.len() != slots.len() {
            return Err(InvalidWindow);
        }
        let Some(admission) = offer.admission else {
            excluded.push((offer.id, Exclusion::Receiving));
            continue;
        };
        if admission == Digest32::from_bytes([0; 32]) {
            return Err(MissingReceipt);
        }
        let mut best: Option<(usize, Increment)> = None;
        let mut blocked = Vec::new();
        for (i, (slot, book)) in slots.iter().zip(&offer.books).enumerate() {
            let Some(book) = *book else { continue };
            let lot = Lot {
                id: offer.id,
                parcel: offer.parcel,
                book,
            };
            let change = match slot.period().increment(lot, meter) {
                Ok(value) => value,
                Err(PortfolioError::Plan(PlanError::NoFeasible)) => {
                    // The identical committed base has already been solved.
                    blocked.push(i);
                    continue;
                }
                Err(other) => return Err(other.into()),
            };
            if change.base != base[i] {
                return Err(Portfolio(PortfolioError::Plan(PlanError::StalePlan)));
            }
            if best
                .as_ref()
                .is_none_or(|(_, prior)| change.incremental_micro_usd > prior.incremental_micro_usd)
            {
                best = Some((i, change));
            }
        }
        let Some((period, change)) = best else {
            let reason = if blocked.is_empty() {
                Exclusion::Unavailable
            } else {
                Exclusion::Capacity
            };
            excluded.push((offer.id, reason));
            continue;
        };
        let with_micro_usd = base_micro_usd
            .checked_add(change.incremental_micro_usd)
            .ok_or(Overflow)?;
        let bid = price(base_micro_usd, with_micro_usd, offer.terms).map_err(Bid)?;
        alternatives.push(Alternative {
            id: offer.id,
            admission,
            period,
            change,
            with_micro_usd,
            bid,
            blocked,
        });
    }
    let bids: Vec<_> = alternatives.iter().map(|row| row.bid).collect();
    let ranking = rank(&bids).map_err(Bid)?;
    Ok(Decision {
        base,
        base_micro_usd,
        alternatives,
        excluded,
        ranking,
    })
}
