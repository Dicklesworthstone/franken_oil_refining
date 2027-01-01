//! BD-354 in `forl-claim`: a result of a test method is known by the method, its edition and the quantity, its number comes out only
//! under that key, and an estimate never stands where a measurement does.

use forl_claim::{
    Additive, Claim, ClaimError, ClaimId, ClaimKind, ClaimOrigin, ClaimPayload, ClaimWire,
    DiscrepancyBand, EditionId, EpistemicTag, EventObservationClass, EvidenceLane, LabId,
    LabModelCardId, LaneSet, MeasurementStatus, MethodObservable, MethodObservableKey,
    MethodResult, MethodStandard, Nobody, ObservableQuantity, Reading, Representation,
    SampleConditioning, SampleId, Statement, SubjectWorld, TestMethodId, Vouch,
};
use forl_qty::Additivity;
use forl_types::{
    AxisStamp, C1Float, Digest32, QuadTemporalStamp, RightsLabel, SimTimeNs, TimeAxis, WorldId,
};

fn method(standard: MethodStandard, edition: &str) -> Result<TestMethodId, ClaimError> {
    TestMethodId::new(standard, EditionId::parse(edition)?)
}

fn key(standard: MethodStandard, edition: &str) -> MethodObservableKey {
    MethodObservableKey::new(method(standard, edition).unwrap(), standard.reports()).unwrap()
}

fn index() -> MethodObservableKey {
    key(MethodStandard::AstmD4737ProcA, "D4737-21")
}

fn measured() -> MeasurementStatus {
    let lab = LabId::parse("LAB-1").unwrap();
    MeasurementStatus::Measured { lab }
}

fn estimated() -> MeasurementStatus {
    let card = LabModelCardId::parse("lab-card-1").unwrap();
    MeasurementStatus::Estimated { card }
}

fn number(value: f64) -> MethodResult {
    MethodResult::InDomain {
        value: C1Float::new(value),
        repeatability: None,
        reproducibility: Some(C1Float::new(4.3)),
        discrepancy: Some(DiscrepancyBand {
            below: C1Float::new(2.0),
            above: C1Float::new(1.5),
        }),
    }
}

fn observable(status: MeasurementStatus, result: MethodResult) -> MethodObservable {
    let conditioning = SampleConditioning {
        air_saturated: true,
        holds: [Additive::CetaneImprover, Additive::Biodiesel].into(),
    };
    let sample = SampleId::parse("TK-104.S1").unwrap();
    let row = Digest32::of("test.row", b"one");
    MethodObservable::new(index(), sample, status, conditioning, row, result)
}

/// Holds every record and issued every claim.
struct Shop;

impl Vouch for Shop {
    fn has_record(&self, _: Digest32, _: &str) -> bool {
        true
    }

    fn issued(&self, _: ClaimId) -> bool {
        true
    }
}

/// Any bytes, in a claim whose id fits them.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Raw(Vec<u8>);

impl ClaimPayload for Raw {
    fn encode_payload(&self) -> Vec<u8> {
        self.0.clone()
    }

    fn decode_payload(bytes: &[u8], _: &Reading) -> Option<Self> {
        Some(Self(bytes.to_vec()))
    }
}

fn read(wire: &ClaimWire) -> Result<MethodObservable, ClaimError> {
    let claim = Claim::<MethodObservable>::from_wire(wire, &Shop)?;
    Ok(claim.body().value.clone())
}

fn says<T: ClaimPayload>(value: T) -> Statement<T> {
    let stamp = QuadTemporalStamp::new(
        TimeAxis::Sim(WorldId::parse("world-test-1").unwrap()),
        (SimTimeNs(0), SimTimeNs(1)),
        None,
        SimTimeNs(1),
        SimTimeNs(1),
        None,
    );
    Statement {
        subject: "REF-1/TK-104".into(),
        prop_key: "cetane_index".into(),
        support: "sample".into(),
        additivity: Additivity::Refuse,
        value,
        epistemic: EpistemicTag::Estimated,
        validity_box: "lab-card-1".into(),
        rights: RightsLabel::default(),
        authority: "forl-lab".into(),
        time: AxisStamp::Sim(stamp.unwrap()),
        supersedes: None,
    }
}

