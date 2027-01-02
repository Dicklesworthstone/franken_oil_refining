//! Affirmative use (FE-37; EDR CD-03; §49.3): `UseGrant`, `use_decision`, the quarantine-capture default and the
//! 514 terms check.
//!
//! A `RightsLabel` says what a permitted act may emit; a `UseGrant` says whether the act is permitted at all. Every
//! fetch, retain, analysis, fit and redistribution asks `use_decision`, one decision per action. The decision is a
//! pure function of its arguments: the instant is an input and no clock is read.

use crate::ids::{LicenceId, SeriesId, StatuteRef, TerritoryId, UseGrantId};
use crate::licence::LicenceObligation;
use forl_types::{
    Digest32, LicenceObligationId, Refusal, RefusalAdapterError, RightsLabel, SourceId, TenantId,
    UtcInstant, VintageId,
};
use std::{collections::BTreeSet, fmt};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum UseAction {
    Fetch,
    Retain,
    Analyze,
    Fit,
    RedistributeRaw,
    RedistributeDerived,
}

impl UseAction {
    pub const ALL: [Self; 6] = [
        Self::Fetch,
        Self::Retain,
        Self::Analyze,
        Self::Fit,
        Self::RedistributeRaw,
        Self::RedistributeDerived,
    ];
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum UsePurpose {
    Commercial,
    NonCommercial,
    Research,
    Regulatory,
}

impl UsePurpose {
    pub const ALL: [Self; 4] = [
        Self::Commercial,
        Self::NonCommercial,
        Self::Research,
        Self::Regulatory,
    ];
}

/// The evidence a grant rests on (§49.3 use rule 3). Grants come only from evidence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GrantBasis {
    PublicDomain(StatuteRef),
    OpenLicence(LicenceId),
    PublishedTerms {
        snapshot: Digest32,
    },
    Contract(Digest32),
    WrittenConsent(Digest32),
    CounselOpinion(Digest32),
    /// The default for a row with unknown terms: `Fetch` and `Retain` into the quarantine store only.
    QuarantineCapture,
}

/// The legal object a grant covers (§49.3 use rule 5): a `FactTuple` grant never covers the bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ArtifactType {
    Bytes,
    Compilation,
    FactTuple,
}

/// The vintages a grant covers. Vintage ids are opaque tokens, so a grant lists them or covers them all.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VintageRange {
    All,
    Listed(BTreeSet<VintageId>),
}

