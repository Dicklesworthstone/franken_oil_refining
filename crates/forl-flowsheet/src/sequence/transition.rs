//! Explicit kernel changes at an already settled physical boundary.

use super::{FlowsheetSequence, SequenceContextKind, SequenceError, encode_totals, state_digest};
use crate::FlowsheetGraph;
use crate::network::{Digest32, Encoder, EnergyReferenceMismatch, KernelSpec, SimTimeNs, UnitId};

/// Caller-admitted operating decision. This identifies the expected checkpoint
/// and old kernel set; it does not qualify a model, authorize a rung promotion,
/// or supply event/seat ordering. Ordinary advance never infers this operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelTransition {
    pub at: SimTimeNs,
    pub expected_sequence: Digest32,
    pub expected_kernels: Digest32,
    pub decision: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelChange {
    pub unit: UnitId,
    pub before: KernelSpec,
    pub after: KernelSpec,
}

/// Chained identity of an accepted operating change. No material, energy,
/// elapsed time, accepted-interval count or cumulative allowance is reset.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelTransitionReceipt {
    at: SimTimeNs,
    decision: Digest32,
    graph: Digest32,
    before_kernels: Digest32,
    after_kernels: Digest32,
    previous: Digest32,
    changes: Vec<KernelChange>,
    digest: Digest32,
}

impl KernelTransitionReceipt {
    pub fn at(&self) -> SimTimeNs {
        self.at
    }
    pub fn decision(&self) -> Digest32 {
        self.decision
    }
    pub fn graph(&self) -> Digest32 {
        self.graph
    }
    pub fn before_kernels(&self) -> Digest32 {
        self.before_kernels
    }
    pub fn after_kernels(&self) -> Digest32 {
        self.after_kernels
    }
    pub fn previous(&self) -> Digest32 {
        self.previous
    }
    pub fn changes(&self) -> &[KernelChange] {
        &self.changes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum KernelTransitionError {
    BoundaryMismatch {
        expected: SimTimeNs,
        actual: SimTimeNs,
    },
    SequenceMismatch {
        expected: Digest32,
        actual: Digest32,
    },
    ExpectedKernelsMismatch {
        expected: Digest32,
        actual: Digest32,
    },
    CurrentContextMismatch(SequenceContextKind),
    Reference(EnergyReferenceMismatch),
    StructuralChange,
    ClosureCardChange,
    UnitRosterChange,
    PortSchemaChange(UnitId),
    RungChange(UnitId),
    NumericalToleranceChange(UnitId),
    NoKernelChanges,
    Sequence(SequenceError),
}

impl KernelTransitionError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Reference(_) => Some(924),
            Self::ExpectedKernelsMismatch { .. }
            | Self::CurrentContextMismatch(_)
            | Self::StructuralChange
            | Self::ClosureCardChange
            | Self::UnitRosterChange
            | Self::PortSchemaChange(_)
            | Self::RungChange(_)
            | Self::NumericalToleranceChange(_) => Some(106),
            Self::Sequence(error) => error.refusal_code(),
            // These are explicit control-protocol refusals, not new registry codes.
            Self::BoundaryMismatch { .. }
            | Self::SequenceMismatch { .. }
            | Self::NoKernelChanges => None,
        }
    }
}

impl std::fmt::Display for KernelTransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for KernelTransitionError {}

fn encode_spec(bytes: &mut Encoder, spec: &KernelSpec) {
    bytes.field(&spec.card.unit_card().encode());
    bytes.field(spec.card.reference().0.as_bytes());
    bytes.field(&spec.card.max_abs_residual_j().to_le_bytes());
    bytes.field(&spec.rung.encode());
    for count in [
        spec.inlet_count,
        spec.outlet_count,
        spec.holdup_count,
        spec.sink_count,
    ] {
        bytes.field(&(count as u64).to_le_bytes());
    }
}

