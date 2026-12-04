//! §44.11 pure K-side `AuthorizeAndReserve` contract, FX-EDR-08 cumulative reservation state machine,
//! and §60.9 subcase golden `RefusalPayload` builders (`BD-081`, `FE-39`, `P2R R3 T7_2-PE1`).
//!
//! Pure K1 (zero IO, exact integer cents): the store transaction (S1 `forl-store` via `forl warrant
//! release` at M0 or `forl-warrantd` at M2) applies the exact [`ReservationPlan`] returned by
//! [`ReservationLedger::decide_reservation`] under one atomic CAS.

use crate::check::{refuse_reservation_conflict, verify_commit_epochs};
use crate::types::{EpochSet, StepFailure, WarrantCheckReceipt, WarrantRefusal};
use forl_types::{
    ActionCall, Digest32, Fix, JsonValue, NoAuthorityFlags, PayloadError, Refusal, RefusalPayload,
    UtcInstant,
};
use std::collections::{BTreeMap, BTreeSet};

/// Identifier of one rolling cumulative limit (exact integer cents; `INV-QTY-05`).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct LimitId(pub String);

/// Rolling window quota tracked under `AuthorizeAndReserve`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LimitQuota {
    pub limit_id: LimitId,
    pub limit_cents: i128,
    pub held_cents: i128,
    pub consumed_cents: i128,
}

impl LimitQuota {
    pub fn new(limit_id: impl Into<String>, limit_cents: i128) -> Self {
        Self {
            limit_id: LimitId(limit_id.into()),
            limit_cents,
            held_cents: 0,
            consumed_cents: 0,
        }
    }

    pub fn committed_exposure(&self) -> i128 {
        self.held_cents.saturating_add(self.consumed_cents)
    }
}

/// Basis required to release a held reservation (§44.11).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReleaseBasis {
    /// Definitive rejection / NACK from downstream adapter.
    DefinitiveNack,
    /// Counterparty-acknowledged cancellation.
    CounterpartyAckCancel,
    /// Kill landed before `Sending` (`CancelledBeforeSend`).
    CancelledBeforeSend,
    /// Explicit human reconciliation of an `Indeterminate` dispatch.
    HumanReconciliation { actor: String },
}

/// Lifecycle state of a cumulative exposure reservation (§44.11).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReservationState {
    Pending,
    Committed,
    /// Kill or failure after `Sending` — stays HELD until explicit `HumanReconciliation`.
    Indeterminate,
    CancelledBeforeSend,
    Released(ReleaseBasis),
}

/// One cumulative exposure reservation record written atomically by `AuthorizeAndReserve`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reservation {
    pub id: String,
    pub card: String,
    pub limit_id: LimitId,
    pub amount_cents: i128,
    pub state: ReservationState,
    pub committed_at: UtcInstant,
}

/// Durable outbox dispatch record planned atomically alongside token spend + reservation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutboxPlan {
    pub dispatch_id: String,
    pub card: String,
    pub adapter: String,
    pub payload_digest: Digest32,
}

/// Input to pure K-side `decide_reservation` / `authorize_and_reserve`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReserveRequest {
    pub request_id: String,
    pub receipt: WarrantCheckReceipt,
    pub token_id: Option<String>,
    pub limit_id: LimitId,
    pub requested_cents: i128,
    pub now: UtcInstant,
}

/// Exact rows the S1 store transaction writes atomically on a passing `AuthorizeAndReserve`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReservationPlan {
    pub spent_token: Option<String>,
    pub reservation: Reservation,
    pub outbox: OutboxPlan,
    pub next_cumulative_rev: u64,
    pub no_authority: NoAuthorityFlags,
}

/// Pure K1 linearizable model of the S1 store state consulted by `AuthorizeAndReserve` (`BD-081`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReservationLedger {
    pub epochs: EpochSet,
    pub quotas: BTreeMap<LimitId, LimitQuota>,
    pub spent_tokens: BTreeSet<String>,
    pub reservations: BTreeMap<String, Reservation>,
    /// Most recent committing winner per rolling limit (so `306 reservation_conflict` names the
    /// contending winner for the exact limit, never an unrelated limit).
    pub last_winner: BTreeMap<LimitId, (String, UtcInstant)>,
}

