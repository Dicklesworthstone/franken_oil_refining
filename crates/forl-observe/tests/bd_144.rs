//! Adversarial checks for the implemented observation boundary (BD-144).
//! These exercise the public reader and its canonical actor bytes; they do not
//! qualify the unimplemented stochastic instruments or sealed-truth integration.
#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::num::NonZeroU128;

use forl_gym_contract::observation_types::{
    AccessClass, AsOf, AxisStamp, Digest32, KnowledgeState, ObservationCitation, QuadTemporalStamp,
    Rational, SeatId, SimTimeNs, TimeAxis, VintageId, WorldId,
};
use forl_gym_contract::{ChannelId, ChannelValue};
use forl_observe::{
    AdmissionError, ChannelDefinition, FreshnessPolicy, ObservationKey, ObservationRecord,
    ObservationTimeline, ObserveError, ScheduleNotice,
};

const HOUR: i64 = 3_600_000_000_000;

fn world() -> WorldId {
    WorldId::parse("world-observation-test").unwrap()
}

fn seat(name: &str) -> SeatId {
    SeatId::parse(name).unwrap()
}

fn channel(name: &str) -> ChannelId {
    ChannelId::parse(name).unwrap()
}

fn key(sample: u64, revision: u32) -> ObservationKey {
    ObservationKey { sample, revision }
}

fn r(value: i128) -> Rational {
    Rational::from_int(value)
}

fn ron() -> Rational {
    Rational::new(913, NonZeroU128::new(10).unwrap())
}

fn definition(name: &str, access: AccessClass) -> ChannelDefinition {
    ChannelDefinition {
        channel: channel(name),
        access,
        freshness: FreshnessPolicy::Unlimited,
    }
}

fn timeline(definitions: Vec<ChannelDefinition>) -> ObservationTimeline {
    ObservationTimeline::new(world(), SimTimeNs(0), definitions).unwrap()
}

fn single() -> ObservationTimeline {
    timeline(vec![definition("lab-ron", AccessClass::Actor)])
}

fn stamp(times: (i64, i64, i64)) -> QuadTemporalStamp<SimTimeNs> {
    let (collected, available, recorded) = times;
    QuadTemporalStamp::new(
        TimeAxis::Sim(world()),
        (SimTimeNs(collected), SimTimeNs(collected + 1)),
        Some(SimTimeNs(collected)),
        SimTimeNs(available),
        SimTimeNs(recorded),
        None,
    )
    .unwrap()
}

fn record(
    name: &str,
    observation: ObservationKey,
    times: (i64, i64, i64),
    value: Rational,
) -> ObservationRecord {
    ObservationRecord::new(channel(name), observation, stamp(times), value, false)
}

fn as_of(at: i64) -> AsOf<SimTimeNs> {
    AsOf::at(TimeAxis::Sim(world()), SimTimeNs(at)).unwrap()
}

fn read(observations: &ObservationTimeline, actor: &str, name: &str, at: i64) -> ChannelValue {
    observations
        .read_channel(&seat(actor), &channel(name), &as_of(at))
        .unwrap()
}

fn bytes(observations: &ObservationTimeline, actor: &str, at: i64) -> Vec<u8> {
    observations
        .observe(&seat(actor), &as_of(at))
        .unwrap()
        .encode()
}

fn known(value: Rational) -> KnowledgeState<Rational> {
    KnowledgeState::Known {
        value,
        estimated: false,
    }
}

fn refusal<T>(result: Result<T, ObserveError>) -> ObserveError {
    match result {
        Err(error) => error,
        Ok(_) => panic!("an inadmissible read succeeded"),
    }
}

fn restricted(actor: &str) -> AccessClass {
    AccessClass::SeatRestricted(BTreeSet::from([seat(actor)]))
}

fn notice(
    id: u64,
    sample: u64,
    audience: AccessClass,
    times: (i64, i64, Option<i64>),
) -> ScheduleNotice {
    ScheduleNotice::new(
        world(),
        channel("lab-ron"),
        id,
        sample,
        audience,
        SimTimeNs(times.0),
        SimTimeNs(times.1),
        times.2.map(SimTimeNs),
    )
    .unwrap()
}

