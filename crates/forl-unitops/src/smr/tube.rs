//! The tubes of a reforming furnace: how much heat the gas takes up from walls of a given temperature, and what it becomes.
//!
//! One gas stream, mixed across the tube, runs down through the catalyst. Heat passes the metal and the film at the wall;
//! the pellets react as [`super::pellet`] solves them; pressure falls by Ergun's equation. The enthalpy balance is closed
//! at every step, so no heat is lost to the method. No number in here is fitted to a plant.
//!
//! - Film at the wall: Leva and Grummer for gases heated in packed tubes, h D/k = 0.813 exp(-6 d/D) (d G/μ)^0.9, for
//!   100 ≤ d G/μ ≤ 10,000 and d/D < 0.35, as UCRL-15521 volume 2 prints it in Table 2.1-2 (OSTI 6231307). Outside, the tube
//!   refuses 106. A ring counts with its outer diameter. The table has one more factor, f1, which it does not explain and
//!   which is left out here.
//! - Pressure: Ergun, with six times the volume over the surface as the diameter.
//! - Rates: [`super::kinetics`], extrapolated in temperature and pressure.
//!
//! The wall temperature is an input. The flames, the flue gas and the way they share heat among the tubes are not here.

use super::kinetics::{BAR, GAS_CONSTANT, RateLaw, after};
use super::pellet::{Pellet, PelletSolver};
use forl_qty::det;
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::reforming::{PerGas, ReformingGas, TEMPERATURE_RANGE_K};
use std::f64::consts::PI;

pub const REYNOLDS_RANGE: [f64; 2] = [100.0, 10_000.0];
pub const DIAMETER_RATIO_RANGE: [f64; 2] = [0.0, 0.35]; // numbers: published (UCRL-15521 vol. 2, Table 2.1-2)
/// Moles per second in one kmol/h.
const PER_HOUR: f64 = 1.0 / 3.6; // numbers: exact
const ITERATIONS: usize = 30;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tubes {
    pub count: f64,
    /// Filled and heated.
    pub length_m: f64,
    pub inner_m: f64,
    pub outer_m: f64,
    /// Conductivity of the metal, W/(m K).
    pub metal: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Packing {
    pub pellet: Pellet,
    /// Outer diameter of a ring.
    pub outer_m: f64,
    /// Share of the tube between the pellets.
    pub void: f64,
}

/// Gas in all tubes together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stream {
    pub kelvin: f64,
    pub pascal: f64,
    pub kmol_h: PerGas,
}

/// The gas at one depth, and what drives it there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    pub depth_m: f64,
    pub stream: Stream,
    /// Taken up by all tubes from the top down to here, in watts.
    pub heat_w: f64,
    /// Per square meter of inner wall, in W/m².
    pub flux: f64,
    /// Of the film, and of film and metal together, in W/(m² K) of inner wall.
    pub film: f64,
    pub overall: f64,
    pub reynolds: f64,
    pub effectiveness: f64,
}

impl Station {
    /// Kelvins by which the gas is hotter than the temperature at which its methane, steam, hydrogen and carbon monoxide
    /// would be in equilibrium.
    pub fn short_of_equilibrium_k(&self, gas: &ReformingGas) -> Result<f64, GasError> {
        let total: f64 = self.stream.kmol_h.iter().sum();
        let bar = |flow: f64| flow / total * self.stream.pascal / BAR;
        let [ch4, co, _, h2, h2o, _] = self.stream.kmol_h.map(bar);
        let quotient = h2 * h2 * h2 * co / (ch4 * h2o);
        let [mut low, mut high] = TEMPERATURE_RANGE_K;
        while high - low > 1e-9 {
            let middle = (low + high) / 2.0;
            if RateLaw::at(gas, middle)?.equilibrium[0] < quotient {
                low = middle;
            } else {
                high = middle;
            }
        }
        Ok(self.stream.kelvin - low)
    }
}

/// Refuses a value that is not above the first bound and at most the second.
fn check(variable: &'static str, value: f64, supported: [f64; 2]) -> Result<(), GasError> {
    if value > supported[0] && value <= supported[1] {
        return Ok(());
    }
    Err(GasError::OutsideDomain {
        variable,
        value,
        supported,
    })
}

fn dot(a: &PerGas, b: &PerGas) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Methane consumed, carbon dioxide made, heat taken up and pressure, each over [`Furnace::scales`].
type State = [f64; 4];

fn moved(from: &State, by: f64, along: &State) -> State {
    std::array::from_fn(|i| from[i] + by * along[i])
}

struct Furnace<'a, W> {
    gas: &'a ReformingGas,
    tubes: Tubes,
    packing: Packing,
    feed: Stream,
    wall_k: W,
    scales: State,
    feed_w: f64,
    /// Through one square meter of empty tube, kg/(m² s).
    mass_flux: f64,
    /// In a meter of all tubes together.
    catalyst_kg_m: f64,
    solver: PelletSolver,
}

