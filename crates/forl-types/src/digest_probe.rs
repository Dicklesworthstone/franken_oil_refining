//! Watch digests as they are made, for measurements (feature `digest-probe`, off by default).
//!
//! A benchmark needs to know how many digests a step makes, of which schema and over how many bytes. The probe reports
//! each one and changes none. No program may decide anything by it.

use crate::Digest32;
use std::cell::RefCell;

/// One hash that was computed.
#[derive(Clone, Copy, Debug)]
pub struct HashedRecord<'a> {
    /// The schema tag, or `None` for plain content bytes.
    pub tag: Option<&'static str>,
    pub canonical: &'a [u8],
    pub digest: Digest32,
    /// Whether [`Digest32::verify`] recomputed a digest somebody already held.
    pub verification: bool,
}

type Probe = Box<dyn FnMut(HashedRecord<'_>)>;

thread_local! {
    static PROBE: RefCell<Option<Probe>> = const { RefCell::new(None) };
}

/// Puts the previous probe back, also when the work panics.
struct Restore(Option<Probe>);
impl Drop for Restore {
    fn drop(&mut self) {
        PROBE.set(self.0.take());
    }
}

/// Run `work` and report every hash that this thread computes meanwhile.
pub fn probe_digests<T>(
    probe: impl FnMut(HashedRecord<'_>) + 'static,
    work: impl FnOnce() -> T,
) -> T {
    let _restore = Restore(PROBE.replace(Some(Box::new(probe))));
    work()
}

/// Whether anybody looks. Only then does a digest encoder keep the bytes for the report.
pub(crate) fn watched() -> bool {
    PROBE.with_borrow(Option::is_some)
}

pub(crate) fn note(record: HashedRecord<'_>) {
    // The probe is taken out while it runs, so it may make digests of its own.
    if let Some(mut probe) = PROBE.take() {
        probe(record);
        PROBE.set(Some(probe));
    }
}
