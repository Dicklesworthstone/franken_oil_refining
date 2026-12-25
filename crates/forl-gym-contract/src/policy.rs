//! `StandingOrder(PolicyIr)` and its admission (§35.4, §35.10; INV-OWN-05: `PolicyIr` is defined only here).
//!
//! Admission enforces the §35.4 bounds (TARGET numbers: ≤ 64 rules, ≤ 8 comparisons per guard, evaluation cost within
//! `cost_bound`), the mandatory expiry and author escalation trigger, and attaches the registry's critical triggers for
//! the order's scope whatever the author wrote. An author escalation trigger counts only when the exact satisfiability
//! check ([`crate::feasible`]) shows it can fire on the channel ranges declared in the seat's observation schema; an
//! infeasible trigger, one on an undeclared range and one the check cannot decide each count as absent (P3R R2-08).
//!
//! Errors are typed reasons; `forl-gym` and `forl-arena` raise the refusals ([`AdmissionError::refusal`]).

use crate::canon::{Canon, Opaque, digest_ref, nested, record, token, variant};
use crate::feasible::{self, Row, Undecidable};
use crate::gym::{ActuatorRef, ChannelRef, StandingOrderId, WakeTrigger};
use forl_claim::KnowledgeState;
use forl_qty::Rational;
use forl_types::{
    Digest32, Encoder, Fields, History, HistoryEntry, SeatId, SimDurationNs, SimTimeNs,
};
use std::collections::{BTreeMap, BTreeSet};

/// §35.4 bounds (DESIGN; the numbers are TARGETS and change only by ADR).
pub const MAX_RULES: usize = 64;
pub const MAX_COMPARISONS_PER_GUARD: usize = 8;

token!(
    /// A bounded counter's name.
    CounterId,
);

digest_ref!(
    /// The order's scope (an APC, blend, flare or rate-cut scope; registry row).
    OrderScope,
    /// The envelope the order's actions must stay inside.
    EnvelopeRef,
    /// A registry critical trigger for a scope (SOL approach, off-spec lab, permit approach).
    CriticalTriggerRef,
    /// The registry's safe fallback for the scope.
    SafeFallbackRef,
);

/// A comparison operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CmpOp {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
}

impl Canon for CmpOp {
    fn canon(&self, e: &mut Encoder) {
        variant(e, &format!("{self:?}"), |_| {});
    }
}

record! {
    /// One linear comparison `Σ coef·channel  op  rhs` over delivered channels.
    pub struct Comparison {
        pub terms: Vec<(ChannelRef, Rational)>,
        pub op: CmpOp,
        pub rhs: Rational,
    }
}

record! {
    /// A conjunction of linear comparisons over delivered channels (§35.4); at most
    /// [`MAX_COMPARISONS_PER_GUARD`].
    pub struct Guard {
        pub comparisons: Vec<Comparison>,
    }
}

record! {
    /// A `MarketBand` trigger's band (§35.5): the region of the series value in which the trigger fires, as a
    /// conjunction of comparisons of the series against constants (`x > 1e30`, `x > 5 ∧ x < 3`). The plan names the
    /// type without fields; this reading is what lets admission decide a band trigger exactly.
    pub struct Band {
        pub bounds: Vec<(CmpOp, Rational)>,
    }
}

/// What a guarded rule does (§35.4: "setpoint, limit, recipe or case edit inside `limits`").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Setpoint,
    Limit,
    Recipe,
    CaseEdit,
}

impl Canon for ActionKind {
    fn canon(&self, e: &mut Encoder) {
        variant(e, &format!("{self:?}"), |_| {});
    }
}

record! {
    /// An action inside the order's envelope; its body (a value, a recipe, a case delta) is opaque here and compiled by
    /// forl-policy (M2).
    pub struct BoundedAction {
        pub kind: ActionKind,
        pub actuator: ActuatorRef,
        pub body: Opaque,
    }
}

record! {
    pub struct GuardAction {
        pub guard: Guard,
        pub action: BoundedAction,
    }
}

record! {
    /// A counter with a declared ceiling (no unbounded state).
    pub struct BoundedCounter {
        pub id: CounterId,
        pub max: u32,
    }
}

/// The evaluation cost of a `PolicyIr`: one unit per rule, per comparison and per comparison term, plus one per counter
/// (first match wins, so the worst case evaluates every rule).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IrCost(pub u64);

