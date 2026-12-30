use crate::{CasRef, StoreError};
use forl_types::{AxisStamp, DecodeErrorKind, Decoder, Digest32, Encoder, RightsLabel, SchemaId};
use std::ops::Range;

pub const INLINE_LIMIT: usize = 4096;
pub(crate) const LOG_DOMAIN: &str = "forl.log.v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Anchor {
    pub seq: u64,
    pub head: Digest32,
}

impl Anchor {
    pub(crate) fn genesis() -> Self {
        Self {
            seq: 0,
            head: Digest32::from_bytes([0; 32]),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Metadata {
    pub schema: SchemaId,
    pub stamp: AxisStamp,
    pub rights: RightsLabel,
    pub corrects: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Body {
    Inline(Vec<u8>),
    Cas(CasRef),
}

#[allow(
    clippy::large_enum_variant,
    reason = "almost every entry is Data, the large variant"
)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Entry {
    Data { meta: Metadata, body: Body },
    RecoveredTail { discarded_bytes: u64 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogRecord {
    pub anchor: Anchor,
    pub prev: Digest32,
    pub entry: Entry,
}

pub(crate) fn encode(seq: u64, prev: Digest32, entry: &Entry) -> Vec<u8> {
    let mut fields = Encoder::new();
    fields.field(&seq.to_le_bytes());
    fields.field(prev.as_bytes());
    match entry {
        Entry::Data { meta, body } => {
            fields.field(&[0]);
            fields.field(meta.schema.as_str().as_bytes());
            fields.field(&meta.stamp.encode());
            fields.field(&meta.rights.encode());
            match meta.corrects {
                None => fields.field(&[]),
                Some(s) => fields.field(&s.to_le_bytes()),
            }
            match body {
                Body::Inline(bytes) => {
                    fields.field(&[0]);
                    fields.field(bytes);
                }
                Body::Cas(blob) => {
                    fields.field(&[1]);
                    fields.field(blob.digest.as_bytes());
                    fields.field(&blob.len.to_le_bytes());
                }
            }
        }
        Entry::RecoveredTail { discarded_bytes } => {
            fields.field(&[1]);
            fields.field(&discarded_bytes.to_le_bytes());
        }
    }
    fields.into_bytes()
}

pub(crate) fn decode(bytes: &[u8], digest: Digest32) -> Result<LogRecord, StoreError> {
    let mut d = Decoder::new(LOG_DOMAIN, bytes);
    let seq = u64::from_le_bytes(d.fixed()?);
    let prev = Digest32::from_bytes(d.fixed()?);
    let entry = match d.fixed::<1>()? {
        [0] => {
            let schema = SchemaId::parse(d.text()?).map_err(StoreError::Id)?;
            let stamp = AxisStamp::decode(d.field()?).map_err(StoreError::Stamp)?;
            let rights = RightsLabel::decode(d.field()?).map_err(StoreError::Rights)?;
            let corrects = match d.field()? {
                [] => None,
                bytes => {
                    let number = bytes
                        .try_into()
                        .map_err(|_| d.error(DecodeErrorKind::InvalidValue))?;
                    let target = u64::from_le_bytes(number);
                    if target == 0 || target >= seq {
                        return Err(d.error(DecodeErrorKind::InvalidValue).into());
                    }
                    Some(target)
                }
            };
            let body = match d.fixed::<1>()? {
                [0] => {
                    let b = d.field()?;
                    if b.len() > INLINE_LIMIT {
                        return Err(d.error(DecodeErrorKind::InvalidValue).into());
                    }
                    Body::Inline(b.to_vec())
                }
                [1] => {
                    let digest = Digest32::from_bytes(d.fixed()?);
                    let len = u64::from_le_bytes(d.fixed()?);
                    if len <= INLINE_LIMIT as u64 {
                        return Err(d.error(DecodeErrorKind::InvalidValue).into());
                    }
                    Body::Cas(CasRef { digest, len })
                }
                _ => return Err(d.error(DecodeErrorKind::InvalidValue).into()),
            };
            Entry::Data {
                meta: Metadata {
                    schema,
                    stamp,
                    rights,
                    corrects,
                },
                body,
            }
        }
        [1] => {
            let discarded_bytes = u64::from_le_bytes(d.fixed()?);
            if discarded_bytes == 0 {
                return Err(d.error(DecodeErrorKind::InvalidValue).into());
            }
            Entry::RecoveredTail { discarded_bytes }
        }
        _ => return Err(d.error(DecodeErrorKind::InvalidValue).into()),
    };
    d.finish()?;
    Ok(LogRecord {
        anchor: Anchor { seq, head: digest },
        prev,
        entry,
    })
}

/// Where the inline body of a record lies in the front part of its encoding, by the record's own lengths. The part may
/// end before the body does. `None` when the record has no inline body, or the part does not reach it.
pub(crate) fn inline_body(part: &[u8]) -> Option<Range<usize>> {
    let mut at = 0;
    // The fields before the body: sequence, previous digest, kind, schema, stamp, rights, correction, form.
    for field in 0..8 {
        let content = span(part, at)?;
        if matches!(field, 2 | 7) && part.get(content.clone())? != [0] {
            return None;
        }
        at = content.end;
    }
    span(part, at).filter(|body| body.len() <= INLINE_LIMIT)
}

// The content of the length-prefixed field that begins at `at`, whether or not the bytes go on that far.
fn span(bytes: &[u8], at: usize) -> Option<Range<usize>> {
    let mut length = 0;
    for (i, &byte) in bytes.get(at..)?.iter().take(4).enumerate() {
        length |= usize::from(byte & 0x7f) << (7 * i);
        if byte < 0x80 {
            let start = at + i + 1;
            return Some(start..start + length);
        }
    }
    None
}
