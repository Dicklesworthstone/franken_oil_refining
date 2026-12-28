//! Bounded wake observations drive real external native decisions. Continuation
//! reads stay pinned to the accepted wake and cannot mutate simulation state.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/ordered_dispatch.rs"]
mod fixture;

use fixture::{
    ANNOUNCED_RELEASE, Command, Driver, FG_PER_GRAM, HOUR_NS, Materials, Meter,
    Scenario, Submission, channel, generous_budget, planner,
    simulation_with_delivery_limits, tank,
};
use forl_clock::PriorityClass;
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::canon::Canon;
use forl_gym_contract::observation_types::{
    Digest32, Encoder, KnowledgeState, ObservationCitation, SeatId, SimTimeNs,
};
use forl_gym_contract::{ObservationPage, ObservationPageLimits};
use forl_tankage::TankAvailability;
use forl_world::commands::{ActorWake, NativeCommand, WakeObservationError};
use forl_world::decisions::DecisionRequest;
use forl_world::scheduling::{
    AdvanceReport, OperationalDriver, OperationalSimulation, WakeAdvanceStop,
};

const EXTRA_CHANNELS: usize = 64;
const WORK: u64 = 1_000_000;

#[derive(Debug, PartialEq, Eq)]
struct Checkpoint {
    at: SimTimeNs,
    simulation: Digest32,
    history: Digest32,
    driver: Digest32,
    queue: Digest32,
    clocks: Digest32,
    physical: Digest32,
    physical_history: Digest32,
    intervals: u64,
    product_fg: u128,
    availability: TankAvailability,
    wake_budget_used: u32,
}

fn checkpoint<'world>(world: &OperationalSimulation<'world, Driver<'world>>) -> Checkpoint {
    let product = world.state().farm().tank(&tank(3)).unwrap();
    Checkpoint {
        at: world.now(), simulation: world.digest(), history: world.head(),
        driver: world.driver().digest(), queue: world.queue().digest(),
        clocks: world.clocks().digest(), physical: world.state().digest(),
        physical_history: world.state().head(), intervals: world.state().settled_intervals(),
        product_fg: product.mass_fg(), availability: product.availability(),
        wake_budget_used: world.driver().wake_budget_used(),
    }
}

fn simulation<'world>(
    materials: &'world Materials, scenario: Scenario, clocks: Vec<SimTimeNs>,
) -> OperationalSimulation<'world, Driver<'world>> {
    simulation_with_delivery_limits(
        materials, scenario, false, 8, clocks, true,
        ObservationPageLimits::default(), EXTRA_CHANNELS,
    )
}

fn advance_wake<'world>(
    world: &mut OperationalSimulation<'world, Driver<'world>>, at: SimTimeNs,
) -> ActorWake {
    let report = world.advance_to_wake_boundary(at, generous_budget(), &mut Meter(WORK));
    assert!(report.advance.halt.is_none(), "{:?}", report.advance.halt);
    assert_eq!(report.reason, Some(WakeAdvanceStop::Wake { at }));
    assert_eq!(world.now(), at);
    let wake = world.driver().pending_actor_wake().unwrap().clone();
    assert_eq!(wake.id(), world.driver().pending_wake().unwrap().id());
    assert_eq!(wake.at(), at);
    assert_eq!(wake.seat(), &planner());
    wake
}

fn pages<'world>(
    world: &OperationalSimulation<'world, Driver<'world>>, wake: &ActorWake,
) -> Vec<ObservationPage> {
    let before = checkpoint(world);
    let mut meter = Meter(WORK);
    let mut result = vec![wake.first_page().clone()];
    while let Some(cursor) = result.last().unwrap().next_cursor() {
        let next = world.driver().read_wake_page(wake.seat(), wake.id(), cursor, &mut meter).unwrap();
        assert_eq!(next.cursor(), cursor);
        assert_eq!(next.binding(), wake.id());
        assert_eq!(next.seat(), wake.seat());
        assert_eq!(next.query(), wake.first_page().query());
        assert!(next.cursor() > result.last().unwrap().cursor());
        result.push(next);
    }
    for page in &result {
        assert!(page.delta().payload().len() <= 4096);
        assert_eq!(page.delta().truncated(), page.next_cursor().is_some());
        for citation in page.citations() {
            assert!(page.channels().iter().any(|(id, _)| id == &citation.channel),
                "a citation must travel with its complete channel value");
        }
    }
    assert_eq!(checkpoint(world), before, "page reads cannot alter the native simulation");
    if result.len() > 1 {
        assert!(meter.0 < WORK, "continuation reads spend external work");
    }
    result
}