impl Canon for IrCost {
    fn canon(&self, e: &mut Encoder) {
        self.0.canon(e);
    }
}

record! {
    /// §35.4: a finite guard → action table; no loops, no recursion, no unbounded state.
    pub struct PolicyIr {
        pub inputs: Vec<ChannelRef>,
        pub outputs: Vec<ActuatorRef>,
        pub rules: Vec<GuardAction>,
        pub counters: Vec<BoundedCounter>,
    }
}

impl PolicyIr {
    /// The worst-case evaluation cost.
    pub fn cost(&self) -> IrCost {
        let rules: u64 = self
            .rules
            .iter()
            .map(|r| {
                1 + r
                    .guard
                    .comparisons
                    .iter()
                    .map(|c| 1 + c.terms.len() as u64)
                    .sum::<u64>()
            })
            .sum();
        IrCost(rules + self.counters.len() as u64)
    }
}

record! {
    /// §35.4. `expires` is mandatory; `SimTimeNs(i64::MAX)` is "never" and counts as no expiry.
    pub struct StandingOrder {
        pub id: StandingOrderId,
        pub seat: SeatId,
        pub scope: OrderScope,
        pub rule: PolicyIr,
        pub limits: EnvelopeRef,
        pub escalate_when: Vec<WakeTrigger>,
        pub critical: Vec<CriticalTriggerRef>,
        pub expires: SimTimeNs,
        pub renew_lead_ns: SimDurationNs,
        pub fallback: SafeFallbackRef,
        pub cost_bound: IrCost,
    }
}

/// §35.4: the payload of `AgentMove::Order`. Replace is atomic in one Class-9 apply; Revoke applies the scope's
/// fallback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StandingOrderOp {
    Install(StandingOrder),
    Replace {
        supersedes: StandingOrderId,
        next: StandingOrder,
    },
    Revoke {
        id: StandingOrderId,
        reason: String,
    },
}

impl Canon for StandingOrderOp {
    fn canon(&self, e: &mut Encoder) {
        match self {
            StandingOrderOp::Install(order) => variant(e, "Install", |i| order.canon(i)),
            StandingOrderOp::Replace { supersedes, next } => variant(e, "Replace", |i| {
                supersedes.canon(i);
                next.canon(i);
            }),
            StandingOrderOp::Revoke { id, reason } => variant(e, "Revoke", |i| {
                id.canon(i);
                reason.canon(i);
            }),
        }
    }
}

/// A channel's declared domain in the seat's observation schema: its range (either end may be open), whether it is
/// integer-valued, and how old a `Stale` reading may be and still be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDomain {
    pub lo: Option<Rational>,
    pub hi: Option<Rational>,
    pub integer: bool,
    pub max_age_ns: u64,
}

/// The declared domains of the seat's observation schema, by channel. A channel absent here has no declared range.
pub type ChannelDomains = BTreeMap<ChannelRef, ChannelDomain>;

/// Why an author escalation trigger counts as absent (the 711 payload reason; no subcase).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbsenceReason {
    Unsatisfiable,
    RangeUndeclared,
    Undecidable,
}

impl AbsenceReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            AbsenceReason::Unsatisfiable => "unsatisfiable",
            AbsenceReason::RangeUndeclared => "range_undeclared",
            AbsenceReason::Undecidable => "undecidable",
        }
    }
}

/// One author escalation trigger that did not count, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriggerAbsence {
    pub index: usize,
    pub trigger: WakeTrigger,
    pub reason: AbsenceReason,
    pub detail: String,
}

/// Why admission refused an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdmissionError {
    TooManyRules {
        rules: usize,
    },
    GuardTooLong {
        rule: usize,
        comparisons: usize,
    },
    CostOverBound {
        cost: IrCost,
        bound: IrCost,
    },
    /// A guard reads a channel that is not one of the order's declared inputs.
    InputUndeclared {
        rule: usize,
        channel: ChannelRef,
    },
    NoExpiry {
        expires: SimTimeNs,
    },
    /// No author escalation trigger can fire; each absent one is listed with its reason.
    NoEscalationTrigger {
        absent: Vec<TriggerAbsence>,
    },
}

