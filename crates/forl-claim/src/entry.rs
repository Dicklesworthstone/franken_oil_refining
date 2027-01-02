//! How a claim comes about: built from its origin (§8.1), or decoded from what somebody sent (§7.3; BD-046).
//!
//! A [`ClaimBody`] is plain data that anyone can write down. A [`Claim`] is not: its evidence comes from a record or from
//! other claims, and the caller names who vouches for them.

use crate::claim::{CLAIM_DOMAIN, Claim, ClaimBody, ClaimId, ValidationScope};
use crate::evidence::{
    ClaimError, ClaimKind, ClaimOrigin, EventObservationClass, EvidenceClass, EvidenceFloor,
    EvidenceLane, LaneSet, SubjectWorld,
};
use crate::no_launder::{EdgeKind, Parent};
use crate::state::{EpistemicTag, conjoin_epistemic};
use crate::transfer::TransferCitation;
use crate::value::ClaimPayload;
use crate::wire::ClaimWire;
use forl_qty::Additivity;
use forl_types::{AxisStamp, Digest32, RightsLabel, TenantId};

/// What the caller's own store can vouch for. This crate reads nothing and takes nobody's word for evidence, so whoever
/// builds or decodes a claim names the one that knows.
pub trait Vouch {
    /// Is there a QA record or a channel value with this digest, for this subject?
    fn has_record(&self, record: Digest32, subject: &str) -> bool;
    /// Was this very claim built here by [`Claim::from_origin`]?
    fn issued(&self, claim: ClaimId) -> bool;
}

/// Vouches for nothing. Enough for every origin but an instrument, and for decoding what a stranger sent.
#[derive(Clone, Copy, Debug)]
pub struct Nobody;

impl Vouch for Nobody {
    fn has_record(&self, _record: Digest32, _subject: &str) -> bool {
        false
    }

    fn issued(&self, _claim: ClaimId) -> bool {
        false
    }
}

/// What a claim says, beside where it comes from.
#[derive(Clone, Debug)]
pub struct Statement<T: ClaimPayload> {
    pub subject: String,
    pub prop_key: String,
    pub support: String,
    pub additivity: Additivity,
    pub value: T,
    pub epistemic: EpistemicTag,
    pub validity_box: String,
    pub rights: RightsLabel,
    pub authority: String,
    pub time: AxisStamp,
    pub supersedes: Option<ClaimId>,
}

/// What an origin fixes about a claim.
struct Entry {
    evidence: EvidenceFloor,
    world: SubjectWorld,
    kind: ClaimKind,
    lanes: LaneSet,
    tenant: Option<TenantId>,
    observation: Option<EventObservationClass>,
    record: Option<Digest32>,
    parents: Vec<Parent>,
}

impl Entry {
    fn new(
        class: EvidenceClass,
        world: SubjectWorld,
        kind: ClaimKind,
        lanes: LaneSet,
        tenant: Option<TenantId>,
    ) -> Self {
        Self {
            evidence: EvidenceFloor::singleton(class),
            world,
            kind,
            lanes,
            tenant,
            observation: None,
            record: None,
            parents: Vec::new(),
        }
    }
}

const fn refused(detail: &'static str) -> ClaimError {
    ClaimError::CallerSetEvidenceRefused { detail }
}

fn of_a_model(p: &Parent) -> bool {
    matches!(p.edge, EdgeKind::ModelTraining | EdgeKind::Calibration)
}

/// Only an instrument, a laboratory or a channel observes.
fn not_observed(kind: ClaimKind) -> Result<ClaimKind, ClaimError> {
    if kind == ClaimKind::Observation {
        return Err(refused("this origin observes nothing"));
    }
    Ok(kind)
}

