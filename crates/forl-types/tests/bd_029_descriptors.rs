#![cfg(feature = "domain-types")]

use forl_types::*;
use std::{collections::BTreeSet, fmt::Debug};

fn roundtrip<T: CanonicalRecord + Eq + Debug>(value: T) {
    let bytes = value.encode();
    assert_eq!(T::decode(&bytes).unwrap(), value);
    assert_eq!(T::decode(&bytes).unwrap().encode(), bytes);
    let mut trailing = bytes;
    trailing.push(0);
    assert!(T::decode(&trailing).is_err());
}

fn record(schema: &str, fields: &[&[u8]]) -> Vec<u8> {
    let mut wire = Encoder::new();
    wire.field(schema.as_bytes());
    for field in fields {
        wire.field(field);
    }
    wire.into_bytes()
}

#[test]
fn no_authority_is_hard_false_in_memory_and_on_every_wire_field() {
    let flags = NoAuthorityFlags::new();
    assert!(!flags.execution_authorized());
    assert!(!flags.regulatory_compliance_claim());
    assert!(!flags.product_release_authorized());
    assert_eq!(
        flags.to_string(),
        "execution_authorized=false regulatory_compliance_claim=false product_release_authorized=false mechanical_integrity_signoff=false moc_approved=false"
    );
    assert!(!flags.mechanical_integrity_signoff());
    assert!(!flags.moc_approved());
    assert_eq!(flags, NoAuthorityFlags::default());
    assert_eq!(
        flags.encode(),
        b"\x14forl.no-authority.v1\x01\0\x01\0\x01\0\x01\0\x01\0"
    );
    roundtrip(flags);
    for position in 0..5 {
        for invalid in [1, 2, 255] {
            let mut fields = [[0u8]; 5];
            fields[position][0] = invalid;
            let refs: Vec<&[u8]> = fields.iter().map(|value| value.as_slice()).collect();
            let wire = record("forl.no-authority.v1", &refs);
            assert_eq!(NoAuthorityFlags::decode(&wire).unwrap_err().code(), 902);
        }
    }
    for cut in 0..flags.encode().len() {
        assert!(NoAuthorityFlags::decode(&flags.encode()[..cut]).is_err());
    }
}

#[test]
fn deterministic_descriptors_retain_claim_and_regeneration_evidence() {
    assert!(HostScope::OneHost < HostScope::SameIsa && HostScope::SameIsa < HostScope::CrossIsa);
    assert_eq!(
        HostScope::CrossIsa.encode(),
        b"\x12forl.host-scope.v1\x01\x02"
    );
    let workers = WorkerInvariance::new(vec![8, 1, 4, 8], true, true, false).unwrap();
    assert_eq!(workers.tested(), &[1, 4, 8]);
    let claim = DeterminismClaim {
        class: DeterminismClass::C1SameIsaWorkerInv,
        host: HostScope::SameIsa,
        workers,
        weakest: DependencyRef {
            kind: ReferenceKind::parse("solver").unwrap(),
            digest: Digest32::from_bytes([1; 32]),
        },
        denominator: 10_000,
    };
    roundtrip(claim.clone());
    let snapshot = Verified::new(claim.clone());
    let mut changed = claim;
    changed.denominator += 1;
    assert!(matches!(
        Verified::<DeterminismClaim>::from_wire(snapshot.id(), &changed.encode()),
        Err(EnvelopeError::Identity(_))
    ));
    let mut replay = ReplayInputScope {
        frozen_inputs: vec![Digest32::from_bytes([2; 32]), Digest32::from_bytes([3; 32])],
        transforms: vec![TransformRef {
            kind: ReferenceKind::parse("quantize").unwrap(),
            digest: Digest32::from_bytes([4; 32]),
        }],
        regenerates_from: None,
    };
    let frozen_bytes = replay.encode();
    roundtrip(replay.clone());
    assert_eq!(
        ReplayInputScope::decode(&frozen_bytes)
            .unwrap()
            .regenerates_from,
        None
    );
    for scope in [
        RegenerationScope::OneHost,
        RegenerationScope::SameIsa,
        RegenerationScope::CrossIsa {
            quantizer_proof: Digest32::from_bytes([5; 32]),
        },
    ] {
        replay.regenerates_from = Some(scope);
        assert_ne!(replay.encode(), frozen_bytes);
        roundtrip(replay.clone());
    }
    assert_ne!(
        RegenerationScope::CrossIsa {
            quantizer_proof: Digest32::from_bytes([5; 32])
        }
        .encode(),
        RegenerationScope::CrossIsa {
            quantizer_proof: Digest32::from_bytes([6; 32])
        }
        .encode()
    );
}

