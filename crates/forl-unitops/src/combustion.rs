//! Characterized gas combustion with real fuel and oxidant inventories.
//!
//! Each admitted fuel has an explicit rational conversion target. Target order
//! allocates actual oxygen; lower-priority fuel remains unburned when that stock
//! is exhausted. Defined hydrocarbons CnHm, H2, CO and H2S consume integer
//! reaction extents and produce only their explicit CO2, H2O and SO2 products.
//! Every signed nanomole carry remains in the inventory. This material model
//! supplies neither air nor heat and makes no flame-temperature, kinetic,
//! ignition, NOx, soot, radiation, flare-permit or combustion-quality prediction.

use forl_balance::closure::StreamReactionError;
use forl_balance::{ReactionColumn, ReactionError, ReactionExtent, StoichMatrix};
use forl_stream::{ComponentIx, ComponentLayout, InventoryError, MaterialAmount, StreamInventory};
use forl_types::{Digest32, Encoder, SpeciesToken, UnitCardRef};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CombustionSpecies {
    pub oxygen: ComponentIx,
    pub water: ComponentIx,
    pub carbon_dioxide: ComponentIx,
    pub sulfur_dioxide: ComponentIx,
}

impl CombustionSpecies {
    fn ordered(self) -> [ComponentIx; 4] {
        [
            self.oxygen,
            self.water,
            self.carbon_dioxide,
            self.sulfur_dioxide,
        ]
    }
}

/// The hydrocarbon token and its exact C/H counts are supplied characterization,
/// checked against the layout. This supports distinct isomer tokens and avoids
/// guessing a compound's formula from its name. Both atom counts must be positive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CombustionFuel {
    Hydrogen(ComponentIx),
    CarbonMonoxide(ComponentIx),
    HydrogenSulfide(ComponentIx),
    Hydrocarbon {
        component: ComponentIx,
        species: SpeciesToken,
        carbon: u16,
        hydrogen: u16,
    },
}

impl CombustionFuel {
    pub fn component(&self) -> ComponentIx {
        match self {
            Self::Hydrogen(component)
            | Self::CarbonMonoxide(component)
            | Self::HydrogenSulfide(component)
            | Self::Hydrocarbon { component, .. } => *component,
        }
    }

    /// Stable within the bound layout, independent of fuel order, allocation
    /// priority and the presence of other admitted fuels. Indices can be sparse.
    pub fn reaction_index(&self) -> u32 {
        self.component().0
    }

    fn identity(&self) -> (&str, Vec<(u8, u16)>) {
        match self {
            Self::Hydrogen(_) => ("H2", vec![(1, 2)]),
            Self::CarbonMonoxide(_) => ("CO", vec![(6, 1), (8, 1)]),
            Self::HydrogenSulfide(_) => ("H2S", vec![(1, 2), (16, 1)]),
            Self::Hydrocarbon {
                species,
                carbon,
                hydrogen,
                ..
            } => (species.as_str(), vec![(1, *hydrogen), (6, *carbon)]),
        }
    }

    fn carbon_atoms(&self) -> i128 {
        match self {
            Self::CarbonMonoxide(_) => 1,
            Self::Hydrocarbon { carbon, .. } => i128::from(*carbon),
            _ => 0,
        }
    }

    fn sulfur_atoms(&self) -> i128 {
        i128::from(matches!(self, Self::HydrogenSulfide(_)))
    }

    /// Primitive positive fuel/O2/CO2/H2O/SO2 coefficients. Formula admission
    /// and independent A*N verification remain owned by forl-balance.
    fn coefficients(&self) -> [i32; 5] {
        match self {
            Self::Hydrogen(_) => [2, 1, 0, 2, 0],
            Self::CarbonMonoxide(_) => [2, 1, 2, 0, 0],
            Self::HydrogenSulfide(_) => [2, 3, 0, 2, 2],
            Self::Hydrocarbon {
                carbon, hydrogen, ..
            } => {
                let divisor = gcd(4, u32::from(*hydrogen)) as i32;
                let carbon = i32::from(*carbon);
                let hydrogen = i32::from(*hydrogen);
                [
                    4 / divisor,
                    (4 * carbon + hydrogen) / divisor,
                    4 * carbon / divisor,
                    2 * hydrogen / divisor,
                    0,
                ]
            }
        }
    }
}

