//! The sulfur stockpile: crushed lumps ride a belt, leave the head pulley, fall and roll down a heap of their own kind.
//!
//! Every lump is a rigid sphere of its own size with spin, under gravity, with spring-and-dashpot contact, sliding
//! friction and rolling resistance against its neighbours. The heap's outer layers are such lumps too, thousands of
//! them. Deeper than that, where no eye and no lump reaches, it is a cone with a rough bed: lumps half sunk in it, which
//! hold still as the buried ones do. The rest were poured over that and left to settle by this same code (`pack`), and
//! `pile.bin` is where they lay when they stopped. A lump at rest sleeps until something hits it hard or what it leans
//! on moves away. A lump that comes to rest stays where it is, so the heap grows.

use fs_math::det;
use fs_rand::{Stream, StreamKey};

/// Most lumps awake at once, on the belt, in the air or rolling, and most places for sleeping ones.
pub const AWAKE: usize = 460;
pub const PLACES: usize = 10_400;
/// Numbers per lump sent to the page: x, y, z, its kind plus its radius, and the turn as a quaternion x, y, z, w.
pub const LUMP: usize = 8;
/// Shapes and shades a lump can have. It keeps its own for good.
const KINDS: u8 = 16;
/// Repose of crushed bulk sulfur [rad]: 35 degrees.
pub const REPOSE: f64 = 0.610_865_238_198_015_3;
/// Belt speed [m/s], slope [rad], head pulley radius [m], and how much of the belt is simulated [m].
pub const BELT: f64 = 1.5;
pub const SLOPE: f64 = 0.244_346_095_279_206_1;
pub const PULLEY: f64 = 0.25;
pub const RUN: f64 = 9.0;
/// Head pulley's axle above the ground, the heap's base radius, and that of the cone inside its outer layers [m].
pub const HEAD: f64 = 5.6;
pub const HEAP: f64 = 5.4;
pub const CORE: f64 = 5.18;
/// Radius of the smallest lump, and how much more the largest has [m].
const LEAST: f64 = 0.058;
const MORE: f64 = 0.044;
/// Lumps a second at full recovery.
const FEED: f64 = 15.0;
const G: f64 = 9.81;
const DENSITY: f64 = 2000.0;
/// Bulk density of the heap [t/m3].
const BULK: f64 = 1.2;
/// Columns that the sleeping lumps are sorted into: how many along each side, and how wide [m].
const SIDE: usize = 84;
const WIDE: f64 = 0.2;
/// Lumps that a column keeps. The lowest one goes under the cone when another lies down on top.
const DEEP: usize = 7;

#[derive(Clone, Copy, PartialEq)]
enum Where {
    Waiting,
    Belt,
    Loose,
}
#[derive(Clone, Copy)]
struct Lump {
    at: Where,
    p: [f64; 3],
    v: [f64; 3],
    w: [f64; 3],
    q: [f64; 4],
    r: f64,
    kind: u8,
    /// Along the belt from the tail, or time at rest once loose.
    s: f64,
}
impl Lump {
    fn new(r: f64, kind: u8) -> Self {
        Self {
            at: Where::Waiting,
            p: [0.0, -5.0, 0.0],
            v: [0.0; 3],
            w: [0.0; 3],
            q: [1.0, 0.0, 0.0, 0.0],
            r,
            kind,
            s: 0.0,
        }
    }
}
/// A lump at rest.
#[derive(Clone, Copy)]
struct Still {
    p: [f64; 3],
    q: [f64; 4],
    r: f64,
    kind: u8,
    /// Part of the bed: the lumps over it hold it, and nothing wakes it.
    bed: bool,
}

