//! Two hours of synthetic dispatch from oil charge through the final stack.
//!
//! Each hour offers a fresh, finite charge of steam and air. Compare no steam,
//! no air and full steam with half the available air. The same oil, wash and
//! hydrogen feed each alternative. Only accepted stack emissions accumulate.
//! The accelerated catalyst aging and all operating limits are illustrative.
//!
//! numbers: invented
#[allow(dead_code)]
#[path = "hydroprocessing_sulfur.rs"]
pub mod train;

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_emissions::{EmissionWindow, Pollutant};
use forl_flowsheet::hydroprocessing::supplies::{
    SupplyChoice, SupplyError, SupplyStep, SupplyValve,
};
use forl_flowsheet::hydroprocessing::{
    HydroprocessingCampaign, ProductLimits, StackLimits, StrippedWaterLimits, TrialOutcome,
};
use forl_flowsheet::network::{
    Digest32, EnergyCard, SimDurationNs, SimTimeNs, UnitCardId, UnitCardRef,
};
use forl_flowsheet::{FlowsheetState, StepContext};
use forl_unitops::hydrotreater::catalyst::CatalystLaw;
use forl_unitops::hydrotreater::effluent::{EffluentWindow, WindowLimit};
use forl_unitops::sws::SwsSpecies;
use train::{
    ExampleError, H2, H2S, Meter, NH3, O2, SULFUR, Settings, WATER, id, port, species_nmol,
    with_prepared,
};

pub const HOUR_NS: i64 = 3_600_000_000_000;
pub const WABTS_K: [f64; 3] = [590.0, 600.0, 605.0];
pub const OIL_LIMITS: ProductLimits = ProductLimits {
    sulfur_ppbw: 12_300_000,
    nitrogen_ppbw: 700_000,
};
pub const WATER_LIMITS: StrippedWaterLimits = StrippedWaterLimits {
    ammonia_ppbw: 50_000,
    hydrogen_sulfide_ppbw: 25_000,
};
// Maximum absolute releases per hour. The synthetic weights are in fg/nmol.
pub const STACK_LIMITS: StackLimits = StackLimits {
    ammonia_fg: 4_000 * 17_000_000,
    hydrogen_sulfide_fg: 2_000 * 34_000_000,
    sulfur_dioxide_fg: 50_000_000 * 64_000_000,
};

pub fn start(water: StrippedWaterLimits, stack: StackLimits) -> HydroprocessingCampaign {
    let catalyst = CatalystLaw {
        fresh_activity: 1.0,
        minimum_activity: 0.55,
        reference_wabt_k: 600.0,
        deactivation_per_hour: 0.1,
        deactivation_temperature_k: 4_000.0,
        maximum_wabt_k: 650.0,
    }
    .start()
    .unwrap();
    with_prepared(Settings::default(), |graph, layout, weights, _, _, _| {
        let wash = EffluentWindow::new(
            layout,
            SwsSpecies {
                water: WATER,
                ammonia: NH3,
                hydrogen_sulfide: H2S,
            },
            [H2, H2S, NH3],
            WindowLimit {
                numerator: 1,
                denominator: 2,
                critical: true,
            },
            Some(WindowLimit {
                numerator: 1,
                denominator: 100,
                critical: true,
            }),
        )
        .unwrap();
        HydroprocessingCampaign::new(
            graph,
            id("HDS"),
            port("SEP", 0),
            catalyst,
            layout,
            weights,
            SimTimeNs(0),
            SimDurationNs(HOUR_NS),
            FlowsheetState::default(),
            0,
        )
        .unwrap()
        .with_effluent_window(id("WASH"), wash)
        .unwrap()
        .with_stripped_water_limits(port("SWS", 0), layout, water)
        .unwrap()
        .with_stack_limits(port("INCINERATOR", 0), layout, stack)
        .unwrap()
    })
    .unwrap()
}

pub fn menu() -> [SupplyChoice; 3] {
    [
        SupplyChoice {
            shares: vec![[0, 1], [1, 0]],
        },
        SupplyChoice {
            shares: vec![[1, 0], [0, 1]],
        },
        SupplyChoice {
            shares: vec![[1, 0], [1, 1]],
        },
    ]
}

