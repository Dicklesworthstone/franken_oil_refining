//! What boils above the end of a crude's assay, by Riazi's distribution.
//!
//! (T − T0)/T0 = ((A/B)·ln(1/(1 − x)))^(1/B), with T the absolute boiling temperature and x the share that has boiled (Tovar and others, Distillation and
//! Absorption 2010, eq. 4). T0, A and B belong to one oil and are fitted to the part of its curve that was measured. The paper keeps B at 1.5 for every oil,
//! which does worse here.
//!
//! **It does not complete an assay.** Fitted to 37 crudes up to 490 °C, it misses what boils below 550 °C by 3.0 in 100 of the crude's weight, and the
//! average of the other crudes misses it by 2.1 (RC-33.52, `docs/twin.md`). Use it where nothing was measured, and say so.

use forl_qty::det;

/// The coldest T0 that a fit may choose, K.
pub const COLDEST_K: f64 = 150.0;
/// The powers B that a fit may choose.
pub const POWERS: [f64; 2] = [0.5, 5.0];
/// Three unknowns need more than three points.
const FEWEST_POINTS: usize = 4;
/// Trial values of an unknown before the best stretch between two of them is searched.
const TRIALS: usize = 24;
/// Each step leaves 0.618 of the stretch, so these leave a millionth of it.
const STEPS: usize = 29;
/// A step in ln c below which the shares no longer change.
const CLOSE: f64 = 1e-9;

#[derive(Clone, Debug, PartialEq)]
pub enum HeavyEndError {
    TooFewPoints,
    /// A temperature that is not above the one before, or a share below the one before.
    Unordered {
        point: usize,
    },
    /// Not finite, below zero, or a share of one and more.
    OutsideRange {
        point: usize,
    },
    InvalidParameter,
}

impl HeavyEndError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Unordered { .. } => Some(105),
            _ => None,
        }
    }
}

impl std::fmt::Display for HeavyEndError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for HeavyEndError {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeavyEnd {
    start_k: f64,
    a: f64,
    b: f64,
}

impl HeavyEnd {
    pub fn new(start_k: f64, a: f64, b: f64) -> Result<Self, HeavyEndError> {
        if [start_k, a, b].iter().all(|v| v.is_finite() && *v > 0.0) {
            Ok(Self { start_k, a, b })
        } else {
            Err(HeavyEndError::InvalidParameter)
        }
    }

    /// Least squares on the shares, each point with the same weight. Points: K and the share that boils below.
    pub fn fit(points: &[[f64; 2]]) -> Result<Self, HeavyEndError> {
        check(points)?;
        let first = points[0][0];
        if first <= COLDEST_K {
            return Err(HeavyEndError::OutsideRange { point: 0 });
        }
        let best_power = |start| least(POWERS, |b| best_scale(points, start, b).1);
        let start_k = least([COLDEST_K, first], |start| {
            best_scale(points, start, best_power(start)).1
        });
        let b = best_power(start_k);
        // share = 1 − exp(−c·((T − T0)/T0)^B), so c = B/A.
        Self::new(start_k, b / best_scale(points, start_k, b).0, b)
    }

    /// The same T0 and B, with the A that leads the curve through one more point.
    pub fn through(&self, kelvin: f64, share: f64) -> Result<Self, HeavyEndError> {
        if !(kelvin > self.start_k && share > 0.0 && share < 1.0) {
            return Err(HeavyEndError::InvalidParameter);
        }
        let rest = -det::ln(1.0 - share);
        Self::new(
            self.start_k,
            self.b * power(kelvin, self.start_k, self.b) / rest,
            self.b,
        )
    }

    /// T0 in K, A and B.
    pub fn parameters(&self) -> [f64; 3] {
        [self.start_k, self.a, self.b]
    }

    /// The share that boils below a temperature. Zero up to T0.
    pub fn share(&self, kelvin: f64) -> f64 {
        1.0 - det::exp(-self.b / self.a * power(kelvin, self.start_k, self.b))
    }

