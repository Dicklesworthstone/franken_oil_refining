//! The air outdoors: a log-law wind with solenoidal turbulence from `fs-atmo`, and what it moves.
//!
//! The cooling tower's plume is a train of buoyant puffs that entrain the wind, cool and dilute; what shows is the
//! water that such a mixture holds beyond what air of its temperature can. The windsock is an `fs-mbd` chain of five
//! hinged cones. Each tree is a cantilever with the sway frequency measured for conifers of its size.

use fs_atmo::{FlatSiteLogLaw, TurbulenceField};
use fs_ga::{Mat3, Se3, So3, Vec3, Wrench};
use fs_math::det;
use fs_mbd::articulated::{
    ArticulatedModel, BaseState, SpatialInertia, append_universal_joint, forward_dynamics,
    forward_kinematics,
};
use fs_rand::{Stream, StreamKey};

use crate::given::{DROPLET, TOWER_FAN, VIEW};
use crate::weather::{WARMTH, Weather, condensed};

const G: f64 = 9.81;
/// Gusts along the wind ten metres up, as a share of its mean, over ground as rough as this.
const GUST: f64 = 0.27;

pub struct Air {
    mean: FlatSiteLogLaw,
    eddies: TurbulenceField,
    /// The way the mean wind blows over the page's ground: +x is to the right along the plant, +z is towards the viewer.
    along: [f64; 2],
    pub time: f64,
    pub weather: Weather,
    density: f64,
}
impl Air {
    pub fn new(seed: u64, weather: Weather) -> Self {
        // Air that a station reports as calm still stirs a little.
        let speed = weather.wind.max(0.3);
        // A wind is named for where it comes from, and the page looks along a bearing of its own.
        let to = (weather.from + 180.0 - VIEW.value).to_radians();
        Self {
            mean: FlatSiteLogLaw {
                scenario_effective_z0_m: 0.25,
                displacement_height_m: 0.0,
                reference_height_m: 10.0,
                reference_speed_mps: speed,
            },
            eddies: TurbulenceField::build(seed, 40, GUST * speed, 9.0, speed)
                .expect("a turbulence field"),
            along: [det::sin(to), -det::cos(to)],
            time: 0.0,
            density: weather.density(),
            weather,
        }
    }
    /// Wind at a point of the page's scene: x along the plant, y up, z towards the viewer [m/s].
    pub fn at(&self, p: [f64; 3]) -> [f64; 3] {
        let h = p[1].max(0.3);
        let (a, b) = (self.along[0], self.along[1]);
        let s = self
            .eddies
            .sample(
                p[0] * a + p[2] * b,
                -p[0] * b + p[2] * a,
                h,
                (self.time * fs_atmo::TICK_HZ) as u64,
            )
            .u;
        let u = self.mean.speed(h) + s[0];
        [u * a - s[1] * b, s[2], u * b + s[1] * a]
    }
}