fn reported<T: ClaimPayload>(value: T) -> Result<Claim<T>, ClaimError> {
    let origin = ClaimOrigin::InstrumentOrLabQa {
        record: Digest32::of("test.qa", b"one"),
        lane: EvidenceLane::SyntheticTruth,
        subject: SubjectWorld::Archetype("REF-1".into()),
        observation_class: Some(EventObservationClass::InferredFromAggregates),
        pilot_tenant: None,
    };
    Claim::from_origin(origin, says(value), None, &Shop)
}

fn predicted<T: ClaimPayload>(value: T) -> Result<Claim<T>, ClaimError> {
    let origin = ClaimOrigin::ModelKernel {
        inputs: Vec::new(),
        subject: SubjectWorld::Archetype("REF-1".into()),
        lanes: LaneSet::singleton(EvidenceLane::ArchetypeSimulated),
        kind: ClaimKind::Forecast,
        pilot_tenant: None,
    };
    Claim::from_origin(origin, says(value), None, &Nobody)
}

#[test]
fn a_method_has_an_edition_of_its_own_standard_and_reports_one_quantity() {
    for standard in MethodStandard::ALL {
        let edition = format!("{}-21", standard.designation());
        let id = method(*standard, &edition).unwrap();
        for quantity in ObservableQuantity::ALL {
            let key = MethodObservableKey::new(id.clone(), *quantity);
            assert_eq!(
                key.is_ok(),
                *quantity == standard.reports(),
                "{id} {quantity:?}"
            );
        }
        for other in MethodStandard::ALL
            .iter()
            .filter(|other| *other != standard)
        {
            assert!(method(*other, &edition).is_err(), "{other:?} {edition}");
        }
        assert_eq!(MethodStandard::named(standard.as_str()), Some(*standard));
    }
    // D613 and D6137 begin alike, and an edition without its year is none.
    assert!(method(MethodStandard::AstmD613, "D6137-97").is_err());
    assert!(method(MethodStandard::AstmD613, "D613").is_err());
    assert!(method(MethodStandard::AstmD613, "").is_err());
}

#[test]
fn a_number_comes_out_only_under_its_own_key() {
    let of = observable(measured(), number(47.3));
    assert_eq!(of.under(&index()), Ok(&number(47.3)));
    for other in [
        key(MethodStandard::AstmD613, "D613-26"),
        key(MethodStandard::AstmD6890, "D6890-25"),
        key(MethodStandard::AstmD4737ProcA, "D4737-10"),
    ] {
        let refused = of.under(&other).unwrap_err();
        assert_eq!((&refused.asked, &refused.reported), (&other, &index()));
        let said = refused.to_string();
        assert!(
            said.contains("D4737-21") && !said.contains("47.3"),
            "{said}"
        );
    }
}

