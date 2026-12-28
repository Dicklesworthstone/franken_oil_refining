//! An amine plant that moves: carbon dioxide taken out of a gas and driven out of the solvent again, minute by minute.
//!
//! - **Two packed columns**, cut into cells of well mixed liquid. The gas passes at once: at these sizes it is through in seconds, the solvent in minutes.
//! - **CO₂ crosses at a measured rate** ([`uptake_mol_s_pa_m2`]) wherever its pressure in the gas differs from the solvent's own ([`Solvent::equilibrium`]).
//!   The rate was measured on a wetted wall. A packing's whole surface counts as wet.
//! - **Water** stands at equilibrium in every cell. What evaporates in one place comes back as liquid in another, so the solvent keeps its strength.
//! - **The stripper's sump boils.** Its heat goes into warming the solvent, driving out CO₂ and raising steam.
//! - **Sumps are well mixed, pipes do not mix.** They make the plant slow: what changes in one column reaches the other when the solvent gets there.
//! - **CO₂ and heat are kept**, step by step ([`Plant::holds`], [`Told`]).
//!
//! `scripts/plant/amine_moves_reference.py` is a second calculation. `tests/plant_amine_moves.rs` lays both beside a plant in Norway.

use super::equilibrium::{AmineModelError, Loading, Solvent, WATER_KG_MOL};
use crate::crude::tower;
use forl_qty::det;
use forl_thermo_bridge::water::Saturation;
use std::collections::VecDeque;

pub const CO2_KG_MOL: f64 = 0.044_01; // numbers: exact
/// The gases' own heat is counted from here. CO₂ in solution carries none of its own (Hilliard, in Dugas 2009).
const GAS_FROM_K: f64 = 313.15; // numbers: exact
/// Of CO₂ as a gas, J/(mol K), near 330 K.
const CO2_J_MOL_K: f64 = 38.5; // numbers: published (GRI-Mech 3.0)
/// ln of the uptake in mol/(s Pa m²) over the loading and the temperature, fitted to MEA of 7 and 9 mol/kg.
const UPTAKE: [f64; 5] = [-13.686_6, -10.011_2, -19.983_3, -0.070_7, -0.196_6]; // numbers: fitted (Dugas 2009, Table 4.4)
/// The law's middle: loading and temperature.
const UPTAKE_AT: (f64, f64) = (0.4, 333.15); // numbers: exact
/// Dugas measured loadings of 0.23 to 0.50. Beyond these two the last value stays.
const UPTAKE_LOADING: [f64; 2] = [0.2, 0.55]; // numbers: invented
/// Heat transfer between plates grows with this power of the flow. Water to water; the wall counts for next to nothing.
const PLATES: f64 = 0.64; // numbers: published (Kim, in doi 10.5772/32888, equation 10)
const STEPS: usize = 40;
/// Where the search for a plant at rest begins, near a working one: loading and kelvin at the top and the bottom of the absorber,
const ABSORBER: [[f64; 2]; 2] = [[0.25, 318.0], [0.48, 318.0]]; // numbers: solver
/// of the stripper,
const STRIPPER: [[f64; 2]; 2] = [[0.42, 372.0], [0.25, 392.0]]; // numbers: solver
/// and in the first three pipes. The fourth begins as cold as the solvent that enters the absorber.
const PIPES: [[f64; 2]; 3] = [[0.48, 308.0], [0.48, 375.0], [0.25, 392.0]]; // numbers: solver
/// Steps in which the plant comes to rest, s.
const REST_S: f64 = 120.0; // numbers: solver
/// The longest step of a search, in loading and kelvin, in absorber and stripper.
const LONGEST: [[f64; 2]; 2] = [[0.1, 10.0], [0.1, 5.0]]; // numbers: solver
/// So many watts missing in a cell count as much as one mole a second.
const WATTS: f64 = 4e4; // numbers: solver

