//! Narrow cuts of a crude and the laws that describe them.
//!
//! The boiling curve is a straight line between its measured points, as in `forl_basis::tbp_curve`. All cuts share one Watson
//! factor, the one with which their volumes add up to the crude's. So a paraffinic light end beside an aromatic residue is out of
//! reach, and so is the split into gases below butane.

use super::{CrudeError, within};
use forl_qty::det;
use std::f64::consts::LN_10;

const ZERO_K: f64 = 273.15; // numbers: exact
/// J/kg in one Btu/lb. numbers: exact
const BTU_LB: f64 = 2_326.0;
/// Water at 60 °F, kg/m³, to which specific gravity refers.
/// numbers: published (National Bureau of Standards Miscellaneous Publication 97, 1929: 8.33722 pounds in a US gallon)
pub const WATER_KG_M3: f64 = 999.019;
/// The cuts of [`Cuts::new`] end here, °C, and what boils above is one cut that boils here. The API's law for the molar mass ends at 627 °C.
/// numbers: published (Processes 11 (2023) 426, eq. 9: 300 to 900 K)
const LAST_CUT_C: f64 = 600.0;
/// The end of Goossens' law for heavier cuts, °C.
/// numbers: published (the same paper, eq. 7: 306 to 1,012 K)
const LAST_HEAVY_C: f64 = 738.85;
/// kg/kmol, the same law's other limit.
/// numbers: published (Processes 11 (2023) 426, eq. 9)
const HEAVIEST: f64 = 700.0;
/// Temperatures of the laws for heat, K: 32 to 750 °F for the liquid.
/// numbers: published (National Bureau of Standards Miscellaneous Publication 97, 1929, p. 26)
pub const HEAT_RANGE_K: [f64; 2] = [273.15, 672.04];
/// Specific gravities of the oils with which the Bureau compared its law for the liquid's heat.
/// numbers: published (the same publication, Table 11)
pub const GRAVITY_RANGE: [f64; 2] = [0.64, 1.0];

#[derive(Clone, Debug, PartialEq)]
pub struct Cuts {
    /// Boiling temperatures at which the cuts meet, °C, one more than there are cuts.
    pub edges_c: Vec<f64>,
    /// At one atmosphere.
    pub boiling_k: Vec<f64>,
    /// Specific gravity at 60/60 °F.
    pub gravity: Vec<f64>,
    pub kg_kmol: Vec<f64>,
    /// In the crude.
    pub kg_h: Vec<f64>,
    pub watson: f64,
}

/// Heat content above the liquid at 0 °C, J/kg, and its slope with temperature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heat {
    pub liquid: f64,
    pub liquid_slope: f64,
    pub vapor: f64,
    pub vapor_slope: f64,
}

/// Vapor pressure in Pa and its slope with temperature: Maxwell and Bonnell's charts of 1955 for a Watson factor of 12. Their correction for
/// other factors is left out.
pub fn vapor_pressure(kelvin: f64, boiling_k: f64) -> (f64, f64) {
    // numbers: published (J. Jechura, CBEN 409, Colorado School of Mines, July 2019, p. 93, in °R)
    let per = 748.1 * (1.0 / (1.8 * boiling_k) - 0.000_286_7);
    let x = (1.0 / (1.8 * kelvin) - 0.000_286_7) / per; // numbers: published (the same page)
    // numbers: published (the same page)
    let [a, b, c, d] = if x > 0.002_184_346 {
        [3_000.538, 6.761_560, 43.0, 0.987_672]
    } else if x < 0.001_201_343 {
        [2_770.085, 6.412_631, 36.0, 0.989_679]
    } else {
        [2_663.129, 5.994_296, 95.76, 0.972_546]
    };
    let below = c * x - d;
    let pascal = 133.322_368 * det::exp(LN_10 * (a * x - b) / below); // numbers: exact
    let slope = -LN_10 * (b * c - a * d) / (below * below) / (1.8 * kelvin * kelvin * per); // numbers: exact
    (pascal, pascal * slope)
}

