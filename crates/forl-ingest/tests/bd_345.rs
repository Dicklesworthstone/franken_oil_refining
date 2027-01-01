//! BD-345's stratum-3b holdout seal (§49.8 step 3). The fixtures are synthetic tables shaped like the WK0 families
//! (GHGRP by reporting year, an ICR table by FRS id, open-assay files by sample id). They are not archived bytes.
//! Rights labels come from the live source catalogue. Every store is a fresh scratch journal under Cargo's
//! per-target temporary directory.

use forl_ingest::{
    AuthoringView, Column, ColumnKind, DEFAULT_WITHHELD_PER_MILLE, HOLDOUT_SPLITTER,
    HoldoutPayload, HoldoutStores, IdCharset, IdShape, IdWidth, IngestError, Manifest, ParserId,
    PartitionRule, SealOutcome, SealRecord, SealSalt, SealSpec, Sealed, TIME_STAMP_VERIFIER,
    TableSchema, TimestampPolicy, TimestampReceipt, Withholding, seal, universe, verify_unseal,
};
use forl_src::{
    Digest32, Refusal, RightsLabel, SimDurationNs, SourceCatalog, SourceId, UtcInstant, VintageId,
    parse_utc_instant,
};
use forl_store::{Journal, installed_phase};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

// ---------------------------------------------------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------------------------------------------------

/// A fresh directory under Cargo's per-target temporary directory. Left in place for inspection.
fn scratch(tag: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    loop {
        let p = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "bd345-{tag}-{}-{}",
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

/// A journal and its root, so a test can inspect or tamper with its content-addressed store.
fn store(tag: &str) -> (Journal, PathBuf) {
    let root = scratch(tag);
    let journal = Journal::create(&root).unwrap_or_else(|e| panic!("{e}"));
    (journal, root)
}

/// The number of blobs in a journal's content-addressed store.
fn blob_count(root: &Path) -> usize {
    fs::read_dir(root.join("cas")).map_or(0, |d| d.count())
}

fn catalogue() -> SourceCatalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
    let installed = installed_phase(&dir).expect("milestones.toml");
    SourceCatalog::load(&dir, installed).unwrap_or_else(|e| panic!("{e}"))
}

/// The catalogue's rights label for a source row.
fn label(source: &SourceId) -> RightsLabel {
    catalogue()
        .row(source)
        .unwrap_or_else(|e| panic!("{e}"))
        .rights()
        .unwrap_or_else(|| panic!("{source} has no rights"))
        .label()
}

fn utc(text: &str) -> UtcInstant {
    parse_utc_instant(text).unwrap_or_else(|| panic!("{text}"))
}
fn src(s: &str) -> SourceId {
    SourceId::parse(s).unwrap()
}
fn vid(s: &str) -> VintageId {
    VintageId::parse(s).unwrap()
}

fn refusal(error: &IngestError) -> Refusal {
    error
        .to_refusal()
        .unwrap_or_else(|e| panic!("{error}: {e:?}"))
        .unwrap_or_else(|| panic!("{error}: no registered refusal"))
}

fn assert_refusal(error: &IngestError, code: u16, exit: u8, raised_by: &str) {
    let r = refusal(error);
    assert_eq!(
        (r.code().value(), r.exit().value(), r.raised_by()),
        (code, exit, raised_by),
        "{error}"
    );
}

const FRS: IdShape = IdShape {
    kind: "frs_registry_id",
    charset: IdCharset::Digits,
    width: IdWidth::Exact(12),
};

fn salt() -> SealSalt {
    SealSalt::from_bytes([0x5a; 32])
}

/// `n` distinct 12-digit FRS-shaped ids.
fn frs_ids(n: usize) -> BTreeSet<String> {
    (0..n)
        .map(|i| format!("1100{:08}", 4_000_000 + i * 37))
        .collect()
}

fn sealed(outcome: SealOutcome) -> Sealed {
    match outcome {
        SealOutcome::Sealed(s) => *s,
        SealOutcome::Gap(gap) => panic!("expected a seal, got a gap: {gap:?}"),
    }
}

// --- A GHGRP-shaped corpus: one facility table per reporting year (WK0 corpus 2 locators). ---

const YEARS: [&str; 4] = ["RY2020", "RY2021", "RY2022", "RY2023"];

fn ghgrp_locator(year: &str) -> String {
    format!(
        "WK0-02 EPA-11:Y:{year} data.epa.gov/efservice/ghg.pub_dim_facility/year/equals/{}/CSV",
        &year[2..]
    )
}

fn ghgrp_bytes(year: &str) -> Vec<u8> {
    format!(
        "FACILITY_ID,YEAR,FACILITY_NAME\n1000001,{0},Fixture A\n1000002,{0},Fixture B\n",
        &year[2..]
    )
    .into_bytes()
}

struct Ghgrp {
    locators: Vec<String>,
    bytes: Vec<Vec<u8>>,
    source: SourceId,
    vintage: VintageId,
    rights: RightsLabel,
}

fn ghgrp() -> Ghgrp {
    let source = src("SRC:EPA-11");
    Ghgrp {
        locators: YEARS.iter().map(|y| ghgrp_locator(y)).collect(),
        bytes: YEARS.iter().map(|y| ghgrp_bytes(y)).collect(),
        rights: label(&source),
        source,
        vintage: vid("WK0-02"),
    }
}

impl Ghgrp {
    fn payloads(&self) -> Vec<HoldoutPayload<'_>> {
        (0..YEARS.len())
            .map(|i| HoldoutPayload {
                locator: &self.locators[i],
                source: &self.source,
                vintage: &self.vintage,
                rights: &self.rights,
                bytes: &self.bytes[i],
                withholding: Withholding::Whole { key: YEARS[i] },
            })
            .collect()
    }
}