pub struct Heap {
    lumps: Vec<Lump>,
    dice: Stream,
    owed: f64,
    pub want: f64,
    pub travel: f64,
    pub belt: f64,
    pub running: bool,
    /// Where the heap's axis stands beyond the head pulley [m].
    pub reach: f64,
    places: Vec<Option<Still>>,
    free: Vec<u32>,
    columns: Vec<Vec<u32>>,
    /// How much the cone has grown in each column [m].
    grown: Vec<f64>,
    /// Places that changed since the page last asked.
    changed: Vec<u32>,
    /// Mass that has come to rest since the start [t].
    added: f64,
}

type P3 = [f64; 3];
fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn mass(r: f64) -> f64 {
    DENSITY * 4.0 / 3.0 * core::f64::consts::PI * r * r * r
}

/// Radius of a crushed lump: many small ones, few large.
fn size(dice: &mut Stream) -> f64 {
    LEAST + MORE * dice.next_f64() * dice.next_f64()
}

/// The force of one contact on the lump that `slip` belongs to: `gap` is below zero where the two overlap, `n` points
/// at that lump, and `m` is their reduced mass.
fn contact(gap: f64, n: P3, slip: P3, m: f64) -> (P3, f64) {
    let k = m * 9.0e4;
    let vn = dot(slip, n);
    let push = (-k * gap - 0.75 * det::sqrt(k * m) * vn).max(0.0);
    let t: P3 = core::array::from_fn(|i| slip[i] - vn * n[i]);
    let speed = det::sqrt(dot(t, t)).max(1e-9);
    let rub = (0.62 * push).min(m * speed * 260.0) / speed;
    (core::array::from_fn(|i| push * n[i] - rub * t[i]), push)
}
/// Angular lumps do not roll like marbles: a moment against the spin, up to a share of the load.
fn roll(l: &Lump, push: f64, h: f64) -> f64 {
    let speed = det::sqrt(dot(l.w, l.w)).max(1e-9);
    (0.34 * l.r * push).min(0.2 * mass(l.r) * l.r * l.r * speed / h) / speed
}

