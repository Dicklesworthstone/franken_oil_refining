//! K-201, the Claus air blower: motor, speed-increasing gearbox and a centrifugal impeller on the pinion shaft.
//!
//! The gears are `fs-machine` involute specs. Their flanks, centre distance, contact ratio and mesh stiffness
//! all come from it, and the page cuts its teeth from the same flanks. The two shafts are separate inertias
//! joined by that mesh stiffness along the line of action, so the pinion turns because a tooth pushes it.
//! The teeth are double-helical: two rows cut to opposite hands, whose thrusts along the shaft cancel.
//!
//! The inlet guide vanes are worked by one drive ring round the inlet. A link of fixed length joins the ring to the
//! lever on each vane's spindle, and the angle of the vanes follows from where the ring stands.
//! Air flow is Greitzer's duct model: the impeller's head against the published pressure of the furnace. The vanes stand
//! where that head passes just the air that the furnace burns, and the air is as heavy as the weather makes it.

use fs_machine::MachineFrameSpec;
use fs_machine::gears::{
    GearMaterialElastic, InvoluteGearSpec, InvoluteMeshGeometry, InvolutePairSpec,
    analyze_involute_pair, evaluate_simplified_weber_banaschek_stiffness,
};
use fs_math::det;

use crate::induction_torque;

pub const WHEEL_TEETH: usize = 71;
pub const PINION_TEETH: usize = 23;
/// Transverse module [m].
pub const MODULE: f64 = 0.0035;
/// Width of each of the two rows of teeth, the groove between them [m], and the slant of the teeth at the pitch circle.
pub const ROW: f64 = 0.042;
pub const GROOVE: f64 = 0.014;
pub const HELIX: f64 = 0.488_692_190_558_412_2;
/// Impeller tip radius [m].
pub const TIP: f64 = 0.29;
/// 2-pole motor on 60 Hz [rad/s].
const SYNC: f64 = 376.991_118_430_775_2;
const BREAKDOWN: f64 = 2700.0;
/// Motor rotor, coupling and wheel; pinion, shaft and impeller [kg m2].
const J: [f64; 2] = [3.6, 0.82];
/// Pressure of the furnace above the air outside, and what is lost on the way there at full load [Pa].
const BACK: f64 = crate::claus::GAUGE;
const LOSS: f64 = crate::given::AIR_LOSS.value;
/// Heat capacity of air [J/(kg K)], and the power of the temperature that pressure goes with when no heat is lost.
const CP: f64 = 1005.0;
const POWER: f64 = 3.5;
/// The impeller's head over its tip speed squared: with no flow, and what flow takes off it.
const HEAD: [f64; 3] = [0.62, 1.6, 14.0];
/// Share of the shaft's work that ends up as that head.
const STAGE: f64 = 0.76;
/// How far open the inlet still is with the vanes shut.
const LEAK: f64 = 0.12;

fn gear(id: &str, teeth: usize) -> InvoluteGearSpec {
    InvoluteGearSpec {
        id: id.into(),
        frame: MachineFrameSpec::default(),
        teeth,
        module_m: MODULE,
        pressure_angle_rad: 20.0_f64.to_radians(),
        profile_shift: 0.0,
        addendum_coeff: 1.0,
        dedendum_coeff: 1.25,
        face_width_m: 2.0 * ROW,
        is_internal: false,
    }
}
pub fn pair() -> InvolutePairSpec {
    InvolutePairSpec {
        pinion: gear("pinion", PINION_TEETH),
        wheel: gear("wheel", WHEEL_TEETH),
        center_distance_override_m: None,
        center_distance_tol_m: 0.0,
        tooth_thinning_m: 1.2e-4,
    }
}

/// The linkage of the guide vanes. A lever on each spindle, a link, and the drive ring [m]: length of the lever, its
/// distance from the inlet's axis, how far the ring's pins stand from the spindles along the axis, their radius, how
/// far round from the spindle they are at mid stroke [rad], and the length of a link.
pub const LEVER: f64 = 0.042;
pub const LEVER_AT: f64 = 0.176;
pub const RING_AT: f64 = 0.046;
pub const PINS: f64 = 0.176;
pub const AHEAD: f64 = 0.30;
/// Angle of the vanes to the flow, wide open and shut [rad], and of the lever to the axis with the vanes wide open.
pub const OPEN: f64 = 0.0;
pub const SHUT: f64 = 1.22;
pub const KEYED: f64 = -0.61;

