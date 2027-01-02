//! BD-035 (forl-src, partial): the rights algebra, lane admission and affirmative use (§49.3, §49.8 (g) and (i)).
//!
//! Entry point: `cargo test -p forl-src --test bd_035`. The catalogue tests (`sources_parser_token_parity`,
//! `uncatalogued_fetch_508`, the decode's 902 relays) are in `bd_035_catalogue`, the archive rows (`archive_*`) in
//! `bd_035_archive`, and the vintages in `bd_035_vintage`; the plan's single entry point runs this file only. Source ids
//! `SRC:FIX-*` are planted fixtures, not catalogue rows.

use forl_src::{
    ArtifactScope, ArtifactType, Audience, DerivationKind, GrantBasis, GrantContext, GrantError,
    GrantSpec, Grantee, KeyRef, Lane, LicenceId, LicenceObligation, LicenceTier, NoticeId, OwnerId,
    PublicRelease, PublicationVerdict, RedistributionRight, ReleaseInput, ReleaseUse, Revocability,
    Revocation, RightsOps, RightsRefusal, SeriesId, SourceRights, StatuteRef, Territories,
    TerritoryId, UseAction, UseDecision, UseGrant, UseGrantId, UsePurpose, UseRefusal, UseRequest,
    VintageRange, check_terms, decide, use_decision,
};
use forl_types::{
    Digest32, GuardCheck, GuardVerdict, LaneTag, LicenceObligationId, RightsLabel, SourceId,
    TenantId, UtcInstant, VintageId, WallId,
};
use std::collections::BTreeSet;

use DerivationKind::{Fit, Pack, RedistributeDerived, Transform};
use LicenceTier::{
    ReferenceOnlyNoDerivedFit, TierA, TierBAttribution, TierBShareAlike,
    TierCInternalCalibrationOnly, TierD,
};
use UseAction::{Analyze, Fetch, Retain};

// ---------------------------------------------------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------------------------------------------------

fn src(s: &str) -> SourceId {
    SourceId::parse(s).unwrap()
}
fn tenant(s: &str) -> TenantId {
    TenantId::parse(s).unwrap()
}
fn wall(s: &str) -> WallId {
    WallId::parse(s).unwrap()
}
fn vintage(s: &str) -> VintageId {
    VintageId::parse(s).unwrap()
}
fn ob(s: &str) -> LicenceObligationId {
    LicenceObligationId::parse(s).unwrap()
}
fn gid(s: &str) -> UseGrantId {
    UseGrantId::parse(s).unwrap()
}
fn licence(s: &str) -> LicenceId {
    LicenceId::parse(s).unwrap()
}
fn notice(s: &str) -> NoticeId {
    NoticeId::parse(s).unwrap()
}
fn at(s: &str) -> LicenceObligation {
    LicenceObligation::Attribution(notice(s))
}
fn sa(s: &str) -> LicenceObligation {
    LicenceObligation::ShareAlike(licence(s))
}
fn key(s: &str) -> LicenceObligation {
    LicenceObligation::KeyRequired(KeyRef::parse(s).unwrap())
}
fn third_party(s: &str) -> LicenceObligation {
    LicenceObligation::ThirdPartyValues(OwnerId::parse(s).unwrap())
}
fn statutory(s: &str) -> LicenceObligation {
    LicenceObligation::StatutoryAccessLimit(StatuteRef::parse(s).unwrap())
}

fn rights(
    source: &str,
    tier: LicenceTier,
    right: RedistributionRight,
    obligations: &[LicenceObligation],
) -> SourceRights {
    SourceRights {
        source: src(source),
        tier,
        redistribution: right,
        obligations: obligations.iter().cloned().collect(),
    }
}

/// A TIER-A federal row: attribution and an API key.
fn tier_a() -> RightsLabel {
    rights(
        "SRC:FIX-01",
        TierA,
        RedistributionRight::RedistributableWithAttribution,
        &[at("fix-01"), key("fix-api")],
    )
    .label()
}

/// A label carrying exactly one obligation, from one fixture source.
fn only(obligation: &LicenceObligation) -> RightsLabel {
    RightsLabel {
        licences: BTreeSet::from([obligation.id()]),
        sources: BTreeSet::from([src("SRC:FIX-09")]),
        ..RightsLabel::default()
    }
}

fn derive(kind: DerivationKind, inputs: &[&RightsLabel]) -> Result<RightsLabel, RightsRefusal> {
    <RightsLabel as RightsOps>::derive(kind, inputs)
}

/// The refusal is registered under `code`, exits 7 and is raised by forl-src.
fn assert_rights_refusal(refusal: &RightsRefusal, code: u16) {
    assert_eq!(refusal.code(), code, "{refusal}");
    let registered = refusal.to_refusal().expect("a registered refusal");
    assert_eq!(registered.code().value(), code);
    assert_eq!(registered.exit().value(), 7, "Rights refusals exit 7");
    assert_eq!(registered.raised_by(), "forl-src");
    assert_eq!(registered.subcase(), None);
}

fn assert_use_refusal(decision: &UseDecision, code: u16, subcase: Option<&str>) -> UseRefusal {
    let UseDecision::Refuse(refusal) = decision else {
        panic!("expected a refusal, got {decision:?}");
    };
    let registered = refusal.to_refusal().expect("a registered refusal");
    assert_eq!(registered.code().value(), code, "{refusal}");
    assert_eq!(registered.subcase(), subcase, "{refusal}");
    assert_eq!(registered.exit().value(), 7, "Rights refusals exit 7");
    assert_eq!(registered.raised_by(), "forl-src");
    refusal.clone()
}

fn permitted_by(decision: &UseDecision) -> &UseGrantId {
    match decision {
        UseDecision::Permit { grant, .. } => grant,
        UseDecision::Refuse(refusal) => panic!("expected a permit, got {refusal}"),
    }
}

struct Pass;
impl GuardCheck for Pass {
    fn check(&self, _: LaneTag, _: &RightsLabel) -> GuardVerdict {
        GuardVerdict::Pass
    }
}

struct Refuses;
impl GuardCheck for Refuses {
    fn check(&self, _: LaneTag, _: &RightsLabel) -> GuardVerdict {
        GuardVerdict::Refused {
            reason: "fixture guard: GRD-PUB-01 archetype value about a named site".to_owned(),
        }
    }
}

const T0: UtcInstant = UtcInstant(1_000);
const T1: UtcInstant = UtcInstant(2_000);
const T2: UtcInstant = UtcInstant(3_000);

fn spec(
    id: &str,
    grantee: Grantee,
    source: &SourceId,
    actions: &[UseAction],
    purposes: &[UsePurpose],
    basis: GrantBasis,
    revocability: Revocability,
) -> GrantSpec {
    GrantSpec {
        id: gid(id),
        grantee,
        source: source.clone(),
        scope: ArtifactScope::whole_source(ArtifactType::Bytes),
        actions: actions.iter().copied().collect(),
        purposes: purposes.iter().copied().collect(),
        valid_from: T0,
        valid_until: None,
        territory: Territories::Any,
        conditions: BTreeSet::new(),
        basis,
        evidence: Vec::new(),
        revocability,
    }
}

/// Each of these sources for research, derived from, by everybody: the grants and the inputs of a release.
fn handed_on(sources: &[&str]) -> (Vec<UseGrant>, Vec<ReleaseInput>) {
    let grants = sources.iter().enumerate().map(|(n, source)| {
        grant(spec(
            &format!("fix-out-{n}"),
            Grantee::EveryTenant,
            &src(source),
            &[UseAction::RedistributeDerived],
            &[UsePurpose::Research],
            GrantBasis::OpenLicence(licence("cc-by-4.0")),
            Revocability::Irrevocable,
        ))
    });
    let inputs = sources.iter().map(|one| ReleaseInput {
        source: src(one),
        vintage: vintage("2026-11"),
        series: None,
        artifact: ArtifactType::Bytes,
        raw: false,
        observed_terms: None,
    });
    (grants.collect(), inputs.collect())
}

