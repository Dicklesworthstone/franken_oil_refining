use crate::{
    AccessClass, ActorSnapshot, AdmissionError, AsOf, AxisStamp, ChannelDefinition, ChannelId,
    ChannelValue, Digest32, Encoder, FreshnessPolicy, KnowledgeState, ObservationCitation,
    ObservationKey, ObservationRecord, ObserveError, QuadTemporalStamp, ScheduleNotice, SeatId,
    SimTimeNs, TimeAxis, WorldId,
};
use forl_gym_contract::{History, SharedMap};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone)]
struct ChannelState {
    definition: ChannelDefinition,
    observations: History<ObservationKey, ObservationRecord>,
    /// The same observations, the freshest last.
    by_freshness: SharedMap<Freshness, ObservationKey>,
    notices: History<u64, ScheduleNotice>,
    /// Of everything above. It is renewed when a record or a notice arrives and
    /// not at every boundary, of which a season has many more.
    digest: Digest32,
}

/// When it was measured, when it began to hold, and then its sample, its revision and its release: a total order in which
/// the last one that a seat may see is the one it is shown.
type Freshness = (SimTimeNs, SimTimeNs, u64, u32, SimTimeNs, SimTimeNs);

fn freshness(record: &ObservationRecord) -> Freshness {
    (
        record.measured_at(),
        record.stamp.valid().0,
        record.key.sample,
        record.key.revision,
        record.stamp.available(),
        record.stamp.recorded(),
    )
}

impl ChannelState {
    fn new(definition: ChannelDefinition) -> Self {
        let mut state = Self {
            definition,
            observations: History::new("forl.observe.channel-observations.provisional.v1"),
            by_freshness: SharedMap::new(),
            notices: History::new("forl.observe.channel-notices.provisional.v1"),
            digest: Digest32::of("forl.observe.channel-state.provisional.v2", &[]),
        };
        state.renew_digest();
        state
    }

    fn renew_digest(&mut self) {
        let mut out = Encoder::new();
        let Self {
            definition:
                ChannelDefinition {
                    channel,
                    access,
                    freshness,
                },
            observations,
            by_freshness: _, // The same observations in another order.
            notices,
            digest: _, // What this makes.
        } = &*self;
        out.field(channel.as_str().as_bytes());
        out.field(&access.encode());
        match freshness {
            FreshnessPolicy::Unlimited => out.field(&[0]),
            FreshnessPolicy::MaxAgeNs(age) => {
                out.field(&[1]);
                out.field(&age.to_le_bytes());
            }
        }
        observations.write(&mut out);
        notices.write(&mut out);
        self.digest = Digest32::of(
            "forl.observe.channel-state.provisional.v2",
            &out.into_bytes(),
        );
    }
}

/// A trusted, world-bound buffer and projection service. Cloning isolates all
/// mutable state, so a native scheduled transaction can roll the entire timeline
/// back with its physical world. A clone shares each channel until a record or
/// a notice arrives there. No buffer or private-state Debug is provided.
#[derive(Clone)]
pub struct ObservationTimeline {
    world: WorldId,
    start: SimTimeNs,
    cursor: SimTimeNs,
    sealed: bool,
    channels: BTreeMap<ChannelId, Arc<ChannelState>>,
}

impl ObservationTimeline {
    pub fn new(
        world: WorldId,
        start: SimTimeNs,
        definitions: Vec<ChannelDefinition>,
    ) -> Result<Self, AdmissionError> {
        let mut channels = BTreeMap::new();
        for definition in definitions {
            let channel = definition.channel.clone();
            if channels.contains_key(&channel) {
                return Err(AdmissionError::DuplicateChannel);
            }
            channels.insert(channel, Arc::new(ChannelState::new(definition)));
        }
        Ok(Self {
            world,
            start,
            cursor: start,
            sealed: false,
            channels,
        })
    }

    pub fn world(&self) -> &WorldId {
        &self.world
    }

    /// None until the initial boundary has been explicitly sealed.
    pub fn now(&self) -> Option<SimTimeNs> {
        self.sealed.then_some(self.cursor)
    }

