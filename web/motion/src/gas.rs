//! Moving gas in three dimensions: `fs-lbm`'s D3Q19 lattice with its two-relaxation-time collision.
//!
//! `collide` below is that collision for eight cells at a time in single precision, so that a browser can keep up
//! with it; a test holds it to `fs-lbm`'s own `collide_cell3`. Eddies smaller than a cell are Smagorinsky's.
//!
//! At so low a viscosity the lattice has a flicker of its own, which flips its sign on every step and which nothing
//! damps. The mean of two steps in a row holds none of it, so every eighth step is that mean.
//! The furnace (`flame.rs`) and the air round the cooler (`draught.rs`) are both boxes of it.

use core::ops::{Add, Div, Mul, Sub};

use fs_lbm::d3q19::{E3, OPP3, Q3, W3, equilibrium3};

/// Eight cells side by side.
pub const WIDE: usize = 8;
#[derive(Clone, Copy)]
struct V([f32; WIDE]);
impl V {
    /// The zero that adds nothing, not even a sign, so that the compiler can leave it out.
    const NIL: Self = Self([-0.0; WIDE]);
    #[inline(always)]
    fn of(v: f32) -> Self {
        Self([v; WIDE])
    }
    #[inline(always)]
    fn load(from: &[f32], at: usize) -> Self {
        let mut v = [0.0; WIDE];
        v.copy_from_slice(&from[at..at + WIDE]);
        Self(v)
    }
    #[inline(always)]
    fn store(self, to: &mut [f32], at: usize) {
        to[at..at + WIDE].copy_from_slice(&self.0);
    }
    #[inline(always)]
    fn root(self) -> Self {
        Self(self.0.map(f32::sqrt))
    }
}
macro_rules! lanes {
    ($($name:ident $fn:ident $op:tt),*) => {$(
        impl $name for V {
            type Output = V;
            #[inline(always)]
            fn $fn(self, o: V) -> V {
                let mut v = self.0;
                for i in 0..WIDE {
                    v[i] = v[i] $op o.0[i];
                }
                V(v)
            }
        }
    )*};
}
lanes!(Add add +, Sub sub -, Mul mul *, Div div /);

/// The part of `v` along the lattice direction `Q`.
#[inline(always)]
fn along<const Q: usize>(v: &[V; 3]) -> V {
    let mut s = V::NIL;
    for (e, v) in [E3[Q].0, E3[Q].1, E3[Q].2].into_iter().zip(v) {
        if e == 1 {
            s = s + *v;
        } else if e == -1 {
            s = s - *v;
        }
    }
    s
}
/// Adds what a direction and its opposite carry to the momentum and to the six second moments (xx yy zz xy xz yz).
#[inline(always)]
fn moments<const Q: usize>(f: &[V; Q3], m: &mut [V; 3], p: &mut [V; 6]) {
    let (sum, diff) = (f[Q] + f[OPP3[Q]], f[Q] - f[OPP3[Q]]);
    let e = [E3[Q].0, E3[Q].1, E3[Q].2];
    for k in 0..3 {
        if e[k] == 1 {
            m[k] = m[k] + diff;
        } else if e[k] == -1 {
            m[k] = m[k] - diff;
        }
    }
    for (k, (a, b)) in [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)]
        .into_iter()
        .enumerate()
    {
        if e[a] * e[b] == 1 {
            p[k] = p[k] + sum;
        } else if e[a] * e[b] == -1 {
            p[k] = p[k] - sum;
        }
    }
}
struct Known {
    rho: V,
    u: [V; 3],
    push: [V; 3],
    /// 1 - 1.5 u.u, and 3 u.F
    slow: V,
    work: V,
    /// Rates of the even and the odd part, and what they leave of the force.
    even: V,
    odd: V,
    even_force: V,
    odd_force: V,
}
/// Steps between two that are averaged with the one before.
const CALM: usize = 8;