impl<W: Fn(f64) -> f64> Furnace<'_, W> {
    /// The temperature at which these flows carry `heat_w`.
    fn kelvin(&self, flows: &PerGas, heat_w: f64, mut kelvin: f64) -> Result<f64, GasError> {
        for _ in 0..ITERATIONS {
            let at = self.gas.caloric(kelvin)?;
            let miss = heat_w - dot(flows, &at.enthalpy_j) * PER_HOUR;
            let step = miss / (dot(flows, &at.heat_capacity_j_k) * PER_HOUR);
            kelvin += step.clamp(-100.0, 100.0);
            if step.abs() < 1e-10 * kelvin {
                return Ok(kelvin);
            }
        }
        Err(GasError::NoConvergence {
            iterations: ITERATIONS,
        })
    }

    /// The gas in `state`, and how fast that state changes per meter.
    fn station(
        &mut self,
        depth_m: f64,
        state: &State,
        near_k: f64,
    ) -> Result<(Station, State), GasError> {
        let [methane, dioxide, heat_w, pascal] = std::array::from_fn(|i| state[i] * self.scales[i]);
        let kmol_h = after(&self.feed.kmol_h, [methane, dioxide]);
        let kelvin = self.kelvin(&kmol_h, self.feed_w + heat_w, near_k)?;
        let property = self.gas.transport(kelvin, pascal, &kmol_h)?;

        let ring = self.packing.outer_m;
        let bore = self.tubes.inner_m;
        let reynolds = ring * self.mass_flux / property.viscosity;
        check("Reynolds number", reynolds, REYNOLDS_RANGE)?;
        // numbers: published (Leva and Grummer, in UCRL-15521 vol. 2, Table 2.1-2)
        let film = 0.813 * property.conductivity / bore
            * det::exp(0.9 * det::ln(reynolds) - 6.0 * ring / bore);
        let metal = bore / 2.0 / self.tubes.metal * det::ln(self.tubes.outer_m / bore);
        let overall = 1.0 / (1.0 / film + metal);
        let flux = overall * ((self.wall_k)(depth_m) - kelvin);

        let law = RateLaw::at(self.gas, kelvin)?;
        let pellet = self.solver.rate(self.gas, &law, kelvin, pascal, &kmol_h)?;

        let kilograms_mol = dot(&kmol_h, &self.gas.molar_mass()) / kmol_h.iter().sum::<f64>();
        let density = pascal * kilograms_mol / (GAS_CONSTANT * kelvin);
        let size = 6.0 * self.packing.pellet.depth_m; // numbers: exact
        let void = self.packing.void;
        let solid = 1.0 - void;
        let viscous = 150.0 * solid * property.viscosity / size; // numbers: published (Ergun, in Aguirre 2017, eq. 3.8)
        let falls = solid / (void * void * void) * self.mass_flux / density / size
            * (viscous + 1.75 * self.mass_flux); // numbers: published (Ergun, in Aguirre 2017, eq. 3.8)

        let change = [
            pellet.made[0] * self.catalyst_kg_m / PER_HOUR,
            pellet.made[1] * self.catalyst_kg_m / PER_HOUR,
            flux * PI * bore * self.tubes.count,
            -falls,
        ];
        let station = Station {
            depth_m,
            stream: Stream {
                kelvin,
                pascal,
                kmol_h,
            },
            heat_w,
            flux,
            film,
            overall,
            reynolds,
            effectiveness: pellet.effectiveness,
        };
        let slope = std::array::from_fn(|i| change[i] / self.scales[i]);
        Ok((station, slope))
    }

    /// The gas and the slope at the end of an implicit step: slope = f(base + step · slope).
    fn implicit(
        &mut self,
        depth_m: f64,
        base: &State,
        step: f64,
        near_k: f64,
        mut slope: State,
    ) -> Result<(Station, State), GasError> {
        const NUDGE: f64 = 1e-6;
        let at = moved(base, step, &slope);
        let (mut station, mut found) = self.station(depth_m, &at, near_k)?;
        let mut matrix = [[0.0; 4]; 4];
        for column in 0..4 {
            let mut other = at;
            other[column] += NUDGE;
            let (_, changed) = self.station(depth_m, &other, station.stream.kelvin)?;
            for (row, line) in matrix.iter_mut().enumerate() {
                line[column] = -step * (changed[row] - found[row]) / NUDGE;
            }
            matrix[column][column] += 1.0;
        }
        for _ in 0..ITERATIONS {
            let change = solve(matrix, std::array::from_fn(|i| found[i] - slope[i]));
            slope = moved(&slope, 1.0, &change);
            let at = moved(base, step, &slope);
            (station, found) = self.station(depth_m, &at, station.stream.kelvin)?;
            if change.iter().all(|x| (step * x).abs() < 1e-10) {
                return Ok((station, slope));
            }
        }
        Err(GasError::NoConvergence {
            iterations: ITERATIONS,
        })
    }
}

