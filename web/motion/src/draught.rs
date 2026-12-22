//! The air round one bay of E-101, in three dimensions: drawn up from the pavement, through the fan ring, the plenum
//! and the finned tubes.
//!
//! The flow is a box of `gas.rs`. Nothing sets the speed of the air in it. Five lines of force go round where the five
//! blades are, with the lift that `fs-airscrew` finds on each part of a blade, and the tubes hold the air back; what
//! moves, and how it swirls and rolls up behind the blade tips, is the lattice's answer. Threads of smoke are let
//! into it from fixed wands, as in a wind tunnel, and every bit of smoke goes where the air there goes.

use fs_math::det;

use crate::cooler::{BLADES, Fan, RADIUS};
use crate::gas::Gas;

/// Cells along x, y and z, the size of one [m], and the place of the fan's hub among them.
const SIZE: [usize; 3] = [40, 38, 40];
pub const CELL: f64 = 0.13;
const HUB: [f64; 3] = [19.5, 17.0, 19.5];
/// Time one step of the lattice stands for [s].
pub const DT: f64 = 1.9e-3;
const TAU: f32 = 0.508;
const EDDIES: f32 = 0.032;
/// The bay [m]: half its width, the fan ring's mouth, the plenum's floor, and the tubes' lower and upper face.
const HALF: f64 = 2.15;
const RING: f64 = 1.785;
const MOUTH: f64 = -0.34;
const DECK: f64 = 0.24;
const TUBES: [f64; 2] = [1.0, 1.3];
/// Pressure lost across the tubes, in velocity heads of the air that faces them.
const LOSS: f64 = 27.0;
/// Wands stand in rings under the fan: how many, how far out [m]. The lowest stand this high [m].
const WANDS: [(usize, f64); 3] = [(7, 0.62), (11, 1.28), (14, 2.05)];
const LOW: f64 = -1.62;
pub const THREADS: usize = 32;
/// Bits of smoke in a thread, and the time between two of them [s]. A blade passes 22 times a second and shakes the
/// air each time: five bits to each pass draw that as the ripple it is.
pub const BITS: usize = 252;
const EVERY: f64 = 0.009;
/// Numbers per bit of smoke sent to the page: x, y, z [m], and how far the tubes have warmed it, 0 to 1, or -1 for none.
pub const BIT: usize = 4;

pub struct Draught {
    air: Gas,
    /// Cells on the open faces of the box, each with the cell inside it and the wind it is held at.
    rim: Vec<(usize, usize, [f64; 3])>,
    /// Cells between the tubes, how many deep they are, and the cells the blades touched last.
    tubes: Vec<usize>,
    deep: f64,
    touched: Vec<usize>,
    /// Cells of the fan's face, just over the blades.
    face: Vec<usize>,
    /// How far the force of the blades has come up since the start, so that it does not hit still air like a blast.
    grip: f64,
    owed: f64,
    /// Time since the last bits of smoke were let in, and since the fan started [s].
    since: f64,
    age: f64,
    head: usize,
    smoke: Vec<[f64; 4]>,
}
const GONE: [f64; 4] = [0.0, -9.0, 0.0, -1.0];

fn metres(p: [usize; 3]) -> [f64; 3] {
    core::array::from_fn(|k| (p[k] as f64 - HUB[k]) * CELL)
}
fn wall(p: [usize; 3]) -> bool {
    let [x, y, z] = metres(p);
    let (r, out) = (det::hypot(x, z), x.abs().max(z.abs()));
    let half = 0.5 * CELL;
    let ring = (RING..RING + CELL).contains(&r) && (MOUTH..DECK + half).contains(&y);
    let deck = r > RING && out < HALF + half && (y - DECK).abs() <= half;
    let side = (out - HALF).abs() <= half && (DECK - half..TUBES[1]).contains(&y);
    let hub = r < 0.27 && y.abs() < CELL;
    p[1] == 0 || ring || deck || side || hub
}

