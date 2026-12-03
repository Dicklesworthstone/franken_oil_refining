use forl_types::*;

#[test]
fn official_hash_vectors_and_domain_boundary() {
    // BLAKE3-team/BLAKE3/test_vectors/test_vectors.json, plain 32-byte prefix.
    for (len, expected) in [
        (
            0,
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262",
        ),
        (
            1,
            "2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213",
        ),
        (
            1024,
            "42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7",
        ),
        (
            1025,
            "d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444",
        ),
        (
            4096,
            "015094013f57a5277b59d8475c0501042c0b642e531b0a1c8f58d2163229e969",
        ),
    ] {
        let input: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
        assert_eq!(fs_blake3::hash_bytes(&input).to_hex(), expected);
    }
    let hash = Digest32::of("a", b"bc");
    assert_eq!(
        hash.to_string(),
        "0c038bbaa34f7e5564a11ad6165c7b203081c283ed4ae270601e324e8acca296"
    );
    assert_ne!(hash, Digest32::of("ab", b"c"));
    assert_eq!(hash, hash.to_string().parse().unwrap());
    assert!(hash.to_string().to_uppercase().parse::<Digest32>().is_err());
    assert!("00".parse::<Digest32>().is_err());
    hash.verify("a", b"bc").unwrap();
    let err = hash.verify("a", b"bC").unwrap_err();
    assert_eq!(err.asserted, hash);
    assert_ne!(err.computed, hash);
}

#[test]
fn lengths_are_minimal_and_untrusted_fields_are_bounded() {
    let mut enc = Encoder::new();
    enc.field(&[]);
    enc.field(&(-12i64).to_le_bytes());
    enc.field(&[42; 128]);
    let wire = enc.into_bytes();
    assert_eq!(
        &wire[..12],
        &[0, 8, 244, 255, 255, 255, 255, 255, 255, 255, 128, 1]
    );
    let mut input = Decoder::new("demo.v1", &wire);
    assert!(input.fixed::<0>().unwrap().is_empty());
    assert_eq!(i64::from_le_bytes(input.fixed().unwrap()), -12);
    assert_eq!(input.field().unwrap(), &[42; 128]);
    input.finish().unwrap();
    for (bytes, kind) in [
        (&[0x81][..], DecodeErrorKind::Truncated),
        (&[0x81, 0, 1], DecodeErrorKind::NonMinimalLength),
        (&[0xff; 10], DecodeErrorKind::LengthOverflow),
        (
            &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 1],
            DecodeErrorKind::Truncated,
        ),
    ] {
        let err = Decoder::new("demo.v1", bytes).field().unwrap_err();
        assert_eq!(err.kind, kind);
        assert_eq!(err.offset, 0);
    }
}

#[test]
fn c1_has_one_zero_and_nan() {
    for (input, bits) in [
        (-0.0, 0u64),
        (f64::from_bits(0xfff8_0000_0000_0001), 0x7ff8_0000_0000_0000),
        (-1.5, (-1.5f64).to_bits()),
    ] {
        let mut enc = Encoder::new();
        C1Float::new(input).encode(&mut enc);
        let bytes = enc.into_bytes();
        assert_eq!(&bytes[1..], &bits.to_le_bytes());
        assert_eq!(
            C1Float::decode(&mut Decoder::new("c1", &bytes)).unwrap(),
            C1Float::new(input)
        );
    }
    let mut enc = Encoder::new();
    enc.field(&(-0.0f64).to_bits().to_le_bytes());
    assert!(C1Float::decode(&mut Decoder::new("c1", &enc.into_bytes())).is_err());
}

#[cfg(feature = "domain-types")]
#[test]
fn source_ids_preserve_text_and_reject_coercion() {
    assert!(SourceId::parse("SRC:EPA-17").is_ok());
    assert!(SourceId::parse("EPA-17").is_err());
    assert_eq!(SecCik::parse("0001510295").unwrap().as_str(), "0001510295");
    for cell in [
        IdCell::Float(1510295.0),
        IdCell::Integer(1510295),
        IdCell::Text("1510295"),
        IdCell::Text(" 0001510295"),
    ] {
        assert_eq!(SecCik::from_cell(cell).unwrap_err().code, 511);
    }
    assert!(EpaFrsRegistryId::parse("110041962873").is_ok());
    assert!(EpaFrsRegistryId::parse("1.10041E+11").is_err());
    assert_eq!(PhmsaOpid::parse("00001").unwrap().as_str(), "00001");
    assert!(GradeToken::parse("grade:wcs-hardisty").is_ok());
    for invalid in ["wcs-hardisty", "grade:WCS", "grade:", "grade:wcs--hardisty"] {
        // The typed GradeTokenError (P3R-R3 ruling 24), never RefusalPayload: fixed metadata plus the offending text.
        let e = GradeToken::parse(invalid).unwrap_err();
        assert_eq!(
            (
                e.code(),
                e.subcase(),
                e.raised_by(),
                e.exit_code(),
                e.input()
            ),
            (112, "grade_token_bare_name", "forl-types", 3, invalid)
        );
        let as_id = forl_types::IdError::from(e.clone());
        assert_eq!(
            (as_id.code, as_id.exit_code, as_id.kind),
            (112, 3, "GradeToken")
        );
        let r = forl_types::Refusal::try_from(&e).expect("the catalogue accepts a GradeTokenError");
        assert_eq!(
            (r.code().value(), r.subcase(), r.exit().value()),
            (112, Some("grade_token_bare_name"), 3)
        );
    }
}

#[cfg(feature = "domain-types")]
#[test]
fn rights_are_commutative_and_decoding_cannot_silently_canonicalize() {
    let mut a = RightsLabel::default();
    a.tenants.insert("tenant-1".parse().unwrap());
    a.sources.insert("SRC:EPA-17".parse().unwrap());
    let mut b = RightsLabel::default();
    b.tenants.insert("tenant-2".parse().unwrap());
    b.walls.insert("wall-A".parse().unwrap());
    b.licences.insert("no-fit".parse().unwrap());
    let joined = RightsLabel::union([&a, &b]);
    assert_eq!(joined.tenants.len(), 2);
    assert_eq!(
        (&joined.sources, &joined.walls, &joined.licences),
        (&a.sources, &b.walls, &b.licences)
    );
    assert_eq!(joined.encode(), RightsLabel::union([&b, &a, &b]).encode());
    let wire = joined.encode();
    assert_eq!(RightsLabel::decode(&wire).unwrap(), joined);
    for size in 0..wire.len() {
        assert!(RightsLabel::decode(&wire[..size]).is_err());
    }
    let mut extra = wire.clone();
    extra.push(0);
    assert!(RightsLabel::decode(&extra).is_err());
    for pair in [*b"ba", *b"aa"] {
        let mut outer = Encoder::new();
        outer.field(b"forl.rights.v1");
        outer.field(&[1, pair[0], 1, pair[1]]);
        for _ in 0..3 {
            outer.field(&[]);
        }
        assert!(RightsLabel::decode(&outer.into_bytes()).is_err());
    }
}