/// Relaxes one direction and its opposite.
#[inline(always)]
fn relax<const Q: usize>(f: &mut [V; Q3], k: &Known) {
    let w = V::of(W3[Q] as f32);
    let (eu, ef) = (along::<Q>(&k.u), along::<Q>(&k.push));
    let (a, b) = (f[Q], f[OPP3[Q]]);
    let half = V::of(0.5);
    let base = w * k.rho;
    let even = half * (a + b) - base * (k.slow + V::of(4.5) * eu * eu);
    let odd = half * (a - b) - base * V::of(3.0) * eu;
    let push_even = w * (V::of(9.0) * eu * ef - k.work);
    let push_odd = V::of(3.0) * w * ef;
    let same = k.even_force * push_even - k.even * even;
    let apart = k.odd_force * push_odd - k.odd * odd;
    f[Q] = a + same + apart;
    f[OPP3[Q]] = b + same - apart;
}
macro_rules! pairs {
    ($f:ident($($a:expr),*)) => {
        $f::<1>($($a),*); $f::<3>($($a),*); $f::<5>($($a),*); $f::<7>($($a),*); $f::<9>($($a),*);
        $f::<11>($($a),*); $f::<13>($($a),*); $f::<15>($($a),*); $f::<17>($($a),*);
    };
}
/// The product of the even and odd relaxation times that puts a flat wall half way between two cells.
const MAGIC: f32 = 0.1875;

/// `fs-lbm`'s two-relaxation-time collision with Guo's force, on eight cells. `tau0` is the molecular relaxation
/// time and `eddies` Smagorinsky's constant squared, used on the stress that the populations themselves carry. `drag`
/// slows the gas by that share of its velocity a step, and is solved together with that velocity. Gives the velocity and the eddy viscosity.
#[inline(always)]
fn collide(f: &mut [V; Q3], push: [V; 3], drag: [V; 3], tau0: f32, eddies: f32) -> ([V; 3], V) {
    let mut rho = f[0];
    for v in &f[1..] {
        rho = rho + *v;
    }
    let (mut m, mut p) = ([V::NIL; 3], [V::NIL; 6]);
    pairs!(moments(f, &mut m, &mut p));
    let one = V::of(1.0) / rho;
    let half = V::of(0.5);
    let u = [0, 1, 2].map(|k| (m[k] + half * push[k]) / (rho + half * drag[k]));
    let push = [0, 1, 2].map(|k| push[k] - drag[k] * u[k]);
    let third = rho * V::of(1.0 / 3.0);
    let [xx, yy, zz] = [0, 1, 2].map(|k| p[k] - third - rho * u[k] * u[k]);
    let [xy, xz, yz] = [
        p[3] - rho * u[0] * u[1],
        p[4] - rho * u[0] * u[2],
        p[5] - rho * u[1] * u[2],
    ];
    let stress = (xx * xx + yy * yy + zz * zz + V::of(2.0) * (xy * xy + xz * xz + yz * yz)).root();
    // Hou et al. (1996): the relaxation time that agrees with the strain it implies.
    let still = V::of(tau0);
    let tau = half
        * (still
            + (still * still + V::of(18.0 * core::f32::consts::SQRT_2 * eddies) * stress * one)
                .root());
    let even = V::of(1.0) / tau;
    let odd = V::of(1.0) / (half + V::of(MAGIC) / (tau - half));
    let slow = V::of(1.0) - V::of(1.5) * (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]);
    let work = V::of(3.0) * (u[0] * push[0] + u[1] * push[1] + u[2] * push[2]);
    let known = Known {
        rho,
        u,
        push,
        slow,
        work,
        even,
        odd,
        even_force: V::of(1.0) - half * even,
        odd_force: V::of(1.0) - half * odd,
    };
    let w0 = V::of(W3[0] as f32);
    f[0] = f[0] - even * (f[0] - w0 * rho * slow) - known.even_force * w0 * work;
    pairs!(relax(f, &known));
    (u, (tau - still) * V::of(1.0 / 3.0))
}
fn equilibrium(rho: f64, u: [f64; 3]) -> [f32; Q3] {
    equilibrium3(rho, u).map(|v| v as f32)
}

