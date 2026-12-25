//! One Class-9 admission path for direct moves and standing-order operations.
//!
//! Every submitted command shares a wake, batch cap, canonical move index and
//! successful-move resource ledger. Order admission uses the frozen wake;
//! application still checks the current native state. Generated lifecycle
//! events leave this runtime only with an accepted order operation.
//!
//! This is a trusted in-memory composition, not an ActorPort or authority grant.
//! The host authenticates seats, supplies complete resource claims and keeps
//! this runtime in its driver's isolated clone. Return only the sanitized
//! outcomes to actors. Publish generated events through the native scheduler's
//! candidate boundary, so a queue failure rolls back the operation as well.

use crate::OperationalState;
use crate::decisions::{
    DecisionAction, DecisionAdapter, DecisionAdmissionError, DecisionBatch, DecisionCoordinator,
    DecisionError, DecisionOutcome, DecisionRefusal, DecisionRequest, DecisionRoundError, DecisionSeat,
    MAX_CLAIMS_PER_MOVE, MoveFailure, QueuedDecision, ResourceClaim, WakeContext,
};
use crate::orders::{
    NativeOrderRuntime, OrderAdapter, OrderAdmissionError, OrderDispatch, OrderError,
    OrderEvent, OrderNotice, OrderOutcome, OrderRuntimeLimits, OrderSeat, ScopeDefinition,
};
use crate::scheduling::OperationalEffect;
use forl_clock::{EventKey, PriorityOrder, ScheduledEvent, WithinClass};
use forl_flowsheet::network::{WorkMeter, WorkUnits};
use forl_gym_contract::canon::Canon;
use forl_gym_contract::observation_types::{Digest32, Encoder, SeatId, SimTimeNs, WorldId};
use forl_gym_contract::FrozenObservationPages;
use forl_gym_contract::policy::{IrCost, OrderScope, StandingOrderOp};
use forl_observe::ObservationTimeline;
use std::collections::BTreeMap;

mod paging;
pub use paging::{ActorWake, WakeObservationError};

mod rounds;
pub use rounds::{CompletedWakeRound, WakeRound, WakeRoundError, WakeRoundLimits};
pub use rounds::recovery::{
    WakeCompletion, WakeRecoveryEffect, WakeRecoveryInput, WakeRecoveryLog,
    WakeRecoveryPolicy, WakeTimeoutReason,
};

/// Actor-authored commands carry no resource claims or authenticated identity.
#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
#[derive(Clone)]
pub enum NativeCommand<A> {
    Direct(A),
    Order(StandingOrderOp),
    /// A built-in no-op that never invokes control or order action handlers. It
    /// remains available when a wake only delivers mandatory owner notices.
    Abstain,
}

impl<A: DecisionAction> DecisionAction for NativeCommand<A> {
    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        match self {
            Self::Direct(action) => {
                out.field(&[0]);
                out.field(action.digest().as_bytes());
            }
            Self::Order(operation) => {
                out.field(&[1]);
                operation.canon(&mut out);
            }
            Self::Abstain => out.field(&[2]),
        }
        Digest32::of("forl.native-command.request.provisional.v1", &out.into_bytes())
    }
}

/// Trusted wake classification issued by the native wake router. This only
/// limits economic command admission; it is not an authority grant. The host
/// binds it to one successfully issued seat/wake context, never actor input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandAccess {
    economic_allowed: bool,
    budget_exhausted: bool,
}

impl CommandAccess {
    pub(crate) const fn ordinary() -> Self {
        Self { economic_allowed: true, budget_exhausted: false }
    }

    pub(crate) const fn notice_only(exhausted: bool) -> Self {
        Self { economic_allowed: false, budget_exhausted: exhausted }
    }

    pub const fn economic_allowed(&self) -> bool { self.economic_allowed }
    pub const fn budget_exhausted(&self) -> bool { self.budget_exhausted }

    fn digest(&self) -> Digest32 {
        let Self { economic_allowed, budget_exhausted } = *self;
        Digest32::of("forl.native-command.access.provisional.v1", &[
            u8::from(economic_allowed), u8::from(budget_exhausted),
        ])
    }
}

#[derive(Clone)]
struct IssuedCommandAccess {
    wake: Digest32,
    access: CommandAccess,
    // At most one immutable projection per registered seat. A later successful
    // wake replaces it; command submission or page reads never consume it.
    pages: Option<FrozenObservationPages>,
}

