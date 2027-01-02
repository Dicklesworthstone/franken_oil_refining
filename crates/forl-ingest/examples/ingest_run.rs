//! The ingest framework from the command line, for `scripts/e2e/bd_062_ingest_framework.sh`. Its table is a made-up one
//! under the row of `SRC:EIA-01`; no family's parser is here.
//!
//! ```text
//! ingest_run fetch registries=DIR root=DIR keys=DIR address=URL terms=URL classified=HEX vintage=ID
//!                  [mirror=URL] [catalogue=HEX] [release=UTC,HEX] [stands_for=UTC] [corrects=ID] [budget=none] [grant=none] [clock=UTC]
//! ingest_run read  registries=DIR root=DIR classified=HEX at=UTC [mode=recorded] [explore=yes] [clock=UTC]
//! ingest_run digest file=FILE
//! ```
//!
//! `clock` stands for the time of day, so that two runs can be compared.
//! `release` is the time of a release and the digest of its bytes. Each request, each stored payload, each read and each
//! refusal is one line of JSON. The exit is 0, a refusal's own, or 1 for an error that has no refusal.

use forl_claim::{EvidenceClass, EvidenceLane, KnowledgeState};
use forl_ingest::{
    Admitted, AnalysisUse, Answer, AvailabilityBasis, AvailabilityInterval, CaptureProof, Column,
    ColumnKind, Curl, DurableVintageLedger, FetchJob, Gatekeeper, IdCharset, IdShape, IdWidth,
    IngestError, IngestVintage, KeyStore, Mirror, ObservationFields, ObservationQuery, Outside,
    ParserId, ReleaseBasis, ReleaseEvidence, Request, Said, SelectionMode, Stores, TableSchema,
    UseScope, canonical_digest, fetch,
};
use forl_runtime::{JobBudget, JobBudgetDecl, RetryPolicy, ScratchQuota};
use forl_src::{
    ArtifactScope, ArtifactType, Digest32, GrantBasis, GrantSpec, Grantee, LicenceObligation,
    NoticeId, Revocability, RightsLabel, SourceCatalog, SourceId, StatuteRef, TenantId,
    Territories, UseAction, UseGrant, UseGrantId, UsePurpose, UtcInstant, VintageId, WorkUnits,
    parse_utc_instant,
};
use forl_store::{Journal, installed_phase};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::num::NonZeroU32;
use std::path::Path;
use std::process::ExitCode;

type Outcome<T> = Result<T, Box<dyn Error>>;

const PARSER: ParserId = ParserId {
    name: "ingest-run-fixture",
    version: "1",
};
const SOURCE: &str = "SRC:EIA-01";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let given: BTreeMap<&str, &str> = words
        .iter()
        .skip(1)
        .filter_map(|word| word.split_once('='))
        .collect();
    let done = match words.first().map(String::as_str) {
        Some("fetch") => Desk::at(&given).and_then(|mut desk| desk.fetch(&given)),
        Some("digest") => digest(&given),
        Some("read") => Desk::at(&given).and_then(|mut desk| desk.read(&given)),
        _ => Err("usage: see the head of ingest_run.rs".into()),
    };
    let Err(error) = done else {
        return ExitCode::SUCCESS;
    };
    let refusal = error
        .downcast_ref::<IngestError>()
        .and_then(|error| error.to_refusal().ok().flatten());
    let Some(refusal) = refusal else {
        line(&[("profile", "error"), ("what", &error.to_string())]);
        return ExitCode::FAILURE;
    };
    line(&[
        ("profile", "refusal"),
        ("code", &refusal.code().value().to_string()),
        ("key", refusal.key()),
        ("subcase", refusal.subcase().unwrap_or("")),
        ("class", refusal.class().key()),
        ("exit", &refusal.exit().value().to_string()),
        ("owner", refusal.owner()),
        ("raised_by", refusal.raised_by()),
        ("fix", refusal.fix().key()),
        ("what", refusal.what()),
    ]);
    ExitCode::from(refusal.exit().value())
}