#[test]
fn worker_evidence_rejects_zero_duplicate_and_unsorted_wire_counts() {
    assert!(WorkerInvariance::new(vec![0, 1], false, false, false).is_err());
    roundtrip(WorkerInvariance::new(vec![], false, false, false).unwrap());
    for counts in [vec![0u16], vec![1, 1], vec![8, 1]] {
        let mut nested = Encoder::new();
        for count in counts {
            nested.field(&count.to_le_bytes());
        }
        let wire = record(
            "forl.worker-invariance.v1",
            &[&nested.into_bytes(), &[0], &[0], &[0]],
        );
        assert!(WorkerInvariance::decode(&wire).is_err());
    }
    let wire = record("forl.worker-invariance.v1", &[&[], &[2], &[0], &[0]]);
    assert!(WorkerInvariance::decode(&wire).is_err());
}

#[test]
fn all_lane_access_and_computation_variants_use_strict_records() {
    for lane in [
        LaneTag::PublicObserved,
        LaneTag::ArchetypeSimulated,
        LaneTag::SyntheticTruth,
        LaneTag::PilotObserved,
    ] {
        roundtrip(lane);
    }
    for class in [
        DeterminismClass::C0ExactCrossIsa,
        DeterminismClass::C1SameIsaWorkerInv,
        DeterminismClass::C2FixedSchedule,
        DeterminismClass::C3Statistical,
        DeterminismClass::C4Uncontrolled,
    ] {
        roundtrip(class);
    }
    for class in [
        EncodingDeterminism::CanonicalBytes,
        EncodingDeterminism::CanonicalUpToOrder,
        EncodingDeterminism::Unspecified,
    ] {
        roundtrip(class);
    }
    for class in [
        ComputationDeterminism::ExactRational,
        ComputationDeterminism::CertifiedInterval,
        ComputationDeterminism::Float(DeterminismClass::C3Statistical),
    ] {
        roundtrip(class);
    }
    for rung in [Rung::L0, Rung::L1, Rung::L2, Rung::L3] {
        roundtrip(rung);
    }
    for criticality in [
        WoCriticality::Routine,
        WoCriticality::PsmMi,
        WoCriticality::SafetyCritical,
        WoCriticality::IndependentLayer,
    ] {
        roundtrip(criticality);
    }
    for class in [KeyClass::NonDurableDev, KeyClass::Durable] {
        roundtrip(class);
    }
    let seats = BTreeSet::from([
        SeatId::parse("seat-a").unwrap(),
        SeatId::parse("seat-b").unwrap(),
    ]);
    for access in [
        AccessClass::Actor,
        AccessClass::SeatRestricted(seats),
        AccessClass::CriticOnly,
        AccessClass::EvaluationOnly,
        AccessClass::Auditor,
    ] {
        roundtrip(access);
    }
    roundtrip(SeatScope::Site(SiteUid::parse("SITE-000227").unwrap()));
    roundtrip(SeatScope::Company);
    roundtrip(SceFlags::new(BTreeSet::from([SceFlagId::parse(
        "pressure-boundary",
    )
    .unwrap()])));
    roundtrip(WorkUnits(u64::MAX));
    roundtrip(Stop::Budget);
    roundtrip(Stop::Cancelled);
    assert!(LaneTag::decode(&record("forl.lane-tag.v1", &[&[4]])).is_err());
    assert!(LaneTag::decode(&record("forl.lane-tag.v2", &[&[0]])).is_err());
    for values in [["seat-b", "seat-a"], ["seat-a", "seat-a"]] {
        let mut seats = Encoder::new();
        for value in values {
            seats.field(value.as_bytes());
        }
        assert!(
            AccessClass::decode(&record(
                "forl.access-class.v1",
                &[&[1], &seats.into_bytes()]
            ))
            .is_err()
        );
    }
}