impl VintageRange {
    pub fn contains(&self, vintage: &VintageId) -> bool {
        match self {
            Self::All => true,
            Self::Listed(vintages) => vintages.contains(vintage),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtifactScope {
    /// Empty: every series of the source.
    pub series: BTreeSet<SeriesId>,
    pub vintages: VintageRange,
    pub artifact_type: ArtifactType,
}

impl ArtifactScope {
    /// Every series and vintage of the source, as one artifact type.
    pub fn whole_source(artifact_type: ArtifactType) -> Self {
        Self {
            series: BTreeSet::new(),
            vintages: VintageRange::All,
            artifact_type,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Territories {
    Any,
    Only(BTreeSet<TerritoryId>),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Revocability {
    Irrevocable,
    RevocableOnNotice,
    AtWill,
}

/// Whom a grant covers. Only a public-domain or open-licence grant covers every tenant; any other grant names its
/// one tenant, so a grant is never borrowed (§49.3 use rule 3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Grantee {
    EveryTenant,
    Tenant(TenantId),
}

/// The fields of a recorded grant; `UseGrant::new` validates them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrantSpec {
    pub id: UseGrantId,
    pub grantee: Grantee,
    pub source: SourceId,
    pub scope: ArtifactScope,
    pub actions: BTreeSet<UseAction>,
    pub purposes: BTreeSet<UsePurpose>,
    /// The grant is valid from this instant, inclusive.
    pub valid_from: UtcInstant,
    /// Until this instant, exclusive; `None` is open-ended.
    pub valid_until: Option<UtcInstant>,
    pub territory: Territories,
    /// Obligations joined into every permitted act's output label (INV-DATA-07).
    pub conditions: BTreeSet<LicenceObligationId>,
    pub basis: GrantBasis,
    pub evidence: Vec<Digest32>,
    pub revocability: Revocability,
}

/// A grant whose shape `UseGrant::new` has checked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UseGrant(GrantSpec);

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GrantError {
    NoActions {
        id: UseGrantId,
    },
    NoPurposes {
        id: UseGrantId,
    },
    EmptyInterval {
        id: UseGrantId,
    },
    /// A grant to every tenant needs a public-domain or open-licence basis.
    SharedGrantNeedsOpenBasis {
        id: UseGrantId,
    },
    /// A quarantine-capture grant names one principal and grants exactly `Fetch` and `Retain`.
    QuarantineShape {
        id: UseGrantId,
    },
    /// A condition outside the licence catalogue.
    UnknownCondition {
        id: UseGrantId,
        condition: LicenceObligationId,
    },
}

impl fmt::Display for GrantError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoActions { id } => write!(f, "grant {id} grants no action"),
            Self::NoPurposes { id } => write!(f, "grant {id} covers no purpose"),
            Self::EmptyInterval { id } => write!(f, "grant {id} ends before it starts"),
            Self::SharedGrantNeedsOpenBasis { id } => write!(
                f,
                "grant {id} covers every tenant, which only a public-domain or open-licence basis allows"
            ),
            Self::QuarantineShape { id } => write!(
                f,
                "quarantine-capture grant {id} must name one principal and grant exactly Fetch and Retain"
            ),
            Self::UnknownCondition { id, condition } => write!(
                f,
                "grant {id} carries condition {condition}, which is not in the licence catalogue"
            ),
        }
    }
}

impl std::error::Error for GrantError {}

impl UseGrant {
    pub fn new(spec: GrantSpec) -> Result<Self, GrantError> {
        let id = spec.id.clone();
        if spec.actions.is_empty() {
            return Err(GrantError::NoActions { id });
        }
        if spec.purposes.is_empty() {
            return Err(GrantError::NoPurposes { id });
        }
        if spec
            .valid_until
            .is_some_and(|until| until <= spec.valid_from)
        {
            return Err(GrantError::EmptyInterval { id });
        }
        if spec.grantee == Grantee::EveryTenant
            && !matches!(
                spec.basis,
                GrantBasis::PublicDomain(_) | GrantBasis::OpenLicence(_)
            )
        {
            return Err(GrantError::SharedGrantNeedsOpenBasis { id });
        }
        if spec.basis == GrantBasis::QuarantineCapture
            && (spec.grantee == Grantee::EveryTenant
                || spec.actions != BTreeSet::from([UseAction::Fetch, UseAction::Retain]))
        {
            return Err(GrantError::QuarantineShape { id });
        }
        if let Some(condition) = spec
            .conditions
            .iter()
            .find(|condition| LicenceObligation::resolve(condition).is_err())
        {
            return Err(GrantError::UnknownCondition {
                id,
                condition: condition.clone(),
            });
        }
        Ok(Self(spec))
    }

    /// The quarantine-capture default for a row with unknown terms (§49.3 use rule 2; lead decision P3-L4): `Fetch`
    /// and `Retain` of the whole source, for every purpose, granted to the quarantine store's rights-review principal
    /// and never to an analysis tenant. What it retains carries `TermsUnverified`.
    pub fn quarantine_capture(
        id: UseGrantId,
        rights_review_principal: TenantId,
        source: SourceId,
        valid_from: UtcInstant,
    ) -> Result<Self, GrantError> {
        Self::new(GrantSpec {
            id,
            grantee: Grantee::Tenant(rights_review_principal),
            source,
            scope: ArtifactScope::whole_source(ArtifactType::Bytes),
            actions: BTreeSet::from([UseAction::Fetch, UseAction::Retain]),
            purposes: UsePurpose::ALL.into_iter().collect(),
            valid_from,
            valid_until: None,
            territory: Territories::Any,
            conditions: BTreeSet::from([LicenceObligation::TermsUnverified.id()]),
            basis: GrantBasis::QuarantineCapture,
            evidence: Vec::new(),
            revocability: Revocability::AtWill,
        })
    }

    pub fn spec(&self) -> &GrantSpec {
        &self.0
    }

    pub fn id(&self) -> &UseGrantId {
        &self.0.id
    }

    /// Rule 1's first question: does this grant cover the tenant, source and vintage?
    fn covers(&self, request: &UseRequest<'_>) -> bool {
        let spec = &self.0;
        let tenant = match &spec.grantee {
            Grantee::EveryTenant => true,
            Grantee::Tenant(tenant) => tenant == request.tenant,
        };
        tenant && &spec.source == request.source && spec.scope.vintages.contains(request.vintage)
    }

    /// Rule 1's second question: does it grant this act (action, purpose, instant, territory, series, artifact)?
    fn admits(&self, request: &UseRequest<'_>) -> bool {
        let spec = &self.0;
        let in_interval = spec.valid_from <= request.at
            && spec.valid_until.is_none_or(|until| request.at < until);
        let in_territory = match (&spec.territory, request.territory) {
            (Territories::Any, _) => true,
            (Territories::Only(territories), Some(territory)) => territories.contains(territory),
            (Territories::Only(_), None) => false,
        };
        let in_series = spec.scope.series.is_empty()
            || request
                .series
                .is_some_and(|series| spec.scope.series.contains(series));
        spec.actions.contains(&request.action)
            && spec.purposes.contains(&request.purpose)
            && in_interval
            && in_territory
            && in_series
            && spec.scope.artifact_type == request.artifact
    }

    /// Use rule 6: a changed terms page suspends a revocable grant derived from the published terms. `Irrevocable`
    /// grants and every other basis stand.
    fn suspended_by(&self, observed_terms: Option<&Digest32>) -> bool {
        match (&self.0.basis, observed_terms) {
            (GrantBasis::PublishedTerms { snapshot }, Some(observed)) => {
                snapshot != observed && self.0.revocability != Revocability::Irrevocable
            }
            _ => false,
        }
    }

    fn output(&self, source: &SourceId) -> RightsLabel {
        RightsLabel {
            tenants: BTreeSet::new(),
            walls: BTreeSet::new(),
            licences: self.0.conditions.clone(),
            sources: BTreeSet::from([source.clone()]),
        }
    }
}

/// A revocation of a grant, resting on a recorded legal basis (§49.3 use rule 6).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Revocation {
    pub grant: UseGrantId,
    pub basis: Digest32,
    /// Effective from this instant, inclusive.
    pub effective: UtcInstant,
}

/// One act to decide. `series` and `territory` are `None` when the act names none; a grant restricted to some series
/// or territories then does not admit it.
#[derive(Clone, Copy, Debug)]
pub struct UseRequest<'a> {
    pub tenant: &'a TenantId,
    pub source: &'a SourceId,
    pub vintage: &'a VintageId,
    pub action: UseAction,
    pub purpose: UsePurpose,
    pub at: UtcInstant,
    pub series: Option<&'a SeriesId>,
    pub territory: Option<&'a TerritoryId>,
    pub artifact: ArtifactType,
}

