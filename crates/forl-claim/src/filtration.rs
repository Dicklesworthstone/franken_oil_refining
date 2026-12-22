//! Shared public information history for planning, contracts and staged
//! investments (§26.2, §29.9, §32.3). Input stamps must come from the
//! admitted observation record on one simulation axis. Branch labels,
//! probabilities and private provenance never identify a decision class.

pub use forl_types::SimTimeNs;
use forl_types::{Digest32, Encoder};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct InfoFiltrationId(pub Digest32);

impl InfoFiltrationId {
    /// Identifies the observation and tie rules independently of the tree.
    pub fn shared() -> Self {
        Self(Digest32::of(
            "forl.claim.filtration.v1",
            b"published-inclusive/by-time-key/all-revisions",
        ))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FiltrationError {
    ReleasedBeforeSample,
    ReleasedBeforePurchase,
    AmbiguousRelease { key: Digest32, at: SimTimeNs },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Origin {
    Market,
    Lab {
        sampled: SimTimeNs,
        ordered: Option<SimTimeNs>,
    },
}

/// The key identifies the observable, and the value is the canonical
/// public payload digest. Neither may embed a scenario or private run id.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InfoKey {
    key: Digest32,
    value: Digest32,
    available: SimTimeNs,
    origin: Option<Origin>,
    source: Option<Digest32>,
}

impl InfoKey {
    pub fn market(key: Digest32, value: Digest32, published: SimTimeNs) -> Self {
        Self {
            key,
            value,
            available: published,
            origin: Some(Origin::Market),
            source: None,
        }
    }

    pub fn lab(
        key: Digest32,
        value: Digest32,
        sampled: SimTimeNs,
        released: SimTimeNs,
    ) -> Result<Self, FiltrationError> {
        if released < sampled {
            return Err(FiltrationError::ReleasedBeforeSample);
        }
        Ok(Self {
            key,
            value,
            available: released,
            origin: Some(Origin::Lab {
                sampled,
                ordered: None,
            }),
            source: None,
        })
    }

    /// Retained samples may predate the order. The result is observable
    /// only at release, which must follow or coincide with both events.
    pub fn purchased(
        key: Digest32,
        value: Digest32,
        ordered: SimTimeNs,
        sampled: SimTimeNs,
        released: SimTimeNs,
    ) -> Result<Self, FiltrationError> {
        if released < ordered {
            return Err(FiltrationError::ReleasedBeforePurchase);
        }
        let mut event = Self::lab(key, value, sampled, released)?;
        event.origin = Some(Origin::Lab {
            sampled,
            ordered: Some(ordered),
        });
        Ok(event)
    }

    /// Bind the trusted evidence reference for independent replay. Private
    /// source ids cannot be used to split otherwise identical observations.
    pub fn with_source(mut self, source: Digest32) -> Self {
        self.source = Some(source);
        self
    }

    pub fn key(&self) -> Digest32 {
        self.key
    }
    pub fn value(&self) -> Digest32 {
        self.value
    }
    pub fn available(&self) -> SimTimeNs {
        self.available
    }

    /// Canonical public release event, independent of its private origin.
    pub fn event(&self) -> Digest32 {
        let mut e = Encoder::new();
        e.field(self.key.as_bytes());
        e.field(self.value.as_bytes());
        e.field(&self.available.0.to_le_bytes());
        Digest32::of("forl.claim.observation-release.v1", &e.into_bytes())
    }

    fn project(&mut self, evidence: &mut Encoder) {
        match self.origin.take() {
            None => evidence.field(&[0]),
            Some(Origin::Market) => evidence.field(&[1]),
            Some(Origin::Lab { sampled, ordered }) => {
                evidence.field(&[2, u8::from(ordered.is_some())]);
                evidence.field(&sampled.0.to_le_bytes());
                if let Some(t) = ordered {
                    evidence.field(&t.0.to_le_bytes());
                }
            }
        }
        if let Some(source) = self.source.take() {
            evidence.field(source.as_bytes());
        } else {
            evidence.field(&[]);
        }
    }
}

/// Trusted-side input. Only released prefixes can condition actions. Keep
/// every revision so a later correction cannot erase a past distinction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct History {
    keys: Vec<InfoKey>,
    prefixes: Vec<Digest32>,
    digest: Digest32,
}

impl Default for History {
    fn default() -> Self {
        Self::new(Vec::new()).expect("empty history has no conflicts")
    }
}

impl History {
    pub fn new(mut keys: Vec<InfoKey>) -> Result<Self, FiltrationError> {
        keys.sort_unstable_by_key(|k| (k.available, k.key));
        for pair in keys.windows(2) {
            let a = pair[0];
            if a.available == pair[1].available && a.key == pair[1].key {
                return Err(FiltrationError::AmbiguousRelease {
                    key: a.key,
                    at: a.available,
                });
            }
        }
        let mut evidence = Encoder::new();
        let mut prefix = InfoFiltrationId::shared().0;
        let mut prefixes = Vec::with_capacity(keys.len());
        for key in &mut keys {
            let mut next = Encoder::new();
            next.field(prefix.as_bytes());
            next.field(key.event().as_bytes());
            prefix = Digest32::of("forl.claim.observation-prefix.v1", &next.into_bytes());
            prefixes.push(prefix);
            key.project(&mut evidence);
        }
        evidence.field(prefix.as_bytes());
        let digest = Digest32::of("forl.claim.trusted-history.v1", &evidence.into_bytes());
        Ok(Self {
            keys,
            prefixes,
            digest,
        })
    }

