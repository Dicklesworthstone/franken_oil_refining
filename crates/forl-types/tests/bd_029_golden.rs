//! BD-029: golden codec vectors and structure-aware decode fuzzing over every canonical codec type BD-029 owns in
//! `forl-types`. BD-030's time types (`AxisStamp`, `QuadTemporalStamp`, `ClockDecl` and the instants) have their own
//! pinned golden stamp set in `tests/bd_030.rs`.
//!
//! `rows()` builds one fixed value per codec type (every variant of the small enums) and takes its canonical bytes.
//! - `golden_codec_vectors_are_pinned` compares each row's bytes with the pinned table below, then the table's own
//!   digest with `GOLDEN_TABLE_DIGEST`. The same test run on aarch64 and on x86-64 therefore shows the codec bytes are
//!   identical on both ISAs ("golden codec vectors are identical on both ISAs").
//! - `decoders_survive_structure_aware_mutation` mutates each row's valid bytes `MUTATIONS` times (bit flips, byte
//!   writes, truncation, insertion, deletion, and LEB128 length-prefix edits that keep the framing plausible) and
//!   asserts that no decoder panics and that whatever a decoder accepts is canonical: re-encoding the decoded value
//!   reproduces the input bytes exactly. A decoder that accepted two encodings of one value would fail here.
//!
//! No file or process access: this is an S0 crate's test (L-2).

use forl_types::*;
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};

struct Row {
    name: String,
    bytes: Vec<u8>,
    reencode: fn(&[u8]) -> Result<Vec<u8>, String>,
}

fn row<T: CanonicalRecord + PartialEq + std::fmt::Debug>(name: &str, value: T) -> Row {
    let bytes = value.encode();
    let back =
        T::decode(&bytes).unwrap_or_else(|e| panic!("{name}: its own bytes do not decode: {e}"));
    assert_eq!(back, value, "{name}: round trip");
    Row {
        name: name.to_owned(),
        bytes,
        reencode: |b| T::decode(b).map(|v| v.encode()).map_err(|e| e.to_string()),
    }
}

fn d(b: u8) -> Digest32 {
    Digest32::from_bytes([b; 32])
}

const PAYLOAD_112: &str = r#"{"code":"FORL-REF-112","key":"bare_grade_name","exit":3,
 "what":"card-0012 names crude 'medium sour' with no AssayRevision; grade names are not invariant assays (E066)",
 "fix":{"verb":"assay_show","args":{"grade":"medsour-17","as_of":"2025-03-14T06:00Z"},
        "cli":"forl observe assay-show --grade medsour-17 --as-of 2025-03-14T06:00Z"},
 "alternatives":[{"verb":"card_draft","args":{"assay":"medsour-17@rev3"},
                  "cli":"forl prepare card-draft --assay medsour-17@rev3 ...","why":"bind the batch's assay"}]}"#;

macro_rules! ids {
    ($rows:ident; $($ty:ident = $text:expr),* $(,)?) => {
        $( $rows.push(row(stringify!($ty), $ty::parse($text).unwrap_or_else(|e| panic!("{}: {e}", stringify!($ty))))); )*
    };
}

