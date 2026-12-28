//! Bounded full projections retain complete typed rows, citations and cutoffs.
#![forbid(unsafe_code)]

use forl_claim::KnowledgeState;
use forl_gym_contract::canon::Canon;
use forl_gym_contract::{
    ActorSnapshot, ChannelId, ChannelValue, FrozenObservationPages, ObservationCitation,
    ObservationKey, ObservationPage, ObservationPageError, ObservationPageLimits,
};
use forl_qty::Rational;
use forl_types::{
    AsOf, AxisStamp, Decoder, Digest32, QuadTemporalStamp, SeatId, SimTimeNs, TimeAxis, WorldId,
};

fn world() -> WorldId {
    WorldId::parse("page-world").unwrap()
}

fn binding() -> Digest32 {
    Digest32::of("test.logical-wake", b"wake-7")
}

fn stamp() -> QuadTemporalStamp<SimTimeNs> {
    QuadTemporalStamp::new(
        TimeAxis::Sim(world()),
        (SimTimeNs(2), SimTimeNs(8)),
        Some(SimTimeNs(3)),
        SimTimeNs(5),
        SimTimeNs(7),
        None,
    )
    .unwrap()
}

fn future() -> AxisStamp {
    AxisStamp::Sim(
        QuadTemporalStamp::new(
            TimeAxis::Sim(world()),
            (SimTimeNs(20), SimTimeNs(21)),
            None,
            SimTimeNs(20),
            SimTimeNs(20),
            None,
        )
        .unwrap(),
    )
}

fn snapshot(
    channels: Vec<(ChannelId, ChannelValue)>,
    citations: Vec<ObservationCitation>,
) -> ActorSnapshot {
    ActorSnapshot::from_projection(
        world(),
        SeatId::parse("Planner").unwrap(),
        AsOf::new(TimeAxis::Sim(world()), SimTimeNs(10), SimTimeNs(12)).unwrap(),
        channels,
        citations,
    )
}

fn projection(count: usize) -> ActorSnapshot {
    let mut channels = Vec::new();
    let mut citations = Vec::new();
    for index in 0..count {
        let channel = ChannelId::parse(&format!("channel-{index:04}")).unwrap();
        let state = match index % 6 {
            0 => KnowledgeState::Known {
                value: Rational::from_int(index as i128),
                estimated: true,
            },
            1 => KnowledgeState::Pending { expected_at: None },
            2 => KnowledgeState::Pending {
                expected_at: Some(future()),
            },
            3 => KnowledgeState::Unknown,
            4 => KnowledgeState::Stale {
                value: Rational::from_int(-(index as i128)),
                age_ns: u64::MAX,
            },
            _ => KnowledgeState::Redacted {
                reason: "unavailable".into(),
            },
        };
        if matches!(
            &state,
            KnowledgeState::Known { .. } | KnowledgeState::Stale { .. }
        ) {
            citations.push(ObservationCitation {
                channel: channel.clone(),
                key: ObservationKey {
                    sample: index as u64,
                    revision: 3,
                },
                digest: Digest32::of("test.visible-observation", channel.as_str().as_bytes()),
            });
        }
        channels.push((
            channel,
            ChannelValue {
                state,
                stamp: stamp(),
            },
        ));
    }
    snapshot(channels, citations)
}

fn limits(bytes: u32) -> ObservationPageLimits {
    ObservationPageLimits::new(bytes, 4096, 4096).unwrap()
}

fn rejection(snapshot: ActorSnapshot, limits: ObservationPageLimits) -> ObservationPageError {
    match FrozenObservationPages::new(snapshot, binding(), limits) {
        Err(error) => error,
        Ok(_) => panic!("malformed or oversized projection was admitted"),
    }
}

