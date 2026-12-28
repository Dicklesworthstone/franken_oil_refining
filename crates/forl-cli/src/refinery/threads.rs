//! The threads that `forl` brings to the refinery's library, which starts none of its own.
//!
//! Tests and examples of forl-archetype and forl-flowsheet take this file in by its path.
//!
//! numbers: none

use super::Crew;
use std::sync::atomic::{AtomicUsize, Ordering};

/// One for every processor. Whichever is free takes the next question.
pub struct Threads;

impl Crew for Threads {
    fn each<S: Sync, T: Send>(&self, all: &[S], of: impl Fn(&S) -> T + Sync) -> Vec<T> {
        let next = AtomicUsize::new(0);
        let work = || {
            let mut told = Vec::new();
            loop {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some(one) = all.get(at) else {
                    return told;
                };
                told.push((at, of(one)));
            }
        };
        let processors = std::thread::available_parallelism().map_or(1, usize::from);
        let mut told: Vec<_> = std::thread::scope(|scope| {
            let threads: Vec<_> = (0..processors.min(all.len()))
                .map(|_| scope.spawn(work))
                .collect();
            let told = threads
                .into_iter()
                .flat_map(|thread| thread.join().unwrap());
            told.collect()
        });
        told.sort_by_key(|(at, _)| *at);
        told.into_iter().map(|(_, one)| one).collect()
    }
}
