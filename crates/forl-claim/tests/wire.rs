//! A claim as bytes (BD-046; INV-RET-15, PO-RET-07): each value survives the way, and nothing else is read from it.

use forl_claim::{
    Claim, ClaimBody, ClaimError, ClaimId, ClaimKind, ClaimOrigin, ClaimPayload, ClaimWire,
    EdgeKind, EpistemicTag, EventObservationClass, EvidenceLane, IntervalKind, LaneSet, Nobody,
    Representation, Statement, SubjectWorld, Vouch,
};
use forl_qty::{Additivity, BlendRuleCardId, ExtBy, ShrinkageCardId, WeightBasis};
use forl_types::{
    AxisStamp, C1Float, DecodeErrorKind, Digest32, Encoder, QuadTemporalStamp, Refusal,
    RightsLabel, TenantId, TimeAxis, UtcInstant,
};

/// A store that holds every record and issued every claim.
struct Store;

impl Vouch for Store {
    fn has_record(&self, _record: Digest32, _subject: &str) -> bool {
        true
    }

    fn issued(&self, _claim: ClaimId) -> bool {
        true
    }
}

fn digest(name: &str) -> Digest32 {
    Digest32::of("forl.test.wire.v1", name.as_bytes())
}

fn says<T: ClaimPayload>(value: T, additivity: Additivity) -> Statement<T> {
    let at = UtcInstant;
    let time =
        QuadTemporalStamp::new(TimeAxis::Utc, (at(0), at(9)), None, at(12), at(12), None).unwrap();
    Statement {
        subject: "SITE-000001/FCC-1".into(),
        prop_key: "conv".into(),
        support: "day".into(),
        additivity,
        value,
        epistemic: EpistemicTag::Estimated,
        validity_box: "box-1".into(),
        rights: RightsLabel::default(),
        authority: "test".into(),
        time: AxisStamp::Utc(time),
        supersedes: Some(ClaimId(digest("the claim before"))),
    }
}

/// A claim in which every field that can be empty is filled.
fn full<T: ClaimPayload>(value: T, additivity: Additivity) -> Claim<T> {
    let origin = ClaimOrigin::InstrumentOrLabQa {
        record: digest("a laboratory's sheet"),
        lane: EvidenceLane::PilotObserved,
        subject: SubjectWorld::Real("SITE-000001".into()),
        observation_class: Some(EventObservationClass::ReportedDisclosure),
        pilot_tenant: Some(TenantId::parse("tenant-a").unwrap()),
    };
    Claim::from_origin(origin, says(value, additivity), None, &Store).unwrap()
}

fn round<T: ClaimPayload + std::fmt::Debug>(claim: &Claim<T>) {
    let bytes = claim.to_wire().encode();
    let wire = ClaimWire::decode(&bytes).unwrap();
    assert_eq!(wire.encode(), bytes);
    assert_eq!(&Claim::from_wire(&wire, &Store).unwrap(), claim);
}

#[test]
fn every_value_and_every_tag_survives_the_way() {
    let shrinkage = ShrinkageCardId::parse("shrink:mpms-12-3").unwrap();
    let rule = BlendRuleCardId::parse("blend:rvp").unwrap();
    for additivity in [
        Additivity::Extensive { by: ExtBy::Mass },
        Additivity::Extensive { by: ExtBy::Moles },
        Additivity::Extensive { by: ExtBy::Energy },
        Additivity::StdVolume { shrinkage },
        Additivity::IntensiveWeighted {
            basis: WeightBasis::MassFraction,
        },
        Additivity::IntensiveWeighted {
            basis: WeightBasis::MoleFraction,
        },
        Additivity::IntensiveWeighted {
            basis: WeightBasis::VolumeFraction,
        },
        Additivity::NonAdditive { rule },
        Additivity::Refuse,
    ] {
        round(&full(700_i64, additivity));
    }
    round(&full(i128::MIN, Additivity::Refuse));
    round(&full("ULSD, süß".to_owned(), Additivity::Refuse));
    round(&full(C1Float::new(-0.0), Additivity::Refuse));

    let what = "no assay of this crude".to_owned();
    let refusal = Refusal::new(212, Some("assay_missing"), "forl-claim", what).unwrap();
    let level = C1Float::new(0.8);
    let interval = |kind| Representation::Interval {
        lo: 60_i64,
        hi: 80,
        kind,
    };
    for value in [
        Representation::Ensemble {
            index: "worlds-7".into(),
            artifact: digest("draws"),
        },
        Representation::Quantiles(vec![(C1Float::new(0.1), 60), (level, 74)]),
        interval(IntervalKind::Enclosure),
        interval(IntervalKind::Credible { level }),
        interval(IntervalKind::Conformal {
            level,
            calibration: digest("calibration"),
        }),
        interval(IntervalKind::Manski),
        Representation::Category("ULSD".into()),
        Representation::Projected {
            value: 74,
            policy: "P50".into(),
            of: ClaimId(digest("the whole")),
        },
        Representation::Refused(refusal),
    ] {
        round(&full(value, Additivity::Refuse));
    }

    // Inputs along every edge that a model can have, and lanes of two worlds.
    let read = full(700_i64, Additivity::Refuse);
    let edges = EdgeKind::ALL
        .into_iter()
        .filter(|edge| *edge != EdgeKind::Calibration);
    let model = ClaimOrigin::ModelKernel {
        inputs: edges.map(|edge| read.parent(edge)).collect(),
        subject: SubjectWorld::Synthetic("world-7".into()),
        kind: ClaimKind::Forecast,
        lanes: LaneSet::singleton(EvidenceLane::SyntheticTruth),
        pilot_tenant: None,
    };
    let model = Claim::from_origin(model, says(1_i64, Additivity::Refuse), None, &Store).unwrap();
    assert_eq!(model.body().inputs.len(), 6);
    round(&model);
}