/// How fast MEA takes CO₂ up (or gives it off), for each pascal between the gas and the solvent. Measured from 40 to 100 °C.
pub fn uptake_mol_s_pa_m2(loading: f64, kelvin: f64) -> f64 {
    let a = loading.clamp(UPTAKE_LOADING[0], UPTAKE_LOADING[1]) - UPTAKE_AT.0;
    let u = 1_000.0 * (1.0 / kelvin - 1.0 / UPTAKE_AT.1); // numbers: exact
    let [c, by_a, by_aa, by_u, by_au] = UPTAKE;
    det::exp(c + by_a * a + by_aa * a * a + by_u * u + by_au * u * a)
}

/// A packed column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Packing {
    pub cells: usize,
    pub area_m2: f64,
    /// Solvent on the packing.
    pub held_kg: f64,
    pub pascal: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    pub solvent: Solvent,
    pub absorber: Packing,
    pub stripper: Packing,
    /// Solvent under the absorber, and boiling under the stripper.
    pub sumps_kg: [f64; 2],
    /// From the absorber's sump to the exchanger, from there to the stripper, from its sump back to the exchanger, from there to the absorber.
    pub pipes_kg: [f64; 4],
    /// Of the exchanger between the two, W/K, and the flow (solvent without its CO₂, kg/s) at which it has that much.
    pub exchanger_w_k: f64,
    pub exchanger_kg_s: f64,
    /// The stripper's vapor is cooled to this, and its water runs back.
    pub condenser_k: f64,
}

/// What is given to the plant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Given {
    /// Dry gas without its CO₂, and the CO₂. The gas comes in saturated with water.
    pub gas_mol_s: f64,
    pub co2_mol_s: f64,
    pub gas_k: f64,
    /// Of the dry gas without its CO₂.
    pub gas_j_mol_k: f64,
    /// Solvent out of the absorber's sump, with the CO₂ in it.
    pub rich_kg_s: f64,
    pub reboiler_w: f64,
    /// The solvent is cooled to this before it goes into the absorber.
    pub lean_k: f64,
}

/// What the plant did in a step, as the mean over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    pub taken_mol_s: f64,
    pub driven_mol_s: f64,
    /// Loadings of the solvent behind the absorber's sump and at the absorber's top.
    pub rich: f64,
    pub lean: f64,
    pub boils_k: f64,
    /// Solvent without its CO₂, kg/s.
    pub solvent_kg_s: f64,
    /// Heat into the solvent, W: from the reboiler, from the absorber's gas, from the cooler (negative) and from the stripper's vapor (negative).
    pub heats_w: [f64; 4],
}

/// Loading, and J per kg of solution without its CO₂.
type Load = [f64; 2];

/// What a cell's liquid is like.
#[derive(Clone, Copy, Debug)]
struct Cell {
    co2_pa: f64,
    water_pa: f64,
    /// Of water and of its steam, J/mol.
    liquid: f64,
    steam: f64,
    uptake: f64,
    j_kg: f64,
}

/// Solvent that moves on without mixing: portions of kilograms, the oldest first.
#[derive(Clone, Debug)]
struct Pipe(VecDeque<(f64, Load)>);

impl Pipe {
    /// Puts `kg` in at one end and takes as much out at the other.
    fn push(&mut self, kg: f64, load: Load) -> Load {
        self.0.push_back((kg, load));
        self.take(kg)
    }

    /// The oldest `kg`, mixed.
    fn take(&mut self, kg: f64) -> Load {
        let (mut left, mut out) = (kg, [0.0; 2]);
        while let Some((held, [loading, j_kg])) = self.0.pop_front() {
            let goes = held.min(left);
            out = [out[0] + goes * loading, out[1] + goes * j_kg];
            left -= goes;
            if held > goes {
                self.0.push_front((held - goes, [loading, j_kg]));
                break;
            }
            if left <= 0.0 {
                break;
            }
        }
        out.map(|sum| sum / kg)
    }
}

