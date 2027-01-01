//! The stratum-3b blind holdout (§49.8 step 3; BD-345). Before a family's parser is authored, a partition of its
//! archived `ObservedPayload` bytes is withheld and committed by digest. The parser's author never reads it.
//!
//! - **Partitions.** A partition is either listed (GHGRP reporting years 2022–2023, NEI states, a withheld prior
//!   vintage) or sealed by hash. A sealed-hash partition takes `BLAKE3(seal_salt ‖ id)` over strict-string ids and
//!   withholds the lowest fraction of the hash order, 20% by default, rounded up. The salt stays secret until the
//!   authorized unseal; only its commitment is published.
//! - **Sealing.** [`seal`] writes the withheld bytes to the custody store only, and the rest to the authoring store.
//!   It withholds either whole payloads, or the withheld records of a table, copied byte for byte under the table's
//!   header. It returns the [`SealRecord`], whose [`SealRecord::commitment`] is what gets timestamped.
//! - **The authoring view.** Authors get an [`AuthoringView`]. It resolves only authoring-manifest locators and
//!   reads only the authoring store. It refuses any other read and logs it; that log is the leakage probe.
//! - **Gaps.** A partition that leaves either side empty, or lists a key the corpus lacks, is a stratum-3b gap
//!   ([`StratumGap`]). It is never waived.
//! - **Timestamps.** A seal counts only under `TimestampPolicy::TwoIndependentTsa`: two RFC 3161 receipts over its
//!   commitment, from different TSAs under different roots, each verified and each dated before the parser's first
//!   authoring commit (P2R ruling R2-04). [`TimestampReceipt::check`] reads one from the token itself.
//! - **Rights.** Custody changes who may read the bytes. It never changes their `RightsLabel` or `UseGrant`s (FE-09).
//!   Each manifest entry carries the payload's label unchanged.

use crate::IngestError;
use crate::id::{Cell, IdShape};
use crate::rfc3161::{NoTimeStamp, TIME_STAMP_VERIFIER, check_time_stamp};
use crate::table::{ParserId, scan_csv};
use forl_src::{Digest32, RightsLabel, SimDurationNs, SourceId, UtcInstant, VintageId};
use forl_store::{CasRef, Journal, StoreError};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::Range;

const SALT_TAG: &str = "forl.ingest.seal_salt.v1";
const KEYS_TAG: &str = "forl.ingest.seal_withheld_keys.v1";
const UNIVERSE_TAG: &str = "forl.ingest.seal_universe.v1";
const MANIFEST_TAG: &str = "forl.ingest.seal_manifest.v1";
const RECORD_TAG: &str = "forl.ingest.seal_record.v1";

/// §49.8's default sealed-hash share: 20% of the ids.
pub const DEFAULT_WITHHELD_PER_MILLE: u16 = 200;

/// The splitter that partitions a table's records by an id column. It reads RFC 4180 CSV like every parser, and
/// refuses 902 on anything else.
pub const HOLDOUT_SPLITTER: ParserId = ParserId {
    name: "forl-ingest.holdout-split",
    version: "1",
};

/// The secret seal salt. It has no `Clone`, and it is never printed or serialised: only its
/// [`commitment`](SealSalt::commitment) is published until the authorized unseal hands the salt to the verifier.
pub struct SealSalt([u8; 32]);

impl SealSalt {
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The salt's public commitment.
    pub fn commitment(&self) -> Digest32 {
        Digest32::of(SALT_TAG, &self.0)
    }

    /// `BLAKE3(seal_salt ‖ id)`, the id's place in the hash order.
    fn rank(&self, id: &str) -> Digest32 {
        let mut bytes = Vec::with_capacity(self.0.len() + id.len());
        bytes.extend_from_slice(&self.0);
        bytes.extend_from_slice(id.as_bytes());
        Digest32::of_content(&bytes)
    }
}

impl fmt::Debug for SealSalt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SealSalt(<secret>)")
    }
}

