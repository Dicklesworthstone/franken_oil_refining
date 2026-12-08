use super::{
    receipt, ClockSet, Digest32, EventQueue, OperationalDriver, OperationalSimulation,
    OperationalState, SimTimeNs,
};
use forl_flowsheet::network::Encoder;

/// An owned, evaluator-only checkpoint of an accepted native simulation.
///
/// The complete driver is retained, including its observation timelines,
/// pending decisions, order book, carrier stocks and any declared RNG cursors.
/// Queue acknowledgement history and its same-tick ordering frontier are also
/// retained. No driver, queue or physical-state reference escapes this type.
///
/// This is an in-memory development checkpoint, not a durable wire format or
/// an actor-facing snapshot. It deliberately has no Debug or serialization
/// implementation: even a generic driver can contain sealed information.
/// Immutable model references keep the original world's lifetime. A driver
/// and its event payloads must obey OperationalDriver's clone-isolation and
/// complete-digest contracts; the checkpoint cannot make an aliased driver safe.
///
/// ```compile_fail
/// use forl_world::scheduling::{OperationalDriver, OperationalSnapshot};
/// fn expose<'world, D: OperationalDriver<'world>>(snapshot: &OperationalSnapshot<'world, D>) {
///     println!("{snapshot:?}");
/// }
/// ```
#[derive(Clone)]
pub struct OperationalSnapshot<'world, D: OperationalDriver<'world>> {
    state: OperationalState<'world>,
    driver: D,
    queue: EventQueue<D::Event>,
    clocks: ClockSet,
    state_digest: Digest32,
    head: Digest32,
    lineage: Digest32,
}

/// A rejected checkpoint leaves the destination simulation untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SnapshotError {
    ForeignLineage {
        expected: Digest32,
        actual: Digest32,
    },
    StateMismatch {
        expected: Digest32,
        actual: Digest32,
    },
    CursorMismatch {
        physical: SimTimeNs,
        queued: SimTimeNs,
    },
}

impl std::fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native checkpoint refused: {self:?}")
    }
}

impl std::error::Error for SnapshotError {}

impl<'world, D: OperationalDriver<'world>> OperationalSnapshot<'world, D> {
    pub fn now(&self) -> SimTimeNs {
        self.state.now()
    }

    pub fn lineage(&self) -> Digest32 {
        self.lineage
    }

    /// The simulation's accepted composite state commitment at capture.
    pub fn state_digest(&self) -> Digest32 {
        self.state_digest
    }

    /// The accepted scheduling history at capture, restored without appending
    /// a fictitious physical or scheduling event.
    pub fn head(&self) -> Digest32 {
        self.head
    }

    /// Binds lineage, accepted composite state and scheduling history together.
    /// This commitment is evaluator-only, just like the retained checkpoint.
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        for digest in [self.lineage, self.state_digest, self.head] {
            out.field(digest.as_bytes());
        }
        Digest32::of("forl.world.snapshot.provisional.v1", &out.into_bytes())
    }

    /// Resume this saved state as an independent native simulation. Neither
    /// the snapshot nor any existing branch is consumed or mutated.
    ///
    /// This does not mint a scored/CRN fork or certify a sealed WorldRunner.
    /// Every branch needs its own explicitly supplied execution budgets.
    pub fn fork(&self) -> Result<OperationalSimulation<'world, D>, SnapshotError> {
        self.clone().into_simulation()
    }

    fn into_simulation(self) -> Result<OperationalSimulation<'world, D>, SnapshotError> {
        if self.state.now() != self.queue.now() {
            return Err(SnapshotError::CursorMismatch {
                physical: self.state.now(),
                queued: self.queue.now(),
            });
        }
        let actual = receipt::checkpoint(
            &self.state,
            self.driver.digest(),
            self.queue.digest(),
            self.clocks.digest(),
        );
        if actual != self.state_digest {
            return Err(SnapshotError::StateMismatch {
                expected: self.state_digest,
                actual,
            });
        }
        Ok(OperationalSimulation {
            state: self.state,
            driver: self.driver,
            queue: self.queue,
            clocks: self.clocks,
            digest: self.state_digest,
            head: self.head,
            lineage: self.lineage,
        })
    }
}

impl<'world, D: OperationalDriver<'world>> OperationalSimulation<'world, D> {
    /// Capture only the currently accepted checkpoint. Tentative boundaries
    /// live in isolated candidates and never appear here after a refusal.
    ///
    /// The work meter is caller-owned and deliberately absent. Restore and
    /// fork cannot refund attempted work or recreate an execution allowance.
    pub fn snapshot(&self) -> OperationalSnapshot<'world, D> {
        OperationalSnapshot {
            state: self.state.clone(),
            driver: self.driver.clone(),
            queue: self.queue.clone(),
            clocks: self.clocks.clone(),
            state_digest: self.digest,
            head: self.head,
            lineage: self.lineage,
        }
    }

    /// Atomically return to a saved state in this simulation's replay lineage.
    /// A snapshot from a different admitted initial configuration refuses.
    /// Accepted mode/envelope changes and queued events after capture are
    /// intentionally rolled back together with inventories and history.
    ///
    /// Restoring the exact saved history makes identical replay produce the
    /// same receipts. It does not undo external effects: drivers are pure and
    /// must never perform such effects inside tentative execution.
    pub fn restore(
        &mut self,
        snapshot: &OperationalSnapshot<'world, D>,
    ) -> Result<(), SnapshotError> {
        if self.lineage != snapshot.lineage {
            return Err(SnapshotError::ForeignLineage {
                expected: self.lineage,
                actual: snapshot.lineage,
            });
        }
        let restored = snapshot.fork()?;
        // No fallible operation follows publication.
        *self = restored;
        Ok(())
    }

    /// Copy the current accepted checkpoint into an independently executable
    /// native branch, validating that the cloned driver preserves its identity.
    pub fn fork(&self) -> Result<Self, SnapshotError> {
        self.snapshot().into_simulation()
    }
}
