use forl_types::{SimDurationNs, SimTimeNs, TimeRefusal};
use forl_unitops::response::{FopdtCard, FopdtResponse, ResponseError};

const MINUTE: i64 = 60_000_000_000;

fn minutes(n: i64) -> SimTimeNs {
    SimTimeNs(n * MINUTE)
}

fn column() -> FopdtResponse {
    FopdtCard::new(1.0, SimDurationNs(30 * MINUTE), SimDurationNs(20 * MINUTE))
        .unwrap()
        .start(minutes(0), 0.0, 0.0, 4)
        .unwrap()
}

#[test]
fn twenty_minute_dead_time_in_one_hour_interval() {
    let mut response = column();
    response.setpoint(minutes(0), 1.0).unwrap();
    assert_eq!(response.advance_to(minutes(20)).unwrap(), 0.0);
    assert_eq!(response.pending_count(), 0);
    let output = response.advance_to(minutes(60)).unwrap();
    assert!((output - 0.7364028618842733).abs() < 1e-14);
    assert_eq!(response.output().to_bits(), output.to_bits());
}

#[test]
fn multiple_edges_resume_and_sample_partition_are_bit_identical() {
    let mut state = column();
    state.setpoint(minutes(0), 0.75).unwrap();
    state.setpoint(minutes(8), -0.25).unwrap();
    state.setpoint(minutes(24), 0.25).unwrap();
    state.setpoint(minutes(24), 1.50).unwrap();
    let mut one = state.clone();
    let end = SimTimeNs(64 * MINUTE + 7);
    let expected = one.advance_to(end).unwrap();
    // Analytic piecewise response, with forcing edges at 20, 28, 44 minutes.
    assert!((expected - 0.7296943669169396).abs() < 2e-15);
    // Two commands were issued before the checkpoint and take effect after it.
    state.advance_to(minutes(27)).unwrap();
    let bytes = state.checkpoint();
    let mut resumed = FopdtResponse::resume(&bytes, 2).unwrap();
    assert_eq!(resumed.checkpoint(), bytes);
    assert_eq!(resumed.output().to_bits(), state.output().to_bits());
    assert_eq!(resumed.pending_count(), 2);
    for stop in [28, 29, 41, 43, 44, 45, 59, 64] {
        state.advance_to(minutes(stop)).unwrap();
        resumed.advance_to(minutes(stop)).unwrap();
    }
    assert_eq!(state.advance_to(end).unwrap().to_bits(), expected.to_bits());
    assert_eq!(
        resumed.advance_to(end).unwrap().to_bits(),
        expected.to_bits()
    );
    assert_eq!(resumed.checkpoint(), one.checkpoint());
}

#[test]
fn bounded_queue_and_time_errors_leave_state_untouched() {
    let card = FopdtCard::new(2.0, SimDurationNs(2), SimDurationNs(3)).unwrap();
    let mut state = card.start(SimTimeNs(0), 1.0, -2.0, 1).unwrap();
    state.setpoint(SimTimeNs(5), 2.0).unwrap();
    let before = state.checkpoint();
    for (time, value, error) in [
        (-1, 1.0, ResponseError::PastTime),
        (4, 1.0, ResponseError::UnorderedSetpoints),
        (6, 2.0, ResponseError::HistoryCapacity),
        (5, f64::MAX, ResponseError::TargetOverflow),
        (5, f64::NAN, ResponseError::NonfiniteValue),
        (
            i64::MAX,
            4.0,
            ResponseError::Time(TimeRefusal::SimTimeOverflow),
        ),
    ] {
        assert_eq!(state.setpoint(SimTimeNs(time), value), Err(error));
        assert_eq!(state.checkpoint(), before);
    }
    assert_eq!(
        state.advance_to(SimTimeNs(-3)),
        Err(ResponseError::PastTime)
    );
    assert_eq!(state.checkpoint(), before);
    state.setpoint(SimTimeNs(5), -1.0).unwrap(); // replace a full queue's tail
    state.advance_to(SimTimeNs(8)).unwrap();
    assert_eq!(state.pending_count(), 0);
    state.setpoint(SimTimeNs(8), 1.0).unwrap(); // consumed entries free their slots
}

#[test]
fn gain_extremes_and_nanosecond_edges_are_finite_and_causal() {
    let card = FopdtCard::new(-1.0, SimDurationNs(i64::MAX), SimDurationNs(0)).unwrap();
    let start = SimTimeNs(i64::MAX - 1);
    let mut state = card.start(start, 0.0, 0.0, 0).unwrap();
    state.setpoint(start, -1.0).unwrap();
    let tiny = state.advance_to(SimTimeNs(i64::MAX)).unwrap();
    assert!(tiny > 0.0);
    assert!((tiny * i64::MAX as f64 - 1.0).abs() < 1e-14);
    let mut extreme = card
        .start(SimTimeNs(i64::MIN), f64::MAX, f64::MAX, 0)
        .unwrap();
    let end = extreme.advance_to(SimTimeNs(i64::MAX)).unwrap();
    assert!(end.is_finite() && end < 0.0);
}

#[test]
fn malformed_checkpoints_and_invalid_cards_are_refused() {
    assert!(matches!(
        FopdtCard::new(1.0, SimDurationNs(0), SimDurationNs(0)),
        Err(ResponseError::InvalidTimeConstant)
    ));
    assert!(matches!(
        FopdtCard::new(1.0, SimDurationNs(1), SimDurationNs(-1)),
        Err(ResponseError::NegativeDeadTime)
    ));
    assert!(matches!(
        FopdtCard::new(f64::INFINITY, SimDurationNs(1), SimDurationNs(0)),
        Err(ResponseError::NonfiniteValue)
    ));
    let mut state = column();
    state.setpoint(minutes(0), 1.0).unwrap();
    let mut bytes = state.checkpoint();
    assert!(matches!(
        FopdtResponse::resume(&bytes, 0),
        Err(ResponseError::HistoryCapacity)
    ));
    bytes.pop();
    assert!(matches!(
        FopdtResponse::resume(&bytes, 1),
        Err(ResponseError::Decode(_))
    ));
    let bytes = state.checkpoint();
    // Loss of one complete event must also be detected at a field boundary.
    assert!(matches!(
        FopdtResponse::resume(&bytes[..bytes.len() - 18], 1),
        Err(ResponseError::Decode(_))
    ));
    let mut bytes = bytes;
    bytes[1] ^= 1;
    assert!(matches!(
        FopdtResponse::resume(&bytes, 1),
        Err(ResponseError::InvalidCheckpoint)
    ));
}
