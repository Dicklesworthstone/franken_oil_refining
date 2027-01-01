//! BD-049: the bytes of the forecast ledger's entries.

use forl_types::{DecodeErrorKind, Digest32, ForecastEntry, StoredForecast};

fn registration() -> StoredForecast {
    StoredForecast {
        body: b"{}".to_vec(),
        reader: "forl.forecast.v1@1".into(),
        typed: Digest32::of_content(b"typed"),
        format: Digest32::of_content(b"format"),
        envelope: b"found".to_vec(),
        tokens: vec![("a".into(), vec![0x30, 0]), ("b".into(), vec![0x30, 1])],
    }
}

fn refused(entry: ForecastEntry) -> DecodeErrorKind {
    ForecastEntry::decode(&entry.encode()).unwrap_err().kind
}

#[test]
fn an_entry_has_one_spelling_and_every_byte_counts() {
    let mut bare = registration();
    bare.tokens.clear();
    let entries = [
        ForecastEntry::Document(b"questions".to_vec()),
        ForecastEntry::Registration(registration()),
        ForecastEntry::Registration(bare),
    ];
    for entry in entries {
        let bytes = entry.encode();
        assert_eq!(ForecastEntry::decode(&bytes).as_ref(), Ok(&entry));
        for end in 0..bytes.len() {
            // Cut between two tokens, it is an entry with fewer tokens. No other cut can be read.
            if let Ok(shorter) = ForecastEntry::decode(&bytes[..end]) {
                assert_ne!(shorter, entry);
                assert_eq!(shorter.encode(), bytes[..end]);
                assert!(matches!(shorter, ForecastEntry::Registration(_)));
            }
        }
        for at in 0..bytes.len() {
            let mut flipped = bytes.clone();
            flipped[at] ^= 1;
            if let Ok(other) = ForecastEntry::decode(&flipped) {
                assert_ne!(other, entry, "byte {at}");
                assert_eq!(other.encode(), flipped, "byte {at}");
            }
        }
        let more = [bytes.as_slice(), &[0]].concat();
        assert!(ForecastEntry::decode(&more).is_err());
    }
}

#[test]
fn an_entry_with_a_part_missing_is_refused() {
    let spoilt: [fn(&mut StoredForecast); 7] = [
        |r| r.body.clear(),
        |r| r.reader = " ".into(),
        |r| r.envelope.clear(),
        |r| r.tokens[1].1.clear(),
        |r| r.tokens[0].0 = " ".into(),
        |r| r.tokens.swap(0, 1),
        |r| r.tokens[1].0 = "a".into(),
    ];
    for (i, spoil) in spoilt.into_iter().enumerate() {
        let mut entry = registration();
        spoil(&mut entry);
        let kind = refused(ForecastEntry::Registration(entry));
        assert_eq!(kind, DecodeErrorKind::InvalidValue, "{i}");
    }
    let empty = refused(ForecastEntry::Document(Vec::new()));
    assert_eq!(empty, DecodeErrorKind::InvalidValue);

    let mut version = ForecastEntry::Document(b"questions".to_vec()).encode();
    let digit = version.iter().position(|byte| *byte == b'1').unwrap();
    version[digit] = b'2';
    let kind = ForecastEntry::decode(&version).unwrap_err().kind;
    assert_eq!(kind, DecodeErrorKind::UnknownVersion);
}
