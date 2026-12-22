//! Steam reforming and water-gas shift on nickel: the rate law of Xu and Froment (AIChE Journal 35, 88, 1989).
//!
//! The constants are Table 3 ("Catalyst-1") and Table 4 of the manuscript doi:10.1016/j.ijhydene.2020.11.071. Two other
//! prints agree with them: Table 2 of Energies 2020, 13, 2624, and Table 6 of Korean Chemical Engineering Research 2018,
//! 56(6), except that there the shift constant is a hundred times off, the factor between bar and kilopascal.
//!
//! Xu and Froment measured reforming at 773 to 848 K and 3 to 15 bar, and the shift at 573 to 673 K and up to 10 bar. A
//! furnace tube is hotter and at higher pressure, so there the law is extrapolated. `tests/plant_furnace.rs` shows how
//! little the tube's outlet depends on it.

use forl_qty::det;
use forl_thermo_bridge::gas::{GasError, REFERENCE_PRESSURE_PA};
use forl_thermo_bridge::reforming::{PerGas, ReformingGas};

pub(super) const GAS_CONSTANT: f64 = 8.314_462_618; // numbers: exact
pub(super) const BAR: f64 = 1.0e5;

/// CH4 + H2O = CO + 3 H2, CO + H2O = CO2 + H2, CH4 + 2 H2O = CO2 + 4 H2: in mol bar^½/(kg s), mol/(kg s bar) and
/// mol bar^½/(kg s); then J/mol.
// numbers: published (Xu and Froment 1989, in Maqbool et al. 2021, Table 3)
const RATES: [[f64; 2]; 3] = [
    [1.17e15, 240_100.0],
    [5.43e5, 67_130.0],
    [2.83e14, 243_900.0],
];
/// Of methane, carbon monoxide and hydrogen in 1/bar, and of steam without a unit; then J/mol.
// numbers: published (Xu and Froment 1989, in Maqbool et al. 2021, Table 4)
const ADSORPTION: [[f64; 2]; 4] = [
    [6.65e-4, -38_280.0],
    [8.23e-5, -70_650.0],
    [6.12e-9, -82_900.0],
    [1.77e5, 88_680.0],
];

/// What one mole of methane consumed (first row) or of carbon dioxide made (second) does to each gas. Every mixture of the
/// three reactions is a sum of these two.
// numbers: exact
pub const CHANGES: [PerGas; 2] = [
    [-1.0, 1.0, 0.0, 3.0, -1.0, 0.0],
    [0.0, -1.0, 1.0, 1.0, -1.0, 0.0],
];

/// The gas after `done` moles of each of [`CHANGES`].
pub(super) fn after(gas: &PerGas, done: [f64; 2]) -> PerGas {
    std::array::from_fn(|i| gas[i] + done[0] * CHANGES[0][i] + done[1] * CHANGES[1][i])
}

/// The rate law at one temperature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RateLaw {
    rates: [f64; 3],
    adsorption: [f64; 4],
    /// In bar.
    pub equilibrium: [f64; 3],
}

impl RateLaw {
    pub fn at(gas: &ReformingGas, kelvin: f64) -> Result<Self, GasError> {
        let gibbs = gas.caloric(kelvin)?.gibbs_j;
        let rt = GAS_CONSTANT * kelvin;
        let arrhenius = |[factor, energy]: [f64; 2]| factor * det::exp(-energy / rt);
        let [methane, dioxide] =
            CHANGES.map(|change| change.iter().zip(&gibbs).map(|(n, g)| n * g).sum::<f64>());
        let squared = (REFERENCE_PRESSURE_PA / BAR) * (REFERENCE_PRESSURE_PA / BAR);
        Ok(Self {
            rates: RATES.map(arrhenius),
            adsorption: ADSORPTION.map(arrhenius),
            // The first and third reactions make two moles more than they take. The shift makes none.
            equilibrium: [
                det::exp(-methane / rt) * squared,
                det::exp(-dioxide / rt),
                det::exp(-(methane + dioxide) / rt) * squared,
            ],
        })
    }

    /// Methane consumed and carbon dioxide made, in mol per second and kilogram of catalyst, at these partial pressures in
    /// bar. The law divides by hydrogen: a gas without any has no rate.
    pub fn made(&self, bar: &PerGas) -> [f64; 2] {
        let [ch4, co, co2, h2, h2o, _] = *bar;
        let [k1, k2, k3] = self.rates;
        let [on_ch4, on_co, on_h2, on_h2o] = self.adsorption;
        let covered = 1.0 + on_co * co + on_h2 * h2 + on_ch4 * ch4 + on_h2o * h2o / h2;
        let root = det::sqrt(h2);
        let cube = h2 * h2 * h2;
        let to_monoxide = k1 / (h2 * h2 * root) * (ch4 * h2o - cube * co / self.equilibrium[0]);
        let shift = k2 / h2 * (co * h2o - h2 * co2 / self.equilibrium[1]);
        let to_dioxide =
            k3 / (cube * root) * (ch4 * h2o * h2o - cube * h2 * co2 / self.equilibrium[2]);
        [to_monoxide + to_dioxide, shift + to_dioxide].map(|rate| rate / (covered * covered))
    }
}
