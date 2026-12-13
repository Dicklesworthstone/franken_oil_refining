//! Provisional, self-contained ingest captures. Domain admission and grants live
//! in `forl-ingest`; this S0 record owns only the durable byte format.
//!
//! The payload is carried inside the journal body, so the ordinary journal/CAS
//! backup path retains it together with its provenance. No schema freeze or
//! publisher authenticity is implied by a successful decode.

use crate::{
    DecodeError, DecodeErrorKind, Decoder, Digest32, Encoder, SourceId, UtcInstant, VintageId,
};

pub const INGEST_CAPTURE_SCHEMA: &str = "forl.ingest.capture.v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaptureLag {
    Minutes(u64),
    Hours(u64),
    Days(u64),
    Months(u64),
    Years(u64),
    Unstated,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaptureAvailabilityBasis {
    PublisherTimestamp,
    ReleaseCalendar,
    Reconstructed { lag_upper: CaptureLag },
    FirstFetch,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CaptureAvailability {
    pub earliest: UtcInstant,
    pub latest: UtcInstant,
    pub basis: CaptureAvailabilityBasis,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaptureProvenance {
    ObservedRelease {
        release_label: String,
        evidence: Digest32,
        availability: CaptureAvailability,
    },
    FirstFetch {
        release_label: String,
    },
    ReconstructedLatest {
        stands_for: String,
        nominal: CaptureAvailability,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaptureFetch {
    pub route: String,
    pub fetched_utc: UtcInstant,
    pub http_status: u16,
    pub mirror: Option<String>,
    /// An opaque key reference, never the key itself.
    pub key_ref: Option<String>,
    pub terms_snapshot: Digest32,
    /// Recomputed from all fetch fields and the payload by the ingest reader.
    pub receipt: Digest32,
}

/// One admitted fetch, before republications are folded into a vintage ledger.
/// Strings are owned: the reader resolves parser identities against its installed
/// parser registry and never leaks strings to manufacture static identifiers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IngestCaptureRecord {
    pub source: SourceId,
    pub vintage: VintageId,
    pub parser_name: String,
    pub parser_version: String,
    pub admission_seq: u64,
    pub admission_head: Digest32,
    pub fetch: CaptureFetch,
    pub provenance: CaptureProvenance,
    pub supersedes: Option<VintageId>,
    pub payload: Vec<u8>,
}

impl IngestCaptureRecord {
    pub fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.field(&[1]);
        e.field(self.source.as_str().as_bytes());
        e.field(self.vintage.as_str().as_bytes());
        e.field(self.parser_name.as_bytes());
        e.field(self.parser_version.as_bytes());
        e.field(&self.admission_seq.to_le_bytes());
        e.field(self.admission_head.as_bytes());
        e.field(self.fetch.route.as_bytes());
        e.field(&self.fetch.fetched_utc.0.to_le_bytes());
        e.field(&self.fetch.http_status.to_le_bytes());
        encode_optional(&mut e, self.fetch.mirror.as_deref());
        encode_optional(&mut e, self.fetch.key_ref.as_deref());
        e.field(self.fetch.terms_snapshot.as_bytes());
        e.field(self.fetch.receipt.as_bytes());
        match &self.provenance {
            CaptureProvenance::ObservedRelease {
                release_label,
                evidence,
                availability,
            } => {
                e.field(&[0]);
                e.field(release_label.as_bytes());
                e.field(evidence.as_bytes());
                encode_availability(&mut e, *availability);
            }
            CaptureProvenance::FirstFetch { release_label } => {
                e.field(&[1]);
                e.field(release_label.as_bytes());
            }
            CaptureProvenance::ReconstructedLatest {
                stands_for,
                nominal,
            } => {
                e.field(&[2]);
                e.field(stands_for.as_bytes());
                encode_availability(&mut e, *nominal);
            }
        }
        encode_optional(&mut e, self.supersedes.as_ref().map(VintageId::as_str));
        e.field(&self.payload);
        e.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut d = Decoder::new(INGEST_CAPTURE_SCHEMA, bytes);
        if d.fixed::<1>()? != [1] {
            return Err(d.error(DecodeErrorKind::UnknownVersion));
        }
        let source =
            SourceId::parse(d.text()?).map_err(|_| d.error(DecodeErrorKind::InvalidValue))?;
        let vintage =
            VintageId::parse(d.text()?).map_err(|_| d.error(DecodeErrorKind::InvalidValue))?;
        let parser_name = nonempty(&mut d)?;
        let parser_version = nonempty(&mut d)?;
        let admission_seq = u64::from_le_bytes(d.fixed()?);
        if admission_seq == 0 {
            return Err(d.error(DecodeErrorKind::InvalidValue));
        }
        let admission_head = Digest32::from_bytes(d.fixed()?);
        let route = nonempty(&mut d)?;
        let fetched_utc = UtcInstant(i64::from_le_bytes(d.fixed()?));
        let http_status = u16::from_le_bytes(d.fixed()?);
        if !(200..300).contains(&http_status) {
            return Err(d.error(DecodeErrorKind::InvalidValue));
        }
        let mirror = decode_optional(&mut d)?;
        let key_ref = decode_optional(&mut d)?;
        let terms_snapshot = Digest32::from_bytes(d.fixed()?);
        let receipt = Digest32::from_bytes(d.fixed()?);
        let provenance = match d.fixed::<1>()? {
            [0] => {
                let release_label = nonempty(&mut d)?;
                let evidence = Digest32::from_bytes(d.fixed()?);
                let availability = decode_availability(&mut d)?;
                if availability.basis == CaptureAvailabilityBasis::FirstFetch {
                    return Err(d.error(DecodeErrorKind::InvalidValue));
                }
                CaptureProvenance::ObservedRelease {
                    release_label,
                    evidence,
                    availability,
                }
            }
            [1] => CaptureProvenance::FirstFetch {
                release_label: nonempty(&mut d)?,
            },
            [2] => CaptureProvenance::ReconstructedLatest {
                stands_for: nonempty(&mut d)?,
                nominal: decode_availability(&mut d)?,
            },
            _ => return Err(d.error(DecodeErrorKind::InvalidValue)),
        };
        let supersedes = decode_optional(&mut d)?
            .map(|s| VintageId::parse(&s).map_err(|_| d.error(DecodeErrorKind::InvalidValue)))
            .transpose()?;
        if supersedes.as_ref() == Some(&vintage) {
            return Err(d.error(DecodeErrorKind::InvalidValue));
        }
        let payload = d.field()?.to_vec();
        d.finish()?;
        Ok(Self {
            source,
            vintage,
            parser_name,
            parser_version,
            admission_seq,
            admission_head,
            fetch: CaptureFetch {
                route,
                fetched_utc,
                http_status,
                mirror,
                key_ref,
                terms_snapshot,
                receipt,
            },
            provenance,
            supersedes,
            payload,
        })
    }
}

fn nonempty(d: &mut Decoder<'_>) -> Result<String, DecodeError> {
    let text = d.text()?;
    if text.is_empty() {
        return Err(d.error(DecodeErrorKind::InvalidValue));
    }
    Ok(text.to_owned())
}

fn encode_optional(e: &mut Encoder, value: Option<&str>) {
    e.field(&[u8::from(value.is_some())]);
    if let Some(value) = value {
        e.field(value.as_bytes());
    }
}

fn decode_optional(d: &mut Decoder<'_>) -> Result<Option<String>, DecodeError> {
    match d.fixed::<1>()? {
        [0] => Ok(None),
        [1] => Ok(Some(d.text()?.to_owned())),
        _ => Err(d.error(DecodeErrorKind::InvalidValue)),
    }
}

fn encode_availability(e: &mut Encoder, value: CaptureAvailability) {
    e.field(&value.earliest.0.to_le_bytes());
    e.field(&value.latest.0.to_le_bytes());
    match value.basis {
        CaptureAvailabilityBasis::PublisherTimestamp => e.field(&[0]),
        CaptureAvailabilityBasis::ReleaseCalendar => e.field(&[1]),
        CaptureAvailabilityBasis::Reconstructed { lag_upper } => {
            e.field(&[2]);
            let (tag, count) = match lag_upper {
                CaptureLag::Minutes(n) => (0, Some(n)),
                CaptureLag::Hours(n) => (1, Some(n)),
                CaptureLag::Days(n) => (2, Some(n)),
                CaptureLag::Months(n) => (3, Some(n)),
                CaptureLag::Years(n) => (4, Some(n)),
                CaptureLag::Unstated => (5, None),
            };
            e.field(&[tag]);
            if let Some(n) = count {
                e.field(&n.to_le_bytes());
            }
        }
        CaptureAvailabilityBasis::FirstFetch => e.field(&[3]),
    }
}

fn decode_availability(d: &mut Decoder<'_>) -> Result<CaptureAvailability, DecodeError> {
    let earliest = UtcInstant(i64::from_le_bytes(d.fixed()?));
    let latest = UtcInstant(i64::from_le_bytes(d.fixed()?));
    if earliest > latest {
        return Err(d.error(DecodeErrorKind::InvalidValue));
    }
    let basis = match d.fixed::<1>()? {
        [0] => CaptureAvailabilityBasis::PublisherTimestamp,
        [1] => CaptureAvailabilityBasis::ReleaseCalendar,
        [2] => {
            let tag = d.fixed::<1>()?;
            let lag_upper = match tag {
                [5] => CaptureLag::Unstated,
                [0..=4] => {
                    let n = u64::from_le_bytes(d.fixed()?);
                    match tag {
                        [0] => CaptureLag::Minutes(n),
                        [1] => CaptureLag::Hours(n),
                        [2] => CaptureLag::Days(n),
                        [3] => CaptureLag::Months(n),
                        _ => CaptureLag::Years(n),
                    }
                }
                _ => return Err(d.error(DecodeErrorKind::InvalidValue)),
            };
            CaptureAvailabilityBasis::Reconstructed { lag_upper }
        }
        [3] => CaptureAvailabilityBasis::FirstFetch,
        _ => return Err(d.error(DecodeErrorKind::InvalidValue)),
    };
    Ok(CaptureAvailability {
        earliest,
        latest,
        basis,
    })
}