/// The wire of a changed body, with the digest that belongs to it.
fn sent(body: Vec<u8>) -> ClaimWire {
    ClaimWire {
        id: ClaimId(Digest32::of("forl.claim.v1", &body)),
        evidence_class: None,
        body,
    }
}

fn read(wire: &ClaimWire) -> Result<Claim<i64>, ClaimError> {
    Claim::from_wire(wire, &Store)
}

#[test]
fn bytes_that_are_no_claim_are_refused_even_with_the_right_digest() {
    let claim = full(700_i64, Additivity::Refuse);
    let body = claim.body().canonical_bytes();
    let undecodable = |body: Vec<u8>| match read(&sent(body)) {
        Err(ClaimError::Undecodable(error)) => error.kind,
        other => panic!("{other:?}"),
    };
    let mut longer = body.clone();
    longer.push(0);
    assert_eq!(undecodable(longer), DecodeErrorKind::TrailingBytes);
    assert_eq!(undecodable(Vec::new()), DecodeErrorKind::Truncated);
    for cut in 0..body.len() {
        undecodable(body[..cut].to_vec());
    }
    // Another schema, and another type of value.
    let mut other = Encoder::new();
    other.field(b"forl.claim.v2");
    assert_eq!(
        undecodable(other.into_bytes()),
        DecodeErrorKind::UnknownVersion
    );
    let text = full("ULSD".to_owned(), Additivity::Refuse).to_wire();
    assert!(matches!(read(&text), Err(ClaimError::Undecodable(_))));

    // A body that nobody can derive: its inputs are out of order, or one stands in it twice.
    let changed = |change: fn(&mut ClaimBody<i64>)| {
        let mut body = claim.body().clone();
        body.inputs = ["a", "b"]
            .map(|name| (EdgeKind::Review, ClaimId(digest(name))))
            .to_vec();
        body.inputs.sort_unstable();
        change(&mut body);
        read(&sent(body.canonical_bytes()))
    };
    assert!(changed(|_| {}).is_ok());
    assert!(changed(|body| body.inputs.reverse()).is_err());
    assert!(changed(|body| body.inputs[1] = body.inputs[0]).is_err());

    // The envelope itself.
    let wire = claim.to_wire().encode();
    for cut in 0..wire.len() {
        assert!(ClaimWire::decode(&wire[..cut]).is_err());
    }
    let mut longer = wire;
    longer.push(0);
    assert!(ClaimWire::decode(&longer).is_err());
    let named = ClaimWire {
        evidence_class: Some("Measured".into()),
        ..claim.to_wire()
    };
    let named = ClaimWire::decode(&named.encode()).unwrap();
    assert!(matches!(
        read(&named),
        Err(ClaimError::CallerSetEvidenceRefused { .. })
    ));
}

#[test]
fn a_lane_set_comes_from_known_lanes_only() {
    let claim = full(700_i64, Additivity::Refuse);
    let body = claim.body().canonical_bytes();
    // The field of the lanes: one byte long, right behind the kind.
    let kind = b"\x0bObservation\x01";
    let at = body
        .windows(kind.len())
        .position(|part| part == kind)
        .unwrap()
        + kind.len();
    assert_eq!(
        body[at],
        LaneSet::singleton(EvidenceLane::PilotObserved).bits()
    );
    let with = |bits: u8| {
        let mut body = body.clone();
        body[at] = bits;
        read(&sent(body))
    };
    assert_eq!(with(0).unwrap_err(), ClaimError::EmptyLaneSet);
    assert!(matches!(with(0x18), Err(ClaimError::Undecodable(_))));
    assert!(with(0x09).is_ok());
}

#[test]
fn ten_thousand_damaged_claims_give_an_error_or_themselves() {
    let quantiles = Representation::Quantiles(vec![(C1Float::new(0.5), 74_i64)]);
    let body = full(quantiles, Additivity::Extensive { by: ExtBy::Mass })
        .body()
        .canonical_bytes();
    // A linear congruential generator (Knuth), so that each run damages the same bytes.
    let mut state = 20_261_230_u64;
    let mut below = |n: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as usize % n
    };
    let mut taken = 0;
    for _ in 0..10_000 {
        let mut damaged = body.clone();
        for _ in 0..=below(3) {
            let at = below(damaged.len());
            match below(3) {
                0 => damaged[at] ^= 1 << below(8),
                1 => drop(damaged.remove(at)),
                _ => damaged.insert(at, below(256) as u8),
            }
        }
        let wire = sent(damaged.clone());
        if let Ok(claim) = Claim::<Representation<i64>>::from_wire(&wire, &Store) {
            assert_eq!(claim.body().canonical_bytes(), damaged);
            taken += 1;
        }
        // Nobody issued it, and it claims a measurement: a stranger gets nowhere with it.
        assert!(Claim::<Representation<i64>>::from_wire(&wire, &Nobody).is_err());
        let _ = ClaimWire::decode(&damaged);
    }
    // Letters of a name and bits of a number can change into others that are as valid.
    assert!((100..9_000).contains(&taken), "{taken}");
}
