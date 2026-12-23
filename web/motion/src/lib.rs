//! The motion of the website's 3D refinery.
//!
//! Everything that moves on the page asks this crate where it is. FORL's own engine says how much hydrogen,
//! steam, air and sulfur there is; the machines here answer to those numbers under their own dynamics,
//! computed with FrankenSim's multibody, gear, rotor, atmosphere and lattice-Boltzmann crates.

pub mod balance;
pub mod blower;
pub mod checks;
pub mod claus;
pub mod compressor;
pub mod cooler;
pub mod draught;
pub mod flame;
pub mod gas;
pub mod given;
pub mod sky;
pub mod sulfur;
pub mod tower;
pub mod weather;
pub mod wind;

use balance::Balance;
use blower::Blower;
use claus::Gases;
use compressor::Compressor;
use cooler::Cooler;
use draught::Draught;
use flame::{Fire, Flame};
use fs_ga::Vec3;
use fs_math::det;
use sulfur::Heap;
use tower::Tower;
use weather::Weather;
use wind::{Air, Plume, Tree, Windsock};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

/// Kloss's torque curve of an induction motor: breakdown torque at the slip `at`.
#[must_use]
pub fn induction_torque(omega: f64, sync: f64, breakdown: f64, at: f64) -> f64 {
    let slip = (sync - omega) / sync;
    if slip.abs() < 1e-9 {
        0.0
    } else {
        2.0 * breakdown / (slip / at + at / slip)
    }
}

/// The charge pump's shaft: a 2-pole motor against a load that goes with the square of the speed.
struct Pump {
    theta: f64,
    omega: f64,
}
impl Pump {
    const SYNC: f64 = 376.991_118_430_775_2;
    fn step(&mut self, on: bool, dt: f64) {
        let n = (dt / 5.0e-4).ceil().max(1.0) as usize;
        let h = dt / n as f64;
        for _ in 0..n {
            let drive = if on {
                induction_torque(self.omega, Self::SYNC, 260.0, 0.05)
            } else {
                0.0
            };
            let turn = self.omega / Self::SYNC;
            self.omega = (self.omega
                + h * (drive - 95.0 * turn * turn - 0.6 * (self.omega / 0.2).clamp(0.0, 1.0))
                    / 0.42)
                .max(0.0);
            self.theta += h * self.omega;
        }
        self.theta = self.theta.rem_euclid(core::f64::consts::TAU);
    }
}