    /// Full provenance including future releases, solely for binding the
    /// trusted replay input. Never use this digest as a decision key.
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    /// Complete public history through this instant, including every release
    /// at the same tick and no private sampling or purchase metadata.
    pub fn released(&self, at: SimTimeNs) -> &[InfoKey] {
        &self.keys[..self.keys.partition_point(|k| k.available <= at)]
    }

    pub fn visible(&self, key: Digest32, at: SimTimeNs) -> bool {
        self.released(at).iter().any(|k| k.key == key)
    }

    /// Decision key in logarithmic time. A future revision cannot change
    /// this prefix, even when histories have different total lengths.
    pub fn at(&self, at: SimTimeNs) -> Digest32 {
        match self.released(at).len() {
            0 => InfoFiltrationId::shared().0,
            n => self.prefixes[n - 1],
        }
    }
}

/// Recompute the information classes from the admitted histories. Output
/// classes are canonical by public prefix digest, members by input index.
/// Indices locate decisions only and do not enter any observation digest.
pub fn partition(histories: &[&History], at: SimTimeNs) -> Vec<Vec<usize>> {
    let mut classes = BTreeMap::<Digest32, Vec<usize>>::new();
    for (index, history) in histories.iter().enumerate() {
        classes.entry(history.at(at)).or_default().push(index);
    }
    classes.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(n: u8) -> Digest32 {
        Digest32::of("forl.claim.reveal.test", &[n])
    }
    fn t(n: i64) -> SimTimeNs {
        SimTimeNs(n)
    }

    #[test]
    fn paid_tests_split_only_when_their_actual_results_are_released() {
        let branch = |value, source| {
            History::new(vec![
                InfoKey::purchased(pin(1), pin(value), t(2), t(4), t(9))
                    .unwrap()
                    .with_source(pin(source)),
                InfoKey::market(pin(2), pin(7), t(3)),
            ])
            .unwrap()
        };
        let low = branch(10, 21);
        let high = branch(11, 22);
        let alternate = branch(10, 23);
        let histories = [&low, &high, &alternate];
        for instant in [2, 3, 4, 8] {
            assert!(!low.visible(pin(1), t(instant)));
            assert_eq!(partition(&histories, t(instant)), vec![vec![0, 1, 2]]);
        }
        assert!(low.visible(pin(1), t(9)));
        assert_eq!(low.released(t(9)), alternate.released(t(9)));
        assert_ne!(low.digest(), alternate.digest());
        let mut groups = partition(&histories, t(9));
        groups.sort();
        assert_eq!(groups, vec![vec![0, 2], vec![1]]);
    }

    #[test]
    fn tied_releases_are_atomic_and_reordering_the_input_does_not_change_the_tree() {
        let a = InfoKey::market(pin(1), pin(10), t(8));
        let b = InfoKey::lab(pin(2), pin(11), t(2), t(8)).unwrap();
        let history = History::new(vec![a, b]).unwrap();
        assert_eq!(History::new(vec![b, a]).unwrap(), history);
        assert_eq!(history.at(t(7)), History::default().at(t(7)));
        assert_eq!(history.released(t(8)).len(), 2);
        assert_eq!(
            history.at(t(8)),
            History::new(history.released(t(8)).to_vec())
                .unwrap()
                .at(t(8))
        );
        let collision = InfoKey::market(pin(1), pin(50), t(8));
        for duplicate in [a, collision] {
            assert_eq!(
                History::new(vec![a, b, duplicate]),
                Err(FiltrationError::AmbiguousRelease {
                    key: pin(1),
                    at: t(8)
                })
            );
        }
    }

    #[test]
    fn later_revisions_never_merge_previously_distinct_histories() {
        let early = InfoKey::market(pin(1), pin(8), t(3));
        let delayed = InfoKey::market(pin(1), pin(8), t(4));
        let correction = InfoKey::market(pin(1), pin(10), t(5));
        let a = History::new(vec![early, correction]).unwrap();
        let b = History::new(vec![delayed, correction]).unwrap();
        let uncorrected = History::new(vec![early]).unwrap();
        assert_eq!(a.at(t(2)), b.at(t(2)));
        assert_eq!(a.at(t(4)), uncorrected.at(t(4)));
        assert_ne!(a.at(t(5)), uncorrected.at(t(5)));
        assert_ne!(early.event(), delayed.event());
        assert_ne!(a.at(t(4)), b.at(t(4)));
        assert_ne!(a.at(t(5)), b.at(t(5)));
    }

    #[test]
    fn sample_collection_and_order_times_cannot_be_used_as_release_times() {
        assert_eq!(
            InfoKey::lab(pin(1), pin(2), t(10), t(9)),
            Err(FiltrationError::ReleasedBeforeSample)
        );
        assert_eq!(
            InfoKey::purchased(pin(1), pin(2), t(12), t(9), t(11)),
            Err(FiltrationError::ReleasedBeforePurchase)
        );
        let retained = InfoKey::purchased(pin(1), pin(2), t(12), t(9), t(13)).unwrap();
        let routine = InfoKey::lab(pin(1), pin(2), t(9), t(13)).unwrap();
        let a = History::new(vec![retained]).unwrap();
        let b = History::new(vec![routine]).unwrap();
        assert_ne!(a.digest(), b.digest());
        assert_eq!(a.at(t(13)), b.at(t(13)));
        assert!(a.released(t(12)).is_empty());
    }
}
