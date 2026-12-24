//! Physical logistics after interval settlement, with independent water/salt
//! witnesses rather than expected values computed by the production allocator.
use forl_flowsheet::network::*;
use forl_flowsheet::settlement::PlantEnergyBudget;
use forl_flowsheet::{FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Port, UnitNode};
use forl_tankage::{
    CoverageVerdict, DrawFraction, MassEnvelope, MovementError, OriginId, OriginPolicy,
    OriginVec, SegClassId, SegregationRegistry, Tank, TankContents, TankError, TankFarm,
    TankId, TankSeed, TankService, TankSpec,
};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryError, BoundaryOperation,
    BoundaryResult, IntervalOperation, OperationalState, ProductDestination, ProductRoute,
    SettlementContext, TankArrival, TankCharge,
};
use std::collections::BTreeMap;

#[path = "boundary/modeled_release.rs"]
mod modeled_release;
#[path = "boundary/screened_crude.rs"]
mod screened_crude;
mod records;

const WATER: ComponentIx = ComponentIx(0);
const MAX_MASS: u128 = 1_000_000_000_000_000;

fn digest(label: &str) -> Digest32 { Digest32::of("world-boundary-fixture", label.as_bytes()) }
fn name(label: &str) -> ReferenceKind { ReferenceKind::parse(label).unwrap() }
fn tank(number: u8) -> TankId { TankId::parse(&format!("boundary/TK-{number}")).unwrap() }
fn class() -> SegClassId { SegClassId::parse("water").unwrap() }
fn unit() -> UnitId { UnitId::parse("boundary/MIX-1").unwrap() }
fn port() -> Port { Port::new(unit(), 0) }
fn fraction(withdraw: u64, retained: u64) -> DrawFraction {
    DrawFraction::new(withdraw, retained).unwrap()
}