fn ghgrp_spec<'a>() -> SealSpec<'a> {
    SealSpec {
        family: "GHGRP Y/C/P/MM",
        rule: PartitionRule::listed("reporting_year", ["RY2022", "RY2023"]),
        salt: None,
        precedes: "BD-065.2",
        custody: "custody://holdout/ghgrp",
    }
}

// --- An ICR-shaped table keyed by FRS id, with a byte-order mark, CRLF line ends and a quoted multi-line cell. ---

fn icr_table(ids: &BTreeSet<String>) -> Vec<u8> {
    let mut text = String::from("\u{feff}FRS_ID,UNIT,NOTE\r\n");
    for (i, id) in ids.iter().enumerate() {
        if i == 3 {
            text.push_str(&format!(
                "{id},FCCU,\"regenerator, \"\"full burn\"\"\nsecond line\"\r\n"
            ));
        } else {
            text.push_str(&format!("{id},CDU-{i},plain\r\n"));
        }
    }
    text.into_bytes()
}

fn icr_schema() -> TableSchema {
    TableSchema {
        parser: ParserId {
            name: "fixture-icr-unit-table",
            version: "0.1.0",
        },
        columns: vec![
            Column {
                name: "FRS_ID",
                kind: ColumnKind::Id(FRS),
                required: true,
            },
            Column {
                name: "UNIT",
                kind: ColumnKind::Text,
                required: true,
            },
            Column {
                name: "NOTE",
                kind: ColumnKind::Text,
                required: true,
            },
        ],
    }
}

