//! Graph-pinned rates evaluated against explicit physical interval endpoints.

use crate::network::{Digest32, Encoder, PassportId, SimTimeNs, UnitId};
use crate::{
    CapacityRate, CapacityRateError, FeedFloor, FlowsheetGraph, UtilityCapacity, UtilityKind,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhysicalInterval {
    pub start: SimTimeNs,
    pub end: SimTimeNs,
}

/// Maximum gross mass over all actual inlets of one unit, in fg per period.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedCapacityRate {
    pub unit: UnitId,
    pub maximum_mass: CapacityRate,
}

/// Minimum stable feed on the selected process inlets, in fg per period.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedFloorRate {
    pub unit: UnitId,
    pub passport: PassportId,
    pub inlets: Vec<usize>,
    pub minimum_mass: CapacityRate,
}

/// Shared directed service allowance, in joules per period. Opposite signed
/// duties never cancel. Membership and the fixed rate anchor are graph pins.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UtilityCapacityRate {
    pub passport: PassportId,
    pub kind: UtilityKind,
    pub units: Vec<UnitId>,
    pub maximum_energy: CapacityRate,
}

/// Optional rate constraints in addition to all absolute interval constraints.
/// Replacing this complete set does not change the existing absolute limits.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RateEnvelopes {
    pub feed_capacities: Vec<FeedCapacityRate>,
    pub feed_floors: Vec<FeedFloorRate>,
    pub utility_capacities: Vec<UtilityCapacityRate>,
}

impl RateEnvelopes {
    pub fn is_empty(&self) -> bool {
        self.feed_capacities.is_empty()
            && self.feed_floors.is_empty()
            && self.utility_capacities.is_empty()
    }

    pub fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(&(self.feed_capacities.len() as u64).to_le_bytes());
        for limit in &self.feed_capacities {
            bytes.field(limit.unit.as_str().as_bytes());
            bytes.field(limit.maximum_mass.digest().as_bytes());
        }
        bytes.field(&(self.feed_floors.len() as u64).to_le_bytes());
        for floor in &self.feed_floors {
            bytes.field(floor.unit.as_str().as_bytes());
            bytes.field(floor.passport.as_str().as_bytes());
            bytes.field(floor.minimum_mass.digest().as_bytes());
            bytes.field(&(floor.inlets.len() as u64).to_le_bytes());
            for inlet in &floor.inlets {
                bytes.field(&(*inlet as u64).to_le_bytes());
            }
        }
        bytes.field(&(self.utility_capacities.len() as u64).to_le_bytes());
        for utility in &self.utility_capacities {
            bytes.field(utility.passport.as_str().as_bytes());
            bytes.field(utility.kind.tag());
            bytes.field(utility.maximum_energy.digest().as_bytes());
            bytes.field(&(utility.units.len() as u64).to_le_bytes());
            for unit in &utility.units {
                bytes.field(unit.as_str().as_bytes());
            }
        }
        Digest32::of(
            "forl.flowsheet.rate-envelopes.provisional.v1",
            &bytes.into_bytes(),
        )
    }

    pub(crate) fn passports(&self) -> impl Iterator<Item = &PassportId> {
        self.feed_floors
            .iter()
            .map(|row| &row.passport)
            .chain(self.utility_capacities.iter().map(|row| &row.passport))
    }

    pub(crate) fn evaluate(
        &self,
        interval: PhysicalInterval,
    ) -> Result<EvaluatedRateEnvelopes, CapacityRateError> {
        let mut feed_capacities = BTreeMap::new();
        for row in &self.feed_capacities {
            feed_capacities.insert(
                row.unit.clone(),
                row.maximum_mass.integrate(interval.start, interval.end)?,
            );
        }
        let mut feed_floors = Vec::new();
        for row in &self.feed_floors {
            feed_floors.push(FeedFloor {
                unit: row.unit.clone(),
                passport: row.passport.clone(),
                inlets: row.inlets.clone(),
                minimum_mass_fg: row.minimum_mass.integrate(interval.start, interval.end)?,
            });
        }
        let mut utility_capacities = Vec::new();
        for row in &self.utility_capacities {
            utility_capacities.push(UtilityCapacity {
                passport: row.passport.clone(),
                kind: row.kind,
                units: row.units.clone(),
                maximum_j: row.maximum_energy.integrate(interval.start, interval.end)?,
            });
        }
        Ok(EvaluatedRateEnvelopes {
            declarations: self.digest(),
            interval,
            feed_capacities,
            feed_floors,
            utility_capacities,
        })
    }
}

/// Every computed allowance is retained, including zero demand and zero limits.
/// This evidence binds both interval endpoints and all declared rate identities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvaluatedRateEnvelopes {
    declarations: Digest32,
    interval: PhysicalInterval,
    pub(crate) feed_capacities: BTreeMap<UnitId, i128>,
    pub(crate) feed_floors: Vec<FeedFloor>,
    pub(crate) utility_capacities: Vec<UtilityCapacity>,
}

