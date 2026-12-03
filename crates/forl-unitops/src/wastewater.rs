//! Characterized wastewater recovery with three explicit material destinations.
//!
//! Actual desalter brine, stripped sour water and other admitted feeds are mixed
//! before treatment. A supplied card routes each component and free trace to
//! effluent, recovered oil or treatment residue through the existing exact
//! apportioner. Organic chlorine follows its bound oil component. Nothing is
//! deleted: an ammonia or COD-bearing removal is a transfer to a residue account,
//! not an unmodelled biological reaction, destruction claim or permit verdict.
//!
//! Recoveries and throughput/removal capacities are supplied characterization for
//! one temperature and pressure. Missing characterization, uncharacterized feed
//! accounts and overloaded treatment refuse; untreated mixing is never returned
//! as successfully treated effluent. The complete BD-118.2 biological, steam and
//! compliance qualification remains separate work.

pub use crate::cdu::FeedAccount as WastewaterAccount;
use crate::cdu::{CutCard, CutError};
use forl_balance::{ApportionmentError, ApportionmentReceipt};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, InventoryError, MaterialAmount,
    SplitError, StreamInventory, TraceAccount,
};
use forl_types::{Digest32, Encoder};
use std::collections::{BTreeMap, BTreeSet};

/// Canonical product order. Effluent wins exact allocation ties, then recovered
/// oil, then residue. Recovery fractions describe these actual destinations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(usize)]
pub enum WastewaterOutlet {
    Effluent,
    RecoveredOil,
    TreatmentResidue,
}

/// Nonnegative integer shares, in `WastewaterOutlet` order. Each row must have
/// a nonzero checked sum. Rows are reduced to a canonical rational at admission.
pub type WastewaterRecoveries = [u64; 3];