/// The public form of a partition: what the seal record commits to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PartitionRule {
    /// Withhold the lowest `per_mille`/1000 of `BLAKE3(seal_salt ‖ id)` order, rounded up, over every strict id of
    /// kind `id_kind`. Only the salt's commitment is public.
    SealedHash {
        id_kind: &'static str,
        per_mille: u16,
        salt_commitment: Digest32,
    },
    /// Withhold the listed keys along one dimension: reporting years, states or a prior vintage's label.
    Listed {
        dimension: &'static str,
        withheld: BTreeSet<String>,
    },
}

impl PartitionRule {
    pub fn sealed_hash(id_kind: &'static str, per_mille: u16, salt: &SealSalt) -> Self {
        Self::SealedHash {
            id_kind,
            per_mille,
            salt_commitment: salt.commitment(),
        }
    }

    pub fn listed<K: Into<String>>(
        dimension: &'static str,
        withheld: impl IntoIterator<Item = K>,
    ) -> Self {
        Self::Listed {
            dimension,
            withheld: withheld.into_iter().map(Into::into).collect(),
        }
    }

    /// The partition this rule gives over `universe`, the family's canonical key set. A sealed-hash rule needs the
    /// salt behind its commitment; any other salt is refused, never silently used.
    pub fn partition(
        &self,
        universe: &BTreeSet<String>,
        salt: Option<&SealSalt>,
    ) -> Result<Partition, IngestError> {
        let withheld: BTreeSet<String> = match self {
            Self::SealedHash {
                per_mille,
                salt_commitment,
                ..
            } => {
                if !(1..1000).contains(per_mille) {
                    return Err(IngestError::Misuse {
                        detail: format!(
                            "a sealed-hash partition withholds 1 to 999 per mille, not {per_mille}"
                        ),
                    });
                }
                let salt = salt.ok_or_else(|| IngestError::Misuse {
                    detail: "a sealed-hash partition needs its seal salt".into(),
                })?;
                if salt.commitment() != *salt_commitment {
                    return Err(IngestError::SealInvalid {
                        detail: "the salt does not open the rule's salt commitment".into(),
                    });
                }
                let mut ranked: Vec<(Digest32, &String)> =
                    universe.iter().map(|id| (salt.rank(id), id)).collect();
                ranked.sort();
                let count = (ranked.len() * usize::from(*per_mille)).div_ceil(1000);
                ranked[..count]
                    .iter()
                    .map(|(_, id)| (*id).clone())
                    .collect()
            }
            Self::Listed { withheld, .. } => withheld.clone(),
        };
        let authoring = universe.difference(&withheld).cloned().collect();
        Ok(Partition {
            withheld,
            authoring,
        })
    }

    fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Self::SealedHash {
                id_kind,
                per_mille,
                salt_commitment,
            } => {
                field(out, b"sealed_hash");
                field(out, id_kind.as_bytes());
                field(out, &per_mille.to_le_bytes());
                field(out, salt_commitment.as_bytes());
            }
            Self::Listed {
                dimension,
                withheld,
            } => {
                field(out, b"listed");
                field(out, dimension.as_bytes());
                count(out, withheld.len());
                for key in withheld {
                    field(out, key.as_bytes());
                }
            }
        }
    }
}

/// A partition of a family's keys into the withheld set and the authoring set.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Partition {
    withheld: BTreeSet<String>,
    authoring: BTreeSet<String>,
}

impl Partition {
    pub fn withheld(&self) -> &BTreeSet<String> {
        &self.withheld
    }

    pub fn authoring(&self) -> &BTreeSet<String> {
        &self.authoring
    }

    pub fn withholds(&self, key: &str) -> bool {
        self.withheld.contains(key)
    }

    /// The digest the seal record commits to. The keys themselves stay in custody until the unseal.
    pub fn withheld_digest(&self) -> Digest32 {
        keys_digest(KEYS_TAG, &self.withheld)
    }
}

