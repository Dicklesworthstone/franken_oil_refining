#![cfg(feature = "domain-types")]

use forl_types::{
    CaptureAvailability, CaptureAvailabilityBasis, CaptureFetch, CaptureLag, CaptureProvenance,
    DecodeErrorKind, Digest32, IngestCaptureRecord, SourceId, UtcInstant, VintageId,
};

fn fixture(provenance: CaptureProvenance) -> IngestCaptureRecord {
    IngestCaptureRecord {
        source: SourceId::parse("SRC:EIA-01").unwrap(),
        vintage: VintageId::parse("2025-01.r2").unwrap(),
        parser_name: "fixture-table".into(),
        parser_version: "1.0.0".into(),
        admission_seq: 7,
        admission_head: Digest32::from_bytes([1; 32]),
        fetch: CaptureFetch {
            route: "https://example.invalid/edition.csv".into(),
            fetched_utc: UtcInstant(300),
            http_status: 200,
            mirror: Some("official-archive".into()),
            key_ref: Some("eia".into()),
            terms_snapshot: Digest32::from_bytes([2; 32]),
            receipt: Digest32::from_bytes([3; 32]),
        },
        provenance,
        supersedes: Some(VintageId::parse("2025-01.r1").unwrap()),
        payload: b"period,value\n2025-01,91\n".to_vec(),
    }
}

fn roundtrip(record: &IngestCaptureRecord) {
    let bytes = record.encode();
    let decoded = IngestCaptureRecord::decode(&bytes).unwrap();
    assert_eq!(&decoded, record);
    assert_eq!(decoded.encode(), bytes);
}

#[test]
fn all_availability_bases_and_capture_kinds_roundtrip_without_normalization() {
    let bases = [
        CaptureAvailabilityBasis::PublisherTimestamp,
        CaptureAvailabilityBasis::ReleaseCalendar,
        CaptureAvailabilityBasis::Reconstructed {
            lag_upper: CaptureLag::Minutes(0),
        },
        CaptureAvailabilityBasis::Reconstructed {
            lag_upper: CaptureLag::Hours(1),
        },
        CaptureAvailabilityBasis::Reconstructed {
            lag_upper: CaptureLag::Days(u64::MAX),
        },
        CaptureAvailabilityBasis::Reconstructed {
            lag_upper: CaptureLag::Months(12),
        },
        CaptureAvailabilityBasis::Reconstructed {
            lag_upper: CaptureLag::Years(2),
        },
        CaptureAvailabilityBasis::Reconstructed {
            lag_upper: CaptureLag::Unstated,
        },
    ];
    for basis in bases {
        let availability = CaptureAvailability {
            earliest: UtcInstant(-10),
            latest: UtcInstant(10),
            basis,
        };
        roundtrip(&fixture(CaptureProvenance::ObservedRelease {
            release_label: "January preliminary".into(),
            evidence: Digest32::from_bytes([4; 32]),
            availability,
        }));
        roundtrip(&fixture(CaptureProvenance::ReconstructedLatest {
            stands_for: "January preliminary".into(),
            nominal: availability,
        }));
    }
    for mirror in [None, Some(String::new()), Some("mirror".into())] {
        let mut record = fixture(CaptureProvenance::FirstFetch {
            release_label: "release unknown".into(),
        });
        record.fetch.mirror = mirror;
        record.fetch.key_ref = None;
        record.supersedes = None;
        roundtrip(&record);
    }
    roundtrip(&fixture(CaptureProvenance::ReconstructedLatest {
        stands_for: "entire supported time axis".into(),
        nominal: CaptureAvailability {
            earliest: UtcInstant(i64::MIN),
            latest: UtcInstant(i64::MAX),
            basis: CaptureAvailabilityBasis::FirstFetch,
        },
    }));
}

#[test]
fn truncated_trailing_and_unknown_version_encodings_refuse() {
    let record = fixture(CaptureProvenance::FirstFetch {
        release_label: "unknown".into(),
    });
    let bytes = record.encode();
    for end in 0..bytes.len() {
        assert!(
            IngestCaptureRecord::decode(&bytes[..end]).is_err(),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert_eq!(
        IngestCaptureRecord::decode(&trailing).unwrap_err().kind,
        DecodeErrorKind::TrailingBytes
    );
    let mut version = bytes;
    version[1] = 2;
    assert_eq!(
        IngestCaptureRecord::decode(&version).unwrap_err().kind,
        DecodeErrorKind::UnknownVersion
    );
}

#[test]
fn impossible_release_and_identity_fields_are_not_normalized() {
    let original = fixture(CaptureProvenance::FirstFetch {
        release_label: "unknown".into(),
    });
    for mutate in [
        |r: &mut IngestCaptureRecord| r.admission_seq = 0,
        |r: &mut IngestCaptureRecord| r.fetch.http_status = 500,
        |r: &mut IngestCaptureRecord| r.parser_name.clear(),
        |r: &mut IngestCaptureRecord| r.supersedes = Some(r.vintage.clone()),
    ] {
        let mut record = original.clone();
        mutate(&mut record);
        assert!(IngestCaptureRecord::decode(&record.encode()).is_err());
    }
    for availability in [
        CaptureAvailability {
            earliest: UtcInstant(10),
            latest: UtcInstant(-10),
            basis: CaptureAvailabilityBasis::PublisherTimestamp,
        },
        CaptureAvailability {
            earliest: UtcInstant(10),
            latest: UtcInstant(10),
            basis: CaptureAvailabilityBasis::FirstFetch,
        },
    ] {
        let record = fixture(CaptureProvenance::ObservedRelease {
            release_label: "release".into(),
            evidence: Digest32::from_bytes([4; 32]),
            availability,
        });
        assert!(IngestCaptureRecord::decode(&record.encode()).is_err());
    }
}
