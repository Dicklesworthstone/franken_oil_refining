use forl_clock::*;
use forl_types::{CalendarRuleId, DecodeErrorKind, Encoder, FixKind, Refusal};

#[path = "bd_060/registries.rs"]
mod registries;

fn id(byte: u8) -> StableId {
    StableId(Digest32::from_bytes([byte; 32]))
}

fn key(t: i64, class: PriorityClass, byte: u8) -> EventKey {
    EventKey {
        t: SimTimeNs(t),
        class,
        id: id(byte),
    }
}

fn event(t: i64, class: PriorityClass, byte: u8, payload: u64) -> ScheduledEvent<u64> {
    ScheduledEvent::new(
        key(t, class, byte),
        WithinClass::Stable,
        Digest32::of("test.payload", &payload.to_le_bytes()),
        payload,
    )
}

fn queue() -> EventQueue<u64> {
    EventQueue::new(SimTimeNs(0), PriorityOrder::canonical(vec![]).unwrap())
}

fn acknowledge(queue: &mut EventQueue<u64>) -> ScheduledEvent<u64> {
    let event = queue.peek().unwrap();
    queue
        .acknowledge(event.key(), event.payload_digest())
        .unwrap()
}

fn fixed(name: &str, period: i64, phase: i64) -> ClockSchedule {
    ClockSchedule::fixed(
        ClockDecl::fixed(
            ClockName::parse(name).unwrap(),
            period,
            SimDurationNs(phase),
        )
        .unwrap(),
    )
    .unwrap()
}

fn civil(source: u8, boundaries: Vec<i64>) -> ClockSchedule {
    ClockSchedule::civil(
        ClockDecl::new(
            ClockName::parse("month").unwrap(),
            ClockPeriod::Civil(CalendarRuleId::parse("site-month").unwrap()),
            SimDurationNs(0),
        )
        .unwrap(),
        id(source).0,
        SimTimeNs(0),
        boundaries.into_iter().map(SimTimeNs).collect(),
    )
    .unwrap()
}

#[test]
fn event_codec_roundtrips_and_rejects_unknown_or_trailing_classes() {
    for class in PriorityClass::ALL {
        for instant in [i64::MIN, -1, 0, i64::MAX] {
            let key = key(instant, class, class.tag());
            assert_eq!(EventKey::decode(&key.encode()), Ok(key));
            assert_eq!(StableId::decode(&key.id.encode()), Ok(key.id));
        }
    }
    let mut wire = Encoder::new();
    wire.field(&[10]);
    assert_eq!(
        PriorityClass::decode(&wire.into_bytes()).unwrap_err().kind,
        DecodeErrorKind::InvalidValue,
    );
    let mut wire = PriorityClass::Commit.encode();
    wire.extend(PriorityClass::Close.encode());
    assert_eq!(
        PriorityClass::decode(&wire).unwrap_err().kind,
        DecodeErrorKind::TrailingBytes,
    );
}

#[test]
fn logical_identity_binds_field_boundaries_kind_and_occurrence() {
    assert_ne!(
        StableId::logical("cargo", &[b"ab", b"c"]),
        StableId::logical("cargo", &[b"a", b"bc"]),
    );
    assert_ne!(
        StableId::logical("cargo", &[b"vessel", b"1"]),
        StableId::logical("cargo", &[b"vessel", b"2"]),
    );
    assert_ne!(
        StableId::logical("trip", &[b"1"]),
        StableId::logical("cargo", &[b"1"])
    );
}

#[test]
fn insertion_permutations_give_identical_order_and_state_identity() {
    let events = [
        event(2, PriorityClass::Release, 8, 80),
        event(1, PriorityClass::Commit, 9, 90),
        event(1, PriorityClass::Close, 3, 30),
        event(1, PriorityClass::Commit, 2, 20),
        event(1, PriorityClass::Expire, 7, 70),
    ];
    let expected = [30, 70, 20, 90, 80];
    let mut reference = queue();
    for item in &events {
        reference.push(item.clone()).unwrap();
    }
    let digest = reference.digest();
    for rotation in 0..events.len() {
        for reverse in [false, true] {
            let mut permutation = events.to_vec();
            permutation.rotate_left(rotation);
            if reverse {
                permutation.reverse();
            }
            let mut actual = queue();
            for item in permutation {
                actual.push(item).unwrap();
            }
            assert_eq!(actual.digest(), digest);
            let values: Vec<_> = (0..events.len())
                .map(|_| *acknowledge(&mut actual).payload())
                .collect();
            assert_eq!(values, expected);
            assert_eq!(actual.now(), SimTimeNs(2));
        }
    }
}

