use super::*;
use crate::scheduling::PhysicalSnapshot;
use forl_flowsheet::network::WorkUnits;
use forl_gym_contract::observation_types::TimeAxis;
use forl_gym_contract::policy::OrderReceipt;

impl OrderEvent {
    /// Actor operations enter through the shared decision batch; its lifecycle
    /// dispatcher must not accept an independently constructed Class-9 event.
    pub(crate) fn is_operation(&self) -> bool {
        matches!(&self.kind, EventKind::Operation { .. })
    }

    fn envelope(&self) -> (EventKey, WithinClass) {
        let mut occurrence = Encoder::new();
        occurrence.field(self.world.as_str().as_bytes());
        self.at.canon(&mut occurrence);
        let (class, within) = match &self.kind {
            EventKind::Operation { seat, role, move_index, .. } => {
                occurrence.field(&[0]);
                seat.canon(&mut occurrence);
                move_index.canon(&mut occurrence);
                (PriorityClass::ApplyMove, WithinClass::ApplyMove {
                    role: role.clone(), seat: seat.clone(), move_index: *move_index,
                })
            }
            EventKind::Execute { scope } => {
                occurrence.field(&[1]);
                scope.canon(&mut occurrence);
                (PriorityClass::Execute, WithinClass::Stable)
            }
            EventKind::Renew { scope, order, .. }
            | EventKind::Expire { scope, order, .. }
            | EventKind::Fallback { scope, order, .. } => {
                let tag = match &self.kind {
                    EventKind::Renew { .. } => 2,
                    EventKind::Expire { .. } => 3,
                    _ => 4,
                };
                occurrence.field(&[tag]);
                scope.canon(&mut occurrence);
                order.canon(&mut occurrence);
                let class = if tag == 4 { PriorityClass::Execute } else { PriorityClass::Expire };
                (class, WithinClass::Stable)
            }
        };
        let id = StableId::logical("forl.native-order.occurrence.v1", &[&occurrence.into_bytes()]);
        (EventKey { t: self.at, class, id }, within)
    }

    fn scheduled(self) -> ScheduledEvent<Self> {
        let (key, within) = self.envelope();
        ScheduledEvent::new(key, within, self.digest(), self)
    }
}

impl NativeOrderRuntime {
    pub fn operation_event(
        &self,
        at: SimTimeNs,
        seat: &SeatId,
        move_index: u32,
        op: StandingOrderOp,
    ) -> Result<ScheduledEvent<OrderEvent>, OrderAdmissionError> {
        if at < self.cursor {
            return Err(OrderAdmissionError::TimeBeforeCursor);
        }
        let role = self.seats.get(seat).ok_or(OrderAdmissionError::UnknownSeat)?.clone();
        Ok(OrderEvent {
            world: self.world.clone(), at,
            kind: EventKind::Operation { seat: seat.clone(), role, move_index, op },
        }.scheduled())
    }

    /// The host supplies execution ticks explicitly; there is no hidden cadence.
    pub fn execution_event(
        &self,
        scope: OrderScope,
        at: SimTimeNs,
    ) -> Result<ScheduledEvent<OrderEvent>, OrderAdmissionError> {
        if !self.scopes.contains_key(&scope) {
            return Err(OrderAdmissionError::UnknownScope);
        }
        if at < self.cursor {
            return Err(OrderAdmissionError::TimeBeforeCursor);
        }
        Ok(OrderEvent {
            world: self.world.clone(), at, kind: EventKind::Execute { scope },
        }.scheduled())
    }

