//! Deterministic drum timing, availability and physical release boundaries.
//! These are source regressions; execute on the repository's RCH/DSR runner.

use forl_types::{SimDurationNs, SimTimeNs};
use forl_unitops::coker::cycle::{CycleError, DrumBankCycle, DrumPosition, DrumTiming};
use forl_unitops::coker::{DrumCycleSchedule, DrumPhase, NS_PER_HOUR};

fn timing() -> DrumTiming {
    // Declared synthetic nanosecond durations, total 32; no unit model values.
    DrumTiming::new([16, 1, 2, 1, 1, 3, 1, 1, 6].map(SimDurationNs)).unwrap()
}

fn bank() -> DrumBankCycle {
    DrumBankCycle::new(
        SimTimeNs(0),
        timing(),
        vec![SimDurationNs(0), SimDurationNs(16)],
    )
    .unwrap()
}

#[test]
fn all_nine_phases_begin_at_the_exact_declared_edges() {
    let bank = bank();
    let edges = [0, 16, 17, 19, 20, 21, 24, 25, 26];
    let durations = [16, 1, 2, 1, 1, 3, 1, 1, 6];
    for (index, phase) in DrumPhase::SEQUENCE.into_iter().enumerate() {
        let at = SimTimeNs(edges[index]);
        assert_eq!(
            bank.position_at(0, at).unwrap(),
            DrumPosition {
                phase,
                elapsed: SimDurationNs(0),
                remaining: SimDurationNs(durations[index]),
            }
        );
        let last = SimTimeNs(edges[index] + durations[index] - 1);
        assert_eq!(bank.position_at(0, last).unwrap().phase, phase);
        assert_eq!(
            bank.position_at(0, last).unwrap().remaining,
            SimDurationNs(1)
        );
    }
    assert_eq!(
        bank.position_at(0, SimTimeNs(32)).unwrap().phase,
        DrumPhase::Fill
    );
    assert_eq!(
        bank.position_at(0, SimTimeNs(32)).unwrap().elapsed,
        SimDurationNs(0)
    );
}

#[test]
fn half_open_fill_switch_and_cut_end_have_distinct_meanings() {
    let bank = bank();
    let fill = bank.interval(SimTimeNs(15), SimTimeNs(16)).unwrap();
    assert!(fill.drums[0].is_filling());
    assert!(fill.drums[0].finishes_fill());
    assert!(!fill.drums[0].finishes_cut());
    assert_eq!(fill.drums[0].after, DrumPhase::SteamOut);
    assert!(!fill.drums[1].is_filling());
    assert_eq!(fill.drums[1].after, DrumPhase::Fill);
    assert_eq!(bank.filling_drums_at(SimTimeNs(16)), vec![1]);

    let before_cut = bank.interval(SimTimeNs(20), SimTimeNs(21)).unwrap();
    assert_eq!(before_cut.drums[0].after, DrumPhase::Cut);
    assert!(!before_cut.drums[0].finishes_cut());
    let within_cut = bank.interval(SimTimeNs(21), SimTimeNs(23)).unwrap();
    assert_eq!(within_cut.drums[0].during, DrumPhase::Cut);
    assert!(!within_cut.drums[0].transitioned);
    assert!(!within_cut.drums[0].finishes_cut());
    let cut_end = bank.interval(SimTimeNs(23), SimTimeNs(24)).unwrap();
    assert!(cut_end.drums[0].finishes_cut());
    assert_eq!(cut_end.drums[0].after, DrumPhase::Head);
    assert!(!bank.interval(SimTimeNs(24), SimTimeNs(25)).unwrap().drums[0].finishes_cut());
}

#[test]
fn next_boundary_is_strict_and_a_crossed_phase_refuses() {
    let bank = bank();
    let expected = [1, 3, 4, 5, 8, 9, 10, 16, 17, 19, 20, 21, 24, 25, 26, 32];
    let mut now = SimTimeNs(0);
    for edge in expected {
        let next = bank.next_boundary_after(now).unwrap();
        assert_eq!(next, SimTimeNs(edge));
        assert!(next > now);
        let interval = bank.interval(now, next).unwrap();
        assert!(interval.drums.iter().any(|drum| drum.transitioned));
        now = next;
    }
    assert_eq!(
        bank.interval(SimTimeNs(0), SimTimeNs(2)),
        Err(CycleError::CrossedBoundary { at: SimTimeNs(1) })
    );
    assert_eq!(
        bank.interval(SimTimeNs(10), SimTimeNs(17)),
        Err(CycleError::CrossedBoundary { at: SimTimeNs(16) })
    );
    for (start, end) in [(5, 5), (5, 4)] {
        assert_eq!(
            bank.interval(SimTimeNs(start), SimTimeNs(end)),
            Err(CycleError::InvalidInterval {
                start: SimTimeNs(start),
                end: SimTimeNs(end),
            })
        );
    }
}

