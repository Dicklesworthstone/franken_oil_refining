//! `xtask archive verify` (BD-038; plan §49.7, §66.3 G-DATA-SNAP-00 arm 00b): the independent re-hash of the WK0
//! archive's durable copies, run from a second machine.
//!
//! Order of a run, each step refusing before the next:
//! 1. Job inputs: the machine-identity source and the copy machine's identity digest (BD-289's copy receipt) are
//!    declared on the command line. Without either the run is not a 00b receipt (exit 2).
//! 2. The rows are read only through forl-src's decode of `registries/archive_snapshots.toml`, which relays
//!    forl-registry's 902 `registry_load_rejected` and forl-store's 506 (exit 5).
//! 3. Equal machine-identity digests are 601 `same_machine_rehash` (exit 8): never a 00b receipt.
//! 4. BD-002's store-designation predicate, on the resolved mounts: no counted store or intake on scratch (506
//!    `scratch_store_designated`); at least two stores, distinct device labels and filesystems, two media, one off-site,
//!    all operator-owned (506 `store_designation_insufficient`); a recorded store sentinel that does not re-hash (505).
//!    Any failure stops the run before a byte is re-hashed (exit 5, or 8 for the sentinel).
//! 5. Every file of every row is re-hashed in every store the row names, at `<store>/blake3/<hh>/<hex>` (the capture
//!    tool's content-addressed layout), or under `<store>/quarantine/` for a row or part marked `quarantine` (BD-289
//!    copies `tu` rows and parts into that owner-only subtree, so this run needs the rights-review principal's read
//!    path to it); then each part's sub-manifest and the row's union manifest are recomputed from
//!    the observed bytes in the capture tool's canonical form. A missing file or unreadable store is 506 (exit 5), a
//!    byte-length or digest mismatch 505 `digest_mismatch` (exit 8), each naming snapshot, store and path.
//!
//! Exit 0 only when all ten snapshots pass: `Captured` and verified in at least two counted stores (one off-site), or
//! `SourceGone` with any held mirror verified. `Partial` counts toward "accounted for", never toward "archived". The
//! report keeps the two counts apart. Hashing order is canonical (sorted ids and paths) and the run never writes into a
//! store. Only a passing second-machine run yields the 00b receipt and its link row for BD-013's record. The receipt
//! carries the registered G-DATA-SNAP-00 predicate digest (`registries/gates.toml`, BD-086) and is checked the way
//! `xtask lint gate-ref` checks a `GateRunRef` before it is written; a missing register or a failed check writes none.

use crate::roster::utc;
use forl_src::{ArchiveRegister, ArchiveSnapshot, SnapshotStatus, StoreLocator};
use forl_types::{Digest32, Refusal};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

/// The domain tag of a machine-identity digest (BD-038; BD-289 records the copy machine's under the same tag).
pub const MACHINE_TAG: &str = "forl.archive.machine.v1";
/// A store's owner-only subtree for rows and parts marked `quarantine` (`tu` terms, FE-37): BD-289's copy writes their
/// objects at `<store>/quarantine/blake3/<hh>/<hex>` (§49.3 rule 2; X2 #51).
pub const QUARANTINE_DIR: &str = "quarantine";
/// A file at a store's root whose BLAKE3 the designation may record (the capture tool's `STORE_SENTINEL`).
pub const STORE_SENTINEL: &str = ".forl-store-sentinel";
/// The ten WK0 corpora (§49.7).
pub const SNAPSHOTS: usize = 10;

/// Where the verifying machine's stable identifier comes from. Declared in the job input, never guessed (X2 #47).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MachineSource {
    /// macOS `IOPlatformUUID`, read with `ioreg`.
    PlatformUuid,
    /// Linux `/etc/machine-id`.
    MachineId,
    /// A file holding the identifier (an operator-provisioned id).
    File(PathBuf),
}

