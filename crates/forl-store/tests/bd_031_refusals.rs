use forl_store::{Anchor, BlobStore, CasError, Journal, StoreError};
use forl_types::{DecodeError, DecodeErrorKind, Digest32, Refusal, RefusalAdapterError, Verified};
use std::{
    fs, io,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "forl-refusal-store-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test directory: {error}"),
            }
        }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn roundtrip(refusal: &Refusal) {
    let snapshot = Verified::new(refusal.clone());
    let wire = Verified::<Refusal>::from_wire(snapshot.id(), snapshot.canonical_bytes()).unwrap();
    assert_eq!(wire.body().unwrap(), *refusal);
}

#[test]
fn actual_missing_and_corrupt_blobs_have_distinct_registered_remedies() {
    let scratch = Scratch::new();
    let store = BlobStore::open(&scratch.0).unwrap();
    let blob = store.put(b"durable evidence").unwrap();
    let path = scratch.0.join("cas").join(blob.digest.to_string());

    fs::write(&path, b"corrupt evidence").unwrap();
    let error = store.read(blob).unwrap_err();
    let refusal = error.to_refusal().unwrap().unwrap();
    assert_eq!(refusal.code().value(), 505);
    assert_eq!(refusal.exit().value(), 8);
    assert_eq!(refusal.raised_by(), "forl-store");
    assert!(refusal.what().contains(&blob.digest.to_string()));
    roundtrip(&refusal);

    fs::remove_file(&path).unwrap();
    let error = store.read(blob).unwrap_err();
    let refusal = error.to_refusal().unwrap().unwrap();
    assert_eq!(refusal.code().value(), 506);
    assert_eq!(refusal.exit().value(), 5);
    assert!(refusal.what().contains(&blob.digest.to_string()));
    assert!(refusal.what().contains("NotFound"));
    roundtrip(&refusal);
}

#[test]
fn opening_a_missing_journal_retains_the_failed_path() {
    let scratch = Scratch::new();
    let Err(error) = Journal::open(&scratch.0) else {
        panic!("missing log must not open");
    };
    let refusal = error.to_refusal().unwrap().unwrap();
    assert_eq!(refusal.code().value(), 506);
    assert_eq!(refusal.subcase(), None);
    assert!(refusal.what().contains("journal.provisional"));
    assert!(
        refusal
            .what()
            .contains(scratch.0.file_name().unwrap().to_str().unwrap())
    );
    assert!(!scratch.0.join("journal.provisional").exists());
}

#[test]
fn journal_conflict_and_corruption_keep_anchor_and_offset_diagnostics() {
    let expected = Anchor {
        seq: 1,
        head: Digest32::from_bytes([1; 32]),
    };
    let actual = Anchor {
        seq: 2,
        head: Digest32::from_bytes([2; 32]),
    };
    let stale = StoreError::StaleAnchor { expected, actual };
    let refusal = stale.to_refusal().unwrap().unwrap();
    assert_eq!(refusal.code().value(), 502);
    assert_eq!(refusal.exit().value(), 6);
    assert!(refusal.what().contains(&expected.head.to_string()));
    assert!(refusal.what().contains(&actual.head.to_string()));
    roundtrip(&refusal);

    let refusal = StoreError::Corrupt { offset: 4096 }
        .to_refusal()
        .unwrap()
        .unwrap();
    assert_eq!(refusal.code().value(), 505);
    assert_eq!(refusal.subcase(), Some("mid_log_corruption"));
    assert_eq!(refusal.exit().value(), 8);
    assert!(refusal.what().contains("4096"));
    assert!(refusal.what().contains("never truncate"));
    roundtrip(&refusal);
}

#[test]
fn relayed_codec_errors_keep_the_type_crate_raise_site() {
    let error = StoreError::Codec(DecodeError {
        kind: DecodeErrorKind::UnknownVersion,
        schema: "forl.log.v1",
        field: 0,
        offset: 44,
    });
    let refusal = error.to_refusal().unwrap().unwrap();
    assert_eq!(refusal.code().value(), 902);
    assert_eq!(refusal.subcase(), Some("canonical_decode_rejected"));
    assert_eq!(refusal.raised_by(), "forl-types");
    assert_eq!(refusal.exit().value(), 5);
    assert!(refusal.what().contains("44"));
    assert!(refusal.what().contains("forl.log.v1"));

    let mut forged = forl_types::GradeToken::parse("WCS").unwrap_err();
    forged.exit_code = 8;
    assert!(matches!(
        StoreError::Id(forged).to_refusal(),
        Err(RefusalAdapterError::InconsistentMetadata { field: "exit", .. })
    ));
}

#[test]
fn unmapped_write_failures_do_not_acquire_a_guessed_refusal() {
    assert!(StoreError::ReopenRequired.to_refusal().unwrap().is_none());
    assert!(
        StoreError::Invalid("future correction")
            .to_refusal()
            .unwrap()
            .is_none()
    );
    let io = CasError::Io {
        path: PathBuf::from("unwritten"),
        source: io::Error::other("write interrupted"),
    };
    assert!(io.to_refusal().unwrap().is_none());
}
