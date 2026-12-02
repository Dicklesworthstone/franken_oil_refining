//! Bounded oxidation for a sulfur furnace or tail-gas incinerator.
//!
//! This provisional BD-117.3 model consumes real inlet oxygen. Card targets
//! declare both conversion fractions and fuel priority; there is no inferred
//! air, complete-combustion promise, fuel supply or emissions sink. Integer
//! reaction extents preserve every signed nanomole carry. Oxygen shortage,
//! reaction-grain residuals and low-temperature ammonia slip are separate
//! physical consequences. Heat belongs to the network's total-enthalpy ports.

use forl_balance::closure::StreamReactionError;
use forl_balance::{ReactionColumn, ReactionError, ReactionExtent, StoichMatrix};
use forl_stream::{ComponentIx, ComponentLayout, InventoryError, MaterialAmount, StreamInventory};
use forl_types::{Digest32, Encoder, UnitCardRef};
use std::collections::BTreeSet;

/// Required species roles are bound by both token and elemental formula.
/// An absent optional ammonia role means ammonia-bearing feeds are outside
/// this card's roster, rather than silently passing an unknown combustible.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OxidationSpecies {
    pub hydrogen_sulfide: ComponentIx,
    pub sulfur_dioxide: ComponentIx,
    pub sulfur: ComponentIx,
    pub oxygen: ComponentIx,
    pub water: ComponentIx,
    pub hydrogen: ComponentIx,
    pub carbon_monoxide: ComponentIx,
    pub carbon_dioxide: ComponentIx,
    pub methane: ComponentIx,
    pub nitrogen: ComponentIx,
    pub ammonia: Option<ComponentIx>,
}

impl OxidationSpecies {
    fn ordered(self) -> Vec<ComponentIx> {
        let mut roles = vec![
            self.hydrogen_sulfide,
            self.sulfur_dioxide,
            self.sulfur,
            self.oxygen,
            self.water,
            self.hydrogen,
            self.carbon_monoxide,
            self.carbon_dioxide,
            self.methane,
            self.nitrogen,
        ];
        roles.extend(self.ammonia);
        roles
    }