fn assert_pending(value: &ChannelValue, expected_at: i64) {
    match &value.state {
        KnowledgeState::Pending {
            expected_at: Some(AxisStamp::Sim(expected)),
        } => {
            assert_eq!(expected.axis(), &TimeAxis::Sim(world()));
            assert_eq!(expected.available(), SimTimeNs(expected_at));
            assert_eq!(
                expected.valid(),
                (SimTimeNs(expected_at), SimTimeNs(expected_at))
            );
        }
        other => panic!("expected a disclosed pending arrival, got {other:?}"),
    }
}

#[test]
fn premise7_release_is_visible_at_0600_but_not_one_nanosecond_early() {
    let release = 6 * HOUR;
    let mut observations = single();
    observations
        .queue_observation(record(
            "lab-ron",
            key(1, 0),
            (2 * HOUR, release, 2 * HOUR),
            ron(),
        ))
        .unwrap();
    observations.advance_to(SimTimeNs(release)).unwrap();

    assert_eq!(
        read(&observations, "seat-planner", "lab-ron", release - 1).state,
        KnowledgeState::Unknown
    );
    assert_eq!(
        read(&observations, "seat-planner", "lab-ron", release).state,
        known(ron())
    );
    let error = refusal(observations.read_observation(
        &seat("seat-planner"),
        &channel("lab-ron"),
        key(1, 0),
        &as_of(release - 1),
    ));
    assert_eq!(error, ObserveError::ObservationUnavailable);
    assert_eq!(error.code(), 510);
    assert_eq!(error.subcase(), Some("observation"));
    assert_eq!(error.exit_code(), 3);
}

#[test]
fn premise7_delayed_twin_exposes_only_a_delivered_schedule() {
    let wake = 6 * HOUR;
    let mut unpublished = single();
    unpublished
        .queue_observation(record(
            "lab-ron",
            key(1, 0),
            (2 * HOUR, wake + 1, 2 * HOUR),
            ron(),
        ))
        .unwrap();
    unpublished.advance_to(SimTimeNs(wake)).unwrap();
    let mut disclosed = single();
    disclosed
        .queue_observation(record(
            "lab-ron",
            key(1, 0),
            (2 * HOUR, wake + 1, 2 * HOUR),
            ron(),
        ))
        .unwrap();
    disclosed
        .queue_notice(notice(
            1,
            1,
            AccessClass::Actor,
            (2 * HOUR, 2 * HOUR, Some(wake + 1)),
        ))
        .unwrap();
    disclosed.advance_to(SimTimeNs(wake)).unwrap();

    assert_eq!(
        read(&unpublished, "seat-planner", "lab-ron", wake).state,
        KnowledgeState::Unknown
    );
    assert_pending(&read(&disclosed, "seat-planner", "lab-ron", wake), wake + 1);
    disclosed.advance_to(SimTimeNs(wake + 1)).unwrap();
    assert_eq!(
        read(&disclosed, "seat-planner", "lab-ron", wake + 1).state,
        known(ron())
    );
}

#[test]
fn hidden_values_schedule_metadata_and_buffer_membership_do_not_change_actor_bytes() {
    let mut absent = single();
    let mut first = single();
    let mut second = single();
    first
        .queue_observation(record("lab-ron", key(17, 0), (2, 8, 2), r(913)))
        .unwrap();
    let hidden_stamp = QuadTemporalStamp::new(
        TimeAxis::Sim(world()),
        (SimTimeNs(4), SimTimeNs(7)),
        Some(SimTimeNs(5)),
        SimTimeNs(90),
        SimTimeNs(5),
        Some(VintageId::parse("secret-revision").unwrap()),
    )
    .unwrap();
    second
        .queue_observation(ObservationRecord::new(
            channel("lab-ron"),
            key(999, 0),
            hidden_stamp,
            r(-777),
            true,
        ))
        .unwrap();
    for observations in [&mut absent, &mut first, &mut second] {
        observations.advance_to(SimTimeNs(7)).unwrap();
    }
    for at in [0, 1, 4, 7] {
        let expected = bytes(&absent, "seat-planner", at);
        assert_eq!(bytes(&first, "seat-planner", at), expected);
        assert_eq!(bytes(&second, "seat-planner", at), expected);
        assert!(
            first
                .observe(&seat("seat-planner"), &as_of(at))
                .unwrap()
                .citations()
                .is_empty()
        );
    }
}