/// A box of gas. Cells count along x first, then y, then z, and the cells on its faces are walls or are held.
pub struct Gas {
    pub size: [usize; 3],
    /// Steps through the box to the next cell along x, y and z.
    pub stride: [usize; 3],
    pub wall: Vec<bool>,
    /// Directions and cells where a wall sends the gas back.
    echo: Vec<(u32, u32)>,
    f: Vec<Vec<f32>>,
    old: Vec<Vec<f32>>,
    pub u: [Vec<f32>; 3],
    pub eddy: Vec<f32>,
    /// Force on the gas in each cell, per unit of its mass.
    pub push: [Vec<f32>; 3],
    /// Share of its velocity that the gas in each cell loses to what stands in it, a step.
    pub drag: [Vec<f32>; 3],
    steps: usize,
    tau: f32,
    eddies: f32,
}

impl Gas {
    /// Still gas in a box of `size` cells with walls where `wall` says so. The number of cells is a multiple of 8.
    pub fn new(size: [usize; 3], tau: f32, eddies: f32, wall: impl Fn([usize; 3]) -> bool) -> Self {
        let all = size[0] * size[1] * size[2];
        assert!(
            all.is_multiple_of(WIDE),
            "the lattice is worked eight cells at a time"
        );
        let stride = [1, size[0], size[0] * size[1]];
        let place = |i: usize| [i % size[0], i / size[0] % size[1], i / stride[2]];
        let edge = |p: [usize; 3]| (0..3).any(|k| p[k] == 0 || p[k] + 1 == size[k]);
        let wall: Vec<bool> = (0..all).map(|i| wall(place(i))).collect();
        let mut echo = vec![];
        for q in 1..Q3 {
            let by = reach(q, stride);
            echo.extend(
                (0..all)
                    .filter(|&i| !wall[i] && !edge(place(i)) && wall[(i as isize - by) as usize])
                    .map(|i| (q as u32, i as u32)),
            );
        }
        let still: Vec<Vec<f32>> = equilibrium(1.0, [0.0; 3])
            .iter()
            .map(|w| vec![*w; all])
            .collect();
        let none = || vec![0.0; all];
        Self {
            size,
            stride,
            wall,
            echo,
            f: still.clone(),
            old: still,
            u: [none(), none(), none()],
            eddy: none(),
            push: [none(), none(), none()],
            drag: [none(), none(), none()],
            steps: 0,
            tau,
            eddies,
        }
    }
    #[must_use]
    pub fn cell(&self, p: [usize; 3]) -> usize {
        p[0] + p[1] * self.stride[1] + p[2] * self.stride[2]
    }
    #[must_use]
    pub fn place(&self, i: usize) -> [usize; 3] {
        [
            i % self.size[0],
            i / self.size[0] % self.size[1],
            i / self.stride[2],
        ]
    }
    /// Holds a cell at the given velocity, at the pressure of the surroundings. Say it again before every step.
    pub fn hold(&mut self, i: usize, u: [f64; 3]) {
        for k in 0..3 {
            self.u[k][i] = u[k] as f32;
        }
        for (f, v) in self.f.iter_mut().zip(equilibrium(1.0, u)) {
            f[i] = v;
        }
    }
    #[must_use]
    pub fn speed(&self, i: usize) -> [f64; 3] {
        [0, 1, 2].map(|k| f64::from(self.u[k][i]))
    }