impl FlowsheetSequence {
    /// Admit an explicit replacement operating point on the same physical
    /// network at the current settled boundary. Both supplied graphs are checked
    /// against their role; changing the topology, utility/feed envelopes, closure
    /// definition, rung, ports, reference or numerical tolerance is outside this
    /// operation. The caller remains responsible for card/model admission.
    ///
    /// The existing physical checkpoint and cumulative accounting continue
    /// unchanged. A subsequent failed interval preserves this accepted decision;
    /// reverting it requires another explicit, history-bound transition.
    pub fn transition_kernels(
        &mut self,
        current: &FlowsheetGraph,
        replacement: &FlowsheetGraph,
        operation: KernelTransition,
    ) -> Result<KernelTransitionReceipt, KernelTransitionError> {
        use KernelTransitionError::*;
        if operation.at != self.end {
            return Err(BoundaryMismatch {
                expected: self.end,
                actual: operation.at,
            });
        }
        if operation.expected_sequence != self.digest {
            return Err(SequenceMismatch {
                expected: self.digest,
                actual: operation.expected_sequence,
            });
        }
        if operation.expected_kernels != self.pins.kernels {
            return Err(ExpectedKernelsMismatch {
                expected: self.pins.kernels,
                actual: operation.expected_kernels,
            });
        }
        for graph in [current, replacement] {
            if graph.reference != self.pins.reference {
                return Err(Reference(EnergyReferenceMismatch {
                    expected: self.pins.reference,
                    actual: graph.reference,
                }));
            }
        }
        for (kind, expected, actual) in [
            (
                SequenceContextKind::Graph,
                self.pins.graph,
                current.digest(),
            ),
            (
                SequenceContextKind::Kernels,
                self.pins.kernels,
                current.kernel_digest(),
            ),
        ] {
            if expected != actual {
                return Err(CurrentContextMismatch(kind));
            }
        }
        // graph.digest includes structure, port rosters and physical envelopes;
        // kernel identities are deliberately held in the separate digest.
        if replacement.digest() != current.digest() {
            return Err(StructuralChange);
        }
        if replacement.closure_card != current.closure_card {
            return Err(ClosureCardChange);
        }
        if replacement.units.keys().ne(current.units.keys()) {
            return Err(UnitRosterChange);
        }
        let mut changes = Vec::new();
        for (unit, node) in &current.units {
            let next = &replacement.units[unit].spec;
            let old = &node.spec;
            if (
                old.inlet_count,
                old.outlet_count,
                old.holdup_count,
                old.sink_count,
            ) != (
                next.inlet_count,
                next.outlet_count,
                next.holdup_count,
                next.sink_count,
            ) {
                return Err(PortSchemaChange(unit.clone()));
            }
            if old.rung != next.rung {
                return Err(RungChange(unit.clone()));
            }
            if old.card.max_abs_residual_j() != next.card.max_abs_residual_j() {
                return Err(NumericalToleranceChange(unit.clone()));
            }
            if old != next {
                changes.push(KernelChange {
                    unit: unit.clone(),
                    before: old.clone(),
                    after: next.clone(),
                });
            }
        }
        if changes.is_empty() {
            return Err(NoKernelChanges);
        }
        let after_kernels = replacement.kernel_digest();
        let mut bytes = Encoder::new();
        bytes.field(self.digest.as_bytes());
        bytes.field(&operation.at.0.to_le_bytes());
        bytes.field(operation.decision.as_bytes());
        bytes.field(self.pins.graph.as_bytes());
        bytes.field(self.pins.kernels.as_bytes());
        bytes.field(after_kernels.as_bytes());
        bytes.field(self.pins.layout.as_bytes());
        bytes.field(self.pins.weights.as_bytes());
        bytes.field(self.pins.reference.0.as_bytes());
        bytes.field(&self.steps.to_le_bytes());
        bytes.field(&self.maximum_cumulative_abs_residual_j.to_le_bytes());
        bytes.field(
            state_digest(&self.state, self.pins.reference)
                .map_err(Sequence)?
                .as_bytes(),
        );
        encode_totals(&mut bytes, &self.totals);
        bytes.field(&(changes.len() as u64).to_le_bytes());
        for change in &changes {
            bytes.field(change.unit.as_str().as_bytes());
            encode_spec(&mut bytes, &change.before);
            encode_spec(&mut bytes, &change.after);
        }
        let receipt = KernelTransitionReceipt {
            at: operation.at,
            decision: operation.decision,
            graph: self.pins.graph,
            before_kernels: self.pins.kernels,
            after_kernels,
            previous: self.digest,
            changes,
            digest: Digest32::of(
                "forl.flowsheet.kernel-transition.provisional.v1",
                &bytes.into_bytes(),
            ),
        };
        // Only the admitted kernel pin and chained history change. No fallible
        // operation follows publication; physical state and totals stay intact.
        self.pins.kernels = after_kernels;
        self.digest = receipt.digest;
        Ok(receipt)
    }
}
