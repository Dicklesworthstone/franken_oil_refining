//! Joint finite-supply and severity dispatch for a hydroprocessing campaign.
//!
//! Each choice is a complete set of nonselective withdrawals, one per supplied
//! boundary stream. Each splitter is separately audited. Only the sent streams
//! enter the process ledger. The caller receives the unused material and its
//! exact remaining flow enthalpy for routing or subsequent storage settlement.
//! No price, pressure change, separation, or free replacement supply is implied.

use super::{CampaignError, CampaignStep, HydroprocessingCampaign, ProductLimits, Trial};
use crate::network::hydrotreater::{HydrotreaterKernel, HydrotreaterKernelError};
use crate::network::{
    ApportionmentReceipt, EnergyCard, ExactSplitter, NetworkKernelError, ProcessStream, SimTimeNs,
    Stop, UnitId, UnitKernel, WorkUnits,
};
use crate::{Port, StepContext, audit};
use forl_balance::unit_step::{UnitStepError, UnitStepReceipt};
use std::collections::{BTreeMap, BTreeSet};

/// Identifies the boundary splitter and its destination in the process graph.
#[derive(Clone, Debug)]
pub struct SupplyValve {
    pub unit: UnitId,
    pub inlet: Port,
    pub card: EnergyCard,
}

/// Positional weights [sent, reserved] in valve order. Nonselective splitting
/// preserves actual impurities and uses each material account's native grain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupplyChoice {
    pub shares: Vec<[u64; 2]>,
}

impl SupplyChoice {
    pub(super) fn valid_for(&self, valves: &[SupplyValve]) -> bool {
        self.shares.len() == valves.len()
            && self.shares.iter().all(
                |[send, reserve]| matches!(send.checked_add(*reserve), Some(total) if total > 0),
            )
    }
}

#[derive(Debug)]
pub struct Delivery {
    pub inlet: Port,
    pub sent: ProcessStream,
    pub reserve: ProcessStream,
    pub audit: UnitStepReceipt,
    pub apportionment: Vec<ApportionmentReceipt>,
}

#[derive(Debug)]
pub struct SupplyStep {
    /// Zero-based position in the caller's preference order.
    pub selected: usize,
    /// All severity trials of each earlier, physically unsuccessful choice.
    pub rejected: Vec<Vec<Trial>>,
    pub step: CampaignStep,
    pub deliveries: Vec<Delivery>,
}

#[derive(Debug)]
pub enum SupplyError<E> {
    InvalidMenu,
    Stopped(Stop),
    Split {
        unit: UnitId,
        error: NetworkKernelError,
    },
    Audit {
        unit: UnitId,
        error: UnitStepError,
    },
    Campaign(CampaignError<E>),
    NoFeasible(Vec<Vec<Trial>>),
}

impl HydroprocessingCampaign {
    /// Try the supplied draws in preference order, choosing the lowest
    /// qualifying severity within each. A rejection never debits a later
    /// trial's supply. A hard audit failure, cancellation or budget stop
    /// aborts the search; only physical infeasibility advances to another draw.
    ///
    /// Each designated feed in context is the full amount offered for the
    /// current interval. Other feeds are fixed, including the characterized
    /// reactor oil. Total work spans all splitters and plant trials.
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch_supplies<E>(
        &mut self,
        end: SimTimeNs,
        context: StepContext<'_>,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
        template: &HydrotreaterKernel<'_>,
        map_error: fn(HydrotreaterKernelError) -> E,
        kernel_code: fn(&E) -> Option<u16>,
        wabts_k: &[f64],
        limits: ProductLimits,
        valves: &[SupplyValve],
        choices: &[SupplyChoice],
    ) -> Result<SupplyStep, SupplyError<E>> {
        use SupplyError::*;
        let mut ids = BTreeSet::new();
        let mut ports = BTreeSet::new();
        if valves.is_empty() || choices.is_empty() {
            return Err(InvalidMenu);
        }
        for valve in valves {
            if !ids.insert(&valve.unit)
                || !ports.insert(&valve.inlet)
                || valve.unit == self.graph.site
                || self.graph.units().contains_key(&valve.unit)
                || (valve.inlet.unit == self.reactor && valve.inlet.index == 0)
                || !self.graph.feed_ports().contains(&valve.inlet)
                || !context.feeds.contains_key(&valve.inlet)
                || valve.card.reference() != self.sequence.reference()
            {
                return Err(InvalidMenu);
            }
        }
        if choices.iter().any(|choice| !choice.valid_for(valves)) {
            return Err(InvalidMenu);
        }

        let mut rejected = Vec::new();
        for (selected, choice) in choices.iter().enumerate() {
            let mut feeds = context.feeds.clone();
            let mut deliveries = Vec::with_capacity(valves.len());
            for (valve, shares) in valves.iter().zip(&choice.shares) {
                context.meter.charge(WorkUnits(1)).map_err(Stopped)?;
                let split_error = |error| Split {
                    unit: valve.unit.clone(),
                    error,
                };
                let splitter =
                    ExactSplitter::new(valve.card.clone(), shares.to_vec()).map_err(split_error)?;
                let inputs = std::slice::from_ref(&context.feeds[&valve.inlet]);
                let output = splitter
                    .evaluate(context.layout, inputs, &[])
                    .map_err(split_error)?;
                let audit = audit::audit(
                    &valve.unit,
                    context.step,
                    context.layout,
                    context.weights,
                    &splitter,
                    inputs,
                    &[],
                    &output,
                )
                .map_err(|error| Audit {
                    unit: valve.unit.clone(),
                    error,
                })?;
                let [sent, reserve]: [ProcessStream; 2] =
                    output.outlets.try_into().map_err(|_| InvalidMenu)?;
                feeds.insert(valve.inlet.clone(), sent.clone());
                deliveries.push(Delivery {
                    inlet: valve.inlet.clone(),
                    sent,
                    reserve,
                    audit,
                    apportionment: output.apportionment_receipts,
                });
            }
            let trial = self.advance(
                end,
                StepContext {
                    step: context.step,
                    layout: context.layout,
                    weights: context.weights,
                    feeds: &feeds,
                    max_passes: context.max_passes,
                    meter: &mut *context.meter,
                    energy_budget: context.energy_budget,
                },
                kernels,
                template,
                map_error,
                kernel_code,
                wabts_k,
                limits,
            );
            match trial {
                Ok(step) => {
                    return Ok(SupplyStep {
                        selected,
                        rejected,
                        step,
                        deliveries,
                    });
                }
                Err(CampaignError::NoFeasible(trials)) => rejected.push(trials),
                Err(error) => return Err(Campaign(error)),
            }
        }
        Err(NoFeasible(rejected))
    }
}
