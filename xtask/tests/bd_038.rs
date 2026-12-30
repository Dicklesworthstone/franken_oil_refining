//! BD-038 tests: `xtask archive verify`, the second-machine re-hash of the WK0 archive (plan §49.7; G-DATA-SNAP-00
//! arm 00b). Run: `cargo test -p xtask --test bd_038`.
//!
//! - The fixtures under `tests/fixtures/bd_038/` are made by its `make_fixtures.py`: two content-addressed stores
//!   with real bytes for ten Captured rows, a store with one flipped byte, a store missing one object, and planted
//!   registries (an edited file list, nine rows, a file substituted for a gone source), plus a register with a
//!   quarantine row and part and two stores holding those under `quarantine/` (BD-289's subtree), and a register
//!   that names no store. They are never modified here.
//! - The re-hash is tested through the library with the fixture stores mounted, because both fixture stores live on
//!   one filesystem, which the designation check rightly refuses (two stores on one device are one store). The CLI
//!   tests run the real binary for that refusal and for the job-input and same-machine refusals.

use forl_src::ArchiveRegister;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use xtask::archive_verify as av;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fx(rel: &str) -> PathBuf {
    repo().join("tests/fixtures/bd_038").join(rel)
}

fn register(dir: &Path) -> ArchiveRegister {
    let installed = forl_store::installed_phase(dir).expect("the milestones file");
    ArchiveRegister::load(dir, installed).expect("the archive register loads")
}

fn mounts(a: &str, b: &str) -> BTreeMap<String, PathBuf> {
    [
        ("S-A".to_string(), fx(&format!("stores/{a}"))),
        ("S-B".to_string(), fx(&format!("stores/{b}"))),
    ]
    .into()
}

fn verify_all(reg: &ArchiveRegister, m: &BTreeMap<String, PathBuf>) -> Vec<av::SnapshotResult> {
    let mut snaps: Vec<_> = reg.iter().collect();
    snaps.sort_by(|a, b| a.snapshot_id.as_str().cmp(b.snapshot_id.as_str()));
    snaps.iter().map(|s| av::verify_snapshot(s, m)).collect()
}

fn result<'a>(rs: &'a [av::SnapshotResult], id: &str) -> &'a av::SnapshotResult {
    rs.iter().find(|r| r.snapshot_id == id).expect(id)
}

/// The Rust canonical form is the capture tool's: every committed manifest of the live archive, union and per part,
/// recomputes from its committed file list.
#[test]
fn the_canonical_form_reproduces_every_live_manifest() {
    let reg = register(&repo().join("registries"));
    assert!(reg.len() >= 9, "{} live rows", reg.len());
    let mut parts = 0;
    for s in reg.iter() {
        let entries: Vec<_> = s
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
        assert_eq!(
            av::manifest_digest(&entries),
            s.manifest,
            "{}",
            s.snapshot_id.as_str()
        );
        for p in &s.parts {
            let of: Vec<_> = entries.iter().filter(|e| e.2 == p.part).cloned().collect();
            assert_eq!(
                av::manifest_digest(&of),
                p.manifest,
                "{} {}",
                s.snapshot_id.as_str(),
                p.part
            );
            parts += 1;
        }
    }
    assert!(parts >= 70, "{parts} parts");
}

#[test]
fn honest_copies_pass_with_the_two_counts_kept_apart() {
    let reg = register(&fx("registries"));
    let rs = verify_all(&reg, &mounts("a", "b"));
    for r in &rs {
        assert!(
            r.passes && r.archived,
            "{}: {:?}",
            r.snapshot_id,
            r.problems
        );
        assert_eq!(r.stores.len(), 2);
        assert!(
            r.stores
                .iter()
                .all(|s| s.manifests_checked && s.manifest_mismatch.is_empty())
        );
    }
    let t = av::totals(&rs);
    assert_eq!(
        (
            t.accounted_for,
            t.archived,
            t.source_gone,
            t.passing,
            t.exit
        ),
        (10, 10, 0, 10, 0)
    );
    assert_eq!(t.archived_bytes, rs.iter().map(|r| r.bytes).sum::<u64>());
    assert!(t.archived_bytes > 0);
}