/// What the decision knows beyond the grants: the source's terms-page digest as last observed, and the recorded
/// revocations.
#[derive(Clone, Copy, Debug, Default)]
pub struct GrantContext<'a> {
    pub observed_terms: Option<&'a Digest32>,
    pub revocations: &'a [Revocation],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UseDecision {
    /// `output` carries the grant's conditions and the source; the caller joins it with the input's own label.
    Permit {
        grant: UseGrantId,
        output: RightsLabel,
    },
    Refuse(UseRefusal),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UseRefusal {
    /// 508 `use_grant_missing`: no live grant covers the tenant, source and vintage.
    GrantMissing {
        tenant: TenantId,
        source: SourceId,
        vintage: VintageId,
        action: UseAction,
    },
    /// 508 `use_action_not_granted`: grants cover the tenant, source and vintage, but none grants this action,
    /// purpose, instant, territory, series or artifact type.
    ActionNotGranted {
        tenant: TenantId,
        source: SourceId,
        vintage: VintageId,
        action: UseAction,
        purpose: UsePurpose,
        matched: Vec<UseGrantId>,
    },
    /// 514: only grants resting on the changed published terms would admit the act.
    TermsSuspended {
        tenant: TenantId,
        source: SourceId,
        action: UseAction,
        observed: Digest32,
        suspended: Vec<UseGrantId>,
    },
}

impl UseRefusal {
    pub const fn code(&self) -> u16 {
        match self {
            Self::GrantMissing { .. } | Self::ActionNotGranted { .. } => 508,
            Self::TermsSuspended { .. } => 514,
        }
    }

    pub const fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::GrantMissing { .. } => Some("use_grant_missing"),
            Self::ActionNotGranted { .. } => Some("use_action_not_granted"),
            Self::TermsSuspended { .. } => None,
        }
    }

    pub fn to_refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        Ok(Refusal::new(
            self.code(),
            self.subcase(),
            crate::RAISED_BY,
            self.to_string(),
        )?)
    }
}

