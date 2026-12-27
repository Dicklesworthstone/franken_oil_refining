//! How thick an oil runs, as its kinematic viscosity in mm²/s: between two temperatures at which it was measured, and mixed with other oils.
//!
//! **With temperature** log log Z falls in a straight line with log T (ASTM D341). Z is the viscosity and a little more, which Mölder and others print in full
//! (Oil Shale 1999, 16(4)). The line is asked only between measured points and returns each of them as it was measured.
//!
//! **In a mixture** ln ln(v + 0.8) adds up by weight, the rule known as Refutas. Soleimani and others print it (Iranian Journal of Chemistry and Chemical
//! Engineering 2021). `forl_stream::blend::RefutasCard` is the same rule with stock-keeping around it.
//!
//! Both rules know viscosities only. They cannot know that an aromatic oil thins a residue more than a paraffinic one of the same viscosity. Nineteen measured
//! mixtures of diesel and kerosene were foretold and missed by 13.8 in 100 where 3 were allowed (RC-33.85, `docs/twin.md`).

use forl_qty::det;

/// Below this Z has further terms, which are not taken up here. mm²/s.
pub const THINNEST: f64 = 0.9;
/// The index of a mixture has no value at 0.2 mm²/s. It is asked no lower than this, which is chosen.
pub const THINNEST_PART: f64 = 0.3;
/// The mending of Z for thin oils: [C, D], each exp(first + second * v).
const MENDED: [[f64; 2]; 2] = [[-1.14883, -2.65868], [-0.0038138, -12.5645]];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViscosityError {
    /// Not finite, thinner than `THINNEST` or in a mixture than `THINNEST_PART`, or a weight that is no weight.
    OutsideRange,
    /// Measured points must rise in temperature and fall in viscosity.
    Unordered,
    /// The oil was not measured on both sides of this temperature.
    Unmeasured { kelvin: f64, between: [f64; 2] },
}

impl ViscosityError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Unordered => Some(105),
            Self::OutsideRange | Self::Unmeasured { .. } => None,
        }
    }
}

impl std::fmt::Display for ViscosityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ViscosityError {}

fn from(least: f64, cst: f64) -> Result<f64, ViscosityError> {
    if cst.is_finite() && cst >= least {
        Ok(cst)
    } else {
        Err(ViscosityError::OutsideRange)
    }
}

fn thick(cst: f64) -> Result<f64, ViscosityError> {
    from(THINNEST, cst)
}

fn mending(cst: f64) -> f64 {
    let [c, d] = MENDED.map(|[first, second]| det::exp(first + second * cst));
    c - d
}

/// log log Z, in natural logarithms.
fn height(cst: f64) -> f64 {
    det::ln(det::ln(cst + 0.7 + mending(cst)))
}

/// The viscosity whose log log Z this is. The mending changes by less than a tenth of what the viscosity does, so putting it in again and again settles.
fn below(height: f64) -> f64 {
    let z = det::exp(det::exp(height));
    let mut cst = z - 0.7;
    for _ in 0..40 {
        cst = z - 0.7 - mending(cst);
    }
    cst
}

/// An oil's measured viscosities.
#[derive(Clone, Debug, PartialEq)]
pub struct Measured {
    points: Vec<[f64; 2]>,
}

impl Measured {
    /// Points of [K, mm²/s], the coldest first.
    pub fn new(points: &[[f64; 2]]) -> Result<Self, ViscosityError> {
        for &[kelvin, cst] in points {
            thick(cst)?;
            if !(kelvin.is_finite() && kelvin > 0.0) {
                return Err(ViscosityError::OutsideRange);
            }
        }
        if points.is_empty() {
            return Err(ViscosityError::OutsideRange);
        }
        if points
            .windows(2)
            .any(|two| two[1][0] <= two[0][0] || two[1][1] >= two[0][1])
        {
            return Err(ViscosityError::Unordered);
        }
        Ok(Self {
            points: points.to_vec(),
        })
    }

    pub fn points(&self) -> &[[f64; 2]] {
        &self.points
    }