    /// Queue one immutable revision without making it actor-visible.
    ///
    /// Recording can precede release. All revisions of a sample keep exactly
    /// the same valid interval and collection time; revision order must agree
    /// with nondecreasing availability AND recording times. Validation compares
    /// all admitted siblings, so reverse insertion has the same outcome.
    pub fn queue_observation(&mut self, record: ObservationRecord) -> Result<(), AdmissionError> {
        if record.stamp.axis() != &TimeAxis::Sim(self.world.clone()) {
            return Err(AdmissionError::WrongWorld);
        }
        self.check_record_time(record.stamp.recorded())?;
        if record.stamp.valid().0 > record.stamp.available() {
            // Forecasts with future validity are not sampled observations.
            return Err(AdmissionError::InvalidObservation);
        }
        let channel = self
            .channels
            .get(&record.channel)
            .ok_or(AdmissionError::UnknownChannel)?;
        if channel.observations.contains_key(&record.key) {
            return Err(AdmissionError::DuplicateObservation);
        }
        let first = ObservationKey {
            revision: 0,
            ..record.key
        };
        for (_, previous) in channel
            .observations
            .starting_at(&first)
            .take_while(|(key, _)| key.sample == record.key.sample)
        {
            if previous.stamp.valid() != record.stamp.valid()
                || previous.stamp.collected() != record.stamp.collected()
            {
                return Err(AdmissionError::SampleIdentityMismatch);
            }
            let (earlier, later) = if previous.key.revision < record.key.revision {
                (previous, &record)
            } else {
                (&record, previous)
            };
            if earlier.stamp.available() > later.stamp.available()
                || earlier.stamp.recorded() > later.stamp.recorded()
            {
                return Err(AdmissionError::RevisionOrderMismatch);
            }
        }
        let channel = self
            .channels
            .get_mut(&record.channel)
            .ok_or(AdmissionError::UnknownChannel)?;
        let channel = Arc::make_mut(channel);
        channel.by_freshness.insert(freshness(&record), record.key);
        channel.observations.insert(record.key, record);
        channel.renew_digest();
        Ok(())
    }

    /// Queue an independently declared schedule notice. A future result's
    /// presence, timestamp, revision, value or vintage never creates a notice.
    pub fn queue_notice(&mut self, notice: ScheduleNotice) -> Result<(), AdmissionError> {
        if notice.world != self.world {
            return Err(AdmissionError::WrongWorld);
        }
        self.check_record_time(notice.recorded_at)?;
        let channel = self
            .channels
            .get_mut(&notice.channel)
            .ok_or(AdmissionError::UnknownChannel)?;
        if channel.notices.contains_key(&notice.notice_id) {
            return Err(AdmissionError::DuplicateNotice);
        }
        let channel = Arc::make_mut(channel);
        channel.notices.insert(notice.notice_id, notice);
        channel.renew_digest();
        Ok(())
    }

    /// Seal a complete observation boundary. This must happen after the trusted
    /// runner has collected and released everything at this tick, before wakes.
    /// Repeating the same seal is a no-op. It cannot admit additional data at
    /// that already sealed recorded timestamp.
    pub fn advance_to(&mut self, at: SimTimeNs) -> Result<(), AdmissionError> {
        if at < self.cursor {
            return Err(AdmissionError::NonMonotonicAdvance);
        }
        self.cursor = at;
        self.sealed = true;
        Ok(())
    }

    /// Return only Actor and matching SeatRestricted channels. Both explicit
    /// query cutoffs must lie within the sealed history. These scalar cutoffs
    /// are not a durable ledger anchor or independent publication evidence.
    pub fn observe(
        &self,
        seat: &SeatId,
        query: &AsOf<SimTimeNs>,
    ) -> Result<ActorSnapshot, ObserveError> {
        self.check_query(query)?;
        let mut values = Vec::new();
        let mut citations = Vec::new();
        for (id, channel) in &self.channels {
            if !allows(&channel.definition.access, seat) {
                continue;
            }
            let (value, citation) = self.project_channel(channel, seat, query);
            values.push((id.clone(), value));
            if let Some(citation) = citation {
                citations.push(citation);
            }
        }
        Ok(ActorSnapshot::from_projection(
            self.world.clone(),
            seat.clone(),
            query.clone(),
            values,
            citations,
        ))
    }