#[test]
fn every_class_uses_declared_priority_not_wire_tag_or_hash() {
    let classes: Vec<_> = PriorityClass::ALL.into_iter().rev().collect();
    let order = PriorityOrder::new(classes.clone(), vec!["Planner".into()]).unwrap();
    let mut q = EventQueue::new(SimTimeNs(0), order);
    for class in PriorityClass::ALL {
        let within = match class {
            PriorityClass::Wake => WithinClass::Wake {
                role: "Planner".into(),
                seat: SeatId::parse("seat-1").unwrap(),
            },
            PriorityClass::ApplyMove => WithinClass::ApplyMove {
                role: "Planner".into(),
                seat: SeatId::parse("seat-1").unwrap(),
                move_index: 3,
            },
            _ => WithinClass::Stable,
        };
        q.push(ScheduledEvent::new(
            key(1, class, class.tag()),
            within,
            id(0).0,
            0,
        ))
        .unwrap();
    }
    let actual: Vec<_> = (0..10).map(|_| acknowledge(&mut q).key().class).collect();
    assert_eq!(actual, classes);
}

#[test]
fn safety_roles_then_seats_then_moves_precede_event_hash() {
    let order =
        PriorityOrder::canonical(vec!["Hse".into(), "Reliability".into(), "Planner".into()])
            .unwrap();
    let mut q = EventQueue::new(SimTimeNs(0), order);
    // The Planner has the smallest event hash, opposed to role precedence.
    // The two seat-a moves also have event hashes opposed to their batch indices.
    for (role, seat, movement, hash, payload) in [
        ("Planner", "seat-a", 1, 1, 5),
        ("Hse", "seat-b", 1, 250, 3),
        ("Hse", "seat-a", 9, 230, 2),
        ("Hse", "seat-a", 1, 240, 1),
        ("Reliability", "seat-a", 1, 220, 4),
    ] {
        q.push(ScheduledEvent::new(
            key(1, PriorityClass::ApplyMove, hash),
            WithinClass::ApplyMove {
                role: role.into(),
                seat: SeatId::parse(seat).unwrap(),
                move_index: movement,
            },
            id(hash).0,
            payload,
        ))
        .unwrap();
    }
    let actual: Vec<_> = (0..5).map(|_| *acknowledge(&mut q).payload()).collect();
    assert_eq!(actual, [1, 2, 3, 4, 5]);
}

/// A wake's own digest stands against the order of the roles here: the Planner's is the smallest, and it wakes last.
#[test]
fn wakes_go_by_role_and_seat_and_not_by_their_digest() {
    let order =
        PriorityOrder::canonical(vec!["Hse".into(), "Reliability".into(), "Planner".into()])
            .unwrap();
    let mut q = EventQueue::new(SimTimeNs(0), order);
    for (role, seat, hash, payload) in [
        ("Planner", "seat-a", 1, 4),
        ("Reliability", "seat-a", 230, 3),
        ("Hse", "seat-b", 240, 2),
        ("Hse", "seat-a", 250, 1),
    ] {
        q.push(ScheduledEvent::new(
            key(1, PriorityClass::Wake, hash),
            WithinClass::Wake {
                role: role.into(),
                seat: SeatId::parse(seat).unwrap(),
            },
            id(hash).0,
            payload,
        ))
        .unwrap();
    }
    let actual: Vec<_> = (0..4).map(|_| *acknowledge(&mut q).payload()).collect();
    assert_eq!(actual, [1, 2, 3, 4]);
}

