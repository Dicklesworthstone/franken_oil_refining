//! The exact integers of a ledger, with the feature `c0-exact` (BD-046; INV-RET-14, §8.1).
//! `cargo test -p forl-claim --features c0-exact`. What a crate without the feature cannot do stands at `ExactValue`.

use forl_claim::{
    Claim, ClaimError, ClaimId, ClaimKind, ClaimOrigin, ClaimPayload, ClaimWire, EdgeKind,
    EpistemicTag, EvidenceClass, EvidenceFloor, EvidenceLane, ExactValue, LaneSet, Nobody, Parent,
    Representation, Statement, SubjectWorld, Vouch,
};
use forl_qty::{Additivity, ExtBy};
use forl_types::{AxisStamp, Digest32, QuadTemporalStamp, RightsLabel, TimeAxis, UtcInstant};

fn says<T: ClaimPayload>(value: T) -> Statement<T> {
    let at = UtcInstant;
    let time =
        QuadTemporalStamp::new(TimeAxis::Utc, (at(0), at(1)), None, at(5), at(5), None).unwrap();
    Statement {
        subject: "SITE-000001/CDU-1".into(),
        prop_key: "sulfur_umol".into(),
        support: "day".into(),
        additivity: Additivity::Extensive { by: ExtBy::Moles },
        value,
        epistemic: EpistemicTag::Known,
        validity_box: "box-1".into(),
        rights: RightsLabel::default(),
        authority: "test".into(),
        time: AxisStamp::Utc(time),
        supersedes: None,
    }
}

/// A store that issued one claim.
struct Issued(ClaimId);

impl Vouch for Issued {
    fn has_record(&self, _record: Digest32, _subject: &str) -> bool {
        false
    }

    fn issued(&self, claim: ClaimId) -> bool {
        claim == self.0
    }
}

fn site() -> SubjectWorld {
    SubjectWorld::Real("SITE-000001".into())
}

fn premise() -> Claim<i64> {
    let origin = ClaimOrigin::DeclaredPremise {
        subject: site(),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        kind: ClaimKind::Forecast,
        pilot_tenant: None,
    };
    Claim::from_origin(origin, says(7), None, &Nobody).unwrap()
}

fn closure(parents: Vec<Parent>) -> ClaimOrigin {
    ClaimOrigin::LedgerClosure {
        parents,
        subject: site(),
    }
}

#[test]
fn an_integer_keeps_its_value_whatever_its_width() {
    assert_eq!(ExactValue::from_int(-7_i64), ExactValue::from_int(-7_i128));
    assert_eq!(
        ExactValue::from_int(i128::MAX).value(),
        i128::MAX,
        "nothing is cut off"
    );
    let bytes = |n: i128| ExactValue::from_int(n).encode_payload();
    assert_ne!(bytes(1), bytes(1 << 64));
}

#[test]
fn a_ledger_closes_with_an_exact_value_and_the_class_of_what_it_adds_up() {
    let premise = premise();
    let parents = || vec![premise.parent(EdgeKind::NumericDependency)];
    let exact = Representation::<i64>::Exact(ExactValue::from_int(7_i64));
    let closed = Claim::from_origin(closure(parents()), says(exact), None, &Nobody).unwrap();
    assert_eq!(closed.body().kind, ClaimKind::ArithmeticIdentity);
    assert_eq!(
        closed.body().evidence,
        EvidenceFloor::singleton(EvidenceClass::Assumed)
    );
    assert_eq!(
        closed.body().inputs,
        vec![(EdgeKind::NumericDependency, premise.id())]
    );
    let bare = says(ExactValue::from_int(7_i64));
    let bare = Claim::from_origin(closure(parents()), bare, None, &Nobody).unwrap();

    // Its bytes give an exact integer back to a store that issued the claim, and to nobody else (INV-RET-14).
    let read = Claim::<ExactValue>::from_wire(&bare.to_wire(), &Issued(bare.id()));
    assert_eq!(read.unwrap(), bare);
    let mut import = bare.body().clone();
    import.evidence = EvidenceFloor::singleton(EvidenceClass::Assertion);
    let import = ClaimWire {
        id: import.derived_id(),
        evidence_class: None,
        body: import.canonical_bytes(),
    };
    let what = "the evidence of this claim";
    assert_eq!(
        Claim::<ExactValue>::from_wire(&import, &Nobody).unwrap_err(),
        ClaimError::NotVouchedFor { what }
    );

    // A number that is not exact closes nothing, and nothing closes without entries.
    let loose = Claim::from_origin(closure(parents()), says(7_i64), None, &Nobody);
    assert!(matches!(
        loose.unwrap_err(),
        ClaimError::CallerSetEvidenceRefused { .. }
    ));
    let category = Representation::<i64>::Category("ULSD".into());
    let loose = Claim::from_origin(closure(parents()), says(category), None, &Nobody);
    assert!(loose.is_err());
    let exact = || says(ExactValue::from_int(7_i64));
    let empty = Claim::from_origin(closure(Vec::new()), exact(), None, &Nobody);
    assert_eq!(
        empty.unwrap_err(),
        ClaimError::WireMalformed { field: "parents" }
    );
    let mut trained = parents();
    trained.push(premise.parent(EdgeKind::ModelTraining));
    let trained = Claim::from_origin(closure(trained), exact(), None, &Nobody);
    assert!(matches!(
        trained.unwrap_err(),
        ClaimError::CallerSetEvidenceRefused { .. }
    ));
}
