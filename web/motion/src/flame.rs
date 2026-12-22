//! F-201, inside the Claus reaction furnace: a swirling, turbulent flame between brick walls, in three dimensions.
//!
//! The flow is a box of `gas.rs`: `fs-lbm`'s D3Q19 lattice. Acid gas comes down the gun on the axis and air through
//! the annulus round it, turned by the swirl vanes, into a burner tile that widens to the furnace. How the two have
//! mixed is a conserved scalar carried by that flow. The temperature at each mixture is `claus.rs`'s: the equilibrium of
//! 25 gases from NASA's tables, which the published reaction rates reach within a twentieth of a second at this heat.
//! The two gases come in as the balance of the whole plant has them. The density is constant, with Boussinesq lift, and
//! the page says how much it is slowed down.
//!
//! Soot is followed as particles: each one goes where the gas takes it and glows at the gas's temperature.

use fs_math::det;
use fs_rand::{Stream, StreamKey};

use crate::claus::{self, Gases};
use crate::gas::Gas;
use crate::weather::Weather;

/// Cells across the furnace, and the box round it with a layer of wall.
pub const N: usize = 32;
pub const BOX: usize = N + 2;
/// Cells along the box, which starts a few cells before the burner's face.
pub const NX: usize = 92;
/// Size of a cell [m].
pub const CELL: f64 = crate::given::FURNACE_BORE.value / N as f64;
/// The burner's face, how far its tile reaches from there, and the choke ring two thirds of the way down [cells].
pub const FACE: usize = 3;
pub const TILE: usize = 7;
pub const CHOKE: core::ops::Range<usize> = 61..64;
pub const CHOKE_RADIUS: f64 = 0.33 * N as f64;
/// Radii of the acid-gas gun, of its lip and of the air annulus [cells].
pub const GUN: f64 = 0.130 * N as f64;
pub const LIP: f64 = 0.165 * N as f64;
pub const AIR: f64 = 0.295 * N as f64;
/// Air's speed round the axis over its speed along it, at the outside of the annulus: vanes at 40 degrees.
pub const SWIRL: f64 = 0.84;
/// Speed of the air at full load [cells a step]. The acid gas's follows from its share of all that comes in, by weight.
const DRAUGHT: f64 = 0.075;
/// The coldest that anything in here can be [K], and the temperature that counts as a full 1 of heat.
pub const COLD_K: f64 = 320.0;
pub const FLAME_K: f64 = 2320.0;
/// Shares of acid gas at which the temperature is worked out. Between them it is a straight line.
const SHARES: usize = 65;
/// Molecular part of the relaxation time, and Smagorinsky's constant squared.
const TAU: f32 = 0.504;
const EDDIES: f32 = 0.04;
/// Lift on a gas of heat 1 [cells a step squared]: gravity, in the time that the hot gas really takes to cross a cell.
const LIFT: f32 = 2.0e-5;
/// Turbulent Schmidt number: eddies mix the gases a little better than they mix momentum.
const SCHMIDT: f32 = 0.7;
/// Full scale of the velocities in a saved furnace [cells a step].
const FASTEST: f64 = 0.2;
pub const SOOT: usize = 2400;
/// Numbers per particle sent to the page: x, y, z [m], heat 0 to 1, and its last move [m].
pub const FLECK: usize = 7;

const MID: f64 = (BOX as f64 - 1.0) / 2.0;
const AWAY: [f64; 6] = [0.0, -9.0, 0.0, 0.0, 0.0, 0.0];

fn off_axis([_, y, z]: [usize; 3]) -> f64 {
    det::hypot(y as f64 - MID, z as f64 - MID)
}
/// Inner radius of the brickwork at a cell along the furnace [cells].
#[must_use]
pub fn bore(x: usize) -> f64 {
    let full = N as f64 / 2.0;
    if x < FACE {
        0.0
    } else if x <= FACE + TILE {
        AIR + 0.5 + (full - AIR - 3.0) * (x - FACE) as f64 / TILE as f64
    } else if CHOKE.contains(&x) {
        CHOKE_RADIUS
    } else {
        full
    }
}
fn wall(p: [usize; 3]) -> bool {
    let r = off_axis(p);
    r > bore(p[0]) || (p[0] == FACE && ((GUN..LIP).contains(&r) || r > AIR))
}

