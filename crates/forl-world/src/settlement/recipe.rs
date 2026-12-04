//! Trusted publication of a checked blend into an operational checkpoint.

use super::{OperationalState, identity};
use super::boundary::{BoundaryContext, BoundaryError};
use crate::blend_search::{
    BlendExecution, BlendProposal, BlendRequirements, BlendSearchError, execute_blend_proposal,
};
use forl_flowsheet::network::{Digest32, Encoder, SimTimeNs};
use forl_flowsheet::settlement::{InventoryBoundary, MaterialClosure};

#[derive(Debug)]
pub struct BlendSettlementResult {
    pub execution: BlendExecution,
    pub boundary: MaterialClosure,
    pub receipt: BlendSettlementReceipt,
}

/// Provisional physical decision receipt. A blend moves existing material but
/// advances no process interval, time, numerical state or cumulative budget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendSettlementReceipt {
    at: SimTimeNs,
    previous: Digest32,
    before_state: Digest32,
    after_state: Digest32,
    proposal: Digest32,
    execution: Digest32,
    boundary: Digest32,
    digest: Digest32,
}

impl BlendSettlementReceipt {
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn previous(&self) -> Digest32 { self.previous }
    pub fn before_state(&self) -> Digest32 { self.before_state }
    pub fn after_state(&self) -> Digest32 { self.after_state }
    pub fn proposal(&self) -> Digest32 { self.proposal }
    pub fn execution(&self) -> Digest32 { self.execution }
    pub fn boundary(&self) -> Digest32 { self.boundary }
    pub fn digest(&self) -> Digest32 { self.digest }
}

#[derive(Debug)]
pub enum BlendSettlementError {
    Boundary(BoundaryError),
    Blend(BlendSearchError),
}

impl BlendSettlementError {
    /// Context and material-boundary errors retain their established owner.
    /// Planner failures remain typed; no new solver/authority code is assigned.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Boundary(error) => error.refusal_code(),
            Self::Blend(_) => None,
        }
    }
}

impl std::fmt::Display for BlendSettlementError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for BlendSettlementError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Boundary(error) => Some(error),
            Self::Blend(error) => Some(error),
        }
    }
}

impl OperationalState<'_> {
    /// Execute a checked proposal at the accepted physical boundary. The world
    /// head protects intervening decisions even when the farm itself did not
    /// change. Native blending checks its farm/evidence anchors again, and an
    /// independent whole-inventory audit runs before any state is published.
    pub fn settle_blend(
        &mut self,
        context: BoundaryContext<'_>,
        expected_head: Digest32,
        proposal: &BlendProposal,
        requirements: BlendRequirements<'_>,
    ) -> Result<BlendSettlementResult, BlendSettlementError> {
        use BlendSettlementError::{Blend, Boundary};
        if proposal.at() != self.now() {
            return Err(Boundary(BoundaryError::TimeMismatch {
                expected: self.now(), actual: proposal.at(),
            }));
        }
        if expected_head != self.head {
            return Err(Boundary(BoundaryError::StaleHead {
                expected: self.head, actual: expected_head,
            }));
        }
        if context.graph.digest() != self.process.graph_digest()
            || context.graph.kernel_digest() != self.process.kernel_digest()
        {
            return Err(Boundary(BoundaryError::ContextGraphMismatch));
        }
        if context.layout.digest() != self.process.layout_digest()
            || context.layout.digest() != self.farm.layout_digest()
        {
            return Err(Boundary(BoundaryError::ContextLayoutMismatch));
        }
        if context.weights.digest() != self.process.weights_digest()
            || context.weights.digest() != self.farm.weights_digest()
        {
            return Err(Boundary(BoundaryError::ContextWeightsMismatch));
        }

        let mut farm = self.farm.clone();
        let execution = execute_blend_proposal(&mut farm, proposal, requirements).map_err(Blend)?;
        // Numerical recycle guesses are not physical inventory. Every actual
        // process holdup is included unchanged on both sides of this boundary.
        let opening: Vec<_> = self.farm.tanks().values()
            .map(|tank| tank.inventory().clone())
            .chain(self.process.state().holdups.values().flatten()
                .map(|holdup| holdup.inventory.clone()))
            .collect();
        let closing: Vec<_> = farm.tanks().values()
            .map(|tank| tank.inventory().clone())
            .chain(self.process.state().holdups.values().flatten()
                .map(|holdup| holdup.inventory.clone()))
            .collect();
        let boundary = context.graph.audit_inventory_boundary(
            proposal.at(), context.layout, context.weights,
            &InventoryBoundary {
                opening: &opening, closing: &closing,
                inflows: &[], outflows: &[], sinks: &[],
            },
        ).map_err(|error| Boundary(BoundaryError::Boundary(error)))?;
        let after_state = identity::state(&farm, &self.process);
        let mut bytes = Encoder::new();
        bytes.field(&proposal.at().0.to_le_bytes());
        for digest in [
            self.head, self.digest, after_state, proposal.digest(),
            execution.digest(), boundary.digest,
        ] { bytes.field(digest.as_bytes()); }
        let receipt = BlendSettlementReceipt {
            at: proposal.at(), previous: self.head, before_state: self.digest,
            after_state, proposal: proposal.digest(), execution: execution.digest(),
            boundary: boundary.digest,
            digest: Digest32::of("forl.world.blend-settlement.provisional.v1", &bytes.into_bytes()),
        };

        // No fallible operation follows publication. The admitted process
        // sequence and all its time, stock, energy and residual totals stay put.
        self.note_boundary_effect();
        self.farm = farm;
        self.digest = after_state;
        self.head = receipt.digest();
        Ok(BlendSettlementResult { execution, boundary, receipt })
    }
}
