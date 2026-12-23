//! Characterized sour-water stripping with a real steam inlet (§18.6).
//!
//! A supplied recovery curve relates the actual steam/water molar ratio to
//! H2S and NH3 removal at one declared temperature and pressure. It is an L1
//! split model, not SWEQ, electrolyte speciation or an inferred calibration.
//! Every curve includes zero steam and zero removal. Extrapolation refuses.
//!
//! The declared water-routing assumption is explicit: sour-feed water and
//! admitted nonvolatile carriers stay liquid; all injected steam leaves in
//! the acid-gas overhead. No additional water vaporization or condensation is
//! inferred. The network adapter must account for the actual inlet and outlet
//! enthalpies and provide any required heat. Species routing uses the common
//! exact apportioner at each inventory's native grain, including signed nmol
//! carries. Actual removal can differ from the characterized fraction by that
//! grain; reported residual acid is always the actual returned material.

pub mod column;
pub mod equilibrium;

use crate::cdu::{CutCard, CutError, Draw, FeedAccount};
use crate::recovery::quantize_fraction;
use forl_balance::{ApportionmentError, ApportionmentReceipt};
use forl_stream::{
    ComponentIx, ComponentKind, ComponentLayout, InventoryError, MaterialAmount, SplitError,
    StreamInventory,
};
use forl_types::{Digest32, Encoder, HostScope};
use std::cmp::Ordering;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SwsSpecies {
    pub water: ComponentIx,
    pub hydrogen_sulfide: ComponentIx,
    pub ammonia: ComponentIx,
}

/// One point of supplied stripping characterization. Fractions are molar
/// recoveries into the acid-gas overhead, not promised product concentrations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwsRecoveryPoint {
    pub steam_to_water_molar_ratio: f64,
    pub hydrogen_sulfide_recovery: f64,
    pub ammonia_recovery: f64,
}

#[derive(Clone, Debug)]
pub struct SwsSpecification {
    pub species: SwsSpecies,
    /// Explicitly characterized nonvolatile molecular carriers. They remain
    /// in the stripped water. Every undeclared species and trace refuses.
    pub liquid_inerts: BTreeSet<ComponentIx>,
    pub temperature_k: f64,
    pub pressure_pa: f64,
    /// At least two points, starting at (0, 0, 0), with increasing steam
    /// ratios and nondecreasing recoveries. Interpolation is piecewise linear.
    pub recovery_points: Vec<SwsRecoveryPoint>,
    /// Integer recovery-weight grain. Floating model evaluation stops here;
    /// the existing checked apportioner performs all material allocation.
    pub recovery_denominator: u64,
    /// Actual molecules per accounting interval, including signed carries
    /// and admitted carriers. None explicitly declares no throughput cap.
    pub maximum_sour_feed_nmol: Option<u128>,
    pub maximum_steam_nmol: Option<u128>,
}

#[derive(Debug, PartialEq)]
pub enum SwsError {
    InvalidSpecification,
    WrongSpecies(ComponentIx),
    DuplicateRole(ComponentIx),
    NonMolecularInert(ComponentIx),
    UnexpectedSourComponent(ComponentIx),
    ImpureSteam(ComponentIx),
    TraceInventory,
    MissingWater,
    SteamRatioOutsideDomain {
        actual: f64,
        maximum: f64,
    },
    SourFeedCapacityExceeded {
        actual_nmol: u128,
        maximum_nmol: u128,
    },
    SteamCapacityExceeded {
        actual_nmol: u128,
        maximum_nmol: u128,
    },
    Overflow,
    Inventory(InventoryError),
    Route(CutError),
}

