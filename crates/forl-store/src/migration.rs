//! The migration lock (BD-034.2; §62.1's registry lock, ADR-017; §60.9 refusals 304 `freeze_without_ruling` and 502
//! `schema_change_without_migration`).
//!
//! The lock is part of the log: each durable schema's layout versions and its status are lock records
//! ([`MIGRATION_SCHEMA`]), and [`Journal::migration_lock`] replays them. A schema enters the lock `Provisional`, and
//! while it is provisional its layout may change; each change is a new version. A freeze must cite every ruling the
//! registry lock waits on ([`REGISTRY_LOCK_RULINGS`]); until each is `Ruled` with its ADR, a freeze refuses 304
//! `freeze_without_ruling`, naming the rulings still pending. The lock gates the freeze, not the writes: records under
//! a provisional schema keep appending (the fixture lane keeps running). After a freeze a changed layout needs a
//! migration record, whose bytes are in CAS, or it refuses 502 `schema_change_without_migration`; with one it is admitted
//! as a new version. No version is ever dropped from the lock, so the decoder for every version stays named while a
//! record may cite it.

use crate::{Anchor, Body, CasRef, Entry, Journal, Metadata, StoreError};
use forl_registry::schemas::{OwnerRulingsRows, RulingStatus};
use forl_types::{AxisStamp, Decoder, Digest32, Encoder, RightsLabel, SchemaId};
use std::collections::BTreeMap;

/// The schema id of a lock record. Provisional itself: the lock cannot freeze its own schema before the rulings.
pub const MIGRATION_SCHEMA: &str = "forl.store.migration.v1";

/// The rulings §62.1's registry lock waits on: OPEN-OWN-18 (ADR-003, ADR-004, ADR-005, INT-cc2-1..6 and
/// OPEN-C0BASIS-01) and OPEN-R1-04 (the refusal registry). §69.4 cites the same condition.
pub const REGISTRY_LOCK_RULINGS: [&str; 2] = ["OPEN-OWN-18", "OPEN-R1-04"];

/// One lock record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LockEvent {
    /// A version of `domain` enters the lock, provisional: its first layout, or a layout changed before the freeze.
    Declare {
        domain: SchemaId,
        version: u32,
        layout: Digest32,
    },
    /// `domain` freezes at `version`, citing each registry-lock ruling and its ADR.
    Freeze {
        domain: SchemaId,
        version: u32,
        rulings: Vec<(String, String)>,
    },
    /// After the freeze, a changed layout admitted as `version` by its migration record.
    Migrate {
        domain: SchemaId,
        version: u32,
        layout: Digest32,
        migration: CasRef,
    },
}

impl LockEvent {
    pub fn domain(&self) -> &SchemaId {
        match self {
            Self::Declare { domain, .. }
            | Self::Freeze { domain, .. }
            | Self::Migrate { domain, .. } => domain,
        }
    }
}

/// Where a schema stands in the lock.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SchemaStatus {
    Provisional,
    Frozen {
        /// The version the freeze named.
        version: u32,
        /// Each registry-lock ruling and the ADR the freeze cited.
        rulings: Vec<(String, String)>,
        /// The freeze record.
        at: Anchor,
    },
}

/// One schema in the lock.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LockedSchema {
    pub status: SchemaStatus,
    /// Every version's layout. None is ever removed, so each version's decoder stays named.
    pub versions: BTreeMap<u32, Digest32>,
    /// The migration record that admitted each post-freeze version.
    pub migrations: BTreeMap<u32, CasRef>,
}

impl LockedSchema {
    /// The newest version and its layout.
    pub fn current(&self) -> (u32, Digest32) {
        let (version, layout) = self
            .versions
            .last_key_value()
            .expect("a locked schema has its declared version");
        (*version, *layout)
    }

    pub fn is_frozen(&self) -> bool {
        matches!(self.status, SchemaStatus::Frozen { .. })
    }
}

/// The lock as the log holds it at one anchor.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MigrationLock {
    schemas: BTreeMap<SchemaId, LockedSchema>,
}

impl MigrationLock {
    pub fn schema(&self, domain: &SchemaId) -> Option<&LockedSchema> {
        self.schemas.get(domain)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&SchemaId, &LockedSchema)> {
        self.schemas.iter()
    }

    pub fn len(&self) -> usize {
        self.schemas.len()
    }

    pub fn is_empty(&self) -> bool {
        self.schemas.is_empty()
    }

