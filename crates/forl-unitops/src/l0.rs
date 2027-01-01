//! Bounded L0 reaction-conversion vectors on actual material inventory.
//!
//! Each vector entry is a fraction of the integer extent available from one
//! declared reactant coordinate, not a mass or volume product yield. Admitted
//! reaction columns define the actual chemical change. The native balance
//! owner executes their coupled extents, preserves every unrelated material
//! account, and refuses an unavailable co-reactant without publishing a product.
//! This development slice supplies neither calibrated family yield cards nor
//! model-form, parameter-gap, custody or reaction-heat qualification.

mod card;
mod ratio;

use crate::recovery::quantize_fraction;
use forl_balance::attributed_reaction::{
    AttributedReactionCard, AttributedReactionError, ReactionCoordinate,
};
use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner, ReactionExtent};
use forl_stream::{
    BULK_ELEMENTS, ComponentIx, ComponentLayout, ExactApportioner, InventoryError, MaterialAmount,
    RecipientWeight, StreamInventory,
};
use forl_types::{Digest32, DigestEncoder, Fields, Rung};
use std::collections::BTreeMap;

/// A characterized input to every mode's delta-base law. Bounds are inclusive.
#[derive(Clone, Debug, PartialEq)]
pub struct L0Variable {
    pub name: String,
    pub reference: f64,
    pub bounds: [f64; 2],
}

/// Conversion fraction = base + sum(slope * (input - reference)).
/// Omitted slopes are zero; an unknown input name is never ignored.
#[derive(Clone, Debug, PartialEq)]
pub struct DeltaBaseFraction {
    pub base: f64,
    pub slopes: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct L0Mode {
    pub name: String,
    /// One row per admitted reaction index, including zero-conversion rows.
    pub conversions: BTreeMap<u32, DeltaBaseFraction>,
}

/// The selected coordinate must have a negative coefficient in this reaction.
/// Its available whole amount divided by that coefficient's magnitude sets
/// the maximum extent; other reactants must also exist at execution time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConversionChannel {
    pub reaction: u32,
    pub driver: ReactionCoordinate,
}

/// This slice declares its actual basis rather than claiming a mass/volume
/// yield vector from a reaction conversion fraction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum L0VectorBasis {
    ReactantConversionFraction,
}

/// No fitted parameter-gap or model-form evidence is supplied by this kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum L0Credit {
    DecisionOnly,
}

#[derive(Clone, Debug)]
pub struct L0ConversionCard {
    reactions: AttributedReactionCard,
    variables: BTreeMap<String, L0Variable>,
    modes: BTreeMap<String, L0Mode>,
    channels: Vec<ConversionChannel>,
    hydrogen_to_carbon: BTreeMap<ComponentIx, [f64; 2]>,
    denominator: u64,
}

#[derive(Debug, PartialEq)]
pub enum L0ConversionError {
    InvalidCard,
    NonL0Card,
    LayoutMismatch,
    DuplicateVariable(String),
    DuplicateMode(String),
    UnknownVariable(String),
    InvalidDriver {
        reaction: u32,
        coordinate: ReactionCoordinate,
    },
    MissingHydrogenCarbonBand(ComponentIx),
    InvalidHydrogenCarbonBand(ComponentIx),
    UnknownMode(String),
    MissingInput(String),
    UnexpectedInput(String),
    OutsideDomain {
        variable: String,
        value: f64,
        bounds: [f64; 2],
    },
    InvalidFraction {
        reaction: u32,
        fraction: f64,
    },
    ProductHydrogenCarbon(ComponentIx),
    /// The reactant has run out. What is left of it is less than one reaction takes, and so few whole atoms miss its band by rounding.
    LessThanOneReaction {
        component: ComponentIx,
        carbon_umol: u64,
        needs_umol: u64,
    },
    Overflow,
    Reaction(AttributedReactionError),
    Apportionment(ApportionmentError),
    Inventory(InventoryError),
}

impl L0ConversionError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidCard
            | Self::NonL0Card
            | Self::DuplicateVariable(_)
            | Self::DuplicateMode(_)
            | Self::UnknownVariable(_)
            | Self::InvalidDriver { .. }
            | Self::MissingHydrogenCarbonBand(_)
            | Self::InvalidHydrogenCarbonBand(_) => Some(902),
            Self::UnknownMode(_)
            | Self::MissingInput(_)
            | Self::UnexpectedInput(_)
            | Self::OutsideDomain { .. }
            | Self::InvalidFraction { .. } => Some(106),
            Self::ProductHydrogenCarbon(_) | Self::LessThanOneReaction { .. } => Some(105),
            Self::Overflow | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::Reaction(error) => error.refusal_code(),
            Self::Apportionment(_) => Some(ApportionmentError::CODE),
            Self::LayoutMismatch | Self::Inventory(_) => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reaction(error) => error.subcase(),
            Self::Apportionment(_) => Some(ApportionmentError::SUBCASE),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reaction(error) => error.raised_by(),
            Self::Apportionment(_) => ApportionmentError::RAISED_BY,
            Self::Inventory(_) => "forl-stream",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for L0ConversionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for L0ConversionError {}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelEvaluation {
    pub reaction: u32,
    pub driver: ReactionCoordinate,
    /// Whole µmol molecules or attributed atoms actually available. Signed
    /// molecular carries are included before rounding down to the whole grain.
    pub available_driver_umol: i64,
    pub maximum_extent_umol: i64,
    pub requested_fraction: f64,
    pub reacted_parts: u64,
    pub total_parts: u64,
    pub executed_extent: ReactionExtent,
}

