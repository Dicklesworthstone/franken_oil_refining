//! Diffusion and reaction inside a reforming pellet, solved instead of assumed.
//!
//! The reaction is so fast that only a skin of about a tenth of a millimeter works. The share of the catalyst at work, its
//! effectiveness, is therefore a result and not a number to look up. Two published models of such furnaces type it in, one
//! as 0.001 (Zečević and Bolf 2020) and one as 0.1 (Aguirre 2017).
//!
//! The pellet is a slab as deep as its volume over its surface. Each gas diffuses through the pores by its own effective
//! diffusivity, molecular and Knudsen in series, at one temperature. Left out: the film around the pellet, the heat of
//! reaction inside it, and the change of diffusivity with depth.

use super::kinetics::{BAR, GAS_CONSTANT, RateLaw, after};
use forl_qty::det;
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::reforming::{GASES, PerGas, ReformingGas};
use std::f64::consts::PI;

/// Cells from the surface to the middle, finest at the surface.
const CELLS: usize = 60;
const NEWTON_STEPS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pellet {
    /// Volume over outer surface, holes included.
    pub depth_m: f64,
    /// Mass over the volume its outer surface encloses.
    pub density_kg_m3: f64,
    pub porosity: f64,
    pub tortuosity: f64,
    pub pore_radius_m: f64,
    /// Multiplies the published rates: 1 is Xu and Froment's catalyst.
    pub activity: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PelletRate {
    /// Methane consumed and carbon dioxide made, mol/(kg s), averaged over the pellet.
    pub made: [f64; 2],
    /// The same methane over what the whole pellet would consume in the gas outside it. Meaningless near equilibrium.
    pub effectiveness: f64,
}

type Pair = [f64; 2];
type Block = [Pair; 2];

fn inverse([[a, b], [c, d]]: Block) -> Block {
    let determinant = a * d - b * c;
    [
        [d / determinant, -b / determinant],
        [-c / determinant, a / determinant],
    ]
}

fn apply(m: &Block, v: Pair) -> Pair {
    m.map(|row| row[0] * v[0] + row[1] * v[1])
}

/// Keeps the last profile as the first guess for the next one.
#[derive(Clone, Debug)]
pub struct PelletSolver {
    pellet: Pellet,
    /// Depth of each node.
    nodes: [f64; CELLS + 1],
    /// Methane consumed and carbon dioxide made deeper than each node, as the drop in pressure times diffusivity they
    /// cause: bar m²/s.
    passed: [Pair; CELLS + 1],
}

impl PelletSolver {
    pub fn new(pellet: Pellet) -> Self {
        let nodes = std::array::from_fn(|i| {
            let share = i as f64 / CELLS as f64;
            pellet.depth_m * share * share * share
        });
        Self {
            pellet,
            nodes,
            passed: [[0.0; 2]; CELLS + 1],
        }
    }

    /// Effective diffusivity of each gas in m²/s.
    fn diffusivities(
        &self,
        gas: &ReformingGas,
        kelvin: f64,
        pascal: f64,
        moles: &PerGas,
    ) -> Result<PerGas, GasError> {
        let pairs = gas.transport(kelvin, pascal, moles)?.diffusivity;
        let masses = gas.molar_mass();
        let total: f64 = moles.iter().sum();
        Ok(std::array::from_fn(|i| {
            let others: f64 = (0..GASES.len())
                .filter(|j| *j != i)
                .map(|j| moles[j] / pairs[i][j])
                .sum();
            let molecular = (total - moles[i]) / others;
            let knudsen = 4.0 / 3.0 // numbers: exact
                * self.pellet.pore_radius_m
                * det::sqrt(2.0 * GAS_CONSTANT * kelvin / (PI * masses[i]));
            self.pellet.porosity / self.pellet.tortuosity / (1.0 / molecular + 1.0 / knudsen)
        }))
    }

    /// The pellet's mean rates in a gas of these moles.
    pub fn rate(
        &mut self,
        gas: &ReformingGas,
        law: &RateLaw,
        kelvin: f64,
        pascal: f64,
        moles: &PerGas,
    ) -> Result<PelletRate, GasError> {
        let total: f64 = moles.iter().sum();
        let outside = moles.map(|mol| mol / total * pascal / BAR);
        let diffusivity = self.diffusivities(gas, kelvin, pascal, moles)?;
        // From mol/(kg s) to bar/s.
        let volumetric =
            self.pellet.activity * self.pellet.density_kg_m3 * GAS_CONSTANT * kelvin / BAR;
        let inside = |passed: Pair| -> PerGas {
            let change = after(&[0.0; GASES.len()], passed);
            std::array::from_fn(|i| outside[i] + change[i] / diffusivity[i])
        };
        let source =
            |passed: Pair, share: f64| law.made(&inside(passed)).map(|r| r * volumetric * share);
        if !self.relax(&source, &inside, 1.0) {
            self.passed = [[0.0; 2]; CELLS + 1];
            for share in [1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1, 1.0] {
                if !self.relax(&source, &inside, share) {
                    return Err(GasError::NoConvergence {
                        iterations: NEWTON_STEPS,
                    });
                }
            }
        }
        let first = self.nodes[1];
        let at_surface = source([0.0; 2], 1.0);
        let through: Pair =
            std::array::from_fn(|m| self.passed[1][m] / first + at_surface[m] * first / 2.0);
        let mean = through.map(|flux| flux / self.pellet.depth_m);
        Ok(PelletRate {
            made: mean.map(|rate| rate * self.pellet.activity / volumetric),
            effectiveness: mean[0] / at_surface[0],
        })
    }

    /// Newton's method on the balance of every node. False when it does not settle.
    fn relax(
        &mut self,
        source: &impl Fn(Pair, f64) -> Pair,
        inside: &impl Fn(Pair) -> PerGas,
        share: f64,
    ) -> bool {
        const HYDROGEN: usize = 3;
        let surface = inside([0.0; 2]);
        // What would add the whole pressure again as hydrogen: the scale of every unknown.
        let scale =
            surface.iter().sum::<f64>() / (inside([1.0, 0.0])[HYDROGEN] - surface[HYDROGEN]);
        for _ in 0..NEWTON_STEPS {
            // Block elimination from the surface inward: `next = tail - factor * next deeper`.
            let mut factors = [[[0.0; 2]; 2]; CELLS + 1];
            let mut tails = [[0.0; 2]; CELLS + 1];
            for k in 1..=CELLS {
                let left = 1.0 / (self.nodes[k] - self.nodes[k - 1]);
                let right = if k < CELLS {
                    1.0 / (self.nodes[k + 1] - self.nodes[k])
                } else {
                    0.0
                };
                let deeper = self.nodes[(k + 1).min(CELLS)];
                let width = (deeper - self.nodes[k - 1]) / 2.0;
                let here = self.passed[k];
                let next = self.passed[(k + 1).min(CELLS)];
                let made = source(here, share);
                let mut diagonal = [[-(left + right), 0.0], [0.0, -(left + right)]];
                for m in 0..2 {
                    let nudge = 1e-7 * scale;
                    let mut moved = here;
                    moved[m] += nudge;
                    let changed = source(moved, share);
                    for l in 0..2 {
                        diagonal[l][m] += width * (changed[l] - made[l]) / nudge;
                    }
                }
                let residual: Pair = std::array::from_fn(|m| {
                    right * (next[m] - here[m]) - left * (here[m] - self.passed[k - 1][m])
                        + width * made[m]
                });
                for l in 0..2 {
                    for m in 0..2 {
                        diagonal[l][m] -= left * factors[k - 1][l][m];
                    }
                }
                let pivot = inverse(diagonal);
                factors[k] = pivot.map(|row| row.map(|x| x * right));
                let known = std::array::from_fn(|m| -residual[m] - left * tails[k - 1][m]);
                tails[k] = apply(&pivot, known);
            }
            for k in (1..CELLS).rev() {
                let correction = apply(&factors[k], tails[k + 1]);
                for m in 0..2 {
                    tails[k][m] -= correction[m];
                }
            }
            // Hydrogen stands in a denominator, so no step may use up more than four fifths of it.
            let mut damping = 1.0_f64;
            for (passed, step) in self.passed.iter().zip(&tails) {
                let now = inside(*passed)[HYDROGEN];
                let change = inside([passed[0] + step[0], passed[1] + step[1]])[HYDROGEN] - now;
                // numbers: solver
                if change < -0.8 * now {
                    damping = damping.min(-0.8 * now / change); // numbers: solver
                }
            }
            let mut largest = 0.0_f64;
            for (passed, step) in self.passed.iter_mut().zip(&tails) {
                for m in 0..2 {
                    passed[m] += damping * step[m];
                    largest = largest.max(step[m].abs());
                }
            }
            if !largest.is_finite() {
                return false;
            }
            if largest < 1e-11 * scale {
                return true;
            }
        }
        false
    }
}
