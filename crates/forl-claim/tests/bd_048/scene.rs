//! What the tests of BD-048 and `examples/rights.rs` work with: seven rows of the catalogue, and claims about which crude two
//! pilots ran. No tenant here is a real one.

use forl_claim::{
    Answer, Claim, ClaimError, ClaimKind, ClaimOrigin, EpistemicTag, EvidenceLane, LaneSet, Nobody,
    Parent, Population, Statement, SubjectWorld, Viewer,
};
use forl_qty::Additivity;
use forl_src::{
    ArtifactScope, ArtifactType, GrantBasis, GrantSpec, Grantee, LicenceId, NoticeId,
    PublicRelease, PublicationVerdict, ReleaseInput, ReleaseUse, Revocability, RightsOps,
    RightsRefusal, SourceCatalog, Territories, UseAction, UseGrant, UseGrantId, UsePurpose,
};
use forl_store::Milestone;
use forl_types::{
    AxisStamp, Encoder, GuardCheck, GuardVerdict, LaneTag, QuadTemporalStamp, RightsLabel,
    SourceId, TenantId, TimeAxis, UtcInstant, VintageId, WallId,
};
use std::collections::BTreeSet;
use std::path::Path;

/// A claim says which grade a site ran.
pub type Ran = Claim<String>;

pub const NORTH: &str = "pilot-north";
pub const SOUTH: &str = "pilot-south";
pub const HEAVY: &str = "heavy";
/// The digest of `tests/fixtures/bd_048/catalogue/sources.toml`.
pub const CATALOGUE: &str = "e80ba98c293d9dd9a3df16630dd5b1855375ab74b03d15739eb4495db4ca27fd";

pub fn catalogue() -> SourceCatalog {
    let folder =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/bd_048/catalogue");
    let catalogue = SourceCatalog::load(&folder, Milestone::M0).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(catalogue.content().to_string(), CATALOGUE);
    catalogue
}

/// What data from this row of the catalogue may be used for.
pub fn row(source: &str) -> RightsLabel {
    let source = SourceId::parse(source).unwrap();
    let catalogue = catalogue();
    let row = catalogue.row(&source).unwrap_or_else(|e| panic!("{e}"));
    row.rights().expect("a row with data").label()
}

pub fn tenant(id: &str) -> TenantId {
    TenantId::parse(id).unwrap()
}

/// A reader of this tenant inside of its trading wall.
pub fn reader(of: &str) -> Viewer {
    Viewer::of_tenant(tenant(of), [wall()])
}

pub fn auditor() -> Viewer {
    Viewer::auditor([NORTH, SOUTH].map(tenant), [wall()])
}

pub fn wall() -> WallId {
    WallId::parse("trading").unwrap()
}

/// Data of a tenant behind the trading wall.
pub fn walled(of: &str) -> RightsLabel {
    RightsLabel {
        tenants: [tenant(of)].into(),
        walls: [wall()].into(),
        ..RightsLabel::default()
    }
}

pub fn says<T: forl_claim::ClaimPayload>(value: T, rights: RightsLabel) -> Statement<T> {
    let (axis, t) = (TimeAxis::Utc, UtcInstant(100));
    let day = (UtcInstant(0), UtcInstant(1));
    Statement {
        subject: "SITE-000001/CDU-1".into(),
        prop_key: "crude_grade".into(),
        support: "month".into(),
        additivity: Additivity::Refuse,
        value,
        epistemic: EpistemicTag::Known,
        validity_box: "none".into(),
        rights,
        authority: "tests/fixtures/bd_048".into(),
        time: AxisStamp::Utc(QuadTemporalStamp::new(axis, day, None, t, t, None).unwrap()),
        supersedes: None,
    }
}

pub fn site() -> SubjectWorld {
    SubjectWorld::Real("SITE-000001".into())
}

/// An imported claim that nobody reviewed. `pilot` is the one whose historian it came from.
pub fn imported(grade: &str, rights: RightsLabel, pilot: Option<&str>) -> Ran {
    let lane = match pilot {
        Some(_) => EvidenceLane::PilotObserved,
        None => EvidenceLane::PublicObserved,
    };
    let origin = ClaimOrigin::UnreviewedAssertion {
        subject: site(),
        lanes: LaneSet::singleton(lane),
        kind: ClaimKind::Observation,
        pilot_tenant: pilot.map(tenant),
    };
    Claim::from_origin(origin, says(grade.to_owned(), rights), None, &Nobody).unwrap()
}

