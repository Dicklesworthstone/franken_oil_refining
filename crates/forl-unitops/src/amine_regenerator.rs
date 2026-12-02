//! Characterized, steam-limited removal of H2S and CO2 from rich amine.
//!
//! The supplied card declares lean-loading targets and the stripping steam
//! needed per mole of circulating active amine at one operating point. Actual
//! steam stock scales the removable acid above each target. All physical
//! arithmetic is rational and transfers settle in whole micromoles through
//! the shared material splitter; signed nanomole carries remain in the liquid.
//!
//! This is an explicit direct-steam topology: injected water leaves with the
//! wet acid gas, while rich-solvent water and nonvolatile carriers remain lean.
//! It does not model an indirect utility reboiler, condensate return, reflux,
//! electrolyte equilibrium, or heat of desorption. Those require separately
//! characterized cards. No default steam coefficient or qualification is implied.

use crate::amine::LoadingLimit;
use crate::cdu::{CutCard, CutError, Draw, FeedAccount};
use forl_balance::{ApportionmentError, ApportionmentReceipt};
use forl_stream::{
    ComponentIx, ComponentKind, ComponentLayout, InventoryError, MaterialAmount, SplitError,
    StreamInventory, TraceAccount,
};
use forl_types::{Digest32, Encoder, HostScope};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SteamRequirement {
    pub steam_parts: u64,
    pub amine_parts: u64,
}

#[derive(Clone, Debug)]
pub struct AmineRegeneratorSpecification {
    pub amine: ComponentIx,
    pub water: ComponentIx,
    /// H2S and/or CO2 loading at sufficient steam, mol acid per mol amine.
    pub acid_targets: BTreeMap<ComponentIx, LoadingLimit>,
    /// Explicit nonvolatile species, excluding amine, water and target acids.
    pub liquid_carriers: BTreeSet<ComponentIx>,
    pub steam_requirement: SteamRequirement,
    pub temperature_k: f64,
    pub pressure_pa: f64,
    /// Capacity during the same accounting interval as both inlet inventories.
    pub maximum_amine_nmol: u64,
    pub maximum_steam_nmol: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AmineRegeneratorError {
    InvalidSpecification,
    UnknownComponent(ComponentIx),
    NonMolecularComponent(ComponentIx),
    InvalidAcidSpecies(ComponentIx),
    InvalidWaterSpecies(ComponentIx),
    OverlappingRoles(ComponentIx),
    UnexpectedLiquidComponent(ComponentIx),
    UnexpectedSteamComponent(ComponentIx),
    SteamTraceInventory,
    LayoutMismatch,
    MolecularAmountOutOfRange(ComponentIx),
    AcidWithoutAmine,
    CapacityExceeded {
        component: ComponentIx,
        actual_nmol: u64,
        maximum_nmol: u64,
    },
    Overflow,
    Inventory(InventoryError),
    Route(CutError),
}

impl AmineRegeneratorError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSpecification
            | Self::UnknownComponent(_)
            | Self::NonMolecularComponent(_)
            | Self::InvalidAcidSpecies(_)
            | Self::InvalidWaterSpecies(_)
            | Self::OverlappingRoles(_) => Some(902),
            Self::UnexpectedLiquidComponent(_)
            | Self::UnexpectedSteamComponent(_)
            | Self::SteamTraceInventory
            | Self::MolecularAmountOutOfRange(_)
            | Self::AcidWithoutAmine => Some(106),
            Self::CapacityExceeded { .. } => Some(111),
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

impl std::fmt::Display for AmineRegeneratorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for AmineRegeneratorError {}

#[derive(Debug)]
pub struct RegeneratedAcid {
    pub component: ComponentIx,
    pub inlet_nmol: u64,
    /// Smallest integer nmol inventory not below the exact target loading.
    pub target_lean_nmol: u128,
    pub lean_nmol: u64,
    pub removed_nmol: u64,
    pub target_loading: f64,
    pub achieved_loading: f64,
    /// Compared against the exact rational target, including every carry.
    pub target_met: bool,
    /// Steam-scaled removal discarded at the whole-micromole transfer grain.
    pub grain_residual_nmol: u64,
}

#[derive(Debug)]
pub struct AmineRegeneratorReport {
    pub amine_nmol: u64,
    pub steam_supplied_nmol: u64,
    /// Ceiling to nmol; a positive circulation never gets zero steam demand.
    pub steam_required_nmol: u128,
    pub steam_fraction: f64,
    pub steam_limited: bool,
    pub total_acid_removed_nmol: u128,
    pub scope: HostScope,
}

#[derive(Debug)]
pub struct AmineRegeneratorProducts {
    pub lean_solvent: StreamInventory,
    pub acid_gas: StreamInventory,
    pub acids: Vec<RegeneratedAcid>,
    pub report: AmineRegeneratorReport,
    pub receipts: Vec<ApportionmentReceipt>,
}

#[derive(Clone, Debug)]
pub struct AmineRegeneratorCard {
    layout: Digest32,
    specification: AmineRegeneratorSpecification,
    identity: Digest32,
}

fn formula(
    layout: &ComponentLayout,
    ix: ComponentIx,
) -> Result<&[(u8, u16)], AmineRegeneratorError> {
    use AmineRegeneratorError::*;
    match layout
        .slots()
        .iter()
        .find(|(component, _)| *component == ix)
    {
        Some((_, ComponentKind::DefinedSpecies { atoms, .. })) => Ok(atoms),
        Some(_) => Err(NonMolecularComponent(ix)),
        None => Err(UnknownComponent(ix)),
    }
}

fn nmol(inventory: &StreamInventory, ix: ComponentIx) -> Result<u64, AmineRegeneratorError> {
    use AmineRegeneratorError::*;
    match inventory.rows().get(&ix) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            u64::try_from(i128::from(*umol) * 1000 + i128::from(*carry_nmol))
                .map_err(|_| MolecularAmountOutOfRange(ix))
        }
        _ => Err(NonMolecularComponent(ix)),
    }
}