    /// Fold one record in. A record that contradicts the lock (a version out of order, a freeze of an undeclared
    /// schema, a provisional change after the freeze) was not written by this module, and replay refuses it.
    fn apply(&mut self, anchor: Anchor, event: LockEvent) -> Result<(), StoreError> {
        let reject = |reason: String| StoreError::LockRecordRejected {
            seq: anchor.seq,
            reason,
        };
        match event {
            LockEvent::Declare {
                domain,
                version,
                layout,
            } => match self.schemas.get_mut(&domain) {
                None if version == 1 => {
                    self.schemas.insert(
                        domain,
                        LockedSchema {
                            status: SchemaStatus::Provisional,
                            versions: BTreeMap::from([(1, layout)]),
                            migrations: BTreeMap::new(),
                        },
                    );
                }
                Some(schema) if !schema.is_frozen() && version == schema.current().0 + 1 => {
                    schema.versions.insert(version, layout);
                }
                _ => {
                    return Err(reject(format!(
                        "declare {domain} v{version} out of order or after its freeze"
                    )));
                }
            },
            LockEvent::Freeze {
                domain,
                version,
                rulings,
            } => match self.schemas.get_mut(&domain) {
                Some(schema) if !schema.is_frozen() && version == schema.current().0 => {
                    schema.status = SchemaStatus::Frozen {
                        version,
                        rulings,
                        at: anchor,
                    };
                }
                _ => {
                    return Err(reject(format!(
                        "freeze of {domain} v{version}, which is undeclared, already frozen or not its current version"
                    )));
                }
            },
            LockEvent::Migrate {
                domain,
                version,
                layout,
                migration,
            } => match self.schemas.get_mut(&domain) {
                Some(schema) if schema.is_frozen() && version == schema.current().0 + 1 => {
                    schema.versions.insert(version, layout);
                    schema.migrations.insert(version, migration);
                }
                _ => {
                    return Err(reject(format!(
                        "migration of {domain} to v{version} before its freeze or out of order"
                    )));
                }
            },
        }
        Ok(())
    }
}

fn schema() -> SchemaId {
    SchemaId::parse(MIGRATION_SCHEMA).expect("MIGRATION_SCHEMA is a registry token")
}

fn encode(event: &LockEvent) -> Vec<u8> {
    let mut e = Encoder::new();
    match event {
        LockEvent::Declare {
            domain,
            version,
            layout,
        } => {
            e.field(b"declare");
            e.field(domain.as_str().as_bytes());
            e.field(&version.to_le_bytes());
            e.field(layout.as_bytes());
        }
        LockEvent::Freeze {
            domain,
            version,
            rulings,
        } => {
            e.field(b"freeze");
            e.field(domain.as_str().as_bytes());
            e.field(&version.to_le_bytes());
            let count = u32::try_from(rulings.len()).expect("a handful of rulings");
            e.field(&count.to_le_bytes());
            for (id, adr) in rulings {
                e.field(id.as_bytes());
                e.field(adr.as_bytes());
            }
        }
        LockEvent::Migrate {
            domain,
            version,
            layout,
            migration,
        } => {
            e.field(b"migrate");
            e.field(domain.as_str().as_bytes());
            e.field(&version.to_le_bytes());
            e.field(layout.as_bytes());
            e.field(migration.digest.as_bytes());
            e.field(&migration.len.to_le_bytes());
        }
    }
    e.into_bytes()
}

fn decode(bytes: &[u8]) -> Result<LockEvent, StoreError> {
    let mut d = Decoder::new(MIGRATION_SCHEMA, bytes);
    let kind = d.field()?;
    let domain = SchemaId::parse(d.text()?).map_err(StoreError::Id)?;
    let version = u32::from_le_bytes(d.fixed()?);
    let event = match kind {
        b"declare" => LockEvent::Declare {
            domain,
            version,
            layout: Digest32::from_bytes(d.fixed()?),
        },
        b"freeze" => {
            let count = u32::from_le_bytes(d.fixed()?);
            let mut rulings = Vec::new();
            for _ in 0..count {
                rulings.push((d.text()?.to_owned(), d.text()?.to_owned()));
            }
            LockEvent::Freeze {
                domain,
                version,
                rulings,
            }
        }
        b"migrate" => LockEvent::Migrate {
            domain,
            version,
            layout: Digest32::from_bytes(d.fixed()?),
            migration: CasRef {
                digest: Digest32::from_bytes(d.fixed()?),
                len: u64::from_le_bytes(d.fixed()?),
            },
        },
        _ => {
            return Err(StoreError::Codec(
                d.error(forl_types::DecodeErrorKind::InvalidValue),
            ));
        }
    };
    d.finish()?;
    Ok(event)
}

/// The registry-lock rulings `rulings` does not yet show `Ruled` with an ADR, in [`REGISTRY_LOCK_RULINGS`] order; and
/// the citations of those it does.
fn citations(rulings: &OwnerRulingsRows) -> (Vec<String>, Vec<(String, String)>) {
    let mut pending = Vec::new();
    let mut cited = Vec::new();
    for id in REGISTRY_LOCK_RULINGS {
        match rulings.rulings.get(id) {
            Some(row) if row.status == RulingStatus::Ruled => match row.adr.as_deref() {
                Some(adr) if !adr.trim().is_empty() => cited.push((id.to_owned(), adr.to_owned())),
                _ => pending.push(id.to_owned()),
            },
            _ => pending.push(id.to_owned()),
        }
    }
    (pending, cited)
}

