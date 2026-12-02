//! Exact characterized heating-value dispatch from real fuel inventories (§19.2).
//!
//! The supplied per-mole values state their HHV/LHV convention and enthalpy
//! reference explicitly. They guide material dispatch; they are never added
//! to stream enthalpy or credited as heat. Combustion, oxygen availability,
//! flue-gas formation, furnace efficiency and useful heat belong to the
//! consuming equipment. No heating data or natural-gas supply is inferred.
//!
//! Primary fuel is used before makeup. Each partial draw selects the smallest
//! point on the card's fraction grid whose ACTUAL apportioned heating value
//! meets the remaining request. This two-recipient allocation is monotone for
//! nonnegative heating values. A bounded integer search takes at most 64 steps;
//! final and predecessor projections add at most two splits. Only the actual
//! final allocation receipts are returned. All allocation uses the shared
//! exact apportioner at each species' existing whole-umol or signed-nmol grain.
//!
//! A coarse fraction grid or material grain can oversupply. Insufficient
//! physical stock leaves a reported unmet request. Zero-heating-value stock
//! alone cannot meet a request and stays surplus/unused. A requested zero
//! dispatches neither supply. These are material outcomes, not procurement
//! orders, demand satisfaction by clipping, burner-quality checks or permits.

use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_basis::{LayoutError, RecipientWeight};
use forl_stream::energy::{EnergyReferenceMismatch, EnthalpyReferenceId};
use forl_stream::{
    ComponentIx, ComponentLayout, InventoryError, MaterialAmount, SplitError, StreamInventory,
};
use forl_types::{Digest32, Encoder, HostScope};
use std::collections::BTreeMap;

/// Water-product convention of the caller's supplied heating values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeatingValueConvention {
    /// Lower heating value: combustion water is vapor at the reference state.
    Lower,
    /// Higher heating value: combustion water is liquid at the reference state.
    Higher,
}