/// 10,000 pairs of keys: two are comparable exactly if standard, edition and quantity are the same.
#[test]
fn only_equal_keys_compare() {
    let keys: Vec<MethodObservableKey> = MethodStandard::ALL
        .iter()
        .flat_map(|standard| {
            let editions = ["96", "10a", "21", "fixture"];
            editions.map(|year| key(*standard, &format!("{}-{year}", standard.designation())))
        })
        .collect();
    let mut state = 354_u64;
    let mut draw = || {
        // xorshift64*
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let at = (state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as usize;
        keys[at % keys.len()].clone()
    };
    let row = Digest32::of("test.row", b"one");
    let sample = SampleId::parse("TK-104.S1").unwrap();
    let mut same = 0;
    for _ in 0..10_000 {
        let (spec, reports) = (draw(), draw());
        let of = MethodObservable::new(
            reports.clone(),
            sample.clone(),
            measured(),
            SampleConditioning::default(),
            row,
            number(1.0),
        );
        let parts = |key: &MethodObservableKey| {
            let (method, quantity) = (key.method(), key.quantity());
            (
                method.standard(),
                method.edition().as_str().to_owned(),
                quantity,
            )
        };
        let equal = parts(&spec) == parts(&reports);
        assert_eq!(of.under(&spec).is_ok(), equal, "{spec} {reports}");
        same += usize::from(equal);
    }
    assert!(
        (400..900).contains(&same),
        "{same} of 10,000 pairs are equal"
    );
    // An equilibrium vapour pressure is nothing that a method reports, so it cannot be asked for as one.
    assert_eq!(ObservableQuantity::named("tvp_kpa"), None);
}

#[test]
fn an_estimate_is_never_an_observation_and_a_measurement_never_a_forecast() {
    let refused = |result: Result<_, ClaimError>| match result {
        Err(error) => error.refusal().unwrap().code().value(),
        Ok(()) => 0,
    };
    let wide =
        |value: MethodObservable| Representation::Quantiles(vec![(C1Float::new(0.5), value)]);
    for (status, by_lab, by_model) in [(measured(), 0, 208), (estimated(), 208, 0)] {
        let of = observable(status, number(47.3));
        assert_eq!(refused(reported(of.clone()).map(|_| ())), by_lab);
        assert_eq!(refused(predicted(of.clone()).map(|_| ())), by_model);
        // Nor does wrapping it in a distribution help.
        assert_eq!(refused(reported(wide(of.clone())).map(|_| ())), by_lab);
        assert_eq!(refused(predicted(wide(of)).map(|_| ())), by_model);
    }
}

#[test]
fn a_claim_that_was_sent_is_asked_the_same() {
    let claim = reported(observable(measured(), number(47.3))).unwrap();
    let wire = claim.to_wire();
    assert_eq!(Claim::from_wire(&wire, &Shop).unwrap(), claim);

    // The laboratory's claim with an estimate in it, under an id that fits its bytes.
    let estimate = Raw(observable(estimated(), number(47.3)).encode_payload());
    let refused = read(&reported(estimate.clone()).unwrap().to_wire()).unwrap_err();
    assert_eq!(refused.refusal().unwrap().code().value(), 208);
    assert!(read(&predicted(estimate).unwrap().to_wire()).is_ok());
}

#[test]
fn a_result_has_one_spelling_and_no_byte_of_it_is_idle() {
    let read = |bytes: &[u8]| read(&predicted(Raw(bytes.to_vec())).unwrap().to_wire());
    let out = MethodResult::OutOfDomain {
        reason: "the sample holds biodiesel".into(),
    };
    for of in [
        observable(estimated(), number(47.3)),
        observable(estimated(), number(-0.5)),
        observable(estimated(), out),
    ] {
        let bytes = of.encode_payload();
        assert_eq!(read(&bytes).unwrap(), of);
        for at in 0..bytes.len() {
            let mut other = bytes.clone();
            other[at] ^= 1;
            let same = |read: MethodObservable| read != of && read.encode_payload() == other;
            assert!(
                read(&other).is_ok_and(same) || read(&other).is_err(),
                "{at}"
            );
            assert!(read(&bytes[..at]).is_err(), "{at}");
        }
        // Two additives in the other order, or one of them twice, are no second spelling.
        let text = String::from_utf8_lossy(&bytes).into_owned();
        assert!(text.contains("biodiesel cetane_improver"), "{text}");
        for (from, to) in [
            (
                &b"biodiesel cetane_improver"[..],
                &b"cetane_improver biodiesel"[..],
            ),
            (b"biodiesel cetane_improver", b"biodiesel cetane_improver "),
        ] {
            let at = bytes
                .windows(from.len())
                .position(|part| part == from)
                .unwrap();
            let mut other = bytes[..at - 1].to_vec();
            other.push(u8::try_from(to.len()).unwrap());
            other.extend(to);
            other.extend(&bytes[at + from.len()..]);
            assert!(read(&other).is_err());
        }
    }
}

#[test]
fn a_number_is_finite_and_a_missing_one_has_a_reason() {
    let with = |value: f64, width: f64| MethodResult::InDomain {
        value: C1Float::new(value),
        repeatability: Some(C1Float::new(width)),
        reproducibility: None,
        discrepancy: None,
    };
    let silent = MethodResult::OutOfDomain { reason: " ".into() };
    assert!(observable(measured(), with(47.3, 0.0)).check().is_ok());
    for bad in [
        with(f64::NAN, 1.0),
        with(f64::INFINITY, 1.0),
        with(47.3, -1.0),
        with(47.3, f64::NAN),
        silent,
    ] {
        assert!(
            observable(measured(), bad.clone()).check().is_err(),
            "{bad:?}"
        );
        assert!(reported(observable(measured(), bad)).is_err());
    }
}
