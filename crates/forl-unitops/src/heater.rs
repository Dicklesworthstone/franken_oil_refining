//! Preheat and furnace energy on one declared formation reference (§16.4–§16.5).
use forl_balance::energy::{EnergyCard, EnergyError, EnergyReceipt, EnergyStep, audit_energy};
use forl_qty::det::expm1;
use forl_stream::energy::{EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort};
use forl_thermo_bridge::TotalEnthalpy;

pub mod flue;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeaterError {
    InvalidTemperature,
    InvalidHeatCapacity,
    EmptyFlowEnthalpy,
    InvalidEfficiency,
    InvalidEnvelope,
    InvalidFoulingResistance,
    ZeroInterval,
    NoFlowDuty,
    CoolingRequested,
    DutyLimit,
    TemperatureLimit,
    ArithmeticOverflow,
    Reference(EnergyReferenceMismatch),
    Energy(EnergyError),
}

impl HeaterError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::NoFlowDuty | Self::CoolingRequested | Self::DutyLimit => Some(110),
            Self::TemperatureLimit => Some(106),
            Self::ArithmeticOverflow => Some(102),
            Self::Reference(_) => Some(EnergyReferenceMismatch::CODE),
            Self::Energy(error) => error.refusal_code(),
            _ => None,
        }
    }
}

/// One unchanged-composition sensible segment. Heat capacity covers the
/// complete interval, in J/K. The property adapter supplies the total H
/// and the capacity at this state. Capacities may include fractional J/K.
#[derive(Clone, Copy, Debug)]
pub struct SensibleFlow {
    reference: EnthalpyReferenceId,
    temperature_k: f64,
    heat_capacity_j_per_k: f64,
    enthalpy_j: i64,
}

impl SensibleFlow {
    pub fn new(
        reference: EnthalpyReferenceId,
        temperature_k: f64,
        heat_capacity_j_per_k: f64,
        enthalpy: TotalEnthalpy,
    ) -> Result<Self, HeaterError> {
        if !(temperature_k.is_finite() && temperature_k > 0.0) {
            return Err(HeaterError::InvalidTemperature);
        }
        if !heat_capacity_j_per_k.is_finite() || heat_capacity_j_per_k < 0.0 {
            return Err(HeaterError::InvalidHeatCapacity);
        }
        let enthalpy_j = enthalpy
            .flow_enthalpy_on(reference)
            .map_err(HeaterError::Reference)?;
        if heat_capacity_j_per_k == 0.0 && enthalpy_j != 0 {
            return Err(HeaterError::EmptyFlowEnthalpy);
        }
        Ok(Self {
            reference,
            temperature_k,
            heat_capacity_j_per_k,
            enthalpy_j,
        })
    }

    pub fn temperature_k(&self) -> f64 {
        self.temperature_k
    }
    pub fn heat_capacity_j_per_k(&self) -> f64 {
        self.heat_capacity_j_per_k
    }
    pub fn reference(&self) -> EnthalpyReferenceId {
        self.reference
    }
    pub fn is_empty(&self) -> bool {
        self.heat_capacity_j_per_k == 0.0
    }

    fn add_heat(self, heat_j: i64) -> Result<Self, HeaterError> {
        if heat_j == 0 {
            return Ok(self);
        }
        if self.is_empty() {
            return Err(HeaterError::NoFlowDuty);
        }
        let temperature_k = self.temperature_k + heat_j as f64 / self.heat_capacity_j_per_k;
        if !(temperature_k.is_finite() && temperature_k > 0.0) {
            return Err(HeaterError::InvalidTemperature);
        }
        let enthalpy_j = self
            .enthalpy_j
            .checked_add(heat_j)
            .ok_or(HeaterError::ArithmeticOverflow)?;
        Ok(Self {
            temperature_k,
            enthalpy_j,
            ..self
        })
    }
}

impl FlowEnthalpyPort for SensibleFlow {
    fn flow_enthalpy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch> {
        if reference == self.reference {
            Ok(self.enthalpy_j)
        } else {
            Err(EnergyReferenceMismatch {
                expected: reference,
                actual: self.reference,
            })
        }
    }
}

/// Exact fraction in [0,1] from the resolved unit card.
#[derive(Clone, Copy, Debug)]
pub struct Efficiency {
    numerator: u32,
    denominator: u32,
}