impl MachineSource {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "macos-platform-uuid" => Some(Self::PlatformUuid),
            "linux-machine-id" => Some(Self::MachineId),
            _ => text
                .strip_prefix("file:")
                .filter(|p| !p.is_empty())
                .map(|p| Self::File(PathBuf::from(p))),
        }
    }

    /// The identifier, trimmed and non-empty.
    pub fn read(&self) -> Result<String, String> {
        let raw = match self {
            Self::PlatformUuid => {
                let o = std::process::Command::new("ioreg")
                    .args(["-rd1", "-c", "IOPlatformExpertDevice"])
                    .output()
                    .map_err(|e| format!("ioreg: {e}"))?;
                let text = String::from_utf8_lossy(&o.stdout).into_owned();
                text.lines()
                    .find(|l| l.contains("\"IOPlatformUUID\""))
                    .and_then(|l| l.rsplit('"').nth(1))
                    .map(str::to_owned)
                    .ok_or("ioreg printed no IOPlatformUUID")?
            }
            Self::MachineId => std::fs::read_to_string("/etc/machine-id")
                .map_err(|e| format!("/etc/machine-id: {e}"))?,
            Self::File(p) => {
                std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?
            }
        };
        let id = raw.trim().to_owned();
        if id.is_empty() {
            return Err("the machine identifier is empty".into());
        }
        Ok(id)
    }
}

/// The identity digest of a machine identifier.
pub fn machine_digest(id: &str) -> Digest32 {
    Digest32::of(MACHINE_TAG, id.as_bytes())
}

/// The capture tool's canonical manifest: one line per file, sorted by (path, blake3),
/// `<blake3 hex>  <byte_len>  <part>  <path>\n` (`scripts/archive/forl_archive.py`, `canonical_manifest`).
pub fn canonical_manifest(entries: &[(String, u64, String, String)]) -> String {
    let mut sorted: Vec<&(String, u64, String, String)> = entries.iter().collect();
    sorted.sort_by(|a, b| (&a.3, &a.0).cmp(&(&b.3, &b.0)));
    sorted
        .iter()
        .map(|(hex, len, part, path)| format!("{hex}  {len}  {part}  {path}\n"))
        .collect()
}

/// The manifest digest of entries (hex, byte_len, part, path).
pub fn manifest_digest(entries: &[(String, u64, String, String)]) -> Digest32 {
    Digest32::of_content(canonical_manifest(entries).as_bytes())
}

/// Where a content-addressed object lives in a store.
pub fn object_path(store: &Path, hex: &str) -> PathBuf {
    store
        .join("blake3")
        .join(&hex[..2.min(hex.len())])
        .join(hex)
}

/// A registered refusal raised by this verifier, or a note when the catalogue cannot resolve it (a defect, reported).
#[derive(Clone, Debug)]
pub struct Problem {
    pub code: u16,
    pub subcase: Option<&'static str>,
    pub detail: String,
}

impl Problem {
    pub fn new(code: u16, subcase: Option<&'static str>, detail: String) -> Self {
        Self {
            code,
            subcase,
            detail,
        }
    }

    pub fn to_json(&self) -> Value {
        match Refusal::new(self.code, self.subcase, "xtask", self.detail.clone()) {
            Ok(r) => {
                json!({"kind": "refusal", "code": r.code().value(), "key": r.key(), "subcase": r.subcase(),
                             "exit": r.exit().value(), "raised_by": r.raised_by(), "what": r.what()})
            }
            Err(e) => json!({"kind": "refusal", "code": self.code, "subcase": self.subcase,
                             "what": self.detail, "catalogue_error": e.to_string()}),
        }
    }

    /// Exit: 8 for an integrity failure (505, 601), 5 otherwise.
    pub fn exit(&self) -> i32 {
        if matches!(self.code, 505 | 601) { 8 } else { 5 }
    }
}

/// The scratch roots a store or intake must not lie under: `$BIG_SCRATCH`, `$BUILD_SSD`, `$TMPDIR` and the system
/// temporary directories (DR-X1-18; the capture tool's `scratch_hits`).
pub fn scratch_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = ["BIG_SCRATCH", "BUILD_SSD", "TMPDIR"]
        .iter()
        .filter_map(std::env::var_os)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .collect();
    roots.push(std::env::temp_dir());
    for p in [
        "/tmp",
        "/private/tmp",
        "/var/folders",
        "/private/var/folders",
    ] {
        roots.push(PathBuf::from(p));
    }
    let mut out: Vec<PathBuf> = Vec::new();
    for r in roots {
        let r = std::fs::canonicalize(&r).unwrap_or(r);
        if !out.contains(&r) {
            out.push(r);
        }
    }
    out
}

