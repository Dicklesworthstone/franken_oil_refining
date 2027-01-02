//! End-to-end archived-table reads. All publisher bytes, release evidence and
//! grants below are synthetic fixtures, not a qualified public-data corpus.

use forl_claim::{EvidenceClass, EvidenceLane, KnowledgeState};
use forl_ingest::{
    Admitted, AnalysisUse, AvailabilityBasis, AvailabilityInterval, CaptureProof, Column,
    ColumnKind, DurableVintageLedger, FetchReceipt, FetchSpec, Fetched, Gatekeeper, IdCharset,
    IdShape, IdWidth, IngestError, IngestVintage, ObservationFields, ObservationQuery,
    ObservationRead, ObservationSpec, ParserId, ReleaseBasis, ReleaseEvidence, SelectionMode,
    StoredPayload, Stores, TableSchema, UseScope, observe,
};
use forl_src::{
    ArtifactScope, ArtifactType, Digest32, GrantBasis, GrantSpec, Grantee, LicenceObligation,
    Revocability, Revocation, SourceCatalog, SourceId, StatuteRef, TenantId, Territories,
    UseAction, UseGrant, UseGrantId, UsePurpose, UtcInstant, VintageId, VintageRange,
};
use forl_store::{Anchor, Body, Entry, Journal, installed_phase};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

const PARSER: ParserId = ParserId {
    name: "query-fixture",
    version: "1",
};
const PARSER_V2: ParserId = ParserId {
    name: "query-fixture",
    version: "2",
};
const OTHER_TABLE: ParserId = ParserId {
    name: "query-fixture-stocks",
    version: "1",
};
const PARSERS: &[ParserId] = &[PARSER, PARSER_V2, OTHER_TABLE];
const OLD: &[u8] = b"ID,VALUE\n000002,100\n000001,\n";
const CORRECTED: &[u8] = b"ID,VALUE\n000002,80\n000001,\n";

fn digest(bytes: &[u8]) -> Digest32 {
    Digest32::of_content(bytes)
}
fn source() -> SourceId {
    SourceId::parse("SRC:EIA-01").unwrap()
}
fn tenant() -> TenantId {
    TenantId::parse("query-reader").unwrap()
}
fn vintage(id: &str) -> VintageId {
    VintageId::parse(id).unwrap()
}
fn terms() -> Digest32 {
    digest(b"synthetic fixture terms")
}
fn code(error: &IngestError) -> u16 {
    error.to_refusal().unwrap().unwrap().code().value()
}
fn scratch(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    loop {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "observation-query-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        match fs::create_dir_all(path.parent().unwrap()).and_then(|()| fs::create_dir(&path)) {
            Ok(()) => return path,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("{error}"),
        }
    }
}

fn schema(parser: ParserId) -> TableSchema {
    TableSchema {
        parser,
        columns: vec![
            Column {
                name: "ID",
                kind: ColumnKind::Id(IdShape {
                    kind: "fixture_subject",
                    charset: IdCharset::Digits,
                    width: IdWidth::Exact(6),
                }),
                required: true,
            },
            Column {
                name: "VALUE",
                kind: ColumnKind::Text,
                required: true,
            },
            Column {
                name: "OPTIONAL",
                kind: ColumnKind::Text,
                required: false,
            },
        ],
    }
}

fn grant(id: &str, actions: &[UseAction], conditions: &[LicenceObligation]) -> UseGrant {
    UseGrant::new(GrantSpec {
        id: UseGrantId::parse(id).unwrap(),
        grantee: Grantee::EveryTenant,
        source: source(),
        scope: ArtifactScope::whole_source(ArtifactType::Bytes),
        actions: actions.iter().copied().collect(),
        purposes: UsePurpose::ALL.into_iter().collect(),
        valid_from: UtcInstant(0),
        valid_until: None,
        territory: Territories::Any,
        conditions: conditions.iter().map(LicenceObligation::id).collect(),
        basis: GrantBasis::PublicDomain(StatuteRef::parse("17-usc-105").unwrap()),
        evidence: Vec::new(),
        revocability: Revocability::Irrevocable,
    })
    .unwrap()
}

