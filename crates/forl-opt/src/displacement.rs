//! Finite-parcel break-even values by paired reoptimization (§15.8, §26.7).
//!
//! The original planning problem must include the commitments, arrival
//! window, physical restrictions and forward netbacks for both alternatives.
//! Only the optional purchase changes. With its invoice removed, its full
//! quantity competes with every other use of the plant, including storage.
//! The two batch proofs price that displacement without selecting a dual.

use crate::check::{self, CheckError};
use crate::lattice::{Projection, ProjectionError, project};
use forl_plan::{Arithmetic, Digest32, ModelError, Problem, Q, WorkMeter};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Freight {
    /// Delivery is already included in the quote.
    Delivered,
    /// Additional cost to deliver the entire parcel.
    Fob(Q),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Offer {
    /// Pure invoice column. Its lower bound is zero, its finite upper
    /// bound buys the whole parcel, and its profit is minus the quoted
    /// price per column unit. Put processing costs on the operating modes.
    pub column: usize,
    /// Delivered pricing units per whole parcel, for example barrels.
    pub quantity: Q,
    /// Both charges here are outside the submitted objective.
    pub freight: Freight,
    /// Additional quality risk cost for the whole parcel.
    pub risk: Q,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Arm { Base, With }

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidPurchase(usize),
    InvalidTerms,
    Model(ModelError),
    Projection(Arm, ProjectionError),
    Check(CheckError),
    Arithmetic(Arithmetic),
    Stale,
    InvalidProof,
}

impl From<Arithmetic> for Error {
    fn from(error: Arithmetic) -> Self { Self::Arithmetic(error) }
}

struct Cases {
    base: Problem,
    with: Problem,
    full: Q,
    invoice: Q,
    fees: Q,
}

impl Offer {
    fn cases(self, original: &Problem) -> Result<Cases, Error> {
        let invalid = Error::InvalidPurchase(self.column);
        let purchase = original.variables().get(self.column).ok_or_else(|| invalid.clone())?;
        let full = purchase.upper.filter(|&v| v > Q::ZERO && purchase.lower == Q::ZERO)
            .ok_or(invalid)?;
        let freight = match self.freight { Freight::Delivered => Q::ZERO, Freight::Fob(q) => q };
        if self.quantity <= Q::ZERO || self.risk < Q::ZERO || freight < Q::ZERO {
            return Err(Error::InvalidTerms);
        }
        let fix = |amount| {
            let mut vars = original.variables().to_vec();
            let v = &mut vars[self.column];
            v.lower = amount;
            v.upper = Some(amount);
            v.profit = Q::ZERO;
            Problem::new(original.context(), vars, original.rows().to_vec()).map_err(Error::Model)
        };
        Ok(Cases {
            base: fix(Q::ZERO)?, with: fix(full)?, full,
            invoice: purchase.profit.mul(full)?.neg()?,
            fees: freight.add(self.risk)?,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Economics {
    incremental: Q,
    p_star: Q,
    quote: Q,
    headroom: Q,
    net_gain: Q,
    relaxation_bounds: [Q; 2],
}

/// Both projections retain their original continuous bounds as diagnostics.
/// Their branch proofs establish exact optima on the declared batch grid.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Valuation {
    original: Digest32,
    offer: Offer,
    base: Projection,
    with: Projection,
    economics: Economics,
}

// Reprice each executed plan on the original model, including its invoice.
// The conditional certificate alone covers a different box and objective.
fn repriced(
    original: &Problem, column: usize, quantity: Q, plan: &Projection,
) -> Result<Q, Error> {
    let c = plan.executed();
    let exact = vec![Q::ZERO; original.rows().len()];
    let slack = check::inspect(original, c.primal(), &exact).map_err(Error::Check)?;
    if slack.as_slice() != c.slack() || c.primal()[column] != quantity {
        return Err(Error::InvalidProof);
    }
    let mut value = Q::ZERO;
    for (var, &x) in original.variables().iter().zip(c.primal()) {
        value = value.add(var.profit.mul(x)?)?;
    }
    Ok(value)
}

impl Cases {
    fn price(
        &self, original: &Problem, offer: Offer, base: &Projection, with: &Projection,
    ) -> Result<Economics, Error> {
        let before = repriced(original, offer.column, Q::ZERO, base)?;
        let after = repriced(original, offer.column, self.full, with)?;
        let a = base.executed();
        let b = with.executed();
        if a.lower() != before || b.lower() != after.add(self.invoice)? {
            return Err(Error::InvalidProof);
        }
        let incremental = b.lower().sub(a.lower())?;
        let per_unit = |delta: Q| delta.sub(self.fees)?.div(offer.quantity);
        let p_star = per_unit(incremental)?;
        let quote = self.invoice.div(offer.quantity)?;
        let headroom = p_star.sub(quote)?;
        let net_gain = after.sub(before)?.sub(self.fees)?;
        if headroom.mul(offer.quantity)? != net_gain {
            return Err(Error::InvalidProof);
        }
        // Cross opposite endpoints. In particular a batch loss in the
        // base arm reduces the lower bound on the incremental value.
        let low = per_unit(b.lower().sub(a.upper().ok_or(Error::InvalidProof)?)?)?;
        let high = per_unit(b.upper().ok_or(Error::InvalidProof)?.sub(a.lower())?)?;
        if low > p_star || high < p_star { return Err(Error::InvalidProof); }
        Ok(Economics {
            incremental, p_star, quote, headroom, net_gain, relaxation_bounds: [low, high],
        })
    }
}

impl Valuation {
    pub fn original(&self) -> Digest32 { self.original }
    pub fn offer(&self) -> Offer { self.offer }
    pub fn base(&self) -> &Projection { &self.base }
    pub fn with(&self) -> &Projection { &self.with }
    /// Whole-parcel change before the invoice and additional fees.
    pub fn incremental(&self) -> Q { self.economics.incremental }
    /// Certified whole-lot break-even per delivered pricing unit.
    pub fn p_star(&self) -> Q { self.economics.p_star }
    pub fn quote(&self) -> Q { self.economics.quote }
    pub fn headroom(&self) -> Q { self.economics.headroom }
    /// Total change at the quoted price, after all fees.
    pub fn net_gain(&self) -> Q { self.economics.net_gain }
    /// Strict comparison against no purchase alone.
    pub fn profitable(&self) -> bool { self.headroom() > Q::ZERO }
    /// Conservative interval using just the feasible plans and LP bounds.
    /// This excludes uncertainty about prices, yields and assay scenarios.
    pub fn relaxation_bounds(&self) -> [Q; 2] { self.economics.relaxation_bounds }

    /// Highest signed price tick strictly beating no purchase and the
    /// strongest competing per-unit headroom by the requested margin.
    pub fn price_to(&self, rival: Q, margin: Q, tick: Q) -> Result<Q, Error> {
        if tick <= Q::ZERO || margin < Q::ZERO { return Err(Error::InvalidTerms); }
        let boundary = self.p_star().sub(rival.max(Q::ZERO))?.sub(margin)?;
        let count = boundary.div(tick)?.ceil().checked_sub(1).ok_or(Arithmetic::Overflow)?;
        Ok(tick.mul(Q::integer(count))?)
    }

    /// Reconstruct both counterfactuals from the supplied inputs. The
    /// original identity also binds the price removed from both objectives.
    /// Verification checks the two complete partitions without re-solving.
    pub fn verify(
        &self, original: &Problem, steps: &[(usize, Q)], offer: Offer, meter: &mut dyn WorkMeter,
    ) -> Result<(), Error> {
        if original.digest() != self.original || self.offer != offer { return Err(Error::Stale); }
        let cases = offer.cases(original)?;
        self.base.verify(&cases.base, steps, meter).map_err(|e| Error::Projection(Arm::Base, e))?;
        self.with.verify(&cases.with, steps, meter).map_err(|e| Error::Projection(Arm::With, e))?;
        if self.economics != cases.price(original, offer, &self.base, &self.with)? {
            return Err(Error::InvalidProof);
        }
        Ok(())
    }
}

/// Solve both complete batch models with a shared work budget and a node
/// limit per arm. Failure in either arm produces no valuation. An infeasible
/// commitment set is distinct from a parcel that cannot be landed or run.
pub fn evaluate(
    original: &Problem, steps: &[(usize, Q)], offer: Offer, node_limit: u64,
    meter: &mut dyn WorkMeter,
) -> Result<Valuation, Error> {
    let cases = offer.cases(original)?;
    let base = project(&cases.base, steps, node_limit, meter)
        .map_err(|e| Error::Projection(Arm::Base, e))?;
    let with = project(&cases.with, steps, node_limit, meter)
        .map_err(|e| Error::Projection(Arm::With, e))?;
    let economics = cases.price(original, offer, &base, &with)?;
    Ok(Valuation { original: original.digest(), offer, base, with, economics })
}
