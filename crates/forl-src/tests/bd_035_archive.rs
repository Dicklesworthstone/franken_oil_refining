//! BD-035's WK0 archive types: `registries/archive_snapshots.toml` (BD-002's schema) loaded through forl-store into
//! typed `ArchiveSnapshot`s.
//!
//! The live register grows as BD-002's captures land, so its tests check rules and the plan's facts, not counts:
//! WK0 corpus 1 is the 2011 ICR, `SRC:EPA-21` and `-22`; WK0-02 carries the quarantine-only sub-manifest
//! `local:EIP-FOIA-RY2024` (§49.7); WK0-01, -02, -05 and -09 are multi-source rows (BD-013). The fixtures
//! (`tests/fixtures/bd_035/archive_*`, written by its `make_fixtures.py`) are synthetic: ten honest rows, WK0-05 with
//! a Partial part, and planted cases that each break one rule.

use forl_src::{
    ArchiveError, ArchiveRegister, ArchiveSnapshotId, ArchiveSource, PartStatus, RightsRefusal,
    SnapshotStatus, SourceCatalog,
};
use forl_store::{Milestone, installed_phase};
use forl_types::{Digest32, RefusalAdapterError, SourceId};
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn registries() -> (PathBuf, Milestone) {
    let dir = repo().join("registries");
    let installed = installed_phase(&dir).expect("milestones.toml");
    (dir, installed)
}

fn live() -> ArchiveRegister {
    let (dir, installed) = registries();
    ArchiveRegister::load(&dir, installed).unwrap_or_else(|e| panic!("{e}"))
}

fn catalogue() -> SourceCatalog {
    let (dir, installed) = registries();
    SourceCatalog::load(&dir, installed).unwrap_or_else(|e| panic!("{e}"))
}

fn fixture(case: &str) -> Result<ArchiveRegister, ArchiveError> {
    ArchiveRegister::load(
        &repo().join("tests/fixtures/bd_035").join(case),
        Milestone::Wk0,
    )
}

fn wk0(n: &str) -> ArchiveSnapshotId {
    ArchiveSnapshotId::parse(n).unwrap_or_else(|| panic!("{n}"))
}

fn src(id: &str) -> SourceId {
    SourceId::parse(id).unwrap_or_else(|e| panic!("{id}: {e}"))
}

#[test]
fn every_live_row_decodes_and_follows_its_parts() {
    let register = live();
    assert!(
        !register.is_empty() && register.len() <= 10,
        "{}",
        register.len()
    );
    for snapshot in register.iter() {
        let id = snapshot.snapshot_id.as_str();
        assert!(!snapshot.parts.is_empty(), "{id}");
        let not_captured: Vec<&str> = snapshot
            .parts
            .iter()
            .filter(|p| p.status != PartStatus::Captured)
            .map(|p| p.part.as_str())
            .collect();
        match &snapshot.status {
            SnapshotStatus::Captured => assert!(not_captured.is_empty(), "{id}"),
            SnapshotStatus::Partial { missing } => assert_eq!(missing, &not_captured, "{id}"),
            SnapshotStatus::SourceGone { .. } => assert_eq!(snapshot.parts.len(), 1, "{id}"),
        }
        for file in &snapshot.files {
            assert!(snapshot.part(&file.part).is_some(), "{id}: {}", file.path);
        }
        for source in &snapshot.source_ids {
            match source {
                ArchiveSource::Source(s) => assert!(s.as_str().starts_with("SRC:"), "{id}"),
                ArchiveSource::LocalManifest(name) => {
                    assert!(snapshot.part(name).is_some(), "{id}: {name}")
                }
            }
        }
    }
}

#[test]
fn the_live_rows_carry_the_plans_sources() {
    let register = live();
    let wk0_01 = register
        .snapshot(&wk0("WK0-01"))
        .expect("WK0-01 is captured");
    assert_eq!(
        wk0_01.sources().cloned().collect::<Vec<_>>(),
        [src("SRC:EPA-21"), src("SRC:EPA-22")],
        "WK0 corpus 1 is the 2011 ICR"
    );
    let wk0_02 = register
        .snapshot(&wk0("WK0-02"))
        .expect("WK0-02 is captured");
    assert!(
        wk0_02.source_ids.contains(&ArchiveSource::LocalManifest(
            "local:EIP-FOIA-RY2024".into()
        )),
        "{:?}",
        wk0_02.source_ids
    );
    for multi in ["WK0-01", "WK0-02", "WK0-05", "WK0-09"] {
        if let Some(s) = register.snapshot(&wk0(multi)) {
            assert!(s.parts.len() > 1, "{multi} is a multi-source row");
        }
    }
}

#[test]
fn every_archived_source_is_catalogued() {
    live()
        .check_catalogued(&catalogue())
        .unwrap_or_else(|refusal| panic!("{refusal}"));
}

