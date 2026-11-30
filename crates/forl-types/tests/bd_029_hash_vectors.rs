//! Official known-answer coverage of the selected leaf; no qualification claim.
use forl_types::Digest32;

#[test]
fn all_official_unkeyed_blake3_vectors_and_streaming_boundaries() {
    let fixture = include_str!("../../../tests/fixtures/bd_029/blake3_vectors.tsv");
    let mut count = 0;
    for line in fixture
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
    {
        let mut columns = line.split_whitespace();
        let length: usize = columns.next().unwrap().parse().unwrap();
        let expected: Digest32 = columns.next().unwrap().parse().unwrap();
        let input: Vec<u8> = (0..length).map(|i| (i % 251) as u8).collect();
        assert_eq!(
            fs_blake3::hash_bytes(&input).as_bytes(),
            expected.as_bytes(),
            "length {length}"
        );
        for chunk_size in [1, 63, 64, 1023, 1024, 1025] {
            let mut incremental = fs_blake3::Blake3::new();
            for chunk in input.chunks(chunk_size) {
                incremental.update(chunk);
            }
            assert_eq!(
                incremental.finalize().as_bytes(),
                expected.as_bytes(),
                "length {length}, chunk {chunk_size}"
            );
        }
        let mut planted = *expected.as_bytes();
        planted[0] ^= 1;
        assert_ne!(
            fs_blake3::hash_bytes(&input).as_bytes(),
            &planted,
            "planted wrong digest"
        );
        count += 1;
    }
    assert_eq!(count, 35);
}

#[test]
fn variable_length_domain_tags_are_unambiguous() {
    // Plain tag || body would give identical preimages for these two pairs.
    assert_ne!(Digest32::of("forl.a", b"bc"), Digest32::of("forl.ab", b"c"));
    assert_ne!(Digest32::of("forl.a", b""), Digest32::of("forl.", b"a"));
}