#[test]
fn intermediate_observations_do_not_reset_or_accelerate_a_drum() {
    let bank = bank();
    // Both drums keep their phase between 10 and 16. Six observation cuts
    // leave the same final phases and emit the one Fill completion once.
    let whole = bank.interval(SimTimeNs(10), SimTimeNs(16)).unwrap();
    let mut completions = [0; 2];
    let mut final_phases = [DrumPhase::Fill; 2];
    for time in 10..16 {
        let part = bank.interval(SimTimeNs(time), SimTimeNs(time + 1)).unwrap();
        for drum in part.drums {
            completions[drum.drum] += usize::from(drum.finishes_fill());
            final_phases[drum.drum] = drum.after;
        }
    }
    assert_eq!(completions, [1, 0]);
    assert_eq!(final_phases, [whole.drums[0].after, whole.drums[1].after]);
}

#[test]
fn explicit_pair_offsets_can_leave_a_real_receiving_gap() {
    let timing = DrumTiming::new([4, 1, 1, 1, 1, 1, 1, 1, 1].map(SimDurationNs)).unwrap();
    let bank = DrumBankCycle::new(
        SimTimeNs(0),
        timing.clone(),
        vec![SimDurationNs(0), SimDurationNs(6)],
    )
    .unwrap();
    for time in [0, 3, 12, 15] {
        assert_eq!(bank.filling_drums_at(SimTimeNs(time)), vec![0]);
    }
    for time in [6, 9, 18, 21] {
        assert_eq!(bank.filling_drums_at(SimTimeNs(time)), vec![1]);
    }
    for time in [4, 5, 10, 11, 16, 17] {
        assert!(bank.filling_drums_at(SimTimeNs(time)).is_empty());
    }
    for second in [0, 3, 9, 11] {
        assert_eq!(
            DrumBankCycle::new(
                SimTimeNs(0),
                timing.clone(),
                vec![SimDurationNs(0), SimDurationNs(second)]
            ),
            Err(CycleError::OverlappingFill { pair: 0 })
        );
    }
}

#[test]
fn phases_and_offsets_are_validated_without_saturating_time() {
    for index in 0..9 {
        for invalid in [0, -1] {
            let mut durations = [SimDurationNs(1); 9];
            durations[index] = SimDurationNs(invalid);
            assert_eq!(
                DrumTiming::new(durations),
                Err(CycleError::InvalidPhaseDuration {
                    phase: DrumPhase::SEQUENCE[index],
                    duration: SimDurationNs(invalid),
                })
            );
        }
    }
    let mut durations = [SimDurationNs(1); 9];
    durations[0] = SimDurationNs(i64::MAX);
    assert_eq!(
        DrumTiming::new(durations),
        Err(CycleError::CycleDurationOverflow)
    );
    for count in [0, 1, 3, 5, 7, 8] {
        assert_eq!(
            DrumBankCycle::new(SimTimeNs(0), timing(), vec![SimDurationNs(0); count]),
            Err(CycleError::InvalidDrumCount { count })
        );
    }
    assert_eq!(
        DrumBankCycle::new(
            SimTimeNs(0),
            timing(),
            vec![
                SimDurationNs(0),
                SimDurationNs(16),
                SimDurationNs(8),
                SimDurationNs(9),
            ]
        ),
        Err(CycleError::OverlappingFill { pair: 1 })
    );
    assert_eq!(
        bank().position_at(2, SimTimeNs(0)),
        Err(CycleError::UnknownDrum { drum: 2 })
    );
}

