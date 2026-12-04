//! Atomic operating decisions over an existing accepted process history.

use super::{OperationalState, identity};
use forl_flowsheet::network::{Digest32, Encoder, SimTimeNs};
use forl_flowsheet::{
    FlowsheetGraph, KernelTransition, KernelTransitionError, KernelTransitionReceipt,
};

/// An explicit decision effective at the current settled boundary. The expected
/// head protects the complete operational history, including earlier decisions
/// at the same instant. This is not an ActorPort move or a Class-9 authority token.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatingTransition {
    pub at: SimTimeNs,
    pub expected_head: Digest32,
    pub expected_kernels: Digest32,
    pub decision: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatingTransitionReceipt {
    at: SimTimeNs,
    decision: Digest32,
    previous: Digest32,
    before_state: Digest32,
    after_state: Digest32,
    process: KernelTransitionReceipt,
    digest: Digest32,
}

impl OperatingTransitionReceipt {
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
    pub fn process(&self) -> &KernelTransitionReceipt {
        &self.process
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum OperatingTransitionError {
    HeadMismatch {
        expected: Digest32,
        actual: Digest32,
    },
    Process(KernelTransitionError),
}

impl OperatingTransitionError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::HeadMismatch { .. } => None,
            Self::Process(error) => error.refusal_code(),
        }
    }
}

impl std::fmt::Display for OperatingTransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for OperatingTransitionError {}

impl OperationalState<'_> {
    /// Change the admitted operating kernels without reopening the physical
    /// sequence or resetting accumulated material, energy or residual spending.
    /// The supplied replacement must preserve the physical network, reference,
    /// port schema, rungs and numerical tolerances. Normal settlement remains
    /// strict and never automatically accepts a different graph/kernel identity.
    ///
    /// This instantaneous decision moves no material and advances no time. Its
    /// accepted receipt becomes the predecessor of the next interval receipt.
    pub fn transition_kernels(
        &mut self,
        current: &FlowsheetGraph,
        replacement: &FlowsheetGraph,
        operation: OperatingTransition,
    ) -> Result<OperatingTransitionReceipt, OperatingTransitionError> {
        if operation.expected_head != self.head {
            return Err(OperatingTransitionError::HeadMismatch {
                expected: self.head,
                actual: operation.expected_head,
            });
        }
        let mut process = self.process.clone();
        let transition = process
            .transition_kernels(
                current,
                replacement,
                KernelTransition {
                    at: operation.at,
                    expected_sequence: process.digest(),
                    expected_kernels: operation.expected_kernels,
                    decision: operation.decision,
                },
            )
            .map_err(OperatingTransitionError::Process)?;
        let after_state = identity::state(&self.farm, &process);
        let mut bytes = Encoder::new();
        bytes.field(self.head.as_bytes());
        bytes.field(self.digest.as_bytes());
        bytes.field(after_state.as_bytes());
        bytes.field(&operation.at.0.to_le_bytes());
        bytes.field(operation.expected_kernels.as_bytes());
        bytes.field(operation.decision.as_bytes());
        bytes.field(transition.digest().as_bytes());
        let receipt = OperatingTransitionReceipt {
            at: operation.at,
            decision: operation.decision,
            previous: self.head,
            before_state: self.digest,
            after_state,
            process: transition,
            digest: Digest32::of(
                "forl.world.operating-transition.provisional.v1",
                &bytes.into_bytes(),
            ),
        };
        // No tank write, time advance, cumulative reset or fallible work follows.
        self.note_boundary_effect();
        self.process = process;
        self.digest = after_state;
        self.head = receipt.digest;
        Ok(receipt)
    }
}