fn real(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

/// The scratch roots `p` lies under, comparing both sides canonically: a root or a store reached through a symlink
/// still matches (rch's ts1 reaches its checkouts through a symlink, where a canonical store under a root given
/// as written did not).
pub fn scratch_hits(p: &Path, roots: &[PathBuf]) -> Vec<PathBuf> {
    let p = real(p);
    roots
        .iter()
        .filter(|r| p.starts_with(real(r)))
        .cloned()
        .collect()
}

/// The local path of a `file://` locator with an absolute path, else `None`.
pub fn locator_path(locator: &str) -> Option<PathBuf> {
    let rest = locator.strip_prefix("file://")?;
    let path = rest.strip_prefix("localhost").unwrap_or(rest);
    let p = PathBuf::from(path);
    (p.is_absolute() && !p.components().any(|c| c == Component::ParentDir)).then_some(p)
}

/// The mount a store is read from: the operator's `--mount STORE_ID=DIR`, else its `file://` locator.
pub fn mount_of(store: &StoreLocator, mounts: &BTreeMap<String, PathBuf>) -> Option<PathBuf> {
    mounts
        .get(&store.store_id)
        .cloned()
        .or_else(|| locator_path(&store.locator))
}

fn device_of(p: &Path) -> Option<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(p).ok().map(|m| m.dev())
    }
    #[cfg(not(unix))]
    {
        let _ = p;
        None
    }
}

/// BLAKE3 hex and byte length of a file, streamed. `Err` when it cannot be opened or read.
pub fn hash_file(p: &Path) -> Result<(String, u64), String> {
    let mut f = std::fs::File::open(p).map_err(|e| e.to_string())?;
    let mut h = blake3::Hasher::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut len = 0u64;
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        len += n as u64;
    }
    Ok((h.finalize().to_hex().to_string(), len))
}

/// BD-002's store-designation predicate (the capture tool's `check_designation`, on the decoded rows and the
/// resolved mounts). Returns the per-store report and the problems; any problem stops the run before a re-hash.
pub fn check_designation(
    reg: &ArchiveRegister,
    mounts: &BTreeMap<String, PathBuf>,
    roots: &[PathBuf],
) -> (Vec<Value>, Vec<Problem>) {
    let (scr, ins) = (
        Some("scratch_store_designated"),
        Some("store_designation_insufficient"),
    );
    let mut problems = Vec::new();
    if let Some(p) = locator_path(reg.intake()) {
        let hits = scratch_hits(&p, roots);
        if !hits.is_empty() {
            problems.push(Problem::new(
                506,
                scr,
                format!(
                    "the intake {} lies under scratch storage {hits:?}",
                    reg.intake()
                ),
            ));
        }
    }
    let stores = reg.stores();
    let mut report = Vec::new();
    let mut devices: BTreeMap<u64, Vec<&str>> = BTreeMap::new();
    for s in stores {
        let mount = mount_of(s, mounts);
        let mut e = json!({"store_id": s.store_id, "locator": s.locator, "device_id": s.device_id,
                           "media": s.media, "offsite": s.offsite, "owner_role": s.owner_role,
                           "mount_given": mounts.contains_key(&s.store_id), "reachable": false});
        match &mount {
            None => problems.push(Problem::new(
                506,
                None,
                format!(
                    "store {}: no mount: its locator {} is not a file:// path; give --mount {}=DIR",
                    s.store_id, s.locator, s.store_id
                ),
            )),
            Some(m) => {
                let hits = scratch_hits(m, roots);
                if !hits.is_empty() {
                    problems.push(Problem::new(
                        506,
                        scr,
                        format!(
                            "store {} ({}) lies under scratch storage {hits:?}",
                            s.store_id,
                            m.display()
                        ),
                    ));
                }
                if m.is_dir() {
                    e["reachable"] = json!(true);
                    if let Some(d) = device_of(m) {
                        devices.entry(d).or_default().push(&s.store_id);
                    }
                    if let Some(want) = &s.sentinel_blake3 {
                        let want = want.trim_start_matches("blake3:");
                        let got = hash_file(&m.join(STORE_SENTINEL)).ok().map(|(h, _)| h);
                        let state = match &got {
                            Some(h) if h == want => "match",
                            Some(_) => "mismatch",
                            None => "missing",
                        };
                        e["sentinel"] = json!(state);
                        if state != "match" {
                            problems.push(Problem::new(
                                505,
                                None,
                                format!(
                                    "store {}: {STORE_SENTINEL} is {state}; {} is not the designated device",
                                    s.store_id,
                                    m.display()
                                ),
                            ));
                        }
                    }
                } else {
                    problems.push(Problem::new(
                        506,
                        None,
                        format!(
                            "store {}: {} is not a readable directory",
                            s.store_id,
                            m.display()
                        ),
                    ));
                }
            }
        }
        report.push(e);
    }
    if stores.len() < 2 {
        problems.push(Problem::new(
            506,
            ins,
            format!(
                "{} counted store(s) designated; at least two independent stores are needed (OPEN-DATA-03 or its default)",
                stores.len()
            ),
        ));
    } else {
        let labels: BTreeSet<&str> = stores.iter().map(|s| s.device_id.trim()).collect();
        if labels.len() < stores.len() {
            problems.push(Problem::new(
                506,
                ins,
                "two counted stores name the same device_id; each must be its own device".into(),
            ));
        }
        let media: BTreeSet<String> = stores
            .iter()
            .map(|s| s.media.trim().to_lowercase())
            .collect();
        if media.len() < 2 {
            problems.push(Problem::new(
                506,
                ins,
                "every counted store is on one medium; two media are needed".into(),
            ));
        }
        if !stores.iter().any(|s| s.offsite) {
            problems.push(Problem::new(
                506,
                ins,
                "no counted store is off-site".into(),
            ));
        }
        let others: Vec<&str> = stores
            .iter()
            .filter(|s| s.owner_role.trim() != "operator")
            .map(|s| s.store_id.as_str())
            .collect();
        if !others.is_empty() {
            problems.push(Problem::new(
                506,
                ins,
                format!("not operator-owned: {}", others.join(", ")),
            ));
        }
        for same in devices.values().filter(|v| v.len() > 1) {
            problems.push(Problem::new(
                506,
                ins,
                format!(
                    "stores {} are mounted on one filesystem here, so they share a device whatever their labels say",
                    same.join(", ")
                ),
            ));
        }
    }
    (report, problems)
}

