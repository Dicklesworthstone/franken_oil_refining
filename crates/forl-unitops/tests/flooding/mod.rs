//! What a tray carries, and the speed at which it floods by a published chart. For RC-33.16 (ten printed flooding figures give no width) and
//! RC-33.64 (three towers that stand are narrower than this law makes them).
//!
//! The laws stand with the tests and not in the crate, because no model uses them: Fair's chart as an equation (Ujile and Iminabo 2014, eqs. 10 to 12),
//! and the surface tension after Macleod, Sugden, Weinaug and Katz. The densities are those of `forl_unitops::crude::cuts`.
#![allow(dead_code)]

use super::plant::plant;
use forl_unitops::crude::cuts::{Cuts, WATER_KG_M3, hot_density};
use forl_unitops::crude::tower::Stage;
use forl_unitops::network::det;

const GAS_J_MOL_K: f64 = 8.314_462_618;
const WATER_KG_KMOL: f64 = 18.015;

/// m/s through a tray's net area at which it floods, at a surface tension of 20 mN/m and before the densities: Fair's chart as an equation (Ujile and
/// Iminabo 2014, eq. 11). Nothing outside the chart.
pub fn capacity(spacing_mm: f64, flow_parameter: f64) -> Option<f64> {
    let of = |name: &str| plant("trays/fair", name);
    let within = |x: f64, name: &str| {
        (of(&format!("smallest_{name}"))..=of(&format!("largest_{name}"))).contains(&x)
    };
    (within(spacing_mm, "spacing") && within(flow_parameter, "flow_parameter")).then(|| {
        of("constant")
            + of("factor")
                * 1e-4
                * det::pow(spacing_mm, of("spacing_power"))
                * det::exp(-of("flow_factor") * det::pow(flow_parameter, of("flow_power")))
    })
}

/// Eq. 10 there, from mass flows and densities.
pub fn flow_parameter(liquid: f64, vapor: f64, liquid_kg_m3: f64, vapor_kg_m3: f64) -> f64 {
    liquid / vapor * (vapor_kg_m3 / liquid_kg_m3).sqrt()
}

/// What eq. 12 there makes of the capacity: the vapor's speed at flood, m/s.
pub fn flood_speed(capacity: f64, mn_m: f64, liquid_kg_m3: f64, vapor_kg_m3: f64) -> f64 {
    let of = |name: &str| plant("trays/fair", name);
    capacity
        * det::pow(mn_m / of("tension"), of("tension_power"))
        * ((liquid_kg_m3 - vapor_kg_m3) / vapor_kg_m3).sqrt()
}

/// Weinaug and Katz, as printed in the Pennsylvania State University's course PNG 520, eq. 18.21.
pub fn parachor(kg_kmol: f64) -> f64 {
    let of = |name: &str| plant("oil/parachor", name);
    -of("constant")
        + of("first") * kg_kmol
        + of("second") * 1e-4 * kg_kmol * kg_kmol
        + of("third") * 1e3 / kg_kmol
}

/// Macleod and Sugden's law for a mixture, mN/m (eq. 18.20 there). The steam's own part is left out.
pub fn tension(cuts: &Cuts, stage: &Stage, liquid_kg_m3: f64, vapor_kg_m3: f64) -> f64 {
    let falls: f64 = stage.liquid.iter().sum();
    let rises = stage.vapor.iter().sum::<f64>() + stage.steam_kg_h;
    let root: f64 = (0..cuts.kg_kmol.len())
        .map(|i| {
            let (liquid, vapor) = (stage.liquid[i] / falls, stage.vapor[i] / rises);
            // mol/cm³ in the liquid less that in the vapor.
            let more = (liquid_kg_m3 * liquid - vapor_kg_m3 * vapor) / 1e3 / cuts.kg_kmol[i];
            parachor(cuts.kg_kmol[i]) * more
        })
        .sum();
    det::powi(root, 4)
}

/// Share of a tray's cross-section that the vapor has. The rest is a downcomer. That of the law's own example.
pub fn net_share() -> f64 {
    let example = |name: &str| plant("trays/ujile-example", name);
    example("net_area") / example("cross_section")
}

/// What leaves a tray.
#[derive(Clone, Copy, Debug)]
pub struct Load {
    /// Vapor with its steam, and all liquid before anything is drawn from it, kg/s.
    pub up: f64,
    pub down: f64,
    pub vapor_kg_m3: f64,
    pub liquid_kg_m3: f64,
    pub mn_m: f64,
}

impl Load {
    pub fn of(cuts: &Cuts, stage: &Stage) -> Self {
        let [falls, rises] = [&stage.liquid, &stage.vapor].map(|kg| kg.iter().sum::<f64>());
        let up = rises + stage.steam_kg_h;
        let of =
            |kg: &[f64], each: &[f64]| -> f64 { kg.iter().zip(each).map(|(m, w)| m / w).sum() };
        let kmol = of(&stage.vapor, &cuts.kg_kmol) + stage.steam_kg_h / WATER_KG_KMOL;
        let vapor_kg_m3 = up / (1e3 * kmol * GAS_J_MOL_K * stage.kelvin / stage.pascal);
        let cold = falls / of(&stage.liquid, &cuts.gravity) * WATER_KG_M3;
        let liquid_kg_m3 = hot_density(stage.kelvin, cold);
        Self {
            up: up / 3_600.0,
            down: falls / 3_600.0,
            vapor_kg_m3,
            liquid_kg_m3,
            mn_m: tension(cuts, stage, liquid_kg_m3, vapor_kg_m3),
        }
    }

    /// Width of the tray, m, that lets this vapor pass at `share` of the speed at which it floods.
    pub fn width(&self, spacing_mm: f64, share: f64, net: f64) -> Option<f64> {
        let (heavy, light) = (self.liquid_kg_m3, self.vapor_kg_m3);
        let flow = flow_parameter(self.down, self.up, heavy, light);
        let flood = flood_speed(capacity(spacing_mm, flow)?, self.mn_m, heavy, light);
        let area = self.up / light / (share * flood * net);
        Some((4.0 * area / std::f64::consts::PI).sqrt())
    }
}
