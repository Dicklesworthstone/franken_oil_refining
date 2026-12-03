//! Weather-dependent cooling capacity on a characterized sensible segment.
//!
//! The supplied approach sets the cooling-water supply temperature. The existing
//! countercurrent exchanger supplies the UA/heat-capacity limit; water-return,
//! process-temperature and rated-duty limits bound it further. This module only
//! calculates capacity. The network adapter transfers heat between actual
//! inventories and reports unmet duty. No cooling water, heat sink, IF97 state
//! or two-phase condenser model is inferred from this characterization.

use crate::heater::{ExchangerCard, HeaterError, SensibleFlow};
use forl_balance::energy::EnergyCard;
use forl_stream::energy::{EnergyReferenceMismatch, FlowEnthalpyPort};
use forl_thermo_bridge::{FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy, TotalEnthalpy};
use forl_types::{Digest32, Encoder};

/// Supplied characterization. Temperature ranges are inclusive, in kelvin.
/// `maximum_transfer_w` is a rate; capacities returned by `capacity` cover the
/// complete accounting interval and therefore also depend on actual flow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoolingWaterParameters {
    pub area_m2: f64,
    pub clean_u_w_per_m2_k: f64,
    pub wet_bulb_temperature_k: [f64; 2],
    pub approach_k: f64,
    pub process_temperature_k: [f64; 2],
    pub maximum_return_temperature_k: f64,
    pub maximum_transfer_w: u64,
}

/// Weather and slow fouling state arrive from the caller, never a clock or RNG.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoolingWaterOperation {
    pub wet_bulb_temperature_k: f64,
    pub fouling_resistance_m2_k_per_w: f64,
    pub interval_seconds: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CoolingWaterCapacity {
    pub supply_temperature_k: f64,
    pub ua_w_per_k: f64,
    pub effectiveness: f64,
    /// Continuous useful-cooling prediction before toward-zero joule
    /// quantization. It is zero when no positive temperature head exists.
    pub predicted_exchange_heat_j: f64,
    pub exchanger_limit_j: u64,
    pub water_return_limit_j: u64,
    pub process_temperature_limit_j: u64,
    pub rated_limit_j: u64,
    pub maximum_heat_j: u64,
    pub no_process_flow: bool,
    pub no_cooling_water: bool,
    pub no_temperature_head: bool,
}

#[derive(Debug, PartialEq)]
pub enum CoolingWaterError {
    InvalidParameters,
    InvalidOperation,
    OutsideWeatherDomain,
    OutsideProcessDomain,
    SupplyTemperatureMismatch { expected_k: f64, actual_k: f64 },
    Overflow,
    Heater(HeaterError),
}

impl CoolingWaterError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidParameters | Self::InvalidOperation => Some(902),
            Self::OutsideWeatherDomain
            | Self::OutsideProcessDomain
            | Self::SupplyTemperatureMismatch { .. } => Some(106),
            Self::Overflow => Some(102),
            Self::Heater(error) => error.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Heater(HeaterError::Reference(_)) => Some(EnergyReferenceMismatch::SUBCASE),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Heater(HeaterError::Reference(_)) => "forl-stream",
            Self::Heater(HeaterError::Energy(_)) => "forl-balance",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for CoolingWaterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for CoolingWaterError {}

#[derive(Clone, Debug)]
pub struct CoolingWaterCard {
    parameters: CoolingWaterParameters,
    exchanger: ExchangerCard,
    digest: Digest32,
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn ordered(range: [f64; 2]) -> bool {
    range.into_iter().all(positive) && range[0] <= range[1]
}

fn floor_joules(value: f64) -> Result<u64, CoolingWaterError> {
    if value.is_finite() && value >= 0.0 && value < 9_223_372_036_854_775_808.0 {
        Ok(value.trunc() as u64)
    } else {
        Err(CoolingWaterError::Overflow)
    }
}

impl CoolingWaterCard {
    pub fn new(parameters: CoolingWaterParameters) -> Result<Self, CoolingWaterError> {
        let p = parameters;
        if !ordered(p.wet_bulb_temperature_k)
            || !ordered(p.process_temperature_k)
            || !p.approach_k.is_finite()
            || p.approach_k < 0.0
            || !positive(p.maximum_return_temperature_k)
            || !positive(p.wet_bulb_temperature_k[1] + p.approach_k)
            || p.wet_bulb_temperature_k[1] + p.approach_k > p.maximum_return_temperature_k
            || p.maximum_transfer_w > i64::MAX as u64
        {
            return Err(CoolingWaterError::InvalidParameters);
        }
        let exchanger = ExchangerCard::new(
            p.area_m2,
            p.clean_u_w_per_m2_k,
            p.process_temperature_k[0].min(p.wet_bulb_temperature_k[0] + p.approach_k),
            p.process_temperature_k[1].max(p.maximum_return_temperature_k),
        )
        .map_err(CoolingWaterError::Heater)?;
        let mut bytes = Encoder::new();
        for value in [
            p.area_m2,
            p.clean_u_w_per_m2_k,
            p.wet_bulb_temperature_k[0],
            p.wet_bulb_temperature_k[1],
            p.approach_k,
            p.process_temperature_k[0],
            p.process_temperature_k[1],
            p.maximum_return_temperature_k,
        ] {
            bytes.field(&value.to_bits().to_le_bytes());
        }
        bytes.field(&p.maximum_transfer_w.to_le_bytes());
        Ok(Self {
            parameters,
            exchanger,
            digest: Digest32::of(
                "forl.cooling-water-card.provisional.v1",
                &bytes.into_bytes(),
            ),
        })
    }