#[test]
fn undeclared_roles_missing_seat_keys_and_semantic_ties_refuse_atomically() {
    let mut q = EventQueue::new(
        SimTimeNs(0),
        PriorityOrder::canonical(vec!["Planner".into()]).unwrap(),
    );
    let digest = q.digest();
    assert!(matches!(
        q.push(event(1, PriorityClass::Wake, 1, 0)),
        Err(QueueError::Order(PriorityError::MissingSeatOrder(
            PriorityClass::Wake
        ))),
    ));
    assert_eq!(q.digest(), digest);
    let within = WithinClass::Wake {
        role: "Planner".into(),
        seat: SeatId::parse("seat-1").unwrap(),
    };
    q.push(ScheduledEvent::new(
        key(1, PriorityClass::Wake, 9),
        within.clone(),
        id(0).0,
        9,
    ))
    .unwrap();
    let digest = q.digest();
    assert!(matches!(
        q.push(ScheduledEvent::new(
            key(1, PriorityClass::Wake, 1),
            within.clone(),
            id(0).0,
            1
        )),
        Err(QueueError::AmbiguousOrder { .. }),
    ));
    assert_eq!(q.digest(), digest);
    assert!(matches!(
        q.push(ScheduledEvent::new(
            key(1, PriorityClass::Wake, 2),
            WithinClass::Wake {
                role: "Unknown".into(),
                seat: SeatId::parse("seat-2").unwrap()
            },
            id(0).0,
            2,
        )),
        Err(QueueError::Order(PriorityError::UnknownRole(_))),
    ));
    assert!(matches!(
        q.push(ScheduledEvent::new(
            key(1, PriorityClass::Commit, 3),
            within,
            id(0).0,
            3
        )),
        Err(QueueError::Order(PriorityError::UnexpectedSeatOrder(
            PriorityClass::Commit
        ))),
    ));
    assert_eq!(q.digest(), digest);
}

#[test]
fn invalid_priority_tables_never_fall_back_to_default_order() {
    assert!(matches!(
        PriorityOrder::new(vec![], vec![]),
        Err(PriorityError::IncompleteClassOrder)
    ));
    let mut classes = PriorityClass::ALL.to_vec();
    classes[9] = PriorityClass::Wake;
    assert!(matches!(
        PriorityOrder::new(classes, vec![]),
        Err(PriorityError::DuplicateClass(_))
    ));
    assert!(matches!(
        PriorityOrder::canonical(vec!["Planner".into(), "Hse".into()]),
        Err(PriorityError::SafetyRoleOrder),
    ));
    assert!(matches!(
        PriorityOrder::canonical(vec!["Hse".into(), "Planner".into(), "Reliability".into()]),
        Err(PriorityError::SafetyRoleOrder),
    ));
    assert!(matches!(
        PriorityOrder::new(
            PriorityClass::ALL.to_vec(),
            vec!["Planner".into(), "Planner".into()]
        ),
        Err(PriorityError::DuplicateRole(_)),
    ));
    assert!(matches!(
        PriorityOrder::canonical(vec![" planner".into()]),
        Err(PriorityError::InvalidRole(_)),
    ));
}

#[test]
fn acknowledgement_checks_head_and_payload_before_any_mutation() {
    let mut q = queue();
    q.push(event(1, PriorityClass::Commit, 1, 10)).unwrap();
    q.push(event(2, PriorityClass::Commit, 2, 20)).unwrap();
    let digest = q.digest();
    assert!(matches!(
        q.acknowledge(key(2, PriorityClass::Commit, 2), id(0).0),
        Err(QueueError::HeadMismatch { .. }),
    ));
    assert!(matches!(
        q.acknowledge(key(1, PriorityClass::Commit, 1), id(0).0),
        Err(QueueError::PayloadMismatch { .. }),
    ));
    assert_eq!(q.digest(), digest);
    assert_eq!(*acknowledge(&mut q).payload(), 10);
    assert_eq!(q.len(), 1);
}

#[test]
fn logical_ids_cannot_be_replayed_even_at_a_later_time() {
    let mut q = queue();
    q.push(event(1, PriorityClass::Commit, 1, 10)).unwrap();
    assert!(matches!(
        q.push(event(2, PriorityClass::Commit, 1, 20)),
        Err(QueueError::DuplicateId(_)),
    ));
    acknowledge(&mut q);
    q.advance_to(SimTimeNs(5)).unwrap();
    let digest = q.digest();
    assert!(matches!(
        q.push(event(6, PriorityClass::Commit, 1, 30)),
        Err(QueueError::DuplicateId(_)),
    ));
    assert_eq!(q.digest(), digest);
}