pub struct Flame {
    air: Gas,
    fire: Fire,
    /// The cells that hold gas and are not held themselves.
    free: Vec<u32>,
    /// 1 where a cell and the next one along x, y or z both hold gas, else 0.
    open: [Vec<f32>; 3],
    /// Inlet cells with their velocity at full load and their mixture, and outlet cells.
    inlet: Vec<(usize, [f64; 3], f32)>,
    outlet: Vec<usize>,
    /// Share of the fluid that came in as acid gas.
    mix: Vec<f32>,
    rise: Vec<f32>,
    flux: Vec<f32>,
    change: Vec<f32>,
    /// Place [cells] and last move of every particle. A y below zero means that it is not in the furnace.
    soot: Vec<[f64; 6]>,
    noise: Stream,
    gust: [f64; 3],
    /// Load, 0 to 1.
    pub load: f64,
    shown: f64,
}

/// What burns: the heat of the gas at each mixture, 0 at `COLD_K` and 1 at `FLAME_K`, and the share of acid gas in all
/// that comes in, by weight.
#[derive(Clone)]
pub struct Fire {
    heat: [f32; SHARES],
    pub share: f64,
}
impl Fire {
    /// From the chemistry, in this weather's air.
    ///
    /// # Errors
    /// When the solver refuses the published feeds.
    pub fn new(gases: &Gases, weather: &Weather) -> Result<Self, String> {
        let sheet = claus::sheet(gases, weather, SHARES)?;
        let f = claus::furnace(gases, 1.0, weather)?;
        let heat = core::array::from_fn(|i| {
            ((sheet[i] - COLD_K) / (FLAME_K - COLD_K)).clamp(0.0, 1.0) as f32
        });
        Ok(Self {
            heat,
            share: f.acid_kg / (f.acid_kg + f.air_kg),
        })
    }
    #[inline(always)]
    fn heat(&self, z: f32) -> f32 {
        let at = z.clamp(0.0, 1.0) * (SHARES as f32 - 1.0);
        let i = (at as usize).min(SHARES - 2);
        self.heat[i] + (self.heat[i + 1] - self.heat[i]) * (at - i as f32)
    }
    /// The mixture at which it is hottest.
    #[must_use]
    pub fn hottest(&self) -> f64 {
        (0..SHARES)
            .max_by(|a, b| self.heat[*a].total_cmp(&self.heat[*b]))
            .unwrap_or(0) as f64
            / (SHARES as f64 - 1.0)
    }
}
/// Cells between the burner and the boiler's end that hold gas.
#[must_use]
pub fn cells() -> usize {
    (FACE + 1..NX - 1)
        .flat_map(|x| (0..BOX * BOX).map(move |i| [x, i / BOX, i % BOX]))
        .filter(|p| !wall(*p))
        .count()
}
/// Room for gas between the burner and the boiler [m3].
#[must_use]
pub fn volume() -> f64 {
    (FACE + 1..NX - 1)
        .map(|x| core::f64::consts::PI * det::powi(bore(x) * CELL, 2) * CELL)
        .sum()
}

impl Flame {
    /// The furnace full of still, cold air.
    #[must_use]
    pub fn cold(seed: u64, fire: Fire) -> Self {
        let air = Gas::new([NX, BOX, BOX], TAU, EDDIES, wall);
        let all = air.wall.len();
        let holds = |i: usize| i < all && !air.wall[i];
        let open = air.stride.map(|s| {
            (0..all)
                .map(|i| f32::from(holds(i) && holds(i + s)))
                .collect()
        });
        let (mut inlet, mut outlet, mut free) = (vec![], vec![], vec![]);
        for i in (0..all).filter(|i| holds(*i)) {
            let p = air.place(i);
            let r = off_axis(p);
            if p[0] == NX - 1 {
                outlet.push(i);
            } else if p[0] > FACE {
                free.push(i as u32);
            } else if r < GUN {
                inlet.push((i, [0.0; 3], 1.0));
            } else {
                // Solid-body swirl from the vanes, over an even axial speed.
                let around = DRAUGHT * SWIRL / AIR;
                inlet.push((
                    i,
                    [
                        DRAUGHT,
                        -around * (p[2] as f64 - MID),
                        around * (p[1] as f64 - MID),
                    ],
                    0.0,
                ));
            }
        }
        let mut this = Self {
            air,
            fire: fire.clone(),
            free,
            open,
            inlet,
            outlet,
            mix: vec![0.0; all],
            rise: vec![0.0; all],
            flux: vec![0.0; all],
            change: vec![0.0; all],
            soot: vec![AWAY; SOOT],
            noise: StreamKey {
                seed,
                kernel: 0x464C_414D,
                tile: 0,
            }
            .stream(),
            gust: [0.0; 3],
            load: 0.6,
            shown: 0.6,
        };
        this.feed(fire);
        this
    }