impl AdmissionError {
    /// The refusal the raiser (`forl-gym`) maps this to: 711 for a missing expiry or escalation trigger (§35.4), and
    /// 702 `move_precheck_failed` for a malformed order (the bounds are checked at admission of the move).
    pub const fn refusal(&self) -> (u16, Option<&'static str>) {
        match self {
            AdmissionError::NoExpiry { .. } | AdmissionError::NoEscalationTrigger { .. } => {
                (711, None)
            }
            _ => (702, None),
        }
    }
}

/// What admission needs besides the order.
#[derive(Clone, Copy, Debug)]
pub struct AdmissionContext<'a> {
    /// The move's apply time.
    pub now: SimTimeNs,
    /// The seat's declared channel domains.
    pub domains: &'a ChannelDomains,
    /// The registry's critical triggers for the order's scope.
    pub critical: &'a [CriticalTriggerRef],
}

/// An order that passed admission, with the registry's critical triggers attached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmittedOrder(StandingOrder);

impl AdmittedOrder {
    pub fn order(&self) -> &StandingOrder {
        &self.0
    }
}

/// Admits a standing order (§35.4).
pub fn admit(
    mut order: StandingOrder,
    ctx: AdmissionContext<'_>,
) -> Result<AdmittedOrder, AdmissionError> {
    let rules = order.rule.rules.len();
    if rules > MAX_RULES {
        return Err(AdmissionError::TooManyRules { rules });
    }
    let inputs: BTreeSet<&ChannelRef> = order.rule.inputs.iter().collect();
    for (rule, ga) in order.rule.rules.iter().enumerate() {
        let comparisons = ga.guard.comparisons.len();
        if comparisons > MAX_COMPARISONS_PER_GUARD {
            return Err(AdmissionError::GuardTooLong { rule, comparisons });
        }
        for c in &ga.guard.comparisons {
            if let Some((channel, _)) = c.terms.iter().find(|(ch, _)| !inputs.contains(ch)) {
                return Err(AdmissionError::InputUndeclared {
                    rule,
                    channel: channel.clone(),
                });
            }
        }
    }
    let cost = order.rule.cost();
    if cost > order.cost_bound {
        return Err(AdmissionError::CostOverBound {
            cost,
            bound: order.cost_bound,
        });
    }
    if order.expires == SimTimeNs(i64::MAX) || order.expires <= ctx.now {
        return Err(AdmissionError::NoExpiry {
            expires: order.expires,
        });
    }
    let mut absent = Vec::new();
    let mut present = false;
    for (index, trigger) in order.escalate_when.iter().enumerate() {
        match trigger_can_fire(trigger, ctx.domains) {
            Ok(()) => present = true,
            Err((reason, detail)) => absent.push(TriggerAbsence {
                index,
                trigger: trigger.clone(),
                reason,
                detail,
            }),
        }
    }
    if !present {
        return Err(AdmissionError::NoEscalationTrigger { absent });
    }
    let mut critical: BTreeSet<CriticalTriggerRef> = order.critical.iter().copied().collect();
    critical.extend(ctx.critical.iter().copied());
    order.critical = critical.into_iter().collect();
    Ok(AdmittedOrder(order))
}

/// An absent trigger's reason and detail.
pub type Absent = (AbsenceReason, String);

/// Whether an author escalation trigger can fire. The channel-predicate triggers (`MarketBand`, `AlarmOrSolApproach`)
/// are decided by the exact check over declared ranges; the event triggers name no channel predicate and count as
/// present.
pub fn trigger_can_fire(trigger: &WakeTrigger, domains: &ChannelDomains) -> Result<(), Absent> {
    match trigger {
        WakeTrigger::MarketBand { series, band } => {
            let channel = channel_of(series.as_str())?;
            let guard = Guard {
                comparisons: band
                    .bounds
                    .iter()
                    .map(|(op, rhs)| Comparison {
                        terms: vec![(channel.clone(), Rational::from_int(1))],
                        op: *op,
                        rhs: *rhs,
                    })
                    .collect(),
            };
            guard_can_fire(&guard, domains)
        }
        WakeTrigger::AlarmOrSolApproach { tag, margin } => {
            let channel = channel_of(tag.as_str())?;
            let domain = domains.get(&channel).ok_or_else(|| undeclared(&channel))?;
            let (Some(lo), Some(hi)) = (domain.lo, domain.hi) else {
                return Err((
                    AbsenceReason::RangeUndeclared,
                    format!("{} declares no limit pair", channel.as_str()),
                ));
            };
            let one = Rational::from_int(1);
            let near = |op, rhs| Guard {
                comparisons: vec![Comparison {
                    terms: vec![(channel.clone(), one)],
                    op,
                    rhs,
                }],
            };
            let sub = hi
                .checked_sub(*margin)
                .map_err(|_| undecidable("overflow"))?;
            let add = lo
                .checked_add(*margin)
                .map_err(|_| undecidable("overflow"))?;
            guard_can_fire(&near(CmpOp::Ge, sub), domains)
                .or_else(|_| guard_can_fire(&near(CmpOp::Le, add), domains))
        }
        _ => Ok(()),
    }
}