#[test]
fn cursor_cannot_skip_events_or_reverse_and_same_tick_order_cannot_rewind() {
    let mut q = queue();
    q.push(event(2, PriorityClass::Collect, 1, 0)).unwrap();
    let digest = q.digest();
    assert!(matches!(
        q.advance_to(SimTimeNs(3)),
        Err(QueueError::UnhandledEvent { .. })
    ));
    assert!(matches!(
        q.advance_to(SimTimeNs(-1)),
        Err(QueueError::PastCursor { .. })
    ));
    assert!(matches!(
        q.push(event(-1, PriorityClass::Commit, 2, 0)),
        Err(QueueError::PastEvent { .. })
    ));
    assert_eq!(q.digest(), digest);
    q.advance_to(SimTimeNs(2)).unwrap();
    assert_eq!(q.next_time(), Some(SimTimeNs(2)));
    acknowledge(&mut q);
    let digest = q.digest();
    assert!(matches!(
        q.push(event(2, PriorityClass::Commit, 3, 0)),
        Err(QueueError::BeforeAcknowledgedOrder(_)),
    ));
    assert_eq!(q.digest(), digest);
    q.push(event(2, PriorityClass::Release, 4, 0)).unwrap();
    acknowledge(&mut q);
    q.advance_to(SimTimeNs(3)).unwrap();
    q.push(event(3, PriorityClass::Close, 5, 0)).unwrap();
}

#[test]
fn payloads_and_consumed_history_remain_bound_after_queue_is_empty() {
    let mut a = queue();
    let mut b = queue();
    a.push(event(1, PriorityClass::Commit, 1, 10)).unwrap();
    b.push(event(1, PriorityClass::Commit, 1, 20)).unwrap();
    assert_ne!(a.digest(), b.digest());
    acknowledge(&mut a);
    acknowledge(&mut b);
    a.advance_to(SimTimeNs(2)).unwrap();
    b.advance_to(SimTimeNs(2)).unwrap();
    assert!(a.is_empty() && b.is_empty());
    assert_ne!(a.digest(), b.digest());
    let digest = a.digest();
    let mut staged = a.clone();
    staged.push(event(3, PriorityClass::Commit, 2, 30)).unwrap();
    acknowledge(&mut staged);
    assert_eq!(a.digest(), digest);
}

#[test]
fn release_at_the_wake_and_release_one_nanosecond_later_are_distinct() {
    let run = |release_at| {
        let mut q = EventQueue::new(
            SimTimeNs(0),
            PriorityOrder::canonical(vec!["Planner".into()]).unwrap(),
        );
        q.push(event(6, PriorityClass::Expire, 1, 1)).unwrap();
        q.push(event(release_at, PriorityClass::Release, 2, 2))
            .unwrap();
        q.push(ScheduledEvent::new(
            key(6, PriorityClass::Wake, 3),
            WithinClass::Wake {
                role: "Planner".into(),
                seat: SeatId::parse("planner-1").unwrap(),
            },
            id(3).0,
            3,
        ))
        .unwrap();
        let mut at_wake = Vec::new();
        while q.next_time().is_some_and(|at| at <= SimTimeNs(6)) {
            at_wake.push(*acknowledge(&mut q).payload());
        }
        (at_wake, q.next_time())
    };
    assert_eq!(run(6), (vec![1, 2, 3], None));
    assert_eq!(run(7), (vec![1, 3], Some(SimTimeNs(7))));
}

#[test]
fn fixed_clocks_match_an_independent_enumeration_on_both_sides_of_epoch_zero() {
    for period in [1, 3, 7, 17] {
        for phase in [-19, -3, 0, 5, 23] {
            let clock = fixed("ops", period, phase);
            for now in -55..=55 {
                let expected = ((now + 1)..=(now + period))
                    .find(|at| (at - phase) % period == 0)
                    .unwrap();
                assert_eq!(clock.next_after(SimTimeNs(now)), Ok(SimTimeNs(expected)));
                assert!(clock.at(SimTimeNs(expected)).unwrap());
                assert_eq!(
                    clock.next_through(SimTimeNs(now), SimTimeNs(expected - 1)),
                    Ok(None)
                );
                assert_eq!(
                    clock.next_through(SimTimeNs(now), SimTimeNs(expected)),
                    Ok(Some(SimTimeNs(expected)))
                );
            }
        }
    }
}