/// Equations 5 and 6 of NBS Miscellaneous Publication 97. The Bureau found the first good to 4% up to 400 °F and to about 5% up to 750 °F,
/// and the second to 10%.
pub fn heat(kelvin: f64, gravity: f64) -> Heat {
    let f = 1.8 * (kelvin - ZERO_K) + 32.0; // numbers: exact
    let root = det::sqrt(gravity);
    // numbers: published (NBS Miscellaneous Publication 97, 1929, eq. 5, from 32 °F)
    let liquid = BTU_LB * (0.388 * (f - 32.0) + 0.000_45 / 2.0 * (f * f - 1_024.0)) / root;
    let liquid_slope = 1.8 * BTU_LB * (0.388 + 0.000_45 * f) / root; // numbers: published (the same equation)
    let latent = BTU_LB * (110.9 - 0.09 * f) / gravity; // numbers: published (the same print, eq. 6)
    Heat {
        liquid,
        liquid_slope,
        vapor: liquid + latent,
        vapor_slope: liquid_slope - 1.8 * BTU_LB * 0.09 / gravity, // numbers: published (the same equation)
    }
}

/// kg/m³ of a liquid oil at its own temperature, from its density at 60 °F. The law of Standing and Katz at one atmosphere, for light oils.
/// No range is printed. For an oil of 22 °API it stands 0.2% above the National Bureau of Standards' table of 1937 at 100 °F and 3.4% above
/// it at 499 °F, where the table ends. The tower does not use it.
pub fn hot_density(kelvin: f64, kg_m3: f64) -> f64 {
    const LB_FT3: f64 = 0.453_592_37 / 0.028_316_846_592; // numbers: exact
    let cold = kg_m3 / LB_FT3;
    let warmer = 1.8 * kelvin - 520.0; // numbers: published (RSC Advances 10 (2020) 33911, eq. 41, in °R)
    // numbers: published (the same equation; the print lacks the bracket before 8.1)
    let first = 0.0133 + 152.4 * det::exp(-2.45 * det::ln(cold));
    let second = 8.1e-6 - 0.0622 * det::exp(-0.764 * LN_10 * cold); // numbers: published (the same equation)
    LB_FT3 * (cold - first * warmer + second * warmer * warmer)
}

/// kg/kmol, from the boiling temperature and the gravity.
pub fn molar_mass(boiling_k: f64, gravity: f64) -> f64 {
    // numbers: published (Processes 11 (2023) 426, eq. 9, after the API Technical Data Book)
    let [a, b, c, d, e, f] = [42.965, 2.097e-4, 7.787_12, 2.084_76e-3, 1.260_07, 4.983_08];
    let power = b * boiling_k - c * gravity
        + d * boiling_k * gravity
        + e * det::ln(boiling_k)
        + f * det::ln(gravity);
    a * det::exp(power)
}

/// kg/kmol of cuts too heavy for that law: Goossens' of 1996, for 75 to 1,700 kg/kmol. At 600 °C it gives 4 to 5% less.
pub fn heavy_molar_mass(boiling_k: f64, gravity: f64) -> f64 {
    // numbers: published (Processes 11 (2023) 426, eq. 7)
    let power = 1.528_69 + 0.064_86 * det::ln(boiling_k / (1_078.0 - boiling_k));
    0.010_770 * det::exp(power * det::ln(boiling_k)) / gravity // numbers: published (the same equation)
}

impl Cuts {
    /// `curve`: °C at one atmosphere and the mass share that boils below. `width_k`: of a cut.
    pub fn new(curve: &[[f64; 2]], kg_h: f64, m3_h: f64, width_k: f64) -> Result<Self, CrudeError> {
        Self::up_to(curve, kg_h, m3_h, width_k, LAST_CUT_C)
    }