/// One line of JSON. Everything is a string.
fn line(fields: &[(&str, &str)]) {
    let quoted = |text: &str| {
        let mut out = String::from("\"");
        for one in text.chars() {
            match one {
                '"' | '\\' => out.extend(['\\', one]),
                _ if one.is_control() => out.push_str(&format!("\\u{:04x}", one as u32)),
                _ => out.push(one),
            }
        }
        out + "\""
    };
    let pairs: Vec<String> = fields
        .iter()
        .map(|(name, value)| format!("{}: {}", quoted(name), quoted(value)))
        .collect();
    println!("{{{}}}", pairs.join(", "));
}

fn want<'a>(given: &BTreeMap<&str, &'a str>, name: &str) -> Outcome<&'a str> {
    Ok(given
        .get(name)
        .copied()
        .ok_or_else(|| format!("{name}= is missing"))?)
}

fn time(text: &str) -> Outcome<UtcInstant> {
    Ok(parse_utc_instant(text).ok_or_else(|| format!("{text} is no time in UTC"))?)
}

fn digest(given: &BTreeMap<&str, &str>) -> Outcome<()> {
    let bytes = std::fs::read(want(given, "file")?)?;
    line(&[
        ("profile", "digest"),
        ("digest", &Digest32::of_content(&bytes).to_string()),
    ]);
    Ok(())
}

/// The real network, with another time of day if one is given.
struct World {
    curl: Curl,
    clock: Option<UtcInstant>,
}

impl World {
    fn new(given: &BTreeMap<&str, &str>) -> Outcome<Self> {
        Ok(Self {
            curl: Curl::new(),
            clock: given.get("clock").map(|text| time(text)).transpose()?,
        })
    }
}

impl Outside for World {
    fn get(&mut self, request: &Request<'_>) -> Result<Answer, String> {
        self.curl.get(request)
    }
    fn now(&mut self) -> UtcInstant {
        self.clock.unwrap_or_else(|| self.curl.now())
    }
    fn elapsed_ns(&mut self) -> u64 {
        self.curl.elapsed_ns()
    }
    fn pause(&mut self, seconds: u32) {
        self.curl.pause(seconds);
    }
}

struct Desk {
    catalogue: SourceCatalog,
    grants: Vec<UseGrant>,
    source: SourceId,
    who: TenantId,
    classified: Digest32,
    analysis: Journal,
    quarantine: Journal,
}

impl Desk {
    fn at(given: &BTreeMap<&str, &str>) -> Outcome<Self> {
        let (registries, root) = (
            Path::new(want(given, "registries")?),
            Path::new(want(given, "root")?),
        );
        let journal = |name: &str| -> Outcome<Journal> {
            let folder = root.join(name);
            if folder.exists() {
                return Ok(Journal::open(&folder)?);
            }
            std::fs::create_dir(&folder)?;
            Ok(Journal::create(&folder)?)
        };
        let source = SourceId::parse(SOURCE)?;
        let grant = UseGrant::new(GrantSpec {
            id: UseGrantId::parse("ingest-run-public-domain")?,
            grantee: Grantee::EveryTenant,
            source: source.clone(),
            scope: ArtifactScope::whole_source(ArtifactType::Bytes),
            actions: BTreeSet::from([UseAction::Fetch, UseAction::Retain, UseAction::Analyze]),
            purposes: BTreeSet::from([UsePurpose::Research]),
            valid_from: UtcInstant(0),
            valid_until: None,
            territory: Territories::Any,
            conditions: BTreeSet::new(),
            basis: GrantBasis::PublicDomain(StatuteRef::parse("17-usc-105")?),
            evidence: Vec::new(),
            revocability: Revocability::Irrevocable,
        })?;
        Ok(Self {
            catalogue: SourceCatalog::load(registries, installed_phase(registries)?)?,
            grants: if given.contains_key("grant") {
                Vec::new()
            } else {
                vec![grant]
            },
            source,
            who: TenantId::parse("ingest-run")?,
            classified: want(given, "classified")?.parse()?,
            analysis: journal("analysis")?,
            quarantine: journal("quarantine")?,
        })
    }

