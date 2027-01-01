//! Produce into Product storage, wait for modeled analysis, release and lift.
//!
//! The L0 mixer routes actual declared hydrocarbon stock; it is not a reactor,
//! a calibrated refinery model or a caloric prediction. An exact element check
//! against a supplied sulfur limit is not a laboratory CoA or human authority.
//! All output remains synthetic, gate-ineligible and unauthorized for real release.

use forl_flowsheet::network::*;
use forl_flowsheet::settlement::PlantEnergyBudget;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Port, UnitNode,
};
use forl_tankage::{
    CoverageVerdict, DrawFraction, ElementMassFractionLimit, ElementQualitySpec, MassEnvelope,
    MovementError, OriginPolicy, QualityReleaseError, SegClassId, SegregationRegistry,
    TankContents, TankError, TankFarm, TankId, TankSeed, TankService, TankSpec,
};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryError, BoundaryOperation,
    BoundaryResult, IntervalOperation, ModeledReleaseOperation, OperationalState,
    ProductDestination, ProductRoute, SettlementContext, TankCharge,
};
use std::collections::BTreeMap;

const OIL: ComponentIx = ComponentIx(0);
const HOUR_NS: i64 = 3_600_000_000_000;
const FG_PER_MICROGRAM: u128 = 1_000_000_000;
// Declared integer weights: 12 g C + 2 g H + 32 micrograms S per batch.
const BATCH_MASS_UG: u128 = 14_000_032;
const BATCH_MASS_FG: u128 = BATCH_MASS_UG * FG_PER_MICROGRAM;

fn digest(label: &str) -> Digest32 {
    Digest32::of("forl.example.product-release.v1", label.as_bytes())
}
fn name(label: &str) -> ReferenceKind { ReferenceKind::parse(label).unwrap() }
fn tank(number: u8) -> TankId { TankId::parse(&format!("product-release/TK-{number}")).unwrap() }
fn unit() -> UnitId { UnitId::parse("product-release/MIX-1").unwrap() }
fn port() -> Port { Port::new(unit(), 0) }
fn class() -> SegClassId { SegClassId::parse("modeled-oil").unwrap() }
fn fraction(take: u64, keep: u64) -> DrawFraction { DrawFraction::new(take, keep).unwrap() }
fn emit(message: &str) {
    println!("lane=synthetic gate_eligible=false {message}");
}

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, work: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(work.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits { WorkUnits(self.0) }
}

struct Model {
    layout: ComponentLayout,
    weights: AtomicWeights,
    reference: EnthalpyReferenceId,
}

impl Model {
    fn new() -> Self {
        let revision = DependencyRef { kind: name("synthetic"), digest: digest("composition") };
        let layout = ComponentLayout::new(revision.clone(), vec![
            (OIL, ComponentKind::Pseudocomponent {
                cut: name("declared-product-oil"), characterization: revision,
            }),
        ]).unwrap();
        let weights = AtomicWeights::new(digest("integer-weights"), &[
            (1, 1_000_000), (6, 12_000_000), (16, 32_000_000),
        ]).unwrap();
        Self { layout, weights, reference: EnthalpyReferenceId(digest("common-zero-datum")) }
    }

    fn inventory(&self, batches: i64) -> StreamInventory {
        if batches == 0 {
            return StreamInventory::new(&self.layout, [], []).unwrap();
        }
        StreamInventory::new(&self.layout, [(OIL, MaterialAmount::Attributed {
            bulk_umol: [1_000_000 * batches, 2_000_000 * batches, batches, 0, 0, 0, 0],
            ash_ug: 0,
        })], []).unwrap()
    }

    fn energy_card(&self) -> EnergyCard {
        EnergyCard::new(UnitCardRef {
            id: UnitCardId::parse("card:release:l0:identity@0.1.0").unwrap(),
            digest: digest("identity-mixing-card"),
        }, self.reference, 0).unwrap()
    }

    fn graph(&self) -> FlowsheetGraph {
        let kernel = Mixer::new(self.energy_card(), 1).unwrap();
        FlowsheetGraph::new(GraphSpec {
            site: UnitId::parse("product-release/SITE-1").unwrap(),
            reference: self.reference,
            closure_card: self.energy_card().unit_card().clone(),
            units: vec![UnitNode { id: unit(), spec: kernel.spec().clone(), max_feed_mass_fg: None }],
            links: vec![], feeds: vec![port()], products: vec![port()],
        }).unwrap()
    }