#[test]
fn full_axis_fixed_arithmetic_avoids_intermediate_overflow_and_can_stop_before_next() {
    let clock = fixed("wide", i64::MAX, i64::MIN);
    assert_eq!(clock.next_after(SimTimeNs(i64::MIN)), Ok(SimTimeNs(-1)));
    assert_eq!(clock.next_after(SimTimeNs(-2)), Ok(SimTimeNs(-1)));
    assert_eq!(clock.next_after(SimTimeNs(-1)), Ok(SimTimeNs(i64::MAX - 1)));
    assert_eq!(
        clock.next_after(SimTimeNs(i64::MAX - 1)),
        Err(ClockError::Time(TimeRefusal::SimTimeOverflow)),
    );
    assert_eq!(
        clock.next_through(SimTimeNs(i64::MAX - 1), SimTimeNs(i64::MAX)),
        Ok(None),
    );
    assert!(clock.at(SimTimeNs(i64::MAX - 1)).unwrap());
    assert!(!clock.at(SimTimeNs(i64::MAX)).unwrap());
}

#[test]
fn explicit_civil_boundaries_have_no_inferred_month_length_or_silent_exhaustion() {
    let clock = civil(1, vec![28, 59, 89]);
    assert_eq!(clock.next_after(SimTimeNs(0)), Ok(SimTimeNs(28)));
    assert_eq!(clock.next_after(SimTimeNs(28)), Ok(SimTimeNs(59)));
    assert_eq!(clock.next_after(SimTimeNs(59)), Ok(SimTimeNs(89)));
    assert_eq!(clock.next_through(SimTimeNs(0), SimTimeNs(27)), Ok(None));
    assert_eq!(clock.next_through(SimTimeNs(89), SimTimeNs(89)), Ok(None));
    assert!(matches!(
        clock.next_through(SimTimeNs(89), SimTimeNs(90)),
        Err(ClockError::CalendarExhausted { .. })
    ));
    assert!(matches!(
        clock.next_after(SimTimeNs(-1)),
        Err(ClockError::BeforeCalendarCoverage { .. })
    ));
    assert!(clock.at(SimTimeNs(89)).unwrap());
    assert!(matches!(
        clock.at(SimTimeNs(90)),
        Err(ClockError::CalendarExhausted { .. })
    ));
    assert_ne!(clock.digest(), civil(2, vec![28, 59, 89]).digest());
    assert_ne!(clock.digest(), civil(1, vec![28, 60, 89]).digest());
}

#[test]
fn clock_set_ties_are_canonical_and_empty_sets_do_not_fabricate_ticks() {
    let a = ClockSet::new(vec![fixed("ops", 6, 0), fixed("day", 24, 0)]).unwrap();
    let b = ClockSet::new(vec![fixed("day", 24, 0), fixed("ops", 6, 0)]).unwrap();
    assert_eq!(a.digest(), b.digest());
    assert_eq!(
        a.next_after(SimTimeNs(18)),
        Ok(Some(ClockBoundary {
            at: SimTimeNs(24),
            clocks: vec![
                ClockName::parse("day").unwrap(),
                ClockName::parse("ops").unwrap()
            ],
        }))
    );
    assert_eq!(
        a.at(SimTimeNs(24)).unwrap(),
        b.next_after(SimTimeNs(18)).unwrap().unwrap().clocks
    );
    assert_eq!(a.next_through(SimTimeNs(18), SimTimeNs(23)), Ok(None));
    let empty = ClockSet::new(vec![]).unwrap();
    assert_eq!(empty.next_after(SimTimeNs(i64::MAX)), Ok(None));
    assert_eq!(
        empty.next_through(SimTimeNs(i64::MIN), SimTimeNs(i64::MAX)),
        Ok(None)
    );
    assert!(empty.at(SimTimeNs(0)).unwrap().is_empty());
    assert!(matches!(
        empty.next_through(SimTimeNs(1), SimTimeNs(0)),
        Err(ClockError::ReversedWindow { .. })
    ));
}

#[test]
fn malformed_civil_tables_phase_and_duplicate_clocks_refuse() {
    let declaration = ClockDecl::new(
        ClockName::parse("month").unwrap(),
        ClockPeriod::Civil(CalendarRuleId::parse("month-boundaries").unwrap()),
        SimDurationNs(0),
    )
    .unwrap();
    for boundaries in [
        vec![],
        vec![SimTimeNs(0)],
        vec![SimTimeNs(2), SimTimeNs(1)],
        vec![SimTimeNs(1), SimTimeNs(1)],
    ] {
        assert!(
            ClockSchedule::civil(declaration.clone(), id(0).0, SimTimeNs(0), boundaries).is_err()
        );
    }
    let phased = ClockDecl::new(
        declaration.name().clone(),
        declaration.period().clone(),
        SimDurationNs(1),
    )
    .unwrap();
    assert_eq!(
        ClockSchedule::civil(phased, id(0).0, SimTimeNs(0), vec![SimTimeNs(2)]),
        Err(ClockError::CivilPhaseUnsupported),
    );
    assert_eq!(
        ClockSchedule::fixed(declaration),
        Err(ClockError::ExpectedFixed)
    );
    assert!(matches!(
        ClockSet::new(vec![fixed("ops", 1, 0), fixed("ops", 2, 0)]),
        Err(ClockError::DuplicateClock(_)),
    ));
}