#[test]
fn the_honest_fixture_types_sources_stores_and_status() {
    let register = fixture("archive_honest").unwrap_or_else(|e| panic!("{e}"));
    let bytes =
        std::fs::read(repo().join("tests/fixtures/bd_035/archive_honest/archive_snapshots.toml"))
            .unwrap();
    assert_eq!(register.content(), Digest32::of_content(&bytes));
    assert_eq!(register.len(), 10);
    assert_eq!(register.open_data_03().status, "default");
    assert_eq!(register.intake(), "file:///forl-archive/intake");
    let ids: Vec<&str> = register
        .stores()
        .iter()
        .map(|s| s.store_id.as_str())
        .collect();
    assert_eq!(ids, ["S-A", "S-B"]);

    let one = register.snapshot(&wk0("WK0-01")).unwrap();
    // BD-002's capture writes R5 ids bare; forl-src keeps them under `SRC:`.
    assert_eq!(
        one.source_ids,
        [
            ArchiveSource::Source(src("SRC:EPA-21")),
            ArchiveSource::Source(src("SRC:EPA-22"))
        ]
    );
    assert_eq!(one.retrieved_utc.0, 1_796_144_942_000_000_000);
    assert_eq!(
        one.status,
        SnapshotStatus::Partial {
            missing: vec!["EPA-22".into()]
        }
    );
    assert_eq!(one.part("EPA-21").unwrap().status, PartStatus::Captured);
    assert_eq!(
        one.part("EPA-22").unwrap().status,
        PartStatus::Partial {
            missing: vec!["https://example.invalid/icr/c4.zip".into()]
        }
    );
    assert_eq!(one.missing, ["https://example.invalid/icr/c4.zip"]);
    let stores: Vec<(&str, bool)> = one
        .stores
        .iter()
        .map(|s| (s.store_id.as_str(), s.offsite))
        .collect();
    assert_eq!(stores, [("S-A", false), ("S-B", true)]);
    assert_eq!(one.stores[1].locator, "object://forl-archive-b");
    assert_eq!(
        one.files_of("EPA-22")
            .map(|f| f.byte_len)
            .collect::<Vec<_>>(),
        [200]
    );
    assert_eq!(one.budget.cores, 1);
    assert!(one.capture.contains_key("index_kind"));

    let two = register.snapshot(&wk0("WK0-02")).unwrap();
    assert_eq!(two.status, SnapshotStatus::Captured);
    assert_eq!(
        two.source_ids,
        [
            ArchiveSource::Source(src("SRC:EPA-11")),
            ArchiveSource::LocalManifest("local:EIP-FOIA-RY2024".into())
        ]
    );
    assert_eq!(two.sources().count(), 1);
    assert_eq!(two.files_of("local:EIP-FOIA-RY2024").count(), 1);
    register
        .check_catalogued(&catalogue())
        .unwrap_or_else(|refusal| panic!("{refusal}"));
}

#[test]
fn archive_honest_ten_rows() {
    let register = fixture("archive_honest").unwrap_or_else(|e| panic!("{e}"));
    let ids: Vec<&str> = register.iter().map(|s| s.snapshot_id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "WK0-01", "WK0-02", "WK0-03", "WK0-04", "WK0-05", "WK0-06", "WK0-07", "WK0-08",
            "WK0-09", "WK0-10"
        ]
    );
    // The one SourceGone row: the row's status repeats its own `last_seen` and mirror, and the part keeps its own.
    let ten = register.snapshot(&wk0("WK0-10")).unwrap();
    let mirror = "https://web.archive.org/web/2026/https://example.invalid/fed-25/";
    assert_eq!(
        ten.status,
        SnapshotStatus::SourceGone {
            last_seen: Some("2026-11-15".into()),
            mirror: Some(mirror.into())
        }
    );
    assert_eq!(
        ten.part("FED-25").unwrap().status,
        PartStatus::SourceGone {
            missing: vec!["https://example.invalid/fed-25/".into()],
            mirror: Some(mirror.into())
        }
    );
    let nine = register.snapshot(&wk0("WK0-09")).unwrap();
    assert_eq!(nine.parts.len(), 4);
    assert_eq!(
        nine.status,
        SnapshotStatus::Partial {
            missing: vec!["CA-03".into()]
        }
    );
}

