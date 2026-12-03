#![cfg(feature = "domain-types")]

use forl_types::*;

fn check(refusal: &Refusal, code: u16, subcase: &str, exit: u8) {
    assert_eq!(refusal.code().value(), code);
    assert_eq!(refusal.subcase(), Some(subcase));
    assert_eq!(refusal.exit().value(), exit);
    assert_eq!(refusal.raised_by(), "forl-types");
    assert_eq!(
        refusal.registry_ref().to_string(),
        format!("refusals.toml#{code}/{subcase}")
    );
    let snapshot = Verified::new(refusal.clone());
    let recovered =
        Verified::<Refusal>::from_wire(snapshot.id(), snapshot.canonical_bytes()).unwrap();
    assert_eq!(recovered.body().unwrap(), *refusal);
}

#[test]
fn strict_identifiers_keep_the_original_input_and_registered_remedy() {
    for input in [" 0000123456", "1.23456e5", "0000123456\n", "é123456789"] {
        let error = SecCik::parse(input).unwrap_err();
        let refusal = Refusal::try_from(&error).unwrap();
        check(&refusal, 511, "strict_string_parse", 5);
        assert!(refusal.what().contains(&format!("{input:?}")));
        assert!(refusal.what().contains("SecCik"));
        assert_eq!(refusal.owner(), "forl-ingest");
    }
    let error = SecCik::from_cell(IdCell::Integer(123456)).unwrap_err();
    let refusal = Refusal::try_from(&error).unwrap();
    assert!(refusal.what().contains("integer(123456)"));
}

#[test]
fn malformed_grade_flows_through_an_envelope_without_losing_its_cause() {
    let mut bytes = Encoder::new();
    bytes.field(b"forl.id.v1");
    bytes.field(b"GradeToken");
    bytes.field(b"WCS");
    let bytes = bytes.into_bytes();
    let error =
        Verified::<GradeToken>::from_wire(Digest32::of("forl.id.v1", &bytes), &bytes).unwrap_err();
    let refusal = Refusal::try_from(&error).unwrap();
    check(&refusal, 112, "grade_token_bare_name", 3);
    assert!(refusal.what().contains("\"WCS\""));
    assert_eq!(refusal.key(), "bare_grade_name");
    assert_eq!(refusal.owner(), "forl-assay");
}

#[test]
fn forged_public_identifier_metadata_is_rejected_without_panicking() {
    let original = forl_types::IdError::from(GradeToken::parse("WCS").unwrap_err());

    let mut altered = original.clone();
    altered.exit_code = 0;
    assert!(matches!(
        Refusal::try_from(&altered),
        Err(RefusalAdapterError::InconsistentMetadata { field: "exit", .. })
    ));

    altered = original.clone();
    altered.subcase = "strict_string_parse";
    assert!(matches!(
        Refusal::try_from(&altered),
        Err(RefusalAdapterError::InconsistentMetadata {
            field: "subcase",
            ..
        })
    ));

    altered = original.clone();
    altered.code = 507;
    assert!(matches!(
        Refusal::try_from(&altered),
        Err(RefusalAdapterError::Unregistered {
            kind: "IdError",
            ..
        })
    ));

    altered = original;
    altered.kind = "UnitId";
    assert!(matches!(
        Refusal::try_from(&altered),
        Err(RefusalAdapterError::Unregistered {
            kind: "IdError",
            ..
        })
    ));
}

#[test]
fn codec_failures_keep_schema_field_offset_and_original_raise_site() {
    let mut decoder = Decoder::new("forl.probe.v1", &[1, 7, 0x80]);
    assert_eq!(decoder.fixed::<1>().unwrap(), [7]);
    let error = decoder.field().unwrap_err();
    let refusal = Refusal::try_from(&error).unwrap();
    check(&refusal, 902, "canonical_decode_rejected", 5);
    assert!(refusal.what().contains("Truncated"));
    assert!(refusal.what().contains("\"forl.probe.v1\""));
    assert!(refusal.what().contains("field 1"));
    assert!(refusal.what().contains("byte offset 2"));
    assert_eq!(
        Refusal::try_from(&RightsDecodeError::Encoding(error.clone())).unwrap(),
        refusal
    );
    assert_eq!(
        Refusal::try_from(&DescriptorDecodeError::Encoding(error.clone())).unwrap(),
        refusal
    );
    assert_eq!(
        Refusal::try_from(&TimeDecodeError::Codec(error)).unwrap(),
        refusal
    );
}

#[test]
fn forged_identity_keeps_both_digests_and_domain_through_the_envelope() {
    let body = GradeToken::parse("grade:wcs").unwrap();
    let bytes = body.encode();
    let asserted = Digest32::from_bytes([0x55; 32]);
    let computed = Digest32::of(<GradeToken as CanonicalRecord>::SCHEMA, &bytes);
    let error = Verified::<GradeToken>::from_wire(asserted, &bytes).unwrap_err();
    let refusal = Refusal::try_from(&error).unwrap();
    check(&refusal, 505, "derived_id_mismatch", 8);
    assert!(refusal.what().contains(&asserted.to_string()));
    assert!(refusal.what().contains(&computed.to_string()));
    assert!(refusal.what().contains("forl.id.v1"));
}

#[test]
fn every_time_refusal_retains_its_registered_subcase() {
    for error in [
        TimeRefusal::SimTimeOverflow,
        TimeRefusal::NonIntegralPeriod,
        TimeRefusal::NonPositivePeriod,
        TimeRefusal::AsOfAxisMismatch,
        TimeRefusal::AsOfCrossWorld,
    ] {
        let refusal = Refusal::try_from(&error).unwrap();
        check(&refusal, 109, error.subcase(), 3);
        assert_eq!(
            Refusal::try_from(&TimeDecodeError::Refusal(error)).unwrap(),
            refusal
        );
    }
}

#[test]
fn an_unregistered_semantic_error_never_acquires_a_guessed_code() {
    let error = TimeDecodeError::Stamp(StampError::AvailableBeforeCollection);
    assert!(matches!(
        Refusal::try_from(&error),
        Err(RefusalAdapterError::Unregistered {
            kind: "StampError",
            ..
        })
    ));
}