#[derive(Clone, Copy)]
struct Puff {
    p: [f64; 3],
    v: [f64; 3],
    r: f64,
    /// Warmth above the air outside [K], and total water above it [kg/kg].
    warm: f64,
    water: f64,
    /// Water that has condensed [kg/kg].
    liquid: f64,
    age: f64,
}
pub struct Plume {
    puffs: Vec<Puff>,
    owed: f64,
    pub from: [f64; 3],
    /// The air in the tower's mouth: temperature [K], water [kg/kg] and speed [m/s].
    pub mouth: [f64; 3],
}
/// Puffs that leave the tower each second, and how long each is followed [s].
const PACE: f64 = 4.0;
const LAST: f64 = 36.0;
/// Numbers per puff sent to the page: x, y, z, radius, optical depth, and when it left the fan [s].
pub const PUFF: usize = 6;
pub const PUFFS: usize = 150;
impl Plume {
    pub fn new(from: [f64; 3]) -> Self {
        Self {
            puffs: Vec::with_capacity(PUFFS),
            owed: 0.0,
            from,
            mouth: [295.0, 0.017, 4.0],
        }
    }
    /// Lets all the steam go that is in the air.
    pub fn clear(&mut self) {
        self.puffs.clear();
    }
    pub fn step(&mut self, air: &Air, dt: f64) {
        let [kelvin, water, exit] = self.mouth;
        let outside = air.weather.kelvin;
        let wet = air.weather.air().humidity_ratio;
        self.owed += dt * PACE;
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            if self.puffs.len() >= PUFFS {
                self.puffs.remove(0);
            }
            self.puffs.push(Puff {
                p: self.from,
                v: [0.0, exit, 0.0],
                r: 0.5 * TOWER_FAN.value,
                warm: kelvin - outside,
                water: water - wet,
                liquid: 0.0,
                age: 0.0,
            });
        }
        for puff in &mut self.puffs {
            let wind = air.at(puff.p);
            let slip: [f64; 3] = core::array::from_fn(|i| puff.v[i] - wind[i]);
            // Entrainment along and across the plume's axis (Hoult and Weil: 0.11 and 0.6).
            let speed = det::sqrt(puff.v.iter().map(|v| v * v).sum::<f64>()).max(0.1);
            let along = slip.iter().zip(puff.v).map(|(s, v)| s * v).sum::<f64>() / speed;
            let all = slip.iter().map(|s| s * s).sum::<f64>();
            let across = det::sqrt((all - along * along).max(0.0));
            let inflow = 0.11 * along.abs() + 0.6 * across;
            let gain = (2.0 * inflow / puff.r * dt).min(0.5);
            let keep = 1.0 / (1.0 + gain);
            for i in 0..3 {
                puff.v[i] = wind[i] + slip[i] * keep;
            }
            // It is lighter for its warmth, the condensed water's included, and for its vapor, and heavier for its droplets.
            puff.liquid = condensed(outside + puff.warm, wet + puff.water, air.weather.pascal);
            let warm = puff.warm + WARMTH * puff.liquid;
            puff.v[1] += dt
                * G
                * (warm / (outside + warm) + 0.608 * (puff.water - puff.liquid) - puff.liquid);
            puff.warm *= keep;
            puff.water *= keep;
            puff.r += 0.5 * gain * puff.r + dt * 0.10;
            for i in 0..3 {
                puff.p[i] += puff.v[i] * dt;
            }
            puff.age += dt;
        }
        self.puffs.retain(|p| p.age < LAST);
    }
    pub fn write(&self, air: &Air, out: &mut Vec<f32>) {
        for p in &self.puffs {
            // Droplets of radius r dim a metre of air by 3 W / (2 rho r). Each puff stands for the length of plume up to the next.
            let speed = det::sqrt(p.v.iter().map(|v| v * v).sum::<f64>());
            let depth =
                1.5 * (p.liquid * air.density) / (1000.0 * DROPLET.value * 1.0e-6) * speed / PACE;
            out.extend(
                [
                    p.p[0],
                    p.p[1],
                    p.p[2],
                    p.r,
                    depth,
                    (air.time - p.age).rem_euclid(4096.0),
                ]
                .map(|v| v as f32),
            );
        }
        out.resize(out.len() + (PUFFS - self.puffs.len()) * PUFF, 0.0);
    }
}