/// Steps from `at` to where `miss` is zero. `miss` gets every cell's loading and temperature and what follows from them, and gives two numbers for each cell.
fn settle(
    solvent: &Solvent,
    mut at: Vec<[f64; 2]>,
    most: [f64; 2],
    miss: impl Fn(&[[f64; 2]], &[Cell]) -> Vec<f64>,
) -> Result<(Vec<[f64; 2]>, Vec<Cell>), AmineModelError> {
    let n = 2 * at.len();
    let mut size = f64::INFINITY;
    for _ in 0..STEPS {
        let mut cells = at
            .iter()
            .map(|&[a, t]| cell(solvent, a, t))
            .collect::<Result<Vec<_>, _>>()?;
        if size < 1e-9 {
            return Ok((at, cells));
        }
        let mut b: Vec<f64> = miss(&at, &cells).iter().map(|m| -m).collect();
        let mut a = vec![0.0; n * n];
        for j in 0..n {
            let (place, which) = (j / 2, j % 2);
            let (was, before) = (at[place][which], cells[place]);
            let step = 1e-6 * most[which];
            at[place][which] = was + step;
            cells[place] = cell(solvent, at[place][0], at[place][1])?;
            for (i, found) in miss(&at, &cells).iter().enumerate() {
                a[i * n + j] = (found + b[i]) / step;
            }
            at[place][which] = was;
            cells[place] = before;
        }
        if !(tower::solve(&mut a, &mut b, n, 1) && b.iter().all(|v| v.is_finite())) {
            break;
        }
        size = b.iter().enumerate().fold(0.0, |m, (j, move_)| {
            move_.abs().max(m * most[j % 2]) / most[j % 2]
        });
        let part = 1.0 / size.max(1.0);
        for (j, move_) in b.iter().enumerate() {
            at[j / 2][j % 2] += part * move_;
        }
    }
    Err(AmineModelError::NoConvergence { residual: size })
}

fn cell(solvent: &Solvent, loading: f64, kelvin: f64) -> Result<Cell, AmineModelError> {
    let water = Saturation::at_temperature(kelvin)?;
    let amine = solvent.amine_mol_kg();
    let co2 = loading.max(1e-6);
    let state = solvent.evaluate(kelvin, Loading { h2s: 0.0, co2 })?;
    let moles = solvent.water_mol_kg();
    Ok(Cell {
        co2_pa: state.co2_pa,
        water_pa: moles / (moles + amine) * water.pressure_pa,
        liquid: water.liquid_j_kg * WATER_KG_MOL,
        steam: water.vapor_j_kg * WATER_KG_MOL,
        uptake: uptake_mol_s_pa_m2(loading, kelvin),
        j_kg: solvent.enthalpy_j_kg(kelvin)? - amine * state.heat_j_mol,
    })
}

/// Temperature of a solvent of this loading and heat.
fn kelvin_of(solvent: &Solvent, [loading, j_kg]: Load, near: f64) -> Result<f64, AmineModelError> {
    let mut t = near;
    for _ in 0..STEPS {
        let miss = j_kg - cell(solvent, loading, t)?.j_kg;
        t += miss / 3_700.0; // numbers: solver
        if miss.abs() < 1e-6 {
            return Ok(t);
        }
    }
    Err(AmineModelError::NoConvergence { residual: near })
}

/// Gas on its way up, and the CO₂ (mol/s) and heat (W) that it gave to each cell.
struct Risen {
    given: Vec<[f64; 2]>,
    co2_mol_s: f64,
}

impl Packing {
    fn check(&self) -> bool {
        self.cells > 0
            && [self.area_m2, self.held_kg, self.pascal]
                .iter()
                .all(|v| v.is_finite() && *v > 0.0)
    }

    fn cell_m2(&self) -> f64 {
        self.area_m2 / self.cells as f64
    }

    /// Through the absorber.
    fn washed(&self, at: &[[f64; 2]], cells: &[Cell], given: &Given, enters: &Cell) -> Risen {
        let inert = given.gas_mol_s;
        let (mut n, mut k) = (given.co2_mol_s, given.gas_k);
        let mut water = (inert + n) * enters.water_pa / (self.pascal - enters.water_pa);
        let mut above = enters.steam;
        let warm =
            |n: f64, k: f64| (inert * given.gas_j_mol_k + n * CO2_J_MOL_K) * (k - GAS_FROM_K);
        let mut out = vec![[0.0; 2]; cells.len()];
        for (i, c) in cells.iter().enumerate().rev() {
            let wet = c.water_pa.min(0.9 * self.pascal); // numbers: solver
            let (dry, push) = (self.pascal - wet, self.cell_m2() * c.uptake);
            let b = inert - n - push * c.co2_pa + push * dry;
            let left = 0.5 * ((b * b + 4.0 * inert * (n + push * c.co2_pa)).sqrt() - b); // numbers: exact
            let up = (inert + left) * wet / dry;
            let t = at[i][1];
            out[i] = [
                n - left,
                warm(n, k) - warm(left, t) + water * (above - c.liquid) - up * (c.steam - c.liquid),
            ];
            (n, k, water, above) = (left, t, up, c.steam);
        }
        Risen {
            given: out,
            co2_mol_s: n,
        }
    }

