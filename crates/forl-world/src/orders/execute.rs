use super::*;
use super::catalog::trigger_guard;
use super::runtime::observation;
use crate::scheduling::PhysicalSnapshot;
use forl_flowsheet::network::WorkUnits;
use forl_gym_contract::observation_types::{AsOf, KnowledgeState, Rational, TimeAxis};
use forl_gym_contract::policy::eval_guard_checked;

impl NativeOrderRuntime {
    pub(super) fn snapshot(
        &self,
        timeline: &ObservationTimeline,
        seat: &SeatId,
        at: SimTimeNs,
    ) -> Result<ActorSnapshot, ObserveError> {
        if timeline.world() != &self.world {
            return Err(ObserveError::WrongWorld);
        }
        if timeline.now() != Some(at) {
            return Err(ObserveError::BoundaryNotReleased);
        }
        let query = AsOf::at(TimeAxis::Sim(self.world.clone()), at)
            .map_err(|_| ObserveError::BoundaryNotReleased)?;
        timeline.observe(seat, &query)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is a separate declared input of the operation"
    )]
    pub(super) fn run_scope<'world, D: OrderAdapter<'world>>(
        &mut self,
        native: &mut OperationalState<'world>,
        timeline: &ObservationTimeline,
        event: &OrderEvent,
        scope_id: OrderScope,
        adapter: &mut D,
        allowance: IrCost,
        force_fallback: bool,
        meter: &mut dyn WorkMeter,
    ) -> Result<OrderDispatch, OrderError<D::Error>> {
        let scope = self.scopes.get(&scope_id).ok_or(OrderError::CatalogInvariant)?.clone();
        let order = scope.pending_fallback.clone().or_else(||
            scope.active.as_ref().and_then(|id| self.book.get(id)).cloned()
        );
        let Some(order) = order else {
            return Ok(observation(self.outcome(
                event, None, None, Some(scope_id), OrderStatus::Ignored,
            )));
        };
        if !force_fallback && scope.last_tick == Some(event.at) {
            return Ok(observation(self.outcome(
                event, Some(order.seat.clone()), Some(order.id.clone()), Some(scope_id),
                OrderStatus::Ignored,
            )));
        }
        // Installed orders generated a Class-1 expiry event. If the host tries
        // to execute before handling it, fail closed; never run an expired rule.
        if scope.pending_fallback.is_none() && order.expires <= event.at {
            return Err(OrderError::InvalidEvent);
        }
        if timeline.now() != Some(event.at) {
            return Err(OrderError::UnalignedBoundary);
        }
        let snapshot = self.snapshot(timeline, &order.seat, event.at)
            .map_err(|_| OrderError::UnalignedBoundary)?;
        let values: BTreeMap<ChannelRef, KnowledgeState<Rational>> = snapshot.channels().iter()
            .map(|(channel, value)| (channel.clone(), value.state.clone())).collect();
        let definition = &scope.definition;
        let mut fallback = force_fallback || scope.pending_fallback.is_some() || scope.blocked;
        let mut selected = None;

        // Mandatory catalog guards are evaluated even with zero policy
        // allowance. They consume real work but cannot be removed by an author.
        for critical in &definition.critical {
            meter.charge(WorkUnits(guard_cost(&critical.guard))).map_err(OrderError::WorkStopped)?;
            match eval_guard_checked(&critical.guard, &values, &definition.domains) {
                Ok(true) => {
                    self.notice::<D::Error>(&order, event.at, OrderNoticeKind::Critical)?;
                    fallback = true;
                }
                Ok(false) => {}
                Err(_) => fallback = true,
            }
        }
        // The supported channel triggers issue owner notices. Unknown trigger
        // inputs require fallback; they never become a false predicate that
        // permits a later unconditional action to execute.
        for trigger in &order.escalate_when {
            if let Some(guard) = trigger_guard(trigger) {
                meter.charge(WorkUnits(guard_cost(&guard))).map_err(OrderError::WorkStopped)?;
                match eval_guard_checked(&guard, &values, &definition.domains) {
                    Ok(true) => {
                        self.notice::<D::Error>(&order, event.at, OrderNoticeKind::Escalated)?;
                    }
                    Ok(false) => {}
                    Err(_) => fallback = true,
                }
            }
        }
        if scope.blocked && !force_fallback {
            // A later tick or acknowledged notice is not an owner response.
            // Mandatory notices above remain active while only the checked
            // reference hold may execute. Explicit owner operations resolve it.
            self.scopes.get_mut(&scope_id).ok_or(OrderError::CatalogInvariant)?
                .last_tick = Some(event.at);
            self.notice::<D::Error>(
                &order, event.at, OrderNoticeKind::FallbackFired { infeasible: true },
            )?;
            let reference = &definition.reference_action;
            if let Some(effect) = attempt(
                native, adapter, &order, reference, OrderActionKind::Reference, meter,
            )? {
                let outcome = self.execution_outcome(
                    event, &order, Some((OrderActionKind::Reference, reference)), OrderStatus::Executed,
                );
                return Ok(OrderDispatch { effect, generated: Vec::new(), outcome, notices: Vec::new() });
            }
            return Ok(observation(self.execution_outcome(event, &order, None, OrderStatus::Blocked)));
        }
        if !fallback {
            let limit = allowance.0.min(order.cost_bound.0);
            let mut spent = 0u64;
            for (index, rule) in order.rule.rules.iter().enumerate() {
                // This is PolicyIr's declared per-rule/comparison/term model.
                // Precharging its bound keeps evaluation independent of any
                // host clock and never treats uncharged work as free.
                let cost = guard_cost(&rule.guard);
                if cost > limit.saturating_sub(spent) {
                    fallback = true;
                    break;
                }
                spent += cost;
                meter.charge(WorkUnits(cost)).map_err(OrderError::WorkStopped)?;
                match eval_guard_checked(&rule.guard, &values, &definition.domains) {
                    Ok(true) => {
                        selected = Some((OrderActionKind::Rule { index: index as u32 }, rule.action.clone()));
                        break;
                    }
                    Ok(false) => {}
                    Err(_) => {
                        fallback = true;
                        break;
                    }
                }
            }
        }

        self.scopes.get_mut(&scope_id).ok_or(OrderError::CatalogInvariant)?
            .last_tick = Some(event.at);
        if !fallback && let Some((kind, action)) = selected
            && let Some(effect) = attempt(native, adapter, &order, &action, kind, meter)? {
                let state = self.scopes.get_mut(&scope_id).ok_or(OrderError::CatalogInvariant)?;
                state.blocked = false;
                state.pending_fallback = None;
                let outcome = self.execution_outcome(event, &order, Some((kind, &action)), OrderStatus::Executed);
                return Ok(OrderDispatch { effect, generated: Vec::new(), outcome, notices: Vec::new() });
            }
            // A current envelope/feasibility refusal of a selected rule does not
            // mutate native state. Its checked fallback gets a separate attempt.

        let action = &definition.fallback_action;
        if let Some(effect) = attempt(
            native, adapter, &order, action, OrderActionKind::Fallback, meter,
        )? {
            self.notice::<D::Error>(&order, event.at, OrderNoticeKind::FallbackFired { infeasible: false })?;
            let state = self.scopes.get_mut(&scope_id).ok_or(OrderError::CatalogInvariant)?;
            state.blocked = false;
            state.pending_fallback = None;
            let outcome = self.execution_outcome(
                event, &order, Some((OrderActionKind::Fallback, action)), OrderStatus::Executed,
            );
            return Ok(OrderDispatch { effect, generated: Vec::new(), outcome, notices: Vec::new() });
        }

        // A failed fallback is not permission to act. Preserve it for a later
        // checked retry, constrain the scope, and retain the mandatory notice.
        self.notice::<D::Error>(&order, event.at, OrderNoticeKind::FallbackFired { infeasible: true })?;
        let state = self.scopes.get_mut(&scope_id).ok_or(OrderError::CatalogInvariant)?;
        state.blocked = true;
        state.pending_fallback = Some(order.clone());
        let reference = &definition.reference_action;
        if let Some(effect) = attempt(
            native, adapter, &order, reference, OrderActionKind::Reference, meter,
        )? {
            // A checked reference hold does not resolve the failed fallback.
            let outcome = self.execution_outcome(
                event, &order, Some((OrderActionKind::Reference, reference)), OrderStatus::Executed,
            );
            return Ok(OrderDispatch { effect, generated: Vec::new(), outcome, notices: Vec::new() });
        }
        // Both attempts refused: the physical/control clones are unchanged.
        // The accepted observation effect records the blocked scope and notice.
        let outcome = self.execution_outcome(event, &order, None, OrderStatus::Blocked);
        Ok(observation(outcome))
    }

    fn execution_outcome(
        &self,
        event: &OrderEvent,
        order: &StandingOrder,
        action: Option<(OrderActionKind, &BoundedAction)>,
        status: OrderStatus,
    ) -> OrderOutcome {
        let mut outcome = self.outcome(
            event, Some(order.seat.clone()), Some(order.id.clone()), Some(order.scope), status,
        );
        let mut request = Encoder::new();
        request.field(event.digest().as_bytes());
        order.canon(&mut request);
        match action {
            Some((kind, action)) => {
                encode_action_kind(Some(kind), &mut request);
                action.canon(&mut request);
                outcome.action_kind = Some(kind);
            }
            None => {
                encode_action_kind(None, &mut request);
                // The owner knows these declared catalog actions. No current
                // physical value, private snapshot or evaluation hash enters.
                if let Some(scope) = self.scopes.get(&order.scope) {
                    scope.definition.fallback_action.canon(&mut request);
                    scope.definition.reference_action.canon(&mut request);
                }
            }
        }
        outcome.request_digest = Digest32::of("forl.native-order.public-action.v1", &request.into_bytes());
        outcome
    }
}

