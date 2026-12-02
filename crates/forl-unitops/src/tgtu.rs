//! Bounded tail-gas hydrogenation and hydrolysis with actual reagent inventories.
//!
//! This provisional BD-117.3 material model converts SO2 and elemental sulfur
//! with supplied H2, and optionally hydrolyses COS and CS2 with supplied water.
//! Conversion targets and their evaluation order are explicit characterization,
//! not an inferred equilibrium or a promise of complete sulfur removal. Water
//! produced by an earlier hydrogenation is available to a later hydrolysis;
//! there is no implicit steam or hydrogen source and no internal recycle solve.
//! Every sulfur atom remains in the effluent. Quench, amine contact, solvent
//! regeneration, sulfur recovery and incineration are separate material ports.

use forl_balance::closure::StreamReactionError;
use forl_balance::{ReactionColumn, ReactionError, ReactionExtent, StoichMatrix};
use forl_stream::{ComponentIx, ComponentLayout, InventoryError, MaterialAmount, StreamInventory};
use forl_types::{Digest32, Encoder, UnitCardRef};
use std::collections::{BTreeMap, BTreeSet};

/// Required chemical roles are bound by species token and elemental formula.
/// An absent optional role excludes that compound from this card's feeds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TgtuSpecies {
    pub hydrogen_sulfide: ComponentIx,
    pub sulfur_dioxide: ComponentIx,
    pub sulfur: ComponentIx,
    pub hydrogen: ComponentIx,
    pub water: ComponentIx,
    pub carbon_dioxide: ComponentIx,
    pub carbonyl_sulfide: Option<ComponentIx>,
    pub carbon_disulfide: Option<ComponentIx>,
}

impl TgtuSpecies {
    fn ordered(self) -> Vec<ComponentIx> {
        let mut roles = vec![
            self.hydrogen_sulfide,
            self.sulfur_dioxide,
            self.sulfur,
            self.hydrogen,
            self.water,
            self.carbon_dioxide,
        ];
        roles.extend(self.carbonyl_sulfide);
        roles.extend(self.carbon_disulfide);
        roles
    }