    /// Up through the stripper from its boiling sump, which is the last cell. `heat_w` is what the sump has left for raising vapor, `reflux` the condensate's
    /// heat, J/mol.
    fn stripped(&self, at: &[[f64; 2]], cells: &[Cell], heat_w: f64, reflux: f64) -> Risen {
        let warm = |n: f64, k: f64| n * CO2_J_MOL_K * (k - GAS_FROM_K);
        let wet = |c: &Cell| c.water_pa.min(0.999_99 * self.pascal); // numbers: solver
        let last = cells.len() - 1;
        let c = &cells[last];
        let share = c.co2_pa / wet(c);
        let mut steam = (heat_w / (c.steam - c.liquid + warm(share, at[last][1]))).max(0.0);
        let (mut n, mut k, mut above) = (steam * share, at[last][1], c.steam);
        let mut out = vec![[0.0; 2]; cells.len()];
        out[last][0] = -n;
        for (i, c) in cells.iter().enumerate().take(last).rev() {
            let co2_pa = self.pascal - wet(c);
            let up = (n + self.cell_m2() * c.uptake * (c.co2_pa - co2_pa)).max(1e-9);
            let raised = up * wet(c) / co2_pa;
            let t = at[i][1];
            out[i] = [
                n - up,
                warm(n, k) - warm(up, t) + steam * (above - c.liquid)
                    - raised * (c.steam - c.liquid),
            ];
            (n, k, steam, above) = (up, t, raised, c.steam);
        }
        out[0][1] += steam * (reflux - cells[0].liquid);
        Risen {
            given: out,
            co2_mol_s: n,
        }
    }
}

/// The plant and everything it holds.
#[derive(Clone, Debug)]
pub struct Plant {
    sizes: Sizes,
    absorber: Vec<[f64; 2]>,
    /// The last cell is the boiling sump.
    stripper: Vec<[f64; 2]>,
    sump: Load,
    pipes: [Pipe; 4],
}

impl Plant {
    /// The plant at rest at these conditions.
    pub fn at_rest(sizes: Sizes, given: &Given) -> Result<Self, AmineModelError> {
        let positive = |v: &f64| v.is_finite() && *v > 0.0;
        let held = [
            &sizes.sumps_kg[..],
            &sizes.pipes_kg[..],
            &[sizes.exchanger_w_k, sizes.exchanger_kg_s],
        ]
        .concat();
        if !(sizes.absorber.check() && sizes.stripper.check() && held.iter().all(positive)) {
            return Err(AmineModelError::InvalidSpecification);
        }
        sizes.solvent.check()?;
        let between = |[from, to]: [[f64; 2]; 2], n: usize| -> Vec<[f64; 2]> {
            (0..n)
                .map(|i| {
                    let x = i as f64 / (n - 1).max(1) as f64;
                    [0, 1].map(|j| from[j] + x * (to[j] - from[j]))
                })
                .collect()
        };
        let load = |[a, t]: [f64; 2]| cell(&sizes.solvent, a, t).map(|c| [a, c.j_kg]);
        let [rich, warm, hot] = PIPES;
        let lean = load([hot[0], given.lean_k])?;
        let (rich, warm, hot) = (load(rich)?, load(warm)?, load(hot)?);
        let mut plant = Self {
            sizes,
            absorber: between(ABSORBER, sizes.absorber.cells),
            stripper: between(STRIPPER, sizes.stripper.cells + 1),
            sump: rich,
            pipes: [(0, rich), (1, warm), (2, hot), (3, lean)]
                .map(|(i, load)| Pipe(VecDeque::from([(sizes.pipes_kg[i], load)]))),
        };
        let mut was = plant.step(given, REST_S)?;
        for round in 0..2_000 {
            let now = plant.step(given, REST_S)?;
            let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs();
            if round > 60
                && near(now.taken_mol_s, now.driven_mol_s)
                && near(now.driven_mol_s, was.driven_mol_s)
                && near(now.lean, was.lean)
            {
                return Ok(plant);
            }
            was = now;
        }
        Err(AmineModelError::NoConvergence {
            residual: was.taken_mol_s - was.driven_mol_s,
        })
    }

