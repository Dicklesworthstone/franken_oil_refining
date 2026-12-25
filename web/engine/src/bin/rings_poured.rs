//! Pours the catalyst of one reformer tube, ring by ring, and writes where every ring came to rest.
//!
//! `cargo run --release --locked --manifest-path web/engine/Cargo.toml --bin rings_poured -- web/data/rings.bin` fills a tube of
//! the furnace at Kutina from its foot to the top. It takes about an hour, and the same file comes out each time.
//!
//! A ring is a rigid body: a cylinder with a hole, of the size, density and porosity that Zečević and Bolf print
//! (`tests/fixtures/plant/figures.tsv`). They don't print the hole. Their characteristic length is the volume of a ring over
//! its surface, and only one hole gives a ring of their size that length.
//!
//! Rings touch where a point on the skin of one lies inside another. Whether it does, and how deep, is exact for a cylinder with
//! a hole; the points lie 0.6 mm apart along the outer edges. Each touch is a spring with a dashpot, and holds sideways
//! until Coulomb's friction lets go. A ring that has come to rest sleeps until something hits it hard.
//!
//! A sleeping ring doesn't feel what is poured on top of it later. So all wake at the end and carry each other, and the bed
//! sinks a little. Once it lies still, the tube is topped up if it has to be, and all are watched again.
//!
//! The file: how many rings (u32), then for each, from the lowest up, five numbers of two bytes. Its height over the one before
//! [micrometers], its place across the tube [2 micrometers, signed], and where its axis points: round the tube's axis (65536 is a
//! full turn) and up from level (65535 is a quarter). All numbers are little-endian.

use std::error::Error;
use std::f64::consts::PI;

const FIGURES: &str = include_str!("../../../../tests/fixtures/plant/figures.tsv");
const PLANT: &str = "smr/petrokemija";
const G: f64 = 9.80665;
/// Seconds. A ring touches about seven others, and the dashpots of all of them together must not overshoot in one step.
const STEP: f64 = 5e-5;
/// Spring between two rings [N/m]. A ring that falls from the sock presses in by less than half a millimeter, and one at rest
/// under all the others by a hundredth.
const STIFF: f64 = 40_000.0;
/// Of the damping that would just stop a rebound.
const DAMPING: f64 = 0.2;
/// Of ceramic on ceramic and on scaled steel, dry.
const FRICTION: f64 = 0.45;
/// Rings a second, how fast each leaves the loading sock [m/s], and how far over the bed [m]: a short fall, so that none breaks.
const RATE: f64 = 40.0;
const SPEED: f64 = 0.8;
const DROP: f64 = 0.05;
/// A ring sleeps once it has been slower than this [m/s, rad/s] for this long [s].
const CALM: (f64, f64, f64) = (0.004, 0.5, 0.05);
/// What a ring that touches something loses of its speed and of its spin in a second: nothing rolls for ever.
const LOSS: (f64, f64) = (4.0, 15.0);
/// Seconds that the last rings get to come to rest.
const PATIENCE: f64 = 4.0;
/// With every ring awake the bed is looked at this often [s]. It lies still once, from one look to the next, half of the rings
/// have moved less than the first of these and 99 of 100 less than the second [m]. It gets this long [s].
const LOOK: f64 = 0.25;
const STILL: (f64, f64) = (1e-6, 1e-5);
const LONGEST: f64 = 30.0;
/// A blow that wakes a sleeping ring, in weights of a ring.
const BLOW: f64 = 25.0;

type V = [f64; 3];
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V, s: f64) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A figure of the plant's: the numbers in it, whatever stands between them.
fn figure(quantity: &str) -> Result<Vec<f64>, String> {
    let text = FIGURES
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|f| f.len() > 3 && f[0] == PLANT && f[1] == quantity)
        .map(|f| f[2].to_owned())
        .ok_or_else(|| format!("{PLANT} has no {quantity}"))?;
    Ok(text
        .split_whitespace()
        .filter_map(|w| w.parse().ok())
        .collect())
}

