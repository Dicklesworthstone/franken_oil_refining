//! Public API regression tests for validated, frozen content identity.
use forl_types::*;
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Debug, Eq, PartialEq)]
struct Reading {
    amount: i64,
    source: String,
}
impl CanonicalRecord for Reading {
    type Error = DecodeError;
    const SCHEMA: &'static str = "forl.reading.v1";
    fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.field(Self::SCHEMA.as_bytes());
        e.field(&self.amount.to_le_bytes());
        e.field(self.source.as_bytes());
        e.into_bytes()
    }
    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let mut d = Decoder::new(Self::SCHEMA, bytes);
        if d.text()? != Self::SCHEMA {
            return Err(d.error(DecodeErrorKind::UnknownVersion));
        }
        let value = Self {
            amount: i64::from_le_bytes(d.fixed()?),
            source: d.text()?.to_owned(),
        };
        d.finish()?;
        Ok(value)
    }
}

#[test]
fn honest_body_roundtrips_without_a_self_carried_id() {
    let value = Reading {
        amount: 42,
        source: "SRC:EPA-17".to_owned(),
    };
    let envelope = Verified::new(value.clone());
    assert_eq!(
        envelope.id(),
        Digest32::of(Reading::SCHEMA, &value.encode())
    );
    let restored =
        Verified::<Reading>::from_wire(envelope.id(), envelope.canonical_bytes()).unwrap();
    assert_eq!(restored, envelope);
    assert_eq!(restored.body().unwrap(), value);
    assert_eq!(envelope.clone().into_bytes(), envelope.canonical_bytes());
}

#[test]
fn changed_body_refuses_with_both_digests() {
    let envelope = Verified::new(Reading {
        amount: 42,
        source: "SRC:EPA-17".into(),
    });
    let changed = Verified::new(Reading {
        amount: 43,
        source: "SRC:EPA-17".into(),
    });
    match Verified::<Reading>::from_wire(envelope.id(), changed.canonical_bytes()).unwrap_err() {
        EnvelopeError::Identity(e) => {
            assert_eq!(DigestMismatch::CODE, 505);
            assert_eq!(DigestMismatch::SUBCASE, "derived_id_mismatch");
            assert_eq!(e.tag, Reading::SCHEMA);
            assert_eq!(e.asserted, envelope.id());
            assert_eq!(e.computed, changed.id());
        }
        e => panic!("wrong refusal: {e}"),
    }
}

#[test]
fn malformed_body_is_refused_before_digest_comparison() {
    let envelope = Verified::new(Reading {
        amount: 42,
        source: "SRC:EPA-17".into(),
    });
    let wire = envelope.canonical_bytes();
    for end in 0..wire.len() {
        assert!(
            matches!(
                Verified::<Reading>::from_wire(Digest32::from_bytes([0; 32]), &wire[..end]),
                Err(EnvelopeError::Decode(_))
            ),
            "prefix {end}"
        );
    }
    let mut extra = wire.to_vec();
    extra.push(0);
    assert!(
        matches!(Verified::<Reading>::from_wire(envelope.id(), &extra),
        Err(EnvelopeError::Decode(e)) if e.kind == DecodeErrorKind::TrailingBytes)
    );
}

struct Mutable(Rc<Cell<u8>>);
impl CanonicalRecord for Mutable {
    type Error = DecodeError;
    const SCHEMA: &'static str = "forl.mutable-fixture.v1";
    fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.field(&[self.0.get()]);
        e.into_bytes()
    }
    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let mut d = Decoder::new(Self::SCHEMA, bytes);
        let [value] = d.fixed()?;
        d.finish()?;
        Ok(Self(Rc::new(Cell::new(value))))
    }
}

#[test]
fn snapshot_is_immune_to_interior_mutability() {
    let shared = Rc::new(Cell::new(7));
    let envelope = Verified::new(Mutable(shared.clone()));
    let bytes = envelope.canonical_bytes().to_vec();
    let id = envelope.id();
    shared.set(9);
    assert_eq!(envelope.canonical_bytes(), bytes);
    assert_eq!(envelope.id(), id);
    assert_eq!(envelope.body().unwrap().0.get(), 7);
    envelope.body().unwrap().0.set(11);
    assert_eq!(envelope.body().unwrap().0.get(), 7);
    assert_eq!(envelope.clone(), envelope); // cloning never needs T: Clone
}

