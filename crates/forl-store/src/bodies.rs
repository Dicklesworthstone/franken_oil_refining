//! The bodies of the store's own records, and the one blob that each may cite (§62.3).
//!
//! A body above the inline limit is a blob itself, and its record names it. But a small record can name a blob as well:
//! a source vintage names its payload, a migration names its record. Whoever copies or verifies a journal has to follow
//! those too, or the copy verifies and lacks the data.

use crate::{BlobStore, Body, CasRef, StoreError, cut::CoupledEvent, cut::EVENT};
use forl_types::{Decoder, Digest32, Encoder, SchemaId, SourceId, VintageId};
use std::borrow::Cow;

/// The schema id of a vintage record. Provisional: the migration lock that freezes durable schemas is not built yet.
pub const VINTAGE_SCHEMA: &str = "forl.store.vintage.v1";

/// What a vintage record says: one vintage of one source, and the CAS blob that holds its bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vintage {
    pub source: SourceId,
    pub vintage: VintageId,
    pub payload: CasRef,
}

impl Vintage {
    /// Decode the existing provisional source-vintage body. This permits a
    /// higher-layer provenance record to check its exact admission anchor
    /// without duplicating this format or reading a whole as-of projection.
    pub fn decode(bytes: &[u8]) -> Result<Self, StoreError> {
        let mut d = Decoder::new(VINTAGE_SCHEMA, bytes);
        let source = SourceId::parse(d.text()?).map_err(StoreError::Id)?;
        let vintage = VintageId::parse(d.text()?).map_err(StoreError::Id)?;
        let digest = Digest32::from_bytes(d.fixed()?);
        let len = u64::from_le_bytes(d.fixed()?);
        d.finish()?;
        Ok(Self {
            source,
            vintage,
            payload: CasRef { digest, len },
        })
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.field(self.source.as_str().as_bytes());
        e.field(self.vintage.as_str().as_bytes());
        e.field(self.payload.digest.as_bytes());
        e.field(&self.payload.len.to_le_bytes());
        e.into_bytes()
    }
}

/// The schema id of a lock record. Provisional itself: the lock cannot freeze its own schema before the rulings.
pub const MIGRATION_SCHEMA: &str = "forl.store.migration.v1";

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

    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        match self {
            Self::Declare {
                domain,
                version,
                layout,
            } => {
                e.field(b"declare");
                e.field(domain.as_str().as_bytes());
                e.field(&version.to_le_bytes());
                e.field(layout.as_bytes());
            }
            Self::Freeze {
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
            Self::Migrate {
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

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, StoreError> {
        let mut d = Decoder::new(MIGRATION_SCHEMA, bytes);
        let kind = d.field()?;
        let domain = SchemaId::parse(d.text()?).map_err(StoreError::Id)?;
        let version = u32::from_le_bytes(d.fixed()?);
        let event = match kind {
            b"declare" => Self::Declare {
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
                Self::Freeze {
                    domain,
                    version,
                    rulings,
                }
            }
            b"migrate" => Self::Migrate {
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
}

/// Whether this store wrote records of `schema` itself and so knows what their bodies cite. The records of other
/// crates are opaque here: one of them that needs a blob has to hold the bytes, or cite them by a vintage.
pub(crate) fn is_own(schema: &SchemaId) -> bool {
    [VINTAGE_SCHEMA, MIGRATION_SCHEMA, EVENT].contains(&schema.as_str())
}

/// The bytes of a record's body, once every blob that it rests on was read back whole: the one that holds the body
/// itself, and the one that the body cites.
pub(crate) fn verified<'a>(
    blobs: &BlobStore,
    schema: &SchemaId,
    body: &'a Body,
) -> Result<Cow<'a, [u8]>, StoreError> {
    let bytes = match body {
        Body::Inline(bytes) => Cow::Borrowed(bytes.as_slice()),
        Body::Cas(blob) => Cow::Owned(blobs.read(*blob)?),
    };
    if let Some(blob) = cited(schema, &bytes) {
        blobs.read(blob)?;
    }
    Ok(bytes)
}

/// The blob that a record of `schema` cites from inside its body. A body that does not decode cites nothing: a copy
/// keeps it byte for byte, and its reader refuses it there as in the original.
pub(crate) fn cited(schema: &SchemaId, body: &[u8]) -> Option<CasRef> {
    let (mut schema, mut body) = (schema.clone(), body);
    loop {
        match schema.as_str() {
            VINTAGE_SCHEMA => return Vintage::decode(body).ok().map(|v| v.payload),
            MIGRATION_SCHEMA => {
                return match LockEvent::decode(body) {
                    Ok(LockEvent::Migrate { migration, .. }) => Some(migration),
                    _ => None,
                };
            }
            // A coupled event wraps the body of another schema.
            EVENT => (_, _, _, schema, body) = CoupledEvent::decode(body).ok()?,
            _ => return None,
        }
    }
}