/// Always the same numbers between 0 and 1.
struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The shape that all rings have: outer and inner radius and half the height [m]. Its axis is y.
#[derive(Clone, Copy)]
struct Shape {
    outer: f64,
    inner: f64,
    half: f64,
}
impl Shape {
    /// How deep a point lies in the ring, and which way out is the shortest. `None` outside.
    fn inside(&self, p: V) -> Option<(f64, V)> {
        let end = self.half - p[1].abs();
        if end <= 0.0 {
            return None;
        }
        let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
        let (out, hole) = (self.outer - r, r - self.inner);
        if out <= 0.0 || hole <= 0.0 {
            return None;
        }
        Some(if end <= out && end <= hole {
            (end, [0.0, p[1].signum(), 0.0])
        } else if out <= hole {
            (out, [p[0] / r, 0.0, p[2] / r])
        } else {
            (hole, [-p[0] / r, 0.0, -p[2] / r])
        })
    }
    /// Points on the skin, close together where a ring is sharp, and `finer` times as many of them all round.
    fn skin(&self, finer: usize) -> Vec<V> {
        let mut all = Vec::new();
        let h = self.half;
        for (r, y, n) in [
            (self.outer, h, 96),
            (self.outer, -h, 96),
            (self.outer, 0.5 * h, 24),
            (self.outer, 0.0, 24),
            (self.outer, -0.5 * h, 24),
            (self.inner, h, 20),
            (self.inner, -h, 20),
            (0.5 * (self.outer + self.inner), h, 16),
            (0.5 * (self.outer + self.inner), -h, 16),
        ] {
            let n = n * finer;
            for i in 0..n {
                let a = 2.0 * PI * i as f64 / n as f64;
                all.push([r * a.cos(), y, r * a.sin()]);
            }
        }
        all
    }
}

/// What a point touched last, in which step, and how far it had been dragged along it [m].
type Held = (u32, u32, V);
/// A ring, and the force and the moment that a touch gives it.
type Push = (u32, V, V);

struct Ring {
    p: V,
    v: V,
    /// The turn, as the three columns of a rotation.
    m: [V; 3],
    /// Spin about the scene's axes.
    w: V,
    asleep: bool,
    calm: f64,
    /// One for each point of the skin.
    held: Vec<Held>,
    force: V,
    moment: V,
    touched: bool,
}
const NOTHING: u32 = u32::MAX;
const WALL: u32 = u32::MAX - 1;
const FLOOR: u32 = u32::MAX - 2;

impl Ring {
    fn out(&self, b: V) -> V {
        add(
            add(mul(self.m[0], b[0]), mul(self.m[1], b[1])),
            mul(self.m[2], b[2]),
        )
    }
    fn own(&self, s: V) -> V {
        [dot(self.m[0], s), dot(self.m[1], s), dot(self.m[2], s)]
    }
    fn speed_at(&self, arm: V) -> V {
        add(self.v, cross(self.w, arm))
    }
}

struct Tube {
    radius: f64,
    shape: Shape,
    skin: Vec<V>,
    /// Mass of a ring [kg], its moments of inertia across and along its axis [kg m2], and the dashpot of one touch [N s/m].
    mass: f64,
    across: f64,
    along: f64,
    dashpot: f64,
    rings: Vec<Ring>,
    /// Rings by height, in slices as thick as the widest that a ring can be.
    slices: Vec<Vec<u32>>,
    reach: f64,
    /// Steps so far.
    now: u32,
}

/// One point of one ring that lies in something: the force on the ring, before it is shared out.
struct Touch {
    point: usize,
    at: V,
    deep: f64,
    normal: V,
}