    /// An explicit unknown or unauthorized channel has the same access refusal.
    pub fn read_channel(
        &self,
        seat: &SeatId,
        channel: &ChannelId,
        query: &AsOf<SimTimeNs>,
    ) -> Result<ChannelValue, ObserveError> {
        let state = self.authorized_channel(seat, channel)?;
        self.check_query(query)?;
        Ok(self.project_channel(state, seat, query).0)
    }

    /// Check a specifically cited immutable revision, rather than silently
    /// substituting another sample or the most recent value. Absent and hidden
    /// revisions return the same generic error without their actual timestamps.
    pub fn read_observation(
        &self,
        seat: &SeatId,
        channel: &ChannelId,
        key: ObservationKey,
        query: &AsOf<SimTimeNs>,
    ) -> Result<ChannelValue, ObserveError> {
        let state = self.authorized_channel(seat, channel)?;
        self.check_query(query)?;
        let record = state
            .observations
            .get(&key)
            .filter(|record| visible(record, query))
            .ok_or(ObserveError::ObservationUnavailable)?;
        Ok(project_record(record, state.definition.freshness, query))
    }

    /// Bind an actor citation to the exact visible record it names. A forged
    /// digest, unknown key and queued but unreleased key have identical errors.
    pub fn check_citation(
        &self,
        seat: &SeatId,
        citation: &ObservationCitation,
        query: &AsOf<SimTimeNs>,
    ) -> Result<ChannelValue, ObserveError> {
        let state = self.authorized_channel(seat, &citation.channel)?;
        self.check_query(query)?;
        let record = state
            .observations
            .get(&citation.key)
            .filter(|record| visible(record, query))
            .filter(|record| record.digest() == citation.digest)
            .ok_or(ObserveError::ObservationUnavailable)?;
        Ok(project_record(record, state.definition.freshness, query))
    }

