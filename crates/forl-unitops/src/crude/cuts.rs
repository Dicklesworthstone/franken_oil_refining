//! Narrow cuts of a crude and the laws that describe them.
//!
//! The boiling curve is a straight line between its measured points, as in `forl_basis::tbp_curve`. A cut's Watson factor is the
//! crude's own times the mean ratio that this cut has in 37 real crudes, and their volumes add up to the crude's. A crude whose cuts were
//! measured keeps the measured densities. The split into gases below butane is out of reach.

use super::{CrudeError, within};
use forl_qty::det;
use forl_thermo_bridge::petroleum::watson_root;
pub use forl_thermo_bridge::petroleum::{
    HEAT_RANGE_K, Heat, WATER_KG_M3, heat, hot_density, molar_mass,
};
use std::f64::consts::LN_10;

const ZERO_K: f64 = 273.15; // numbers: exact
/// The cuts of [`Cuts::new`] end here, °C, and what boils above is one cut that boils here. The API's law for the molar mass ends at 627 °C.
/// numbers: published (Processes 11 (2023) 426, eq. 9: 300 to 900 K)
const LAST_CUT_C: f64 = 600.0;
/// The end of Goossens' law for heavier cuts, °C.
/// numbers: published (the same paper, eq. 7: 306 to 1,012 K)
const LAST_HEAVY_C: f64 = 738.85;
/// kg/kmol, the same law's other limit.
/// numbers: published (Processes 11 (2023) 426, eq. 9)
const HEAVIEST: f64 = 700.0;
/// Specific gravities that a cut may have. The Bureau gives petroleum asphalts the heat of an oil of 1.00, within 5% of all that was measured, and
/// calls 0 to 15 °API their range. At 0.62, that of an oil of 0.64 is 2% too low for the liquid and 3% for its vaporization, less than either
/// law's own error.
/// numbers: published (the same publication, pp. 6 and 42: 0 °API is 141.5/131.5), invented (0.62)
pub const GRAVITY_RANGE: [f64; 2] = [0.62, 1.076];
/// How the Watson factor of a cut stands to that of its crude: the cut's upper end in °C, and the mean ratio. What boils above the last
/// end has one ratio, because the residue was measured as one. No density was printed for 360 to 380 °C: the mean of its neighbors stands there.
/// numbers: fitted (to 37 crudes in Energies 15 (2022) 7765, supplement, Tables S2 and S3; related crudes count as one)
pub const WATSON_SHAPE: [[f64; 2]; 24] = [
    [70.0, 1.0432],
    [100.0, 1.0176],
    [110.0, 1.0099],
    [130.0, 1.0070],
    [150.0, 1.0043],
    [170.0, 1.0031],
    [180.0, 1.0024],
    [200.0, 0.9993],
    [220.0, 1.0020],
    [240.0, 1.0032],
    [260.0, 0.9991],
    [280.0, 0.9934],
    [300.0, 1.0020],
    [320.0, 1.0070],
    [340.0, 1.0009],
    [360.0, 0.9995],
    [380.0, 1.0038],
    [390.0, 1.0081],
    [430.0, 1.0119],
    [470.0, 1.0145],
    [490.0, 1.0170],
    [540.0, 1.0207],
    [550.0, 1.0231],
    [f64::INFINITY, 0.9670],
];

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
    /// The one factor that would give the whole crude its density.
    pub watson: f64,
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

/// kg/kmol of cuts too heavy for that law: Goossens' of 1996, for 75 to 1,700 kg/kmol. At 600 °C it gives 4 to 5% less.
pub fn heavy_molar_mass(boiling_k: f64, gravity: f64) -> f64 {
    // numbers: published (Processes 11 (2023) 426, eq. 7)
    let power = 1.528_69 + 0.064_86 * det::ln(boiling_k / (1_078.0 - boiling_k));
    0.010_770 * det::exp(power * det::ln(boiling_k)) / gravity // numbers: published (the same equation)
}