/// How a payload is withheld.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Withholding<'a> {
    /// The whole payload falls under one key: a reporting year, a state, a vintage label or a sample id.
    Whole { key: &'a str },
    /// A table whose records are keyed by a strict-string column, such as an FRS id or a state code.
    Records {
        column: &'static str,
        shape: IdShape,
    },
}

/// One archived payload of the family being sealed.
#[derive(Clone, Copy, Debug)]
pub struct HoldoutPayload<'a> {
    /// The WK0 locator: corpus part, label and route, as the archive manifest names them.
    pub locator: &'a str,
    pub source: &'a SourceId,
    pub vintage: &'a VintageId,
    pub rights: &'a RightsLabel,
    pub bytes: &'a [u8],
    pub withholding: Withholding<'a>,
}

/// The family's canonical key set: every whole payload's key and every id in a keyed table. An id cell that is not
/// strict text refuses 511 here, before anything is sealed. A table outside RFC 4180, or without its key column,
/// refuses 902.
pub fn universe(payloads: &[HoldoutPayload<'_>]) -> Result<BTreeSet<String>, IngestError> {
    let mut keys = BTreeSet::new();
    for payload in payloads {
        match payload.withholding {
            Withholding::Whole { key } => {
                keys.insert(key.to_owned());
            }
            Withholding::Records { column, shape } => {
                let table = KeyedTable::split(payload, column, shape)?;
                keys.extend(table.records.into_iter().map(|(key, _)| key));
            }
        }
    }
    Ok(keys)
}

/// A keyed table's header bytes (with any byte-order mark) and each record's key and byte range.
struct KeyedTable<'a> {
    header: &'a [u8],
    records: Vec<(String, Range<usize>)>,
}

impl<'a> KeyedTable<'a> {
    fn split(
        payload: &HoldoutPayload<'a>,
        column: &'static str,
        shape: IdShape,
    ) -> Result<Self, IngestError> {
        let unsupported = |detail: String| IngestError::SchemaUnsupported {
            parser: HOLDOUT_SPLITTER,
            detail: format!("{}: {detail}", payload.locator),
        };
        let text = std::str::from_utf8(payload.bytes).map_err(|e| {
            unsupported(format!(
                "the bytes are not UTF-8 (first invalid byte at offset {})",
                e.valid_up_to()
            ))
        })?;
        let bom = if text.starts_with('\u{feff}') { 3 } else { 0 };
        let mut records = scan_csv(&text[bom..]).map_err(unsupported)?.into_iter();
        let header = records
            .next()
            .ok_or_else(|| unsupported("there is no header record".into()))?;
        let mut positions = header
            .fields
            .iter()
            .enumerate()
            .filter(|(_, name)| *name == column);
        let (index, _) = positions
            .next()
            .ok_or_else(|| unsupported(format!("there is no `{column}` column")))?;
        if positions.next().is_some() {
            return Err(unsupported(format!("column `{column}` appears twice")));
        }
        let mut keyed = Vec::new();
        for (offset, record) in records.enumerate() {
            let number = offset + 1;
            if record.fields.len() != header.fields.len() {
                return Err(unsupported(format!(
                    "record {number} has {} fields; the header has {}",
                    record.fields.len(),
                    header.fields.len()
                )));
            }
            let id = shape
                .parse(Cell::Text(&record.fields[index]))
                .map_err(|e| IngestError::IdentifierNotStrict {
                    column: column.to_owned(),
                    record: number,
                    cell: e.cell,
                    detail: e.detail,
                })?;
            keyed.push((
                id.as_str().to_owned(),
                bom + record.span.start..bom + record.span.end,
            ));
        }
        Ok(Self {
            header: &payload.bytes[..bom + header.span.end],
            records: keyed,
        })
    }
}