fn rows() -> Vec<Row> {
    let mut r = Vec::new();
    ids!(r;
        SiteUid = "SITE-000227",
        RegionId = "region-gulf",
        TenantId = "tenant-0",
        WorldId = "world-a",
        VintageId = "vintage-2026",
        ClockName = "plant-clock",
        CalendarRuleId = "us-business-days",
        SchemaId = "forl.fixture.widget",
        MocTriggerId = "moc-17",
        ValuationPolicyRef = "valuation-v1",
        TurnaroundId = "ta-2027-spring",
        SeatId = "seat-a",
        WallId = "wall-a",
        LicenceObligationId = "at:epa",
        SourceId = "SRC:EPA-21",
        UnitId = "SITE-000227/FCC-1",
        TankId = "SITE-000227/TK-101",
        SegClassId = "segclass-a",
        SecCik = "0000101778",
        EpaFrsRegistryId = "110041962873",
        EpaGhgrpFacilityId = "1001234",
        PhmsaOpid = "00001",
        EcccNpriId = "12345",
        EiaSiteId = "1234",
        DesignId = "design-a",
        SceFlagId = "pressure-boundary",
        ReferenceKind = "solver",
        SpeciesToken = "methane",
        PackId = "pack-a",
        PackIdText = "pack-a",
        UnitCardId = "card:fcc:l1:four-lump@1.0.0",
        PassportId = "PP-SITE-000227-FCC-1-riser",
        EpaEis = "12345678",
        EpaCamd = "3456",
        EcccGhgrpId = "G10001",
        FercCid = "C001234",
        QuebecSago = "12345678",
        EpaNpdes = "TX0001234",
    );
    r.push(row(
        "GradeToken",
        GradeToken::parse("grade:wcs-hardisty").unwrap(),
    ));
    for v in [Rung::L0, Rung::L1, Rung::L2, Rung::L3] {
        r.push(row(&format!("Rung::{v:?}"), v));
    }
    for v in [
        WoCriticality::Routine,
        WoCriticality::PsmMi,
        WoCriticality::SafetyCritical,
        WoCriticality::IndependentLayer,
    ] {
        r.push(row(&format!("WoCriticality::{v:?}"), v));
    }
    for v in [Stop::Budget, Stop::Cancelled] {
        r.push(row(&format!("Stop::{v:?}"), v));
    }
    for v in [
        DeterminismClass::C0ExactCrossIsa,
        DeterminismClass::C1SameIsaWorkerInv,
        DeterminismClass::C2FixedSchedule,
        DeterminismClass::C3Statistical,
        DeterminismClass::C4Uncontrolled,
    ] {
        r.push(row(&format!("DeterminismClass::{v:?}"), v));
    }
    for v in [HostScope::OneHost, HostScope::SameIsa, HostScope::CrossIsa] {
        r.push(row(&format!("HostScope::{v:?}"), v));
    }
    for v in [
        EncodingDeterminism::CanonicalBytes,
        EncodingDeterminism::CanonicalUpToOrder,
        EncodingDeterminism::Unspecified,
    ] {
        r.push(row(&format!("EncodingDeterminism::{v:?}"), v));
    }
    for v in [
        LaneTag::PublicObserved,
        LaneTag::ArchetypeSimulated,
        LaneTag::SyntheticTruth,
        LaneTag::PilotObserved,
    ] {
        r.push(row(&format!("LaneTag::{v:?}"), v));
    }
    for v in [KeyClass::NonDurableDev, KeyClass::Durable] {
        r.push(row(&format!("KeyClass::{v:?}"), v));
    }
    r.push(row(
        "SeatScope::Site",
        SeatScope::Site(SiteUid::parse("SITE-000227").unwrap()),
    ));
    r.push(row("SeatScope::Company", SeatScope::Company));
    let seats = BTreeSet::from([
        SeatId::parse("seat-a").unwrap(),
        SeatId::parse("seat-b").unwrap(),
    ]);
    for (n, v) in [
        ("Actor", AccessClass::Actor),
        ("SeatRestricted", AccessClass::SeatRestricted(seats)),
        ("CriticOnly", AccessClass::CriticOnly),
        ("EvaluationOnly", AccessClass::EvaluationOnly),
        ("Auditor", AccessClass::Auditor),
    ] {
        r.push(row(&format!("AccessClass::{n}"), v));
    }
    r.push(row(
        "SceFlags",
        SceFlags::new(BTreeSet::from([
            SceFlagId::parse("pressure-boundary").unwrap()
        ])),
    ));
    r.push(row("WorkUnits::zero", WorkUnits(0)));
    r.push(row("WorkUnits::max", WorkUnits(u64::MAX)));
    r.push(row("NoAuthorityFlags", NoAuthorityFlags::new()));
    let workers = WorkerInvariance::new(vec![8, 1, 4, 8], true, true, false).unwrap();
    r.push(row("WorkerInvariance", workers.clone()));
    r.push(row(
        "DeterminismClaim",
        DeterminismClaim {
            class: DeterminismClass::C1SameIsaWorkerInv,
            host: HostScope::SameIsa,
            workers,
            weakest: DependencyRef {
                kind: ReferenceKind::parse("solver").unwrap(),
                digest: d(1),
            },
            denominator: 10_000,
        },
    ));
    for (n, v) in [
        ("ExactRational", ComputationDeterminism::ExactRational),
        (
            "CertifiedInterval",
            ComputationDeterminism::CertifiedInterval,
        ),
        (
            "Float",
            ComputationDeterminism::Float(DeterminismClass::C3Statistical),
        ),
    ] {
        r.push(row(&format!("ComputationDeterminism::{n}"), v));
    }
    for (n, v) in [
        ("OneHost", RegenerationScope::OneHost),
        ("SameIsa", RegenerationScope::SameIsa),
        (
            "CrossIsa",
            RegenerationScope::CrossIsa {
                quantizer_proof: d(5),
            },
        ),
    ] {
        r.push(row(&format!("RegenerationScope::{n}"), v));
    }
    r.push(row(
        "ReplayInputScope",
        ReplayInputScope {
            frozen_inputs: vec![d(2), d(3)],
            transforms: vec![TransformRef {
                kind: ReferenceKind::parse("quantize").unwrap(),
                digest: d(4),
            }],
            regenerates_from: Some(RegenerationScope::SameIsa),
        },
    ));
    r.push(row(
        "UnitCardRef",
        UnitCardRef {
            id: UnitCardId::parse("card:fcc:l1:four-lump@1.0.0").unwrap(),
            digest: d(6),
        },
    ));
    r.push(row(
        "DependencyRef",
        DependencyRef {
            kind: ReferenceKind::parse("solver").unwrap(),
            digest: d(7),
        },
    ));
    r.push(row(
        "TransformRef",
        TransformRef {
            kind: ReferenceKind::parse("quantize").unwrap(),
            digest: d(8),
        },
    ));
    let mut rights = RightsLabel::default();
    rights.tenants.insert(TenantId::parse("tenant-0").unwrap());
    rights.walls.insert(WallId::parse("wall-a").unwrap());
    rights
        .licences
        .insert(LicenceObligationId::parse("at:epa").unwrap());
    rights
        .sources
        .insert(SourceId::parse("SRC:EPA-21").unwrap());
    r.push(row("RightsLabel", rights));
    r.push(row("RightsLabel::empty", RightsLabel::default()));
    r.push(row(
        "Refusal",
        Refusal::new(
            511,
            Some("strict_string_parse"),
            "forl-types",
            "golden".into(),
        )
        .unwrap(),
    ));
    r.push(row(
        "RefusalPayload",
        RefusalPayload::from_json(PAYLOAD_112).unwrap(),
    ));
    r
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The canonical bytes of every row, in `rows()` order. Generated once from this crate's encoders (2026-12-03) and
/// pinned: a change here is a wire-format change and needs a migration record, never a quiet re-pin.
const GOLDEN: [(&str, &str); 93] = [
    (
        "SiteUid",
        "0a666f726c2e69642e763107536974655569640b534954452d303030323237",
    ),
    (
        "RegionId",
        "0a666f726c2e69642e763108526567696f6e49640b726567696f6e2d67756c66",
    ),
    (
        "TenantId",
        "0a666f726c2e69642e76310854656e616e7449640874656e616e742d30",
    ),
    (
        "WorldId",
        "0a666f726c2e69642e763107576f726c64496407776f726c642d61",
    ),
    (
        "VintageId",
        "0a666f726c2e69642e76310956696e7461676549640c76696e746167652d32303236",
    ),
    (
        "ClockName",
        "0a666f726c2e69642e763109436c6f636b4e616d650b706c616e742d636c6f636b",
    ),
    (
        "CalendarRuleId",
        "0a666f726c2e69642e76310e43616c656e64617252756c6549641075732d627573696e6573732d64617973",
    ),
    (
        "SchemaId",
        "0a666f726c2e69642e763108536368656d61496413666f726c2e666978747572652e776964676574",
    ),
    (
        "MocTriggerId",
        "0a666f726c2e69642e76310c4d6f63547269676765724964066d6f632d3137",
    ),
    (
        "ValuationPolicyRef",
        "0a666f726c2e69642e76311256616c756174696f6e506f6c6963795265660c76616c756174696f6e2d7631",
    ),
    (
        "TurnaroundId",
        "0a666f726c2e69642e76310c5475726e61726f756e6449640e74612d323032372d737072696e67",
    ),
    (
        "SeatId",
        "0a666f726c2e69642e76310653656174496406736561742d61",
    ),
    (
        "WallId",
        "0a666f726c2e69642e76310657616c6c49640677616c6c2d61",
    ),
    (
        "LicenceObligationId",
        "0a666f726c2e69642e7631134c6963656e63654f626c69676174696f6e49640661743a657061",
    ),
    (
        "SourceId",
        "0a666f726c2e69642e763108536f7572636549640a5352433a4550412d3231",
    ),
    (
        "UnitId",
        "0a666f726c2e69642e763106556e6974496411534954452d3030303232372f4643432d31",
    ),
    (
        "TankId",
        "0a666f726c2e69642e76310654616e6b496412534954452d3030303232372f544b2d313031",
    ),
    (
        "SegClassId",
        "0a666f726c2e69642e76310a536567436c61737349640a736567636c6173732d61",
    ),
    (
        "SecCik",
        "0a666f726c2e69642e76310653656343696b0a30303030313031373738",
    ),
    (
        "EpaFrsRegistryId",
        "0a666f726c2e69642e763110457061467273526567697374727949640c313130303431393632383733",
    ),
    (
        "EpaGhgrpFacilityId",
        "0a666f726c2e69642e7631124570614768677270466163696c69747949640731303031323334",
    ),
    (
        "PhmsaOpid",
        "0a666f726c2e69642e76310950686d73614f706964053030303031",
    ),
    (
        "EcccNpriId",
        "0a666f726c2e69642e76310a456363634e7072694964053132333435",
    ),
    (
        "EiaSiteId",
        "0a666f726c2e69642e7631094569615369746549640431323334",
    ),
    (
        "DesignId",
        "0a666f726c2e69642e76310844657369676e49640864657369676e2d61",
    ),
    (
        "SceFlagId",
        "0a666f726c2e69642e763109536365466c616749641170726573737572652d626f756e64617279",
    ),
    (
        "ReferenceKind",
        "0a666f726c2e69642e76310d5265666572656e63654b696e6406736f6c766572",
    ),
    (
        "SpeciesToken",
        "0a666f726c2e69642e76310c53706563696573546f6b656e076d657468616e65",
    ),
    (
        "PackId",
        "0a666f726c2e69642e7631065061636b4964067061636b2d61",
    ),
    (
        "PackIdText",
        "0a666f726c2e69642e76310a5061636b496454657874067061636b2d61",
    ),
    (
        "UnitCardId",
        "0a666f726c2e69642e76310a556e69744361726449641b636172643a6663633a6c313a666f75722d6c756d7040312e302e30",
    ),
    (
        "PassportId",
        "0a666f726c2e69642e76310a50617373706f727449641a50502d534954452d3030303232372d4643432d312d7269736572",
    ),
    (
        "EpaEis",
        "0a666f726c2e69642e763106457061456973083132333435363738",
    ),
    (
        "EpaCamd",
        "0a666f726c2e69642e76310745706143616d640433343536",
    ),
    (
        "EcccGhgrpId",
        "0a666f726c2e69642e76310b456363634768677270496406473130303031",
    ),
    (
        "FercCid",
        "0a666f726c2e69642e763107466572634369640743303031323334",
    ),
    (
        "QuebecSago",
        "0a666f726c2e69642e76310a5175656265635361676f083132333435363738",
    ),
    (
        "EpaNpdes",
        "0a666f726c2e69642e7631084570614e7064657309545830303031323334",
    ),
    (
        "GradeToken",
        "0a666f726c2e69642e76310a4772616465546f6b656e1267726164653a7763732d6861726469737479",
    ),
    ("Rung::L0", "0c666f726c2e72756e672e76310100"),
    ("Rung::L1", "0c666f726c2e72756e672e76310101"),
    ("Rung::L2", "0c666f726c2e72756e672e76310102"),
    ("Rung::L3", "0c666f726c2e72756e672e76310103"),
    (
        "WoCriticality::Routine",
        "16666f726c2e776f2d637269746963616c6974792e76310100",
    ),
    (
        "WoCriticality::PsmMi",
        "16666f726c2e776f2d637269746963616c6974792e76310101",
    ),
    (
        "WoCriticality::SafetyCritical",
        "16666f726c2e776f2d637269746963616c6974792e76310102",
    ),
    (
        "WoCriticality::IndependentLayer",
        "16666f726c2e776f2d637269746963616c6974792e76310103",
    ),
    ("Stop::Budget", "0c666f726c2e73746f702e76310100"),
    ("Stop::Cancelled", "0c666f726c2e73746f702e76310101"),
    (
        "DeterminismClass::C0ExactCrossIsa",
        "19666f726c2e64657465726d696e69736d2d636c6173732e76310100",
    ),
    (
        "DeterminismClass::C1SameIsaWorkerInv",
        "19666f726c2e64657465726d696e69736d2d636c6173732e76310101",
    ),
    (
        "DeterminismClass::C2FixedSchedule",
        "19666f726c2e64657465726d696e69736d2d636c6173732e76310102",
    ),
    (
        "DeterminismClass::C3Statistical",
        "19666f726c2e64657465726d696e69736d2d636c6173732e76310103",
    ),
    (
        "DeterminismClass::C4Uncontrolled",
        "19666f726c2e64657465726d696e69736d2d636c6173732e76310104",
    ),
    (
        "HostScope::OneHost",
        "12666f726c2e686f73742d73636f70652e76310100",
    ),
    (
        "HostScope::SameIsa",
        "12666f726c2e686f73742d73636f70652e76310101",
    ),
    (
        "HostScope::CrossIsa",
        "12666f726c2e686f73742d73636f70652e76310102",
    ),
    (
        "EncodingDeterminism::CanonicalBytes",
        "1c666f726c2e656e636f64696e672d64657465726d696e69736d2e76310100",
    ),
    (
        "EncodingDeterminism::CanonicalUpToOrder",
        "1c666f726c2e656e636f64696e672d64657465726d696e69736d2e76310101",
    ),
    (
        "EncodingDeterminism::Unspecified",
        "1c666f726c2e656e636f64696e672d64657465726d696e69736d2e76310102",
    ),
    (
        "LaneTag::PublicObserved",
        "10666f726c2e6c616e652d7461672e76310100",
    ),
    (
        "LaneTag::ArchetypeSimulated",
        "10666f726c2e6c616e652d7461672e76310101",
    ),
    (
        "LaneTag::SyntheticTruth",
        "10666f726c2e6c616e652d7461672e76310102",
    ),
    (
        "LaneTag::PilotObserved",
        "10666f726c2e6c616e652d7461672e76310103",
    ),
    (
        "KeyClass::NonDurableDev",
        "11666f726c2e6b65792d636c6173732e76310100",
    ),
    (
        "KeyClass::Durable",
        "11666f726c2e6b65792d636c6173732e76310101",
    ),
    (
        "SeatScope::Site",
        "12666f726c2e736561742d73636f70652e763101000b534954452d303030323237",
    ),
    (
        "SeatScope::Company",
        "12666f726c2e736561742d73636f70652e76310101",
    ),
    (
        "AccessClass::Actor",
        "14666f726c2e6163636573732d636c6173732e76310100",
    ),
    (
        "AccessClass::SeatRestricted",
        "14666f726c2e6163636573732d636c6173732e763101010e06736561742d6106736561742d62",
    ),
    (
        "AccessClass::CriticOnly",
        "14666f726c2e6163636573732d636c6173732e76310102",
    ),
    (
        "AccessClass::EvaluationOnly",
        "14666f726c2e6163636573732d636c6173732e76310103",
    ),
    (
        "AccessClass::Auditor",
        "14666f726c2e6163636573732d636c6173732e76310104",
    ),
    (
        "SceFlags",
        "11666f726c2e7363652d666c6167732e7631121170726573737572652d626f756e64617279",
    ),
    (
        "WorkUnits::zero",
        "12666f726c2e776f726b2d756e6974732e7631080000000000000000",
    ),
    (
        "WorkUnits::max",
        "12666f726c2e776f726b2d756e6974732e763108ffffffffffffffff",
    ),
    (
        "NoAuthorityFlags",
        "14666f726c2e6e6f2d617574686f726974792e763101000100010001000100",
    ),
    (
        "WorkerInvariance",
        "19666f726c2e776f726b65722d696e76617269616e63652e763109020100020400020800010101010100",
    ),
    (
        "DeterminismClaim",
        "19666f726c2e64657465726d696e69736d2d636c61696d2e76311c19666f726c2e64657465726d696e69736d2d636c6173732e763101011512666f726c2e686f73742d73636f70652e763101012a19666f726c2e776f726b65722d696e76617269616e63652e7631090201000204000208000101010101003f16666f726c2e646570656e64656e63792d7265662e763106736f6c7665722001010101010101010101010101010101010101010101010101010101010101010410270000",
    ),
    (
        "ComputationDeterminism::ExactRational",
        "1f666f726c2e636f6d7075746174696f6e2d64657465726d696e69736d2e76310100",
    ),
    (
        "ComputationDeterminism::CertifiedInterval",
        "1f666f726c2e636f6d7075746174696f6e2d64657465726d696e69736d2e76310101",
    ),
    (
        "ComputationDeterminism::Float",
        "1f666f726c2e636f6d7075746174696f6e2d64657465726d696e69736d2e763101021c19666f726c2e64657465726d696e69736d2d636c6173732e76310103",
    ),
    (
        "RegenerationScope::OneHost",
        "1a666f726c2e726567656e65726174696f6e2d73636f70652e76310102",
    ),
    (
        "RegenerationScope::SameIsa",
        "1a666f726c2e726567656e65726174696f6e2d73636f70652e76310101",
    ),
    (
        "RegenerationScope::CrossIsa",
        "1a666f726c2e726567656e65726174696f6e2d73636f70652e76310100200505050505050505050505050505050505050505050505050505050505050505",
    ),
    (
        "ReplayInputScope",
        "1a666f726c2e7265706c61792d696e7075742d73636f70652e763142200202020202020202020202020202020202020202020202020202020202020202200303030303030303030303030303030303030303030303030303030303030303414015666f726c2e7472616e73666f726d2d7265662e7631087175616e74697a652004040404040404040404040404040404040404040404040404040404040404041d1a666f726c2e726567656e65726174696f6e2d73636f70652e76310101",
    ),
    (
        "UnitCardRef",
        "15666f726c2e756e69742d636172642d7265662e76311b636172643a6663633a6c313a666f75722d6c756d7040312e302e30200606060606060606060606060606060606060606060606060606060606060606",
    ),
    (
        "DependencyRef",
        "16666f726c2e646570656e64656e63792d7265662e763106736f6c766572200707070707070707070707070707070707070707070707070707070707070707",
    ),
    (
        "TransformRef",
        "15666f726c2e7472616e73666f726d2d7265662e7631087175616e74697a65200808080808080808080808080808080808080808080808080808080808080808",
    ),
    (
        "RightsLabel",
        "0e666f726c2e7269676874732e7631090874656e616e742d30070677616c6c2d61070661743a6570610b0a5352433a4550412d3231",
    ),
    (
        "RightsLabel::empty",
        "0e666f726c2e7269676874732e763100000000",
    ),
    (
        "Refusal",
        "010102ff011c6964656e7469666965725f6e6f745f7374726963745f737472696e6706696e707574730101137374726963745f737472696e675f706172736501050b666f726c2d696e676573740a666f726c2d7479706573200c737570706c795f696e707574126f726967696e616c5f746578745f63656c6c06676f6c64656e257265667573616c732e746f6d6c233531312f7374726963745f737472696e675f7061727365",
    ),
    (
        "RefusalPayload",
        "0101f0037b22636f6465223a22464f524c2d5245462d313132222c226b6579223a22626172655f67726164655f6e616d65222c2265786974223a332c2277686174223a22636172642d30303132206e616d657320637275646520276d656469756d20736f7572272077697468206e6f2041737361795265766973696f6e3b206772616465206e616d657320617265206e6f7420696e76617269616e742061737361797320284530363629222c22666978223a7b2276657262223a2261737361795f73686f77222c2261726773223a7b226772616465223a226d6564736f75722d3137222c2261735f6f66223a22323032352d30332d31345430363a30305a227d2c22636c69223a22666f726c206f6273657276652061737361792d73686f77202d2d6772616465206d6564736f75722d3137202d2d61732d6f6620323032352d30332d31345430363a30305a227d2c22616c7465726e617469766573223a5b7b2276657262223a22636172645f6472616674222c2261726773223a7b226173736179223a226d6564736f75722d31374072657633227d2c22636c69223a22666f726c207072657061726520636172642d6472616674202d2d6173736179206d6564736f75722d31374072657633202e2e2e222c22776879223a2262696e64207468652062617463682773206173736179227d5d7d",
    ),
];

/// `Digest32::of(GOLDEN_TAG, body)`, where `body` frames each row's name and bytes as canonical fields. Computed
/// independently (Python, LEB128 framing and `b3sum`) when the table was pinned.
const GOLDEN_TAG: &str = "forl.test.bd-029.golden.v1";
const GOLDEN_TABLE_DIGEST: &str =
    "f1803d3134d3340b072bc874187941d0af796aec009483a7deb1a96eed019faa";

#[test]
fn golden_codec_vectors_are_pinned() {
    let rows = rows();
    assert_eq!(rows.len(), GOLDEN.len(), "one pinned vector per row");
    let mut body = Encoder::new();
    for (r, (name, want)) in rows.iter().zip(GOLDEN) {
        assert_eq!(r.name, name, "row order");
        assert_eq!(hex(&r.bytes), want, "{name}: canonical bytes");
        body.field(r.name.as_bytes());
        body.field(&r.bytes);
    }
    let digest = Digest32::of(GOLDEN_TAG, &body.into_bytes()).to_string();
    println!("golden table digest {digest} over {} rows", rows.len());
    assert_eq!(digest, GOLDEN_TABLE_DIGEST, "the golden table's digest");
}

const MUTATIONS: usize = 10_000;

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// One structure-aware edit. Length-prefix edits target single-byte LEB128 lengths, so the framing stays plausible and
/// the decoder's field and domain checks are reached, not only its first length read.
fn mutate(rng: &mut XorShift, seed: &[u8]) -> Vec<u8> {
    let mut b = seed.to_vec();
    for _ in 0..1 + rng.below(3) {
        let n = b.len();
        match rng.below(8) {
            0 if n > 0 => {
                let i = rng.below(n);
                b[i] ^= 1 << rng.below(8);
            }
            1 if n > 0 => {
                let i = rng.below(n);
                b[i] = rng.next() as u8;
            }
            2 => b.truncate(rng.below(n + 1)),
            3 => {
                let i = rng.below(n + 1);
                b.insert(i, rng.next() as u8);
            }
            4 if n > 0 => {
                let i = rng.below(n);
                b.remove(i);
            }
            5 if n > 0 => {
                let i = rng.below(n);
                if b[i] < 0x7f {
                    b[i] = if rng.below(2) == 0 {
                        b[i] + 1
                    } else {
                        b[i].saturating_sub(1)
                    };
                }
            }
            6 if n > 1 => {
                let i = rng.below(n);
                let j = i + 1 + rng.below(n - i);
                let slice = b[i..j.min(n)].to_vec();
                let at = rng.below(b.len() + 1);
                b.splice(at..at, slice);
            }
            _ if n > 0 => {
                let i = rng.below(n);
                b[i] = [0x00, 0x7f, 0x80, 0xff][rng.below(4)];
            }
            _ => b.push(rng.next() as u8),
        }
    }
    b
}

#[test]
fn decoders_survive_structure_aware_mutation() {
    let mut failures = Vec::new();
    let mut accepted_total = 0usize;
    for (k, r) in rows().iter().enumerate() {
        let mut rng = XorShift(0x9E37_79B9_7F4A_7C15 ^ (k as u64 + 1));
        let mut accepted = 0usize;
        for _ in 0..MUTATIONS {
            let input = mutate(&mut rng, &r.bytes);
            match catch_unwind(AssertUnwindSafe(|| (r.reencode)(&input))) {
                Err(_) => failures.push(format!("{}: decoder panicked on {}", r.name, hex(&input))),
                Ok(Ok(re)) if re != input => failures.push(format!(
                    "{}: accepted a non-canonical encoding {} (re-encodes as {})",
                    r.name,
                    hex(&input),
                    hex(&re)
                )),
                Ok(Ok(_)) => accepted += 1,
                Ok(Err(_)) => {}
            }
        }
        accepted_total += accepted;
        if failures.len() > 20 {
            break;
        }
    }
    println!(
        "{} rows x {MUTATIONS} mutations; {accepted_total} mutants decoded, each canonical",
        GOLDEN.len()
    );
    assert!(
        failures.is_empty(),
        "{} failure(s), first: {:#?}",
        failures.len(),
        &failures[..failures.len().min(5)]
    );
}
