//! BD-062 durable capture regressions. All payloads and release evidence are
//! deterministic fixtures; no network access or wall-clock selection is used.

use forl_ingest::{
    Admitted, AvailabilityBasis, AvailabilityInterval, CaptureProof, DurableVintageLedger,
    FetchReceipt, FetchSpec, Fetched, Gatekeeper, IngestError, IngestVintage, ParserId, Recorded,
    ReleaseBasis, ReleaseEvidence, SelectionMode, StoredPayload, Stores, UseScope,
};
use forl_src::{
    ArtifactScope, ArtifactType, AxisStamp, Digest32, GrantBasis, GrantSpec, Grantee,
    INGEST_CAPTURE_SCHEMA, IngestCaptureRecord, KeyRef, LagBound, Revocability, SchemaId,
    SourceCatalog, SourceId, StatuteRef, TenantId, Territories, UseAction, UseGrant, UseGrantId,
    UsePurpose, UtcInstant, VintageId,
};
use forl_store::{Anchor, Body, Entry, Journal, Metadata, installed_phase};
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

const PARSER: ParserId = ParserId {
    name: "durable-fixture",
    version: "1.0.0",
};
const PARSERS: &[ParserId] = &[PARSER];

fn b3(bytes: &[u8]) -> Digest32 {
    Digest32::of_content(bytes)
}
fn source() -> SourceId {
    SourceId::parse("SRC:EIA-01").unwrap()
}
fn vintage(id: &str) -> VintageId {
    VintageId::parse(id).unwrap()
}

fn scratch(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    loop {
        let p = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "durable-vintage-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        match fs::create_dir_all(p.parent().unwrap()).and_then(|()| fs::create_dir(&p)) {
            Ok(()) => return p,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("{e}"),
        }
    }
}

struct Harness {
    root: PathBuf,
    journal: Journal,
    quarantine: Journal,
    catalogue: SourceCatalog,
    grants: Vec<UseGrant>,
}

impl Harness {
    fn new(label: &str) -> Self {
        let root = scratch(label);
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
        let catalogue = SourceCatalog::load(&dir, installed_phase(&dir).unwrap()).unwrap();
        let grant = UseGrant::new(GrantSpec {
            id: UseGrantId::parse("durable-eia-public-domain").unwrap(),
            grantee: Grantee::EveryTenant,
            source: source(),
            scope: ArtifactScope::whole_source(ArtifactType::Bytes),
            actions: BTreeSet::from([UseAction::Fetch, UseAction::Retain, UseAction::Analyze]),
            purposes: UsePurpose::ALL.into_iter().collect(),
            valid_from: UtcInstant(0),
            valid_until: None,
            territory: Territories::Any,
            conditions: BTreeSet::new(),
            basis: GrantBasis::PublicDomain(StatuteRef::parse("17-usc-105").unwrap()),
            evidence: Vec::new(),
            revocability: Revocability::Irrevocable,
        })
        .unwrap();
        Self {
            journal: Journal::create(&root).unwrap(),
            root,
            quarantine: Journal::create(&scratch("quarantine")).unwrap(),
            catalogue,
            grants: vec![grant],
        }
    }

    fn ledger(&mut self) -> DurableVintageLedger {
        let head = self.journal.head();
        DurableVintageLedger::rebuild(&mut self.journal, head, PARSERS).unwrap()
    }