struct QueryFixture {
    schema: TableSchema,
    source: SourceId,
    tenant: TenantId,
    terms: Digest32,
}
impl QueryFixture {
    fn new() -> Self {
        Self {
            schema: schema(PARSER),
            source: source(),
            tenant: tenant(),
            terms: terms(),
        }
    }
    fn query(&self, decision: i64, recorded: i64) -> ObservationQuery<'_> {
        ObservationQuery {
            source: &self.source,
            decision_at: UtcInstant(decision),
            recorded_through: UtcInstant(recorded),
            mode: SelectionMode::PubliclyAvailableAtTime,
            analyze: AnalysisUse {
                tenant: &self.tenant,
                purpose: UsePurpose::Research,
                at: UtcInstant(1_000),
                series: None,
                territory: None,
                observed_terms: &self.terms,
            },
            schema: &self.schema,
            fields: ObservationFields {
                subject: "ID",
                keys: &["VALUE", "OPTIONAL"],
                lane: EvidenceLane::PublicObserved,
                event_class: None,
                evidence: EvidenceClass::Assertion,
                estimated: true,
            },
        }
    }
}

struct Capture<'a> {
    id: &'a str,
    bytes: &'a [u8],
    fetched: i64,
    available: i64,
    recorded: i64,
    previous: Option<&'a str>,
    parser: ParserId,
}
fn capture<'a>(id: &'a str, bytes: &'a [u8], fetched: i64, available: i64) -> Capture<'a> {
    Capture {
        id,
        bytes,
        fetched,
        available,
        recorded: fetched + 2,
        previous: None,
        parser: PARSER,
    }
}

struct Harness {
    root: PathBuf,
    journal: Journal,
    quarantine: Journal,
    catalogue: SourceCatalog,
    grants: Vec<UseGrant>,
    ledger: DurableVintageLedger,
}
impl Harness {
    fn new(label: &str) -> Self {
        let root = scratch(label);
        let mut journal = Journal::create(&root).unwrap();
        let head = journal.head();
        let ledger = DurableVintageLedger::rebuild(&mut journal, head, PARSERS).unwrap();
        let registries = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
        Self {
            root,
            journal,
            quarantine: Journal::create(&scratch("quarantine")).unwrap(),
            catalogue: SourceCatalog::load(&registries, installed_phase(&registries).unwrap())
                .unwrap(),
            grants: vec![grant(
                "query-public-fixture",
                &[UseAction::Fetch, UseAction::Retain, UseAction::Analyze],
                &[],
            )],
            ledger,
        }
    }

    fn admit(&mut self, id: &str, bytes: &[u8], fetched: i64) -> (StoredPayload, FetchReceipt) {
        let receipt = FetchReceipt::new(
            FetchSpec {
                source: source(),
                route: "https://example.invalid/fixture.csv".into(),
                fetched_utc: UtcInstant(fetched),
                http_status: 200,
                mirror: None,
                key_ref: None,
                terms_snapshot: terms(),
            },
            bytes,
        );
        let (source, vintage, tenant) = (source(), vintage(id), tenant());
        let scope = UseScope {
            tenant: &tenant,
            source: &source,
            vintage: &vintage,
            purpose: UsePurpose::Research,
            at: UtcInstant(fetched + 1),
            series: None,
            territory: None,
        };
        let gate = Gatekeeper {
            catalogue: &self.catalogue,
            grants: &self.grants,
            revocations: &[],
        };
        let permit = gate.authorize_fetch(&scope).unwrap();
        let stored = gate
            .admit(
                permit,
                &scope,
                &Fetched {
                    receipt: &receipt,
                    payload: bytes,
                    classified_terms: Some(&terms()),
                    valid: (UtcInstant(0), UtcInstant(10)),
                },
                &mut Stores {
                    analysis: &mut self.journal,
                    quarantine: &mut self.quarantine,
                },
            )
            .unwrap();
        let Admitted::Stored(stored) = stored else {
            panic!("fixture requires analysis admission");
        };
        (stored, receipt)
    }