struct Fixture { layout: ComponentLayout, weights: AtomicWeights, reference: EnthalpyReferenceId }
impl Fixture {
    fn new() -> Self {
        let layout = ComponentLayout::new(
            DependencyRef { kind: name("synthetic"), digest: digest("layout") },
            vec![(WATER, ComponentKind::DefinedSpecies {
                species: SpeciesToken::parse("H2O").unwrap(), atoms: vec![(1,2),(8,1)].into(),
                standard_state: name("liquid"),
            })],
        ).unwrap();
        let weights = AtomicWeights::new(digest("weights"),
            &[(1,1_000_000),(8,16_000_000),(11,23_000_000),(17,35_000_000)]).unwrap();
        Self { layout, weights, reference: EnthalpyReferenceId(digest("reference")) }
    }
    fn water(&self, umol: i64, carry_nmol: i16, salt: i64) -> StreamInventory {
        StreamInventory::new(&self.layout,
            [(WATER, MaterialAmount::Species { umol, carry_nmol })],
            [(TraceAccount::SodiumChloride, salt)]).unwrap()
    }
    fn card(&self) -> EnergyCard {
        EnergyCard::new(UnitCardRef {
            id: UnitCardId::parse("card:boundary:l0:water@0.1.0").unwrap(), digest: digest("card"),
        }, self.reference, 0).unwrap()
    }
    fn kernel(&self) -> Mixer { Mixer::new(self.card(), 1).unwrap() }
    fn graph(&self) -> FlowsheetGraph {
        FlowsheetGraph::new(GraphSpec {
            site: UnitId::parse("boundary/SITE-1").unwrap(), reference: self.reference,
            closure_card: self.card().unit_card().clone(),
            units: vec![UnitNode { id: unit(), spec: self.kernel().spec().clone(), max_feed_mass_fg: None }],
            links: vec![], feeds: vec![port()], products: vec![port()],
        }).unwrap()
    }
    fn state(&self) -> OperationalState<'_> { self.state_with(true, MAX_MASS) }
    fn state_with(&self, released: bool, last_capacity: u128) -> OperationalState<'_> {
        let inventories = [self.water(20,-1,3), self.water(4,1,0), self.water(8,0,0),
            self.water(0,0,0), self.water(0,0,0)];
        let seeds = inventories.into_iter().enumerate().map(|(index, inventory)| TankSeed {
            spec: TankSpec {
                id: tank(index as u8 + 1),
                service: if index == 2 { TankService::Product } else { TankService::Intermediate },
                segregation: class(),
                envelope: MassEnvelope { heel_fg: 0, minimum_stock_fg: 0,
                    maximum_fg: if index == 4 { last_capacity } else { MAX_MASS } },
            },
            contents: TankContents::plain(inventory),
        }).collect();
        let mut farm = self.farm(seeds);
        if released {
            let mass = farm.tank(&tank(3)).unwrap().mass_fg();
            farm.release(&tank(3), digest("spec"), mass).unwrap();
        }
        self.attach(farm)
    }
    fn farm(&self, seeds: Vec<TankSeed>) -> TankFarm<'_> {
        TankFarm::new(&self.layout, &self.weights,
            SegregationRegistry::new(vec![class()], vec![(class(),class())]).unwrap(),
            OriginPolicy { retention_numerator: 1, retention_denominator: 100, max_entries: 8 }, seeds,
        ).unwrap()
    }
    fn attach<'a>(&'a self, farm: TankFarm<'a>) -> OperationalState<'a> {
        let process = FlowsheetSequence::new(&self.graph(), &self.layout, &self.weights,
            SimTimeNs(0), FlowsheetState::default(), 0).unwrap();
        OperationalState::new(farm, process).unwrap()
    }
    fn arrival(&self, id: &str, destination: u8, umol: i64, carry: i16, salt: i64) -> TankArrival {
        TankArrival { id: name(id), tank: tank(destination), segregation: class(),
            contents: TankContents::plain(self.water(umol,carry,salt)) }
    }
    fn settle(&self, state: &mut OperationalState<'_>, operation: BoundaryOperation)
        -> Result<BoundaryResult, BoundaryError>
    {
        let result = state.settle_boundary(BoundaryContext {
            graph: &self.graph(), layout: &self.layout, weights: &self.weights,
        }, operation)?;
        assert_eq!(result.receipt.digest(), records::boundary(&result));
        Ok(result)
    }
    fn zero_h(&self) -> TotalEnthalpy {
        TotalEnthalpy::compose(FormationEnthalpy::on_reference(self.reference,0),
            SensibleEnthalpy::on_reference(self.reference,0),
            ResidualEnthalpy::on_reference(self.reference,0), self.reference).unwrap()
    }
}

fn operation(state: &OperationalState<'_>) -> BoundaryOperation {
    BoundaryOperation { at: state.now(), expected_head: state.head(), receipts: vec![], draws: vec![] }
}
fn draw(id: &str, source: u8, destination: BoundaryDestination) -> BoundaryDraw {
    BoundaryDraw { id: name(id), source: tank(source), fraction: fraction(1,1),
        required_spec: if source == 3 { Some(digest("spec")) } else { None }, destination }
}
type Checkpoint = (Digest32, Digest32, FlowsheetSequence, BTreeMap<TankId,Tank>);
fn snapshot(state: &OperationalState<'_>) -> Checkpoint {
    (state.digest(),state.head(),state.process_sequence().clone(),state.farm().tanks().clone())
}

/// Direct fixture formula projection: [H, O, Na, Cl] in nanomoles of atoms.
fn atoms<'a>(inventories: impl IntoIterator<Item=&'a StreamInventory>) -> [i128;4] {
    let mut result = [0;4];
    for inventory in inventories {
        for (&component, amount) in inventory.rows() {
            assert_eq!(component,WATER);
            let MaterialAmount::Species { umol,carry_nmol } = amount else { panic!("fixture species") };
            let nmol = i128::from(*umol)*1000+i128::from(*carry_nmol);
            result[0] += 2*nmol; result[1] += nmol;
        }
        for (trace, amount) in inventory.traces() {
            assert_eq!(*trace,TraceAccount::SodiumChloride);
            result[2] += i128::from(*amount); result[3] += i128::from(*amount);
        }
    }
    result
}