impl Draught {
    #[must_use]
    pub fn new() -> Self {
        let air = Gas::new(SIZE, TAU, EDDIES, wall);
        let (mut rim, mut tubes, mut face) = (vec![], vec![], vec![]);
        let mut rows = vec![];
        for i in (0..air.wall.len()).filter(|i| !air.wall[*i]) {
            let p = air.place(i);
            let inner = core::array::from_fn(|k| p[k].clamp(1, SIZE[k] - 2));
            if inner != p {
                rim.push((i, air.cell(inner), [0.0; 3]));
            }
            let [x, y, z] = metres(p);
            if (TUBES[0]..TUBES[1]).contains(&y) && x.abs().max(z.abs()) < HALF {
                tubes.push(i);
                if !rows.contains(&p[1]) {
                    rows.push(p[1]);
                }
            }
            if p[1] == HUB[1] as usize + 1 && det::hypot(x, z) < RADIUS {
                face.push(i);
            }
        }
        let smoke = vec![GONE; THREADS * BITS];
        Self {
            air,
            rim,
            tubes,
            deep: rows.len() as f64,
            touched: vec![],
            face,
            grip: 0.0,
            owed: 0.0,
            since: 0.0,
            age: 0.0,
            head: 0,
            smoke,
        }
    }

    /// Where a wand lets its smoke out [m].
    fn wand(mut i: usize) -> [f64; 3] {
        for (ring, (n, r)) in WANDS.into_iter().enumerate() {
            if i < n {
                let (s, c) = det::sin_cos(
                    core::f64::consts::TAU * (i as f64 + 0.37 * ring as f64) / n as f64,
                );
                return [r * c, LOW + 0.18 * ring as f64, r * s];
            }
            i -= n;
        }
        [0.0; 3]
    }

    /// Mean speed of the air through the fan [m/s].
    #[must_use]
    pub fn speed(&self) -> f64 {
        let sum: f64 = self.face.iter().map(|i| self.air.speed(*i)[1]).sum();
        sum / self.face.len() as f64 * CELL / DT
    }

    /// Moves on by `dt` seconds of the fan's own time.
    pub fn step(&mut self, dt: f64, fan: &Fan) {
        self.age += dt;
        self.owed = (self.owed + dt).min(4.0 * DT);
        while self.owed >= DT {
            self.owed -= DT;
            self.blow(fan, fan.theta - fan.omega * self.owed);
        }
        // Smoke goes on evenly, also between two steps of the lattice.
        for s in self.smoke.iter_mut().filter(|s| s[3] >= 0.0) {
            let cells: [f64; 3] = core::array::from_fn(|k| s[k] / CELL + HUB[k]);
            *s = self.air.carry(cells, dt / DT).map_or(GONE, |next| {
                let p: [f64; 3] = core::array::from_fn(|k| (next[k] - HUB[k]) * CELL);
                let climb = (p[1].min(TUBES[1]) - s[1].max(TUBES[0])).max(0.0);
                [
                    p[0],
                    p[1],
                    p[2],
                    (s[3] + climb / (TUBES[1] - TUBES[0])).min(1.0),
                ]
            });
        }
        self.since += dt;
        while self.since >= EVERY {
            self.since -= EVERY;
            self.head = (self.head + 1) % BITS;
            for t in 0..THREADS {
                let [x, y, z] = Self::wand(t);
                self.smoke[t * BITS + self.head] = [x, y, z, 0.0];
            }
        }
    }

    /// Whether the threads of smoke have had time to reach their full length.
    #[must_use]
    pub fn full(&self) -> bool {
        self.age > BITS as f64 * EVERY
    }

