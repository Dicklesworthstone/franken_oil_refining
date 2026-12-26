//! The seal of BD-142's first slice. What must not compile stands in the crate's own documentation, and what needs a credential in its
//! unit test, because only a trusted reader can issue one.

use forl_gym_contract::{CanonicalRecord, Digest32};
use forl_truth::{Reader, SealedTruth, SealedTruthAccess, Theta, ThetaError};

fn world(name: &str) -> Digest32 {
    Digest32::of("forl.bd-142.world.v1", name.as_bytes())
}

fn theta(activity: f64) -> Theta {
    Theta::new([("gravity", 0.91), ("activity", activity)]).unwrap()
}

#[test]
fn a_refused_reader_never_runs() {
    let sealed = SealedTruth::seal(world("one"), &[Reader::Runner], Theta::default());
    let mut ran = false;
    let refused = sealed.with_payload(None, |_| ran = true);
    assert_eq!(refused, Err(SealedTruthAccess));
    assert!(!ran);
    assert_eq!(SealedTruthAccess.code(), 314);
    assert!(SealedTruthAccess.to_string().contains("FORL-REF-314"));
}

#[test]
fn the_commitment_is_that_of_this_world_with_these_values() {
    let seal = |name: &str, activity| {
        SealedTruth::seal(world(name), &[Reader::Runner], theta(activity)).commitment()
    };
    assert_eq!(seal("one", 0.9), seal("one", 0.9));
    assert_ne!(seal("one", 0.9), seal("two", 0.9));
    assert_ne!(seal("one", 0.9), seal("one", 0.8));
}

#[test]
fn bytes_come_back_and_nothing_else_is_read() {
    let truth = theta(0.9);
    let bytes = truth.encode();
    assert_eq!(Theta::decode(&bytes), Ok(truth));
    assert!(Theta::decode(&bytes[..bytes.len() - 1]).is_err());

    let twice = [bytes.clone(), bytes].concat();
    assert_eq!(Theta::decode(&twice), Err(ThetaError::Disordered));
}

#[test]
fn a_number_has_one_spelling_or_is_refused() {
    let one = |value| Theta::new([("x", value)]);
    let mut bytes = one(-0.0).unwrap().encode();
    assert_eq!(bytes, one(0.0).unwrap().encode());
    // The sign is the highest bit of the last byte.
    *bytes.last_mut().unwrap() |= 0x80;
    let unusable = ThetaError::Unusable("x".to_owned());
    assert_eq!(Theta::decode(&bytes), Err(unusable.clone()));
    assert_eq!(one(f64::NAN), Err(unusable));
    let twice = Theta::new([("x", 1.0), ("x", 2.0)]);
    assert_eq!(twice, Err(ThetaError::Disordered));
}