/// Trusted configuration covering every resource any action in the scope can
/// alter, including fallback/reference actions and control-only changes.
/// Direct adapters must return the same ResourceClaim keys for those resources.
/// Different actuator names may share a tank, unit or budget: actuator identity
/// alone is not a sufficient resource map. The runtime adds a scope claim so
/// even an installation with no immediate physical effect owns its control.
#[derive(Clone)]
pub struct CommandScope {
    pub definition: ScopeDefinition,
    pub claims: Vec<ResourceClaim>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandAdmissionError {
    Decision(DecisionAdmissionError),
    Order(OrderAdmissionError),
    /// A scope needs 1..MAX_CLAIMS_PER_MOVE physical claims; one slot is
    /// reserved for the runtime's own scope-control claim.
    InvalidScopeClaims { scope: OrderScope },
}

impl std::fmt::Display for CommandAdmissionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native command configuration refused: {self:?}")
    }
}
impl std::error::Error for CommandAdmissionError {}

/// Internal execution failures; never return these to an actor.
#[derive(Debug)]
pub enum CommandError<E> {
    Direct(E),
    Order(OrderError<E>),
}

impl<E: std::fmt::Debug> std::fmt::Display for CommandError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native command execution stopped: {self:?}")
    }
}
impl<E: std::fmt::Debug> std::error::Error for CommandError<E> {}

/// The effect and generated events are trusted scheduler output. Only outcome
/// and order_outcome are sanitized acknowledgements for the authenticated seat.
/// A refused order has no order_outcome or generated events; its original
/// refusal code, subcase and exit are retained in outcome.
pub struct CommandDispatch {
    pub effect: OperationalEffect,
    pub outcome: DecisionOutcome,
    pub order_outcome: Option<OrderOutcome>,
    pub generated: Vec<ScheduledEvent<OrderEvent>>,
    /// Only notices emitted by this accepted command. Replays and refusals
    /// carry no delivery outbox; pending acknowledgments remain in orders.
    pub notices: Vec<OrderNotice>,
}

/// Keep all of this owned state in the enclosing native driver's checkpoint.
/// C implements both native adapter traits over the same mutable control state,
/// with the same Error type. Each adapter digest must bind that complete state.
#[derive(Clone)]
pub struct NativeCommandRuntime<C> {
    decisions: DecisionCoordinator,
    orders: NativeOrderRuntime,
    control: C,
    claims: BTreeMap<OrderScope, Vec<ResourceClaim>>,
    allowance: IrCost,
    configuration: Digest32,
    access: BTreeMap<SeatId, Option<IssuedCommandAccess>>,
}

