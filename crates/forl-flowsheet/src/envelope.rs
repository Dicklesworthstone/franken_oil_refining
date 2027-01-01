//! Minimum stable feed passports on converged material, not recycle guesses.
//!
//! BD-111 / plan §16.2.7: an operating point below a physical floor must not
//! silently become a linearly scaled plant. These interval-mass floors name
//! the process inlets that count, so wash water, air or another utility cannot
//! satisfy a crude-charge minimum. A failed floor publishes no trial state.

use crate::limits::{PlantLimit, kilograms};
use crate::network::limits::{LimitUse, Origin};
use crate::network::{
    AtomicWeights, ComponentLayout, Digest32, Encoder, PassportId, ProcessStream, UnitId,
};
use crate::{FlowsheetGraph, RunError};
use std::collections::{BTreeMap, BTreeSet};

/// A supplied physical envelope for one complete accounting interval. A rate
/// passport must first be integrated over that interval by the caller.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedFloor {
    pub unit: UnitId,
    pub passport: PassportId,
    /// Distinct inlet indices; only these actual material streams count.
    pub inlets: Vec<usize>,
    pub minimum_mass_fg: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FeedFloorError {
    UnknownUnit(UnitId),
    DuplicatePassport(PassportId),
    EmptyInlets(PassportId),
    DuplicateInlet { passport: PassportId, inlet: usize },
    InvalidInlet { passport: PassportId, inlet: usize },
    NonpositiveMinimum(PassportId),
    AboveUnitCapacity(PassportId),
}

impl FlowsheetGraph {
    /// Replace the complete floor set after validating and canonicalizing it.
    /// The same set in any order has the same identity. Reapplying it is
    /// idempotent; passing an empty set removes only the floors from identity.
    /// Floors do not change any kernel's reaction-card identity or port roster.
    pub fn with_feed_floors(mut self, mut floors: Vec<FeedFloor>) -> Result<Self, FeedFloorError> {
        let mut passports: BTreeSet<_> = self
            .utility_capacities
            .iter()
            .map(|capacity| capacity.passport.clone())
            .chain(self.rate_envelopes.passports().cloned())
            .collect();
        for floor in &mut floors {
            let node = self
                .units
                .get(&floor.unit)
                .ok_or_else(|| FeedFloorError::UnknownUnit(floor.unit.clone()))?;
            if !passports.insert(floor.passport.clone()) {
                return Err(FeedFloorError::DuplicatePassport(floor.passport.clone()));
            }
            if floor.minimum_mass_fg <= 0 {
                return Err(FeedFloorError::NonpositiveMinimum(floor.passport.clone()));
            }
            if node
                .max_feed_mass_fg
                .is_some_and(|maximum| floor.minimum_mass_fg > maximum)
            {
                return Err(FeedFloorError::AboveUnitCapacity(floor.passport.clone()));
            }
            if floor.inlets.is_empty() {
                return Err(FeedFloorError::EmptyInlets(floor.passport.clone()));
            }
            floor.inlets.sort_unstable();
            for (position, &inlet) in floor.inlets.iter().enumerate() {
                if inlet >= node.spec.inlet_count {
                    return Err(FeedFloorError::InvalidInlet {
                        passport: floor.passport.clone(),
                        inlet,
                    });
                }
                if position > 0 && floor.inlets[position - 1] == inlet {
                    return Err(FeedFloorError::DuplicateInlet {
                        passport: floor.passport.clone(),
                        inlet,
                    });
                }
            }
        }
        floors.sort_by(|a, b| a.passport.cmp(&b.passport));
        self.feed_floors = floors;
        self.refresh_constraint_digest();
        Ok(self)
    }

    pub(crate) fn feed_floor_digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(self.structure_digest.as_bytes());
        bytes.field(&(self.feed_floors.len() as u64).to_le_bytes());
        for floor in &self.feed_floors {
            bytes.field(floor.unit.as_str().as_bytes());
            bytes.field(floor.passport.as_str().as_bytes());
            bytes.field(&floor.minimum_mass_fg.to_le_bytes());
            bytes.field(&(floor.inlets.len() as u64).to_le_bytes());
            for inlet in &floor.inlets {
                bytes.field(&(*inlet as u64).to_le_bytes());
            }
        }
        if self.feed_floors.is_empty() {
            self.structure_digest
        } else {
            Digest32::of(
                "forl.flowsheet.feed-floors.provisional.v1",
                &bytes.into_bytes(),
            )
        }
    }

    pub fn feed_floors(&self) -> &[FeedFloor] {
        &self.feed_floors
    }

    pub(crate) fn check_feed_floors<E>(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        inputs: &BTreeMap<UnitId, Vec<ProcessStream>>,
        rate_floors: &[FeedFloor],
    ) -> Result<Vec<PlantLimit>, RunError<E>> {
        let mut limits = Vec::new();
        for floor in self.feed_floors.iter().chain(rate_floors) {
            let mut mass_fg = 0i128;
            for &index in &floor.inlets {
                let elements = inputs[&floor.unit][index]
                    .inventory
                    .elements(layout)
                    .map_err(|source| RunError::Inventory {
                        unit: floor.unit.clone(),
                        source,
                    })?;
                let mass = weights
                    .mass_fg(&elements)
                    .map_err(|source| RunError::Inventory {
                        unit: floor.unit.clone(),
                        source,
                    })?;
                mass_fg = mass_fg
                    .checked_add(mass)
                    .ok_or(RunError::ArithmeticOverflow)?;
            }
            if mass_fg < floor.minimum_mass_fg {
                return Err(RunError::UnstableFeed {
                    unit: floor.unit.clone(),
                    passport: floor.passport.clone(),
                    mass_fg,
                    minimum_fg: floor.minimum_mass_fg,
                });
            }
            let used = LimitUse::new(
                Origin::Physical,
                "least-feed",
                "feed of the interval (kg)",
                kilograms(mass_fg),
                [kilograms(floor.minimum_mass_fg), f64::INFINITY],
            );
            let used = used.with_passport(floor.passport.clone());
            limits.push(PlantLimit::at(&floor.unit, used));
        }
        Ok(limits)
    }
}
