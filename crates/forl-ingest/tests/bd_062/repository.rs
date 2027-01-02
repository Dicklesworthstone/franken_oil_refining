//! Bytes of a source that is not free to pass on are fetched when they are needed and never stand in this repository
//! (§49.7, §60.7, OPEN-OWN-04). `registries/archive_snapshots.toml` has the digest of every file that was archived, so a
//! file that somebody committed is found by its content, whatever its name. Excerpts are not found, and neither are files
//! that nobody archived.

use super::*;
use forl_src::{ArchiveRegister, ArchiveSnapshot, LicenceTier};
use std::collections::BTreeMap;

/// Length, then digest, then the archived path.
type Kept = BTreeMap<u64, BTreeMap<Digest32, String>>;

/// The archived files of all sources but those whose bytes anybody may pass on. Part `EPA-11:Y:RY2018` is of
/// `SRC:EPA-11`. A file without bytes is nobody's.
fn not_free<'a>(
    catalogue: &SourceCatalog,
    snapshots: impl Iterator<Item = &'a ArchiveSnapshot>,
) -> Kept {
    let mut kept = Kept::new();
    for file in snapshots.flat_map(|one| &one.files) {
        let name = file.part.split(':').next().unwrap_or("");
        let free = SourceId::parse(&format!("SRC:{name}"))
            .ok()
            .and_then(|source| catalogue.row(&source).ok()?.tier)
            == Some(LicenceTier::TierA);
        if !free && file.byte_len > 0 {
            kept.entry(file.byte_len)
                .or_default()
                .insert(file.blake3, file.path.clone());
        }
    }
    kept
}

/// The files below `folder` that are one of these. Git's own folder and the builds are no part of the repository.
fn found_in(folder: &Path, kept: &Kept, out: &mut Vec<String>) -> usize {
    let mut seen = 0;
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let (kind, path) = (entry.file_type().unwrap(), entry.path());
        let name = entry.file_name();
        if kind.is_dir() {
            if ![".git", "target", "node_modules"]
                .iter()
                .any(|one| name == *one)
            {
                seen += found_in(&path, kept, out);
            }
        } else if kind.is_file() {
            seen += 1;
            let Some(same) = kept.get(&entry.metadata().unwrap().len()) else {
                continue;
            };
            if let Some(archived) = same.get(&b3(&fs::read(&path).unwrap())) {
                out.push(format!("{} is {archived}", path.display()));
            }
        }
    }
    seen
}

#[test]
fn the_repository_holds_no_archived_bytes_of_a_source_that_is_not_free() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let registries = root.join("registries");
    let register = ArchiveRegister::load(&registries, installed_phase(&registries).unwrap())
        .unwrap_or_else(|e| panic!("{e}"));
    let mut kept = not_free(&catalogue(), register.iter());
    // SRC:ASY-15 is the one tier-B source in the archive. The others here are of tier C or stand in no row.
    let all: Vec<_> = kept.values().flat_map(BTreeMap::values).collect();
    assert!(all.len() > 10, "only {all:?} to look for");
    let mut found = Vec::new();
    let seen = found_in(&root, &kept, &mut found);
    assert!(seen > 2000, "only {seen} files seen");
    assert_eq!(found, [""; 0]);

    // The same search finds a copy under another name, and only that.
    let folder = scratch("planted");
    let (bytes, other) = (
        b"bytes that nobody may pass on",
        b"bytes that anybody may pass on",
    );
    fs::create_dir(folder.join("deep")).unwrap();
    fs::write(folder.join("deep/renamed.bin"), bytes).unwrap();
    fs::write(folder.join("free.bin"), other).unwrap();
    kept.entry(bytes.len() as u64)
        .or_default()
        .insert(b3(bytes), "assay.zip".into());
    assert_eq!(found_in(&folder, &kept, &mut found), 2);
    assert_eq!(found.len(), 1);
    assert!(
        found[0].ends_with("deep/renamed.bin is assay.zip"),
        "{found:?}"
    );
}
