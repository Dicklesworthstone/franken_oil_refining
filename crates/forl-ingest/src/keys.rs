//! The key store: one file for each key that a source asks for, in a folder of the operator. A [`KeyRef`] names a key
//! everywhere else. The key itself goes into the address of one request and nowhere more: not into a receipt, not into a
//! log, not into an error.

use crate::IngestError;
use forl_src::KeyRef;
use std::fmt;
use std::path::{Path, PathBuf};

/// A folder of keys, or none.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KeyStore {
    folder: Option<PathBuf>,
}

/// A key. It cannot be copied or printed.
pub(crate) struct Secret(String);

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret")
    }
}

impl KeyStore {
    /// For sources that need no key.
    #[must_use]
    pub const fn none() -> Self {
        Self { folder: None }
    }

    /// The key `SRC:EIA-01` is the file `SRC+EIA-01` in this folder, because some file systems take no colon.
    #[must_use]
    pub fn at(folder: &Path) -> Self {
        Self {
            folder: Some(folder.to_owned()),
        }
    }

    /// 506 for a key that is not there, is empty, or that other accounts of this machine may read.
    pub(crate) fn secret(&self, key: &KeyRef) -> Result<Secret, IngestError> {
        let missing = |detail: String| IngestError::InputMissing {
            input: format!("the key {key}"),
            detail,
        };
        let folder = self
            .folder
            .as_ref()
            .ok_or_else(|| missing("this run has no key store".into()))?;
        let file = folder.join(key.as_str().replace(':', "+"));
        let open = std::fs::metadata(&file).map_err(|error| missing(error.to_string()))?;
        if others_may_read(&open) {
            return Err(missing(
                "others may read its file; `chmod 600` closes it".into(),
            ));
        }
        let text = std::fs::read_to_string(&file).map_err(|error| missing(error.to_string()))?;
        let text = text.trim_end_matches(['\r', '\n']);
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err(missing("its file holds no key on one line".into()));
        }
        Ok(Secret(text.to_owned()))
    }
}

#[cfg(unix)]
fn others_may_read(file: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    file.permissions().mode() & 0o077 != 0
}

#[cfg(not(unix))]
fn others_may_read(_: &std::fs::Metadata) -> bool {
    false
}

impl Secret {
    /// As an address spells it: what is not a letter, a digit or `-._~` becomes `%XX`.
    pub(crate) fn in_address(&self) -> String {
        self.0
            .bytes()
            .map(|byte| match byte {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                    char::from(byte).to_string()
                }
                _ => format!("%{byte:02X}"),
            })
            .collect()
    }

    /// Whether these bytes repeat the key, in either spelling.
    pub(crate) fn stands_in(&self, bytes: &[u8]) -> bool {
        [self.0.clone(), self.in_address()]
            .iter()
            .any(|one| bytes.windows(one.len()).any(|part| part == one.as_bytes()))
    }
}