fn ids(grants: &[UseGrantId]) -> String {
    if grants.is_empty() {
        "none".to_owned()
    } else {
        grants
            .iter()
            .map(UseGrantId::as_str)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

impl fmt::Display for UseRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GrantMissing {
                tenant,
                source,
                vintage,
                action,
            } => write!(
                f,
                "no use grant covers tenant {tenant}, source {source}, vintage {vintage} for {action:?} \
                 (§49.3 use rule 1)"
            ),
            Self::ActionNotGranted {
                tenant,
                source,
                vintage,
                action,
                purpose,
                matched,
            } => write!(
                f,
                "grants {} cover tenant {tenant}, source {source}, vintage {vintage}, but none grants {action:?} for \
                 {purpose:?} at this instant, territory, series and artifact type (§49.3 use rule 1)",
                ids(matched)
            ),
            Self::TermsSuspended {
                tenant,
                source,
                action,
                observed,
                suspended,
            } => write!(
                f,
                "terms of {source} changed (observed {observed}); grants {} resting on the earlier published terms are \
                 suspended until re-classification, so {action:?} by {tenant} is refused (§49.3 use rule 6)",
                ids(suspended)
            ),
        }
    }
}

impl std::error::Error for UseRefusal {}

/// The §49.3 signature: an act naming no series or territory, on the bytes, with no terms change or revocation on
/// record.
pub fn use_decision(
    grants: &[UseGrant],
    tenant: &TenantId,
    source: &SourceId,
    vintage: &VintageId,
    action: UseAction,
    purpose: UsePurpose,
    at: UtcInstant,
) -> UseDecision {
    decide(
        grants,
        &UseRequest {
            tenant,
            source,
            vintage,
            action,
            purpose,
            at,
            series: None,
            territory: None,
            artifact: ArtifactType::Bytes,
        },
        &GrantContext::default(),
    )
}

/// Decide one act. Grants are tried in id order, so the permitting grant is deterministic.
pub fn decide(
    grants: &[UseGrant],
    request: &UseRequest<'_>,
    context: &GrantContext<'_>,
) -> UseDecision {
    let revoked = |grant: &UseGrant| {
        context
            .revocations
            .iter()
            .any(|revocation| &revocation.grant == grant.id() && revocation.effective <= request.at)
    };
    let mut covering: Vec<&UseGrant> = grants
        .iter()
        .filter(|grant| grant.covers(request) && !revoked(grant))
        .collect();
    if covering.is_empty() {
        return UseDecision::Refuse(UseRefusal::GrantMissing {
            tenant: request.tenant.clone(),
            source: request.source.clone(),
            vintage: request.vintage.clone(),
            action: request.action,
        });
    }
    covering.sort_by(|a, b| a.id().cmp(b.id()));
    let mut suspended = Vec::new();
    for grant in &covering {
        if !grant.admits(request) {
            continue;
        }
        if grant.suspended_by(context.observed_terms) {
            suspended.push(grant.id().clone());
            continue;
        }
        return UseDecision::Permit {
            grant: grant.id().clone(),
            output: grant.output(request.source),
        };
    }
    // A grant is suspended only against an observed digest, so a non-empty list implies one.
    if let Some(observed) = context.observed_terms.filter(|_| !suspended.is_empty()) {
        return UseDecision::Refuse(UseRefusal::TermsSuspended {
            tenant: request.tenant.clone(),
            source: request.source.clone(),
            action: request.action,
            observed: *observed,
            suspended,
        });
    }
    UseDecision::Refuse(UseRefusal::ActionNotGranted {
        tenant: request.tenant.clone(),
        source: request.source.clone(),
        vintage: request.vintage.clone(),
        action: request.action,
        purpose: request.purpose,
        matched: covering.iter().map(|grant| grant.id().clone()).collect(),
    })
}

/// 514 (§49.4, §49.9): the source's terms page no longer hashes to the digest it was classified against. The caller
/// files the result as the rights review the change opens.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TermsChanged {
    pub source: SourceId,
    pub classified: Digest32,
    pub observed: Digest32,
}

impl TermsChanged {
    pub const fn code(&self) -> u16 {
        514
    }

    pub fn to_refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        Ok(Refusal::new(514, None, crate::RAISED_BY, self.to_string())?)
    }
}

impl fmt::Display for TermsChanged {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "terms page of {} hashes to {}, not the classified {}; use is refused until the source is re-classified",
            self.source, self.observed, self.classified
        )
    }
}

impl std::error::Error for TermsChanged {}

/// Compare a fetched terms page's digest with the one the source was classified against. A source with no
/// classified terms snapshot has nothing to compare, and this says nothing about it. The catalogue holds no such snapshot
/// today, so the caller brings the digest that the source was classified against.
pub fn check_terms(
    source: &SourceId,
    classified: Option<&Digest32>,
    observed: &Digest32,
) -> Result<(), TermsChanged> {
    match classified {
        Some(classified) if classified != observed => Err(TermsChanged {
            source: source.clone(),
            classified: *classified,
            observed: *observed,
        }),
        _ => Ok(()),
    }
}