impl<C> NativeCommandRuntime<C> {
    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is a separate declared input of the operation"
    )]
    pub fn new(
        world: WorldId,
        start: SimTimeNs,
        priority: PriorityOrder,
        seats: Vec<DecisionSeat>,
        scopes: Vec<CommandScope>,
        limits: OrderRuntimeLimits,
        allowance: IrCost,
        control: C,
    ) -> Result<Self, CommandAdmissionError> {
        let access = seats.iter().map(|seat| (seat.seat.clone(), None)).collect();
        let order_seats = seats.iter().map(|seat| OrderSeat {
            seat: seat.seat.clone(), role: seat.role.clone(),
        }).collect();
        let decisions = DecisionCoordinator::new(world.clone(), start, priority.clone(), seats)
            .map_err(CommandAdmissionError::Decision)?;
        let orders = NativeOrderRuntime::new(
            world, start, priority, order_seats,
            scopes.iter().map(|scope| scope.definition.clone()).collect(), limits,
        ).map_err(CommandAdmissionError::Order)?;
        let mut claims = BTreeMap::new();
        for scope in scopes {
            if scope.claims.is_empty() || scope.claims.len() >= MAX_CLAIMS_PER_MOVE {
                return Err(CommandAdmissionError::InvalidScopeClaims { scope: scope.definition.scope });
            }
            let mut resources = scope.claims;
            resources.push(ResourceClaim(Digest32::of(
                "forl.native-command.scope-claim.v1", scope.definition.scope.0.as_bytes(),
            )));
            resources.sort();
            resources.dedup();
            claims.insert(scope.definition.scope, resources);
        }
        let mut config = Encoder::new();
        allowance.canon(&mut config);
        for (scope, resources) in &claims {
            let mut row = Encoder::new();
            scope.canon(&mut row);
            for resource in resources { row.field(resource.0.as_bytes()); }
            config.field(&row.into_bytes());
        }
        let configuration = Digest32::of(
            "forl.native-command.configuration.provisional.v1", &config.into_bytes(),
        );
        Ok(Self { decisions, orders, control, claims, allowance, configuration, access })
    }

    pub fn issue_wake(
        &mut self,
        timeline: &ObservationTimeline,
        seat: &SeatId,
        at: SimTimeNs,
    ) -> Result<WakeContext, DecisionAdmissionError> {
        self.issue_wake_with_access(timeline, seat, at, CommandAccess::ordinary())
    }

    /// Bind trusted command access only after the coordinator successfully
    /// freezes this wake. A failed or duplicate issuance cannot change access
    /// for an outstanding context, and the map never grows beyond its seats.
    pub fn issue_wake_with_access(
        &mut self,
        timeline: &ObservationTimeline,
        seat: &SeatId,
        at: SimTimeNs,
        access: CommandAccess,
    ) -> Result<WakeContext, DecisionAdmissionError> {
        let wake = self.decisions.issue_wake(timeline, seat, at)?;
        *self.access.get_mut(seat).expect("successfully issued wake has a registered seat") =
            Some(IssuedCommandAccess { wake: wake.id(), access, pages: None });
        Ok(wake)
    }

    /// Direct commands and order operations count toward this one whole-batch
    /// cap. The host must issue all same-tick wakes before executing any move.
    pub fn queue_batch<A: DecisionAction>(
        &mut self,
        seat: &SeatId,
        wake: Digest32,
        apply_at: SimTimeNs,
        requests: Vec<DecisionRequest<NativeCommand<A>>>,
    ) -> Result<Vec<ScheduledEvent<QueuedDecision<NativeCommand<A>>>>, DecisionAdmissionError> {
        self.decisions.queue_batch(seat, wake, apply_at, requests)
    }

    /// Admit one more move of an issued wake, for a harness that answers move
    /// by move in canonical order. See `DecisionCoordinator::queue_move`.
    pub fn queue_move<A: DecisionAction>(
        &mut self,
        seat: &SeatId,
        wake: Digest32,
        request: DecisionRequest<NativeCommand<A>>,
    ) -> Result<ScheduledEvent<QueuedDecision<NativeCommand<A>>>, DecisionAdmissionError> {
        self.decisions.queue_move(seat, wake, request)
    }

    /// Admit the complete same-time response cohort as one explicit
    /// zero-latency input. The host collects authenticated responses before
    /// calling this; the enclosing scheduler publishes all returned events in
    /// one OperationalInput transaction, independent of response arrival order.
    pub fn queue_round<A: DecisionAction>(
        &mut self,
        at: SimTimeNs,
        batches: Vec<DecisionBatch<NativeCommand<A>>>,
    ) -> Result<Vec<ScheduledEvent<QueuedDecision<NativeCommand<A>>>>, DecisionRoundError> {
        self.decisions.queue_round(at, batches)
    }

    /// Execute one scheduler-selected command. A normal refusal consumes only
    /// that move and leaves native/order/control state and lifecycle events
    /// untouched. Fatal errors leave the move available for boundary retry.
    pub fn execute<'world, A>(
        &mut self,
        state: &mut OperationalState<'world>,
        timeline: &ObservationTimeline,
        key: EventKey,
        within: &WithinClass,
        decision: &QueuedDecision<NativeCommand<A>>,
        meter: &mut dyn WorkMeter,
    ) -> Result<CommandDispatch, DecisionError<CommandError<<C as OrderAdapter<'world>>::Error>>>
    where
        A: DecisionAction,
        C: OrderAdapter<'world>
            + DecisionAdapter<'world, A, Error = <C as OrderAdapter<'world>>::Error>,
    {
        let access = self.access.get(&decision.identity().seat).and_then(Option::as_ref)
            .filter(|access| access.wake == decision.identity().wake)
            .ok_or(DecisionError::InvalidEvent)?;
        let mut candidate = CommandAttempt {
            orders: self.orders.clone(),
            control: self.control.clone(),
            claims: &self.claims,
            timeline,
            move_index: decision.identity().index,
            allowance: self.allowance,
            seat: &decision.identity().seat,
            access,
            output: OrderOutput::default(),
        };
        let dispatched = self.decisions.execute(
            state, timeline, key, within, decision, &mut candidate, meter,
        )?;
        // The coordinator has finished every fallible check and publishes this
        // candidate only for an accepted move. No event can escape a refusal.
        self.orders = candidate.orders;
        self.control = candidate.control;
        Ok(CommandDispatch {
            effect: dispatched.effect,
            outcome: dispatched.outcome,
            order_outcome: candidate.output.outcome,
            generated: candidate.output.generated,
            notices: candidate.output.notices,
        })
    }

    /// Autonomous Class-7 ticks and Class-1 lifecycle events still use the
    /// native order runtime. Raw Class-9 operations are rejected: callers must
    /// submit those through queue_batch, including revocation fallbacks.
    pub fn handle_order_event<'world>(
        &mut self,
        state: &mut OperationalState<'world>,
        timeline: &ObservationTimeline,
        key: EventKey,
        within: &WithinClass,
        event: &OrderEvent,
        meter: &mut dyn WorkMeter,
    ) -> Result<OrderDispatch, OrderError<<C as OrderAdapter<'world>>::Error>>
    where
        C: OrderAdapter<'world>,
    {
        if event.is_operation() {
            return Err(OrderError::InvalidEvent);
        }
        self.orders.handle(
            state, timeline, key, within, event, &mut self.control, self.allowance, meter,
        )
    }

    pub fn execution_event(
        &self, scope: OrderScope, at: SimTimeNs,
    ) -> Result<ScheduledEvent<OrderEvent>, OrderAdmissionError> {
        self.orders.execution_event(scope, at)
    }

    pub fn acknowledge(&mut self, seat: &SeatId, id: Digest32) -> Result<bool, OrderAdmissionError> {
        self.orders.acknowledge(seat, id)
    }

    pub fn decisions(&self) -> &DecisionCoordinator { &self.decisions }
    pub fn orders(&self) -> &NativeOrderRuntime { &self.orders }
    pub fn control(&self) -> &C { &self.control }

    /// Evaluator-only checkpoint. It includes the resource map and policy
    /// allowance as well as every pending decision, order and control change.
    pub fn evaluator_digest<'world>(&self) -> Digest32
    where
        C: OrderAdapter<'world>,
    {
        // A new field does not compile until it is named here (RC-28).
        // The configuration is the digest of the resource map and the allowance, which never change.
        let Self { decisions, orders, control, claims: _, allowance: _, configuration, access: granted } = self;
        let mut out = Encoder::new();
        out.field(decisions.evaluator_digest().as_bytes());
        out.field(orders.evaluator_digest().as_bytes());
        out.field(<C as OrderAdapter<'world>>::digest(control).as_bytes());
        out.field(configuration.as_bytes());
        let mut access = Encoder::new();
        for (seat, issued) in granted {
            let mut row = Encoder::new();
            seat.canon(&mut row);
            match issued {
                None => row.field(&[0]),
                Some(IssuedCommandAccess { wake, access, pages }) => {
                    row.field(&[1]);
                    row.field(wake.as_bytes());
                    row.field(access.digest().as_bytes());
                    match pages {
                        None => row.field(&[0]),
                        Some(pages) => {
                            row.field(&[1]);
                            row.field(pages.digest().as_bytes());
                        }
                    }
                }
            }
            access.field(&row.into_bytes());
        }
        out.field(&access.into_bytes());
        Digest32::of("forl.native-command.runtime.provisional.v1", &out.into_bytes())
    }
}

