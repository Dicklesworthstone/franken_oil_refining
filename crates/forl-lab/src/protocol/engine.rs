//! The two numbers that an engine or a combustion chamber says of a diesel fuel: D613 and D6890. They come from the numbers of the parts, and
//! only they feel a cetane improver. The index of D4737 never does.

use super::{Range, card, power};
use crate::error::LabError;
use crate::lab::{Estimate, Inputs, LabModelCard, ProtocolModel, Sample};
use forl_claim::{Additive, MethodStandard, SampleConditioning, TestMethodId};
use forl_qty::det;

const WITHOUT: &str = "without_improver";
const DENSITY: &str = "density_15c_kg_m3";

pub struct EngineNumber {
    card: LabModelCard,
}

impl EngineNumber {
    /// How much 2-ethylhexyl nitrate is in the sample, in per cent of its volume.
    pub const IMPROVER: &str = "improver_vol_pct";

    /// Of the method that `method` names, which is D613 or D6890. A part says its number under the name of what that method reports.
    pub fn new(method: TestMethodId) -> Result<Self, LabError> {
        const INPUTS: &[&str] = &[WITHOUT, DENSITY, EngineNumber::IMPROVER];
        // The densities are those of D4737's range. Nobody told from where to where the equation below holds: 0.3 % is the
        // largest dose that the patent speaks of which prints it.
        const RANGES: [Range; 3] = [
            (WITHOUT, "1", 30.0, 75.0),
            (DENSITY, "kg/m3", 805.0, 895.0),
            (EngineNumber::IMPROVER, "vol%", 0.0, 0.3),
        ];
        let (id, standard) = match method.standard() {
            MethodStandard::AstmD6890 => ("lab-d6890-blending", MethodStandard::AstmD6890),
            _ => ("lab-d613-blending", MethodStandard::AstmD613),
        };
        let card = card(id, standard, method, INPUTS, &RANGES)?;
        Ok(Self { card })
    }
}

/// How far 2-ethylhexyl nitrate raises a cetane number: 0.16 · CN^0.36 · G^0.57 · C^0.032 · ln(1 + 17.5 C), with the API gravity G and the
/// dose C in vol% (Thompson and others, SAE 972901, as US 8,766,022 prints it).
fn raised(number: f64, density_kg_m3: f64, dose: f64) -> f64 {
    if dose <= 0.0 {
        return 0.0;
    }
    const WATER_KG_M3: f64 = 999.016;
    let gravity = 141.5 * WATER_KG_M3 / density_kg_m3 - 131.5;
    let fuel = 0.16 * power(number, 0.36) * power(gravity, 0.57);
    fuel * power(dose, 0.032) * det::ln(1.0 + 17.5 * dose)
}

impl ProtocolModel for EngineNumber {
    fn card(&self) -> &LabModelCard {
        &self.card
    }

    fn read(&self, sample: &Sample<'_>) -> Result<Inputs, LabError> {
        let improved = (sample.conditioning.holds).contains(&Additive::CetaneImprover);
        if !improved && sample.known.contains_key(Self::IMPROVER) {
            return Err(LabError::Model {
                card: self.card.id.as_str().into(),
                what: "a dose of improver in a sample that holds none".into(),
            });
        }
        let dose = match improved {
            true => sample.known(Self::IMPROVER)?,
            false => 0.0,
        };
        let name = self.card.method.standard().reports().as_str();
        Ok([
            (WITHOUT, sample.blended(name, |number| number)?),
            (DENSITY, sample.known(DENSITY)?),
            (Self::IMPROVER, dose),
        ]
        .into())
    }

    fn report(&self, inputs: &Inputs, _: &SampleConditioning) -> Result<Estimate, LabError> {
        let number = inputs[WITHOUT];
        Ok(Estimate {
            value: number + raised(number, inputs[DENSITY], inputs[Self::IMPROVER]),
            on_the_way: Inputs::new(),
            band: None,
        })
    }
}