    /// The same with cuts up to `last_c`. A vacuum tower needs them: in one cut at 600 °C the heaviest oil would boil with the gas oil.
    pub fn up_to(
        curve: &[[f64; 2]],
        kg_h: f64,
        m3_h: f64,
        width_k: f64,
        last_c: f64,
    ) -> Result<Self, CrudeError> {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let rising = curve
            .windows(2)
            .all(|w| w[1][0] > w[0][0] && w[1][1] > w[0][1]);
        let whole = curve.len() > 1
            && curve[0] == [0.0, 0.0]
            && (LAST_CUT_C..=LAST_HEAVY_C).contains(&last_c)
            && curve[curve.len() - 1][0] > last_c
            && curve[curve.len() - 1][1] <= 1.0;
        // numbers: solver
        if !(rising && whole && positive(kg_h) && positive(m3_h) && (2.0..=60.0).contains(&width_k))
        {
            return Err(CrudeError::InvalidSpecification);
        }
        let count = (last_c / width_k).round() as usize;
        let mut edges_c: Vec<f64> = (0..=count)
            .map(|i| last_c * i as f64 / count as f64)
            .collect();
        let below = |c: f64| {
            let i = curve
                .partition_point(|p| p[0] <= c)
                .clamp(1, curve.len() - 1);
            let ([c0, s0], [c1, s1]) = (curve[i - 1], curve[i]);
            s0 + (s1 - s0) * (c - c0) / (c1 - c0)
        };
        let mut masses: Vec<f64> = edges_c
            .windows(2)
            .map(|e| (below(e[1]) - below(e[0])) * kg_h)
            .collect();
        masses.push((1.0 - below(last_c)) * kg_h);
        let mut boiling_k: Vec<f64> = edges_c
            .windows(2)
            .map(|e| (e[0] + e[1]) / 2.0 + ZERO_K)
            .collect();
        boiling_k.push(last_c + ZERO_K);
        edges_c.push(curve[curve.len() - 1][0]);
        // Watson's factor is the cube root of the boiling temperature in °R over the gravity.
        let roots: Vec<f64> = boiling_k
            .iter()
            .map(|k| det::exp(det::ln(1.8 * k) / 3.0)) // numbers: exact
            .collect();
        let volume: f64 = masses.iter().zip(&roots).map(|(m, r)| m / r).sum();
        let watson = m3_h * WATER_KG_M3 / volume;
        let gravity: Vec<f64> = roots.iter().map(|r| r / watson).collect();
        let mut kg_kmol = Vec::with_capacity(gravity.len());
        for (&b, &g) in boiling_k.iter().zip(&gravity) {
            within("gravity of a cut", g, GRAVITY_RANGE)?;
            kg_kmol.push(if b > LAST_CUT_C + ZERO_K {
                heavy_molar_mass(b, g)
            } else {
                within("molar mass of a cut", molar_mass(b, g), [0.0, HEAVIEST])?
            });
        }
        Ok(Self {
            edges_c,
            boiling_k,
            gravity,
            kg_kmol,
            kg_h: masses,
            watson,
        })
    }

    /// °C at which 95% by volume of a product are over in test D86. `kg_h`: of each cut in it.
    pub fn d86_95_c(&self, kg_h: &[f64]) -> Option<f64> {
        let volumes: Vec<f64> = kg_h.iter().zip(&self.gravity).map(|(m, g)| m / g).collect();
        let wanted = 0.95 * volumes.iter().sum::<f64>(); // numbers: exact
        let mut over = 0.0;
        for (volume, edges) in volumes.iter().zip(self.edges_c.windows(2)) {
            if over + volume >= wanted && *volume > 0.0 {
                let true_c = edges[0] + (edges[1] - edges[0]) * (wanted - over) / volume;
                let rankine = 1.8 * (true_c + ZERO_K); // numbers: exact
                // numbers: published (the API's method of 1987 in J. Jechura, CBEN 409, July 2019, p. 97)
                let test = det::exp(det::ln(rankine / 0.8008) / 1.0355);
                return Some(test / 1.8 - ZERO_K); // numbers: exact
            }
            over += volume;
        }
        None
    }
}
