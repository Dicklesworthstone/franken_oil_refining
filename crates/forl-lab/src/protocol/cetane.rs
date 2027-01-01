//! The index of D4737, Procedure A: an equation on a fuel's density and on three temperatures of its distillation. It is worked out for
//! the blend's own four numbers, because the method does not say that the indices of the parts may be averaged.

use super::liquids::{Liquids, Stock};
use super::{Range, card};
use crate::error::LabError;
use crate::lab::{Estimate, Inputs, LabModelCard, ProtocolModel, Sample};
use forl_assay::d86::{D86_VOLUME_PERCENT, D86VolumeTemperaturesF};
use forl_claim::{MethodStandard, SampleConditioning, TestMethodId};
use forl_qty::det;

const DENSITY: &str = "density_15c_kg_m3";
const TEN: &str = "recovered_10_c";
const FIFTY: &str = "recovered_50_c";
const NINETY: &str = "recovered_90_c";
const INPUTS: [&str; 4] = [DENSITY, TEN, FIFTY, NINETY];

pub struct CetaneIndex {
    card: LabModelCard,
    /// Without cuts the sample itself has to say the four numbers.
    cuts: Option<Liquids>,
}

impl CetaneIndex {
    /// Of a fuel whose density and distillation (D86) somebody has measured.
    pub fn of_measured(method: TestMethodId) -> Result<Self, LabError> {
        Self::new("lab-d4737a-measured", method, None)
    }

    /// Of a fuel of which only the cuts are known.
    pub fn of_cuts(method: TestMethodId, liquids: Liquids) -> Result<Self, LabError> {
        Self::new("lab-d4737a-cuts", method, Some(liquids))
    }

    fn new(id: &str, method: TestMethodId, cuts: Option<Liquids>) -> Result<Self, LabError> {
        // The range for which the equation is recommended, from the public page of ISO 4264, whose equation has the same range.
        const RANGES: [Range; 4] = [
            (DENSITY, "kg/m3", 805.0, 895.0),
            (TEN, "degC", 171.0, 259.0),
            (FIFTY, "degC", 212.0, 308.0),
            (NINETY, "degC", 251.0, 363.0),
        ];
        let standard = MethodStandard::AstmD4737ProcA;
        let card = card(id, standard, method, &INPUTS, &RANGES)?;
        Ok(Self { card, cuts })
    }
}

/// Density, and the D86 temperatures at 10, 50 and 90 % of a mixture of cuts. Each cut boils evenly from its start to its end.
fn of_cuts(liquids: &Liquids, sample: &Sample<'_>) -> Result<[f64; 4], LabError> {
    let stocks = liquids.of(sample)?;
    let volume: f64 = stocks.iter().map(|stock| stock.cm3).sum();
    let weighs = |stock: &Stock| stock.mol * stock.liquid.g_per_mol;
    let gram: f64 = stocks.iter().map(weighs).sum();
    let boiled = |celsius: f64| -> f64 {
        let part = |stock: &Stock| {
            let [from, to] = stock.liquid.boils_c;
            if celsius < to {
                stock.cm3 * ((celsius - from) / (to - from)).max(0.0)
            } else {
                stock.cm3
            }
        };
        stocks.iter().map(part).sum::<f64>() / volume
    };
    let edges = |end: usize| stocks.iter().map(move |stock| stock.liquid.boils_c[end]);
    let first = edges(0).fold(f64::INFINITY, f64::min);
    let last = edges(1).fold(f64::NEG_INFINITY, f64::max);
    let tbp = D86_VOLUME_PERCENT.map(|percent| {
        let (mut low, mut high) = (first, last);
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            if boiled(middle) < f64::from(percent) / 100.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        1.8 * high + 32.0
    });
    let curve = D86VolumeTemperaturesF::from_tbp(tbp).map_err(|error| LabError::Model {
        card: "lab-d4737a-cuts".into(),
        what: format!("no D86 curve belongs to these cuts: {error:?}"),
    })?;
    let [_, ten, _, fifty, _, ninety, _] = curve.fahrenheit().map(|f| (f - 32.0) / 1.8);
    Ok([gram / volume * 1e3, ten, fifty, ninety])
}

/// The equation (planning/research/R6 and ORC-09): B = exp(−3.5 (D − 0.85)) − 1 with D in g/mL, and each temperature less a constant of its
/// own.
fn index([density, ten, fifty, ninety]: [f64; 4]) -> f64 {
    let (ten, fifty, ninety) = (ten - 215.0, fifty - 260.0, ninety - 310.0);
    let b = det::exp(-3.5 * (density / 1e3 - 0.85)) - 1.0;
    45.2 + 0.0892 * ten
        + (0.131 + 0.901 * b) * fifty
        + (0.0523 - 0.420 * b) * ninety
        + 0.000_49 * (ten * ten - ninety * ninety)
        + 107.0 * b
        + 60.0 * b * b
}

impl ProtocolModel for CetaneIndex {
    fn card(&self) -> &LabModelCard {
        &self.card
    }

    fn read(&self, sample: &Sample<'_>) -> Result<Inputs, LabError> {
        let Some(liquids) = &self.cuts else {
            let said = INPUTS.map(|name| Ok((name, sample.known(name)?)));
            return said.into_iter().collect();
        };
        Ok(INPUTS.into_iter().zip(of_cuts(liquids, sample)?).collect())
    }

    fn report(&self, inputs: &Inputs, _: &SampleConditioning) -> Result<Estimate, LabError> {
        Ok(Estimate {
            value: index(INPUTS.map(|name| inputs[name])),
            on_the_way: Inputs::new(),
            band: None,
        })
    }
}
