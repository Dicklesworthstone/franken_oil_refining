//! A recycle guess that a unit refuses, although the answer lies inside its range, and guesses that go round in a circle beside the answer.

use super::*;
use forl_flowsheet::{FlowsheetResult, FlowsheetSequence};

/// Sends back 1,400 less half of what it gets, so the guesses swing round 600.
pub(super) fn halving(carbon: i64) -> i64 {
    1_400 - carbon / 2
}

/// The same, but half of an odd number is rounded away from the answer. So 599 follows 601 and 601 follows 599.
fn rounding_off(carbon: i64) -> i64 {
    let above = carbon - 1_600;
    600 - (above + above.signum()) / 2
}

/// Comes up to 10,000 by a tenth of what is missing, rounded up, and then goes to and fro between 9,992 and 9,993. From above it comes down by a tenth,
/// rounded down, and stays at 10,009. The reformer's recycle did this with a few micromoles (RC-33.62).
fn only_from_above(carbon: i64) -> i64 {
    let back = carbon - 1_000;
    match 10_000 - back {
        short @ 9.. => back + (short + 9) / 10,
        8 => back + 1,
        1..=7 => 9_992,
        over => back + over / 10,
    }
}

/// Sends back `back` of the carbon that it gets. Refuses more than `limit` moles of carbon.
pub(super) fn swinging(
    f: &Fixture,
    limit: i64,
    back: fn(i64) -> i64,
) -> impl UnitKernel<Error = String> {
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
            let back = back(carbon);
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
    run_for(60, halving, limit, opening, retreats)
}

type Kernels<'a> = BTreeMap<UnitId, &'a dyn UnitKernel<Error = String>>;

/// Hands the loop to `settle`: its graph and units, what may be spent on it, and its opening state.
fn looped<T>(
    max_passes: u32,
    back: fn(i64) -> i64,
    limit: i64,
    opening: i64,
    settle: impl FnOnce(&FlowsheetGraph, &Kernels<'_>, StepContext<'_>, &FlowsheetState) -> T,
) -> (T, u64) {
    let f = Fixture::new();
    let mixer = MapError::new(Mixer::new(f.card("mixer"), 2).unwrap(), |error| {
        format!("{error:?}")
    });
    let unit = swinging(&f, limit, back);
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
    let kernels: Kernels<'_> = BTreeMap::from([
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
    let result = settle(&graph, &kernels, context, &state);
    assert_eq!(state, before);
    (result, 10_000 - meter.0)
}

const HOUR: SimTimeNs = SimTimeNs(3_600_000_000_000);

