use crate::{
    AccessClass, AdmissionError, ChannelId, Digest32, Encoder, ObservationKey, QuadTemporalStamp,
    Rational, SimTimeNs, WorldId,
};
use forl_gym_contract::{Fields, HistoryEntry};

/// Freshness is an explicit channel rule, never inferred from a future sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreshnessPolicy {
    Unlimited,
    /// A value is fresh through this age, inclusive. Age is measured from its
    /// collection time, or valid.start when no collection time is supplied.
    MaxAgeNs(u64),
}

/// Static channel admission is fixed before the first snapshot. Later hidden
/// channel registration cannot change an earlier actor transcript.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDefinition {
    pub channel: ChannelId,
    pub access: AccessClass,
    pub freshness: FreshnessPolicy,
}

/// Immutable trusted input. It has no value getters, Debug or serialization.
/// Corrections use a new revision; an occupied identity is never overwritten.
#[derive(Clone)]
pub struct ObservationRecord {
    pub(crate) channel: ChannelId,
    pub(crate) key: ObservationKey,
    pub(crate) stamp: QuadTemporalStamp<SimTimeNs>,
    pub(crate) value: Rational,
    pub(crate) estimated: bool,
}

impl ObservationRecord {
    pub fn new(
        channel: ChannelId,
        key: ObservationKey,
        stamp: QuadTemporalStamp<SimTimeNs>,
        value: Rational,
        estimated: bool,
    ) -> Self {
        Self {
            channel,
            key,
            stamp,
            value,
            estimated,
        }
    }

    pub(crate) fn measured_at(&self) -> SimTimeNs {
        self.stamp.collected().unwrap_or(self.stamp.valid().0)
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        let Self {
            channel,
            key: ObservationKey { sample, revision },
            stamp,
            value,
            estimated,
        } = self;
        out.field(channel.as_str().as_bytes());
        out.field(&sample.to_le_bytes());
        out.field(&revision.to_le_bytes());
        out.field(&stamp.encode());
        out.field(&value.num().to_le_bytes());
        out.field(&value.den().get().to_le_bytes());
        out.field(&[u8::from(*estimated)]);
        out.into_bytes()
    }

    pub(crate) fn digest(&self) -> Digest32 {
        Digest32::of("forl.observe.observation.provisional.v1", &self.encode())
    }
}

impl HistoryEntry for ObservationRecord {
    fn write(&self, out: &mut impl Fields) {
        out.field(&self.encode());
    }
}

impl HistoryEntry for ScheduleNotice {
    fn write(&self, out: &mut impl Fields) {
        out.field(&self.encode());
    }
}

/// A separately published schedule/request notice. Queuing a future observation
/// never manufactures a notice. Audience is intersected with channel access.
/// A notice is immutable; a later notice id can announce a revised expectation.
/// In a Pending projection, the outer ChannelValue stamp carries publication
/// and recording times. Its nested expected_at stamp has valid endpoints and
/// available equal to the announced expected arrival, and recorded equal to
/// the notice's recording time. That nested stamp describes the expectation,
/// never the private result's actual collection, release, vintage or payload.
#[derive(Clone)]
pub struct ScheduleNotice {
    pub(crate) world: WorldId,
    pub(crate) channel: ChannelId,
    pub(crate) notice_id: u64,
    pub(crate) sample: u64,
    pub(crate) audience: AccessClass,
    pub(crate) published_at: SimTimeNs,
    pub(crate) recorded_at: SimTimeNs,
    pub(crate) expected_at: Option<SimTimeNs>,
}

impl ScheduleNotice {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        world: WorldId,
        channel: ChannelId,
        notice_id: u64,
        sample: u64,
        audience: AccessClass,
        published_at: SimTimeNs,
        recorded_at: SimTimeNs,
        expected_at: Option<SimTimeNs>,
    ) -> Result<Self, AdmissionError> {
        if expected_at.is_some_and(|expected| expected < published_at) {
            return Err(AdmissionError::InvalidNotice);
        }
        Ok(Self {
            world,
            channel,
            notice_id,
            sample,
            audience,
            published_at,
            recorded_at,
            expected_at,
        })
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        let Self {
            world,
            channel,
            notice_id,
            sample,
            audience,
            published_at,
            recorded_at,
            expected_at,
        } = self;
        out.field(world.as_str().as_bytes());
        out.field(channel.as_str().as_bytes());
        out.field(&notice_id.to_le_bytes());
        out.field(&sample.to_le_bytes());
        out.field(&audience.encode());
        out.field(&published_at.0.to_le_bytes());
        out.field(&recorded_at.0.to_le_bytes());
        out.field(&[u8::from(expected_at.is_some())]);
        if let Some(expected) = expected_at {
            out.field(&expected.0.to_le_bytes());
        }
        out.into_bytes()
    }
}
