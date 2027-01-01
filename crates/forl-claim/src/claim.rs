//! Core `Claim<T>`, `ClaimBody<T>`, derived `ClaimId`,
//! and computed `gate_eligible_for_site_claim` (§7, §8; BD-046).

use crate::evidence::{
    ClaimColor, ClaimKind, EventObservationClass, EvidenceFloor, LaneSet, SubjectWorld,
    project_color,
};
use crate::no_launder::EdgeKind;
use crate::state::EpistemicTag;
use crate::value::ClaimPayload;
use forl_qty::{Additivity, ExtBy, WeightBasis};
use forl_types::{AxisStamp, Digest32, Encoder, RightsLabel, TenantId};

/// Domain tag for canonical `ClaimId` hashing (INV-RET-15).
pub const CLAIM_DOMAIN: &str = "forl.claim.v1";

/// Content-addressed claim identifier (`BLAKE3("forl.claim.v1" || canonical(ClaimBody))`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClaimId(pub Digest32);

/// FE-38 validation scope attached to a claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationScope {
    pub validity_box: String,
    pub calibration: Option<Digest32>,
    pub transfer: Option<Digest32>,
}

/// Canonical hashed body of a [`Claim`] (holds NO `id`; INV-RET-02, INV-RET-15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimBody<T: ClaimPayload> {
    pub subject: String,
    pub prop_key: String,
    pub support: String,
    pub additivity: Additivity,
    pub value: T,
    pub epistemic: EpistemicTag,
    pub evidence: EvidenceFloor,
    pub subject_world: SubjectWorld,
    pub kind: ClaimKind,
    pub lanes: LaneSet,
    pub scope: ValidationScope,
    pub observation: Option<EventObservationClass>,
    pub rights: RightsLabel,
    pub pilot_tenant: Option<TenantId>,
    pub authority: String,
    pub time: AxisStamp,
    pub supersedes: Option<ClaimId>,
    /// The QA record or channel value that a measurement stands in.
    pub record: Option<Digest32>,
    /// The claims that this one is built on, in order and without repetition (§7.3).
    pub inputs: Vec<(EdgeKind, ClaimId)>,
}

pub(crate) const fn by_name(by: ExtBy) -> &'static str {
    match by {
        ExtBy::Mass => "Mass",
        ExtBy::Moles => "Moles",
        ExtBy::Energy => "Energy",
    }
}

pub(crate) const fn basis_name(basis: WeightBasis) -> &'static str {
    match basis {
        WeightBasis::MassFraction => "MassFraction",
        WeightBasis::MoleFraction => "MoleFraction",
        WeightBasis::VolumeFraction => "VolumeFraction",
    }
}

fn encode_additivity(additivity: &Additivity, enc: &mut Encoder) {
    match additivity {
        Additivity::Extensive { by } => {
            enc.field(b"Extensive");
            enc.field(by_name(*by).as_bytes());
        }
        Additivity::StdVolume { shrinkage } => {
            enc.field(b"StdVolume");
            // The byte stood for "a card is named" when a tag could lack one. It stays, so that no digest moves.
            enc.field(&[1]);
            enc.field(shrinkage.as_str().as_bytes());
        }
        Additivity::IntensiveWeighted { basis } => {
            enc.field(b"IntensiveWeighted");
            enc.field(basis_name(*basis).as_bytes());
        }
        Additivity::NonAdditive { rule } => {
            enc.field(b"NonAdditive");
            enc.field(&[1]);
            enc.field(rule.as_str().as_bytes());
        }
        Additivity::Refuse => {
            enc.field(b"Refuse");
        }
    }
}

impl<T: ClaimPayload> ClaimBody<T> {
    /// Canonical byte representation hashed into [`ClaimId`].
    #[must_use]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(CLAIM_DOMAIN.as_bytes());
        enc.field(self.subject.as_bytes());
        enc.field(self.prop_key.as_bytes());
        enc.field(self.support.as_bytes());
        let mut add_enc = Encoder::new();
        encode_additivity(&self.additivity, &mut add_enc);
        enc.field(&add_enc.into_bytes());
        enc.field(&self.value.encode_payload());
        enc.field(self.epistemic.as_str().as_bytes());
        self.evidence.encode_into(&mut enc);
        self.subject_world.encode_into(&mut enc);
        enc.field(self.kind.as_str().as_bytes());
        enc.field(&[self.lanes.bits()]);
        enc.field(self.scope.validity_box.as_bytes());
        match self.scope.calibration {
            None => enc.field(&[]),
            Some(d) => enc.field(d.as_bytes()),
        }
        match self.scope.transfer {
            None => enc.field(&[]),
            Some(d) => enc.field(d.as_bytes()),
        }
        match self.observation {
            None => enc.field(&[]),
            Some(obs) => enc.field(obs.as_str().as_bytes()),
        }
        enc.field(&self.rights.encode());
        match &self.pilot_tenant {
            None => enc.field(&[]),
            Some(t) => enc.field(t.as_str().as_bytes()),
        }
        enc.field(self.authority.as_bytes());
        enc.field(&self.time.encode());
        match self.supersedes {
            None => enc.field(&[]),
            Some(prev) => enc.field(prev.0.as_bytes()),
        }
        match self.record {
            None => enc.field(&[]),
            Some(record) => enc.field(record.as_bytes()),
        }
        let mut inputs = Encoder::new();
        for (edge, id) in &self.inputs {
            inputs.field(edge.as_str().as_bytes());
            inputs.field(id.0.as_bytes());
        }
        enc.field(&inputs.into_bytes());
        enc.into_bytes()
    }

    #[must_use]
    pub fn derived_id(&self) -> ClaimId {
        ClaimId(Digest32::of(CLAIM_DOMAIN, &self.canonical_bytes()))
    }
}

/// Validated, immutable claim envelope with private fields (EDR C05, INV-RET-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim<T: ClaimPayload> {
    id: ClaimId,
    body: ClaimBody<T>,
}

impl<T: ClaimPayload> Claim<T> {
    /// For `entry` only, which has checked where the body comes from.
    pub(crate) fn new(body: ClaimBody<T>) -> Self {
        let id = body.derived_id();
        Self { id, body }
    }

    #[must_use]
    pub const fn id(&self) -> ClaimId {
        self.id
    }

    #[must_use]
    pub const fn body(&self) -> &ClaimBody<T> {
        &self.body
    }

    /// Computed, NEVER caller-set (§7.3, LN-1, LN-2a):
    /// - `false` whenever `subject_world` is an archetype or synthetic world;
    /// - `false` whenever `lanes` contains a world lane unless `kind` is `Forecast` or
    ///   `Counterfactual` about a real target with an admitted `TransferValidation` id;
    /// - `false` when the claim's evidence floor contains `Assertion`.
    #[must_use]
    pub fn gate_eligible_for_site_claim(&self) -> bool {
        if !self.body.subject_world.is_real() {
            return false;
        }
        if self.body.evidence.contains_assertion() || self.body.value.is_refused() {
            return false;
        }
        if self.body.lanes.contains_world_lane() {
            return matches!(
                self.body.kind,
                ClaimKind::Forecast | ClaimKind::Counterfactual
            ) && self.body.scope.transfer.is_some();
        }
        true
    }

    /// Computed colour view (§8.2).
    #[must_use]
    pub fn color(&self) -> ClaimColor {
        project_color(&self.body.evidence, self.body.scope.calibration.is_some())
    }
}