    /// The viscosity at a temperature from the first to the last that was measured.
    pub fn at(&self, kelvin: f64) -> Result<f64, ViscosityError> {
        if let Some([_, cst]) = self.points.iter().find(|[k, _]| *k == kelvin) {
            return Ok(*cst);
        }
        let around = self
            .points
            .array_windows()
            .find(|[cold, warm]| cold[0] < kelvin && kelvin < warm[0]);
        match around {
            // Rounding must not carry it past what was measured.
            Some(&[cold, warm]) => {
                Ok(moved(cold, slope(cold, warm), kelvin).clamp(warm[1], cold[1]))
            }
            None => Err(ViscosityError::Unmeasured {
                kelvin,
                between: [self.points[0][0], self.points[self.points.len() - 1][0]],
            }),
        }
    }

    /// An oil that was measured once, [K, mm²/s], at another temperature: it thins as this one does between its first and its last point.
    pub fn thins_like(&self, once: [f64; 2], kelvin: f64) -> Result<f64, ViscosityError> {
        let (first, last) = (self.points[0], self.points[self.points.len() - 1]);
        let span = first[0]..=last[0];
        if !(span.contains(&once[0]) && span.contains(&kelvin)) || first == last {
            return Err(ViscosityError::Unmeasured {
                kelvin,
                between: [first[0], last[0]],
            });
        }
        thick(once[1])?;
        thick(moved(once, slope(first, last), kelvin))
    }
}

fn slope([cold_k, thicker]: [f64; 2], [warm_k, thinner]: [f64; 2]) -> f64 {
    (height(thinner) - height(thicker)) / det::ln(warm_k / cold_k)
}

fn moved([from_k, cst]: [f64; 2], slope: f64, kelvin: f64) -> f64 {
    below(height(cst) + slope * det::ln(kelvin / from_k))
}

/// What adds up by weight: ln ln(v + 0.8).
pub fn index(cst: f64) -> Result<f64, ViscosityError> {
    Ok(det::ln(det::ln(from(THINNEST_PART, cst)? + 0.8)))
}

/// The viscosity that has this index.
pub fn of_index(index: f64) -> Result<f64, ViscosityError> {
    from(THINNEST_PART, det::exp(det::exp(index)) - 0.8)
}

/// Oils of one temperature in one tank: [weight, mm²/s] each, in any unit of weight. The mixture is never thinner than its thinnest part nor thicker than its
/// thickest, and oils of one viscosity keep it to the last digit.
pub fn mixed(parts: &[[f64; 2]]) -> Result<f64, ViscosityError> {
    let (mut all, mut sum) = (0.0, 0.0);
    let (mut thinnest, mut thickest) = (f64::INFINITY, 0.0_f64);
    for &[weight, cst] in parts {
        if !(weight.is_finite() && weight >= 0.0) {
            return Err(ViscosityError::OutsideRange);
        }
        let index = index(cst)?;
        if weight > 0.0 {
            all += weight;
            sum += weight * index;
            thinnest = thinnest.min(cst);
            thickest = thickest.max(cst);
        }
    }
    if !(all.is_finite() && all > 0.0) {
        return Err(ViscosityError::OutsideRange);
    }
    let cst = det::exp(det::exp(sum / all)) - 0.8;
    if cst.is_finite() {
        Ok(cst.clamp(thinnest, thickest))
    } else {
        Err(ViscosityError::OutsideRange)
    }
}

/// A mixture of which some parts were not measured, mm²/s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Between {
    /// With every such part as thin as it can be, and as thick.
    pub least: f64,
    pub most: f64,
    /// Halfway between the two, by the index.
    pub middle: f64,
}

impl Between {
    /// How far the farther end lies from the middle, as a share of it.
    pub fn spread(&self) -> f64 {
        f64::max(self.most - self.middle, self.middle - self.least) / self.middle
    }
}

/// Oils of one temperature in one tank, of which not all were measured: [weight, the thinnest that it can be, the thickest] each. Of a measured part the last
/// two are the same.
pub fn mixed_between(parts: &[[f64; 3]]) -> Result<Between, ViscosityError> {
    for &[_, thin, thick] in parts {
        if index(thin)? > index(thick)? {
            return Err(ViscosityError::Unordered);
        }
    }
    let end = |which: usize| {
        let parts: Vec<_> = parts.iter().map(|part| [part[0], part[which]]).collect();
        mixed(&parts)
    };
    let (least, most) = (end(1)?, end(2)?);
    let middle = of_index((index(least)? + index(most)?) / 2.0)?.clamp(least, most);
    Ok(Between {
        least,
        most,
        middle,
    })
}
