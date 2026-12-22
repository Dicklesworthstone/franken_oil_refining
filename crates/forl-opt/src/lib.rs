//! Independent assessment of refinery planning witnesses (§26.6).
//! All proof bounds are conditional on the exact problem supplied.
#![forbid(unsafe_code)]

pub mod check;
pub mod displacement;
pub mod horizon;
pub mod lattice;
pub mod policy;
pub mod pooling;
mod reference;
pub mod report;
pub use reference::{MAX_CELLS, Outcome, Reference, SolveError, table};

use forl_plan::{Stop, WorkMeter, WorkUnits};

/// A deterministic work budget for small standalone studies. The same
/// meter can be shared across all solves of a counterfactual comparison.
#[derive(Clone, Debug)]
pub struct Budget {
    initial: u64,
    left: u64,
}

impl Budget {
    pub fn new(units: u64) -> Self {
        Self {
            initial: units,
            left: units,
        }
    }
    pub fn used(&self) -> u64 {
        self.initial - self.left
    }
}

impl WorkMeter for Budget {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.left = self.left.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.left)
    }
}