/// A release by this publisher for research at `T1`, under these grants.
fn release_use<'a>(
    grants: &'a [UseGrant],
    inputs: &'a [ReleaseInput],
    publisher: &'a TenantId,
) -> ReleaseUse<'a> {
    ReleaseUse {
        grants,
        revocations: &[],
        tenant: publisher,
        purpose: UsePurpose::Research,
        territory: None,
        at: T1,
        inputs,
    }
}

fn grant(spec: GrantSpec) -> UseGrant {
    UseGrant::new(spec).expect("a well-formed grant")
}

// ---------------------------------------------------------------------------------------------------------------------
// The catalogue and the lanes
// ---------------------------------------------------------------------------------------------------------------------

fn every_obligation() -> Vec<LicenceObligation> {
    vec![
        at("coa"),
        sa("odbl"),
        LicenceObligation::NonCommercial,
        LicenceObligation::NoRawRedistribution,
        LicenceObligation::NoDerivedRedistribution,
        LicenceObligation::NoFit,
        third_party("cme"),
        LicenceObligation::CopyrightNoOpenLicence,
        LicenceObligation::TermsUnverified,
        statutory("cfr-40-68"),
        key("eia-api"),
    ]
}

#[test]
fn obligation_catalogue_round_trips_and_fails_closed() {
    let all = every_obligation();
    assert_eq!(all.len(), 11, "§49.3 names eleven obligations");
    for obligation in &all {
        let id = obligation.id();
        assert_eq!(LicenceObligation::resolve(&id), Ok(obligation.clone()));
        assert_eq!(id.as_str(), obligation.to_string());
    }
    // Appendix I's nine codes are all ids of the catalogue.
    let codes: BTreeSet<&str> = all.iter().map(LicenceObligation::code).collect();
    for code in ["at", "k", "3p", "nc", "sa", "cp", "sl", "tu", "nd"] {
        assert!(codes.contains(code), "{code}");
    }
    // Ids outside the grammar do not resolve: unknown codes, a payload on a payload-free code, a payload-carrying
    // code without one, and a payload outside the token grammar.
    for text in ["zz", "nc:x", "at", "k", "at:-x", "tu:1"] {
        let id = ob(text);
        let unknown = LicenceObligation::resolve(&id).unwrap_err();
        assert_eq!(unknown.id, id);
    }
    // A tier implies its own obligations.
    let c = rights(
        "SRC:FIX-02",
        TierCInternalCalibrationOnly,
        RedistributionRight::FetchAtRunOnlyNoBundle,
        &[],
    )
    .label();
    assert_eq!(c.licences, BTreeSet::from([ob("nr"), ob("nd")]));
    let reference = rights(
        "SRC:FIX-04",
        ReferenceOnlyNoDerivedFit,
        RedistributionRight::ReferenceOnlyNoDerivedFit,
        &[LicenceObligation::CopyrightNoOpenLicence],
    )
    .label();
    assert_eq!(reference.licences, BTreeSet::from([ob("cp"), ob("nf")]));
    assert_eq!(reference.sources, BTreeSet::from([src("SRC:FIX-04")]));
}

