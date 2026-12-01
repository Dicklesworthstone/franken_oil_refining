#![cfg(feature = "domain-types")]

use forl_types::*;
use std::fmt::Debug;

fn roundtrip<T: CanonicalRecord + Eq + Debug>(value: T) {
    let bytes = value.encode();
    assert_eq!(T::decode(&bytes).unwrap(), value);
    assert_eq!(T::decode(&bytes).unwrap().encode(), bytes);
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(T::decode(&trailing).is_err());
    for cut in 0..bytes.len() {
        assert!(T::decode(&bytes[..cut]).is_err(), "accepted prefix {cut}");
    }
}

fn id_wire(kind: &str, value: &[u8]) -> Vec<u8> {
    let mut wire = Encoder::new();
    wire.field(b"forl.id.v1");
    wire.field(kind.as_bytes());
    wire.field(value);
    wire.into_bytes()
}

#[test]
fn strict_external_ids_preserve_zeroes_and_reject_cell_coercions() {
    let cik = SecCik::from_cell(IdCell::Text("0000101778")).unwrap();
    assert_eq!(cik.as_str(), "0000101778");
    assert_eq!(cik.encode(), b"\x0aforl.id.v1\x06SecCik\x0a0000101778");
    roundtrip(cik);
    let frs = EpaFrsRegistryId::parse("110000000001").unwrap();
    assert_eq!(frs.as_str(), "110000000001");
    roundtrip(frs);
    for cell in [
        IdCell::Integer(101778),
        IdCell::Float(101778.0),
        IdCell::Float(f64::NAN),
        IdCell::Missing,
        IdCell::Text("101778"),
        IdCell::Text("1.01778e5"),
        IdCell::Text(" 0000101778"),
        IdCell::Text("0000101778\n"),
        IdCell::Text("+0000101778"),
        IdCell::Text("００００１０１７７８"),
    ] {
        let error = SecCik::from_cell(cell).unwrap_err();
        assert_eq!(
            (error.code, error.subcase, error.exit_code),
            (511, "strict_string_parse", 5)
        );
        assert_eq!(error.raised_by(), "forl-types");
        assert!(error.fix().contains("original source text"));
    }
    for bad in [
        "1.10000000001e11",
        "11000000001",
        "010000000001",
        "110000000001 ",
    ] {
        assert!(EpaFrsRegistryId::parse(bad).is_err());
    }
    assert_eq!(PhmsaOpid::parse("00042").unwrap().as_str(), "00042");
    assert!(PhmsaOpid::from_cell(IdCell::Integer(42)).is_err());
    assert!(EiaSiteId::parse("1e3").is_err());
}

#[test]
fn identity_codecs_preserve_current_api_and_bind_the_identity_type() {
    roundtrip(SiteUid::parse("refinery-a").unwrap());
    roundtrip(UnitId::parse("refinery-a/FCC-001").unwrap());
    roundtrip(WorldId::parse("world-a").unwrap());
    roundtrip(VintageId::parse("2026-release").unwrap());
    roundtrip(ClockName::parse("hourly").unwrap());
    roundtrip(CalendarRuleId::parse("calendar:utc-month").unwrap());
    roundtrip(DesignId::parse("design:baseline-1").unwrap());
    roundtrip(SceFlagId::parse("pressure-boundary").unwrap());
    roundtrip(PassportId::parse("PP-SITE-000227-FCC-1-regen_temp").unwrap());
    roundtrip(UnitCardId::parse("card:fcc:l1:four-lump@1.0.0").unwrap());
    roundtrip(EpaEis::parse("0012345").unwrap());
    roundtrip(EpaCamd::parse("0007").unwrap());
    roundtrip(EcccGhgrpId::parse("G11234").unwrap());
    roundtrip(FercCid::parse("C000042").unwrap());
    roundtrip(QuebecSago::parse("00000042").unwrap());
    roundtrip(EpaNpdes::parse("TX0000042").unwrap());
    let world = WorldId::parse("same-text").unwrap();
    let tenant = TenantId::parse("same-text").unwrap();
    assert_ne!(world.encode(), tenant.encode());
    assert!(TenantId::decode(&world.encode()).is_err());
    assert_ne!(Verified::new(world).id(), Verified::new(tenant).id());
}