impl ReservationLedger {
    pub fn new(epochs: EpochSet) -> Self {
        Self {
            epochs,
            quotas: BTreeMap::new(),
            spent_tokens: BTreeSet::new(),
            reservations: BTreeMap::new(),
            last_winner: BTreeMap::new(),
        }
    }

    pub fn insert_quota(&mut self, quota: LimitQuota) {
        self.quotas.insert(quota.limit_id.clone(), quota);
    }

    pub fn quota(&self, limit_id: &LimitId) -> Option<&LimitQuota> {
        self.quotas.get(limit_id)
    }

    /// Pure `AuthorizeAndReserve` decision (§44.11, FE-39, FX-EDR-08, P2R R3 T7_2-PE1):
    /// 1. Checks all seven bound epochs -> any mismatch refuses `304 epoch_stale` (exit 7, `Reanchor`).
    /// 2. If only `cumulative_rev` moved, NEVER refuses `epoch_stale` — re-evaluates against current
    ///    `held + consumed + requested <= limit` and refuses `306 reservation_conflict` (exit 6) if over limit.
    /// 3. Checks single-use A2 token -> second use refuses `303 human_token_invalid` (exit 7).
    /// 4. Returns the exact atomic [`ReservationPlan`] with `NoAuthorityFlags` all false.
    pub fn decide_reservation(
        &self,
        req: &ReserveRequest,
    ) -> Result<ReservationPlan, Box<WarrantRefusal>> {
        // 1. Seven bound epochs (never cumulative_rev).
        let epoch_outcome = verify_commit_epochs(&req.receipt, &self.epochs)?;
        let cas_moved = matches!(
            epoch_outcome,
            crate::check::EpochCheckOutcome::ReevaluateCumulative
        );

        if req.request_id.trim().is_empty()
            || req.request_id != req.request_id.trim()
            || self.reservations.contains_key(&req.request_id)
        {
            let detail = format!(
                "reservation request_id `{}` is empty, whitespace-padded, or already exists",
                req.request_id
            );
            let primary = Refusal::new(306, None, "forl-warrant", detail.clone())
                .expect("306 cumulative_envelope is registered for forl-warrant");
            return Err(Box::new(WarrantRefusal {
                schema: WarrantRefusal::SCHEMA,
                primary,
                all_failures: vec![StepFailure {
                    step: "reserve_exposure",
                    code: 306,
                    subcase: None,
                    detail,
                }],
                epochs: self.epochs,
                no_authority: NoAuthorityFlags::new(),
                alternatives: Vec::new(),
            }));
        }

        // 2. Single-use token check (INV-WAR-14).
        if let Some(tid) = &req.token_id
            && (tid.trim().is_empty() || tid != tid.trim() || self.spent_tokens.contains(tid))
        {
            let detail = format!(
                "A2 token `{tid}` already spent, empty, or whitespace-padded at AuthorizeAndReserve (INV-WAR-14)"
            );
            let primary = Refusal::new(303, None, "forl-warrant", detail.clone())
                .expect("303 human_token_invalid is registered for forl-warrant");
            return Err(Box::new(WarrantRefusal {
                schema: WarrantRefusal::SCHEMA,
                primary,
                all_failures: vec![StepFailure {
                    step: "spend_token",
                    code: 303,
                    subcase: None,
                    detail,
                }],
                epochs: self.epochs,
                no_authority: NoAuthorityFlags::new(),
                alternatives: Vec::new(),
            }));
        }

        // 3. Cumulative exposure check (exact integer cents; negative requested refused).
        let Some(quota) = self.quotas.get(&req.limit_id) else {
            let detail = format!(
                "unknown cumulative limit `{}` at AuthorizeAndReserve",
                req.limit_id.0
            );
            let primary = Refusal::new(306, None, "forl-warrant", detail.clone())
                .expect("306 cumulative_envelope is registered for forl-warrant");
            return Err(Box::new(WarrantRefusal {
                schema: WarrantRefusal::SCHEMA,
                primary,
                all_failures: vec![StepFailure {
                    step: "reserve_exposure",
                    code: 306,
                    subcase: None,
                    detail,
                }],
                epochs: self.epochs,
                no_authority: NoAuthorityFlags::new(),
                alternatives: Vec::new(),
            }));
        };

        if req.requested_cents < 0 || quota.held_cents < 0 || quota.consumed_cents < 0 {
            let detail = format!(
                "negative reservation exposure requested ({}c) or negative ledger state",
                req.requested_cents
            );
            let primary = Refusal::new(306, None, "forl-warrant", detail.clone())
                .expect("306 cumulative_envelope is registered for forl-warrant");
            return Err(Box::new(WarrantRefusal {
                schema: WarrantRefusal::SCHEMA,
                primary,
                all_failures: vec![StepFailure {
                    step: "reserve_exposure",
                    code: 306,
                    subcase: None,
                    detail,
                }],
                epochs: self.epochs,
                no_authority: NoAuthorityFlags::new(),
                alternatives: Vec::new(),
            }));
        }

        let projected = quota
            .held_cents
            .checked_add(quota.consumed_cents)
            .and_then(|s| s.checked_add(req.requested_cents));
        let over_limit = projected.is_none_or(|p| p > quota.limit_cents);
        if over_limit {
            if cas_moved {
                let (winner, at) = self
                    .last_winner
                    .get(&req.limit_id)
                    .cloned()
                    .unwrap_or_else(|| ("unknown-winner".into(), req.now));
                return Err(Box::new(refuse_reservation_conflict(
                    &winner,
                    at,
                    self.epochs,
                )));
            }
            let detail = match projected {
                Some(p) => format!(
                    "cumulative exposure {p}c (held={}c + consumed={}c + requested={}c) exceeds limit {}c",
                    quota.held_cents, quota.consumed_cents, req.requested_cents, quota.limit_cents
                ),
                None => format!(
                    "cumulative exposure arithmetic overflow (held={}c + consumed={}c + requested={}c)",
                    quota.held_cents, quota.consumed_cents, req.requested_cents
                ),
            };
            let primary = Refusal::new(306, None, "forl-warrant", detail.clone())
                .expect("306 cumulative_envelope is registered for forl-warrant");
            return Err(Box::new(WarrantRefusal {
                schema: WarrantRefusal::SCHEMA,
                primary,
                all_failures: vec![StepFailure {
                    step: "reserve_exposure",
                    code: 306,
                    subcase: None,
                    detail,
                }],
                epochs: self.epochs,
                no_authority: NoAuthorityFlags::new(),
                alternatives: Vec::new(),
            }));
        }

        let reservation = Reservation {
            id: req.request_id.clone(),
            card: req.receipt.card.clone(),
            limit_id: req.limit_id.clone(),
            amount_cents: req.requested_cents,
            state: ReservationState::Pending,
            committed_at: req.now,
        };
        let outbox = OutboxPlan {
            dispatch_id: format!("disp-{}", req.request_id),
            card: req.receipt.card.clone(),
            adapter: "null".into(),
            payload_digest: req.receipt.payload_digest,
        };
        Ok(ReservationPlan {
            spent_token: req.token_id.clone(),
            reservation,
            outbox,
            next_cumulative_rev: self.epochs.cumulative_rev.saturating_add(1),
            no_authority: NoAuthorityFlags::new(),
        })
    }

