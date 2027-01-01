//! The grade-card callback observes the exact physical children and retained
//! heel. Test water provides a simple independent femtogram mass witness.

use super::*;
use std::collections::BTreeSet;
use forl_tankage::{CrudeScreenError, OriginBudget, TauRet};
use forl_world::ScreenedBoundaryError;

const FG_PER_UMOL: i128 = 18_000_000_000;

fn tracked(f: &Fixture, grade: &str, umol: i64) -> TankContents {
    let origin = OriginId { source: digest("batch"), card: digest(grade) };
    let mass = i128::from(umol) * FG_PER_UMOL;
    TankContents::tracked(f.water(umol, 0, 0), OriginVec::single(origin, mass).unwrap())
}

pub fn tracked_state(f: &Fixture) -> OperationalState<'_> {
    let seeds = [
        (1, TankService::Crude, "transfer grade", 5),
        (2, TankService::Slop, "heel grade", 4),
        (3, TankService::Crude, "heel grade", 0),
    ].into_iter().map(|(number, service, grade, umol)| TankSeed {
        spec: TankSpec {
            id: tank(number), service, segregation: class(),
            envelope: MassEnvelope { heel_fg: 0, minimum_stock_fg: 0, maximum_fg: MAX_MASS },
        }, contents: tracked(f, grade, umol),
    }).collect();
    f.attach(f.farm(seeds))
}

fn mixed_fill(f: &Fixture, state: &OperationalState<'_>) -> BoundaryOperation {
    let mut request = operation(state);
    request.draws = vec![draw("internal", 1, BoundaryDestination::Tank(tank(2))),
        draw("lift", 2, BoundaryDestination::Export)];
    request.receipts = vec![TankArrival {
        id: name("cargo"), tank: tank(2), segregation: class(),
        contents: tracked(f, "transfer grade", 3),
    }];
    request
}

fn context<'a>(f: &'a Fixture, graph: &'a FlowsheetGraph) -> BoundaryContext<'a> {
    BoundaryContext { graph, layout: &f.layout, weights: &f.weights }
}

#[test]
fn simultaneous_receipt_screens_post_draw_heel_and_combined_actual_arrivals() {
    let f = Fixture::new();
    let graph = f.graph();
    let state = tracked_state(&f);
    let request = mixed_fill(&f, &state);
    let run = |mut operation: BoundaryOperation, rule: &str, reverse: bool| {
        let mut state = state.clone();
        if reverse { operation.draws.reverse(); }
        let result = state.settle_boundary_screened_crude(context(&f, &graph), operation,
            |id, opening, arriving| {
                assert_eq!(*id, tank(2));
                assert_eq!(opening.known, [(digest("heel grade"), 2 * FG_PER_UMOL)]);
                // A split of the odd 5-µmol parent keeps 3 and transfers 2.
                assert_eq!(arriving.known, [(digest("transfer grade"), 5 * FG_PER_UMOL)]);
                assert_eq!((opening.rest_fg, arriving.rest_fg), (0, 0));
                Ok::<_, ()>((arriving.known[0].1, digest(rule)))
            }).unwrap();
        assert_eq!(result.assessments, BTreeMap::from([(tank(2), 5 * FG_PER_UMOL)]));
        assert_eq!(result.boundary.receipt.digest(), records::boundary(&result.boundary));
        assert_eq!(result.boundary.receipts.len(), 1);
        assert_eq!(result.boundary.receipts[0].inputs, [name("cargo"), name("internal")]);
        let screens = result.boundary.receipt.crude_screens().unwrap();
        assert_eq!(screens.len(), 1);
        assert!(screens.contains_key(&tank(2)));
        assert_eq!(state.farm().tank(&tank(2)).unwrap().inventory(), &f.water(7, 0, 0));
        (state, result.boundary.receipt)
    };
    let (accepted, first) = run(request.clone(), "rule v1", false);
    let (reordered, second) = run(request.clone(), "rule v1", true);
    assert_eq!(snapshot(&accepted), snapshot(&reordered));
    assert_eq!(first, second);
    let (other, changed_rule) = run(request.clone(), "rule v2", false);
    assert_eq!(other.digest(), accepted.digest());
    assert_ne!(first.crude_screens(), changed_rule.crude_screens());
    assert_ne!(first.digest(), changed_rule.digest());

    let mut unchecked = state.clone();
    let native = f.settle(&mut unchecked, request).unwrap();
    assert_eq!(unchecked.digest(), accepted.digest());
    assert_eq!(native.receipt.operation(), first.operation());
    assert!(native.receipt.crude_screens().is_none());
    assert_ne!(native.receipt.digest(), first.digest());
}

#[test]
fn late_incompatible_fill_discards_earlier_screened_fill_and_all_draws() {
    let f = Fixture::new();
    let graph = f.graph();
    let mut state = tracked_state(&f);
    let before = snapshot(&state);
    let mut request = mixed_fill(&f, &state);
    request.receipts.push(TankArrival {
        id: name("late-cargo"), tank: tank(3), segregation: class(),
        contents: tracked(&f, "refused grade", 1),
    });
    let mut visited = Vec::new();
    let result = state.settle_boundary_screened_crude(context(&f, &graph), request,
        |id, _, _| {
            visited.push(id.clone());
            if id == &tank(3) { Err("incompatible") }
            else { Ok(((), digest("passed"))) }
        });
    assert_eq!(visited, [tank(2), tank(3)]);
    assert!(matches!(result, Err(ScreenedBoundaryError::Compatibility {
        tank: id, source: CrudeScreenError::Screen("incompatible"),
    }) if id == tank(3)));
    assert_eq!(snapshot(&state), before);
}

#[test]
fn compressed_origin_mass_reaches_the_model_and_zero_flow_preserves_native_no_op() {
    let f = Fixture::new();
    let graph = f.graph();
    let mut state = tracked_state(&f);
    let before = snapshot(&state);
    let big = tracked(&f, "main grade", 1000);
    let small = tracked(&f, "minor grade", 1);
    let truncated = OriginVec::merge_n_ary(
        &[big.origins().unwrap(), small.origins().unwrap()], TauRet::new(1, 100).unwrap(),
        OriginBudget { max_entries: 8 },
    ).unwrap();
    let mut request = operation(&state);
    request.receipts.push(TankArrival {
        id: name("cargo"), tank: tank(1), segregation: class(),
        contents: TankContents::tracked(f.water(1001, 0, 0), truncated),
    });
    let result = state.settle_boundary_screened_crude(context(&f, &graph), request.clone(),
        |_, _, arriving| {
            assert_eq!(arriving.known, [(digest("main grade"), 1000 * FG_PER_UMOL)]);
            assert_eq!(arriving.rest_fg, FG_PER_UMOL);
            assert_eq!(arriving.may_be, BTreeSet::from([digest("minor grade")]));
            Err::<((), Digest32), _>("it depends")
        });
    assert!(matches!(result, Err(ScreenedBoundaryError::Compatibility {
        source: CrudeScreenError::Screen("it depends"), ..
    })));
    assert_eq!(snapshot(&state), before);
    request.receipts[0].contents = tracked(&f, "main grade", 0);
    let result = state.settle_boundary_screened_crude(context(&f, &graph), request,
        |_, _, _| -> Result<((), Digest32), ()> { panic!("zero stock reached model") }).unwrap();
    assert!(result.assessments.is_empty());
    assert!(result.boundary.receipt.crude_screens().unwrap().is_empty());
    assert_eq!(result.boundary.receipt.digest(), records::boundary(&result.boundary));
    assert_eq!(before.0, state.digest());
}
