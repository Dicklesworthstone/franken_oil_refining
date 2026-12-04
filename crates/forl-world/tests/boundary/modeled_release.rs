//! Real product-storage coverage through the native world and event scheduler.
use super::*;
use forl_clock::{
    ClockSet, EventKey, PriorityClass, PriorityOrder, ScheduledEvent, StableId, WithinClass,
};
use forl_tankage::{
    CompletedQualitySample, ElementMassFractionLimit, ElementQualitySpec, PendingQualitySample,
    QualityReleaseError,
};
use forl_world::{
    ModeledReleaseError, ModeledReleaseOperation, SettlementError, SettlementResult,
};
use forl_world::scheduling::{
    AdvanceBudget, AdvanceError, EventOutcome, OperationalDriver, OperationalEffect,
    OperationalSimulation,
};

fn chlorine_spec(numerator: u64, denominator: u64) -> ElementQualitySpec {
    ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-MIX-1-chlorine").unwrap(),
        element: 17,
        maximum_numerator: numerator,
        maximum_denominator: denominator,
    }]).unwrap()
}

fn release_operation(state: &OperationalState<'_>, covered_fg: u128) -> ModeledReleaseOperation {
    ModeledReleaseOperation {
        at: state.now(), expected_head: state.head(), covered_fg,
        decision: digest("modeled-quality-decision"),
    }
}

fn complete_now(
    state: &OperationalState<'_>,
    id: &str,
    spec: &ElementQualitySpec,
) -> CompletedQualitySample {
    state.sample_modeled_product(&tank(3), state.now(), name(id), spec)
        .unwrap().complete(state.now()).unwrap()
}

fn settle_water(
    fixture: &Fixture,
    state: &mut OperationalState<'_>,
    end: SimTimeNs,
    amount_umol: i64,
    into_product: bool,
    meter: &mut dyn WorkMeter,
) -> Result<SettlementResult, SettlementError<NetworkKernelError>> {
    let graph = fixture.graph();
    let kernel = fixture.kernel();
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = NetworkKernelError>> =
        BTreeMap::from([(unit(), &kernel as &dyn UnitKernel<Error = NetworkKernelError>)]);
    let start = state.now();
    state.settle(SettlementContext {
        graph: &graph, layout: &fixture.layout, weights: &fixture.weights,
        max_passes: 1, meter,
        energy_budget: PlantEnergyBudget {
            max_abs_residual_j: 0, max_cumulative_abs_residual_j: 0,
        },
    }, IntervalOperation {
        start, end, enthalpy_model: digest("zero-H"), charges: vec![],
        external_feeds: BTreeMap::from([(port(), ProcessStream {
            inventory: fixture.water(amount_umol, 0, 0), enthalpy: fixture.zero_h(),
        })]),
        product_routes: vec![ProductRoute {
            product: port(),
            destination: if into_product {
                ProductDestination::Tank { tank: tank(3), segregation: class() }
            } else { ProductDestination::Export },
        }],
    }, &kernels, |_, _| Ok(fixture.zero_h()))
}

fn covered_lift(state: &OperationalState<'_>, spec: &ElementQualitySpec) -> BoundaryOperation {
    let mut request = operation(state);
    let mut lifting = draw("modeled-product-lift", 3, BoundaryDestination::Export);
    lifting.required_spec = Some(spec.digest());
    request.draws.push(lifting);
    request
}

