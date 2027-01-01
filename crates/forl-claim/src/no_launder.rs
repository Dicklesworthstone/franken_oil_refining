//! What the laws against laundering evidence (§8.4; BD-047) need beside a claim: how one claim enters another, and the
//! score of a calibration. [`Claim::from_origin`](crate::Claim::from_origin) applies the laws.

use crate::claim::ClaimId;
use crate::evidence::{ClaimError, ClaimKind, EvidenceFloor, LaneSet, SubjectWorld};
use crate::state::EpistemicTag;
use forl_types::{Refusal, RightsLabel, TenantId};
use std::collections::{BTreeMap, BTreeSet};

/// How one claim enters another (the table of §7.3; EDR C05). Rights pass along every edge (NL-7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdgeKind {
    NumericDependency,
    ObservationSupport,
    ModelTraining,
    /// The record that resolved the model's forecasts. It says how good the model is and adds no evidence of its own.
    Calibration,
    /// A document about a value. It neither contaminates nor improves it.
    OriginDocumentation,
    /// The earlier claim that this one replaces. Its evidence stays its own.
    Supersession,
    /// A person's review of an import. By itself it raises nothing (§12.2).
    Review,
}

impl EdgeKind {
    pub const ALL: [Self; 7] = [
        Self::NumericDependency,
        Self::ObservationSupport,
        Self::ModelTraining,
        Self::Calibration,
        Self::OriginDocumentation,
        Self::Supersession,
        Self::Review,
    ];

    #[must_use]
    pub const fn propagates_epistemic_floor(self) -> bool {
        matches!(
            self,
            Self::NumericDependency | Self::ObservationSupport | Self::ModelTraining
        )
    }

    #[must_use]
    pub const fn propagates_lanes(self) -> bool {
        !matches!(self, Self::OriginDocumentation | Self::Review)
    }

    /// The name that a claim's digest covers.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NumericDependency => "NumericDependency",
            Self::ObservationSupport => "ObservationSupport",
            Self::ModelTraining => "ModelTraining",
            Self::Calibration => "Calibration",
            Self::OriginDocumentation => "OriginDocumentation",
            Self::Supersession => "Supersession",
            Self::Review => "Review",
        }
    }
}

/// A claim as an input of another one. Only [`Claim::parent`](crate::Claim::parent) makes one, so nobody can write down
/// an input that was never claimed.
#[derive(Clone, Debug)]
pub struct Parent {
    pub(crate) edge: EdgeKind,
    pub(crate) id: ClaimId,
    pub(crate) kind: ClaimKind,
    pub(crate) world: SubjectWorld,
    pub(crate) tenant: Option<TenantId>,
    pub(crate) floor: EvidenceFloor,
    pub(crate) lanes: LaneSet,
    pub(crate) epistemic: EpistemicTag,
    pub(crate) rights: RightsLabel,
    /// The input has no value but this refusal.
    pub(crate) refusal: Option<Refusal>,
}

/// The slots of a forecast family, fixed before the first of them is forecast (DR-X3-13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedSlots(BTreeSet<String>);

impl FixedSlots {
    pub fn new(slots: impl IntoIterator<Item = String>) -> Result<Self, ClaimError> {
        let slots: BTreeSet<String> = slots.into_iter().collect();
        if slots.is_empty() || slots.iter().any(|slot| slot.trim().is_empty()) {
            return Err(ClaimError::WireMalformed { field: "slots" });
        }
        Ok(Self(slots))
    }
}

/// How well a family of forecasts was calibrated, 0 to 1 (NL-8). It has no other constructor than the two here, so nobody
/// can enter one by hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalibrationScore(f64);

impl CalibrationScore {
    /// Of everything that no record has calibrated yet.
    pub const UNCALIBRATED: Self = Self(0.0);

    /// `1 - min(1, max(|cov80 - 0.8| / 0.2, KS))` over all slots. `resolved` says for each slot where the outcome fell in
    /// its forecast, as the forecast's own probability of a smaller value. cov80 is the share between 0.1 and 0.9, and KS
    /// the largest distance of these numbers from an even spread. A slot too few or too many refuses: whoever picks the
    /// forecasts picks the score.
    pub fn over(slots: &FixedSlots, resolved: &BTreeMap<String, f64>) -> Result<Self, ClaimError> {
        let refused = |detail| Err(ClaimError::CalibrationScoreInvalid { detail });
        if !slots.0.iter().eq(resolved.keys()) {
            return refused("the resolved forecasts are not the fixed slots");
        }
        let mut at: Vec<f64> = resolved.values().copied().collect();
        if !at.iter().all(|p| (0.0..=1.0).contains(p)) {
            return refused("a probability lies in 0 to 1");
        }
        at.sort_by(f64::total_cmp);
        let n = at.len() as f64;
        let inside = at.iter().filter(|p| (0.1..=0.9).contains(*p)).count();
        let ks = (1..).zip(&at).fold(0.0_f64, |far, (rank, p)| {
            let rank = f64::from(rank);
            far.max(rank / n - p).max(p - (rank - 1.0) / n)
        });
        let miss = ((inside as f64 / n - 0.8).abs() / 0.2).max(ks);
        Ok(Self(1.0 - miss.min(1.0)))
    }

    #[must_use]
    pub const fn value(self) -> f64 {
        self.0
    }
}