    fn capture(&mut self, input: Capture<'_>) -> Anchor {
        let (stored, receipt) = self.admit(input.id, input.bytes, input.fetched);
        let release = ReleaseEvidence::new(
            input.id,
            digest(input.bytes),
            digest(format!("fixture release {}", input.id).as_bytes()),
            (UtcInstant(input.available - 1), UtcInstant(input.available)),
            ReleaseBasis::PublisherTimestamp,
            None,
        )
        .unwrap();
        let mut vintage =
            IngestVintage::observed(vintage(input.id), &receipt, &release, input.parser).unwrap();
        if let Some(previous) = input.previous {
            vintage = vintage.superseding(crate::vintage(previous));
        }
        let head = self.journal.head();
        self.ledger
            .append(
                &mut self.journal,
                head,
                &stored,
                CaptureProof {
                    vintage: &vintage,
                    receipt: &receipt,
                    release: Some(&release),
                },
                UtcInstant(input.recorded),
                PARSERS,
            )
            .unwrap()
            .anchor
    }

    fn read(&mut self, decision: i64, recorded: i64) -> Result<ObservationRead, IngestError> {
        let fixture = QueryFixture::new();
        self.read_with(
            &fixture.query(decision, recorded),
            &self.grants.clone(),
            &[],
        )
    }

    fn read_with(
        &mut self,
        query: &ObservationQuery<'_>,
        grants: &[UseGrant],
        revocations: &[Revocation],
    ) -> Result<ObservationRead, IngestError> {
        self.ledger.query_observations(
            &mut self.journal,
            &Gatekeeper {
                catalogue: &self.catalogue,
                grants,
                revocations,
            },
            query,
            |_| Ok((UtcInstant(0), UtcInstant(10))),
        )
    }

    fn reopen(self) -> Self {
        let Self {
            root,
            journal,
            quarantine,
            catalogue,
            grants,
            ledger: before,
        } = self;
        drop(journal);
        let mut journal = Journal::open(&root).unwrap();
        let head = journal.head();
        let ledger = DurableVintageLedger::rebuild(&mut journal, head, PARSERS).unwrap();
        assert_eq!(ledger, before);
        Self {
            root,
            journal,
            quarantine,
            catalogue,
            grants,
            ledger,
        }
    }
}

fn value(read: &ObservationRead) -> &str {
    let observation = read
        .observations()
        .iter()
        .find(|observation| observation.subject.as_str() == "000002")
        .unwrap();
    let KnowledgeState::Known { value, estimated } = &observation.value else {
        panic!("known fixture value");
    };
    assert!(*estimated);
    value
}

#[test]
fn reopen_reads_corrections_without_changing_prior_knowledge_or_losing_provenance() {
    let mut h = Harness::new("reopen");
    let first = h.capture(capture("release-v1", OLD, 200, 100));
    let before = h.read(250, 202).unwrap();
    assert_eq!(value(&before), "100");
    let alias = h.capture(capture("republished-v1", OLD, 220, 110));
    let corrected = h.capture(Capture {
        previous: Some("republished-v1"),
        ..capture("release-v2", CORRECTED, 300, 230)
    });
    let mut h = h.reopen();
    let historical = h.read(250, 202).unwrap();
    assert_eq!(historical.observations(), before.observations());
    assert_eq!(historical.support(), before.support());
    assert_eq!(historical.vintage(), before.vintage());
    assert_eq!(historical.rights(), before.rights());
    assert_eq!(historical.context().through(), corrected);
    assert_eq!(historical.context().source(), &source());
    assert_eq!(historical.context().tenant(), &tenant());
    assert_eq!(historical.context().decision_at(), UtcInstant(250));
    assert_eq!(historical.context().recorded_through(), UtcInstant(202));
    assert_eq!(historical.context().analyzed_at(), UtcInstant(1_000));
    assert_eq!(historical.context().observed_terms(), terms());
    let current = h.read(250, 302).unwrap();
    assert_eq!(value(&current), "80");
    assert_eq!(current.vintage().vintage(), &vintage("release-v2"));
    assert_eq!(current.vintage().supersedes(), Some(&vintage("release-v1")));
    assert_eq!(
        current
            .support()
            .iter()
            .map(|item| item.capture().anchor)
            .collect::<Vec<_>>(),
        [first, alias, corrected],
    );
    assert_eq!(
        current
            .support()
            .last()
            .unwrap()
            .capture()
            .vintage
            .supersedes(),
        Some(&vintage("republished-v1")),
    );
    for proof in current.support() {
        assert_eq!(proof.grant(), h.grants[0].id());
        assert_eq!(proof.capture().vintage.parser(), PARSER);
        assert_eq!(proof.capture().receipt.spec().terms_snapshot, terms());
        assert!(proof.capture().release.is_some());
        assert!(proof.capture().admission.seq < proof.capture().anchor.seq);
    }
    assert_eq!(current.observations().len(), 2); // absent OPTIONAL emits nothing
    assert_eq!(current.observations()[0].subject.as_str(), "000001");
    assert_eq!(current.observations()[0].value, KnowledgeState::Unknown);
    for observation in current.observations() {
        assert_eq!(observation.stamp.recorded(), UtcInstant(302));
        assert_eq!(observation.stamp.available(), UtcInstant(230));
        assert_eq!(&observation.rights, current.rights());
        assert_eq!(observation.evidence, EvidenceClass::Assertion);
        assert!(observation.gate_eligible); // observed bytes, not domain qualification
    }
    assert_eq!(value(&h.read(229, 302).unwrap()), "100");
    assert_eq!(code(&h.read(99, 302).unwrap_err()), 510);
}

