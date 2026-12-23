//! A crude preheat exchanger with a deposit in its tubes, from its two inlets (§16.4, RC-33.6).
//!
//! Residue in the shell warms crude in the tubes, in counterflow. What the residue loses the crude gains. The deposit of
//! [`super::FoulingCard`] adds its resistance to that of the clean exchanger, and the conditions that make it grow come back with
//! every result, so a run is: exchange, advance the deposit, exchange again.
//!
//! What it leaves out: the clean coefficient is held, though it falls with the flow; the deposit narrows no tube; there is no
//! pressure drop, and nothing boils.
use super::FoulingConditions;
use forl_qty::det;
use std::f64::consts::PI;

/// Temperatures (K) for which the specific heat below is within about 5 percent of measurements: 32 to 750 °F.
/// numbers: published (National Bureau of Standards Miscellaneous Publication 97, 1929, p. 26)
pub const OIL_RANGE_K: [f64; 2] = [273.15, 672.04];
/// Specific gravities at 60 °F of the oils behind it.
/// numbers: published (the same page)
pub const OIL_GRAVITY: [f64; 2] = [0.75, 0.96];

/// An oil stream at an inlet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OilFlow {
    pub kelvin: f64,
    pub kg_s: f64,
    /// Specific gravity at 60/60 °F.
    pub gravity: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreheatExchanger {
    /// Outer area of the tubes that exchanges heat, m².
    pub area_m2: f64,
    /// Overall coefficient without a deposit, on that area, W/(m² K).
    pub clean_w_m2_k: f64,
    pub tubes_per_pass: f64,
    pub inner_m: f64,
    pub outer_m: f64,
    /// Of the hot crude in the tubes.
    pub density_kg_m3: f64,
    pub viscosity_m2_s: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Exchange {
    pub duty_w: f64,
    pub residue_out_k: f64,
    pub crude_out_k: f64,
    /// Heat that the residue lost less heat that the crude gained, W: rounding.
    pub leftover_w: f64,
    pub velocity_m_s: f64,
    /// At the crude's mean temperature, with a compatibility multiplier of one.
    pub conditions: FoulingConditions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreheatError {
    /// A size or property that is not positive and finite, or a residue that is not hotter than the crude.
    Invalid,
    /// A temperature or gravity outside [`OIL_RANGE_K`] and [`OIL_GRAVITY`], or tubes without turbulent flow.
    OutsideRange,
    NoConvergence,
}

impl PreheatError {
    pub fn refusal_code(self) -> u16 {
        match self {
            Self::Invalid => 902,
            Self::OutsideRange => 106,
            Self::NoConvergence => 107,
        }
    }
}

/// Specific heat of a petroleum oil, J/(kg K).
/// numbers: published (NBS Miscellaneous Publication 97, eq. 5, in Btu/(lb °F) and °F); 4,186.8 J/(kg K) per Btu/(lb °F) is exact
pub fn oil_heat(gravity: f64, kelvin: f64) -> f64 {
    let fahrenheit = 1.8 * (kelvin - 273.15) + 32.0;
    (0.388 + 0.000_45 * fahrenheit) / det::sqrt(gravity) * 4_186.8
}

/// Thermal conductivity of a petroleum oil, W/(m K), within about 10 percent.
/// numbers: published (the same, eq. 4, in Btu/(h ft²) per °F/in); 0.144 227 9 W/(m K) per that unit is exact
pub fn oil_conductivity(gravity: f64, kelvin: f64) -> f64 {
    0.813 / gravity * (1.0 - 0.000_3 * 1.8 * (kelvin - 273.15)) * 0.144_227_9
}

impl PreheatExchanger {
    pub fn exchange(
        &self,
        residue: OilFlow,
        crude: OilFlow,
        deposit_m2_k_w: f64,
    ) -> Result<Exchange, PreheatError> {
        let sizes = [
            self.area_m2,
            self.clean_w_m2_k,
            self.tubes_per_pass,
            self.inner_m,
            self.outer_m - self.inner_m,
            self.density_kg_m3,
            self.viscosity_m2_s,
            residue.kg_s,
            crude.kg_s,
            residue.kelvin - crude.kelvin,
        ];
        if sizes.iter().any(|x| !(x.is_finite() && *x > 0.0))
            || !(deposit_m2_k_w.is_finite() && deposit_m2_k_w >= 0.0)
        {
            return Err(PreheatError::Invalid);
        }
        let known = |flow: OilFlow| {
            (OIL_RANGE_K[0]..=OIL_RANGE_K[1]).contains(&flow.kelvin)
                && (OIL_GRAVITY[0]..=OIL_GRAVITY[1]).contains(&flow.gravity)
        };
        if !known(residue) || !known(crude) {
            return Err(PreheatError::OutsideRange);
        }
        let ua = self.area_m2 / (1.0 / self.clean_w_m2_k + deposit_m2_k_w);
        let gap = residue.kelvin - crude.kelvin;
        // The heats are linear in temperature, so the heat at the mean temperature gives the exact enthalpy between two.
        let heat = |flow: OilFlow, out: f64| {
            flow.kg_s * oil_heat(flow.gravity, 0.5 * (flow.kelvin + out)) // numbers: exact
        };
        let (mut residue_out, mut crude_out) = (residue.kelvin, crude.kelvin);
        for _ in 0..200 {
            let (hot, cold) = (heat(residue, residue_out), heat(crude, crude_out));
            let x = ua * (1.0 / cold - 1.0 / hot);
            // At equal capacities the quotient is 0/0; its limit is the plain series of two resistances.
            let duty = if x.abs() < 1e-9 {
                gap / (1.0 / hot + 1.0 / ua) // numbers: solver
            } else {
                let e = det::exp(x);
                gap * (1.0 - e) / (1.0 / hot - e / cold)
            };
            let next = (residue.kelvin - duty / hot, crude.kelvin + duty / cold);
            let moved = (next.0 - residue_out).abs() + (next.1 - crude_out).abs();
            (residue_out, crude_out) = next;
            if moved < 1e-10 {
                // numbers: solver
                return self.film(residue, crude, duty, (residue_out, crude_out));
            }
        }
        Err(PreheatError::NoConvergence)
    }

    /// Gnielinski's law for turbulent flow in a smooth tube, with the friction law, the range and the citation of FrankenSim's
    /// `fs-convection` card "convection.gnielinski".
    /// numbers: published (Gnielinski, International Chemical Engineering 16 (1976) 359)
    fn film(
        &self,
        residue: OilFlow,
        crude: OilFlow,
        duty_w: f64,
        (residue_out_k, crude_out_k): (f64, f64),
    ) -> Result<Exchange, PreheatError> {
        let bulk = 0.5 * (crude.kelvin + crude_out_k); // numbers: exact
        let bore = self.tubes_per_pass * PI / 4.0 * self.inner_m * self.inner_m;
        let velocity = crude.kg_s / (self.density_kg_m3 * bore);
        let reynolds = velocity * self.inner_m / self.viscosity_m2_s;
        if !(3_000.0..=5.0e6).contains(&reynolds) {
            return Err(PreheatError::OutsideRange);
        }
        let conductivity = oil_conductivity(crude.gravity, bulk);
        let density_heat = self.density_kg_m3 * oil_heat(crude.gravity, bulk);
        let prandtl = density_heat * self.viscosity_m2_s / conductivity;
        let root = 0.79 * det::ln(reynolds) - 1.64;
        let eighth = 1.0 / (8.0 * root * root);
        let bend = det::exp(det::ln(prandtl) * 2.0 / 3.0) - 1.0;
        let nusselt =
            eighth * (reynolds - 1_000.0) * prandtl / (1.0 + 12.7 * det::sqrt(eighth) * bend);
        let film = nusselt * conductivity / self.inner_m;
        let flux = duty_w / self.area_m2 * self.outer_m / self.inner_m;
        let lost = residue.kg_s
            * oil_heat(residue.gravity, 0.5 * (residue.kelvin + residue_out_k)) // numbers: exact
            * (residue.kelvin - residue_out_k);
        let gained = crude.kg_s * oil_heat(crude.gravity, bulk) * (crude_out_k - crude.kelvin);
        Ok(Exchange {
            duty_w,
            residue_out_k,
            crude_out_k,
            leftover_w: lost - gained,
            velocity_m_s: velocity,
            conditions: FoulingConditions {
                reynolds,
                prandtl,
                bulk_temperature_k: bulk,
                wall_temperature_k: bulk + flux / film,
                wall_shear_pa: eighth * self.density_kg_m3 * velocity * velocity,
                compatibility_multiplier: 1.0,
            },
        })
    }
}
