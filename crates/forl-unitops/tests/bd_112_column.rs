use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_thermo_bridge::vapor_pressure::{LeeKeslerCard, VaporPressureError};
use forl_types::{DependencyRef, Digest32, ReferenceKind};
use forl_unitops::cdu::Draw;
use forl_unitops::column::{ColumnBoundary, ColumnError, TraceOutlet, run_column};
use forl_unitops::pumparound::{PumparoundCard, PumparoundError};
use std::collections::BTreeMap;

const LIGHT: ComponentIx = ComponentIx(2);
const HEAVY: ComponentIx = ComponentIx(9);

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("column-fixture", b"cuts"),
    };
    let slot = |ix, name| {
        (
            ix,
            ComponentKind::Pseudocomponent {
                cut: ReferenceKind::parse(name).unwrap(),
                characterization: revision.clone(),
            },
        )
    };
    ComponentLayout::new(
        revision.clone(),
        vec![slot(LIGHT, "light"), slot(HEAVY, "heavy")],
    )
    .unwrap()
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("column-fixture", b"weights"),
        &[(6, 12_000_000), (17, 35_450_000)],
    )
    .unwrap()
}

fn carbon(umol: i64) -> MaterialAmount {
    MaterialAmount::Attributed {
        bulk_umol: [umol, 0, 0, 0, 0, 0, 0],
        ash_ug: 0,
    }
}

fn stage(outlet: Draw, target: u64, tolerance: u64) -> ColumnBoundary {
    ColumnBoundary {
        outlet,
        temperature_k: 400.0,
        requested_kg_per_hour: target,
        duty_j_per_hour: 0,
        pumparound: PumparoundCard::new(100, 300_000, 2.0, 1.0, tolerance, 32).unwrap(),
    }
}

fn properties() -> BTreeMap<ComponentIx, LeeKeslerCard> {
    BTreeMap::from([
        (
            LIGHT,
            LeeKeslerCard::new(500.0, 3.0e6, 0.20, 300.0, 490.0).unwrap(),
        ),
        (
            HEAVY,
            LeeKeslerCard::new(650.0, 2.0e6, 0.40, 320.0, 600.0).unwrap(),
        ),
    ])
}

#[test]
fn successive_boundaries_use_actual_bottoms_and_keep_every_account() {
    let basis = layout();
    let cl = TraceAccount::OrganicChlorine(HEAVY);
    let salt = TraceAccount::SodiumChloride;
    let mercury = TraceAccount::Mercury;
    let feed = StreamInventory::new(
        &basis,
        [
            (LIGHT, carbon(8_000_000_000)),
            (HEAVY, carbon(4_000_000_000)),
        ],
        [(cl, 1200), (salt, 41), (mercury, 7)],
    )
    .unwrap();
    let routes = BTreeMap::from([
        (salt, TraceOutlet::SourWater),
        (mercury, TraceOutlet::Residue),
    ]);
    let stages = [stage(Draw::Naphtha, 72, 2), stage(Draw::Diesel, 36, 2)];
    let result = run_column(
        &basis,
        &feed,
        &weights(),
        3600,
        &properties(),
        &routes,
        &stages,
    )
    .unwrap();
    assert_eq!(result.boundaries.len(), 2);
    for (run, boundary) in result.boundaries.iter().zip(stages) {
        let goal = i128::from(boundary.requested_kg_per_hour) * 1_000_000_000_000_000_000;
        assert!((run.mass_fg - goal).abs() <= 2_000_000_000_000_000_000);
        assert_eq!(run.fit.draw.outlet, boundary.outlet);
    }
    let top = result.products.stream(Draw::Naphtha);
    let bulk = |ix| match top.rows()[&ix] {
        MaterialAmount::Attributed { bulk_umol, .. } => bulk_umol[0],
        _ => unreachable!(),
    };
    assert!(bulk(LIGHT) > 2 * bulk(HEAVY)); // top is enriched relative to the feed
    assert_eq!(result.products.stream(Draw::SourWater).traces()[&salt], 41);
    assert_eq!(
        result.products.stream(Draw::AtmosphericResidue).traces()[&mercury],
        7
    );
    assert_eq!(
        StreamInventory::mix(&basis, &result.products.streams).unwrap(),
        feed
    );
    let mut infeasible = stages;
    infeasible[1].requested_kg_per_hour = 100; // feasible on original feed only
    assert!(matches!(
        run_column(
            &basis,
            &feed,
            &weights(),
            3600,
            &properties(),
            &routes,
            &infeasible
        ),
        Err(ColumnError::Fit {
            outlet: Draw::Diesel,
            error: PumparoundError::Draw(_)
        })
    ));
}

#[test]
fn endpoints_need_no_pressure_data_and_use_interval_mass() {
    let basis = layout();
    // 12 kg over half an hour = 24 kg/h.
    let feed = StreamInventory::new(&basis, [(LIGHT, carbon(1_000_000_000))], []).unwrap();
    let stages = [
        stage(Draw::OffGas, 0, 0),
        stage(Draw::Naphtha, 24, 0),
        stage(Draw::Diesel, 0, 0),
    ];
    let run = run_column(
        &basis,
        &feed,
        &weights(),
        1800,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &stages,
    )
    .unwrap();
    assert_eq!(run.products.stream(Draw::Naphtha), &feed);
    assert!(run.boundaries[2].fit.no_flow);
    assert_eq!(run.boundaries[1].mass_fg, 12_000_000_000_000_000_000);
    assert!(matches!(
        run_column(
            &basis,
            &feed,
            &weights(),
            0,
            &properties(),
            &BTreeMap::new(),
            &stages
        ),
        Err(ColumnError::ZeroInterval)
    ));
    let bad = [stages[1], stages[0]];
    assert!(matches!(
        run_column(
            &basis,
            &feed,
            &weights(),
            1800,
            &properties(),
            &BTreeMap::new(),
            &bad
        ),
        Err(ColumnError::InvalidBoundaryOrder(Draw::OffGas))
    ));
}