impl Tube {
    fn slice(&self, y: f64) -> usize {
        (y / (2.0 * self.reach)).max(0.0) as usize
    }
    /// The force of one touch on the ring whose point it is, and the drag that it keeps.
    fn push(&self, t: &Touch, speed: V, dragged: V, share: f64) -> (V, V) {
        let along = dot(speed, t.normal);
        let press = (STIFF * t.deep - self.dashpot * along).max(0.0) * share;
        let slide = sub(speed, mul(t.normal, along));
        let mut drag = add(
            sub(dragged, mul(t.normal, dot(dragged, t.normal))),
            mul(slide, STEP),
        );
        let stiff = 0.7 * STIFF * share;
        let mut hold = sub(mul(drag, -stiff), mul(slide, 0.5 * self.dashpot * share));
        let (size, most) = (dot(hold, hold).sqrt(), FRICTION * press);
        if size > most {
            hold = mul(hold, most / size.max(1e-30));
            // It slides, and the spring gives way to what friction can bear.
            drag = mul(hold, -1.0 / stiff);
        }
        (add(mul(t.normal, press), hold), drag)
    }
    /// How far a ring reaches from its middle in the direction `n`.
    fn support(&self, ring: &Ring, n: V) -> f64 {
        let c = dot(ring.m[1], n).abs().min(1.0);
        self.shape.half * c + self.shape.outer * (1.0 - c * c).sqrt()
    }
    /// Whether a plane fits between two rings: square to the line between them, or to the axis of either.
    fn apart(&self, a: &Ring, b: &Ring, d: V, far: f64) -> bool {
        [mul(d, 1.0 / far.max(1e-9)), a.m[1], b.m[1]]
            .iter()
            .any(|&n| dot(d, n).abs() > self.support(a, n) + self.support(b, n))
    }
    /// Points of `i` that lie in `j`.
    fn between(&self, i: usize, j: usize, found: &mut Vec<Touch>) {
        found.clear();
        let (a, b) = (&self.rings[i], &self.rings[j]);
        let d = sub(b.p, a.p);
        let far = dot(d, d).sqrt();
        if self.apart(a, b, d, far) {
            return;
        }
        // Only the side of `i` that faces `j` can reach it.
        let side = a.own(mul(d, 1.0 / far.max(1e-9)));
        let from = far - self.reach;
        for (point, &s) in self.skin.iter().enumerate() {
            if dot(s, side) <= from {
                continue;
            }
            let arm = a.out(s);
            if let Some((deep, normal)) = self.shape.inside(b.own(sub(arm, d))) {
                found.push(Touch {
                    point,
                    at: arm,
                    deep,
                    normal: b.out(normal),
                });
            }
        }
    }

    /// Whether a ring can reach the wall, and the grid that the bed stands on.
    fn sides(&self, i: usize) -> [(u32, bool); 2] {
        let p = self.rings[i].p;
        [
            (WALL, p[0].hypot(p[2]) + self.reach > self.radius),
            (FLOOR, p[1] < self.reach),
        ]
    }
    /// Points of `i` that lie in the wall or in the floor.
    fn beyond(&self, i: usize, what: u32, found: &mut Vec<Touch>) {
        let ring = &self.rings[i];
        // Only points this far out, on the side of the wall or of the floor, can reach it.
        let (side, from) = if what == FLOOR {
            ([0.0, -1.0, 0.0], ring.p[1])
        } else {
            let r = ring.p[0].hypot(ring.p[2]).max(1e-9);
            let near = (self.radius * self.radius - self.reach * self.reach).sqrt();
            ([ring.p[0] / r, 0.0, ring.p[2] / r], near - r)
        };
        let side = ring.own(side);
        for (point, &s) in self.skin.iter().enumerate() {
            if dot(s, side) <= from {
                continue;
            }
            let arm = ring.out(s);
            let at = add(ring.p, arm);
            let (deep, normal) = if what == FLOOR {
                (-at[1], [0.0, 1.0, 0.0])
            } else {
                let r = at[0].hypot(at[2]);
                (r - self.radius, [-at[0] / r, 0.0, -at[2] / r])
            };
            if deep > 0.0 {
                found.push(Touch {
                    point,
                    at: arm,
                    deep,
                    normal,
                });
            }
        }
    }