#[test]
fn production_sample_release_and_lift_continue_one_native_world() {
    let f = Fixture::new();
    let mut state = f.state_with(false, MAX_MASS);
    let spec = chlorine_spec(0, 1);
    let produced = settle_water(&f, &mut state, SimTimeNs(10), 4, true, &mut Meter(2)).unwrap();
    assert_eq!(state.farm().tank(&tank(3)).unwrap().generation(), 1);
    assert_eq!(state.farm().tank(&tank(3)).unwrap().inventory(), &f.water(12, 0, 0));
    let without_release = covered_lift(&state, &spec);
    assert!(matches!(f.settle(&mut state, without_release), Err(BoundaryError::Movement {
        source: MovementError::Tank(TankError::NoRelease(_)), ..
    })));

    let before = snapshot(&state);
    let sample = complete_now(&state, "production-sample", &spec);
    assert_eq!(snapshot(&state), before);
    assert!(sample.report().passed());
    let request = release_operation(&state, 216_000_000_000);
    let receipt = state.release_modeled_product(request.clone(), &sample, &spec).unwrap();
    assert_eq!(receipt.previous(), produced.receipt.digest());
    assert_eq!(receipt.before_state(), before.0);
    assert_eq!(receipt.after_state(), state.digest());
    assert_eq!(receipt.digest(), state.head());
    assert_eq!(receipt.native().sample_digest(), sample.digest());
    assert!(!receipt.product_release_authorized());
    assert!(!receipt.native().product_release_authorized());
    assert_eq!(state.process_sequence(), &before.2);
    assert_eq!(state.now(), SimTimeNs(10));
    for (id, tank_before) in &before.3 {
        assert_eq!(state.farm().tank(id).unwrap().inventory(), tank_before.inventory());
    }

    let accepted = snapshot(&state);
    assert!(matches!(state.release_modeled_product(request, &sample, &spec),
        Err(ModeledReleaseError::HeadMismatch { .. })));
    assert_eq!(snapshot(&state), accepted);

    let lifting = covered_lift(&state, &spec);
    let lifted = f.settle(&mut state, lifting).unwrap();
    assert_eq!(lifted.receipt.previous(), receipt.digest());
    assert_eq!(lifted.exports[&name("modeled-product-lift")].inventory(), &f.water(6, 0, 0));
    assert_eq!(state.farm().tank(&tank(3)).unwrap().coverage().unwrap().remaining_fg(), 108_000_000_000);

    // A fresh world head cannot reset coverage by replaying the same sample.
    let after_lift = snapshot(&state);
    let replay = release_operation(&state, 108_000_000_000);
    assert!(matches!(state.release_modeled_product(replay, &sample, &spec),
        Err(ModeledReleaseError::Quality(QualityReleaseError::SampleAlreadyReleased(_)))));
    assert_eq!(snapshot(&state), after_lift);

    settle_water(&f, &mut state, SimTimeNs(20), 4, true, &mut Meter(2)).unwrap();
    assert_eq!(state.farm().tank(&tank(3)).unwrap().generation(), 2);
    let stale_lift = covered_lift(&state, &spec);
    assert!(matches!(f.settle(&mut state, stale_lift), Err(BoundaryError::Movement {
        source: MovementError::Tank(TankError::ReleaseRejected(CoverageVerdict::StaleGeneration { .. })), ..
    })));
    let new_sample = complete_now(&state, "next-production-sample", &spec);
    let next_release = release_operation(&state, 180_000_000_000);
    state.release_modeled_product(next_release, &new_sample, &spec).unwrap();
    let next_lift = covered_lift(&state, &spec);
    assert!(f.settle(&mut state, next_lift).is_ok());
    assert_eq!(state.process_sequence().steps(), 2);
}

#[test]
fn delayed_sample_cannot_release_before_world_time_and_boundary_mismatches_are_atomic() {
    let f = Fixture::new();
    let mut state = f.state_with(false, MAX_MASS);
    let spec = chlorine_spec(0, 1);
    let pending = state.sample_modeled_product(&tank(3), SimTimeNs(5), name("delayed"), &spec).unwrap();
    assert_eq!(pending.sampled_at(), SimTimeNs(0));
    assert!(matches!(pending.complete(SimTimeNs(4)), Err(QualityReleaseError::ResultsPending { .. })));
    let completed = pending.complete(SimTimeNs(5)).unwrap();
    let before = snapshot(&state);
    let early = release_operation(&state, 144_000_000_000);
    assert!(matches!(state.release_modeled_product(early, &completed, &spec),
        Err(ModeledReleaseError::Quality(QualityReleaseError::BeforeCompletion { .. }))));
    for at in [SimTimeNs(-1), SimTimeNs(5)] {
        let mut wrong_time = release_operation(&state, 144_000_000_000);
        wrong_time.at = at;
        assert!(matches!(state.release_modeled_product(wrong_time, &completed, &spec),
            Err(ModeledReleaseError::TimeMismatch { .. })));
    }
    assert_eq!(snapshot(&state), before);
    settle_water(&f, &mut state, SimTimeNs(5), 0, false, &mut Meter(2)).unwrap();
    let request = release_operation(&state, 144_000_000_000);
    state.release_modeled_product(request, &completed, &spec).unwrap();
}

#[test]
fn late_spec_mismatch_and_post_sample_topup_do_not_publish_release() {
    let f = Fixture::new();
    let mut state = f.state_with(false, MAX_MASS);
    let spec = chlorine_spec(0, 1);
    let sample = complete_now(&state, "stale-sample", &spec);
    let other_spec = chlorine_spec(1, 1_000_000);
    let before = snapshot(&state);
    let wrong_spec = release_operation(&state, 144_000_000_000);
    assert!(matches!(state.release_modeled_product(wrong_spec, &sample, &other_spec),
        Err(ModeledReleaseError::Quality(QualityReleaseError::SpecificationMismatch { .. }))));
    assert_eq!(snapshot(&state), before);
    let mut topup = operation(&state);
    topup.receipts.push(f.arrival("post-sample-arrival", 3, 1, 0, 0));
    f.settle(&mut state, topup).unwrap();
    let after_topup = snapshot(&state);
    let stale = release_operation(&state, 144_000_000_000);
    assert!(matches!(state.release_modeled_product(stale, &sample, &spec),
        Err(ModeledReleaseError::Quality(QualityReleaseError::StaleGeneration { .. }))));
    assert_eq!(snapshot(&state), after_topup);
}

#[derive(Clone)]
enum Action { Release, Lift }