#[test]
fn a_request_above_the_exact_feed_is_infeasible_even_with_a_tolerance() {
    let basis = layout();
    let feed = StreamInventory::new(&basis, [(LIGHT, carbon(125_000_000))], []).unwrap();
    for tolerance in [0, 1] {
        let err = run_column(
            &basis,
            &feed,
            &weights(),
            3600,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &[stage(Draw::Naphtha, 2, tolerance)],
        )
        .unwrap_err();
        assert!(matches!(
            err,
            ColumnError::Fit {
                error: PumparoundError::Draw(forl_unitops::draw::DrawError::InfeasibleRate {
                    requested: 2,
                    available: 1
                }),
                ..
            }
        ));
    }
}

#[test]
fn interior_fit_uses_fractional_physical_rates_and_the_caller_budget() {
    let basis = layout();
    let run = |ash_ug, budget| {
        let feed = StreamInventory::new(
            &basis,
            [(
                LIGHT,
                MaterialAmount::Attributed {
                    bulk_umol: [0; 7],
                    ash_ug,
                },
            )],
            [],
        )
        .unwrap();
        let mut boundary = stage(Draw::Diesel, 1, 0);
        boundary.pumparound = PumparoundCard::new(100, 300_000, 0.0, 0.0, 0, budget).unwrap();
        let result = run_column(
            &basis,
            &feed,
            &weights(),
            3600,
            &properties(),
            &BTreeMap::new(),
            &[boundary],
        )?;
        assert_eq!(
            StreamInventory::mix(&basis, &result.products.streams).unwrap(),
            feed
        );
        Ok::<_, ColumnError>(result)
    };
    // A 3.2 kg/h feed, 1 kg/h draw. At 1/4 the model rounds 0.75 kg/h
    // to 1, but exact stock gives only 0.8 kg/h. 5/16 delivers exactly 1.
    let exact = run(3_200_000_000, 4).unwrap();
    assert_eq!(exact.boundaries[0].mass_fg, 1_000_000_000_000_000_000);
    assert_eq!(exact.boundaries[0].fit.draw.iterations, 4);
    let err = run(3_200_000_000, 3).unwrap_err();
    assert!(matches!(
        err,
        ColumnError::Fit {
            error: PumparoundError::Draw(forl_unitops::draw::DrawError::IterationBudget),
            ..
        }
    ));
    // The 1.25 kg/h feed rounds to one on the model basis. Physically the
    // target is an interior draw, so the bottoms retain 0.25 kg.
    let small = run(1_250_000_000, 32).unwrap();
    assert_eq!(small.boundaries[0].mass_fg, 1_000_000_000_000_000_000);
    assert!(small.boundaries[0].fit.fractionation_index.is_some());
    assert!(small.boundaries[0].fit.draw.iterations > 0);
}

#[test]
fn a_native_quantum_can_make_an_in_domain_draw_unreachable() {
    let basis = layout();
    let feed = StreamInventory::new(&basis, [(LIGHT, carbon(1))], []).unwrap();
    // One indivisible bulk µmol with a toy 2 kg quantum.
    let coarse = AtomicWeights::new(
        Digest32::of("fixture", b"coarse"),
        &[(6, 2_000_000_000_000_000)],
    )
    .unwrap();
    let result = run_column(
        &basis,
        &feed,
        &coarse,
        3600,
        &properties(),
        &BTreeMap::new(),
        &[stage(Draw::Naphtha, 1, 0)],
    );
    assert!(matches!(result, Err(ColumnError::PhysicalRate { .. })));
}

#[test]
fn missing_trace_routes_and_out_of_domain_properties_refuse() {
    let basis = layout();
    let feed = StreamInventory::new(
        &basis,
        [(LIGHT, carbon(1_000_000_000))],
        [(TraceAccount::Sodium, 10)],
    )
    .unwrap();
    let mut stages = [stage(Draw::Naphtha, 6, 1)];
    let test =
        |p: &BTreeMap<ComponentIx, LeeKeslerCard>,
         routes: &BTreeMap<TraceAccount, TraceOutlet>,
         s: &[ColumnBoundary]| run_column(&basis, &feed, &weights(), 3600, p, routes, s);
    assert!(matches!(
        test(&properties(), &BTreeMap::new(), &stages),
        Err(ColumnError::MissingTraceRoute(TraceAccount::Sodium))
    ));
    let routes = BTreeMap::from([(TraceAccount::Sodium, TraceOutlet::Residue)]);
    assert!(matches!(
        test(&BTreeMap::new(), &routes, &stages),
        Err(ColumnError::MissingProperty {
            component: LIGHT,
            ..
        })
    ));
    stages[0].temperature_k = 499.0;
    assert!(matches!(
        test(&properties(), &routes, &stages),
        Err(ColumnError::Property {
            component: LIGHT,
            error: VaporPressureError::OutsideTemperatureRange,
            ..
        })
    ));
}