pub const SOCK: usize = 5;
pub const SOCK_LENGTH: f64 = 0.52;
/// Radius at the mouth and at the tail [m].
pub const SOCK_RADIUS: [f64; 2] = [0.3, 0.15];
pub struct Windsock {
    model: ArticulatedModel,
    base: BaseState,
    q: Vec<f64>,
    v: Vec<f64>,
    pub at: [f64; 3],
    pub pose: Vec<Se3>,
}
fn cone(i: usize) -> f64 {
    SOCK_RADIUS[0] + (SOCK_RADIUS[1] - SOCK_RADIUS[0]) * (i as f64 + 0.5) / SOCK as f64
}
impl Windsock {
    pub fn new(at: [f64; 3]) -> Self {
        let mut links = vec![];
        let mut parent = None;
        for i in 0..SOCK {
            let (r, m) = (cone(i), 0.42 * cone(i) / SOCK_RADIUS[0]);
            let side = m * (0.5 * r * r + SOCK_LENGTH * SOCK_LENGTH / 12.0);
            let body = SpatialInertia::new(
                m,
                Vec3::new(0.0, -0.5 * SOCK_LENGTH, 0.0),
                Mat3 {
                    m: [side, 0.0, 0.0, 0.0, m * r * r, 0.0, 0.0, 0.0, side],
                },
            )
            .expect("inertia");
            let ring = SpatialInertia::new(
                0.03,
                Vec3::new(0.0, 0.0, 0.0),
                Mat3 {
                    m: [2e-3, 0.0, 0.0, 0.0, 2e-3, 0.0, 0.0, 0.0, 2e-3],
                },
            )
            .expect("inertia");
            let offset = Se3::from_parts(
                So3::identity(),
                Vec3::new(0.0, if i == 0 { 0.0 } else { -SOCK_LENGTH }, 0.0),
            )
            .expect("offset");
            parent = Some(
                append_universal_joint(
                    &mut links,
                    &format!("cone{i}"),
                    parent,
                    offset,
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                    [None, None],
                    ring,
                    body,
                )
                .expect("a universal joint"),
            );
        }
        let model = ArticulatedModel::new(links).expect("a chain");
        let n = model.dof_count();
        let base = BaseState::stationary(
            Se3::from_parts(So3::identity(), Vec3::new(at[0], at[1], at[2])).expect("a mast"),
        );
        let mut q = vec![0.0; n];
        q[0] = 0.9;
        Self {
            model,
            base,
            q,
            v: vec![0.0; n],
            at,
            pose: vec![Se3::identity(); SOCK],
        }
    }
    pub fn step(&mut self, air: &Air, dt: f64) {
        let n = (dt * 480.0).ceil().max(1.0) as usize;
        let h = dt / n as f64;
        for _ in 0..n {
            let Ok(now) = forward_kinematics(&self.model, self.base, &self.q, &self.v) else {
                return;
            };
            let mut push = vec![Wrench::default(); self.model.link_count()];
            for i in 0..SOCK {
                let link = 2 * i + 1;
                let (pose, twist) = (now.world_from_link[link], now.body_twist[link]);
                let mid = Vec3::new(0.0, -0.5 * SOCK_LENGTH, 0.0);
                let Ok(world) = pose.transform_point(mid) else {
                    return;
                };
                let wind = air.at([world.x, world.y, world.z]);
                let Ok(wind) = pose
                    .rotation()
                    .inverse()
                    .rotate(Vec3::new(wind[0], wind[1], wind[2]))
                else {
                    return;
                };
                let spin = twist.angular.cross(mid);
                let rel = Vec3::new(
                    wind.x - twist.linear.x - spin.x,
                    wind.y - twist.linear.y - spin.y,
                    wind.z - twist.linear.z - spin.z,
                );
                // An open cone: drag across it on its side, drag along it on the cloth and the mouth.
                let r = cone(i);
                let across = det::sqrt(rel.x * rel.x + rel.z * rel.z);
                let side = 0.5 * air.density * 1.1 * 2.0 * r * SOCK_LENGTH * across;
                let cloth = 0.5 * air.density * 0.35 * core::f64::consts::PI * r * r * rel.y.abs();
                let force = Vec3::new(side * rel.x, cloth * rel.y, side * rel.z);
                push[link] = Wrench::new(mid.cross(force), force);
            }
            let hinge: Vec<f64> = (0..self.v.len())
                .map(|k| {
                    let stiff = if k < 2 { 0.0 } else { 0.9 };
                    -0.06 * self.v[k] - stiff * self.q[k]
                })
                .collect();
            let Ok(a) = forward_dynamics(
                &self.model,
                self.base,
                &self.q,
                &self.v,
                &hinge,
                Vec3::new(0.0, -G, 0.0),
                &push,
            ) else {
                return;
            };
            for k in 0..self.v.len() {
                self.v[k] = (self.v[k] + h * a.generalized_acceleration[k]).clamp(-25.0, 25.0);
                self.q[k] += h * self.v[k];
            }
        }
        if let Ok(now) = forward_kinematics(&self.model, self.base, &self.q, &self.v) {
            for i in 0..SOCK {
                self.pose[i] = now.world_from_link[2 * i + 1];
            }
        }
    }
}

/// A standing tree: position, height [m], trunk diameter at breast height [cm], and the crown's drag area [m2].
pub struct Tree {
    p: [f64; 2],
    height: f64,
    omega: f64,
    mass: f64,
    area: f64,
    /// Displacement of the crown's top and its speed, along x and z [m].
    pub sway: [f64; 2],
    speed: [f64; 2],
}
impl Tree {
    pub fn new(p: [f64; 2], height: f64, trunk_cm: f64, area: f64) -> Self {
        // Moore and Maguire (2004), 602 conifers: f = 0.0948 + 3.4405 D / H^2.
        let hertz = 0.0948 + 3.4405 * trunk_cm / (height * height);
        let trunk = core::f64::consts::PI * det::powi(trunk_cm / 200.0, 2) * height * 900.0;
        Self {
            p,
            height,
            omega: core::f64::consts::TAU * hertz,
            mass: 0.16 * trunk + 3.0 * area,
            area,
            sway: [0.0; 2],
            speed: [0.0; 2],
        }
    }
    pub fn step(&mut self, air: &Air, dt: f64) {
        let wind = air.at([self.p[0], 0.75 * self.height, self.p[1]]);
        let rel = [wind[0] - self.speed[0], wind[2] - self.speed[1]];
        let push = 0.5 * air.density * 0.32 * self.area * det::hypot(rel[0], rel[1]) / self.mass;
        for i in 0..2 {
            // Damping of a stand of conifers, 7 percent of critical, on top of the crown's own drag.
            self.speed[i] += dt
                * (push * rel[i]
                    - 0.14 * self.omega * self.speed[i]
                    - self.omega * self.omega * self.sway[i]);
            self.sway[i] += dt * self.speed[i];
        }
    }
}

