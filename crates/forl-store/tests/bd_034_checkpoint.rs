//! BD-034.1 / BD-034.2 tests for MMR accumulation, inclusion proofs, `Checkpoint`,
//! `SegmentHeader`, and INV-STORE-03 secret-marker taint detection (§62.3, §62.7).

use forl_store::{
    Checkpoint, Journal, MemIndex, Metadata, MmrAccumulator, Projection, SegmentHeader,
    contains_secret_marker,
};
use forl_types::{
    AxisStamp, CanonicalRecord, Digest32, QuadTemporalStamp, RightsLabel, SchemaId, TimeAxis,
    UtcInstant,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let p = std::env::temp_dir().join(format!(
                "forl-store-ckpt-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&p) {
                Ok(()) => return Self(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{e}"),
            }
        }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn meta(i: i64) -> Metadata {
    Metadata {
        schema: SchemaId::parse("forl.test.record.v1").unwrap(),
        stamp: AxisStamp::Utc(
            QuadTemporalStamp::new(
                TimeAxis::Utc,
                (UtcInstant(0), UtcInstant(1)),
                None,
                UtcInstant(i),
                UtcInstant(i),
                None,
            )
            .unwrap(),
        ),
        rights: RightsLabel::default(),
        corrects: None,
    }
}

#[test]
fn mmr_inclusion_proofs_hold_across_all_sizes_and_reject_tampering() {
    let mut mmr = MmrAccumulator::new();
    let mut digests = Vec::new();

    // Test every size 1..=65, exercising all power-of-2 merges and multi-peak bags.
    for seq in 1..=65u64 {
        let d = Digest32::of("forl.test.mmr.v1", &seq.to_le_bytes());
        mmr.push(d);
        digests.push(d);
        assert_eq!(mmr.len(), seq);

        let root = mmr.root();
        // Verify inclusion proof for first, middle, and latest leaf at every size.
        for &target in &[1u64, seq.div_ceil(2), seq] {
            let proof = mmr
                .prove(target, digests[(target - 1) as usize])
                .expect("valid inclusion proof");
            assert!(
                proof.verify(root),
                "proof failed for seq={target} at size={seq}"
            );

            // Planted defect 1: wrong root fails verification.
            let bad_root = Digest32::of("forl.test.bad-root.v1", &seq.to_le_bytes());
            assert!(!proof.verify(bad_root));

            // Planted defect 2: tampered record digest fails verification.
            let mut tampered_leaf = proof.clone();
            tampered_leaf.record_digest = bad_root;
            assert!(!tampered_leaf.verify(root));

            // Planted defect 3: tampered sibling hash fails verification.
            if !proof.path.is_empty() {
                let mut tampered_path = proof.clone();
                tampered_path.path[0].sibling = bad_root;
                assert!(!tampered_path.verify(root));
            }
        }
    }

    // Rebuilding from the full digest slice reproduces the exact root.
    let rebuilt = MmrAccumulator::from_digests(&digests);
    assert_eq!(rebuilt.root(), mmr.root());
}

#[test]
fn journal_checkpoint_binds_head_mmr_and_projection_digest() {
    let dir = Scratch::new();
    let mut journal = Journal::create(&dir.0).expect("create journal");
    let mut index = MemIndex::default();

    let mut head = journal.head();
    for i in 1..=11u64 {
        let payload = format!("record-payload-{i}");
        head = journal
            .append(head, meta(i as i64), payload.as_bytes())
            .expect("append");
        let rec = journal.read(i).expect("read").expect("present");
        index.apply(&rec).expect("apply to MemIndex");
    }

    let ckpt = journal.checkpoint(Some(index.digest()));
    assert_eq!(ckpt.seq, 11);
    assert_eq!(ckpt.head, head.head);
    assert_eq!(ckpt.mmr_root, journal.mmr_root());
    assert_eq!(ckpt.projection, Some(index.digest()));

    // Every committed record has a valid MMR proof against the checkpoint's mmr_root.
    for seq in 1..=11u64 {
        let proof = journal.inclusion_proof(seq).expect("proof");
        assert!(proof.verify(ckpt.mmr_root));
    }
    assert!(journal.inclusion_proof(0).is_err());
    assert!(journal.inclusion_proof(12).is_err());

    // Checkpoint canonical encode/decode round-trips byte-for-byte.
    let mut signed = ckpt.clone();
    signed.signature = Some("ed25519:test-sig-ref".into());
    let encoded = <Checkpoint as CanonicalRecord>::encode(&signed);
    let decoded = <Checkpoint as CanonicalRecord>::decode(&encoded).expect("decode checkpoint");
    assert_eq!(decoded, signed);
    assert_eq!(decoded.digest(), signed.digest());

    // Trailing bytes rejected strictly.
    let mut trailing = encoded.clone();
    trailing.push(0x00);
    assert!(Checkpoint::decode(&trailing).is_err());

    // SegmentHeader canonical encode/decode round-trip.
    let seg = journal.segment_header();
    assert_eq!(seg.segment, 0);
    assert_eq!(seg.first_seq, 1);
    let seg_bytes = <SegmentHeader as CanonicalRecord>::encode(&seg);
    let seg_decoded = <SegmentHeader as CanonicalRecord>::decode(&seg_bytes).expect("decode seg");
    assert_eq!(seg_decoded, seg);
}

#[test]
fn secret_taint_detector_catches_planted_keys_and_accepts_honest_bytes() {
    assert!(!contains_secret_marker(
        b"clean refinery mass balance payload 1000 umol"
    ));
    assert!(contains_secret_marker(
        b"leaked -----BEGIN PRIVATE KEY----- payload"
    ));
    assert!(contains_secret_marker(
        b"embedded forl.secret.arena-root seed"
    ));

    // INV-STORE-03 wired directly into Journal::append: secret-bearing payloads refuse without advancing head.
    let dir = Scratch::new();
    let mut journal = Journal::create(&dir.0).expect("create journal");
    let before = journal.head();
    let err = journal
        .append(
            before,
            meta(1),
            b"leaked -----BEGIN OPENSSH PRIVATE KEY----- bytes",
        )
        .unwrap_err();
    assert!(matches!(err, forl_store::StoreError::Invalid(_)));
    assert_eq!(journal.head(), before);

    // SegmentHeader with first_seq == 0 refuses decode.
    let zero_seg = SegmentHeader {
        segment: 0,
        first_seq: 0,
        prev_last: before.head,
        codec: SegmentHeader::PROVISIONAL_CODEC_V1,
    };
    assert!(SegmentHeader::decode(&zero_seg.encode()).is_err());

    // MmrProof with flipped sibling side refuses verify.
    let h1 = journal.append(before, meta(2), b"clean-1").unwrap();
    let h2 = journal.append(h1, meta(3), b"clean-2").unwrap();
    let _h3 = journal.append(h2, meta(4), b"clean-3").unwrap();
    let root = journal.mmr_root();
    let mut proof = journal.inclusion_proof(1).unwrap();
    assert!(proof.verify(root));
    proof.path[0].side = forl_store::SiblingSide::Left;
    assert!(!proof.verify(root));
}
