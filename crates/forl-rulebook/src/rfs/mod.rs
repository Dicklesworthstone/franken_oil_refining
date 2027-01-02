//! The renewable fuel obligation of 40 CFR part 80, subpart M (BD-139.2; plan §30.4).
//!
//! Who makes gasoline or motor diesel for use in the United States owes RINs (renewable identification numbers) for each gallon, in four categories that lie
//! within each other: cellulosic biofuel and biomass-based diesel both count as advanced biofuel, and that counts as renewable fuel. So one RIN may serve several
//! categories, and a sum over the four with a price for each pays twice. [`cheapest`] buys the least that serves all four, and carries its own proof.
//! [`RfsAccount`] keeps the RINs of a company and what it owes from one year to the next.
//!
//! Everything is a whole number. A standard is hundredths of a percent, as the rule prints it, so 15.50% is 1,550 RINs for 10,000 gallons.

mod account;
mod cost;
mod incidence;

use crate::day;
use crate::gazette::{
    Figure, FigureUnit, NoRule, PackError, Proposition, RuleEvaluationContext, RulePack, RuleValue,
};
use forl_types::UtcInstant;
use std::collections::{BTreeMap, BTreeSet};

pub use account::{Breach, Code, PARTS, Parts, Refused, Retired, RfsAccount, RinLotId, obligation};
pub use cost::{BARREL, Cheapest, PriceOutsideDomain, Prices, Use, cheapest};
pub use incidence::{Incidence, IncidenceBasis, ProductPrice};

/// The four obligations, in the order of 80.1407(a).
pub const CATEGORIES: [&str; 4] = ["cellulosic", "biomass-based diesel", "advanced", "total"];
/// Distillate with more sulfur than this, ppm by weight, owes nothing if it is designated for another use than transport, as heating oil or for ships at sea: 80.1407(f)(9).
pub const MOTOR_DIESEL_SULFUR_PPM: f64 = 15.0;

/// RINs owed for 10,000 gallons, by category: the percentages of 80.1405(a), table 1, times a hundred.
pub type Standards = [u16; 4];

/// The standards for the gallons of one year, and where they stand in print.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Law {
    pub year: u16,
    pub standards: Standards,
    /// Each publication once, in the order of the categories.
    pub sources: Vec<String>,
}

/// The pack that ships: table 1 to paragraph (a) of 40 CFR 80.1405, for 2025 to 2027.
pub fn pack() -> Result<RulePack, PackError> {
    RulePack::parse(include_str!("../../packs/rfs-2025-2027.json"))
}

/// Hundredths of a percent, if the figure is a share that has no finer places.
fn hundredths(figure: &Figure) -> Option<u16> {
    let FigureUnit::Measured(unit) = &figure.unit else {
        return None;
    };
    let more = 2_u32.checked_sub(figure.decimals)?;
    let whole = figure.digits.checked_mul(10_i64.pow(more))?;
    u16::try_from(whole)
        .ok()
        .filter(|share| unit.as_str() == "pct" && *share <= 10_000)
}

/// What the gallons of `year` owe, as somebody could know it at the moment `known_at`. A category without a standard is refused, and is no zero. A standard is for the
/// whole year, so one that changes within it and does not say for which gallons is refused too.
pub fn law(pack: &RulePack, year: u16, known_at: UtcInstant) -> Result<Law, NoRule> {
    let params = ["cellulosic", "biomass-based-diesel", "advanced", "total"];
    let about = params.map(|param| Proposition::new("RFS", "US", param));
    // The calendar of the packs ends here.
    if !(1_700..=2_200).contains(&year) {
        return Err(NoRule::Missing(about[0].clone()));
    }
    let on = |valid_at| RuleEvaluationContext {
        site: "any".into(),
        legal_entity: "any".into(),
        jurisdictions: BTreeSet::from(["US".into()]),
        facility_dates: BTreeMap::new(),
        product_use: None,
        classes: BTreeMap::new(),
        grants: BTreeSet::new(),
        valid_at,
        known_at,
    };
    let new_year = |year: u16| day(i64::from(year), 1, 1);
    let (first, last) = (on(new_year(year)), on(UtcInstant(new_year(year + 1).0 - 1)));
    let (mut standards, mut sources) = ([0; 4], Vec::new());
    for (what, standard) in about.iter().zip(&mut standards) {
        let edition = pack.edition_at(what, &first)?.edition;
        let end = pack.edition_at(what, &last)?.edition;
        if end.id != edition.id {
            let both = vec![edition.id.clone(), end.id.clone()];
            return Err(NoRule::Conflict(what.clone(), both));
        }
        let share = match &edition.value {
            RuleValue::Figure(figure) => hundredths(figure),
            _ => None,
        };
        *standard = share.ok_or_else(|| NoRule::Missing(what.clone()))?;
        let source = format!("{}, {}", edition.source.document, edition.source.paragraph);
        if !sources.contains(&source) {
            sources.push(source);
        }
    }
    Ok(Law {
        year,
        standards,
        sources,
    })
}