#[test]
fn real_arrivals_transfer_and_covered_lift_close_as_one_physical_boundary() {
    let f = Fixture::new(); let mut state = f.state();
    let before = snapshot(&state);
    let mut request = operation(&state);
    request.receipts = vec![f.arrival("cargo-b",4,5,1,0),f.arrival("cargo-a",4,1,0,2)];
    request.draws = vec![draw("lift",3,BoundaryDestination::Export),
        draw("transfer",1,BoundaryDestination::Tank(tank(4)))];
    let inflows = atoms(request.receipts.iter().map(|r|r.contents.inventory()));
    let result = f.settle(&mut state, request).unwrap();
    assert_eq!(result.receipts.len(),1);
    assert_eq!(result.receipts[0].inputs,[name("cargo-a"),name("cargo-b"),name("transfer")]);
    assert_eq!(state.farm().tank(&tank(4)).unwrap().inventory(),&f.water(16,0,3));
    assert_eq!(state.farm().tank(&tank(1)).unwrap().inventory(),&f.water(10,0,2));
    assert_eq!(state.farm().tank(&tank(4)).unwrap().generation(),1);
    assert_eq!(result.exports[&name("lift")].inventory(),&f.water(4,0,0));
    assert_eq!(state.farm().tank(&tank(3)).unwrap().coverage().unwrap().remaining_fg(),72_000_000_000);
    assert_eq!(result.boundary.feed_mass_fg,108_134_000_000);
    let opening = atoms(before.3.values().map(Tank::inventory));
    let closing = atoms(state.farm().tanks().values().map(Tank::inventory));
    let outflows = atoms(result.exports.values().map(TankContents::inventory));
    for index in 0..4 { assert_eq!(opening[index]+inflows[index],closing[index]+outflows[index]); }
    assert_eq!(state.process_sequence(),&before.2);
    assert_eq!(result.receipt.previous(),before.1);
    assert_eq!(result.receipt.before_state(),before.0);
    assert_eq!(result.receipt.after_state(),state.digest());
    assert_eq!(result.receipt.digest(),state.head());
    assert_eq!(state.now(),SimTimeNs(0));
}

#[test]
fn arbitrary_request_order_has_identical_material_and_complete_receipt() {
    let f = Fixture::new(); let mut a=f.state(); let mut b=f.state();
    let mut request=operation(&a);
    request.receipts=vec![f.arrival("second",4,1,0,0),f.arrival("first",4,2,-1,2)];
    request.draws=vec![draw("transfer-b",2,BoundaryDestination::Tank(tank(4))),
        draw("transfer-a",1,BoundaryDestination::Tank(tank(4)))];
    let first=f.settle(&mut a,request.clone()).unwrap();
    request.receipts.reverse(); request.draws.reverse();
    let second=f.settle(&mut b,request).unwrap();
    assert_eq!(snapshot(&a),snapshot(&b));
    assert_eq!(first.receipt,second.receipt);
    assert_eq!(first.boundary,second.boundary);
    assert_eq!(first.receipts[0].movement.digest(),second.receipts[0].movement.digest());
}

#[test]
fn arrivals_and_cyclic_transfers_cannot_fund_same_boundary_draws() {
    let f=Fixture::new(); let mut state=f.state();
    let mut request=operation(&state);
    request.receipts.push(f.arrival("new-cargo",2,100,0,0));
    request.draws=vec![draw("one-to-two",1,BoundaryDestination::Tank(tank(2))),
        draw("two-to-one",2,BoundaryDestination::Tank(tank(1)))];
    let result=f.settle(&mut state,request).unwrap();
    let from_two=result.draws.iter().find(|d|d.source==tank(2)).unwrap();
    assert_eq!(from_two.withdrawal.contents.inventory(),&f.water(2,0,0));
    // Opening tank2 has 4,001 nmol; tie retention gets 2,001 and the draw2,000.
    assert_eq!(state.farm().tank(&tank(2)).unwrap().inventory(),&f.water(112,0,1));
    assert_eq!(state.farm().tank(&tank(1)).unwrap().inventory(),&f.water(12,0,2));
    assert_eq!(state.farm().tank(&tank(1)).unwrap().generation(),1);
    assert_eq!(state.farm().tank(&tank(2)).unwrap().generation(),1);
}