#[test]
fn published_pending_bytes_ignore_actual_hidden_value_and_release_time() {
    let mut first = single();
    let mut second = single();
    first
        .queue_observation(record("lab-ron", key(1, 0), (1, 8, 1), r(100)))
        .unwrap();
    second
        .queue_observation(record("lab-ron", key(1, 0), (1, 90, 1), r(80)))
        .unwrap();
    for observations in [&mut first, &mut second] {
        observations
            .queue_notice(notice(1, 1, AccessClass::Actor, (2, 2, Some(8))))
            .unwrap();
        observations.advance_to(SimTimeNs(7)).unwrap();
    }
    assert_eq!(
        bytes(&first, "seat-planner", 7),
        bytes(&second, "seat-planner", 7)
    );
    assert_pending(&read(&first, "seat-planner", "lab-ron", 7), 8);
}

#[test]
fn notice_requires_publication_recording_and_the_correct_audience() {
    for times in [(3, 5, Some(9)), (5, 3, Some(9))] {
        let mut observations = single();
        observations
            .queue_notice(notice(1, 1, restricted("seat-requester"), times))
            .unwrap();
        observations.advance_to(SimTimeNs(5)).unwrap();
        assert_eq!(
            read(&observations, "seat-requester", "lab-ron", 4).state,
            KnowledgeState::Unknown
        );
        let disclosed = read(&observations, "seat-requester", "lab-ron", 5);
        assert_pending(&disclosed, 9);
        assert_eq!(disclosed.stamp.available(), SimTimeNs(times.0));
        assert_eq!(disclosed.stamp.recorded(), SimTimeNs(times.1));
        assert_eq!(
            read(&observations, "seat-other", "lab-ron", 5).state,
            KnowledgeState::Unknown
        );
    }
}

#[test]
fn future_notice_does_not_leak_its_expected_arrival_in_the_stamp() {
    let mut baseline = single();
    let mut first = single();
    let mut second = single();
    first
        .queue_notice(notice(1, 1, AccessClass::Actor, (4, 10, Some(11))))
        .unwrap();
    second
        .queue_notice(notice(99, 8, AccessClass::Actor, (4, 20, Some(700))))
        .unwrap();
    for observations in [&mut baseline, &mut first, &mut second] {
        observations.advance_to(SimTimeNs(5)).unwrap();
    }
    assert_eq!(
        bytes(&first, "seat-planner", 5),
        bytes(&baseline, "seat-planner", 5)
    );
    assert_eq!(
        bytes(&second, "seat-planner", 5),
        bytes(&baseline, "seat-planner", 5)
    );
}

#[test]
fn both_available_and_recorded_cutoffs_are_inclusive_and_independent() {
    let mut observations = timeline(vec![
        definition("lab-withheld", AccessClass::Actor),
        definition("lab-backfilled", AccessClass::Actor),
    ]);
    observations
        .queue_observation(record("lab-withheld", key(1, 0), (1, 6, 2), r(10)))
        .unwrap();
    observations
        .queue_observation(record("lab-backfilled", key(1, 0), (1, 2, 6), r(20)))
        .unwrap();
    observations.advance_to(SimTimeNs(6)).unwrap();
    for name in ["lab-withheld", "lab-backfilled"] {
        assert_eq!(
            read(&observations, "seat-planner", name, 5).state,
            KnowledgeState::Unknown
        );
    }
    assert_eq!(
        read(&observations, "seat-planner", "lab-withheld", 6).state,
        known(r(10))
    );
    assert_eq!(
        read(&observations, "seat-planner", "lab-backfilled", 6).state,
        known(r(20))
    );
    let availability_cutoff =
        AsOf::new(TimeAxis::Sim(world()), SimTimeNs(5), SimTimeNs(6)).unwrap();
    let ledger_cutoff = AsOf::new(TimeAxis::Sim(world()), SimTimeNs(6), SimTimeNs(5)).unwrap();
    assert_eq!(
        observations
            .read_channel(
                &seat("seat-planner"),
                &channel("lab-withheld"),
                &availability_cutoff
            )
            .unwrap()
            .state,
        KnowledgeState::Unknown
    );
    assert_eq!(
        observations
            .read_channel(
                &seat("seat-planner"),
                &channel("lab-backfilled"),
                &ledger_cutoff
            )
            .unwrap()
            .state,
        KnowledgeState::Unknown
    );
}