#[derive(Clone, Default)]
struct OrderOutput {
    outcome: Option<OrderOutcome>,
    generated: Vec<ScheduledEvent<OrderEvent>>,
    notices: Vec<OrderNotice>,
}

#[derive(Clone)]
struct CommandAttempt<'input, C> {
    orders: NativeOrderRuntime,
    control: C,
    claims: &'input BTreeMap<OrderScope, Vec<ResourceClaim>>,
    timeline: &'input ObservationTimeline,
    move_index: u32,
    allowance: IrCost,
    seat: &'input SeatId,
    access: &'input IssuedCommandAccess,
    output: OrderOutput,
}

impl<C> CommandAttempt<'_, C> {
    fn check_access<A>(
        &self, wake: &WakeContext, command: &NativeCommand<A>,
    ) -> Result<(), DecisionRefusal> {
        if wake.seat() != self.seat || wake.id() != self.access.wake {
            return Err(DecisionRefusal::PrecheckFailed);
        }
        if matches!(command, NativeCommand::Abstain) || self.access.access.economic_allowed() {
            return Ok(());
        }
        Err(if self.access.access.budget_exhausted() {
            DecisionRefusal::WakeBudgetExhausted
        } else {
            DecisionRefusal::PrecheckFailed
        })
    }
}