    /// Stage one real native effect at most. Keep this runtime, adapter, and
    /// returned generated events in the native driver's candidate transaction.
    /// The supplied allowance bounds rule evaluation; real work stops are fatal.
    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is a separate declared input of the operation"
    )]
    pub fn handle<'world, D: OrderAdapter<'world>>(
        &mut self,
        state: &mut OperationalState<'world>,
        timeline: &ObservationTimeline,
        key: EventKey,
        within: &WithinClass,
        event: &OrderEvent,
        adapter: &mut D,
        allowance: IrCost,
        meter: &mut dyn WorkMeter,
    ) -> Result<OrderDispatch, OrderError<D::Error>> {
        if event.world != self.world || timeline.world() != &self.world {
            return Err(OrderError::WrongWorld);
        }
        let (expected_key, expected_within) = event.envelope();
        if key != expected_key || within != &expected_within {
            return Err(OrderError::InvalidEvent);
        }
        if let EventKind::Operation { seat, role, .. } = &event.kind
            && self.seats.get(seat) != Some(role)
        {
            return Err(OrderError::InvalidEvent);
        }
        meter.charge(WorkUnits(1)).map_err(OrderError::WorkStopped)?;
        if let Some(applied) = self.applied.get(&key.id) {
            if applied.payload != event.digest() {
                return Err(OrderError::InvalidEvent);
            }
            let mut outcome = applied.outcome.clone();
            outcome.replay = true;
            return Ok(OrderDispatch {
                effect: OperationalEffect::Observation(outcome.digest()),
                generated: Vec::new(),
                outcome,
                notices: Vec::new(),
            });
        }
        if event.at != state.now() {
            return Err(OrderError::UnalignedBoundary);
        }
        if event.at < self.cursor {
            return Err(OrderError::NonMonotonicTime);
        }
        if self.applied.len() >= self.limits.max_receipts {
            return Err(OrderError::ReceiptCapacity);
        }
        let before = PhysicalSnapshot::of(state);
        let mut candidate = self.clone();
        let mut native = state.clone();
        let mut control = adapter.clone();
        let mut dispatch = candidate.handle_new(
            &mut native, timeline, event, &mut control, allowance, meter,
        )?;
        if matches!(&dispatch.effect, OperationalEffect::PeriodClose(_))
            || !dispatch.effect.validates(before, &native)
        {
            return Err(OrderError::InvalidEffect);
        }
        dispatch.notices = candidate.notices.values()
            .filter(|notice| !self.notices.contains_key(&notice.id))
            .cloned().collect();
        dispatch.notices.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
        candidate.cursor = event.at;
        candidate.applied.insert(key.id, AppliedEvent {
            payload: event.digest(),
            outcome: dispatch.outcome.clone(),
        });
        let mut history = Encoder::new();
        history.field(candidate.history.as_bytes());
        history.field(event.digest().as_bytes());
        history.field(dispatch.outcome.digest().as_bytes());
        history.field(dispatch.effect.digest().as_bytes());
        history.field(control.digest().as_bytes());
        for generated in &dispatch.generated {
            history.field(generated.digest().as_bytes());
        }
        for notice in &dispatch.notices { history.field(notice.digest().as_bytes()); }
        candidate.history = Digest32::of("forl.native-order.history.v1", &history.into_bytes());
        // No fallible work remains. The enclosing native boundary may still
        // discard these owned clones if a later event or queue admission fails.
        *self = candidate;
        *state = native;
        *adapter = control;
        Ok(dispatch)
    }

    fn handle_new<'world, D: OrderAdapter<'world>>(
        &mut self,
        state: &mut OperationalState<'world>,
        timeline: &ObservationTimeline,
        event: &OrderEvent,
        adapter: &mut D,
        allowance: IrCost,
        meter: &mut dyn WorkMeter,
    ) -> Result<OrderDispatch, OrderError<D::Error>> {
        match &event.kind {
            EventKind::Operation { seat, op, .. } => {
                if timeline.now() != Some(event.at) {
                    return Err(OrderError::UnalignedBoundary);
                }
                self.operation(state, timeline, event, seat, op, adapter, allowance, meter)
            }
            EventKind::Execute { scope } => {
                self.run_scope(state, timeline, event, *scope, adapter, allowance, false, meter)
            }
            EventKind::Fallback { scope, seat, order } => {
                let current = self.scopes.get(scope).ok_or(OrderError::CatalogInvariant)?;
                if !current.pending_fallback.as_ref().is_some_and(|pending| &pending.id == order) {
                    return Ok(observation(self.outcome(
                        event, Some(seat.clone()), Some(order.clone()), Some(*scope), OrderStatus::Ignored,
                    )));
                }
                self.run_scope(state, timeline, event, *scope, adapter, allowance, false, meter)
            }
            EventKind::Renew { scope, seat, order } => {
                let active = self.scopes.get(scope).ok_or(OrderError::CatalogInvariant)?.active.as_ref();
                let Some(current) = self.book.get(order).cloned().filter(|current|
                    active == Some(order) && current.expires > event.at
                ) else {
                    return Ok(observation(self.outcome(
                        event, Some(seat.clone()), Some(order.clone()), Some(*scope), OrderStatus::Ignored,
                    )));
                };
                self.notice::<D::Error>(&current, event.at, OrderNoticeKind::Expiring)?;
                Ok(observation(self.outcome(
                    event, Some(seat.clone()), Some(order.clone()), Some(*scope), OrderStatus::Expiring,
                )))
            }
            EventKind::Expire { scope, seat, order } => {
                let active = self.scopes.get(scope).ok_or(OrderError::CatalogInvariant)?.active.as_ref();
                let Some(current) = self.book.get(order).cloned().filter(|current|
                    active == Some(order) && current.expires == event.at
                ) else {
                    return Ok(observation(self.outcome(
                        event, Some(seat.clone()), Some(order.clone()), Some(*scope), OrderStatus::Ignored,
                    )));
                };
                // No read of the unsealed current observation boundary here.
                self.apply_book::<D::Error>(&OrderReceipt {
                    seat: current.seat.clone(),
                    op: StandingOrderOp::Revoke { id: current.id.clone(), reason: "native-expiry".into() },
                })?;
                let state = self.scopes.get_mut(scope).ok_or(OrderError::CatalogInvariant)?;
                state.active = None;
                state.pending_fallback = Some(current.clone());
                self.notice::<D::Error>(&current, event.at, OrderNoticeKind::Expired)?;
                let generated = self.lifecycle_event(
                    &current, event.at, EventKind::Fallback {
                        scope: *scope, seat: seat.clone(), order: order.clone(),
                    },
                );
                let outcome = self.outcome(
                    event, Some(seat.clone()), Some(order.clone()), Some(*scope), OrderStatus::Expired,
                );
                Ok(OrderDispatch {
                    effect: OperationalEffect::Observation(outcome.digest()),
                    generated: vec![generated],
                    outcome,
                    notices: Vec::new(),
                })
            }
        }
    }

    /// Resolve only a fully admitted, owned operation to its trusted scope.
    /// The caller supplies the coordinator's server-held wake snapshot, never
    /// an actor-provided projection. A delayed move may use an older cutoff,
    /// while ownership, expiry and runtime capacity are checked at apply time.
    pub(crate) fn checked_operation_scope(
        &self,
        at: SimTimeNs,
        seat: &SeatId,
        snapshot: &ActorSnapshot,
        op: &StandingOrderOp,
    ) -> Result<OrderScope, OrderAdmissionError> {
        if at < self.cursor {
            return Err(OrderAdmissionError::TimeBeforeCursor);
        }
        if !self.seats.contains_key(seat) {
            return Err(OrderAdmissionError::UnknownSeat);
        }
        if snapshot.seat() != seat {
            return Err(OrderAdmissionError::Observation(ObserveError::AccessDenied));
        }
        if snapshot.world() != &self.world
            || snapshot.query().axis() != &TimeAxis::Sim(self.world.clone())
        {
            return Err(OrderAdmissionError::Observation(ObserveError::WrongWorld));
        }
        if snapshot.query().available_through() > at
            || snapshot.query().recorded_through() > at
        {
            return Err(OrderAdmissionError::Observation(ObserveError::QueryBeyondCursor));
        }
        let prepared = self.prepare_operation_with_snapshot(
            at, seat, op, || Ok(snapshot.clone()),
        )?;
        match prepared {
            StandingOrderOp::Install(order) => Ok(order.scope),
            StandingOrderOp::Replace { next, .. } => Ok(next.scope),
            StandingOrderOp::Revoke { id, .. } => self.book.get(&id)
                .or_else(|| self.pending_order(&id))
                .map(|order| order.scope)
                .ok_or(OrderAdmissionError::UnknownOrder),
        }
    }

    fn prepare_operation(
        &self,
        timeline: &ObservationTimeline,
        at: SimTimeNs,
        seat: &SeatId,
        op: &StandingOrderOp,
    ) -> Result<StandingOrderOp, OrderAdmissionError> {
        self.prepare_operation_with_snapshot(at, seat, op, || {
            self.snapshot(timeline, seat, at).map_err(OrderAdmissionError::Observation)
        })
    }

    /// Keep the existing precheck order and request a snapshot only for an
    /// install or replacement that reaches channel admission. Revocation must
    /// not acquire a new observation-read requirement.
    fn prepare_operation_with_snapshot(
        &self,
        at: SimTimeNs,
        seat: &SeatId,
        op: &StandingOrderOp,
        snapshot: impl FnOnce() -> Result<ActorSnapshot, OrderAdmissionError>,
    ) -> Result<StandingOrderOp, OrderAdmissionError> {
        match op {
            StandingOrderOp::Install(order) => {
                let scope = self.scopes.get(&order.scope).ok_or(OrderAdmissionError::UnknownScope)?;
                if scope.active.is_some() {
                    return Err(OrderAdmissionError::ScopeOccupied);
                }
                if scope.pending_fallback.as_ref().is_some_and(|pending| &pending.seat != seat) {
                    return Err(OrderAdmissionError::NotOwner);
                }
                let snapshot = snapshot()?;
                Ok(StandingOrderOp::Install(self.admit_order(order.clone(), seat, at, &snapshot)?))
            }
            StandingOrderOp::Replace { supersedes, next } => {
                let old = self.book.get(supersedes).ok_or(OrderAdmissionError::UnknownOrder)?;
                if &old.seat != seat {
                    return Err(OrderAdmissionError::NotOwner);
                }
                if old.scope != next.scope {
                    return Err(OrderAdmissionError::MalformedOrder);
                }
                let snapshot = snapshot()?;
                Ok(StandingOrderOp::Replace {
                    supersedes: supersedes.clone(),
                    next: self.admit_order(next.clone(), seat, at, &snapshot)?,
                })
            }
            StandingOrderOp::Revoke { id, reason } => {
                // An explicit owner response can retry a retained expired or
                // revoked fallback without reinstalling/reusing the old id.
                let old = self.book.get(id).or_else(|| self.pending_order(id))
                    .ok_or(OrderAdmissionError::UnknownOrder)?;
                if &old.seat != seat {
                    return Err(OrderAdmissionError::NotOwner);
                }
                if reason.len() > 4096 {
                    return Err(OrderAdmissionError::MalformedOrder);
                }
                Ok(op.clone())
            }
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is a separate declared input of the operation"
    )]
    fn operation<'world, D: OrderAdapter<'world>>(
        &mut self,
        state: &mut OperationalState<'world>,
        timeline: &ObservationTimeline,
        event: &OrderEvent,
        seat: &SeatId,
        op: &StandingOrderOp,
        adapter: &mut D,
        allowance: IrCost,
        meter: &mut dyn WorkMeter,
    ) -> Result<OrderDispatch, OrderError<D::Error>> {
        let op = match self.prepare_operation(timeline, event.at, seat, op) {
            Ok(op) => op,
            Err(error) => {
                let (id, scope) = match op {
                    StandingOrderOp::Install(order) => (Some(order.id.clone()), Some(order.scope)),
                    StandingOrderOp::Replace { next, .. } => (Some(next.id.clone()), Some(next.scope)),
                    // Never reveal another owner's scope or policy commitment
                    // while refusing a caller-authored reference to its id.
                    StandingOrderOp::Revoke { id, .. } => (Some(id.clone()), None),
                };
                let mut outcome = self.outcome(event, Some(seat.clone()), id, scope, OrderStatus::Refused);
                outcome.refusal = Some(error.public_refusal());
                return Ok(observation(outcome));
            }
        };
        let prior = match &op {
            StandingOrderOp::Revoke { id, .. } =>
                self.book.get(id).or_else(|| self.pending_order(id)).cloned(),
            _ => None,
        };
        let already_removed = matches!(&op, StandingOrderOp::Revoke { id, .. }
            if self.book.get(id).is_none());
        if !already_removed {
            self.apply_book::<D::Error>(&OrderReceipt { seat: seat.clone(), op: op.clone() })?;
        }
        match op {
            StandingOrderOp::Install(order) | StandingOrderOp::Replace { next: order, .. } => {
                let replaced = matches!(&event.kind, EventKind::Operation {
                    op: StandingOrderOp::Replace { .. }, ..
                });
                self.used_ids.insert(order.id.clone(), ());
                let scope = self.scopes.get_mut(&order.scope).ok_or(OrderError::CatalogInvariant)?;
                scope.active = Some(order.id.clone());
                // A fresh, fully admitted owner policy is an explicit response
                // to the hold. No old pending order may shadow its execution.
                scope.pending_fallback = None;
                scope.blocked = false;
                let mut generated = vec![self.lifecycle_event(
                    &order, order.expires, EventKind::Expire {
                        scope: order.scope, seat: order.seat.clone(), order: order.id.clone(),
                    },
                )];
                if order.renew_lead_ns.0 > 0 {
                    let at = SimTimeNs(order.expires.0 - order.renew_lead_ns.0);
                    if at <= event.at {
                        self.notice::<D::Error>(&order, event.at, OrderNoticeKind::Expiring)?;
                    } else {
                        generated.push(self.lifecycle_event(
                            &order, at, EventKind::Renew {
                                scope: order.scope, seat: order.seat.clone(), order: order.id.clone(),
                            },
                        ));
                    }
                }
                let outcome = self.outcome(
                    event, Some(seat.clone()), Some(order.id.clone()), Some(order.scope),
                    if replaced { OrderStatus::Replaced } else { OrderStatus::Installed },
                );
                Ok(OrderDispatch {
                    effect: OperationalEffect::Observation(outcome.digest()), generated, outcome,
                    notices: Vec::new(),
                })
            }
            StandingOrderOp::Revoke { .. } => {
                let old = prior.ok_or(OrderError::CatalogInvariant)?;
                let scope = self.scopes.get_mut(&old.scope).ok_or(OrderError::CatalogInvariant)?;
                scope.active = None;
                scope.pending_fallback = Some(old.clone());
                self.notice::<D::Error>(&old, event.at, OrderNoticeKind::Revoked)?;
                let mut dispatch = self.run_scope(
                    state, timeline, event, old.scope, adapter, allowance, true, meter,
                )?;
                dispatch.outcome.status = OrderStatus::Revoked;
                Ok(dispatch)
            }
        }
    }

    fn apply_book<E>(&mut self, receipt: &OrderReceipt) -> Result<(), OrderError<E>> {
        match self.book.apply(receipt) {
            Ok(true) => Ok(()),
            // Fresh ids and checked ownership make a swallowed or rejected
            // replay helper operation an internal invariant failure.
            _ => Err(OrderError::CatalogInvariant),
        }
    }

    fn pending_order(&self, id: &StandingOrderId) -> Option<&StandingOrder> {
        self.scopes.values().find_map(|scope|
            scope.pending_fallback.as_ref().filter(|order| &order.id == id)
        )
    }

    fn lifecycle_event(
        &self, _order: &StandingOrder, at: SimTimeNs, kind: EventKind,
    ) -> ScheduledEvent<OrderEvent> {
        OrderEvent { world: self.world.clone(), at, kind }.scheduled()
    }

    pub(super) fn outcome(
        &self,
        event: &OrderEvent,
        seat: Option<SeatId>,
        order: Option<StandingOrderId>,
        scope: Option<OrderScope>,
        status: OrderStatus,
    ) -> OrderOutcome {
        let mut request = Encoder::new();
        request.field(event.digest().as_bytes());
        if !matches!(&event.kind, EventKind::Operation { .. })
            && let Some(order) = order.as_ref().and_then(|id| self.book.get(id))
            && seat.as_ref() == Some(&order.seat)
        {
            order.canon(&mut request);
        }
        OrderOutcome {
            seat,
            order,
            request_digest: Digest32::of("forl.native-order.public-request.v1", &request.into_bytes()),
            scope,
            at: event.at,
            status,
            action_kind: None,
            refusal: None,
            blocked: status != OrderStatus::Refused
                && scope.is_some_and(|scope| self.is_blocked(scope)),
            replay: false,
        }
    }

    pub(super) fn notice<E>(
        &mut self,
        order: &StandingOrder,
        at: SimTimeNs,
        kind: OrderNoticeKind,
    ) -> Result<(), OrderError<E>> {
        let mut logical = Encoder::new();
        logical.field(self.world.as_str().as_bytes());
        order.seat.canon(&mut logical);
        order.scope.canon(&mut logical);
        order.id.canon(&mut logical);
        at.canon(&mut logical);
        encode_notice_kind(kind, &mut logical);
        let id = Digest32::of("forl.native-order.notice.v1", &logical.into_bytes());
        if self.emitted_notices.contains_key(&id) {
            return Ok(());
        }
        if self.emitted_notices.len() >= self.limits.max_receipts {
            return Err(OrderError::ReceiptCapacity);
        }
        if self.notices.len() >= self.limits.max_notices {
            return Err(OrderError::NoticeCapacity);
        }
        let ordinary_wake_requested = match kind {
            OrderNoticeKind::Escalated => true,
            OrderNoticeKind::Expiring => order.escalate_when.iter().any(|trigger|
                matches!(trigger, WakeTrigger::OrderExpiring { order: id } if id == &order.id)),
            OrderNoticeKind::FallbackFired { infeasible } => order.escalate_when.iter().any(|trigger|
                matches!(trigger, WakeTrigger::OrderFallbackFired { order: id, infeasible: wanted }
                    if id == &order.id && *wanted == infeasible)),
            _ => false,
        };
        let attention = match kind {
            OrderNoticeKind::Escalated => OrderNoticeAttention::Ordinary,
            OrderNoticeKind::FallbackFired { infeasible: false } => {
                if ordinary_wake_requested { OrderNoticeAttention::Ordinary }
                else { OrderNoticeAttention::Informational }
            }
            _ => OrderNoticeAttention::Mandatory,
        };
        self.notices.insert(id, OrderNotice {
            id, world: self.world.clone(), seat: order.seat.clone(), scope: order.scope,
            order: order.id.clone(), at, kind, attention, ordinary_wake_requested,
        });
        // A same-tick owner response can retry a fallback after acknowledging
        // its Class-7 notice. Preserve the occurrence identity so Class 9
        // cannot resurrect the exact notice in only one of the two inboxes.
        self.emitted_notices.insert(id, ());
        Ok(())
    }

    pub fn is_blocked(&self, scope: OrderScope) -> bool {
        // An unknown scope is never an implicit authorization.
        self.scopes.get(&scope).is_none_or(|state| state.blocked)
    }

    /// Whether an order, or the fallback of one that has ended, still has something to run in this scope.
    /// How much of `max_orders`, of `max_receipts` and of `max_notices` is used. The receipts of events and the notices ever emitted have the
    /// same cap, and the larger of the two counts.
    pub(crate) fn kept(&self) -> [usize; 3] {
        [self.used_ids.len(), self.applied.len().max(self.emitted_notices.len()), self.notices.len()]
    }

    pub fn holds(&self, scope: OrderScope) -> bool {
        self.scopes.get(&scope).is_some_and(|state| state.active.is_some() || state.pending_fallback.is_some())
    }

    pub fn notices(&self, seat: &SeatId) -> Vec<OrderNotice> {
        let mut notices: Vec<_> = self.notices.values()
            .filter(|notice| &notice.seat == seat).cloned().collect();
        notices.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
        notices
    }

    /// Only the host-authenticated owner can acknowledge. Unknown, already
    /// acknowledged and other-seat IDs all return false. This clears no block.
    pub fn acknowledge(
        &mut self, seat: &SeatId, id: Digest32,
    ) -> Result<bool, OrderAdmissionError> {
        if !self.seats.contains_key(seat) {
            return Err(OrderAdmissionError::UnknownSeat);
        }
        if self.notices.get(&id).is_some_and(|notice| &notice.seat == seat) {
            self.notices.remove(&id);
            let mut history = Encoder::new();
            history.field(self.history.as_bytes());
            seat.canon(&mut history);
            history.field(id.as_bytes());
            self.history = Digest32::of("forl.native-order.ack.v1", &history.into_bytes());
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Includes policy contents, pending fallbacks and native receipts. Never
    /// expose this evaluator commitment to an actor or another seat's notices.
    pub fn evaluator_digest(&self) -> Digest32 {
        // A new field does not compile until it is named here (RC-28).
        let Self { world, cursor, priority, seats, scopes: held, book, used_ids, applied, notices: open, emitted_notices, limits, history } = self;
        let OrderRuntimeLimits { max_orders, max_receipts, max_notices } = *limits;
        let mut out = Encoder::new();
        out.field(world.as_str().as_bytes());
        cursor.canon(&mut out);
        out.field(priority.digest().as_bytes());
        out.field(history.as_bytes());
        seats.canon(&mut out);
        for limit in [max_orders, max_receipts, max_notices] { out.field(&(limit as u64).to_le_bytes()); }
        out.field(book.digest().as_bytes());
        used_ids.write(&mut out);
        let mut scopes = Encoder::new();
        for state in held.values() {
            // Its digest stands for the definition, and the definition names the scope.
            let ScopeState { definition: _, definition_digest, active, pending_fallback, blocked, last_tick } = state;
            let mut row = Encoder::new();
            row.field(definition_digest.as_bytes());
            active.canon(&mut row);
            pending_fallback.canon(&mut row);
            blocked.canon(&mut row);
            last_tick.canon(&mut row);
            scopes.field(&row.into_bytes());
        }
        out.field(&scopes.into_bytes());
        applied.write(&mut out);
        let mut notices = Encoder::new();
        for notice in open.values() {
            notices.field(notice.digest().as_bytes());
        }
        out.field(&notices.into_bytes());
        emitted_notices.write(&mut out);
        Digest32::of("forl.native-order.runtime.provisional.v3", &out.into_bytes())
    }
}

pub(super) fn observation(outcome: OrderOutcome) -> OrderDispatch {
    OrderDispatch {
        effect: OperationalEffect::Observation(outcome.digest()),
        generated: Vec::new(),
        outcome,
        notices: Vec::new(),
    }
}

pub(super) fn encode_notice_kind(kind: OrderNoticeKind, out: &mut Encoder) {
    out.field(&[match kind {
        OrderNoticeKind::Expiring => 0,
        OrderNoticeKind::Expired => 1,
        OrderNoticeKind::Revoked => 2,
        OrderNoticeKind::Escalated => 3,
        OrderNoticeKind::Critical => 4,
        OrderNoticeKind::FallbackFired { infeasible: false } => 5,
        OrderNoticeKind::FallbackFired { infeasible: true } => 6,
    }]);
}