    /// TRUSTED RUNNER ONLY: binds private queue contents for atomic scheduler
    /// checkpoints. It must never enter ActorPort responses, actor logs or
    /// actor transcript digests. A hash of an unreleased low-entropy value can
    /// disclose it by guessing. This is not a public truth commitment.
    ///
    /// The type is deliberately a trusted in-process service; separate process
    /// capability enforcement belongs to the complete world/actor integration.
    pub fn evaluator_digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        // A new field does not compile until it is named here (RC-28).
        let Self {
            world,
            start,
            cursor,
            sealed,
            channels,
        } = self;
        out.field(world.as_str().as_bytes());
        out.field(&start.0.to_le_bytes());
        out.field(&cursor.0.to_le_bytes());
        out.field(&[u8::from(*sealed)]);
        out.field(&(channels.len() as u64).to_le_bytes());
        for state in channels.values() {
            out.field(state.digest.as_bytes());
        }
        Digest32::of(
            "forl.observe.evaluator-state.provisional.v2",
            &out.into_bytes(),
        )
    }

    fn check_record_time(&self, recorded: SimTimeNs) -> Result<(), AdmissionError> {
        if recorded < self.start || (self.sealed && recorded <= self.cursor) {
            return Err(AdmissionError::RetroactiveRecord);
        }
        Ok(())
    }

    fn check_query(&self, query: &AsOf<SimTimeNs>) -> Result<(), ObserveError> {
        if query.axis() != &TimeAxis::Sim(self.world.clone()) {
            return Err(ObserveError::WrongWorld);
        }
        if !self.sealed {
            return Err(ObserveError::BoundaryNotReleased);
        }
        if query.available_through() < self.start || query.recorded_through() < self.start {
            return Err(ObserveError::QueryBeforeStart);
        }
        if query.available_through() > self.cursor || query.recorded_through() > self.cursor {
            return Err(ObserveError::QueryBeyondCursor);
        }
        Ok(())
    }

    fn authorized_channel(
        &self,
        seat: &SeatId,
        channel: &ChannelId,
    ) -> Result<&ChannelState, ObserveError> {
        self.channels
            .get(channel)
            .map(Arc::as_ref)
            .filter(|state| allows(&state.definition.access, seat))
            .ok_or(ObserveError::AccessDenied)
    }

    fn project_channel(
        &self,
        channel: &ChannelState,
        seat: &SeatId,
        query: &AsOf<SimTimeNs>,
    ) -> (ChannelValue, Option<ObservationCitation>) {
        // First discard every unavailable/unrecorded candidate. Then select the
        // freshest physical sample, with a deterministic sample-id tie breaker,
        // and its highest eligible revision. A late old-sample correction does
        // not overwrite a fresher measurement, and a future correction does not
        // hide the currently visible earlier revision.
        let latest = channel
            .by_freshness
            .backwards()
            .filter_map(|(_, key)| channel.observations.get(key))
            .find(|record| visible(record, query));
        if let Some(record) = latest {
            return (
                project_record(record, channel.definition.freshness, query),
                Some(ObservationCitation {
                    channel: record.channel.clone(),
                    key: record.key,
                    digest: record.digest(),
                }),
            );
        }

        // Notices are independent inputs. No search of pending observation
        // records is performed here, including for the notice's sample id.
        let notice = channel
            .notices
            .values()
            .filter(|notice| {
                allows(&notice.audience, seat)
                    && notice.published_at <= query.available_through()
                    && notice.recorded_at <= query.recorded_through()
            })
            .max_by_key(|notice| (notice.published_at, notice.recorded_at, notice.notice_id));
        if let Some(notice) = notice {
            let stamp = public_stamp(
                &self.world,
                notice.published_at,
                notice.published_at,
                notice.recorded_at,
            );
            let expected_at = notice.expected_at.map(|expected| {
                AxisStamp::Sim(public_stamp(
                    &self.world,
                    expected,
                    expected,
                    notice.recorded_at,
                ))
            });
            return (
                ChannelValue {
                    state: KnowledgeState::Pending { expected_at },
                    stamp,
                },
                None,
            );
        }

        (
            ChannelValue {
                state: KnowledgeState::Unknown,
                // Every byte comes from public world/query metadata, never a
                // hidden record's collected/valid/available/recorded/vintage.
                stamp: public_stamp(
                    &self.world,
                    query.available_through(),
                    query.available_through(),
                    query.recorded_through(),
                ),
            },
            None,
        )
    }
}

fn allows(access: &AccessClass, seat: &SeatId) -> bool {
    match access {
        AccessClass::Actor => true,
        AccessClass::SeatRestricted(seats) => seats.contains(seat),
        AccessClass::CriticOnly | AccessClass::EvaluationOnly | AccessClass::Auditor => false,
    }
}

fn visible(record: &ObservationRecord, query: &AsOf<SimTimeNs>) -> bool {
    record.stamp.available() <= query.available_through()
        && record.stamp.recorded() <= query.recorded_through()
}

fn project_record(
    record: &ObservationRecord,
    freshness: FreshnessPolicy,
    query: &AsOf<SimTimeNs>,
) -> ChannelValue {
    // Admission and visible() prove 0 <= this difference <= u64::MAX, even
    // across the full signed i64 simulation axis.
    let age_ns =
        (i128::from(query.available_through().0) - i128::from(record.measured_at().0)) as u64;
    let state = match freshness {
        FreshnessPolicy::MaxAgeNs(maximum) if age_ns > maximum => KnowledgeState::Stale {
            value: record.value,
            age_ns,
        },
        _ => KnowledgeState::Known {
            value: record.value,
            estimated: record.estimated,
        },
    };
    ChannelValue {
        state,
        stamp: record.stamp.clone(),
    }
}

fn public_stamp(
    world: &WorldId,
    valid_at: SimTimeNs,
    available: SimTimeNs,
    recorded: SimTimeNs,
) -> QuadTemporalStamp<SimTimeNs> {
    QuadTemporalStamp::new(
        TimeAxis::Sim(world.clone()),
        (valid_at, valid_at),
        None,
        available,
        recorded,
        None,
    )
    .expect("Sim axis, equal valid endpoints and no collected timestamp are valid")
}
