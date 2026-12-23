use super::*;
use forl_gym_contract::policy::{self, Comparison};

const MAX_SEATS: usize = 128;
const MAX_SCOPES: usize = 64;
const MAX_ACTIONS: usize = 128;
const MAX_CHANNELS: usize = 64;
const MAX_CRITICAL: usize = 64;
const MAX_TERMS: usize = 64;
const MAX_BODY_BYTES: usize = 4096;

impl NativeOrderRuntime {
    pub fn new(
        world: WorldId,
        start: SimTimeNs,
        priority: PriorityOrder,
        seats: Vec<OrderSeat>,
        scopes: Vec<ScopeDefinition>,
        limits: OrderRuntimeLimits,
    ) -> Result<Self, OrderAdmissionError> {
        if seats.len() > MAX_SEATS || scopes.len() > MAX_SCOPES
            || limits.max_orders == 0 || limits.max_receipts == 0 || limits.max_notices == 0
        {
            return Err(OrderAdmissionError::InvalidConfiguration);
        }
        let mut registered = BTreeMap::new();
        for seat in seats {
            priority.role_rank(&seat.role).map_err(|_| OrderAdmissionError::UnknownRole)?;
            if registered.insert(seat.seat, seat.role).is_some() {
                return Err(OrderAdmissionError::DuplicateSeat);
            }
        }
        let mut catalog = BTreeMap::new();
        let mut actuator_owner = BTreeMap::new();
        for definition in scopes {
            validate_definition(&definition, &registered)?;
            let actuators: BTreeSet<_> = definition.actions.iter()
                .chain([&definition.fallback_action, &definition.reference_action])
                .map(|action| action.actuator.clone()).collect();
            for actuator in actuators {
                if actuator_owner.insert(actuator, definition.scope).is_some() {
                    return Err(OrderAdmissionError::ActuatorOverlap);
                }
            }
            let scope = definition.scope;
            let mut fixed = Encoder::new();
            encode_definition(&definition, &mut fixed);
            if catalog.insert(scope, ScopeState {
                definition: Arc::new(definition),
                definition_digest: Digest32::of("forl.native-order.scope-definition.provisional.v1", &fixed.into_bytes()),
                active: None,
                pending_fallback: None,
                blocked: false,
                last_tick: None,
            }).is_some() {
                return Err(OrderAdmissionError::DuplicateScope);
            }
        }
        let mut initial = Encoder::new();
        initial.field(world.as_str().as_bytes());
        initial.field(&start.0.to_le_bytes());
        initial.field(priority.digest().as_bytes());
        Ok(Self {
            world,
            cursor: start,
            priority,
            seats: registered,
            scopes: catalog,
            book: OrderBook::default(),
            used_ids: History::new("forl.native-order.used-ids.provisional.v1"),
            applied: History::new("forl.native-order.applied.provisional.v1"),
            notices: BTreeMap::new(),
            emitted_notices: History::new("forl.native-order.emitted-notices.provisional.v1"),
            limits,
            history: Digest32::of("forl.native-order.genesis.v1", &initial.into_bytes()),
        })
    }

    pub(super) fn admit_order(
        &self,
        mut order: StandingOrder,
        seat: &SeatId,
        at: SimTimeNs,
        snapshot: &ActorSnapshot,
    ) -> Result<StandingOrder, OrderAdmissionError> {
        if order.seat != *seat {
            return Err(OrderAdmissionError::NotOwner);
        }
        let scope = self.scopes.get(&order.scope).ok_or(OrderAdmissionError::UnknownScope)?;
        let definition = &scope.definition;
        if !definition.seats.contains(seat) {
            return Err(OrderAdmissionError::ScopeDenied);
        }
        if self.used_ids.contains_key(&order.id) {
            return Err(OrderAdmissionError::OrderIdUsed);
        }
        if self.used_ids.len() >= self.limits.max_orders {
            return Err(OrderAdmissionError::OrderLimit);
        }
        if !order.rule.counters.is_empty() {
            return Err(OrderAdmissionError::UnsupportedCounter);
        }
        if order.limits != definition.limits {
            return Err(OrderAdmissionError::WrongEnvelope);
        }
        if order.fallback != definition.fallback {
            return Err(OrderAdmissionError::WrongFallback);
        }
        if order.rule.inputs.len() > MAX_CHANNELS || order.rule.outputs.len() > MAX_ACTIONS
            || order.rule.rules.len() > policy::MAX_RULES
            || order.escalate_when.len() > MAX_CRITICAL || order.critical.len() > MAX_CRITICAL
            || order.renew_lead_ns.0 < 0
            || order.expires.0.checked_sub(order.renew_lead_ns.0).is_none()
        {
            return Err(OrderAdmissionError::MalformedOrder);
        }
        let inputs: BTreeSet<_> = order.rule.inputs.iter().cloned().collect();
        let outputs: BTreeSet<_> = order.rule.outputs.iter().cloned().collect();
        if inputs.len() != order.rule.inputs.len() || outputs.len() != order.rule.outputs.len() {
            return Err(OrderAdmissionError::MalformedOrder);
        }
        let visible: BTreeSet<_> = snapshot.channels().iter().map(|(id, _)| id.clone()).collect();
        if inputs.iter().any(|channel|
            !definition.domains.contains_key(channel) || !visible.contains(channel)
        ) {
            return Err(OrderAdmissionError::UnknownChannel);
        }
        for rule in &order.rule.rules {
            validate_guard(&rule.guard, &definition.domains)?;
            if !outputs.contains(&rule.action.actuator)
                || !definition.actions.contains(&rule.action)
            {
                return Err(OrderAdmissionError::UndeclaredAction);
            }
        }
        if outputs.iter().any(|actuator|
            !definition.actions.iter().any(|action| &action.actuator == actuator)
        ) {
            return Err(OrderAdmissionError::UndeclaredAction);
        }
        for trigger in &order.escalate_when {
            match trigger {
                WakeTrigger::MarketBand { .. } => {
                    let guard = trigger_guard(trigger).ok_or(OrderAdmissionError::UnsupportedTrigger)?;
                    validate_guard(&guard, &definition.domains)?;
                    if guard.comparisons.iter().flat_map(|comparison| &comparison.terms)
                        .any(|(channel, _)| !visible.contains(channel))
                    {
                        return Err(OrderAdmissionError::UnknownChannel);
                    }
                }
                WakeTrigger::OrderExpiring { order: id }
                | WakeTrigger::OrderFallbackFired { order: id, .. } if id == &order.id => {}
                _ => return Err(OrderAdmissionError::UnsupportedTrigger),
            }
        }
        let critical: Vec<_> = definition.critical.iter().map(|trigger| trigger.reference).collect();
        if order.critical.iter().any(|reference| !critical.contains(reference))
            || definition.critical.iter().flat_map(|trigger| &trigger.guard.comparisons)
                .flat_map(|comparison| &comparison.terms)
                .any(|(channel, _)| !visible.contains(channel))
        {
            return Err(OrderAdmissionError::UnknownChannel);
        }
        // All vectors are bounded before the canonical cost/satisfiability
        // checks. The returned order includes every mandatory critical trigger.
        order = policy::admit(order, policy::AdmissionContext {
            now: at,
            domains: &definition.domains,
            critical: &critical,
        }).map_err(OrderAdmissionError::Policy)?.order().clone();
        Ok(order)
    }
}