/// One stored payload, or one side of a split table, as a manifest lists it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestEntry {
    pub locator: String,
    pub source: SourceId,
    pub vintage: VintageId,
    /// The payload's rights label, unchanged by custody.
    pub rights: RightsLabel,
    pub blob: CasRef,
    /// The number of data records on this side of a split table, or `None` for a whole payload.
    pub records: Option<usize>,
}

/// The payloads on one side of a seal, by locator.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Manifest {
    entries: BTreeMap<String, ManifestEntry>,
}

impl Manifest {
    /// The manifest of `entries`, for a reader that has them from a published record. It proves nothing by itself:
    /// [`AuthoringView::open`] compares its digest with the one the seal committed to. A locator given twice is
    /// refused.
    pub fn of(entries: impl IntoIterator<Item = ManifestEntry>) -> Result<Self, IngestError> {
        let mut manifest = Self::default();
        for entry in entries {
            if let Some(twice) = manifest.entries.insert(entry.locator.clone(), entry) {
                return Err(IngestError::Misuse {
                    detail: format!("locator {} is given twice", twice.locator),
                });
            }
        }
        Ok(manifest)
    }

    pub fn get(&self, locator: &str) -> Option<&ManifestEntry> {
        self.entries.get(locator)
    }

    /// Entries in locator order.
    pub fn entries(&self) -> impl Iterator<Item = &ManifestEntry> {
        self.entries.values()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn digest(&self) -> Digest32 {
        let mut out = Vec::new();
        count(&mut out, self.entries.len());
        for entry in self.entries.values() {
            field(&mut out, entry.locator.as_bytes());
            field(&mut out, entry.source.as_str().as_bytes());
            field(&mut out, entry.vintage.as_str().as_bytes());
            encode_rights(&mut out, &entry.rights);
            field(&mut out, entry.blob.digest.as_bytes());
            field(&mut out, &entry.blob.len.to_le_bytes());
            match entry.records {
                None => field(&mut out, b"whole"),
                Some(n) => {
                    field(&mut out, b"records");
                    count(&mut out, n);
                }
            }
        }
        Digest32::of(MANIFEST_TAG, &out)
    }
}

/// How a seal's timestamps are judged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimestampPolicy {
    /// Two RFC 3161 receipts from different TSAs (P2R ruling R2-04).
    TwoIndependentTsa,
    /// One TSA receipt plus the git history. This never makes a seal valid.
    SingleTsaPlusGit,
}

/// One RFC 3161 receipt over a seal commitment, as BD-014's two-TSA procedure archived and verified it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TimestampReceipt {
    /// The issuing TSA, such as `digicert` or `freetsa`. Compared after trimming, case-insensitively.
    pub tsa: String,
    /// SHA-256 of the public key of the root that the token's certificates lead to. Two TSAs under one root count as one.
    pub root: Digest32,
    /// The seal commitment that the stamped request encodes.
    pub commitment: Digest32,
    /// BLAKE3 of the archived DER token.
    pub token: Digest32,
    /// The token's `genTime`.
    pub gen_time: UtcInstant,
    /// How far the TSA's clock may be off. The token may be that much younger than its `genTime`.
    pub accuracy: SimDurationNs,
    /// The verifiers that returned `Verified` for this token: BD-014's `openssl ts` procedure at seal time, and also
    /// forl-ingest's own ([`TIME_STAMP_VERIFIER`]) before the unseal.
    pub verified_by: BTreeSet<String>,
}

impl TimestampReceipt {
    /// The receipt that forl-ingest reads from the token itself. `stamped` are the bytes that the TSA saw. The caller has to know that
    /// they hold `commitment`. `fallback` is the accuracy for a token that names none.
    ///
    /// # Errors
    ///
    /// The token does not verify over these bytes under this root.
    pub fn check(
        tsa: &str,
        token: &[u8],
        stamped: &[u8],
        commitment: Digest32,
        root: Digest32,
        fallback: SimDurationNs,
    ) -> Result<Self, NoTimeStamp> {
        let stamp = check_time_stamp(token, stamped, root)?;
        Ok(Self {
            tsa: tsa.to_owned(),
            root,
            commitment,
            token: Digest32::of_content(token),
            gen_time: stamp.issued,
            accuracy: stamp.accuracy.unwrap_or(fallback),
            verified_by: BTreeSet::from([TIME_STAMP_VERIFIER.to_owned()]),
        })
    }

