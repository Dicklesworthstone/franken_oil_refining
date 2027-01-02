//! `RightsOps`: the obligation-aware derivation over `forl_types::RightsLabel` (§49.3 rules 1–5, §28.10).
//!
//! Every derivation output is the union of its inputs (INV-DATA-07: monotone, no de-taint). A derivation kind adds
//! checks and refuses; it never removes a tenant, wall, obligation or source.

use crate::catalogue::{SourceCatalog, SourceFamily};
use crate::grant::{
    ArtifactType, GrantContext, Revocation, UseAction, UseDecision, UseGrant, UsePurpose,
    UseRefusal, UseRequest, decide,
};
use crate::ids::{LicenceId, NoticeId, SeriesId, TerritoryId};
use crate::licence::{LicenceObligation, LicenceTier};
use forl_types::{
    Digest32, GuardCheck, GuardVerdict, LaneTag, LicenceObligationId, Refusal, RefusalAdapterError,
    RightsLabel, SourceId, TenantId, UtcInstant, VintageId, WallId,
};
use std::{collections::BTreeSet, fmt, iter};

/// What a derivation makes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DerivationKind {
    /// A computation whose result stays inside FORL: the union of the inputs, with no check.
    Transform,
    /// A parameter fit. An input carrying `NoFit` refuses 509 (rule 1, the `SRC:ASY-04` case). A TIER-C input's
    /// `NoRawRedistribution` and `NoDerivedRedistribution` pass to the fitted parameters (rule 2); whether the fit is
    /// permitted at all is `use_decision`'s question.
    Fit,
    /// A redistributable pack (LANE-PUB-A). Any obligation other than `Attribution` and `KeyRequired`, and any tenant
    /// or wall, refuses 508: TIER-C, REF and `tu` rows never enter a pack, and B-share-alike packs wait for
    /// OPEN-OWN-04.
    Pack,
    /// Redistributing a derivative. An input carrying `NoDerivedRedistribution` refuses 509; otherwise as `Pack`.
    RedistributeDerived,
}

/// Who may see a label's data (rule 4). Computed from tenants and walls, never stored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Audience {
    Unrestricted,
    Tenant(TenantId),
    /// Two or more tenants: no tenant may see it; use only under a counsel-approved policy object (C091 (iii)).
    EgressFree(BTreeSet<TenantId>),
}

/// The confidentiality view (R1 §4.6): the audience plus the information walls (`Mnpi(wall)` members).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Confidentiality {
    pub audience: Audience,
    pub walls: BTreeSet<WallId>,
}

impl Confidentiality {
    pub fn egress_free(&self) -> bool {
        matches!(self.audience, Audience::EgressFree(_))
    }
}

/// Why a derivation or a publication refuses. `code()` gives the catalogue code; `to_refusal()` the registered
/// refusal, raised by forl-src.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RightsRefusal {
    /// 508: an obligation id outside the catalogue. An unresolvable obligation admits no fit, pack, redistribution
    /// or publication.
    UnknownObligation { id: LicenceObligationId },
    /// 509, rule 1: a fit input carries `NoFit`.
    FitOnNoFit {
        input: usize,
        sources: BTreeSet<SourceId>,
    },
    /// 509: a derivative of an input carrying `NoDerivedRedistribution` is redistributed.
    DerivedRedistribution {
        input: usize,
        sources: BTreeSet<SourceId>,
    },
    /// 508: a pack or redistribution output carries an obligation that keeps it internal.
    RestrictedOutput {
        kind: DerivationKind,
        obligation: LicenceObligationId,
    },
    /// 508: tenant or wall data in an artifact that leaves FORL (rules 4 and 5).
    Confidential {
        tenants: BTreeSet<TenantId>,
        walls: BTreeSet<WallId>,
    },
    /// 508, rule 3: `ShareAlike(L)` with a conflicting obligation makes the artifact Unpublishable.
    Unpublishable {
        share_alike: LicenceId,
        conflict: LicenceObligationId,
    },
    /// 508, rule 5: an obligation outside {`Attribution`, `KeyRequired`, `ShareAlike(L)` under a release under L}.
    NotPublishable { obligation: LicenceObligationId },
    /// 508, rule 5: a notice the label carries is not rendered on the product.
    NoticeNotRendered { notice: NoticeId },
    /// 508: the pilot lane is `PrivateNoEgress` (LANE-PILOT).
    PrivateLane { lane: LaneTag },
    /// 508 `use_grant_missing`, rule 5: the release does not say by which grant this source of its label goes out.
    InputWithoutGrant { source: SourceId },
    /// Rule 5: no grant allows what the release does with an input. The code and the subcase are those of the decision.
    UseNotGranted(UseRefusal),
    /// 513: the §52.5 publication guard refused.
    GuardRefused { reason: String },
    /// 508, reason `UncataloguedSource` (INV-DATA-06): a source with no `registries/sources.toml` row is never fetched.
    UncataloguedSource { source: SourceId },
}