#[test]
fn historical_reads_keep_the_original_until_a_correction_is_visible() {
    let mut observations = single();
    observations
        .queue_observation(record("lab-ron", key(1, 0), (1, 2, 2), r(100)))
        .unwrap();
    observations
        .queue_observation(record("lab-ron", key(1, 1), (1, 4, 5), r(80)))
        .unwrap();
    observations.advance_to(SimTimeNs(8)).unwrap();
    for at in [2, 3, 4] {
        assert_eq!(
            read(&observations, "seat-planner", "lab-ron", at).state,
            known(r(100))
        );
    }
    assert_eq!(
        read(&observations, "seat-planner", "lab-ron", 5).state,
        known(r(80))
    );
    let historical_ledger = AsOf::new(TimeAxis::Sim(world()), SimTimeNs(8), SimTimeNs(4)).unwrap();
    assert_eq!(
        observations
            .read_channel(
                &seat("seat-planner"),
                &channel("lab-ron"),
                &historical_ledger
            )
            .unwrap()
            .state,
        known(r(100))
    );
}

#[test]
fn late_old_sample_correction_does_not_replace_a_newer_sample() {
    let mut observations = single();
    observations
        .queue_observation(record("lab-ron", key(1, 0), (1, 2, 2), r(100)))
        .unwrap();
    observations
        .queue_observation(record("lab-ron", key(2, 0), (3, 4, 4), r(200)))
        .unwrap();
    observations
        .queue_observation(record("lab-ron", key(1, 1), (1, 7, 7), r(80)))
        .unwrap();
    observations.advance_to(SimTimeNs(8)).unwrap();
    assert_eq!(
        read(&observations, "seat-planner", "lab-ron", 8).state,
        known(r(200))
    );
    assert_eq!(
        observations
            .read_observation(
                &seat("seat-planner"),
                &channel("lab-ron"),
                key(1, 1),
                &as_of(8)
            )
            .unwrap()
            .state,
        known(r(80))
    );
}

#[test]
fn access_classes_filter_projection_and_refuse_direct_reads_without_timing_leaks() {
    let mut observations = timeline(vec![
        definition("actor", AccessClass::Actor),
        definition("restricted", restricted("seat-requester")),
        definition("critic", AccessClass::CriticOnly),
        definition("evaluation", AccessClass::EvaluationOnly),
        definition("auditor", AccessClass::Auditor),
    ]);
    for name in ["actor", "restricted", "critic", "evaluation", "auditor"] {
        observations
            .queue_observation(record(name, key(1, 0), (1, 5, 1), r(9)))
            .unwrap();
    }
    observations.advance_to(SimTimeNs(5)).unwrap();
    let requester = observations
        .observe(&seat("seat-requester"), &as_of(5))
        .unwrap();
    let other = observations
        .observe(&seat("seat-other"), &as_of(5))
        .unwrap();
    assert_eq!(requester.channels().len(), 2);
    assert_eq!(other.channels().len(), 1);
    for at in [4, 5] {
        for name in ["restricted", "critic", "evaluation", "auditor"] {
            let error =
                refusal(observations.read_channel(&seat("seat-other"), &channel(name), &as_of(at)));
            assert_eq!(error, ObserveError::AccessDenied);
            assert_eq!(error.code(), 703);
            assert_eq!(error.exit_code(), 7);
        }
    }
}