fn channel_of(name: &str) -> Result<ChannelRef, Absent> {
    ChannelRef::parse(name).ok_or_else(|| {
        (
            AbsenceReason::RangeUndeclared,
            format!("{name} is not a channel"),
        )
    })
}

fn undeclared(channel: &ChannelRef) -> Absent {
    (
        AbsenceReason::RangeUndeclared,
        format!("{} has no declared range", channel.as_str()),
    )
}

fn undecidable(why: &str) -> Absent {
    (AbsenceReason::Undecidable, why.to_owned())
}

/// Whether a guard can fire on the declared domains: exact, fail-closed. On continuous channels the feasible set must
/// have non-empty interior (a measure-zero guard never fires); integer-valued channels are exempt from that rule.
pub fn guard_can_fire(guard: &Guard, domains: &ChannelDomains) -> Result<(), Absent> {
    if guard.comparisons.len() > MAX_COMPARISONS_PER_GUARD {
        return Err(undecidable("guard has more comparisons than the bound"));
    }
    let mut index: BTreeMap<&ChannelRef, usize> = BTreeMap::new();
    for (ch, _) in guard.comparisons.iter().flat_map(|c| &c.terms) {
        let next = index.len();
        index.entry(ch).or_insert(next);
    }
    let mut rows = Vec::new();
    let mut integer: BTreeSet<usize> = BTreeSet::new();
    for (&ch, &v) in &index {
        let domain = domains.get(ch).ok_or_else(|| undeclared(ch))?;
        if domain.integer {
            integer.insert(v);
        }
        let unit = |c: i128| BTreeMap::from([(v, Rational::from_int(c))]);
        if let Some(lo) = domain.lo {
            rows.push(Row {
                coefs: unit(-1),
                rhs: feasible::neg(lo).map_err(fm_err)?,
                strict: false,
            });
        }
        if let Some(hi) = domain.hi {
            rows.push(Row {
                coefs: unit(1),
                rhs: hi,
                strict: false,
            });
        }
    }
    for c in &guard.comparisons {
        let mut coefs: BTreeMap<usize, Rational> = BTreeMap::new();
        for (ch, k) in &c.terms {
            let v = index[ch];
            let sum = match coefs.get(&v) {
                Some(&a) => feasible::add(a, *k).map_err(fm_err)?,
                None => *k,
            };
            coefs.insert(v, sum);
        }
        coefs.retain(|_, k| k.num() != 0);
        let negate =
            |coefs: &BTreeMap<usize, Rational>| -> Result<BTreeMap<usize, Rational>, Absent> {
                coefs
                    .iter()
                    .map(|(&v, &k)| feasible::neg(k).map(|n| (v, n)).map_err(fm_err))
                    .collect()
            };
        let le = |strict| Row {
            coefs: coefs.clone(),
            rhs: c.rhs,
            strict,
        };
        let ge = |strict| -> Result<Row, Absent> {
            Ok(Row {
                coefs: negate(&coefs)?,
                rhs: feasible::neg(c.rhs).map_err(fm_err)?,
                strict,
            })
        };
        match c.op {
            CmpOp::Lt => rows.push(le(true)),
            CmpOp::Le => rows.push(le(false)),
            CmpOp::Gt => rows.push(ge(true)?),
            CmpOp::Ge => rows.push(ge(false)?),
            CmpOp::Eq => {
                rows.push(le(false));
                rows.push(ge(false)?);
            }
        }
    }
    let feasible_real = feasible::real_feasible(rows.clone()).map_err(fm_err)?;
    if !feasible_real {
        return Err((
            AbsenceReason::Unsatisfiable,
            "infeasible on the declared ranges".to_owned(),
        ));
    }
    // An integer channel that shares a comparison with another channel is beyond the exact check. Otherwise the integer
    // channels are independent of the continuous ones: each integer channel is decided by rounding its bounds, and the
    // continuous subsystem by the interior rule.
    let (int_rows, cont_rows): (Vec<Row>, Vec<Row>) = rows
        .into_iter()
        .partition(|r| r.coefs.keys().any(|v| integer.contains(v)));
    if int_rows.iter().any(|r| r.coefs.len() > 1) {
        return Err(undecidable(
            "a comparison names an integer channel together with another channel",
        ));
    }
    match feasible::integer_feasible_single(&int_rows) {
        Ok(true) => {}
        Ok(false) => {
            return Err((
                AbsenceReason::Unsatisfiable,
                "no integer point on the declared ranges".to_owned(),
            ));
        }
        Err(Undecidable(why)) => return Err(undecidable(why)),
    }
    let interior: Vec<Row> = cont_rows
        .into_iter()
        .map(|r| Row { strict: true, ..r })
        .collect();
    if feasible::real_feasible(interior).map_err(fm_err)? {
        Ok(())
    } else {
        Err((
            AbsenceReason::Unsatisfiable,
            "fires only on a measure-zero set of the declared ranges".to_owned(),
        ))
    }
}