impl SwsError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSpecification
            | Self::WrongSpecies(_)
            | Self::DuplicateRole(_)
            | Self::NonMolecularInert(_) => Some(902),
            Self::UnexpectedSourComponent(_)
            | Self::ImpureSteam(_)
            | Self::TraceInventory
            | Self::MissingWater
            | Self::SteamRatioOutsideDomain { .. } => Some(106),
            Self::SourFeedCapacityExceeded { .. } | Self::SteamCapacityExceeded { .. } => Some(111),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Route(CutError::Inventory(InventoryError::Overflow))
            | Self::Route(CutError::Split(
                SplitError::Apportionment(_) | SplitError::Overflow | SplitError::InvalidAllocation,
            )) => Some(102),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Route(CutError::Split(SplitError::Apportionment(_))) => {
                Some(ApportionmentError::SUBCASE)
            }
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Route(CutError::Split(SplitError::Apportionment(_))) => "forl-balance",
            Self::Inventory(_) | Self::Route(CutError::Inventory(_) | CutError::Split(_)) => {
                "forl-stream"
            }
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for SwsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for SwsError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SwsContact {
    NoSourWater,
    NoSteam,
    Characterized,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwsAcidReport {
    pub inlet_nmol: u128,
    pub stripped_nmol: u128,
    pub residual_nmol: u128,
    pub requested_recovery: f64,
    pub recovery_parts: u64,
    pub actual_recovery: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwsReport {
    pub sour_feed_nmol: u128,
    pub sour_water_nmol: u128,
    pub steam_nmol: u128,
    /// Undefined only when the sour feed is empty. The exact physical
    /// numerator and denominator are the two preceding water fields.
    pub steam_to_water_molar_ratio: Option<f64>,
    pub hydrogen_sulfide: SwsAcidReport,
    pub ammonia: SwsAcidReport,
    pub recovery_denominator: u64,
    pub contact: SwsContact,
    pub generation_scope: HostScope,
}

#[derive(Debug)]
pub struct SwsProducts {
    pub stripped_water: StreamInventory,
    pub acid_gas: StreamInventory,
    pub report: SwsReport,
    pub receipts: Vec<ApportionmentReceipt>,
}

#[derive(Clone, Debug)]
pub struct SwsCard {
    layout: Digest32,
    specification: SwsSpecification,
    identity: Digest32,
}

fn kind(layout: &ComponentLayout, ix: ComponentIx) -> Option<&ComponentKind> {
    layout
        .slots()
        .binary_search_by_key(&ix, |(component, _)| *component)
        .ok()
        .map(|index| &layout.slots()[index].1)
}

fn amount_nmol(input: &StreamInventory, component: ComponentIx) -> Result<u128, SwsError> {
    match input.rows().get(&component) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            u128::try_from(i128::from(*umol) * 1000 + i128::from(*carry_nmol))
                .map_err(|_| SwsError::Overflow)
        }
        _ => Err(SwsError::UnexpectedSourComponent(component)),
    }
}

// Compare actual water amounts to a binary64 ratio without first rounding
// either inventory to binary64. A single species holds fewer than 2^73 nmol,
// so multiplication by a binary64 significand fits in u128. This preserves
// the card's boundary even if a one-nmol excess rounds away in its display.
fn ratio_cmp(steam: u128, water: u128, ratio: f64) -> Result<Ordering, SwsError> {
    let bits = ratio.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    let (significand, shift) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1_u64 << 52), exponent - 1075)
    };
    let product = water
        .checked_mul(u128::from(significand))
        .ok_or(SwsError::Overflow)?;
    let shifted = |value: u128, places: u32| {
        if value == 0 {
            Some(0)
        } else if places >= 128 || value > (u128::MAX >> places) {
            None
        } else {
            Some(value << places)
        }
    };
    if shift >= 0 {
        Ok(shifted(product, shift as u32).map_or(Ordering::Less, |right| steam.cmp(&right)))
    } else {
        Ok(shifted(steam, (-shift) as u32).map_or(Ordering::Greater, |left| left.cmp(&product)))
    }
}

