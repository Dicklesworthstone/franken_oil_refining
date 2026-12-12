//! Terminal inventory reconciliation (§26.2, §37.3). The close is a
//! separate evaluator receipt. A solver objective or shadow price cannot
//! serve as that receipt. Money is kept exact through the comparison.

use crate::blend::{Allocation, Blend, BlendError, Period};
use crate::production::{Campaign, CampaignError};
use crate::{Arithmetic, Digest32, Problem, Q, Sense};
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
    HorizonDrift(Q),
    Arithmetic(Arithmetic),
    Blend(BlendError),
    Campaign(CampaignError),
}

impl From<Arithmetic> for BridgeError {
    fn from(value: Arithmetic) -> Self { Self::Arithmetic(value) }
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

// The numerical checker owns optimality. Here a candidate may be an
// executed integer projection, so independently recheck only feasibility.
fn checked_value(p: &Problem, digest: Digest32, x: &[Q]) -> Result<Q, BridgeError> {
    if digest != p.digest() { return Err(BridgeError::WrongProblem); }
    if x.len() != p.variables().len() { return Err(BridgeError::InvalidPrimal); }
    let mut value = Q::ZERO;
    for (v, &a) in p.variables().iter().zip(x) {
        if a < v.lower || v.upper.is_some_and(|u| a > u) {
            return Err(BridgeError::InvalidPrimal);
        }
        value = value.add(a.mul(v.profit)?)?;
    }
    for row in p.rows() {
        let mut used = Q::ZERO;
        for &(j, coefficient) in &row.terms {
            used = used.add(coefficient.mul(x[j])?)?;
        }
        if used > row.rhs || (row.sense == Sense::Equal && used != row.rhs) {
            return Err(BridgeError::InvalidPrimal);
        }
    }
    Ok(value)
}

fn within(delta: Q, tolerance: Q) -> bool {
    // Avoid negating a possible i128::MIN mismatch.
    delta <= tolerance && tolerance.neg().is_ok_and(|lower| delta >= lower)
}

impl Policy {
    /// Declare absolute money tolerances before solving. Zero is exact.
    pub fn declare(bridge: Option<Q>, horizon: Option<Q>) -> Result<Self, BridgeError> {
        let (Some(tolerance), Some(horizon)) = (bridge, horizon)
            else { return Err(BridgeError::UndeclaredTolerance) };
        if tolerance < Q::ZERO || horizon < Q::ZERO { return Err(BridgeError::NegativeTolerance); }
        Ok(Self { tolerance, horizon })
    }

    pub fn blend(
        self, input: &Blend, digest: Digest32, x: &[Q], close: Option<&CloseMarkRef>,
    ) -> Result<TerminalBridge, BridgeError> {
        let model = input.compile().map_err(BridgeError::Blend)?;
        checked_value(&model.problem, digest, x)?;
        self.reconcile(input, &model, digest, x, close)
    }

    pub fn campaign(
        self, input: &Campaign, digest: Digest32, x: &[Q], close: Option<&CloseMarkRef>,
    ) -> Result<TerminalBridge, BridgeError> {
        let model = input.compile().map_err(BridgeError::Campaign)?;
        checked_value(model.problem(), digest, x)?;
        self.reconcile(&input.blend, model.blend(), digest, x, close)
    }

    // Only fresh compiler indices reach this function. A public Allocation
    // can be modified by downstream consumers and is never accepted as input.
    fn reconcile(
        self, input: &Blend, model: &Allocation, problem: Digest32, x: &[Q],
        close: Option<&CloseMarkRef>,
    ) -> Result<TerminalBridge, BridgeError> {
        if let Some(mark) = close {
            if mark.problem != problem { return Err(BridgeError::WrongProblem); }
            if mark.stocks.len() != input.components.len() { return Err(BridgeError::WrongStocks); }
        }
        let last = model.periods.last().ok_or(BridgeError::InvalidPrimal)?;
        let mut carry = Blend {
            context: problem, qualities: input.qualities.clone(),
            components: input.components.clone(), periods: vec![],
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
                stock: c.name.clone(), quantity, planning, close: None, mismatch: None,
            };
            if let Some(mark) = close {
                let m = mark.stocks.get(&c.name).ok_or(BridgeError::WrongStocks)?;
                if m.quantity != quantity { return Err(BridgeError::WrongQuantity(i)); }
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
            policy: self, problem, evaluator: close.map(|m| m.receipt),
            lines, planning: total, mismatch: close.map(|_| difference), carry,
        })
    }
}

impl TerminalBridge {
    pub fn problem(&self) -> Digest32 { self.problem }
    pub fn evaluator(&self) -> Option<Digest32> { self.evaluator }
    pub fn tolerance(&self) -> Q { self.policy.tolerance }
    pub fn horizon_tolerance(&self) -> Q { self.policy.horizon }
    pub fn lines(&self) -> &[StockValue] { &self.lines }
    pub fn planning(&self) -> Q { self.planning }
    pub fn mismatch(&self) -> Option<Q> { self.mismatch }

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
        if period.receipts.iter().any(|&v| v != Q::ZERO) { return Err(BridgeError::ExtraReceipts); }
        let mut input = self.carry.clone();
        input.periods.push(period.clone());
        Ok(input.compile().map_err(BridgeError::Blend)?.problem)
    }

    /// Compare the value of the supplied feasible continuation. Optimality
    /// of that continuation, when claimed, requires its own LP certificate.
    pub fn check_extension(
        &self, period: &Period, digest: Digest32, x: &[Q],
    ) -> Result<Q, BridgeError> {
        let value = checked_value(&self.extension(period)?, digest, x)?;
        let drift = value.sub(self.planning)?;
        if !within(drift, self.policy.horizon) { return Err(BridgeError::HorizonDrift(drift)); }
        Ok(drift)
    }
}
