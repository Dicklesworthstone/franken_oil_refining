//! Plan consecutive fixed charges over one finite parcel of each supply.
//!
//! A locally feasible draw may strand a later charge as the catalyst ages.
//! Search the supplied operating alternatives in order, restoring the exact
//! parent inventory and physical checkpoint on backtracking. Only one active
//! path is retained. The work meter is common to every explored path.

use super::supplies::{Delivery, SupplyChoice, SupplyError, SupplyValve};
use super::{CampaignError, CampaignStep, HydroprocessingCampaign, ProductLimits, Trial};
use crate::network::hydrotreater::{HydrotreaterKernel, HydrotreaterKernelError};
use crate::network::{ProcessStream, UnitId, UnitKernel};
use crate::{AdvanceError, Port, SequenceError, StepContext};
use forl_unitops::hydrotreater::catalyst::CatalystError;
use std::collections::BTreeMap;

/// A complete decision for one charge. Weights are relative to reserves at
/// the *start of that charge*, not the original amount offered for the horizon.
#[derive(Clone, Debug, PartialEq)]
pub struct ShiftOption {
    pub draw: SupplyChoice,
    pub wabt_k: f64,
}

#[derive(Debug)]
pub struct ScheduledShift {
    /// Zero-based position in this shift's input menu.
    pub selected: usize,
    pub step: CampaignStep,
    pub deliveries: Vec<Delivery>,
}

#[derive(Debug)]
pub struct SupplySchedule {
    pub shifts: Vec<ScheduledShift>,
    /// Includes unsuccessful decisions and abandoned feasible prefixes.
    pub attempts: u64,
}

#[derive(Debug)]
pub enum ScheduleError<E> {
    InvalidMenu,
    AttemptOverflow,
    Dispatch(SupplyError<E>),
    /// All listed paths were exhausted, without publishing even a partial run.
    NoFeasible {
        attempts: u64,
        longest_prefix: usize,
        last_failure: Vec<Trial>,
    },
}

struct Checkpoint {
    plant: HydroprocessingCampaign,
    feeds: BTreeMap<Port, ProcessStream>,
    next: usize,
}

impl HydroprocessingCampaign {
    /// Commit the first full-length feasible schedule in lexicographic menu
    /// order. This is discrete feasibility search, without a price objective.
    ///
    /// Each non-valved feed (including the characterized oil charge) is a
    /// fixed external delivery repeated once per shift. Each valved feed is
    /// instead supplied **once** for the horizon. Subsequent withdrawals use
    /// only its preceding reserve, including impurities and signed enthalpy.
    /// Unsupplied thermal losses, compression and storage dynamics are excluded.
    ///
    /// Worst-case work is exponential in the number of shifts. Search uses an
    /// explicit stack, with at least one metered splitter per attempted option.
    /// Only physical infeasibility allows backtracking. Stops, audit failures
    /// and unsupported inputs abort the whole plan without mutating the plant.
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch_schedule<E>(
        &mut self,
        context: StepContext<'_>,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
        template: &HydrotreaterKernel<'_>,
        map_error: fn(HydrotreaterKernelError) -> E,
        kernel_code: fn(&E) -> Option<u16>,
        limits: ProductLimits,
        valves: &[SupplyValve],
        menus: &[Vec<ShiftOption>],
    ) -> Result<SupplySchedule, ScheduleError<E>> {
        use ScheduleError::*;
        if menus.is_empty()
            || valves.is_empty()
            || menus.iter().any(|menu| {
                menu.is_empty()
                    || menu.iter().any(|option| {
                        !option.wabt_k.is_finite()
                            || option.wabt_k <= 0.0
                            || !option.draw.valid_for(valves)
                    })
            })
        {
            return Err(InvalidMenu);
        }
        if context.step != self.sequence.end() {
            let error = SequenceError::DiscontinuousInterval {
                expected: self.sequence.end(),
                start: context.step,
            };
            return Err(Dispatch(SupplyError::Campaign(CampaignError::Advance(
                AdvanceError::Sequence(error),
            ))));
        }
        let mut path = vec![Checkpoint {
            plant: self.clone(),
            feeds: context.feeds.clone(),
            next: 0,
        }];
        let mut shifts = Vec::new();
        let mut attempts = 0u64;
        let mut longest_prefix = 0;
        let mut last_failure = Vec::new();
        while let Some(parent) = path.last_mut() {
            let depth = shifts.len();
            let selected = parent.next;
            let Some(option) = menus[depth].get(selected) else {
                path.pop();
                shifts.pop();
                continue;
            };
            parent.next += 1;
            attempts = attempts.checked_add(1).ok_or(AttemptOverflow)?;
            let mut plant = parent.plant.clone();
            let step = plant.sequence.end();
            let end = step.checked_add(plant.charge_period).map_err(|error| {
                Dispatch(SupplyError::Campaign(CampaignError::Catalyst(
                    CatalystError::Time(error),
                )))
            })?;
            let dispatch = plant.dispatch_supplies(
                end,
                StepContext {
                    step,
                    layout: context.layout,
                    weights: context.weights,
                    feeds: &parent.feeds,
                    max_passes: context.max_passes,
                    meter: &mut *context.meter,
                    energy_budget: context.energy_budget,
                },
                kernels,
                template,
                map_error,
                kernel_code,
                &[option.wabt_k],
                limits,
                valves,
                std::slice::from_ref(&option.draw),
            );
            let admitted = match dispatch {
                Ok(admitted) => admitted,
                Err(SupplyError::NoFeasible(rows)) => {
                    last_failure = rows.into_iter().flatten().collect();
                    continue;
                }
                Err(error) => return Err(Dispatch(error)),
            };
            let mut feeds = parent.feeds.clone();
            for leg in &admitted.deliveries {
                feeds.insert(leg.inlet.clone(), leg.reserve.clone());
            }
            shifts.push(ScheduledShift {
                selected,
                step: admitted.step,
                deliveries: admitted.deliveries,
            });
            if shifts.len() == menus.len() {
                *self = plant;
                return Ok(SupplySchedule { shifts, attempts });
            }
            longest_prefix = longest_prefix.max(shifts.len());
            path.push(Checkpoint {
                plant,
                feeds,
                next: 0,
            });
        }
        Err(NoFeasible {
            attempts,
            longest_prefix,
            last_failure,
        })
    }
}