/// Which machines the page is showing. The rest hold still and cost nothing.
pub const SITE: u32 = 1;
pub const COMPRESSOR: u32 = 2;
pub const BLOWER: u32 = 4;
pub const COOLER: u32 = 8;
pub const FLAME: u32 = 16;
pub const SULFUR: u32 = 32;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct Plant {
    air: Air,
    plume: Plume,
    sock: Windsock,
    trees: Vec<Tree>,
    compressor: Compressor,
    blower: Blower,
    cooler: Cooler,
    pump: Pump,
    flame: Option<Flame>,
    draught: Option<Draught>,
    ahead: Option<Cooler>,
    heap: Heap,
    seed: u64,
    running: bool,
    load: f64,
    /// Steam as a share of its full supply: how much vapor there is for the air cooler.
    steam: f64,
    gases: Gases,
    tower: Tower,
    balance: Balance,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl Plant {
    /// `new Plant(seed, places)` for the page.
    #[wasm_bindgen(constructor)]
    pub fn open(seed: u32, places: &[f64]) -> Self {
        Self::new(seed, places)
    }
}

impl Plant {
    /// A plant with its cooling tower's mouth and its windsock's mast head at the given places [m], at the dawn of
    /// `web/data/weather.json`.
    ///
    /// # Panics
    /// When NASA's tables in this crate are damaged, which a test rules out.
    #[must_use]
    pub fn new(seed: u32, places: &[f64]) -> Self {
        let at = |i: usize| core::array::from_fn(|k| places.get(i * 3 + k).copied().unwrap_or(0.0));
        let seed = u64::from(seed);
        let weather = Weather::dawn();
        let (gases, tower) = (Gases::new().expect("NASA's tables"), Tower::new());
        let balance =
            Balance::new(&gases, &tower, 0.6, &weather).expect("a balance on the published feeds");
        let mut this = Self {
            air: Air::new(seed, weather),
            plume: Plume::new(at(0)),
            sock: Windsock::new(at(1)),
            trees: vec![],
            compressor: Compressor::new(),
            blower: Blower::new(),
            cooler: Cooler::new(),
            pump: Pump {
                theta: 0.0,
                omega: 370.0,
            },
            flame: None,
            draught: None,
            ahead: None,
            heap: Heap::new(seed),
            seed,
            running: true,
            load: 0.6,
            steam: 0.6,
            gases,
            tower,
            balance,
        };
        this.settle();
        this
    }

    /// Works out the balance at this load in this weather, and gives every machine its duty.
    fn settle(&mut self) {
        let weather = self.air.weather;
        // A load or an hour that the chemistry refuses leaves the plant as it was.
        if let Ok(now) = Balance::new(&self.gases, &self.tower, self.load, &weather) {
            self.balance = now;
        }
        let b = &self.balance;
        self.blower.ask = b.breath;
        self.blower.full = b.breath / b.load;
        self.blower.air = [weather.kelvin, weather.pascal, weather.density()];
        self.cooler.density = weather.density();
        let need = Cooler::need(weather.kelvin);
        for (i, fan) in self.cooler.fans.iter_mut().enumerate() {
            // Staged like a real bay: the fans come on one after another as the overhead needs more cooling.
            fan.want = (self.steam * 1.8 * need - 0.28 * i as f64).clamp(0.22, 1.0);
        }
        self.plume.mouth = [b.tower.kelvin, b.tower.water, b.tower.speed];
        if let Some(flame) = &mut self.flame {
            flame.load = b.load;
        }
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
impl Plant {
    /// Plants a tree: position, height [m], trunk diameter [cm], drag area of the crown [m2].
    pub fn plant_tree(&mut self, x: f64, z: f64, height: f64, trunk_cm: f64, area: f64) {
        self.trees.push(Tree::new(
            [x, z],
            height.clamp(2.0, 60.0),
            trunk_cm.clamp(5.0, 200.0),
            area.max(0.1),
        ));
    }

    /// What FORL's engine said: hydrogen, steam and air as shares of their full supply, and the share of the charged
    /// sulfur that is recovered. `running` is false when it refused the run.
    pub fn set(&mut self, hydrogen: f64, steam: f64, air: f64, recovered: f64, running: bool) {
        let share = |v: f64| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        self.running = running;
        self.load = share(air);
        self.steam = share(steam);
        self.compressor.running = running && hydrogen > 0.0;
        self.compressor.load = 0.15 + 0.85 * share(hydrogen);
        self.blower.running = running && air > 0.0;
        self.cooler.running = running;
        self.heap.want = share(recovered);
        self.heap.running = running && recovered > 0.0;
        self.settle();
    }

    /// Runs the plant in the weather of another hour: air and dew point [°C], pressure [hPa], wind [m/s] and where it
    /// comes from [degrees from north].
    pub fn weather(&mut self, celsius: f64, dew_c: f64, hpa: f64, wind: f64, from: f64) {
        if ![celsius, dew_c, hpa, wind, from]
            .iter()
            .all(|v| v.is_finite())
        {
            return;
        }
        let time = self.air.time;
        self.air = Air::new(
            self.seed,
            Weather::new(celsius, dew_c, hpa, wind).blowing(from),
        );
        self.air.time = time;
        // Steam that left the tower in other air is not this hour's: in a frost it would all turn to cloud at once.
        self.plume.clear();
        if let (Some(flame), Ok(fire)) =
            (&mut self.flame, Fire::new(&self.gases, &self.air.weather))
        {
            flame.feed(fire);
        }
        self.settle();
    }

    /// Lets this hour's air blow for some seconds more, all at once: the steam drifts and the trees lean. The windsock and
    /// the fans cost far more to follow than these do, so `step` moves those.
    pub fn blow(&mut self, seconds: f64) {
        const STEP: f64 = 0.1;
        if !seconds.is_finite() {
            return;
        }
        for _ in 0..(seconds.clamp(0.0, 60.0) / STEP).round() as u32 {
            self.air.time += STEP;
            self.plume.step(&self.air, STEP);
            for tree in &mut self.trees {
                tree.step(&self.air, STEP);
            }
        }
    }

    /// The plant's balance now, in the order that `client/motion.ts` names.
    #[must_use]
    pub fn balance(&self) -> Vec<f64> {
        self.balance.facts().to_vec()
    }

    /// Moves on by `dt` seconds of the page's time. `shows` is a sum of the machine flags, `compressor`,
    /// `blower` and `fans` are how fast those run against real time (1 is real time), and `flame` is lattice steps.
    pub fn step(
        &mut self,
        dt: f64,
        shows: u32,
        compressor: f64,
        blower: f64,
        fans: f64,
        flame: u32,
    ) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.air.time += dt;
        if shows & SITE != 0 {
            self.plume.step(&self.air, dt);
            self.sock.step(&self.air, dt);
            for tree in &mut self.trees {
                tree.step(&self.air, dt);
            }
            self.pump.step(self.running, dt);
        }
        if shows & COMPRESSOR != 0 {
            self.compressor.step(dt * compressor.clamp(0.0, 1.0));
        }
        if shows & BLOWER != 0 {
            self.blower.step(dt * blower.clamp(0.0, 1.0));
        }
        if shows & COOLER != 0 {
            let own = dt * fans.clamp(0.0, 1.0);
            self.cooler.step(own);
            if shows & SITE == 0 {
                self.draught
                    .get_or_insert_with(Draught::new)
                    .step(own, &self.cooler.fans[0]);
            }
        }
        if shows & SULFUR != 0 {
            self.heap.step(dt);
        }
        if shows & FLAME != 0 {
            if self.flame.is_none()
                && let Ok(fire) = Fire::new(&self.gases, &self.air.weather)
            {
                let mut f = Flame::new(self.seed, fire);
                f.load = self.balance.load;
                self.flame = Some(f);
            }
            if let (Some(burner), true) = (&mut self.flame, self.running) {
                for _ in 0..flame.min(60) {
                    burner.step();
                }
            }
        }
    }

    /// Blows a little more air through the cooler ahead of time, with a fan of its own, so that the smoke stands in it
    /// when someone comes to look. False once there is nothing left to do.
    pub fn fill_cooler(&mut self) -> bool {
        let draught = self.draught.get_or_insert_with(Draught::new);
        if draught.full() {
            self.ahead = None;
            return false;
        }
        let cooler = self.ahead.get_or_insert_with(|| self.cooler.clone());
        let dt = 4.0 * draught::DT;
        cooler.step(dt);
        draught.step(dt, &cooler.fans[0]);
        true
    }

    /// The machines' state, in the order that `client/motion.ts` names.
    #[must_use]
    pub fn pose(&self) -> Vec<f32> {
        let c = &self.compressor;
        let k = compressor::closure(c.theta);
        let b = &self.blower;
        let mut out: Vec<f64> = vec![
            det::sin(c.theta),
            det::cos(c.theta),
            k.beta,
            k.x,
            c.omega,
            c.motor_torque,
            c.shaft_power,
            c.delivered,
            c.rod_load,
            c.theta.rem_euclid(core::f64::consts::TAU),
        ];
        for e in &c.ends {
            out.extend([e.p, e.lift[0], e.lift[1]]);
        }
        out.extend([
            b.theta[0],
            b.theta[1],
            b.omega[0],
            b.omega[1],
            b.vanes,
            b.flow,
            b.rise,
            b.tooth_force,
            b.motor_torque,
            b.ring,
            blower::vane_angle(b.ring),
        ]);
        for f in &self.cooler.fans {
            out.extend([f.theta, f.omega, f.air, f.thrust, f.power]);
        }
        out.extend([
            self.pump.theta,
            self.pump.omega,
            self.heap.travel,
            self.heap.height(),
            self.heap.reach,
            self.heap.belt,
            self.heap.tonnes(),
        ]);
        let wind = self.air.at([0.0, 10.0, 0.0]);
        out.extend(wind);
        for pose in &self.sock.pose {
            let top = pose.translation();
            let tail = pose
                .transform_point(Vec3::new(0.0, -wind::SOCK_LENGTH, 0.0))
                .unwrap_or(top);
            out.extend([top.x, top.y, top.z, tail.x, tail.y, tail.z]);
        }
        for tree in &self.trees {
            out.extend(tree.sway);
        }
        out.into_iter().map(|v| v as f32).collect()
    }

    /// Puffs of the cooling tower's plume: x, y, z, radius, optical depth, age.
    #[must_use]
    pub fn plume(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(wind::PUFF * wind::PUFFS);
        self.plume.write(&self.air, &mut out);
        out
    }

    /// Sulfur lumps on the belt, in the air and rolling: x, y, z, kind plus radius, quaternion x, y, z, w.
    #[must_use]
    pub fn lumps(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(sulfur::LUMP * sulfur::AWAKE);
        self.heap.write(&mut out);
        out
    }

    /// Lumps that have lain down in the heap or been knocked out of it since the last call: the number of a place, and
    /// then the lump there as in `lumps`. The first call gives the whole heap.
    pub fn pile(&mut self) -> Vec<f32> {
        self.heap.news()
    }

    /// Heat and mixture in the furnace, two bytes a cell, over the box that `furnace_size` gives.
    #[must_use]
    pub fn furnace(&self) -> Vec<u8> {
        self.flame.as_ref().map(Flame::field).unwrap_or_default()
    }

    /// Soot in the flame: x, y, z [m from the burner's face], heat 0 to 1, and its last move x, y, z.
    #[must_use]
    pub fn soot(&self) -> Vec<f32> {
        self.flame.as_ref().map(Flame::flecks).unwrap_or_default()
    }

    /// Smoke in the air round the cooler, thread by thread: x, y, z [m from the fan's hub], and warmth 0 to 1, or -1 for none.
    #[must_use]
    pub fn smoke(&self) -> Vec<f32> {
        self.draught
            .as_ref()
            .map(Draught::threads)
            .unwrap_or_default()
    }

    /// Head-end cylinder pressure against crank angle, in bar.
    #[must_use]
    pub fn indicator(&self) -> Vec<f32> {
        self.compressor
            .trace
            .iter()
            .map(|p| (p / 1.0e5) as f32)
            .collect()
    }
}

/// The outline of the wheel (0) or the pinion (1): x, y pairs in metres, a tooth centred on +x.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn gear_outline(which: u32, per_flank: u32) -> Vec<f32> {
    let pair = blower::pair();
    let spec = if which == 0 {
        &pair.wheel
    } else {
        &pair.pinion
    };
    blower::outline(
        spec,
        0.5 * pair.tooth_thinning_m,
        per_flank.clamp(2, 40) as usize,
    )
    .into_iter()
    .flatten()
    .map(|v| v as f32)
    .collect()
}

/// Centre distance [m], contact ratio, pressure angle [rad], backlash [m], mean mesh stiffness [N/m], width of a row
/// of teeth and of the groove between the two [m], and how far the teeth of the wheel and the pinion turn per metre [rad/m].
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn gear_facts() -> Vec<f64> {
    let b = Blower::new();
    let g = &b.geometry;
    let slant = det::tan(blower::HELIX);
    const WHEEL_RADIUS: f64 = 0.5 * blower::MODULE * blower::WHEEL_TEETH as f64;
    const PINION_RADIUS: f64 = 0.5 * blower::MODULE * blower::PINION_TEETH as f64;
    vec![
        g.working_center_distance_m,
        g.transverse_contact_ratio,
        g.working_pressure_angle_rad,
        g.transverse_backlash_m,
        b.mean_stiffness,
        blower::ROW,
        blower::GROOVE,
        slant / WHEEL_RADIUS,
        slant / PINION_RADIUS,
    ]
}

/// The guide vanes' linkage: length of a lever, its distance from the axis, the place of the ring's pins along the axis
/// and their radius [m], how far round they stand at mid stroke, and the lever's angle with the vanes wide open [rad].
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn guide_facts() -> Vec<f64> {
    vec![
        blower::LEVER,
        blower::LEVER_AT,
        blower::RING_AT,
        blower::PINS,
        blower::AHEAD,
        blower::KEYED,
    ]
}

/// The fan's blade sections: radius over tip radius, chord [m], pitch [rad].
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn fan_blade() -> Vec<f32> {
    cooler::stations()
        .iter()
        .flat_map(|s| [s.r_over_r as f32, s.chord_m as f32, s.beta_rad as f32])
        .collect()
}

/// Cells along the furnace's box and across it, the cell of the burner's face, the size of a cell [m], how many hold gas,
/// and the temperatures at no heat and at full heat [K].
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn furnace_size() -> Vec<f64> {
    vec![
        flame::NX as f64,
        flame::BOX as f64,
        flame::FACE as f64,
        flame::CELL,
        flame::cells() as f64,
        flame::COLD_K,
        flame::FLAME_K,
    ]
}

/// What the twin is given, one entry a line: what it is, its value, its unit, its source, the source's address, and
/// the place in it, with tabs between them.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn given_table() -> String {
    let line = |g: &given::Given| {
        [
            g.what,
            &g.value.to_string(),
            g.unit,
            g.source.title,
            g.source.url,
            g.at,
        ]
        .join("\t")
    };
    given::ALL.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// The sky of an hour: seconds since 1970, air [°C], pressure [hPa], share of the sky under cloud, the clouds' base [m]
/// and how far one sees [m]. `sky::sky` says what it gives.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn sky_of(unix: f64, celsius: f64, hpa: f64, cover: f64, base: f64, sight: f64) -> Vec<f32> {
    sky::sky(unix, celsius, hpa, cover, base, sight)
}