struct Normalizing(u8);
impl CanonicalRecord for Normalizing {
    type Error = DecodeError;
    const SCHEMA: &'static str = Mutable::SCHEMA;
    fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.field(&[self.0]);
        e.into_bytes()
    }
    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        Ok(Self(Mutable::decode(bytes)?.0.get() & 1))
    }
}

#[test]
fn a_normalizing_decoder_cannot_launder_noncanonical_bytes() {
    let envelope = Verified::new(Mutable(Rc::new(Cell::new(2))));
    assert!(
        matches!(Verified::<Normalizing>::from_wire(envelope.id(), envelope.canonical_bytes()),
        Err(EnvelopeError::NonCanonical(e)) if e.schema == Normalizing::SCHEMA)
    );
    // Even a digest of the normalized result must not admit the original bytes.
    let normalized = Verified::new(Normalizing(0));
    assert!(matches!(
        Verified::<Normalizing>::from_wire(normalized.id(), envelope.canonical_bytes()),
        Err(EnvelopeError::NonCanonical(_))
    ));
}

#[test]
fn encoder_runs_once_when_snapshot_is_created() {
    struct Counted(Rc<Cell<u32>>);
    impl CanonicalRecord for Counted {
        type Error = DecodeError;
        const SCHEMA: &'static str = "forl.encoder-count.v1";
        fn encode(&self) -> Vec<u8> {
            self.0.set(self.0.get() + 1);
            let mut e = Encoder::new();
            e.field(&[7]);
            e.into_bytes()
        }
        fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
            let mut d = Decoder::new(Self::SCHEMA, bytes);
            let _: [u8; 1] = d.fixed()?;
            d.finish()?;
            Ok(Self(Rc::new(Cell::new(0))))
        }
    }
    let count = Rc::new(Cell::new(0));
    let envelope = Verified::new(Counted(count.clone()));
    assert_eq!(count.get(), 1);
    let _ = envelope.id();
    let _ = envelope.canonical_bytes();
    let _ = envelope.clone().into_bytes();
    assert_eq!(count.get(), 1);
}

#[test]
fn ten_thousand_record_snapshots_and_malformed_inputs() {
    let mut state = 0x27e4_b619_0ad2_8c33u64;
    for i in 0..10_000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let value = Reading {
            amount: state as i64,
            source: format!("SRC:EPA-{i}"),
        };
        let envelope = Verified::new(value.clone());
        let decoded =
            Verified::<Reading>::from_wire(envelope.id(), envelope.canonical_bytes()).unwrap();
        assert_eq!(decoded.body().unwrap(), value);
        let bytes: Vec<u8> = (0..i % 81)
            .map(|j| (state.rotate_left(j as u32) >> 23) as u8)
            .collect();
        let _ = Verified::<Reading>::from_wire(envelope.id(), &bytes);
    }
}

#[cfg(feature = "domain-types")]
#[test]
fn rights_use_the_existing_schema_and_keep_identifier_errors() {
    let mut rights = RightsLabel::default();
    rights.tenants.insert(TenantId::parse("tenant-a").unwrap());
    let envelope = Verified::new(rights.clone());
    assert_eq!(envelope.canonical_bytes(), rights.encode());
    assert_eq!(envelope.body().unwrap(), rights);
    let mut e = Encoder::new();
    e.field(b"forl.rights.v1");
    let mut malformed = Encoder::new();
    malformed.field(b" space ");
    e.field(&malformed.into_bytes());
    for _ in 0..3 {
        e.field(&[]);
    }
    let malformed = e.into_bytes();
    assert!(
        matches!(Verified::<RightsLabel>::from_wire(Digest32::of("forl.rights.v1", &malformed), &malformed),
        Err(EnvelopeError::Decode(RightsDecodeError::Identifier(e))) if e.code == 511)
    );
}