/// The liveness case: a flipped byte in copy B is found and named (snapshot, store, path), as the registered 505.
#[test]
fn a_flipped_byte_in_copy_b_is_found_and_named() {
    let reg = register(&fx("registries"));
    let rs = verify_all(&reg, &mounts("a", "b_flipped"));
    let r = result(&rs, "WK0-03");
    assert!(!r.passes && !r.archived);
    let b = r.stores.iter().find(|s| s.store_id == "S-B").unwrap();
    assert_eq!(b.mismatched, ["example.invalid/wk0-03/f0.bin"]);
    assert_eq!(b.manifest_mismatch, ["EPA-15", "union"]);
    let a = r.stores.iter().find(|s| s.store_id == "S-A").unwrap();
    assert!(a.mismatched.is_empty() && a.manifest_mismatch.is_empty());
    let p = &r.problems[0];
    assert_eq!(p.code, 505);
    for needle in ["WK0-03", "S-B", "example.invalid/wk0-03/f0.bin"] {
        assert!(p.detail.contains(needle), "{}", p.detail);
    }
    let j = p.to_json();
    assert_eq!(j["code"], 505, "{j}");
    assert_eq!(j["key"], "digest_mismatch", "{j}");
    assert_eq!(j["raised_by"], "xtask", "{j}");
    assert_eq!(j["exit"], 8, "{j}");
    assert_eq!(rs.iter().filter(|r| r.passes).count(), 9);
    assert_eq!(av::totals(&rs).exit, 8);
}

/// A missing object is the registered 506 naming store and path; an unreadable copy outranks a mismatch (5 over 8).
#[test]
fn a_missing_object_is_506_and_outranks_a_mismatch() {
    let reg = register(&fx("registries"));
    let rs = verify_all(&reg, &mounts("a_missing", "b_flipped"));
    let r = result(&rs, "WK0-07");
    let a = r.stores.iter().find(|s| s.store_id == "S-A").unwrap();
    assert_eq!(a.missing, ["example.invalid/wk0-07/f1.bin"]);
    assert!(
        !a.manifests_checked,
        "a store missing a file cannot recompute its manifests"
    );
    let p = r.problems.iter().find(|p| p.code == 506).unwrap();
    assert!(
        p.detail.contains("S-A") && p.detail.contains("wk0-07/f1.bin"),
        "{}",
        p.detail
    );
    let j = p.to_json();
    assert_eq!(
        (
            j["code"].as_u64(),
            j["raised_by"].as_str(),
            j["exit"].as_u64()
        ),
        (Some(506), Some("xtask"), Some(5))
    );
    assert_eq!(av::totals(&rs).exit, 5);
}

/// A file list edited after capture no longer hashes to its committed manifests, and the store's bytes disagree too.
#[test]
fn an_edited_file_list_is_refused_as_505() {
    let reg = register(&fx("registries_tampered"));
    let rs = verify_all(&reg, &mounts("a", "b"));
    let r = result(&rs, "WK0-05");
    assert!(!r.passes);
    assert!(
        r.problems
            .iter()
            .any(|p| p.code == 505 && p.detail.contains("committed file list does not hash")),
        "{:?}",
        r.problems
    );
    assert!(
        r.stores
            .iter()
            .all(|s| s.mismatched == ["example.invalid/wk0-05/f1.bin"])
    );
    assert_eq!(rs.iter().filter(|r| r.passes).count(), 9);
}

/// Nine rows are nine accounted for, and the run does not pass: exit 0 needs all ten.
#[test]
fn nine_rows_are_accounted_nine_of_ten_and_do_not_pass() {
    let reg = register(&fx("registries_nine"));
    let rs = verify_all(&reg, &mounts("a", "b"));
    assert!(rs.iter().all(|r| r.passes));
    let t = av::totals(&rs);
    assert_eq!((t.accounted_for, t.archived, t.exit), (9, 9, 5));
}

