//! The durability order of §62.3, step by step, for whoever has to interrupt it (BD-034.1, BD-294, BD-295).
//!
//! Whatever this crate puts on the disk goes there through [`Steps::sync`], so a test sees every sync and its place.

use std::{
    fs::File,
    io,
    path::Path,
    sync::{Arc, Mutex, PoisonError},
};

/// One action of a commit, named when it has returned: steps 1 to 5 of §62.3's table, and the syncs beside them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Step {
    /// Step 1: the blob's bytes are in a file with a temporary name.
    BlobWritten,
    /// Step 2: that file is synced.
    BlobSynced,
    /// Step 3: the file carries its digest as its name,
    BlobNamed,
    /// and the directory that holds the name is synced.
    DirectorySynced,
    /// Step 4: the record that cites the blob stands at the log's end.
    RecordWritten,
    /// Step 5: the log is synced. A commit is acknowledged after this and never before.
    LogSynced,
    /// A file beside the log is synced before it gets its name: a checkpoint, a repair's intent, the copy of a log.
    FileSynced,
    /// The journal's own folder is synced after a name in it came, changed or went.
    FolderSynced,
}

type Watcher = Arc<Mutex<dyn FnMut(Step) + Send>>;

/// Who is told of each step. Nobody, unless a test asked.
#[derive(Clone, Default)]
pub(crate) struct Steps(Option<Watcher>);

impl Steps {
    pub(crate) fn told_to(watcher: impl FnMut(Step) + Send + 'static) -> Self {
        Self(Some(Arc::new(Mutex::new(watcher))))
    }

    /// Runs `action`, and names `step` only when it succeeded. A step that the code no longer takes is no longer named.
    pub(crate) fn after<T, E>(
        &self,
        step: Step,
        action: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        let done = action()?;
        if let Some(watcher) = &self.0 {
            let mut tell = watcher.lock().unwrap_or_else(PoisonError::into_inner);
            (*tell)(step);
        }
        Ok(done)
    }

    /// Has the system put `file` on the disk, and names `step` when it answers that this is done.
    pub(crate) fn sync(&self, step: Step, file: &File) -> io::Result<()> {
        self.after(step, || file.sync_all())
    }

    /// The same for the names in `folder`.
    pub(crate) fn sync_folder(&self, step: Step, folder: &Path) -> io::Result<()> {
        self.sync(step, &File::open(folder)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The null device has no disk behind it, and a system that is asked to sync it says so. So a sync that only names
    /// its step is told from one that asks.
    #[test]
    fn a_sync_asks_the_system() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&seen);
        let steps = Steps::told_to(move |step| log.lock().unwrap().push(step));
        let null = Path::new("/dev/null");
        let file = File::open(null).unwrap();
        assert!(steps.sync(Step::LogSynced, &file).is_err());
        assert!(steps.sync_folder(Step::FolderSynced, null).is_err());
        assert!(seen.lock().unwrap().is_empty());
        steps
            .sync_folder(Step::FolderSynced, &std::env::temp_dir())
            .unwrap();
        assert_eq!(*seen.lock().unwrap(), [Step::FolderSynced]);
    }
}
