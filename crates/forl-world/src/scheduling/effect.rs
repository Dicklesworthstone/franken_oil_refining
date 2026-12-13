use super::{Digest32, OperationalEffect, OperationalState, SimTimeNs};

#[derive(Clone, Copy)]
pub(crate) struct PhysicalSnapshot {
    pub time: SimTimeNs,
    pub state: Digest32,
    pub head: Digest32,
    pub steps: u64,
}

impl PhysicalSnapshot {
    pub fn of(state: &OperationalState<'_>) -> Self {
        Self {
            time: state.now(),
            state: state.digest(),
            head: state.head(),
            steps: state.process_sequence().steps(),
        }
    }

    pub fn matches(
        self,
        after: &OperationalState<'_>,
        at: SimTimeNs,
        before_state: Digest32,
        previous: Digest32,
        after_state: Digest32,
        receipt: Digest32,
    ) -> bool {
        at == self.time
            && after.now() == self.time
            && after.process_sequence().steps() == self.steps
            && before_state == self.state
            && previous == self.head
            && after_state == after.digest()
            && receipt == after.head()
            && receipt != previous
    }
}

impl OperationalEffect {
    pub fn digest(&self) -> Digest32 {
        match self {
            Self::Logistics(result) => result.receipt.digest(),
            Self::Transition(receipt) => receipt.digest(),
            Self::Blend(result) => result.receipt.digest(),
            Self::Release(receipt) => receipt.digest(),
            Self::EnvelopeTransition(receipt) => receipt.digest(),
            Self::TankAvailability(receipt) => receipt.digest(),
            Self::PeriodClose(receipt) => receipt.digest(),
            Self::Observation(digest) => *digest,
        }
    }

    pub(crate) fn validates(&self, before: PhysicalSnapshot, after: &OperationalState<'_>) -> bool {
        match self {
            Self::Logistics(result) => {
                let r = &result.receipt;
                before.matches(
                    after,
                    r.at(),
                    r.before_state(),
                    r.previous(),
                    r.after_state(),
                    r.digest(),
                )
            }
            Self::Transition(r) => before.matches(
                after,
                r.at(),
                r.before_state(),
                r.previous(),
                r.after_state(),
                r.digest(),
            ),
            Self::Release(r) => before.matches(
                after,
                r.at(),
                r.before_state(),
                r.previous(),
                r.after_state(),
                r.digest(),
            ),
            Self::EnvelopeTransition(r) => before.matches(
                after,
                r.at(),
                r.before_state(),
                r.previous(),
                r.after_state(),
                r.digest(),
            ),
            Self::TankAvailability(r) => before.matches(
                after,
                r.at(),
                r.before_state(),
                r.previous(),
                r.after_state(),
                r.digest(),
            ),
            Self::PeriodClose(r) => before.matches(
                after,
                r.at(),
                r.before_state(),
                r.previous(),
                r.after_state(),
                r.digest(),
            ),
            Self::Blend(result) => {
                let r = &result.receipt;
                before.matches(
                    after,
                    r.at(),
                    r.before_state(),
                    r.previous(),
                    r.after_state(),
                    r.digest(),
                )
            }
            Self::Observation(_) => {
                after.now() == before.time
                    && after.digest() == before.state
                    && after.head() == before.head
                    && after.process_sequence().steps() == before.steps
            }
        }
    }
}