    /// What the wall, the floor and all its neighbors give one ring, and what it gives them, while every ring is awake.
    fn meets(&self, i: usize, held: &mut [Held], found: &mut Vec<Touch>, pushes: &mut Vec<Push>) {
        for (what, reaches) in self.sides(i) {
            found.clear();
            if reaches {
                self.beyond(i, what, found);
            }
            if !found.is_empty() {
                let [whole, turn, _] = self.press(i, what, found, None, held);
                pushes.push((i as u32, whole, turn));
            }
        }
        let slice = self.slice(self.rings[i].p[1]);
        for s in slice.saturating_sub(1)..=(slice + 1).min(self.slices.len() - 1) {
            for &j in &self.slices[s] {
                let d = sub(self.rings[j as usize].p, self.rings[i].p);
                if j as usize == i || dot(d, d) > 4.0 * self.reach * self.reach {
                    continue;
                }
                self.between(i, j as usize, found);
                if !found.is_empty() {
                    let [whole, turn, back] = self.press(i, j, found, Some(j as usize), held);
                    pushes.push((i as u32, whole, turn));
                    pushes.push((j, mul(whole, -1.0), back));
                }
            }
        }
    }

    /// One step with every ring awake, shared out between threads. Each finds what its own rings touch. All pushes are then
    /// added up in the order of the rings, so that any number of threads gives the same bed to the last bit.
    fn together(&mut self, threads: usize) {
        self.now += 1;
        let mut held: Vec<Vec<Held>> = (self.rings.iter_mut())
            .map(|ring| std::mem::take(&mut ring.held))
            .collect();
        let part = self.rings.len().div_ceil(threads).max(1);
        let tube = &*self;
        let pushes: Vec<Vec<Push>> = std::thread::scope(|scope| {
            let all: Vec<_> = (held.chunks_mut(part).enumerate())
                .map(|(n, own)| {
                    scope.spawn(move || {
                        let (mut found, mut pushes) = (Vec::new(), Vec::new());
                        for (k, held) in own.iter_mut().enumerate() {
                            tube.meets(n * part + k, held, &mut found, &mut pushes);
                        }
                        pushes
                    })
                })
                .collect();
            all.into_iter()
                .map(|thread| thread.join().expect("a thread that only reads the bed"))
                .collect()
        });
        for (ring, held) in self.rings.iter_mut().zip(held) {
            ring.held = held;
            ring.force = [0.0, -self.mass * G, 0.0];
            ring.moment = [0.0; 3];
            ring.touched = false;
        }
        for (who, force, moment) in pushes.into_iter().flatten() {
            let ring = &mut self.rings[who as usize];
            ring.force = add(ring.force, force);
            ring.moment = add(ring.moment, moment);
            ring.touched = true;
        }
        for i in 0..self.rings.len() {
            self.fly(i);
        }
    }

    /// Wakes all rings and lets them carry each other until the bed lies still. Then all sleep again.
    fn rest(&mut self, threads: usize) -> Result<(), String> {
        for ring in &mut self.rings {
            (ring.asleep, ring.calm) = (false, 0.0);
        }
        let first: Vec<V> = self.rings.iter().map(|r| r.p).collect();
        let mut before = first.clone();
        for look in 1..=(LONGEST / LOOK) as u32 {
            for _ in 0..(LOOK / STEP).round() as u32 {
                self.together(threads);
            }
            let (now, since) = (self.moved(&before), self.moved(&first));
            eprintln!(
                "all awake for {:.2} s: in the last {LOOK} s half moved less than {:.4} mm, 99 of 100 less than {:.4} mm, one {:.3} mm; since they woke {:.2}, {:.2} and {:.2} mm",
                f64::from(look) * LOOK,
                now[0] * 1e3,
                now[1] * 1e3,
                now[2] * 1e3,
                since[0] * 1e3,
                since[1] * 1e3,
                since[2] * 1e3
            );
            if now[0] < STILL.0 && now[1] < STILL.1 {
                for ring in &mut self.rings {
                    (ring.asleep, ring.v, ring.w) = (true, [0.0; 3], [0.0; 3]);
                }
                return Ok(());
            }
            before = self.rings.iter().map(|r| r.p).collect();
        }
        Err(format!("the bed still sinks after {LONGEST} s"))
    }
    /// How far the rings are from where they were [m]: half of them less than this, 99 of 100 less than this, and the farthest.
    fn moved(&self, before: &[V]) -> [f64; 3] {
        let mut all: Vec<f64> = (self.rings.iter().zip(before))
            .map(|(r, &b)| dot(sub(r.p, b), sub(r.p, b)).sqrt())
            .collect();
        all.sort_by(f64::total_cmp);
        [all.len() / 2, all.len() * 99 / 100, all.len() - 1].map(|n| all[n])
    }