impl Heap {
    /// The heap as it was packed, with the belt running.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut this = Self::bare(seed, AWAKE);
        for b in include_bytes!("pile.bin").chunks_exact(12) {
            let far = |i: usize| f64::from(i16::from_le_bytes([b[i], b[i + 1]])) / 4000.0;
            let q = [b[8], b[9], b[10], b[11]].map(|v| f64::from(v.cast_signed()));
            let norm = det::sqrt(q.iter().map(|v| v * v).sum::<f64>()).max(1.0);
            this.lie(Still {
                p: [far(0) + this.reach, far(2), far(4)],
                q: q.map(|v| v / norm),
                r: f64::from(b[6]) / 2000.0,
                kind: b[7] % KINDS,
                bed: b[7] >= KINDS,
            });
        }
        this.added = 0.0;
        this
    }

    /// The cone alone, with room for `awake` lumps.
    fn bare(seed: u64, awake: usize) -> Self {
        let mut dice = StreamKey {
            seed,
            kernel: 0x5355_4C46,
            tile: 0,
        }
        .stream();
        let lumps = (0..awake).map(|_| {
            let r = size(&mut dice);
            Lump::new(r, (dice.next_f64() * f64::from(KINDS)) as u8)
        });
        let lumps = lumps.collect();
        // A lump leaves the pulley at belt speed and lands on the heap's crown.
        let fall = HEAD + PULLEY - HEAP * det::tan(REPOSE) * 0.95;
        let up = BELT * det::sin(SLOPE);
        let time = (up + det::sqrt(up * up + 2.0 * G * fall.max(0.1))) / G;
        Self {
            lumps,
            dice,
            owed: 0.0,
            want: 0.6,
            travel: 0.0,
            belt: BELT,
            running: true,
            reach: BELT * det::cos(SLOPE) * time,
            places: vec![None; PLACES],
            free: (0..PLACES as u32).rev().collect(),
            columns: vec![vec![]; SIDE * SIDE],
            grown: vec![0.0; SIDE * SIDE],
            changed: vec![],
            added: 0.0,
        }
    }

    /// Sets lumps half into the cone wherever there is still room for one, down to its foot.
    fn lay_bed(&mut self) {
        let (s, c) = det::sin_cos(REPOSE);
        for _ in 0..60_000 {
            let (a, d) = (
                core::f64::consts::TAU * self.dice.next_f64(),
                HEAP * det::sqrt(self.dice.next_f64()),
            );
            let r = size(&mut self.dice);
            let (sa, ca) = det::sin_cos(a);
            let sunk = 0.25 * r;
            let (h, _) = self.ground(self.reach + d * ca, d * sa);
            let p = if h > 0.0 {
                [
                    self.reach + (d + sunk * s) * ca,
                    h + sunk * c,
                    (d + sunk * s) * sa,
                ]
            } else {
                [self.reach + d * ca, 0.8 * r, d * sa]
            };
            let mut free = true;
            self.near(p[0], p[2], 2.0 * (LEAST + MORE), |k| {
                if let Some(b) = &self.places[k as usize] {
                    let gap: P3 = core::array::from_fn(|i| p[i] - b.p[i]);
                    let reach = 0.98 * (r + b.r);
                    free &= dot(gap, gap) > reach * reach;
                }
            });
            if free {
                let turn: [f64; 4] = core::array::from_fn(|_| self.dice.next_normal());
                let norm = det::sqrt(turn.iter().map(|v| v * v).sum::<f64>()).max(1e-6);
                let kind = (self.dice.next_f64() * f64::from(KINDS)) as u8;
                let one = Still {
                    p,
                    q: turn.map(|v| v / norm),
                    r,
                    kind,
                    bed: true,
                };
                self.lie(one);
            }
        }
    }

    /// Lays the bed, pours `n` lumps over it, a few hundred at a time, and lets each lot come to rest. Gives where they lie, for
    /// `motion/warm.ts` to save: three places from the axis in quarter millimetres, half the radius in millimetres, the
    /// kind and the turn.
    #[must_use]
    pub fn pack(seed: u64, n: usize) -> Vec<u8> {
        const LOT: usize = 420;
        let mut this = Self::bare(seed, LOT);
        this.want = 0.0;
        this.running = false;
        this.lay_bed();
        let mut poured = 0;
        while poured < n {
            for i in 0..LOT.min(n - poured) {
                let (a, d) = (
                    core::f64::consts::TAU * this.dice.next_f64(),
                    HEAP * det::sqrt(this.dice.next_f64()),
                );
                let (s, c) = det::sin_cos(a);
                let (x, z) = (this.reach + d * c, d * s);
                let high = this.top(x, z).max(((HEAP - d) * det::tan(REPOSE)).max(0.0));
                let turn: [f64; 4] = core::array::from_fn(|_| this.dice.next_normal());
                let norm = det::sqrt(turn.iter().map(|v| v * v).sum::<f64>()).max(1e-6);
                let r = size(&mut this.dice);
                let kind = (this.dice.next_f64() * f64::from(KINDS)) as u8;
                this.lumps[i] = Lump {
                    at: Where::Loose,
                    p: [x, high + r + 0.3 * this.dice.next_f64(), z],
                    q: turn.map(|v| v / norm),
                    ..Lump::new(r, kind)
                };
                poured += 1;
            }
            for _ in 0..260 {
                this.step(1.0 / 60.0);
                if this.lumps.iter().all(|l| l.at == Where::Waiting) {
                    break;
                }
            }
            for i in 0..LOT {
                if this.lumps[i].at == Where::Loose {
                    this.sleep(i);
                }
            }
        }
        let part = |v: f64| ((v * 4000.0).round().clamp(-32767.0, 32767.0) as i16).to_le_bytes();
        let one = |l: &Still| {
            let [x, y, z] = [l.p[0] - this.reach, l.p[1], l.p[2]].map(part);
            let q = l.q.map(|v| ((v * 127.0).round() as i8).cast_unsigned());
            [
                x[0],
                x[1],
                y[0],
                y[1],
                z[0],
                z[1],
                (l.r * 2000.0).round() as u8,
                l.kind + if l.bed { KINDS } else { 0 },
                q[0],
                q[1],
                q[2],
                q[3],
            ]
        };
        this.places.iter().flatten().flat_map(one).collect()
    }

    fn column(&self, x: f64, z: f64) -> Option<usize> {
        let at = [x - self.reach, z].map(|v| v / WIDE + SIDE as f64 / 2.0);
        at.iter()
            .all(|v| *v >= 0.0 && *v < SIDE as f64)
            .then(|| at[0] as usize + SIDE * at[1] as usize)
    }
    /// The sleeping lumps in the columns within `far` of a place.
    fn near(&self, x: f64, z: f64, far: f64, mut each: impl FnMut(u32)) {
        let to = |v: f64| (v / WIDE + SIDE as f64 / 2.0).clamp(0.0, SIDE as f64 - 1.0) as usize;
        for j in to(z - far)..=to(z + far) {
            for i in to(x - self.reach - far)..=to(x - self.reach + far) {
                for &k in &self.columns[i + SIDE * j] {
                    each(k);
                }
            }
        }
    }
    /// Height of the highest lump at rest round a place.
    fn top(&self, x: f64, z: f64) -> f64 {
        let mut high = 0.0_f64;
        self.near(x, z, 0.1, |k| {
            high = high.max(self.places[k as usize].map_or(0.0, |s| s.p[1] + s.r))
        });
        high
    }
    /// Height of the heap's crown [m].
    #[must_use]
    pub fn height(&self) -> f64 {
        let mut high = self.ground(self.reach, 0.0).0;
        self.near(self.reach, 0.0, 0.5, |k| {
            high = high.max(self.places[k as usize].map_or(0.0, |s| s.p[1] + s.r))
        });
        high
    }
    /// What lies in the heap [t].
    #[must_use]
    pub fn tonnes(&self) -> f64 {
        core::f64::consts::PI / 3.0 * HEAP * HEAP * HEAP * det::tan(REPOSE) * BULK + self.added
    }

    /// Height of the cone at a point, and its slope's upward normal there.
    fn ground(&self, x: f64, z: f64) -> (f64, P3) {
        let (dx, dz) = (x - self.reach, z);
        let d = det::hypot(dx, dz);
        let h = (CORE - d) * det::tan(REPOSE) + self.column(x, z).map_or(0.0, |c| self.grown[c]);
        if h <= 0.0 || d < 1e-6 {
            return (h.max(0.0), [0.0, 1.0, 0.0]);
        }
        let (s, c) = det::sin_cos(REPOSE);
        (h, [s * dx / d, c, s * dz / d])
    }

    /// Puts a lump to rest where it is.
    fn lie(&mut self, s: Still) {
        let Some(c) = self.column(s.p[0], s.p[2]) else {
            return;
        };
        if self.columns[c].len() >= DEEP || self.free.is_empty() {
            // The lowest one is buried for good. The cone rises to just under the next.
            let low = |k: &u32| self.places[*k as usize].map_or(0.0, |s| s.p[1]);
            let Some(under) = (0..self.columns[c].len())
                .min_by(|a, b| low(&self.columns[c][*a]).total_cmp(&low(&self.columns[c][*b])))
            else {
                return;
            };
            let k = self.columns[c].swap_remove(under);
            if let Some(gone) = self.places[k as usize].take() {
                let (h, _) = self.ground(gone.p[0], gone.p[2]);
                self.grown[c] += (gone.p[1] - h).clamp(0.0, 0.06);
            }
            self.free.push(k);
            self.changed.push(k);
        }
        let Some(k) = self.free.pop() else { return };
        self.places[k as usize] = Some(s);
        self.columns[c].push(k);
        self.changed.push(k);
        self.added += mass(s.r) / 1000.0;
    }
    fn sleep(&mut self, i: usize) {
        let l = self.lumps[i];
        self.lumps[i] = Lump::new(l.r, l.kind);
        if l.p[1] > -0.2 {
            self.lie(Still {
                p: l.p,
                q: l.q,
                r: l.r,
                kind: l.kind,
                bed: false,
            });
        }
    }
    /// Wakes the lump at a place, and says which one it is now. It sleeps on if as many are awake as there may be.
    fn wake(&mut self, k: u32) -> Option<usize> {
        let i = self.lumps.iter().position(|l| l.at == Where::Waiting)?;
        let s = self.places[k as usize].take_if(|s| !s.bed)?;
        if let Some(c) = self.column(s.p[0], s.p[2]) {
            self.columns[c].retain(|v| *v != k);
        }
        self.free.push(k);
        self.changed.push(k);
        self.added -= mass(s.r) / 1000.0;
        self.lumps[i] = Lump {
            at: Where::Loose,
            p: s.p,
            q: s.q,
            ..Lump::new(s.r, s.kind)
        };
        Some(i)
    }

    pub fn step(&mut self, dt: f64) {
        // A switch under the head pulley stops the belt before the heap reaches it.
        let full = self.height() > HEAD - 0.75;
        let ask = if self.running && !full { BELT } else { 0.0 };
        self.belt += (ask - self.belt) * (dt / 0.7).min(1.0);
        self.travel += self.belt * dt;
        self.owed = (self.owed + dt * FEED * self.want.clamp(0.0, 1.0) * self.belt / BELT).min(3.0);
        while self.owed >= 1.0 {
            // The chute lays lumps side by side. Where there is no gap for the next one, it waits for the belt to move on.
            let Some(i) = self.lumps.iter().position(|l| l.at == Where::Waiting) else {
                break;
            };
            let r = self.lumps[i].r;
            let spot = (0..12)
                .map(|_| (self.dice.next_f64() - 0.5) * (0.5 - 2.0 * r))
                .find(|z| {
                    self.lumps
                        .iter()
                        .filter(|l| l.at == Where::Belt && l.s < 0.25)
                        .all(|l| det::hypot(l.s, l.p[2] - z) > 1.02 * (l.r + r))
                });
            let Some(z) = spot else { break };
            self.owed -= 1.0;
            let turn: [f64; 4] = core::array::from_fn(|_| self.dice.next_normal());
            let norm = det::sqrt(turn.iter().map(|v| v * v).sum::<f64>()).max(1e-6);
            let l = &mut self.lumps[i];
            l.at = Where::Belt;
            l.s = 0.0;
            l.p[2] = z;
            l.q = turn.map(|v| v / norm);
        }
        let n = (dt * 900.0).ceil().clamp(1.0, 90.0) as usize;
        let h = dt / n as f64;
        let mut met = self.meet(dt);
        for _ in 0..n {
            self.substep(h, &mut met);
        }
        // What was hit hard wakes, and so does what leaned on a lump that has moved away.
        let mut woken = 0;
        for (k, hit) in &met.struck {
            if *hit > 0.0 && self.wake(*k).is_some() {
                woken += 1;
                if woken > 24 {
                    break;
                }
            }
        }
        for i in 0..self.lumps.len() {
            if self.lumps[i].at == Where::Loose && self.lumps[i].s > 0.45 {
                self.sleep(i);
            }
        }
    }

    /// Lists which lumps can touch which within the next `dt`.
    fn meet(&self, dt: f64) -> Met {
        let mut met = Met::default();
        let loose: Vec<usize> = (0..self.lumps.len())
            .filter(|&i| self.lumps[i].at == Where::Loose)
            .collect();
        for (at, &i) in loose.iter().enumerate() {
            let a = &self.lumps[i];
            let fast = det::sqrt(dot(a.v, a.v));
            for &j in &loose[at + 1..] {
                let b = &self.lumps[j];
                let far = a.r + b.r + 0.02 + (fast + det::sqrt(dot(b.v, b.v)) + G * dt) * dt;
                if (0..3).all(|k| (a.p[k] - b.p[k]).abs() < far) {
                    met.loose.push((i as u32, j as u32));
                }
            }
            let far = a.r + LEAST + MORE + 0.02 + (fast + G * dt) * dt;
            self.near(a.p[0], a.p[2], far, |k| {
                if let Some(s) = &self.places[k as usize] {
                    let far = far - LEAST - MORE + s.r;
                    if (0..3).all(|c| (a.p[c] - s.p[c]).abs() < far) {
                        met.still.push((i as u32, met.struck.len() as u32));
                        met.struck.push((k, 0.0));
                        met.at.push(*s);
                    }
                }
            });
        }
        met
    }

    fn substep(&mut self, h: f64, met: &mut Met) {
        let (ss, cs) = det::sin_cos(SLOPE);
        let mut force = vec![[0.0; 3]; self.lumps.len()];
        let mut torque = vec![[0.0; 3]; self.lumps.len()];
        for &(i, j) in &met.loose {
            let (i, j) = (i as usize, j as usize);
            let (a, b) = (&self.lumps[i], &self.lumps[j]);
            let d: P3 = core::array::from_fn(|k| a.p[k] - b.p[k]);
            let reach = a.r + b.r;
            let d2 = dot(d, d);
            if d2 >= reach * reach || d2 < 1e-12 {
                continue;
            }
            let dist = det::sqrt(d2);
            let n = d.map(|v| v / dist);
            let (arm, other) = (n.map(|v| -v * a.r), n.map(|v| v * b.r));
            let (wa, wb) = (cross(a.w, arm), cross(b.w, other));
            let slip = core::array::from_fn(|k| a.v[k] + wa[k] - b.v[k] - wb[k]);
            let (ma, mb) = (mass(a.r), mass(b.r));
            let (f, push) = contact(dist - reach, n, slip, ma * mb / (ma + mb));
            let (ta, tb) = (cross(arm, f), cross(other, f.map(|v| -v)));
            let (ra, rb) = (roll(a, push, h), roll(b, push, h));
            for k in 0..3 {
                force[i][k] += f[k];
                force[j][k] -= f[k];
                torque[i][k] += ta[k] - ra * a.w[k];
                torque[j][k] += tb[k] - rb * b.w[k];
            }
        }
        // A sleeping lump holds still, as its bed holds it, unless the blow is many times its own weight.
        for &(i, hit) in &met.still {
            let (i, hit) = (i as usize, hit as usize);
            let (a, s) = (&self.lumps[i], &met.at[hit]);
            let d: P3 = core::array::from_fn(|k| a.p[k] - s.p[k]);
            let reach = a.r + s.r;
            let d2 = dot(d, d);
            if d2 >= reach * reach || d2 < 1e-12 {
                continue;
            }
            let dist = det::sqrt(d2);
            let n = d.map(|v| v / dist);
            let arm = n.map(|v| -v * a.r);
            let spin = cross(a.w, arm);
            let m = mass(a.r);
            let (f, push) = contact(
                dist - reach,
                n,
                core::array::from_fn(|k| a.v[k] + spin[k]),
                m,
            );
            if push > 90.0 * G * mass(s.r) {
                met.struck[hit].1 = push;
            }
            let t = cross(arm, f);
            let resist = roll(a, push, h);
            for k in 0..3 {
                force[i][k] += f[k];
                torque[i][k] += t[k] - resist * a.w[k];
            }
        }
        for i in 0..self.lumps.len() {
            let a = self.lumps[i];
            if a.at != Where::Loose {
                continue;
            }
            let (height, n) = self.ground(a.p[0], a.p[2]);
            let gap = (a.p[1] - height) * n[1] - a.r;
            if gap < 0.0 {
                let arm = n.map(|v| -v * a.r);
                let spin = cross(a.w, arm);
                let (f, push) = contact(
                    gap,
                    n,
                    core::array::from_fn(|k| a.v[k] + spin[k]),
                    mass(a.r),
                );
                let t = cross(arm, f);
                let resist = roll(&a, push, h);
                for k in 0..3 {
                    force[i][k] += f[k];
                    torque[i][k] += t[k] - resist * a.w[k];
                }
            }
        }
        let (reach, belt) = (self.reach, self.belt);
        for (i, l) in self.lumps.iter_mut().enumerate() {
            match l.at {
                Where::Waiting => {}
                Where::Belt => {
                    l.s += belt * h;
                    let back = RUN - l.s;
                    // Up the straight run, then round the head pulley until the belt drops away faster than the lump falls.
                    let lift = PULLEY + l.r + 0.32 * l.p[2] * l.p[2] / 0.21;
                    l.p[0] = -back * cs - lift * ss;
                    l.p[1] = HEAD - back * ss + lift * cs;
                    if back <= 0.0 {
                        l.at = Where::Loose;
                        l.s = 0.0;
                        l.v = [belt * cs, belt * ss, 0.0];
                        l.w = [0.0, 0.0, -belt / PULLEY * 0.3];
                    }
                }
                Where::Loose => {
                    let m = mass(l.r);
                    let inertia = 0.4 * m * l.r * l.r;
                    let speed = det::sqrt(dot(l.v, l.v));
                    let drag = 0.5 * 1.2 * 0.6 * core::f64::consts::PI * l.r * l.r * speed;
                    for k in 0..3 {
                        l.v[k] +=
                            h * ((force[i][k] - drag * l.v[k]) / m - if k == 1 { G } else { 0.0 });
                        l.w[k] += h * torque[i][k] / inertia;
                        l.p[k] += h * l.v[k];
                    }
                    let [w, x, y, z] = l.q;
                    let [a, b, c] = l.w.map(|v| 0.5 * h * v);
                    let q = [
                        w - a * x - b * y - c * z,
                        x + a * w + b * z - c * y,
                        y + b * w + c * x - a * z,
                        z + c * w + a * y - b * x,
                    ];
                    let norm = det::sqrt(q.iter().map(|v| v * v).sum::<f64>());
                    l.q = q.map(|v| v / norm);
                    l.s = if speed < 0.09 { l.s + h } else { 0.0 };
                    if det::hypot(l.p[0] - reach, l.p[2]) > HEAP + 1.9 || l.p[1] < -0.5 {
                        *l = Lump::new(l.r, l.kind);
                    }
                }
            }
        }
    }

    /// The lumps that are awake. One that waits has a kind and radius of 0.
    pub fn write(&self, out: &mut Vec<f32>) {
        for l in &self.lumps {
            put(
                out,
                l.p,
                if l.at == Where::Waiting {
                    0.0
                } else {
                    l.r + f64::from(l.kind)
                },
                l.q,
            );
        }
    }
    /// The places that changed since the last call: a place's number, and then the lump that sleeps there.
    pub fn news(&mut self) -> Vec<f32> {
        self.changed.sort_unstable();
        self.changed.dedup();
        let mut out = Vec::with_capacity(self.changed.len() * (LUMP + 1));
        for k in self.changed.drain(..) {
            out.push(k as f32);
            match &self.places[k as usize] {
                Some(s) => put(&mut out, s.p, s.r + f64::from(s.kind), s.q),
                None => put(&mut out, [0.0; 3], 0.0, [1.0, 0.0, 0.0, 0.0]),
            }
        }
        out
    }
}
fn put(out: &mut Vec<f32>, p: P3, size: f64, q: [f64; 4]) {
    out.extend([p[0], p[1], p[2], size, q[1], q[2], q[3], q[0]].map(|v| v as f32));
}