#[test]
fn fs_tokens_and_unit_card_names_validate_without_repair() {
    for value in ["nC7", "H2O", "fuel-gas", "v1.2_species-3"] {
        roundtrip(SpeciesToken::parse(value).unwrap());
        roundtrip(PackId::parse(value).unwrap());
        roundtrip(PackIdText::parse(value).unwrap());
    }
    assert!(SpeciesToken::parse(&"a".repeat(128)).is_ok());
    for value in [
        "",
        "-C7",
        "grade:naphtha",
        "site/naphtha",
        "H₂O",
        " H2O",
        "H2O\n",
    ] {
        assert!(SpeciesToken::parse(value).is_err(), "accepted {value:?}");
    }
    assert!(SpeciesToken::parse(&"a".repeat(129)).is_err());
    for valid in [
        "card:fcc:l0:stub@0.0.0",
        "card:fcc:l3:four-lump@1.2.3-rc.1+build.01",
    ] {
        roundtrip(UnitCardId::parse(valid).unwrap());
    }
    for invalid in [
        "card:FCC:l1:four-lump@1.0.0",
        "card:fcc:l4:four-lump@1.0.0",
        "card:fcc:l1:four-lump@01.0.0",
        "card:fcc:l1:four-lump@1.0",
        "card:fcc:l1:four-lump@1.0.0-01",
        "card:fcc:l1:four-lump@1.0.0+",
        "card:fcc:l1:four--lump@1.0.0",
        "card:fcc:l1:four-lump@1.0.0 ",
    ] {
        assert!(UnitCardId::parse(invalid).is_err(), "accepted {invalid:?}");
    }
    for invalid in [
        "PP-SITE-227-FCC-1-temperature",
        "PP-SITE-000227-FCC-0-temperature",
        "PP-SITE-000227-FCC-01-temperature",
    ] {
        assert!(PassportId::parse(invalid).is_err());
    }
}

#[test]
fn grade_and_string_refusals_survive_canonical_decoding_and_envelopes() {
    roundtrip(GradeToken::parse("grade:light-naphtha").unwrap());
    for bare in [
        "naphtha",
        "grade:",
        "grade:Light-Naphtha",
        "grade:light--naphtha",
    ] {
        let bytes = id_wire("GradeToken", bare.as_bytes());
        let error = GradeToken::decode(&bytes).unwrap_err();
        assert_eq!(
            (error.code(), error.subcase(), error.exit_code()),
            (112, "grade_token_bare_name", 3)
        );
        let asserted = Digest32::of(GradeToken::SCHEMA, &bytes);
        let EnvelopeError::Decode(preserved) =
            Verified::<GradeToken>::from_wire(asserted, &bytes).unwrap_err()
        else {
            panic!("semantic refusal must precede digest acceptance")
        };
        assert_eq!(preserved.code(), 112);
    }
    let bytes = id_wire("SecCik", b"101778");
    assert_eq!(SecCik::decode(&bytes).unwrap_err().code(), 511);
    assert_eq!(
        SecCik::decode(&id_wire("SecCik", &[0xff]))
            .unwrap_err()
            .code(),
        902
    );
    let mut version = Encoder::new();
    version.field(b"forl.id.v2");
    version.field(b"SecCik");
    version.field(b"0000101778");
    assert!(matches!(
        SecCik::decode(&version.into_bytes()),
        Err(IdDecodeError::Encoding(DecodeError {
            kind: DecodeErrorKind::UnknownVersion,
            ..
        }))
    ));
}

#[test]
fn content_references_bind_both_validated_name_and_digest() {
    let card = UnitCardRef {
        id: UnitCardId::parse("card:fcc:l1:four-lump@1.0.0").unwrap(),
        digest: Digest32::from_bytes([1; 32]),
    };
    roundtrip(card.clone());
    let snapshot = Verified::new(card.clone());
    let mut changed = card;
    changed.digest = Digest32::from_bytes([2; 32]);
    assert!(matches!(
        Verified::<UnitCardRef>::from_wire(snapshot.id(), &changed.encode()),
        Err(EnvelopeError::Identity(_))
    ));
    assert_ne!(snapshot.id(), Verified::new(changed).id());
    roundtrip(DependencyRef {
        kind: ReferenceKind::parse("solver").unwrap(),
        digest: Digest32::from_bytes([3; 32]),
    });
    roundtrip(TransformRef {
        kind: ReferenceKind::parse("quantizer").unwrap(),
        digest: Digest32::from_bytes([4; 32]),
    });
}
