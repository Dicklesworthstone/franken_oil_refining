//! What can stop a plant, in one list (BD-111; plan §16.2.7).
//!
//! Each unit tells of its own limits ([`KernelOutput::limits`](crate::network::KernelOutput)). To these a flowsheet adds the
//! limits that only it knows: the least and the most feed of a unit, and the services that several units share.

pub use crate::network::limits::{End, LimitUse, Origin};
use crate::network::{PassportId, UnitId};
use crate::{FlowsheetResult, UtilityKind, UtilityUsage};

/// A limit, and where in the plant it is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantLimit {
    /// `None` for a service that several units share.
    pub unit: Option<UnitId>,
    pub used: LimitUse,
}

impl PlantLimit {
    pub(crate) fn at(unit: &UnitId, used: LimitUse) -> Self {
        Self {
            unit: Some(unit.clone()),
            used,
        }
    }

    fn of_service(usage: &UtilityUsage) -> Self {
        let variable = match usage.kind {
            UtilityKind::Heating => "heat from a shared service (J)",
            UtilityKind::Cooling => "heat to a shared service (J)",
            UtilityKind::ShaftWorkInput => "work from a shared service (J)",
            UtilityKind::ShaftWorkOutput => "work to a shared service (J)",
        };
        let supported = [0.0, usage.maximum_j as f64];
        let used = usage.used_j as f64;
        let used = LimitUse::new(Origin::Physical, "service", variable, used, supported);
        Self {
            unit: None,
            used: used.with_passport(usage.passport.clone()),
        }
    }

    /// `None` if the limit was given no id and the unit's site has no number.
    pub fn passport(&self) -> Option<PassportId> {
        match &self.unit {
            Some(unit) => self.used.passport(unit),
            None => self.used.given().cloned(),
        }
    }
}

impl FlowsheetResult {
    /// All limits of the accepted step, the one with the least room first.
    pub fn limits(&self) -> Vec<PlantLimit> {
        let units = self.units.iter();
        let mut all: Vec<_> = units
            .flat_map(|(unit, output)| {
                let told = output.limits.iter();
                told.map(|used| PlantLimit::at(unit, used.clone()))
            })
            .chain(self.receipt.feed_limits.iter().cloned())
            .chain(self.receipt.utilities.iter().map(PlantLimit::of_service))
            .collect();
        nearest_first(&mut all);
        all
    }
}

pub(crate) fn kilograms(femtograms: i128) -> f64 {
    femtograms as f64 / 1e18 // numbers: exact
}

/// Puts the limit with the least room first, for a plant of several flowsheets.
pub fn nearest_first(limits: &mut [PlantLimit]) {
    limits.sort_by(|a, b| a.used.room().total_cmp(&b.used.room()));
}