    /// Burns this from now on. The acid gas has to bring its share of the whole through the cells that the gun covers.
    pub fn feed(&mut self, fire: Fire) {
        let gun = self.inlet.iter().filter(|(_, _, mix)| *mix > 0.5).count() as f64;
        let throat = self.inlet.len() as f64 - gun;
        let jet = DRAUGHT * throat / gun * fire.share / (1.0 - fire.share);
        for (_, u, _) in self.inlet.iter_mut().filter(|(_, _, mix)| *mix > 0.5) {
            u[0] = jet;
        }
        self.fire = fire;
    }

    /// The furnace after it has burned for a while: this solver's own state, saved by `motion/warm.ts`.
    #[must_use]
    pub fn new(seed: u64, fire: Fire) -> Self {
        let mut this = Self::cold(seed, fire);
        for (saved, i) in include_bytes!("furnace.bin")
            .chunks_exact(4)
            .zip(&this.free)
        {
            let i = *i as usize;
            this.mix[i] = f32::from(saved[0]) / 255.0;
            this.air.hold(
                i,
                [saved[1], saved[2], saved[3]]
                    .map(|v| f64::from(v.cast_signed()) / 127.0 * FASTEST),
            );
        }
        // Soot is everywhere in a furnace that has burned for a while.
        for k in 0..SOOT {
            let i = this.free[(this.noise.next_f64() * this.free.len() as f64) as usize] as usize;
            if this.fire.heat(this.mix[i]) > 0.25 {
                let p = this.air.place(i).map(|v| v as f64);
                this.soot[k] = [p[0], p[1], p[2], 0.0, 0.0, 0.0];
            }
        }
        // The stresses in the gas follow from the flow within a few steps.
        for _ in 0..10 {
            this.step();
        }
        this
    }

    /// What `new` starts from: the mixture and the three parts of the velocity, a byte each, gas cell by gas cell.
    #[must_use]
    pub fn keep(&self) -> Vec<u8> {
        let part =
            |v: f64| (((v / FASTEST).clamp(-1.0, 1.0) * 127.0).round() as i8).cast_unsigned();
        let one = |i: &u32| {
            let [x, y, z] = self.air.speed(*i as usize).map(part);
            [(self.mix[*i as usize] * 255.0).round() as u8, x, y, z]
        };
        self.free.iter().flat_map(one).collect()
    }

    pub fn step(&mut self) {
        // The dampers take a moment to follow the load, and the fan and the duct leave the flow a few percent uneven.
        self.shown += (self.load.clamp(0.0, 1.0) - self.shown) * 0.01;
        for g in &mut self.gust {
            *g += 0.05 * (0.6 * self.noise.next_normal() - *g);
        }
        for (lift, z) in self.air.push[1].iter_mut().zip(&self.mix) {
            *lift = LIFT * self.fire.heat(*z);
        }
        self.ends();
        self.air.step();
        self.ends();
        self.mingle();
        self.drift();
    }

    /// Holds the gas at the burner and at the boiler's end.
    fn ends(&mut self) {
        let speed = self.shown.max(0.3);
        let g = self.gust;
        for &(i, u, mix) in &self.inlet {
            self.air.hold(
                i,
                [
                    u[0] * speed * (1.0 + 0.3 * g[0]),
                    (u[1] + 0.02 * g[1]) * speed,
                    (u[2] + 0.02 * g[2]) * speed,
                ],
            );
            self.mix[i] = mix;
        }
        for &i in &self.outlet {
            // The boiler's tubes keep the pressure at the end wall even.
            let u = self.air.speed(i - 1);
            self.air.hold(i, [u[0].max(0.0), u[1], u[2]]);
            self.mix[i] = self.mix[i - 1];
        }
    }