    pub fn parameters(&self) -> CoolingWaterParameters {
        self.parameters
    }

    pub fn configuration_digest(&self) -> Digest32 {
        self.digest
    }

    pub fn supply_temperature_k(&self, wet_bulb_k: f64) -> Result<f64, CoolingWaterError> {
        if !(self.parameters.wet_bulb_temperature_k[0]..=self.parameters.wet_bulb_temperature_k[1])
            .contains(&wet_bulb_k)
        {
            return Err(CoolingWaterError::OutsideWeatherDomain);
        }
        Ok(wet_bulb_k + self.parameters.approach_k)
    }

    /// Capacity on actual interval heat capacities. The water state must be the
    /// declared weather-dependent supply, not a hot return silently reset to it.
    /// Reverse heat flow is not useful cooling: at zero/negative temperature
    /// head the service bypasses and has exactly zero available cooling.
    pub fn capacity(
        &self,
        energy_card: &EnergyCard,
        process: SensibleFlow,
        cooling_water: SensibleFlow,
        operation: CoolingWaterOperation,
    ) -> Result<CoolingWaterCapacity, CoolingWaterError> {
        let p = self.parameters;
        let op = operation;
        if op.interval_seconds == 0
            || !op.fouling_resistance_m2_k_per_w.is_finite()
            || op.fouling_resistance_m2_k_per_w < 0.0
        {
            return Err(CoolingWaterError::InvalidOperation);
        }
        let supply = self.supply_temperature_k(op.wet_bulb_temperature_k)?;
        if cooling_water.temperature_k() != supply {
            return Err(CoolingWaterError::SupplyTemperatureMismatch {
                expected_k: supply,
                actual_k: cooling_water.temperature_k(),
            });
        }
        if !(p.process_temperature_k[0]..=p.process_temperature_k[1])
            .contains(&process.temperature_k())
        {
            return Err(CoolingWaterError::OutsideProcessDomain);
        }
        let rated_limit_j = p
            .maximum_transfer_w
            .checked_mul(op.interval_seconds)
            .filter(|amount| *amount <= i64::MAX as u64)
            .ok_or(CoolingWaterError::Overflow)?;
        let no_temperature_head = process.temperature_k() <= supply;
        let reference = energy_card.reference();
        for inlet in [process, cooling_water] {
            inlet
                .flow_enthalpy_on(reference)
                .map_err(|error| CoolingWaterError::Heater(HeaterError::Reference(error)))?;
        }
        // The exchanger also applies its entire trial duty to its input totals.
        // That uncapped trial can overflow a real formation offset even when the
        // rated/temperature-capped transfer is representable. Thermal capacity
        // depends on temperatures and heat capacities, not those offsets: use
        // private zero-offset trials only after checking BOTH actual references.
        // None of these trial states is returned as a physical stream. Only the
        // adapter applies the final capped duty to the actual inlet enthalpies.
        let zero = TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(reference, 0),
            SensibleEnthalpy::on_reference(reference, 0),
            ResidualEnthalpy::on_reference(reference, 0),
            reference,
        )
        .map_err(|_| CoolingWaterError::Overflow)?;
        let trial_water = SensibleFlow::new(
            reference,
            supply,
            cooling_water.heat_capacity_j_per_k(),
            zero,
        )
        .map_err(CoolingWaterError::Heater)?;
        // A colder process needs no cooling. Use a zero-driving-force trial so
        // an unused reverse duty cannot overflow or influence service capacity.
        let trial_process = SensibleFlow::new(
            reference,
            process.temperature_k().max(supply),
            process.heat_capacity_j_per_k(),
            zero,
        )
        .map_err(CoolingWaterError::Heater)?;
        let exchange = self
            .exchanger
            .run(
                energy_card,
                trial_water,
                trial_process,
                op.fouling_resistance_m2_k_per_w,
                op.interval_seconds,
            )
            .map_err(CoolingWaterError::Heater)?;
        let exchanger_limit_j = u64::try_from(exchange.heat_to_cold_j.max(0))
            .map_err(|_| CoolingWaterError::Overflow)?;
        let water_return_limit_j = floor_joules(
            cooling_water.heat_capacity_j_per_k() * (p.maximum_return_temperature_k - supply),
        )?;
        let process_temperature_limit_j = floor_joules(
            process.heat_capacity_j_per_k()
                * (process.temperature_k() - p.process_temperature_k[0]),
        )?;
        Ok(CoolingWaterCapacity {
            supply_temperature_k: supply,
            ua_w_per_k: exchange.ua_w_per_k,
            effectiveness: exchange.effectiveness,
            predicted_exchange_heat_j: exchange.predicted_heat_to_cold_j,
            exchanger_limit_j,
            water_return_limit_j,
            process_temperature_limit_j,
            rated_limit_j,
            maximum_heat_j: exchanger_limit_j
                .min(water_return_limit_j)
                .min(process_temperature_limit_j)
                .min(rated_limit_j),
            no_process_flow: process.is_empty(),
            no_cooling_water: cooling_water.is_empty(),
            no_temperature_head,
        })
    }
}