impl Journal {
    /// The lock at `through`: every lock record in the log prefix, replayed in order. Records of other schemas are
    /// skipped. A lock record that does not decode refuses 902; one that contradicts the lock is rejected.
    pub fn migration_lock(&mut self, through: Anchor) -> Result<MigrationLock, StoreError> {
        let mut lock = MigrationLock::default();
        self.visit_prefix(through, |blobs, record| {
            if let Entry::Data { meta, body } = record.entry
                && meta.schema.as_str() == MIGRATION_SCHEMA
            {
                let bytes = match body {
                    Body::Inline(bytes) => bytes,
                    Body::Cas(blob) => blobs.read(blob)?,
                };
                lock.apply(record.anchor, decode(&bytes)?)?;
            }
            Ok(())
        })?;
        Ok(lock)
    }

    /// Declare `domain`'s layout at `expected`. A new schema enters the lock as version 1, provisional. A provisional
    /// schema's changed layout is its next version. A frozen schema's changed layout needs `migration`, a CAS blob
    /// holding the migration record: without one it refuses 502 `schema_change_without_migration`, and with one it is
    /// the next version (a missing blob refuses 506, a damaged one 505). The current layout again appends nothing and
    /// returns `expected`.
    pub fn declare_schema(
        &mut self,
        expected: Anchor,
        domain: &SchemaId,
        layout: Digest32,
        migration: Option<CasRef>,
        stamp: AxisStamp,
        rights: RightsLabel,
    ) -> Result<Anchor, StoreError> {
        let lock = self.lock_at_head(expected)?;
        let event = match lock.schema(domain) {
            None => LockEvent::Declare {
                domain: domain.clone(),
                version: 1,
                layout,
            },
            Some(schema) => {
                let (current, current_layout) = schema.current();
                if layout == current_layout {
                    return Ok(expected);
                }
                let version = current + 1;
                match (&schema.status, migration) {
                    (SchemaStatus::Provisional, _) => LockEvent::Declare {
                        domain: domain.clone(),
                        version,
                        layout,
                    },
                    (
                        SchemaStatus::Frozen {
                            version: frozen, ..
                        },
                        None,
                    ) => {
                        return Err(StoreError::SchemaChangeWithoutMigration {
                            domain: domain.clone(),
                            frozen: *frozen,
                            current,
                        });
                    }
                    (SchemaStatus::Frozen { .. }, Some(migration)) => {
                        self.blobs().read(migration)?;
                        LockEvent::Migrate {
                            domain: domain.clone(),
                            version,
                            layout,
                            migration,
                        }
                    }
                }
            }
        };
        self.append_lock(expected, &event, stamp, rights)
    }

    /// Freeze `domain` at its current version, at `expected`. Every ruling in [`REGISTRY_LOCK_RULINGS`] must be
    /// `Ruled` with its ADR in `rulings`; otherwise the freeze refuses 304 `freeze_without_ruling`, naming those still
    /// pending, and nothing is appended. A frozen schema appends nothing and returns `expected`.
    pub fn freeze_schema(
        &mut self,
        expected: Anchor,
        domain: &SchemaId,
        rulings: &OwnerRulingsRows,
        stamp: AxisStamp,
        rights: RightsLabel,
    ) -> Result<Anchor, StoreError> {
        let lock = self.lock_at_head(expected)?;
        let Some(schema) = lock.schema(domain) else {
            return Err(StoreError::UndeclaredSchema {
                domain: domain.clone(),
            });
        };
        if schema.is_frozen() {
            return Ok(expected);
        }
        let (pending, cited) = citations(rulings);
        if !pending.is_empty() {
            return Err(StoreError::FreezeWithoutRuling {
                domain: domain.clone(),
                pending,
            });
        }
        let event = LockEvent::Freeze {
            domain: domain.clone(),
            version: schema.current().0,
            rulings: cited,
        };
        self.append_lock(expected, &event, stamp, rights)
    }

    /// The lock at `expected`, which must be the head: a lock decision taken on a stale view refuses 502, even when it
    /// would append nothing.
    fn lock_at_head(&mut self, expected: Anchor) -> Result<MigrationLock, StoreError> {
        let actual = self.head();
        if actual != expected {
            return Err(StoreError::StaleAnchor { expected, actual });
        }
        self.migration_lock(expected)
    }

    fn append_lock(
        &mut self,
        expected: Anchor,
        event: &LockEvent,
        stamp: AxisStamp,
        rights: RightsLabel,
    ) -> Result<Anchor, StoreError> {
        let meta = Metadata {
            schema: schema(),
            stamp,
            rights,
            corrects: None,
        };
        self.append(expected, meta, &encode(event))
    }
}
