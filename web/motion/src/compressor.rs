//! K-101, the hydrogen make-up compressor: two opposed double-acting cylinders on one crankshaft.
//!
//! Each throw is an `fs-mbd` articulated tree (crank, connecting rod, crosshead with piston). The rod's
//! wrist pin is held on the cylinder axis by the closed-form slider-crank closure, and the tree's own
//! inverse dynamics give the torque the moving masses ask for at the crank. The four gas ends follow the
//! first law with spring-loaded plate valves, so the pressure loops, the rod load and the shaft speed all
//! come out of the balance; none of them is drawn.

use fs_ga::{Mat3, Quat, Se3, So3, Vec3, Wrench};
use fs_math::det;
use fs_mbd::articulated::{
    ArticulatedModel, BaseState, JointModel, Link, SpatialInertia, inverse_dynamics,
};

use crate::induction_torque;

/// Crank radius, half the 250 mm stroke [m].
pub const CRANK: f64 = 0.125;
/// Connecting rod, pin to pin [m].
pub const ROD: f64 = 0.62;
/// Cylinder bore [m].
pub const BORE: f64 = 0.24;
/// Piston rod diameter [m].
pub const PISTON_ROD: f64 = 0.07;
/// Suction and discharge pressure [Pa abs].
pub const SUCTION: f64 = 2.0e6;
pub const DISCHARGE: f64 = 6.0e6;
/// Clearance volume over swept volume.
const CLEARANCE: f64 = 0.12;
/// Hydrogen: heat capacity ratio and specific gas constant [J/(kg K)].
const KAPPA: f64 = 1.41;
const R_H2: f64 = 4124.0;
const SUCTION_K: f64 = 311.0;
/// Effective flow area of one end's suction or discharge valves [m2].
const VALVE_AREA: f64 = 2.6e-3;
/// 16-pole motor on 60 Hz [rad/s].
const SYNC: f64 = 47.123_889_803_846_9;
const BREAKDOWN: f64 = 62_000.0;
/// Samples of the pressure loop kept per revolution.
pub const LOOP: usize = 120;

/// One end of one cylinder.
#[derive(Clone, Copy)]
pub struct End {
    pub p: f64,
    pub m: f64,
    /// Suction and discharge valve lift, 0 to 1.
    pub lift: [f64; 2],
}

pub struct Compressor {
    model: ArticulatedModel,
    base: [BaseState; 2],
    pub theta: f64,
    pub omega: f64,
    /// Ends in order: head and crank end of throw 0, then of throw 1.
    pub ends: [End; 4],
    /// Share of the stroke's gas that is delivered, 0 to 1 (stepless suction-valve unloading).
    pub load: f64,
    pub running: bool,
    pub motor_torque: f64,
    /// Delivered hydrogen, smoothed over about a revolution [kg/s].
    pub delivered: f64,
    /// Force along the piston rod of throw 0, tension positive [N].
    pub rod_load: f64,
    /// Head-end pressure of throw 0 against crank angle.
    pub trace: [f64; LOOP],
    pub shaft_power: f64,
}

/// Rod angle, wrist-pin position and their first two derivatives with respect to the crank angle.
#[derive(Clone, Copy, Debug)]
pub struct Closure {
    pub beta: f64,
    pub x: f64,
    pub dbeta: f64,
    pub dx: f64,
    ddbeta: f64,
    ddx: f64,
}
pub fn closure(theta: f64) -> Closure {
    let (s, c) = det::sin_cos(theta);
    let ratio = CRANK / ROD;
    let sb = -ratio * s;
    let cb = det::sqrt(1.0 - sb * sb);
    let beta = det::atan2(sb, cb);
    let dbeta = -ratio * c / cb;
    let ddbeta = (ratio * s + sb * dbeta * dbeta) / cb;
    Closure {
        beta,
        x: CRANK * c + ROD * cb,
        dbeta,
        dx: -CRANK * s - ROD * sb * dbeta,
        ddbeta,
        ddx: -CRANK * c - ROD * (cb * dbeta * dbeta + sb * ddbeta),
    }
}

fn diag(x: f64, y: f64, z: f64) -> Mat3 {
    Mat3 {
        m: [x, 0.0, 0.0, 0.0, y, 0.0, 0.0, 0.0, z],
    }
}

