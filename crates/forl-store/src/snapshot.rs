use crate::{
    Anchor, BlobStore, Body, CasRef, Entry, Journal, StoreError,
    frame::{self, Frame},
    journal::SEGMENT,
};
use std::{collections::HashSet, fs::File, path::Path};

impl Journal {
    /// Verify an offline snapshot against an independently retained head.
    /// This also verifies every reachable CAS body. A partial tail is an error.
    pub fn verify_snapshot(root: &Path, expected: Anchor) -> Result<(), StoreError> {
        let path = root.join(SEGMENT);
        let mut file = open_snapshot(&path)?;
        let blobs = BlobStore::reader(root);
        verify_chain(&mut file, &path, expected, |reference| {
            blobs.read(reference)?;
            Ok(())
        })
    }
}

fn open_snapshot(path: &Path) -> Result<File, StoreError> {
    let file = File::open(path).map_err(|source| StoreError::SegmentUnreadable {
        path: path.to_owned(),
        source,
    })?;
    file.try_lock_shared()
        .map_err(|error| StoreError::io(path, error.into()))?;
    Ok(file)
}

// Hold a shared or exclusive segment lock for this entire walk.
fn verify_chain(
    file: &mut File,
    path: &Path,
    expected: Anchor,
    mut visit_blob: impl FnMut(CasRef) -> Result<(), StoreError>,
) -> Result<(), StoreError> {
    let size = file.metadata().map_err(|e| StoreError::io(path, e))?.len();
    let mut seen = HashSet::new();
    let mut head = Anchor::genesis();
    let mut offset = 0;
    while offset < size {
        let Frame::Record(record, end) = frame::read(file, path, offset, size)? else {
            return Err(StoreError::Corrupt { offset });
        };
        if head.seq.checked_add(1) != Some(record.anchor.seq) || record.prev != head.head {
            return Err(StoreError::Corrupt { offset });
        }
        if let Entry::Data { body: Body::Cas(reference), .. } = record.entry {
            if seen.insert((reference.digest, reference.len)) {
                visit_blob(reference)?;
            }
        }
        head = record.anchor;
        offset = end;
    }
    if head != expected {
        return Err(StoreError::StaleAnchor { expected, actual: head });
    }
    Ok(())
}
