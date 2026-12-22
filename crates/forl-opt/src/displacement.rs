//! Finite-parcel break-even values by paired reoptimization (§15.8, §26.7).
//!
//! The original planning problem must include the commitments, arrival
//! window, physical restrictions and forward netbacks for both alternatives.
//! Only the optional purchase changes. With its invoice removed, its full
//! quantity competes with every other use of the plant, including storage.
//! The two batch proofs price that displacement without selecting a dual.

use crate::check::{self, Certificate, CheckError};
use crate::lattice::{
    BatchOutcome, Projection, ProjectionError, project, project_bounded, project_bounded_seeded,
};
use forl_plan::landing::{self, Ledger, Schedule};
use forl_plan::{Arithmetic, Digest32, ModelError, Problem, Q, WorkMeter, WorkUnits};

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
pub enum Arm {
    Base,
    With,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidPurchase(usize),
    InvalidTerms,
    Model(ModelError),
    Projection(Arm, ProjectionError),
    Landing(Arm, landing::Error),
    Check(CheckError),
    Arithmetic(Arithmetic),
    Stale,
    InvalidProof,
}

impl From<Arithmetic> for Error {
    fn from(error: Arithmetic) -> Self {
        Self::Arithmetic(error)
    }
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
        let purchase = original
            .variables()
            .get(self.column)
            .ok_or_else(|| invalid.clone())?;
        let full = purchase
            .upper
            .filter(|&v| v > Q::ZERO && purchase.lower == Q::ZERO)
            .ok_or(invalid)?;
        let freight = match self.freight {
            Freight::Delivered => Q::ZERO,
            Freight::Fob(q) => q,
        };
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
            base: fix(Q::ZERO)?,
            with: fix(full)?,
            full,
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
fn repriced(original: &Problem, column: usize, quantity: Q, c: &Certificate) -> Result<Q, Error> {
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
        &self,
        original: &Problem,
        offer: Offer,
        base: &Projection,
        with: &Projection,
    ) -> Result<Economics, Error> {
        let before = repriced(original, offer.column, Q::ZERO, base.executed())?;
        let after = repriced(original, offer.column, self.full, with.executed())?;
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
        if low > p_star || high < p_star {
            return Err(Error::InvalidProof);
        }
        Ok(Economics {
            incremental,
            p_star,
            quote,
            headroom,
            net_gain,
            relaxation_bounds: [low, high],
        })
    }
}

impl Valuation {
    pub fn original(&self) -> Digest32 {
        self.original
    }
    pub fn offer(&self) -> Offer {
        self.offer
    }
    pub fn base(&self) -> &Projection {
        &self.base
    }
    pub fn with(&self) -> &Projection {
        &self.with
    }
    /// Whole-parcel change before the invoice and additional fees.
    pub fn incremental(&self) -> Q {
        self.economics.incremental
    }
    /// Certified whole-lot break-even per delivered pricing unit.
    pub fn p_star(&self) -> Q {
        self.economics.p_star
    }
    pub fn quote(&self) -> Q {
        self.economics.quote
    }
    pub fn headroom(&self) -> Q {
        self.economics.headroom
    }
    /// Total change at the quoted price, after all fees.
    pub fn net_gain(&self) -> Q {
        self.economics.net_gain
    }
    /// Strict comparison against no purchase alone.
    pub fn profitable(&self) -> bool {
        self.headroom() > Q::ZERO
    }
    /// Conservative interval using just the feasible plans and LP bounds.
    /// This excludes uncertainty about prices, yields and assay scenarios.
    pub fn relaxation_bounds(&self) -> [Q; 2] {
        self.economics.relaxation_bounds
    }

    /// Highest signed price tick strictly beating no purchase and the
    /// strongest competing per-unit headroom by the requested margin.
    pub fn price_to(&self, rival: Q, margin: Q, tick: Q) -> Result<Q, Error> {
        if tick <= Q::ZERO || margin < Q::ZERO {
            return Err(Error::InvalidTerms);
        }
        let boundary = self.p_star().sub(rival.max(Q::ZERO))?.sub(margin)?;
        let count = boundary
            .div(tick)?
            .ceil()
            .checked_sub(1)
            .ok_or(Arithmetic::Overflow)?;
        Ok(tick.mul(Q::integer(count))?)
    }