/// The entry for what boils at `boiling_k` in a list that names each cut's upper end in °C.
fn entry(list: &[[f64; 2]], boiling_k: f64) -> usize {
    list.partition_point(|e| e[0] <= boiling_k - ZERO_K)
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
        if !(m3_h.is_finite() && m3_h > 0.0) {
            return Err(CrudeError::InvalidSpecification);
        }
        let mut cuts = Self::sliced(curve, kg_h, width_k, last_c)?;
        for (g, &b) in cuts.gravity.iter_mut().zip(&cuts.boiling_k) {
            *g /= WATSON_SHAPE[entry(&WATSON_SHAPE, b)][1];
        }
        // The volumes were those of a crude with a factor of 1.
        let factor = m3_h / cuts.m3_h();
        cuts.gravity.iter_mut().for_each(|g| *g /= factor);
        cuts.weighed()
    }

    /// A crude whose cuts were measured. `gravity`: the upper end of each measured cut in °C, the last beyond `last_c`, and its specific gravity at
    /// 60/60 °F. Inside a measured cut one Watson factor holds.
    pub fn measured(
        curve: &[[f64; 2]],
        kg_h: f64,
        gravity: &[[f64; 2]],
        width_k: f64,
        last_c: f64,
    ) -> Result<Self, CrudeError> {
        let rising = gravity.windows(2).all(|w| w[1][0] > w[0][0]);
        let whole = gravity.last().is_some_and(|g| g[0] > last_c);
        if !(rising && whole && gravity.iter().all(|g| g[1].is_finite() && g[1] > 0.0)) {
            return Err(CrudeError::InvalidSpecification);
        }
        let mut cuts = Self::sliced(curve, kg_h, width_k, last_c)?;
        let mut sums = vec![[0.0; 2]; gravity.len()];
        for ((kg, g), &b) in cuts.kg_h.iter().zip(&cuts.gravity).zip(&cuts.boiling_k) {
            let sum = &mut sums[entry(gravity, b)];
            *sum = [sum[0] + kg, sum[1] + kg / g];
        }
        for (g, &b) in cuts.gravity.iter_mut().zip(&cuts.boiling_k) {
            let i = entry(gravity, b);
            *g *= gravity[i][1] * sums[i][1] / sums[i][0];
        }
        cuts.weighed()
    }

    /// Volume of the crude at 60 °F.
    pub fn m3_h(&self) -> f64 {
        let part = |(kg, g): (&f64, &f64)| kg / g;
        self.kg_h.iter().zip(&self.gravity).map(part).sum::<f64>() / WATER_KG_M3
    }

    /// The boiling curve in slices, with the gravity that each would have with a Watson factor of 1.
    fn sliced(
        curve: &[[f64; 2]],
        kg_h: f64,
        width_k: f64,
        last_c: f64,
    ) -> Result<Self, CrudeError> {
        let rising = curve
            .windows(2)
            .all(|w| w[1][0] > w[0][0] && w[1][1] > w[0][1]);
        let whole = curve.len() > 1
            && curve[0] == [0.0, 0.0]
            && (LAST_CUT_C..=LAST_HEAVY_C).contains(&last_c)
            && curve[curve.len() - 1][0] > last_c
            && curve[curve.len() - 1][1] <= 1.0;
        // numbers: solver
        if !(rising && whole && kg_h.is_finite() && kg_h > 0.0 && (2.0..=60.0).contains(&width_k)) {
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
        let gravity = boiling_k.iter().map(|&k| watson_root(k)).collect();
        Ok(Self {
            edges_c,
            kg_kmol: Vec::with_capacity(boiling_k.len()),
            boiling_k,
            gravity,
            kg_h: masses,
            watson: 1.0,
        })
    }

    /// Adds the crude's Watson factor and the molar masses.
    fn weighed(mut self) -> Result<Self, CrudeError> {
        let part = |(kg, &b): (&f64, &f64)| kg / watson_root(b);
        let alike: f64 = self.kg_h.iter().zip(&self.boiling_k).map(part).sum();
        self.watson = self.m3_h() * WATER_KG_M3 / alike;
        for (&b, &g) in self.boiling_k.iter().zip(&self.gravity) {
            within("gravity of a cut", g, GRAVITY_RANGE)?;
            self.kg_kmol.push(if b > LAST_CUT_C + ZERO_K {
                heavy_molar_mass(b, g)
            } else {
                within("molar mass of a cut", molar_mass(b, g), [0.0, HEAVIEST])?
            });
        }
        Ok(self)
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
