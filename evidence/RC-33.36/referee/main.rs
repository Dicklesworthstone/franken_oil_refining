//! FrankenSim's own film and tube laws at the 55 points of the condenser of RC-33.36: prints `tests/fixtures/plant/condenser_reference.tsv`.
//!
//! numbers: exact. The points come from `condenser_runs.tsv`, whose path is the only argument, and the tube from `docs/twin.md`: 21.34 mm outside, 2.108 mm
//! thick, 3 m long, 24 in each pass, water at 5 bar. This program is kept under `evidence/RC-33.36`, not in the build: `fs-convection` brings FrankenSim's
//! finite elements with it, and `fs-exec` looks for `asupersync` in a folder beside FrankenSim's own. `build.sh` puts both in place.
//!
//! At each point the tube's outer face is taken a quarter of the way from the steam to the cold water, and the water at its inlet. That is no solution. It
//! is a place where both programs can be asked the same.
use fs_convection::{CorrelationId, CorrelationInputs, evaluate};
use fs_multiphase::condensation::{CondensationGeometryV1, CondensationModelV1};
use fs_qty::{Pressure, Temperature};
use fs_thermochem::water::if97::regions::If97FluidState;
use fs_thermochem::water::if97::{If97Region, If97State, saturation_pressure};
use fs_thermochem::water::transport::If97TransportState;

const OUTER_M: f64 = 0.021_34;
const INNER_M: f64 = OUTER_M - 2.0 * 0.002_108;
const LENGTH_M: f64 = 3.0;
const TUBES_A_PASS: f64 = 24.0;
const WATER_PA: f64 = 5.0e5;

fn main() {
    let path = std::env::args().nth(1).expect("the path of condenser_runs.tsv");
    let table = std::fs::read_to_string(path).unwrap();
    println!("campaign\tsource_row\twall_k\tfilm_w_m2_k\treynolds\tprandtl\tinside_w_m2_k");
    for line in table.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let [steam_c, water_m3_h, cold_c] = [2, 3, 4].map(|i| cells[i].parse::<f64>().unwrap());
        let (steam, cold) = (steam_c + 273.15, cold_c + 273.15);

        let wall = steam - (steam - cold) / 4.0;
        let pressure = saturation_pressure(Temperature::new(steam)).unwrap();
        let tube = CondensationGeometryV1::HorizontalCylinder { diameter_m: OUTER_M };
        let model = CondensationModelV1::pure_steam(pressure, tube).unwrap();
        let film = model.evaluate(Temperature::new(wall)).unwrap().film_htc_w_m2_k;

        let state = If97State::at_pressure_temperature(
            Pressure::new(WATER_PA),
            Temperature::new(cold),
            If97Region::Region1,
        )
        .unwrap();
        let moves = If97TransportState::from_state(If97FluidState::Gibbs(state)).unwrap();
        let viscosity = moves.dynamic_viscosity().value();
        let conductivity = moves.thermal_conductivity().value();
        let each = water_m3_h / 3600.0 * state.density().value() / TUBES_A_PASS;
        let reynolds = 4.0 * each / (std::f64::consts::PI * INNER_M * viscosity);
        let prandtl = viscosity * state.cp().value() / conductivity;
        // The card asks for the length to check its range. The number does not depend on it.
        let inputs =
            CorrelationInputs::forced(reynolds, prandtl).with_length_ratio(LENGTH_M / INNER_M);
        let nusselt = evaluate(CorrelationId::Gnielinski, inputs).unwrap().evidence().value;
        println!(
            "{}\t{}\t{wall:.6}\t{film:.6e}\t{reynolds:.6e}\t{prandtl:.6e}\t{:.6e}",
            cells[0],
            cells[1],
            nusselt * conductivity / INNER_M
        );
    }
}