/// Gusts for the leaves: one slow random number stream is enough, the wind itself does the rest.
pub fn stream(seed: u64, tile: u32) -> Stream {
    StreamKey {
        seed,
        kernel: 0x5749_4E44,
        tile,
    }
    .stream()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cool, damp morning with a fresh wind that blows to the right across the page's picture.
    fn breeze() -> Weather {
        Weather::new(8.9, 6.7, 1024.1, 6.2).blowing(VIEW.value - 94.0)
    }
    /// Blows the tower's plume for a while in some weather, and gives its puffs from the oldest to the youngest.
    fn blown(weather: Weather) -> Vec<Vec<f32>> {
        let mut air = Air::new(11, weather);
        let mut plume = Plume::new([0.0, 11.0, 0.0]);
        let now = crate::tower::Tower::new().run(0.8, &weather);
        plume.mouth = [now.kelvin, now.water, now.speed];
        for _ in 0..3000 {
            air.time += 1.0 / 60.0;
            plume.step(&air, 1.0 / 60.0);
        }
        let mut out = vec![];
        plume.write(&air, &mut out);
        assert_eq!(out.len(), PUFF * PUFFS);
        out.chunks(PUFF)
            .filter(|p| p[3] > 0.0)
            .map(<[f32]>::to_vec)
            .collect()
    }

    #[test]
    fn the_plume_rises_bends_over_and_thins_out() {
        let puffs = blown(breeze());
        for p in puffs.iter().step_by(20) {
            println!(
                "plume at {:.0} m right, {:.0} m near, {:.0} m up, {:.1} m wide, depth {:.2}, left at {:.0} s",
                p[0], p[2], p[1], p[3], p[4], p[5]
            );
        }
        let (old, young) = (&puffs[0], &puffs[puffs.len() - 1]);
        assert!(old[1] > 25.0 && old[1] < 160.0, "rise {}", old[1]);
        // The wind carries it to the right across the picture.
        assert!(
            old[0] > 60.0 && old[2].abs() < 0.3 * old[0],
            "drift {} {}",
            old[0],
            old[2]
        );
        assert!(
            old[3] > 6.0 && young[3] < 4.5,
            "spread {} {}",
            old[3],
            young[3]
        );
        let most = puffs.iter().map(|p| p[4]).fold(0.0, f32::max);
        assert!(
            most > 0.05 && old[4] < 0.1 * most,
            "it thins: {} of {most}",
            old[4]
        );
    }

    #[test]
    fn in_the_still_air_of_the_dawn_it_stands_upright() {
        let puffs = blown(Weather::dawn());
        let seen: Vec<_> = puffs.iter().filter(|p| p[4] > 0.02).collect();
        let (high, far) = seen.iter().fold((0.0_f32, 0.0_f32), |(h, f), p| {
            (h.max(p[1]), f.max(p[0].hypot(p[2])))
        });
        println!(
            "still air: the cloud is {high:.0} m high and leans {far:.0} m, {} puffs",
            seen.len()
        );
        assert!(high > 40.0 && far < 0.3 * high);
    }

    #[test]
    fn on_a_hot_dry_afternoon_there_is_no_cloud() {
        assert!(
            blown(Weather::new(36.0, 14.0, 1012.0, 3.0))
                .iter()
                .all(|p| p[4] == 0.0)
        );
    }

    #[test]
    fn the_windsock_lifts_in_wind_and_stays_in_one_piece() {
        let mut air = Air::new(11, breeze());
        let mut sock = Windsock::new([0.0, 12.0, 0.0]);
        for _ in 0..1200 {
            air.time += 1.0 / 60.0;
            sock.step(&air, 1.0 / 60.0);
        }
        for pair in sock.pose.windows(2) {
            let end = pair[0]
                .transform_point(Vec3::new(0.0, -SOCK_LENGTH, 0.0))
                .unwrap();
            let next = pair[1].translation();
            assert!(det::hypot(end.x - next.x, det::hypot(end.y - next.y, end.z - next.z)) < 1e-9);
        }
        let tail = sock.pose[SOCK - 1]
            .transform_point(Vec3::new(0.0, -SOCK_LENGTH, 0.0))
            .unwrap();
        assert!(
            tail.x > 0.4 && tail.y < 12.2,
            "it trails downwind: {tail:?}"
        );
    }

    #[test]
    fn a_pine_sways_by_centimetres() {
        let mut air = Air::new(3, breeze());
        let mut tree = Tree::new([0.0, 0.0], 19.0, 34.0, 26.0);
        let mut most = 0.0_f64;
        for _ in 0..6000 {
            air.time += 1.0 / 60.0;
            tree.step(&air, 1.0 / 60.0);
            most = most.max(det::hypot(tree.sway[0], tree.sway[1]));
        }
        assert!((0.005..1.2).contains(&most), "{most}");
    }
}
