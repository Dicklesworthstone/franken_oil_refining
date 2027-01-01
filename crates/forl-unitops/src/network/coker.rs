//! Clocked coke retention and cutting on actual, already converted material.
//!
//! Each inlet is the effluent of one drum pair's upstream conserving reactor.
//! Its declared coke fraction enters the filling drum; other material leaves
//! continuously. Coke stays in physical holdup until Cut finishes. This L0
//! adapter supplies no empirical yields, steam, quench water, or emissions.

use super::limits::LimitUse;
use super::*;
use crate::coker::DrumPhase;
use crate::coker::cycle::{CycleError, DrumBankCycle};
use std::collections::BTreeSet;

/// Explicit material partition at the upstream reaction boundary. Organic
/// chlorine follows its owning component automatically; only free trace
/// accounts may be named separately. Nothing is discarded as solver slack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CokePartition {
    pub components: Vec<ComponentIx>,
    pub traces: Vec<TraceAccount>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrumLimits {
    /// One inclusive mass capacity per drum, in femtograms, in pair order.
    pub max_coke_mass_fg: Vec<i128>,
    /// Inclusive signed heat envelope for the complete accounting interval.
    pub heat_duty_j: [i64; 2],
}

#[derive(Debug, PartialEq, Eq)]
pub enum DrumBankError<E> {
    InvalidConfiguration,
    UnknownComponent(ComponentIx),
    DuplicateComponent(ComponentIx),
    InvalidTrace(TraceAccount),
    LayoutMismatch,
    MissingInterval,
    Cycle(CycleError),
    Network(NetworkKernelError),
    Thermal(E),
    EnergyOnEmptyStock,
    OpeningEnergy {
        drum: usize,
    },
    OpeningNonCoke {
        drum: usize,
    },
    /// A completed cut must already have discharged this drum's inventory.
    StockAfterCut {
        drum: usize,
    },
    NoFillingDrum {
        pair: usize,
    },
    Capacity {
        drum: usize,
        mass_fg: i128,
        maximum_fg: i128,
    },
    DutyOutsideRange {
        required_j: i64,
        allowed_j: [i64; 2],
    },
    Overflow,
}

impl<E> DrumBankError<E> {
    pub fn refusal_code_with(&self, thermal_code: impl FnOnce(&E) -> Option<u16>) -> Option<u16> {
        match self {
            Self::Network(error) => error.refusal_code(),
            Self::Thermal(error) => thermal_code(error),
            Self::Capacity { .. } | Self::DutyOutsideRange { .. } => Some(111),
            Self::NoFillingDrum { .. } => Some(110),
            Self::EnergyOnEmptyStock | Self::OpeningEnergy { .. } => Some(103),
            Self::Overflow => Some(102),
            _ => None,
        }
    }
}

/// A pair has one feed and one continuous-product outlet. The last outlet is
/// the common cut-coke receiver; physical holdups are in drum order. Its source
/// card must bind the pure, fixed-state caloric law, which returns total H and
/// PV for a complete inventory. The generated card additionally binds the
/// layout, atomic weights, timing, material partition, and capacity envelopes.
pub struct CokerDrumBank<'a, F> {
    spec: KernelSpec,
    layout: Digest32,
    weights: &'a AtomicWeights,
    cycle: DrumBankCycle,
    components: BTreeSet<ComponentIx>,
    traces: BTreeSet<TraceAccount>,
    limits: DrumLimits,
    thermal: F,
}

