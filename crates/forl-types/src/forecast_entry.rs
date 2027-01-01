//! What the forecast ledger writes into its journal (§10.2, §62.3; BD-049). Provisional. Whether an entry is any good is
//! forl-ingest's to say; this S0 record owns only the bytes.
//!
//! A registration carries its body and its tokens as they are, because the tokens cover the body byte for byte, and
//! because a backup of the journal copies nothing that only an entry's content names.

use crate::{DecodeError, DecodeErrorKind, Decoder, Digest32, Encoder};

pub const FORECAST_LEDGER_SCHEMA: &str = "forl.forecast.ledger.v1";

/// One entry of the ledger.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForecastEntry {
    /// A file that registrations name by its digest: a frozen question set, or the ledger's format with its authorities.
    Document(Vec<u8>),
    Registration(StoredForecast),
}

/// A registration with everything that shows when it was there.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredForecast {
    /// The bytes that the tokens cover.
    pub body: Vec<u8>,
    /// What read them, as `name@version`, and the digest of what it read. Another reader reads them again.
    pub reader: String,
    pub typed: Digest32,
    /// The document that describes the time-stamping authorities.
    pub format: Digest32,
    /// What the verifiers found.
    pub envelope: Vec<u8>,
    /// The token of each authority, in the order of their names.
    pub tokens: Vec<(String, Vec<u8>)>,
}

impl ForecastEntry {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.field(FORECAST_LEDGER_SCHEMA.as_bytes());
        match self {
            Self::Document(bytes) => {
                e.field(b"document");
                e.field(bytes);
            }
            Self::Registration(forecast) => {
                e.field(b"registration");
                e.field(&forecast.body);
                e.field(forecast.reader.as_bytes());
                e.field(forecast.typed.as_bytes());
                e.field(forecast.format.as_bytes());
                e.field(&forecast.envelope);
                for (authority, token) in &forecast.tokens {
                    e.field(authority.as_bytes());
                    e.field(token);
                }
            }
        }
        e.into_bytes()
    }

    /// # Errors
    ///
    /// For another version, an empty part, and tokens that are not in the order of their authorities or stand there twice.
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut d = Decoder::new(FORECAST_LEDGER_SCHEMA, bytes);
        if d.field()? != FORECAST_LEDGER_SCHEMA.as_bytes() {
            return Err(d.error(DecodeErrorKind::UnknownVersion));
        }
        let entry = match d.field()? {
            b"document" => Self::Document(filled(&mut d)?.to_vec()),
            b"registration" => {
                let body = filled(&mut d)?.to_vec();
                let reader = text(&mut d)?;
                let typed = Digest32::from_bytes(d.fixed()?);
                let format = Digest32::from_bytes(d.fixed()?);
                let envelope = filled(&mut d)?.to_vec();
                let mut tokens: Vec<(String, Vec<u8>)> = Vec::new();
                while !d.is_empty() {
                    let authority = text(&mut d)?;
                    if tokens
                        .last()
                        .is_some_and(|(before, _)| *before >= authority)
                    {
                        return Err(d.error(DecodeErrorKind::InvalidValue));
                    }
                    tokens.push((authority, filled(&mut d)?.to_vec()));
                }
                Self::Registration(StoredForecast {
                    body,
                    reader,
                    typed,
                    format,
                    envelope,
                    tokens,
                })
            }
            _ => return Err(d.error(DecodeErrorKind::InvalidValue)),
        };
        d.finish()?;
        Ok(entry)
    }
}

fn filled<'a>(d: &mut Decoder<'a>) -> Result<&'a [u8], DecodeError> {
    let bytes = d.field()?;
    if bytes.is_empty() {
        return Err(d.error(DecodeErrorKind::InvalidValue));
    }
    Ok(bytes)
}

fn text(d: &mut Decoder<'_>) -> Result<String, DecodeError> {
    let text = d.text()?;
    if text.trim().is_empty() {
        return Err(d.error(DecodeErrorKind::InvalidValue));
    }
    Ok(text.to_owned())
}