    fn admit(&mut self, id: &str, bytes: &[u8], fetched: i64) -> (StoredPayload, FetchReceipt) {
        let receipt = FetchReceipt::new(
            FetchSpec {
                source: source(),
                route: "https://example.invalid/release.csv".into(),
                fetched_utc: UtcInstant(fetched),
                http_status: 200,
                mirror: Some("official-archive".into()),
                key_ref: Some(KeyRef::parse("eia").unwrap()),
                terms_snapshot: b3(b"fixture terms"),
            },
            bytes,
        );
        let tenant = TenantId::parse("durable-reader").unwrap();
        let s = source();
        let v = vintage(id);
        let scope = UseScope {
            tenant: &tenant,
            source: &s,
            vintage: &v,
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
        let admitted = gate
            .admit(
                &permit,
                &scope,
                &Fetched {
                    receipt: &receipt,
                    payload: bytes,
                    classified_terms: Some(&receipt.spec().terms_snapshot),
                    valid: (UtcInstant(0), UtcInstant(10)),
                },
                &mut Stores {
                    analysis: &mut self.journal,
                    quarantine: &mut self.quarantine,
                },
            )
            .unwrap();
        let Admitted::Stored(stored) = admitted else {
            panic!("fixture payload quarantined");
        };
        (stored, receipt)
    }

    fn capture(
        &mut self,
        ledger: &mut DurableVintageLedger,
        id: &str,
        bytes: &[u8],
        fetched: i64,
        available: i64,
        previous: Option<&str>,
    ) -> (Anchor, IngestVintage, StoredPayload) {
        let (stored, receipt) = self.admit(id, bytes, fetched);
        let release = ReleaseEvidence::new(
            id,
            b3(bytes),
            b3(format!("release evidence {id}").as_bytes()),
            (UtcInstant(available - 1), UtcInstant(available)),
            ReleaseBasis::Reconstructed {
                lag_upper: LagBound::Days(60),
            },
            None,
        )
        .unwrap();
        let mut v = IngestVintage::observed(vintage(id), &receipt, &release, PARSER).unwrap();
        if let Some(previous) = previous {
            v = v.superseding(vintage(previous));
        }
        let expected = self.journal.head();
        let recorded = ledger
            .append(
                &mut self.journal,
                expected,
                &stored,
                CaptureProof {
                    vintage: &v,
                    receipt: &receipt,
                    release: Some(&release),
                },
                UtcInstant(fetched + 2),
                PARSERS,
            )
            .unwrap();
        (recorded.anchor, v, stored)
    }
}

fn capture_body(journal: &mut Journal, anchor: Anchor) -> (Metadata, Vec<u8>) {
    let record = journal.read(anchor.seq).unwrap().unwrap();
    let Entry::Data { meta, body } = record.entry else {
        panic!("capture record expected");
    };
    let bytes = match body {
        Body::Inline(bytes) => bytes,
        Body::Cas(blob) => journal.blobs().read(blob).unwrap(),
    };
    (meta, bytes)
}

fn code(error: &IngestError) -> u16 {
    error.to_refusal().unwrap().unwrap().code().value()
}

#[test]
fn reopen_preserves_exact_provenance_republication_and_correction_selection() {
    let mut h = Harness::new("reopen");
    let mut ledger = h.ledger();
    let (first, _, _) = h.capture(&mut ledger, "jan-r1", b"value,100\n", 500, 200, None);
    let (reposted, _, _) = h.capture(&mut ledger, "jan-republish", b"value,100\n", 600, 190, None);
    let (corrected, original_correction, _) = h.capture(
        &mut ledger,
        "jan-r2",
        b"value,91\n",
        700,
        300,
        Some("jan-republish"),
    );
    assert_eq!(ledger.ledger().vintages(&source()).len(), 2);
    assert_eq!(ledger.ledger().vintages(&source())[0].receipts().len(), 2);
    assert_eq!(ledger.captures().count(), 3);
    let old = ledger
        .ledger()
        .as_known_at(
            &source(),
            UtcInstant(250),
            SelectionMode::PubliclyAvailableAtTime,
        )
        .unwrap();
    assert_eq!(old.bytes(), b3(b"value,100\n"));
    assert_eq!(old.availability().latest(), UtcInstant(190));
    let new = ledger
        .ledger()
        .as_known_at(
            &source(),
            UtcInstant(300),
            SelectionMode::PubliclyAvailableAtTime,
        )
        .unwrap();
    assert_eq!(new.bytes(), b3(b"value,91\n"));
    assert_eq!(new.supersedes(), Some(&vintage("jan-r1")));
    assert_eq!(
        ledger
            .ledger()
            .as_known_at(&source(), UtcInstant(650), SelectionMode::RecordedBySystem)
            .unwrap()
            .bytes(),
        b3(b"value,100\n")
    );

    let expected = ledger.clone();
    drop(h.journal);
    let mut reopened = Journal::open(&h.root).unwrap();
    let head = reopened.head();
    let rebuilt = DurableVintageLedger::rebuild(&mut reopened, head, PARSERS).unwrap();
    assert_eq!(rebuilt, expected);
    for (anchor, bytes) in [
        (first, b"value,100\n".as_slice()),
        (reposted, b"value,100\n".as_slice()),
        (corrected, b"value,91\n".as_slice()),
    ] {
        assert_eq!(
            rebuilt
                .read_payload(&mut reopened, anchor, PARSERS)
                .unwrap(),
            bytes
        );
    }
    let prefix = DurableVintageLedger::rebuild(&mut reopened, first, PARSERS).unwrap();
    assert_eq!(prefix.captures().count(), 1);
    assert_eq!(
        prefix.ledger().vintages(&source())[0]
            .availability()
            .latest(),
        UtcInstant(200)
    );
    let proof = rebuilt.captures().last().unwrap();
    assert_eq!(proof.vintage, original_correction);
    assert_eq!(proof.vintage.supersedes(), Some(&vintage("jan-republish")));
    assert_eq!(
        proof.receipt.spec().mirror.as_deref(),
        Some("official-archive")
    );
    assert_eq!(
        proof.receipt.spec().key_ref.as_ref().map(KeyRef::as_str),
        Some("eia")
    );
    assert_eq!(
        proof.release.as_ref().unwrap().evidence(),
        b3(b"release evidence jan-r2")
    );
    assert!(proof.rights.sources.contains(&source()));
    assert_eq!(proof.stamp.recorded(), UtcInstant(702));
}

#[test]
fn first_fetch_and_reconstructed_latest_keep_their_distinct_read_eligibility() {
    let mut h = Harness::new("provenance");
    let mut ledger = h.ledger();
    for (id, bytes, fetched, reconstructed) in [
        ("jan-first", b"100".as_slice(), 200, false),
        ("jan-latest", b"80".as_slice(), 400, true),
    ] {
        let (stored, receipt) = h.admit(id, bytes, fetched);
        let v = if reconstructed {
            IngestVintage::reconstructed_latest(
                vintage(id),
                &receipt,
                "uncaptured January release",
                AvailabilityInterval::new(
                    UtcInstant(300),
                    UtcInstant(300),
                    AvailabilityBasis::ReleaseCalendar,
                )
                .unwrap(),
                PARSER,
            )
        } else {
            IngestVintage::first_fetch(vintage(id), &receipt, "release unknown", PARSER)
        };
        let head = h.journal.head();
        ledger
            .append(
                &mut h.journal,
                head,
                &stored,
                CaptureProof {
                    vintage: &v,
                    receipt: &receipt,
                    release: None,
                },
                UtcInstant(fetched + 2),
                PARSERS,
            )
            .unwrap();
    }
    let head = h.journal.head();
    let rebuilt = DurableVintageLedger::rebuild(&mut h.journal, head, PARSERS).unwrap();
    assert_eq!(rebuilt, ledger);
    assert_eq!(
        code(
            &rebuilt
                .ledger()
                .as_known_at(
                    &source(),
                    UtcInstant(350),
                    SelectionMode::PubliclyAvailableAtTime
                )
                .unwrap_err()
        ),
        510
    );
    assert_eq!(
        rebuilt
            .ledger()
            .as_known_at(&source(), UtcInstant(250), SelectionMode::RecordedBySystem)
            .unwrap()
            .bytes(),
        b3(b"100")
    );
    assert_eq!(
        code(
            &rebuilt
                .ledger()
                .as_known_at(&source(), UtcInstant(350), SelectionMode::RecordedBySystem)
                .unwrap_err()
        ),
        510
    );
    let exploratory = rebuilt
        .ledger()
        .as_known_at_exploratory(&source(), UtcInstant(350))
        .unwrap();
    assert_eq!(exploratory.vintage.bytes(), b3(b"80"));
    assert!(!exploratory.gate_eligible);
}

#[test]
fn refused_append_preserves_log_and_projection_and_an_honest_retry_succeeds() {
    let mut h = Harness::new("atomic");
    let mut ledger = h.ledger();
    let stale = h.journal.head();
    let (stored, receipt) = h.admit("jan", b"100", 200);
    let v = IngestVintage::first_fetch(vintage("jan"), &receipt, "release unknown", PARSER);
    let proof = CaptureProof {
        vintage: &v,
        receipt: &receipt,
        release: None,
    };
    let before = ledger.clone();
    let head = h.journal.head();
    let error = ledger
        .append(
            &mut h.journal,
            stale,
            &stored,
            proof,
            UtcInstant(202),
            PARSERS,
        )
        .unwrap_err();
    assert_eq!(code(&error), 502);
    assert_eq!(ledger, before);
    assert_eq!(h.journal.head(), head);
    let error = ledger
        .append(&mut h.journal, head, &stored, proof, UtcInstant(202), &[])
        .unwrap_err();
    assert_eq!(code(&error), 902);
    assert_eq!(ledger, before);
    assert_eq!(h.journal.head(), head);
    let error = ledger
        .append(
            &mut h.journal,
            head,
            &stored,
            proof,
            UtcInstant(199),
            PARSERS,
        )
        .unwrap_err();
    assert_eq!(code(&error), 902);
    assert_eq!(ledger, before);
    assert_eq!(h.journal.head(), head);
    let result = ledger
        .append(
            &mut h.journal,
            head,
            &stored,
            proof,
            UtcInstant(202),
            PARSERS,
        )
        .unwrap();
    assert_eq!(result.recorded, Recorded::New);
    assert_eq!(ledger.watermark(), h.journal.head());
}

#[test]
fn corrections_need_their_recorded_parent_and_foreign_admissions_refuse() {
    let mut h = Harness::new("missing-parent");
    let mut ledger = h.ledger();
    let (stored, receipt) = h.admit("jan-r2", b"91", 200);
    let v = IngestVintage::first_fetch(vintage("jan-r2"), &receipt, "release unknown", PARSER)
        .superseding(vintage("never-recorded"));
    let proof = CaptureProof {
        vintage: &v,
        receipt: &receipt,
        release: None,
    };
    let head = h.journal.head();
    let before = ledger.clone();
    assert!(matches!(
        ledger.append(
            &mut h.journal,
            head,
            &stored,
            proof,
            UtcInstant(202),
            PARSERS
        ),
        Err(IngestError::Misuse { .. })
    ));
    assert_eq!(ledger, before);
    assert_eq!(h.journal.head(), head);
    let mut other = Harness::new("foreign");
    let mut foreign = other.ledger();
    other.admit("another-source-payload", b"91", 200);
    let head = other.journal.head();
    let error = foreign
        .append(
            &mut other.journal,
            head,
            &stored,
            proof,
            UtcInstant(202),
            PARSERS,
        )
        .unwrap_err();
    assert_eq!(code(&error), 502);
    assert_eq!(other.journal.head(), head);
    assert_eq!(foreign.captures().count(), 0);
}

#[test]
fn malformed_or_uninstalled_capture_fails_without_a_partial_projection() {
    let mut h = Harness::new("unknown-parser");
    let mut ledger = h.ledger();
    let (good, _, _) = h.capture(&mut ledger, "jan", b"100", 200, 100, None);
    let before = ledger.clone();
    let (meta, bytes) = capture_body(&mut h.journal, good);
    let mut frame = IngestCaptureRecord::decode(&bytes).unwrap();
    frame.parser_version = "uninstalled".into();
    let bad = h.journal.append(good, meta, &frame.encode()).unwrap();
    assert_eq!(
        code(&ledger.catch_up(&mut h.journal, bad, PARSERS).unwrap_err()),
        902
    );
    assert_eq!(ledger, before);
    assert!(DurableVintageLedger::rebuild(&mut h.journal, bad, PARSERS).is_err());
    assert_eq!(
        DurableVintageLedger::rebuild(&mut h.journal, good, PARSERS).unwrap(),
        before
    );
}

#[test]
fn forged_capture_fields_and_versions_refuse_at_replay() {
    for mutation in 0..6 {
        let mut h = Harness::new("forgery");
        let mut ledger = h.ledger();
        let (good, _, _) = h.capture(&mut ledger, "jan", b"100", 200, 100, None);
        let before = ledger.clone();
        let (mut meta, bytes) = capture_body(&mut h.journal, good);
        let mut frame = IngestCaptureRecord::decode(&bytes).unwrap();
        match mutation {
            0 => frame.payload[0] ^= 1,
            1 => frame.fetch.route.push_str("-forged"),
            2 => frame.admission_seq = good.seq,
            3 => meta.rights.sources.clear(),
            4 => meta.schema = SchemaId::parse("forl.ingest.capture.v2").unwrap(),
            5 => {
                let AxisStamp::Utc(stamp) = &meta.stamp else {
                    panic!("UTC");
                };
                meta.stamp = AxisStamp::Utc(
                    forl_src::QuadTemporalStamp::new(
                        forl_src::TimeAxis::Utc,
                        stamp.valid(),
                        stamp.collected(),
                        UtcInstant(99),
                        stamp.recorded(),
                        stamp.vintage().cloned(),
                    )
                    .unwrap(),
                );
            }
            _ => unreachable!(),
        }
        let bad = h.journal.append(good, meta, &frame.encode()).unwrap();
        assert!(
            ledger.catch_up(&mut h.journal, bad, PARSERS).is_err(),
            "mutation {mutation}"
        );
        assert_eq!(ledger, before, "mutation {mutation}");
    }
}

#[test]
fn backup_retains_provenance_and_payload_without_orphan_source_cas_objects() {
    let mut h = Harness::new("backup");
    let mut ledger = h.ledger();
    let payload = vec![b'a'; 16_384];
    let (anchor, _, stored) = h.capture(&mut ledger, "large", &payload, 200, 100, None);
    let orphan = h.journal.blobs().put(b"cited by no record").unwrap();
    let backup = scratch("backup-copy");
    assert_eq!(h.journal.backup_to(&backup).unwrap(), anchor);
    assert!(!backup.join("cas").join(orphan.digest.to_string()).exists());
    let mut reopened = Journal::open(&backup).unwrap();
    // The source-vintage record cites the raw blob, so a backup holds it too.
    assert_eq!(reopened.blobs().read(stored.blob()).unwrap(), payload);
    let rebuilt = DurableVintageLedger::rebuild(&mut reopened, anchor, PARSERS).unwrap();
    assert_eq!(rebuilt, ledger);
    assert_eq!(
        rebuilt
            .read_payload(&mut reopened, anchor, PARSERS)
            .unwrap(),
        payload
    );
}

#[test]
fn missing_or_corrupt_capture_cas_never_uses_cached_success() {
    let mut h = Harness::new("cas-corruption");
    let mut ledger = h.ledger();
    let (anchor, _, _) = h.capture(&mut ledger, "large", &vec![b'x'; 16_384], 200, 100, None);
    let record = h.journal.read(anchor.seq).unwrap().unwrap();
    let Entry::Data {
        body: Body::Cas(blob),
        ..
    } = record.entry
    else {
        panic!("large capture uses CAS");
    };
    let path = h.root.join("cas").join(blob.digest.to_string());
    let held = h.root.join("held-capture");
    fs::rename(&path, &held).unwrap();
    assert_eq!(
        code(
            &ledger
                .read_payload(&mut h.journal, anchor, PARSERS)
                .unwrap_err()
        ),
        506
    );
    fs::rename(&held, &path).unwrap();
    let mut bytes = fs::read(&path).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(&path, bytes).unwrap();
    assert_eq!(
        code(
            &ledger
                .read_payload(&mut h.journal, anchor, PARSERS)
                .unwrap_err()
        ),
        505
    );
}

#[test]
fn torn_tail_recovery_preserves_the_acknowledged_vintages_and_allows_catch_up() {
    let mut h = Harness::new("torn-tail");
    let mut ledger = h.ledger();
    let (anchor, _, _) = h.capture(&mut ledger, "jan", b"100", 200, 100, None);
    let before = ledger.ledger().clone();
    drop(h.journal);
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(h.root.join("journal.provisional"))
        .unwrap();
    file.write_all(b"FRL1").unwrap();
    file.sync_all().unwrap();
    drop(file);
    let mut reopened = Journal::open(&h.root).unwrap();
    let recovered = reopened.head();
    assert_eq!(recovered.seq, anchor.seq + 1);
    assert!(matches!(
        reopened.read(recovered.seq).unwrap().unwrap().entry,
        Entry::RecoveredTail { discarded_bytes: 4 }
    ));
    ledger.catch_up(&mut reopened, recovered, PARSERS).unwrap();
    assert_eq!(ledger.ledger(), &before);
    assert_eq!(ledger.captures().count(), 1);
    assert_eq!(
        ledger.read_payload(&mut reopened, anchor, PARSERS).unwrap(),
        b"100"
    );
    assert_eq!(
        DurableVintageLedger::rebuild(&mut reopened, recovered, PARSERS).unwrap(),
        ledger
    );
}

#[test]
fn legacy_admission_alone_cannot_mint_observed_release_history() {
    let mut h = Harness::new("legacy");
    h.admit("jan", b"100", 200);
    let ledger = h.ledger();
    assert_eq!(ledger.captures().count(), 0);
    assert_eq!(
        code(
            &ledger
                .ledger()
                .as_known_at(
                    &source(),
                    UtcInstant(300),
                    SelectionMode::PubliclyAvailableAtTime
                )
                .unwrap_err()
        ),
        510
    );
    assert_eq!(INGEST_CAPTURE_SCHEMA, "forl.ingest.capture.v1");
}

#[test]
fn durable_queries_apply_recording_time_independently_of_fetch_and_release_time() {
    let mut h = Harness::new("dual-cutoff");
    let mut ledger = h.ledger();
    let (stored, receipt) = h.admit("jan", b"100", 30);
    let release = ReleaseEvidence::new(
        "published",
        b3(b"100"),
        b3(b"archived release"),
        (UtcInstant(19), UtcInstant(20)),
        ReleaseBasis::PublisherTimestamp,
        None,
    )
    .unwrap();
    let v = IngestVintage::observed(vintage("jan"), &receipt, &release, PARSER).unwrap();
    let head = h.journal.head();
    ledger
        .append(
            &mut h.journal,
            head,
            &stored,
            CaptureProof {
                vintage: &v,
                receipt: &receipt,
                release: Some(&release),
            },
            UtcInstant(60),
            PARSERS,
        )
        .unwrap();
    for mode in [
        SelectionMode::PubliclyAvailableAtTime,
        SelectionMode::RecordedBySystem,
    ] {
        assert_eq!(
            code(
                &ledger
                    .as_known_at(&source(), UtcInstant(40), UtcInstant(59), mode)
                    .unwrap_err()
            ),
            510
        );
        assert_eq!(
            ledger
                .as_known_at(&source(), UtcInstant(40), UtcInstant(60), mode)
                .unwrap(),
            v
        );
    }
    assert_eq!(
        ledger
            .as_known_at(
                &source(),
                UtcInstant(25),
                UtcInstant(60),
                SelectionMode::PubliclyAvailableAtTime
            )
            .unwrap(),
        v
    );
    assert!(
        ledger
            .as_known_at(
                &source(),
                UtcInstant(25),
                UtcInstant(60),
                SelectionMode::RecordedBySystem
            )
            .is_err()
    );
    let head = h.journal.head();
    let rebuilt = DurableVintageLedger::rebuild(&mut h.journal, head, PARSERS).unwrap();
    assert_eq!(
        rebuilt
            .as_known_at(
                &source(),
                UtcInstant(40),
                UtcInstant(60),
                SelectionMode::RecordedBySystem
            )
            .unwrap(),
        v
    );
}

#[test]
fn invalid_retained_anchors_and_future_admissions_are_rejected() {
    let mut h = Harness::new("anchors");
    let mut ledger = h.ledger();
    let (good, _, _) = h.capture(&mut ledger, "jan", b"100", 200, 100, None);
    for anchor in [
        Anchor {
            seq: 0,
            head: Digest32::from_bytes([1; 32]),
        },
        Anchor {
            seq: good.seq + 1,
            head: good.head,
        },
        Anchor {
            seq: good.seq,
            head: Digest32::from_bytes([2; 32]),
        },
    ] {
        assert_eq!(
            code(&DurableVintageLedger::rebuild(&mut h.journal, anchor, PARSERS).unwrap_err()),
            502
        );
    }
    let before = ledger.clone();
    let (meta, bytes) = capture_body(&mut h.journal, good);
    let mut frame = IngestCaptureRecord::decode(&bytes).unwrap();
    frame.admission_seq = good.seq + 1;
    let bad = h.journal.append(good, meta, &frame.encode()).unwrap();
    assert_eq!(
        code(&ledger.catch_up(&mut h.journal, bad, PARSERS).unwrap_err()),
        902
    );
    assert_eq!(ledger, before);
}

#[test]
fn embargo_transformed_release_evidence_is_retained_exactly_after_reopen() {
    let mut h = Harness::new("embargo");
    let mut ledger = h.ledger();
    let (stored, receipt) = h.admit("embargoed", b"100", 50);
    let release = ReleaseEvidence::new(
        "embargoed release",
        b3(b"100"),
        b3(b"embargo evidence"),
        (UtcInstant(10), UtcInstant(20)),
        ReleaseBasis::PublisherTimestamp,
        Some(UtcInstant(35)),
    )
    .unwrap();
    let v = IngestVintage::observed(vintage("embargoed"), &receipt, &release, PARSER).unwrap();
    assert_eq!(
        (v.availability().earliest(), v.availability().latest()),
        (UtcInstant(35), UtcInstant(35))
    );
    let expected_rights = stored.label().clone();
    let head = h.journal.head();
    ledger
        .append(
            &mut h.journal,
            head,
            &stored,
            CaptureProof {
                vintage: &v,
                receipt: &receipt,
                release: Some(&release),
            },
            UtcInstant(52),
            PARSERS,
        )
        .unwrap();
    drop(h.journal);
    let mut reopened = Journal::open(&h.root).unwrap();
    let head = reopened.head();
    let rebuilt = DurableVintageLedger::rebuild(&mut reopened, head, PARSERS).unwrap();
    let capture = rebuilt.captures().next().unwrap();
    assert_eq!(capture.release.as_ref(), Some(&release));
    assert_eq!(capture.receipt, receipt);
    assert_eq!(capture.vintage, v);
    assert_eq!(capture.rights, expected_rights);
    assert!(
        rebuilt
            .as_known_at(
                &source(),
                UtcInstant(34),
                UtcInstant(52),
                SelectionMode::PubliclyAvailableAtTime
            )
            .is_err()
    );
    assert_eq!(
        rebuilt
            .as_known_at(
                &source(),
                UtcInstant(35),
                UtcInstant(52),
                SelectionMode::PubliclyAvailableAtTime
            )
            .unwrap(),
        v
    );
}

#[test]
fn a_recorded_time_view_never_admits_a_correction_without_its_parent() {
    let mut h = Harness::new("recorded-parent");
    let mut ledger = h.ledger();
    h.capture(&mut ledger, "jan-r1", b"100", 500, 100, None);
    // Explicit caller timestamps can be nonmonotone in journal sequence. The
    // complete prefix is valid, while this temporal view lacks its parent.
    h.capture(&mut ledger, "jan-r2", b"91", 300, 200, Some("jan-r1"));
    assert!(matches!(
        ledger.as_known_at(
            &source(),
            UtcInstant(250),
            UtcInstant(400),
            SelectionMode::PubliclyAvailableAtTime
        ),
        Err(IngestError::Misuse { .. })
    ));
    assert_eq!(
        ledger
            .as_known_at(
                &source(),
                UtcInstant(250),
                UtcInstant(502),
                SelectionMode::PubliclyAvailableAtTime
            )
            .unwrap()
            .bytes(),
        b3(b"91")
    );
}