    /// Atomically evaluate and apply `AuthorizeAndReserve`: all-or-none state transition.
    pub fn authorize_and_reserve(
        &mut self,
        req: &ReserveRequest,
    ) -> Result<ReservationPlan, Box<WarrantRefusal>> {
        let plan = self.decide_reservation(req)?;
        if let Some(tid) = &plan.spent_token {
            self.spent_tokens.insert(tid.clone());
        }
        if let Some(q) = self.quotas.get_mut(&plan.reservation.limit_id) {
            q.held_cents = q.held_cents.saturating_add(plan.reservation.amount_cents);
        }
        self.epochs.cumulative_rev = plan.next_cumulative_rev;
        self.last_winner.insert(
            plan.reservation.limit_id.clone(),
            (plan.reservation.id.clone(), plan.reservation.committed_at),
        );
        self.reservations
            .insert(plan.reservation.id.clone(), plan.reservation.clone());
        Ok(plan)
    }

    /// Mark an in-flight `Pending` reservation `Indeterminate` (e.g. kill after `Sending`):
    /// exposure STAYS HELD until explicit [`ReleaseBasis::HumanReconciliation`].
    pub fn mark_indeterminate(&mut self, reservation_id: &str) -> bool {
        if let Some(res) = self.reservations.get_mut(reservation_id)
            && res.state == ReservationState::Pending
        {
            res.state = ReservationState::Indeterminate;
            return true;
        }
        false
    }