/// The data records of a CSV text (the header and any byte-order mark excluded), each with its line end.
fn records_of(bytes: &[u8]) -> Vec<String> {
    let text = std::str::from_utf8(bytes).unwrap();
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for c in text.chars() {
        current.push(c);
        if c == '"' {
            quoted = !quoted;
        }
        if c == '\n' && !quoted {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out.remove(0);
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// Partitions
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn a_sealed_hash_partition_withholds_the_lowest_fifth_of_the_hash_order() {
    let salt = salt();
    let rule = PartitionRule::sealed_hash("frs_registry_id", DEFAULT_WITHHELD_PER_MILLE, &salt);
    for (n, expected) in [(50, 10), (51, 11), (129, 26), (5, 1)] {
        let ids = frs_ids(n);
        let p = rule.partition(&ids, Some(&salt)).unwrap();
        assert_eq!(p.withheld().len(), expected, "{n} ids");
        assert_eq!(p.withheld().len() + p.authoring().len(), n);
        assert!(p.withheld().is_disjoint(p.authoring()));
        // Recompute the rule independently: BLAKE3(salt ‖ id), lowest first, 20% rounded up.
        let mut ranked: Vec<(Digest32, &String)> = ids
            .iter()
            .map(|id| {
                let mut bytes = [0x5a; 32].to_vec();
                bytes.extend_from_slice(id.as_bytes());
                (Digest32::of_content(&bytes), id)
            })
            .collect();
        ranked.sort();
        let lowest: BTreeSet<String> = ranked[..expected]
            .iter()
            .map(|(_, id)| (*id).clone())
            .collect();
        assert_eq!(p.withheld(), &lowest);
        // Repeatable for the same salt and id set.
        assert_eq!(rule.partition(&ids, Some(&salt)).unwrap(), p);
    }
    // A rule outside 1..=999 per mille is a caller defect.
    let bad = PartitionRule::sealed_hash("frs_registry_id", 1000, &salt);
    assert!(matches!(
        bad.partition(&frs_ids(10), Some(&salt)),
        Err(IngestError::Misuse { .. })
    ));
}

#[test]
fn the_public_commitment_used_as_salt_gives_another_partition() {
    // X2 finding 162: the partition cannot be derived from what is published before the unseal.
    let salt = salt();
    let ids = frs_ids(129);
    let rule = PartitionRule::sealed_hash("frs_registry_id", DEFAULT_WITHHELD_PER_MILLE, &salt);
    let real = rule.partition(&ids, Some(&salt)).unwrap();
    let public = SealSalt::from_bytes(*salt.commitment().as_bytes());
    let guessed =
        PartitionRule::sealed_hash("frs_registry_id", DEFAULT_WITHHELD_PER_MILLE, &public)
            .partition(&ids, Some(&public))
            .unwrap();
    assert_eq!(guessed.withheld().len(), real.withheld().len());
    assert_ne!(guessed.withheld(), real.withheld());
    // And the sealed rule refuses any salt that does not open its commitment, rather than using it.
    let error = rule.partition(&ids, Some(&public)).unwrap_err();
    assert!(matches!(error, IngestError::SealInvalid { .. }), "{error}");
    assert!(error.to_refusal().unwrap().is_none());
    // The salt never prints.
    assert_eq!(format!("{salt:?}"), "SealSalt(<secret>)");
}

// ---------------------------------------------------------------------------------------------------------------------
// Sealing whole payloads (GHGRP by reporting year) and the leakage probe
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn a_listed_year_partition_withholds_whole_reporting_years_from_the_authoring_store() {
    let corpus = ghgrp();
    let (custody, custody_root) = store("ghgrp-custody");
    let (authoring, authoring_root) = store("ghgrp-authoring");
    let stores = HoldoutStores {
        custody: &custody,
        authoring: &authoring,
    };
    let s = sealed(seal(&ghgrp_spec(), &corpus.payloads(), stores).unwrap());

    let authored: Vec<&str> = s.authoring.entries().map(|e| e.locator.as_str()).collect();
    let withheld: Vec<&str> = s.custody.entries().map(|e| e.locator.as_str()).collect();
    assert_eq!(authored, [&corpus.locators[0][..], &corpus.locators[1][..]]);
    assert_eq!(withheld, [&corpus.locators[2][..], &corpus.locators[3][..]]);
    for entry in s.custody.entries() {
        // The withheld years are in custody and nowhere in the authoring store.
        assert!(
            authoring.blobs().read(entry.blob).is_err(),
            "{}",
            entry.locator
        );
        assert!(custody.blobs().read(entry.blob).is_ok());
        assert_eq!(entry.records, None);
    }
    // Two authoring blobs; two withheld blobs plus the custody probe.
    assert_eq!(blob_count(&authoring_root), 2);
    assert_eq!(blob_count(&custody_root), 3);

    let r = &s.record;
    assert_eq!(r.family, "GHGRP Y/C/P/MM");
    assert_eq!(r.precedes, "BD-065.2");
    assert_eq!(r.sources, BTreeSet::from([src("SRC:EPA-11")]));
    assert_eq!(r.vintages, BTreeSet::from([vid("WK0-02")]));
    assert_eq!(r.authoring_manifest, s.authoring.digest());
    assert_eq!(r.sealed_manifest, s.custody.digest());
    assert!(r.timestamps.is_empty());
}

#[test]
fn a_planted_authoring_read_of_sealed_bytes_fails_and_is_logged_and_an_honest_read_passes() {
    let corpus = ghgrp();
    let (custody, _) = store("probe-custody");
    let (authoring, _) = store("probe-authoring");
    let stores = HoldoutStores {
        custody: &custody,
        authoring: &authoring,
    };
    let s = sealed(seal(&ghgrp_spec(), &corpus.payloads(), stores).unwrap());
    let mut view = AuthoringView::open(&s.record, &s.authoring, &authoring).unwrap();

    // Honest reads: an authoring-view locator, and an authoring blob by digest.
    assert_eq!(view.read(&corpus.locators[0]).unwrap(), corpus.bytes[0]);
    let ry2021 = s.authoring.get(&corpus.locators[1]).unwrap().blob.digest;
    assert_eq!(view.read_blob(ry2021).unwrap(), corpus.bytes[1]);
    assert!(view.refused().is_empty());

    // Planted reads: a withheld locator, and a withheld blob by its digest.
    let error = view.read(&corpus.locators[2]).unwrap_err();
    assert_refusal(&error, 506, 5, "forl-ingest");
    let ry2023 = s.custody.get(&corpus.locators[3]).unwrap().blob.digest;
    let error = view.read_blob(ry2023).unwrap_err();
    assert_refusal(&error, 506, 5, "forl-ingest");
    assert_eq!(
        view.refused(),
        [corpus.locators[2].clone(), format!("cas:{ry2023}")]
    );

    // A view cannot be opened over a manifest other than the committed authoring view.
    let error = AuthoringView::open(&s.record, &s.custody, &authoring).unwrap_err();
    assert!(matches!(error, IngestError::SealInvalid { .. }), "{error}");
    let error = AuthoringView::open(&s.record, &Manifest::default(), &authoring).unwrap_err();
    assert!(matches!(error, IngestError::SealInvalid { .. }), "{error}");
}

#[test]
fn an_author_rebuilds_the_view_from_published_entries_and_nothing_else_opens() {
    let corpus = ghgrp();
    let (custody, _) = store("rebuilt-custody");
    let (authoring, _) = store("rebuilt-authoring");
    let stores = HoldoutStores {
        custody: &custody,
        authoring: &authoring,
    };
    let s = sealed(seal(&ghgrp_spec(), &corpus.payloads(), stores).unwrap());
    let published: Vec<_> = s.authoring.entries().cloned().collect();

    let rebuilt = Manifest::of(published.clone()).unwrap();
    let mut view = AuthoringView::open(&s.record, &rebuilt, &authoring).unwrap();
    assert_eq!(view.read(&corpus.locators[0]).unwrap(), corpus.bytes[0]);

    // One entry changed, one left out, and a withheld one added: none is the view that the seal committed to.
    let mut longer = published.clone();
    longer[0].blob.len += 1;
    let leaked = s.custody.entries().chain(&published).cloned().collect();
    for entries in [longer, published[1..].to_vec(), leaked] {
        let manifest = Manifest::of(entries).unwrap();
        let error = AuthoringView::open(&s.record, &manifest, &authoring).unwrap_err();
        assert!(matches!(error, IngestError::SealInvalid { .. }), "{error}");
    }
    let twice = Manifest::of([published[0].clone(), published[0].clone()]).unwrap_err();
    assert!(matches!(twice, IngestError::Misuse { .. }), "{twice}");
}

// ---------------------------------------------------------------------------------------------------------------------
// Sealing records of a table (ICR by FRS id) and the unseal check
// ---------------------------------------------------------------------------------------------------------------------

struct Icr {
    ids: BTreeSet<String>,
    bytes: Vec<u8>,
    source: SourceId,
    vintage: VintageId,
    rights: RightsLabel,
}

const ICR_LOCATOR: &str = "WK0-01 EPA-21 component1 csv/unit_inventory.csv";

fn icr(n: usize) -> Icr {
    let ids = frs_ids(n);
    let source = src("SRC:EPA-21");
    Icr {
        bytes: icr_table(&ids),
        ids,
        rights: label(&source),
        source,
        vintage: vid("WK0-01"),
    }
}

impl Icr {
    fn payload(&self) -> HoldoutPayload<'_> {
        HoldoutPayload {
            locator: ICR_LOCATOR,
            source: &self.source,
            vintage: &self.vintage,
            rights: &self.rights,
            bytes: &self.bytes,
            withholding: Withholding::Records {
                column: "FRS_ID",
                shape: FRS,
            },
        }
    }
}

fn icr_spec(salt: &SealSalt) -> SealSpec<'_> {
    SealSpec {
        family: "ICR",
        rule: PartitionRule::sealed_hash("frs_registry_id", DEFAULT_WITHHELD_PER_MILLE, salt),
        salt: Some(salt),
        precedes: "BD-065.3",
        custody: "custody://holdout/icr",
    }
}

#[test]
fn a_table_split_by_sealed_ids_keeps_every_record_byte_for_byte() {
    let salt = salt();
    let corpus = icr(20);
    let (custody, _) = store("icr-custody");
    let (authoring, _) = store("icr-authoring");
    let stores = HoldoutStores {
        custody: &custody,
        authoring: &authoring,
    };
    let s = sealed(seal(&icr_spec(&salt), &[corpus.payload()], stores).unwrap());
    let kept_entry = s.authoring.get(ICR_LOCATOR).unwrap();
    let withheld_entry = s.custody.get(ICR_LOCATOR).unwrap();
    assert_eq!(
        (kept_entry.records, withheld_entry.records),
        (Some(16), Some(4))
    );
    let kept = authoring.blobs().read(kept_entry.blob).unwrap();
    let withheld = custody.blobs().read(withheld_entry.blob).unwrap();

    // Both sides keep the original header bytes, byte-order mark included.
    let header = "\u{feff}FRS_ID,UNIT,NOTE\r\n".as_bytes();
    assert!(kept.starts_with(header) && withheld.starts_with(header));
    // Every original record lands on exactly one side, unchanged, and each side keeps the original order.
    let original = records_of(&corpus.bytes);
    let (k, w) = (records_of(&kept), records_of(&withheld));
    let in_order = |side: &[String]| {
        let positions: Vec<usize> = side
            .iter()
            .map(|r| {
                original
                    .iter()
                    .position(|o| o == r)
                    .expect("an original record")
            })
            .collect();
        positions.windows(2).all(|p| p[0] < p[1])
    };
    assert!(in_order(&k) && in_order(&w));
    assert_eq!(k.len() + w.len(), original.len());

    // The withheld records are exactly the partition's ids, and both sides still parse under the family schema.
    let partition = icr_spec(&salt)
        .rule
        .partition(&corpus.ids, Some(&salt))
        .unwrap();
    let table = icr_schema().parse_csv(&withheld).unwrap();
    let ids: BTreeSet<String> = table
        .records()
        .iter()
        .map(|r| r.id("FRS_ID").unwrap().as_str().to_owned())
        .collect();
    assert_eq!(&ids, partition.withheld());
    assert_eq!(icr_schema().parse_csv(&kept).unwrap().records().len(), 16);
    // The quoted multi-line cell survives on whichever side it fell.
    let note = "\"regenerator, \"\"full burn\"\"\nsecond line\"";
    assert!(
        String::from_utf8(kept).unwrap().contains(note)
            ^ String::from_utf8(withheld).unwrap().contains(note)
    );
}

#[test]
fn the_unseal_reopens_the_salt_recomputes_the_partition_and_rehashes_custody() {
    let salt = salt();
    let corpus = icr(30);
    let (custody, custody_root) = store("unseal-custody");
    let (authoring, _) = store("unseal-authoring");
    let stores = HoldoutStores {
        custody: &custody,
        authoring: &authoring,
    };
    let s = sealed(seal(&icr_spec(&salt), &[corpus.payload()], stores).unwrap());
    let universe = universe(&[corpus.payload()]).unwrap();
    assert_eq!(universe, corpus.ids);

    // The authorized unseal: the right salt over the same ids recomputes the committed partition.
    let partition = verify_unseal(&s.record, Some(&salt), &universe, &s.custody, &custody).unwrap();
    assert_eq!(partition.withheld().len(), 6);

    // Another salt does not open the commitment.
    let wrong = SealSalt::from_bytes([0xa5; 32]);
    let error =
        verify_unseal(&s.record, Some(&wrong), &universe, &s.custody, &custody).unwrap_err();
    assert!(matches!(error, IngestError::SealInvalid { .. }), "{error}");
    // An id set with a withheld id dropped is not the committed id set.
    let mut fewer = universe.clone();
    let dropped = partition.withheld().iter().next().unwrap().clone();
    fewer.remove(&dropped);
    let error = verify_unseal(&s.record, Some(&salt), &fewer, &s.custody, &custody).unwrap_err();
    assert!(matches!(error, IngestError::SealInvalid { .. }), "{error}");
    // Dropping an id left to authoring recomputes the same withheld set (29 ids still withhold 6), so only the
    // committed id set catches it.
    let mut short = universe.clone();
    let kept = partition.authoring().iter().next().unwrap().clone();
    short.remove(&kept);
    assert_eq!(
        s.record
            .rule
            .partition(&short, Some(&salt))
            .unwrap()
            .withheld_digest(),
        s.record.withheld_keys
    );
    let error = verify_unseal(&s.record, Some(&salt), &short, &s.custody, &custody).unwrap_err();
    assert!(matches!(error, IngestError::SealInvalid { .. }), "{error}");
    // Another manifest is not the committed custody manifest.
    let error =
        verify_unseal(&s.record, Some(&salt), &universe, &s.authoring, &custody).unwrap_err();
    assert!(matches!(error, IngestError::SealInvalid { .. }), "{error}");

    // A withheld blob changed in custody refuses forl-store's 505 at the unseal.
    let entry = s.custody.get(ICR_LOCATOR).unwrap();
    let blob = custody_root.join("cas").join(entry.blob.digest.to_string());
    let mut permissions = fs::metadata(&blob).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    fs::set_permissions(&blob, permissions).unwrap();
    let mut bytes = fs::read(&blob).unwrap();
    let last = bytes.len() - 3;
    bytes[last] ^= 1;
    fs::write(&blob, &bytes).unwrap();
    let error = verify_unseal(&s.record, Some(&salt), &universe, &s.custody, &custody).unwrap_err();
    assert_refusal(&error, 505, 8, "forl-store");
}

#[test]
fn a_corrupted_id_or_an_unscannable_table_refuses_before_anything_is_sealed() {
    let salt = salt();
    let mut corpus = icr(10);
    let (custody, custody_root) = store("corrupt-custody");
    let (authoring, authoring_root) = store("corrupt-authoring");
    let stores = HoldoutStores {
        custody: &custody,
        authoring: &authoring,
    };
    // A spreadsheet-coerced FRS id refuses 511.
    let mut text = String::from_utf8(corpus.bytes.clone()).unwrap();
    text.push_str("1.10041E+11,CDU-x,plain\r\n");
    corpus.bytes = text.into_bytes();
    let error = seal(&icr_spec(&salt), &[corpus.payload()], stores).unwrap_err();
    assert_refusal(&error, 511, 5, "forl-ingest");
    // Bytes that are not UTF-8 refuse 902 from the holdout splitter.
    corpus.bytes = vec![0xff, 0xfe, b'\n'];
    let error = seal(&icr_spec(&salt), &[corpus.payload()], stores).unwrap_err();
    assert_refusal(&error, 902, 5, "forl-ingest");
    assert!(
        matches!(&error, IngestError::SchemaUnsupported { parser, .. } if *parser == HOLDOUT_SPLITTER)
    );
    // A table without its key column refuses 902.
    corpus.bytes = b"REGISTRY_ID,UNIT\n110000000001,CDU\n".to_vec();
    let error = seal(&icr_spec(&salt), &[corpus.payload()], stores).unwrap_err();
    assert_refusal(&error, 902, 5, "forl-ingest");
    // Nothing reached either store.
    assert_eq!(
        (blob_count(&custody_root), blob_count(&authoring_root)),
        (0, 0)
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Gaps, stores and determinism
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn an_unusable_partition_is_a_stratum_3b_gap_and_writes_nothing() {
    let corpus = ghgrp();
    let (custody, custody_root) = store("gap-custody");
    let (authoring, authoring_root) = store("gap-authoring");
    let stores = HoldoutStores {
        custody: &custody,
        authoring: &authoring,
    };
    let gap =
        |spec: &SealSpec<'_>, payloads: &[HoldoutPayload<'_>]| match seal(spec, payloads, stores)
            .unwrap()
        {
            SealOutcome::Gap(gap) => gap.reason,
            SealOutcome::Sealed(_) => panic!("expected a gap"),
        };
    let payloads = corpus.payloads();
    // RY2023 listed, but the corpus stops at RY2022.
    let reason = gap(&ghgrp_spec(), &payloads[..3]);
    assert!(reason.contains("`RY2023` has no payload"), "{reason}");
    // Every year withheld leaves nothing to author on.
    let all = SealSpec {
        rule: PartitionRule::listed("reporting_year", YEARS),
        ..ghgrp_spec()
    };
    assert!(gap(&all, &payloads).contains("nothing to author on"));
    // Nothing listed withholds nothing.
    let none = SealSpec {
        rule: PartitionRule::listed("reporting_year", Vec::<String>::new()),
        ..ghgrp_spec()
    };
    assert!(gap(&none, &payloads).contains("withholds nothing"));
    // No payloads at all.
    assert!(gap(&ghgrp_spec(), &[]).contains("no partition keys"));
    // A single id under a sealed-hash rule: one withheld, none to author on.
    let salt = salt();
    let one = icr(1);
    let reason = match seal(&icr_spec(&salt), &[one.payload()], stores).unwrap() {
        SealOutcome::Gap(gap) => {
            assert_eq!(gap.family, "ICR");
            gap.reason
        }
        SealOutcome::Sealed(_) => panic!("expected a gap"),
    };
    assert!(reason.contains("nothing to author on"), "{reason}");
    assert_eq!(
        (blob_count(&custody_root), blob_count(&authoring_root)),
        (0, 0)
    );
}

#[test]
fn custody_and_authoring_must_not_share_a_store() {
    let corpus = ghgrp();
    let (one, _) = store("shared");
    let same = HoldoutStores {
        custody: &one,
        authoring: &one,
    };
    let error = seal(&ghgrp_spec(), &corpus.payloads(), same).unwrap_err();
    assert!(matches!(error, IngestError::Misuse { .. }), "{error}");
}

#[cfg(unix)]
#[test]
fn two_journals_over_one_content_addressed_store_are_caught_by_the_custody_probe() {
    let corpus = ghgrp();
    let (custody, custody_root) = store("aliased-custody");
    let authoring_root = scratch("aliased-authoring");
    std::os::unix::fs::symlink(custody_root.join("cas"), authoring_root.join("cas")).unwrap();
    let authoring = Journal::create(&authoring_root).unwrap_or_else(|e| panic!("{e}"));
    let stores = HoldoutStores {
        custody: &custody,
        authoring: &authoring,
    };
    let error = seal(&ghgrp_spec(), &corpus.payloads(), stores).unwrap_err();
    assert!(
        matches!(&error, IngestError::Misuse { detail } if detail.contains("share a content-addressed store")),
        "{error}"
    );
    // Only the probe was written; no family bytes reached the shared store.
    assert_eq!(blob_count(&custody_root), 1);
}

#[test]
fn custody_changes_no_rights_label() {
    // Open assays by sample id: ASY-15 carries its attribution obligation (B-at) through the seal.
    let source = src("SRC:ASY-15");
    let rights = label(&source);
    assert!(
        !rights.licences.is_empty(),
        "ASY-15 carries its attribution obligation"
    );
    let vintage = vid("WK0-09");
    let samples: Vec<String> = (0..10).map(|i| format!("COA-{:05}", 100 + i)).collect();
    let locators: Vec<String> = samples
        .iter()
        .map(|s| format!("WK0-09 ASY-15 coa/{s}.csv"))
        .collect();
    let bytes: Vec<Vec<u8>> = samples
        .iter()
        .map(|s| format!("SAMPLE,API\n{s},31.2\n").into_bytes())
        .collect();
    let payloads: Vec<HoldoutPayload<'_>> = (0..samples.len())
        .map(|i| HoldoutPayload {
            locator: &locators[i],
            source: &source,
            vintage: &vintage,
            rights: &rights,
            bytes: &bytes[i],
            withholding: Withholding::Whole { key: &samples[i] },
        })
        .collect();
    let salt = salt();
    let spec = SealSpec {
        family: "open assays",
        rule: PartitionRule::sealed_hash("assay_sample_id", DEFAULT_WITHHELD_PER_MILLE, &salt),
        salt: Some(&salt),
        precedes: "BD-068",
        custody: "custody://holdout/assays",
    };
    let (custody, _) = store("rights-custody");
    let (authoring, _) = store("rights-authoring");
    let stores = HoldoutStores {
        custody: &custody,
        authoring: &authoring,
    };
    let s = sealed(seal(&spec, &payloads, stores).unwrap());
    assert_eq!((s.custody.len(), s.authoring.len()), (2, 8));
    for entry in s.custody.entries().chain(s.authoring.entries()) {
        assert_eq!(entry.rights, rights, "{}", entry.locator);
        assert_eq!(entry.source, source);
    }
}

#[test]
fn the_same_corpus_seals_to_the_same_commitment() {
    let corpus = ghgrp();
    let run = |tag: &str| {
        let (custody, _) = store(&format!("{tag}-custody"));
        let (authoring, _) = store(&format!("{tag}-authoring"));
        let stores = HoldoutStores {
            custody: &custody,
            authoring: &authoring,
        };
        sealed(seal(&ghgrp_spec(), &corpus.payloads(), stores).unwrap())
    };
    let (a, b) = (run("det-a"), run("det-b"));
    assert_eq!(a, b);
    assert_eq!(a.record.commitment(), b.record.commitment());
    // Any change to what the seal commits to changes the commitment.
    let mut moved = a.record.clone();
    moved.precedes = "BD-065.1";
    assert_ne!(moved.commitment(), a.record.commitment());
    let mut renamed = a.record.clone();
    renamed.custody = "custody://elsewhere".into();
    assert_ne!(renamed.commitment(), a.record.commitment());
}

// ---------------------------------------------------------------------------------------------------------------------
// Timestamps: TwoIndependentTsa (P2R ruling R2-04)
// ---------------------------------------------------------------------------------------------------------------------

fn receipt(tsa: &str, commitment: Digest32, at: &str, verified_by: &[&str]) -> TimestampReceipt {
    TimestampReceipt {
        tsa: tsa.into(),
        root: Digest32::of_content(format!("the root of {tsa}").as_bytes()),
        commitment,
        token: Digest32::of_content(format!("{tsa} token over {commitment}").as_bytes()),
        gen_time: utc(at),
        accuracy: SimDurationNs(0),
        verified_by: verified_by.iter().map(|v| (*v).to_owned()).collect(),
    }
}

fn ghgrp_record() -> SealRecord {
    let corpus = ghgrp();
    let (custody, _) = store("ts-custody");
    let (authoring, _) = store("ts-authoring");
    let stores = HoldoutStores {
        custody: &custody,
        authoring: &authoring,
    };
    sealed(seal(&ghgrp_spec(), &corpus.payloads(), stores).unwrap()).record
}

#[test]
fn a_seal_counts_only_with_two_independent_verified_receipts_dated_before_authoring() {
    const BD014: &str = "bd-014-openssl-ts";
    const PORT: &str = "forl-ingest-rfc3161";
    let starts = utc("2026-12-10T00:00:00Z");
    let mut record = ghgrp_record();
    let c = record.commitment();
    let counts = |r: &SealRecord, verifiers: &[&str]| {
        r.counts(TimestampPolicy::TwoIndependentTsa, verifiers, starts)
    };
    let invalid = |result: Result<(), IngestError>| match result {
        Err(e @ IngestError::SealInvalid { .. }) => assert!(e.to_refusal().unwrap().is_none()),
        other => panic!("expected SealInvalid, got {other:?}"),
    };

    invalid(counts(&record, &[BD014]));
    record
        .timestamps
        .push(receipt("digicert", c, "2026-12-04T05:00:00Z", &[BD014]));
    invalid(counts(&record, &[BD014]));
    // A second receipt from the same TSA is not independent.
    record
        .timestamps
        .push(receipt("digicert", c, "2026-12-04T05:01:00Z", &[BD014]));
    invalid(counts(&record, &[BD014]));
    // A second TSA over another commitment, unverified, or dated at authoring start does not count. Nor does one whose clock
    // may be off by the minute that is left, or one under the first one's root.
    let other = Digest32::of_content(b"another seal");
    for bad in [
        receipt("freetsa", other, "2026-12-04T05:02:00Z", &[BD014]),
        receipt("freetsa", c, "2026-12-04T05:02:00Z", &[]),
        receipt("freetsa", c, "2026-12-10T00:00:00Z", &[BD014]),
        TimestampReceipt {
            accuracy: SimDurationNs(60_000_000_000),
            ..receipt("freetsa", c, "2026-12-09T23:59:00Z", &[BD014])
        },
        TimestampReceipt {
            accuracy: SimDurationNs(-1),
            ..receipt("freetsa", c, "2026-12-04T05:02:00Z", &[BD014])
        },
        TimestampReceipt {
            root: record.timestamps[0].root,
            ..receipt("freetsa", c, "2026-12-04T05:02:00Z", &[BD014])
        },
    ] {
        let mut r = record.clone();
        r.timestamps.push(bad);
        invalid(counts(&r, &[BD014]));
    }
    // Two TSAs, both verified, both before authoring: the seal counts.
    record
        .timestamps
        .push(receipt("freetsa", c, "2026-12-04T05:02:00Z", &[BD014]));
    counts(&record, &[BD014]).unwrap();
    // A name differing only in case or spacing is the same TSA.
    let mut renamed = record.clone();
    renamed.timestamps.retain(|r| r.tsa == "digicert");
    renamed
        .timestamps
        .push(receipt(" DigiCert ", c, "2026-12-04T05:03:00Z", &[BD014]));
    invalid(counts(&renamed, &[BD014]));
    // One token offered under a second TSA's name makes the seal invalid, whatever else it holds.
    let mut borrowed = record.clone();
    let mut copy = borrowed.timestamps[0].clone();
    copy.tsa = "sectigo".into();
    borrowed.timestamps.push(copy);
    invalid(counts(&borrowed, &[BD014]));
    // One TSA plus git never counts, whatever the receipts.
    invalid(record.counts(TimestampPolicy::SingleTsaPlusGit, &[BD014], starts));
    // Before the unseal, both verifiers must return Verified for each receipt.
    invalid(counts(&record, &[BD014, PORT]));
    for r in &mut record.timestamps {
        r.verified_by.insert(PORT.into());
    }
    counts(&record, &[BD014, PORT]).unwrap();
    // A change to the sealed record after stamping orphans its receipts.
    let mut altered = record.clone();
    altered.custody = "custody://elsewhere".into();
    invalid(counts(&altered, &[BD014]));
}

/// Two real tokens, over the first forecast of week 0, stand here for those over a seal.
#[test]
fn a_receipt_says_what_its_token_says() {
    const ID: &str = "c39bd72bbb7566d98bbd0e82a842124e9892738553e03a726c0306ddba50588f";
    const AUTHORITIES: [(&str, &str); 2] = [
        (
            "digicert",
            "59df317bfa9f4f0ab7ca514d7772296aa2c765b87664d08b96e57399e364729c",
        ),
        (
            "freetsa",
            "52c54ba340885605314daa1857c8763b94087d05c636092938d4e2d1818e99b5",
        ),
    ];
    let week0 = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../forecasts/wk0");
    let load = |path: String| {
        fs::read(week0.join(&path)).unwrap_or_else(|error| panic!("{path}: {error}"))
    };
    let stamped = load(format!("registrations/{ID}.json"));
    let minute = SimDurationNs(60_000_000_000);

    let mut record = ghgrp_record();
    let c = record.commitment();
    for (tsa, root) in AUTHORITIES {
        let token = load(format!("receipts/{ID}/{tsa}.tsr"));
        let check = |stamped: &[u8], root: &str| {
            TimestampReceipt::check(tsa, &token, stamped, c, root.parse().unwrap(), minute)
        };
        let receipt = check(&stamped, root).unwrap();
        assert_eq!(receipt.token, Digest32::of_content(&token));
        assert_eq!(
            receipt.accuracy, minute,
            "neither authority names an accuracy"
        );
        record.timestamps.push(receipt);
        assert!(check(b"other bytes", root).is_err());
        let other = AUTHORITIES.iter().find(|(name, _)| *name != tsa).unwrap().1;
        assert!(check(&stamped, other).is_err());
    }

    let last = record.timestamps.iter().map(|r| r.gen_time).max().unwrap();
    let proven = last.checked_add(minute).unwrap();
    let counts = |starts| {
        record.counts(
            TimestampPolicy::TwoIndependentTsa,
            &[TIME_STAMP_VERIFIER],
            starts,
        )
    };
    assert!(matches!(
        counts(proven),
        Err(IngestError::SealInvalid { .. })
    ));
    counts(proven.checked_add(SimDurationNs(1)).unwrap()).unwrap();
}