fn validate_definition(
    definition: &ScopeDefinition,
    seats: &BTreeMap<SeatId, String>,
) -> Result<(), OrderAdmissionError> {
    if definition.seats.is_empty() || definition.seats.iter().any(|seat| !seats.contains_key(seat))
        || definition.domains.len() > MAX_CHANNELS
        || definition.actions.is_empty() || definition.actions.len() > MAX_ACTIONS
        || definition.critical.len() > MAX_CRITICAL
    {
        return Err(OrderAdmissionError::InvalidConfiguration);
    }
    for domain in definition.domains.values() {
        if let (Some(lo), Some(hi)) = (domain.lo, domain.hi)
            && !lo.checked_sub(hi).ok().is_some_and(|difference| difference.num() <= 0)
        {
            return Err(OrderAdmissionError::InvalidConfiguration);
        }
    }
    for action in definition.actions.iter()
        .chain([&definition.fallback_action, &definition.reference_action])
    {
        if action.body.schema.is_empty() || action.body.schema.len() > 128
            || action.body.bytes.len() > MAX_BODY_BYTES
        {
            return Err(OrderAdmissionError::InvalidConfiguration);
        }
    }
    let mut critical = BTreeSet::new();
    for trigger in &definition.critical {
        if !critical.insert(trigger.reference) {
            return Err(OrderAdmissionError::InvalidConfiguration);
        }
        validate_guard(&trigger.guard, &definition.domains)?;
    }
    Ok(())
}

fn validate_guard(guard: &Guard, domains: &ChannelDomains) -> Result<(), OrderAdmissionError> {
    if guard.comparisons.len() > policy::MAX_COMPARISONS_PER_GUARD
        || guard.comparisons.iter().any(|comparison| comparison.terms.len() > MAX_TERMS)
    {
        return Err(OrderAdmissionError::MalformedOrder);
    }
    if guard.comparisons.iter().flat_map(|comparison| &comparison.terms)
        .any(|(channel, _)| !domains.contains_key(channel))
    {
        return Err(OrderAdmissionError::UnknownChannel);
    }
    Ok(())
}

pub(super) fn trigger_guard(trigger: &WakeTrigger) -> Option<Guard> {
    let WakeTrigger::MarketBand { series, band } = trigger else { return None };
    let channel = ChannelRef::parse(series.as_str())?;
    Some(Guard {
        comparisons: band.bounds.iter().map(|(op, rhs)| Comparison {
            terms: vec![(channel.clone(), forl_gym_contract::observation_types::Rational::from_int(1))],
            op: *op,
            rhs: *rhs,
        }).collect(),
    })
}

pub(super) fn encode_definition(definition: &ScopeDefinition, out: &mut Encoder) {
    definition.scope.canon(out);
    definition.seats.canon(out);
    let mut domains = Encoder::new();
    for (channel, domain) in &definition.domains {
        let mut row = Encoder::new();
        channel.canon(&mut row);
        domain.lo.canon(&mut row);
        domain.hi.canon(&mut row);
        domain.integer.canon(&mut row);
        domain.max_age_ns.canon(&mut row);
        domains.field(&row.into_bytes());
    }
    out.field(&domains.into_bytes());
    definition.actions.canon(out);
    definition.limits.canon(out);
    definition.fallback.canon(out);
    definition.fallback_action.canon(out);
    definition.reference_action.canon(out);
    let mut critical = Encoder::new();
    for trigger in &definition.critical {
        let mut row = Encoder::new();
        trigger.reference.canon(&mut row);
        trigger.guard.canon(&mut row);
        critical.field(&row.into_bytes());
    }
    out.field(&critical.into_bytes());
}