fn reduce(numerator: &mut u64, denominator: &mut u64) {
    let (mut a, mut b) = (*numerator, *denominator);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    *numerator /= a;
    *denominator /= a;
}

impl AmineRegeneratorCard {
    pub fn new(
        layout: &ComponentLayout,
        mut specification: AmineRegeneratorSpecification,
    ) -> Result<Self, AmineRegeneratorError> {
        use AmineRegeneratorError::*;
        let spec = &mut specification;
        if spec.acid_targets.is_empty()
            || spec.steam_requirement.steam_parts == 0
            || spec.steam_requirement.amine_parts == 0
            || !spec.temperature_k.is_finite()
            || spec.temperature_k <= 0.0
            || !spec.pressure_pa.is_finite()
            || spec.pressure_pa <= 0.0
        {
            return Err(InvalidSpecification);
        }
        formula(layout, spec.amine)?;
        if formula(layout, spec.water)? != [(1, 2), (8, 1)] {
            return Err(InvalidWaterSpecies(spec.water));
        }
        let mut roles = BTreeSet::from([spec.amine]);
        if !roles.insert(spec.water) {
            return Err(OverlappingRoles(spec.water));
        }
        for (&component, target) in &mut spec.acid_targets {
            let atoms = formula(layout, component)?;
            if atoms != [(1, 2), (16, 1)] && atoms != [(6, 1), (8, 2)] {
                return Err(InvalidAcidSpecies(component));
            }
            if !roles.insert(component) {
                return Err(OverlappingRoles(component));
            }
            if target.amine_parts == 0 {
                return Err(InvalidSpecification);
            }
            reduce(&mut target.acid_parts, &mut target.amine_parts);
        }
        for &component in &spec.liquid_carriers {
            formula(layout, component)?;
            if !roles.insert(component) {
                return Err(OverlappingRoles(component));
            }
        }
        reduce(
            &mut spec.steam_requirement.steam_parts,
            &mut spec.steam_requirement.amine_parts,
        );
        let mut bytes = Encoder::new();
        bytes.field(layout.digest().as_bytes());
        bytes.field(b"direct-steam-linear-target-approach-whole-umol-v1");
        bytes.field(&spec.amine.0.to_le_bytes());
        bytes.field(&spec.water.0.to_le_bytes());
        bytes.field(&spec.temperature_k.to_bits().to_le_bytes());
        bytes.field(&spec.pressure_pa.to_bits().to_le_bytes());
        bytes.field(&spec.maximum_amine_nmol.to_le_bytes());
        bytes.field(&spec.maximum_steam_nmol.to_le_bytes());
        bytes.field(&spec.steam_requirement.steam_parts.to_le_bytes());
        bytes.field(&spec.steam_requirement.amine_parts.to_le_bytes());
        bytes.field(&(spec.acid_targets.len() as u64).to_le_bytes());
        for (component, target) in &spec.acid_targets {
            bytes.field(&component.0.to_le_bytes());
            bytes.field(&target.acid_parts.to_le_bytes());
            bytes.field(&target.amine_parts.to_le_bytes());
        }
        bytes.field(&(spec.liquid_carriers.len() as u64).to_le_bytes());
        for component in &spec.liquid_carriers {
            bytes.field(&component.0.to_le_bytes());
        }
        let identity = Digest32::of("forl.amine-regenerator.provisional.v1", &bytes.into_bytes());
        Ok(Self {
            layout: layout.digest(),
            specification,
            identity,
        })
    }

