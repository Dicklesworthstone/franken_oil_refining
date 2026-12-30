use crate::{
    Anchor, BlobStore, Body, CasRef, Entry, Journal, StoreError, bodies,
    frame::{self, Frame},
    journal::SEGMENT,
    steps::{Step, Steps},
};
use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io::{self, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

impl Journal {
    /// Verify an offline snapshot against an independently retained head.
    /// This also verifies every reachable blob: large bodies, and the blobs that the store's own small records cite.
    /// A partial tail is an error.
    pub fn verify_snapshot(root: &Path, expected: Anchor) -> Result<(), StoreError> {
        let path = root.join(SEGMENT);
        let mut file = open_snapshot(root, &path)?;
        let blobs = BlobStore::reader(root);
        verify_chain(&mut file, &path, expected, |reference| {
            Ok(blobs.read(reference)?)
        })
    }
}

impl Journal {
    /// Restore an offline copy to an existing durable directory, using a head
    /// retained separately from the backup. Never replaces a journal.
    pub fn restore_verified(
        source: &Path,
        expected: Anchor,
        dest: &Path,
    ) -> Result<(), StoreError> {
        let path = source.join(SEGMENT);
        let mut file = open_snapshot(source, &path)?;
        copy_snapshot(&mut file, source, expected, dest, &Steps::default())
    }
}

pub(crate) fn copy_snapshot(
    file: &mut File,
    source: &Path,
    expected: Anchor,
    dest: &Path,
    steps: &Steps,
) -> Result<(), StoreError> {
    let target = dest.join(SEGMENT);
    // Reusable output directories may contain staged CAS objects from an
    // interrupted attempt, but never replace an authority or its repair intent.
    match fs::symlink_metadata(&target) {
        Ok(_) => return Err(StoreError::io(&target, io::ErrorKind::AlreadyExists.into())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(StoreError::io(&target, e)),
    }
    if crate::repair::Repair::load(dest)?.is_some() {
        return Err(StoreError::Invalid(
            "destination contains a pending journal repair",
        ));
    }
    // It belongs to a journal that stood here before, and `open` would hold it against the copied records.
    if crate::checkpoint::load(dest)?.is_some() {
        return Err(StoreError::Invalid(
            "destination contains the checkpoint of another journal",
        ));
    }
    let source_blobs = BlobStore::reader(source);
    let dest_blobs = BlobStore::open_with(dest, steps.clone())?;
    let (staged, mut out) = temporary_segment(dest)?;
    let result = (|| {
        file.seek(SeekFrom::Start(0))
            .map_err(|e| StoreError::io(&source.join(SEGMENT), e))?;
        io::copy(file, &mut out)
            .and_then(|_| steps.sync(Step::FileSynced, &out))
            .map_err(|e| StoreError::io(&staged, e))?;
        verify_chain(&mut out, &staged, expected, |reference| {
            dest_blobs.put(&source_blobs.read(reference)?)?;
            Ok(dest_blobs.read(reference)?)
        })?;
        // The verified segment becomes openable only after its reachable
        // bodies are durable. A competing publisher can never be overwritten.
        fs::hard_link(&staged, &target).map_err(|e| StoreError::io(&target, e))?;
        steps
            .sync_folder(Step::FolderSynced, dest)
            .map_err(|e| StoreError::io(dest, e))
    })();
    drop(out);
    let cleanup = fs::remove_file(&staged);
    result?;
    cleanup.map_err(|e| StoreError::io(&staged, e))?;
    Ok(())
}

fn temporary_segment(dir: &Path) -> Result<(PathBuf, File), StoreError> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let nonce = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".snapshot-{}-{nonce}", std::process::id()));
        match OpenOptions::new()
            .create_new(true)
            .read(true)
            .write(true)
            .open(&path)
        {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(StoreError::io(&path, e)),
        }
    }
}

fn open_snapshot(root: &Path, path: &Path) -> Result<File, StoreError> {
    let file = File::open(path).map_err(|source| StoreError::SegmentUnreadable {
        path: path.to_owned(),
        source,
    })?;
    file.try_lock_shared()
        .map_err(|error| StoreError::io(path, error.into()))?;
    if crate::repair::Repair::load(root)?.is_some() {
        return Err(StoreError::ReopenRequired);
    }
    Ok(file)
}

// Hold a shared or exclusive segment lock for this entire walk.
fn verify_chain(
    file: &mut File,
    path: &Path,
    expected: Anchor,
    mut visit_blob: impl FnMut(CasRef) -> Result<Vec<u8>, StoreError>,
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
        if let Entry::Data { meta, body } = record.entry {
            let own = bodies::is_own(&meta.schema);
            let bytes = match body {
                Body::Inline(bytes) => bytes,
                Body::Cas(reference) if seen.insert((reference.digest, reference.len)) || own => {
                    visit_blob(reference)?
                }
                Body::Cas(_) => Vec::new(),
            };
            if let Some(cited) = bodies::cited(&meta.schema, &bytes)
                && seen.insert((cited.digest, cited.len))
            {
                visit_blob(cited)?;
            }
        }
        head = record.anchor;
        offset = end;
    }
    if head != expected {
        return Err(StoreError::StaleAnchor {
            expected,
            actual: head,
        });
    }
    Ok(())
}