/// A claim computed from these. `own` is what its author says of its rights.
pub fn computed(parents: Vec<Parent>, own: RightsLabel) -> Result<Ran, ClaimError> {
    let subject = site();
    let origin = ClaimOrigin::DeterministicTransform { parents, subject };
    Claim::from_origin(origin, says("mixed".to_owned(), own), None, &Nobody)
}

/// `heavy` of `all` claims of one pilot say that it ran heavy crude. The authority tells them apart.
pub fn runs(pilot: &str, heavy: usize, all: usize) -> Vec<Ran> {
    let grade = |n| if n < heavy { HEAVY } else { "light" };
    let claim = |n: usize| {
        let origin = ClaimOrigin::UnreviewedAssertion {
            subject: site(),
            lanes: LaneSet::singleton(EvidenceLane::PilotObserved),
            kind: ClaimKind::Observation,
            pilot_tenant: Some(tenant(pilot)),
        };
        let mut says = says(grade(n).to_owned(), walled(pilot));
        says.authority = format!("{pilot}, run {n}");
        Claim::from_origin(origin, says, None, &Nobody).unwrap()
    };
    (0..all).map(claim).collect()
}

/// Everything that a reader gets for the question who ran heavy crude, as bytes.
pub fn asked(all: &[&Ran], viewer: &Viewer) -> Vec<u8> {
    bytes(&Population::new(all.iter().copied()).ask(viewer, |claim| claim.value == HEAVY))
}

pub fn bytes(answer: &Answer<'_, String>) -> Vec<u8> {
    let mut out = Encoder::new();
    for count in [answer.counted.yes, answer.counted.asked] {
        out.field(count.to_string().as_bytes());
    }
    out.field(&answer.rights.encode());
    for claim in &answer.found {
        out.field(&claim.to_wire().encode());
    }
    out.into_bytes()
}

/// Rule 5 of §49.3 for a release under this licence, with these notices. Made-up grants let everybody hand on what is derived from each of its sources, so that
/// whatever refuses here is the label.
pub fn released(
    label: &RightsLabel,
    licence: Option<&LicenceId>,
    rendered_notices: &BTreeSet<NoticeId>,
) -> Result<(), RightsRefusal> {
    let grant = |(n, source): (usize, &SourceId)| {
        let spec = GrantSpec {
            id: UseGrantId::parse(&format!("made-up-{n}")).unwrap(),
            grantee: Grantee::EveryTenant,
            source: source.clone(),
            scope: ArtifactScope::whole_source(ArtifactType::Bytes),
            actions: [UseAction::RedistributeDerived].into(),
            purposes: [UsePurpose::Research].into(),
            valid_from: UtcInstant(0),
            valid_until: None,
            territory: Territories::Any,
            conditions: BTreeSet::new(),
            basis: GrantBasis::OpenLicence(LicenceId::parse("made-up").unwrap()),
            evidence: Vec::new(),
            revocability: Revocability::Irrevocable,
        };
        UseGrant::new(spec).unwrap()
    };
    let input = |source: &SourceId| ReleaseInput {
        source: source.clone(),
        vintage: VintageId::parse("made-up").unwrap(),
        series: None,
        artifact: ArtifactType::Bytes,
        raw: false,
        observed_terms: None,
    };
    let grants: Vec<UseGrant> = label.sources.iter().enumerate().map(grant).collect();
    let inputs: Vec<ReleaseInput> = label.sources.iter().map(input).collect();
    let release = PublicRelease {
        lane: LaneTag::PublicObserved,
        licence,
        rendered_notices,
        uses: Some(ReleaseUse {
            grants: &grants,
            revocations: &[],
            tenant: &tenant("publisher"),
            purpose: UsePurpose::Research,
            territory: None,
            at: UtcInstant(100),
            inputs: &inputs,
        }),
    };
    match label.publication_verdict(&release, &Passes) {
        PublicationVerdict::Publishable => Ok(()),
        PublicationVerdict::Refused(refusal) => Err(refusal),
    }
}

/// The guard before a publication (§52.5), which has nothing to object here.
pub struct Passes;

impl GuardCheck for Passes {
    fn check(&self, _lane: LaneTag, _rights: &RightsLabel) -> GuardVerdict {
        GuardVerdict::Pass
    }
}
