use forl_types::Digest32;
use std::{
    fmt,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

const DOMAIN: &str = "forl.cas.v1";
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

#[derive(Debug)]
pub enum CasError {
    Io { path: PathBuf, source: io::Error },
    Unreadable { digest: Digest32, source: io::Error },
    Mismatch { digest: Digest32 },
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
            Self::Io { .. } => None,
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
        }
    }
}

impl std::error::Error for CasError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } | Self::Unreadable { source, .. } => Some(source),
            Self::Mismatch { .. } => None,
        }
    }
}

fn sync_directory(dir: &Path) -> Result<(), CasError> {
    File::open(dir)
        .and_then(|file| file.sync_all())
        .map_err(|error| CasError::io(dir, error))
}

/// Immutable, content-addressed bodies under an already durable parent directory.
pub struct BlobStore {
    dir: PathBuf,
}

impl BlobStore {
    // A verifier must never create a missing source directory.
    pub(crate) fn reader(root: &Path) -> Self {
        Self {
            dir: root.join("cas"),
        }
    }

    pub fn open(root: &Path) -> Result<Self, CasError> {
        let dir = root.join("cas");
        match fs::create_dir(&dir) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && dir.is_dir() => {}
            Err(e) => return Err(CasError::io(&dir, e)),
        }
        sync_directory(root)?;
        Ok(Self { dir })
    }

    /// Return only after the file and its directory entry have been synced.
    pub fn put(&self, bytes: &[u8]) -> Result<CasRef, CasError> {
        let blob = CasRef::for_bytes(bytes);
        let dest = self.path(blob);
        match File::open(&dest) {
            Ok(existing) => {
                self.confirm_duplicate(&existing, blob, bytes)?;
                sync_directory(&self.dir)?;
                return Ok(blob);
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(CasError::io(&dest, e)),
        }

        let (temp, mut file) = self.temporary()?;
        let publish = (|| -> Result<(), CasError> {
            file.write_all(bytes)
                .and_then(|()| file.sync_all())
                .map_err(|e| CasError::io(&temp, e))?;
            // A competing writer may have published the same address first.
            // A no-replace link makes one complete inode visible atomically.
            match fs::hard_link(&temp, &dest) {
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
        sync_directory(&self.dir)?;
        Ok(blob)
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
        file.sync_all()
            .map_err(|e| CasError::io(&self.path(blob), e))
    }

    fn temporary(&self) -> Result<(PathBuf, File), CasError> {
        loop {
            let nonce = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
            let temp = self
                .dir
                .join(format!(".pending-{}-{nonce}", std::process::id()));
            match OpenOptions::new().create_new(true).write(true).open(&temp) {
                Ok(file) => return Ok((temp, file)),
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