fn payloads(pages: &[ObservationPage]) -> Vec<Vec<u8>> {
    pages.iter().map(|page| page.delta().payload().to_vec()).collect()
}

fn submission(
    wake: &ActorWake, action: NativeCommand<Command>, citations: Vec<ObservationCitation>,
) -> Submission {
    Submission {
        seat: wake.seat().clone(), wake: wake.id(), acknowledgements: Vec::new(),
        requests: vec![DecisionRequest { action, citations }],
    }
}

fn apply<'world>(
    world: &mut OperationalSimulation<'world, Driver<'world>>, input: Submission,
) -> AdvanceReport<fixture::DriverError> {
    world.admit_input(input, &mut Meter(WORK)).unwrap();
    assert!(world.driver().pending_actor_wake().is_none());
    let report = world.advance_until(world.now(), generous_budget(), &mut Meter(WORK));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert!(report.boundaries.iter().all(|boundary| boundary.interval.is_none()));
    report
}

fn abstain<'world>(world: &mut OperationalSimulation<'world, Driver<'world>>, wake: &ActorWake) {
    apply(world, submission(wake, NativeCommand::Abstain, Vec::new()));
}

#[test]
fn a_later_page_citation_drives_a_real_native_stop() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::External,
        vec![SimTimeNs(0), SimTimeNs(HOUR_NS), ANNOUNCED_RELEASE]);
    for at in [SimTimeNs(0), SimTimeNs(HOUR_NS)] {
        let wake = advance_wake(&mut world, at);
        abstain(&mut world, &wake);
    }
    let wake = advance_wake(&mut world, ANNOUNCED_RELEASE);
    assert!(wake.first_page().delta().truncated());
    assert!(wake.first_page().channels().iter().all(|(id, _)| id != &channel()));
    let before = checkpoint(&world);
    let delivered = pages(&world, &wake);
    assert!(delivered.len() > 1);
    let all_channels: Vec<_> = delivered.iter().flat_map(|page| page.channels().iter().cloned()).collect();
    let all_citations: Vec<_> = delivered.iter().flat_map(|page| page.citations().iter().cloned()).collect();
    let trusted = world.driver().pending_wake().unwrap().snapshot();
    assert_eq!(all_channels.as_slice(), trusted.channels(), "no lost or duplicated rows");
    assert_eq!(all_citations.as_slice(), trusted.citations());
    assert_eq!(all_channels.len(), EXTRA_CHANNELS + 1);
    let stock_page = delivered.iter().find(|page|
        page.channels().iter().any(|(id, _)| id == &channel())).unwrap();
    let stock = &stock_page.channels().iter().find(|(id, _)| id == &channel()).unwrap().1;
    assert!(matches!(&stock.state, KnowledgeState::Known { value, estimated: false }
        if value.num() == (514 * FG_PER_GRAM) as i128));
    let citation = stock_page.citations().iter().find(|citation| citation.channel == channel()).unwrap().clone();
    assert_eq!(checkpoint(&world), before);
    assert_eq!(before.availability, TankAvailability::InService);
    assert_eq!(before.product_fg, 1028 * FG_PER_GRAM);
    let report = apply(&mut world, submission(&wake,
        NativeCommand::Direct(Command::SetReceiving(false)), vec![citation]));
    assert!(report.boundaries.iter().flat_map(|boundary| &boundary.events)
        .any(|event| event.key.class == PriorityClass::ApplyMove));
    assert!(world.driver().command_outcomes().last().unwrap().is_applied());
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::OutOfService);
    assert_eq!(world.driver().applied_changes(), 1);
    assert_eq!(world.driver().wake_budget_used(), before.wake_budget_used);
    assert_eq!(payloads(&pages(&world, &wake)), payloads(&delivered),
        "Class 9 cannot rewrite the issued observation pages");
}