impl RightsRefusal {
    pub const fn code(&self) -> u16 {
        match self {
            Self::FitOnNoFit { .. } | Self::DerivedRedistribution { .. } => 509,
            Self::GuardRefused { .. } => 513,
            Self::UseNotGranted(why) => why.code(),
            _ => 508,
        }
    }

    pub const fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::InputWithoutGrant { .. } => Some("use_grant_missing"),
            Self::UseNotGranted(why) => why.subcase(),
            _ => None,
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

fn list<T: fmt::Display>(items: impl IntoIterator<Item = T>) -> String {
    let items: Vec<String> = items.into_iter().map(|item| item.to_string()).collect();
    if items.is_empty() {
        "none".to_owned()
    } else {
        items.join(", ")
    }
}

impl fmt::Display for RightsRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownObligation { id } => write!(
                f,
                "licence obligation {id} is not in the forl-src catalogue; an unresolvable obligation admits no fit, \
                 pack, redistribution or publication"
            ),
            Self::FitOnNoFit { input, sources } => write!(
                f,
                "§49.3 rule 1: fit input {input} carries NoFit (reference only, never fitted); sources {}",
                list(sources)
            ),
            Self::DerivedRedistribution { input, sources } => write!(
                f,
                "redistributing a derivative of input {input}, which carries NoDerivedRedistribution; sources {}",
                list(sources)
            ),
            Self::RestrictedOutput { kind, obligation } => write!(
                f,
                "{kind:?} output carries {obligation}; a pack or redistribution admits only Attribution and \
                 KeyRequired (LANE-PUB-A)"
            ),
            Self::Confidential { tenants, walls } => write!(
                f,
                "tenant data ({}) or walled data ({}) cannot leave FORL (§49.3 rules 4 and 5)",
                list(tenants),
                list(walls)
            ),
            Self::Unpublishable {
                share_alike,
                conflict,
            } => write!(
                f,
                "§49.3 rule 3: ShareAlike({share_alike}) combined with {conflict} is Unpublishable"
            ),
            Self::NotPublishable { obligation } => {
                write!(f, "§49.3 rule 5: {obligation} keeps the artifact internal")
            }
            Self::UncataloguedSource { source } => write!(
                f,
                "UncataloguedSource: {source} has no row in registries/sources.toml; a source with no catalogue row \
                 cannot be fetched (INV-DATA-06)"
            ),
            Self::NoticeNotRendered { notice } => write!(
                f,
                "§49.3 rule 5: notice {notice} is not rendered on the product"
            ),
            Self::PrivateLane { lane } => write!(
                f,
                "lane {lane:?} is PrivateNoEgress (LANE-PILOT) and never public"
            ),
            Self::InputWithoutGrant { source } => write!(
                f,
                "§49.3 rule 5: the release names no use grant for {source}, which is in it"
            ),
            Self::UseNotGranted(why) => write!(f, "§49.3 rule 5: {why}"),
            Self::GuardRefused { reason } => {
                write!(f, "the §52.5 publication guard refused: {reason}")
            }
        }
    }
}

impl std::error::Error for RightsRefusal {}

