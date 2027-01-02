//! BD-062's ingest framework (§49.4, §49.6; FE-05, FE-06, FE-37). The tests use the live source catalogue
//! (`registries/sources.toml`): SRC:EIA-01 is a TIER-A row and SRC:ST-01 a `tu` row. Every store is a fresh scratch
//! journal under Cargo's per-target temporary directory.

use forl_claim::{EvidenceClass, EvidenceLane, KnowledgeState};
use forl_ingest::{
    Admitted, AvailabilityBasis, AvailabilityEvidence, AvailabilityInterval, Cell, Column,
    ColumnKind, FetchReceipt, FetchSpec, Fetched, Gatekeeper, IdCharset, IdShape, IdWidth,
    IngestError, IngestVintage, ObservationSpec, ParserId, PayloadKind, Recorded, ReleaseBasis,
    ReleaseEvidence, SelectionMode, StoredPayload, Stores, TableSchema, UseScope, VintageLedger,
    observe, read_input,
};
use forl_src::{
    ArtifactScope, ArtifactType, Digest32, GrantBasis, GrantContext, GrantSpec, Grantee, LagBound,
    Refusal, Revocability, SourceCatalog, SourceId, StatuteRef, TenantId, Territories, UseAction,
    UseDecision, UseGrant, UseGrantId, UsePurpose, UseRequest, UtcInstant, VintageId, decide,
    parse_utc_instant,
};
use forl_store::{Journal, installed_phase};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "bd_062/fetch.rs"]
mod fetch;
#[path = "bd_062/reads.rs"]
mod reads;
#[path = "bd_062/releases.rs"]
mod releases;
#[path = "bd_062/repository.rs"]
mod repository;

// ---------------------------------------------------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------------------------------------------------

/// A fresh directory under Cargo's per-target temporary directory. Left in place for inspection.
fn scratch(tag: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    loop {
        let p = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "bd062-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::create_dir_all(p.parent().unwrap()).and_then(|()| fs::create_dir(&p)) {
            Ok(()) => return p,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("{e}"),
        }
    }
}

fn journal(tag: &str) -> Journal {
    Journal::create(&scratch(tag)).unwrap_or_else(|e| panic!("{e}"))
}

fn catalogue() -> SourceCatalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
    let installed = installed_phase(&dir).expect("milestones.toml");
    SourceCatalog::load(&dir, installed).unwrap_or_else(|e| panic!("{e}"))
}

fn utc(text: &str) -> UtcInstant {
    parse_utc_instant(text).unwrap_or_else(|| panic!("{text}"))
}
fn src(s: &str) -> SourceId {
    SourceId::parse(s).unwrap()
}
fn tenant(s: &str) -> TenantId {
    TenantId::parse(s).unwrap()
}
fn vid(s: &str) -> VintageId {
    VintageId::parse(s).unwrap()
}
fn gid(s: &str) -> UseGrantId {
    UseGrantId::parse(s).unwrap()
}
fn b3(bytes: &[u8]) -> Digest32 {
    Digest32::of_content(bytes)
}

const PARSER: ParserId = ParserId {
    name: "fixture-refinery-table",
    version: "0.1.0",
};

const FRS: IdShape = IdShape {
    kind: "frs_registry_id",
    charset: IdCharset::Digits,
    width: IdWidth::Exact(12),
};
const CIK: IdShape = IdShape {
    kind: "sec_cik",
    charset: IdCharset::Digits,
    width: IdWidth::Exact(10),
};
const NPDES: IdShape = IdShape {
    kind: "npdes_permit",
    charset: IdCharset::UpperAlnum,
    width: IdWidth::Exact(9),
};

/// A fixture refinery table: a facility id, a name, a capacity and an optional state.
fn schema() -> TableSchema {
    TableSchema {
        parser: PARSER,
        columns: vec![
            Column {
                name: "REGISTRY_ID",
                kind: ColumnKind::Id(FRS),
                required: true,
            },
            Column {
                name: "NAME",
                kind: ColumnKind::Text,
                required: true,
            },
            Column {
                name: "CAPACITY_BPD",
                kind: ColumnKind::Text,
                required: true,
            },
            Column {
                name: "STATE",
                kind: ColumnKind::Text,
                required: false,
            },
        ],
    }
}

fn receipt(source: &SourceId, fetched: &str, payload: &[u8], terms: Digest32) -> FetchReceipt {
    FetchReceipt::new(
        FetchSpec {
            source: source.clone(),
            route: "https://example.invalid/fixture.csv".into(),
            fetched_utc: utc(fetched),
            http_status: 200,
            mirror: None,
            key_ref: None,
            terms_snapshot: terms,
        },
        payload,
    )
}

/// Registered refusal of an ingest error, with its row's code, exit and subcase checked.
fn refusal(error: &IngestError) -> Refusal {
    error
        .to_refusal()
        .unwrap_or_else(|e| panic!("{error}: {e:?}"))
        .unwrap_or_else(|| panic!("{error}: no registered refusal"))
}

