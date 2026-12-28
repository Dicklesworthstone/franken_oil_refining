//! Characterized, finite-stage acid-gas contact with a loaded amine solvent.
//!
//! This provisional L1 model uses the explicitly declared linear equilibrium
//! `Y_i = m_i * alpha_i`: Y is acid moles per mole of non-acid carrier gas,
//! and alpha is acid moles per mole of active amine. These are mole ratios,
//! not gas mole fractions. Nonvolatile solvent and nonabsorbing gas carriers
//! remain in their inlet phases. Actual outlet mole fractions are calculated
//! after the same transfer has changed both inventories.
//!
//! The loaded-solvent Kremser law selects each unconstrained transfer. A shared
//! loading ceiling reduces positive uptake proportionally, after accounting
//! for actual desorption. This is one declared competitive-capacity model,
//! not electrolyte speciation or a qualified amine thermodynamic package.
//! Transfers settle in whole micromoles; every original nanomole carry remains
//! accounted for. Float model generation is OneHost, while material accounting
//! is exact. No external plant calibration or bead qualification is implied.
//!
//! The line's slopes are the caller's. [`equilibrium`], [`contactor`] and [`stripper`] hold a second model whose constants are
//! fitted to published measurements and which is compared with working plants.

pub mod contactor;
pub mod equilibrium;
pub(crate) mod material;
pub mod moving;
pub mod stripper;

use crate::cdu::CutError;
use crate::kremser::{KremserError, absorbed_fraction};
use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_basis::{ExactApportioner, RecipientWeight};
use forl_stream::{
    ComponentIx, ComponentKind, ComponentLayout, InventoryError, SplitError, StreamInventory,
};
use forl_types::{Digest32, Encoder};
use std::collections::{BTreeMap, BTreeSet};

/// Exact total H2S + CO2 capacity per mole of active amine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoadingLimit {
    pub acid_parts: u64,
    pub amine_parts: u64,
}