/// §8.1's entry rules: with which class, kind and lanes a claim of this origin enters.
fn enter(origin: ClaimOrigin, on: &str, vouch: &dyn Vouch) -> Result<Entry, ClaimError> {
    match origin {
        ClaimOrigin::InstrumentOrLabQa {
            record,
            lane,
            subject,
            observation_class,
            pilot_tenant,
        } => {
            if !vouch.has_record(record, on) {
                let what = "the record of this measurement";
                return Err(ClaimError::NotVouchedFor { what });
            }
            let lanes = LaneSet::singleton(lane);
            let kind = ClaimKind::Observation;
            let entry = Entry::new(EvidenceClass::Measured, subject, kind, lanes, pilot_tenant);
            Ok(Entry {
                observation: observation_class,
                record: Some(record),
                ..entry
            })
        }
        // NL-2: a transform hands on the lowest classes of its inputs and is itself no better than `Derived`. A ledger adds
        // up entries and takes nothing away from them.
        ClaimOrigin::DeterministicTransform { parents, subject } => {
            let kind = computed_kind(&parents);
            from_inputs(parents, subject, kind, EvidenceFloor::derive_transform)
        }
        ClaimOrigin::LedgerClosure { parents, subject } => {
            let kind = ClaimKind::ArithmeticIdentity;
            from_inputs(parents, subject, kind, EvidenceFloor::meet)
        }
        ClaimOrigin::ModelKernel {
            inputs,
            subject,
            lanes,
            kind,
            pilot_tenant,
        } => {
            if !matches!(kind, ClaimKind::Forecast | ClaimKind::Counterfactual) {
                return Err(refused("a model gives a Forecast or a Counterfactual"));
            }
            let class = EvidenceClass::ModelledUncalibrated;
            let mut floors = vec![EvidenceFloor::singleton(class.clone())];
            floors.extend(with_evidence(&inputs).map(|p| p.floor.clone()));
            Ok(Entry {
                evidence: EvidenceFloor::meet(&floors)?,
                parents: inputs,
                ..Entry::new(class, subject, kind, lanes, pilot_tenant)
            })
        }
        ClaimOrigin::Analogue {
            aoa,
            subject,
            lanes,
            kind,
            pilot_tenant,
        } => {
            if aoa.trim().is_empty() {
                return Err(ClaimError::WireMalformed { field: "aoa" });
            }
            let class = EvidenceClass::Transferred { aoa };
            let kind = not_observed(kind)?;
            Ok(Entry::new(class, subject, kind, lanes, pilot_tenant))
        }
        ClaimOrigin::Elicitation {
            subject,
            lanes,
            kind,
            pilot_tenant,
        } => {
            let kind = not_observed(kind)?;
            let class = EvidenceClass::Elicited;
            Ok(Entry::new(class, subject, kind, lanes, pilot_tenant))
        }
        ClaimOrigin::DeclaredPremise {
            subject,
            lanes,
            kind,
            pilot_tenant,
        } => {
            let kind = not_observed(kind)?;
            let class = EvidenceClass::Assumed;
            Ok(Entry::new(class, subject, kind, lanes, pilot_tenant))
        }
        ClaimOrigin::UnreviewedAssertion {
            subject,
            lanes,
            kind,
            pilot_tenant,
        } => {
            let class = EvidenceClass::Assertion;
            Ok(Entry::new(class, subject, kind, lanes, pilot_tenant))
        }
    }
}

/// What is computed has no evidence and no lanes but those of its inputs.
fn from_inputs(
    parents: Vec<Parent>,
    subject: SubjectWorld,
    kind: ClaimKind,
    floor: fn(&[EvidenceFloor]) -> Result<EvidenceFloor, ClaimError>,
) -> Result<Entry, ClaimError> {
    if parents.iter().any(of_a_model) {
        return Err(refused("only a model is trained and calibrated"));
    }
    let Some(first) = with_evidence(&parents).next() else {
        return Err(ClaimError::WireMalformed { field: "parents" });
    };
    let floors: Vec<EvidenceFloor> = with_evidence(&parents).map(|p| p.floor.clone()).collect();
    Ok(Entry {
        evidence: floor(&floors)?,
        world: subject,
        kind,
        lanes: first.lanes,
        tenant: None,
        observation: None,
        record: None,
        parents,
    })
}

/// The inputs whose evidence limits that of the claim.
fn with_evidence(parents: &[Parent]) -> impl Iterator<Item = &Parent> {
    let passes = |p: &&Parent| p.edge.propagates_epistemic_floor();
    parents.iter().filter(passes)
}