#[test]
fn archive_two_part_wk0_05() {
    let honest = fixture("archive_honest").unwrap_or_else(|e| panic!("{e}"));
    let five = honest.snapshot(&wk0("WK0-05")).unwrap();
    assert_eq!(
        five.sources().cloned().collect::<Vec<_>>(),
        [src("SRC:GEO-02"), src("SRC:EIA-25")]
    );
    let parts: Vec<&str> = five.parts.iter().map(|p| p.part.as_str()).collect();
    assert_eq!(parts, ["GEO-02", "EIA-25"]);
    // Each part has its own manifest; both are Captured, so the row is.
    assert_ne!(five.parts[0].manifest, five.parts[1].manifest);
    assert!(five.parts.iter().all(|p| p.status == PartStatus::Captured));
    assert_eq!(five.status, SnapshotStatus::Captured);
    assert_eq!(five.files_of("EIA-25").count(), 1);

    let partial = fixture("archive_wk0_05_partial").unwrap_or_else(|e| panic!("{e}"));
    let five = partial.snapshot(&wk0("WK0-05")).unwrap();
    assert_eq!(five.part("GEO-02").unwrap().status, PartStatus::Captured);
    assert_eq!(
        five.part("EIA-25").unwrap().status,
        PartStatus::Partial {
            missing: vec!["https://example.invalid/atlas/eia-25.zip".into()]
        }
    );
    assert_eq!(
        five.status,
        SnapshotStatus::Partial {
            missing: vec!["EIA-25".into()]
        }
    );
    assert_eq!(five.missing, ["https://example.invalid/atlas/eia-25.zip"]);

    // WK0-02's quarantine-only sub-manifest is a part of the one row, not a row of its own.
    let two = partial.snapshot(&wk0("WK0-02")).unwrap();
    assert_eq!(two.parts.len(), 2);
    assert!(two.part("local:EIP-FOIA-RY2024").is_some());
    assert_eq!(partial.len(), 10);
}

#[test]
fn rejected_registers_relay_forl_registry_902() {
    for (case, needle, row) in [
        (
            "archive_status_disagrees",
            "archive/status-disagrees",
            "WK0-01",
        ),
        (
            "archive_status_disagrees_sourcegone",
            "archive/status-disagrees",
            "WK0-05",
        ),
        ("archive_duplicate_row", "archive/duplicate-row", "WK0-01"),
        (
            "archive_duplicate_wk0_09",
            "archive/duplicate-row",
            "WK0-09",
        ),
        ("archive_unlisted_part", "archive/part-unlisted", "WK0-03"),
        // Beyond 2262, where the signed nanoseconds end.
        (
            "archive_instant_out_of_range",
            "registry/bad-value",
            "WK0-02",
        ),
    ] {
        let error = match fixture(case) {
            Err(error @ ArchiveError::Load(_)) => error,
            other => panic!("{case}: {other:?}"),
        };
        let refusal = error.to_refusal().expect("a registered refusal");
        assert_eq!(refusal.code().value(), 902, "{case}");
        assert_eq!(refusal.subcase(), Some("registry_load_rejected"), "{case}");
        assert_eq!(
            refusal.raised_by(),
            "forl-registry",
            "{case}: forl-src never raises 902"
        );
        assert_eq!(refusal.exit().value(), 5, "{case}");
        assert!(
            refusal.what().contains("archive_snapshots"),
            "{case}: {}",
            refusal.what()
        );
        assert!(
            refusal.what().contains(needle),
            "{case}: {}",
            refusal.what()
        );
        assert!(refusal.what().contains(row), "{case}: {}", refusal.what());
    }
}

#[test]
fn rows_the_decode_cannot_type_are_defects_not_codes() {
    for (case, row, needle) in [
        ("archive_unknown_store", "WK0-01", "S-Z"),
        ("archive_wk0_11", "WK0-11", "WK0-01..WK0-10"),
    ] {
        let error = fixture(case).expect_err(case);
        match &error {
            ArchiveError::Inconsistent { snapshot, detail } => {
                assert_eq!(snapshot, row, "{case}");
                assert!(detail.contains(needle), "{case}: {detail}");
            }
            other => panic!("{case}: {other:?}"),
        }
        assert!(
            matches!(
                error.to_refusal(),
                Err(RefusalAdapterError::Unregistered {
                    kind: "archive_decode_defect",
                    ..
                })
            ),
            "{case}: a decode defect is not a refusal code"
        );
    }
}

#[test]
fn an_uncatalogued_capture_is_508() {
    let register = fixture("archive_uncatalogued").unwrap_or_else(|e| panic!("{e}"));
    let refusal = register.check_catalogued(&catalogue()).unwrap_err();
    assert_eq!(
        refusal,
        RightsRefusal::UncataloguedSource {
            source: src("SRC:EPA-99")
        }
    );
    let registered = refusal.to_refusal().expect("508 is registered");
    assert_eq!(registered.code().value(), 508);
    assert_eq!(registered.exit().value(), 7);
    assert_eq!(registered.raised_by(), "forl-src");
}

#[test]
fn a_missing_register_is_forl_store_506() {
    let error = match fixture("missing") {
        Err(error @ ArchiveError::Load(_)) => error,
        other => panic!("missing: {other:?}"),
    };
    let refusal = error.to_refusal().expect("a registered refusal");
    assert_eq!(refusal.code().value(), 506);
    assert_eq!(refusal.raised_by(), "forl-store");
}