    /// Settle a `Pending` reservation as `Committed` (moves exposure from `held` to `consumed`).
    pub fn settle_committed(&mut self, reservation_id: &str) -> bool {
        let Some(res) = self.reservations.get_mut(reservation_id) else {
            return false;
        };
        if res.state != ReservationState::Pending {
            return false;
        }
        res.state = ReservationState::Committed;
        let limit_id = res.limit_id.clone();
        let amount = res.amount_cents;
        if let Some(q) = self.quotas.get_mut(&limit_id) {
            q.held_cents = q.held_cents.saturating_sub(amount);
            q.consumed_cents = q.consumed_cents.saturating_add(amount);
        }
        self.epochs.cumulative_rev = self.epochs.cumulative_rev.saturating_add(1);
        true
    }

    /// Release a held reservation only on a valid §44.11 release basis.
    ///
    /// An `Indeterminate` reservation refuses release unless `basis` is
    /// [`ReleaseBasis::HumanReconciliation`] with a non-empty actor.
    pub fn release_reservation(
        &mut self,
        reservation_id: &str,
        basis: ReleaseBasis,
    ) -> Result<(), &'static str> {
        let Some(res) = self.reservations.get_mut(reservation_id) else {
            return Err("unknown reservation id");
        };
        match (&res.state, &basis) {
            (ReservationState::Pending, ReleaseBasis::DefinitiveNack)
            | (ReservationState::Pending, ReleaseBasis::CounterpartyAckCancel)
            | (ReservationState::Pending, ReleaseBasis::CancelledBeforeSend) => {}
            (ReservationState::Pending, ReleaseBasis::HumanReconciliation { actor })
            | (ReservationState::Indeterminate, ReleaseBasis::HumanReconciliation { actor }) => {
                if actor.trim().is_empty() {
                    return Err("human reconciliation requires a named actor");
                }
            }
            (ReservationState::Indeterminate, _) => {
                return Err(
                    "indeterminate reservation stays held until explicit HumanReconciliation",
                );
            }
            _ => return Err("reservation is not in a releasable held state"),
        }
        let limit_id = res.limit_id.clone();
        let amount = res.amount_cents;
        res.state = match &basis {
            ReleaseBasis::CancelledBeforeSend => ReservationState::CancelledBeforeSend,
            _ => ReservationState::Released(basis),
        };
        if let Some(q) = self.quotas.get_mut(&limit_id) {
            q.held_cents = q.held_cents.saturating_sub(amount);
        }
        self.epochs.cumulative_rev = self.epochs.cumulative_rev.saturating_add(1);
        Ok(())
    }
}

/// Build the §60.9 golden `RefusalPayload` for `303 human_token_invalid` (exit 7).
pub fn build_303_payload(refusal: &Refusal, role: &str) -> Result<RefusalPayload, PayloadError> {
    RefusalPayload::from_refusal(
        refusal,
        Some(Fix::HumanAct {
            act: "present a valid human token".into(),
            role: role.into(),
        }),
        Vec::new(),
        Vec::new(),
    )
}

/// Build the §60.9 golden `RefusalPayload` for `304 epoch_stale` (exit 7, `Reanchor`).
pub fn build_epoch_stale_payload(
    refusal: &Refusal,
    card: &str,
) -> Result<RefusalPayload, PayloadError> {
    let call = ActionCall::new(
        "warrant_check",
        JsonValue::Object(vec![("card".into(), JsonValue::String(card.into()))]),
        &format!("forl warrant check --card {card}"),
    )?;
    RefusalPayload::from_refusal(refusal, Some(Fix::Verb(call)), Vec::new(), Vec::new())
}

/// Build the §60.9 golden `RefusalPayload` for `306 reservation_conflict` (exit **6**,
/// `ReplanAfter { winner, at }`, `registry_row = refusals.toml#306/reservation_conflict`).
pub fn build_reservation_conflict_payload(
    refusal: &Refusal,
    winner: &str,
    at: UtcInstant,
) -> Result<RefusalPayload, PayloadError> {
    let call = ActionCall::new(
        "replan_after",
        JsonValue::Object(vec![
            ("winner".into(), JsonValue::String(winner.into())),
            ("at".into(), JsonValue::Number(at.0.to_string())),
        ]),
        &format!("forl plan replan --after {winner} --at {}", at.0),
    )?;
    RefusalPayload::from_refusal(refusal, Some(Fix::Verb(call)), Vec::new(), Vec::new())
}