fn link_length() -> f64 {
    let pin = [RING_AT, PINS * det::sin(AHEAD), PINS * det::cos(AHEAD)];
    det::hypot(det::hypot(LEVER - pin[0], pin[1]), LEVER_AT - pin[2])
}
/// Angle of the vanes with the drive ring turned by `ring` from mid stroke [rad].
#[must_use]
pub fn vane_angle(ring: f64) -> f64 {
    let (s, c) = det::sin_cos(AHEAD + ring);
    let (across, rise) = (PINS * s, LEVER_AT - PINS * c);
    let whole = link_length();
    let near = (LEVER * LEVER + RING_AT * RING_AT + across * across + rise * rise - whole * whole)
        / (2.0 * LEVER);
    let far = det::hypot(RING_AT, across);
    det::atan2(across, RING_AT) - det::acos((near / far).clamp(-1.0, 1.0)) - KEYED
}
/// Where the ring stands with the vanes at the given angle.
fn ring_for(angle: f64) -> f64 {
    let (mut low, mut high) = (-0.3, 0.3);
    for _ in 0..60 {
        let mid = 0.5 * (low + high);
        if vane_angle(mid) < angle {
            low = mid
        } else {
            high = mid
        }
    }
    0.5 * (low + high)
}

/// The outline of a whole gear in metres, counter-clockwise, with a tooth centred on +x.
/// Flanks are `fs-machine`'s involute points; the root below the base circle runs in radially.
pub fn outline(spec: &InvoluteGearSpec, thinning: f64, per_flank: usize) -> Vec<[f64; 2]> {
    let (r, rb, ra, rf) = (
        spec.pitch_radius_m(),
        spec.base_radius_m(),
        spec.tip_radius_m(),
        spec.root_radius_m(),
    );
    let involute = |radius: f64| {
        let t = det::sqrt(((radius / rb) * (radius / rb) - 1.0).max(0.0));
        let ([x, y], _) = spec
            .involute_flank_point(t)
            .expect("a roll angle of zero or more");
        (det::hypot(x, y), det::atan2(y, x))
    };
    // Half the tooth's angle at the pitch circle, where a tooth is half a pitch thick, then the flank's own angle taken off.
    let half = 0.5 * (core::f64::consts::FRAC_PI_2 * spec.module_m - thinning) / r + involute(r).1;
    let low = rf.max(rb);
    let mut flank = vec![];
    if rf < rb {
        flank.push((rf, half + 0.004));
    }
    for i in 0..=per_flank {
        let (radius, angle) = involute(low + (ra - low) * i as f64 / per_flank as f64);
        flank.push((radius, half - angle));
    }
    let mut out = vec![];
    for tooth in 0..spec.teeth {
        let centre = core::f64::consts::TAU * tooth as f64 / spec.teeth as f64;
        let mut put = |radius: f64, angle: f64| {
            let (s, c) = det::sin_cos(centre + angle);
            out.push([radius * c, radius * s]);
        };
        for &(radius, angle) in &flank {
            put(radius, -angle);
        }
        for &(radius, angle) in flank.iter().rev() {
            put(radius, angle);
        }
    }
    out
}

pub struct Blower {
    pub geometry: InvoluteMeshGeometry,
    /// Mesh stiffness over one tooth's cycle, and its mean [N/m].
    stiffness: Vec<f64>,
    pub mean_stiffness: f64,
    base: [f64; 2],
    /// Angles and speeds of the motor shaft and the pinion shaft. The pinion turns the other way.
    pub theta: [f64; 2],
    pub omega: [f64; 2],
    /// Air that the furnace burns, now and at full load [m3/s at the inlet].
    pub ask: f64,
    pub full: f64,
    /// The air outside: temperature [K], pressure [Pa] and density [kg/m3].
    pub air: [f64; 3],
    /// Inlet guide vane opening, 0 to 1.
    pub vanes: f64,
    /// Where the drive ring stands [rad from mid stroke], and its two ends of travel, vanes shut and open.
    pub ring: f64,
    travel: [f64; 2],
    /// Air flow [m3/s], pressure rise [Pa], tooth force along the line of action [N].
    pub flow: f64,
    pub rise: f64,
    pub tooth_force: f64,
    pub motor_torque: f64,
    /// What the air takes from the shaft [W].
    pub power: f64,
    pub running: bool,
}

