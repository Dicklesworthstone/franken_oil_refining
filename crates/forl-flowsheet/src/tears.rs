//! Canonical recycle cuts for the bounded sequential-modular solver.
//!
//! Removing depth-first back edges leaves a directed acyclic graph. Explicit
//! user tears are removed before the walk, and never moved or discarded. The
//! choice is deterministic, not a minimum feedback-edge set or a prediction of
//! which nonlinear iteration will converge fastest.

use crate::{FlowsheetGraph, GraphError, GraphSpec, Link, Port};
use std::collections::{BTreeMap, BTreeSet};

/// The complete selected tear set, separated by who selected each cut.
/// Both lists are in canonical outlet/inlet order and contain `tear: true`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TearSelection {
    pub explicit: Vec<Link>,
    pub automatic: Vec<Link>,
}

impl FlowsheetGraph {
    /// Complete the declared tear set so every directed recycle is cut, then
    /// perform the same port, ownership, reference and capacity validation as
    /// `new`. An already acyclic graph receives no additional tears.
    ///
    /// Units and outgoing ports are visited in canonical order, independent of
    /// input insertion order. The walk is iterative and uses O(V + E) storage;
    /// after ordering/index construction, each unit and link is visited once.
    /// This selects a valid tear set, not necessarily the smallest one. The
    /// resulting links, including all cuts, enter the normal graph digest.
    pub fn with_automatic_tears(
        mut spec: GraphSpec,
    ) -> Result<(Self, TearSelection), GraphError> {
        let mut ids = BTreeSet::new();
        for node in &spec.units {
            if !ids.insert(node.id.clone()) {
                return Err(GraphError::DuplicateUnit(node.id.clone()));
            }
        }
        let indices: BTreeMap<_, _> = ids
            .into_iter()
            .enumerate()
            .map(|(index, id)| (id, index))
            .collect();
        spec.links.sort();
        let mut outgoing = vec![Vec::new(); indices.len()];
        let mut targets = Vec::with_capacity(spec.links.len());
        let mut selection = TearSelection::default();
        for (edge, link) in spec.links.iter().enumerate() {
            let source = *indices
                .get(&link.outlet.unit)
                .ok_or_else(|| GraphError::UnknownUnit(link.outlet.unit.clone()))?;
            let target = *indices
                .get(&link.inlet.unit)
                .ok_or_else(|| GraphError::UnknownUnit(link.inlet.unit.clone()))?;
            targets.push(target);
            if link.tear {
                selection.explicit.push(link.clone());
            } else {
                outgoing[source].push(edge);
            }
        }

        // 0 = unseen, 1 = active on this DFS path, 2 = completed. Keep explicit
        // continuation frames rather than recursing on plant topology.
        let mut state = vec![0u8; indices.len()];
        let mut stack = Vec::new();
        for root in 0..indices.len() {
            if state[root] != 0 {
                continue;
            }
            state[root] = 1;
            stack.push((root, 0usize));
            while let Some((unit, next)) = stack.pop() {
                if next == outgoing[unit].len() {
                    state[unit] = 2;
                    continue;
                }
                stack.push((unit, next + 1));
                let edge = outgoing[unit][next];
                let target = targets[edge];
                match state[target] {
                    0 => {
                        state[target] = 1;
                        stack.push((target, 0));
                    }
                    1 => {
                        spec.links[edge].tear = true;
                        selection.automatic.push(spec.links[edge].clone());
                    }
                    _ => {}
                }
            }
        }
        selection.automatic.sort();
        Ok((Self::new(spec)?, selection))
    }

    /// Every initial/warm-start tear stream is keyed by this outlet port.
    /// Guesses are numerical state and are never additional physical inventory.
    pub fn tear_outlets(&self) -> &BTreeSet<Port> {
        &self.tears
    }
}
