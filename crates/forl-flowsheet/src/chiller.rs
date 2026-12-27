//! What a small machine with pistons needs to lift the vapor of a boiling hydrocarbon to the pressure at which it condenses (RC-33.83).
//!
//! The law is that of Doughty and others, as Müller and others print it: the work of a machine without losses over the electricity from the wires, so the
//! motor is in it. It was set on two compressors in a laboratory, hydrocarbons in one of them. Neither says what a machine of a refinery's size needs.

use forl_unitops::network::det;
use forl_unitops::network::gas::GasError;

/// The law's coefficients `a0` to `a4` and the exponent for hydrocarbons. The text does not name the unit of its pressure: with kPa it returns the points that
/// it was set on, and with no other unit (`tests/cold.rs`).
/// numbers: published (`compressor/doughty` in tests/fixtures/plant/figures.tsv)
const LAW: [f64; 6] = [0.6462, 0.5798, 0.0012, 0.0012, 0.0077, 2.047];
/// The ratios of pressures and the pressures before the machine, Pa, that the law was set on.
/// numbers: published (`compressor/doughty/ratio_from`, `ratio_to`, `suction_from` and `suction_to`)
pub const RATIOS: [f64; 2] = [2.0, 18.0];
/// numbers: published (as above)
pub const SUCTION_PA: [f64; 2] = [50_000.0, 750_000.0];

/// Work without losses over electricity, between two pressures in Pa. `warmer_k` is how far the vapor comes above its boiling point.
pub fn efficiency(pascal: [f64; 2], warmer_k: f64) -> Result<f64, GasError> {
    let outside = |variable, value, supported| GasError::OutsideDomain {
        variable,
        value,
        supported,
    };
    let ratio = pascal[1] / pascal[0];
    if !(RATIOS[0]..=RATIOS[1]).contains(&ratio) {
        return Err(outside("ratio_of_pressures", ratio, RATIOS));
    }
    if !(SUCTION_PA[0]..=SUCTION_PA[1]).contains(&pascal[0]) {
        return Err(outside("suction_pa", pascal[0], SUCTION_PA));
    }
    if warmer_k.is_nan() || warmer_k < 0.0 {
        return Err(outside("superheat_k", warmer_k, [0.0, f64::INFINITY]));
    }
    let [best, lost, steep, warm, slower, power] = LAW;
    let rises = det::ln(ratio);
    let kilopascal = pascal[0] / 1e3; // numbers: exact
    Ok(best + warm * warmer_k
        - lost * det::exp(-slower * kilopascal * rises)
        - steep * det::exp(power * rises))
}