impl<'world, A, C> DecisionAdapter<'world, NativeCommand<A>> for CommandAttempt<'_, C>
where
    A: DecisionAction,
    C: OrderAdapter<'world>
        + DecisionAdapter<'world, A, Error = <C as OrderAdapter<'world>>::Error>,
{
    type Error = CommandError<<C as OrderAdapter<'world>>::Error>;

    fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.orders.evaluator_digest().as_bytes());
        out.field(<C as OrderAdapter<'world>>::digest(&self.control).as_bytes());
        out.field(<C as DecisionAdapter<'world, A>>::digest(&self.control).as_bytes());
        self.seat.canon(&mut out);
        out.field(self.access.wake.as_bytes());
        out.field(self.access.access.digest().as_bytes());
        match &self.output.outcome {
            None => out.field(&[0]),
            Some(outcome) => {
                out.field(&[1]);
                out.field(outcome.digest().as_bytes());
            }
        }
        let mut generated = Encoder::new();
        for event in &self.output.generated { generated.field(event.digest().as_bytes()); }
        out.field(&generated.into_bytes());
        let mut notices = Encoder::new();
        for notice in &self.output.notices { notices.field(notice.digest().as_bytes()); }
        out.field(&notices.into_bytes());
        Digest32::of("forl.native-command.attempt.provisional.v1", &out.into_bytes())
    }

    fn claims(
        &self,
        state: &OperationalState<'world>,
        wake: &WakeContext,
        command: &NativeCommand<A>,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ResourceClaim>, MoveFailure<Self::Error>> {
        self.check_access(wake, command).map_err(MoveFailure::Refused)?;
        match command {
            NativeCommand::Abstain => Ok(Vec::new()),
            NativeCommand::Direct(action) =>
                <C as DecisionAdapter<'world, A>>::claims(&self.control, state, wake, action, meter)
                    .map_err(direct_failure),
            NativeCommand::Order(operation) => {
                meter.charge(WorkUnits(1)).map_err(MoveFailure::Stopped)?;
                let scope = self.orders.checked_operation_scope(
                    state.now(), wake.seat(), wake.snapshot(), operation,
                ).map_err(|error| MoveFailure::Refused(
                    DecisionRefusal::StandingOrder(error.public_refusal()),
                ))?;
                self.claims.get(&scope).cloned()
                    .ok_or(MoveFailure::Fatal(CommandError::Order(OrderError::CatalogInvariant)))
            }
        }
    }

    fn apply(
        &mut self,
        state: &mut OperationalState<'world>,
        wake: &WakeContext,
        command: &NativeCommand<A>,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>> {
        self.check_access(wake, command).map_err(MoveFailure::Refused)?;
        match command {
            NativeCommand::Abstain => Ok(OperationalEffect::Observation(command.digest())),
            NativeCommand::Direct(action) =>
                <C as DecisionAdapter<'world, A>>::apply(&mut self.control, state, wake, action, meter)
                    .map_err(direct_failure),
            NativeCommand::Order(operation) => {
                let event = self.orders.operation_event(
                    state.now(), wake.seat(), self.move_index, operation.clone(),
                ).map_err(|error| MoveFailure::Refused(
                    DecisionRefusal::StandingOrder(error.public_refusal()),
                ))?;
                let dispatched = self.orders.handle(
                    state, self.timeline, event.key(), event.within(), event.payload(),
                    &mut self.control, self.allowance, meter,
                ).map_err(|error| match error {
                    OrderError::WorkStopped(stop) => MoveFailure::Stopped(stop),
                    error => MoveFailure::Fatal(CommandError::Order(error)),
                })?;
                if let Some(refusal) = dispatched.outcome.refusal() {
                    return Err(MoveFailure::Refused(DecisionRefusal::StandingOrder(refusal)));
                }
                self.output.outcome = Some(dispatched.outcome);
                self.output.generated = dispatched.generated;
                self.output.notices = dispatched.notices;
                Ok(dispatched.effect)
            }
        }
    }
}

fn direct_failure<E>(failure: MoveFailure<E>) -> MoveFailure<CommandError<E>> {
    match failure {
        MoveFailure::Refused(refusal) => MoveFailure::Refused(refusal),
        MoveFailure::Stopped(stop) => MoveFailure::Stopped(stop),
        MoveFailure::Fatal(error) => MoveFailure::Fatal(CommandError::Direct(error)),
    }
}

#[cfg(test)]
mod tests;