    /// Whether the token was there before `moment`, however wrong the TSA's clock may be.
    fn before(&self, moment: UtcInstant) -> bool {
        let latest = self.gen_time.checked_add(self.accuracy);
        self.accuracy.0 >= 0 && latest.is_ok_and(|latest| latest < moment)
    }
}

/// The seal's durable record. Everything except its timestamps goes into the commitment the timestamps cover.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealRecord {
    pub family: &'static str,
    pub sources: BTreeSet<SourceId>,
    pub vintages: BTreeSet<VintageId>,
    pub rule: PartitionRule,
    /// Every key the partition was drawn from, so the unseal cannot recompute it over another id set.
    pub universe: Digest32,
    pub withheld_keys: Digest32,
    pub sealed_manifest: Digest32,
    pub authoring_manifest: Digest32,
    /// Where the custody store lives. Never the salt.
    pub custody: String,
    /// The parser bead whose first authoring commit the seal must precede.
    pub precedes: &'static str,
    pub timestamps: Vec<TimestampReceipt>,
}

impl SealRecord {
    /// The digest the two TSAs stamp.
    pub fn commitment(&self) -> Digest32 {
        let mut out = Vec::new();
        field(&mut out, self.family.as_bytes());
        count(&mut out, self.sources.len());
        for source in &self.sources {
            field(&mut out, source.as_str().as_bytes());
        }
        count(&mut out, self.vintages.len());
        for vintage in &self.vintages {
            field(&mut out, vintage.as_str().as_bytes());
        }
        self.rule.encode(&mut out);
        field(&mut out, self.universe.as_bytes());
        field(&mut out, self.withheld_keys.as_bytes());
        field(&mut out, self.sealed_manifest.as_bytes());
        field(&mut out, self.authoring_manifest.as_bytes());
        field(&mut out, self.custody.as_bytes());
        field(&mut out, self.precedes.as_bytes());
        Digest32::of(RECORD_TAG, &out)
    }

    /// Whether this seal counts toward a 3b score. Under `TwoIndependentTsa` it needs receipts from two different
    /// TSAs under two different roots. Each must cover this record's commitment, be verified by every verifier in
    /// `verifiers`, and be dated strictly before `authoring_starts`, with the error of the TSA's clock added. A receipt
    /// failing any of these does not count. One token claimed under
    /// two TSA names makes the seal invalid outright. A seal that falls short is invalid, which makes its family a
    /// 3b gap. The TSA name is a label: that the token really comes from that TSA is the verifiers' to establish.
    pub fn counts(
        &self,
        policy: TimestampPolicy,
        verifiers: &[&str],
        authoring_starts: UtcInstant,
    ) -> Result<(), IngestError> {
        let invalid = |detail: String| IngestError::SealInvalid { detail };
        if policy != TimestampPolicy::TwoIndependentTsa {
            return Err(invalid(format!(
                "{}: only TwoIndependentTsa makes a seal valid, not {policy:?}",
                self.family
            )));
        }
        if verifiers.is_empty() {
            return Err(IngestError::Misuse {
                detail: "a seal's receipts are judged against at least one verifier".into(),
            });
        }
        let commitment = self.commitment();
        let mut tokens: BTreeMap<Digest32, String> = BTreeMap::new();
        let (mut tsas, mut roots) = (BTreeSet::new(), BTreeSet::new());
        for receipt in self.timestamps.iter().filter(|r| {
            r.commitment == commitment
                && verifiers.iter().all(|v| r.verified_by.contains(*v))
                && r.before(authoring_starts)
        }) {
            let tsa = receipt.tsa.trim().to_ascii_lowercase();
            if let Some(seen) = tokens.insert(receipt.token, tsa.clone())
                && seen != tsa
            {
                return Err(invalid(format!(
                    "{}: token {} is claimed by both `{seen}` and `{tsa}`; one token is one TSA's receipt",
                    self.family, receipt.token
                )));
            }
            tsas.insert(tsa);
            roots.insert(receipt.root);
        }
        let independent = tsas.len().min(roots.len());
        if independent < 2 {
            return Err(invalid(format!(
                "{}: {independent} independent TSA receipt(s) over commitment {commitment} count, verified by \
                 {verifiers:?} before authoring starts; two are required",
                self.family
            )));
        }
        Ok(())
    }
}