#[test]
fn unauthorized_or_invalid_continuations_and_stopped_reads_are_inert() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::External, vec![SimTimeNs(0)]);
    let wake = advance_wake(&mut world, SimTimeNs(0));
    let cursor = wake.first_page().next_cursor().unwrap();
    let before = checkpoint(&world);
    let other = SeatId::parse("seat-unrelated").unwrap();
    let forged_wake = Digest32::of("forl.paged-wake-test.unissued.v1", b"wake");
    for (seat, id) in [(&other, wake.id()), (wake.seat(), forged_wake)] {
        assert!(matches!(world.driver().read_wake_page(seat, id, cursor, &mut Meter(WORK)),
            Err(WakeObservationError::InvalidWake)));
        assert_eq!(checkpoint(&world), before);
    }
    assert!(matches!(world.driver().read_wake_page(wake.seat(), wake.id(), u64::MAX, &mut Meter(WORK)),
        Err(WakeObservationError::Page(_))));
    assert_eq!(checkpoint(&world), before);
    assert!(matches!(world.driver().read_wake_page(wake.seat(), wake.id(), cursor, &mut Meter(0)),
        Err(WakeObservationError::WorkStopped(Stop::Budget))));
    assert_eq!(checkpoint(&world), before);
    let first = world.driver().read_wake_page(wake.seat(), wake.id(), cursor, &mut Meter(WORK)).unwrap();
    let repeated = world.driver().read_wake_page(wake.seat(), wake.id(), cursor, &mut Meter(WORK)).unwrap();
    assert_eq!(first.delta(), repeated.delta(), "retries return the same immutable page");
    assert_eq!(checkpoint(&world), before);
}

#[test]
fn later_publication_cannot_refresh_a_frozen_page_and_a_new_wake_rejects_the_old_binding() {
    let materials = Materials::new();
    let next_at = SimTimeNs(3 * HOUR_NS);
    let mut world = simulation(&materials, Scenario::External,
        vec![SimTimeNs(0), SimTimeNs(HOUR_NS), next_at]);
    let first = advance_wake(&mut world, SimTimeNs(0));
    abstain(&mut world, &first);
    let wake = advance_wake(&mut world, SimTimeNs(HOUR_NS));
    let before = pages(&world, &wake);
    let stock = before.iter().flat_map(|page| page.channels()).find(|(id, _)| id == &channel()).unwrap();
    assert!(matches!(&stock.1.state, KnowledgeState::Pending { .. }));
    abstain(&mut world, &wake);
    let report = world.advance_until(ANNOUNCED_RELEASE, generous_budget(), &mut Meter(WORK));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert!(world.driver().pending_actor_wake().is_none());
    assert_eq!(payloads(&pages(&world, &wake)), payloads(&before));
    let new = advance_wake(&mut world, next_at);
    assert_ne!(new.id(), wake.id());
    let current_state = checkpoint(&world);
    assert!(matches!(world.driver().read_wake_page(wake.seat(), wake.id(),
        wake.first_page().next_cursor().unwrap(), &mut Meter(WORK)),
        Err(WakeObservationError::InvalidWake)));
    assert_eq!(checkpoint(&world), current_state);
    let current = pages(&world, &new);
    let stock = current.iter().flat_map(|page| page.channels()).find(|(id, _)| id == &channel()).unwrap();
    assert!(matches!(&stock.1.state, KnowledgeState::Known { .. }));
    assert!(current.iter().all(|page| page.query().available_through() == next_at));
}

#[test]
fn checkpoint_restore_and_independent_forks_preserve_the_issued_pages() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::External, vec![SimTimeNs(0)]);
    let wake = advance_wake(&mut world, SimTimeNs(0));
    let expected = payloads(&pages(&world, &wake));
    let saved = world.snapshot();
    let before = checkpoint(&world);
    let mut stopped = saved.fork().unwrap();
    let sibling = world.fork().unwrap();
    apply(&mut stopped, submission(&wake, NativeCommand::Direct(Command::SetReceiving(false)), Vec::new()));
    assert_eq!(stopped.state().farm().tank(&tank(3)).unwrap().availability(), TankAvailability::OutOfService);
    assert_eq!(checkpoint(&world), before);
    assert_eq!(checkpoint(&sibling), before);
    assert_eq!(payloads(&pages(&stopped, &wake)), expected);
    assert_eq!(payloads(&pages(&sibling, &wake)), expected);
    abstain(&mut world, &wake);
    assert!(world.driver().pending_actor_wake().is_none());
    world.restore(&saved).unwrap();
    assert_eq!(checkpoint(&world), before);
    assert_eq!(world.driver().pending_actor_wake().unwrap().digest(), wake.digest());
    assert_eq!(payloads(&pages(&world, &wake)), expected);
}