// Consume the complete payload independently of the production page encoder.
// Typed values cannot silently disagree with a byte-cropped or partial row.
fn assert_complete_payload(page: &ObservationPage, cap: u32) {
    assert!(page.delta().payload().len() <= cap as usize);
    assert!(cap <= 4096);
    let mut input = Decoder::new("test.page", page.delta().payload());
    assert_eq!(
        input.text().unwrap(),
        "forl.observation-page.provisional.v1"
    );
    assert_eq!(input.field().unwrap(), page.binding().as_bytes());
    assert_eq!(input.text().unwrap(), page.world().as_str());
    assert_eq!(input.text().unwrap(), page.seat().as_str());
    assert_eq!(input.text().unwrap(), "Sim");
    assert_eq!(
        i64::from_le_bytes(input.fixed().unwrap()),
        page.query().available_through().0
    );
    assert_eq!(
        i64::from_le_bytes(input.fixed().unwrap()),
        page.query().recorded_through().0
    );
    assert_eq!(u32::from_le_bytes(input.fixed().unwrap()), cap);
    assert_eq!(u64::from_le_bytes(input.fixed().unwrap()), page.cursor());
    assert_eq!(
        u64::from_le_bytes(input.fixed().unwrap()),
        page.delta().cursor()
    );
    assert_eq!(
        input.field().unwrap(),
        &[u8::from(page.delta().truncated())]
    );
    let mut rows = Decoder::new("test.rows", input.field().unwrap());
    input.finish().unwrap();
    let mut citation_count = 0;
    for (channel, value) in page.channels() {
        let mut row = Decoder::new("test.row", rows.field().unwrap());
        assert_eq!(row.text().unwrap(), channel.as_str());
        match &value.state {
            KnowledgeState::Known { value, estimated } => {
                assert_eq!(row.text().unwrap(), "Known");
                assert_eq!(row.field().unwrap(), value.canonical_bytes());
                assert_eq!(row.field().unwrap(), &[u8::from(*estimated)]);
            }
            KnowledgeState::Pending { expected_at } => {
                assert_eq!(row.text().unwrap(), "Pending");
                assert_eq!(row.field().unwrap(), &[u8::from(expected_at.is_some())]);
                if let Some(expected) = expected_at {
                    assert_eq!(&AxisStamp::decode(row.field().unwrap()).unwrap(), expected);
                }
            }
            KnowledgeState::Unknown => assert_eq!(row.text().unwrap(), "Unknown"),
            KnowledgeState::Stale { value, age_ns } => {
                assert_eq!(row.text().unwrap(), "Stale");
                assert_eq!(row.field().unwrap(), value.canonical_bytes());
                assert_eq!(u64::from_le_bytes(row.fixed().unwrap()), *age_ns);
            }
            KnowledgeState::Redacted { reason } => {
                assert_eq!(row.text().unwrap(), "Redacted");
                assert_eq!(row.text().unwrap(), reason);
            }
        }
        assert_eq!(
            QuadTemporalStamp::<SimTimeNs>::decode(row.field().unwrap()).unwrap(),
            value.stamp,
        );
        let citation = page
            .citations()
            .iter()
            .find(|item| &item.channel == channel);
        assert_eq!(row.field().unwrap(), &[u8::from(citation.is_some())]);
        if let Some(citation) = citation {
            citation_count += 1;
            assert_eq!(
                u64::from_le_bytes(row.fixed().unwrap()),
                citation.key.sample
            );
            assert_eq!(
                u32::from_le_bytes(row.fixed().unwrap()),
                citation.key.revision
            );
            assert_eq!(row.field().unwrap(), citation.digest.as_bytes());
        }
        row.finish().unwrap();
    }
    assert_eq!(citation_count, page.citations().len());
    rows.finish().unwrap();
}

#[test]
fn bounded_pages_deliver_every_complete_row_and_citation_exactly_once() {
    let full = projection(73);
    for cap in [384, 512, 4096] {
        let frozen = FrozenObservationPages::new(full.clone(), binding(), limits(cap)).unwrap();
        assert_eq!(frozen.channel_count(), 73);
        assert_eq!(frozen.limits(), limits(cap));
        let mut cursor = 0;
        let mut channels = Vec::new();
        let mut citations = Vec::new();
        let mut page_count = 0;
        loop {
            let page = frozen.page(cursor).unwrap();
            assert_complete_payload(&page, cap);
            assert_eq!(page, frozen.page(cursor).unwrap());
            assert_eq!(page.world(), full.world());
            assert_eq!(page.seat(), full.seat());
            assert_eq!(page.query(), full.query());
            assert!(!page.channels().is_empty());
            channels.extend_from_slice(page.channels());
            citations.extend_from_slice(page.citations());
            page_count += 1;
            if let Some(next) = page.next_cursor() {
                assert!(next > cursor);
                assert_eq!(next, channels.len() as u64);
                cursor = next;
            } else {
                assert_eq!(page.delta().cursor(), 73);
                break;
            }
        }
        assert_eq!(channels, full.channels());
        assert_eq!(citations, full.citations());
        assert_eq!(page_count, frozen.page_count());
        assert!(page_count > 1);
    }
}