/// One snapshot's result in one store.
#[derive(Clone, Debug, Default)]
pub struct StoreResult {
    pub store_id: String,
    pub files_ok: usize,
    pub missing: Vec<String>,
    pub mismatched: Vec<String>,
    /// Parts whose sub-manifest, recomputed from the bytes in this store, differs from the committed one.
    pub manifest_mismatch: Vec<String>,
    /// `false` when a file is missing, so the manifests could not be recomputed from this store's bytes.
    pub manifests_checked: bool,
}

/// One snapshot's verdict across its stores.
#[derive(Clone, Debug)]
pub struct SnapshotResult {
    pub snapshot_id: String,
    pub status: &'static str,
    pub stores: Vec<StoreResult>,
    pub bytes: u64,
    pub problems: Vec<Problem>,
    /// Captured, or SourceGone with any held mirror, verified in every store the row names.
    pub passes: bool,
    /// Counted in "archived": a `Captured` row that passes.
    pub archived: bool,
}

fn status_name(s: &SnapshotStatus) -> &'static str {
    match s {
        SnapshotStatus::Captured => "Captured",
        SnapshotStatus::Partial { .. } => "Partial",
        SnapshotStatus::SourceGone { .. } => "SourceGone",
    }
}

/// A row or part the capture marked `quarantine = true`.
fn quarantined(capture: &BTreeMap<String, forl_registry::toml::Value>) -> bool {
    matches!(
        capture.get("quarantine"),
        Some(forl_registry::toml::Value::Boolean(true))
    )
}