    /// Puts the force of the blades on the air they pass through.
    fn beat(&mut self, fan: &Fan, theta: f64) {
        for i in self.touched.drain(..) {
            for push in &mut self.air.push {
                push[i] = 0.0;
            }
        }
        // Newtons on a cell of air, as an acceleration in cells and steps.
        self.grip += (1.0 - self.grip) * 0.01;
        let scale = self.grip * DT * DT / (CELL * 1.2 * CELL * CELL * CELL);
        let parts = 26;
        let long = 0.8 * RADIUS / f64::from(parts) / f64::from(BLADES);
        for blade in 0..BLADES {
            let (s, c) =
                det::sin_cos(theta + core::f64::consts::TAU * f64::from(blade) / f64::from(BLADES));
            for j in 0..parts {
                let r = RADIUS * (0.2 + 0.8 * (f64::from(j) + 0.5) / f64::from(parts));
                let (lift, twist) = fan.load(r / RADIUS);
                // It turns from +x toward -z and takes the air along. The chord is spread over three points.
                let force = [-s * twist * long / r, lift * long, -c * twist * long / r];
                for lead in [-0.1, 0.0, 0.1] {
                    let at = [r * c - lead * s, 0.0, -r * s - lead * c];
                    let mut hit = [(0, 0.0); 8];
                    let mut n = 0;
                    self.air
                        .around(core::array::from_fn(|k| at[k] / CELL + HUB[k]), |i, w| {
                            hit[n] = (i, w);
                            n += 1;
                        });
                    for &(i, w) in &hit[..n] {
                        for k in 0..3 {
                            self.air.push[k][i] += (w * scale / 3.0 * force[k]) as f32;
                        }
                        self.touched.push(i);
                    }
                }
            }
        }
    }

    fn blow(&mut self, fan: &Fan, theta: f64) {
        self.beat(fan, theta);
        let drag = 0.5 * LOSS / self.deep;
        for &i in &self.tubes {
            let u = self.air.speed(i);
            let fast = det::sqrt(u[0] * u[0] + u[1] * u[1] + u[2] * u[2]);
            // The tubes run along x, and their fins stand 2.5 mm apart across them: hardly any air can slip that way.
            for (k, more) in [60.0, 1.0, 1.0].into_iter().enumerate() {
                self.air.drag[k][i] = (drag * fast * more) as f32;
            }
        }
        // Beyond the box the air is at rest and at even pressure. It follows what goes on inside, and not at once.
        for (i, inner, wind) in &mut self.rim {
            let u = self.air.speed(*inner);
            for k in 0..3 {
                wind[k] += 0.03 * (u[k].clamp(-0.15, 0.15) - wind[k]);
            }
            self.air.hold(*i, *wind);
        }
        self.air.step();
    }

    /// The smoke, thread by thread, each from its wand on.
    #[must_use]
    pub fn threads(&self) -> Vec<f32> {
        let bit = |t: usize, b: usize| {
            self.smoke[t * BITS + (self.head + BITS - b) % BITS].map(|v| v as f32)
        };
        (0..THREADS)
            .flat_map(|t| (0..BITS).flat_map(move |b| bit(t, b)))
            .collect()
    }
}

impl Default for Draught {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cooler::Cooler;

    /// The lattice and the blade theory agree on how much air the fan moves, and the air behind the blades swirls their way.
    #[test]
    fn the_fan_moves_the_air_that_its_blades_say_it_does() {
        let mut c = Cooler::new();
        c.fans[0].want = 0.8;
        for _ in 0..900 {
            c.step(1.0 / 60.0);
        }
        let mut d = Draught::new();
        let mut mean = 0.0;
        for i in 0..1800 {
            c.step(DT);
            d.step(DT, &c.fans[0]);
            let (place, speed) = d.air.fastest();
            assert!(speed < 0.3, "{speed} at {place:?} in step {i}");
            if i >= 1200 {
                mean += d.speed() / 600.0;
            }
        }
        let says = c.fans[0].air;
        assert!(
            (mean / says - 1.0).abs() < 0.25,
            "the lattice has {mean} m/s, the blades say {says}"
        );
        let mut round = 0.0;
        for i in (0..d.air.wall.len()).filter(|i| !d.air.wall[*i]) {
            let ([x, y, z], u) = (metres(d.air.place(i)), d.air.speed(i));
            if (0.3..0.9).contains(&y) && det::hypot(x, z) < 1.5 {
                round += z * u[0] - x * u[2];
            }
        }
        assert!(round > 0.0, "the air turns with the blades: {round}");
        // Smoke from under the fan has come out over the tubes, warmed.
        let out = d.smoke.iter().filter(|s| s[1] > 1.5 && s[3] > 0.9).count();
        let top = d.smoke.iter().map(|s| s[1]).fold(-9.0, f64::max);
        assert!(
            out > 180,
            "{out} bits of smoke are through, and the highest is at {top} m"
        );
    }
}