    /// Moves every population one cell on, sends back those that meet a wall, and lets them collide.
    pub fn step(&mut self) {
        core::mem::swap(&mut self.f, &mut self.old);
        let all = self.wall.len();
        for q in 0..Q3 {
            let by = reach(q, self.stride);
            let n = by.unsigned_abs();
            if by >= 0 {
                self.f[q][n..].copy_from_slice(&self.old[q][..all - n]);
            } else {
                self.f[q][..all - n].copy_from_slice(&self.old[q][n..]);
            }
        }
        for &(q, i) in &self.echo {
            self.f[q as usize][i as usize] = self.old[OPP3[q as usize]][i as usize];
        }
        let still = equilibrium(1.0, [0.0; 3]);
        for at in (0..all).step_by(WIDE) {
            let walls = &self.wall[at..at + WIDE];
            let solid = walls.iter().filter(|w| **w).count();
            if solid == WIDE {
                continue;
            }
            let mut f: [V; Q3] = core::array::from_fn(|q| V::load(&self.f[q], at));
            if solid > 0 {
                for lane in (0..WIDE).filter(|l| walls[*l]) {
                    for q in 0..Q3 {
                        f[q].0[lane] = still[q];
                    }
                }
            }
            let push = [0, 1, 2].map(|k| V::load(&self.push[k], at));
            let drag = [0, 1, 2].map(|k| V::load(&self.drag[k], at));
            let (u, eddy) = collide(&mut f, push, drag, self.tau, self.eddies);
            for q in 0..Q3 {
                f[q].store(&mut self.f[q], at);
            }
            for k in 0..3 {
                u[k].store(&mut self.u[k], at);
            }
            eddy.store(&mut self.eddy, at);
        }
        self.steps += 1;
        if self.steps.is_multiple_of(CALM) {
            for (f, old) in self.f.iter_mut().zip(&self.old) {
                for (now, before) in f.iter_mut().zip(old) {
                    *now = 0.5 * (*now + before);
                }
            }
        }
    }

    /// The fastest cell and its speed.
    #[cfg(test)]
    pub fn fastest(&self) -> ([usize; 3], f64) {
        let speed = |i: usize| self.speed(i).iter().map(|v| v * v).sum::<f64>().sqrt();
        let best = (0..self.wall.len())
            .filter(|i| !self.wall[*i])
            .max_by(|a, b| speed(*a).total_cmp(&speed(*b)))
            .unwrap();
        (self.place(best), speed(best))
    }