    fn reactant(self, reaction: TgtuReaction) -> Option<ComponentIx> {
        match reaction {
            TgtuReaction::SulfurDioxideHydrogenation => Some(self.sulfur_dioxide),
            TgtuReaction::SulfurHydrogenation => Some(self.sulfur),
            TgtuReaction::CarbonylSulfideHydrolysis => self.carbonyl_sulfide,
            TgtuReaction::CarbonDisulfideHydrolysis => self.carbon_disulfide,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TgtuReaction {
    /// SO2 + 3 H2 -> H2S + 2 H2O.
    SulfurDioxideHydrogenation,
    /// S + H2 -> H2S, for the explicitly monatomic sulfur slot.
    SulfurHydrogenation,
    /// COS + H2O -> H2S + CO2.
    CarbonylSulfideHydrolysis,
    /// CS2 + 2 H2O -> 2 H2S + CO2.
    CarbonDisulfideHydrolysis,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TgtuReagent {
    Hydrogen,
    Water,
}

impl TgtuReaction {
    /// Stable reaction-column identity, independent of evaluation priority and
    /// of which optional sulfur compounds the card admits.
    pub const fn reaction_index(self) -> u32 {
        match self {
            Self::SulfurDioxideHydrogenation => 0,
            Self::SulfurHydrogenation => 1,
            Self::CarbonylSulfideHydrolysis => 2,
            Self::CarbonDisulfideHydrolysis => 3,
        }
    }

    pub const fn reagent(self) -> TgtuReagent {
        match self {
            Self::SulfurDioxideHydrogenation | Self::SulfurHydrogenation => TgtuReagent::Hydrogen,
            Self::CarbonylSulfideHydrolysis | Self::CarbonDisulfideHydrolysis => TgtuReagent::Water,
        }
    }

    const fn reagent_coefficient(self) -> i128 {
        match self {
            Self::SulfurDioxideHydrogenation => 3,
            Self::SulfurHydrogenation | Self::CarbonylSulfideHydrolysis => 1,
            Self::CarbonDisulfideHydrolysis => 2,
        }
    }
}

/// Each admitted reaction occurs exactly once. Vector order is the physical
/// reagent-allocation priority; a 0/1 target explicitly disables a reaction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TgtuTarget {
    pub reaction: TgtuReaction,
    pub numerator: u32,
    pub denominator: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TgtuDomain {
    pub temperature_k: [f64; 2],
    /// Total actual molecules, including reagents, products, inerts and carries,
    /// admitted over this accounting interval. None declares no capacity limit.
    pub maximum_feed_nmol: Option<u128>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TgtuReactionReport {
    pub reaction: TgtuReaction,
    pub inlet_reactant_nmol: i128,
    /// Rational target applied to the actual reactant stock, floored to nmol
    /// before projection to the whole-micromole reaction grain.
    pub target_reactant_nmol: i128,
    pub requested_extent_umol: i64,
    pub executed_extent_umol: i64,
    pub quantization_residual_nmol: i128,
    /// Actual stock at this reaction's position in the declared priority.
    /// For water this includes production by earlier SO2 hydrogenation.
    pub reagent_available_nmol: i128,
    pub reagent_demand_nmol: i128,
    pub reagent_consumed_nmol: i128,
    pub reagent_shortfall_extent_umol: i64,
    pub residual_reactant_nmol: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TgtuReport {
    pub hydrogen_available_nmol: i128,
    pub hydrogen_demand_nmol: i128,
    pub hydrogen_consumed_nmol: i128,
    pub hydrogen_limited: bool,
    /// Water initially present, distinct from water generated inside the card.
    pub water_available_nmol: i128,
    pub water_generated_nmol: i128,
    pub water_demand_nmol: i128,
    pub water_consumed_nmol: i128,
    pub water_limited: bool,
    pub grain_limited: bool,
    pub inlet_sulfur_nmol: i128,
    pub outlet_hydrogen_sulfide_nmol: i128,
    /// Sulfur atoms remaining as SO2, S, COS or CS2. Exactly
    /// inlet_sulfur_nmol = outlet_hydrogen_sulfide_nmol + residual_sulfur_nmol.
    pub residual_sulfur_nmol: i128,
    /// Entries follow the declared evaluation priority, not reaction index.
    pub reactions: Vec<TgtuReactionReport>,
}

#[derive(Debug)]
pub struct TgtuProducts {
    pub effluent: StreamInventory,
    /// Sorted by stable column identity for independent molecular replay.
    pub extents: Vec<(u32, ReactionExtent)>,
    pub report: TgtuReport,
}

#[derive(Debug, PartialEq)]
pub enum TgtuError {
    InvalidCard,
    WrongSpecies(ComponentIx),
    DuplicateComponent(ComponentIx),
    NonInertComponent(ComponentIx),
    UnexpectedComponent(ComponentIx),
    TraceInventory,
    LayoutMismatch,
    OutsideDomain,
    CapacityExceeded {
        actual_nmol: u128,
        maximum_nmol: u128,
    },
    Overflow,
    Inventory(InventoryError),
    Reaction(ReactionError),
    StreamReaction(StreamReactionError),
}

impl TgtuError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidCard
            | Self::WrongSpecies(_)
            | Self::DuplicateComponent(_)
            | Self::NonInertComponent(_) => Some(902),
            Self::UnexpectedComponent(_) | Self::TraceInventory | Self::OutsideDomain => Some(106),
            Self::CapacityExceeded { .. } => Some(111),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::StreamReaction(StreamReactionError::Inventory(InventoryError::Overflow))
            | Self::Reaction(ReactionError::AmountOutOfRange(_))
            | Self::StreamReaction(StreamReactionError::Reaction(
                ReactionError::AmountOutOfRange(_),
            )) => Some(102),
            Self::Reaction(error) | Self::StreamReaction(StreamReactionError::Reaction(error)) => {
                error.refusal_code()
            }
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reaction(error) | Self::StreamReaction(StreamReactionError::Reaction(error)) => {
                error.subcase()
            }
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reaction(_) | Self::StreamReaction(StreamReactionError::Reaction(_)) => {
                "forl-balance"
            }
            Self::Inventory(_) | Self::StreamReaction(StreamReactionError::Inventory(_)) => {
                "forl-stream"
            }
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for TgtuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for TgtuError {}

#[derive(Clone, Debug)]
pub struct TgtuCard {
    layout: Digest32,
    species: TgtuSpecies,
    /// Explicit sulfur-free spectator species. Their material is unchanged;
    /// this declaration does not qualify their chemical inertness at all states.
    inerts: BTreeSet<ComponentIx>,
    targets: Vec<TgtuTarget>,
    domain: TgtuDomain,
    reactions: StoichMatrix,
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn nmol(feed: &StreamInventory, component: ComponentIx) -> Result<i128, TgtuError> {
    match feed.rows().get(&component) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            Ok(i128::from(*umol) * 1000 + i128::from(*carry_nmol))
        }
        _ => Err(TgtuError::UnexpectedComponent(component)),
    }
}

fn optional_nmol(
    feed: &StreamInventory,
    component: Option<ComponentIx>,
) -> Result<i128, TgtuError> {
    component
        .map(|ix| nmol(feed, ix))
        .transpose()
        .map(|n| n.unwrap_or(0))
}

impl TgtuCard {
    pub fn new(
        card: UnitCardRef,
        layout: &ComponentLayout,
        species: TgtuSpecies,
        inerts: impl IntoIterator<Item = ComponentIx>,
        mut targets: Vec<TgtuTarget>,
        domain: TgtuDomain,
    ) -> Result<Self, TgtuError> {
        use TgtuError::*;
        if !domain
            .temperature_k
            .into_iter()
            .all(|v| v.is_finite() && v > 0.0)
            || domain.temperature_k[0] > domain.temperature_k[1]
        {
            return Err(InvalidCard);
        }
        let mut components = BTreeSet::new();
        let mut roles = vec![
            (species.hydrogen_sulfide, "H2S", &[(1u8, 2u16), (16, 1)][..]),
            (species.sulfur_dioxide, "SO2", &[(8, 2), (16, 1)][..]),
            (species.sulfur, "S", &[(16, 1)][..]),
            (species.hydrogen, "H2", &[(1, 2)][..]),
            (species.water, "H2O", &[(1, 2), (8, 1)][..]),
            (species.carbon_dioxide, "CO2", &[(6, 1), (8, 2)][..]),
        ];
        if let Some(component) = species.carbonyl_sulfide {
            roles.push((component, "COS", &[(6, 1), (8, 1), (16, 1)][..]));
        }
        if let Some(component) = species.carbon_disulfide {
            roles.push((component, "CS2", &[(6, 1), (16, 2)][..]));
        }
        for (component, token, atoms) in roles {
            if !components.insert(component) {
                return Err(DuplicateComponent(component));
            }
            let bound = layout
                .bind_species(component)
                .map_err(|error| Reaction(ReactionError::LayoutBinding(error)))?;
            if bound.species.as_str() != token || bound.atoms.as_ref() != atoms {
                return Err(WrongSpecies(component));
            }
        }
        let mut inert_set = BTreeSet::new();
        for component in inerts {
            if components.contains(&component) || !inert_set.insert(component) {
                return Err(DuplicateComponent(component));
            }
            let bound = layout
                .bind_species(component)
                .map_err(|error| Reaction(ReactionError::LayoutBinding(error)))?;
            if bound
                .atoms
                .iter()
                .any(|&(atomic_number, _)| atomic_number == 16)
            {
                // An unmodeled sulfur compound cannot be hidden in an inert
                // roster and then omitted from the sulfur-recovery report.
                return Err(NonInertComponent(component));
            }
        }
        let mut targeted = BTreeSet::new();
        for target in &mut targets {
            if species.reactant(target.reaction).is_none()
                || !targeted.insert(target.reaction)
                || target.denominator == 0
                || target.numerator > target.denominator
            {
                return Err(InvalidCard);
            }
            let common = gcd(target.numerator, target.denominator);
            target.numerator /= common;
            target.denominator /= common;
        }
        if targeted.len()
            != 2 + usize::from(species.carbonyl_sulfide.is_some())
                + usize::from(species.carbon_disulfide.is_some())
        {
            return Err(InvalidCard);
        }
        let selected: Vec<_> = components.into_iter().collect();
        // Columns are ordered by stable index; optional COS/CS2 never renumber
        // other reactions, and target ordering never changes the admission.
        let mut stoichiometry = vec![
            (
                TgtuReaction::SulfurDioxideHydrogenation,
                vec![
                    (species.sulfur_dioxide, -1),
                    (species.hydrogen, -3),
                    (species.hydrogen_sulfide, 1),
                    (species.water, 2),
                ],
            ),
            (
                TgtuReaction::SulfurHydrogenation,
                vec![
                    (species.sulfur, -1),
                    (species.hydrogen, -1),
                    (species.hydrogen_sulfide, 1),
                ],
            ),
        ];
        if let Some(component) = species.carbonyl_sulfide {
            stoichiometry.push((
                TgtuReaction::CarbonylSulfideHydrolysis,
                vec![
                    (component, -1),
                    (species.water, -1),
                    (species.hydrogen_sulfide, 1),
                    (species.carbon_dioxide, 1),
                ],
            ));
        }
        if let Some(component) = species.carbon_disulfide {
            stoichiometry.push((
                TgtuReaction::CarbonDisulfideHydrolysis,
                vec![
                    (component, -1),
                    (species.water, -2),
                    (species.hydrogen_sulfide, 2),
                    (species.carbon_dioxide, 1),
                ],
            ));
        }
        let columns = stoichiometry
            .into_iter()
            .map(|(reaction, terms)| ReactionColumn {
                index: reaction.reaction_index(),
                coefficients: selected
                    .iter()
                    .map(|component| {
                        terms
                            .iter()
                            .find(|(ix, _)| ix == component)
                            .map_or(0, |(_, coefficient)| *coefficient)
                    })
                    .collect(),
            })
            .collect();
        let reactions =
            StoichMatrix::admit_in_layout(card, layout, &selected, columns).map_err(Reaction)?;
        Ok(Self {
            layout: layout.digest(),
            species,
            inerts: inert_set,
            targets,
            domain,
            reactions,
        })
    }

    pub fn species(&self) -> TgtuSpecies {
        self.species
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }

    pub fn reactions(&self) -> &StoichMatrix {
        &self.reactions
    }

    pub fn configuration_digest(&self) -> Digest32 {
        let mut body = Encoder::new();
        body.field(self.layout.as_bytes());
        body.field(b"ordered-rational-hydrogenation-and-hydrolysis-umol-settlement");
        for component in [
            self.species.hydrogen_sulfide,
            self.species.sulfur_dioxide,
            self.species.sulfur,
            self.species.hydrogen,
            self.species.water,
            self.species.carbon_dioxide,
        ] {
            body.field(&component.0.to_le_bytes());
        }
        for component in [self.species.carbonyl_sulfide, self.species.carbon_disulfide] {
            match component {
                None => body.field(&[0]),
                Some(ix) => {
                    body.field(&[1]);
                    body.field(&ix.0.to_le_bytes());
                }
            }
        }
        body.field(&(self.inerts.len() as u64).to_le_bytes());
        for component in &self.inerts {
            body.field(&component.0.to_le_bytes());
        }
        body.field(&(self.targets.len() as u64).to_le_bytes());
        for target in &self.targets {
            body.field(&target.reaction.reaction_index().to_le_bytes());
            body.field(&target.numerator.to_le_bytes());
            body.field(&target.denominator.to_le_bytes());
        }
        for value in self.domain.temperature_k {
            body.field(&value.to_bits().to_le_bytes());
        }
        match self.domain.maximum_feed_nmol {
            None => body.field(&[0]),
            Some(limit) => {
                body.field(&[1]);
                body.field(&limit.to_le_bytes());
            }
        }
        Digest32::of("forl.tgtu.configuration.provisional.v1", &body.into_bytes())
    }

    pub fn rebind(self, layout: &ComponentLayout, card: UnitCardRef) -> Result<Self, TgtuError> {
        if layout.digest() != self.layout {
            return Err(TgtuError::LayoutMismatch);
        }
        Self::new(
            card,
            layout,
            self.species,
            self.inerts,
            self.targets,
            self.domain,
        )
    }

    pub fn run(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        temperature_k: f64,
    ) -> Result<TgtuProducts, TgtuError> {
        use TgtuError::*;
        if layout.digest() != self.layout || feed.layout_digest() != self.layout {
            return Err(LayoutMismatch);
        }
        if !temperature_k.is_finite()
            || temperature_k < self.domain.temperature_k[0]
            || temperature_k > self.domain.temperature_k[1]
        {
            return Err(OutsideDomain);
        }
        if !feed.traces().is_empty() {
            return Err(TraceInventory);
        }
        let roles = self.species.ordered();
        let mut total_nmol = 0u128;
        for &component in feed.rows().keys() {
            if !roles.contains(&component) && !self.inerts.contains(&component) {
                return Err(UnexpectedComponent(component));
            }
            let amount = u128::try_from(nmol(feed, component)?).map_err(|_| Overflow)?;
            total_nmol = total_nmol.checked_add(amount).ok_or(Overflow)?;
        }
        if let Some(maximum_nmol) = self.domain.maximum_feed_nmol {
            if total_nmol > maximum_nmol {
                return Err(CapacityExceeded {
                    actual_nmol: total_nmol,
                    maximum_nmol,
                });
            }
        }
        let hydrogen_available_nmol = nmol(feed, self.species.hydrogen)?;
        let water_available_nmol = nmol(feed, self.species.water)?;
        let mut hydrogen_remaining = hydrogen_available_nmol;
        let mut water_remaining = water_available_nmol;
        let mut hydrogen_demand_nmol = 0i128;
        let mut water_demand_nmol = 0i128;
        let mut water_generated_nmol = 0i128;
        let mut water_consumed_nmol = 0i128;
        let mut extents = BTreeMap::new();
        let mut reports = Vec::with_capacity(self.targets.len());
        for target in &self.targets {
            let component = self
                .species
                .reactant(target.reaction)
                .expect("validated TGTU reaction target");
            // No admitted reaction produces another targeted sulfur reactant,
            // so these requests always refer to actual incoming inventories.
            let inlet_reactant_nmol = nmol(feed, component)?;
            let target_reactant_nmol = inlet_reactant_nmol
                .checked_mul(i128::from(target.numerator))
                .ok_or(Overflow)?
                / i128::from(target.denominator);
            let requested = target_reactant_nmol / 1000;
            let quantization_residual_nmol = target_reactant_nmol - requested * 1000;
            let reagent_quantum_nmol = target.reaction.reagent_coefficient() * 1000;
            let reagent_demand_nmol = requested
                .checked_mul(reagent_quantum_nmol)
                .ok_or(Overflow)?;
            let reagent_available_nmol = match target.reaction.reagent() {
                TgtuReagent::Hydrogen => hydrogen_remaining,
                TgtuReagent::Water => water_remaining,
            };
            let executed = requested.min(reagent_available_nmol / reagent_quantum_nmol);
            let reagent_consumed_nmol = executed * reagent_quantum_nmol;
            match target.reaction.reagent() {
                TgtuReagent::Hydrogen => {
                    hydrogen_demand_nmol = hydrogen_demand_nmol
                        .checked_add(reagent_demand_nmol)
                        .ok_or(Overflow)?;
                    hydrogen_remaining -= reagent_consumed_nmol;
                }
                TgtuReagent::Water => {
                    water_demand_nmol = water_demand_nmol
                        .checked_add(reagent_demand_nmol)
                        .ok_or(Overflow)?;
                    water_consumed_nmol = water_consumed_nmol
                        .checked_add(reagent_consumed_nmol)
                        .ok_or(Overflow)?;
                    water_remaining -= reagent_consumed_nmol;
                }
            }
            if target.reaction == TgtuReaction::SulfurDioxideHydrogenation {
                water_generated_nmol = executed.checked_mul(2000).ok_or(Overflow)?;
                water_remaining = water_remaining
                    .checked_add(water_generated_nmol)
                    .ok_or(Overflow)?;
            }
            let executed_extent_umol = i64::try_from(executed).map_err(|_| Overflow)?;
            extents.insert(
                target.reaction.reaction_index(),
                ReactionExtent(executed_extent_umol),
            );
            reports.push(TgtuReactionReport {
                reaction: target.reaction,
                inlet_reactant_nmol,
                target_reactant_nmol,
                requested_extent_umol: i64::try_from(requested).map_err(|_| Overflow)?,
                executed_extent_umol,
                quantization_residual_nmol,
                reagent_available_nmol,
                reagent_demand_nmol,
                reagent_consumed_nmol,
                reagent_shortfall_extent_umol: i64::try_from(requested - executed)
                    .map_err(|_| Overflow)?,
                residual_reactant_nmol: inlet_reactant_nmol - executed * 1000,
            });
        }
        let extents: Vec<_> = extents.into_iter().collect();
        let effluent = self
            .reactions
            .apply_to_stream(layout, feed, &extents)
            .map_err(StreamReaction)?;
        let residual_sulfur = |inventory: &StreamInventory| -> Result<i128, TgtuError> {
            Ok(nmol(inventory, self.species.sulfur_dioxide)?
                + nmol(inventory, self.species.sulfur)?
                + optional_nmol(inventory, self.species.carbonyl_sulfide)?
                + 2 * optional_nmol(inventory, self.species.carbon_disulfide)?)
        };
        let report = TgtuReport {
            hydrogen_available_nmol,
            hydrogen_demand_nmol,
            hydrogen_consumed_nmol: hydrogen_available_nmol
                - nmol(&effluent, self.species.hydrogen)?,
            hydrogen_limited: reports.iter().any(|row| {
                row.reaction.reagent() == TgtuReagent::Hydrogen
                    && row.reagent_shortfall_extent_umol > 0
            }),
            water_available_nmol,
            water_generated_nmol,
            water_demand_nmol,
            water_consumed_nmol,
            water_limited: reports.iter().any(|row| {
                row.reaction.reagent() == TgtuReagent::Water
                    && row.reagent_shortfall_extent_umol > 0
            }),
            grain_limited: reports.iter().any(|row| row.quantization_residual_nmol > 0),
            inlet_sulfur_nmol: nmol(feed, self.species.hydrogen_sulfide)? + residual_sulfur(feed)?,
            outlet_hydrogen_sulfide_nmol: nmol(&effluent, self.species.hydrogen_sulfide)?,
            residual_sulfur_nmol: residual_sulfur(&effluent)?,
            reactions: reports,
        };
        Ok(TgtuProducts {
            effluent,
            extents,
            report,
        })
    }
}
