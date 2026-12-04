//! Shared offsite service capacities on the converged physical operating point.
//!
//! A unit-local duty limit cannot enforce the available service shared by
//! several units. These passports sum the selected units' actual, audited heat
//! or shaft-work demands over one accounting interval. Opposite directions do
//! not cancel: heat rejection is not an implicit source of useful process heat.

use crate::network::{Digest32, Encoder, KernelOutput, PassportId, UnitId};
use crate::{FlowsheetGraph, RunError};
use std::collections::{BTreeMap, BTreeSet};

/// Direction of the actual interval energy counted against a shared service.
/// Shaft work is not electrical input unless the supplying card models that
/// conversion. Service grade, availability and membership are caller data.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum UtilityKind {
    Heating,
    Cooling,
    ShaftWorkInput,
    ShaftWorkOutput,
}

impl UtilityKind {
    pub(crate) fn tag(self) -> &'static [u8] {
        match self {
            Self::Heating => b"heating",
            Self::Cooling => b"cooling",
            Self::ShaftWorkInput => b"shaft-work-input",
            Self::ShaftWorkOutput => b"shaft-work-output",
        }
    }

    fn demand_j(self, output: &KernelOutput) -> i128 {
        // Widen before negating: i64::MIN is a valid signed energy term.
        let directed = match self {
            Self::Heating => i128::from(output.heat_into_unit_j),
            Self::Cooling => -i128::from(output.heat_into_unit_j),
            Self::ShaftWorkInput => -i128::from(output.shaft_work_by_unit_j),
            Self::ShaftWorkOutput => i128::from(output.shaft_work_by_unit_j),
        };
        directed.max(0)
    }
}

/// Available energy of a named service for the complete accounting interval.
/// The caller integrates a rate over that interval before supplying this row.
/// Zero availability represents an outage; a negative capacity is invalid.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UtilityCapacity {
    pub passport: PassportId,
    pub kind: UtilityKind,
    /// Distinct units drawing on this service. Groups may overlap when both a
    /// branch capacity and its parent service capacity must bind.
    pub units: Vec<UnitId>,
    pub maximum_j: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UtilityCapacityError {
    DuplicatePassport(PassportId),
    EmptyUnits(PassportId),
    UnknownUnit { passport: PassportId, unit: UnitId },
    DuplicateUnit { passport: PassportId, unit: UnitId },
    NegativeCapacity(PassportId),
}

/// Successful usage rows are sorted by passport and bound into the receipt.
/// The graph digest identifies the complete selected-unit membership.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UtilityUsage {
    pub passport: PassportId,
    pub kind: UtilityKind,
    pub used_j: i128,
    pub maximum_j: i128,
}

impl FlowsheetGraph {
    /// Replace the complete shared-service capacity set. This does not assign
    /// service to omitted units or infer heat recovery between different units.
    /// Explicit heat exchangers or utility kernels must represent such links.
    pub fn with_utility_capacities(
        mut self,
        mut capacities: Vec<UtilityCapacity>,
    ) -> Result<Self, UtilityCapacityError> {
        let mut passports: BTreeSet<_> = self
            .feed_floors
            .iter()
            .map(|floor| floor.passport.clone())
            .chain(self.rate_envelopes.passports().cloned())
            .collect();
        for capacity in &mut capacities {
            if !passports.insert(capacity.passport.clone()) {
                return Err(UtilityCapacityError::DuplicatePassport(
                    capacity.passport.clone(),
                ));
            }
            if capacity.maximum_j < 0 {
                return Err(UtilityCapacityError::NegativeCapacity(
                    capacity.passport.clone(),
                ));
            }
            if capacity.units.is_empty() {
                return Err(UtilityCapacityError::EmptyUnits(capacity.passport.clone()));
            }
            capacity.units.sort();
            for (position, unit) in capacity.units.iter().enumerate() {
                if !self.units.contains_key(unit) {
                    return Err(UtilityCapacityError::UnknownUnit {
                        passport: capacity.passport.clone(),
                        unit: unit.clone(),
                    });
                }
                if position > 0 && capacity.units[position - 1] == *unit {
                    return Err(UtilityCapacityError::DuplicateUnit {
                        passport: capacity.passport.clone(),
                        unit: unit.clone(),
                    });
                }
            }
        }
        capacities.sort_by(|a, b| a.passport.cmp(&b.passport));
        self.utility_capacities = capacities;
        self.refresh_constraint_digest();
        Ok(self)
    }

    pub fn utility_capacities(&self) -> &[UtilityCapacity] {
        &self.utility_capacities
    }

    /// One canonical composition for both builders; replacing floors must not
    /// forget a utility limit, and the builders' invocation order is immaterial.
    pub(crate) fn refresh_constraint_digest(&mut self) {
        let base = self.feed_floor_digest();
        if self.utility_capacities.is_empty() {
            self.digest = base;
        } else {
            let mut bytes = Encoder::new();
            bytes.field(base.as_bytes());
            bytes.field(&(self.utility_capacities.len() as u64).to_le_bytes());
            for capacity in &self.utility_capacities {
                bytes.field(capacity.passport.as_str().as_bytes());
                bytes.field(capacity.kind.tag());
                bytes.field(&capacity.maximum_j.to_le_bytes());
                bytes.field(&(capacity.units.len() as u64).to_le_bytes());
                for unit in &capacity.units {
                    bytes.field(unit.as_str().as_bytes());
                }
            }
            self.digest = Digest32::of(
                "forl.flowsheet.utility-capacities.provisional.v1",
                &bytes.into_bytes(),
            );
        }
        if !self.rate_envelopes.is_empty() {
            let mut bytes = Encoder::new();
            bytes.field(self.digest.as_bytes());
            bytes.field(self.rate_envelopes.digest().as_bytes());
            self.digest = Digest32::of(
                "forl.flowsheet.rate-constrained-graph.provisional.v1", &bytes.into_bytes(),
            );
        }
    }

    pub(crate) fn check_utility_capacities<E>(
        &self,
        outputs: &BTreeMap<UnitId, KernelOutput>,
        rate_capacities: &[UtilityCapacity],
    ) -> Result<Vec<UtilityUsage>, RunError<E>> {
        let mut usage = Vec::with_capacity(self.utility_capacities.len() + rate_capacities.len());
        for capacity in self.utility_capacities.iter().chain(rate_capacities) {
            let mut used_j = 0i128;
            for unit in &capacity.units {
                used_j = used_j
                    .checked_add(capacity.kind.demand_j(&outputs[unit]))
                    .ok_or(RunError::ArithmeticOverflow)?;
            }
            if used_j > capacity.maximum_j {
                return Err(RunError::UtilityCapacity {
                    passport: capacity.passport.clone(),
                    kind: capacity.kind,
                    used_j,
                    maximum_j: capacity.maximum_j,
                });
            }
            usage.push(UtilityUsage {
                passport: capacity.passport.clone(),
                kind: capacity.kind,
                used_j,
                maximum_j: capacity.maximum_j,
            });
        }
        usage.sort_by(|a, b| a.passport.cmp(&b.passport));
        Ok(usage)
    }
}