    /// Carries the mixture one step: upwind fluxes with van Leer's limiter, and the mixing done by the small eddies.
    fn mingle(&mut self) {
        // Half of the harmonic mean of two slopes that agree in sign, and nothing of two that do not.
        let limited = |a: f32, b: f32| if a * b > 0.0 { a * b / (a + b) } else { 0.0 };
        let all = self.mix.len();
        self.change.fill(0.0);
        for (axis, s) in self.air.stride.into_iter().enumerate() {
            for (((r, o), here), on) in self
                .rise
                .iter_mut()
                .zip(&self.open[axis])
                .zip(&self.mix)
                .zip(&self.mix[s..])
            {
                *r = o * (on - here);
            }
            // Through the face between a cell and the next: `back`, `at` and `ahead` are the slopes round it.
            let m = all - 3 * s;
            let (here, on) = (&self.mix[s..s + m], &self.mix[2 * s..2 * s + m]);
            let u = &self.air.u[axis];
            let (u0, u1) = (&u[s..s + m], &u[2 * s..2 * s + m]);
            let (e0, e1) = (&self.air.eddy[s..s + m], &self.air.eddy[2 * s..2 * s + m]);
            let (back, at, ahead) = (
                &self.rise[..m],
                &self.rise[s..s + m],
                &self.rise[2 * s..2 * s + m],
            );
            let open = &self.open[axis][s..s + m];
            let flux = &mut self.flux[s..s + m];
            for i in 0..m {
                let speed = 0.5 * (u0[i] + u1[i]);
                let carried = if speed > 0.0 {
                    here[i] + limited(back[i], at[i])
                } else {
                    on[i] - limited(ahead[i], at[i])
                };
                let spread = 0.0012 + (0.5 / SCHMIDT) * (e0[i] + e1[i]);
                flux[i] = open[i] * speed * carried - spread * at[i];
            }
            self.flux[..s].fill(0.0);
            self.flux[s + m..].fill(0.0);
            for ((c, before), after) in self.change[s..]
                .iter_mut()
                .zip(&self.flux[..all - s])
                .zip(&self.flux[s..])
            {
                *c += before - after;
            }
        }
        for (z, c) in self.mix.iter_mut().zip(&self.change) {
            *z = (*z + c).clamp(0.0, 1.0);
        }
    }

    /// Heat of the gas between the cells.
    fn warmth(&self, p: [f64; 3]) -> f64 {
        let mut hot = 0.0;
        let share = self
            .air
            .around(p, |i, w| hot += w * f64::from(self.fire.heat(self.mix[i])));
        if share > 0.0 { hot / share } else { 0.0 }
    }

    /// Moves the soot with the gas. It forms at the lip of the gun, where the two gases meet, and is replaced when it
    /// has left the furnace or burned out.
    fn drift(&mut self) {
        for k in 0..self.soot.len() {
            let s = self.soot[k];
            let p = [s[0], s[1], s[2]];
            let next = if s[1] > -1.0 {
                self.air.carry(p, 1.0)
            } else {
                None
            };
            self.soot[k] = match next {
                Some(q)
                    if (p[0] < (FACE + 12) as f64 || self.warmth(p) > 0.15)
                        && p[0] < NX as f64 - 3.0 =>
                {
                    [q[0], q[1], q[2], q[0] - p[0], q[1] - p[1], q[2] - p[2]]
                }
                None if self.noise.next_f64() < 0.012 => {
                    let r = GUN + (LIP - GUN + 0.6) * self.noise.next_f64() - 0.3;
                    let (sin, cos) = det::sin_cos(core::f64::consts::TAU * self.noise.next_f64());
                    [
                        FACE as f64 + 1.0 + self.noise.next_f64(),
                        MID + r * cos,
                        MID + r * sin,
                        0.0,
                        0.0,
                        0.0,
                    ]
                }
                _ => AWAY,
            };
        }
    }

    /// Heat of the gas and its mixture, two bytes a cell, over the whole box: x first, then y upward, then z.
    #[must_use]
    pub fn field(&self) -> Vec<u8> {
        let mut out = vec![0; self.mix.len() * 2];
        for ((to, z), wall) in out.chunks_exact_mut(2).zip(&self.mix).zip(&self.air.wall) {
            if !wall {
                to[0] = (self.fire.heat(*z) * 255.0) as u8;
                to[1] = (z * 255.0) as u8;
            }
        }
        out
    }