#[derive(Debug)]
pub struct L0ConversionProducts {
    pub effluent: StreamInventory,
    pub extents: Vec<(u32, ReactionExtent)>,
    pub channels: Vec<ChannelEvaluation>,
    pub receipts: Vec<ApportionmentReceipt>,
    pub rung: Rung,
    pub basis: L0VectorBasis,
    pub credit: L0Credit,
    /// Binds the source reaction card, full physical configuration, input
    /// inventory, chosen mode and actual values supplied to the delta-base law.
    pub request_digest: Digest32,
}

/// The value of each line of a mode: `base + sum(slope * (input - reference))`. What was not measured is refused and never extrapolated or clipped (106).
pub fn delta_base(
    variables: &BTreeMap<String, L0Variable>,
    mode: &L0Mode,
    inputs: &BTreeMap<String, f64>,
) -> Result<BTreeMap<u32, f64>, L0ConversionError> {
    use L0ConversionError::*;
    if let Some(name) = inputs.keys().find(|name| !variables.contains_key(*name)) {
        return Err(UnexpectedInput(name.clone()));
    }
    for (name, variable) in variables {
        let value = *inputs.get(name).ok_or_else(|| MissingInput(name.clone()))?;
        if !(variable.bounds[0]..=variable.bounds[1]).contains(&value) {
            return Err(OutsideDomain {
                variable: name.clone(),
                value,
                bounds: variable.bounds,
            });
        }
    }
    let mut lines = BTreeMap::new();
    for (&line, row) in &mode.conversions {
        let mut value = row.base;
        // The order of the names is part of the C1 evaluation contract.
        for (name, &slope) in &row.slopes {
            let variable = variables.get(name);
            let variable = variable.ok_or_else(|| UnknownVariable(name.clone()))?;
            value += slope * (inputs[name] - variable.reference);
        }
        lines.insert(line, value);
    }
    Ok(lines)
}

impl L0ConversionCard {
    pub fn evaluate_mode(
        &self,
        mode: &str,
        inputs: &BTreeMap<String, f64>,
    ) -> Result<BTreeMap<u32, f64>, L0ConversionError> {
        use L0ConversionError::*;
        let mode = self
            .modes
            .get(mode)
            .ok_or_else(|| UnknownMode(mode.to_owned()))?;
        let fractions = delta_base(&self.variables, mode, inputs)?;
        match fractions.iter().find(|row| !(0.0..=1.0).contains(row.1)) {
            Some((&reaction, &fraction)) => Err(InvalidFraction { reaction, fraction }),
            None => Ok(fractions),
        }
    }