    fn step(&mut self, awake: &mut Vec<u32>) {
        self.now += 1;
        let mut found = Vec::new();
        let mut woken = Vec::new();
        for &i in awake.iter() {
            let ring = &mut self.rings[i as usize];
            ring.force = [0.0, -self.mass * G, 0.0];
            ring.moment = [0.0; 3];
            ring.touched = false;
        }
        for &i in awake.iter() {
            let i = i as usize;
            for (what, reaches) in self.sides(i) {
                found.clear();
                if reaches {
                    self.beyond(i, what, &mut found);
                }
                self.settle(i, what, &found, None, &mut woken);
            }
            let slice = self.slice(self.rings[i].p[1]);
            for s in slice.saturating_sub(1)..=(slice + 1).min(self.slices.len() - 1) {
                for n in 0..self.slices[s].len() {
                    let j = self.slices[s][n] as usize;
                    if j == i {
                        continue;
                    }
                    let d = sub(self.rings[j].p, self.rings[i].p);
                    if dot(d, d) > 4.0 * self.reach * self.reach {
                        continue;
                    }
                    // Two that are awake each find their own points in the other. For a sleeping one the waking one does both.
                    self.between(i, j, &mut found);
                    self.settle(i, j as u32, &found, Some(j), &mut woken);
                    if self.rings[j].asleep {
                        self.between(j, i, &mut found);
                        self.settle(j, i as u32, &found, Some(i), &mut woken);
                    }
                }
            }
        }
        for &i in awake.iter() {
            self.fly(i as usize);
        }
        woken.sort_unstable();
        woken.dedup();
        for j in woken {
            let ring = &mut self.rings[j as usize];
            if ring.asleep {
                ring.asleep = false;
                ring.calm = 0.0;
                (ring.v, ring.w) = ([0.0; 3], [0.0; 3]);
                awake.push(j);
            }
        }
        awake.retain(|&i| {
            let ring = &mut self.rings[i as usize];
            let slow = dot(ring.v, ring.v).sqrt() < CALM.0 && dot(ring.w, ring.w).sqrt() < CALM.1;
            ring.calm = if slow { ring.calm + STEP } else { 0.0 };
            ring.asleep = ring.calm > CALM.2;
            !ring.asleep
        });
        awake.sort_unstable();
    }

