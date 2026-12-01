use crate::{
    Anchor, BlobStore, Body, CasRef, Entry, Journal, StoreError,
    frame::{self, Frame},
    journal::SEGMENT,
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
    /// This also verifies every reachable CAS body. A partial tail is an error.
    pub fn verify_snapshot(root: &Path, expected: Anchor) -> Result<(), StoreError> {
        let path = root.join(SEGMENT);
        let mut file = open_snapshot(root, &path)?;
        let blobs = BlobStore::reader(root);
        verify_chain(&mut file, &path, expected, |reference| {
            blobs.read(reference)?;
            Ok(())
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
        copy_snapshot(&mut file, source, expected, dest)
    }
}

pub(crate) fn copy_snapshot(
    file: &mut File,
    source: &Path,
    expected: Anchor,
    dest: &Path,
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
    let source_blobs = BlobStore::reader(source);
    let dest_blobs = BlobStore::open(dest)?;
    let (staged, mut out) = temporary_segment(dest)?;
    let result = (|| {
        file.seek(SeekFrom::Start(0))
            .map_err(|e| StoreError::io(&source.join(SEGMENT), e))?;
        io::copy(file, &mut out)
            .and_then(|_| out.sync_all())
            .map_err(|e| StoreError::io(&staged, e))?;
        verify_chain(&mut out, &staged, expected, |reference| {
            dest_blobs.put(&source_blobs.read(reference)?)?;
            dest_blobs.read(reference)?;
            Ok(())
        })?;
        // The verified segment becomes openable only after its reachable
        // bodies are durable. A competing publisher can never be overwritten.
        fs::hard_link(&staged, &target).map_err(|e| StoreError::io(&target, e))?;
        crate::repair::sync_dir(dest)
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
        if let Entry::Data {
            body: Body::Cas(reference),
            ..
        } = record.entry
            && seen.insert((reference.digest, reference.len))
        {
            visit_blob(reference)?;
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