#[test]
fn unknown_and_unreleased_specific_keys_have_the_same_refusal() {
    let mut observations = single();
    observations
        .queue_observation(record("lab-ron", key(1, 0), (1, 9, 1), r(123456)))
        .unwrap();
    observations.advance_to(SimTimeNs(5)).unwrap();
    let pending = refusal(observations.read_observation(
        &seat("seat-planner"),
        &channel("lab-ron"),
        key(1, 0),
        &as_of(5),
    ));
    let missing = refusal(observations.read_observation(
        &seat("seat-planner"),
        &channel("lab-ron"),
        key(999, 42),
        &as_of(5),
    ));
    assert_eq!(pending, missing);
    assert_eq!(pending, ObserveError::ObservationUnavailable);
}

#[test]
fn query_must_be_world_bound_and_no_later_than_the_sealed_cursor() {
    let mut observations = single();
    assert_eq!(
        refusal(observations.observe(&seat("seat-planner"), &as_of(0))),
        ObserveError::BoundaryNotReleased
    );
    observations.advance_to(SimTimeNs(5)).unwrap();
    let other = AsOf::at(
        TimeAxis::Sim(WorldId::parse("world-other").unwrap()),
        SimTimeNs(5),
    )
    .unwrap();
    let wrong_world = refusal(observations.observe(&seat("seat-planner"), &other));
    assert_eq!(wrong_world, ObserveError::WrongWorld);
    assert_eq!(wrong_world.code(), 109);
    assert_eq!(wrong_world.subcase(), Some("as_of_cross_world"));
    for cutoffs in [(6, 5), (5, 6), (6, 6)] {
        let query = AsOf::new(
            TimeAxis::Sim(world()),
            SimTimeNs(cutoffs.0),
            SimTimeNs(cutoffs.1),
        )
        .unwrap();
        let error = refusal(observations.observe(&seat("seat-planner"), &query));
        assert_eq!(error, ObserveError::QueryBeyondCursor);
        assert_eq!(error.code(), 510);
        assert_eq!(error.subcase(), Some("gym_read"));
    }
    assert_eq!(
        refusal(observations.observe(&seat("seat-planner"), &as_of(-1))),
        ObserveError::QueryBeforeStart
    );
    assert!(
        observations
            .observe(&seat("seat-planner"), &as_of(5))
            .is_ok()
    );
}

#[test]
fn staleness_uses_sample_age_and_keeps_the_exact_ttl_boundary_known() {
    let mut definition = definition("lab-ron", AccessClass::Actor);
    definition.freshness = FreshnessPolicy::MaxAgeNs((4 * HOUR) as u64);
    let mut observations = timeline(vec![definition]);
    observations
        .queue_observation(record(
            "lab-ron",
            key(1, 0),
            (2 * HOUR, 6 * HOUR, 2 * HOUR),
            ron(),
        ))
        .unwrap();
    observations.advance_to(SimTimeNs(6 * HOUR + 1)).unwrap();
    assert_eq!(
        read(&observations, "seat-planner", "lab-ron", 6 * HOUR).state,
        known(ron())
    );
    assert_eq!(
        read(&observations, "seat-planner", "lab-ron", 6 * HOUR + 1).state,
        KnowledgeState::Stale {
            value: ron(),
            age_ns: (4 * HOUR + 1) as u64
        }
    );
}

#[test]
fn insertion_order_changes_neither_selected_values_nor_canonical_transcripts() {
    let mut forward = timeline(vec![
        definition("lab-ron", AccessClass::Actor),
        definition("lab-a", AccessClass::Actor),
    ]);
    let mut reverse = timeline(vec![
        definition("lab-a", AccessClass::Actor),
        definition("lab-ron", AccessClass::Actor),
    ]);
    let rows = [
        ("lab-ron", 1, 0, (1, 2, 2), 100),
        ("lab-ron", 1, 1, (1, 4, 5), 80),
        ("lab-ron", 2, 0, (3, 6, 6), 200),
        ("lab-a", 1, 0, (1, 2, 2), 12),
    ];
    for (name, sample, revision, times, value) in rows {
        forward
            .queue_observation(record(name, key(sample, revision), times, r(value)))
            .unwrap();
    }
    for (name, sample, revision, times, value) in rows.into_iter().rev() {
        reverse
            .queue_observation(record(name, key(sample, revision), times, r(value)))
            .unwrap();
    }
    for observations in [&mut forward, &mut reverse] {
        observations.advance_to(SimTimeNs(8)).unwrap();
    }
    for at in [0, 2, 4, 5, 6, 8] {
        assert_eq!(
            bytes(&forward, "seat-planner", at),
            bytes(&reverse, "seat-planner", at)
        );
        assert_eq!(
            forward
                .observe(&seat("seat-planner"), &as_of(at))
                .unwrap()
                .digest(),
            reverse
                .observe(&seat("seat-planner"), &as_of(at))
                .unwrap()
                .digest()
        );
    }
}

