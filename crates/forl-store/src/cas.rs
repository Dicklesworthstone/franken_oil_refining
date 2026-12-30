use crate::steps::{Step, Steps};
use forl_types::Digest32;
use std::{
    fmt,
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

const DOMAIN: &str = "forl.cas.v1";
/// How the file of a put begins until its blob has its name.
const PENDING: &str = ".pending-";
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CasRef {
    pub digest: Digest32,
    pub len: u64,
}

impl CasRef {
    /// Compute the existing canonical address without writing or assuming that
    /// the bytes are present in any store.
    pub fn for_bytes(bytes: &[u8]) -> Self {
        Self {
            digest: Digest32::of(DOMAIN, bytes),
            len: bytes.len() as u64,
        }
    }
}

/// Files of puts that ended before their blob had its name, each with its length.
type Interrupted = Vec<(PathBuf, u64)>;

#[derive(Debug)]
pub enum CasError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    Unreadable {
        digest: Digest32,
        source: io::Error,
    },
    Mismatch {
        digest: Digest32,
    },
    /// INV-STORE-03: the bytes hold a private key or a secret of FORL's own. Nothing was written.
    Secret,
}

impl CasError {
    fn io(path: &Path, source: io::Error) -> Self {
        Self::Io {
            path: path.to_owned(),
            source,
        }
    }

    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Mismatch { .. } => Some(505),
            Self::Unreadable { .. } => Some(506),
            Self::Io { .. } | Self::Secret => None,
        }
    }
}

impl fmt::Display for CasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Unreadable { digest, source } => {
                write!(f, "506 unreadable blob {digest}: {source}")
            }
            Self::Mismatch { digest } => {
                write!(f, "505 CAS digest or length mismatch for {digest}")
            }
            Self::Secret => write!(
                f,
                "INV-STORE-03: a blob may not hold a private key or a secret"
            ),
        }
    }
}

impl std::error::Error for CasError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } | Self::Unreadable { source, .. } => Some(source),
            Self::Mismatch { .. } | Self::Secret => None,
        }
    }
}

/// The file of a put that has ended, locked. `None` if its writer, who holds a lock on it, is still at work.
fn abandoned(path: &Path) -> Result<Option<File>, CasError> {
    let file = match File::open(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        opened => opened.map_err(|e| CasError::io(path, e))?,
    };
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(CasError::io(path, e)),
    }
}

/// Immutable, content-addressed bodies under an already durable parent directory.
pub struct BlobStore {
    dir: PathBuf,
    pub(crate) steps: Steps,
}

impl BlobStore {
    // A verifier must never create a missing source directory.
    pub(crate) fn reader(root: &Path) -> Self {
        Self {
            dir: root.join("cas"),
            steps: Steps::default(),
        }
    }

    pub fn open(root: &Path) -> Result<Self, CasError> {
        Self::open_with(root, Steps::default())
    }

