//! Files on a job's scratch disks (§58.5; BD-033). Each write is charged against the job's quota before a byte of it is written.
//!
//! The caller names the folder of each root, taken from `$BUILD_SSD` and `$BIG_SCRATCH`. This module reads no environment and
//! knows no path. A file is written under a temporary name and gets its own name when it is finished, so nobody finds half a file.
//! A process that is killed leaves the temporary file, and its name stays taken until somebody removes that file.

use crate::budget::{BudgetAttempt, BudgetError, ScratchRoot};
use crate::cx::CxMeter;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The folders of a job's two scratch roots. A root without a folder cannot be written to, whatever its quota is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScratchFolders {
    pub build_ssd: Option<PathBuf>,
    pub big_scratch: Option<PathBuf>,
}

impl ScratchFolders {
    fn folder(&self, root: ScratchRoot) -> Option<&Path> {
        match root {
            ScratchRoot::BuildSsd => self.build_ssd.as_deref(),
            ScratchRoot::BigScratch => self.big_scratch.as_deref(),
        }
    }
}

/// The meters of a job that can be charged for scratch.
pub trait ScratchMeter {
    fn scratch_quota(&self, root: ScratchRoot) -> u64;
    fn charge_scratch(&mut self, root: ScratchRoot, bytes: u64) -> Result<(), BudgetError>;
}

impl ScratchMeter for BudgetAttempt<'_> {
    fn scratch_quota(&self, root: ScratchRoot) -> u64 {
        self.budget().declaration().scratch.limit(root)
    }
    fn charge_scratch(&mut self, root: ScratchRoot, bytes: u64) -> Result<(), BudgetError> {
        BudgetAttempt::charge_scratch(self, root, bytes)
    }
}

impl<Caps> ScratchMeter for CxMeter<'_, Caps> {
    fn scratch_quota(&self, root: ScratchRoot) -> u64 {
        self.budget().declaration().scratch.limit(root)
    }
    fn charge_scratch(&mut self, root: ScratchRoot, bytes: u64) -> Result<(), BudgetError> {
        CxMeter::charge_scratch(self, root, bytes)
    }
}

#[derive(Debug)]
pub enum ScratchError {
    /// The quota refuses the write (903), or the job has already stopped.
    Budget(BudgetError),
    /// The root has no folder, or the name is not that of a plain file in it.
    Place(&'static str),
    Io(io::Error),
}

impl fmt::Display for ScratchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Budget(error) => error.fmt(f),
            Self::Place(reason) => write!(f, "no scratch file: {reason}"),
            Self::Io(error) => write!(f, "scratch file: {error}"),
        }
    }
}

impl std::error::Error for ScratchError {}

impl From<io::Error> for ScratchError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// One new scratch file of a job. Unless [`ScratchFile::finish`] is reached, nothing of it stays behind.
#[derive(Debug)]
pub struct ScratchFile {
    root: ScratchRoot,
    name: PathBuf,
    unfinished: PathBuf,
    file: Option<File>,
    finished: bool,
}

impl ScratchFile {
    /// Start the file `name` under `root`. A job that has stopped starts none, and neither does one without a quota for this root:
    /// its first byte is refused here, before there is an empty file. A name that is taken is refused, because scratch is charged
    /// by what is written and a file written over would hide its first cost.
    pub fn create(
        job: &mut impl ScratchMeter,
        folders: &ScratchFolders,
        root: ScratchRoot,
        name: &str,
    ) -> Result<Self, ScratchError> {
        let first = u64::from(job.scratch_quota(root) == 0);
        job.charge_scratch(root, first)
            .map_err(ScratchError::Budget)?;
        let folder = folders
            .folder(root)
            .ok_or(ScratchError::Place("this root has no folder"))?;
        if Path::new(name).file_name() != Some(name.as_ref()) {
            return Err(ScratchError::Place("the name has to be a file name"));
        }
        let path = folder.join(name);
        if path.try_exists()? {
            return Err(ScratchError::Place("the name is taken"));
        }
        let unfinished = folder.join(format!("{name}.unfinished"));
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&unfinished)
            .map_err(|error| match error.kind() {
                io::ErrorKind::AlreadyExists => ScratchError::Place(
                    "its unfinished file is there: another job writes it, or was killed while it did",
                ),
                _ => ScratchError::Io(error),
            })?;
        Ok(Self {
            root,
            name: path,
            unfinished,
            file: Some(file),
            finished: false,
        })
    }

    /// Charge `bytes` to the job, then write them. If the quota does not cover them, none is written.
    pub fn write(&mut self, job: &mut impl ScratchMeter, bytes: &[u8]) -> Result<(), ScratchError> {
        let file = self.file.as_mut();
        let file = file.ok_or(ScratchError::Place("an earlier write failed"))?;
        let written = job
            .charge_scratch(self.root, bytes.len() as u64)
            .map_err(ScratchError::Budget)
            .and_then(|()| file.write_all(bytes).map_err(ScratchError::Io));
        if written.is_err() {
            self.file = None;
        }
        written
    }

    /// Give the file its name. After a write that failed there is no file to finish, and a job that has stopped finishes none.
    pub fn finish(mut self, job: &mut impl ScratchMeter) -> Result<PathBuf, ScratchError> {
        job.charge_scratch(self.root, 0)
            .map_err(ScratchError::Budget)?;
        let file = self.file.take();
        let file = file.ok_or(ScratchError::Place("an earlier write failed"))?;
        file.sync_all()?;
        drop(file);
        // The unfinished file can only be created once at a time, so no other job can finish this name between the two steps.
        if self.name.try_exists()? {
            return Err(ScratchError::Place("the name is taken"));
        }
        fs::rename(&self.unfinished, &self.name)?;
        self.finished = true;
        Ok(self.name.clone())
    }
}

impl Drop for ScratchFile {
    fn drop(&mut self) {
        self.file = None;
        if !self.finished {
            // Nobody can be told of a failure here. What stays has a name that says it is unfinished.
            let _ = fs::remove_file(&self.unfinished);
        }
    }
}
