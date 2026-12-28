//! Actor-visible observation projections (§24.4, BD-144 / BD-149.2).
//!
//! These K-layer values contain only a delivered projection. The producer owns
//! access checks, release timing and revision admission. A snapshot digest binds
//! its contents; it is not a signature, evidence qualification or authority to
//! read a channel. No hidden sample or future schedule is stored here.

use crate::canon::Canon;
use crate::{ChannelId, ChannelValue};
use forl_claim::KnowledgeState;
use forl_types::{
    AsOf, Digest32, Encoder, Fields, HistoryEntry, SeatId, SimTimeNs, TimeAxis, WorldId,
};
use std::sync::{Arc, OnceLock};

mod pages;

pub use pages::{
    FrozenObservationPages, ObservationPage, ObservationPageError, ObservationPageLimits,
};

/// Logical sample identity supplied by the trusted producer, not derived from
/// an unreleased result. Revisions retain the same sample identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObservationKey {
    pub sample: u64,
    pub revision: u32,
}

impl HistoryEntry for ObservationKey {
    fn write(&self, out: &mut impl Fields) {
        out.field(&self.sample.to_le_bytes());
        out.field(&self.revision.to_le_bytes());
    }
}

/// Reference to the exact immutable observation returned in a projection.
/// Consumers must validate it with the trusted observation service before use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservationCitation {
    pub channel: ChannelId,
    pub key: ObservationKey,
    pub digest: Digest32,
}

/// An owned, actor-visible transcript. Its types belong only to K/S0 crates;
/// an actor need not link the trusted observation engine or physical world.
///
/// It never changes. A copy shares its rows, and with them the bytes and the digest that are made the first time somebody asks:
/// a host holds one snapshot in several places, copies all of them for every event and digests them again and again.
#[derive(Clone)]
pub struct ActorSnapshot(Arc<Projection>);

struct Projection {
    world: WorldId,
    seat: SeatId,
    query: AsOf<SimTimeNs>,
    channels: Vec<(ChannelId, ChannelValue)>,
    citations: Vec<ObservationCitation>,
    /// Filled the first time somebody asks. Two threads that race write the same values.
    bytes: OnceLock<Vec<u8>>,
    digest: OnceLock<Digest32>,
}

/// Equality and `Debug` look at what the actor sees only, never at whether its bytes are known yet.
impl PartialEq for ActorSnapshot {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
            || (self.world() == other.world()
                && self.seat() == other.seat()
                && self.query() == other.query()
                && self.channels() == other.channels()
                && self.citations() == other.citations())
    }
}
impl Eq for ActorSnapshot {}

impl std::fmt::Debug for ActorSnapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActorSnapshot")
            .field("world", self.world())
            .field("seat", self.seat())
            .field("query", self.query())
            .field("channels", &self.channels())
            .field("citations", &self.citations())
            .finish()
    }
}

impl ActorSnapshot {
    /// Package a producer-validated projection. This constructor grants no
    /// authenticity or authority; arbitrary callers can construct this DTO.
    /// The trusted producer supplies at most one value/citation per channel.
    pub fn from_projection(
        world: WorldId,
        seat: SeatId,
        query: AsOf<SimTimeNs>,
        mut channels: Vec<(ChannelId, ChannelValue)>,
        mut citations: Vec<ObservationCitation>,
    ) -> Self {
        channels.sort_by(|(a, _), (b, _)| a.cmp(b));
        citations.sort_by(|a, b| {
            a.channel
                .cmp(&b.channel)
                .then_with(|| a.key.cmp(&b.key))
                .then_with(|| a.digest.cmp(&b.digest))
        });
        Self::shown(world, seat, query, channels, citations)
    }

    /// Rows that are in their order already.
    fn shown(
        world: WorldId,
        seat: SeatId,
        query: AsOf<SimTimeNs>,
        channels: Vec<(ChannelId, ChannelValue)>,
        citations: Vec<ObservationCitation>,
    ) -> Self {
        Self(Arc::new(Projection {
            world,
            seat,
            query,
            channels,
            citations,
            bytes: OnceLock::new(),
            digest: OnceLock::new(),
        }))
    }

    pub fn world(&self) -> &WorldId {
        &self.0.world
    }
    pub fn seat(&self) -> &SeatId {
        &self.0.seat
    }
    pub fn query(&self) -> &AsOf<SimTimeNs> {
        &self.0.query
    }
    pub fn channels(&self) -> &[(ChannelId, ChannelValue)] {
        &self.0.channels
    }
    pub fn citations(&self) -> &[ObservationCitation] {
        &self.0.citations
    }

    /// Content encoding for this provisional in-memory transport. It is not
    /// a frozen durable schema. Only visible values and public query metadata
    /// participate; the producer's world head and hidden queue never do.
    pub fn encode(&self) -> Vec<u8> {
        self.encoded().to_vec()
    }

    /// The same bytes, made once and remembered. Builds with debug assertions, every test among them, make them again at each
    /// call and stop on a difference.
    pub fn encoded(&self) -> &[u8] {
        let bytes = self.0.bytes.get_or_init(|| self.written());
        #[cfg(debug_assertions)]
        assert!(
            *bytes == self.written(),
            "a snapshot's remembered bytes no longer match its rows"
        );
        bytes
    }

    fn written(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(b"forl.actor-snapshot.provisional.v1");
        out.field(self.world().as_str().as_bytes());
        out.field(self.seat().as_str().as_bytes());
        match self.query().axis() {
            TimeAxis::Sim(world) => {
                out.field(b"Sim");
                out.field(world.as_str().as_bytes());
            }
            TimeAxis::Utc => out.field(b"Utc"),
        }
        out.field(&self.query().available_through().0.to_le_bytes());
        out.field(&self.query().recorded_through().0.to_le_bytes());
        let mut channels = Encoder::new();
        for (id, value) in self.channels() {
            let mut row = Encoder::new();
            row.field(id.as_str().as_bytes());
            encode_value(value, &mut row);
            channels.field(&row.into_bytes());
        }
        out.field(&channels.into_bytes());
        let mut citations = Encoder::new();
        for citation in self.citations() {
            let mut row = Encoder::new();
            row.field(citation.channel.as_str().as_bytes());
            row.field(&citation.key.sample.to_le_bytes());
            row.field(&citation.key.revision.to_le_bytes());
            row.field(citation.digest.as_bytes());
            citations.field(&row.into_bytes());
        }
        out.field(&citations.into_bytes());
        out.into_bytes()
    }

    pub fn digest(&self) -> Digest32 {
        let bytes = self.encoded();
        *self
            .0
            .digest
            .get_or_init(|| Digest32::of("forl.actor-snapshot.provisional.v1", bytes))
    }
}

fn encode_value(value: &ChannelValue, out: &mut Encoder) {
    match &value.state {
        KnowledgeState::Known { value, estimated } => {
            out.field(b"Known");
            out.field(&value.canonical_bytes());
            out.field(&[u8::from(*estimated)]);
        }
        KnowledgeState::Pending { expected_at } => {
            out.field(b"Pending");
            match expected_at {
                None => out.field(&[0]),
                Some(at) => {
                    out.field(&[1]);
                    out.field(&at.encode());
                }
            }
        }
        KnowledgeState::Unknown => out.field(b"Unknown"),
        KnowledgeState::Stale { value, age_ns } => {
            out.field(b"Stale");
            out.field(&value.canonical_bytes());
            out.field(&age_ns.to_le_bytes());
        }
        KnowledgeState::Redacted { reason } => {
            out.field(b"Redacted");
            out.field(reason.as_bytes());
        }
    }
    out.field(&value.stamp.encode());
}