impl SwsCard {
    pub fn new(
        layout: &ComponentLayout,
        mut specification: SwsSpecification,
    ) -> Result<Self, SwsError> {
        use SwsError::*;
        if !specification.temperature_k.is_finite()
            || specification.temperature_k <= 0.0
            || !specification.pressure_pa.is_finite()
            || specification.pressure_pa <= 0.0
            || specification.recovery_denominator == 0
            || specification.recovery_points.len() < 2
        {
            return Err(InvalidSpecification);
        }
        let species = specification.species;
        let mut roles = BTreeSet::new();
        for (component, name, formula) in [
            (species.water, "H2O", &[(1, 2), (8, 1)][..]),
            (species.hydrogen_sulfide, "H2S", &[(1, 2), (16, 1)][..]),
            (species.ammonia, "NH3", &[(1, 3), (7, 1)][..]),
        ] {
            if !roles.insert(component) {
                return Err(DuplicateRole(component));
            }
            match kind(layout, component) {
                Some(ComponentKind::DefinedSpecies { species, atoms, .. })
                    if species.as_str() == name && atoms.as_ref() == formula => {}
                _ => return Err(WrongSpecies(component)),
            }
        }
        for &component in &specification.liquid_inerts {
            if !roles.insert(component) {
                return Err(DuplicateRole(component));
            }
            if !matches!(
                kind(layout, component),
                Some(ComponentKind::DefinedSpecies { .. })
            ) {
                return Err(NonMolecularInert(component));
            }
        }
        for point in &mut specification.recovery_points {
            if !point.steam_to_water_molar_ratio.is_finite()
                || point.steam_to_water_molar_ratio < 0.0
                || !(0.0..=1.0).contains(&point.hydrogen_sulfide_recovery)
                || !(0.0..=1.0).contains(&point.ammonia_recovery)
            {
                return Err(InvalidSpecification);
            }
            for value in [
                &mut point.steam_to_water_molar_ratio,
                &mut point.hydrogen_sulfide_recovery,
                &mut point.ammonia_recovery,
            ] {
                if *value == 0.0 {
                    *value = 0.0;
                }
            }
        }
        let first = specification.recovery_points[0];
        if first.steam_to_water_molar_ratio != 0.0
            || first.hydrogen_sulfide_recovery != 0.0
            || first.ammonia_recovery != 0.0
            || specification.recovery_points.windows(2).any(|pair| {
                pair[0].steam_to_water_molar_ratio >= pair[1].steam_to_water_molar_ratio
                    || pair[0].hydrogen_sulfide_recovery > pair[1].hydrogen_sulfide_recovery
                    || pair[0].ammonia_recovery > pair[1].ammonia_recovery
            })
        {
            return Err(InvalidSpecification);
        }

        let mut bytes = Encoder::new();
        bytes.field(layout.digest().as_bytes());
        for component in [species.water, species.hydrogen_sulfide, species.ammonia] {
            bytes.field(&component.0.to_le_bytes());
        }
        bytes.field(&(specification.liquid_inerts.len() as u64).to_le_bytes());
        for component in &specification.liquid_inerts {
            bytes.field(&component.0.to_le_bytes());
        }
        bytes.field(&specification.temperature_k.to_bits().to_le_bytes());
        bytes.field(&specification.pressure_pa.to_bits().to_le_bytes());
        bytes.field(&specification.recovery_denominator.to_le_bytes());
        bytes.field(&(specification.recovery_points.len() as u64).to_le_bytes());
        for point in &specification.recovery_points {
            for value in [
                point.steam_to_water_molar_ratio,
                point.hydrogen_sulfide_recovery,
                point.ammonia_recovery,
            ] {
                bytes.field(&value.to_bits().to_le_bytes());
            }
        }
        for cap in [
            specification.maximum_sour_feed_nmol,
            specification.maximum_steam_nmol,
        ] {
            bytes.field(&[u8::from(cap.is_some())]);
            if let Some(value) = cap {
                bytes.field(&value.to_le_bytes());
            }
        }
        let identity = Digest32::of(
            "forl.sws.steam-overhead-water-liquid.provisional.v1",
            &bytes.into_bytes(),
        );
        Ok(Self {
            layout: layout.digest(),
            specification,
            identity,
        })
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }

    pub fn operating_point(&self) -> (f64, f64) {
        (
            self.specification.temperature_k,
            self.specification.pressure_pa,
        )
    }

    pub fn specification(&self) -> &SwsSpecification {
        &self.specification
    }

    pub fn configuration_digest(&self) -> Digest32 {
        self.identity
    }

    fn recoveries(&self, steam: u128, water: u128) -> Result<(f64, f64), SwsError> {
        if steam == 0 || water == 0 {
            return Ok((0.0, 0.0));
        }
        let points = &self.specification.recovery_points;
        let last = points.last().expect("validated nonempty recovery grid");
        let ratio = steam as f64 / water as f64;
        if ratio_cmp(steam, water, last.steam_to_water_molar_ratio)? == Ordering::Greater {
            return Err(SwsError::SteamRatioOutsideDomain {
                actual: ratio,
                maximum: last.steam_to_water_molar_ratio,
            });
        }
        for pair in points.windows(2) {
            match ratio_cmp(steam, water, pair[1].steam_to_water_molar_ratio)? {
                Ordering::Greater => continue,
                Ordering::Equal => {
                    return Ok((pair[1].hydrogen_sulfide_recovery, pair[1].ammonia_recovery));
                }
                Ordering::Less => {
                    let fraction = ((ratio - pair[0].steam_to_water_molar_ratio)
                        / (pair[1].steam_to_water_molar_ratio
                            - pair[0].steam_to_water_molar_ratio))
                        .clamp(0.0, 1.0);
                    let interpolate = |lo: f64, hi: f64| (lo + (hi - lo) * fraction).clamp(lo, hi);
                    return Ok((
                        interpolate(
                            pair[0].hydrogen_sulfide_recovery,
                            pair[1].hydrogen_sulfide_recovery,
                        ),
                        interpolate(pair[0].ammonia_recovery, pair[1].ammonia_recovery),
                    ));
                }
            }
        }
        Err(SwsError::InvalidSpecification)
    }

