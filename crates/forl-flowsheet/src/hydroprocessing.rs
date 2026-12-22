//! Discrete severity dispatch for a hydrotreater and its downstream plant.
//!
//! A single trial is an entire flowsheet interval. In particular, HDS can
//! consume hydrogen that would have gone to HDN, so meeting the sulfur target
//! does not imply that raising WABT will preserve product feasibility.
//! The selected HDS bed uses its closing activity as a conservative constant
//! for this interval. The other beds retain their own characterized operation.
//! This is an operating model on simulated product, not a release certificate.

mod outlets;
pub mod schedule;
pub mod supplies;

pub use outlets::{
    OutletError, StackLimits, StackSample, StrippedWaterLimits, StrippedWaterSample,
};

use crate::network::hydrotreater::{HydrotreaterKernel, HydrotreaterKernelError};
use crate::network::{
    AtomicWeights, ComponentLayout, Digest32, ElementInventory, Encoder, InventoryError,
    KernelSpec, MapError, MaterialAmount, SimDurationNs, SimTimeNs, StreamInventory, UnitId,
    UnitKernel,
};
use crate::{
    AdvanceError, FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphError, KernelTransition,
    KernelTransitionError, KernelTransitionReceipt, Port, RunError, SequenceError, SequenceStep,
    Source, StepContext,
};
use forl_unitops::hydrotreater::catalyst::{CatalystCycle, CatalystError};
use forl_unitops::hydrotreater::effluent::{EffluentError, EffluentWindow, WashReport};
use std::collections::{BTreeMap, BTreeSet};

const BILLION: i128 = 1_000_000_000;

/// Inclusive elemental limits in parts per billion by mass of actual product.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProductLimits {
    pub sulfur_ppbw: u32,
    pub nitrogen_ppbw: u32,
}

/// A measured oil sample includes all attributed cuts and their traces.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OilQuality {
    pub oil_fg: i128,
    pub sulfur_fg: i128,
    pub nitrogen_fg: i128,
}

#[derive(Debug, Eq, PartialEq)]
pub enum QualityError {
    InvalidLimits,
    EmptyOil,
    MixedPhase,
    Inventory(InventoryError),
}

// Compare m_X * 1e9 <= limit * total without overflowing either cross product.
// Floor the right side only after dividing out whole billions of femtograms.
fn allowance(total: i128, limit: u32) -> i128 {
    let n = i128::from(limit);
    total / BILLION * n + (total % BILLION * n) / BILLION
}

impl ProductLimits {
    fn conformance(self, sample: &OilQuality) -> (bool, bool) {
        if self.validate().is_err()
            || sample.oil_fg <= 0
            || sample.sulfur_fg < 0
            || sample.nitrogen_fg < 0
            || sample.sulfur_fg > sample.oil_fg - sample.nitrogen_fg
        {
            return (false, false);
        }
        (
            sample.sulfur_fg <= allowance(sample.oil_fg, self.sulfur_ppbw),
            sample.nitrogen_fg <= allowance(sample.oil_fg, self.nitrogen_ppbw),
        )
    }

    /// Use the same unrounded final oil grade for dispatch and valuation.
    pub fn accepts(self, sample: &OilQuality) -> bool {
        self.conformance(sample) == (true, true)
    }

    fn validate(self) -> Result<(), QualityError> {
        if i128::from(self.sulfur_ppbw.max(self.nitrogen_ppbw)) > BILLION {
            return Err(QualityError::InvalidLimits);
        }
        Ok(())
    }

