//! Gross directed utility service for one physical unit evaluation.
//!
//! A column can consume reboiler heat and reject condenser heat at the same
//! time. Its signed first-law heat alone does not describe those two demands.
//! Each direction is an interval total in joules, on the same boundary as the
//! output. Internal heat recovery is not an external utility service.

use super::KernelOutput;

/// Nonnegative service amounts for the complete accounting interval. Work is
/// shaft work; converting it to electrical demand requires a supplying model.
/// Each direction may exceed i64::MAX while the signed difference still fits.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct UnitUtilityDemand {
    pub heating_j: u64,
    pub cooling_j: u64,
    pub shaft_work_input_j: u64,
    pub shaft_work_output_j: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UtilityBalanceError {
    Heat {
        declared_net_j: i128,
        output_net_j: i64,
    },
    ShaftWork {
        declared_net_j: i128,
        output_net_j: i64,
    },
}

impl UtilityBalanceError {
    pub fn refusal_code(&self) -> Option<u16> {
        Some(103)
    }
}

impl UnitUtilityDemand {
    /// Compatibility projection for a unit with only one direction of each
    /// service. It does not infer hidden simultaneous heating and cooling.
    pub fn from_output(output: &KernelOutput) -> Self {
        let heat = output.heat_into_unit_j;
        let work = output.shaft_work_by_unit_j;
        Self {
            heating_j: if heat > 0 { heat as u64 } else { 0 },
            cooling_j: if heat < 0 { heat.unsigned_abs() } else { 0 },
            shaft_work_input_j: if work < 0 { work.unsigned_abs() } else { 0 },
            shaft_work_output_j: if work > 0 { work as u64 } else { 0 },
        }
    }

    /// Independently reconcile gross services to the exact signed first-law
    /// terms. Widen before subtraction; no residual or tolerance is hidden.
    pub fn check(&self, output: &KernelOutput) -> Result<(), UtilityBalanceError> {
        let heat = i128::from(self.heating_j) - i128::from(self.cooling_j);
        if heat != i128::from(output.heat_into_unit_j) {
            return Err(UtilityBalanceError::Heat {
                declared_net_j: heat,
                output_net_j: output.heat_into_unit_j,
            });
        }
        let work = i128::from(self.shaft_work_output_j) - i128::from(self.shaft_work_input_j);
        if work != i128::from(output.shaft_work_by_unit_j) {
            return Err(UtilityBalanceError::ShaftWork {
                declared_net_j: work,
                output_net_j: output.shaft_work_by_unit_j,
            });
        }
        Ok(())
    }
}

/// Physical output and gross service demand produced by the same evaluation.
/// A flowsheet checks the directed totals against output Q/W before accepting
/// any unit, and tests shared capacities only at the converged operating point.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelEvaluation {
    pub output: KernelOutput,
    pub utilities: UnitUtilityDemand,
}

impl KernelEvaluation {
    pub fn from_output(output: KernelOutput) -> Self {
        let utilities = UnitUtilityDemand::from_output(&output);
        Self { output, utilities }
    }
}
