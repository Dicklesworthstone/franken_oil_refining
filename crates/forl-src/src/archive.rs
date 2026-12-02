//! The WK0 archive (§49.7; BD-035): [`ArchiveSnapshot`] and its parts, files, stores and status, decoded from
//! `registries/archive_snapshots.toml`, whose schema BD-002 owns.
//!
//! forl-registry parses the file and checks BD-002's row rules (one row per WK0 #, every file's part listed, the
//! row's status following its parts), raising 902 `registry_load_rejected`; forl-store reads it (506 on a missing
//! file). This decode relays those refusals and never raises 902 itself (ruled P2R-R1). It adds the typing the
//! registry leaves as text:
//! - the snapshot id, one of `WK0-01`..`WK0-10`;
//! - each source as a [`SourceId`], always under `SRC:` (§51: "never under the bare acronym"), although BD-002's
//!   capture tool writes R5 ids bare; a quarantine-only sub-manifest with no source row yet (WK0-02's
//!   `local:EIP-FOIA-RY2024`) stays a [`ArchiveSource::LocalManifest`];
//! - the capture time as a [`UtcInstant`] (signed ns since the UTC epoch), which refuses an instant the registry's
//!   calendar check admits but `i64` ns cannot hold (before 1677 or after 2262);
//! - each store id resolved to its [`StoreLocator`] in the designation.
//!
//! [`ArchiveRegister::check_catalogued`] applies INV-DATA-06 to the captures: an archived source with no catalogue
//! row is 508 `UncataloguedSource`. The decode does not re-hash bytes; the re-hash of each part's manifest and of
//! the union manifest is BD-038's.

use crate::catalogue::SourceCatalog;
use crate::rights::RightsRefusal;
use forl_store::archive_rows::{
    ArchiveSnapshots, ArchiveSnapshotsRows, Budget, FileEntry, OpenData03, Part,
    PartStatus as RowPartStatus, Snapshot, SnapshotStatus as RowSnapshotStatus, Store, Value,
};
use forl_store::{Milestone, RegistryLoad, RegistryLoadError, load_registry};
use forl_types::{Digest32, Refusal, RefusalAdapterError, SourceId, UtcInstant};
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

/// One of the ten WK0 corpora, `WK0-01`..`WK0-10` (§49.7).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ArchiveSnapshotId(String);

impl ArchiveSnapshotId {
    /// `WK0-` and two digits naming 1 to 10; anything else is `None`.
    pub fn parse(text: &str) -> Option<Self> {
        let number = text.strip_prefix("WK0-")?;
        let ok = number.len() == 2
            && number.bytes().all(|b| b.is_ascii_digit())
            && (1..=10).contains(&number.parse::<u8>().ok()?);
        ok.then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ArchiveSnapshotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A `source_ids` entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArchiveSource {
    /// An R5 source, under its `SRC:` id.
    Source(SourceId),
    /// A quarantine-only sub-manifest with no source row yet, written `local:<NAME>`; it is also one of the row's
    /// parts (forl-registry's `archive/local-source-unlisted`).
    LocalManifest(String),
}

/// One captured file: `part` names the source or sub-manifest it belongs to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchivedFile {
    pub path: String,
    pub byte_len: u64,
    pub blake3: Digest32,
    pub part: String,
}

/// A part's own capture status.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PartStatus {
    Captured,
    /// What the part's capture could not fetch, as the capture tool recorded it.
    Partial {
        missing: Vec<String>,
    },
    SourceGone {
        missing: Vec<String>,
        mirror: Option<String>,
    },
}

/// One source or sub-manifest of a row, with its own manifest digest, terms digest and status (§49.7).
#[derive(Clone, Debug, PartialEq)]
pub struct ArchivePart {
    pub part: String,
    pub manifest: Digest32,
    pub terms_snapshot: Digest32,
    pub status: PartStatus,
    /// The capture tool's part-level keys beside the core fields (counts, totals), unvalidated.
    pub capture: BTreeMap<String, Value>,
}