/// Re-hash one snapshot in every store it names (resolved through `mounts`).
pub fn verify_snapshot(
    snap: &ArchiveSnapshot,
    mounts: &BTreeMap<String, PathBuf>,
) -> SnapshotResult {
    let id = snap.snapshot_id.as_str().to_owned();
    let mut problems = Vec::new();
    let committed: Vec<(String, u64, String, String)> = snap
        .files
        .iter()
        .map(|f| {
            (
                f.blake3.to_string(),
                f.byte_len,
                f.part.clone(),
                f.path.clone(),
            )
        })
        .collect();
    // The committed list must itself agree with the committed digests, or the row was edited after capture.
    if manifest_digest(&committed) != snap.manifest {
        problems.push(Problem::new(
            505,
            None,
            format!("{id}: the committed file list does not hash to the row's union manifest"),
        ));
    }
    for p in &snap.parts {
        let of_part: Vec<_> = committed
            .iter()
            .filter(|e| e.2 == p.part)
            .cloned()
            .collect();
        if manifest_digest(&of_part) != p.manifest {
            problems.push(Problem::new(
                505,
                None,
                format!(
                    "{id} part {}: the committed file list does not hash to the part's manifest",
                    p.part
                ),
            ));
        }
    }
    let offsite = snap.stores.iter().any(|s| s.offsite);
    if snap.stores.len() < 2 || !offsite {
        problems.push(Problem::new(
            506,
            Some("store_designation_insufficient"),
            format!(
                "{id}: the row names {} counted store(s){}; 00b needs at least two, one off-site",
                snap.stores.len(),
                if offsite { "" } else { ", none off-site" }
            ),
        ));
    }
    let row_quarantined = quarantined(&snap.capture);
    let quarantined_parts: BTreeSet<&str> = snap
        .parts
        .iter()
        .filter(|p| quarantined(&p.capture))
        .map(|p| p.part.as_str())
        .collect();
    let mut stores = Vec::new();
    let mut ordered: Vec<&StoreLocator> = snap.stores.iter().collect();
    ordered.sort_by(|a, b| a.store_id.cmp(&b.store_id));
    for s in ordered {
        let mut r = StoreResult {
            store_id: s.store_id.clone(),
            ..Default::default()
        };
        let Some(root) = mount_of(s, mounts).filter(|m| m.is_dir()) else {
            problems.push(Problem::new(
                506,
                None,
                format!("{id}: store {} is not mounted or not readable", s.store_id),
            ));
            stores.push(r);
            continue;
        };
        let mut observed = Vec::new();
        let mut files: Vec<_> = snap.files.iter().collect();
        files.sort_by(|a, b| (&a.path, a.blake3.to_string()).cmp(&(&b.path, b.blake3.to_string())));
        for f in files {
            let hex = f.blake3.to_string();
            let at = if row_quarantined || quarantined_parts.contains(f.part.as_str()) {
                object_path(&root.join(QUARANTINE_DIR), &hex)
            } else {
                object_path(&root, &hex)
            };
            match hash_file(&at) {
                Err(e) => {
                    r.missing.push(f.path.clone());
                    problems.push(Problem::new(
                        506,
                        None,
                        format!(
                            "{id}: store {}: {} ({}) missing or unreadable: {e}",
                            s.store_id,
                            f.path,
                            at.display()
                        ),
                    ));
                }
                Ok((got, len)) => {
                    if got != hex || len != f.byte_len {
                        r.mismatched.push(f.path.clone());
                        problems.push(Problem::new(
                            505,
                            None,
                            format!(
                                "{id}: store {}: {}: expected {hex} ({} bytes), re-hashed {got} ({len} bytes)",
                                s.store_id, f.path, f.byte_len
                            ),
                        ));
                    } else {
                        r.files_ok += 1;
                    }
                    observed.push((got, len, f.part.clone(), f.path.clone()));
                }
            }
        }
        if r.missing.is_empty() {
            r.manifests_checked = true;
            for p in &snap.parts {
                let of_part: Vec<_> = observed.iter().filter(|e| e.2 == p.part).cloned().collect();
                if manifest_digest(&of_part) != p.manifest {
                    r.manifest_mismatch.push(p.part.clone());
                }
            }
            if manifest_digest(&observed) != snap.manifest {
                r.manifest_mismatch.push("union".into());
            }
        }
        stores.push(r);
    }
    let clean = problems.is_empty();
    let (passes, archived) = match &snap.status {
        SnapshotStatus::Captured => (clean, clean),
        SnapshotStatus::SourceGone { .. } => (clean, false),
        SnapshotStatus::Partial { .. } => (false, false),
    };
    SnapshotResult {
        snapshot_id: id,
        status: status_name(&snap.status),
        stores,
        bytes: snap.files.iter().map(|f| f.byte_len).sum(),
        problems,
        passes,
        archived,
    }
}