#[test]
fn folded_aliases_need_their_actual_grants_and_never_shed_retained_rights() {
    let mut h = Harness::new("alias-rights");
    h.grants = vec![grant(
        "retain-original",
        &[UseAction::Fetch, UseAction::Retain],
        &[LicenceObligation::NoRawRedistribution],
    )];
    h.capture(capture("original", OLD, 200, 100));
    h.grants = vec![grant(
        "retain-alias",
        &[UseAction::Fetch, UseAction::Retain],
        &[LicenceObligation::NoDerivedRedistribution],
    )];
    h.capture(capture("alias", OLD, 300, 100));
    let fixture = QueryFixture::new();
    let mut original = grant("analyze-original", &[UseAction::Analyze], &[])
        .spec()
        .clone();
    original.scope.vintages = VintageRange::Listed(BTreeSet::from([vintage("original")]));
    let original = UseGrant::new(original).unwrap();
    let historical = h
        .read_with(
            &fixture.query(150, 202),
            std::slice::from_ref(&original),
            &[],
        )
        .unwrap();
    assert_eq!(historical.support().len(), 1);
    assert!(
        historical
            .rights()
            .licences
            .contains(&LicenceObligation::NoRawRedistribution.id())
    );
    assert!(
        !historical
            .rights()
            .licences
            .contains(&LicenceObligation::NoDerivedRedistribution.id())
    );
    let head = h.journal.head();
    let before = h.ledger.clone();
    assert_eq!(
        code(
            &h.read_with(
                &fixture.query(150, 302),
                std::slice::from_ref(&original),
                &[]
            )
            .unwrap_err()
        ),
        508
    );
    assert_eq!(h.journal.head(), head);
    assert_eq!(h.ledger, before);
    let mut alias = grant(
        "analyze-alias",
        &[UseAction::Analyze],
        &[LicenceObligation::NoFit],
    )
    .spec()
    .clone();
    alias.scope.vintages = VintageRange::Listed(BTreeSet::from([vintage("alias")]));
    let grants = [original, UseGrant::new(alias).unwrap()];
    let read = h.read_with(&fixture.query(150, 302), &grants, &[]).unwrap();
    assert_eq!(read.vintage().vintage(), &vintage("original"));
    assert_eq!(
        read.support()[1].capture().vintage.vintage(),
        &vintage("alias")
    );
    assert_eq!(read.support()[1].grant(), grants[1].id());
    for condition in [
        LicenceObligation::NoRawRedistribution,
        LicenceObligation::NoDerivedRedistribution,
        LicenceObligation::NoFit,
    ] {
        assert!(read.rights().licences.contains(&condition.id()));
    }
    assert!(
        read.observations()
            .iter()
            .all(|row| row.rights == *read.rights())
    );
    assert_eq!(read.observations()[0].stamp.recorded(), UtcInstant(302));
    let earlier = h.read_with(&fixture.query(150, 202), &grants, &[]).unwrap();
    assert_eq!(earlier, historical);
}