/// A row's status: `Captured` only when every part is; a multi-part row is otherwise `Partial`, naming each part that
/// is not `Captured`; a one-part row takes its part's status (§49.7, ruled P2R-R1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SnapshotStatus {
    Captured,
    /// The parts that are not `Captured`, in file order.
    Partial {
        missing: Vec<String>,
    },
    SourceGone {
        last_seen: Option<String>,
        mirror: Option<String>,
    },
}

/// A durable store of the designation (OPEN-DATA-03), as a row names it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoreLocator {
    pub store_id: String,
    pub locator: String,
    pub device_id: String,
    pub media: String,
    pub offsite: bool,
    pub owner_role: String,
    pub sentinel_blake3: Option<String>,
}

/// One WK0 capture (§49.7). The fields after `status` are the rest of what BD-002's capture wrote, kept as parsed.
#[derive(Clone, Debug, PartialEq)]
pub struct ArchiveSnapshot {
    pub snapshot_id: ArchiveSnapshotId,
    pub source_ids: Vec<ArchiveSource>,
    pub url: String,
    pub retrieved_utc: UtcInstant,
    pub files: Vec<ArchivedFile>,
    pub parts: Vec<ArchivePart>,
    /// BLAKE3 over the canonical, sorted union of every part's file list.
    pub manifest: Digest32,
    /// The terms page at capture (one source), else BLAKE3 over the parts' terms digests.
    pub terms_snapshot: Digest32,
    /// The stores holding this capture. §49.7 asks for at least two independent durable stores; the designation is
    /// open until OPEN-DATA-03 is decided, so this decode does not count them.
    pub stores: Vec<StoreLocator>,
    pub status: SnapshotStatus,
    /// The items the capture could not fetch, as the capture tool recorded them.
    pub missing: Vec<String>,
    /// When the source was last seen online, and the mirror captured instead; `SourceGone` repeats both.
    pub last_seen: Option<String>,
    pub mirror: Option<String>,
    pub index_snapshot: Digest32,
    pub index_count: u64,
    pub file_count: u64,
    pub byte_total: u64,
    pub terms_url: String,
    pub rights_link: String,
    pub intake: String,
    pub budget: Budget,
    pub tools: BTreeMap<String, String>,
    /// The capture tool's source-specific keys, unvalidated.
    pub capture: BTreeMap<String, Value>,
}

impl ArchiveSnapshot {
    /// The R5 sources of this capture, in row order.
    pub fn sources(&self) -> impl Iterator<Item = &SourceId> {
        self.source_ids.iter().filter_map(|s| match s {
            ArchiveSource::Source(id) => Some(id),
            ArchiveSource::LocalManifest(_) => None,
        })
    }

    /// The part named `name`.
    pub fn part(&self, name: &str) -> Option<&ArchivePart> {
        self.parts.iter().find(|p| p.part == name)
    }

    /// The files of part `name`, in row order.
    pub fn files_of<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a ArchivedFile> {
        self.files.iter().filter(move |f| f.part == name)
    }
}

/// Why the archive register did not load.
#[derive(Debug)]
pub enum ArchiveError {
    /// forl-store's 506 (missing or unreadable file) or forl-registry's 902, relayed with its raise site.
    Load(RegistryLoadError),
    /// The installed phase precedes WK0's archive. No rows exist, empty or otherwise.
    NotInstalled { installed: Milestone },
    /// forl-registry admitted a row this decode cannot type: a WK0 number outside 01-10, a capture instant outside
    /// `i64` ns, or a store id the designation does not list. A defect in the file or in one of the two crates,
    /// never a refusal code.
    Inconsistent { snapshot: String, detail: String },
}