impl Blower {
    pub fn new() -> Self {
        let pair = pair();
        let geometry = analyze_involute_pair(&pair).expect("the pair meshes");
        let steel = GearMaterialElastic {
            youngs_modulus_pa: 206.0e9,
            poisson_ratio: 0.3,
        };
        let k = evaluate_simplified_weber_banaschek_stiffness(&pair, steel, 64, &mut || false)
            .expect("a mesh stiffness");
        let base = [pair.wheel.base_radius_m(), pair.pinion.base_radius_m()];
        let ratio = WHEEL_TEETH as f64 / PINION_TEETH as f64;
        // A slanted tooth comes into mesh bit by bit along its width. Its stiffness is that of many thin spur gears, each
        // a little further round than the last, and hardly changes from tooth to tooth.
        let spur = &k.cycle_stiffness_n_per_m;
        let slant = ROW * det::tan(HELIX) / (core::f64::consts::PI * MODULE);
        let stiffness = (0..spur.len())
            .map(|i| {
                (0..32)
                    .map(|j| {
                        spur[(i + (f64::from(j) / 32.0 * slant * spur.len() as f64) as usize)
                            % spur.len()]
                    })
                    .sum::<f64>()
                    / 32.0
            })
            .collect();
        let travel = [ring_for(SHUT), ring_for(OPEN)];
        Self {
            geometry,
            stiffness,
            mean_stiffness: k.mean_mesh_stiffness_n_per_m,
            base,
            theta: [0.0; 2],
            omega: [SYNC * 0.99, SYNC * 0.99 * ratio],
            ask: 2.5,
            full: 4.1,
            air: [277.0, 101_480.0, 1.27],
            vanes: 0.2,
            ring: travel[0] + 0.2 * (travel[1] - travel[0]),
            travel,
            flow: 2.5,
            rise: BACK,
            tooth_force: 0.0,
            motor_torque: 0.0,
            power: 0.0,
            running: true,
        }
    }

    /// What the air has to be pushed against at a flow [Pa]: the furnace holds its pressure, and the heater, the duct and
    /// the burner add a loss that goes with the square of the flow.
    fn against(&self, flow: f64) -> f64 {
        let part = flow / self.full;
        BACK * (flow / 0.2).clamp(0.0, 1.0) + LOSS * part * part.abs()
    }
    /// The opening of the vanes at which the impeller, at this tip speed, passes what is asked for, 0 to 1.
    fn opening(&self, tip: f64) -> f64 {
        let head = CP
            * self.air[0]
            * (det::pow(1.0 + self.against(self.ask) / self.air[1], 1.0 / POWER) - 1.0)
            / (tip * tip);
        let spare = 1.0 - head / HEAD[0];
        if spare <= 0.0 {
            return 1.0;
        }
        let phi =
            (det::sqrt(HEAD[1] * HEAD[1] + 4.0 * HEAD[2] * spare) - HEAD[1]) / (2.0 * HEAD[2]);
        let open = self.ask / (core::f64::consts::PI * TIP * TIP * tip * phi);
        ((open - LEAK) / (1.0 - LEAK)).clamp(0.0, 1.0)
    }