#[test]
fn sealing_prevents_backdated_mutations_and_clock_reversal() {
    let mut observations = single();
    observations.advance_to(SimTimeNs(5)).unwrap();
    let before = bytes(&observations, "seat-planner", 5);
    assert_eq!(
        observations.queue_observation(record("lab-ron", key(1, 0), (1, 4, 5), r(10))),
        Err(AdmissionError::RetroactiveRecord)
    );
    assert_eq!(
        observations.queue_notice(notice(1, 1, AccessClass::Actor, (1, 5, Some(9)))),
        Err(AdmissionError::RetroactiveRecord)
    );
    assert_eq!(
        observations.advance_to(SimTimeNs(4)),
        Err(AdmissionError::NonMonotonicAdvance)
    );
    assert_eq!(bytes(&observations, "seat-planner", 5), before);
    observations
        .queue_observation(record("lab-ron", key(1, 0), (1, 4, 6), r(10)))
        .unwrap();
    assert_eq!(bytes(&observations, "seat-planner", 5), before);
    observations.advance_to(SimTimeNs(6)).unwrap();
    assert_eq!(
        read(&observations, "seat-planner", "lab-ron", 6).state,
        known(r(10))
    );
}

#[test]
fn duplicate_sample_revision_cannot_change_the_previously_admitted_record() {
    let mut observations = single();
    observations
        .queue_observation(record("lab-ron", key(1, 0), (1, 2, 2), r(100)))
        .unwrap();
    assert_eq!(
        observations.queue_observation(record("lab-ron", key(1, 0), (1, 2, 2), r(999))),
        Err(AdmissionError::DuplicateObservation)
    );
    observations.advance_to(SimTimeNs(2)).unwrap();
    assert_eq!(
        read(&observations, "seat-planner", "lab-ron", 2).state,
        known(r(100))
    );
}

#[test]
fn a_revision_cannot_relabel_the_sample_or_reverse_publication_order() {
    let mut observations = single();
    observations
        .queue_observation(record("lab-ron", key(1, 0), (1, 2, 2), r(100)))
        .unwrap();
    assert_eq!(
        observations.queue_observation(record("lab-ron", key(1, 1), (3, 4, 4), r(80))),
        Err(AdmissionError::SampleIdentityMismatch)
    );
    observations
        .queue_observation(record("lab-ron", key(1, 2), (1, 5, 5), r(70)))
        .unwrap();
    assert_eq!(
        observations.queue_observation(record("lab-ron", key(1, 1), (1, 6, 6), r(80))),
        Err(AdmissionError::RevisionOrderMismatch)
    );
    observations.advance_to(SimTimeNs(6)).unwrap();
    assert_eq!(
        read(&observations, "seat-planner", "lab-ron", 6).state,
        known(r(70))
    );
}

#[test]
fn another_worlds_payload_is_refused_before_it_can_enter_the_timeline() {
    let mut observations = single();
    let foreign_stamp = QuadTemporalStamp::new(
        TimeAxis::Sim(WorldId::parse("world-other").unwrap()),
        (SimTimeNs(1), SimTimeNs(2)),
        Some(SimTimeNs(1)),
        SimTimeNs(2),
        SimTimeNs(2),
        None,
    )
    .unwrap();
    assert_eq!(
        observations.queue_observation(ObservationRecord::new(
            channel("lab-ron"),
            key(1, 0),
            foreign_stamp,
            r(99),
            false,
        )),
        Err(AdmissionError::WrongWorld)
    );
    observations.advance_to(SimTimeNs(2)).unwrap();
    assert_eq!(
        read(&observations, "seat-planner", "lab-ron", 2).state,
        KnowledgeState::Unknown
    );
}