    pub fn run(
        &self,
        layout: &ComponentLayout,
        sour_water: &StreamInventory,
        steam: &StreamInventory,
    ) -> Result<SwsProducts, SwsError> {
        if layout.digest() != self.layout
            || sour_water.layout_digest() != self.layout
            || steam.layout_digest() != self.layout
        {
            return Err(SwsError::Inventory(InventoryError::LayoutMismatch));
        }
        if !sour_water.traces().is_empty() || !steam.traces().is_empty() {
            return Err(SwsError::TraceInventory);
        }
        let species = self.specification.species;
        let mut sour_feed_nmol = 0_u128;
        for &component in sour_water.rows().keys() {
            if component != species.water
                && component != species.hydrogen_sulfide
                && component != species.ammonia
                && !self.specification.liquid_inerts.contains(&component)
            {
                return Err(SwsError::UnexpectedSourComponent(component));
            }
            sour_feed_nmol = sour_feed_nmol
                .checked_add(amount_nmol(sour_water, component)?)
                .ok_or(SwsError::Overflow)?;
        }
        for &component in steam.rows().keys() {
            if component != species.water {
                return Err(SwsError::ImpureSteam(component));
            }
        }
        let sour_water_nmol = amount_nmol(sour_water, species.water)?;
        let steam_nmol = amount_nmol(steam, species.water)?;
        if let Some(maximum_nmol) = self.specification.maximum_sour_feed_nmol
            && sour_feed_nmol > maximum_nmol
        {
            return Err(SwsError::SourFeedCapacityExceeded {
                actual_nmol: sour_feed_nmol,
                maximum_nmol,
            });
        }
        if let Some(maximum_nmol) = self.specification.maximum_steam_nmol
            && steam_nmol > maximum_nmol
        {
            return Err(SwsError::SteamCapacityExceeded {
                actual_nmol: steam_nmol,
                maximum_nmol,
            });
        }
        if sour_water_nmol == 0 && sour_feed_nmol != 0 {
            return Err(SwsError::MissingWater);
        }
        let (h2s_recovery, nh3_recovery) = self.recoveries(steam_nmol, sour_water_nmol)?;
        let denominator = self.specification.recovery_denominator;
        let h2s_parts = quantize_fraction(h2s_recovery, denominator);
        let nh3_parts = quantize_fraction(nh3_recovery, denominator);
        let routes = sour_water.rows().keys().map(|&component| {
            let removed = if component == species.hydrogen_sulfide {
                h2s_parts
            } else if component == species.ammonia {
                nh3_parts
            } else {
                0
            };
            if removed == 0 {
                return (FeedAccount::Component(component), Draw::OffGas.exclusive());
            }
            if removed == denominator {
                return (
                    FeedAccount::Component(component),
                    Draw::AtmosphericResidue.exclusive(),
                );
            }
            // Liquid is recipient 0 and wins exact half-grain ties. The draw
            // labels are only the shared splitter's canonical port indices.
            let mut weights = [0; 7];
            weights[Draw::OffGas as usize] = denominator - removed;
            weights[Draw::AtmosphericResidue as usize] = removed;
            (FeedAccount::Component(component), weights)
        });
        let split = CutCard::new(layout, routes)
            .map_err(SwsError::Route)?
            .run(layout, sour_water)
            .map_err(SwsError::Route)?;
        let [stripped_water, _, _, _, _, stripped_acids, _] = split.streams;
        let acid_gas = StreamInventory::mix(layout, &[stripped_acids, steam.clone()])
            .map_err(SwsError::Inventory)?;
        let acid_report = |component, requested_recovery, recovery_parts| {
            let inlet_nmol = amount_nmol(sour_water, component)?;
            let stripped_nmol = amount_nmol(&acid_gas, component)?;
            let residual_nmol = amount_nmol(&stripped_water, component)?;
            Ok::<_, SwsError>(SwsAcidReport {
                inlet_nmol,
                stripped_nmol,
                residual_nmol,
                requested_recovery,
                recovery_parts,
                actual_recovery: (inlet_nmol != 0)
                    .then(|| stripped_nmol as f64 / inlet_nmol as f64),
            })
        };
        let report = SwsReport {
            sour_feed_nmol,
            sour_water_nmol,
            steam_nmol,
            steam_to_water_molar_ratio: (sour_water_nmol != 0)
                .then(|| steam_nmol as f64 / sour_water_nmol as f64),
            hydrogen_sulfide: acid_report(species.hydrogen_sulfide, h2s_recovery, h2s_parts)?,
            ammonia: acid_report(species.ammonia, nh3_recovery, nh3_parts)?,
            recovery_denominator: denominator,
            contact: if sour_water_nmol == 0 {
                SwsContact::NoSourWater
            } else if steam_nmol == 0 {
                SwsContact::NoSteam
            } else {
                SwsContact::Characterized
            },
            generation_scope: HostScope::OneHost,
        };
        Ok(SwsProducts {
            stripped_water,
            acid_gas,
            report,
            receipts: split.receipts,
        })
    }
}