fn guard_cost(guard: &Guard) -> u64 {
    // Catalog/admission bounded the vector dimensions before execution.
    1 + guard.comparisons.iter().map(|comparison| 1 + comparison.terms.len() as u64).sum::<u64>()
}

/// At most one accepted native effect escapes a sequence of attempts. A
/// refused or fatal callback can mutate its local clones without affecting the
/// next fallback attempt or the caller. Native receipt validation is shared
/// with the scheduler, not copied into a second implementation.
fn attempt<'world, D: OrderAdapter<'world>>(
    state: &mut OperationalState<'world>,
    adapter: &mut D,
    order: &StandingOrder,
    action: &BoundedAction,
    kind: OrderActionKind,
    meter: &mut dyn WorkMeter,
) -> Result<Option<OperationalEffect>, OrderError<D::Error>> {
    meter.charge(WorkUnits(1)).map_err(OrderError::WorkStopped)?;
    let before = PhysicalSnapshot::of(state);
    let mut candidate = state.clone();
    let mut control = adapter.clone();
    match control.apply(&mut candidate, order, action, kind, meter) {
        Ok(effect) => {
            if matches!(&effect, OperationalEffect::PeriodClose(_)) || !effect.validates(before, &candidate) {
                return Err(OrderError::InvalidEffect);
            }
            *state = candidate;
            *adapter = control;
            Ok(Some(effect))
        }
        Err(MoveFailure::Refused(_)) => Ok(None),
        Err(MoveFailure::Stopped(stop)) => Err(OrderError::WorkStopped(stop)),
        Err(MoveFailure::Fatal(error)) => Err(OrderError::Adapter(error)),
    }
}
