//! Age a synthetic HDS catalyst under simultaneous product sulfur and nitrogen limits.
//!
//! Run with `aging`, `scarce`, `capacity` or `budget`. In the latter three
//! cases the second hour encounters a problem, then the operator retries that
//! same physical interval with normal supplies and a fresh work budget.
//!
//! The synthetic activity law is accelerated to show a cycle in hours. The
//! product limits exercise exact mass ratios on a high-sulfur test charge.
//! They are neither release specifications nor service-life predictions.
#[allow(dead_code)]
#[path = "hydroprocessing.rs"]
pub mod train;

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::hydroprocessing::{
    CampaignError, CampaignStep, HydroprocessingCampaign, ProductLimits,
};
use forl_flowsheet::network::{SimDurationNs, SimTimeNs, Stop, WorkMeter, WorkUnits};
use forl_flowsheet::{AdvanceError, FlowsheetState, StepContext};
use forl_unitops::hydrotreater::catalyst::{CatalystError, CatalystLaw};
pub use train::{ExampleError, id, oil_atoms};
use train::{Settings, port, with_prepared};

pub const HOUR_NS: i64 = 3_600_000_000_000;
pub const WABTS_K: [f64; 6] = [590.0, 600.0, 605.0, 610.0, 615.0, 620.0];
pub const LIMITS: ProductLimits = ProductLimits {
    sulfur_ppbw: 12_300_000,
    nitrogen_ppbw: 700_000,
};
pub const FULL_BUDGET: u64 = 6 * WABTS_K.len() as u64;

#[derive(Clone, Copy, Debug)]
pub struct Supplies {
    pub hydrogen_umol: i64,
    pub wash_umol: i64,
    pub steam_umol: i64,
}

impl Default for Supplies {
    fn default() -> Self {
        let s = Settings::default();
        Self { hydrogen_umol: s.hydrogen_umol, wash_umol: s.wash_umol, steam_umol: s.steam_umol }
    }
}

pub struct Meter(pub u64);

impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }

    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

pub fn start() -> HydroprocessingCampaign {
    let catalyst = CatalystLaw {
        fresh_activity: 1.0,
        minimum_activity: 0.55,
        reference_wabt_k: 600.0,
        deactivation_per_hour: 0.1,
        deactivation_temperature_k: 4_000.0,
        maximum_wabt_k: 650.0,
    }.start().unwrap();
    with_prepared(Settings::default(), |graph, layout, weights, _, _, _| {
        HydroprocessingCampaign::new(
            graph, id("HDS"), port("SEP", 0), catalyst, layout, weights,
            SimTimeNs(0), SimDurationNs(HOUR_NS), FlowsheetState::default(), 0,
        ).unwrap()
    }).unwrap()
}

/// Each candidate uses the full hour's physical feed and the projected
/// closing HDS activity. Only the selected candidate consumes that charge.
/// The pinned HDS template is fixed. Its temperature is a menu decision.
pub fn advance(
    campaign: &mut HydroprocessingCampaign,
    supplies: Supplies,
    meter: &mut Meter,
) -> Result<CampaignStep, CampaignError<ExampleError>> {
    advance_with_policy(campaign, supplies, meter, &WABTS_K, LIMITS)
}

pub fn advance_with_policy(
    campaign: &mut HydroprocessingCampaign,
    supplies: Supplies,
    meter: &mut Meter,
    menu: &[f64],
    limits: ProductLimits,
) -> Result<CampaignStep, CampaignError<ExampleError>> {
    let s = Settings {
        hydrogen_umol: supplies.hydrogen_umol,
        wash_umol: supplies.wash_umol,
        steam_umol: supplies.steam_umol,
        ..Settings::default()
    };
    let step = campaign.sequence().end();
    let end = step.checked_add(SimDurationNs(HOUR_NS))
        .map_err(|e| CampaignError::Catalyst(CatalystError::Time(e)))?;
    with_prepared(s, |_, layout, weights, feeds, kernels, template| {
        campaign.advance(
            end,
            StepContext {
                step, layout, weights, feeds, max_passes: 1, meter,
                energy_budget: PlantEnergyBudget {
                    max_abs_residual_j: 0, max_cumulative_abs_residual_j: 0,
                },
            },
            kernels, template, ExampleError::Hds, ExampleError::refusal_code,
            menu, limits,
        )
    }).map_err(|e| CampaignError::Advance(AdvanceError::Run(e)))?
}

fn display(campaign: &HydroprocessingCampaign, step: &CampaignStep) {
    // Report the actual post-HDN oil on this fixture's integer atomic weights.
    // The controller independently admits exact, unrounded element fractions.
    let [c, h, s, n, ..] = oil_atoms(&step.accepted.result);
    let mass = (12 * c + h + 32 * s + 14 * n) as f64;
    println!("{},{:.1},{:.6},{:.2},{:.2},{},{}",
        campaign.sequence().steps(), step.wabt_k, campaign.catalyst().activity(),
        32.0e6 * s as f64 / mass, 14.0e6 * n as f64 / mass, step.trials.len(),
        step.accepted.cumulative.energy.residual_j,
    );
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "aging".into());
    let mut supplies = Supplies::default();
    let mut budget = FULL_BUDGET;
    match mode.as_str() {
        "aging" => {}
        "scarce" => supplies.hydrogen_umol = 1_600_000,
        "capacity" => supplies.wash_umol = 31_000_000,
        "budget" => budget = 6,
        _ => return Err("expected aging, scarce, capacity or budget".into()),
    }
    if args.next().is_some() {
        return Err("expected one campaign mode".into());
    }
    println!("lane=synthetic gate_eligible=false");
    println!("hour,wabt_k,closing_activity,sulfur_ppmw,nitrogen_ppmw,trials,residual_j");
    let mut campaign = start();
    for hour in 1..=8 {
        if hour == 2 && mode != "aging" {
            let mut meter = Meter(budget);
            match advance(&mut campaign, supplies, &mut meter) {
                Err(CampaignError::NoFeasible(trials)) if mode != "budget" => {
                    eprintln!("hour={hour} retrying_after={trials:?}");
                }
                Err(CampaignError::Advance(AdvanceError::Run(
                    forl_flowsheet::RunError::Stopped(Stop::Budget),
                ))) if mode == "budget" => eprintln!("hour={hour} retrying_after=budget"),
                Err(e) => return Err(format!("unexpected refusal {e:?}")),
                Ok(_) => return Err("expected the disrupted hour to be rejected".into()),
            }
        }
        match advance(&mut campaign, Supplies::default(), &mut Meter(FULL_BUDGET)) {
            Ok(step) => display(&campaign, &step),
            Err(CampaignError::NoFeasible(trials)) => {
                eprintln!("last_accepted_hour={} rejected={trials:?}", campaign.sequence().steps());
                break;
            }
            Err(e) => return Err(format!("campaign failed {e:?}")),
        }
    }
    eprintln!("accepted_history={:?}", campaign.sequence().digest());
    Ok(())
}
