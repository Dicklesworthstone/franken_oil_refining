//! The protocols of the first slice (§20.13; BD-360): the vapour pressure of D5191, the index of D4737, and the numbers of the two
//! engines, D613 and D6890. Each works out its number and where the sample lies. The rules around it are the laboratory's.

mod cetane;
mod engine;
mod liquids;
mod vapour;

pub use cetane::CetaneIndex;
pub use engine::EngineNumber;
pub use liquids::{Liquid, Liquids};
pub use vapour::{DryVapour, VapourIndex};

use crate::error::LabError;
use crate::lab::LabModelCard;
use forl_claim::{LabModelCardId, MethodStandard, TestMethodId};
use forl_qty::{ValidRange, ValidityBox, det};

/// An input of a card: its name, its unit, and from where to where the card holds.
type Range = (&'static str, &'static str, f64, f64);

/// The card of a model of `standard`. The edition is the caller's to say, and another standard is refused.
fn card(
    id: &str,
    standard: MethodStandard,
    method: TestMethodId,
    inputs: &'static [&'static str],
    ranges: &[Range],
) -> Result<LabModelCard, LabError> {
    if method.standard() != standard {
        return Err(LabError::Model {
            card: id.into(),
            what: format!("it models {}, not {method}", standard.as_str()),
        });
    }
    let range = |&(name, unit, from, to): &Range| ValidRange::new(name, unit, from, to);
    let ranges: Result<Vec<_>, _> = ranges.iter().map(range).collect();
    Ok(LabModelCard {
        id: LabModelCardId::parse(id)?,
        method,
        inputs,
        domain: ranges
            .and_then(ValidityBox::new)
            .map_err(LabError::OutsideCard)?,
    })
}

fn power(base: f64, exponent: f64) -> f64 {
    det::exp(exponent * det::ln(base))
}