#[test]
fn negative_epochs_and_offsets_remain_periodic_and_canonical() {
    let positive = DrumBankCycle::new(
        SimTimeNs(-100),
        timing(),
        vec![SimDurationNs(0), SimDurationNs(16)],
    )
    .unwrap();
    let negative = DrumBankCycle::new(
        SimTimeNs(-100),
        timing(),
        vec![SimDurationNs(-32), SimDurationNs(-16)],
    )
    .unwrap();
    assert_eq!(positive, negative);
    assert_eq!(negative.offsets(), &[SimDurationNs(0), SimDurationNs(16)]);
    assert_eq!(
        negative.position_at(0, SimTimeNs(-101)).unwrap(),
        DrumPosition {
            phase: DrumPhase::WarmUp,
            elapsed: SimDurationNs(5),
            remaining: SimDurationNs(1),
        }
    );
    assert_eq!(
        negative.next_boundary_after(SimTimeNs(-101)),
        Ok(SimTimeNs(-100))
    );
    assert_eq!(negative.filling_drums_at(SimTimeNs(-100)), vec![0]);
    for time in -200..200 {
        assert_eq!(
            negative.position_at(0, SimTimeNs(time)),
            negative.position_at(0, SimTimeNs(time + 32))
        );
        assert_eq!(negative.filling_drums_at(SimTimeNs(time)).len(), 1);
    }
}

#[test]
fn the_complete_signed_time_domain_uses_checked_wide_arithmetic() {
    let bank = DrumBankCycle::new(
        SimTimeNs(i64::MAX),
        timing(),
        vec![SimDurationNs(i64::MIN), SimDurationNs(i64::MIN + 16)],
    )
    .unwrap();
    // MIN - MAX = -(2^64 - 1), which is 1 modulo this 32 ns cycle.
    assert_eq!(
        bank.position_at(0, SimTimeNs(i64::MIN)).unwrap(),
        DrumPosition {
            phase: DrumPhase::Fill,
            elapsed: SimDurationNs(1),
            remaining: SimDurationNs(15),
        }
    );
    assert_eq!(
        bank.position_at(1, SimTimeNs(i64::MIN)).unwrap().phase,
        DrumPhase::Quench
    );
    assert_eq!(
        bank.next_boundary_after(SimTimeNs(i64::MAX)),
        Err(CycleError::BoundaryOverflow {
            after: SimTimeNs(i64::MAX),
        })
    );
    assert!(matches!(
        bank.interval(SimTimeNs(i64::MIN), SimTimeNs(i64::MAX)),
        Err(CycleError::CrossedBoundary { .. })
    ));

    let edge_at_max = DrumBankCycle::new(
        SimTimeNs(i64::MAX - 16),
        timing(),
        vec![SimDurationNs(0), SimDurationNs(16)],
    )
    .unwrap();
    assert_eq!(
        edge_at_max.next_boundary_after(SimTimeNs(i64::MAX - 1)),
        Ok(SimTimeNs(i64::MAX))
    );
    assert!(
        edge_at_max
            .interval(SimTimeNs(i64::MAX - 1), SimTimeNs(i64::MAX))
            .unwrap()
            .drums[0]
            .finishes_fill()
    );

    let no_edge = DrumBankCycle::new(
        SimTimeNs(i64::MAX - 6),
        timing(),
        vec![SimDurationNs(0), SimDurationNs(16)],
    )
    .unwrap();
    let last = no_edge
        .interval(SimTimeNs(i64::MAX - 1), SimTimeNs(i64::MAX))
        .unwrap();
    assert!(last.drums.iter().all(|drum| !drum.transitioned));
}

#[test]
fn thirty_days_of_two_staggered_pairs_release_only_at_the_cut_edges() {
    let schedule = DrumCycleSchedule::new(2, 16).unwrap();
    let timing = DrumTiming::from_schedule(&schedule).unwrap();
    assert_eq!(timing.period(), SimDurationNs(32 * NS_PER_HOUR));
    let bank = DrumBankCycle::new(
        SimTimeNs(0),
        timing,
        [0, 16, 8, 24]
            .map(|h| SimDurationNs(h * NS_PER_HOUR))
            .to_vec(),
    )
    .unwrap();
    let horizon = SimTimeNs(30 * 24 * NS_PER_HOUR);
    let mut now = SimTimeNs(0);
    let mut cuts = [0; 4];
    let mut fills = [0; 4];
    while now < horizon {
        assert_eq!(bank.filling_drums_at(now).len(), 2);
        let end = bank.next_boundary_after(now).unwrap().min(horizon);
        let interval = bank.interval(now, end).unwrap();
        for drum in interval.drums {
            cuts[drum.drum] += usize::from(drum.finishes_cut());
            fills[drum.drum] += usize::from(drum.finishes_fill());
            if drum.finishes_cut() {
                assert_eq!(drum.after, DrumPhase::Head);
            }
        }
        now = end;
    }
    // Cut ends modulo 32 h: [24, 8, 0, 16]; count events in (0, 720 h].
    assert_eq!(cuts, [22, 23, 22, 23]);
    assert_eq!(fills, [23, 22, 22, 23]);
    assert_eq!(now, horizon);
}