fn area(end: usize) -> f64 {
    let full = core::f64::consts::FRAC_PI_4 * BORE * BORE;
    if end % 2 == 0 {
        full
    } else {
        full - core::f64::consts::FRAC_PI_4 * PISTON_ROD * PISTON_ROD
    }
}
/// Gas volume of an end and its derivative with respect to the piston's position.
fn volume(end: usize, x: f64) -> (f64, f64) {
    let a = area(end);
    let gap = CLEARANCE * 2.0 * CRANK;
    if end % 2 == 0 {
        (a * (CRANK + ROD - x + gap), -a)
    } else {
        (a * (x - (ROD - CRANK) + gap), a)
    }
}

impl Compressor {
    pub fn new() -> Self {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let at = |x: f64| {
            Se3::from_parts(So3::identity(), Vec3::new(x, 0.0, 0.0)).expect("a finite offset")
        };
        let body = |mass, com: f64, inertia| {
            SpatialInertia::new(mass, Vec3::new(com, 0.0, 0.0), inertia)
                .expect("a physical inertia")
        };
        // Each throw carries half of the crankshaft, motor rotor and flywheel.
        let model = ArticulatedModel::new(vec![
            Link::new(
                "crank",
                None,
                Se3::identity(),
                JointModel::revolute(z, None).expect("axis"),
                body(1400.0, 0.0, diag(260.0, 260.0, 450.0)),
            ),
            Link::new(
                "rod",
                Some(0),
                at(CRANK),
                JointModel::revolute(z, None).expect("axis"),
                body(96.0, 0.36 * ROD, diag(0.5, 4.1, 4.3)),
            ),
            Link::new(
                "crosshead",
                None,
                Se3::identity(),
                JointModel::prismatic(Vec3::new(1.0, 0.0, 0.0), None).expect("axis"),
                body(210.0, 0.35, diag(2.2, 19.0, 19.0)),
            ),
        ])
        .expect("a valid tree");
        let turned = So3::try_from_quat(Quat::from_axis_angle(z, core::f64::consts::PI))
            .expect("a unit rotation");
        let mut this = Self {
            model,
            base: [
                BaseState::stationary(Se3::identity()),
                BaseState::stationary(
                    Se3::from_parts(turned, Vec3::new(0.0, 0.0, 0.0)).expect("a rotation"),
                ),
            ],
            theta: 0.6,
            omega: SYNC * 0.99,
            ends: [End {
                p: SUCTION,
                m: 0.0,
                lift: [0.0; 2],
            }; 4],
            load: 0.7,
            running: true,
            motor_torque: 0.0,
            delivered: 0.0,
            rod_load: 0.0,
            trace: [SUCTION; LOOP],
            shaft_power: 0.0,
        };
        let x = closure(this.theta).x;
        for i in 0..4 {
            this.ends[i].m = SUCTION * volume(i, x).0 / (R_H2 * SUCTION_K);
        }
        this
    }

    /// Torque the moving masses and gravity ask for at the crank, as (inertia, bias): `inertia * alpha + bias`.
    pub fn reflected(&self, theta: f64, omega: f64) -> (f64, f64) {
        let k = closure(theta);
        let q = [theta, k.beta - theta, k.x];
        let first = [1.0, k.dbeta - 1.0, k.dx];
        let second = [0.0, k.ddbeta, k.ddx];
        let qd = first.map(|v| v * omega);
        let still = [Wrench::default(); 3];
        let mut out = [0.0; 2];
        for base in self.base {
            for (alpha, slot) in out.iter_mut().enumerate() {
                let qdd: [f64; 3] =
                    core::array::from_fn(|i| first[i] * alpha as f64 + second[i] * omega * omega);
                let tau = inverse_dynamics(
                    &self.model,
                    base,
                    &q,
                    &qd,
                    &qdd,
                    Vec3::new(0.0, -9.81, 0.0),
                    &still,
                )
                .expect("finite slider-crank dynamics")
                .generalized_force;
                *slot += (0..3).map(|i| first[i] * tau[i]).sum::<f64>();
            }
        }
        (out[1] - out[0], out[0])
    }

