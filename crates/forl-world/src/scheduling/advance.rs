use super::{
    AdvanceBudget, AdvanceError, AdvanceReport, BudgetKind, EventKey, OperationalDriver,
    OperationalEffect,
    OperationalSimulation, ScheduledBoundaryReceipt, ScheduledBoundaryResult, ScheduledEventResult,
    SimTimeNs, WakeAdvanceReport, WakeAdvanceStop, WorkMeter, effect::PhysicalSnapshot, receipt,
};
use forl_flowsheet::network::WorkUnits;
use forl_clock::PriorityClass;

impl<'world, D: OperationalDriver<'world>> OperationalSimulation<'world, D> {
    /// Advance to a caller-supplied inclusive boundary horizon. Physics covers
    /// half-open intervals; all queued events at the horizon are then drained.
    ///
    /// Each boundary is one in-memory transaction. A failing event rolls back
    /// its preceding tentative interval and all events in that boundary. Earlier
    /// accepted boundaries remain committed and are retained in the report.
    /// This intentionally does not implement the full gym's per-move rejection
    /// semantics. The driver is trusted and must satisfy its isolation contract.
    pub fn advance_until(
        &mut self,
        stop: SimTimeNs,
        budget: AdvanceBudget,
        meter: &mut dyn WorkMeter,
    ) -> AdvanceReport<D::Error> {
        self.advance_with_stop(stop, budget, meter, false).advance
    }

    /// Advance through the next accepted boundary containing a Class-8 wake,
    /// or through the inclusive horizon if no wake is encountered.
    ///
    /// This is a trusted native boundary operation, not an external actor
    /// yield. The complete boundary, including generated Class-9 moves, is
    /// drained and accepted before returning. A failed boundary cannot publish
    /// a wake. Dynamically generated wakes are detected in the accepted event
    /// trace, and all work and event/boundary caps remain cumulative.
    ///
    /// The embedded report retains the requested horizon in `until`; an early
    /// successful wake stop is identified by `reason`, not by `is_complete()`.
    pub fn advance_to_wake_boundary(
        &mut self,
        horizon: SimTimeNs,
        budget: AdvanceBudget,
        meter: &mut dyn WorkMeter,
    ) -> WakeAdvanceReport<D::Error> {
        self.advance_with_stop(horizon, budget, meter, true)
    }

    fn advance_with_stop(
        &mut self,
        stop: SimTimeNs,
        budget: AdvanceBudget,
        meter: &mut dyn WorkMeter,
        stop_after_wake: bool,
    ) -> WakeAdvanceReport<D::Error> {
        let mut report = AdvanceReport {
            from: self.now(),
            until: stop,
            reached: self.now(),
            boundaries: Vec::new(),
            boundaries_attempted: 0,
            events_attempted: 0,
            halt: None,
        };
        if stop < self.now() {
            report.halt = Some(AdvanceError::StopBeforeNow {
                now: self.now(),
                stop,
            });
            return WakeAdvanceReport { advance: report, reason: None };
        }
        let mut reason = None;
        while self.now() < stop || self.queue.next_time() == Some(self.now()) {
            if report.boundaries_attempted >= budget.max_boundaries {
                report.halt = Some(AdvanceError::BudgetExhausted {
                    at: self.now(),
                    kind: BudgetKind::Boundaries,
                });
                break;
            }
            // Checked by the cap before incrementing, including u64::MAX.
            report.boundaries_attempted += 1;
            match self.advance_boundary(stop, budget, &mut report.events_attempted, meter) {
                Ok(boundary) => {
                    let has_wake = stop_after_wake && boundary.events.iter().any(|event|
                        event.key.class == PriorityClass::Wake
                    );
                    report.boundaries.push(boundary);
                    if has_wake {
                        reason = Some(WakeAdvanceStop::Wake { at: self.now() });
                        break;
                    }
                }
                Err(error) => {
                    report.halt = Some(error);
                    break;
                }
            }
        }
        report.reached = self.now();
        if report.halt.is_none() && reason.is_none() {
            reason = Some(WakeAdvanceStop::Horizon);
        }
        WakeAdvanceReport { advance: report, reason }
    }

    fn advance_boundary(
        &mut self,
        stop: SimTimeNs,
        budget: AdvanceBudget,
        events_attempted: &mut u64,
        meter: &mut dyn WorkMeter,
    ) -> Result<ScheduledBoundaryResult, AdvanceError<D::Error>> {
        let start = self.now();
        // An event already due at start needs no new physics or clock advance.
        let clock = if self.queue.next_time() == Some(start) {
            None
        } else {
            self.clocks
                .next_through(start, stop)
                .map_err(AdvanceError::Clock)?
        };
        let mut end = clock
            .as_ref()
            .map_or(stop, |boundary| boundary.at.min(stop));
        if let Some(event_time) = self.queue.next_time() {
            end = end.min(event_time);
        }
        // All scheduling work and native numerical work use the same external
        // meter. No clone/refund of the meter accompanies a physical rollback.
        meter
            .charge(WorkUnits(1))
            .map_err(|source| AdvanceError::WorkStopped { at: end, source })?;

        // Due same-time events run first: they may replace a process card or
        // change its phase law. Query only when a positive interval is next.
        if end > start {
            if let Some(boundary) = self.driver
                .next_interval_boundary(&self.state, meter)
                .map_err(|source| AdvanceError::Driver {
                    at: start,
                    event: None,
                    source,
                })?
            {
                if boundary <= start {
                    return Err(AdvanceError::InvalidPhysicalBoundary {
                        now: start,
                        boundary,
                    });
                }
                end = end.min(boundary);
            }
        }
        let clocks = clock
            .filter(|boundary| boundary.at == end)
            .map_or_else(Vec::new, |boundary| boundary.clocks);

        let mut state = self.state.clone();
        let mut driver = self.driver.clone();
        let mut queue = self.queue.clone();
        let interval = if end > start {
            let before = PhysicalSnapshot::of(&state);
            let result = driver
                .settle_interval(&mut state, end, meter)
                .map_err(|source| AdvanceError::Driver {
                    at: end,
                    event: None,
                    source,
                })?;
            let r = &result.receipt;
            if r.start() != start
                || r.end() != end
                || r.before_state() != before.state
                || r.previous() != before.head
                || r.after_state() != state.digest()
                || r.digest() != state.head()
                || state.now() != end
                || before.steps.checked_add(1) != Some(state.process_sequence().steps())
                || r.sequence() != state.process_sequence().steps()
            {
                return Err(AdvanceError::InvalidIntervalReceipt { start, end });
            }
            Some(result)
        } else {
            None
        };
        queue.advance_to(end).map_err(AdvanceError::Queue)?;

        let mut events = Vec::new();
        let mut event_trace: Vec<(EventKey, _, _)> = Vec::new();
        while let Some(event) = queue.peek().cloned() {
            if event.key().t != end {
                break;
            }
            if *events_attempted >= budget.max_events {
                return Err(AdvanceError::BudgetExhausted {
                    at: end,
                    kind: BudgetKind::Events,
                });
            }
            *events_attempted += 1;
            meter
                .charge(WorkUnits(1))
                .map_err(|source| AdvanceError::WorkStopped { at: end, source })?;
            let before = PhysicalSnapshot::of(&state);
            let outcome = driver
                .handle_event(&mut state, &event, meter)
                .map_err(|source| AdvanceError::Driver {
                    at: end,
                    event: Some(event.key()),
                    source,
                })?;
            let valid_class = !matches!(&outcome.effect, OperationalEffect::PeriodClose(_))
                || event.key().class == PriorityClass::Close;
            if !valid_class || !outcome.effect.validates(before, &state) {
                return Err(AdvanceError::InvalidEventReceipt { event: event.key() });
            }
            // Acknowledge before inserting children, so the queue rejects any
            // generated event behind the full current ordering frontier.
            queue
                .acknowledge(event.key(), event.payload_digest())
                .map_err(AdvanceError::Queue)?;
            for generated in outcome.generated {
                queue.push(generated).map_err(AdvanceError::Queue)?;
            }
            event_trace.push((event.key(), event.digest(), outcome.effect.digest()));
            events.push(ScheduledEventResult {
                key: event.key(),
                effect: outcome.effect,
            });
        }
        let after = receipt::checkpoint(
            &state,
            driver.digest(),
            queue.digest(),
            self.clocks.digest(),
        );
        let boundary = ScheduledBoundaryReceipt::new(
            start,
            end,
            self.head,
            self.digest,
            after,
            clocks,
            interval.as_ref().map(|result| result.receipt.digest()),
            &event_trace,
        );

        // No fallible operation follows publication.
        self.state = state;
        self.driver = driver;
        self.queue = queue;
        self.digest = after;
        self.head = boundary.digest();
        Ok(ScheduledBoundaryResult {
            interval,
            events,
            receipt: boundary,
        })
    }
}