/// Chemical heating value for one accounting interval, not stream enthalpy.
/// nmol * integer J/mol is exactly nJ; no float or energy rounding is used.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FuelEnergy {
    pub reference: EnthalpyReferenceId,
    pub convention: HeatingValueConvention,
    pub nanojoules: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuelGasSpecification {
    pub reference: EnthalpyReferenceId,
    pub convention: HeatingValueConvention,
    /// Every admitted component is a defined molecular species. Explicit zero
    /// entries admit carriers such as nitrogen, carbon dioxide or water.
    pub heating_values_j_per_mol: BTreeMap<ComponentIx, u64>,
    /// Candidate nonselective fractions are p / denominator, 0 <= p <= D.
    /// Actual species and energy deliveries can differ from that fraction.
    pub split_denominator: u64,
    /// Total molecules in each actual incoming supply per accounting interval,
    /// including carriers and signed carries. None declares no throughput cap.
    pub maximum_primary_nmol: Option<u128>,
    pub maximum_makeup_nmol: Option<u128>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FuelSupply {
    Primary,
    Makeup,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FuelGasError {
    InvalidSpecification,
    MolecularBinding(LayoutError),
    UnexpectedComponent(ComponentIx),
    TraceInventory,
    LayoutMismatch,
    InvalidDemand,
    Reference(EnergyReferenceMismatch),
    ConventionMismatch {
        expected: HeatingValueConvention,
        actual: HeatingValueConvention,
    },
    CapacityExceeded {
        supply: FuelSupply,
        actual_nmol: u128,
        maximum_nmol: u128,
    },
    Overflow,
    Inventory(InventoryError),
    Split(SplitError<ApportionmentError>),
}

impl FuelGasError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSpecification => Some(902),
            Self::MolecularBinding(error) => error.refusal_code().or(Some(902)),
            Self::UnexpectedComponent(_) | Self::TraceInventory | Self::LayoutMismatch => Some(106),
            Self::InvalidDemand => Some(110),
            Self::Reference(_) | Self::ConventionMismatch { .. } => Some(924),
            Self::CapacityExceeded { .. } => Some(111),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Split(
                SplitError::Apportionment(_) | SplitError::InvalidAllocation | SplitError::Overflow,
            ) => Some(102),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reference(_) | Self::ConventionMismatch { .. } => {
                Some(EnergyReferenceMismatch::SUBCASE)
            }
            Self::Split(SplitError::Apportionment(_)) => Some(ApportionmentError::SUBCASE),
            Self::MolecularBinding(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Split(SplitError::Apportionment(_)) => ApportionmentError::RAISED_BY,
            Self::MolecularBinding(_) => "forl-basis",
            Self::Inventory(_) | Self::Split(_) | Self::Reference(_) => "forl-stream",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for FuelGasError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for FuelGasError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FuelSupplyStatus {
    NoDemand,
    /// Actual delivered heating value meets or exceeds the request.
    Met,
    /// All available positive-heating-value supply was drawn, with a deficit.
    InsufficientSupply,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FuelDrawReport {
    pub selected_parts: u64,
    pub denominator: u64,
    pub available_nmol: u128,
    pub drawn_nmol: u128,
    pub available_nanojoules: i128,
    pub drawn_nanojoules: i128,
    /// For a partial draw, actual energy at (selected_parts - 1) / D.
    /// It is strictly below the remaining request. Its difference from the
    /// selected energy is a measured grid/grain bound, not an f64 estimate.
    /// None means zero demand, zero heating value or full-supply dispatch.
    pub previous_grid_nanojoules: Option<i128>,
    /// Integer bisection iterations only; never greater than 64.
    pub search_steps: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FuelGasReport {
    pub requested_nanojoules: i128,
    pub delivered_nanojoules: i128,
    pub unserved_nanojoules: i128,
    pub excess_nanojoules: i128,
    pub primary: FuelDrawReport,
    pub makeup: FuelDrawReport,
    pub status: FuelSupplyStatus,
    pub generation_scope: HostScope,
}

#[derive(Debug)]
pub struct FuelGasProducts {
    pub served_fuel: StreamInventory,
    pub primary_surplus: StreamInventory,
    pub unused_makeup: StreamInventory,
    /// Constituents of served_fuel, exposed so adapters can partition each
    /// source's actual enthalpy before mixing. These are not extra outlets.
    pub primary_draw: StreamInventory,
    pub makeup_draw: StreamInventory,
    pub report: FuelGasReport,
    pub receipts: Vec<ApportionmentReceipt>,
}

#[derive(Clone, Debug)]
pub struct FuelGasCard {
    layout: Digest32,
    specification: FuelGasSpecification,
    identity: Digest32,
}

#[derive(Clone, Copy)]
struct Value {
    nmol: u128,
    nanojoules: i128,
}

struct Draw {
    taken: StreamInventory,
    remaining: StreamInventory,
    report: FuelDrawReport,
    receipts: Vec<ApportionmentReceipt>,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl FuelGasCard {
    pub fn new(
        layout: &ComponentLayout,
        specification: FuelGasSpecification,
    ) -> Result<Self, FuelGasError> {
        if specification.split_denominator == 0
            || specification.heating_values_j_per_mol.is_empty()
            || specification
                .heating_values_j_per_mol
                .values()
                .all(|&value| value == 0)
        {
            return Err(FuelGasError::InvalidSpecification);
        }
        for &component in specification.heating_values_j_per_mol.keys() {
            layout
                .bind_species(component)
                .map_err(FuelGasError::MolecularBinding)?;
        }
        let mut bytes = Encoder::new();
        bytes.field(layout.digest().as_bytes());
        bytes.field(specification.reference.0.as_bytes());
        bytes.field(&[match specification.convention {
            HeatingValueConvention::Lower => 0,
            HeatingValueConvention::Higher => 1,
        }]);
        bytes.field(&specification.split_denominator.to_le_bytes());
        for limit in [
            specification.maximum_primary_nmol,
            specification.maximum_makeup_nmol,
        ] {
            bytes.field(&[u8::from(limit.is_some())]);
            if let Some(value) = limit {
                bytes.field(&value.to_le_bytes());
            }
        }
        bytes.field(&(specification.heating_values_j_per_mol.len() as u64).to_le_bytes());
        for (component, value) in &specification.heating_values_j_per_mol {
            bytes.field(&component.0.to_le_bytes());
            bytes.field(&value.to_le_bytes());
        }
        bytes.field(b"primary-first-two-recipient-native-grain-ceiling-grid-v1");
        let identity = Digest32::of("forl.fuel-gas-card.provisional.v1", &bytes.into_bytes());
        Ok(Self {
            layout: layout.digest(),
            specification,
            identity,
        })
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }

    pub fn configuration_digest(&self) -> Digest32 {
        self.identity
    }

    pub fn reference(&self) -> EnthalpyReferenceId {
        self.specification.reference
    }

    pub fn convention(&self) -> HeatingValueConvention {
        self.specification.convention
    }

    pub fn specification(&self) -> &FuelGasSpecification {
        &self.specification
    }

    pub fn validate_demand(&self, demand: FuelEnergy) -> Result<(), FuelGasError> {
        if demand.reference != self.reference() {
            return Err(FuelGasError::Reference(EnergyReferenceMismatch {
                expected: self.reference(),
                actual: demand.reference,
            }));
        }
        if demand.convention != self.convention() {
            return Err(FuelGasError::ConventionMismatch {
                expected: self.convention(),
                actual: demand.convention,
            });
        }
        if demand.nanojoules < 0 {
            return Err(FuelGasError::InvalidDemand);
        }
        Ok(())
    }

    pub fn heating_value(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
    ) -> Result<FuelEnergy, FuelGasError> {
        let value = self.value(layout, inventory)?;
        Ok(FuelEnergy {
            reference: self.reference(),
            convention: self.convention(),
            nanojoules: value.nanojoules,
        })
    }

    fn value(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
    ) -> Result<Value, FuelGasError> {
        if layout.digest() != self.layout || inventory.layout_digest() != self.layout {
            return Err(FuelGasError::LayoutMismatch);
        }
        if !inventory.traces().is_empty() {
            return Err(FuelGasError::TraceInventory);
        }
        let mut result = Value {
            nmol: 0,
            nanojoules: 0,
        };
        for (&component, amount) in inventory.rows() {
            let heat = *self
                .specification
                .heating_values_j_per_mol
                .get(&component)
                .ok_or(FuelGasError::UnexpectedComponent(component))?;
            let MaterialAmount::Species { umol, carry_nmol } = *amount else {
                return Err(FuelGasError::UnexpectedComponent(component));
            };
            let actual = i128::from(umol)
                .checked_mul(1000)
                .and_then(|value| value.checked_add(i128::from(carry_nmol)))
                .ok_or(FuelGasError::Overflow)?;
            let nmol = u128::try_from(actual).map_err(|_| FuelGasError::Overflow)?;
            result.nmol = result
                .nmol
                .checked_add(nmol)
                .ok_or(FuelGasError::Overflow)?;
            result.nanojoules = result
                .nanojoules
                .checked_add(
                    actual
                        .checked_mul(i128::from(heat))
                        .ok_or(FuelGasError::Overflow)?,
                )
                .ok_or(FuelGasError::Overflow)?;
        }
        Ok(result)
    }

    fn project(
        &self,
        layout: &ComponentLayout,
        supply: &StreamInventory,
        parts: u64,
    ) -> Result<
        (
            StreamInventory,
            StreamInventory,
            Value,
            Vec<ApportionmentReceipt>,
        ),
        FuelGasError,
    > {
        let denominator = self.specification.split_denominator;
        let divisor = gcd(parts, denominator);
        // Reduce equivalent weights, including 0/D and D/D, before the shared
        // checked product. This does not alter quotas, remainders or tie order.
        let recipients = [
            RecipientWeight {
                component: ComponentIx(0),
                weight: parts / divisor,
            },
            RecipientWeight {
                component: ComponentIx(1),
                weight: (denominator - parts) / divisor,
            },
        ];
        let split = supply
            .split(&IntegerApportioner, &recipients)
            .map_err(FuelGasError::Split)?;
        let [(_, taken), (_, remaining)]: [_; 2] = split
            .children
            .try_into()
            .map_err(|_| FuelGasError::Split(SplitError::InvalidAllocation))?;
        let value = self.value(layout, &taken)?;
        Ok((taken, remaining, value, split.receipts))
    }

    fn draw(
        &self,
        layout: &ComponentLayout,
        supply: &StreamInventory,
        available: Value,
        requested: i128,
    ) -> Result<Draw, FuelGasError> {
        let denominator = self.specification.split_denominator;
        let mut search_steps = 0;
        let mut partial = false;
        let selected_parts = if requested == 0 || available.nanojoules == 0 {
            0
        } else if requested >= available.nanojoules {
            denominator
        } else {
            partial = true;
            let (mut low, mut high) = (0, denominator);
            while low < high {
                let middle = low + (high - low) / 2;
                let (_, _, value, _) = self.project(layout, supply, middle)?;
                search_steps += 1;
                if value.nanojoules >= requested {
                    high = middle;
                } else {
                    low = middle + 1;
                }
            }
            low
        };
        let (taken, remaining, value, receipts) = self.project(layout, supply, selected_parts)?;
        let previous_grid_nanojoules = if partial {
            let (_, _, previous, _) = self.project(layout, supply, selected_parts - 1)?;
            Some(previous.nanojoules)
        } else {
            None
        };
        Ok(Draw {
            taken,
            remaining,
            report: FuelDrawReport {
                selected_parts,
                denominator,
                available_nmol: available.nmol,
                drawn_nmol: value.nmol,
                available_nanojoules: available.nanojoules,
                drawn_nanojoules: value.nanojoules,
                previous_grid_nanojoules,
                search_steps,
            },
            receipts,
        })
    }

    pub fn run(
        &self,
        layout: &ComponentLayout,
        primary: &StreamInventory,
        makeup: &StreamInventory,
        demand: FuelEnergy,
    ) -> Result<FuelGasProducts, FuelGasError> {
        self.validate_demand(demand)?;
        let primary_value = self.value(layout, primary)?;
        let makeup_value = self.value(layout, makeup)?;
        for (supply, actual, maximum) in [
            (
                FuelSupply::Primary,
                primary_value.nmol,
                self.specification.maximum_primary_nmol,
            ),
            (
                FuelSupply::Makeup,
                makeup_value.nmol,
                self.specification.maximum_makeup_nmol,
            ),
        ] {
            if let Some(maximum_nmol) = maximum
                && actual > maximum_nmol
            {
                return Err(FuelGasError::CapacityExceeded {
                    supply,
                    actual_nmol: actual,
                    maximum_nmol,
                });
            }
        }
        let first = self.draw(layout, primary, primary_value, demand.nanojoules)?;
        let remaining = (demand.nanojoules - first.report.drawn_nanojoules).max(0);
        let second = self.draw(layout, makeup, makeup_value, remaining)?;
        let served_fuel =
            StreamInventory::mix(layout, &[first.taken.clone(), second.taken.clone()])
                .map_err(FuelGasError::Inventory)?;
        let delivered = self.value(layout, &served_fuel)?.nanojoules;
        let unserved = (demand.nanojoules - delivered).max(0);
        let excess = (delivered - demand.nanojoules).max(0);
        let status = if demand.nanojoules == 0 {
            FuelSupplyStatus::NoDemand
        } else if unserved != 0 {
            FuelSupplyStatus::InsufficientSupply
        } else {
            FuelSupplyStatus::Met
        };
        let mut receipts = first.receipts;
        receipts.extend(second.receipts);
        Ok(FuelGasProducts {
            served_fuel,
            primary_surplus: first.remaining,
            unused_makeup: second.remaining,
            primary_draw: first.taken,
            makeup_draw: second.taken,
            report: FuelGasReport {
                requested_nanojoules: demand.nanojoules,
                delivered_nanojoules: delivered,
                unserved_nanojoules: unserved,
                excess_nanojoules: excess,
                primary: first.report,
                makeup: second.report,
                status,
                generation_scope: HostScope::OneHost,
            },
            receipts,
        })
    }
}