    /// What the points of `i` that lie in `what` push: the force on `i` and its moment, and the moment of the opposite force on
    /// the `other` ring, if it is one.
    fn press(
        &self,
        i: usize,
        what: u32,
        found: &[Touch],
        other: Option<usize>,
        held: &mut [Held],
    ) -> [V; 3] {
        // Many points of one face touch at once, and together they are as stiff as one. Each counts by how deep it lies, so that
        // the force does not jump when one more begins to touch.
        let all: f64 = found.iter().map(|t| t.deep).sum();
        let mut whole = [0.0; 3];
        let mut turn = [0.0; 3];
        let mut back = [0.0; 3];
        for t in found {
            let (speed, across) = {
                let a = &self.rings[i];
                match other {
                    Some(j) => {
                        let b = &self.rings[j];
                        let arm = sub(add(a.p, t.at), b.p);
                        (sub(a.speed_at(t.at), b.speed_at(arm)), arm)
                    }
                    None => (a.speed_at(t.at), [0.0; 3]),
                }
            };
            let last = held[t.point];
            // It holds on only to what it touched a step ago.
            let dragged = if last.0 == what && last.1 + 1 == self.now {
                last.2
            } else {
                [0.0; 3]
            };
            let (force, drag) = self.push(t, speed, dragged, t.deep / all);
            held[t.point] = (what, self.now, drag);
            whole = add(whole, force);
            turn = add(turn, cross(t.at, force));
            back = sub(back, cross(across, force));
        }
        [whole, turn, back]
    }
    /// Lets the points of `i` that lie in `what` push both apart.
    fn settle(
        &mut self,
        i: usize,
        what: u32,
        found: &[Touch],
        other: Option<usize>,
        woken: &mut Vec<u32>,
    ) {
        if found.is_empty() {
            return;
        }
        let mut held = std::mem::take(&mut self.rings[i].held);
        let [whole, turn, back] = self.press(i, what, found, other, &mut held);
        self.rings[i].held = held;
        let blow = dot(whole, whole).sqrt() > BLOW * self.mass * G;
        for (who, force, moment) in [(Some(i), whole, turn), (other, mul(whole, -1.0), back)] {
            let Some(who) = who else { continue };
            let ring = &mut self.rings[who];
            if ring.asleep {
                if blow {
                    woken.push(who as u32);
                }
            } else {
                ring.force = add(ring.force, force);
                ring.moment = add(ring.moment, moment);
                ring.touched = true;
            }
        }
    }

    fn fly(&mut self, i: usize) {
        let (mass, across, along) = (self.mass, self.across, self.along);
        let old = self.slice(self.rings[i].p[1]);
        let ring = &mut self.rings[i];
        ring.v = add(ring.v, mul(ring.force, STEP / mass));
        // Euler's equations, about the ring's own axes.
        let (w, m) = (ring.own(ring.w), ring.own(ring.moment));
        let inertia = [across, along, across];
        let spin = [inertia[0] * w[0], inertia[1] * w[1], inertia[2] * w[2]];
        let gyro = cross(w, spin);
        let w: V = std::array::from_fn(|k| w[k] + (m[k] - gyro[k]) / inertia[k] * STEP);
        ring.w = ring.out(w);
        if ring.touched {
            ring.v = mul(ring.v, 1.0 - LOSS.0 * STEP);
            ring.w = mul(ring.w, 1.0 - LOSS.1 * STEP);
        }
        ring.p = add(ring.p, mul(ring.v, STEP));
        let angle = dot(ring.w, ring.w).sqrt() * STEP;
        if angle > 1e-12 {
            let axis = mul(ring.w, STEP / angle);
            let (s, c) = angle.sin_cos();
            for k in 0..3 {
                let v = ring.m[k];
                ring.m[k] = add(
                    add(mul(v, c), mul(cross(axis, v), s)),
                    mul(axis, dot(axis, v) * (1.0 - c)),
                );
            }
            // A rotation stays one: the axis first, the others square to it.
            let y = mul(ring.m[1], 1.0 / dot(ring.m[1], ring.m[1]).sqrt());
            let x = sub(ring.m[0], mul(y, dot(ring.m[0], y)));
            let x = mul(x, 1.0 / dot(x, x).sqrt());
            ring.m = [x, y, cross(x, y)];
        }
        let new = self.slice(self.rings[i].p[1]);
        if new != old {
            self.slices[old].retain(|&n| n != i as u32);
            self.slices[new].push(i as u32);
        }
    }

