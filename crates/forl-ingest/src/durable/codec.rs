//! Conversion between runtime evidence and the owned S0 capture schema.

use super::{CaptureProof, schema_error};
use crate::{
    AvailabilityBasis, AvailabilityEvidence, AvailabilityInterval, FetchReceipt, FetchSpec,
    IngestError, IngestVintage, ParserId, PayloadKind, ReleaseBasis, ReleaseEvidence,
    StoredPayload,
};
use forl_src::{
    CaptureAvailability, CaptureAvailabilityBasis, CaptureFetch, CaptureLag, CaptureProvenance,
    IngestCaptureRecord, KeyRef, LagBound,
};

pub(super) fn from_proof(
    stored: &StoredPayload,
    proof: CaptureProof<'_>,
    payload: Vec<u8>,
) -> Result<IngestCaptureRecord, IngestError> {
    let vintage = proof.vintage;
    let receipt = proof.receipt;
    if stored.source() != vintage.source()
        || stored.vintage() != vintage.vintage()
        || stored.receipt() != receipt.digest()
        || receipt.source() != vintage.source()
        || receipt.bytes() != vintage.bytes()
    {
        return Err(schema_error(
            "capture proof does not identify the admitted source, vintage and receipt",
        ));
    }
    let provenance = match vintage.payload() {
        PayloadKind::ObservedPayload {
            evidence: AvailabilityEvidence::Release { .. },
        } => {
            let release = proof
                .release
                .ok_or_else(|| schema_error("observed release lacks its evidence"))?;
            let available = release.bind(vintage.source(), &receipt.bytes())?;
            if available != vintage.availability()
                || release.release_label() != vintage.release_label()
            {
                return Err(schema_error("release evidence differs from the vintage"));
            }
            CaptureProvenance::ObservedRelease {
                release_label: release.release_label().to_owned(),
                evidence: release.evidence(),
                availability: encode_availability(available),
            }
        }
        PayloadKind::ObservedPayload {
            evidence: AvailabilityEvidence::FirstFetch { .. },
        } => {
            if proof.release.is_some() {
                return Err(schema_error(
                    "first-fetch capture cannot invent release evidence",
                ));
            }
            CaptureProvenance::FirstFetch {
                release_label: vintage.release_label().to_owned(),
            }
        }
        PayloadKind::ReconstructedLatest {
            stands_for,
            nominal,
            ..
        } => {
            if proof.release.is_some() {
                return Err(schema_error(
                    "a reconstructed latest value is not an observed release",
                ));
            }
            CaptureProvenance::ReconstructedLatest {
                stands_for: stands_for.clone(),
                nominal: encode_availability(*nominal),
            }
        }
    };
    let spec = receipt.spec();
    Ok(IngestCaptureRecord {
        source: vintage.source().clone(),
        vintage: vintage.vintage().clone(),
        parser_name: vintage.parser().name.to_owned(),
        parser_version: vintage.parser().version.to_owned(),
        admission_seq: stored.anchor().seq,
        admission_head: stored.anchor().head,
        fetch: CaptureFetch {
            route: spec.route.clone(),
            fetched_utc: spec.fetched_utc,
            http_status: spec.http_status,
            mirror: spec.mirror.clone(),
            key_ref: spec.key_ref.as_ref().map(|k| k.as_str().to_owned()),
            terms_snapshot: spec.terms_snapshot,
            receipt: receipt.digest(),
        },
        provenance,
        supersedes: vintage.supersedes().cloned(),
        payload,
    })
}

