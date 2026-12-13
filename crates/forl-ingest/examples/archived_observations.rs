//! Admit two synthetic CSV releases, close the journal, then query the reopened
//! history with two recording cutoffs. These are fixture assertions, not EIA
//! measurements, publisher authentication, or a qualified family parser.
//!
//! Run with a new output directory:
//! `cargo run -p forl-ingest --example archived_observations -- /tmp/forl-observation-demo`

use forl_claim::{EvidenceClass, EvidenceLane, KnowledgeState};
use forl_ingest::{
    Admitted, AnalysisUse, CaptureProof, Column, ColumnKind, DurableVintageLedger, FetchReceipt,
    FetchSpec, Fetched, Gatekeeper, IdCharset, IdShape, IdWidth, IngestVintage, ObservationFields,
    ObservationQuery, ParserId, ReleaseBasis, ReleaseEvidence, SelectionMode, Stores, TableSchema,
    UseScope,
};
use forl_src::{
    ArtifactScope, ArtifactType, Digest32, GrantBasis, GrantSpec, Grantee, Revocability,
    SourceCatalog, SourceId, StatuteRef, TenantId, Territories, UseAction, UseGrant, UseGrantId,
    UsePurpose, UtcInstant, VintageId,
};
use forl_store::{Journal, installed_phase};
use std::{
    collections::BTreeSet,
    error::Error,
    path::{Path, PathBuf},
};

const PARSER: ParserId = ParserId {
    name: "archived-observation-fixture",
    version: "1",
};

