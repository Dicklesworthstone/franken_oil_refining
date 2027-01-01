//! `registries/archive_snapshots.toml` (BD-002; §49.7; ruled P2R-R1): the WK0 archive rows, locators and digests only.
//!
//! BD-002's row rules, each a 902 `registry_load_rejected` naming file, row and lint id:
//! - one row per WK0 snapshot (`archive/duplicate-row`);
//! - every file's `part` is in `parts` (`archive/part-unlisted`), and parts are named once (`archive/duplicate-part`);
//! - the row's status follows its parts (`archive/status-disagrees`): `Captured` only when every part is; otherwise
//!   a multi-part row is `Partial { missing }` naming every part that is not `Captured`, and a one-part row takes its
//!   part's status. A `Captured` row lists nothing missing (`archive/captured-with-missing`).
//! - a `SourceGone` part with no captured mirror lists no files: nothing is put in a gone source's place
//!   (`archive/source-gone-substitute`).
//!
//! `source_ids` holds `SRC:` ids and, per §49.7, a quarantine-only sub-manifest that has no source row yet, written
//! `local:<NAME>` (WK0-02's `local:EIP-FOIA-RY2024`). A `local:` entry must also be one of the row's parts
//! (`archive/local-source-unlisted`): it names a sub-manifest, not a free-form source.
//!
//! BD-002's capture tool writes source-specific keys beside the row's core fields (its `ROW_KEYS` are an output order,
//! not an allowlist), so a row's and a part's other keys are kept, unvalidated, in their `capture` map. The core
//! fields (and the budget's `cores`, `mem_gb` and `wall_min`), the files, the designation and the stores are strict.

use crate::ids::{self, IdKind};
use crate::read::{Obj, R, document, invariant, is_iso_date, is_utc_instant};
use crate::toml::Value;
use crate::{ErrorKind, Milestone, RegistrySchema};
use forl_types::Digest32;
use std::collections::{BTreeMap, BTreeSet};

/// The archive registry's schema.
pub struct ArchiveSnapshots;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartStatus {
    Captured,
    Partial,
    SourceGone,
}

/// A row's status, derived from its parts and checked against the status the row declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SnapshotStatus {
    Captured,
    /// The parts that are not `Captured`, in file order.
    Partial {
        missing: Vec<String>,
    },
    SourceGone {
        mirror: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub part: String,
    pub status: PartStatus,
    pub manifest: Digest32,
    pub missing: Vec<String>,
    pub terms_snapshot: Digest32,
    pub mirror: Option<String>,
    pub capture: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub path: String,
    pub byte_len: u64,
    pub blake3: Digest32,
    pub part: String,
}