#[test]
fn analyze_is_a_separate_action_and_denial_runs_no_family_callback() {
    let mut h = Harness::new("analysis-action");
    h.grants = vec![grant(
        "retain-only",
        &[UseAction::Fetch, UseAction::Retain],
        &[],
    )];
    h.capture(capture("v1", OLD, 200, 100));
    let fixture = QueryFixture::new();
    let calls = std::cell::Cell::new(0);
    let head = h.journal.head();
    let error = h
        .ledger
        .query_observations(
            &mut h.journal,
            &Gatekeeper {
                catalogue: &h.catalogue,
                grants: &h.grants,
                revocations: &[],
            },
            &fixture.query(150, 202),
            |_| {
                calls.set(calls.get() + 1);
                Ok((UtcInstant(0), UtcInstant(10)))
            },
        )
        .unwrap_err();
    assert_eq!(code(&error), 508);
    assert_eq!(calls.get(), 0);
    assert_eq!(h.journal.head(), head);
}

#[test]
fn current_use_time_terms_and_revocation_cannot_be_backdated_by_a_historical_query() {
    let mut h = Harness::new("terms-and-revocation");
    h.capture(capture("v1", OLD, 200, 100));
    let fixture = QueryFixture::new();
    let mut authorized = grant("current-analysis", &[UseAction::Analyze], &[])
        .spec()
        .clone();
    authorized.grantee = Grantee::Tenant(tenant());
    authorized.basis = GrantBasis::PublishedTerms { snapshot: terms() };
    authorized.revocability = Revocability::AtWill;
    let grants = [UseGrant::new(authorized).unwrap()];
    let revoked = [Revocation {
        grant: grants[0].id().clone(),
        basis: digest(b"fixture notice"),
        effective: UtcInstant(800),
    }];
    assert_eq!(
        code(
            &h.read_with(&fixture.query(150, 202), &grants, &revoked)
                .unwrap_err()
        ),
        508
    );
    let mut query = fixture.query(150, 202);
    query.analyze.at = UtcInstant(700);
    let before_revocation = h.read_with(&query, &grants, &revoked).unwrap();
    assert_eq!(before_revocation.context().analyzed_at(), UtcInstant(700));
    assert!(before_revocation.rights().tenants.is_empty());
    assert_eq!(before_revocation.support()[0].grant(), grants[0].id());
    let stranger = TenantId::parse("another-reader").unwrap();
    query.analyze.tenant = &stranger;
    assert_eq!(
        code(&h.read_with(&query, &grants, &revoked).unwrap_err()),
        508
    );
    query.analyze.tenant = &fixture.tenant;
    let changed_terms = digest(b"new terms observed now");
    query.analyze.observed_terms = &changed_terms;
    assert_eq!(code(&h.read_with(&query, &grants, &[]).unwrap_err()), 514);
    query.analyze.observed_terms = &fixture.terms;
    query.analyze.at = UtcInstant(201);
    assert!(matches!(
        h.read_with(&query, &grants, &[]),
        Err(IngestError::Misuse { .. })
    ));
}

#[test]
fn parser_identity_is_bound_even_when_other_versions_accept_identical_bytes() {
    let mut h = Harness::new("parser-identity");
    h.capture(capture("v1", OLD, 200, 100));
    let mut fixture = QueryFixture::new();
    fixture.schema = schema(PARSER_V2);
    assert_eq!(
        code(
            &h.read_with(&fixture.query(150, 202), &h.grants.clone(), &[])
                .unwrap_err()
        ),
        902
    );
    let selected = h
        .ledger
        .as_known_at(
            &source(),
            UtcInstant(150),
            UtcInstant(202),
            SelectionMode::PubliclyAvailableAtTime,
        )
        .unwrap();
    let table = fixture.schema.parse_csv(OLD).unwrap();
    let rights = h.ledger.captures().next().unwrap().rights.clone();
    assert_eq!(
        code(
            &observe(
                &table,
                &selected,
                &ObservationSpec {
                    subject: "ID",
                    keys: &["VALUE"],
                    lane: EvidenceLane::PublicObserved,
                    event_class: None,
                    evidence: EvidenceClass::Assertion,
                    estimated: false,
                    rights: &rights,
                    recorded: UtcInstant(202),
                },
                |_| Ok((UtcInstant(0), UtcInstant(10)))
            )
            .unwrap_err()
        ),
        902
    );
    h.capture(Capture {
        parser: PARSER_V2,
        ..capture("reparsed", OLD, 300, 250)
    });
    assert_eq!(code(&h.read(260, 302).unwrap_err()), 902); // no fallback to v1
    let read = h
        .read_with(&fixture.query(260, 302), &h.grants.clone(), &[])
        .unwrap();
    assert_eq!(read.vintage().parser(), PARSER_V2);
    assert_eq!(read.support().len(), 1);
    assert_eq!(
        read.support()[0].capture().vintage.vintage(),
        &vintage("reparsed")
    );
}