fn fm_err(Undecidable(why): Undecidable) -> Absent {
    undecidable(why)
}

/// Why a guard could not be evaluated from its delivered inputs.
///
/// These are fallback conditions for the standing-order runtime, distinct from
/// an ordinary false comparison. They carry no hidden source value. Keeping
/// them distinct prevents an unavailable first rule from falling through to an
/// unconditional later action (§35.4, BD-161).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuardEvaluationError {
    UnavailableInput(ChannelRef),
    StaleInput(ChannelRef),
    Arithmetic,
}

/// Evaluate a guard without conflating false with unavailable or undecidable.
///
/// Comparisons and terms retain their declared order. Evaluation stops at the
/// first false comparison or error; inputs of later comparisons are not read.
/// Stale values require an explicit domain and an age within its inclusive
/// bound. Rational overflow, including an unrepresentable comparison, is an
/// error requiring the caller's checked fallback rather than a false guard.
pub fn eval_guard_checked(
    guard: &Guard,
    values: &BTreeMap<ChannelRef, KnowledgeState<Rational>>,
    domains: &ChannelDomains,
) -> Result<bool, GuardEvaluationError> {
    for c in &guard.comparisons {
        let mut lhs = Rational::from_int(0);
        for (ch, k) in &c.terms {
            let value = match values.get(ch) {
                Some(KnowledgeState::Known { value, .. }) => *value,
                Some(KnowledgeState::Stale { value, age_ns })
                    if domains.get(ch).is_some_and(|d| *age_ns <= d.max_age_ns) =>
                {
                    *value
                }
                Some(KnowledgeState::Stale { .. }) => {
                    return Err(GuardEvaluationError::StaleInput(ch.clone()));
                }
                _ => return Err(GuardEvaluationError::UnavailableInput(ch.clone())),
            };
            lhs = k
                .checked_mul(value)
                .and_then(|term| lhs.checked_add(term))
                .map_err(|_| GuardEvaluationError::Arithmetic)?;
        }
        let order = feasible::cmp(lhs, c.rhs).ok_or(GuardEvaluationError::Arithmetic)?;
        let matches = match c.op {
            CmpOp::Lt => order.is_lt(),
            CmpOp::Le => order.is_le(),
            CmpOp::Gt => order.is_gt(),
            CmpOp::Ge => order.is_ge(),
            CmpOp::Eq => order.is_eq(),
        };
        if !matches {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Boolean guard projection retained for existing callers. `Pending`, `Unknown`,
/// `Redacted`, expired Stale and arithmetic failure all remain false. A runtime
/// selecting between rules must use [`eval_guard_checked`] so these fallback
/// conditions cannot be mistaken for permission to try a later action.
pub fn eval_guard(
    guard: &Guard,
    values: &BTreeMap<ChannelRef, KnowledgeState<Rational>>,
    domains: &ChannelDomains,
) -> bool {
    eval_guard_checked(guard, values, domains).unwrap_or(false)
}

/// Why an order operation was refused before it applied (702 `move_precheck_failed`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpError {
    /// Replace or Revoke of an order the seat does not own.
    NotOwner {
        order: StandingOrderId,
        owner: SeatId,
    },
    UnknownOrder {
        order: StandingOrderId,
    },
    /// Install of an id already in the book.
    DuplicateOrder {
        order: StandingOrderId,
    },
}

impl OpError {
    pub const fn refusal(&self) -> (u16, Option<&'static str>) {
        (702, None)
    }
}

/// A receipt for one applied order operation; its id is the digest of the seat and the operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderReceipt {
    pub seat: SeatId,
    pub op: StandingOrderOp,
}

impl OrderReceipt {
    pub fn id(&self) -> Digest32 {
        let mut e = Encoder::new();
        let Self { seat, op } = self;
        nested(&mut e, |i| {
            seat.canon(i);
            op.canon(i);
        });
        Digest32::of("forl.gym.order_receipt.v1", &e.into_bytes())
    }
}

/// The standing orders in force, by id, with the receipts already applied. Replaying receipts reproduces the book
/// bitwise; applying a receipt twice is a no-op.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderBook {
    orders: BTreeMap<StandingOrderId, StandingOrder>,
    applied: History<Digest32>,
}