    fn state(&self) -> OperationalState<'_> {
        let seeds = [(1, TankService::Intermediate, 3), (2, TankService::Product, 0)]
            .into_iter().map(|(number, service, batches)| TankSeed {
                spec: TankSpec {
                    id: tank(number), service, segregation: class(),
                    envelope: MassEnvelope {
                        heel_fg: 0, minimum_stock_fg: 0, maximum_fg: 4 * BATCH_MASS_FG,
                    },
                },
                contents: TankContents::plain(self.inventory(batches)),
            }).collect();
        let farm = TankFarm::new(
            &self.layout, &self.weights,
            SegregationRegistry::new(vec![class()], vec![(class(), class())]).unwrap(),
            OriginPolicy { retention_numerator: 1, retention_denominator: 100, max_entries: 8 },
            seeds,
        ).unwrap();
        let sequence = FlowsheetSequence::new(
            &self.graph(), &self.layout, &self.weights, SimTimeNs(0), FlowsheetState::default(), 0,
        ).unwrap();
        OperationalState::new(farm, sequence).unwrap()
    }

    fn zero_enthalpy(&self) -> TotalEnthalpy {
        TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(self.reference, 0),
            SensibleEnthalpy::on_reference(self.reference, 0),
            ResidualEnthalpy::on_reference(self.reference, 0), self.reference,
        ).unwrap()
    }

    /// A real stock charge, or an explicit idle interval with empty feed.
    /// Waiting never manufactures production, coverage or a new generation.
    fn advance(
        &self, state: &mut OperationalState<'_>, end: SimTimeNs,
        charge: Option<DrawFraction>, meter: &mut dyn WorkMeter,
    ) -> Result<(), String> {
        let graph = self.graph();
        let kernel = Mixer::new(self.energy_card(), 1).unwrap();
        let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = NetworkKernelError>> =
            BTreeMap::from([(unit(), &kernel as &dyn UnitKernel<Error = NetworkKernelError>)]);
        let (charges, external_feeds, destination) = match charge {
            Some(fraction) => (
                vec![TankCharge { feed: port(), tank: tank(1), fraction, required_spec: None }],
                BTreeMap::new(), ProductDestination::Tank { tank: tank(2), segregation: class() },
            ),
            None => (vec![], BTreeMap::from([(port(), ProcessStream {
                inventory: self.inventory(0), enthalpy: self.zero_enthalpy(),
            })]), ProductDestination::Export),
        };
        let start = state.now();
        let result = state.settle(SettlementContext {
            graph: &graph, layout: &self.layout, weights: &self.weights,
            max_passes: 1, meter,
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0, max_cumulative_abs_residual_j: 0,
            },
        }, IntervalOperation {
            start, end, enthalpy_model: digest("identity-zero-datum"), charges, external_feeds,
            product_routes: vec![ProductRoute { product: port(), destination }],
        }, &kernels, |_, _| Ok(self.zero_enthalpy())).map_err(|error| format!("{error:?}"))?;
        assert_eq!(result.flowsheet.receipt.energy.residual_j, 0);
        Ok(())
    }

    fn lift(
        &self, state: &mut OperationalState<'_>, specification: &ElementQualitySpec,
        id: &str, amount: DrawFraction,
    ) -> Result<BoundaryResult, BoundaryError> {
        let operation = BoundaryOperation {
            at: state.now(), expected_head: state.head(), receipts: vec![],
            draws: vec![BoundaryDraw {
                id: name(id), source: tank(2), fraction: amount,
                required_spec: Some(specification.digest()), destination: BoundaryDestination::Export,
            }],
        };
        state.settle_boundary(BoundaryContext {
            graph: &self.graph(), layout: &self.layout, weights: &self.weights,
        }, operation)
    }
}