    /// Moles of CO₂ and joules in all the solvent.
    pub fn holds(&self) -> Result<[f64; 2], AmineModelError> {
        let s = &self.sizes;
        let mut sum = [0.0; 2];
        let mut add = |kg: f64, [a, j_kg]: Load| {
            sum[0] += kg * a * s.solvent.amine_mol_kg();
            sum[1] += kg * j_kg;
        };
        for &[a, t] in &self.absorber {
            add(
                s.absorber.held_kg / s.absorber.cells as f64,
                [a, cell(&s.solvent, a, t)?.j_kg],
            );
        }
        for (i, &[a, t]) in self.stripper.iter().enumerate() {
            let kg = if i < s.stripper.cells {
                s.stripper.held_kg / s.stripper.cells as f64
            } else {
                s.sumps_kg[1]
            };
            add(kg, [a, cell(&s.solvent, a, t)?.j_kg]);
        }
        add(s.sumps_kg[0], self.sump);
        for pipe in &self.pipes {
            for &(kg, load) in &pipe.0 {
                add(kg, load);
            }
        }
        Ok(sum)
    }

    /// `seconds` further, all of it at these conditions.
    pub fn step(&mut self, given: &Given, seconds: f64) -> Result<Told, AmineModelError> {
        let s = self.sizes;
        let flows = [
            given.gas_mol_s,
            given.co2_mol_s,
            given.rich_kg_s,
            given.reboiler_w,
        ];
        if !(flows.iter().all(|v| v.is_finite() && *v > 0.0)
            && seconds.is_finite()
            && seconds > 0.0)
        {
            return Err(AmineModelError::InvalidSpecification);
        }
        let amine = s.solvent.amine_mol_kg();
        let flow = given.rich_kg_s / (1.0 + self.sump[0] * amine * CO2_KG_MOL);
        let kg = flow * seconds;
        if kg >= s.pipes_kg[2].min(s.pipes_kg[3]) {
            return Err(AmineModelError::InvalidSpecification);
        }

        // The absorber.
        let enters = Cell {
            water_pa: Saturation::at_temperature(given.gas_k)?.pressure_pa,
            ..cell(&s.solvent, self.sump[0], given.gas_k)?
        };
        let warm = self.pipes[3].take(kg);
        let lean = [warm[0], cell(&s.solvent, warm[0], given.lean_k)?.j_kg];
        let held = s.absorber.held_kg / s.absorber.cells as f64 / seconds;
        let was = self.loads(&self.absorber)?;
        let (at, cells) = settle(
            &s.solvent,
            self.absorber.clone(),
            LONGEST[0],
            |at, cells| {
                let gas = s.absorber.washed(at, cells, given, &enters).given;
                balances(at, cells, &was, lean, flow, |_| held)
                    .iter()
                    .zip(gas)
                    .flat_map(|(gained, [co2, heat])| {
                        [gained[0] - co2 / amine, (gained[1] - heat) / WATTS]
                    })
                    .collect()
            },
        )?;
        let washed = s.absorber.washed(&at, &cells, given, &enters);
        let taken = given.co2_mol_s - washed.co2_mol_s;
        let from_gas: f64 = washed.given.iter().map(|g| g[1]).sum();
        let falls = [at[at.len() - 1][0], cells[cells.len() - 1].j_kg];
        self.absorber = at;

        // Its sump, and the solvent's way through the exchanger.
        let sump = s.sumps_kg[0];
        self.sump = [0, 1].map(|i| (sump * self.sump[i] + kg * falls[i]) / (sump + kg));
        let rich = self.pipes[0].push(kg, self.sump);
        let hot = self.pipes[2].take(kg);
        let passed = self.exchanged(rich, hot, flow)?;
        let fed = self.pipes[1].push(kg, [rich[0], rich[1] + passed]);

        // The stripper.
        let reflux = Saturation::at_temperature(s.condenser_k)?.liquid_j_kg * WATER_KG_MOL;
        let was = self.loads(&self.stripper)?;
        let last = s.stripper.cells;
        let held = |i: usize| {
            if i < last {
                s.stripper.held_kg / last as f64 / seconds
            } else {
                s.sumps_kg[1] / seconds
            }
        };
        let left = |gained: &[[f64; 2]]| given.reboiler_w - gained[last][1];
        let (at, cells) = settle(
            &s.solvent,
            self.stripper.clone(),
            LONGEST[1],
            |at, cells| {
                let gained = balances(at, cells, &was, fed, flow, held);
                let vapor = s.stripper.stripped(at, cells, left(&gained), reflux).given;
                let mut miss: Vec<f64> = gained
                    .iter()
                    .zip(vapor)
                    .flat_map(|(gained, [co2, heat])| {
                        [gained[0] - co2 / amine, (gained[1] - heat) / 1e4]
                    }) // numbers: solver
                    .collect();
                // The sump stands at its boiling point.
                miss[2 * last + 1] =
                    (cells[last].co2_pa + cells[last].water_pa - s.stripper.pascal) / 1e3; // numbers: solver
                miss
            },
        )?;
        let gained = balances(&at, &cells, &was, fed, flow, held);
        let vapor = s.stripper.stripped(&at, &cells, left(&gained), reflux);
        self.stripper = at;
        for &[a, t] in self.absorber.iter().chain(&self.stripper) {
            s.solvent.check_state(t, Loading { h2s: 0.0, co2: a })?;
        }

        // Back to the absorber.
        let bottom = [self.stripper[last][0], cells[last].j_kg];
        self.pipes[2].0.push_back((kg, bottom));
        self.pipes[3].0.push_back((kg, [hot[0], hot[1] - passed]));
        Ok(Told {
            taken_mol_s: taken,
            driven_mol_s: vapor.co2_mol_s,
            rich: self.sump[0],
            lean: lean[0],
            boils_k: self.stripper[last][1],
            solvent_kg_s: flow,
            heats_w: [
                given.reboiler_w,
                from_gas,
                flow * (lean[1] - warm[1]),
                gained.iter().map(|g| g[1]).sum::<f64>() - given.reboiler_w,
            ],
        })
    }

