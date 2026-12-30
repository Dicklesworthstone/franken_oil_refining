//! §44.11 pure K-side `AuthorizeAndReserve` contract, FX-EDR-08 cumulative reservation state machine,
//! and §60.9 subcase golden `RefusalPayload` builders (`BD-081`, `FE-39`, `P2R R3 T7_2-PE1`).
//!
//! Pure K1 (zero IO, exact integer cents): the store transaction (S1 `forl-store` via `forl warrant
//! release` at M0 or `forl-warrantd` at M2) applies the exact [`ReservationPlan`] returned by
//! [`ReservationLedger::decide_reservation`] under one atomic CAS.

use crate::check::{refuse_reservation_conflict, verify_commit_epochs};
use crate::types::{EpochSet, ReleasedBy, StepFailure, WarrantCheckReceipt, WarrantRefusal, after};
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
    /// The other side confirmed the effect at `at`; from then on the money is spent.
    Committed {
        at: UtcInstant,
    },
    /// Kill or failure after `Sending` — stays HELD until explicit `HumanReconciliation`.
    Indeterminate,
    CancelledBeforeSend,
    Released(ReleaseBasis),
}

/// One cumulative exposure reservation record written atomically by `AuthorizeAndReserve`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reservation {
    pub id: String,
    /// `EffectIntent::digest` of the effect that was checked.
    pub intent: Digest32,
    pub card: String,
    pub payload_digest: Digest32,
    /// The grant that released the effect; `None` for a token.
    pub grant: Option<String>,
    /// The whole amount counts against each of them.
    pub limits: BTreeSet<LimitId>,
    pub amount_cents: i128,
    pub state: ReservationState,
    /// When the money was reserved.
    pub committed_at: UtcInstant,
}

impl Reservation {
    /// The money is held or spent.
    fn holds_money(&self) -> bool {
        !matches!(
            self.state,
            ReservationState::Released(_) | ReservationState::CancelledBeforeSend
        )
    }

    /// The same card with the same payload may not be reserved again. Only a definite no from the other side changes that. After a
    /// kill, a veto or a person's reconciliation a new try needs a new card (our reading; §44.11 speaks only of the money).
    fn blocks(&self) -> bool {
        !matches!(
            self.state,
            ReservationState::Released(
                ReleaseBasis::DefinitiveNack | ReleaseBasis::CounterpartyAckCancel
            )
        )
    }
}

/// Durable outbox dispatch record planned atomically alongside token spend + reservation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutboxPlan {
    pub dispatch_id: String,
    /// The same digest as in the reservation. Whoever sends has to compare it with what goes out.
    pub intent: Digest32,
    pub card: String,
    pub adapter: String,
    pub payload_digest: Digest32,
    /// The end of the veto window. The dispatcher has to wait for it; nothing in this crate holds an effect back.
    pub not_before: UtcInstant,
}