/// What to seal and under which rule.
#[derive(Debug)]
pub struct SealSpec<'a> {
    pub family: &'static str,
    pub rule: PartitionRule,
    /// The salt behind a sealed-hash rule's commitment. `None` for a listed rule.
    pub salt: Option<&'a SealSalt>,
    pub precedes: &'static str,
    pub custody: &'a str,
}

/// The two stores a seal writes to. They must not share a content-addressed store.
#[derive(Clone, Copy)]
pub struct HoldoutStores<'a> {
    pub custody: &'a Journal,
    pub authoring: &'a Journal,
}

/// A family with no usable 3b holdout. G-M0-FIDELITY does not pass while any M0-core family has one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StratumGap {
    pub family: &'static str,
    pub reason: String,
}

/// A completed seal. Its `custody` manifest is for the custodian. Authors get the `authoring` manifest only, through
/// an [`AuthoringView`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sealed {
    pub record: SealRecord,
    pub authoring: Manifest,
    pub custody: Manifest,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SealOutcome {
    Sealed(Box<Sealed>),
    Gap(StratumGap),
}

/// Seal `payloads` under `spec.rule`. The withheld bytes go to the custody store only; everything else goes to the
/// authoring store. A partition with nothing to withhold or nothing to author on is a gap, and a gap writes nothing.
pub fn seal(
    spec: &SealSpec<'_>,
    payloads: &[HoldoutPayload<'_>],
    stores: HoldoutStores<'_>,
) -> Result<SealOutcome, IngestError> {
    let misuse = |detail: String| IngestError::Misuse { detail };
    if std::ptr::eq(stores.custody, stores.authoring) {
        return Err(misuse(
            "custody and authoring must be different stores".into(),
        ));
    }
    let mut locators = BTreeSet::new();
    if let Some(dup) = payloads.iter().find(|p| !locators.insert(p.locator)) {
        return Err(misuse(format!("locator {} is given twice", dup.locator)));
    }
    let gap = |reason: String| {
        Ok(SealOutcome::Gap(StratumGap {
            family: spec.family,
            reason,
        }))
    };
    let universe = universe(payloads)?;
    if universe.is_empty() {
        return gap("the corpus has no partition keys".into());
    }
    let partition = spec.rule.partition(&universe, spec.salt)?;
    if let Some(absent) = partition.withheld.iter().find(|k| !universe.contains(*k)) {
        return gap(format!(
            "listed key `{absent}` has no payload in the corpus"
        ));
    }
    if partition.withheld.is_empty() {
        return gap("the partition withholds nothing".into());
    }
    if partition.authoring.is_empty() {
        return gap("the partition leaves nothing to author on".into());
    }

    // A probe blob written to custody must not resolve through the authoring store, or the two share a CAS.
    let probe = format!(
        "forl-ingest custody probe\nfamily={}\ncustody={}\n",
        spec.family, spec.custody
    );
    let probe = put(stores.custody, probe.as_bytes())?;
    if stores.authoring.blobs().read(probe).is_ok() {
        return Err(misuse(format!(
            "the authoring store resolves custody blob {}: the two stores share a content-addressed store",
            probe.digest
        )));
    }

    let mut authoring = Manifest::default();
    let mut custody = Manifest::default();
    for payload in payloads {
        let entry = |blob: CasRef, records: Option<usize>| ManifestEntry {
            locator: payload.locator.to_owned(),
            source: payload.source.clone(),
            vintage: payload.vintage.clone(),
            rights: payload.rights.clone(),
            blob,
            records,
        };
        match payload.withholding {
            Withholding::Whole { key } => {
                let (manifest, store) = if partition.withholds(key) {
                    (&mut custody, stores.custody)
                } else {
                    (&mut authoring, stores.authoring)
                };
                let blob = put(store, payload.bytes)?;
                manifest
                    .entries
                    .insert(payload.locator.to_owned(), entry(blob, None));
            }
            Withholding::Records { column, shape } => {
                let table = KeyedTable::split(payload, column, shape)?;
                let mut kept = table.header.to_vec();
                let mut withheld = table.header.to_vec();
                let (mut kept_n, mut withheld_n) = (0, 0);
                for (key, span) in &table.records {
                    if partition.withholds(key) {
                        withheld.extend_from_slice(&payload.bytes[span.clone()]);
                        withheld_n += 1;
                    } else {
                        kept.extend_from_slice(&payload.bytes[span.clone()]);
                        kept_n += 1;
                    }
                }
                let kept = put(stores.authoring, &kept)?;
                let withheld = put(stores.custody, &withheld)?;
                authoring
                    .entries
                    .insert(payload.locator.to_owned(), entry(kept, Some(kept_n)));
                custody.entries.insert(
                    payload.locator.to_owned(),
                    entry(withheld, Some(withheld_n)),
                );
            }
        }
    }

    let record = SealRecord {
        family: spec.family,
        sources: payloads.iter().map(|p| p.source.clone()).collect(),
        vintages: payloads.iter().map(|p| p.vintage.clone()).collect(),
        rule: spec.rule.clone(),
        universe: keys_digest(UNIVERSE_TAG, &universe),
        withheld_keys: partition.withheld_digest(),
        sealed_manifest: custody.digest(),
        authoring_manifest: authoring.digest(),
        custody: spec.custody.to_owned(),
        precedes: spec.precedes,
        timestamps: Vec::new(),
    };
    Ok(SealOutcome::Sealed(Box::new(Sealed {
        record,
        authoring,
        custody,
    })))
}

/// The authorized unseal's check, which BD-076 runs. `universe` must be the id set the seal was drawn from, the salt
/// must open its commitment, the partition recomputed over `universe` must be the committed one, and every custody
/// blob must still hash to its manifest entry (forl-store 505 on a tampered blob, 506 on a missing one). The
/// receipts are not judged here: the caller re-verifies them and requires `SealRecord::counts` before it unseals.
pub fn verify_unseal(
    record: &SealRecord,
    salt: Option<&SealSalt>,
    universe: &BTreeSet<String>,
    custody: &Manifest,
    store: &Journal,
) -> Result<Partition, IngestError> {
    if keys_digest(UNIVERSE_TAG, universe) != record.universe {
        return Err(IngestError::SealInvalid {
            detail: format!(
                "{}: the id set offered at unseal is not the one the seal was drawn from",
                record.family
            ),
        });
    }
    let partition = record.rule.partition(universe, salt)?;
    if partition.withheld_digest() != record.withheld_keys {
        return Err(IngestError::SealInvalid {
            detail: format!(
                "{}: the partition recomputed at unseal is not the one the seal committed to",
                record.family
            ),
        });
    }
    if custody.digest() != record.sealed_manifest {
        return Err(IngestError::SealInvalid {
            detail: format!(
                "{}: the custody manifest is not the one the seal committed to",
                record.family
            ),
        });
    }
    for entry in custody.entries() {
        store
            .blobs()
            .read(entry.blob)
            .map_err(|e| IngestError::Store(StoreError::Blob(e)))?;
    }
    Ok(partition)
}

/// What a parser author may read: the authoring manifest's payloads, from the authoring store. Any other read is
/// refused (506, outside the view) and logged.
pub struct AuthoringView<'a> {
    manifest: &'a Manifest,
    store: &'a Journal,
    refused: Vec<String>,
}