    pub fn step(&mut self, dt: f64) {
        // The torsional mode is about 1 kHz; the step resolves it.
        let n = (dt / 2.5e-5).ceil().clamp(1.0, 4000.0) as usize;
        let h = dt / n as f64;
        self.vanes = ((SHUT - vane_angle(self.ring)) / (SHUT - OPEN)).clamp(0.0, 1.0);
        let to = if self.running {
            ring_for(SHUT + (OPEN - SHUT) * self.opening((self.omega[1] * TIP).max(1.0)))
        } else {
            self.travel[0]
        };
        for _ in 0..n {
            // The actuator turns the ring, and the links turn the vanes.
            self.ring += (to - self.ring) * (h / 0.6).min(1.0);
            let tip = self.omega[1] * TIP;
            let open = LEAK + (1.0 - LEAK) * self.vanes;
            let phi = self.flow / (core::f64::consts::PI * TIP * TIP * tip.max(1.0) * open);
            let head = tip * tip * HEAD[0] * (1.0 - HEAD[1] * phi - HEAD[2] * phi * phi).max(-0.5);
            self.rise =
                self.air[1] * (det::pow((1.0 + head / (CP * self.air[0])).max(0.1), POWER) - 1.0);
            self.flow =
                (self.flow + h * 0.004 * (self.rise - self.against(self.flow))).clamp(0.0, 9.0);
            self.power = head.max(0.0) * self.flow * self.air[2] / STAGE;
            let air = (self.power + 2.0e-6 * tip * tip * tip * 60.0) / self.omega[1].max(1.0);

            let slot =
                (self.theta[1] * PINION_TEETH as f64 / core::f64::consts::TAU).rem_euclid(1.0);
            let k = self.stiffness
                [((slot * self.stiffness.len() as f64) as usize).min(self.stiffness.len() - 1)];
            let squeeze = self.base[0] * self.theta[0] - self.base[1] * self.theta[1];
            let speed = self.base[0] * self.omega[0] - self.base[1] * self.omega[1];
            let mass =
                1.0 / (self.base[0] * self.base[0] / J[0] + self.base[1] * self.base[1] / J[1]);
            // Teeth push, and only push. Behind the driving flank lies the backlash.
            let gap = -self.geometry.transverse_backlash_m;
            let push = if squeeze > 0.0 {
                squeeze
            } else if squeeze < gap {
                squeeze - gap
            } else {
                0.0
            };
            self.tooth_force = if push == 0.0 {
                0.0
            } else {
                k * push + 0.14 * det::sqrt(k * mass) * speed
            };
            self.motor_torque = if self.running {
                induction_torque(self.omega[0], SYNC, BREAKDOWN, 0.04)
            } else {
                0.0
            };
            let drag = 3.0 * self.omega[0] / SYNC + if self.omega[0] > 0.05 { 1.5 } else { 0.0 };
            self.omega[0] = (self.omega[0]
                + h * (self.motor_torque - drag - self.tooth_force * self.base[0]) / J[0])
                .max(0.0);
            self.omega[1] =
                (self.omega[1] + h * (self.tooth_force * self.base[1] - air) / J[1]).max(0.0);
            self.theta[0] += h * self.omega[0];
            self.theta[1] += h * self.omega[1];
        }
        // Take off whole turns of both shafts together: 23 of the wheel is 71 of the pinion.
        let turns = (self.theta[0] / (core::f64::consts::TAU * PINION_TEETH as f64)).floor();
        self.theta[0] -= turns * core::f64::consts::TAU * PINION_TEETH as f64;
        self.theta[1] -= turns * core::f64::consts::TAU * WHEEL_TEETH as f64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(outline: &[[f64; 2]], p: [f64; 2]) -> bool {
        let mut odd = false;
        for (i, a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                odd = !odd;
            }
        }
        odd
    }

    /// The drawn gears turn through a full tooth pitch without one tooth cutting into another, and never lose touch.
    #[test]
    fn the_teeth_mesh_without_overlap() {
        let pair = pair();
        let mesh = analyze_involute_pair(&pair).unwrap();
        assert!(mesh.transverse_contact_ratio > 1.5 && !mesh.has_undercut());
        let wheel = outline(&pair.wheel, 0.5 * pair.tooth_thinning_m, 14);
        let pinion = outline(&pair.pinion, 0.5 * pair.tooth_thinning_m, 14);
        let a = mesh.working_center_distance_m;
        for i in 0..40 {
            let turn = core::f64::consts::TAU / WHEEL_TEETH as f64 * f64::from(i) / 40.0;
            // The pinion sits on +x with a gap facing the wheel's tooth.
            let other = core::f64::consts::PI * (1.0 + 1.0 / PINION_TEETH as f64)
                - turn * WHEEL_TEETH as f64 / PINION_TEETH as f64;
            let (s, c) = det::sin_cos(turn);
            let (so, co) = det::sin_cos(other);
            let mut closest = f64::MAX;
            for p in &pinion {
                let world = [a + p[0] * co - p[1] * so, p[0] * so + p[1] * co];
                let local = [world[0] * c + world[1] * s, -world[0] * s + world[1] * c];
                assert!(
                    !inside(&wheel, local),
                    "a pinion tooth cuts the wheel at step {i}"
                );
                for w in &wheel {
                    closest = closest.min(det::hypot(w[0] - local[0], w[1] - local[1]));
                }
            }
            assert!(
                closest < 0.25 * MODULE,
                "the teeth part by {closest} at step {i}"
            );
        }
    }

    /// Over the whole stroke every link keeps its length and every vane stays between open and shut.
    #[test]
    fn the_links_turn_the_vanes() {
        let b = Blower::new();
        let whole = link_length();
        let mut last = SHUT + 0.01;
        for i in 0..=50 {
            let ring = b.travel[0] + (b.travel[1] - b.travel[0]) * f64::from(i) / 50.0;
            let angle = vane_angle(ring);
            assert!(
                angle < last && angle > OPEN - 1e-6,
                "vanes at {angle} with the ring at {ring}"
            );
            last = angle;
            let (s, c) = det::sin_cos(angle + KEYED);
            let (sp, cp) = det::sin_cos(AHEAD + ring);
            let link = [
                LEVER * c - RING_AT,
                LEVER * s - PINS * sp,
                LEVER_AT - PINS * cp,
            ];
            let long = det::sqrt(link.iter().map(|v| v * v).sum::<f64>());
            assert!(
                (long - whole).abs() < 1e-9,
                "a link of {whole} is {long} long"
            );
        }
        assert!((b.travel[1] - b.travel[0]).abs() > 0.15);
    }