/// The capture's declared job budget (§72.2 rule 8). Source-specific limits beside the three core fields (WK0-06's
/// `video_byte_budget`) are kept, unvalidated, in `capture`, as the row's own extra keys are.
#[derive(Clone, Debug, PartialEq)]
pub struct Budget {
    pub cores: u32,
    pub mem_gb: f64,
    pub wall_min: f64,
    pub capture: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub snapshot_id: String,
    pub source_ids: Vec<String>,
    pub url: String,
    pub retrieved_utc: String,
    pub status: SnapshotStatus,
    pub missing: Vec<String>,
    pub last_seen: Option<String>,
    pub mirror: Option<String>,
    pub index_snapshot: Digest32,
    pub index_count: u64,
    pub file_count: u64,
    pub byte_total: u64,
    pub manifest: Digest32,
    pub terms_url: String,
    pub terms_snapshot: Digest32,
    pub rights_link: String,
    pub intake: String,
    pub stores: Vec<String>,
    pub budget: Budget,
    pub tools: BTreeMap<String, String>,
    pub parts: Vec<Part>,
    pub files: Vec<FileEntry>,
    pub capture: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Store {
    pub store_id: String,
    pub locator: String,
    pub device_id: String,
    pub media: String,
    pub offsite: bool,
    pub owner_role: String,
    pub sentinel_blake3: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenData03 {
    pub status: String,
    pub decide_by: String,
    pub adr: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Designation {
    pub open_data_03: OpenData03,
    pub intake: String,
    pub stores: Vec<Store>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArchiveSnapshotsRows {
    pub designation: Designation,
    pub snapshots: BTreeMap<String, Snapshot>,
}

const NAME: &str = "archive_snapshots";

fn text_nonblank(o: &mut Obj<'_>, k: &str) -> R<String> {
    o.text(k)
}

fn part(mut o: Obj<'_>) -> R<Part> {
    let name = o.text("part")?;
    let status = o.pick(
        "status",
        &[
            ("Captured", PartStatus::Captured),
            ("Partial", PartStatus::Partial),
            ("SourceGone", PartStatus::SourceGone),
        ],
    )?;
    let p = Part {
        part: name,
        status,
        manifest: o.digest("manifest")?,
        missing: o.strs("missing")?,
        terms_snapshot: o.digest("terms_snapshot")?,
        mirror: o.opt_str("mirror")?,
        capture: o.rest(),
    };
    if p.status == PartStatus::Captured && !p.missing.is_empty() {
        return Err(o.invariant(
            "archive/captured-with-missing",
            "missing",
            format!(
                "part {} says Captured with {} missing",
                p.part,
                p.missing.len()
            ),
        ));
    }
    o.finish()?;
    Ok(p)
}

fn file(mut o: Obj<'_>) -> R<FileEntry> {
    let hex = o.str("blake3")?;
    let blake3 = match hex.parse::<Digest32>() {
        Ok(d) if hex.len() == 64 => d,
        _ => {
            return o.fail(
                ErrorKind::BadValue,
                "blake3",
                format!("{hex:?} is not 64 lowercase hex digits"),
            );
        }
    };
    let f = FileEntry {
        path: o.text("path")?,
        byte_len: o.uint("byte_len")?,
        blake3,
        part: o.text("part")?,
    };
    o.finish()?;
    Ok(f)
}

/// The status a row's parts give it.
pub fn derive_status(parts: &[Part]) -> Option<SnapshotStatus> {
    match parts {
        [] => None,
        _ if parts.iter().all(|p| p.status == PartStatus::Captured) => {
            Some(SnapshotStatus::Captured)
        }
        [one] => Some(match one.status {
            PartStatus::SourceGone => SnapshotStatus::SourceGone {
                mirror: one.mirror.clone(),
            },
            _ => SnapshotStatus::Partial {
                missing: vec![one.part.clone()],
            },
        }),
        _ => Some(SnapshotStatus::Partial {
            missing: parts
                .iter()
                .filter(|p| p.status != PartStatus::Captured)
                .map(|p| p.part.clone())
                .collect(),
        }),
    }
}

fn snapshot(mut o: Obj<'_>) -> R<Snapshot> {
    let snapshot_id = o.id("snapshot_id", IdKind::Snapshot)?;
    o.set_row(snapshot_id.clone());
    let declared = o.pick(
        "status",
        &[
            ("Captured", PartStatus::Captured),
            ("Partial", PartStatus::Partial),
            ("SourceGone", PartStatus::SourceGone),
        ],
    )?;
    let source_ids = o.strs("source_ids")?;
    let mut local = Vec::new();
    for (i, s) in source_ids.iter().enumerate() {
        if let Some(name) = s.strip_prefix("local:") {
            let ok = name.split('-').all(|w| {
                !w.is_empty()
                    && w.bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            });
            if !ok {
                return o.fail(
                    ErrorKind::BadId,
                    &format!("source_ids[{i}]"),
                    format!("{s:?}: a local sub-manifest is local:<NAME>, NAME in [A-Z0-9-]"),
                );
            }
            local.push(s.clone());
        } else if let Err(why) = ids::check(IdKind::Source, s) {
            return o.fail(
                ErrorKind::BadId,
                &format!("source_ids[{i}]"),
                format!("{s:?}: {why}"),
            );
        }
    }
    let url = o.text("url")?;
    let retrieved_utc = o.str("retrieved_utc")?;
    if !is_utc_instant(&retrieved_utc) {
        return o.fail(
            ErrorKind::BadValue,
            "retrieved_utc",
            format!("{retrieved_utc:?} is not YYYY-MM-DDTHH:MM:SSZ between 1677 and 2262"),
        );
    }
    let missing = o.strs("missing")?;
    let mut b = o.table("budget")?;
    let budget = Budget {
        cores: b.uint("cores")?,
        mem_gb: b.float("mem_gb")?,
        wall_min: b.float("wall_min")?,
        capture: b.rest(),
    };
    b.finish()?;
    let mut parts = Vec::new();
    let mut names = BTreeSet::new();
    for po in o.tables("parts")? {
        let p = part(po)?;
        if !names.insert(p.part.clone()) {
            return Err(o.invariant(
                "archive/duplicate-part",
                "parts",
                format!("part {} is listed twice", p.part),
            ));
        }
        parts.push(p);
    }
    let mut files = Vec::new();
    for fo in o.tables("files")? {
        let f = file(fo)?;
        if !names.contains(&f.part) {
            return Err(o.invariant(
                "archive/part-unlisted",
                "files",
                format!(
                    "file {} names part {:?}, which is not in parts",
                    f.path, f.part
                ),
            ));
        }
        files.push(f);
    }
    if let Some(l) = local.iter().find(|l| !names.contains(*l)) {
        return Err(o.invariant(
            "archive/local-source-unlisted",
            "source_ids",
            format!("{l} is a local sub-manifest, so it must also be in parts"),
        ));
    }
    let Some(status) = derive_status(&parts) else {
        return Err(o.invariant("archive/no-parts", "parts", "a row lists at least one part"));
    };
    let agrees = matches!(
        (declared, &status),
        (PartStatus::Captured, SnapshotStatus::Captured)
            | (PartStatus::Partial, SnapshotStatus::Partial { .. })
            | (PartStatus::SourceGone, SnapshotStatus::SourceGone { .. })
    );
    if !agrees {
        return Err(o.invariant(
            "archive/status-disagrees",
            "status",
            format!("the row says {declared:?}; its parts make it {status:?}"),
        ));
    }
    if status == SnapshotStatus::Captured && !missing.is_empty() {
        return Err(o.invariant(
            "archive/captured-with-missing",
            "missing",
            format!("the row says Captured with {} missing", missing.len()),
        ));
    }
    // A part whose source is gone and whose mirror was not captured holds no bytes, so a file listed for it was put in
    // the gone source's place (§49.7: never substitute; BD-038's liveness case).
    let substituted = parts
        .iter()
        .filter(|p| p.status == PartStatus::SourceGone && p.mirror.is_none())
        .find_map(|p| {
            let n = files
                .iter()
                .filter(|f: &&FileEntry| f.part == p.part)
                .count();
            (n > 0).then(|| (p.part.clone(), n))
        });
    if let Some((part, n)) = substituted {
        return Err(o.invariant(
            "archive/source-gone-substitute",
            "files",
            format!(
                "part {part} is SourceGone with no captured mirror, yet the row lists {n} file(s) for it; a file is \
                 never put in a gone source's place"
            ),
        ));
    }
    let s = Snapshot {
        snapshot_id,
        source_ids,
        url,
        retrieved_utc,
        status,
        missing,
        last_seen: o.opt_str("last_seen")?,
        mirror: o.opt_str("mirror")?,
        index_snapshot: o.digest("index_snapshot")?,
        index_count: o.uint("index_count")?,
        file_count: o.uint("file_count")?,
        byte_total: o.uint("byte_total")?,
        manifest: o.digest("manifest")?,
        terms_url: text_nonblank(&mut o, "terms_url")?,
        terms_snapshot: o.digest("terms_snapshot")?,
        rights_link: text_nonblank(&mut o, "rights_link")?,
        intake: o.text("intake")?,
        stores: o.strs("stores")?,
        budget,
        tools: o.map_str("tools")?,
        parts,
        files,
        capture: o.rest(),
    };
    o.finish()?;
    Ok(s)
}

impl RegistrySchema for ArchiveSnapshots {
    const NAME: &'static str = NAME;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-002";
    type Rows = ArchiveSnapshotsRows;

    fn count(rows: &ArchiveSnapshotsRows) -> usize {
        rows.snapshots.len()
    }

    fn parse(bytes: &[u8]) -> R<ArchiveSnapshotsRows> {
        let t = document(NAME, bytes)?;
        let mut root = Obj::root(NAME, &t);
        let mut d = root.table("designation")?;
        let mut od = d.table("open_data_03")?;
        let open_data_03 = OpenData03 {
            status: od.text("status")?,
            decide_by: od.str("decide_by")?,
            adr: od.str("adr")?,
        };
        if !is_iso_date(&open_data_03.decide_by) {
            return od.fail(ErrorKind::BadValue, "decide_by", "not YYYY-MM-DD");
        }
        od.finish()?;
        let intake = d.text("intake")?;
        let mut stores = Vec::new();
        let mut ids = BTreeSet::new();
        for mut so in d.tables("stores")? {
            let store_id = so.text("store_id")?;
            so.set_row(store_id.clone());
            let s = Store {
                store_id: store_id.clone(),
                locator: so.text("locator")?,
                device_id: so.text("device_id")?,
                media: so.text("media")?,
                offsite: so.bool("offsite")?,
                owner_role: so.text("owner_role")?,
                sentinel_blake3: so.opt_str("sentinel_blake3")?,
            };
            if !ids.insert(store_id.clone()) {
                return Err(so.invariant(
                    "archive/duplicate-store",
                    "store_id",
                    "a second store with this id",
                ));
            }
            so.finish()?;
            stores.push(s);
        }
        d.finish()?;
        let designation = Designation {
            open_data_03,
            intake,
            stores,
        };
        let mut snapshots = BTreeMap::new();
        for o in root.tables("snapshot")? {
            let s = snapshot(o)?;
            if snapshots.contains_key(&s.snapshot_id) {
                return Err(invariant(
                    NAME,
                    "archive/duplicate-row",
                    &s.snapshot_id,
                    "snapshot_id",
                    "a second row for this WK0 snapshot",
                ));
            }
            snapshots.insert(s.snapshot_id.clone(), s);
        }
        root.finish()?;
        Ok(ArchiveSnapshotsRows {
            designation,
            snapshots,
        })
    }
}
