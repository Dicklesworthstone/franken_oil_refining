//! Lee–Kesler saturation-pressure cards (§16.5). Temperature is absolute K;
//! pressure is absolute Pa. See Lee and Kesler (1975), doi:10.1002/aic.690210313.
//! The caller supplies critical properties and the admitted temperature range.
use forl_qty::det::{exp, ln};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VaporPressureError {
    InvalidCriticalProperties,
    InvalidTemperatureRange,
    InvalidAcentricFactor,
    OutsideTemperatureRange,
    UnrepresentablePressure,
}

#[derive(Clone, Copy, Debug)]
pub struct LeeKeslerCard {
    critical_k: f64,
    critical_pa: f64,
    omega: f64,
    lower_k: f64,
    upper_k: f64,
}

// ln(Psat/Pc) = f0(Tr) + omega*f1(Tr).
fn coefficients(tr: f64) -> (f64, f64) {
    let tr2 = tr * tr;
    let tr6 = tr2 * tr2 * tr2;
    let log_tr = ln(tr);
    (
        5.92714 - 6.09648 / tr - 1.28862 * log_tr + 0.169347 * tr6,
        15.2518 - 15.6875 / tr - 13.4721 * log_tr + 0.43577 * tr6,
    )
}

impl LeeKeslerCard {
    /// Canonical numerical law and validity bounds for a consuming unit card.
    pub fn identity_bytes(&self) -> Vec<u8> {
        let mut bytes = b"forl.lee-kesler-card.provisional.v1".to_vec();
        for value in [
            self.critical_k,
            self.critical_pa,
            self.omega,
            self.lower_k,
            self.upper_k,
        ] {
            bytes.extend_from_slice(&value.to_bits().to_le_bytes());
        }
        bytes
    }

    pub fn new(
        critical_k: f64,
        critical_pa: f64,
        omega: f64,
        lower_k: f64,
        upper_k: f64,
    ) -> Result<Self, VaporPressureError> {
        if !critical_k.is_finite()
            || critical_k <= 0.0
            || !critical_pa.is_finite()
            || critical_pa <= 0.0
        {
            return Err(VaporPressureError::InvalidCriticalProperties);
        }
        if !(lower_k > 0.0 && lower_k <= upper_k && upper_k < critical_k) {
            return Err(VaporPressureError::InvalidTemperatureRange);
        }
        if !omega.is_finite() {
            return Err(VaporPressureError::InvalidAcentricFactor);
        }
        Ok(Self {
            critical_k,
            critical_pa,
            omega,
            lower_k,
            upper_k,
        })
    }

    /// Infer omega from the measured normal boiling point at 101325 Pa and
    /// supplied critical properties. The anchor must be inside the card.
    pub fn from_normal_boiling_point(
        critical_k: f64,
        critical_pa: f64,
        normal_boiling_k: f64,
        lower_k: f64,
        upper_k: f64,
    ) -> Result<Self, VaporPressureError> {
        let mut card = Self::new(critical_k, critical_pa, 0.0, lower_k, upper_k)?;
        let tr = card.reduced_temperature(normal_boiling_k)?;
        if critical_pa <= 101_325.0 {
            return Err(VaporPressureError::InvalidCriticalProperties);
        }
        let (f0, f1) = coefficients(tr);
        card.omega = (ln(101_325.0) - ln(critical_pa) - f0) / f1;
        if !card.omega.is_finite() {
            return Err(VaporPressureError::InvalidAcentricFactor);
        }
        Ok(card)
    }

    fn reduced_temperature(&self, kelvin: f64) -> Result<f64, VaporPressureError> {
        if !(self.lower_k..=self.upper_k).contains(&kelvin) {
            return Err(VaporPressureError::OutsideTemperatureRange);
        }
        Ok(kelvin / self.critical_k)
    }

    pub fn saturation_pressure_pa(&self, kelvin: f64) -> Result<f64, VaporPressureError> {
        let (f0, f1) = coefficients(self.reduced_temperature(kelvin)?);
        let pressure = self.critical_pa * exp(f0 + self.omega * f1);
        if !(pressure.is_finite() && pressure > 0.0 && pressure <= self.critical_pa) {
            return Err(VaporPressureError::UnrepresentablePressure);
        }
        Ok(pressure)
    }
}