/// A file put in a gone source's place, with no captured mirror, is refused when the row is decoded (forl-registry's
/// 902), before any re-hash.
#[test]
fn a_file_substituted_for_a_gone_source_is_refused_at_decode() {
    let dir = fx("registries_source_gone_substitute");
    let installed = forl_store::installed_phase(&dir).unwrap();
    let e = ArchiveRegister::load(&dir, installed).expect_err("refused");
    assert!(
        e.to_string().contains("archive/source-gone-substitute"),
        "{e}"
    );
    let r = e.to_refusal().expect("a registered refusal");
    assert_eq!(r.code().value(), 902);
    assert_eq!(r.subcase(), Some("registry_load_rejected"));
}

/// Scratch matching compares both sides canonically. A root given through a symlink covers a store under its target,
/// and a store given through a symlink lies under the real root. rch's ts1 reaches its checkouts through a symlink;
/// there the designation test's scratch case missed, because only the store side was canonicalized.
#[cfg(unix)]
#[test]
fn scratch_matching_sees_through_symlinks() {
    let w = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd_038_scratch_symlink_{}", std::process::id()));
    let root = w.join("scratch");
    std::fs::create_dir_all(root.join("store")).expect("the scratch dir");
    std::fs::create_dir_all(w.join("elsewhere")).expect("the other dir");
    let link = w.join("scratch_link");
    if std::fs::symlink_metadata(&link).is_err() {
        std::os::unix::fs::symlink(&root, &link).expect("the symlink");
    }
    assert_eq!(
        av::scratch_hits(&root.join("store"), std::slice::from_ref(&link)),
        vec![link.clone()]
    );
    assert_eq!(
        av::scratch_hits(&link.join("store"), std::slice::from_ref(&root)),
        vec![root.clone()]
    );
    assert!(av::scratch_hits(&w.join("elsewhere"), &[link, root]).is_empty());
}

/// BD-002's designation predicate: two stores on one filesystem are one store; scratch is refused; the live register
/// has no counted store yet.
#[test]
fn the_designation_refuses_one_filesystem_scratch_and_too_few_stores() {
    let reg = register(&fx("registries"));
    let (report, problems) = av::check_designation(&reg, &mounts("a", "b"), &[]);
    assert_eq!(report.len(), 2);
    assert!(report.iter().all(|s| s["reachable"] == true));
    assert!(
        problems
            .iter()
            .any(|p| p.subcase == Some("store_designation_insufficient")
                && p.detail.contains("one filesystem")),
        "{problems:?}"
    );
    let (_, problems) = av::check_designation(&reg, &mounts("a", "b"), &[fx("stores")]);
    assert!(
        problems
            .iter()
            .any(|p| p.subcase == Some("scratch_store_designated") && p.detail.contains("S-A")),
        "{problems:?}"
    );
    let none = register(&fx("undesignated/registries"));
    let (_, problems) = av::check_designation(&none, &BTreeMap::new(), &[]);
    assert!(
        problems
            .iter()
            .any(|p| p.subcase == Some("store_designation_insufficient")
                && p.detail.contains("0 counted store")),
        "{problems:?}"
    );
    let j = problems[0].to_json();
    assert_eq!(j["raised_by"], "xtask", "{j}");
}

#[test]
fn machine_identity_sources_parse_and_digest_under_their_tag() {
    assert_eq!(
        av::MachineSource::parse("macos-platform-uuid"),
        Some(av::MachineSource::PlatformUuid)
    );
    assert_eq!(
        av::MachineSource::parse("linux-machine-id"),
        Some(av::MachineSource::MachineId)
    );
    assert_eq!(
        av::MachineSource::parse("file:/etc/forl-id"),
        Some(av::MachineSource::File("/etc/forl-id".into()))
    );
    assert_eq!(av::MachineSource::parse("file:"), None);
    assert_eq!(av::MachineSource::parse("hostname"), None);
    let id = av::MachineSource::File(fx("machine-id.txt"))
        .read()
        .unwrap();
    assert_eq!(id, "forl-bd038-fixture-verifier");
    assert_ne!(
        av::machine_digest(&id),
        av::machine_digest("another machine")
    );
    assert_eq!(av::machine_digest(&id), av::machine_digest(&id));
}