#[derive(Clone, Debug, PartialEq)]
pub struct WastewaterSpecification {
    /// Provenance of the supplied recovery/capacity characterization. A missing
    /// value refuses; a digest is not a claim of external qualification.
    pub characterization: Option<Digest32>,
    /// A defined H2O species. Nonempty treatment requires actual water inventory.
    pub water: ComponentIx,
    /// Every active component/free trace needs a row, including conservative salts.
    /// Bound organic chlorine must not have an independent recovery row.
    pub recoveries: BTreeMap<WastewaterAccount, WastewaterRecoveries>,
    pub temperature_k: f64,
    pub pressure_pa: f64,
    /// Exact total feed mass per declared accounting interval, including every
    /// carry, ash and trace. Zero explicitly declares a shut treatment capacity.
    pub maximum_feed_mass_fg: u128,
    /// Maximum actual mass transferred to recovered oil plus treatment residue.
    /// None explicitly declares no separate removal-load limit.
    pub maximum_removed_mass_fg: Option<u128>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WastewaterError {
    MissingCharacterization,
    InvalidSpecification,
    NotWater(ComponentIx),
    MissingWaterRoute,
    MissingWater,
    WeightEditionMismatch,
    FeedCapacityExceeded { actual_fg: u128, maximum_fg: u128 },
    RemovalCapacityExceeded { actual_fg: u128, maximum_fg: u128 },
    Overflow,
    Inventory(InventoryError),
    Route(CutError),
}

impl WastewaterError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSpecification | Self::NotWater(_) | Self::MissingWaterRoute => Some(902),
            Self::MissingCharacterization
            | Self::MissingWater
            | Self::WeightEditionMismatch
            | Self::Route(CutError::MissingRecovery(_)) => Some(106),
            Self::FeedCapacityExceeded { .. } | Self::RemovalCapacityExceeded { .. } => Some(111),
            Self::Overflow
            | Self::Inventory(InventoryError::Overflow)
            | Self::Route(CutError::Inventory(InventoryError::Overflow))
            | Self::Route(CutError::Split(
                SplitError::Apportionment(_) | SplitError::Overflow | SplitError::InvalidAllocation,
            )) => Some(102),
            Self::Route(
                CutError::UnknownComponent(_)
                | CutError::BoundOrganicChlorine(_)
                | CutError::DuplicateRecovery(_),
            ) => Some(902),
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

impl std::fmt::Display for WastewaterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for WastewaterError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WastewaterContact {
    NoFeed,
    Characterized,
}

/// Masses use the actual integer products after apportionment. A component's
/// mass includes its bound organic chlorine; a free trace is counted separately.
/// Thus an effluent concentration can use `outlet_mass_fg[0]` over the report's
/// total effluent mass without mixing molecular and mass recovery conventions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WastewaterAccountMasses {
    pub feed_mass_fg: u128,
    pub outlet_mass_fg: [u128; 3],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WastewaterReport {
    pub card_digest: Digest32,
    /// Preserve each actual input identity before mixing, in caller port order.
    pub inlet_digests: Vec<Digest32>,
    pub mixed_feed_digest: Digest32,
    pub outlet_digests: [Digest32; 3],
    pub feed_mass_fg: u128,
    pub outlet_mass_fg: [u128; 3],
    pub accounts: BTreeMap<WastewaterAccount, WastewaterAccountMasses>,
    pub contact: WastewaterContact,
}

#[derive(Debug)]
pub struct WastewaterProducts {
    pub effluent: StreamInventory,
    pub recovered_oil: StreamInventory,
    pub treatment_residue: StreamInventory,
    pub report: WastewaterReport,
    pub receipts: Vec<ApportionmentReceipt>,
}

#[derive(Debug)]
pub struct WastewaterCard {
    layout: Digest32,
    weights: Digest32,
    specification: WastewaterSpecification,
    route: CutCard,
    identity: Digest32,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn encode_account(bytes: &mut Encoder, account: WastewaterAccount) {
    match account {
        WastewaterAccount::Component(component) => {
            bytes.field(&[0]);
            bytes.field(&component.0.to_le_bytes());
        }
        WastewaterAccount::FreeTrace(trace) => {
            bytes.field(&[1]);
            let tag: u8 = match trace {
                // Rejected by CutCard before an identity is issued.
                TraceAccount::OrganicChlorine(_) => 0,
                TraceAccount::HydrogenChloride => 1,
                TraceAccount::Mercury => 2,
                TraceAccount::Arsenic => 3,
                TraceAccount::Silicon => 4,
                TraceAccount::Sodium => 5,
                TraceAccount::Iron => 6,
                TraceAccount::SodiumChloride => 7,
                TraceAccount::MagnesiumChloride => 8,
                TraceAccount::CalciumChloride => 9,
                TraceAccount::SodiumHydroxide => 10,
                TraceAccount::MagnesiumHydroxide => 11,
                TraceAccount::CalciumHydroxide => 12,
                TraceAccount::AmmoniumChloride => 13,
            };
            bytes.field(&[tag]);
        }
    }
}

fn mass_fg(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    inventory: &StreamInventory,
) -> Result<u128, WastewaterError> {
    let elements = inventory
        .elements(layout)
        .map_err(WastewaterError::Inventory)?;
    let mass = weights
        .mass_fg(&elements)
        .map_err(WastewaterError::Inventory)?;
    u128::try_from(mass).map_err(|_| WastewaterError::Overflow)
}

fn account_mass_fg(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    inventory: &StreamInventory,
    account: WastewaterAccount,
) -> Result<u128, WastewaterError> {
    match account {
        WastewaterAccount::Component(component) => u128::try_from(
            inventory
                .cut_mass_fg(layout, weights, component)
                .map_err(WastewaterError::Inventory)?,
        )
        .map_err(|_| WastewaterError::Overflow),
        WastewaterAccount::FreeTrace(trace) => {
            let amount = inventory.traces().get(&trace).copied().unwrap_or(0);
            let trace_inventory = StreamInventory::new(layout, [], [(trace, amount)])
                .map_err(WastewaterError::Inventory)?;
            mass_fg(layout, weights, &trace_inventory)
        }
    }
}

impl WastewaterCard {
    pub fn new(
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        mut specification: WastewaterSpecification,
    ) -> Result<Self, WastewaterError> {
        use WastewaterError::*;
        let characterization = specification
            .characterization
            .ok_or(MissingCharacterization)?;
        if !specification.temperature_k.is_finite()
            || specification.temperature_k <= 0.0
            || !specification.pressure_pa.is_finite()
            || specification.pressure_pa <= 0.0
        {
            return Err(InvalidSpecification);
        }
        let water = specification.water;
        let slot = layout
            .slots()
            .binary_search_by_key(&water, |(component, _)| *component)
            .ok()
            .map(|index| &layout.slots()[index].1);
        if !matches!(slot, Some(ComponentKind::DefinedSpecies { species, atoms, .. })
            if species.as_str() == "H2O" && atoms.as_ref() == [(1, 2), (8, 1)])
        {
            return Err(NotWater(water));
        }
        if !specification
            .recoveries
            .contains_key(&WastewaterAccount::Component(water))
        {
            return Err(MissingWaterRoute);
        }
        // Canonicalize nonzero ratios. CutCard, and ultimately forl-balance,
        // retain ownership of zero/overflow denominator refusals.
        for row in specification.recoveries.values_mut() {
            let divisor = gcd(gcd(row[0], row[1]), row[2]);
            if divisor != 0 {
                for part in row {
                    *part /= divisor;
                }
            }
        }
        let route = CutCard::new(
            layout,
            specification.recoveries.iter().map(|(&account, shares)| {
                let mut weights = [0; 7];
                weights[..3].copy_from_slice(shares);
                (account, weights)
            }),
        )
        .map_err(Route)?;
        let mut bytes = Encoder::new();
        bytes.field(layout.digest().as_bytes());
        bytes.field(weights.digest().as_bytes());
        bytes.field(characterization.as_bytes());
        bytes.field(&water.0.to_le_bytes());
        bytes.field(&specification.temperature_k.to_bits().to_le_bytes());
        bytes.field(&specification.pressure_pa.to_bits().to_le_bytes());
        bytes.field(&specification.maximum_feed_mass_fg.to_le_bytes());
        bytes.field(&[u8::from(specification.maximum_removed_mass_fg.is_some())]);
        if let Some(capacity) = specification.maximum_removed_mass_fg {
            bytes.field(&capacity.to_le_bytes());
        }
        bytes.field(&(specification.recoveries.len() as u64).to_le_bytes());
        for (&account, shares) in &specification.recoveries {
            encode_account(&mut bytes, account);
            for share in shares {
                bytes.field(&share.to_le_bytes());
            }
        }
        Ok(Self {
            layout: layout.digest(),
            weights: weights.digest(),
            specification,
            route,
            identity: Digest32::of(
                "forl.wastewater.physical-recovery.provisional.v1",
                &bytes.into_bytes(),
            ),
        })
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }

    pub fn weights_digest(&self) -> Digest32 {
        self.weights
    }

    pub fn configuration_digest(&self) -> Digest32 {
        self.identity
    }

    pub fn specification(&self) -> &WastewaterSpecification {
        &self.specification
    }

    pub fn operating_point(&self) -> (f64, f64) {
        (
            self.specification.temperature_k,
            self.specification.pressure_pa,
        )
    }

    /// Evaluate one interval from actual feed inventories. An empty inlet list
    /// or all-empty feeds returns an explicit dry result, never 0/0 efficiency.
    /// No products are returned if either the feed or removal capacity binds.
    pub fn run(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        feeds: &[StreamInventory],
    ) -> Result<WastewaterProducts, WastewaterError> {
        use WastewaterError::*;
        if layout.digest() != self.layout {
            return Err(Inventory(InventoryError::LayoutMismatch));
        }
        if weights.digest() != self.weights {
            return Err(WeightEditionMismatch);
        }
        let mixed = StreamInventory::mix(layout, feeds).map_err(Inventory)?;
        let feed_mass_fg = mass_fg(layout, weights, &mixed)?;
        if feed_mass_fg > self.specification.maximum_feed_mass_fg {
            return Err(FeedCapacityExceeded {
                actual_fg: feed_mass_fg,
                maximum_fg: self.specification.maximum_feed_mass_fg,
            });
        }
        let water_nmol = match mixed.rows().get(&self.specification.water) {
            Some(MaterialAmount::Species { umol, carry_nmol }) => {
                i128::from(*umol) * 1000 + i128::from(*carry_nmol)
            }
            None => 0,
            _ => return Err(NotWater(self.specification.water)),
        };
        if feed_mass_fg != 0 && water_nmol == 0 {
            return Err(MissingWater);
        }
        let products = self.route.run(layout, &mixed).map_err(Route)?;
        let [effluent, recovered_oil, treatment_residue, _, _, _, _] = products.streams;
        let outlets = [&effluent, &recovered_oil, &treatment_residue];
        let mut outlet_mass_fg = [0; 3];
        for (mass, outlet) in outlet_mass_fg.iter_mut().zip(outlets) {
            *mass = mass_fg(layout, weights, outlet)?;
        }
        let removed = outlet_mass_fg[1]
            .checked_add(outlet_mass_fg[2])
            .ok_or(Overflow)?;
        if let Some(maximum_fg) = self.specification.maximum_removed_mass_fg
            && removed > maximum_fg
        {
            return Err(RemovalCapacityExceeded {
                actual_fg: removed,
                maximum_fg,
            });
        }
        let mut active: BTreeSet<_> = mixed
            .rows()
            .keys()
            .copied()
            .map(WastewaterAccount::Component)
            .collect();
        for &trace in mixed.traces().keys() {
            active.insert(match trace {
                TraceAccount::OrganicChlorine(component) => WastewaterAccount::Component(component),
                _ => WastewaterAccount::FreeTrace(trace),
            });
        }
        let mut accounts = BTreeMap::new();
        for account in active {
            let mut mass = [0; 3];
            for (value, outlet) in mass.iter_mut().zip(outlets) {
                *value = account_mass_fg(layout, weights, outlet, account)?;
            }
            accounts.insert(
                account,
                WastewaterAccountMasses {
                    feed_mass_fg: account_mass_fg(layout, weights, &mixed, account)?,
                    outlet_mass_fg: mass,
                },
            );
        }
        let report = WastewaterReport {
            card_digest: self.identity,
            inlet_digests: feeds.iter().map(StreamInventory::digest).collect(),
            mixed_feed_digest: mixed.digest(),
            outlet_digests: outlets.map(StreamInventory::digest),
            feed_mass_fg,
            outlet_mass_fg,
            accounts,
            contact: if feed_mass_fg == 0 {
                WastewaterContact::NoFeed
            } else {
                WastewaterContact::Characterized
            },
        };
        Ok(WastewaterProducts {
            effluent,
            recovered_oil,
            treatment_residue,
            report,
            receipts: products.receipts,
        })
    }
}