impl EvaluatedRateEnvelopes {
    pub fn declarations_digest(&self) -> Digest32 {
        self.declarations
    }
    pub fn interval(&self) -> PhysicalInterval {
        self.interval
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

    pub fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(self.declarations.as_bytes());
        bytes.field(&self.interval.start.0.to_le_bytes());
        bytes.field(&self.interval.end.0.to_le_bytes());
        bytes.field(&(self.feed_capacities.len() as u64).to_le_bytes());
        for (unit, maximum) in &self.feed_capacities {
            bytes.field(unit.as_str().as_bytes());
            bytes.field(&maximum.to_le_bytes());
        }
        bytes.field(&(self.feed_floors.len() as u64).to_le_bytes());
        for floor in &self.feed_floors {
            bytes.field(floor.passport.as_str().as_bytes());
            bytes.field(&floor.minimum_mass_fg.to_le_bytes());
        }
        bytes.field(&(self.utility_capacities.len() as u64).to_le_bytes());
        for capacity in &self.utility_capacities {
            bytes.field(capacity.passport.as_str().as_bytes());
            bytes.field(&capacity.maximum_j.to_le_bytes());
        }
        Digest32::of(
            "forl.flowsheet.interval-allowances.provisional.v1",
            &bytes.into_bytes(),
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RateEnvelopeError {
    UnknownUnit(UnitId),
    DuplicateUnitCapacity(UnitId),
    DuplicatePassport(PassportId),
    EmptyInlets(PassportId),
    DuplicateInlet { passport: PassportId, inlet: usize },
    InvalidInlet { passport: PassportId, inlet: usize },
    NonpositiveMinimum(PassportId),
    EmptyUnits(PassportId),
    DuplicateUtilityUnit { passport: PassportId, unit: UnitId },
}

impl FlowsheetGraph {
    pub fn with_rate_envelopes(
        mut self,
        mut rates: RateEnvelopes,
    ) -> Result<Self, RateEnvelopeError> {
        use RateEnvelopeError::*;
        let mut passports: BTreeSet<_> = self
            .feed_floors
            .iter()
            .map(|row| row.passport.clone())
            .chain(
                self.utility_capacities
                    .iter()
                    .map(|row| row.passport.clone()),
            )
            .collect();
        let mut units = BTreeSet::new();
        for limit in &rates.feed_capacities {
            if !self.units.contains_key(&limit.unit) {
                return Err(UnknownUnit(limit.unit.clone()));
            }
            if !units.insert(limit.unit.clone()) {
                return Err(DuplicateUnitCapacity(limit.unit.clone()));
            }
        }
        for floor in &mut rates.feed_floors {
            let node = self
                .units
                .get(&floor.unit)
                .ok_or_else(|| UnknownUnit(floor.unit.clone()))?;
            if !passports.insert(floor.passport.clone()) {
                return Err(DuplicatePassport(floor.passport.clone()));
            }
            if floor.minimum_mass.amount_per_period() == 0 {
                return Err(NonpositiveMinimum(floor.passport.clone()));
            }
            if floor.inlets.is_empty() {
                return Err(EmptyInlets(floor.passport.clone()));
            }
            floor.inlets.sort_unstable();
            for (position, &inlet) in floor.inlets.iter().enumerate() {
                if inlet >= node.spec.inlet_count {
                    return Err(InvalidInlet {
                        passport: floor.passport.clone(),
                        inlet,
                    });
                }
                if position > 0 && floor.inlets[position - 1] == inlet {
                    return Err(DuplicateInlet {
                        passport: floor.passport.clone(),
                        inlet,
                    });
                }
            }
        }
        for utility in &mut rates.utility_capacities {
            if !passports.insert(utility.passport.clone()) {
                return Err(DuplicatePassport(utility.passport.clone()));
            }
            if utility.units.is_empty() {
                return Err(EmptyUnits(utility.passport.clone()));
            }
            utility.units.sort();
            for (position, unit) in utility.units.iter().enumerate() {
                if !self.units.contains_key(unit) {
                    return Err(UnknownUnit(unit.clone()));
                }
                if position > 0 && utility.units[position - 1] == *unit {
                    return Err(DuplicateUtilityUnit {
                        passport: utility.passport.clone(),
                        unit: unit.clone(),
                    });
                }
            }
        }
        rates.feed_capacities.sort_by(|a, b| a.unit.cmp(&b.unit));
        rates
            .feed_floors
            .sort_by(|a, b| a.passport.cmp(&b.passport));
        rates
            .utility_capacities
            .sort_by(|a, b| a.passport.cmp(&b.passport));
        self.rate_envelopes = rates;
        self.refresh_constraint_digest();
        Ok(self)
    }

    pub fn rate_envelopes(&self) -> &RateEnvelopes {
        &self.rate_envelopes
    }
}
