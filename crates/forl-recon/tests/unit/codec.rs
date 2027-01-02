//! Lifted from fmine-core@a99a6eccb5, `crates/fmine-core/src/codec.rs` (MIT with the OpenAI/Anthropic rider). Changed: only its tests, in a file of their own.
//!
use super::*;

mod tests {
    use super::*;

    #[test]
    fn test_crc32c_iscsi_known_answer() {
        // RFC 3720 / iSCSI standard check value for "123456789" is 0xE3069283.
        assert_eq!(crc32c(b"123456789"), 0xE306_9283);
    }

    #[test]
    fn test_frame_roundtrip_and_tamper_detection() {
        let mut enc = Encoder::new_frame(*b"TEST", 1);
        enc.put_u64(0xCAFE_BABE_1234_5678);
        enc.put_str("ngm-carlin");
        let mut bytes = enc.finish();

        let mut dec = Decoder::open_frame(&bytes, *b"TEST", 1, 1).unwrap();
        assert_eq!(dec.get_u64().unwrap(), 0xCAFE_BABE_1234_5678);
        assert_eq!(dec.get_str(64).unwrap(), "ngm-carlin");
        dec.finish().unwrap();

        // Flip 1 bit in payload -> CRC32C must fail.
        bytes[12] ^= 0x01;
        assert!(matches!(
            Decoder::open_frame(&bytes, *b"TEST", 1, 1),
            Err(CodecError::CrcMismatch { .. })
        ));
    }

    /// A frame with `tag`, `version` and the body `write` produces.
    fn framed(tag: [u8; 4], version: u16, write: impl FnOnce(&mut Encoder)) -> Vec<u8> {
        let mut enc = Encoder::new_frame(tag, version);
        write(&mut enc);
        enc.finish()
    }

    /// `bytes` with the frame's leading bytes replaced and its CRC32C recomputed, so only the header is wrong.
    fn reheader(mut bytes: Vec<u8>, at: usize, with: &[u8]) -> Vec<u8> {
        bytes[at..at + with.len()].copy_from_slice(with);
        let end = bytes.len() - 4;
        let crc = crc32c(&bytes[..end]).to_le_bytes();
        bytes[end..].copy_from_slice(&crc);
        bytes
    }

    #[test]
    fn test_each_header_error_is_its_own_variant() {
        let good = framed(*b"TEST", 2, |e| e.put_u8(7));
        assert_eq!(
            Decoder::open_frame(&good[..13], *b"TEST", 1, 2).unwrap_err(),
            CodecError::UnexpectedEof {
                needed: 14,
                remaining: 13
            }
        );
        assert_eq!(
            Decoder::open_frame(&reheader(good.clone(), 0, b"FMNX"), *b"TEST", 1, 2).unwrap_err(),
            CodecError::InvalidMagic(*b"FMNX")
        );
        assert_eq!(
            Decoder::open_frame(&good, *b"OTHR", 1, 2).unwrap_err(),
            CodecError::UnexpectedTag {
                actual: *b"TEST",
                expected: *b"OTHR"
            }
        );
        for (min, max) in [(3, 4), (0, 1)] {
            assert_eq!(
                Decoder::open_frame(&good, *b"TEST", min, max).unwrap_err(),
                CodecError::UnsupportedVersion {
                    actual: 2,
                    min_supported: min,
                    max_supported: max
                }
            );
        }
        // Readers accept N and N-1.
        for version in [1, 2] {
            let bytes = framed(*b"TEST", version, |e| e.put_u8(7));
            assert_eq!(
                Decoder::open_frame(&bytes, *b"TEST", 1, 2)
                    .unwrap()
                    .version(),
                version
            );
        }
    }

