//! The published checkpoint (§62.3, step 6): how far the log had come and what its records hashed to, in a file beside it.
//!
//! The chain alone cannot show that a log's end is missing: a shorter log is a valid log. A checkpoint can. `open`
//! compares it with the records it verified before it writes anything, so a log that lost acknowledged records, or
//! holds others in their place, is refused as it stands.

use crate::{Anchor, Checkpoint, Journal, MmrAccumulator, StoreError, steps::Step};
use forl_types::Digest32;
use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
};

const NAME: &str = "checkpoint.provisional";
const DOMAIN: &str = "forl.checkpoint-file.v1";

impl Journal {
    /// Publish the checkpoint of the current head in place of an earlier one. It names only acknowledged records, so a
    /// stop at any point leaves the old checkpoint or the new one, and both agree with the log.
    pub fn publish_checkpoint(
        &mut self,
        projection: Option<Digest32>,
    ) -> Result<Checkpoint, StoreError> {
        let checkpoint = self.checkpoint(projection);
        let mut bytes = checkpoint.encode();
        let digest = Digest32::of(DOMAIN, &bytes);
        bytes.extend(digest.as_bytes());
        let (temp, dest) = (self.root.join("checkpoint.tmp"), self.root.join(NAME));
        let mut file = File::create(&temp).map_err(|e| StoreError::io(&temp, e))?;
        file.write_all(&bytes)
            .and_then(|()| self.steps.sync(Step::FileSynced, &file))
            .map_err(|e| StoreError::io(&temp, e))?;
        fs::rename(&temp, &dest).map_err(|e| StoreError::io(&dest, e))?;
        self.steps
            .sync_folder(Step::FolderSynced, &self.root)
            .map_err(|e| StoreError::io(&self.root, e))?;
        Ok(checkpoint)
    }

    /// The published checkpoint, if there is one.
    pub fn published_checkpoint(&self) -> Result<Option<Checkpoint>, StoreError> {
        load(&self.root)
    }

    /// Hold the published checkpoint against the records that were just verified.
    pub(crate) fn check_checkpoint(&self) -> Result<(), StoreError> {
        let Some(checkpoint) = load(&self.root)? else {
            return Ok(());
        };
        let differs = |reason| StoreError::CheckpointMismatch {
            seq: checkpoint.seq,
            reason,
        };
        let records = usize::try_from(checkpoint.seq)
            .ok()
            .and_then(|count| self.records.get(..count))
            .ok_or_else(|| differs("the log ends before it"))?;
        let head = records
            .last()
            .map_or(Anchor::genesis().head, |last| last.digest);
        if head != checkpoint.head {
            return Err(differs("the log holds another record there"));
        }
        let digests: Vec<_> = records.iter().map(|record| record.digest).collect();
        if MmrAccumulator::from_digests(&digests).root() != checkpoint.mmr_root {
            return Err(differs("its root is not that of the log's records"));
        }
        Ok(())
    }
}

pub(crate) fn load(root: &Path) -> Result<Option<Checkpoint>, StoreError> {
    let path = root.join(NAME);
    let bytes = match fs::read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        read => read.map_err(|e| StoreError::io(&path, e))?,
    };
    let damaged = StoreError::CheckpointMismatch {
        seq: 0,
        reason: "its file does not hash to the digest it ends with",
    };
    match bytes.split_last_chunk::<32>() {
        Some((body, digest)) if Digest32::of(DOMAIN, body).as_bytes() == digest => {
            Checkpoint::decode(body).map(Some)
        }
        _ => Err(damaged),
    }
}