#[test]
fn only_exact_page_boundaries_accept_cursors() {
    let frozen = FrozenObservationPages::new(projection(20), binding(), limits(768)).unwrap();
    let mut boundaries = Vec::new();
    let mut next = Some(0);
    while let Some(cursor) = next {
        boundaries.push(cursor);
        next = frozen.page(cursor).unwrap().next_cursor();
    }
    assert!(frozen.page(0).unwrap().channels().len() > 1);
    for cursor in (0..=20).chain([u64::MAX]) {
        if boundaries.contains(&cursor) {
            assert!(frozen.page(cursor).is_ok());
        } else {
            assert_eq!(
                frozen.page(cursor),
                Err(ObservationPageError::InvalidCursor { cursor })
            );
        }
    }
}

#[test]
fn empty_projection_and_single_row_fit_exactly_or_fail_explicitly() {
    for count in [0, 1] {
        let full = projection(count);
        let frozen = FrozenObservationPages::new(full.clone(), binding(), limits(4096)).unwrap();
        let exact = frozen.page(0).unwrap().delta().payload().len() as u32;
        let fitted = FrozenObservationPages::new(full.clone(), binding(), limits(exact)).unwrap();
        let page = fitted.page(0).unwrap();
        assert_complete_payload(&page, exact);
        assert_eq!(page.delta().payload().len(), exact as usize);
        assert_eq!(page.channels().len(), count);
        assert_eq!(page.next_cursor(), None);
        assert_eq!(page.delta().cursor(), count as u64);
        let error = rejection(full, limits(exact - 1));
        assert_eq!(
            error,
            if count == 0 {
                ObservationPageError::HeaderTooLarge {
                    max_delta_bytes: exact - 1,
                }
            } else {
                ObservationPageError::RowTooLarge {
                    row: 0,
                    max_delta_bytes: exact - 1,
                }
            }
        );
    }
}

#[test]
fn bounds_reject_invalid_limits_excess_channels_citations_and_pages() {
    for (bytes, channels, pages) in [(0, 1, 1), (4097, 1, 1), (512, 0, 1), (512, 1, 0)] {
        assert_eq!(
            ObservationPageLimits::new(bytes, channels, pages),
            Err(ObservationPageError::InvalidLimits),
        );
    }
    assert_eq!(
        rejection(
            projection(2),
            ObservationPageLimits::new(4096, 1, 1).unwrap()
        ),
        ObservationPageError::ChannelLimit {
            actual: 2,
            limit: 1
        },
    );
    let full = projection(1);
    let excess = snapshot(
        full.channels().to_vec(),
        vec![full.citations()[0].clone(); 2],
    );
    assert_eq!(
        rejection(excess, ObservationPageLimits::new(4096, 1, 1).unwrap()),
        ObservationPageError::CitationLimit {
            actual: 2,
            limit: 1
        },
    );
    assert_eq!(
        rejection(
            projection(20),
            ObservationPageLimits::new(384, 20, 1).unwrap()
        ),
        ObservationPageError::PageLimit { limit: 1 },
    );
    assert_eq!(limits(384).max_delta_bytes(), 384);
    assert_eq!(limits(384).max_channels(), 4096);
    assert_eq!(limits(384).max_pages(), 4096);
}

