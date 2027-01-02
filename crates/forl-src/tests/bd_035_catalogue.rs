//! BD-035's source catalogue: `registries/sources.toml` loaded through forl-store into `SourceCatalogRow`s.
//!
//! The expected numbers are transcribed from the plan, not computed from the file: Appendix I's per-family count
//! table, its `tu` split and B-tier lists, its verification totals, and §49.2's OPEN-WDG-08 list of unverified P1 rows.
//! The planted fixtures (`tests/fixtures/bd_035/`, written by its `make_fixtures.py`) each break one rule.

use forl_src::{
    ArtifactScope, ArtifactType, CATALOGUE_TIERS, CatalogueError, Consumer, DerivationKind,
    GrantBasis, GrantContext, GrantSpec, Grantee, KeyRef, Lane, LicenceId, LicenceObligation,
    LicenceTier, NoticeId, OwnerId, Priority, RIGHT_CODES, RedistributionRight, Revocability,
    RightsOps, RightsRefusal, SourceCatalog, SourceFamily, SourceHealth, StatuteRef, Territories,
    UseAction, UseDecision, UseGrant, UseGrantId, UsePurpose, UseRefusal, UseRequest,
    VerificationMethod, use_decision,
};
use forl_store::{Milestone, installed_phase, source_tokens as registry};
use forl_types::{
    Digest32, LicenceObligationId, RightsLabel, SourceId, TenantId, UtcInstant, VintageId,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn live() -> SourceCatalog {
    let dir = repo().join("registries");
    let installed = installed_phase(&dir).expect("milestones.toml");
    SourceCatalog::load(&dir, installed).unwrap_or_else(|e| panic!("{e}"))
}

fn fixture(case: &str) -> Result<SourceCatalog, CatalogueError> {
    SourceCatalog::load(
        &repo().join("tests/fixtures/bd_035").join(case),
        Milestone::Wk0,
    )
}

fn src(id: &str) -> SourceId {
    SourceId::parse(id).unwrap_or_else(|e| panic!("{id}: {e}"))
}

fn ids(
    catalogue: &SourceCatalog,
    keep: impl Fn(&forl_src::SourceCatalogRow) -> bool,
) -> Vec<String> {
    catalogue
        .iter()
        .filter(|row| keep(row))
        .map(|row| row.source_id.to_string())
        .collect()
}

#[test]
fn a_request_for_another_catalogue_refuses_915() {
    let catalogue = live();
    assert_eq!(catalogue.require(catalogue.content()), Ok(()));
    let other = Digest32::of_content(b"another sources.toml");
    let changed = catalogue.require(other).unwrap_err();
    let refusal = changed.to_refusal().unwrap();
    assert_eq!((refusal.code().value(), refusal.exit().value()), (915, 6));
    assert_eq!(refusal.raised_by(), "forl-src");
    assert!(refusal.what().contains(&other.to_string()));
}

#[test]
fn the_live_catalogue_has_242_d10v2_rows() {
    let catalogue = live();
    assert_eq!(catalogue.len(), 242);
    assert_eq!(catalogue.classifier(), "D10-v2");
    let bytes = std::fs::read(repo().join("registries/sources.toml")).expect("sources.toml");
    assert_eq!(catalogue.content(), Digest32::of_content(&bytes));
    // Every row's CSV columns came across: twenty of them, none empty.
    for row in catalogue.iter() {
        assert_eq!(row.csv.len(), 20, "{}", row.source_id);
        assert!(
            row.csv.iter().all(|(_, v)| !v.trim().is_empty()),
            "{}",
            row.source_id
        );
        assert!(
            row.source_id
                .as_str()
                .starts_with(&format!("SRC:{}-", row.family.prefix()))
        );
    }
}

/// Appendix I, "Counts (CSV for verification and priority; D10-v2 for rights)": rows, P0, verified (non-·U), A, B-at,
/// B-sa, C, REF, no data.
const APPENDIX_I_COUNTS: [(SourceFamily, [usize; 9]); 8] = [
    (SourceFamily::Eia, [30, 8, 30, 27, 0, 0, 3, 0, 0]),
    (SourceFamily::FedOther, [42, 2, 37, 40, 0, 0, 2, 0, 0]),
    (SourceFamily::Epa, [35, 8, 34, 34, 0, 0, 1, 0, 0]),
    (
        SourceFamily::StateOrDistrict,
        [45, 4, 29, 0, 0, 0, 45, 0, 0],
    ),
    (SourceFamily::Canada, [47, 8, 45, 28, 3, 0, 16, 0, 0]),
    (SourceFamily::Assay, [15, 4, 15, 4, 1, 0, 5, 1, 4]),
    (SourceFamily::Intl, [10, 0, 10, 0, 0, 0, 10, 0, 0]),
    (SourceFamily::Geo, [18, 2, 14, 9, 1, 1, 6, 0, 1]),
];

#[test]
fn appendix_i_counts_are_reproduced() {
    let catalogue = live();
    let tier = |t: LicenceTier| move |row: &forl_src::SourceCatalogRow| row.tier == Some(t);
    let mut total = [0usize; 9];
    for (family, expected) in APPENDIX_I_COUNTS {
        let rows: Vec<_> = catalogue.iter().filter(|r| r.family == family).collect();
        let count =
            |f: &dyn Fn(&forl_src::SourceCatalogRow) -> bool| rows.iter().filter(|r| f(r)).count();
        let got = [
            rows.len(),
            count(&|r| r.priority == Priority::P0),
            count(&|r| !r.verification.is_unverified()),
            count(&tier(LicenceTier::TierA)),
            count(&tier(LicenceTier::TierBAttribution)),
            count(&tier(LicenceTier::TierBShareAlike)),
            count(&tier(LicenceTier::TierCInternalCalibrationOnly)),
            count(&tier(LicenceTier::ReferenceOnlyNoDerivedFit)),
            count(&|r| r.tier.is_none()),
        ];
        assert_eq!(got, expected, "{family:?}");
        for (t, g) in total.iter_mut().zip(got) {
            *t += g;
        }
    }
    assert_eq!(total, [242, 36, 214, 142, 5, 1, 88, 1, 5], "the Total row");
    assert_eq!(
        ids(&catalogue, tier(LicenceTier::TierBAttribution)),
        [
            "SRC:ASY-15",
            "SRC:CA-19",
            "SRC:CA-40",
            "SRC:CA-41",
            "SRC:GEO-05"
        ]
    );
    assert_eq!(
        ids(&catalogue, tier(LicenceTier::TierBShareAlike)),
        ["SRC:GEO-04"]
    );
}

#[test]
fn the_72_tu_rows_split_as_appendix_i_states() {
    let catalogue = live();
    let tu: Vec<_> = catalogue.iter().filter(|r| r.terms_unverified()).collect();
    assert_eq!(tu.len(), 72);
    let c: Vec<_> = tu
        .iter()
        .filter(|r| r.tier == Some(LicenceTier::TierCInternalCalibrationOnly))
        .collect();
    assert_eq!(c.len(), 63);
    assert_eq!(
        c.iter()
            .filter(|r| r.family == SourceFamily::StateOrDistrict)
            .count(),
        45
    );
    let a: BTreeSet<String> = tu
        .iter()
        .filter(|r| r.tier == Some(LicenceTier::TierA))
        .map(|r| r.source_id.to_string())
        .collect();
    let expected: BTreeSet<String> = [
        "SRC:EIA-25",
        "SRC:FED-06",
        "SRC:CA-37",
        "SRC:ASY-09",
        "SRC:ASY-12",
        "SRC:GEO-01",
        "SRC:GEO-02",
    ]
    .map(str::to_owned)
    .into();
    assert_eq!(a, expected);
    let rest: Vec<String> = tu
        .iter()
        .filter(|r| {
            !matches!(
                r.tier,
                Some(LicenceTier::TierA | LicenceTier::TierCInternalCalibrationOnly)
            )
        })
        .map(|r| r.source_id.to_string())
        .collect();
    assert_eq!(rest, ["SRC:GEO-05", "SRC:GEO-16"]);
    assert_eq!(
        catalogue.row(&src("SRC:GEO-05")).unwrap().tier,
        Some(LicenceTier::TierBAttribution)
    );
    assert_eq!(catalogue.row(&src("SRC:GEO-16")).unwrap().tier, None);
}

#[test]
fn verification_stamps_are_carried() {
    let catalogue = live();
    let method = |m: VerificationMethod| {
        catalogue
            .iter()
            .filter(|r| r.verification.method == m)
            .count()
    };
    // Appendix I: 78 API, 112 PAGE, 24 SNIP + 15 SNIP·U, 13 MEM·U.
    assert_eq!(method(VerificationMethod::ApiCall), 78);
    assert_eq!(method(VerificationMethod::FetchedPage), 112);
    assert_eq!(method(VerificationMethod::SearchSnippet), 39);
    assert_eq!(method(VerificationMethod::MemoryUnverified), 13);
    let snip_u = catalogue
        .iter()
        .filter(|r| {
            r.verification.method == VerificationMethod::SearchSnippet
                && r.verification.is_unverified()
        })
        .count();
    assert_eq!(snip_u, 15);
    // §49.2, OPEN-WDG-08: the 11 unverified P1 rows that stay out of M0 ingest until live-verified.
    for id in [
        "SRC:FED-16",
        "SRC:FED-39",
        "SRC:FED-41",
        "SRC:ST-06",
        "SRC:ST-07",
        "SRC:ST-20",
        "SRC:ST-22",
        "SRC:ST-24",
        "SRC:ST-33",
        "SRC:ST-37",
        "SRC:GEO-20",
    ] {
        let row = catalogue.row(&src(id)).unwrap();
        assert!(row.verification.is_unverified(), "{id}");
        assert_eq!(row.priority, Priority::P1, "{id}");
    }
    // A verified row keeps its date.
    let eia01 = catalogue.row(&src("SRC:EIA-01")).unwrap();
    assert_eq!(
        eia01.verification.verified_on.as_deref(),
        Some("2026-11-27")
    );
    assert_eq!(eia01.health, SourceHealth::Active);
}

#[test]
fn catalogue_rights_route_lanes_and_refuse() {
    let catalogue = live();
    let rights = |id: &str| catalogue.row(&src(id)).unwrap().rights().unwrap();

    // EIA-01: A/RA {at,k}, publishable.
    let eia01 = rights("SRC:EIA-01");
    assert_eq!(
        eia01.redistribution,
        RedistributionRight::RedistributableWithAttribution
    );
    assert_eq!(eia01.lane(), Lane::PubA);
    // EIA-25: A with tu stays internal and keeps its tier (§49.8 (g)).
    let eia25 = rights("SRC:EIA-25");
    assert_eq!(eia25.tier, LicenceTier::TierA);
    assert_eq!(eia25.lane(), Lane::CalC);
    // GEO-04: B-sa {at, sa} under ODbL 1.0.
    let geo04 = rights("SRC:GEO-04");
    assert_eq!(geo04.lane(), Lane::PubB);
    assert!(
        geo04
            .label()
            .licences
            .iter()
            .any(|l| l.as_str() == "sa:ODbL-1.0")
    );
    // ASY-04: REF {cp, nd}, never fitted (509).
    let asy04 = rights("SRC:ASY-04").label();
    match RightsLabel::derive(DerivationKind::Fit, &[&asy04]) {
        Err(RightsRefusal::FitOnNoFit { sources, .. }) => {
            assert!(sources.contains(&src("SRC:ASY-04")));
        }
        other => panic!("ASY-04 fit: {other:?}"),
    }
    // A TIER-C state row never enters a pack (508).
    let st01 = rights("SRC:ST-01");
    assert_eq!(st01.tier, LicenceTier::TierCInternalCalibrationOnly);
    let refusal = RightsLabel::derive(DerivationKind::Pack, &[&st01.label()]).unwrap_err();
    assert_eq!(refusal.code(), 508, "{refusal}");
    // A no-data row has no rights to route.
    assert!(
        catalogue
            .row(&src("SRC:ASY-05"))
            .unwrap()
            .rights()
            .is_none()
    );
    // Each row's obligations resolved into records; EIA-01's attribution names EIA-01.
    assert!(
        catalogue
            .row(&src("SRC:EIA-01"))
            .unwrap()
            .obligations
            .iter()
            .any(|o| matches!(o, LicenceObligation::Attribution(n) if n.as_str() == "SRC:EIA-01"))
    );
}

#[test]
fn uncatalogued_fetch_508() {
    let catalogue = live();
    let refusal = catalogue.row(&src("SRC:EIA-99")).unwrap_err();
    assert_eq!(refusal.code(), 508);
    let registered = refusal.to_refusal().expect("508 is registered");
    assert_eq!(registered.code().value(), 508);
    assert_eq!(registered.exit().value(), 7);
    assert_eq!(registered.raised_by(), "forl-src");
    assert_eq!(registered.subcase(), None);
    assert!(
        registered
            .what()
            .starts_with("UncataloguedSource: SRC:EIA-99"),
        "{}",
        registered.what()
    );
}

#[test]
fn the_honest_fixture_loads_three_rows() {
    let catalogue = fixture("honest").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(catalogue.len(), 3);
    let bytes = std::fs::read(repo().join("tests/fixtures/bd_035/honest/sources.toml")).unwrap();
    assert_eq!(catalogue.content(), Digest32::of_content(&bytes));
    assert!(catalogue.row(&src("SRC:EIA-03")).is_ok());
    assert!(catalogue.row(&src("SRC:EIA-04")).is_err());
}

#[test]
fn rejected_catalogues_relay_forl_registry_902() {
    for (case, needle) in [
        ("planted_unknown_field", "zz_unknown"),
        ("planted_bare_id", "EIA-02"),
        ("planted_schema_v2", "version"),
        ("planted_duplicate_row", "sources/duplicate-row"),
    ] {
        let error = match fixture(case) {
            Err(error @ CatalogueError::Load(_)) => error,
            other => panic!("{case}: {other:?}"),
        };
        let refusal = error.to_refusal().expect("a registered refusal");
        assert_eq!(refusal.code().value(), 902, "{case}");
        assert_eq!(refusal.subcase(), Some("registry_load_rejected"), "{case}");
        assert_eq!(
            refusal.raised_by(),
            "forl-registry",
            "{case}: forl-src never raises 902"
        );
        assert_eq!(refusal.exit().value(), 5, "{case}");
        assert!(
            refusal.what().contains("sources"),
            "{case}: {}",
            refusal.what()
        );
        assert!(
            refusal.what().contains(needle),
            "{case}: {}",
            refusal.what()
        );
    }
}

#[test]
fn a_missing_catalogue_is_forl_store_506() {
    let error = match fixture("missing") {
        Err(error @ CatalogueError::Load(_)) => error,
        other => panic!("missing: {other:?}"),
    };
    let refusal = error.to_refusal().expect("a registered refusal");
    assert_eq!(refusal.code().value(), 506);
    assert_eq!(refusal.raised_by(), "forl-store");
}

#[test]
fn tu_rows_get_the_quarantine_capture_default() {
    let catalogue = live();
    let principal = TenantId::parse("rights-review").unwrap();
    let analyst = TenantId::parse("analysis-tenant").unwrap();
    let from = UtcInstant(1_796_000_000_000_000_000);
    let at = UtcInstant(from.0 + 1);
    let vintage = VintageId::parse("2026-12").unwrap();
    let grants = catalogue
        .quarantine_capture_grants(&principal, from)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(grants.len(), 72, "one default per tu row");
    for grant in &grants {
        let spec = grant.spec();
        assert_eq!(spec.basis, GrantBasis::QuarantineCapture);
        assert_eq!(spec.grantee, Grantee::Tenant(principal.clone()));
        assert_eq!(
            spec.actions.iter().copied().collect::<Vec<_>>(),
            [UseAction::Fetch, UseAction::Retain]
        );
        assert_eq!(grant.id().as_str(), format!("quarantine:{}", spec.source));
        assert!(catalogue.row(&spec.source).unwrap().terms_unverified());
    }
    // BD-375's five P0 rows with unknown terms, transcribed from the plan, are exactly the catalogue's P0 tu rows.
    let p0_tu: BTreeSet<&str> = catalogue
        .iter()
        .filter(|r| r.priority == Priority::P0 && r.terms_unverified())
        .map(|r| r.source_id.as_str())
        .collect();
    let bd_375 = [
        "SRC:ASY-12",
        "SRC:ST-01",
        "SRC:ST-02",
        "SRC:ST-11",
        "SRC:ST-25",
    ];
    assert_eq!(p0_tu, BTreeSet::from(bd_375));
    let decide = |who: &TenantId, source: &SourceId, action| {
        use_decision(
            &grants,
            who,
            source,
            &vintage,
            action,
            UsePurpose::Research,
            at,
        )
    };
    for id in bd_375 {
        let source = src(id);
        // The rights-review principal may fetch and retain the bytes into quarantine...
        for action in [UseAction::Fetch, UseAction::Retain] {
            match decide(&principal, &source, action) {
                UseDecision::Permit { grant, .. } => {
                    assert_eq!(grant.as_str(), format!("quarantine:{id}"));
                }
                UseDecision::Refuse(refusal) => panic!("{id} {action:?}: {refusal}"),
            }
        }
        // ...but not analyse them (508 use_action_not_granted), and an analysis tenant has no grant at all (508
        // use_grant_missing): both P3-L4 cases.
        for (who, action, subcase) in [
            (&principal, UseAction::Analyze, "use_action_not_granted"),
            (&principal, UseAction::Fit, "use_action_not_granted"),
            (&analyst, UseAction::Fetch, "use_grant_missing"),
            (&analyst, UseAction::Analyze, "use_grant_missing"),
        ] {
            let UseDecision::Refuse(refusal) = decide(who, &source, action) else {
                panic!("{id}: {who} {action:?} must refuse");
            };
            let registered = refusal.to_refusal().expect("a registered refusal");
            assert_eq!(registered.code().value(), 508, "{id}");
            assert_eq!(registered.subcase(), Some(subcase), "{id} {action:?}");
        }
    }
    // A row with known terms gets no default: even the principal's fetch needs an affirmative grant.
    let known = src("SRC:EIA-01");
    assert!(!catalogue.row(&known).unwrap().terms_unverified());
    assert!(matches!(
        decide(&principal, &known, UseAction::Fetch),
        UseDecision::Refuse(UseRefusal::GrantMissing { .. })
    ));
}

/// The row says whether its terms are verified, and no grant does (§49.3 use rule 2).
#[test]
fn a_grant_does_not_verify_the_terms_of_a_row() {
    let catalogue = live();
    let [reviewer, analyst] =
        ["rights-review", "analysis-tenant"].map(|name| TenantId::parse(name).unwrap());
    let (from, vintage) = (UtcInstant(1_000), VintageId::parse("2026-12").unwrap());
    let (unknown, known) = (src("SRC:ST-01"), src("SRC:EIA-01"));
    // Somebody wrote a contract for each of them, and a quarantine capture also for the row that needs none.
    let mut grants = catalogue
        .quarantine_capture_grants(&reviewer, from)
        .unwrap();
    for source in [&unknown, &known] {
        let written = UseGrant::new(GrantSpec {
            id: UseGrantId::parse(&format!("written:{source}")).unwrap(),
            grantee: Grantee::Tenant(analyst.clone()),
            source: source.clone(),
            scope: ArtifactScope::whole_source(ArtifactType::Bytes),
            actions: UseAction::ALL.into_iter().collect(),
            purposes: UsePurpose::ALL.into_iter().collect(),
            valid_from: from,
            valid_until: None,
            territory: Territories::Any,
            conditions: BTreeSet::new(),
            basis: GrantBasis::Contract(Digest32::of_content(b"a contract")),
            evidence: Vec::new(),
            revocability: Revocability::Irrevocable,
        });
        grants.push(written.unwrap());
    }
    let left = UseGrantId::parse("quarantine:SRC:EIA-01").unwrap();
    let left = UseGrant::quarantine_capture(left, reviewer.clone(), known.clone(), from);
    grants.push(left.unwrap());

    // The grant that permits, or the subcase of the refusal.
    let asked = |tenant: &TenantId, source: &SourceId, action: UseAction| {
        let request = UseRequest {
            tenant,
            source,
            vintage: &vintage,
            action,
            purpose: UsePurpose::Research,
            at: from,
            series: None,
            territory: None,
            artifact: ArtifactType::Bytes,
        };
        match catalogue.decide(&grants, &request, &GrantContext::default())? {
            UseDecision::Permit { grant, .. } => Ok(grant.to_string()),
            UseDecision::Refuse(refusal) => Ok(refusal.subcase().unwrap().to_owned()),
        }
    };
    for action in UseAction::ALL {
        let captures = matches!(action, UseAction::Fetch | UseAction::Retain);
        for (who, source, wanted) in [
            (&analyst, &unknown, "use_grant_missing"),
            (
                &reviewer,
                &unknown,
                if captures {
                    "quarantine:SRC:ST-01"
                } else {
                    "use_action_not_granted"
                },
            ),
            (&analyst, &known, "written:SRC:EIA-01"),
            (&reviewer, &known, "use_grant_missing"),
        ] {
            let said: Result<String, RightsRefusal> = asked(who, source, action);
            assert_eq!(said.unwrap(), wanted, "{who} {source} {action:?}");
        }
    }
    let nowhere = src("SRC:EIA-99");
    let error = asked(&analyst, &nowhere, UseAction::Fetch).unwrap_err();
    assert_eq!(error, RightsRefusal::UncataloguedSource { source: nowhere });
}

/// One obligation of every variant. The match has no wildcard arm, so a new variant does not compile here until it
/// is given an index, and the index check then fails until a sample of it is in the list.
fn one_of_each_obligation() -> Vec<LicenceObligation> {
    let all = vec![
        LicenceObligation::Attribution(NoticeId::parse("SRC:EIA-01").unwrap()),
        LicenceObligation::ShareAlike(LicenceId::parse("CC-BY-NC-SA-4.0-IGO").unwrap()),
        LicenceObligation::NonCommercial,
        LicenceObligation::NoRawRedistribution,
        LicenceObligation::NoDerivedRedistribution,
        LicenceObligation::NoFit,
        LicenceObligation::ThirdPartyValues(OwnerId::parse("SRC:EIA-15").unwrap()),
        LicenceObligation::CopyrightNoOpenLicence,
        LicenceObligation::TermsUnverified,
        LicenceObligation::StatutoryAccessLimit(StatuteRef::parse("SRC:EPA-31").unwrap()),
        LicenceObligation::KeyRequired(KeyRef::parse("SRC:EIA-01").unwrap()),
    ];
    let index = |o: &LicenceObligation| match o {
        LicenceObligation::Attribution(_) => 0,
        LicenceObligation::ShareAlike(_) => 1,
        LicenceObligation::NonCommercial => 2,
        LicenceObligation::NoRawRedistribution => 3,
        LicenceObligation::NoDerivedRedistribution => 4,
        LicenceObligation::NoFit => 5,
        LicenceObligation::ThirdPartyValues(_) => 6,
        LicenceObligation::CopyrightNoOpenLicence => 7,
        LicenceObligation::TermsUnverified => 8,
        LicenceObligation::StatutoryAccessLimit(_) => 9,
        LicenceObligation::KeyRequired(_) => 10,
    };
    let covered: BTreeSet<usize> = all.iter().map(index).collect();
    assert_eq!(covered, (0..=10).collect(), "one sample per variant");
    all
}

#[test]
fn sources_parser_token_parity() {
    // P3 C02: the tokens forl-registry's `sources` parser accepts are the ones forl-src's decode maps, so a token added
    // to one side only fails here. Sets, because neither side's order means anything.
    fn set<'a>(tokens: impl IntoIterator<Item = &'a str>) -> BTreeSet<&'a str> {
        tokens.into_iter().collect()
    }
    let tiers = set(CATALOGUE_TIERS.iter().map(|t| t.code()).chain(["none"]));
    assert_eq!(
        tiers,
        set(registry::TIERS),
        "tiers (Appendix I's `none` is no tier)"
    );
    assert!(
        !CATALOGUE_TIERS.contains(&LicenceTier::TierD),
        "TierD is a tenant's, never a catalogue row's"
    );
    assert_eq!(
        set(RIGHT_CODES.map(|(code, _)| code)),
        set(registry::RIGHTS)
    );
    let rights: BTreeSet<RedistributionRight> = RIGHT_CODES.map(|(_, right)| right).into();
    assert_eq!(rights.len(), RIGHT_CODES.len(), "one right per code");
    assert!(!rights.contains(&RedistributionRight::PrivateNoEgress));

    let families: BTreeSet<(&str, &str)> = SourceFamily::ALL.map(|f| (f.name(), f.prefix())).into();
    assert_eq!(
        families,
        BTreeSet::from(registry::FAMILIES),
        "families and their id prefixes"
    );
    assert_eq!(
        set(SourceHealth::ALL.map(|h| h.name())),
        set(registry::HEALTH)
    );
    assert_eq!(
        set(VerificationMethod::ALL.map(|m| m.name())),
        set(registry::METHODS)
    );
    assert_eq!(
        set(Consumer::ALL.map(|c| c.code())),
        set(registry::CONSUMERS)
    );

    // Obligation ids: every variant's id is one the registry accepts, under the code list its payload puts it in ...
    let mut codes = BTreeSet::new();
    for obligation in one_of_each_obligation() {
        let id = obligation.id();
        assert!(registry::obligation_id_ok(id.as_str()), "{id}");
        let list = if id.as_str().contains(':') {
            registry::PAYLOAD_CODES.as_slice()
        } else {
            registry::BARE_CODES.as_slice()
        };
        assert!(list.contains(&obligation.code()), "{id}");
        codes.insert(obligation.code());
    }
    let registry_codes = set(registry::PAYLOAD_CODES
        .into_iter()
        .chain(registry::BARE_CODES));
    assert_eq!(codes, registry_codes);
    // ... and the two grammars agree on every probe: each code bare, with a token payload, with an empty or non-token
    // payload, and codes neither side knows.
    let mut probes = 0;
    for code in registry_codes
        .iter()
        .copied()
        .chain(["zz", "AT", "", "at ", "tu2"])
    {
        for payload in [
            None,
            Some("SRC:EIA-01"),
            Some("CC-BY-NC-SA-4.0-IGO"),
            Some(""),
            Some("-x"),
            Some("x-"),
            Some("a b"),
            Some("x/y"),
        ] {
            let probe = match payload {
                None => code.to_owned(),
                Some(payload) => format!("{code}:{payload}"),
            };
            let decodes = LicenceObligationId::parse(&probe)
                .is_ok_and(|id| LicenceObligation::resolve(&id).is_ok());
            assert_eq!(decodes, registry::obligation_id_ok(&probe), "{probe:?}");
            probes += 1;
        }
    }
    assert_eq!(probes, 16 * 8);
}