    fn breathe(&mut self, end: usize, x: f64, dxdt: f64, dt: f64) {
        let (v, dv) = volume(end, x);
        let rate = dv * dxdt;
        let e = &mut self.ends[end];
        let t = (e.p * v / (e.m * R_H2)).clamp(150.0, 900.0);
        // The unloader holds the suction plates open for the first part of the compression stroke.
        let swept = area(end) * 2.0 * CRANK;
        let left = (v - CLEARANCE * swept) / swept;
        let held = rate < 0.0 && left > self.load.clamp(0.05, 1.0);
        let want = [f64::from(e.p < SUCTION || held), f64::from(e.p > DISCHARGE)];
        for (lift, want) in e.lift.iter_mut().zip(want) {
            *lift += (want - *lift) * (dt / 8.0e-4).min(1.0);
        }
        // Orifice flow, linearised about the present pressure so that the step is implicit and cannot ring.
        let through = |lift: f64, rho: f64, gap: f64| {
            0.62 * VALVE_AREA * lift * det::sqrt(2.0 * rho / (gap.abs() + 2.0e3))
        };
        let rho = e.m / v;
        let cin = through(
            e.lift[0],
            if e.p < SUCTION {
                SUCTION / (R_H2 * SUCTION_K)
            } else {
                rho
            },
            SUCTION - e.p,
        );
        let cout = through(e.lift[1], rho, e.p - DISCHARGE);
        let tin = if e.p < SUCTION { SUCTION_K } else { t };
        let (a, b) = (KAPPA * R_H2 * tin * cin / v, KAPPA * R_H2 * t * cout / v);
        let p =
            (e.p + dt * (a * SUCTION + b * DISCHARGE)) / (1.0 + dt * (a + b + KAPPA * rate / v));
        let (min, mout) = (cin * (SUCTION - p), cout * (p - DISCHARGE));
        e.m = (e.m + dt * (min - mout)).max(1.0e-6);
        e.p = p.clamp(0.2 * SUCTION, 2.0 * DISCHARGE);
        self.delivered += (mout - self.delivered * 0.25) * dt / 0.35;
    }

    pub fn step(&mut self, dt: f64) {
        let n = (dt / 4.0e-4).ceil().max(1.0) as usize;
        let h = dt / n as f64;
        for _ in 0..n {
            let k = closure(self.theta);
            for sub in 0..6 {
                let t = self.theta + self.omega * h * (sub as f64 + 0.5) / 6.0;
                let c = closure(t);
                for end in 0..4 {
                    self.breathe(end, c.x, c.dx * self.omega, h / 6.0);
                }
            }
            let push = |a: usize| {
                -self.ends[a].p * area(a)
                    + self.ends[a + 1].p * area(a + 1)
                    + 101_325.0 * (area(a) - area(a + 1))
            };
            let gas = [push(0), push(2)];
            self.rod_load = gas[0];
            let (inertia, bias) = self.reflected(self.theta, self.omega);
            self.motor_torque = if self.running {
                induction_torque(self.omega, SYNC, BREAKDOWN, 0.035)
            } else {
                0.0
            };
            let friction = 900.0 * (self.omega / 0.4).clamp(-1.0, 1.0);
            let alpha = (self.motor_torque + (gas[0] + gas[1]) * k.dx - friction - bias) / inertia;
            let before = self.omega;
            self.omega = (self.omega + alpha * h).max(0.0);
            self.theta += 0.5 * (before + self.omega) * h;
            self.shaft_power +=
                (self.motor_torque * self.omega - self.shaft_power) * (h / 0.3).min(1.0);
            let turn = self.theta.rem_euclid(core::f64::consts::TAU) / core::f64::consts::TAU;
            self.trace[((turn * LOOP as f64) as usize).min(LOOP - 1)] = self.ends[0].p;
        }
        if self.theta > 1.0e6 {
            self.theta = self.theta.rem_euclid(core::f64::consts::TAU);
        }
    }
}

