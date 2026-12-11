//! Discovery of mandatory physical edges from the pinned native kernels.

use crate::network::{SimTimeNs, UnitId, UnitKernel, WorkMeter, WorkUnits};
use crate::{FlowsheetGraph, RunError};
use std::collections::BTreeMap;

impl FlowsheetGraph {
    /// Return the first mandatory physical edge strictly after `after`.
    ///
    /// This query does not advance a unit, integrate its feed or admit a new
    /// model. The full kernel set must match the graph's existing pins before
    /// any edge is queried. Each inspected kernel charges one work unit even
    /// when a later kernel refuses. Its boundary law and all parameters must
    /// be bound by the same card used for evaluation.
    ///
    /// A caller integrates only through the earliest clock, event, stop or
    /// returned physical edge. This is exact edge discovery, not a certificate
    /// that a coarse trajectory is safe between declared edges.
    pub fn next_interval_boundary<E>(
        &self,
        after: SimTimeNs,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
        meter: &mut dyn WorkMeter,
    ) -> Result<Option<SimTimeNs>, RunError<E>> {
        for id in kernels.keys() {
            if !self.units.contains_key(id) {
                return Err(RunError::UnexpectedKernel(id.clone()));
            }
        }
        for (id, node) in &self.units {
            let kernel = kernels
                .get(id)
                .ok_or_else(|| RunError::MissingKernel(id.clone()))?;
            if kernel.spec() != &node.spec {
                return Err(RunError::KernelPinMismatch(id.clone()));
            }
        }
        let mut next = None;
        for (id, kernel) in kernels {
            meter.charge(WorkUnits(1)).map_err(RunError::Stopped)?;
            if let Some(boundary) = kernel.next_interval_boundary(after) {
                if boundary <= after {
                    return Err(RunError::NonFutureBoundary {
                        unit: id.clone(),
                        after,
                        boundary,
                    });
                }
                next = Some(next.map_or(boundary, |current: SimTimeNs| current.min(boundary)));
            }
        }
        Ok(next)
    }
}