impl HistoryEntry for StandingOrderId {
    fn write(&self, out: &mut impl Fields) {
        out.field(self.as_str().as_bytes());
    }
}

impl Default for OrderBook {
    fn default() -> Self {
        Self {
            orders: BTreeMap::new(),
            applied: History::new("forl.gym.order_book.applied.v1"),
        }
    }
}

impl OrderBook {
    /// Applies a receipt: `Ok(false)` when it was already applied (a no-op), `Ok(true)` when it changed the book.
    pub fn apply(&mut self, receipt: &OrderReceipt) -> Result<bool, OpError> {
        let id = receipt.id();
        if self.applied.contains_key(&id) {
            return Ok(false);
        }
        let owned = |book: &Self, order: &StandingOrderId| -> Result<(), OpError> {
            let current = book
                .orders
                .get(order)
                .ok_or_else(|| OpError::UnknownOrder {
                    order: order.clone(),
                })?;
            if current.seat == receipt.seat {
                Ok(())
            } else {
                Err(OpError::NotOwner {
                    order: order.clone(),
                    owner: current.seat.clone(),
                })
            }
        };
        // An installed order belongs to the seat that applies it.
        let authored = |order: &StandingOrder| -> Result<(), OpError> {
            if order.seat == receipt.seat {
                Ok(())
            } else {
                Err(OpError::NotOwner {
                    order: order.id.clone(),
                    owner: order.seat.clone(),
                })
            }
        };
        match &receipt.op {
            StandingOrderOp::Install(order) => {
                authored(order)?;
                if self.orders.contains_key(&order.id) {
                    return Err(OpError::DuplicateOrder {
                        order: order.id.clone(),
                    });
                }
                self.orders.insert(order.id.clone(), order.clone());
            }
            StandingOrderOp::Replace { supersedes, next } => {
                owned(self, supersedes)?;
                authored(next)?;
                if next.id != *supersedes && self.orders.contains_key(&next.id) {
                    return Err(OpError::DuplicateOrder {
                        order: next.id.clone(),
                    });
                }
                self.orders.remove(supersedes);
                self.orders.insert(next.id.clone(), next.clone());
            }
            StandingOrderOp::Revoke { id, .. } => {
                owned(self, id)?;
                self.orders.remove(id);
            }
        }
        self.applied.insert(id, ());
        Ok(true)
    }

    pub fn get(&self, id: &StandingOrderId) -> Option<&StandingOrder> {
        self.orders.get(id)
    }

    /// The book's digest over its orders and the head of its applied receipts, which binds their ids and their order.
    pub fn digest(&self) -> Digest32 {
        let mut e = Encoder::new();
        let Self { orders, applied } = self;
        nested(&mut e, |i| {
            orders.canon(i);
            applied.write(i);
        });
        Digest32::of("forl.gym.order_book.v2", &e.into_bytes())
    }
}