    /// Compute all requests from the immutable opening feed, then apply their
    /// coupled reaction once. Competing channels are not evaluated sequentially:
    /// if they overdraw a shared reactant, the balance owner's exact refusal is
    /// returned and no partial effluent is published.
    pub fn run(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        mode: &str,
        inputs: &BTreeMap<String, f64>,
    ) -> Result<L0ConversionProducts, L0ConversionError> {
        use L0ConversionError::*;
        if layout.digest() != self.reactions.layout_digest()
            || feed.layout_digest() != layout.digest()
        {
            return Err(LayoutMismatch);
        }
        let fractions = self.evaluate_mode(mode, inputs)?;
        let mut request = DigestEncoder::new("forl.l0-conversion.request.provisional.v1");
        request.field(self.reactions.digest().as_bytes());
        request.field(self.configuration_digest().as_bytes());
        request.field(feed.digest().as_bytes());
        request.field(mode.as_bytes());
        request.field(&(inputs.len() as u64).to_le_bytes());
        for (name, value) in inputs {
            request.field(name.as_bytes());
            request.field(&value.to_bits().to_le_bytes());
        }
        let request_digest = request.digest();
        let mut extents = Vec::with_capacity(self.channels.len());
        let mut evaluations = Vec::with_capacity(self.channels.len());
        let mut receipts = Vec::with_capacity(self.channels.len());
        for (channel, reaction) in self.channels.iter().zip(self.reactions.reactions()) {
            let available = driver_amount(feed, channel.driver)?;
            let coordinate = self
                .reactions
                .coordinates()
                .binary_search(&channel.driver)
                .expect("admitted driver coordinate");
            let consumed = -i64::from(reaction.coefficients[coordinate]);
            let maximum = available / consumed;
            let fraction = fractions[&channel.reaction];
            let reacted = quantize_fraction(fraction, self.denominator);
            let recipients = [
                RecipientWeight {
                    component: ComponentIx(0),
                    weight: self.denominator - reacted,
                },
                RecipientWeight {
                    component: ComponentIx(1),
                    weight: reacted,
                },
            ];
            let mut column = DigestEncoder::new("forl.l0-conversion.extent.provisional.v1");
            column.field(request_digest.as_bytes());
            column.field(&channel.reaction.to_le_bytes());
            let split = IntegerApportioner
                .apportion(column.digest(), i128::from(maximum), &recipients)
                .map_err(Apportionment)?;
            // The lower-index retained extent wins exact remainder ties.
            let extent = ReactionExtent(i64::try_from(split.amounts[1]).map_err(|_| Overflow)?);
            extents.push((channel.reaction, extent));
            evaluations.push(ChannelEvaluation {
                reaction: channel.reaction,
                driver: channel.driver,
                available_driver_umol: available,
                maximum_extent_umol: maximum,
                requested_fraction: fraction,
                reacted_parts: reacted,
                total_parts: self.denominator,
                executed_extent: extent,
            });
            receipts.push(split.receipt);
        }
        let effluent = self
            .reactions
            .apply_to_stream(layout, feed, &extents)
            .map_err(Reaction)?;
        for (&component, &band) in &self.hydrogen_to_carbon {
            if let Some(MaterialAmount::Attributed { bulk_umol, .. }) =
                effluent.rows().get(&component)
            {
                let (carbon, hydrogen) = (bulk_umol[0] as u64, bulk_umol[1] as u64);
                if (carbon == 0 && hydrogen != 0)
                    || (carbon != 0
                        && (ratio::compare(hydrogen, carbon, band[0]).is_lt()
                            || ratio::compare(hydrogen, carbon, band[1]).is_gt()))
                {
                    let driver = ReactionCoordinate::AttributedElement {
                        component,
                        atomic_number: 6,
                    };
                    let place = self.reactions.coordinates().binary_search(&driver);
                    let channels = self
                        .channels
                        .iter()
                        .zip(self.reactions.reactions())
                        .filter(|(channel, _)| channel.driver == driver);
                    let takes = channels.filter_map(|(_, row)| {
                        Some(u64::from(row.coefficients[place.ok()?].unsigned_abs()))
                    });
                    // The charge decides. What a reaction left over can be as little, and then the oil was wrong.
                    let Some(needs_umol) = takes.min() else {
                        return Err(ProductHydrogenCarbon(component));
                    };
                    let carbon_umol = driver_amount(feed, driver)? as u64;
                    let short = carbon_umol < needs_umol && carbon_umol == carbon;
                    return Err(if short {
                        LessThanOneReaction {
                            component,
                            carbon_umol,
                            needs_umol,
                        }
                    } else {
                        ProductHydrogenCarbon(component)
                    });
                }
            }
        }
        Ok(L0ConversionProducts {
            effluent,
            extents,
            channels: evaluations,
            receipts,
            rung: Rung::L0,
            basis: L0VectorBasis::ReactantConversionFraction,
            credit: L0Credit::DecisionOnly,
            request_digest,
        })
    }
}

fn driver_amount(
    feed: &StreamInventory,
    coordinate: ReactionCoordinate,
) -> Result<i64, L0ConversionError> {
    use L0ConversionError::*;
    match coordinate {
        ReactionCoordinate::Species(component) => match feed.rows().get(&component) {
            None => Ok(0),
            Some(MaterialAmount::Species { umol, carry_nmol }) => {
                let nmol = i128::from(*umol) * 1000 + i128::from(*carry_nmol);
                i64::try_from(nmol / 1000).map_err(|_| Overflow)
            }
            _ => Err(Inventory(InventoryError::ComponentKind(component))),
        },
        ReactionCoordinate::AttributedElement {
            component,
            atomic_number,
        } => match feed.rows().get(&component) {
            None => Ok(0),
            Some(MaterialAmount::Attributed { bulk_umol, .. }) => {
                let column = BULK_ELEMENTS
                    .iter()
                    .position(|&z| z == atomic_number)
                    .expect("admitted attributed coordinate");
                Ok(bulk_umol[column])
            }
            _ => Err(Inventory(InventoryError::ComponentKind(component))),
        },
    }
}