#[derive(Clone)]
struct ReleaseDriver<'a> {
    fixture: &'a Fixture,
    pending: PendingQualitySample,
    specification: ElementQualitySpec,
    false_observation: bool,
}

impl<'a> OperationalDriver<'a> for ReleaseDriver<'a> {
    type Event = Action;
    type Error = String;

    fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(self.pending.digest().as_bytes());
        bytes.field(self.specification.digest().as_bytes());
        bytes.field(&[u8::from(self.false_observation)]);
        Digest32::of("modeled-release-driver", &bytes.into_bytes())
    }

    fn settle_interval(
        &mut self, state: &mut OperationalState<'a>, end: SimTimeNs, meter: &mut dyn WorkMeter,
    ) -> Result<SettlementResult, Self::Error> {
        settle_water(self.fixture, state, end, 0, false, meter).map_err(|error| format!("{error:?}"))
    }

    fn handle_event(
        &mut self, state: &mut OperationalState<'a>, event: &ScheduledEvent<Action>,
        _: &mut dyn WorkMeter,
    ) -> Result<EventOutcome<Action>, Self::Error> {
        let effect = match event.payload() {
            Action::Release => {
                let complete = self.pending.complete(state.now()).map_err(|error| error.to_string())?;
                let request = release_operation(state, 144_000_000_000);
                let receipt = state.release_modeled_product(request, &complete, &self.specification)
                    .map_err(|error| error.to_string())?;
                if self.false_observation { OperationalEffect::Observation(receipt.digest()) }
                else { OperationalEffect::Release(receipt) }
            }
            Action::Lift => {
                let request = covered_lift(state, &self.specification);
                OperationalEffect::Logistics(self.fixture.settle(state, request)
                    .map_err(|error| error.to_string())?)
            }
        };
        Ok(EventOutcome { effect, generated: vec![] })
    }
}

fn scheduled(at: i64, release: bool) -> ScheduledEvent<Action> {
    let label = if release { "release-event" } else { "lift-event" };
    ScheduledEvent::new(EventKey {
        t: SimTimeNs(at),
        class: if release { PriorityClass::Release } else { PriorityClass::Execute },
        id: StableId(digest(label)),
    }, WithinClass::Stable, digest(label), if release { Action::Release } else { Action::Lift })
}

fn simulation<'a>(f: &'a Fixture, lift_at: i64, false_observation: bool)
    -> OperationalSimulation<'a, ReleaseDriver<'a>>
{
    let state = f.state_with(false, MAX_MASS);
    let specification = chlorine_spec(0, 1);
    let pending = state.sample_modeled_product(&tank(3), SimTimeNs(5), name("queued-sample"), &specification).unwrap();
    OperationalSimulation::new(state,
        ReleaseDriver { fixture: f, pending, specification, false_observation },
        PriorityOrder::canonical(vec![]).unwrap(), ClockSet::new(vec![]).unwrap(),
        vec![scheduled(lift_at, false), scheduled(5, true)],
    ).unwrap()
}

#[test]
fn scheduled_result_availability_precedes_same_tick_covered_lift() {
    let f = Fixture::new();
    let mut world = simulation(&f, 5, false);
    let report = world.advance_until(SimTimeNs(5),
        AdvanceBudget { max_boundaries: 4, max_events: 4 }, &mut Meter(20));
    assert!(report.is_complete(), "{:?}", report.halt);
    assert_eq!(report.boundaries.len(), 1);
    let events = &report.boundaries[0].events;
    assert_eq!(events.len(), 2);
    assert!(matches!(&events[0].effect, OperationalEffect::Release(_)));
    assert!(matches!(&events[1].effect, OperationalEffect::Logistics(_)));
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().inventory(), &f.water(4, 0, 0));
    assert_eq!(world.state().farm().tank(&tank(3)).unwrap().coverage().unwrap().remaining_fg(), 72_000_000_000);
    assert_eq!(world.state().settled_intervals(), 1);
    assert!(world.queue().is_empty());
}

#[test]
fn early_lift_or_release_disguised_as_observation_rolls_back_complete_boundary() {
    let f = Fixture::new();
    for (lift_at, disguised) in [(4, false), (5, true)] {
        let mut world = simulation(&f, lift_at, disguised);
        let before = (snapshot(world.state()), world.digest(), world.head(), world.queue().digest());
        let mut meter = Meter(20);
        let report = world.advance_until(SimTimeNs(5),
            AdvanceBudget { max_boundaries: 4, max_events: 4 }, &mut meter);
        assert!(!report.is_complete());
        if disguised {
            assert!(matches!(report.halt, Some(AdvanceError::InvalidEventReceipt { .. })));
        } else {
            assert!(matches!(report.halt, Some(AdvanceError::Driver { .. })));
        }
        assert_eq!((snapshot(world.state()), world.digest(), world.head(), world.queue().digest()), before);
        assert!(meter.remaining().0 < 20);
        assert!(report.boundaries.is_empty());
    }
}