fn main() -> Result<(), Box<dyn Error>> {
    let root = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: archived_observations <new-output-directory>")?;
    // Create rather than reuse a directory so the example cannot overwrite a
    // caller's retained history or mix two independent fixture runs.
    std::fs::create_dir(&root)?;
    let registries = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
    let catalogue = SourceCatalog::load(&registries, installed_phase(&registries)?)?;
    let source = SourceId::parse("SRC:EIA-01")?;
    let tenant = TenantId::parse("archive-fixture-reader")?;
    let terms = Digest32::of_content(b"fixture terms; no network fetch");
    let grants = [UseGrant::new(GrantSpec {
        id: UseGrantId::parse("synthetic-example-public-domain")?,
        grantee: Grantee::EveryTenant,
        source: source.clone(),
        scope: ArtifactScope::whole_source(ArtifactType::Bytes),
        actions: BTreeSet::from([UseAction::Fetch, UseAction::Retain, UseAction::Analyze]),
        purposes: BTreeSet::from([UsePurpose::Research]),
        valid_from: UtcInstant(0),
        valid_until: None,
        territory: Territories::Any,
        conditions: BTreeSet::new(),
        basis: GrantBasis::PublicDomain(StatuteRef::parse("fixture-public-domain-assertion")?),
        evidence: Vec::new(),
        revocability: Revocability::Irrevocable,
    })?];
    let gate = Gatekeeper {
        catalogue: &catalogue,
        grants: &grants,
        revocations: &[],
    };
    let mut journal = Journal::create(&root.join("analysis"))?;
    let mut quarantine = Journal::create(&root.join("quarantine"))?;
    let genesis = journal.head();
    let mut ledger = DurableVintageLedger::rebuild(&mut journal, genesis, &[PARSER])?;
    let original_id = VintageId::parse("fixture-release-v1")?;
    let correction_id = VintageId::parse("fixture-release-v2")?;
    for (id, bytes, fetched, available, previous) in [
        (
            &original_id,
            b"ID,VALUE\n000001,100\n".as_slice(),
            200,
            100,
            None,
        ),
        (
            &correction_id,
            b"ID,VALUE\n000001,80\n".as_slice(),
            300,
            230,
            Some(&original_id),
        ),
    ] {
        let receipt = FetchReceipt::new(
            FetchSpec {
                source: source.clone(),
                route: "https://example.invalid/synthetic-release.csv".into(),
                fetched_utc: UtcInstant(fetched),
                http_status: 200,
                mirror: None,
                key_ref: None,
                terms_snapshot: terms,
            },
            bytes,
        );
        let scope = UseScope {
            tenant: &tenant,
            source: &source,
            vintage: id,
            purpose: UsePurpose::Research,
            at: UtcInstant(fetched + 1),
            series: None,
            territory: None,
        };
        let permit = gate.authorize_fetch(&scope)?;
        let admitted = gate.admit(
            &permit,
            &scope,
            &Fetched {
                receipt: &receipt,
                payload: bytes,
                classified_terms: Some(&terms),
                valid: (UtcInstant(0), UtcInstant(10)),
            },
            &mut Stores {
                analysis: &mut journal,
                quarantine: &mut quarantine,
            },
        )?;
        let Admitted::Stored(stored) = admitted else {
            return Err("fixture unexpectedly quarantined".into());
        };
        let release = ReleaseEvidence::new(
            id.as_str(),
            Digest32::of_content(bytes),
            Digest32::of_content(format!("synthetic proof {id}").as_bytes()),
            (UtcInstant(available), UtcInstant(available)),
            ReleaseBasis::PublisherTimestamp,
            None,
        )
        .ok_or("invalid fixture availability")?;
        let mut vintage = IngestVintage::observed(id.clone(), &receipt, &release, PARSER)?;
        if let Some(previous) = previous {
            vintage = vintage.superseding(previous.clone());
        }
        let head = journal.head();
        ledger.append(
            &mut journal,
            head,
            &stored,
            CaptureProof {
                vintage: &vintage,
                receipt: &receipt,
                release: Some(&release),
            },
            UtcInstant(fetched + 2),
            &[PARSER],
        )?;
    }
    drop(ledger);
    drop(journal);
    let mut journal = Journal::open(&root.join("analysis"))?;
    let head = journal.head();
    let ledger = DurableVintageLedger::rebuild(&mut journal, head, &[PARSER])?;
    let schema = TableSchema {
        parser: PARSER,
        columns: vec![
            Column {
                name: "ID",
                kind: ColumnKind::Id(IdShape {
                    kind: "fixture_id",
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
        ],
    };
    println!("Synthetic fixture only; values have no physical unit or publisher qualification.");
    for recorded in [202, 302] {
        let read = ledger.query_observations(
            &mut journal,
            &gate,
            &ObservationQuery {
                source: &source,
                decision_at: UtcInstant(250),
                recorded_through: UtcInstant(recorded),
                mode: SelectionMode::PubliclyAvailableAtTime,
                analyze: AnalysisUse {
                    tenant: &tenant,
                    purpose: UsePurpose::Research,
                    at: UtcInstant(1_000),
                    series: None,
                    territory: None,
                    observed_terms: &terms,
                },
                schema: &schema,
                fields: ObservationFields {
                    subject: "ID",
                    keys: &["VALUE"],
                    lane: EvidenceLane::PublicObserved,
                    event_class: None,
                    evidence: EvidenceClass::Assertion,
                    estimated: false,
                },
            },
            |_| Ok((UtcInstant(0), UtcInstant(10))),
        )?;
        println!(
            "recorded through {recorded}: vintage={}, parser={}, payload={}, supporting captures={}",
            read.vintage().vintage(),
            read.vintage().parser(),
            read.vintage().bytes(),
            read.support().len()
        );
        for row in read.observations() {
            let value = match &row.value {
                KnowledgeState::Known { value, .. } => value.as_str(),
                _ => "unknown",
            };
            println!(
                "  {} {}={value}; available={}, recorded={}",
                row.subject.as_str(),
                row.key,
                row.stamp.available().0,
                row.stamp.recorded().0
            );
        }
        for proof in read.support() {
            println!(
                "  capture={} vintage={} Analyze grant={}",
                proof.capture().anchor.seq,
                proof.capture().vintage.vintage(),
                proof.grant()
            );
        }
    }
    Ok(())
}