/// Hydrogen that the yard's own reactors use up [kg/s]: EIA's formulas for straight-run and cracked oil on the way to
/// ultra-low-sulfur diesel. A standard cubic foot is one at 60 °F and one atmosphere.
#[must_use]
pub fn needed() -> f64 {
    use crate::given as g;
    let straight = g::H2_STRAIGHT.value * g::OIL_SULFUR.value + g::H2_STRAIGHT_BASE.value;
    let cracked = g::H2_CRACKED.value * g::OIL_SULFUR.value + g::H2_CRACKED_BASE.value;
    let each = straight + (cracked - straight) * g::OIL_CRACKED.value;
    let foot = 0.028_316_846_592 * g::ATM.value / (R_H2 * 288.706);
    g::OIL_RATE.value * each * foot / 86_400.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_mbd::articulated::forward_kinematics;

    #[test]
    fn the_rod_reaches_the_crosshead_pin_at_every_crank_angle() {
        let c = Compressor::new();
        for i in 0..72 {
            let theta = f64::from(i) * 5.0_f64.to_radians();
            let k = closure(theta);
            let pose = forward_kinematics(
                &c.model,
                c.base[0],
                &[theta, k.beta - theta, k.x],
                &[0.0; 3],
            )
            .unwrap();
            let pin = pose.world_from_link[1]
                .transform_point(Vec3::new(ROD, 0.0, 0.0))
                .unwrap();
            let head = pose.world_from_link[2].translation();
            assert!(
                (pin.x - head.x).abs() < 1e-12 && (pin.y - head.y).abs() < 1e-12,
                "{theta}: {pin:?} {head:?}"
            );
        }
    }

    #[test]
    fn the_reflected_inertia_matches_the_kinetic_energy() {
        let c = Compressor::new();
        for i in 0..36 {
            let theta = f64::from(i) * 0.17;
            let k = closure(theta);
            let q = [theta, k.beta - theta, k.x];
            let qd = [1.0, k.dbeta - 1.0, k.dx];
            let mut energy = 0.0;
            for base in c.base {
                let pose = forward_kinematics(&c.model, base, &q, &qd).unwrap();
                let inertias = [
                    (1400.0, 0.0, 450.0),
                    (96.0, 0.36 * ROD, 4.3),
                    (210.0, 0.35, 19.0),
                ];
                for (twist, (mass, com, izz)) in pose.body_twist.iter().zip(inertias) {
                    let vy = twist.linear.y + twist.angular.z * com;
                    energy += 0.5
                        * (mass * (twist.linear.x * twist.linear.x + vy * vy)
                            + izz * twist.angular.z * twist.angular.z);
                }
            }
            let (inertia, _) = c.reflected(theta, 0.0);
            assert!(
                (0.5 * inertia - energy).abs() < 1e-9 * energy,
                "{theta}: {inertia} {energy}"
            );
        }
    }

    /// It carries what the reactors beside it use, with room to spare, as such a machine is bought.
    #[test]
    fn it_is_the_size_that_the_reactors_need() {
        let mut c = Compressor::new();
        (c.running, c.load) = (true, 1.0);
        for _ in 0..2_400 {
            c.step(1.0 / 240.0);
        }
        let share = needed() / c.delivered;
        println!(
            "the reactors use {:.0} kg/h of hydrogen, {share:.2} of the {:.0} that it can deliver",
            needed() * 3600.0,
            c.delivered * 3600.0
        );
        assert!((0.55..0.85).contains(&share), "{share}");
    }

    #[test]
    fn it_compresses_to_discharge_and_unloading_cuts_the_flow() {
        let mut full = Compressor::new();
        full.load = 1.0;
        let mut half = Compressor::new();
        half.load = 0.5;
        for _ in 0..600 {
            full.step(0.01);
            half.step(0.01);
        }
        let top = full.trace.iter().copied().fold(0.0, f64::max);
        let low = full.trace.iter().copied().fold(f64::MAX, f64::min);
        assert!(top > DISCHARGE && top < 1.25 * DISCHARGE, "peak {top}");
        assert!(low < SUCTION && low > 0.8 * SUCTION, "trough {low}");
        assert!(
            (0.93..1.0).contains(&(full.omega / SYNC)),
            "speed {}",
            full.omega
        );
        assert!(
            half.delivered < 0.7 * full.delivered && half.delivered > 0.2 * full.delivered,
            "{} {}",
            half.delivered,
            full.delivered
        );
        assert!(
            (3.0e5..1.6e6).contains(&full.shaft_power),
            "power {}",
            full.shaft_power
        );
    }
}