fn run_for(
    max_passes: u32,
    back: fn(i64) -> i64,
    limit: i64,
    opening: i64,
    retreats: Option<u32>,
) -> (Result<FlowsheetResult, RunError<String>>, u64) {
    looped(
        max_passes,
        back,
        limit,
        opening,
        |graph, kernels, context, state| match retreats {
            Some(retreats) => {
                graph.run_interval_stepping_back(HOUR, context, state, kernels, retreats)
            }
            None => graph.run_interval(HOUR, context, state, kernels),
        },
    )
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
    let (many, many_work) = run_for(2_000, halving, 1_550, 0, Some(2_000));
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

#[test]
fn guesses_that_go_round_in_a_circle_are_taken_out_of_it() {
    let circling = |passes, retreats| run_for(passes, rounding_off, i64::MAX, 0, retreats).0;
    // Without an allowance the passes run out.
    for passes in [60, 500] {
        let error = circling(passes, None).unwrap_err();
        assert!(matches!(error, RunError::Nonconverged { passes: p, .. } if p == passes));
        assert_eq!(error.refusal_code(), Some(107));
    }
    let settled = circling(60, Some(9)).unwrap();
    let Some(MaterialAmount::Attributed { bulk_umol, .. }) = settled.state.tears[&port("SWING", 1)]
        .inventory
        .rows()
        .get(&ComponentIx(0))
    else {
        panic!("no oil");
    };
    assert_eq!(bulk_umol[0], 600);
    assert_eq!(settled.receipt.energy.residual_j, 0);
    println!(
        "{} passes, {} back",
        settled.receipt.passes, settled.receipt.retreats
    );
    assert!((1..9).contains(&settled.receipt.retreats));
    // The answer is the one that a guess beside it finds without help.
    let (near, _) = run_for(60, rounding_off, i64::MAX, 600, None);
    let near = near.unwrap();
    assert_eq!(near.receipt.retreats, 0);
    assert_eq!(near.products, settled.products);
}

#[test]
fn a_loop_that_circles_on_one_side_of_its_answer_comes_in_from_the_other() {
    let run = |opening, retreats| run_for(2_000, only_from_above, i64::MAX, opening, retreats).0;
    assert_eq!(run(0, None).unwrap_err().refusal_code(), Some(107));
    let settled = run(0, Some(9)).unwrap();
    let from_above = run(20_000, None).unwrap();
    println!(
        "{} passes, {} back; from above {} passes",
        settled.receipt.passes, settled.receipt.retreats, from_above.receipt.passes
    );
    assert!((1..9).contains(&settled.receipt.retreats));
    assert_eq!(from_above.receipt.retreats, 0);
    let back = |result: &FlowsheetResult| match result.state.tears[&port("SWING", 1)]
        .inventory
        .rows()[&ComponentIx(0)]
    {
        MaterialAmount::Attributed { bulk_umol, .. } => bulk_umol[0],
        _ => panic!("no oil"),
    };
    assert_eq!(back(&from_above), 10_009);
    assert!(
        (10_000..=10_009).contains(&back(&settled)),
        "{}",
        back(&settled)
    );
}

/// Whoever settles one interval after the other, as the world does, gets the same help. A world of its own recycles stood still without it (BD-094).
#[test]
fn a_sequence_steps_out_of_a_circle_too() {
    let sequence = |back: fn(i64) -> i64| {
        let settle = |graph: &FlowsheetGraph,
                      kernels: &Kernels<'_>,
                      context: StepContext<'_>,
                      state: &FlowsheetState| {
            let (layout, weights) = (context.layout, context.weights);
            let opened =
                FlowsheetSequence::new(graph, layout, weights, context.step, state.clone(), 0);
            opened
                .unwrap()
                .advance(graph, HOUR, context, kernels)
                .map(|step| step.result)
        };
        looped(300, back, i64::MAX, 0, settle).0
    };
    let settled = sequence(rounding_off).unwrap();
    let alone = run_for(300, rounding_off, i64::MAX, 0, Some(300))
        .0
        .unwrap();
    assert!(settled.receipt.retreats > 0);
    assert_eq!(settled.receipt.digest(), alone.receipt.digest());
    // There is no help where there is no answer.
    assert!(sequence(|carbon| 600 + (carbon + 1) % 2).is_err());
}

/// Half of what the unit gets comes back, so the recycle is as large as the feed. Each interval has its seconds and its moles of carbon.
fn settled_one_after_the_other(opening: i64, intervals: &[(i64, i64)]) -> Vec<FlowsheetResult> {
    let settle = |graph: &FlowsheetGraph,
                  kernels: &Kernels<'_>,
                  context: StepContext<'_>,
                  state: &FlowsheetState| {
        let f = Fixture::new();
        let (layout, weights) = (context.layout, context.weights);
        let mut sequence =
            FlowsheetSequence::new(graph, layout, weights, context.step, state.clone(), 0).unwrap();
        let mut results = Vec::new();
        for &(seconds, carbon) in intervals {
            let feeds = BTreeMap::from([(port("MIX", 0), f.stream(carbon, -7 * carbon))]);
            let step = sequence.end();
            let context = StepContext {
                step,
                layout,
                weights,
                feeds: &feeds,
                max_passes: context.max_passes,
                meter: &mut *context.meter,
                energy_budget: context.energy_budget,
            };
            let end = SimTimeNs(step.0 + seconds * 1_000_000_000);
            let advanced = sequence.advance(graph, end, context, kernels);
            results.push(advanced.unwrap().result);
        }
        results
    };
    looped(60, |carbon| carbon / 2, i64::MAX, opening, settle).0
}

fn passes(results: &[FlowsheetResult]) -> Vec<u32> {
    results.iter().map(|one| one.receipt.passes).collect()
}

#[test]
fn a_recycle_keeps_its_rate_when_the_next_interval_has_another_length() {
    // An hour, five minutes, two hours and two hours again, always at one mole a second.
    let seconds = [3_600, 300, 7_200, 7_200];
    let results = settled_one_after_the_other(3_600, &seconds.map(|s| (s, s)));
    assert_eq!(passes(&results), [1; 4]);
    for (result, feed) in results.iter().zip(seconds) {
        let back = &result.state.tears[&port("SWING", 1)];
        assert_eq!(*back, Fixture::new().stream(feed, -7 * feed));
        assert_eq!(result.receipt.energy.residual_j, 0);
    }
}

#[test]
fn a_recycle_too_small_for_the_next_interval_starts_from_nothing() {
    // 300 moles an hour are none in a second, and then the guess has no energy either.
    let results = settled_one_after_the_other(300, &[(3_600, 300), (1, 300), (1, 300)]);
    let passes = passes(&results);
    println!("{passes:?} passes");
    assert_eq!((passes[0], passes[2]), (1, 1));
    assert!(passes[1] > 5);
    assert!(results.iter().all(|one| one.receipt.energy.residual_j == 0));
}

#[test]
fn a_circle_without_an_answer_stays_unsettled() {
    // An odd guess is followed by an even one and an even one by an odd one, so none repeats itself.
    let never = |carbon: i64| 600 + (carbon + 1) % 2;
    let (result, _) = run_for(300, never, i64::MAX, 0, Some(9));
    assert_eq!(result.unwrap_err().refusal_code(), Some(107));
}