#[test]
fn hidden_future_release_twins_have_identical_actor_pages_and_continuations() {
    let materials = Materials::new();
    let clocks = vec![SimTimeNs(0), SimTimeNs(HOUR_NS)];
    let mut on_time = simulation(&materials, Scenario::OnTime, clocks.clone());
    let mut late = simulation(&materials, Scenario::Late, clocks);
    assert_ne!(on_time.digest(), late.digest(), "the private release calendars differ");
    for at in [SimTimeNs(0), SimTimeNs(HOUR_NS)] {
        let a = advance_wake(&mut on_time, at);
        let b = advance_wake(&mut late, at);
        assert_eq!(a.id(), b.id());
        assert_eq!(a.digest(), b.digest());
        let a_pages = pages(&on_time, &a);
        let b_pages = pages(&late, &b);
        assert_eq!(payloads(&a_pages), payloads(&b_pages));
        assert_eq!(a_pages.iter().map(|page| page.next_cursor()).collect::<Vec<_>>(),
            b_pages.iter().map(|page| page.next_cursor()).collect::<Vec<_>>());
        abstain(&mut on_time, &a);
        abstain(&mut late, &b);
    }
}

struct StopAtProjection {
    charged: u64,
    refused: Option<u64>,
}

impl WorkMeter for StopAtProjection {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        if units.0 > 1 {
            self.refused = Some(units.0);
            Err(Stop::Budget)
        } else {
            self.charged += units.0;
            Ok(())
        }
    }

    fn remaining(&self) -> WorkUnits { WorkUnits(WORK - self.charged) }
}

#[test]
fn stopped_page_issuance_rolls_back_the_external_wake_cache_and_economic_budget() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::External, vec![SimTimeNs(0)]);
    let before = checkpoint(&world);
    let mut meter = StopAtProjection { charged: 0, refused: None };
    let stopped = world.advance_to_wake_boundary(SimTimeNs(0), generous_budget(), &mut meter);
    assert!(stopped.advance.halt.is_some());
    assert!(stopped.advance.boundaries.is_empty());
    assert_eq!(meter.refused, Some((EXTRA_CHANNELS + 1) as u64),
        "the failure occurs at the materialized projection charge");
    assert!(meter.charged > 0, "already attempted work is not refunded");
    assert_eq!(checkpoint(&world), before);
    assert!(world.driver().pending_actor_wake().is_none());
    assert!(world.driver().pending_wake().is_none());
    let wake = advance_wake(&mut world, SimTimeNs(0));
    assert_eq!(world.driver().wake_budget_used(), 1);
    assert!(pages(&world, &wake).len() > 1);
}

#[test]
fn declared_channel_and_page_limits_fail_before_publishing_the_wake() {
    let materials = Materials::new();
    for limits in [
        ObservationPageLimits::new(4096, 16, 4096).unwrap(),
        ObservationPageLimits::new(4096, 4096, 1).unwrap(),
    ] {
        let mut world = simulation_with_delivery_limits(
            &materials, Scenario::External, false, 8, vec![SimTimeNs(0)], true,
            limits, EXTRA_CHANNELS,
        );
        let before = checkpoint(&world);
        let stopped = world.advance_to_wake_boundary(SimTimeNs(0), generous_budget(), &mut Meter(WORK));
        assert!(stopped.advance.halt.is_some());
        assert!(stopped.advance.boundaries.is_empty());
        assert_eq!(checkpoint(&world), before);
        assert!(world.driver().pending_actor_wake().is_none());
        assert!(world.driver().pending_wake().is_none());
    }
}

#[test]
fn a_wakes_digest_is_that_of_what_the_actor_was_given() {
    let materials = Materials::new();
    let mut world = simulation(&materials, Scenario::External, vec![SimTimeNs(0)]);
    let wake = advance_wake(&mut world, SimTimeNs(0));
    let mut given = Encoder::new();
    given.field(wake.id().as_bytes());
    given.field(wake.role().as_bytes());
    wake.first_page().delta().canon(&mut given);
    let domain = "forl.native-command.actor-wake.provisional.v1";
    let digest = Digest32::of(domain, &given.into_bytes());
    assert_eq!(wake.digest(), digest);
    assert_eq!(wake.clone(), wake);
}