#[test]
fn late_receive_capacity_failure_rolls_back_draws_coverage_and_chain() {
    let f=Fixture::new(); let mut state=f.state_with(true,0);
    let before=snapshot(&state); let mut request=operation(&state);
    request.draws.push(draw("covered-lift",3,BoundaryDestination::Export));
    request.receipts=vec![f.arrival("early-good",4,1,0,0),f.arrival("late-overflow",5,1,0,0)];
    assert!(matches!(f.settle(&mut state,request),Err(BoundaryError::Tank {
        source:TankError::MaximumMassExceeded{..},..
    })));
    assert_eq!(snapshot(&state),before);
}

#[test]
fn product_exports_require_a_supplied_spec_and_native_current_coverage() {
    let f=Fixture::new(); let mut state=f.state(); let before=snapshot(&state);
    let mut request=operation(&state);
    request.draws.push(draw("uncovered-product",3,BoundaryDestination::Export));
    request.draws[0].required_spec=None;
    assert!(matches!(f.settle(&mut state,request.clone()),Err(BoundaryError::ProductReleaseRequired(_))));
    request.draws[0].required_spec=Some(digest("wrong-spec"));
    assert!(matches!(f.settle(&mut state,request.clone()),Err(BoundaryError::Movement {
        source:MovementError::Tank(TankError::ReleaseRejected(CoverageVerdict::SpecMismatch{..})),..
    })));
    assert_eq!(snapshot(&state),before);
    let mut no_release=f.state_with(false,MAX_MASS);
    request.expected_head=no_release.head(); request.draws[0].required_spec=Some(digest("spec"));
    assert!(matches!(f.settle(&mut no_release,request),Err(BoundaryError::Movement {
        source:MovementError::Tank(TankError::NoRelease(_)),..
    })));
}

#[test]
fn arriving_product_invalidates_old_release_without_minting_a_new_one() {
    let f=Fixture::new(); let mut state=f.state();
    let mut arrival=operation(&state); arrival.receipts.push(f.arrival("top-up",3,1,0,0));
    f.settle(&mut state,arrival).unwrap();
    let before=snapshot(&state); let mut lift=operation(&state);
    lift.draws.push(draw("after-top-up",3,BoundaryDestination::Export));
    assert!(matches!(f.settle(&mut state,lift),Err(BoundaryError::Movement {
        source:MovementError::Tank(TankError::ReleaseRejected(CoverageVerdict::StaleGeneration{..})),..
    })));
    assert_eq!(snapshot(&state),before);
}

#[test]
fn stale_retry_cannot_receive_or_withdraw_a_second_time() {
    let f=Fixture::new(); let mut state=f.state(); let mut request=operation(&state);
    request.receipts.push(f.arrival("once-only-cargo",2,10,0,0));
    request.draws.push(draw("once-only-lift",3,BoundaryDestination::Export));
    f.settle(&mut state,request.clone()).unwrap(); let after=snapshot(&state);
    assert!(matches!(f.settle(&mut state,request),Err(BoundaryError::StaleHead{..})));
    assert_eq!(snapshot(&state),after);
}

#[test]
fn ambiguous_ids_duplicate_sources_and_self_transfer_refuse_without_mutation() {
    let f=Fixture::new(); let mut state=f.state(); let before=snapshot(&state);
    let mut request=operation(&state);
    request.receipts.push(f.arrival("same",2,1,0,0));
    request.draws.push(draw("same",1,BoundaryDestination::Export));
    assert!(matches!(f.settle(&mut state,request),Err(BoundaryError::DuplicateMovement(_))));
    let mut request=operation(&state);
    request.draws=vec![draw("a",1,BoundaryDestination::Export),draw("b",1,BoundaryDestination::Tank(tank(4)))];
    assert!(matches!(f.settle(&mut state,request),Err(BoundaryError::DuplicateSourceTank(_))));
    let mut request=operation(&state); request.draws.push(draw("self",1,BoundaryDestination::Tank(tank(1))));
    assert!(matches!(f.settle(&mut state,request),Err(BoundaryError::Tank {
        source:TankError::SameTankTransfer(_),..
    })));
    assert_eq!(snapshot(&state),before);
}