/// BD-289's copy tool (`scripts/archive/forl_archive.py`, `machine_digest`) pins the same identifier to the same
/// digest, so the copy receipts and this verifier compare like with like.
#[test]
fn the_machine_digest_matches_the_copy_tools_pinned_vector() {
    assert_eq!(
        av::machine_digest("forl-bd038-fixture-verifier").to_string(),
        "ca71b7b872281dce471c771625d4de5dbade978a0bab6804767e6c756d2a82ce"
    );
}

/// The 00b receipt carries arm 00b and the registered G-DATA-SNAP-00 predicate digest (BD-086's register), so it
/// passes the GateRunRef check `xtask lint gate-ref` runs. A receipt under any other digest fails that check with 8,
/// and with no register there is no digest to carry (5). The CLI cannot reach a passing run here (the fixture stores
/// share a filesystem, which the designation refuses), so the receipt is built from the honest fixture's totals.
#[test]
fn the_00b_receipt_carries_the_registered_predicate_digest() {
    let gates = repo().join("registries/gates.toml");
    let predicate = av::registered_predicate(&gates).expect("the registered G-DATA-SNAP-00 row");
    assert_eq!(predicate.len(), 64);
    let reg = register(&fx("registries"));
    let t = av::totals(&verify_all(&reg, &mounts("a", "b")));
    assert_eq!(t.exit, 0);
    let verifier = av::machine_digest("forl-bd038-fixture-verifier");
    let copier = av::machine_digest("forl-bd038-fixture-copier");
    let (receipt, digest) = av::receipt(
        &reg,
        &t,
        verifier,
        copier,
        &predicate,
        Some("0123abc"),
        (0, 1),
    );
    assert_eq!(receipt["gate"], "G-DATA-SNAP-00");
    assert_eq!(receipt["arm"], "00b");
    assert_eq!(receipt["predicate_digest"], predicate.as_str());
    assert!(digest.starts_with("blake3:"), "{digest}");
    xtask::roster::verify_gate_run_ref(&receipt, &gates)
        .expect("the receipt passes the GateRunRef check");
    let stale = "0".repeat(64);
    let (planted, _) = av::receipt(&reg, &t, verifier, copier, &stale, Some("0123abc"), (0, 1));
    let e = xtask::roster::verify_gate_run_ref(&planted, &gates).expect_err("a stale digest fails");
    assert_eq!(e.0, 8, "{}", e.1);
    let absent = fx("no-such-gates.toml");
    assert_eq!(
        av::registered_predicate(&absent)
            .expect_err("no register")
            .0,
        5
    );
}

/// BD-289 copies a row or part marked `quarantine` into each store's owner-only `quarantine/` subtree; the verifier
/// reads those objects there, and only there.
#[test]
fn quarantine_rows_and_parts_are_read_from_the_quarantine_subtree() {
    let marked = register(&fx("registries_quarantine"));
    let rs = verify_all(&marked, &mounts("a_q", "b_q"));
    for r in &rs {
        assert!(
            r.passes && r.archived,
            "{}: {:?}",
            r.snapshot_id,
            r.problems
        );
    }
    // Marked rows against stores that hold those files outside the subtree, and unmarked rows against stores that
    // hold them only inside it: either way the objects are missing where the row says they live.
    let plain = register(&fx("registries"));
    for (reg, a, b) in [(&marked, "a", "b"), (&plain, "a_q", "b_q")] {
        let rs = verify_all(reg, &mounts(a, b));
        for id in ["WK0-08", "WK0-09"] {
            let r = result(&rs, id);
            assert!(!r.passes, "{id} against {a}, {b}");
            assert!(
                r.stores.iter().all(|s| s.missing.len() == 2),
                "{id}: {:?}",
                r.stores
            );
            assert!(
                r.problems.iter().all(|p| p.code == 506),
                "{id}: {:?}",
                r.problems
            );
        }
        assert_eq!(rs.iter().filter(|r| r.passes).count(), 8);
    }
}