#[test]
fn malformed_or_detached_citations_cannot_enter_a_page() {
    let full = projection(1);
    let known = full.channels()[0].clone();
    let citation = full.citations()[0].clone();
    assert_eq!(
        rejection(
            snapshot(vec![known.clone(); 2], vec![citation.clone()]),
            limits(4096)
        ),
        ObservationPageError::DuplicateChannel { row: 1 },
    );
    assert_eq!(
        rejection(
            snapshot(vec![known.clone()], vec![citation.clone(); 2]),
            limits(4096)
        ),
        ObservationPageError::DuplicateCitation { citation: 1 },
    );
    assert_eq!(
        rejection(snapshot(vec![known.clone()], vec![]), limits(4096)),
        ObservationPageError::MissingCitation { row: 0 },
    );
    let unknown = (
        known.0.clone(),
        ChannelValue {
            state: KnowledgeState::Unknown,
            stamp: stamp(),
        },
    );
    assert_eq!(
        rejection(
            snapshot(vec![unknown], vec![citation.clone()]),
            limits(4096)
        ),
        ObservationPageError::UnexpectedCitation { row: 0 },
    );
    assert_eq!(
        rejection(snapshot(vec![], vec![citation.clone()]), limits(4096)),
        ObservationPageError::OrphanCitation { citation: 0 },
    );
    let mut orphan = citation;
    orphan.channel = ChannelId::parse("a-nonexistent-channel").unwrap();
    assert_eq!(
        rejection(snapshot(vec![known], vec![orphan]), limits(4096)),
        ObservationPageError::OrphanCitation { citation: 0 },
    );
}

#[test]
fn both_visibility_cutoffs_and_world_are_checked_without_rejecting_future_schedules() {
    let full = projection(6);
    FrozenObservationPages::new(full.clone(), binding(), limits(4096)).unwrap();
    let wrong_query = ActorSnapshot::from_projection(
        WorldId::parse("other-world").unwrap(),
        full.seat().clone(),
        full.query().clone(),
        full.channels().to_vec(),
        full.citations().to_vec(),
    );
    assert_eq!(
        rejection(wrong_query, limits(4096)),
        ObservationPageError::ProjectionWorldMismatch
    );
    for (available, recorded) in [(11, 7), (5, 13)] {
        let changed_stamp = QuadTemporalStamp::new(
            TimeAxis::Sim(world()),
            (SimTimeNs(2), SimTimeNs(8)),
            Some(SimTimeNs(3)),
            SimTimeNs(available),
            SimTimeNs(recorded),
            None,
        )
        .unwrap();
        let mut rows = full.channels().to_vec();
        rows[0].1.stamp = changed_stamp;
        assert_eq!(
            rejection(snapshot(rows, full.citations().to_vec()), limits(4096)),
            ObservationPageError::StampBeyondCutoff { row: 0 },
        );
    }
    let foreign_stamp = QuadTemporalStamp::new(
        TimeAxis::Sim(WorldId::parse("other-world").unwrap()),
        (SimTimeNs(2), SimTimeNs(8)),
        Some(SimTimeNs(3)),
        SimTimeNs(5),
        SimTimeNs(7),
        None,
    )
    .unwrap();
    let mut rows = full.channels().to_vec();
    rows[0].1.stamp = foreign_stamp.clone();
    assert_eq!(
        rejection(snapshot(rows, full.citations().to_vec()), limits(4096)),
        ObservationPageError::StampWorldMismatch { row: 0 },
    );
    let mut rows = full.channels().to_vec();
    rows[2].1.state = KnowledgeState::Pending {
        expected_at: Some(AxisStamp::Sim(foreign_stamp)),
    };
    assert_eq!(
        rejection(snapshot(rows, full.citations().to_vec()), limits(4096)),
        ObservationPageError::PendingWorldMismatch { row: 2 },
    );
}

#[test]
fn oversized_text_is_rejected_before_an_encoded_copy_is_needed() {
    let channel = ChannelId::parse("channel-oversize").unwrap();
    let huge_reason = ChannelValue {
        state: KnowledgeState::Redacted {
            reason: "x".repeat(1_000_000),
        },
        stamp: stamp(),
    };
    assert_eq!(
        rejection(snapshot(vec![(channel, huge_reason)], vec![]), limits(4096)),
        ObservationPageError::RowTooLarge {
            row: 0,
            max_delta_bytes: 4096
        },
    );
    let huge_channel = ChannelId::parse(&"x".repeat(1_000_000)).unwrap();
    let value = ChannelValue {
        state: KnowledgeState::Unknown,
        stamp: stamp(),
    };
    assert_eq!(
        rejection(snapshot(vec![(huge_channel, value)], vec![]), limits(4096)),
        ObservationPageError::RowTooLarge {
            row: 0,
            max_delta_bytes: 4096
        },
    );
}

