//! Pumps that lift a liquid from one pressure to a higher one, and the motors that turn them (RC-33.75).
//!
//! 1. **The pump** needs volume times rise in pressure, over its efficiency. The efficiency is the least that Regulation (EU) No 547/2012 allows a water
//!    pump at its best point. It hangs on flow and on the specific speed: small pumps and pumps for a great head at little flow are worse.
//! 2. **The motor** has the least efficiency that Regulation (EU) 2019/1781 asks of class IE3 with four poles.
//!
//! Where nobody prints speed and stages, [`Pump::choose`] takes those with the best efficiency.
//!
//! The formula was made for clean cold water and for pumps up to 150 kW and 16 bar. FORL uses it for oil and beyond both. Not in here: part load, wear, what a
//! thick oil costs, and the height of a unit.

use forl_unitops::network::det;
use std::fmt;

/// Metres a second, each second. numbers: exact
pub const GRAVITY: f64 = 9.80665;

/// The formula's constant for pumps with own bearings at 2 900 and at 1 450 a minute, for the efficiency index of 0,40 that new pumps must have since
/// 1 January 2015.
/// numbers: published (`pump/eu-547-2012/constant_2900_index_40` and `constant_1450_index_40` in tests/fixtures/plant/figures.tsv)
pub const INDEX_40: [f64; 2] = [130.27, 128.07];
/// For the index of 0,10, which they had to have from 1 January 2013.
/// numbers: published (`pump/eu-547-2012/constant_2900_index_10` and `constant_1450_index_10`)
pub const INDEX_10: [f64; 2] = [135.60, 132.58];
/// The two speeds for which the regulation prints constants, a minute. numbers: published (`pump/eu-547-2012/speed_fast` and `speed_slow`)
const PRINTED: [f64; 2] = [2900.0, 1450.0];
/// Slower pumps turn at 1 450 a minute over 2 to this number. numbers: invented
const SLOWEST: usize = 6;
/// The most that one stage lifts at each of the printed speeds, m. numbers: published (`pump/eu-547-2012/head_fast` and `head_slow`)
const STAGE_M: [f64; 2] = [140.0, 90.0];
/// Specific speeds of pumps with own bearings, a minute. numbers: published (`pump/eu-547-2012/specific_speed_from` and `specific_speed_to`)
const SPECIFIC: [f64; 2] = [6.0, 80.0];
/// The most stages: as many as the feed pump of `pump/cira` has.
const STAGES: usize = 7;

/// For the logarithm of the specific speed, that of the flow in m³/h, their squares and their product, percent.
/// numbers: published (`pump/eu-547-2012/x`, `y`, `x_squared`, `y_squared`, `x_y`)
const FORMULA: [f64; 5] = [88.59, 13.46, -11.48, -0.85, -0.38];

/// The shaft's power from which each formula holds, kW, and its coefficients for the third, second, first and no power of the decimal logarithm.
/// Between 0.55 and 0.75 kW the regulation draws a straight line. FORL keeps the formula of the small motors there.
/// numbers: published (`motor/eu-2019-1781/small_a` to `small_d` and `a` to `d`)
const MOTORS: [(f64, [f64; 4]); 2] = [
    (0.12, [7.6356, 4.8236, 21.0903, 86.0998]),
    (0.75, [0.0773, -1.8951, 9.2984, 83.7025]),
];
/// From this shaft power on the regulation prints one efficiency, kW and percent. It ends at 1 000 kW, and FORL keeps it beyond.
/// numbers: published (`motor/eu-2019-1781/power_200` and `efficiency_200`)
const GREAT: [f64; 2] = [200.0, 96.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PumpError {
    /// A flow, density or pressure that is no number or not above zero, a rise that is none, or a pump without stages.
    InvalidOperation,
    /// So little flow for so much head that no pump of the regulation does it: its specific speed at the greatest speed and with the most stages.
    TooLittleFlow { specific_speed: f64 },
    /// The formula leaves nothing, or less. Percent.
    NoEfficiency { percent: f64 },
    /// The regulation has no motor so small, W.
    TooLittlePower { watt: f64 },
}

impl PumpError {
    pub fn refusal_code(&self) -> u16 {
        match self {
            Self::InvalidOperation => 110,
            _ => 106,
        }
    }
}

impl fmt::Display for PumpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for PumpError {}

/// A pump at its best point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pump {
    /// Turns a minute.
    pub speed: f64,
    pub stages: usize,
    /// What one stage lifts, m of the liquid.
    pub stage_m: f64,
    pub specific_speed: f64,
    /// Work on the liquid over work of the shaft.
    pub efficiency: f64,
    /// Whether a stage's lift and its specific speed lie where the regulation has them.
    pub within: bool,
}

fn positive(values: &[f64]) -> bool {
    values.iter().all(|x| x.is_finite() && *x > 0.0)
}

/// Turns a minute of a like pump that lifts 1 m³/s by 1 m.
fn specific_speed(m3_h: f64, stage_m: f64, speed: f64) -> f64 {
    let root = stage_m.sqrt();
    speed * (m3_h / 3600.0).sqrt() / (root * root.sqrt()) // numbers: exact (seconds in an hour)
}