/// How high the sun stands over the plant at a time [degrees], below the horizon by night.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn sun_height(unix: f64) -> f64 {
    sky::sun(unix, given::LATITUDE.value, given::LONGITUDE.value)
        .0
        .to_degrees()
}

/// The hour that a new plant stands in [seconds since 1970].
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn first_hour() -> f64 {
    given::DAWN.value
}

/// Rain that still stands on the slab after some hours [mm]. Each hour is seven numbers: seconds since 1970, air and dew
/// point [°C], pressure [hPa], wind [m/s], share of the sky under cloud, and rain [mm].
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn wet_slab(hours: &[f64]) -> f64 {
    let (latitude, longitude) = (given::LATITUDE.value, given::LONGITUDE.value);
    hours
        .as_chunks::<7>()
        .0
        .iter()
        .filter(|h| h.iter().all(|v| v.is_finite()))
        .fold(0.0, |wet, &[unix, c, dew, hpa, wind, cover, rain]| {
            let sine = det::sin(sky::sun(unix, latitude, longitude).0);
            (wet + rain
                - weather::dries(
                    &Weather::new(c, dew, hpa, wind),
                    sine,
                    cover.clamp(0.0, 1.0),
                ))
            .clamp(0.0, given::POOL.value)
        })
}

/// Lights a cold furnace, burns it for `steps` lattice steps and gives its state, for `motion/warm.ts` to save.
///
/// # Panics
/// When NASA's tables in this crate are damaged, which a test rules out.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn warm_furnace(steps: u32) -> Vec<u8> {
    let fire = Gases::new()
        .and_then(|gases| Fire::new(&gases, &Weather::dawn()))
        .expect("a fire");
    let mut f = Flame::cold(7, fire);
    f.load = 1.0;
    for _ in 0..steps {
        f.step();
    }
    f.keep()
}

