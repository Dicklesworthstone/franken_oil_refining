use crate::{
    Anchor, StoreError,
    steps::{Step, Steps},
};
use forl_types::Digest32;
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
};

const NAME: &str = "tail-repair";
const DOMAIN: &str = "forl.tail-repair.v1";

// The intent survives a crash after truncation and before the recovery event's fsync.
pub(crate) struct Repair {
    pub(crate) start: u64,
    pub(crate) prev: Anchor,
    pub(crate) lost: u64,
}

impl Repair {
    pub(crate) fn persist(&self, root: &Path, steps: &Steps) -> Result<(), StoreError> {
        let mut bytes = Vec::with_capacity(88);
        bytes.extend(self.start.to_le_bytes());
        bytes.extend(self.prev.seq.to_le_bytes());
        bytes.extend(self.prev.head.as_bytes());
        bytes.extend(self.lost.to_le_bytes());
        let digest = Digest32::of(DOMAIN, &bytes);
        bytes.extend(digest.as_bytes());
        let tmp = root.join("tail-repair.tmp");
        let dest = root.join(NAME);
        let mut file = File::create(&tmp).map_err(|e| StoreError::io(&tmp, e))?;
        file.write_all(&bytes)
            .and_then(|()| steps.sync(Step::FileSynced, &file))
            .map_err(|e| StoreError::io(&tmp, e))?;
        fs::rename(&tmp, &dest).map_err(|e| StoreError::io(&dest, e))?;
        steps
            .sync_folder(Step::FolderSynced, root)
            .map_err(|e| StoreError::io(root, e))
    }

    pub(crate) fn load(root: &Path) -> Result<Option<Self>, StoreError> {
        let path = root.join(NAME);
        let mut file = match File::open(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            result => result.map_err(|e| StoreError::io(&path, e))?,
        };
        let mut bytes = [0u8; 88];
        if file.metadata().map_err(|e| StoreError::io(&path, e))?.len() != bytes.len() as u64 {
            return Err(StoreError::Corrupt { offset: 0 });
        }
        file.read_exact(&mut bytes)
            .map_err(|e| StoreError::io(&path, e))?;
        if Digest32::of(DOMAIN, &bytes[..56]).as_bytes() != &bytes[56..] {
            return Err(StoreError::Corrupt { offset: 0 });
        }
        let prev = Anchor {
            seq: u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
            head: Digest32::from_bytes(bytes[16..48].try_into().unwrap()),
        };
        let start = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        let lost = u64::from_le_bytes(bytes[48..56].try_into().unwrap());
        if lost == 0 {
            return Err(StoreError::Corrupt { offset: start });
        }
        Ok(Some(Self { start, prev, lost }))
    }

    pub(crate) fn clear(root: &Path, steps: &Steps) -> Result<(), StoreError> {
        let path = root.join(NAME);
        fs::remove_file(&path).map_err(|e| StoreError::io(&path, e))?;
        steps
            .sync_folder(Step::FolderSynced, root)
            .map_err(|e| StoreError::io(root, e))
    }
}
