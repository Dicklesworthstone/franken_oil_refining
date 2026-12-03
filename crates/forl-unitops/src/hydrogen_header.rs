//! Exact common-header hydrogen allocation from actual molecular inventories.
//!
//! Source pressures, rated H2 capacities and consumer priority are explicit.
//! Admitted sources mix before dispatch. Sources below header pressure remain
//! on unused outlets; no compression or purification is inferred. Each consumer
//! receives a nonselective draw checked against its actual integer purity.
//! Rated-capacity violations refuse 111; insufficient physical supply, purity
//! or pressure returns unmet demand while preserving all unused molecules.

use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_basis::{LayoutError, RecipientWeight};
use forl_stream::{
    ComponentIx, ComponentLayout, InventoryError, MaterialAmount, SplitError, StreamInventory,
};
use forl_types::{Digest32, Encoder, PassportId, UnitId};
use std::collections::BTreeSet;

/// A dimensionless exact lower bound, including equality at the limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HydrogenPurity {
    pub numerator: u32,
    pub denominator: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HydrogenComposition {
    pub hydrogen_nmol: u128,
    pub total_nmol: u128,
}

impl HydrogenComposition {
    /// Empty gas has no defined purity. Compare exact amounts, including carries.
    pub fn meets(self, minimum: HydrogenPurity) -> Result<bool, HydrogenHeaderError> {
        if minimum.denominator == 0
            || minimum.numerator > minimum.denominator
            || self.hydrogen_nmol > self.total_nmol
        {
            return Err(HydrogenHeaderError::InvalidSpecification);
        }
        if self.total_nmol == 0 {
            return Ok(false);
        }
        let hydrogen = self
            .hydrogen_nmol
            .checked_mul(u128::from(minimum.denominator))
            .ok_or(HydrogenHeaderError::Overflow)?;
        let required = self
            .total_nmol
            .checked_mul(u128::from(minimum.numerator))
            .ok_or(HydrogenHeaderError::Overflow)?;
        Ok(hydrogen >= required)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HydrogenSource {
    pub unit: UnitId,
    /// H2 per accounting interval, not a guaranteed supply or total gas flow.
    pub maximum_hydrogen_nmol: u128,
    pub pressure_pa: u64,
    pub capacity_passport: PassportId,
    pub pressure_passport: PassportId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HydrogenConsumer {
    pub unit: UnitId,
    pub minimum_purity: HydrogenPurity,
    pub minimum_pressure_pa: u64,
    pub purity_passport: PassportId,
    pub pressure_passport: PassportId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HydrogenHeaderSpecification {
    pub hydrogen: ComponentIx,
    /// Every admitted component must be a defined molecular species.
    pub admitted_species: BTreeSet<ComponentIx>,
    pub pressure_pa: u64,
    /// Candidate nonselective fractions p/D, 0 <= p <= D.
    pub split_denominator: u64,
    /// Actual available supply, distinct from source nameplate capacity.
    pub availability_passport: PassportId,
    /// Physical inlet and unused-source outlet order.
    pub sources: Vec<HydrogenSource>,
    /// Priority order, bound into the card identity.
    pub consumers: Vec<HydrogenConsumer>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum HydrogenHeaderError {
    InvalidSpecification,
    MolecularBinding(LayoutError),
    WrongHydrogenSpecies(ComponentIx),
    UnexpectedComponent(ComponentIx),
    TraceInventory,
    LayoutMismatch,
    InputCount {
        expected: usize,
        actual: usize,
    },
    RequestCount {
        expected: usize,
        actual: usize,
    },
    SourceCapacityExceeded {
        source: UnitId,
        passport: PassportId,
        actual_nmol: u128,
        maximum_nmol: u128,
    },
    RequestCapacityExceeded {
        requested_nmol: u128,
        maximum_nmol: u128,
        passports: Vec<PassportId>,
    },
    Overflow,
    Inventory(InventoryError),
    Split(SplitError<ApportionmentError>),
}

impl HydrogenHeaderError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSpecification
            | Self::WrongHydrogenSpecies(_)
            | Self::InputCount { .. }
            | Self::RequestCount { .. } => Some(902),
            Self::MolecularBinding(error) => error.refusal_code().or(Some(902)),
            Self::UnexpectedComponent(_) | Self::TraceInventory | Self::LayoutMismatch => Some(106),
            Self::SourceCapacityExceeded { .. } | Self::RequestCapacityExceeded { .. } => Some(111),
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
            Self::Split(SplitError::Apportionment(_)) => Some(ApportionmentError::SUBCASE),
            Self::MolecularBinding(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Split(SplitError::Apportionment(_)) => ApportionmentError::RAISED_BY,
            Self::MolecularBinding(_) => "forl-basis",
            Self::Inventory(_) | Self::Split(_) => "forl-stream",
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for HydrogenHeaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for HydrogenHeaderError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HydrogenDeliveryStatus {
    NoDemand,
    Met,
    SupplyLimited,
    PurityLimited,
    PressureLimited,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HydrogenSourceReport {
    pub source: UnitId,
    pub composition: HydrogenComposition,
    pub admitted_to_header: bool,
    pub binding_passport: Option<PassportId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HydrogenDeliveryReport {
    pub consumer: UnitId,
    pub requested_hydrogen_nmol: u128,
    pub delivered: HydrogenComposition,
    pub unserved_hydrogen_nmol: u128,
    /// Coarse allocation grain may oversupply; the excess stays real material.
    pub excess_hydrogen_nmol: u128,
    pub available_before: HydrogenComposition,
    pub selected_parts: u64,
    pub denominator: u64,
    pub status: HydrogenDeliveryStatus,
    pub binding_passport: Option<PassportId>,
}

#[derive(Debug)]
pub struct HydrogenHeaderProducts {
    /// One actual product per consumer, in priority order.
    pub deliveries: Vec<StreamInventory>,
    pub surplus: StreamInventory,
    /// One per source: empty for admitted sources, unchanged otherwise.
    pub unused_sources: Vec<StreamInventory>,
    pub mixed_composition: HydrogenComposition,
    pub sources: Vec<HydrogenSourceReport>,
    pub consumers: Vec<HydrogenDeliveryReport>,
    pub receipts: Vec<ApportionmentReceipt>,
}

#[derive(Debug)]
pub struct HydrogenHeaderCard {
    layout: Digest32,
    specification: HydrogenHeaderSpecification,
    digest: Digest32,
    rated_hydrogen_nmol: u128,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl HydrogenHeaderCard {
    pub fn new(
        layout: &ComponentLayout,
        specification: HydrogenHeaderSpecification,
    ) -> Result<Self, HydrogenHeaderError> {
        use HydrogenHeaderError::*;
        let spec = &specification;
        if spec.pressure_pa == 0
            || spec.split_denominator == 0
            || spec.sources.is_empty()
            || spec.consumers.is_empty()
            || !spec.admitted_species.contains(&spec.hydrogen)
            || spec.sources.iter().any(|source| source.pressure_pa == 0)
            || spec.consumers.iter().any(|consumer| {
                consumer.minimum_pressure_pa == 0
                    || consumer.minimum_purity.denominator == 0
                    || consumer.minimum_purity.numerator > consumer.minimum_purity.denominator
            })
        {
            return Err(InvalidSpecification);
        }
        let sources: BTreeSet<_> = spec.sources.iter().map(|source| &source.unit).collect();
        let consumers: BTreeSet<_> = spec
            .consumers
            .iter()
            .map(|consumer| &consumer.unit)
            .collect();
        if sources.len() != spec.sources.len() || consumers.len() != spec.consumers.len() {
            return Err(InvalidSpecification);
        }
        for &component in &spec.admitted_species {
            let species = layout.bind_species(component).map_err(MolecularBinding)?;
            let is_hydrogen_formula = species.atoms.as_ref() == &[(1u8, 2u16)][..];
            if component == spec.hydrogen
                && (species.species.as_str() != "H2" || !is_hydrogen_formula)
            {
                return Err(WrongHydrogenSpecies(component));
            }
            if component != spec.hydrogen
                && (species.species.as_str() == "H2" || is_hydrogen_formula)
            {
                return Err(WrongHydrogenSpecies(component));
            }
        }
        let rated_hydrogen_nmol = spec.sources.iter().try_fold(0u128, |total, source| {
            total
                .checked_add(source.maximum_hydrogen_nmol)
                .ok_or(Overflow)
        })?;
        let mut bytes = Encoder::new();
        bytes.field(layout.digest().as_bytes());
        bytes.field(&spec.hydrogen.0.to_le_bytes());
        bytes.field(&spec.pressure_pa.to_le_bytes());
        bytes.field(&spec.split_denominator.to_le_bytes());
        bytes.field(spec.availability_passport.as_str().as_bytes());
        bytes.field(&(spec.admitted_species.len() as u64).to_le_bytes());
        for component in &spec.admitted_species {
            bytes.field(&component.0.to_le_bytes());
        }
        bytes.field(&(spec.sources.len() as u64).to_le_bytes());
        for source in &spec.sources {
            bytes.field(source.unit.as_str().as_bytes());
            bytes.field(&source.maximum_hydrogen_nmol.to_le_bytes());
            bytes.field(&source.pressure_pa.to_le_bytes());
            bytes.field(source.capacity_passport.as_str().as_bytes());
            bytes.field(source.pressure_passport.as_str().as_bytes());
        }
        bytes.field(&(spec.consumers.len() as u64).to_le_bytes());
        for consumer in &spec.consumers {
            bytes.field(consumer.unit.as_str().as_bytes());
            bytes.field(&consumer.minimum_purity.numerator.to_le_bytes());
            bytes.field(&consumer.minimum_purity.denominator.to_le_bytes());
            bytes.field(&consumer.minimum_pressure_pa.to_le_bytes());
            bytes.field(consumer.purity_passport.as_str().as_bytes());
            bytes.field(consumer.pressure_passport.as_str().as_bytes());
        }
        Ok(Self {
            layout: layout.digest(),
            specification,
            digest: Digest32::of("forl.hydrogen-header.provisional.v1", &bytes.into_bytes()),
            rated_hydrogen_nmol,
        })
    }

    pub fn specification(&self) -> &HydrogenHeaderSpecification {
        &self.specification
    }

    pub fn configuration_digest(&self) -> Digest32 {
        self.digest
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }

    pub fn validate_requests(&self, requests_nmol: &[u128]) -> Result<(), HydrogenHeaderError> {
        use HydrogenHeaderError::*;
        if requests_nmol.len() != self.specification.consumers.len() {
            return Err(RequestCount {
                expected: self.specification.consumers.len(),
                actual: requests_nmol.len(),
            });
        }
        let requested_nmol = requests_nmol.iter().try_fold(0u128, |total, &request| {
            total.checked_add(request).ok_or(Overflow)
        })?;
        if requested_nmol > self.rated_hydrogen_nmol {
            return Err(RequestCapacityExceeded {
                requested_nmol,
                maximum_nmol: self.rated_hydrogen_nmol,
                passports: self
                    .specification
                    .sources
                    .iter()
                    .map(|source| source.capacity_passport.clone())
                    .collect(),
            });
        }
        Ok(())
    }

    pub fn composition(
        &self,
        layout: &ComponentLayout,
        inventory: &StreamInventory,
    ) -> Result<HydrogenComposition, HydrogenHeaderError> {
        use HydrogenHeaderError::*;
        if layout.digest() != self.layout || inventory.layout_digest() != self.layout {
            return Err(LayoutMismatch);
        }
        if !inventory.traces().is_empty() {
            return Err(TraceInventory);
        }
        let mut result = HydrogenComposition::default();
        for (&component, amount) in inventory.rows() {
            if !self.specification.admitted_species.contains(&component) {
                return Err(UnexpectedComponent(component));
            }
            let MaterialAmount::Species { umol, carry_nmol } = *amount else {
                return Err(UnexpectedComponent(component));
            };
            let amount = u128::try_from(i128::from(umol) * 1000 + i128::from(carry_nmol))
                .map_err(|_| Overflow)?;
            result.total_nmol = result.total_nmol.checked_add(amount).ok_or(Overflow)?;
            if component == self.specification.hydrogen {
                result.hydrogen_nmol = amount;
            }
        }
        Ok(result)
    }

    fn project(
        &self,
        supply: &StreamInventory,
        parts: u64,
    ) -> Result<(StreamInventory, StreamInventory, Vec<ApportionmentReceipt>), HydrogenHeaderError>
    {
        let denominator = self.specification.split_denominator;
        let divisor = gcd(parts, denominator);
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
            .map_err(HydrogenHeaderError::Split)?;
        let [(_, taken), (_, remaining)]: [_; 2] = split
            .children
            .try_into()
            .map_err(|_| HydrogenHeaderError::Split(SplitError::InvalidAllocation))?;
        Ok((taken, remaining, split.receipts))
    }

    /// Smallest grid fraction whose actual H2 delivery meets the request.
    /// Two-recipient exact allocation is monotone. At most 64 trials and one
    /// final split are needed, independent of flow size.
    fn draw_parts(
        &self,
        layout: &ComponentLayout,
        supply: &StreamInventory,
        available: HydrogenComposition,
        requested_nmol: u128,
    ) -> Result<u64, HydrogenHeaderError> {
        if requested_nmol == 0 || available.hydrogen_nmol == 0 {
            return Ok(0);
        }
        let denominator = self.specification.split_denominator;
        if requested_nmol >= available.hydrogen_nmol {
            return Ok(denominator);
        }
        let (mut low, mut high) = (0, denominator);
        while low < high {
            let middle = low + (high - low) / 2;
            let (taken, _, _) = self.project(supply, middle)?;
            if self.composition(layout, &taken)?.hydrogen_nmol >= requested_nmol {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        Ok(low)
    }

    pub fn run(
        &self,
        layout: &ComponentLayout,
        supplies: &[StreamInventory],
        requests_nmol: &[u128],
    ) -> Result<HydrogenHeaderProducts, HydrogenHeaderError> {
        use HydrogenDeliveryStatus::*;
        use HydrogenHeaderError::*;
        self.validate_requests(requests_nmol)?;
        let spec = &self.specification;
        if supplies.len() != spec.sources.len() {
            return Err(InputCount {
                expected: spec.sources.len(),
                actual: supplies.len(),
            });
        }
        if layout.digest() != self.layout {
            return Err(LayoutMismatch);
        }
        let empty = StreamInventory::new(layout, [], []).map_err(Inventory)?;
        let mut admitted = Vec::new();
        let mut unused_sources = Vec::with_capacity(supplies.len());
        let mut sources = Vec::with_capacity(supplies.len());
        for (source, supply) in spec.sources.iter().zip(supplies) {
            let composition = self.composition(layout, supply)?;
            if composition.hydrogen_nmol > source.maximum_hydrogen_nmol {
                return Err(SourceCapacityExceeded {
                    source: source.unit.clone(),
                    passport: source.capacity_passport.clone(),
                    actual_nmol: composition.hydrogen_nmol,
                    maximum_nmol: source.maximum_hydrogen_nmol,
                });
            }
            let admitted_to_header = source.pressure_pa >= spec.pressure_pa;
            if admitted_to_header {
                admitted.push(supply.clone());
                unused_sources.push(empty.clone());
            } else {
                unused_sources.push(supply.clone());
            }
            sources.push(HydrogenSourceReport {
                source: source.unit.clone(),
                composition,
                admitted_to_header,
                binding_passport: (!admitted_to_header && composition.total_nmol != 0)
                    .then(|| source.pressure_passport.clone()),
            });
        }
        let mut remaining = if admitted.is_empty() {
            empty.clone()
        } else {
            StreamInventory::mix(layout, &admitted).map_err(Inventory)?
        };
        let mixed_composition = self.composition(layout, &remaining)?;
        let mut consumers = Vec::with_capacity(requests_nmol.len());
        let mut deliveries = Vec::with_capacity(requests_nmol.len());
        let mut receipts = Vec::new();
        for (consumer, &requested) in spec.consumers.iter().zip(requests_nmol) {
            let available = self.composition(layout, &remaining)?;
            let mut status = if requested == 0 {
                NoDemand
            } else if spec.pressure_pa < consumer.minimum_pressure_pa {
                PressureLimited
            } else if available.total_nmol == 0 {
                SupplyLimited
            } else if !available.meets(consumer.minimum_purity)? {
                PurityLimited
            } else if available.hydrogen_nmol == 0 {
                SupplyLimited
            } else {
                Met
            };
            let mut selected_parts = 0;
            let mut taken = empty.clone();
            if status == Met {
                let parts = self.draw_parts(layout, &remaining, available, requested)?;
                let (candidate, rest, actual_receipts) = self.project(&remaining, parts)?;
                let composition = self.composition(layout, &candidate)?;
                // Parent purity cannot certify a finite-grain child. A rejected
                // trial leaves all gas available to the next consumer. This
                // policy does not search for a different quality-feasible draw.
                if !composition.meets(consumer.minimum_purity)? {
                    status = PurityLimited;
                } else {
                    selected_parts = parts;
                    taken = candidate;
                    remaining = rest;
                    receipts.extend(actual_receipts);
                    if composition.hydrogen_nmol < requested {
                        status = SupplyLimited;
                    }
                }
            }
            let delivered = self.composition(layout, &taken)?;
            consumers.push(HydrogenDeliveryReport {
                consumer: consumer.unit.clone(),
                requested_hydrogen_nmol: requested,
                delivered,
                unserved_hydrogen_nmol: requested.saturating_sub(delivered.hydrogen_nmol),
                excess_hydrogen_nmol: delivered.hydrogen_nmol.saturating_sub(requested),
                available_before: available,
                selected_parts,
                denominator: spec.split_denominator,
                status,
                binding_passport: match status {
                    SupplyLimited => Some(spec.availability_passport.clone()),
                    PurityLimited => Some(consumer.purity_passport.clone()),
                    PressureLimited => Some(consumer.pressure_passport.clone()),
                    NoDemand | Met => None,
                },
            });
            deliveries.push(taken);
        }
        Ok(HydrogenHeaderProducts {
            deliveries,
            surplus: remaining,
            unused_sources,
            mixed_composition,
            sources,
            consumers,
            receipts,
        })
    }
}
