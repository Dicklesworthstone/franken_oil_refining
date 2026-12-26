//! A pass that brings a unit the same inlets leaves the unit alone, and the answer is that of a run that evaluates everything.

use super::stepping_back::{halving, swinging};
use super::*;
use forl_flowsheet::FlowsheetResult;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// How much warmer, in joules, a unit hands on what it gets when it was asked so often before.
type Memory = fn(u32) -> Result<i64, String>;

const NO_MEMORY: Memory = |_| Ok(0);

/// Counts how often it is asked.
fn counted<'a>(
    f: &Fixture,
    name: &str,
    times: &'a AtomicU32,
    memory: Memory,
) -> impl UnitKernel<Error = String> + use<'a> {
    FnKernel::new(
        f.spec(name, 1, 1, 0),
        move |_: &ComponentLayout, inputs: &[ProcessStream], _: &[ProcessHoldup]| {
            let heat = memory(times.fetch_add(1, Relaxed))?;
            let mut warmer = inputs[0].clone();
            warmer.enthalpy = warmer.enthalpy.add_heat(heat).unwrap();
            let mut output = KernelOutput::transfer(vec![warmer]);
            output.heat_into_unit_j = heat;
            Ok(output)
        },
    )
    .unwrap()
}

/// A unit ahead of the recycle, one inside it and one behind it, and how often each was asked.
fn run(
    limit: i64,
    opening: i64,
    retreats: u32,
    memory: Memory,
) -> (Result<FlowsheetResult, RunError<String>>, [u32; 3], u64) {
    let f = Fixture::new();
    let times = [const { AtomicU32::new(0) }; 3];
    let ahead = counted(&f, "ahead", &times[0], memory);
    let inside = counted(&f, "inside", &times[1], NO_MEMORY);
    let behind = counted(&f, "behind", &times[2], NO_MEMORY);
    let mixer = MapError::new(Mixer::new(f.card("mixer"), 2).unwrap(), |error| {
        format!("{error:?}")
    });
    let unit = swinging(&f, limit, halving);
    let link = |from, outlet, to, inlet, tear| Link {
        outlet: port(from, outlet),
        inlet: port(to, inlet),
        tear,
    };
    let graph = f
        .graph(
            vec![
                node("AHEAD", &ahead),
                node("MIX", &mixer),
                node("INSIDE", &inside),
                node("SWING", &unit),
                node("BEHIND", &behind),
            ],
            vec![
                link("AHEAD", 0, "MIX", 0, false),
                link("MIX", 0, "INSIDE", 0, false),
                link("INSIDE", 0, "SWING", 0, false),
                link("SWING", 1, "MIX", 1, true),
                link("SWING", 0, "BEHIND", 0, false),
            ],
            vec![port("AHEAD", 0)],
            vec![port("BEHIND", 0)],
        )
        .unwrap();
    let kernels: BTreeMap<_, &dyn UnitKernel<Error = String>> = BTreeMap::from([
        (id("AHEAD"), &ahead as _),
        (id("MIX"), &mixer as _),
        (id("INSIDE"), &inside as _),
        (id("SWING"), &unit as _),
        (id("BEHIND"), &behind as _),
    ]);
    let feeds = BTreeMap::from([(port("AHEAD", 0), f.stream(1_000, -7_000))]);
    let state = FlowsheetState {
        tears: BTreeMap::from([(port("SWING", 1), f.stream(opening, -7 * opening))]),
        ..Default::default()
    };
    let mut meter = Meter(10_000);
    let context = StepContext {
        step: SimTimeNs(0),
        layout: &f.layout,
        weights: &f.weights,
        feeds: &feeds,
        max_passes: 60,
        meter: &mut meter,
        energy_budget: PlantEnergyBudget {
            max_abs_residual_j: 0,
            max_cumulative_abs_residual_j: 0,
        },
    };
    let end = SimTimeNs(3_600_000_000_000);
    let result = graph.run_interval_stepping_back(end, context, &state, &kernels, retreats);
    let asked = times.each_ref().map(|times| times.load(Relaxed));
    (result, asked, 10_000 - meter.0)
}

#[test]
fn only_units_whose_inlets_change_are_worked_out_again() {
    let (result, [ahead, inside, behind], work) = run(i64::MAX, 0, 0, NO_MEMORY);
    let result = result.unwrap();
    let passes = result.receipt.passes;
    assert!(passes > 5, "{passes}");
    // The unit ahead is asked once, and once more when the recycle has settled.
    assert_eq!((ahead, inside, behind), (2, passes, passes));
    // A budget counts the passes, not what was left to do in them.
    assert_eq!(work, 5 * u64::from(passes));
}

#[test]
fn the_answer_is_that_of_a_run_that_evaluates_everything() {
    let (circled, ..) = run(i64::MAX, 0, 0, NO_MEMORY);
    let circled = circled.unwrap();
    let MaterialAmount::Attributed { bulk_umol, .. } =
        circled.state.tears[&port("SWING", 1)].inventory.rows()[&ComponentIx(0)]
    else {
        panic!("the recycle is oil")
    };
    // From the answer one pass is enough, and in it every unit is asked.
    let (fresh, asked, _) = run(i64::MAX, bulk_umol[0], 0, NO_MEMORY);
    let fresh = fresh.unwrap();
    assert_eq!((fresh.receipt.passes, asked), (1, [1, 1, 1]));
    assert_eq!(circled.units, fresh.units);
    assert_eq!(circled.products, fresh.products);
    assert_eq!(circled.state, fresh.state);
    assert_eq!(circled.receipt.units, fresh.receipt.units);
    assert_eq!(circled.receipt.energy.digest, fresh.receipt.energy.digest);
}

#[test]
fn a_refused_guess_does_not_ask_the_unit_ahead_again() {
    let (free, ..) = run(i64::MAX, 0, 0, NO_MEMORY);
    let (bounded, [ahead, ..], _) = run(1_700, 0, 1, NO_MEMORY);
    let (free, bounded) = (free.unwrap(), bounded.unwrap());
    assert_eq!((bounded.receipt.retreats, ahead), (1, 2));
    assert_eq!(bounded.products, free.products);
    assert_eq!(bounded.state, free.state);
}

#[test]
fn a_kernel_with_a_memory_is_found_out() {
    // One answers otherwise when it is asked again, and one refuses.
    let warms_up: Memory = |before| Ok(i64::from(before));
    let refuses: Memory = |before| match before {
        0 => Ok(0),
        _ => Err("not again".into()),
    };
    for memory in [warms_up, refuses] {
        let (result, [ahead, ..], _) = run(i64::MAX, 0, 0, memory);
        assert_eq!(ahead, 2);
        match result.unwrap_err() {
            RunError::KernelPinMismatch(unit) => assert_eq!(unit, id("AHEAD")),
            other => panic!("{other:?}"),
        }
    }
}