/// Pairs that may touch: two lumps awake, and one awake with one asleep.
#[derive(Default)]
struct Met {
    loose: Vec<(u32, u32)>,
    still: Vec<(u32, u32)>,
    at: Vec<Still>,
    /// Each sleeping lump in `still`, and the hardest blow it took if that is enough to wake it.
    struck: Vec<(u32, f64)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lumps_fly_off_the_belt_land_on_the_heap_and_stay() {
        let mut heap = Heap::new(5);
        heap.want = 1.0;
        let (before, high) = (heap.places.iter().flatten().count(), heap.height());
        assert!(before > 5000, "the heap is made of {before} lumps");
        assert!((3.5..4.3).contains(&high), "it is {high} m high");
        for _ in 0..1800 {
            heap.step(1.0 / 60.0);
            for l in heap.lumps.iter().filter(|l| l.at == Where::Loose) {
                let (ground, _) = heap.ground(l.p[0], l.p[2]);
                assert!(
                    l.p[1] > ground - 0.05,
                    "a lump sank to {} under {ground}",
                    l.p[1]
                );
                // Nothing but gravity gives lumps speed. A small one that a big one lands on can leave at twice its pace, and no more.
                assert!(
                    l.p[1] < HEAD + PULLEY + 0.6,
                    "a lump was thrown up to {}",
                    l.p[1]
                );
                let fallen = 2.0 * G * (HEAD + PULLEY + 0.6 - l.p[1]) + BELT * BELT;
                assert!(dot(l.v, l.v) < 4.0 * fallen, "a lump shot off at {:?}", l.v);
            }
        }
        let after = heap.places.iter().flatten().count();
        assert!(
            after > before + 200,
            "{before} lumps lay there, now {after}"
        );
        assert!(
            heap.height() < high + 0.5,
            "it grew from {high} to {}",
            heap.height()
        );
        let loose = heap.lumps.iter().filter(|l| l.at == Where::Loose).count();
        assert!((3..AWAKE - 100).contains(&loose), "{loose} loose at once");
    }