    /// The soot: place from the middle of the burner's face [m], heat, and last move [m].
    #[must_use]
    pub fn flecks(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(SOOT * FLECK);
        for s in &self.soot {
            let hot = if s[1] < -1.0 {
                0.0
            } else {
                self.warmth([s[0], s[1], s[2]])
            };
            out.extend(
                [s[0] - FACE as f64 - 0.5, s[1] - MID, s[2] - MID].map(|v| (v * CELL) as f32),
            );
            out.push(hot as f32);
            out.extend([s[3], s[4], s[5]].map(|v| (v * CELL) as f32));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fire() -> Fire {
        Fire::new(&Gases::new().unwrap(), &Weather::dawn()).unwrap()
    }

    /// What leaves is mixed in the proportion that the plant's balance sent in, and is about as hot as the balance says.
    #[test]
    fn the_outlet_is_what_the_balance_says() {
        let mut f = Flame::new(5, fire());
        f.load = 1.0;
        let (mut mix, mut hot, mut flow) = (0.0, 0.0, 0.0);
        for step in 0..2400 {
            f.step();
            if step < 900 {
                continue;
            }
            for i in (0..f.mix.len()).filter(|i| f.air.place(*i)[0] == NX - 4 && !f.air.wall[*i]) {
                let u = f.air.speed(i)[0];
                flow += u;
                mix += u * f64::from(f.mix[i]);
                hot += u * f64::from(f.fire.heat(f.mix[i]));
            }
        }
        let celsius = COLD_K + (FLAME_K - COLD_K) * hot / flow - 273.15;
        println!(
            "outlet: share {:.3} for {:.3}, {celsius:.0} C; hottest at {:.3}; room {:.1} m3",
            mix / flow,
            f.fire.share,
            f.fire.hottest(),
            volume()
        );
        assert!(
            (mix / flow - f.fire.share).abs() < 0.03,
            "{} for {}",
            mix / flow,
            f.fire.share
        );
        assert!((1180.0..1420.0).contains(&celsius), "{celsius}");
    }

    /// The saved start is a furnace that this solver keeps burning, and its velocities fit their scale.
    #[test]
    fn the_saved_furnace_is_one_the_solver_agrees_with() {
        let mut f = Flame::new(3, fire());
        let warmth = |f: &Flame| {
            f.free
                .iter()
                .map(|i| f64::from(f.fire.heat(f.mix[*i as usize])))
                .sum::<f64>()
        };
        let first = warmth(&f);
        let mut mean = 0.0;
        for _ in 0..1200 {
            f.step();
            mean += warmth(&f) / 1200.0;
            let (place, speed) = f.air.fastest();
            assert!(speed < 1.4 * FASTEST, "{speed} at {place:?}");
        }
        assert!(
            (first - mean).abs() < 0.12 * mean,
            "it starts with {first} and burns on with {mean}"
        );
    }

    /// What goes in comes out: the flow through the choke is the flow through the burner.
    #[test]
    fn gas_is_neither_made_nor_lost() {
        let mut f = Flame::new(5, fire());
        let through = |f: &Flame, x: usize| {
            (0..f.mix.len())
                .filter(|i| f.air.place(*i)[0] == x && !f.air.wall[*i])
                .map(|i| f.air.speed(i)[0])
                .sum::<f64>()
        };
        let (mut burner, mut choke) = (0.0, 0.0);
        for _ in 0..800 {
            f.step();
            burner += through(&f, FACE);
            choke += through(&f, CHOKE.start + 1);
        }
        assert!(
            (burner - choke).abs() < 0.08 * burner,
            "{burner} in, {choke} past the choke"
        );
    }

    #[test]
    fn it_swirls_and_never_burns_the_same_way_twice() {
        let mut f = Flame::new(7, fire());
        let turn = |i: &u32| {
            let ([_, y, z], u) = (f.air.place(*i as usize), f.air.speed(*i as usize));
            (y as f64 - MID) * u[2] - (z as f64 - MID) * u[1]
        };
        let spin: f64 = f
            .free
            .iter()
            .filter(|i| (8..26).contains(&f.air.place(**i as usize)[0]))
            .map(turn)
            .sum();
        assert!(spin > 0.0, "the vanes turn the air one way: {spin}");
        let first = f.field();
        for _ in 0..200 {
            f.step();
        }
        let moved = first
            .iter()
            .zip(f.field())
            .step_by(2)
            .filter(|(a, b)| a.abs_diff(*b) > 20)
            .count();
        assert!(moved > 1500, "{moved} cells changed");
        let glowing = f.flecks().chunks(FLECK).filter(|s| s[3] > 0.3).count();
        assert!(glowing > SOOT / 6, "{glowing} flecks of soot glow");
    }
}