    /// Lets rings fall into the tube until they lie as high as `deep`.
    fn pour(&mut self, deep: f64, dice: &mut Dice, now: &mut f64) -> Result<(), String> {
        let mut awake: Vec<u32> = Vec::new();
        let mut top = self.rings.iter().fold(0.0_f64, |t, r| t.max(r.p[1]));
        let (mut next, mut said) = (*now, *now);
        let mut full = f64::INFINITY;
        while !awake.is_empty() || top < deep {
            if top >= deep {
                full = full.min(*now);
            }
            if *now > full + PATIENCE {
                eprintln!("{} still tremble", awake.len());
                break;
            }
            // The one before has to be out of the way.
            let free = (self.rings.last()).is_none_or(|r| r.p[1] + 2.0 * self.reach < top + DROP);
            if *now >= next && free && top < deep {
                awake.push(self.drop_one(top + DROP, dice));
                next += 1.0 / RATE;
            }
            self.step(&mut awake);
            *now += STEP;
            // The bed's top is where the highest ring lies that no longer falls.
            if self.now.is_multiple_of(200) {
                top = (self.rings.iter().rev().take(400))
                    .filter(|r| r.asleep || dot(r.v, r.v) < 0.01)
                    .fold(0.0, |t, r| t.max(r.p[1]));
            }
            if *now >= said {
                eprintln!(
                    "{now:7.1} s: {} rings, {} awake, bed {top:.3} m",
                    self.rings.len(),
                    awake.len()
                );
                said += if *now < 10.0 { 1.0 } else { 10.0 };
            }
            if *now > 2_000.0 {
                return Err("the rings don't come to rest".into());
            }
        }
        Ok(())
    }

