//! Registry file loading (§60.2's S0 rule; §57.4; BD-034.2).
//!
//! `forl-registry` (S0) turns registry bytes into typed rows and never opens a file. This module is the S1 side: it
//! reads `<dir>/<name>.toml` and hands the bytes to that parser.
//!
//! - A registry whose phase is not installed is [`RegistryLoad::NotInstalled`], decided before its file is opened, so
//!   a later phase's file may be absent. It yields no rows.
//! - A missing or unreadable file of an installed registry is 506 `input_missing_or_unreadable`, raised here.
//! - A parser rejection is forl-registry's 902 `registry_load_rejected`, relayed with its raise site. Its text names
//!   the file, the row and the lint id. `xtask lint registries` reads each file through [`read_registry_file`] and
//!   runs the same parse, so both entry points report the same 506 for a missing file and the same lint id for the
//!   same row.

use forl_registry::schemas::Milestones;
use forl_registry::{Milestone, RegistryError, RegistrySchema};
use forl_types::{Digest32, Refusal, RefusalAdapterError};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// A registry file read and parsed.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedRegistry<R> {
    pub name: &'static str,
    pub path: PathBuf,
    /// Plain BLAKE3 of the bytes parsed: the digest `b3sum` prints, as the registries record their inputs.
    pub content: Digest32,
    pub rows: R,
}

/// The outcome of loading one registry.
#[derive(Clone, Debug, PartialEq)]
pub enum RegistryLoad<R> {
    Loaded(LoadedRegistry<R>),
    /// The registry's phase is not installed. Its file was not opened, and no rows exist, empty or otherwise.
    NotInstalled {
        name: &'static str,
        phase: Milestone,
        installed: Milestone,
    },
}

/// Why an installed registry did not load.
#[derive(Debug)]
pub enum RegistryLoadError {
    /// The file is missing or unreadable (506).
    Unreadable {
        name: String,
        path: PathBuf,
        source: io::Error,
    },
    /// The parser rejected the bytes (forl-registry's 902), or the name has no schema.
    Rejected { path: PathBuf, error: RegistryError },
}

impl RegistryLoadError {
    /// The registered refusal: 506 raised by forl-store, or forl-registry's 902 relayed with its own raise site.
    pub fn to_refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        match self {
            Self::Unreadable { name, path, source } => Ok(Refusal::new(
                506,
                None,
                "forl-store",
                format!(
                    "cannot read registry {name} at {}: {source}; kind {:?}",
                    path.display(),
                    source.kind()
                ),
            )?),
            Self::Rejected { error, .. } => match error.refusal() {
                Some(refusal) => Ok(refusal?),
                // `NotInstalled` is an outcome, never a rejection; reaching this is a loader defect, not a code.
                None => Err(RefusalAdapterError::Unregistered {
                    kind: "registry_not_installed",
                    what: error.to_string(),
                }),
            },
        }
    }
}

impl fmt::Display for RegistryLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { name, path, source } => {
                write!(
                    f,
                    "registry {name}: cannot read {}: {source}",
                    path.display()
                )
            }
            // The parser names the registry's canonical file; the loader adds the file it actually read.
            Self::Rejected { path, error } => write!(f, "{error} [read from {}]", path.display()),
        }
    }
}

impl std::error::Error for RegistryLoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Unreadable { source, .. } => Some(source),
            Self::Rejected { error, .. } => Some(error),
        }
    }
}

fn file_of(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.toml"))
}

/// Read registry `name`'s file at an explicit path, as `xtask lint registries --file NAME=PATH` names it. A missing or
/// unreadable file is the loader's 506 (`RegistryLoadError::Unreadable`). The loader's own reads go through here.
pub fn read_registry_file(name: &str, path: &Path) -> Result<Vec<u8>, RegistryLoadError> {
    fs::read(path).map_err(|source| RegistryLoadError::Unreadable {
        name: name.to_owned(),
        path: path.to_path_buf(),
        source,
    })
}

fn read(dir: &Path, name: &str) -> Result<(PathBuf, Vec<u8>), RegistryLoadError> {
    let path = file_of(dir, name);
    let bytes = read_registry_file(name, &path)?;
    Ok((path, bytes))
}

/// Load registry `S` from `dir` into its typed rows.
pub fn load_registry<S: RegistrySchema>(
    dir: &Path,
    installed: Milestone,
) -> Result<RegistryLoad<S::Rows>, RegistryLoadError> {
    if !S::PHASE.reached(installed) {
        return Ok(RegistryLoad::NotInstalled {
            name: S::NAME,
            phase: S::PHASE,
            installed,
        });
    }
    let (path, bytes) = read(dir, S::NAME)?;
    match forl_registry::hydrate::<S>(installed, &bytes) {
        Ok(rows) => Ok(RegistryLoad::Loaded(LoadedRegistry {
            name: S::NAME,
            path,
            content: Digest32::of_content(&bytes),
            rows,
        })),
        Err(error) => Err(RegistryLoadError::Rejected { path, error }),
    }
}

/// Load a registry by name, for callers that hold the name rather than the type. `Loaded` carries the row count.
pub fn load_named(
    dir: &Path,
    name: &str,
    installed: Milestone,
) -> Result<RegistryLoad<usize>, RegistryLoadError> {
    let Some(schema) = forl_registry::schema(name) else {
        // `load` refuses an unknown name before it looks at the bytes, so the file is never opened.
        let error = forl_registry::load(name, installed, &[])
            .expect_err("forl_registry::load refuses a name with no schema");
        return Err(RegistryLoadError::Rejected {
            path: file_of(dir, name),
            error,
        });
    };
    if !schema.phase.reached(installed) {
        return Ok(RegistryLoad::NotInstalled {
            name: schema.name,
            phase: schema.phase,
            installed,
        });
    }
    let (path, bytes) = read(dir, schema.name)?;
    match forl_registry::load(schema.name, installed, &bytes) {
        Ok(rows) => Ok(RegistryLoad::Loaded(LoadedRegistry {
            name: schema.name,
            path,
            content: Digest32::of_content(&bytes),
            rows,
        })),
        Err(error) => Err(RegistryLoadError::Rejected { path, error }),
    }
}

/// Load every registry forl-registry has a schema for, in its `SCHEMAS` order.
pub fn load_all(
    dir: &Path,
    installed: Milestone,
) -> Vec<(&'static str, Result<RegistryLoad<usize>, RegistryLoadError>)> {
    forl_registry::SCHEMAS
        .iter()
        .map(|s| (s.name, load_named(dir, s.name, installed)))
        .collect()
}

/// The installed phase: `current` in `<dir>/milestones.toml`, read through the same loader.
pub fn installed_phase(dir: &Path) -> Result<Milestone, RegistryLoadError> {
    // milestones.toml is a WK0 registry, so it is installed at every phase; M6 includes every earlier one.
    match load_registry::<Milestones>(dir, Milestone::M6)? {
        RegistryLoad::Loaded(loaded) => Ok(loaded.rows.current),
        RegistryLoad::NotInstalled { .. } => {
            unreachable!("milestones.toml is a WK0 registry, installed at every phase")
        }
    }
}
