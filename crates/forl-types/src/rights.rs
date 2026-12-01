use crate::{
    DecodeError, DecodeErrorKind, Decoder, Encoder, IdError, LicenceObligationId, SourceId,
    TenantId, WallId,
};
use std::{collections::BTreeSet, fmt, str::FromStr};

/// Catalogue-free derivation. Every axis uses set union, including provenance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RightsLabel {
    pub tenants: BTreeSet<TenantId>,
    pub walls: BTreeSet<WallId>,
    pub licences: BTreeSet<LicenceObligationId>,
    pub sources: BTreeSet<SourceId>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RightsDecodeError {
    Encoding(DecodeError),
    Identifier(IdError),
}

impl fmt::Display for RightsDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encoding(err) => err.fmt(f),
            Self::Identifier(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for RightsDecodeError {}

impl From<DecodeError> for RightsDecodeError {
    fn from(error: DecodeError) -> Self {
        Self::Encoding(error)
    }
}

const SCHEMA: &str = "forl.rights.v1";

impl RightsLabel {
    pub fn union<'a>(inputs: impl IntoIterator<Item = &'a Self>) -> Self {
        let mut result = Self::default();
        for label in inputs {
            result.tenants.extend(label.tenants.iter().cloned());
            result.walls.extend(label.walls.iter().cloned());
            result.licences.extend(label.licences.iter().cloned());
            result.sources.extend(label.sources.iter().cloned());
        }
        result
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut record = Encoder::new();
        record.field(SCHEMA.as_bytes());
        for set in [
            encode_set(self.tenants.iter().map(TenantId::as_str)),
            encode_set(self.walls.iter().map(WallId::as_str)),
            encode_set(self.licences.iter().map(LicenceObligationId::as_str)),
            encode_set(self.sources.iter().map(SourceId::as_str)),
        ] {
            record.field(&set);
        }
        record.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, RightsDecodeError> {
        let mut record = Decoder::new(SCHEMA, bytes);
        if record.text()? != SCHEMA {
            return Err(record.error(DecodeErrorKind::UnknownVersion).into());
        }
        let label = Self {
            tenants: decode_set(record.field()?)?,
            walls: decode_set(record.field()?)?,
            licences: decode_set(record.field()?)?,
            sources: decode_set(record.field()?)?,
        };
        record.finish()?;
        Ok(label)
    }
}

fn encode_set<'a>(items: impl Iterator<Item = &'a str>) -> Vec<u8> {
    let mut fields = Encoder::new();
    for item in items {
        fields.field(item.as_bytes());
    }
    fields.into_bytes()
}

fn decode_set<T: FromStr<Err = IdError> + Ord>(
    bytes: &[u8],
) -> Result<BTreeSet<T>, RightsDecodeError> {
    let mut values = BTreeSet::new();
    let mut fields = Decoder::new(SCHEMA, bytes);
    while !fields.is_empty() {
        let value: T = fields
            .text()?
            .parse()
            .map_err(RightsDecodeError::Identifier)?;
        if values.last().is_some_and(|last| last >= &value) {
            return Err(fields.error(DecodeErrorKind::InvalidValue).into());
        }
        values.insert(value);
    }
    Ok(values)
}
