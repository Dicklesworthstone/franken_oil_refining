//! Supplied L1 reformer response surfaces with exact P/N/A chemistry.
//!
//! The surfaces specify conversion fractions on an actual carbon-basis feed
//! index. Hydrogen and coke are products of admitted reaction extents, never
//! independent closure adjustments. Catalyst deactivation raises the required
//! temperature while the control law holds the requested conversions; reaching
//! the coke, activity or temperature limit refuses the complete interval.
//! This partial BD-115 implementation supplies no refinery calibration, FOPDT
//! state, regeneration or qualified truth-rung admission. Published kinetics in
//! adiabatic beds, compared with two plants, are a separate model: [`train`].

mod card;
pub mod severity;
mod surface;
pub mod train;

use crate::recovery::quantize_fraction;
use forl_balance::attributed_reaction::{
    AttributedReactionCard, AttributedReactionError, ReactionCoordinate,
};
use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner, ReactionExtent};
use forl_qty::det;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentLayout, ElementQualityReport, ElementQualitySpec,
    ExactApportioner, InventoryError, MaterialAmount, QualityError, RecipientWeight,
    StreamInventory, TraceAccount,
};
use forl_types::{Digest32, Encoder, Rung};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PnaClass {
    Paraffin,
    Naphthene,
    Aromatic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trend {
    Increasing,
    Decreasing,
    Constant,
}

/// Strictly increasing finite axes. The feed axis uses fractions, not percent:
/// (naphthene carbon + 2 * aromatic carbon) / total P/N/A carbon.
#[derive(Clone, Debug, PartialEq)]
pub struct ReformerGrid {
    pub ron: Vec<f64>,
    pub n_plus_2a: Vec<f64>,
}

/// RON-major values: `ron_index * feed_axis_length + feed_index`.
/// Trends are non-strict, except Constant which requires equal adjacent values.
/// Bilinear interpolation remains inside the admitted cell and its bounds.
#[derive(Clone, Debug, PartialEq)]
pub struct MonotoneSurface {
    pub values: Vec<f64>,
    pub ron_trend: Trend,
    pub feed_trend: Trend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReactionKind {
    NaphtheneDehydrogenation,
    ParaffinDehydrocyclization,
    Hydrocracking,
    CokeLaydown,
}

/// The driver is the actual attributed carbon of one declared P/N/A component.
/// Its negative stoichiometric coefficient sets the maximum whole-µmol extent.
#[derive(Clone, Debug, PartialEq)]
pub struct ReformerChannel {
    pub reaction: u32,
    pub driver: ComponentIx,
    pub kind: ReactionKind,
    pub fraction: MonotoneSurface,
}

/// Exact rational H/C endpoints, each stored as [numerator, denominator].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HydrogenCarbonBand {
    pub component: ComponentIx,
    pub minimum: [u64; 2],
    pub maximum: [u64; 2],
}

/// A supplied constant-severity compensation law. The fixed clean support mass
/// is an activity normalization, not new material entering the process.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CatalystLaw {
    pub clean_catalyst_mass_fg: u128,
    pub fresh_activity: f64,
    pub deactivation_per_coke_mass_ratio: f64,
    pub minimum_activity: f64,
    pub maximum_coke_mass_fg: u128,
    pub wait_activity_coefficient_k: f64,
    pub maximum_wait_k: f64,
}

#[derive(Clone, Debug)]
pub struct ReformerConfig {
    pub hydrogen: ComponentIx,
    pub coke: ComponentIx,
    pub feed_classes: BTreeMap<ComponentIx, PnaClass>,
    pub grid: ReformerGrid,
    pub channels: Vec<ReformerChannel>,
    pub base_wait_k: MonotoneSurface,
    pub catalyst: CatalystLaw,
    pub hydrogen_to_carbon: Vec<HydrogenCarbonBand>,
    /// Evaluated on the actual naphtha before adding recycle. A sulfur limit
    /// no looser than 0.5 ppm is required; exactly 0.5 ppm also lies outside the
    /// reformer's strict feed domain. Other supplied limits are honored too.
    pub feed_quality: ElementQualitySpec,
    pub denominator: u64,
}