impl ArchiveError {
    /// The registered refusal: the relayed 506 or 902. The other variants are outcomes or defects, not codes.
    pub fn to_refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        match self {
            Self::Load(error) => error.to_refusal(),
            Self::NotInstalled { installed } => Err(RefusalAdapterError::Unregistered {
                kind: "archive_not_installed",
                what: format!(
                    "the WK0 archive register is a WK0 registry; installed is {installed:?}"
                ),
            }),
            Self::Inconsistent { snapshot, detail } => Err(RefusalAdapterError::Unregistered {
                kind: "archive_decode_defect",
                what: format!("{snapshot}: {detail}"),
            }),
        }
    }
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(error) => write!(f, "{error}"),
            Self::NotInstalled { installed } => {
                write!(
                    f,
                    "the WK0 archive register is not installed at {installed:?}"
                )
            }
            Self::Inconsistent { snapshot, detail } => write!(
                f,
                "{snapshot}: forl-registry admitted a row forl-src cannot type: {detail}"
            ),
        }
    }
}

impl std::error::Error for ArchiveError {}

/// `YYYY-MM-DDTHH:MM:SSZ` as signed ns since the UTC epoch. A leap second (`:60`, which the registry admits) counts as
/// the next minute's `:00`, as POSIX time does. `None` for another shape, an impossible date or time (30 February;
/// 24:00), or an instant outside `i64` ns (before 1677 or after 2262).
pub fn parse_utc_instant(text: &str) -> Option<UtcInstant> {
    let b = text.as_bytes();
    let shape = b.len() == 20
        && b.iter().enumerate().all(|(i, &c)| match i {
            4 | 7 => c == b'-',
            10 => c == b'T',
            13 | 16 => c == b':',
            19 => c == b'Z',
            _ => c.is_ascii_digit(),
        });
    if !shape {
        return None;
    }
    let field = |from: usize, to: usize| -> i64 {
        b[from..to]
            .iter()
            .fold(0, |n, &c| n * 10 + i64::from(c - b'0'))
    };
    let (year, month, day) = (field(0, 4), field(5, 7), field(8, 10));
    let (hour, minute, second) = (field(11, 13), field(14, 16), field(17, 19));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if !(1..=month_days).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    // Days from 1970-01-01 in the proleptic Gregorian calendar (H. Hinnant's days_from_civil).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let year_of_era = y - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    let seconds = days * 86_400 + hour * 3_600 + minute * 60 + second;
    seconds.checked_mul(1_000_000_000).map(UtcInstant)
}

fn inconsistent(snapshot: &str, detail: impl Into<String>) -> ArchiveError {
    ArchiveError::Inconsistent {
        snapshot: snapshot.to_owned(),
        detail: detail.into(),
    }
}

fn part_status(part: &Part) -> PartStatus {
    match part.status {
        RowPartStatus::Captured => PartStatus::Captured,
        RowPartStatus::Partial => PartStatus::Partial {
            missing: part.missing.clone(),
        },
        RowPartStatus::SourceGone => PartStatus::SourceGone {
            missing: part.missing.clone(),
            mirror: part.mirror.clone(),
        },
    }
}