impl SnapshotResult {
    pub fn to_json(&self) -> Value {
        json!({"kind": "snapshot", "snapshot_id": self.snapshot_id, "status": self.status, "bytes": self.bytes,
               "passes": self.passes, "archived": self.archived,
               "stores": self.stores.iter().map(|s| json!({"store_id": s.store_id, "files_ok": s.files_ok,
                   "missing": s.missing, "mismatched": s.mismatched, "manifests_checked": s.manifests_checked,
                   "manifest_mismatch": s.manifest_mismatch})).collect::<Vec<_>>()})
    }
}

/// The two counts the gate keeps apart, and the run's exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Totals {
    pub accounted_for: usize,
    pub archived: usize,
    pub archived_bytes: u64,
    pub source_gone: usize,
    pub passing: usize,
    pub exit: i32,
}

/// Totals over the snapshot results: exit 5 if any 506 or an incomplete set, else 8 if any 505, else 0 when all ten
/// pass.
pub fn totals(results: &[SnapshotResult]) -> Totals {
    let problems: Vec<&Problem> = results.iter().flat_map(|r| &r.problems).collect();
    let all_pass = results.len() == SNAPSHOTS && results.iter().all(|r| r.passes);
    let exit = if problems.iter().any(|p| p.exit() == 5) {
        5
    } else if problems.iter().any(|p| p.exit() == 8) {
        8
    } else if all_pass {
        0
    } else {
        5
    };
    Totals {
        accounted_for: results.len(),
        archived: results.iter().filter(|r| r.archived).count(),
        archived_bytes: results.iter().filter(|r| r.archived).map(|r| r.bytes).sum(),
        source_gone: results.iter().filter(|r| r.status == "SourceGone").count(),
        passing: results.iter().filter(|r| r.passes).count(),
        exit,
    }
}

/// The gate and arm a 00b receipt is filed under (§66.3; BD-013's record links it).
pub const GATE: &str = "G-DATA-SNAP-00";
pub const ARM: &str = "00b";

/// The predicate digest of the registered G-DATA-SNAP-00 row in `gates` (BD-086's `registries/gates.toml`), which a
/// 00b receipt must carry. Without the register no receipt can be checked, so none is written (exit 5).
pub fn registered_predicate(gates: &Path) -> Result<String, (i32, String)> {
    crate::roster::registered_predicate_digest(gates, GATE)?.ok_or((
        5,
        format!(
            "{} does not exist; a 00b receipt carries the registered {GATE} predicate digest (BD-086)",
            gates.display()
        ),
    ))
}

/// The 00b receipt (a `GateRunRef`, §66.1) for a passing second-machine run, and its digest. `predicate_digest` is
/// the registered row's ([`registered_predicate`]); `window` is the run's start and finish (Unix seconds).
pub fn receipt(
    reg: &ArchiveRegister,
    t: &Totals,
    verifier: Digest32,
    copier: Digest32,
    predicate_digest: &str,
    revision: Option<&str>,
    window: (u64, u64),
) -> (Value, String) {
    let (started, finished) = window;
    let r = json!({
        "gate": GATE, "arm": ARM, "predicate_digest": predicate_digest,
        "scope": format!("WK0 archive: {} snapshots", t.accounted_for),
        "configuration": {"tool": "xtask archive verify", "machine_tag": MACHINE_TAG,
                          "stores": reg.stores().iter().map(|s| s.store_id.clone()).collect::<Vec<_>>()},
        "inputs": {"registries/archive_snapshots.toml": format!("blake3:{}", reg.content())},
        "window": {"started_utc": utc(started), "finished_utc": utc(finished)},
        "revision": revision,
        "verified_by": format!("blake3:{verifier}"), "copied_by": format!("blake3:{copier}"),
        "environment": {"host": format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS)},
        "accounted_for": t.accounted_for, "archived": t.archived, "archived_bytes": t.archived_bytes,
        "source_gone": t.source_gone,
    });
    let digest = format!("blake3:{}", blake3::hash(r.to_string().as_bytes()).to_hex());
    (r, digest)
}