impl SourceCatalog {
    /// The label of a market factor fitted from these inputs: a crack, a differential, a demand curve, anything that explains
    /// a price (§49.3 rule 6, DR-08). It is a fit, so an input with `NoFit` refuses 509. Whatever the EIA publishes stays
    /// inside, although most of it is TIER-A: OPEN-R1-08's stricter default holds until counsel has read the terms. So does
    /// everything that is not TIER-A (FE-09), and a factor of which any input names no source. Give the labels of what was read: in
    /// the label of something that was put together before, nobody sees any more that a part of it named no source.
    pub fn market_factor(&self, inputs: &[&RightsLabel]) -> Result<RightsLabel, RightsRefusal> {
        let mut label = RightsLabel::derive(DerivationKind::Fit, inputs)?;
        let mut open = !inputs.is_empty() && inputs.iter().all(|input| !input.sources.is_empty());
        for source in &label.sources {
            let row = self.row(source)?;
            // One series of the EIA stands in another family, and `EIAG` is a group of the EPA.
            let mut publisher = row
                .csv("publisher")
                .unwrap_or_default()
                .split(|c: char| !c.is_alphanumeric());
            let of_the_eia = row.family == SourceFamily::Eia || publisher.any(|word| word == "EIA");
            open &= !of_the_eia && row.tier == Some(LicenceTier::TierA);
        }
        if !open {
            let inside = LicenceTier::TierCInternalCalibrationOnly.implied_obligations();
            label
                .licences
                .extend(inside.iter().map(LicenceObligation::id));
        }
        Ok(label)
    }
}

/// One input of a public release: the vintage of a source, what of it went in, and the source's terms page as last observed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseInput {
    pub source: SourceId,
    pub vintage: VintageId,
    /// `None` is the whole source, which a grant on some of its series does not cover.
    pub series: Option<SeriesId>,
    /// What kind of object it is taken as. A grant on a fact does not cover the bytes.
    pub artifact: ArtifactType,
    /// Its own bytes go out, which asks for `RedistributeRaw` and not for `RedistributeDerived`.
    pub raw: bool,
    pub observed_terms: Option<Digest32>,
}

/// What a public release does with its inputs, and the grants that allow it (§49.3 rule 5, FE-37). Who publishes, for what, where and when is the same
/// for the whole product.
#[derive(Clone, Copy, Debug)]
pub struct ReleaseUse<'a> {
    pub grants: &'a [UseGrant],
    pub revocations: &'a [Revocation],
    pub tenant: &'a TenantId,
    pub purpose: UsePurpose,
    pub territory: Option<&'a TerritoryId>,
    pub at: UtcInstant,
    pub inputs: &'a [ReleaseInput],
}

impl ReleaseUse<'_> {
    /// What the grants ask of whoever uses them, one label for each input.
    fn permitted(&self) -> Result<Vec<RightsLabel>, UseRefusal> {
        let permitted = self.inputs.iter().map(|input| {
            let request = UseRequest {
                tenant: self.tenant,
                source: &input.source,
                vintage: &input.vintage,
                action: match input.raw {
                    true => UseAction::RedistributeRaw,
                    false => UseAction::RedistributeDerived,
                },
                purpose: self.purpose,
                at: self.at,
                series: input.series.as_ref(),
                territory: self.territory,
                artifact: input.artifact,
            };
            let context = GrantContext {
                observed_terms: input.observed_terms.as_ref(),
                revocations: self.revocations,
            };
            match decide(self.grants, &request, &context) {
                UseDecision::Permit { output, .. } => Ok(output),
                UseDecision::Refuse(why) => Err(why),
            }
        });
        permitted.collect()
    }
}

/// What a public release presents: its lane, the licence the product itself is released under, the notices it renders, and what it does with its
/// inputs. `uses` may be `None` only for a product with no source in its label.
#[derive(Clone, Copy, Debug)]
pub struct PublicRelease<'a> {
    pub lane: LaneTag,
    pub licence: Option<&'a LicenceId>,
    pub rendered_notices: &'a BTreeSet<NoticeId>,
    pub uses: Option<ReleaseUse<'a>>,
}

/// The verdict of `publishable_public` (§49.3 rule 5 and the §52.5 guard).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PublicationVerdict {
    Publishable,
    Refused(RightsRefusal),
}

