//! One adiabatic bed. Removing sulfur heats the oil, and hotter oil reacts faster.
//!
//! The rate law is [`HdsKinetics`]. All heat stays in the oil and gas, so the temperature follows the sulfur removed on a
//! straight line, and [`AdiabaticBed::warming_k`] is its slope: the kelvins that removing all of it would give. The slope holds
//! everything that warms the bed with the sulfur, the saturation of aromatics included. It belongs to a feed, its gas and a
//! catalyst, and a plant's thermometers give it.
//!
//! Not here: quench between beds, hydrogen sulfide slowing the reaction, wetting and maldistribution.

use super::kinetics::{HdsKineticError, HdsKinetics, HydrotreaterConditions};
use forl_qty::det;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdiabaticBed {
    pub kinetics: HdsKinetics,
    /// Kelvins by which the bed would warm if all sulfur were removed.
    pub warming_k: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedStation {
    /// Share of the catalyst passed.
    pub depth: f64,
    pub temperature_k: f64,
    pub sulfur_ppmw: f64,
}

impl AdiabaticBed {
    /// Sends oil down the bed. `inlet.temperature_k` is that of the oil on top. The answer has a station at the top and one
    /// after each of `steps` equal parts of the catalyst. Every temperature in the bed must lie in the law's range.
    pub fn run(
        &self,
        inlet_sulfur_ppmw: f64,
        inlet: HydrotreaterConditions,
        steps: u32,
    ) -> Result<Vec<BedStation>, HdsKineticError> {
        if !self.warming_k.is_finite() || self.warming_k < 0.0 || steps == 0 {
            return Err(HdsKineticError::InvalidCard);
        }
        // Refuses what lies outside the law's range at the top.
        self.kinetics.evaluate(inlet_sulfur_ppmw, 0.0, inlet)?;
        let temperature = |left: f64| inlet.temperature_k + self.warming_k * (1.0 - left);
        let part = |left: f64, at: f64, share: f64| {
            let conditions = HydrotreaterConditions {
                temperature_k: temperature(at),
                ..inlet
            };
            match self.kinetics.log_exposure(0.0, conditions)? {
                Some(exposure) if left > 0.0 => {
                    let exposure = exposure + det::ln(share);
                    let retained = self
                        .kinetics
                        .log_retained(inlet_sulfur_ppmw * left, exposure)?;
                    Ok(left * det::exp(retained))
                }
                _ => Ok(left),
            }
        };
        let share = 1.0 / f64::from(steps);
        let mut left = 1.0;
        let mut stations = Vec::with_capacity(steps as usize + 1);
        for i in 0..=steps {
            stations.push(BedStation {
                depth: f64::from(i) * share,
                temperature_k: temperature(left),
                sulfur_ppmw: inlet_sulfur_ppmw * left,
            });
            // Each part is exact for one temperature, that of its middle.
            let middle = part(left, left, share / 2.0)?;
            left = part(left, middle, share)?;
        }
        let [_, hottest] = self.kinetics.domain().temperature_k;
        if stations[steps as usize].temperature_k > hottest {
            return Err(HdsKineticError::OutsideDomain);
        }
        Ok(stations)
    }
}