fn assert_refusal(
    error: &IngestError,
    code: u16,
    exit: u8,
    subcase: Option<&str>,
    raised_by: &str,
) {
    let r = refusal(error);
    assert_eq!(
        (
            r.code().value(),
            r.exit().value(),
            r.subcase(),
            r.raised_by()
        ),
        (code, exit, subcase, raised_by),
        "{error}"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// 511: strict-string identifiers
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn strict_ids_admit_text_and_refuse_spreadsheet_corruption() {
    for (shape, text) in [
        (FRS, "110041234567"),
        (CIK, "0000320193"),
        (NPDES, "TX0004863"),
    ] {
        let id = shape
            .parse(Cell::Text(text))
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!((id.kind(), id.as_str()), (shape.kind, text));
    }
    for (shape, cell, detail) in [
        (FRS, Cell::Text("1.10041E+11"), "scientific notation"),
        (FRS, Cell::Text("1.10041e+11"), "scientific notation"),
        (FRS, Cell::Text("110041234567.0"), "a decimal point"),
        (FRS, Cell::Number("110041234567"), "a numeric cell"),
        (FRS, Cell::Text("110,041,234,567"), "digit grouping"),
        (FRS, Cell::Text(" 110041234567"), "surrounding whitespace"),
        (FRS, Cell::Text(""), "an empty cell"),
        (FRS, Cell::Missing, "no cell"),
        (CIK, Cell::Text("320193"), "leading zeros lost"),
        (CIK, Cell::Text("00003201930"), "longer than"),
        (NPDES, Cell::Text("TX4863"), "shorter than"),
        (
            NPDES,
            Cell::Text("tx0004863"),
            "outside the identifier's charset",
        ),
    ] {
        let Err(error) = shape.parse(cell) else {
            panic!("{cell:?} must refuse")
        };
        assert!(error.detail.contains(detail), "{cell:?}: {}", error.detail);
        assert_eq!(error.kind, shape.kind);
    }
    // An exponent needs its sign, as spreadsheets print it, so an alphanumeric id with a bare `E` is admitted.
    let alnum = IdShape {
        kind: "fixture_alnum",
        charset: IdCharset::UpperAlnum,
        width: IdWidth::Between(3, 8),
    };
    assert!(alnum.parse(Cell::Text("12E45")).is_ok());
    assert!(alnum.parse(Cell::Text("1E+5")).is_err());
}

#[test]
fn a_float_coerced_id_in_a_table_refuses_511() {
    for (cell, detail) in [
        ("1.10041E+11", "scientific notation"),
        ("110041234567.0", "a decimal point"),
        ("10041234567", "leading zeros lost"),
    ] {
        let csv = format!("REGISTRY_ID,NAME,CAPACITY_BPD\n{cell},Fixture Refinery,100000\n");
        let error = schema().parse_csv(csv.as_bytes()).unwrap_err();
        match &error {
            IngestError::IdentifierNotStrict {
                column,
                record,
                cell: got,
                detail: why,
            } => {
                assert_eq!(
                    (column.as_str(), *record, got.as_str()),
                    ("REGISTRY_ID", 1, cell)
                );
                assert!(why.contains(detail), "{why}");
            }
            other => panic!("{other}"),
        }
        assert_refusal(&error, 511, 5, None, "forl-ingest");
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// 902: schema-versioned tables, no fallback
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn a_supported_table_keeps_every_cell_exactly() {
    let csv = "\u{feff}REGISTRY_ID,NAME,CAPACITY_BPD\r\n110041234567,\"Fixture \"\"North\"\", Unit 2\",\"250,000\"\r\n110000307695,South,\r\n";
    let table = schema()
        .parse_csv(csv.as_bytes())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(table.parser(), PARSER);
    assert_eq!(table.present(), ["REGISTRY_ID", "NAME", "CAPACITY_BPD"]);
    assert_eq!(
        table.declared(),
        ["REGISTRY_ID", "NAME", "CAPACITY_BPD", "STATE"]
    );
    let [north, south] = table.records() else {
        panic!("two records")
    };
    assert_eq!(north.text("NAME"), Some("Fixture \"North\", Unit 2"));
    assert_eq!(north.text("CAPACITY_BPD"), Some("250,000"));
    assert_eq!(north.id("REGISTRY_ID").unwrap().as_str(), "110041234567");
    assert_eq!(north.text("STATE"), None);
    assert_eq!((south.number(), south.text("CAPACITY_BPD")), (2, Some("")));
    // A quoted line break is data, and the last line needs no terminator.
    let multi = "REGISTRY_ID,NAME,CAPACITY_BPD,STATE\n110041234567,\"two\nlines\",1,TX";
    let table = schema().parse_csv(multi.as_bytes()).unwrap();
    assert_eq!(table.records()[0].text("NAME"), Some("two\nlines"));
    assert_eq!(table.records()[0].text("STATE"), Some("TX"));
}

#[test]
fn an_unsupported_input_refuses_902_without_fallback() {
    for (bytes, detail) in [
        (
            &b"REGISTRY_ID,NAME,CAPACITY_BPD,FLARE\n"[..],
            "unknown column `FLARE`",
        ),
        (
            b"REGISTRY_ID,CAPACITY_BPD\n",
            "required column `NAME` is missing",
        ),
        (b"REGISTRY_ID,NAME,NAME,CAPACITY_BPD\n", "appears twice"),
        (
            b"NAME,REGISTRY_ID,CAPACITY_BPD\n",
            "column `REGISTRY_ID` has moved",
        ),
        (
            b"REGISTRY_ID,NAME,STATE,CAPACITY_BPD\n",
            "column `CAPACITY_BPD` has moved",
        ),
        (
            b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,A\n",
            "record 1 has 2 fields",
        ),
        (
            b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,\"A,1\n",
            "unterminated",
        ),
        (
            b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,A\"B,1\n",
            "a quote inside",
        ),
        (
            b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,\"A\"B,1\n",
            "after a closing quote",
        ),
        (
            b"REGISTRY_ID,NAME,CAPACITY_BPD\r110041234567,A,1\n",
            "carriage return",
        ),
        (
            b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,\xe9,1\n",
            "not UTF-8",
        ),
        (b"", "no header record"),
    ] {
        let error = schema().parse_csv(bytes).unwrap_err();
        match &error {
            IngestError::SchemaUnsupported {
                parser,
                detail: why,
            } => {
                assert_eq!(*parser, PARSER);
                assert!(why.contains(detail), "{why}");
            }
            other => panic!("{other}"),
        }
        assert_refusal(&error, 902, 5, None, "forl-ingest");
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The admission pipeline: catalogue (508), grants (508), terms (514), CAS (505, 506), quarantine
// ---------------------------------------------------------------------------------------------------------------------

const T0: &str = "2020-01-01T00:00:00Z";

fn public_domain(source: &SourceId) -> UseGrant {
    UseGrant::new(GrantSpec {
        id: gid("eia-01-public-domain"),
        grantee: Grantee::EveryTenant,
        source: source.clone(),
        scope: ArtifactScope::whole_source(ArtifactType::Bytes),
        actions: BTreeSet::from([UseAction::Fetch, UseAction::Retain, UseAction::Analyze]),
        purposes: UsePurpose::ALL.into_iter().collect(),
        valid_from: utc(T0),
        valid_until: None,
        territory: Territories::Any,
        conditions: BTreeSet::new(),
        basis: GrantBasis::PublicDomain(StatuteRef::parse("17-usc-105").unwrap()),
        evidence: Vec::new(),
        revocability: Revocability::Irrevocable,
    })
    .unwrap_or_else(|e| panic!("{e:?}"))
}

struct Admission {
    analysis: Journal,
    quarantine: Journal,
}

impl Admission {
    fn new() -> Self {
        Self {
            analysis: journal("analysis"),
            quarantine: journal("quarantine"),
        }
    }

    fn admit(
        &mut self,
        gate: &Gatekeeper<'_>,
        scope: &UseScope<'_>,
        fetched: &Fetched<'_>,
    ) -> Result<Admitted, IngestError> {
        let permit = gate.authorize_fetch(scope)?;
        gate.admit(
            permit,
            scope,
            fetched,
            &mut Stores {
                analysis: &mut self.analysis,
                quarantine: &mut self.quarantine,
            },
        )
    }
}

const TABLE: &[u8] =
    b"REGISTRY_ID,NAME,CAPACITY_BPD,STATE\n110041234567,North,250000,TX\n110000307695,South,,LA\n";

fn scope<'a>(tenant: &'a TenantId, source: &'a SourceId, vintage: &'a VintageId) -> UseScope<'a> {
    UseScope {
        tenant,
        source,
        vintage,
        purpose: UsePurpose::Research,
        at: utc("2026-12-01T00:00:00Z"),
        series: None,
        territory: None,
    }
}

fn stored(admitted: Admitted) -> StoredPayload {
    match admitted {
        Admitted::Stored(payload) => payload,
        Admitted::Quarantined(q) => panic!("quarantined: {q:?}"),
    }
}

#[test]
fn a_granted_catalogued_fetch_is_stored_labelled_and_parsed() {
    let catalogue = catalogue();
    let eia = src("SRC:EIA-01");
    let grants = [public_domain(&eia)];
    let gate = Gatekeeper {
        catalogue: &catalogue,
        grants: &grants,
        revocations: &[],
    };
    let (who, v) = (tenant("analysis-tenant"), vid("2025-01.r2025-04"));
    let terms = b3(b"fixture EIA terms page");
    let r = receipt(&eia, "2026-11-20T00:00:00Z", TABLE, terms);
    let fetched = Fetched {
        receipt: &r,
        payload: TABLE,
        classified_terms: Some(&terms),
        valid: (utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")),
    };
    let mut stores = Admission::new();
    let quarantine_head = stores.quarantine.head();
    let payload = stored(
        stores
            .admit(&gate, &scope(&who, &eia, &v), &fetched)
            .unwrap(),
    );
    assert_eq!((payload.source(), payload.vintage()), (&eia, &v));
    assert_eq!(payload.receipt(), r.digest());
    assert!(payload.label().sources.contains(&eia));
    assert_eq!(
        stores.quarantine.head(),
        quarantine_head,
        "nothing reaches quarantine"
    );
    let table = payload.parse(&stores.analysis, &schema()).unwrap();
    assert_eq!(table.records().len(), 2);
    // A payload passed with another payload's receipt is a misuse, never a silent admit.
    let other = Fetched {
        payload: b"REGISTRY_ID,NAME,CAPACITY_BPD\n",
        ..fetched
    };
    assert!(matches!(
        stores.admit(&gate, &scope(&who, &eia, &v), &other),
        Err(IngestError::Misuse { .. })
    ));
    // The row is classified, so the terms page that it was classified by has to be named.
    let unnamed = Fetched {
        classified_terms: None,
        ..fetched
    };
    let error = stores.admit(&gate, &scope(&who, &eia, &v), &unnamed);
    let error = error.unwrap_err().to_string();
    assert!(error.contains("by which terms page"), "{error}");
}

#[test]
fn an_uncatalogued_or_ungranted_source_refuses_508_and_changed_terms_514() {
    let catalogue = catalogue();
    let eia = src("SRC:EIA-01");
    let who = tenant("analysis-tenant");
    let v = vid("2025-01.r2025-04");
    // Uncatalogued: forl-src's 508, before any fetch.
    let none = Gatekeeper {
        catalogue: &catalogue,
        grants: &[],
        revocations: &[],
    };
    let ghost = src("SRC:ZZ-99");
    let error = none.authorize_fetch(&scope(&who, &ghost, &v)).unwrap_err();
    assert!(matches!(error, IngestError::Rights(_)), "{error}");
    assert_refusal(&error, 508, 7, None, "forl-src");
    // Catalogued, but no grant: 508 use_grant_missing.
    let error = none.authorize_fetch(&scope(&who, &eia, &v)).unwrap_err();
    assert_refusal(&error, 508, 7, Some("use_grant_missing"), "forl-src");
    // Granted, but the terms page changed since classification: 514, and nothing is stored.
    let grants = [public_domain(&eia)];
    let gate = Gatekeeper {
        catalogue: &catalogue,
        grants: &grants,
        revocations: &[],
    };
    let classified = b3(b"terms page as classified");
    let r = receipt(
        &eia,
        "2026-11-20T00:00:00Z",
        TABLE,
        b3(b"terms page, changed"),
    );
    let fetched = Fetched {
        receipt: &r,
        payload: TABLE,
        classified_terms: Some(&classified),
        valid: (utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")),
    };
    let mut stores = Admission::new();
    let head = stores.analysis.head();
    let error = stores
        .admit(&gate, &scope(&who, &eia, &v), &fetched)
        .unwrap_err();
    assert!(matches!(error, IngestError::Terms(_)), "{error}");
    assert_refusal(&error, 514, 7, None, "forl-src");
    assert_eq!(
        stores.analysis.head(),
        head,
        "a refused payload is not stored"
    );
}

#[test]
fn a_tu_row_admits_only_quarantine_capture_by_the_rights_review_principal() {
    let catalogue = catalogue();
    let st = src("SRC:ST-01");
    assert!(
        catalogue.row(&st).unwrap().terms_unverified(),
        "SRC:ST-01 is a tu row"
    );
    let principal = tenant("quarantine-rights-review");
    let analyst = tenant("analysis-tenant");
    let capture = UseGrant::quarantine_capture(
        gid("st-01-quarantine"),
        principal.clone(),
        st.clone(),
        utc(T0),
    )
    .unwrap();
    let grants = [capture];
    let gate = Gatekeeper {
        catalogue: &catalogue,
        grants: &grants,
        revocations: &[],
    };
    let v = vid("2025-01.r2025-04");
    // An analysis tenant cannot fetch a tu row: 508 use_grant_missing.
    let error = gate.authorize_fetch(&scope(&analyst, &st, &v)).unwrap_err();
    assert_refusal(&error, 508, 7, Some("use_grant_missing"), "forl-src");
    // A grant that somebody wrote all the same does not open it.
    let mut all_acts = public_domain(&st).spec().clone();
    all_acts.id = gid("st-01-written");
    let written = [UseGrant::new(all_acts).unwrap()];
    let fooled = Gatekeeper {
        grants: &written,
        ..gate
    };
    let error = fooled
        .authorize_fetch(&scope(&analyst, &st, &v))
        .unwrap_err();
    assert_refusal(&error, 508, 7, Some("use_grant_missing"), "forl-src");
    // The principal's fetch is captured into quarantine and goes no further.
    // Nobody has classified the row, so there is no terms page to compare with.
    let terms = b3(b"state terms page");
    let r = receipt(&st, "2026-11-20T00:00:00Z", TABLE, terms);
    let fetched = Fetched {
        receipt: &r,
        payload: TABLE,
        classified_terms: None,
        valid: (utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")),
    };
    let mut stores = Admission::new();
    let analysis_head = stores.analysis.head();
    let quarantine_head = stores.quarantine.head();
    match stores
        .admit(&gate, &scope(&principal, &st, &v), &fetched)
        .unwrap()
    {
        Admitted::Quarantined(q) => {
            assert_eq!(
                (&q.source, &q.vintage, &q.grant),
                (&st, &v, &gid("st-01-quarantine"))
            );
            assert_eq!(q.receipt, r.digest());
            assert_eq!(stores.quarantine.blobs().read(q.blob).unwrap(), TABLE);
        }
        Admitted::Stored(s) => panic!("a tu capture was stored for analysis: {s:?}"),
    }
    assert_eq!(
        stores.analysis.head(),
        analysis_head,
        "the analysis store is untouched"
    );
    assert_ne!(stores.quarantine.head(), quarantine_head);
    // Analysis of the row: the analyst holds no grant (use_grant_missing), and the principal's grant lacks Analyze
    // (use_action_not_granted). Lead decision P3-L4.
    for (who, subcase) in [
        (&analyst, "use_grant_missing"),
        (&principal, "use_action_not_granted"),
    ] {
        let request = UseRequest {
            tenant: who,
            source: &st,
            vintage: &v,
            action: UseAction::Analyze,
            purpose: UsePurpose::Research,
            at: utc("2026-12-01T00:00:00Z"),
            series: None,
            territory: None,
            artifact: ArtifactType::Bytes,
        };
        let context = GrantContext {
            observed_terms: None,
            revocations: &[],
        };
        match decide(&grants, &request, &context) {
            UseDecision::Refuse(refusal) => {
                assert_refusal(
                    &IngestError::Use(refusal),
                    508,
                    7,
                    Some(subcase),
                    "forl-src",
                );
            }
            UseDecision::Permit { .. } => panic!("{who}: Analyze on a tu row was permitted"),
        }
    }
}

#[test]
fn a_missing_input_refuses_506_and_a_tampered_blob_505() {
    // A missing local file: 506, raised here.
    let missing = scratch("missing").join("absent.csv");
    let error = read_input(&missing).unwrap_err();
    assert_refusal(&error, 506, 5, None, "forl-ingest");
    // One that is there and cannot be read, which here is a folder: 506 as well.
    let error = read_input(missing.parent().unwrap()).unwrap_err();
    assert_refusal(&error, 506, 5, None, "forl-ingest");
    // A stored payload read against a store that does not hold its blob: forl-store's 506.
    let catalogue = catalogue();
    let eia = src("SRC:EIA-01");
    let grants = [public_domain(&eia)];
    let gate = Gatekeeper {
        catalogue: &catalogue,
        grants: &grants,
        revocations: &[],
    };
    let (who, v) = (tenant("analysis-tenant"), vid("2025-01.r2025-04"));
    let terms = b3(b"terms");
    let r = receipt(&eia, "2026-11-20T00:00:00Z", TABLE, terms);
    let fetched = Fetched {
        receipt: &r,
        payload: TABLE,
        classified_terms: Some(&terms),
        valid: (utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")),
    };
    let root = scratch("tamper");
    let mut analysis = Journal::create(&root).unwrap();
    let mut quarantine = journal("tamper-quarantine");
    let permit = gate.authorize_fetch(&scope(&who, &eia, &v)).unwrap();
    let payload = stored(
        gate.admit(
            permit,
            &scope(&who, &eia, &v),
            &fetched,
            &mut Stores {
                analysis: &mut analysis,
                quarantine: &mut quarantine,
            },
        )
        .unwrap(),
    );
    let elsewhere = journal("elsewhere");
    let error = payload.parse(&elsewhere, &schema()).unwrap_err();
    assert_refusal(&error, 506, 5, None, "forl-store");
    // The same blob with its bytes changed in place: forl-store's 505, distinct from 506.
    let blob = root.join("cas").join(payload.blob().digest.to_string());
    let mut permissions = fs::metadata(&blob).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    fs::set_permissions(&blob, permissions).unwrap();
    let mut tampered = TABLE.to_vec();
    tampered[TABLE.len() - 2] ^= 1;
    fs::write(&blob, &tampered).unwrap();
    let error = payload.parse(&analysis, &schema()).unwrap_err();
    assert_refusal(&error, 505, 8, None, "forl-store");
}

// ---------------------------------------------------------------------------------------------------------------------
// 510: vintages and the lookahead rule (§49.6)
// ---------------------------------------------------------------------------------------------------------------------

fn eia() -> SourceId {
    src("SRC:EIA-01")
}
fn terms() -> Digest32 {
    b3(b"terms")
}
/// SRC:EIA-01's rights label, from the live catalogue.
fn eia_label() -> forl_src::RightsLabel {
    catalogue()
        .row(&eia())
        .unwrap_or_else(|e| panic!("{e}"))
        .rights()
        .expect("SRC:EIA-01 has rights")
        .label()
}

/// Release evidence for exact bytes, published at one instant.
fn released(label: &str, bytes: &[u8], at: &str, basis: ReleaseBasis) -> ReleaseEvidence {
    ReleaseEvidence::new(
        label,
        b3(bytes),
        b3(format!("evidence page for {label}").as_bytes()),
        (utc(at), utc(at)),
        basis,
        None,
    )
    .unwrap()
}

const APRIL: &[u8] = b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,North,250000\n";
const JUNE: &[u8] = b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,North,247500\n";
const APRIL_AT: &str = "2025-04-30T14:30:00Z";
const JUNE_AT: &str = "2025-06-30T14:30:00Z";
const CUTOFF: &str = "2025-05-11T00:00:00Z";

/// §49.6's witness: the January period, a preliminary April release and a June revision.
fn witness_ledger() -> VintageLedger {
    let mut ledger = VintageLedger::new();
    let april = IngestVintage::observed(
        vid("2025-01.r2025-04"),
        &receipt(&eia(), "2025-04-30T15:00:00Z", APRIL, terms()),
        &released(
            "PSM 2025-04, January preliminary",
            APRIL,
            APRIL_AT,
            ReleaseBasis::PublisherTimestamp,
        ),
        PARSER,
    )
    .unwrap();
    let june = IngestVintage::observed(
        vid("2025-01.r2025-06"),
        &receipt(&eia(), "2025-06-30T15:00:00Z", JUNE, terms()),
        &released(
            "PSM 2025-06, January revised",
            JUNE,
            JUNE_AT,
            ReleaseBasis::PublisherTimestamp,
        ),
        PARSER,
    )
    .unwrap();
    assert_eq!(ledger.record(april).unwrap(), Recorded::New);
    assert_eq!(ledger.record(june).unwrap(), Recorded::New);
    ledger
}

#[test]
fn the_april_release_is_read_at_the_may_11_cutoff_and_june_after_june_30() {
    let ledger = witness_ledger();
    for mode in [
        SelectionMode::PubliclyAvailableAtTime,
        SelectionMode::RecordedBySystem,
    ] {
        let read = ledger.as_known_at(&eia(), utc(CUTOFF), mode).unwrap();
        assert_eq!(read.vintage(), &vid("2025-01.r2025-04"), "{mode:?}");
        assert_eq!(read.bytes(), b3(APRIL));
        let read = ledger
            .as_known_at(&eia(), utc("2025-07-01T00:00:00Z"), mode)
            .unwrap();
        assert_eq!(read.vintage(), &vid("2025-01.r2025-06"), "{mode:?}");
    }
    // At a cutoff before the April release nothing is visible yet: 510 `observation`, naming the April release.
    let error = ledger
        .as_known_at(
            &eia(),
            utc("2025-04-01T00:00:00Z"),
            SelectionMode::PubliclyAvailableAtTime,
        )
        .unwrap_err();
    match &error {
        IngestError::Lookahead { next_available, .. } => assert_eq!(*next_available, utc(APRIL_AT)),
        other => panic!("{other}"),
    }
    assert_refusal(&error, 510, 3, Some("observation"), "forl-ingest");
}

#[test]
fn june_bytes_under_the_april_label_never_receive_april_availability() {
    let april = released(
        "PSM 2025-04, January preliminary",
        APRIL,
        APRIL_AT,
        ReleaseBasis::PublisherTimestamp,
    );
    let planted = IngestVintage::observed(
        vid("2025-01.r2025-04"),
        &receipt(&eia(), "2025-07-01T00:00:00Z", JUNE, terms()),
        &april,
        PARSER,
    )
    .unwrap_err();
    assert!(
        matches!(&planted, IngestError::VintageNotObserved { detail, .. } if detail.contains("never receives")),
        "{planted}"
    );
    assert_refusal(
        &planted,
        510,
        3,
        Some("vintage_not_observed"),
        "forl-ingest",
    );
}

#[test]
fn a_june_only_fetch_cannot_resolve_the_april_vintage() {
    // The June bytes recorded honestly as the June release: at May 11 they are lookahead.
    let mut honest = VintageLedger::new();
    honest
        .record(
            IngestVintage::observed(
                vid("2025-01.r2025-06"),
                &receipt(&eia(), "2025-07-01T00:00:00Z", JUNE, terms()),
                &released(
                    "PSM 2025-06, January revised",
                    JUNE,
                    JUNE_AT,
                    ReleaseBasis::PublisherTimestamp,
                ),
                PARSER,
            )
            .unwrap(),
        )
        .unwrap();
    let error = honest
        .as_known_at(&eia(), utc(CUTOFF), SelectionMode::PubliclyAvailableAtTime)
        .unwrap_err();
    assert_refusal(&error, 510, 3, Some("observation"), "forl-ingest");
    // The June download offered as the April vintage, dated by the period-plus-lag rule (the period ends 2025-01-31
    // and the lag bound is 60 days, so the old rule stamped it 2025-04-01): 510 `vintage_not_observed`.
    let mut stand_in = VintageLedger::new();
    let nominal = AvailabilityInterval::new(
        utc("2025-04-01T00:00:00Z"),
        utc("2025-04-01T00:00:00Z"),
        AvailabilityBasis::Reconstructed {
            lag_upper: LagBound::Days(60),
        },
    )
    .unwrap();
    stand_in
        .record(IngestVintage::reconstructed_latest(
            vid("2025-01.latest"),
            &receipt(&eia(), "2025-07-01T00:00:00Z", JUNE, terms()),
            "PSM 2025-04, January preliminary",
            nominal,
            PARSER,
        ))
        .unwrap();
    for mode in [
        SelectionMode::PubliclyAvailableAtTime,
        SelectionMode::RecordedBySystem,
    ] {
        let error = stand_in.as_known_at(&eia(), utc(CUTOFF), mode).unwrap_err();
        assert_refusal(&error, 510, 3, Some("vintage_not_observed"), "forl-ingest");
    }
}

#[test]
fn recorded_by_system_needs_a_forl_receipt_by_the_cutoff() {
    // X2 finding 76: the April release was public in April, but FORL first fetched it from an archive in 2026.
    let mut ledger = VintageLedger::new();
    ledger
        .record(
            IngestVintage::observed(
                vid("2025-01.r2025-04"),
                &receipt(&eia(), "2026-11-20T00:00:00Z", APRIL, terms()),
                &released(
                    "PSM 2025-04, January preliminary",
                    APRIL,
                    APRIL_AT,
                    ReleaseBasis::PublisherTimestamp,
                ),
                PARSER,
            )
            .unwrap(),
        )
        .unwrap();
    let public = ledger
        .as_known_at(&eia(), utc(CUTOFF), SelectionMode::PubliclyAvailableAtTime)
        .unwrap();
    assert_eq!(public.vintage(), &vid("2025-01.r2025-04"));
    let error = ledger
        .as_known_at(&eia(), utc(CUTOFF), SelectionMode::RecordedBySystem)
        .unwrap_err();
    assert_refusal(&error, 510, 3, Some("vintage_not_observed"), "forl-ingest");
    // A first-fetch vintage has no archived-release evidence, so only RecordedBySystem reads it.
    let mut fetched = VintageLedger::new();
    fetched
        .record(IngestVintage::first_fetch(
            vid("2025-01.f2025-05"),
            &receipt(&eia(), "2025-05-02T00:00:00Z", APRIL, terms()),
            "release unknown",
            PARSER,
        ))
        .unwrap();
    assert!(
        fetched
            .as_known_at(&eia(), utc(CUTOFF), SelectionMode::RecordedBySystem)
            .is_ok()
    );
    let error = fetched
        .as_known_at(&eia(), utc(CUTOFF), SelectionMode::PubliclyAvailableAtTime)
        .unwrap_err();
    assert_refusal(&error, 510, 3, Some("vintage_not_observed"), "forl-ingest");
}

/// FX-EDR-17: a 2017 value first published as 100 and revised in 2019 to 80.
#[test]
fn fx_edr_17_reads_the_archived_100_and_refuses_the_latest_80() {
    let first = b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,North,100\n";
    let latest = b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,North,80\n";
    let decision = utc("2017-06-01T00:00:00Z");
    let archived = IngestVintage::observed(
        vid("2016.r2017-03"),
        &receipt(&eia(), "2026-11-20T00:00:00Z", first, terms()),
        &released(
            "2017-03 first release",
            first,
            "2017-03-15T14:30:00Z",
            ReleaseBasis::ReleaseCalendar,
        ),
        PARSER,
    )
    .unwrap();
    let nominal = AvailabilityInterval::new(
        utc("2017-03-01T00:00:00Z"),
        utc("2017-03-01T00:00:00Z"),
        AvailabilityBasis::Reconstructed {
            lag_upper: LagBound::Days(60),
        },
    )
    .unwrap();
    let lag_reader = IngestVintage::reconstructed_latest(
        vid("2016.latest"),
        &receipt(&eia(), "2026-11-20T00:00:00Z", latest, terms()),
        "2017-03 first release",
        nominal,
        PARSER,
    );
    // With the archive, the confirmation read is the archived 100.
    let mut both = VintageLedger::new();
    both.record(archived.clone()).unwrap();
    both.record(lag_reader.clone()).unwrap();
    let read = both
        .as_known_at(&eia(), decision, SelectionMode::PubliclyAvailableAtTime)
        .unwrap();
    assert_eq!(read.bytes(), b3(first));
    let table = schema().parse_csv(first).unwrap();
    assert_eq!(table.records()[0].text("CAPACITY_BPD"), Some("100"));
    // With only the latest file plus lag, the confirmation read refuses...
    let mut only = VintageLedger::new();
    only.record(lag_reader).unwrap();
    let error = only
        .as_known_at(&eia(), decision, SelectionMode::PubliclyAvailableAtTime)
        .unwrap_err();
    assert_refusal(&error, 510, 3, Some("vintage_not_observed"), "forl-ingest");
    // ...and the exploratory read returns the 80, labelled, never gate-eligible.
    let exploratory = only.as_known_at_exploratory(&eia(), decision).unwrap();
    assert!(!exploratory.gate_eligible);
    assert!(matches!(
        exploratory.vintage.payload(),
        PayloadKind::ReconstructedLatest { .. }
    ));
    assert_eq!(exploratory.vintage.bytes(), b3(latest));
    let observations = observe(
        &schema().parse_csv(latest).unwrap(),
        exploratory.vintage,
        &spec(&eia_label()),
        |_| Ok((utc("2016-01-01T00:00:00Z"), utc("2017-01-01T00:00:00Z"))),
    )
    .unwrap();
    assert!(observations.iter().all(|o| !o.gate_eligible));
    // An exploratory read with the archive present is still never gate-eligible.
    assert!(
        !both
            .as_known_at_exploratory(&eia(), decision)
            .unwrap()
            .gate_eligible
    );
}

#[test]
fn holiday_shift_embargo_correction_and_republication() {
    let source = eia();
    let week = b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,North,1\n";
    // Holiday shift: the weekly release moved from Wednesday 2025-01-01 to Thursday 2025-01-02 15:30Z. The calendar
    // entry for that release dates it, not the usual weekday.
    let mut ledger = VintageLedger::new();
    ledger
        .record(
            IngestVintage::observed(
                vid("2024-w52.r2025-01-02"),
                &receipt(&source, "2025-01-02T16:00:00Z", week, terms()),
                &released(
                    "WPSR week 52 (holiday)",
                    week,
                    "2025-01-02T15:30:00Z",
                    ReleaseBasis::ReleaseCalendar,
                ),
                PARSER,
            )
            .unwrap(),
        )
        .unwrap();
    let wednesday = utc("2025-01-01T16:00:00Z");
    let error = ledger
        .as_known_at(&source, wednesday, SelectionMode::PubliclyAvailableAtTime)
        .unwrap_err();
    assert_refusal(&error, 510, 3, Some("observation"), "forl-ingest");
    assert!(
        ledger
            .as_known_at(
                &source,
                utc("2025-01-02T15:30:00Z"),
                SelectionMode::PubliclyAvailableAtTime
            )
            .is_ok()
    );
    // An unknown release time within a day is the day's interval, and admission uses its late end.
    let day = ReleaseEvidence::new(
        "monthly, time unknown",
        b3(week),
        b3(b"calendar page"),
        (utc("2025-02-03T00:00:00Z"), utc("2025-02-03T23:59:59Z")),
        ReleaseBasis::ReleaseCalendar,
        None,
    )
    .unwrap();
    let mut interval = VintageLedger::new();
    interval
        .record(
            IngestVintage::observed(
                vid("2025-01.r2025-02"),
                &receipt(&source, "2025-02-04T00:00:00Z", week, terms()),
                &day,
                PARSER,
            )
            .unwrap(),
        )
        .unwrap();
    for (at, admitted) in [
        ("2025-02-03T12:00:00Z", false),
        ("2025-02-03T23:59:59Z", true),
    ] {
        let read = interval.as_known_at(&source, utc(at), SelectionMode::PubliclyAvailableAtTime);
        assert_eq!(read.is_ok(), admitted, "{at}");
    }
    // Embargo: the file is stamped 2025-03-10T12:00Z, but the embargo lifts at 2025-03-11T14:00Z.
    let embargoed = ReleaseEvidence::new(
        "embargoed release",
        b3(week),
        b3(b"embargo notice"),
        (utc("2025-03-10T12:00:00Z"), utc("2025-03-10T12:00:00Z")),
        ReleaseBasis::PublisherTimestamp,
        Some(utc("2025-03-11T14:00:00Z")),
    )
    .unwrap();
    assert_eq!(
        embargoed.availability().earliest(),
        utc("2025-03-11T14:00:00Z")
    );
    assert_eq!(
        embargoed.availability().latest(),
        utc("2025-03-11T14:00:00Z")
    );
    // A corrected file is a new vintage that supersedes the original. Each is read in its own window.
    let original = b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,North,10\n";
    let corrected = b"REGISTRY_ID,NAME,CAPACITY_BPD\n110041234567,North,11\n";
    let mut corrections = VintageLedger::new();
    let v1 = vid("2025-02.r2025-03");
    let v2 = vid("2025-02.r2025-03.c1");
    corrections
        .record(
            IngestVintage::observed(
                v1.clone(),
                &receipt(&source, "2025-03-12T15:00:00Z", original, terms()),
                &released(
                    "March release",
                    original,
                    "2025-03-12T14:30:00Z",
                    ReleaseBasis::PublisherTimestamp,
                ),
                PARSER,
            )
            .unwrap(),
        )
        .unwrap();
    let correction = IngestVintage::observed(
        v2.clone(),
        &receipt(&source, "2025-03-13T10:00:00Z", corrected, terms()),
        &released(
            "March release, corrected file",
            corrected,
            "2025-03-13T09:00:00Z",
            ReleaseBasis::PublisherTimestamp,
        ),
        PARSER,
    )
    .unwrap()
    .superseding(v1.clone());
    assert_eq!(
        corrections.record(correction).unwrap(),
        Recorded::Correction {
            supersedes: v1.clone()
        }
    );
    let at = |t: &str| {
        corrections
            .as_known_at(&source, utc(t), SelectionMode::PubliclyAvailableAtTime)
            .unwrap()
            .vintage()
            .clone()
    };
    assert_eq!(at("2025-03-12T20:00:00Z"), v1);
    assert_eq!(at("2025-03-13T10:00:00Z"), v2);
    // A "correction" with unchanged bytes, or of an unrecorded vintage, is a misuse.
    let same = IngestVintage::observed(
        vid("2025-02.r2025-03.c2"),
        &receipt(&source, "2025-03-14T10:00:00Z", original, terms()),
        &released(
            "March release, reposted",
            original,
            "2025-03-14T09:00:00Z",
            ReleaseBasis::PublisherTimestamp,
        ),
        PARSER,
    )
    .unwrap();
    assert!(matches!(
        corrections.record(same.clone().superseding(v1.clone())),
        Err(IngestError::Misuse { .. })
    ));
    assert!(matches!(
        corrections.record(same.clone().superseding(vid("2025-02.unknown"))),
        Err(IngestError::Misuse { .. })
    ));
    // Unchanged-content republication keeps the earliest evidenced release, under the original's id.
    assert_eq!(
        corrections.record(same).unwrap(),
        Recorded::Republication { kept: v1.clone() }
    );
    let kept = corrections
        .vintages(&source)
        .iter()
        .find(|x| x.vintage() == &v1)
        .unwrap();
    assert_eq!(kept.availability().latest(), utc("2025-03-12T14:30:00Z"));
    assert_eq!(
        kept.receipts().len(),
        2,
        "the republication's receipt is added"
    );
    // Earlier evidence for the same bytes moves the kept release earlier.
    let earlier = IngestVintage::observed(
        vid("2025-02.r2025-03.early"),
        &receipt(&source, "2026-11-20T00:00:00Z", original, terms()),
        &released(
            "March release, archived early copy",
            original,
            "2025-03-12T13:00:00Z",
            ReleaseBasis::PublisherTimestamp,
        ),
        PARSER,
    )
    .unwrap();
    assert_eq!(
        corrections.record(earlier).unwrap(),
        Recorded::Republication { kept: v1.clone() }
    );
    let kept = corrections
        .vintages(&source)
        .iter()
        .find(|x| x.vintage() == &v1)
        .unwrap();
    assert_eq!(kept.availability().latest(), utc("2025-03-12T13:00:00Z"));
    assert_eq!(kept.release_label(), "March release, archived early copy");
}

// ---------------------------------------------------------------------------------------------------------------------
// FE-05: every sourced observation carries its vintage and stamp; determinism
// ---------------------------------------------------------------------------------------------------------------------

fn spec(rights: &forl_src::RightsLabel) -> ObservationSpec<'_> {
    ObservationSpec {
        subject: "REGISTRY_ID",
        keys: &["NAME", "CAPACITY_BPD", "STATE"],
        lane: EvidenceLane::PublicObserved,
        event_class: None,
        evidence: EvidenceClass::Measured,
        estimated: false,
        rights,
        recorded: utc("2026-12-01T00:00:00Z"),
    }
}

/// Admit TABLE through the pipeline, record its vintage and stamp its observations.
fn ingest_once() -> Vec<forl_ingest::PublicObservation> {
    let catalogue = catalogue();
    let source = eia();
    let grants = [public_domain(&source)];
    let gate = Gatekeeper {
        catalogue: &catalogue,
        grants: &grants,
        revocations: &[],
    };
    let (who, v) = (tenant("analysis-tenant"), vid("2025-01.r2025-04"));
    let classified = terms();
    let r = receipt(&source, "2025-04-30T15:00:00Z", TABLE, classified);
    let fetched = Fetched {
        receipt: &r,
        payload: TABLE,
        classified_terms: Some(&classified),
        valid: (utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")),
    };
    let mut stores = Admission::new();
    let payload = stored(
        stores
            .admit(&gate, &scope(&who, &source, &v), &fetched)
            .unwrap(),
    );
    let vintage = IngestVintage::observed(
        v,
        &r,
        &released(
            "PSM 2025-04",
            TABLE,
            APRIL_AT,
            ReleaseBasis::PublisherTimestamp,
        ),
        PARSER,
    )
    .unwrap();
    let table = payload.parse(&stores.analysis, &schema()).unwrap();
    observe(&table, &vintage, &spec(payload.label()), |_| {
        Ok((utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")))
    })
    .unwrap()
}

#[test]
fn every_observation_carries_vintage_stamp_lane_class_and_rights() {
    let observations = ingest_once();
    // Two records, three value columns each.
    assert_eq!(observations.len(), 6);
    for o in &observations {
        assert_eq!(o.vintage, vid("2025-01.r2025-04"));
        assert_eq!(
            o.stamp.vintage(),
            Some(&vid("2025-01.r2025-04")),
            "FE-05: {o:?}"
        );
        assert_eq!(o.stamp.available(), utc(APRIL_AT));
        assert_eq!(o.stamp.recorded(), utc("2026-12-01T00:00:00Z"));
        assert_eq!(
            o.stamp.valid(),
            (utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z"))
        );
        assert_eq!(
            (o.lane, &o.evidence),
            (EvidenceLane::PublicObserved, &EvidenceClass::Measured)
        );
        assert!(o.rights.sources.contains(&eia()));
        assert!(o.gate_eligible);
        assert!(
            !matches!(o.value, KnowledgeState::Pending { .. }),
            "never Pending"
        );
    }
    // Canonical order: subject, then key. An empty cell is Unknown.
    let keys: Vec<_> = observations
        .iter()
        .map(|o| (o.subject.as_str(), o.key))
        .collect();
    assert_eq!(
        keys,
        [
            ("110000307695", "CAPACITY_BPD"),
            ("110000307695", "NAME"),
            ("110000307695", "STATE"),
            ("110041234567", "CAPACITY_BPD"),
            ("110041234567", "NAME"),
            ("110041234567", "STATE"),
        ]
    );
    assert_eq!(observations[0].value, KnowledgeState::Unknown);
    assert_eq!(
        observations[3].value,
        KnowledgeState::Known {
            value: "250000".into(),
            estimated: false
        }
    );
    // The same bytes through fresh stores yield the same observations.
    assert_eq!(ingest_once(), observations);
}

#[test]
fn observations_refuse_world_lanes_and_undeclared_keys() {
    let table = schema().parse_csv(TABLE).unwrap();
    let vintage = IngestVintage::first_fetch(
        vid("2025-01.f2026-11"),
        &receipt(&eia(), "2026-11-20T00:00:00Z", TABLE, terms()),
        "release unknown",
        PARSER,
    );
    let rights = eia_label();
    let period =
        |_: &forl_ingest::Record| Ok((utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")));
    let world = ObservationSpec {
        lane: EvidenceLane::SyntheticTruth,
        ..spec(&rights)
    };
    assert!(matches!(
        observe(&table, &vintage, &world, period),
        Err(IngestError::Misuse { .. })
    ));
    let undeclared = ObservationSpec {
        keys: &["FLARE"],
        ..spec(&rights)
    };
    assert!(matches!(
        observe(&table, &vintage, &undeclared, period),
        Err(IngestError::Misuse { .. })
    ));
    // A reversed period is a stamp error, not a refusal.
    let reversed = observe(&table, &vintage, &spec(&rights), |_| {
        Ok((utc("2025-02-01T00:00:00Z"), utc("2025-01-01T00:00:00Z")))
    })
    .unwrap_err();
    assert!(matches!(reversed, IngestError::Stamp(_)));
    assert!(reversed.to_refusal().unwrap().is_none());
}

// ---------------------------------------------------------------------------------------------------------------------
// Review fixes (2026-12-04): byte-bound observations, release evidence kept, corrections, stand-ins, idempotency,
// admission order
// ---------------------------------------------------------------------------------------------------------------------

fn april_vintage() -> IngestVintage {
    IngestVintage::observed(
        vid("2025-01.r2025-04"),
        &receipt(&eia(), "2025-04-30T15:00:00Z", APRIL, terms()),
        &released(
            "PSM 2025-04, January preliminary",
            APRIL,
            APRIL_AT,
            ReleaseBasis::PublisherTimestamp,
        ),
        PARSER,
    )
    .unwrap()
}

fn calendar_day(label: &str, bytes: &[u8], day: &str) -> ReleaseEvidence {
    ReleaseEvidence::new(
        label,
        b3(bytes),
        b3(format!("release calendar for {label}").as_bytes()),
        (
            utc(&format!("{day}T00:00:00Z")),
            utc(&format!("{day}T23:59:59Z")),
        ),
        ReleaseBasis::ReleaseCalendar,
        None,
    )
    .unwrap()
}

const MODES: [SelectionMode; 2] = [
    SelectionMode::PubliclyAvailableAtTime,
    SelectionMode::RecordedBySystem,
];

#[test]
fn observe_takes_availability_only_from_the_vintage_whose_bytes_it_parsed() {
    let april = april_vintage();
    let rights = eia_label();
    let period =
        |_: &forl_ingest::Record| Ok((utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")));
    // June's table stamped with April's vintage would carry April availability: 510 `vintage_not_observed`.
    let planted = observe(
        &schema().parse_csv(JUNE).unwrap(),
        &april,
        &spec(&rights),
        period,
    )
    .unwrap_err();
    assert_refusal(
        &planted,
        510,
        3,
        Some("vintage_not_observed"),
        "forl-ingest",
    );
    // The table parsed from April's own bytes is stamped.
    let table = schema().parse_csv(APRIL).unwrap();
    assert_eq!(table.bytes(), april.bytes());
    let honest = observe(&table, &april, &spec(&rights), period).unwrap();
    assert!(!honest.is_empty());
    assert!(honest.iter().all(|o| o.gate_eligible));
    // A label without the vintage's source would shed its rights (INV-DATA-07): a misuse, empty or foreign alike.
    let empty = forl_src::RightsLabel::default();
    let foreign = catalogue()
        .row(&src("SRC:EPA-11"))
        .unwrap()
        .rights()
        .unwrap()
        .label();
    assert!(!foreign.sources.contains(&eia()));
    for label in [&empty, &foreign] {
        assert!(matches!(
            observe(&table, &april, &spec(label), period),
            Err(IngestError::Misuse { .. })
        ));
    }
}

#[test]
fn a_first_fetch_of_released_bytes_never_displaces_the_release_evidence() {
    let release = IngestVintage::observed(
        vid("2025-01.r2025-04"),
        &receipt(&eia(), "2026-11-20T00:00:00Z", APRIL, terms()),
        &calendar_day("PSM 2025-04, January preliminary", APRIL, "2025-04-30"),
        PARSER,
    )
    .unwrap();
    let fetch = IngestVintage::first_fetch(
        vid("2025-01.f2025-04"),
        &receipt(&eia(), "2025-04-30T15:00:00Z", APRIL, terms()),
        "release unknown",
        PARSER,
    );
    for [first, second] in [
        [release.clone(), fetch.clone()],
        [fetch.clone(), release.clone()],
    ] {
        let mut ledger = VintageLedger::new();
        let kept = first.vintage().clone();
        assert_eq!(ledger.record(first).unwrap(), Recorded::New);
        assert_eq!(
            ledger.record(second).unwrap(),
            Recorded::Republication { kept }
        );
        // The public read keeps its release evidence, from the late end of the calendar day.
        let public = ledger
            .as_known_at(
                &eia(),
                utc("2025-05-01T00:00:00Z"),
                SelectionMode::PubliclyAvailableAtTime,
            )
            .unwrap();
        assert!(matches!(
            public.payload(),
            PayloadKind::ObservedPayload {
                evidence: AvailabilityEvidence::Release { .. }
            }
        ));
        assert!(
            ledger
                .as_known_at(
                    &eia(),
                    utc("2025-04-30T20:00:00Z"),
                    SelectionMode::PubliclyAvailableAtTime
                )
                .is_err()
        );
        // FORL's own read starts from its 15:00 receipt.
        for (at, readable) in [
            ("2025-04-30T16:00:00Z", true),
            ("2025-04-30T14:00:00Z", false),
        ] {
            assert_eq!(
                ledger
                    .as_known_at(&eia(), utc(at), SelectionMode::RecordedBySystem)
                    .is_ok(),
                readable,
                "{at}"
            );
        }
    }
}

#[test]
fn a_correction_outranks_the_file_it_corrects_whatever_their_intervals() {
    // The original is dated only to its release-calendar day; the correction carries a publisher timestamp that
    // falls inside that day, so the original's late end is later than the correction's.
    let mut ledger = VintageLedger::new();
    let original = IngestVintage::observed(
        vid("2025-02.r1"),
        &receipt(&eia(), "2025-03-12T10:00:00Z", APRIL, terms()),
        &calendar_day("PSM 2025-03, February", APRIL, "2025-03-12"),
        PARSER,
    )
    .unwrap();
    let corrected = IngestVintage::observed(
        vid("2025-02.r2"),
        &receipt(&eia(), "2025-03-12T16:00:00Z", JUNE, terms()),
        &released(
            "PSM 2025-03, February, corrected",
            JUNE,
            "2025-03-12T15:00:00Z",
            ReleaseBasis::PublisherTimestamp,
        ),
        PARSER,
    )
    .unwrap()
    .superseding(vid("2025-02.r1"));
    assert_eq!(ledger.record(original).unwrap(), Recorded::New);
    assert_eq!(
        ledger.record(corrected).unwrap(),
        Recorded::Correction {
            supersedes: vid("2025-02.r1")
        }
    );
    for mode in MODES {
        let read = ledger
            .as_known_at(&eia(), utc("2025-03-13T00:00:00Z"), mode)
            .unwrap();
        assert_eq!(read.vintage(), &vid("2025-02.r2"), "{mode:?}");
    }
    let exploratory = ledger
        .as_known_at_exploratory(&eia(), utc("2025-03-13T00:00:00Z"))
        .unwrap();
    assert_eq!(exploratory.vintage.vintage(), &vid("2025-02.r2"));
    // Before the correction is out, FORL's own read is the original.
    let read = ledger
        .as_known_at(
            &eia(),
            utc("2025-03-12T12:00:00Z"),
            SelectionMode::RecordedBySystem,
        )
        .unwrap();
    assert_eq!(read.vintage(), &vid("2025-02.r1"));
}

#[test]
fn a_stand_in_for_a_later_release_refuses_instead_of_reading_an_older_vintage() {
    // April is observed. The May release was never captured; a July download stands for it, nominally May 31.
    let mut ledger = VintageLedger::new();
    ledger.record(april_vintage()).unwrap();
    let nominal = AvailabilityInterval::new(
        utc("2025-05-31T00:00:00Z"),
        utc("2025-05-31T00:00:00Z"),
        AvailabilityBasis::Reconstructed {
            lag_upper: LagBound::Days(60),
        },
    )
    .unwrap();
    ledger
        .record(IngestVintage::reconstructed_latest(
            vid("2025-01.latest"),
            &receipt(&eia(), "2025-07-01T00:00:00Z", JUNE, terms()),
            "PSM 2025-05, January revised",
            nominal,
            PARSER,
        ))
        .unwrap();
    for mode in MODES {
        // Before May 31 the April release is the honest answer.
        let read = ledger.as_known_at(&eia(), utc(CUTOFF), mode).unwrap();
        assert_eq!(read.vintage(), &vid("2025-01.r2025-04"), "{mode:?}");
        // On June 5 the May release was knowable but only its stand-in is held: April would hide it.
        let error = ledger
            .as_known_at(&eia(), utc("2025-06-05T00:00:00Z"), mode)
            .unwrap_err();
        assert_refusal(&error, 510, 3, Some("vintage_not_observed"), "forl-ingest");
    }
}

#[test]
fn recording_a_vintage_again_after_a_republication_is_idempotent() {
    let mut ledger = VintageLedger::new();
    let april = april_vintage();
    assert_eq!(ledger.record(april.clone()).unwrap(), Recorded::New);
    let refetch = IngestVintage::first_fetch(
        vid("2025-01.f2025-05"),
        &receipt(&eia(), "2025-05-02T00:00:00Z", APRIL, terms()),
        "release unknown",
        PARSER,
    );
    let kept = Recorded::Republication {
        kept: vid("2025-01.r2025-04"),
    };
    assert_eq!(ledger.record(refetch).unwrap(), kept);
    assert_eq!(ledger.record(april).unwrap(), kept);
    assert_eq!(ledger.vintages(&eia()).len(), 1);
    assert_eq!(ledger.vintages(&eia())[0].receipts().len(), 2);
    // The id reused for other bytes is still a misuse.
    let other = IngestVintage::observed(
        vid("2025-01.r2025-04"),
        &receipt(&eia(), "2025-06-30T15:00:00Z", JUNE, terms()),
        &released(
            "PSM 2025-06",
            JUNE,
            JUNE_AT,
            ReleaseBasis::PublisherTimestamp,
        ),
        PARSER,
    )
    .unwrap();
    assert!(matches!(
        ledger.record(other),
        Err(IngestError::Misuse { .. })
    ));
}

#[test]
fn admission_refuses_a_failed_response_and_writes_nothing_before_the_stamp_is_valid() {
    let catalogue = catalogue();
    let eia = eia();
    let grants = [public_domain(&eia)];
    let gate = Gatekeeper {
        catalogue: &catalogue,
        grants: &grants,
        revocations: &[],
    };
    let (who, v) = (tenant("analysis-tenant"), vid("2025-01.r2025-04"));
    let root = scratch("orphan");
    let mut stores = Admission {
        analysis: Journal::create(&root).unwrap_or_else(|e| panic!("{e}")),
        quarantine: journal("orphan-quarantine"),
    };
    let blobs = |root: &Path| {
        fs::read_dir(root.join("cas")).map_or(0, |entries| entries.filter_map(Result::ok).count())
    };
    let before = blobs(&root);
    // A 403 body is not a payload.
    let forbidden = FetchReceipt::new(
        FetchSpec {
            source: eia.clone(),
            route: "https://example.invalid/fixture.csv".into(),
            fetched_utc: utc("2026-11-20T00:00:00Z"),
            http_status: 403,
            mirror: None,
            key_ref: None,
            terms_snapshot: terms(),
        },
        TABLE,
    );
    let classified = terms();
    let fetched = Fetched {
        receipt: &forbidden,
        payload: TABLE,
        classified_terms: Some(&classified),
        valid: (utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")),
    };
    assert!(matches!(
        stores.admit(&gate, &scope(&who, &eia, &v), &fetched),
        Err(IngestError::Misuse { .. })
    ));
    // A reversed valid period fails its stamp before any byte reaches the store.
    let ok = receipt(&eia, "2026-11-20T00:00:00Z", TABLE, terms());
    let reversed = Fetched {
        receipt: &ok,
        valid: (utc("2025-02-01T00:00:00Z"), utc("2025-01-01T00:00:00Z")),
        ..fetched
    };
    assert!(matches!(
        stores.admit(&gate, &scope(&who, &eia, &v), &reversed),
        Err(IngestError::Stamp(_))
    ));
    assert_eq!(blobs(&root), before, "no orphan blob");
    // The honest admission writes its blob.
    let honest = Fetched {
        valid: (utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")),
        ..reversed
    };
    stored(
        stores
            .admit(&gate, &scope(&who, &eia, &v), &honest)
            .unwrap(),
    );
    assert!(blobs(&root) > before);
}