/// The kind of what is computed from such claims: the least settled of theirs. The order is our reading of §8.1, which
/// names the kind of every other origin.
fn computed_kind(parents: &[Parent]) -> ClaimKind {
    [
        ClaimKind::Counterfactual,
        ClaimKind::Forecast,
        ClaimKind::Observation,
        ClaimKind::AdministrativeRecord,
    ]
    .into_iter()
    .find(|kind| with_evidence(parents).any(|p| p.kind == *kind))
    .unwrap_or(ClaimKind::ArithmeticIdentity)
}

/// The one pilot whose data went in (LN-5). A claim names one, so the data of two do not mix here.
fn one_tenant(own: Option<TenantId>, parents: &[Parent]) -> Result<Option<TenantId>, ClaimError> {
    let mut found = own;
    for tenant in parents.iter().filter_map(|p| p.tenant.as_ref()) {
        if found.as_ref().is_some_and(|other| other != tenant) {
            let field = "pilot_tenant";
            return Err(ClaimError::WireMalformed { field });
        }
        found = Some(tenant.clone());
    }
    Ok(found)
}

/// An estimate is no measurement, whoever says so.
fn agrees(value: &impl ClaimPayload, kind: ClaimKind) -> Result<(), ClaimError> {
    if value.fits(kind) {
        return Ok(());
    }
    Err(refused(
        "the value was made in another way than a claim of this kind says",
    ))
}

/// What holds for every claim, built here or sent: LN-1, LN-2 and LN-5.
fn check_lanes(
    world: &SubjectWorld,
    lanes: LaneSet,
    kind: ClaimKind,
    tenant: Option<&TenantId>,
) -> Result<(), ClaimError> {
    let of_the_site = matches!(
        kind,
        ClaimKind::Observation | ClaimKind::AdministrativeRecord
    );
    if world.is_real() && lanes.contains_world_lane() && of_the_site {
        return Err(ClaimError::WorldOriginPromotionRefused {
            detail: "world-origin claim cannot be an Observation or AdministrativeRecord about a real target",
        });
    }
    if lanes.contains_pilot() && tenant.is_none() {
        return Err(ClaimError::PilotTenantRequired);
    }
    Ok(())
}

impl<T: ClaimPayload> Claim<T> {
    /// Build a claim from its origin (§8.1). The origin fixes the evidence, and the inputs fix what they hand on. A
    /// measurement needs a record that `vouch` knows. A citation counts only for the claim that it was asked about.
    pub fn from_origin(
        origin: ClaimOrigin,
        says: Statement<T>,
        transfer: Option<&TransferCitation>,
        vouch: &dyn Vouch,
    ) -> Result<Self, ClaimError> {
        says.value.check()?;
        if matches!(origin, ClaimOrigin::LedgerClosure { .. }) && !says.value.is_exact() {
            return Err(refused("only an exact value closes a ledger"));
        }
        let mut entry = enter(origin, &says.subject, vouch)?;
        agrees(&says.value, entry.kind)?;
        // NL-6: what is computed with a refused value is refused.
        let refusal = with_evidence(&entry.parents).find_map(|p| p.refusal.clone());
        if let Some(refusal) = refusal {
            return Err(ClaimError::RefusalAbsorbing(refusal));
        }
        // LN-1: a claim about an archetype or a synthetic world comes from there, whatever its author says.
        let own = match entry.world {
            SubjectWorld::Real(_) => None,
            SubjectWorld::Archetype(_) => Some(EvidenceLane::ArchetypeSimulated),
            SubjectWorld::Synthetic(_) => Some(EvidenceLane::SyntheticTruth),
        };
        if let Some(lane) = own {
            entry.lanes = entry.lanes.union(LaneSet::singleton(lane));
        }
        // Such a claim may train or calibrate a model of a real site. It is never an input of the site's numbers.
        let number_of_a_world = |p: &Parent| {
            !p.world.is_real()
                && matches!(
                    p.edge,
                    EdgeKind::NumericDependency | EdgeKind::ObservationSupport
                )
        };
        if own.is_none() && entry.parents.iter().any(number_of_a_world) {
            return Err(ClaimError::WorldOriginPromotionRefused {
                detail: "a claim about an archetype or a synthetic world is no input of one about a real target",
            });
        }
        for parent in &entry.parents {
            if parent.edge.propagates_lanes() {
                entry.lanes = entry.lanes.union(parent.lanes);
            }
        }
        let tenant = one_tenant(entry.tenant, &entry.parents)?;
        check_lanes(&entry.world, entry.lanes, entry.kind, tenant.as_ref())?;
        if let Some(citation) = transfer {
            let asked = citation.asked();
            let same = matches!(&entry.world, SubjectWorld::Real(site) if *site == asked.target)
                && says.subject == format!("{}/{}", asked.target, asked.unit)
                && entry.kind == asked.kind
                && says.time == asked.at;
            if !same {
                return Err(ClaimError::OutsideValidationScope {
                    detail: "the transfer validation was asked about another claim".into(),
                });
            }
        }

        let mut states = vec![says.epistemic];
        states.extend(with_evidence(&entry.parents).map(|p| p.epistemic));
        let handed_on = entry.parents.iter().map(|p| &p.rights);
        let cited = transfer.map(TransferCitation::rights);
        let mut rights = RightsLabel::union(handed_on.chain(cited).chain([&says.rights]));
        // Readers are held against the label (§7.6), so the pilot stands there whatever the author says.
        rights.tenants.extend(tenant.clone());
        let mut inputs: Vec<(EdgeKind, ClaimId)> =
            entry.parents.iter().map(|p| (p.edge, p.id)).collect();
        inputs.sort_unstable();
        inputs.dedup();
        Ok(Self::new(ClaimBody {
            subject: says.subject,
            prop_key: says.prop_key,
            support: says.support,
            additivity: says.additivity,
            value: says.value,
            epistemic: conjoin_epistemic(&states),
            evidence: entry.evidence,
            subject_world: entry.world,
            kind: entry.kind,
            lanes: entry.lanes,
            scope: ValidationScope {
                validity_box: says.validity_box,
                calibration: None,
                transfer: transfer.map(TransferCitation::transfer_validation_id),
            },
            observation: entry.observation,
            rights,
            pilot_tenant: tenant,
            authority: says.authority,
            time: says.time,
            supersedes: says.supersedes,
            record: entry.record,
            inputs,
        }))
    }