impl Efficiency {
    pub fn new(numerator: u32, denominator: u32) -> Result<Self, HeaterError> {
        if denominator == 0 || numerator > denominator {
            return Err(HeaterError::InvalidEfficiency);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    fn recovered(self, available_j: i64) -> i64 {
        (i128::from(available_j) * i128::from(self.numerator) / i128::from(self.denominator)) as i64
    }

    fn fuel_for(self, absorbed_j: i64) -> Result<i64, HeaterError> {
        let product = i128::from(absorbed_j) * i128::from(self.denominator);
        let numerator = i128::from(self.numerator);
        i64::try_from((product + numerator - 1) / numerator)
            .map_err(|_| HeaterError::ArithmeticOverflow)
    }
}

/// A source duty has already been removed from its hot process. The admitted
/// effectiveness determines its useful share; the balance retains the rest.
#[derive(Clone, Copy, Debug)]
pub struct RecoveryCard {
    effectiveness: Efficiency,
    maximum_cold_k: f64,
}

#[derive(Debug)]
pub struct RecoveryRun {
    pub outlet: SensibleFlow,
    pub source_heat_j: i64,
    pub recovered_heat_j: i64,
    pub rejected_heat_j: i64,
    pub no_flow: bool,
    /// The cold-side first law. Source duty = recovered + rejected exactly.
    pub energy: EnergyReceipt,
}

impl RecoveryCard {
    pub fn new(effectiveness: Efficiency, maximum_cold_k: f64) -> Result<Self, HeaterError> {
        if !(maximum_cold_k.is_finite() && maximum_cold_k > 0.0) {
            return Err(HeaterError::InvalidEnvelope);
        }
        Ok(Self {
            effectiveness,
            maximum_cold_k,
        })
    }

    pub fn run(
        &self,
        energy_card: &EnergyCard,
        inlet: SensibleFlow,
        source_heat_j: u64,
    ) -> Result<RecoveryRun, HeaterError> {
        inlet
            .flow_enthalpy_on(energy_card.reference())
            .map_err(HeaterError::Reference)?;
        let source_heat_j =
            i64::try_from(source_heat_j).map_err(|_| HeaterError::ArithmeticOverflow)?;
        if inlet.is_empty() && source_heat_j != 0 {
            return Err(HeaterError::NoFlowDuty);
        }
        let recovered_heat_j = self.effectiveness.recovered(source_heat_j);
        let outlet = inlet.add_heat(recovered_heat_j)?;
        if inlet.temperature_k > self.maximum_cold_k || outlet.temperature_k > self.maximum_cold_k {
            return Err(HeaterError::TemperatureLimit);
        }
        let energy = audit_energy(
            energy_card,
            &EnergyStep {
                inlets: &[&inlet],
                outlets: &[&outlet],
                heat_into_unit_j: recovered_heat_j,
                ..EnergyStep::default()
            },
        )
        .map_err(HeaterError::Energy)?;
        Ok(RecoveryRun {
            outlet,
            source_heat_j,
            recovered_heat_j,
            rejected_heat_j: source_heat_j - recovered_heat_j,
            no_flow: inlet.is_empty(),
            energy,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FurnaceCard {
    efficiency: Efficiency,
    maximum_absorbed_w: u64,
    maximum_outlet_k: f64,
}

#[derive(Debug)]
pub struct FurnaceRun {
    pub outlet: TotalEnthalpy,
    pub outlet_temperature_k: f64,
    pub absorbed_heat_j: i64,
    pub fuel_heat_j: i64,
    pub rejected_heat_j: i64,
    pub no_flow: bool,
    pub energy: EnergyReceipt,
}

impl FurnaceCard {
    pub fn new(
        efficiency: Efficiency,
        maximum_absorbed_w: u64,
        maximum_outlet_k: f64,
    ) -> Result<Self, HeaterError> {
        if efficiency.numerator == 0 {
            return Err(HeaterError::InvalidEfficiency);
        }
        if !(maximum_outlet_k.is_finite() && maximum_outlet_k > 0.0) {
            return Err(HeaterError::InvalidEnvelope);
        }
        Ok(Self {
            efficiency,
            maximum_absorbed_w,
            maximum_outlet_k,
        })
    }

    /// Total outlet enthalpy already contains its vaporization energy.
    /// The furnace charges its difference from CIT once. Fuel is rounded
    /// upward to the next joule and that remainder joins the rejected heat.
    pub fn run(
        &self,
        energy_card: &EnergyCard,
        inlet: SensibleFlow,
        outlet: TotalEnthalpy,
        outlet_temperature_k: f64,
        interval_seconds: u64,
    ) -> Result<FurnaceRun, HeaterError> {
        if interval_seconds == 0 {
            return Err(HeaterError::ZeroInterval);
        }
        if !(outlet_temperature_k.is_finite() && outlet_temperature_k > 0.0) {
            return Err(HeaterError::InvalidTemperature);
        }
        if outlet_temperature_k > self.maximum_outlet_k {
            return Err(HeaterError::TemperatureLimit);
        }
        let reference = energy_card.reference();
        let incoming = inlet
            .flow_enthalpy_on(reference)
            .map_err(HeaterError::Reference)?;
        let outgoing = outlet
            .flow_enthalpy_on(reference)
            .map_err(HeaterError::Reference)?;
        let duty = i128::from(outgoing) - i128::from(incoming);
        if inlet.is_empty() && duty != 0 {
            return Err(HeaterError::NoFlowDuty);
        }
        if duty < 0 {
            return Err(HeaterError::CoolingRequested);
        }
        let capacity = u128::from(self.maximum_absorbed_w) * u128::from(interval_seconds);
        if duty as u128 > capacity {
            return Err(HeaterError::DutyLimit);
        }
        let absorbed_heat_j = i64::try_from(duty).map_err(|_| HeaterError::ArithmeticOverflow)?;
        let fuel_heat_j = self.efficiency.fuel_for(absorbed_heat_j)?;
        let energy = audit_energy(
            energy_card,
            &EnergyStep {
                inlets: &[&inlet],
                outlets: &[&outlet],
                heat_into_unit_j: absorbed_heat_j,
                ..EnergyStep::default()
            },
        )
        .map_err(HeaterError::Energy)?;
        Ok(FurnaceRun {
            outlet,
            outlet_temperature_k: if inlet.is_empty() {
                inlet.temperature_k
            } else {
                outlet_temperature_k
            },
            absorbed_heat_j,
            fuel_heat_j,
            rejected_heat_j: fuel_heat_j - absorbed_heat_j,
            no_flow: inlet.is_empty(),
            energy,
        })
    }
}

/// A countercurrent group with a common temperature validity box. The
/// thermal state stays on a constant-capacity, single-phase segment.
#[derive(Clone, Copy, Debug)]
pub struct ExchangerCard {
    area_m2: f64,
    clean_u_w_per_m2_k: f64,
    minimum_k: f64,
    maximum_k: f64,
}

#[derive(Debug)]
pub struct ExchangerRun {
    pub cold_outlet: SensibleFlow,
    pub hot_outlet: SensibleFlow,
    pub ua_w_per_k: f64,
    pub effectiveness: f64,
    pub predicted_heat_to_cold_j: f64,
    /// Signed, toward-zero quantization of the predicted heat. The hot
    /// stream transfers the exact opposite quantity.
    pub heat_to_cold_j: i64,
    pub no_flow: bool,
    pub energy: EnergyReceipt,
}

impl ExchangerCard {
    pub fn new(
        area_m2: f64,
        clean_u_w_per_m2_k: f64,
        minimum_k: f64,
        maximum_k: f64,
    ) -> Result<Self, HeaterError> {
        if !area_m2.is_finite()
            || area_m2 < 0.0
            || !clean_u_w_per_m2_k.is_finite()
            || clean_u_w_per_m2_k <= 0.0
            || !(area_m2 * clean_u_w_per_m2_k).is_finite()
            || !(minimum_k > 0.0 && minimum_k <= maximum_k && maximum_k.is_finite())
        {
            return Err(HeaterError::InvalidEnvelope);
        }
        Ok(Self {
            area_m2,
            clean_u_w_per_m2_k,
            minimum_k,
            maximum_k,
        })
    }

    fn in_box(&self, flow: SensibleFlow) -> Result<(), HeaterError> {
        if (self.minimum_k..=self.maximum_k).contains(&flow.temperature_k) {
            Ok(())
        } else {
            Err(HeaterError::TemperatureLimit)
        }
    }

    pub fn run(
        &self,
        energy_card: &EnergyCard,
        cold: SensibleFlow,
        hot: SensibleFlow,
        resistance_m2_k_per_w: f64,
        interval_seconds: u64,
    ) -> Result<ExchangerRun, HeaterError> {
        if interval_seconds == 0 {
            return Err(HeaterError::ZeroInterval);
        }
        if !resistance_m2_k_per_w.is_finite() || resistance_m2_k_per_w < 0.0 {
            return Err(HeaterError::InvalidFoulingResistance);
        }
        self.in_box(cold)?;
        self.in_box(hot)?;
        cold.flow_enthalpy_on(energy_card.reference())
            .map_err(HeaterError::Reference)?;
        hot.flow_enthalpy_on(energy_card.reference())
            .map_err(HeaterError::Reference)?;
        let ua_w_per_k = self.area_m2 / (1.0 / self.clean_u_w_per_m2_k + resistance_m2_k_per_w);
        let no_flow = cold.is_empty() || hot.is_empty();
        let mut effectiveness = 0.0;
        let mut predicted_heat_to_cold_j = 0.0;
        if !no_flow && ua_w_per_k > 0.0 {
            let c_min = cold.heat_capacity_j_per_k.min(hot.heat_capacity_j_per_k);
            let c_max = cold.heat_capacity_j_per_k.max(hot.heat_capacity_j_per_k);
            let ratio = c_min / c_max;
            let ntu = ua_w_per_k / (c_min / interval_seconds as f64);
            effectiveness = if ntu.is_infinite() {
                1.0
            } else if ratio == 1.0 {
                ntu / (1.0 + ntu)
            } else {
                let difference = 1.0 - ratio;
                let removal = -expm1(-ntu * difference);
                if removal == 0.0 {
                    ntu / (1.0 + ratio * ntu)
                } else {
                    removal / (difference + ratio * removal)
                }
            };
            predicted_heat_to_cold_j =
                (effectiveness * c_min) * (hot.temperature_k - cold.temperature_k);
        }
        // The symmetric i64 domain permits applying both signs without
        // either a saturating cast or an unrepresentable opposite transfer.
        // numbers: exact
        if !predicted_heat_to_cold_j.is_finite()
            || predicted_heat_to_cold_j.abs() >= 9_223_372_036_854_775_808.0
        {
            return Err(HeaterError::ArithmeticOverflow);
        }
        let heat_to_cold_j = predicted_heat_to_cold_j.trunc() as i64;
        let cold_outlet = cold.add_heat(heat_to_cold_j)?;
        let hot_outlet = hot.add_heat(-heat_to_cold_j)?;
        self.in_box(cold_outlet)?;
        self.in_box(hot_outlet)?;
        let energy = audit_energy(
            energy_card,
            &EnergyStep {
                inlets: &[&cold, &hot],
                outlets: &[&cold_outlet, &hot_outlet],
                ..EnergyStep::default()
            },
        )
        .map_err(HeaterError::Energy)?;
        Ok(ExchangerRun {
            cold_outlet,
            hot_outlet,
            ua_w_per_k,
            effectiveness,
            predicted_heat_to_cold_j,
            heat_to_cold_j,
            no_flow,
            energy,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PreheatStage {
    pub card: ExchangerCard,
    pub hot_inlet: SensibleFlow,
    pub fouling_resistance_m2_k_per_w: f64,
}

#[derive(Debug)]
pub struct PreheatRun {
    pub crude_outlet: SensibleFlow,
    pub stages: Vec<ExchangerRun>,
    pub recovered_heat_j: i64,
    /// The whole train includes every hot input and its actual cooled return.
    pub energy: EnergyReceipt,
}

/// Execute exchanger groups in the supplied network order. Each group's
/// cold inlet is the actual output of the preceding group.
pub fn run_preheat(
    energy_card: &EnergyCard,
    crude: SensibleFlow,
    stages: &[PreheatStage],
    interval_seconds: u64,
) -> Result<PreheatRun, HeaterError> {
    if interval_seconds == 0 {
        return Err(HeaterError::ZeroInterval);
    }
    let mut crude_outlet = crude;
    let mut runs = Vec::with_capacity(stages.len());
    let mut recovered_heat_j = 0i64;
    for stage in stages {
        let run = stage.card.run(
            energy_card,
            crude_outlet,
            stage.hot_inlet,
            stage.fouling_resistance_m2_k_per_w,
            interval_seconds,
        )?;
        recovered_heat_j = recovered_heat_j
            .checked_add(run.heat_to_cold_j)
            .ok_or(HeaterError::ArithmeticOverflow)?;
        crude_outlet = run.cold_outlet;
        runs.push(run);
    }
    let mut inlets: Vec<&dyn FlowEnthalpyPort> = Vec::with_capacity(stages.len() + 1);
    inlets.push(&crude);
    inlets.extend(stages.iter().map(|s| &s.hot_inlet as &dyn FlowEnthalpyPort));
    let mut outlets: Vec<&dyn FlowEnthalpyPort> = Vec::with_capacity(runs.len() + 1);
    outlets.push(&crude_outlet);
    outlets.extend(runs.iter().map(|r| &r.hot_outlet as &dyn FlowEnthalpyPort));
    let energy = audit_energy(
        energy_card,
        &EnergyStep {
            inlets: &inlets,
            outlets: &outlets,
            ..EnergyStep::default()
        },
    )
    .map_err(HeaterError::Energy)?;
    Ok(PreheatRun {
        crude_outlet,
        stages: runs,
        recovered_heat_j,
        energy,
    })
}