impl PublicationVerdict {
    pub fn is_publishable(&self) -> bool {
        matches!(self, Self::Publishable)
    }
}

/// forl-src's extension trait over `forl_types::RightsLabel` (Rust keeps inherent impls in the defining crate).
pub trait RightsOps {
    /// Monotone: the output is the union of the inputs, so every tenant, wall, obligation and source of every input
    /// survives (INV-DATA-07). The kind's checks run first and refuse instead of narrowing.
    fn derive(kind: DerivationKind, inputs: &[&RightsLabel]) -> Result<RightsLabel, RightsRefusal>
    where
        Self: Sized;
    /// Resolve every obligation id against the catalogue.
    fn obligations(&self) -> Result<BTreeSet<LicenceObligation>, RightsRefusal>;
    /// Rule 4: the audience from tenants and walls. A view, never stored.
    fn confidentiality_view(&self) -> Confidentiality;
    /// Rule 3: `Some` when `ShareAlike(L)` meets `ShareAlike(L' != L)`, `NoRawRedistribution`, `NonCommercial`,
    /// `ThirdPartyValues` or `CopyrightNoOpenLicence`, or when an obligation does not resolve.
    fn unpublishable(&self) -> Option<RightsRefusal>;
    /// The binding §49.3 signature (S0 arguments only). It presents no release licence, renders no notice and shows no grant, so
    /// only a label without a source passes; the publish call site uses `publication_verdict`.
    fn publishable_public(&self, lane: LaneTag, guard: &dyn GuardCheck) -> PublicationVerdict;
    /// Rule 5 in full, then the guard. Rights clauses refuse 508; a refusing guard refuses 513.
    fn publication_verdict(
        &self,
        release: &PublicRelease<'_>,
        guard: &dyn GuardCheck,
    ) -> PublicationVerdict;
}

/// The first thing that this label asks of a public release and the release does not do.
fn unmet(label: &RightsLabel, release: &PublicRelease<'_>) -> Option<RightsRefusal> {
    if let Some(refusal) = label.unpublishable() {
        return Some(refusal);
    }
    let obligations = match label.obligations() {
        Ok(obligations) => obligations,
        Err(refusal) => return Some(refusal),
    };
    obligations
        .into_iter()
        .find_map(|obligation| match &obligation {
            LicenceObligation::Attribution(notice) => (!release.rendered_notices.contains(notice))
                .then(|| RightsRefusal::NoticeNotRendered {
                    notice: notice.clone(),
                }),
            LicenceObligation::KeyRequired(_) => None,
            LicenceObligation::ShareAlike(licence) if release.licence == Some(licence) => None,
            other => Some(RightsRefusal::NotPublishable {
                obligation: other.id(),
            }),
        })
}

impl RightsOps for RightsLabel {
    fn derive(kind: DerivationKind, inputs: &[&RightsLabel]) -> Result<RightsLabel, RightsRefusal> {
        let refused_input =
            |obligation: &LicenceObligation| -> Result<Option<usize>, RightsRefusal> {
                for (input, label) in inputs.iter().enumerate() {
                    if label.obligations()?.contains(obligation) {
                        return Ok(Some(input));
                    }
                }
                Ok(None)
            };
        match kind {
            DerivationKind::Fit => {
                if let Some(input) = refused_input(&LicenceObligation::NoFit)? {
                    return Err(RightsRefusal::FitOnNoFit {
                        input,
                        sources: inputs[input].sources.clone(),
                    });
                }
            }
            DerivationKind::RedistributeDerived => {
                if let Some(input) = refused_input(&LicenceObligation::NoDerivedRedistribution)? {
                    return Err(RightsRefusal::DerivedRedistribution {
                        input,
                        sources: inputs[input].sources.clone(),
                    });
                }
            }
            DerivationKind::Transform | DerivationKind::Pack => {}
        }
        let output = RightsLabel::union(inputs.iter().copied());
        if matches!(
            kind,
            DerivationKind::Pack | DerivationKind::RedistributeDerived
        ) {
            if !output.tenants.is_empty() || !output.walls.is_empty() {
                return Err(RightsRefusal::Confidential {
                    tenants: output.tenants.clone(),
                    walls: output.walls.clone(),
                });
            }
            if let Some(obligation) = output
                .obligations()?
                .into_iter()
                .find(|obligation| !obligation.redistributable())
            {
                return Err(RightsRefusal::RestrictedOutput {
                    kind,
                    obligation: obligation.id(),
                });
            }
        }
        Ok(output)
    }