    /// The two rows of teeth push along the shaft against each other, by `fs-machine`'s own contact normals.
    #[test]
    fn the_two_hands_of_the_teeth_cancel_their_thrust() {
        use fs_machine::gears::{
            SpatialContactClass, SpatialGearFamily, SpatialGearMeshSpec, analyze_spatial_gear_mesh,
        };
        let pair = pair();
        let (r1, r2) = (pair.wheel.pitch_radius_m(), pair.pinion.pitch_radius_m());
        let row = |hand: f64| {
            let normal = det::atan2(det::tan(20.0_f64.to_radians()) * det::cos(HELIX), 1.0);
            analyze_spatial_gear_mesh(&SpatialGearMeshSpec {
                id: "k-201".into(),
                frame: MachineFrameSpec::default(),
                family: SpatialGearFamily::DoubleHelical,
                axis_1: [0.0, 0.0, 1.0],
                axis_2: [0.0, 0.0, -1.0],
                axis_offset_m: [r1 + r2, 0.0, 0.0],
                omega_1_rad_s: SYNC,
                speed_ratio_omega1_over_omega2: PINION_TEETH as f64 / WHEEL_TEETH as f64,
                contact_point_m: [r1, 0.0, 0.0],
                helix_or_spiral_angle_rad: hand * HELIX,
                normal_pressure_angle_rad: normal,
                cutter_tool_id: "hob_iso53".into(),
                lead_crown_m: 0.0,
                profile_crown_m: 0.0,
            })
            .expect("the rows mesh")
        };
        let (left, right) = (row(1.0), row(-1.0));
        assert_eq!(left.contact_class, SpatialContactClass::DoubleLineOpposed);
        assert!(
            left.contact_normal[2].abs() > 0.3
                && (left.contact_normal[2] + right.contact_normal[2]).abs() < 1e-12
        );
        assert!(
            left.meshing_equation_residual_m_s < 1e-9 && right.meshing_equation_residual_m_s < 1e-9
        );
        // The rows are wide enough that a tooth is taken over before the last one lets go.
        assert!(ROW * det::tan(HELIX) / (core::f64::consts::PI * MODULE) > 1.0);
    }

    #[test]
    fn it_runs_at_a_steady_point_and_the_teeth_carry_the_torque() {
        let mut b = Blower::new();
        let run = |b: &mut Blower| {
            for _ in 0..600 {
                b.step(0.01);
            }
            println!(
                "blower: {:.2} m3/s of {:.2}, {:.1} kPa, vanes {:.2}, {:.0} kW, motor {:.0} N m",
                b.flow,
                b.ask,
                b.rise / 1000.0,
                b.vanes,
                b.power / 1000.0,
                b.motor_torque
            );
            b.flow / b.ask - 1.0
        };
        b.ask = b.full;
        assert!(run(&mut b).abs() < 0.02);
        let ratio = b.omega[1] / b.omega[0];
        assert!(
            (ratio - WHEEL_TEETH as f64 / PINION_TEETH as f64).abs() < 0.02,
            "ratio {ratio}"
        );
        assert!(
            (0.94..1.0).contains(&(b.omega[0] / SYNC)),
            "speed {}",
            b.omega[0]
        );
        let carried = b.tooth_force * b.base[0];
        assert!(
            (carried - b.motor_torque).abs() < 0.25 * b.motor_torque,
            "{carried} against {}",
            b.motor_torque
        );
        b.ask = 0.4 * b.full;
        assert!(run(&mut b).abs() < 0.02, "the vanes turn it down");
        // The hottest hour in a hundred asks the most of it: thin, wet air, and more of it.
        let day = crate::weather::Weather::new(crate::given::HOT_DAY_C.value, 24.0, 1012.0, 3.0);
        b.air = [day.kelvin, day.pascal, day.density()];
        b.full *= 1.03 * day.kelvin / 277.0;
        b.ask = b.full;
        assert!(run(&mut b).abs() < 0.02, "the hottest hour");
        assert!(b.vanes < 0.95, "nothing in hand: {}", b.vanes);
    }
}
