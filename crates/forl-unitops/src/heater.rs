//! Preheat and furnace energy on one declared formation reference (§16.4–§16.5).
use forl_balance::energy::{EnergyCard, EnergyError, EnergyReceipt, EnergyStep, audit_energy};
use forl_stream::energy::{EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort};
use forl_thermo_bridge::TotalEnthalpy;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeaterError {
    InvalidTemperature,
    InvalidHeatCapacity,
    EmptyFlowEnthalpy,
    InvalidEfficiency,
    InvalidEnvelope,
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