/// Input to pure K-side `decide_reservation` / `authorize_and_reserve`. The amount, the token and the grant stand in the receipt, which
/// only `check()` can make.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReserveRequest {
    pub request_id: String,
    pub receipt: WarrantCheckReceipt,
    /// Every limit that the effect counts against. The caller names them; which ones belong to an effect is not checked yet.
    pub limits: BTreeSet<LimitId>,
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

    fn refuse(&self, step: &'static str, code: u16, detail: String) -> Box<WarrantRefusal> {
        let primary = Refusal::new(code, None, "forl-warrant", detail.clone())
            .expect("303, 304 and 306 are registered for forl-warrant");
        Box::new(WarrantRefusal {
            schema: WarrantRefusal::SCHEMA,
            primary,
            all_failures: vec![StepFailure {
                step,
                code,
                subcase: None,
                detail,
            }],
            epochs: self.epochs,
            no_authority: NoAuthorityFlags::new(),
            alternatives: Vec::new(),
        })
    }

    /// Pure `AuthorizeAndReserve` decision (§44.11, FE-39, FX-EDR-08, P2R R3 T7_2-PE1):
    /// 1. Checks all seven bound epochs -> any mismatch refuses `304 epoch_stale` (exit 7, `Reanchor`).
    /// 2. If only `cumulative_rev` moved, NEVER refuses `epoch_stale` — re-evaluates against current
    ///    `held + consumed + loss <= limit` and refuses `306 reservation_conflict` (exit 6) if over limit.
    /// 3. Spends what the receipt says released the effect: a token once and before it ends (`303`), a grant as long as it
    ///    outlives its veto window (`304`) and within its own cumulative limit (`306`), a draft never (`303`).
    /// 4. Refuses an effect that has a reservation already (`306`), see `Reservation::blocks`.
    /// 5. Returns the exact atomic [`ReservationPlan`] with `NoAuthorityFlags` all false.
    ///
    /// `now` is the store's clock, not the requester's.
    pub fn decide_reservation(
        &self,
        req: &ReserveRequest,
        now: UtcInstant,
    ) -> Result<ReservationPlan, Box<WarrantRefusal>> {
        let receipt = &req.receipt;
        let loss_cents = receipt.loss_cents;
        // 1. Seven bound epochs (never cumulative_rev).
        let epoch_outcome = verify_commit_epochs(receipt, &self.epochs)?;
        let cas_moved = matches!(
            epoch_outcome,
            crate::check::EpochCheckOutcome::ReevaluateCumulative
        );
        let over = |detail: String| self.refuse("reserve_exposure", 306, detail);

        if req.request_id.trim().is_empty()
            || req.request_id != req.request_id.trim()
            || self.reservations.contains_key(&req.request_id)
        {
            return Err(over(format!(
                "reservation request_id `{}` is empty, whitespace-padded, or already exists",
                req.request_id
            )));
        }

        // 2. What released the effect (INV-WAR-14).
        let (spent_token, grant, not_before) = match &receipt.released_by {
            ReleasedBy::Draft => {
                return Err(self.refuse(
                    "spend_token",
                    303,
                    "the receipt is for a draft; nobody released an effect".into(),
                ));
            }
            ReleasedBy::Token { id, expires } => {
                if self.spent_tokens.contains(id) || *expires <= now {
                    return Err(self.refuse(
                        "spend_token",
                        303,
                        format!(
                            "A2 token `{id}` already spent or expired at AuthorizeAndReserve (INV-WAR-14)"
                        ),
                    ));
                }
                (Some(id.clone()), None, now)
            }
            ReleasedBy::Grant {
                id,
                expires,
                veto_window_secs,
                cumulative_cents,
                window_secs,
            } => {
                let not_before = after(now, *veto_window_secs);
                if *expires <= not_before {
                    return Err(self.refuse(
                        "grant_alive",
                        304,
                        format!(
                            "DelegationGrant `{id}` ends before the effect may go out ({veto_window_secs} s to veto)"
                        ),
                    ));
                }
                // Money that is on its way stays held however long that takes; spent money leaves a whole window after it was spent (§44.11).
                let under_grant = self
                    .reservations
                    .values()
                    .filter(|r| {
                        r.grant.as_ref() == Some(id)
                            && r.holds_money()
                            && match r.state {
                                ReservationState::Committed { at } => after(at, *window_secs) > now,
                                _ => true,
                            }
                    })
                    .map(|r| r.amount_cents)
                    .try_fold(loss_cents, i128::checked_add);
                if under_grant.is_none_or(|cents| cents > *cumulative_cents) {
                    return Err(over(format!(
                        "with this effect the reservations under DelegationGrant `{id}` exceed its own {cumulative_cents}c in {window_secs} s"
                    )));
                }
                (None, Some(id.clone()), not_before)
            }
        };
        if let Some(held) = self.reservations.values().find(|r| {
            r.card == receipt.card && r.payload_digest == receipt.payload_digest && r.blocks()
        }) {
            return Err(over(format!(
                "this effect of card `{}` already has the reservation `{}`",
                held.card, held.id
            )));
        }

        // 3. Cumulative exposure within each limit (exact integer cents; a negative loss is refused).
        if req.limits.is_empty() {
            return Err(over("the request names no cumulative limit".into()));
        }
        for limit_id in &req.limits {
            let Some(quota) = self.quotas.get(limit_id) else {
                return Err(over(format!(
                    "unknown cumulative limit `{}` at AuthorizeAndReserve",
                    limit_id.0
                )));
            };
            if loss_cents < 0 || quota.held_cents < 0 || quota.consumed_cents < 0 {
                return Err(over(format!(
                    "negative reservation exposure ({loss_cents}c) or negative ledger state"
                )));
            }
            let projected = quota
                .held_cents
                .checked_add(quota.consumed_cents)
                .and_then(|s| s.checked_add(loss_cents));
            if projected.is_some_and(|p| p <= quota.limit_cents) {
                continue;
            }
            if cas_moved {
                let (winner, at) = self
                    .last_winner
                    .get(limit_id)
                    .cloned()
                    .unwrap_or_else(|| ("unknown-winner".into(), now));
                return Err(Box::new(refuse_reservation_conflict(
                    &winner,
                    at,
                    self.epochs,
                )));
            }
            let sum = projected.map_or("arithmetic overflow".into(), |p| format!("{p}c"));
            return Err(over(format!(
                "cumulative exposure {sum} (held={}c + consumed={}c + loss={loss_cents}c) exceeds the {}c of `{}`",
                quota.held_cents, quota.consumed_cents, quota.limit_cents, limit_id.0
            )));
        }

        Ok(ReservationPlan {
            spent_token,
            reservation: Reservation {
                id: req.request_id.clone(),
                intent: receipt.intent,
                card: receipt.card.clone(),
                payload_digest: receipt.payload_digest,
                grant,
                limits: req.limits.clone(),
                amount_cents: loss_cents,
                state: ReservationState::Pending,
                committed_at: now,
            },
            outbox: OutboxPlan {
                dispatch_id: format!("disp-{}", req.request_id),
                intent: receipt.intent,
                card: receipt.card.clone(),
                adapter: "null".into(),
                payload_digest: receipt.payload_digest,
                not_before,
            },
            next_cumulative_rev: self.epochs.cumulative_rev.saturating_add(1),
            no_authority: NoAuthorityFlags::new(),
        })
    }

    /// Atomically evaluate and apply `AuthorizeAndReserve`: all-or-none state transition.
    pub fn authorize_and_reserve(
        &mut self,
        req: &ReserveRequest,
        now: UtcInstant,
    ) -> Result<ReservationPlan, Box<WarrantRefusal>> {
        let plan = self.decide_reservation(req, now)?;
        let reservation = &plan.reservation;
        self.spent_tokens.extend(plan.spent_token.clone());
        for limit_id in &reservation.limits {
            if let Some(q) = self.quotas.get_mut(limit_id) {
                q.held_cents = q.held_cents.saturating_add(reservation.amount_cents);
            }
            self.last_winner.insert(
                limit_id.clone(),
                (reservation.id.clone(), reservation.committed_at),
            );
        }
        self.epochs.cumulative_rev = plan.next_cumulative_rev;
        self.reservations
            .insert(reservation.id.clone(), reservation.clone());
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

    /// Settle a reservation as `Committed` once the other side has confirmed the effect, late or not (`held` becomes `consumed`).
    pub fn settle_committed(&mut self, reservation_id: &str, now: UtcInstant) -> bool {
        let Some(res) = self.reservations.get_mut(reservation_id) else {
            return false;
        };
        if !matches!(
            res.state,
            ReservationState::Pending | ReservationState::Indeterminate
        ) {
            return false;
        }
        // A confirmation dated before the reservation must not shorten the time for which the money counts.
        res.state = ReservationState::Committed {
            at: now.max(res.committed_at),
        };
        for limit_id in &res.limits {
            if let Some(q) = self.quotas.get_mut(limit_id) {
                q.held_cents = q.held_cents.saturating_sub(res.amount_cents);
                q.consumed_cents = q.consumed_cents.saturating_add(res.amount_cents);
            }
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
        res.state = match &basis {
            ReleaseBasis::CancelledBeforeSend => ReservationState::CancelledBeforeSend,
            _ => ReservationState::Released(basis),
        };
        for limit_id in &res.limits {
            if let Some(q) = self.quotas.get_mut(limit_id) {
                q.held_cents = q.held_cents.saturating_sub(res.amount_cents);
            }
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

/// Build the §60.9 golden `RefusalPayload` for `304 epoch_stale` (exit 7, `Reanchor`): the same release once more, which runs `check()`
/// again. Nothing was spent, so a token that has not run out still holds; the person adds it with `--token`. Under a grant no person
/// releases, and the dispatcher that would try again does not exist yet.
pub fn build_epoch_stale_payload(
    refusal: &Refusal,
    intent: Digest32,
) -> Result<RefusalPayload, PayloadError> {
    let intent = format!("b3:{intent}");
    let cli = format!("forl warrant release --intent {intent}");
    let call = ActionCall::new(
        "warrant_release",
        JsonValue::Object(vec![("intent".into(), JsonValue::String(intent))]),
        &cli,
    )?;
    RefusalPayload::from_refusal(refusal, Some(Fix::Verb(call)), Vec::new(), Vec::new())
}

/// Build the §60.9 golden `RefusalPayload` for `306 reservation_conflict` (exit **6**,
/// `ReplanAfter { winner, at }`, `registry_row = refusals.toml#306/reservation_conflict`). The refusal itself says when the winner came.
pub fn build_reservation_conflict_payload(
    refusal: &Refusal,
    winner: &str,
) -> Result<RefusalPayload, PayloadError> {
    let call = ActionCall::new(
        "state_query",
        JsonValue::Object(vec![
            ("kind".into(), JsonValue::String("reservation".into())),
            ("filter".into(), JsonValue::String(winner.into())),
        ]),
        &format!("forl observe state-query --kind reservation --filter {winner}"),
    )?;
    RefusalPayload::from_refusal(refusal, Some(Fix::Verb(call)), Vec::new(), Vec::new())
}