    fn fetch(&mut self, given: &BTreeMap<&str, &str>) -> Outcome<()> {
        let vintage = VintageId::parse(want(given, "vintage")?)?;
        let gate = Gatekeeper {
            catalogue: &self.catalogue,
            grants: &self.grants,
            revocations: &[],
        };
        let mirrors: Vec<Mirror> = match given.get("mirror") {
            None => Vec::new(),
            Some(address) => vec![Mirror {
                id: "fixture-mirror".into(),
                address: (*address).into(),
                rights: RightsLabel {
                    licences: BTreeSet::from([LicenceObligation::Attribution(NoticeId::parse(
                        "fixture-mirror",
                    )?)
                    .id()]),
                    ..RightsLabel::default()
                },
            }],
        };
        let budget = JobBudget::new(JobBudgetDecl {
            cores: 1,
            mem_bytes: 1 << 28,
            wall_ns: 60_000_000_000,
            work: WorkUnits(0),
            poll_quota: 0,
            priority: 0,
            retries: RetryPolicy::new(8)?,
            scratch: ScratchQuota::new(0, 0),
        })?;
        let mut outside = World::new(given)?;
        let scope = UseScope {
            tenant: &self.who,
            source: &self.source,
            vintage: &vintage,
            purpose: UsePurpose::Research,
            at: outside.now(),
            series: None,
            territory: None,
        };
        let run = fetch(
            &FetchJob {
                budget: (!given.contains_key("budget")).then_some(budget),
                catalogue: match given.get("catalogue") {
                    Some(named) => named.parse()?,
                    None => self.catalogue.content(),
                },
                scope,
                address: want(given, "address")?,
                terms_page: want(given, "terms")?,
                classified_terms: Some(&self.classified),
                mirrors: &mirrors,
                valid: (time("2025-01-01T00:00:00Z")?, time("2025-02-01T00:00:00Z")?),
                tries: NonZeroU32::MIN.saturating_add(1),
                max_bytes: 1 << 20,
            },
            &gate,
            &KeyStore::at(Path::new(want(given, "keys")?)),
            &mut outside,
            &mut Stores {
                analysis: &mut self.analysis,
                quarantine: &mut self.quarantine,
            },
        );
        for one in &run.attempts {
            let (said, bytes, digest) = match &one.said {
                Said::Answer {
                    status,
                    bytes,
                    digest,
                } => (status.to_string(), bytes.to_string(), digest.to_string()),
                Said::Nothing(why) => (why.clone(), String::new(), String::new()),
            };
            line(&[
                ("profile", "attempt"),
                ("asked", &format!("{:?}", one.asked)),
                ("address", &one.address),
                ("said", &said),
                ("bytes", &bytes),
                ("blake3", &digest),
            ]);
        }
        let fetched = run.outcome?;
        let Admitted::Stored(stored) = &fetched.admitted else {
            return Err("the payload went to quarantine".into());
        };
        let receipt = &fetched.receipt;
        let release = match given.get("release") {
            None => None,
            Some(text) => {
                let (at, bytes) = text.split_once(',').ok_or("release=UTC,HEX")?;
                let evidence = Digest32::of_content(format!("release page of {at}").as_bytes());
                let at = (time(at)?, time(at)?);
                let basis = ReleaseBasis::PublisherTimestamp;
                ReleaseEvidence::new("fixture", bytes.parse()?, evidence, at, basis, None)
            }
        };
        let mut row = match (&release, given.get("stands_for")) {
            (Some(release), _) => {
                IngestVintage::observed(vintage.clone(), receipt, release, PARSER)?
            }
            (None, Some(at)) => {
                let nominal =
                    AvailabilityInterval::at(time(at)?, AvailabilityBasis::ReleaseCalendar);
                IngestVintage::reconstructed_latest(
                    vintage.clone(),
                    receipt,
                    "fixture",
                    nominal,
                    PARSER,
                )
            }
            (None, None) => IngestVintage::first_fetch(vintage.clone(), receipt, "fixture", PARSER),
        };
        if let Some(previous) = given.get("corrects") {
            row = row.superseding(VintageId::parse(previous)?);
        }
        let head = self.analysis.head();
        let mut ledger = DurableVintageLedger::rebuild(&mut self.analysis, head, &[PARSER])?;
        ledger.append(
            &mut self.analysis,
            head,
            stored,
            CaptureProof {
                vintage: &row,
                receipt,
                release: release.as_ref(),
            },
            outside.now(),
            &[PARSER],
        )?;
        let licences: Vec<&str> = stored
            .label()
            .licences
            .iter()
            .map(|one| one.as_str())
            .collect();
        line(&[
            ("profile", "ingest"),
            ("source", self.source.as_str()),
            ("catalogue", &self.catalogue.content().to_string()),
            ("vintage", vintage.as_str()),
            ("basis", &format!("{:?}", row.availability().basis())),
            ("release", row.release_label()),
            (
                "available_from_ns",
                &row.availability().earliest().0.to_string(),
            ),
            ("available_ns", &row.availability().latest().0.to_string()),
            (
                "tier",
                &format!(
                    "{:?}",
                    self.catalogue
                        .row(&self.source)?
                        .rights()
                        .map(|one| one.tier)
                ),
            ),
            ("bytes", &receipt.byte_len().to_string()),
            ("blob", &stored.blob().digest.to_string()),
            ("payload", &receipt.bytes().to_string()),
            ("receipt", &receipt.digest().to_string()),
            ("mirror", receipt.spec().mirror.as_deref().unwrap_or("")),
            ("licences", &licences.join(" ")),
        ]);
        Ok(())
    }

