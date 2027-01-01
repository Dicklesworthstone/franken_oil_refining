//! Cooling service with real process and cooling-water streams.
//!
//! Both inventories pass through unchanged. Heat removed from the process is
//! added to the actual water return with equal and opposite integer joules;
//! external heat and shaft work are zero. The process temperature is recovered
//! from its actual enthalpy. The water inlet must already carry the enthalpy of
//! the weather-dependent supply, so recycling warm water cannot silently reset
//! its state. A cooling tower and its heat rejection are separate units.
//!
//! This is a supplied, constant-heat-capacity, single-phase characterization.
//! It does not supply IF97, phase equilibrium, condenser latent duty, cooling
//! tower evaporation, hydraulic/pump power, permit or rung qualification.

use super::limits::LimitUse;
use super::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, Digest32, Encoder, EnergyCard,
    EnergyReferenceMismatch, FlowEnthalpyPort, InventoryError, KernelOutput, KernelSpec,
    NetworkKernelError, ProcessHoldup, ProcessStream, Rung, StreamInventory, TraceAccount,
    UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use crate::cooling_water::{
    CoolingWaterCapacity, CoolingWaterCard, CoolingWaterError, CoolingWaterOperation,
};
use crate::heater::SensibleFlow;
use forl_thermo_bridge::EnthalpyError;
use forl_thermo_bridge::caloric::{CaloricError, CaloricEvaluation, CaloricPackage, CaloricPhase};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoolingWaterSettings {
    pub operation: CoolingWaterOperation,
    /// The first slice admits pure, defined H2O cooling water. Dissolved stock
    /// needs an explicitly expanded material/property model, not a hidden sink.
    pub water_component: ComponentIx,
    pub process_phase: CaloricPhase,
    pub process_pressure_pa: f64,
    pub cooling_water_pressure_pa: f64,
    pub requested_heat_j: u64,
    /// A bounded fallback for an affine inverse that cannot resolve the exact
    /// integer-joule target in its first analytical evaluation.
    pub temperature_iterations: u16,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CoolingWaterReport {
    pub capacity: CoolingWaterCapacity,
    pub requested_heat_j: u64,
    /// Includes exact caloric port limits as well as continuous thermal limits.
    pub maximum_heat_j: u64,
    pub transferred_heat_j: u64,
    pub unserved_heat_j: u64,
    pub process_inlet_temperature_k: f64,
    pub process_outlet_temperature_k: f64,
    pub water_return_temperature_k: f64,
    pub process_heat_capacity_j_per_k: f64,
    pub water_heat_capacity_j_per_k: f64,
    /// Every flag says that limit alone is below the requested heat. Several
    /// constraints can limit a request simultaneously; no priority is implied.
    pub exchanger_limited: bool,
    pub water_return_limited: bool,
    pub process_temperature_limited: bool,
    pub rated_limited: bool,
    pub caloric_rounding_limited: bool,
    pub inverse_iterations: u32,
}

#[derive(Debug)]
pub struct CoolingWaterRun {
    pub output: KernelOutput,
    pub report: CoolingWaterReport,
}

#[derive(Debug, PartialEq)]
pub enum CoolingWaterKernelError {
    InvalidSettings,
    InvalidWaterBinding(ComponentIx),
    UnexpectedWaterComponent(ComponentIx),
    UnexpectedWaterTrace(TraceAccount),
    SupplyEnthalpyMismatch {
        actual_j: i64,
        expected_j: i64,
    },
    OutsideTemperatureDomain {
        inlet: usize,
        target_j: i64,
        admitted_j: [i64; 2],
    },
    TemperatureResolution {
        inlet: usize,
        target_j: i64,
    },
    TemperatureIterationBudget {
        inlet: usize,
    },
    Overflow,
    Reference(EnergyReferenceMismatch),
    Network(NetworkKernelError),
    Cooling(CoolingWaterError),
    Caloric(CaloricError),
    Enthalpy(EnthalpyError),
}

impl CoolingWaterKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSettings | Self::InvalidWaterBinding(_) => Some(902),
            Self::UnexpectedWaterComponent(_)
            | Self::UnexpectedWaterTrace(_)
            | Self::OutsideTemperatureDomain { .. } => Some(106),
            Self::SupplyEnthalpyMismatch { .. } => Some(103),
            Self::TemperatureResolution { .. } | Self::TemperatureIterationBudget { .. } => {
                Some(107)
            }
            Self::Overflow
            | Self::Enthalpy(EnthalpyError::Overflow)
            | Self::Caloric(CaloricError::Inventory(InventoryError::Overflow)) => Some(102),
            Self::Reference(_) | Self::Enthalpy(EnthalpyError::Reference(_)) => Some(924),
            Self::Network(error) => error.refusal_code(),
            Self::Cooling(error) => error.refusal_code(),
            Self::Caloric(error) => error.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reference(_)
            | Self::Enthalpy(EnthalpyError::Reference(_))
            | Self::Caloric(CaloricError::Reference(_))
            | Self::Caloric(CaloricError::Enthalpy(EnthalpyError::Reference(_))) => {
                Some(EnergyReferenceMismatch::SUBCASE)
            }
            Self::Network(error) => error.subcase(),
            Self::Cooling(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reference(_) | Self::Caloric(CaloricError::Inventory(_)) => "forl-stream",
            Self::Network(error) => error.raised_by(),
            Self::Cooling(error) => error.raised_by(),
            Self::Caloric(_) | Self::Enthalpy(_) => "forl-thermo-bridge",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for CoolingWaterKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for CoolingWaterKernelError {}

/// Inlets: 0 process, 1 actual cooling-water supply.
/// Outlets: 0 cooled process, 1 warmed cooling-water return.
pub struct CoolingWaterKernel<'a> {
    spec: KernelSpec,
    layout: Digest32,
    cooler: CoolingWaterCard,
    weights: &'a AtomicWeights,
    caloric: &'a CaloricPackage,
    settings: CoolingWaterSettings,
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

impl<'a> CoolingWaterKernel<'a> {
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        cooler: CoolingWaterCard,
        weights: &'a AtomicWeights,
        caloric: &'a CaloricPackage,
        settings: CoolingWaterSettings,
    ) -> Result<Self, CoolingWaterKernelError> {
        use CoolingWaterKernelError::*;
        let s = settings;
        if !positive(s.process_pressure_pa)
            || !positive(s.cooling_water_pressure_pa)
            || s.requested_heat_j > i64::MAX as u64
            || s.temperature_iterations == 0
            || s.temperature_iterations > 256
            || s.operation.interval_seconds == 0
            || !s.operation.fouling_resistance_m2_k_per_w.is_finite()
            || s.operation.fouling_resistance_m2_k_per_w < 0.0
        {
            return Err(InvalidSettings);
        }
        cooler
            .supply_temperature_k(s.operation.wet_bulb_temperature_k)
            .map_err(Cooling)?;
        match layout
            .slots()
            .iter()
            .find(|(ix, _)| *ix == s.water_component)
        {
            Some((_, ComponentKind::DefinedSpecies { species, atoms, .. }))
                if species.as_str() == "H2O" && atoms.as_ref() == [(1, 2), (8, 1)] => {}
            _ => return Err(InvalidWaterBinding(s.water_component)),
        }
        if source.reference() != caloric.reference() {
            return Err(Reference(EnergyReferenceMismatch {
                expected: source.reference(),
                actual: caloric.reference(),
            }));
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(cooler.configuration_digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&caloric.identity_bytes());
        parameters.field(&s.water_component.0.to_le_bytes());
        parameters.field(&[match s.process_phase {
            CaloricPhase::Liquid => 0,
            CaloricPhase::Vapor => 1,
        }]);
        for value in [
            s.process_pressure_pa,
            s.cooling_water_pressure_pa,
            s.operation.wet_bulb_temperature_k,
            s.operation.fouling_resistance_m2_k_per_w,
        ] {
            parameters.field(&value.to_bits().to_le_bytes());
        }
        parameters.field(&s.operation.interval_seconds.to_le_bytes());
        parameters.field(&s.requested_heat_j.to_le_bytes());
        parameters.field(&s.temperature_iterations.to_le_bytes());
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.cooling-water.provisional.v1",
                &parameters.into_bytes(),
            )
            .map_err(Network)?,
            rung: Rung::L1,
            inlet_count: 2,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            layout: layout.digest(),
            cooler,
            weights,
            caloric,
            settings,
        })
    }

    fn caloric_at(
        &self,
        layout: &ComponentLayout,
        material: &StreamInventory,
        temperature_k: f64,
        inlet: usize,
    ) -> Result<CaloricEvaluation, CoolingWaterKernelError> {
        let (pressure, phase) = if inlet == 0 {
            (
                self.settings.process_pressure_pa,
                self.settings.process_phase,
            )
        } else {
            (
                self.settings.cooling_water_pressure_pa,
                CaloricPhase::Liquid,
            )
        };
        self.caloric
            .evaluate(
                layout,
                material,
                self.weights,
                temperature_k,
                pressure,
                phase,
            )
            .map_err(CoolingWaterKernelError::Caloric)
    }

    fn joules(&self, state: &CaloricEvaluation) -> Result<i64, CoolingWaterKernelError> {
        state
            .enthalpy
            .flow_enthalpy_on(self.spec.card.reference())
            .map_err(CoolingWaterKernelError::Reference)
    }

    /// Affine caloric inversion with an exact integer-joule postcondition.
    /// The fast candidate resolves ordinary states in one evaluation. A small
    /// bounded bisection handles large reference offsets and rounding ties;
    /// failure to represent the target refuses rather than creating heat.
    fn temperature(
        &self,
        layout: &ComponentLayout,
        material: &StreamInventory,
        target_j: i64,
        range: [f64; 2],
        inlet: usize,
    ) -> Result<(f64, f64, u16), CoolingWaterKernelError> {
        use CoolingWaterKernelError::*;
        let low = self.caloric_at(layout, material, range[0], inlet)?;
        let high = self.caloric_at(layout, material, range[1], inlet)?;
        let mut low_j = self.joules(&low)?;
        let mut high_j = self.joules(&high)?;
        let cp = low.heat_capacity_j_per_k;
        if low_j > high_j || !(low_j..=high_j).contains(&target_j) {
            return Err(OutsideTemperatureDomain {
                inlet,
                target_j,
                admitted_j: [low_j, high_j],
            });
        }
        if target_j == low_j {
            return Ok((range[0], cp, 0));
        }
        if target_j == high_j {
            return Ok((range[1], cp, 0));
        }
        if !cp.is_finite() || cp <= 0.0 {
            return Err(TemperatureResolution { inlet, target_j });
        }
        let candidate = range[0] + (target_j as f64 - low.unrounded_j) / cp;
        let mut lower = range[0];
        let mut upper = range[1];
        for iteration in 0..self.settings.temperature_iterations {
            let temperature = if iteration == 0 && candidate > lower && candidate < upper {
                candidate
            } else {
                lower.midpoint(upper)
            };
            if temperature == lower || temperature == upper {
                return Err(TemperatureResolution { inlet, target_j });
            }
            let sample = self.caloric_at(layout, material, temperature, inlet)?;
            let sample_j = self.joules(&sample)?;
            if sample_j == target_j {
                return Ok((temperature, cp, iteration + 1));
            }
            if sample_j < low_j || sample_j > high_j {
                return Err(TemperatureResolution { inlet, target_j });
            }
            if sample_j < target_j {
                lower = temperature;
                low_j = sample_j;
            } else {
                upper = temperature;
                high_j = sample_j;
            }
        }
        Err(TemperatureIterationBudget { inlet })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<CoolingWaterRun, CoolingWaterKernelError> {
        use CoolingWaterKernelError::*;
        if layout.digest() != self.layout {
            return Err(Network(NetworkKernelError::Inventory(
                InventoryError::LayoutMismatch,
            )));
        }
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Network)?;
        let process = &inputs[0];
        let water = &inputs[1];
        for component in water.inventory.rows().keys() {
            if *component != self.settings.water_component {
                return Err(UnexpectedWaterComponent(*component));
            }
        }
        if let Some(trace) = water.inventory.traces().keys().next() {
            return Err(UnexpectedWaterTrace(*trace));
        }
        let p = self.cooler.parameters();
        let s = self.settings;
        let supply = self
            .cooler
            .supply_temperature_k(s.operation.wet_bulb_temperature_k)
            .map_err(Cooling)?;
        let water_state = self.caloric_at(layout, &water.inventory, supply, 1)?;
        let water_in_j = water.flow_enthalpy_on(reference).map_err(Reference)?;
        let water_expected_j = self.joules(&water_state)?;
        if water_in_j != water_expected_j {
            return Err(SupplyEnthalpyMismatch {
                actual_j: water_in_j,
                expected_j: water_expected_j,
            });
        }
        let process_in_j = process.flow_enthalpy_on(reference).map_err(Reference)?;
        let (process_inlet_k, process_cp, inlet_iterations) = self.temperature(
            layout,
            &process.inventory,
            process_in_j,
            p.process_temperature_k,
            0,
        )?;
        let sensible = |temperature, cp, enthalpy| {
            SensibleFlow::new(reference, temperature, cp, enthalpy)
                .map_err(|error| Cooling(CoolingWaterError::Heater(error)))
        };
        let capacity = self
            .cooler
            .capacity(
                &self.spec.card,
                sensible(process_inlet_k, process_cp, process.enthalpy)?,
                sensible(supply, water_state.heat_capacity_j_per_k, water.enthalpy)?,
                s.operation,
            )
            .map_err(Cooling)?;
        // Integer ports can differ from continuous temperature head by a joule
        // at a rounding tie. Enforce both envelopes on the actual totals.
        let process_floor =
            self.caloric_at(layout, &process.inventory, p.process_temperature_k[0], 0)?;
        let water_ceiling =
            self.caloric_at(layout, &water.inventory, p.maximum_return_temperature_k, 1)?;
        let process_limit =
            u64::try_from(i128::from(process_in_j) - i128::from(self.joules(&process_floor)?))
                .map_err(|_| Overflow)?;
        let water_limit =
            u64::try_from(i128::from(self.joules(&water_ceiling)?) - i128::from(water_in_j))
                .map_err(|_| Overflow)?;
        let available = capacity.maximum_heat_j.min(process_limit).min(water_limit);
        let transferred = available.min(s.requested_heat_j);
        let process_target = process
            .enthalpy
            .add_heat(-(transferred as i64))
            .map_err(Enthalpy)?;
        let water_target = water
            .enthalpy
            .add_heat(transferred as i64)
            .map_err(Enthalpy)?;
        let (process_outlet_k, process_iterations, water_return_k, water_iterations) =
            if transferred == 0 {
                (process_inlet_k, 0, supply, 0)
            } else {
                let (process_k, _, process_used) = self.temperature(
                    layout,
                    &process.inventory,
                    process_target
                        .flow_enthalpy_on(reference)
                        .map_err(Reference)?,
                    p.process_temperature_k,
                    0,
                )?;
                let (water_k, _, water_used) = self.temperature(
                    layout,
                    &water.inventory,
                    water_target
                        .flow_enthalpy_on(reference)
                        .map_err(Reference)?,
                    [supply, p.maximum_return_temperature_k],
                    1,
                )?;
                (process_k, process_used, water_k, water_used)
            };
        let limits = [
            ("exchanger-duty", capacity.exchanger_limit_j),
            (
                "water-return",
                capacity.water_return_limit_j.min(water_limit),
            ),
            (
                "process-outlet",
                capacity.process_temperature_limit_j.min(process_limit),
            ),
            ("rated-duty", capacity.rated_limit_j),
        ];
        let report = CoolingWaterReport {
            requested_heat_j: s.requested_heat_j,
            maximum_heat_j: available,
            transferred_heat_j: transferred,
            unserved_heat_j: s.requested_heat_j - transferred,
            process_inlet_temperature_k: process_inlet_k,
            process_outlet_temperature_k: process_outlet_k,
            water_return_temperature_k: water_return_k,
            process_heat_capacity_j_per_k: process_cp,
            water_heat_capacity_j_per_k: water_state.heat_capacity_j_per_k,
            exchanger_limited: capacity.exchanger_limit_j < s.requested_heat_j,
            water_return_limited: capacity.water_return_limit_j.min(water_limit)
                < s.requested_heat_j,
            process_temperature_limited: capacity.process_temperature_limit_j.min(process_limit)
                < s.requested_heat_j,
            rated_limited: capacity.rated_limit_j < s.requested_heat_j,
            caloric_rounding_limited: available < capacity.maximum_heat_j,
            inverse_iterations: u32::from(inlet_iterations)
                + u32::from(process_iterations)
                + u32::from(water_iterations),
            capacity,
        };
        let mut output = KernelOutput::transfer(vec![
            ProcessStream {
                inventory: process.inventory.clone(),
                enthalpy: process_target,
            },
            ProcessStream {
                inventory: water.inventory.clone(),
                enthalpy: water_target,
            },
        ]);
        let told = |(name, most)| {
            LimitUse::at_most(
                name,
                "heat to the water (J)",
                transferred as f64,
                most as f64,
            )
        };
        output.limits = limits.map(told).into();
        Ok(CoolingWaterRun { output, report })
    }
}

impl UnitKernel for CoolingWaterKernel<'_> {
    type Error = CoolingWaterKernelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        self.evaluate_with_report(layout, inputs, opening_holdup)
            .map(|run| run.output)
    }
}