impl<'a, F, E> CokerDrumBank<'a, F>
where
    F: Fn(&StreamInventory) -> Result<(TotalEnthalpy, u64), E>,
{
    pub fn new(
        layout: &ComponentLayout,
        weights: &'a AtomicWeights,
        source: EnergyCard,
        cycle: DrumBankCycle,
        partition: CokePartition,
        limits: DrumLimits,
        thermal: F,
    ) -> Result<Self, DrumBankError<E>> {
        use DrumBankError::*;
        if partition.components.is_empty()
            || limits.max_coke_mass_fg.len() != cycle.drum_count()
            || limits.max_coke_mass_fg.iter().any(|&mass| mass < 0)
            || limits.heat_duty_j[0] > limits.heat_duty_j[1]
        {
            return Err(InvalidConfiguration);
        }
        let mut components = BTreeSet::new();
        for component in partition.components {
            if layout
                .slots()
                .binary_search_by_key(&component, |(ix, _)| *ix)
                .is_err()
            {
                return Err(UnknownComponent(component));
            }
            if !components.insert(component) {
                return Err(DuplicateComponent(component));
            }
        }
        let mut traces = BTreeSet::new();
        for trace in partition.traces {
            if matches!(trace, TraceAccount::OrganicChlorine(_)) || !traces.insert(trace) {
                return Err(InvalidTrace(trace));
            }
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&cycle.anchor().0.to_le_bytes());
        for duration in cycle.timing().durations() {
            parameters.field(&duration.0.to_le_bytes());
        }
        parameters.field(&(cycle.drum_count() as u64).to_le_bytes());
        for offset in cycle.offsets() {
            parameters.field(&offset.0.to_le_bytes());
        }
        parameters.field(&(components.len() as u64).to_le_bytes());
        for component in &components {
            parameters.field(&component.0.to_le_bytes());
        }
        // Configuration markers use the material owner's trace-key encoding;
        // these marker amounts never enter a physical inventory or receipt.
        let trace_roster = StreamInventory::new(layout, [], traces.iter().map(|&trace| (trace, 1)))
            .map_err(|error| Network(NetworkKernelError::Inventory(error)))?;
        parameters.field(trace_roster.digest().as_bytes());
        for mass in &limits.max_coke_mass_fg {
            parameters.field(&mass.to_le_bytes());
        }
        for heat in limits.heat_duty_j {
            parameters.field(&heat.to_le_bytes());
        }
        let pairs = cycle.drum_count() / 2;
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.coker-drum-bank.provisional.v1",
                &parameters.into_bytes(),
            )
            .map_err(Network)?,
            rung: Rung::L0,
            inlet_count: pairs,
            outlet_count: pairs + 1,
            holdup_count: cycle.drum_count(),
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            layout: layout.digest(),
            weights,
            cycle,
            components,
            traces,
            limits,
            thermal,
        })
    }

    pub fn cycle(&self) -> &DrumBankCycle {
        &self.cycle
    }

    fn retains_trace(&self, trace: TraceAccount) -> bool {
        match trace {
            TraceAccount::OrganicChlorine(component) => self.components.contains(&component),
            _ => self.traces.contains(&trace),
        }
    }

    fn partition(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
        retain: bool,
    ) -> Result<StreamInventory, DrumBankError<E>> {
        StreamInventory::new(
            layout,
            inventory
                .rows()
                .iter()
                .filter(|(ix, _)| self.components.contains(*ix) == retain)
                .map(|(&ix, &amount)| (ix, amount)),
            inventory
                .traces()
                .iter()
                .filter(|(trace, _)| self.retains_trace(**trace) == retain)
                .map(|(&trace, &amount)| (trace, amount)),
        )
        .map_err(|error| DrumBankError::Network(NetworkKernelError::Inventory(error)))
    }

    fn energy(&self, inventory: &StreamInventory) -> Result<CokeEnergy, DrumBankError<E>> {
        let (enthalpy, pv_j) = (self.thermal)(inventory).map_err(DrumBankError::Thermal)?;
        let h_j = enthalpy
            .flow_enthalpy_on(self.spec.card.reference())
            .map_err(|error| {
                DrumBankError::Network(NetworkKernelError::Enthalpy(EnthalpyError::Reference(
                    error,
                )))
            })?;
        if empty(inventory) && (h_j != 0 || pv_j != 0) {
            return Err(DrumBankError::EnergyOnEmptyStock);
        }
        let internal = StoredInternalEnergy::from_total_enthalpy(enthalpy, pv_j)
            .map_err(|error| DrumBankError::Network(NetworkKernelError::Enthalpy(error)))?;
        Ok(CokeEnergy {
            enthalpy,
            internal,
            h_j,
            pv_j,
        })
    }

    fn check_capacity(
        &self,
        layout: &ComponentLayout,
        drum: usize,
        inventory: &StreamInventory,
    ) -> Result<LimitUse, DrumBankError<E>> {
        let elements = inventory
            .elements(layout)
            .map_err(|error| DrumBankError::Network(NetworkKernelError::Inventory(error)))?;
        let mass_fg = self
            .weights
            .mass_fg(&elements)
            .map_err(|error| DrumBankError::Network(NetworkKernelError::Inventory(error)))?;
        let maximum_fg = self.limits.max_coke_mass_fg[drum];
        if mass_fg > maximum_fg {
            return Err(DrumBankError::Capacity {
                drum,
                mass_fg,
                maximum_fg,
            });
        }
        let [coke, most] = [mass_fg, maximum_fg].map(|fg| fg as f64 / 1e18);
        Ok(LimitUse::at_most(
            "drum-coke",
            "coke in a drum (kg)",
            coke,
            most,
        ))
    }
}