    /// This claim as it is stored or sent.
    #[must_use]
    pub fn to_wire(&self) -> ClaimWire {
        ClaimWire {
            id: self.id(),
            asserted: None,
            body: self.body().canonical_bytes(),
        }
    }

    /// Decode a claim that somebody sent or stored (PO-RET-07, INV-RET-15). Its digest shows only that the body arrived
    /// whole, and anyone can compute it. So evidence, a calibration, a validation or an exact integer counts only if
    /// `vouch` issued this very claim. Of a stranger's claim nothing is taken but an unreviewed `Assertion`.
    pub fn from_wire(wire: &ClaimWire, vouch: &dyn Vouch) -> Result<Self, ClaimError> {
        if wire.asserted.is_some() {
            return Err(refused("the sender graded the claim"));
        }
        wire.id.0.verify(CLAIM_DOMAIN, &wire.body)?;
        let body: ClaimBody<T> = ClaimBody::decode(&wire.body)?;
        agrees(&body.value, body.kind)?;
        check_lanes(
            &body.subject_world,
            body.lanes,
            body.kind,
            body.pilot_tenant.as_ref(),
        )?;
        let labelled = |pilot| body.rights.tenants.contains(pilot);
        if !body.pilot_tenant.as_ref().is_none_or(labelled) {
            return Err(ClaimError::WireMalformed { field: "rights" });
        }
        let modest = body.evidence == EvidenceFloor::singleton(EvidenceClass::Assertion)
            && body.scope.calibration.is_none()
            && body.scope.transfer.is_none()
            && !body.value.is_exact();
        if !modest && !vouch.issued(wire.id) {
            let what = "the evidence of this claim";
            return Err(ClaimError::NotVouchedFor { what });
        }
        Ok(Self::new(body))
    }

    /// This claim as an input of another one.
    #[must_use]
    pub fn parent(&self, edge: EdgeKind) -> Parent {
        let body = self.body();
        Parent {
            id: self.id(),
            kind: body.kind,
            world: body.subject_world.clone(),
            tenant: body.pilot_tenant.clone(),
            edge,
            floor: body.evidence.clone(),
            lanes: body.lanes,
            epistemic: body.epistemic,
            rights: body.rights.clone(),
            refusal: body.value.refusal().cloned(),
        }
    }
}
