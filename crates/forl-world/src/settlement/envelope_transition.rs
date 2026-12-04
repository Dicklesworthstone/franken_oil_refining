//! Atomic feed/utility availability decisions over accepted operational history.

use super::{OperationalState, identity};
use forl_flowsheet::network::{Digest32, Encoder, SimTimeNs};
use forl_flowsheet::{
    EnvelopeTransition, EnvelopeTransitionError, EnvelopeTransitionReceipt, FlowsheetGraph,
};

/// A caller-admitted physical capacity change at the current settled boundary.
/// The expected world head includes earlier decisions at the same instant. This
/// operation does not itself grant event, operator, or limit-relaxation authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatingEnvelopeTransition {
    pub at: SimTimeNs,
    pub expected_head: Digest32,
    pub expected_graph: Digest32,
    pub decision: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatingEnvelopeTransitionReceipt {
    at: SimTimeNs,
    decision: Digest32,
    previous: Digest32,
    before_state: Digest32,
    after_state: Digest32,
    process: EnvelopeTransitionReceipt,
    digest: Digest32,
}

impl OperatingEnvelopeTransitionReceipt {
    pub fn at(&self) -> SimTimeNs {
        self.at
    }
    pub fn decision(&self) -> Digest32 {
        self.decision
    }
    pub fn previous(&self) -> Digest32 {
        self.previous
    }
    pub fn before_state(&self) -> Digest32 {
        self.before_state
    }
    pub fn after_state(&self) -> Digest32 {
        self.after_state
    }
    pub fn process(&self) -> &EnvelopeTransitionReceipt {
        &self.process
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum OperatingEnvelopeTransitionError {
    HeadMismatch { expected: Digest32, actual: Digest32 },
    Process(EnvelopeTransitionError),
}

impl OperatingEnvelopeTransitionError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::HeadMismatch { .. } => None,
            Self::Process(error) => error.refusal_code(),
        }
    }
}

impl std::fmt::Display for OperatingEnvelopeTransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for OperatingEnvelopeTransitionError {}

impl OperationalState<'_> {
    /// Change declared availability or stable-feed envelopes without reopening
    /// the physical sequence or erasing its accumulated accounting. All unit
    /// specifications, topology and physical stock must remain identical.
    ///
    /// A subsequent rejected interval preserves this accepted decision, so an
    /// outage remains effective until an explicit recovery decision is admitted.
    /// Normal settlement continues to refuse unannounced graph changes.
    pub fn transition_envelopes(
        &mut self,
        current: &FlowsheetGraph,
        replacement: &FlowsheetGraph,
        operation: OperatingEnvelopeTransition,
    ) -> Result<OperatingEnvelopeTransitionReceipt, OperatingEnvelopeTransitionError> {
        if operation.expected_head != self.head {
            return Err(OperatingEnvelopeTransitionError::HeadMismatch {
                expected: self.head,
                actual: operation.expected_head,
            });
        }
        let mut process = self.process.clone();
        let transition = process
            .transition_envelopes(
                current,
                replacement,
                EnvelopeTransition {
                    at: operation.at,
                    expected_sequence: process.digest(),
                    expected_graph: operation.expected_graph,
                    decision: operation.decision,
                },
            )
            .map_err(OperatingEnvelopeTransitionError::Process)?;
        let after_state = identity::state(&self.farm, &process);
        let mut bytes = Encoder::new();
        bytes.field(self.head.as_bytes());
        bytes.field(self.digest.as_bytes());
        bytes.field(after_state.as_bytes());
        bytes.field(&operation.at.0.to_le_bytes());
        bytes.field(operation.expected_graph.as_bytes());
        bytes.field(operation.decision.as_bytes());
        bytes.field(transition.digest().as_bytes());
        let receipt = OperatingEnvelopeTransitionReceipt {
            at: operation.at,
            decision: operation.decision,
            previous: self.head,
            before_state: self.digest,
            after_state,
            process: transition,
            digest: Digest32::of(
                "forl.world.envelope-transition.provisional.v1",
                &bytes.into_bytes(),
            ),
        };
        // No fallible operation follows. An instantaneous change also consumes
        // the pre-effect Class-0 close opportunity at this physical timestamp.
        self.note_boundary_effect();
        self.process = process;
        self.digest = after_state;
        self.head = receipt.digest;
        Ok(receipt)
    }
}