    fn fuel(self, fuel: OxidationFuel) -> Option<ComponentIx> {
        Some(match fuel {
            OxidationFuel::HydrogenSulfide => self.hydrogen_sulfide,
            OxidationFuel::Sulfur => self.sulfur,
            OxidationFuel::Hydrogen => self.hydrogen,
            OxidationFuel::CarbonMonoxide => self.carbon_monoxide,
            OxidationFuel::Methane => self.methane,
            OxidationFuel::Ammonia => return self.ammonia,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum OxidationFuel {
    HydrogenSulfide,
    Sulfur,
    Hydrogen,
    CarbonMonoxide,
    Methane,
    Ammonia,
}

impl OxidationFuel {
    /// Stable admitted column identifier, independent of allocation priority.
    pub const fn reaction_index(self) -> u32 {
        match self {
            Self::HydrogenSulfide => 0,
            Self::Sulfur => 1,
            Self::Hydrogen => 2,
            Self::CarbonMonoxide => 3,
            Self::Methane => 4,
            Self::Ammonia => 5,
        }
    }

    /// Molecules of fuel and oxygen consumed per integer extent.
    const fn demand(self) -> (i128, i128) {
        match self {
            Self::HydrogenSulfide => (2, 3),
            Self::Sulfur => (1, 1),
            Self::Hydrogen | Self::CarbonMonoxide => (2, 1),
            Self::Methane => (1, 2),
            Self::Ammonia => (4, 3),
        }
    }
}

/// The vector order is the explicit oxygen-allocation priority. Every bound
/// fuel must occur exactly once. A 0/1 target explicitly disables its reaction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OxidationTarget {
    pub fuel: OxidationFuel,
    pub numerator: u32,
    pub denominator: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OxidationDomain {
    pub temperature_k: [f64; 2],
    /// Below this positive finite card threshold, NH3 is retained and the
    /// report flags the consequence even when its amount is below one extent.
    pub ammonia_destruction_temperature_k: f64,
    /// Actual total molecules, including air, products, inerts and carries,
    /// admitted in this accounting interval. None declares no rate limit.
    pub maximum_feed_nmol: Option<u128>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OxidationFuelReport {
    pub fuel: OxidationFuel,
    pub inlet_fuel_nmol: i128,
    /// The declared rational conversion applied to actual fuel nanomoles,
    /// rounded down to a whole nanomole before the reaction-grain projection.
    pub target_fuel_nmol: i128,
    pub requested_extent_umol: i64,
    pub executed_extent_umol: i64,
    /// Target fuel minus fuel represented by requested whole extents.
    pub quantization_residual_nmol: i128,
    pub temperature_withheld_extent_umol: i64,
    /// Eligible requested extents withheld solely by oxygen availability.
    pub oxygen_shortfall_extent_umol: i64,
    pub residual_fuel_nmol: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OxidationReport {
    pub oxygen_available_nmol: i128,
    /// Oxygen for quantized targets that are eligible at this temperature.
    /// Low-temperature NH3 targets are excluded, so they do not create an
    /// apparent oxygen shortfall for a reaction that cannot occur.
    pub oxygen_demand_nmol: i128,
    pub oxygen_consumed_nmol: i128,
    pub oxygen_limited: bool,
    pub grain_limited: bool,
    pub ammonia_temperature_limited: bool,
    pub inlet_sulfur_nmol: i128,
    pub outlet_sulfur_dioxide_nmol: i128,
    /// Actual remaining H2S plus elemental sulfur. Exactly
    /// inlet_sulfur_nmol = outlet_sulfur_dioxide_nmol + residual_sulfur_nmol.
    /// This includes unrequested conversion, oxygen shortage and fine grain.
    pub residual_sulfur_nmol: i128,
    /// Reports follow the declared allocation priority.
    pub fuels: Vec<OxidationFuelReport>,
}

#[derive(Debug)]
pub struct OxidationProducts {
    pub effluent: StreamInventory,
    pub extents: Vec<(u32, ReactionExtent)>,
    pub report: OxidationReport,
}

#[derive(Debug, PartialEq)]
pub enum OxidationError {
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

impl OxidationError {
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

impl std::fmt::Display for OxidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for OxidationError {}

#[derive(Clone, Debug)]
pub struct OxidationCard {
    layout: Digest32,
    species: OxidationSpecies,
    inerts: BTreeSet<ComponentIx>,
    targets: Vec<OxidationTarget>,
    domain: OxidationDomain,
    reactions: StoichMatrix,
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn nmol(feed: &StreamInventory, component: ComponentIx) -> Result<i128, OxidationError> {
    match feed.rows().get(&component) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            Ok(i128::from(*umol) * 1000 + i128::from(*carry_nmol))
        }
        _ => Err(OxidationError::UnexpectedComponent(component)),
    }
}

impl OxidationCard {
    pub fn new(
        card: UnitCardRef,
        layout: &ComponentLayout,
        species: OxidationSpecies,
        inerts: impl IntoIterator<Item = ComponentIx>,
        mut targets: Vec<OxidationTarget>,
        domain: OxidationDomain,
    ) -> Result<Self, OxidationError> {
        use OxidationError::*;
        if !domain
            .temperature_k
            .into_iter()
            .all(|v| v.is_finite() && v > 0.0)
            || domain.temperature_k[0] > domain.temperature_k[1]
            || !domain.ammonia_destruction_temperature_k.is_finite()
            || domain.ammonia_destruction_temperature_k <= 0.0
        {
            return Err(InvalidCard);
        }
        let mut components = BTreeSet::new();
        let mut roles = vec![
            (species.hydrogen_sulfide, "H2S", &[(1u8, 2u16), (16, 1)][..]),
            (species.sulfur_dioxide, "SO2", &[(8, 2), (16, 1)][..]),
            (species.sulfur, "S", &[(16, 1)][..]),
            (species.oxygen, "O2", &[(8, 2)][..]),
            (species.water, "H2O", &[(1, 2), (8, 1)][..]),
            (species.hydrogen, "H2", &[(1, 2)][..]),
            (species.carbon_monoxide, "CO", &[(6, 1), (8, 1)][..]),
            (species.carbon_dioxide, "CO2", &[(6, 1), (8, 2)][..]),
            (species.methane, "CH4", &[(1, 4), (6, 1)][..]),
            (species.nitrogen, "N2", &[(7, 2)][..]),
        ];
        if let Some(ammonia) = species.ammonia {
            roles.push((ammonia, "NH3", &[(1, 3), (7, 1)][..]));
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
            // N2, CO2 and water already have explicit roles. Other admitted
            // inerts are noble gases; a caller cannot hide COS, hydrocarbons
            // or another sulfur species in an unmodeled inert row.
            let noble: u8 = match bound.species.as_str() {
                "He" => 2,
                "Ne" => 10,
                "Ar" => 18,
                "Kr" => 36,
                "Xe" => 54,
                "Rn" => 86,
                _ => return Err(NonInertComponent(component)),
            };
            if bound.atoms.as_ref() != [(noble, 1u16)] {
                return Err(NonInertComponent(component));
            }
        }
        let mut targeted = BTreeSet::new();
        for target in &mut targets {
            if species.fuel(target.fuel).is_none()
                || !targeted.insert(target.fuel)
                || target.denominator == 0
                || target.numerator > target.denominator
            {
                return Err(InvalidCard);
            }
            let common = gcd(target.numerator, target.denominator);
            target.numerator /= common;
            target.denominator /= common;
        }
        if targeted.len() != 5 + usize::from(species.ammonia.is_some()) {
            return Err(InvalidCard);
        }
        let selected: Vec<_> = components.into_iter().collect();
        // Columns are ordered by stable reaction index, never fuel priority.
        let mut stoichiometry = vec![
            vec![
                (species.hydrogen_sulfide, -2),
                (species.oxygen, -3),
                (species.sulfur_dioxide, 2),
                (species.water, 2),
            ],
            vec![
                (species.sulfur, -1),
                (species.oxygen, -1),
                (species.sulfur_dioxide, 1),
            ],
            vec![
                (species.hydrogen, -2),
                (species.oxygen, -1),
                (species.water, 2),
            ],
            vec![
                (species.carbon_monoxide, -2),
                (species.oxygen, -1),
                (species.carbon_dioxide, 2),
            ],
            vec![
                (species.methane, -1),
                (species.oxygen, -2),
                (species.carbon_dioxide, 1),
                (species.water, 2),
            ],
        ];
        if let Some(ammonia) = species.ammonia {
            stoichiometry.push(vec![
                (ammonia, -4),
                (species.oxygen, -3),
                (species.nitrogen, 2),
                (species.water, 6),
            ]);
        }
        let columns = stoichiometry
            .into_iter()
            .enumerate()
            .map(|(index, terms)| ReactionColumn {
                index: index as u32,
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

    pub fn species(&self) -> OxidationSpecies {
        self.species
    }

    pub fn reactions(&self) -> &StoichMatrix {
        &self.reactions
    }

    pub fn configuration_digest(&self) -> Digest32 {
        let mut body = Encoder::new();
        body.field(self.layout.as_bytes());
        let roles = self.species.ordered();
        body.field(&(roles.len() as u64).to_le_bytes());
        for component in roles {
            body.field(&component.0.to_le_bytes());
        }
        body.field(&(self.inerts.len() as u64).to_le_bytes());
        for component in &self.inerts {
            body.field(&component.0.to_le_bytes());
        }
        body.field(&(self.targets.len() as u64).to_le_bytes());
        for target in &self.targets {
            body.field(&target.fuel.reaction_index().to_le_bytes());
            body.field(&target.numerator.to_le_bytes());
            body.field(&target.denominator.to_le_bytes());
        }
        for value in self.domain.temperature_k {
            body.field(&value.to_bits().to_le_bytes());
        }
        body.field(
            &self
                .domain
                .ammonia_destruction_temperature_k
                .to_bits()
                .to_le_bytes(),
        );
        match self.domain.maximum_feed_nmol {
            None => body.field(&[0]),
            Some(limit) => {
                body.field(&[1]);
                body.field(&limit.to_le_bytes());
            }
        }
        Digest32::of(
            "forl.oxidation.configuration.provisional.v1",
            &body.into_bytes(),
        )
    }

    pub fn rebind(
        self,
        layout: &ComponentLayout,
        card: UnitCardRef,
    ) -> Result<Self, OxidationError> {
        if layout.digest() != self.layout {
            return Err(OxidationError::LayoutMismatch);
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
    ) -> Result<OxidationProducts, OxidationError> {
        use OxidationError::*;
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
        let oxygen_available_nmol = nmol(feed, self.species.oxygen)?;
        let mut oxygen_remaining_nmol = oxygen_available_nmol;
        let mut oxygen_demand_nmol = 0i128;
        let ammonia_temperature_limited = self
            .species
            .ammonia
            .map(|ix| nmol(feed, ix))
            .transpose()?
            .is_some_and(|amount| amount > 0)
            && temperature_k < self.domain.ammonia_destruction_temperature_k;
        let mut extents: Vec<_> = self
            .reactions
            .reactions()
            .iter()
            .map(|column| (column.index, ReactionExtent(0)))
            .collect();
        let mut fuels = Vec::with_capacity(self.targets.len());
        for target in &self.targets {
            let component = self
                .species
                .fuel(target.fuel)
                .expect("validated fuel target");
            let inlet_fuel_nmol = nmol(feed, component)?;
            let target_fuel_nmol = inlet_fuel_nmol
                .checked_mul(i128::from(target.numerator))
                .ok_or(Overflow)?
                / i128::from(target.denominator);
            let (fuel_coefficient, oxygen_coefficient) = target.fuel.demand();
            let requested = target_fuel_nmol / (1000 * fuel_coefficient);
            let quantization_residual_nmol = target_fuel_nmol - requested * 1000 * fuel_coefficient;
            let temperature_blocked =
                target.fuel == OxidationFuel::Ammonia && ammonia_temperature_limited;
            let eligible = if temperature_blocked { 0 } else { requested };
            oxygen_demand_nmol = oxygen_demand_nmol
                .checked_add(eligible * oxygen_coefficient * 1000)
                .ok_or(Overflow)?;
            let executed = eligible.min(oxygen_remaining_nmol / (1000 * oxygen_coefficient));
            oxygen_remaining_nmol -= executed * oxygen_coefficient * 1000;
            let executed_extent_umol = i64::try_from(executed).map_err(|_| Overflow)?;
            extents[target.fuel.reaction_index() as usize].1 = ReactionExtent(executed_extent_umol);
            fuels.push(OxidationFuelReport {
                fuel: target.fuel,
                inlet_fuel_nmol,
                target_fuel_nmol,
                requested_extent_umol: i64::try_from(requested).map_err(|_| Overflow)?,
                executed_extent_umol,
                quantization_residual_nmol,
                temperature_withheld_extent_umol: i64::try_from(requested - eligible)
                    .map_err(|_| Overflow)?,
                oxygen_shortfall_extent_umol: i64::try_from(eligible - executed)
                    .map_err(|_| Overflow)?,
                residual_fuel_nmol: inlet_fuel_nmol - executed * fuel_coefficient * 1000,
            });
        }
        let effluent = self
            .reactions
            .apply_to_stream(layout, feed, &extents)
            .map_err(StreamReaction)?;
        let inlet_sulfur_nmol = nmol(feed, self.species.hydrogen_sulfide)?
            + nmol(feed, self.species.sulfur)?
            + nmol(feed, self.species.sulfur_dioxide)?;
        let report = OxidationReport {
            oxygen_available_nmol,
            oxygen_demand_nmol,
            oxygen_consumed_nmol: oxygen_available_nmol - nmol(&effluent, self.species.oxygen)?,
            oxygen_limited: fuels
                .iter()
                .any(|fuel| fuel.oxygen_shortfall_extent_umol > 0),
            grain_limited: fuels.iter().any(|fuel| fuel.quantization_residual_nmol > 0),
            ammonia_temperature_limited,
            inlet_sulfur_nmol,
            outlet_sulfur_dioxide_nmol: nmol(&effluent, self.species.sulfur_dioxide)?,
            residual_sulfur_nmol: nmol(&effluent, self.species.hydrogen_sulfide)?
                + nmol(&effluent, self.species.sulfur)?,
            fuels,
        };
        Ok(OxidationProducts {
            effluent,
            extents,
            report,
        })
    }
}