#[test]
fn each_table_of_a_source_has_its_own_releases() {
    let mut h = Harness::new("two-tables");
    h.capture(capture("sales", OLD, 200, 100));
    h.capture(Capture {
        parser: OTHER_TABLE,
        ..capture("stocks", CORRECTED, 300, 250)
    });
    // The other table came out later, and this one is still the last of its own.
    let sales = h.read(260, 302).unwrap();
    assert_eq!(sales.vintage().vintage(), &vintage("sales"));
    assert_eq!(value(&sales), "100");
    let mut fixture = QueryFixture::new();
    fixture.schema = schema(OTHER_TABLE);
    let grants = h.grants.clone();
    let stocks = h.read_with(&fixture.query(260, 302), &grants, &[]).unwrap();
    assert_eq!(stocks.vintage().vintage(), &vintage("stocks"));
    assert_eq!(value(&stocks), "80");
    let none = h.read_with(&fixture.query(150, 302), &grants, &[]);
    assert_eq!(code(&none.unwrap_err()), 510);
}

#[test]
fn correction_ancestry_controls_recording_time_even_when_caller_stamps_are_not_monotone() {
    let mut h = Harness::new("nonmonotone-recording");
    h.capture(Capture {
        recorded: 500,
        ..capture("parent", OLD, 200, 100)
    });
    h.capture(Capture {
        previous: Some("parent"),
        ..capture("child", CORRECTED, 300, 230)
    });
    assert!(h.read(250, 400).is_err()); // the eligible child has no eligible parent
    let read = h.read(250, 500).unwrap();
    assert_eq!(value(&read), "80");
    assert_eq!(read.support().len(), 2);
    assert_eq!(read.observations()[0].stamp.recorded(), UtcInstant(500));
}

#[test]
fn a_later_unrelated_vintage_does_not_contribute_rights_provenance_or_recording_time() {
    let mut h = Harness::new("unrelated");
    h.capture(capture("old", OLD, 200, 100));
    let before = h.read(150, 500).unwrap();
    h.grants = vec![grant(
        "later-retention",
        &[UseAction::Fetch, UseAction::Retain, UseAction::Analyze],
        &[LicenceObligation::NoFit],
    )];
    h.capture(capture("later", CORRECTED, 400, 350));
    let analyze = [grant("read-public", &[UseAction::Analyze], &[])];
    let fixture = QueryFixture::new();
    let read = h
        .read_with(&fixture.query(150, 500), &analyze, &[])
        .unwrap();
    assert_eq!(read.observations(), before.observations());
    assert_eq!(read.support().len(), 1);
    assert_eq!(
        read.support()[0].capture().vintage.vintage(),
        &vintage("old")
    );
    assert!(
        !read
            .rights()
            .licences
            .contains(&LicenceObligation::NoFit.id())
    );
}

#[test]
fn recorded_selection_uses_fetch_time_inside_the_independent_recorded_view() {
    let mut h = Harness::new("recorded-mode");
    h.capture(Capture {
        recorded: 600,
        ..capture("backfill", OLD, 200, 100)
    });
    let fixture = QueryFixture::new();
    let mut query = fixture.query(200, 599);
    query.mode = SelectionMode::RecordedBySystem;
    assert_eq!(
        code(&h.read_with(&query, &h.grants.clone(), &[]).unwrap_err()),
        510
    );
    query.recorded_through = UtcInstant(600);
    assert_eq!(
        value(&h.read_with(&query, &h.grants.clone(), &[]).unwrap()),
        "100"
    );
    query.decision_at = UtcInstant(199);
    assert_eq!(
        code(&h.read_with(&query, &h.grants.clone(), &[]).unwrap_err()),
        510
    );
}

