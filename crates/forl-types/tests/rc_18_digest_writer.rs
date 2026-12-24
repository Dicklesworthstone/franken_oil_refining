//! A digest made field by field is the digest of the whole record (RC-18.2).

use forl_types::{Digest32, DigestEncoder, Encoder, Fields};
use fs_blake3::Blake3;

const TAG: &str = "test.rc-18-2";

/// SplitMix64: a fixed seed gives the same records on every machine.
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

/// A record is a list of fields. A field is plain bytes or a whole record.
enum Field {
    Plain(Vec<u8>),
    Record(Vec<Field>),
}

fn record(random: &mut Random, depth: usize) -> Vec<Field> {
    (0..random.below(9))
        .map(|_| match random.below(5) {
            0 if depth > 0 => Field::Record(record(random, depth - 1)),
            1 => Field::Plain(random.bytes(0)),
            2 => Field::Plain({
                let n = random.below(3000);
                random.bytes(n)
            }),
            _ => Field::Plain({
                let n = random.below(40);
                random.bytes(n)
            }),
        })
        .collect()
}

fn write(fields: &[Field], out: &mut impl Fields) {
    for field in fields {
        match field {
            Field::Plain(bytes) => out.field(bytes),
            Field::Record(inner) => out.field(&in_memory(inner)),
        }
    }
}

fn in_memory(fields: &[Field]) -> Vec<u8> {
    let mut bytes = Encoder::new();
    write(fields, &mut bytes);
    bytes.into_bytes()
}

fn streamed(fields: &[Field]) -> Digest32 {
    let mut digest = DigestEncoder::new(TAG);
    write(fields, &mut digest);
    digest.digest()
}

#[test]
fn streamed_equals_vector() {
    let mut random = Random(182);
    let mut longest = 0;
    for _ in 0..2_000 {
        let fields = record(&mut random, 3);
        let bytes = in_memory(&fields);
        longest = longest.max(bytes.len());
        assert_eq!(streamed(&fields), Digest32::of(TAG, &bytes));
    }
    assert!(
        longest > 8 * 1024,
        "records reach over several chunks: {longest}"
    );
}

/// BLAKE3 works in chunks of 1,024 bytes, and the tag stands in front of the record.
#[test]
fn chunk_boundaries_do_not_matter() {
    let front = 1 + TAG.len();
    for total in [1_023, 1_024, 1_025, 2_047, 2_048, 2_049, 3_072] {
        // A field of 128 bytes or more has a length of two bytes.
        for last in [1, 63, 64, 65, 127] {
            let first = total - front - (1 + last) - 2;
            let fields = [Field::Plain(vec![7; first]), Field::Plain(vec![9; last])];
            let bytes = in_memory(&fields);
            assert_eq!(front + bytes.len(), total);
            assert_eq!(
                streamed(&fields),
                Digest32::of(TAG, &bytes),
                "{total}, {last}"
            );
        }
    }
}

/// The encoder holds up to 512 bytes back. Whatever waits when a long piece comes stays in front of it.
#[test]
fn no_piece_is_lost_or_overtaken_where_the_held_bytes_end() {
    let mut random = Random(512);
    for waiting in [0, 1, 100, 383, 384, 385, 509, 510, 511, 512, 513] {
        for next in [0, 1, 2, 127, 128, 510, 511, 512, 513, 514, 1_025] {
            let fields = [waiting, next, 3].map(|size| Field::Plain(random.bytes(size)));
            let bytes = in_memory(&fields);
            assert_eq!(
                streamed(&fields),
                Digest32::of(TAG, &bytes),
                "{waiting}, {next}"
            );
        }
    }
}

#[test]
fn every_way_to_cut_a_record_into_updates_gives_one_digest() {
    let mut random = Random(1_024);
    for _ in 0..500 {
        let size = random.below(5_000);
        let bytes = random.bytes(size);
        let mut cut = Blake3::new();
        let mut rest = &bytes[..];
        while !rest.is_empty() {
            let (head, tail) = rest.split_at(random.below(rest.len().min(1_500) + 1));
            cut.update(head);
            rest = tail;
        }
        assert_eq!(cut.finalize(), fs_blake3::hash_bytes(&bytes));
    }
}

/// The same bytes in other fields are another record.
#[test]
fn a_moved_field_boundary_changes_the_digest() {
    let of = |parts: &[&[u8]]| {
        let fields: Vec<_> = parts
            .iter()
            .map(|part| Field::Plain(part.to_vec()))
            .collect();
        streamed(&fields)
    };
    let records = [
        of(&[b"ab", b"c"]),
        of(&[b"a", b"bc"]),
        of(&[b"abc"]),
        of(&[b"ab", b"c", b""]),
    ];
    for (k, one) in records.iter().enumerate() {
        assert!(records[..k].iter().all(|other| other != one));
    }
}

/// Values of one width go in as one piece where they fit (RC-18.7). The record is that of the single fields, wherever the held bytes end.
#[test]
fn values_in_one_piece_are_the_fields_one_by_one() {
    fn write<const WIDTH: usize, const N: usize>(
        out: &mut impl Fields,
        parts: (&[u8], [[u8; WIDTH]; N], &[u8]),
    ) {
        out.field(parts.0);
        out.fields(parts.1);
        out.field(parts.2);
    }
    fn piece<const WIDTH: usize, const N: usize>(random: &mut Random, waiting: usize) {
        let (front, back) = (random.bytes(waiting), random.bytes(waiting % 7));
        let values: [[u8; WIDTH]; N] =
            std::array::from_fn(|_| random.bytes(WIDTH).try_into().unwrap());
        let mut single = Encoder::new();
        single.field(&front);
        values.iter().for_each(|value| single.field(value));
        single.field(&back);
        let single = single.into_bytes();

        let (mut kept, mut digest) = (Encoder::new(), DigestEncoder::new(TAG));
        write(&mut kept, (&front, values, &back));
        write(&mut digest, (&front, values, &back));
        let case = format!("{N} values of {WIDTH} bytes behind {waiting}");
        assert_eq!(kept.into_bytes(), single, "{case}");
        assert_eq!(digest.digest(), Digest32::of(TAG, &single), "{case}");
    }
    let random = &mut Random(187);
    for waiting in 0..=520 {
        piece::<0, 3>(random, waiting);
        piece::<1, 1>(random, waiting);
        piece::<4, 1>(random, waiting);
        piece::<8, 0>(random, waiting);
        piece::<8, 8>(random, waiting);
        // 504, 512 and 513 bytes, where 512 are held at most.
        piece::<8, 56>(random, waiting);
        piece::<127, 4>(random, waiting);
        piece::<8, 57>(random, waiting);
        // From 128 bytes on a length has two bytes.
        piece::<128, 2>(random, waiting);
        piece::<600, 1>(random, waiting);
    }
}