/// Gauss elimination with the largest pivot of each column.
fn solve(mut m: [[f64; 4]; 4], mut b: State) -> State {
    for i in 0..4 {
        for row in i + 1..4 {
            if m[row][i].abs() > m[i][i].abs() {
                m.swap(row, i);
                b.swap(row, i);
            }
        }
        for row in i + 1..4 {
            let factor = m[row][i] / m[i][i];
            for column in i..4 {
                m[row][column] -= factor * m[i][column];
            }
            b[row] -= factor * b[i];
        }
    }
    for i in (0..4).rev() {
        let known: f64 = (i + 1..4).map(|j| m[i][j] * b[j]).sum();
        b[i] = (b[i] - known) / m[i][i];
    }
    b
}

/// Sends `feed` down through tubes whose outer wall has the temperature `wall_k` at each depth in meters. The answer has a
/// station at the top and one after each of `steps` steps, which grow downward because the gas changes fastest at the top.
pub fn run_tubes(
    gas: &ReformingGas,
    tubes: Tubes,
    packing: Packing,
    feed: Stream,
    wall_k: impl Fn(f64) -> f64,
    steps: usize,
) -> Result<Vec<Station>, GasError> {
    /// 1 - 1/√2: two implicit stages of this weight are second-order and damp what is fast.
    const WEIGHT: f64 = 0.292_893_218_813_452_5; // numbers: exact
    let pellet = packing.pellet;
    for (variable, value, high) in [
        ("tube count", tubes.count, 1e6),
        ("tube length (m)", tubes.length_m, 100.0),
        ("tube outer diameter (m)", tubes.outer_m, 1.0),
        ("tube inner diameter (m)", tubes.inner_m, tubes.outer_m),
        ("metal conductivity", tubes.metal, 1e3),
        ("void between pellets", packing.void, 0.99), // numbers: solver
        ("pellet depth (m)", pellet.depth_m, packing.outer_m),
        ("pellet density (kg/m3)", pellet.density_kg_m3, 2e4), // numbers: solver
        ("pellet porosity", pellet.porosity, 1.0),
        ("pellet tortuosity", pellet.tortuosity, 100.0),
        ("pore radius (m)", pellet.pore_radius_m, 1e-3),
        ("catalyst activity", pellet.activity, 1e6),
        ("steps", steps as f64, 1e5),
        // Methane sets the scale of the unknowns, and the rate law divides by hydrogen.
        ("methane fed (kmol/h)", feed.kmol_h[0], f64::MAX),
        ("hydrogen fed (kmol/h)", feed.kmol_h[3], f64::MAX),
    ] {
        check(variable, value, [0.0, high])?;
    }
    for flow in feed.kmol_h {
        check("feed (kmol/h)", flow, [-f64::MIN_POSITIVE, f64::MAX])?;
    }
    let ratio = packing.outer_m / tubes.inner_m;
    check("ring over tube diameter", ratio, DIAMETER_RATIO_RANGE)?;

    let area = PI / 4.0 * tubes.inner_m * tubes.inner_m * tubes.count; // numbers: exact
    let methane = feed.kmol_h[0];
    let mut furnace = Furnace {
        gas,
        tubes,
        packing,
        feed,
        wall_k,
        // About the heat that turns the methane, 200 kJ/mol. numbers: solver
        scales: [methane, methane, methane * 2e5 * PER_HOUR, feed.pascal],
        feed_w: dot(&feed.kmol_h, &gas.caloric(feed.kelvin)?.enthalpy_j) * PER_HOUR,
        mass_flux: dot(&feed.kmol_h, &gas.molar_mass()) * PER_HOUR / area,
        catalyst_kg_m: area * (1.0 - packing.void) * pellet.density_kg_m3,
        solver: PelletSolver::new(pellet),
    };
    let mut state = [0.0, 0.0, 0.0, 1.0];
    let (top, mut slope) = furnace.station(0.0, &state, feed.kelvin)?;
    let mut stations = vec![top];
    for i in 1..=steps {
        let before = stations[i - 1];
        let share = i as f64 / steps as f64;
        let depth = tubes.length_m * share * share;
        let step = depth - before.depth_m;
        let (part, whole) = (WEIGHT * step, (1.0 - WEIGHT) * step);
        let near = before.stream.kelvin;
        let (middle, first) = furnace.implicit(before.depth_m + part, &state, part, near, slope)?;
        let base = moved(&state, whole, &first);
        let (station, last) = furnace.implicit(depth, &base, part, middle.stream.kelvin, first)?;
        state = moved(&base, part, &last);
        slope = last;
        stations.push(station);
    }
    Ok(stations)
}