#[derive(Clone, Copy)]
struct CokeEnergy {
    enthalpy: TotalEnthalpy,
    internal: StoredInternalEnergy,
    h_j: i64,
    pv_j: u64,
}

fn empty(inventory: &StreamInventory) -> bool {
    inventory.rows().is_empty() && inventory.traces().is_empty()
}

fn add_directed<E>(
    positive: &mut u64,
    negative: &mut u64,
    value: i128,
) -> Result<(), DrumBankError<E>> {
    let (destination, amount) = if value >= 0 {
        (positive, value)
    } else {
        (negative, -value)
    };
    let amount = u64::try_from(amount).map_err(|_| DrumBankError::Overflow)?;
    *destination = destination
        .checked_add(amount)
        .ok_or(DrumBankError::Overflow)?;
    Ok(())
}

impl<F, E> UnitKernel for CokerDrumBank<'_, F>
where
    F: Fn(&StreamInventory) -> Result<(TotalEnthalpy, u64), E> + Send + Sync,
{
    type Error = DrumBankError<E>;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn next_interval_boundary(&self, after: SimTimeNs) -> Option<SimTimeNs> {
        // Construction validates the complete bank. Its analytic next-edge
        // query can fail only if that future instant exceeds the clock domain.
        self.cycle.next_boundary_after(after).ok()
    }

    fn evaluate(
        &self,
        _layout: &ComponentLayout,
        _inputs: &[ProcessStream],
        _opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        Err(DrumBankError::MissingInterval)
    }

    fn evaluate_interval(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        self.evaluate_interval_with_utilities(start, end, layout, inputs, opening)
            .map(|evaluation| evaluation.output)
    }

    fn evaluate_interval_with_utilities(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelEvaluation, Self::Error> {
        use DrumBankError::*;
        if layout.digest() != self.layout {
            return Err(LayoutMismatch);
        }
        let interval = self.cycle.interval(start, end).map_err(Cycle)?;
        check_inputs(&self.spec, layout, inputs, opening).map_err(Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Network)?;
        let vacant = StreamInventory::new(layout, [], [])
            .map_err(|error| Network(NetworkKernelError::Inventory(error)))?;
        let vacant_energy = self.energy(&vacant)?;
        let mut opening_h = 0i128;
        let mut opening_pv = 0i128;
        let mut opening_energy = Vec::with_capacity(opening.len());
        for (drum, stock) in opening.iter().enumerate() {
            let non_coke = self.partition(layout, &stock.inventory, false)?;
            if !empty(&non_coke) {
                return Err(OpeningNonCoke { drum });
            }
            let energy = self.energy(&stock.inventory)?;
            if energy.internal != stock.energy {
                return Err(OpeningEnergy { drum });
            }
            let position = self.cycle.position_at(drum, start).map_err(Cycle)?;
            if (matches!(
                position.phase,
                DrumPhase::Head | DrumPhase::Test | DrumPhase::WarmUp
            ) || (position.phase == DrumPhase::Fill && position.elapsed.0 == 0))
                && !empty(&stock.inventory)
            {
                return Err(StockAfterCut { drum });
            }
            self.check_capacity(layout, drum, &stock.inventory)?;
            opening_h += i128::from(energy.h_j);
            opening_pv += i128::from(energy.pv_j);
            opening_energy.push(energy);
        }
        let mut closing: Vec<_> = opening
            .iter()
            .map(|stock| stock.inventory.clone())
            .collect();
        let mut outlets = Vec::with_capacity(self.spec.outlet_count);
        let mut inlet_h = 0i128;
        let mut outlet_h = 0i128;
        let mut pair_heat = Vec::with_capacity(inputs.len());
        let mut limits = Vec::with_capacity(inputs.len() + 1);
        for (pair, feed) in inputs.iter().enumerate() {
            let filling = interval.drums[pair * 2..pair * 2 + 2]
                .iter()
                .find(|drum| drum.is_filling());
            if filling.is_none() && !empty(&feed.inventory) {
                return Err(NoFillingDrum { pair });
            }
            let coke = self.partition(layout, &feed.inventory, true)?;
            let fluid = self.partition(layout, &feed.inventory, false)?;
            if let Some(drum) = filling {
                closing[drum.drum] =
                    StreamInventory::mix(layout, &[closing[drum.drum].clone(), coke])
                        .map_err(|error| Network(NetworkKernelError::Inventory(error)))?;
                limits.push(self.check_capacity(layout, drum.drum, &closing[drum.drum])?);
            }
            let energy = self.energy(&fluid)?;
            outlet_h += i128::from(energy.h_j);
            let feed_h = i128::from(feed.flow_enthalpy_on(reference).map_err(|error| {
                Network(NetworkKernelError::Enthalpy(EnthalpyError::Reference(
                    error,
                )))
            })?);
            inlet_h += feed_h;
            pair_heat.push(i128::from(energy.h_j) - feed_h);
            outlets.push(ProcessStream {
                inventory: fluid,
                enthalpy: energy.enthalpy,
            });
        }
        let mut cut = Vec::new();
        let mut cut_h = vec![0i128; closing.len()];
        for drum in &interval.drums {
            if drum.finishes_cut() {
                cut_h[drum.drum] = i128::from(self.energy(&closing[drum.drum])?.h_j);
                cut.push(closing[drum.drum].clone());
                closing[drum.drum] = vacant.clone();
            }
        }
        let released = if cut.is_empty() {
            vacant
        } else {
            StreamInventory::mix(layout, &cut)
                .map_err(|error| Network(NetworkKernelError::Inventory(error)))?
        };
        let released_energy = self.energy(&released)?;
        outlet_h += i128::from(released_energy.h_j);
        outlets.push(ProcessStream {
            inventory: released,
            enthalpy: released_energy.enthalpy,
        });
        let mut closing_h = 0i128;
        let mut closing_pv = 0i128;
        let mut closing_holdup = Vec::with_capacity(closing.len());
        let mut utilities = UnitUtilityDemand::default();
        for (drum, inventory) in closing.into_iter().enumerate() {
            let energy = if empty(&inventory) {
                vacant_energy
            } else {
                self.energy(&inventory)?
            };
            closing_h += i128::from(energy.h_j);
            closing_pv += i128::from(energy.pv_j);
            pair_heat[drum / 2] +=
                i128::from(energy.h_j) - i128::from(opening_energy[drum].h_j) + cut_h[drum];
            add_directed(
                &mut utilities.shaft_work_output_j,
                &mut utilities.shaft_work_input_j,
                i128::from(energy.pv_j) - i128::from(opening_energy[drum].pv_j),
            )?;
            closing_holdup.push(ProcessHoldup {
                inventory,
                energy: energy.internal,
            });
        }
        // W=ΔPV and U=H-PV. Q accounts for actual caloric separation/mixing;
        // a cut releases full H and its piston work without inventing heat.
        let heat =
            i64::try_from(closing_h - opening_h + outlet_h - inlet_h).map_err(|_| Overflow)?;
        let work = i64::try_from(closing_pv - opening_pv).map_err(|_| Overflow)?;
        // Independent pairs do not imply an internal heat-recovery system.
        // Preserve both directions even when their signed duties cancel.
        for heat in pair_heat {
            add_directed(&mut utilities.heating_j, &mut utilities.cooling_j, heat)?;
        }
        let mixing_heat = i128::from(released_energy.h_j) - cut_h.iter().sum::<i128>();
        add_directed(
            &mut utilities.heating_j,
            &mut utilities.cooling_j,
            mixing_heat,
        )?;
        let used = LimitUse::heat_duty(heat, self.limits.heat_duty_j).map_err(|allowed_j| {
            DutyOutsideRange {
                required_j: heat,
                allowed_j,
            }
        })?;
        let mut output = KernelOutput::transfer(outlets);
        output.closing_holdup = closing_holdup;
        output.heat_into_unit_j = heat;
        limits.extend(used);
        output.limits = limits;
        output.shaft_work_by_unit_j = work;
        Ok(KernelEvaluation { output, utilities })
    }
}