    /// Reconstruct both counterfactuals from the supplied inputs. The
    /// original identity also binds the price removed from both objectives.
    /// Verification checks the two complete partitions without re-solving.
    pub fn verify(
        &self,
        original: &Problem,
        steps: &[(usize, Q)],
        offer: Offer,
        meter: &mut dyn WorkMeter,
    ) -> Result<(), Error> {
        if original.digest() != self.original || self.offer != offer {
            return Err(Error::Stale);
        }
        let cases = offer.cases(original)?;
        self.base
            .verify(&cases.base, steps, meter)
            .map_err(|e| Error::Projection(Arm::Base, e))?;
        self.with
            .verify(&cases.with, steps, meter)
            .map_err(|e| Error::Projection(Arm::With, e))?;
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
    original: &Problem,
    steps: &[(usize, Q)],
    offer: Offer,
    node_limit: u64,
    meter: &mut dyn WorkMeter,
) -> Result<Valuation, Error> {
    let cases = offer.cases(original)?;
    let base = project(&cases.base, steps, node_limit, meter)
        .map_err(|e| Error::Projection(Arm::Base, e))?;
    let with = project(&cases.with, steps, node_limit, meter)
        .map_err(|e| Error::Projection(Arm::With, e))?;
    let economics = cases.price(original, offer, &base, &with)?;
    Ok(Valuation {
        original: original.digest(),
        offer,
        base,
        with,
        economics,
    })
}

/// A bounded comparison of the best attainable plans, not just the two
/// current incumbents. Equal endpoints give a certified point value.
#[derive(Clone, Debug, Eq, PartialEq)]
struct BoundedEconomics {
    incremental: [Q; 2],
    p_star: [Q; 2],
    quote: Q,
    headroom: [Q; 2],
    net_gain: [Q; 2],
    witness_gain: Q,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PurchaseVerdict {
    /// Every value allowed by the optimization bounds beats no purchase.
    Profitable,
    /// No value allowed by the optimization bounds beats no purchase.
    NotProfitable,
    /// More search is needed to establish whether the purchase improves value.
    Unresolved,
}

/// Retains executable counterfactuals even when a node cap leaves either
/// optimum unresolved. The intervals describe solver uncertainty on the
/// supplied model; they do not cover market, assay or calibration uncertainty.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundedValuation {
    original: Digest32,
    offer: Offer,
    base: BatchOutcome,
    with: BatchOutcome,
    economics: BoundedEconomics,
}

impl Cases {
    fn price_bounds(
        &self,
        original: &Problem,
        offer: Offer,
        base: &BatchOutcome,
        with: &BatchOutcome,
    ) -> Result<BoundedEconomics, Error> {
        let before = repriced(original, offer.column, Q::ZERO, base.executed())?;
        let after = repriced(original, offer.column, self.full, with.executed())?;
        let a = base.executed().lower();
        let b = with.executed().lower();
        if a != before || b != after.add(self.invoice)? || base.upper() < a || with.upper() < b {
            return Err(Error::InvalidProof);
        }
        // The opposite arm's UPPER bound is essential. Subtracting two
        // feasible incumbent values need not bound the incremental optimum.
        let incremental = [b.sub(base.upper())?, with.upper().sub(a)?];
        let per_unit = |value: Q| value.sub(self.fees)?.div(offer.quantity);
        let p_star = [per_unit(incremental[0])?, per_unit(incremental[1])?];
        let quote = self.invoice.div(offer.quantity)?;
        let headroom = [p_star[0].sub(quote)?, p_star[1].sub(quote)?];
        let net_gain = [
            incremental[0].sub(self.fees)?.sub(self.invoice)?,
            incremental[1].sub(self.fees)?.sub(self.invoice)?,
        ];
        let witness_gain = after.sub(before)?.sub(self.fees)?;
        if headroom[0].mul(offer.quantity)? != net_gain[0]
            || headroom[1].mul(offer.quantity)? != net_gain[1]
            || net_gain[0] > witness_gain
            || witness_gain > net_gain[1]
        {
            return Err(Error::InvalidProof);
        }
        Ok(BoundedEconomics {
            incremental,
            p_star,
            quote,
            headroom,
            net_gain,
            witness_gain,
        })
    }
}

impl BoundedValuation {
    pub fn original(&self) -> Digest32 {
        self.original
    }
    pub fn offer(&self) -> Offer {
        self.offer
    }
    pub fn base(&self) -> &BatchOutcome {
        &self.base
    }
    pub fn with(&self) -> &BatchOutcome {
        &self.with
    }
    /// Whole-parcel optimal value change before invoice and additional fees.
    pub fn incremental_bounds(&self) -> [Q; 2] {
        self.economics.incremental
    }
    pub fn p_star_bounds(&self) -> [Q; 2] {
        self.economics.p_star
    }
    pub fn exact_p_star(&self) -> Option<Q> {
        let [low, high] = self.p_star_bounds();
        (low == high).then_some(low)
    }
    pub fn quote(&self) -> Q {
        self.economics.quote
    }
    pub fn headroom_bounds(&self) -> [Q; 2] {
        self.economics.headroom
    }
    pub fn net_gain_bounds(&self) -> [Q; 2] {
        self.economics.net_gain
    }
    /// Difference between the two returned dispatches after all fees.
    /// This is not a bound on the difference between the two optima.
    pub fn witness_gain(&self) -> Q {
        self.economics.witness_gain
    }