    pub fn configuration_digest(&self) -> Digest32 {
        self.identity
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

    /// Remove only acid above the target. Additional steam cannot overstrip,
    /// and missing steam cannot produce a newly regenerated solvent inventory.
    /// Free solvent traces stay liquid; the injected-steam inlet must be pure H2O.
    pub fn run(
        &self,
        layout: &ComponentLayout,
        rich_solvent: &StreamInventory,
        stripping_steam: &StreamInventory,
    ) -> Result<AmineRegeneratorProducts, AmineRegeneratorError> {
        use AmineRegeneratorError::*;
        let spec = &self.specification;
        if layout.digest() != self.layout
            || rich_solvent.layout_digest() != self.layout
            || stripping_steam.layout_digest() != self.layout
        {
            return Err(LayoutMismatch);
        }
        for &component in rich_solvent.rows().keys() {
            if component != spec.amine
                && component != spec.water
                && !spec.acid_targets.contains_key(&component)
                && !spec.liquid_carriers.contains(&component)
            {
                return Err(UnexpectedLiquidComponent(component));
            }
        }
        for &component in stripping_steam.rows().keys() {
            if component != spec.water {
                return Err(UnexpectedSteamComponent(component));
            }
        }
        if !stripping_steam.traces().is_empty() {
            return Err(SteamTraceInventory);
        }
        let amine_nmol = nmol(rich_solvent, spec.amine)?;
        let steam_supplied_nmol = nmol(stripping_steam, spec.water)?;
        for (component, actual_nmol, maximum_nmol) in [
            (spec.amine, amine_nmol, spec.maximum_amine_nmol),
            (spec.water, steam_supplied_nmol, spec.maximum_steam_nmol),
        ] {
            if actual_nmol > maximum_nmol {
                return Err(CapacityExceeded {
                    component,
                    actual_nmol,
                    maximum_nmol,
                });
            }
        }
        let steam_required_nmol = (u128::from(amine_nmol)
            * u128::from(spec.steam_requirement.steam_parts))
        .div_ceil(u128::from(spec.steam_requirement.amine_parts));
        let supplied = u128::from(steam_supplied_nmol);
        let steam_fraction = if steam_required_nmol == 0 {
            0.0
        } else {
            supplied.min(steam_required_nmol) as f64 / steam_required_nmol as f64
        };
        let mut acids = Vec::new();
        let mut transfers = BTreeMap::new();
        let mut any_removable = false;
        for (&component, target) in &spec.acid_targets {
            let inlet_nmol = nmol(rich_solvent, component)?;
            if amine_nmol == 0 && inlet_nmol != 0 {
                return Err(AcidWithoutAmine);
            }
            let target_numerator = u128::from(amine_nmol) * u128::from(target.acid_parts);
            let target_lean_nmol = target_numerator.div_ceil(u128::from(target.amine_parts));
            let removable = u128::from(inlet_nmol).saturating_sub(target_lean_nmol);
            any_removable |= removable != 0;
            // The product fits u128: removable and the supplied inventory
            // are independently at most u64::MAX. If steam demand is larger,
            // min(supplied, demand) still has that same bound.
            let scaled = if steam_required_nmol == 0 {
                0
            } else {
                removable * supplied.min(steam_required_nmol) / steam_required_nmol
            };
            let removed_nmol = u64::try_from(scaled / 1000 * 1000).map_err(|_| Overflow)?;
            transfers.insert(component, removed_nmol);
            acids.push(RegeneratedAcid {
                component,
                inlet_nmol,
                target_lean_nmol,
                lean_nmol: 0,
                removed_nmol: 0,
                target_loading: target.acid_parts as f64 / target.amine_parts as f64,
                achieved_loading: 0.0,
                target_met: false,
                grain_residual_nmol: u64::try_from(scaled % 1000).map_err(|_| Overflow)?,
            });
        }
        let mut routes = Vec::new();
        for &component in rich_solvent.rows().keys() {
            let removed = transfers.get(&component).copied().unwrap_or(0);
            let weights = if removed == 0 {
                Draw::AtmosphericResidue.exclusive()
            } else {
                let retained = nmol(rich_solvent, component)?
                    .checked_sub(removed)
                    .ok_or(Overflow)?;
                let mut weights = [0; 7];
                weights[Draw::OffGas as usize] = removed;
                weights[Draw::AtmosphericResidue as usize] = retained;
                weights
            };
            routes.push((FeedAccount::Component(component), weights));
        }
        for &trace in rich_solvent.traces().keys() {
            if let TraceAccount::OrganicChlorine(component) = trace {
                return Err(NonMolecularComponent(component));
            }
            routes.push((
                FeedAccount::FreeTrace(trace),
                Draw::AtmosphericResidue.exclusive(),
            ));
        }
        let split = CutCard::new(layout, routes)
            .map_err(Route)?
            .run(layout, rich_solvent)
            .map_err(Route)?;
        let [stripped, _, _, _, _, lean_solvent, _] = split.streams;
        let acid_gas = StreamInventory::mix(layout, &[stripped, stripping_steam.clone()])
            .map_err(Inventory)?;
        let mut total_acid_removed_nmol = 0u128;
        for acid in &mut acids {
            // Reports come from the produced inventories, not a second
            // rounded evaluation of the response law.
            acid.lean_nmol = nmol(&lean_solvent, acid.component)?;
            acid.removed_nmol = nmol(&acid_gas, acid.component)?;
            let target = spec.acid_targets[&acid.component];
            acid.target_met = u128::from(acid.lean_nmol) * u128::from(target.amine_parts)
                <= u128::from(amine_nmol) * u128::from(target.acid_parts);
            acid.achieved_loading = if amine_nmol == 0 {
                0.0
            } else {
                acid.lean_nmol as f64 / amine_nmol as f64
            };
            total_acid_removed_nmol = total_acid_removed_nmol
                .checked_add(u128::from(acid.removed_nmol))
                .ok_or(Overflow)?;
        }
        Ok(AmineRegeneratorProducts {
            lean_solvent,
            acid_gas,
            acids,
            report: AmineRegeneratorReport {
                amine_nmol,
                steam_supplied_nmol,
                steam_required_nmol,
                steam_fraction,
                steam_limited: any_removable && supplied < steam_required_nmol,
                total_acid_removed_nmol,
                scope: HostScope::OneHost,
            },
            receipts: split.receipts,
        })
    }
}