    #[test]
    fn test_each_body_error_is_its_own_variant() {
        let bytes = framed(*b"TEST", 1, |e| {
            e.put_u16(9);
            e.put_bytes(&[0xFF, 0xFE]);
        });
        let mut dec = Decoder::open_frame(&bytes, *b"TEST", 1, 1).unwrap();
        assert_eq!(dec.get_u16().unwrap(), 9);
        let mut short = dec.clone();
        assert_eq!(
            short.get_bytes(1).unwrap_err(),
            CodecError::LengthOutOfBounds { len: 2, max: 1 }
        );
        assert_eq!(dec.clone().get_str(8).unwrap_err(), CodecError::InvalidUtf8);
        assert_eq!(
            dec.clone().finish().unwrap_err(),
            CodecError::TrailingBytes(6)
        );
        assert_eq!(
            dec.get_i128().unwrap_err(),
            CodecError::UnexpectedEof {
                needed: 16,
                remaining: 6
            }
        );

        // A length prefix past the bytes left is an EOF, not a read past the frame.
        let long = framed(*b"TEST", 1, |e| e.put_u32(1_000));
        let mut dec = Decoder::open_frame(&long, *b"TEST", 1, 1).unwrap();
        assert_eq!(
            dec.get_bytes(usize::MAX).unwrap_err(),
            CodecError::UnexpectedEof {
                needed: 1_000,
                remaining: 0
            }
        );
        // The global cap applies whatever the caller's bound.
        let huge = framed(*b"TEST", 1, |e| e.put_u32(u32::MAX));
        let mut dec = Decoder::open_frame(&huge, *b"TEST", 1, 1).unwrap();
        assert_eq!(
            dec.get_bytes(usize::MAX).unwrap_err(),
            CodecError::LengthOutOfBounds {
                len: u32::MAX as usize,
                max: MAX_FRAME_BYTES
            }
        );
    }

    #[test]
    fn test_canonical_seq_round_trips_and_refuses_disorder() {
        let set: std::collections::BTreeSet<u64> = [40, 3, 17, 99].into_iter().collect();
        let items: Vec<u64> = set.iter().copied().collect();
        let bytes = framed(*b"TEST", 1, |e| {
            e.put_canonical_seq(&items, |e, v| e.put_u64(*v)).unwrap();
        });
        let mut dec = Decoder::open_frame(&bytes, *b"TEST", 1, 1).unwrap();
        assert_eq!(dec.get_canonical_seq(4, Decoder::get_u64).unwrap(), items);
        dec.finish().unwrap();

        // The encoder refuses disorder and repeats, and writes nothing.
        for bad in [vec![3u64, 2], vec![5, 5]] {
            let mut enc = Encoder::new_frame(*b"TEST", 1);
            assert_eq!(
                enc.put_canonical_seq(&bad, |e, v| e.put_u64(*v)),
                Err(CodecError::NonCanonicalOrder)
            );
            assert_eq!(enc.finish().len(), 14);
        }
        // The decoder refuses them too, and a count over the caller's bound.
        for (count, body) in [(2u32, [3u64, 2]), (2, [5, 5])] {
            let bytes = framed(*b"TEST", 1, |e| {
                e.put_u32(count);
                body.iter().for_each(|v| e.put_u64(*v));
            });
            let mut dec = Decoder::open_frame(&bytes, *b"TEST", 1, 1).unwrap();
            assert_eq!(
                dec.clone()
                    .get_canonical_seq(2, Decoder::get_u64)
                    .unwrap_err(),
                CodecError::NonCanonicalOrder
            );
            assert_eq!(
                dec.get_canonical_seq(1, Decoder::get_u64).unwrap_err(),
                CodecError::LengthOutOfBounds { len: 2, max: 1 }
            );
        }
        // A huge count in a short frame fails at the first missing element, without reserving for the count.
        let bytes = framed(*b"TEST", 1, |e| e.put_u32(u32::MAX));
        let mut dec = Decoder::open_frame(&bytes, *b"TEST", 1, 1).unwrap();
        assert!(matches!(
            dec.get_canonical_seq(usize::MAX, Decoder::get_u64),
            Err(CodecError::UnexpectedEof { needed: 8, .. })
        ));
    }

    #[test]
    fn test_every_error_displays_a_message() {
        let all = [
            CodecError::InvalidMagic(*b"FMNX"),
            CodecError::UnexpectedTag {
                actual: *b"AAAA",
                expected: *b"BBBB",
            },
            CodecError::UnsupportedVersion {
                actual: 9,
                min_supported: 1,
                max_supported: 2,
            },
            CodecError::UnexpectedEof {
                needed: 2,
                remaining: 1,
            },
            CodecError::LengthOutOfBounds { len: 2, max: 1 },
            CodecError::InvalidUtf8,
            CodecError::NonCanonicalOrder,
            CodecError::TrailingBytes(3),
            CodecError::CrcMismatch {
                computed: 1,
                stored: 2,
            },
        ];
        let texts: std::collections::BTreeSet<String> =
            all.iter().map(ToString::to_string).collect();
        assert_eq!(texts.len(), all.len(), "two errors print the same text");
    }
}