fn xtask(args: &[&str]) -> (Option<i32>, Vec<Value>, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["archive", "verify"])
        .args(args)
        .output()
        .expect("the xtask binary runs");
    let lines = String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect();
    (
        o.status.code(),
        lines,
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

fn of_kind<'a>(lines: &'a [Value], kind: &str) -> Vec<&'a Value> {
    lines.iter().filter(|l| l["kind"] == kind).collect()
}

/// An undeclared machine-identity source, or no copy-machine digest, is not a 00b run: exit 2 before any read.
#[test]
fn the_cli_refuses_undeclared_job_inputs() {
    let (exit, lines, stderr) = xtask(&["--root", &repo().display().to_string()]);
    assert_eq!(exit, Some(2), "{stderr}");
    assert!(
        lines.is_empty() && stderr.contains("--machine-id-source"),
        "{stderr}"
    );
    let id = format!("file:{}", fx("machine-id.txt").display());
    let (exit, _, stderr) = xtask(&["--machine-id-source", &id]);
    assert_eq!(exit, Some(2), "{stderr}");
    assert!(stderr.contains("--copy-machine"), "{stderr}");
}

/// A run on the copy machine is 601 `same_machine_rehash` (exit 8): never a 00b receipt, and nothing is re-hashed.
#[test]
fn the_cli_refuses_a_same_machine_run() {
    let id = av::MachineSource::File(fx("machine-id.txt"))
        .read()
        .unwrap();
    let copier = format!("blake3:{}", av::machine_digest(&id));
    let (exit, lines, stderr) = xtask(&[
        "--registries",
        &fx("registries").display().to_string(),
        "--machine-id-source",
        &format!("file:{}", fx("machine-id.txt").display()),
        "--copy-machine",
        &copier,
    ]);
    assert_eq!(exit, Some(8), "{stderr}");
    let refusals = of_kind(&lines, "refusal");
    assert_eq!(refusals.len(), 1, "{lines:?}");
    assert_eq!(refusals[0]["code"], 601);
    assert_eq!(refusals[0]["subcase"], "same_machine_rehash");
    assert_eq!(refusals[0]["raised_by"], "xtask");
    assert!(of_kind(&lines, "snapshot").is_empty());
    assert_eq!(of_kind(&lines, "summary")[0]["rehashed"], false);
}

/// A failing designation stops the run before a byte is re-hashed: the fixture's two stores share this filesystem,
/// and the register of the second run names no store. The live one names two, which a build host may have mounted: a
/// test must not start on 9.3 GB.
#[test]
fn the_cli_stops_before_any_rehash_when_the_designation_fails() {
    let other = format!("blake3:{}", av::machine_digest("the copy machine"));
    let id = format!("file:{}", fx("machine-id.txt").display());
    let (exit, lines, stderr) = xtask(&[
        "--registries",
        &fx("registries").display().to_string(),
        "--machine-id-source",
        &id,
        "--copy-machine",
        &other,
        "--mount",
        &format!("S-A={}", fx("stores/a").display()),
        "--mount",
        &format!("S-B={}", fx("stores/b").display()),
    ]);
    assert_eq!(exit, Some(5), "{stderr}");
    assert_eq!(of_kind(&lines, "store").len(), 2);
    assert!(
        of_kind(&lines, "snapshot").is_empty(),
        "no re-hash after a refused designation"
    );
    assert!(
        of_kind(&lines, "refusal")
            .iter()
            .any(|r| r["subcase"] == "store_designation_insufficient"
                && r["what"]
                    .as_str()
                    .is_some_and(|w| w.contains("one filesystem"))),
        "{lines:?}"
    );
    let (exit, lines, stderr) = xtask(&[
        "--root",
        &fx("undesignated").display().to_string(),
        "--machine-id-source",
        &id,
        "--copy-machine",
        &other,
    ]);
    assert_eq!(exit, Some(5), "{stderr}");
    assert!(
        of_kind(&lines, "refusal")
            .iter()
            .any(|r| r["subcase"] == "store_designation_insufficient"
                && r["what"]
                    .as_str()
                    .is_some_and(|w| w.contains("0 counted store"))),
        "{lines:?}"
    );
}