    fn loads(&self, at: &[[f64; 2]]) -> Result<Vec<Load>, AmineModelError> {
        at.iter()
            .map(|&[a, t]| Ok([a, cell(&self.sizes.solvent, a, t)?.j_kg]))
            .collect()
    }

    /// Heat from the hot solvent to the rich one, J per kg of either. Both flows are alike, so the share that passes is NTU / (1 + NTU).
    fn exchanged(&self, rich: Load, hot: Load, flow: f64) -> Result<f64, AmineModelError> {
        let solvent = &self.sizes.solvent;
        let warm_k = kelvin_of(solvent, hot, 390.0)?; // numbers: solver
        let cold_k = kelvin_of(solvent, rich, 310.0)?; // numbers: solver
        let most = hot[1] - cell(solvent, hot[0], cold_k)?.j_kg;
        let passes = self.sizes.exchanger_w_k * det::pow(flow / self.sizes.exchanger_kg_s, PLATES);
        let units = passes / flow * (warm_k - cold_k) / most;
        Ok(most * units / (1.0 + units))
    }
}

/// What each cell gained beyond what flowed in from above, for a second: loading times kg, and J.
fn balances(
    at: &[[f64; 2]],
    cells: &[Cell],
    was: &[Load],
    enters: Load,
    flow: f64,
    held: impl Fn(usize) -> f64,
) -> Vec<[f64; 2]> {
    let mut above = enters;
    at.iter()
        .zip(cells)
        .zip(was)
        .enumerate()
        .map(|(i, ((&[a, _], c), was))| {
            let now = [a, c.j_kg];
            let gained = [0, 1].map(|j| held(i) * (now[j] - was[j]) - flow * (above[j] - now[j]));
            above = now;
            gained
        })
        .collect()
}