    /// The temperature below which a share boils, K.
    pub fn kelvin(&self, share: f64) -> Result<f64, HeavyEndError> {
        if !(0.0..1.0).contains(&share) {
            return Err(HeavyEndError::InvalidParameter);
        }
        if share == 0.0 {
            return Ok(self.start_k);
        }
        let inner = -self.a / self.b * det::ln(1.0 - share);
        Ok(self.start_k * (1.0 + det::exp(det::ln(inner) / self.b)))
    }
}

fn check(points: &[[f64; 2]]) -> Result<(), HeavyEndError> {
    if points.len() < FEWEST_POINTS {
        return Err(HeavyEndError::TooFewPoints);
    }
    for (point, [kelvin, share]) in points.iter().enumerate() {
        if !(kelvin.is_finite() && *kelvin > 0.0 && (0.0..1.0).contains(share)) {
            return Err(HeavyEndError::OutsideRange { point });
        }
        if point > 0 && !(*kelvin > points[point - 1][0] && *share >= points[point - 1][1]) {
            return Err(HeavyEndError::Unordered { point });
        }
    }
    if points[points.len() - 1][1] > 0.0 {
        Ok(())
    } else {
        Err(HeavyEndError::OutsideRange {
            point: points.len() - 1,
        })
    }
}

/// ((T − T0)/T0)^B, zero up to T0.
fn power(kelvin: f64, start_k: f64, b: f64) -> f64 {
    if kelvin <= start_k {
        return 0.0;
    }
    det::exp(b * det::ln((kelvin - start_k) / start_k))
}

/// The c that fits best for a given T0 and B, and the sum of the squared misses.
fn best_scale(points: &[[f64; 2]], start_k: f64, b: f64) -> (f64, f64) {
    let powers: Vec<f64> = points.iter().map(|p| power(p[0], start_k, b)).collect();
    let misses = |c: f64| -> f64 {
        let each = powers.iter().zip(points);
        each.map(|(u, p)| {
            let miss = 1.0 - det::exp(-c * u) - p[1];
            miss * miss
        })
        .sum()
    };
    // The last point alone gives the first guess.
    let last = points.len() - 1;
    let mut c = -det::ln(1.0 - points[last][1]) / powers[last];
    let mut now = misses(c);
    for _ in 0..STEPS {
        // Gauss and Newton's step in ln c, halved until it helps.
        let [mut down, mut across] = [0.0; 2];
        for (u, p) in powers.iter().zip(points) {
            let left = det::exp(-c * u);
            let slope = left * c * u;
            down += slope * (1.0 - left - p[1]);
            across += slope * slope;
        }
        let mut step = -down / across;
        while step.abs() > CLOSE && misses(c * det::exp(step)) > now {
            step *= 0.5;
        }
        if step.is_nan() || step.abs() <= CLOSE {
            break;
        }
        c *= det::exp(step);
        now = misses(c);
    }
    (c, now)
}

/// Where a function is least between two ends: the best of some trial values, then the golden section around it.
fn least([low, high]: [f64; 2], f: impl Fn(f64) -> f64) -> f64 {
    let at = |i: usize| low + (high - low) * i as f64 / TRIALS as f64;
    let mut best = (0, f64::INFINITY);
    for i in 0..=TRIALS {
        let value = f(at(i));
        if value < best.1 {
            best = (i, value);
        }
    }
    let [mut from, mut to] = [at(best.0.saturating_sub(1)), at((best.0 + 1).min(TRIALS))];
    let golden = (det::sqrt(5.0) - 1.0) / 2.0;
    let mut inner = [to - golden * (to - from), from + golden * (to - from)];
    let mut values = inner.map(&f);
    for _ in 0..STEPS {
        if values[0] < values[1] {
            to = inner[1];
            inner = [to - golden * (to - from), inner[0]];
            values = [f(inner[0]), values[0]];
        } else {
            from = inner[0];
            inner = [inner[1], from + golden * (to - from)];
            values = [values[1], f(inner[1])];
        }
    }
    let middle = (from + to) / 2.0;
    // The least value may lie at an end, which the section only approaches.
    if best.1 < f(middle) {
        at(best.0)
    } else {
        middle
    }
}