impl fmt::Debug for AuthoringView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthoringView")
            .field("manifest", &self.manifest.digest())
            .field("entries", &self.manifest.len())
            .field("refused", &self.refused)
            .finish_non_exhaustive()
    }
}

impl<'a> AuthoringView<'a> {
    /// A view over `manifest`. The manifest must be the one `record` committed to, so a view cannot be built over a
    /// manifest that has gained the withheld entries.
    pub fn open(
        record: &SealRecord,
        manifest: &'a Manifest,
        store: &'a Journal,
    ) -> Result<Self, IngestError> {
        if manifest.digest() != record.authoring_manifest {
            return Err(IngestError::SealInvalid {
                detail: format!(
                    "{}: this manifest is not the authoring view the seal committed to",
                    record.family
                ),
            });
        }
        Ok(Self {
            manifest,
            store,
            refused: Vec::new(),
        })
    }

    /// The payloads an author may read, in locator order.
    pub fn entries(&self) -> impl Iterator<Item = &ManifestEntry> {
        self.manifest.entries()
    }

    /// The bytes at an authoring-view locator.
    pub fn read(&mut self, locator: &str) -> Result<Vec<u8>, IngestError> {
        match self.manifest.get(locator) {
            Some(entry) => self.fetch(entry.blob),
            None => Err(self.refuse(locator.to_owned())),
        }
    }