impl Pump {
    /// The pump with this speed and this many stages. `index` holds the formula's two constants.
    pub fn new(
        m3_h: f64,
        head_m: f64,
        speed: f64,
        stages: usize,
        index: [f64; 2],
    ) -> Result<Self, PumpError> {
        if !positive(&[m3_h, head_m, speed]) || stages == 0 {
            return Err(PumpError::InvalidOperation);
        }
        let printed = usize::from(speed <= PRINTED[1]);
        let stage_m = head_m / stages as f64;
        let specific_speed = specific_speed(m3_h, stage_m, speed);
        let [x, y, xx, yy, xy] = FORMULA;
        let of_shape = det::ln(specific_speed);
        // Beyond this flow the formula would fall again. It was not made for pumps so great, and the summit stays.
        let summit = (y + xy * of_shape) / (-2.0 * yy); // numbers: exact
        let of_flow = det::ln(m3_h).min(summit);
        let percent = x * of_shape
            + y * of_flow
            + xx * of_shape * of_shape
            + yy * of_flow * of_flow
            + xy * of_shape * of_flow
            - index[printed];
        if !positive(&[percent]) {
            return Err(PumpError::NoEfficiency { percent });
        }
        Ok(Self {
            speed,
            stages,
            stage_m,
            specific_speed,
            efficiency: percent / 100.0, // numbers: exact
            within: stage_m <= STAGE_M[printed]
                && (SPECIFIC[0]..=SPECIFIC[1]).contains(&specific_speed),
        })
    }

    /// The pump with the speed and the stages that give the best efficiency.
    ///
    /// If no stage lifts as little as the regulation has it, the pump has the most stages. If even the slowest pump is too quick for so much flow, it is taken
    /// with one stage.
    pub fn choose(m3_h: f64, head_m: f64, index: [f64; 2]) -> Result<Self, PumpError> {
        let slower = (2..=SLOWEST).map(|part| PRINTED[1] / part as f64);
        let speeds: Vec<f64> = PRINTED.into_iter().chain(slower).collect();
        let best = |stages: std::ops::RangeInclusive<usize>, sound: fn(&Self) -> bool| {
            let mut found: Option<Self> = None;
            for &speed in &speeds {
                for stages in stages.clone() {
                    match Self::new(m3_h, head_m, speed, stages, index) {
                        Ok(pump) if sound(&pump) => {
                            if found.is_none_or(|other| pump.efficiency > other.efficiency) {
                                found = Some(pump);
                            }
                        }
                        Err(PumpError::InvalidOperation) => {
                            return Err(PumpError::InvalidOperation);
                        }
                        _ => {}
                    }
                }
            }
            Ok(found)
        };
        if let Some(pump) = best(1..=STAGES, |pump| pump.within)? {
            return Ok(pump);
        }
        let shaped = |pump: &Self| {
            (SPECIFIC[0]..=SPECIFIC[1]).contains(&pump.specific_speed) // numbers: exact
        };
        if let Some(pump) = best(STAGES..=STAGES, shaped)? {
            return Ok(pump);
        }
        let quickest = specific_speed(m3_h, head_m / STAGES as f64, PRINTED[0]);
        if quickest < SPECIFIC[0] {
            return Err(PumpError::TooLittleFlow {
                specific_speed: quickest,
            });
        }
        Self::new(m3_h, head_m, speeds[SLOWEST], 1, index)
    }
}

/// Work of the shaft over work from the wires.
pub fn motor(shaft_w: f64) -> Result<f64, PumpError> {
    let kilowatt = shaft_w / 1e3; // numbers: exact
    if kilowatt >= GREAT[0] {
        return Ok(GREAT[1] / 100.0); // numbers: exact
    }
    let fitting = MOTORS.iter().rev().find(|(from, _)| kilowatt >= *from);
    let Some((_, [a, b, c, d])) = fitting else {
        return Err(PumpError::TooLittlePower { watt: shaft_w });
    };
    let power = det::ln(kilowatt) / std::f64::consts::LN_10;
    Ok((((a * power + b) * power + c) * power + d) / 100.0) // numbers: exact
}

/// A liquid to be lifted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lift {
    pub kg_s: f64,
    pub kg_m3: f64,
    /// Before and behind the pump.
    pub pascal: [f64; 2],
}

/// A pump with its motor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Driven {
    pub pump: Pump,
    pub motor: f64,
    /// What the liquid takes up, what the shaft gives and what the wires bring.
    pub liquid_w: f64,
    pub shaft_w: f64,
    pub wire_w: f64,
}

impl Lift {
    pub fn m3_h(&self) -> f64 {
        3600.0 * self.kg_s / self.kg_m3 // numbers: exact
    }

    /// Metres of this liquid.
    pub fn head_m(&self) -> f64 {
        (self.pascal[1] - self.pascal[0]) / (self.kg_m3 * GRAVITY)
    }

    pub fn driven(&self, pump: Pump) -> Result<Driven, PumpError> {
        let liquid_w = self.kg_s / self.kg_m3 * (self.pascal[1] - self.pascal[0]);
        let shaft_w = liquid_w / pump.efficiency;
        let motor = motor(shaft_w)?;
        Ok(Driven {
            pump,
            motor,
            liquid_w,
            shaft_w,
            wire_w: shaft_w / motor,
        })
    }

    /// With the pump that fits best. A pump without flow stands still: none.
    pub fn lifted(&self, index: [f64; 2]) -> Result<Option<Driven>, PumpError> {
        let [low, high] = self.pascal;
        // A pump may draw from a vacuum, but not from less than none.
        if !positive(&[self.kg_m3, high]) || !(0.0..high).contains(&low) {
            return Err(PumpError::InvalidOperation);
        }
        if self.kg_s == 0.0 {
            return Ok(None);
        }
        let pump = Pump::choose(self.m3_h(), self.head_m(), index)?;
        self.driven(pump).map(Some)
    }
}