/// Every admitted fuel occurs exactly once. A zero target explicitly preserves
/// that fuel. Vector order is the oxygen-allocation priority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CombustionTarget {
    pub fuel: ComponentIx,
    pub numerator: u32,
    pub denominator: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CombustionDomain {
    pub temperature_k: [f64; 2],
    /// Actual total molecules, including oxidant, products, spectators and
    /// carries, over the accounting interval. None declares no capacity limit.
    pub maximum_feed_nmol: Option<u128>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CombustionFuelReport {
    pub fuel: ComponentIx,
    pub reaction_index: u32,
    pub inlet_fuel_nmol: i128,
    /// Rational target applied to actual stock, floored to a whole nanomole.
    pub target_fuel_nmol: i128,
    pub requested_extent_umol: i64,
    pub executed_extent_umol: i64,
    pub quantization_residual_nmol: i128,
    pub oxygen_shortfall_extent_umol: i64,
    /// Together with inlet_fuel_nmol this is the actual conversion fraction.
    /// Empty fuel has no defined conversion fraction, rather than 100%.
    pub consumed_fuel_nmol: i128,
    pub oxygen_consumed_nmol: i128,
    pub residual_fuel_nmol: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CombustionReport {
    pub oxygen_available_nmol: i128,
    pub oxygen_demand_nmol: i128,
    pub oxygen_consumed_nmol: i128,
    pub oxygen_limited: bool,
    pub grain_limited: bool,
    /// Includes incoming CO2; no carbon is attributed to the unburned fuel twice.
    pub inlet_carbon_nmol: i128,
    pub outlet_carbon_dioxide_nmol: i128,
    /// Carbon still in CO or the admitted unburned hydrocarbons.
    pub residual_carbon_nmol: i128,
    /// Includes incoming SO2.
    pub inlet_sulfur_nmol: i128,
    pub outlet_sulfur_dioxide_nmol: i128,
    pub residual_sulfur_nmol: i128,
    /// Reports follow declared oxygen-allocation priority.
    pub fuels: Vec<CombustionFuelReport>,
}

#[derive(Debug)]
pub struct CombustionProducts {
    pub effluent: StreamInventory,
    /// Ordered by stable reaction-column index, not allocation priority.
    pub extents: Vec<(u32, ReactionExtent)>,
    pub report: CombustionReport,
}

#[derive(Debug, PartialEq)]
pub enum CombustionError {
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

impl CombustionError {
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

impl std::fmt::Display for CombustionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for CombustionError {}

#[derive(Clone, Debug)]
pub struct CombustionCard {
    layout: Digest32,
    species: CombustionSpecies,
    fuels: BTreeMap<ComponentIx, CombustionFuel>,
    spectators: BTreeSet<ComponentIx>,
    targets: Vec<CombustionTarget>,
    domain: CombustionDomain,
    reactions: StoichMatrix,
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn nmol(stream: &StreamInventory, component: ComponentIx) -> Result<i128, CombustionError> {
    match stream.rows().get(&component) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            Ok(i128::from(*umol) * 1000 + i128::from(*carry_nmol))
        }
        _ => Err(CombustionError::UnexpectedComponent(component)),
    }
}

fn validate_species(
    layout: &ComponentLayout,
    component: ComponentIx,
    token: &str,
    atoms: &[(u8, u16)],
) -> Result<(), CombustionError> {
    let bound = layout
        .bind_species(component)
        .map_err(|error| CombustionError::Reaction(ReactionError::LayoutBinding(error)))?;
    if bound.species.as_str() != token || bound.atoms.as_ref() != atoms {
        return Err(CombustionError::WrongSpecies(component));
    }
    Ok(())
}

impl CombustionCard {
    pub fn new(
        card: UnitCardRef,
        layout: &ComponentLayout,
        species: CombustionSpecies,
        fuels: Vec<CombustionFuel>,
        spectators: impl IntoIterator<Item = ComponentIx>,
        mut targets: Vec<CombustionTarget>,
        domain: CombustionDomain,
    ) -> Result<Self, CombustionError> {
        use CombustionError::*;
        if fuels.is_empty()
            || !domain
                .temperature_k
                .into_iter()
                .all(|value| value.is_finite() && value > 0.0)
            || domain.temperature_k[0] > domain.temperature_k[1]
        {
            return Err(InvalidCard);
        }
        let mut components = BTreeSet::new();
        for (component, token, atoms) in [
            (species.oxygen, "O2", &[(8u8, 2u16)][..]),
            (species.water, "H2O", &[(1, 2), (8, 1)][..]),
            (species.carbon_dioxide, "CO2", &[(6, 1), (8, 2)][..]),
            (species.sulfur_dioxide, "SO2", &[(8, 2), (16, 1)][..]),
        ] {
            if !components.insert(component) {
                return Err(DuplicateComponent(component));
            }
            validate_species(layout, component, token, atoms)?;
        }
        let mut fuel_map = BTreeMap::new();
        for fuel in fuels {
            let component = fuel.component();
            if !components.insert(component) {
                return Err(DuplicateComponent(component));
            }
            if matches!(
                fuel,
                CombustionFuel::Hydrocarbon { carbon: 0, .. }
                    | CombustionFuel::Hydrocarbon { hydrogen: 0, .. }
            ) {
                return Err(InvalidCard);
            }
            let (token, atoms) = fuel.identity();
            validate_species(layout, component, token, &atoms)?;
            fuel_map.insert(component, fuel);
        }
        let mut spectator_set = BTreeSet::new();
        for component in spectators {
            if components.contains(&component) || !spectator_set.insert(component) {
                return Err(DuplicateComponent(component));
            }
            let bound = layout
                .bind_species(component)
                .map_err(|error| Reaction(ReactionError::LayoutBinding(error)))?;
            let expected = match bound.species.as_str() {
                "N2" => (7, 2),
                "He" => (2, 1),
                "Ne" => (10, 1),
                "Ar" => (18, 1),
                "Kr" => (36, 1),
                "Xe" => (54, 1),
                "Rn" => (86, 1),
                _ => return Err(NonInertComponent(component)),
            };
            if bound.atoms.as_ref() != [expected] {
                return Err(NonInertComponent(component));
            }
        }
        let mut targeted = BTreeSet::new();
        for target in &mut targets {
            if !fuel_map.contains_key(&target.fuel)
                || !targeted.insert(target.fuel)
                || target.denominator == 0
                || target.numerator > target.denominator
            {
                return Err(InvalidCard);
            }
            let divisor = gcd(target.numerator, target.denominator);
            target.numerator /= divisor;
            target.denominator /= divisor;
        }
        if targeted.len() != fuel_map.len() {
            return Err(InvalidCard);
        }
        let selected: Vec<_> = components.into_iter().collect();
        let columns = fuel_map
            .values()
            .map(|fuel| {
                let [burned, oxygen, carbon_dioxide, water, sulfur_dioxide] = fuel.coefficients();
                let terms = [
                    (fuel.component(), -burned),
                    (species.oxygen, -oxygen),
                    (species.carbon_dioxide, carbon_dioxide),
                    (species.water, water),
                    (species.sulfur_dioxide, sulfur_dioxide),
                ];
                ReactionColumn {
                    index: fuel.reaction_index(),
                    coefficients: selected
                        .iter()
                        .map(|component| {
                            terms
                                .iter()
                                .find(|(ix, _)| ix == component)
                                .map_or(0, |(_, coefficient)| *coefficient)
                        })
                        .collect(),
                }
            })
            .collect();
        let reactions =
            StoichMatrix::admit_in_layout(card, layout, &selected, columns).map_err(Reaction)?;
        Ok(Self {
            layout: layout.digest(),
            species,
            fuels: fuel_map,
            spectators: spectator_set,
            targets,
            domain,
            reactions,
        })
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }
    pub fn species(&self) -> CombustionSpecies {
        self.species
    }
    pub fn domain(&self) -> CombustionDomain {
        self.domain
    }
    pub fn fuels(&self) -> &BTreeMap<ComponentIx, CombustionFuel> {
        &self.fuels
    }
    pub fn targets(&self) -> &[CombustionTarget] {
        &self.targets
    }
    pub fn reactions(&self) -> &StoichMatrix {
        &self.reactions
    }

    pub fn configuration_digest(&self) -> Digest32 {
        let mut body = Encoder::new();
        body.field(self.layout.as_bytes());
        for component in self.species.ordered() {
            body.field(&component.0.to_le_bytes());
        }
        body.field(&(self.fuels.len() as u64).to_le_bytes());
        for fuel in self.fuels.values() {
            body.field(&fuel.component().0.to_le_bytes());
            let (tag, carbon, hydrogen) = match fuel {
                CombustionFuel::Hydrogen(_) => (0u8, 0u16, 2u16),
                CombustionFuel::CarbonMonoxide(_) => (1, 1, 0),
                CombustionFuel::HydrogenSulfide(_) => (2, 0, 2),
                CombustionFuel::Hydrocarbon {
                    carbon, hydrogen, ..
                } => (3, *carbon, *hydrogen),
            };
            body.field(&[tag]);
            body.field(fuel.identity().0.as_bytes());
            body.field(&carbon.to_le_bytes());
            body.field(&hydrogen.to_le_bytes());
        }
        body.field(&(self.spectators.len() as u64).to_le_bytes());
        for component in &self.spectators {
            body.field(&component.0.to_le_bytes());
        }
        body.field(&(self.targets.len() as u64).to_le_bytes());
        for target in &self.targets {
            body.field(&target.fuel.0.to_le_bytes());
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
        Digest32::of(
            "forl.combustion.characterized.configuration.v1",
            &body.into_bytes(),
        )
    }

    pub fn rebind(
        self,
        layout: &ComponentLayout,
        card: UnitCardRef,
    ) -> Result<Self, CombustionError> {
        if layout.digest() != self.layout {
            return Err(CombustionError::LayoutMismatch);
        }
        Self::new(
            card,
            layout,
            self.species,
            self.fuels.into_values().collect(),
            self.spectators,
            self.targets,
            self.domain,
        )
    }

    pub fn run(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        temperature_k: f64,
    ) -> Result<CombustionProducts, CombustionError> {
        use CombustionError::*;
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
        let mut total_nmol = 0u128;
        for &component in feed.rows().keys() {
            if !self.species.ordered().contains(&component)
                && !self.fuels.contains_key(&component)
                && !self.spectators.contains(&component)
            {
                return Err(UnexpectedComponent(component));
            }
            total_nmol = total_nmol
                .checked_add(u128::try_from(nmol(feed, component)?).map_err(|_| Overflow)?)
                .ok_or(Overflow)?;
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
        let mut extents: BTreeMap<_, _> = self
            .fuels
            .keys()
            .map(|component| (component.0, ReactionExtent(0)))
            .collect();
        let mut reports = Vec::with_capacity(self.targets.len());
        let mut inlet_carbon_nmol = nmol(feed, self.species.carbon_dioxide)?;
        let mut inlet_sulfur_nmol = nmol(feed, self.species.sulfur_dioxide)?;
        let mut residual_carbon_nmol = 0i128;
        let mut residual_sulfur_nmol = 0i128;
        for target in &self.targets {
            let fuel = &self.fuels[&target.fuel];
            let inlet_fuel_nmol = nmol(feed, target.fuel)?;
            let target_fuel_nmol = inlet_fuel_nmol
                .checked_mul(i128::from(target.numerator))
                .ok_or(Overflow)?
                / i128::from(target.denominator);
            let [fuel_coefficient, oxygen_coefficient, _, _, _] = fuel.coefficients();
            let fuel_quantum = 1000 * i128::from(fuel_coefficient);
            let oxygen_quantum = 1000 * i128::from(oxygen_coefficient);
            let requested = target_fuel_nmol / fuel_quantum;
            let executed = requested.min(oxygen_remaining_nmol / oxygen_quantum);
            let consumed_fuel_nmol = executed.checked_mul(fuel_quantum).ok_or(Overflow)?;
            let oxygen_consumed_nmol = executed.checked_mul(oxygen_quantum).ok_or(Overflow)?;
            oxygen_remaining_nmol -= oxygen_consumed_nmol;
            oxygen_demand_nmol = oxygen_demand_nmol
                .checked_add(requested.checked_mul(oxygen_quantum).ok_or(Overflow)?)
                .ok_or(Overflow)?;
            let residual_fuel_nmol = inlet_fuel_nmol - consumed_fuel_nmol;
            inlet_carbon_nmol = inlet_carbon_nmol
                .checked_add(
                    inlet_fuel_nmol
                        .checked_mul(fuel.carbon_atoms())
                        .ok_or(Overflow)?,
                )
                .ok_or(Overflow)?;
            inlet_sulfur_nmol = inlet_sulfur_nmol
                .checked_add(
                    inlet_fuel_nmol
                        .checked_mul(fuel.sulfur_atoms())
                        .ok_or(Overflow)?,
                )
                .ok_or(Overflow)?;
            residual_carbon_nmol = residual_carbon_nmol
                .checked_add(
                    residual_fuel_nmol
                        .checked_mul(fuel.carbon_atoms())
                        .ok_or(Overflow)?,
                )
                .ok_or(Overflow)?;
            residual_sulfur_nmol = residual_sulfur_nmol
                .checked_add(
                    residual_fuel_nmol
                        .checked_mul(fuel.sulfur_atoms())
                        .ok_or(Overflow)?,
                )
                .ok_or(Overflow)?;
            let executed_extent_umol = i64::try_from(executed).map_err(|_| Overflow)?;
            extents.insert(fuel.reaction_index(), ReactionExtent(executed_extent_umol));
            reports.push(CombustionFuelReport {
                fuel: target.fuel,
                reaction_index: fuel.reaction_index(),
                inlet_fuel_nmol,
                target_fuel_nmol,
                requested_extent_umol: i64::try_from(requested).map_err(|_| Overflow)?,
                executed_extent_umol,
                quantization_residual_nmol: target_fuel_nmol - requested * fuel_quantum,
                oxygen_shortfall_extent_umol: i64::try_from(requested - executed)
                    .map_err(|_| Overflow)?,
                consumed_fuel_nmol,
                oxygen_consumed_nmol,
                residual_fuel_nmol,
            });
        }
        let extents: Vec<_> = extents.into_iter().collect();
        let effluent = self
            .reactions
            .apply_to_stream(layout, feed, &extents)
            .map_err(StreamReaction)?;
        let report = CombustionReport {
            oxygen_available_nmol,
            oxygen_demand_nmol,
            oxygen_consumed_nmol: oxygen_available_nmol - nmol(&effluent, self.species.oxygen)?,
            oxygen_limited: reports
                .iter()
                .any(|fuel| fuel.oxygen_shortfall_extent_umol > 0),
            grain_limited: reports
                .iter()
                .any(|fuel| fuel.quantization_residual_nmol > 0),
            inlet_carbon_nmol,
            outlet_carbon_dioxide_nmol: nmol(&effluent, self.species.carbon_dioxide)?,
            residual_carbon_nmol,
            inlet_sulfur_nmol,
            outlet_sulfur_dioxide_nmol: nmol(&effluent, self.species.sulfur_dioxide)?,
            residual_sulfur_nmol,
            fuels: reports,
        };
        Ok(CombustionProducts {
            effluent,
            extents,
            report,
        })
    }
}