    /// The bytes of an authoring-view blob, by digest.
    pub fn read_blob(&mut self, digest: Digest32) -> Result<Vec<u8>, IngestError> {
        match self.manifest.entries().find(|e| e.blob.digest == digest) {
            Some(entry) => self.fetch(entry.blob),
            None => Err(self.refuse(format!("cas:{digest}"))),
        }
    }

    /// Every refused read, in order: the leakage probe's log.
    pub fn refused(&self) -> &[String] {
        &self.refused
    }

    fn fetch(&self, blob: CasRef) -> Result<Vec<u8>, IngestError> {
        self.store
            .blobs()
            .read(blob)
            .map_err(|e| IngestError::Store(StoreError::Blob(e)))
    }

    fn refuse(&mut self, asked: String) -> IngestError {
        self.refused.push(asked.clone());
        IngestError::OutsideAuthoringView { asked }
    }
}

fn put(store: &Journal, bytes: &[u8]) -> Result<CasRef, IngestError> {
    store
        .blobs()
        .put(bytes)
        .map_err(|e| IngestError::Store(StoreError::Blob(e)))
}

/// A length-prefixed digest of a sorted key set under `tag`.
fn keys_digest(tag: &'static str, keys: &BTreeSet<String>) -> Digest32 {
    let mut out = Vec::new();
    count(&mut out, keys.len());
    for key in keys {
        field(&mut out, key.as_bytes());
    }
    Digest32::of(tag, &out)
}

fn field(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn count(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&(n as u64).to_le_bytes());
}

fn encode_rights(out: &mut Vec<u8>, rights: &RightsLabel) {
    count(out, rights.tenants.len());
    for id in &rights.tenants {
        field(out, id.as_str().as_bytes());
    }
    count(out, rights.walls.len());
    for id in &rights.walls {
        field(out, id.as_str().as_bytes());
    }
    count(out, rights.licences.len());
    for id in &rights.licences {
        field(out, id.as_str().as_bytes());
    }
    count(out, rights.sources.len());
    for id in &rights.sources {
        field(out, id.as_str().as_bytes());
    }
}
