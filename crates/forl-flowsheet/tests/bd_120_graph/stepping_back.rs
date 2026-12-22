//! A recycle guess that a unit refuses, although the answer lies inside its range.

use super::*;
use forl_flowsheet::FlowsheetResult;

/// Sends back 1,400 less half of what it gets, so the guesses swing round 600. Refuses more than `limit` moles of carbon.
fn swinging(f: &Fixture, limit: i64) -> impl UnitKernel<Error = String> {
    let reference = f.reference;
    FnKernel::new(
        f.spec("swinging", 1, 2, 0),
        move |layout: &ComponentLayout, inputs: &[ProcessStream], _: &[ProcessHoldup]| {
            let Some(&MaterialAmount::Attributed { bulk_umol, .. }) =
                inputs[0].inventory.rows().get(&ComponentIx(0))
            else {
                return Err("no oil".to_owned());
            };
            let carbon = bulk_umol[0];
            if carbon > limit {
                return Err(format!("{carbon} is above {limit}"));
            }
            let back = 1_400 - carbon / 2;
            // A guess between two others has rounded grains of its own, so the product takes what is left of them.
            let came = inputs[0].flow_enthalpy_on(reference).unwrap();
            let oil = |bulk_umol: [i64; 7], joules: i64| ProcessStream {
                inventory: StreamInventory::new(
                    layout,
                    [(
                        ComponentIx(0),
                        MaterialAmount::Attributed {
                            bulk_umol,
                            ash_ug: 0,
                        },
                    )],
                    [],
                )
                .unwrap(),
                enthalpy: total(reference, joules),
            };
            let mut product = bulk_umol;
            product[0] -= back;
            product[1] -= 2 * back;
            Ok(KernelOutput::transfer(vec![
                oil(product, came + 7 * back),
                oil([back, 2 * back, 0, 0, 0, 0, 0], -7 * back),
            ]))
        },
    )
    .unwrap()
}

/// 1,000 moles of fresh carbon, and `opening` as the first guess of what comes back.
fn run(
    limit: i64,
    opening: i64,
    retreats: Option<u32>,
) -> (Result<FlowsheetResult, RunError<String>>, u64) {
    run_for(60, limit, opening, retreats)
}

fn run_for(
    max_passes: u32,
    limit: i64,
    opening: i64,
    retreats: Option<u32>,
) -> (Result<FlowsheetResult, RunError<String>>, u64) {
    let f = Fixture::new();
    let mixer = MapError::new(Mixer::new(f.card("mixer"), 2).unwrap(), |error| {
        format!("{error:?}")
    });
    let unit = swinging(&f, limit);
    let graph = f
        .graph(
            vec![node("MIX", &mixer), node("SWING", &unit)],
            vec![
                Link {
                    outlet: port("MIX", 0),
                    inlet: port("SWING", 0),
                    tear: false,
                },
                Link {
                    outlet: port("SWING", 1),
                    inlet: port("MIX", 1),
                    tear: true,
                },
            ],
            vec![port("MIX", 0)],
            vec![port("SWING", 0)],
        )
        .unwrap();
    let kernels: BTreeMap<_, &dyn UnitKernel<Error = String>> = BTreeMap::from([
        (id("MIX"), &mixer as &dyn UnitKernel<Error = String>),
        (id("SWING"), &unit as &dyn UnitKernel<Error = String>),
    ]);
    let feeds = BTreeMap::from([(port("MIX", 0), f.stream(1_000, -7_000))]);
    let state = FlowsheetState {
        tears: BTreeMap::from([(port("SWING", 1), f.stream(opening, -7 * opening))]),
        ..Default::default()
    };
    let before = state.clone();
    let mut meter = Meter(10_000);
    let context = StepContext {
        step: SimTimeNs(0),
        layout: &f.layout,
        weights: &f.weights,
        feeds: &feeds,
        max_passes,
        meter: &mut meter,
        energy_budget: PlantEnergyBudget {
            max_abs_residual_j: 0,
            max_cumulative_abs_residual_j: 0,
        },
    };
    let end = SimTimeNs(3_600_000_000_000);
    let result = match retreats {
        Some(retreats) => {
            graph.run_interval_stepping_back(end, context, &state, &kernels, retreats)
        }
        None => graph.run_interval(end, context, &state, &kernels),
    };
    assert_eq!(state, before);
    (result, 10_000 - meter.0)
}

fn refusal(result: Result<FlowsheetResult, RunError<String>>) -> String {
    match result {
        Err(RunError::Kernel { unit, source }) if unit == id("SWING") => source,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_refused_guess_is_not_a_refused_answer() {
    // The second guess is 900 and the unit gets 1,900. At the answer it gets 1,600.
    let (free, _) = run(i64::MAX, 0, None);
    let free = free.unwrap();
    assert_eq!(refusal(run(1_700, 0, None).0), "1900 is above 1700");
    let (bounded, work) = run(1_700, 0, Some(1));
    let bounded = bounded.unwrap();
    assert_eq!((free.receipt.retreats, bounded.receipt.retreats), (0, 1));
    assert_eq!(bounded.products, free.products);
    assert_eq!(bounded.state, free.state);
    assert_eq!(bounded.receipt.energy.residual_j, 0);
    assert_eq!(work, 2 * u64::from(bounded.receipt.passes));
}

#[test]
fn an_unused_retreat_changes_nothing() {
    let (plain, plain_work) = run(2_000, 0, None);
    let (ready, ready_work) = run(2_000, 0, Some(9));
    let (plain, ready) = (plain.unwrap(), ready.unwrap());
    assert_eq!(plain.receipt.digest(), ready.receipt.digest());
    assert_eq!(plain_work, ready_work);
}

#[test]
fn an_answer_outside_the_range_keeps_the_units_own_refusal() {
    // The answer needs 1,600. The search closes in on 1,550 until its retreats are used up.
    let (few, few_work) = run(1_550, 0, Some(9));
    assert!(refusal(few).ends_with("is above 1550"));
    // With enough of them it ends when nothing lies between the two guesses.
    let (many, many_work) = run_for(2_000, 1_550, 0, Some(2_000));
    assert_eq!(refusal(many), "1551 is above 1550");
    println!("{few_work} and {many_work} evaluations");
    assert!(few_work < many_work);
    // A run that uses up its passes in between has not converged, and says so.
    let (short, _) = run(1_550, 0, Some(2_000));
    assert_eq!(short.unwrap_err().refusal_code(), Some(107));
}

#[test]
fn a_refused_opening_guess_is_final() {
    let (result, work) = run(1_700, 900, Some(50));
    assert_eq!(refusal(result), "1900 is above 1700");
    assert_eq!(work, 2);
}