/// Two queues that stand at the same instant with nothing left in them, and differ only in an event that is long gone.
#[test]
fn what_has_left_the_queue_stays_in_its_digest() {
    let emptied = |events: &[ScheduledEvent<u64>]| {
        let mut q = queue();
        for event in events {
            q.push(event.clone()).unwrap();
        }
        while !q.is_empty() {
            acknowledge(&mut q);
        }
        q.digest()
    };
    let last = event(5, PriorityClass::Commit, 9, 90);
    let first = event(1, PriorityClass::Commit, 1, 10);
    let digest = emptied(&[first.clone(), last.clone()]);
    assert_eq!(emptied(&[last.clone(), first]), digest);
    for other in [
        event(1, PriorityClass::Commit, 1, 11),
        event(1, PriorityClass::Commit, 2, 10),
        event(2, PriorityClass::Commit, 1, 10),
        event(1, PriorityClass::Close, 1, 10),
    ] {
        assert_ne!(emptied(&[other, last.clone()]), digest);
    }
    assert_ne!(emptied(&[last]), digest);
}

/// Of two queues with the same past, the one with another event waiting has another digest.
#[test]
fn what_waits_in_the_queue_is_in_its_digest() {
    let waiting = |payload: u64| {
        let mut q = queue();
        q.push(event(1, PriorityClass::Commit, 1, 10)).unwrap();
        q.push(event(2, PriorityClass::Commit, 2, payload)).unwrap();
        acknowledge(&mut q);
        q.digest()
    };
    assert_eq!(waiting(20), waiting(20));
    assert_ne!(waiting(20), waiting(21));
}

/// Two wake-ups of one seat at one instant have no declared order. The queue picks none: it refuses and asks for a precedence.
#[test]
fn an_undeclared_tie_has_its_registered_exit_and_remedy() {
    let mut q = EventQueue::new(
        SimTimeNs(0),
        PriorityOrder::canonical(vec!["Planner".into()]).unwrap(),
    );
    let wake = |byte: u8| {
        ScheduledEvent::new(
            key(1, PriorityClass::Wake, byte),
            WithinClass::Wake {
                role: "Planner".into(),
                seat: SeatId::parse("seat-1").unwrap(),
            },
            id(0).0,
            u64::from(byte),
        )
    };
    q.push(wake(9)).unwrap();
    let error = q.push(wake(1)).unwrap_err();
    assert_eq!(
        error,
        QueueError::AmbiguousOrder {
            existing: key(1, PriorityClass::Wake, 9),
            incoming: key(1, PriorityClass::Wake, 1),
        }
    );
    assert_eq!(error.refusal_code(), Some(944));
    let refusal = Refusal::new(944, None, "forl-clock", error.to_string()).unwrap();
    assert_eq!(refusal.key(), "event_order_ambiguous");
    assert_eq!(refusal.exit().value(), 3);
    assert_eq!(refusal.fix(), &FixKind::DeclarePrecedence);
}

/// A calendar says nothing past its last row, and the clock makes nothing up. It asks for the input.
#[test]
fn a_calendar_without_the_next_row_asks_for_its_input() {
    let clock = civil(1, vec![28, 59, 89]);
    for error in [
        clock.next_after(SimTimeNs(89)).unwrap_err(),
        clock.at(SimTimeNs(90)).unwrap_err(),
    ] {
        assert!(
            matches!(
                error,
                ClockError::CalendarExhausted {
                    last: SimTimeNs(89),
                    ..
                }
            ),
            "{error}"
        );
        assert_eq!(error.refusal_code(), Some(506));
        let refusal = Refusal::new(506, None, "forl-clock", error.to_string()).unwrap();
        assert_eq!(refusal.key(), "input_missing_or_unreadable");
        assert_eq!(refusal.exit().value(), 5);
        assert_eq!(refusal.fix(), &FixKind::SupplyInput { field: "input" });
    }
}
