//! Withdraw hydrogen, wash water and steam from finite opening stocks.
//!
//! Run one synthetic hour with the campaign's critical wash screen. Start
//! with a hydrogen-conserving draw, then a water-conserving draw, then a
//! compromise. Only the first feasible draw reaches the plant ledger.
//! Unused material leaves the boundary splitters with its own enthalpy.
//!
//! numbers: invented

#[allow(dead_code)]
#[path = "hydroprocessing_campaign.rs"]
pub mod campaign;

use campaign::train::{H2, Settings, WATER, id, port, species_nmol, with_prepared};
use campaign::{ExampleError, HOUR_NS, LIMITS, Meter, WABTS_K};
use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::hydroprocessing::supplies::{
    SupplyChoice, SupplyError, SupplyStep, SupplyValve,
};
use forl_flowsheet::hydroprocessing::{HydroprocessingCampaign, TrialOutcome};
use forl_flowsheet::network::{
    Digest32, EnergyCard, EnthalpyReferenceId, FlowEnthalpyPort, ProcessStream, SimDurationNs,
    UnitCardId, UnitCardRef,
};
use forl_flowsheet::{Port, StepContext};
use std::collections::BTreeMap;

pub fn opening() -> BTreeMap<Port, ProcessStream> {
    with_prepared(Settings::default(), |_, _, _, feeds, _, _| feeds.clone()).unwrap()
}

pub fn valves(reference: EnthalpyReferenceId) -> [SupplyValve; 3] {
    [
        ("HDS", "H2V", "hydrogen"),
        ("WASH", "WATERV", "water"),
        ("SWS", "STEAMV", "steam"),
    ]
    .map(|(target, unit, name)| {
        let card = format!("card:splitter:l0:{name}@0.1.0");
        SupplyValve {
            unit: id(unit),
            inlet: port(target, 1),
            card: EnergyCard::new(
                UnitCardRef {
                    id: UnitCardId::parse(&card).unwrap(),
                    digest: Digest32::of("forl.hydroprocessing.card", card.as_bytes()),
                },
                reference,
                0,
            )
            .unwrap(),
        }
    })
}

/// Each pair gives relative weights [sent, reserved] for one supply.
/// Opening stocks in valve order are 2.5 mol H2, 30 mol water and 4.5 mol steam.
pub fn menu() -> [SupplyChoice; 3] {
    [
        SupplyChoice {
            shares: vec![[16, 9], [1, 0], [1, 0]],
        },
        SupplyChoice {
            shares: vec![[1, 0], [1, 1], [1, 0]],
        },
        SupplyChoice {
            shares: vec![[24, 1], [9, 1], [9, 1]],
        },
    ]
}

pub fn dispatch(
    plant: &mut HydroprocessingCampaign,
    stock: &BTreeMap<Port, ProcessStream>,
    choices: &[SupplyChoice],
    meter: &mut Meter,
) -> Result<SupplyStep, SupplyError<ExampleError>> {
    let step = plant.sequence().end();
    let end = step.checked_add(SimDurationNs(HOUR_NS)).unwrap();
    let valves = valves(plant.sequence().reference());
    with_prepared(
        Settings::default(),
        |_, layout, weights, _, kernels, template| {
            plant.dispatch_supplies(
                end,
                StepContext {
                    step,
                    layout,
                    weights,
                    feeds: stock,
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
                &WABTS_K,
                LIMITS,
                &valves,
                choices,
            )
        },
    )
    .unwrap()
}

fn main() -> Result<(), String> {
    let mut plant = campaign::start_with_wash(true);
    let stock = opening();
    let choices = menu();
    let budget = choices.len() as u64 * (3 + campaign::FULL_BUDGET);
    let mut meter = Meter(budget);
    let result = dispatch(&mut plant, &stock, &choices, &mut meter)
        .map_err(|e| format!("dispatch failed {e:?}"))?;
    println!("lane=synthetic gate_eligible=false");
    for (index, trials) in result.rejected.iter().enumerate() {
        let wash = trials
            .iter()
            .filter(|t| matches!(&t.outcome, TrialOutcome::CriticalWash(_)))
            .count();
        let quality = trials
            .iter()
            .filter(|t| matches!(&t.outcome, TrialOutcome::Quality { .. }))
            .count();
        println!(
            "rejected={index} trials={} oil_failures={quality} wash_failures={wash}",
            trials.len()
        );
    }
    println!(
        "selected={} wabt_k={} work_used={} accepted_hours={}",
        result.selected,
        result.step.wabt_k,
        budget - meter.0,
        plant.sequence().steps()
    );
    println!("supply,opening_nmol,sent_nmol,reserve_nmol,sent_j,reserve_j,split_residual_j");
    let reference = plant.sequence().reference();
    for (delivery, name) in result.deliveries.iter().zip(["hydrogen", "wash", "steam"]) {
        let component = if name == "hydrogen" { H2 } else { WATER };
        println!(
            "{name},{},{},{},{},{},{}",
            species_nmol(&stock[&delivery.inlet], component),
            species_nmol(&delivery.sent, component),
            species_nmol(&delivery.reserve, component),
            delivery.sent.flow_enthalpy_on(reference).unwrap(),
            delivery.reserve.flow_enthalpy_on(reference).unwrap(),
            delivery.audit.energy().residual_j
        );
    }
    Ok(())
}