#[test]
fn tier_obligation_lane() {
    use RedistributionRight as R;
    let lane = |tier, right, obligations: &[LicenceObligation]| {
        rights("SRC:FIX-05", tier, right, obligations).lane()
    };
    assert_eq!(
        lane(TierA, R::RedistributableWithAttribution, &[]),
        Lane::PubA
    );
    assert_eq!(
        lane(
            TierA,
            R::RedistributableWithAttribution,
            &[at("a"), key("k")]
        ),
        Lane::PubA
    );
    assert_eq!(
        lane(
            TierBAttribution,
            R::RedistributableWithAttribution,
            &[at("coa")]
        ),
        Lane::PubB
    );
    assert_eq!(
        lane(TierBShareAlike, R::ShareAlikeIsolatedStore, &[sa("odbl")]),
        Lane::PubB
    );
    assert_eq!(
        lane(TierCInternalCalibrationOnly, R::FetchAtRunOnlyNoBundle, &[]),
        Lane::CalC
    );
    assert_eq!(
        lane(ReferenceOnlyNoDerivedFit, R::ReferenceOnlyNoDerivedFit, &[]),
        Lane::CalC
    );
    assert_eq!(lane(TierD, R::PrivateNoEgress, &[]), Lane::Pilot);
    // §49.8 (g): every blocking obligation keeps an A or B-attribution row in LANE-CAL-C; the tier is not demoted.
    let blocking = [
        LicenceObligation::TermsUnverified,
        third_party("fred"),
        LicenceObligation::NonCommercial,
        LicenceObligation::CopyrightNoOpenLicence,
        statutory("cfr-40-68"),
        LicenceObligation::NoDerivedRedistribution,
    ];
    for obligation in &blocking {
        assert!(obligation.is_blocking());
        let row = rights(
            "SRC:FIX-05",
            TierA,
            R::RedistributableWithAttribution,
            &[at("a"), obligation.clone()],
        );
        assert_eq!(row.lane(), Lane::CalC, "{obligation}");
        assert_eq!(row.tier, TierA);
        assert_eq!(
            lane(
                TierBAttribution,
                R::RedistributableWithAttribution,
                &[at("coa"), obligation.clone()]
            ),
            Lane::CalC
        );
    }
    // The other five codes (at, sa, nr, nf, k) never block, whatever their payload.
    let blocking_codes: BTreeSet<&str> = blocking.iter().map(LicenceObligation::code).collect();
    let others: Vec<LicenceObligation> = every_obligation()
        .into_iter()
        .filter(|obligation| !blocking_codes.contains(obligation.code()))
        .collect();
    assert_eq!(others.len(), 5);
    for obligation in &others {
        assert!(!obligation.is_blocking(), "{obligation}");
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Derivation: 508 on packing, 509 on fitting REF and on derived redistribution, monotonicity
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn tier_c_into_pack_508() {
    let c = rights(
        "SRC:FIX-02",
        TierCInternalCalibrationOnly,
        RedistributionRight::FetchAtRunOnlyNoBundle,
        &[LicenceObligation::CopyrightNoOpenLicence],
    )
    .label();
    let refusal = derive(Pack, &[&c]).unwrap_err();
    assert_eq!(
        refusal,
        RightsRefusal::RestrictedOutput {
            kind: Pack,
            obligation: ob("nr")
        }
    );
    assert_rights_refusal(&refusal, 508);
    // Mixed with a TIER-A row, still refused.
    let a = tier_a();
    assert!(matches!(
        derive(Pack, &[&a, &c]),
        Err(RightsRefusal::RestrictedOutput { kind: Pack, .. })
    ));
    // Seeded §49.8 (g) case: an A row still carrying `tu` refuses 508.
    let a_tu = rights(
        "SRC:FIX-03",
        TierA,
        RedistributionRight::RedistributableWithAttribution,
        &[at("fix-03"), LicenceObligation::TermsUnverified],
    )
    .label();
    let refusal = derive(Pack, &[&a_tu]).unwrap_err();
    assert_eq!(
        refusal,
        RightsRefusal::RestrictedOutput {
            kind: Pack,
            obligation: ob("tu")
        }
    );
    assert_rights_refusal(&refusal, 508);
    // Honest control: the TIER-A row packs, and the pack carries its label unchanged.
    assert_eq!(derive(Pack, &[&a]), Ok(a.clone()));
}

#[test]
fn derived_redistribution_509() {
    let c = rights(
        "SRC:FIX-02",
        TierCInternalCalibrationOnly,
        RedistributionRight::InternalMetricsOnlyNoBytes,
        &[third_party("cme")],
    )
    .label();
    // Rule 2: the fitted parameters inherit NoRawRedistribution and NoDerivedRedistribution.
    let fitted = derive(Fit, &[&c]).unwrap();
    assert!(fitted.licences.contains(&ob("nr")) && fitted.licences.contains(&ob("nd")));
    let refusal = derive(RedistributeDerived, &[&tier_a(), &fitted]).unwrap_err();
    assert_eq!(
        refusal,
        RightsRefusal::DerivedRedistribution {
            input: 1,
            sources: BTreeSet::from([src("SRC:FIX-02")]),
        }
    );
    assert_rights_refusal(&refusal, 509);
    // A pack of the same fitted parameters is 508 (TIER-C into a pack), not 509.
    assert_rights_refusal(&derive(Pack, &[&fitted]).unwrap_err(), 508);
    // Honest control: a derivative of the TIER-A row may be redistributed.
    let a = tier_a();
    assert_eq!(derive(RedistributeDerived, &[&a]), Ok(a));
}

#[test]
fn fit_on_ref_refuses() {
    // SRC:ASY-04 is the plan's ReferenceOnlyNoDerivedFit row, `REF/RO {cp,nd}`.
    let asy04 = rights(
        "SRC:ASY-04",
        ReferenceOnlyNoDerivedFit,
        RedistributionRight::ReferenceOnlyNoDerivedFit,
        &[
            LicenceObligation::CopyrightNoOpenLicence,
            LicenceObligation::NoDerivedRedistribution,
        ],
    )
    .label();
    let refusal = derive(Fit, &[&tier_a(), &asy04]).unwrap_err();
    assert_eq!(
        refusal,
        RightsRefusal::FitOnNoFit {
            input: 1,
            sources: BTreeSet::from([src("SRC:ASY-04")]),
        }
    );
    assert_rights_refusal(&refusal, 509);
    // Reading the reference is allowed and keeps NoFit, so a later fit on the reading still refuses: no de-taint.
    let read = derive(Transform, &[&asy04]).unwrap();
    assert!(read.licences.contains(&ob("nf")));
    assert!(matches!(
        derive(Fit, &[&read]),
        Err(RightsRefusal::FitOnNoFit { .. })
    ));
    // Honest control: a fit on the TIER-A row is allowed.
    assert!(derive(Fit, &[&tier_a()]).is_ok());
}

#[test]
fn unknown_obligation_fails_closed() {
    let strange = RightsLabel {
        licences: BTreeSet::from([ob("zz:unlisted")]),
        sources: BTreeSet::from([src("SRC:FIX-06")]),
        ..RightsLabel::default()
    };
    // A computation carries the id; a fit, a pack, a redistribution and a publication refuse 508.
    let carried = derive(Transform, &[&strange]).unwrap();
    assert!(carried.licences.contains(&ob("zz:unlisted")));
    for kind in [Fit, Pack, RedistributeDerived] {
        let refusal = derive(kind, &[&strange]).unwrap_err();
        assert_eq!(
            refusal,
            RightsRefusal::UnknownObligation {
                id: ob("zz:unlisted")
            }
        );
        assert_rights_refusal(&refusal, 508);
    }
    assert!(matches!(
        strange.publishable_public(LaneTag::PublicObserved, &Pass),
        PublicationVerdict::Refused(RightsRefusal::UnknownObligation { .. })
    ));
}

/// splitmix64: a fixed-seed generator, so a failure reproduces from the seed and case number.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }
}

const SEED: u64 = 0x00BD_0035;
const CASES: usize = 10_000;
const KINDS: [DerivationKind; 4] = [Transform, Fit, Pack, RedistributeDerived];

fn random_label(rng: &mut Rng) -> RightsLabel {
    let mut label = RightsLabel::default();
    for t in ["tenant-a", "tenant-b", "tenant-c"] {
        if rng.chance(12) {
            label.tenants.insert(tenant(t));
        }
    }
    for w in ["wall-1", "wall-2"] {
        if rng.chance(8) {
            label.walls.insert(wall(w));
        }
    }
    for o in [
        "at:fix-01",
        "at:coa",
        "k:fix-api",
        "sa:odbl",
        "sa:cc-by-sa-4.0",
        "nc",
        "nr",
        "nd",
        "nf",
        "3p:cme",
        "cp",
        "tu",
        "sl:cfr-40-68",
    ] {
        if rng.chance(15) {
            label.licences.insert(ob(o));
        }
    }
    for s in [
        "SRC:FIX-01",
        "SRC:FIX-02",
        "SRC:ASY-04",
        "SRC:FIX-03",
        "SRC:GEO-04",
    ] {
        if rng.chance(40) {
            label.sources.insert(src(s));
        }
    }
    label
}

struct PropertyRun {
    permitted: usize,
    refused: usize,
    violation: Option<String>,
}

/// Every output of `derive_under_test` must be a superset of every input in tenants, walls, obligations and sources.
fn monotone_property(
    derive_under_test: impl Fn(DerivationKind, &[&RightsLabel]) -> Result<RightsLabel, RightsRefusal>,
) -> PropertyRun {
    let mut rng = Rng(SEED);
    let mut run = PropertyRun {
        permitted: 0,
        refused: 0,
        violation: None,
    };
    for case in 0..CASES {
        let kind = KINDS[rng.below(KINDS.len())];
        let arity = 1 + rng.below(4);
        let inputs: Vec<RightsLabel> = (0..arity).map(|_| random_label(&mut rng)).collect();
        let refs: Vec<&RightsLabel> = inputs.iter().collect();
        match derive_under_test(kind, &refs) {
            Ok(output) => {
                run.permitted += 1;
                for (index, input) in inputs.iter().enumerate() {
                    let kept = input.tenants.is_subset(&output.tenants)
                        && input.walls.is_subset(&output.walls)
                        && input.licences.is_subset(&output.licences)
                        && input.sources.is_subset(&output.sources);
                    if !kept && run.violation.is_none() {
                        run.violation = Some(format!(
                            "seed {SEED:#x} case {case}: {kind:?} dropped part of input {index} {input:?}; output \
                             {output:?}"
                        ));
                    }
                }
            }
            Err(refusal) => {
                run.refused += 1;
                assert_ne!(kind, Transform, "a transform never refuses");
                assert!(matches!(refusal.code(), 508 | 509), "{refusal}");
            }
        }
    }
    run
}

#[test]
fn derive_monotone_property() {
    let run = monotone_property(derive);
    assert_eq!(run.violation, None);
    assert_eq!(run.permitted + run.refused, CASES);
    // Transforms alone are about a quarter of the cases, so most of the 10^4 exercise the union.
    assert!(run.permitted >= CASES / 4, "{} permitted", run.permitted);
    eprintln!(
        "derive_monotone_property: seed {SEED:#x}, {CASES} cases, {} permitted, {} refused",
        run.permitted, run.refused
    );
    // Planted defect: a derive that drops TermsUnverified is caught.
    let planted = monotone_property(|kind, inputs| {
        derive(kind, inputs).map(|mut output| {
            output.licences.remove(&ob("tu"));
            output
        })
    });
    assert!(
        planted.violation.is_some(),
        "the property must catch a derive that drops tu"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Confidentiality and publication
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn mixed_tenant_egress_free() {
    let mut a = tier_a();
    a.tenants.insert(tenant("refiner-a"));
    let mut b = tier_a();
    b.tenants.insert(tenant("refiner-b"));
    assert_eq!(
        tier_a().confidentiality_view().audience,
        Audience::Unrestricted
    );
    assert_eq!(
        a.confidentiality_view().audience,
        Audience::Tenant(tenant("refiner-a"))
    );
    let joined = derive(Transform, &[&a, &b]).unwrap();
    let view = joined.confidentiality_view();
    assert!(view.egress_free());
    assert_eq!(
        view.audience,
        Audience::EgressFree(BTreeSet::from([tenant("refiner-a"), tenant("refiner-b")]))
    );
    // Zero egress: no pack, redistribution or publication.
    for kind in [Pack, RedistributeDerived] {
        let refusal = derive(kind, &[&joined]).unwrap_err();
        assert!(matches!(refusal, RightsRefusal::Confidential { .. }));
        assert_rights_refusal(&refusal, 508);
    }
    let PublicationVerdict::Refused(refusal) =
        joined.publishable_public(LaneTag::PublicObserved, &Pass)
    else {
        panic!("a mixed-tenant label published");
    };
    assert!(matches!(refusal, RightsRefusal::Confidential { .. }));
    // A wall is a set member too, and walled data does not leave either.
    let mut walled = tier_a();
    walled.walls.insert(wall("mnpi-fix-1"));
    assert_eq!(
        walled.confidentiality_view().walls,
        BTreeSet::from([wall("mnpi-fix-1")])
    );
    assert!(matches!(
        derive(Pack, &[&walled]),
        Err(RightsRefusal::Confidential { .. })
    ));
}

#[test]
fn share_alike_conflicts_unpublishable() {
    let odbl = rights(
        "SRC:GEO-04",
        TierBShareAlike,
        RedistributionRight::ShareAlikeIsolatedStore,
        &[sa("odbl")],
    )
    .label();
    let no_notices = BTreeSet::new();
    let odbl_licence = licence("odbl");
    let (grants, inputs) = handed_on(&["SRC:GEO-04"]);
    let publisher = tenant("forl");
    let under_odbl = PublicRelease {
        lane: LaneTag::PublicObserved,
        licence: Some(&odbl_licence),
        rendered_notices: &no_notices,
        uses: Some(release_use(&grants, &inputs, &publisher)),
    };
    // A B-share-alike product released under the same licence passes rule 5.
    assert_eq!(odbl.unpublishable(), None);
    assert_eq!(
        odbl.publication_verdict(&under_odbl, &Pass),
        PublicationVerdict::Publishable
    );
    // Without the same-licence release it stays internal.
    assert_eq!(
        odbl.publishable_public(LaneTag::PublicObserved, &Pass),
        PublicationVerdict::Refused(RightsRefusal::NotPublishable {
            obligation: ob("sa:odbl")
        })
    );
    // Every rule-3 combination is Unpublishable, and publishing it refuses 508 even under ODbL.
    for conflict in [
        sa("cc-by-sa-4.0"),
        LicenceObligation::NoRawRedistribution,
        LicenceObligation::NonCommercial,
        third_party("cme"),
        LicenceObligation::CopyrightNoOpenLicence,
    ] {
        let mixed = derive(Transform, &[&odbl, &only(&conflict)]).unwrap();
        let refusal = mixed.unpublishable().expect("rule 3");
        assert!(
            matches!(refusal, RightsRefusal::Unpublishable { .. }),
            "{conflict}"
        );
        assert_rights_refusal(&refusal, 508);
        assert_eq!(
            mixed.publication_verdict(&under_odbl, &Pass),
            PublicationVerdict::Refused(refusal)
        );
    }
    // Share-alike with an obligation outside rule 3's list is not Unpublishable (it fails rule 5 instead).
    let with_tu = derive(
        Transform,
        &[&odbl, &only(&LicenceObligation::TermsUnverified)],
    )
    .unwrap();
    assert_eq!(with_tu.unpublishable(), None);
    assert_eq!(
        with_tu.publication_verdict(&under_odbl, &Pass),
        PublicationVerdict::Refused(RightsRefusal::NotPublishable {
            obligation: ob("tu")
        })
    );
}

/// A product of two sources, SRC:FIX-01 with a notice and SRC:FIX-07 without, as a release that shows `uses` and renders `notices`.
fn two_sources(
    uses: Option<ReleaseUse<'_>>,
    notices: &[&str],
) -> Result<(), (u16, Option<&'static str>, RightsRefusal)> {
    let keyed = rights(
        "SRC:FIX-07",
        TierA,
        RedistributionRight::RedistributableWithAttribution,
        &[key("fix-api")],
    );
    let label = derive(Transform, &[&tier_a(), &keyed.label()]).unwrap();
    let release = PublicRelease {
        lane: LaneTag::PublicObserved,
        licence: None,
        rendered_notices: &notices.iter().map(|one| notice(one)).collect(),
        uses,
    };
    match label.publication_verdict(&release, &Pass) {
        PublicationVerdict::Publishable => Ok(()),
        PublicationVerdict::Refused(refusal) => {
            let registered = refusal.to_refusal().expect("a registered refusal");
            assert_eq!(registered.code().value(), refusal.code());
            assert_eq!(registered.subcase(), refusal.subcase());
            Err((refusal.code(), refusal.subcase(), refusal))
        }
    }
}

/// Rule 5's last clause: every input has a grant for what the release does with it, for its purpose, its territory and its day.
#[test]
fn a_release_shows_a_grant_for_every_input() {
    let publisher = tenant("forl");
    let (grants, inputs) = handed_on(&["SRC:FIX-01", "SRC:FIX-07"]);
    let honest = release_use(&grants, &inputs, &publisher);
    let verdict = |uses: Option<ReleaseUse<'_>>| two_sources(uses, &["fix-01"]);
    assert_eq!(verdict(Some(honest)), Ok(()));
    let refused = |uses: Option<ReleaseUse<'_>>, subcase: &str| {
        let (code, key, why) = verdict(uses).expect_err("published without a grant");
        assert_eq!((code, key), (508, Some(subcase)), "{why}");
        why
    };
    // No grants at all, and an input that the release does not name.
    refused(None, "use_grant_missing");
    let silent = ReleaseUse {
        inputs: &inputs[..1],
        ..honest
    };
    assert_eq!(
        refused(Some(silent), "use_grant_missing"),
        RightsRefusal::InputWithoutGrant {
            source: src("SRC:FIX-07")
        }
    );
    // A grant for one input does not serve the other.
    for grants in [&grants[..1], &grants[1..]] {
        let one = ReleaseUse { grants, ..honest };
        refused(Some(one), "use_grant_missing");
    }
    // The grants are for research, from `T0` on.
    for uses in [
        ReleaseUse {
            purpose: UsePurpose::Commercial,
            ..honest
        },
        ReleaseUse {
            at: UtcInstant(0),
            ..honest
        },
    ] {
        refused(Some(uses), "use_action_not_granted");
    }
    // They are for what is derived, and on the bytes. One input that is taken otherwise is enough.
    let changes = [
        |input: &mut ReleaseInput| input.raw = true,
        |input: &mut ReleaseInput| input.artifact = ArtifactType::FactTuple,
    ];
    for (n, change) in [
        (0, changes[0]),
        (1, changes[0]),
        (0, changes[1]),
        (1, changes[1]),
    ] {
        let mut inputs = inputs.clone();
        change(&mut inputs[n]);
        let uses = ReleaseUse {
            inputs: &inputs,
            ..honest
        };
        refused(Some(uses), "use_action_not_granted");
    }
    // A grant that was taken back.
    let revocations = [Revocation {
        grant: gid("fix-out-1"),
        basis: Digest32::of_content(b"a letter"),
        effective: T0,
    }];
    let revoked = ReleaseUse {
        revocations: &revocations,
        ..honest
    };
    refused(Some(revoked), "use_grant_missing");
}

/// The release's grants, each written anew by `change`.
fn regranted(grants: &[UseGrant], change: impl Fn(&mut GrantSpec)) -> Vec<UseGrant> {
    let anew = grants.iter().map(|one| {
        let mut spec = one.spec().clone();
        change(&mut spec);
        grant(spec)
    });
    anew.collect()
}

/// A grant for a territory, for some series or for one tenant needs a release that says so.
#[test]
fn a_release_keeps_within_its_grants() {
    let publisher = tenant("forl");
    let (grants, inputs) = handed_on(&["SRC:FIX-01", "SRC:FIX-07"]);
    let honest = release_use(&grants, &inputs, &publisher);
    let code = |uses: ReleaseUse<'_>| {
        let verdict = two_sources(Some(uses), &["fix-01"]);
        verdict.map_err(|(code, subcase, _)| (code, subcase))
    };
    let not_granted = Err((508, Some("use_action_not_granted")));

    let here = TerritoryId::parse("us").unwrap();
    let local = regranted(&grants, |spec| {
        spec.territory = Territories::Only(BTreeSet::from([here.clone()]));
    });
    let abroad = ReleaseUse {
        grants: &local,
        ..honest
    };
    assert_eq!(code(abroad), not_granted);
    let at_home = ReleaseUse {
        territory: Some(&here),
        ..abroad
    };
    assert_eq!(code(at_home), Ok(()));

    let series = SeriesId::parse("fix-series").unwrap();
    let some = regranted(&grants, |spec| {
        spec.scope.series = BTreeSet::from([series.clone()]);
    });
    let all = ReleaseUse {
        grants: &some,
        ..honest
    };
    assert_eq!(code(all), not_granted);
    let mut named = inputs.clone();
    for input in &mut named {
        input.series = Some(series.clone());
    }
    let named = ReleaseUse {
        inputs: &named,
        ..all
    };
    assert_eq!(code(named), Ok(()));

    let other = tenant("somebody-else");
    let theirs = regranted(&grants, |spec| {
        spec.grantee = Grantee::Tenant(other.clone());
    });
    let borrowed = ReleaseUse {
        grants: &theirs,
        ..honest
    };
    assert_eq!(code(borrowed), Err((508, Some("use_grant_missing"))));
    let own = ReleaseUse {
        tenant: &other,
        ..borrowed
    };
    assert_eq!(code(own), Ok(()));
}

/// Each source has its own terms page, and a page that changed suspends the grants that were read from it, and no others.
#[test]
fn a_release_compares_each_source_with_its_own_terms() {
    let publisher = tenant("forl");
    let (grants, mut inputs) = handed_on(&["SRC:FIX-01", "SRC:FIX-07"]);
    let page = |source: &SourceId| Digest32::of_content(source.to_string().as_bytes());
    let grants = regranted(&grants, |spec| {
        spec.grantee = Grantee::Tenant(publisher.clone());
        spec.basis = GrantBasis::PublishedTerms {
            snapshot: page(&spec.source),
        };
        spec.revocability = Revocability::RevocableOnNotice;
    });
    for input in &mut inputs {
        input.observed_terms = Some(page(&input.source));
    }
    let uses = release_use(&grants, &inputs, &publisher);
    assert_eq!(two_sources(Some(uses), &["fix-01"]), Ok(()));
    inputs[1].observed_terms = Some(Digest32::of_content(b"new terms"));
    let uses = release_use(&grants, &inputs, &publisher);
    let (code, _, why) = two_sources(Some(uses), &["fix-01"]).unwrap_err();
    assert_eq!(code, 514);
    assert!(why.to_string().contains("SRC:FIX-07"), "{why}");
}

/// What a grant asks for binds the release, though no input's label says it.
#[test]
fn a_release_does_what_its_grants_ask() {
    let publisher = tenant("forl");
    let (grants, inputs) = handed_on(&["SRC:FIX-01", "SRC:FIX-07"]);
    let with = |condition: LicenceObligation| {
        regranted(&grants, |spec| {
            spec.conditions = BTreeSet::from([condition.id()]);
        })
    };
    let noticed = with(at("fix-07"));
    let uses = release_use(&noticed, &inputs, &publisher);
    assert_eq!(two_sources(Some(uses), &["fix-01", "fix-07"]), Ok(()));
    let (_, _, why) = two_sources(Some(uses), &["fix-01"]).unwrap_err();
    let notice = notice("fix-07");
    assert_eq!(why, RightsRefusal::NoticeNotRendered { notice });
    let alike = with(sa("odbl"));
    let uses = release_use(&alike, &inputs, &publisher);
    let (_, _, why) = two_sources(Some(uses), &["fix-01"]).unwrap_err();
    let obligation = sa("odbl").id();
    assert_eq!(why, RightsRefusal::NotPublishable { obligation });
}

#[test]
fn publishable_public_rule5() {
    let honest = tier_a();
    let rendered = BTreeSet::from([notice("fix-01")]);
    let (grants, inputs) = handed_on(&["SRC:FIX-01"]);
    let publisher = tenant("forl");
    let release = PublicRelease {
        lane: LaneTag::PublicObserved,
        licence: None,
        rendered_notices: &rendered,
        uses: Some(release_use(&grants, &inputs, &publisher)),
    };
    // Honest: a TIER-A label with its notice rendered, a grant and a passing guard is publishable.
    assert_eq!(
        honest.publication_verdict(&release, &Pass),
        PublicationVerdict::Publishable
    );
    // The guard's refusal is 513.
    let PublicationVerdict::Refused(refusal) = honest.publication_verdict(&release, &Refuses)
    else {
        panic!("a refusing guard published");
    };
    assert!(matches!(refusal, RightsRefusal::GuardRefused { .. }));
    assert_rights_refusal(&refusal, 513);
    assert!(refusal.to_refusal().unwrap().what().contains("GRD-PUB-01"));
    // The binding two-argument form renders no notice and shows no grant: it refuses an attributed label, and a keyed one that names its source.
    // What has no source passes.
    assert_eq!(
        honest.publishable_public(LaneTag::PublicObserved, &Pass),
        PublicationVerdict::Refused(RightsRefusal::NoticeNotRendered {
            notice: notice("fix-01")
        })
    );
    let keyed = rights(
        "SRC:FIX-07",
        TierA,
        RedistributionRight::RedistributableWithAttribution,
        &[key("fix-api")],
    )
    .label();
    assert_eq!(
        keyed.publishable_public(LaneTag::PublicObserved, &Pass),
        PublicationVerdict::Refused(RightsRefusal::InputWithoutGrant {
            source: src("SRC:FIX-07")
        })
    );
    let own = RightsLabel {
        sources: BTreeSet::new(),
        ..keyed
    };
    assert_eq!(
        own.publishable_public(LaneTag::PublicObserved, &Pass),
        PublicationVerdict::Publishable
    );
    // Each rule-5 clause failed alone refuses 508.
    let check = |label: &RightsLabel, lane: LaneTag, expected: RightsRefusal| {
        let release = PublicRelease {
            lane,
            licence: None,
            rendered_notices: &rendered,
            uses: Some(release_use(&grants, &inputs, &publisher)),
        };
        let verdict = label.publication_verdict(&release, &Pass);
        assert_eq!(verdict, PublicationVerdict::Refused(expected.clone()));
        assert_rights_refusal(&expected, 508);
    };
    for blocked in [
        LicenceObligation::TermsUnverified,
        LicenceObligation::NonCommercial,
        third_party("cme"),
        LicenceObligation::CopyrightNoOpenLicence,
        statutory("cfr-40-68"),
        LicenceObligation::NoRawRedistribution,
        LicenceObligation::NoDerivedRedistribution,
        LicenceObligation::NoFit,
    ] {
        let label = derive(Transform, &[&honest, &only(&blocked)]).unwrap();
        check(
            &label,
            LaneTag::PublicObserved,
            RightsRefusal::NotPublishable {
                obligation: blocked.id(),
            },
        );
    }
    let unrendered = derive(Transform, &[&honest, &only(&at("coa"))]).unwrap();
    check(
        &unrendered,
        LaneTag::PublicObserved,
        RightsRefusal::NoticeNotRendered {
            notice: notice("coa"),
        },
    );
    let mut tenanted = honest.clone();
    tenanted.tenants.insert(tenant("refiner-a"));
    check(
        &tenanted,
        LaneTag::PublicObserved,
        RightsRefusal::Confidential {
            tenants: BTreeSet::from([tenant("refiner-a")]),
            walls: BTreeSet::new(),
        },
    );
    let mut walled = honest.clone();
    walled.walls.insert(wall("mnpi-fix-1"));
    check(
        &walled,
        LaneTag::PublicObserved,
        RightsRefusal::Confidential {
            tenants: BTreeSet::new(),
            walls: BTreeSet::from([wall("mnpi-fix-1")]),
        },
    );
    check(
        &honest,
        LaneTag::PilotObserved,
        RightsRefusal::PrivateLane {
            lane: LaneTag::PilotObserved,
        },
    );
}

/// X2 #38 (ruled P1 S1 G02-21): `publishable_public` takes S0 values only, so forl-src, an S1 crate, never reaches K's
/// `EvidenceLane` (forl-claim) or V's `PublicationGuard` (forl-public). The coercion below compiles only while the
/// signature names forl-types' `LaneTag` and `GuardCheck`, the types the rule-5 fixtures above use; `cargo tree` checks
/// the normal-dependency closure. `xtask lint deps` (L-1) checks every edge's layer direction; this pins the plan's
/// two crates by name.
#[test]
fn publishable_public_s0_closure() {
    let signature: fn(&RightsLabel, LaneTag, &dyn GuardCheck) -> PublicationVerdict =
        <RightsLabel as RightsOps>::publishable_public;
    let keyed = rights(
        "SRC:FIX-07",
        TierA,
        RedistributionRight::RedistributableWithAttribution,
        &[key("fix-api")],
    )
    .label();
    let keyed = RightsLabel {
        sources: BTreeSet::new(),
        ..keyed
    };
    assert_eq!(
        signature(&keyed, LaneTag::PublicObserved, &Pass),
        PublicationVerdict::Publishable
    );
    assert!(matches!(
        signature(&keyed, LaneTag::PublicObserved, &Refuses),
        PublicationVerdict::Refused(RightsRefusal::GuardRefused { .. })
    ));

    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = std::process::Command::new(cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "tree",
            "-p",
            "forl-src",
            "-e",
            "normal",
            "--prefix",
            "none",
            "--offline",
        ])
        .output()
        .expect("run cargo tree");
    assert!(
        out.status.success(),
        "cargo tree: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).expect("utf-8");
    let names: BTreeSet<&str> = text
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    // The output really is forl-src's closure: the crate itself and its two §60.3 edges.
    for present in ["forl-src", "forl-types", "forl-store"] {
        assert!(names.contains(present), "{present} missing from:\n{text}");
    }
    for absent in ["forl-claim", "forl-public"] {
        assert!(
            !names.contains(absent),
            "forl-src reaches {absent}:\n{text}"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Affirmative use (§49.3; G-DATA-RIGHTS-01 (i) fixtures)
// ---------------------------------------------------------------------------------------------------------------------

fn decision(
    grants: &[UseGrant],
    who: &TenantId,
    source: &SourceId,
    action: UseAction,
    purpose: UsePurpose,
) -> UseDecision {
    use_decision(
        grants,
        who,
        source,
        &vintage("2026-11"),
        action,
        purpose,
        T1,
    )
}

#[test]
fn use_decision_cases() {
    let analyst = tenant("analysis-tenant");
    let other = tenant("other-tenant");
    // A captured terms page that permits non-commercial and research use (the plan's Petrinex example).
    let terms_source = src("SRC:FIX-10");
    let terms = Digest32::of_content(b"fixture terms page: non-commercial use only");
    let mut published = spec(
        "fix-10-terms",
        Grantee::Tenant(analyst.clone()),
        &terms_source,
        &[Fetch, Retain, Analyze, UseAction::Fit],
        &[UsePurpose::NonCommercial, UsePurpose::Research],
        GrantBasis::PublishedTerms { snapshot: terms },
        Revocability::RevocableOnNotice,
    );
    published.conditions = BTreeSet::from([ob("nc")]);
    published.evidence = vec![terms];
    let published = grant(published);

    // A non-commercial analysis permits, and its output carries the grant's conditions.
    let permit = decision(
        std::slice::from_ref(&published),
        &analyst,
        &terms_source,
        Analyze,
        UsePurpose::NonCommercial,
    );
    assert_eq!(
        permit,
        UseDecision::Permit {
            grant: gid("fix-10-terms"),
            output: RightsLabel {
                licences: BTreeSet::from([ob("nc")]),
                sources: BTreeSet::from([terms_source.clone()]),
                ..RightsLabel::default()
            },
        }
    );
    // A commercial fit refuses use_action_not_granted.
    let refused = decision(
        std::slice::from_ref(&published),
        &analyst,
        &terms_source,
        UseAction::Fit,
        UsePurpose::Commercial,
    );
    assert_eq!(
        assert_use_refusal(&refused, 508, Some("use_action_not_granted")),
        UseRefusal::ActionNotGranted {
            tenant: analyst.clone(),
            source: terms_source.clone(),
            vintage: vintage("2026-11"),
            action: UseAction::Fit,
            purpose: UsePurpose::Commercial,
            matched: vec![gid("fix-10-terms")],
        }
    );
    // An explicit commercial WrittenConsent admits the fit.
    let consent = grant(spec(
        "fix-10-consent",
        Grantee::Tenant(analyst.clone()),
        &terms_source,
        &[UseAction::Fit],
        &[UsePurpose::Commercial],
        GrantBasis::WrittenConsent(Digest32::of_content(b"fixture consent letter")),
        Revocability::RevocableOnNotice,
    ));
    let both = [published.clone(), consent];
    assert_eq!(
        permitted_by(&decision(
            &both,
            &analyst,
            &terms_source,
            UseAction::Fit,
            UsePurpose::Commercial
        )),
        &gid("fix-10-consent")
    );
    // A source that allows reading but forbids model training does not inherit Fit.
    let read_only_source = src("SRC:FIX-11");
    let read_only = grant(spec(
        "fix-11-read",
        Grantee::Tenant(analyst.clone()),
        &read_only_source,
        &[Fetch, Retain, Analyze],
        &UsePurpose::ALL,
        GrantBasis::PublishedTerms {
            snapshot: Digest32::of_content(b"fixture terms: no model training"),
        },
        Revocability::RevocableOnNotice,
    ));
    assert_use_refusal(
        &decision(
            std::slice::from_ref(&read_only),
            &analyst,
            &read_only_source,
            UseAction::Fit,
            UsePurpose::Research,
        ),
        508,
        Some("use_action_not_granted"),
    );
    // A grant for tenant A refuses for tenant B.
    assert_eq!(
        assert_use_refusal(
            &decision(
                std::slice::from_ref(&published),
                &other,
                &terms_source,
                Analyze,
                UsePurpose::NonCommercial
            ),
            508,
            Some("use_grant_missing"),
        ),
        UseRefusal::GrantMissing {
            tenant: other.clone(),
            source: terms_source.clone(),
            vintage: vintage("2026-11"),
            action: Analyze,
        }
    );
    // Honest control: a TIER-A federal row's public-domain grant permits all six actions, every purpose, any tenant.
    let federal = src("SRC:FIX-12");
    let public_domain = grant(spec(
        "fix-12-public-domain",
        Grantee::EveryTenant,
        &federal,
        &UseAction::ALL,
        &UsePurpose::ALL,
        GrantBasis::PublicDomain(StatuteRef::parse("17-usc-105").unwrap()),
        Revocability::Irrevocable,
    ));
    for who in [&analyst, &other] {
        for action in UseAction::ALL {
            for purpose in UsePurpose::ALL {
                assert_eq!(
                    permitted_by(&decision(
                        std::slice::from_ref(&public_domain),
                        who,
                        &federal,
                        action,
                        purpose
                    )),
                    &gid("fix-12-public-domain")
                );
            }
        }
    }
}

#[test]
fn use_decision_scope_edges() {
    let analyst = tenant("analysis-tenant");
    let source = src("SRC:FIX-13");
    let v = vintage("2026-11");
    let base = || {
        spec(
            "fix-13",
            Grantee::Tenant(analyst.clone()),
            &source,
            &[Analyze],
            &[UsePurpose::Research],
            GrantBasis::Contract(Digest32::of_content(b"fixture contract")),
            Revocability::RevocableOnNotice,
        )
    };
    let at_t1 = UseRequest {
        tenant: &analyst,
        source: &source,
        vintage: &v,
        action: Analyze,
        purpose: UsePurpose::Research,
        at: T1,
        series: None,
        territory: None,
        artifact: ArtifactType::Bytes,
    };
    let none = GrantContext::default();
    // A grant whose validity interval ended refuses use_action_not_granted; inside the interval it permits.
    let mut expiring = base();
    expiring.valid_until = Some(T1);
    let expiring = [grant(expiring)];
    assert!(matches!(
        decide(&expiring, &UseRequest { at: T0, ..at_t1 }, &none),
        UseDecision::Permit { .. }
    ));
    assert_use_refusal(
        &decide(&expiring, &UseRequest { at: T2, ..at_t1 }, &none),
        508,
        Some("use_action_not_granted"),
    );
    // A vintage the grant does not list is not covered: use_grant_missing.
    let mut listed = base();
    listed.scope.vintages = VintageRange::Listed(BTreeSet::from([vintage("2025-11")]));
    assert_use_refusal(
        &decide(&[grant(listed)], &at_t1, &none),
        508,
        Some("use_grant_missing"),
    );
    // A territory-restricted grant admits only an act inside it, and never an act naming no territory.
    let canada = TerritoryId::parse("ca").unwrap();
    let us = TerritoryId::parse("us").unwrap();
    let mut territorial = base();
    territorial.territory = Territories::Only(BTreeSet::from([canada.clone()]));
    let territorial = [grant(territorial)];
    assert!(matches!(
        decide(
            &territorial,
            &UseRequest {
                territory: Some(&canada),
                ..at_t1
            },
            &none
        ),
        UseDecision::Permit { .. }
    ));
    for territory in [Some(&us), None] {
        assert_use_refusal(
            &decide(&territorial, &UseRequest { territory, ..at_t1 }, &none),
            508,
            Some("use_action_not_granted"),
        );
    }
    // A FactTuple grant covers fact tuples, never the bytes.
    let mut facts = base();
    facts.scope.artifact_type = ArtifactType::FactTuple;
    let facts = [grant(facts)];
    assert!(matches!(
        decide(
            &facts,
            &UseRequest {
                artifact: ArtifactType::FactTuple,
                ..at_t1
            },
            &none
        ),
        UseDecision::Permit { .. }
    ));
    assert_use_refusal(
        &decide(&facts, &at_t1, &none),
        508,
        Some("use_action_not_granted"),
    );
}

#[test]
fn grant_shapes_are_validated() {
    let source = src("SRC:FIX-14");
    let analyst = tenant("analysis-tenant");
    // A grant to every tenant needs a public-domain or open-licence basis: no borrowing.
    let shared_contract = spec(
        "shared-contract",
        Grantee::EveryTenant,
        &source,
        &[Analyze],
        &[UsePurpose::Research],
        GrantBasis::Contract(Digest32::of_content(b"fixture contract")),
        Revocability::RevocableOnNotice,
    );
    assert_eq!(
        UseGrant::new(shared_contract),
        Err(GrantError::SharedGrantNeedsOpenBasis {
            id: gid("shared-contract")
        })
    );
    let open = spec(
        "open-licence",
        Grantee::EveryTenant,
        &source,
        &UseAction::ALL,
        &UsePurpose::ALL,
        GrantBasis::OpenLicence(licence("cc-by-4.0")),
        Revocability::Irrevocable,
    );
    assert!(UseGrant::new(open).is_ok());
    // A quarantine-capture grant grants exactly Fetch and Retain to one principal.
    let wider = spec(
        "wider-quarantine",
        Grantee::Tenant(analyst.clone()),
        &source,
        &[Fetch, Retain, Analyze],
        &UsePurpose::ALL,
        GrantBasis::QuarantineCapture,
        Revocability::AtWill,
    );
    assert_eq!(
        UseGrant::new(wider),
        Err(GrantError::QuarantineShape {
            id: gid("wider-quarantine")
        })
    );
    // Empty actions, empty purposes, an empty interval and an uncatalogued condition are refused.
    let mut empty = spec(
        "empty",
        Grantee::Tenant(analyst.clone()),
        &source,
        &[],
        &[UsePurpose::Research],
        GrantBasis::CounselOpinion(Digest32::of_content(b"fixture opinion")),
        Revocability::AtWill,
    );
    assert_eq!(
        UseGrant::new(empty.clone()),
        Err(GrantError::NoActions { id: gid("empty") })
    );
    empty.actions = BTreeSet::from([Analyze]);
    empty.purposes = BTreeSet::new();
    assert_eq!(
        UseGrant::new(empty.clone()),
        Err(GrantError::NoPurposes { id: gid("empty") })
    );
    empty.purposes = BTreeSet::from([UsePurpose::Research]);
    empty.valid_until = Some(T0);
    assert_eq!(
        UseGrant::new(empty.clone()),
        Err(GrantError::EmptyInterval { id: gid("empty") })
    );
    empty.valid_until = None;
    empty.conditions = BTreeSet::from([ob("zz")]);
    assert_eq!(
        UseGrant::new(empty),
        Err(GrantError::UnknownCondition {
            id: gid("empty"),
            condition: ob("zz")
        })
    );
}

fn quarantine_row() -> (SourceId, TenantId, UseGrant) {
    let row = src("SRC:FIX-15");
    let principal = tenant("quarantine-rights-review");
    let capture =
        UseGrant::quarantine_capture(gid("fix-15-quarantine"), principal.clone(), row.clone(), T0)
            .expect("the quarantine default is well formed");
    (row, principal, capture)
}

#[test]
fn quarantine_other_tenant_grant_missing() {
    // Lead decision P3-L4, case 1: a planted `tu` row that holds only its QuarantineCapture grant.
    let (row, _principal, capture) = quarantine_row();
    let grants = [capture];
    for (who, action) in [
        (tenant("analysis-tenant"), Analyze),
        (tenant("fit-tenant"), UseAction::Fit),
    ] {
        for purpose in UsePurpose::ALL {
            let refusal = assert_use_refusal(
                &decision(&grants, &who, &row, action, purpose),
                508,
                Some("use_grant_missing"),
            );
            // The refusal names the tenant, source, vintage and action.
            let what = refusal.to_refusal().unwrap().what().to_owned();
            let action_name = format!("{action:?}");
            for part in [who.as_str(), row.as_str(), "2026-11", action_name.as_str()] {
                assert!(what.contains(part), "{what} names {part}");
            }
        }
    }
    // Planted defect: a quarantine grant issued to the requesting tenant would turn this case into
    // use_action_not_granted, which the assertion above rejects.
    let analyst = tenant("analysis-tenant");
    let misissued =
        UseGrant::quarantine_capture(gid("misissued"), analyst.clone(), row.clone(), T0).unwrap();
    assert_use_refusal(
        &decision(&[misissued], &analyst, &row, Analyze, UsePurpose::Research),
        508,
        Some("use_action_not_granted"),
    );
}

#[test]
fn quarantine_rights_review_action_not_granted() {
    // Lead decision P3-L4, case 2: the same planted row; the rights-review principal's own Analyze and Fit.
    let (row, principal, capture) = quarantine_row();
    let grants = [capture];
    for action in [Analyze, UseAction::Fit] {
        let refusal = assert_use_refusal(
            &decision(&grants, &principal, &row, action, UsePurpose::Research),
            508,
            Some("use_action_not_granted"),
        );
        assert!(matches!(
            refusal,
            UseRefusal::ActionNotGranted { ref matched, .. } if matched == &vec![gid("fix-15-quarantine")]
        ));
    }
    // Honest control: the principal's Fetch and Retain permit, and what is retained carries TermsUnverified.
    for action in [Fetch, Retain] {
        let permit = decision(&grants, &principal, &row, action, UsePurpose::Research);
        let UseDecision::Permit { grant, output } = permit else {
            panic!("{action:?} refused");
        };
        assert_eq!(grant, gid("fix-15-quarantine"));
        assert_eq!(output.licences, BTreeSet::from([ob("tu")]));
    }
    // Neither redistribution is ever granted by quarantine capture.
    for action in [UseAction::RedistributeRaw, UseAction::RedistributeDerived] {
        assert_use_refusal(
            &decision(&grants, &principal, &row, action, UsePurpose::Research),
            508,
            Some("use_action_not_granted"),
        );
    }
}

#[test]
fn terms_changed_514() {
    let source = src("SRC:FIX-10");
    let classified = Digest32::of_content(b"fixture terms page, as classified");
    let changed = Digest32::of_content(b"fixture terms page, footer edited");
    // The fetch-time check.
    assert_eq!(check_terms(&source, Some(&classified), &classified), Ok(()));
    assert_eq!(check_terms(&source, None, &changed), Ok(()));
    let change = check_terms(&source, Some(&classified), &changed).unwrap_err();
    assert_eq!(change.code(), 514);
    let registered = change.to_refusal().unwrap();
    assert_eq!(registered.code().value(), 514);
    assert_eq!(registered.exit().value(), 7);
    assert_eq!(registered.raised_by(), "forl-src");
    // A decision resting on the changed PublishedTerms grant refuses 514; with the terms unchanged it permits.
    let analyst = tenant("analysis-tenant");
    let v = vintage("2026-11");
    let published = grant(spec(
        "fix-10-terms",
        Grantee::Tenant(analyst.clone()),
        &source,
        &[Fetch, Retain, Analyze],
        &[UsePurpose::NonCommercial],
        GrantBasis::PublishedTerms {
            snapshot: classified,
        },
        Revocability::RevocableOnNotice,
    ));
    let request = UseRequest {
        tenant: &analyst,
        source: &source,
        vintage: &v,
        action: Analyze,
        purpose: UsePurpose::NonCommercial,
        at: T1,
        series: None,
        territory: None,
        artifact: ArtifactType::Bytes,
    };
    let grants = [published];
    let same = GrantContext {
        observed_terms: Some(&classified),
        revocations: &[],
    };
    assert!(matches!(
        decide(&grants, &request, &same),
        UseDecision::Permit { .. }
    ));
    let after_change = GrantContext {
        observed_terms: Some(&changed),
        revocations: &[],
    };
    assert_eq!(
        assert_use_refusal(&decide(&grants, &request, &after_change), 514, None),
        UseRefusal::TermsSuspended {
            tenant: analyst.clone(),
            source: source.clone(),
            action: Analyze,
            observed: changed,
            suspended: vec![gid("fix-10-terms")],
        }
    );
    // An act the suspended grant never covered is still use_action_not_granted, not 514.
    let fit = UseRequest {
        action: UseAction::Fit,
        ..request
    };
    assert_use_refusal(
        &decide(&grants, &fit, &after_change),
        508,
        Some("use_action_not_granted"),
    );
}

#[test]
fn terms_changed_surviving_grants_honest() {
    let source = src("SRC:FIX-16");
    let classified = Digest32::of_content(b"fixture terms page, as classified");
    let changed = Digest32::of_content(b"fixture terms page, footer edited");
    let v = vintage("2026-11");
    let contract_holder = tenant("contract-tenant");
    let consent_holder = tenant("consent-tenant");
    let licensee = tenant("licensee-tenant");
    let contract = grant(spec(
        "fix-16-contract",
        Grantee::Tenant(contract_holder.clone()),
        &source,
        &[Analyze],
        &[UsePurpose::Commercial],
        GrantBasis::Contract(Digest32::of_content(b"fixture contract")),
        Revocability::RevocableOnNotice,
    ));
    let consent = grant(spec(
        "fix-16-consent",
        Grantee::Tenant(consent_holder.clone()),
        &source,
        &[UseAction::Fit],
        &[UsePurpose::Commercial],
        GrantBasis::WrittenConsent(Digest32::of_content(b"fixture consent letter")),
        Revocability::RevocableOnNotice,
    ));
    // A footer change never revokes an irrevocable grant resting on the published terms.
    let irrevocable = grant(spec(
        "fix-16-cc-by",
        Grantee::Tenant(licensee.clone()),
        &source,
        &[Analyze],
        &[UsePurpose::Commercial],
        GrantBasis::PublishedTerms {
            snapshot: classified,
        },
        Revocability::Irrevocable,
    ));
    let grants = [contract, consent, irrevocable];
    let act = |who: &TenantId, action: UseAction, at: UtcInstant, context: &GrantContext<'_>| {
        decide(
            &grants,
            &UseRequest {
                tenant: who,
                source: &source,
                vintage: &v,
                action,
                purpose: UsePurpose::Commercial,
                at,
                series: None,
                territory: None,
                artifact: ArtifactType::Bytes,
            },
            context,
        )
    };
    let after_change = GrantContext {
        observed_terms: Some(&changed),
        revocations: &[],
    };
    assert_eq!(
        permitted_by(&act(&contract_holder, Analyze, T1, &after_change)),
        &gid("fix-16-contract")
    );
    assert_eq!(
        permitted_by(&act(&consent_holder, UseAction::Fit, T1, &after_change)),
        &gid("fix-16-consent")
    );
    assert_eq!(
        permitted_by(&act(&licensee, Analyze, T1, &after_change)),
        &gid("fix-16-cc-by")
    );
    // A planted revocation with a recorded legal basis suspends the contract from its effective instant.
    let revocations = [Revocation {
        grant: gid("fix-16-contract"),
        basis: Digest32::of_content(b"fixture termination notice"),
        effective: T1,
    }];
    let revoked = GrantContext {
        observed_terms: Some(&changed),
        revocations: &revocations,
    };
    assert_eq!(
        permitted_by(&act(&contract_holder, Analyze, T0, &revoked)),
        &gid("fix-16-contract")
    );
    assert_use_refusal(
        &act(&contract_holder, Analyze, T2, &revoked),
        508,
        Some("use_grant_missing"),
    );
    // The revocation touches only that grant.
    assert_eq!(
        permitted_by(&act(&consent_holder, UseAction::Fit, T2, &revoked)),
        &gid("fix-16-consent")
    );
}
