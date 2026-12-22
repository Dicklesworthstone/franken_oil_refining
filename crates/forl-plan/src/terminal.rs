//! Terminal inventory reconciliation (§26.2, §37.3). The close is a
//! separate evaluator receipt. A solver objective or shadow price cannot
//! serve as that receipt. Money is kept exact through the comparison.

use crate::blend::{Allocation, Blend, BlendError, Period};
use crate::landing::{Schedule, Supply, Tank};
use crate::production::{Campaign, CampaignError};
use crate::{Arithmetic, Digest32, ModelError, Problem, Q};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct MarkLine {
    pub quantity: Q,
    /// Whole-stock value, including conversion, transport or disposal.
    pub value: Q,
}

#[derive(Clone, Debug)]
pub struct CloseMarkRef {
    /// Evaluator's disposition, curve edition and admission evidence.
    pub receipt: Digest32,
    pub problem: Digest32,
    /// Exactly one entry per named component, including empty stocks.
    pub stocks: BTreeMap<String, MarkLine>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BridgeError {
    UndeclaredTolerance,
    NegativeTolerance,
    WrongProblem,
    InvalidPrimal,
    WrongStocks,
    WrongQuantity(usize),
    IncorrectContinuation(usize),
    ExtraReceipts,
    InvalidHorizon,
    HorizonDrift(Q),
    Arithmetic(Arithmetic),
    Blend(BlendError),
    Campaign(CampaignError),
    Landing(crate::landing::Error),
}

impl From<Arithmetic> for BridgeError {
    fn from(value: Arithmetic) -> Self {
        Self::Arithmetic(value)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Policy {
    tolerance: Q,
    horizon: Q,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StockValue {
    pub stock: String,
    pub quantity: Q,
    pub planning: Q,
    pub close: Option<Q>,
    /// Planning value less the independent mark, signed.
    pub mismatch: Option<Q>,
}

#[derive(Clone, Debug)]
pub struct TerminalBridge {
    policy: Policy,
    problem: Digest32,
    evaluator: Option<Digest32>,
    lines: Vec<StockValue>,
    planning: Q,
    mismatch: Option<Q>,
    carry: Blend,
}

/// The raw-inventory dimension of a landing plan's close. Product stocks
/// retain their separate bridge: raw feed units must never be blended with
/// product mass units merely to assemble a valuation report.
#[derive(Clone, Debug)]
pub struct RawTerminalBridge {
    policy: Policy,
    problem: Digest32,
    evaluator: Option<Digest32>,
    lines: Vec<StockValue>,
    planning: Q,
    mismatch: Option<Q>,
    tanks: Vec<Tank>,
    at: crate::scenario::SimTimeNs,
}

/// Both inventory dimensions of one independently replayed landing witness.
/// Quantities retain their product-mass or raw-feed units; only their money
/// values are combined. Either missing mark withholds the whole close.
#[derive(Clone, Debug)]
pub struct LandingTerminalBridge {
    products: TerminalBridge,
    raw: RawTerminalBridge,
    planning: Q,
    mismatch: Option<Q>,
}

fn checked_value(p: &Problem, digest: Digest32, x: &[Q]) -> Result<Q, BridgeError> {
    if digest != p.digest() {
        return Err(BridgeError::WrongProblem);
    }
    p.feasible_value(x).map_err(|e| match e {
        ModelError::Arithmetic(error) => BridgeError::Arithmetic(error),
        _ => BridgeError::InvalidPrimal,
    })
}

fn within(delta: Q, tolerance: Q) -> bool {
    // Avoid negating a possible i128::MIN mismatch.
    delta <= tolerance && tolerance.neg().is_ok_and(|lower| delta >= lower)
}

impl Policy {
    /// Declare absolute money tolerances before solving. Zero is exact.
    pub fn declare(bridge: Option<Q>, horizon: Option<Q>) -> Result<Self, BridgeError> {
        let (Some(tolerance), Some(horizon)) = (bridge, horizon) else {
            return Err(BridgeError::UndeclaredTolerance);
        };
        if tolerance < Q::ZERO || horizon < Q::ZERO {
            return Err(BridgeError::NegativeTolerance);
        }
        Ok(Self { tolerance, horizon })
    }

    pub fn blend(
        self,
        input: &Blend,
        digest: Digest32,
        x: &[Q],
        close: Option<&CloseMarkRef>,
    ) -> Result<TerminalBridge, BridgeError> {
        let model = input.compile().map_err(BridgeError::Blend)?;
        checked_value(&model.problem, digest, x)?;
        self.reconcile(input, &model, digest, x, close)
    }

    pub fn campaign(
        self,
        input: &Campaign,
        digest: Digest32,
        x: &[Q],
        close: Option<&CloseMarkRef>,
    ) -> Result<TerminalBridge, BridgeError> {
        let model = input.compile().map_err(BridgeError::Campaign)?;
        checked_value(model.problem(), digest, x)?;
        self.reconcile(&input.blend, model.blend(), digest, x, close)
    }

    /// Close product and raw stocks against separate evaluator mark maps.
    /// Both maps bind the complete landing problem and the exact witness,
    /// including every empty stock. Invoices, fees and completed sales are
    /// already in the operating ledger and are not terminal stock values.
    pub fn landing(
        self,
        input: &Schedule,
        digest: Digest32,
        x: &[Q],
        products: Option<&CloseMarkRef>,
        raw: Option<&CloseMarkRef>,
    ) -> Result<LandingTerminalBridge, BridgeError> {
        // This checks the complete physical ledger, batch grid, and raw
        // continuation before product indices from the retained compiler
        // are used. A feasible continuous relaxation is not an execution.
        let raw = self.landing_raw(input, digest, x, raw)?;
        let products = self.reconcile(
            &input.campaign().blend,
            input.plant().blend(),
            digest,
            x,
            products,
        )?;
        let planning = products.planning().add(raw.planning())?;
        let mismatch = match (products.mismatch(), raw.mismatch()) {
            (Some(product), Some(raw)) => Some(product.add(raw)?),
            _ => None,
        };
        Ok(LandingTerminalBridge {
            products,
            raw,
            planning,
            mismatch,
        })
    }

    /// Independently replay the landing witness before comparing its raw
    /// continuation with the evaluator's marks. The mark must name every
    /// raw tank (`raw.0`, `raw.1`, ...) and exactly the retained quantities.
    /// It qualifies only this raw-inventory dimension, not product stocks.
    pub fn landing_raw(
        self,
        input: &Schedule,
        digest: Digest32,
        x: &[Q],
        close: Option<&CloseMarkRef>,
    ) -> Result<RawTerminalBridge, BridgeError> {
        if digest != input.problem().digest() {
            return Err(BridgeError::WrongProblem);
        }
        let replay = input.replay(x).map_err(BridgeError::Landing)?;
        let mut lines = replay.raw_terminal;
        let mut difference = Q::ZERO;
        if let Some(mark) = close {
            if mark.problem != digest {
                return Err(BridgeError::WrongProblem);
            }
            if mark.stocks.len() != lines.len() {
                return Err(BridgeError::WrongStocks);
            }
            for (i, line) in lines.iter_mut().enumerate() {
                let m = mark
                    .stocks
                    .get(&line.stock)
                    .ok_or(BridgeError::WrongStocks)?;
                if m.quantity != line.quantity {
                    return Err(BridgeError::WrongQuantity(i));
                }
                let delta = line.planning.sub(m.value)?;
                difference = difference.add(delta)?;
                line.close = Some(m.value);
                line.mismatch = Some(delta);
            }
        }
        Ok(RawTerminalBridge {
            policy: self,
            problem: digest,
            evaluator: close.map(|m| m.receipt),
            planning: replay.raw_terminal_value,
            mismatch: close.map(|_| difference),
            lines,
            tanks: input.tanks().to_vec(),
            at: input.closing_at(),
        })
    }

    // Only fresh compiler indices reach this function. A public Allocation
    // can be modified by downstream consumers and is never accepted as input.
    fn reconcile(
        self,
        input: &Blend,
        model: &Allocation,
        problem: Digest32,
        x: &[Q],
        close: Option<&CloseMarkRef>,
    ) -> Result<TerminalBridge, BridgeError> {
        if let Some(mark) = close {
            if mark.problem != problem {
                return Err(BridgeError::WrongProblem);
            }
            if mark.stocks.len() != input.components.len() {
                return Err(BridgeError::WrongStocks);
            }
        }
        let last = model.periods.last().ok_or(BridgeError::InvalidPrimal)?;
        let mut carry = Blend {
            context: problem,
            qualities: input.qualities.clone(),
            components: input.components.clone(),
            periods: vec![],
        };
        let mut lines = Vec::with_capacity(carry.components.len());
        let mut total = Q::ZERO;
        let mut difference = Q::ZERO;
        for (i, c) in carry.components.iter_mut().enumerate() {
            let quantity = x[last.stock[i]];
            let mut remaining = quantity;
            let mut planning = Q::ZERO;
            let mut credited = Q::ZERO;
            for (outlet, &j) in c.terminal.iter().zip(&model.terminal[i]) {
                let used = remaining.min(outlet.capacity);
                planning = planning.add(used.mul(outlet.netback)?)?;
                remaining = remaining.sub(used)?;
                credited = credited.add(x[j].mul(outlet.netback)?)?;
            }
            // Equal-price tiers can be split in different ways.
            if remaining != Q::ZERO || planning != credited {
                return Err(BridgeError::IncorrectContinuation(i));
            }
            let mut line = StockValue {
                stock: c.name.clone(),
                quantity,
                planning,
                close: None,
                mismatch: None,
            };
            if let Some(mark) = close {
                let m = mark.stocks.get(&c.name).ok_or(BridgeError::WrongStocks)?;
                if m.quantity != quantity {
                    return Err(BridgeError::WrongQuantity(i));
                }
                let delta = planning.sub(m.value)?;
                difference = difference.add(delta)?;
                line.close = Some(m.value);
                line.mismatch = Some(delta);
            }
            lines.push(line);
            total = total.add(planning)?;
            c.opening = quantity;
            c.terminal.clear();
        }
        Ok(TerminalBridge {
            policy: self,
            problem,
            evaluator: close.map(|m| m.receipt),
            lines,
            planning: total,
            mismatch: close.map(|_| difference),
            carry,
        })
    }
}

impl TerminalBridge {
    pub fn problem(&self) -> Digest32 {
        self.problem
    }
    pub fn evaluator(&self) -> Option<Digest32> {
        self.evaluator
    }
    pub fn tolerance(&self) -> Q {
        self.policy.tolerance
    }
    pub fn horizon_tolerance(&self) -> Q {
        self.policy.horizon
    }
    pub fn lines(&self) -> &[StockValue] {
        &self.lines
    }
    pub fn planning(&self) -> Q {
        self.planning
    }
    pub fn mismatch(&self) -> Option<Q> {
        self.mismatch
    }

    /// Missing marks, offsetting outliers and accumulated drift all
    /// withhold qualification. The signed discrepancies remain reportable.
    /// Returns the applicable arena code. The arena raises the refusal.
    pub fn refusal_code(&self) -> Option<u16> {
        let valid = |v: Option<Q>| v.is_some_and(|d| within(d, self.policy.tolerance));
        (!valid(self.mismatch) || self.lines.iter().any(|s| !valid(s.mismatch))).then_some(716)
    }

    /// Hold all previous actions fixed and replace the terminal credit
    /// with one period of physical sales. No fresh material or residual
    /// credit can subsidize this comparison. All stocks must run out.
    pub fn extension(&self, period: &Period) -> Result<Problem, BridgeError> {
        if period.receipts.iter().any(|&v| v != Q::ZERO) {
            return Err(BridgeError::ExtraReceipts);
        }
        let mut input = self.carry.clone();
        input.periods.push(period.clone());
        Ok(input.compile().map_err(BridgeError::Blend)?.problem)
    }

    /// Compare the value of the supplied feasible continuation. Optimality
    /// of that continuation, when claimed, requires its own LP certificate.
    pub fn check_extension(
        &self,
        period: &Period,
        digest: Digest32,
        x: &[Q],
    ) -> Result<Q, BridgeError> {
        let value = checked_value(&self.extension(period)?, digest, x)?;
        let drift = value.sub(self.planning)?;
        if !within(drift, self.policy.horizon) {
            return Err(BridgeError::HorizonDrift(drift));
        }
        Ok(drift)
    }
}

impl RawTerminalBridge {
    pub fn problem(&self) -> Digest32 {
        self.problem
    }
    pub fn evaluator(&self) -> Option<Digest32> {
        self.evaluator
    }
    pub fn tolerance(&self) -> Q {
        self.policy.tolerance
    }
    pub fn horizon_tolerance(&self) -> Q {
        self.policy.horizon
    }
    pub fn lines(&self) -> &[StockValue] {
        &self.lines
    }
    pub fn planning(&self) -> Q {
        self.planning
    }
    pub fn mismatch(&self) -> Option<Q> {
        self.mismatch
    }

    /// Missing evidence, an individual outlier or aggregate drift withholds
    /// this dimension even when discrepancies in other tanks cancel it.
    pub fn refusal_code(&self) -> Option<u16> {
        let valid = |v: Option<Q>| v.is_some_and(|d| within(d, self.policy.tolerance));
        (!valid(self.mismatch) || self.lines.iter().any(|s| !valid(s.mismatch))).then_some(716)
    }

    /// Build an actual follow-on campaign consuming only the retained raw
    /// stocks. Sources, tanks and batch sizes remain the same; no cargo,
    /// opening product, additional receipt or residual terminal credit may
    /// subsidize the horizon comparison. All raw and product tanks run empty.
    pub fn extension(&self, input: &Supply, campaign: &Campaign) -> Result<Schedule, BridgeError> {
        if !input.cargoes.is_empty()
            || campaign
                .blend
                .components
                .iter()
                .any(|c| c.opening != Q::ZERO || !c.terminal.is_empty())
            || campaign
                .blend
                .periods
                .iter()
                .any(|p| p.receipts.iter().any(|&q| q != Q::ZERO))
        {
            return Err(BridgeError::ExtraReceipts);
        }
        if input.slots.first().is_none_or(|slot| slot.at <= self.at) {
            return Err(BridgeError::InvalidHorizon);
        }
        if input.tanks.len() != self.tanks.len() {
            return Err(BridgeError::WrongStocks);
        }
        for (i, (next, old)) in input.tanks.iter().zip(&self.tanks).enumerate() {
            if next.source != old.source || next.capacity != old.capacity || next.step != old.step {
                return Err(BridgeError::WrongStocks);
            }
            if next.opening != self.lines[i].quantity {
                return Err(BridgeError::WrongQuantity(i));
            }
        }
        input.compile(campaign).map_err(BridgeError::Landing)
    }

    /// Recheck the complete follow-on physical and cash ledger. Its
    /// optimality, when claimed, needs its own numerical certificate.
    pub fn check_extension(
        &self,
        input: &Supply,
        campaign: &Campaign,
        digest: Digest32,
        x: &[Q],
    ) -> Result<Q, BridgeError> {
        let schedule = self.extension(input, campaign)?;
        if digest != schedule.problem().digest() {
            return Err(BridgeError::WrongProblem);
        }
        let replay = schedule.replay(x).map_err(BridgeError::Landing)?;
        let drift = replay.contribution.sub(self.planning)?;
        if !within(drift, self.policy.horizon) {
            return Err(BridgeError::HorizonDrift(drift));
        }
        Ok(drift)
    }
}

impl LandingTerminalBridge {
    pub fn problem(&self) -> Digest32 {
        self.products.problem()
    }
    pub fn products(&self) -> &TerminalBridge {
        &self.products
    }
    pub fn raw(&self) -> &RawTerminalBridge {
        &self.raw
    }
    pub fn tolerance(&self) -> Q {
        self.products.tolerance()
    }
    pub fn horizon_tolerance(&self) -> Q {
        self.products.horizon_tolerance()
    }
    pub fn planning(&self) -> Q {
        self.planning
    }
    pub fn mismatch(&self) -> Option<Q> {
        self.mismatch
    }

    /// Every stock, each inventory dimension and the total money discrepancy
    /// must pass. Opposite raw and product errors cannot cancel one another.
    pub fn refusal_code(&self) -> Option<u16> {
        (self.products.refusal_code().is_some()
            || self.raw.refusal_code().is_some()
            || !self
                .mismatch
                .is_some_and(|delta| within(delta, self.tolerance())))
        .then_some(716)
    }
}
