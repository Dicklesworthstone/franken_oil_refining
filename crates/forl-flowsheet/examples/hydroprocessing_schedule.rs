//! Two synthetic one-hour oil charges share a finite supply of hydrogen,
//! wash water and steam. The first preference satisfies hour one but leaves
//! too little H2 for HDN in hour two. Search can revisit the earlier draw.
//!
//! Run without arguments to plan both hours, or pass `greedy` to remove
//! the alternative first draw and see why the full schedule is rejected.
//! The water wash is diagnostic. Both product limits apply in every hour.
//! Unused stocks carry their actual enthalpy without storage heat losses.
//!
//! numbers: invented
#[allow(dead_code)]
#[path = "hydroprocessing_supplies.rs"]
pub mod supplies;

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::hydroprocessing::schedule::{ScheduleError, ShiftOption, SupplySchedule};
use forl_flowsheet::hydroprocessing::supplies::SupplyChoice;
use forl_flowsheet::hydroprocessing::{CampaignStep, HydroprocessingCampaign, TrialOutcome};
use forl_flowsheet::network::{
    Digest32, EnergyCard, Mixer, ProcessStream, UnitCardId, UnitCardRef, UnitKernel,
};
use forl_flowsheet::{Port, StepContext};
use std::collections::BTreeMap;
use supplies::campaign::train::{H2, Settings, WATER, species_nmol, with_prepared};
use supplies::campaign::{ExampleError, LIMITS, Meter, start_with_wash};

/// Combine two equal deliveries per supply before the first hour. The
/// characterized oil is one fixed charge repeated at each accepted hour.
pub fn opening() -> BTreeMap<Port, ProcessStream> {
    with_prepared(Settings::default(), |graph, layout, _, feeds, _, _| {
        let mut stocks = feeds.clone();
        let name = "card:header:l0:shift-opening@0.1.0";
        let source = EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(name).unwrap(),
                digest: Digest32::of("forl.hydroprocessing.card", name.as_bytes()),
            },
            graph.reference(),
            0,
        )
        .unwrap();
        let mixer = Mixer::new(source, 2).unwrap();
        for valve in supplies::valves(graph.reference()) {
            let stream = &feeds[&valve.inlet];
            let inputs = [stream.clone(), stream.clone()];
            let mut combined = mixer.evaluate(layout, &inputs, &[]).unwrap();
            stocks.insert(valve.inlet, combined.outlets.remove(0));
        }
        stocks
    })
    .unwrap()
}

pub fn menus() -> [Vec<ShiftOption>; 2] {
    // [sent, reserved] weights refer to the stock still present at this
    // boundary. The final draw takes whatever is left, including any carries.
    let draw = |wabt_k, shares| ShiftOption {
        wabt_k,
        draw: SupplyChoice { shares },
    };
    [
        vec![
            draw(600.0, vec![[17, 8], [1, 1], [1, 1]]),
            draw(600.0, vec![[1, 1], [1, 1], [1, 1]]),
        ],
        vec![draw(605.0, vec![[1, 0], [1, 0], [1, 0]])],
    ]
}

pub fn dispatch(
    plant: &mut HydroprocessingCampaign,
    stocks: &BTreeMap<Port, ProcessStream>,
    choices: &[Vec<ShiftOption>],
    meter: &mut Meter,
) -> Result<SupplySchedule, ScheduleError<ExampleError>> {
    let valves = supplies::valves(plant.sequence().reference());
    let step = plant.sequence().end();
    with_prepared(
        Settings::default(),
        |_, layout, weights, _, kernels, template| {
            plant.dispatch_schedule(
                StepContext {
                    step,
                    layout,
                    weights,
                    feeds: stocks,
                    max_passes: 1,
                    meter,
                    energy_budget: PlantEnergyBudget {
                        max_abs_residual_j: 0,
                        max_cumulative_abs_residual_j: 0,
                    },
                },
                kernels,
                template,
                ExampleError::Hds,
                ExampleError::refusal_code,
                LIMITS,
                &valves,
                choices,
            )
        },
    )
    .unwrap()
}

/// The nitrogen left in the oil of an accepted hour. Its last trial is the one that met the limits.
fn nitrogen_ppmw(step: &CampaignStep) -> f64 {
    match step.trials.last().map(|trial| &trial.outcome) {
        Some(TrialOutcome::Quality { sample, .. }) => {
            1e6 * sample.nitrogen_fg as f64 / sample.oil_fg as f64
        }
        other => unreachable!("an accepted hour ends with its sample, not with {other:?}"),
    }
}

fn main() -> Result<(), String> {
    let mut choices = menus();
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        None => {}
        Some("greedy") if args.next().is_none() => choices[0].truncate(1),
        _ => return Err("expected no arguments or greedy".into()),
    }
    let mut plant = start_with_wash(false);
    let stocks = opening();
    let budget = 36;
    let mut meter = Meter(budget);
    println!("lane=synthetic gate_eligible=false opening_mol_H2=5 wash=60 steam=9");
    let plan = match dispatch(&mut plant, &stocks, &choices, &mut meter) {
        Ok(plan) => plan,
        Err(ScheduleError::NoFeasible {
            attempts,
            longest_prefix,
            last_failure,
        }) => {
            println!(
                "no_feasible_schedule attempts={attempts} longest_prefix={longest_prefix} accepted_hours={}",
                plant.sequence().steps()
            );
            println!("last_failure={last_failure:?}");
            let alone = dispatch(
                &mut start_with_wash(false),
                &stocks,
                &choices[..1],
                &mut Meter(budget),
            )
            .map_err(|error| format!("the first hour alone failed {error:?}"))?;
            let shift = &alone.shifts[0];
            println!(
                "first_hour_alone sent_H2_nmol={} nitrogen_ppmw={:.2}",
                species_nmol(&shift.deliveries[0].sent, H2),
                nitrogen_ppmw(&shift.step)
            );
            return Ok(());
        }
        Err(error) => return Err(format!("scheduling failed {error:?}")),
    };
    println!(
        "attempts={} accepted_hours={} work_used={}",
        plan.attempts,
        plant.sequence().steps(),
        budget - meter.0
    );
    println!(
        "hour,choice_index,wabt_K,activity,nitrogen_ppmw,supply,sent_nmol,reserved_nmol,split_residual_J"
    );
    for (index, shift) in plan.shifts.iter().enumerate() {
        for (delivery, (name, ix)) in
            shift
                .deliveries
                .iter()
                .zip([("H2", H2), ("wash", WATER), ("steam", WATER)])
        {
            println!(
                "{},{},{:.1},{:.6},{:.2},{name},{},{},{}",
                index + 1,
                shift.selected,
                shift.step.wabt_k,
                shift.step.closing.activity(),
                nitrogen_ppmw(&shift.step),
                species_nmol(&delivery.sent, ix),
                species_nmol(&delivery.reserve, ix),
                delivery.audit.energy().residual_j
            );
        }
    }
    eprintln!(
        "plant_residual_j={} history={:?}",
        plant.sequence().totals().energy.residual_j,
        plant.sequence().digest()
    );
    Ok(())
}