    pub fn verdict(&self) -> PurchaseVerdict {
        let [low, high] = self.headroom_bounds();
        if low > Q::ZERO {
            PurchaseVerdict::Profitable
        } else if high <= Q::ZERO {
            PurchaseVerdict::NotProfitable
        } else {
            PurchaseVerdict::Unresolved
        }
    }

    /// Highest signed tick certified to beat no purchase and the supplied
    /// rival headroom by the requested margin. The rival must be an exact
    /// value or a certified UPPER bound, never an incumbent estimate.
    /// Use the LOWER break-even endpoint even for an unresolved quote.
    pub fn price_to(&self, rival: Q, margin: Q, tick: Q) -> Result<Q, Error> {
        if tick <= Q::ZERO || margin < Q::ZERO {
            return Err(Error::InvalidTerms);
        }
        let boundary = self.p_star_bounds()[0]
            .sub(rival.max(Q::ZERO))?
            .sub(margin)?;
        let count = boundary
            .div(tick)?
            .ceil()
            .checked_sub(1)
            .ok_or(Arithmetic::Overflow)?;
        Ok(tick.mul(Q::integer(count))?)
    }

    /// Recheck both original-unit witnesses, their batch membership and
    /// the applicable proofs before reconstructing every interval endpoint.
    pub fn verify(
        &self,
        original: &Problem,
        steps: &[(usize, Q)],
        offer: Offer,
        meter: &mut dyn WorkMeter,
    ) -> Result<(), Error> {
        if original.digest() != self.original || self.offer != offer {
            return Err(Error::Stale);
        }
        let cases = offer.cases(original)?;
        self.base
            .verify(&cases.base, steps, meter)
            .map_err(|e| Error::Projection(Arm::Base, e))?;
        self.with
            .verify(&cases.with, steps, meter)
            .map_err(|e| Error::Projection(Arm::With, e))?;
        if self.economics != cases.price_bounds(original, offer, &self.base, &self.with)? {
            return Err(Error::InvalidProof);
        }
        Ok(())
    }

