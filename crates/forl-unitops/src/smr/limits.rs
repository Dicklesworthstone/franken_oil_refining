//! What a reforming tube must not be asked for, though its gas would take it: a wall so hot that the steel gives way, and so little steam that carbon
//! settles on the catalyst (BD-117.1).
//!
//! - **The steel.** At red heat a tube under pressure stretches slowly until it breaks. Tubes are bought for 100,000 hours, so their wall may be as hot as
//!   the steel bears the stress of the pressure for that long ([`Rupture`]). The stress is the hoop stress in the middle of the wall. Heat that bends
//!   the tube, the weight of the catalyst and every start and stop come on top in a real furnace, and nothing here counts them.
//! - **The carbon.** Methane and carbon monoxide can both leave graphite behind, as CH4 = C + 2 H2 and as 2 CO = C + CO2. Once reforming and shift have
//!   come to rest, both say the same: whether the gas holds more carbon than graphite would ([`carbon_activity`] above 1). That is a limit by equilibrium.
//!   A catalyst that is poisoned or too hot at the wall can lay down carbon at less.

use super::kinetics::{BAR, RateLaw, after};
use super::tube::{Stream, Tubes};
use forl_qty::det;
use forl_thermo_bridge::gas::{GasError, REFERENCE_PRESSURE_PA};
use forl_thermo_bridge::records::{graphite, graphite_free_energy};
use forl_thermo_bridge::reforming::{PerGas, ReformingGas};

const HALVINGS: usize = 60;

/// The stress that breaks a steel after 100,000 hours, at two temperatures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rupture {
    /// Kelvin and pascal. The cooler one stands first and bears more.
    pub after_100_000_h: [[f64; 2]; 2],
}

impl Rupture {
    /// The hottest wall that lasts 100,000 hours under `pascal`. Between the two temperatures the logarithm of the stress falls along a line. Steel that
    /// would bear more than the hotter of them still gets no more than that, because nobody printed anything beyond.
    ///
    /// # Errors
    ///
    /// 106 if the stress is more than the steel bears at the cooler one.
    pub fn hottest_k(&self, pascal: f64) -> Result<f64, GasError> {
        let [[cool, strong], [hot, weak]] = self.after_100_000_h;
        if !(pascal > 0.0 && pascal <= strong) {
            return Err(GasError::OutsideDomain {
                variable: "stress in the wall of a tube (Pa)",
                value: pascal,
                supported: [0.0, strong],
            });
        }
        let share = det::ln(strong / pascal) / det::ln(strong / weak);
        Ok(cool + (hot - cool) * share.min(1.0))
    }
}

impl Tubes {
    /// The stress around the tube that `pascal` inside puts into the middle of its wall, when none is outside.
    pub fn hoop_pa(&self, pascal: f64) -> f64 {
        pascal * (self.outer_m + self.inner_m) / (2.0 * (self.outer_m - self.inner_m))
    }
}

/// The gas once reforming and shift are at rest at its temperature and pressure.
fn at_rest(law: &RateLaw, gas: &Stream) -> PerGas {
    let [ch4, co, co2, h2, h2o, _] = gas.kmol_h;
    let total: f64 = gas.kmol_h.iter().sum();
    let bar = gas.pascal / BAR;
    let [reforming, shift, _] = law.equilibrium;
    let half = |range: [f64; 2], too_far: &dyn Fn(f64) -> bool| {
        let [mut low, mut high] = range;
        for _ in 0..HALVINGS {
            let middle = (low + high) / 2.0;
            if too_far(middle) {
                high = middle;
            } else {
                low = middle;
            }
        }
        (low + high) / 2.0
    };
    // Every amount stays above zero between these ends.
    let shifted = |methane: f64| {
        let ends = [
            (-co2).max(-(h2 + 3.0 * methane)), // numbers: exact
            (co + methane).min(h2o - methane),
        ];
        let dioxide = half(ends, &|done| {
            let [_, co, co2, h2, h2o, _] = after(&gas.kmol_h, [methane, done]);
            co2 * h2 > shift * co * h2o
        });
        after(&gas.kmol_h, [methane, dioxide])
    };
    let ends = [
        (-(co + co2)).max(-(h2 + h2o) / 2.0).max(-(h2 + co) / 4.0), // numbers: exact
        ch4.min(h2o + co2),
    ];
    let methane = half(ends, &|done| {
        let [ch4, co, _, h2, h2o, _] = shifted(done);
        // Two moles more than before for each of methane.
        let each = bar / (total + 2.0 * done);
        co * h2 * h2 * h2 * each * each > reforming * ch4 * h2o
    });
    shifted(methane)
}

/// How much carbon this gas holds once reforming and shift have come to rest, over what it holds beside graphite. Above 1 it lays carbon down.
pub fn carbon_activity(gas: &ReformingGas, stream: &Stream) -> Result<f64, GasError> {
    let kelvin = stream.kelvin;
    let rest = at_rest(&RateLaw::at(gas, kelvin)?, stream);
    let total: f64 = rest.iter().sum();
    let [_, co, co2, ..] = rest.map(|flow| flow / total * stream.pascal / REFERENCE_PRESSURE_PA);
    let [_, monoxide, dioxide, ..] = gas.caloric(kelvin)?.gibbs_j;
    let solid = graphite_free_energy(kelvin).map_err(|_| GasError::OutsideDomain {
        variable: "graphite (K)",
        value: kelvin,
        supported: graphite().range_k(),
    })?;
    let rt = super::kinetics::GAS_CONSTANT * kelvin;
    Ok(det::exp(-(solid + dioxide - 2.0 * monoxide) / rt) * co * co / co2)
}