    fn drop_one(&mut self, over: f64, dice: &mut Dice) -> u32 {
        // Any direction is as likely as any other.
        let (y, a) = (2.0 * dice.roll() - 1.0, 2.0 * PI * dice.roll());
        let s = (1.0 - y * y).sqrt();
        let axis = [s * a.cos(), y, s * a.sin()];
        let near = if y.abs() < 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let x = sub(near, mul(axis, dot(near, axis)));
        let x = mul(x, 1.0 / dot(x, x).sqrt());
        let (r, b) = (
            (self.radius - self.reach) * 0.98 * dice.roll().sqrt(),
            2.0 * PI * dice.roll(),
        );
        let id = self.rings.len() as u32;
        let p = [r * b.cos(), over, r * b.sin()];
        self.rings.push(Ring {
            p,
            v: [0.0, -SPEED, 0.0],
            m: [x, axis, cross(x, axis)],
            w: [0.0; 3],
            asleep: false,
            calm: 0.0,
            held: vec![(NOTHING, 0, [0.0; 3]); self.skin.len()],
            force: [0.0; 3],
            moment: [0.0; 3],
            touched: false,
        });
        let slice = self.slice(p[1]);
        self.slices[slice].push(id);
        id
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: rings_poured FILE [METERS]")?;
    let one = |quantity: &str| {
        figure(quantity)?
            .first()
            .copied()
            .ok_or_else(|| format!("{quantity} has no number"))
    };
    let deep = match std::env::args().nth(2) {
        Some(text) => text.parse()?,
        None => one("tube_heated_length")?,
    };
    let size = figure("ring_outside_diameter")?;
    let &[wide, high] = size.as_slice() else {
        return Err("a ring has a width and a height".into());
    };
    let (wide, high) = (wide * 1e-3, high * 1e-3);
    // Volume over surface of a ring is x h / (4 h + 2 x), where x is its width without the hole.
    let length = one("catalyst_characteristic_length")?;
    let solid = 4.0 * high * length / (high - 2.0 * length);
    let shape = Shape {
        outer: 0.5 * wide,
        inner: 0.5 * (wide - solid),
        half: 0.5 * high,
    };
    let (o2, i2) = (shape.outer * shape.outer, shape.inner * shape.inner);
    let volume = PI * (o2 - i2) * high;
    let density = one("catalyst_bulk_density")? / (1.0 - one("catalyst_porosity")?);
    let mass = density * volume;
    let mut tube = Tube {
        radius: 0.5 * one("tube_inside_diameter")?,
        shape,
        skin: shape.skin(1),
        mass,
        across: mass / 12.0 * (3.0 * (o2 + i2) + high * high),
        along: mass / 2.0 * (o2 + i2),
        dashpot: 2.0 * DAMPING * (STIFF * mass).sqrt(),
        rings: Vec::new(),
        slices: vec![Vec::new(); (deep / (2.0 * shape.outer)) as usize + 40],
        reach: shape.outer.hypot(shape.half),
        now: 1,
    };
    eprintln!(
        "ring {:.2} x {:.2} mm, hole {:.2} mm, {:.2} g",
        wide * 1e3,
        high * 1e3,
        2e3 * shape.inner,
        mass * 1e3
    );
    let threads = std::thread::available_parallelism()?.get().min(12);
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
    let mut now = 0.0;
    loop {
        tube.pour(deep, &mut dice, &mut now)?;
        tube.rest(threads)?;
        let top = tube.rings.iter().fold(0.0_f64, |t, r| t.max(r.p[1]));
        eprintln!(
            "{} rings lie still, the highest at {top:.4} m",
            tube.rings.len()
        );
        if top >= deep {
            break;
        }
    }

    // What came of it: the deepest that any two lie in each other, looked for with eight times the points, and the room between
    // the rings away from both ends.
    tube.skin = shape.skin(8);
    let mut found = Vec::new();
    let (mut worst, mut touching, mut pressed) = (0.0_f64, 0_usize, 0_usize);
    for i in 0..tube.rings.len() {
        let slice = tube.slice(tube.rings[i].p[1]);
        for s in slice.saturating_sub(1)..=(slice + 1).min(tube.slices.len() - 1) {
            for &j in &tube.slices[s] {
                if j as usize != i {
                    tube.between(i, j as usize, &mut found);
                    touching += usize::from(!found.is_empty());
                    let most = found.iter().fold(0.0_f64, |w, t| w.max(t.deep));
                    pressed += usize::from(most > 2.5e-4);
                    worst = worst.max(most);
                }
            }
        }
    }
    let ends = [0.1 * deep, 0.9 * deep];
    let between = tube
        .rings
        .iter()
        .filter(|r| (ends[0]..ends[1]).contains(&r.p[1]))
        .count();
    let room = PI * tube.radius * tube.radius * (ends[1] - ends[0]);
    eprintln!(
        "{} rings, {:.1} kg; void {:.4}; deepest overlap {:.3} mm, {pressed} over a quarter; {:.1} touched by each",
        tube.rings.len(),
        tube.rings.len() as f64 * mass,
        1.0 - between as f64 * volume / room,
        worst * 1e3,
        touching as f64 / tube.rings.len() as f64
    );

    let mut order: Vec<&Ring> = tube.rings.iter().collect();
    order.sort_by(|a, b| a.p[1].total_cmp(&b.p[1]));
    let mut bytes = (order.len() as u32).to_le_bytes().to_vec();
    let mut under = 0_i64;
    for ring in order {
        let high = (ring.p[1] * 1e6).round() as i64;
        bytes.extend(u16::try_from(high - under)?.to_le_bytes());
        under = high;
        for x in [ring.p[0], ring.p[2]] {
            bytes.extend(((x * 1e6 / 2.0).round() as i16).to_le_bytes());
        }
        // A ring has no up and no down, so its axis is written the way that points up.
        let axis = mul(ring.m[1], if ring.m[1][1] < 0.0 { -1.0 } else { 1.0 });
        let turn = axis[2].atan2(axis[0]).rem_euclid(2.0 * PI) / (2.0 * PI);
        let rise = axis[1].min(1.0).asin() / (0.5 * PI);
        bytes.extend((((turn * 65_536.0).round() as u32 % 65_536) as u16).to_le_bytes());
        bytes.extend(((rise * 65_535.0).round() as u16).to_le_bytes());
    }
    std::fs::write(&path, bytes)?;
    Ok(())
}