    /// Seen from above, lumps cover the cone from its crown to its foot, with chinks between them that none would fit in.
    #[test]
    fn no_slope_of_the_heap_is_bare() {
        let heap = Heap::new(5);
        let (mut bare, mut looked) = (0, 0);
        for i in 0..90 {
            for j in 0..90 {
                let (x, z) = (f64::from(i) * 0.12 - 5.34, f64::from(j) * 0.12 - 5.34);
                if det::hypot(x, z) > HEAP - 0.3 {
                    continue;
                }
                looked += 1;
                let mut edge = f64::MAX;
                heap.near(heap.reach + x, z, 0.3, |k| {
                    if let Some(s) = heap.places[k as usize] {
                        edge = edge.min(det::hypot(s.p[0] - heap.reach - x, s.p[2] - z) - s.r);
                    }
                });
                assert!(
                    edge < LEAST,
                    "there is a hole at {x}, {z}: the nearest lump is {edge} m off"
                );
                bare += usize::from(edge > 0.0);
            }
        }
        assert!(bare * 7 < looked, "{bare} of {looked} spots are chinks");
    }

    /// Sleeping lumps touch and hardly overlap, as packed ones do.
    #[test]
    fn the_heap_is_packed_and_not_piled_through_itself() {
        let heap = Heap::new(5);
        let (mut touch, mut deep, mut n) = (0, 0, 0);
        for (i, a) in heap
            .places
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.map(|s| (i, s)))
        {
            n += 1;
            let mut held = false;
            heap.near(a.p[0], a.p[2], 0.2, |k| {
                if let Some(b) = heap.places[k as usize].filter(|_| k as usize != i) {
                    let d = det::hypot(
                        det::hypot(a.p[0] - b.p[0], a.p[1] - b.p[1]),
                        a.p[2] - b.p[2],
                    );
                    held |= d < 1.02 * (a.r + b.r);
                    deep += usize::from(d < 0.86 * (a.r + b.r));
                }
            });
            touch += usize::from(held);
        }
        assert!(touch * 10 > n * 9, "{touch} of {n} lumps touch another");
        assert!(
            deep * 50 < n,
            "{deep} pairs of {n} lumps are inside each other"
        );
    }
}
