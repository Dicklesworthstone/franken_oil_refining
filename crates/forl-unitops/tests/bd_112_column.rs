use forl_stream::{AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory, TraceAccount};
use forl_thermo_bridge::vapor_pressure::{LeeKeslerCard, VaporPressureError};
use forl_types::{DependencyRef, Digest32, ReferenceKind};
use forl_unitops::cdu::Draw;
use forl_unitops::column::{run_column, ColumnBoundary, ColumnError, TraceOutlet};
use forl_unitops::pumparound::{PumparoundCard, PumparoundError};
use std::collections::BTreeMap;

const LIGHT: ComponentIx = ComponentIx(2);
const HEAVY: ComponentIx = ComponentIx(9);

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("column-fixture", b"cuts"),
    };
    let slot = |ix, name| (ix, ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(name).unwrap(), characterization: revision.clone(),
    });
    ComponentLayout::new(revision.clone(), vec![slot(LIGHT,"light"), slot(HEAVY,"heavy")]).unwrap()
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(Digest32::of("column-fixture", b"weights"), &[(6, 12_000_000), (17, 35_450_000)]).unwrap()
}

fn carbon(umol: i64) -> MaterialAmount {
    MaterialAmount::Attributed { bulk_umol: [umol,0,0,0,0,0,0], ash_ug: 0 }
}

fn stage(outlet: Draw, target: u64, tolerance: u64) -> ColumnBoundary {
    ColumnBoundary { outlet, temperature_k: 400.0, requested_kg_per_hour: target, duty_j_per_hour: 0,
                     pumparound: PumparoundCard::new(100, 300_000, 2.0, 1.0, tolerance, 32).unwrap() }
}

fn properties() -> BTreeMap<ComponentIx,LeeKeslerCard> {
    BTreeMap::from([
        (LIGHT, LeeKeslerCard::new(500.0, 3.0e6, 0.20, 300.0, 490.0).unwrap()),
        (HEAVY, LeeKeslerCard::new(650.0, 2.0e6, 0.40, 320.0, 600.0).unwrap()),
    ])
}

#[test]
fn successive_boundaries_use_actual_bottoms_and_keep_every_account() {
    let basis = layout();
    let cl = TraceAccount::OrganicChlorine(HEAVY);
    let salt = TraceAccount::SodiumChloride;
    let mercury = TraceAccount::Mercury;
    let feed = StreamInventory::new(&basis, [(LIGHT, carbon(8_000_000_000)), (HEAVY, carbon(4_000_000_000))],
                                    [(cl, 1200), (salt, 41), (mercury, 7)]).unwrap();
    let routes = BTreeMap::from([(salt, TraceOutlet::SourWater), (mercury, TraceOutlet::Residue)]);
    let stages = [stage(Draw::Naphtha, 72, 2), stage(Draw::Diesel, 36, 2)];
    let result = run_column(&basis, &feed, &weights(), 3600, &properties(), &routes, &stages).unwrap();
    assert_eq!(result.boundaries.len(), 2);
    for (run, boundary) in result.boundaries.iter().zip(stages) {
        let goal = i128::from(boundary.requested_kg_per_hour) * 1_000_000_000_000_000_000;
        assert!((run.mass_fg - goal).abs() <= 2_000_000_000_000_000_000);
        assert_eq!(run.fit.draw.outlet, boundary.outlet);
    }
    let top = result.products.stream(Draw::Naphtha);
    let bulk = |ix| match top.rows()[&ix] { MaterialAmount::Attributed { bulk_umol, .. } => bulk_umol[0], _ => unreachable!() };
    assert!(bulk(LIGHT) > 2 * bulk(HEAVY)); // top is enriched relative to the feed
    assert_eq!(result.products.stream(Draw::SourWater).traces()[&salt], 41);
    assert_eq!(result.products.stream(Draw::AtmosphericResidue).traces()[&mercury], 7);
    assert_eq!(StreamInventory::mix(&basis, &result.products.streams).unwrap(), feed);
    let mut infeasible = stages;
    infeasible[1].requested_kg_per_hour = 100; // feasible on original feed only
    assert!(matches!(run_column(&basis, &feed, &weights(), 3600, &properties(), &routes, &infeasible),
                     Err(ColumnError::Fit { outlet: Draw::Diesel, error: PumparoundError::Draw(_) })));
}

#[test]
fn endpoints_need_no_pressure_data_and_use_interval_mass() {
    let basis = layout();
    // 12 kg over half an hour = 24 kg/h.
    let feed = StreamInventory::new(&basis, [(LIGHT, carbon(1_000_000_000))], []).unwrap();
    let stages = [stage(Draw::OffGas, 0, 0), stage(Draw::Naphtha,24,0), stage(Draw::Diesel,0,0)];
    let run = run_column(&basis, &feed, &weights(), 1800, &BTreeMap::new(), &BTreeMap::new(), &stages).unwrap();
    assert_eq!(run.products.stream(Draw::Naphtha), &feed);
    assert!(run.boundaries[2].fit.no_flow);
    assert_eq!(run.boundaries[1].mass_fg, 12_000_000_000_000_000_000);
    assert!(matches!(run_column(&basis,&feed,&weights(),0,&properties(),&BTreeMap::new(),&stages),
                     Err(ColumnError::ZeroInterval)));
    let bad = [stages[1], stages[0]];
    assert!(matches!(run_column(&basis,&feed,&weights(),1800,&properties(),&BTreeMap::new(),&bad),
                     Err(ColumnError::InvalidBoundaryOrder(Draw::OffGas))));
}

#[test]
fn physical_quanta_can_miss_an_exact_integer_fit() {
    let basis = layout();
    // 1.5 kg in the interval rounds ties-to-even to 2 kg/h. A full cut actually delivers 1.5 kg.
    let feed = StreamInventory::new(&basis, [(LIGHT, carbon(125_000_000))], []).unwrap();
    let test = |tol| run_column(&basis, &feed, &weights(), 3600, &BTreeMap::new(), &BTreeMap::new(),
                               &[stage(Draw::Naphtha, 2, tol)]);
    assert!(matches!(test(0), Err(ColumnError::PhysicalRate { mass_fg: 1_500_000_000_000_000_000, .. })));
    assert_eq!(test(1).unwrap().products.stream(Draw::Naphtha), &feed);
}

#[test]
fn missing_trace_routes_and_out_of_domain_properties_refuse() {
    let basis = layout();
    let feed = StreamInventory::new(&basis, [(LIGHT,carbon(1_000_000_000))], [(TraceAccount::Sodium,10)]).unwrap();
    let mut stages = [stage(Draw::Naphtha, 6, 1)];
    let test = |p: &BTreeMap<ComponentIx, LeeKeslerCard>, routes: &BTreeMap<TraceAccount, TraceOutlet>, s: &[ColumnBoundary]| run_column(&basis, &feed, &weights(), 3600, p, routes, s);
    assert!(matches!(test(&properties(), &BTreeMap::new(), &stages),
                     Err(ColumnError::MissingTraceRoute(TraceAccount::Sodium))));
    let routes = BTreeMap::from([(TraceAccount::Sodium, TraceOutlet::Residue)]);
    assert!(matches!(test(&BTreeMap::new(), &routes, &stages), Err(ColumnError::MissingProperty { component: LIGHT, .. })));
    stages[0].temperature_k = 499.0;
    assert!(matches!(test(&properties(), &routes, &stages),
                     Err(ColumnError::Property { component: LIGHT, error: VaporPressureError::OutsideTemperatureRange, .. })));
}