fn main() -> Result<(), String> {
    let model = Model::new();
    let mut state = model.state();
    let mut meter = Meter(32);
    let specification = ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-MIX-1-sulfur").unwrap(),
        element: 16, maximum_numerator: 10, maximum_denominator: 1_000_000,
    }]).map_err(|error| error.to_string())?;
    emit(&format!("scope=modeled_element_quality_lifecycle sulfur_limit_ppm=10 lab_coa=false {}", forl_types::NoAuthorityFlags::new()));

    // Two of three exact feed batches reach real Product storage.
    model.advance(&mut state, SimTimeNs(HOUR_NS), Some(fraction(2, 1)), &mut meter)?;
    assert_eq!(state.farm().tank(&tank(2)).unwrap().mass_fg(), 2 * BATCH_MASS_FG);
    emit(&format!("at_minutes=60 produced_ug={}", 2 * BATCH_MASS_UG));
    let checkpoint = (state.digest(), state.head());
    match model.lift(&mut state, &specification, "premature-lift", fraction(1, 1)) {
        Err(BoundaryError::Movement {
            source: MovementError::Tank(TankError::NoRelease(_)), ..
        }) => emit("premature_lift=refused reason=missing_modeled_release"),
        other => return Err(format!("unexpected premature lift outcome: {other:?}")),
    }
    assert_eq!((state.digest(), state.head()), checkpoint);

    let pending = state.sample_modeled_product(
        &tank(2), SimTimeNs(3 * HOUR_NS / 2), name("first-sample"), &specification,
    ).map_err(|error| error.to_string())?;
    match pending.complete(state.now()) {
        Err(QualityReleaseError::ResultsPending { .. }) => emit("early_analysis=refused reason=results_pending"),
        other => return Err(format!("unexpected early analysis outcome: {other:?}")),
    }
    model.advance(&mut state, SimTimeNs(3 * HOUR_NS / 2), None, &mut meter)?;
    let completed = pending.complete(state.now()).map_err(|error| error.to_string())?;
    assert_eq!(completed.report().total_mass_fg(), 2 * BATCH_MASS_FG);
    assert_eq!(completed.report().checks()[0].element_mass_fg, 64 * FG_PER_MICROGRAM);
    assert!(completed.report().passed());
    let operation = ModeledReleaseOperation {
        at: state.now(), expected_head: state.head(), covered_fg: 2 * BATCH_MASS_FG,
        decision: digest("first-modeled-release"),
    };
    let release = state.release_modeled_product(operation, &completed, &specification)
        .map_err(|error| error.to_string())?;
    assert!(!release.native().no_authority().product_release_authorized());
    emit(&format!("at_minutes=90 modeled_release=accepted covered_ug={}", 2 * BATCH_MASS_UG));
    let first = model.lift(&mut state, &specification, "first-lift", fraction(1, 1))
        .map_err(|error| error.to_string())?;
    assert_eq!(first.exports[&name("first-lift")].inventory(), &model.inventory(1));
    assert_eq!(state.farm().tank(&tank(2)).unwrap().coverage().unwrap().remaining_fg(), BATCH_MASS_FG);
    emit(&format!("first_lift_ug={} remaining_coverage_ug={}", BATCH_MASS_UG, BATCH_MASS_UG));

    // The remaining feed batch changes the receiving quality generation even
    // though its supplied composition equals the previous batch's composition.
    model.advance(&mut state, SimTimeNs(5 * HOUR_NS / 2), Some(fraction(1, 0)), &mut meter)?;
    let checkpoint = (state.digest(), state.head());
    match model.lift(&mut state, &specification, "stale-lift", fraction(1, 1)) {
        Err(BoundaryError::Movement {
            source: MovementError::Tank(TankError::ReleaseRejected(CoverageVerdict::StaleGeneration { .. })), ..
        }) => emit("at_minutes=150 topup_ug=14000032 stale_lift=refused reason=stale_quality_generation"),
        other => return Err(format!("unexpected post-topup lift outcome: {other:?}")),
    }
    assert_eq!((state.digest(), state.head()), checkpoint);

    let pending = state.sample_modeled_product(
        &tank(2), SimTimeNs(3 * HOUR_NS), name("replacement-sample"), &specification,
    ).map_err(|error| error.to_string())?;
    model.advance(&mut state, SimTimeNs(3 * HOUR_NS), None, &mut meter)?;
    let completed = pending.complete(state.now()).map_err(|error| error.to_string())?;
    let operation = ModeledReleaseOperation {
        at: state.now(), expected_head: state.head(), covered_fg: 2 * BATCH_MASS_FG,
        decision: digest("replacement-modeled-release"),
    };
    state.release_modeled_product(operation, &completed, &specification)
        .map_err(|error| error.to_string())?;
    let final_lift = model.lift(&mut state, &specification, "final-lift", fraction(1, 0))
        .map_err(|error| error.to_string())?;
    assert_eq!(final_lift.exports[&name("final-lift")].inventory(), &model.inventory(2));
    assert_eq!(state.farm().tank(&tank(1)).unwrap().mass_fg(), 0);
    assert_eq!(state.farm().tank(&tank(2)).unwrap().mass_fg(), 0);
    assert_eq!(state.process_sequence().totals().energy.residual_j, 0);
    emit(&format!(
        "at_minutes=180 final_lift_ug={} total_lifted_ug={} feed_remaining_ug=0 product_remaining_ug=0 energy_residual_j=0",
        2 * BATCH_MASS_UG, 3 * BATCH_MASS_UG,
    ));
    Ok(())
}