#[test]
fn boundaries_must_be_at_the_accepted_cursor_and_match_pinned_context() {
    let f=Fixture::new(); let mut state=f.state(); let before=snapshot(&state);
    let mut request=operation(&state); request.receipts.push(f.arrival("cargo",2,1,0,0));
    for at in [SimTimeNs(-1),SimTimeNs(1)] {
        request.at=at;
        assert!(matches!(f.settle(&mut state,request.clone()),Err(BoundaryError::TimeMismatch{..})));
    }
    request.at=SimTimeNs(0);
    let foreign_graph=f.graph().with_utility_capacities(vec![forl_flowsheet::UtilityCapacity {
        passport:PassportId::parse("PP-SITE-000001-MIX-1-heat").unwrap(),
        kind:forl_flowsheet::UtilityKind::Heating, units:vec![unit()],maximum_j:1,
    }]).unwrap();
    assert!(matches!(state.settle_boundary(BoundaryContext {
        graph:&foreign_graph,layout:&f.layout,weights:&f.weights,
    },request),Err(BoundaryError::ContextGraphMismatch)));
    assert_eq!(snapshot(&state),before);
}

#[test]
fn tracked_transfer_keeps_actual_child_origin_mass() {
    let f=Fixture::new();
    let origin=OriginId { source:digest("cargo-origin"),card:digest("origin-card") };
    let mut seeds=Vec::new();
    for number in 1..=2 {
        let inventory=f.water(if number==1 {10}else{0},0,0);
        let origins=OriginVec::single(origin,if number==1 {180_000_000_000}else{0}).unwrap();
        seeds.push(TankSeed { spec:TankSpec {
            id:tank(number),service:TankService::Crude,segregation:class(),
            envelope:MassEnvelope {heel_fg:0,minimum_stock_fg:0,maximum_fg:MAX_MASS},
        },contents:TankContents::tracked(inventory,origins) });
    }
    let mut state=f.attach(f.farm(seeds)); let mut request=operation(&state);
    request.draws.push(draw("tracked-transfer",1,BoundaryDestination::Tank(tank(2))));
    let result=f.settle(&mut state,request).unwrap();
    assert_eq!(state.farm().tank(&tank(1)).unwrap().origins().unwrap().bound_fg(origin),90_000_000_000);
    assert_eq!(state.farm().tank(&tank(2)).unwrap().origins().unwrap().bound_fg(origin),90_000_000_000);
    assert!(!result.draws[0].withdrawal.origin_receipts.is_empty());
}

/// The record of an interval holds what a charge drew by origin as well as by material.
#[test]
fn an_interval_that_draws_tracked_stock_records_its_origins() {
    let f=Fixture::new(); let graph=f.graph(); let kernel=f.kernel();
    let mut state=screened_crude::tracked_state(&f);
    let kernels:BTreeMap<UnitId,&dyn UnitKernel<Error=NetworkKernelError>>=
        BTreeMap::from([(unit(),&kernel as &dyn UnitKernel<Error=NetworkKernelError>)]);
    let result=state.settle(SettlementContext {
        graph:&graph,layout:&f.layout,weights:&f.weights,max_passes:1,meter:&mut Meter(1),
        energy_budget:PlantEnergyBudget{max_abs_residual_j:0,max_cumulative_abs_residual_j:0},
    },IntervalOperation {
        start:SimTimeNs(0),end:SimTimeNs(10),enthalpy_model:digest("zero-H"),
        charges:vec![TankCharge{feed:port(),tank:tank(1),fraction:fraction(1,1),required_spec:None}],
        external_feeds:BTreeMap::new(),
        product_routes:vec![ProductRoute{product:port(),destination:ProductDestination::Export}],
    },&kernels,|_,_|Ok(f.zero_h())).unwrap();
    let drawn=&result.charges[0].withdrawal;
    assert!(!drawn.origin_receipts.is_empty()&&!drawn.material_receipts.is_empty());
    assert_ne!(drawn.origin_receipts,drawn.material_receipts);
    assert_eq!(result.receipt.digest(),records::interval(&result,f.reference));
    assert_eq!(result.flowsheet.receipt.digest(),records::step(&result.flowsheet,&BTreeMap::new(),1,f.reference));
}