#[derive(Clone, Debug)]
pub struct AmineSpecification {
    pub amine: ComponentIx,
    /// Exact state at which every supplied slope and loading ceiling applies.
    /// No temperature or pressure interpolation is inferred.
    pub temperature_k: f64,
    pub pressure_pa: f64,
    /// H2S and/or CO2 components mapped to m_i in Y_i = m_i * alpha_i.
    /// Slopes are evaluated at the card's operating temperature and pressure.
    pub acid_equilibria: BTreeMap<ComponentIx, f64>,
    pub gas_carriers: BTreeSet<ComponentIx>,
    /// Nonvolatile liquid carriers, e.g. water. The amine is admitted separately.
    pub liquid_carriers: BTreeSet<ComponentIx>,
    pub theoretical_stages: u16,
    pub maximum_loading: LoadingLimit,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AmineError {
    InvalidSpecification,
    UnknownComponent(ComponentIx),
    NonMolecularComponent(ComponentIx),
    InvalidAcidSpecies(ComponentIx),
    OverlappingRoles(ComponentIx),
    UnexpectedGasComponent(ComponentIx),
    UnexpectedLiquidComponent(ComponentIx),
    LayoutMismatch,
    MolecularAmountOutOfRange(ComponentIx),
    MissingGasCarrier,
    AcidWithoutAmine,
    LeanLoadingExceeded {
        acid_nmol: u128,
        capacity_nmol: u128,
    },
    NumericalRange,
    Overflow,
    Apportionment(ApportionmentError),
    Inventory(InventoryError),
    Route(CutError),
    Kremser(KremserError),
}

impl AmineError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSpecification
            | Self::UnknownComponent(_)
            | Self::NonMolecularComponent(_)
            | Self::InvalidAcidSpecies(_)
            | Self::OverlappingRoles(_) => Some(902),
            Self::UnexpectedGasComponent(_)
            | Self::UnexpectedLiquidComponent(_)
            | Self::MolecularAmountOutOfRange(_)
            | Self::MissingGasCarrier
            | Self::AcidWithoutAmine
            | Self::LeanLoadingExceeded { .. }
            | Self::NumericalRange => Some(106),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Apportionment(_)
            | Self::Route(CutError::Split(
                SplitError::Apportionment(_) | SplitError::Overflow | SplitError::InvalidAllocation,
            ))
            | Self::Route(CutError::Inventory(InventoryError::Overflow)) => Some(102),
            Self::Kremser(error) => error.refusal_code(),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Apportionment(_) | Self::Route(CutError::Split(SplitError::Apportionment(_))) => {
                Some(ApportionmentError::SUBCASE)
            }
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Apportionment(_) | Self::Route(CutError::Split(SplitError::Apportionment(_))) => {
                ApportionmentError::RAISED_BY
            }
            Self::Inventory(_) | Self::Route(CutError::Inventory(_) | CutError::Split(_)) => {
                "forl-stream"
            }
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for AmineError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for AmineError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmineLimit {
    NoContact,
    FiniteStages,
    LeanEndPinch,
    RichEndPinch,
    GasAvailability,
    SolventAcidAvailability,
    SharedLoadingCapacity,
}

#[derive(Debug)]
pub struct AcidGasTransfer {
    pub component: ComponentIx,
    /// Signed finite-stage target before the shared loading limit and grain.
    /// Positive means gas -> solvent; negative means desorption.
    pub requested_transfer_nmol: f64,
    pub transferred_nmol: i128,
    pub inlet_gas_nmol: u64,
    pub inlet_lean_nmol: u64,
    pub outlet_gas_nmol: u128,
    pub outlet_rich_nmol: u128,
    pub inlet_mole_fraction: f64,
    pub outlet_mole_fraction: f64,
    pub lean_loading: f64,
    pub rich_loading: f64,
    pub limit: AmineLimit,
}

#[derive(Debug)]
pub struct AmineProducts {
    pub sweet_gas: StreamInventory,
    pub rich_solvent: StreamInventory,
    pub transfers: Vec<AcidGasTransfer>,
    pub gas_inlet_nmol: u128,
    pub gas_outlet_nmol: u128,
    pub amine_nmol: u64,
    pub capacity_nmol: u128,
    pub lean_loading: f64,
    pub rich_loading: f64,
    pub capacity_limited: bool,
    pub contact_active: bool,
    pub receipts: Vec<ApportionmentReceipt>,
}

#[derive(Clone, Debug)]
pub struct AmineCard {
    layout: Digest32,
    specification: AmineSpecification,
    identity: Digest32,
}

#[derive(Debug)]
struct Target {
    component: ComponentIx,
    gas_nmol: u64,
    lean_nmol: u64,
    requested_nmol: f64,
    absorbed_umol: u64,
    desorbed_umol: u64,
    limit: AmineLimit,
}

fn molecular_kind(layout: &ComponentLayout, ix: ComponentIx) -> Result<&[(u8, u16)], AmineError> {
    let Some((_, kind)) = layout
        .slots()
        .iter()
        .find(|(component, _)| *component == ix)
    else {
        return Err(AmineError::UnknownComponent(ix));
    };
    match kind {
        ComponentKind::DefinedSpecies { atoms, .. } => Ok(atoms),
        _ => Err(AmineError::NonMolecularComponent(ix)),
    }
}

impl AmineCard {
    pub fn new(
        layout: &ComponentLayout,
        mut specification: AmineSpecification,
    ) -> Result<Self, AmineError> {
        use AmineError::*;
        if specification.acid_equilibria.is_empty()
            || specification.maximum_loading.amine_parts == 0
            || !specification.temperature_k.is_finite()
            || specification.temperature_k <= 0.0
            || !specification.pressure_pa.is_finite()
            || specification.pressure_pa <= 0.0
        {
            return Err(InvalidSpecification);
        }
        let mut roles = BTreeSet::new();
        roles.insert(specification.amine);
        molecular_kind(layout, specification.amine)?;
        for (&component, &slope) in &specification.acid_equilibria {
            let atoms = molecular_kind(layout, component)?;
            if atoms != [(1, 2), (16, 1)] && atoms != [(6, 1), (8, 2)] {
                return Err(InvalidAcidSpecies(component));
            }
            if !slope.is_finite() || slope < 0.0 {
                return Err(InvalidSpecification);
            }
            if !roles.insert(component) {
                return Err(OverlappingRoles(component));
            }
        }
        for &component in specification
            .gas_carriers
            .iter()
            .chain(&specification.liquid_carriers)
        {
            molecular_kind(layout, component)?;
            if !roles.insert(component) {
                return Err(OverlappingRoles(component));
            }
        }
        // Equivalent rational capacity declarations have one identity.
        let (mut a, mut b) = (
            specification.maximum_loading.acid_parts,
            specification.maximum_loading.amine_parts,
        );
        while b != 0 {
            (a, b) = (b, a % b);
        }
        specification.maximum_loading.acid_parts /= a;
        specification.maximum_loading.amine_parts /= a;
        let mut bytes = Encoder::new();
        bytes.field(layout.digest().as_bytes());
        bytes.field(b"linear-acid-free-gas-ratio-per-amine-loading");
        bytes.field(b"loaded-kremser-proportional-positive-shared-capacity-umol-settlement");
        bytes.field(&specification.amine.0.to_le_bytes());
        bytes.field(&specification.temperature_k.to_bits().to_le_bytes());
        bytes.field(&specification.pressure_pa.to_bits().to_le_bytes());
        bytes.field(&(specification.acid_equilibria.len() as u64).to_le_bytes());
        for (ix, slope) in &specification.acid_equilibria {
            bytes.field(&ix.0.to_le_bytes());
            bytes.field(&slope.to_bits().to_le_bytes());
        }
        for roster in [&specification.gas_carriers, &specification.liquid_carriers] {
            bytes.field(&(roster.len() as u64).to_le_bytes());
            for component in roster {
                bytes.field(&component.0.to_le_bytes());
            }
        }
        bytes.field(&specification.theoretical_stages.to_le_bytes());
        bytes.field(&specification.maximum_loading.acid_parts.to_le_bytes());
        bytes.field(&specification.maximum_loading.amine_parts.to_le_bytes());
        let identity = Digest32::of("forl.amine-card.provisional.v1", &bytes.into_bytes());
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

    /// Every non-acid row must have an explicitly declared phase role. Free
    /// trace accounts stay in their original phase; this model does not infer
    /// a solvent distribution coefficient for uncharacterized contaminants.
    pub fn run(
        &self,
        layout: &ComponentLayout,
        gas: &StreamInventory,
        lean: &StreamInventory,
    ) -> Result<AmineProducts, AmineError> {
        use AmineError::*;
        let spec = &self.specification;
        if layout.digest() != self.layout
            || gas.layout_digest() != self.layout
            || lean.layout_digest() != self.layout
        {
            return Err(LayoutMismatch);
        }
        for &component in gas.rows().keys() {
            if !spec.gas_carriers.contains(&component)
                && !spec.acid_equilibria.contains_key(&component)
            {
                return Err(UnexpectedGasComponent(component));
            }
        }
        for &component in lean.rows().keys() {
            if component != spec.amine
                && !spec.liquid_carriers.contains(&component)
                && !spec.acid_equilibria.contains_key(&component)
            {
                return Err(UnexpectedLiquidComponent(component));
            }
        }
        let amine_nmol = material::amount_nmol(lean, spec.amine)?;
        let carrier_nmol = spec.gas_carriers.iter().try_fold(0u128, |sum, &ix| {
            sum.checked_add(u128::from(material::amount_nmol(gas, ix)?))
                .ok_or(Overflow)
        })?;
        let mut lean_acid_nmol = 0u128;
        let mut gas_acid_nmol = 0u128;
        let mut targets = Vec::new();
        for &component in spec.acid_equilibria.keys() {
            let gas_nmol = material::amount_nmol(gas, component)?;
            let lean_nmol = material::amount_nmol(lean, component)?;
            lean_acid_nmol = lean_acid_nmol
                .checked_add(u128::from(lean_nmol))
                .ok_or(Overflow)?;
            gas_acid_nmol = gas_acid_nmol
                .checked_add(u128::from(gas_nmol))
                .ok_or(Overflow)?;
            targets.push(Target {
                component,
                gas_nmol,
                lean_nmol,
                requested_nmol: 0.0,
                absorbed_umol: 0,
                desorbed_umol: 0,
                limit: AmineLimit::NoContact,
            });
        }
        let capacity_nmol = u128::from(amine_nmol)
            .checked_mul(u128::from(spec.maximum_loading.acid_parts))
            .ok_or(Overflow)?
            / u128::from(spec.maximum_loading.amine_parts);
        if amine_nmol == 0 && lean_acid_nmol != 0 {
            return Err(AcidWithoutAmine);
        }
        if lean_acid_nmol > capacity_nmol {
            return Err(LeanLoadingExceeded {
                acid_nmol: lean_acid_nmol,
                capacity_nmol,
            });
        }
        let contact_active = amine_nmol != 0 && carrier_nmol != 0 && spec.theoretical_stages != 0;
        if amine_nmol != 0
            && spec.theoretical_stages != 0
            && carrier_nmol == 0
            && gas_acid_nmol != 0
        {
            // The constant non-acid-carrier model does not cover neat acid gas.
            return Err(MissingGasCarrier);
        }
        if contact_active {
            for target in &mut targets {
                let m = spec.acid_equilibria[&target.component];
                let fraction = absorbed_fraction(
                    spec.theoretical_stages,
                    amine_nmol as f64,
                    carrier_nmol as f64,
                    m,
                )
                .map_err(Kremser)?;
                let equilibrium_amount =
                    (target.lean_nmol as f64 / amine_nmol as f64) * m * carrier_nmol as f64;
                let driving = target.gas_nmol as f64 - equilibrium_amount;
                let mut requested = fraction * driving;
                if !requested.is_finite() || !driving.is_finite() {
                    return Err(NumericalRange);
                }
                target.limit = AmineLimit::FiniteStages;
                // Kremser obeys both pinch bounds analytically. Apply the
                // same bounds explicitly before quantization to contain float
                // edge error without moving any physical account independently.
                let rich_limit = if m == 0.0 {
                    f64::INFINITY
                } else {
                    (target.gas_nmol as f64 / carrier_nmol as f64) / m * amine_nmol as f64
                        - target.lean_nmol as f64
                };
                if requested >= 0.0 {
                    for (bound, limit) in [
                        (target.gas_nmol as f64, AmineLimit::GasAvailability),
                        (driving.max(0.0), AmineLimit::LeanEndPinch),
                        (rich_limit.max(0.0), AmineLimit::RichEndPinch),
                    ] {
                        if requested >= bound {
                            requested = bound;
                            target.limit = limit;
                        }
                    }
                    target.absorbed_umol =
                        ((requested / 1000.0).floor() as u64).min(target.gas_nmol / 1000);
                } else {
                    for (bound, limit) in [
                        (
                            -(target.lean_nmol as f64),
                            AmineLimit::SolventAcidAvailability,
                        ),
                        (driving.min(0.0), AmineLimit::LeanEndPinch),
                        (rich_limit.min(0.0), AmineLimit::RichEndPinch),
                    ] {
                        if requested <= bound {
                            requested = bound;
                            target.limit = limit;
                        }
                    }
                    target.desorbed_umol =
                        ((-requested / 1000.0).floor() as u64).min(target.lean_nmol / 1000);
                }
                target.requested_nmol = requested;
            }
        }
        let desorbed_umol: u128 = targets.iter().map(|t| u128::from(t.desorbed_umol)).sum();
        let requested_umol: u128 = targets.iter().map(|t| u128::from(t.absorbed_umol)).sum();
        let available_umol = (capacity_nmol - lean_acid_nmol)
            .checked_add(desorbed_umol.checked_mul(1000).ok_or(Overflow)?)
            .ok_or(Overflow)?
            / 1000;
        let capacity_limited = requested_umol > available_umol;
        let mut receipts = Vec::new();
        if capacity_limited {
            let recipients: Vec<_> = targets
                .iter()
                .map(|target| RecipientWeight {
                    component: target.component,
                    weight: target.absorbed_umol,
                })
                .collect();
            let mut binding = Encoder::new();
            binding.field(self.identity.as_bytes());
            binding.field(gas.digest().as_bytes());
            binding.field(lean.digest().as_bytes());
            let allocation = IntegerApportioner
                .apportion(
                    Digest32::of(
                        "forl.amine-capacity-allocation.provisional.v1",
                        &binding.into_bytes(),
                    ),
                    i128::try_from(available_umol).map_err(|_| Overflow)?,
                    &recipients,
                )
                .map_err(Apportionment)?;
            for (target, &amount) in targets.iter_mut().zip(allocation.amounts.iter()) {
                let amount = u64::try_from(amount).map_err(|_| Overflow)?;
                if amount < target.absorbed_umol {
                    target.limit = AmineLimit::SharedLoadingCapacity;
                }
                target.absorbed_umol = amount;
            }
            receipts.push(allocation.receipt);
        }
        let absorption = targets
            .iter()
            .map(|target| {
                (
                    target.component,
                    target.absorbed_umol.checked_mul(1000).ok_or(Overflow),
                )
            })
            .map(|(ix, amount)| amount.map(|amount| (ix, amount)))
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        let desorption = targets
            .iter()
            .map(|target| {
                (
                    target.component,
                    target.desorbed_umol.checked_mul(1000).ok_or(Overflow),
                )
            })
            .map(|(ix, amount)| amount.map(|amount| (ix, amount)))
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        let (gas_retained, absorbed, gas_receipts) = material::partition(layout, gas, &absorption)?;
        let (lean_retained, stripped, lean_receipts) =
            material::partition(layout, lean, &desorption)?;
        receipts.extend(gas_receipts);
        receipts.extend(lean_receipts);
        let sweet_gas =
            StreamInventory::mix(layout, &[gas_retained, stripped]).map_err(Inventory)?;
        let rich_solvent =
            StreamInventory::mix(layout, &[lean_retained, absorbed]).map_err(Inventory)?;
        let gas_inlet_nmol = carrier_nmol.checked_add(gas_acid_nmol).ok_or(Overflow)?;
        let mut gas_outlet_nmol = carrier_nmol;
        let mut rich_acid_nmol = 0u128;
        let mut transfers = Vec::new();
        for target in targets {
            // Read the returned inventories, not a second rounded model result.
            let out_gas = material::physical_nmol(&sweet_gas, target.component)?;
            let out_rich = material::physical_nmol(&rich_solvent, target.component)?;
            gas_outlet_nmol = gas_outlet_nmol.checked_add(out_gas).ok_or(Overflow)?;
            rich_acid_nmol = rich_acid_nmol.checked_add(out_rich).ok_or(Overflow)?;
            let transferred_nmol = i128::from(target.gas_nmol)
                .checked_sub(i128::try_from(out_gas).map_err(|_| Overflow)?)
                .ok_or(Overflow)?;
            transfers.push(AcidGasTransfer {
                component: target.component,
                requested_transfer_nmol: target.requested_nmol,
                transferred_nmol,
                inlet_gas_nmol: target.gas_nmol,
                inlet_lean_nmol: target.lean_nmol,
                outlet_gas_nmol: out_gas,
                outlet_rich_nmol: out_rich,
                inlet_mole_fraction: ratio(u128::from(target.gas_nmol), gas_inlet_nmol),
                outlet_mole_fraction: 0.0,
                lean_loading: ratio(u128::from(target.lean_nmol), u128::from(amine_nmol)),
                rich_loading: ratio(out_rich, u128::from(amine_nmol)),
                limit: target.limit,
            });
        }
        if rich_acid_nmol > capacity_nmol {
            return Err(NumericalRange);
        }
        for transfer in &mut transfers {
            transfer.outlet_mole_fraction = ratio(transfer.outlet_gas_nmol, gas_outlet_nmol);
        }
        Ok(AmineProducts {
            sweet_gas,
            rich_solvent,
            transfers,
            gas_inlet_nmol,
            gas_outlet_nmol,
            amine_nmol,
            capacity_nmol,
            lean_loading: ratio(lean_acid_nmol, u128::from(amine_nmol)),
            rich_loading: ratio(rich_acid_nmol, u128::from(amine_nmol)),
            capacity_limited,
            contact_active,
            receipts,
        })
    }
}

fn ratio(numerator: u128, denominator: u128) -> f64 {
    if denominator == 0 {
        0.0
    } else {
        numerator as f64 / denominator as f64
    }
}
