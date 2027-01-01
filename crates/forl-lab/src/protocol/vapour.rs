//! What D5191 reports of a gasoline.
//!
//! The test fills a fifth of an evacuated chamber with cold sample that took up air, warms it to 37.8 °C and measures the
//! **total** pressure: of the fuel, which has lost some of its light ends to the vapour, and of the air that came out of it. An
//! equation then makes the **dry equivalent** of that. So three pressures belong to one sample, and only the last is the method's.

use super::liquids::{Liquids, Stock};
use super::{Range, card, power};
use crate::error::LabError;
use crate::lab::{Estimate, Inputs, LabModelCard, ProtocolModel, Sample};
use forl_claim::{MethodStandard, SampleConditioning, TestMethodId};
use forl_qty::det;

/// D5191's own equation: dry equivalent = 0.965 · total − 3.78 kPa. In print in EPA's procedure NVFEL 125A (as 0.965 and 0.548 psi)
/// and in Çakmak 2025, equation 1. Federal law (40 CFR 1090.1355) and California have equations of their own, which are other methods.
const DRY: (f64, f64) = (0.965, 3.78);

fn dry_of(total_kpa: f64) -> f64 {
    DRY.0 * total_kpa - DRY.1
}

fn total_of(dry_kpa: f64) -> f64 {
    (dry_kpa + DRY.1) / DRY.0
}

const ATMOSPHERE_KPA: f64 = 101.325;
/// The sample is cooled to 0 °C, and the chamber is read at 100 °F.
const KELVIN: [f64; 2] = [273.15, 310.928];
/// Volumes of vapour over one volume of sample.
const VAPOUR: f64 = 4.0;
const GAS: f64 = 8.314_462_618;

/// How much pressure the dissolved air makes in the chamber, for each kPa of air that the sample stood under at 0 °C. Fitted on the
/// control limits that NVFEL 125A prints for four air-saturated hydrocarbons (n-pentane, iso-octane, 2,2-dimethylbutane and
/// 3-methylpentane), all four of which it meets. The same air for every liquid would miss n-pentane.
const AIR: f64 = 0.0690;

/// D5191 from a sample's equilibrium vapour pressure and its components.
///
/// The equilibrium pressure is the caller's, from a card or from a model of mixtures. The components say how much of it is left when
/// four volumes of vapour have formed, and how high it was in the cold, where the air was taken up. Hydrocarbons only: of acetone the
/// same procedure shows that other liquids hold another amount of air.
pub struct DryVapour {
    card: LabModelCard,
    liquids: Liquids,
}

const LEFT: &str = "left_of_it";
const COLD: &str = "cold_kpa";
const BOILS: &str = "boils_from_c";
const OXYGEN: &str = "oxygen_per_carbon";

impl DryVapour {
    /// The equilibrium vapour pressure at 37.8 °C, before anything has evaporated.
    pub const EQUILIBRIUM: &str = "equilibrium_kpa";

    pub fn new(method: TestMethodId, liquids: Liquids) -> Result<Self, LabError> {
        const INPUTS: &[&str] = &[DryVapour::EQUILIBRIUM, LEFT, COLD, BOILS, OXYGEN];
        const RANGES: [Range; 5] = [
            (DryVapour::EQUILIBRIUM, "kPa", 7.0, 130.0),
            (LEFT, "1", 0.5, 1.0),
            (COLD, "kPa", 0.0, ATMOSPHERE_KPA),
            (BOILS, "degC", 0.0, 120.0),
            (OXYGEN, "1", 0.0, 0.002),
        ];
        let standard = MethodStandard::AstmD5191;
        let id = "lab-d5191-evaporation-air";
        let card = card(id, standard, method, INPUTS, &RANGES)?;
        Ok(Self { card, liquids })
    }

    /// How many mol stay liquid when the vapour has filled its space. Each component gives its own pressure for its share of the
    /// liquid, and what has evaporated of it is missing there. That is one falling equation for one number, so it is halved.
    fn liquid_left(&self, stocks: &[Stock], mol: f64, space: f64) -> Result<f64, LabError> {
        let too_little = |liquid: f64| {
            let share = |stock: &Stock| stock.mol / (liquid + gone(stock, space));
            stocks.iter().map(share).sum::<f64>() > 1.0
        };
        if !too_little(0.0) {
            return Err(LabError::Model {
                card: self.card.id.as_str().into(),
                what: "the whole sample evaporates".into(),
            });
        }
        let (mut low, mut high) = (0.0, mol);
        for _ in 0..80 {
            let middle = 0.5 * (low + high);
            if too_little(middle) {
                low = middle;
            } else {
                high = middle;
            }
        }
        Ok(high)
    }
}

/// How many mol of a pure component the vapour at 37.8 °C takes up in this space (cm³).
fn gone(stock: &Stock, space: f64) -> f64 {
    stock.liquid.kpa[1] * space * 1e-3 / (GAS * KELVIN[1])
}

impl ProtocolModel for DryVapour {
    fn card(&self) -> &LabModelCard {
        &self.card
    }