#[test]
fn transfer_cannot_replace_source_segregation_with_an_arrivals_class() {
    let f=Fixture::new(); let original=f.state();
    let restricted=SegClassId::parse("restricted-water").unwrap();
    let seeds=original.farm().tanks().values().map(|stock| {
        let mut spec=stock.spec().clone();
        if spec.id==tank(1) {spec.segregation=restricted.clone();}
        TankSeed {spec,contents:stock.contents().clone()}
    }).collect();
    let farm=TankFarm::new(&f.layout,&f.weights,SegregationRegistry::new(
        vec![class(),restricted.clone()],
        vec![(class(),class()),(restricted.clone(),restricted.clone())],
    ).unwrap(),OriginPolicy {retention_numerator:1,retention_denominator:100,max_entries:8},seeds).unwrap();
    let mut state=f.attach(farm); let before=snapshot(&state); let mut request=operation(&state);
    request.receipts.push(f.arrival("allowed-clean-arrival",2,1,0,0));
    request.draws.push(draw("restricted-transfer",1,BoundaryDestination::Tank(tank(2))));
    assert!(matches!(f.settle(&mut state,request),Err(BoundaryError::Tank {
        source:TankError::ForbiddenSegregation {..},..
    })));
    assert_eq!(snapshot(&state),before);
}

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units:WorkUnits)->Result<(),Stop>{
        self.0=self.0.checked_sub(units.0).ok_or(Stop::Budget)?; Ok(())
    }
    fn remaining(&self)->WorkUnits{WorkUnits(self.0)}
}

#[test]
fn next_process_interval_consumes_received_stock_and_continues_the_boundary_chain() {
    let f=Fixture::new(); let mut state=f.state();
    let mut request=operation(&state); request.receipts.push(f.arrival("new-feed",4,7,-1,2));
    let arrived=f.settle(&mut state,request).unwrap();
    let before=state.digest(); let graph=f.graph(); let kernel=f.kernel();
    let kernels:BTreeMap<UnitId,&dyn UnitKernel<Error=NetworkKernelError>>=
        BTreeMap::from([(unit(),&kernel as &dyn UnitKernel<Error=NetworkKernelError>)]);
    let result=state.settle(SettlementContext {
        graph:&graph,layout:&f.layout,weights:&f.weights,max_passes:1,meter:&mut Meter(1),
        energy_budget:PlantEnergyBudget{max_abs_residual_j:0,max_cumulative_abs_residual_j:0},
    },IntervalOperation {
        start:SimTimeNs(0),end:SimTimeNs(10),enthalpy_model:digest("zero-H"),
        charges:vec![TankCharge{feed:port(),tank:tank(4),fraction:fraction(1,0),required_spec:None}],
        external_feeds:BTreeMap::new(),
        product_routes:vec![ProductRoute{product:port(),destination:ProductDestination::Export}],
    },&kernels,|_,_|Ok(f.zero_h())).unwrap();
    assert_eq!(result.receipt.digest(),records::interval(&result,f.reference));
    assert_eq!(result.receipt.previous(),arrived.receipt.digest());
    assert_eq!(result.receipt.before_state(),before);
    assert_eq!(result.exports[&port()].inventory,f.water(7,-1,2));
    assert_eq!(state.farm().tank(&tank(4)).unwrap().mass_fg(),0);
    assert_eq!(state.now(),SimTimeNs(10));
    assert_eq!(state.settled_intervals(),1);
    assert_eq!(state.process_sequence().totals().energy.residual_j,0);
}
