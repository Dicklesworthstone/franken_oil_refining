//! Explicit physical capacity changes at an accepted process boundary.

use super::{FlowsheetSequence, SequenceContextKind, SequenceError, encode_totals, state_digest};
use crate::network::{Digest32, Encoder, EnergyReferenceMismatch, SimTimeNs, UnitId};
use crate::{FeedFloor, FlowsheetGraph, RateEnvelopes, UtilityCapacity};
use std::collections::BTreeMap;

/// An admitted physical-envelope decision at the current settled instant.
/// The decision identifies caller-supplied evidence; it does not infer a trip,
/// repair, dispatch order, model qualification, or authority to relax a limit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnvelopeTransition {
    pub at: SimTimeNs,
    pub expected_sequence: Digest32,
    pub expected_graph: Digest32,
    pub decision: Digest32,
}

/// Canonical declarations before or after an accepted envelope transition.
/// Absolute interval amounts and fixed-anchor rates retain their distinct
/// semantics. An absent maximum remains absent, and zero remains a hard stop.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnvelopeSnapshot {
    feed_capacities: BTreeMap<UnitId, i128>,
    feed_floors: Vec<FeedFloor>,
    utility_capacities: Vec<UtilityCapacity>,
    rates: RateEnvelopes,
    digest: Digest32,
}

impl EnvelopeSnapshot {
    fn from_graph(graph: &FlowsheetGraph) -> Self {
        let feed_capacities: BTreeMap<_, _> = graph
            .units
            .iter()
            .filter_map(|(unit, node)| node.max_feed_mass_fg.map(|limit| (unit.clone(), limit)))
            .collect();
        let mut bytes = Encoder::new();
        bytes.field(&(feed_capacities.len() as u64).to_le_bytes());
        for (unit, maximum) in &feed_capacities {
            bytes.field(unit.as_str().as_bytes());
            bytes.field(&maximum.to_le_bytes());
        }
        bytes.field(&(graph.feed_floors.len() as u64).to_le_bytes());
        for floor in &graph.feed_floors {
            bytes.field(floor.unit.as_str().as_bytes());
            bytes.field(floor.passport.as_str().as_bytes());
            bytes.field(&floor.minimum_mass_fg.to_le_bytes());
            bytes.field(&(floor.inlets.len() as u64).to_le_bytes());
            for inlet in &floor.inlets {
                bytes.field(&(*inlet as u64).to_le_bytes());
            }
        }
        bytes.field(&(graph.utility_capacities.len() as u64).to_le_bytes());
        for utility in &graph.utility_capacities {
            bytes.field(utility.passport.as_str().as_bytes());
            bytes.field(utility.kind.tag());
            bytes.field(&utility.maximum_j.to_le_bytes());
            bytes.field(&(utility.units.len() as u64).to_le_bytes());
            for unit in &utility.units {
                bytes.field(unit.as_str().as_bytes());
            }
        }
        bytes.field(graph.rate_envelopes.digest().as_bytes());
        Self {
            feed_capacities,
            feed_floors: graph.feed_floors.clone(),
            utility_capacities: graph.utility_capacities.clone(),
            rates: graph.rate_envelopes.clone(),
            digest: Digest32::of(
                "forl.flowsheet.envelope-snapshot.provisional.v1",
                &bytes.into_bytes(),
            ),
        }
    }

    pub fn feed_capacities(&self) -> &BTreeMap<UnitId, i128> {
        &self.feed_capacities
    }
    pub fn feed_floors(&self) -> &[FeedFloor] {
        &self.feed_floors
    }
    pub fn utility_capacities(&self) -> &[UtilityCapacity] {
        &self.utility_capacities
    }
    pub fn rates(&self) -> &RateEnvelopes {
        &self.rates
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

/// Accepted capacity history. Physical stock, process holdup, interval count,
/// elapsed time and accumulated material/energy accounting stay unchanged.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnvelopeTransitionReceipt {
    at: SimTimeNs,
    decision: Digest32,
    previous: Digest32,
    before_graph: Digest32,
    after_graph: Digest32,
    kernels: Digest32,
    before_envelopes: EnvelopeSnapshot,
    after_envelopes: EnvelopeSnapshot,
    digest: Digest32,
}

impl EnvelopeTransitionReceipt {
    pub fn at(&self) -> SimTimeNs {
        self.at
    }
    pub fn decision(&self) -> Digest32 {
        self.decision
    }
    pub fn previous(&self) -> Digest32 {
        self.previous
    }
    pub fn before_graph(&self) -> Digest32 {
        self.before_graph
    }
    pub fn after_graph(&self) -> Digest32 {
        self.after_graph
    }
    pub fn kernels(&self) -> Digest32 {
        self.kernels
    }
    pub fn before_envelopes(&self) -> &EnvelopeSnapshot {
        &self.before_envelopes
    }
    pub fn after_envelopes(&self) -> &EnvelopeSnapshot {
        &self.after_envelopes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum EnvelopeTransitionError {
    BoundaryMismatch {
        expected: SimTimeNs,
        actual: SimTimeNs,
    },
    SequenceMismatch {
        expected: Digest32,
        actual: Digest32,
    },
    ExpectedGraphMismatch {
        expected: Digest32,
        actual: Digest32,
    },
    CurrentContextMismatch(SequenceContextKind),
    Reference(EnergyReferenceMismatch),
    SiteChange,
    ClosureCardChange,
    UnitRosterChange,
    UnitSpecificationChange(UnitId),
    ConnectionChange,
    FeedPortChange,
    ProductPortChange,
    NoEnvelopeChanges,
    Sequence(SequenceError),
}

impl EnvelopeTransitionError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Reference(_) => Some(924),
            Self::ExpectedGraphMismatch { .. }
            | Self::CurrentContextMismatch(_)
            | Self::SiteChange
            | Self::ClosureCardChange
            | Self::UnitRosterChange
            | Self::UnitSpecificationChange(_)
            | Self::ConnectionChange
            | Self::FeedPortChange
            | Self::ProductPortChange => Some(106),
            Self::Sequence(error) => error.refusal_code(),
            Self::BoundaryMismatch { .. }
            | Self::SequenceMismatch { .. }
            | Self::NoEnvelopeChanges => None,
        }
    }
}