    /// As [`Self::open`]. The sync of `root` covers every name that was made in it before.
    pub(crate) fn open_with(root: &Path, steps: Steps) -> Result<Self, CasError> {
        let dir = root.join("cas");
        match fs::create_dir(&dir) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && dir.is_dir() => {}
            Err(e) => return Err(CasError::io(&dir, e)),
        }
        steps
            .sync_folder(Step::FolderSynced, root)
            .map_err(|e| CasError::io(root, e))?;
        Ok(Self { dir, steps })
    }

    /// Return only after the file and its directory entry have been synced. Bytes that hold a secret are refused
    /// before anything is written (INV-STORE-03).
    pub fn put(&self, bytes: &[u8]) -> Result<CasRef, CasError> {
        if crate::contains_secret_marker(bytes) {
            return Err(CasError::Secret);
        }
        let blob = CasRef::for_bytes(bytes);
        let dest = self.path(blob);
        match File::open(&dest) {
            Ok(existing) => {
                self.confirm_duplicate(&existing, blob, bytes)?;
                self.sync_names()?;
                return Ok(blob);
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(CasError::io(&dest, e)),
        }

        let (temp, mut file) = self.temporary()?;
        let publish = (|| -> Result<(), CasError> {
            self.steps
                .after(Step::BlobWritten, || file.write_all(bytes))
                .and_then(|()| self.steps.sync(Step::BlobSynced, &file))
                .map_err(|e| CasError::io(&temp, e))?;
            // A competing writer may have published the same address first.
            // A no-replace link makes one complete inode visible atomically.
            match self
                .steps
                .after(Step::BlobNamed, || fs::hard_link(&temp, &dest))
            {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    let existing = File::open(&dest).map_err(|e| CasError::io(&dest, e))?;
                    self.confirm_duplicate(&existing, blob, bytes)
                }
                Err(e) => Err(CasError::io(&dest, e)),
            }
        })();
        let cleanup = fs::remove_file(&temp);
        publish?;
        cleanup.map_err(|e| CasError::io(&temp, e))?;
        self.sync_names()?;
        Ok(blob)
    }

    /// Verify a blob that a record is about to cite, and sync it. Whoever put it there may not have done so, and a
    /// record is acknowledged only over bytes that are durable (§62.3: step 3 before step 4).
    pub(crate) fn confirm(&self, blob: CasRef) -> Result<(), CasError> {
        self.read(blob)?;
        let path = self.path(blob);
        File::open(&path)
            .and_then(|file| self.steps.sync(Step::BlobSynced, &file))
            .map_err(|e| CasError::io(&path, e))?;
        self.sync_names()
    }

    fn sync_names(&self) -> Result<(), CasError> {
        self.steps
            .sync_folder(Step::DirectorySynced, &self.dir)
            .map_err(|e| CasError::io(&self.dir, e))
    }

    /// The files of puts that ended before their blob had its name, each with its length, and the digests of the
    /// whole blobs, both in the order of their names.
    pub(crate) fn scan(&self) -> Result<(Interrupted, Vec<Digest32>), CasError> {
        let unlisted = |e| CasError::io(&self.dir, e);
        let (mut interrupted, mut whole) = (Vec::new(), Vec::new());
        for entry in fs::read_dir(&self.dir).map_err(unlisted)? {
            let entry = entry.map_err(unlisted)?;
            let (name, path) = (entry.file_name(), entry.path());
            let name = name.to_string_lossy();
            if name.starts_with(PENDING) {
                if let Some(file) = abandoned(&path)? {
                    let len = file.metadata().map_err(|e| CasError::io(&path, e))?.len();
                    interrupted.push((path, len));
                }
            } else if let Ok(digest) = name.parse() {
                whole.push(digest);
            }
        }
        interrupted.sort_unstable();
        whole.sort_unstable();
        Ok((interrupted, whole))
    }

    /// Remove files that [`Self::scan`] found, unless a put has taken one of the names since, and sync the folder.
    pub(crate) fn remove(&self, interrupted: &[(PathBuf, u64)]) -> Result<(), CasError> {
        for (path, _) in interrupted {
            if let Some(_held) = abandoned(path)? {
                fs::remove_file(path).map_err(|e| CasError::io(path, e))?;
            }
        }
        self.sync_names()
    }

    fn confirm_duplicate(
        &self,
        mut file: &File,
        blob: CasRef,
        expected: &[u8],
    ) -> Result<(), CasError> {
        let unreadable = |source| CasError::Unreadable {
            digest: blob.digest,
            source,
        };
        let mismatch = || CasError::Mismatch {
            digest: blob.digest,
        };
        if file.metadata().map_err(unreadable)?.len() != blob.len {
            return Err(mismatch());
        }
        let mut buffer = [0; 8192];
        for chunk in expected.chunks(buffer.len()) {
            let actual = &mut buffer[..chunk.len()];
            file.read_exact(actual).map_err(unreadable)?;
            if actual != chunk {
                return Err(mismatch());
            }
        }
        if file.read(&mut buffer[..1]).map_err(unreadable)? != 0 {
            return Err(mismatch());
        }
        self.steps
            .sync(Step::BlobSynced, file)
            .map_err(|e| CasError::io(&self.path(blob), e))
    }

    /// A new file for a put, locked for as long as the put lasts, so that a sweep leaves it alone.
    fn temporary(&self) -> Result<(PathBuf, File), CasError> {
        loop {
            let nonce = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
            let temp = self
                .dir
                .join(format!("{PENDING}{}-{nonce}", std::process::id()));
            match OpenOptions::new().create_new(true).write(true).open(&temp) {
                Ok(file) => match file.try_lock() {
                    Ok(()) => return Ok((temp, file)),
                    // A sweep came upon it between the two calls, and takes it away.
                    Err(TryLockError::WouldBlock) => continue,
                    Err(TryLockError::Error(e)) => return Err(CasError::io(&temp, e)),
                },
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(CasError::io(&temp, e)),
            }
        }
    }

    pub fn read(&self, blob: CasRef) -> Result<Vec<u8>, CasError> {
        let unreadable = |source| CasError::Unreadable {
            digest: blob.digest,
            source,
        };
        let mismatch = || CasError::Mismatch {
            digest: blob.digest,
        };
        let file = File::open(self.path(blob)).map_err(unreadable)?;
        if file.metadata().map_err(unreadable)?.len() != blob.len {
            return Err(mismatch());
        }
        let mut bytes = Vec::new();
        file.take(blob.len.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(unreadable)?;
        if bytes.len() as u64 != blob.len || Digest32::of(DOMAIN, &bytes) != blob.digest {
            return Err(mismatch());
        }
        Ok(bytes)
    }

    fn path(&self, blob: CasRef) -> PathBuf {
        self.dir.join(blob.digest.to_string())
    }
}
