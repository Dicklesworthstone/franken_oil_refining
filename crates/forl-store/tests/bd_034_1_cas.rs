use forl_store::{BlobStore, CasError, CasRef};
use forl_types::Digest32;
use std::{
    fs, io,
    path::PathBuf,
    sync::{
        Barrier,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let dir = std::env::temp_dir().join(format!(
                "forl-cas-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&dir) {
                Ok(()) => return Self(dir),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create scratch directory: {e}"),
            }
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn round_trip_is_domain_separated_and_survives_reopen() {
    let root = Scratch::new();
    let store = BlobStore::open(&root.0).unwrap();
    let data = vec![0xf0; 16385];
    for bytes in [&[][..], b"small", data.as_slice()] {
        let blob = store.put(bytes).unwrap();
        assert_eq!(blob.digest, Digest32::of("forl.cas.v1", bytes));
        assert_ne!(blob.digest, Digest32::of("forl.log.v1", bytes));
        assert_eq!(blob.len, bytes.len() as u64);
        assert_eq!(store.put(bytes).unwrap(), blob);
        let reopened = BlobStore::open(&root.0).unwrap();
        assert_eq!(reopened.read(blob).unwrap(), bytes);
    }
}

#[test]
fn corrupt_existing_object_is_never_replaced() {
    let root = Scratch::new();
    let store = BlobStore::open(&root.0).unwrap();
    let blob = store.put(b"abc").unwrap();
    let path = root.0.join("cas").join(blob.digest.to_string());
    let wrong_length = CasRef { len: 42, ..blob };
    assert_eq!(
        store.read(wrong_length).unwrap_err().refusal_code(),
        Some(505)
    );
    for bad in [&b"xyz"[..], b"", b"extra"] {
        fs::write(&path, bad).unwrap();
        assert!(
            matches!(store.read(blob), Err(CasError::Mismatch { digest }) if digest == blob.digest)
        );
        assert_eq!(store.put(b"abc").unwrap_err().refusal_code(), Some(505));
        assert_eq!(fs::read(&path).unwrap(), bad);
    }
    fs::remove_file(&path).unwrap();
    let err = store.read(blob).unwrap_err();
    assert_eq!(err.refusal_code(), Some(506));
    assert!(matches!(err, CasError::Unreadable { digest, .. } if digest == blob.digest));
}

#[test]
fn concurrent_publishers_return_one_complete_object() {
    let root = Scratch::new();
    let store = BlobStore::open(&root.0).unwrap();
    let data = vec![0xab; 128 * 1024];
    let barrier = Barrier::new(8);
    thread::scope(|scope| {
        let mut workers = Vec::new();
        for _ in 0..8 {
            workers.push(scope.spawn(|| {
                barrier.wait();
                let blob = store.put(&data).unwrap();
                assert_eq!(store.read(blob).unwrap(), data);
                blob
            }));
        }
        let results: Vec<_> = workers.into_iter().map(|w| w.join().unwrap()).collect();
        assert!(results.iter().all(|b| *b == results[0]));
    });
    assert_eq!(fs::read_dir(root.0.join("cas")).unwrap().count(), 1);
}