#[test]
fn reconstructed_latest_never_becomes_a_confirmation_observation_after_reopen() {
    let mut h = Harness::new("reconstructed");
    h.capture(capture("old", OLD, 200, 100));
    let (stored, receipt) = h.admit("missing-release-latest", CORRECTED, 400);
    let missing = IngestVintage::reconstructed_latest(
        vintage("missing-release-latest"),
        &receipt,
        "uncaptured release",
        AvailabilityInterval::at(UtcInstant(300), AvailabilityBasis::ReleaseCalendar),
        PARSER,
    );
    let head = h.journal.head();
    h.ledger
        .append(
            &mut h.journal,
            head,
            &stored,
            CaptureProof {
                vintage: &missing,
                receipt: &receipt,
                release: None,
            },
            UtcInstant(402),
            PARSERS,
        )
        .unwrap();
    let mut h = h.reopen();
    assert_eq!(code(&h.read(350, 402).unwrap_err()), 510);
    assert_eq!(value(&h.read(350, 202).unwrap()), "100");
}

#[test]
fn query_revalidates_missing_and_corrupt_capture_cas_after_successful_rebuild() {
    let mut h = Harness::new("query-cas");
    let payload = format!("ID,VALUE\n000002,{}\n", "x".repeat(16_384));
    let anchor = h.capture(capture("large", payload.as_bytes(), 200, 100));
    let mut h = h.reopen();
    assert_eq!(h.read(150, 202).unwrap().observations().len(), 1);
    let Entry::Data {
        body: Body::Cas(blob),
        ..
    } = h.journal.read(anchor.seq).unwrap().unwrap().entry
    else {
        panic!("large capture uses CAS");
    };
    let path = h.root.join("cas").join(blob.digest.to_string());
    let held = h.root.join("held-capture");
    fs::rename(&path, &held).unwrap();
    assert_eq!(code(&h.read(150, 202).unwrap_err()), 506);
    fs::rename(&held, &path).unwrap();
    let mut bytes = fs::read(&path).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(&path, bytes).unwrap();
    assert_eq!(code(&h.read(150, 202).unwrap_err()), 505);
    assert_eq!(h.journal.head(), anchor);
}

#[test]
fn query_preserves_schema_and_identifier_refusals_without_an_empty_fallback() {
    for (label, bytes, expected) in [
        ("unsupported", b"ID,UNDECLARED\n000002,1\n".as_slice(), 902),
        ("lost-padding", b"ID,VALUE\n2,1\n".as_slice(), 511),
    ] {
        let mut h = Harness::new(label);
        h.capture(capture("bad", bytes, 200, 100));
        assert_eq!(code(&h.read(150, 202).unwrap_err()), expected);
    }
}

#[test]
fn period_failure_returns_no_partial_read_and_does_not_mutate_history() {
    let mut h = Harness::new("period-failure");
    h.capture(capture("v1", OLD, 200, 100));
    let fixture = QueryFixture::new();
    let head = h.journal.head();
    let before = h.ledger.clone();
    let result = h.ledger.query_observations(
        &mut h.journal,
        &Gatekeeper {
            catalogue: &h.catalogue,
            grants: &h.grants,
            revocations: &[],
        },
        &fixture.query(150, 202),
        |row| {
            if row.number() == 2 {
                Err(IngestError::Misuse {
                    detail: "fixture period unavailable".into(),
                })
            } else {
                Ok((UtcInstant(0), UtcInstant(10)))
            }
        },
    );
    assert!(matches!(result, Err(IngestError::Misuse { .. })));
    assert_eq!(h.journal.head(), head);
    assert_eq!(h.ledger, before);
}

#[test]
fn source_catalogue_is_checked_and_admission_without_capture_cannot_supply_observations() {
    let mut h = Harness::new("catalogue-and-uncaptured");
    let mut fixture = QueryFixture::new();
    fixture.source = SourceId::parse("SRC:ZZ-99").unwrap();
    assert_eq!(
        code(
            &h.read_with(&fixture.query(150, 202), &h.grants.clone(), &[])
                .unwrap_err()
        ),
        508
    );
    h.admit("admitted-only", OLD, 200);
    let head = h.journal.head();
    h.ledger.catch_up(&mut h.journal, head, PARSERS).unwrap();
    assert_eq!(code(&h.read(150, 202).unwrap_err()), 510);
    assert_eq!(h.journal.head(), head);
    assert_eq!(h.ledger.captures().count(), 0);
}