#[test]
fn released_estimates_keep_their_estimated_status_and_original_stamp() {
    let mut observations = single();
    let original = stamp((1, 2, 3));
    observations
        .queue_observation(ObservationRecord::new(
            channel("lab-ron"),
            key(1, 0),
            original.clone(),
            r(100),
            true,
        ))
        .unwrap();
    observations.advance_to(SimTimeNs(3)).unwrap();
    let visible = read(&observations, "seat-planner", "lab-ron", 3);
    assert_eq!(
        visible.state,
        KnowledgeState::Known {
            value: r(100),
            estimated: true
        }
    );
    assert_eq!(visible.stamp.encode(), original.encode());
}

#[test]
fn citation_validation_binds_the_exact_visible_key_and_payload() {
    let mut observations = timeline(vec![definition("lab-ron", restricted("seat-planner"))]);
    observations
        .queue_observation(record("lab-ron", key(1, 0), (1, 2, 2), r(100)))
        .unwrap();
    observations
        .queue_observation(record("lab-ron", key(2, 0), (3, 9, 3), r(80)))
        .unwrap();
    observations.advance_to(SimTimeNs(5)).unwrap();
    let snapshot = observations
        .observe(&seat("seat-planner"), &as_of(5))
        .unwrap();
    assert_eq!(snapshot.citations().len(), 1);
    let actual = &snapshot.citations()[0];
    assert_eq!(actual.key, key(1, 0));
    assert_eq!(
        observations
            .check_citation(&seat("seat-planner"), actual, &as_of(5))
            .unwrap()
            .state,
        known(r(100))
    );
    assert_eq!(
        refusal(observations.check_citation(&seat("seat-other"), actual, &as_of(5))),
        ObserveError::AccessDenied
    );
    assert_eq!(
        refusal(observations.check_citation(&seat("seat-planner"), actual, &as_of(1))),
        ObserveError::ObservationUnavailable
    );
    let wrong_digest = ObservationCitation {
        channel: channel("lab-ron"),
        key: key(1, 0),
        digest: Digest32::of_content(b"forged actor citation"),
    };
    let not_released = ObservationCitation {
        channel: channel("lab-ron"),
        key: key(2, 0),
        digest: actual.digest,
    };
    let absent = ObservationCitation {
        channel: channel("lab-ron"),
        key: key(99, 0),
        digest: actual.digest,
    };
    for citation in [&wrong_digest, &not_released, &absent] {
        assert_eq!(
            refusal(observations.check_citation(&seat("seat-planner"), citation, &as_of(5))),
            ObserveError::ObservationUnavailable
        );
    }
}

#[test]
fn hidden_channel_and_private_schedule_do_not_change_actor_bytes() {
    let mut baseline = single();
    let mut with_private_state = timeline(vec![
        definition("lab-ron", AccessClass::Actor),
        definition("sealed-condition", AccessClass::EvaluationOnly),
    ]);
    with_private_state
        .queue_observation(record("sealed-condition", key(1, 0), (1, 2, 2), r(999)))
        .unwrap();
    with_private_state
        .queue_notice(notice(1, 1, AccessClass::CriticOnly, (1, 1, Some(9))))
        .unwrap();
    for observations in [&mut baseline, &mut with_private_state] {
        observations.advance_to(SimTimeNs(10)).unwrap();
    }
    for at in [0, 1, 2, 9, 10] {
        assert_eq!(
            bytes(&baseline, "seat-planner", at),
            bytes(&with_private_state, "seat-planner", at)
        );
    }
}