    fn read(&self, sample: &Sample<'_>) -> Result<Inputs, LabError> {
        let equilibrium = sample.known(Self::EQUILIBRIUM)?;
        let stocks = self.liquids.of(sample)?;
        let mol: f64 = stocks.iter().map(|stock| stock.mol).sum();
        let space: f64 = VAPOUR * stocks.iter().map(|stock| stock.cm3).sum::<f64>();
        // As if nothing disturbed the components. Only ratios of these three are used.
        let at_first = |end: usize| -> f64 {
            let own = |stock: &Stock| stock.liquid.kpa[end] * stock.mol;
            stocks.iter().map(own).sum::<f64>() / mol
        };
        let liquid = self.liquid_left(&stocks, mol, space)?;
        let own = |stock: &Stock| stock.liquid.kpa[1] * stock.mol / (liquid + gone(stock, space));
        let after: f64 = stocks.iter().map(own).sum();
        let cold = equilibrium * at_first(0) / at_first(1);
        // The pressure's logarithm goes with the inverse temperature. Where it reaches one atmosphere, the sample boils.
        let [from, to] = KELVIN.map(f64::recip);
        let way = det::ln(ATMOSPHERE_KPA / cold) / det::ln(equilibrium / cold);
        let boils = (from + way * (to - from)).recip() - KELVIN[0];
        let oxygen = self.liquids.oxygen_per_carbon(sample)?;
        Ok([
            (Self::EQUILIBRIUM, equilibrium),
            (LEFT, after / at_first(1)),
            (COLD, cold),
            (BOILS, boils),
            (OXYGEN, oxygen),
        ]
        .into())
    }

    fn report(&self, inputs: &Inputs, _: &SampleConditioning) -> Result<Estimate, LabError> {
        let fuel = inputs[Self::EQUILIBRIUM] * inputs[LEFT];
        let total = fuel + AIR * (ATMOSPHERE_KPA - inputs[COLD]);
        Ok(Estimate {
            value: dry_of(total),
            on_the_way: [("total_kpa", total)].into(),
            band: None,
        })
    }
}

/// The exponent of the index that blenders use for hydrocarbons (§14.10).
const INDEX: f64 = 1.25;

/// Ethanol in gasoline, as two liquids that do not mix ideally (Wilson's equation with these two constants). Fitted on fourteen
/// blends that were measured by D5191: nine with 9 to 20 % of ethanol (ORNL/TM-2008/117, table 2.2) and five with 56 to 84 %
/// (NREL/SR-540-47819, appendix B). It misses the nine by 0.67 kPa (root mean square) and by 1.33 kPa at most. Blends with light
/// natural gasoline lie far above it at 70 % and more, so the card ends at 15 %, as §14.10 has it.
const WILSON: [f64; 2] = [-2.644, -0.612];
/// Ethanol's own pressure at 37.8 °C (NIST WebBook), and the volume of a mol of it and of a gasoline of 95 g/mol.
const ETHANOL_KPA: f64 = 15.94;
const CM3_PER_MOL: [f64; 2] = [58.4, 127.5];

/// D5191 from what D5191 said of the parts: the hydrocarbons by the 1.25 index, and ethanol by its card.
pub struct VapourIndex {
    card: LabModelCard,
}

const HYDROCARBONS: &str = "hydrocarbons_kpa";
const ETHANOL: &str = "ethanol_vol_pct";

impl VapourIndex {
    /// What a part has to say: the dry equivalent of its hydrocarbons.
    pub const PART: &str = "dvpe_kpa";
    /// What the sample has to say: where it begins to boil.
    pub const BOILS_FROM: &str = BOILS;

    pub fn new(method: TestMethodId) -> Result<Self, LabError> {
        const INPUTS: &[&str] = &[HYDROCARBONS, ETHANOL, BOILS];
        const RANGES: [Range; 3] = [
            (HYDROCARBONS, "kPa", 45.0, 90.0),
            (ETHANOL, "vol%", 0.0, 15.0),
            (BOILS, "degC", 0.0, 60.0),
        ];
        let standard = MethodStandard::AstmD5191;
        let card = card("lab-d5191-index-1.25", standard, method, INPUTS, &RANGES)?;
        Ok(Self { card })
    }
}

/// The pressure of gasoline with this share of its volume ethanol.
fn with_ethanol(gasoline_kpa: f64, volume: f64) -> f64 {
    let [spirit, other] = [volume / CM3_PER_MOL[0], (1.0 - volume) / CM3_PER_MOL[1]];
    let x = spirit / (spirit + other);
    let y = 1.0 - x;
    let [a, b] = WILSON.map(det::exp);
    let (near_spirit, near_other) = (x + a * y, y + b * x);
    let pull = a / near_spirit - b / near_other;
    let of_spirit = det::exp(y * pull) / near_spirit;
    let of_other = det::exp(-x * pull) / near_other;
    x * of_spirit * ETHANOL_KPA + y * of_other * gasoline_kpa
}

impl ProtocolModel for VapourIndex {
    fn card(&self) -> &LabModelCard {
        &self.card
    }

    fn read(&self, sample: &Sample<'_>) -> Result<Inputs, LabError> {
        let index = sample.blended(Self::PART, |kpa| power(kpa, INDEX))?;
        let shares = sample.shares()?;
        let ethanol: f64 = shares
            .iter()
            .map(|(share, part)| share * part.ethanol)
            .sum();
        Ok([
            (HYDROCARBONS, power(index, INDEX.recip())),
            (ETHANOL, 100.0 * ethanol),
            (BOILS, sample.known(BOILS)?),
        ]
        .into())
    }

    fn report(&self, inputs: &Inputs, _: &SampleConditioning) -> Result<Estimate, LabError> {
        let value = with_ethanol(inputs[HYDROCARBONS], inputs[ETHANOL] / 100.0);
        Ok(Estimate {
            value,
            on_the_way: [("total_kpa", total_of(value))].into(),
            band: None,
        })
    }
}