    /// Replay both dispatches through the actual landing and production
    /// accounts, in [without purchase, with purchase] order. Only a cargo
    /// invoice column can be valued here; a processing or unloading column
    /// is not a purchase even when its bounds happen to be zero and one.
    ///
    /// Ledgers include the original invoices and slot charges. External
    /// freight and risk remain valuation adjustments, deducted exactly once
    /// when reconciling their contribution difference to `witness_gain()`.
    /// This verifies execution of the returned plans, not their optimality.
    pub fn replay_landing(
        &self,
        schedule: &Schedule,
        meter: &mut dyn WorkMeter,
    ) -> Result<[Ledger; 2], Error> {
        if !schedule.purchases().contains(&self.offer.column) {
            return Err(Error::InvalidPurchase(self.offer.column));
        }
        self.verify(schedule.problem(), schedule.steps(), self.offer, meter)?;
        let replay = |arm, primal: &[Q], meter: &mut dyn WorkMeter| {
            meter
                .charge(WorkUnits(1))
                .map_err(|stop| Error::Projection(arm, ProjectionError::Stopped(stop)))?;
            schedule
                .replay(primal)
                .map_err(|error| Error::Landing(arm, error))
        };
        let base = replay(Arm::Base, self.base.executed().primal(), meter)?;
        let with = replay(Arm::With, self.with.executed().primal(), meter)?;
        // Verification above binds the quote and fees to the original model.
        // Add back only this optional invoice. Committed cargo invoices and
        // any unloading charges remain in both conditional objectives.
        let invoice = self.quote().mul(self.offer.quantity)?;
        let freight = match self.offer.freight {
            Freight::Delivered => Q::ZERO,
            Freight::Fob(q) => q,
        };
        let fees = freight.add(self.offer.risk)?;
        if base.contribution != self.base.executed().lower()
            || with.contribution.add(invoice)? != self.with.executed().lower()
            || with.contribution.sub(base.contribution)?.sub(fees)? != self.witness_gain()
        {
            return Err(Error::InvalidProof);
        }
        Ok([base, with])
    }
}

/// Use a shared work budget and a node limit per counterfactual. A node
/// cap with an executable incumbent yields a conservative price interval;
/// an arm without a checked feasible plan still prevents a valuation.
pub fn evaluate_bounded(
    original: &Problem,
    steps: &[(usize, Q)],
    offer: Offer,
    node_limit: u64,
    meter: &mut dyn WorkMeter,
) -> Result<BoundedValuation, Error> {
    let cases = offer.cases(original)?;
    let base = project_bounded(&cases.base, steps, node_limit, meter)
        .map_err(|e| Error::Projection(Arm::Base, e))?;
    let with = project_bounded(&cases.with, steps, node_limit, meter)
        .map_err(|e| Error::Projection(Arm::With, e))?;
    let economics = cases.price_bounds(original, offer, &base, &with)?;
    Ok(BoundedValuation {
        original: original.digest(),
        offer,
        base,
        with,
        economics,
    })
}

/// Revalue a pair of executable dispatches while searching for improvements.
/// Incumbents are in [without purchase, with purchase] order, in the original
/// column roster and units. Each is checked against its freshly fixed arm,
/// including the zero or whole-cargo purchase, current rows and batch grid.
///
/// Only the optional invoice is removed from both conditional objectives.
/// Prior prices, objectives and bounds are never inherited. The returned
/// interval still crosses each arm's feasible value with the other arm's
/// certified upper bound; the difference of incumbents is only a witness.
///
/// Zero and one request a certified root solve per arm; both report one
/// visited node. Cancellation, exhausted work or either invalid incumbent
/// prevents a valuation, even when the other arm has a usable plan.
pub fn evaluate_bounded_seeded(
    original: &Problem,
    steps: &[(usize, Q)],
    offer: Offer,
    incumbents: [&[Q]; 2],
    node_limit: u64,
    meter: &mut dyn WorkMeter,
) -> Result<BoundedValuation, Error> {
    let cases = offer.cases(original)?;
    let base = project_bounded_seeded(&cases.base, steps, incumbents[0], node_limit, meter)
        .map_err(|e| Error::Projection(Arm::Base, e))?;
    let with = project_bounded_seeded(&cases.with, steps, incumbents[1], node_limit, meter)
        .map_err(|e| Error::Projection(Arm::With, e))?;
    let economics = cases.price_bounds(original, offer, &base, &with)?;
    Ok(BoundedValuation {
        original: original.digest(),
        offer,
        base,
        with,
        economics,
    })
}
