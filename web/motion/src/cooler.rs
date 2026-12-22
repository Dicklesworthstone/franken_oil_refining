//! E-101, the air cooler over the pipe rack: three fans that push air through finned tubes.
//!
//! Thrust and torque are `fs-airscrew`'s blade-element momentum solution for the blades the page draws,
//! at the speed the fan has now and the air it is already moving.

use fs_airscrew::{BladeStation, Rotor, StationReceipt, bemt_solve, rotor_spinup_step_with_work};
use fs_math::det;

pub const RADIUS: f64 = 1.75;
pub const BLADES: u32 = 5;
/// Full speed [rad/s]: 300 rpm, a tip speed of 55 m/s.
pub const FULL: f64 = 31.415_926_535_897_93;
/// Sections of a blade, and the first and the last of them as shares of the tip radius.
const SECTIONS: usize = 10;
const ROOT: f64 = 0.24;
const TIP: f64 = 0.98;
const INERTIA: f64 = 95.0;
/// Pressure loss of the tube bundle and the fan ring, in velocity heads at the fan's face.
const BUNDLE: f64 = 7.5;

/// Blade sections, root to tip: radius over tip radius, chord [m], pitch [rad].
pub fn stations() -> Vec<BladeStation> {
    (0..SECTIONS)
        .map(|i| {
            let r = ROOT + (TIP - ROOT) * i as f64 / (SECTIONS as f64 - 1.0);
            // Constant-pitch helix with a little washout, on a chord that tapers to the tip.
            BladeStation {
                r_over_r: r,
                chord_m: 0.34 - 0.13 * (r - ROOT) / (TIP - ROOT),
                beta_rad: det::atan2(0.205, r) + 0.025,
            }
        })
        .collect()
}

#[derive(Clone)]
pub struct Fan {
    pub theta: f64,
    pub omega: f64,
    /// Speed asked of the drive, 0 to 1.
    pub want: f64,
    /// Air speed through the fan [m/s].
    pub air: f64,
    pub thrust: f64,
    pub torque: f64,
    pub power: f64,
    /// Lift and torque of all blades per metre of radius, at each blade section [N/m, N].
    loads: [[f64; 2]; SECTIONS],
}
impl Fan {
    /// Lift and torque of all blades per metre of radius, at a share of the tip radius.
    #[must_use]
    pub fn load(&self, share: f64) -> (f64, f64) {
        let at = ((share - ROOT) / (TIP - ROOT) * (SECTIONS as f64 - 1.0))
            .clamp(0.0, SECTIONS as f64 - 1.0);
        let i = (at as usize).min(SECTIONS - 2);
        let part = at - i as f64;
        let mix = |k: usize| self.loads[i][k] * (1.0 - part) + self.loads[i + 1][k] * part;
        (mix(0), mix(1))
    }
    /// Shares the thrust and the torque out along the blades, by the momentum that each ring of air is given.
    fn share_out(&mut self, sections: &[StationReceipt], density: f64) {
        let step = (TIP - ROOT) * RADIUS / (SECTIONS as f64 - 1.0);
        let mut sums = [0.0; 2];
        for (i, s) in sections.iter().enumerate().take(SECTIONS) {
            let through = self.air + s.w_mps;
            let lift = 4.0
                * core::f64::consts::PI
                * density
                * s.r_over_r
                * RADIUS
                * through
                * s.w_mps
                * s.prandtl_f;
            self.loads[i] = [lift, lift * through / self.omega.max(0.1)];
            let end = if i == 0 || i == SECTIONS - 1 {
                0.5
            } else {
                1.0
            };
            for k in 0..2 {
                sums[k] += self.loads[i][k] * step * end;
            }
        }
        for load in &mut self.loads {
            for (k, whole) in [self.thrust, self.torque].into_iter().enumerate() {
                load[k] *= if sums[k].abs() > 1e-6 {
                    (whole / sums[k]).clamp(-4.0, 4.0)
                } else {
                    0.0
                };
            }
        }
    }
}