    fn read(&mut self, given: &BTreeMap<&str, &str>) -> Outcome<()> {
        let now = World::new(given)?.now();
        let at = time(want(given, "at")?)?;
        let head = self.analysis.head();
        let ledger = DurableVintageLedger::rebuild(&mut self.analysis, head, &[PARSER])?;
        if given.contains_key("explore") {
            let read = ledger.ledger().as_known_at_exploratory(&self.source, at)?;
            line(&[
                ("profile", "explore"),
                ("vintage", read.vintage.vintage().as_str()),
                ("payload", &read.vintage.bytes().to_string()),
                ("observed", &read.vintage.is_observed().to_string()),
                ("gate_eligible", &read.gate_eligible.to_string()),
            ]);
            return Ok(());
        }
        let schema = TableSchema {
            parser: PARSER,
            columns: vec![
                Column {
                    name: "REGISTRY_ID",
                    kind: ColumnKind::Id(IdShape {
                        kind: "frs_registry_id",
                        charset: IdCharset::Digits,
                        width: IdWidth::Exact(12),
                    }),
                    required: true,
                },
                Column {
                    name: "CAPACITY_BPD",
                    kind: ColumnKind::Text,
                    required: true,
                },
            ],
        };
        let gate = Gatekeeper {
            catalogue: &self.catalogue,
            grants: &self.grants,
            revocations: &[],
        };
        let read = ledger.query_observations(
            &mut self.analysis,
            &gate,
            &ObservationQuery {
                source: &self.source,
                decision_at: at,
                recorded_through: now,
                mode: if given.contains_key("mode") {
                    SelectionMode::RecordedBySystem
                } else {
                    SelectionMode::PubliclyAvailableAtTime
                },
                analyze: AnalysisUse {
                    tenant: &self.who,
                    purpose: UsePurpose::Research,
                    at: now,
                    series: None,
                    territory: None,
                    observed_terms: &self.classified,
                },
                schema: &schema,
                fields: ObservationFields {
                    subject: "REGISTRY_ID",
                    keys: &["CAPACITY_BPD"],
                    lane: EvidenceLane::PublicObserved,
                    event_class: None,
                    evidence: EvidenceClass::Assertion,
                    estimated: false,
                },
            },
            |_| {
                Ok((
                    UtcInstant(1_735_689_600_000_000_000),
                    UtcInstant(1_738_368_000_000_000_000),
                ))
            },
        )?;
        let rows = read.observations();
        let values: Vec<&str> = rows
            .iter()
            .map(|one| match &one.value {
                KnowledgeState::Known { value, .. } => value.as_str(),
                _ => "unknown",
            })
            .collect();
        let with = rows
            .iter()
            .filter(|one| one.stamp.vintage() == Some(&one.vintage));
        line(&[
            ("profile", "read"),
            ("vintage", read.vintage().vintage().as_str()),
            ("payload", &read.vintage().bytes().to_string()),
            (
                "basis",
                &format!("{:?}", read.vintage().availability().basis()),
            ),
            ("observations", &rows.len().to_string()),
            ("with_vintage", &with.count().to_string()),
            ("values", &values.join(" ")),
            ("digest", &canonical_digest(rows).to_string()),
        ]);
        Ok(())
    }
}