#[test]
fn ordering_is_canonical_and_identity_binds_wake_seat_cutoffs_and_budget() {
    let full = projection(12);
    let frozen = FrozenObservationPages::new(full.clone(), binding(), limits(512)).unwrap();
    let mut channels = full.channels().to_vec();
    let mut citations = full.citations().to_vec();
    channels.reverse();
    citations.reverse();
    let reordered =
        FrozenObservationPages::new(snapshot(channels, citations), binding(), limits(512)).unwrap();
    assert_eq!(frozen.digest(), reordered.digest());
    assert_eq!(frozen.page(0), reordered.page(0));
    let mut identities = vec![frozen.digest()];
    let other_wake = FrozenObservationPages::new(
        full.clone(),
        Digest32::of("test.logical-wake", b"wake-8"),
        limits(512),
    )
    .unwrap();
    identities.push(other_wake.digest());
    assert_ne!(
        frozen.page(0).unwrap().delta(),
        other_wake.page(0).unwrap().delta()
    );
    let other_seat = ActorSnapshot::from_projection(
        world(),
        SeatId::parse("Scheduler").unwrap(),
        full.query().clone(),
        full.channels().to_vec(),
        full.citations().to_vec(),
    );
    identities.push(
        FrozenObservationPages::new(other_seat, binding(), limits(512))
            .unwrap()
            .digest(),
    );
    for query in [
        AsOf::new(TimeAxis::Sim(world()), SimTimeNs(11), SimTimeNs(12)).unwrap(),
        AsOf::new(TimeAxis::Sim(world()), SimTimeNs(10), SimTimeNs(13)).unwrap(),
    ] {
        let changed = ActorSnapshot::from_projection(
            world(),
            full.seat().clone(),
            query,
            full.channels().to_vec(),
            full.citations().to_vec(),
        );
        identities.push(
            FrozenObservationPages::new(changed, binding(), limits(512))
                .unwrap()
                .digest(),
        );
    }
    identities.push(
        FrozenObservationPages::new(full.clone(), binding(), limits(513))
            .unwrap()
            .digest(),
    );
    identities.push(
        FrozenObservationPages::new(
            full,
            binding(),
            ObservationPageLimits::new(512, 4095, 4096).unwrap(),
        )
        .unwrap()
        .digest(),
    );
    for (index, left) in identities.iter().enumerate() {
        assert!(identities[index + 1..].iter().all(|right| left != right));
    }
}

#[test]
fn a_snapshot_says_the_same_whether_its_bytes_were_asked_for_or_not() {
    let (asked, fresh) = (projection(7), projection(7));
    let early = asked.clone();
    let (bytes, digest) = (asked.encode(), asked.digest());
    assert_eq!(
        digest,
        Digest32::of("forl.actor-snapshot.provisional.v1", &bytes)
    );
    // One of them knows its bytes and its digest by now, and the other has never been asked.
    assert_eq!(asked, fresh);
    assert_eq!(format!("{asked:?}"), format!("{fresh:?}"));
    for copy in [early, asked.clone(), fresh] {
        assert_eq!((copy.encoded(), copy.digest()), (&bytes[..], digest));
    }
    // A row, a seat's name or a cutoff more or less makes another snapshot.
    let other = projection(6);
    assert_ne!(other, asked);
    assert_ne!((other.encode(), other.digest()), (bytes, digest));
    let later = ActorSnapshot::from_projection(
        world(),
        asked.seat().clone(),
        AsOf::new(TimeAxis::Sim(world()), SimTimeNs(10), SimTimeNs(13)).unwrap(),
        asked.channels().to_vec(),
        asked.citations().to_vec(),
    );
    assert_ne!(later, asked);
    assert_ne!(later.digest(), digest);
    // The same rows, and one of them no longer says which sample it is.
    let cited = asked.citations();
    let fewer = snapshot(asked.channels().to_vec(), cited[1..].to_vec());
    assert_ne!(fewer, asked);
    assert_ne!(fewer.digest(), digest);
}

#[test]
fn a_projection_that_fits_on_one_page_is_that_page() {
    let full = projection(5);
    let frozen = FrozenObservationPages::new(full.clone(), binding(), limits(4096)).unwrap();
    let page = frozen.page(0).unwrap();
    assert_eq!((frozen.page_count(), page.next_cursor()), (1, None));
    assert_eq!(page.channels(), full.channels());
    assert_eq!(page.citations(), full.citations());
    assert_eq!(
        (page.world(), page.seat(), page.query()),
        (full.world(), full.seat(), full.query())
    );
}