pub(super) fn restore(
    frame: &IngestCaptureRecord,
    parsers: &[ParserId],
) -> Result<(IngestVintage, FetchReceipt, Option<ReleaseEvidence>), IngestError> {
    let parser = parsers
        .iter()
        .copied()
        .find(|p| p.name == frame.parser_name && p.version == frame.parser_version)
        .ok_or_else(|| {
            schema_error(format!(
                "parser {}@{} is not installed",
                frame.parser_name, frame.parser_version,
            ))
        })?;
    let receipt = FetchReceipt::new(
        FetchSpec {
            source: frame.source.clone(),
            route: frame.fetch.route.clone(),
            fetched_utc: frame.fetch.fetched_utc,
            http_status: frame.fetch.http_status,
            mirror: frame.fetch.mirror.clone(),
            key_ref: frame
                .fetch
                .key_ref
                .as_deref()
                .map(KeyRef::parse)
                .transpose()
                .map_err(schema_error)?,
            terms_snapshot: frame.fetch.terms_snapshot,
        },
        &frame.payload,
    );
    if receipt.digest() != frame.fetch.receipt {
        return Err(schema_error(
            "stored fetch receipt does not match its fields and exact bytes",
        ));
    }
    let (mut vintage, release) = match &frame.provenance {
        CaptureProvenance::ObservedRelease {
            release_label,
            evidence,
            availability,
        } => {
            let basis = match decode_availability(*availability)?.basis() {
                AvailabilityBasis::PublisherTimestamp => ReleaseBasis::PublisherTimestamp,
                AvailabilityBasis::ReleaseCalendar => ReleaseBasis::ReleaseCalendar,
                AvailabilityBasis::Reconstructed { lag_upper } => {
                    ReleaseBasis::Reconstructed { lag_upper }
                }
                AvailabilityBasis::FirstFetch => {
                    return Err(schema_error("first-fetch is not release evidence"));
                }
            };
            let release = ReleaseEvidence::new(
                release_label,
                receipt.bytes(),
                *evidence,
                (availability.earliest, availability.latest),
                basis,
                None,
            )
            .ok_or_else(|| schema_error("invalid release availability interval"))?;
            let vintage =
                IngestVintage::observed(frame.vintage.clone(), &receipt, &release, parser)?;
            (vintage, Some(release))
        }
        CaptureProvenance::FirstFetch { release_label } => (
            IngestVintage::first_fetch(frame.vintage.clone(), &receipt, release_label, parser),
            None,
        ),
        CaptureProvenance::ReconstructedLatest {
            stands_for,
            nominal,
        } => (
            IngestVintage::reconstructed_latest(
                frame.vintage.clone(),
                &receipt,
                stands_for,
                decode_availability(*nominal)?,
                parser,
            ),
            None,
        ),
    };
    if let Some(previous) = &frame.supersedes {
        vintage = vintage.superseding(previous.clone());
    }
    Ok((vintage, receipt, release))
}

fn encode_availability(a: AvailabilityInterval) -> CaptureAvailability {
    CaptureAvailability {
        earliest: a.earliest(),
        latest: a.latest(),
        basis: match a.basis() {
            AvailabilityBasis::PublisherTimestamp => CaptureAvailabilityBasis::PublisherTimestamp,
            AvailabilityBasis::ReleaseCalendar => CaptureAvailabilityBasis::ReleaseCalendar,
            AvailabilityBasis::FirstFetch => CaptureAvailabilityBasis::FirstFetch,
            AvailabilityBasis::Reconstructed { lag_upper } => {
                CaptureAvailabilityBasis::Reconstructed {
                    lag_upper: match lag_upper {
                        LagBound::Minutes(n) => CaptureLag::Minutes(n),
                        LagBound::Hours(n) => CaptureLag::Hours(n),
                        LagBound::Days(n) => CaptureLag::Days(n),
                        LagBound::Months(n) => CaptureLag::Months(n),
                        LagBound::Years(n) => CaptureLag::Years(n),
                        LagBound::Unstated => CaptureLag::Unstated,
                    },
                }
            }
        },
    }
}

fn decode_availability(a: CaptureAvailability) -> Result<AvailabilityInterval, IngestError> {
    let basis = match a.basis {
        CaptureAvailabilityBasis::PublisherTimestamp => AvailabilityBasis::PublisherTimestamp,
        CaptureAvailabilityBasis::ReleaseCalendar => AvailabilityBasis::ReleaseCalendar,
        CaptureAvailabilityBasis::FirstFetch => AvailabilityBasis::FirstFetch,
        CaptureAvailabilityBasis::Reconstructed { lag_upper } => AvailabilityBasis::Reconstructed {
            lag_upper: match lag_upper {
                CaptureLag::Minutes(n) => LagBound::Minutes(n),
                CaptureLag::Hours(n) => LagBound::Hours(n),
                CaptureLag::Days(n) => LagBound::Days(n),
                CaptureLag::Months(n) => LagBound::Months(n),
                CaptureLag::Years(n) => LagBound::Years(n),
                CaptureLag::Unstated => LagBound::Unstated,
            },
        },
    };
    AvailabilityInterval::new(a.earliest, a.latest, basis)
        .ok_or_else(|| schema_error("reversed availability interval"))
}