    /// Evaluate the final separated oil. Reject molecular ballast such as
    /// unseparated wash water or gas that would dilute a reported mass fraction.
    pub fn measure(
        self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        oil: &StreamInventory,
    ) -> Result<OilQuality, QualityError> {
        self.validate()?;
        if oil
            .rows()
            .values()
            .any(|v| matches!(v, MaterialAmount::Species { .. }))
        {
            return Err(QualityError::MixedPhase);
        }
        let elements = oil.elements(layout).map_err(QualityError::Inventory)?;
        if elements.atoms_nmol[6] == 0 {
            return Err(QualityError::EmptyOil);
        }
        let elemental_mass = |z: usize| {
            let mut account = ElementInventory::default();
            account.atoms_nmol[z] = elements.atoms_nmol[z];
            weights.mass_fg(&account).map_err(QualityError::Inventory)
        };
        Ok(OilQuality {
            oil_fg: weights
                .mass_fg(&elements)
                .map_err(QualityError::Inventory)?,
            sulfur_fg: elemental_mass(16)?,
            nitrogen_fg: elemental_mass(7)?,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TrialOutcome {
    Quality {
        sample: OilQuality,
        sulfur_ok: bool,
        nitrogen_ok: bool,
    },
    Catalyst(CatalystError),
    Capacity {
        unit: Option<UnitId>,
    },
    CriticalWash(Box<WashReport>),
    NoStrippedWater,
    StrippedWater(StrippedWaterSample),
    Stack(StackSample),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trial {
    pub wabt_k: f64,
    pub outcome: TrialOutcome,
}

#[derive(Debug)]
pub struct CampaignStep {
    pub accepted: SequenceStep,
    pub transition: Option<KernelTransitionReceipt>,
    pub wabt_k: f64,
    pub opening: CatalystCycle,
    pub closing: CatalystCycle,
    pub trials: Vec<Trial>,
    pub wash: Option<WashReport>,
    pub water: Option<StrippedWaterSample>,
    pub stack: Option<StackSample>,
}

#[derive(Debug)]
pub enum CampaignSetupError {
    InvalidChargePeriod,
    InvalidWashConnection,
    WashWindowAlreadyPinned,
    InvalidOutlet,
    Outlet(OutletError),
    UnknownReactor,
    UnconnectedOilProduct,
    Sequence(SequenceError),
}

#[derive(Debug)]
pub enum CampaignError<E> {
    InvalidSetpoints,
    TemplateMismatch,
    ChargePeriod {
        expected: SimDurationNs,
        actual: SimDurationNs,
    },
    Catalyst(CatalystError),
    Quality(QualityError),
    Effluent(EffluentError),
    Outlet(OutletError),
    Graph(GraphError),
    Transition(KernelTransitionError),
    Reactor(HydrotreaterKernelError),
    Advance(AdvanceError<E>),
    /// All specified controls were tried. This says nothing about untried controls.
    NoFeasible(Vec<Trial>),
}

#[derive(Clone, Debug)]
pub struct HydroprocessingCampaign {
    graph: FlowsheetGraph,
    sequence: FlowsheetSequence,
    reactor: UnitId,
    template_spec: KernelSpec,
    charge_period: SimDurationNs,
    oil: Port,
    catalyst: CatalystCycle,
    wash: Option<(UnitId, EffluentWindow)>,
    water: Option<(Port, StrippedWaterLimits)>,
    stack: Option<(Port, StackLimits)>,
}

fn downstream(graph: &FlowsheetGraph, reactor: &UnitId, target: &UnitId) -> bool {
    let mut reachable = BTreeSet::from([reactor.clone()]);
    loop {
        let old = reachable.len();
        for link in graph.links() {
            if reachable.contains(&link.outlet.unit) {
                reachable.insert(link.inlet.unit.clone());
            }
        }
        if old == reachable.len() {
            break;
        }
    }
    reachable.contains(target)
}

impl HydroprocessingCampaign {
    /// The characterized oil amount and space velocity represent one fixed
    /// on-stream period. Shorter intervals require a different charge and card.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        graph: FlowsheetGraph,
        reactor: UnitId,
        oil: Port,
        catalyst: CatalystCycle,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        start: SimTimeNs,
        charge_period: SimDurationNs,
        initial: FlowsheetState,
        max_cumulative_abs_residual_j: i128,
    ) -> Result<Self, CampaignSetupError> {
        if charge_period.0 <= 0 {
            return Err(CampaignSetupError::InvalidChargePeriod);
        }
        let template_spec = graph
            .units()
            .get(&reactor)
            .ok_or(CampaignSetupError::UnknownReactor)?
            .spec
            .clone();
        if !graph.product_ports().contains(&oil) || !downstream(&graph, &reactor, &oil.unit) {
            return Err(CampaignSetupError::UnconnectedOilProduct);
        }
        let sequence = FlowsheetSequence::new(
            &graph,
            layout,
            weights,
            start,
            initial,
            max_cumulative_abs_residual_j,
        )
        .map_err(CampaignSetupError::Sequence)?;
        Ok(Self {
            graph,
            sequence,
            reactor,
            template_spec,
            charge_period,
            oil,
            catalyst,
            wash: None,
            water: None,
            stack: None,
        })
    }

    /// Pin a nonreactive water wash downstream of the reactor. Its inlet 0
    /// must be connected to the reactor train. Inlet 1 is the actual water
    /// supply. Outlets 0 and 1 are gas and rich water. All four material
    /// streams are taken from the same converged, audited candidate.
    pub fn with_effluent_window(
        mut self,
        unit: UnitId,
        window: EffluentWindow,
    ) -> Result<Self, CampaignSetupError> {
        // A running campaign cannot relax or replace its installed window
        // by rebuilding only this part of the operating configuration.
        if self.wash.is_some() || self.sequence.steps() != 0 {
            return Err(CampaignSetupError::WashWindowAlreadyPinned);
        }
        let gas = self.graph.sources.get(&Port::new(unit.clone(), 0));
        let Some(Source::Link { outlet, .. }) = gas else {
            return Err(CampaignSetupError::InvalidWashConnection);
        };
        if !downstream(&self.graph, &self.reactor, &outlet.unit)
            || window.layout_digest() != self.sequence.layout_digest()
            || self.graph.units().get(&unit).is_none_or(|n| {
                let s = &n.spec;
                (s.inlet_count, s.outlet_count, s.sink_count, s.holdup_count) != (2, 2, 0, 0)
            })
        {
            return Err(CampaignSetupError::InvalidWashConnection);
        }
        self.wash = Some((unit, window));
        Ok(self)
    }

    pub fn sequence(&self) -> &FlowsheetSequence {
        &self.sequence
    }

    pub fn catalyst(&self) -> CatalystCycle {
        self.catalyst
    }

    /// Evaluate a strictly increasing set of WABTs. Each candidate starts with
    /// the very same opening inventory, recycle state, catalyst and time. Failed
    /// trials still spend work. Only an accepted full-plant result changes self.
    /// Supply the original service template and all other pinned graph kernels.
    #[allow(clippy::too_many_arguments)]
    pub fn advance<E>(
        &mut self,
        end: SimTimeNs,
        context: StepContext<'_>,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
        template: &HydrotreaterKernel<'_>,
        map_error: fn(HydrotreaterKernelError) -> E,
        kernel_code: fn(&E) -> Option<u16>,
        wabts_k: &[f64],
        limits: ProductLimits,
    ) -> Result<CampaignStep, CampaignError<E>> {
        use CampaignError::*;
        limits.validate().map_err(Quality)?;
        if wabts_k.is_empty()
            || wabts_k.iter().any(|v| !v.is_finite() || *v <= 0.0)
            || wabts_k.windows(2).any(|pair| pair[0] >= pair[1])
        {
            return Err(InvalidSetpoints);
        }
        if template.spec() != &self.template_spec
            || template.weights_digest() != self.sequence.weights_digest()
            || context.weights.digest() != self.sequence.weights_digest()
            || context.layout.digest() != self.sequence.layout_digest()
            || kernels.get(&self.reactor).map(|k| k.spec()) != Some(&self.template_spec)
        {
            return Err(TemplateMismatch);
        }
        if context.step != self.sequence.end() {
            return Err(Advance(AdvanceError::Sequence(
                SequenceError::DiscontinuousInterval {
                    expected: self.sequence.end(),
                    start: context.step,
                },
            )));
        }
        let duration = end
            .checked_duration_since(context.step)
            .map_err(|e| Catalyst(CatalystError::Time(e)))?;
        if duration != self.charge_period {
            return Err(ChargePeriod {
                expected: self.charge_period,
                actual: duration,
            });
        }
        let opening = self.catalyst;
        let mut trials = Vec::new();
        for &wabt_k in wabts_k {
            let closing = match opening.project(duration, wabt_k) {
                Ok(cycle) => cycle,
                Err(reason @ (CatalystError::WabtLimit | CatalystError::ActivityLimit)) => {
                    trials.push(Trial {
                        wabt_k,
                        outcome: TrialOutcome::Catalyst(reason),
                    });
                    continue;
                }
                Err(error) => return Err(Catalyst(error)),
            };
            let kernel = MapError::new(
                template
                    .at_closing_activity(context.layout, &closing)
                    .map_err(Reactor)?,
                map_error,
            );
            let mut candidate = self.graph.clone();
            candidate
                .replace_kernel(&self.reactor, kernel.spec().clone())
                .map_err(Graph)?;
            let mut sequence = self.sequence.clone();
            let transition = if candidate.kernel_digest() != sequence.kernel_digest() {
                let mut decision = Encoder::new();
                self.oil.encode_into(&mut decision);
                decision.field(&limits.sulfur_ppbw.to_le_bytes());
                decision.field(&limits.nitrogen_ppbw.to_le_bytes());
                decision.field(&wabt_k.to_bits().to_le_bytes());
                decision.field(&closing.on_stream().0.to_le_bytes());
                if let Some((unit, window)) = &self.wash {
                    decision.field(unit.as_str().as_bytes());
                    decision.field(window.digest().as_bytes());
                }
                self.encode_outlet_limits(&mut decision);
                let operation = KernelTransition {
                    at: context.step,
                    expected_sequence: sequence.digest(),
                    expected_kernels: sequence.kernel_digest(),
                    decision: Digest32::of("forl.hds.severity.v1", &decision.into_bytes()),
                };
                Some(
                    sequence
                        .transition_kernels(&self.graph, &candidate, operation)
                        .map_err(Transition)?,
                )
            } else {
                None
            };
            let mut trial_kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = E>> =
                kernels.iter().map(|(id, k)| (id.clone(), *k)).collect();
            trial_kernels.insert(self.reactor.clone(), &kernel);
            let step = sequence.advance(
                &candidate,
                end,
                StepContext {
                    step: context.step,
                    layout: context.layout,
                    weights: context.weights,
                    feeds: context.feeds,
                    max_passes: context.max_passes,
                    meter: &mut *context.meter,
                    energy_budget: context.energy_budget,
                },
                &trial_kernels,
            );
            let accepted = match step {
                Ok(step) => step,
                Err(AdvanceError::Run(error))
                    if error.refusal_code_with(kernel_code) == Some(111) =>
                {
                    let unit = match error {
                        RunError::Capacity { unit, .. } | RunError::Kernel { unit, .. } => {
                            Some(unit)
                        }
                        _ => None,
                    };
                    trials.push(Trial {
                        wabt_k,
                        outcome: TrialOutcome::Capacity { unit },
                    });
                    continue;
                }
                Err(error) => return Err(Advance(error)),
            };
            let wash = if let Some((unit, window)) = &self.wash {
                let result = &accepted.result;
                let inlet = |index| {
                    let port = Port::new(unit.clone(), index);
                    match &candidate.sources[&port] {
                        Source::Feed => &context.feeds[&port].inventory,
                        // A converged tear equals its actual producer's outlet.
                        Source::Link { outlet, .. } => {
                            &result.units[&outlet.unit].outlets[outlet.index].inventory
                        }
                    }
                };
                let products = &result.units[unit].outlets;
                match window.evaluate(
                    inlet(0),
                    inlet(1),
                    &products[0].inventory,
                    &products[1].inventory,
                ) {
                    Ok(report) => Some(report),
                    Err(EffluentError::Critical(report)) => {
                        trials.push(Trial {
                            wabt_k,
                            outcome: TrialOutcome::CriticalWash(report),
                        });
                        continue;
                    }
                    Err(error) => return Err(Effluent(error)),
                }
            } else {
                None
            };
            // Screen actual final products before publishing any interval.
            // An infeasible operating point may be retried with a different
            // draw. An unsupported stream is a characterization error.
            let water = if let Some((port, limits)) = &self.water {
                let liquid = &accepted.result.products[port].inventory;
                if liquid.rows().is_empty() && liquid.traces().is_empty() {
                    // A dry draw cannot demonstrate a liquid concentration.
                    trials.push(Trial {
                        wabt_k,
                        outcome: TrialOutcome::NoStrippedWater,
                    });
                    continue;
                }
                let sample = limits
                    .measure(context.layout, context.weights, liquid)
                    .map_err(Outlet)?;
                if !limits.accepts(&sample) {
                    trials.push(Trial {
                        wabt_k,
                        outcome: TrialOutcome::StrippedWater(sample),
                    });
                    continue;
                }
                Some(sample)
            } else {
                None
            };
            let stack = if let Some((port, limits)) = &self.stack {
                let sample = limits
                    .measure(
                        context.layout,
                        context.weights,
                        &accepted.result.products[port].inventory,
                    )
                    .map_err(Outlet)?;
                if !limits.accepts(&sample) {
                    trials.push(Trial {
                        wabt_k,
                        outcome: TrialOutcome::Stack(sample),
                    });
                    continue;
                }
                Some(sample)
            } else {
                None
            };
            let sample = limits
                .measure(
                    context.layout,
                    context.weights,
                    &accepted.result.products[&self.oil].inventory,
                )
                .map_err(Quality)?;
            let (sulfur_ok, nitrogen_ok) = limits.conformance(&sample);
            trials.push(Trial {
                wabt_k,
                outcome: TrialOutcome::Quality {
                    sample,
                    sulfur_ok,
                    nitrogen_ok,
                },
            });
            if sulfur_ok && nitrogen_ok {
                self.graph = candidate;
                self.sequence = sequence;
                self.catalyst = closing;
                return Ok(CampaignStep {
                    accepted,
                    transition,
                    wabt_k,
                    opening,
                    closing,
                    trials,
                    wash,
                    water,
                    stack,
                });
            }
        }
        Err(NoFeasible(trials))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inclusive_ppbw_threshold_survives_nonintegral_and_extreme_masses() {
        assert_eq!(allowance(999_999_999, 1), 0);
        assert_eq!(allowance(1_000_000_000, 1), 1);
        assert_eq!(allowance(i128::MAX, 1_000_000_000), i128::MAX);
        assert_eq!(allowance(i128::MAX, 500_000_000), i128::MAX / 2);
        assert_eq!(allowance(i128::MAX, 0), 0);
    }
}
