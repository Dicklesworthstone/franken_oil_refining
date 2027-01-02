//! A folder for one test. It goes when the test is over, and stays when the test has failed, for whoever looks into it.

use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Scratch(PathBuf);

impl Scratch {
    /// Among the temporary files of this machine.
    #[allow(
        dead_code,
        reason = "not every program that includes this file uses both"
    )]
    pub fn new(name: &str) -> Self {
        Self::at(std::env::temp_dir().join(format!("forl-{name}-{}", std::process::id())))
    }

    /// In Cargo's own folder for tests, which may lie on another disk. It is for what is large, or has a workspace in it.
    #[allow(
        dead_code,
        reason = "not every program that includes this file uses both"
    )]
    pub fn in_target(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let (run, next) = (std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let name = format!("{name}-{run}-{next}");
        Self::at(Path::new(env!("CARGO_TARGET_TMPDIR")).join(name))
    }

    fn at(folder: PathBuf) -> Self {
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }
}

impl Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
}