    /// Gives `each` the gas cells round a place [cells] with their weights, and says how much of it is not wall.
    pub fn around(&self, p: [f64; 3], mut each: impl FnMut(usize, f64)) -> f64 {
        if (0..3).any(|k| !(p[k] >= 0.0 && p[k] < self.size[k] as f64 - 1.0)) {
            return 0.0;
        }
        let base = p.map(|v| v as usize);
        let part: [f64; 3] = core::array::from_fn(|k| p[k] - base[k] as f64);
        let mut share = 0.0;
        for corner in 0..8_usize {
            let on: [usize; 3] = core::array::from_fn(|k| (corner >> k) & 1);
            let i = self.cell(core::array::from_fn(|k| base[k] + on[k]));
            if !self.wall[i] {
                let w: f64 = (0..3)
                    .map(|k| if on[k] == 1 { part[k] } else { 1.0 - part[k] })
                    .product();
                share += w;
                each(i, w);
            }
        }
        share
    }
    /// Velocity between the cells, or nothing inside a wall and outside the box.
    #[must_use]
    pub fn wind(&self, p: [f64; 3]) -> Option<[f64; 3]> {
        let mut u = [0.0; 3];
        let share = self.around(p, |i, w| {
            for k in 0..3 {
                u[k] += w * f64::from(self.u[k][i]);
            }
        });
        (share > 0.35).then(|| u.map(|v| v / share))
    }
    /// Where the gas at `p` is after `dt` steps, by Heun's method, and nothing if that is in a wall.
    #[must_use]
    pub fn carry(&self, p: [f64; 3], dt: f64) -> Option<[f64; 3]> {
        let u = self.wind(p)?;
        let ahead = self
            .wind(core::array::from_fn(|k| p[k] + dt * u[k]))
            .unwrap_or(u);
        Some(core::array::from_fn(|k| {
            p[k] + 0.5 * dt * (u[k] + ahead[k])
        }))
    }
}
/// Where the gas that arrives along a direction comes from, as a step through the box.
fn reach(q: usize, stride: [usize; 3]) -> isize {
    E3[q].0 as isize + stride[1] as isize * E3[q].1 as isize + stride[2] as isize * E3[q].2 as isize
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_lbm::d3q19::{CollisionModel3, collide_cell3};
    use fs_rand::StreamKey;

    /// The eight-wide collision gives what `fs-lbm`'s own gives, to the last digits that single precision has.
    #[test]
    fn it_collides_as_fs_lbm_does() {
        const TAU: f32 = 0.504;
        let mut dice = StreamKey {
            seed: 11,
            kernel: 1,
            tile: 0,
        }
        .stream();
        let mut worst = 0.0_f64;
        for _ in 0..500 {
            let mut wide = [V::of(0.0); Q3];
            let mut push = [V::of(0.0); 3];
            let mut drag = [V::of(0.0); 3];
            let mut cells = vec![];
            for lane in 0..WIDE {
                let u = core::array::from_fn(|_| 0.12 * (2.0 * dice.next_f64() - 1.0));
                let mut f = equilibrium3(1.0 + 0.02 * dice.next_normal(), u);
                for v in &mut f {
                    *v *= 1.0 + 0.05 * dice.next_normal();
                }
                let force: [f64; 3] = core::array::from_fn(|_| 0.004 * dice.next_normal());
                for q in 0..Q3 {
                    wide[q].0[lane] = f[q] as f32;
                }
                for k in 0..3 {
                    push[k].0[lane] = force[k] as f32;
                    drag[k].0[lane] = (0.2 * dice.next_f64()) as f32;
                }
                cells.push((f, force));
            }
            let (u, eddy) = collide(&mut wide, push, drag, TAU, 0.0225);
            for (lane, (f, force)) in cells.into_iter().enumerate() {
                let tau = f64::from(TAU) + 3.0 * f64::from(eddy.0[lane]);
                assert!(tau > f64::from(TAU));
                let force =
                    core::array::from_fn(|k| force[k] - f64::from(drag[k].0[lane] * u[k].0[lane]));
                let theirs = collide_cell3(
                    f,
                    CollisionModel3::Trt {
                        tau,
                        magic: f64::from(MAGIC),
                    },
                    force,
                )
                .unwrap();
                for q in 0..Q3 {
                    worst = worst.max((theirs[q] - f64::from(wide[q].0[lane])).abs());
                }
                let rho: f64 = f.iter().sum();
                let up: f64 = (0..Q3).map(|q| f64::from(E3[q].1) * f[q]).sum();
                assert!(((up + 0.5 * force[1]) / rho - f64::from(u[1].0[lane])).abs() < 1e-6);
            }
        }
        assert!(worst < 1.5e-6, "off by {worst}");
    }

    /// Gas pushed between two walls settles to the parabola that Poiseuille found.
    #[test]
    fn it_flows_between_walls_as_poiseuille_says() {
        const SIZE: [usize; 3] = [24, 18, 20];
        const HIGH: usize = SIZE[1];
        let mut gas = Gas::new(SIZE, 0.8, 0.0, |[_, y, _]| y == 0 || y == HIGH - 1);
        gas.push[0].fill(1.0e-5);
        let ends: Vec<usize> = (0..gas.wall.len())
            .filter(|&i| {
                let [x, _, z] = gas.place(i);
                !gas.wall[i] && (x == 0 || z == 0 || x + 1 == SIZE[0] || z + 1 == SIZE[2])
            })
            .collect();
        for _ in 0..3000 {
            // The ends and the sides hold what the middle does: a channel without end.
            for &i in &ends {
                let u = gas.speed(gas.cell([12, gas.place(i)[1], 10]));
                gas.hold(i, u);
            }
            gas.step();
        }
        let nu = (0.8 - 0.5) / 3.0;
        let half = (HIGH as f64 - 2.0) / 2.0;
        let top = 1.0e-5 * half * half / (2.0 * nu);
        let mid = gas.speed(gas.cell([12, HIGH / 2, 10]))[0];
        assert!((mid / top - 1.0).abs() < 0.12, "{mid} against {top}");
    }
}