    fn obligations(&self) -> Result<BTreeSet<LicenceObligation>, RightsRefusal> {
        self.licences
            .iter()
            .map(|id| {
                LicenceObligation::resolve(id)
                    .map_err(|unknown| RightsRefusal::UnknownObligation { id: unknown.id })
            })
            .collect()
    }

    fn confidentiality_view(&self) -> Confidentiality {
        let mut tenants = self.tenants.iter();
        let audience = match (tenants.next(), tenants.next()) {
            (None, _) => Audience::Unrestricted,
            (Some(tenant), None) => Audience::Tenant(tenant.clone()),
            _ => Audience::EgressFree(self.tenants.clone()),
        };
        Confidentiality {
            audience,
            walls: self.walls.clone(),
        }
    }

    fn unpublishable(&self) -> Option<RightsRefusal> {
        let obligations = match self.obligations() {
            Ok(obligations) => obligations,
            Err(refusal) => return Some(refusal),
        };
        for obligation in &obligations {
            let LicenceObligation::ShareAlike(licence) = obligation else {
                continue;
            };
            for other in &obligations {
                let conflicts = match other {
                    LicenceObligation::ShareAlike(other_licence) => other_licence != licence,
                    LicenceObligation::NoRawRedistribution
                    | LicenceObligation::NonCommercial
                    | LicenceObligation::ThirdPartyValues(_)
                    | LicenceObligation::CopyrightNoOpenLicence => true,
                    _ => false,
                };
                if conflicts {
                    return Some(RightsRefusal::Unpublishable {
                        share_alike: licence.clone(),
                        conflict: other.id(),
                    });
                }
            }
        }
        None
    }

    fn publishable_public(&self, lane: LaneTag, guard: &dyn GuardCheck) -> PublicationVerdict {
        let rendered_notices = BTreeSet::new();
        self.publication_verdict(
            &PublicRelease {
                lane,
                licence: None,
                rendered_notices: &rendered_notices,
                uses: None,
            },
            guard,
        )
    }

    fn publication_verdict(
        &self,
        release: &PublicRelease<'_>,
        guard: &dyn GuardCheck,
    ) -> PublicationVerdict {
        let refuse = PublicationVerdict::Refused;
        if release.lane == LaneTag::PilotObserved {
            return refuse(RightsRefusal::PrivateLane { lane: release.lane });
        }
        if !self.tenants.is_empty() || !self.walls.is_empty() {
            return refuse(RightsRefusal::Confidential {
                tenants: self.tenants.clone(),
                walls: self.walls.clone(),
            });
        }
        if let Some(refusal) = unmet(self, release) {
            return refuse(refusal);
        }
        // A label names its sources, so an input that the release leaves out is seen, and a release without any grant publishes only what has no source.
        for source in &self.sources {
            let inputs = release.uses.map_or(&[][..], |uses| uses.inputs);
            if !inputs.iter().any(|input| &input.source == source) {
                return refuse(RightsRefusal::InputWithoutGrant {
                    source: source.clone(),
                });
            }
        }
        if let Some(uses) = release.uses {
            let permitted = match uses.permitted() {
                Ok(permitted) => permitted,
                Err(why) => return refuse(RightsRefusal::UseNotGranted(why)),
            };
            // A grant's conditions bind the product as its inputs' labels do.
            let joined = RightsLabel::union(iter::once(self).chain(&permitted));
            if let Some(refusal) = unmet(&joined, release) {
                return refuse(refusal);
            }
        }
        match guard.check(release.lane, self) {
            GuardVerdict::Pass => PublicationVerdict::Publishable,
            GuardVerdict::Refused { reason } => refuse(RightsRefusal::GuardRefused { reason }),
        }
    }
}
