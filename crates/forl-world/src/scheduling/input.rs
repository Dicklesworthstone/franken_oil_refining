//! Transactional admission of host input between accepted native boundaries.

use super::{
    OperationalDriver, OperationalSimulation, OperationalState, QueueError, ScheduleChangeReceipt,
    ScheduledEvent, WorkMeter, receipt,
};
use forl_flowsheet::network::{Stop, WorkUnits};

/// Trusted host admission without mutable access to the accepted physical state.
///
/// The host authenticates the caller before constructing Input. The driver
/// validates the issued wake, bounds the complete batch, stages its admission
/// state and returns immutable Class-9 events for the native queue. Other
/// bounded native input protocols may use this same transaction.
///
/// This callback obeys OperationalDriver's isolated-clone and digest contract:
/// no I/O, shared mutation, wall time or hidden randomness. Every change that
/// affects future execution must be included in the driver's digest. Work
/// performed by the callback must be charged to the supplied meter, and a work
/// stop must be returned as an error. Charge before performing bounded work;
/// admission does not refund attempted work on error.
///
/// The supplied state is the current accepted state, not a speculative clone
/// and not an actor projection. This is a trusted in-memory boundary; it does
/// not provide a sealed ActorPort, authentication or authority by itself.
///
/// A zero-latency driver must prevent time from advancing past an unsubmitted
/// external wake, and must collect all same-time seat batches before Class 9.
/// Queue admission alone cannot infer those driver-specific obligations.
pub trait OperationalInput<'world>: OperationalDriver<'world> {
    type Input;
    type InputError;

    fn admit_input(
        &mut self,
        state: &OperationalState<'world>,
        input: Self::Input,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ScheduledEvent<Self::Event>>, Self::InputError>;
}

/// Admission failure before any driver, physical, queue or history publication.
/// Driver errors preserve their typed refusal or work-stop details.
#[derive(Debug)]
pub enum InputAdmissionError<E> {
    WorkStopped(Stop),
    Driver(E),
    Queue(QueueError),
}

impl<E: std::fmt::Debug> std::fmt::Display for InputAdmissionError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native input admission stopped: {self:?}")
    }
}

impl<E: std::fmt::Debug> std::error::Error for InputAdmissionError<E> {}

impl<'world, D: OperationalInput<'world>> OperationalSimulation<'world, D> {
    /// Admit external input and every generated event as one transaction.
    ///
    /// The callback sees a driver clone and read-only accepted physical state.
    /// Its changes publish only after all returned events satisfy the queue's
    /// full ordering frontier, including already acknowledged same-tick work.
    /// A failed callback, queue refusal or work stop leaves the accepted driver,
    /// physical state, queue, clocks and history unchanged. Charged work remains
    /// spent, including work before a failed insertion.
    ///
    /// This permits a host to accept a Class-8 wake boundary, submit its batch
    /// through the driver's command coordinator, and run Class 9 at the same
    /// simulated instant. Admission schedules work; it executes no physical move.
    ///
    /// The receipt binds the complete evaluator checkpoint and is for the
    /// trusted host. Return sanitized command outcomes to actors after apply.
    /// If several seats submit concurrently, the host can collect their inputs
    /// into one bounded driver request so one receipt is independent of their
    /// arrival order. Replaying the same sequence of accepted inputs preserves
    /// the same history. A true no-op creates no additional history entry.
    pub fn admit_input(
        &mut self,
        input: D::Input,
        meter: &mut dyn WorkMeter,
    ) -> Result<ScheduleChangeReceipt, InputAdmissionError<D::InputError>> {
        meter.charge(WorkUnits(1)).map_err(InputAdmissionError::WorkStopped)?;
        let mut driver = self.driver.clone();
        let events = driver.admit_input(&self.state, input, meter)
            .map_err(InputAdmissionError::Driver)?;
        let mut queue = self.queue.clone();
        for event in events {
            meter.charge(WorkUnits(1)).map_err(InputAdmissionError::WorkStopped)?;
            queue.push(event).map_err(InputAdmissionError::Queue)?;
        }
        let after = receipt::checkpoint(
            &self.state, driver.digest(), queue.digest(), self.clocks.digest(),
        );
        let change = ScheduleChangeReceipt::new(self.now(), self.head, self.digest, after);
        if after != self.digest {
            // No fallible work remains. Driver admission and queued events
            // become visible together, without changing native physical state.
            self.driver = driver;
            self.queue = queue;
            self.digest = after;
            self.head = change.digest();
        }
        Ok(change)
    }
}