/// Pours a heap of `n` sulfur lumps and gives where they come to rest, for `motion/warm.ts` to save.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn pack_heap(n: u32) -> Vec<u8> {
    Heap::pack(20_261_222, n as usize)
}

/// Linear sRGB of a black body, `n` steps from `from` to `to` kelvin, scaled so that `to` has a luminance of 1.
/// Planck's law and the CIE observer are `fs-render`'s.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn black_body(from: f64, to: f64, n: u32) -> Vec<f32> {
    use fs_render::spectral::{xyz_e_to_d65, xyz_of_spectrum, xyz_to_linear_srgb};
    let xyz = |t: f64| xyz_of_spectrum(|nm| fs_render::volumes::planck(nm, t));
    let top = xyz(to)[1];
    (0..n.clamp(2, 1024))
        .flat_map(|i| {
            let t = from + (to - from) * f64::from(i) / f64::from(n.max(2) - 1);
            xyz_to_linear_srgb(xyz_e_to_d65(xyz(t).map(|v| v / top))).map(|v| v.max(0.0) as f32)
        })
        .collect()
}

/// The twin beside the real thing, one check a line: what it is, the twin's number, the other one, the unit, how far
/// apart they are as a share, who found the other one, the source and its address, with tabs between them.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
#[must_use]
pub fn check_table() -> String {
    let line = |c: checks::Check| {
        let show = |v: f64| format!("{v:.*}", c.digits);
        [
            c.what,
            &show(c.ours),
            &show(c.theirs),
            c.unit,
            &format!("{:.4}", c.off()),
            c.how,
            c.source.title,
            c.source.url,
        ]
        .join("\t")
    };
    checks::checks()
        .map(|all| all.into_iter().map(line).collect::<Vec<_>>().join("\n"))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_plant_runs_for_a_minute_and_stops_when_told() {
        let mut p = Plant::new(1, &[0.0, 40.0, 0.0, 10.0, 12.0, 0.0]);
        p.plant_tree(-30.0, -40.0, 18.0, 32.0, 25.0);
        p.set(0.7, 0.6, 0.5, 0.8, true);
        let first = p.balance();
        assert!(first.iter().all(|v| v.is_finite()));
        let all = SITE | COMPRESSOR | BLOWER | COOLER | SULFUR;
        for _ in 0..3600 {
            p.step(1.0 / 60.0, all, 0.1, 0.02, 1.0, 0);
        }
        assert!(p.pose().iter().all(|v| v.is_finite()));
        assert_eq!(p.lumps().len(), sulfur::LUMP * sulfur::AWAKE);
        // On a hot day the fans turn faster for the same vapor, and the blower draws more air.
        let (fan, breath) = (p.cooler.fans[0].want, p.blower.ask);
        p.weather(35.0, 24.0, 1012.0, 3.0, 180.0);
        assert!(p.cooler.fans[0].want > 1.5 * fan && p.blower.ask > 1.05 * breath);
        p.set(0.0, 0.0, 0.0, 0.0, false);
        for _ in 0..3600 {
            p.step(1.0 / 60.0, SITE | COMPRESSOR | COOLER, 1.0, 1.0, 1.0, 0);
        }
        assert!(
            p.compressor.omega < 1.0,
            "the crank coasts down: {}",
            p.compressor.omega
        );
        assert!(p.cooler.fans.iter().all(|f| f.omega < 0.2 * cooler::FULL));
    }

    /// The highest puff of cloud, the furthest one from the tower's mouth and the depth of all of them.
    fn cloud(p: &Plant) -> [f32; 3] {
        let puffs = p.plume();
        let seen = puffs.chunks(wind::PUFF).filter(|c| c[4] > 0.001);
        seen.fold([0.0; 3], |[high, far, all], c| {
            [high.max(c[1]), far.max(c[0].hypot(c[2])), all + c[4]]
        })
    }

    #[test]
    fn air_that_blows_all_at_once_leaves_the_same_cloud_as_air_that_is_followed() {
        for (celsius, dew, wind) in [(-6.1, -7.8, 0.0), (8.9, 6.7, 6.2), (1.7, 1.1, 1.5)] {
            let mut plants = [0, 1].map(|_| {
                let mut p = Plant::new(1, &[0.0, 12.0, 0.0, 10.0, 12.0, 0.0]);
                p.weather(celsius, dew, 1024.0, wind, 180.0);
                p
            });
            for _ in 0..1080 {
                plants[0].step(1.0 / 30.0, SITE, 0.0, 0.0, 0.0, 0);
            }
            plants[1].blow(36.0);
            let [slow, quick] = plants.map(|p| cloud(&p));
            println!("{celsius} C, {wind} m/s: followed {slow:?}, all at once {quick:?}");
            assert!(slow[2] > 0.1, "there is a cloud to compare");
            for (s, q) in slow.iter().zip(quick) {
                assert!((q / s - 1.0).abs() < 0.12, "{s} against {q}");
            }
        }
    }

    #[test]
    fn a_new_hour_begins_without_the_steam_of_the_last_one() {
        let mut p = Plant::new(1, &[0.0, 12.0, 0.0, 10.0, 12.0, 0.0]);
        p.weather(20.0, 12.0, 1005.0, 17.0, 180.0);
        p.blow(36.0);
        p.weather(-6.1, -7.8, 1030.0, 0.0, 0.0);
        assert!(cloud(&p)[2] == 0.0);
        p.blow(36.0);
        let [high, far, _] = cloud(&p);
        assert!(high > 30.0 && far < 60.0, "{high} m high, {far} m off");
    }

    #[test]
    fn hot_bodies_glow_from_red_to_yellow() {
        let c = black_body(800.0, 2000.0, 3);
        assert!(c[0] > 20.0 * c[2], "800 K is deep red: {:?}", &c[0..3]);
        assert!(
            c[7] > 0.3 * c[6] && c[7] < c[6],
            "2000 K is yellow-orange: {:?}",
            &c[6..9]
        );
    }
}