#[derive(Clone, Debug)]
pub struct ReformerCard {
    reactions: AttributedReactionCard,
    weights: Digest32,
    config: ReformerConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalystStage {
    Opening,
    Closing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndOfRunReason {
    CokeMass,
    Activity,
    Temperature,
}

#[derive(Debug, PartialEq)]
pub enum ReformerError {
    InvalidCard(&'static str),
    NonL1ReformerCard,
    LayoutMismatch,
    WeightsMismatch,
    OutsideDomain {
        variable: &'static str,
        value: f64,
        bounds: [f64; 2],
    },
    EmptyHydrocarbonFeed,
    UncharacterizedFeed(ComponentIx),
    InvalidRecycle,
    InvalidCokeInventory,
    FeedQuality(ElementQualityReport),
    ProductHydrogenCarbon(ComponentIx),
    EndOfRun {
        stage: CatalystStage,
        reason: EndOfRunReason,
    },
    Reaction(AttributedReactionError),
    Apportionment(ApportionmentError),
    Inventory(InventoryError),
    Quality(QualityError),
    Overflow,
}

impl ReformerError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidCard(_) | Self::NonL1ReformerCard => Some(902),
            Self::OutsideDomain { .. }
            | Self::EmptyHydrocarbonFeed
            | Self::UncharacterizedFeed(_)
            | Self::InvalidRecycle
            | Self::InvalidCokeInventory
            | Self::FeedQuality(_) => Some(106),
            Self::ProductHydrogenCarbon(_) => Some(105),
            Self::EndOfRun { .. } => Some(110),
            Self::Reaction(error) => error.refusal_code(),
            Self::Apportionment(_) => Some(ApportionmentError::CODE),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Quality(QualityError::ArithmeticOverflow)
            | Self::Quality(QualityError::Inventory(InventoryError::Overflow)) => Some(102),
            _ => None,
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
            Self::Inventory(_) | Self::Quality(_) => "forl-stream",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for ReformerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ReformerError {}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelEvaluation {
    pub reaction: u32,
    pub driver: ComponentIx,
    pub kind: ReactionKind,
    pub available_carbon_umol: i64,
    pub maximum_extent_umol: i64,
    pub requested_fraction: f64,
    pub reacted_parts: u64,
    pub total_parts: u64,
    pub executed_extent: ReactionExtent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReformerQualification {
    SuppliedUnqualified,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReformerReport {
    pub ron_target: f64,
    pub feed_index: f64,
    pub feed_carbon_umol: i128,
    pub naphthene_carbon_umol: i128,
    pub aromatic_feed_carbon_umol: i128,
    pub feed_mass_fg: u128,
    pub opening_activity: f64,
    pub closing_activity: f64,
    pub opening_wait_k: f64,
    pub closing_wait_k: f64,
    pub opening_coke_mass_fg: u128,
    pub closing_coke_mass_fg: u128,
    pub coke_added_mass_fg: u128,
    /// Signed actual net production, excluding recycle H2. No gas-volume or
    /// standard-barrel yield is inferred from these integer reaction extents.
    pub net_hydrogen_umol: i128,
    pub reformate_carbon_umol: i128,
    pub aromatic_product_carbon_umol: i128,
    pub channels: Vec<ChannelEvaluation>,
    pub feed_quality: ElementQualityReport,
}

#[derive(Debug)]
pub struct ReformerProducts {
    pub effluent: StreamInventory,
    pub closing_coke: StreamInventory,
    pub extents: Vec<(u32, ReactionExtent)>,
    pub receipts: Vec<ApportionmentReceipt>,
    pub report: ReformerReport,
    pub request_digest: Digest32,
    pub rung: Rung,
    pub qualification: ReformerQualification,
}

impl ReformerCard {
    /// Pure evaluation of already integrated interval inventories. All channel
    /// requests use the same actual naphtha, then execute as one native Nξ.
    /// A shortage or end-of-run condition leaves every supplied stock unchanged.
    pub fn run(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        naphtha: &StreamInventory,
        recycle: &StreamInventory,
        opening_coke: &StreamInventory,
        ron_target: f64,
    ) -> Result<ReformerProducts, ReformerError> {
        use ReformerError::*;
        if layout.digest() != self.reactions.layout_digest()
            || [naphtha, recycle, opening_coke]
                .iter()
                .any(|stream| stream.layout_digest() != layout.digest())
        {
            return Err(LayoutMismatch);
        }
        if weights.digest() != self.weights {
            return Err(WeightsMismatch);
        }
        self.validate_inputs(naphtha, recycle, opening_coke)?;
        let (feed_carbon, naphthene_carbon, aromatic_carbon) = self.carbon(naphtha)?;
        if feed_carbon == 0 {
            return Err(EmptyHydrocarbonFeed);
        }
        let index_numerator = naphthene_carbon
            .checked_add(aromatic_carbon.checked_mul(2).ok_or(Overflow)?)
            .ok_or(Overflow)?;
        let feed_index = index_numerator as f64 / feed_carbon as f64;
        let location = self.config.grid.location(ron_target, feed_index)?;
        let feed_quality = self
            .config
            .feed_quality
            .evaluate(layout, weights, naphtha)
            .map_err(Quality)?;
        let sulfur = feed_quality
            .checks()
            .iter()
            .find(|check| check.element == 16)
            .expect("admitted sulfur limit");
        let sulfur_scaled = sulfur
            .element_mass_fg
            .checked_mul(2_000_000)
            .ok_or(Overflow)?;
        if !feed_quality.passed() || sulfur_scaled >= feed_quality.total_mass_fg() {
            return Err(FeedQuality(feed_quality));
        }
        self.check_bands(naphtha)?;
        self.check_bands(opening_coke)?;
        let opening_mass = mass_fg(layout, weights, opening_coke)?;
        let base_wait = self
            .config
            .base_wait_k
            .evaluate(&self.config.grid, location);
        let (opening_activity, opening_wait) =
            self.catalyst_state(opening_mass, base_wait, CatalystStage::Opening)?;

        let mut request = Encoder::new();
        request.field(self.reactions.digest().as_bytes());
        request.field(self.configuration_digest().as_bytes());
        for inventory in [naphtha, recycle, opening_coke] {
            request.field(inventory.digest().as_bytes());
        }
        request.field(&ron_target.to_bits().to_le_bytes());
        let request_digest = Digest32::of(
            "forl.reformer.request.provisional.v1",
            &request.into_bytes(),
        );
        let mut extents = Vec::with_capacity(self.config.channels.len());
        let mut evaluations = Vec::with_capacity(self.config.channels.len());
        let mut receipts = Vec::with_capacity(self.config.channels.len());
        let mut net_hydrogen = 0i128;
        let hydrogen_coordinate = self
            .reactions
            .coordinates()
            .binary_search(&ReactionCoordinate::Species(self.config.hydrogen))
            .expect("admitted hydrogen coordinate");
        for (channel, reaction) in self.config.channels.iter().zip(self.reactions.reactions()) {
            let available = match naphtha.rows().get(&channel.driver) {
                Some(MaterialAmount::Attributed { bulk_umol, .. }) => bulk_umol[0],
                None => 0,
                _ => return Err(UncharacterizedFeed(channel.driver)),
            };
            let driver_coordinate = self
                .reactions
                .coordinates()
                .binary_search(&ReactionCoordinate::AttributedElement {
                    component: channel.driver,
                    atomic_number: 6,
                })
                .expect("admitted carbon driver");
            let consumed = -i64::from(reaction.coefficients[driver_coordinate]);
            let maximum = available / consumed;
            let fraction = channel.fraction.evaluate(&self.config.grid, location);
            let reacted = quantize_fraction(fraction, self.config.denominator);
            let recipients = [
                RecipientWeight {
                    component: ComponentIx(0),
                    weight: self.config.denominator - reacted,
                },
                RecipientWeight {
                    component: ComponentIx(1),
                    weight: reacted,
                },
            ];
            let mut column = Encoder::new();
            column.field(request_digest.as_bytes());
            column.field(&channel.reaction.to_le_bytes());
            let split = IntegerApportioner
                .apportion(
                    Digest32::of("forl.reformer.extent.provisional.v1", &column.into_bytes()),
                    i128::from(maximum),
                    &recipients,
                )
                .map_err(Apportionment)?;
            let extent = ReactionExtent(i64::try_from(split.amounts[1]).map_err(|_| Overflow)?);
            net_hydrogen = net_hydrogen
                .checked_add(
                    i128::from(reaction.coefficients[hydrogen_coordinate]) * i128::from(extent.0),
                )
                .ok_or(Overflow)?;
            extents.push((channel.reaction, extent));
            evaluations.push(ChannelEvaluation {
                reaction: channel.reaction,
                driver: channel.driver,
                kind: channel.kind,
                available_carbon_umol: available,
                maximum_extent_umol: maximum,
                requested_fraction: fraction,
                reacted_parts: reacted,
                total_parts: self.config.denominator,
                executed_extent: extent,
            });
            receipts.push(split.receipt);
        }
        let mixed = StreamInventory::mix(
            layout,
            &[naphtha.clone(), recycle.clone(), opening_coke.clone()],
        )
        .map_err(Inventory)?;
        let reacted = self
            .reactions
            .apply_to_stream(layout, &mixed, &extents)
            .map_err(Reaction)?;
        self.check_bands(&reacted)?;
        // Whole component routing only. The reaction owner has already chosen
        // every integer quantity; this introduces no allocation or residual sink.
        let closing_coke = StreamInventory::new(
            layout,
            reacted
                .rows()
                .iter()
                .filter(|(component, _)| **component == self.config.coke)
                .map(|(&component, &amount)| (component, amount)),
            [],
        )
        .map_err(Inventory)?;
        let effluent = StreamInventory::new(
            layout,
            reacted
                .rows()
                .iter()
                .filter(|(component, _)| **component != self.config.coke)
                .map(|(&component, &amount)| (component, amount)),
            reacted
                .traces()
                .iter()
                .map(|(&account, &amount)| (account, amount)),
        )
        .map_err(Inventory)?;
        let closing_mass = mass_fg(layout, weights, &closing_coke)?;
        let added_mass = closing_mass.checked_sub(opening_mass).ok_or(Overflow)?;
        let (closing_activity, closing_wait) =
            self.catalyst_state(closing_mass, base_wait, CatalystStage::Closing)?;
        let (reformate_carbon, _, aromatic_product_carbon) = self.carbon(&effluent)?;
        let report = ReformerReport {
            ron_target,
            feed_index,
            feed_carbon_umol: feed_carbon,
            naphthene_carbon_umol: naphthene_carbon,
            aromatic_feed_carbon_umol: aromatic_carbon,
            feed_mass_fg: feed_quality.total_mass_fg(),
            opening_activity,
            closing_activity,
            opening_wait_k: opening_wait,
            closing_wait_k: closing_wait,
            opening_coke_mass_fg: opening_mass,
            closing_coke_mass_fg: closing_mass,
            coke_added_mass_fg: added_mass,
            net_hydrogen_umol: net_hydrogen,
            reformate_carbon_umol: reformate_carbon,
            aromatic_product_carbon_umol: aromatic_product_carbon,
            channels: evaluations,
            feed_quality,
        };
        Ok(ReformerProducts {
            effluent,
            closing_coke,
            extents,
            receipts,
            report,
            request_digest,
            rung: Rung::L1,
            qualification: ReformerQualification::SuppliedUnqualified,
        })
    }

    fn validate_inputs(
        &self,
        naphtha: &StreamInventory,
        recycle: &StreamInventory,
        coke: &StreamInventory,
    ) -> Result<(), ReformerError> {
        use ReformerError::*;
        for (&component, amount) in naphtha.rows() {
            if !matches!(amount, MaterialAmount::Attributed { .. })
                || !self.config.feed_classes.contains_key(&component)
            {
                return Err(UncharacterizedFeed(component));
            }
        }
        for account in naphtha.traces().keys() {
            if let TraceAccount::OrganicChlorine(component) = account
                && !self.config.feed_classes.contains_key(component)
            {
                return Err(UncharacterizedFeed(*component));
            }
        }
        if recycle
            .rows()
            .values()
            .any(|amount| matches!(amount, MaterialAmount::Attributed { .. }))
            || recycle
                .traces()
                .keys()
                .any(|account| matches!(account, TraceAccount::OrganicChlorine(_)))
        {
            return Err(InvalidRecycle);
        }
        if !coke.traces().is_empty()
            || coke.rows().iter().any(|(&component, amount)| {
                component != self.config.coke
                    || !matches!(amount,
                MaterialAmount::Attributed { bulk_umol, ash_ug: 0 }
                    if bulk_umol[2..].iter().all(|amount| *amount == 0))
            })
        {
            return Err(InvalidCokeInventory);
        }
        Ok(())
    }

    fn carbon(&self, inventory: &StreamInventory) -> Result<(i128, i128, i128), ReformerError> {
        let (mut total, mut naphthene, mut aromatic) = (0i128, 0i128, 0i128);
        for (&component, &role) in &self.config.feed_classes {
            if let Some(MaterialAmount::Attributed { bulk_umol, .. }) =
                inventory.rows().get(&component)
            {
                let carbon = i128::from(bulk_umol[0]);
                total = total.checked_add(carbon).ok_or(ReformerError::Overflow)?;
                if role == PnaClass::Naphthene {
                    naphthene = naphthene
                        .checked_add(carbon)
                        .ok_or(ReformerError::Overflow)?;
                } else if role == PnaClass::Aromatic {
                    aromatic = aromatic
                        .checked_add(carbon)
                        .ok_or(ReformerError::Overflow)?;
                }
            }
        }
        Ok((total, naphthene, aromatic))
    }

    fn catalyst_state(
        &self,
        coke_mass: u128,
        base_wait: f64,
        stage: CatalystStage,
    ) -> Result<(f64, f64), ReformerError> {
        let law = self.config.catalyst;
        if coke_mass > law.maximum_coke_mass_fg {
            return Err(ReformerError::EndOfRun {
                stage,
                reason: EndOfRunReason::CokeMass,
            });
        }
        let activity = law.fresh_activity
            * det::exp(
                -law.deactivation_per_coke_mass_ratio
                    * (coke_mass as f64 / law.clean_catalyst_mass_fg as f64),
            );
        if !activity.is_finite() || activity < law.minimum_activity {
            return Err(ReformerError::EndOfRun {
                stage,
                reason: EndOfRunReason::Activity,
            });
        }
        let wait = base_wait - law.wait_activity_coefficient_k * det::ln(activity);
        if !wait.is_finite() || wait > law.maximum_wait_k {
            return Err(ReformerError::EndOfRun {
                stage,
                reason: EndOfRunReason::Temperature,
            });
        }
        Ok((activity, wait))
    }

    fn check_bands(&self, inventory: &StreamInventory) -> Result<(), ReformerError> {
        for band in &self.config.hydrogen_to_carbon {
            if let Some(MaterialAmount::Attributed { bulk_umol, .. }) =
                inventory.rows().get(&band.component)
            {
                let carbon = bulk_umol[0] as u128;
                let hydrogen = bulk_umol[1] as u128;
                if (carbon == 0 && hydrogen != 0)
                    || hydrogen * u128::from(band.minimum[1]) < carbon * u128::from(band.minimum[0])
                    || hydrogen * u128::from(band.maximum[1]) > carbon * u128::from(band.maximum[0])
                {
                    return Err(ReformerError::ProductHydrogenCarbon(band.component));
                }
            }
        }
        Ok(())
    }
}

fn mass_fg(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    inventory: &StreamInventory,
) -> Result<u128, ReformerError> {
    let elements = inventory
        .elements(layout)
        .map_err(ReformerError::Inventory)?;
    u128::try_from(
        weights
            .mass_fg(&elements)
            .map_err(ReformerError::Inventory)?,
    )
    .map_err(|_| ReformerError::Overflow)
}