#[test]
fn freshness_arithmetic_covers_the_full_signed_simulation_axis() {
    for maximum_age in [u64::MAX - 1, u64::MAX] {
        let mut definition = definition("lab-ron", AccessClass::Actor);
        definition.freshness = FreshnessPolicy::MaxAgeNs(maximum_age);
        let mut observations =
            ObservationTimeline::new(world(), SimTimeNs(i64::MIN), vec![definition]).unwrap();
        observations
            .queue_observation(record(
                "lab-ron",
                key(1, 0),
                (i64::MIN, i64::MIN, i64::MIN),
                r(100),
            ))
            .unwrap();
        observations.advance_to(SimTimeNs(i64::MAX)).unwrap();
        let expected = if maximum_age == u64::MAX {
            known(r(100))
        } else {
            KnowledgeState::Stale {
                value: r(100),
                age_ns: u64::MAX,
            }
        };
        assert_eq!(
            read(&observations, "seat-planner", "lab-ron", i64::MAX).state,
            expected
        );
    }
}

#[test]
fn a_candidate_clone_cannot_modify_the_committed_timeline() {
    let mut committed = single();
    committed
        .queue_observation(record("lab-ron", key(1, 0), (1, 2, 2), r(100)))
        .unwrap();
    committed.advance_to(SimTimeNs(5)).unwrap();
    let before = bytes(&committed, "seat-planner", 5);
    let mut candidate = committed.clone();
    candidate
        .queue_observation(record("lab-ron", key(2, 0), (3, 6, 6), r(200)))
        .unwrap();
    candidate.advance_to(SimTimeNs(6)).unwrap();
    assert_eq!(committed.now(), Some(SimTimeNs(5)));
    assert_eq!(bytes(&committed, "seat-planner", 5), before);
    assert_eq!(
        refusal(committed.observe(&seat("seat-planner"), &as_of(6))),
        ObserveError::QueryBeyondCursor
    );
    // Even after advancing the original independently, the candidate's new
    // record must not appear in it. This is the isolation rollback relies on.
    committed.advance_to(SimTimeNs(6)).unwrap();
    assert_eq!(
        read(&committed, "seat-planner", "lab-ron", 6).state,
        known(r(100))
    );
    assert_eq!(
        read(&candidate, "seat-planner", "lab-ron", 6).state,
        known(r(200))
    );
}

/// The evaluator's digest sees a record or a notice in any channel at once, also one that no seat may read yet, and does not depend on the
/// order in which they came. A clone that goes on alone leaves the original's as it was.
#[test]
fn the_evaluator_digest_sees_every_arrival() {
    let open = || {
        timeline(vec![
            definition("lab-ron", AccessClass::Actor),
            definition("lab-mon", restricted("seat-lab")),
        ])
    };
    let arrivals: [fn(&mut ObservationTimeline); 4] = [
        |t| {
            t.queue_observation(record("lab-ron", key(1, 0), (1, 2, 2), r(100)))
                .unwrap()
        },
        |t| {
            t.queue_observation(record("lab-mon", key(1, 0), (1, 2, 2), r(100)))
                .unwrap()
        },
        |t| {
            t.queue_observation(record("lab-mon", key(1, 1), (1, 3, 3), r(90)))
                .unwrap()
        },
        |t| {
            t.queue_notice(notice(1, 2, AccessClass::Actor, (1, 1, Some(4))))
                .unwrap()
        },
    ];
    let mut kept = open();
    let mut seen = BTreeSet::from([kept.evaluator_digest()]);
    for arrive in arrivals {
        let before = kept.evaluator_digest();
        let mut candidate = kept.clone();
        arrive(&mut candidate);
        assert_eq!(kept.evaluator_digest(), before);
        assert!(seen.insert(candidate.evaluator_digest()));
        kept = candidate;
    }
    let mut otherwise = open();
    for arrive in [arrivals[3], arrivals[1], arrivals[2], arrivals[0]] {
        arrive(&mut otherwise);
    }
    assert_eq!(otherwise.evaluator_digest(), kept.evaluator_digest());
    let mut other_value = open();
    other_value
        .queue_observation(record("lab-ron", key(1, 0), (1, 2, 2), r(101)))
        .unwrap();
    assert!(seen.insert(other_value.evaluator_digest()));
    // What a channel is declared to be counts before anything arrives in it.
    for access in [AccessClass::Actor, restricted("seat-planner")] {
        let changed = timeline(vec![
            definition("lab-ron", AccessClass::Actor),
            definition("lab-mon", access),
        ]);
        assert!(seen.insert(changed.evaluator_digest()));
    }
}