fn decode(row: Snapshot, stores: &BTreeMap<&str, &Store>) -> Result<ArchiveSnapshot, ArchiveError> {
    // Exhaustive, so a field BD-002 adds to the schema fails to compile here instead of being dropped.
    let Snapshot {
        snapshot_id,
        source_ids,
        url,
        retrieved_utc,
        status,
        missing,
        last_seen,
        mirror,
        index_snapshot,
        index_count,
        file_count,
        byte_total,
        manifest,
        terms_url,
        terms_snapshot,
        rights_link,
        intake,
        stores: store_ids,
        budget,
        tools,
        parts,
        files,
        capture,
    } = row;
    let id = &snapshot_id;
    let typed_id = ArchiveSnapshotId::parse(id)
        .ok_or_else(|| inconsistent(id, "the snapshot id is not one of WK0-01..WK0-10"))?;
    let source_ids = source_ids
        .iter()
        .map(|s| {
            if s.starts_with("local:") {
                return Ok(ArchiveSource::LocalManifest(s.clone()));
            }
            let qualified = if s.starts_with("SRC:") {
                s.clone()
            } else {
                format!("SRC:{s}")
            };
            SourceId::parse(&qualified)
                .map(ArchiveSource::Source)
                .map_err(|e| inconsistent(id, format!("source {s:?}: {e}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let retrieved = parse_utc_instant(&retrieved_utc).ok_or_else(|| {
        inconsistent(
            id,
            format!("retrieved_utc {retrieved_utc:?} is outside i64 ns since the epoch"),
        )
    })?;
    let stores = store_ids
        .iter()
        .map(|s| {
            let store = stores.get(s.as_str()).ok_or_else(|| {
                inconsistent(id, format!("store {s:?} is not in the designation"))
            })?;
            Ok(locator(store))
        })
        .collect::<Result<Vec<_>, ArchiveError>>()?;
    let status = match status {
        RowSnapshotStatus::Captured => SnapshotStatus::Captured,
        RowSnapshotStatus::Partial { missing } => SnapshotStatus::Partial { missing },
        // The one part's mirror stays on the part; the row's status repeats the row's own fields.
        RowSnapshotStatus::SourceGone { .. } => SnapshotStatus::SourceGone {
            last_seen: last_seen.clone(),
            mirror: mirror.clone(),
        },
    };
    let parts = parts
        .into_iter()
        .map(|p| ArchivePart {
            status: part_status(&p),
            part: p.part,
            manifest: p.manifest,
            terms_snapshot: p.terms_snapshot,
            capture: p.capture,
        })
        .collect();
    let files = files
        .into_iter()
        .map(|f: FileEntry| ArchivedFile {
            path: f.path,
            byte_len: f.byte_len,
            blake3: f.blake3,
            part: f.part,
        })
        .collect();
    Ok(ArchiveSnapshot {
        snapshot_id: typed_id,
        source_ids,
        url,
        retrieved_utc: retrieved,
        files,
        parts,
        manifest,
        terms_snapshot,
        stores,
        status,
        missing,
        last_seen,
        mirror,
        index_snapshot,
        index_count,
        file_count,
        byte_total,
        terms_url,
        rights_link,
        intake,
        budget,
        tools,
        capture,
    })
}

fn locator(store: &Store) -> StoreLocator {
    StoreLocator {
        store_id: store.store_id.clone(),
        locator: store.locator.clone(),
        device_id: store.device_id.clone(),
        media: store.media.clone(),
        offsite: store.offsite,
        owner_role: store.owner_role.clone(),
        sentinel_blake3: store.sentinel_blake3.clone(),
    }
}

/// The WK0 archive register: the designation (OPEN-DATA-03, intake, stores) and one [`ArchiveSnapshot`] per WK0 #.
#[derive(Clone, Debug, PartialEq)]
pub struct ArchiveRegister {
    content: Digest32,
    open_data_03: OpenData03,
    intake: String,
    stores: Vec<StoreLocator>,
    snapshots: BTreeMap<ArchiveSnapshotId, ArchiveSnapshot>,
}

impl ArchiveRegister {
    /// Load `<registries>/archive_snapshots.toml` through forl-store at the installed phase.
    pub fn load(registries: &Path, installed: Milestone) -> Result<Self, ArchiveError> {
        match load_registry::<ArchiveSnapshots>(registries, installed)
            .map_err(ArchiveError::Load)?
        {
            RegistryLoad::Loaded(loaded) => Self::from_rows(loaded.rows, loaded.content),
            RegistryLoad::NotInstalled { installed, .. } => {
                Err(ArchiveError::NotInstalled { installed })
            }
        }
    }

    /// Type rows forl-registry has already parsed; `content` is the digest of the bytes they came from.
    pub fn from_rows(rows: ArchiveSnapshotsRows, content: Digest32) -> Result<Self, ArchiveError> {
        let ArchiveSnapshotsRows {
            designation,
            snapshots: rows,
        } = rows;
        let by_id: BTreeMap<&str, &Store> = designation
            .stores
            .iter()
            .map(|s| (s.store_id.as_str(), s))
            .collect();
        let mut snapshots = BTreeMap::new();
        for row in rows.into_values() {
            let snapshot = decode(row, &by_id)?;
            snapshots.insert(snapshot.snapshot_id.clone(), snapshot);
        }
        let stores = designation.stores.iter().map(locator).collect();
        Ok(Self {
            content,
            open_data_03: designation.open_data_03,
            intake: designation.intake,
            stores,
            snapshots,
        })
    }

    /// The capture of `id`, if the register has one.
    pub fn snapshot(&self, id: &ArchiveSnapshotId) -> Option<&ArchiveSnapshot> {
        self.snapshots.get(id)
    }

    /// Captures in WK0 order.
    pub fn iter(&self) -> impl Iterator<Item = &ArchiveSnapshot> {
        self.snapshots.values()
    }

    pub fn len(&self) -> usize {
        self.snapshots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.snapshots.is_empty()
    }

    /// BLAKE3 of the bytes the register was parsed from.
    pub fn content(&self) -> Digest32 {
        self.content
    }

    /// The OPEN-DATA-03 decision record: its status, decide-by date and ADR.
    pub fn open_data_03(&self) -> &OpenData03 {
        &self.open_data_03
    }

    /// Where captures land before they are copied to the durable stores.
    pub fn intake(&self) -> &str {
        &self.intake
    }

    /// The designated durable stores.
    pub fn stores(&self) -> &[StoreLocator] {
        &self.stores
    }

    /// INV-DATA-06 for the captures: every archived R5 source has a catalogue row, else 508 `UncataloguedSource`
    /// naming the first one found in WK0 and row order.
    pub fn check_catalogued(&self, catalog: &SourceCatalog) -> Result<(), RightsRefusal> {
        for snapshot in self.iter() {
            for source in snapshot.sources() {
                catalog.row(source)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_instants_are_epoch_nanoseconds() {
        let ns = |t: &str| parse_utc_instant(t).map(|u| u.0);
        assert_eq!(ns("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(ns("1969-12-31T23:59:59Z"), Some(-1_000_000_000));
        assert_eq!(ns("2000-02-29T12:00:00Z"), Some(951_825_600_000_000_000));
        assert_eq!(ns("2026-12-01T17:09:02Z"), Some(1_796_144_942_000_000_000));
    }

    #[test]
    fn impossible_or_misshapen_instants_are_none() {
        for t in [
            "2026-02-29T00:00:00Z",
            "2100-02-29T00:00:00Z",
            "2026-02-30T00:00:00Z",
            "2026-04-31T00:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-00-01T00:00:00Z",
            "2026-01-00T00:00:00Z",
            "2026-01-01T24:00:00Z",
            "2026-01-01T00:60:00Z",
            "2026-12-31T23:59:61Z",
            "2026-01-01T00:00:00",
            "2026-01-01 00:00:00Z",
            "2026-01-01T00:00:00+00:00",
            "+026-01-01T00:00:00Z",
            "1600-01-01T00:00:00Z",
            "2300-01-01T00:00:00Z",
        ] {
            assert_eq!(parse_utc_instant(t), None, "{t}");
        }
        assert!(parse_utc_instant("2024-02-29T00:00:00Z").is_some());
        assert_eq!(
            parse_utc_instant("2016-12-31T23:59:60Z"),
            parse_utc_instant("2017-01-01T00:00:00Z")
        );
    }

    #[test]
    fn snapshot_ids_run_from_wk0_01_to_wk0_10() {
        for ok in ["WK0-01", "WK0-05", "WK0-10"] {
            assert_eq!(
                ArchiveSnapshotId::parse(ok).map(|i| i.0),
                Some(ok.to_owned())
            );
        }
        for bad in [
            "WK0-00", "WK0-11", "WK0-1", "WK0-001", "WK1-01", "wk0-01", "WK0-+1", "",
        ] {
            assert_eq!(ArchiveSnapshotId::parse(bad), None, "{bad}");
        }
    }
}