impl std::fmt::Display for EnvelopeTransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for EnvelopeTransitionError {}

impl FlowsheetSequence {
    /// Admit changed feed maxima, stable-feed floors, shared-service capacities
    /// or their fixed-anchor rate declarations at the current physical boundary.
    /// Both graphs must describe exactly the same site, closure card, units,
    /// kernel specifications, connections and boundary ports. Model changes
    /// require the separate kernel transition; topology changes are refused.
    ///
    /// This changes only the graph pin and chained decision identity. A later
    /// rejected interval does not undo an accepted outage or capacity decision.
    /// Restoring earlier capacity requires another explicit pinned transition.
    pub fn transition_envelopes(
        &mut self,
        current: &FlowsheetGraph,
        replacement: &FlowsheetGraph,
        operation: EnvelopeTransition,
    ) -> Result<EnvelopeTransitionReceipt, EnvelopeTransitionError> {
        use EnvelopeTransitionError::*;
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
        if operation.expected_graph != self.pins.graph {
            return Err(ExpectedGraphMismatch {
                expected: self.pins.graph,
                actual: operation.expected_graph,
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
        if replacement.site != current.site {
            return Err(SiteChange);
        }
        if replacement.closure_card != current.closure_card {
            return Err(ClosureCardChange);
        }
        if replacement.units.keys().ne(current.units.keys()) {
            return Err(UnitRosterChange);
        }
        for (unit, node) in &current.units {
            if replacement.units[unit].spec != node.spec {
                return Err(UnitSpecificationChange(unit.clone()));
            }
        }
        if replacement.links != current.links {
            return Err(ConnectionChange);
        }
        if replacement.feeds != current.feeds {
            return Err(FeedPortChange);
        }
        if replacement.products != current.products {
            return Err(ProductPortChange);
        }
        let before_envelopes = EnvelopeSnapshot::from_graph(current);
        let after_envelopes = EnvelopeSnapshot::from_graph(replacement);
        if before_envelopes == after_envelopes {
            return Err(NoEnvelopeChanges);
        }
        let after_graph = replacement.digest();
        let mut bytes = Encoder::new();
        bytes.field(self.digest.as_bytes());
        bytes.field(&operation.at.0.to_le_bytes());
        bytes.field(operation.decision.as_bytes());
        bytes.field(self.pins.graph.as_bytes());
        bytes.field(after_graph.as_bytes());
        bytes.field(self.pins.kernels.as_bytes());
        bytes.field(self.pins.layout.as_bytes());
        bytes.field(self.pins.weights.as_bytes());
        bytes.field(self.pins.reference.0.as_bytes());
        bytes.field(&self.start.0.to_le_bytes());
        bytes.field(&self.steps.to_le_bytes());
        bytes.field(&self.maximum_cumulative_abs_residual_j.to_le_bytes());
        bytes.field(
            state_digest(&self.state, self.pins.reference)
                .map_err(Sequence)?
                .as_bytes(),
        );
        encode_totals(&mut bytes, &self.totals);
        bytes.field(before_envelopes.digest.as_bytes());
        bytes.field(after_envelopes.digest.as_bytes());
        let receipt = EnvelopeTransitionReceipt {
            at: operation.at,
            decision: operation.decision,
            previous: self.digest,
            before_graph: self.pins.graph,
            after_graph,
            kernels: self.pins.kernels,
            before_envelopes,
            after_envelopes,
            digest: Digest32::of(
                "forl.flowsheet.envelope-transition.provisional.v1",
                &bytes.into_bytes(),
            ),
        };
        // Every fallible check precedes the two pin/history writes.
        self.pins.graph = after_graph;
        self.digest = receipt.digest;
        Ok(receipt)
    }
}