#[derive(Clone)]
pub struct Cooler {
    rotor: Rotor,
    pub fans: [Fan; 3],
    pub running: bool,
    /// Density of the air outside [kg/m3].
    pub density: f64,
}

impl Cooler {
    pub fn new() -> Self {
        Self {
            rotor: Rotor {
                radius_m: RADIUS,
                n_blades: BLADES,
                camber_ratio: 0.035,
                stations: stations(),
            },
            fans: core::array::from_fn(|i| Fan {
                theta: 0.7 * i as f64,
                omega: 0.5 * FULL,
                want: 0.6,
                air: 3.0,
                thrust: 0.0,
                torque: 0.0,
                power: 0.0,
                loads: [[0.0; 2]; SECTIONS],
            }),
            running: true,
            density: 1.27,
        }
    }

    /// How much more air the same heat needs than on the hottest design day, where the vapor is at `COOLER_C`.
    #[must_use]
    pub fn need(kelvin: f64) -> f64 {
        use crate::given::{COOLER_C, HOT_DAY_C};
        (COOLER_C.value - HOT_DAY_C.value)
            / (COOLER_C.value - (kelvin - crate::weather::ZERO_C)).max(5.0)
    }

    pub fn step(&mut self, dt: f64) {
        let density = self.density;
        let n = (dt / 0.01).ceil().max(1.0) as usize;
        let h = dt / n as f64;
        let disc = core::f64::consts::PI * RADIUS * RADIUS;
        for fan in &mut self.fans {
            for _ in 0..n {
                if fan.omega > 0.4 {
                    // Outside the solver's admitted incidence (a fan spinning up in fast air) the last loads stand.
                    if let Ok(now) = bemt_solve(&self.rotor, density, fan.air, fan.omega) {
                        fan.thrust = now.thrust_n;
                        fan.torque = now.torque_nm;
                        fan.power = now.power.shaft_power_w;
                        fan.share_out(&now.stations, density);
                    }
                } else {
                    (fan.thrust, fan.torque, fan.power) = (0.0, 0.0, 0.0);
                    fan.loads = [[0.0; 2]; SECTIONS];
                }
                // The slug of air in the ring and the bundle: thrust against the bundle's loss.
                let loss = 0.5 * density * BUNDLE * fan.air * fan.air.abs() * disc;
                fan.air = (fan.air + h * (fan.thrust - loss) / (density * disc * 2.4)).max(0.0);
                let ask = if self.running {
                    FULL * fan.want.clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let drive = if self.running {
                    ((ask - fan.omega) * 420.0 + fan.torque).clamp(-120.0, 900.0)
                } else {
                    0.0
                };
                let bearing = 4.0 * (fan.omega / 0.2).clamp(0.0, 1.0);
                if let Ok(turn) =
                    rotor_spinup_step_with_work(INERTIA, fan.omega, drive, fan.torque + bearing, h)
                {
                    fan.omega = turn.omega_after_rad_s.max(0.0);
                    fan.theta += turn.rotation_rad.max(0.0);
                }
            }
            fan.theta = fan.theta.rem_euclid(core::f64::consts::TAU);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fan_reaches_its_speed_and_moves_air_like_a_real_one() {
        let mut c = Cooler::new();
        for fan in &mut c.fans {
            fan.want = 1.0;
        }
        for _ in 0..1500 {
            c.step(1.0 / 60.0);
        }
        let fan = &c.fans[0];
        assert!((fan.omega / FULL - 1.0).abs() < 0.03, "speed {}", fan.omega);
        // Forced-draft bays of this size draw 5 to 30 kW and face air of 3 to 9 m/s.
        assert!((4.0e3..3.5e4).contains(&fan.power), "power {}", fan.power);
        assert!((3.0..10.0).contains(&fan.air), "air {}", fan.air);
    }
}