fn label(mask: u64) -> RightsLabel {
    let mut value = RightsLabel::default();
    for n in 0..4 {
        if mask & (1 << n) != 0 {
            value
                .tenants
                .insert(TenantId::parse(&format!("tenant-{n}")).unwrap());
        }
        if mask & (1 << (n + 4)) != 0 {
            value
                .walls
                .insert(WallId::parse(&format!("wall-{n}")).unwrap());
        }
        if mask & (1 << (n + 8)) != 0 {
            value
                .licences
                .insert(LicenceObligationId::parse(&format!("licence-{n}")).unwrap());
        }
        if mask & (1 << (n + 12)) != 0 {
            value
                .sources
                .insert(SourceId::parse(&format!("SRC:EIA-{n}")).unwrap());
        }
    }
    value
}

#[test]
fn ten_thousand_derived_rights_labels_never_drop_any_axis() {
    let mut seed = 0x29_2026_u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        seed >> 32
    };
    for _ in 0..10_000 {
        let a = label(draw());
        let b = label(draw());
        let c = label(draw());
        let union = RightsLabel::union([&a, &b]);
        for input in [&a, &b] {
            assert!(input.tenants.is_subset(&union.tenants));
            assert!(input.walls.is_subset(&union.walls));
            assert!(input.licences.is_subset(&union.licences));
            assert!(input.sources.is_subset(&union.sources));
        }
        assert_eq!(union, RightsLabel::union([&b, &a]));
        assert_eq!(RightsLabel::union([&a, &a]), a);
        assert_eq!(
            RightsLabel::union([&union, &c]),
            RightsLabel::union([&a, &RightsLabel::union([&b, &c])])
        );
        assert_eq!(RightsLabel::decode(&union.encode()).unwrap(), union);
    }
}

#[test]
fn s0_guard_and_work_meter_remain_object_safe() {
    struct Meter(u64);
    impl WorkMeter for Meter {
        fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
            self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
            Ok(())
        }
        fn remaining(&self) -> WorkUnits {
            WorkUnits(self.0)
        }
    }
    struct Guard;
    impl GuardCheck for Guard {
        fn check(&self, lane: LaneTag, rights: &RightsLabel) -> GuardVerdict {
            if lane == LaneTag::PublicObserved && rights.tenants.is_empty() {
                GuardVerdict::Pass
            } else {
                GuardVerdict::Refused {
                    reason: "lane or tenant restriction".into(),
                }
            }
        }
    }
    let mut meter = Meter(10);
    let interface: &mut dyn WorkMeter = &mut meter;
    interface.charge(WorkUnits(7)).unwrap();
    assert_eq!(interface.charge(WorkUnits(4)), Err(Stop::Budget));
    assert_eq!(interface.remaining(), WorkUnits(3));
    let guard: &dyn GuardCheck = &Guard;
    assert_eq!(
        guard.check(LaneTag::PublicObserved, &RightsLabel::default()),
        GuardVerdict::Pass
    );
    assert!(matches!(
        guard.check(LaneTag::PilotObserved, &RightsLabel::default()),
        GuardVerdict::Refused { .. }
    ));
}

#[test]
fn hostile_descriptor_bytes_never_panic_or_silently_canonicalize() {
    let mut seed = 29u64;
    for length in 0..128 {
        for _ in 0..16 {
            let bytes: Vec<u8> = (0..length)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    seed as u8
                })
                .collect();
            if let Ok(value) = NoAuthorityFlags::decode(&bytes) {
                assert_eq!(value.encode(), bytes);
            }
            if let Ok(value) = ReplayInputScope::decode(&bytes) {
                assert_eq!(value.encode(), bytes);
            }
            if let Ok(value) = DeterminismClaim::decode(&bytes) {
                assert_eq!(value.encode(), bytes);
            }
            if let Ok(value) = AccessClass::decode(&bytes) {
                assert_eq!(value.encode(), bytes);
            }
            if let Ok(value) = SecCik::decode(&bytes) {
                assert_eq!(value.encode(), bytes);
            }
        }
    }
}