pub fn dispatch(
    plant: &mut HydroprocessingCampaign,
    choices: &[SupplyChoice],
    temperatures: &[f64],
    meter: &mut Meter,
) -> Result<SupplyStep, SupplyError<ExampleError>> {
    let step = plant.sequence().end();
    let end = step.checked_add(SimDurationNs(HOUR_NS)).unwrap();
    let valves = [("SWS", "STEAMV", "steam"), ("AIR", "AIRV", "air")].map(|(unit, valve, name)| {
        let card = format!("card:splitter:l0:{name}@0.1.0");
        SupplyValve {
            inlet: port(unit, 1),
            unit: id(valve),
            card: EnergyCard::new(
                UnitCardRef {
                    id: UnitCardId::parse(&card).unwrap(),
                    digest: Digest32::of("forl.hydroprocessing.card", card.as_bytes()),
                },
                plant.sequence().reference(),
                0,
            )
            .unwrap(),
        }
    });
    with_prepared(
        Settings::default(),
        |_, layout, weights, feeds, kernels, template| {
            plant.dispatch_supplies(
                end,
                StepContext {
                    step,
                    layout,
                    weights,
                    feeds,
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
                temperatures,
                OIL_LIMITS,
                &valves,
                choices,
            )
        },
    )
    .unwrap()
}

fn main() -> Result<(), String> {
    let mut plant = start(WATER_LIMITS, STACK_LIMITS);
    let mut observations = Vec::new();
    let choices = menu();
    println!("lane=synthetic gate_eligible=false");
    println!(
        "hour,wabt_k,steam_nmol,oxygen_nmol,reserve_oxygen_nmol,sulfur_nmol,water_nh3_ppbw,water_h2s_ppbw,stack_nh3_fg,stack_h2s_fg,stack_so2_fg"
    );
    for hour in 1..=2 {
        let mut meter = Meter(choices.len() as u64 * (2 + 11 * WABTS_K.len() as u64));
        let result = dispatch(&mut plant, &choices, &WABTS_K, &mut meter)
            .map_err(|e| format!("hour {hour} dispatch failed {e:?}"))?;
        for (index, row) in result.rejected.iter().enumerate() {
            for trial in row {
                let cause = match &trial.outcome {
                    TrialOutcome::StrippedWater(_) => "stripped_water",
                    TrialOutcome::NoStrippedWater => "no_stripped_water",
                    TrialOutcome::Stack(_) => "stack",
                    TrialOutcome::CriticalWash(_) => "wash",
                    TrialOutcome::Quality { .. } => "oil",
                    TrialOutcome::Capacity { .. } => "capacity",
                    TrialOutcome::Catalyst(_) => "catalyst",
                };
                eprintln!(
                    "hour={hour} rejected_draw={index} wabt_k={} cause={cause}",
                    trial.wabt_k
                );
            }
        }
        let accepted = &result.step.accepted.result;
        observations
            .push(train::emissions(accepted).map_err(|e| format!("stack projection {e:?}"))?);
        let water = result.step.water.unwrap();
        let stack = result.step.stack.unwrap();
        let ppbw = |fg: i128| 1e9 * fg as f64 / water.solution_fg as f64;
        let air = &result.deliveries[1];
        println!(
            "{hour},{},{},{},{},{},{:.2},{:.2},{},{},{}",
            result.step.wabt_k,
            species_nmol(&result.deliveries[0].sent, WATER),
            species_nmol(&air.sent, O2),
            species_nmol(&air.reserve, O2),
            species_nmol(&accepted.products[&port("CLAUS", 1)], SULFUR),
            ppbw(water.ammonia_fg),
            ppbw(water.hydrogen_sulfide_fg),
            stack.ammonia_fg,
            stack.hydrogen_sulfide_fg,
            stack.sulfur_dioxide_fg
        );
    }
    let window = EmissionWindow::integrate(SimTimeNs(0), plant.sequence().end(), &observations)
        .map_err(|e| format!("emission window {e:?}"))?;
    for pollutant in [Pollutant::So2, Pollutant::H2s] {
        let mass = window.total().pollutant(pollutant).unwrap().mass_fg();
        eprintln!(
            "hours={} cumulative_{}_fg={mass}",
            window.steps(),
            pollutant.as_str()
        );
    }
    Ok(())
}
